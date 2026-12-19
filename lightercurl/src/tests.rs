use super::VERSION;

#[test]
fn version_is_non_empty() {
  assert!(!VERSION.is_empty());
}

#[cfg(all(feature = "std", feature = "transport", feature = "serde"))]
mod transport_tests {
  use core::{
    fmt,
    future::Future,
    pin::Pin,
    task::{Context, Poll, Waker},
    time::Duration,
  };
  use std::{collections::VecDeque, sync::Mutex};

  use lightercurl_proto::{
    EndpointOptions, Endpoints, Environment, HttpMethod,
    http::{
      AUTHORIZATION_HEADER,
      account::GetAccountActiveOrders,
      system::{GetStatus, GetSystemConfig},
    },
    ws::{SubscriptionState, WsEvent, WsSessionConfig},
  };
  use lightercurl_types::{
    enums::ErrorCode,
    ids::{AccountIndex, MarketId},
    ws::Subscription,
  };
  use tidecurl_transport::{
    AsyncHttpTransport, AsyncWsConnector, AsyncWsTransport, BoxHttpFuture, BoxWsFuture,
    RawHttpRequest, RawHttpResponse, ResolvedWsConnectOptions, SyncHttpTransport, SyncWsConnector,
    SyncWsTransport, WsFrame,
    http_types::{HeaderMap, StatusCode, Version},
  };

  use crate::{
    http::{AsyncHttpClient, HttpClientError, SyncHttpClient},
    ws::{AsyncWsClient, SyncWsClient, WsClientError, WsClientOptions},
  };

  fn noop_waker() -> Waker {
    struct NoopWake;
    impl std::task::Wake for NoopWake {
      fn wake(self: std::sync::Arc<Self>) {}
    }
    Waker::from(std::sync::Arc::new(NoopWake))
  }

