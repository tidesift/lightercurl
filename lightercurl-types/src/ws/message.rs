use std::{boxed::Box, collections::BTreeMap, string::String, vec::Vec};

use derive_more::{IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  enums::{AccountTradingMode, ErrorCode},
  error::ApiError,
  ids::{AccountIndex, BlockHeight, MarketId, Nonce, TradeId},
  rest::{
    account::{
      AccountAsset, AccountBinaryOptionsPosition, AccountPosition, Order, PositionFunding,
      PublicPoolInfo, PublicPoolShare,
    },
    market::{Candle, MarkPriceCandle, Trade},
    tx::EnrichedTx,
  },
};

/// Initial connection greeting payload (`{"session_id": "...", "type": "connected"}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsConnected {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  session_id: Option<SmolStr>,
}

impl WsConnected {
  /// Returns the server-assigned WebSocket session UUID, if present.
  #[inline]
  pub fn session_id(&self) -> Option<&str> {
    self.session_id.as_deref()
  }
}

/// Graceful shutdown warning sent before the server closes with WebSocket code `1012`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsShutdown {
  close_in_ms: i64,
}

impl WsShutdown {
  /// Returns the remaining milliseconds before the server closes the connection.
  #[inline]
  pub const fn close_in_ms(&self) -> i64 {
    self.close_in_ms
  }
}

/// Server-reported WebSocket error envelope (`{"error": {"code": ..., "message": ...}}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsErrorEnvelope {
  #[cfg_attr(
    feature = "serde",
    serde(rename = "type", default, skip_serializing_if = "Option::is_none")
  )]
  kind: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<SmolStr>,
  error: ApiError,
}

impl WsErrorEnvelope {
  /// Returns the optional client request correlation ID.
  #[inline]
  pub fn id(&self) -> Option<&str> {
    self.id.as_deref()
  }

  /// Returns the Lighter API error code and message.
  #[inline]
  pub const fn error(&self) -> &ApiError {
    &self.error
  }

  /// Returns the optional `kind` string.
  #[inline]
  pub fn kind(&self) -> Option<&str> {
    self.kind.as_deref()
  }
}

/// Price/size level inside WebSocket `order_book` and `ticker` messages.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderBookLevel {
  price: Decimal,
  size: Decimal,
}

impl WsOrderBookLevel {
  /// Creates a new level from price and size.
  #[inline]
  pub const fn new(price: Decimal, size: Decimal) -> Self {
    Self { price, size }
  }

  /// Returns the level price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the aggregated level size (`0` deletes the level in incremental updates).
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }
}

/// Inner `order_book` payload inside [`WsOrderBookUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderBook {
  code: ErrorCode,
  asks: Vec<WsOrderBookLevel>,
  bids: Vec<WsOrderBookLevel>,
  offset: i64,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  begin_nonce: Option<Nonce>,
}

impl WsOrderBook {
  /// Returns the nested status code (`0`).
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns ask levels in this snapshot or delta.
  #[inline]
  pub fn asks(&self) -> &[WsOrderBookLevel] {
    &self.asks
  }

  /// Returns bid levels in this snapshot or delta.
  #[inline]
  pub fn bids(&self) -> &[WsOrderBookLevel] {
    &self.bids
  }

  /// Returns the API-server monotonic offset.
  #[inline]
  pub const fn offset(&self) -> i64 {
    self.offset
  }

  /// Returns the matching-engine ending nonce of this batch.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the last update timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn last_updated_at(&self) -> Option<i64> {
    self.last_updated_at
  }

  /// Returns the starting matching-engine nonce (must equal the previous update's `nonce`).
  #[inline]
  pub const fn begin_nonce(&self) -> Option<Nonce> {
    self.begin_nonce
  }
}

/// Order-book snapshot or incremental delta (`subscribed/order_book` or `update/order_book`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderBookUpdate {
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
  offset: i64,
  order_book: WsOrderBook,
  timestamp: i64,
}

impl WsOrderBookUpdate {
  /// Returns the colon-delimited channel name (`"order_book:{market_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the API-server offset.
  #[inline]
  pub const fn offset(&self) -> i64 {
    self.offset
  }

  /// Returns the update timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn last_updated_at(&self) -> Option<i64> {
    self.last_updated_at
  }

  /// Returns the inner order-book state or delta.
  #[inline]
  pub const fn order_book(&self) -> &WsOrderBook {
    &self.order_book
  }

  /// Returns the server message timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }
}

/// Inner best bid/offer object inside [`WsTickerUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTicker {
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  symbol: SmolStr,
  #[cfg_attr(feature = "serde", serde(rename = "a", default))]
  best_ask: Option<WsOrderBookLevel>,
  #[cfg_attr(feature = "serde", serde(rename = "b", default))]
  best_bid: Option<WsOrderBookLevel>,
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
}

impl WsTicker {
  /// Returns the market symbol (`s`).
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the best ask level (`a`), if present.
  #[inline]
  pub const fn best_ask(&self) -> Option<WsOrderBookLevel> {
    self.best_ask
  }

  /// Returns the best bid level (`b`), if present.
  #[inline]
  pub const fn best_bid(&self) -> Option<WsOrderBookLevel> {
    self.best_bid
  }

  /// Returns the update timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn last_updated_at(&self) -> Option<i64> {
    self.last_updated_at
  }
}

/// Best bid/offer message (`subscribed/ticker` or `update/ticker`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTickerUpdate {
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
  nonce: Nonce,
  ticker: WsTicker,
  timestamp: i64,
}

impl WsTickerUpdate {
  /// Returns the channel name (`"ticker:{market_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the matching-engine nonce.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the update timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn last_updated_at(&self) -> Option<i64> {
    self.last_updated_at
  }

  /// Returns the best bid/offer payload.
  #[inline]
  pub const fn ticker(&self) -> &WsTicker {
    &self.ticker
  }

  /// Returns the server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }
}

/// Perpetual market statistics entry (`market_stats` channel).
///
/// Fields beyond `market_id` are optional to support `"partial": true` incremental updates.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStats {
  #[cfg_attr(feature = "serde", serde(default))]
  symbol: Option<SmolStr>,
  market_id: MarketId,
  #[cfg_attr(feature = "serde", serde(default))]
  index_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  mark_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  mid_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  best_ask_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  best_bid_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_limit: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_usd: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_clamp_small: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_clamp_big: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  last_trade_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  current_funding_rate: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_rate: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_timestamp: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_base_token_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_quote_token_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_low: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_high: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_change: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  base_interest_rate: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  premium: Option<Decimal>,
}

