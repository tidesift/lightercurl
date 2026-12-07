use std::{collections::BTreeMap, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  enums::{
    AssetMarginMode, CandleResolution, ErrorCode, FundingDirection, MarketKind, MarketOutcome,
    MarketStatus, MarketType, SettlementType, TradeType,
  },
  ids::{AccountIndex, AssetId, BlockHeight, ClientOrderIndex, MarketId, OrderIndex, TradeId},
};

/// Risk and routing configuration nested inside [`PerpsOrderBookDetail`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketConfig {
  market_margin_mode: u8,
  insurance_fund_account_index: AccountIndex,
  liquidation_mode: u8,
  force_reduce_only: bool,
  #[cfg_attr(feature = "serde", serde(default))]
  funding_fee_discounts_enabled: Option<bool>,
  trading_hours: SmolStr,
  hidden: bool,
  rfq_enabled: bool,
}

impl MarketConfig {
  /// Returns the market margin mode flag.
  #[inline]
  pub const fn market_margin_mode(&self) -> u8 {
    self.market_margin_mode
  }

  /// Returns the market's insurance fund account index.
  #[inline]
  pub const fn insurance_fund_account_index(&self) -> AccountIndex {
    self.insurance_fund_account_index
  }

  /// Returns the liquidation mode flag.
  #[inline]
  pub const fn liquidation_mode(&self) -> u8 {
    self.liquidation_mode
  }

  /// Returns whether the market is currently restricted to reduce-only orders.
  #[inline]
  pub const fn force_reduce_only(&self) -> bool {
    self.force_reduce_only
  }

  /// Returns whether funding fee discounts are enabled, if reported.
  #[inline]
  pub const fn funding_fee_discounts_enabled(&self) -> Option<bool> {
    self.funding_fee_discounts_enabled
  }

  /// Returns the RWA / session trading hours string (empty for 24/7 markets).
  #[inline]
  pub fn trading_hours(&self) -> &str {
    self.trading_hours.as_str()
  }

  /// Returns whether the market is hidden from default listings.
  #[inline]
  pub const fn hidden(&self) -> bool {
    self.hidden
  }

  /// Returns whether RFQ execution is enabled on this market.
  #[inline]
  pub const fn rfq_enabled(&self) -> bool {
    self.rfq_enabled
  }
}

/// Order-book metadata summary entry returned by `GET /api/v1/orderBooks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBook {
  symbol: SmolStr,
  market_id: MarketId,
  market_type: MarketType,
  base_asset_id: AssetId,
  quote_asset_id: AssetId,
  status: MarketStatus,
  taker_fee: Decimal,
  is_taker_fee_enabled: bool,
  maker_fee: Decimal,
  is_maker_fee_enabled: bool,
  liquidation_fee: Decimal,
  min_base_amount: Decimal,
  min_quote_amount: Decimal,
  order_quote_limit: Decimal,
  supported_size_decimals: u8,
  supported_price_decimals: u8,
  supported_quote_decimals: u8,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  multiplier: Decimal,
  start_timestamp: i64,
  end_timestamp: i64,
  open_interest: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_limit: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_usd: Option<Decimal>,
  outcome: MarketOutcome,
  operator_account_index: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  fee_collector_account_index: Option<AccountIndex>,
  settlement_cap: i32,
  settlement_type: SettlementType,
  settlement_price: i32,
  default_price: i32,
  is_frozen: bool,
  market_deployer: SmolStr,
}

impl OrderBook {
  /// Returns the market symbol (for example `"ETH"` or `"ETH/USDC"`).
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the public market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the market product type (`perp`, `spot`, or `binary_options`).
  #[inline]
  pub const fn market_type(&self) -> MarketType {
    self.market_type
  }

  /// Returns the base asset ID (`0` for perpetuals).
  #[inline]
  pub const fn base_asset_id(&self) -> AssetId {
    self.base_asset_id
  }

  /// Returns the quote asset ID (`0` for perpetuals, `3` for USDC spot).
  #[inline]
  pub const fn quote_asset_id(&self) -> AssetId {
    self.quote_asset_id
  }

  /// Returns the market lifecycle status.
  #[inline]
  pub const fn status(&self) -> MarketStatus {
    self.status
  }

  /// Returns the base taker fee rate string.
  #[inline]
  pub const fn taker_fee(&self) -> Decimal {
    self.taker_fee
  }

  /// Returns whether taker fees are enabled.
  #[inline]
  pub const fn is_taker_fee_enabled(&self) -> bool {
    self.is_taker_fee_enabled
  }

  /// Returns the base maker fee rate string.
  #[inline]
  pub const fn maker_fee(&self) -> Decimal {
    self.maker_fee
  }

  /// Returns whether maker fees are enabled.
  #[inline]
  pub const fn is_maker_fee_enabled(&self) -> bool {
    self.is_maker_fee_enabled
  }

  /// Returns the liquidation fee rate.
  #[inline]
  pub const fn liquidation_fee(&self) -> Decimal {
    self.liquidation_fee
  }

  /// Returns the minimum maker base order size.
  #[inline]
  pub const fn min_base_amount(&self) -> Decimal {
    self.min_base_amount
  }

  /// Returns the minimum maker quote order notional.
  #[inline]
  pub const fn min_quote_amount(&self) -> Decimal {
    self.min_quote_amount
  }

  /// Returns the maximum single-order quote value.
  #[inline]
  pub const fn order_quote_limit(&self) -> Decimal {
    self.order_quote_limit
  }

  /// Returns the number of decimal places for order base sizes.
  #[inline]
  pub const fn supported_size_decimals(&self) -> u8 {
    self.supported_size_decimals
  }

  /// Returns the number of decimal places for order prices.
  #[inline]
  pub const fn supported_price_decimals(&self) -> u8 {
    self.supported_price_decimals
  }

  /// Returns the number of decimal places for quote amounts.
  #[inline]
  pub const fn supported_quote_decimals(&self) -> u8 {
    self.supported_quote_decimals
  }

  /// Returns the market creation timestamp in Unix milliseconds.
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the contract multiplier.
  #[inline]
  pub const fn multiplier(&self) -> Decimal {
    self.multiplier
  }

  /// Returns the trading window start timestamp in Unix milliseconds (`0` if unbounded).
  #[inline]
  pub const fn start_timestamp(&self) -> i64 {
    self.start_timestamp
  }

  /// Returns the trading window end timestamp in Unix milliseconds (`0` if unbounded).
  #[inline]
  pub const fn end_timestamp(&self) -> i64 {
    self.end_timestamp
  }

  /// Returns current open interest (string-encoded decimal on `/api/v1/orderBooks`).
  #[inline]
  pub const fn open_interest(&self) -> Decimal {
    self.open_interest
  }

  /// Returns the open interest cap, if present (omitted on spot markets).
  #[inline]
  pub const fn open_interest_limit(&self) -> Option<Decimal> {
    self.open_interest_limit
  }

