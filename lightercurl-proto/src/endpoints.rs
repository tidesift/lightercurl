//! Configurable and validated endpoint URLs for official and custom Lighter deployments built on
//! `tidecurl_utils::ValidatedEndpoint`.

use std::string::String;

use lightercurl_types::ids::ChainId;
pub use tidecurl_utils::ValidatedEndpoint;
use vitrina::View;

use crate::{
  error::{EndpointConfigError, EndpointUrlField},
  network::{EndpointKind, Environment, Network, Venue},
};

fn validate_http_base(
  raw: &str,
  field: EndpointUrlField,
) -> Result<ValidatedEndpoint, EndpointConfigError> {
  ValidatedEndpoint::parse_http_base(raw).map_err(|reason| EndpointConfigError::new(field, reason))
}

fn validate_ws(
  raw: &str,
  field: EndpointUrlField,
) -> Result<ValidatedEndpoint, EndpointConfigError> {
  ValidatedEndpoint::parse_ws(raw).map_err(|reason| EndpointConfigError::new(field, reason))
}

/// Unvalidated Lighter endpoint configuration options.
///
/// Defaults to [`Environment::LIGHTER_MAINNET`]; callers can override any subset of the REST,
/// WebSocket, or Explorer base URLs (for private gateways, local mock servers, or proxy nodes)
/// and call [`resolve`](Self::resolve) to validate them once up front.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EndpointOptions {
  /// Base deployment environment providing defaults and chain ID.
  #[view(get(const))]
  environment: Environment,
  /// Optional REST API base URL override (`http://` or `https://`, no query/fragment).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  rest_base_url: Option<String>,
  /// Optional WebSocket stream URL override (`ws://` or `wss://`).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  ws_url: Option<String>,
  /// Optional Explorer API base URL override (`http://` or `https://`, no query/fragment).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  explorer_base_url: Option<String>,
}

impl EndpointOptions {
  /// Creates options targeting the official URLs for `environment`.
  #[inline]
  pub const fn official(environment: Environment) -> Self {
    Self {
      environment,
      rest_base_url: None,
      ws_url: None,
      explorer_base_url: None,
    }
  }

  /// Creates options targeting `venue` and `network`.
  #[inline]
  pub const fn for_venue(venue: Venue, network: Network) -> Self {
    Self::official(Environment::new(venue, network))
  }

  /// Validates all overrides and produces resolved [`Endpoints`].
  pub fn resolve(&self) -> Result<Endpoints, EndpointConfigError> {
    let rest = match self.rest_base_url.as_deref() {
      Some(url) => validate_http_base(url, EndpointUrlField::RestBaseUrl)?,
      None => validate_http_base(
        self.environment.rest_base_url(),
        EndpointUrlField::RestBaseUrl,
      )?,
    };
    let ws = match self.ws_url.as_deref() {
      Some(url) => validate_ws(url, EndpointUrlField::WsUrl)?,
      None => validate_ws(self.environment.ws_url(), EndpointUrlField::WsUrl)?,
    };
    let explorer = match self.explorer_base_url.as_deref() {
      Some(url) => validate_http_base(url, EndpointUrlField::ExplorerBaseUrl)?,
      None => validate_http_base(
        self.environment.explorer_base_url(),
        EndpointUrlField::ExplorerBaseUrl,
      )?,
    };

    Ok(Endpoints {
      environment: self.environment,
      rest,
      ws,
      explorer,
    })
  }
}

/// Validated, ready-to-use Lighter REST, WebSocket, and Explorer endpoint URLs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoints {
  environment: Environment,
  rest: ValidatedEndpoint,
  ws: ValidatedEndpoint,
  explorer: ValidatedEndpoint,
}

impl Endpoints {
  /// Creates resolved endpoints for the official URLs of `environment`.
  #[inline]
  pub fn official(environment: Environment) -> Self {
    Self {
      environment,
      rest: ValidatedEndpoint::parse_http_base(environment.rest_base_url())
        .expect("official Lighter REST URL is valid"),
      ws: ValidatedEndpoint::parse_ws(environment.ws_url())
        .expect("official Lighter WebSocket URL is valid"),
      explorer: ValidatedEndpoint::parse_http_base(environment.explorer_base_url())
        .expect("official Lighter Explorer URL is valid"),
    }
  }

  /// Returns the logical Lighter deployment environment.
  #[inline]
  pub const fn environment(&self) -> Environment {
    self.environment
  }

  /// Returns the canonical [`ChainId`] for this deployment environment.
  #[inline]
  pub const fn chain_id(&self) -> ChainId {
    self.environment.chain_id()
  }

  /// Returns the validated REST API [`ValidatedEndpoint`].
  #[inline]
  pub const fn rest_endpoint(&self) -> &ValidatedEndpoint {
    &self.rest
  }

  /// Returns the validated WebSocket [`ValidatedEndpoint`].
  #[inline]
  pub const fn ws_endpoint(&self) -> &ValidatedEndpoint {
    &self.ws
  }

  /// Returns the validated Explorer API [`ValidatedEndpoint`].
  #[inline]
  pub const fn explorer_endpoint(&self) -> &ValidatedEndpoint {
    &self.explorer
  }

  /// Returns the validated HTTP [`ValidatedEndpoint`] for `kind`.
  #[inline]
  pub const fn http_endpoint(&self, kind: EndpointKind) -> &ValidatedEndpoint {
    match kind {
      EndpointKind::Rest => &self.rest,
      EndpointKind::Explorer => &self.explorer,
    }
  }

  /// Returns the validated REST API base URL (without trailing slash).
  #[inline]
  pub fn rest_base_url(&self) -> &str {
    self.rest.as_str()
  }

  /// Returns the validated WebSocket stream URL.
  #[inline]
  pub fn ws_url(&self) -> &str {
    self.ws.as_str()
  }

  /// Returns the validated Explorer API base URL (without trailing slash).
  #[inline]
  pub fn explorer_base_url(&self) -> &str {
    self.explorer.as_str()
  }

  /// Returns the validated base URL for `kind` (without trailing slash).
  #[inline]
  pub fn http_base_url(&self, kind: EndpointKind) -> &str {
    self.http_endpoint(kind).as_str()
  }

  /// Builds a full HTTP URL by joining the base URL for `kind` with `path_and_query`.
  #[inline]
  pub fn join_http_url(&self, kind: EndpointKind, path_and_query: &str) -> String {
    let joined = self.http_endpoint(kind).join_path_and_query(path_and_query);
    String::from(joined.as_str())
  }

  /// Builds a WebSocket URL with optional `?readonly=true` and `?auth=<token>` query parameters.
  pub fn ws_url_with_params(&self, readonly: bool, auth_token: Option<&str>) -> String {
    let mut qb = tidecurl_utils::QueryBuilder::new();
    if readonly {
      qb.push_bool("readonly", true);
    }
    if let Some(token) = auth_token
      && !token.is_empty()
    {
      qb.push_str("auth", token);
    }
    qb.finish(self.ws.as_str())
  }
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::official(Environment::LIGHTER_MAINNET)
  }
}
