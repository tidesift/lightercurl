//! Exchange metrics, execution statistics, partner statistics, oracle info, synthetic spot info,
//! and token list HTTP operations.

#[cfg(feature = "serde")]
use core::fmt::Write as _;
#[cfg(feature = "serde")]
use std::string::String;
use std::vec::Vec;

#[cfg(feature = "serde")]
use lightercurl_types::rest::info::{
  PartnerStats, PartnerStatsV2, RespGetExchangeMetrics, RespGetExecuteStats, RespPriceOracleInfo,
  RespSyntheticSpotInfo, TokenList,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::{
    ExchangeMetricFilter, ExchangeMetricKind, ExchangeMetricPeriod, ExecuteStatsPeriod,
    PartnerStatsPeriod,
  },
  ids::AccountIndex,
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `GET /api/v1/exchangeMetrics` — Queries historical exchange-wide or per-market metrics.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetExchangeMetrics {
  /// Reporting period (`h`, `d`, `w`, `m`, `q`, `y`, `all`).
  period: ExchangeMetricPeriod,
  /// Metric series kind.
  kind: ExchangeMetricKind,
  /// Optional filter mode (`byMarket`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  filter: Option<ExchangeMetricFilter>,
  /// Optional market symbol when `filter` is [`ExchangeMetricFilter::ByMarket`] (for example
  /// `"ETH"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  value: Option<Utf8Bytes>,
}

impl GetExchangeMetrics {
  /// Queries one metric series restricted to a single market `symbol` (`filter=byMarket`).
  #[inline]
  pub fn by_market(
    period: ExchangeMetricPeriod,
    kind: ExchangeMetricKind,
    symbol: impl Into<Utf8Bytes>,
  ) -> Self {
    Self {
      period,
      kind,
      filter: Some(ExchangeMetricFilter::ByMarket),
      value: Some(symbol.into()),
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExchangeMetrics {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 120;
  type Output = RespGetExchangeMetrics;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    match (self.filter, self.value.as_ref()) {
      (Some(_), None) => {
        return Err(EncodeError::InvalidInput(
          "value must be provided when filter is set",
        ));
      }
      (Some(_), Some(val)) if val.is_empty() => {
        return Err(EncodeError::InvalidInput(
          "value must not be empty when filter is set",
        ));
      }
      (None, Some(_)) => {
        return Err(EncodeError::InvalidInput(
          "filter must be set when value is provided",
        ));
      }
      _ => {}
    }
    let mut qb = QueryBuilder::new("/api/v1/exchangeMetrics");
    qb.push_str("period", self.period.as_str());
    qb.push_str("kind", self.kind.as_str());
    qb.push_opt_str(
      "filter",
      self.filter.as_ref().map(ExchangeMetricFilter::as_str),
    );
    qb.push_opt_str("value", self.value.as_ref().map(Utf8Bytes::as_str));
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
      RespGetExchangeMetrics::code,
      RespGetExchangeMetrics::message,
    )
  }
}

/// `GET /api/v1/executeStats` — Returns cross-exchange slippage statistics for a reporting period.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetExecuteStats {
  /// Reporting period (`d`, `w`, `m`, `q`, `y`, `all`).
  period: ExecuteStatsPeriod,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExecuteStats {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 120;
  type Output = RespGetExecuteStats;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/executeStats");
    qb.push_str("period", self.period.as_str());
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

/// `GET /api/v1/partnerStats` — Returns partner fee, volume, trade, and client statistics for a
/// single account.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetPartnerStats {
  /// Partner account index to query.
  account_index: AccountIndex,
  /// Optional inclusive range start timestamp in Unix milliseconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  start_timestamp_ms: Option<i64>,
  /// Optional range end timestamp in Unix milliseconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  end_timestamp_ms: Option<i64>,
  /// Optional reporting period string (for example `"7d"` or `"30d"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  period: Option<Utf8Bytes>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetPartnerStats {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = PartnerStats;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let (Some(start), Some(end)) = (self.start_timestamp_ms, self.end_timestamp_ms)
      && start >= end
    {
      return Err(EncodeError::InvalidInput(
        "start_timestamp_ms must be strictly less than end_timestamp_ms",
      ));
    }
    if let Some(period) = self.period.as_ref()
      && period.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "period must not be empty when Some",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/partnerStats");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_display("start_timestamp", self.start_timestamp_ms);
    qb.push_opt_display("end_timestamp", self.end_timestamp_ms);
    qb.push_opt_str("period", self.period.as_ref().map(Utf8Bytes::as_str));
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, PartnerStats::code, PartnerStats::message)
  }
}

