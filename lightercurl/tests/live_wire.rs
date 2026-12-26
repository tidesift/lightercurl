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
  fs,
  path::{Path, PathBuf},
  process::Command,
  thread,
  time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use alloy_primitives::Address;
#[cfg(feature = "reqwest")]
use lightercurl::ReqwestHttpClient;
#[cfg(feature = "tokio-tungstenite")]
use lightercurl::TokioTungsteniteWsClient;
use lightercurl::{
  Decimal, HttpClientError, TungsteniteWsClient, UreqHttpClient, WsClientOptions,
  proto::{
    DecodeError, EndpointOptions, Environment, SignedTx,
    http::{
      HttpOperation,
      account::{
        BuyVolumeQuota, ChangeAccountTier, CreateApiToken, GetAccount, GetAccountActiveOrders,
        GetAccountInactiveOrders, GetAccountLimits, GetAccountMetadata, GetAccountOrderFills,
        GetAccountOrders, GetAccountPnL, GetAccountsByL1Address, GetApiKeys, GetApiTokens,
        GetExport, GetHistoricalTradesExport, GetL1Metadata, GetLiquidations, GetMakerOnlyApiKeys,
        GetNextNonce, GetPnlLeaderboard, GetPositionFunding, GetPublicPoolsMetadata,
        RevokeApiToken, SetAccountMetadata, SetApiKeyRestrictions, SetMakerOnlyApiKeys,
      },
      binary_options::{
        CreateEvent, GetBoPnL, GetEvents, GetOperatorMarkets, GetUpDownCandles,
        RegisterEventOrderBook, UpdateEvent,
      },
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
        GetOrderBookOrders, GetOrderBooks, GetRecentTrades, GetTrades, TradeSortBy,
      },
      notifications::{AckNotification, GetNotificationHistory},
      points::{GetLeaderboard, GetLivePointsTotal},
      referral::{
        CreateReferralCode, GetReferralCode, GetReferralPoints, GetReferralStats, GetUserReferrals,
        UpdateReferralCode, UpdateReferralKickback, UseReferralCode,
      },
      rfq::{CreateRfq, GetRfq, ListRfqs, RespondToRfq, UpdateRfq},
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
    ws::WsEvent,
  },
  transport::HttpClientOptions,
  types::{
    enums::{
      CandleResolution, ErrorCode, ExchangeMetricKind, ExchangeMetricPeriod, ExecuteStatsPeriod,
      ExplorerStatsPeriod, ExportRecordType, GuildDuelListStatus, GuildDuelMetric, MarginMode,
      MarginUpdateDirection, MarketStatus, MarketType, PartnerStatsPeriod, PointsLeaderboardType,
      RfqDirection, RfqResponseStatus, RfqUpdateStatus, TokenAssetType, TokenMarketKind, TxStatus,
      TxType, UpDownCandleResolution,
    },
    ids::{AccountIndex, ApiKeyIndex, ClientOrderIndex, MIN_SUB_ACCOUNT_INDEX, MarketId},
    rest::tx::{
      ApproveIntegratorTxInfo, BinaryOptionsOperatorCreateMarketTxInfo,
      BinaryOptionsOperatorSettleMarketTxInfo, BinaryOptionsOperatorUpdateMarketTxInfo,
      BurnSharesTxInfo, CancelAllOrdersTxInfo, CancelOrderTxInfo, ChangeEcdsaPubKeyTxInfo,
      ChangePubKeyTxInfo, CreateGroupedOrdersTxInfo, CreateOrderTxInfo, CreatePublicPoolTxInfo,
      CreateSubAccountTxInfo, EnrichedTx, MintSharesTxInfo, ModifyOrderTxInfo, StakeAssetsTxInfo,
      TransferTxInfo, UnstakeAssetsTxInfo, UpdateAccountAssetConfigTxInfo,
      UpdateAccountConfigTxInfo, UpdateLeverageTxInfo, UpdateMarginTxInfo, UpdatePublicPoolTxInfo,
      WithdrawTxInfo,
    },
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

const NONEXISTENT_POOL_INDEX: i64 = MIN_SUB_ACCOUNT_INDEX + 1;
const EPHEMERAL_TOKEN_NAME: &str = "ci-live-ephemeral-token";

struct TestnetCtx {
  client: UreqHttpClient,
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  auth_token: String,
}

impl TestnetCtx {
  fn from_env() -> Self {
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
    Self {
      client: live_http_client(Environment::LIGHTER_TESTNET),
      account_index,
      api_key_index,
      auth_token,
    }
  }
}

struct SignedTxOutput {
  tx_type: TxType,
  tx_info: String,
}

struct EphemeralMaterial {
  auth_token: String,
  api_key_index: ApiKeyIndex,
  l1_address: Address,
  pub_key_hex: String,
  l1_signature: String,
}

struct LiveMarketChoice {
  market_id: MarketId,
  size_decimals: u8,
  price_decimals: u8,
  default_imf: u16,
  min_imf: u16,
  mark_price: f64,
  best_bid: f64,
  ioc_base_scaled: i64,
  resting_base_scaled: i64,
  ref_price_scaled: u32,
  resting_bid_px: u32,
  modified_bid_px: u32,
  tp_trigger_px: u32,
  tp_limit_px: u32,
  ioc_buy_px: u32,
}

fn signer_script_path() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .expect("lightercurl crate lives under workspace root")
    .join("ci")
    .join("mint_testnet_tx.py")
}

fn signer_python() -> String {
  std::env::var("LIGHTERCURL_SIGNER_PYTHON").unwrap_or_else(|_| String::from("python3"))
}

fn now_unix_ms() -> i64 {
  i64::try_from(
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("system clock after UNIX_EPOCH")
      .as_millis(),
  )
  .expect("unix milliseconds fit in i64")
}

fn sign_testnet_tx(
  op: &str,
  nonce: i64,
  ephemeral: bool,
  params: &serde_json::Value,
) -> Result<SignedTxOutput, String> {
  let script = signer_script_path();
  let mut cmd = Command::new(signer_python());
  cmd
    .arg("-B")
    .arg(&script)
    .arg("sign")
    .arg("--op")
    .arg(op)
    .arg("--nonce")
    .arg(nonce.to_string())
    .arg("--params-json")
    .arg(params.to_string());
  if ephemeral {
    cmd.arg("--ephemeral");
  }
  let output = cmd
    .output()
    .map_err(|err| format!("failed to spawn signer helper for {op}: {err}"))?;
  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr);
    return Err(format!(
      "signer helper rejected {op} (status={}): {}",
      output.status,
      stderr.trim()
    ));
  }
  let parsed: serde_json::Value = serde_json::from_slice(&output.stdout)
    .map_err(|err| format!("signer helper emitted invalid JSON for {op}: {err}"))?;
  let tx_type_raw = parsed
    .get("tx_type")
    .and_then(serde_json::Value::as_u64)
    .and_then(|v| u8::try_from(v).ok())
    .ok_or_else(|| format!("missing u8 tx_type from signer helper for {op}"))?;
  let tx_info = parsed
    .get("tx_info")
    .and_then(serde_json::Value::as_str)
    .ok_or_else(|| format!("missing tx_info string from signer helper for {op}"))?
    .to_owned();
  Ok(SignedTxOutput {
    tx_type: TxType::from_code(tx_type_raw),
    tx_info,
  })
}

