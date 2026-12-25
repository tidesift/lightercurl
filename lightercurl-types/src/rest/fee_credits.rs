use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Utf8Bytes,
  enums::{ErrorCode, LeaseStatus},
  ids::AccountIndex,
};

/// Available LIT lease duration and annual rate tier inside [`RespGetLeaseOptions`].
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LeaseOptionEntry {
  /// Lease duration in days.
  duration_days: i32,
  /// Annualized lease rate percentage (for example `25.0` for 25%).
  annual_rate: f64,
}

/// Response envelope returned by `GET /api/v1/leaseOptions`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetLeaseOptions {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Available lease duration/rate tiers, sorted by duration descending.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  options: Vec<LeaseOptionEntry>,
  /// Account index that receives the leasing fee.
  lit_incentives_account_index: AccountIndex,
}

/// Single LIT lease entry returned inside [`RespGetLeases`] (`GET /api/v1/leases`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LeaseEntry {
  /// Unique lease identifier.
  id: i64,
  /// Master account index holding the lease.
  master_account_index: AccountIndex,
  /// Leased LIT amount in raw units (`1 LIT = 100_000_000`).
  #[cfg_attr(feature = "serde", serde(default))]
  lease_amount: i64,
  /// Fee paid in raw units.
  #[cfg_attr(feature = "serde", serde(default))]
  fee_amount: i64,
  /// Lease start timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  start: i64,
  /// Lease end timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  end: i64,
  /// Current lease lifecycle status.
  status: LeaseStatus,
  /// Cancellation error message, if the lease was canceled.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  error: Option<Utf8Bytes>,
}

/// Paginated response envelope returned by `GET /api/v1/leases`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetLeases {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Lease entries, most recent first.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  leases: Vec<LeaseEntry>,
  /// Opaque pagination cursor for the next page, if more entries exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}
