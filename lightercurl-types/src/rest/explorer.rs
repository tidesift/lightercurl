use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  enums::BatchStatus,
  ids::{BatchNumber, BlockHeight, MarketId},
};

/// L1 settlement transaction hashes for a committed/verified/executed rollup batch.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBatchDetails {
  #[cfg_attr(feature = "serde", serde(default))]
  commit_tx_hash: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  verify_tx_hash: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  execute_tx_hash: Option<SmolStr>,
}

impl ExplorerBatchDetails {
  /// Returns the Ethereum L1 batch commitment transaction hash, if committed.
  #[inline]
  pub fn commit_tx_hash(&self) -> Option<&str> {
    self.commit_tx_hash.as_deref()
  }

  /// Returns the Ethereum L1 ZK proof verification transaction hash, if verified.
  #[inline]
  pub fn verify_tx_hash(&self) -> Option<&str> {
    self.verify_tx_hash.as_deref()
  }

  /// Returns the Ethereum L1 batch execution transaction hash, if executed.
  #[inline]
  pub fn execute_tx_hash(&self) -> Option<&str> {
    self.execute_tx_hash.as_deref()
  }
}

/// Recent rollup block summary returned by Explorer `GET /blocks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBlock {
  block_height: BlockHeight,
  created_at: i64,
  updated_at: Timestamp,
  block_size: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  batch_status: Option<BatchStatus>,
  #[cfg_attr(feature = "serde", serde(default))]
  batch_details: Option<ExplorerBatchDetails>,
}

impl ExplorerBlock {
  /// Returns the L2 block height.
  #[inline]
  pub const fn block_height(&self) -> BlockHeight {
    self.block_height
  }

  /// Returns the block creation timestamp in Unix milliseconds.
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the RFC 3339 last-update timestamp.
  #[inline]
  pub const fn updated_at(&self) -> Timestamp {
    self.updated_at
  }

  /// Returns the number of transactions in the block.
  #[inline]
  pub const fn block_size(&self) -> i64 {
    self.block_size
  }

  /// Returns the L1 batch status, if the block has been assigned to a batch.
  #[inline]
  pub const fn batch_status(&self) -> Option<BatchStatus> {
    self.batch_status
  }

  /// Returns L1 batch transaction hashes, if available.
  #[inline]
  pub const fn batch_details(&self) -> Option<&ExplorerBatchDetails> {
    self.batch_details.as_ref()
  }
}

/// Recent rollup batch summary returned by Explorer `GET /batches`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerBatch {
  batch_number: BatchNumber,
  updated_at: Timestamp,
  batch_size: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  batch_status: Option<BatchStatus>,
  #[cfg_attr(feature = "serde", serde(default))]
  batch_details: Option<ExplorerBatchDetails>,
}

impl ExplorerBatch {
  /// Returns the rollup batch sequence number.
  #[inline]
  pub const fn batch_number(&self) -> BatchNumber {
    self.batch_number
  }

  /// Returns the RFC 3339 last-update timestamp.
  #[inline]
  pub const fn updated_at(&self) -> Timestamp {
    self.updated_at
  }

  /// Returns the number of blocks/slots in the batch.
  #[inline]
  pub const fn batch_size(&self) -> i64 {
    self.batch_size
  }

  /// Returns the L1 settlement status, if committed.
  #[inline]
  pub const fn batch_status(&self) -> Option<BatchStatus> {
    self.batch_status
  }

  /// Returns L1 transaction hashes, if committed.
  #[inline]
  pub const fn batch_details(&self) -> Option<&ExplorerBatchDetails> {
    self.batch_details.as_ref()
  }
}

/// Market index entry returned by Explorer `GET /markets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerMarket {
  symbol: SmolStr,
  market_index: MarketId,
}

impl ExplorerMarket {
  /// Returns the market symbol.
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the public market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }
}

/// Aggregate rollup counters returned by Explorer `GET /total`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTotalValues {
  blocks: i64,
  batches: i64,
  accounts: i64,
  txs: i64,
}

impl ExplorerTotalValues {
  /// Returns the total L2 block count.
  #[inline]
  pub const fn blocks(&self) -> i64 {
    self.blocks
  }

  /// Returns the total rollup batch count.
  #[inline]
  pub const fn batches(&self) -> i64 {
    self.batches
  }

  /// Returns the total registered account count.
  #[inline]
  pub const fn accounts(&self) -> i64 {
    self.accounts
  }

  /// Returns the total executed L2 transaction count.
  #[inline]
  pub const fn txs(&self) -> i64 {
    self.txs
  }
}