  /// Returns open interest in USD, if present (omitted on spot markets).
  #[inline]
  pub const fn open_interest_usd(&self) -> Option<Decimal> {
    self.open_interest_usd
  }

  /// Returns the binary-options settlement outcome (`None` for perps/spot).
  #[inline]
  pub const fn outcome(&self) -> MarketOutcome {
    self.outcome
  }

  /// Returns the market operator account index.
  #[inline]
  pub const fn operator_account_index(&self) -> AccountIndex {
    self.operator_account_index
  }

  /// Returns the optional fee collector account index.
  #[inline]
  pub const fn fee_collector_account_index(&self) -> Option<AccountIndex> {
    self.fee_collector_account_index
  }

  /// Returns the binary-options settlement payout cap.
  #[inline]
  pub const fn settlement_cap(&self) -> i32 {
    self.settlement_cap
  }

  /// Returns the binary-options settlement curve type.
  #[inline]
  pub const fn settlement_type(&self) -> SettlementType {
    self.settlement_type
  }

  /// Returns the binary-options settlement price.
  #[inline]
  pub const fn settlement_price(&self) -> i32 {
    self.settlement_price
  }

  /// Returns the binary-options default price.
  #[inline]
  pub const fn default_price(&self) -> i32 {
    self.default_price
  }

  /// Returns whether order creation and modification are currently frozen.
  #[inline]
  pub const fn is_frozen(&self) -> bool {
    self.is_frozen
  }

  /// Returns the market deployer identifier (for example `"lighter"` or `"external"`).
  #[inline]
  pub fn market_deployer(&self) -> &str {
    self.market_deployer.as_str()
  }
}

/// Response envelope returned by `GET /api/v1/orderBooks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBooks {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  order_books: Vec<OrderBook>,
}

impl OrderBooks {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the list of order books.
  #[inline]
  pub fn order_books(&self) -> &[OrderBook] {
    &self.order_books
  }
}

/// Detailed perpetual market specification and 24h statistics (`GET /api/v1/orderBookDetails`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpsOrderBookDetail {
  symbol: SmolStr,
  market_id: MarketId,
  market_type: MarketType,
  base_asset_id: AssetId,
  quote_asset_id: AssetId,
  status: MarketStatus,
  taker_fee: Decimal,
  is_taker_fee_enabled: bool,
  maker_fee: Decimal,
  is_maker_fee_enabled: bool,
  liquidation_fee: Decimal,
  min_base_amount: Decimal,
  min_quote_amount: Decimal,
  order_quote_limit: Decimal,
  supported_size_decimals: u8,
  supported_price_decimals: u8,
  supported_quote_decimals: u8,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  multiplier: Decimal,
  start_timestamp: i64,
  end_timestamp: i64,
  outcome: MarketOutcome,
  operator_account_index: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  fee_collector_account_index: Option<AccountIndex>,
  settlement_cap: i32,
  settlement_type: SettlementType,
  settlement_price: i32,
  default_price: i32,
  is_frozen: bool,
  market_deployer: SmolStr,
  size_decimals: u8,
  price_decimals: u8,
  quote_multiplier: i64,
  default_initial_margin_fraction: u16,
  min_initial_margin_fraction: u16,
  maintenance_margin_fraction: u16,
  closeout_margin_fraction: u16,
  mark_price: Decimal,
  index_price: Decimal,
  last_trade_price: f64,
  daily_trades_count: i64,
  daily_base_token_volume: f64,
  daily_quote_token_volume: f64,
  daily_price_low: f64,
  daily_price_high: f64,
  daily_price_change: f64,
  open_interest: f64,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_limit: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  open_interest_usd: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_chart: BTreeMap<SmolStr, f64>,
  market_config: MarketConfig,
  strategy_index: u8,
  market_flags: i64,
  funding_premium_multiplier: u16,
  funding_clamp_small: Decimal,
  funding_clamp_big: Decimal,
  base_interest_rate: Decimal,
}

impl PerpsOrderBookDetail {
  /// Returns the market symbol.
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the public market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the market type (`MarketType::Perp`).
  #[inline]
  pub const fn market_type(&self) -> MarketType {
    self.market_type
  }

  /// Returns the market status.
  #[inline]
  pub const fn status(&self) -> MarketStatus {
    self.status
  }

  /// Returns the decimal places for scaled order base amounts.
  #[inline]
  pub const fn size_decimals(&self) -> u8 {
    self.size_decimals
  }

  /// Returns the decimal places for scaled order prices.
  #[inline]
  pub const fn price_decimals(&self) -> u8 {
    self.price_decimals
  }

  /// Returns the quote multiplier.
  #[inline]
  pub const fn quote_multiplier(&self) -> i64 {
    self.quote_multiplier
  }

  /// Returns the default initial margin fraction (in 1/10_000 ticks; `500` = 5% = 20x).
  #[inline]
  pub const fn default_initial_margin_fraction(&self) -> u16 {
    self.default_initial_margin_fraction
  }

  /// Returns the minimum initial margin fraction (maximum leverage).
  #[inline]
  pub const fn min_initial_margin_fraction(&self) -> u16 {
    self.min_initial_margin_fraction
  }

  /// Returns the maintenance margin fraction.
  #[inline]
  pub const fn maintenance_margin_fraction(&self) -> u16 {
    self.maintenance_margin_fraction
  }

  /// Returns the closeout margin fraction.
  #[inline]
  pub const fn closeout_margin_fraction(&self) -> u16 {
    self.closeout_margin_fraction
  }

  /// Returns the current mark price.
  #[inline]
  pub const fn mark_price(&self) -> Decimal {
    self.mark_price
  }

  /// Returns the current index price.
  #[inline]
  pub const fn index_price(&self) -> Decimal {
    self.index_price
  }

  /// Returns the last trade price as an IEEE-754 float.
  #[inline]
  pub const fn last_trade_price(&self) -> f64 {
    self.last_trade_price
  }

  /// Returns the 24-hour trade count.
  #[inline]
  pub const fn daily_trades_count(&self) -> i64 {
    self.daily_trades_count
  }

  /// Returns 24-hour base volume.
  #[inline]
  pub const fn daily_base_token_volume(&self) -> f64 {
    self.daily_base_token_volume
  }

  /// Returns 24-hour quote volume.
  #[inline]
  pub const fn daily_quote_token_volume(&self) -> f64 {
    self.daily_quote_token_volume
  }

  /// Returns 24-hour low price.
  #[inline]
  pub const fn daily_price_low(&self) -> f64 {
    self.daily_price_low
  }

  /// Returns 24-hour high price.
  #[inline]
  pub const fn daily_price_high(&self) -> f64 {
    self.daily_price_high
  }

  /// Returns 24-hour percentage price change.
  #[inline]
  pub const fn daily_price_change(&self) -> f64 {
    self.daily_price_change
  }

