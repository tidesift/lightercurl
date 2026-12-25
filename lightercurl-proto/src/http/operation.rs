//! Core [`EncodedRequest`] value type and [`HttpOperation`] trait for Lighter HTTP APIs.

use std::string::String;

use lightercurl_types::Utf8Bytes;
use vitrina::View;

use crate::{
  endpoints::Endpoints,
  error::{DecodeError, EncodeError},
  http::EncodedBody,
  network::{EndpointKind, Environment, HttpMethod, Venue},
};

/// `Content-Type` header value for Lighter JSON requests.
pub const JSON_CONTENT_TYPE: &str = tidecurl_utils::CONTENT_TYPE_JSON;

/// `Content-Type` header value for Lighter form-encoded endpoints (`POST /api/v1/sendTx`,
/// `POST /api/v1/sendTxBatch`).
pub const FORM_CONTENT_TYPE: &str = tidecurl_utils::http::CONTENT_TYPE_FORM_URLENCODED;

/// HTTP header name carrying Lighter authentication tokens (`Authorization`).
pub const AUTHORIZATION_HEADER: &str = "Authorization";

/// Wire-ready HTTP request produced by an [`HttpOperation`].
///
/// Carries everything an I/O driver (`reqwest`, `ureq`, `fulmar`, Browser WASM `fetch()`, Python
/// `httpx`, etc.) needs to execute a Lighter REST or Explorer request without duplicating routing,
/// query escaping, form encoding, or authentication header placement.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct EncodedRequest {
  /// Target logical endpoint group (`Rest` or `Explorer`).
  endpoint: EndpointKind,
  /// HTTP method (`GET` or `POST`).
  method: HttpMethod,
  /// Path and percent-encoded query string (for example `"/api/v1/candles?market_id=0&..."`).
  #[view(get(const = false))]
  path_and_query: String,
  /// Optional `Content-Type` header value (present on body-carrying `POST` requests).
  content_type: Option<&'static str>,
  /// Optional Lighter authentication token to send in the `Authorization` header.
  #[view(get(const = false))]
  auth_token: Option<Utf8Bytes>,
  /// Encoded request body bytes (`EncodedBody::Empty` for `GET`).
  #[view(
    get(name = body_bytes, type = &[u8], fn = EncodedBody::as_bytes, attrs(inline)),
    into(attrs(inline))
  )]
  body: EncodedBody,
  /// Effective REST rate-limit weight of this request.
  weight: u32,
}

impl EncodedRequest {
  /// Constructs a `GET` request with an empty body.
  #[inline]
  pub fn get(endpoint: EndpointKind, path_and_query: impl Into<String>, weight: u32) -> Self {
    Self {
      endpoint,
      method: HttpMethod::Get,
      path_and_query: path_and_query.into(),
      content_type: None,
      auth_token: None,
      body: EncodedBody::Empty,
      weight,
    }
  }

  /// Constructs a `POST` request with `content_type` and `body`.
  #[inline]
  pub fn post(
    endpoint: EndpointKind,
    path_and_query: impl Into<String>,
    content_type: &'static str,
    body: EncodedBody,
    weight: u32,
  ) -> Self {
    Self {
      endpoint,
      method: HttpMethod::Post,
      path_and_query: path_and_query.into(),
      content_type: Some(content_type),
      auth_token: None,
      body,
      weight,
    }
  }

  /// Attaches an `Authorization` token to this request.
  #[must_use]
  #[inline]
  pub fn with_auth_token(mut self, token: impl Into<Utf8Bytes>) -> Self {
    self.auth_token = Some(token.into());
    self
  }

  /// Attaches an optional `Authorization` token to this request.
  #[must_use]
  #[inline]
  pub fn with_opt_auth_token(mut self, token: Option<Utf8Bytes>) -> Self {
    self.auth_token = token;
    self
  }

  /// Returns the full official URL for this request on `environment`.
  #[inline]
  pub fn url(&self, environment: Environment) -> String {
    Endpoints::official(environment).join_http_url(self.endpoint, self.path_and_query.as_str())
  }

  /// Returns the full resolved URL for this request using custom or official [`Endpoints`].
  #[inline]
  pub fn url_for(&self, endpoints: &Endpoints) -> String {
    endpoints.join_http_url(self.endpoint, self.path_and_query.as_str())
  }
}

/// A transport-blind Lighter REST or Explorer HTTP operation.
///
/// Each operation encapsulates its target [`EndpointKind`], [`HttpMethod`], documented rate-limit
/// [`WEIGHT`](Self::WEIGHT), request encoder, and response decoder so every driver and FFI binding
/// shares identical wire semantics.
pub trait HttpOperation {
  /// Target endpoint group (`Rest` or `Explorer`).
  const ENDPOINT: EndpointKind;

  /// HTTP method (`Get` or `Post`).
  const METHOD: HttpMethod;

  /// Base REST rate-limit weight for this operation.
  const WEIGHT: u32;

  /// Typed Rust output returned after decoding the HTTP response.
  type Output;

  /// Effective rate-limit weight for this request instance on Lighter.
  #[inline]
  fn weight(&self) -> u32 {
    Self::WEIGHT
  }

  /// Effective rate-limit weight for this request instance on `venue`.
  ///
  /// Defaults to [`Self::weight`]. Operations whose published weight differs on Lighter on
  /// Robinhood Chain override this method.
  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    let _ = venue;
    self.weight()
  }

  /// Encodes this operation into a wire-ready [`EncodedRequest`].
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError>;

  /// Decodes the raw HTTP status code and response body bytes into [`Self::Output`].
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError>;
}

impl<T: HttpOperation + ?Sized> HttpOperation for &T {
  const ENDPOINT: EndpointKind = T::ENDPOINT;
  const METHOD: HttpMethod = T::METHOD;
  const WEIGHT: u32 = T::WEIGHT;
  type Output = T::Output;

  #[inline]
  fn weight(&self) -> u32 {
    (**self).weight()
  }

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    (**self).weight_on(venue)
  }

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    (**self).encode_request()
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    (**self).decode_response(status, body)
  }
}