/// Trade pubdata body nested inside an Explorer `"Trade"` log (`pubdata.trade_pubdata`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTradePubData {
  trade_type: i32,
  market_index: MarketId,
  is_taker_ask: u8,
  maker_fee: i32,
  taker_fee: i32,
  taker_account_index: SmolStr,
  maker_account_index: SmolStr,
  fee_account_index: SmolStr,
  price: Decimal,
  size: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee: Option<i32>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee_collector_index: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee: Option<i32>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee_collector_index: Option<SmolStr>,
}

impl ExplorerTradePubData {
  /// Returns the numeric trade type.
  #[inline]
  pub const fn trade_type(&self) -> i32 {
    self.trade_type
  }

  /// Returns the market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns `true` if the taker side was ask (`is_taker_ask == 1`).
  #[inline]
  pub const fn is_taker_ask(&self) -> bool {
    self.is_taker_ask != 0
  }

  /// Returns the maker fee in ticks.
  #[inline]
  pub const fn maker_fee(&self) -> i32 {
    self.maker_fee
  }

  /// Returns the taker fee in ticks.
  #[inline]
  pub const fn taker_fee(&self) -> i32 {
    self.taker_fee
  }

  /// Returns the string-encoded taker account index.
  #[inline]
  pub fn taker_account_index(&self) -> &str {
    self.taker_account_index.as_str()
  }

  /// Returns the string-encoded maker account index.
  #[inline]
  pub fn maker_account_index(&self) -> &str {
    self.maker_account_index.as_str()
  }

  /// Returns the string-encoded fee collector account index.
  #[inline]
  pub fn fee_account_index(&self) -> &str {
    self.fee_account_index.as_str()
  }

  /// Returns the execution price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the execution size.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Returns the optional integrator maker fee in ticks.
  #[inline]
  pub const fn integrator_maker_fee(&self) -> Option<i32> {
    self.integrator_maker_fee
  }

  /// Returns the optional integrator maker fee collector index.
  #[inline]
  pub fn integrator_maker_fee_collector_index(&self) -> Option<&str> {
    self.integrator_maker_fee_collector_index.as_deref()
  }

  /// Returns the optional integrator taker fee in ticks.
  #[inline]
  pub const fn integrator_taker_fee(&self) -> Option<i32> {
    self.integrator_taker_fee
  }

  /// Returns the optional integrator taker fee collector index.
  #[inline]
  pub fn integrator_taker_fee_collector_index(&self) -> Option<&str> {
    self.integrator_taker_fee_collector_index.as_deref()
  }
}

/// Wrapper for `pubdata` on Explorer trade logs (`{"trade_pubdata": ...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerTradePubDataEnvelope {
  trade_pubdata: ExplorerTradePubData,
}

impl ExplorerTradePubDataEnvelope {
  /// Returns the inner trade pubdata record.
  #[inline]
  pub const fn trade_pubdata(&self) -> &ExplorerTradePubData {
    &self.trade_pubdata
  }
}

/// Explorer transaction log returned by `GET /logs/{hash}`.
///
/// Generic over `P` (the pubdata object) so callers can deserialize into a typed envelope such as
/// [`ExplorerTradePubDataEnvelope`] or a raw JSON value without coupling `lightercurl-types` to a
/// specific JSON DOM library.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerLog<P> {
  tx_type: SmolStr,
  hash: SmolStr,
  time: Timestamp,
  pubdata: P,
  pubdata_type: SmolStr,
  block_number: BlockHeight,
  #[cfg_attr(feature = "serde", serde(default))]
  batch_number: Option<BatchNumber>,
  #[cfg_attr(feature = "serde", serde(default))]
  status: Option<SmolStr>,
}

impl<P> ExplorerLog<P> {
  /// Returns the symbolic transaction type name (for example `"InternalClaimOrder"`).
  #[inline]
  pub fn tx_type(&self) -> &str {
    self.tx_type.as_str()
  }

  /// Returns the transaction hash.
  #[inline]
  pub fn hash(&self) -> &str {
    self.hash.as_str()
  }

  /// Returns the RFC 3339 execution timestamp.
  #[inline]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the decoded pubdata payload.
  #[inline]
  pub const fn pubdata(&self) -> &P {
    &self.pubdata
  }

  /// Returns the pubdata type tag (for example `"Trade"`).
  #[inline]
  pub fn pubdata_type(&self) -> &str {
    self.pubdata_type.as_str()
  }

  /// Returns the L2 block number containing this log.
  #[inline]
  pub const fn block_number(&self) -> BlockHeight {
    self.block_number
  }

  /// Returns the rollup batch number, if batched.
  #[inline]
  pub const fn batch_number(&self) -> Option<BatchNumber> {
    self.batch_number
  }

  /// Returns the optional execution status string.
  #[inline]
  pub fn status(&self) -> Option<&str> {
    self.status.as_deref()
  }
}
