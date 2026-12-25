//! Error types for parsing, identifier validation, and Lighter API error payloads.

use derive_more::Into;
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{Utf8Bytes, enums::ErrorCode};

/// Error returned when parsing a [`Decimal`](crate::Decimal) fails.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct ParseDecimalError(pub(crate) rust_decimal::Error);

/// Error returned when parsing a Lighter protocol enum from a string or integer fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("invalid `{type_name}` value")]
pub struct ParseEnumError {
  /// The Rust type name that failed to parse.
  type_name: &'static str,
}

/// Error returned when an [`ApiKeyIndex`](crate::ids::ApiKeyIndex) is outside `0..=254`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("API key index {0} is outside the valid range 0..=254")]
pub struct InvalidApiKeyIndexError(pub(crate) u8);

/// Error returned when an [`AccountIndex`](crate::ids::AccountIndex) is outside `0..=281474976710654`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("account index {0} is outside the valid range 0..=281474976710654")]
pub struct InvalidAccountIndexError(pub(crate) i64);

/// Error returned when a [`MarketId`](crate::ids::MarketId) is negative, `255` (nil), or exceeds `2^48 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("market ID {0} is invalid (must be in 0..=(2^48 - 1) and not 255)")]
pub struct InvalidMarketIdError(pub(crate) i64);

/// Error returned when an [`AssetId`](crate::ids::AssetId) is outside `1..=62`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("asset ID {0} is outside the valid range 1..=62")]
pub struct InvalidAssetIdError(pub(crate) u16);

/// Error returned when a [`Nonce`](crate::ids::Nonce) is negative or exceeds `2^48 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("nonce {0} is outside the valid range 0..=(2^48 - 1)")]
pub struct InvalidNonceError(pub(crate) i64);

/// Error returned when a transaction timestamp is negative or exceeds `2^48 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("timestamp {0} is outside the valid range 0..=(2^48 - 1)")]
pub struct InvalidTimestampError(pub(crate) i64);

/// Error returned when a scaled order price is `0`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("order price must be non-zero")]
pub struct InvalidOrderPriceError;

/// Error returned when a scaled order base amount is negative or exceeds `2^48 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("order base amount {0} is outside the valid range 0..=(2^48 - 1)")]
pub struct InvalidBaseAmountError(pub(crate) i64);

/// Error returned when a scaled L2 transfer amount is outside `1..=(2^60 - 1)`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("transfer amount {0} is outside the valid range 1..=(2^60 - 1)")]
pub struct InvalidTransferAmountError(pub(crate) i64);

/// Error returned when a scaled L2 withdrawal amount exceeds `2^60 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("withdrawal amount {0} exceeds the maximum 2^60 - 1")]
pub struct InvalidWithdrawalAmountError(pub(crate) u64);

/// Application-level error payload returned by Lighter REST or WebSocket endpoints.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
#[error("Lighter API error {code}: {message}")]
pub struct ApiError {
  /// The Lighter numeric error code.
  code: ErrorCode,
  /// The human-readable error message from the server.
  #[view(new(into), get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  message: Utf8Bytes,
}
