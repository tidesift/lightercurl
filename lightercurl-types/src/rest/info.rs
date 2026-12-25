use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{ErrorCode, ExecuteStatsPeriod, TokenAssetType, TokenLogoExtension, TokenMarketKind},
  ids::AccountIndex,
};

/// Single time-series sample inside [`RespGetExchangeMetrics`] (`GET /api/v1/exchangeMetrics`).
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeMetric {
  /// Sample bucket timestamp in Unix seconds.
  timestamp: i64,
  /// Metric value for this bucket.
  data: f64,
}

/// Response envelope returned by `GET /api/v1/exchangeMetrics`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetExchangeMetrics {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Time-series metric samples.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  metrics: Vec<ExchangeMetric>,
}

/// Cross-venue slippage measurement inside [`ExecuteStat`] (`GET /api/v1/executeStats`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SlippageResult {
  /// Venue name (for example `"lighter"`, `"hyperliquid"`, `"bybit"`).
  #[view(get(const = false))]
  exchange: Utf8Bytes,
  /// Market symbol (for example `"BTC"`, `"ETH"`, `"SOL"`).
  #[view(get(const = false))]
  market: Utf8Bytes,
  /// Notional order size in USD.
  size_usd: i64,
  /// Average observed slippage.
  avg_slippage: f64,
  /// Number of observations aggregated in this bucket.
  data_count: i64,
}

/// Timestamped slippage snapshot inside [`RespGetExecuteStats`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExecuteStat {
  /// Bucket timestamp in Unix seconds.
  timestamp: i64,
  /// Per-exchange, per-market, per-size slippage measurements.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  slippage: Vec<SlippageResult>,
}

/// Bare response payload returned by `GET /api/v1/executeStats`.
///
/// Successful responses return `{period, result}` without a `code`/`message` envelope.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetExecuteStats {
  /// The reporting period covered by `result`.
  period: ExecuteStatsPeriod,
  /// Timestamped slippage comparison snapshots.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  result: Vec<ExecuteStat>,
}

/// Single UTC-day breakdown row inside [`PartnerStats`] and [`PartnerAccountStats`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DailyPartnerStat {
  /// UTC calendar date string (`YYYY-MM-DD`).
  #[view(get(const = false))]
  date: Utf8Bytes,
  /// Total partner fees earned on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_fees_earned: Decimal,
  /// Taker partner fees earned on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_fees_earned: Decimal,
  /// Maker partner fees earned on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_fees_earned: Decimal,
  /// Total attributed trading volume on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Decimal,
  /// Attributed taker trading volume on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_volume: Decimal,
  /// Attributed maker trading volume on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_volume: Decimal,
  /// Total attributed trade count on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_trades: i64,
  /// Attributed taker trade count on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_trades: i64,
  /// Attributed maker trade count on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_trades: i64,
  /// Distinct client count on this day.
  #[cfg_attr(feature = "serde", serde(default))]
  unique_clients: i64,
}

/// Single-account partner statistics returned by `GET /api/v1/partnerStats`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PartnerStats {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Total partner fees earned.
  #[cfg_attr(feature = "serde", serde(default))]
  total_fees_earned: Decimal,
  /// Total taker partner fees earned.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_fees_earned: Decimal,
  /// Total maker partner fees earned.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_fees_earned: Decimal,
  /// Total attributed trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Decimal,
  /// Total attributed taker trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_volume: Decimal,
  /// Total attributed maker trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_volume: Decimal,
  /// Total attributed trade count.
  #[cfg_attr(feature = "serde", serde(default))]
  total_trades: i64,
  /// Total attributed taker trade count.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_trades: i64,
  /// Total attributed maker trade count.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_trades: i64,
  /// Distinct client count across the queried window.
  #[cfg_attr(feature = "serde", serde(default))]
  unique_clients: i64,
  /// Optional per-day breakdown rows (present when a rolling period or bounded window is queried).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  daily_stats: Option<Vec<DailyPartnerStat>>,
}

/// Per-account partner statistics entry inside [`PartnerStatsV2`] (`GET /api/v2/partnerStats`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PartnerAccountStats {
  /// The partner account index.
  account_index: AccountIndex,
  /// Total partner fees earned for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_fees_earned: Decimal,
  /// Total taker partner fees earned for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_fees_earned: Decimal,
  /// Total maker partner fees earned for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_fees_earned: Decimal,
  /// Total attributed trading volume for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Decimal,
  /// Total attributed taker trading volume for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_volume: Decimal,
  /// Total attributed maker trading volume for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_volume: Decimal,
  /// Total attributed trade count for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_trades: i64,
  /// Total attributed taker trade count for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_trades: i64,
  /// Total attributed maker trade count for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_trades: i64,
  /// Distinct client count for this account.
  #[cfg_attr(feature = "serde", serde(default))]
  unique_clients: i64,
  /// Daily breakdown rows (populated when `period` or a <=30-day timestamp range is requested).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  daily_stats: Vec<DailyPartnerStat>,
}

