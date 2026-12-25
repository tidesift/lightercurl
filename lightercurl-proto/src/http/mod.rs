//! Transport-blind HTTP operations, request encoding, and response decoding for Lighter.

/// Typed Lighter account, pool, nonce, API key, read-only token, and order query operations.
pub mod account;
/// Typed Lighter binary-options event, operator market, binary-options PnL, and up/down candle
/// operations.
pub mod binary_options;
/// Encoded HTTP request bodies and RFC 3986 query/form encoders.
pub mod body;
/// Pluggable JSON wire codecs and Lighter error-envelope decoders.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod codec;
/// Typed Lighter Explorer API operations (`/blocks`, `/batches`, `/logs`, `/markets`, `/accounts`,
/// `/search`, `/stats/tx`, `/total`).
pub mod explorer;
/// Typed Lighter fee-credit lease operations (`/leaseOptions`, `/leases`, `/litLease`).
pub mod fee_credits;
/// Typed Lighter guild discovery, membership, leaderboard, and guild duel operations.
pub mod guilds;
/// Typed Lighter exchange metrics, execution stats, partner stats, oracle info, and token list
/// operations.
pub mod info;
/// Typed Lighter market data, orderbook, trade, candle, and funding operations.
pub mod market;
/// Typed Lighter notification acknowledgement and history operations.
pub mod notifications;
/// Core `EncodedRequest` value type, `Authenticated` wrapper, and `HttpOperation` trait.
pub mod operation;
/// Typed Lighter on Robinhood Chain points leaderboard and live points operations.
pub mod points;
/// Typed Lighter referral code, kickback, referral points, referral stats, and user referral
/// operations.
pub mod referral;
/// Typed Lighter request-for-quote (RFQ) operations (`/rfq/create`, `/rfq/get`, `/rfq/list`,
/// `/rfq/respond`, `/rfq/update`).
pub mod rfq;
/// Typed Lighter system, height, config, fee tier, announcement, and testnet faucet operations.
pub mod system;
/// Typed Lighter transaction submission, lookup, account tx, deposit/withdraw/transfer, and bridge operations.
pub mod tx;

pub use body::{EncodedBody, FormBuilder, QueryBuilder};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use codec::{
  DefaultJsonCodec, JsonCodec, SerdeJson, decode_enveloped_response,
  decode_enveloped_response_with, decode_explorer_response, decode_explorer_response_with,
  decode_json, decode_json_with, decode_lighter_response, decode_lighter_response_with,
  encode_json, encode_json_with,
};
pub use operation::{
  AUTHORIZATION_HEADER, Authenticated, EncodedRequest, FORM_CONTENT_TYPE, HttpOperation,
  JSON_CONTENT_TYPE,
};
