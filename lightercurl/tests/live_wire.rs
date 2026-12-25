//! Live Lighter wire-contract integration tests (`strict-serde` + real REST & WebSocket).
//!
//! All tests in this file are `#[ignore]` so offline CI stays fast and deterministic.
//! - Tier 0 (`tier0_*`) requires zero secrets and runs via `.github/workflows/live-public.yml`.
//! - Tier 1 & Tier 2 (`tier1_*`, `tier2_*`) run against a dedicated Lighter Testnet account via
//!   `.github/workflows/testnet-live.yml` inside the protected `testnet-live` GitHub Environment.

#![cfg(all(
  feature = "std",
  feature = "ureq",
  feature = "tungstenite",
  feature = "serde"
))]

use std::{
  collections::BTreeSet,
  thread,
  time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(feature = "reqwest")]
use lightercurl::ReqwestHttpClient;
#[cfg(feature = "tokio-tungstenite")]
use lightercurl::TokioTungsteniteWsClient;
use lightercurl::{
  TungsteniteWsClient, UreqHttpClient, WsClientOptions,
  proto::{
    EndpointOptions, Environment, SignedTx,
    http::{
      account::{
        GetAccount, GetAccountActiveOrders, GetAccountInactiveOrders, GetAccountLimits,
        GetAccountMetadata, GetApiKeys, GetNextNonce,
      },
      binary_options::{GetEvents, GetOperatorMarkets, GetUpDownCandles},
      fee_credits::GetLeaseOptions,
      guilds::{
        GetGuild, GetGuildByReferralCode, GetGuildDuel, GetGuildDuelList, GetGuildDuelMetrics,
        GetGuildLeaderboard, GetGuildList,
      },
      info::{
        GetExchangeMetrics, GetExecuteStats, GetPartnerStats, GetPartnerStatsV2,
        GetPriceOracleInfo, GetTokenList,
      },
      market::{
        GetAggregatedTrades, GetAssetDetails, GetExchangeStats, GetFundingRates,
        GetMarketPriceCharts, GetOrderBookDetails, GetOrderBookOrders, GetOrderBooks,
        GetRecentTrades,
      },
      system::{
        GetAnnouncements, GetContractAddress, GetFeeTiers, GetLayer1BasicInfo, GetStatus,
        GetSystemConfig, GetWithdrawalDelay,
      },
      tx::{GetTx, SendTx},
    },
    ws::WsEvent,
  },
  transport::HttpClientOptions,
  types::{
    enums::{
      ExchangeMetricKind, ExchangeMetricPeriod, ExecuteStatsPeriod, GuildDuelListStatus,
      MarketStatus, MarketType, PartnerStatsPeriod, TxType, UpDownCandleResolution,
    },
    ids::{AccountIndex, ApiKeyIndex, MarketId},
    ws::Subscription,
  },
};

fn target_environment() -> Environment {
  match std::env::var("LIGHTERCURL_LIVE_ENV")
    .unwrap_or_else(|_| String::from("testnet"))
    .to_ascii_lowercase()
    .as_str()
  {
    "mainnet" => Environment::LIGHTER_MAINNET,
    "testnet" => Environment::LIGHTER_TESTNET,
    other => panic!("unsupported LIGHTERCURL_LIVE_ENV={other:?}; expected `testnet` or `mainnet`"),
  }
}

fn live_http_client(env: Environment) -> UreqHttpClient {
  let http_opts = HttpClientOptions::new()
    .with_connect_timeout(Duration::from_secs(10))
    .with_timeout(Duration::from_secs(20));
  UreqHttpClient::from_options(&EndpointOptions::official(env), &http_opts)
    .expect("official Lighter endpoint options are valid")
}

fn pick_active_perp_market(client: &UreqHttpClient) -> MarketId {
  let books = client
    .execute(&GetOrderBooks::all())
    .expect("GET /api/v1/orderBooks failed")
    .into_body();
  assert!(books.code().is_ok(), "orderBooks code != OK");
  assert!(!books.order_books().is_empty(), "orderBooks list is empty");
  books
    .order_books()
    .iter()
    .find(|b| b.status() == MarketStatus::Active && b.market_type() == MarketType::Perp)
    .or_else(|| books.order_books().first())
    .expect("at least one market")
    .market_id()
}

