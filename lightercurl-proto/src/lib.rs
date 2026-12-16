#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), not(test), feature = "alloc"))]
extern crate alloc as std;

#[cfg(all(not(feature = "std"), test))]
#[allow(unused_extern_crates, reason = "unit tests use std in no_std builds")]
extern crate std;

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pure Lighter API wire data models.
pub use lightercurl_types as types;

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
pub(crate) fn utf8_from_string(s: std::string::String) -> lightercurl_types::Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    lightercurl_types::Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    lightercurl_types::Utf8Bytes::copy_from_str(s.as_str())
  }
}

/// Transport-blind authentication token and two-phase transaction signing boundaries.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod auth;
/// Configurable and validated endpoint URLs for official and custom Lighter deployments.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod endpoints;
/// Protocol encoding, response decoding, and endpoint configuration errors.
pub mod error;
/// Transport-blind HTTP operations, request encoding, and response decoding.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod http;
/// Lighter deployment venues, network environments, hosts, paths, and chain IDs.
pub mod network;
/// Deterministic per-API-key nonce state machine and multi-key pool.
pub mod nonce;
/// Deterministic rolling-window rate-limit budget tracker.
pub mod rate_limit;
/// Transport-blind WebSocket session state machine, codecs, and L2 order-book applier.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod ws;

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use auth::{AuthToken, AuthTokenSource, SignTxRequest, SignedTx, TxSigner};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use endpoints::{EndpointOptions, Endpoints};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use error::HttpStatusError;
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use error::JsonError;
pub use error::{
  DecodeError, EncodeError, EndpointConfigError, EndpointUrlField, InvalidEndpointUrlReason,
};
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use http::{DefaultJsonCodec, JsonCodec, SerdeJson};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use http::{EncodedBody, EncodedRequest, HttpOperation};
pub use network::{
  EndpointKind, Environment, HttpMethod, LIGHTER_MAINNET_EXPLORER_URL, LIGHTER_MAINNET_REST_URL,
  LIGHTER_MAINNET_WS_URL, LIGHTER_TESTNET_EXPLORER_URL, LIGHTER_TESTNET_REST_URL,
  LIGHTER_TESTNET_WS_URL, Network, ROBINHOOD_MAINNET_EXPLORER_URL, ROBINHOOD_MAINNET_REST_URL,
  ROBINHOOD_MAINNET_WS_URL, ROBINHOOD_TESTNET_EXPLORER_URL, ROBINHOOD_TESTNET_REST_URL,
  ROBINHOOD_TESTNET_WS_URL, Venue, WS_STREAM_PATH,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use nonce::KeyNoncePool;
pub use nonce::{
  NonceError, NonceOutcome, NonceRecoveryAction, NonceSlotKey, OptimisticNonceState,
};
pub use rate_limit::{
  DEFAULT_PREMIUM_WEIGHT_LIMIT, DEFAULT_STANDARD_WEIGHT_LIMIT, DEFAULT_WINDOW_MS, RateLimitBudget,
  RateLimitConfig,
};

#[cfg(test)]
mod tests;
