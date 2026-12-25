//! Transport-blind authentication token and two-phase transaction signing boundaries.
//!
//! This module defines the Sans-I/O traits and value types connecting protocol operations to an
//! external signer or authentication provider without bundling cryptographic implementations.

use std::string::String;

use lightercurl_types::{
  Utf8Bytes,
  enums::TxType,
  ids::{AccountIndex, ApiKeyIndex, ChainId, Nonce},
  rest::tx::ReqSendTx,
  ws::WsSendTxData,
};
use vitrina::View;

use crate::error::EncodeError;

const INVALID_AUTH_TOKEN_MSG: &str =
  "auth token must be non-empty and free of whitespace or control characters";

/// Opaque Lighter authentication token (`"{deadline_unix_s}:{account_index}:{api_key_index}:{sig_hex}"`).
///
/// Used in the HTTP `Authorization` header on private REST endpoints, in the WebSocket handshake
/// (`Authorization` header or `?auth=` query parameter), and in private WebSocket `subscribe`
/// frames.
///
/// Always prints `AuthToken([REDACTED])` in [`Debug`](core::fmt::Debug) output so logging a
/// request or operation never leaks credentials.
///
/// Converting via `From<&str>`, `From<String>`, or `From<Utf8Bytes>` performs no validation; the
/// token is validated when a request is encoded (via
/// [`EncodedRequest::with_auth_token`](crate::http::EncodedRequest::with_auth_token) or form-field
/// encoding). Call [`AuthToken::try_new`] to validate eagerly.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(const = false, attrs(inline)))]
pub struct AuthToken {
  /// Raw token string (redacted in `Debug` output).
  #[view(get(rename = as_str), into(rename = into_inner, attrs(inline)))]
  token: Utf8Bytes,
}

impl AuthToken {
  /// Validates and wraps a non-empty Lighter authentication token string.
  ///
  /// Returns [`EncodeError::InvalidInput`] if `token` is empty or contains whitespace or control
  /// characters.
  pub fn try_new(token: impl Into<Self>) -> Result<Self, EncodeError> {
    let token = token.into();
    match token.validate_for_request() {
      Ok(()) => Ok(token),
      Err(EncodeError::MissingAuth) => Err(EncodeError::InvalidInput(INVALID_AUTH_TOKEN_MSG)),
      Err(err) => Err(err),
    }
  }

  /// Validates this token for request encoding: empty returns [`EncodeError::MissingAuth`], while
  /// whitespace or control characters return the same [`EncodeError::InvalidInput`] as
  /// [`Self::try_new`].
  pub(crate) fn validate_for_request(&self) -> Result<(), EncodeError> {
    let s = self.token.as_str();
    if s.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if s.chars().any(|c| c.is_control() || c.is_whitespace()) {
      return Err(EncodeError::InvalidInput(INVALID_AUTH_TOKEN_MSG));
    }
    Ok(())
  }

  /// Returns the underlying token as an owned `Utf8Bytes` clone.
  #[inline]
  pub fn to_utf8_bytes(&self) -> Utf8Bytes {
    self.token.clone()
  }
}

impl From<&str> for AuthToken {
  /// Wraps a token string slice without validating it; validation runs when a request is encoded.
  /// Use [`AuthToken::try_new`] for eager validation.
  #[inline]
  fn from(token: &str) -> Self {
    Self {
      token: Utf8Bytes::copy_from_str(token),
    }
  }
}

impl From<String> for AuthToken {
  /// Wraps an owned token string without validating it; validation runs when a request is encoded.
  /// Use [`AuthToken::try_new`] for eager validation.
  #[inline]
  fn from(token: String) -> Self {
    Self {
      token: tidecurl_utils::utf8_from_string(token),
    }
  }
}

impl From<Utf8Bytes> for AuthToken {
  /// Wraps a [`Utf8Bytes`] token without validating it; validation runs when a request is encoded.
  /// Use [`AuthToken::try_new`] for eager validation.
  #[inline]
  fn from(token: Utf8Bytes) -> Self {
    Self { token }
  }
}

impl core::fmt::Debug for AuthToken {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.write_str("AuthToken([REDACTED])")
  }
}

/// Caller-supplied authentication token provider seam.
///
/// Implementations may mint fresh tokens with a local signer, cache tokens until near expiry, or
/// retrieve tokens from an external KMS/auth service.
pub trait AuthTokenSource {
  /// Returns a valid [`AuthToken`] at Unix timestamp `now_sec`.
  fn auth_token(&mut self, now_sec: i64) -> Result<AuthToken, EncodeError>;
}

/// Unsigned transaction context passed across the two-phase [`TxSigner`] boundary.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SignTxRequest {
  /// Target Lighter chain ID (`304`, `300`, or `466324`).
  chain_id: ChainId,
  /// Owning account index.
  account_index: AccountIndex,
  /// Delegated API key index (`0..=254`).
  api_key_index: ApiKeyIndex,
  /// Allocated transaction nonce.
  nonce: Nonce,
  /// Transaction expiration timestamp in Unix milliseconds.
  expired_at_ms: i64,
  /// Lighter L2 transaction type discriminant.
  tx_type: TxType,
  /// Canonical JSON-encoded unsigned `tx_info` payload.
  #[view(new(into), get(const = false))]
  unsigned_tx_info: String,
  /// Optional price-protection flag forwarded on `sendTx`.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  price_protection: Option<bool>,
}

/// Pre-signed Lighter L2 transaction ready for REST (`POST /api/v1/sendTx`) or WebSocket
/// (`jsonapi/sendtx`) submission.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SignedTx {
  /// Lighter L2 transaction type discriminant.
  tx_type: TxType,
  /// JSON-encoded signed `tx_info` payload (carrying the signature field).
  #[view(new(into), get(const = false))]
  tx_info: String,
  /// Optional price-protection flag.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  price_protection: Option<bool>,
}

impl SignedTx {
  /// Converts this signed transaction into a REST [`ReqSendTx`] payload.
  #[inline]
  pub fn into_rest_request(self) -> ReqSendTx {
    let req = ReqSendTx::new(self.tx_type, self.tx_info);
    match self.price_protection {
      Some(pp) => req.with_price_protection(pp),
      None => req,
    }
  }

  /// Converts this signed transaction into a WebSocket [`WsSendTxData`] payload.
  #[inline]
  pub fn into_ws_request(self, id: Option<Utf8Bytes>) -> WsSendTxData {
    let mut data = WsSendTxData::new(self.tx_type, self.tx_info);
    if let Some(id) = id {
      data = data.with_id(id);
    }
    if let Some(pp) = self.price_protection {
      data = data.with_price_protection(pp);
    }
    data
  }
}

/// Synchronous transaction signing seam for external or future local signers.
///
/// Async callers (such as browser wallets, HSMs, or remote signers) can inspect
/// [`SignTxRequest`] directly and construct [`SignedTx`] out of band without implementing this
/// trait.
pub trait TxSigner {
  /// Signs `request` and returns a wire-ready [`SignedTx`].
  fn sign_tx(&mut self, request: &SignTxRequest) -> Result<SignedTx, EncodeError>;
}