/// Batched partner statistics envelope returned by `GET /api/v2/partnerStats`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PartnerStatsV2 {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Total partner fees earned across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_fees_earned: Decimal,
  /// Total taker partner fees earned across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_fees_earned: Decimal,
  /// Total maker partner fees earned across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_fees_earned: Decimal,
  /// Total attributed trading volume across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_volume: Decimal,
  /// Total attributed taker trading volume across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_volume: Decimal,
  /// Total attributed maker trading volume across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_volume: Decimal,
  /// Total attributed trade count across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_trades: i64,
  /// Total attributed taker trade count across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_taker_trades: i64,
  /// Total attributed maker trade count across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  total_maker_trades: i64,
  /// Distinct clients across all requested accounts.
  #[cfg_attr(feature = "serde", serde(default))]
  unique_clients: i64,
  /// Per-account entries in request order.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  accounts: Vec<PartnerAccountStats>,
}

/// Oracle source and price-cap metadata for either an index or mark feed inside
/// [`PriceOracleMarket`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PriceOraclePrice {
  /// Active price source name (for example `"median"` or `"internal_price"`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  source: Utf8Bytes,
  /// Whether the price is computed as a median across external exchanges.
  #[cfg_attr(feature = "serde", serde(default))]
  using_median: bool,
  /// Whether the feed currently falls back to the internal order-book price.
  #[cfg_attr(feature = "serde", serde(default))]
  using_internal_price: bool,
  /// Participating median exchange/oracle feed identifiers.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  median_sources: Vec<Utf8Bytes>,
  /// Price cap in basis points (`0` when uncapped).
  #[cfg_attr(feature = "serde", serde(default))]
  price_cap_bps: f64,
  /// Reference price for cap bounds (`ref * (1 -/+ bps / 10000)`).
  #[cfg_attr(feature = "serde", serde(default))]
  price_cap_reference_price: f64,
  /// Optional oracle provider and underlying feed identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  underlying: Option<Utf8Bytes>,
  /// Timestamp of the last accepted oracle price update in Unix milliseconds, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_accepted_at_ms: Option<i64>,
  /// Whether the oracle feed is awaiting upstream price sources, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  awaiting_sources: Option<bool>,
  /// Whether the oracle feed is awaiting price verification, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  awaiting_verification: Option<bool>,
  /// Whether the oracle feed is currently marked stale, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stale: Option<bool>,
}

/// Per-market oracle configuration inside [`RespPriceOracleInfo`] (`GET /api/v1/priceOracleInfo`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PriceOracleMarket {
  /// Market symbol (for example `"ETH"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Index price oracle configuration.
  index: PriceOraclePrice,
  /// Mark price oracle configuration.
  mark: PriceOraclePrice,
  /// Whether the market is currently in pre-market mode, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pre_market: Option<bool>,
}

/// Response envelope returned by `GET /api/v1/priceOracleInfo`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespPriceOracleInfo {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Snapshot computation timestamp in Unix milliseconds.
  computed_at_ms: i64,
  /// Per-market oracle details.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  markets: Vec<PriceOracleMarket>,
}

/// Synthetic spot pricing parameters returned by `GET /api/v1/syntheticSpotInfo`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespSyntheticSpotInfo {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Daily basis adjustment rate in basis points per day.
  bps_per_day: f64,
  /// Reference futures contract expiry timestamp in Unix milliseconds.
  expiry_time_ms: i64,
  /// Reference spot close timestamp in Unix milliseconds.
  spot_close_ms: i64,
  /// Underlying price feed source name (for example `"pythlazer"`).
  #[view(get(const = false))]
  source: Utf8Bytes,
  /// Underlying contract symbol (for example `"EMU6"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
}

/// Token display and catalog metadata entry inside [`TokenList`] (`GET /api/v1/tokenlist`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Token {
  /// Display symbol (for example `"ETH"`, `"XAUT/USDC"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Human-readable token name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Logo asset slug.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  logo: Utf8Bytes,
  /// Optional logo file extension (`"svg"` or `"png"`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  logo_extension: Option<TokenLogoExtension>,
  /// Localization key for the token description.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  description_key: Utf8Bytes,
  /// CoinGecko identifier (empty when unmapped).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  gecko_id: Utf8Bytes,
  /// CoinPaprika identifier (empty when unmapped).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  paprika_id: Utf8Bytes,
  /// Market product category (`"SPOT"` or `"PERPS"`).
  market: TokenMarketKind,
  /// Asset class (`"CRYPTO"` or `"RWA"`).
  asset_type: TokenAssetType,
  /// Category labels (for example `"MAJOR"`, `"LAYER_1"`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  categories: Vec<Utf8Bytes>,
  /// Whether trading this market is enabled on mainnet.
  #[cfg_attr(feature = "serde", serde(default))]
  is_allowed_mainnet: bool,
  /// Whether the underlying spot/collateral asset is enabled on mainnet.
  #[cfg_attr(feature = "serde", serde(default))]
  is_asset_allowed_mainnet: bool,
  /// Default order-book price grouping multiplier.
  #[cfg_attr(feature = "serde", serde(default))]
  default_order_book_group_by: i64,
  /// Optional backend market symbol when different from [`symbol`](Self::symbol).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  backend_symbol: Option<Utf8Bytes>,
}

/// Response envelope returned by `GET /api/v1/tokenlist`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenList {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Cataloged tokens and their display metadata.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  tokens: Vec<Token>,
}
