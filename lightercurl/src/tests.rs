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
    DecodeError, EndpointOptions, Endpoints, Environment, HttpMethod, HttpOperation, SignedTx,
    http::{
      AUTHORIZATION_HEADER,
      account::GetAccountActiveOrders,
      system::{GetCurrentHeight, GetStatus, GetSystemConfig},
      tx::SendTx,
    },
    ws::{SubscriptionState, WsEvent, WsSessionConfig},
  };
  use lightercurl_types::{
    enums::{ErrorCode, TxType},
    ids::{AccountIndex, MarketId},
    rest::system::Status,
    ws::{Subscription, WsSendTxBatchData, WsSendTxData},
  };
  use tidecurl_transport::{
    AsyncHttpTransport, AsyncWsConnector, AsyncWsTransport, BoxHttpFuture, BoxWsFuture,
    RawHttpRequest, RawHttpResponse, ResolvedWsConnectOptions, SyncHttpTransport, SyncWsConnector,
    SyncWsTransport, WsConnectOptions, WsFrame,
    http_types::{
      HeaderMap, HeaderName, HeaderValue, Response, StatusCode, Version,
      header::{CONTENT_TYPE, RETRY_AFTER, SET_COOKIE},
    },
  };

  use crate::{
    FailedResponse,
    http::{AsyncHttpClient, HttpClientError, SyncHttpClient},
    ws::{AsyncWsClient, SyncWsClient, WsClientError, WsClientOptions},
  };

  fn block_on<F: Future>(fut: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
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

  fn raw_response_with_headers(
    status: StatusCode,
    version: Version,
    headers: &[(&'static str, &'static str)],
    body: &[u8],
  ) -> RawHttpResponse {
    let mut map = HeaderMap::new();
    for &(name, value) in headers {
      map.insert(
        HeaderName::from_static(name),
        HeaderValue::from_static(value),
      );
    }
    RawHttpResponse::new(status, version, map, body.to_vec())
  }

  fn full_answer_mock_responses() -> Vec<Result<RawHttpResponse, MockErr>> {
    vec![
      Ok(raw_response_with_headers(
        StatusCode::TOO_MANY_REQUESTS,
        Version::HTTP_11,
        &[
          ("retry-after", "60"),
          ("content-type", "application/json"),
          ("set-cookie", "session=super-secret-cookie"),
        ],
        br#"{"code":23000,"message":"Too Many Requests!"}"#,
      )),
      Ok(raw_response_with_headers(
        StatusCode::ACCEPTED,
        Version::HTTP_11,
        &[
          ("x-amzn-waf-action", "challenge"),
          ("content-type", "text/html; charset=utf-8"),
        ],
        b"<!DOCTYPE html><html><body>WAF challenge</body></html>",
      )),
      Ok(raw_response_with_headers(
        StatusCode::METHOD_NOT_ALLOWED,
        Version::HTTP_11,
        &[
          ("x-amzn-waf-action", "captcha"),
          ("content-type", "text/html; charset=utf-8"),
        ],
        b"<!DOCTYPE html><html><body>WAF captcha</body></html>",
      )),
      Ok(raw_response_with_headers(
        StatusCode::OK,
        Version::HTTP_11,
        &[("content-type", "text/html")],
        b"<html><body>Gateway interstitial</body></html>",
      )),
      Ok(raw_response_with_headers(
        StatusCode::FORBIDDEN,
        Version::HTTP_11,
        &[("content-type", "text/html")],
        b"<html><body>403 Forbidden</body></html>",
      )),
      Ok(raw_response_with_headers(
        StatusCode::OK,
        Version::HTTP_2,
        &[
          ("content-type", "application/json"),
          ("x-amz-cf-id", "cf-trace-12345"),
        ],
        br#"{"status":200,"network_id":1,"timestamp":1735689600}"#,
      )),
    ]
  }

  fn assert_full_answer_scenarios(
    mut run: impl FnMut() -> Result<Response<Status>, HttpClientError<MockErr>>,
  ) {
    use core::error::Error as _;

    let _: fn(crate::http::FailedResponse<DecodeError>) -> HttpClientError<MockErr> =
      HttpClientError::from;
    let _: fn(crate::transport::FailedResponse<DecodeError>) -> FailedResponse<DecodeError> =
      core::convert::identity;

    // 429 with Retry-After + Lighter error JSON: status, delay, and error code from one value.
    let err_429 = run().unwrap_err();
    assert!(err_429.is_decode());
    assert!(err_429.source().is_some());
    let failed_429: FailedResponse<DecodeError> = match err_429 {
      HttpClientError::Decode(failed) => failed,
      other => panic!("expected Decode error for 429, got {other:?}"),
    };
    assert_eq!(
      failed_429.response().status(),
      StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(failed_429.response().status_code(), 429);
    assert_eq!(
      failed_429.response().retry_after(),
      Some(Duration::from_secs(60))
    );
    assert_eq!(failed_429.response().retry_after_secs(), Some(60));
    assert_eq!(failed_429.response().header_str(&RETRY_AFTER), Some("60"));
    assert_eq!(
      failed_429.response().header_str(&SET_COOKIE),
      Some("session=super-secret-cookie")
    );
    assert_eq!(
      failed_429.response().body(),
      br#"{"code":23000,"message":"Too Many Requests!"}"#
    );
    match failed_429.error() {
      DecodeError::Api(api) => {
        assert_eq!(api.code(), ErrorCode::new(23000));
        assert_eq!(api.message(), "Too Many Requests!");
      }
      other => panic!("expected DecodeError::Api for 429, got {other:?}"),
    }
    assert!(failed_429.to_string().contains("(HTTP 429)"));
    assert!(failed_429.source().is_some());
    let dbg_429 = format!("{failed_429:?}");
    assert!(dbg_429.contains("body_len:"));
    assert!(!dbg_429.contains("super-secret-cookie"));

    // 202 with x-amzn-waf-action: challenge and HTML body.
    let failed_202 = match run().unwrap_err() {
      HttpClientError::Decode(failed) => failed,
      other => panic!("expected Decode error for 202 WAF challenge, got {other:?}"),
    };
    assert!(failed_202.error().is_json());
    assert_eq!(failed_202.response().status(), StatusCode::ACCEPTED);
    assert_eq!(
      failed_202
        .response()
        .header_str(&HeaderName::from_static("x-amzn-waf-action")),
      Some("challenge")
    );
    assert_eq!(
      failed_202.response().header_str(&CONTENT_TYPE),
      Some("text/html; charset=utf-8")
    );
    assert_eq!(
      failed_202.response().body(),
      b"<!DOCTYPE html><html><body>WAF challenge</body></html>"
    );

    // 405 with x-amzn-waf-action: captcha and HTML body.
    let failed_405 = match run().unwrap_err() {
      HttpClientError::Decode(failed) => failed,
      other => panic!("expected Decode error for 405 WAF captcha, got {other:?}"),
    };
    assert!(failed_405.error().is_http_status());
    assert_eq!(
      failed_405.response().status(),
      StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
      failed_405
        .response()
        .header_str(&HeaderName::from_static("x-amzn-waf-action")),
      Some("captcha")
    );
    assert_eq!(
      failed_405.response().body(),
      b"<!DOCTYPE html><html><body>WAF captcha</body></html>"
    );

    // 200 with an HTML page.
    let failed_200_html = match run().unwrap_err() {
      HttpClientError::Decode(failed) => failed,
      other => panic!("expected Decode error for 200 HTML page, got {other:?}"),
    };
    assert!(failed_200_html.error().is_json());
    assert_eq!(failed_200_html.response().status(), StatusCode::OK);
    assert_eq!(
      failed_200_html.response().header_str(&CONTENT_TYPE),
      Some("text/html")
    );
    assert_eq!(
      failed_200_html.response().body(),
      b"<html><body>Gateway interstitial</body></html>"
    );
    let dbg_200_html = format!("{failed_200_html:?}");
    assert!(dbg_200_html.contains("body_len:"));
    assert!(!dbg_200_html.contains("Gateway interstitial"));

    // 403 with HTML.
    let failed_403 = match run().unwrap_err() {
      HttpClientError::Decode(failed) => failed,
      other => panic!("expected Decode error for 403 HTML, got {other:?}"),
    };
    assert!(failed_403.error().is_http_status());
    assert_eq!(failed_403.response().status(), StatusCode::FORBIDDEN);
    assert_eq!(
      failed_403.response().header_str(&CONTENT_TYPE),
      Some("text/html")
    );
    assert_eq!(
      failed_403.response().body(),
      b"<html><body>403 Forbidden</body></html>"
    );

    // 200 success with response headers preserved alongside the decoded value.
    let ok_resp = run().unwrap();
    assert_eq!(ok_resp.status(), StatusCode::OK);
    assert_eq!(ok_resp.version(), Version::HTTP_2);
    assert_eq!(
      ok_resp.headers().get(CONTENT_TYPE).unwrap(),
      "application/json"
    );
    assert_eq!(
      ok_resp.headers().get("x-amz-cf-id").unwrap(),
      "cf-trace-12345"
    );
    let status = ok_resp.into_body();
    assert_eq!(status.status(), 200);
    assert_eq!(status.network_id(), 1);
    assert_eq!(status.timestamp(), 1_735_689_600);
  }

  #[test]
  fn sync_http_client_preserves_full_response_on_success_and_failure() {
    let client = SyncHttpClient::official(
      Environment::LIGHTER_MAINNET,
      MockHttp::new(full_answer_mock_responses()),
    );
    assert_full_answer_scenarios(|| client.execute(&GetStatus));

    let raw_client = SyncHttpClient::official(
      Environment::LIGHTER_MAINNET,
      MockHttp::new(vec![Ok(raw_response(200, b"raw-bytes"))]),
    );
    let encoded = GetStatus.encode_request().unwrap();
    let raw = raw_client.send_encoded(encoded).unwrap();
    assert_eq!(raw.status(), StatusCode::OK);
    assert_eq!(raw.body(), b"raw-bytes");
  }

  #[test]
  fn async_http_client_preserves_full_response_on_success_and_failure() {
    let client = AsyncHttpClient::official(
      Environment::LIGHTER_MAINNET,
      MockHttp::new(full_answer_mock_responses()),
    );
    assert_full_answer_scenarios(|| block_on(client.execute(&GetStatus)));

    let raw_client = AsyncHttpClient::official(
      Environment::LIGHTER_MAINNET,
      MockHttp::new(vec![Ok(raw_response(200, b"raw-bytes"))]),
    );
    let encoded = GetStatus.encode_request().unwrap();
    let raw = block_on(raw_client.send_encoded(encoded)).unwrap();
    assert_eq!(raw.status(), StatusCode::OK);
    assert_eq!(raw.body(), b"raw-bytes");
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
    assert_eq!(status.status(), StatusCode::OK);
    assert_eq!(status.into_body().status(), 200);

    let api_err = client.execute(&GetSystemConfig).unwrap_err();
    assert!(api_err.is_decode());
    match api_err {
      HttpClientError::Decode(failed) => {
        assert_eq!(failed.response().status(), StatusCode::OK);
        let (err, raw) = failed.into_parts();
        assert_eq!(raw.status_code(), 200);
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
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.into_body().orders().is_empty());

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

    // Public read wrapped with `HttpOperation::authenticated` sends a sensitive `Authorization`
    // header without adding a token field to the public operation itself.
    let auth_read_client = SyncHttpClient::official(
      Environment::LIGHTER_TESTNET,
      MockHttp::new(vec![Ok(raw_response(
        200,
        br#"{"code":200,"height":4575}"#,
      ))]),
    );
    let height = auth_read_client
      .execute(&GetCurrentHeight.authenticated("secret-ro-token"))
      .unwrap()
      .into_body();
    assert_eq!(height.height().get(), 4575);
    let auth_read_reqs = auth_read_client.transport().take_requests();
    assert_eq!(auth_read_reqs.len(), 1);
    assert_eq!(
      auth_read_reqs[0].url(),
      "https://api.testnet.lighter.xyz/api/v1/currentHeight"
    );
    let ro_header = auth_read_reqs[0]
      .headers()
      .get(AUTHORIZATION_HEADER)
      .unwrap();
    assert_eq!(ro_header.to_str().unwrap(), "secret-ro-token");
    assert!(ro_header.is_sensitive());
    assert!(!format!("{:?}", auth_read_reqs[0]).contains("secret-ro-token"));
  }

  #[derive(Debug)]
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
    let tn = crate::UreqHttpClient::testnet();
    assert_eq!(tn.endpoints().environment(), Environment::LIGHTER_TESTNET);
    let custom = crate::UreqHttpClient::from_options(
      &EndpointOptions::official(Environment::LIGHTER_TESTNET),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    assert_eq!(
      custom.endpoints().environment(),
      Environment::LIGHTER_TESTNET
    );
    assert!(
      crate::UreqHttpClient::from_options(
        &EndpointOptions::official(Environment::LIGHTER_MAINNET)
          .with_rest_base_url("ftp://bad.example"),
        &tidecurl_transport::HttpClientOptions::new(),
      )
      .is_err()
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
    let mn = crate::ReqwestHttpClient::mainnet();
    assert_eq!(mn.endpoints().environment(), Environment::LIGHTER_MAINNET);
    let custom = crate::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Environment::LIGHTER_MAINNET),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    assert_eq!(
      custom.endpoints().environment(),
      Environment::LIGHTER_MAINNET
    );
    assert!(
      crate::ReqwestHttpClient::from_options(
        &EndpointOptions::official(Environment::LIGHTER_MAINNET)
          .with_rest_base_url("ftp://bad.example"),
        &tidecurl_transport::HttpClientOptions::new(),
      )
      .is_err()
    );
  }

  struct FailingWsConnector;

  impl SyncWsConnector for FailingWsConnector {
    type Transport = MockWs;

    fn connect(
      &self,
      _options: &ResolvedWsConnectOptions,
    ) -> Result<Self::Transport, <Self::Transport as SyncWsTransport>::Error> {
      Err(MockErr("connect refused"))
    }
  }

  impl AsyncWsConnector for FailingWsConnector {
    type Transport = MockWs;

    fn connect<'a>(
      &'a self,
      _options: &'a ResolvedWsConnectOptions,
    ) -> BoxWsFuture<'a, Result<Self::Transport, <Self::Transport as AsyncWsTransport>::Error>>
    {
      Box::pin(async { Err(MockErr("connect refused")) })
    }
  }

  #[test]
  fn http_clients_post_accessors_and_error_paths() {
    let bad_ep = EndpointOptions::official(Environment::LIGHTER_MAINNET)
      .with_rest_base_url("ftp://bad.example");
    assert!(SyncHttpClient::from_endpoint_options(&bad_ep, MockHttp::new(vec![])).is_err());
    assert!(AsyncHttpClient::from_endpoint_options(&bad_ep, MockHttp::new(vec![])).is_err());

    let post_resp = br#"{"code":200,"tx_hash":"0x1","predicted_execution_time_ms":1}"#;
    let mut sync_client = SyncHttpClient::from_endpoint_options(
      &EndpointOptions::official(Environment::LIGHTER_TESTNET),
      MockHttp::new(vec![Ok(raw_response(200, post_resp))]),
    )
    .unwrap();
    assert_eq!(
      sync_client.endpoints().environment(),
      Environment::LIGHTER_TESTNET
    );
    let send_op = SendTx::from(SignedTx::new(TxType::L2CancelOrder, r#"{"Sig":"x"}"#));
    assert!(
      sync_client
        .execute(&send_op)
        .unwrap()
        .into_body()
        .code()
        .is_ok()
    );
    let _ = sync_client.transport_mut();
    let sync_reqs = sync_client.into_transport().take_requests();
    assert_eq!(sync_reqs.len(), 1);
    assert_eq!(sync_reqs[0].method(), HttpMethod::Post);

    // Async official, accessors, encode error, transport error
    let mut async_client = AsyncHttpClient::official(
      Environment::LIGHTER_MAINNET,
      MockHttp::new(vec![Err(MockErr("down"))]),
    );
    assert_eq!(
      async_client.endpoints().environment(),
      Environment::LIGHTER_MAINNET
    );
    let bad_op = GetAccountActiveOrders::new(AccountIndex::new(1), MarketId::new(0), "");
    assert!(
      block_on(async_client.execute(&bad_op))
        .unwrap_err()
        .is_encode()
    );
    assert!(
      block_on(async_client.execute(&GetStatus))
        .unwrap_err()
        .is_transport()
    );
    let _ = async_client.transport_mut();
    assert_eq!(async_client.into_transport().take_requests().len(), 1);
  }

  #[test]
  fn ws_clients_options_operations_frames_and_errors() {
    let def_opts = WsClientOptions::default()
      .with_endpoints(EndpointOptions::official(Environment::LIGHTER_TESTNET))
      .with_connect_options(WsConnectOptions::new(
        "wss://api.testnet.lighter.xyz/stream",
      ));
    assert_eq!(
      def_opts.endpoints(),
      &EndpointOptions::official(Environment::LIGHTER_TESTNET)
    );
    assert_eq!(
      def_opts.connect_options().url(),
      "wss://api.testnet.lighter.xyz/stream"
    );
    assert_eq!(def_opts.session_config(), WsSessionConfig::public_default());
    assert!(!def_opts.is_readonly());

    // Invalid endpoint / transport failure / empty connection auth errors on connect
    let bad_ep_opts = WsClientOptions::mainnet().with_endpoints(
      EndpointOptions::official(Environment::LIGHTER_MAINNET).with_ws_url("https://not-ws.example"),
    );
    let ok_conn = MockWsConnector::new(vec![]);
    assert!(
      SyncWsClient::connect(&ok_conn, &bad_ep_opts)
        .unwrap_err()
        .is_endpoint_config()
    );
    assert!(
      block_on(AsyncWsClient::connect(&ok_conn, &bad_ep_opts))
        .unwrap_err()
        .is_endpoint_config()
    );
    assert!(
      SyncWsClient::connect(&FailingWsConnector, &WsClientOptions::testnet())
        .unwrap_err()
        .is_transport()
    );
    assert!(
      block_on(AsyncWsClient::connect(
        &FailingWsConnector,
        &WsClientOptions::testnet()
      ))
      .unwrap_err()
      .is_transport()
    );
    let empty_auth_opts = WsClientOptions::testnet().with_connection_auth_token("");
    assert!(
      SyncWsClient::connect(&MockWsConnector::new(vec![]), &empty_auth_opts)
        .unwrap_err()
        .is_encode()
    );
    assert!(
      block_on(AsyncWsClient::connect(
        &MockWsConnector::new(vec![]),
        &empty_auth_opts
      ))
      .unwrap_err()
      .is_encode()
    );

    // SyncWsClient: subscribe_with_options, send_tx, send_tx_batch, unsubscribe, Binary/Pong frames,
    // no-ping session timeout branches, and accessors.
    let no_ping_opts = WsClientOptions::testnet()
      .with_session_config(WsSessionConfig::public_default().with_ping_interval_ms(0));
    let sync_conn = MockWsConnector::new(vec![
      Some(WsFrame::Pong(vec![9])),
      Some(WsFrame::Binary(
        br#"{"type":"jsonapi/sendtx","id":"t1","code":200,"tx_hash":"0x1"}"#.to_vec(),
      )),
      Some(WsFrame::Text(
        r#"{"type":"jsonapi/sendtxbatch","id":"b1","code":200,"tx_hash":["0x1"]}"#.to_owned(),
      )),
      None,
    ]);
    let mut sync_ws = SyncWsClient::connect(&sync_conn, &no_ping_opts).unwrap();
    assert!(sync_ws.next_timeout_delay().is_none());
    let _ = sync_ws.session_mut();
    let _ = sync_ws.transport_mut();
    assert!(
      sync_ws
        .subscribe_with_options(
          Subscription::MarketStatsBatch,
          None,
          Some(vec![MarketId::new(0)]),
          Some(true),
        )
        .unwrap()
    );
    sync_ws
      .send_tx(WsSendTxData::new(TxType::L2CancelOrder, r#"{"a":1}"#).with_id("t1"))
      .unwrap();
    sync_ws
      .send_tx_batch(WsSendTxBatchData::new("[15]", "[{}]").with_id("b1"))
      .unwrap();
    assert!(
      sync_ws
        .unsubscribe(&Subscription::MarketStatsBatch)
        .unwrap()
    );
    // Buffered local Unsubscribed event returns immediately on first next_event.
    assert!(matches!(
      sync_ws.next_event(Some(Duration::from_millis(5))).unwrap(),
      Some(WsEvent::Unsubscribed(Subscription::MarketStatsBatch))
    ));
    // Pong skipped, Binary SendTxResponse decoded.
    assert!(matches!(
      sync_ws.next_event(Some(Duration::from_millis(5))).unwrap(),
      Some(WsEvent::SendTxResponse(_))
    ));
    // None user timeout + None session timeout arm -> SendTxBatchResponse.
    assert!(matches!(
      sync_ws.next_event(None).unwrap(),
      Some(WsEvent::SendTxBatchResponse(_))
    ));
    assert!(sync_ws.next_event(None).unwrap().is_none());
    let sync_transport = sync_ws.into_transport();
    assert_eq!(sync_transport.sent.len(), 4);

    // AsyncWsClient: all methods, Binary/Ping/Pong/None frames, tick_timeout, accessors.
    let async_conn = MockWsConnector::new(vec![
      Some(WsFrame::Ping(vec![7])),
      Some(WsFrame::Pong(vec![8])),
      Some(WsFrame::Binary(
        br#"{"type":"jsonapi/sendtx","id":"a1","code":200,"tx_hash":"0x2"}"#.to_vec(),
      )),
      None,
    ]);
    let mut async_ws = block_on(AsyncWsClient::connect(
      &async_conn,
      &WsClientOptions::testnet(),
    ))
    .unwrap();
    assert_eq!(
      async_ws.endpoints().environment(),
      Environment::LIGHTER_TESTNET
    );
    assert!(async_ws.next_timeout_delay().is_some());
    assert!(block_on(async_ws.tick_timeout()).unwrap().is_none());
    let _ = async_ws.session();
    let _ = async_ws.session_mut();
    let _ = async_ws.transport_mut();
    assert!(
      block_on(async_ws.subscribe_with_options(
        Subscription::MarketStatsBatch,
        None,
        Some(vec![MarketId::new(0)]),
        Some(false),
      ))
      .unwrap()
    );
    block_on(
      async_ws.send_tx(WsSendTxData::new(TxType::L2CancelOrder, r#"{"a":1}"#).with_id("a1")),
    )
    .unwrap();
    block_on(async_ws.send_tx_batch(WsSendTxBatchData::new("[15]", "[{}]").with_id("ab1")))
      .unwrap();
    assert!(block_on(async_ws.unsubscribe(&Subscription::MarketStatsBatch)).unwrap());
    assert!(matches!(
      block_on(async_ws.next_event()).unwrap(),
      WsEvent::Unsubscribed(Subscription::MarketStatsBatch)
    ));
    assert!(matches!(
      block_on(async_ws.next_event()).unwrap(),
      WsEvent::SendTxResponse(_)
    ));
    assert!(block_on(async_ws.next_event()).unwrap_err().is_closed());
    let async_transport = async_ws.into_transport();
    assert!(async_transport.sent.contains(&WsFrame::Pong(vec![7])));

    #[cfg(feature = "tungstenite")]
    {
      assert!(
        crate::TungsteniteWsClient::connect_default(&bad_ep_opts)
          .unwrap_err()
          .is_endpoint_config()
      );
    }
    #[cfg(feature = "tokio-tungstenite")]
    {
      assert!(
        block_on(crate::TokioTungsteniteWsClient::connect_default(
          &bad_ep_opts
        ))
        .unwrap_err()
        .is_endpoint_config()
      );
    }
  }

  #[test]
  fn sync_and_async_ws_clients_resubscribe_flushes_frame() {
    // Sync client
    let sync_conn = MockWsConnector::new(vec![]);
    let mut sync_ws = SyncWsClient::connect(&sync_conn, &WsClientOptions::testnet()).unwrap();
    assert!(!sync_ws.resubscribe(&Subscription::AllTrades).unwrap());
    assert!(sync_ws.transport().sent.is_empty());
    assert!(sync_ws.subscribe(Subscription::AllTrades, None).unwrap());
    assert_eq!(sync_ws.transport().sent.len(), 1);
    assert!(sync_ws.resubscribe(&Subscription::AllTrades).unwrap());
    assert_eq!(sync_ws.transport().sent.len(), 2);
    assert_eq!(sync_ws.transport().sent[0], sync_ws.transport().sent[1]);

    // Async client
    let async_conn = MockWsConnector::new(vec![]);
    let mut async_ws = block_on(AsyncWsClient::connect(
      &async_conn,
      &WsClientOptions::testnet(),
    ))
    .unwrap();
    assert!(!block_on(async_ws.resubscribe(&Subscription::AllTrades)).unwrap());
    assert!(async_ws.transport().sent.is_empty());
    assert!(block_on(async_ws.subscribe(Subscription::AllTrades, None)).unwrap());
    assert_eq!(async_ws.transport().sent.len(), 1);
    assert!(block_on(async_ws.resubscribe(&Subscription::AllTrades)).unwrap());
    assert_eq!(async_ws.transport().sent.len(), 2);
    assert_eq!(async_ws.transport().sent[0], async_ws.transport().sent[1]);
  }
}

#[cfg(all(feature = "std", feature = "transport", feature = "serde"))]
mod regression_tests {
  use core::{
    fmt,
    future::Future,
    pin::Pin,
    task::{Context, Poll, Waker},
    time::Duration,
  };
  use std::collections::VecDeque;

  use lightercurl_proto::{
    EncodeError, HttpOperation, NonceError, OptimisticNonceState, SignedTx,
    http::{
      account::GetAccountInactiveOrders,
      tx::{SendTx, SendTxBatch},
    },
    ws::{SubscriptionState, WsEvent, WsOutboundKind, WsSession, WsSessionConfig},
  };
  use lightercurl_types::{
    Decimal,
    enums::TxType,
    ids::{AccountIndex, MarketId, Nonce},
    rest::tx::ReqSendTxBatch,
    ws::{AccountMarketSubscription, Subscription, WsMessage, WsSendTxBatchData, WsSendTxData},
  };
  use tidecurl_transport::{
    AsyncWsConnector, AsyncWsTransport, BoxWsFuture, ResolvedWsConnectOptions, SyncWsConnector,
    SyncWsTransport, WsFrame,
  };

  use crate::ws::{AsyncWsClient, SyncWsClient, WsClientError, WsClientOptions};

  fn block_on<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future = Box::pin(future);
    loop {
      match Pin::as_mut(&mut future).poll(&mut context) {
        Poll::Ready(result) => return result,
        Poll::Pending => std::thread::yield_now(),
      }
    }
  }

  fn signed(index: u32) -> SignedTx {
    SignedTx::new(
      TxType::L2CreateOrder,
      format!(r#"{{"ClientOrderIndex":{index},"Sig":"signed-{index}"}}"#),
    )
  }

  #[test]
  fn typed_batch_rejects_explicit_price_protection() {
    let mut accepted = Vec::new();
    for protection in [false, true] {
      for index in 0..2 {
        let mut transactions = [signed(41), signed(42)];
        transactions[index] = transactions[index]
          .clone()
          .with_price_protection(protection);
        if !matches!(
          SendTxBatch::from_signed_txs(&transactions),
          Err(EncodeError::InvalidInput(_))
        ) {
          accepted.push((index, protection));
        }
      }
    }
    assert!(accepted.is_empty(), "accepted settings: {accepted:?}");
  }

  #[test]
  fn typed_batch_preserves_unset_entries_and_single_flags() {
    let first = r#"{"ClientOrderIndex":41,"Sig":"signed-41"}"#;
    let second = r#"{"ClientOrderIndex":42,"Sig":"signed-42"}"#;
    let batch = SendTxBatch::from_signed_txs(&[signed(41), signed(42)]).unwrap();
    assert_eq!(batch.payload().tx_types(), "[14,14]");
    assert_eq!(
      serde_json::from_str::<Vec<String>>(batch.payload().tx_infos()).unwrap(),
      vec![first.to_owned(), second.to_owned()]
    );
    for protection in [false, true] {
      let transaction = signed(41).with_price_protection(protection);
      let request = SendTx::from(transaction.clone()).encode_request().unwrap();
      let body = core::str::from_utf8(request.body_bytes()).unwrap();
      assert!(body.contains(&format!("price_protection={protection}")));
      assert_eq!(
        transaction.into_ws_request(None).price_protection(),
        Some(protection)
      );
    }
  }

  fn inactive_orders() -> GetAccountInactiveOrders {
    GetAccountInactiveOrders::new(AccountIndex::new(40), 10, "token")
  }

  #[test]
  fn inactive_orders_rejects_start_without_end() {
    assert!(matches!(
      inactive_orders()
        .with_between_timestamps_start_sec(1_792_627_200)
        .encode_request(),
      Err(EncodeError::InvalidInput(_))
    ));
  }

  #[test]
  fn inactive_orders_rejects_end_without_start() {
    assert!(matches!(
      inactive_orders()
        .with_between_timestamps_end_sec(1_792_713_600)
        .encode_request(),
      Err(EncodeError::InvalidInput(_))
    ));
  }

  #[test]
  fn inactive_orders_preserves_absent_and_paired_timestamps() {
    assert_eq!(
      inactive_orders().encode_request().unwrap().path_and_query(),
      "/api/v1/accountInactiveOrders?account_index=40&limit=10"
    );
    assert_eq!(
      inactive_orders()
        .with_between_timestamps_start_sec(1_792_627_200)
        .with_between_timestamps_end_sec(1_792_713_600)
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/accountInactiveOrders?account_index=40&limit=10&between_timestamps=1792627200-1792713600"
    );
  }

  fn batch_arrays(count: usize) -> (String, String) {
    (
      format!(" [ {} ] ", vec!["14"; count].join(", ")),
      format!(" [ {} ] ", vec![r#""{}""#; count].join(", ")),
    )
  }

  fn invalid_batch_arrays() -> Vec<(&'static str, String, String)> {
    let (types_51, infos_51) = batch_arrays(51);
    vec![
      ("malformed types", "[".into(), "[\"{}\"]".into()),
      ("malformed infos", "[14]".into(), "[".into()),
      ("non-array types", "{}".into(), "[\"{}\"]".into()),
      ("non-array infos", "[14]".into(), "{}".into()),
      ("empty arrays", "[]".into(), "[]".into()),
      ("51 entries", types_51, infos_51),
      ("unequal lengths", "[14,15]".into(), "[\"{}\"]".into()),
    ]
  }

  fn unpaced_session() -> WsSession {
    let mut session = WsSession::new(
      WsSessionConfig::public_default()
        .with_ping_interval_ms(0)
        .with_max_outbound_messages_per_minute(0),
    );
    session.handle_connected(0).unwrap();
    session
  }

  #[test]
  fn raw_http_batch_rejects_invalid_shapes_and_counts() {
    let mut accepted = Vec::new();
    for (name, types, infos) in invalid_batch_arrays() {
      let op = SendTxBatch::new(ReqSendTxBatch::new(types, infos));
      if op.encode_request().is_ok() {
        accepted.push(name);
      }
    }
    assert!(accepted.is_empty(), "accepted cases: {accepted:?}");
  }

  #[test]
  fn raw_ws_batch_rejects_invalid_shapes_and_counts_without_queueing() {
    let mut accepted_or_queued = Vec::new();
    for (name, types, infos) in invalid_batch_arrays() {
      let mut session = unpaced_session();
      let accepted = session
        .send_tx_batch(WsSendTxBatchData::new(types, infos))
        .is_ok();
      let queued = session.poll_transmit(0).is_some();
      if accepted || queued {
        accepted_or_queued.push(name);
      }
    }
    assert!(
      accepted_or_queued.is_empty(),
      "accepted or queued cases: {accepted_or_queued:?}"
    );
  }

  fn decode_form_component(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
      match bytes[index] {
        b'%' => {
          let hex = core::str::from_utf8(&bytes[index + 1..index + 3]).unwrap();
          decoded.push(u8::from_str_radix(hex, 16).unwrap());
          index += 3;
        }
        b'+' => {
          decoded.push(b' ');
          index += 1;
        }
        byte => {
          decoded.push(byte);
          index += 1;
        }
      }
    }
    String::from_utf8(decoded).unwrap()
  }

  #[test]
  fn raw_batches_preserve_one_and_fifty_original_entries() {
    for count in [1, 50] {
      let (types, infos) = batch_arrays(count);
      let op = SendTxBatch::new(ReqSendTxBatch::new(types.clone(), infos.clone()));
      let request = op.encode_request().unwrap();
      let body = core::str::from_utf8(request.body_bytes()).unwrap();
      let fields: Vec<_> = body
        .split('&')
        .map(|pair| {
          let (key, value) = pair.split_once('=').unwrap();
          (key, decode_form_component(value))
        })
        .collect();
      assert_eq!(
        fields,
        [("tx_types", types.clone()), ("tx_infos", infos.clone())]
      );

      let mut session = unpaced_session();
      session
        .send_tx_batch(WsSendTxBatchData::new(types.clone(), infos.clone()))
        .unwrap();
      let message = session.poll_transmit(0).unwrap();
      assert_eq!(message.kind(), WsOutboundKind::SendTxBatch);
      let frame: serde_json::Value = serde_json::from_str(message.as_str()).unwrap();
      assert_eq!(frame["data"]["tx_types"].as_str(), Some(types.as_str()));
      assert_eq!(frame["data"]["tx_infos"].as_str(), Some(infos.as_str()));
      assert!(session.poll_transmit(0).is_none());
    }
  }

  fn paced_heartbeat() -> WsSession {
    let mut session = WsSession::new(
      WsSessionConfig::public_default()
        .with_ping_interval_ms(10)
        .with_pong_timeout_ms(15)
        .with_max_outbound_messages_per_minute(1)
        .with_outbound_rate_window_ms(100),
    );
    session.handle_connected(0).unwrap();
    session.subscribe(Subscription::Height, None).unwrap();
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Subscribe
    );
    session.handle_timeout(10);
    assert!(session.poll_transmit(10).is_none());
    session
  }

  fn transmit_delayed_ping(session: &mut WsSession) {
    assert_eq!(session.poll_timeout(), Some(100));
    session.handle_timeout(25);
    assert!(session.poll_event().is_none());
    assert_eq!(session.poll_timeout(), Some(100));
    session.handle_timeout(100);
    assert_eq!(
      session.poll_transmit(100).unwrap().kind(),
      WsOutboundKind::Ping
    );
    assert!(session.poll_transmit(100).is_none());
    assert_eq!(session.poll_timeout(), Some(115));
  }

  #[test]
  fn queued_heartbeat_arms_on_transmit_and_measures_rtt() {
    let mut session = paced_heartbeat();
    transmit_delayed_ping(&mut session);
    session
      .handle_message_str(r#"{"type":"pong"}"#, 105)
      .unwrap();
    assert!(matches!(session.poll_event(), Some(WsEvent::Pong(Some(5)))));
    session.handle_timeout(115);
    assert!(session.poll_event().is_none());
  }

  #[test]
  fn queued_heartbeat_times_out_only_after_transmit() {
    let mut session = paced_heartbeat();
    transmit_delayed_ping(&mut session);
    session.handle_timeout(114);
    assert!(session.poll_event().is_none());
    session.handle_timeout(115);
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::HeartbeatTimeout)
    ));
    session.handle_timeout(116);
    assert!(session.poll_event().is_none());
  }

  #[test]
  fn disconnected_session_discards_queued_ping_and_can_schedule_another() {
    let mut session = paced_heartbeat();
    session.handle_disconnected();
    session.handle_connected(30).unwrap();
    assert_eq!(
      session.poll_transmit(30).unwrap().kind(),
      WsOutboundKind::Subscribe
    );
    assert!(session.poll_transmit(30).is_none());
    session.handle_timeout(40);
    assert!(session.poll_transmit(40).is_none());
    assert_eq!(session.poll_timeout(), Some(130));
    session.handle_timeout(130);
    assert_eq!(
      session.poll_transmit(130).unwrap().kind(),
      WsOutboundKind::Ping
    );
    assert!(session.poll_transmit(130).is_none());
  }

  fn assert_invalid_seed(seed: i64) {
    let mut state = OptimisticNonceState::seeded(Nonce::new(seed));
    let before = state;
    assert_eq!(
      state.allocate_skip(Nonce::new(0)),
      Err(NonceError::Exhausted)
    );
    assert_eq!(state, before);
    assert_eq!(state.allocate(), Err(NonceError::Exhausted));
    assert_eq!(state, before);
  }

  #[test]
  fn skip_allocation_rejects_sentinel_seed_without_mutation() {
    assert_invalid_seed(-1);
  }

  #[test]
  fn skip_allocation_rejects_minimum_seed_without_mutation() {
    assert_invalid_seed(i64::MIN);
  }

  #[test]
  fn skip_allocation_preserves_strict_jump_boundary() {
    let mut accepted = OptimisticNonceState::seeded(Nonce::new(0));
    assert_eq!(
      accepted.allocate_skip(Nonce::new(140_737_488_355_326)),
      Ok(Nonce::new(140_737_488_355_326))
    );
    let mut rejected = OptimisticNonceState::seeded(Nonce::new(0));
    let before = rejected;
    assert_eq!(
      rejected.allocate_skip(Nonce::new(140_737_488_355_327)),
      Err(NonceError::InvalidSkipTarget)
    );
    assert_eq!(rejected, before);
  }

  #[test]
  fn decimal_serde_rejects_rounding_fraction() {
    assert!(serde_json::from_str::<Decimal>(r#""0.12345678901234567890123456789""#).is_err());
  }

  #[test]
  fn decimal_serde_rejects_underflow_fraction() {
    assert!(serde_json::from_str::<Decimal>(r#""0.00000000000000000000000000001""#).is_err());
  }

  #[test]
  fn decimal_serde_requires_string_and_preserves_exact_values() {
    assert!(serde_json::from_str::<Decimal>("1.23").is_err());
    for text in ["1.2300", "184467440737095.53125"] {
      let json = format!("\"{text}\"");
      let decimal: Decimal = serde_json::from_str(&json).unwrap();
      assert_eq!(decimal.to_string(), text);
      assert_eq!(serde_json::to_string(&decimal).unwrap(), json);
    }
  }

  fn account_orders(market: i64, account: i64) -> Subscription {
    Subscription::AccountOrders(AccountMarketSubscription::new(
      MarketId::new(market),
      AccountIndex::new(account),
    ))
  }

  fn account_snapshot(session: &mut WsSession, market: i64, account: i64) {
    let message = format!(
      r#"{{"type":"subscribed/account_orders","channel":"account_orders:{market}","account":{account},"nonce":7,"orders":{{"{market}":[]}}}}"#
    );
    session.handle_message_str(&message, 0).unwrap();
  }

  fn assert_forwarded_snapshot(session: &mut WsSession) {
    assert!(
      matches!(session.poll_event(), Some(WsEvent::Message(message))
      if matches!(*message, WsMessage::SubscribedAccountOrders(_)))
    );
  }

  #[test]
  fn account_order_snapshots_activate_matching_account_in_either_order() {
    for order in [[40, 41], [41, 40]] {
      let mut session = unpaced_session();
      let a = account_orders(0, 40);
      let b = account_orders(0, 41);
      session.subscribe(a.clone(), Some("token".into())).unwrap();
      session.subscribe(b.clone(), Some("token".into())).unwrap();
      for (step, account) in order.into_iter().enumerate() {
        let expected = account_orders(0, account);
        account_snapshot(&mut session, 0, account);
        assert!(matches!(session.poll_event(), Some(WsEvent::Subscribed(sub)) if sub == expected));
        assert_forwarded_snapshot(&mut session);
        assert_eq!(
          session.subscription_state(&expected),
          Some(SubscriptionState::Active)
        );
        if step == 0 {
          let other = if account == 40 { &b } else { &a };
          assert_eq!(
            session.subscription_state(other),
            Some(SubscriptionState::PendingSubscribe)
          );
        }
      }
    }
  }

  #[test]
  fn account_order_snapshot_requires_matching_market_and_account() {
    let mut session = unpaced_session();
    let a = account_orders(0, 40);
    let b = account_orders(0, 41);
    let other_market = account_orders(1, 40);
    for sub in [&a, &b, &other_market] {
      session
        .subscribe(sub.clone(), Some("token".into()))
        .unwrap();
    }
    account_snapshot(&mut session, 0, 42);
    assert_forwarded_snapshot(&mut session);
    for sub in [&a, &b, &other_market] {
      assert_eq!(
        session.subscription_state(sub),
        Some(SubscriptionState::PendingSubscribe)
      );
    }
    account_snapshot(&mut session, 1, 40);
    assert!(matches!(session.poll_event(), Some(WsEvent::Subscribed(sub)) if sub == other_market));
    assert_forwarded_snapshot(&mut session);
    assert_eq!(
      session.subscription_state(&a),
      Some(SubscriptionState::PendingSubscribe)
    );
    assert_eq!(
      session.subscription_state(&b),
      Some(SubscriptionState::PendingSubscribe)
    );
  }

  #[test]
  fn account_order_unsubscribe_keeps_other_account_correlated() {
    for removed in [40, 41] {
      let mut session = unpaced_session();
      let a = account_orders(0, 40);
      let b = account_orders(0, 41);
      session.subscribe(a, Some("token".into())).unwrap();
      session.subscribe(b, Some("token".into())).unwrap();
      let removed_sub = account_orders(0, removed);
      let remaining = account_orders(0, if removed == 40 { 41 } else { 40 });
      assert!(session.unsubscribe(&removed_sub).unwrap());
      assert!(
        matches!(session.poll_event(), Some(WsEvent::Unsubscribed(sub)) if sub == removed_sub)
      );
      account_snapshot(&mut session, 0, if removed == 40 { 41 } else { 40 });
      assert!(matches!(session.poll_event(), Some(WsEvent::Subscribed(sub)) if sub == remaining));
      assert_forwarded_snapshot(&mut session);
      assert_eq!(
        session.subscription_state(&remaining),
        Some(SubscriptionState::Active)
      );
      assert_eq!(session.subscription_state(&removed_sub), None);
    }
  }

  #[derive(Debug, Clone, PartialEq, Eq)]
  struct MockError(&'static str);

  impl fmt::Display for MockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      f.write_str(self.0)
    }
  }

  impl std::error::Error for MockError {}

  #[derive(Debug, Default)]
  struct FaultTransport {
    attempts: Vec<WsFrame>,
    fail_next_write: bool,
    inbound: VecDeque<Result<Option<WsFrame>, MockError>>,
  }

  impl SyncWsTransport for FaultTransport {
    type Error = MockError;

    fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
      self.attempts.push(frame);
      if core::mem::take(&mut self.fail_next_write) {
        Err(MockError("write failed"))
      } else {
        Ok(())
      }
    }

    fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      self.inbound.pop_front().unwrap_or(Ok(None))
    }

    fn close(&mut self) -> Result<(), Self::Error> {
      Ok(())
    }
  }

  impl AsyncWsTransport for FaultTransport {
    type Error = MockError;

    fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      let result = SyncWsTransport::send_frame(self, frame);
      Box::pin(async move { result })
    }

    fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>> {
      let result = SyncWsTransport::read_frame(self, None);
      Box::pin(async move { result })
    }

    fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      Box::pin(async { Ok(()) })
    }
  }

  struct FaultConnector;

  impl SyncWsConnector for FaultConnector {
    type Transport = FaultTransport;

    fn connect(&self, _options: &ResolvedWsConnectOptions) -> Result<Self::Transport, MockError> {
      Ok(FaultTransport::default())
    }
  }

  impl AsyncWsConnector for FaultConnector {
    type Transport = FaultTransport;

    fn connect<'a>(
      &'a self,
      _options: &'a ResolvedWsConnectOptions,
    ) -> BoxWsFuture<'a, Result<Self::Transport, MockError>> {
      Box::pin(async { Ok(FaultTransport::default()) })
    }
  }

  fn driver_options(paced: bool) -> WsClientOptions {
    let config = WsSessionConfig::public_default()
      .with_ping_interval_ms(0)
      .with_max_outbound_messages_per_minute(if paced { 1 } else { 0 })
      .with_outbound_rate_window_ms(86_400_000);
    WsClientOptions::testnet().with_session_config(config)
  }

  fn queue_a(session: &mut WsSession) {
    session
      .send_tx(WsSendTxData::new(TxType::L2CancelOrder, r#"{"a":1}"#).with_id("a"))
      .unwrap();
  }

  fn queue_b(session: &mut WsSession) {
    session
      .send_tx(WsSendTxData::new(TxType::L2CancelOrder, r#"{"b":1}"#).with_id("b"))
      .unwrap();
  }

  fn check_replayed_subscription(attempts: &[WsFrame]) {
    let Some(WsFrame::Text(text)) = attempts.last() else {
      panic!("expected subscription frame")
    };
    let value: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(value["type"], "subscribe");
    assert_eq!(value["channel"], "height");
  }

  fn sync_failed_write(batch: bool) {
    let mut client = SyncWsClient::connect(&FaultConnector, &driver_options(false)).unwrap();
    client.subscribe(Subscription::Height, None).unwrap();
    client.transport_mut().attempts.clear();
    queue_a(client.session_mut());
    client.transport_mut().fail_next_write = true;
    let result = if batch {
      client.send_tx_batch(WsSendTxBatchData::new("[15]", "[\"{}\"]").with_id("b"))
    } else {
      client.send_tx(WsSendTxData::new(TxType::L2CancelOrder, r#"{"b":1}"#).with_id("b"))
    };
    assert!(matches!(
      result,
      Err(WsClientError::Transport(MockError("write failed")))
    ));
    assert!(!client.session().is_connected());
    assert_eq!(client.flush_outbound().unwrap(), 0);
    assert_eq!(client.transport().attempts.len(), 1);
    client.session_mut().handle_connected(0).unwrap();
    assert_eq!(client.flush_outbound().unwrap(), 1);
    assert_eq!(client.transport().attempts.len(), 2);
    check_replayed_subscription(&client.transport().attempts);
  }

  fn async_failed_write(batch: bool) {
    let mut client = block_on(AsyncWsClient::connect(
      &FaultConnector,
      &driver_options(false),
    ))
    .unwrap();
    block_on(client.subscribe(Subscription::Height, None)).unwrap();
    client.transport_mut().attempts.clear();
    queue_a(client.session_mut());
    client.transport_mut().fail_next_write = true;
    let result = if batch {
      block_on(client.send_tx_batch(WsSendTxBatchData::new("[15]", "[\"{}\"]").with_id("b")))
    } else {
      block_on(client.send_tx(WsSendTxData::new(TxType::L2CancelOrder, r#"{"b":1}"#).with_id("b")))
    };
    assert!(matches!(
      result,
      Err(WsClientError::Transport(MockError("write failed")))
    ));
    assert!(!client.session().is_connected());
    assert_eq!(block_on(client.flush_outbound()).unwrap(), 0);
    assert_eq!(client.transport().attempts.len(), 1);
    client.session_mut().handle_connected(0).unwrap();
    assert_eq!(block_on(client.flush_outbound()).unwrap(), 1);
    assert_eq!(client.transport().attempts.len(), 2);
    check_replayed_subscription(&client.transport().attempts);
  }

  #[test]
  fn sync_failed_write_drops_pending_single() {
    sync_failed_write(false);
  }
  #[test]
  fn sync_failed_write_drops_pending_batch() {
    sync_failed_write(true);
  }
  #[test]
  fn async_failed_write_drops_pending_single() {
    async_failed_write(false);
  }
  #[test]
  fn async_failed_write_drops_pending_batch() {
    async_failed_write(true);
  }

  fn prepare_read_failure(transport: &mut FaultTransport, control: bool) {
    transport.attempts.clear();
    if control {
      transport.fail_next_write = true;
      transport
        .inbound
        .push_back(Ok(Some(WsFrame::Ping(vec![1]))));
    } else {
      transport.inbound.push_back(Err(MockError("read failed")));
    }
  }

  fn sync_failed_read_or_control(control: bool) {
    let mut client = SyncWsClient::connect(&FaultConnector, &driver_options(true)).unwrap();
    client.subscribe(Subscription::Height, None).unwrap();
    queue_a(client.session_mut());
    queue_b(client.session_mut());
    prepare_read_failure(client.transport_mut(), control);
    let error = client.next_event(Some(Duration::ZERO)).unwrap_err();
    let expected = if control {
      "write failed"
    } else {
      "read failed"
    };
    assert!(matches!(error, WsClientError::Transport(MockError(message)) if message == expected));
    assert!(!client.session().is_connected());
    assert_eq!(client.flush_outbound().unwrap(), 0);
    assert_eq!(
      client.transport().attempts.len(),
      (if control { 1 } else { 0 })
    );
    client.session_mut().handle_connected(0).unwrap();
    assert_eq!(client.flush_outbound().unwrap(), 1);
    assert_eq!(
      client.transport().attempts.len(),
      (if control { 1 } else { 0 }) + 1
    );
    check_replayed_subscription(&client.transport().attempts);
  }

  fn async_failed_read_or_control(control: bool) {
    let mut client = block_on(AsyncWsClient::connect(
      &FaultConnector,
      &driver_options(true),
    ))
    .unwrap();
    block_on(client.subscribe(Subscription::Height, None)).unwrap();
    queue_a(client.session_mut());
    queue_b(client.session_mut());
    prepare_read_failure(client.transport_mut(), control);
    let error = block_on(client.next_event()).unwrap_err();
    let expected = if control {
      "write failed"
    } else {
      "read failed"
    };
    assert!(matches!(error, WsClientError::Transport(MockError(message)) if message == expected));
    assert!(!client.session().is_connected());
    assert_eq!(block_on(client.flush_outbound()).unwrap(), 0);
    assert_eq!(
      client.transport().attempts.len(),
      (if control { 1 } else { 0 })
    );
    client.session_mut().handle_connected(0).unwrap();
    assert_eq!(block_on(client.flush_outbound()).unwrap(), 1);
    assert_eq!(
      client.transport().attempts.len(),
      (if control { 1 } else { 0 }) + 1
    );
    check_replayed_subscription(&client.transport().attempts);
  }

  #[test]
  fn sync_read_failure_drops_pending_transactions() {
    sync_failed_read_or_control(false);
  }
  #[test]
  fn sync_control_write_failure_drops_pending_transactions() {
    sync_failed_read_or_control(true);
  }
  #[test]
  fn async_read_failure_drops_pending_transactions() {
    async_failed_read_or_control(false);
  }
  #[test]
  fn async_control_write_failure_drops_pending_transactions() {
    async_failed_read_or_control(true);
  }

  #[test]
  fn sync_idle_and_decode_error_preserve_connection_and_queue() {
    let mut client = SyncWsClient::connect(&FaultConnector, &driver_options(true)).unwrap();
    client.subscribe(Subscription::Height, None).unwrap();
    queue_a(client.session_mut());
    assert!(client.next_event(Some(Duration::ZERO)).unwrap().is_none());
    assert!(client.session().is_connected());
    client
      .transport_mut()
      .inbound
      .push_back(Ok(Some(WsFrame::Text("{".into()))));
    assert!(matches!(
      client.next_event(Some(Duration::ZERO)),
      Err(WsClientError::Decode(_))
    ));
    assert!(client.session().is_connected());
    assert_eq!(
      client.session_mut().poll_transmit(u64::MAX).unwrap().kind(),
      WsOutboundKind::SendTx
    );
  }

  #[test]
  fn async_decode_error_preserves_connection_and_queue() {
    let mut client = block_on(AsyncWsClient::connect(
      &FaultConnector,
      &driver_options(true),
    ))
    .unwrap();
    block_on(client.subscribe(Subscription::Height, None)).unwrap();
    queue_a(client.session_mut());
    client
      .transport_mut()
      .inbound
      .push_back(Ok(Some(WsFrame::Text("{".into()))));
    assert!(matches!(
      block_on(client.next_event()),
      Err(WsClientError::Decode(_))
    ));
    assert!(client.session().is_connected());
    assert_eq!(
      client.session_mut().poll_transmit(u64::MAX).unwrap().kind(),
      WsOutboundKind::SendTx
    );
  }
}
