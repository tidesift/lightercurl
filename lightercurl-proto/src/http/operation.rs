//! Core [`EncodedRequest`] value type, [`Authenticated`] wrapper, and [`HttpOperation`] trait for
//! Lighter HTTP APIs.

use std::string::String;

use vitrina::View;

use crate::{
  auth::AuthToken,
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
  auth_token: Option<AuthToken>,
  /// Encoded request body bytes (`EncodedBody::Empty` for `GET`).
  #[view(
    get(name = body_bytes, type = &[u8], fn = EncodedBody::as_bytes, attrs(inline)),
    into(attrs(inline))
  )]
  body: EncodedBody,
  /// Rate-limit weight of this request on Lighter; use [`HttpOperation::weight_on`] for Robinhood
  /// Chain.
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

  /// Validates and attaches an `Authorization` token to this request.
  ///
  /// Returns [`EncodeError::MissingAuth`] if `token` is empty, or [`EncodeError::InvalidInput`]
  /// if it contains whitespace or control characters.
  #[inline]
  pub fn with_auth_token(mut self, token: impl Into<AuthToken>) -> Result<Self, EncodeError> {
    let token = token.into();
    token.validate_for_request()?;
    self.auth_token = Some(token);
    Ok(self)
  }

  /// Validates and attaches an optional `Authorization` token to this request.
  ///
  /// Passing `None` clears any previously attached token. When `Some`, applies the same validation
  /// rules as [`Self::with_auth_token`].
  #[inline]
  pub fn with_opt_auth_token(mut self, token: Option<AuthToken>) -> Result<Self, EncodeError> {
    match token {
      Some(token) => self.with_auth_token(token),
      None => {
        self.auth_token = None;
        Ok(self)
      }
    }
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

  /// Wraps this operation in [`Authenticated`] so [`encode_request`](Self::encode_request) sends
  /// `auth_token` in the HTTP `Authorization` header.
  ///
  /// Encoding fails with [`EncodeError::MissingAuth`] if `auth_token` is empty, or
  /// [`EncodeError::InvalidInput`] if it contains whitespace or control characters.
  #[must_use]
  #[inline]
  fn authenticated(self, auth_token: impl Into<AuthToken>) -> Authenticated<Self>
  where
    Self: Sized,
  {
    Authenticated::new(self, auth_token)
  }
}

/// Wrapper attaching a Lighter `Authorization` token to any [`HttpOperation`].
///
/// Lighter applies per-L1-address rate limits only to authenticated requests, so callers can attach
/// a token to any public read operation via [`HttpOperation::authenticated`].
///
/// Redacts the authentication token in [`Debug`](core::fmt::Debug) output.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Authenticated<Op> {
  operation: Op,
  auth_token: AuthToken,
}

impl<Op> Authenticated<Op> {
  /// Wraps `operation` with `auth_token` to send in the `Authorization` header.
  #[inline]
  pub fn new(operation: Op, auth_token: impl Into<AuthToken>) -> Self {
    Self {
      operation,
      auth_token: auth_token.into(),
    }
  }

  /// Returns a reference to the wrapped operation.
  #[inline]
  pub const fn operation(&self) -> &Op {
    &self.operation
  }

  /// Returns the configured authentication token.
  #[inline]
  pub const fn auth_token(&self) -> &AuthToken {
    &self.auth_token
  }

  /// Unwraps and returns the inner operation.
  #[inline]
  pub fn into_operation(self) -> Op {
    self.operation
  }
}

impl<Op: HttpOperation> HttpOperation for Authenticated<Op> {
  const ENDPOINT: EndpointKind = Op::ENDPOINT;
  const METHOD: HttpMethod = Op::METHOD;
  const WEIGHT: u32 = Op::WEIGHT;
  type Output = Op::Output;

  #[inline]
  fn weight(&self) -> u32 {
    self.operation.weight()
  }

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    self.operation.weight_on(venue)
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    self
      .operation
      .encode_request()?
      .with_auth_token(self.auth_token.clone())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    self.operation.decode_response(status, body)
  }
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
