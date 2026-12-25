// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::{collections::BTreeMap, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{
    AssetMarginMode, CandleResolution, ErrorCode, FundingDirection, MarketKind, MarketOutcome,
    MarketStatus, MarketType, SettlementType, TradeRole, TradeType,
  },
  ids::{AccountIndex, AssetId, BlockHeight, ClientOrderIndex, MarketId, OrderIndex, TradeId},
};

/// Risk and routing configuration nested inside [`PerpsOrderBookDetail`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketConfig {
  /// The market margin mode flag.
  market_margin_mode: u8,
  /// The market's insurance fund account index.
  insurance_fund_account_index: AccountIndex,
  /// The liquidation mode flag.
  liquidation_mode: u8,
  /// Whether the market is currently restricted to reduce-only orders.
  force_reduce_only: bool,
  /// Whether funding fee discounts are enabled, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  funding_fee_discounts_enabled: Option<bool>,
  /// The RWA / session trading hours string (empty for 24/7 markets).
  #[view(get(const = false))]
  trading_hours: Utf8Bytes,
  /// Whether the market is hidden from default listings.
  hidden: bool,
  /// Whether RFQ execution is enabled on this market.
  rfq_enabled: bool,
}

/// Order-book metadata summary entry returned by `GET /api/v1/orderBooks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBook {
  /// The market symbol (for example `"ETH"` or `"ETH/USDC"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The public market ID.
  market_id: MarketId,
  /// The market product type (`perp`, `spot`, or `binary_options`).
  market_type: MarketType,
  /// The base asset ID (`0` for perpetuals).
  base_asset_id: AssetId,
  /// The quote asset ID (`0` for perpetuals, `3` for USDC spot).
  quote_asset_id: AssetId,
  /// The market lifecycle status.
  status: MarketStatus,
  /// The base taker fee rate string.
  taker_fee: Decimal,
  /// Whether taker fees are enabled.
  is_taker_fee_enabled: bool,
  /// The base maker fee rate string.
  maker_fee: Decimal,
  /// Whether maker fees are enabled.
  is_maker_fee_enabled: bool,
  /// The liquidation fee rate.
  liquidation_fee: Decimal,
  /// The minimum maker base order size.
  min_base_amount: Decimal,
  /// The minimum maker quote order notional.
  min_quote_amount: Decimal,
  /// The maximum single-order quote value.
  order_quote_limit: Decimal,
  /// The number of decimal places for order base sizes.
  supported_size_decimals: u8,
  /// The number of decimal places for order prices.
  supported_price_decimals: u8,
  /// The number of decimal places for quote amounts.
  supported_quote_decimals: u8,
  /// The market creation timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  /// The contract multiplier.
  multiplier: Decimal,
  /// The trading window start timestamp in Unix milliseconds (`0` if unbounded).
  start_timestamp: i64,
  /// The trading window end timestamp in Unix milliseconds (`0` if unbounded).
  end_timestamp: i64,
  /// Current open interest (string-encoded decimal on `/api/v1/orderBooks`).
  open_interest: Decimal,
  /// The open interest cap, if present (omitted on spot markets).
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_limit: Option<Decimal>,
  /// Open interest in USD, if present (omitted on spot markets).
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_usd: Option<Decimal>,
  /// The binary-options settlement outcome (`None` for perps/spot).
  outcome: MarketOutcome,
  /// The market operator account index.
  operator_account_index: AccountIndex,
  /// The optional fee collector account index.
  #[cfg_attr(feature = "serde", serde(default))]
  fee_collector_account_index: Option<AccountIndex>,
  /// The binary-options settlement payout cap.
  settlement_cap: i32,
  /// The binary-options settlement curve type.
  settlement_type: SettlementType,
  /// The binary-options settlement price.
  settlement_price: i32,
  /// The binary-options default price.
  default_price: i32,
  /// Whether order creation and modification are currently frozen.
  is_frozen: bool,
  /// The market deployer identifier (for example `"lighter"` or `"external"`).
  #[view(get(const = false))]
  market_deployer: Utf8Bytes,
}

/// Response envelope returned by `GET /api/v1/orderBooks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBooks {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The list of order books.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  order_books: Vec<OrderBook>,
}

