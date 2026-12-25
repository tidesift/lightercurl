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
  fmt::Write as _,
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
    ids::{AccountIndex, ApiKeyIndex, ClientOrderIndex, MarketId},
    ws::{Subscription, WsMessage},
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

fn pick_active_perp_market_with_symbol(
  client: &UreqHttpClient,
) -> Result<(MarketId, String), String> {
  let books = client
    .execute(&GetOrderBooks::all())
    .map_err(|err| format!("GET /api/v1/orderBooks failed: {err:?}"))?
    .into_body();
  if !books.code().is_ok() {
    return Err(format!("orderBooks code != OK ({:?})", books.code()));
  }
  if books.order_books().is_empty() {
    return Err(String::from("orderBooks list is empty"));
  }
  let book = books
    .order_books()
    .iter()
    .find(|b| b.status() == MarketStatus::Active && b.market_type() == MarketType::Perp)
    .or_else(|| books.order_books().first())
    .ok_or_else(|| String::from("orderBooks list is empty"))?;
  Ok((book.market_id(), book.symbol().to_owned()))
}

fn pick_active_perp_market(client: &UreqHttpClient) -> MarketId {
  pick_active_perp_market_with_symbol(client)
    .expect("GET /api/v1/orderBooks failed")
    .0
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

fn record_failure(failures: &mut Vec<String>, label: &str, detail: impl std::fmt::Display) {
  let entry = format!("{label}: {detail}");
  eprintln!("FAIL {entry}");
  failures.push(entry);
}

fn check_cond(failures: &mut Vec<String>, label: &str, cond: bool, detail: &str) {
  if !cond {
    record_failure(failures, label, detail);
  }
}

fn finish_live_failures(suite: &str, failures: &[String]) {
  if !failures.is_empty() {
    let mut msg = format!("{suite} recorded {} failure(s):\n", failures.len());
    for (idx, failure) in failures.iter().enumerate() {
      let _ = writeln!(msg, "  {}. {failure}", idx + 1);
    }
    panic!("{msg}");
  }
}

/// Returns `Some(val)` on success, or records `<label>: <err>` into `failures` and returns `None`.
fn run_call<T, E: std::fmt::Debug>(
  failures: &mut Vec<String>,
  label: &str,
  result: Result<T, HttpClientError<E>>,
) -> Option<T> {
  match result {
    Ok(val) => Some(val),
    Err(err) => {
      record_failure(failures, label, format!("{err:?}"));
      None
    }
  }
}

/// Returns `Some(val)` on success, `None` quietly on an explicitly allowed Lighter JSON
/// `ErrorCode`, and otherwise records the unexpected error into `failures` and returns `None`.
///
/// Transport errors, HTML/WAF blocks, and JSON / `strict-serde` decoding errors are always
/// recorded as failures.
fn run_call_or_api_codes<T, E: std::fmt::Debug>(
  failures: &mut Vec<String>,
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
      record_failure(failures, label, format!("{err:?}"));
      None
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
/// recording any failure into `failures` while continuing through all remaining calls, and
/// returning `(discovered_log_hash, discovered_l1_commit_tx_hash)` for downstream REST lookups.
fn tier0_explorer_reads(
  client: &UreqHttpClient,
  account_index: AccountIndex,
  perp_symbol: Option<&str>,
  fallback_tx_hash: Option<&str>,
  failures: &mut Vec<String>,
) -> (Option<String>, Option<String>) {
  let block_height = if let Some(resp) = run_call(
    failures,
    "GetExplorerBlocks (Explorer GET /blocks)",
    client.execute(&GetExplorerBlocks),
  ) {
    let exp_blocks = resp.into_body();
    check_cond(
      failures,
      "GetExplorerBlocks (Explorer GET /blocks)",
      !exp_blocks.is_empty(),
      "returned empty list",
    );
    exp_blocks.first().map(|b| b.block_height())
  } else {
    None
  };
  pace_explorer();

  if let Some(height) = block_height {
    if let Some(resp) = run_call(
      failures,
      "GetExplorerBlock (Explorer GET /blocks/{blockId})",
      client.execute(&GetExplorerBlock::new(height)),
    ) {
      let exp_block = resp.into_body();
      check_cond(
        failures,
        "GetExplorerBlock (Explorer GET /blocks/{blockId})",
        exp_block.block_number() == height,
        "returned block_number did not match requested block height",
      );
    }
    pace_explorer();
  } else {
    record_failure(
      failures,
      "GetExplorerBlock (Explorer GET /blocks/{blockId})",
      "skipped: GetExplorerBlocks did not yield a block height",
    );
  }

  let (batch_number, l1_commit_tx) = if let Some(resp) = run_call(
    failures,
    "GetExplorerBatches (Explorer GET /batches)",
    client.execute(&GetExplorerBatches),
  ) {
    let exp_batches = resp.into_body();
    check_cond(
      failures,
      "GetExplorerBatches (Explorer GET /batches)",
      !exp_batches.is_empty(),
      "returned empty list",
    );
    let bn = exp_batches.first().map(|b| b.batch_number());
    let l1_tx = exp_batches
      .iter()
      .filter_map(|b| b.batch_details().and_then(|d| d.commit_tx_hash()))
      .next()
      .map(str::to_owned);
    (bn, l1_tx)
  } else {
    (None, None)
  };
  pace_explorer();

  if let Some(bn) = batch_number {
    if let Some(resp) = run_call(
      failures,
      "GetExplorerBatch (Explorer GET /batches/{batchId})",
      client.execute(&GetExplorerBatch::new(bn)),
    ) {
      let exp_batch = resp.into_body();
      check_cond(
        failures,
        "GetExplorerBatch (Explorer GET /batches/{batchId})",
        exp_batch.batch_number() == bn,
        "returned batch_number did not match requested batch number",
      );
    }
    pace_explorer();
  } else {
    record_failure(
      failures,
      "GetExplorerBatch (Explorer GET /batches/{batchId})",
      "skipped: GetExplorerBatches did not yield a batch number",
    );
  }

  if let Some(resp) = run_call(
    failures,
    "GetExplorerMarkets (Explorer GET /markets)",
    client.execute(&GetExplorerMarkets),
  ) {
    check_cond(
      failures,
      "GetExplorerMarkets (Explorer GET /markets)",
      !resp.into_body().is_empty(),
      "returned empty list",
    );
  }
  pace_explorer();

  if let Some(resp) = run_call(
    failures,
    "GetExplorerTotal (Explorer GET /total)",
    client.execute(&GetExplorerTotal),
  ) {
    check_cond(
      failures,
      "GetExplorerTotal (Explorer GET /total)",
      resp.into_body().blocks() > 0,
      "blocks <= 0",
    );
  }
  pace_explorer();

  let account_param = account_index.to_string();
  let exp_acc_log_hash = run_call(
    failures,
    "GetExplorerAccountLogs (Explorer GET /accounts/{param}/logs)",
    client.execute(&GetExplorerAccountLogs::new(account_param.clone()).with_limit(5)),
  )
  .and_then(|resp| resp.into_body().first().map(|l| l.hash().to_owned()));
  pace_explorer();

  let _ = run_call(
    failures,
    "GetExplorerAccountAssets (Explorer GET /accounts/{param}/assets)",
    client.execute(&GetExplorerAccountAssets::new(account_param.clone())),
  );
  pace_explorer();

  let _ = run_call(
    failures,
    "GetExplorerAccountPositions (Explorer GET /accounts/{param}/positions)",
    client.execute(&GetExplorerAccountPositions::new(account_param)),
  );
  pace_explorer();

  let exp_mkt_log_hash = if let Some(sym) = perp_symbol {
    let hash = run_call(
      failures,
      "GetExplorerMarketLogs (Explorer GET /markets/{symbol}/logs)",
      client.execute(&GetExplorerMarketLogs::new(sym.to_owned()).with_limit(5)),
    )
    .and_then(|resp| resp.into_body().first().map(|l| l.hash().to_owned()));
    pace_explorer();
    hash
  } else {
    record_failure(
      failures,
      "GetExplorerMarketLogs (Explorer GET /markets/{symbol}/logs)",
      "skipped: active perp market symbol unavailable from GetOrderBooks",
    );
    None
  };

  let log_hash = exp_acc_log_hash
    .or(exp_mkt_log_hash)
    .or_else(|| fallback_tx_hash.map(str::to_owned));

  if let Some(ref hash) = log_hash {
    if let Some(resp) = run_call(
      failures,
      "GetExplorerLog (Explorer GET /logs/{hash})",
      client.execute(&GetExplorerLog::new(hash.clone())),
    ) {
      check_cond(
        failures,
        "GetExplorerLog (Explorer GET /logs/{hash})",
        resp.into_body().hash() == hash.as_str(),
        "returned hash did not match requested hash",
      );
    }
    pace_explorer();
  } else {
    record_failure(
      failures,
      "GetExplorerLog (Explorer GET /logs/{hash})",
      "skipped: no live Explorer or trade tx hash available",
    );
  }

  let search_query = block_height
    .map(|h| h.to_string())
    .unwrap_or_else(|| account_index.to_string());
  if let Some(resp) = run_call(
    failures,
    "SearchExplorer (Explorer GET /search)",
    client.execute(&SearchExplorer::new(search_query)),
  ) {
    check_cond(
      failures,
      "SearchExplorer (Explorer GET /search)",
      !resp.into_body().is_empty(),
      "returned empty list",
    );
  }
  pace_explorer();

  if let Some(resp) = run_call(
    failures,
    "GetExplorerTxStats (Explorer GET /stats/tx)",
    client.execute(&GetExplorerTxStats::new(ExplorerStatsPeriod::OneHour)),
  ) {
    check_cond(
      failures,
      "GetExplorerTxStats (Explorer GET /stats/tx)",
      !resp.into_body().data().chart().types().is_empty(),
      "chart types empty",
    );
  }

  (log_hash, l1_commit_tx)
}

#[test]
#[ignore = "hits live Lighter REST API; run via live-public.yml"]
fn tier0_public_rest_strict_serde() {
  // NOTE: `GetFaucet` (`GET /api/v1/faucet`) is intentionally NEVER called here: despite using
  // HTTP GET, it mutates testnet state by creating accounts and dispensing test funds.
  let env = target_environment();
  let client = live_http_client(env);
  let mut failures = Vec::new();

  if let Some(status_resp) = run_call(
    &mut failures,
    "GetStatus (GET /)",
    client.execute(&GetStatus),
  ) {
    check_cond(
      &mut failures,
      "GetStatus (GET /)",
      status_resp.status().as_u16() == 200,
      "HTTP status != 200",
    );
    check_cond(
      &mut failures,
      "GetStatus (GET /)",
      status_resp.into_body().status() == 200,
      "body status != 200",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetContractAddress (GET /info)",
    client.execute(&GetContractAddress),
  ) {
    check_cond(
      &mut failures,
      "GetContractAddress (GET /info)",
      !resp.into_body().contract_address().is_zero(),
      "contract_address is zero",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetSystemConfig (GET /api/v1/systemConfig)",
    client.execute(&GetSystemConfig),
  ) {
    check_cond(
      &mut failures,
      "GetSystemConfig (GET /api/v1/systemConfig)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetLayer1BasicInfo (GET /api/v1/layer1BasicInfo)",
    client.execute(&GetLayer1BasicInfo),
  ) {
    check_cond(
      &mut failures,
      "GetLayer1BasicInfo (GET /api/v1/layer1BasicInfo)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetWithdrawalDelay (GET /api/v1/withdrawalDelay)",
    client.execute(&GetWithdrawalDelay),
  ) {
    check_cond(
      &mut failures,
      "GetWithdrawalDelay (GET /api/v1/withdrawalDelay)",
      resp.into_body().seconds() >= 0,
      "seconds < 0",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetAnnouncements (GET /api/v1/announcement)",
    client.execute(&GetAnnouncements),
  ) {
    check_cond(
      &mut failures,
      "GetAnnouncements (GET /api/v1/announcement)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetFeeTiers (GET /api/v1/feeTiers)",
    client.execute(&GetFeeTiers::new()),
  ) {
    check_cond(
      &mut failures,
      "GetFeeTiers (GET /api/v1/feeTiers)",
      !resp.into_body().user_tiers().is_empty(),
      "user_tiers is empty",
    );
  }
  pace();

  // `GET /api/v1/currentHeight` is served on Testnet (`HTTP 200 {"code":200,"height":...}`),
  // whereas Mainnet CloudFront blocks this path (`HTTP 403 Forbidden`,
  // `X-Cache: Error from cloudfront`, HTML "Request blocked").
  if env == Environment::LIGHTER_TESTNET {
    if let Some(resp) = run_call(
      &mut failures,
      "GetCurrentHeight (GET /api/v1/currentHeight)",
      client.execute(&GetCurrentHeight),
    ) {
      let height = resp.into_body();
      check_cond(
        &mut failures,
        "GetCurrentHeight (GET /api/v1/currentHeight)",
        height.code().is_ok() && height.height().get() > 0,
        "code != OK or height <= 0",
      );
    }
    pace();
  }

  let (market_id, market_symbol) = match pick_active_perp_market_with_symbol(&client) {
    Ok((mid, sym)) => (Some(mid), Some(sym)),
    Err(err) => {
      record_failure(&mut failures, "GetOrderBooks (GET /api/v1/orderBooks)", err);
      (None, None)
    }
  };
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetOrderBookDetails (GET /api/v1/orderBookDetails)",
    client.execute(&GetOrderBookDetails::all()),
  ) {
    check_cond(
      &mut failures,
      "GetOrderBookDetails (GET /api/v1/orderBookDetails)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let now_sec = now_unix_sec();
  let now_ms = now_sec * 1_000;
  let mut recent_account = AccountIndex::LLP;
  let mut recent_tx_hash = None;

  if let Some(mid) = market_id {
    if let Some(resp) = run_call(
      &mut failures,
      "GetOrderBookOrders (GET /api/v1/orderBookOrders)",
      client.execute(&GetOrderBookOrders::new(mid, 10)),
    ) {
      check_cond(
        &mut failures,
        "GetOrderBookOrders (GET /api/v1/orderBookOrders)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();

    if let Some(resp) = run_call(
      &mut failures,
      "GetRecentTrades (GET /api/v1/recentTrades)",
      client.execute(&GetRecentTrades::new(mid, 5)),
    ) {
      let recent = resp.into_body();
      check_cond(
        &mut failures,
        "GetRecentTrades (GET /api/v1/recentTrades)",
        recent.code().is_ok(),
        "code != OK",
      );
      if let Some(first) = recent.trades().first() {
        recent_account = first.ask_account_id();
        recent_tx_hash = Some(first.tx_hash().to_owned());
      }
    }
    pace();

    // `GET /api/v1/trades` works without an auth token on both Mainnet and Testnet for market
    // history; its authenticated account-filtered path is also covered in Tier 1.
    if let Some(resp) = run_call(
      &mut failures,
      "GetTrades (GET /api/v1/trades)",
      client.execute(&GetTrades::new(TradeSortBy::Timestamp, 5).with_market_id(mid)),
    ) {
      check_cond(
        &mut failures,
        "GetTrades (GET /api/v1/trades)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();

    if let Some(resp) = run_call(
      &mut failures,
      "GetCandles (GET /api/v1/candles)",
      client.execute(&GetCandles::new(
        mid,
        CandleResolution::OneHour,
        now_ms - 86_400_000,
        now_ms,
        5,
      )),
    ) {
      check_cond(
        &mut failures,
        "GetCandles (GET /api/v1/candles)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();

    if let Some(resp) = run_call(
      &mut failures,
      "GetMarkPriceCandles (GET /api/v1/markPriceCandles)",
      client.execute(&GetMarkPriceCandles::new(
        mid,
        CandleResolution::OneHour,
        now_ms - 86_400_000,
        now_ms,
        5,
      )),
    ) {
      check_cond(
        &mut failures,
        "GetMarkPriceCandles (GET /api/v1/markPriceCandles)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    for skipped in [
      "GetOrderBookOrders (GET /api/v1/orderBookOrders)",
      "GetRecentTrades (GET /api/v1/recentTrades)",
      "GetTrades (GET /api/v1/trades)",
      "GetCandles (GET /api/v1/candles)",
      "GetMarkPriceCandles (GET /api/v1/markPriceCandles)",
    ] {
      record_failure(
        &mut failures,
        skipped,
        "skipped: active market_id unavailable from GetOrderBooks",
      );
    }
  }

  if let Some(resp) = run_call(
    &mut failures,
    "GetFundingRates (GET /api/v1/funding-rates)",
    client.execute(&GetFundingRates),
  ) {
    check_cond(
      &mut failures,
      "GetFundingRates (GET /api/v1/funding-rates)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(mid) = market_id {
    if let Some(resp) = run_call(
      &mut failures,
      "GetFundings (GET /api/v1/fundings)",
      client.execute(&GetFundings::new(
        mid,
        CandleResolution::OneHour,
        now_sec - 86_400,
        now_sec,
        5,
      )),
    ) {
      check_cond(
        &mut failures,
        "GetFundings (GET /api/v1/fundings)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetFundings (GET /api/v1/fundings)",
      "skipped: active market_id unavailable from GetOrderBooks",
    );
  }

  if let Some(resp) = run_call(
    &mut failures,
    "GetExchangeStats (GET /api/v1/exchangeStats)",
    client.execute(&GetExchangeStats),
  ) {
    check_cond(
      &mut failures,
      "GetExchangeStats (GET /api/v1/exchangeStats)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetAssetDetails (GET /api/v1/assetDetails)",
    client.execute(&GetAssetDetails::all()),
  ) {
    check_cond(
      &mut failures,
      "GetAssetDetails (GET /api/v1/assetDetails)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let charts_op = match market_id {
    Some(mid) => GetMarketPriceCharts::all().with_market_ids(vec![mid]),
    None => GetMarketPriceCharts::all(),
  };
  if let Some(resp) = run_call(
    &mut failures,
    "GetMarketPriceCharts (GET /api/v1/marketPriceCharts)",
    client.execute(&charts_op),
  ) {
    check_cond(
      &mut failures,
      "GetMarketPriceCharts (GET /api/v1/marketPriceCharts)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let l1_address = if let Some(resp) = run_call(
    &mut failures,
    "GetAccount (GET /api/v1/account)",
    client.execute(&GetAccount::by_index(recent_account)),
  ) {
    let acc = resp.into_body();
    check_cond(
      &mut failures,
      "GetAccount (GET /api/v1/account)",
      acc.code().is_ok(),
      "code != OK",
    );
    acc.accounts().first().map(|a| a.l1_address())
  } else {
    None
  };
  pace();

  if let Some(l1_addr) = l1_address {
    if let Some(resp) = run_call(
      &mut failures,
      "GetAccountsByL1Address (GET /api/v1/accountsByL1Address)",
      client.execute(&GetAccountsByL1Address::new(l1_addr)),
    ) {
      check_cond(
        &mut failures,
        "GetAccountsByL1Address (GET /api/v1/accountsByL1Address)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetAccountsByL1Address (GET /api/v1/accountsByL1Address)",
      "skipped: L1 address unavailable from GetAccount",
    );
  }

  let live_key_idx = if let Some(resp) = run_call(
    &mut failures,
    "GetApiKeys (GET /api/v1/apikeys)",
    client.execute(&GetApiKeys::all(recent_account)),
  ) {
    let api_keys = resp.into_body();
    check_cond(
      &mut failures,
      "GetApiKeys (GET /api/v1/apikeys)",
      api_keys.code().is_ok(),
      "code != OK",
    );
    api_keys
      .api_keys()
      .iter()
      .map(|k| k.api_key_index())
      .find(|k| !k.is_nil())
      .unwrap_or(ZERO_API_KEY_INDEX)
  } else {
    ZERO_API_KEY_INDEX
  };
  pace();

  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetNextNonce (GET /api/v1/nextNonce)",
    client.execute(&GetNextNonce::new(recent_account, live_key_idx)),
    &[
      ErrorCode::ACCOUNT_NONCE_NOT_FOUND,
      ErrorCode::API_KEY_NOT_FOUND,
    ],
  ) {
    check_cond(
      &mut failures,
      "GetNextNonce (GET /api/v1/nextNonce)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetAccountMetadata (GET /api/v1/accountMetadata)",
    client.execute(&GetAccountMetadata::by_index(AccountIndex::LLP)),
  ) {
    check_cond(
      &mut failures,
      "GetAccountMetadata (GET /api/v1/accountMetadata)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetAggregatedTrades (GET /api/v1/aggregatedTrades)",
    client.execute(&GetAggregatedTrades::new(AccountIndex::LLP).with_limit(3)),
  ) {
    check_cond(
      &mut failures,
      "GetAggregatedTrades (GET /api/v1/aggregatedTrades)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  // Note: `filter="account_index"` with a non-zero `account_index` requires auth
  // (`HTTP 400 {"code":20001,"message":"invalid param : auth query param and Authorization header are empty"}`),
  // whereas `filter="all"` is an open public read on both Mainnet and Testnet.
  if let Some(resp) = run_call(
    &mut failures,
    "GetPublicPoolsMetadata (GET /api/v1/publicPoolsMetadata)",
    client.execute(&GetPublicPoolsMetadata::new(0, 5).with_filter("all")),
  ) {
    check_cond(
      &mut failures,
      "GetPublicPoolsMetadata (GET /api/v1/publicPoolsMetadata)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetTransferFeeInfo (GET /api/v1/transferFeeInfo)",
    client.execute(&GetTransferFeeInfo::new(recent_account)),
  ) {
    check_cond(
      &mut failures,
      "GetTransferFeeInfo (GET /api/v1/transferFeeInfo)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetBridgeSupportedNetworks (GET /api/v1/deposit/networks)",
    client.execute(&GetBridgeSupportedNetworks),
  ) {
    check_cond(
      &mut failures,
      "GetBridgeSupportedNetworks (GET /api/v1/deposit/networks)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let _ = run_call(
    &mut failures,
    "GetLeaderboard (GET /api/v1/leaderboard)",
    client.execute(&GetLeaderboard::new(PointsLeaderboardType::Weekly)),
  );
  pace();

  // Run all 13 Explorer reads mid-suite so the separate Explorer host executes while the REST
  // rolling-window bucket refills.
  let (log_hash, l1_commit_tx) = tier0_explorer_reads(
    &client,
    recent_account,
    market_symbol.as_deref(),
    recent_tx_hash.as_deref(),
    &mut failures,
  );
  pace();

  if let Some(hash) = log_hash {
    if let Some(resp) = run_call(
      &mut failures,
      "GetTx (GET /api/v1/tx)",
      client.execute(&GetTx::by_hash(hash.clone())),
    ) {
      check_cond(
        &mut failures,
        "GetTx (GET /api/v1/tx)",
        resp.into_body().hash() == hash.as_str(),
        "returned hash did not match requested hash",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetTx (GET /api/v1/tx)",
      "skipped: no live Explorer or trade tx hash available",
    );
  }

  // No public Lighter REST or Explorer endpoint exposes an Ethereum L1 priority-op
  // (`L1Deposit`/`L1ChangePubKey`) tx hash. Both Mainnet and Testnet answer
  // `HTTP 400 {"code":21500,"message":"transaction not found"}` for non-priority-op L1 hashes
  // (such as a rollup batch `commit_tx_hash` or CCTP `batch_claim_tx_hash`).
  let l1_hash_probe = l1_commit_tx.unwrap_or_else(|| ZERO_L1_TX_HASH.to_owned());
  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetTxFromL1TxHash (GET /api/v1/txFromL1TxHash)",
    client.execute(&GetTxFromL1TxHash::new(l1_hash_probe)),
    &[ErrorCode::TX_NOT_FOUND],
  ) {
    check_cond(
      &mut failures,
      "GetTxFromL1TxHash (GET /api/v1/txFromL1TxHash)",
      !resp.into_body().hash().is_empty(),
      "returned empty hash",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetLeaseOptions (GET /api/v1/leaseOptions)",
    client.execute(&GetLeaseOptions),
  ) {
    check_cond(
      &mut failures,
      "GetLeaseOptions (GET /api/v1/leaseOptions)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetExchangeMetrics (GET /api/v1/exchangeMetrics)",
    client.execute(&GetExchangeMetrics::new(
      ExchangeMetricPeriod::Week,
      ExchangeMetricKind::Volume,
    )),
  ) {
    check_cond(
      &mut failures,
      "GetExchangeMetrics (GET /api/v1/exchangeMetrics)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetExecuteStats (GET /api/v1/executeStats)",
    client.execute(&GetExecuteStats::new(ExecuteStatsPeriod::Day)),
  ) {
    check_cond(
      &mut failures,
      "GetExecuteStats (GET /api/v1/executeStats)",
      resp.into_body().period() == ExecuteStatsPeriod::Day,
      "returned period != Day",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetPartnerStats (GET /api/v1/partnerStats)",
    client.execute(&GetPartnerStats::new(AccountIndex::new(0)).with_period("7d")),
  ) {
    check_cond(
      &mut failures,
      "GetPartnerStats (GET /api/v1/partnerStats)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetPartnerStatsV2 (GET /api/v2/partnerStats)",
    client.execute(
      &GetPartnerStatsV2::new(vec![AccountIndex::new(0), AccountIndex::LLP])
        .with_period(PartnerStatsPeriod::SevenDays),
    ),
  ) {
    let pstats_v2 = resp.into_body();
    check_cond(
      &mut failures,
      "GetPartnerStatsV2 (GET /api/v2/partnerStats)",
      pstats_v2.code().is_ok() && pstats_v2.accounts().len() == 2,
      "code != OK or accounts.len() != 2",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetPriceOracleInfo (GET /api/v1/priceOracleInfo)",
    client.execute(&GetPriceOracleInfo::all()),
  ) {
    check_cond(
      &mut failures,
      "GetPriceOracleInfo (GET /api/v1/priceOracleInfo)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetEvents (GET /api/v1/events)",
    client.execute(&GetEvents::new().with_limit(2)),
  ) {
    let events = resp.into_body();
    check_cond(
      &mut failures,
      "GetEvents (GET /api/v1/events)",
      events.code().is_ok(),
      "code != OK",
    );
    if let Some(op_idx) = events
      .events()
      .iter()
      .flat_map(|ev| ev.order_books().iter())
      .map(|ob| ob.operator_account_index())
      .next()
    {
      pace();
      if let Some(op_resp) = run_call(
        &mut failures,
        "GetOperatorMarkets (GET /api/v1/operatorMarkets)",
        client.execute(&GetOperatorMarkets::new(op_idx).with_limit(5)),
      ) {
        check_cond(
          &mut failures,
          "GetOperatorMarkets (GET /api/v1/operatorMarkets)",
          op_resp.into_body().code().is_ok(),
          "code != OK",
        );
      }
    }
  } else {
    record_failure(
      &mut failures,
      "GetOperatorMarkets (GET /api/v1/operatorMarkets)",
      "skipped: GetEvents failed to yield an operator account index",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetUpDownCandles (GET /api/v1/upDownCandles)",
    client.execute(
      &GetUpDownCandles::new("btc", "5m", now_sec - 3600, now_sec)
        .with_resolution(UpDownCandleResolution::ThirtySeconds)
        .with_limit(5),
    ),
  ) {
    check_cond(
      &mut failures,
      "GetUpDownCandles (GET /api/v1/upDownCandles)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetGuildDuelMetrics (GET /api/v1/guild/duel/metrics)",
    client.execute(&GetGuildDuelMetrics),
  ) {
    check_cond(
      &mut failures,
      "GetGuildDuelMetrics (GET /api/v1/guild/duel/metrics)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetGuildList (GET /api/v1/guild/list)",
    client.execute(&GetGuildList::new().with_limit(3)),
  ) {
    let guild_list = resp.into_body();
    check_cond(
      &mut failures,
      "GetGuildList (GET /api/v1/guild/list)",
      guild_list.code().is_ok(),
      "code != OK",
    );
    if let Some(first_guild) = guild_list.guilds().first() {
      pace();
      if let Some(g_resp) = run_call(
        &mut failures,
        "GetGuild (GET /api/v1/guild)",
        client.execute(&GetGuild::new(first_guild.guild_id()).with_include_positions(true)),
      ) {
        check_cond(
          &mut failures,
          "GetGuild (GET /api/v1/guild)",
          g_resp.into_body().code().is_ok(),
          "code != OK",
        );
      }
    }
  } else {
    record_failure(
      &mut failures,
      "GetGuild (GET /api/v1/guild)",
      "skipped: GetGuildList failed to yield a guild_id",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetGuildByReferralCode (GET /api/v1/guild/byReferralCode)",
    client.execute(&GetGuildByReferralCode::new("NONEXISTENT_TEST_CODE")),
  ) {
    check_cond(
      &mut failures,
      "GetGuildByReferralCode (GET /api/v1/guild/byReferralCode)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetGuildDuelList (GET /api/v1/guild/duel/list)",
    client.execute(
      &GetGuildDuelList::new()
        .with_status(GuildDuelListStatus::Open)
        .with_limit(3),
    ),
  ) {
    let open_duels = resp.into_body();
    check_cond(
      &mut failures,
      "GetGuildDuelList (GET /api/v1/guild/duel/list)",
      open_duels.code().is_ok(),
      "code != OK",
    );
    if let Some(first_duel) = open_duels.duels().first() {
      pace();
      if let Some(d_resp) = run_call(
        &mut failures,
        "GetGuildDuel (GET /api/v1/guild/duel)",
        client.execute(&GetGuildDuel::new(first_duel.duel_id())),
      ) {
        check_cond(
          &mut failures,
          "GetGuildDuel (GET /api/v1/guild/duel)",
          d_resp.into_body().code().is_ok(),
          "code != OK",
        );
      }
    }
  } else {
    record_failure(
      &mut failures,
      "GetGuildDuel (GET /api/v1/guild/duel)",
      "skipped: GetGuildDuelList failed to yield a duel_id",
    );
  }

  if env == Environment::LIGHTER_MAINNET {
    pace();
    let token_list = run_call(
      &mut failures,
      "GetTokenList (GET /api/v1/tokenlist)",
      client.execute(&GetTokenList),
    )
    .map(|resp| {
      let body = resp.into_body();
      check_cond(
        &mut failures,
        "GetTokenList (GET /api/v1/tokenlist)",
        body.code().is_ok() && !body.tokens().is_empty(),
        "code != OK or tokens empty",
      );
      body
    });
    pace();

    if let Some(resp) = run_call(
      &mut failures,
      "GetGuildLeaderboard (GET /api/v1/guild/leaderboard)",
      client.execute(&GetGuildLeaderboard::new().with_limit(3)),
    ) {
      check_cond(
        &mut failures,
        "GetGuildLeaderboard (GET /api/v1/guild/leaderboard)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();

    // Testnet answers `HTTP 400 {"code":29500,"message":"internal server error: Failed to get remaining fast bridge lp usdc balance"}`.
    if let Some(resp) = run_call(
      &mut failures,
      "GetFastBridgeInfo (GET /api/v1/fastbridge/info)",
      client.execute(&GetFastBridgeInfo),
    ) {
      check_cond(
        &mut failures,
        "GetFastBridgeInfo (GET /api/v1/fastbridge/info)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();

    // Testnet answers `HTTP 400 {"code":29500,"message":"internal server error: leaderboard currently not available"}`.
    let pnl_lb = run_call(
      &mut failures,
      "GetPnlLeaderboard (GET /api/v1/pnlLeaderboard)",
      client.execute(&GetPnlLeaderboard::new().with_limit(5)),
    )
    .map(|resp| {
      let body = resp.into_body();
      check_cond(
        &mut failures,
        "GetPnlLeaderboard (GET /api/v1/pnlLeaderboard)",
        body.code().is_ok(),
        "code != OK",
      );
      body
    });
    pace();

    // Discover a synthetic-spot-backed RWA index perp dynamically from `GetTokenList`.
    // Testnet lists only crypto markets and answers
    // `HTTP 400 {"code":20001,"message":"invalid param : market does not have a synthetic spot info"}`.
    if let Some(token_list) = token_list {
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
        if let Some(resp) = run_call_or_api_codes(
          &mut failures,
          "GetSyntheticSpotInfo (GET /api/v1/syntheticSpotInfo)",
          client.execute(&GetSyntheticSpotInfo::new(sym)),
          &[ErrorCode::INVALID_PARAM],
        ) {
          let info = resp.into_body();
          check_cond(
            &mut failures,
            "GetSyntheticSpotInfo (GET /api/v1/syntheticSpotInfo)",
            info.code().is_ok() && !info.symbol().is_empty(),
            "code != OK or empty symbol",
          );
          synth_verified = true;
          break;
        }
        pace();
      }
      check_cond(
        &mut failures,
        "GetSyntheticSpotInfo (GET /api/v1/syntheticSpotInfo)",
        synth_verified,
        "no sampled Mainnet RWA perp symbol returned 200",
      );
      pace();
    } else {
      record_failure(
        &mut failures,
        "GetSyntheticSpotInfo (GET /api/v1/syntheticSpotInfo)",
        "skipped: GetTokenList failed to supply candidate RWA symbols",
      );
    }

    // `GET /api/v1/deposit/latest` returns `HTTP 200` for wallets that have used the CCTP bridge
    // and `HTTP 400 {"code":29404,"message":"not found: User has no pending deposit"}` otherwise.
    let mut deposit_candidates = Vec::new();
    if let Some(addr) = l1_address {
      deposit_candidates.push(addr);
    }
    if let Some(ref lb) = pnl_lb {
      for entry in lb.entries() {
        let addr = entry.l1_address();
        if !deposit_candidates.contains(&addr) {
          deposit_candidates.push(addr);
        }
      }
    }
    if deposit_candidates.is_empty() {
      record_failure(
        &mut failures,
        "GetLatestDeposit (GET /api/v1/deposit/latest)",
        "skipped: no candidate L1 address available from GetAccount or GetPnlLeaderboard",
      );
    } else {
      let mut deposit_verified = false;
      for addr in deposit_candidates.into_iter().take(5) {
        if let Some(resp) = run_call_or_api_codes(
          &mut failures,
          "GetLatestDeposit (GET /api/v1/deposit/latest)",
          client.execute(&GetLatestDeposit::new(addr)),
          &[ErrorCode::NOT_FOUND],
        ) {
          check_cond(
            &mut failures,
            "GetLatestDeposit (GET /api/v1/deposit/latest)",
            resp.into_body().code().is_ok(),
            "code != OK",
          );
          deposit_verified = true;
          break;
        }
        pace();
      }
      // The server compares the address with its EIP-55 checksum. Written in another way, every
      // wallet looks as if it had no deposit.
      check_cond(
        &mut failures,
        "GetLatestDeposit (GET /api/v1/deposit/latest)",
        deposit_verified,
        "none of the sampled Mainnet wallets has a deposit: is the address still checksummed?",
      );
    }
  } else if let Some(l1_addr) = l1_address {
    // Testnet accounts without a pending/recent CCTP bridge deposit answer
    // `HTTP 400 {"code":29404,"message":"not found: User has no pending deposit"}`.
    pace();
    if let Some(resp) = run_call_or_api_codes(
      &mut failures,
      "GetLatestDeposit (GET /api/v1/deposit/latest)",
      client.execute(&GetLatestDeposit::new(l1_addr)),
      &[ErrorCode::NOT_FOUND],
    ) {
      check_cond(
        &mut failures,
        "GetLatestDeposit (GET /api/v1/deposit/latest)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
  } else {
    record_failure(
      &mut failures,
      "GetLatestDeposit (GET /api/v1/deposit/latest)",
      "skipped: L1 address unavailable from GetAccount",
    );
  }

  finish_live_failures("tier0_public_rest_strict_serde", &failures);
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

  // 2. Subscribe to public order_book, market_stats, and height channels. Lighter documents
  //    `trade/all` as "for all markets on Lighter mainnet", and Testnet acknowledges
  //    `subscribed/trade` without delivering `update/trade` frames, so check `trade/all` on
  //    Mainnet only.
  let ob_sub = Subscription::OrderBook(market_id);
  let ms_sub = Subscription::MarketStats(market_id);
  let height_sub = Subscription::Height;
  let check_all_trades = env == Environment::LIGHTER_MAINNET;
  let all_trades_sub = Subscription::AllTrades;
  assert!(ws.subscribe(ob_sub.clone(), None).expect("subscribe ob"));
  assert!(ws.subscribe(ms_sub.clone(), None).expect("subscribe ms"));
  assert!(
    ws.subscribe(height_sub.clone(), None)
      .expect("subscribe height")
  );
  if check_all_trades {
    assert!(
      ws.subscribe(all_trades_sub.clone(), None)
        .expect("subscribe trade/all")
    );
  }

  let expected_confirmed = if check_all_trades { 4 } else { 3 };
  let mut confirmed = BTreeSet::new();
  let mut saw_all_trades_update = !check_all_trades;
  let deadline = Instant::now() + Duration::from_secs(25);
  while (confirmed.len() < expected_confirmed || !saw_all_trades_update)
    && Instant::now() < deadline
  {
    if let Some(ev) = ws
      .next_event(Some(Duration::from_secs(5)))
      .expect("WS decode failed while awaiting public snapshots")
    {
      match ev {
        WsEvent::Subscribed(sub) => {
          confirmed.insert(sub.channel_name());
        }
        WsEvent::Message(msg) => {
          if let WsMessage::UpdateTrade(tr) = msg.as_ref()
            && tr.channel() == "trade:all"
          {
            saw_all_trades_update = true;
          }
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
  if check_all_trades {
    assert!(
      confirmed.contains(&all_trades_sub.channel_name()),
      "did not receive subscribed/trade snapshot for trade/all; confirmed={confirmed:?}"
    );
    assert!(
      saw_all_trades_update,
      "did not receive update/trade message for trade/all"
    );
  }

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
  let mut failures = Vec::new();
  let market_id = match pick_active_perp_market_with_symbol(&client) {
    Ok((mid, _)) => Some(mid),
    Err(err) => {
      record_failure(&mut failures, "GetOrderBooks (GET /api/v1/orderBooks)", err);
      None
    }
  };
  let now_sec = now_unix_sec();
  pace();

  let l1_address = if let Some(resp) = run_call(
    &mut failures,
    "GetAccount (GET /api/v1/account)",
    client.execute(&GetAccount::by_index(account_index)),
  ) {
    let acc = resp.into_body();
    check_cond(
      &mut failures,
      "GetAccount (GET /api/v1/account)",
      acc.code().is_ok(),
      "code != OK",
    );
    let addr = acc.accounts().first().map(|a| a.l1_address());
    check_cond(
      &mut failures,
      "GetAccount (GET /api/v1/account)",
      addr.is_some(),
      "returned no account",
    );
    addr
  } else {
    None
  };
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetApiKeys (GET /api/v1/apikeys)",
    client.execute(&GetApiKeys::all(account_index)),
  ) {
    check_cond(
      &mut failures,
      "GetApiKeys (GET /api/v1/apikeys)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetNextNonce (GET /api/v1/nextNonce)",
    client.execute(&GetNextNonce::new(account_index, api_key_index)),
  ) {
    check_cond(
      &mut failures,
      "GetNextNonce (GET /api/v1/nextNonce)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  // Regression guard for issue #8 (`bo_maker_fee_rate` under `strict-serde`).
  if let Some(resp) = run_call(
    &mut failures,
    "GetAccountLimits (GET /api/v1/accountLimits)",
    client.execute(&GetAccountLimits::new(account_index, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetAccountLimits (GET /api/v1/accountLimits)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let mut discovered_client_order_index = None;
  if let Some(mid) = market_id {
    if let Some(resp) = run_call(
      &mut failures,
      "GetAccountActiveOrders (GET /api/v1/accountActiveOrders)",
      client.execute(&GetAccountActiveOrders::new(
        account_index,
        mid,
        auth_token.clone(),
      )),
    ) {
      let active = resp.into_body();
      check_cond(
        &mut failures,
        "GetAccountActiveOrders (GET /api/v1/accountActiveOrders)",
        active.code().is_ok(),
        "code != OK",
      );
      discovered_client_order_index = active
        .orders()
        .iter()
        .map(|o| o.client_order_index())
        .find(|idx| *idx != ClientOrderIndex::NIL);
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetAccountActiveOrders (GET /api/v1/accountActiveOrders)",
      "skipped: active market_id unavailable from GetOrderBooks",
    );
  }

  if let Some(resp) = run_call(
    &mut failures,
    "GetAccountInactiveOrders (GET /api/v1/accountInactiveOrders)",
    client.execute(&GetAccountInactiveOrders::new(
      account_index,
      5,
      auth_token.clone(),
    )),
  ) {
    let inactive = resp.into_body();
    check_cond(
      &mut failures,
      "GetAccountInactiveOrders (GET /api/v1/accountInactiveOrders)",
      inactive.code().is_ok(),
      "code != OK",
    );
    if discovered_client_order_index.is_none() {
      discovered_client_order_index = inactive
        .orders()
        .iter()
        .map(|o| o.client_order_index())
        .find(|idx| *idx != ClientOrderIndex::NIL);
    }
  }
  pace();

  let client_order_indexes =
    vec![discovered_client_order_index.unwrap_or(ClientOrderIndex::new(1))];
  if let Some(resp) = run_call(
    &mut failures,
    "GetAccountOrders (GET /api/v1/accountOrders)",
    client.execute(
      &GetAccountOrders::new(client_order_indexes, auth_token.clone())
        .with_account_index(account_index),
    ),
  ) {
    check_cond(
      &mut failures,
      "GetAccountOrders (GET /api/v1/accountOrders)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetTrades (authenticated GET /api/v1/trades)",
    client.execute(
      &GetTrades::new(TradeSortBy::Timestamp, 5)
        .with_account_index(account_index)
        .with_auth_token(auth_token.clone()),
    ),
  ) {
    check_cond(
      &mut failures,
      "GetTrades (authenticated GET /api/v1/trades)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetApiTokens (GET /api/v1/tokens)",
    client.execute(&GetApiTokens::new(account_index, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetApiTokens (GET /api/v1/tokens)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetAccountPnL (GET /api/v1/pnl)",
    client.execute(&GetAccountPnL::new(
      account_index,
      CandleResolution::OneDay,
      now_sec - 86_400 * 7,
      now_sec,
      7,
      auth_token.clone(),
    )),
  ) {
    check_cond(
      &mut failures,
      "GetAccountPnL (GET /api/v1/pnl)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetPositionFunding (GET /api/v1/positionFunding)",
    client.execute(&GetPositionFunding::new(
      account_index,
      5,
      auth_token.clone(),
    )),
  ) {
    check_cond(
      &mut failures,
      "GetPositionFunding (GET /api/v1/positionFunding)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetLiquidations (GET /api/v1/liquidations)",
    client.execute(&GetLiquidations::new(account_index, 5, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetLiquidations (GET /api/v1/liquidations)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(addr) = l1_address {
    if let Some(resp) = run_call_or_api_codes(
      &mut failures,
      "GetL1Metadata (GET /api/v1/l1Metadata)",
      client.execute(&GetL1Metadata::new(addr, auth_token.clone())),
      &[ErrorCode::NOT_FOUND],
    ) {
      check_cond(
        &mut failures,
        "GetL1Metadata (GET /api/v1/l1Metadata)",
        resp.into_body().l1_address() == addr,
        "returned l1_address did not match requested address",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetL1Metadata (GET /api/v1/l1Metadata)",
      "skipped: L1 address unavailable from GetAccount",
    );
  }

  if let Some(resp) = run_call(
    &mut failures,
    "GetMakerOnlyApiKeys (GET /api/v1/getMakerOnlyApiKeys)",
    client.execute(&GetMakerOnlyApiKeys::new(account_index, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetMakerOnlyApiKeys (GET /api/v1/getMakerOnlyApiKeys)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(mid) = market_id {
    if let Some(resp) = run_call(
      &mut failures,
      "GetAccountOrderFills (GET /api/v1/accountOrderFills)",
      client.execute(&GetAccountOrderFills::new(
        account_index,
        mid,
        now_sec - 86_400,
        now_sec,
        5,
        auth_token.clone(),
      )),
    ) {
      check_cond(
        &mut failures,
        "GetAccountOrderFills (GET /api/v1/accountOrderFills)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetAccountOrderFills (GET /api/v1/accountOrderFills)",
      "skipped: active market_id unavailable from GetOrderBooks",
    );
  }

  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetExport (GET /api/v1/export)",
    client.execute(
      &GetExport::new(ExportRecordType::Trade, auth_token.clone())
        .with_account_index(account_index),
    ),
    &[
      ErrorCode::EXPORT_NO_DATA_FOUND,
      ErrorCode::EXPORT_QUEUE_FULL,
    ],
  ) {
    check_cond(
      &mut failures,
      "GetExport (GET /api/v1/export)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  // Testnet currently returns `HTTP 400 {"code":22509,"message":"historical data export is not enabled"}`.
  if let Some(addr) = l1_address {
    if let Some(resp) = run_call_or_api_codes(
      &mut failures,
      "GetHistoricalTradesExport (GET /api/v1/export/historicalTrades)",
      client.execute(&GetHistoricalTradesExport::new(
        addr,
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
      check_cond(
        &mut failures,
        "GetHistoricalTradesExport (GET /api/v1/export/historicalTrades)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetHistoricalTradesExport (GET /api/v1/export/historicalTrades)",
      "skipped: L1 address unavailable from GetAccount",
    );
  }

  if let Some(resp) = run_call(
    &mut failures,
    "GetBoPnL (GET /api/v1/portfolio/boPnl)",
    client.execute(&GetBoPnL::new(account_index, auth_token.clone()).with_limit(5)),
  ) {
    check_cond(
      &mut failures,
      "GetBoPnL (GET /api/v1/portfolio/boPnl)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetLeases (GET /api/v1/leases)",
    client.execute(&GetLeases::new(account_index, auth_token.clone()).with_limit(5)),
  ) {
    check_cond(
      &mut failures,
      "GetLeases (GET /api/v1/leases)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetGuildMembership (GET /api/v1/guild/membership)",
    client.execute(&GetGuildMembership::new(account_index, auth_token.clone())),
    &[ErrorCode::GUILD_NOT_MEMBER],
  ) {
    check_cond(
      &mut failures,
      "GetGuildMembership (GET /api/v1/guild/membership)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let my_duel_id = if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetMyGuildDuels (GET /api/v1/guild/myDuels)",
    client.execute(&GetMyGuildDuels::new(account_index, auth_token.clone()).with_limit(5)),
    &[ErrorCode::GUILD_NOT_MEMBER, ErrorCode::GUILD_DUEL_DISABLED],
  ) {
    let body = resp.into_body();
    check_cond(
      &mut failures,
      "GetMyGuildDuels (GET /api/v1/guild/myDuels)",
      body.code().is_ok(),
      "code != OK",
    );
    body.duels().first().map(|d| d.duel_id())
  } else {
    None
  };
  pace();

  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetMyGuildDuel (GET /api/v1/guild/myDuel)",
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
    check_cond(
      &mut failures,
      "GetMyGuildDuel (GET /api/v1/guild/myDuel)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetNotificationHistory (GET /api/v1/notification/history)",
    client.execute(&GetNotificationHistory::new(account_index, auth_token.clone()).with_limit(5)),
  ) {
    check_cond(
      &mut failures,
      "GetNotificationHistory (GET /api/v1/notification/history)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  // Robinhood Chain points endpoint: Lighter Testnet answers `HTTP 400 {"code":29404,"message":"not found"}`.
  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetLivePointsTotal (GET /api/v1/livePoints/total)",
    client.execute(&GetLivePointsTotal::new(account_index, auth_token.clone())),
    &[ErrorCode::NOT_FOUND, ErrorCode::PERMISSION_FORBIDDEN],
  ) {
    check_cond(
      &mut failures,
      "GetLivePointsTotal (GET /api/v1/livePoints/total)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetReferralCode (GET /api/v1/referral/get)",
    client.execute(&GetReferralCode::new(account_index, auth_token.clone())),
    &[
      ErrorCode::NOT_FOUND,
      ErrorCode::REFERRAL_USER_CANT_INVITE,
      ErrorCode::REFERRAL_ONLY_MAIN_ACCOUNT,
    ],
  ) {
    check_cond(
      &mut failures,
      "GetReferralCode (GET /api/v1/referral/get)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  let _ = run_call_or_api_codes(
    &mut failures,
    "GetReferralPoints (GET /api/v1/referral/points)",
    client.execute(&GetReferralPoints::new(account_index, auth_token.clone())),
    &[ErrorCode::NOT_FOUND, ErrorCode::PERMISSION_FORBIDDEN],
  );
  pace();

  if let Some(addr) = l1_address {
    if let Some(resp) = run_call_or_api_codes(
      &mut failures,
      "GetReferralStats (GET /api/v1/referral/stats)",
      client.execute(&GetReferralStats::new(addr, auth_token.clone())),
      &[ErrorCode::NOT_FOUND, ErrorCode::REFERRAL_USER_CANT_INVITE],
    ) {
      check_cond(
        &mut failures,
        "GetReferralStats (GET /api/v1/referral/stats)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();

    if let Some(resp) = run_call_or_api_codes(
      &mut failures,
      "GetUserReferrals (GET /api/v1/referral/userReferrals)",
      client.execute(&GetUserReferrals::new(addr, auth_token.clone()).with_limit(5)),
      &[ErrorCode::NOT_FOUND, ErrorCode::REFERRAL_USER_CANT_INVITE],
    ) {
      check_cond(
        &mut failures,
        "GetUserReferrals (GET /api/v1/referral/userReferrals)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    for skipped in [
      "GetReferralStats (GET /api/v1/referral/stats)",
      "GetUserReferrals (GET /api/v1/referral/userReferrals)",
    ] {
      record_failure(
        &mut failures,
        skipped,
        "skipped: L1 address unavailable from GetAccount",
      );
    }
  }

  let rfq_id = if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "ListRfqs (GET /api/v1/rfq/list)",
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
    check_cond(
      &mut failures,
      "ListRfqs (GET /api/v1/rfq/list)",
      body.code().is_ok(),
      "code != OK",
    );
    body.rfqs().first().map(|r| r.id())
  } else {
    None
  };
  pace();

  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetRfq (GET /api/v1/rfq/get)",
    client.execute(&GetRfq::new(rfq_id.unwrap_or(1), auth_token.clone())),
    &[
      ErrorCode::RFQ_NOT_FOUND,
      ErrorCode::RFQ_NOT_WHITELISTED,
      ErrorCode::RFQ_NOT_OWNER,
      ErrorCode::PERMISSION_FORBIDDEN,
      ErrorCode::NOT_FOUND,
    ],
  ) {
    check_cond(
      &mut failures,
      "GetRfq (GET /api/v1/rfq/get)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetAccountTxs (GET /api/v1/accountTxs)",
    client.execute(&GetAccountTxs::new(account_index, 5, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetAccountTxs (GET /api/v1/accountTxs)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(addr) = l1_address {
    if let Some(resp) = run_call(
      &mut failures,
      "GetDepositHistory (GET /api/v1/deposit/history)",
      client.execute(&GetDepositHistory::new(
        account_index,
        addr,
        auth_token.clone(),
      )),
    ) {
      check_cond(
        &mut failures,
        "GetDepositHistory (GET /api/v1/deposit/history)",
        resp.into_body().code().is_ok(),
        "code != OK",
      );
    }
    pace();
  } else {
    record_failure(
      &mut failures,
      "GetDepositHistory (GET /api/v1/deposit/history)",
      "skipped: L1 address unavailable from GetAccount",
    );
  }

  if let Some(resp) = run_call(
    &mut failures,
    "GetWithdrawHistory (GET /api/v1/withdraw/history)",
    client.execute(&GetWithdrawHistory::new(account_index, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetWithdrawHistory (GET /api/v1/withdraw/history)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  if let Some(resp) = run_call(
    &mut failures,
    "GetTransferHistory (GET /api/v1/transfer/history)",
    client.execute(&GetTransferHistory::new(account_index, auth_token.clone())),
  ) {
    check_cond(
      &mut failures,
      "GetTransferHistory (GET /api/v1/transfer/history)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }
  pace();

  // Testnet fast-bridge/fast-withdraw LP pool may be unconfigured (`ErrorCode::INTERNAL`).
  if let Some(resp) = run_call_or_api_codes(
    &mut failures,
    "GetFastWithdrawalInfo (GET /api/v1/fastwithdraw/info)",
    client.execute(&GetFastWithdrawalInfo::new(
      account_index,
      auth_token.clone(),
    )),
    &[ErrorCode::INTERNAL],
  ) {
    check_cond(
      &mut failures,
      "GetFastWithdrawalInfo (GET /api/v1/fastwithdraw/info)",
      resp.into_body().code().is_ok(),
      "code != OK",
    );
  }

  // Private WS subscribe + unsubscribe lifecycle under strict-serde.
  match TungsteniteWsClient::connect_default(&WsClientOptions::testnet()) {
    Err(err) => record_failure(&mut failures, "Private WS connect", format!("{err:?}")),
    Ok(mut ws) => {
      let mut ws_ok = true;
      match ws.next_event(Some(Duration::from_secs(10))) {
        Ok(Some(connected)) => {
          if !connected.is_connected() {
            record_failure(
              &mut failures,
              "Private WS connected",
              format!("expected WsEvent::Connected, got {connected:?}"),
            );
            ws_ok = false;
          }
        }
        Ok(None) => {
          record_failure(&mut failures, "Private WS connected", "timed out");
          ws_ok = false;
        }
        Err(err) => {
          record_failure(&mut failures, "Private WS connected", format!("{err:?}"));
          ws_ok = false;
        }
      }

      if ws_ok {
        let priv_subs = [
          Subscription::AccountAll(account_index),
          Subscription::UserStats(account_index),
          Subscription::AccountAllOrders(account_index),
        ];
        for sub in &priv_subs {
          let auth = sub.requires_auth().then(|| auth_token.clone());
          if let Err(err) = ws.subscribe(sub.clone(), auth) {
            record_failure(
              &mut failures,
              "Private WS subscribe",
              format!("channel={} err={err:?}", sub.channel_name()),
            );
            ws_ok = false;
          }
        }

        if ws_ok {
          let mut confirmed = BTreeSet::new();
          let deadline = Instant::now() + Duration::from_secs(25);
          while confirmed.len() < priv_subs.len() && Instant::now() < deadline {
            match ws.next_event(Some(Duration::from_secs(5))) {
              Ok(Some(WsEvent::Subscribed(sub))) => {
                confirmed.insert(sub.channel_name());
              }
              Ok(Some(WsEvent::ProtocolError(err))) => {
                record_failure(
                  &mut failures,
                  "Private WS subscribe",
                  format!("unexpected protocol error: {err:?}"),
                );
                break;
              }
              Ok(_) => {}
              Err(err) => {
                record_failure(
                  &mut failures,
                  "Private WS subscribe",
                  format!("decode failed: {err:?}"),
                );
                break;
              }
            }
          }
          if confirmed.len() != priv_subs.len() {
            record_failure(
              &mut failures,
              "Private WS subscribe",
              format!(
                "missing private WS snapshots: expected {}, confirmed={confirmed:?}",
                priv_subs.len()
              ),
            );
          }

          for sub in &priv_subs {
            match ws.unsubscribe(sub) {
              Ok(true) => {}
              Ok(false) => record_failure(
                &mut failures,
                "Private WS unsubscribe",
                format!("channel={} returned false", sub.channel_name()),
              ),
              Err(err) => record_failure(
                &mut failures,
                "Private WS unsubscribe",
                format!("channel={} err={err:?}", sub.channel_name()),
              ),
            }
          }
          let mut local_unsub_count = 0usize;
          let drain_until = Instant::now() + Duration::from_secs(3);
          while Instant::now() < drain_until {
            match ws.next_event(Some(Duration::from_millis(500))) {
              Ok(Some(ev)) => {
                if ev.is_unsubscribed() {
                  local_unsub_count += 1;
                }
                if let WsEvent::ProtocolError(err) = ev {
                  record_failure(
                    &mut failures,
                    "Private WS unsubscribe",
                    format!("unexpected protocol error after unsubscribe: {err:?}"),
                  );
                }
              }
              Ok(None) => {}
              Err(err) => {
                record_failure(
                  &mut failures,
                  "Private WS unsubscribe",
                  format!("decode failed while draining unsubscribed acks: {err:?}"),
                );
                break;
              }
            }
          }
          if local_unsub_count != priv_subs.len() {
            record_failure(
              &mut failures,
              "Private WS unsubscribe",
              format!(
                "expected {} local WsEvent::Unsubscribed events, got {local_unsub_count}",
                priv_subs.len()
              ),
            );
          }
        }
      }

      if let Err(err) = ws.close() {
        record_failure(&mut failures, "Private WS close", format!("{err:?}"));
      }
    }
  }

  finish_live_failures("tier1_testnet_private_read_strict_serde", &failures);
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
