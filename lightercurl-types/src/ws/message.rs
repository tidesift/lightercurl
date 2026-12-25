// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::{boxed::Box, collections::BTreeMap, string::String, vec::Vec};

use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{AccountTradingMode, ErrorCode},
  error::ApiError,
  ids::{AccountIndex, BlockHeight, MarketId, Nonce, TradeId},
  rest::{
    account::{
      AccountAsset, AccountBinaryOptionsPosition, AccountPosition, Order, PositionFunding,
      PublicPoolInfo, PublicPoolShare,
    },
    market::{AggregatedTrade, Candle, MarkPriceCandle, Trade},
    tx::EnrichedTx,
  },
};

/// Initial connection greeting payload (`{"session_id": "...", "type": "connected"}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsConnected {
  /// The server-assigned WebSocket session UUID, if present.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  session_id: Option<Utf8Bytes>,
}

/// Graceful shutdown warning sent before the server closes with WebSocket code `1012`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsShutdown {
  /// The remaining milliseconds before the server closes the connection.
  close_in_ms: i64,
}

/// Server acknowledgement that a channel subscription was removed
/// (`{"type": "unsubscribed", "channel": "order_book:4096"}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUnsubscribed {
  /// The server colon-delimited channel name (for example `"order_book:4096"`).
  #[view(new(into))]
  channel: Utf8Bytes,
}

/// Sequencer acceptance reply for a WebSocket `"type": "jsonapi/sendtx"` submission.
///
/// A `code == 200` response indicates acceptance into the sequencer queue rather than final
/// execution; final status is delivered on `account_tx` or via `GET /api/v1/tx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSendTxResponse {
  /// Echoed client correlation ID, if supplied on the request.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<Utf8Bytes>,
  /// The response status code (`200` on acceptance).
  code: ErrorCode,
  /// Optional status message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The accepted L2 transaction hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
  /// The predicted execution timestamp in Unix milliseconds, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  predicted_execution_time_ms: Option<i64>,
  /// Remaining volume quota, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  volume_quota_remaining: Option<i64>,
  /// Remaining `sendTx` quota in the current window, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  remaining_send_tx: Option<i64>,
  /// Remaining `cancelTx` quota in the current window, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  remaining_cancel_tx: Option<i64>,
}

/// Sequencer acceptance reply for a WebSocket `"type": "jsonapi/sendtxbatch"` submission.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSendTxBatchResponse {
  /// Echoed client correlation ID, if supplied on the request.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<Utf8Bytes>,
  /// The response status code (`200` on acceptance).
  code: ErrorCode,
  /// Optional status message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The accepted L2 transaction hashes in batch submission order.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  tx_hash: Vec<Utf8Bytes>,
  /// The predicted execution timestamp in Unix milliseconds, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  predicted_execution_time_ms: Option<i64>,
  /// Remaining volume quota, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  volume_quota_remaining: Option<i64>,
  /// Remaining `sendTx` quota in the current window, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  remaining_send_tx: Option<i64>,
  /// Remaining `cancelTx` quota in the current window, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  remaining_cancel_tx: Option<i64>,
}

/// Server-reported WebSocket error envelope (`{"error": {"code": ..., "message": ...}}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsErrorEnvelope {
  /// The optional error frame type tag.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "type", default, skip_serializing_if = "Option::is_none")
  )]
  kind: Option<Utf8Bytes>,
  /// The optional client request correlation ID.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<Utf8Bytes>,
  /// The Lighter API error code and message.
  error: ApiError,
}

/// Price/size level inside WebSocket `order_book` and `ticker` messages.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderBookLevel {
  /// The level price.
  price: Decimal,
  /// The aggregated level size (`0` deletes the level in incremental updates).
  size: Decimal,
}

