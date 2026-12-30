use lightercurl_types::{
  enums::ErrorCode,
  ids::{ChainId, MAX_NONCE, Nonce},
};

use crate::{
  DEFAULT_BUILDER_WEIGHT_LIMIT, DEFAULT_PREMIUM_WEIGHT_LIMIT,
  DEFAULT_ROBINHOOD_BUILDER_WEIGHT_LIMIT, DEFAULT_ROBINHOOD_PLUS_WEIGHT_LIMIT,
  DEFAULT_STANDARD_MIN_WEIGHT, DEFAULT_WINDOW_MS, EndpointKind, Environment, Network, NonceError,
  NonceOutcome, NonceRecoveryAction, OptimisticNonceState, RateLimitBudget, RateLimitConfig,
  VERSION, Venue,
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
  for env in [
    Environment::LIGHTER_MAINNET,
    Environment::LIGHTER_TESTNET,
    Environment::ROBINHOOD_MAINNET,
    Environment::ROBINHOOD_TESTNET,
  ] {
    assert!(!env.rest_base_url().is_empty());
    assert!(!env.ws_url().is_empty());
    assert!(!env.explorer_base_url().is_empty());
    assert_eq!(env.http_base_url(EndpointKind::Rest), env.rest_base_url());
    assert_eq!(
      env.http_base_url(EndpointKind::Explorer),
      env.explorer_base_url()
    );
  }
}

#[test]
fn rate_limit_budget_edge_cases() {
  let cfg = RateLimitConfig::default();
  assert_eq!(cfg, RateLimitConfig::standard_default());
  assert_eq!(cfg.max_weight(), DEFAULT_PREMIUM_WEIGHT_LIMIT);
  assert_eq!(cfg.window_ms(), DEFAULT_WINDOW_MS);
  assert_eq!(cfg.min_weight(), DEFAULT_STANDARD_MIN_WEIGHT);

  let mut std_b = RateLimitBudget::with_standard_defaults(0);
  assert_eq!(std_b.available(0), 24_000);
  // Zero-weight requests stay free even when `min_weight` is non-zero.
  assert_eq!(std_b.try_acquire(0, 0), Ok(()));
  assert_eq!(std_b.available(0), 24_000);

  let mut prem_b = RateLimitBudget::with_premium_defaults(0);
  assert_eq!(prem_b.config().min_weight(), 0);
  assert_eq!(prem_b.available(0), DEFAULT_PREMIUM_WEIGHT_LIMIT);

  let mut builder_b = RateLimitBudget::with_builder_defaults(0);
  assert_eq!(builder_b.config(), RateLimitConfig::builder_default());
  assert_eq!(builder_b.config().min_weight(), 0);
  assert_eq!(builder_b.available(0), DEFAULT_BUILDER_WEIGHT_LIMIT);

  let mut rh_builder_b = RateLimitBudget::with_robinhood_builder_defaults(0);
  assert_eq!(
    rh_builder_b.config(),
    RateLimitConfig::robinhood_builder_default()
  );
  assert_eq!(rh_builder_b.config().min_weight(), 0);
  assert_eq!(
    rh_builder_b.available(0),
    DEFAULT_ROBINHOOD_BUILDER_WEIGHT_LIMIT
  );

  let mut rh_plus_b = RateLimitBudget::with_robinhood_plus_defaults(0);
  assert_eq!(
    rh_plus_b.config(),
    RateLimitConfig::robinhood_plus_default()
  );
  assert_eq!(rh_plus_b.config().min_weight(), 0);
  assert_eq!(rh_plus_b.available(0), DEFAULT_ROBINHOOD_PLUS_WEIGHT_LIMIT);

  // `RateLimitConfig::new` defaults `min_weight` to 0 and supports `with_min_weight`.
  let custom = RateLimitConfig::new(1_000, 10_000);
  assert_eq!(custom.min_weight(), 0);
  assert_eq!(custom.with_min_weight(250).min_weight(), 250);

  // window_ms == 0 normalizes to 1ms; max_weight == 0 always rejects.
  let mut zero_w = RateLimitBudget::new(RateLimitConfig::new(0, 0), 10);
  assert_eq!(zero_w.config().window_ms(), 1);
  assert_eq!(zero_w.try_acquire(1, 10), Err(1));
  // Shorter cooldown does not shorten an already longer cooldown.
  std_b.record_rate_limited(100, 10_000);
  std_b.record_rate_limited(100, 1_000);
  assert_eq!(std_b.cooldown_remaining_ms(100), 10_000);
}

