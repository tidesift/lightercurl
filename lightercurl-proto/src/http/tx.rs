//! Transaction submission, lookup, account tx, deposit/withdraw/transfer history, and bridge HTTP
//! operations.

use std::{string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::ids::MAX_BATCH_TX_COUNT;
#[cfg(feature = "serde")]
use lightercurl_types::rest::tx::{
  AccountTxs, BridgeSupportedNetworks, CreateIntentAddressResp, Deposit, DepositHistory,
  EnrichedTx, RespFastWithdraw, RespGetFastBridgeInfo, RespGetFastWithdrawalInfo, RespSendTx,
  RespSendTxBatch, TransferHistory, WithdrawHistory,
};
use lightercurl_types::{
  Decimal, Utf8Bytes,
  enums::TxType,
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
///
/// Weighs `6` from the separate transaction rate-limit bucket.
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
  const WEIGHT: u32 = 6;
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
///
/// A batch counts as one request of weight `6` from the separate transaction rate-limit bucket.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SendTxBatch {
  /// JSON-array-encoded `tx_types` and `tx_infos` strings.
  payload: ReqSendTxBatch,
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
    Ok(Self::new(ReqSendTxBatch::new(types_json, infos_json)))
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
  const WEIGHT: u32 = 6;
  type Output = RespSendTxBatch;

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
  const WEIGHT: u32 = 300;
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
  const WEIGHT: u32 = 50;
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

/// `GET /api/v1/accountTxs` — Lists L2 transactions for an account in ascending sequence order
/// (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountTxs {
  /// Owning account index (`by=account_index`).
  account_index: AccountIndex,
  /// Maximum number of transactions to return (`1..=100`).
  limit: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional sequence index cursor after which transactions are returned.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  index: Option<i64>,
  /// Optional transaction type filters (`types=<u8>` repeated query parameters).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  types: Option<Vec<TxType>>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountTxs {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = AccountTxs;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/accountTxs");
    qb.push_str("by", "account_index");
    qb.push_display("value", self.account_index);
    qb.push_display("limit", self.limit);
    qb.push_opt_display("index", self.index);
    if let Some(types) = self.types.as_deref() {
      for tx_type in types {
        qb.push_display("types", tx_type.as_code());
      }
    }
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, AccountTxs::code, AccountTxs::message)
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
  const WEIGHT: u32 = 300;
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
  const WEIGHT: u32 = 300;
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
  const WEIGHT: u32 = 300;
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
  const WEIGHT: u32 = 300;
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
  const WEIGHT: u32 = 300;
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
  const WEIGHT: u32 = 300;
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

/// `POST /api/v1/fastwithdraw` — Submits a signed transfer to the fast-withdraw pool and specifies
/// the destination Ethereum L1 address (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct FastWithdraw {
  /// JSON-encoded signed transfer `tx_info` string.
  #[view(new(into), get(const = false))]
  tx_info: String,
  /// Destination Ethereum L1 address.
  #[view(get(by = copy))]
  to_address: Address,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for FastWithdraw {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = RespFastWithdraw;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.tx_info.is_empty() {
      return Err(EncodeError::InvalidInput("tx_info must not be empty"));
    }
    let mut form = FormBuilder::new();
    form.push_str("tx_info", self.tx_info.as_str());
    let to_addr = std::format!("{:#x}", self.to_address);
    form.push_str("to_address", to_addr.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/fastwithdraw",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespFastWithdraw::code,
      RespFastWithdraw::message,
    )
  }
}

/// `POST /api/v1/createIntentAddress` — Creates a CCTP bridge deposit intent address on a
/// supported source chain.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct CreateIntentAddress {
  /// Source-chain decimal chain ID string (as listed by `GET /api/v1/deposit/networks`).
  #[view(new(into), get(const = false))]
  chain_id: Utf8Bytes,
  /// Sender wallet Ethereum / EVM address on the source chain.
  #[view(get(by = copy))]
  from_addr: Address,
  /// Deposit amount.
  amount: Decimal,
  /// Optional flag marking deposits originating from an external wallet address.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  is_external_deposit: Option<bool>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for CreateIntentAddress {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = CreateIntentAddressResp;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.chain_id.is_empty() {
      return Err(EncodeError::InvalidInput("chain_id must not be empty"));
    }
    if !self.amount.is_positive() {
      return Err(EncodeError::InvalidInput(
        "amount must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_str("chain_id", self.chain_id.as_str());
    let from_addr = std::format!("{:#x}", self.from_addr);
    form.push_str("from_addr", from_addr.as_str());
    form.push_display("amount", self.amount);
    if let Some(ext) = self.is_external_deposit {
      form.push_bool("is_external_deposit", ext);
    }
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/createIntentAddress",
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
      CreateIntentAddressResp::code,
      CreateIntentAddressResp::message,
    )
  }
}

/// `GET /api/v1/deposit/latest` — Fetches the latest CCTP bridge deposit record and stage for an
/// L1 address.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetLatestDeposit {
  /// Target Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLatestDeposit {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 100;
  type Output = Deposit;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/deposit/latest");
    let hex = std::format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", hex.as_str());
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Deposit::code, Deposit::message)
  }
}
