//! Transport-blind Sans-I/O WebSocket session state machine, codecs, and L2 order-book applier.

/// Deterministic incremental L2 order-book state applier for Lighter's `order_book` channel.
pub mod book;
/// JSON text frame encoders and decoders for Lighter WebSocket messages.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod codec;
/// Documented Lighter WebSocket keepalive, subscription, and rate-limit defaults.
pub mod limits;
/// Deterministic Sans-I/O WebSocket session state machine (`WsSession`).
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod session;

pub use book::{L2BookError, L2BookState, L2ChannelMismatch, L2NonceGap};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use codec::{decode_ws_message, decode_ws_message_str, encode_ws_request};
pub use limits::{
  DEFAULT_MAX_OUTBOUND_MESSAGES_PER_MINUTE, DEFAULT_PING_INTERVAL_MS, DEFAULT_PONG_TIMEOUT_MS,
  MAX_MARKET_IDS_PER_SUBSCRIPTION, MAX_SUBSCRIPTIONS_PER_CONNECTION, OUTBOUND_RATE_WINDOW_MS,
};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use session::{
  SubscriptionState, WsEvent, WsOutboundKind, WsOutboundMessage, WsSession, WsSessionConfig,
};
