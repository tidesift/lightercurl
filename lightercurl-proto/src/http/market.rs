//! Market metadata, orderbook, trade, candlestick, funding, and asset HTTP operations.

use std::string::String;

#[cfg(feature = "serde")]
use lightercurl_types::rest::market::{
  AssetDetails, Candles, ExchangeStats, FundingRates, Fundings, MarkPriceCandles, OrderBookDetails,
  OrderBookOrders, OrderBooks, Trades,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::{CandleResolution, MarketKind},
  ids::{AccountIndex, AssetId, MarketId},
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod, Venue},
};

/// `GET /api/v1/orderBooks` — Lists metadata for perpetual, spot, and binary-options order books.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct GetOrderBooks {
  /// Optional single market ID filter.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  market_id: Option<MarketId>,
  /// Optional market kind filter (`all`, `perp`, `spot`, `binary_options`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  filter: Option<MarketKind>,
}

impl GetOrderBooks {
  /// Queries all order books without filters.
  #[inline]
  pub const fn all() -> Self {
    Self {
      market_id: None,
      filter: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetOrderBooks {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = OrderBooks;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/orderBooks");
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_display("filter", self.filter);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, OrderBooks::code, OrderBooks::message)
  }
}

/// `GET /api/v1/orderBookDetails` — Lists detailed perpetual and spot order book statistics.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct GetOrderBookDetails {
  /// Optional single market ID filter.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  market_id: Option<MarketId>,
  /// Optional market kind filter.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  filter: Option<MarketKind>,
}

impl GetOrderBookDetails {
  /// Queries detailed order book snapshots across all markets.
  #[inline]
  pub const fn all() -> Self {
    Self {
      market_id: None,
      filter: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetOrderBookDetails {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = OrderBookDetails;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/orderBookDetails");
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_display("filter", self.filter);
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
      OrderBookDetails::code,
      OrderBookDetails::message,
    )
  }
}

/// `GET /api/v1/orderBookOrders` — Fetches top resting asks/bids for a market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetOrderBookOrders {
  /// Target market ID.
  market_id: MarketId,
  /// Maximum number of orders per side (`1..=250`).
  limit: u32,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetOrderBookOrders {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = OrderBookOrders;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/orderBookOrders");
    qb.push_display("market_id", self.market_id);
    qb.push_display("limit", self.limit);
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
      OrderBookOrders::code,
      OrderBookOrders::message,
    )
  }
}

/// `GET /api/v1/recentTrades` — Fetches recent fills on a market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetRecentTrades {
  /// Target market ID.
  market_id: MarketId,
  /// Maximum number of trades to return (`1..=100`).
  limit: u32,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetRecentTrades {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 600;
  type Output = Trades;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/recentTrades");
    qb.push_display("market_id", self.market_id);
    qb.push_display("limit", self.limit);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Trades::code, Trades::message)
  }
}

/// Sort field supported by `GET /api/v1/trades`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum TradeSortBy {
  /// Sort by trade block height (`"block_height"`).
  #[view(str = "block_height")]
  BlockHeight,
  /// Sort by trade timestamp (`"timestamp"`).
  #[default]
  #[view(str = "timestamp")]
  Timestamp,
  /// Sort by trade ID (`"trade_id"`).
  #[view(str = "trade_id")]
  TradeId,
}

/// Sort direction for paginated Lighter queries (`"asc"` or `"desc"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum SortDirection {
  /// Ascending order (`"asc"`).
  #[view(str = "asc")]
  Asc,
  /// Descending order (`"desc"`).
  #[default]
  #[view(str = "desc")]
  Desc,
}

/// `GET /api/v1/trades` — Cursor-paginated market or account trade history.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetTrades {
  /// Field to sort trades by (`block_height`, `timestamp`, or `trade_id`).
  sort_by: TradeSortBy,
  /// Maximum number of records to return (`1..=100`).
  limit: u32,
  /// Optional sort direction (`asc` or `desc`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  sort_dir: Option<SortDirection>,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional account index filter (requires `auth_token` on private deployments).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  account_index: Option<AccountIndex>,
  /// Optional pagination cursor returned by the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional authentication token for private account queries.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  auth_token: Option<Utf8Bytes>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetTrades {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 200;
  type Output = Trades;

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    match venue {
      Venue::Lighter => Self::WEIGHT,
      Venue::Robinhood => 600,
    }
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/trades");
    qb.push_str("sort_by", self.sort_by.as_str());
    qb.push_display("limit", self.limit);
    qb.push_opt_str(
      "sort_dir",
      self.sort_dir.as_ref().map(SortDirection::as_str),
    );
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_display("account_index", self.account_index);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_opt_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Trades::code, Trades::message)
  }
}