/// Inner `order_book` payload inside [`WsOrderBookUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderBook {
  /// The nested status code (`0`).
  code: ErrorCode,
  /// Ask levels in this snapshot or delta.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  asks: Vec<WsOrderBookLevel>,
  /// Bid levels in this snapshot or delta.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  bids: Vec<WsOrderBookLevel>,
  /// The API-server monotonic offset.
  offset: i64,
  /// The matching-engine ending nonce of this batch.
  nonce: Nonce,
  /// The last update timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
  /// The starting matching-engine nonce (must equal the previous update's `nonce`).
  #[cfg_attr(feature = "serde", serde(default))]
  begin_nonce: Option<Nonce>,
}

/// Order-book snapshot or incremental delta (`subscribed/order_book` or `update/order_book`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderBookUpdate {
  /// The colon-delimited channel name (`"order_book:{market_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The update timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
  /// The API-server offset.
  offset: i64,
  /// The inner order-book state or delta.
  order_book: WsOrderBook,
  /// The server message timestamp in Unix milliseconds.
  timestamp: i64,
}

/// Inner best bid/offer object inside [`WsTickerUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTicker {
  /// The market symbol (`s`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  symbol: Utf8Bytes,
  /// The best ask level (`a`), if present.
  #[cfg_attr(feature = "serde", serde(rename = "a", default))]
  best_ask: Option<WsOrderBookLevel>,
  /// The best bid level (`b`), if present.
  #[cfg_attr(feature = "serde", serde(rename = "b", default))]
  best_bid: Option<WsOrderBookLevel>,
  /// The update timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
}

/// Best bid/offer message (`subscribed/ticker` or `update/ticker`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTickerUpdate {
  /// The channel name (`"ticker:{market_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The update timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_updated_at: Option<i64>,
  /// The matching-engine nonce.
  nonce: Nonce,
  /// The best bid/offer payload.
  ticker: WsTicker,
  /// The server timestamp in Unix milliseconds.
  timestamp: i64,
}

/// Perpetual market statistics entry (`market_stats` channel).
///
/// Fields beyond `market_id` are optional to support `"partial": true` incremental updates.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStats {
  /// The market symbol, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  symbol: Option<Utf8Bytes>,
  /// The market ID.
  market_id: MarketId,
  /// The index price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  index_price: Option<Decimal>,
  /// The mark price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  mark_price: Option<Decimal>,
  /// The mid price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  mid_price: Option<Decimal>,
  /// The best ask price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  best_ask_price: Option<Decimal>,
  /// The best bid price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  best_bid_price: Option<Decimal>,
  /// Current open interest in base units, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest: Option<Decimal>,
  /// Open interest limit, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_limit: Option<Decimal>,
  /// Open interest in USD, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_usd: Option<Decimal>,
  /// Small funding rate clamp, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  funding_clamp_small: Option<Decimal>,
  /// Large funding rate clamp, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  funding_clamp_big: Option<Decimal>,
  /// Last trade price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_trade_price: Option<Decimal>,
  /// The upcoming estimated funding rate, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  current_funding_rate: Option<Decimal>,
  /// The last settled funding rate, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  funding_rate: Option<Decimal>,
  /// Next funding settlement timestamp in Unix milliseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  funding_timestamp: Option<i64>,
  /// 24-hour base volume, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_base_token_volume: Option<f64>,
  /// 24-hour quote volume, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_quote_token_volume: Option<f64>,
  /// 24-hour low price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_low: Option<f64>,
  /// 24-hour high price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_high: Option<f64>,
  /// 24-hour percentage price change, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_change: Option<f64>,
  /// Base interest rate component of funding, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  base_interest_rate: Option<Decimal>,
  /// Funding premium component, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  premium: Option<Decimal>,
}

