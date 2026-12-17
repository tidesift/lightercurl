//! Encoded HTTP bodies and percent-encoded query/form builders.

use core::fmt::Display;
use std::{borrow::Cow, format, string::String, vec::Vec};

use vitrina::View;

/// Serialized HTTP request payload produced by an [`HttpOperation`](super::HttpOperation).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum EncodedBody {
  /// Empty body (used by `GET` operations).
  #[default]
  #[view(skip)]
  Empty,
  /// Static pre-encoded payload bytes (zero heap allocation).
  Static(&'static [u8]),
  /// Dynamically serialized payload bytes.
  Owned(Vec<u8>),
}

impl EncodedBody {
  /// Creates a zero-allocation body from a static UTF-8 slice.
  #[inline]
  pub const fn from_static_str(s: &'static str) -> Self {
    Self::Static(s.as_bytes())
  }

  /// Creates a zero-allocation body from a static byte slice.
  #[inline]
  pub const fn from_static_bytes(bytes: &'static [u8]) -> Self {
    Self::Static(bytes)
  }

  /// Creates an owned body from a byte vector.
  #[inline]
  pub const fn from_vec(bytes: Vec<u8>) -> Self {
    Self::Owned(bytes)
  }

  /// Creates an owned body from a UTF-8 `String`.
  #[inline]
  pub fn from_string(s: String) -> Self {
    Self::Owned(s.into_bytes())
  }

  /// Returns the encoded payload bytes.
  #[inline]
  pub fn as_bytes(&self) -> &[u8] {
    match self {
      Self::Empty => &[],
      Self::Static(bytes) => bytes,
      Self::Owned(bytes) => bytes.as_slice(),
    }
  }

  /// Returns the encoded payload as a UTF-8 string slice.
  #[inline]
  pub fn as_str(&self) -> Result<&str, core::str::Utf8Error> {
    core::str::from_utf8(self.as_bytes())
  }

  /// Returns the payload length in bytes.
  #[inline]
  pub fn len(&self) -> usize {
    self.as_bytes().len()
  }

  /// Returns `true` if the payload is empty.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.as_bytes().is_empty()
  }

  /// Consumes this body into a `Vec<u8>`, cloning only if backed by a static slice.
  #[inline]
  pub fn into_vec(self) -> Vec<u8> {
    match self {
      Self::Empty => Vec::new(),
      Self::Static(bytes) => bytes.to_vec(),
      Self::Owned(bytes) => bytes,
    }
  }

  /// Consumes this body into a `Cow<'static, [u8]>` without allocating.
  #[inline]
  pub fn into_cow(self) -> Cow<'static, [u8]> {
    match self {
      Self::Empty => Cow::Borrowed(&[]),
      Self::Static(bytes) => Cow::Borrowed(bytes),
      Self::Owned(bytes) => Cow::Owned(bytes),
    }
  }
}

impl AsRef<[u8]> for EncodedBody {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    self.as_bytes()
  }
}

impl core::ops::Deref for EncodedBody {
  type Target = [u8];

  #[inline]
  fn deref(&self) -> &Self::Target {
    self.as_bytes()
  }
}

impl From<&'static [u8]> for EncodedBody {
  #[inline]
  fn from(bytes: &'static [u8]) -> Self {
    Self::Static(bytes)
  }
}

impl From<&'static str> for EncodedBody {
  #[inline]
  fn from(s: &'static str) -> Self {
    Self::from_static_str(s)
  }
}

impl From<Vec<u8>> for EncodedBody {
  #[inline]
  fn from(bytes: Vec<u8>) -> Self {
    Self::Owned(bytes)
  }
}

impl From<String> for EncodedBody {
  #[inline]
  fn from(s: String) -> Self {
    Self::from_string(s)
  }
}

/// Percent-encodes `input` into `out` using RFC 3986 unreserved characters
/// (`A-Z`, `a-z`, `0-9`, `-`, `.`, `_`, `~`).
pub(crate) fn percent_encode_into(out: &mut String, input: &str) {
  const HEX: &[u8; 16] = b"0123456789ABCDEF";
  for &byte in input.as_bytes() {
    if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
      out.push(byte as char);
    } else {
      out.push('%');
      out.push(HEX[(byte >> 4) as usize] as char);
      out.push(HEX[(byte & 0x0f) as usize] as char);
    }
  }
}

/// Deterministic builder for URL paths with percent-encoded query strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryBuilder {
  buf: String,
  has_query: bool,
}

impl QueryBuilder {
  /// Starts a query builder with the given base `path` (for example `"/api/v1/candles"`).
  #[inline]
  pub fn new(path: &str) -> Self {
    let has_query = path.contains('?');
    Self {
      buf: String::from(path),
      has_query,
    }
  }

  /// Appends a single `key=value` query pair, percent-encoding both key and value.
  pub fn push_str(&mut self, key: &str, value: &str) -> &mut Self {
    self.buf.push(if self.has_query { '&' } else { '?' });
    self.has_query = true;
    percent_encode_into(&mut self.buf, key);
    self.buf.push('=');
    percent_encode_into(&mut self.buf, value);
    self
  }

  /// Appends a query pair formatted via [`Display`].
  #[inline]
  pub fn push_display(&mut self, key: &str, value: impl Display) -> &mut Self {
    let rendered = format!("{value}");
    self.push_str(key, rendered.as_str())
  }

  /// Appends a boolean query pair (`"true"` or `"false"`).
  #[inline]
  pub fn push_bool(&mut self, key: &str, value: bool) -> &mut Self {
    self.push_str(key, if value { "true" } else { "false" })
  }

  /// Appends an optional string query pair when `Some`.
  #[inline]
  pub fn push_opt_str(&mut self, key: &str, value: Option<&str>) -> &mut Self {
    if let Some(v) = value {
      self.push_str(key, v);
    }
    self
  }

  /// Appends an optional [`Display`] query pair when `Some`.
  #[inline]
  pub fn push_opt_display(&mut self, key: &str, value: Option<impl Display>) -> &mut Self {
    if let Some(v) = value {
      self.push_display(key, v);
    }
    self
  }

  /// Finishes and returns the assembled `path?query` string.
  #[inline]
  pub fn finish(self) -> String {
    self.buf
  }
}

/// Deterministic `application/x-www-form-urlencoded` body builder (used by Lighter `sendTx` /
/// `sendTxBatch`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormBuilder {
  buf: String,
}

impl FormBuilder {
  /// Creates an empty form body builder.
  #[inline]
  pub const fn new() -> Self {
    Self { buf: String::new() }
  }

  /// Appends a percent-encoded `key=value` field.
  pub fn push_str(&mut self, key: &str, value: &str) -> &mut Self {
    if !self.buf.is_empty() {
      self.buf.push('&');
    }
    percent_encode_into(&mut self.buf, key);
    self.buf.push('=');
    percent_encode_into(&mut self.buf, value);
    self
  }

  /// Appends a form field formatted via [`Display`].
  #[inline]
  pub fn push_display(&mut self, key: &str, value: impl Display) -> &mut Self {
    let rendered = format!("{value}");
    self.push_str(key, rendered.as_str())
  }

  /// Appends a boolean form field (`"true"` or `"false"`).
  #[inline]
  pub fn push_bool(&mut self, key: &str, value: bool) -> &mut Self {
    self.push_str(key, if value { "true" } else { "false" })
  }

  /// Finishes and returns an [`EncodedBody::Owned`].
  #[inline]
  pub fn finish(self) -> EncodedBody {
    EncodedBody::from_string(self.buf)
  }
}
