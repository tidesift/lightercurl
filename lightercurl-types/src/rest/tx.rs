use std::{collections::BTreeMap, string::String, vec::Vec};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  enums::{
    CancelAllTimeInForce, DepositStatus, ErrorCode, GroupingType, L2TxAttributeType, MarginMode,
    MarginUpdateDirection, TransferRoute, TxStatus, TxType, WithdrawStatus, WithdrawType,
  },
  ids::{
    AccountIndex, ApiKeyIndex, AssetId, BlockHeight, ClientOrderIndex, MarketId, Nonce, OrderIndex,
  },
};

/// Request body fields for `POST /api/v1/sendTx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReqSendTx {
  tx_type: TxType,
  tx_info: String,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_protection: Option<bool>,
}

impl ReqSendTx {
  /// Creates a new `sendTx` request from a signed transaction type and JSON-encoded `tx_info`.
  #[inline]
  pub fn new(tx_type: TxType, tx_info: impl Into<String>) -> Self {
    Self {
      tx_type,
      tx_info: tx_info.into(),
      price_protection: None,
    }
  }

  /// Configures the optional `price_protection` flag.
  #[must_use]
  #[inline]
  pub const fn with_price_protection(mut self, enabled: bool) -> Self {
    self.price_protection = Some(enabled);
    self
  }

  /// Returns the transaction type.
  #[inline]
  pub const fn tx_type(&self) -> TxType {
    self.tx_type
  }

  /// Returns the JSON-encoded signed transaction payload.
  #[inline]
  pub fn tx_info(&self) -> &str {
    self.tx_info.as_str()
  }

  /// Returns the optional price-protection flag.
  #[inline]
  pub const fn price_protection(&self) -> Option<bool> {
    self.price_protection
  }
}

/// Request body fields for `POST /api/v1/sendTxBatch` (up to 50 transactions).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReqSendTxBatch {
  tx_types: String,
  tx_infos: String,
}

impl ReqSendTxBatch {
  /// Creates a new `sendTxBatch` request from JSON-encoded `tx_types` and `tx_infos` arrays.
  #[inline]
  pub fn new(tx_types: impl Into<String>, tx_infos: impl Into<String>) -> Self {
    Self {
      tx_types: tx_types.into(),
      tx_infos: tx_infos.into(),
    }
  }

  /// Returns the JSON-encoded transaction types array string.
  #[inline]
  pub fn tx_types(&self) -> &str {
    self.tx_types.as_str()
  }

  /// Returns the JSON-encoded transaction infos array string.
  #[inline]
  pub fn tx_infos(&self) -> &str {
    self.tx_infos.as_str()
  }
}

/// Sequencer acceptance response returned by `POST /api/v1/sendTx`.
///
/// A `code == 200` response indicates acceptance into the sequencer pool, not final execution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespSendTx {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  tx_hash: SmolStr,
  predicted_execution_time_ms: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_remaining: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  remaining_send_tx: Option<i64>,
}

impl RespSendTx {
  /// Returns the response status code (`200` on acceptance).
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the L2 transaction hash.
  #[inline]
  pub fn tx_hash(&self) -> &str {
    self.tx_hash.as_str()
  }

  /// Returns the predicted execution timestamp in Unix milliseconds.
  #[inline]
  pub const fn predicted_execution_time_ms(&self) -> i64 {
    self.predicted_execution_time_ms
  }

  /// Returns remaining volume quota, if reported.
  #[inline]
  pub const fn volume_quota_remaining(&self) -> Option<i64> {
    self.volume_quota_remaining
  }

  /// Returns remaining `sendTx` quota in the current window, if reported.
  #[inline]
  pub const fn remaining_send_tx(&self) -> Option<i64> {
    self.remaining_send_tx
  }
}

/// Sequencer acceptance response returned by `POST /api/v1/sendTxBatch`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespSendTxBatch {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  tx_hash: Vec<SmolStr>,
  predicted_execution_time_ms: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_remaining: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  remaining_send_tx: Option<i64>,
}