/// Detailed perpetual market specification and 24h statistics (`GET /api/v1/orderBookDetails`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpsOrderBookDetail {
  /// The market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The public market ID.
  market_id: MarketId,
  /// The market type (`MarketType::Perp`).
  market_type: MarketType,
  /// The base asset ID.
  base_asset_id: AssetId,
  /// The quote asset ID.
  quote_asset_id: AssetId,
  /// The market status.
  status: MarketStatus,
  /// The base taker fee rate.
  taker_fee: Decimal,
  /// Whether taker fees are enabled.
  is_taker_fee_enabled: bool,
  /// The base maker fee rate.
  maker_fee: Decimal,
  /// Whether maker fees are enabled.
  is_maker_fee_enabled: bool,
  /// The liquidation fee rate.
  liquidation_fee: Decimal,
  /// The minimum maker base order size.
  min_base_amount: Decimal,
  /// The minimum maker quote order notional.
  min_quote_amount: Decimal,
  /// The maximum single-order quote value.
  order_quote_limit: Decimal,
  /// The number of decimal places for order base sizes.
  supported_size_decimals: u8,
  /// The number of decimal places for order prices.
  supported_price_decimals: u8,
  /// The number of decimal places for quote amounts.
  supported_quote_decimals: u8,
  /// The market creation timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  /// The contract multiplier.
  multiplier: Decimal,
  /// The trading window start timestamp in Unix milliseconds (`0` if unbounded).
  start_timestamp: i64,
  /// The trading window end timestamp in Unix milliseconds (`0` if unbounded).
  end_timestamp: i64,
  /// The binary-options settlement outcome.
  outcome: MarketOutcome,
  /// The market operator account index.
  operator_account_index: AccountIndex,
  /// The optional fee collector account index.
  #[cfg_attr(feature = "serde", serde(default))]
  fee_collector_account_index: Option<AccountIndex>,
  /// The binary-options settlement payout cap.
  settlement_cap: i32,
  /// The binary-options settlement curve type.
  settlement_type: SettlementType,
  /// The binary-options settlement price.
  settlement_price: i32,
  /// The binary-options default price.
  default_price: i32,
  /// Whether the order book is currently frozen.
  is_frozen: bool,
  /// The market deployer identifier.
  #[view(get(const = false))]
  market_deployer: Utf8Bytes,
  /// The decimal places for scaled order base amounts.
  size_decimals: u8,
  /// The decimal places for scaled order prices.
  price_decimals: u8,
  /// The quote multiplier.
  quote_multiplier: i64,
  /// The default initial margin fraction (in 1/10_000 ticks; `500` = 5% = 20x).
  default_initial_margin_fraction: u16,
  /// The minimum initial margin fraction (maximum leverage).
  min_initial_margin_fraction: u16,
  /// The maintenance margin fraction.
  maintenance_margin_fraction: u16,
  /// The closeout margin fraction.
  closeout_margin_fraction: u16,
  /// The current mark price.
  mark_price: Decimal,
  /// The current index price.
  index_price: Decimal,
  /// The last trade price as an IEEE-754 float.
  last_trade_price: f64,
  /// The 24-hour trade count.
  daily_trades_count: i64,
  /// 24-hour base volume.
  daily_base_token_volume: f64,
  /// 24-hour quote volume.
  daily_quote_token_volume: f64,
  /// 24-hour low price.
  daily_price_low: f64,
  /// 24-hour high price.
  daily_price_high: f64,
  /// 24-hour percentage price change.
  daily_price_change: f64,
  /// Open interest (numeric float on `PerpsOrderBookDetail`).
  open_interest: f64,
  /// The open interest cap, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_limit: Option<Decimal>,
  /// Open interest in USD, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_usd: Option<Decimal>,
  /// The daily sparkline chart points (`timestamp -> price`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  daily_chart: BTreeMap<Utf8Bytes, f64>,
  /// The market risk and feature configuration.
  market_config: MarketConfig,
  /// The LLP strategy index (`0..=7`).
  strategy_index: u8,
  /// The bitmask of market flags.
  market_flags: i64,
  /// The funding premium multiplier.
  funding_premium_multiplier: u16,
  /// The small funding rate clamp.
  funding_clamp_small: Decimal,
  /// The large funding rate clamp.
  funding_clamp_big: Decimal,
  /// The base interest rate component of funding.
  base_interest_rate: Decimal,
}