  /// Returns open interest (numeric float on `PerpsOrderBookDetail`).
  #[inline]
  pub const fn open_interest(&self) -> f64 {
    self.open_interest
  }

  /// Returns the open interest cap, if present.
  #[inline]
  pub const fn open_interest_limit(&self) -> Option<Decimal> {
    self.open_interest_limit
  }

  /// Returns open interest in USD, if present.
  #[inline]
  pub const fn open_interest_usd(&self) -> Option<Decimal> {
    self.open_interest_usd
  }

  /// Returns the daily sparkline chart points (`timestamp -> price`).
  #[inline]
  pub const fn daily_chart(&self) -> &BTreeMap<SmolStr, f64> {
    &self.daily_chart
  }

  /// Returns the market risk and feature configuration.
  #[inline]
  pub const fn market_config(&self) -> &MarketConfig {
    &self.market_config
  }

  /// Returns the LLP strategy index (`0..=7`).
  #[inline]
  pub const fn strategy_index(&self) -> u8 {
    self.strategy_index
  }

  /// Returns the bitmask of market flags.
  #[inline]
  pub const fn market_flags(&self) -> i64 {
    self.market_flags
  }

  /// Returns the funding premium multiplier.
  #[inline]
  pub const fn funding_premium_multiplier(&self) -> u16 {
    self.funding_premium_multiplier
  }

  /// Returns the small funding rate clamp.
  #[inline]
  pub const fn funding_clamp_small(&self) -> Decimal {
    self.funding_clamp_small
  }

  /// Returns the large funding rate clamp.
  #[inline]
  pub const fn funding_clamp_big(&self) -> Decimal {
    self.funding_clamp_big
  }

  /// Returns the base interest rate component of funding.
  #[inline]
  pub const fn base_interest_rate(&self) -> Decimal {
    self.base_interest_rate
  }

  /// Returns whether the order book is currently frozen.
  #[inline]
  pub const fn is_frozen(&self) -> bool {
    self.is_frozen
  }

  /// Returns the `base_asset_id` field (`base asset id`).
  #[inline]
  pub const fn base_asset_id(&self) -> AssetId {
    self.base_asset_id
  }

  /// Returns the `quote_asset_id` field (`quote asset id`).
  #[inline]
  pub const fn quote_asset_id(&self) -> AssetId {
    self.quote_asset_id
  }

  /// Returns the `taker_fee` field (`taker fee`).
  #[inline]
  pub const fn taker_fee(&self) -> Decimal {
    self.taker_fee
  }

  /// Returns the `is_taker_fee_enabled` field (`is taker fee enabled`).
  #[inline]
  pub const fn is_taker_fee_enabled(&self) -> bool {
    self.is_taker_fee_enabled
  }

  /// Returns the `maker_fee` field (`maker fee`).
  #[inline]
  pub const fn maker_fee(&self) -> Decimal {
    self.maker_fee
  }

  /// Returns the `is_maker_fee_enabled` field (`is maker fee enabled`).
  #[inline]
  pub const fn is_maker_fee_enabled(&self) -> bool {
    self.is_maker_fee_enabled
  }

  /// Returns the `liquidation_fee` field (`liquidation fee`).
  #[inline]
  pub const fn liquidation_fee(&self) -> Decimal {
    self.liquidation_fee
  }

  /// Returns the `min_base_amount` field (`min base amount`).
  #[inline]
  pub const fn min_base_amount(&self) -> Decimal {
    self.min_base_amount
  }

  /// Returns the `min_quote_amount` field (`min quote amount`).
  #[inline]
  pub const fn min_quote_amount(&self) -> Decimal {
    self.min_quote_amount
  }

  /// Returns the `order_quote_limit` field (`order quote limit`).
  #[inline]
  pub const fn order_quote_limit(&self) -> Decimal {
    self.order_quote_limit
  }

  /// Returns the `supported_size_decimals` field (`supported size decimals`).
  #[inline]
  pub const fn supported_size_decimals(&self) -> u8 {
    self.supported_size_decimals
  }

  /// Returns the `supported_price_decimals` field (`supported price decimals`).
  #[inline]
  pub const fn supported_price_decimals(&self) -> u8 {
    self.supported_price_decimals
  }

  /// Returns the `supported_quote_decimals` field (`supported quote decimals`).
  #[inline]
  pub const fn supported_quote_decimals(&self) -> u8 {
    self.supported_quote_decimals
  }

  /// Returns the `created_at` field (`created at`).
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the `multiplier` field (`multiplier`).
  #[inline]
  pub const fn multiplier(&self) -> Decimal {
    self.multiplier
  }

  /// Returns the `start_timestamp` field (`start timestamp`).
  #[inline]
  pub const fn start_timestamp(&self) -> i64 {
    self.start_timestamp
  }

  /// Returns the `end_timestamp` field (`end timestamp`).
  #[inline]
  pub const fn end_timestamp(&self) -> i64 {
    self.end_timestamp
  }

  /// Returns the `outcome` field (`outcome`).
  #[inline]
  pub const fn outcome(&self) -> MarketOutcome {
    self.outcome
  }

  /// Returns the `operator_account_index` field (`operator account index`).
  #[inline]
  pub const fn operator_account_index(&self) -> AccountIndex {
    self.operator_account_index
  }

  /// Returns the optional `fee_collector_account_index` value.
  #[inline]
  pub const fn fee_collector_account_index(&self) -> Option<AccountIndex> {
    self.fee_collector_account_index
  }

  /// Returns the `settlement_cap` field (`settlement cap`).
  #[inline]
  pub const fn settlement_cap(&self) -> i32 {
    self.settlement_cap
  }

  /// Returns the `settlement_type` field (`settlement type`).
  #[inline]
  pub const fn settlement_type(&self) -> SettlementType {
    self.settlement_type
  }

  /// Returns the `settlement_price` field (`settlement price`).
  #[inline]
  pub const fn settlement_price(&self) -> i32 {
    self.settlement_price
  }

  /// Returns the `default_price` field (`default price`).
  #[inline]
  pub const fn default_price(&self) -> i32 {
    self.default_price
  }

  /// Returns the `market_deployer` string.
  #[inline]
  pub fn market_deployer(&self) -> &str {
    self.market_deployer.as_str()
  }
}