fn pace() {
  thread::sleep(Duration::from_millis(120));
}

#[test]
#[ignore = "hits live Lighter REST API; run via live-public.yml"]
fn tier0_public_rest_strict_serde() {
  let env = target_environment();
  let client = live_http_client(env);

  let status_resp = client.execute(&GetStatus).expect("GET / failed");
  assert_eq!(status_resp.status().as_u16(), 200);
  assert_eq!(status_resp.into_body().status(), 200);
  pace();

  let contract = client
    .execute(&GetContractAddress)
    .expect("GET /info failed")
    .into_body();
  assert!(!contract.contract_address().is_zero());
  pace();

  let sys_cfg = client
    .execute(&GetSystemConfig)
    .expect("GET /api/v1/systemConfig failed")
    .into_body();
  assert!(sys_cfg.code().is_ok());
  pace();

  let l1 = client
    .execute(&GetLayer1BasicInfo)
    .expect("GET /api/v1/layer1BasicInfo failed")
    .into_body();
  assert!(l1.code().is_ok());
  pace();

  let delay = client
    .execute(&GetWithdrawalDelay)
    .expect("GET /api/v1/withdrawalDelay failed")
    .into_body();
  assert!(delay.seconds() >= 0);
  pace();

  let ann = client
    .execute(&GetAnnouncements)
    .expect("GET /api/v1/announcement failed")
    .into_body();
  assert!(ann.code().is_ok());
  pace();

  let tiers = client
    .execute(&GetFeeTiers)
    .expect("GET /api/v1/feeTiers failed")
    .into_body();
  assert!(!tiers.user_tiers().is_empty());
  pace();

  let market_id = pick_active_perp_market(&client);
  pace();

  let details = client
    .execute(&GetOrderBookDetails::all())
    .expect("GET /api/v1/orderBookDetails failed")
    .into_body();
  assert!(details.code().is_ok());
  pace();

  let orders = client
    .execute(&GetOrderBookOrders::new(market_id, 10))
    .expect("GET /api/v1/orderBookOrders failed")
    .into_body();
  assert!(orders.code().is_ok());
  pace();

  let recent = client
    .execute(&GetRecentTrades::new(market_id, 5))
    .expect("GET /api/v1/recentTrades failed")
    .into_body();
  assert!(recent.code().is_ok());
  pace();

  let fr = client
    .execute(&GetFundingRates)
    .expect("GET /api/v1/funding-rates failed")
    .into_body();
  assert!(fr.code().is_ok());
  pace();

  let stats = client
    .execute(&GetExchangeStats)
    .expect("GET /api/v1/exchangeStats failed")
    .into_body();
  assert!(stats.code().is_ok());
  pace();

  let assets = client
    .execute(&GetAssetDetails::all())
    .expect("GET /api/v1/assetDetails failed")
    .into_body();
  assert!(assets.code().is_ok());
  pace();

  let meta = client
    .execute(&GetAccountMetadata::by_index(AccountIndex::LLP))
    .expect("GET /api/v1/accountMetadata failed")
    .into_body();
  assert!(meta.code().is_ok());
  pace();

  let charts = client
    .execute(&GetMarketPriceCharts::all().with_market_ids(vec![market_id]))
    .expect("GET /api/v1/marketPriceCharts failed")
    .into_body();
  assert!(charts.code().is_ok());
  pace();

  let agg = client
    .execute(&GetAggregatedTrades::new(AccountIndex::LLP).with_limit(3))
    .expect("GET /api/v1/aggregatedTrades failed")
    .into_body();
  assert!(agg.code().is_ok());
  pace();

  let lease_opts = client
    .execute(&GetLeaseOptions)
    .expect("GET /api/v1/leaseOptions failed")
    .into_body();
  assert!(lease_opts.code().is_ok());
  pace();

  let metrics = client
    .execute(&GetExchangeMetrics::new(
      ExchangeMetricPeriod::Week,
      ExchangeMetricKind::Volume,
    ))
    .expect("GET /api/v1/exchangeMetrics failed")
    .into_body();
  assert!(metrics.code().is_ok());
  pace();

  let exec_stats = client
    .execute(&GetExecuteStats::new(ExecuteStatsPeriod::Day))
    .expect("GET /api/v1/executeStats failed")
    .into_body();
  assert_eq!(exec_stats.period(), ExecuteStatsPeriod::Day);
  pace();

  let pstats = client
    .execute(&GetPartnerStats::new(AccountIndex::new(0)).with_period("7d"))
    .expect("GET /api/v1/partnerStats failed")
    .into_body();
  assert!(pstats.code().is_ok());
  pace();

  let pstats_v2 = client
    .execute(
      &GetPartnerStatsV2::new(vec![AccountIndex::new(0), AccountIndex::LLP])
        .with_period(PartnerStatsPeriod::SevenDays),
    )
    .expect("GET /api/v2/partnerStats failed")
    .into_body();
  assert!(pstats_v2.code().is_ok());
  assert_eq!(pstats_v2.accounts().len(), 2);
  pace();

  let oracle = client
    .execute(&GetPriceOracleInfo::all())
    .expect("GET /api/v1/priceOracleInfo failed")
    .into_body();
  assert!(oracle.code().is_ok());
  pace();

  let events = client
    .execute(&GetEvents::new().with_limit(2))
    .expect("GET /api/v1/events failed")
    .into_body();
  assert!(events.code().is_ok());
  if let Some(op_idx) = events
    .events()
    .iter()
    .flat_map(|ev| ev.order_books().iter())
    .map(|ob| ob.operator_account_index())
    .next()
  {
    pace();
    let op_mkts = client
      .execute(&GetOperatorMarkets::new(op_idx).with_limit(5))
      .expect("GET /api/v1/operatorMarkets failed")
      .into_body();
    assert!(op_mkts.code().is_ok());
  }
  pace();

  let now_sec = i64::try_from(
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("system clock after UNIX_EPOCH")
      .as_secs(),
  )
  .expect("unix seconds fit in i64");
  let ud_candles = client
    .execute(
      &GetUpDownCandles::new("btc", "5m", now_sec - 3600, now_sec)
        .with_resolution(UpDownCandleResolution::ThirtySeconds)
        .with_limit(5),
    )
    .expect("GET /api/v1/upDownCandles failed")
    .into_body();
  assert!(ud_candles.code().is_ok());
  pace();

  let duel_metrics = client
    .execute(&GetGuildDuelMetrics)
    .expect("GET /api/v1/guild/duel/metrics failed")
    .into_body();
  assert!(duel_metrics.code().is_ok());
  pace();

  let guild_list = client
    .execute(&GetGuildList::new().with_limit(3))
    .expect("GET /api/v1/guild/list failed")
    .into_body();
  assert!(guild_list.code().is_ok());
  if let Some(first_guild) = guild_list.guilds().first() {
    pace();
    let guild = client
      .execute(&GetGuild::new(first_guild.guild_id()).with_include_positions(true))
      .expect("GET /api/v1/guild failed")
      .into_body();
    assert!(guild.code().is_ok());
  }
  pace();

  let guild_by_ref = client
    .execute(&GetGuildByReferralCode::new("NONEXISTENT_TEST_CODE"))
    .expect("GET /api/v1/guild/byReferralCode failed")
    .into_body();
  assert!(guild_by_ref.code().is_ok());
  pace();

  let open_duels = client
    .execute(
      &GetGuildDuelList::new()
        .with_status(GuildDuelListStatus::Open)
        .with_limit(3),
    )
    .expect("GET /api/v1/guild/duel/list failed")
    .into_body();
  assert!(open_duels.code().is_ok());
  if let Some(first_duel) = open_duels.duels().first() {
    pace();
    let duel = client
      .execute(&GetGuildDuel::new(first_duel.duel_id()))
      .expect("GET /api/v1/guild/duel failed")
      .into_body();
    assert!(duel.code().is_ok());
  }

  if env == Environment::LIGHTER_MAINNET {
    pace();
    let token_list = client
      .execute(&GetTokenList)
      .expect("GET /api/v1/tokenlist failed")
      .into_body();
    assert!(token_list.code().is_ok());
    assert!(!token_list.tokens().is_empty());
    pace();

    let guild_lb = client
      .execute(&GetGuildLeaderboard::new().with_limit(3))
      .expect("GET /api/v1/guild/leaderboard failed")
      .into_body();
    assert!(guild_lb.code().is_ok());
  }
}