/// Polymorphic `market_stats` payload: single object for `market_stats:{id}` or map for `all`/batch.
#[derive(Debug, Clone, PartialEq, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum WsMarketStatsPayload {
  /// Single-market statistics object.
  Single(Box<WsMarketStats>),
  /// Map keyed by decimal market ID string.
  Many(BTreeMap<Utf8Bytes, WsMarketStats>),
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for WsMarketStatsPayload {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>,
  {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum WsMarketStatsPayloadRepr {
      Single(Box<WsMarketStats>),
      Many(BTreeMap<Utf8Bytes, WsMarketStats>),
    }

    Ok(
      match Option::<WsMarketStatsPayloadRepr>::deserialize(deserializer)? {
        Some(WsMarketStatsPayloadRepr::Single(single)) => Self::Single(single),
        Some(WsMarketStatsPayloadRepr::Many(many)) => Self::Many(many),
        None => Self::Many(BTreeMap::new()),
      },
    )
  }
}

/// Perpetual market statistics update (`subscribed/market_stats` or `update/market_stats`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStatsUpdate {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The single-market or multi-market stats payload.
  // Said here, so that a missing key is an error. serde would hand it to the reader
  // of the payload as if it were `null`.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "WsMarketStatsPayload::deserialize")
  )]
  market_stats: WsMarketStatsPayload,
  /// The server timestamp in Unix milliseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  timestamp: Option<i64>,
}

/// Spot market statistics entry (`spot_market_stats` channel).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotMarketStats {
  /// The spot pair symbol, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  symbol: Option<Utf8Bytes>,
  /// The market ID.
  market_id: MarketId,
  /// Oracle index price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  index_price: Option<Decimal>,
  /// The mid price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  mid_price: Option<Decimal>,
  /// The best ask price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  best_ask_price: Option<Decimal>,
  /// The best bid price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  best_bid_price: Option<Decimal>,
  /// Last trade price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_trade_price: Option<Decimal>,
  /// 24-hour base volume, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_base_token_volume: Option<f64>,
  /// 24-hour quote volume, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_quote_token_volume: Option<f64>,
  /// 24-hour low price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_low: Option<f64>,
  /// 24-hour high price, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_high: Option<f64>,
  /// 24-hour percentage price change, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_change: Option<f64>,
}

/// Polymorphic `spot_market_stats` payload: single object or map keyed by market ID.
#[derive(Debug, Clone, PartialEq, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum WsSpotMarketStatsPayload {
  /// Single-market spot statistics object.
  Single(Box<WsSpotMarketStats>),
  /// Map keyed by decimal market ID string.
  Many(BTreeMap<Utf8Bytes, WsSpotMarketStats>),
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for WsSpotMarketStatsPayload {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>,
  {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum WsSpotMarketStatsPayloadRepr {
      Single(Box<WsSpotMarketStats>),
      Many(BTreeMap<Utf8Bytes, WsSpotMarketStats>),
    }

    Ok(
      match Option::<WsSpotMarketStatsPayloadRepr>::deserialize(deserializer)? {
        Some(WsSpotMarketStatsPayloadRepr::Single(single)) => Self::Single(single),
        Some(WsSpotMarketStatsPayloadRepr::Many(many)) => Self::Many(many),
        None => Self::Many(BTreeMap::new()),
      },
    )
  }
}

/// Spot market statistics update (`subscribed/spot_market_stats` or `update/spot_market_stats`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotMarketStatsUpdate {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The spot stats payload.
  // Said here, so that a missing key is an error. serde would hand it to the reader
  // of the payload as if it were `null`.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "WsSpotMarketStatsPayload::deserialize")
  )]
  spot_market_stats: WsSpotMarketStatsPayload,
  /// The server timestamp in Unix milliseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  timestamp: Option<i64>,
}

/// Public trade batch update (`subscribed/trade` or `update/trade`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTradeUpdate {
  /// The channel name (`"trade:{market_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Liquidation trade fills.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  liquidation_trades: Vec<Trade>,
  /// The matching-engine nonce, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  nonce: Option<Nonce>,
  /// Regular trade fills.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  trades: Vec<Trade>,
}

