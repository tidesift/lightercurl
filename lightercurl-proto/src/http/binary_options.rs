//! Binary options event, operator market slot, binary options PnL, and up/down candle HTTP
//! operations (Lighter Core).

#[cfg(feature = "serde")]
use core::fmt::Write as _;
use std::{string::String, vec::Vec};

#[cfg(feature = "serde")]
use lightercurl_types::rest::{
  binary_options::{
    RespCreateEvent, RespGetBoPnL, RespGetEvents, RespGetOperatorMarkets, RespGetUpDownCandles,
    RespRegisterEventOrderBook,
  },
  system::ResultCode,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::{EventKind, EventSortBy, UpDownCandleResolution},
  ids::{AccountIndex, MarketId},
};
use vitrina::View;

use crate::http::market::SortDirection;
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `POST /api/v1/event/create` — Creates a binary-options event (Lighter Core, binary-options slot
/// operators only).
///
/// An operator authentication token may be supplied via
/// [`HttpOperation::authenticated`](crate::http::HttpOperation::authenticated) (sending the
/// `Authorization` header) or via [`with_auth`](Self::with_auth) (sending the `auth` form field).
/// Read-only tokens are rejected by the server. Redacts [`auth`](Self::auth) in
/// [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct CreateEvent {
  /// Operator account index creating the event.
  account_index: AccountIndex,
  /// Event title (maximum 100 characters).
  #[view(new(into), get(const = false))]
  title: Utf8Bytes,
  /// Observation window start timestamp in Unix milliseconds (not the trading window).
  start_at_ms: i64,
  /// Observation window end timestamp in Unix milliseconds (must be strictly after `start_at_ms`).
  end_at_ms: i64,
  /// Optional authentication token sent in the `auth` form field as an alternative to the
  /// `Authorization` header.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  auth: Option<Utf8Bytes>,
  /// Optional event description (maximum 500 characters).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  description: Option<String>,
  /// Optional series tag (maximum 100 characters; required by the server for `recurrent` events).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  tag: Option<Utf8Bytes>,
  /// Optional event category (`one_off` or `recurrent`; server default `one_off`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  event_kind: Option<EventKind>,
  /// Optional recurrence period in seconds (`0` for `one_off`; positive for `recurrent`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  recurrence_period_seconds: Option<i32>,
  /// Optional JSON object string carrying operator-defined metadata (maximum 16 KiB).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  metadata: Option<String>,
}

impl core::fmt::Debug for CreateEvent {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("CreateEvent")
      .field("account_index", &self.account_index)
      .field("title", &self.title)
      .field("start_at_ms", &self.start_at_ms)
      .field("end_at_ms", &self.end_at_ms)
      .field("auth", &self.auth.as_ref().map(|_| "[REDACTED]"))
      .field("description", &self.description)
      .field("tag", &self.tag)
      .field("event_kind", &self.event_kind)
      .field("recurrence_period_seconds", &self.recurrence_period_seconds)
      .field("metadata", &self.metadata)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for CreateEvent {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespCreateEvent;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(auth) = self.auth.as_ref()
      && auth.is_empty()
    {
      return Err(EncodeError::MissingAuth);
    }
    if self.title.is_empty() {
      return Err(EncodeError::InvalidInput("title must not be empty"));
    }
    if self.end_at_ms <= self.start_at_ms {
      return Err(EncodeError::InvalidInput(
        "end_at_ms must be strictly greater than start_at_ms",
      ));
    }
    if let Some(period) = self.recurrence_period_seconds
      && period < 0
    {
      return Err(EncodeError::InvalidInput(
        "recurrence_period_seconds must be non-negative",
      ));
    }
    if self.event_kind == Some(EventKind::Recurrent)
      && self.recurrence_period_seconds.is_some_and(|p| p <= 0)
    {
      return Err(EncodeError::InvalidInput(
        "recurrence_period_seconds must be positive for recurrent events",
      ));
    }
    let mut form = FormBuilder::new();
    if let Some(auth) = self.auth.as_ref() {
      form.push_str("auth", auth.as_str());
    }
    form.push_display("account_index", self.account_index);
    form.push_str("title", self.title.as_str());
    if let Some(description) = self.description.as_deref() {
      form.push_str("description", description);
    }
    if let Some(tag) = self.tag.as_ref() {
      form.push_str("tag", tag.as_str());
    }
    if let Some(kind) = self.event_kind {
      form.push_str("event_kind", kind.as_str());
    }
    if let Some(period) = self.recurrence_period_seconds {
      form.push_display("recurrence_period_seconds", period);
    }
    form.push_display("start_at", self.start_at_ms);
    form.push_display("end_at", self.end_at_ms);
    if let Some(metadata) = self.metadata.as_deref() {
      form.push_str("metadata", metadata);
    }
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/event/create",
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
      RespCreateEvent::code,
      RespCreateEvent::message,
    )
  }
}