/// Detailed spot market specification and 24h statistics (`GET /api/v1/orderBookDetails`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotOrderBookDetail {
  /// The spot pair symbol (for example `"ETH/USDC"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The public market ID.
  market_id: MarketId,
  /// The market type (`MarketType::Spot`).
  market_type: MarketType,
  /// The base asset ID.
  base_asset_id: AssetId,
  /// The quote asset ID.
  quote_asset_id: AssetId,
  /// The market lifecycle status.
  status: MarketStatus,
  /// The base taker fee rate.
  taker_fee: Decimal,
  /// Whether taker fees are enabled.
  is_taker_fee_enabled: bool,
  /// The base maker fee rate.
  maker_fee: Decimal,
  /// Whether maker fees are enabled.
  is_maker_fee_enabled: bool,
  /// The liquidation fee rate.
  liquidation_fee: Decimal,
  /// The minimum maker base order size.
  min_base_amount: Decimal,
  /// The minimum maker quote order notional.
  min_quote_amount: Decimal,
  /// The maximum single-order quote value.
  order_quote_limit: Decimal,
  /// The number of decimal places for order base sizes.
  supported_size_decimals: u8,
  /// The number of decimal places for order prices.
  supported_price_decimals: u8,
  /// The number of decimal places for quote amounts.
  supported_quote_decimals: u8,
  /// The market creation timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  /// The contract multiplier.
  multiplier: Decimal,
  /// The trading window start timestamp in Unix milliseconds (`0` if unbounded).
  start_timestamp: i64,
  /// The trading window end timestamp in Unix milliseconds (`0` if unbounded).
  end_timestamp: i64,
  /// The open interest string (`"0.000000"` for spot).
  open_interest: Decimal,
  /// The binary-options settlement outcome.
  outcome: MarketOutcome,
  /// The market operator account index.
  operator_account_index: AccountIndex,
  /// The optional fee collector account index.
  #[cfg_attr(feature = "serde", serde(default))]
  fee_collector_account_index: Option<AccountIndex>,
  /// The binary-options settlement payout cap.
  settlement_cap: i32,
  /// The binary-options settlement curve type.
  settlement_type: SettlementType,
  /// The binary-options settlement price.
  settlement_price: i32,
  /// The binary-options default price.
  default_price: i32,
  /// Whether the order book is currently frozen.
  is_frozen: bool,
  /// The market deployer identifier.
  #[view(get(const = false))]
  market_deployer: Utf8Bytes,
  /// Decimal places for order base sizes.
  size_decimals: u8,
  /// Decimal places for order prices.
  price_decimals: u8,
  /// The last trade price as an IEEE-754 float.
  last_trade_price: f64,
  /// The 24-hour trade count.
  daily_trades_count: i64,
  /// 24-hour base volume.
  daily_base_token_volume: f64,
  /// 24-hour quote volume.
  daily_quote_token_volume: f64,
  /// 24-hour low price.
  daily_price_low: f64,
  /// 24-hour high price.
  daily_price_high: f64,
  /// 24-hour percentage price change.
  daily_price_change: f64,
  /// The daily sparkline chart points (`timestamp -> price`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  daily_chart: BTreeMap<Utf8Bytes, f64>,
}

/// Response envelope returned by `GET /api/v1/orderBookDetails`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookDetails {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Perpetual market details.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  order_book_details: Vec<PerpsOrderBookDetail>,
  /// Spot market details.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  spot_order_book_details: Vec<SpotOrderBookDetail>,
}

/// Individual resting order returned in `GET /api/v1/orderBookOrders`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SimpleOrder {
  /// The exchange order index.
  order_index: OrderIndex,
  /// The string-encoded order ID.
  #[view(get(const = false))]
  order_id: Utf8Bytes,
  /// The owner account index.
  owner_account_index: AccountIndex,
  /// The initial order size.
  initial_base_amount: Decimal,
  /// The remaining unfilled size.
  remaining_base_amount: Decimal,
  /// The resting limit price.
  price: Decimal,
  /// The order expiration timestamp in Unix milliseconds.
  order_expiry: i64,
  /// The execution timestamp in Unix microseconds (`0` if unavailable).
  transaction_time: i64,
}

