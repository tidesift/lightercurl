//! Request-for-quote (RFQ) HTTP operations (`rfq/create`, `rfq/get`, `rfq/list`, `rfq/respond`,
//! `rfq/update`).

use std::string::String;

#[cfg(feature = "serde")]
use lightercurl_types::rest::rfq::{
  RespCreateRfq, RespGetRfq, RespListRfqs, RespRespondToRfq, RespUpdateRfq, RfqMetadata,
};
use lightercurl_types::{
  Decimal, Utf8Bytes,
  enums::{RfqDirection, RfqResponseStatus, RfqStatus, RfqUpdateStatus},
  ids::{AccountIndex, MarketId},
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod, Venue},
};

/// Requested RFQ size for `POST /api/v1/rfq/create`: either a base-asset amount (`base_amount`) or
/// a quote-asset notional (`quote_amount`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline))
)]
pub enum RfqAmount {
  /// Size denominated in base asset units (`base_amount`).
  Base(Decimal),
  /// Size denominated in quote asset units (`quote_amount`).
  Quote(Decimal),
}

/// `POST /api/v1/rfq/create` — Submits a new request for quote (authenticated).
///
/// Weighs `800` on Lighter and `300` on Lighter on Robinhood Chain. Redacts
/// [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct CreateRfq {
  /// Target market ID (`market_index`).
  market_index: MarketId,
  /// Requested size in base or quote units (mutually exclusive on the wire).
  amount: RfqAmount,
  /// RFQ side (`RfqDirection::Sell` = `0` or `RfqDirection::Buy` = `1`; `Hidden` is rejected).
  direction: RfqDirection,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional JSON-encoded `RfqMetadata` string carrying pricing hints.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  metadata: Option<String>,
}

impl CreateRfq {
  /// Constructs an RFQ sized in base-asset units (`base_amount`).
  #[inline]
  pub fn by_base_amount(
    market_index: MarketId,
    base_amount: Decimal,
    direction: RfqDirection,
    auth_token: impl Into<Utf8Bytes>,
  ) -> Self {
    Self::new(
      market_index,
      RfqAmount::Base(base_amount),
      direction,
      auth_token,
    )
  }

  /// Constructs an RFQ sized in quote-asset notional (`quote_amount`).
  #[inline]
  pub fn by_quote_amount(
    market_index: MarketId,
    quote_amount: Decimal,
    direction: RfqDirection,
    auth_token: impl Into<Utf8Bytes>,
  ) -> Self {
    Self::new(
      market_index,
      RfqAmount::Quote(quote_amount),
      direction,
      auth_token,
    )
  }

  /// Serializes `metadata` as a JSON object string and attaches it to the request.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  pub fn with_metadata_struct(self, metadata: &RfqMetadata) -> Result<Self, EncodeError> {
    let json = serde_json::to_string(metadata)?;
    Ok(self.with_metadata(json))
  }
}

impl core::fmt::Debug for CreateRfq {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("CreateRfq")
      .field("market_index", &self.market_index)
      .field("amount", &self.amount)
      .field("direction", &self.direction)
      .field("auth_token", &"[REDACTED]")
      .field("metadata", &self.metadata)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for CreateRfq {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 800;
  type Output = RespCreateRfq;

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    match venue {
      Venue::Lighter => Self::WEIGHT,
      Venue::Robinhood => 300,
    }
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.market_index.is_nil() {
      return Err(EncodeError::InvalidInput("market_index must not be nil"));
    }
    if self.direction == RfqDirection::Hidden {
      return Err(EncodeError::InvalidInput(
        "direction must be Sell (0) or Buy (1) when creating an RFQ",
      ));
    }
    if let Some(meta) = self.metadata.as_deref()
      && meta.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "metadata must not be empty when Some",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("market_index", self.market_index);
    match self.amount {
      RfqAmount::Base(amount) => {
        if !amount.is_positive() {
          return Err(EncodeError::InvalidInput(
            "base_amount must be greater than zero",
          ));
        }
        form.push_display("base_amount", amount);
      }
      RfqAmount::Quote(amount) => {
        if !amount.is_positive() {
          return Err(EncodeError::InvalidInput(
            "quote_amount must be greater than zero",
          ));
        }
        form.push_display("quote_amount", amount);
      }
    }
    form.push_display("direction", self.direction.as_code());
    if let Some(metadata) = self.metadata.as_deref() {
      form.push_str("metadata", metadata);
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/rfq/create",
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
      RespCreateRfq::code,
      RespCreateRfq::message,
    )
  }
}

/// `GET /api/v1/rfq/get` — Fetches a single RFQ by ID (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetRfq {
  /// Identifier returned when the RFQ was created.
  rfq_id: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetRfq {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetRfq")
      .field("rfq_id", &self.rfq_id)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetRfq {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetRfq;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.rfq_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "rfq_id must be greater than zero",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/rfq/get");
    qb.push_display("rfq_id", self.rfq_id);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, RespGetRfq::code, RespGetRfq::message)
  }
}

/// `GET /api/v1/rfq/list` — Lists paginated RFQs with optional account and status filters
/// (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct ListRfqs {
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional requesting account index filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  account_index: Option<AccountIndex>,
  /// Optional RFQ status filter (`opened`, `order_created`, or `closed`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  status: Option<RfqStatus>,
  /// Optional opaque pagination cursor from the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional maximum number of records to return (server default `20`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
}

impl core::fmt::Debug for ListRfqs {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("ListRfqs")
      .field("auth_token", &"[REDACTED]")
      .field("account_index", &self.account_index)
      .field("status", &self.status)
      .field("cursor", &self.cursor)
      .field("limit", &self.limit)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for ListRfqs {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespListRfqs;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/rfq/list");
    qb.push_opt_display("account_index", self.account_index);
    qb.push_opt_str("status", self.status.as_ref().map(RfqStatus::as_str));
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_display("limit", self.limit);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, RespListRfqs::code, RespListRfqs::message)
  }
}

/// `POST /api/v1/rfq/respond` — Records a market maker's response to an RFQ (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RespondToRfq {
  /// Target RFQ identifier.
  rfq_id: i64,
  /// Market-maker response status (`acknowledged`, `liquidity_provided`, or `not_interested`).
  status: RfqResponseStatus,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for RespondToRfq {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("RespondToRfq")
      .field("rfq_id", &self.rfq_id)
      .field("status", &self.status)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for RespondToRfq {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespRespondToRfq;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.rfq_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "rfq_id must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("rfq_id", self.rfq_id);
    form.push_str("status", self.status.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/rfq/respond",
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
      RespRespondToRfq::code,
      RespRespondToRfq::message,
    )
  }
}

/// `POST /api/v1/rfq/update` — Updates an RFQ's lifecycle status (`order_created` or `closed`,
/// authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct UpdateRfq {
  /// Target RFQ identifier.
  rfq_id: i64,
  /// New RFQ lifecycle status (`order_created` or `closed`).
  status: RfqUpdateStatus,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for UpdateRfq {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("UpdateRfq")
      .field("rfq_id", &self.rfq_id)
      .field("status", &self.status)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UpdateRfq {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespUpdateRfq;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.rfq_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "rfq_id must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("rfq_id", self.rfq_id);
    form.push_str("status", self.status.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/rfq/update",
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
      RespUpdateRfq::code,
      RespUpdateRfq::message,
    )
  }
}