/// `GET /api/v2/partnerStats` — Returns batched partner statistics for up to 100 accounts in one
/// request.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetPartnerStatsV2 {
  /// Account indexes to query (`1..=100`, encoded as a comma-separated list).
  account_indexes: Vec<AccountIndex>,
  /// Optional inclusive range start timestamp in Unix milliseconds (cannot be combined with
  /// `period`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  start_timestamp_ms: Option<i64>,
  /// Optional range end timestamp in Unix milliseconds (cannot be combined with `period`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  end_timestamp_ms: Option<i64>,
  /// Optional rolling window (`7d` or `30d`; cannot be combined with `start_timestamp_ms` or
  /// `end_timestamp_ms`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  period: Option<PartnerStatsPeriod>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetPartnerStatsV2 {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = PartnerStatsV2;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.account_indexes.is_empty() {
      return Err(EncodeError::InvalidInput(
        "account_indexes must not be empty",
      ));
    }
    if self.account_indexes.len() > 100 {
      return Err(EncodeError::InvalidInput(
        "account_indexes supports at most 100 accounts",
      ));
    }
    if self.period.is_some()
      && (self.start_timestamp_ms.is_some() || self.end_timestamp_ms.is_some())
    {
      return Err(EncodeError::InvalidInput(
        "period cannot be combined with start_timestamp_ms or end_timestamp_ms",
      ));
    }
    if let (Some(start), Some(end)) = (self.start_timestamp_ms, self.end_timestamp_ms)
      && start >= end
    {
      return Err(EncodeError::InvalidInput(
        "start_timestamp_ms must be strictly less than end_timestamp_ms",
      ));
    }
    let mut csv = String::new();
    for (idx, account_index) in self.account_indexes.iter().enumerate() {
      if idx > 0 {
        csv.push(',');
      }
      let _ = write!(csv, "{account_index}");
    }
    let mut qb = QueryBuilder::new("/api/v2/partnerStats");
    qb.push_str("account_indexes", csv.as_str());
    qb.push_opt_display("start_timestamp", self.start_timestamp_ms);
    qb.push_opt_display("end_timestamp", self.end_timestamp_ms);
    qb.push_opt_str(
      "period",
      self.period.as_ref().map(PartnerStatsPeriod::as_str),
    );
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
      PartnerStatsV2::code,
      PartnerStatsV2::message,
    )
  }
}

/// `GET /api/v1/priceOracleInfo` — Returns price oracle configuration for all markets or a single
/// symbol.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetPriceOracleInfo {
  /// Optional market symbol filter (for example `"ETH"`).
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  symbol: Option<Utf8Bytes>,
}

impl GetPriceOracleInfo {
  /// Queries price oracle info for all markets.
  #[inline]
  pub const fn all() -> Self {
    Self { symbol: None }
  }

  /// Queries price oracle info for a single market `symbol`.
  #[inline]
  pub fn for_symbol(symbol: impl Into<Utf8Bytes>) -> Self {
    Self {
      symbol: Some(symbol.into()),
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetPriceOracleInfo {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespPriceOracleInfo;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(symbol) = self.symbol.as_ref()
      && symbol.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "symbol must not be empty when Some",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/priceOracleInfo");
    qb.push_opt_str("symbol", self.symbol.as_ref().map(Utf8Bytes::as_str));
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
      RespPriceOracleInfo::code,
      RespPriceOracleInfo::message,
    )
  }
}

/// `GET /api/v1/syntheticSpotInfo` — Returns synthetic spot pricing metadata for a market symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetSyntheticSpotInfo {
  /// Market symbol (for example `"US500"`).
  #[view(new(into), get(const = false))]
  symbol: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetSyntheticSpotInfo {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespSyntheticSpotInfo;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.symbol.is_empty() {
      return Err(EncodeError::InvalidInput("symbol must not be empty"));
    }
    let mut qb = QueryBuilder::new("/api/v1/syntheticSpotInfo");
    qb.push_str("symbol", self.symbol.as_str());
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
      RespSyntheticSpotInfo::code,
      RespSyntheticSpotInfo::message,
    )
  }
}

/// `GET /api/v1/tokenlist` — Returns the token catalog and display metadata.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetTokenList;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetTokenList {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = TokenList;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/tokenlist",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, TokenList::code, TokenList::message)
  }
}
