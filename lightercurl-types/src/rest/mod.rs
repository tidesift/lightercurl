//! Pure wire data models for Lighter's REST and Explorer APIs.

/// Account, position, asset, pool, API key, read-only token, nonce, and order models.
pub mod account;
/// Binary options events, operator market slots, binary options PnL, and up/down candle models.
pub mod binary_options;
/// Explorer API block, batch, market, and log models.
pub mod explorer;
/// LIT fee-credit lease option and account lease models.
pub mod fee_credits;
/// Guild discovery, membership, leaderboard, and guild duel models.
pub mod guilds;
/// Exchange metrics, execution statistics, partner statistics, oracle info, and token list models.
pub mod info;
/// Order-book metadata, depth, trade, candlestick, funding, and asset models.
pub mod market;
/// Account notification history models.
pub mod notifications;
/// Points leaderboard and live points total models.
pub mod points;
/// Referral code, kickback, referral points, referral statistics, and user referral models.
pub mod referral;
/// Request-for-quote (RFQ) metadata, response, entry, and list models.
pub mod rfq;
/// System status, rollup height, configuration, L1 metadata, fee tiers, and announcements.
pub mod system;
/// Signed L2 transaction payloads, submission envelopes, and bridge/transfer histories.
pub mod tx;
