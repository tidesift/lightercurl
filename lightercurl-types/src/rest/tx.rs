use std::{collections::BTreeMap, string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{
    BridgeDepositStatus, BridgeDepositStep, CancelAllTimeInForce, DepositStatus, ErrorCode,
    GroupingType, L2TxAttributeType, MarginMode, MarginUpdateDirection, TransferRoute, TxStatus,
    TxType, WithdrawStatus, WithdrawType,
  },
  ids::{
    AccountIndex, ApiKeyIndex, AssetId, BlockHeight, ClientOrderIndex, MarketId, Nonce, OrderIndex,
  },
};

/// Request body fields for `POST /api/v1/sendTx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReqSendTx {
  /// The transaction type.
  tx_type: TxType,
  /// The JSON-encoded signed transaction payload.
  #[view(new(into))]
  tx_info: String,
  /// The optional price-protection flag.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_protection: Option<bool>,
}

/// Request body fields for `POST /api/v1/sendTxBatch` (up to 50 transactions).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReqSendTxBatch {
  /// The JSON-encoded transaction types array string.
  #[view(new(into))]
  tx_types: String,
  /// The JSON-encoded transaction infos array string.
  #[view(new(into))]
  tx_infos: String,
}

/// Sequencer acceptance response returned by `POST /api/v1/sendTx`.
///
/// A `code == 200` response indicates acceptance into the sequencer pool, not final execution.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespSendTx {
  /// The response status code (`200` on acceptance).
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The L2 transaction hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
  /// The predicted execution timestamp in Unix milliseconds.
  predicted_execution_time_ms: i64,
  /// Remaining volume quota, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_remaining: Option<i64>,
  /// Remaining `sendTx` quota in the current window, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  remaining_send_tx: Option<i64>,
}

/// Sequencer acceptance response returned by `POST /api/v1/sendTxBatch`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespSendTxBatch {
  /// The response status code (`200` on acceptance).
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The L2 transaction hashes in batch submission order.
  tx_hash: Vec<Utf8Bytes>,
  /// The predicted execution timestamp in Unix milliseconds.
  predicted_execution_time_ms: i64,
  /// Remaining volume quota, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_remaining: Option<i64>,
  /// Remaining `sendTx` quota in the current window, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  remaining_send_tx: Option<i64>,
}

/// Transaction hash response envelope (`code`, optional `message`, and `tx_hash`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TxHash {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The transaction hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
}

/// Fast-withdrawal submission response returned by `POST /api/v1/fastwithdraw`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespFastWithdraw {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The L2 transaction hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
  /// The predicted execution timestamp in Unix milliseconds, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  predicted_execution_time_ms: Option<i64>,
}

/// Executed or pending L2 transaction record (`GET /api/v1/tx`, `GET /api/v1/txFromL1TxHash`,
/// and `account_tx` WebSocket updates).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EnrichedTx {
  /// The REST envelope status code (`None` inside WebSocket `account_tx` frames).
  #[cfg_attr(feature = "serde", serde(default))]
  code: Option<ErrorCode>,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The L2 transaction hash.
  #[view(get(const = false))]
  hash: Utf8Bytes,
  /// The transaction type discriminant.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  tx_type: TxType,
  /// The JSON-encoded transaction info string (`Sig` and `L1Sig` are stripped by the server).
  info: String,
  /// The JSON-encoded execution event info string.
  event_info: String,
  /// The transaction execution status (`Failed`, `Pending`, `Executed`, `PendingFinalState`).
  status: TxStatus,
  /// The index within the block.
  transaction_index: i64,
  /// The owning L1 address string.
  #[view(get(const = false))]
  l1_address: Utf8Bytes,
  /// The owning account index.
  account_index: AccountIndex,
  /// The transaction nonce (`Nonce::NIL` = `-1` on sequencer internal txs).
  nonce: Nonce,
  /// The expiration timestamp in Unix milliseconds.
  expire_at: i64,
  /// The L2 block height.
  block_height: BlockHeight,
  /// The queue timestamp in Unix milliseconds.
  queued_at: i64,
  /// The execution timestamp in Unix milliseconds.
  executed_at: i64,
  /// The global sequencer index.
  sequence_index: i64,
  /// The parent transaction hash, if any.
  #[view(get(const = false))]
  parent_hash: Utf8Bytes,
  /// The signing API key index (`ApiKeyIndex::NIL` = `255` on internal txs).
  api_key_index: ApiKeyIndex,
  /// The execution timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  /// The L1 commitment timestamp (`0` if uncommitted).
  #[cfg_attr(feature = "serde", serde(default))]
  committed_at: Option<i64>,
  /// The L1 verification timestamp (`0` if unverified).
  #[cfg_attr(feature = "serde", serde(default))]
  verified_at: Option<i64>,
}

