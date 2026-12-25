use std::{string::String, vec::Vec};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{
    ErrorCode, EventKind, MarketOutcome, MarketStatus, MarketType, SettlementType,
    UpDownCandleResolution,
  },
  ids::{AccountIndex, AssetId, MarketId, TradeId},
};

/// Response envelope returned by `POST /api/v1/event/create`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespCreateEvent {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Identifier assigned to the newly created binary-options event.
  #[cfg_attr(feature = "serde", serde(default))]
  event_id: i64,
}

/// Response envelope returned by `POST /api/v1/event/registerOrderBook`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespRegisterEventOrderBook {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Whether the binary-options order book was registered to the event.
  #[cfg_attr(feature = "serde", serde(default))]
  success: bool,
}

/// Market statistics snapshot nested inside [`EventOrderBookEntry`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BinaryOptionMarketStats {
  /// The binary-options market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The public market ID.
  market_id: MarketId,
  /// Current mid price (`None` when the book has no two-sided quote and emits `""`).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  mid_price: Option<Decimal>,
  /// Current best ask price (`None` when the ask side is empty and emits `""`).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  best_ask_price: Option<Decimal>,
  /// Current best bid price (`None` when the bid side is empty and emits `""`).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  best_bid_price: Option<Decimal>,
  /// Last trade price.
  last_trade_price: Decimal,
  /// 24-hour base (outcome share) volume.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_base_token_volume: f64,
  /// 24-hour quote volume.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_quote_token_volume: f64,
  /// 24-hour low price.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_low: f64,
  /// 24-hour high price.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_high: f64,
  /// 24-hour percentage price change.
  #[cfg_attr(feature = "serde", serde(default))]
  daily_price_change: f64,
  /// Cumulative quote volume over the market's lifetime.
  #[cfg_attr(feature = "serde", serde(default))]
  lifetime_quote_token_volume: f64,
  /// Cumulative outcome shares traded over the market's lifetime.
  #[cfg_attr(feature = "serde", serde(default))]
  lifetime_base_token_volume: f64,
  /// Current open interest in contracts.
  open_interest: Decimal,
  /// Lifecycle status of the market (`inactive` before trading opens, `waiting-for-settlement` once
  /// it closes).
  status: MarketStatus,
  /// Binary-options settlement outcome (`None`, `No`, or `Yes`).
  outcome: MarketOutcome,
}

/// Binary-options order book registered to an event inside [`EventDetail`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EventOrderBookEntry {
  /// The binary-options market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The public market ID.
  market_id: MarketId,
  /// The market product type (`binary_options`, `perp`, or `spot`).
  market_type: MarketType,
  /// The base asset ID.
  base_asset_id: AssetId,
  /// The quote asset ID.
  quote_asset_id: AssetId,
  /// Lifecycle status of the market.
  status: MarketStatus,
  /// Base taker fee rate.
  taker_fee: Decimal,
  /// Whether taker fees are enabled.
  #[cfg_attr(feature = "serde", serde(default))]
  is_taker_fee_enabled: bool,
  /// Base maker fee rate.
  maker_fee: Decimal,
  /// Whether maker fees are enabled.
  #[cfg_attr(feature = "serde", serde(default))]
  is_maker_fee_enabled: bool,
  /// Liquidation fee rate.
  liquidation_fee: Decimal,
  /// Minimum maker base order size.
  min_base_amount: Decimal,
  /// Minimum maker quote order notional.
  min_quote_amount: Decimal,
  /// Maximum single-order quote value.
  order_quote_limit: Decimal,
  /// Number of decimal places supported for order base sizes.
  supported_size_decimals: u8,
  /// Number of decimal places supported for order prices.
  supported_price_decimals: u8,
  /// Number of decimal places supported for quote amounts.
  supported_quote_decimals: u8,
  /// Market creation timestamp in Unix milliseconds (string-encoded on the wire).
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  /// Contract multiplier.
  multiplier: Decimal,
  /// Trading window start timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  start_timestamp: i64,
  /// Trading window end timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  end_timestamp: i64,
  /// Current open interest in contracts.
  open_interest: Decimal,
  /// Optional open interest cap in contracts.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  open_interest_limit: Option<Decimal>,
  /// Optional open interest expressed in USD.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  open_interest_usd: Option<Decimal>,
  /// Binary-options settlement outcome.
  outcome: MarketOutcome,
  /// Market operator account index.
  operator_account_index: AccountIndex,
  /// Optional fee collector account index (emitted on live deployments).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fee_collector_account_index: Option<AccountIndex>,
  /// Settlement payout cap.
  #[cfg_attr(feature = "serde", serde(default))]
  settlement_cap: i32,
  /// Settlement curve type (`Discrete` or `Continuous`).
  settlement_type: SettlementType,
  /// Final settlement price.
  #[cfg_attr(feature = "serde", serde(default))]
  settlement_price: i32,
  /// Default reference price.
  #[cfg_attr(feature = "serde", serde(default))]
  default_price: i32,
  /// Whether trading on this order book is currently frozen.
  #[cfg_attr(feature = "serde", serde(default))]
  is_frozen: bool,
  /// Market deployer identifier (for example `"lighter"`).
  #[view(get(const = false))]
  market_deployer: Utf8Bytes,
  /// Decimal places for scaled order base amounts.
  size_decimals: u8,
  /// Decimal places for scaled order prices.
  price_decimals: u8,
  /// Live market statistics for this binary-options book.
  stats: BinaryOptionMarketStats,
}