impl WsMarketStats {
  /// Returns the market symbol, if present.
  #[inline]
  pub fn symbol(&self) -> Option<&str> {
    self.symbol.as_deref()
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the index price, if present.
  #[inline]
  pub const fn index_price(&self) -> Option<Decimal> {
    self.index_price
  }

  /// Returns the mark price, if present.
  #[inline]
  pub const fn mark_price(&self) -> Option<Decimal> {
    self.mark_price
  }

  /// Returns the mid price, if present.
  #[inline]
  pub const fn mid_price(&self) -> Option<Decimal> {
    self.mid_price
  }

  /// Returns the upcoming estimated funding rate, if present.
  #[inline]
  pub const fn current_funding_rate(&self) -> Option<Decimal> {
    self.current_funding_rate
  }

  /// Returns the last settled funding rate, if present.
  #[inline]
  pub const fn funding_rate(&self) -> Option<Decimal> {
    self.funding_rate
  }

  /// Returns open interest in USD, if present.
  #[inline]
  pub const fn open_interest_usd(&self) -> Option<Decimal> {
    self.open_interest_usd
  }

  /// Returns the optional `best_ask_price` value.
  #[inline]
  pub const fn best_ask_price(&self) -> Option<Decimal> {
    self.best_ask_price
  }

  /// Returns the optional `best_bid_price` value.
  #[inline]
  pub const fn best_bid_price(&self) -> Option<Decimal> {
    self.best_bid_price
  }

  /// Returns the optional `open_interest` value.
  #[inline]
  pub const fn open_interest(&self) -> Option<Decimal> {
    self.open_interest
  }

  /// Returns the optional `open_interest_limit` value.
  #[inline]
  pub const fn open_interest_limit(&self) -> Option<Decimal> {
    self.open_interest_limit
  }

  /// Returns the optional `funding_clamp_small` value.
  #[inline]
  pub const fn funding_clamp_small(&self) -> Option<Decimal> {
    self.funding_clamp_small
  }

  /// Returns the optional `funding_clamp_big` value.
  #[inline]
  pub const fn funding_clamp_big(&self) -> Option<Decimal> {
    self.funding_clamp_big
  }

  /// Returns the optional `last_trade_price` value.
  #[inline]
  pub const fn last_trade_price(&self) -> Option<Decimal> {
    self.last_trade_price
  }

  /// Returns the optional `funding_timestamp` value.
  #[inline]
  pub const fn funding_timestamp(&self) -> Option<i64> {
    self.funding_timestamp
  }

  /// Returns the optional `daily_base_token_volume` value.
  #[inline]
  pub const fn daily_base_token_volume(&self) -> Option<f64> {
    self.daily_base_token_volume
  }

  /// Returns the optional `daily_quote_token_volume` value.
  #[inline]
  pub const fn daily_quote_token_volume(&self) -> Option<f64> {
    self.daily_quote_token_volume
  }

  /// Returns the optional `daily_price_low` value.
  #[inline]
  pub const fn daily_price_low(&self) -> Option<f64> {
    self.daily_price_low
  }

  /// Returns the optional `daily_price_high` value.
  #[inline]
  pub const fn daily_price_high(&self) -> Option<f64> {
    self.daily_price_high
  }

  /// Returns the optional `daily_price_change` value.
  #[inline]
  pub const fn daily_price_change(&self) -> Option<f64> {
    self.daily_price_change
  }

  /// Returns the optional `base_interest_rate` value.
  #[inline]
  pub const fn base_interest_rate(&self) -> Option<Decimal> {
    self.base_interest_rate
  }

  /// Returns the optional `premium` value.
  #[inline]
  pub const fn premium(&self) -> Option<Decimal> {
    self.premium
  }
}

/// Polymorphic `market_stats` payload: single object for `market_stats:{id}` or map for `all`/batch.
#[derive(Debug, Clone, PartialEq, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum WsMarketStatsPayload {
  /// Single-market statistics object.
  Single(Box<WsMarketStats>),
  /// Map keyed by decimal market ID string.
  Many(BTreeMap<SmolStr, WsMarketStats>),
}

/// Perpetual market statistics update (`subscribed/market_stats` or `update/market_stats`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStatsUpdate {
  channel: SmolStr,
  market_stats: WsMarketStatsPayload,
  #[cfg_attr(feature = "serde", serde(default))]
  timestamp: Option<i64>,
}

impl WsMarketStatsUpdate {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the single-market or multi-market stats payload.
  #[inline]
  pub const fn market_stats(&self) -> &WsMarketStatsPayload {
    &self.market_stats
  }

  /// Returns the server timestamp in Unix milliseconds, if present.
  #[inline]
  pub const fn timestamp(&self) -> Option<i64> {
    self.timestamp
  }
}

/// Spot market statistics entry (`spot_market_stats` channel).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotMarketStats {
  #[cfg_attr(feature = "serde", serde(default))]
  symbol: Option<SmolStr>,
  market_id: MarketId,
  #[cfg_attr(feature = "serde", serde(default))]
  index_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  mid_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  best_ask_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  best_bid_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  last_trade_price: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_base_token_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_quote_token_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_low: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_high: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_change: Option<f64>,
}

impl WsSpotMarketStats {
  /// Returns the spot pair symbol, if present.
  #[inline]
  pub fn symbol(&self) -> Option<&str> {
    self.symbol.as_deref()
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the mid price, if present.
  #[inline]
  pub const fn mid_price(&self) -> Option<Decimal> {
    self.mid_price
  }

  /// Returns the best ask price, if present.
  #[inline]
  pub const fn best_ask_price(&self) -> Option<Decimal> {
    self.best_ask_price
  }

  /// Returns the best bid price, if present.
  #[inline]
  pub const fn best_bid_price(&self) -> Option<Decimal> {
    self.best_bid_price
  }

  /// Returns the optional `index_price` value.
  #[inline]
  pub const fn index_price(&self) -> Option<Decimal> {
    self.index_price
  }

  /// Returns the optional `last_trade_price` value.
  #[inline]
  pub const fn last_trade_price(&self) -> Option<Decimal> {
    self.last_trade_price
  }

  /// Returns the optional `daily_base_token_volume` value.
  #[inline]
  pub const fn daily_base_token_volume(&self) -> Option<f64> {
    self.daily_base_token_volume
  }

  /// Returns the optional `daily_quote_token_volume` value.
  #[inline]
  pub const fn daily_quote_token_volume(&self) -> Option<f64> {
    self.daily_quote_token_volume
  }

  /// Returns the optional `daily_price_low` value.
  #[inline]
  pub const fn daily_price_low(&self) -> Option<f64> {
    self.daily_price_low
  }

  /// Returns the optional `daily_price_high` value.
  #[inline]
  pub const fn daily_price_high(&self) -> Option<f64> {
    self.daily_price_high
  }

  /// Returns the optional `daily_price_change` value.
  #[inline]
  pub const fn daily_price_change(&self) -> Option<f64> {
    self.daily_price_change
  }
}

/// Polymorphic `spot_market_stats` payload: single object or map keyed by market ID.
#[derive(Debug, Clone, PartialEq, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum WsSpotMarketStatsPayload {
  /// Single-market spot statistics object.
  Single(Box<WsSpotMarketStats>),
  /// Map keyed by decimal market ID string.
  Many(BTreeMap<SmolStr, WsSpotMarketStats>),
}

/// Spot market statistics update (`subscribed/spot_market_stats` or `update/spot_market_stats`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotMarketStatsUpdate {
  channel: SmolStr,
  spot_market_stats: WsSpotMarketStatsPayload,
  #[cfg_attr(feature = "serde", serde(default))]
  timestamp: Option<i64>,
}

impl WsSpotMarketStatsUpdate {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the spot stats payload.
  #[inline]
  pub const fn spot_market_stats(&self) -> &WsSpotMarketStatsPayload {
    &self.spot_market_stats
  }

  /// Returns the server timestamp in Unix milliseconds, if present.
  #[inline]
  pub const fn timestamp(&self) -> Option<i64> {
    self.timestamp
  }
}

/// Public trade batch update (`subscribed/trade` or `update/trade`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTradeUpdate {
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  liquidation_trades: Vec<Trade>,
  #[cfg_attr(feature = "serde", serde(default))]
  nonce: Option<Nonce>,
  #[cfg_attr(feature = "serde", serde(default))]
  trades: Vec<Trade>,
}

impl WsTradeUpdate {
  /// Returns the channel name (`"trade:{market_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns regular trade fills.
  #[inline]
  pub fn trades(&self) -> &[Trade] {
    &self.trades
  }

  /// Returns liquidation trade fills.
  #[inline]
  pub fn liquidation_trades(&self) -> &[Trade] {
    &self.liquidation_trades
  }

  /// Returns the matching-engine nonce, if present.
  #[inline]
  pub const fn nonce(&self) -> Option<Nonce> {
    self.nonce
  }
}

/// Live trade candlestick update (`subscribed/candle` or `update/candle`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsCandleUpdate {
  channel: SmolStr,
  timestamp: i64,
  candles: Vec<Candle>,
}

impl WsCandleUpdate {
  /// Returns the channel name (`"candle:{market_id}:{resolution}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns up to 2 live/just-closed candlesticks.
  #[inline]
  pub fn candles(&self) -> &[Candle] {
    &self.candles
  }
}

/// Live mark-price candlestick update (`subscribed/mark_price_candle` or `update/mark_price_candle`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarkPriceCandleUpdate {
  channel: SmolStr,
  timestamp: i64,
  candles: Vec<MarkPriceCandle>,
}

impl WsMarkPriceCandleUpdate {
  /// Returns the channel name (`"mark_price_candle:{market_id}:{resolution}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns mark-price candlesticks.
  #[inline]
  pub fn candles(&self) -> &[MarkPriceCandle] {
    &self.candles
  }
}

/// Rollup block height update (`subscribed/height` or `update/height`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsHeightUpdate {
  channel: SmolStr,
  height: BlockHeight,
  #[cfg_attr(feature = "serde", serde(default))]
  timestamp: Option<i64>,
}