impl RespSendTxBatch {
  /// Returns the response status code (`200` on acceptance).
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the L2 transaction hashes in batch submission order.
  #[inline]
  pub fn tx_hash(&self) -> &[SmolStr] {
    &self.tx_hash
  }

  /// Returns the predicted execution timestamp in Unix milliseconds.
  #[inline]
  pub const fn predicted_execution_time_ms(&self) -> i64 {
    self.predicted_execution_time_ms
  }

  /// Returns remaining volume quota, if reported.
  #[inline]
  pub const fn volume_quota_remaining(&self) -> Option<i64> {
    self.volume_quota_remaining
  }

  /// Returns remaining `sendTx` quota, if reported.
  #[inline]
  pub const fn remaining_send_tx(&self) -> Option<i64> {
    self.remaining_send_tx
  }
}

/// Transaction hash wrapper returned by endpoints such as `POST /api/v1/fastwithdraw`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TxHash {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  tx_hash: SmolStr,
}

impl TxHash {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the transaction hash.
  #[inline]
  pub fn tx_hash(&self) -> &str {
    self.tx_hash.as_str()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Executed or pending L2 transaction record (`GET /api/v1/tx`, `GET /api/v1/txFromL1TxHash`,
/// and `account_tx` WebSocket updates).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EnrichedTx {
  #[cfg_attr(feature = "serde", serde(default))]
  code: Option<ErrorCode>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  hash: SmolStr,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  tx_type: TxType,
  info: String,
  event_info: String,
  status: TxStatus,
  transaction_index: i64,
  l1_address: SmolStr,
  account_index: AccountIndex,
  nonce: Nonce,
  expire_at: i64,
  block_height: BlockHeight,
  queued_at: i64,
  executed_at: i64,
  sequence_index: i64,
  parent_hash: SmolStr,
  api_key_index: ApiKeyIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  committed_at: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  verified_at: Option<i64>,
}

impl EnrichedTx {
  /// Returns the REST envelope status code (`None` inside WebSocket `account_tx` frames).
  #[inline]
  pub const fn code(&self) -> Option<ErrorCode> {
    self.code
  }

  /// Returns the L2 transaction hash.
  #[inline]
  pub fn hash(&self) -> &str {
    self.hash.as_str()
  }

  /// Returns the transaction type discriminant.
  #[inline]
  pub const fn tx_type(&self) -> TxType {
    self.tx_type
  }

  /// Returns the JSON-encoded transaction info string (`Sig` and `L1Sig` are stripped by the server).
  #[inline]
  pub fn info(&self) -> &str {
    self.info.as_str()
  }

  /// Returns the JSON-encoded execution event info string.
  #[inline]
  pub fn event_info(&self) -> &str {
    self.event_info.as_str()
  }

  /// Returns the transaction execution status (`Failed`, `Pending`, `Executed`, `PendingFinalState`).
  #[inline]
  pub const fn status(&self) -> TxStatus {
    self.status
  }

  /// Returns the index within the block.
  #[inline]
  pub const fn transaction_index(&self) -> i64 {
    self.transaction_index
  }

  /// Returns the owning L1 address string.
  #[inline]
  pub fn l1_address(&self) -> &str {
    self.l1_address.as_str()
  }

  /// Returns the owning account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the transaction nonce (`Nonce::NIL` = `-1` on sequencer internal txs).
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the expiration timestamp in Unix milliseconds.
  #[inline]
  pub const fn expire_at(&self) -> i64 {
    self.expire_at
  }

  /// Returns the L2 block height.
  #[inline]
  pub const fn block_height(&self) -> BlockHeight {
    self.block_height
  }

  /// Returns the queue timestamp in Unix milliseconds.
  #[inline]
  pub const fn queued_at(&self) -> i64 {
    self.queued_at
  }

  /// Returns the execution timestamp in Unix milliseconds.
  #[inline]
  pub const fn executed_at(&self) -> i64 {
    self.executed_at
  }

  /// Returns the global sequencer index.
  #[inline]
  pub const fn sequence_index(&self) -> i64 {
    self.sequence_index
  }

  /// Returns the parent transaction hash, if any.
  #[inline]
  pub fn parent_hash(&self) -> &str {
    self.parent_hash.as_str()
  }

  /// Returns the signing API key index (`ApiKeyIndex::NIL` = `255` on internal txs).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the execution timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }

  /// Returns the L1 commitment timestamp (`0` if uncommitted).
  #[inline]
  pub const fn committed_at(&self) -> Option<i64> {
    self.committed_at
  }

  /// Returns the L1 verification timestamp (`0` if unverified).
  #[inline]
  pub const fn verified_at(&self) -> Option<i64> {
    self.verified_at
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Optional key-value attribute map attached to signed L2 transactions (`L2TxAttributes`).
///
/// Up to 4 non-nil attributes from [`L2TxAttributeType`] (`1..=9`) may be present. Keys serialize as
/// base-10 string integers matching Go's `map[uint8]int64` JSON encoding.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct L2TxAttributes(BTreeMap<u8, i64>);

impl L2TxAttributes {
  /// Creates an empty attribute map.
  #[inline]
  pub const fn new() -> Self {
    Self(BTreeMap::new())
  }

  /// Returns `true` if no attributes are set.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  /// Returns the number of attributes set.
  #[inline]
  pub fn len(&self) -> usize {
    self.0.len()
  }

  /// Inserts or replaces an attribute value.
  #[inline]
  pub fn insert(&mut self, key: L2TxAttributeType, value: i64) -> Option<i64> {
    self.0.insert(key.as_code(), value)
  }

  /// Looks up an attribute value by typed key.
  #[inline]
  pub fn get(&self, key: L2TxAttributeType) -> Option<i64> {
    self.0.get(&key.as_code()).copied()
  }

  /// Returns a read-only view of the raw `(attribute_code, value)` map.
  #[inline]
  pub const fn as_raw(&self) -> &BTreeMap<u8, i64> {
    &self.0
  }
}

/// Signed `L2CreateOrder` (`tx_type = 14`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateOrderTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  market_index: MarketId,
  client_order_index: ClientOrderIndex,
  base_amount: i64,
  price: u32,
  is_ask: u8,
  #[cfg_attr(feature = "serde", serde(rename = "Type"))]
  order_type: u8,
  time_in_force: u8,
  reduce_only: u8,
  trigger_price: u32,
  order_expiry: i64,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl CreateOrderTxInfo {
  /// Returns the account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the API key index.
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the client order index.
  #[inline]
  pub const fn client_order_index(&self) -> ClientOrderIndex {
    self.client_order_index
  }

  /// Returns the integer scaled base amount.
  #[inline]
  pub const fn base_amount(&self) -> i64 {
    self.base_amount
  }

  /// Returns the integer scaled price.
  #[inline]
  pub const fn price(&self) -> u32 {
    self.price
  }

  /// Returns `true` if `is_ask == 1`.
  #[inline]
  pub const fn is_ask(&self) -> bool {
    self.is_ask != 0
  }

  /// Returns the numeric order type code (`0..=6`).
  #[inline]
  pub const fn order_type(&self) -> u8 {
    self.order_type
  }

  /// Returns the numeric time-in-force code (`0..=2`).
  #[inline]
  pub const fn time_in_force(&self) -> u8 {
    self.time_in_force
  }

  /// Returns `true` if `reduce_only == 1`.
  #[inline]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only != 0
  }

  /// Returns the integer scaled trigger price (`0` if unused).
  #[inline]
  pub const fn trigger_price(&self) -> u32 {
    self.trigger_price
  }

  /// Returns the order expiry in Unix milliseconds (`0` for IOC/market).
  #[inline]
  pub const fn order_expiry(&self) -> i64 {
    self.order_expiry
  }

  /// Returns the transaction expiration timestamp in Unix milliseconds.
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the transaction nonce.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the base64-encoded signature string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns optional L2 transaction attributes.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Signed `L2CancelOrder` (`tx_type = 15`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelOrderTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  market_index: MarketId,
  index: OrderIndex,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl CancelOrderTxInfo {
  /// Returns the account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the API key index.
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the order index or client order index to cancel.
  #[inline]
  pub const fn index(&self) -> OrderIndex {
    self.index
  }

  /// Returns the transaction expiration timestamp in Unix milliseconds.
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the transaction nonce.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the base64-encoded signature string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns optional L2 transaction attributes.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Signed `L2CancelAllOrders` (`tx_type = 16`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelAllOrdersTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  time_in_force: CancelAllTimeInForce,
  time: i64,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl CancelAllOrdersTxInfo {
  /// Returns the account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the cancel-all scheduling mode.
  #[inline]
  pub const fn time_in_force(&self) -> CancelAllTimeInForce {
    self.time_in_force
  }

  /// Returns the scheduled cancel timestamp in Unix milliseconds (`0` for immediate/abort).
  #[inline]
  pub const fn time(&self) -> i64 {
    self.time
  }

  /// Returns the transaction nonce.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the `api_key_index` field (`api key index`).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the `expired_at` field (`expired at`).
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the `sig` string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns the `attributes` value.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Signed `L2ModifyOrder` (`tx_type = 17`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ModifyOrderTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  market_index: MarketId,
  index: OrderIndex,
  base_amount: i64,
  price: u32,
  trigger_price: u32,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl ModifyOrderTxInfo {
  /// Returns the market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the target order index.
  #[inline]
  pub const fn index(&self) -> OrderIndex {
    self.index
  }

  /// Returns the new scaled base amount.
  #[inline]
  pub const fn base_amount(&self) -> i64 {
    self.base_amount
  }

  /// Returns the new scaled price.
  #[inline]
  pub const fn price(&self) -> u32 {
    self.price
  }

  /// Returns the new scaled trigger price.
  #[inline]
  pub const fn trigger_price(&self) -> u32 {
    self.trigger_price
  }

  /// Returns the `account_index` field (`account index`).
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the `api_key_index` field (`api key index`).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the `expired_at` field (`expired at`).
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the `nonce` field (`nonce`).
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the `sig` string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns the `attributes` value.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Inner order entry inside [`CreateGroupedOrdersTxInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GroupedOrderLeg {
  market_index: MarketId,
  client_order_index: ClientOrderIndex,
  base_amount: i64,
  price: u32,
  is_ask: u8,
  #[cfg_attr(feature = "serde", serde(rename = "Type"))]
  order_type: u8,
  time_in_force: u8,
  reduce_only: u8,
  trigger_price: u32,
  order_expiry: i64,
}

impl GroupedOrderLeg {
  /// Returns the market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the scaled base amount.
  #[inline]
  pub const fn base_amount(&self) -> i64 {
    self.base_amount
  }

  /// Returns the scaled price.
  #[inline]
  pub const fn price(&self) -> u32 {
    self.price
  }

  /// Returns the `client_order_index` field (`client order index`).
  #[inline]
  pub const fn client_order_index(&self) -> ClientOrderIndex {
    self.client_order_index
  }

  /// Returns `true` if `is_ask` is non-zero.
  #[inline]
  pub const fn is_ask(&self) -> bool {
    self.is_ask != 0
  }

  /// Returns the `order_type` field (`order type`).
  #[inline]
  pub const fn order_type(&self) -> u8 {
    self.order_type
  }

  /// Returns the `time_in_force` field (`time in force`).
  #[inline]
  pub const fn time_in_force(&self) -> u8 {
    self.time_in_force
  }

  /// Returns `true` if `reduce_only` is non-zero.
  #[inline]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only != 0
  }

  /// Returns the `trigger_price` field (`trigger price`).
  #[inline]
  pub const fn trigger_price(&self) -> u32 {
    self.trigger_price
  }

  /// Returns the `order_expiry` field (`order expiry`).
  #[inline]
  pub const fn order_expiry(&self) -> i64 {
    self.order_expiry
  }
}

/// Signed `L2CreateGroupedOrders` (`tx_type = 28`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateGroupedOrdersTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  grouping_type: GroupingType,
  orders: Vec<GroupedOrderLeg>,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl CreateGroupedOrdersTxInfo {
  /// Returns the grouping mode (OTO / OCO / OTOCO).
  #[inline]
  pub const fn grouping_type(&self) -> GroupingType {
    self.grouping_type
  }

  /// Returns the constituent order legs (up to 3).
  #[inline]
  pub fn orders(&self) -> &[GroupedOrderLeg] {
    &self.orders
  }

  /// Returns the `account_index` field (`account index`).
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the `api_key_index` field (`api key index`).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the `expired_at` field (`expired at`).
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the `nonce` field (`nonce`).
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the `sig` string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns the `attributes` value.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Signed `L2UpdateLeverage` (`tx_type = 20`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateLeverageTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  market_index: MarketId,
  initial_margin_fraction: u16,
  margin_mode: MarginMode,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl UpdateLeverageTxInfo {
  /// Returns the target market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the new initial margin fraction in 1/10_000 ticks.
  #[inline]
  pub const fn initial_margin_fraction(&self) -> u16 {
    self.initial_margin_fraction
  }

  /// Returns the target margin mode.
  #[inline]
  pub const fn margin_mode(&self) -> MarginMode {
    self.margin_mode
  }

  /// Returns the `account_index` field (`account index`).
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the `api_key_index` field (`api key index`).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the `expired_at` field (`expired at`).
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the `nonce` field (`nonce`).
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the `sig` string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns the `attributes` value.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Signed `L2UpdateMargin` (`tx_type = 29`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateMarginTxInfo {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  market_index: MarketId,
  #[cfg_attr(feature = "serde", serde(rename = "USDCAmount"))]
  usdc_amount: i64,
  direction: MarginUpdateDirection,
  expired_at: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  sig: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "L2TxAttributes",
      default,
      skip_serializing_if = "L2TxAttributes::is_empty"
    )
  )]
  attributes: L2TxAttributes,
}

impl UpdateMarginTxInfo {
  /// Returns the target market index.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the scaled USDC amount (6 decimals).
  #[inline]
  pub const fn usdc_amount(&self) -> i64 {
    self.usdc_amount
  }

  /// Returns whether margin is being added or removed.
  #[inline]
  pub const fn direction(&self) -> MarginUpdateDirection {
    self.direction
  }

  /// Returns the `account_index` field (`account index`).
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the `api_key_index` field (`api key index`).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the `expired_at` field (`expired at`).
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }

  /// Returns the `nonce` field (`nonce`).
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the `sig` string.
  #[inline]
  pub fn sig(&self) -> &str {
    self.sig.as_str()
  }

  /// Returns the `attributes` value.
  #[inline]
  pub const fn attributes(&self) -> &L2TxAttributes {
    &self.attributes
  }
}

/// Deposit history item (`GET /api/v1/deposit/history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DepositHistoryItem {
  id: SmolStr,
  amount: Decimal,
  timestamp: i64,
  status: DepositStatus,
  l1_tx_hash: SmolStr,
  asset_id: AssetId,
}

impl DepositHistoryItem {
  /// Returns the deposit identifier.
  #[inline]
  pub fn id(&self) -> &str {
    self.id.as_str()
  }

  /// Returns the deposited amount.
  #[inline]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the deposit timestamp.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the deposit status.
  #[inline]
  pub const fn status(&self) -> DepositStatus {
    self.status
  }

  /// Returns the L1 transaction hash.
  #[inline]
  pub fn l1_tx_hash(&self) -> &str {
    self.l1_tx_hash.as_str()
  }

  /// Returns the deposited asset ID.
  #[inline]
  pub const fn asset_id(&self) -> AssetId {
    self.asset_id
  }
}

/// Response envelope returned by `GET /api/v1/deposit/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DepositHistory {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  deposits: Vec<DepositHistoryItem>,
  #[cfg_attr(feature = "serde", serde(default))]
  cursor: SmolStr,
}

impl DepositHistory {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns deposit history entries.
  #[inline]
  pub fn deposits(&self) -> &[DepositHistoryItem] {
    &self.deposits
  }

  /// Returns the pagination cursor.
  #[inline]
  pub fn cursor(&self) -> &str {
    self.cursor.as_str()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Withdrawal history item (`GET /api/v1/withdraw/history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawHistoryItem {
  id: SmolStr,
  amount: Decimal,
  timestamp: i64,
  status: WithdrawStatus,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  withdraw_type: WithdrawType,
  l1_tx_hash: SmolStr,
  l2_tx_hash: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  l1_claim_tx_hash: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  l1_claim_amount: Option<Decimal>,
  asset_id: AssetId,
}

impl WithdrawHistoryItem {
  /// Returns the withdrawal identifier.
  #[inline]
  pub fn id(&self) -> &str {
    self.id.as_str()
  }

  /// Returns the withdrawn amount.
  #[inline]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the withdrawal status.
  #[inline]
  pub const fn status(&self) -> WithdrawStatus {
    self.status
  }

  /// Returns whether this was a `Secure` or `Fast` withdrawal.
  #[inline]
  pub const fn withdraw_type(&self) -> WithdrawType {
    self.withdraw_type
  }

  /// Returns the L2 transaction hash.
  #[inline]
  pub fn l2_tx_hash(&self) -> &str {
    self.l2_tx_hash.as_str()
  }

  /// Returns the asset ID.
  #[inline]
  pub const fn asset_id(&self) -> AssetId {
    self.asset_id
  }

  /// Returns the `timestamp` field (`timestamp`).
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the `l1_tx_hash` string.
  #[inline]
  pub fn l1_tx_hash(&self) -> &str {
    self.l1_tx_hash.as_str()
  }

  /// Returns the `l1_claim_tx_hash` string.
  #[inline]
  pub fn l1_claim_tx_hash(&self) -> &str {
    self.l1_claim_tx_hash.as_str()
  }

  /// Returns the optional `l1_claim_amount` value.
  #[inline]
  pub const fn l1_claim_amount(&self) -> Option<Decimal> {
    self.l1_claim_amount
  }
}

/// Response envelope returned by `GET /api/v1/withdraw/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawHistory {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  withdraws: Vec<WithdrawHistoryItem>,
  #[cfg_attr(feature = "serde", serde(default))]
  cursor: SmolStr,
}

impl WithdrawHistory {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns withdrawal history entries.
  #[inline]
  pub fn withdraws(&self) -> &[WithdrawHistoryItem] {
    &self.withdraws
  }

  /// Returns the pagination cursor.
  #[inline]
  pub fn cursor(&self) -> &str {
    self.cursor.as_str()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Internal transfer / share / staking ledger item (`GET /api/v1/transfer/history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TransferHistoryItem {
  id: SmolStr,
  amount: Decimal,
  timestamp: i64,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: SmolStr,
  from_l1_address: SmolStr,
  to_l1_address: SmolStr,
  from_account_index: AccountIndex,
  to_account_index: AccountIndex,
  tx_hash: SmolStr,
  asset_id: AssetId,
  fee: Decimal,
  from_route: TransferRoute,
  to_route: TransferRoute,
}

impl TransferHistoryItem {
  /// Returns the transfer identifier.
  #[inline]
  pub fn id(&self) -> &str {
    self.id.as_str()
  }

  /// Returns the transfer amount.
  #[inline]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the transfer kind string (for example `"L2TransferInflow"`).
  #[inline]
  pub fn kind(&self) -> &str {
    self.kind.as_str()
  }

  /// Returns the sender account index.
  #[inline]
  pub const fn from_account_index(&self) -> AccountIndex {
    self.from_account_index
  }

  /// Returns the recipient account index.
  #[inline]
  pub const fn to_account_index(&self) -> AccountIndex {
    self.to_account_index
  }

  /// Returns the transfer fee.
  #[inline]
  pub const fn fee(&self) -> Decimal {
    self.fee
  }

  /// Returns the source balance route (`spot` or `perps`).
  #[inline]
  pub const fn from_route(&self) -> TransferRoute {
    self.from_route
  }

  /// Returns the destination balance route (`spot` or `perps`).
  #[inline]
  pub const fn to_route(&self) -> TransferRoute {
    self.to_route
  }

  /// Returns the `timestamp` field (`timestamp`).
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the `from_l1_address` string.
  #[inline]
  pub fn from_l1_address(&self) -> &str {
    self.from_l1_address.as_str()
  }

  /// Returns the `to_l1_address` string.
  #[inline]
  pub fn to_l1_address(&self) -> &str {
    self.to_l1_address.as_str()
  }

  /// Returns the `tx_hash` string.
  #[inline]
  pub fn tx_hash(&self) -> &str {
    self.tx_hash.as_str()
  }

  /// Returns the `asset_id` field (`asset id`).
  #[inline]
  pub const fn asset_id(&self) -> AssetId {
    self.asset_id
  }
}

/// Response envelope returned by `GET /api/v1/transfer/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TransferHistory {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  transfers: Vec<TransferHistoryItem>,
  #[cfg_attr(feature = "serde", serde(default))]
  cursor: SmolStr,
}

impl TransferHistory {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns transfer history entries.
  #[inline]
  pub fn transfers(&self) -> &[TransferHistoryItem] {
    &self.transfers
  }

  /// Returns the pagination cursor.
  #[inline]
  pub fn cursor(&self) -> &str {
    self.cursor.as_str()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Supported L1/L2 bridge network entry (`GET /api/v1/deposit/networks`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BridgeSupportedNetwork {
  name: SmolStr,
  chain_id: SmolStr,
  explorer: SmolStr,
}

impl BridgeSupportedNetwork {
  /// Returns the human-readable chain name (for example `"Arbitrum One"`).
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the decimal chain ID string (for example `"42161"`).
  #[inline]
  pub fn chain_id(&self) -> &str {
    self.chain_id.as_str()
  }

  /// Returns the block explorer base URL.
  #[inline]
  pub fn explorer(&self) -> &str {
    self.explorer.as_str()
  }
}

/// Response envelope returned by `GET /api/v1/deposit/networks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BridgeSupportedNetworks {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  networks: Vec<BridgeSupportedNetwork>,
}

impl BridgeSupportedNetworks {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns supported bridge deposit networks.
  #[inline]
  pub fn networks(&self) -> &[BridgeSupportedNetwork] {
    &self.networks
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Fast-bridge deposit capacity returned by `GET /api/v1/fastbridge/info`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetFastBridgeInfo {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  fast_bridge_limit: Decimal,
}

impl RespGetFastBridgeInfo {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the currently available fast-bridge USDC limit.
  #[inline]
  pub const fn fast_bridge_limit(&self) -> Decimal {
    self.fast_bridge_limit
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Fast-withdrawal capacity returned by `GET /api/v1/fastwithdraw/info`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetFastWithdrawalInfo {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  to_account_index: AccountIndex,
  withdraw_limit: Decimal,
  max_withdrawal_amount: Decimal,
}

impl RespGetFastWithdrawalInfo {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the fast-withdraw liquidity provider account index.
  #[inline]
  pub const fn to_account_index(&self) -> AccountIndex {
    self.to_account_index
  }

  /// Returns the remaining fast-withdraw pool limit.
  #[inline]
  pub const fn withdraw_limit(&self) -> Decimal {
    self.withdraw_limit
  }

  /// Returns the maximum single fast withdrawal amount.
  #[inline]
  pub const fn max_withdrawal_amount(&self) -> Decimal {
    self.max_withdrawal_amount
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}