/// Live trade candlestick update (`subscribed/candle` or `update/candle`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsCandleUpdate {
  /// The channel name (`"candle:{market_id}:{resolution}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The server timestamp in Unix milliseconds.
  timestamp: i64,
  /// Up to 2 live/just-closed candlesticks.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  candles: Vec<Candle>,
}

/// Live mark-price candlestick update (`subscribed/mark_price_candle` or `update/mark_price_candle`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarkPriceCandleUpdate {
  /// The channel name (`"mark_price_candle:{market_id}:{resolution}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The server timestamp in Unix milliseconds.
  timestamp: i64,
  /// Mark-price candlesticks.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  candles: Vec<MarkPriceCandle>,
}

/// Rollup block height update (`subscribed/height` or `update/height`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsHeightUpdate {
  /// The channel name (`"height"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The current L2 block height.
  height: BlockHeight,
  /// The optional server timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  timestamp: Option<i64>,
}

/// Unified account snapshot or delta (`subscribed/account_all` or `update/account_all`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAll {
  /// The account index.
  account: AccountIndex,
  /// Updated spot/collateral assets (`None` when unchanged/null on deltas).
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Option<BTreeMap<Utf8Bytes, AccountAsset>>,
  /// Binary-options positions keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  bo_positions: BTreeMap<Utf8Bytes, AccountBinaryOptionsPosition>,
  /// The channel name (`"account_all:{account_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// 24-hour trade count, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_trades_count: Option<i64>,
  /// 24-hour trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_volume: Option<f64>,
  /// 7-day trade count, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_trades_count: Option<i64>,
  /// 7-day trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_volume: Option<f64>,
  /// 30-day trade count, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  monthly_trades_count: Option<i64>,
  /// 30-day trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  monthly_volume: Option<f64>,
  /// Cumulative trade count, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_trades_count: Option<i64>,
  /// Cumulative trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Option<f64>,
  /// Funding payments keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  funding_histories: BTreeMap<Utf8Bytes, Vec<PositionFunding>>,
  /// Perpetual positions keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  positions: BTreeMap<Utf8Bytes, AccountPosition>,
  /// Pool shares held by the account.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  shares: Vec<PublicPoolShare>,
  /// Trade fills keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  trades: BTreeMap<Utf8Bytes, Vec<Trade>>,
  /// The transaction execution time in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

/// Single-market account snapshot or delta (`subscribed/account_market` or `update/account_market`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountMarket {
  /// The account index.
  account: AccountIndex,
  /// Updated spot/collateral assets keyed by asset ID string, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Option<BTreeMap<Utf8Bytes, AccountAsset>>,
  /// The channel name (`"account_market:{market_id}:{account_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Funding history records on this market, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  funding_history: Option<Vec<PositionFunding>>,
  /// Orders on this market.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  orders: Vec<Order>,
  /// The perpetual position on this market, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  position: Option<AccountPosition>,
  /// The binary-options position on this market, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  bo_position: Option<AccountBinaryOptionsPosition>,
  /// Trades on this market.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  trades: Vec<Trade>,
  /// Transaction execution time in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

/// Margin/balance summary block (`cross_stats` / `total_stats`) inside [`WsUserStats`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserStatsGroup {
  /// Collateral value.
  collateral: Decimal,
  /// Total portfolio value.
  portfolio_value: Decimal,
  /// Effective leverage.
  leverage: Decimal,
  /// Available balance.
  available_balance: Decimal,
  /// Margin usage ratio.
  margin_usage: Decimal,
  /// Buying power.
  buying_power: Decimal,
}

