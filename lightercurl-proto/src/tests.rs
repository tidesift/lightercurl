use lightercurl_types::{
  enums::ErrorCode,
  ids::{ChainId, MAX_NONCE, Nonce},
};

use crate::{
  EndpointKind, Environment, Network, NonceError, NonceOutcome, NonceRecoveryAction,
  OptimisticNonceState, RateLimitBudget, RateLimitConfig, VERSION, Venue,
};

#[test]
fn version_and_environments() {
  assert!(!VERSION.is_empty());

  assert_eq!(
    Environment::LIGHTER_MAINNET.chain_id(),
    ChainId::LIGHTER_MAINNET
  );
  assert_eq!(
    Environment::LIGHTER_TESTNET.chain_id(),
    ChainId::LIGHTER_TESTNET
  );
  assert_eq!(
    Environment::ROBINHOOD_MAINNET.chain_id(),
    ChainId::ROBINHOOD_MAINNET
  );
  assert_eq!(
    Environment::ROBINHOOD_TESTNET.chain_id(),
    ChainId::LIGHTER_TESTNET
  );

  assert_ne!(
    Environment::LIGHTER_TESTNET.rest_base_url(),
    Environment::ROBINHOOD_TESTNET.rest_base_url()
  );
  assert_eq!(
    Environment::LIGHTER_MAINNET.http_base_url(EndpointKind::Rest),
    "https://mainnet.zklighter.elliot.ai"
  );
  assert_eq!(
    Environment::LIGHTER_MAINNET.http_base_url(EndpointKind::Explorer),
    "https://explorer.elliot.ai/api"
  );
  assert_eq!(Venue::Robinhood.as_str(), "robinhood");
  assert_eq!(Network::Testnet.as_str(), "testnet");
}

#[test]
fn rate_limit_budget_refill_and_cooldown() {
  let mut budget = RateLimitBudget::new(RateLimitConfig::new(60, 60_000), 1_000);
  assert_eq!(budget.available(1_000), 60);
  assert_eq!(budget.try_acquire(60, 1_000), Ok(()));
  assert_eq!(budget.available(1_000), 0);
  assert_eq!(budget.try_acquire(1, 1_000), Err(1_000));
  assert_eq!(budget.try_acquire(1, 2_000), Ok(()));

  budget.record_rate_limited(2_000, 5_000);
  assert_eq!(budget.cooldown_remaining_ms(4_500), 2_500);
  assert_eq!(budget.available(4_500), 0);
  assert_eq!(budget.try_acquire(1, 4_500), Err(2_500));
  assert_eq!(budget.try_acquire(1, 7_000), Ok(()));
}

