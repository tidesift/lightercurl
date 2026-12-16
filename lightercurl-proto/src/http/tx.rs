//! Transaction submission, lookup, deposit/withdraw/transfer history, and bridge HTTP operations.

use std::string::String;
#[cfg(feature = "serde")]
use std::vec::Vec;

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::ids::MAX_BATCH_TX_COUNT;
#[cfg(feature = "serde")]
use lightercurl_types::rest::tx::{
  BridgeSupportedNetworks, DepositHistory, EnrichedTx, RespGetFastBridgeInfo,
  RespGetFastWithdrawalInfo, RespSendTx, RespSendTxBatch, TransferHistory, WithdrawHistory,
};
use lightercurl_types::{
  Utf8Bytes,
  ids::AccountIndex,
  rest::tx::{ReqSendTx, ReqSendTxBatch},
};
use vitrina::View;

use crate::auth::SignedTx;
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `POST /api/v1/sendTx` — Submits a single signed L2 transaction as form-encoded fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SendTx {
  /// Signed transaction fields (`tx_type`, `tx_info`, optional `price_protection`).
  payload: ReqSendTx,
}

impl From<ReqSendTx> for SendTx {
  #[inline]
  fn from(payload: ReqSendTx) -> Self {
    Self::new(payload)
  }
}

impl From<SignedTx> for SendTx {
  #[inline]
  fn from(tx: SignedTx) -> Self {
    Self::new(tx.into_rest_request())
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SendTx {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 1;
  type Output = RespSendTx;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.payload.tx_info().is_empty() {
      return Err(EncodeError::InvalidInput("tx_info must not be empty"));
    }
    let mut form = FormBuilder::new();
    form.push_display("tx_type", self.payload.tx_type().as_code());
    form.push_str("tx_info", self.payload.tx_info());
    if let Some(pp) = self.payload.price_protection() {
      form.push_bool("price_protection", pp);
    }
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/sendTx",
      FORM_CONTENT_TYPE,
      form.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, RespSendTx::code, RespSendTx::message)
  }
}

/// `POST /api/v1/sendTxBatch` — Submits up to 50 signed L2 transactions in one form-encoded batch.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SendTxBatch {
  /// JSON-array-encoded `tx_types` and `tx_infos` strings.
  payload: ReqSendTxBatch,
  /// Effective transaction count used for rate-limit weight scaling (defaults to `1`).
  #[view(new(init(value = 1)), with(const, attrs(inline)))]
  tx_count: u32,
}

impl SendTxBatch {
  /// Builds a validated batch operation from 1..=50 [`SignedTx`] entries.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  pub fn from_signed_txs(txs: &[SignedTx]) -> Result<Self, EncodeError> {
    if txs.is_empty() {
      return Err(EncodeError::InvalidInput(
        "sendTxBatch requires at least 1 transaction",
      ));
    }
    if txs.len() > MAX_BATCH_TX_COUNT {
      return Err(EncodeError::InvalidInput(
        "sendTxBatch exceeds MAX_BATCH_TX_COUNT (50)",
      ));
    }
    let mut tx_types = Vec::with_capacity(txs.len());
    let mut tx_infos = Vec::with_capacity(txs.len());
    for tx in txs {
      if tx.tx_info().is_empty() {
        return Err(EncodeError::InvalidInput("tx_info must not be empty"));
      }
      tx_types.push(tx.tx_type().as_code());
      tx_infos.push(tx.tx_info());
    }
    let types_json = serde_json::to_string(&tx_types)?;
    let infos_json = serde_json::to_string(&tx_infos)?;
    Ok(Self {
      payload: ReqSendTxBatch::new(types_json, infos_json),
      tx_count: txs.len() as u32,
    })
  }
}

