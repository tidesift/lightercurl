// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::{collections::BTreeMap, vec::Vec};

use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{BatchStatus, ExplorerSearchResultType, PositionSide},
  ids::{AssetId, BatchNumber, BlockHeight, MarketId},
};

/// L1 settlement transaction hashes for a committed/verified/executed rollup batch.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBatchDetails {
  /// The Ethereum L1 batch commitment transaction hash, if committed.
  #[cfg_attr(feature = "serde", serde(default))]
  commit_tx_hash: Option<Utf8Bytes>,
  /// The Ethereum L1 ZK proof verification transaction hash, if verified.
  #[cfg_attr(feature = "serde", serde(default))]
  verify_tx_hash: Option<Utf8Bytes>,
  /// The Ethereum L1 batch execution transaction hash, if executed.
  #[cfg_attr(feature = "serde", serde(default))]
  execute_tx_hash: Option<Utf8Bytes>,
}

/// Recent rollup block summary returned by Explorer `GET /blocks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBlock {
  /// The L2 block height.
  block_height: BlockHeight,
  /// The block creation timestamp in Unix milliseconds.
  created_at: i64,
  /// The RFC 3339 last-update timestamp.
  #[view(get(by = copy))]
  updated_at: Timestamp,
  /// The number of transactions in the block.
  block_size: i64,
  /// The L1 batch status, if the block has been assigned to a batch.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_status: Option<BatchStatus>,
  /// L1 batch transaction hashes, if available.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_details: Option<ExplorerBatchDetails>,
}

/// Recent rollup batch summary returned by Explorer `GET /batches`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBatch {
  /// The rollup batch sequence number.
  batch_number: BatchNumber,
  /// The RFC 3339 last-update timestamp.
  #[view(get(by = copy))]
  updated_at: Timestamp,
  /// The number of blocks/slots in the batch.
  batch_size: i64,
  /// The L1 settlement status, if committed.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_status: Option<BatchStatus>,
  /// L1 transaction hashes, if committed.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_details: Option<ExplorerBatchDetails>,
}

/// Market index entry returned by Explorer `GET /markets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerMarket {
  /// The market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The public market index.
  market_index: MarketId,
}

/// Aggregate rollup counters returned by Explorer `GET /total`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTotalValues {
  /// The total L2 block count.
  blocks: i64,
  /// The total rollup batch count.
  batches: i64,
  /// The total registered account count.
  accounts: i64,
  /// The total executed L2 transaction count.
  txs: i64,
}

/// Trade pubdata body nested inside an Explorer `"Trade"` log (`pubdata.trade_pubdata`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTradePubData {
  /// The numeric trade type.
  trade_type: i32,
  /// The market index.
  market_index: MarketId,
  #[view(skip)]
  is_taker_ask: u8,
  /// The maker fee in ticks.
  maker_fee: i32,
  /// The taker fee in ticks.
  taker_fee: i32,
  /// The string-encoded taker account index.
  #[view(get(const = false))]
  taker_account_index: Utf8Bytes,
  /// The string-encoded maker account index.
  #[view(get(const = false))]
  maker_account_index: Utf8Bytes,
  /// The string-encoded fee collector account index.
  #[view(get(const = false))]
  fee_account_index: Utf8Bytes,
  /// The execution price.
  price: Decimal,
  /// The execution size.
  size: Decimal,
  /// The optional integrator maker fee in ticks.
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee: Option<i32>,
  /// The optional integrator maker fee collector index.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee_collector_index: Option<Utf8Bytes>,
  /// The optional integrator taker fee in ticks.
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee: Option<i32>,
  /// The optional integrator taker fee collector index.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee_collector_index: Option<Utf8Bytes>,
}

impl ExplorerTradePubData {
  /// Returns `true` if the taker side was ask (`is_taker_ask == 1`).
  #[inline]
  pub const fn is_taker_ask(&self) -> bool {
    self.is_taker_ask != 0
  }
}

/// Wrapper for `pubdata` on Explorer trade logs (`{"trade_pubdata": ...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTradePubDataEnvelope {
  /// The inner trade pubdata record.
  trade_pubdata: ExplorerTradePubData,
}