fn mint_ephemeral_material() -> EphemeralMaterial {
  let script = signer_script_path();
  let output = Command::new(signer_python())
    .arg("-B")
    .arg(&script)
    .arg("ephemeral-auth-token")
    .output()
    .expect("failed to spawn signer helper for ephemeral-auth-token");
  assert!(
    output.status.success(),
    "ephemeral-auth-token failed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let parsed: serde_json::Value =
    serde_json::from_slice(&output.stdout).expect("ephemeral-auth-token must emit valid JSON");
  let auth_token = parsed["auth_token"]
    .as_str()
    .expect("missing ephemeral auth_token")
    .to_owned();
  let api_key_index = ApiKeyIndex::try_new(
    u8::try_from(
      parsed["api_key_index"]
        .as_u64()
        .expect("missing ephemeral api_key_index"),
    )
    .expect("ephemeral api_key_index fits in u8"),
  )
  .expect("ephemeral api_key_index in 0..=254");
  let l1_address: Address = parsed["l1_address"]
    .as_str()
    .expect("missing ephemeral l1_address")
    .parse()
    .expect("valid ephemeral L1 address");
  let pub_key_hex = parsed["pub_key_hex"]
    .as_str()
    .expect("missing ephemeral pub_key_hex")
    .to_owned();
  let l1_signature = parsed["l1_signature"]
    .as_str()
    .expect("missing ephemeral l1_signature")
    .to_owned();
  EphemeralMaterial {
    auth_token,
    api_key_index,
    l1_address,
    pub_key_hex,
    l1_signature,
  }
}

fn record_tracked_market_in_state_file(
  market_id: MarketId,
  imf_ticks: u16,
  margin_mode: MarginMode,
) {
  let Ok(path) = std::env::var("LIGHTERCURL_STATE_FILE") else {
    return;
  };
  let Ok(raw) = fs::read_to_string(&path) else {
    return;
  };
  let Ok(mut doc) = serde_json::from_str::<serde_json::Value>(&raw) else {
    return;
  };
  if let Some(root) = doc.as_object_mut() {
    let tracked = root
      .entry("tracked_markets")
      .or_insert_with(|| serde_json::json!({}));
    if let Some(map) = tracked.as_object_mut() {
      map.entry(market_id.to_string()).or_insert_with(|| {
        serde_json::json!({
          "initial_margin_fraction": imf_ticks,
          "margin_mode": margin_mode.as_code(),
        })
      });
    }
  }
  if let Ok(serialized) = serde_json::to_string_pretty(&doc) {
    let _ = fs::write(&path, serialized);
  }
}

fn fetch_next_nonce(ctx: &TestnetCtx) -> Result<i64, String> {
  let resp = ctx
    .client
    .execute(&GetNextNonce::new(ctx.account_index, ctx.api_key_index))
    .map_err(|err| format!("GET /api/v1/nextNonce failed: {err:?}"))?
    .into_body();
  if !resp.code().is_ok() {
    return Err(format!("nextNonce returned code {:?}", resp.code()));
  }
  Ok(resp.nonce().get())
}

fn poll_tx_settled(client: &UreqHttpClient, tx_hash: &str) -> Result<EnrichedTx, String> {
  for _ in 0..20 {
    thread::sleep(Duration::from_secs(1));
    if let Ok(resp) = client.execute(&GetTx::by_hash(tx_hash.to_owned())) {
      let tx = resp.into_body();
      if matches!(tx.status(), TxStatus::Executed | TxStatus::Failed) {
        return Ok(tx);
      }
    }
  }
  Err(format!(
    "tx_hash={tx_hash} did not settle to Executed or Failed within 20s"
  ))
}

fn submit_and_expect_executed(
  ctx: &TestnetCtx,
  label: &str,
  signed: SignedTxOutput,
  price_protection: bool,
) -> Result<EnrichedTx, String> {
  let req = SendTx::from(
    SignedTx::new(signed.tx_type, signed.tx_info).with_price_protection(price_protection),
  );
  let resp = ctx
    .client
    .execute(&req)
    .map_err(|err| format!("{label}: SendTx failed: {err:?}"))?
    .into_body();
  if !resp.code().is_ok() || resp.tx_hash().is_empty() {
    return Err(format!("{label}: unexpected SendTx response: {resp:?}"));
  }
  let tx_hash = resp.tx_hash().to_owned();
  let settled = poll_tx_settled(&ctx.client, &tx_hash)?;
  if settled.status() != TxStatus::Executed {
    return Err(format!(
      "{label}: expected TxStatus::Executed, got {:?} (tx_hash={tx_hash})",
      settled.status()
    ));
  }
  Ok(settled)
}

fn imf_pct_to_ticks(pct: Decimal) -> u16 {
  let f: f64 = pct.to_string().parse().unwrap_or(5.0);
  let ticks = (f * 100.0).round() as i64;
  u16::try_from(ticks.clamp(100, 10_000)).unwrap_or(500)
}

fn scale_price_u32(price: f64, decimals: u8, ceil: bool) -> u32 {
  let scaled = price * 10_f64.powi(i32::from(decimals));
  let rounded = if ceil { scaled.ceil() } else { scaled.floor() };
  u32::try_from((rounded as i64).max(1)).unwrap_or(1)
}

fn decimal_to_scaled_i64(val: Decimal, decimals: u8, ceil: bool) -> i64 {
  let f: f64 = val.to_string().parse().expect("valid decimal float");
  let scaled = f * 10_f64.powi(i32::from(decimals));
  let rounded = if ceil { scaled.ceil() } else { scaled.floor() };
  (rounded as i64).max(1)
}

fn pick_market_for_live_orders(client: &UreqHttpClient) -> Result<LiveMarketChoice, String> {
  let details_resp = client
    .execute(&GetOrderBookDetails::all())
    .map_err(|err| format!("GET /api/v1/orderBookDetails failed: {err:?}"))?
    .into_body();
  if !details_resp.code().is_ok() {
    return Err(format!(
      "orderBookDetails code != OK ({:?})",
      details_resp.code()
    ));
  }

  let mut candidates: Vec<_> = details_resp
    .order_book_details()
    .iter()
    .filter(|d| {
      d.status() == MarketStatus::Active
        && !d.is_frozen()
        && !d.market_config().force_reduce_only()
        && !d.market_config().hidden()
        && d.mark_price().is_positive()
    })
    .collect();
  candidates.sort_by(|a, b| {
    b.daily_quote_token_volume()
      .total_cmp(&a.daily_quote_token_volume())
  });

  let mut best: Option<(f64, LiveMarketChoice)> = None;
  for d in candidates.into_iter().take(8) {
    pace();
    let Ok(ob_resp) = client.execute(&GetOrderBookOrders::new(d.market_id(), 5)) else {
      continue;
    };
    let ob = ob_resp.into_body();
    if !ob.code().is_ok() || ob.bids().is_empty() || ob.asks().is_empty() {
      continue;
    }
    let Ok(best_bid) = ob.bids()[0].price().to_string().parse::<f64>() else {
      continue;
    };
    let Ok(best_ask) = ob.asks()[0].price().to_string().parse::<f64>() else {
      continue;
    };
    let Ok(mark_price) = d.mark_price().to_string().parse::<f64>() else {
      continue;
    };
    if !(best_bid > 0.0 && best_ask > best_bid && mark_price > 0.0) {
      continue;
    }
    if ((best_ask - mark_price).abs() / mark_price) > 0.03
      || ((mark_price - best_bid).abs() / mark_price) > 0.03
    {
      continue;
    }
    let min_base_f: f64 = d.min_base_amount().to_string().parse().unwrap_or(0.0);
    let min_quote_f: f64 = d.min_quote_amount().to_string().parse().unwrap_or(0.0);
    let base_scale = 10_f64.powi(i32::from(d.size_decimals()));
    let ioc_base_f = min_base_f.max((min_quote_f * 1.08) / best_ask);
    let ioc_base_scaled = (ioc_base_f * base_scale).ceil().max(1.0) as i64;
    let notional_usd = (ioc_base_scaled as f64 / base_scale) * best_ask;
    if notional_usd > 20.0 {
      continue;
    }
    let spread_frac = (best_ask - best_bid) / mark_price;
    let taker_fee_f: f64 = d.taker_fee().to_string().parse().unwrap_or(0.001);
    let est_cost = notional_usd * (spread_frac + 2.0 * taker_fee_f);
    if est_cost >= 0.50 {
      continue;
    }

    let resting_bid_f = best_bid * 0.75;
    let modified_bid_f = best_bid * 0.74;
    let ref_price_scaled = scale_price_u32(best_bid, d.price_decimals(), false);
    let resting_bid_px = scale_price_u32(resting_bid_f, d.price_decimals(), false);
    let mut modified_bid_px = scale_price_u32(modified_bid_f, d.price_decimals(), false);
    if modified_bid_px >= resting_bid_px && resting_bid_px > 1 {
      modified_bid_px = resting_bid_px - 1;
    }
    if resting_bid_px == 0 || modified_bid_px == 0 || resting_bid_px == modified_bid_px {
      continue;
    }
    let resting_base_f = min_base_f.max((min_quote_f * 1.18) / modified_bid_f);
    let resting_base_scaled = (resting_base_f * base_scale).ceil().max(1.0) as i64;
    let tp_trigger_px = scale_price_u32(best_ask * 1.25, d.price_decimals(), true);
    let tp_limit_px = scale_price_u32(best_ask * 1.24, d.price_decimals(), false);
    let ioc_buy_cap = mark_price.min(best_ask) * 1.04;
    let ioc_buy_f = (best_ask * 1.015).min(ioc_buy_cap);
    let ioc_buy_px = scale_price_u32(ioc_buy_f, d.price_decimals(), true);

    let choice = LiveMarketChoice {
      market_id: d.market_id(),
      size_decimals: d.size_decimals(),
      price_decimals: d.price_decimals(),
      default_imf: d.default_initial_margin_fraction(),
      min_imf: d.min_initial_margin_fraction(),
      mark_price,
      best_bid,
      ioc_base_scaled,
      resting_base_scaled,
      ref_price_scaled,
      resting_bid_px,
      modified_bid_px,
      tp_trigger_px,
      tp_limit_px,
      ioc_buy_px,
    };
    if best.as_ref().is_none_or(|(cost, _)| est_cost < *cost) {
      best = Some((est_cost, choice));
    }
  }

  best.map(|(_, c)| c).ok_or_else(|| {
    String::from("no active liquid perp market fits the <= $20 notional / < $0.50 cost bounds")
  })
}

fn read_market_margin_settings(
  ctx: &TestnetCtx,
  market_id: MarketId,
  default_imf: u16,
) -> Result<(u16, MarginMode), String> {
  let acc = ctx
    .client
    .execute(&GetAccount::by_index(ctx.account_index))
    .map_err(|err| format!("GET /api/v1/account failed: {err:?}"))?
    .into_body();
  if !acc.code().is_ok() {
    return Err(format!("account code != OK ({:?})", acc.code()));
  }
  let detailed = acc
    .accounts()
    .first()
    .ok_or_else(|| String::from("account response returned no entries"))?;
  if let Some(pos) = detailed
    .positions()
    .iter()
    .find(|p| p.market_id() == market_id)
  {
    Ok((
      imf_pct_to_ticks(pos.initial_margin_fraction()),
      pos.margin_mode(),
    ))
  } else {
    Ok((default_imf, MarginMode::Cross))
  }
}

/// Verifies that a refused-on-purpose HTTP operation is rejected with the exact pinned Lighter
/// JSON API error code (never accepted with `code == 200`, never a transport error, HTML/WAF
/// block, or `strict-serde` decode failure).
fn expect_http_refusal<T, E: std::fmt::Debug>(
  failures: &mut Vec<String>,
  label: &str,
  result: Result<T, HttpClientError<E>>,
  body_code: impl FnOnce(&T) -> ErrorCode,
  expected: ErrorCode,
) {
  match result {
    Ok(resp) => {
      let code = body_code(&resp);
      if code.is_ok() {
        record_failure(
          failures,
          label,
          "server unexpectedly accepted refused-on-purpose request (code=200)",
        );
      } else if code != expected {
        record_failure(
          failures,
          label,
          format!(
            "expected refusal code {}, got {}",
            expected.get(),
            code.get()
          ),
        );
      } else {
        eprintln!("REFUSED_HTTP_OK_ENVELOPE {label}: code={}", code.get());
      }
    }
    Err(err) => {
      if let Some(code) = api_error_code(&err) {
        if code != expected {
          record_failure(
            failures,
            label,
            format!(
              "expected refusal code {}, got {}",
              expected.get(),
              code.get()
            ),
          );
        } else {
          eprintln!("REFUSED_HTTP {label}: code={}", code.get());
        }
      } else {
        record_failure(
          failures,
          label,
          format!("expected Lighter JSON API refusal, got non-API error: {err:?}"),
        );
      }
    }
  }
}

/// Submits a refused-on-purpose signed L2 transaction and verifies refusal either synchronously
/// (`DecodeError::Api` with a pinned `ErrorCode`) or on settlement (`GetTx` status ==
/// `TxStatus::Failed`). Fails red if the server executes the transaction (`TxStatus::Executed`),
/// and always re-queries `GetNextNonce` after the refusal rather than incrementing locally.
fn submit_and_expect_tx_refusal(
  ctx: &TestnetCtx,
  failures: &mut Vec<String>,
  label: &str,
  signed: SignedTxOutput,
  ephemeral: bool,
  expected_codes: &[ErrorCode],
) {
  let req = SendTx::from(SignedTx::new(signed.tx_type, signed.tx_info));
  match ctx.client.execute(&req) {
    Err(err) => {
      if let Some(code) = api_error_code(&err) {
        if !expected_codes.contains(&code) {
          record_failure(
            failures,
            label,
            format!(
              "expected refusal code in {expected_codes:?}, got {}",
              code.get()
            ),
          );
        } else {
          eprintln!(
            "REFUSED_L2_SYNC {label} (ephemeral={ephemeral}): code={}",
            code.get()
          );
        }
      } else {
        record_failure(
          failures,
          label,
          format!("expected Lighter JSON API refusal, got non-API error: {err:?}"),
        );
      }
    }
    Ok(resp) => {
      let body = resp.into_body();
      if !body.code().is_ok() {
        if !expected_codes.contains(&body.code()) {
          record_failure(
            failures,
            label,
            format!(
              "expected refusal code in {expected_codes:?}, got {}",
              body.code().get()
            ),
          );
        } else {
          eprintln!(
            "REFUSED_L2_ENVELOPE {label} (ephemeral={ephemeral}): code={}",
            body.code().get()
          );
        }
      } else {
        // HTTP 200 on SendTx is admission only; poll GetTx to verify on-chain failure.
        match poll_tx_settled(&ctx.client, body.tx_hash()) {
          Ok(settled) => match settled.status() {
            TxStatus::Failed => {
              eprintln!("REFUSED_L2_EXEC {label} (ephemeral={ephemeral}): status=Failed");
            }
            TxStatus::Executed => {
              record_failure(
                failures,
                label,
                format!(
                  "server unexpectedly EXECUTED refused-on-purpose tx (ephemeral={ephemeral})"
                ),
              );
            }
            other => {
              record_failure(
                failures,
                label,
                format!("unexpected settled tx status {other:?}"),
              );
            }
          },
          Err(err) => record_failure(failures, label, err),
        }
      }
    }
  }
  // Always ask the server for the next nonce after every refusal; never increment locally.
  if let Err(err) = fetch_next_nonce(ctx) {
    record_failure(failures, label, format!("post-refusal GetNextNonce: {err}"));
  }
}

fn run_do_and_undo_http_ops(ctx: &TestnetCtx, failures: &mut Vec<String>) {
  // 1. CreateApiToken + RevokeApiToken (do and undo).
  let token_expiry = now_unix_sec() + 3_600;
  if let Some(resp) = run_call(
    failures,
    "CreateApiToken (POST /api/v1/tokens/create)",
    ctx.client.execute(&CreateApiToken::new(
      ctx.account_index,
      EPHEMERAL_TOKEN_NAME,
      token_expiry,
      false,
      ctx.auth_token.clone(),
    )),
  ) {
    let created = resp.into_body();
    check_cond(
      failures,
      "CreateApiToken",
      created.code().is_ok() && created.token_id() > 0 && !created.revoked(),
      "unexpected created token fields",
    );
    let token_id = created.token_id();
    pace();

    if let Some(list_resp) = run_call(
      failures,
      "GetApiTokens (verify CreateApiToken)",
      ctx.client.execute(&GetApiTokens::new(
        ctx.account_index,
        ctx.auth_token.clone(),
      )),
    ) {
      let found = list_resp
        .into_body()
        .api_tokens()
        .iter()
        .any(|t| t.token_id() == token_id && !t.revoked());
      check_cond(
        failures,
        "CreateApiToken visibility",
        found,
        "newly created token not listed as active",
      );
    }
    pace();

    if let Some(rev_resp) = run_call(
      failures,
      "RevokeApiToken (POST /api/v1/tokens/revoke)",
      ctx.client.execute(&RevokeApiToken::new(
        ctx.account_index,
        token_id,
        ctx.auth_token.clone(),
      )),
    ) {
      let revoked = rev_resp.into_body();
      check_cond(
        failures,
        "RevokeApiToken",
        revoked.code().is_ok() && revoked.token_id() == token_id && revoked.revoked(),
        "token did not report revoked=true",
      );
    }
    pace();
  }

  // 2. SetAccountMetadata: snapshot -> update -> verify -> restore original.
  let master_account_index = if ctx.account_index.is_master() {
    ctx.account_index
  } else {
    ctx
      .client
      .execute(&GetAccount::by_index(ctx.account_index))
      .ok()
      .and_then(|r| r.into_body().accounts().first().map(|a| a.l1_address()))
      .and_then(|addr| ctx.client.execute(&GetAccountsByL1Address::new(addr)).ok())
      .and_then(|r| r.into_body().sub_accounts().first().map(|a| a.index()))
      .unwrap_or(ctx.account_index)
  };
  pace();

  if let Some(meta_resp) = run_call(
    failures,
    "GetAccountMetadata (snapshot before SetAccountMetadata)",
    ctx.client.execute(
      &GetAccountMetadata::by_index(ctx.account_index).authenticated(ctx.auth_token.clone()),
    ),
  ) {
    let body = meta_resp.into_body();
    if let Some(orig) = body.account_metadatas().first() {
      let orig_name = orig.name().to_owned();
      let orig_desc = orig.description().to_owned();
      let orig_color = orig
        .metadata()
        .map(|m| m.color().to_owned())
        .unwrap_or_default();
      let temp_desc = if orig_desc == "ci-live-probe" {
        "ci-live-probe-alt"
      } else {
        "ci-live-probe"
      };
      let temp_json = serde_json::json!({
        "name": orig_name,
        "description": temp_desc,
        "metadata": { "color": orig_color },
      })
      .to_string();
      let restore_json = serde_json::json!({
        "name": orig_name,
        "description": orig_desc,
        "metadata": { "color": orig_color },
      })
      .to_string();
      pace();

      if let Some(set_resp) = run_call(
        failures,
        "SetAccountMetadata (write temp)",
        ctx.client.execute(&SetAccountMetadata::new(
          master_account_index,
          ctx.account_index,
          ctx.api_key_index,
          temp_json,
          ctx.auth_token.clone(),
        )),
      ) {
        check_cond(
          failures,
          "SetAccountMetadata (write temp)",
          set_resp.into_body().code().is_ok(),
          "code != OK",
        );
      }
      pace();

      if let Some(check_resp) = run_call(
        failures,
        "GetAccountMetadata (verify temp)",
        ctx.client.execute(
          &GetAccountMetadata::by_index(ctx.account_index).authenticated(ctx.auth_token.clone()),
        ),
      ) {
        let got_desc = check_resp
          .into_body()
          .account_metadatas()
          .first()
          .map(|m| m.description().to_owned())
          .unwrap_or_default();
        check_cond(
          failures,
          "SetAccountMetadata (verify temp)",
          got_desc == temp_desc,
          "temporary metadata description not observed",
        );
      }
      pace();

      if let Some(restore_resp) = run_call(
        failures,
        "SetAccountMetadata (restore original)",
        ctx.client.execute(&SetAccountMetadata::new(
          master_account_index,
          ctx.account_index,
          ctx.api_key_index,
          restore_json,
          ctx.auth_token.clone(),
        )),
      ) {
        check_cond(
          failures,
          "SetAccountMetadata (restore original)",
          restore_resp.into_body().code().is_ok(),
          "code != OK",
        );
      }
      pace();
    } else {
      record_failure(
        failures,
        "SetAccountMetadata",
        "accountMetadata returned no entries to snapshot",
      );
    }
  }
}

fn run_do_and_undo_l2_txs(ctx: &TestnetCtx, market: &LiveMarketChoice, failures: &mut Vec<String>) {
  // 1. L2CancelAllOrders over WebSocket `jsonapi/sendtx` (issue #6 regression guard).
  match fetch_next_nonce(ctx).and_then(|nonce| {
    sign_testnet_tx(
      "cancel_all_orders",
      nonce,
      false,
      &serde_json::json!({ "time_in_force": 0, "timestamp_ms": 0 }),
    )
  }) {
    Err(err) => record_failure(failures, "WS L2CancelAllOrders (sign)", err),
    Ok(signed) => {
      match serde_json::from_str::<CancelAllOrdersTxInfo>(&signed.tx_info) {
        Ok(parsed) => {
          check_cond(
            failures,
            "CancelAllOrdersTxInfo strict-serde",
            parsed.time() == 0,
            "expected immediate cancel-all time == 0",
          );
        }
        Err(err) => record_failure(
          failures,
          "CancelAllOrdersTxInfo strict-serde",
          format!("{err}"),
        ),
      }
      match TungsteniteWsClient::connect_default(&WsClientOptions::testnet()) {
        Err(err) => record_failure(failures, "WS L2CancelAllOrders connect", format!("{err:?}")),
        Ok(mut ws) => {
          let connected = ws
            .next_event(Some(Duration::from_secs(10)))
            .ok()
            .flatten()
            .is_some_and(|e| e.is_connected());
          check_cond(
            failures,
            "WS L2CancelAllOrders greeting",
            connected,
            "expected WsEvent::Connected",
          );
          let ws_req = SignedTx::new(signed.tx_type, signed.tx_info)
            .with_price_protection(true)
            .into_ws_request(Some("ci-ws-sendtx-1".into()));
          if let Err(err) = ws.send_tx(ws_req) {
            record_failure(failures, "WS L2CancelAllOrders send", format!("{err:?}"));
          } else {
            let deadline = Instant::now() + Duration::from_secs(15);
            let mut ack = None;
            while Instant::now() < deadline {
              match ws.next_event(Some(Duration::from_secs(3))) {
                Ok(Some(WsEvent::SendTxResponse(resp))) => {
                  ack = Some(resp);
                  break;
                }
                Ok(Some(WsEvent::ProtocolError(err))) => {
                  record_failure(
                    failures,
                    "WS L2CancelAllOrders response",
                    format!("protocol error: {err:?}"),
                  );
                  break;
                }
                Ok(_) => {}
                Err(err) => {
                  record_failure(
                    failures,
                    "WS L2CancelAllOrders response",
                    format!("decode error: {err:?}"),
                  );
                  break;
                }
              }
            }
            if let Some(resp) = ack {
              check_cond(
                failures,
                "WS L2CancelAllOrders ack",
                resp.id() == Some("ci-ws-sendtx-1")
                  && resp.code().is_ok()
                  && !resp.tx_hash().is_empty(),
                "invalid WS SendTxResponse fields",
              );
              match poll_tx_settled(&ctx.client, resp.tx_hash()) {
                Ok(tx) => check_cond(
                  failures,
                  "WS L2CancelAllOrders settle",
                  tx.status() == TxStatus::Executed,
                  "expected TxStatus::Executed",
                ),
                Err(err) => record_failure(failures, "WS L2CancelAllOrders settle", err),
              }
            } else {
              record_failure(
                failures,
                "WS L2CancelAllOrders ack",
                "timed out waiting for WsEvent::SendTxResponse",
              );
            }
          }
          let _ = ws.close();
        }
      }
    }
  }
  pace();

  // 2. REST SendTxBatch with two consecutive immediate L2CancelAllOrders txs.
  match fetch_next_nonce(ctx).and_then(|nonce| {
    let params = serde_json::json!({ "time_in_force": 0, "timestamp_ms": 0 });
    let tx1 = sign_testnet_tx("cancel_all_orders", nonce, false, &params)?;
    let tx2 = sign_testnet_tx("cancel_all_orders", nonce + 1, false, &params)?;
    Ok((tx1, tx2))
  }) {
    Err(err) => record_failure(failures, "SendTxBatch (sign)", err),
    Ok((tx1, tx2)) => {
      let batch = SendTxBatch::from_signed_txs(&[
        SignedTx::new(tx1.tx_type, tx1.tx_info),
        SignedTx::new(tx2.tx_type, tx2.tx_info),
      ])
      .expect("valid 2-tx batch");
      if let Some(resp) = run_call(
        failures,
        "SendTxBatch (POST /api/v1/sendTxBatch)",
        ctx.client.execute(&batch),
      ) {
        let body = resp.into_body();
        check_cond(
          failures,
          "SendTxBatch",
          body.code().is_ok() && body.tx_hash().len() == 2,
          "expected code=200 and 2 tx hashes",
        );
        for hash in body.tx_hash() {
          match poll_tx_settled(&ctx.client, hash.as_str()) {
            Ok(tx) => check_cond(
              failures,
              "SendTxBatch tx settle",
              tx.status() == TxStatus::Executed,
              "expected TxStatus::Executed",
            ),
            Err(err) => record_failure(failures, "SendTxBatch tx settle", err),
          }
        }
      }
    }
  }
  pace();

  // 3. Resting PostOnly L2CreateOrder (far from price, 5m expiry) -> L2ModifyOrder -> L2CancelOrder.
  let now_ms = now_unix_ms();
  let coi = (now_ms % 1_000_000_000) + 101;
  let create_params = serde_json::json!({
    "market_index": market.market_id.get(),
    "client_order_index": coi,
    "base_amount": market.resting_base_scaled,
    "price": market.resting_bid_px,
    "ref_price": market.ref_price_scaled,
    "is_ask": 0,
    "order_type": 0,
    "time_in_force": 2,
    "reduce_only": 0,
    "trigger_price": 0,
    "order_expiry": now_ms + 300_000,
  });
  let mut placed_order_index: Option<i64> = None;
  match fetch_next_nonce(ctx)
    .and_then(|nonce| sign_testnet_tx("create_order_resting", nonce, false, &create_params))
  {
    Err(err) => record_failure(failures, "L2CreateOrder resting (sign)", err),
    Ok(signed) => {
      if let Err(err) = serde_json::from_str::<CreateOrderTxInfo>(&signed.tx_info) {
        record_failure(failures, "CreateOrderTxInfo strict-serde", format!("{err}"));
      }
      match submit_and_expect_executed(ctx, "L2CreateOrder resting", signed, true) {
        Err(err) => record_failure(failures, "L2CreateOrder resting", err),
        Ok(_) => {
          for _ in 0..8 {
            thread::sleep(Duration::from_millis(600));
            if let Ok(resp) = ctx.client.execute(&GetAccountActiveOrders::new(
              ctx.account_index,
              market.market_id,
              ctx.auth_token.clone(),
            )) {
              let target = ClientOrderIndex::new(coi);
              if let Some(ord) = resp
                .into_body()
                .orders()
                .iter()
                .find(|o| o.client_order_index() == target)
              {
                placed_order_index = Some(ord.order_index().get());
                break;
              }
            }
          }
          check_cond(
            failures,
            "L2CreateOrder resting visibility",
            placed_order_index.is_some(),
            "resting post-only order not visible in GetAccountActiveOrders",
          );
        }
      }
    }
  }
  pace();

  if let Some(order_index) = placed_order_index {
    let mod_params = serde_json::json!({
      "market_index": market.market_id.get(),
      "order_index": order_index,
      "base_amount": market.resting_base_scaled,
      "price": market.modified_bid_px,
      "ref_price": market.ref_price_scaled,
      "is_ask": 0,
      "trigger_price": 0,
    });
    match fetch_next_nonce(ctx)
      .and_then(|nonce| sign_testnet_tx("modify_order", nonce, false, &mod_params))
    {
      Err(err) => record_failure(failures, "L2ModifyOrder (sign)", err),
      Ok(signed) => {
        if let Err(err) = serde_json::from_str::<ModifyOrderTxInfo>(&signed.tx_info) {
          record_failure(failures, "ModifyOrderTxInfo strict-serde", format!("{err}"));
        }
        if let Err(err) = submit_and_expect_executed(ctx, "L2ModifyOrder", signed, true) {
          record_failure(failures, "L2ModifyOrder", err);
        }
      }
    }
    pace();

    let cancel_params = serde_json::json!({
      "market_index": market.market_id.get(),
      "order_index": order_index,
    });
    match fetch_next_nonce(ctx)
      .and_then(|nonce| sign_testnet_tx("cancel_order", nonce, false, &cancel_params))
    {
      Err(err) => record_failure(failures, "L2CancelOrder (sign)", err),
      Ok(signed) => {
        if let Err(err) = serde_json::from_str::<CancelOrderTxInfo>(&signed.tx_info) {
          record_failure(failures, "CancelOrderTxInfo strict-serde", format!("{err}"));
        }
        if let Err(err) = submit_and_expect_executed(ctx, "L2CancelOrder", signed, true) {
          record_failure(failures, "L2CancelOrder", err);
        }
      }
    }
    pace();
  } else {
    record_failure(
      failures,
      "L2ModifyOrder / L2CancelOrder",
      "skipped: resting order_index unavailable",
    );
  }

  // 4. L2CreateGroupedOrders (OTO: far-from-price PostOnly parent + reduce-only TP child) -> cancel.
  let grp_now_ms = now_unix_ms();
  let grouped_params = serde_json::json!({
    "grouping_type": 1,
    "ref_price": market.ref_price_scaled,
    "orders": [
      {
        "market_index": market.market_id.get(),
        "client_order_index": 0,
        "base_amount": market.resting_base_scaled,
        "price": market.resting_bid_px,
        "is_ask": 0,
        "order_type": 0,
        "time_in_force": 2,
        "reduce_only": 0,
        "trigger_price": 0,
        "order_expiry": grp_now_ms + 300_000,
      },
      {
        "market_index": market.market_id.get(),
        "client_order_index": 0,
        "base_amount": 0,
        "price": market.tp_limit_px,
        "is_ask": 1,
        "order_type": 5,
        "time_in_force": 1,
        "reduce_only": 1,
        "trigger_price": market.tp_trigger_px,
        "order_expiry": grp_now_ms + 300_000,
      }
    ],
  });
  match fetch_next_nonce(ctx)
    .and_then(|nonce| sign_testnet_tx("create_grouped_orders", nonce, false, &grouped_params))
  {
    Err(err) => record_failure(failures, "L2CreateGroupedOrders (sign)", err),
    Ok(signed) => {
      if let Err(err) = serde_json::from_str::<CreateGroupedOrdersTxInfo>(&signed.tx_info) {
        record_failure(
          failures,
          "CreateGroupedOrdersTxInfo strict-serde",
          format!("{err}"),
        );
      }
      if let Err(err) = submit_and_expect_executed(ctx, "L2CreateGroupedOrders", signed, true) {
        record_failure(failures, "L2CreateGroupedOrders", err);
      }
      pace();
      // Cancel the grouped order immediately via REST L2CancelAllOrders.
      match fetch_next_nonce(ctx).and_then(|nonce| {
        sign_testnet_tx(
          "cancel_all_orders",
          nonce,
          false,
          &serde_json::json!({ "time_in_force": 0, "timestamp_ms": 0 }),
        )
      }) {
        Err(err) => record_failure(failures, "L2CancelAllOrders after grouped (sign)", err),
        Ok(cancel_signed) => {
          if let Err(err) =
            submit_and_expect_executed(ctx, "L2CancelAllOrders after grouped", cancel_signed, true)
          {
            record_failure(failures, "L2CancelAllOrders after grouped", err);
          }
        }
      }
    }
  }
  pace();

  // 5. L2UpdateLeverage: snapshot -> toggle -> verify -> restore original.
  match read_market_margin_settings(ctx, market.market_id, market.default_imf) {
    Err(err) => record_failure(failures, "L2UpdateLeverage (snapshot)", err),
    Ok((orig_imf, orig_mode)) => {
      record_tracked_market_in_state_file(market.market_id, orig_imf, orig_mode);
      let alt_imf = if orig_imf != 1_000 && 1_000 >= market.min_imf {
        1_000
      } else if orig_imf != 2_000 && 2_000 >= market.min_imf {
        2_000
      } else {
        orig_imf.saturating_add(500).min(5_000)
      };
      let set_params = serde_json::json!({
        "market_index": market.market_id.get(),
        "initial_margin_fraction": alt_imf,
        "margin_mode": orig_mode.as_code(),
      });
      match fetch_next_nonce(ctx)
        .and_then(|nonce| sign_testnet_tx("update_leverage", nonce, false, &set_params))
      {
        Err(err) => record_failure(failures, "L2UpdateLeverage (toggle sign)", err),
        Ok(signed) => {
          if let Err(err) = serde_json::from_str::<UpdateLeverageTxInfo>(&signed.tx_info) {
            record_failure(
              failures,
              "UpdateLeverageTxInfo strict-serde",
              format!("{err}"),
            );
          }
          if let Err(err) =
            submit_and_expect_executed(ctx, "L2UpdateLeverage (toggle)", signed, true)
          {
            record_failure(failures, "L2UpdateLeverage (toggle)", err);
          } else {
            pace();
            match read_market_margin_settings(ctx, market.market_id, market.default_imf) {
              Ok((got_imf, _)) => check_cond(
                failures,
                "L2UpdateLeverage (verify toggle)",
                got_imf == alt_imf,
                "toggled initial_margin_fraction not observed",
              ),
              Err(err) => record_failure(failures, "L2UpdateLeverage (verify toggle)", err),
            }
          }
        }
      }
      pace();

      let restore_params = serde_json::json!({
        "market_index": market.market_id.get(),
        "initial_margin_fraction": orig_imf,
        "margin_mode": orig_mode.as_code(),
      });
      match fetch_next_nonce(ctx)
        .and_then(|nonce| sign_testnet_tx("update_leverage", nonce, false, &restore_params))
      {
        Err(err) => record_failure(failures, "L2UpdateLeverage (restore sign)", err),
        Ok(signed) => {
          if let Err(err) =
            submit_and_expect_executed(ctx, "L2UpdateLeverage (restore)", signed, true)
          {
            record_failure(failures, "L2UpdateLeverage (restore)", err);
          } else {
            pace();
            match read_market_margin_settings(ctx, market.market_id, market.default_imf) {
              Ok((got_imf, got_mode)) => check_cond(
                failures,
                "L2UpdateLeverage (verify restore)",
                got_imf == orig_imf && got_mode == orig_mode,
                "restored leverage/margin_mode did not match pre-run snapshot",
              ),
              Err(err) => record_failure(failures, "L2UpdateLeverage (verify restore)", err),
            }
          }
        }
      }
      pace();
    }
  }
}

/// Exercises all 25 refused-on-purpose HTTP operations (including `GetFaucet` with `Address::ZERO`).
///
/// Signer policy:
/// - Unauthenticated / L1-signed refusals (`GetFaucet`, `CreateIntentAddress`,
///   `SetApiKeyRestrictions`): zero or ephemeral L1 address & ephemeral L1 signature.
/// - Risky or irreversible authenticated POSTs (`BuyVolumeQuota`, `FastWithdraw`, `LitLease`,
///   `CreateReferralCode`, `UpdateReferralCode`, `UseReferralCode`, `UpdateReferralKickback`,
///   `ChangeAccountTier`, `SetMakerOnlyApiKeys`, `AckNotification`, `CreateEvent`, `CreateRfq`,
///   `ChallengeGuildDuel`, `AcceptGuildDuel`, `StakeGuildDuel`, `RequestJoinGuild`, `LeaveGuild`):
///   fresh ephemeral auth token (unregistered slot 254) so server acceptance cannot alter the
///   real account even if a parameter check were relaxed.
/// - Nonexistent-ID refusals (`RegisterEventOrderBook`, `UpdateEvent`, `RespondToRfq`,
///   `UpdateRfq`, `DeclineGuildDuel`): CI auth token targeting nonexistent ID `999_999_999` to
///   verify authenticated domain error decoding.
fn run_refused_http_ops(
  ctx: &TestnetCtx,
  market_id: MarketId,
  ephemeral: &EphemeralMaterial,
  ephemeral_transfer_tx_info: &str,
  failures: &mut Vec<String>,
) {
  let now_ms = now_unix_ms();

  expect_http_refusal(
    failures,
    "GetFaucet (GET /api/v1/faucet, Address::ZERO)",
    ctx.client.execute(&GetFaucet::new(Address::ZERO)),
    |r| r.body().code(),
    ErrorCode::new(23_201),
  );
  pace();

  expect_http_refusal(
    failures,
    "CreateIntentAddress (POST /api/v1/createIntentAddress, ephemeral addr + bad chain)",
    ctx.client.execute(&CreateIntentAddress::new(
      "999999999",
      ephemeral.l1_address,
      Decimal::ONE,
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_PARAM,
  );
  pace();

  expect_http_refusal(
    failures,
    "SetApiKeyRestrictions (POST /api/v1/setApiKeyRestrictions, slot 254 + ephemeral L1 sig)",
    ctx.client.execute(&SetApiKeyRestrictions::new(
      ctx.account_index,
      ephemeral.api_key_index,
      ephemeral.pub_key_hex.clone(),
      "[]",
      0,
      1,
      ephemeral.l1_signature.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::API_KEY_RESTRICTION_STALE,
  );
  pace();

  expect_http_refusal(
    failures,
    "BuyVolumeQuota (POST /api/v1/buyVolumeQuota, ephemeral auth)",
    ctx
      .client
      .execute(&BuyVolumeQuota::claim(1, ZERO_L1_TX_HASH).with_auth(ephemeral.auth_token.clone())),
    |r| r.body().code(),
    ErrorCode::BUY_VOLUME_QUOTA_DISABLED,
  );
  pace();

  expect_http_refusal(
    failures,
    "FastWithdraw (POST /api/v1/fastwithdraw, ephemeral auth + ephemeral transfer)",
    ctx.client.execute(&FastWithdraw::new(
      ephemeral_transfer_tx_info.to_owned(),
      Address::ZERO,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "LitLease (POST /api/v1/litLease, ephemeral auth + ephemeral transfer)",
    ctx.client.execute(&LitLease::new(
      ephemeral_transfer_tx_info.to_owned(),
      1,
      99_999,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "CreateReferralCode (POST /api/v1/referral/create, ephemeral auth)",
    ctx.client.execute(&CreateReferralCode::new(
      ctx.account_index,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "UpdateReferralCode (POST /api/v1/referral/update, ephemeral auth)",
    ctx.client.execute(&UpdateReferralCode::new(
      ctx.account_index,
      "__CI_NONEXISTENT_REF__",
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "UseReferralCode (POST /api/v1/referral/use, ephemeral auth + ephemeral L1 addr)",
    ctx.client.execute(&UseReferralCode::new(
      ephemeral.l1_address,
      "__CI_NONEXISTENT_REF__",
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "UpdateReferralKickback (POST /api/v1/referral/kickback/update, ephemeral auth)",
    ctx.client.execute(&UpdateReferralKickback::new(
      ctx.account_index,
      Decimal::ZERO,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "ChangeAccountTier (POST /api/v1/changeAccountTier, ephemeral auth)",
    ctx.client.execute(&ChangeAccountTier::new(
      ctx.account_index,
      "__nonexistent_tier__",
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "SetMakerOnlyApiKeys (POST /api/v1/setMakerOnlyApiKeys, ephemeral auth)",
    ctx.client.execute(
      &SetMakerOnlyApiKeys::from_indexes(
        ctx.account_index,
        &[ephemeral.api_key_index],
        ephemeral.auth_token.clone(),
      )
      .expect("valid api key index"),
    ),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "AckNotification (POST /api/v1/notification/ack, ephemeral auth)",
    ctx.client.execute(&AckNotification::notification(
      ctx.account_index,
      "00000000-0000-0000-0000-000000000000",
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "CreateEvent (POST /api/v1/event/create, ephemeral auth)",
    ctx.client.execute(
      &CreateEvent::new(
        ctx.account_index,
        "ci-probe-event",
        now_ms + 60_000,
        now_ms + 120_000,
      )
      .with_auth(ephemeral.auth_token.clone()),
    ),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "RegisterEventOrderBook (POST /api/v1/event/registerOrderBook, CI auth + nonexistent event)",
    ctx.client.execute(
      &RegisterEventOrderBook::new(ctx.account_index, 999_999_999, market_id)
        .with_auth(ctx.auth_token.clone()),
    ),
    |r| r.body().code(),
    ErrorCode::NOT_FOUND,
  );
  pace();

  expect_http_refusal(
    failures,
    "UpdateEvent (POST /api/v1/event/update, CI auth + nonexistent event)",
    ctx.client.execute(
      &UpdateEvent::new(
        999_999_999,
        ctx.account_index,
        "ci-probe-event",
        now_ms + 60_000,
        now_ms + 120_000,
      )
      .with_auth(ctx.auth_token.clone()),
    ),
    |r| r.body().code(),
    ErrorCode::new(23_102),
  );
  pace();

  expect_http_refusal(
    failures,
    "CreateRfq (POST /api/v1/rfq/create, ephemeral auth)",
    ctx.client.execute(&CreateRfq::by_quote_amount(
      market_id,
      Decimal::ONE,
      RfqDirection::Buy,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "RespondToRfq (POST /api/v1/rfq/respond, CI auth + nonexistent rfq)",
    ctx.client.execute(&RespondToRfq::new(
      999_999_999,
      RfqResponseStatus::NotInterested,
      ctx.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::RFQ_NOT_WHITELISTED,
  );
  pace();

  expect_http_refusal(
    failures,
    "UpdateRfq (POST /api/v1/rfq/update, CI auth + nonexistent rfq)",
    ctx.client.execute(&UpdateRfq::new(
      999_999_999,
      RfqUpdateStatus::Closed,
      ctx.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::RFQ_NOT_FOUND,
  );
  pace();

  expect_http_refusal(
    failures,
    "ChallengeGuildDuel (POST /api/v1/guild/duel/challenge, ephemeral auth)",
    ctx.client.execute(&ChallengeGuildDuel::new(
      ctx.account_index,
      GuildDuelMetric::PnlSqrtCapital,
      1_000_000_000,
      now_ms + 86_400_000,
      172_800,
      5,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "AcceptGuildDuel (POST /api/v1/guild/duel/accept, ephemeral auth)",
    ctx.client.execute(&AcceptGuildDuel::new(
      ctx.account_index,
      999_999_999,
      999_999_999,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "DeclineGuildDuel (POST /api/v1/guild/duel/decline, CI auth + nonexistent duel)",
    ctx.client.execute(&DeclineGuildDuel::new(
      ctx.account_index,
      999_999_999,
      999_999_999,
      ctx.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::GUILD_NOT_MEMBER,
  );
  pace();

  expect_http_refusal(
    failures,
    "StakeGuildDuel (POST /api/v1/guild/duel/stake, ephemeral auth)",
    ctx.client.execute(&StakeGuildDuel::new(
      ctx.account_index,
      999_999_999,
      ZERO_L1_TX_HASH,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "RequestJoinGuild (POST /api/v1/guild/join/request, ephemeral auth)",
    ctx.client.execute(&RequestJoinGuild::new(
      ctx.account_index,
      999_999_999,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();

  expect_http_refusal(
    failures,
    "LeaveGuild (POST /api/v1/guild/leave, ephemeral auth)",
    ctx.client.execute(&LeaveGuild::new(
      ctx.account_index,
      ephemeral.auth_token.clone(),
    )),
    |r| r.body().code(),
    ErrorCode::INVALID_AUTH,
  );
  pace();
}

fn sign_refused_tx(
  ctx: &TestnetCtx,
  op: &str,
  ephemeral: bool,
  params: &serde_json::Value,
) -> Result<SignedTxOutput, String> {
  let nonce = if ephemeral {
    0_i64
  } else {
    fetch_next_nonce(ctx)?
  };
  sign_testnet_tx(op, nonce, ephemeral, params)
}

/// Exercises all 17 refused-on-purpose signed L2 transaction types, strictly decoding each
/// payload into its typed `*TxInfo` model before submission.
///
/// Signer policy:
/// - 14 risky/irreversible L2 tx types (`L2ChangePubKey`, `L2ChangeECDSAPubKey`,
///   `L2CreateSubAccount`, `L2CreatePublicPool`, `L2Transfer`, `L2Withdraw`, `L2MintShares`,
///   `L2StakeAssets`, `L2UpdateAccountConfig`, `L2UpdateAccountAssetConfig`,
///   `L2ApproveIntegrator`, and the 3 binary-options operator txs): ALWAYS signed with a fresh
///   ephemeral key on unregistered slot 254 (`--ephemeral` hard-enforced by `ci/mint_testnet_tx.py`).
/// - 3 non-destructive nonexistent-pool refusals (`L2UpdatePublicPool`, `L2BurnShares`,
///   `L2UnstakeAssets`): signed with the CI key against `NONEXISTENT_POOL_INDEX` to also verify
///   real-key business rejection and post-refusal `GetNextNonce` recovery.
fn run_refused_l2_txs(ctx: &TestnetCtx, failures: &mut Vec<String>) -> String {
  let empty = serde_json::json!({});
  let pool_params = serde_json::json!({ "pool_index": NONEXISTENT_POOL_INDEX });
  let mut ephemeral_transfer_tx_info = String::from("{}");

  macro_rules! run_refused_tx {
    ($op:literal, $tx_type:expr, $ty:ty, $ephemeral:expr, $params:expr, $expected:expr) => {{
      let mut captured = None;
      match sign_refused_tx(ctx, $op, $ephemeral, &$params) {
        Err(err) => record_failure(failures, concat!($op, " (sign)"), err),
        Ok(signed) => {
          check_cond(
            failures,
            concat!($op, " tx_type"),
            signed.tx_type == $tx_type,
            "unexpected tx_type from signer helper",
          );
          if let Err(err) = serde_json::from_str::<$ty>(&signed.tx_info) {
            record_failure(
              failures,
              concat!(stringify!($ty), " strict-serde"),
              format!("{err}"),
            );
          }
          captured = Some(signed.tx_info.clone());
          submit_and_expect_tx_refusal(ctx, failures, $op, signed, $ephemeral, $expected);
        }
      }
      pace();
      captured
    }};
  }

  let _ = run_refused_tx!(
    "change_pub_key",
    TxType::L2ChangePubKey,
    ChangePubKeyTxInfo,
    true,
    empty,
    &[ErrorCode::FAIL_TO_L1_SIGNATURE]
  );
  let _ = run_refused_tx!(
    "change_ecdsa_pub_key",
    TxType::L2ChangeEcdsaPubKey,
    ChangeEcdsaPubKeyTxInfo,
    true,
    empty,
    &[ErrorCode::FAIL_TO_L1_SIGNATURE]
  );
  let _ = run_refused_tx!(
    "create_sub_account",
    TxType::L2CreateSubAccount,
    CreateSubAccountTxInfo,
    true,
    empty,
    &[ErrorCode::API_KEY_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "create_public_pool",
    TxType::L2CreatePublicPool,
    CreatePublicPoolTxInfo,
    true,
    empty,
    &[ErrorCode::API_KEY_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "update_public_pool",
    TxType::L2UpdatePublicPool,
    UpdatePublicPoolTxInfo,
    false,
    pool_params,
    &[ErrorCode::ACCOUNT_NOT_FOUND]
  );
  if let Some(info) = run_refused_tx!(
    "transfer",
    TxType::L2Transfer,
    TransferTxInfo,
    true,
    empty,
    &[ErrorCode::ACCOUNT_NOT_FOUND]
  ) {
    ephemeral_transfer_tx_info = info;
  }
  let _ = run_refused_tx!(
    "withdraw",
    TxType::L2Withdraw,
    WithdrawTxInfo,
    true,
    empty,
    &[ErrorCode::API_KEY_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "mint_shares",
    TxType::L2MintShares,
    MintSharesTxInfo,
    true,
    pool_params,
    &[ErrorCode::API_KEY_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "burn_shares",
    TxType::L2BurnShares,
    BurnSharesTxInfo,
    false,
    pool_params,
    &[ErrorCode::ACCOUNT_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "stake_assets",
    TxType::L2StakeAssets,
    StakeAssetsTxInfo,
    true,
    pool_params,
    &[ErrorCode::ACCOUNT_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "unstake_assets",
    TxType::L2UnstakeAssets,
    UnstakeAssetsTxInfo,
    false,
    pool_params,
    &[ErrorCode::ACCOUNT_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "update_account_config",
    TxType::L2UpdateAccountConfig,
    UpdateAccountConfigTxInfo,
    true,
    empty,
    &[ErrorCode::API_KEY_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "update_account_asset_config",
    TxType::L2UpdateAccountAssetConfig,
    UpdateAccountAssetConfigTxInfo,
    true,
    empty,
    &[ErrorCode::API_KEY_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "approve_integrator",
    TxType::L2ApproveIntegrator,
    ApproveIntegratorTxInfo,
    true,
    empty,
    &[ErrorCode::ACCOUNT_NOT_FOUND]
  );
  let _ = run_refused_tx!(
    "bo_create_market",
    TxType::BinaryOptionsOperatorCreateMarket,
    BinaryOptionsOperatorCreateMarketTxInfo,
    true,
    empty,
    &[ErrorCode::INVALID_ASSET_INDEX]
  );
  let _ = run_refused_tx!(
    "bo_settle_market",
    TxType::BinaryOptionsOperatorSettleMarket,
    BinaryOptionsOperatorSettleMarketTxInfo,
    true,
    empty,
    &[ErrorCode::INTERNAL]
  );
  let _ = run_refused_tx!(
    "bo_update_market",
    TxType::BinaryOptionsOperatorUpdateMarket,
    BinaryOptionsOperatorUpdateMarketTxInfo,
    true,
    empty,
    &[ErrorCode::INVALID_TIMESTAMPS]
  );

  ephemeral_transfer_tx_info
}

#[test]
#[ignore = "exercises all do-and-undo and refused-on-purpose Lighter Testnet ops; run via testnet-live.yml"]
fn tier2_testnet_do_and_undo_and_refused_strict_serde() {
  let ctx = TestnetCtx::from_env();
  let mut failures = Vec::new();
  let market = pick_market_for_live_orders(&ctx.client)
    .expect("active liquid Testnet perp market required for Tier 2");
  let ephemeral = mint_ephemeral_material();

  run_do_and_undo_http_ops(&ctx, &mut failures);
  run_do_and_undo_l2_txs(&ctx, &market, &mut failures);
  let ephemeral_transfer_tx_info = run_refused_l2_txs(&ctx, &mut failures);
  run_refused_http_ops(
    &ctx,
    market.market_id,
    &ephemeral,
    &ephemeral_transfer_tx_info,
    &mut failures,
  );

  finish_live_failures(
    "tier2_testnet_do_and_undo_and_refused_strict_serde",
    &failures,
  );
}

#[test]
#[ignore = "executes tiny isolated IOC open + L2UpdateMargin + reduce-only close on Lighter Testnet; run via testnet-live.yml"]
fn tier2_testnet_pay_a_little_strict_serde() {
  let ctx = TestnetCtx::from_env();
  let market = pick_market_for_live_orders(&ctx.client)
    .expect("active liquid Testnet perp market required for pay-a-little round-trip");
  let (orig_imf, orig_mode) =
    read_market_margin_settings(&ctx, market.market_id, market.default_imf)
      .expect("snapshot original margin settings");
  record_tracked_market_in_state_file(market.market_id, orig_imf, orig_mode);

  // 1. Switch market to isolated margin (<= 5x) so L2UpdateMargin is valid.
  let iso_imf = orig_imf.max(market.min_imf).max(2_000);
  let iso_nonce = fetch_next_nonce(&ctx).expect("nonce for isolated leverage");
  let iso_signed = sign_testnet_tx(
    "update_leverage",
    iso_nonce,
    false,
    &serde_json::json!({
      "market_index": market.market_id.get(),
      "initial_margin_fraction": iso_imf,
      "margin_mode": MarginMode::Isolated.as_code(),
    }),
  )
  .expect("sign isolated update_leverage");
  submit_and_expect_executed(&ctx, "L2UpdateLeverage (isolated)", iso_signed, true)
    .expect("switch to isolated margin");
  pace();

  // 2. Open smallest valid IOC long via L2CreateOrder.
  let open_coi = (now_unix_ms() % 1_000_000_000) + 501;
  let open_nonce = fetch_next_nonce(&ctx).expect("nonce for IOC open");
  let open_signed = sign_testnet_tx(
    "create_order_ioc",
    open_nonce,
    false,
    &serde_json::json!({
      "market_index": market.market_id.get(),
      "client_order_index": open_coi,
      "base_amount": market.ioc_base_scaled,
      "price": market.ioc_buy_px,
      "is_ask": 0,
      "order_type": 0,
      "time_in_force": 0,
      "reduce_only": 0,
      "trigger_price": 0,
      "order_expiry": 0,
      "size_decimals": market.size_decimals,
      "price_decimals": market.price_decimals,
    }),
  )
  .expect("sign IOC open order");
  let parsed_open: CreateOrderTxInfo =
    serde_json::from_str(&open_signed.tx_info).expect("CreateOrderTxInfo strict-serde");
  assert_eq!(parsed_open.market_index(), market.market_id);
  submit_and_expect_executed(&ctx, "L2CreateOrder (IOC open)", open_signed, true)
    .expect("execute IOC open");

  // Wait for filled position to appear and capture exact filled size & initial allocated margin.
  let mut open_pos_size = Decimal::ZERO;
  let mut margin_before = Decimal::ZERO;
  for _ in 0..10 {
    thread::sleep(Duration::from_secs(1));
    if let Ok(resp) = ctx.client.execute(&GetAccount::by_index(ctx.account_index))
      && let Some(acc) = resp.into_body().accounts().first()
      && let Some(pos) = acc
        .positions()
        .iter()
        .find(|p| p.market_id() == market.market_id && p.position().is_positive())
    {
      open_pos_size = pos.position();
      margin_before = pos.allocated_margin();
      break;
    }
  }
  assert!(
    open_pos_size.is_positive(),
    "IOC buy order did not open a position on market_id={}",
    market.market_id
  );

  // 3. L2UpdateMargin: add +0.20 USDC, verify allocated_margin rises, then remove -0.10 USDC
  //    (leaving a $0.10 cushion against 1-tick mark drift; closing returns all remaining margin).
  let add_nonce = fetch_next_nonce(&ctx).expect("nonce for update_margin add");
  let add_signed = sign_testnet_tx(
    "update_margin",
    add_nonce,
    false,
    &serde_json::json!({
      "market_index": market.market_id.get(),
      "usdc_amount": 200_000,
      "direction": MarginUpdateDirection::Add.as_code(),
    }),
  )
  .expect("sign update_margin add");
  let parsed_add: UpdateMarginTxInfo =
    serde_json::from_str(&add_signed.tx_info).expect("UpdateMarginTxInfo strict-serde");
  assert_eq!(parsed_add.direction(), MarginUpdateDirection::Add);
  submit_and_expect_executed(&ctx, "L2UpdateMargin (+0.20 USDC)", add_signed, true)
    .expect("execute L2UpdateMargin add");

  let mut margin_after_add = margin_before;
  for _ in 0..8 {
    thread::sleep(Duration::from_millis(750));
    if let Ok(resp) = ctx.client.execute(&GetAccount::by_index(ctx.account_index))
      && let Some(acc) = resp.into_body().accounts().first()
      && let Some(pos) = acc
        .positions()
        .iter()
        .find(|p| p.market_id() == market.market_id)
      && pos.allocated_margin() > margin_before
    {
      margin_after_add = pos.allocated_margin();
      break;
    }
  }
  assert!(
    margin_after_add > margin_before,
    "expected allocated_margin to increase after L2UpdateMargin add"
  );

  let rem_nonce = fetch_next_nonce(&ctx).expect("nonce for update_margin remove");
  let rem_signed = sign_testnet_tx(
    "update_margin",
    rem_nonce,
    false,
    &serde_json::json!({
      "market_index": market.market_id.get(),
      "usdc_amount": 100_000,
      "direction": MarginUpdateDirection::Remove.as_code(),
    }),
  )
  .expect("sign update_margin remove");
  submit_and_expect_executed(&ctx, "L2UpdateMargin (-0.10 USDC)", rem_signed, true)
    .expect("execute L2UpdateMargin remove");
  pace();

  // 4. Immediately close the exact filled size flat via reduce-only IOC sell.
  let fresh_bid = ctx
    .client
    .execute(&GetOrderBookOrders::new(market.market_id, 5))
    .ok()
    .and_then(|r| r.into_body().bids().first().map(|b| b.price()))
    .and_then(|p| p.to_string().parse::<f64>().ok())
    .unwrap_or(market.best_bid);
  let close_floor = market.mark_price.max(fresh_bid) * 0.96;
  let close_px_f = (fresh_bid * 0.98).max(close_floor);
  let close_px = scale_price_u32(close_px_f, market.price_decimals, false);
  let close_base_scaled = decimal_to_scaled_i64(open_pos_size, market.size_decimals, true);
  let close_coi = (now_unix_ms() % 1_000_000_000) + 502;
  let close_nonce = fetch_next_nonce(&ctx).expect("nonce for reduce-only IOC close");
  let close_signed = sign_testnet_tx(
    "create_order_ioc",
    close_nonce,
    false,
    &serde_json::json!({
      "market_index": market.market_id.get(),
      "client_order_index": close_coi,
      "base_amount": close_base_scaled,
      "price": close_px,
      "is_ask": 1,
      "order_type": 0,
      "time_in_force": 0,
      "reduce_only": 1,
      "trigger_price": 0,
      "order_expiry": 0,
      "size_decimals": market.size_decimals,
      "price_decimals": market.price_decimals,
    }),
  )
  .expect("sign reduce-only IOC close");
  submit_and_expect_executed(
    &ctx,
    "L2CreateOrder (reduce-only IOC close)",
    close_signed,
    true,
  )
  .expect("execute reduce-only IOC close");

  let mut closed_flat = false;
  for _ in 0..10 {
    thread::sleep(Duration::from_secs(1));
    if let Ok(resp) = ctx.client.execute(&GetAccount::by_index(ctx.account_index))
      && let Some(acc) = resp.into_body().accounts().first()
    {
      let still_open = acc
        .positions()
        .iter()
        .any(|p| p.market_id() == market.market_id && !p.position().is_zero());
      if !still_open {
        closed_flat = true;
        break;
      }
    }
  }
  assert!(
    closed_flat,
    "position on market_id={} was not closed flat after reduce-only IOC",
    market.market_id
  );

  // 5. Restore original leverage and margin mode.
  let restore_nonce = fetch_next_nonce(&ctx).expect("nonce for leverage restore");
  let restore_signed = sign_testnet_tx(
    "update_leverage",
    restore_nonce,
    false,
    &serde_json::json!({
      "market_index": market.market_id.get(),
      "initial_margin_fraction": orig_imf,
      "margin_mode": orig_mode.as_code(),
    }),
  )
  .expect("sign leverage restore");
  submit_and_expect_executed(&ctx, "L2UpdateLeverage (restore)", restore_signed, true)
    .expect("restore original leverage and margin mode");
}
