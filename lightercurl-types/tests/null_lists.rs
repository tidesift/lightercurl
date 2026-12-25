#![cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use lightercurl_types::{
  error::ApiError,
  rest::{
    account::{
      AccountApiKeys, AccountMetadatas, AccountPnL, ApiKeyRestrictions, DetailedAccounts,
      ExportData, HistoricalTradesExportData, L1Metadata, LiquidationInfo, LiquidationInfos,
      NextNonce, OrderFills, Orders, PnlLeaderboard, PositionFundings, RespBuyVolumeQuota,
      RespChangeAccountTier, RespGetApiTokens, RespGetMakerOnlyApiKeys, RespPostApiToken,
      RespPublicPoolsMetadata, RespRevokeApiToken, RespSetMakerOnlyApiKeys, RiskInfo, SubAccounts,
    },
    binary_options::{
      RespCreateEvent, RespGetBoPnL, RespGetEvents, RespGetOperatorMarkets, RespGetUpDownCandles,
      RespRegisterEventOrderBook,
    },
    explorer::{
      ExplorerAccountAssets, ExplorerAccountPositions, ExplorerBatch, ExplorerBatchDetail,
      ExplorerBlock, ExplorerBlockDetail, ExplorerLog, ExplorerMarket, ExplorerMarketLog,
      ExplorerSearchResult, ExplorerTotalValues, ExplorerTradePubDataEnvelope, ExplorerTx,
      ExplorerTxStats,
    },
    fee_credits::{RespGetLeaseOptions, RespGetLeases},
    guilds::{
      RespGetGuild, RespGetGuildDuel, RespGetGuildDuelList, RespGetGuildList,
      RespGuildByReferralCode, RespGuildDuelMetrics, RespGuildJoinRequest, RespGuildLeaderboard,
      RespGuildMembership,
    },
    info::{
      PartnerStats, PartnerStatsV2, RespGetExchangeMetrics, RespGetExecuteStats,
      RespPriceOracleInfo, RespSyntheticSpotInfo, TokenList,
    },
    market::{
      AggregatedTrades, AssetDetails, Candles, ExchangeStats, FundingRates, Fundings,
      MarkPriceCandles, MarketPriceCharts, OrderBookDetails, OrderBookOrders, OrderBooks,
      PerpsOrderBookDetail, Trades,
    },
    notifications::RespGetNotificationHistory,
    points::{Leaderboard, LivePointsTotal},
    referral::{
      ReferralCode, ReferralPoints, ReferralStats, RespUpdateKickback, RespUpdateReferralCode,
      UserReferrals,
    },
    rfq::{RespCreateRfq, RespGetRfq, RespListRfqs, RespRespondToRfq, RespUpdateRfq},
    system::{
      Announcements, ContractAddress, CurrentHeight, FeeTiers, Layer1BasicInfo, ResultCode, Status,
      SystemConfig, TransferFeeInfo, WithdrawalDelay,
    },
    tx::{
      AccountTxs, BridgeSupportedNetworks, CreateGroupedOrdersTxInfo, CreateIntentAddressResp,
      Deposit, DepositHistory, EnrichedTx, RespFastWithdraw, RespGetFastBridgeInfo,
      RespSendTxBatch, TransferHistory, TxHash, WithdrawHistory,
    },
  },
  ws::{
    WsAccountAllAssets, WsAccountAllOrders, WsAccountMarket, WsAccountOrders,
    WsAccountSpotAvgEntryPrices, WsAccountTx, WsMarketStatsPayload, WsMarketStatsUpdate, WsMessage,
    WsNotificationsUpdate, WsPoolData, WsSendTxBatchResponse, WsSpotMarketStatsPayload,
    WsSpotMarketStatsUpdate,
  },
};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Clone)]
enum Step {
  Key(String),
  Index(usize),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum TargetKind {
  /// JSON array decoded into a non-optional `Vec<T>`: `null` must equal `[]`.
  Array,
  /// JSON object decoded into a non-optional `BTreeMap<K, V>` (or `Many` map variant): `null` must equal `{}`.
  Map,
  /// JSON array or map decoded into `Option<Vec<T>>` / `Option<BTreeMap<K, V>>`: `null` must equal an omitted key (`None`).
  OptionalNull,
}

#[derive(Default)]
struct SubstitutionStats {
  fixtures: usize,
  arrays: usize,
  maps: usize,
  optionals: usize,
}

/// Identifies whether a JSON object at `key` stands for a map (`BTreeMap`) rather than a fixed-field
/// struct.
///
/// Lighter's wire schema uses JSON objects for both structs and string-keyed maps. Map objects are
/// distinguished from struct objects by their field name:
/// - `daily_chart`, `mark_prices`, `asset_index_prices`, `bo_positions`, `funding_histories`,
///   `positions`, `trades`, `orders`, `assets`, `avg_entry_prices`, `last_funding_round`,
///   `last_funding_discount`, and `L2TxAttributes` always deserialize as `BTreeMap` when encoded as
///   a JSON object (when fields like `positions` or `trades` appear on REST structs they are JSON
///   arrays, handled by the `Value::Array` branch).
/// - `market_stats` and `spot_market_stats` are polymorphic (`Single` struct vs `Many` map). The
///   single-market struct always carries the required `"market_id"` key, whereas the multi-market
///   map uses decimal market ID strings as keys (or is empty `{}`).
fn is_map_object(key: &str, obj: &serde_json::Map<String, Value>) -> bool {
  match key {
    "daily_chart"
    | "mark_prices"
    | "asset_index_prices"
    | "bo_positions"
    | "funding_histories"
    | "positions"
    | "trades"
    | "orders"
    | "assets"
    | "avg_entry_prices"
    | "last_funding_round"
    | "last_funding_discount"
    | "L2TxAttributes" => true,
    "market_stats" | "spot_market_stats" => !obj.contains_key("market_id"),
    _ => false,
  }
}

/// Returns `true` when `key` inside `fixture` holds an opaque generic `serde_json::Value` payload
/// whose interior is untyped JSON rather than a `lightercurl-types` collection field.
fn is_opaque_json_subtree(fixture: &str, key: &str) -> bool {
  matches!(
    (fixture, key),
    ("events.json" | "guild.json", "metadata")
      | ("documented_notification_history.json", "content")
      | (
        "explorer_account_logs.json"
          | "explorer_block_detail.json"
          | "explorer_market_logs.json"
          | "explorer_search_account.json"
          | "explorer_search_block.json"
          | "explorer_search_block_unbatched.json"
          | "explorer_search_log.json",
        "pubdata"
      )
  )
}

/// Returns `true` when the field at `path` in `fixture` is intentionally typed as
/// `Option<Vec<...>>` or `Option<BTreeMap<...>>`, where JSON `null` decodes to `None` (matching an
/// omitted key) rather than `Some(empty)`.
fn is_optional_collection_path(fixture: &str, path: &[Step]) -> bool {
  match path {
    [Step::Key(key)] => matches!(
      (fixture, key.as_str()),
      ("guild.json", "positions")
        | ("partner_stats.json", "daily_stats")
        | ("ws_subscribed_account_all.json", "assets")
    ),
    [Step::Index(_), Step::Key(key)] => matches!(
      (fixture, key.as_str()),
      ("explorer_search_account.json", "account_logs")
    ),
    _ => false,
  }
}

fn collect_targets(
  fixture: &str,
  value: &Value,
  path: &mut Vec<Step>,
  out: &mut Vec<(Vec<Step>, TargetKind)>,
) {
  match value {
    Value::Array(items) => {
      // Skip the root `$` array on top-level `Vec<Explorer*>` fixtures (not a struct field).
      if !path.is_empty() {
        let kind = if is_optional_collection_path(fixture, path) {
          TargetKind::OptionalNull
        } else {
          TargetKind::Array
        };
        out.push((path.clone(), kind));
      }
      for (idx, item) in items.iter().enumerate() {
        path.push(Step::Index(idx));
        collect_targets(fixture, item, path, out);
        path.pop();
      }
    }
    Value::Object(map) => {
      if let Some(Step::Key(last_key)) = path.last()
        && is_map_object(last_key, map)
      {
        let kind = if is_optional_collection_path(fixture, path) {
          TargetKind::OptionalNull
        } else {
          TargetKind::Map
        };
        out.push((path.clone(), kind));
      }
      for (k, v) in map {
        if is_opaque_json_subtree(fixture, k) {
          continue;
        }
        path.push(Step::Key(k.clone()));
        collect_targets(fixture, v, path, out);
        path.pop();
      }
    }
    _ => {}
  }
}

fn value_at_mut<'a>(mut root: &'a mut Value, path: &[Step]) -> &'a mut Value {
  for step in path {
    root = match step {
      Step::Key(k) => root
        .as_object_mut()
        .expect("expected object along path")
        .get_mut(k)
        .expect("missing object key along path"),
      Step::Index(idx) => root
        .as_array_mut()
        .expect("expected array along path")
        .get_mut(*idx)
        .expect("missing array index along path"),
    };
  }
  root
}

