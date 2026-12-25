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
  HttpClientError, TungsteniteWsClient, UreqHttpClient, WsClientOptions,
  proto::{
    DecodeError, EndpointOptions, Environment, SignedTx,
    http::{
      account::{
        GetAccount, GetAccountActiveOrders, GetAccountInactiveOrders, GetAccountLimits,
        GetAccountMetadata, GetAccountOrderFills, GetAccountOrders, GetAccountPnL,
        GetAccountsByL1Address, GetApiKeys, GetApiTokens, GetExport, GetHistoricalTradesExport,
        GetL1Metadata, GetLiquidations, GetMakerOnlyApiKeys, GetNextNonce, GetPnlLeaderboard,
        GetPositionFunding, GetPublicPoolsMetadata,
      },
      binary_options::{GetBoPnL, GetEvents, GetOperatorMarkets, GetUpDownCandles},
      explorer::{
        GetExplorerAccountAssets, GetExplorerAccountLogs, GetExplorerAccountPositions,
        GetExplorerBatch, GetExplorerBatches, GetExplorerBlock, GetExplorerBlocks, GetExplorerLog,
        GetExplorerMarketLogs, GetExplorerMarkets, GetExplorerTotal, GetExplorerTxStats,
        SearchExplorer,
      },
      fee_credits::{GetLeaseOptions, GetLeases},
      guilds::{
        GetGuild, GetGuildByReferralCode, GetGuildDuel, GetGuildDuelList, GetGuildDuelMetrics,
        GetGuildLeaderboard, GetGuildList, GetGuildMembership, GetMyGuildDuel, GetMyGuildDuels,
      },
      info::{
        GetExchangeMetrics, GetExecuteStats, GetPartnerStats, GetPartnerStatsV2,
        GetPriceOracleInfo, GetSyntheticSpotInfo, GetTokenList,
      },
      market::{
        GetAggregatedTrades, GetAssetDetails, GetCandles, GetExchangeStats, GetFundingRates,
        GetFundings, GetMarkPriceCandles, GetMarketPriceCharts, GetOrderBookDetails,
        GetOrderBookOrders, GetOrderBooks, GetRecentTrades, GetTrades, TradeSortBy,
      },
      notifications::GetNotificationHistory,
      points::{GetLeaderboard, GetLivePointsTotal},
      referral::{GetReferralCode, GetReferralPoints, GetReferralStats, GetUserReferrals},
      rfq::{GetRfq, ListRfqs},
      system::{
        GetAnnouncements, GetContractAddress, GetCurrentHeight, GetFeeTiers, GetLayer1BasicInfo,
        GetStatus, GetSystemConfig, GetTransferFeeInfo, GetWithdrawalDelay,
      },
      tx::{
        GetAccountTxs, GetBridgeSupportedNetworks, GetDepositHistory, GetFastBridgeInfo,
        GetFastWithdrawalInfo, GetLatestDeposit, GetTransferHistory, GetTx, GetTxFromL1TxHash,
        GetWithdrawHistory, SendTx,
      },
    },
    ws::WsEvent,
  },
  transport::HttpClientOptions,
  types::{
    enums::{
      CandleResolution, ErrorCode, ExchangeMetricKind, ExchangeMetricPeriod, ExecuteStatsPeriod,
      ExplorerStatsPeriod, ExportRecordType, GuildDuelListStatus, MarketStatus, MarketType,
      PartnerStatsPeriod, PointsLeaderboardType, TokenAssetType, TokenMarketKind, TxType,
      UpDownCandleResolution,
    },
    ids::{AccountIndex, ApiKeyIndex, MarketId},
    ws::Subscription,
  },
};

const ZERO_API_KEY_INDEX: ApiKeyIndex = ApiKeyIndex::new(0);
const ZERO_L1_TX_HASH: &str = "0x0000000000000000000000000000000000000000000000000000000000000000";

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