/// Aggregated price level returned when `group_size` is requested on `GET /api/v1/orderBookOrders`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookLevel {
  /// The grouped level price.
  price: Decimal,
  /// The total remaining base size at this price level.
  size: Decimal,
  /// The number of resting orders aggregated into this level.
  orders: i64,
}

/// L2/L3 order-book snapshot returned by `GET /api/v1/orderBookOrders`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookOrders {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The total ask order count returned.
  total_asks: i64,
  /// Ask orders sorted best-first.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  asks: Vec<SimpleOrder>,
  /// The total bid order count returned.
  total_bids: i64,
  /// Bid orders sorted best-first.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  bids: Vec<SimpleOrder>,
  /// The optional tick grouping size.
  #[cfg_attr(feature = "serde", serde(default))]
  group_size: Option<Decimal>,
  /// Aggregated ask price levels when grouped.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  ask_levels: Vec<OrderBookLevel>,
  /// Aggregated bid price levels when grouped.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  bid_levels: Vec<OrderBookLevel>,
}

/// Trade execution record shared across REST (`recentTrades`, `trades`) and WebSocket streams.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Trade {
  /// The unique trade ID.
  trade_id: TradeId,
  /// The string-encoded trade ID, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  trade_id_str: Option<Utf8Bytes>,
  /// The executing L2 transaction hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
  /// The trade execution kind.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: TradeType,
  /// The market ID.
  market_id: MarketId,
  /// The market symbol, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  market_symbol: Option<Utf8Bytes>,
  /// The market product kind (`perps`, `spot`, `bo`), if present.
  #[cfg_attr(feature = "serde", serde(default))]
  market_kind: Option<MarketKind>,
  /// The executed base size.
  size: Decimal,
  /// The execution price.
  price: Decimal,
  /// The USD notional value.
  usd_amount: Decimal,
  /// The ask order index.
  ask_id: OrderIndex,
  /// The string-encoded ask order ID, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  ask_id_str: Option<Utf8Bytes>,
  /// The bid order index.
  bid_id: OrderIndex,
  /// The string-encoded bid order ID, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  bid_id_str: Option<Utf8Bytes>,
  /// The ask client order index.
  ask_client_id: ClientOrderIndex,
  /// The string-encoded ask client order ID, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  ask_client_id_str: Option<Utf8Bytes>,
  /// The bid client order index.
  bid_client_id: ClientOrderIndex,
  /// The string-encoded bid client order ID, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  bid_client_id_str: Option<Utf8Bytes>,
  /// The ask account index.
  ask_account_id: AccountIndex,
  /// The bid account index.
  bid_account_id: AccountIndex,
  /// Whether the resting maker order was the ask side.
  is_maker_ask: bool,
  /// The L2 block height.
  block_height: BlockHeight,
  /// The trade timestamp in Unix milliseconds.
  timestamp: i64,
  /// The taker fee in ticks (omitted when zero).
  #[cfg_attr(feature = "serde", serde(default))]
  taker_fee: Option<i32>,
  /// The taker position size prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_position_size_before: Option<Decimal>,
  /// The taker entry quote prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_entry_quote_before: Option<Decimal>,
  /// The taker initial margin fraction prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_initial_margin_fraction_before: Option<u16>,
  /// Whether the taker position flipped sign on this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_position_sign_changed: Option<bool>,
  /// The maker fee in ticks (omitted when zero).
  #[cfg_attr(feature = "serde", serde(default))]
  maker_fee: Option<i32>,
  /// The maker position size prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_position_size_before: Option<Decimal>,
  /// The maker entry quote prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_entry_quote_before: Option<Decimal>,
  /// The maker initial margin fraction prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_initial_margin_fraction_before: Option<u16>,
  /// Whether the maker position flipped sign on this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_position_sign_changed: Option<bool>,
  /// The execution timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  /// Realized PnL for the ask account, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  ask_account_pnl: Option<Decimal>,
  /// Realized PnL for the bid account, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  bid_account_pnl: Option<Decimal>,
  /// The integrator taker fee in ticks, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee: Option<i32>,
  /// The integrator taker fee collector account index, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee_collector_index: Option<AccountIndex>,
  /// The integrator maker fee in ticks, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee: Option<i32>,
  /// The integrator maker fee collector account index, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee_collector_index: Option<AccountIndex>,
  /// The taker allocated margin in scaled USDC prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_allocated_margin_usdc_before: Option<i64>,
  /// The taker allocated margin in scaled USDC after this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_allocated_margin_usdc_after: Option<i64>,
  /// The maker allocated margin in scaled USDC prior to this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_allocated_margin_usdc_before: Option<i64>,
  /// The maker allocated margin in scaled USDC after this trade, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_allocated_margin_usdc_after: Option<i64>,
  /// The monotonic version of the ask order, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  ask_order_version: Option<i64>,
  /// The monotonic version of the bid order, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  bid_order_version: Option<i64>,
}