/// `POST /api/v1/event/registerOrderBook` — Registers an already deployed binary-options order
/// book to an event (Lighter Core, event creator and market operator only).
///
/// An operator authentication token may be supplied via
/// [`HttpOperation::authenticated`](crate::http::HttpOperation::authenticated) or via
/// [`with_auth`](Self::with_auth). Redacts [`auth`](Self::auth) in [`Debug`](core::fmt::Debug)
/// output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RegisterEventOrderBook {
  /// Operator and event-creator account index.
  account_index: AccountIndex,
  /// Target event identifier.
  event_id: i64,
  /// Deployed binary-options market ID (`market_id`) to register.
  market_index: MarketId,
  /// Optional authentication token sent in the `auth` form field.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  auth: Option<Utf8Bytes>,
}

impl core::fmt::Debug for RegisterEventOrderBook {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("RegisterEventOrderBook")
      .field("account_index", &self.account_index)
      .field("event_id", &self.event_id)
      .field("market_index", &self.market_index)
      .field("auth", &self.auth.as_ref().map(|_| "[REDACTED]"))
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for RegisterEventOrderBook {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespRegisterEventOrderBook;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(auth) = self.auth.as_ref()
      && auth.is_empty()
    {
      return Err(EncodeError::MissingAuth);
    }
    if self.event_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "event_id must be greater than zero",
      ));
    }
    if self.market_index.is_nil() {
      return Err(EncodeError::InvalidInput("market_index must not be nil"));
    }
    let mut form = FormBuilder::new();
    if let Some(auth) = self.auth.as_ref() {
      form.push_str("auth", auth.as_str());
    }
    form.push_display("account_index", self.account_index);
    form.push_display("event_id", self.event_id);
    form.push_display("market_index", self.market_index);
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/event/registerOrderBook",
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
      RespRegisterEventOrderBook::code,
      RespRegisterEventOrderBook::message,
    )
  }
}

/// `POST /api/v1/event/update` — Replaces event details as its creator without changing market
/// bindings (Lighter Core).
///
/// An operator authentication token may be supplied via
/// [`HttpOperation::authenticated`](crate::http::HttpOperation::authenticated) or via
/// [`with_auth`](Self::with_auth). Redacts [`auth`](Self::auth) in [`Debug`](core::fmt::Debug)
/// output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct UpdateEvent {
  /// Event identifier to update.
  event_id: i64,
  /// Creator account index.
  account_index: AccountIndex,
  /// Replacement event title (maximum 100 characters).
  #[view(new(into), get(const = false))]
  title: Utf8Bytes,
  /// Observation window start timestamp in Unix milliseconds.
  start_at_ms: i64,
  /// Observation window end timestamp in Unix milliseconds (must be strictly after `start_at_ms`).
  end_at_ms: i64,
  /// Optional authentication token sent in the `auth` form field.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  auth: Option<Utf8Bytes>,
  /// Optional replacement event description (maximum 500 characters).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  description: Option<String>,
  /// Optional replacement series tag (maximum 100 characters).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  tag: Option<Utf8Bytes>,
  /// Optional replacement event category (`one_off` or `recurrent`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  event_kind: Option<EventKind>,
  /// Optional replacement recurrence period in seconds (`0` for `one_off`; positive for
  /// `recurrent`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  recurrence_period_seconds: Option<i32>,
  /// Optional replacement JSON metadata object string (maximum 16 KiB).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  metadata: Option<String>,
}