fn pick_active_perp_market_with_symbol(client: &UreqHttpClient) -> (MarketId, String) {
  let books = client
    .execute(&GetOrderBooks::all())
    .expect("GET /api/v1/orderBooks failed")
    .into_body();
  assert!(books.code().is_ok(), "orderBooks code != OK");
  assert!(!books.order_books().is_empty(), "orderBooks list is empty");
  let book = books
    .order_books()
    .iter()
    .find(|b| b.status() == MarketStatus::Active && b.market_type() == MarketType::Perp)
    .or_else(|| books.order_books().first())
    .expect("at least one market");
  (book.market_id(), book.symbol().to_owned())
}

fn pick_active_perp_market(client: &UreqHttpClient) -> MarketId {
  pick_active_perp_market_with_symbol(client).0
}

fn now_unix_sec() -> i64 {
  i64::try_from(
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("system clock after UNIX_EPOCH")
      .as_secs(),
  )
  .expect("unix seconds fit in i64")
}

fn yesterday_utc_date(now_sec: i64) -> String {
  let days = (now_sec - 86_400).div_euclid(86_400);
  // Civil date from Unix epoch days (Howard Hinnant's algorithm).
  let z = days + 719_468;
  let era = z.div_euclid(146_097);
  let doe = z - era * 146_097;
  let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
  let mut y = yoe + era * 400;
  let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
  let mp = (5 * doy + 2) / 153;
  let d = doy - (153 * mp + 2) / 5 + 1;
  let m = if mp < 10 { mp + 3 } else { mp - 9 };
  if m <= 2 {
    y += 1;
  }
  format!("{y:04}-{m:02}-{d:02}")
}

fn api_error_code<E>(err: &HttpClientError<E>) -> Option<ErrorCode> {
  match err {
    HttpClientError::Decode(failed) => match failed.error() {
      DecodeError::Api(api) => Some(api.code()),
      _ => None,
    },
    _ => None,
  }
}

/// Unwraps `Ok(val)` or accepts only explicitly listed Lighter JSON `ErrorCode` values.
///
/// Transport errors, HTML/WAF blocks, and JSON / `strict-serde` decoding errors always panic.
fn assert_ok_or_api_codes<T, E: std::fmt::Debug>(
  label: &str,
  result: Result<T, HttpClientError<E>>,
  allowed: &[ErrorCode],
) -> Option<T> {
  match result {
    Ok(val) => Some(val),
    Err(err) => {
      if let Some(code) = api_error_code(&err)
        && allowed.contains(&code)
      {
        return None;
      }
      panic!("{label} failed unexpectedly: {err:?}");
    }
  }
}

/// Pacing between Lighter REST requests (keeps ~52 requests well under the 60 req/min / 24,000
/// effective-weight-per-minute Standard unauthenticated budget).
fn pace() {
  thread::sleep(Duration::from_millis(200));
}

/// Pacing between Lighter Explorer requests (13 operations totaling 23 weight; Testnet Explorer
/// enforces a tighter IP rate limit on `/api/search` under bursts).
fn pace_explorer() {
  thread::sleep(Duration::from_secs(1));
}