/// Detailed spot market specification and 24h statistics (`GET /api/v1/orderBookDetails`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotOrderBookDetail {
  symbol: SmolStr,
  market_id: MarketId,
  market_type: MarketType,
  base_asset_id: AssetId,
  quote_asset_id: AssetId,
  status: MarketStatus,
  taker_fee: Decimal,
  is_taker_fee_enabled: bool,
  maker_fee: Decimal,
  is_maker_fee_enabled: bool,
  liquidation_fee: Decimal,
  min_base_amount: Decimal,
  min_quote_amount: Decimal,
  order_quote_limit: Decimal,
  supported_size_decimals: u8,
  supported_price_decimals: u8,
  supported_quote_decimals: u8,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::str_i64")
  )]
  created_at: i64,
  multiplier: Decimal,
  start_timestamp: i64,
  end_timestamp: i64,
  open_interest: Decimal,
  outcome: MarketOutcome,
  operator_account_index: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  fee_collector_account_index: Option<AccountIndex>,
  settlement_cap: i32,
  settlement_type: SettlementType,
  settlement_price: i32,
  default_price: i32,
  is_frozen: bool,
  market_deployer: SmolStr,
  size_decimals: u8,
  price_decimals: u8,
  last_trade_price: f64,
  daily_trades_count: i64,
  daily_base_token_volume: f64,
  daily_quote_token_volume: f64,
  daily_price_low: f64,
  daily_price_high: f64,
  daily_price_change: f64,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_chart: BTreeMap<SmolStr, f64>,
}

impl SpotOrderBookDetail {
  /// Returns the spot pair symbol (for example `"ETH/USDC"`).
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the public market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the market type (`MarketType::Spot`).
  #[inline]
  pub const fn market_type(&self) -> MarketType {
    self.market_type
  }

  /// Returns the base asset ID.
  #[inline]
  pub const fn base_asset_id(&self) -> AssetId {
    self.base_asset_id
  }

  /// Returns the quote asset ID.
  #[inline]
  pub const fn quote_asset_id(&self) -> AssetId {
    self.quote_asset_id
  }

  /// Returns the market lifecycle status.
  #[inline]
  pub const fn status(&self) -> MarketStatus {
    self.status
  }

  /// Returns decimal places for order base sizes.
  #[inline]
  pub const fn size_decimals(&self) -> u8 {
    self.size_decimals
  }

  /// Returns decimal places for order prices.
  #[inline]
  pub const fn price_decimals(&self) -> u8 {
    self.price_decimals
  }

  /// Returns the last trade price as an IEEE-754 float.
  #[inline]
  pub const fn last_trade_price(&self) -> f64 {
    self.last_trade_price
  }

  /// Returns the 24-hour trade count.
  #[inline]
  pub const fn daily_trades_count(&self) -> i64 {
    self.daily_trades_count
  }

  /// Returns 24-hour base volume.
  #[inline]
  pub const fn daily_base_token_volume(&self) -> f64 {
    self.daily_base_token_volume
  }

  /// Returns 24-hour quote volume.
  #[inline]
  pub const fn daily_quote_token_volume(&self) -> f64 {
    self.daily_quote_token_volume
  }

  /// Returns 24-hour low price.
  #[inline]
  pub const fn daily_price_low(&self) -> f64 {
    self.daily_price_low
  }

  /// Returns 24-hour high price.
  #[inline]
  pub const fn daily_price_high(&self) -> f64 {
    self.daily_price_high
  }

  /// Returns 24-hour percentage price change.
  #[inline]
  pub const fn daily_price_change(&self) -> f64 {
    self.daily_price_change
  }

  /// Returns the open interest string (`"0.000000"` for spot).
  #[inline]
  pub const fn open_interest(&self) -> Decimal {
    self.open_interest
  }

  /// Returns the daily sparkline chart points (`timestamp -> price`).
  #[inline]
  pub const fn daily_chart(&self) -> &BTreeMap<SmolStr, f64> {
    &self.daily_chart
  }

  /// Returns the `taker_fee` field (`taker fee`).
  #[inline]
  pub const fn taker_fee(&self) -> Decimal {
    self.taker_fee
  }

  /// Returns the `is_taker_fee_enabled` field (`is taker fee enabled`).
  #[inline]
  pub const fn is_taker_fee_enabled(&self) -> bool {
    self.is_taker_fee_enabled
  }

  /// Returns the `maker_fee` field (`maker fee`).
  #[inline]
  pub const fn maker_fee(&self) -> Decimal {
    self.maker_fee
  }

  /// Returns the `is_maker_fee_enabled` field (`is maker fee enabled`).
  #[inline]
  pub const fn is_maker_fee_enabled(&self) -> bool {
    self.is_maker_fee_enabled
  }

  /// Returns the `liquidation_fee` field (`liquidation fee`).
  #[inline]
  pub const fn liquidation_fee(&self) -> Decimal {
    self.liquidation_fee
  }

  /// Returns the `min_base_amount` field (`min base amount`).
  #[inline]
  pub const fn min_base_amount(&self) -> Decimal {
    self.min_base_amount
  }

  /// Returns the `min_quote_amount` field (`min quote amount`).
  #[inline]
  pub const fn min_quote_amount(&self) -> Decimal {
    self.min_quote_amount
  }

  /// Returns the `order_quote_limit` field (`order quote limit`).
  #[inline]
  pub const fn order_quote_limit(&self) -> Decimal {
    self.order_quote_limit
  }

  /// Returns the `supported_size_decimals` field (`supported size decimals`).
  #[inline]
  pub const fn supported_size_decimals(&self) -> u8 {
    self.supported_size_decimals
  }

  /// Returns the `supported_price_decimals` field (`supported price decimals`).
  #[inline]
  pub const fn supported_price_decimals(&self) -> u8 {
    self.supported_price_decimals
  }

  /// Returns the `supported_quote_decimals` field (`supported quote decimals`).
  #[inline]
  pub const fn supported_quote_decimals(&self) -> u8 {
    self.supported_quote_decimals
  }

  /// Returns the `created_at` field (`created at`).
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the `multiplier` field (`multiplier`).
  #[inline]
  pub const fn multiplier(&self) -> Decimal {
    self.multiplier
  }

  /// Returns the `start_timestamp` field (`start timestamp`).
  #[inline]
  pub const fn start_timestamp(&self) -> i64 {
    self.start_timestamp
  }

  /// Returns the `end_timestamp` field (`end timestamp`).
  #[inline]
  pub const fn end_timestamp(&self) -> i64 {
    self.end_timestamp
  }

  /// Returns the `outcome` field (`outcome`).
  #[inline]
  pub const fn outcome(&self) -> MarketOutcome {
    self.outcome
  }

  /// Returns the `operator_account_index` field (`operator account index`).
  #[inline]
  pub const fn operator_account_index(&self) -> AccountIndex {
    self.operator_account_index
  }

  /// Returns the optional `fee_collector_account_index` value.
  #[inline]
  pub const fn fee_collector_account_index(&self) -> Option<AccountIndex> {
    self.fee_collector_account_index
  }

  /// Returns the `settlement_cap` field (`settlement cap`).
  #[inline]
  pub const fn settlement_cap(&self) -> i32 {
    self.settlement_cap
  }

  /// Returns the `settlement_type` field (`settlement type`).
  #[inline]
  pub const fn settlement_type(&self) -> SettlementType {
    self.settlement_type
  }

  /// Returns the `settlement_price` field (`settlement price`).
  #[inline]
  pub const fn settlement_price(&self) -> i32 {
    self.settlement_price
  }