/// Response envelope returned by `GET /api/v1/recentTrades` and `GET /api/v1/trades`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Trades {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The opaque pagination cursor, if more records exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// The trade records.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  trades: Vec<Trade>,
}

/// OHLCV trade candlestick bar (`GET /api/v1/candles` and `candle` WebSocket channel).
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candle {
  /// The candle open timestamp in Unix milliseconds (`t`).
  #[cfg_attr(feature = "serde", serde(rename = "t"))]
  timestamp_ms: i64,
  /// The opening price (`o`).
  #[cfg_attr(feature = "serde", serde(rename = "o"))]
  open: f64,
  /// The highest trade price (`h`).
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  high: f64,
  /// The lowest trade price (`l`).
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  low: f64,
  /// The closing price (`c`).
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  close: f64,
  /// Base-asset volume (`v`).
  #[cfg_attr(feature = "serde", serde(rename = "v"))]
  base_volume: f64,
  /// Quote-asset volume (`V`).
  #[cfg_attr(feature = "serde", serde(rename = "V"))]
  quote_volume: f64,
  /// The last trade ID included in this candle (`i`).
  #[cfg_attr(feature = "serde", serde(rename = "i"))]
  last_trade_id: TradeId,
  /// The optional raw open price (`O`), if present.
  #[cfg_attr(feature = "serde", serde(rename = "O", default))]
  open_raw: Option<f64>,
  /// The optional raw high price (`H`), if present.
  #[cfg_attr(feature = "serde", serde(rename = "H", default))]
  high_raw: Option<f64>,
  /// The optional raw low price (`L`), if present.
  #[cfg_attr(feature = "serde", serde(rename = "L", default))]
  low_raw: Option<f64>,
  /// The optional raw close price (`C`), if present.
  #[cfg_attr(feature = "serde", serde(rename = "C", default))]
  close_raw: Option<f64>,
}

/// Response envelope returned by `GET /api/v1/candles`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candles {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The candle resolution (`r`).
  #[cfg_attr(feature = "serde", serde(rename = "r"))]
  resolution: CandleResolution,
  /// The candlestick bars (`c`).
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "c",
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  candles: Vec<Candle>,
}

/// Mark-price OHLC candlestick bar (`GET /api/v1/markPriceCandles` and `mark_price_candle` WS).
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceCandle {
  /// The candle open timestamp in Unix milliseconds (`t`).
  #[cfg_attr(feature = "serde", serde(rename = "t"))]
  timestamp_ms: i64,
  /// The opening mark price (`o`).
  #[cfg_attr(feature = "serde", serde(rename = "o"))]
  open: f64,
  /// The highest mark price (`h`).
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  high: f64,
  /// The lowest mark price (`l`).
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  low: f64,
  /// The closing mark price (`c`).
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  close: f64,
  /// The number of mark-price samples aggregated into this candle (`sc`).
  #[cfg_attr(feature = "serde", serde(rename = "sc"))]
  sample_count: i64,
}

