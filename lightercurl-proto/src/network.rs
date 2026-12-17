//! Lighter network environments, canonical hosts, paths, and chain IDs.

use lightercurl_types::ids::ChainId;
use vitrina::View;

/// Official Lighter mainnet REST API base URL.
pub const LIGHTER_MAINNET_REST_URL: &str = "https://mainnet.zklighter.elliot.ai";
/// Official Lighter mainnet WebSocket stream URL.
pub const LIGHTER_MAINNET_WS_URL: &str = "wss://mainnet.zklighter.elliot.ai/stream";
/// Official Lighter mainnet Explorer API base URL.
pub const LIGHTER_MAINNET_EXPLORER_URL: &str = "https://explorer.elliot.ai/api";

/// Official Lighter testnet REST API base URL.
pub const LIGHTER_TESTNET_REST_URL: &str = "https://api.testnet.lighter.xyz";
/// Official Lighter testnet WebSocket stream URL.
pub const LIGHTER_TESTNET_WS_URL: &str = "wss://api.testnet.lighter.xyz/stream";
/// Official Lighter testnet Explorer API base URL.
pub const LIGHTER_TESTNET_EXPLORER_URL: &str = "https://explorerapi.testnet.lighter.xyz/api";

/// Official Lighter on Robinhood Chain mainnet REST API base URL.
pub const ROBINHOOD_MAINNET_REST_URL: &str = "https://api.rh.lighter.xyz";
/// Official Lighter on Robinhood Chain mainnet WebSocket stream URL.
pub const ROBINHOOD_MAINNET_WS_URL: &str = "wss://api.rh.lighter.xyz/stream";
/// Official Lighter on Robinhood Chain mainnet Explorer API base URL.
pub const ROBINHOOD_MAINNET_EXPLORER_URL: &str = "https://explorerapi.rh.lighter.xyz/api";

/// Official Lighter on Robinhood Chain testnet REST API base URL.
pub const ROBINHOOD_TESTNET_REST_URL: &str = "https://api.rh-testnet.lighter.xyz";
/// Official Lighter on Robinhood Chain testnet WebSocket stream URL.
pub const ROBINHOOD_TESTNET_WS_URL: &str = "wss://api.rh-testnet.lighter.xyz/stream";
/// Official Lighter on Robinhood Chain testnet Explorer API base URL.
pub const ROBINHOOD_TESTNET_EXPLORER_URL: &str = "https://explorerapi.rh-testnet.lighter.xyz/api";

/// Canonical WebSocket stream path shared by all Lighter deployments.
pub const WS_STREAM_PATH: &str = "/stream";

/// Lighter deployment venue.
///
/// Lighter and Lighter on Robinhood Chain share the same wire protocol while exposing distinct
/// hosts and mainnet chain IDs. Both testnets share chain ID `300`, so environments are keyed by
/// `(Venue, Network)` rather than `ChainId` alone.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Venue {
  /// Primary Lighter deployment (`zklighter.elliot.ai` / `testnet.lighter.xyz`).
  #[default]
  #[view(str = "lighter")]
  Lighter,
  /// Lighter on Robinhood Chain deployment (`rh.lighter.xyz` / `rh-testnet.lighter.xyz`).
  #[view(str = "robinhood")]
  Robinhood,
}

/// Lighter network environment (`mainnet` or `testnet`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Network {
  /// Production mainnet deployment.
  #[default]
  #[view(str = "mainnet")]
  Mainnet,
  /// Public testnet deployment.
  #[view(str = "testnet")]
  Testnet,
}

/// Logical HTTP endpoint group targeted by an operation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum EndpointKind {
  /// Primary Lighter REST API host (`/`, `/info`, `/api/v1/*`).
  #[view(str = "rest")]
  Rest,
  /// Lighter Explorer API host (`/blocks`, `/batches`, `/logs/*`, `/markets`, `/accounts/*`).
  #[view(str = "explorer")]
  Explorer,
}

