use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{ErrorCode, RfqDirection, RfqResponseStatus, RfqStatus},
  ids::{AccountIndex, MarketId},
};

/// Optional taker-supplied pricing hints attached to an RFQ (`metadata` on [`RfqEntry`] and
/// `POST /api/v1/rfq/create`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RfqMetadata {
  /// Estimated execution price requested by the taker.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  requested_est_price: Option<Decimal>,
  /// Maximum acceptable slippage requested by the taker.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  requested_max_slippage: Option<Decimal>,
  /// Slippage hint reported by the taker.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  requested_slippage: Option<Decimal>,
  /// Worst acceptable execution price.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  worst_price: Option<Decimal>,
  /// Reference mark price at RFQ submission time.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  mark_price: Option<Decimal>,
  /// Estimated fill fraction requested by the taker.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  requested_est_fill_fraction: Option<Decimal>,
}

impl RfqMetadata {
  /// Constructs an empty [`RfqMetadata`] with all optional pricing hints unset.
  #[inline]
  pub const fn new() -> Self {
    Self {
      requested_est_price: None,
      requested_max_slippage: None,
      requested_slippage: None,
      worst_price: None,
      mark_price: None,
      requested_est_fill_fraction: None,
    }
  }
}

/// Market-maker response record nested inside [`RfqEntry`] and [`RespRfq`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RfqResponseEntry {
  /// Responding market maker's account index.
  account_index: AccountIndex,
  /// Maker response status (`acknowledged`, `liquidity_provided`, or `not_interested`).
  status: RfqResponseStatus,
  /// Timestamp when the maker first responded.
  responded_at: i64,
  /// Timestamp when the maker response was last updated.
  updated_at: i64,
}

/// Single RFQ record returned inside [`RespListRfqs`] (`GET /api/v1/rfq/list`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RfqEntry {
  /// Unique RFQ identifier.
  id: i64,
  /// Requesting account index.
  account_index: AccountIndex,
  /// Target market identifier (`market_id` in market metadata).
  market_index: MarketId,
  /// RFQ trade direction (`Hidden` = `-1`, `Sell` = `0`, `Buy` = `1`).
  direction: RfqDirection,
  /// Requested base asset amount (`None` when omitted or empty string `""`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  base_amount: Option<Decimal>,
  /// Requested quote asset notional (`None` when omitted or empty string `""`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  quote_amount: Option<Decimal>,
  /// Current RFQ lifecycle status (`opened`, `order_created`, or `closed`).
  status: RfqStatus,
  /// Optional taker-supplied pricing metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<RfqMetadata>,
  /// Market-maker responses received for this RFQ.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  responses: Vec<RfqResponseEntry>,
  /// RFQ creation timestamp.
  created_at: i64,
  /// RFQ last-update timestamp.
  updated_at: i64,
}

/// Single-RFQ response envelope returned by `POST /api/v1/rfq/create`, `GET /api/v1/rfq/get`,
/// `POST /api/v1/rfq/respond`, and `POST /api/v1/rfq/update`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespRfq {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Unique RFQ identifier.
  id: i64,
  /// Requesting account index.
  account_index: AccountIndex,
  /// Target market identifier (`market_id` in market metadata).
  market_index: MarketId,
  /// RFQ trade direction (`Hidden` = `-1`, `Sell` = `0`, `Buy` = `1`).
  direction: RfqDirection,
  /// Requested base asset amount (`None` when omitted or empty string `""`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  base_amount: Option<Decimal>,
  /// Requested quote asset notional (`None` when omitted or empty string `""`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_decimal"
    )
  )]
  quote_amount: Option<Decimal>,
  /// Current RFQ lifecycle status (`opened`, `order_created`, or `closed`).
  status: RfqStatus,
  /// Optional taker-supplied pricing metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<RfqMetadata>,
  /// Market-maker responses received for this RFQ.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  responses: Vec<RfqResponseEntry>,
  /// RFQ creation timestamp.
  created_at: i64,
  /// RFQ last-update timestamp.
  updated_at: i64,
}

/// Response envelope returned by `POST /api/v1/rfq/create`.
pub type RespCreateRfq = RespRfq;

/// Response envelope returned by `GET /api/v1/rfq/get`.
pub type RespGetRfq = RespRfq;

/// Response envelope returned by `POST /api/v1/rfq/respond`.
pub type RespRespondToRfq = RespRfq;

/// Response envelope returned by `POST /api/v1/rfq/update`.
pub type RespUpdateRfq = RespRfq;

/// Paginated response envelope returned by `GET /api/v1/rfq/list`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespListRfqs {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Matching RFQ records.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  rfqs: Vec<RfqEntry>,
  /// Opaque pagination cursor for the next page, if more RFQs exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}