  /// Returns the `default_price` field (`default price`).
  #[inline]
  pub const fn default_price(&self) -> i32 {
    self.default_price
  }

  /// Returns the `is_frozen` field (`is frozen`).
  #[inline]
  pub const fn is_frozen(&self) -> bool {
    self.is_frozen
  }

  /// Returns the `market_deployer` string.
  #[inline]
  pub fn market_deployer(&self) -> &str {
    self.market_deployer.as_str()
  }
}

/// Response envelope returned by `GET /api/v1/orderBookDetails`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookDetails {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  order_book_details: Vec<PerpsOrderBookDetail>,
  #[cfg_attr(feature = "serde", serde(default))]
  spot_order_book_details: Vec<SpotOrderBookDetail>,
}

impl OrderBookDetails {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns perpetual market details.
  #[inline]
  pub fn order_book_details(&self) -> &[PerpsOrderBookDetail] {
    &self.order_book_details
  }

  /// Returns spot market details.
  #[inline]
  pub fn spot_order_book_details(&self) -> &[SpotOrderBookDetail] {
    &self.spot_order_book_details
  }
}

/// Individual resting order returned in `GET /api/v1/orderBookOrders`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SimpleOrder {
  order_index: OrderIndex,
  order_id: SmolStr,
  owner_account_index: AccountIndex,
  initial_base_amount: Decimal,
  remaining_base_amount: Decimal,
  price: Decimal,
  order_expiry: i64,
  transaction_time: i64,
}

impl SimpleOrder {
  /// Returns the exchange order index.
  #[inline]
  pub const fn order_index(&self) -> OrderIndex {
    self.order_index
  }

  /// Returns the string-encoded order ID.
  #[inline]
  pub fn order_id(&self) -> &str {
    self.order_id.as_str()
  }

  /// Returns the owner account index.
  #[inline]
  pub const fn owner_account_index(&self) -> AccountIndex {
    self.owner_account_index
  }

  /// Returns the initial order size.
  #[inline]
  pub const fn initial_base_amount(&self) -> Decimal {
    self.initial_base_amount
  }

  /// Returns the remaining unfilled size.
  #[inline]
  pub const fn remaining_base_amount(&self) -> Decimal {
    self.remaining_base_amount
  }

  /// Returns the resting limit price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the order expiration timestamp in Unix milliseconds.
  #[inline]
  pub const fn order_expiry(&self) -> i64 {
    self.order_expiry
  }

  /// Returns the execution timestamp in Unix microseconds (`0` if unavailable).
  #[inline]
  pub const fn transaction_time(&self) -> i64 {
    self.transaction_time
  }
}

/// Aggregated price level returned when `group_size` is requested on `GET /api/v1/orderBookOrders`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookLevel {
  price: Decimal,
  size: Decimal,
  orders: i64,
}

impl OrderBookLevel {
  /// Returns the grouped level price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the total remaining base size at this price level.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Returns the number of resting orders aggregated into this level.
  #[inline]
  pub const fn orders(&self) -> i64 {
    self.orders
  }
}

/// L2/L3 order-book snapshot returned by `GET /api/v1/orderBookOrders`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookOrders {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  total_asks: i64,
  asks: Vec<SimpleOrder>,
  total_bids: i64,
  bids: Vec<SimpleOrder>,
  #[cfg_attr(feature = "serde", serde(default))]
  group_size: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  ask_levels: Vec<OrderBookLevel>,
  #[cfg_attr(feature = "serde", serde(default))]
  bid_levels: Vec<OrderBookLevel>,
}

impl OrderBookOrders {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the total ask order count returned.
  #[inline]
  pub const fn total_asks(&self) -> i64 {
    self.total_asks
  }

  /// Returns ask orders sorted best-first.
  #[inline]
  pub fn asks(&self) -> &[SimpleOrder] {
    &self.asks
  }

  /// Returns the total bid order count returned.
  #[inline]
  pub const fn total_bids(&self) -> i64 {
    self.total_bids
  }

  /// Returns bid orders sorted best-first.
  #[inline]
  pub fn bids(&self) -> &[SimpleOrder] {
    &self.bids
  }

  /// Returns the optional tick grouping size.
  #[inline]
  pub const fn group_size(&self) -> Option<Decimal> {
    self.group_size
  }

  /// Returns aggregated ask price levels when grouped.
  #[inline]
  pub fn ask_levels(&self) -> &[OrderBookLevel] {
    &self.ask_levels
  }

  /// Returns aggregated bid price levels when grouped.
  #[inline]
  pub fn bid_levels(&self) -> &[OrderBookLevel] {
    &self.bid_levels
  }
}

/// Trade execution record shared across REST (`recentTrades`, `trades`) and WebSocket streams.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Trade {
  trade_id: TradeId,
  #[cfg_attr(feature = "serde", serde(default))]
  trade_id_str: Option<SmolStr>,
  tx_hash: SmolStr,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: TradeType,
  market_id: MarketId,
  #[cfg_attr(feature = "serde", serde(default))]
  market_symbol: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  market_kind: Option<MarketKind>,
  size: Decimal,
  price: Decimal,
  usd_amount: Decimal,
  ask_id: OrderIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  ask_id_str: Option<SmolStr>,
  bid_id: OrderIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  bid_id_str: Option<SmolStr>,
  ask_client_id: ClientOrderIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  ask_client_id_str: Option<SmolStr>,
  bid_client_id: ClientOrderIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  bid_client_id_str: Option<SmolStr>,
  ask_account_id: AccountIndex,
  bid_account_id: AccountIndex,
  is_maker_ask: bool,
  block_height: BlockHeight,
  timestamp: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_fee: Option<i32>,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_position_size_before: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_entry_quote_before: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_initial_margin_fraction_before: Option<u16>,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_position_sign_changed: Option<bool>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_fee: Option<i32>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_position_size_before: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_entry_quote_before: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_initial_margin_fraction_before: Option<u16>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_position_sign_changed: Option<bool>,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  ask_account_pnl: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  bid_account_pnl: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee: Option<i32>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee_collector_index: Option<AccountIndex>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee: Option<i32>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee_collector_index: Option<AccountIndex>,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_allocated_margin_usdc_before: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  taker_allocated_margin_usdc_after: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_allocated_margin_usdc_before: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  maker_allocated_margin_usdc_after: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  ask_order_version: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  bid_order_version: Option<i64>,
}

impl Trade {
  /// Returns the unique trade ID.
  #[inline]
  pub const fn trade_id(&self) -> TradeId {
    self.trade_id
  }

  /// Returns the string-encoded trade ID, if present.
  #[inline]
  pub fn trade_id_str(&self) -> Option<&str> {
    self.trade_id_str.as_deref()
  }

  /// Returns the executing L2 transaction hash.
  #[inline]
  pub fn tx_hash(&self) -> &str {
    self.tx_hash.as_str()
  }