  fn block_on<F: Future>(fut: F) -> F::Output {
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
      match Pin::as_mut(&mut fut).poll(&mut cx) {
        Poll::Ready(out) => return out,
        Poll::Pending => std::thread::yield_now(),
      }
    }
  }

  #[derive(Debug, Clone, PartialEq, Eq)]
  struct MockErr(&'static str);

  impl fmt::Display for MockErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      f.write_str(self.0)
    }
  }

  impl std::error::Error for MockErr {}

  struct MockHttp {
    requests: Mutex<Vec<RawHttpRequest>>,
    responses: Mutex<VecDeque<Result<RawHttpResponse, MockErr>>>,
  }

  impl MockHttp {
    fn new(responses: Vec<Result<RawHttpResponse, MockErr>>) -> Self {
      Self {
        requests: Mutex::new(Vec::new()),
        responses: Mutex::new(responses.into()),
      }
    }

    fn take_requests(&self) -> Vec<RawHttpRequest> {
      core::mem::take(&mut *self.requests.lock().unwrap())
    }
  }

  impl SyncHttpTransport for MockHttp {
    type Error = MockErr;

    fn send(&self, request: RawHttpRequest) -> Result<RawHttpResponse, Self::Error> {
      self.requests.lock().unwrap().push(request);
      self
        .responses
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or(Err(MockErr("no mock HTTP response queued")))
    }
  }

  impl AsyncHttpTransport for MockHttp {
    type Error = MockErr;

    fn send<'a>(
      &'a self,
      request: RawHttpRequest,
    ) -> BoxHttpFuture<'a, Result<RawHttpResponse, Self::Error>> {
      let result = SyncHttpTransport::send(self, request);
      Box::pin(async move { result })
    }
  }

  fn raw_response(status: u16, body: &[u8]) -> RawHttpResponse {
    RawHttpResponse::new(
      StatusCode::from_u16(status).unwrap(),
      Version::HTTP_11,
      HeaderMap::new(),
      body.to_vec(),
    )
  }

  #[test]
  fn sync_and_async_http_clients_execute_and_redact_auth() {
    let body = br#"{"status":200,"network_id":1,"timestamp":1735689600}"#;
    let mock = MockHttp::new(vec![
      Ok(raw_response(200, body)),
      Ok(raw_response(
        200,
        br#"{"code":21104,"message":"invalid nonce"}"#,
      )),
      Err(MockErr("network down")),
    ]);
    let client = SyncHttpClient::official(Environment::LIGHTER_MAINNET, mock);

    let status = client.execute(&GetStatus).unwrap();
    assert_eq!(status.status(), 200);

    let api_err = client.execute(&GetSystemConfig).unwrap_err();
    assert!(api_err.is_decode());
    match api_err {
      HttpClientError::Decode(err) => {
        assert_eq!(
          err.try_unwrap_api().unwrap().code(),
          ErrorCode::INVALID_NONCE
        );
      }
      other => panic!("expected Decode error, got {other:?}"),
    }

    let transport_err = client.execute(&GetStatus).unwrap_err();
    assert!(transport_err.is_transport());

    let reqs = client.transport().take_requests();
    assert_eq!(reqs.len(), 3);
    assert_eq!(reqs[0].method(), HttpMethod::Get);
    assert_eq!(reqs[0].url(), "https://mainnet.zklighter.elliot.ai/");

    // Async execution + redacted Authorization header check.
    let custom = EndpointOptions::official(Environment::LIGHTER_TESTNET)
      .with_rest_base_url("https://custom.lighter.example");
    let async_mock = MockHttp::new(vec![Ok(raw_response(200, br#"{"code":200,"orders":[]}"#))]);
    let async_client = AsyncHttpClient::from_endpoint_options(&custom, async_mock).unwrap();
    let op = GetAccountActiveOrders::new(AccountIndex::new(42), MarketId::new(0), "secret-token");
    let resp = block_on(async_client.execute(&op)).unwrap();
    assert!(resp.orders().is_empty());

    let reqs = async_client.transport().take_requests();
    assert_eq!(reqs.len(), 1);
    assert!(
      reqs[0]
        .url()
        .starts_with("https://custom.lighter.example/api/v1/accountActiveOrders")
    );
    let auth_val = reqs[0].headers().get(AUTHORIZATION_HEADER).unwrap();
    assert_eq!(auth_val.to_str().unwrap(), "secret-token");
    assert!(auth_val.is_sensitive());
    assert!(!format!("{:?}", reqs[0]).contains("secret-token"));
  }

  struct MockWs {
    sent: Vec<WsFrame>,
    inbound: VecDeque<Option<WsFrame>>,
    closed: bool,
  }

  impl MockWs {
    fn new(inbound: Vec<Option<WsFrame>>) -> Self {
      Self {
        sent: Vec::new(),
        inbound: inbound.into(),
        closed: false,
      }
    }
  }

  impl SyncWsTransport for MockWs {
    type Error = MockErr;

    fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
      self.sent.push(frame);
      Ok(())
    }

    fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      Ok(self.inbound.pop_front().unwrap_or(Some(WsFrame::Close)))
    }

    fn close(&mut self) -> Result<(), Self::Error> {
      self.closed = true;
      Ok(())
    }
  }

  impl AsyncWsTransport for MockWs {
    type Error = MockErr;

    fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      let res = SyncWsTransport::send_frame(self, frame);
      Box::pin(async move { res })
    }

    fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>> {
      let frame = self.inbound.pop_front().flatten();
      Box::pin(async move { Ok(frame) })
    }

    fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      let res = SyncWsTransport::close(self);
      Box::pin(async move { res })
    }
  }

  struct MockWsConnector {
    seen_url: Mutex<Option<String>>,
    inbound: Mutex<Vec<Option<WsFrame>>>,
  }

  impl MockWsConnector {
    fn new(inbound: Vec<Option<WsFrame>>) -> Self {
      Self {
        seen_url: Mutex::new(None),
        inbound: Mutex::new(inbound),
      }
    }
  }

  impl SyncWsConnector for MockWsConnector {
    type Transport = MockWs;

    fn connect(
      &self,
      options: &ResolvedWsConnectOptions,
    ) -> Result<Self::Transport, <Self::Transport as SyncWsTransport>::Error> {
      *self.seen_url.lock().unwrap() = Some(options.ws_url().to_owned());
      let frames = core::mem::take(&mut *self.inbound.lock().unwrap());
      Ok(MockWs::new(frames))
    }
  }

  impl AsyncWsConnector for MockWsConnector {
    type Transport = MockWs;

    fn connect<'a>(
      &'a self,
      options: &'a ResolvedWsConnectOptions,
    ) -> BoxWsFuture<'a, Result<Self::Transport, <Self::Transport as AsyncWsTransport>::Error>>
    {
      let res = SyncWsConnector::connect(self, options);
      Box::pin(async move { res })
    }
  }

  #[test]
  fn sync_ws_client_connects_subscribes_handles_pings_and_closes() {
    let options = WsClientOptions::mainnet()
      .with_readonly(true)
      .with_query_auth_token("q-secret")
      .with_connection_auth_token("conn-secret")
      .with_session_config(WsSessionConfig::public_default());
    let dbg = format!("{options:?}");
    assert!(!dbg.contains("q-secret"));
    assert!(!dbg.contains("conn-secret"));

    let connector = MockWsConnector::new(vec![
      Some(WsFrame::Text(
        r#"{"type":"connected","session_id":"sess-1"}"#.to_owned(),
      )),
      Some(WsFrame::Ping(vec![1, 2, 3])),
      Some(WsFrame::Text(r#"{"type":"ping"}"#.to_owned())),
      Some(WsFrame::Text(r#"{"type":"authenticated"}"#.to_owned())),
      None,
      Some(WsFrame::Close),
    ]);

    let mut client = SyncWsClient::connect(&connector, &options).unwrap();
    assert_eq!(
      connector.seen_url.lock().unwrap().as_deref(),
      Some("wss://mainnet.zklighter.elliot.ai/stream?readonly=true&auth=q-secret")
    );
    assert_eq!(
      client.endpoints(),
      &Endpoints::official(Environment::LIGHTER_MAINNET)
    );
    assert_eq!(client.transport().sent.len(), 1);

    let sub = Subscription::Height;
    assert!(client.subscribe(sub.clone(), None).unwrap());
    assert_eq!(
      client.session().subscription_state(&sub),
      Some(SubscriptionState::PendingSubscribe)
    );

    let ev1 = client
      .next_event(Some(Duration::from_millis(50)))
      .unwrap()
      .unwrap();
    assert!(ev1.is_connected());

    let ev2 = client
      .next_event(Some(Duration::from_millis(50)))
      .unwrap()
      .unwrap();
    assert!(ev2.is_authenticated());
    assert!(client.session().is_authenticated());
    assert!(
      client
        .transport()
        .sent
        .contains(&WsFrame::Pong(vec![1, 2, 3]))
    );
    assert!(
      client
        .transport()
        .sent
        .contains(&WsFrame::Text(r#"{"type":"pong"}"#.to_owned()))
    );

    assert!(
      client
        .next_event(Some(Duration::from_millis(10)))
        .unwrap()
        .is_none()
    );

    let closed = client.next_event(None).unwrap_err();
    assert!(matches!(closed, WsClientError::Closed));
    client.close().unwrap();
    assert!(client.transport().closed);
  }

  #[test]
  fn async_ws_client_connects_subscribes_and_receives_events() {
    let options = WsClientOptions::testnet();
    let connector = MockWsConnector::new(vec![
      Some(WsFrame::Text(
        r#"{"type":"connected","session_id":"sess-async"}"#.to_owned(),
      )),
      Some(WsFrame::Text(r#"{"type":"pong"}"#.to_owned())),
      Some(WsFrame::Close),
    ]);

    let mut client = block_on(AsyncWsClient::connect(&connector, &options)).unwrap();
    assert!(block_on(client.subscribe(Subscription::Height, None)).unwrap());

    let ev1 = block_on(client.next_event()).unwrap();
    assert!(ev1.is_connected());

    let ev2 = block_on(client.next_event()).unwrap();
    assert!(matches!(ev2, WsEvent::Pong(_)));

    let err = block_on(client.next_event()).unwrap_err();
    assert!(err.is_closed());
    block_on(client.close()).unwrap();
    assert!(client.transport().closed);
  }

  #[cfg(feature = "ureq")]
  #[test]
  fn ureq_http_client_constructs_from_options() {
    let client = crate::UreqHttpClient::mainnet();
    assert_eq!(
      client.endpoints().environment(),
      Environment::LIGHTER_MAINNET
    );
    let custom = crate::UreqHttpClient::from_options(
      &EndpointOptions::official(Environment::LIGHTER_TESTNET),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    assert_eq!(
      custom.endpoints().environment(),
      Environment::LIGHTER_TESTNET
    );
  }

  #[cfg(feature = "reqwest")]
  #[test]
  fn reqwest_http_client_constructs_from_options() {
    let client = crate::ReqwestHttpClient::testnet();
    assert_eq!(
      client.endpoints().environment(),
      Environment::LIGHTER_TESTNET
    );
    let custom = crate::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Environment::LIGHTER_MAINNET),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    assert_eq!(
      custom.endpoints().environment(),
      Environment::LIGHTER_MAINNET
    );
  }
}