/// Exercises all 13 public Explorer API operations using identifiers derived from live answers,
/// returning `(discovered_log_hash, discovered_l1_commit_tx_hash)` for downstream REST lookups.
fn tier0_explorer_reads(
  client: &UreqHttpClient,
  account_index: AccountIndex,
  perp_symbol: &str,
  fallback_tx_hash: Option<&str>,
) -> (String, Option<String>) {
  let exp_blocks = client
    .execute(&GetExplorerBlocks::default().with_limit(5))
    .expect("Explorer GET /blocks failed")
    .into_body();
  assert!(!exp_blocks.is_empty(), "Explorer /blocks returned empty");
  let block_height = exp_blocks[0].block_height();
  pace_explorer();

  let exp_block = client
    .execute(&GetExplorerBlock::new(block_height))
    .expect("Explorer GET /blocks/{blockId} failed")
    .into_body();
  assert_eq!(exp_block.block_number(), block_height);
  pace_explorer();

  let exp_batches = client
    .execute(&GetExplorerBatches::default().with_limit(5))
    .expect("Explorer GET /batches failed")
    .into_body();
  assert!(!exp_batches.is_empty(), "Explorer /batches returned empty");
  let batch_number = exp_batches[0].batch_number();
  let l1_commit_tx = exp_batches
    .iter()
    .filter_map(|b| b.batch_details().and_then(|d| d.commit_tx_hash()))
    .next()
    .map(str::to_owned);
  pace_explorer();

  let exp_batch = client
    .execute(&GetExplorerBatch::new(batch_number))
    .expect("Explorer GET /batches/{batchId} failed")
    .into_body();
  assert_eq!(exp_batch.batch_number(), batch_number);
  pace_explorer();

  let exp_markets = client
    .execute(&GetExplorerMarkets)
    .expect("Explorer GET /markets failed")
    .into_body();
  assert!(!exp_markets.is_empty(), "Explorer /markets returned empty");
  pace_explorer();

  let exp_total = client
    .execute(&GetExplorerTotal)
    .expect("Explorer GET /total failed")
    .into_body();
  assert!(exp_total.blocks() > 0, "Explorer /total blocks <= 0");
  pace_explorer();

  let account_param = account_index.to_string();
  let exp_acc_logs = client
    .execute(&GetExplorerAccountLogs::new(account_param.clone()).with_limit(5))
    .expect("Explorer GET /accounts/{param}/logs failed")
    .into_body();
  pace_explorer();

  let _exp_acc_assets = client
    .execute(&GetExplorerAccountAssets::new(account_param.clone()))
    .expect("Explorer GET /accounts/{param}/assets failed")
    .into_body();
  pace_explorer();

  let _exp_acc_positions = client
    .execute(&GetExplorerAccountPositions::new(account_param))
    .expect("Explorer GET /accounts/{param}/positions failed")
    .into_body();
  pace_explorer();

  let exp_mkt_logs = client
    .execute(&GetExplorerMarketLogs::new(perp_symbol.to_owned()).with_limit(5))
    .expect("Explorer GET /markets/{symbol}/logs failed")
    .into_body();
  pace_explorer();

  let log_hash = exp_acc_logs
    .first()
    .map(|l| l.hash().to_owned())
    .or_else(|| exp_mkt_logs.first().map(|l| l.hash().to_owned()))
    .or_else(|| fallback_tx_hash.map(str::to_owned))
    .expect("expected at least one live Explorer or trade tx hash");

  let exp_log = client
    .execute(&GetExplorerLog::new(log_hash.clone()))
    .expect("Explorer GET /logs/{hash} failed")
    .into_body();
  assert_eq!(exp_log.hash(), log_hash.as_str());
  pace_explorer();

  let exp_search = client
    .execute(&SearchExplorer::new(block_height.to_string()))
    .expect("Explorer GET /search failed")
    .into_body();
  assert!(!exp_search.is_empty(), "Explorer /search returned empty");
  pace_explorer();

  let exp_tx_stats = client
    .execute(&GetExplorerTxStats::new(ExplorerStatsPeriod::OneHour))
    .expect("Explorer GET /stats/tx failed")
    .into_body();
  assert!(
    !exp_tx_stats.data().chart().types().is_empty(),
    "Explorer /stats/tx chart types empty"
  );

  (log_hash, l1_commit_tx)
}