/// Account transaction list returned by `GET /api/v1/accountTxs`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountTxs {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Account transactions in ascending sequence order.
  txs: Vec<EnrichedTx>,
}

/// Optional key-value attribute map attached to signed L2 transactions (`L2TxAttributes`).
///
/// Up to 4 non-nil attributes from [`L2TxAttributeType`] (`1..=9`) may be present. Keys serialize as
/// base-10 string integers matching Go's `map[uint8]int64` JSON encoding. Deserialization treats
/// JSON `null`, `{}`, and an omitted key identically as an empty attribute map.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(skip)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct L2TxAttributes(BTreeMap<u8, i64>);

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for L2TxAttributes {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    Ok(Self(
      Option::<BTreeMap<u8, i64>>::deserialize(deserializer)?.unwrap_or_default(),
    ))
  }
}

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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateOrderTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The market index.
  market_index: MarketId,
  /// The client order index.
  client_order_index: ClientOrderIndex,
  /// The integer scaled base amount.
  base_amount: i64,
  /// The integer scaled price.
  price: u32,
  #[view(skip)]
  is_ask: u8,
  /// The numeric order type code (`0..=6`).
  #[cfg_attr(feature = "serde", serde(rename = "Type"))]
  order_type: u8,
  /// The numeric time-in-force code (`0..=2`).
  time_in_force: u8,
  #[view(skip)]
  reduce_only: u8,
  /// The integer scaled trigger price (`0` if unused).
  trigger_price: u32,
  /// The order expiry in Unix milliseconds (`0` for IOC/market).
  order_expiry: i64,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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
  /// Returns `true` if `is_ask == 1`.
  #[inline]
  pub const fn is_ask(&self) -> bool {
    self.is_ask != 0
  }

  /// Returns `true` if `reduce_only == 1`.
  #[inline]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only != 0
  }
}

/// Signed `L2CancelOrder` (`tx_type = 15`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelOrderTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The market index.
  market_index: MarketId,
  /// The order index or client order index to cancel.
  index: OrderIndex,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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

/// Signed `L2CancelAllOrders` (`tx_type = 16`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelAllOrdersTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The cancel-all scheduling mode.
  time_in_force: CancelAllTimeInForce,
  /// The scheduled cancel timestamp in Unix milliseconds (`0` for immediate/abort).
  time: i64,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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

/// Signed `L2ModifyOrder` (`tx_type = 17`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ModifyOrderTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The market index.
  market_index: MarketId,
  /// The target order index.
  index: OrderIndex,
  /// The new scaled base amount.
  base_amount: i64,
  /// The new scaled price.
  price: u32,
  /// The new scaled trigger price.
  trigger_price: u32,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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

/// Inner order entry inside [`CreateGroupedOrdersTxInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GroupedOrderLeg {
  /// The market index.
  market_index: MarketId,
  /// The client order index.
  client_order_index: ClientOrderIndex,
  /// The scaled base amount.
  base_amount: i64,
  /// The scaled price.
  price: u32,
  #[view(skip)]
  is_ask: u8,
  /// The numeric order type code.
  #[cfg_attr(feature = "serde", serde(rename = "Type"))]
  order_type: u8,
  /// The numeric time-in-force code.
  time_in_force: u8,
  #[view(skip)]
  reduce_only: u8,
  /// The scaled trigger price.
  trigger_price: u32,
  /// The order expiry in Unix milliseconds.
  order_expiry: i64,
}