#[cfg(feature = "reqwest")]
#[tokio::test]
#[ignore = "hits live Lighter REST API via reqwest; run via live-public.yml"]
async fn tier0_public_rest_strict_serde_async() {
  let env = target_environment();
  let http_opts = HttpClientOptions::new()
    .with_connect_timeout(Duration::from_secs(10))
    .with_timeout(Duration::from_secs(20));
  let client = ReqwestHttpClient::from_options(&EndpointOptions::official(env), &http_opts)
    .expect("official Lighter endpoint options are valid");

  let status_resp = client
    .execute(&GetStatus)
    .await
    .expect("async GET / failed");
  assert_eq!(status_resp.status().as_u16(), 200);
  assert_eq!(status_resp.into_body().status(), 200);
}

#[cfg(feature = "tokio-tungstenite")]
#[tokio::test]
#[ignore = "hits live Lighter WebSocket API via tokio-tungstenite; run via live-public.yml"]
async fn tier0_public_ws_async_connect_strict_serde() {
  let env = target_environment();
  let ws_opts = WsClientOptions::official(env);
  let mut ws = TokioTungsteniteWsClient::connect_default(&ws_opts)
    .await
    .expect("async WS connect failed");

  let connected = tokio::time::timeout(Duration::from_secs(10), ws.next_event())
    .await
    .expect("timed out waiting for async connected greeting")
    .expect("async read connected frame failed");
  assert!(
    connected.is_connected(),
    "expected WsEvent::Connected, got {connected:?}"
  );

  ws.close().await.expect("async WS close failed");
}