impl WsHeightUpdate {
  /// Returns the channel name (`"height"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the current L2 block height.
  #[inline]
  pub const fn height(&self) -> BlockHeight {
    self.height
  }

  /// Returns the optional server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> Option<i64> {
    self.timestamp
  }
}

/// Unified account snapshot or delta (`subscribed/account_all` or `update/account_all`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAll {
  account: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Option<BTreeMap<SmolStr, AccountAsset>>,
  #[cfg_attr(feature = "serde", serde(default))]
  bo_positions: BTreeMap<SmolStr, AccountBinaryOptionsPosition>,
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_trades_count: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_trades_count: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  monthly_trades_count: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  monthly_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  total_trades_count: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_histories: BTreeMap<SmolStr, Vec<PositionFunding>>,
  #[cfg_attr(feature = "serde", serde(default))]
  positions: BTreeMap<SmolStr, AccountPosition>,
  #[cfg_attr(feature = "serde", serde(default))]
  shares: Vec<PublicPoolShare>,
  #[cfg_attr(feature = "serde", serde(default))]
  trades: BTreeMap<SmolStr, Vec<Trade>>,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

impl WsAccountAll {
  /// Returns the account index.
  #[inline]
  pub const fn account(&self) -> AccountIndex {
    self.account
  }

  /// Returns the channel name (`"account_all:{account_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns updated spot/collateral assets (`None` when unchanged/null on deltas).
  #[inline]
  pub const fn assets(&self) -> Option<&BTreeMap<SmolStr, AccountAsset>> {
    self.assets.as_ref()
  }

  /// Returns perpetual positions keyed by market ID string.
  #[inline]
  pub const fn positions(&self) -> &BTreeMap<SmolStr, AccountPosition> {
    &self.positions
  }

  /// Returns binary-options positions keyed by market ID string.
  #[inline]
  pub const fn bo_positions(&self) -> &BTreeMap<SmolStr, AccountBinaryOptionsPosition> {
    &self.bo_positions
  }

  /// Returns pool shares held by the account.
  #[inline]
  pub fn shares(&self) -> &[PublicPoolShare] {
    &self.shares
  }

  /// Returns trade fills keyed by market ID string.
  #[inline]
  pub const fn trades(&self) -> &BTreeMap<SmolStr, Vec<Trade>> {
    &self.trades
  }

  /// Returns funding payments keyed by market ID string.
  #[inline]
  pub const fn funding_histories(&self) -> &BTreeMap<SmolStr, Vec<PositionFunding>> {
    &self.funding_histories
  }

  /// Returns the transaction execution time in Unix microseconds, if present.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }

  /// Returns the optional `daily_trades_count` value.
  #[inline]
  pub const fn daily_trades_count(&self) -> Option<i64> {
    self.daily_trades_count
  }

  /// Returns the optional `daily_volume` value.
  #[inline]
  pub const fn daily_volume(&self) -> Option<f64> {
    self.daily_volume
  }

  /// Returns the optional `weekly_trades_count` value.
  #[inline]
  pub const fn weekly_trades_count(&self) -> Option<i64> {
    self.weekly_trades_count
  }

  /// Returns the optional `weekly_volume` value.
  #[inline]
  pub const fn weekly_volume(&self) -> Option<f64> {
    self.weekly_volume
  }

  /// Returns the optional `monthly_trades_count` value.
  #[inline]
  pub const fn monthly_trades_count(&self) -> Option<i64> {
    self.monthly_trades_count
  }

  /// Returns the optional `monthly_volume` value.
  #[inline]
  pub const fn monthly_volume(&self) -> Option<f64> {
    self.monthly_volume
  }

  /// Returns the optional `total_trades_count` value.
  #[inline]
  pub const fn total_trades_count(&self) -> Option<i64> {
    self.total_trades_count
  }

  /// Returns the optional `total_volume` value.
  #[inline]
  pub const fn total_volume(&self) -> Option<f64> {
    self.total_volume
  }
}

/// Single-market account snapshot or delta (`subscribed/account_market` or `update/account_market`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountMarket {
  account: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Option<BTreeMap<SmolStr, AccountAsset>>,
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_history: Option<Vec<PositionFunding>>,
  #[cfg_attr(feature = "serde", serde(default))]
  orders: Vec<Order>,
  #[cfg_attr(feature = "serde", serde(default))]
  position: Option<AccountPosition>,
  #[cfg_attr(feature = "serde", serde(default))]
  bo_position: Option<AccountBinaryOptionsPosition>,
  #[cfg_attr(feature = "serde", serde(default))]
  trades: Vec<Trade>,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

impl WsAccountMarket {
  /// Returns the account index.
  #[inline]
  pub const fn account(&self) -> AccountIndex {
    self.account
  }

  /// Returns the channel name (`"account_market:{market_id}:{account_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns orders on this market.
  #[inline]
  pub fn orders(&self) -> &[Order] {
    &self.orders
  }

  /// Returns the perpetual position on this market, if present.
  #[inline]
  pub const fn position(&self) -> Option<&AccountPosition> {
    self.position.as_ref()
  }

  /// Returns trades on this market.
  #[inline]
  pub fn trades(&self) -> &[Trade] {
    &self.trades
  }

  /// Returns the optional `assets` value.
  #[inline]
  pub const fn assets(&self) -> Option<&BTreeMap<SmolStr, AccountAsset>> {
    self.assets.as_ref()
  }

  /// Returns the optional `funding_history` slice.
  #[inline]
  pub fn funding_history(&self) -> Option<&[PositionFunding]> {
    self.funding_history.as_deref()
  }

  /// Returns the optional `bo_position` value.
  #[inline]
  pub const fn bo_position(&self) -> Option<&AccountBinaryOptionsPosition> {
    self.bo_position.as_ref()
  }

  /// Returns the optional `transaction_time` value.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }
}

/// Margin/balance summary block (`cross_stats` / `total_stats`) inside [`WsUserStats`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserStatsGroup {
  collateral: Decimal,
  portfolio_value: Decimal,
  leverage: Decimal,
  available_balance: Decimal,
  margin_usage: Decimal,
  buying_power: Decimal,
}

impl WsUserStatsGroup {
  /// Returns collateral value.
  #[inline]
  pub const fn collateral(&self) -> Decimal {
    self.collateral
  }

  /// Returns total portfolio value.
  #[inline]
  pub const fn portfolio_value(&self) -> Decimal {
    self.portfolio_value
  }

  /// Returns effective leverage.
  #[inline]
  pub const fn leverage(&self) -> Decimal {
    self.leverage
  }

  /// Returns available balance.
  #[inline]
  pub const fn available_balance(&self) -> Decimal {
    self.available_balance
  }

  /// Returns margin usage ratio.
  #[inline]
  pub const fn margin_usage(&self) -> Decimal {
    self.margin_usage
  }

  /// Returns buying power.
  #[inline]
  pub const fn buying_power(&self) -> Decimal {
    self.buying_power
  }
}

/// Account financial health payload inside [`WsUserStatsUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserStats {
  collateral: Decimal,
  portfolio_value: Decimal,
  leverage: Decimal,
  available_balance: Decimal,
  margin_usage: Decimal,
  buying_power: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  account_trading_mode: Option<AccountTradingMode>,
  #[cfg_attr(feature = "serde", serde(default))]
  cross_stats: Option<WsUserStatsGroup>,
  #[cfg_attr(feature = "serde", serde(default))]
  total_stats: Option<WsUserStatsGroup>,
}

impl WsUserStats {
  /// Returns collateral value.
  #[inline]
  pub const fn collateral(&self) -> Decimal {
    self.collateral
  }

  /// Returns portfolio value.
  #[inline]
  pub const fn portfolio_value(&self) -> Decimal {
    self.portfolio_value
  }

  /// Returns available balance.
  #[inline]
  pub const fn available_balance(&self) -> Decimal {
    self.available_balance
  }

  /// Returns the account trading mode, if present.
  #[inline]
  pub const fn account_trading_mode(&self) -> Option<AccountTradingMode> {
    self.account_trading_mode
  }

  /// Returns cross-margin sub-stats, if present.
  #[inline]
  pub const fn cross_stats(&self) -> Option<&WsUserStatsGroup> {
    self.cross_stats.as_ref()
  }

