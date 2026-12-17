//! Documented Lighter WebSocket keepalive, subscription, and outbound rate-limit defaults.

/// Default inbound silence duration in milliseconds before scheduling an application `ping`
/// (`60,000` ms, well under Lighter's 2-minute idle disconnect threshold).
pub const DEFAULT_PING_INTERVAL_MS: u64 = 60_000;

/// Default duration in milliseconds to wait for an application `pong` after sending `ping`.
pub const DEFAULT_PONG_TIMEOUT_MS: u64 = 15_000;

/// Maximum number of `market_ids` permitted in a single multi-market `market_stats` or
/// `spot_market_stats` subscription request.
pub const MAX_MARKET_IDS_PER_SUBSCRIPTION: usize = 500;

/// Default maximum concurrent channel subscriptions tracked by a single `WsSession`.
pub const MAX_SUBSCRIPTIONS_PER_CONNECTION: usize = 1_000;

/// Default maximum outbound WebSocket JSON messages per rolling minute.
pub const DEFAULT_MAX_OUTBOUND_MESSAGES_PER_MINUTE: u32 = 120;

/// Rolling outbound WebSocket message rate-limit window in milliseconds (60 seconds).
pub const OUTBOUND_RATE_WINDOW_MS: u64 = 60_000;