impl core::fmt::Debug for UpdateEvent {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("UpdateEvent")
      .field("event_id", &self.event_id)
      .field("account_index", &self.account_index)
      .field("title", &self.title)
      .field("start_at_ms", &self.start_at_ms)
      .field("end_at_ms", &self.end_at_ms)
      .field("auth", &self.auth.as_ref().map(|_| "[REDACTED]"))
      .field("description", &self.description)
      .field("tag", &self.tag)
      .field("event_kind", &self.event_kind)
      .field("recurrence_period_seconds", &self.recurrence_period_seconds)
      .field("metadata", &self.metadata)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UpdateEvent {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(auth) = self.auth.as_ref()
      && auth.is_empty()
    {
      return Err(EncodeError::MissingAuth);
    }
    if self.event_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "event_id must be greater than zero",
      ));
    }
    if self.title.is_empty() {
      return Err(EncodeError::InvalidInput("title must not be empty"));
    }
    if self.end_at_ms <= self.start_at_ms {
      return Err(EncodeError::InvalidInput(
        "end_at_ms must be strictly greater than start_at_ms",
      ));
    }
    if let Some(period) = self.recurrence_period_seconds
      && period < 0
    {
      return Err(EncodeError::InvalidInput(
        "recurrence_period_seconds must be non-negative",
      ));
    }
    if self.event_kind == Some(EventKind::Recurrent)
      && self.recurrence_period_seconds.is_some_and(|p| p <= 0)
    {
      return Err(EncodeError::InvalidInput(
        "recurrence_period_seconds must be positive for recurrent events",
      ));
    }
    let mut form = FormBuilder::new();
    if let Some(auth) = self.auth.as_ref() {
      form.push_str("auth", auth.as_str());
    }
    form.push_display("event_id", self.event_id);
    form.push_display("account_index", self.account_index);
    form.push_str("title", self.title.as_str());
    if let Some(description) = self.description.as_deref() {
      form.push_str("description", description);
    }
    if let Some(tag) = self.tag.as_ref() {
      form.push_str("tag", tag.as_str());
    }
    if let Some(kind) = self.event_kind {
      form.push_str("event_kind", kind.as_str());
    }
    if let Some(period) = self.recurrence_period_seconds {
      form.push_display("recurrence_period_seconds", period);
    }
    form.push_display("start_at", self.start_at_ms);
    form.push_display("end_at", self.end_at_ms);
    if let Some(metadata) = self.metadata.as_deref() {
      form.push_str("metadata", metadata);
    }
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/event/update",
      FORM_CONTENT_TYPE,
      form.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ResultCode::code, ResultCode::message)
  }
}

/// `GET /api/v1/events` — Lists binary-options events and their registered order books (Lighter
/// Core, public read).
///
/// `event_ids` and `market_ids` each accept up to 50 positive identifiers and are mutually
/// exclusive. Attach a token via
/// [`HttpOperation::authenticated`](crate::http::HttpOperation::authenticated) when higher
/// per-address rate limits are needed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetEvents {
  /// Optional positive event IDs to look up (up to 50; mutually exclusive with `market_ids`).
  #[view(option, skip(ref, ref_mut), with(attrs(inline)))]
  event_ids: Option<Vec<i64>>,
  /// Optional positive binary-options market IDs to look up (up to 50; mutually exclusive with
  /// `event_ids`).
  #[view(option, skip(ref, ref_mut), with(attrs(inline)))]
  market_ids: Option<Vec<MarketId>>,
  /// Optional filter restricting results to events created by this account.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  creator_account_index: Option<AccountIndex>,
  /// Optional integer pagination cursor returned by the previous response.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  cursor: Option<i64>,
  /// Optional activity filter (`true` requires at least one tradeable outcome; `false` returns
  /// scheduled and closed events with none).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  active: Option<bool>,
  /// Optional maximum number of events to return (`1..=100`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional series tag filter.
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  tag: Option<Utf8Bytes>,
  /// Optional event category filter (`one_off` or `recurrent`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  event_kind: Option<EventKind>,
  /// Optional inclusive lower bound on `start_at` in Unix milliseconds.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  start_from_ms: Option<i64>,
  /// Optional exclusive upper bound on `start_at` in Unix milliseconds.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  start_before_ms: Option<i64>,
  /// Optional sort field (`id` or `start_at`; server default `id`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  sort: Option<EventSortBy>,
  /// Optional sort direction (`asc` or `desc`; server default `desc`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  order: Option<SortDirection>,
}