#[test]
fn optimistic_nonce_state_exhaustion_and_edge_cases() {
  // Uninitialized allocate_skip & rollback_last
  let mut uninit = OptimisticNonceState::uninitialized();
  assert_eq!(
    uninit.allocate_skip(Nonce::new(5)),
    Err(NonceError::Uninitialized)
  );
  assert_eq!(
    uninit.rollback_last(Nonce::new(0)),
    Err(NonceError::RollbackMismatch)
  );

  // Negative/exhausted nonce
  let mut neg = OptimisticNonceState::seeded(Nonce::NIL);
  assert_eq!(neg.allocate(), Err(NonceError::Exhausted));

  // Allocate & rollback at MAX_NONCE boundary
  let mut at_max = OptimisticNonceState::seeded(Nonce::new(MAX_NONCE));
  assert_eq!(at_max.allocate(), Ok(Nonce::new(MAX_NONCE)));
  assert_eq!(at_max.allocate(), Err(NonceError::Uninitialized));
  assert_eq!(
    at_max.rollback_last(Nonce::new(MAX_NONCE - 1)),
    Err(NonceError::RollbackMismatch)
  );
  assert_eq!(at_max.rollback_last(Nonce::new(MAX_NONCE)), Ok(()));
  assert_eq!(at_max.allocate(), Ok(Nonce::new(MAX_NONCE)));

  // allocate_skip reaching MAX_NONCE and out-of-range targets
  let mut near_max = OptimisticNonceState::seeded(Nonce::new(MAX_NONCE - 5));
  assert_eq!(
    near_max.allocate_skip(Nonce::new(MAX_NONCE + 1)),
    Err(NonceError::InvalidSkipTarget)
  );
  assert_eq!(
    near_max.allocate_skip(Nonce::new(MAX_NONCE)),
    Ok(Nonce::new(MAX_NONCE))
  );
  assert_eq!(near_max.next_nonce(), None);

  // Older Consumed nonce does not regress confirmed_nonce; ApiRejected on stale nonce or
  // NON_INCREASING_NONCE / ACCOUNT_NONCE_NOT_FOUND triggers resync; ResyncRequired on skip.
  let mut state = OptimisticNonceState::seeded(Nonce::new(10));
  assert_eq!(state.allocate(), Ok(Nonce::new(10)));
  assert_eq!(state.allocate(), Ok(Nonce::new(11)));
  assert_eq!(
    state.record_outcome(Nonce::new(11), NonceOutcome::Consumed),
    NonceRecoveryAction::Continue
  );
  assert_eq!(
    state.record_outcome(Nonce::new(10), NonceOutcome::Consumed),
    NonceRecoveryAction::Continue
  );
  assert_eq!(state.confirmed_nonce(), Some(Nonce::new(11)));

  assert_eq!(
    state.record_outcome(
      Nonce::new(9),
      NonceOutcome::ApiRejected(ErrorCode::INVALID_PARAM)
    ),
    NonceRecoveryAction::ResyncFromServer
  );
  assert_eq!(
    state.allocate_skip(Nonce::new(20)),
    Err(NonceError::ResyncRequired)
  );

  for code in [
    ErrorCode::NON_INCREASING_NONCE,
    ErrorCode::ACCOUNT_NONCE_NOT_FOUND,
  ] {
    state.sync_from_server(Nonce::new(20));
    let n = state.allocate().unwrap();
    assert_eq!(
      state.record_outcome(n, NonceOutcome::ApiRejected(code)),
      NonceRecoveryAction::ResyncFromServer
    );
  }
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
    AuthToken, AuthTokenSource, EncodeError, EncodedRequest, EndpointOptions, EndpointUrlError,
    EndpointUrlField, Endpoints, KeyNoncePool, SignTxRequest, SignedTx,
    http::{EncodedBody, FORM_CONTENT_TYPE, FormBuilder, QueryBuilder},
  };
  use lightercurl_types::{
    Utf8Bytes,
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
    assert!(pool.get(acc, k_quote).is_some());
    assert!(pool.get(acc, ApiKeyIndex::new(99)).is_none());
    assert_eq!(
      pool.record_outcome(
        acc,
        ApiKeyIndex::new(99),
        Nonce::new(1),
        NonceOutcome::Consumed
      ),
      Err(NonceError::Uninitialized)
    );
    pool.sync_from_server(acc, k_take, Nonce::new(2));
    assert_eq!(pool.allocate(acc, k_take), Ok(Nonce::new(2)));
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
    assert_eq!(token.to_utf8_bytes().as_str(), "1735689600:42:4:deadbeef");
    assert_eq!(
      token.clone().into_inner().as_str(),
      "1735689600:42:4:deadbeef"
    );
    assert_eq!(std::format!("{token:?}"), "AuthToken([REDACTED])");
    assert!(AuthToken::try_new("").is_err());
    let space_err = AuthToken::try_new("bad token").unwrap_err();
    let newline_err = AuthToken::try_new("bad\ntoken").unwrap_err();
    let tab_err = AuthToken::try_new("bad\ttoken").unwrap_err();
    assert!(matches!(space_err, EncodeError::InvalidInput(_)));
    assert_eq!(space_err, newline_err);
    assert_eq!(space_err, tab_err);

    // Unchecked `From` impls accept `&str` (including non-static slices), `String`, and `Utf8Bytes`,
    // deferring validation to request encoding while always redacting `Debug`.
    let owned = std::string::String::from("do-not-print-me");
    let from_slice = AuthToken::from(owned.as_str());
    let from_string = AuthToken::from(owned.clone());
    let from_utf8 = AuthToken::from(Utf8Bytes::copy_from_str(owned.as_str()));
    assert_eq!(from_slice, from_string);
    assert_eq!(from_slice, from_utf8);
    assert_eq!(std::format!("{from_slice:?}"), "AuthToken([REDACTED])");
    assert!(!std::format!("{from_slice:?}").contains("do-not-print-me"));

    // `AuthTokenSource` flows directly into operations and `Authenticated` without conversion.
    struct StaticTokenSource(AuthToken);
    impl AuthTokenSource for StaticTokenSource {
      fn auth_token(&mut self, _now_sec: i64) -> Result<AuthToken, EncodeError> {
        Ok(self.0.clone())
      }
    }
    let mut source = StaticTokenSource(AuthToken::try_new(owned.as_str()).unwrap());
    let acc = AccountIndex::new(42);
    let from_source_op =
      crate::http::account::GetAccountLimits::new(acc, source.auth_token(0).unwrap());
    assert_eq!(from_source_op.auth_token().as_str(), "do-not-print-me");
    assert!(!std::format!("{from_source_op:?}").contains("do-not-print-me"));

    // Centralized validation in `EncodedRequest::with_auth_token` and `with_opt_auth_token`.
    let base_req = || EncodedRequest::get(EndpointKind::Rest, "/api/v1/accountLimits", 300);
    let attached = base_req().with_auth_token(from_slice.clone()).unwrap();
    assert_eq!(
      attached.auth_token().map(AuthToken::as_str),
      Some("do-not-print-me")
    );
    let attached_dbg = std::format!("{attached:?}");
    assert!(!attached_dbg.contains("do-not-print-me"));
    assert!(attached_dbg.contains("AuthToken([REDACTED])"));

    assert_eq!(
      base_req().with_auth_token(""),
      Err(EncodeError::MissingAuth)
    );
    assert_eq!(base_req().with_auth_token(" "), Err(space_err.clone()));
    assert_eq!(
      base_req().with_auth_token("bad token"),
      Err(space_err.clone())
    );
    assert_eq!(
      base_req().with_auth_token("bad\ttoken"),
      Err(space_err.clone())
    );
    assert_eq!(
      base_req().with_auth_token("bad\ntoken"),
      Err(space_err.clone())
    );
    assert_eq!(
      base_req().with_auth_token("bad\rtoken"),
      Err(space_err.clone())
    );
    assert_eq!(
      base_req().with_auth_token("bad\0token"),
      Err(space_err.clone())
    );

    let cleared = attached.with_opt_auth_token(None).unwrap();
    assert_eq!(cleared.auth_token(), None);
    assert_eq!(
      base_req().with_opt_auth_token(Some(AuthToken::from(""))),
      Err(EncodeError::MissingAuth)
    );
    assert_eq!(
      base_req().with_opt_auth_token(Some(AuthToken::from("bad token"))),
      Err(space_err)
    );
    let opt_ok = base_req()
      .with_opt_auth_token(Some(AuthToken::from("do-not-print-me")))
      .unwrap();
    assert_eq!(
      opt_ok.auth_token().map(AuthToken::as_str),
      Some("do-not-print-me")
    );
    assert!(!std::format!("{opt_ok:?}").contains("do-not-print-me"));

    let plain_signed = SignedTx::new(TxType::L2CancelOrder, r#"{"Sig":"x"}"#);
    assert_eq!(
      plain_signed.clone().into_rest_request().price_protection(),
      None
    );
    let plain_ws = plain_signed.into_ws_request(None);
    assert_eq!(plain_ws.id(), None);
    assert_eq!(plain_ws.price_protection(), None);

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

    let wrapped = crate::Authenticated::new(
      crate::http::system::GetCurrentHeight,
      "1735689600:42:4:supersecret",
    );
    assert_eq!(wrapped.operation(), &crate::http::system::GetCurrentHeight);
    assert_eq!(wrapped.auth_token().as_str(), "1735689600:42:4:supersecret");
    let wrapped_dbg = std::format!("{wrapped:?}");
    assert!(!wrapped_dbg.contains("supersecret"));
    assert!(wrapped_dbg.contains("[REDACTED]"));
    assert_eq!(
      wrapped.into_operation(),
      crate::http::system::GetCurrentHeight
    );

    let acc = AccountIndex::new(42);
    let addr = alloy_primitives::Address::ZERO;
    let _ = crate::http::account::GetAccountMetadata::by_index(acc).with_cursor("c");
    let _ = crate::http::account::BuyVolumeQuota::purchase(100, "{}").with_auth("tok");
    let _ = crate::http::account::BuyVolumeQuota::claim(100, "0x1");
    let _ = crate::http::account::ChangeAccountTier::new(acc, "plus", "tok");
    let _ = crate::http::account::GetL1Metadata::new(addr, "tok");
    let _ = crate::http::account::GetPnlLeaderboard::new().with_limit(10);
    let _ = crate::http::account::GetMakerOnlyApiKeys::new(acc, "tok");
    let _ = crate::http::account::SetMakerOnlyApiKeys::new(acc, "[]", "tok");
    let _ = crate::http::account::SetApiKeyRestrictions::new(
      acc,
      ApiKeyIndex::new(4),
      "0x02",
      "[]",
      0,
      1,
      "0x1",
    );
    let _ = crate::http::account::GetAccountOrderFills::new(
      acc,
      lightercurl_types::ids::MarketId::new(0),
      1,
      2,
      10,
      "tok",
    );
    let _ = crate::http::account::GetExport::new(
      lightercurl_types::enums::ExportRecordType::Trade,
      "tok",
    );
    let _ = crate::http::account::GetHistoricalTradesExport::new(addr, "2026-01-15", "tok");
    let _ = crate::http::account::SetAccountMetadata::new(acc, acc, ApiKeyIndex::new(4), "{}", "t");
    let _ = crate::http::market::GetMarketPriceCharts::all();
    let _ = crate::http::market::GetAggregatedTrades::new(acc);
    let _ =
      crate::http::tx::CreateIntentAddress::new("42161", addr, lightercurl_types::Decimal::ONE);
    let _ = crate::http::tx::GetLatestDeposit::new(addr);
    let m_bo = lightercurl_types::ids::MarketId::new(4116);
    let create_ev =
      crate::http::binary_options::CreateEvent::new(acc, "Match", 1_000, 2_000).with_auth("ev-sec");
    assert!(!std::format!("{create_ev:?}").contains("ev-sec"));
    let reg_ev =
      crate::http::binary_options::RegisterEventOrderBook::new(acc, 7, m_bo).with_auth("reg-sec");
    assert!(!std::format!("{reg_ev:?}").contains("reg-sec"));
    let upd_ev = crate::http::binary_options::UpdateEvent::new(7, acc, "Match", 1_000, 2_000)
      .with_auth("upd-sec");
    assert!(!std::format!("{upd_ev:?}").contains("upd-sec"));
    let _ = crate::http::binary_options::GetEvents::new().with_limit(5);
    let _ = crate::http::binary_options::GetOperatorMarkets::new(acc).with_limit(10);
    let bo_pnl = crate::http::binary_options::GetBoPnL::new(acc, "pnl-sec");
    assert!(!std::format!("{bo_pnl:?}").contains("pnl-sec"));
    let _ = crate::http::binary_options::GetUpDownCandles::new("btc", "5m", 100, 200);
    let create_rfq = crate::http::rfq::CreateRfq::by_base_amount(
      m_bo,
      lightercurl_types::Decimal::ONE,
      lightercurl_types::enums::RfqDirection::Buy,
      "rfq-sec",
    );
    assert!(!std::format!("{create_rfq:?}").contains("rfq-sec"));
    let get_rfq = crate::http::rfq::GetRfq::new(1, "rfq-sec");
    assert!(!std::format!("{get_rfq:?}").contains("rfq-sec"));
    let list_rfqs = crate::http::rfq::ListRfqs::new("rfq-sec");
    assert!(!std::format!("{list_rfqs:?}").contains("rfq-sec"));
    let resp_rfq = crate::http::rfq::RespondToRfq::new(
      1,
      lightercurl_types::enums::RfqResponseStatus::Acknowledged,
      "rfq-sec",
    );
    assert!(!std::format!("{resp_rfq:?}").contains("rfq-sec"));
    let upd_rfq = crate::http::rfq::UpdateRfq::new(
      1,
      lightercurl_types::enums::RfqUpdateStatus::Closed,
      "rfq-sec",
    );
    assert!(!std::format!("{upd_rfq:?}").contains("rfq-sec"));

    let _ = crate::http::guilds::GetGuild::new(1).with_include_positions(true);
    let _ = crate::http::guilds::GetGuildByReferralCode::new("CODE");
    let _ = crate::http::guilds::GetGuildList::new().with_limit(5);
    let _ = crate::http::guilds::GetGuildLeaderboard::new().with_limit(5);
    let _ = crate::http::guilds::GetGuildDuel::new(1);
    let _ = crate::http::guilds::GetGuildDuelList::new().with_limit(5);
    let _ = crate::http::guilds::GetGuildDuelMetrics;
    let g_mem = crate::http::guilds::GetGuildMembership::new(acc, "gm-sec");
    assert!(!std::format!("{g_mem:?}").contains("gm-sec"));
    let g_my = crate::http::guilds::GetMyGuildDuel::new(acc, 1, "gmy-sec");
    assert!(!std::format!("{g_my:?}").contains("gmy-sec"));
    let g_mys = crate::http::guilds::GetMyGuildDuels::new(acc, "gmys-sec");
    assert!(!std::format!("{g_mys:?}").contains("gmys-sec"));
    let g_acc = crate::http::guilds::AcceptGuildDuel::new(acc, 1, 1, "gacc-sec");
    assert!(!std::format!("{g_acc:?}").contains("gacc-sec"));
    let g_chal = crate::http::guilds::ChallengeGuildDuel::new(
      acc,
      lightercurl_types::enums::GuildDuelMetric::PnlSqrtCapital,
      1_000_000_000,
      1_798_279_200_000,
      172_800,
      3,
      "gchal-sec",
    );
    assert!(!std::format!("{g_chal:?}").contains("gchal-sec"));
    let g_dec = crate::http::guilds::DeclineGuildDuel::new(acc, 1, 1, "gdec-sec");
    assert!(!std::format!("{g_dec:?}").contains("gdec-sec"));
    let g_stk = crate::http::guilds::StakeGuildDuel::new(acc, 1, "0x01", "gstk-sec");
    assert!(!std::format!("{g_stk:?}").contains("gstk-sec"));
    let g_join = crate::http::guilds::RequestJoinGuild::new(acc, 1, "gjoin-sec");
    assert!(!std::format!("{g_join:?}").contains("gjoin-sec"));
    let g_lv = crate::http::guilds::LeaveGuild::new(acc, "glv-sec");
    assert!(!std::format!("{g_lv:?}").contains("glv-sec"));
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_proto_tests {
  use core::str::FromStr;

  use alloy_primitives::Address;
  use lightercurl_types::{
    Decimal,
    enums::{
      BatchStatus, BridgeDepositStatus, BridgeDepositStep, CandleResolution, ErrorCode, EventKind,
      EventSortBy, ExchangeMetricFilter, ExchangeMetricKind, ExchangeMetricPeriod,
      ExecuteStatsPeriod, ExplorerSearchResultType, ExplorerStatsPeriod, ExportRecordType,
      ExportSideFilter, ExportTradeTypeFilter, FeeTierFilter, GuildDuelListStatus, GuildDuelMetric,
      GuildDuelStatus, LeaderboardTimeWindow, LeaseStatus, MarketFilterKind, MarketKind,
      MyGuildDuelsStatus, NotificationKind, OrderFillType, PartnerStatsPeriod,
      PnlLeaderboardSortBy, PointsLeaderboardType, RfqDirection, RfqResponseStatus, RfqStatus,
      RfqUpdateStatus, TokenAssetType, TokenLogoExtension, TokenMarketKind, TradeRole,
      TradeRoleFilter, TradeType, TransferHistoryType, TxType, UpDownCandleResolution,
      VolumeQuotaPurchaseStatus,
    },
    ids::{
      AccountIndex, ApiKeyIndex, AssetId, BatchNumber, BlockHeight, ClientOrderIndex, MarketId,
      Nonce, OrderIndex,
    },
    rest::{rfq::RfqMetadata, tx::ReqSendTx},
    ws::{
      AccountMarketSubscription, AuthRequest, CandleSubscription, SubscribeRequest, Subscription,
      UpDownCandleSubscription, WsMessage, WsOrderBookUpdate, WsRequest, WsSendTxBatchData,
      WsSendTxData,
    },
  };

  use crate::{
    AuthToken, Authenticated, DecodeError, EncodeError, EncodedRequest, EndpointKind, Endpoints,
    Environment, HttpMethod, HttpOperation, RateLimitBudget, RateLimitConfig, SignedTx, Venue,
    http::{
      account::{
        AccountLookup, BuyVolumeQuota, ChangeAccountTier, CreateApiToken, GetAccount,
        GetAccountActiveOrders, GetAccountInactiveOrders, GetAccountLimits, GetAccountMetadata,
        GetAccountOrderFills, GetAccountOrders, GetAccountPnL, GetAccountsByL1Address, GetApiKeys,
        GetApiTokens, GetExport, GetHistoricalTradesExport, GetL1Metadata, GetLiquidations,
        GetMakerOnlyApiKeys, GetNextNonce, GetPnlLeaderboard, GetPositionFunding,
        GetPublicPoolsMetadata, RevokeApiToken, SetAccountMetadata, SetApiKeyRestrictions,
        SetMakerOnlyApiKeys,
      },
      binary_options::{
        CreateEvent, GetBoPnL, GetEvents, GetOperatorMarkets, GetUpDownCandles,
        RegisterEventOrderBook, UpdateEvent,
      },
      decode_enveloped_response, decode_explorer_response, decode_json, decode_lighter_response,
      encode_json,
      explorer::{
        GetExplorerAccountAssets, GetExplorerAccountLogs, GetExplorerAccountPositions,
        GetExplorerBatch, GetExplorerBatches, GetExplorerBlock, GetExplorerBlocks, GetExplorerLog,
        GetExplorerMarketLogs, GetExplorerMarkets, GetExplorerTotal, GetExplorerTxStats,
        SearchExplorer,
      },
      fee_credits::{GetLeaseOptions, GetLeases, LitLease},
      guilds::{
        AcceptGuildDuel, ChallengeGuildDuel, DeclineGuildDuel, GetGuild, GetGuildByReferralCode,
        GetGuildDuel, GetGuildDuelList, GetGuildDuelMetrics, GetGuildLeaderboard, GetGuildList,
        GetGuildMembership, GetMyGuildDuel, GetMyGuildDuels, LeaveGuild, RequestJoinGuild,
        StakeGuildDuel,
      },
      info::{
        GetExchangeMetrics, GetExecuteStats, GetPartnerStats, GetPartnerStatsV2,
        GetPriceOracleInfo, GetSyntheticSpotInfo, GetTokenList,
      },
      market::{
        GetAggregatedTrades, GetAssetDetails, GetCandles, GetExchangeStats, GetFundingRates,
        GetFundings, GetMarkPriceCandles, GetMarketPriceCharts, GetOrderBookDetails,
        GetOrderBookOrders, GetOrderBooks, GetRecentTrades, GetTrades, SortDirection, TradeSortBy,
      },
      notifications::{AckNotification, GetNotificationHistory},
      points::{GetLeaderboard, GetLivePointsTotal},
      referral::{
        CreateReferralCode, GetReferralCode, GetReferralPoints, GetReferralStats, GetUserReferrals,
        UpdateReferralCode, UpdateReferralKickback, UseReferralCode,
      },
      rfq::{CreateRfq, GetRfq, ListRfqs, RespondToRfq, RfqAmount, UpdateRfq},
      system::{
        GetAnnouncements, GetContractAddress, GetCurrentHeight, GetFaucet, GetFeeTiers,
        GetLayer1BasicInfo, GetStatus, GetSystemConfig, GetTransferFeeInfo, GetWithdrawalDelay,
      },
      tx::{
        CreateIntentAddress, FastWithdraw, GetAccountTxs, GetBridgeSupportedNetworks,
        GetDepositHistory, GetFastBridgeInfo, GetFastWithdrawalInfo, GetLatestDeposit,
        GetTransferHistory, GetTx, GetTxFromL1TxHash, GetWithdrawHistory, SendTx, SendTxBatch,
      },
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
    assert_eq!(
      orders_req.auth_token().map(AuthToken::as_str),
      Some("1700:42:4:sig")
    );

    // SendTx form encoding & SendTxBatch fixed single-request weight.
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
    assert_eq!(send_req.weight(), 6);
    let send_body = core::str::from_utf8(send_req.body_bytes()).unwrap();
    assert!(send_body.contains("tx_type=14"));
    assert!(send_body.contains("price_protection=true"));

    let batch = SendTxBatch::from_signed_txs(&[
      SignedTx::new(TxType::L2CreateOrder, r#"{"a":1}"#),
      SignedTx::new(TxType::L2CancelOrder, r#"{"b":2}"#),
    ])
    .unwrap();
    assert_eq!(batch.weight(), 6);
    let batch_req = batch.encode_request().unwrap();
    assert_eq!(batch_req.weight(), 6);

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

  #[test]
  fn all_system_market_account_tx_and_explorer_http_operations() {
    let acc = AccountIndex::new(42);
    let m = MarketId::new(0);
    let addr = Address::from_str("0x3b4d794a66304f130a4db8f2551b0070dfcf5ca7").unwrap();
    let eps = Endpoints::official(Environment::LIGHTER_TESTNET);

    // Blanket impl HttpOperation for &T + url_for
    let status_ref = &GetStatus;
    assert_eq!(status_ref.weight(), 300);
    assert_eq!(status_ref.weight_on(Venue::Lighter), 300);
    assert_eq!(status_ref.weight_on(Venue::Robinhood), 300);
    let st_req = status_ref.encode_request().unwrap();
    assert_eq!(st_req.url_for(&eps), "https://api.testnet.lighter.xyz/");
    assert_eq!(
      status_ref
        .decode_response(200, br#"{"status":200,"network_id":300,"timestamp":1}"#)
        .unwrap()
        .network_id(),
      300
    );

    // System ops
    assert_eq!(
      GetContractAddress
        .decode_response(
          200,
          br#"{"contract_address":"0x3b4d794a66304f130a4db8f2551b0070dfcf5ca7"}"#
        )
        .unwrap()
        .contract_address(),
      addr
    );
    assert!(
      GetSystemConfig
        .decode_response(
          200,
          br#"{"code":200,"liquidity_pool_index":1,"staking_pool_index":2,"funding_fee_rebate_account_index":3,"market_maker_incentive_account_index":4,"fee_collector_account_index":5,"liquidity_pool_cooldown_period":1,"staking_pool_lockup_period":1,"max_integrator_spot_taker_fee":1,"max_integrator_spot_maker_fee":1,"max_integrator_perps_taker_fee":1,"max_integrator_perps_maker_fee":1}"#
        )
        .unwrap()
        .code()
        .is_ok()
    );
    assert_eq!(
      GetLayer1BasicInfo
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/layer1BasicInfo"
    );
    assert!(
      GetLayer1BasicInfo
        .decode_response(
          200,
          br#"{"code":200,"l1_providers":[],"l1_providers_health":true,"validator_info":[],"contract_addresses":[],"latest_l1_generic_block":1,"latest_l1_governance_block":1,"latest_l1_desert_block":1}"#
        )
        .unwrap()
        .code()
        .is_ok()
    );
    assert_eq!(
      GetWithdrawalDelay
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/withdrawalDelay"
    );
    assert_eq!(
      GetWithdrawalDelay
        .decode_response(200, br#"{"seconds":600}"#)
        .unwrap()
        .seconds(),
      600
    );
    let tf = GetTransferFeeInfo::new(acc).with_to_account_index(AccountIndex::new(99));
    assert_eq!(
      tf.encode_request().unwrap().path_and_query(),
      "/api/v1/transferFeeInfo?account_index=42&to_account_index=99"
    );
    assert_eq!(
      tf.decode_response(200, br#"{"code":200,"transfer_fee_usdc":0}"#)
        .unwrap()
        .transfer_fee_usdc(),
      0
    );
    assert_eq!(
      GetAnnouncements.encode_request().unwrap().path_and_query(),
      "/api/v1/announcement"
    );
    assert!(
      GetAnnouncements
        .decode_response(200, br#"{"code":200,"announcements":[]}"#)
        .unwrap()
        .announcements()
        .is_empty()
    );
    assert_eq!(GetFeeTiers::new(), GetFeeTiers::default());
    assert_eq!(
      GetFeeTiers::new()
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/feeTiers"
    );
    assert_eq!(
      GetFeeTiers::new()
        .with_filter(FeeTierFilter::Perps)
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/feeTiers?filter=perps"
    );
    assert_eq!(
      GetFeeTiers::new()
        .with_filter(FeeTierFilter::Bo)
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/feeTiers?filter=bo"
    );
    assert!(
      GetFeeTiers::new()
        .decode_response(
          200,
          br#"{"user_tiers":[],"bo_tiers":[],"staking_tiers":[]}"#
        )
        .unwrap()
        .user_tiers()
        .is_empty()
    );

    // Market ops
    assert!(
      GetOrderBooks::all()
        .decode_response(200, br#"{"code":200,"order_books":[]}"#)
        .unwrap()
        .order_books()
        .is_empty()
    );
    let obd = GetOrderBookDetails::all()
      .with_market_id(m)
      .with_filter(MarketKind::Perps);
    assert_eq!(
      obd.encode_request().unwrap().path_and_query(),
      "/api/v1/orderBookDetails?market_id=0&filter=perps"
    );
    assert!(
      obd
        .decode_response(200, br#"{"code":200}"#)
        .unwrap()
        .code()
        .is_ok()
    );
    assert!(
      GetOrderBookOrders::new(m, 5)
        .with_n_sig_figs(1)
        .encode_request()
        .is_err()
    );
    assert!(
      GetOrderBookOrders::new(m, 5)
        .with_n_sig_figs(7)
        .encode_request()
        .is_err()
    );
    assert!(
      GetOrderBookOrders::new(m, 5)
        .with_mantissa(2)
        .encode_request()
        .is_err()
    );
    assert!(
      GetOrderBookOrders::new(m, 5)
        .with_n_sig_figs(4)
        .with_mantissa(2)
        .encode_request()
        .is_err()
    );
    assert!(
      GetOrderBookOrders::new(m, 5)
        .with_n_sig_figs(5)
        .with_mantissa(3)
        .encode_request()
        .is_err()
    );
    let obo = GetOrderBookOrders::new(m, 5)
      .with_n_sig_figs(5)
      .with_mantissa(2);
    assert_eq!(
      obo.encode_request().unwrap().path_and_query(),
      "/api/v1/orderBookOrders?market_id=0&limit=5&n_sig_figs=5&mantissa=2"
    );
    assert!(
      obo
        .decode_response(
          200,
          br#"{"code":200,"total_asks":0,"asks":[],"total_bids":0,"bids":[]}"#
        )
        .unwrap()
        .code()
        .is_ok()
    );
    assert!(GetRecentTrades::new(m, 0).encode_request().is_err());
    let rt = GetRecentTrades::new(m, 10);
    assert_eq!(
      rt.encode_request().unwrap().path_and_query(),
      "/api/v1/recentTrades?market_id=0&limit=10"
    );
    assert!(
      rt.decode_response(200, br#"{"code":200,"trades":[]}"#)
        .unwrap()
        .trades()
        .is_empty()
    );
    assert!(
      GetTrades::new(TradeSortBy::Timestamp, 0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_market_type("")
        .encode_request()
        .is_err()
    );
    assert!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_order_index_str("")
        .encode_request()
        .is_err()
    );
    assert!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_ask_filter(2)
        .encode_request()
        .is_err()
    );
    assert!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_skip_ask_order_id("")
        .encode_request()
        .is_err()
    );
    assert!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_skip_bid_order_id("")
        .encode_request()
        .is_err()
    );
    let trades = GetTrades::new(TradeSortBy::BlockHeight, 25)
      .with_sort_dir(SortDirection::Asc)
      .with_market_id(m)
      .with_market_type("perp,spot")
      .with_account_index(acc)
      .with_order_index(OrderIndex::new(77))
      .with_order_index_str("77")
      .with_cursor("c1")
      .with_from(1_700_000_000_000)
      .with_ask_filter(1)
      .with_role(TradeRoleFilter::Maker)
      .with_trade_type(ExportTradeTypeFilter::MarketSettlement)
      .with_aggregate(true)
      .with_skip_ask_order_id("101")
      .with_skip_bid_order_id("202")
      .with_integrator_account_index(AccountIndex::new(99))
      .with_auth_token("tok");
    let tr_req = trades.encode_request().unwrap();
    assert_eq!(
      tr_req.path_and_query(),
      "/api/v1/trades?sort_by=block_height&limit=25&sort_dir=asc&market_id=0&market_type=perp%2Cspot&account_index=42&order_index=77&order_index_str=77&cursor=c1&from=1700000000000&ask_filter=1&role=maker&type=market-settlement&aggregate=true&skip_ask_order_id=101&skip_bid_order_id=202&integrator_account_index=99"
    );
    assert_eq!(tr_req.auth_token().map(AuthToken::as_str), Some("tok"));
    assert!(
      trades
        .decode_response(200, br#"{"code":200,"trades":[]}"#)
        .unwrap()
        .trades()
        .is_empty()
    );
    assert!(
      GetCandles::new(m, CandleResolution::OneMinute, 100, 200, 0)
        .encode_request()
        .is_err()
    );
    let candles = GetCandles::new(m, CandleResolution::OneMinute, 100, 200, 5)
      .with_set_timestamp_to_end(true)
      .with_merge_mark_price(true);
    let candles_pq = candles.encode_request().unwrap();
    assert!(
      candles_pq
        .path_and_query()
        .contains("set_timestamp_to_end=true")
    );
    assert!(
      candles_pq
        .path_and_query()
        .contains("merge_mark_price=true")
    );
    assert!(
      candles
        .decode_response(200, br#"{"code":200,"r":"1m","c":[]}"#)
        .unwrap()
        .candles()
        .is_empty()
    );
    assert!(
      GetMarkPriceCandles::new(m, CandleResolution::OneHour, 100, 200, 0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetMarkPriceCandles::new(m, CandleResolution::OneHour, 200, 100, 5)
        .encode_request()
        .is_err()
    );
    let mpc =
      GetMarkPriceCandles::new(m, CandleResolution::OneHour, 100, 200, 5).with_connect_opens(true);
    assert_eq!(
      mpc.encode_request().unwrap().path_and_query(),
      "/api/v1/markPriceCandles?market_id=0&resolution=1h&start_timestamp=100&end_timestamp=200&count_back=5&connect_opens=true"
    );
    assert!(
      mpc
        .decode_response(200, br#"{"code":200,"r":"1h","c":[]}"#)
        .unwrap()
        .candles()
        .is_empty()
    );
    assert!(
      GetFundingRates
        .decode_response(200, br#"{"code":200,"funding_rates":[]}"#)
        .unwrap()
        .funding_rates()
        .is_empty()
    );
    assert!(
      GetFundings::new(m, CandleResolution::OneHour, 10, 20, 0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetFundings::new(m, CandleResolution::OneHour, 20, 10, 5)
        .encode_request()
        .is_err()
    );
    let fnd = GetFundings::new(m, CandleResolution::OneHour, 10, 20, 5);
    assert_eq!(
      fnd.encode_request().unwrap().path_and_query(),
      "/api/v1/fundings?market_id=0&resolution=1h&start_timestamp=10&end_timestamp=20&count_back=5"
    );
    assert!(
      fnd
        .decode_response(200, br#"{"code":200,"resolution":"1h","fundings":[]}"#)
        .unwrap()
        .fundings()
        .is_empty()
    );
    assert_eq!(
      GetExchangeStats.encode_request().unwrap().path_and_query(),
      "/api/v1/exchangeStats"
    );
    assert_eq!(
      GetExchangeStats
        .decode_response(
          200,
          br#"{"code":200,"total":0,"order_book_stats":[],"daily_usd_volume":0.0,"daily_trades_count":0}"#
        )
        .unwrap()
        .total(),
      0
    );
    let ad = GetAssetDetails::all().with_asset_id(AssetId::new(3));
    assert_eq!(
      ad.encode_request().unwrap().path_and_query(),
      "/api/v1/assetDetails?asset_id=3"
    );
    assert!(
      ad.decode_response(200, br#"{"code":200,"asset_details":[]}"#)
        .unwrap()
        .asset_details()
        .is_empty()
    );

    // Account ops
    let get_acc = GetAccount::by_index(acc)
      .with_active_only(true)
      .with_cursor("c0");
    assert_eq!(
      get_acc.encode_request().unwrap().path_and_query(),
      "/api/v1/account?by=index&value=42&active_only=true&cursor=c0"
    );
    assert!(
      get_acc
        .decode_response(200, br#"{"code":200,"total":0,"accounts":[]}"#)
        .unwrap()
        .accounts()
        .is_empty()
    );
    let by_l1 = GetAccountsByL1Address::new(addr).with_cursor("c1");
    let by_l1_pq = by_l1.encode_request().unwrap();
    assert!(
      by_l1_pq
        .path_and_query()
        .starts_with("/api/v1/accountsByL1Address?l1_address=0x")
    );
    assert!(by_l1_pq.path_and_query().ends_with("&cursor=c1"));
    assert!(
      by_l1
        .decode_response(
          200,
          br#"{"code":200,"l1_address":"0x3b4d794a66304f130a4db8f2551b0070dfcf5ca7","sub_accounts":[]}"#
        )
        .unwrap()
        .sub_accounts()
        .is_empty()
    );
    assert!(
      GetApiKeys::all(acc)
        .decode_response(200, br#"{"code":200,"api_keys":[]}"#)
        .unwrap()
        .api_keys()
        .is_empty()
    );
    assert_eq!(
      GetNextNonce::new(acc, ApiKeyIndex::new(4))
        .decode_response(200, br#"{"code":200,"nonce":11}"#)
        .unwrap()
        .nonce(),
      Nonce::new(11)
    );
    assert!(
      GetAccountLimits::new(acc, "tok")
        .decode_response(
          200,
          br#"{"code":200,"max_llp_percentage":50,"user_tier":"standard","can_create_public_pool":false,"max_llp_amount":"0","current_maker_fee_tick":0,"current_taker_fee_tick":0,"effective_lit_stakes":"0","leased_lit":"0","user_tier_name":"Standard"}"#
        )
        .unwrap()
        .code()
        .is_ok()
    );
    assert!(matches!(
      GetAccountPnL::new(acc, CandleResolution::OneDay, 1, 2, 10, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetAccountPnL::new(acc, CandleResolution::OneDay, 1, 2, 0, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      GetAccountPnL::new(acc, CandleResolution::OneDay, 2, 1, 10, "tok")
        .encode_request()
        .is_err()
    );
    let pnl = GetAccountPnL::new(acc, CandleResolution::OneDay, 10, 20, 5, "tok")
      .with_ignore_transfers(true);
    assert!(
      pnl
        .encode_request()
        .unwrap()
        .path_and_query()
        .contains("ignore_transfers=true")
    );
    assert!(
      pnl
        .decode_response(200, br#"{"code":200,"resolution":"1d","pnl":[]}"#)
        .unwrap()
        .pnl()
        .is_empty()
    );
    assert!(matches!(
      GetPositionFunding::new(acc, 10, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetPositionFunding::new(acc, 0, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      GetPositionFunding::new(acc, 10, "tok")
        .with_market_ids(std::vec::Vec::new())
        .encode_request()
        .is_err()
    );
    assert!(
      GetPositionFunding::new(acc, 10, "tok")
        .with_start_timestamp_ms(200)
        .with_end_timestamp_ms(100)
        .encode_request()
        .is_err()
    );
    let pf = GetPositionFunding::new(acc, 10, "tok")
      .with_market_id(m)
      .with_market_ids(std::vec![MarketId::new(0), MarketId::new(1)])
      .with_cursor("c")
      .with_side("long")
      .with_start_timestamp_ms(1_700_000_000_000)
      .with_end_timestamp_ms(1_700_003_600_000);
    assert_eq!(
      pf.encode_request().unwrap().path_and_query(),
      "/api/v1/positionFunding?account_index=42&limit=10&market_id=0&market_ids=0%2C1&cursor=c&side=long&start_timestamp=1700000000000&end_timestamp=1700003600000"
    );
    assert!(
      pf.decode_response(200, br#"{"code":200,"position_fundings":[]}"#)
        .unwrap()
        .position_fundings()
        .is_empty()
    );
    assert!(matches!(
      GetLiquidations::new(acc, 10, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetLiquidations::new(acc, 0, "tok")
        .encode_request()
        .is_err()
    );
    let liq = GetLiquidations::new(acc, 10, "tok")
      .with_market_id(m)
      .with_cursor("c");
    assert!(
      liq
        .encode_request()
        .unwrap()
        .path_and_query()
        .starts_with("/api/v1/liquidations?")
    );
    assert!(
      liq
        .decode_response(200, br#"{"code":200,"liquidations":[]}"#)
        .unwrap()
        .liquidations()
        .is_empty()
    );
    assert!(GetPublicPoolsMetadata::new(0, 0).encode_request().is_err());
    let pools = GetPublicPoolsMetadata::new(0, 10)
      .with_filter("all")
      .with_account_index(acc);
    assert!(
      pools
        .encode_request()
        .unwrap()
        .path_and_query()
        .contains("filter=all")
    );
    assert!(
      pools
        .decode_response(200, br#"{"code":200,"public_pools":[]}"#)
        .unwrap()
        .public_pools()
        .is_empty()
    );
    assert!(matches!(
      GetAccountActiveOrders::new(acc, m, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetAccountActiveOrders::new(acc, m, "tok")
        .with_market_type("")
        .encode_request()
        .is_err()
    );
    let active_ord = GetAccountActiveOrders::new(acc, m, "tok").with_market_type("perp,spot");
    assert_eq!(
      active_ord.encode_request().unwrap().path_and_query(),
      "/api/v1/accountActiveOrders?account_index=42&market_id=0&market_type=perp%2Cspot"
    );
    assert!(
      active_ord
        .decode_response(200, br#"{"code":200,"orders":[]}"#)
        .unwrap()
        .orders()
        .is_empty()
    );
    assert!(matches!(
      GetAccountInactiveOrders::new(acc, 5, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetAccountInactiveOrders::new(acc, 0, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      GetAccountInactiveOrders::new(acc, 5, "tok")
        .with_market_type("")
        .encode_request()
        .is_err()
    );
    assert!(
      GetAccountInactiveOrders::new(acc, 5, "tok")
        .with_ask_filter(2)
        .encode_request()
        .is_err()
    );
    let inact = GetAccountInactiveOrders::new(acc, 5, "tok")
      .with_market_id(m)
      .with_market_type("bo")
      .with_ask_filter(0)
      .with_cursor("c")
      .with_between_timestamps_start_sec(10)
      .with_between_timestamps_end_sec(20);
    assert_eq!(
      inact.encode_request().unwrap().path_and_query(),
      "/api/v1/accountInactiveOrders?account_index=42&limit=5&market_id=0&market_type=bo&ask_filter=0&cursor=c&between_timestamps=10-20"
    );
    assert!(
      inact
        .decode_response(200, br#"{"code":200,"orders":[]}"#)
        .unwrap()
        .orders()
        .is_empty()
    );
    assert!(matches!(
      GetAccountOrders::new(std::vec![ClientOrderIndex::new(1)], "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(matches!(
      GetAccountOrders::new(std::vec::Vec::new(), "tok").encode_request(),
      Err(EncodeError::InvalidInput(_))
    ));
    let twenty_one: std::vec::Vec<ClientOrderIndex> = (1..=21).map(ClientOrderIndex::new).collect();
    assert!(matches!(
      GetAccountOrders::new(twenty_one, "tok").encode_request(),
      Err(EncodeError::InvalidInput(_))
    ));
    let twenty: std::vec::Vec<ClientOrderIndex> = (1..=20).map(ClientOrderIndex::new).collect();
    assert!(
      GetAccountOrders::new(twenty, "tok")
        .encode_request()
        .is_ok()
    );
    let ao_default_acc = GetAccountOrders::new(
      std::vec![ClientOrderIndex::new(123), ClientOrderIndex::new(456)],
      "tok",
    );
    assert_eq!(
      ao_default_acc.encode_request().unwrap().path_and_query(),
      "/api/v1/accountOrders?client_order_indexes=123%2C456"
    );
    let ao = ao_default_acc.with_account_index(acc);
    assert_eq!(
      ao.encode_request().unwrap().path_and_query(),
      "/api/v1/accountOrders?account_index=42&client_order_indexes=123%2C456"
    );
    assert!(
      ao.decode_response(200, br#"{"code":200,"orders":[]}"#)
        .unwrap()
        .orders()
        .is_empty()
    );

    // Tx ops
    let empty_tx = SendTx::from(ReqSendTx::new(TxType::L2CreateOrder, ""));
    assert!(empty_tx.encode_request().is_err());
    assert!(
      SendTx::from(SignedTx::new(TxType::L2CancelOrder, r#"{"a":1}"#))
        .decode_response(
          200,
          br#"{"code":200,"tx_hash":"0x1","predicted_execution_time_ms":1}"#
        )
        .unwrap()
        .code()
        .is_ok()
    );
    assert!(SendTxBatch::from_signed_txs(&[]).is_err());
    let many: std::vec::Vec<SignedTx> = (0..51)
      .map(|_| SignedTx::new(TxType::L2CancelOrder, "{}"))
      .collect();
    assert!(SendTxBatch::from_signed_txs(&many).is_err());
    assert!(SendTxBatch::from_signed_txs(&[SignedTx::new(TxType::L2CancelOrder, "")]).is_err());
    let empty_batch = SendTxBatch::new(lightercurl_types::rest::tx::ReqSendTxBatch::new("", "[]"));
    assert!(empty_batch.encode_request().is_err());
    let ok_batch =
      SendTxBatch::from_signed_txs(&[SignedTx::new(TxType::L2CancelOrder, "{}")]).unwrap();
    assert_eq!(ok_batch.weight(), 6);
    assert_eq!(
      ok_batch
        .decode_response(
          200,
          br#"{"code":200,"tx_hash":["0x1"],"predicted_execution_time_ms":1}"#
        )
        .unwrap()
        .tx_hash()
        .len(),
      1
    );
    assert!(GetTx::by_hash("").encode_request().is_err());
    let tx_seq = GetTx::by_sequence_index(42);
    assert_eq!(
      tx_seq.encode_request().unwrap().path_and_query(),
      "/api/v1/tx?by=sequence_index&value=42"
    );
    let enriched_json = br#"{"hash":"0x1","type":14,"info":"{}","event_info":"{}","status":2,"transaction_index":0,"l1_address":"0x0","account_index":1,"nonce":1,"expire_at":1,"block_height":1,"queued_at":1,"executed_at":1,"sequence_index":42,"parent_hash":"","api_key_index":4}"#;
    assert_eq!(
      tx_seq.decode_response(200, enriched_json).unwrap().hash(),
      "0x1"
    );
    assert!(GetTxFromL1TxHash::new("").encode_request().is_err());
    let l1_tx = GetTxFromL1TxHash::new("0xabc");
    assert_eq!(
      l1_tx.encode_request().unwrap().path_and_query(),
      "/api/v1/txFromL1TxHash?hash=0xabc"
    );
    assert_eq!(
      l1_tx.decode_response(200, enriched_json).unwrap().hash(),
      "0x1"
    );
    assert!(matches!(
      GetDepositHistory::new(acc, addr, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let dh = GetDepositHistory::new(acc, addr, "tok")
      .with_cursor("c")
      .with_filter("all");
    assert!(
      dh.encode_request()
        .unwrap()
        .path_and_query()
        .contains("filter=all")
    );
    assert!(
      dh.decode_response(200, br#"{"code":200,"deposits":[]}"#)
        .unwrap()
        .deposits()
        .is_empty()
    );
    assert!(matches!(
      GetWithdrawHistory::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let wh = GetWithdrawHistory::new(acc, "tok")
      .with_cursor("c")
      .with_filter("secure");
    assert!(
      wh.encode_request()
        .unwrap()
        .path_and_query()
        .contains("filter=secure")
    );
    assert!(
      wh.decode_response(200, br#"{"code":200,"withdraws":[]}"#)
        .unwrap()
        .withdraws()
        .is_empty()
    );
    assert!(matches!(
      GetTransferHistory::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetTransferHistory::new(acc, "tok")
        .with_transfer_types(std::vec::Vec::new())
        .encode_request()
        .is_err()
    );
    let th = GetTransferHistory::new(acc, "tok")
      .with_cursor("c")
      .with_transfer_types(std::vec![
        TransferHistoryType::L2Transfer,
        TransferHistoryType::L2MintShares,
      ]);
    assert_eq!(
      th.encode_request().unwrap().path_and_query(),
      "/api/v1/transfer/history?account_index=42&cursor=c&type=L2Transfer&type=L2MintShares"
    );
    assert!(
      th.decode_response(200, br#"{"code":200,"transfers":[]}"#)
        .unwrap()
        .transfers()
        .is_empty()
    );
    assert_eq!(
      GetBridgeSupportedNetworks
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/deposit/networks"
    );
    assert!(
      GetBridgeSupportedNetworks
        .decode_response(200, br#"{"code":200,"networks":[]}"#)
        .unwrap()
        .networks()
        .is_empty()
    );
    assert_eq!(
      GetFastBridgeInfo.encode_request().unwrap().path_and_query(),
      "/api/v1/fastbridge/info"
    );
    assert!(
      GetFastBridgeInfo
        .decode_response(200, br#"{"code":200,"fast_bridge_limit":"100"}"#)
        .unwrap()
        .code()
        .is_ok()
    );
    assert!(matches!(
      GetFastWithdrawalInfo::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let fwi = GetFastWithdrawalInfo::new(acc, "tok");
    assert_eq!(
      fwi.encode_request().unwrap().path_and_query(),
      "/api/v1/fastwithdraw/info?account_index=42"
    );
    assert!(
      fwi
        .decode_response(
          200,
          br#"{"code":200,"to_account_index":1,"withdraw_limit":"100","max_withdrawal_amount":"50"}"#
        )
        .unwrap()
        .code()
        .is_ok()
    );

    // Explorer ops
    let e_blocks = GetExplorerBlocks;
    assert_eq!(
      e_blocks.encode_request().unwrap().path_and_query(),
      "/blocks"
    );
    assert!(e_blocks.decode_response(200, br#"[]"#).unwrap().is_empty());
    assert_eq!(
      GetExplorerBlock::new(BlockHeight::new(1))
        .decode_response(
          200,
          br#"{"block_number":1,"batch_number":null,"created_at":1,"batch_status":null,"batch_status_time":null,"batch_details":null,"total_transactions":0,"logs":[],"markets":[]}"#
        )
        .unwrap()
        .block_number(),
      BlockHeight::new(1)
    );
    let e_batches = GetExplorerBatches;
    assert_eq!(
      e_batches.encode_request().unwrap().path_and_query(),
      "/batches"
    );
    assert!(e_batches.decode_response(200, br#"[]"#).unwrap().is_empty());
    assert_eq!(
      GetExplorerBatch::new(BatchNumber::new(7))
        .decode_response(
          200,
          br#"{"batch_number":7,"updated_at":"2026-12-07T00:00:00Z","batch_details":null,"blocks":[],"status_changes":[]}"#
        )
        .unwrap()
        .batch_number(),
      BatchNumber::new(7)
    );
    assert_eq!(
      GetExplorerMarkets
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/markets"
    );
    assert_eq!(
      GetExplorerTotal.encode_request().unwrap().path_and_query(),
      "/total"
    );
    assert_eq!(
      GetExplorerTotal
        .decode_response(200, br#"{"blocks":1,"batches":2,"accounts":3,"txs":4}"#)
        .unwrap()
        .txs(),
      4
    );
    assert!(GetExplorerLog::new("").encode_request().is_err());
    let e_log = GetExplorerLog::new("0xab");
    assert_eq!(
      e_log.encode_request().unwrap().path_and_query(),
      "/logs/0xab"
    );
    assert_eq!(
      e_log
        .decode_response(
          200,
          br#"{"tx_type":"T","hash":"0xab","time":"2026-12-07T00:00:00Z","pubdata":{},"pubdata_type":"Trade","block_number":1}"#
        )
        .unwrap()
        .hash(),
      "0xab"
    );
    assert!(GetExplorerAccountLogs::new("").encode_request().is_err());
    let e_acc_logs = GetExplorerAccountLogs::new("42")
      .with_limit(5)
      .with_offset(0);
    assert_eq!(
      e_acc_logs.encode_request().unwrap().path_and_query(),
      "/accounts/42/logs?limit=5&offset=0"
    );
    assert!(
      e_acc_logs
        .decode_response(200, br#"[]"#)
        .unwrap()
        .is_empty()
    );
    let decoded_acc_logs = e_acc_logs
      .decode_response(
        200,
        br#"[{"tx_type":"L2CreateOrder","hash":"0xab","time":"2026-12-25T10:29:54.72Z","pubdata":{},"pubdata_type":"Trade","status":"committed"}]"#,
      )
      .unwrap();
    assert_eq!(decoded_acc_logs.len(), 1);
    assert_eq!(decoded_acc_logs[0].hash(), "0xab");
    assert_eq!(decoded_acc_logs[0].status(), Some(BatchStatus::Committed));

    assert!(GetExplorerAccountAssets::new("").encode_request().is_err());
    let e_acc_assets = GetExplorerAccountAssets::new("0x1/2");
    assert_eq!(
      e_acc_assets.encode_request().unwrap().path_and_query(),
      "/accounts/0x1%2F2/assets"
    );
    assert!(
      e_acc_assets
        .decode_response(200, br#"{"assets":{}}"#)
        .unwrap()
        .assets()
        .is_empty()
    );
    assert!(
      e_acc_assets
        .decode_response(200, br#"{"assets":null}"#)
        .unwrap()
        .assets()
        .is_empty()
    );

    assert!(
      GetExplorerAccountPositions::new("")
        .encode_request()
        .is_err()
    );
    let e_acc_pos = GetExplorerAccountPositions::new("702389");
    assert_eq!(
      e_acc_pos.encode_request().unwrap().path_and_query(),
      "/accounts/702389/positions"
    );
    assert!(
      e_acc_pos
        .decode_response(200, br#"{"positions":{}}"#)
        .unwrap()
        .positions()
        .is_empty()
    );
    assert!(
      e_acc_pos
        .decode_response(200, br#"{"positions":null}"#)
        .unwrap()
        .positions()
        .is_empty()
    );

    assert!(GetExplorerMarketLogs::new("").encode_request().is_err());
    let e_mkt_logs = GetExplorerMarketLogs::new("eth-usdc")
      .with_limit(25)
      .with_offset(5);
    assert_eq!(
      e_mkt_logs.encode_request().unwrap().path_and_query(),
      "/markets/eth-usdc/logs?limit=25&offset=5"
    );
    assert!(
      e_mkt_logs
        .decode_response(200, br#"[]"#)
        .unwrap()
        .is_empty()
    );

    assert!(SearchExplorer::new("").encode_request().is_err());
    let e_search = SearchExplorer::new("440558152");
    assert_eq!(
      e_search.encode_request().unwrap().path_and_query(),
      "/search?q=440558152"
    );
    let s_res = e_search
      .decode_response(200, br#"[{"type":"account"}]"#)
      .unwrap();
    assert_eq!(s_res.len(), 1);
    assert_eq!(s_res[0].result_type(), ExplorerSearchResultType::Account);

    let e_stats = GetExplorerTxStats::new(ExplorerStatsPeriod::OneHour);
    assert_eq!(e_stats, GetExplorerTxStats::default());
    assert_eq!(
      e_stats.encode_request().unwrap().path_and_query(),
      "/stats/tx?aggregation_period=1h"
    );
    let stats = e_stats
      .decode_response(
        200,
        br#"{"data":{"chart":{"types":["timestamp","count"],"data":[[1700000000,42]]}}}"#,
      )
      .unwrap();
    assert_eq!(stats.data().chart().data().len(), 1);
    assert_eq!(stats.data().chart().data()[0], [1_700_000_000, 42]);
  }

  #[test]
  fn http_codec_and_error_paths() {
    let encoded = encode_json(&42u32).unwrap();
    assert_eq!(decode_json::<u32>(&encoded).unwrap(), 42);

    // From<serde_json::Error> conversions
    let raw_err = serde_json::from_str::<u32>("not-json").unwrap_err();
    assert!(matches!(DecodeError::from(raw_err), DecodeError::Json(_)));
    let raw_err2 = serde_json::from_str::<u32>("not-json").unwrap_err();
    assert!(matches!(EncodeError::from(raw_err2), EncodeError::Json(_)));

    // decode_lighter_response branches
    assert!(matches!(
      decode_lighter_response::<u32>(500, b"plain error"),
      Err(DecodeError::HttpStatus(_))
    ));
    assert!(matches!(
      decode_lighter_response::<u32>(400, br#"{"code":200,"message":"ok"}"#),
      Err(DecodeError::HttpStatus(_))
    ));
    assert!(matches!(
      decode_lighter_response::<u32>(200, br#"{"code":21104,"message":"bad nonce"}"#),
      Err(DecodeError::Api(e)) if e.code() == ErrorCode::INVALID_NONCE
    ));
    assert!(matches!(
      decode_lighter_response::<u32>(200, b"not-json"),
      Err(DecodeError::Json(_))
    ));

    // decode_enveloped_response non-200 code on 200 HTTP
    let env_err = decode_enveloped_response::<lightercurl_types::rest::system::ResultCode>(
      200,
      br#"{"code":21104}"#,
      lightercurl_types::rest::system::ResultCode::code,
      lightercurl_types::rest::system::ResultCode::message,
    );
    assert!(matches!(env_err, Err(DecodeError::Api(e)) if e.code() == ErrorCode::INVALID_NONCE));

    // decode_explorer_response branches
    assert!(matches!(
      decode_explorer_response::<u32>(500, b"boom"),
      Err(DecodeError::HttpStatus(_))
    ));
    assert!(matches!(
      decode_explorer_response::<u32>(200, br#"{"error":"missing"}"#),
      Err(DecodeError::Explorer(m)) if m.as_str() == "missing"
    ));
    assert!(matches!(
      decode_explorer_response::<u32>(200, b"not-json"),
      Err(DecodeError::Json(_))
    ));
  }

  #[test]
  fn l2_book_state_reset_and_error_paths() {
    let snap: WsOrderBookUpdate = serde_json::from_str(
      r#"{"channel":"order_book:0","offset":1,"timestamp":1,"order_book":{"code":0,"asks":[{"price":"101","size":"1"},{"price":"102","size":"0"}],"bids":[{"price":"100","size":"2"}],"offset":1,"nonce":10}}"#,
    )
    .unwrap();
    let wrong_chan: WsOrderBookUpdate = serde_json::from_str(
      r#"{"channel":"order_book:1","offset":1,"timestamp":1,"order_book":{"code":0,"asks":[],"bids":[],"offset":1,"nonce":10}}"#,
    )
    .unwrap();
    assert!(matches!(
      L2BookState::from_snapshot(MarketId::new(0), &wrong_chan),
      Err(L2BookError::ChannelMismatch(_))
    ));

    let mut book = L2BookState::from_snapshot(MarketId::new(0), &snap).unwrap();
    assert!(matches!(
      book.reset_snapshot(&wrong_chan),
      Err(L2BookError::ChannelMismatch(_))
    ));
    assert!(matches!(
      book.apply_update(&wrong_chan),
      Err(L2BookError::ChannelMismatch(_))
    ));

    // Update existing price + delete non-existent price
    let upd: WsOrderBookUpdate = serde_json::from_str(
      r#"{"channel":"order_book:0","offset":2,"timestamp":2,"order_book":{"code":0,"asks":[{"price":"101","size":"5"},{"price":"999","size":"0"}],"bids":[{"price":"100","size":"7"}],"offset":2,"begin_nonce":10,"nonce":11}}"#,
    )
    .unwrap();
    book.apply_update(&upd).unwrap();
    assert_eq!(book.best_ask().unwrap().size(), Decimal::from(5u8));
    assert_eq!(book.best_bid().unwrap().size(), Decimal::from(7u8));

    // Reset to empty snapshot -> best_bid/best_ask/mid_price/spread are None
    let empty_snap: WsOrderBookUpdate = serde_json::from_str(
      r#"{"channel":"order_book:0","offset":3,"timestamp":3,"order_book":{"code":0,"asks":[],"bids":[],"offset":3,"nonce":12}}"#,
    )
    .unwrap();
    book.reset_snapshot(&empty_snap).unwrap();
    assert!(book.best_bid().is_none());
    assert!(book.best_ask().is_none());
    assert!(book.mid_price().is_none());
    assert!(book.spread().is_none());
  }

  #[test]
  fn ws_session_exhaustive_channels_errors_and_throttling() {
    let mut def = WsSession::with_defaults();
    assert_eq!(def.config(), WsSessionConfig::default());
    assert!(!def.is_connected());
    assert_eq!(def.subscription_count(), 0);
    assert_eq!(def.poll_timeout(), None);
    def.handle_timeout(1_000);
    assert!(def.poll_transmit(1_000).is_none());
    assert!(matches!(
      def.set_connection_auth(""),
      Err(EncodeError::MissingAuth)
    ));
    assert!(!def.unsubscribe(&Subscription::Height).unwrap());
    assert!(
      def
        .send_tx(WsSendTxData::new(TxType::L2CancelOrder, "{}"))
        .is_err()
    );
    assert!(
      def
        .send_tx_batch(WsSendTxBatchData::new("[15]", "[{}]"))
        .is_err()
    );

    // market_ids validation + max_subscriptions + unpaced session (max_outbound = 0)
    let mut small = WsSession::new(
      WsSessionConfig::public_default()
        .with_max_subscriptions(2)
        .with_max_outbound_messages_per_minute(0)
        .with_ping_interval_ms(1_000)
        .with_pong_timeout_ms(500),
    );
    assert!(
      small
        .subscribe_with_options(
          Subscription::MarketStatsBatch,
          None,
          Some(std::vec::Vec::new()),
          None
        )
        .is_err()
    );
    let too_many: std::vec::Vec<MarketId> = (0..501).map(MarketId::new).collect();
    assert!(
      small
        .subscribe_with_options(Subscription::MarketStatsBatch, None, Some(too_many), None)
        .is_err()
    );
    small.handle_connected(0).unwrap();
    small.set_connection_auth("tok-conn").unwrap();
    assert_eq!(small.poll_transmit(0).unwrap().kind(), WsOutboundKind::Auth);
    small.clear_connection_auth();
    assert!(!small.is_authenticated());

    assert!(
      small
        .subscribe_with_options(
          Subscription::MarketStatsBatch,
          None,
          Some(std::vec![MarketId::new(0)]),
          Some(true)
        )
        .unwrap()
    );
    let sub_frame = small.poll_transmit(0).unwrap();
    assert_eq!(sub_frame.kind(), WsOutboundKind::Subscribe);
    assert!(sub_frame.as_str().contains("\"partial\":true"));

    assert!(small.subscribe(Subscription::Height, None).unwrap());
    let _ = small.poll_transmit(0).unwrap();
    assert!(
      small
        .subscribe(Subscription::OrderBook(MarketId::new(0)), None)
        .is_err()
    );

    // Unsubscribe with market_ids
    assert!(small.unsubscribe(&Subscription::MarketStatsBatch).unwrap());
    let unsub_f = small.poll_transmit(0).unwrap();
    assert!(unsub_f.as_str().contains("market_ids"));
    let _ = small.poll_event();

    // SendTx empty + SendTxBatch empty + valid SendTxBatch + SendTxBatchResponse + Error + bytes
    assert!(
      small
        .send_tx(WsSendTxData::new(TxType::L2CancelOrder, ""))
        .is_err()
    );
    assert!(
      small
        .send_tx_batch(WsSendTxBatchData::new("", "[{}]"))
        .is_err()
    );
    small
      .send_tx_batch(WsSendTxBatchData::new("[15]", "[{}]").with_id("b1"))
      .unwrap();
    assert_eq!(
      small.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::SendTxBatch
    );
    small
      .handle_message_bytes(
        br#"{"type":"jsonapi/sendtxbatch","id":"b1","code":200,"tx_hash":["0x1"]}"#,
        10,
      )
      .unwrap();
    assert!(matches!(
      small.poll_event(),
      Some(WsEvent::SendTxBatchResponse(_))
    ));
    small
      .handle_message_str(r#"{"error":{"code":30005,"message":"bad"}}"#, 20)
      .unwrap();
    assert!(matches!(
      small.poll_event(),
      Some(WsEvent::ProtocolError(_))
    ));

    // Heartbeat timeout path
    small.handle_timeout(1_020);
    assert_eq!(
      small.poll_transmit(1_020).unwrap().kind(),
      WsOutboundKind::Ping
    );
    small.handle_timeout(1_520);
    assert!(matches!(
      small.poll_event(),
      Some(WsEvent::HeartbeatTimeout)
    ));
    assert_eq!(small.poll_timeout(), None);

    // Outbound pacing throttle + Pong bypass + timeout unblock
    let mut paced = WsSession::new(
      WsSessionConfig::public_default()
        .with_max_outbound_messages_per_minute(1)
        .with_outbound_rate_window_ms(1_000)
        .with_ping_interval_ms(0),
    );
    paced.handle_connected(0).unwrap();
    paced.subscribe(Subscription::Height, None).unwrap();
    paced
      .subscribe(Subscription::OrderBook(MarketId::new(0)), None)
      .unwrap();
    assert!(paced.poll_transmit(0).is_some());
    assert!(paced.poll_transmit(0).is_none());
    assert_eq!(paced.poll_timeout(), Some(1_000));
    // Server ping queues Pong which bypasses rate limit
    paced.handle_message_str(r#"{"type":"ping"}"#, 100).unwrap();
    assert_eq!(
      paced.poll_transmit(100).unwrap().kind(),
      WsOutboundKind::Pong
    );
    paced.handle_timeout(1_000);
    assert!(paced.poll_transmit(1_000).is_some());

    // Cover all 22 Subscribed* arms in subscribed_response_channel
    let mut all_ch =
      WsSession::new(WsSessionConfig::public_default().with_max_outbound_messages_per_minute(0));
    all_ch.handle_connected(0).unwrap();
    let m = MarketId::new(0);
    let acc = AccountIndex::new(42);
    let candle = CandleSubscription::new(m, CandleResolution::OneMinute);
    let am = AccountMarketSubscription::new(m, acc);
    let subs: &[(Subscription, Option<&str>, &str)] = &[
      (
        Subscription::OrderBook(m),
        None,
        r#"{"type":"subscribed/order_book","channel":"order_book:0","offset":1,"timestamp":1,"order_book":{"code":0,"asks":[],"bids":[],"offset":1,"nonce":1}}"#,
      ),
      (
        Subscription::Ticker(m),
        None,
        r#"{"type":"subscribed/ticker","channel":"ticker:0","nonce":1,"timestamp":1,"ticker":{"s":"ETH"}}"#,
      ),
      (
        Subscription::MarketStats(m),
        None,
        r#"{"type":"subscribed/market_stats","channel":"market_stats:0","market_stats":{"market_id":0,"index_price":"1","mark_price":"1","open_interest":"0","last_trade_price":"1","current_funding_rate":"0","funding_rate":"0","funding_timestamp":1,"daily_base_token_volume":0.0,"daily_quote_token_volume":0.0,"daily_price_low":1.0,"daily_price_high":1.0,"daily_price_change":0.0}}"#,
      ),
      (
        Subscription::SpotMarketStats(m),
        None,
        r#"{"type":"subscribed/spot_market_stats","channel":"spot_market_stats:0","spot_market_stats":{"market_id":0,"mid_price":"1","last_trade_price":"1","daily_base_token_volume":0.0,"daily_quote_token_volume":0.0,"daily_price_low":1.0,"daily_price_high":1.0,"daily_price_change":0.0}}"#,
      ),
      (
        Subscription::Trade(m),
        None,
        r#"{"type":"subscribed/trade","channel":"trade:0","trades":[],"liquidation_trades":[]}"#,
      ),
      (
        Subscription::Candle(candle),
        None,
        r#"{"type":"subscribed/candle","channel":"candle:0:1m","timestamp":1,"candles":[]}"#,
      ),
      (
        Subscription::MarkPriceCandle(candle),
        None,
        r#"{"type":"subscribed/mark_price_candle","channel":"mark_price_candle:0:1m","timestamp":1,"candles":[]}"#,
      ),
      (
        Subscription::Height,
        None,
        r#"{"type":"subscribed/height","channel":"height","height":1}"#,
      ),
      (
        Subscription::AccountAll(acc),
        None,
        r#"{"type":"subscribed/account_all","account":42,"channel":"account_all:42"}"#,
      ),
      (
        Subscription::AccountMarket(am),
        Some("tok"),
        r#"{"type":"subscribed/account_market","account":42,"channel":"account_market:0:42"}"#,
      ),
      (
        Subscription::UserStats(acc),
        None,
        r#"{"type":"subscribed/user_stats","channel":"user_stats:42","stats":{"collateral":"0","portfolio_value":"0","leverage":"0","available_balance":"0","margin_usage":"0","buying_power":"0"},"timestamp":1}"#,
      ),
      (
        Subscription::AccountTx(acc),
        Some("tok"),
        r#"{"type":"subscribed/account_tx","channel":"account_tx:42","txs":[]}"#,
      ),
      (
        Subscription::AccountAllOrders(acc),
        Some("tok"),
        r#"{"type":"subscribed/account_all_orders","channel":"account_all_orders:42","orders":{}}"#,
      ),
      (
        Subscription::AccountOrders(am),
        Some("tok"),
        r#"{"type":"subscribed/account_orders","account":42,"channel":"account_orders:0","nonce":1,"orders":{}}"#,
      ),
      (
        Subscription::AccountAllTrades(acc),
        None,
        r#"{"type":"subscribed/account_all_trades","channel":"account_all_trades:42"}"#,
      ),
      (
        Subscription::AccountAggregatedTrades(acc),
        None,
        r#"{"type":"subscribed/account_aggregated_trades","channel":"account_aggregated_trades:42","trades":[]}"#,
      ),
      (
        Subscription::AccountAllPositions(acc),
        None,
        r#"{"type":"subscribed/account_all_positions","channel":"account_all_positions:42"}"#,
      ),
      (
        Subscription::AccountAllAssets(acc),
        Some("tok"),
        r#"{"type":"subscribed/account_all_assets","assets":{},"channel":"account_all_assets:42","timestamp":1}"#,
      ),
      (
        Subscription::AccountSpotAvgEntryPrices(acc),
        Some("tok"),
        r#"{"type":"subscribed/account_spot_avg_entry_prices","avg_entry_prices":{},"channel":"account_spot_avg_entry_prices:42","timestamp":1}"#,
      ),
      (
        Subscription::PoolData(acc),
        None,
        r#"{"type":"subscribed/pool_data","channel":"pool_data:42","account":42}"#,
      ),
      (
        Subscription::PoolInfo(acc),
        None,
        r#"{"type":"subscribed/pool_info","channel":"pool_info:42","pool_info":{"status":1,"operator_fee":"0","min_operator_share_rate":"0","total_shares":0,"operator_shares":0,"annual_percentage_yield":0.0,"sharpe_ratio":0.0}}"#,
      ),
      (
        Subscription::Notification(acc),
        Some("tok"),
        r#"{"type":"subscribed/notification","channel":"notification:42","notifs":[]}"#,
      ),
      (
        Subscription::LivePoints(acc),
        Some("tok"),
        r#"{"type":"subscribed/live_points","channel":"live_points:42","total_live_points":1.0}"#,
      ),
    ];
    for (sub, auth, json) in subs {
      all_ch
        .subscribe(sub.clone(), auth.map(std::string::String::from))
        .unwrap();
      let _ = all_ch.poll_transmit(0);
      all_ch.handle_message_str(json, 1).unwrap();
      assert_eq!(
        all_ch.subscription_state(sub),
        Some(SubscriptionState::Active)
      );
      assert!(matches!(all_ch.poll_event(), Some(WsEvent::Subscribed(_))));
      assert!(matches!(all_ch.poll_event(), Some(WsEvent::Message(_))));
    }
    // Also exercise UpDownCandleSubscription builder + non-subscribed message branch
    let _ = UpDownCandleSubscription::new("eth", "15m", "1s");
    all_ch
      .handle_message_str(
        r#"{"type":"update/height","channel":"height","height":2}"#,
        2,
      )
      .unwrap();
    assert!(matches!(all_ch.poll_event(), Some(WsEvent::Message(_))));
  }

  #[test]
  fn all_trades_becomes_active_with_its_snapshot() {
    let mut session = WsSession::with_defaults();
    session.handle_connected(1_000).unwrap();

    assert!(session.subscribe(Subscription::AllTrades, None).unwrap());
    assert_eq!(
      session.subscription_state(&Subscription::AllTrades),
      Some(SubscriptionState::PendingSubscribe)
    );
    let frame = session.poll_transmit(1_000).unwrap();
    assert_eq!(frame.kind(), WsOutboundKind::Subscribe);
    assert_eq!(
      frame.as_str(),
      r#"{"type":"subscribe","channel":"trade/all"}"#
    );

    session
      .handle_message_str(
        r#"{"type":"subscribed/trade","channel":"trade:all","trades":[]}"#,
        1_050,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&Subscription::AllTrades),
      Some(SubscriptionState::Active)
    );
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Subscribed(Subscription::AllTrades))
    ));
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Message(msg))
        if matches!(msg.as_ref(), WsMessage::SubscribedTrade(tr) if tr.channel() == "trade:all")
    ));
  }

  #[test]
  fn resubscribe_sends_the_same_frame_again() {
    let mut session =
      WsSession::new(WsSessionConfig::public_default().with_max_outbound_messages_per_minute(0));
    session.handle_connected(1_000).unwrap();

    // 1. Public `trade/all` subscription.
    assert!(session.subscribe(Subscription::AllTrades, None).unwrap());
    let orig_trades = session.poll_transmit(1_000).unwrap();
    session
      .handle_message_str(
        r#"{"type":"subscribed/trade","channel":"trade:all","trades":[]}"#,
        1_010,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&Subscription::AllTrades),
      Some(SubscriptionState::Active)
    );
    assert!(!session.subscribe(Subscription::AllTrades, None).unwrap());
    assert_eq!(session.poll_transmit(1_010), None);
    assert!(session.resubscribe(&Subscription::AllTrades).unwrap());
    assert_eq!(
      session.subscription_state(&Subscription::AllTrades),
      Some(SubscriptionState::PendingSubscribe)
    );
    let again_trades = session.poll_transmit(1_020).unwrap();
    assert_eq!(again_trades, orig_trades);

    // 2. Private channel carrying its auth token.
    let priv_sub = Subscription::AccountTx(AccountIndex::new(42));
    assert!(
      session
        .subscribe(
          priv_sub.clone(),
          Some(std::string::String::from("tok-secret")),
        )
        .unwrap()
    );
    let orig_priv = session.poll_transmit(1_020).unwrap();
    assert!(orig_priv.as_str().contains(r#""auth":"tok-secret""#));
    session
      .handle_message_str(
        r#"{"type":"subscribed/account_tx","channel":"account_tx:42","txs":[]}"#,
        1_030,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&priv_sub),
      Some(SubscriptionState::Active)
    );
    assert!(session.resubscribe(&priv_sub).unwrap());
    assert_eq!(
      session.subscription_state(&priv_sub),
      Some(SubscriptionState::PendingSubscribe)
    );
    let again_priv = session.poll_transmit(1_040).unwrap();
    assert_eq!(again_priv, orig_priv);

    // 3. `market_stats` batch subscription with `market_ids` and `partial`.
    assert!(
      session
        .subscribe_with_options(
          Subscription::MarketStatsBatch,
          None,
          Some(std::vec![MarketId::new(0), MarketId::new(1)]),
          Some(true),
        )
        .unwrap()
    );
    let orig_ms = session.poll_transmit(1_040).unwrap();
    assert!(orig_ms.as_str().contains(r#""market_ids":[0,1]"#));
    assert!(orig_ms.as_str().contains(r#""partial":true"#));
    session
      .handle_message_str(
        r#"{"type":"subscribed/market_stats","channel":"market_stats","market_stats":{}}"#,
        1_050,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&Subscription::MarketStatsBatch),
      Some(SubscriptionState::Active)
    );
    assert!(
      session
        .resubscribe(&Subscription::MarketStatsBatch)
        .unwrap()
    );
    assert_eq!(
      session.subscription_state(&Subscription::MarketStatsBatch),
      Some(SubscriptionState::PendingSubscribe)
    );
    let again_ms = session.poll_transmit(1_060).unwrap();
    assert_eq!(again_ms, orig_ms);

    // 4. `bo_market_stats` batch subscription with `market_ids` and `partial`.
    assert!(
      session
        .subscribe_with_options(
          Subscription::BoMarketStatsBatch,
          None,
          Some(std::vec![MarketId::new(4116)]),
          Some(true),
        )
        .unwrap()
    );
    let orig_bo = session.poll_transmit(1_060).unwrap();
    assert!(orig_bo.as_str().contains(r#""channel":"bo_market_stats""#));
    assert!(orig_bo.as_str().contains(r#""market_ids":[4116]"#));
    assert!(orig_bo.as_str().contains(r#""partial":true"#));
    assert!(
      session
        .resubscribe(&Subscription::BoMarketStatsBatch)
        .unwrap()
    );
    let again_bo = session.poll_transmit(1_070).unwrap();
    assert_eq!(again_bo, orig_bo);
  }

  #[test]
  fn resubscribe_before_a_connection_sends_nothing_now() {
    let mut session = WsSession::with_defaults();
    assert!(session.subscribe(Subscription::AllTrades, None).unwrap());
    assert!(session.resubscribe(&Subscription::AllTrades).unwrap());
    assert_eq!(session.poll_transmit(0), None);
    assert_eq!(
      session.subscription_state(&Subscription::AllTrades),
      Some(SubscriptionState::PendingSubscribe)
    );

    session.handle_connected(1_000).unwrap();
    let frame = session.poll_transmit(1_000).unwrap();
    assert_eq!(frame.kind(), WsOutboundKind::Subscribe);
    assert_eq!(
      frame.as_str(),
      r#"{"type":"subscribe","channel":"trade/all"}"#
    );
    assert_eq!(session.poll_transmit(1_000), None);
  }

  #[test]
  fn resubscribe_of_a_stranger_is_false() {
    let mut session = WsSession::with_defaults();
    assert!(!session.resubscribe(&Subscription::AllTrades).unwrap());
    assert_eq!(session.subscription_state(&Subscription::AllTrades), None);

    session.handle_connected(1_000).unwrap();
    assert!(!session.resubscribe(&Subscription::AllTrades).unwrap());
    assert_eq!(session.poll_transmit(1_000), None);
    assert_eq!(session.subscription_state(&Subscription::AllTrades), None);
  }

  #[test]
  fn all_http_operation_weights_match_published_table() {
    fn assert_weights<Op: HttpOperation>(op: &Op, lighter: u32, robinhood: u32) {
      let name = core::any::type_name::<Op>();
      assert_eq!(Op::WEIGHT, lighter, "WEIGHT mismatch for {name}");
      assert_eq!(op.weight(), lighter, "weight() mismatch for {name}");
      assert_eq!(
        op.weight_on(Venue::Lighter),
        lighter,
        "weight_on(Lighter) mismatch for {name}"
      );
      assert_eq!(
        op.weight_on(Venue::Robinhood),
        robinhood,
        "weight_on(Robinhood) mismatch for {name}"
      );
      assert_eq!(
        <&Op as HttpOperation>::weight_on(&op, Venue::Lighter),
        lighter,
        "&T weight_on(Lighter) mismatch for {name}"
      );
      assert_eq!(
        <&Op as HttpOperation>::weight_on(&op, Venue::Robinhood),
        robinhood,
        "&T weight_on(Robinhood) mismatch for {name}"
      );
      assert_eq!(
        op.encode_request().unwrap().weight(),
        lighter,
        "EncodedRequest::weight() mismatch for {name}"
      );
    }

    let acc = AccountIndex::new(42);
    let m = MarketId::new(0);
    let addr = Address::ZERO;

    // Account operations (15)
    assert_weights(&GetAccount::by_index(acc), 300, 150);
    assert_weights(&GetAccountLimits::new(acc, "tok"), 300, 300);
    assert_weights(&GetAccountsByL1Address::new(addr), 300, 300);
    assert_weights(&GetLiquidations::new(acc, 10, "tok"), 300, 300);
    assert_weights(
      &GetAccountPnL::new(acc, CandleResolution::OneDay, 10, 20, 5, "tok"),
      300,
      300,
    );
    assert_weights(&GetPositionFunding::new(acc, 10, "tok"), 300, 300);
    assert_weights(&GetPublicPoolsMetadata::new(0, 10), 300, 300);
    assert_weights(&GetApiKeys::all(acc), 150, 150);
    assert_weights(&GetApiTokens::new(acc, "tok"), 300, 300);
    assert_weights(
      &CreateApiToken::new(acc, "reader", 1_800_000_000, false, "tok"),
      10_000,
      23_000,
    );
    assert_weights(&RevokeApiToken::new(acc, 7, "tok"), 3_000, 3_000);
    assert_weights(&GetNextNonce::new(acc, ApiKeyIndex::new(4)), 6, 6);
    assert_weights(&GetAccountActiveOrders::new(acc, m, "tok"), 100, 100);
    assert_weights(&GetAccountInactiveOrders::new(acc, 10, "tok"), 100, 100);
    assert_weights(
      &GetAccountOrders::new(std::vec![ClientOrderIndex::new(1)], "tok"),
      100,
      100,
    );
    assert_weights(&GetAccountMetadata::by_index(acc), 300, 300);
    assert_weights(&BuyVolumeQuota::purchase(100_000, "{}"), 300, 300);
    assert_weights(&ChangeAccountTier::new(acc, "plus", "tok"), 3_000, 3_000);
    assert_weights(&GetL1Metadata::new(addr, "tok"), 300, 300);
    assert_weights(&GetPnlLeaderboard::new(), 300, 300);
    assert_weights(&GetMakerOnlyApiKeys::new(acc, "tok"), 300, 300);
    assert_weights(&SetMakerOnlyApiKeys::new(acc, "[]", "tok"), 300, 300);
    assert_weights(
      &SetApiKeyRestrictions::new(
        acc,
        ApiKeyIndex::new(4),
        "0x02",
        "[]",
        0,
        1_796_600_000,
        "0x1",
      ),
      300,
      300,
    );
    assert_weights(
      &GetAccountOrderFills::new(acc, m, 100, 200, 10, "tok"),
      300,
      300,
    );
    assert_weights(&GetExport::new(ExportRecordType::Trade, "tok"), 300, 300);
    assert_weights(
      &GetHistoricalTradesExport::new(addr, "2026-01-15", "tok"),
      300,
      300,
    );
    assert_weights(
      &SetAccountMetadata::new(acc, acc, ApiKeyIndex::new(4), "{}", "tok"),
      3_000,
      3_000,
    );

    // System operations (10)
    assert_weights(&GetStatus, 300, 300);
    assert_weights(&GetContractAddress, 300, 300);
    assert_weights(&GetCurrentHeight, 300, 300);
    assert_weights(&GetFaucet::new(addr), 300, 300);
    assert_weights(&GetSystemConfig, 300, 300);
    assert_weights(&GetLayer1BasicInfo, 300, 300);
    assert_weights(&GetWithdrawalDelay, 300, 300);
    assert_weights(&GetTransferFeeInfo::new(acc), 500, 500);
    assert_weights(&GetAnnouncements, 300, 300);
    assert_weights(&GetFeeTiers::new(), 300, 300);

    // Market operations (11)
    assert_weights(&GetOrderBooks::all(), 300, 300);
    assert_weights(&GetOrderBookDetails::all(), 300, 300);
    assert_weights(&GetOrderBookOrders::new(m, 10), 300, 300);
    assert_weights(&GetRecentTrades::new(m, 10), 600, 600);
    assert_weights(&GetTrades::new(TradeSortBy::Timestamp, 10), 200, 600);
    assert_weights(
      &GetCandles::new(m, CandleResolution::OneHour, 100, 200, 5),
      300,
      300,
    );
    assert_weights(
      &GetMarkPriceCandles::new(m, CandleResolution::OneHour, 100, 200, 5),
      300,
      300,
    );
    assert_weights(&GetFundingRates, 300, 300);
    assert_weights(
      &GetFundings::new(m, CandleResolution::OneHour, 10, 20, 5),
      300,
      300,
    );
    assert_weights(&GetExchangeStats, 300, 300);
    assert_weights(&GetAssetDetails::all(), 300, 300);
    assert_weights(&GetMarketPriceCharts::all(), 300, 300);
    assert_weights(&GetAggregatedTrades::new(acc), 300, 300);

    // Transaction & bridge operations (12)
    assert_weights(
      &SendTx::from(SignedTx::new(TxType::L2CancelOrder, "{}")),
      6,
      6,
    );
    assert_weights(
      &SendTxBatch::from_signed_txs(&[
        SignedTx::new(TxType::L2CancelOrder, "{}"),
        SignedTx::new(TxType::L2CancelOrder, "{}"),
      ])
      .unwrap(),
      6,
      6,
    );
    assert_weights(&GetTx::by_hash("deadbeef"), 300, 300);
    assert_weights(&GetTxFromL1TxHash::new("0xabc"), 50, 50);
    assert_weights(&GetAccountTxs::new(acc, 10, "tok"), 300, 300);
    assert_weights(&GetDepositHistory::new(acc, addr, "tok"), 300, 300);
    assert_weights(&GetWithdrawHistory::new(acc, "tok"), 300, 300);
    assert_weights(&GetTransferHistory::new(acc, "tok"), 300, 300);
    assert_weights(&GetBridgeSupportedNetworks, 300, 300);
    assert_weights(&GetFastBridgeInfo, 300, 300);
    assert_weights(&GetFastWithdrawalInfo::new(acc, "tok"), 300, 300);
    assert_weights(&FastWithdraw::new("{}", addr, "tok"), 3_000, 3_000);
    assert_weights(
      &CreateIntentAddress::new("42161", addr, Decimal::ONE),
      3_000,
      3_000,
    );
    assert_weights(&GetLatestDeposit::new(addr), 100, 100);

    // Authenticated<Op> forwards both WEIGHT and venue-specific weight_on
    assert_weights(&GetAccount::by_index(acc).authenticated("tok"), 300, 150);
    assert_weights(
      &GetNextNonce::new(acc, ApiKeyIndex::new(4)).authenticated("tok"),
      6,
      6,
    );

    // Fee credits operations (3)
    assert_weights(&GetLeaseOptions, 300, 300);
    assert_weights(&GetLeases::new(acc, "tok"), 300, 300);
    assert_weights(&LitLease::new("{}", 100_000_000, 30, "tok"), 300, 300);

    // Info, stats, oracle, and token list operations (7)
    assert_weights(
      &GetExchangeMetrics::new(ExchangeMetricPeriod::Week, ExchangeMetricKind::Volume),
      120,
      120,
    );
    assert_weights(&GetExecuteStats::new(ExecuteStatsPeriod::Day), 120, 120);
    assert_weights(&GetPartnerStats::new(acc), 300, 300);
    assert_weights(&GetPartnerStatsV2::new(std::vec![acc]), 300, 300);
    assert_weights(&GetPriceOracleInfo::all(), 300, 300);
    assert_weights(&GetSyntheticSpotInfo::new("US500"), 300, 300);
    assert_weights(&GetTokenList, 300, 300);

    // Notification operations (2)
    assert_weights(&AckNotification::all(acc, "tok"), 3_000, 3_000);
    assert_weights(&GetNotificationHistory::new(acc, "tok"), 300, 300);

    // Points operations (2)
    assert_weights(&GetLeaderboard::new(PointsLeaderboardType::All), 300, 300);
    assert_weights(&GetLivePointsTotal::new(acc, "tok"), 300, 300);

    // Referral operations (8)
    assert_weights(&CreateReferralCode::new(acc, "tok"), 3_000, 3_000);
    assert_weights(&GetReferralCode::new(acc, "tok"), 300, 300);
    assert_weights(
      &UpdateReferralKickback::new(acc, Decimal::from(10u8), "tok"),
      3_000,
      3_000,
    );
    assert_weights(&GetReferralPoints::new(acc, "tok"), 300, 300);
    assert_weights(&GetReferralStats::new(addr, "tok"), 300, 300);
    assert_weights(&UpdateReferralCode::new(acc, "CODE", "tok"), 3_000, 3_000);
    assert_weights(&UseReferralCode::new(addr, "CODE", "tok"), 3_000, 3_000);
    assert_weights(&GetUserReferrals::new(addr, "tok"), 300, 300);

    // Binary options operations (7)
    assert_weights(&CreateEvent::new(acc, "Match", 1_000, 2_000), 300, 300);
    assert_weights(&RegisterEventOrderBook::new(acc, 7, m), 300, 300);
    assert_weights(&UpdateEvent::new(7, acc, "Match", 1_000, 2_000), 300, 300);
    assert_weights(&GetEvents::new(), 300, 300);
    assert_weights(&GetOperatorMarkets::new(acc), 300, 300);
    assert_weights(&GetBoPnL::new(acc, "tok"), 300, 300);
    assert_weights(&GetUpDownCandles::new("btc", "5m", 100, 200), 300, 300);

    // RFQ operations (5)
    assert_weights(
      &CreateRfq::by_base_amount(m, Decimal::ONE, RfqDirection::Buy, "tok"),
      800,
      300,
    );
    assert_weights(&GetRfq::new(5001, "tok"), 300, 300);
    assert_weights(&ListRfqs::new("tok"), 300, 300);
    assert_weights(
      &RespondToRfq::new(5001, RfqResponseStatus::Acknowledged, "tok"),
      300,
      300,
    );
    assert_weights(
      &UpdateRfq::new(5001, RfqUpdateStatus::Closed, "tok"),
      300,
      300,
    );

    // Guild operations (16)
    assert_weights(&GetGuild::new(1), 300, 300);
    assert_weights(&GetGuildByReferralCode::new("CODE"), 300, 300);
    assert_weights(&GetGuildList::new(), 300, 300);
    assert_weights(&GetGuildLeaderboard::new(), 300, 300);
    assert_weights(&GetGuildDuel::new(1), 300, 300);
    assert_weights(&GetGuildDuelList::new(), 300, 300);
    assert_weights(&GetGuildDuelMetrics, 300, 300);
    assert_weights(&GetGuildMembership::new(acc, "tok"), 300, 300);
    assert_weights(&GetMyGuildDuel::new(acc, 1, "tok"), 300, 300);
    assert_weights(&GetMyGuildDuels::new(acc, "tok"), 300, 300);
    assert_weights(&AcceptGuildDuel::new(acc, 1, 1, "tok"), 300, 300);
    assert_weights(
      &ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        3,
        "tok",
      ),
      300,
      300,
    );
    assert_weights(&DeclineGuildDuel::new(acc, 1, 1, "tok"), 300, 300);
    assert_weights(&StakeGuildDuel::new(acc, 1, "0x01", "tok"), 300, 300);
    assert_weights(&RequestJoinGuild::new(acc, 1, "tok"), 300, 300);
    assert_weights(&LeaveGuild::new(acc, "tok"), 300, 300);

    // Explorer operations (13)
    assert_weights(&GetExplorerBlocks, 1, 1);
    assert_weights(&GetExplorerBlock::new(BlockHeight::new(1)), 5, 1);
    assert_weights(&GetExplorerBatches, 1, 1);
    assert_weights(&GetExplorerBatch::new(BatchNumber::new(1)), 1, 1);
    assert_weights(&GetExplorerMarkets, 1, 1);
    assert_weights(&GetExplorerTotal, 1, 1);
    assert_weights(&GetExplorerLog::new("0xab"), 1, 1);
    assert_weights(&GetExplorerAccountLogs::new("42"), 4, 2);
    assert_weights(&GetExplorerAccountAssets::new("42"), 1, 1);
    assert_weights(&GetExplorerAccountPositions::new("42"), 2, 2);
    assert_weights(&GetExplorerMarketLogs::new("ETH"), 1, 1);
    assert_weights(&SearchExplorer::new("42"), 3, 3);
    assert_weights(&GetExplorerTxStats::default(), 1, 1);
  }

  #[test]
  fn standard_rate_limit_budget_window_quotas() {
    // 60 requests of weight 300 fit in one 60 s window (`min_weight = 400` -> 60 * 400 = 24,000).
    let mut b_300 = RateLimitBudget::with_standard_defaults(0);
    for _ in 0..60 {
      assert_eq!(b_300.try_acquire(300, 0), Ok(()));
    }
    assert_eq!(b_300.available(0), 0);
    assert_eq!(b_300.try_acquire(300, 0), Err(1_000));
    // Weight 0 remains free even when exhausted.
    assert_eq!(b_300.try_acquire(0, 0), Ok(()));

    // 48 requests of `transferFeeInfo` (weight 500 -> 48 * 500 = 24,000) fit in one window.
    let mut b_tfi = RateLimitBudget::with_standard_defaults(0);
    for _ in 0..48 {
      assert_eq!(b_tfi.try_acquire(GetTransferFeeInfo::WEIGHT, 0), Ok(()));
    }
    assert_eq!(b_tfi.available(0), 0);
    assert_eq!(b_tfi.try_acquire(GetTransferFeeInfo::WEIGHT, 0), Err(1_250));

    // 8 requests of weight 3,000 (8 * 3,000 = 24,000) fit in one window.
    let mut b_3000 = RateLimitBudget::with_standard_defaults(0);
    for _ in 0..8 {
      assert_eq!(b_3000.try_acquire(3_000, 0), Ok(()));
    }
    assert_eq!(b_3000.available(0), 0);
    assert_eq!(b_3000.try_acquire(3_000, 0), Err(7_500));

    // `RateLimitConfig` serde defaults `minWeight` to 0 when omitted and round-trips cleanly.
    let legacy: RateLimitConfig =
      serde_json::from_str(r#"{"maxWeight":24000,"windowMs":60000}"#).unwrap();
    assert_eq!(legacy, RateLimitConfig::premium_default());
    assert_eq!(legacy.min_weight(), 0);

    let std_json = serde_json::to_string(&RateLimitConfig::standard_default()).unwrap();
    let std_back: RateLimitConfig = serde_json::from_str(&std_json).unwrap();
    assert_eq!(std_back, RateLimitConfig::standard_default());
    assert_eq!(std_back.min_weight(), 400);

    // Unknown fields on client configuration structs are always rejected.
    assert!(
      serde_json::from_str::<RateLimitConfig>(
        r#"{"maxWeight":24000,"windowMs":60000,"unknownField":true}"#
      )
      .is_err()
    );
    let env_ok: Environment =
      serde_json::from_str(r#"{"venue":"lighter","network":"mainnet"}"#).unwrap();
    assert_eq!(env_ok, Environment::LIGHTER_MAINNET);
    assert!(
      serde_json::from_str::<Environment>(
        r#"{"venue":"lighter","network":"mainnet","unknownField":true}"#
      )
      .is_err()
    );
    let ep_ok: crate::EndpointOptions =
      serde_json::from_str(r#"{"environment":{"venue":"lighter","network":"mainnet"}}"#).unwrap();
    assert_eq!(ep_ok, crate::EndpointOptions::default());
    assert!(
      serde_json::from_str::<crate::EndpointOptions>(
        r#"{"environment":{"venue":"lighter","network":"mainnet"},"unknownField":true}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<crate::EndpointOptions>(
        r#"{"environment":{"venue":"lighter","network":"mainnet","unknownField":true}}"#
      )
      .is_err()
    );
  }

  #[test]
  fn authenticated_wrapper_and_pr2_operations() {
    let acc = AccountIndex::new(42);
    let addr = Address::from_str("0x0000000000000000000000000000000000000001").unwrap();

    // 1. Authenticated<Op> wrapper on public reads + empty token rejection + Debug redaction.
    let auth_acc: Authenticated<GetAccount> = GetAccount::by_index(acc).authenticated("ro:tok");
    assert_eq!(Authenticated::<GetAccount>::ENDPOINT, EndpointKind::Rest);
    assert_eq!(Authenticated::<GetAccount>::METHOD, HttpMethod::Get);
    assert_eq!(Authenticated::<GetAccount>::WEIGHT, 300);
    assert_eq!(auth_acc.weight(), 300);
    assert_eq!(auth_acc.weight_on(Venue::Lighter), 300);
    assert_eq!(auth_acc.weight_on(Venue::Robinhood), 150);
    assert!(!std::format!("{auth_acc:?}").contains("ro:tok"));
    let auth_acc_req = auth_acc.encode_request().unwrap();
    assert_eq!(
      auth_acc_req.path_and_query(),
      "/api/v1/account?by=index&value=42"
    );
    assert_eq!(
      auth_acc_req.auth_token().map(AuthToken::as_str),
      Some("ro:tok")
    );
    assert!(
      auth_acc
        .decode_response(200, br#"{"code":200,"total":0,"accounts":[]}"#)
        .unwrap()
        .accounts()
        .is_empty()
    );

    // Reference operation wrapped via (&op).authenticated(...).
    let nonce_op = GetNextNonce::new(acc, ApiKeyIndex::new(4));
    let auth_nonce_ref = (&nonce_op).authenticated("ro:nonce-tok");
    let auth_nonce_req = auth_nonce_ref.encode_request().unwrap();
    assert_eq!(
      auth_nonce_req.path_and_query(),
      "/api/v1/nextNonce?account_index=42&api_key_index=4"
    );
    assert_eq!(
      auth_nonce_req.auth_token().map(AuthToken::as_str),
      Some("ro:nonce-tok")
    );
    assert_eq!(auth_nonce_req.weight(), 6);

    assert!(matches!(
      GetStatus.authenticated("").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(matches!(
      GetCurrentHeight.authenticated("").encode_request(),
      Err(EncodeError::MissingAuth)
    ));

    // 2. GET /api/v1/currentHeight
    let ch_req = GetCurrentHeight.encode_request().unwrap();
    assert_eq!(ch_req.method(), HttpMethod::Get);
    assert_eq!(ch_req.endpoint(), EndpointKind::Rest);
    assert_eq!(ch_req.path_and_query(), "/api/v1/currentHeight");
    assert_eq!(ch_req.auth_token(), None);
    assert_eq!(ch_req.weight(), 300);
    let ch_resp = GetCurrentHeight
      .decode_response(200, br#"{"code":200,"height":4575}"#)
      .unwrap();
    assert_eq!(ch_resp.code(), ErrorCode::OK);
    assert_eq!(ch_resp.height(), BlockHeight::new(4575));
    assert!(
      GetCurrentHeight
        .decode_response(200, br#"{"code":20001,"message":"bad request"}"#)
        .unwrap_err()
        .is_api()
    );

    // 3. GET /api/v1/accountTxs
    assert!(matches!(
      GetAccountTxs::new(acc, 10, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(matches!(
      GetAccountTxs::new(acc, 0, "tok").encode_request(),
      Err(EncodeError::InvalidInput(_))
    ));
    let atx_basic = GetAccountTxs::new(acc, 25, "tok-txs");
    assert_eq!(atx_basic.account_index(), acc);
    assert_eq!(atx_basic.limit(), 25);
    assert_eq!(atx_basic.auth_token().as_str(), "tok-txs");
    assert_eq!(atx_basic.index(), None);
    assert_eq!(atx_basic.types(), None);
    let atx_basic_req = atx_basic.encode_request().unwrap();
    assert_eq!(atx_basic_req.method(), HttpMethod::Get);
    assert_eq!(
      atx_basic_req.path_and_query(),
      "/api/v1/accountTxs?by=account_index&value=42&limit=25"
    );
    assert_eq!(
      atx_basic_req.auth_token().map(AuthToken::as_str),
      Some("tok-txs")
    );

    let atx_filtered = GetAccountTxs::new(acc, 10, "tok-txs")
      .with_index(1000)
      .with_types(std::vec![TxType::L2CreateOrder, TxType::L2CancelOrder]);
    assert_eq!(atx_filtered.index(), Some(1000));
    assert_eq!(
      atx_filtered.types(),
      Some(&[TxType::L2CreateOrder, TxType::L2CancelOrder][..])
    );
    let atx_filtered_req = atx_filtered.encode_request().unwrap();
    assert_eq!(
      atx_filtered_req.path_and_query(),
      "/api/v1/accountTxs?by=account_index&value=42&limit=10&index=1000&types=14&types=15"
    );
    let atx_resp = atx_filtered
      .decode_response(
        200,
        br#"{"code":200,"txs":[{"hash":"0x1","type":14,"info":"{}","event_info":"{}","status":2,"transaction_index":0,"l1_address":"0x0","account_index":42,"nonce":7,"expire_at":1,"block_height":100,"queued_at":1,"executed_at":1,"sequence_index":1001,"parent_hash":"","api_key_index":4,"transaction_time":1,"committed_at":0,"verified_at":0}]}"#,
      )
      .unwrap();
    assert_eq!(atx_resp.txs().len(), 1);
    assert_eq!(atx_resp.txs()[0].sequence_index(), 1001);
    assert!(
      atx_filtered
        .decode_response(400, br#"{"code":20001,"message":"unauthorized"}"#)
        .unwrap_err()
        .is_api()
    );

    // 4. GET /api/v1/tokens
    assert!(matches!(
      GetApiTokens::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let get_toks = GetApiTokens::new(acc, "tok-list");
    assert_eq!(get_toks.account_index(), acc);
    assert_eq!(get_toks.auth_token().as_str(), "tok-list");
    let get_toks_req = get_toks.encode_request().unwrap();
    assert_eq!(get_toks_req.method(), HttpMethod::Get);
    assert_eq!(
      get_toks_req.path_and_query(),
      "/api/v1/tokens?account_index=42"
    );
    assert_eq!(
      get_toks_req.auth_token().map(AuthToken::as_str),
      Some("tok-list")
    );
    let get_toks_resp = get_toks
      .decode_response(
        200,
        br#"{"code":200,"api_tokens":[{"token_id":1,"name":"dashboard","account_index":42,"expiry":1800000000,"sub_account_access":false,"revoked":false,"scopes":"read.*"},{"token_id":2,"api_token":"ro:42:all:1800000000:0000000000000000","name":"audit-reader","account_index":42,"expiry":1800000000,"sub_account_access":true,"revoked":false,"scopes":"read.*"}]}"#,
      )
      .unwrap();
    assert_eq!(get_toks_resp.api_tokens().len(), 2);
    assert!(!std::format!("{get_toks_resp:?}").contains("ro:42:all:1800000000:0000000000000000"));

    // 5. POST /api/v1/tokens/create
    assert!(matches!(
      CreateApiToken::new(acc, "bot-reader", 1_800_000_000, false, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let create_tok = CreateApiToken::new(acc, "bot-reader", 1_800_000_000, false, "tok-create");
    assert_eq!(create_tok.account_index(), acc);
    assert_eq!(create_tok.name(), "bot-reader");
    assert_eq!(create_tok.expiry(), 1_800_000_000);
    assert!(!create_tok.sub_account_access());
    assert_eq!(create_tok.auth_token().as_str(), "tok-create");
    assert_eq!(create_tok.scopes(), None);
    let create_req = create_tok.encode_request().unwrap();
    assert_eq!(create_req.method(), HttpMethod::Post);
    assert_eq!(create_req.path_and_query(), "/api/v1/tokens/create");
    assert_eq!(
      create_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(
      create_req.auth_token().map(AuthToken::as_str),
      Some("tok-create")
    );
    assert_eq!(
      core::str::from_utf8(create_req.body_bytes()).unwrap(),
      "name=bot-reader&account_index=42&expiry=1800000000&sub_account_access=false"
    );

    let create_scoped = CreateApiToken::new(acc, "bot-reader", 1_800_000_000, true, "tok-create")
      .with_scopes("read.*");
    assert_eq!(create_scoped.scopes(), Some("read.*"));
    let create_scoped_req = create_scoped.encode_request().unwrap();
    assert_eq!(
      core::str::from_utf8(create_scoped_req.body_bytes()).unwrap(),
      "name=bot-reader&account_index=42&expiry=1800000000&sub_account_access=true&scopes=read.%2A"
    );
    let create_resp = create_scoped
      .decode_response(
        200,
        br#"{"code":200,"token_id":3,"api_token":"ro:42:single:1800000000:0000000000000000","name":"bot-reader","account_index":42,"expiry":1800000000,"sub_account_access":false,"revoked":false,"scopes":"read.*"}"#,
      )
      .unwrap();
    assert_eq!(create_resp.token_id(), 3);
    assert_eq!(
      create_resp.api_token(),
      Some("ro:42:single:1800000000:0000000000000000")
    );
    assert!(!std::format!("{create_resp:?}").contains("ro:42:single:1800000000:0000000000000000"));

    // 6. POST /api/v1/tokens/revoke
    assert!(matches!(
      RevokeApiToken::new(acc, 3, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let revoke_tok = RevokeApiToken::new(acc, 3, "tok-revoke");
    assert_eq!(revoke_tok.account_index(), acc);
    assert_eq!(revoke_tok.token_id(), 3);
    assert_eq!(revoke_tok.auth_token().as_str(), "tok-revoke");
    let revoke_req = revoke_tok.encode_request().unwrap();
    assert_eq!(revoke_req.method(), HttpMethod::Post);
    assert_eq!(revoke_req.path_and_query(), "/api/v1/tokens/revoke");
    assert_eq!(
      revoke_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(
      revoke_req.auth_token().map(AuthToken::as_str),
      Some("tok-revoke")
    );
    assert_eq!(
      core::str::from_utf8(revoke_req.body_bytes()).unwrap(),
      "token_id=3&account_index=42"
    );
    let revoke_resp = revoke_tok
      .decode_response(200, br#"{"code":200,"token_id":3,"revoked":true}"#)
      .unwrap();
    assert_eq!(revoke_resp.token_id(), 3);
    assert!(revoke_resp.revoked());

    // 7. POST /api/v1/fastwithdraw
    assert!(matches!(
      FastWithdraw::new(r#"{"FromAccountIndex":42}"#, addr, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(matches!(
      FastWithdraw::new("", addr, "tok-fw").encode_request(),
      Err(EncodeError::InvalidInput(_))
    ));
    let fw = FastWithdraw::new(r#"{"FromAccountIndex":42}"#, addr, "tok-fw");
    assert_eq!(fw.tx_info(), r#"{"FromAccountIndex":42}"#);
    assert_eq!(fw.to_address(), addr);
    assert_eq!(fw.auth_token().as_str(), "tok-fw");
    let fw_req = fw.encode_request().unwrap();
    assert_eq!(fw_req.method(), HttpMethod::Post);
    assert_eq!(fw_req.path_and_query(), "/api/v1/fastwithdraw");
    assert_eq!(
      fw_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(fw_req.auth_token().map(AuthToken::as_str), Some("tok-fw"));
    assert_eq!(
      core::str::from_utf8(fw_req.body_bytes()).unwrap(),
      "tx_info=%7B%22FromAccountIndex%22%3A42%7D&to_address=0x0000000000000000000000000000000000000001"
    );
    let fw_resp = fw
      .decode_response(
        200,
        br#"{"code":200,"tx_hash":"00000000000000000000000000000000000000000000000000000000000000000000000000000002","predicted_execution_time_ms":1797646532844}"#,
      )
      .unwrap();
    assert_eq!(
      fw_resp.predicted_execution_time_ms(),
      Some(1_797_646_532_844)
    );
    let fw_no_pred = fw
      .decode_response(200, br#"{"code":200,"tx_hash":"0x1234"}"#)
      .unwrap();
    assert_eq!(fw_no_pred.tx_hash(), "0x1234");
    assert_eq!(fw_no_pred.predicted_execution_time_ms(), None);

    // 8. GET /api/v1/faucet (testnet-only operation; offline encoding & decoding only)
    let faucet_default = GetFaucet::new(addr);
    assert_eq!(faucet_default.l1_address(), addr);
    assert_eq!(faucet_default.do_l1_transfer(), None);
    let faucet_req = faucet_default.encode_request().unwrap();
    assert_eq!(faucet_req.method(), HttpMethod::Get);
    assert_eq!(
      faucet_req.path_and_query(),
      "/api/v1/faucet?l1_address=0x0000000000000000000000000000000000000001"
    );
    assert_eq!(faucet_req.auth_token(), None);

    let faucet_no_l1 = GetFaucet::new(addr).with_do_l1_transfer(false);
    assert_eq!(faucet_no_l1.do_l1_transfer(), Some(false));
    assert_eq!(
      faucet_no_l1.encode_request().unwrap().path_and_query(),
      "/api/v1/faucet?l1_address=0x0000000000000000000000000000000000000001&do_l1_transfer=false"
    );
    let faucet_resp = faucet_no_l1
      .decode_response(200, br#"{"code":200,"message":"faucet deposit queued"}"#)
      .unwrap();
    assert_eq!(faucet_resp.code(), ErrorCode::OK);
    assert_eq!(faucet_resp.message(), Some("faucet deposit queued"));
  }

  #[test]
  fn pr6_trading_account_and_money_operations() {
    let acc = AccountIndex::new(42);
    let sub_acc = AccountIndex::new(281_474_976_710_600);
    let m = MarketId::new(4096);
    let addr = Address::from_str("0x0000000000000000000000000000000000000001").unwrap();

    // 1. GET /api/v1/accountMetadata (public & Authenticated<GetAccountMetadata>)
    let meta_idx = GetAccountMetadata::by_index(acc);
    assert_eq!(meta_idx.lookup(), AccountLookup::Index(acc));
    assert_eq!(meta_idx.cursor(), None);
    let meta_idx_req = meta_idx.encode_request().unwrap();
    assert_eq!(meta_idx_req.method(), HttpMethod::Get);
    assert_eq!(
      meta_idx_req.path_and_query(),
      "/api/v1/accountMetadata?by=index&value=42"
    );
    assert_eq!(meta_idx_req.auth_token(), None);

    let meta_addr = GetAccountMetadata::by_l1_address(addr)
      .with_cursor("cur-1")
      .authenticated("ro:meta-secret");
    assert!(!std::format!("{meta_addr:?}").contains("ro:meta-secret"));
    let meta_addr_req = meta_addr.encode_request().unwrap();
    assert_eq!(
      meta_addr_req.path_and_query(),
      "/api/v1/accountMetadata?by=l1_address&value=0x0000000000000000000000000000000000000001&cursor=cur-1"
    );
    assert_eq!(
      meta_addr_req.auth_token().map(AuthToken::as_str),
      Some("ro:meta-secret")
    );
    assert!(matches!(
      GetAccountMetadata::by_index(acc)
        .authenticated("")
        .encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let meta_resp = meta_idx
      .decode_response(
        200,
        br#"{"code":200,"account_metadatas":[{"account_index":42,"name":"Main","description":"","can_invite":true,"referral_points_percentage":"10.0","can_rfq":false,"can_rfq_market_ids":[],"agent_enabled":false,"created_at":1737098583,"metadata":{"color":""}}]}"#,
      )
      .unwrap();
    assert_eq!(meta_resp.account_metadatas().len(), 1);
    assert_eq!(meta_resp.account_metadatas()[0].name(), "Main");

    // 2. POST /api/v1/buyVolumeQuota (new purchase, pending claim, optional auth & header auth)
    assert!(
      BuyVolumeQuota::purchase(0, r#"{"Amount":500}"#)
        .encode_request()
        .is_err()
    );
    assert!(BuyVolumeQuota::purchase(100, "").encode_request().is_err());
    assert!(BuyVolumeQuota::claim(100, "").encode_request().is_err());
    assert!(matches!(
      BuyVolumeQuota::purchase(100, r#"{"Amount":500}"#)
        .with_auth("")
        .encode_request(),
      Err(EncodeError::MissingAuth)
    ));

    let bvq_purchase = BuyVolumeQuota::purchase(1_000_000, r#"{"ToAccountIndex":765210}"#)
      .with_destination_l1_address(addr)
      .with_auth("body-secret-tok");
    assert_eq!(bvq_purchase.quota(), 1_000_000);
    assert!(bvq_purchase.payment().is_tx_info());
    assert_eq!(bvq_purchase.destination_l1_address(), Some(addr));
    assert_eq!(
      bvq_purchase.auth().map(AuthToken::as_str),
      Some("body-secret-tok")
    );
    assert!(!std::format!("{bvq_purchase:?}").contains("body-secret-tok"));
    let bvq_req = bvq_purchase.encode_request().unwrap();
    assert_eq!(bvq_req.method(), HttpMethod::Post);
    assert_eq!(bvq_req.path_and_query(), "/api/v1/buyVolumeQuota");
    assert_eq!(
      bvq_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(
      core::str::from_utf8(bvq_req.body_bytes()).unwrap(),
      "quota=1000000&tx_info=%7B%22ToAccountIndex%22%3A765210%7D&destination_l1_address=0x0000000000000000000000000000000000000001&auth=body-secret-tok"
    );

    let bvq_claim = BuyVolumeQuota::claim(1_000_000, "0xabc123").authenticated("hdr-secret-tok");
    let bvq_claim_req = bvq_claim.encode_request().unwrap();
    assert_eq!(
      bvq_claim_req.auth_token().map(AuthToken::as_str),
      Some("hdr-secret-tok")
    );
    assert_eq!(
      core::str::from_utf8(bvq_claim_req.body_bytes()).unwrap(),
      "quota=1000000&tx_hash=0xabc123"
    );
    let bvq_resp = bvq_claim
      .decode_response(
        200,
        br#"{"code":200,"tx_hash":"0xabc123","l1_address":"0x0000000000000000000000000000000000000001","quota":1000000,"volume_quota_remaining":2500000,"status":"credited"}"#,
      )
      .unwrap();
    assert_eq!(bvq_resp.status(), VolumeQuotaPurchaseStatus::Credited);
    assert_eq!(bvq_resp.volume_quota_remaining(), Some(2_500_000));

    // 3. POST /api/v1/changeAccountTier
    assert!(matches!(
      ChangeAccountTier::new(acc, "plus", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      ChangeAccountTier::new(acc, "", "tok")
        .encode_request()
        .is_err()
    );
    let cat = ChangeAccountTier::new(acc, "advanced", "tier-secret");
    assert_eq!(cat.account_index(), acc);
    assert_eq!(cat.new_tier(), "advanced");
    assert_eq!(cat.auth_token().as_str(), "tier-secret");
    assert!(!std::format!("{cat:?}").contains("tier-secret"));
    let cat_req = cat.encode_request().unwrap();
    assert_eq!(cat_req.method(), HttpMethod::Post);
    assert_eq!(cat_req.path_and_query(), "/api/v1/changeAccountTier");
    assert_eq!(
      cat_req.auth_token().map(AuthToken::as_str),
      Some("tier-secret")
    );
    assert_eq!(
      core::str::from_utf8(cat_req.body_bytes()).unwrap(),
      "account_index=42&new_tier=advanced"
    );
    assert!(
      cat
        .decode_response(200, br#"{"code":200,"message":"ok"}"#)
        .unwrap()
        .code()
        .is_ok()
    );

    // 4. GET /api/v1/l1Metadata
    assert!(matches!(
      GetL1Metadata::new(addr, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let l1m = GetL1Metadata::new(addr, "l1-secret");
    assert_eq!(l1m.l1_address(), addr);
    assert_eq!(l1m.auth_token().as_str(), "l1-secret");
    assert!(!std::format!("{l1m:?}").contains("l1-secret"));
    let l1m_req = l1m.encode_request().unwrap();
    assert_eq!(l1m_req.method(), HttpMethod::Get);
    assert_eq!(
      l1m_req.path_and_query(),
      "/api/v1/l1Metadata?l1_address=0x0000000000000000000000000000000000000001"
    );
    assert_eq!(
      l1m_req.auth_token().map(AuthToken::as_str),
      Some("l1-secret")
    );
    let l1m_resp = l1m
      .decode_response(
        200,
        br#"{"l1_address":"0x0000000000000000000000000000000000000001","can_invite":true,"referral_points_percentage":"10.0","referral_program_kickback":"5.0","referral_program_kickback_history":[{"date":1796600000,"percentage":"5.0"}],"can_create_guild":true}"#,
      )
      .unwrap();
    assert_eq!(l1m_resp.l1_address(), addr);
    assert!(l1m_resp.can_invite());
    assert!(
      l1m
        .decode_response(200, br#"{"code":20001,"message":"missing auth"}"#)
        .unwrap_err()
        .is_api()
    );

    // 5. GET /api/v1/pnlLeaderboard
    assert!(
      GetPnlLeaderboard::new()
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    let lb_default = GetPnlLeaderboard::new();
    assert_eq!(
      lb_default.encode_request().unwrap().path_and_query(),
      "/api/v1/pnlLeaderboard"
    );
    let lb_filtered = GetPnlLeaderboard::new()
      .with_time_window(LeaderboardTimeWindow::SevenDays)
      .with_sort_by(PnlLeaderboardSortBy::Roi)
      .with_sort_dir(SortDirection::Desc)
      .with_limit(25)
      .with_offset(50)
      .with_search("alpha")
      .with_l1_addresses("0x0000000000000000000000000000000000000001")
      .with_integrator_account_index(AccountIndex::new(9));
    assert_eq!(
      lb_filtered.time_window(),
      Some(LeaderboardTimeWindow::SevenDays)
    );
    assert_eq!(lb_filtered.sort_by(), Some(PnlLeaderboardSortBy::Roi));
    assert_eq!(lb_filtered.sort_dir(), Some(SortDirection::Desc));
    assert_eq!(lb_filtered.limit(), Some(25));
    assert_eq!(lb_filtered.offset(), Some(50));
    assert_eq!(lb_filtered.search(), Some("alpha"));
    assert_eq!(
      lb_filtered.integrator_account_index(),
      Some(AccountIndex::new(9))
    );
    assert_eq!(
      lb_filtered.encode_request().unwrap().path_and_query(),
      "/api/v1/pnlLeaderboard?time_window=7d&sort_by=roi&sort_dir=desc&limit=25&offset=50&search=alpha&l1_addresses=0x0000000000000000000000000000000000000001&integrator_account_index=9"
    );
    let lb_resp = lb_filtered
      .decode_response(
        200,
        br#"{"code":200,"entries":[{"rank":1,"l1_address":"0x0000000000000000000000000000000000000001","account_value":1000.0,"pnl":250.5,"roi":25.05,"volume":5000.0,"streak":2,"longest_streak":5,"net_position":100.0,"biggest_position_value":100.0}],"total":1,"updated_at":1798171200}"#,
      )
      .unwrap();
    assert_eq!(lb_resp.total(), 1);
    assert_eq!(lb_resp.entries()[0].rank(), 1);

    // 6. GET /api/v1/getMakerOnlyApiKeys
    assert!(matches!(
      GetMakerOnlyApiKeys::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let gmo = GetMakerOnlyApiKeys::new(acc, "mo-secret");
    assert_eq!(gmo.account_index(), acc);
    assert_eq!(gmo.auth_token().as_str(), "mo-secret");
    assert!(!std::format!("{gmo:?}").contains("mo-secret"));
    let gmo_req = gmo.encode_request().unwrap();
    assert_eq!(
      gmo_req.path_and_query(),
      "/api/v1/getMakerOnlyApiKeys?account_index=42"
    );
    assert_eq!(
      gmo_req.auth_token().map(AuthToken::as_str),
      Some("mo-secret")
    );
    let gmo_resp = gmo
      .decode_response(200, br#"{"code":200,"api_key_indexes":[4,5]}"#)
      .unwrap();
    assert_eq!(
      gmo_resp.api_key_indexes(),
      &[ApiKeyIndex::new(4), ApiKeyIndex::new(5)]
    );

    // 7. POST /api/v1/setMakerOnlyApiKeys
    assert!(matches!(
      SetMakerOnlyApiKeys::new(acc, "[4]", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      SetMakerOnlyApiKeys::new(acc, "", "tok")
        .encode_request()
        .is_err()
    );
    assert!(SetMakerOnlyApiKeys::from_indexes(acc, &[ApiKeyIndex::NIL], "tok").is_err());
    let smo = SetMakerOnlyApiKeys::from_indexes(
      acc,
      &[ApiKeyIndex::new(4), ApiKeyIndex::new(5)],
      "smo-secret",
    )
    .unwrap();
    assert_eq!(smo.account_index(), acc);
    assert_eq!(smo.api_key_indexes(), "[4,5]");
    assert_eq!(smo.auth_token().as_str(), "smo-secret");
    assert!(!std::format!("{smo:?}").contains("smo-secret"));
    let smo_req = smo.encode_request().unwrap();
    assert_eq!(smo_req.method(), HttpMethod::Post);
    assert_eq!(smo_req.path_and_query(), "/api/v1/setMakerOnlyApiKeys");
    assert_eq!(
      smo_req.auth_token().map(AuthToken::as_str),
      Some("smo-secret")
    );
    assert_eq!(
      core::str::from_utf8(smo_req.body_bytes()).unwrap(),
      "account_index=42&api_key_indexes=%5B4%2C5%5D"
    );
    assert!(
      smo
        .decode_response(200, br#"{"code":200}"#)
        .unwrap()
        .code()
        .is_ok()
    );

    // 8. POST /api/v1/setApiKeyRestrictions
    assert!(
      SetApiKeyRestrictions::new(acc, ApiKeyIndex::NIL, "0x02", "[]", 0, 1, "0x1")
        .encode_request()
        .is_err()
    );
    assert!(
      SetApiKeyRestrictions::new(acc, ApiKeyIndex::new(4), "", "[]", 0, 1, "0x1")
        .encode_request()
        .is_err()
    );
    assert!(
      SetApiKeyRestrictions::new(acc, ApiKeyIndex::new(4), "0x02", "", 0, 1, "0x1")
        .encode_request()
        .is_err()
    );
    assert!(
      SetApiKeyRestrictions::new(acc, ApiKeyIndex::new(4), "0x02", "[]", 0, 1, "")
        .encode_request()
        .is_err()
    );
    let restr = SetApiKeyRestrictions::new(
      acc,
      ApiKeyIndex::new(4),
      "020000000000000000000000000000000000000000000000000000000000000001",
      "[0,4096]",
      1_800_000_000,
      1_796_600_000,
      "0xl1sigsecret",
    )
    .with_series(r#"[{"creator_account_index":3,"tag":"btc-updown-5m"}]"#)
    .with_allowed_ips(r#"["203.0.113.7"]"#);
    assert_eq!(restr.account_index(), acc);
    assert_eq!(restr.api_key_index(), ApiKeyIndex::new(4));
    assert_eq!(restr.valid_until(), 1_800_000_000);
    assert_eq!(restr.timestamp(), 1_796_600_000);
    assert!(!std::format!("{restr:?}").contains("0xl1sigsecret"));
    let restr_req = restr.encode_request().unwrap();
    assert_eq!(restr_req.method(), HttpMethod::Post);
    assert_eq!(restr_req.path_and_query(), "/api/v1/setApiKeyRestrictions");
    assert_eq!(restr_req.auth_token(), None);
    let restr_body = core::str::from_utf8(restr_req.body_bytes()).unwrap();
    assert!(restr_body.starts_with("account_index=42&api_key_index=4&public_key=02"));
    assert!(restr_body.contains("&market_ids=%5B0%2C4096%5D&series="));
    assert!(restr_body.contains("&allowed_ips="));
    assert!(
      restr_body.ends_with("&valid_until=1800000000&timestamp=1796600000&signature=0xl1sigsecret")
    );
    assert!(
      restr
        .decode_response(200, br#"{"code":200,"message":"ok"}"#)
        .unwrap()
        .code()
        .is_ok()
    );

    // 9. POST /api/v1/createIntentAddress
    assert!(
      CreateIntentAddress::new("", addr, Decimal::TEN)
        .encode_request()
        .is_err()
    );
    assert!(
      CreateIntentAddress::new("42161", addr, Decimal::ZERO)
        .encode_request()
        .is_err()
    );
    let cia = CreateIntentAddress::new("42161", addr, Decimal::from_str("250.50").unwrap())
      .with_is_external_deposit(true);
    assert_eq!(cia.chain_id(), "42161");
    assert_eq!(cia.from_addr(), addr);
    assert_eq!(cia.amount(), Decimal::from_str("250.50").unwrap());
    assert_eq!(cia.is_external_deposit(), Some(true));
    let cia_req = cia.encode_request().unwrap();
    assert_eq!(cia_req.method(), HttpMethod::Post);
    assert_eq!(cia_req.path_and_query(), "/api/v1/createIntentAddress");
    assert_eq!(
      core::str::from_utf8(cia_req.body_bytes()).unwrap(),
      "chain_id=42161&from_addr=0x0000000000000000000000000000000000000001&amount=250.50&is_external_deposit=true"
    );
    let cia_resp = cia
      .decode_response(
        200,
        br#"{"code":200,"intent_address":"0x0000000000000000000000000000000000000002"}"#,
      )
      .unwrap();
    assert_eq!(
      cia_resp.intent_address(),
      Address::from_str("0x0000000000000000000000000000000000000002").unwrap()
    );

    // 10. GET /api/v1/deposit/latest
    let dep = GetLatestDeposit::new(addr);
    assert_eq!(dep.l1_address(), addr);
    let dep_req = dep.encode_request().unwrap();
    assert_eq!(dep_req.method(), HttpMethod::Get);
    assert_eq!(
      dep_req.path_and_query(),
      "/api/v1/deposit/latest?l1_address=0x0000000000000000000000000000000000000001"
    );
    assert_eq!(dep_req.weight(), 100);
    let dep_resp = dep
      .decode_response(
        200,
        br#"{"code":200,"source":"Arbitrum One","source_chain_id":"42161","fast_bridge_tx_hash":"","batch_claim_tx_hash":"","cctp_burn_tx_hash":"","amount":"250.50","intent_address":"0x0000000000000000000000000000000000000002","status":"pending","step":"1","description":"Deposited","created_at":1796600000,"updated_at":1796600010,"is_external_deposit":false,"is_next_bridge_fast":true}"#,
      )
      .unwrap();
    assert_eq!(dep_resp.status(), BridgeDepositStatus::Pending);
    assert_eq!(dep_resp.step(), BridgeDepositStep::Deposited);

    // 11. GET /api/v1/marketPriceCharts
    assert!(
      GetMarketPriceCharts::all()
        .with_market_ids(std::vec![])
        .encode_request()
        .is_err()
    );
    assert_eq!(
      GetMarketPriceCharts::all()
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/marketPriceCharts"
    );
    let mpc = GetMarketPriceCharts::all().with_market_ids(std::vec![MarketId::new(4095), m]);
    assert_eq!(mpc.market_ids(), Some(&[MarketId::new(4095), m][..]));
    assert_eq!(
      mpc.encode_request().unwrap().path_and_query(),
      "/api/v1/marketPriceCharts?market_ids=4095%2C4096"
    );
    let mpc_resp = mpc
      .decode_response(
        200,
        br#"{"code":200,"resolution":"1h","price_charts":[{"market_id":4095,"prices":["1560.33","1563.91"]}]}"#,
      )
      .unwrap();
    assert_eq!(mpc_resp.resolution(), CandleResolution::OneHour);
    assert_eq!(mpc_resp.price_charts()[0].prices().len(), 2);

    // 12. GET /api/v1/accountOrderFills
    assert!(matches!(
      GetAccountOrderFills::new(acc, m, 100, 200, 10, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetAccountOrderFills::new(acc, m, 100, 200, 0, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      GetAccountOrderFills::new(acc, m, 200, 200, 10, "tok")
        .encode_request()
        .is_err()
    );
    let aof = GetAccountOrderFills::new(acc, m, 1_792_627_200, 1_792_713_600, 50, "fills-secret")
      .with_cursor("fc1");
    assert_eq!(aof.account_index(), acc);
    assert_eq!(aof.market_id(), m);
    assert_eq!(aof.limit(), 50);
    assert_eq!(aof.cursor(), Some("fc1"));
    assert!(!std::format!("{aof:?}").contains("fills-secret"));
    let aof_req = aof.encode_request().unwrap();
    assert_eq!(
      aof_req.path_and_query(),
      "/api/v1/accountOrderFills?account_index=42&market_id=4096&between_timestamps=1792627200-1792713600&cursor=fc1&limit=50"
    );
    assert_eq!(
      aof_req.auth_token().map(AuthToken::as_str),
      Some("fills-secret")
    );
    let aof_resp = aof
      .decode_response(
        200,
        br#"{"code":200,"market_id":4096,"fills":[{"market_id":4096,"timestamp":1798173967675,"is_ask":true,"base_amount":"0.00023","quote_amount":"11.336148","type":"order","order_id":"1","trade_id":"0"}]}"#,
      )
      .unwrap();
    assert_eq!(aof_resp.fills()[0].fill_type(), OrderFillType::Order);

    // 13. GET /api/v1/aggregatedTrades
    assert!(
      GetAggregatedTrades::new(acc)
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetAggregatedTrades::new(acc)
        .with_ask_filter(2)
        .encode_request()
        .is_err()
    );
    assert!(
      GetAggregatedTrades::new(acc)
        .with_start_timestamp_ms(200)
        .with_end_timestamp_ms(200)
        .encode_request()
        .is_err()
    );
    assert!(
      GetAggregatedTrades::new(acc)
        .with_market_types(std::vec![])
        .encode_request()
        .is_err()
    );
    assert!(
      GetAggregatedTrades::new(acc)
        .with_order_index_str("")
        .encode_request()
        .is_err()
    );

    let agg_basic = GetAggregatedTrades::new(acc);
    assert_eq!(
      agg_basic.encode_request().unwrap().path_and_query(),
      "/api/v1/aggregatedTrades?account_index=42"
    );
    let agg_full = GetAggregatedTrades::new(acc)
      .with_market_id(m)
      .with_market_types(std::vec![MarketFilterKind::Perp, MarketFilterKind::Spot])
      .with_order_index_str("562949953722059")
      .with_cursor("c-agg")
      .with_ask_filter(1)
      .with_role(TradeRole::Maker)
      .with_trade_type(TradeType::MarketSettlement)
      .with_start_timestamp_ms(1_793_805_000_000)
      .with_end_timestamp_ms(1_793_808_600_000)
      .with_limit(100);
    assert_eq!(
      agg_full.encode_request().unwrap().path_and_query(),
      "/api/v1/aggregatedTrades?account_index=42&market_id=4096&market_type=perp%2Cspot&order_index_str=562949953722059&cursor=c-agg&ask_filter=1&role=maker&type=market-settlement&start_timestamp=1793805000000&end_timestamp=1793808600000&limit=100"
    );
    let agg_resp = agg_full
      .decode_response(200, br#"{"code":200,"trades":[]}"#)
      .unwrap();
    assert!(agg_resp.trades().is_empty());

    // 14. GET /api/v1/export
    assert!(matches!(
      GetExport::new(ExportRecordType::Trade, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetExport::new(ExportRecordType::Trade, "tok")
        .with_start_timestamp_ms(100)
        .encode_request()
        .is_err()
    );
    assert!(
      GetExport::new(ExportRecordType::Trade, "tok")
        .with_start_timestamp_ms(200)
        .with_end_timestamp_ms(100)
        .encode_request()
        .is_err()
    );
    let exp = GetExport::new(ExportRecordType::Trade, "exp-secret")
      .with_account_index(acc)
      .with_market_id(m)
      .with_start_timestamp_ms(1_793_805_000_000)
      .with_end_timestamp_ms(1_793_808_600_000)
      .with_side(ExportSideFilter::Long)
      .with_role(TradeRoleFilter::Taker)
      .with_trade_type(ExportTradeTypeFilter::MarketSettlement)
      .with_aggregate(true);
    assert!(!std::format!("{exp:?}").contains("exp-secret"));
    let exp_req = exp.encode_request().unwrap();
    assert_eq!(
      exp_req.auth_token().map(AuthToken::as_str),
      Some("exp-secret")
    );
    assert_eq!(
      exp_req.path_and_query(),
      "/api/v1/export?account_index=42&market_id=4096&type=trade&start_timestamp=1793805000000&end_timestamp=1793808600000&side=long&role=taker&trade_type=market-settlement&aggregate=true"
    );
    let exp_resp = exp
      .decode_response(
        200,
        br#"{"code":200,"data_url":"https://exports.lighter.example/data.csv"}"#,
      )
      .unwrap();
    assert_eq!(
      exp_resp.data_url(),
      "https://exports.lighter.example/data.csv"
    );

    // 15. GET /api/v1/export/historicalTrades
    assert!(matches!(
      GetHistoricalTradesExport::new(addr, "2026-01-15", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetHistoricalTradesExport::new(addr, "", "tok")
        .encode_request()
        .is_err()
    );
    let hexp = GetHistoricalTradesExport::new(addr, "2026-01-15", "hexp-secret");
    assert_eq!(hexp.l1_address(), addr);
    assert_eq!(hexp.date(), "2026-01-15");
    assert!(!std::format!("{hexp:?}").contains("hexp-secret"));
    let hexp_req = hexp.encode_request().unwrap();
    assert_eq!(
      hexp_req.auth_token().map(AuthToken::as_str),
      Some("hexp-secret")
    );
    assert_eq!(
      hexp_req.path_and_query(),
      "/api/v1/export/historicalTrades?l1_address=0x0000000000000000000000000000000000000001&date=2026-01-15"
    );
    let hexp_resp = hexp
      .decode_response(
        200,
        br#"{"code":200,"data_url":"https://exports.lighter.example/2026-01-15.parquet","expires_at":"2026-12-25T06:00:00Z"}"#,
      )
      .unwrap();
    assert!(hexp_resp.data_url().ends_with(".parquet"));

    // 16. POST /api/v1/setAccountMetadata
    assert!(matches!(
      SetAccountMetadata::new(acc, sub_acc, ApiKeyIndex::new(4), "{}", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      SetAccountMetadata::new(acc, sub_acc, ApiKeyIndex::NIL, "{}", "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      SetAccountMetadata::new(acc, sub_acc, ApiKeyIndex::new(4), "", "tok")
        .encode_request()
        .is_err()
    );
    let sam = SetAccountMetadata::new(
      acc,
      sub_acc,
      ApiKeyIndex::new(4),
      r##"{"name":"Sub 1","metadata":{"color":"#112233"}}"##,
      "sam-secret",
    );
    assert_eq!(sam.master_account_index(), acc);
    assert_eq!(sam.target_account_index(), sub_acc);
    assert_eq!(sam.api_key_index(), ApiKeyIndex::new(4));
    assert!(!std::format!("{sam:?}").contains("sam-secret"));
    let sam_req = sam.encode_request().unwrap();
    assert_eq!(sam_req.method(), HttpMethod::Post);
    assert_eq!(sam_req.path_and_query(), "/api/v1/setAccountMetadata");
    assert_eq!(
      sam_req.auth_token().map(AuthToken::as_str),
      Some("sam-secret")
    );
    assert_eq!(
      core::str::from_utf8(sam_req.body_bytes()).unwrap(),
      "master_account_index=42&target_account_index=281474976710600&api_key_index=4&metadata=%7B%22name%22%3A%22Sub%201%22%2C%22metadata%22%3A%7B%22color%22%3A%22%23112233%22%7D%7D"
    );
    assert!(
      sam
        .decode_response(200, br#"{"code":200,"message":"updated"}"#)
        .unwrap()
        .code()
        .is_ok()
    );
  }

  #[test]
  fn info_fee_credits_notifications_points_and_referral_operations() {
    let acc = AccountIndex::new(42);
    let addr = Address::from_str("0x0000000000000000000000000000000000000001").unwrap();

    // 1. GET /api/v1/leaseOptions (public read + Authenticated<Op>)
    let lo_req = GetLeaseOptions.encode_request().unwrap();
    assert_eq!(lo_req.method(), HttpMethod::Get);
    assert_eq!(lo_req.endpoint(), EndpointKind::Rest);
    assert_eq!(lo_req.path_and_query(), "/api/v1/leaseOptions");
    assert_eq!(lo_req.auth_token(), None);
    assert_eq!(lo_req.weight(), 300);
    let lo_auth = GetLeaseOptions
      .authenticated("lo-tok")
      .encode_request()
      .unwrap();
    assert_eq!(lo_auth.auth_token().map(AuthToken::as_str), Some("lo-tok"));
    let lo_resp = GetLeaseOptions
      .decode_response(
        200,
        br#"{"code":200,"options":[{"duration_days":30,"annual_rate":18.0}],"lit_incentives_account_index":4}"#,
      )
      .unwrap();
    assert_eq!(lo_resp.options().len(), 1);
    assert_eq!(lo_resp.lit_incentives_account_index(), AccountIndex::new(4));

    // 2. GET /api/v1/leases (required auth)
    assert!(matches!(
      GetLeases::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetLeases::new(acc, "tok")
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    let leases = GetLeases::new(acc, "leases-secret")
      .with_cursor("lc1")
      .with_limit(25);
    assert_eq!(leases.account_index(), acc);
    assert_eq!(leases.cursor(), Some("lc1"));
    assert_eq!(leases.limit(), Some(25));
    assert!(!std::format!("{leases:?}").contains("leases-secret"));
    let leases_req = leases.encode_request().unwrap();
    assert_eq!(
      leases_req.path_and_query(),
      "/api/v1/leases?account_index=42&cursor=lc1&limit=25"
    );
    assert_eq!(
      leases_req.auth_token().map(AuthToken::as_str),
      Some("leases-secret")
    );
    let leases_resp = leases
      .decode_response(
        200,
        br#"{"code":200,"leases":[{"id":1,"master_account_index":42,"lease_amount":100000000,"fee_amount":1000,"start":10,"end":20,"status":"leased"}]}"#,
      )
      .unwrap();
    assert_eq!(leases_resp.leases()[0].status(), LeaseStatus::Leased);

    // 3. POST /api/v1/litLease (required auth)
    assert!(matches!(
      LitLease::new("{}", 100_000_000, 30, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      LitLease::new("", 100_000_000, 30, "tok")
        .encode_request()
        .is_err()
    );
    assert!(LitLease::new("{}", 0, 30, "tok").encode_request().is_err());
    assert!(
      LitLease::new("{}", 100_000_000, 0, "tok")
        .encode_request()
        .is_err()
    );
    let lit_lease = LitLease::new("{\"Nonce\":1}", 100_000_000, 30, "lease-secret");
    assert_eq!(lit_lease.lease_amount(), 100_000_000);
    assert_eq!(lit_lease.duration_days(), 30);
    assert!(!std::format!("{lit_lease:?}").contains("lease-secret"));
    let lit_lease_req = lit_lease.encode_request().unwrap();
    assert_eq!(lit_lease_req.method(), HttpMethod::Post);
    assert_eq!(lit_lease_req.path_and_query(), "/api/v1/litLease");
    assert_eq!(
      lit_lease_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(
      lit_lease_req.auth_token().map(AuthToken::as_str),
      Some("lease-secret")
    );
    assert_eq!(
      core::str::from_utf8(lit_lease_req.body_bytes()).unwrap(),
      "tx_info=%7B%22Nonce%22%3A1%7D&lease_amount=100000000&duration_days=30"
    );
    let lit_lease_resp = lit_lease
      .decode_response(200, br#"{"code":200,"tx_hash":"0xaa"}"#)
      .unwrap();
    assert_eq!(lit_lease_resp.tx_hash(), "0xaa");

    // 4. GET /api/v1/exchangeMetrics (weight 120)
    assert!(
      GetExchangeMetrics::new(ExchangeMetricPeriod::Week, ExchangeMetricKind::Volume)
        .with_filter(ExchangeMetricFilter::ByMarket)
        .encode_request()
        .is_err()
    );
    assert!(
      GetExchangeMetrics::new(ExchangeMetricPeriod::Week, ExchangeMetricKind::Volume)
        .with_value("ETH")
        .encode_request()
        .is_err()
    );
    assert!(
      GetExchangeMetrics::by_market(ExchangeMetricPeriod::Week, ExchangeMetricKind::Volume, "")
        .encode_request()
        .is_err()
    );
    let em = GetExchangeMetrics::by_market(
      ExchangeMetricPeriod::Week,
      ExchangeMetricKind::Volume,
      "ETH",
    );
    assert_eq!(em.period(), ExchangeMetricPeriod::Week);
    assert_eq!(em.kind(), ExchangeMetricKind::Volume);
    assert_eq!(em.filter(), Some(ExchangeMetricFilter::ByMarket));
    assert_eq!(em.value(), Some("ETH"));
    let em_req = em.encode_request().unwrap();
    assert_eq!(
      em_req.path_and_query(),
      "/api/v1/exchangeMetrics?period=w&kind=volume&filter=byMarket&value=ETH"
    );
    assert_eq!(em_req.weight(), 120);
    let em_resp = em
      .decode_response(
        200,
        br#"{"code":200,"metrics":[{"timestamp":1798070400,"data":135633.25}]}"#,
      )
      .unwrap();
    assert_eq!(em_resp.metrics().len(), 1);

    // 5. GET /api/v1/executeStats (weight 120, bare response)
    let es = GetExecuteStats::new(ExecuteStatsPeriod::Day);
    let es_req = es.encode_request().unwrap();
    assert_eq!(es_req.path_and_query(), "/api/v1/executeStats?period=d");
    assert_eq!(es_req.weight(), 120);
    let es_resp = es
      .decode_response(
        200,
        br#"{"period":"d","result":[{"timestamp":1798156800,"slippage":[{"exchange":"lighter","market":"BTC","size_usd":10000,"avg_slippage":0.1,"data_count":60}]}]}"#,
      )
      .unwrap();
    assert_eq!(es_resp.period(), ExecuteStatsPeriod::Day);
    assert_eq!(es_resp.result()[0].slippage()[0].exchange(), "lighter");
    assert!(
      es.decode_response(400, br#"{"code":20001,"message":"bad period"}"#)
        .unwrap_err()
        .is_api()
    );

    // 6. GET /api/v1/partnerStats
    assert!(
      GetPartnerStats::new(acc)
        .with_start_timestamp_ms(200)
        .with_end_timestamp_ms(200)
        .encode_request()
        .is_err()
    );
    assert!(
      GetPartnerStats::new(acc)
        .with_period("")
        .encode_request()
        .is_err()
    );
    let ps = GetPartnerStats::new(acc)
      .with_start_timestamp_ms(1_797_552_000_000)
      .with_end_timestamp_ms(1_798_156_800_000)
      .with_period("7d");
    assert_eq!(
      ps.encode_request().unwrap().path_and_query(),
      "/api/v1/partnerStats?account_index=42&start_timestamp=1797552000000&end_timestamp=1798156800000&period=7d"
    );
    let ps_resp = ps
      .decode_response(
        200,
        br#"{"code":200,"total_fees_earned":"0","total_taker_fees_earned":"0","total_maker_fees_earned":"0","total_volume":"100.5","total_taker_volume":"50.5","total_maker_volume":"50.0","total_trades":2,"total_taker_trades":1,"total_maker_trades":1,"unique_clients":1}"#,
      )
      .unwrap();
    assert_eq!(ps_resp.total_trades(), 2);
    assert_eq!(ps_resp.daily_stats(), None);

    // 7. GET /api/v2/partnerStats (note `/api/v2`!)
    assert!(
      GetPartnerStatsV2::new(std::vec![])
        .encode_request()
        .is_err()
    );
    assert!(
      GetPartnerStatsV2::new((0..101).map(AccountIndex::new).collect())
        .encode_request()
        .is_err()
    );
    assert!(
      GetPartnerStatsV2::new(std::vec![acc])
        .with_period(PartnerStatsPeriod::SevenDays)
        .with_start_timestamp_ms(100)
        .encode_request()
        .is_err()
    );
    assert!(
      GetPartnerStatsV2::new(std::vec![acc])
        .with_start_timestamp_ms(200)
        .with_end_timestamp_ms(100)
        .encode_request()
        .is_err()
    );
    let ps2 = GetPartnerStatsV2::new(std::vec![AccountIndex::new(0), acc])
      .with_period(PartnerStatsPeriod::ThirtyDays);
    let ps2_req = ps2.encode_request().unwrap();
    assert_eq!(
      ps2_req.path_and_query(),
      "/api/v2/partnerStats?account_indexes=0%2C42&period=30d"
    );
    let ps2_resp = ps2
      .decode_response(
        200,
        br#"{"code":200,"total_fees_earned":"0","total_taker_fees_earned":"0","total_maker_fees_earned":"0","total_volume":"0","total_taker_volume":"0","total_maker_volume":"0","total_trades":0,"total_taker_trades":0,"total_maker_trades":0,"unique_clients":0,"accounts":[{"account_index":0,"total_fees_earned":"0","total_taker_fees_earned":"0","total_maker_fees_earned":"0","total_volume":"0","total_taker_volume":"0","total_maker_volume":"0","total_trades":0,"total_taker_trades":0,"total_maker_trades":0,"unique_clients":0,"daily_stats":[]}]}"#,
      )
      .unwrap();
    assert_eq!(ps2_resp.accounts().len(), 1);

    // 8. GET /api/v1/priceOracleInfo
    assert!(GetPriceOracleInfo::for_symbol("").encode_request().is_err());
    assert_eq!(
      GetPriceOracleInfo::all()
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/priceOracleInfo"
    );
    let poi = GetPriceOracleInfo::for_symbol("ETH");
    assert_eq!(
      poi.encode_request().unwrap().path_and_query(),
      "/api/v1/priceOracleInfo?symbol=ETH"
    );
    let poi_resp = poi
      .decode_response(
        200,
        br#"{"code":200,"computed_at_ms":1798176230773,"markets":[]}"#,
      )
      .unwrap();
    assert_eq!(poi_resp.computed_at_ms(), 1_798_176_230_773);

    // 9. GET /api/v1/syntheticSpotInfo
    assert!(GetSyntheticSpotInfo::new("").encode_request().is_err());
    let ssi = GetSyntheticSpotInfo::new("US500");
    assert_eq!(
      ssi.encode_request().unwrap().path_and_query(),
      "/api/v1/syntheticSpotInfo?symbol=US500"
    );
    let ssi_resp = ssi
      .decode_response(
        200,
        br#"{"code":200,"bps_per_day":1.5,"expiry_time_ms":100,"spot_close_ms":90,"source":"pythlazer","symbol":"EMU6"}"#,
      )
      .unwrap();
    assert_eq!(ssi_resp.symbol(), "EMU6");

    // 10. GET /api/v1/tokenlist
    assert_eq!(
      GetTokenList.encode_request().unwrap().path_and_query(),
      "/api/v1/tokenlist"
    );
    let tl_resp = GetTokenList
      .decode_response(
        200,
        br#"{"code":200,"tokens":[{"symbol":"ETH","name":"Ethereum","logo":"eth","logo_extension":"svg","description_key":"d","gecko_id":"ethereum","paprika_id":"eth","market":"PERPS","asset_type":"CRYPTO","categories":["MAJOR"],"is_allowed_mainnet":true,"is_asset_allowed_mainnet":true,"default_order_book_group_by":10}]}"#,
      )
      .unwrap();
    assert_eq!(
      tl_resp.tokens()[0].logo_extension(),
      Some(TokenLogoExtension::Svg)
    );
    assert_eq!(tl_resp.tokens()[0].market(), TokenMarketKind::Perps);
    assert_eq!(tl_resp.tokens()[0].asset_type(), TokenAssetType::Crypto);

    // 11. POST /api/v1/notification/ack (required auth, weight 3000)
    assert!(matches!(
      AckNotification::all(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      AckNotification::notification(acc, "", "tok")
        .encode_request()
        .is_err()
    );
    let ack_one = AckNotification::notification(acc, "n-1", "ack-secret");
    assert!(!std::format!("{ack_one:?}").contains("ack-secret"));
    let ack_one_req = ack_one.encode_request().unwrap();
    assert_eq!(ack_one_req.method(), HttpMethod::Post);
    assert_eq!(ack_one_req.path_and_query(), "/api/v1/notification/ack");
    assert_eq!(
      ack_one_req.auth_token().map(AuthToken::as_str),
      Some("ack-secret")
    );
    assert_eq!(
      core::str::from_utf8(ack_one_req.body_bytes()).unwrap(),
      "notif_id=n-1&account_index=42"
    );
    let ack_all_req = AckNotification::all(acc, "ack-secret")
      .encode_request()
      .unwrap();
    assert_eq!(
      core::str::from_utf8(ack_all_req.body_bytes()).unwrap(),
      "account_index=42&ack_all=true"
    );
    assert!(
      ack_one
        .decode_response(200, br#"{"code":200}"#)
        .unwrap()
        .code()
        .is_ok()
    );

    // 12. GET /api/v1/notification/history (required auth)
    assert!(matches!(
      GetNotificationHistory::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetNotificationHistory::new(acc, "tok")
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetNotificationHistory::new(acc, "tok")
        .with_kinds(std::vec![])
        .encode_request()
        .is_err()
    );
    let nh = GetNotificationHistory::new(acc, "nh-secret")
      .with_kinds(std::vec![
        NotificationKind::Liquidation,
        NotificationKind::PriceAlert,
      ])
      .with_cursor("nc1")
      .with_limit(50);
    assert!(!std::format!("{nh:?}").contains("nh-secret"));
    let nh_req = nh.encode_request().unwrap();
    assert_eq!(
      nh_req.path_and_query(),
      "/api/v1/notification/history?account_index=42&kind=liquidation%2Cprice_alert&cursor=nc1&limit=50"
    );
    assert_eq!(
      nh_req.auth_token().map(AuthToken::as_str),
      Some("nh-secret")
    );
    let nh_resp = nh
      .decode_response(
        200,
        br#"{"code":200,"notifications":[{"id":"n-1","created_at":1,"updated_at":2,"kind":"price_alert","account_index":42,"content":{"symbol":"ETH"},"ack":false}],"next_cursor":"nc2"}"#,
      )
      .unwrap();
    assert_eq!(nh_resp.next_cursor(), Some("nc2"));
    assert_eq!(
      nh_resp.notifications()[0].kind(),
      NotificationKind::PriceAlert
    );
    assert_eq!(nh_resp.notifications()[0].content()["symbol"], "ETH");

    // 13. GET /api/v1/leaderboard (public read + Authenticated<Op>, bare response)
    assert!(
      GetLeaderboard::new(PointsLeaderboardType::Competition)
        .with_competition_id("")
        .encode_request()
        .is_err()
    );
    let lb = GetLeaderboard::new(PointsLeaderboardType::Competition)
      .with_l1_address(addr)
      .with_competition_id("comp-1");
    let lb_req = lb.encode_request().unwrap();
    assert_eq!(
      lb_req.path_and_query(),
      "/api/v1/leaderboard?type=competition&l1_address=0x0000000000000000000000000000000000000001&competition_id=comp-1"
    );
    assert_eq!(lb_req.auth_token(), None);
    let lb_auth_req = lb.authenticated("lb-tok").encode_request().unwrap();
    assert_eq!(
      lb_auth_req.auth_token().map(AuthToken::as_str),
      Some("lb-tok")
    );
    let lb_resp = GetLeaderboard::new(PointsLeaderboardType::All)
      .decode_response(
        200,
        br#"{"entries":[{"l1_address":"0xa4**************************************","points":100.5,"entry":1,"entryId":1}]}"#,
      )
      .unwrap();
    assert_eq!(lb_resp.entries().len(), 1);
    assert_eq!(lb_resp.entries()[0].entry_id(), 1);

    // 14. GET /api/v1/livePoints/total (required auth)
    assert!(matches!(
      GetLivePointsTotal::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let lpt = GetLivePointsTotal::new(acc, "lpt-secret");
    assert!(!std::format!("{lpt:?}").contains("lpt-secret"));
    let lpt_req = lpt.encode_request().unwrap();
    assert_eq!(
      lpt_req.path_and_query(),
      "/api/v1/livePoints/total?account_index=42"
    );
    assert_eq!(
      lpt_req.auth_token().map(AuthToken::as_str),
      Some("lpt-secret")
    );
    let lpt_resp = lpt
      .decode_response(200, br#"{"code":200,"total_live_points":42.5}"#)
      .unwrap();
    assert!((lpt_resp.total_live_points() - 42.5).abs() < 1e-9);

    // 15. POST /api/v1/referral/create (required auth, weight 3000)
    assert!(matches!(
      CreateReferralCode::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let crc = CreateReferralCode::new(acc, "crc-secret");
    assert!(!std::format!("{crc:?}").contains("crc-secret"));
    let crc_req = crc.encode_request().unwrap();
    assert_eq!(crc_req.method(), HttpMethod::Post);
    assert_eq!(crc_req.path_and_query(), "/api/v1/referral/create");
    assert_eq!(
      crc_req.auth_token().map(AuthToken::as_str),
      Some("crc-secret")
    );
    assert_eq!(
      core::str::from_utf8(crc_req.body_bytes()).unwrap(),
      "account_index=42"
    );
    assert_eq!(
      crc
        .decode_response(200, br#"{"code":200,"referral_code":"LIGHTER42"}"#)
        .unwrap()
        .referral_code(),
      "LIGHTER42"
    );

    // 16. GET /api/v1/referral/get (required auth)
    assert!(matches!(
      GetReferralCode::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let grc = GetReferralCode::new(acc, "grc-secret");
    assert!(!std::format!("{grc:?}").contains("grc-secret"));
    let grc_req = grc.encode_request().unwrap();
    assert_eq!(
      grc_req.path_and_query(),
      "/api/v1/referral/get?account_index=42"
    );
    assert_eq!(
      grc_req.auth_token().map(AuthToken::as_str),
      Some("grc-secret")
    );
    assert_eq!(
      grc
        .decode_response(200, br#"{"code":200,"referral_code":"LIGHTER42"}"#)
        .unwrap()
        .referral_code(),
      "LIGHTER42"
    );

    // 17. POST /api/v1/referral/kickback/update (required auth, weight 3000)
    assert!(matches!(
      UpdateReferralKickback::new(acc, Decimal::from(10u8), "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      UpdateReferralKickback::new(acc, -Decimal::ONE, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      UpdateReferralKickback::new(acc, Decimal::from(101u8), "tok")
        .encode_request()
        .is_err()
    );
    let urk = UpdateReferralKickback::new(acc, Decimal::from_str("12.5").unwrap(), "urk-secret");
    assert!(!std::format!("{urk:?}").contains("urk-secret"));
    let urk_req = urk.encode_request().unwrap();
    assert_eq!(urk_req.method(), HttpMethod::Post);
    assert_eq!(urk_req.path_and_query(), "/api/v1/referral/kickback/update");
    assert_eq!(
      urk_req.auth_token().map(AuthToken::as_str),
      Some("urk-secret")
    );
    assert_eq!(
      core::str::from_utf8(urk_req.body_bytes()).unwrap(),
      "account_index=42&kickback_percentage=12.5"
    );
    assert!(
      urk
        .decode_response(200, br#"{"code":200,"success":true}"#)
        .unwrap()
        .success()
    );

    // 18. GET /api/v1/referral/points (required auth, bare response)
    assert!(matches!(
      GetReferralPoints::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let grp = GetReferralPoints::new(acc, "grp-secret");
    assert!(!std::format!("{grp:?}").contains("grp-secret"));
    let grp_req = grp.encode_request().unwrap();
    assert_eq!(
      grp_req.path_and_query(),
      "/api/v1/referral/points?account_index=42"
    );
    assert_eq!(
      grp_req.auth_token().map(AuthToken::as_str),
      Some("grp-secret")
    );
    let grp_resp = grp
      .decode_response(
        200,
        br#"{"referrals":[],"user_total_points":10.0,"user_last_week_points":2.0,"user_total_referral_reward_points":1.0,"user_last_week_referral_reward_points":0.2,"reward_point_multiplier":"0.10"}"#,
      )
      .unwrap();
    assert_eq!(
      grp_resp.reward_point_multiplier(),
      Some(Decimal::from_str("0.10").unwrap())
    );
    assert!(
      grp
        .decode_response(400, br#"{"code":20001,"message":"unauthorized"}"#)
        .unwrap_err()
        .is_api()
    );

    // 19. GET /api/v1/referral/stats (required auth)
    assert!(matches!(
      GetReferralStats::new(addr, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let grs = GetReferralStats::new(addr, "grs-secret").with_is_eligible(true);
    assert!(!std::format!("{grs:?}").contains("grs-secret"));
    let grs_req = grs.encode_request().unwrap();
    assert_eq!(
      grs_req.path_and_query(),
      "/api/v1/referral/stats?l1_address=0x0000000000000000000000000000000000000001&is_eligible=true"
    );
    assert_eq!(
      grs_req.auth_token().map(AuthToken::as_str),
      Some("grs-secret")
    );
    assert!(
      grs
        .decode_response(200, br#"{"code":200,"stats":[]}"#)
        .unwrap()
        .stats()
        .is_empty()
    );

    // 20. POST /api/v1/referral/update (required auth, weight 3000)
    assert!(matches!(
      UpdateReferralCode::new(acc, "NEWCODE", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      UpdateReferralCode::new(acc, "", "tok")
        .encode_request()
        .is_err()
    );
    let urc = UpdateReferralCode::new(acc, "NEWCODE", "urc-secret");
    assert!(!std::format!("{urc:?}").contains("urc-secret"));
    let urc_req = urc.encode_request().unwrap();
    assert_eq!(urc_req.method(), HttpMethod::Post);
    assert_eq!(urc_req.path_and_query(), "/api/v1/referral/update");
    assert_eq!(
      urc_req.auth_token().map(AuthToken::as_str),
      Some("urc-secret")
    );
    assert_eq!(
      core::str::from_utf8(urc_req.body_bytes()).unwrap(),
      "account_index=42&new_referral_code=NEWCODE"
    );
    assert!(
      urc
        .decode_response(200, br#"{"code":200,"success":true}"#)
        .unwrap()
        .success()
    );

    // 21. POST /api/v1/referral/use (required auth, redacts auth_token and signature, weight 3000)
    assert!(matches!(
      UseReferralCode::new(addr, "CODE", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      UseReferralCode::new(addr, "", "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      UseReferralCode::new(addr, "CODE", "tok")
        .with_signature("")
        .encode_request()
        .is_err()
    );
    let use_rc = UseReferralCode::new(addr, "LIGHTER42", "use-secret")
      .with_discord("alice#0001")
      .with_telegram("@alice")
      .with_x("alice_x")
      .with_signature("0xsigsecret")
      .with_source("web");
    let use_dbg = std::format!("{use_rc:?}");
    assert!(!use_dbg.contains("use-secret"));
    assert!(!use_dbg.contains("0xsigsecret"));
    let use_req = use_rc.encode_request().unwrap();
    assert_eq!(use_req.method(), HttpMethod::Post);
    assert_eq!(use_req.path_and_query(), "/api/v1/referral/use");
    assert_eq!(
      use_req.auth_token().map(AuthToken::as_str),
      Some("use-secret")
    );
    assert_eq!(
      core::str::from_utf8(use_req.body_bytes()).unwrap(),
      "l1_address=0x0000000000000000000000000000000000000001&referral_code=LIGHTER42&discord=alice%230001&telegram=%40alice&x=alice_x&signature=0xsigsecret&source=web"
    );
    assert!(
      use_rc
        .decode_response(200, br#"{"code":200,"message":"ok"}"#)
        .unwrap()
        .code()
        .is_ok()
    );

    // 22. GET /api/v1/referral/userReferrals (required auth)
    assert!(matches!(
      GetUserReferrals::new(addr, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetUserReferrals::new(addr, "tok")
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetUserReferrals::new(addr, "tok")
        .with_stats_start_timestamp_ms(200)
        .with_stats_end_timestamp_ms(200)
        .encode_request()
        .is_err()
    );
    let gur = GetUserReferrals::new(addr, "gur-secret")
      .with_cursor("rc1")
      .with_stats_start_timestamp_ms(1_797_552_000_000)
      .with_stats_end_timestamp_ms(1_798_156_800_000)
      .with_limit(50)
      .with_is_eligible(false);
    assert!(!std::format!("{gur:?}").contains("gur-secret"));
    let gur_req = gur.encode_request().unwrap();
    assert_eq!(
      gur_req.path_and_query(),
      "/api/v1/referral/userReferrals?l1_address=0x0000000000000000000000000000000000000001&cursor=rc1&stats_start_timestamp=1797552000000&stats_end_timestamp=1798156800000&limit=50&is_eligible=false"
    );
    assert_eq!(
      gur_req.auth_token().map(AuthToken::as_str),
      Some("gur-secret")
    );
    let gur_resp = gur
      .decode_response(
        200,
        br#"{"code":200,"cursor":"","referrals":[],"used_code":"","totals":{"count":0,"volume":"0","free_maker_volume":"0","free_taker_volume":"0","non_free_maker_volume":"0","non_free_taker_volume":"0","maker_fees_paid":"0","taker_fees_paid":"0","total_referrals":0,"total_premium_referrals":0},"used_code_eligible":false,"l1_eligible":true}"#,
      )
      .unwrap();
    assert!(gur_resp.l1_eligible());
  }

  #[test]
  fn binary_options_and_rfq_operations() {
    let acc = AccountIndex::new(13);
    let m = MarketId::new(4116);

    // 1. POST /api/v1/event/create (optional auth via header or form)
    assert!(matches!(
      CreateEvent::new(acc, "Title", 1_000, 2_000)
        .with_auth("")
        .encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      CreateEvent::new(acc, "", 1_000, 2_000)
        .encode_request()
        .is_err()
    );
    assert!(
      CreateEvent::new(acc, "Title", 2_000, 2_000)
        .encode_request()
        .is_err()
    );
    assert!(
      CreateEvent::new(acc, "Title", 1_000, 2_000)
        .with_recurrence_period_seconds(-1)
        .encode_request()
        .is_err()
    );
    assert!(
      CreateEvent::new(acc, "Title", 1_000, 2_000)
        .with_event_kind(EventKind::Recurrent)
        .with_recurrence_period_seconds(0)
        .encode_request()
        .is_err()
    );
    let ce = CreateEvent::new(acc, "T1 vs Gen.G", 1_798_170_626_053, 1_799_380_226_053)
      .with_auth("ev-body-secret")
      .with_description("Test match")
      .with_tag("esports-lol")
      .with_event_kind(EventKind::OneOff)
      .with_recurrence_period_seconds(0)
      .with_metadata(r#"{"type":"multi"}"#);
    assert_eq!(ce.account_index(), acc);
    assert_eq!(ce.title(), "T1 vs Gen.G");
    assert_eq!(ce.event_kind(), Some(EventKind::OneOff));
    assert!(!std::format!("{ce:?}").contains("ev-body-secret"));
    let ce_req = ce.encode_request().unwrap();
    assert_eq!(ce_req.method(), HttpMethod::Post);
    assert_eq!(ce_req.path_and_query(), "/api/v1/event/create");
    assert_eq!(
      ce_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(ce_req.auth_token(), None);
    assert_eq!(
      core::str::from_utf8(ce_req.body_bytes()).unwrap(),
      "auth=ev-body-secret&account_index=13&title=T1%20vs%20Gen.G&description=Test%20match&tag=esports-lol&event_kind=one_off&recurrence_period_seconds=0&start_at=1798170626053&end_at=1799380226053&metadata=%7B%22type%22%3A%22multi%22%7D"
    );
    let ce_hdr = CreateEvent::new(acc, "BTC Up", 100, 200)
      .authenticated("ev-hdr-secret")
      .encode_request()
      .unwrap();
    assert_eq!(
      ce_hdr.auth_token().map(AuthToken::as_str),
      Some("ev-hdr-secret")
    );
    assert_eq!(
      core::str::from_utf8(ce_hdr.body_bytes()).unwrap(),
      "account_index=13&title=BTC%20Up&start_at=100&end_at=200"
    );
    let ce_resp = ce
      .decode_response(200, br#"{"code":200,"event_id":1001}"#)
      .unwrap();
    assert_eq!(ce_resp.event_id(), 1001);

    // 2. POST /api/v1/event/registerOrderBook
    assert!(matches!(
      RegisterEventOrderBook::new(acc, 7, m)
        .with_auth("")
        .encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      RegisterEventOrderBook::new(acc, 0, m)
        .encode_request()
        .is_err()
    );
    assert!(
      RegisterEventOrderBook::new(acc, 7, MarketId::NIL)
        .encode_request()
        .is_err()
    );
    let reg = RegisterEventOrderBook::new(acc, 7, m).with_auth("reg-secret");
    assert_eq!(reg.account_index(), acc);
    assert_eq!(reg.event_id(), 7);
    assert_eq!(reg.market_index(), m);
    assert!(!std::format!("{reg:?}").contains("reg-secret"));
    let reg_req = reg.encode_request().unwrap();
    assert_eq!(reg_req.method(), HttpMethod::Post);
    assert_eq!(reg_req.path_and_query(), "/api/v1/event/registerOrderBook");
    assert_eq!(
      core::str::from_utf8(reg_req.body_bytes()).unwrap(),
      "auth=reg-secret&account_index=13&event_id=7&market_index=4116"
    );
    assert!(
      reg
        .decode_response(200, br#"{"code":200,"success":true}"#)
        .unwrap()
        .success()
    );

    // 3. POST /api/v1/event/update
    assert!(matches!(
      UpdateEvent::new(7, acc, "Title", 1_000, 2_000)
        .with_auth("")
        .encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      UpdateEvent::new(0, acc, "Title", 1_000, 2_000)
        .encode_request()
        .is_err()
    );
    assert!(
      UpdateEvent::new(7, acc, "", 1_000, 2_000)
        .encode_request()
        .is_err()
    );
    assert!(
      UpdateEvent::new(7, acc, "Title", 2_000, 1_000)
        .encode_request()
        .is_err()
    );
    let ue = UpdateEvent::new(7, acc, "Updated", 1_000, 2_000)
      .with_tag("esports-lol")
      .with_event_kind(EventKind::Recurrent)
      .with_recurrence_period_seconds(300)
      .with_metadata(r#"{"ActiveDelay":"live"}"#);
    let ue_auth = ue.clone().authenticated("ue-hdr-secret");
    assert!(!std::format!("{ue_auth:?}").contains("ue-hdr-secret"));
    let ue_req = ue_auth.encode_request().unwrap();
    assert_eq!(ue_req.method(), HttpMethod::Post);
    assert_eq!(ue_req.path_and_query(), "/api/v1/event/update");
    assert_eq!(
      ue_req.auth_token().map(AuthToken::as_str),
      Some("ue-hdr-secret")
    );
    assert_eq!(
      core::str::from_utf8(ue_req.body_bytes()).unwrap(),
      "event_id=7&account_index=13&title=Updated&tag=esports-lol&event_kind=recurrent&recurrence_period_seconds=300&start_at=1000&end_at=2000&metadata=%7B%22ActiveDelay%22%3A%22live%22%7D"
    );
    assert!(
      ue.decode_response(200, br#"{"code":200,"message":"ok"}"#)
        .unwrap()
        .code()
        .is_ok()
    );

    // 4. GET /api/v1/events (public read + Authenticated<Op>)
    assert!(
      GetEvents::new()
        .with_event_ids(std::vec![7])
        .with_market_ids(std::vec![m])
        .encode_request()
        .is_err()
    );
    assert!(
      GetEvents::new()
        .with_event_ids(std::vec![])
        .encode_request()
        .is_err()
    );
    assert!(
      GetEvents::new()
        .with_event_ids(std::vec![0])
        .encode_request()
        .is_err()
    );
    assert!(
      GetEvents::new()
        .with_event_ids((1..=51).collect())
        .encode_request()
        .is_err()
    );
    assert!(
      GetEvents::new()
        .with_market_ids(std::vec![])
        .encode_request()
        .is_err()
    );
    assert!(
      GetEvents::new()
        .with_market_ids(std::vec![MarketId::NIL])
        .encode_request()
        .is_err()
    );
    assert!(
      GetEvents::new()
        .with_market_ids((1..=51).map(MarketId::new).collect())
        .encode_request()
        .is_err()
    );
    assert!(GetEvents::new().with_limit(0).encode_request().is_err());
    assert!(GetEvents::new().with_tag("").encode_request().is_err());
    assert!(
      GetEvents::new()
        .with_start_from_ms(200)
        .with_start_before_ms(200)
        .encode_request()
        .is_err()
    );
    assert_eq!(
      GetEvents::new().encode_request().unwrap().path_and_query(),
      "/api/v1/events"
    );
    let ev_by_ids = GetEvents::new()
      .with_event_ids(std::vec![7, 8])
      .with_creator_account_index(acc)
      .with_cursor(6)
      .with_active(true)
      .with_limit(25)
      .with_tag("esports-lol")
      .with_event_kind(EventKind::OneOff)
      .with_start_from_ms(1_798_000_000_000)
      .with_start_before_ms(1_799_000_000_000)
      .with_sort(EventSortBy::StartAt)
      .with_order(SortDirection::Asc);
    assert_eq!(
      ev_by_ids.encode_request().unwrap().path_and_query(),
      "/api/v1/events?event_ids=7%2C8&creator_account_index=13&cursor=6&active=true&limit=25&tag=esports-lol&event_kind=one_off&start_from=1798000000000&start_before=1799000000000&sort=start_at&order=asc"
    );
    let ev_by_mkts = GetEvents::new()
      .with_market_ids(std::vec![m, MarketId::new(4117)])
      .authenticated("ev-read-tok");
    let ev_by_mkts_req = ev_by_mkts.encode_request().unwrap();
    assert_eq!(
      ev_by_mkts_req.auth_token().map(AuthToken::as_str),
      Some("ev-read-tok")
    );
    assert_eq!(
      ev_by_mkts_req.path_and_query(),
      "/api/v1/events?market_ids=4116%2C4117"
    );
    let ev_resp = ev_by_ids
      .decode_response(200, br#"{"code":200,"events":[]}"#)
      .unwrap();
    assert!(ev_resp.events().is_empty());

    // 5. GET /api/v1/operatorMarkets (public read)
    assert!(
      GetOperatorMarkets::new(acc)
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    let om = GetOperatorMarkets::new(acc).with_cursor(1413).with_limit(3);
    assert_eq!(om.operator_account_index(), acc);
    assert_eq!(om.cursor(), Some(1413));
    assert_eq!(om.limit(), Some(3));
    assert_eq!(
      om.encode_request().unwrap().path_and_query(),
      "/api/v1/operatorMarkets?operator_account_index=13&cursor=1413&limit=3"
    );
    let om_resp = om
      .decode_response(
        200,
        br#"{"code":200,"next_cursor":1416,"slots":[{"market_slot":1415,"market":null}]}"#,
      )
      .unwrap();
    assert_eq!(om_resp.slots().len(), 1);
    assert!(om_resp.slots()[0].market().is_none());

    // 6. GET /api/v1/portfolio/boPnl (required auth)
    assert!(matches!(
      GetBoPnL::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetBoPnL::new(acc, "tok")
        .with_event_id(0)
        .encode_request()
        .is_err()
    );
    assert!(
      GetBoPnL::new(acc, "tok")
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    let bo_pnl = GetBoPnL::new(acc, "bopnl-secret")
      .with_event_id(7)
      .with_cursor(6)
      .with_limit(20);
    assert!(!std::format!("{bo_pnl:?}").contains("bopnl-secret"));
    let bo_pnl_req = bo_pnl.encode_request().unwrap();
    assert_eq!(
      bo_pnl_req.auth_token().map(AuthToken::as_str),
      Some("bopnl-secret")
    );
    assert_eq!(
      bo_pnl_req.path_and_query(),
      "/api/v1/portfolio/boPnl?account_index=13&event_id=7&cursor=6&limit=20"
    );
    let bo_pnl_resp = bo_pnl
      .decode_response(200, br#"{"code":200,"events":[]}"#)
      .unwrap();
    assert!(bo_pnl_resp.events().is_empty());

    // 7. GET /api/v1/upDownCandles (public read, Unix seconds)
    assert!(
      GetUpDownCandles::new("", "5m", 100, 200)
        .encode_request()
        .is_err()
    );
    assert!(
      GetUpDownCandles::new("btc", "", 100, 200)
        .encode_request()
        .is_err()
    );
    assert!(
      GetUpDownCandles::new("btc", "5m", -1, 200)
        .encode_request()
        .is_err()
    );
    assert!(
      GetUpDownCandles::new("btc", "5m", 200, 100)
        .encode_request()
        .is_err()
    );
    assert!(
      GetUpDownCandles::new("btc", "5m", 100, 200)
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    let udc = GetUpDownCandles::new("btc", "5m", 1_798_160_010, 1_798_160_200)
      .with_resolution(UpDownCandleResolution::ThirtySeconds)
      .with_limit(3);
    assert_eq!(
      udc.encode_request().unwrap().path_and_query(),
      "/api/v1/upDownCandles?symbol=btc&duration=5m&resolution=30s&start_timestamp=1798160010&end_timestamp=1798160200&limit=3"
    );
    let udc_resp = udc
      .decode_response(200, br#"{"code":200,"candles":[]}"#)
      .unwrap();
    assert!(udc_resp.candles().is_empty());

    // 8. POST /api/v1/rfq/create (required auth, weight 800 Lighter / 300 Robinhood)
    let m0 = MarketId::new(0);
    assert!(matches!(
      CreateRfq::by_base_amount(m0, Decimal::ONE, RfqDirection::Buy, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      CreateRfq::by_base_amount(MarketId::NIL, Decimal::ONE, RfqDirection::Buy, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      CreateRfq::by_base_amount(m0, Decimal::ONE, RfqDirection::Hidden, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      CreateRfq::by_base_amount(m0, Decimal::ZERO, RfqDirection::Buy, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      CreateRfq::by_quote_amount(m0, -Decimal::ONE, RfqDirection::Sell, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      CreateRfq::by_base_amount(m0, Decimal::ONE, RfqDirection::Buy, "tok")
        .with_metadata("")
        .encode_request()
        .is_err()
    );
    let rfq_meta = RfqMetadata::new().with_mark_price(Decimal::from_str("2500.00").unwrap());
    let crfq_base = CreateRfq::by_base_amount(
      m0,
      Decimal::from_str("10.50").unwrap(),
      RfqDirection::Buy,
      "crfq-secret",
    )
    .with_metadata_struct(&rfq_meta)
    .unwrap();
    assert_eq!(crfq_base.market_index(), m0);
    assert_eq!(
      crfq_base.amount(),
      RfqAmount::Base(Decimal::from_str("10.50").unwrap())
    );
    assert_eq!(crfq_base.direction(), RfqDirection::Buy);
    assert_eq!(crfq_base.weight_on(Venue::Lighter), 800);
    assert_eq!(crfq_base.weight_on(Venue::Robinhood), 300);
    assert!(!std::format!("{crfq_base:?}").contains("crfq-secret"));
    let crfq_base_req = crfq_base.encode_request().unwrap();
    assert_eq!(crfq_base_req.method(), HttpMethod::Post);
    assert_eq!(crfq_base_req.path_and_query(), "/api/v1/rfq/create");
    assert_eq!(
      crfq_base_req.auth_token().map(AuthToken::as_str),
      Some("crfq-secret")
    );
    assert_eq!(crfq_base_req.weight(), 800);
    assert_eq!(
      core::str::from_utf8(crfq_base_req.body_bytes()).unwrap(),
      "market_index=0&base_amount=10.50&direction=1&metadata=%7B%22mark_price%22%3A%222500.00%22%7D"
    );

    let crfq_quote = CreateRfq::by_quote_amount(
      MarketId::new(1),
      Decimal::from_str("50000.00").unwrap(),
      RfqDirection::Sell,
      "crfq-q-secret",
    );
    let crfq_quote_req = crfq_quote.encode_request().unwrap();
    assert_eq!(
      core::str::from_utf8(crfq_quote_req.body_bytes()).unwrap(),
      "market_index=1&quote_amount=50000.00&direction=0"
    );
    let crfq_resp = crfq_base
      .decode_response(
        200,
        br#"{"code":200,"id":5001,"account_index":13,"market_index":0,"direction":1,"base_amount":"10.50","quote_amount":"","status":"opened","metadata":{},"responses":[],"created_at":1,"updated_at":1}"#,
      )
      .unwrap();
    assert_eq!(crfq_resp.id(), 5001);
    assert_eq!(crfq_resp.status(), RfqStatus::Opened);

    // 9. GET /api/v1/rfq/get (required auth)
    assert!(matches!(
      GetRfq::new(5001, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(GetRfq::new(0, "tok").encode_request().is_err());
    let grfq = GetRfq::new(5001, "grfq-secret");
    assert!(!std::format!("{grfq:?}").contains("grfq-secret"));
    let grfq_req = grfq.encode_request().unwrap();
    assert_eq!(
      grfq_req.auth_token().map(AuthToken::as_str),
      Some("grfq-secret")
    );
    assert_eq!(grfq_req.path_and_query(), "/api/v1/rfq/get?rfq_id=5001");
    assert_eq!(
      grfq
        .decode_response(
          200,
          br#"{"code":200,"id":5001,"account_index":13,"market_index":0,"direction":-1,"base_amount":"10.50","quote_amount":"","status":"opened","metadata":{},"responses":[],"created_at":1,"updated_at":1}"#,
        )
        .unwrap()
        .direction(),
      RfqDirection::Hidden
    );

    // 10. GET /api/v1/rfq/list (required auth)
    assert!(matches!(
      ListRfqs::new("").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(ListRfqs::new("tok").with_limit(0).encode_request().is_err());
    let lrfq_min = ListRfqs::new("lrfq-secret");
    assert!(!std::format!("{lrfq_min:?}").contains("lrfq-secret"));
    assert_eq!(
      lrfq_min.encode_request().unwrap().path_and_query(),
      "/api/v1/rfq/list"
    );
    let lrfq = ListRfqs::new("lrfq-secret")
      .with_account_index(acc)
      .with_status(RfqStatus::Opened)
      .with_cursor("c-rfq")
      .with_limit(20);
    let lrfq_req = lrfq.encode_request().unwrap();
    assert_eq!(
      lrfq_req.auth_token().map(AuthToken::as_str),
      Some("lrfq-secret")
    );
    assert_eq!(
      lrfq_req.path_and_query(),
      "/api/v1/rfq/list?account_index=13&status=opened&cursor=c-rfq&limit=20"
    );
    assert!(
      lrfq
        .decode_response(200, br#"{"code":200,"rfqs":[]}"#)
        .unwrap()
        .rfqs()
        .is_empty()
    );

    // 11. POST /api/v1/rfq/respond (required auth)
    assert!(matches!(
      RespondToRfq::new(5001, RfqResponseStatus::Acknowledged, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      RespondToRfq::new(0, RfqResponseStatus::Acknowledged, "tok")
        .encode_request()
        .is_err()
    );
    let rrfq = RespondToRfq::new(5001, RfqResponseStatus::LiquidityProvided, "rrfq-secret");
    assert!(!std::format!("{rrfq:?}").contains("rrfq-secret"));
    let rrfq_req = rrfq.encode_request().unwrap();
    assert_eq!(rrfq_req.method(), HttpMethod::Post);
    assert_eq!(rrfq_req.path_and_query(), "/api/v1/rfq/respond");
    assert_eq!(
      rrfq_req.auth_token().map(AuthToken::as_str),
      Some("rrfq-secret")
    );
    assert_eq!(
      core::str::from_utf8(rrfq_req.body_bytes()).unwrap(),
      "rfq_id=5001&status=liquidity_provided"
    );
    assert_eq!(
      rrfq
        .decode_response(
          200,
          br#"{"code":200,"id":5001,"account_index":13,"market_index":0,"direction":-1,"base_amount":"10.50","quote_amount":"","status":"opened","metadata":{},"responses":[{"account_index":101,"status":"liquidity_provided","responded_at":1,"updated_at":2}],"created_at":1,"updated_at":2}"#,
        )
        .unwrap()
        .responses()[0]
        .status(),
      RfqResponseStatus::LiquidityProvided
    );

    // 12. POST /api/v1/rfq/update (required auth)
    assert!(matches!(
      UpdateRfq::new(5001, RfqUpdateStatus::Closed, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      UpdateRfq::new(0, RfqUpdateStatus::Closed, "tok")
        .encode_request()
        .is_err()
    );
    let urfq = UpdateRfq::new(5001, RfqUpdateStatus::OrderCreated, "urfq-secret");
    assert!(!std::format!("{urfq:?}").contains("urfq-secret"));
    let urfq_req = urfq.encode_request().unwrap();
    assert_eq!(urfq_req.method(), HttpMethod::Post);
    assert_eq!(urfq_req.path_and_query(), "/api/v1/rfq/update");
    assert_eq!(
      urfq_req.auth_token().map(AuthToken::as_str),
      Some("urfq-secret")
    );
    assert_eq!(
      core::str::from_utf8(urfq_req.body_bytes()).unwrap(),
      "rfq_id=5001&status=order_created"
    );
    assert_eq!(
      urfq
        .decode_response(
          200,
          br#"{"code":200,"id":5001,"account_index":13,"market_index":0,"direction":1,"base_amount":"10.50","quote_amount":"","status":"order_created","metadata":{},"responses":[],"created_at":1,"updated_at":3}"#,
        )
        .unwrap()
        .status(),
      RfqStatus::OrderCreated
    );
    assert!(
      urfq
        .decode_response(400, br#"{"code":20001,"message":"invalid rfq"}"#)
        .unwrap_err()
        .is_api()
    );
  }

  #[test]
  fn guild_and_duel_operations() {
    let acc = AccountIndex::new(42);
    let addr1 = Address::from([1u8; 20]);
    let addr2 = Address::from([2u8; 20]);
    let sample_duel_json = br#"{"code":200,"duel":{"duel_id":1,"status":"proposed","challenger":{"guild_id":7,"name":"Alpha","leader_l1":"0x0101010101010101010101010101010101010101","roster_size":0,"stake_status":"","staked_amount":0,"stake_tx_hash":""},"challenged":{"guild_id":0,"name":"","leader_l1":"","roster_size":0,"stake_status":"","staked_amount":0,"stake_tx_hash":""},"created_at":1798019505896},"offers":[],"roster":[],"stakes":[],"payouts":[],"scores":[]}"#;

    // 1. GET /api/v1/guild (public read + Authenticated<Op>)
    assert!(GetGuild::new(0).encode_request().is_err());
    let g_min = GetGuild::new(34);
    assert_eq!(g_min.guild_id(), 34);
    assert_eq!(g_min.include_positions(), None);
    assert_eq!(
      g_min.encode_request().unwrap().path_and_query(),
      "/api/v1/guild?guild_id=34"
    );
    let g_pos = GetGuild::new(34)
      .with_include_positions(true)
      .authenticated("guild-read-tok");
    let g_pos_req = g_pos.encode_request().unwrap();
    assert_eq!(
      g_pos_req.auth_token().map(AuthToken::as_str),
      Some("guild-read-tok")
    );
    assert_eq!(
      g_pos_req.path_and_query(),
      "/api/v1/guild?guild_id=34&include_positions=true"
    );
    let g_resp = g_min
      .decode_response(
        200,
        br#"{"code":200,"guild_id":34,"name":"Indonesia","description":"","accepts_join_requests":true,"max_members":100,"leader_l1":"0x0101010101010101010101010101010101010101","member_count":3,"created_at":1,"members":[],"competitions":[],"in_duel":false}"#,
      )
      .unwrap();
    assert_eq!(g_resp.guild_id(), 34);
    assert_eq!(g_resp.name(), "Indonesia");

    // 2. GET /api/v1/guild/byReferralCode (public read)
    assert!(GetGuildByReferralCode::new("").encode_request().is_err());
    let by_ref = GetGuildByReferralCode::new("ALPHA+1");
    assert_eq!(by_ref.code(), "ALPHA+1");
    assert_eq!(
      by_ref.encode_request().unwrap().path_and_query(),
      "/api/v1/guild/byReferralCode?code=ALPHA%2B1"
    );
    let by_ref_resp = by_ref.decode_response(200, br#"{"code":200}"#).unwrap();
    assert!(by_ref_resp.guild().is_none());

    // 3. GET /api/v1/guild/list (public read)
    assert!(GetGuildList::new().with_limit(0).encode_request().is_err());
    assert_eq!(
      GetGuildList::new()
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/guild/list"
    );
    let glist = GetGuildList::new()
      .with_limit(20)
      .with_offset(40)
      .with_search("alpha desk");
    assert_eq!(
      glist.encode_request().unwrap().path_and_query(),
      "/api/v1/guild/list?limit=20&offset=40&search=alpha%20desk"
    );
    let glist_resp = glist
      .decode_response(200, br#"{"code":200,"total":0,"guilds":[]}"#)
      .unwrap();
    assert_eq!(glist_resp.total(), 0);

    // 4. GET /api/v1/guild/leaderboard (public read)
    assert!(
      GetGuildLeaderboard::new()
        .with_guild_id(-1)
        .encode_request()
        .is_err()
    );
    assert!(
      GetGuildLeaderboard::new()
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    assert_eq!(
      GetGuildLeaderboard::new()
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/guild/leaderboard"
    );
    let glb = GetGuildLeaderboard::new()
      .with_time_window(LeaderboardTimeWindow::SevenDays)
      .with_guild_id(34)
      .with_search("Indo")
      .with_limit(10)
      .with_offset(5);
    assert_eq!(
      glb.encode_request().unwrap().path_and_query(),
      "/api/v1/guild/leaderboard?time_window=7d&guild_id=34&search=Indo&limit=10&offset=5"
    );
    let glb_resp = glb
      .decode_response(
        200,
        br#"{"code":200,"ranked_guild_count":0,"total_guild_count":0,"updated_at":1,"entries":[]}"#,
      )
      .unwrap();
    assert!(glb_resp.entries().is_empty());

    // 5. GET /api/v1/guild/duel (public read)
    assert!(GetGuildDuel::new(0).encode_request().is_err());
    let gd = GetGuildDuel::new(1);
    assert_eq!(gd.duel_id(), 1);
    assert_eq!(
      gd.encode_request().unwrap().path_and_query(),
      "/api/v1/guild/duel?duel_id=1"
    );
    let gd_resp = gd.decode_response(200, sample_duel_json).unwrap();
    assert_eq!(gd_resp.duel().status(), GuildDuelStatus::Proposed);
    assert_eq!(gd_resp.duel().challenged().leader_l1(), None);

    // 6. GET /api/v1/guild/duel/list (public read)
    assert!(
      GetGuildDuelList::new()
        .with_guild_id(-1)
        .encode_request()
        .is_err()
    );
    assert!(
      GetGuildDuelList::new()
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    assert_eq!(
      GetGuildDuelList::new()
        .encode_request()
        .unwrap()
        .path_and_query(),
      "/api/v1/guild/duel/list"
    );
    let gdl = GetGuildDuelList::new()
      .with_guild_id(7)
      .with_status(GuildDuelListStatus::Open)
      .with_limit(15)
      .with_cursor("c+1");
    assert_eq!(
      gdl.encode_request().unwrap().path_and_query(),
      "/api/v1/guild/duel/list?guild_id=7&status=open&limit=15&cursor=c%2B1"
    );
    let gdl_resp = gdl
      .decode_response(200, br#"{"code":200,"duels":[]}"#)
      .unwrap();
    assert!(gdl_resp.duels().is_empty());

    // 7. GET /api/v1/guild/duel/metrics (public read)
    let gdm_req = GetGuildDuelMetrics.encode_request().unwrap();
    assert_eq!(gdm_req.path_and_query(), "/api/v1/guild/duel/metrics");
    let gdm_resp = GetGuildDuelMetrics
      .decode_response(200, br#"{"code":200,"metrics":["pnl_sqrt_capital"]}"#)
      .unwrap();
    assert_eq!(gdm_resp.metrics()[0].as_str(), "pnl_sqrt_capital");

    // 8. GET /api/v1/guild/membership (required auth)
    assert!(matches!(
      GetGuildMembership::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let gm = GetGuildMembership::new(acc, "gm-secret");
    assert!(!std::format!("{gm:?}").contains("gm-secret"));
    let gm_req = gm.encode_request().unwrap();
    assert_eq!(
      gm_req.auth_token().map(AuthToken::as_str),
      Some("gm-secret")
    );
    assert_eq!(
      gm_req.path_and_query(),
      "/api/v1/guild/membership?account_index=42"
    );
    let gm_resp = gm
      .decode_response(
        200,
        br#"{"code":200,"status":"none","pending_requests":[],"pending_invites":[]}"#,
      )
      .unwrap();
    assert_eq!(gm_resp.status(), "none");

    // 9. GET /api/v1/guild/myDuel (required auth)
    assert!(matches!(
      GetMyGuildDuel::new(acc, 1, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(GetMyGuildDuel::new(acc, 0, "tok").encode_request().is_err());
    let gmd = GetMyGuildDuel::new(acc, 42, "gmd-secret");
    assert!(!std::format!("{gmd:?}").contains("gmd-secret"));
    let gmd_req = gmd.encode_request().unwrap();
    assert_eq!(
      gmd_req.auth_token().map(AuthToken::as_str),
      Some("gmd-secret")
    );
    assert_eq!(
      gmd_req.path_and_query(),
      "/api/v1/guild/myDuel?account_index=42&duel_id=42"
    );
    assert_eq!(
      gmd
        .decode_response(200, sample_duel_json)
        .unwrap()
        .duel()
        .duel_id(),
      1
    );

    // 10. GET /api/v1/guild/myDuels (required auth)
    assert!(matches!(
      GetMyGuildDuels::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      GetMyGuildDuels::new(acc, "tok")
        .with_limit(0)
        .encode_request()
        .is_err()
    );
    let gmds = GetMyGuildDuels::new(acc, "gmds-secret")
      .with_status(MyGuildDuelsStatus::Active)
      .with_limit(25)
      .with_cursor("c2");
    assert!(!std::format!("{gmds:?}").contains("gmds-secret"));
    let gmds_req = gmds.encode_request().unwrap();
    assert_eq!(
      gmds_req.auth_token().map(AuthToken::as_str),
      Some("gmds-secret")
    );
    assert_eq!(
      gmds_req.path_and_query(),
      "/api/v1/guild/myDuels?account_index=42&status=active&limit=25&cursor=c2"
    );
    assert_eq!(
      gmds
        .decode_response(200, br#"{"code":200,"next_cursor":"c3","duels":[]}"#)
        .unwrap()
        .next_cursor(),
      Some("c3")
    );

    // 11. POST /api/v1/guild/duel/accept (required auth)
    assert!(matches!(
      AcceptGuildDuel::new(acc, 1, 2, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      AcceptGuildDuel::new(acc, 0, 2, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      AcceptGuildDuel::new(acc, 1, 0, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      AcceptGuildDuel::new(acc, 1, 2, "tok")
        .with_l1_addresses(std::vec![])
        .encode_request()
        .is_err()
    );
    let agd =
      AcceptGuildDuel::new(acc, 1, 2, "agd-secret").with_l1_addresses(std::vec![addr1, addr2]);
    assert!(!std::format!("{agd:?}").contains("agd-secret"));
    let agd_req = agd.encode_request().unwrap();
    assert_eq!(agd_req.method(), HttpMethod::Post);
    assert_eq!(agd_req.path_and_query(), "/api/v1/guild/duel/accept");
    assert_eq!(
      agd_req.content_type(),
      Some("application/x-www-form-urlencoded")
    );
    assert_eq!(
      agd_req.auth_token().map(AuthToken::as_str),
      Some("agd-secret")
    );
    assert_eq!(
      core::str::from_utf8(agd_req.body_bytes()).unwrap(),
      "account_index=42&duel_id=1&offer_id=2&l1_addresses=0x0101010101010101010101010101010101010101%2C0x0202020202020202020202020202020202020202"
    );
    assert!(agd.decode_response(200, sample_duel_json).is_ok());

    // 12. POST /api/v1/guild/duel/challenge (required auth)
    assert!(matches!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        3,
        "",
      )
      .encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        0,
        1_798_279_200_000,
        172_800,
        3,
        "tok",
      )
      .encode_request()
      .is_err()
    );
    assert!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        0,
        172_800,
        3,
        "tok",
      )
      .encode_request()
      .is_err()
    );
    assert!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        0,
        3,
        "tok",
      )
      .encode_request()
      .is_err()
    );
    assert!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        0,
        "tok",
      )
      .encode_request()
      .is_err()
    );
    assert!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        3,
        "tok",
      )
      .with_target_guild_id(-1)
      .encode_request()
      .is_err()
    );
    assert!(
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        3,
        "tok",
      )
      .with_l1_addresses(std::vec![])
      .encode_request()
      .is_err()
    );
    let cgd = ChallengeGuildDuel::new(
      acc,
      GuildDuelMetric::PnlSqrtCapital,
      2_000_000_000,
      1_798_279_200_000,
      259_200,
      3,
      "cgd-secret",
    )
    .with_target_guild_id(8)
    .with_message("72h battle")
    .with_l1_addresses(std::vec![addr1]);
    assert!(!std::format!("{cgd:?}").contains("cgd-secret"));
    let cgd_req = cgd.encode_request().unwrap();
    assert_eq!(cgd_req.method(), HttpMethod::Post);
    assert_eq!(cgd_req.path_and_query(), "/api/v1/guild/duel/challenge");
    assert_eq!(
      cgd_req.auth_token().map(AuthToken::as_str),
      Some("cgd-secret")
    );
    assert_eq!(
      core::str::from_utf8(cgd_req.body_bytes()).unwrap(),
      "account_index=42&target_guild_id=8&metric=pnl_sqrt_capital&stake_amount=2000000000&start_time=1798279200000&duration_secs=259200&min_members=3&message=72h%20battle&l1_addresses=0x0101010101010101010101010101010101010101"
    );
    assert!(cgd.decode_response(200, sample_duel_json).is_ok());

    // 13. POST /api/v1/guild/duel/decline (required auth)
    assert!(matches!(
      DeclineGuildDuel::new(acc, 1, 2, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      DeclineGuildDuel::new(acc, 0, 2, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      DeclineGuildDuel::new(acc, 1, 0, "tok")
        .encode_request()
        .is_err()
    );
    let dgd = DeclineGuildDuel::new(acc, 1, 2, "dgd-secret");
    assert!(!std::format!("{dgd:?}").contains("dgd-secret"));
    let dgd_req = dgd.encode_request().unwrap();
    assert_eq!(dgd_req.method(), HttpMethod::Post);
    assert_eq!(dgd_req.path_and_query(), "/api/v1/guild/duel/decline");
    assert_eq!(
      dgd_req.auth_token().map(AuthToken::as_str),
      Some("dgd-secret")
    );
    assert_eq!(
      core::str::from_utf8(dgd_req.body_bytes()).unwrap(),
      "account_index=42&duel_id=1&offer_id=2"
    );
    assert!(dgd.decode_response(200, sample_duel_json).is_ok());

    // 14. POST /api/v1/guild/duel/stake (required auth)
    assert!(matches!(
      StakeGuildDuel::new(acc, 1, "0xdeadbeef", "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      StakeGuildDuel::new(acc, 0, "0xdeadbeef", "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      StakeGuildDuel::new(acc, 1, "", "tok")
        .encode_request()
        .is_err()
    );
    let sgd = StakeGuildDuel::new(acc, 1, "0xdeadbeef", "sgd-secret");
    assert!(!std::format!("{sgd:?}").contains("sgd-secret"));
    let sgd_req = sgd.encode_request().unwrap();
    assert_eq!(sgd_req.method(), HttpMethod::Post);
    assert_eq!(sgd_req.path_and_query(), "/api/v1/guild/duel/stake");
    assert_eq!(
      sgd_req.auth_token().map(AuthToken::as_str),
      Some("sgd-secret")
    );
    assert_eq!(
      core::str::from_utf8(sgd_req.body_bytes()).unwrap(),
      "account_index=42&duel_id=1&tx_hash=0xdeadbeef"
    );
    assert!(sgd.decode_response(200, sample_duel_json).is_ok());

    // 15. POST /api/v1/guild/join/request (required auth)
    assert!(matches!(
      RequestJoinGuild::new(acc, 7, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    assert!(
      RequestJoinGuild::new(acc, 0, "tok")
        .encode_request()
        .is_err()
    );
    assert!(
      RequestJoinGuild::new(acc, 7, "tok")
        .with_source("")
        .encode_request()
        .is_err()
    );
    let rjg = RequestJoinGuild::new(acc, 7, "rjg-secret").with_source("referral_prompt");
    assert!(!std::format!("{rjg:?}").contains("rjg-secret"));
    let rjg_req = rjg.encode_request().unwrap();
    assert_eq!(rjg_req.method(), HttpMethod::Post);
    assert_eq!(rjg_req.path_and_query(), "/api/v1/guild/join/request");
    assert_eq!(
      rjg_req.auth_token().map(AuthToken::as_str),
      Some("rjg-secret")
    );
    assert_eq!(
      core::str::from_utf8(rjg_req.body_bytes()).unwrap(),
      "account_index=42&guild_id=7&source=referral_prompt"
    );
    let rjg_resp = rjg
      .decode_response(
        200,
        br#"{"code":200,"request":{"request_id":301,"guild_id":7,"guild_name":"Alpha","l1_address":"0x0101010101010101010101010101010101010101","status":"pending","source":"referral_prompt","created_at":1,"expires_at":2}}"#,
      )
      .unwrap();
    assert_eq!(rjg_resp.request().request_id(), 301);

    // 16. POST /api/v1/guild/leave (required auth)
    assert!(matches!(
      LeaveGuild::new(acc, "").encode_request(),
      Err(EncodeError::MissingAuth)
    ));
    let lg = LeaveGuild::new(acc, "lg-secret");
    assert!(!std::format!("{lg:?}").contains("lg-secret"));
    let lg_req = lg.encode_request().unwrap();
    assert_eq!(lg_req.method(), HttpMethod::Post);
    assert_eq!(lg_req.path_and_query(), "/api/v1/guild/leave");
    assert_eq!(
      lg_req.auth_token().map(AuthToken::as_str),
      Some("lg-secret")
    );
    assert_eq!(
      core::str::from_utf8(lg_req.body_bytes()).unwrap(),
      "account_index=42"
    );
    assert!(
      lg.decode_response(200, br#"{"code":200,"message":"ok"}"#)
        .unwrap()
        .code()
        .is_ok()
    );
    assert!(
      lg.decode_response(400, br#"{"code":20001,"message":"not in guild"}"#)
        .unwrap_err()
        .is_api()
    );
  }

  #[test]
  fn all_authenticated_operations_and_ws_requests_redact_token_in_debug() {
    const SECRET: &str = "do-not-print-me";

    fn check_op<Op: HttpOperation + core::fmt::Debug>(
      name: &str,
      op: Op,
      secret: &str,
      count: &mut usize,
    ) {
      *count += 1;
      let op_dbg = std::format!("{op:?}");
      assert!(
        !op_dbg.contains(secret),
        "{name} Debug leaked auth token: {op_dbg}"
      );
      let encoded = op
        .encode_request()
        .unwrap_or_else(|err| panic!("{name} encode_request failed: {err:?}"));
      let encoded_dbg = std::format!("{encoded:?}");
      assert!(
        !encoded_dbg.contains(secret),
        "{name} EncodedRequest Debug leaked auth token: {encoded_dbg}"
      );
    }

    let acc = AccountIndex::new(42);
    let addr = Address::ZERO;
    let m = MarketId::new(0);
    let m_bo = MarketId::new(4116);
    let key = ApiKeyIndex::new(4);
    let mut checked = 0usize;

    check_op(
      "GetTrades",
      GetTrades::new(TradeSortBy::Timestamp, 10).with_auth_token(SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetApiTokens",
      GetApiTokens::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "CreateApiToken",
      CreateApiToken::new(acc, "bot", 1_800_000_000, false, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "RevokeApiToken",
      RevokeApiToken::new(acc, 1, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountLimits",
      GetAccountLimits::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountPnL",
      GetAccountPnL::new(acc, CandleResolution::OneDay, 1, 2, 10, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetPositionFunding",
      GetPositionFunding::new(acc, 10, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetLiquidations",
      GetLiquidations::new(acc, 10, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountActiveOrders",
      GetAccountActiveOrders::new(acc, m, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountInactiveOrders",
      GetAccountInactiveOrders::new(acc, 10, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountOrders",
      GetAccountOrders::new(std::vec![ClientOrderIndex::new(1)], SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "BuyVolumeQuota",
      BuyVolumeQuota::purchase(100, "{}").with_auth(SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "ChangeAccountTier",
      ChangeAccountTier::new(acc, "plus", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetL1Metadata",
      GetL1Metadata::new(addr, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetMakerOnlyApiKeys",
      GetMakerOnlyApiKeys::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "SetMakerOnlyApiKeys",
      SetMakerOnlyApiKeys::new(acc, "[]", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountOrderFills",
      GetAccountOrderFills::new(acc, m, 100, 200, 10, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetExport",
      GetExport::new(ExportRecordType::Trade, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetHistoricalTradesExport",
      GetHistoricalTradesExport::new(addr, "2026-01-15", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "SetAccountMetadata",
      SetAccountMetadata::new(acc, acc, key, "{}", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetAccountTxs",
      GetAccountTxs::new(acc, 10, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetDepositHistory",
      GetDepositHistory::new(acc, addr, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetWithdrawHistory",
      GetWithdrawHistory::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetTransferHistory",
      GetTransferHistory::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetFastWithdrawalInfo",
      GetFastWithdrawalInfo::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "FastWithdraw",
      FastWithdraw::new("{}", addr, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetLeases",
      GetLeases::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "LitLease",
      LitLease::new("{}", 100_000_000, 30, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "AckNotification",
      AckNotification::all(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetNotificationHistory",
      GetNotificationHistory::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetLivePointsTotal",
      GetLivePointsTotal::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "CreateReferralCode",
      CreateReferralCode::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetReferralCode",
      GetReferralCode::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "UpdateReferralKickback",
      UpdateReferralKickback::new(acc, Decimal::from(10u8), SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetReferralPoints",
      GetReferralPoints::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetReferralStats",
      GetReferralStats::new(addr, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "UpdateReferralCode",
      UpdateReferralCode::new(acc, "CODE", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "UseReferralCode",
      UseReferralCode::new(addr, "CODE", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetUserReferrals",
      GetUserReferrals::new(addr, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "CreateEvent",
      CreateEvent::new(acc, "Title", 1_000, 2_000).with_auth(SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "RegisterEventOrderBook",
      RegisterEventOrderBook::new(acc, 7, m_bo).with_auth(SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "UpdateEvent",
      UpdateEvent::new(7, acc, "Title", 1_000, 2_000).with_auth(SECRET),
      SECRET,
      &mut checked,
    );
    check_op("GetBoPnL", GetBoPnL::new(acc, SECRET), SECRET, &mut checked);
    check_op(
      "CreateRfq",
      CreateRfq::by_base_amount(m, Decimal::ONE, RfqDirection::Buy, SECRET),
      SECRET,
      &mut checked,
    );
    check_op("GetRfq", GetRfq::new(1, SECRET), SECRET, &mut checked);
    check_op("ListRfqs", ListRfqs::new(SECRET), SECRET, &mut checked);
    check_op(
      "RespondToRfq",
      RespondToRfq::new(1, RfqResponseStatus::Acknowledged, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "UpdateRfq",
      UpdateRfq::new(1, RfqUpdateStatus::Closed, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetGuildMembership",
      GetGuildMembership::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetMyGuildDuel",
      GetMyGuildDuel::new(acc, 1, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "GetMyGuildDuels",
      GetMyGuildDuels::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "AcceptGuildDuel",
      AcceptGuildDuel::new(acc, 1, 1, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "ChallengeGuildDuel",
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        3,
        SECRET,
      ),
      SECRET,
      &mut checked,
    );
    check_op(
      "DeclineGuildDuel",
      DeclineGuildDuel::new(acc, 1, 1, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "StakeGuildDuel",
      StakeGuildDuel::new(acc, 1, "0xdeadbeef", SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "RequestJoinGuild",
      RequestJoinGuild::new(acc, 7, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "LeaveGuild",
      LeaveGuild::new(acc, SECRET),
      SECRET,
      &mut checked,
    );
    check_op(
      "Authenticated",
      GetStatus.authenticated(SECRET),
      SECRET,
      &mut checked,
    );
    assert_eq!(checked, 58);

    // WebSocket request and session types redact tokens in `Debug`.
    let ws_sub =
      SubscribeRequest::from_subscription(&Subscription::AccountAll(acc)).with_auth(SECRET);
    assert!(!std::format!("{ws_sub:?}").contains(SECRET));
    assert!(!std::format!("{:?}", WsRequest::Subscribe(ws_sub)).contains(SECRET));
    let ws_auth = AuthRequest::new(SECRET);
    assert!(!std::format!("{ws_auth:?}").contains(SECRET));
    assert!(!std::format!("{:?}", WsRequest::Auth(ws_auth)).contains(SECRET));

    let mut session = WsSession::with_defaults();
    session.set_connection_auth(SECRET).unwrap();
    session
      .subscribe(
        Subscription::AccountAll(acc),
        Some(std::string::String::from(SECRET)),
      )
      .unwrap();
    assert!(!std::format!("{session:?}").contains(SECRET));

    // Connected session with both an `auth` frame and a private `subscribe` frame queued.
    session.handle_connected(1_000).unwrap();
    let connected_dbg = std::format!("{session:?}");
    assert!(
      !connected_dbg.contains(SECRET),
      "connected WsSession Debug leaked auth token: {connected_dbg}"
    );
    assert!(
      !std::format!("{session:#?}").contains(SECRET),
      "connected WsSession pretty Debug leaked auth token"
    );

    let auth_msg = session
      .poll_transmit(1_000)
      .expect("queued auth frame after handle_connected");
    assert_eq!(auth_msg.kind(), WsOutboundKind::Auth);
    assert!(auth_msg.as_str().contains(SECRET));
    let auth_msg_dbg = std::format!("{auth_msg:?}");
    assert!(
      !auth_msg_dbg.contains(SECRET),
      "auth WsOutboundMessage Debug leaked auth token: {auth_msg_dbg}"
    );
    assert!(
      !std::format!("{auth_msg:#?}").contains(SECRET),
      "auth WsOutboundMessage pretty Debug leaked auth token"
    );
    assert!(auth_msg_dbg.contains("Auth"));
    assert!(auth_msg_dbg.contains(&std::format!("{}", auth_msg.as_str().len())));

    let sub_msg = session
      .poll_transmit(1_000)
      .expect("queued private subscribe frame after handle_connected");
    assert_eq!(sub_msg.kind(), WsOutboundKind::Subscribe);
    assert!(sub_msg.as_str().contains(SECRET));
    let sub_msg_dbg = std::format!("{sub_msg:?}");
    assert!(
      !sub_msg_dbg.contains(SECRET),
      "private subscribe WsOutboundMessage Debug leaked auth token: {sub_msg_dbg}"
    );
    assert!(
      !std::format!("{sub_msg:#?}").contains(SECRET),
      "private subscribe WsOutboundMessage pretty Debug leaked auth token"
    );
    assert!(sub_msg_dbg.contains("Subscribe"));
    assert!(sub_msg_dbg.contains(&std::format!("{}", sub_msg.as_str().len())));
    assert!(session.poll_transmit(1_000).is_none());

    // Centralized validation rejects empty (`MissingAuth`) and blank/control chars (`InvalidInput`).
    let invalid_err = AuthToken::try_new("bad token").unwrap_err();
    assert_eq!(
      EncodedRequest::get(EndpointKind::Rest, "/api/v1/accountLimits", 300).with_auth_token(""),
      Err(EncodeError::MissingAuth)
    );
    assert_eq!(
      EncodedRequest::get(EndpointKind::Rest, "/api/v1/accountLimits", 300)
        .with_auth_token("bad token"),
      Err(invalid_err.clone())
    );
    assert_eq!(
      EncodedRequest::get(EndpointKind::Rest, "/api/v1/accountLimits", 300)
        .with_auth_token("bad\ntoken"),
      Err(invalid_err.clone())
    );
    assert_eq!(
      GetAccountLimits::new(acc, "bad token").encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      GetAccountLimits::new(acc, "bad\rtoken").encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_auth_token("")
        .encode_request(),
      Err(EncodeError::MissingAuth)
    );
    assert_eq!(
      GetTrades::new(TradeSortBy::Timestamp, 10)
        .with_auth_token("bad\ntoken")
        .encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      GetStatus.authenticated("bad token").encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      BuyVolumeQuota::purchase(100, "{}")
        .with_auth("bad token")
        .encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      CreateEvent::new(acc, "Title", 1_000, 2_000)
        .with_auth("bad\ntoken")
        .encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      RegisterEventOrderBook::new(acc, 7, m_bo)
        .with_auth("bad token")
        .encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      UpdateEvent::new(7, acc, "Title", 1_000, 2_000)
        .with_auth("bad\ttoken")
        .encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      GetGuildMembership::new(acc, "bad token").encode_request(),
      Err(invalid_err.clone())
    );
    assert_eq!(
      LeaveGuild::new(acc, "bad\ntoken").encode_request(),
      Err(invalid_err)
    );
  }

  #[test]
  fn eip55_checksummed_address_encoding() {
    let checksummed = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
    let addr = Address::from_str("0xd8da6bf26964af9d7eed9e03e53415d37aa96045").unwrap();
    let acc = AccountIndex::new(42);
    let expected_suffix = std::format!("={checksummed}");

    for req in [
      GetAccount::by_l1_address(addr).encode_request().unwrap(),
      GetAccountsByL1Address::new(addr).encode_request().unwrap(),
      GetAccountMetadata::by_l1_address(addr)
        .encode_request()
        .unwrap(),
      GetL1Metadata::new(addr, "tok").encode_request().unwrap(),
      GetHistoricalTradesExport::new(addr, "2026-01-15", "tok")
        .encode_request()
        .unwrap(),
      GetLeaderboard::new(PointsLeaderboardType::All)
        .with_l1_address(addr)
        .encode_request()
        .unwrap(),
      GetReferralStats::new(addr, "tok").encode_request().unwrap(),
      GetUserReferrals::new(addr, "tok").encode_request().unwrap(),
      GetFaucet::new(addr).encode_request().unwrap(),
      GetDepositHistory::new(acc, addr, "tok")
        .encode_request()
        .unwrap(),
      GetLatestDeposit::new(addr).encode_request().unwrap(),
    ] {
      assert!(
        req.path_and_query().contains(expected_suffix.as_str()),
        "expected EIP-55 checksummed address in query `{}`",
        req.path_and_query()
      );
    }

    for req in [
      BuyVolumeQuota::purchase(100, "{}")
        .with_destination_l1_address(addr)
        .encode_request()
        .unwrap(),
      AcceptGuildDuel::new(acc, 1, 2, "tok")
        .with_l1_addresses(std::vec![addr, addr])
        .encode_request()
        .unwrap(),
      ChallengeGuildDuel::new(
        acc,
        GuildDuelMetric::PnlSqrtCapital,
        1_000_000_000,
        1_798_279_200_000,
        172_800,
        3,
        "tok",
      )
      .with_l1_addresses(std::vec![addr])
      .encode_request()
      .unwrap(),
      UseReferralCode::new(addr, "CODE", "tok")
        .encode_request()
        .unwrap(),
      FastWithdraw::new("{}", addr, "tok")
        .encode_request()
        .unwrap(),
      CreateIntentAddress::new("42161", addr, Decimal::ONE)
        .encode_request()
        .unwrap(),
    ] {
      let body = core::str::from_utf8(req.body_bytes()).unwrap();
      assert!(
        body.contains(expected_suffix.as_str()),
        "expected EIP-55 checksummed address in form body `{body}`"
      );
    }

    let agd_req = AcceptGuildDuel::new(acc, 1, 2, "tok")
      .with_l1_addresses(std::vec![addr, addr])
      .encode_request()
      .unwrap();
    let agd_body = core::str::from_utf8(agd_req.body_bytes()).unwrap();
    let expected_csv = std::format!("l1_addresses={checksummed}%2C{checksummed}");
    assert!(
      agd_body.contains(expected_csv.as_str()),
      "expected comma-separated EIP-55 addresses in `{agd_body}`"
    );
  }
}

#[cfg(all(feature = "std", not(miri)))]
mod source_redaction_guard {
  use std::{
    fs,
    path::{Path, PathBuf},
    string::String,
    vec::Vec,
  };

  #[derive(Debug, Clone, PartialEq, Eq)]
  enum Tok {
    Ident(String),
    Punct(char),
  }

  fn try_skip_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    let prefix_end = if bytes[start] == b'r' {
      start + 1
    } else if matches!(bytes[start], b'b' | b'c') && bytes.get(start + 1) == Some(&b'r') {
      start + 2
    } else {
      return None;
    };
    let mut hashes = 0usize;
    while bytes.get(prefix_end + hashes) == Some(&b'#') {
      hashes += 1;
    }
    if bytes.get(prefix_end + hashes) != Some(&b'"') {
      return None;
    }
    let mut i = prefix_end + hashes + 1;
    while i < bytes.len() {
      if bytes[i] == b'"' {
        let mut matched = 0usize;
        while matched < hashes && bytes.get(i + 1 + matched) == Some(&b'#') {
          matched += 1;
        }
        if matched == hashes {
          return Some(i + 1 + hashes);
        }
      }
      i += 1;
    }
    Some(bytes.len())
  }

  fn skip_quoted(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
      if bytes[i] == b'\\' {
        i += 2;
        continue;
      }
      if bytes[i] == quote {
        return i + 1;
      }
      i += 1;
    }
    bytes.len()
  }

  fn tokenize(src: &str) -> Vec<Tok> {
    let bytes = src.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
      let b = bytes[i];
      if b.is_ascii_whitespace() {
        i += 1;
        continue;
      }
      if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
        i += 2;
        while i < bytes.len() && bytes[i] != b'\n' {
          i += 1;
        }
        continue;
      }
      if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
        let mut depth = 1usize;
        i += 2;
        while i < bytes.len() && depth > 0 {
          if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            depth += 1;
            i += 2;
          } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
            depth -= 1;
            i += 2;
          } else {
            i += 1;
          }
        }
        continue;
      }
      if let Some(next) = try_skip_raw_string(bytes, i) {
        i = next;
        continue;
      }
      if b == b'"' {
        i = skip_quoted(bytes, i, b'"');
        continue;
      }
      if matches!(b, b'b' | b'c') && bytes.get(i + 1) == Some(&b'"') {
        i = skip_quoted(bytes, i + 1, b'"');
        continue;
      }
      if b == b'b' && bytes.get(i + 1) == Some(&b'\'') {
        i = skip_quoted(bytes, i + 1, b'\'');
        continue;
      }
      if b == b'\'' {
        if bytes.get(i + 1) == Some(&b'\\') {
          i = skip_quoted(bytes, i, b'\'');
          continue;
        }
        if let Some(ch) = src[i + 1..].chars().next()
          && bytes.get(i + 1 + ch.len_utf8()) == Some(&b'\'')
        {
          i = i + 1 + ch.len_utf8() + 1;
          continue;
        }
        tokens.push(Tok::Punct('\''));
        i += 1;
        continue;
      }
      if b == b'r'
        && bytes.get(i + 1) == Some(&b'#')
        && bytes
          .get(i + 2)
          .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
      {
        i += 2;
      }
      if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
        let start = i;
        i += 1;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
          i += 1;
        }
        tokens.push(Tok::Ident(String::from(&src[start..i])));
        continue;
      }
      if let Some(ch) = src[i..].chars().next() {
        tokens.push(Tok::Punct(ch));
        i += ch.len_utf8();
      } else {
        break;
      }
    }
    tokens
  }

  fn find_matching(tokens: &[Tok], open_idx: usize, open: char, close: char) -> usize {
    let mut depth = 0usize;
    let mut i = open_idx;
    while i < tokens.len() {
      if tokens[i] == Tok::Punct(open) {
        depth += 1;
      } else if tokens[i] == Tok::Punct(close) {
        depth -= 1;
        if depth == 0 {
          return i;
        }
      }
      i += 1;
    }
    tokens.len().saturating_sub(1)
  }

  fn attr_derives_debug(attr: &[Tok]) -> bool {
    let mut i = 0usize;
    while i < attr.len() {
      if matches!(&attr[i], Tok::Ident(id) if id == "derive")
        && attr.get(i + 1) == Some(&Tok::Punct('('))
      {
        let end = find_matching(attr, i + 1, '(', ')');
        if end > i + 1
          && attr[i + 2..end]
            .iter()
            .any(|tok| matches!(tok, Tok::Ident(id) if id == "Debug"))
        {
          return true;
        }
        i = end + 1;
      } else {
        i += 1;
      }
    }
    false
  }

  fn skip_visibility(tokens: &[Tok], mut i: usize) -> usize {
    if matches!(tokens.get(i), Some(Tok::Ident(id)) if id == "pub") {
      i += 1;
      if tokens.get(i) == Some(&Tok::Punct('(')) {
        i = find_matching(tokens, i, '(', ')') + 1;
      }
    }
    i
  }

  fn is_plain_string_type(ty: &[Tok]) -> bool {
    let mut i = 0usize;
    while i < ty.len() {
      if ty[i] == Tok::Punct('\'') {
        i += 2;
        continue;
      }
      if matches!(&ty[i], Tok::Ident(name) if matches!(name.as_str(), "String" | "Utf8Bytes" | "str"))
      {
        return true;
      }
      i += 1;
    }
    false
  }

  fn format_type(ty: &[Tok]) -> String {
    let mut out = String::new();
    for tok in ty {
      match tok {
        Tok::Ident(id) => out.push_str(id),
        Tok::Punct(ch) => out.push(*ch),
      }
    }
    out
  }

  fn check_struct_fields(struct_name: &str, body: &[Tok], violations: &mut Vec<String>) {
    let mut i = 0usize;
    while i < body.len() {
      while body.get(i) == Some(&Tok::Punct('#')) && body.get(i + 1) == Some(&Tok::Punct('[')) {
        i = find_matching(body, i + 1, '[', ']') + 1;
      }
      i = skip_visibility(body, i);
      let Some(Tok::Ident(field_name)) = body.get(i) else {
        break;
      };
      if body.get(i + 1) != Some(&Tok::Punct(':')) {
        break;
      }
      let ty_start = i + 2;
      let mut j = ty_start;
      let mut paren = 0usize;
      let mut bracket = 0usize;
      let mut brace = 0usize;
      let mut angle = 0usize;
      while j < body.len() {
        match body[j] {
          Tok::Punct('(') => paren += 1,
          Tok::Punct(')') => paren = paren.saturating_sub(1),
          Tok::Punct('[') => bracket += 1,
          Tok::Punct(']') => bracket = bracket.saturating_sub(1),
          Tok::Punct('{') => brace += 1,
          Tok::Punct('}') => brace = brace.saturating_sub(1),
          Tok::Punct('<') => angle += 1,
          Tok::Punct('>') if j == 0 || body[j - 1] != Tok::Punct('-') => {
            angle = angle.saturating_sub(1);
          }
          Tok::Punct(',') if paren == 0 && bracket == 0 && brace == 0 && angle == 0 => break,
          _ => {}
        }
        j += 1;
      }
      let ty = &body[ty_start..j];
      if matches!(field_name.as_str(), "auth_token" | "api_token" | "auth")
        && is_plain_string_type(ty)
      {
        violations.push(std::format!(
          "struct {struct_name} derives Debug with plain-string field `{field_name}: {}`",
          format_type(ty)
        ));
      }
      i = j + 1;
    }
  }

  fn scan_source(src: &str) -> (usize, Vec<String>) {
    let tokens = tokenize(src);
    let mut violations = Vec::new();
    let mut structs_checked = 0usize;
    let mut pending_derive_debug = false;
    let mut i = 0usize;
    while i < tokens.len() {
      if tokens[i] == Tok::Punct('#') && tokens.get(i + 1) == Some(&Tok::Punct('[')) {
        let end = find_matching(&tokens, i + 1, '[', ']');
        if end > i + 1 && attr_derives_debug(&tokens[i + 2..end]) {
          pending_derive_debug = true;
        }
        i = end + 1;
        continue;
      }
      let after_vis = skip_visibility(&tokens, i);
      if after_vis != i {
        i = after_vis;
        continue;
      }
      if matches!(&tokens[i], Tok::Ident(id) if id == "struct") {
        let derives_debug = pending_derive_debug;
        pending_derive_debug = false;
        let Some(Tok::Ident(struct_name)) = tokens.get(i + 1) else {
          i += 1;
          continue;
        };
        structs_checked += 1;
        let mut j = i + 2;
        if tokens.get(j) == Some(&Tok::Punct('<')) {
          let mut angle = 1usize;
          j += 1;
          while j < tokens.len() && angle > 0 {
            if tokens[j] == Tok::Punct('<') {
              angle += 1;
            } else if tokens[j] == Tok::Punct('>') && tokens[j - 1] != Tok::Punct('-') {
              angle -= 1;
            }
            j += 1;
          }
        }
        while j < tokens.len()
          && !matches!(
            tokens[j],
            Tok::Punct('{') | Tok::Punct('(') | Tok::Punct(';')
          )
        {
          j += 1;
        }
        if tokens.get(j) == Some(&Tok::Punct('{')) {
          let body_end = find_matching(&tokens, j, '{', '}');
          if body_end > j && derives_debug {
            check_struct_fields(struct_name, &tokens[j + 1..body_end], &mut violations);
          }
          i = body_end + 1;
        } else {
          i = j + 1;
        }
        continue;
      }
      pending_derive_debug = false;
      i += 1;
    }
    (structs_checked, violations)
  }

  fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries =
      fs::read_dir(dir).unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()));
    for entry in entries {
      let path = entry
        .unwrap_or_else(|err| panic!("failed to read entry in {}: {err}", dir.display()))
        .path();
      if path.is_dir() {
        collect_rs_files(&path, out);
      } else if path.extension().is_some_and(|ext| ext == "rs") {
        out.push(path);
      }
    }
  }

  #[test]
  fn no_struct_deriving_debug_stores_plain_string_auth_token() {
    // Self-check: the source scanner must catch plain-string token fields and allow safe ones.
    for bad in [
      "#[derive(Debug)] pub struct A { auth_token: String }",
      "#[derive(Clone, Debug)] struct B { auth_token: Utf8Bytes }",
      "#[derive(Debug)] pub struct C { api_token: Option<Utf8Bytes> }",
      "#[derive(Debug)] pub struct D<'a> { auth: Option<&'a str> }",
      "#[cfg_attr(feature = \"x\", derive(Debug))] struct E { auth: std::string::String }",
      "#[derive(Debug)] struct F { #[view(new(into))] auth_token: Option<String> }",
    ] {
      let (_, hits) = scan_source(bad);
      assert_eq!(
        hits.len(),
        1,
        "expected violation for `{bad}`, got {hits:?}"
      );
    }
    for good in [
      "#[derive(Debug)] pub struct Ok1 { auth_token: AuthToken }",
      "#[derive(Debug)] pub struct Ok2 { auth: Option<AuthToken> }",
      "#[derive(Clone)] pub struct Ok3 { api_token: Option<Utf8Bytes>, auth: String }",
    ] {
      let (_, hits) = scan_source(good);
      assert!(
        hits.is_empty(),
        "unexpected violation for `{good}`: {hits:?}"
      );
    }

    let proto_manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = proto_manifest_dir
      .parent()
      .expect("lightercurl-proto lives under workspace root");
    let roots = [
      workspace_root.join("lightercurl-types").join("src"),
      proto_manifest_dir.join("src"),
    ];

    let mut files = Vec::new();
    for root in &roots {
      assert!(
        root.is_dir(),
        "expected crate source directory at {}",
        root.display()
      );
      collect_rs_files(root, &mut files);
    }
    files.sort();
    assert!(!files.is_empty(), "no .rs source files found");

    let mut total_structs = 0usize;
    let mut violations = Vec::new();
    for path in &files {
      let src = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
      let (count, hits) = scan_source(&src);
      total_structs += count;
      for hit in hits {
        violations.push(std::format!("{}: {hit}", path.display()));
      }
    }

    assert!(
      total_structs >= 100,
      "expected to scan >= 100 structs across both crates, scanned {total_structs}"
    );
    assert!(
      violations.is_empty(),
      "found structs deriving Debug with plain-string auth/token fields:\n{}",
      violations.join("\n")
    );
  }
}