/// Account financial health payload inside [`WsUserStatsUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserStats {
  /// Collateral value.
  collateral: Decimal,
  /// Portfolio value.
  portfolio_value: Decimal,
  /// Effective leverage.
  leverage: Decimal,
  /// Available balance.
  available_balance: Decimal,
  /// Margin usage ratio.
  margin_usage: Decimal,
  /// Buying power.
  buying_power: Decimal,
  /// The account trading mode, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  account_trading_mode: Option<AccountTradingMode>,
  /// Cross-margin sub-stats, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  cross_stats: Option<WsUserStatsGroup>,
  /// Total-account sub-stats, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  total_stats: Option<WsUserStatsGroup>,
}

/// Account statistics message (`subscribed/user_stats` or `update/user_stats`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserStatsUpdate {
  /// The channel name (`"user_stats:{account_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Account margin/balance statistics.
  stats: WsUserStats,
  /// The server timestamp in Unix milliseconds.
  timestamp: i64,
}

/// Account transaction execution/rejection batch (`subscribed/account_tx` or `update/account_tx`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountTx {
  /// The channel name (`"account_tx:{account_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Transactions in this update.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  txs: Vec<EnrichedTx>,
}

/// Account orders across all markets (`subscribed/account_all_orders` or `update/account_all_orders`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllOrders {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Orders keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs")
  )]
  orders: BTreeMap<Utf8Bytes, Vec<Order>>,
}

/// Account orders on a single market (`subscribed/account_orders` or `update/account_orders`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountOrders {
  /// The account index.
  account: AccountIndex,
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The update nonce.
  nonce: Nonce,
  /// Orders keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs")
  )]
  orders: BTreeMap<Utf8Bytes, Vec<Order>>,
}

/// Account trades stream (`subscribed/account_all_trades` or `update/account_all_trades`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllTrades {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Trades keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  trades: BTreeMap<Utf8Bytes, Vec<Trade>>,
  /// Cumulative trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Option<f64>,
  /// 30-day trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  monthly_volume: Option<f64>,
  /// 7-day trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_volume: Option<f64>,
  /// 24-hour trading volume, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_volume: Option<f64>,
}

/// Account aggregated trades snapshot or update (`subscribed/account_aggregated_trades` or
/// `update/account_aggregated_trades`).
///
/// The initial `subscribed` message always carries an empty `trades` list. Each subsequent `update`
/// carries cumulative totals per `(order_id, type, role)` subgroup.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAggregatedTrades {
  /// The colon-delimited channel name (`"account_aggregated_trades:{account_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Cumulative order-grouped fill aggregates for the account.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  trades: Vec<AggregatedTrade>,
}

/// Account positions stream (`subscribed/account_all_positions` or `update/account_all_positions`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllPositions {
  /// Binary-options positions keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  bo_positions: BTreeMap<Utf8Bytes, AccountBinaryOptionsPosition>,
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Perpetual positions keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  positions: BTreeMap<Utf8Bytes, AccountPosition>,
  /// Pool shares.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  shares: Vec<PublicPoolShare>,
  /// Most recent funding payment per market, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_funding_round: Option<BTreeMap<Utf8Bytes, Decimal>>,
  /// Most recent funding discount per market, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  last_funding_discount: Option<BTreeMap<Utf8Bytes, Decimal>>,
  /// Transaction execution time in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

/// Account spot asset balances stream (`subscribed/account_all_assets` or `update/account_all_assets`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountAllAssets {
  /// Assets keyed by asset ID string.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map")
  )]
  assets: BTreeMap<Utf8Bytes, AccountAsset>,
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The server timestamp in Unix milliseconds.
  timestamp: i64,
  /// Transaction execution time in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
}

/// Per-asset spot average entry price entry inside [`WsAccountSpotAvgEntryPrices`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAvgEntryPrice {
  /// The asset ID.
  asset_id: u16,
  /// The average entry price.
  avg_entry_price: Decimal,
  /// The asset balance size.
  asset_size: Decimal,
  /// The last trade ID incorporated into this average price.
  last_trade_id: TradeId,
}