/// Response envelope returned by `GET /api/v1/markPriceCandles`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceCandles {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The candle resolution (`r`).
  #[cfg_attr(feature = "serde", serde(rename = "r"))]
  resolution: CandleResolution,
  /// The mark-price candlestick bars (`c`).
  #[cfg_attr(
    feature = "serde",
    serde(
      rename = "c",
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  candles: Vec<MarkPriceCandle>,
}

/// Cross-venue funding rate comparison item (`GET /api/v1/funding-rates`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRate {
  /// The Lighter market ID.
  market_id: MarketId,
  /// The reference venue name (for example `"lighter"`, `"binance"`, `"bybit"`, `"hyperliquid"`).
  #[view(get(const = false))]
  exchange: Utf8Bytes,
  /// The market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The funding rate as an IEEE-754 float.
  rate: f64,
}

/// Response envelope returned by `GET /api/v1/funding-rates`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRates {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Funding rate entries across venues.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  funding_rates: Vec<FundingRate>,
}

/// Historical market funding entry returned by `GET /api/v1/fundings`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Funding {
  /// The funding interval timestamp in Unix seconds.
  timestamp: i64,
  /// The funding value paid per unit position.
  value: Decimal,
  /// The funding rate.
  rate: Decimal,
  /// The paying side (`long` or `short`).
  direction: FundingDirection,
}

/// Response envelope returned by `GET /api/v1/fundings`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Fundings {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The requested funding resolution.
  resolution: CandleResolution,
  /// Historical funding samples.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  fundings: Vec<Funding>,
}

/// Per-market 24h summary inside [`ExchangeStats`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookStats {
  /// The market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The last trade price.
  last_trade_price: f64,
  /// 24-hour trade count.
  daily_trades_count: i64,
  /// 24-hour base volume.
  daily_base_token_volume: f64,
  /// 24-hour quote volume.
  daily_quote_token_volume: f64,
  /// 24-hour percentage price change.
  daily_price_change: f64,
}

/// Exchange-wide 24h volume and per-market statistics (`GET /api/v1/exchangeStats`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeStats {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The total number of listed order books.
  total: i64,
  /// Per-market statistics.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  order_book_stats: Vec<OrderBookStats>,
  /// Total 24-hour USD trading volume.
  daily_usd_volume: f64,
  /// Total 24-hour trade count.
  daily_trades_count: i64,
}

/// Registered spot / collateral asset metadata (`GET /api/v1/assetDetails`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Asset {
  /// The asset ID.
  asset_id: AssetId,
  /// The asset symbol (for example `"ETH"`, `"LIT"`, `"USDC"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// ERC-20 / Ethereum L1 decimals.
  l1_decimals: u8,
  /// L2 internal scaling decimals.
  decimals: u8,
  /// Minimum L2 transfer amount.
  min_transfer_amount: Decimal,
  /// Minimum L1 withdrawal amount.
  min_withdrawal_amount: Decimal,
  /// Multi-asset margin eligibility mode.
  margin_mode: AssetMarginMode,
  /// Current oracle index price.
  index_price: Decimal,
  /// Index price decimal places.
  price_decimals: u8,
  /// The Ethereum L1 ERC-20 contract address (`0x0` for native ETH).
  #[view(get(by = copy))]
  l1_address: Address,
  /// Multi-asset loan-to-value ratio.
  loan_to_value: Decimal,
  /// Liquidation threshold ratio.
  liquidation_threshold: Decimal,
  /// Liquidation factor.
  liquidation_factor: Decimal,
  /// Liquidation fee rate.
  liquidation_fee: Decimal,
  /// Global multi-asset supply cap.
  global_supply_cap: Decimal,
  /// Per-user multi-asset supply cap.
  user_supply_cap: Decimal,
  /// Current total supplied margin collateral.
  total_supplied: Decimal,
  /// The asset scaling multiplier.
  multiplier: Decimal,
}

/// Response envelope returned by `GET /api/v1/assetDetails`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetDetails {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Registered assets.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  asset_details: Vec<Asset>,
}

/// 24-hour hourly price series for a single market inside [`MarketPriceCharts`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketPriceChart {
  /// The market ID.
  market_id: MarketId,
  /// Hourly prices over the trailing 24 hours (mark price for perpetuals, index price for spot).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  prices: Vec<Decimal>,
}

