//! Configurable and validated endpoint URLs for official and custom Lighter deployments.

use std::string::String;

use lightercurl_types::ids::ChainId;
use vitrina::View;

use crate::{
  error::{EndpointConfigError, EndpointUrlField, InvalidEndpointUrlReason},
  network::{EndpointKind, Environment, Network, Venue},
};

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
    let rest_base_url = match self.rest_base_url.as_deref() {
      Some(url) => normalize_http_base_url(url, EndpointUrlField::RestBaseUrl)?,
      None => String::from(self.environment.rest_base_url()),
    };
    let ws_url = match self.ws_url.as_deref() {
      Some(url) => normalize_ws_url(url, EndpointUrlField::WsUrl)?,
      None => String::from(self.environment.ws_url()),
    };
    let explorer_base_url = match self.explorer_base_url.as_deref() {
      Some(url) => normalize_http_base_url(url, EndpointUrlField::ExplorerBaseUrl)?,
      None => String::from(self.environment.explorer_base_url()),
    };

    Ok(Endpoints {
      environment: self.environment,
      rest_base_url,
      ws_url,
      explorer_base_url,
    })
  }
}

/// Validated, ready-to-use Lighter REST, WebSocket, and Explorer endpoint URLs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct Endpoints {
  /// Logical Lighter deployment environment.
  #[view(get(const))]
  environment: Environment,
  /// Validated REST API base URL (no trailing slash).
  rest_base_url: String,
  /// Validated WebSocket stream URL.
  ws_url: String,
  /// Validated Explorer API base URL (no trailing slash).
  explorer_base_url: String,
}

impl Endpoints {
  /// Creates resolved endpoints for the official URLs of `environment`.
  #[inline]
  pub fn official(environment: Environment) -> Self {
    Self {
      environment,
      rest_base_url: String::from(environment.rest_base_url()),
      ws_url: String::from(environment.ws_url()),
      explorer_base_url: String::from(environment.explorer_base_url()),
    }
  }

  /// Returns the canonical [`ChainId`] for this deployment environment.
  #[inline]
  pub const fn chain_id(&self) -> ChainId {
    self.environment.chain_id()
  }

  /// Returns the validated base URL for `kind` (without trailing slash).
  #[inline]
  pub fn http_base_url(&self, kind: EndpointKind) -> &str {
    match kind {
      EndpointKind::Rest => self.rest_base_url.as_str(),
      EndpointKind::Explorer => self.explorer_base_url.as_str(),
    }
  }

  /// Builds a full HTTP URL by joining the base URL for `kind` with `path_and_query`.
  #[inline]
  pub fn join_http_url(&self, kind: EndpointKind, path_and_query: &str) -> String {
    join_base_and_path(self.http_base_url(kind), path_and_query)
  }

  /// Builds a WebSocket URL with optional `?readonly=true` and `?auth=<token>` query parameters.
  pub fn ws_url_with_params(&self, readonly: bool, auth_token: Option<&str>) -> String {
    let mut out = self.ws_url.clone();
    let mut sep = if out.contains('?') { '&' } else { '?' };
    if readonly {
      out.push(sep);
      out.push_str("readonly=true");
      sep = '&';
    }
    if let Some(token) = auth_token
      && !token.is_empty()
    {
      out.push(sep);
      out.push_str("auth=");
      crate::http::percent_encode_into(&mut out, token);
    }
    out
  }
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::official(Environment::LIGHTER_MAINNET)
  }
}

pub(crate) fn join_base_and_path(base: &str, path_and_query: &str) -> String {
  let base = base.trim_end_matches('/');
  let mut out = String::with_capacity(base.len() + path_and_query.len() + 1);
  out.push_str(base);
  if !path_and_query.starts_with('/') && !path_and_query.is_empty() {
    out.push('/');
  }
  out.push_str(path_and_query);
  out
}

fn normalize_http_base_url(
  raw: &str,
  field: EndpointUrlField,
) -> Result<String, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::Empty,
    ));
  }
  if trimmed
    .bytes()
    .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
  {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::InvalidCharacters,
    ));
  }
  let rest = if let Some(rest) = trimmed.strip_prefix("https://") {
    rest
  } else if let Some(rest) = trimmed.strip_prefix("http://") {
    rest
  } else {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::UnsupportedScheme,
    ));
  };
  if rest.contains('?') || rest.contains('#') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::UnexpectedQueryOrFragment,
    ));
  }
  let authority = rest.split('/').next().unwrap_or("");
  if authority.is_empty() || authority.starts_with(':') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::MissingHost,
    ));
  }
  Ok(String::from(trimmed.trim_end_matches('/')))
}

fn normalize_ws_url(raw: &str, field: EndpointUrlField) -> Result<String, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::Empty,
    ));
  }
  if trimmed
    .bytes()
    .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
  {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::InvalidCharacters,
    ));
  }
  let rest = if let Some(rest) = trimmed.strip_prefix("wss://") {
    rest
  } else if let Some(rest) = trimmed.strip_prefix("ws://") {
    rest
  } else {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::UnsupportedScheme,
    ));
  };
  if rest.contains('#') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::UnexpectedQueryOrFragment,
    ));
  }
  let authority = rest.split(['/', '?']).next().unwrap_or("");
  if authority.is_empty() || authority.starts_with(':') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::MissingHost,
    ));
  }
  Ok(String::from(trimmed))
}