/// Spot average entry prices message (`account_spot_avg_entry_prices`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAccountSpotAvgEntryPrices {
  /// Average entry prices keyed by asset ID string.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map")
  )]
  avg_entry_prices: BTreeMap<Utf8Bytes, WsAvgEntryPrice>,
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The server timestamp in Unix milliseconds.
  timestamp: i64,
}

/// Public pool data update (`subscribed/pool_data` or `update/pool_data`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPoolData {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The pool account index.
  account: AccountIndex,
  /// Pool trade fills keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  trades: BTreeMap<Utf8Bytes, Vec<Trade>>,
  /// Pool orders keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  orders: BTreeMap<Utf8Bytes, Vec<Order>>,
  /// Pool positions keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  positions: BTreeMap<Utf8Bytes, Vec<AccountPosition>>,
  /// Pool share holdings.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  shares: Vec<PublicPoolShare>,
  /// Pool funding histories keyed by market ID string.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map_of_vecs"
    )
  )]
  funding_histories: BTreeMap<Utf8Bytes, Vec<PositionFunding>>,
}

/// Public pool info update (`subscribed/pool_info` or `update/pool_info`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPoolInfoUpdate {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The pool performance metrics.
  pool_info: PublicPoolInfo,
}

/// Liquidation notification body inside [`WsNotificationContent::Liquidation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLiquidationNotification {
  /// The notification ID.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// Whether the liquidated side was ask.
  is_ask: bool,
  /// USDC notional amount liquidated.
  usdc_amount: Decimal,
  /// The liquidated size.
  size: Decimal,
  /// The market ID.
  market_index: MarketId,
  /// The liquidation price.
  price: Decimal,
  /// The liquidation timestamp.
  timestamp: i64,
  /// The average fill price.
  avg_price: Decimal,
}

/// Deleverage notification body inside [`WsNotificationContent::Deleverage`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsDeleverageNotification {
  /// The notification ID.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// USDC notional amount deleveraged.
  usdc_amount: Decimal,
  /// The deleveraged size.
  size: Decimal,
  /// The market ID.
  market_index: MarketId,
  /// The settlement price.
  settlement_price: Decimal,
  /// The deleverage timestamp.
  timestamp: i64,
}

/// Announcement notification body inside [`WsNotificationContent::Announcement`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAnnouncementNotification {
  /// The announcement title.
  #[view(get(const = false))]
  title: Utf8Bytes,
  /// The announcement body text.
  content: String,
  /// The creation timestamp in Unix seconds.
  created_at: i64,
}

/// Discriminated content payload inside [`WsNotification`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNotification {
  /// The notification ID.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// Notification creation timestamp.
  #[view(get(by = copy))]
  created_at: Timestamp,
  /// Notification last-update timestamp.
  #[view(get(by = copy))]
  updated_at: Timestamp,
  /// The notification kind string (`"liquidation"`, `"deleverage"`, `"announcement"`).
  #[view(get(const = false))]
  kind: Utf8Bytes,
  /// The target account index.
  account_index: AccountIndex,
  /// The typed notification content.
  content: WsNotificationContent,
  /// Whether the notification has been acknowledged.
  ack: bool,
  /// The acknowledgement timestamp, if acknowledged.
  #[view(get(by = copy))]
  #[cfg_attr(feature = "serde", serde(default))]
  acked_at: Option<Timestamp>,
}

/// Notifications batch message (`subscribed/notification` or `update/notification`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNotificationsUpdate {
  /// The channel name.
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The notifications in this batch.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  notifs: Vec<WsNotification>,
}

/// Live points message on Lighter Robinhood Chain (`subscribed/live_points` or `update/live_points`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLivePoints {
  /// The channel name (`"live_points:{account_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// The accrued live points total.
  total_live_points: f64,
}