/// HTTP request method used by Lighter REST and Explorer operations.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum HttpMethod {
  /// HTTP `GET`.
  #[view(str = "GET")]
  Get,
  /// HTTP `POST`.
  #[view(str = "POST")]
  Post,
}

/// Concrete Lighter deployment environment pairing a [`Venue`] with a [`Network`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Environment {
  /// Target deployment venue.
  venue: Venue,
  /// Target network tier (`mainnet` or `testnet`).
  network: Network,
}

impl Environment {
  /// Primary Lighter Mainnet (`chain_id = 304`).
  pub const LIGHTER_MAINNET: Self = Self::new(Venue::Lighter, Network::Mainnet);
  /// Primary Lighter Testnet (`chain_id = 300`).
  pub const LIGHTER_TESTNET: Self = Self::new(Venue::Lighter, Network::Testnet);
  /// Lighter on Robinhood Chain Mainnet (`chain_id = 466324`).
  pub const ROBINHOOD_MAINNET: Self = Self::new(Venue::Robinhood, Network::Mainnet);
  /// Lighter on Robinhood Chain Testnet (`chain_id = 300`).
  pub const ROBINHOOD_TESTNET: Self = Self::new(Venue::Robinhood, Network::Testnet);

  /// Returns the canonical Lighter [`ChainId`] for this environment.
  #[inline]
  pub const fn chain_id(self) -> ChainId {
    match (self.venue, self.network) {
      (Venue::Lighter, Network::Mainnet) => ChainId::LIGHTER_MAINNET,
      (Venue::Lighter, Network::Testnet) | (Venue::Robinhood, Network::Testnet) => {
        ChainId::LIGHTER_TESTNET
      }
      (Venue::Robinhood, Network::Mainnet) => ChainId::ROBINHOOD_MAINNET,
    }
  }

  /// Returns the official REST API base URL (no trailing slash).
  #[inline]
  pub const fn rest_base_url(self) -> &'static str {
    match (self.venue, self.network) {
      (Venue::Lighter, Network::Mainnet) => LIGHTER_MAINNET_REST_URL,
      (Venue::Lighter, Network::Testnet) => LIGHTER_TESTNET_REST_URL,
      (Venue::Robinhood, Network::Mainnet) => ROBINHOOD_MAINNET_REST_URL,
      (Venue::Robinhood, Network::Testnet) => ROBINHOOD_TESTNET_REST_URL,
    }
  }

  /// Returns the official WebSocket stream URL.
  #[inline]
  pub const fn ws_url(self) -> &'static str {
    match (self.venue, self.network) {
      (Venue::Lighter, Network::Mainnet) => LIGHTER_MAINNET_WS_URL,
      (Venue::Lighter, Network::Testnet) => LIGHTER_TESTNET_WS_URL,
      (Venue::Robinhood, Network::Mainnet) => ROBINHOOD_MAINNET_WS_URL,
      (Venue::Robinhood, Network::Testnet) => ROBINHOOD_TESTNET_WS_URL,
    }
  }

  /// Returns the official Explorer API base URL (no trailing slash).
  #[inline]
  pub const fn explorer_base_url(self) -> &'static str {
    match (self.venue, self.network) {
      (Venue::Lighter, Network::Mainnet) => LIGHTER_MAINNET_EXPLORER_URL,
      (Venue::Lighter, Network::Testnet) => LIGHTER_TESTNET_EXPLORER_URL,
      (Venue::Robinhood, Network::Mainnet) => ROBINHOOD_MAINNET_EXPLORER_URL,
      (Venue::Robinhood, Network::Testnet) => ROBINHOOD_TESTNET_EXPLORER_URL,
    }
  }

  /// Returns the official base URL for the requested HTTP [`EndpointKind`].
  #[inline]
  pub const fn http_base_url(self, kind: EndpointKind) -> &'static str {
    match kind {
      EndpointKind::Rest => self.rest_base_url(),
      EndpointKind::Explorer => self.explorer_base_url(),
    }
  }
}