/// Binary-options event detail returned inside [`RespGetEvents`] (`GET /api/v1/events`).
///
/// Generic over `M` (the operator-defined `metadata` JSON object) so callers can deserialize into
/// a typed metadata struct or a raw JSON value without coupling `lightercurl-types` to a specific
/// JSON DOM library.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EventDetail<M> {
  /// Unique event identifier.
  event_id: i64,
  /// Human-readable event title.
  #[view(get(const = false))]
  title: Utf8Bytes,
  /// Event description text.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  /// Account index of the event creator.
  creator_account_index: AccountIndex,
  /// Event creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Series tag shared across related events.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  tag: Utf8Bytes,
  /// Event category (`one_off` or `recurrent`).
  event_kind: EventKind,
  /// Recurrence period in seconds (`0` for `one_off` events).
  #[cfg_attr(feature = "serde", serde(default))]
  recurrence_period_seconds: i32,
  /// Observation window start timestamp in Unix milliseconds.
  start_at: i64,
  /// Observation window end timestamp in Unix milliseconds.
  end_at: i64,
  /// Operator-defined event metadata JSON object.
  #[view(get(by = ref))]
  metadata: M,
  /// Registered binary-options order books belonging to this event.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  order_books: Vec<EventOrderBookEntry>,
  /// Cumulative quote token volume across all order books in this event.
  #[cfg_attr(feature = "serde", serde(default))]
  lifetime_quote_token_volume: f64,
}

/// Paginated response envelope returned by `GET /api/v1/events`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetEvents<M> {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Opaque integer pagination cursor for the next page, if more events exist.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<i64>,
  /// Matching binary-options events and their registered order books.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      bound(deserialize = "M: Deserialize<'de>"),
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  events: Vec<EventDetail<M>>,
}

/// Binary-options market currently assigned to an [`OperatorSlot`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OperatorMarket {
  /// Public market ID.
  market_id: MarketId,
  /// Market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Current market lifecycle status.
  status: MarketStatus,
  /// Open interest cap in contracts.
  open_interest_limit: Decimal,
}

/// Binary-options market slot entry inside [`RespGetOperatorMarkets`]
/// (`GET /api/v1/operatorMarkets`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OperatorSlot {
  /// Slot identifier owned by the operator.
  market_slot: i16,
  /// Market currently assigned to this slot, or `None` when the slot is vacant (`null` on the wire).
  #[cfg_attr(feature = "serde", serde(default))]
  market: Option<OperatorMarket>,
}

/// Paginated response envelope returned by `GET /api/v1/operatorMarkets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetOperatorMarkets {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Cursor for the next page of slots (omitted on the last page).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<i64>,
  /// Operator market slots, ordered ascending by `market_slot`.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  slots: Vec<OperatorSlot>,
}

/// Per-outcome binary-options PnL breakdown nested inside [`BoEventPnL`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BoOutcomePnL {
  /// Public market ID of this outcome.
  market_id: MarketId,
  /// Market symbol of this outcome.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Binary-options settlement outcome (`None`, `No`, or `Yes`).
  outcome: MarketOutcome,
  /// Market trading window end timestamp in Unix milliseconds.
  end_timestamp: i64,
  /// Realized PnL from settlement (`None` / JSON `null` until the position settles).
  #[cfg_attr(feature = "serde", serde(default))]
  settlement_pnl: Option<Decimal>,
  /// Last trade ID included in this outcome's PnL calculation.
  last_trade_id: TradeId,
  /// Total realized PnL gross of fees.
  total_pnl: Decimal,
}

/// Per-event realized binary-options PnL group nested inside [`RespGetBoPnL`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BoEventPnL {
  /// Event identifier.
  event_id: i64,
  /// Event title.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  event_title: Utf8Bytes,
  /// Event description.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  event_description: String,
  /// Summed realized PnL across this event's outcomes, gross of fees.
  total_pnl: Decimal,
  /// Per-outcome PnL breakdown for markets traded within this event.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  outcomes: Vec<BoOutcomePnL>,
}

/// Paginated response envelope returned by `GET /api/v1/portfolio/boPnl`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetBoPnL {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Realized binary-options PnL grouped by event, newest first.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  events: Vec<BoEventPnL>,
  /// Opaque pagination cursor for the next page, if more events exist.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<i64>,
}

/// Underlying oracle OHLC candlestick entry inside [`RespGetUpDownCandles`]
/// (`GET /api/v1/upDownCandles`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpDownCandle {
  /// Underlying market series symbol (for example `"btc"` or `"eth"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Up/down market window duration (for example `"30s"`, `"5m"`, `"15m"`).
  #[view(get(const = false))]
  duration: Utf8Bytes,
  /// Candle interval (`1s` or `30s`).
  resolution: UpDownCandleResolution,
  /// Bucket start timestamp in Unix seconds.
  timestamp: i64,
  /// Opening underlying provider price.
  open: Decimal,
  /// Highest underlying provider price in this bucket.
  high: Decimal,
  /// Lowest underlying provider price in this bucket.
  low: Decimal,
  /// Closing underlying provider price.
  close: Decimal,
  /// Oracle provider feed name for the last observation of the candle (for example `"chainlink"`).
  #[view(get(const = false))]
  provider: Utf8Bytes,
  /// Provider feed identifier string.
  #[view(get(const = false))]
  feed_id: Utf8Bytes,
}

/// Paginated response envelope returned by `GET /api/v1/upDownCandles`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetUpDownCandles {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Underlying oracle OHLC candles, ordered ascending by `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  candles: Vec<UpDownCandle>,
  /// Next page `start_timestamp` in Unix seconds (omitted or `0` when the range is exhausted).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<i64>,
}