fn format_path(path: &[Step]) -> String {
  let mut out = String::new();
  for step in path {
    match step {
      Step::Key(k) => {
        if !out.is_empty() {
          out.push('.');
        }
        out.push_str(k);
      }
      Step::Index(idx) => {
        out.push('[');
        out.push_str(&idx.to_string());
        out.push(']');
      }
    }
  }
  out
}

fn decode_value<T: DeserializeOwned>(value: &Value, fixture: &str, label: &str) -> T {
  let json = serde_json::to_string(value).expect("serialize modified fixture");
  serde_json::from_str(&json)
    .unwrap_or_else(|err| panic!("failed to decode {fixture} ({label}): {err}\n{json}"))
}

fn check_fixture<T>(fixture: &str, raw: &str, stats: &mut SubstitutionStats)
where
  T: DeserializeOwned + PartialEq + core::fmt::Debug,
{
  stats.fixtures += 1;
  let mut root: Value =
    serde_json::from_str(raw).unwrap_or_else(|err| panic!("invalid JSON in {fixture}: {err}"));
  let mut path = Vec::new();
  let mut targets = Vec::new();
  collect_targets(fixture, &root, &mut path, &mut targets);

  for (target_path, kind) in targets {
    let path_label = format_path(&target_path);
    match kind {
      TargetKind::Array => {
        stats.arrays += 1;
        let saved = {
          let slot = value_at_mut(&mut root, &target_path);
          std::mem::replace(slot, Value::Null)
        };
        let decoded_null: T = decode_value(&root, fixture, &format!("{path_label} = null"));
        *value_at_mut(&mut root, &target_path) = Value::Array(Vec::new());
        let decoded_empty: T = decode_value(&root, fixture, &format!("{path_label} = []"));
        *value_at_mut(&mut root, &target_path) = saved;
        assert_eq!(
          decoded_null, decoded_empty,
          "{fixture} at `{path_label}`: null did not decode identically to []"
        );
      }
      TargetKind::Map => {
        stats.maps += 1;
        let saved = {
          let slot = value_at_mut(&mut root, &target_path);
          std::mem::replace(slot, Value::Null)
        };
        let decoded_null: T = decode_value(&root, fixture, &format!("{path_label} = null"));
        *value_at_mut(&mut root, &target_path) = Value::Object(serde_json::Map::new());
        let decoded_empty: T = decode_value(&root, fixture, &format!("{path_label} = {{}}"));
        *value_at_mut(&mut root, &target_path) = saved;
        assert_eq!(
          decoded_null, decoded_empty,
          "{fixture} at `{path_label}`: null did not decode identically to {{}}"
        );
      }
      TargetKind::OptionalNull => {
        stats.optionals += 1;
        let Some((Step::Key(key), parent_path)) = target_path.split_last() else {
          unreachable!("optional collection targets end with an object key");
        };
        let saved = {
          let slot = value_at_mut(&mut root, &target_path);
          std::mem::replace(slot, Value::Null)
        };
        let decoded_null: T = decode_value(&root, fixture, &format!("{path_label} = null"));
        let _ = value_at_mut(&mut root, parent_path)
          .as_object_mut()
          .expect("parent object")
          .remove(key.as_str());
        let decoded_omitted: T = decode_value(&root, fixture, &format!("{path_label} omitted"));
        value_at_mut(&mut root, parent_path)
          .as_object_mut()
          .expect("parent object")
          .insert(key.clone(), saved);
        assert_eq!(
          decoded_null, decoded_omitted,
          "{fixture} at `{path_label}`: null did not decode identically to omitted Option"
        );
      }
    }
  }
}

macro_rules! check_all_fixtures {
  ($stats:expr, $names:expr, $( ($file:literal, $ty:ty) ),* $(,)?) => {
    $(
      $names.push($file);
      check_fixture::<$ty>($file, include_str!(concat!("fixtures/", $file)), $stats);
    )*
  };
}

