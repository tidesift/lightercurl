//! Synchronous and asynchronous HTTP clients for Lighter's REST and Explorer APIs built on
//! [`tidecurl_transport`] and [`lightercurl_proto`].
//!
//! # Response preservation
//!
//! [`SyncHttpClient::execute`] and [`AsyncHttpClient::execute`] preserve the full HTTP response on
//! both success and failure:
//!
//! - On success, `execute` returns an
//!   [`http::Response<Op::Output>`](tidecurl_transport::http_types::Response) carrying the HTTP
//!   status, protocol version, response headers, and decoded payload (call `.into_body()` to unwrap
//!   the value).
//! - On failure, `execute` returns [`HttpClientError::Decode`] wrapping a
//!   [`FailedResponse<DecodeError>`](FailedResponse) with both the protocol [`DecodeError`] and the
//!   full [`RawHttpResponse`] (status, version, headers, and raw body bytes).
//!
//! # Lighter rate limits and firewall responses
//!
//! Callers inspecting a [`FailedResponse`] from Lighter should account for two distinct cooldown
//! regimes:
//!
//! - **Firewall cooldown:** `60` seconds when rate-limited, challenged, or blocked by Lighter's
//!   edge firewall (for example HTTP `429`, `403` HTML responses, AWS WAF `202` with
//!   `x-amzn-waf-action: challenge`, or `405` with `x-amzn-waf-action: captcha`).
//! - **API server cooldown:** `weight / (total weight / 60)` seconds from Lighter's API servers
//!   when a request exceeds the account's rolling weight budget (for example HTTP `429` with a
//!   Lighter `{code, message}` JSON error body and/or a `Retry-After` header, accessible via
//!   [`RawHttpResponse::retry_after`]).

use lightercurl_proto::{
  DecodeError, EncodeError, EncodedRequest, EndpointConfigError, EndpointOptions, Endpoints,
  Environment, HttpOperation, http::AUTHORIZATION_HEADER,
};
pub use tidecurl_transport::FailedResponse;
#[cfg(any(feature = "ureq", feature = "reqwest"))]
use tidecurl_transport::HttpClientOptions;
#[cfg(feature = "reqwest")]
use tidecurl_transport::ReqwestTransport;
#[cfg(feature = "ureq")]
use tidecurl_transport::UreqTransport;
use tidecurl_transport::{
  AsyncHttpTransport, HttpOptionsError, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
  http_types::{Response, header::CONTENT_TYPE},
};
use vitrina::View;