impl From<ReqSendTxBatch> for SendTxBatch {
  #[inline]
  fn from(payload: ReqSendTxBatch) -> Self {
    Self::new(payload)
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SendTxBatch {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 1;
  type Output = RespSendTxBatch;

  #[inline]
  fn weight(&self) -> u32 {
    self.tx_count.max(1)
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.payload.tx_types().is_empty() || self.payload.tx_infos().is_empty() {
      return Err(EncodeError::InvalidInput(
        "tx_types and tx_infos must not be empty",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_str("tx_types", self.payload.tx_types());
    form.push_str("tx_infos", self.payload.tx_infos());
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/sendTxBatch",
      FORM_CONTENT_TYPE,
      form.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespSendTxBatch::code,
      RespSendTxBatch::message,
    )
  }
}

/// Selector for `GET /api/v1/tx` (`by=hash` or `by=sequence_index`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum TxLookup {
  /// Look up a transaction by L2 transaction hash hex string.
  Hash(Utf8Bytes),
  /// Look up a transaction by sequencer global sequence index.
  SequenceIndex(i64),
}

/// `GET /api/v1/tx` — Fetches an L2 transaction record by hash or sequence index.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetTx {
  /// Transaction lookup selector.
  lookup: TxLookup,
}

impl GetTx {
  /// Looks up a transaction by its L2 hash string.
  #[inline]
  pub fn by_hash(hash: impl Into<Utf8Bytes>) -> Self {
    Self::new(TxLookup::Hash(hash.into()))
  }

  /// Looks up a transaction by its sequence index.
  #[inline]
  pub const fn by_sequence_index(sequence_index: i64) -> Self {
    Self {
      lookup: TxLookup::SequenceIndex(sequence_index),
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetTx {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = EnrichedTx;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/tx");
    match &self.lookup {
      TxLookup::Hash(hash) => {
        if hash.is_empty() {
          return Err(EncodeError::InvalidInput("tx hash must not be empty"));
        }
        qb.push_str("by", "hash");
        qb.push_str("value", hash.as_str());
      }
      TxLookup::SequenceIndex(seq) => {
        qb.push_str("by", "sequence_index");
        qb.push_display("value", seq);
      }
    }
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/txFromL1TxHash` — Resolves an L2 transaction from an Ethereum L1 transaction hash.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetTxFromL1TxHash {
  /// Ethereum L1 transaction hash (`0x`-prefixed 66-char hex).
  #[view(new(into), get(const = false))]
  l1_tx_hash: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetTxFromL1TxHash {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = EnrichedTx;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.l1_tx_hash.is_empty() {
      return Err(EncodeError::InvalidInput("l1_tx_hash must not be empty"));
    }
    let mut qb = QueryBuilder::new("/api/v1/txFromL1TxHash");
    qb.push_str("hash", self.l1_tx_hash.as_str());
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/deposit/history` — Fetches L1 -> L2 deposit history for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetDepositHistory {
  /// Owning account index.
  account_index: AccountIndex,
  /// L1 Ethereum address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional status filter (`"all"`, `"pending"`, `"completed"`, `"failed"`, `"claimable"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  filter: Option<String>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetDepositHistory {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = DepositHistory;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/deposit/history");
    qb.push_display("account_index", self.account_index);
    let addr = std::format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", addr.as_str());
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_str("filter", self.filter.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      DepositHistory::code,
      DepositHistory::message,
    )
  }
}

/// `GET /api/v1/withdraw/history` — Fetches L2 -> L1 withdrawal history for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetWithdrawHistory {
  /// Owning account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional filter (`"all"`, `"secure"`, `"fast"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  filter: Option<String>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetWithdrawHistory {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = WithdrawHistory;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/withdraw/history");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_str("filter", self.filter.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      WithdrawHistory::code,
      WithdrawHistory::message,
    )
  }
}

/// `GET /api/v1/transfer/history` — Fetches internal L2 transfer history for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetTransferHistory {
  /// Owning account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetTransferHistory {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = TransferHistory;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/transfer/history");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      TransferHistory::code,
      TransferHistory::message,
    )
  }
}

/// `GET /api/v1/deposit/networks` — Lists supported L1/L2 bridge deposit networks.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetBridgeSupportedNetworks;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetBridgeSupportedNetworks {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = BridgeSupportedNetworks;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/deposit/networks",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      BridgeSupportedNetworks::code,
      BridgeSupportedNetworks::message,
    )
  }
}

/// `GET /api/v1/fastbridge/info` — Fetches fast-bridge pool address and deposit limits.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetFastBridgeInfo;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetFastBridgeInfo {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = RespGetFastBridgeInfo;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/fastbridge/info",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetFastBridgeInfo::code,
      RespGetFastBridgeInfo::message,
    )
  }
}

/// `GET /api/v1/fastwithdraw/info` — Fetches fast-withdrawal limits and pool destination (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetFastWithdrawalInfo {
  /// Owning account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetFastWithdrawalInfo {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = RespGetFastWithdrawalInfo;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/fastwithdraw/info");
    qb.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetFastWithdrawalInfo::code,
      RespGetFastWithdrawalInfo::message,
    )
  }
}