#[test]
#[ignore = "hits live Lighter REST API; run via live-public.yml"]
fn tier0_public_rest_strict_serde() {
  // NOTE: `GetFaucet` (`GET /api/v1/faucet`) is intentionally NEVER called here: despite using
  // HTTP GET, it mutates testnet state by creating accounts and dispensing test funds.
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

  // `GET /api/v1/currentHeight` is served on Testnet (`HTTP 200 {"code":200,"height":...}`),
  // whereas Mainnet CloudFront blocks this path (`HTTP 403 Forbidden`,
  // `X-Cache: Error from cloudfront`, HTML "Request blocked").
  if env == Environment::LIGHTER_TESTNET {
    let height = client
      .execute(&GetCurrentHeight)
      .expect("GET /api/v1/currentHeight failed")
      .into_body();
    assert!(height.code().is_ok());
    assert!(height.height().get() > 0);
    pace();
  }

  let (market_id, market_symbol) = pick_active_perp_market_with_symbol(&client);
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
  let recent_account = recent
    .trades()
    .first()
    .map(|t| t.ask_account_id())
    .unwrap_or(AccountIndex::LLP);
  let recent_tx_hash = recent.trades().first().map(|t| t.tx_hash().to_owned());
  pace();

  // `GET /api/v1/trades` works without an auth token on both Mainnet and Testnet for market
  // history; its authenticated account-filtered path is also covered in Tier 1.
  let trades = client
    .execute(&GetTrades::new(TradeSortBy::Timestamp, 5).with_market_id(market_id))
    .expect("GET /api/v1/trades failed")
    .into_body();
  assert!(trades.code().is_ok());
  pace();

  let now_sec = now_unix_sec();
  let now_ms = now_sec * 1_000;
  let candles = client
    .execute(&GetCandles::new(
      market_id,
      CandleResolution::OneHour,
      now_ms - 86_400_000,
      now_ms,
      5,
    ))
    .expect("GET /api/v1/candles failed")
    .into_body();
  assert!(candles.code().is_ok());
  pace();

  let mark_candles = client
    .execute(&GetMarkPriceCandles::new(
      market_id,
      CandleResolution::OneHour,
      now_ms - 86_400_000,
      now_ms,
      5,
    ))
    .expect("GET /api/v1/markPriceCandles failed")
    .into_body();
  assert!(mark_candles.code().is_ok());
  pace();

  let fr = client
    .execute(&GetFundingRates)
    .expect("GET /api/v1/funding-rates failed")
    .into_body();
  assert!(fr.code().is_ok());
  pace();

  let fundings = client
    .execute(&GetFundings::new(
      market_id,
      CandleResolution::OneHour,
      now_sec - 86_400,
      now_sec,
      5,
    ))
    .expect("GET /api/v1/fundings failed")
    .into_body();
  assert!(fundings.code().is_ok());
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

  let charts = client
    .execute(&GetMarketPriceCharts::all().with_market_ids(vec![market_id]))
    .expect("GET /api/v1/marketPriceCharts failed")
    .into_body();
  assert!(charts.code().is_ok());
  pace();

  let acc = client
    .execute(&GetAccount::by_index(recent_account))
    .expect("GET /api/v1/account failed")
    .into_body();
  assert!(acc.code().is_ok());
  let l1_address = acc.accounts().first().map(|a| a.l1_address());
  pace();

  if let Some(l1_addr) = l1_address {
    let sub_accts = client
      .execute(&GetAccountsByL1Address::new(l1_addr))
      .expect("GET /api/v1/accountsByL1Address failed")
      .into_body();
    assert!(sub_accts.code().is_ok());
    pace();
  }

  let api_keys = client
    .execute(&GetApiKeys::all(recent_account))
    .expect("GET /api/v1/apikeys failed")
    .into_body();
  assert!(api_keys.code().is_ok());
  let live_key_idx = api_keys
    .api_keys()
    .iter()
    .map(|k| k.api_key_index())
    .find(|k| !k.is_nil())
    .unwrap_or(ZERO_API_KEY_INDEX);
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/nextNonce",
    client.execute(&GetNextNonce::new(recent_account, live_key_idx)),
    &[
      ErrorCode::ACCOUNT_NONCE_NOT_FOUND,
      ErrorCode::API_KEY_NOT_FOUND,
    ],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let meta = client
    .execute(&GetAccountMetadata::by_index(AccountIndex::LLP))
    .expect("GET /api/v1/accountMetadata failed")
    .into_body();
  assert!(meta.code().is_ok());
  pace();

  let agg = client
    .execute(&GetAggregatedTrades::new(AccountIndex::LLP).with_limit(3))
    .expect("GET /api/v1/aggregatedTrades failed")
    .into_body();
  assert!(agg.code().is_ok());
  pace();

  // Note: `filter="account_index"` with a non-zero `account_index` requires auth
  // (`HTTP 400 {"code":20001,"message":"invalid param : auth query param and Authorization header are empty"}`),
  // whereas `filter="all"` is an open public read on both Mainnet and Testnet.
  let pools = client
    .execute(&GetPublicPoolsMetadata::new(0, 5).with_filter("all"))
    .expect("GET /api/v1/publicPoolsMetadata failed")
    .into_body();
  assert!(pools.code().is_ok());
  pace();

  let transfer_fee = client
    .execute(&GetTransferFeeInfo::new(recent_account))
    .expect("GET /api/v1/transferFeeInfo failed")
    .into_body();
  assert!(transfer_fee.code().is_ok());
  pace();

  let networks = client
    .execute(&GetBridgeSupportedNetworks)
    .expect("GET /api/v1/deposit/networks failed")
    .into_body();
  assert!(networks.code().is_ok());
  pace();

  let _leaderboard = client
    .execute(&GetLeaderboard::new(PointsLeaderboardType::Weekly))
    .expect("GET /api/v1/leaderboard failed")
    .into_body();
  pace();

  // Run all 13 Explorer reads mid-suite so the separate Explorer host executes while the REST
  // rolling-window bucket refills.
  let (log_hash, l1_commit_tx) = tier0_explorer_reads(
    &client,
    recent_account,
    &market_symbol,
    recent_tx_hash.as_deref(),
  );
  pace();

  let tx_rec = client
    .execute(&GetTx::by_hash(log_hash.clone()))
    .expect("GET /api/v1/tx failed")
    .into_body();
  assert_eq!(tx_rec.hash(), log_hash.as_str());
  pace();

  // No public Lighter REST or Explorer endpoint exposes an Ethereum L1 priority-op
  // (`L1Deposit`/`L1ChangePubKey`) tx hash. Both Mainnet and Testnet answer
  // `HTTP 400 {"code":21500,"message":"transaction not found"}` for non-priority-op L1 hashes
  // (such as a rollup batch `commit_tx_hash` or CCTP `batch_claim_tx_hash`).
  let l1_hash_probe = l1_commit_tx.unwrap_or_else(|| ZERO_L1_TX_HASH.to_owned());
  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/txFromL1TxHash",
    client.execute(&GetTxFromL1TxHash::new(l1_hash_probe)),
    &[ErrorCode::TX_NOT_FOUND],
  ) {
    assert!(!resp.into_body().hash().is_empty());
  }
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
    pace();

    // Testnet answers `HTTP 400 {"code":29500,"message":"internal server error: Failed to get remaining fast bridge lp usdc balance"}`.
    let fast_bridge = client
      .execute(&GetFastBridgeInfo)
      .expect("GET /api/v1/fastbridge/info failed")
      .into_body();
    assert!(fast_bridge.code().is_ok());
    pace();

    // Testnet answers `HTTP 400 {"code":29500,"message":"internal server error: leaderboard currently not available"}`.
    let pnl_lb = client
      .execute(&GetPnlLeaderboard::new().with_limit(5))
      .expect("GET /api/v1/pnlLeaderboard failed")
      .into_body();
    assert!(pnl_lb.code().is_ok());
    pace();

    // Discover a synthetic-spot-backed RWA index perp dynamically from `GetTokenList`.
    // Testnet lists only crypto markets and answers
    // `HTTP 400 {"code":20001,"message":"invalid param : market does not have a synthetic spot info"}`.
    let mut synth_candidates: Vec<String> = token_list
      .tokens()
      .iter()
      .filter(|t| {
        t.asset_type() == TokenAssetType::Rwa
          && t.market() == TokenMarketKind::Perps
          && t.categories().iter().any(|c| c.as_str() == "ETF")
          && t.categories().iter().any(|c| c.as_str() == "MAJOR")
      })
      .map(|t| t.backend_symbol().unwrap_or_else(|| t.symbol()).to_owned())
      .collect();
    if synth_candidates.is_empty() {
      synth_candidates = token_list
        .tokens()
        .iter()
        .filter(|t| t.asset_type() == TokenAssetType::Rwa && t.market() == TokenMarketKind::Perps)
        .map(|t| t.backend_symbol().unwrap_or_else(|| t.symbol()).to_owned())
        .take(5)
        .collect();
    }
    let mut synth_verified = false;
    for sym in synth_candidates.into_iter().take(5) {
      if let Some(resp) = assert_ok_or_api_codes(
        "GET /api/v1/syntheticSpotInfo",
        client.execute(&GetSyntheticSpotInfo::new(sym)),
        &[ErrorCode::INVALID_PARAM],
      ) {
        let info = resp.into_body();
        assert!(info.code().is_ok());
        assert!(!info.symbol().is_empty());
        synth_verified = true;
        break;
      }
      pace();
    }
    assert!(
      synth_verified,
      "expected at least one Mainnet RWA perp symbol to return 200 on GET /api/v1/syntheticSpotInfo"
    );
    pace();

    // `GET /api/v1/deposit/latest` returns `HTTP 200` for wallets that have used the CCTP bridge
    // and `HTTP 400 {"code":29404,"message":"not found: User has no pending deposit"}` otherwise.
    let mut deposit_candidates = Vec::new();
    if let Some(addr) = l1_address {
      deposit_candidates.push(addr);
    }
    for entry in pnl_lb.entries() {
      let addr = entry.l1_address();
      if !deposit_candidates.contains(&addr) {
        deposit_candidates.push(addr);
      }
    }
    let mut deposit_verified = false;
    for addr in deposit_candidates.into_iter().take(5) {
      if let Some(resp) = assert_ok_or_api_codes(
        "GET /api/v1/deposit/latest",
        client.execute(&GetLatestDeposit::new(addr)),
        &[ErrorCode::NOT_FOUND],
      ) {
        assert!(resp.into_body().code().is_ok());
        deposit_verified = true;
        break;
      }
      pace();
    }
    if !deposit_verified {
      eprintln!(
        "GET /api/v1/deposit/latest returned NOT_FOUND for all sampled Mainnet wallets; continuing"
      );
    }
  } else if let Some(l1_addr) = l1_address {
    // Testnet accounts without a pending/recent CCTP bridge deposit answer
    // `HTTP 400 {"code":29404,"message":"not found: User has no pending deposit"}`.
    pace();
    if let Some(resp) = assert_ok_or_api_codes(
      "GET /api/v1/deposit/latest",
      client.execute(&GetLatestDeposit::new(l1_addr)),
      &[ErrorCode::NOT_FOUND],
    ) {
      assert!(resp.into_body().code().is_ok());
    }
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
  let now_sec = now_unix_sec();
  pace();

  let acc = client
    .execute(&GetAccount::by_index(account_index))
    .expect("GET /api/v1/account failed")
    .into_body();
  assert!(acc.code().is_ok());
  let l1_address = acc
    .accounts()
    .first()
    .expect("testnet account lookup returned no account")
    .l1_address();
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
  pace();

  let all_orders = client
    .execute(&GetAccountOrders::new(account_index, 5, auth_token.clone()))
    .expect("GET /api/v1/accountOrders failed")
    .into_body();
  assert!(all_orders.code().is_ok());
  pace();

  let acct_trades = client
    .execute(
      &GetTrades::new(TradeSortBy::Timestamp, 5)
        .with_account_index(account_index)
        .with_auth_token(auth_token.clone()),
    )
    .expect("authenticated GET /api/v1/trades failed")
    .into_body();
  assert!(acct_trades.code().is_ok());
  pace();

  let api_tokens = client
    .execute(&GetApiTokens::new(account_index, auth_token.clone()))
    .expect("GET /api/v1/tokens failed")
    .into_body();
  assert!(api_tokens.code().is_ok());
  pace();

  let pnl = client
    .execute(&GetAccountPnL::new(
      account_index,
      CandleResolution::OneDay,
      now_sec - 86_400 * 7,
      now_sec,
      7,
      auth_token.clone(),
    ))
    .expect("GET /api/v1/pnl failed")
    .into_body();
  assert!(pnl.code().is_ok());
  pace();

  let pos_funding = client
    .execute(&GetPositionFunding::new(
      account_index,
      5,
      auth_token.clone(),
    ))
    .expect("GET /api/v1/positionFunding failed")
    .into_body();
  assert!(pos_funding.code().is_ok());
  pace();

  let liqs = client
    .execute(&GetLiquidations::new(account_index, 5, auth_token.clone()))
    .expect("GET /api/v1/liquidations failed")
    .into_body();
  assert!(liqs.code().is_ok());
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/l1Metadata",
    client.execute(&GetL1Metadata::new(l1_address, auth_token.clone())),
    &[ErrorCode::NOT_FOUND],
  ) {
    assert_eq!(resp.into_body().l1_address(), l1_address);
  }
  pace();

  let maker_only = client
    .execute(&GetMakerOnlyApiKeys::new(account_index, auth_token.clone()))
    .expect("GET /api/v1/getMakerOnlyApiKeys failed")
    .into_body();
  assert!(maker_only.code().is_ok());
  pace();

  let order_fills = client
    .execute(&GetAccountOrderFills::new(
      account_index,
      market_id,
      now_sec - 86_400,
      now_sec,
      5,
      auth_token.clone(),
    ))
    .expect("GET /api/v1/accountOrderFills failed")
    .into_body();
  assert!(order_fills.code().is_ok());
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/export",
    client.execute(
      &GetExport::new(ExportRecordType::Trade, auth_token.clone())
        .with_account_index(account_index),
    ),
    &[
      ErrorCode::EXPORT_NO_DATA_FOUND,
      ErrorCode::EXPORT_QUEUE_FULL,
    ],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  // Testnet currently returns `HTTP 400 {"code":22509,"message":"historical data export is not enabled"}`.
  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/export/historicalTrades",
    client.execute(&GetHistoricalTradesExport::new(
      l1_address,
      yesterday_utc_date(now_sec),
      auth_token.clone(),
    )),
    &[
      ErrorCode::EXPORT_NO_DATA_FOUND,
      ErrorCode::EXPORT_HISTORICAL_DISABLED,
      ErrorCode::EXPORT_PAYMENT_REQUIRED,
      ErrorCode::NOT_FOUND,
    ],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let bo_pnl = client
    .execute(&GetBoPnL::new(account_index, auth_token.clone()).with_limit(5))
    .expect("GET /api/v1/portfolio/boPnl failed")
    .into_body();
  assert!(bo_pnl.code().is_ok());
  pace();

  let leases = client
    .execute(&GetLeases::new(account_index, auth_token.clone()).with_limit(5))
    .expect("GET /api/v1/leases failed")
    .into_body();
  assert!(leases.code().is_ok());
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/guild/membership",
    client.execute(&GetGuildMembership::new(account_index, auth_token.clone())),
    &[ErrorCode::GUILD_NOT_MEMBER],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let my_duel_id = if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/guild/myDuels",
    client.execute(&GetMyGuildDuels::new(account_index, auth_token.clone()).with_limit(5)),
    &[ErrorCode::GUILD_NOT_MEMBER, ErrorCode::GUILD_DUEL_DISABLED],
  ) {
    let body = resp.into_body();
    assert!(body.code().is_ok());
    body.duels().first().map(|d| d.duel_id())
  } else {
    None
  };
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/guild/myDuel",
    client.execute(&GetMyGuildDuel::new(
      account_index,
      my_duel_id.unwrap_or(1),
      auth_token.clone(),
    )),
    &[
      ErrorCode::GUILD_NOT_MEMBER,
      ErrorCode::GUILD_DUEL_NOT_FOUND,
      ErrorCode::GUILD_DUEL_DISABLED,
      ErrorCode::PERMISSION_FORBIDDEN,
      ErrorCode::NOT_FOUND,
    ],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let notifs = client
    .execute(&GetNotificationHistory::new(account_index, auth_token.clone()).with_limit(5))
    .expect("GET /api/v1/notification/history failed")
    .into_body();
  assert!(notifs.code().is_ok());
  pace();

  // Robinhood Chain points endpoint: Lighter Testnet answers `HTTP 400 {"code":29404,"message":"not found"}`.
  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/livePoints/total",
    client.execute(&GetLivePointsTotal::new(account_index, auth_token.clone())),
    &[ErrorCode::NOT_FOUND, ErrorCode::PERMISSION_FORBIDDEN],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/referral/get",
    client.execute(&GetReferralCode::new(account_index, auth_token.clone())),
    &[
      ErrorCode::NOT_FOUND,
      ErrorCode::REFERRAL_USER_CANT_INVITE,
      ErrorCode::REFERRAL_ONLY_MAIN_ACCOUNT,
    ],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let _ref_points = assert_ok_or_api_codes(
    "GET /api/v1/referral/points",
    client.execute(&GetReferralPoints::new(account_index, auth_token.clone())),
    &[ErrorCode::NOT_FOUND, ErrorCode::PERMISSION_FORBIDDEN],
  );
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/referral/stats",
    client.execute(&GetReferralStats::new(l1_address, auth_token.clone())),
    &[ErrorCode::NOT_FOUND, ErrorCode::REFERRAL_USER_CANT_INVITE],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/referral/userReferrals",
    client.execute(&GetUserReferrals::new(l1_address, auth_token.clone()).with_limit(5)),
    &[ErrorCode::NOT_FOUND, ErrorCode::REFERRAL_USER_CANT_INVITE],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let rfq_id = if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/rfq/list",
    client.execute(
      &ListRfqs::new(auth_token.clone())
        .with_account_index(account_index)
        .with_limit(5),
    ),
    &[
      ErrorCode::RFQ_NOT_WHITELISTED,
      ErrorCode::PERMISSION_FORBIDDEN,
    ],
  ) {
    let body = resp.into_body();
    assert!(body.code().is_ok());
    body.rfqs().first().map(|r| r.id())
  } else {
    None
  };
  pace();

  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/rfq/get",
    client.execute(&GetRfq::new(rfq_id.unwrap_or(1), auth_token.clone())),
    &[
      ErrorCode::RFQ_NOT_FOUND,
      ErrorCode::RFQ_NOT_WHITELISTED,
      ErrorCode::RFQ_NOT_OWNER,
      ErrorCode::PERMISSION_FORBIDDEN,
      ErrorCode::NOT_FOUND,
    ],
  ) {
    assert!(resp.into_body().code().is_ok());
  }
  pace();

  let acct_txs = client
    .execute(&GetAccountTxs::new(account_index, 5, auth_token.clone()))
    .expect("GET /api/v1/accountTxs failed")
    .into_body();
  assert!(acct_txs.code().is_ok());
  pace();

  let deposit_hist = client
    .execute(&GetDepositHistory::new(
      account_index,
      l1_address,
      auth_token.clone(),
    ))
    .expect("GET /api/v1/deposit/history failed")
    .into_body();
  assert!(deposit_hist.code().is_ok());
  pace();

  let withdraw_hist = client
    .execute(&GetWithdrawHistory::new(account_index, auth_token.clone()))
    .expect("GET /api/v1/withdraw/history failed")
    .into_body();
  assert!(withdraw_hist.code().is_ok());
  pace();

  let transfer_hist = client
    .execute(&GetTransferHistory::new(account_index, auth_token.clone()))
    .expect("GET /api/v1/transfer/history failed")
    .into_body();
  assert!(transfer_hist.code().is_ok());
  pace();

  // Testnet fast-bridge/fast-withdraw LP pool may be unconfigured (`ErrorCode::INTERNAL`).
  if let Some(resp) = assert_ok_or_api_codes(
    "GET /api/v1/fastwithdraw/info",
    client.execute(&GetFastWithdrawalInfo::new(
      account_index,
      auth_token.clone(),
    )),
    &[ErrorCode::INTERNAL],
  ) {
    assert!(resp.into_body().code().is_ok());
  }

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