  /// Returns the trade execution kind.
  #[inline]
  pub const fn kind(&self) -> TradeType {
    self.kind
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the market symbol, if present.
  #[inline]
  pub fn market_symbol(&self) -> Option<&str> {
    self.market_symbol.as_deref()
  }

  /// Returns the market product kind (`perps`, `spot`, `bo`), if present.
  #[inline]
  pub const fn market_kind(&self) -> Option<MarketKind> {
    self.market_kind
  }

  /// Returns the executed base size.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Returns the execution price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the USD notional value.
  #[inline]
  pub const fn usd_amount(&self) -> Decimal {
    self.usd_amount
  }

  /// Returns the ask order index.
  #[inline]
  pub const fn ask_id(&self) -> OrderIndex {
    self.ask_id
  }

  /// Returns the bid order index.
  #[inline]
  pub const fn bid_id(&self) -> OrderIndex {
    self.bid_id
  }

  /// Returns the ask client order index.
  #[inline]
  pub const fn ask_client_id(&self) -> ClientOrderIndex {
    self.ask_client_id
  }

  /// Returns the bid client order index.
  #[inline]
  pub const fn bid_client_id(&self) -> ClientOrderIndex {
    self.bid_client_id
  }

  /// Returns the ask account index.
  #[inline]
  pub const fn ask_account_id(&self) -> AccountIndex {
    self.ask_account_id
  }

  /// Returns the bid account index.
  #[inline]
  pub const fn bid_account_id(&self) -> AccountIndex {
    self.bid_account_id
  }

  /// Returns `true` if the resting maker order was the ask side.
  #[inline]
  pub const fn is_maker_ask(&self) -> bool {
    self.is_maker_ask
  }

  /// Returns the L2 block height.
  #[inline]
  pub const fn block_height(&self) -> BlockHeight {
    self.block_height
  }

  /// Returns the trade timestamp in Unix milliseconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the taker fee in ticks (omitted when zero).
  #[inline]
  pub const fn taker_fee(&self) -> Option<i32> {
    self.taker_fee
  }

  /// Returns the maker fee in ticks (omitted when zero).
  #[inline]
  pub const fn maker_fee(&self) -> Option<i32> {
    self.maker_fee
  }

  /// Returns the execution timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }

  /// Returns realized PnL for the ask account, if present.
  #[inline]
  pub const fn ask_account_pnl(&self) -> Option<Decimal> {
    self.ask_account_pnl
  }

  /// Returns realized PnL for the bid account, if present.
  #[inline]
  pub const fn bid_account_pnl(&self) -> Option<Decimal> {
    self.bid_account_pnl
  }

  /// Returns the optional `ask_id_str` string.
  #[inline]
  pub fn ask_id_str(&self) -> Option<&str> {
    self.ask_id_str.as_deref()
  }

  /// Returns the optional `bid_id_str` string.
  #[inline]
  pub fn bid_id_str(&self) -> Option<&str> {
    self.bid_id_str.as_deref()
  }

  /// Returns the optional `ask_client_id_str` string.
  #[inline]
  pub fn ask_client_id_str(&self) -> Option<&str> {
    self.ask_client_id_str.as_deref()
  }

  /// Returns the optional `bid_client_id_str` string.
  #[inline]
  pub fn bid_client_id_str(&self) -> Option<&str> {
    self.bid_client_id_str.as_deref()
  }

  /// Returns the optional `taker_position_size_before` value.
  #[inline]
  pub const fn taker_position_size_before(&self) -> Option<Decimal> {
    self.taker_position_size_before
  }

  /// Returns the optional `taker_entry_quote_before` value.
  #[inline]
  pub const fn taker_entry_quote_before(&self) -> Option<Decimal> {
    self.taker_entry_quote_before
  }

  /// Returns the optional `taker_initial_margin_fraction_before` value.
  #[inline]
  pub const fn taker_initial_margin_fraction_before(&self) -> Option<u16> {
    self.taker_initial_margin_fraction_before
  }

  /// Returns the optional `taker_position_sign_changed` value.
  #[inline]
  pub const fn taker_position_sign_changed(&self) -> Option<bool> {
    self.taker_position_sign_changed
  }

  /// Returns the optional `maker_position_size_before` value.
  #[inline]
  pub const fn maker_position_size_before(&self) -> Option<Decimal> {
    self.maker_position_size_before
  }

  /// Returns the optional `maker_entry_quote_before` value.
  #[inline]
  pub const fn maker_entry_quote_before(&self) -> Option<Decimal> {
    self.maker_entry_quote_before
  }

  /// Returns the optional `maker_initial_margin_fraction_before` value.
  #[inline]
  pub const fn maker_initial_margin_fraction_before(&self) -> Option<u16> {
    self.maker_initial_margin_fraction_before
  }

  /// Returns the optional `maker_position_sign_changed` value.
  #[inline]
  pub const fn maker_position_sign_changed(&self) -> Option<bool> {
    self.maker_position_sign_changed
  }

  /// Returns the optional `integrator_taker_fee` value.
  #[inline]
  pub const fn integrator_taker_fee(&self) -> Option<i32> {
    self.integrator_taker_fee
  }

  /// Returns the optional `integrator_taker_fee_collector_index` value.
  #[inline]
  pub const fn integrator_taker_fee_collector_index(&self) -> Option<AccountIndex> {
    self.integrator_taker_fee_collector_index
  }

  /// Returns the optional `integrator_maker_fee` value.
  #[inline]
  pub const fn integrator_maker_fee(&self) -> Option<i32> {
    self.integrator_maker_fee
  }

  /// Returns the optional `integrator_maker_fee_collector_index` value.
  #[inline]
  pub const fn integrator_maker_fee_collector_index(&self) -> Option<AccountIndex> {
    self.integrator_maker_fee_collector_index
  }

  /// Returns the optional `taker_allocated_margin_usdc_before` value.
  #[inline]
  pub const fn taker_allocated_margin_usdc_before(&self) -> Option<i64> {
    self.taker_allocated_margin_usdc_before
  }

  /// Returns the optional `taker_allocated_margin_usdc_after` value.
  #[inline]
  pub const fn taker_allocated_margin_usdc_after(&self) -> Option<i64> {
    self.taker_allocated_margin_usdc_after
  }

  /// Returns the optional `maker_allocated_margin_usdc_before` value.
  #[inline]
  pub const fn maker_allocated_margin_usdc_before(&self) -> Option<i64> {
    self.maker_allocated_margin_usdc_before
  }

  /// Returns the optional `maker_allocated_margin_usdc_after` value.
  #[inline]
  pub const fn maker_allocated_margin_usdc_after(&self) -> Option<i64> {
    self.maker_allocated_margin_usdc_after
  }

  /// Returns the optional `ask_order_version` value.
  #[inline]
  pub const fn ask_order_version(&self) -> Option<i64> {
    self.ask_order_version
  }

  /// Returns the optional `bid_order_version` value.
  #[inline]
  pub const fn bid_order_version(&self) -> Option<i64> {
    self.bid_order_version
  }
}

/// Response envelope returned by `GET /api/v1/recentTrades` and `GET /api/v1/trades`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Trades {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<SmolStr>,
  trades: Vec<Trade>,
}

