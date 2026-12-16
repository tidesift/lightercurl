//! Protocol encoding, response decoding, and endpoint validation errors.

#[cfg(any(feature = "std", feature = "alloc"))]
use core::fmt;
#[cfg(any(feature = "std", feature = "alloc"))]
use std::vec::Vec;

#[cfg(any(feature = "std", feature = "alloc"))]
use lightercurl_types::{Utf8Bytes, error::ApiError};
use vitrina::View;

/// Error returned while serializing or deserializing JSON payloads.
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum JsonError {
  /// Error reported by `serde_json`.
  #[error(transparent)]
  Serde(#[from] serde_json::Error),
}

/// Error returned while encoding a Lighter protocol request payload.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum EncodeError {
  /// JSON serialization failed.
  #[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  #[view(
    is(attrs(cfg_attr(
      docsrs,
      doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
    ))),
    unwrap(attrs(cfg_attr(
      docsrs,
      doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
    ))),
    try_unwrap(attrs(cfg_attr(
      docsrs,
      doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
    )))
  )]
  #[error("failed to serialize request body: {0}")]
  Json(#[from] JsonError),

  /// Request parameters violated a protocol invariant before encoding.
  #[error("invalid request: {0}")]
  InvalidInput(&'static str),

  /// An authenticated operation was encoded without a required auth token.
  #[error("missing required authentication token")]
  MissingAuth,
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl From<serde_json::Error> for EncodeError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    Self::Json(JsonError::Serde(err))
  }
}

/// Non-success HTTP status code and raw response body payload for `DecodeError::HttpStatus`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[error("unexpected HTTP status {status}{}", HttpBodyPreview(body))]
pub struct HttpStatusError {
  /// The HTTP status code returned by the server.
  status: u16,
  /// The raw response body bytes returned alongside the error status.
  #[view(new(into), into(attrs(inline)))]
  body: Vec<u8>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl HttpStatusError {
  /// Returns the response body as UTF-8 text if it is valid UTF-8.
  #[inline]
  pub fn body_text(&self) -> Option<&str> {
    core::str::from_utf8(self.body.as_slice()).ok()
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
struct HttpBodyPreview<'a>(&'a [u8]);

#[cfg(any(feature = "std", feature = "alloc"))]
impl fmt::Display for HttpBodyPreview<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    const MAX_PREVIEW_BYTES: usize = 256;
    if self.0.is_empty() {
      return Ok(());
    }
    match core::str::from_utf8(self.0) {
      Ok(text) => {
        let trimmed = text.trim();
        if trimmed.is_empty() {
          return Ok(());
        }
        if trimmed.len() <= MAX_PREVIEW_BYTES {
          write!(f, ": {trimmed}")
        } else {
          let mut end = MAX_PREVIEW_BYTES;
          while !trimmed.is_char_boundary(end) {
            end -= 1;
          }
          write!(f, ": {}...", &trimmed[..end])
        }
      }
      Err(_) => write!(f, " ({} non-UTF-8 bytes)", self.0.len()),
    }
  }
}

/// Error returned while decoding a Lighter HTTP or WebSocket response.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum DecodeError {
  /// The server returned a non-success HTTP status code with a non-API body.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc")))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc")))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))))
  )]
  #[error(transparent)]
  HttpStatus(#[from] HttpStatusError),

  /// Lighter REST API returned an application-level `{code, message}` error.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc")))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc")))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))))
  )]
  #[error(transparent)]
  Api(#[from] ApiError),

  /// Lighter Explorer API returned an `{"error": "..."}` error payload.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc")))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc")))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))))
  )]
  #[error("Lighter Explorer API error: {0}")]
  Explorer(Utf8Bytes),

  /// JSON deserialization of the response payload failed.
  #[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  #[view(
    is(attrs(cfg_attr(
      docsrs,
      doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
    ))),
    unwrap(attrs(cfg_attr(
      docsrs,
      doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
    ))),
    try_unwrap(attrs(cfg_attr(
      docsrs,
      doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
    )))
  )]
  #[error("failed to deserialize response body: {0}")]
  Json(#[from] JsonError),

  /// The response body did not match the expected protocol shape.
  #[error("unexpected response: {0}")]
  UnexpectedResponse(&'static str),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl DecodeError {
  /// Constructs [`DecodeError::HttpStatus`] from a status code and response bytes.
  #[inline]
  pub fn http_status(status: u16, body: &[u8]) -> Self {
    Self::HttpStatus(HttpStatusError::new(status, body.to_vec()))
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl From<serde_json::Error> for DecodeError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    Self::Json(JsonError::Serde(err))
  }
}

/// Endpoint URL field referenced by [`EndpointConfigError`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum EndpointUrlField {
  /// REST API base URL override.
  #[view(str = "rest_base_url")]
  RestBaseUrl,
  /// WebSocket stream URL override.
  #[view(str = "ws_url")]
  WsUrl,
  /// Explorer API base URL override.
  #[view(str = "explorer_base_url")]
  ExplorerBaseUrl,
}

/// Reason why an endpoint URL override failed validation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, is(attrs(inline)))]
#[non_exhaustive]
pub enum InvalidEndpointUrlReason {
  /// The URL string was empty or whitespace-only.
  #[error("URL is empty")]
  Empty,
  /// The URL contained whitespace or ASCII control characters.
  #[error("URL contains whitespace or control characters")]
  InvalidCharacters,
  /// The URL scheme did not match the allowed scheme (`http`/`https` or `ws`/`wss`).
  #[error("unsupported URL scheme")]
  UnsupportedScheme,
  /// The URL had an empty host authority after the scheme prefix.
  #[error("URL has an empty host")]
  MissingHost,
  /// A base URL override included a query string or fragment.
  #[error("base URL must not include a query string or fragment")]
  UnexpectedQueryOrFragment,
}

/// Error returned when resolving custom Lighter endpoint overrides.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("invalid {field}: {reason}")]
pub struct EndpointConfigError {
  /// The endpoint field that failed validation.
  field: EndpointUrlField,
  /// The validation failure reason.
  reason: InvalidEndpointUrlReason,
}
