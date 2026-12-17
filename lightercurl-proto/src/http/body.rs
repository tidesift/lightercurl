//! Encoded HTTP bodies and percent-encoded query/form builders backed by `tidecurl_utils`.

use core::fmt::Display;
use std::string::String;

pub use tidecurl_utils::EncodedBody;

/// Deterministic builder for URL paths with percent-encoded query strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryBuilder {
  path: String,
  inner: tidecurl_utils::QueryBuilder,
}

impl QueryBuilder {
  /// Starts a query builder with the given base `path` (for example `"/api/v1/candles"`).
  #[inline]
  pub fn new(path: &str) -> Self {
    Self {
      path: String::from(path),
      inner: tidecurl_utils::QueryBuilder::new(),
    }
  }

  /// Appends a single `key=value` query pair, percent-encoding both key and value.
  #[inline]
  pub fn push_str(&mut self, key: &str, value: &str) -> &mut Self {
    self.inner.push_str(key, value);
    self
  }

  /// Appends a query pair formatted via [`Display`].
  #[inline]
  pub fn push_display(&mut self, key: &str, value: impl Display) -> &mut Self {
    self.inner.push_display(key, value);
    self
  }

  /// Appends a boolean query pair (`"true"` or `"false"`).
  #[inline]
  pub fn push_bool(&mut self, key: &str, value: bool) -> &mut Self {
    self.inner.push_bool(key, value);
    self
  }

  /// Appends an optional string query pair when `Some`.
  #[inline]
  pub fn push_opt_str(&mut self, key: &str, value: Option<&str>) -> &mut Self {
    if let Some(v) = value {
      self.inner.push_str(key, v);
    }
    self
  }

  /// Appends an optional [`Display`] query pair when `Some`.
  #[inline]
  pub fn push_opt_display(&mut self, key: &str, value: Option<impl Display>) -> &mut Self {
    if let Some(v) = value {
      self.inner.push_display(key, v);
    }
    self
  }

  /// Finishes and returns the assembled `path?query` string.
  #[inline]
  pub fn finish(self) -> String {
    self.inner.finish(self.path.as_str())
  }
}

/// Deterministic `application/x-www-form-urlencoded` body builder (used by Lighter `sendTx` /
/// `sendTxBatch`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormBuilder {
  inner: tidecurl_utils::QueryBuilder,
}

impl FormBuilder {
  /// Creates an empty form body builder.
  #[inline]
  pub const fn new() -> Self {
    Self {
      inner: tidecurl_utils::QueryBuilder::new(),
    }
  }

  /// Appends a percent-encoded `key=value` field.
  #[inline]
  pub fn push_str(&mut self, key: &str, value: &str) -> &mut Self {
    self.inner.push_str(key, value);
    self
  }

  /// Appends a form field formatted via [`Display`].
  #[inline]
  pub fn push_display(&mut self, key: &str, value: impl Display) -> &mut Self {
    self.inner.push_display(key, value);
    self
  }

  /// Appends a boolean form field (`"true"` or `"false"`).
  #[inline]
  pub fn push_bool(&mut self, key: &str, value: bool) -> &mut Self {
    self.inner.push_bool(key, value);
    self
  }

  /// Finishes and returns an [`EncodedBody::FormUrlEncoded`].
  #[inline]
  pub fn finish(self) -> EncodedBody {
    EncodedBody::FormUrlEncoded(self.inner.into_query().into_bytes())
  }
}