impl GroupedOrderLeg {
  /// Returns `true` if `is_ask` is non-zero.
  #[inline]
  pub const fn is_ask(&self) -> bool {
    self.is_ask != 0
  }

  /// Returns `true` if `reduce_only` is non-zero.
  #[inline]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only != 0
  }
}

/// Signed `L2CreateGroupedOrders` (`tx_type = 28`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateGroupedOrdersTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The grouping mode (OTO / OCO / OTOCO).
  grouping_type: GroupingType,
  /// The constituent order legs (up to 3).
  orders: Vec<GroupedOrderLeg>,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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

/// Signed `L2UpdateLeverage` (`tx_type = 20`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateLeverageTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The target market index.
  market_index: MarketId,
  /// The new initial margin fraction in 1/10_000 ticks.
  initial_margin_fraction: u16,
  /// The target margin mode.
  margin_mode: MarginMode,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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

/// Signed `L2UpdateMargin` (`tx_type = 29`) JSON wire payload (`tx_info`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateMarginTxInfo {
  /// The account index.
  account_index: AccountIndex,
  /// The API key index.
  api_key_index: ApiKeyIndex,
  /// The target market index.
  market_index: MarketId,
  /// The scaled USDC amount (6 decimals).
  #[cfg_attr(feature = "serde", serde(rename = "USDCAmount"))]
  usdc_amount: i64,
  /// Whether margin is being added or removed.
  direction: MarginUpdateDirection,
  /// The transaction expiration timestamp in Unix milliseconds.
  expired_at: i64,
  /// The transaction nonce.
  nonce: Nonce,
  /// The base64-encoded signature string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  sig: Utf8Bytes,
  /// Optional L2 transaction attributes.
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

/// Deposit history item (`GET /api/v1/deposit/history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DepositHistoryItem {
  /// The deposit identifier.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// The deposited amount.
  amount: Decimal,
  /// The deposit timestamp.
  timestamp: i64,
  /// The deposit status.
  status: DepositStatus,
  /// The L1 transaction hash.
  #[view(get(const = false))]
  l1_tx_hash: Utf8Bytes,
  /// The deposited asset ID.
  asset_id: AssetId,
}

/// Response envelope returned by `GET /api/v1/deposit/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DepositHistory {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Deposit history entries.
  deposits: Vec<DepositHistoryItem>,
  /// The pagination cursor.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  cursor: Utf8Bytes,
}

/// Withdrawal history item (`GET /api/v1/withdraw/history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawHistoryItem {
  /// The withdrawal identifier.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// The withdrawn amount.
  amount: Decimal,
  /// The withdrawal timestamp.
  timestamp: i64,
  /// The withdrawal status.
  status: WithdrawStatus,
  /// Whether this was a `Secure` or `Fast` withdrawal.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  withdraw_type: WithdrawType,
  /// The L1 transaction hash.
  #[view(get(const = false))]
  l1_tx_hash: Utf8Bytes,
  /// The L2 transaction hash.
  #[view(get(const = false))]
  l2_tx_hash: Utf8Bytes,
  /// The L1 claim transaction hash, if claimed.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  l1_claim_tx_hash: Utf8Bytes,
  /// The claimed L1 amount, if non-empty.
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  l1_claim_amount: Option<Decimal>,
  /// The asset ID.
  asset_id: AssetId,
}

/// Response envelope returned by `GET /api/v1/withdraw/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawHistory {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Withdrawal history entries.
  withdraws: Vec<WithdrawHistoryItem>,
  /// The pagination cursor.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  cursor: Utf8Bytes,
}