/// Explorer transaction log returned by `GET /logs/{hash}`.
///
/// Generic over `P` (the pubdata object) so callers can deserialize into a typed envelope such as
/// [`ExplorerTradePubDataEnvelope`] or a raw JSON value without coupling `lightercurl-types` to a
/// specific JSON DOM library.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerLog<P> {
  /// The symbolic transaction type name (for example `"InternalClaimOrder"`).
  #[view(get(const = false))]
  tx_type: Utf8Bytes,
  /// The transaction hash.
  #[view(get(const = false))]
  hash: Utf8Bytes,
  /// The RFC 3339 execution timestamp.
  #[view(get(by = copy))]
  time: Timestamp,
  /// The decoded pubdata payload.
  #[view(get(by = ref))]
  pubdata: P,
  /// The pubdata type tag (for example `"Trade"`).
  #[view(get(const = false))]
  pubdata_type: Utf8Bytes,
  /// The L2 block number containing this log.
  block_number: BlockHeight,
  /// The rollup batch number, if batched.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_number: Option<BatchNumber>,
  /// The optional execution status string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  status: Option<Utf8Bytes>,
}

/// Single asset balance entry inside [`ExplorerAccountAssets`]
/// (`GET /accounts/{param}/assets`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerAccountAsset {
  /// Asset identifier.
  asset_id: AssetId,
  /// Asset symbol (for example `"USDC"` or `"LIT"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Total account asset balance.
  balance: Decimal,
  /// Locked asset balance reserved for open orders.
  locked_balance: Decimal,
}

/// Account asset balances returned by Explorer `GET /accounts/{param}/assets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerAccountAssets {
  /// Map from decimal asset ID string to enriched asset balance.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map")
  )]
  assets: BTreeMap<Utf8Bytes, ExplorerAccountAsset>,
}

/// Single open position entry inside [`ExplorerAccountPositions`]
/// (`GET /accounts/{param}/positions`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerAccountPosition {
  /// Public market index.
  market_index: MarketId,
  /// Position average entry price.
  entry_price: Decimal,
  /// Unrealized or running PnL.
  pnl: Decimal,
  /// Position direction (`"long"` or `"short"`).
  side: PositionSide,
  /// Signed position size (negative for shorts).
  size: Decimal,
}

/// Account positions returned by Explorer `GET /accounts/{param}/positions`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerAccountPositions {
  /// Map from decimal market index string to enriched position.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map")
  )]
  positions: BTreeMap<Utf8Bytes, ExplorerAccountPosition>,
}

/// Market transaction log returned by Explorer `GET /markets/{symbol}/logs`.
///
/// Generic over `P` (the pubdata object) so callers can deserialize into a typed envelope or a raw
/// JSON value without coupling `lightercurl-types` to a specific JSON DOM library.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerMarketLog<P> {
  /// The symbolic transaction type name (for example `"InternalClaimOrder"` or `"L2CreateOrder"`).
  #[view(get(const = false))]
  tx_type: Utf8Bytes,
  /// The transaction hash.
  #[view(get(const = false))]
  hash: Utf8Bytes,
  /// The RFC 3339 execution timestamp.
  #[view(get(by = copy))]
  time: Timestamp,
  /// The decoded pubdata payload.
  #[view(get(by = ref))]
  pubdata: P,
  /// The pubdata type tag (for example `"TradeWithFunding"` or `"Trade"`).
  #[view(get(const = false))]
  pubdata_type: Utf8Bytes,
}

/// Transaction log entry returned by Explorer `GET /accounts/{param}/logs` and embedded inside
/// [`ExplorerBlockDetail`] and [`ExplorerSearchResult`] (`account_logs`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTx<P> {
  /// The symbolic transaction type name.
  #[view(get(const = false))]
  tx_type: Utf8Bytes,
  /// The transaction hash.
  #[view(get(const = false))]
  hash: Utf8Bytes,
  /// The RFC 3339 execution timestamp.
  #[view(get(by = copy))]
  time: Timestamp,
  /// The decoded pubdata payload.
  #[view(get(by = ref))]
  pubdata: P,
  /// The pubdata type tag.
  #[view(get(const = false))]
  pubdata_type: Utf8Bytes,
  /// L1 batch settlement status, or `None` until assigned to a settled batch.
  #[cfg_attr(feature = "serde", serde(default))]
  status: Option<BatchStatus>,
}

/// Per-market rollup state snapshot nested inside [`ExplorerBlockDetail`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerMarketStat {
  /// Public market index.
  market_index: MarketId,
  /// Market price at block rollup time.
  market_price: Decimal,
  /// Index price at block rollup time.
  index_price: Decimal,
  /// Open interest at block rollup time.
  open_interest: Decimal,
  /// Most recent funding rate at block rollup time.
  last_funding_rate: Decimal,
}