/// Error returned by [`SyncHttpClient`] and [`AsyncHttpClient`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum HttpClientError<E> {
  /// Lighter endpoint configuration validation failed.
  #[error("invalid Lighter endpoint configuration: {0}")]
  EndpointConfig(#[from] EndpointConfigError),

  /// HTTP transport option or header validation failed.
  #[error("invalid HTTP client options or header: {0}")]
  Options(#[from] HttpOptionsError),

  /// Encoding the [`HttpOperation`] failed before any network I/O.
  #[error("failed to encode Lighter HTTP request: {0}")]
  Encode(#[from] EncodeError),

  /// The backing HTTP transport failed (DNS, TCP, TLS, timeout, or I/O error).
  #[error("HTTP transport failed: {0}")]
  Transport(#[source] E),

  /// Decoding the HTTP response status or body failed.
  ///
  /// Carries a [`FailedResponse`] containing both the protocol [`DecodeError`] and the full
  /// [`RawHttpResponse`] (HTTP status, version, headers, and raw body bytes).
  #[error("failed to decode Lighter HTTP response: {0}")]
  Decode(#[from] FailedResponse<DecodeError>),
}

/// Converts a protocol-layer [`EncodedRequest`] into a wire-ready [`RawHttpRequest`] targeting
/// `endpoints`.
pub fn build_raw_request(
  endpoints: &Endpoints,
  request: EncodedRequest,
) -> Result<RawHttpRequest, HttpOptionsError> {
  let method = request.method();
  let url = request.url_for(endpoints);
  let content_type = request.content_type();
  let auth_token = request.auth_token().map(str::to_owned);
  let body = request.into_body();

  let mut raw = RawHttpRequest::new(method, url).with_body(body);
  if let Some(ct) = content_type {
    raw = raw.try_with_header(CONTENT_TYPE.as_str(), ct)?;
  }
  if let Some(token) = auth_token {
    raw = raw.try_with_sensitive_header(AUTHORIZATION_HEADER, token.as_str())?;
  }
  Ok(raw)
}

/// Synchronous HTTP client driving [`HttpOperation`] values through any [`SyncHttpTransport`].
#[derive(Debug, Clone)]
pub struct SyncHttpClient<T> {
  endpoints: Endpoints,
  transport: T,
}

impl<T> SyncHttpClient<T> {
  /// Constructs a client targeting validated `endpoints` using `transport`.
  #[inline]
  pub const fn new(endpoints: Endpoints, transport: T) -> Self {
    Self {
      endpoints,
      transport,
    }
  }

  /// Constructs a client targeting the official URLs of `environment` using `transport`.
  #[inline]
  pub fn official(environment: Environment, transport: T) -> Self {
    Self::new(Endpoints::official(environment), transport)
  }

  /// Validates `options` and constructs a client using `transport`.
  #[inline]
  pub fn from_endpoint_options(
    options: &EndpointOptions,
    transport: T,
  ) -> Result<Self, EndpointConfigError> {
    Ok(Self::new(options.resolve()?, transport))
  }

  /// Returns the validated Lighter [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the backing transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }
}

impl<T: SyncHttpTransport> SyncHttpClient<T> {
  /// Dispatches an already-encoded [`EncodedRequest`] and returns the raw HTTP response.
  pub fn send_encoded(
    &self,
    request: EncodedRequest,
  ) -> Result<RawHttpResponse, HttpClientError<T::Error>> {
    let raw = build_raw_request(&self.endpoints, request)?;
    self.transport.send(raw).map_err(HttpClientError::Transport)
  }

  /// Encodes, transmits, and decodes a typed [`HttpOperation`], returning the full
  /// [`http::Response`](tidecurl_transport::http_types::Response) with status, version, headers,
  /// and decoded body (`.into_body()` extracts the value).
  ///
  /// # Errors
  ///
  /// Returns [`HttpClientError::Decode`] wrapping a [`FailedResponse`] when decoding fails so
  /// callers retain the HTTP status, headers (such as `Retry-After` or `x-amzn-waf-action`), and
  /// raw body bytes alongside the protocol [`DecodeError`].
  pub fn execute<Op: HttpOperation>(
    &self,
    operation: &Op,
  ) -> Result<Response<Op::Output>, HttpClientError<T::Error>> {
    let encoded = operation.encode_request()?;
    let response = self.send_encoded(encoded)?;
    Ok(response.decode_with(|raw| operation.decode_response(raw.status_code(), raw.body()))?)
  }
}

/// Asynchronous HTTP client driving [`HttpOperation`] values through any [`AsyncHttpTransport`].
#[derive(Debug, Clone)]
pub struct AsyncHttpClient<T> {
  endpoints: Endpoints,
  transport: T,
}

impl<T> AsyncHttpClient<T> {
  /// Constructs an async client targeting validated `endpoints` using `transport`.
  #[inline]
  pub const fn new(endpoints: Endpoints, transport: T) -> Self {
    Self {
      endpoints,
      transport,
    }
  }

  /// Constructs an async client targeting the official URLs of `environment` using `transport`.
  #[inline]
  pub fn official(environment: Environment, transport: T) -> Self {
    Self::new(Endpoints::official(environment), transport)
  }

  /// Validates `options` and constructs an async client using `transport`.
  #[inline]
  pub fn from_endpoint_options(
    options: &EndpointOptions,
    transport: T,
  ) -> Result<Self, EndpointConfigError> {
    Ok(Self::new(options.resolve()?, transport))
  }

  /// Returns the validated Lighter [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the backing transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }
}

impl<T: AsyncHttpTransport> AsyncHttpClient<T> {
  /// Dispatches an already-encoded [`EncodedRequest`] asynchronously and returns the raw HTTP
  /// response.
  pub async fn send_encoded(
    &self,
    request: EncodedRequest,
  ) -> Result<RawHttpResponse, HttpClientError<T::Error>> {
    let raw = build_raw_request(&self.endpoints, request)?;
    self
      .transport
      .send(raw)
      .await
      .map_err(HttpClientError::Transport)
  }

  /// Encodes, transmits asynchronously, and decodes a typed [`HttpOperation`], returning the full
  /// [`http::Response`](tidecurl_transport::http_types::Response) with status, version, headers,
  /// and decoded body (`.into_body()` extracts the value).
  ///
  /// # Errors
  ///
  /// Returns [`HttpClientError::Decode`] wrapping a [`FailedResponse`] when decoding fails so
  /// callers retain the HTTP status, headers (such as `Retry-After` or `x-amzn-waf-action`), and
  /// raw body bytes alongside the protocol [`DecodeError`].
  pub async fn execute<Op: HttpOperation>(
    &self,
    operation: &Op,
  ) -> Result<Response<Op::Output>, HttpClientError<T::Error>> {
    let encoded = operation.encode_request()?;
    let response = self.send_encoded(encoded).await?;
    Ok(response.decode_with(|raw| operation.decode_response(raw.status_code(), raw.body()))?)
  }
}

/// Blocking Lighter HTTP client backed by [`tidecurl_transport::UreqTransport`].
#[cfg(feature = "ureq")]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "ureq"))))]
pub type UreqHttpClient = SyncHttpClient<UreqTransport>;

#[cfg(feature = "ureq")]
impl UreqHttpClient {
  /// Creates a blocking `ureq` client targeting Lighter Mainnet with default transport settings.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_environment(Environment::LIGHTER_MAINNET)
  }

  /// Creates a blocking `ureq` client targeting Lighter Testnet with default transport settings.
  #[inline]
  pub fn testnet() -> Self {
    Self::for_environment(Environment::LIGHTER_TESTNET)
  }

  /// Creates a blocking `ureq` client targeting `environment` with default transport settings.
  #[inline]
  pub fn for_environment(environment: Environment) -> Self {
    Self::official(environment, UreqTransport::new())
  }

  /// Validates both `endpoints` and `http` options and constructs a configured `ureq` client.
  pub fn from_options(
    endpoints: &EndpointOptions,
    http: &HttpClientOptions,
  ) -> Result<Self, HttpClientError<core::convert::Infallible>> {
    let endpoints = endpoints.resolve()?;
    let transport = UreqTransport::from_options(http)?;
    Ok(Self::new(endpoints, transport))
  }
}

/// Asynchronous Lighter HTTP client backed by [`tidecurl_transport::ReqwestTransport`].
#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "reqwest"))))]
pub type ReqwestHttpClient = AsyncHttpClient<ReqwestTransport>;

#[cfg(feature = "reqwest")]
impl ReqwestHttpClient {
  /// Creates an async `reqwest` client targeting Lighter Mainnet with default transport settings.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_environment(Environment::LIGHTER_MAINNET)
  }

  /// Creates an async `reqwest` client targeting Lighter Testnet with default transport settings.
  #[inline]
  pub fn testnet() -> Self {
    Self::for_environment(Environment::LIGHTER_TESTNET)
  }

  /// Creates an async `reqwest` client targeting `environment` with default transport settings.
  #[inline]
  pub fn for_environment(environment: Environment) -> Self {
    Self::official(environment, ReqwestTransport::new())
  }

  /// Validates both `endpoints` and `http` options and constructs a configured `reqwest` client.
  pub fn from_options(
    endpoints: &EndpointOptions,
    http: &HttpClientOptions,
  ) -> Result<Self, HttpClientError<core::convert::Infallible>> {
    let endpoints = endpoints.resolve()?;
    let transport = ReqwestTransport::from_options(http)?;
    Ok(Self::new(endpoints, transport))
  }
}