  /// Returns total-account sub-stats, if present.
  #[inline]
  pub const fn total_stats(&self) -> Option<&WsUserStatsGroup> {
    self.total_stats.as_ref()
  }

  /// Returns the `leverage` field (`leverage`).
  #[inline]
  pub const fn leverage(&self) -> Decimal {
    self.leverage
  }

  /// Returns the `margin_usage` field (`margin usage`).
  #[inline]
  pub const fn margin_usage(&self) -> Decimal {
    self.margin_usage
  }

  /// Returns the `buying_power` field (`buying power`).
  #[inline]
  pub const fn buying_power(&self) -> Decimal {
    self.buying_power
  }
}

/// Account statistics message (`subscribed/user_stats` or `update/user_stats`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserStatsUpdate {
  channel: SmolStr,
  stats: WsUserStats,
  timestamp: i64,
}

impl WsUserStatsUpdate {
  /// Returns the channel name (`"user_stats:{account_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns account margin/balance statistics.
  #[inline]
  pub const fn stats(&self) -> &WsUserStats {
    &self.stats
  }

  /// Returns the server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }
}

/// Account transaction execution/rejection batch (`subscribed/account_tx` or `update/account_tx`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountTx {
  channel: SmolStr,
  txs: Vec<EnrichedTx>,
}

impl WsAccountTx {
  /// Returns the channel name (`"account_tx:{account_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns transactions in this update.
  #[inline]
  pub fn txs(&self) -> &[EnrichedTx] {
    &self.txs
  }
}

/// Account orders across all markets (`subscribed/account_all_orders` or `update/account_all_orders`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllOrders {
  channel: SmolStr,
  orders: BTreeMap<SmolStr, Vec<Order>>,
}

impl WsAccountAllOrders {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns orders keyed by market ID string.
  #[inline]
  pub const fn orders(&self) -> &BTreeMap<SmolStr, Vec<Order>> {
    &self.orders
  }
}

/// Account orders on a single market (`subscribed/account_orders` or `update/account_orders`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountOrders {
  account: AccountIndex,
  channel: SmolStr,
  nonce: Nonce,
  orders: BTreeMap<SmolStr, Vec<Order>>,
}

impl WsAccountOrders {
  /// Returns the account index.
  #[inline]
  pub const fn account(&self) -> AccountIndex {
    self.account
  }

  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the update nonce.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns orders keyed by market ID string.
  #[inline]
  pub const fn orders(&self) -> &BTreeMap<SmolStr, Vec<Order>> {
    &self.orders
  }
}

/// Account trades stream (`subscribed/account_all_trades` or `update/account_all_trades`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllTrades {
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  trades: BTreeMap<SmolStr, Vec<Trade>>,
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  monthly_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_volume: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_volume: Option<f64>,
}

impl WsAccountAllTrades {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns trades keyed by market ID string.
  #[inline]
  pub const fn trades(&self) -> &BTreeMap<SmolStr, Vec<Trade>> {
    &self.trades
  }

  /// Returns the optional `total_volume` value.
  #[inline]
  pub const fn total_volume(&self) -> Option<f64> {
    self.total_volume
  }

  /// Returns the optional `monthly_volume` value.
  #[inline]
  pub const fn monthly_volume(&self) -> Option<f64> {
    self.monthly_volume
  }

  /// Returns the optional `weekly_volume` value.
  #[inline]
  pub const fn weekly_volume(&self) -> Option<f64> {
    self.weekly_volume
  }

  /// Returns the optional `daily_volume` value.
  #[inline]
  pub const fn daily_volume(&self) -> Option<f64> {
    self.daily_volume
  }
}

/// Account positions stream (`subscribed/account_all_positions` or `update/account_all_positions`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllPositions {
  #[cfg_attr(feature = "serde", serde(default))]
  bo_positions: BTreeMap<SmolStr, AccountBinaryOptionsPosition>,
  channel: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  positions: BTreeMap<SmolStr, AccountPosition>,
  #[cfg_attr(feature = "serde", serde(default))]
  shares: Vec<PublicPoolShare>,
  #[cfg_attr(feature = "serde", serde(default))]
  last_funding_round: Option<BTreeMap<SmolStr, Decimal>>,
  #[cfg_attr(feature = "serde", serde(default))]
  last_funding_discount: Option<BTreeMap<SmolStr, Decimal>>,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

impl WsAccountAllPositions {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns perpetual positions keyed by market ID string.
  #[inline]
  pub const fn positions(&self) -> &BTreeMap<SmolStr, AccountPosition> {
    &self.positions
  }

  /// Returns pool shares.
  #[inline]
  pub fn shares(&self) -> &[PublicPoolShare] {
    &self.shares
  }

  /// Returns the `bo_positions` value.
  #[inline]
  pub const fn bo_positions(&self) -> &BTreeMap<SmolStr, AccountBinaryOptionsPosition> {
    &self.bo_positions
  }

  /// Returns the optional `last_funding_round` value.
  #[inline]
  pub const fn last_funding_round(&self) -> Option<&BTreeMap<SmolStr, Decimal>> {
    self.last_funding_round.as_ref()
  }

  /// Returns the optional `last_funding_discount` value.
  #[inline]
  pub const fn last_funding_discount(&self) -> Option<&BTreeMap<SmolStr, Decimal>> {
    self.last_funding_discount.as_ref()
  }

  /// Returns the optional `transaction_time` value.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }
}

/// Account spot asset balances stream (`subscribed/account_all_assets` or `update/account_all_assets`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllAssets {
  assets: BTreeMap<SmolStr, AccountAsset>,
  channel: SmolStr,
  timestamp: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

impl WsAccountAllAssets {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns assets keyed by asset ID string.
  #[inline]
  pub const fn assets(&self) -> &BTreeMap<SmolStr, AccountAsset> {
    &self.assets
  }

  /// Returns the server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the optional `transaction_time` value.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }
}

/// Per-asset spot average entry price entry inside [`WsAccountSpotAvgEntryPrices`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAvgEntryPrice {
  asset_id: u16,
  avg_entry_price: Decimal,
  asset_size: Decimal,
  last_trade_id: TradeId,
}

impl WsAvgEntryPrice {
  /// Returns the asset ID.
  #[inline]
  pub const fn asset_id(&self) -> u16 {
    self.asset_id
  }

  /// Returns the average entry price.
  #[inline]
  pub const fn avg_entry_price(&self) -> Decimal {
    self.avg_entry_price
  }

  /// Returns the asset balance size.
  #[inline]
  pub const fn asset_size(&self) -> Decimal {
    self.asset_size
  }

  /// Returns the last trade ID incorporated into this average price.
  #[inline]
  pub const fn last_trade_id(&self) -> TradeId {
    self.last_trade_id
  }
}

/// Spot average entry prices message (`account_spot_avg_entry_prices`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountSpotAvgEntryPrices {
  avg_entry_prices: BTreeMap<SmolStr, WsAvgEntryPrice>,
  channel: SmolStr,
  timestamp: i64,
}

impl WsAccountSpotAvgEntryPrices {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns average entry prices keyed by asset ID string.
  #[inline]
  pub const fn avg_entry_prices(&self) -> &BTreeMap<SmolStr, WsAvgEntryPrice> {
    &self.avg_entry_prices
  }

  /// Returns the server timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }
}

/// Public pool data update (`subscribed/pool_data` or `update/pool_data`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPoolData {
  channel: SmolStr,
  account: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  trades: BTreeMap<SmolStr, Vec<Trade>>,
  #[cfg_attr(feature = "serde", serde(default))]
  orders: BTreeMap<SmolStr, Vec<Order>>,
  #[cfg_attr(feature = "serde", serde(default))]
  positions: BTreeMap<SmolStr, Vec<AccountPosition>>,
  #[cfg_attr(feature = "serde", serde(default))]
  shares: Vec<PublicPoolShare>,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_histories: BTreeMap<SmolStr, Vec<PositionFunding>>,
}

impl WsPoolData {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the pool account index.
  #[inline]
  pub const fn account(&self) -> AccountIndex {
    self.account
  }

  /// Returns the `trades` value.
  #[inline]
  pub const fn trades(&self) -> &BTreeMap<SmolStr, Vec<Trade>> {
    &self.trades
  }

  /// Returns the `orders` value.
  #[inline]
  pub const fn orders(&self) -> &BTreeMap<SmolStr, Vec<Order>> {
    &self.orders
  }