/// `GET /api/v1/candles` — Fetches trade OHLCV candlesticks for a market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetCandles {
  /// Target market ID.
  market_id: MarketId,
  /// Candlestick interval (`1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `12h`, `1d`, `1w`).
  resolution: CandleResolution,
  /// Window start timestamp in Unix milliseconds.
  start_timestamp_ms: i64,
  /// Window end timestamp in Unix milliseconds.
  end_timestamp_ms: i64,
  /// Maximum number of candles to return.
  count_back: u32,
  /// Optional flag to align timestamps to resolution boundaries.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  set_timestamp_to_end: Option<bool>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetCandles {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = Candles;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.count_back == 0 {
      return Err(EncodeError::InvalidInput(
        "count_back must be greater than zero",
      ));
    }
    if self.end_timestamp_ms < self.start_timestamp_ms {
      return Err(EncodeError::InvalidInput(
        "end_timestamp_ms must be >= start_timestamp_ms",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/candles");
    qb.push_display("market_id", self.market_id);
    qb.push_display("resolution", self.resolution);
    qb.push_display("start_timestamp", self.start_timestamp_ms);
    qb.push_display("end_timestamp", self.end_timestamp_ms);
    qb.push_display("count_back", self.count_back);
    if let Some(flag) = self.set_timestamp_to_end {
      qb.push_bool("set_timestamp_to_end", flag);
    }
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Candles::code, Candles::message)
  }
}

/// `GET /api/v1/markPriceCandles` — Fetches mark-price OHLC candlesticks for a market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetMarkPriceCandles {
  /// Target market ID.
  market_id: MarketId,
  /// Candlestick interval.
  resolution: CandleResolution,
  /// Window start timestamp in Unix milliseconds.
  start_timestamp_ms: i64,
  /// Window end timestamp in Unix milliseconds.
  end_timestamp_ms: i64,
  /// Maximum number of candles to return.
  count_back: u32,
  /// Optional flag to align timestamps to resolution boundaries.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  set_timestamp_to_end: Option<bool>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetMarkPriceCandles {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = MarkPriceCandles;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.count_back == 0 {
      return Err(EncodeError::InvalidInput(
        "count_back must be greater than zero",
      ));
    }
    if self.end_timestamp_ms < self.start_timestamp_ms {
      return Err(EncodeError::InvalidInput(
        "end_timestamp_ms must be >= start_timestamp_ms",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/markPriceCandles");
    qb.push_display("market_id", self.market_id);
    qb.push_display("resolution", self.resolution);
    qb.push_display("start_timestamp", self.start_timestamp_ms);
    qb.push_display("end_timestamp", self.end_timestamp_ms);
    qb.push_display("count_back", self.count_back);
    if let Some(flag) = self.set_timestamp_to_end {
      qb.push_bool("set_timestamp_to_end", flag);
    }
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
      MarkPriceCandles::code,
      MarkPriceCandles::message,
    )
  }
}

/// `GET /api/v1/funding-rates` — Fetches cross-venue live funding rate comparisons across
/// Lighter, Binance, Bybit, and Hyperliquid.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetFundingRates;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetFundingRates {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = FundingRates;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/funding-rates",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, FundingRates::code, FundingRates::message)
  }
}

/// `GET /api/v1/fundings` — Fetches historical funding rate records for a market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetFundings {
  /// Target market ID.
  market_id: MarketId,
  /// Funding resolution (`"1h"` or `"1d"` via [`CandleResolution`]).
  resolution: CandleResolution,
  /// Window start timestamp in Unix seconds.
  start_timestamp_sec: i64,
  /// Window end timestamp in Unix seconds.
  end_timestamp_sec: i64,
  /// Maximum number of funding records to return.
  count_back: u32,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetFundings {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = Fundings;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.count_back == 0 {
      return Err(EncodeError::InvalidInput(
        "count_back must be greater than zero",
      ));
    }
    if self.end_timestamp_sec < self.start_timestamp_sec {
      return Err(EncodeError::InvalidInput(
        "end_timestamp_sec must be >= start_timestamp_sec",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/fundings");
    qb.push_display("market_id", self.market_id);
    qb.push_display("resolution", self.resolution);
    qb.push_display("start_timestamp", self.start_timestamp_sec);
    qb.push_display("end_timestamp", self.end_timestamp_sec);
    qb.push_display("count_back", self.count_back);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Fundings::code, Fundings::message)
  }
}

/// `GET /api/v1/exchangeStats` — Fetches aggregate 24h exchange volume, trades, and per-book stats.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetExchangeStats;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExchangeStats {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ExchangeStats;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/exchangeStats",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      ExchangeStats::code,
      ExchangeStats::message,
    )
  }
}

/// `GET /api/v1/assetDetails` — Fetches collateral and spot asset definitions.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct GetAssetDetails {
  /// Optional single asset ID filter.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  asset_id: Option<AssetId>,
}

impl GetAssetDetails {
  /// Queries all assets.
  #[inline]
  pub const fn all() -> Self {
    Self { asset_id: None }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAssetDetails {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = AssetDetails;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/assetDetails");
    qb.push_opt_display("asset_id", self.asset_id);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, AssetDetails::code, AssetDetails::message)
  }
}
