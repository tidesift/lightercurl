//! Transport-blind HTTP operations, request encoding, and response decoding for Lighter.

/// Typed Lighter account, pool, nonce, API key, read-only token, and order query operations.
pub mod account;
/// Encoded HTTP request bodies and RFC 3986 query/form encoders.
pub mod body;
/// Pluggable JSON wire codecs and Lighter error-envelope decoders.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod codec;
/// Typed Lighter Explorer API operations (`/blocks`, `/batches`, `/logs`, `/markets`, `/accounts`).
pub mod explorer;
/// Typed Lighter market data, orderbook, trade, candle, and funding operations.
pub mod market;
/// Core `EncodedRequest` value type, `Authenticated` wrapper, and `HttpOperation` trait.
pub mod operation;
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