  /// Returns the `positions` value.
  #[inline]
  pub const fn positions(&self) -> &BTreeMap<SmolStr, Vec<AccountPosition>> {
    &self.positions
  }

  /// Returns the `shares` items.
  #[inline]
  pub fn shares(&self) -> &[PublicPoolShare] {
    &self.shares
  }

  /// Returns the `funding_histories` value.
  #[inline]
  pub const fn funding_histories(&self) -> &BTreeMap<SmolStr, Vec<PositionFunding>> {
    &self.funding_histories
  }
}

/// Public pool info update (`subscribed/pool_info` or `update/pool_info`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPoolInfoUpdate {
  channel: SmolStr,
  pool_info: PublicPoolInfo,
}

impl WsPoolInfoUpdate {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the pool performance metrics.
  #[inline]
  pub const fn pool_info(&self) -> &PublicPoolInfo {
    &self.pool_info
  }
}

/// Liquidation notification body inside [`WsNotificationContent::Liquidation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLiquidationNotification {
  id: SmolStr,
  is_ask: bool,
  usdc_amount: Decimal,
  size: Decimal,
  market_index: MarketId,
  price: Decimal,
  timestamp: i64,
  avg_price: Decimal,
}

impl WsLiquidationNotification {
  /// Returns the notification ID.
  #[inline]
  pub fn id(&self) -> &str {
    self.id.as_str()
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the liquidated size.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Returns the liquidation price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the `is_ask` field (`is ask`).
  #[inline]
  pub const fn is_ask(&self) -> bool {
    self.is_ask
  }

  /// Returns the `usdc_amount` field (`usdc amount`).
  #[inline]
  pub const fn usdc_amount(&self) -> Decimal {
    self.usdc_amount
  }

  /// Returns the `timestamp` field (`timestamp`).
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the `avg_price` field (`avg price`).
  #[inline]
  pub const fn avg_price(&self) -> Decimal {
    self.avg_price
  }
}

/// Deleverage notification body inside [`WsNotificationContent::Deleverage`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsDeleverageNotification {
  id: SmolStr,
  usdc_amount: Decimal,
  size: Decimal,
  market_index: MarketId,
  settlement_price: Decimal,
  timestamp: i64,
}

impl WsDeleverageNotification {
  /// Returns the notification ID.
  #[inline]
  pub fn id(&self) -> &str {
    self.id.as_str()
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the deleveraged size.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Returns the settlement price.
  #[inline]
  pub const fn settlement_price(&self) -> Decimal {
    self.settlement_price
  }

  /// Returns the `usdc_amount` field (`usdc amount`).
  #[inline]
  pub const fn usdc_amount(&self) -> Decimal {
    self.usdc_amount
  }

  /// Returns the `timestamp` field (`timestamp`).
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }
}

/// Announcement notification body inside [`WsNotificationContent::Announcement`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAnnouncementNotification {
  title: SmolStr,
  content: String,
  created_at: i64,
}

impl WsAnnouncementNotification {
  /// Returns the announcement title.
  #[inline]
  pub fn title(&self) -> &str {
    self.title.as_str()
  }

  /// Returns the announcement body text.
  #[inline]
  pub fn content(&self) -> &str {
    self.content.as_str()
  }

  /// Returns the creation timestamp in Unix seconds.
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }
}

/// Discriminated content payload inside [`WsNotification`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum WsNotificationContent {
  /// Liquidation notification.
  Liquidation(WsLiquidationNotification),
  /// Auto-deleverage notification.
  Deleverage(WsDeleverageNotification),
  /// Announcement notification.
  Announcement(WsAnnouncementNotification),
}

/// Single notification record inside [`WsNotificationsUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNotification {
  id: SmolStr,
  created_at: Timestamp,
  updated_at: Timestamp,
  kind: SmolStr,
  account_index: AccountIndex,
  content: WsNotificationContent,
  ack: bool,
  #[cfg_attr(feature = "serde", serde(default))]
  acked_at: Option<Timestamp>,
}

impl WsNotification {
  /// Returns the notification ID.
  #[inline]
  pub fn id(&self) -> &str {
    self.id.as_str()
  }

  /// Returns the notification kind string (`"liquidation"`, `"deleverage"`, `"announcement"`).
  #[inline]
  pub fn kind(&self) -> &str {
    self.kind.as_str()
  }

  /// Returns the target account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the typed notification content.
  #[inline]
  pub const fn content(&self) -> &WsNotificationContent {
    &self.content
  }

  /// Returns whether the notification has been acknowledged.
  #[inline]
  pub const fn ack(&self) -> bool {
    self.ack
  }

  /// Returns the acknowledgement timestamp, if acknowledged.
  #[inline]
  pub const fn acked_at(&self) -> Option<Timestamp> {
    self.acked_at
  }

  /// Returns the `created_at` field (`created at`).
  #[inline]
  pub const fn created_at(&self) -> Timestamp {
    self.created_at
  }

  /// Returns the `updated_at` field (`updated at`).
  #[inline]
  pub const fn updated_at(&self) -> Timestamp {
    self.updated_at
  }
}

/// Notifications batch message (`subscribed/notification` or `update/notification`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNotificationsUpdate {
  channel: SmolStr,
  notifs: Vec<WsNotification>,
}

impl WsNotificationsUpdate {
  /// Returns the channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the notifications in this batch.
  #[inline]
  pub fn notifs(&self) -> &[WsNotification] {
    &self.notifs
  }
}

/// Live points message on Lighter Robinhood Chain (`subscribed/live_points` or `update/live_points`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLivePoints {
  channel: SmolStr,
  total_live_points: f64,
}

impl WsLivePoints {
  /// Returns the channel name (`"live_points:{account_id}"`).
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the accrued live points total.
  #[inline]
  pub const fn total_live_points(&self) -> f64 {
    self.total_live_points
  }
}