#[test]
#[ignore = "hits live Lighter WebSocket API; run via live-public.yml"]
fn tier0_public_ws_subscribe_and_unsubscribe_strict_serde() {
  let env = target_environment();
  let http = live_http_client(env);
  let market_id = pick_active_perp_market(&http);

  let ws_opts = WsClientOptions::official(env);
  let mut ws = TungsteniteWsClient::connect_default(&ws_opts).expect("WS connect failed");

  // 1. Expect initial server `connected` greeting.
  let connected = ws
    .next_event(Some(Duration::from_secs(10)))
    .expect("read connected frame failed")
    .expect("timed out waiting for connected greeting");
  assert!(
    connected.is_connected(),
    "expected WsEvent::Connected, got {connected:?}"
  );

  // 2. Subscribe to public order_book, market_stats, and height channels.
  let ob_sub = Subscription::OrderBook(market_id);
  let ms_sub = Subscription::MarketStats(market_id);
  let height_sub = Subscription::Height;
  assert!(ws.subscribe(ob_sub.clone(), None).expect("subscribe ob"));
  assert!(ws.subscribe(ms_sub.clone(), None).expect("subscribe ms"));
  assert!(
    ws.subscribe(height_sub.clone(), None)
      .expect("subscribe height")
  );

  let mut confirmed = BTreeSet::new();
  let deadline = Instant::now() + Duration::from_secs(25);
  while confirmed.len() < 3 && Instant::now() < deadline {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_secs(5)))
      .expect("WS decode failed while awaiting public snapshots")
    {
      match ev {
        WsEvent::Subscribed(sub) => {
          confirmed.insert(sub.channel_name());
        }
        WsEvent::ProtocolError(err) => {
          panic!("unexpected WS protocol error during public subscribe: {err:?}");
        }
        _ => {}
      }
    }
  }
  assert!(
    confirmed.contains(&ob_sub.channel_name()),
    "did not receive subscribed/order_book snapshot; confirmed={confirmed:?}"
  );
  assert!(
    confirmed.contains(&ms_sub.channel_name()),
    "did not receive subscribed/market_stats snapshot; confirmed={confirmed:?}"
  );
  assert!(
    confirmed.contains(&height_sub.channel_name()),
    "did not receive subscribed/height snapshot; confirmed={confirmed:?}"
  );

  // 3. Unsubscribe order_book and drain server `{"type":"unsubscribed","channel":...}` ack
  //    (regression guard for issue #7: must decode cleanly and never duplicate WsEvent::Unsubscribed).
  //    Queued messages from other subscribed channels (e.g. `subscribed/height` or `market_stats`)
  //    may arrive before the local `WsEvent::Unsubscribed`, so drain the full window and assert
  //    exactly one `WsEvent::Unsubscribed(ob_sub)` with zero protocol errors.
  assert!(ws.unsubscribe(&ob_sub).expect("unsubscribe ob"));
  let mut unsub_count = 0usize;
  let drain_until = Instant::now() + Duration::from_secs(3);
  while Instant::now() < drain_until {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_millis(500)))
      .expect("WS decode failed while draining server unsubscribed ack")
    {
      match ev {
        WsEvent::Unsubscribed(sub) => {
          assert_eq!(sub, ob_sub, "unexpected unsubscribed channel: {sub:?}");
          unsub_count += 1;
        }
        WsEvent::ProtocolError(err) => {
          panic!("unexpected WS protocol error after unsubscribe: {err:?}");
        }
        _ => {}
      }
    }
  }
  assert_eq!(
    unsub_count, 1,
    "expected exactly one local WsEvent::Unsubscribed and zero duplicates from server ack"
  );

  // 4. Re-subscribe order_book and verify a fresh snapshot arrives cleanly.
  assert!(ws.subscribe(ob_sub.clone(), None).expect("resubscribe ob"));
  let resub_deadline = Instant::now() + Duration::from_secs(15);
  let mut resub_confirmed = false;
  while Instant::now() < resub_deadline {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_secs(3)))
      .expect("WS decode failed after resubscribe")
    {
      if matches!(ev, WsEvent::Subscribed(ref s) if *s == ob_sub) {
        resub_confirmed = true;
        break;
      }
      if let WsEvent::ProtocolError(err) = ev {
        panic!("unexpected WS protocol error after resubscribe: {err:?}");
      }
    }
  }
  assert!(
    resub_confirmed,
    "did not receive snapshot after resubscribe"
  );

  ws.close().expect("WS close failed");
}