#[test]
fn optimistic_nonce_state_lifecycle_and_recovery() {
  let mut state = OptimisticNonceState::uninitialized();
  assert_eq!(state.allocate(), Err(NonceError::Uninitialized));

  state.sync_from_server(Nonce::new(10));
  assert_eq!(state.allocate(), Ok(Nonce::new(10)));
  assert_eq!(state.allocate(), Ok(Nonce::new(11)));
  assert_eq!(state.inflight_count(), 2);

  // Synchronous API rejection rolls back the latest allocation only.
  assert_eq!(
    state.record_outcome(
      Nonce::new(11),
      NonceOutcome::ApiRejected(ErrorCode::INVALID_PARAM)
    ),
    NonceRecoveryAction::RetrySameNonce
  );
  assert_eq!(state.allocate(), Ok(Nonce::new(11)));

  // Sequencer apply-time consumption advances confirmed watermark.
  assert_eq!(
    state.record_outcome(Nonce::new(10), NonceOutcome::Consumed),
    NonceRecoveryAction::Continue
  );
  assert_eq!(state.confirmed_nonce(), Some(Nonce::new(10)));

  // Invalid-nonce error or pre-apply rejection marks state dirty until server resync.
  assert_eq!(
    state.record_outcome(
      Nonce::new(11),
      NonceOutcome::ApiRejected(ErrorCode::INVALID_NONCE)
    ),
    NonceRecoveryAction::ResyncFromServer
  );
  assert!(state.needs_resync());
  assert_eq!(state.allocate(), Err(NonceError::ResyncRequired));

  state.sync_from_server(Nonce::new(12));
  assert_eq!(state.allocate_skip(Nonce::new(15)), Ok(Nonce::new(15)));
  assert_eq!(state.allocate(), Ok(Nonce::new(16)));
  assert_eq!(
    state.allocate_skip(Nonce::new(16)),
    Err(NonceError::InvalidSkipTarget)
  );
  assert_eq!(
    state.allocate_skip(Nonce::new(MAX_NONCE)),
    Err(NonceError::InvalidSkipTarget)
  );

  // Ambiguous timeout requires status inspection before retry.
  assert_eq!(
    state.record_outcome(Nonce::new(16), NonceOutcome::Ambiguous),
    NonceRecoveryAction::QueryStatusBeforeRetry
  );
  assert!(state.needs_resync());
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod heap_tests {
  use super::*;
  use crate::{
    AuthToken, EndpointOptions, EndpointUrlError, EndpointUrlField, Endpoints, KeyNoncePool,
    SignTxRequest, SignedTx,
    http::{EncodedBody, FORM_CONTENT_TYPE, FormBuilder, QueryBuilder},
  };
  use lightercurl_types::{
    enums::TxType,
    ids::{AccountIndex, ApiKeyIndex},
  };

  #[test]
  fn key_nonce_pool_isolates_api_keys() {
    let acc = AccountIndex::new(42);
    let k_quote = ApiKeyIndex::new(4);
    let k_take = ApiKeyIndex::new(5);

    let mut pool = KeyNoncePool::new();
    assert!(pool.is_empty());
    assert_eq!(pool.allocate(acc, k_quote), Err(NonceError::Uninitialized));

    pool.sync_from_server(acc, k_quote, Nonce::new(100));
    pool.sync_from_server(acc, k_take, Nonce::new(1));
    assert_eq!(pool.len(), 2);

    assert_eq!(pool.allocate(acc, k_quote), Ok(Nonce::new(100)));
    assert_eq!(pool.allocate(acc, k_take), Ok(Nonce::new(1)));
    assert_eq!(
      pool.record_outcome(
        acc,
        k_take,
        Nonce::new(1),
        NonceOutcome::SequencerPreApplyRejected(ErrorCode::INVALID_EXPIRE_TIME),
      ),
      Ok(NonceRecoveryAction::ResyncFromServer)
    );
    // Quoting key remains unaffected when taker key needs resync.
    assert_eq!(pool.allocate(acc, k_quote), Ok(Nonce::new(101)));
    assert_eq!(pool.allocate(acc, k_take), Err(NonceError::ResyncRequired));
  }

  #[test]
  fn endpoint_validation_and_ws_query_params() {
    let ep = EndpointOptions::official(Environment::ROBINHOOD_MAINNET)
      .with_rest_base_url("https://proxy.example.com/lighter/")
      .with_ws_url("wss://proxy.example.com/stream")
      .with_explorer_base_url("http://127.0.0.1:8080/api/")
      .resolve()
      .unwrap();

    assert_eq!(ep.chain_id(), ChainId::ROBINHOOD_MAINNET);
    assert_eq!(ep.environment(), Environment::ROBINHOOD_MAINNET);
    assert_eq!(ep.rest_base_url(), "https://proxy.example.com/lighter");
    assert_eq!(ep.ws_url(), "wss://proxy.example.com/stream");
    assert_eq!(ep.explorer_base_url(), "http://127.0.0.1:8080/api");
    assert_eq!(
      ep.rest_endpoint().as_str(),
      "https://proxy.example.com/lighter"
    );
    assert_eq!(ep.ws_endpoint().as_str(), "wss://proxy.example.com/stream");
    assert_eq!(ep.explorer_endpoint().as_str(), "http://127.0.0.1:8080/api");
    assert_eq!(
      ep.join_http_url(EndpointKind::Rest, "/api/v1/orderBooks"),
      "https://proxy.example.com/lighter/api/v1/orderBooks"
    );
    assert_eq!(
      ep.ws_url_with_params(true, Some("1700:42:4:abcd")),
      "wss://proxy.example.com/stream?readonly=true&auth=1700%3A42%3A4%3Aabcd"
    );

    let err = EndpointOptions::official(Environment::LIGHTER_MAINNET)
      .with_rest_base_url("ftp://bad.example")
      .resolve()
      .unwrap_err();
    assert_eq!(err.field(), EndpointUrlField::RestBaseUrl);
    assert_eq!(err.reason(), EndpointUrlError::UnsupportedScheme);

    let err_ws = EndpointOptions::official(Environment::LIGHTER_MAINNET)
      .with_ws_url("https://not-ws.example/stream")
      .resolve()
      .unwrap_err();
    assert_eq!(err_ws.field(), EndpointUrlField::WsUrl);
    assert_eq!(err_ws.reason(), EndpointUrlError::UnsupportedScheme);

    let err_query = EndpointOptions::official(Environment::LIGHTER_MAINNET)
      .with_explorer_base_url("https://explorer.example/api?token=secret")
      .resolve()
      .unwrap_err();
    assert_eq!(err_query.field(), EndpointUrlField::ExplorerBaseUrl);
    assert_eq!(err_query.reason(), EndpointUrlError::QueryNotAllowed);

    let def = Endpoints::default();
    assert_eq!(def.rest_base_url(), "https://mainnet.zklighter.elliot.ai");
    let resolved_official = EndpointOptions::official(Environment::LIGHTER_MAINNET)
      .resolve()
      .unwrap();
    assert_eq!(resolved_official, def);
  }

  #[test]
  fn auth_token_redaction_and_signed_tx_conversions() {
    let token = AuthToken::try_new("1735689600:42:4:deadbeef").unwrap();
    assert_eq!(token.as_str(), "1735689600:42:4:deadbeef");
    assert_eq!(std::format!("{token:?}"), "AuthToken([REDACTED])");
    assert!(AuthToken::try_new("").is_err());
    assert!(AuthToken::try_new("bad token").is_err());

    let req = SignTxRequest::new(
      ChainId::LIGHTER_MAINNET,
      AccountIndex::new(42),
      ApiKeyIndex::new(4),
      Nonce::new(7),
      1_735_689_600_000,
      TxType::L2CreateOrder,
      r#"{"MarketIndex":0}"#,
    )
    .with_price_protection(true);
    assert_eq!(req.price_protection(), Some(true));

    let signed =
      SignedTx::new(TxType::L2CreateOrder, r#"{"Sig":"abc"}"#).with_price_protection(false);
    let rest = signed.clone().into_rest_request();
    assert_eq!(rest.tx_type(), TxType::L2CreateOrder);
    assert_eq!(rest.price_protection(), Some(false));
    let ws = signed.into_ws_request(Some("req-1".into()));
    assert_eq!(ws.id(), Some("req-1"));
    assert_eq!(ws.price_protection(), Some(false));
  }

  #[test]
  fn query_and_form_builders_percent_encode() {
    let mut qb = QueryBuilder::new("/api/v1/trades");
    qb.push_str("cursor", "a+b/c=d");
    qb.push_bool("flag", true);
    assert_eq!(qb.finish(), "/api/v1/trades?cursor=a%2Bb%2Fc%3Dd&flag=true");

    let mut form = FormBuilder::new();
    form.push_display("tx_type", 14);
    form.push_str("tx_info", r#"{"a":1}"#);
    let body = form.finish();
    assert_eq!(body.content_type(), Some(FORM_CONTENT_TYPE));
    assert_eq!(
      core::str::from_utf8(body.as_bytes()).unwrap(),
      "tx_type=14&tx_info=%7B%22a%22%3A1%7D"
    );
    assert!(!body.is_empty());
    assert!(EncodedBody::Empty.is_empty());
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_proto_tests {
  use core::str::FromStr;

  use alloy_primitives::Address;
  use lightercurl_types::{
    Decimal,
    enums::{CandleResolution, ErrorCode, MarketKind, TxType},
    ids::{AccountIndex, ApiKeyIndex, BatchNumber, BlockHeight, MarketId, Nonce},
    ws::{Subscription, WsMessage, WsOrderBookUpdate},
  };

  use crate::{
    DecodeError, EncodeError, EndpointKind, Environment, HttpMethod, HttpOperation, SignedTx,
    http::{
      account::{GetAccount, GetAccountActiveOrders, GetAccountLimits, GetApiKeys, GetNextNonce},
      explorer::{GetExplorerBatch, GetExplorerBlock, GetExplorerMarkets},
      market::{GetCandles, GetFundingRates, GetOrderBookOrders, GetOrderBooks},
      system::{GetContractAddress, GetStatus, GetSystemConfig},
      tx::{GetTx, SendTx, SendTxBatch},
    },
    ws::{
      L2BookError, L2BookState, SubscriptionState, WsEvent, WsOutboundKind, WsSession,
      WsSessionConfig,
    },
  };

  #[test]
  fn http_operations_encode_and_decode_live_shapes() {
    let req = GetStatus.encode_request().unwrap();
    assert_eq!(req.method(), HttpMethod::Get);
    assert_eq!(req.endpoint(), EndpointKind::Rest);
    assert_eq!(
      req.url(Environment::LIGHTER_MAINNET),
      "https://mainnet.zklighter.elliot.ai/"
    );
    let status = GetStatus
      .decode_response(
        200,
        br#"{"status":200,"network_id":1,"timestamp":1735689600}"#,
      )
      .unwrap();
    assert_eq!(status.status(), 200);

    let info_req = GetContractAddress.encode_request().unwrap();
    assert_eq!(info_req.path_and_query(), "/info");

    // Enveloped error on HTTP 200 decodes cleanly into DecodeError::Api.
    let err = GetSystemConfig
      .decode_response(200, br#"{"code":21104,"message":"invalid nonce"}"#)
      .unwrap_err();
    let api_err = err.try_unwrap_api().unwrap();
    assert_eq!(api_err.code(), ErrorCode::INVALID_NONCE);
    assert_eq!(api_err.message(), "invalid nonce");

    // Non-2xx non-JSON error falls back to HttpStatusError.
    let err = GetFundingRates
      .decode_response(502, b"Bad Gateway")
      .unwrap_err();
    let http_err = err.try_unwrap_http_status().unwrap();
    assert_eq!(http_err.status(), 502);
    assert_eq!(http_err.body(), "Bad Gateway");

    // Codec encode/decode helpers round-trip via DefaultJsonCodec.
    let raw_json = crate::http::encode_json(&42u64).unwrap();
    assert_eq!(crate::http::decode_json::<u64>(&raw_json).unwrap(), 42);
    let bad_json = crate::http::decode_json::<u64>(b"not-json").unwrap_err();
    assert!(bad_json.is_json());
    let exp_http_err = GetExplorerMarkets
      .decode_response(503, b"service unavailable")
      .unwrap_err();
    assert_eq!(exp_http_err.try_unwrap_http_status().unwrap().status(), 503);
    assert!(
      GetStatus
        .decode_response(400, br#"{"code":21104,"message":"bad nonce"}"#)
        .unwrap_err()
        .is_api()
    );
    assert!(
      GetStatus
        .decode_response(200, b"not-json")
        .unwrap_err()
        .is_json()
    );
    assert!(
      GetExplorerMarkets
        .decode_response(200, br#"{"error":"boom"}"#)
        .unwrap_err()
        .is_explorer()
    );
    assert!(
      GetExplorerMarkets
        .decode_response(200, b"not-json")
        .unwrap_err()
        .is_json()
    );
    let log_req = crate::http::explorer::GetExplorerLog::new("a/b")
      .encode_request()
      .unwrap();
    assert_eq!(log_req.path_and_query(), "/logs/a%2Fb");
    let acct_logs_req = crate::http::explorer::GetExplorerAccountLogs::new("0x1/2")
      .with_limit(5)
      .encode_request()
      .unwrap();
    assert_eq!(
      acct_logs_req.path_and_query(),
      "/accounts/0x1%2F2/logs?limit=5"
    );
    assert!(matches!(
      crate::ws::decode_ws_message(br#"{"type":"pong"}"#).unwrap(),
      WsMessage::Pong
    ));

    let ob_req = GetOrderBooks::all()
      .with_filter(MarketKind::Perps)
      .encode_request()
      .unwrap();
    assert_eq!(ob_req.path_and_query(), "/api/v1/orderBooks?filter=perps");

    assert!(
      GetOrderBookOrders::new(MarketId::new(0), 0)
        .encode_request()
        .is_err()
    );
    let candles_req = GetCandles::new(
      MarketId::new(0),
      CandleResolution::OneHour,
      1_700_000_000_000,
      1_700_003_600_000,
      10,
    )
    .encode_request()
    .unwrap();
    assert_eq!(
      candles_req.path_and_query(),
      "/api/v1/candles?market_id=0&resolution=1h&start_timestamp=1700000000000&end_timestamp=1700003600000&count_back=10"
    );

    let acc_req = GetAccount::by_l1_address(Address::ZERO)
      .encode_request()
      .unwrap();
    assert_eq!(
      acc_req.path_and_query(),
      "/api/v1/account?by=l1_address&value=0x0000000000000000000000000000000000000000"
    );

    let keys_req = GetApiKeys::all(AccountIndex::new(42))
      .encode_request()
      .unwrap();
    assert_eq!(
      keys_req.path_and_query(),
      "/api/v1/apikeys?account_index=42&api_key_index=255"
    );

    assert!(
      GetNextNonce::new(AccountIndex::new(42), ApiKeyIndex::NIL)
        .encode_request()
        .is_err()
    );
    let nonce_req = GetNextNonce::new(AccountIndex::new(42), ApiKeyIndex::new(4))
      .encode_request()
      .unwrap();
    assert_eq!(
      nonce_req.path_and_query(),
      "/api/v1/nextNonce?account_index=42&api_key_index=4"
    );

    assert!(matches!(
      GetAccountLimits::new(AccountIndex::new(42), "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let orders_req =
      GetAccountActiveOrders::new(AccountIndex::new(42), MarketId::new(0), "1700:42:4:sig")
        .encode_request()
        .unwrap();
    assert_eq!(orders_req.auth_token(), Some("1700:42:4:sig"));

    // SendTx form encoding & SendTxBatch weight scaling.
    let send_req = SendTx::from(
      SignedTx::new(TxType::L2CreateOrder, r#"{"Sig":"00"}"#).with_price_protection(true),
    )
    .encode_request()
    .unwrap();
    assert_eq!(send_req.method(), HttpMethod::Post);
    assert_eq!(
      send_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    let send_body = core::str::from_utf8(send_req.body_bytes()).unwrap();
    assert!(send_body.contains("tx_type=14"));
    assert!(send_body.contains("price_protection=true"));

    let batch = SendTxBatch::from_signed_txs(&[
      SignedTx::new(TxType::L2CreateOrder, r#"{"a":1}"#),
      SignedTx::new(TxType::L2CancelOrder, r#"{"b":2}"#),
    ])
    .unwrap();
    assert_eq!(batch.weight(), 2);
    let batch_req = batch.encode_request().unwrap();
    assert_eq!(batch_req.weight(), 2);

    let tx_req = GetTx::by_hash("deadbeef").encode_request().unwrap();
    assert_eq!(tx_req.path_and_query(), "/api/v1/tx?by=hash&value=deadbeef");

    // Explorer routing & error decoding.
    let block_req = GetExplorerBlock::new(BlockHeight::new(123))
      .encode_request()
      .unwrap();
    assert_eq!(
      block_req.url(Environment::LIGHTER_MAINNET),
      "https://explorer.elliot.ai/api/blocks/123"
    );
    let batch_exp = GetExplorerBatch::new(BatchNumber::new(7))
      .encode_request()
      .unwrap();
    assert_eq!(batch_exp.path_and_query(), "/batches/7");
    let exp_err = GetExplorerMarkets
      .decode_response(404, br#"{"error":"not found"}"#)
      .unwrap_err();
    assert!(matches!(exp_err, DecodeError::Explorer(msg) if msg.as_str() == "not found"));
  }

  #[test]
  fn l2_book_state_snapshot_delta_delete_and_nonce_gap() {
    let snap: WsOrderBookUpdate = serde_json::from_str(
      r#"{
        "channel":"order_book:0",
        "offset":10,
        "timestamp":1735689600000,
        "order_book":{
          "code":0,
          "asks":[{"price":"101.50","size":"2.0"},{"price":"101.00","size":"1.5"}],
          "bids":[{"price":"99.50","size":"3.0"},{"price":"100.00","size":"4.0"}],
          "offset":10,
          "nonce":100
        }
      }"#,
    )
    .unwrap();

    let mut book = L2BookState::from_snapshot(MarketId::new(0), &snap).unwrap();
    assert_eq!(
      book.best_bid().unwrap().price(),
      Decimal::from_str("100.00").unwrap()
    );
    assert_eq!(
      book.best_ask().unwrap().price(),
      Decimal::from_str("101.00").unwrap()
    );
    assert_eq!(book.spread(), Some(Decimal::from_str("1.00").unwrap()));
    assert_eq!(book.mid_price(), Some(Decimal::from_str("100.50").unwrap()));

    let delta: WsOrderBookUpdate = serde_json::from_str(
      r#"{
        "channel":"order_book:0",
        "offset":11,
        "timestamp":1735689600050,
        "order_book":{
          "code":0,
          "asks":[{"price":"101.00","size":"0"},{"price":"101.25","size":"5.0"}],
          "bids":[{"price":"100.50","size":"1.0"}],
          "offset":11,
          "begin_nonce":100,
          "nonce":105
        }
      }"#,
    )
    .unwrap();
    book.apply_update(&delta).unwrap();
    assert_eq!(book.last_nonce(), Nonce::new(105));
    assert_eq!(
      book.best_bid().unwrap().price(),
      Decimal::from_str("100.50").unwrap()
    );
    assert_eq!(
      book.best_ask().unwrap().price(),
      Decimal::from_str("101.25").unwrap()
    );
    assert_eq!(book.asks().len(), 2);

    // Nonce discontinuity fails atomically without mutating levels.
    let bad_delta: WsOrderBookUpdate = serde_json::from_str(
      r#"{
        "channel":"order_book:0",
        "offset":12,
        "timestamp":1735689600100,
        "order_book":{
          "code":0,
          "asks":[],
          "bids":[{"price":"100.50","size":"0"}],
          "offset":12,
          "begin_nonce":106,
          "nonce":110
        }
      }"#,
    )
    .unwrap();
    let err = book.apply_update(&bad_delta).unwrap_err();
    assert!(matches!(err, L2BookError::NonceGap(gap) if gap.expected() == Nonce::new(105)));
    assert_eq!(
      book.best_bid().unwrap().price(),
      Decimal::from_str("100.50").unwrap()
    );
  }

  #[test]
  fn ws_session_subscribe_ack_reconnect_heartbeat_and_draining() {
    let mut session = WsSession::new(
      WsSessionConfig::public_default()
        .with_ping_interval_ms(10_000)
        .with_pong_timeout_ms(3_000),
    );
    session.set_connection_auth("1700:42:4:conn").unwrap();

    // Private channel without auth token is rejected locally.
    assert!(matches!(
      session.subscribe(Subscription::AccountTx(AccountIndex::new(42)), None),
      Err(EncodeError::MissingAuth)
    ));

    let ob_sub = Subscription::OrderBook(MarketId::new(0));
    assert!(session.subscribe(ob_sub.clone(), None).unwrap());
    assert!(!session.subscribe(ob_sub.clone(), None).unwrap());
    assert_eq!(
      session.subscription_state(&ob_sub),
      Some(SubscriptionState::PendingSubscribe)
    );

    // Connect triggers automatic auth + subscription replay.
    session.handle_connected(1_000).unwrap();
    let first = session.poll_transmit(1_000).unwrap();
    assert_eq!(first.kind(), WsOutboundKind::Auth);
    let second = session.poll_transmit(1_000).unwrap();
    assert_eq!(second.kind(), WsOutboundKind::Subscribe);
    assert!(second.as_str().contains("order_book/0"));

    // Server greeting, authenticated, and subscribed/order_book snapshot.
    session
      .handle_message_str(r#"{"type":"connected","session_id":"s1"}"#, 1_100)
      .unwrap();
    session
      .handle_message_str(r#"{"type":"authenticated"}"#, 1_150)
      .unwrap();
    assert!(session.is_authenticated());
    session
      .handle_message_str(
        r#"{"type":"subscribed/order_book","channel":"order_book:0","offset":1,"timestamp":1200,"order_book":{"code":0,"asks":[],"bids":[],"offset":1,"nonce":5}}"#,
        1_200,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&ob_sub),
      Some(SubscriptionState::Active)
    );

    assert!(matches!(session.poll_event(), Some(WsEvent::Connected(_))));
    assert!(matches!(session.poll_event(), Some(WsEvent::Authenticated)));
    assert!(matches!(session.poll_event(), Some(WsEvent::Subscribed(s)) if s == ob_sub));
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Message(m)) if matches!(*m, WsMessage::SubscribedOrderBook(_))
    ));

    // Server ping immediately queues prioritized Pong reply.
    session
      .handle_message_str(r#"{"type":"ping"}"#, 2_000)
      .unwrap();
    let pong = session.poll_transmit(2_000).unwrap();
    assert_eq!(pong.kind(), WsOutboundKind::Pong);
    assert_eq!(pong.as_str(), r#"{"type":"pong"}"#);

    // Idle timeout schedules client ping, then pong computes RTT.
    assert_eq!(session.poll_timeout(), Some(12_000));
    session.handle_timeout(12_000);
    let ping = session.poll_transmit(12_000).unwrap();
    assert_eq!(ping.kind(), WsOutboundKind::Ping);
    assert_eq!(session.poll_timeout(), Some(15_000));
    session
      .handle_message_str(r#"{"type":"pong"}"#, 12_250)
      .unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Pong(Some(250)))
    ));

    // Server shutdown draining notification.
    session
      .handle_message_str(r#"{"type":"shutdown","close_in_ms":8000}"#, 13_000)
      .unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::ServerDraining(s)) if s.close_in_ms() == 8_000
    ));

    // SendTx over WS encodes tx_info as a JSON object and decodes the acceptance reply.
    session
      .send_tx(
        SignedTx::new(
          TxType::L2CancelAllOrders,
          r#"{"AccountIndex":42,"ApiKeyIndex":4,"TimeInForce":0,"Time":0,"ExpiredAt":1796625000000,"Nonce":9,"Sig":"aa"}"#,
        )
        .with_price_protection(true)
        .into_ws_request(Some("tx-1".into())),
      )
      .unwrap();
    let tx_frame = session.poll_transmit(13_100).unwrap();
    assert_eq!(tx_frame.kind(), WsOutboundKind::SendTx);
    let tx_val: serde_json::Value = serde_json::from_str(tx_frame.as_str()).unwrap();
    assert!(tx_val["data"]["tx_info"].is_object());
    assert_eq!(tx_val["data"]["tx_info"]["Nonce"], 9);

    session
      .handle_message_str(
        r#"{"type":"jsonapi/sendtx","id":"tx-1","code":200,"tx_hash":"0xabc123","predicted_execution_time_ms":1797646532844}"#,
        13_150,
      )
      .unwrap();
    let tx_ack = session
      .poll_event()
      .unwrap()
      .try_unwrap_send_tx_response()
      .unwrap();
    assert_eq!(tx_ack.id(), Some("tx-1"));
    assert_eq!(tx_ack.code(), ErrorCode::OK);
    assert_eq!(tx_ack.tx_hash(), "0xabc123");
    assert_eq!(
      tx_ack.predicted_execution_time_ms(),
      Some(1_797_646_532_844)
    );

    // Unsubscribe emits one local event; server `unsubscribed` ack is accepted without duplicating
    // events and a delayed ack after resubscription does not clear the new subscription.
    assert!(session.unsubscribe(&ob_sub).unwrap());
    let unsub_frame = session.poll_transmit(13_200).unwrap();
    assert_eq!(unsub_frame.kind(), WsOutboundKind::Unsubscribe);
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Unsubscribed(s)) if s == ob_sub
    ));
    session
      .handle_message_str(
        r#"{"type":"unsubscribed","channel":"order_book:0"}"#,
        13_250,
      )
      .unwrap();
    assert!(session.poll_event().is_none());

    // Resubscribe immediately, then receive a delayed `unsubscribed` ack from an earlier request.
    assert!(session.subscribe(ob_sub.clone(), None).unwrap());
    assert_eq!(
      session.subscription_state(&ob_sub),
      Some(SubscriptionState::PendingSubscribe)
    );
    let _resub_frame = session.poll_transmit(13_300).unwrap();
    session
      .handle_message_str(
        r#"{"type":"unsubscribed","channel":"order_book:0"}"#,
        13_350,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&ob_sub),
      Some(SubscriptionState::PendingSubscribe)
    );
    assert!(session.poll_event().is_none());
    session
      .handle_message_str(
        r#"{"type":"subscribed/order_book","channel":"order_book:0","offset":2,"timestamp":13400,"order_book":{"code":0,"asks":[],"bids":[],"offset":2,"nonce":6}}"#,
        13_400,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&ob_sub),
      Some(SubscriptionState::Active)
    );
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Subscribed(s)) if s == ob_sub
    ));
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Message(m)) if matches!(*m, WsMessage::SubscribedOrderBook(_))
    ));

    // Disconnect preserves subscriptions for automatic replay on reconnect.
    session.handle_disconnected();
    assert_eq!(
      session.subscription_state(&ob_sub),
      Some(SubscriptionState::PendingSubscribe)
    );
    session.handle_connected(20_000).unwrap();
    assert_eq!(
      session.poll_transmit(20_000).unwrap().kind(),
      WsOutboundKind::Auth
    );
    assert_eq!(
      session.poll_transmit(20_000).unwrap().kind(),
      WsOutboundKind::Subscribe
    );
  }
}