impl GetEvents {
  /// Queries recent binary-options events without filters.
  #[inline]
  pub const fn new() -> Self {
    Self {
      event_ids: None,
      market_ids: None,
      creator_account_index: None,
      cursor: None,
      active: None,
      limit: None,
      tag: None,
      event_kind: None,
      start_from_ms: None,
      start_before_ms: None,
      sort: None,
      order: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetEvents {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetEvents<serde_json::Value>;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.event_ids.is_some() && self.market_ids.is_some() {
      return Err(EncodeError::InvalidInput(
        "event_ids and market_ids are mutually exclusive",
      ));
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    if let Some(tag) = self.tag.as_ref()
      && tag.is_empty()
    {
      return Err(EncodeError::InvalidInput("tag must not be empty when Some"));
    }
    if let (Some(from), Some(before)) = (self.start_from_ms, self.start_before_ms)
      && from >= before
    {
      return Err(EncodeError::InvalidInput(
        "start_from_ms must be strictly less than start_before_ms",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/events");
    if let Some(event_ids) = self.event_ids.as_deref() {
      if event_ids.is_empty() {
        return Err(EncodeError::InvalidInput(
          "event_ids must not be empty when Some",
        ));
      }
      if event_ids.len() > 50 {
        return Err(EncodeError::InvalidInput(
          "event_ids supports at most 50 IDs",
        ));
      }
      let mut csv = String::new();
      for (idx, event_id) in event_ids.iter().enumerate() {
        if *event_id <= 0 {
          return Err(EncodeError::InvalidInput(
            "event_ids must contain only positive IDs",
          ));
        }
        if idx > 0 {
          csv.push(',');
        }
        let _ = write!(csv, "{event_id}");
      }
      qb.push_str("event_ids", csv.as_str());
    }
    if let Some(market_ids) = self.market_ids.as_deref() {
      if market_ids.is_empty() {
        return Err(EncodeError::InvalidInput(
          "market_ids must not be empty when Some",
        ));
      }
      if market_ids.len() > 50 {
        return Err(EncodeError::InvalidInput(
          "market_ids supports at most 50 IDs",
        ));
      }
      let mut csv = String::new();
      for (idx, market_id) in market_ids.iter().enumerate() {
        if market_id.get() <= 0 || market_id.is_nil() {
          return Err(EncodeError::InvalidInput(
            "market_ids must contain only positive non-nil IDs",
          ));
        }
        if idx > 0 {
          csv.push(',');
        }
        let _ = write!(csv, "{market_id}");
      }
      qb.push_str("market_ids", csv.as_str());
    }
    qb.push_opt_display("creator_account_index", self.creator_account_index);
    qb.push_opt_display("cursor", self.cursor);
    if let Some(active) = self.active {
      qb.push_bool("active", active);
    }
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_str("tag", self.tag.as_ref().map(Utf8Bytes::as_str));
    qb.push_opt_str(
      "event_kind",
      self.event_kind.as_ref().map(EventKind::as_str),
    );
    qb.push_opt_display("start_from", self.start_from_ms);
    qb.push_opt_display("start_before", self.start_before_ms);
    qb.push_opt_str("sort", self.sort.as_ref().map(EventSortBy::as_str));
    qb.push_opt_str("order", self.order.as_ref().map(SortDirection::as_str));
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetEvents::<serde_json::Value>::code,
      RespGetEvents::<serde_json::Value>::message,
    )
  }
}

/// `GET /api/v1/operatorMarkets` — Lists binary-options market slots operated by an account,
/// ascending by `market_slot` (Lighter Core, public read).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetOperatorMarkets {
  /// Operator account index.
  operator_account_index: AccountIndex,
  /// Optional pagination cursor (`next_cursor` from the previous response).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  cursor: Option<i64>,
  /// Optional maximum number of slots to return (`1..=200`, server default `100`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetOperatorMarkets {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetOperatorMarkets;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/operatorMarkets");
    qb.push_display("operator_account_index", self.operator_account_index);
    qb.push_opt_display("cursor", self.cursor);
    qb.push_opt_display("limit", self.limit);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetOperatorMarkets::code,
      RespGetOperatorMarkets::message,
    )
  }
}

/// `GET /api/v1/portfolio/boPnl` — Fetches realized binary-options PnL grouped by event, newest
/// first (Lighter Core, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetBoPnL {
  /// Account index to query.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional single binary-options event ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  event_id: Option<i64>,
  /// Optional pagination cursor returned by the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  cursor: Option<i64>,
  /// Optional maximum number of events to return (`1..=100`, server default `100`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
}

impl core::fmt::Debug for GetBoPnL {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetBoPnL")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .field("event_id", &self.event_id)
      .field("cursor", &self.cursor)
      .field("limit", &self.limit)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetBoPnL {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetBoPnL;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if let Some(event_id) = self.event_id
      && event_id <= 0
    {
      return Err(EncodeError::InvalidInput(
        "event_id must be greater than zero when Some",
      ));
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/portfolio/boPnl");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_display("event_id", self.event_id);
    qb.push_opt_display("cursor", self.cursor);
    qb.push_opt_display("limit", self.limit);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, RespGetBoPnL::code, RespGetBoPnL::message)
  }
}

/// `GET /api/v1/upDownCandles` — Fetches underlying oracle OHLC candlesticks (`1s` or `30s`) for
/// an up/down binary-options series over a bounded window of at most 24 hours (Lighter Core,
/// public read).
///
/// Timestamps (`start_timestamp_sec` and `end_timestamp_sec`) are encoded in **Unix seconds**.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetUpDownCandles {
  /// Underlying market series symbol (case-insensitive, for example `"btc"` or `"eth"`).
  #[view(new(into), get(const = false))]
  symbol: Utf8Bytes,
  /// Market window duration (for example `"30s"`, `"5m"`, or `"15m"`).
  #[view(new(into), get(const = false))]
  duration: Utf8Bytes,
  /// Inclusive window start timestamp in Unix seconds.
  start_timestamp_sec: i64,
  /// Window end timestamp in Unix seconds.
  end_timestamp_sec: i64,
  /// Optional candle interval (`1s` or `30s`; server default `1s`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  resolution: Option<UpDownCandleResolution>,
  /// Optional maximum number of candles to return (`1..=3600`, server default `1000`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetUpDownCandles {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetUpDownCandles;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.symbol.is_empty() {
      return Err(EncodeError::InvalidInput("symbol must not be empty"));
    }
    if self.duration.is_empty() {
      return Err(EncodeError::InvalidInput("duration must not be empty"));
    }
    if self.start_timestamp_sec < 0 || self.end_timestamp_sec < 0 {
      return Err(EncodeError::InvalidInput(
        "timestamps must be non-negative Unix seconds",
      ));
    }
    if self.end_timestamp_sec < self.start_timestamp_sec {
      return Err(EncodeError::InvalidInput(
        "end_timestamp_sec must be >= start_timestamp_sec",
      ));
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/upDownCandles");
    qb.push_str("symbol", self.symbol.as_str());
    qb.push_str("duration", self.duration.as_str());
    qb.push_opt_str(
      "resolution",
      self.resolution.as_ref().map(UpDownCandleResolution::as_str),
    );
    qb.push_display("start_timestamp", self.start_timestamp_sec);
    qb.push_display("end_timestamp", self.end_timestamp_sec);
    qb.push_opt_display("limit", self.limit);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetUpDownCandles::code,
      RespGetUpDownCandles::message,
    )
  }
}