#[test]
#[ignore = "hits authenticated Lighter Testnet endpoints; run via testnet-live.yml"]
fn tier1_testnet_private_read_strict_serde() {
  let account_index = AccountIndex::new(
    std::env::var("LIGHTERCURL_TESTNET_ACCOUNT_INDEX")
      .expect("LIGHTERCURL_TESTNET_ACCOUNT_INDEX must be set")
      .parse::<i64>()
      .expect("valid i64 account index"),
  );
  let api_key_index = ApiKeyIndex::try_new(
    std::env::var("LIGHTERCURL_TESTNET_API_KEY_INDEX")
      .unwrap_or_else(|_| String::from("4"))
      .parse::<u8>()
      .expect("valid u8 api key index"),
  )
  .expect("api key index in 0..=254");
  let auth_token = std::env::var("LIGHTERCURL_TESTNET_AUTH_TOKEN")
    .expect("LIGHTERCURL_TESTNET_AUTH_TOKEN must be set");

  let client = live_http_client(Environment::LIGHTER_TESTNET);
  let market_id = pick_active_perp_market(&client);
  pace();

  let acc = client
    .execute(&GetAccount::by_index(account_index))
    .expect("GET /api/v1/account failed")
    .into_body();
  assert!(acc.code().is_ok());
  pace();

  let keys = client
    .execute(&GetApiKeys::all(account_index))
    .expect("GET /api/v1/apikeys failed")
    .into_body();
  assert!(keys.code().is_ok());
  pace();

  let nonce = client
    .execute(&GetNextNonce::new(account_index, api_key_index))
    .expect("GET /api/v1/nextNonce failed")
    .into_body();
  assert!(nonce.code().is_ok());
  pace();

  // Regression guard for issue #8 (`bo_maker_fee_rate` under `strict-serde`).
  let limits = client
    .execute(&GetAccountLimits::new(account_index, auth_token.clone()))
    .expect("GET /api/v1/accountLimits failed under strict-serde")
    .into_body();
  assert!(limits.code().is_ok());
  pace();

  let active = client
    .execute(&GetAccountActiveOrders::new(
      account_index,
      market_id,
      auth_token.clone(),
    ))
    .expect("GET /api/v1/accountActiveOrders failed")
    .into_body();
  assert!(active.code().is_ok());
  pace();

  let inactive = client
    .execute(&GetAccountInactiveOrders::new(
      account_index,
      5,
      auth_token.clone(),
    ))
    .expect("GET /api/v1/accountInactiveOrders failed")
    .into_body();
  assert!(inactive.code().is_ok());

  // Private WS subscribe + unsubscribe lifecycle under strict-serde.
  let mut ws =
    TungsteniteWsClient::connect_default(&WsClientOptions::testnet()).expect("WS connect failed");
  let connected = ws
    .next_event(Some(Duration::from_secs(10)))
    .expect("read connected")
    .expect("connected timeout");
  assert!(connected.is_connected());

  let priv_subs = [
    Subscription::AccountAll(account_index),
    Subscription::UserStats(account_index),
    Subscription::AccountAllOrders(account_index),
  ];
  for sub in &priv_subs {
    let auth = sub.requires_auth().then(|| auth_token.clone());
    ws.subscribe(sub.clone(), auth)
      .expect("private subscribe failed");
  }

  let mut confirmed = BTreeSet::new();
  let deadline = Instant::now() + Duration::from_secs(25);
  while confirmed.len() < priv_subs.len() && Instant::now() < deadline {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_secs(5)))
      .expect("private WS decode failed")
    {
      match ev {
        WsEvent::Subscribed(sub) => {
          confirmed.insert(sub.channel_name());
        }
        WsEvent::ProtocolError(err) => {
          panic!("unexpected private WS protocol error: {err:?}");
        }
        _ => {}
      }
    }
  }
  assert_eq!(
    confirmed.len(),
    priv_subs.len(),
    "missing private WS snapshots; confirmed={confirmed:?}"
  );

  for sub in &priv_subs {
    assert!(ws.unsubscribe(sub).expect("private unsubscribe failed"));
  }
  let mut local_unsub_count = 0usize;
  let drain_until = Instant::now() + Duration::from_secs(3);
  while Instant::now() < drain_until {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_millis(500)))
      .expect("private WS decode failed while draining unsubscribed acks")
    {
      if ev.is_unsubscribed() {
        local_unsub_count += 1;
      }
      if let WsEvent::ProtocolError(err) = ev {
        panic!("unexpected private WS protocol error after unsubscribe: {err:?}");
      }
    }
  }
  assert_eq!(
    local_unsub_count,
    priv_subs.len(),
    "expected exactly one local WsEvent::Unsubscribed per channel"
  );
  ws.close().expect("WS close failed");
}