/// Detailed rollup block object returned by Explorer `GET /blocks/{blockId}` and inside
/// [`ExplorerSearchResult::block`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBlockDetail<P> {
  /// L2 block number.
  block_number: BlockHeight,
  /// Rollup batch number, or `None` until the block is assigned to a batch.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_number: Option<BatchNumber>,
  /// Sequencer block timestamp in Unix milliseconds (omitted by non-mainnet Explorer servers).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  created_at: Option<i64>,
  /// L1 batch status, or `None` until assigned to a batch.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_status: Option<BatchStatus>,
  /// RFC 3339 timestamp of the last batch status update, or `None` until committed.
  #[view(get(by = copy))]
  #[cfg_attr(feature = "serde", serde(default))]
  batch_status_time: Option<Timestamp>,
  /// L1 settlement transaction hashes, if available.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_details: Option<ExplorerBatchDetails>,
  /// Total number of transactions in this block.
  total_transactions: i64,
  /// Transaction logs included in this block.
  #[cfg_attr(
    feature = "serde",
    serde(
      bound(deserialize = "P: Deserialize<'de>"),
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  logs: Vec<ExplorerTx<P>>,
  /// Market state snapshots at block rollup time.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  markets: Vec<ExplorerMarketStat>,
}

/// Compact block summary nested inside [`ExplorerBatchDetail::blocks`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBlockMeta {
  /// L2 block number.
  block_number: BlockHeight,
  /// Total number of transactions in the block.
  total_transactions: i64,
  /// RFC 3339 last-update timestamp.
  #[view(get(by = copy))]
  updated_at: Timestamp,
}

/// L1 settlement status transition nested inside [`ExplorerBatchDetail::status_changes`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBatchStatusChange {
  /// Resulting batch status (`committed`, `verified`, `executed`, or `nothing_to_execute`).
  batch_status: BatchStatus,
  /// Ethereum L1 transaction hash for this transition.
  #[view(get(const = false))]
  hash: Utf8Bytes,
  /// RFC 3339 timestamp of the transition.
  #[view(get(by = copy))]
  updated_at: Timestamp,
}

/// Detailed rollup batch object returned by Explorer `GET /batches/{batchId}` and inside
/// [`ExplorerSearchResult::batch`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBatchDetail {
  /// Rollup batch number.
  batch_number: BatchNumber,
  /// RFC 3339 last-update timestamp.
  #[view(get(by = copy))]
  updated_at: Timestamp,
  /// L1 settlement transaction hashes, if committed.
  #[cfg_attr(feature = "serde", serde(default))]
  batch_details: Option<ExplorerBatchDetails>,
  /// All blocks contained in this batch.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  blocks: Vec<ExplorerBlockMeta>,
  /// Recorded L1 batch status transitions.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  status_changes: Vec<ExplorerBatchStatusChange>,
}

/// Search match returned by Explorer `GET /search?q=...`.
///
/// Generic over `P` (the pubdata object) for `account_logs`, `block`, and `log` payloads.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerSearchResult<P> {
  /// Discriminant indicating which result fields are populated (`account`, `block`, `batch`, or
  /// `log`).
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  result_type: ExplorerSearchResultType,
  /// Account asset balances when `result_type` is [`ExplorerSearchResultType::Account`].
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  account_assets: Option<ExplorerAccountAssets>,
  /// Recent account transaction logs when `result_type` is [`ExplorerSearchResultType::Account`].
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  account_logs: Option<Vec<ExplorerTx<P>>>,
  /// Account open positions when `result_type` is [`ExplorerSearchResultType::Account`].
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  account_positions: Option<ExplorerAccountPositions>,
  /// Batch details when `result_type` is [`ExplorerSearchResultType::Batch`].
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  batch: Option<ExplorerBatchDetail>,
  /// Block details when `result_type` is [`ExplorerSearchResultType::Block`].
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  block: Option<ExplorerBlockDetail<P>>,
  /// Detailed transaction log when `result_type` is [`ExplorerSearchResultType::Log`].
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  log: Option<ExplorerLog<P>>,
}

/// Columnar time-series chart nested inside [`ExplorerTxStatsData`] (`GET /stats/tx`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTxStatsChart {
  /// Column names for each row in `data` (for example `["timestamp", "count", "uopsCount"]`).
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  types: Vec<Utf8Bytes>,
  /// Time-series rows matching the columns in `types`.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec_of_vecs")
  )]
  data: Vec<Vec<i64>>,
}

/// Inner `data` payload returned by Explorer `GET /stats/tx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTxStatsData {
  /// Transaction count chart series.
  chart: ExplorerTxStatsChart,
}

/// Transaction statistics envelope returned by Explorer `GET /stats/tx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTxStats {
  /// Inner statistics data container.
  data: ExplorerTxStatsData,
}
