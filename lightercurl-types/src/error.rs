//! Error types for parsing, identifier validation, and Lighter API error payloads.

use derive_more::Into;
#[cfg(any(feature = "std", feature = "alloc"))]
use smol_str::SmolStr;
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::enums::ErrorCode;

/// Error returned when parsing a [`Decimal`](crate::Decimal) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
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

/// Error returned when a [`Nonce`](crate::ids::Nonce) is negative or exceeds `2^48 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("nonce {0} is outside the valid range 0..=(2^48 - 1)")]
pub struct InvalidNonceError(pub(crate) i64);

/// Error returned when a scaled order price is `0`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("order price must be non-zero")]
pub struct InvalidOrderPriceError;

/// Error returned when a scaled order base amount is negative or exceeds `2^48 - 1`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, Into)]
#[error("order base amount {0} is outside the valid range 0..=(2^48 - 1)")]
pub struct InvalidBaseAmountError(pub(crate) i64);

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
  message: SmolStr,
}