#[test]
fn all_fixtures_accept_null_for_every_list_and_map() {
  let mut stats = SubstitutionStats::default();
  let mut covered: Vec<&'static str> = Vec::new();

  check_all_fixtures!(
    &mut stats,
    &mut covered,
    ("account_by_index.json", DetailedAccounts),
    ("account_llp.json", DetailedAccounts),
    ("account_metadata_llp.json", AccountMetadatas),
    ("accounts_by_l1_zero.json", SubAccounts),
    ("aggregated_trades.json", AggregatedTrades),
    ("announcement.json", Announcements),
    ("apikeys.json", AccountApiKeys),
    ("asset_details.json", AssetDetails),
    ("candles.json", Candles),
    ("current_height.json", CurrentHeight),
    ("deposit_networks.json", BridgeSupportedNetworks),
    ("documented_account_order_fills.json", OrderFills),
    ("documented_account_txs.json", AccountTxs),
    ("documented_api_tokens.json", RespGetApiTokens),
    ("documented_bo_pnl.json", RespGetBoPnL),
    ("documented_buy_volume_quota.json", RespBuyVolumeQuota),
    ("documented_change_account_tier.json", RespChangeAccountTier),
    ("documented_create_event.json", RespCreateEvent),
    (
      "documented_create_intent_address.json",
      CreateIntentAddressResp
    ),
    ("documented_create_rfq.json", RespCreateRfq),
    ("documented_deposit_latest.json", Deposit),
    ("documented_export.json", ExportData),
    (
      "documented_export_historical_trades.json",
      HistoricalTradesExportData
    ),
    ("documented_fastwithdraw.json", RespFastWithdraw),
    ("documented_faucet.json", ResultCode),
    (
      "documented_get_maker_only_api_keys.json",
      RespGetMakerOnlyApiKeys
    ),
    ("documented_get_rfq.json", RespGetRfq),
    (
      "documented_guild_by_referral_code.json",
      RespGuildByReferralCode
    ),
    ("documented_guild_duel_settled.json", RespGetGuildDuel),
    ("documented_guild_join_request.json", RespGuildJoinRequest),
    ("documented_guild_leave.json", ResultCode),
    ("documented_guild_membership.json", RespGuildMembership),
    ("documented_guild_my_duels.json", RespGetGuildDuelList),
    ("documented_l1_metadata.json", L1Metadata),
    ("documented_leases.json", RespGetLeases),
    ("documented_list_rfqs.json", RespListRfqs),
    ("documented_lit_lease.json", TxHash),
    ("documented_live_points_total.json", LivePointsTotal),
    ("documented_notification_ack.json", ResultCode),
    (
      "documented_notification_history.json",
      RespGetNotificationHistory<Value>
    ),
    ("documented_pnl_leaderboard.json", PnlLeaderboard),
    ("documented_post_api_token.json", RespPostApiToken),
    ("documented_referral_code.json", ReferralCode),
    ("documented_referral_points.json", ReferralPoints),
    ("documented_referral_stats.json", ReferralStats),
    (
      "documented_referral_update.json",
      RespUpdateReferralCode
    ),
    (
      "documented_referral_update_kickback.json",
      RespUpdateKickback
    ),
    ("documented_referral_use.json", ResultCode),
    (
      "documented_register_event_order_book.json",
      RespRegisterEventOrderBook
    ),
    ("documented_respond_to_rfq.json", RespRespondToRfq),
    ("documented_revoke_api_token.json", RespRevokeApiToken),
    ("documented_set_account_metadata.json", ResultCode),
    ("documented_set_api_key_restrictions.json", ResultCode),
    (
      "documented_set_maker_only_api_keys.json",
      RespSetMakerOnlyApiKeys
    ),
    ("documented_update_event.json", ResultCode),
    ("documented_update_rfq.json", RespUpdateRfq),
    ("documented_user_referrals.json", UserReferrals),
    (
      "documented_ws_subscribed_account_aggregated_trades.json",
      WsMessage
    ),
    (
      "documented_ws_update_account_aggregated_trades.json",
      WsMessage
    ),
    ("error_invalid_param.json", ApiError),
    ("events.json", RespGetEvents<Value>),
    ("exchange_metrics.json", RespGetExchangeMetrics),
    ("exchange_stats.json", ExchangeStats),
    ("execute_stats.json", RespGetExecuteStats),
    ("explorer_account_assets.json", ExplorerAccountAssets),
    ("explorer_account_logs.json", Vec<ExplorerTx<Value>>),
    ("explorer_account_positions.json", ExplorerAccountPositions),
    ("explorer_batch_detail.json", ExplorerBatchDetail),
    ("explorer_batches.json", Vec<ExplorerBatch>),
    ("explorer_block_detail.json", ExplorerBlockDetail<Value>),
    ("explorer_blocks.json", Vec<ExplorerBlock>),
    (
      "explorer_log_by_hash.json",
      ExplorerLog<ExplorerTradePubDataEnvelope>
    ),
    ("explorer_market_logs.json", Vec<ExplorerMarketLog<Value>>),
    ("explorer_markets.json", Vec<ExplorerMarket>),
    (
      "explorer_search_account.json",
      Vec<ExplorerSearchResult<Value>>
    ),
    (
      "explorer_search_batch.json",
      Vec<ExplorerSearchResult<Value>>
    ),
    (
      "explorer_search_block.json",
      Vec<ExplorerSearchResult<Value>>
    ),
    (
      "explorer_search_block_unbatched.json",
      Vec<ExplorerSearchResult<Value>>
    ),
    ("explorer_search_log.json", Vec<ExplorerSearchResult<Value>>),
    ("explorer_stats_tx.json", ExplorerTxStats),
    ("explorer_total.json", ExplorerTotalValues),
    ("fastbridge_info.json", RespGetFastBridgeInfo),
    ("fee_tiers.json", FeeTiers),
    ("funding_rates.json", FundingRates),
    ("fundings.json", Fundings),
    ("guild.json", RespGetGuild<Value>),
    ("guild_by_referral_code.json", RespGuildByReferralCode),
    ("guild_duel.json", RespGetGuildDuel),
    ("guild_duel_list.json", RespGetGuildDuelList),
    ("guild_duel_metrics.json", RespGuildDuelMetrics),
    ("guild_leaderboard.json", RespGuildLeaderboard),
    ("guild_list.json", RespGetGuildList),
    ("info.json", ContractAddress),
    ("layer1_basic_info.json", Layer1BasicInfo),
    ("leaderboard.json", Leaderboard),
    ("lease_options.json", RespGetLeaseOptions),
    ("mark_price_candles.json", MarkPriceCandles),
    ("market_price_charts.json", MarketPriceCharts),
    ("next_nonce.json", NextNonce),
    ("operator_markets.json", RespGetOperatorMarkets),
    ("order_book_details.json", OrderBookDetails),
    ("order_book_details_spot.json", OrderBookDetails),
    ("order_book_orders.json", OrderBookOrders),
    ("order_books.json", OrderBooks),
    ("partner_stats.json", PartnerStats),
    ("partner_stats_v2.json", PartnerStatsV2),
    ("price_oracle_info.json", RespPriceOracleInfo),
    ("public_pools_metadata_llp.json", RespPublicPoolsMetadata),
    ("recent_trades.json", Trades),
    ("status.json", Status),
    ("synthetic_spot_info.json", RespSyntheticSpotInfo),
    ("system_config.json", SystemConfig),
    ("token_list.json", TokenList),
    ("trades.json", Trades),
    ("transfer_fee_info.json", TransferFeeInfo),
    ("tx_by_hash.json", EnrichedTx),
    ("up_down_candles.json", RespGetUpDownCandles),
    ("withdrawal_delay.json", WithdrawalDelay),
    ("ws_connected.json", WsMessage),
    ("ws_error.json", WsMessage),
    ("ws_pong.json", WsMessage),
    ("ws_subscribed_account_all.json", WsMessage),
    ("ws_subscribed_account_all_positions.json", WsMessage),
    ("ws_subscribed_account_all_trades.json", WsMessage),
    ("ws_subscribed_candle.json", WsMessage),
    ("ws_subscribed_height.json", WsMessage),
    ("ws_subscribed_mark_price_candle.json", WsMessage),
    ("ws_subscribed_market_stats_all.json", WsMessage),
    ("ws_subscribed_market_stats_single.json", WsMessage),
    ("ws_subscribed_order_book.json", WsMessage),
    ("ws_subscribed_pool_info.json", WsMessage),
    ("ws_subscribed_spot_market_stats_single.json", WsMessage),
    ("ws_subscribed_ticker.json", WsMessage),
    ("ws_subscribed_trade.json", WsMessage),
    ("ws_subscribed_user_stats.json", WsMessage),
    ("ws_update_account_all.json", WsMessage),
    ("ws_update_order_book.json", WsMessage),
  );

  assert_eq!(stats.fixtures, 137);
  assert!(
    stats.arrays >= 145,
    "expected at least 145 substituted arrays, got {}",
    stats.arrays
  );
  assert!(
    stats.maps >= 16,
    "expected at least 16 substituted maps, got {}",
    stats.maps
  );
  assert_eq!(stats.optionals, 4);

  // Verify every `*.json` file in `tests/fixtures/` is covered above.
  #[cfg(all(feature = "std", not(miri)))]
  {
    let fixtures_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut on_disk: Vec<String> = std::fs::read_dir(&fixtures_dir)
      .expect("read tests/fixtures")
      .map(|entry| {
        entry
          .expect("fixture dir entry")
          .file_name()
          .to_string_lossy()
          .into_owned()
      })
      .filter(|name| name.ends_with(".json"))
      .collect();
    on_disk.sort();
    let mut expected: Vec<String> = covered.iter().map(|s| (*s).to_owned()).collect();
    expected.sort();
    assert_eq!(
      expected, on_disk,
      "fixture null-substitution table does not match tests/fixtures/*.json"
    );
  }
  #[cfg(not(all(feature = "std", not(miri))))]
  let _ = covered;
}