/// Server-to-client WebSocket JSON envelope from `wss://mainnet.zklighter.elliot.ai/stream`.
#[derive(Debug, Clone, PartialEq, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsMessage {
  /// Initial connection greeting (`"type": "connected"`).
  Connected(WsConnected),
  /// In-band connection authentication confirmation (`"type": "authenticated"`).
  Authenticated,
  /// Server heartbeat ping (`"type": "ping"`).
  Ping,
  /// Server heartbeat pong (`"type": "pong"`).
  Pong,
  /// Graceful server draining notification (`"type": "shutdown"`).
  Shutdown(WsShutdown),
  /// Request or subscription error (`{"error": {"code": ..., "message": ...}}`).
  Error(WsErrorEnvelope),
  /// Order book snapshot (`"type": "subscribed/order_book"`).
  SubscribedOrderBook(Box<WsOrderBookUpdate>),
  /// Order book incremental delta (`"type": "update/order_book"`).
  UpdateOrderBook(Box<WsOrderBookUpdate>),
  /// Best bid/offer snapshot (`"type": "subscribed/ticker"`).
  SubscribedTicker(Box<WsTickerUpdate>),
  /// Best bid/offer update (`"type": "update/ticker"`).
  UpdateTicker(Box<WsTickerUpdate>),
  /// Perpetual market stats snapshot (`"type": "subscribed/market_stats"`).
  SubscribedMarketStats(Box<WsMarketStatsUpdate>),
  /// Perpetual market stats update (`"type": "update/market_stats"`).
  UpdateMarketStats(Box<WsMarketStatsUpdate>),
  /// Spot market stats snapshot (`"type": "subscribed/spot_market_stats"`).
  SubscribedSpotMarketStats(Box<WsSpotMarketStatsUpdate>),
  /// Spot market stats update (`"type": "update/spot_market_stats"`).
  UpdateSpotMarketStats(Box<WsSpotMarketStatsUpdate>),
  /// Public trade snapshot (`"type": "subscribed/trade"`).
  SubscribedTrade(Box<WsTradeUpdate>),
  /// Public trade update (`"type": "update/trade"`).
  UpdateTrade(Box<WsTradeUpdate>),
  /// Trade candlestick snapshot (`"type": "subscribed/candle"`).
  SubscribedCandle(Box<WsCandleUpdate>),
  /// Trade candlestick update (`"type": "update/candle"`).
  UpdateCandle(Box<WsCandleUpdate>),
  /// Mark-price candlestick snapshot (`"type": "subscribed/mark_price_candle"`).
  SubscribedMarkPriceCandle(Box<WsMarkPriceCandleUpdate>),
  /// Mark-price candlestick update (`"type": "update/mark_price_candle"`).
  UpdateMarkPriceCandle(Box<WsMarkPriceCandleUpdate>),
  /// Block height snapshot (`"type": "subscribed/height"`).
  SubscribedHeight(WsHeightUpdate),
  /// Block height update (`"type": "update/height"`).
  UpdateHeight(WsHeightUpdate),
  /// Unified account snapshot (`"type": "subscribed/account_all"`).
  SubscribedAccountAll(Box<WsAccountAll>),
  /// Unified account update (`"type": "update/account_all"`).
  UpdateAccountAll(Box<WsAccountAll>),
  /// Single-market account snapshot (`"type": "subscribed/account_market"`).
  SubscribedAccountMarket(Box<WsAccountMarket>),
  /// Single-market account update (`"type": "update/account_market"`).
  UpdateAccountMarket(Box<WsAccountMarket>),
  /// User stats snapshot (`"type": "subscribed/user_stats"`).
  SubscribedUserStats(Box<WsUserStatsUpdate>),
  /// User stats update (`"type": "update/user_stats"`).
  UpdateUserStats(Box<WsUserStatsUpdate>),
  /// Account transaction snapshot (`"type": "subscribed/account_tx"`).
  SubscribedAccountTx(Box<WsAccountTx>),
  /// Account transaction update (`"type": "update/account_tx"`).
  UpdateAccountTx(Box<WsAccountTx>),
  /// All-market account orders snapshot (`"type": "subscribed/account_all_orders"`).
  SubscribedAccountAllOrders(Box<WsAccountAllOrders>),
  /// All-market account orders update (`"type": "update/account_all_orders"`).
  UpdateAccountAllOrders(Box<WsAccountAllOrders>),
  /// Single-market account orders snapshot (`"type": "subscribed/account_orders"`).
  SubscribedAccountOrders(Box<WsAccountOrders>),
  /// Single-market account orders update (`"type": "update/account_orders"`).
  UpdateAccountOrders(Box<WsAccountOrders>),
  /// Account trades snapshot (`"type": "subscribed/account_all_trades"`).
  SubscribedAccountAllTrades(Box<WsAccountAllTrades>),
  /// Account trades update (`"type": "update/account_all_trades"`).
  UpdateAccountAllTrades(Box<WsAccountAllTrades>),
  /// Account positions snapshot (`"type": "subscribed/account_all_positions"`).
  SubscribedAccountAllPositions(Box<WsAccountAllPositions>),
  /// Account positions update (`"type": "update/account_all_positions"`).
  UpdateAccountAllPositions(Box<WsAccountAllPositions>),
  /// Account assets snapshot (`"type": "subscribed/account_all_assets"`).
  SubscribedAccountAllAssets(Box<WsAccountAllAssets>),
  /// Account assets update (`"type": "update/account_all_assets"`).
  UpdateAccountAllAssets(Box<WsAccountAllAssets>),
  /// Spot average entry prices snapshot (`"type": "subscribed/account_spot_avg_entry_prices"`).
  SubscribedAccountSpotAvgEntryPrices(Box<WsAccountSpotAvgEntryPrices>),
  /// Spot average entry prices update (`"type": "update/account_spot_avg_entry_prices"`).
  UpdateAccountSpotAvgEntryPrices(Box<WsAccountSpotAvgEntryPrices>),
  /// Pool data snapshot (`"type": "subscribed/pool_data"`).
  SubscribedPoolData(Box<WsPoolData>),
  /// Pool data update (`"type": "update/pool_data"`).
  UpdatePoolData(Box<WsPoolData>),
  /// Pool info snapshot (`"type": "subscribed/pool_info"`).
  SubscribedPoolInfo(Box<WsPoolInfoUpdate>),
  /// Pool info update (`"type": "update/pool_info"`).
  UpdatePoolInfo(Box<WsPoolInfoUpdate>),
  /// Notification snapshot (`"type": "subscribed/notification"`).
  SubscribedNotification(Box<WsNotificationsUpdate>),
  /// Notification update (`"type": "update/notification"`).
  UpdateNotification(Box<WsNotificationsUpdate>),
  /// Live points snapshot (`"type": "subscribed/live_points"`).
  SubscribedLivePoints(WsLivePoints),
  /// Live points update (`"type": "update/live_points"`).
  UpdateLivePoints(WsLivePoints),
}

impl WsMessage {
  /// Returns the wire `"type"` tag for typed messages, or `None` for untyped error envelopes.
  #[inline]
  pub const fn message_type(&self) -> Option<&'static str> {
    Some(match self {
      Self::Connected(_) => "connected",
      Self::Authenticated => "authenticated",
      Self::Ping => "ping",
      Self::Pong => "pong",
      Self::Shutdown(_) => "shutdown",
      Self::Error(_) => return None,
      Self::SubscribedOrderBook(_) => "subscribed/order_book",
      Self::UpdateOrderBook(_) => "update/order_book",
      Self::SubscribedTicker(_) => "subscribed/ticker",
      Self::UpdateTicker(_) => "update/ticker",
      Self::SubscribedMarketStats(_) => "subscribed/market_stats",
      Self::UpdateMarketStats(_) => "update/market_stats",
      Self::SubscribedSpotMarketStats(_) => "subscribed/spot_market_stats",
      Self::UpdateSpotMarketStats(_) => "update/spot_market_stats",
      Self::SubscribedTrade(_) => "subscribed/trade",
      Self::UpdateTrade(_) => "update/trade",
      Self::SubscribedCandle(_) => "subscribed/candle",
      Self::UpdateCandle(_) => "update/candle",
      Self::SubscribedMarkPriceCandle(_) => "subscribed/mark_price_candle",
      Self::UpdateMarkPriceCandle(_) => "update/mark_price_candle",
      Self::SubscribedHeight(_) => "subscribed/height",
      Self::UpdateHeight(_) => "update/height",
      Self::SubscribedAccountAll(_) => "subscribed/account_all",
      Self::UpdateAccountAll(_) => "update/account_all",
      Self::SubscribedAccountMarket(_) => "subscribed/account_market",
      Self::UpdateAccountMarket(_) => "update/account_market",
      Self::SubscribedUserStats(_) => "subscribed/user_stats",
      Self::UpdateUserStats(_) => "update/user_stats",
      Self::SubscribedAccountTx(_) => "subscribed/account_tx",
      Self::UpdateAccountTx(_) => "update/account_tx",
      Self::SubscribedAccountAllOrders(_) => "subscribed/account_all_orders",
      Self::UpdateAccountAllOrders(_) => "update/account_all_orders",
      Self::SubscribedAccountOrders(_) => "subscribed/account_orders",
      Self::UpdateAccountOrders(_) => "update/account_orders",
      Self::SubscribedAccountAllTrades(_) => "subscribed/account_all_trades",
      Self::UpdateAccountAllTrades(_) => "update/account_all_trades",
      Self::SubscribedAccountAllPositions(_) => "subscribed/account_all_positions",
      Self::UpdateAccountAllPositions(_) => "update/account_all_positions",
      Self::SubscribedAccountAllAssets(_) => "subscribed/account_all_assets",
      Self::UpdateAccountAllAssets(_) => "update/account_all_assets",
      Self::SubscribedAccountSpotAvgEntryPrices(_) => "subscribed/account_spot_avg_entry_prices",
      Self::UpdateAccountSpotAvgEntryPrices(_) => "update/account_spot_avg_entry_prices",
      Self::SubscribedPoolData(_) => "subscribed/pool_data",
      Self::UpdatePoolData(_) => "update/pool_data",
      Self::SubscribedPoolInfo(_) => "subscribed/pool_info",
      Self::UpdatePoolInfo(_) => "update/pool_info",
      Self::SubscribedNotification(_) => "subscribed/notification",
      Self::UpdateNotification(_) => "update/notification",
      Self::SubscribedLivePoints(_) => "subscribed/live_points",
      Self::UpdateLivePoints(_) => "update/live_points",
    })
  }
}

#[cfg(feature = "serde")]
mod serde_impls {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  use super::*;

