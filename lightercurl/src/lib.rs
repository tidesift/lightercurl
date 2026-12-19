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

/// Transport-blind Sans-I/O protocol layer for Lighter's API.
pub use lightercurl_proto as proto;
/// Pure Lighter API wire data models.
pub use lightercurl_types as types;
pub use lightercurl_types::{Decimal, Utf8Bytes, enums, error, ids};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use lightercurl_types::{rest, ws as ws_types};
/// Shared HTTP and WebSocket transport layer (`tidecurl-transport`).
#[cfg(all(feature = "std", feature = "transport"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "transport"))))]
pub use tidecurl_transport as transport;

/// Synchronous and asynchronous HTTP clients for Lighter's REST and Explorer APIs.
#[cfg(all(feature = "std", feature = "transport"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "transport"))))]
pub mod http;

/// Synchronous and asynchronous WebSocket clients for Lighter's `/stream` API.
#[cfg(all(feature = "std", feature = "transport", feature = "serde"))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
)]
pub mod ws;

#[cfg(all(feature = "std", feature = "reqwest"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "reqwest"))))]
pub use http::ReqwestHttpClient;
#[cfg(all(feature = "std", feature = "ureq"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "ureq"))))]
pub use http::UreqHttpClient;
#[cfg(all(feature = "std", feature = "transport"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "transport"))))]
pub use http::{AsyncHttpClient, HttpClientError, SyncHttpClient};
#[cfg(all(feature = "std", feature = "tokio-tungstenite", feature = "serde"))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "tokio-tungstenite", feature = "serde")))
)]
pub use ws::TokioTungsteniteWsClient;
#[cfg(all(feature = "std", feature = "tungstenite", feature = "serde"))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "tungstenite", feature = "serde")))
)]
pub use ws::TungsteniteWsClient;
#[cfg(all(feature = "std", feature = "transport", feature = "serde"))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
)]
pub use ws::{AsyncWsClient, SyncWsClient, WsClientError, WsClientOptions};

#[cfg(test)]
mod tests;