impl Trades {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the opaque pagination cursor, if more records exist.
  #[inline]
  pub fn next_cursor(&self) -> Option<&str> {
    self.next_cursor.as_deref()
  }

  /// Returns the trade records.
  #[inline]
  pub fn trades(&self) -> &[Trade] {
    &self.trades
  }
}

/// OHLCV trade candlestick bar (`GET /api/v1/candles` and `candle` WebSocket channel).
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candle {
  #[cfg_attr(feature = "serde", serde(rename = "t"))]
  timestamp_ms: i64,
  #[cfg_attr(feature = "serde", serde(rename = "o"))]
  open: f64,
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  high: f64,
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  low: f64,
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  close: f64,
  #[cfg_attr(feature = "serde", serde(rename = "v"))]
  base_volume: f64,
  #[cfg_attr(feature = "serde", serde(rename = "V"))]
  quote_volume: f64,
  #[cfg_attr(feature = "serde", serde(rename = "i"))]
  last_trade_id: TradeId,
  #[cfg_attr(feature = "serde", serde(rename = "O", default))]
  open_raw: Option<f64>,
  #[cfg_attr(feature = "serde", serde(rename = "H", default))]
  high_raw: Option<f64>,
  #[cfg_attr(feature = "serde", serde(rename = "L", default))]
  low_raw: Option<f64>,
  #[cfg_attr(feature = "serde", serde(rename = "C", default))]
  close_raw: Option<f64>,
}

impl Candle {
  /// Returns the candle open timestamp in Unix milliseconds (`t`).
  #[inline]
  pub const fn timestamp_ms(&self) -> i64 {
    self.timestamp_ms
  }

  /// Returns the opening price (`o`).
  #[inline]
  pub const fn open(&self) -> f64 {
    self.open
  }

  /// Returns the highest trade price (`h`).
  #[inline]
  pub const fn high(&self) -> f64 {
    self.high
  }

  /// Returns the lowest trade price (`l`).
  #[inline]
  pub const fn low(&self) -> f64 {
    self.low
  }

  /// Returns the closing price (`c`).
  #[inline]
  pub const fn close(&self) -> f64 {
    self.close
  }

  /// Returns base-asset volume (`v`).
  #[inline]
  pub const fn base_volume(&self) -> f64 {
    self.base_volume
  }

  /// Returns quote-asset volume (`V`).
  #[inline]
  pub const fn quote_volume(&self) -> f64 {
    self.quote_volume
  }

  /// Returns the last trade ID included in this candle (`i`).
  #[inline]
  pub const fn last_trade_id(&self) -> TradeId {
    self.last_trade_id
  }

  /// Returns the optional raw open price (`O`), if present.
  #[inline]
  pub const fn open_raw(&self) -> Option<f64> {
    self.open_raw
  }

  /// Returns the optional raw high price (`H`), if present.
  #[inline]
  pub const fn high_raw(&self) -> Option<f64> {
    self.high_raw
  }

  /// Returns the optional raw low price (`L`), if present.
  #[inline]
  pub const fn low_raw(&self) -> Option<f64> {
    self.low_raw
  }

  /// Returns the optional raw close price (`C`), if present.
  #[inline]
  pub const fn close_raw(&self) -> Option<f64> {
    self.close_raw
  }
}

/// Response envelope returned by `GET /api/v1/candles`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candles {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(rename = "r"))]
  resolution: CandleResolution,
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  candles: Vec<Candle>,
}

impl Candles {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the candle resolution (`r`).
  #[inline]
  pub const fn resolution(&self) -> CandleResolution {
    self.resolution
  }

  /// Returns the candlestick bars (`c`).
  #[inline]
  pub fn candles(&self) -> &[Candle] {
    &self.candles
  }
}

/// Mark-price OHLC candlestick bar (`GET /api/v1/markPriceCandles` and `mark_price_candle` WS).
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceCandle {
  #[cfg_attr(feature = "serde", serde(rename = "t"))]
  timestamp_ms: i64,
  #[cfg_attr(feature = "serde", serde(rename = "o"))]
  open: f64,
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  high: f64,
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  low: f64,
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  close: f64,
  #[cfg_attr(feature = "serde", serde(rename = "sc"))]
  sample_count: i64,
}

impl MarkPriceCandle {
  /// Returns the candle open timestamp in Unix milliseconds (`t`).
  #[inline]
  pub const fn timestamp_ms(&self) -> i64 {
    self.timestamp_ms
  }

  /// Returns the opening mark price (`o`).
  #[inline]
  pub const fn open(&self) -> f64 {
    self.open
  }

  /// Returns the highest mark price (`h`).
  #[inline]
  pub const fn high(&self) -> f64 {
    self.high
  }

  /// Returns the lowest mark price (`l`).
  #[inline]
  pub const fn low(&self) -> f64 {
    self.low
  }

  /// Returns the closing mark price (`c`).
  #[inline]
  pub const fn close(&self) -> f64 {
    self.close
  }

  /// Returns the number of mark-price samples aggregated into this candle (`sc`).
  #[inline]
  pub const fn sample_count(&self) -> i64 {
    self.sample_count
  }
}

/// Response envelope returned by `GET /api/v1/markPriceCandles`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceCandles {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(rename = "r"))]
  resolution: CandleResolution,
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  candles: Vec<MarkPriceCandle>,
}

impl MarkPriceCandles {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the candle resolution (`r`).
  #[inline]
  pub const fn resolution(&self) -> CandleResolution {
    self.resolution
  }

  /// Returns the mark-price candlestick bars (`c`).
  #[inline]
  pub fn candles(&self) -> &[MarkPriceCandle] {
    &self.candles
  }
}

/// Cross-venue funding rate comparison item (`GET /api/v1/funding-rates`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRate {
  market_id: MarketId,
  exchange: SmolStr,
  symbol: SmolStr,
  rate: f64,
}

impl FundingRate {
  /// Returns the Lighter market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the reference venue name (for example `"lighter"`, `"binance"`, `"bybit"`, `"hyperliquid"`).
  #[inline]
  pub fn exchange(&self) -> &str {
    self.exchange.as_str()
  }

  /// Returns the market symbol.
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the funding rate as an IEEE-754 float.
  #[inline]
  pub const fn rate(&self) -> f64 {
    self.rate
  }
}

/// Response envelope returned by `GET /api/v1/funding-rates`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRates {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  funding_rates: Vec<FundingRate>,
}

impl FundingRates {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns funding rate entries across venues.
  #[inline]
  pub fn funding_rates(&self) -> &[FundingRate] {
    &self.funding_rates
  }
}

