use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::BatchStatus,
  ids::{BatchNumber, BlockHeight, MarketId},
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
