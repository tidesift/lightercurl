//! Market metadata, orderbook, trade, candlestick, funding, and asset HTTP operations.

#[cfg(feature = "serde")]
use core::fmt::Write as _;
use std::{string::String, vec::Vec};

#[cfg(feature = "serde")]
use lightercurl_types::rest::market::{
  AggregatedTrades, AssetDetails, Candles, ExchangeStats, FundingRates, Fundings, MarkPriceCandles,
  MarketPriceCharts, OrderBookDetails, OrderBookOrders, OrderBooks, Trades,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::{
    CandleResolution, ExportTradeTypeFilter, MarketFilterKind, MarketKind, TradeRole,
    TradeRoleFilter, TradeType,
  },
  ids::{AccountIndex, AssetId, MarketId, OrderIndex},
};
use vitrina::View;

use crate::auth::AuthToken;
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
  /// Optional number of significant figures (`2..=6`) of the mid price to group aggregated price
  /// levels by.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  n_sig_figs: Option<u8>,
  /// Optional group-size multiplier (`1`, `2`, or `5`; only allowed when `n_sig_figs` is `5` or
  /// `6`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  mantissa: Option<u8>,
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
    if let Some(n_sig_figs) = self.n_sig_figs
      && !(2..=6).contains(&n_sig_figs)
    {
      return Err(EncodeError::InvalidInput(
        "n_sig_figs must be between 2 and 6",
      ));
    }
    if let Some(mantissa) = self.mantissa {
      if !matches!(mantissa, 1 | 2 | 5) {
        return Err(EncodeError::InvalidInput("mantissa must be 1, 2, or 5"));
      }
      if !matches!(self.n_sig_figs, Some(5 | 6)) {
        return Err(EncodeError::InvalidInput(
          "mantissa is only valid when n_sig_figs is 5 or 6",
        ));
      }
    }
    let mut qb = QueryBuilder::new("/api/v1/orderBookOrders");
    qb.push_display("market_id", self.market_id);
    qb.push_display("limit", self.limit);
    qb.push_opt_display("n_sig_figs", self.n_sig_figs);
    qb.push_opt_display("mantissa", self.mantissa);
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
  /// Optional market filter (`"all"` or comma-separated `"perp"`, `"spot"`, `"bo"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  market_type: Option<String>,
  /// Optional account index filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  account_index: Option<AccountIndex>,
  /// Optional exchange-assigned order index filter (not a trade ID).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  order_index: Option<OrderIndex>,
  /// Optional exchange-assigned order index filter as a decimal string (takes precedence over
  /// `order_index`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  order_index_str: Option<Utf8Bytes>,
  /// Optional pagination cursor returned by the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional exclusive starting value in the selected `sort_by` field (Unix milliseconds for
  /// `timestamp`; `cursor` takes precedence).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  from: Option<i64>,
  /// Optional side filter (`-1` = both sides, `0` = bids/buys, `1` = asks/sells).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  ask_filter: Option<i8>,
  /// Optional maker/taker role filter (`all`, `maker`, or `taker`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  role: Option<TradeRoleFilter>,
  /// Optional trade record type filter (`all`, `trade`, `liquidation`, `deleverage`,
  /// `market-settlement`; encoded as wire query parameter `type`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  trade_type: Option<ExportTradeTypeFilter>,
  /// Optional flag including remaining fills for the last order on the page (requires
  /// `account_index`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  aggregate: Option<bool>,
  /// Optional ask order ID (decimal string) whose fills should be skipped.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  skip_ask_order_id: Option<Utf8Bytes>,
  /// Optional bid order ID (decimal string) whose fills should be skipped.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  skip_bid_order_id: Option<Utf8Bytes>,
  /// Optional integrator account index filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  integrator_account_index: Option<AccountIndex>,
  /// Optional authentication token for authenticated rate limits or private deployments.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(into, attrs(inline))
  )]
  auth_token: Option<AuthToken>,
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
    if let Some(market_type) = self.market_type.as_deref()
      && market_type.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "market_type must not be empty when Some",
      ));
    }
    if let Some(order_idx) = self.order_index_str.as_ref()
      && order_idx.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "order_index_str must not be empty when Some",
      ));
    }
    if let Some(ask_filter) = self.ask_filter
      && !(-1..=1).contains(&ask_filter)
    {
      return Err(EncodeError::InvalidInput("ask_filter must be -1, 0, or 1"));
    }
    if let Some(skip_ask) = self.skip_ask_order_id.as_ref()
      && skip_ask.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "skip_ask_order_id must not be empty when Some",
      ));
    }
    if let Some(skip_bid) = self.skip_bid_order_id.as_ref()
      && skip_bid.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "skip_bid_order_id must not be empty when Some",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/trades");
    qb.push_str("sort_by", self.sort_by.as_str());
    qb.push_display("limit", self.limit);
    qb.push_opt_str(
      "sort_dir",
      self.sort_dir.as_ref().map(SortDirection::as_str),
    );
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_str("market_type", self.market_type.as_deref());
    qb.push_opt_display("account_index", self.account_index);
    qb.push_opt_display("order_index", self.order_index);
    qb.push_opt_str(
      "order_index_str",
      self.order_index_str.as_ref().map(Utf8Bytes::as_str),
    );
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_display("from", self.from);
    qb.push_opt_display("ask_filter", self.ask_filter);
    qb.push_opt_str("role", self.role.as_ref().map(TradeRoleFilter::as_str));
    qb.push_opt_str(
      "type",
      self.trade_type.as_ref().map(ExportTradeTypeFilter::as_str),
    );
    if let Some(aggregate) = self.aggregate {
      qb.push_bool("aggregate", aggregate);
    }
    qb.push_opt_str(
      "skip_ask_order_id",
      self.skip_ask_order_id.as_ref().map(Utf8Bytes::as_str),
    );
    qb.push_opt_str(
      "skip_bid_order_id",
      self.skip_bid_order_id.as_ref().map(Utf8Bytes::as_str),
    );
    qb.push_opt_display("integrator_account_index", self.integrator_account_index);
    EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
      .with_opt_auth_token(self.auth_token.clone())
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
  /// Optional flag merging mark-price samples into trade candle prices.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  merge_mark_price: Option<bool>,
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
    if let Some(flag) = self.merge_mark_price {
      qb.push_bool("merge_mark_price", flag);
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
  /// Optional flag connecting each candle's open price to the previous candle's close.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  connect_opens: Option<bool>,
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
    if let Some(flag) = self.connect_opens {
      qb.push_bool("connect_opens", flag);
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

/// `GET /api/v1/marketPriceCharts` — Fetches trailing 24-hour hourly prices across all or selected
/// markets (mark price for perpetuals, index price for spot).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetMarketPriceCharts {
  /// Optional list of market IDs to query (omitted to return charts for all markets).
  #[view(option, skip(ref, ref_mut), with(attrs(inline)))]
  market_ids: Option<Vec<MarketId>>,
}

impl GetMarketPriceCharts {
  /// Queries 24-hour price charts for all markets.
  #[inline]
  pub const fn all() -> Self {
    Self { market_ids: None }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetMarketPriceCharts {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = MarketPriceCharts;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/marketPriceCharts");
    if let Some(market_ids) = self.market_ids.as_deref() {
      if market_ids.is_empty() {
        return Err(EncodeError::InvalidInput(
          "market_ids must not be empty when Some",
        ));
      }
      let mut csv = String::new();
      for (idx, market_id) in market_ids.iter().enumerate() {
        if idx > 0 {
          csv.push(',');
        }
        let _ = write!(csv, "{market_id}");
      }
      qb.push_str("market_ids", csv.as_str());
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
      MarketPriceCharts::code,
      MarketPriceCharts::message,
    )
  }
}

/// `GET /api/v1/aggregatedTrades` — Fetches an account's fills grouped by order, split by trade
/// type and maker/taker role (Lighter Core, public read).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAggregatedTrades {
  /// Account index to query.
  account_index: AccountIndex,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional list of market categories (`perp`, `spot`, `bo`), encoded as comma-separated values.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  market_types: Option<Vec<MarketFilterKind>>,
  /// Optional single exchange order index filter (as a decimal string).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  order_index_str: Option<Utf8Bytes>,
  /// Optional pagination cursor (`next_cursor` from the previous response).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional side filter (`-1` = both sides, `0` = buys only, `1` = sells only).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  ask_filter: Option<i8>,
  /// Optional maker/taker role filter (`maker` or `taker`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  role: Option<TradeRole>,
  /// Optional trade execution kind filter (`trade`, `liquidation`, `deleverage`,
  /// `market-settlement`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  trade_type: Option<TradeType>,
  /// Optional inclusive lower bound on order aggregate's last fill timestamp (Unix milliseconds).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  start_timestamp_ms: Option<i64>,
  /// Optional exclusive upper bound on order aggregate's last fill timestamp (Unix milliseconds).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  end_timestamp_ms: Option<i64>,
  /// Optional maximum number of orders per page (`1..=1000`).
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
impl HttpOperation for GetAggregatedTrades {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = AggregatedTrades;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    if let Some(ask_filter) = self.ask_filter
      && !(-1..=1).contains(&ask_filter)
    {
      return Err(EncodeError::InvalidInput("ask_filter must be -1, 0, or 1"));
    }
    if let (Some(start), Some(end)) = (self.start_timestamp_ms, self.end_timestamp_ms)
      && start >= end
    {
      return Err(EncodeError::InvalidInput(
        "start_timestamp_ms must be strictly less than end_timestamp_ms",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/aggregatedTrades");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_display("market_id", self.market_id);
    if let Some(market_types) = self.market_types.as_deref() {
      if market_types.is_empty() {
        return Err(EncodeError::InvalidInput(
          "market_types must not be empty when Some",
        ));
      }
      let mut csv = String::new();
      for (idx, kind) in market_types.iter().enumerate() {
        if idx > 0 {
          csv.push(',');
        }
        csv.push_str(kind.as_str());
      }
      qb.push_str("market_type", csv.as_str());
    }
    if let Some(order_idx) = self.order_index_str.as_ref() {
      if order_idx.is_empty() {
        return Err(EncodeError::InvalidInput(
          "order_index_str must not be empty when Some",
        ));
      }
      qb.push_str("order_index_str", order_idx.as_str());
    }
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_display("ask_filter", self.ask_filter);
    qb.push_opt_str("role", self.role.as_ref().map(TradeRole::as_str));
    qb.push_opt_str("type", self.trade_type.as_ref().map(TradeType::as_str));
    qb.push_opt_display("start_timestamp", self.start_timestamp_ms);
    qb.push_opt_display("end_timestamp", self.end_timestamp_ms);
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
      AggregatedTrades::code,
      AggregatedTrades::message,
    )
  }
}