/// Internal transfer / share / staking ledger item (`GET /api/v1/transfer/history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TransferHistoryItem {
  /// The transfer identifier.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// The transfer amount.
  amount: Decimal,
  /// The transfer timestamp.
  timestamp: i64,
  /// The transfer kind string (for example `"L2TransferInflow"`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: Utf8Bytes,
  /// The sender L1 address string.
  #[view(get(const = false))]
  from_l1_address: Utf8Bytes,
  /// The recipient L1 address string.
  #[view(get(const = false))]
  to_l1_address: Utf8Bytes,
  /// The sender account index.
  from_account_index: AccountIndex,
  /// The recipient account index.
  to_account_index: AccountIndex,
  /// The L2 transaction hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
  /// The transferred asset ID.
  asset_id: AssetId,
  /// The transfer fee.
  fee: Decimal,
  /// The source balance route (`spot` or `perps`).
  from_route: TransferRoute,
  /// The destination balance route (`spot` or `perps`).
  to_route: TransferRoute,
}

/// Response envelope returned by `GET /api/v1/transfer/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TransferHistory {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Transfer history entries.
  transfers: Vec<TransferHistoryItem>,
  /// The pagination cursor.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  cursor: Utf8Bytes,
}

/// Supported L1/L2 bridge network entry (`GET /api/v1/deposit/networks`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BridgeSupportedNetwork {
  /// The human-readable chain name (for example `"Arbitrum One"`).
  name: Utf8Bytes,
  /// The decimal chain ID string (for example `"42161"`).
  chain_id: Utf8Bytes,
  /// The block explorer base URL.
  explorer: Utf8Bytes,
}

/// Response envelope returned by `GET /api/v1/deposit/networks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BridgeSupportedNetworks {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Supported bridge deposit networks.
  networks: Vec<BridgeSupportedNetwork>,
}

/// Fast-bridge deposit capacity returned by `GET /api/v1/fastbridge/info`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetFastBridgeInfo {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The currently available fast-bridge USDC limit.
  fast_bridge_limit: Decimal,
}

/// Fast-withdrawal capacity returned by `GET /api/v1/fastwithdraw/info`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetFastWithdrawalInfo {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The fast-withdraw liquidity provider account index.
  to_account_index: AccountIndex,
  /// The remaining fast-withdraw pool limit.
  withdraw_limit: Decimal,
  /// The maximum single fast withdrawal amount.
  max_withdrawal_amount: Decimal,
}

/// CCTP bridge intent address response returned by `POST /api/v1/createIntentAddress`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateIntentAddressResp {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The generated CCTP bridge intent address on the source chain.
  #[view(get(by = copy))]
  intent_address: Address,
}

/// Latest CCTP bridge deposit status returned by `GET /api/v1/deposit/latest`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Deposit {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Source-chain display name (as returned by `GET /api/v1/deposit/networks`).
  #[view(get(const = false))]
  source: Utf8Bytes,
  /// Source-chain decimal chain ID string.
  #[view(get(const = false))]
  source_chain_id: Utf8Bytes,
  /// Fast-bridge transaction hash (empty when unused).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  fast_bridge_tx_hash: Utf8Bytes,
  /// Batch claim transaction hash (empty until claimed).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  batch_claim_tx_hash: Utf8Bytes,
  /// CCTP burn transaction hash on the source chain (empty before burn).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  cctp_burn_tx_hash: Utf8Bytes,
  /// Deposit amount.
  amount: Decimal,
  /// Bridge intent address.
  #[view(get(by = copy))]
  intent_address: Address,
  /// Bridge deposit progress status (`pending` or `completed`).
  status: BridgeDepositStatus,
  /// Current CCTP / fast-bridge step (`0`..=`9`, excluding `3`).
  step: BridgeDepositStep,
  /// Human-readable status description.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  /// Deposit creation timestamp in Unix seconds.
  created_at: i64,
  /// Last status update timestamp in Unix seconds.
  updated_at: i64,
  /// Whether this deposit originated from an external wallet address.
  #[cfg_attr(feature = "serde", serde(default))]
  is_external_deposit: bool,
  /// Whether the next bridge deposit is eligible for fast-bridge execution.
  #[cfg_attr(feature = "serde", serde(default))]
  is_next_bridge_fast: bool,
}