#[test]
#[ignore = "submits signed zero-side-effect cancel-all txs on Lighter Testnet; run via testnet-live.yml"]
fn tier2_testnet_ws_sendtx_cancel_all_roundtrip() {
  let account_index = AccountIndex::new(
    std::env::var("LIGHTERCURL_TESTNET_ACCOUNT_INDEX")
      .expect("LIGHTERCURL_TESTNET_ACCOUNT_INDEX must be set")
      .parse::<i64>()
      .expect("valid i64 account index"),
  );
  let api_key_index = ApiKeyIndex::try_new(
    std::env::var("LIGHTERCURL_TESTNET_API_KEY_INDEX")
      .unwrap_or_else(|_| String::from("4"))
      .parse::<u8>()
      .expect("valid u8 api key index"),
  )
  .expect("api key index in 0..=254");
  let ws_tx_type = TxType::from_code(
    std::env::var("LIGHTERCURL_TESTNET_WS_TX_TYPE")
      .expect("LIGHTERCURL_TESTNET_WS_TX_TYPE must be set")
      .parse::<u8>()
      .expect("valid u8 tx type"),
  );
  let ws_tx_info = std::env::var("LIGHTERCURL_TESTNET_WS_TX_INFO")
    .expect("LIGHTERCURL_TESTNET_WS_TX_INFO must be set");

  let http = live_http_client(Environment::LIGHTER_TESTNET);
  let nonce_before = http
    .execute(&GetNextNonce::new(account_index, api_key_index))
    .expect("GET /api/v1/nextNonce before sendtx")
    .into_body()
    .nonce()
    .get();

  // Regression guard for issue #6: WS `jsonapi/sendtx` must encode `tx_info` as a JSON object
  // and decode the sequencer acceptance response with correlation `id` and `tx_hash`.
  let mut ws =
    TungsteniteWsClient::connect_default(&WsClientOptions::testnet()).expect("WS connect failed");
  let connected = ws
    .next_event(Some(Duration::from_secs(10)))
    .expect("read connected")
    .expect("connected timeout");
  assert!(connected.is_connected());

  let ws_req = SignedTx::new(ws_tx_type, ws_tx_info)
    .with_price_protection(true)
    .into_ws_request(Some("ci-ws-sendtx-1".into()));
  ws.send_tx(ws_req).expect("send_tx over WS failed");

  let ack_deadline = Instant::now() + Duration::from_secs(15);
  let mut send_ack = None;
  while Instant::now() < ack_deadline {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_secs(3)))
      .expect("WS decode failed waiting for jsonapi/sendtx response")
    {
      match ev {
        WsEvent::SendTxResponse(resp) => {
          send_ack = Some(resp);
          break;
        }
        WsEvent::ProtocolError(err) => {
          panic!("WS jsonapi/sendtx rejected by server: {err:?}");
        }
        _ => {}
      }
    }
  }
  let ack = send_ack.expect("timed out waiting for WsEvent::SendTxResponse");
  assert_eq!(ack.id(), Some("ci-ws-sendtx-1"));
  assert!(ack.code().is_ok(), "unexpected sendtx code: {ack:?}");
  assert!(!ack.tx_hash().is_empty(), "empty tx_hash in sendtx ack");
  ws.close().expect("WS close failed");

  // Verify the transaction is indexed via REST `GET /api/v1/tx` and nonce advanced.
  let mut tx_seen = false;
  for _ in 0..10 {
    thread::sleep(Duration::from_secs(1));
    if let Ok(tx) = http.execute(&GetTx::by_hash(ack.tx_hash().to_owned())) {
      assert_eq!(tx.into_body().hash(), ack.tx_hash());
      tx_seen = true;
      break;
    }
  }
  assert!(
    tx_seen,
    "submitted WS tx_hash={} not observed via GET /api/v1/tx",
    ack.tx_hash()
  );

  // Optional REST `POST /api/v1/sendTx` verification with the next consecutive nonce.
  if let (Ok(rest_type_raw), Ok(rest_tx_info)) = (
    std::env::var("LIGHTERCURL_TESTNET_REST_TX_TYPE"),
    std::env::var("LIGHTERCURL_TESTNET_REST_TX_INFO"),
  ) && !rest_tx_info.is_empty()
  {
    let rest_tx_type = TxType::from_code(rest_type_raw.parse::<u8>().expect("valid u8 tx type"));
    let rest_signed = SignedTx::new(rest_tx_type, rest_tx_info).with_price_protection(true);
    let resp = http
      .execute(&SendTx::from(rest_signed))
      .expect("REST POST /api/v1/sendTx failed")
      .into_body();
    assert!(resp.code().is_ok(), "unexpected REST sendTx code: {resp:?}");
    assert!(!resp.tx_hash().is_empty());
  }

  let nonce_after = http
    .execute(&GetNextNonce::new(account_index, api_key_index))
    .expect("GET /api/v1/nextNonce after sendtx")
    .into_body()
    .nonce()
    .get();
  assert!(
    nonce_after > nonce_before,
    "expected nextNonce to advance past {nonce_before}, got {nonce_after}"
  );
}