/// Response envelope returned by `GET /api/v1/marketPriceCharts`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketPriceCharts {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The chart sampling resolution (for example `"1h"`).
  resolution: CandleResolution,
  /// Per-market 24-hour price charts.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  price_charts: Vec<MarketPriceChart>,
}

/// Per-order aggregated fill subgroup returned inside [`AggregatedTrades`] (`GET /api/v1/aggregatedTrades`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AggregatedTrade {
  /// The queried account index.
  account_index: AccountIndex,
  /// The string-encoded order index (`"0"` for synthetic entries without a normal order ID).
  #[view(get(const = false))]
  order_id: Utf8Bytes,
  /// Opaque grouping identifier returned by the indexer, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  grouping_id: Option<Utf8Bytes>,
  /// Parent TWAP order ID string if this order is a TWAP child, otherwise `None`.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  master_twap_id: Option<Utf8Bytes>,
  /// The market ID.
  market_id: MarketId,
  /// The market symbol.
  #[view(get(const = false))]
  market_symbol: Utf8Bytes,
  /// The market product category (`perps`, `spot`, or `bo`).
  market_kind: MarketKind,
  /// `true` for sell (ask), `false` for buy (bid).
  is_ask: bool,
  /// The execution trade type (`trade`, `liquidation`, `deleverage`, `market-settlement`).
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  trade_type: TradeType,
  /// The account's execution role (`maker` or `taker`).
  role: TradeRole,
  /// First fill trade ID string in this subgroup.
  #[view(get(const = false))]
  first_trade_id: Utf8Bytes,
  /// Last fill trade ID string in this subgroup.
  #[view(get(const = false))]
  last_trade_id: Utf8Bytes,
  /// First fill execution timestamp in Unix milliseconds.
  first_timestamp: i64,
  /// Last fill execution timestamp in Unix milliseconds.
  last_timestamp: i64,
  /// First fill L2 block height.
  first_block_height: BlockHeight,
  /// Last fill L2 block height.
  last_block_height: BlockHeight,
  /// Total number of individual fills aggregated in this subgroup.
  fill_count: i64,
  /// Total filled base size.
  size: Decimal,
  /// Total filled quote notional in USDC.
  usd_amount: Decimal,
  /// Position size closed by these fills, if reported by the server.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  closed_size: Option<Decimal>,
  /// Closed quote notional in USDC, if reported by the server.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  closed_usd_amount: Option<Decimal>,
  /// Realized PnL in USDC (`None` when the fills did not reduce a position).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pnl: Option<Decimal>,
  /// Size-weighted average fill price.
  average_price: Decimal,
  /// Total fee paid in `fee_asset_id` units.
  fee: Decimal,
  /// Total integrator fee paid in `fee_asset_id` units.
  integrator_fee: Decimal,
  /// Asset ID in which fees were charged (`AssetId::USDC` = `3` for USDC).
  fee_asset_id: AssetId,
  /// Position size prior to the first fill in this subgroup, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  position_size_before: Option<Decimal>,
  /// Position entry quote prior to the first fill in this subgroup, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  entry_quote_before: Option<Decimal>,
  /// Whether the position sign changed across this subgroup, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  position_sign_changed: Option<bool>,
  /// Initial margin fraction in 1/10_000 ticks prior to the first fill (`500` = 5%).
  #[cfg_attr(feature = "serde", serde(default))]
  initial_margin_fraction_before: i32,
  /// Isolated-margin allocation in scaled USDC prior to the first fill.
  #[cfg_attr(feature = "serde", serde(default))]
  allocated_margin_usdc_before: i64,
  /// Isolated-margin allocation in scaled USDC after the last fill.
  #[cfg_attr(feature = "serde", serde(default))]
  allocated_margin_usdc_after: i64,
}

/// Response envelope returned by `GET /api/v1/aggregatedTrades`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AggregatedTrades {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Opaque pagination cursor for the next page, if more order aggregates exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Aggregated per-order trade subgroups.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  trades: Vec<AggregatedTrade>,
}