/// Historical market funding entry returned by `GET /api/v1/fundings`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Funding {
  timestamp: i64,
  value: Decimal,
  rate: Decimal,
  direction: FundingDirection,
}

impl Funding {
  /// Returns the funding interval timestamp in Unix seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the funding value paid per unit position.
  #[inline]
  pub const fn value(&self) -> Decimal {
    self.value
  }

  /// Returns the funding rate.
  #[inline]
  pub const fn rate(&self) -> Decimal {
    self.rate
  }

  /// Returns the paying side (`long` or `short`).
  #[inline]
  pub const fn direction(&self) -> FundingDirection {
    self.direction
  }
}

/// Response envelope returned by `GET /api/v1/fundings`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Fundings {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  resolution: CandleResolution,
  fundings: Vec<Funding>,
}

impl Fundings {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the requested funding resolution.
  #[inline]
  pub const fn resolution(&self) -> CandleResolution {
    self.resolution
  }

  /// Returns historical funding samples.
  #[inline]
  pub fn fundings(&self) -> &[Funding] {
    &self.fundings
  }
}

/// Per-market 24h summary inside [`ExchangeStats`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderBookStats {
  symbol: SmolStr,
  last_trade_price: f64,
  daily_trades_count: i64,
  daily_base_token_volume: f64,
  daily_quote_token_volume: f64,
  daily_price_change: f64,
}

impl OrderBookStats {
  /// Returns the market symbol.
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the last trade price.
  #[inline]
  pub const fn last_trade_price(&self) -> f64 {
    self.last_trade_price
  }

  /// Returns 24-hour trade count.
  #[inline]
  pub const fn daily_trades_count(&self) -> i64 {
    self.daily_trades_count
  }

  /// Returns 24-hour base volume.
  #[inline]
  pub const fn daily_base_token_volume(&self) -> f64 {
    self.daily_base_token_volume
  }

  /// Returns 24-hour quote volume.
  #[inline]
  pub const fn daily_quote_token_volume(&self) -> f64 {
    self.daily_quote_token_volume
  }

  /// Returns 24-hour percentage price change.
  #[inline]
  pub const fn daily_price_change(&self) -> f64 {
    self.daily_price_change
  }
}

/// Exchange-wide 24h volume and per-market statistics (`GET /api/v1/exchangeStats`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeStats {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  total: i64,
  order_book_stats: Vec<OrderBookStats>,
  daily_usd_volume: f64,
  daily_trades_count: i64,
}

impl ExchangeStats {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the total number of listed order books.
  #[inline]
  pub const fn total(&self) -> i64 {
    self.total
  }

  /// Returns per-market statistics.
  #[inline]
  pub fn order_book_stats(&self) -> &[OrderBookStats] {
    &self.order_book_stats
  }

  /// Returns total 24-hour USD trading volume.
  #[inline]
  pub const fn daily_usd_volume(&self) -> f64 {
    self.daily_usd_volume
  }

  /// Returns total 24-hour trade count.
  #[inline]
  pub const fn daily_trades_count(&self) -> i64 {
    self.daily_trades_count
  }
}

/// Registered spot / collateral asset metadata (`GET /api/v1/assetDetails`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Asset {
  asset_id: AssetId,
  symbol: SmolStr,
  l1_decimals: u8,
  decimals: u8,
  min_transfer_amount: Decimal,
  min_withdrawal_amount: Decimal,
  margin_mode: AssetMarginMode,
  index_price: Decimal,
  price_decimals: u8,
  l1_address: Address,
  loan_to_value: Decimal,
  liquidation_threshold: Decimal,
  liquidation_factor: Decimal,
  liquidation_fee: Decimal,
  global_supply_cap: Decimal,
  user_supply_cap: Decimal,
  total_supplied: Decimal,
  multiplier: Decimal,
}

impl Asset {
  /// Returns the asset ID.
  #[inline]
  pub const fn asset_id(&self) -> AssetId {
    self.asset_id
  }

  /// Returns the asset symbol (for example `"ETH"`, `"LIT"`, `"USDC"`).
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns ERC-20 / Ethereum L1 decimals.
  #[inline]
  pub const fn l1_decimals(&self) -> u8 {
    self.l1_decimals
  }

  /// Returns L2 internal scaling decimals.
  #[inline]
  pub const fn decimals(&self) -> u8 {
    self.decimals
  }

  /// Returns minimum L2 transfer amount.
  #[inline]
  pub const fn min_transfer_amount(&self) -> Decimal {
    self.min_transfer_amount
  }

  /// Returns minimum L1 withdrawal amount.
  #[inline]
  pub const fn min_withdrawal_amount(&self) -> Decimal {
    self.min_withdrawal_amount
  }

  /// Returns multi-asset margin eligibility mode.
  #[inline]
  pub const fn margin_mode(&self) -> AssetMarginMode {
    self.margin_mode
  }

  /// Returns current oracle index price.
  #[inline]
  pub const fn index_price(&self) -> Decimal {
    self.index_price
  }

  /// Returns index price decimal places.
  #[inline]
  pub const fn price_decimals(&self) -> u8 {
    self.price_decimals
  }

  /// Returns the Ethereum L1 ERC-20 contract address (`0x0` for native ETH).
  #[inline]
  pub const fn l1_address(&self) -> Address {
    self.l1_address
  }

  /// Returns multi-asset loan-to-value ratio.
  #[inline]
  pub const fn loan_to_value(&self) -> Decimal {
    self.loan_to_value
  }

  /// Returns liquidation threshold ratio.
  #[inline]
  pub const fn liquidation_threshold(&self) -> Decimal {
    self.liquidation_threshold
  }

  /// Returns liquidation factor.
  #[inline]
  pub const fn liquidation_factor(&self) -> Decimal {
    self.liquidation_factor
  }

  /// Returns liquidation fee rate.
  #[inline]
  pub const fn liquidation_fee(&self) -> Decimal {
    self.liquidation_fee
  }

  /// Returns global multi-asset supply cap.
  #[inline]
  pub const fn global_supply_cap(&self) -> Decimal {
    self.global_supply_cap
  }

  /// Returns per-user multi-asset supply cap.
  #[inline]
  pub const fn user_supply_cap(&self) -> Decimal {
    self.user_supply_cap
  }

  /// Returns current total supplied margin collateral.
  #[inline]
  pub const fn total_supplied(&self) -> Decimal {
    self.total_supplied
  }

  /// Returns the asset scaling multiplier.
  #[inline]
  pub const fn multiplier(&self) -> Decimal {
    self.multiplier
  }
}

/// Response envelope returned by `GET /api/v1/assetDetails`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetDetails {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  asset_details: Vec<Asset>,
}

impl AssetDetails {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns registered assets.
  #[inline]
  pub fn asset_details(&self) -> &[Asset] {
    &self.asset_details
  }
}
