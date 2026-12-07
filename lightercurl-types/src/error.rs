//! Error types for parsing, identifier validation, and Lighter API error payloads.

use derive_more::Into;

#[cfg(any(feature = "std", feature = "alloc"))]
use smol_str::SmolStr;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::enums::ErrorCode;

/// Error returned when parsing a [`Decimal`](crate::Decimal) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ParseDecimalError(pub(crate) rust_decimal::Error);

/// Error returned when parsing a Lighter protocol enum from a string or integer fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("invalid `{type_name}` value")]
pub struct ParseEnumError {
  type_name: &'static str,
}

impl ParseEnumError {
  /// Creates a new `ParseEnumError` naming the target enum type.
  #[inline]
  pub const fn new(type_name: &'static str) -> Self {
    Self { type_name }
  }

  /// Returns the Rust type name that failed to parse.
  #[inline]
  pub const fn type_name(&self) -> &'static str {
    self.type_name
  }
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
#[error("Lighter API error {code}: {message}")]
pub struct ApiError {
  code: ErrorCode,
  #[cfg_attr(feature = "serde", serde(default))]
  message: SmolStr,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ApiError {
  /// Creates a new `ApiError` from a numeric error code and message.
  #[inline]
  pub fn new(code: ErrorCode, message: impl Into<SmolStr>) -> Self {
    Self {
      code,
      message: message.into(),
    }
  }

  /// Returns the Lighter numeric error code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the human-readable error message from the server.
  #[inline]
  pub fn message(&self) -> &str {
    self.message.as_str()
  }
}