  #[derive(Serialize, Deserialize)]
  #[serde(tag = "type")]
  enum TypedWsMessage {
    #[serde(rename = "connected")]
    Connected(WsConnected),
    #[serde(rename = "authenticated")]
    Authenticated,
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "shutdown")]
    Shutdown(WsShutdown),
    #[serde(rename = "subscribed/order_book")]
    SubscribedOrderBook(Box<WsOrderBookUpdate>),
    #[serde(rename = "update/order_book")]
    UpdateOrderBook(Box<WsOrderBookUpdate>),
    #[serde(rename = "subscribed/ticker")]
    SubscribedTicker(Box<WsTickerUpdate>),
    #[serde(rename = "update/ticker")]
    UpdateTicker(Box<WsTickerUpdate>),
    #[serde(rename = "subscribed/market_stats")]
    SubscribedMarketStats(Box<WsMarketStatsUpdate>),
    #[serde(rename = "update/market_stats")]
    UpdateMarketStats(Box<WsMarketStatsUpdate>),
    #[serde(rename = "subscribed/spot_market_stats")]
    SubscribedSpotMarketStats(Box<WsSpotMarketStatsUpdate>),
    #[serde(rename = "update/spot_market_stats")]
    UpdateSpotMarketStats(Box<WsSpotMarketStatsUpdate>),
    #[serde(rename = "subscribed/trade")]
    SubscribedTrade(Box<WsTradeUpdate>),
    #[serde(rename = "update/trade")]
    UpdateTrade(Box<WsTradeUpdate>),
    #[serde(rename = "subscribed/candle")]
    SubscribedCandle(Box<WsCandleUpdate>),
    #[serde(rename = "update/candle")]
    UpdateCandle(Box<WsCandleUpdate>),
    #[serde(rename = "subscribed/mark_price_candle")]
    SubscribedMarkPriceCandle(Box<WsMarkPriceCandleUpdate>),
    #[serde(rename = "update/mark_price_candle")]
    UpdateMarkPriceCandle(Box<WsMarkPriceCandleUpdate>),
    #[serde(rename = "subscribed/height")]
    SubscribedHeight(WsHeightUpdate),
    #[serde(rename = "update/height")]
    UpdateHeight(WsHeightUpdate),
    #[serde(rename = "subscribed/account_all")]
    SubscribedAccountAll(Box<WsAccountAll>),
    #[serde(rename = "update/account_all")]
    UpdateAccountAll(Box<WsAccountAll>),
    #[serde(rename = "subscribed/account_market")]
    SubscribedAccountMarket(Box<WsAccountMarket>),
    #[serde(rename = "update/account_market")]
    UpdateAccountMarket(Box<WsAccountMarket>),
    #[serde(rename = "subscribed/user_stats")]
    SubscribedUserStats(Box<WsUserStatsUpdate>),
    #[serde(rename = "update/user_stats")]
    UpdateUserStats(Box<WsUserStatsUpdate>),
    #[serde(rename = "subscribed/account_tx")]
    SubscribedAccountTx(Box<WsAccountTx>),
    #[serde(rename = "update/account_tx")]
    UpdateAccountTx(Box<WsAccountTx>),
    #[serde(rename = "subscribed/account_all_orders")]
    SubscribedAccountAllOrders(Box<WsAccountAllOrders>),
    #[serde(rename = "update/account_all_orders")]
    UpdateAccountAllOrders(Box<WsAccountAllOrders>),
    #[serde(rename = "subscribed/account_orders")]
    SubscribedAccountOrders(Box<WsAccountOrders>),
    #[serde(rename = "update/account_orders")]
    UpdateAccountOrders(Box<WsAccountOrders>),
    #[serde(rename = "subscribed/account_all_trades")]
    SubscribedAccountAllTrades(Box<WsAccountAllTrades>),
    #[serde(rename = "update/account_all_trades")]
    UpdateAccountAllTrades(Box<WsAccountAllTrades>),
    #[serde(rename = "subscribed/account_all_positions")]
    SubscribedAccountAllPositions(Box<WsAccountAllPositions>),
    #[serde(rename = "update/account_all_positions")]
    UpdateAccountAllPositions(Box<WsAccountAllPositions>),
    #[serde(rename = "subscribed/account_all_assets")]
    SubscribedAccountAllAssets(Box<WsAccountAllAssets>),
    #[serde(rename = "update/account_all_assets")]
    UpdateAccountAllAssets(Box<WsAccountAllAssets>),
    #[serde(rename = "subscribed/account_spot_avg_entry_prices")]
    SubscribedAccountSpotAvgEntryPrices(Box<WsAccountSpotAvgEntryPrices>),
    #[serde(rename = "update/account_spot_avg_entry_prices")]
    UpdateAccountSpotAvgEntryPrices(Box<WsAccountSpotAvgEntryPrices>),
    #[serde(rename = "subscribed/pool_data")]
    SubscribedPoolData(Box<WsPoolData>),
    #[serde(rename = "update/pool_data")]
    UpdatePoolData(Box<WsPoolData>),
    #[serde(rename = "subscribed/pool_info")]
    SubscribedPoolInfo(Box<WsPoolInfoUpdate>),
    #[serde(rename = "update/pool_info")]
    UpdatePoolInfo(Box<WsPoolInfoUpdate>),
    #[serde(rename = "subscribed/notification")]
    SubscribedNotification(Box<WsNotificationsUpdate>),
    #[serde(rename = "update/notification")]
    UpdateNotification(Box<WsNotificationsUpdate>),
    #[serde(rename = "subscribed/live_points")]
    SubscribedLivePoints(WsLivePoints),
    #[serde(rename = "update/live_points")]
    UpdateLivePoints(WsLivePoints),
  }

  #[derive(Deserialize)]
  #[serde(untagged)]
  enum WsMessageWire {
    Typed(TypedWsMessage),
    Error(WsErrorEnvelope),
  }

  impl Serialize for WsMessage {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Error(err) => err.serialize(serializer),
        other => {
          let typed = match other {
            Self::Connected(v) => TypedWsMessage::Connected(v.clone()),
            Self::Authenticated => TypedWsMessage::Authenticated,
            Self::Ping => TypedWsMessage::Ping,
            Self::Pong => TypedWsMessage::Pong,
            Self::Shutdown(v) => TypedWsMessage::Shutdown(*v),
            Self::Error(_) => unreachable!(),
            Self::SubscribedOrderBook(v) => TypedWsMessage::SubscribedOrderBook(v.clone()),
            Self::UpdateOrderBook(v) => TypedWsMessage::UpdateOrderBook(v.clone()),
            Self::SubscribedTicker(v) => TypedWsMessage::SubscribedTicker(v.clone()),
            Self::UpdateTicker(v) => TypedWsMessage::UpdateTicker(v.clone()),
            Self::SubscribedMarketStats(v) => TypedWsMessage::SubscribedMarketStats(v.clone()),
            Self::UpdateMarketStats(v) => TypedWsMessage::UpdateMarketStats(v.clone()),
            Self::SubscribedSpotMarketStats(v) => {
              TypedWsMessage::SubscribedSpotMarketStats(v.clone())
            }
            Self::UpdateSpotMarketStats(v) => TypedWsMessage::UpdateSpotMarketStats(v.clone()),
            Self::SubscribedTrade(v) => TypedWsMessage::SubscribedTrade(v.clone()),
            Self::UpdateTrade(v) => TypedWsMessage::UpdateTrade(v.clone()),
            Self::SubscribedCandle(v) => TypedWsMessage::SubscribedCandle(v.clone()),
            Self::UpdateCandle(v) => TypedWsMessage::UpdateCandle(v.clone()),
            Self::SubscribedMarkPriceCandle(v) => {
              TypedWsMessage::SubscribedMarkPriceCandle(v.clone())
            }
            Self::UpdateMarkPriceCandle(v) => TypedWsMessage::UpdateMarkPriceCandle(v.clone()),
            Self::SubscribedHeight(v) => TypedWsMessage::SubscribedHeight(v.clone()),
            Self::UpdateHeight(v) => TypedWsMessage::UpdateHeight(v.clone()),
            Self::SubscribedAccountAll(v) => TypedWsMessage::SubscribedAccountAll(v.clone()),
            Self::UpdateAccountAll(v) => TypedWsMessage::UpdateAccountAll(v.clone()),
            Self::SubscribedAccountMarket(v) => TypedWsMessage::SubscribedAccountMarket(v.clone()),
            Self::UpdateAccountMarket(v) => TypedWsMessage::UpdateAccountMarket(v.clone()),
            Self::SubscribedUserStats(v) => TypedWsMessage::SubscribedUserStats(v.clone()),
            Self::UpdateUserStats(v) => TypedWsMessage::UpdateUserStats(v.clone()),
            Self::SubscribedAccountTx(v) => TypedWsMessage::SubscribedAccountTx(v.clone()),
            Self::UpdateAccountTx(v) => TypedWsMessage::UpdateAccountTx(v.clone()),
            Self::SubscribedAccountAllOrders(v) => {
              TypedWsMessage::SubscribedAccountAllOrders(v.clone())
            }
            Self::UpdateAccountAllOrders(v) => TypedWsMessage::UpdateAccountAllOrders(v.clone()),
            Self::SubscribedAccountOrders(v) => TypedWsMessage::SubscribedAccountOrders(v.clone()),
            Self::UpdateAccountOrders(v) => TypedWsMessage::UpdateAccountOrders(v.clone()),
            Self::SubscribedAccountAllTrades(v) => {
              TypedWsMessage::SubscribedAccountAllTrades(v.clone())
            }
            Self::UpdateAccountAllTrades(v) => TypedWsMessage::UpdateAccountAllTrades(v.clone()),
            Self::SubscribedAccountAllPositions(v) => {
              TypedWsMessage::SubscribedAccountAllPositions(v.clone())
            }
            Self::UpdateAccountAllPositions(v) => {
              TypedWsMessage::UpdateAccountAllPositions(v.clone())
            }
            Self::SubscribedAccountAllAssets(v) => {
              TypedWsMessage::SubscribedAccountAllAssets(v.clone())
            }
            Self::UpdateAccountAllAssets(v) => TypedWsMessage::UpdateAccountAllAssets(v.clone()),
            Self::SubscribedAccountSpotAvgEntryPrices(v) => {
              TypedWsMessage::SubscribedAccountSpotAvgEntryPrices(v.clone())
            }
            Self::UpdateAccountSpotAvgEntryPrices(v) => {
              TypedWsMessage::UpdateAccountSpotAvgEntryPrices(v.clone())
            }
            Self::SubscribedPoolData(v) => TypedWsMessage::SubscribedPoolData(v.clone()),
            Self::UpdatePoolData(v) => TypedWsMessage::UpdatePoolData(v.clone()),
            Self::SubscribedPoolInfo(v) => TypedWsMessage::SubscribedPoolInfo(v.clone()),
            Self::UpdatePoolInfo(v) => TypedWsMessage::UpdatePoolInfo(v.clone()),
            Self::SubscribedNotification(v) => TypedWsMessage::SubscribedNotification(v.clone()),
            Self::UpdateNotification(v) => TypedWsMessage::UpdateNotification(v.clone()),
            Self::SubscribedLivePoints(v) => TypedWsMessage::SubscribedLivePoints(v.clone()),
            Self::UpdateLivePoints(v) => TypedWsMessage::UpdateLivePoints(v.clone()),
          };
          typed.serialize(serializer)
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for WsMessage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      match WsMessageWire::deserialize(deserializer)? {
        WsMessageWire::Error(err) => Ok(Self::Error(err)),
        WsMessageWire::Typed(typed) => Ok(match typed {
          TypedWsMessage::Connected(v) => Self::Connected(v),
          TypedWsMessage::Authenticated => Self::Authenticated,
          TypedWsMessage::Ping => Self::Ping,
          TypedWsMessage::Pong => Self::Pong,
          TypedWsMessage::Shutdown(v) => Self::Shutdown(v),
          TypedWsMessage::SubscribedOrderBook(v) => Self::SubscribedOrderBook(v),
          TypedWsMessage::UpdateOrderBook(v) => Self::UpdateOrderBook(v),
          TypedWsMessage::SubscribedTicker(v) => Self::SubscribedTicker(v),
          TypedWsMessage::UpdateTicker(v) => Self::UpdateTicker(v),
          TypedWsMessage::SubscribedMarketStats(v) => Self::SubscribedMarketStats(v),
          TypedWsMessage::UpdateMarketStats(v) => Self::UpdateMarketStats(v),
          TypedWsMessage::SubscribedSpotMarketStats(v) => Self::SubscribedSpotMarketStats(v),
          TypedWsMessage::UpdateSpotMarketStats(v) => Self::UpdateSpotMarketStats(v),
          TypedWsMessage::SubscribedTrade(v) => Self::SubscribedTrade(v),
          TypedWsMessage::UpdateTrade(v) => Self::UpdateTrade(v),
          TypedWsMessage::SubscribedCandle(v) => Self::SubscribedCandle(v),
          TypedWsMessage::UpdateCandle(v) => Self::UpdateCandle(v),
          TypedWsMessage::SubscribedMarkPriceCandle(v) => Self::SubscribedMarkPriceCandle(v),
          TypedWsMessage::UpdateMarkPriceCandle(v) => Self::UpdateMarkPriceCandle(v),
          TypedWsMessage::SubscribedHeight(v) => Self::SubscribedHeight(v),
          TypedWsMessage::UpdateHeight(v) => Self::UpdateHeight(v),
          TypedWsMessage::SubscribedAccountAll(v) => Self::SubscribedAccountAll(v),
          TypedWsMessage::UpdateAccountAll(v) => Self::UpdateAccountAll(v),
          TypedWsMessage::SubscribedAccountMarket(v) => Self::SubscribedAccountMarket(v),
          TypedWsMessage::UpdateAccountMarket(v) => Self::UpdateAccountMarket(v),
          TypedWsMessage::SubscribedUserStats(v) => Self::SubscribedUserStats(v),
          TypedWsMessage::UpdateUserStats(v) => Self::UpdateUserStats(v),
          TypedWsMessage::SubscribedAccountTx(v) => Self::SubscribedAccountTx(v),
          TypedWsMessage::UpdateAccountTx(v) => Self::UpdateAccountTx(v),
          TypedWsMessage::SubscribedAccountAllOrders(v) => Self::SubscribedAccountAllOrders(v),
          TypedWsMessage::UpdateAccountAllOrders(v) => Self::UpdateAccountAllOrders(v),
          TypedWsMessage::SubscribedAccountOrders(v) => Self::SubscribedAccountOrders(v),
          TypedWsMessage::UpdateAccountOrders(v) => Self::UpdateAccountOrders(v),
          TypedWsMessage::SubscribedAccountAllTrades(v) => Self::SubscribedAccountAllTrades(v),
          TypedWsMessage::UpdateAccountAllTrades(v) => Self::UpdateAccountAllTrades(v),
          TypedWsMessage::SubscribedAccountAllPositions(v) => {
            Self::SubscribedAccountAllPositions(v)
          }
          TypedWsMessage::UpdateAccountAllPositions(v) => Self::UpdateAccountAllPositions(v),
          TypedWsMessage::SubscribedAccountAllAssets(v) => Self::SubscribedAccountAllAssets(v),
          TypedWsMessage::UpdateAccountAllAssets(v) => Self::UpdateAccountAllAssets(v),
          TypedWsMessage::SubscribedAccountSpotAvgEntryPrices(v) => {
            Self::SubscribedAccountSpotAvgEntryPrices(v)
          }
          TypedWsMessage::UpdateAccountSpotAvgEntryPrices(v) => {
            Self::UpdateAccountSpotAvgEntryPrices(v)
          }
          TypedWsMessage::SubscribedPoolData(v) => Self::SubscribedPoolData(v),
          TypedWsMessage::UpdatePoolData(v) => Self::UpdatePoolData(v),
          TypedWsMessage::SubscribedPoolInfo(v) => Self::SubscribedPoolInfo(v),
          TypedWsMessage::UpdatePoolInfo(v) => Self::UpdatePoolInfo(v),
          TypedWsMessage::SubscribedNotification(v) => Self::SubscribedNotification(v),
          TypedWsMessage::UpdateNotification(v) => Self::UpdateNotification(v),
          TypedWsMessage::SubscribedLivePoints(v) => Self::SubscribedLivePoints(v),
          TypedWsMessage::UpdateLivePoints(v) => Self::UpdateLivePoints(v),
        }),
      }
    }
  }
}