/// Server-to-client WebSocket JSON envelope from `wss://mainnet.zklighter.elliot.ai/stream`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
  /// Channel unsubscription acknowledgement (`"type": "unsubscribed"`).
  Unsubscribed(WsUnsubscribed),
  /// Sequencer acceptance reply for `"type": "jsonapi/sendtx"`.
  SendTxResponse(WsSendTxResponse),
  /// Sequencer acceptance reply for `"type": "jsonapi/sendtxbatch"`.
  SendTxBatchResponse(WsSendTxBatchResponse),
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
  /// Account aggregated trades snapshot (`"type": "subscribed/account_aggregated_trades"`).
  SubscribedAccountAggregatedTrades(Box<WsAccountAggregatedTrades>),
  /// Account aggregated trades update (`"type": "update/account_aggregated_trades"`).
  UpdateAccountAggregatedTrades(Box<WsAccountAggregatedTrades>),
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
      Self::Unsubscribed(_) => "unsubscribed",
      Self::SendTxResponse(_) => "jsonapi/sendtx",
      Self::SendTxBatchResponse(_) => "jsonapi/sendtxbatch",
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
      Self::SubscribedAccountAggregatedTrades(_) => "subscribed/account_aggregated_trades",
      Self::UpdateAccountAggregatedTrades(_) => "update/account_aggregated_trades",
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
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  enum TypedWsMessage {
    #[serde(rename = "connected")]
    Connected(WsConnected),
    #[serde(rename = "authenticated")]
    Authenticated {},
    #[serde(rename = "ping")]
    Ping {},
    #[serde(rename = "pong")]
    Pong {},
    #[serde(rename = "shutdown")]
    Shutdown(WsShutdown),
    #[serde(rename = "unsubscribed")]
    Unsubscribed(WsUnsubscribed),
    #[serde(rename = "jsonapi/sendtx")]
    SendTxResponse(WsSendTxResponse),
    #[serde(rename = "jsonapi/sendtxbatch")]
    SendTxBatchResponse(WsSendTxBatchResponse),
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
    #[serde(rename = "subscribed/account_aggregated_trades")]
    SubscribedAccountAggregatedTrades(Box<WsAccountAggregatedTrades>),
    #[serde(rename = "update/account_aggregated_trades")]
    UpdateAccountAggregatedTrades(Box<WsAccountAggregatedTrades>),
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
            Self::Authenticated => TypedWsMessage::Authenticated {},
            Self::Ping => TypedWsMessage::Ping {},
            Self::Pong => TypedWsMessage::Pong {},
            Self::Shutdown(v) => TypedWsMessage::Shutdown(*v),
            Self::Unsubscribed(v) => TypedWsMessage::Unsubscribed(v.clone()),
            Self::SendTxResponse(v) => TypedWsMessage::SendTxResponse(v.clone()),
            Self::SendTxBatchResponse(v) => TypedWsMessage::SendTxBatchResponse(v.clone()),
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
            Self::SubscribedAccountAggregatedTrades(v) => {
              TypedWsMessage::SubscribedAccountAggregatedTrades(v.clone())
            }
            Self::UpdateAccountAggregatedTrades(v) => {
              TypedWsMessage::UpdateAccountAggregatedTrades(v.clone())
            }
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
          TypedWsMessage::Authenticated {} => Self::Authenticated,
          TypedWsMessage::Ping {} => Self::Ping,
          TypedWsMessage::Pong {} => Self::Pong,
          TypedWsMessage::Shutdown(v) => Self::Shutdown(v),
          TypedWsMessage::Unsubscribed(v) => Self::Unsubscribed(v),
          TypedWsMessage::SendTxResponse(v) => Self::SendTxResponse(v),
          TypedWsMessage::SendTxBatchResponse(v) => Self::SendTxBatchResponse(v),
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
          TypedWsMessage::SubscribedAccountAggregatedTrades(v) => {
            Self::SubscribedAccountAggregatedTrades(v)
          }
          TypedWsMessage::UpdateAccountAggregatedTrades(v) => {
            Self::UpdateAccountAggregatedTrades(v)
          }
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