#[test]
fn null_lists_and_maps_preserve_missing_key_and_serialization() {
  // Required Vec fields accept `null` as empty, reject missing keys, and still serialize as `[]`.
  let ann_null: Announcements =
    serde_json::from_str(r#"{"code":200,"announcements":null}"#).unwrap();
  let ann_empty: Announcements =
    serde_json::from_str(r#"{"code":200,"announcements":[]}"#).unwrap();
  assert_eq!(ann_null, ann_empty);
  assert!(ann_null.announcements().is_empty());
  assert!(
    serde_json::to_string(&ann_null)
      .unwrap()
      .contains(r#""announcements":[]"#)
  );
  assert!(serde_json::from_str::<Announcements>(r#"{"code":200}"#).is_err());

  let books_null: OrderBooks = serde_json::from_str(r#"{"code":200,"order_books":null}"#).unwrap();
  assert!(books_null.order_books().is_empty());
  assert!(serde_json::from_str::<OrderBooks>(r#"{"code":200}"#).is_err());

  let candles_null: Candles = serde_json::from_str(r#"{"code":200,"r":"1h","c":null}"#).unwrap();
  let candles_empty: Candles = serde_json::from_str(r#"{"code":200,"r":"1h","c":[]}"#).unwrap();
  assert_eq!(candles_null, candles_empty);
  assert!(serde_json::from_str::<Candles>(r#"{"code":200,"r":"1h"}"#).is_err());

  let keys_null: AccountApiKeys = serde_json::from_str(r#"{"code":200,"api_keys":null}"#).unwrap();
  assert!(keys_null.api_keys().is_empty());
  assert!(serde_json::from_str::<AccountApiKeys>(r#"{"code":200}"#).is_err());

  let pnl_null: AccountPnL =
    serde_json::from_str(r#"{"code":200,"resolution":"1h","pnl":null}"#).unwrap();
  assert!(pnl_null.pnl().is_empty());
  assert!(serde_json::from_str::<AccountPnL>(r#"{"code":200,"resolution":"1h"}"#).is_err());

  let pf_null: PositionFundings =
    serde_json::from_str(r#"{"code":200,"position_fundings":null}"#).unwrap();
  assert!(pf_null.position_fundings().is_empty());
  assert!(serde_json::from_str::<PositionFundings>(r#"{"code":200}"#).is_err());

  let liqs_null: LiquidationInfos =
    serde_json::from_str(r#"{"code":200,"liquidations":null}"#).unwrap();
  assert!(liqs_null.liquidations().is_empty());
  assert!(serde_json::from_str::<LiquidationInfos>(r#"{"code":200}"#).is_err());

  let orders_null: Orders = serde_json::from_str(r#"{"code":200,"orders":null}"#).unwrap();
  assert!(orders_null.orders().is_empty());
  assert!(serde_json::from_str::<Orders>(r#"{"code":200}"#).is_err());

  let batch_null: RespSendTxBatch =
    serde_json::from_str(r#"{"code":200,"tx_hash":null,"predicted_execution_time_ms":1}"#).unwrap();
  assert!(batch_null.tx_hash().is_empty());
  assert!(
    serde_json::from_str::<RespSendTxBatch>(r#"{"code":200,"predicted_execution_time_ms":1}"#)
      .is_err()
  );

  let dep_null: DepositHistory = serde_json::from_str(r#"{"code":200,"deposits":null}"#).unwrap();
  assert!(dep_null.deposits().is_empty());
  assert!(serde_json::from_str::<DepositHistory>(r#"{"code":200}"#).is_err());

  let wd_null: WithdrawHistory = serde_json::from_str(r#"{"code":200,"withdraws":null}"#).unwrap();
  assert!(wd_null.withdraws().is_empty());
  assert!(serde_json::from_str::<WithdrawHistory>(r#"{"code":200}"#).is_err());

  let tr_null: TransferHistory = serde_json::from_str(r#"{"code":200,"transfers":null}"#).unwrap();
  assert!(tr_null.transfers().is_empty());
  assert!(serde_json::from_str::<TransferHistory>(r#"{"code":200}"#).is_err());

  let grouped_null: CreateGroupedOrdersTxInfo = serde_json::from_str(
    r#"{"AccountIndex":1,"ApiKeyIndex":4,"GroupingType":1,"Orders":null,"ExpiredAt":1,"Nonce":1,"Sig":""}"#,
  )
  .unwrap();
  assert!(grouped_null.orders().is_empty());
  assert!(
    serde_json::from_str::<CreateGroupedOrdersTxInfo>(
      r#"{"AccountIndex":1,"ApiKeyIndex":4,"GroupingType":1,"ExpiredAt":1,"Nonce":1,"Sig":""}"#,
    )
    .is_err()
  );

  // Defaulted Vec and BTreeMap fields accept both `null` and missing keys identically.
  let restr_null: ApiKeyRestrictions =
    serde_json::from_str(r#"{"market_ids":null,"series":null,"allowed_ips":null}"#).unwrap();
  let restr_missing: ApiKeyRestrictions = serde_json::from_str(r#"{}"#).unwrap();
  assert_eq!(restr_null, restr_missing);

  let risk_json = r#"{"cross_risk_parameters":{"market_id":0,"collateral":"1","total_account_value":"1","initial_margin_req":"0","maintenance_margin_req":"0","close_out_margin_req":"0"},"isolated_risk_parameters":null}"#;
  let risk_null: RiskInfo = serde_json::from_str(risk_json).unwrap();
  let risk_missing: RiskInfo = serde_json::from_str(
    r#"{"cross_risk_parameters":{"market_id":0,"collateral":"1","total_account_value":"1","initial_margin_req":"0","maintenance_margin_req":"0","close_out_margin_req":"0"}}"#,
  )
  .unwrap();
  assert_eq!(risk_null, risk_missing);

  let rp = r#"{"market_id":0,"collateral":"1","total_account_value":"1","initial_margin_req":"0","maintenance_margin_req":"0","close_out_margin_req":"0"}"#;
  let liq_null: LiquidationInfo = serde_json::from_str(&format!(
    r#"{{"positions":null,"risk_info_before":{{"cross_risk_parameters":{rp}}},"risk_info_after":{{"cross_risk_parameters":{rp}}},"mark_prices":null,"assets":null,"asset_index_prices":null}}"#
  ))
  .unwrap();
  let liq_missing: LiquidationInfo = serde_json::from_str(&format!(
    r#"{{"risk_info_before":{{"cross_risk_parameters":{rp}}},"risk_info_after":{{"cross_risk_parameters":{rp}}}}}"#
  ))
  .unwrap();
  assert_eq!(liq_null, liq_missing);
  assert!(
    serde_json::to_string(&liq_null)
      .unwrap()
      .contains(r#""mark_prices":{}"#)
  );

  // Required BTreeMap and BTreeMap<K, Vec<V>> fields on WebSocket payloads.
  let ws_assets_null: WsAccountAllAssets =
    serde_json::from_str(r#"{"assets":null,"channel":"account_all_assets:1","timestamp":1}"#)
      .unwrap();
  let ws_assets_empty: WsAccountAllAssets =
    serde_json::from_str(r#"{"assets":{},"channel":"account_all_assets:1","timestamp":1}"#)
      .unwrap();
  assert_eq!(ws_assets_null, ws_assets_empty);
  assert!(
    serde_json::to_string(&ws_assets_null)
      .unwrap()
      .contains(r#""assets":{}"#)
  );
  assert!(
    serde_json::from_str::<WsAccountAllAssets>(
      r#"{"channel":"account_all_assets:1","timestamp":1}"#
    )
    .is_err()
  );

  let ws_avg_null: WsAccountSpotAvgEntryPrices = serde_json::from_str(
    r#"{"avg_entry_prices":null,"channel":"account_spot_avg_entry_prices:1","timestamp":1}"#,
  )
  .unwrap();
  assert!(ws_avg_null.avg_entry_prices().is_empty());
  assert!(
    serde_json::from_str::<WsAccountSpotAvgEntryPrices>(
      r#"{"channel":"account_spot_avg_entry_prices:1","timestamp":1}"#,
    )
    .is_err()
  );

  // Nested BTreeMap<K, Vec<V>>: both outer `null` and inner `{"0": null}` decode as empty.
  let all_orders_null: WsAccountAllOrders =
    serde_json::from_str(r#"{"channel":"account_all_orders:1","orders":null}"#).unwrap();
  assert!(all_orders_null.orders().is_empty());
  let all_orders_inner_null: WsAccountAllOrders =
    serde_json::from_str(r#"{"channel":"account_all_orders:1","orders":{"0":null}}"#).unwrap();
  let all_orders_inner_empty: WsAccountAllOrders =
    serde_json::from_str(r#"{"channel":"account_all_orders:1","orders":{"0":[]}}"#).unwrap();
  assert_eq!(all_orders_inner_null, all_orders_inner_empty);
  assert!(
    serde_json::from_str::<WsAccountAllOrders>(r#"{"channel":"account_all_orders:1"}"#).is_err()
  );

  let orders_ws_null: WsAccountOrders =
    serde_json::from_str(r#"{"account":1,"channel":"account_orders:0","nonce":1,"orders":null}"#)
      .unwrap();
  assert!(orders_ws_null.orders().is_empty());
  let orders_ws_inner_null: WsAccountOrders = serde_json::from_str(
    r#"{"account":1,"channel":"account_orders:0","nonce":1,"orders":{"0":null}}"#,
  )
  .unwrap();
  let orders_ws_inner_empty: WsAccountOrders = serde_json::from_str(
    r#"{"account":1,"channel":"account_orders:0","nonce":1,"orders":{"0":[]}}"#,
  )
  .unwrap();
  assert_eq!(orders_ws_inner_null, orders_ws_inner_empty);
  assert!(
    serde_json::from_str::<WsAccountOrders>(
      r#"{"account":1,"channel":"account_orders:0","nonce":1}"#,
    )
    .is_err()
  );

  let ws_tx_null: WsAccountTx =
    serde_json::from_str(r#"{"channel":"account_tx:1","txs":null}"#).unwrap();
  assert!(ws_tx_null.txs().is_empty());
  assert!(serde_json::from_str::<WsAccountTx>(r#"{"channel":"account_tx:1"}"#).is_err());

  let ws_mkt_null: WsAccountMarket = serde_json::from_str(
    r#"{"account":1,"channel":"account_market:0:1","orders":null,"trades":null}"#,
  )
  .unwrap();
  let ws_mkt_missing: WsAccountMarket =
    serde_json::from_str(r#"{"account":1,"channel":"account_market:0:1"}"#).unwrap();
  assert_eq!(ws_mkt_null, ws_mkt_missing);

  let ws_pool_null: WsPoolData = serde_json::from_str(
    r#"{"channel":"pool_data:1","account":1,"trades":null,"orders":{"0":null},"positions":null,"shares":null,"funding_histories":{"0":null}}"#,
  )
  .unwrap();
  let ws_pool_empty: WsPoolData = serde_json::from_str(
    r#"{"channel":"pool_data:1","account":1,"trades":{},"orders":{"0":[]},"positions":{},"shares":[],"funding_histories":{"0":[]}}"#,
  )
  .unwrap();
  assert_eq!(ws_pool_null, ws_pool_empty);

  let ws_notif_null: WsNotificationsUpdate =
    serde_json::from_str(r#"{"channel":"notification:1","notifs":null}"#).unwrap();
  assert!(ws_notif_null.notifs().is_empty());
  assert!(
    serde_json::from_str::<WsNotificationsUpdate>(r#"{"channel":"notification:1"}"#).is_err()
  );

  let ws_batch_null: WsSendTxBatchResponse =
    serde_json::from_str(r#"{"code":200,"tx_hash":null}"#).unwrap();
  assert!(ws_batch_null.tx_hash().is_empty());
  assert!(serde_json::from_str::<WsSendTxBatchResponse>(r#"{"code":200}"#).is_err());

  // Polymorphic market stats payloads treat `null` as empty `Many`, while rejecting missing keys.
  let ms_null: WsMarketStatsUpdate =
    serde_json::from_str(r#"{"channel":"market_stats:all","market_stats":null}"#).unwrap();
  let ms_empty: WsMarketStatsUpdate =
    serde_json::from_str(r#"{"channel":"market_stats:all","market_stats":{}}"#).unwrap();
  assert_eq!(ms_null, ms_empty);
  assert!(matches!(
    ms_null.market_stats(),
    WsMarketStatsPayload::Many(m) if m.is_empty()
  ));
  assert!(
    serde_json::from_str::<WsMarketStatsUpdate>(r#"{"channel":"market_stats:all"}"#).is_err()
  );

  let sms_null: WsSpotMarketStatsUpdate =
    serde_json::from_str(r#"{"channel":"spot_market_stats:all","spot_market_stats":null}"#)
      .unwrap();
  let sms_empty: WsSpotMarketStatsUpdate =
    serde_json::from_str(r#"{"channel":"spot_market_stats:all","spot_market_stats":{}}"#).unwrap();
  assert_eq!(sms_null, sms_empty);
  assert!(matches!(
    sms_null.spot_market_stats(),
    WsSpotMarketStatsPayload::Many(m) if m.is_empty()
  ));
  assert!(
    serde_json::from_str::<WsSpotMarketStatsUpdate>(r#"{"channel":"spot_market_stats:all"}"#)
      .is_err()
  );

  // Confirm `PerpsOrderBookDetail` has `daily_chart` normalized from `null` to `{}` when missing vs null.
  let detail_json = include_str!("fixtures/order_book_details.json");
  let details: OrderBookDetails = serde_json::from_str(detail_json).unwrap();
  let first: &PerpsOrderBookDetail = &details.order_book_details()[0];
  let mut val = serde_json::to_value(first).unwrap();
  val["daily_chart"] = Value::Null;
  let from_null: PerpsOrderBookDetail =
    serde_json::from_str(&serde_json::to_string(&val).unwrap()).unwrap();
  assert!(from_null.daily_chart().is_empty());

  // Nested Vec<Vec<i64>> (`ExplorerTxStatsChart::data`): both outer `null` and inner `[null]`
  // decode identically to `[]` and `[[]]`, while missing `data` remains an error.
  let tx_stats_outer_null: ExplorerTxStats =
    serde_json::from_str(r#"{"data":{"chart":{"types":null,"data":null}}}"#).unwrap();
  let tx_stats_outer_empty: ExplorerTxStats =
    serde_json::from_str(r#"{"data":{"chart":{"types":[],"data":[]}}}"#).unwrap();
  assert_eq!(tx_stats_outer_null, tx_stats_outer_empty);
  assert!(
    serde_json::to_string(&tx_stats_outer_null)
      .unwrap()
      .contains(r#""data":[]"#)
  );
  let tx_stats_inner_null: ExplorerTxStats =
    serde_json::from_str(r#"{"data":{"chart":{"types":["timestamp"],"data":[null,[1,2],null]}}}"#)
      .unwrap();
  let tx_stats_inner_empty: ExplorerTxStats =
    serde_json::from_str(r#"{"data":{"chart":{"types":["timestamp"],"data":[[],[1,2],[]]}}}"#)
      .unwrap();
  assert_eq!(tx_stats_inner_null, tx_stats_inner_empty);
  assert!(serde_json::from_str::<ExplorerTxStats>(r#"{"data":{"chart":{"types":[]}}}"#).is_err());
}

#[cfg(all(feature = "std", not(miri)))]
#[test]
fn source_guard_all_response_lists_and_maps_accept_null() {
  use std::collections::BTreeSet;
  use std::path::{Path, PathBuf};

  /// Custom-`Deserialize` collection fields verified by dedicated unit/fixture tests.
  const ALLOWLIST: &[(&str, &str, &str, &str)] = &[
    (
      "rest/tx.rs",
      "L2TxAttributes",
      "0",
      "custom Deserialize wraps Option::<BTreeMap<u8, i64>>::deserialize",
    ),
    (
      "ws/message.rs",
      "WsMarketStatsPayload",
      "Many",
      "custom Deserialize maps JSON null to Self::Many(BTreeMap::new())",
    ),
    (
      "ws/message.rs",
      "WsMarketStatsPayloadRepr",
      "Many",
      "private untagged helper invoked inside Option::<_>::deserialize",
    ),
    (
      "ws/message.rs",
      "WsSpotMarketStatsPayload",
      "Many",
      "custom Deserialize maps JSON null to Self::Many(BTreeMap::new())",
    ),
    (
      "ws/message.rs",
      "WsSpotMarketStatsPayloadRepr",
      "Many",
      "private untagged helper invoked inside Option::<_>::deserialize",
    ),
  ];

  fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
      .unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()))
      .map(|e| e.expect("dir entry").path())
      .collect();
    entries.sort();
    for path in entries {
      if path.is_dir() {
        collect_rs_files(&path, out);
      } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
        out.push(path);
      }
    }
  }

  /// Strips `//` and `/* ... */` comments while preserving string literals and UTF-8 bytes.
  fn strip_comments(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
      if bytes[i] == b'"' {
        out.push(b'"');
        i += 1;
        while i < bytes.len() {
          let b = bytes[i];
          out.push(b);
          i += 1;
          if b == b'\\' && i < bytes.len() {
            out.push(bytes[i]);
            i += 1;
          } else if b == b'"' {
            break;
          }
        }
      } else if bytes[i] == b'r'
        && i + 1 < bytes.len()
        && (bytes[i + 1] == b'"' || bytes[i + 1] == b'#')
      {
        let start = i;
        i += 1;
        let mut hashes = 0;
        while i < bytes.len() && bytes[i] == b'#' {
          hashes += 1;
          i += 1;
        }
        if i < bytes.len() && bytes[i] == b'"' {
          out.extend_from_slice(&bytes[start..=i]);
          i += 1;
          while i < bytes.len() {
            let b = bytes[i];
            out.push(b);
            i += 1;
            if b == b'"' {
              let mut matched = 0;
              while matched < hashes && i + matched < bytes.len() && bytes[i + matched] == b'#' {
                matched += 1;
              }
              if matched == hashes {
                out.extend(core::iter::repeat_n(b'#', hashes));
                i += hashes;
                break;
              }
            }
          }
        } else {
          out.extend_from_slice(&bytes[start..i]);
        }
      } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
        i += 2;
        while i < bytes.len() && bytes[i] != b'\n' {
          i += 1;
        }
      } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
        i += 2;
        let mut depth = 1usize;
        while i < bytes.len() && depth > 0 {
          if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
          } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
          } else {
            if bytes[i] == b'\n' {
              out.push(b'\n');
            }
            i += 1;
          }
        }
      } else {
        out.push(bytes[i]);
        i += 1;
      }
    }
    String::from_utf8(out).expect("comment-stripped Rust source must stay valid UTF-8")
  }

  fn strip_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
  }

  fn parse_ident(bytes: &[u8], start: usize) -> Option<(&str, usize)> {
    if start >= bytes.len() || !(bytes[start].is_ascii_alphabetic() || bytes[start] == b'_') {
      return None;
    }
    let mut end = start + 1;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
      end += 1;
    }
    Some((core::str::from_utf8(&bytes[start..end]).unwrap(), end))
  }

  fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
      i += 1;
    }
    i
  }

  fn skip_balanced(bytes: &[u8], open: u8, close: u8, start: usize) -> usize {
    debug_assert_eq!(bytes[start], open);
    let mut i = start + 1;
    let mut depth = 1usize;
    while i < bytes.len() && depth > 0 {
      if bytes[i] == b'"' {
        i += 1;
        while i < bytes.len() {
          if bytes[i] == b'\\' {
            i += 2;
          } else if bytes[i] == b'"' {
            i += 1;
            break;
          } else {
            i += 1;
          }
        }
        continue;
      }
      if bytes[i] == open {
        depth += 1;
      } else if bytes[i] == close {
        depth -= 1;
      }
      i += 1;
    }
    i
  }

  fn split_top_level_commas(s: &str) -> Vec<&str> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut angle = 0usize;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    let mut i = 0;
    while i < bytes.len() {
      match bytes[i] {
        b'"' => {
          i += 1;
          while i < bytes.len() {
            if bytes[i] == b'\\' {
              i += 2;
            } else if bytes[i] == b'"' {
              i += 1;
              break;
            } else {
              i += 1;
            }
          }
          continue;
        }
        b'<' => angle += 1,
        b'>' => angle = angle.saturating_sub(1),
        b'(' => paren += 1,
        b')' => paren = paren.saturating_sub(1),
        b'[' => bracket += 1,
        b']' => bracket = bracket.saturating_sub(1),
        b'{' => brace += 1,
        b'}' => brace = brace.saturating_sub(1),
        b',' if angle == 0 && paren == 0 && bracket == 0 && brace == 0 => {
          out.push(&s[start..i]);
          start = i + 1;
        }
        _ => {}
      }
      i += 1;
    }
    if start < s.len() {
      out.push(&s[start..]);
    }
    out
  }

  fn extract_leading_attrs(s: &str) -> (String, &str) {
    let bytes = s.as_bytes();
    let mut i = skip_ws(bytes, 0);
    let mut attrs = String::new();
    while i + 1 < bytes.len() && bytes[i] == b'#' && bytes[i + 1] == b'[' {
      let end = skip_balanced(bytes, b'[', b']', i + 1);
      attrs.push_str(&s[i..end]);
      attrs.push('\n');
      i = skip_ws(bytes, end);
    }
    (attrs, &s[i..])
  }

  #[derive(Default)]
  struct GuardState {
    checked: usize,
    used_allowlist: BTreeSet<(String, String, String)>,
    violations: Vec<String>,
  }

  impl GuardState {
    fn check_field(&mut self, rel: &str, item: &str, field: &str, ty: &str, attrs: &str) {
      let ty_ws = strip_ws(ty);
      let attrs_ws = strip_ws(attrs);

      let has_collection = ty_ws.contains("Vec<")
        || ty_ws.contains("BTreeMap<")
        || ty_ws.contains("HashMap<")
        || ty_ws.contains("BTreeSet<")
        || ty_ws.contains("HashSet<");
      if !has_collection {
        return;
      }
      self.checked += 1;

      if ALLOWLIST
        .iter()
        .any(|(f, it, fl, _)| *f == rel && *it == item && *fl == field)
      {
        self
          .used_allowlist
          .insert((rel.to_owned(), item.to_owned(), field.to_owned()));
        return;
      }

      if ty_ws.contains("HashMap<") || ty_ws.contains("HashSet<") || ty_ws.contains("BTreeSet<") {
        self.violations.push(format!(
          "{rel}: {item}::{field} has unsupported collection type `{ty_ws}` without a null-safe reader"
        ));
        return;
      }

      if let Some(inner) = ty_ws
        .strip_prefix("Option<")
        .and_then(|s| s.strip_suffix('>'))
      {
        if inner.starts_with("BTreeMap<") && inner.contains("Vec<") {
          self.violations.push(format!(
            "{rel}: {item}::{field} (`{ty_ws}`) nests `Vec` inside `Option<BTreeMap<...>>` without a null-safe inner reader"
          ));
        }
        return;
      }

      let is_vec = ty_ws.starts_with("Vec<")
        || ty_ws.starts_with("std::vec::Vec<")
        || ty_ws.starts_with("alloc::vec::Vec<");
      let is_btree_map = ty_ws.starts_with("BTreeMap<")
        || ty_ws.starts_with("std::collections::BTreeMap<")
        || ty_ws.starts_with("alloc::collections::BTreeMap<");

      if is_vec {
        let inner = ty_ws
          .split_once('<')
          .and_then(|(_, rest)| rest.strip_suffix('>'))
          .unwrap_or("");
        let is_vec_of_vecs = inner.starts_with("Vec<")
          || inner.starts_with("std::vec::Vec<")
          || inner.starts_with("alloc::vec::Vec<");
        if is_vec_of_vecs {
          let inner2 = inner
            .split_once('<')
            .and_then(|(_, rest)| rest.strip_suffix('>'))
            .unwrap_or("");
          if inner2.contains("Vec<") || inner2.contains("BTreeMap<") {
            self.violations.push(format!(
              "{rel}: {item}::{field} (`{ty_ws}`) has nested collection deeper than `Vec<Vec<_>>` without dedicated null-safe reader"
            ));
          } else if !attrs_ws.contains(
            r#"deserialize_with="crate::utils::serde_helpers::null_as_empty_vec_of_vecs""#,
          ) {
            self.violations.push(format!(
              "{rel}: {item}::{field} (`{ty_ws}`) is missing `null_as_empty_vec_of_vecs`"
            ));
          }
        } else if inner.contains("Vec<") || inner.contains("BTreeMap<") {
          self.violations.push(format!(
            "{rel}: {item}::{field} (`{ty_ws}`) has nested collection inside `Vec` without dedicated null-safe reader"
          ));
        } else if !attrs_ws
          .contains(r#"deserialize_with="crate::utils::serde_helpers::null_as_empty_vec""#)
        {
          self.violations.push(format!(
            "{rel}: {item}::{field} (`{ty_ws}`) is missing `null_as_empty_vec`"
          ));
        }
        return;
      }

      if is_btree_map {
        let inner = ty_ws
          .split_once('<')
          .and_then(|(_, rest)| rest.strip_suffix('>'))
          .unwrap_or("");
        if inner.contains("Vec<") {
          if !attrs_ws.contains(
            r#"deserialize_with="crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs""#,
          ) {
            self.violations.push(format!(
              "{rel}: {item}::{field} (`{ty_ws}`) is missing `null_as_empty_btree_map_of_vecs`"
            ));
          }
        } else if !attrs_ws
          .contains(r#"deserialize_with="crate::utils::serde_helpers::null_as_empty_btree_map""#)
        {
          self.violations.push(format!(
            "{rel}: {item}::{field} (`{ty_ws}`) is missing `null_as_empty_btree_map`"
          ));
        }
        return;
      }

      self.violations.push(format!(
        "{rel}: {item}::{field} (`{ty_ws}`) contains a collection type without a null-safe reader"
      ));
    }
  }

  let src_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
  let mut files = Vec::new();
  collect_rs_files(&src_root, &mut files);

  let mut state = GuardState::default();

  for file in files {
    let rel = file
      .strip_prefix(&src_root)
      .expect("strip src root")
      .to_string_lossy()
      .replace('\\', "/");
    if rel == "utils.rs" {
      continue;
    }
    let raw = std::fs::read_to_string(&file)
      .unwrap_or_else(|err| panic!("failed to read {}: {err}", file.display()));
    let cleaned = strip_comments(&raw);
    let bytes = cleaned.as_bytes();
    let mut i = 0;
    let mut pending_attrs = String::new();

    while i < bytes.len() {
      i = skip_ws(bytes, i);
      if i >= bytes.len() {
        break;
      }

      // Skip string literals so keywords inside strings never confuse the scanner.
      if bytes[i] == b'"' {
        i += 1;
        while i < bytes.len() {
          if bytes[i] == b'\\' {
            i += 2;
          } else if bytes[i] == b'"' {
            i += 1;
            break;
          } else {
            i += 1;
          }
        }
        continue;
      }

      // Outer attributes `#[...]`; inner attributes `#![...]` are skipped.
      if bytes[i] == b'#' && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
        let end = skip_balanced(bytes, b'[', b']', i + 1);
        pending_attrs.push_str(&cleaned[i..end]);
        pending_attrs.push('\n');
        i = end;
        continue;
      }
      if bytes[i] == b'#' && i + 2 < bytes.len() && bytes[i + 1] == b'!' && bytes[i + 2] == b'[' {
        i = skip_balanced(bytes, b'[', b']', i + 2);
        continue;
      }

      if let Some((word, next)) = parse_ident(bytes, i) {
        if word == "pub" {
          i = skip_ws(bytes, next);
          if i < bytes.len() && bytes[i] == b'(' {
            i = skip_balanced(bytes, b'(', b')', i);
          }
          continue;
        }
        if word == "mod" && strip_ws(&pending_attrs).contains("#[cfg(test)]") {
          pending_attrs.clear();
          i = next;
          while i < bytes.len() && bytes[i] != b'{' && bytes[i] != b';' {
            i += 1;
          }
          if i < bytes.len() && bytes[i] == b'{' {
            i = skip_balanced(bytes, b'{', b'}', i);
          }
          continue;
        }
        if word == "struct" || word == "enum" {
          let item_attrs = std::mem::take(&mut pending_attrs);
          i = skip_ws(bytes, next);
          let Some((name, after_name)) = parse_ident(bytes, i) else {
            continue;
          };
          i = skip_ws(bytes, after_name);
          // Skip optional generic parameters `<...>` and `where ...`.
          if i < bytes.len() && bytes[i] == b'<' {
            i = skip_balanced(bytes, b'<', b'>', i);
            i = skip_ws(bytes, i);
          }
          while i < bytes.len() && bytes[i] != b'{' && bytes[i] != b'(' && bytes[i] != b';' {
            i += 1;
          }
          if i >= bytes.len() {
            break;
          }
          if bytes[i] == b';' {
            i += 1;
            continue;
          }
          if word == "struct" && bytes[i] == b'(' {
            let end = skip_balanced(bytes, b'(', b')', i);
            let tuple_body = &cleaned[i + 1..end - 1];
            for (idx, part) in split_top_level_commas(tuple_body).into_iter().enumerate() {
              let (fattrs, rest) = extract_leading_attrs(part);
              let ty = rest.trim().trim_start_matches("pub").trim();
              let combined = format!("{item_attrs}\n{fattrs}");
              state.check_field(&rel, name, &idx.to_string(), ty, &combined);
            }
            i = end;
            continue;
          }
          if bytes[i] == b'{' {
            let end = skip_balanced(bytes, b'{', b'}', i);
            let body = &cleaned[i + 1..end - 1];
            if word == "struct" {
              for part in split_top_level_commas(body) {
                let (fattrs, rest) = extract_leading_attrs(part);
                let rest = rest.trim();
                if rest.is_empty() {
                  continue;
                }
                if let Some((lhs, ty)) = rest.split_once(':') {
                  let field_name = lhs.split_whitespace().last().unwrap_or("").trim();
                  state.check_field(&rel, name, field_name, ty.trim(), &fattrs);
                }
              }
            } else {
              // Enum: inspect each variant's tuple payload or struct-variant fields.
              for part in split_top_level_commas(body) {
                let (vattrs, rest) = extract_leading_attrs(part);
                let rest = rest.trim();
                if rest.is_empty() {
                  continue;
                }
                let rbytes = rest.as_bytes();
                let Some((vname, after_v)) = parse_ident(rbytes, 0) else {
                  continue;
                };
                let after = rest[after_v..].trim();
                if let Some(tuple) = after.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
                  state.check_field(&rel, name, vname, tuple.trim(), &vattrs);
                } else if let Some(sbody) =
                  after.strip_prefix('{').and_then(|s| s.strip_suffix('}'))
                {
                  for fpart in split_top_level_commas(sbody) {
                    let (fattrs, frest) = extract_leading_attrs(fpart);
                    if let Some((lhs, ty)) = frest.trim().split_once(':') {
                      let fname = lhs.split_whitespace().last().unwrap_or("").trim();
                      state.check_field(
                        &rel,
                        name,
                        &format!("{vname}::{fname}"),
                        ty.trim(),
                        &fattrs,
                      );
                    }
                  }
                }
              }
            }
            i = end;
            continue;
          }
        }
        // Any other item keyword resets pending attributes so function/impl attributes don't leak.
        if matches!(
          word,
          "fn" | "impl" | "trait" | "type" | "const" | "static" | "use" | "mod" | "macro_rules"
        ) {
          pending_attrs.clear();
        }
        i = next;
        continue;
      }

      if bytes[i] == b';' {
        pending_attrs.clear();
      }
      i += 1;
    }
  }

  assert!(
    state.violations.is_empty(),
    "response collection fields missing null-as-empty deserializer:\n{}",
    state.violations.join("\n")
  );
  assert!(
    state.checked >= 130,
    "expected source guard to inspect at least 130 collection fields, got {}",
    state.checked
  );

  for (file, item, field, _) in ALLOWLIST {
    assert!(
      state
        .used_allowlist
        .contains(&((*file).to_owned(), (*item).to_owned(), (*field).to_owned())),
      "stale ALLOWLIST entry: {file}: {item}::{field}"
    );
  }
}
