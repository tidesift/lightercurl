//! Protocol encoding, response decoding, and endpoint validation errors.

#[cfg(any(feature = "std", feature = "alloc"))]
use lightercurl_types::{Utf8Bytes, error::ApiError};
pub use tidecurl_utils::EndpointUrlError;
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use tidecurl_utils::HttpStatusError;
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use tidecurl_utils::JsonError;
use vitrina::View;

/// Error returned while encoding a Lighter protocol request payload.
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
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
    Self::Json(JsonError::from(err))
  }
}

/// Error returned while decoding a Lighter HTTP or WebSocket response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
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
    Self::HttpStatus(HttpStatusError::from_bytes(status, body))
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl From<serde_json::Error> for DecodeError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    Self::Json(JsonError::from(err))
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

/// Error returned when resolving custom Lighter endpoint overrides.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("invalid {field}: {reason}")]
pub struct EndpointConfigError {
  /// The endpoint field that failed validation.
  field: EndpointUrlField,
  /// The strict RFC 3986 validation failure reason.
  #[source]
  reason: EndpointUrlError,
}
