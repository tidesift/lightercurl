use std::{format, string::String};

use vitrina::View;

use crate::{
  Utf8Bytes,
  enums::CandleResolution,
  ids::{AccountIndex, MarketId},
};

/// Parameters for [`Subscription::Candle`] and [`Subscription::MarkPriceCandle`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct CandleSubscription {
  /// The target market ID.
  market_id: MarketId,
  /// The candlestick resolution.
  resolution: CandleResolution,
}

/// Parameters for [`Subscription::UpDownCandle`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct UpDownCandleSubscription {
  /// The underlying asset symbol.
  #[view(new(into))]
  symbol: Utf8Bytes,
  /// The series duration (for example `"15m"`).
  #[view(new(into))]
  duration: Utf8Bytes,
  /// The candle resolution (`"1s"` or `"30s"`).
  #[view(new(into))]
  resolution: Utf8Bytes,
}

/// Parameters for [`Subscription::AccountMarket`] and [`Subscription::AccountOrders`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct AccountMarketSubscription {
  /// The target market ID.
  market_id: MarketId,
  /// The target account index.
  account_index: AccountIndex,
}

/// Lighter WebSocket channel subscription descriptor.
///
/// Outbound `subscribe`/`unsubscribe` frames format channels with `/` separators via
/// [`Subscription::channel_name`], whereas server responses echo channels with `:` separators
/// via [`Subscription::response_channel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum Subscription {
  /// Order book snapshot and 50 ms batched updates (`order_book/{market_id}`).
  OrderBook(MarketId),
  /// Best bid/offer updates (`ticker/{market_id}`).
  Ticker(MarketId),
  /// Perpetual market statistics for one market (`market_stats/{market_id}`).
  MarketStats(MarketId),
  /// Perpetual market statistics across all markets (`market_stats/all`).
  AllMarketStats,
  /// Perpetual market statistics for an explicit `market_ids` list (`market_stats`).
  MarketStatsBatch,
  /// Spot market statistics for one market (`spot_market_stats/{market_id}`).
  SpotMarketStats(MarketId),
  /// Spot market statistics across all spot markets (`spot_market_stats/all`).
  AllSpotMarketStats,
  /// Spot market statistics for an explicit `market_ids` list (`spot_market_stats`).
  SpotMarketStatsBatch,
  /// Binary-options market statistics for one market (`bo_market_stats/{market_id}`).
  BoMarketStats(MarketId),
  /// Binary-options market statistics across all markets (`bo_market_stats/all`).
  AllBoMarketStats,
  /// Binary-options market statistics for an explicit `market_ids` list (`bo_market_stats`).
  BoMarketStatsBatch,
  /// Public trade stream (`trade/{market_id}`).
  Trade(MarketId),
  /// Public trade stream across all markets (`trade/all`).
  AllTrades,
  /// Live trade candlestick stream (`candle/{market_id}/{resolution}`).
  Candle(CandleSubscription),
  /// Live mark-price candlestick stream (`mark_price_candle/{market_id}/{resolution}`).
  MarkPriceCandle(CandleSubscription),
  /// Underlying Up/Down candlestick stream (`up_down_candle/{symbol}/{duration}/{resolution}`).
  UpDownCandle(UpDownCandleSubscription),
  /// Rollup block height stream (`height`).
  Height,
  /// Public pool data stream (`pool_data/{account_index}`).
  PoolData(AccountIndex),
  /// Public pool metrics stream (`pool_info/{account_index}`).
  PoolInfo(AccountIndex),
  /// Unified account positions, assets, trades, shares, and funding (`account_all/{account_index}`).
  AccountAll(AccountIndex),
  /// Single-market account orders, position, trades, and funding (`account_market/{market_id}/{account_index}`).
  AccountMarket(AccountMarketSubscription),
  /// Account margin, leverage, and buying-power stats (`user_stats/{account_index}`).
  UserStats(AccountIndex),
  /// Account transaction execution and rejection stream (`account_tx/{account_index}`).
  AccountTx(AccountIndex),
  /// Account orders across all markets (`account_all_orders/{account_index}`).
  AccountAllOrders(AccountIndex),
  /// Account orders on a single market (`account_orders/{market_id}/{account_index}`).
  AccountOrders(AccountMarketSubscription),
  /// Account trades across all markets (`account_all_trades/{account_index}`).
  AccountAllTrades(AccountIndex),
  /// Order-grouped account trade aggregates (`account_aggregated_trades/{account_index}`).
  AccountAggregatedTrades(AccountIndex),
  /// Account positions and shares across all markets (`account_all_positions/{account_index}`).
  AccountAllPositions(AccountIndex),
  /// Account spot/margin asset balances (`account_all_assets/{account_index}`).
  AccountAllAssets(AccountIndex),
  /// Account spot average entry prices (`account_spot_avg_entry_prices/{account_index}`).
  AccountSpotAvgEntryPrices(AccountIndex),
  /// Account liquidation, deleverage, and announcement notifications (`notification/{account_index}`).
  Notification(AccountIndex),
  /// Open RFQ stream (`rfq`).
  Rfq,
  /// Live points stream on Lighter Robinhood Chain (`live_points/{account_index}`).
  LivePoints(AccountIndex),
}

impl Subscription {
  /// Formats the slash-delimited `"channel"` string used in outbound `subscribe`/`unsubscribe` frames.
  pub fn channel_name(&self) -> String {
    match self {
      Self::OrderBook(m) => format!("order_book/{m}"),
      Self::Ticker(m) => format!("ticker/{m}"),
      Self::MarketStats(m) => format!("market_stats/{m}"),
      Self::AllMarketStats => String::from("market_stats/all"),
      Self::MarketStatsBatch => String::from("market_stats"),
      Self::SpotMarketStats(m) => format!("spot_market_stats/{m}"),
      Self::AllSpotMarketStats => String::from("spot_market_stats/all"),
      Self::SpotMarketStatsBatch => String::from("spot_market_stats"),
      Self::BoMarketStats(m) => format!("bo_market_stats/{m}"),
      Self::AllBoMarketStats => String::from("bo_market_stats/all"),
      Self::BoMarketStatsBatch => String::from("bo_market_stats"),
      Self::Trade(m) => format!("trade/{m}"),
      Self::AllTrades => String::from("trade/all"),
      Self::Candle(sub) => format!("candle/{}/{}", sub.market_id, sub.resolution),
      Self::MarkPriceCandle(sub) => {
        format!("mark_price_candle/{}/{}", sub.market_id, sub.resolution)
      }
      Self::UpDownCandle(sub) => {
        format!(
          "up_down_candle/{}/{}/{}",
          sub.symbol, sub.duration, sub.resolution
        )
      }
      Self::Height => String::from("height"),
      Self::PoolData(acc) => format!("pool_data/{acc}"),
      Self::PoolInfo(acc) => format!("pool_info/{acc}"),
      Self::AccountAll(acc) => format!("account_all/{acc}"),
      Self::AccountMarket(sub) => {
        format!("account_market/{}/{}", sub.market_id, sub.account_index)
      }
      Self::UserStats(acc) => format!("user_stats/{acc}"),
      Self::AccountTx(acc) => format!("account_tx/{acc}"),
      Self::AccountAllOrders(acc) => format!("account_all_orders/{acc}"),
      Self::AccountOrders(sub) => {
        format!("account_orders/{}/{}", sub.market_id, sub.account_index)
      }
      Self::AccountAllTrades(acc) => format!("account_all_trades/{acc}"),
      Self::AccountAggregatedTrades(acc) => format!("account_aggregated_trades/{acc}"),
      Self::AccountAllPositions(acc) => format!("account_all_positions/{acc}"),
      Self::AccountAllAssets(acc) => format!("account_all_assets/{acc}"),
      Self::AccountSpotAvgEntryPrices(acc) => format!("account_spot_avg_entry_prices/{acc}"),
      Self::Notification(acc) => format!("notification/{acc}"),
      Self::Rfq => String::from("rfq"),
      Self::LivePoints(acc) => format!("live_points/{acc}"),
    }
  }

  /// Formats the colon-delimited `"channel"` string echoed in inbound server messages.
  pub fn response_channel(&self) -> String {
    match self {
      Self::OrderBook(m) => format!("order_book:{m}"),
      Self::Ticker(m) => format!("ticker:{m}"),
      Self::MarketStats(m) => format!("market_stats:{m}"),
      Self::AllMarketStats => String::from("market_stats:all"),
      Self::MarketStatsBatch => String::from("market_stats"),
      Self::SpotMarketStats(m) => format!("spot_market_stats:{m}"),
      Self::AllSpotMarketStats => String::from("spot_market_stats:all"),
      Self::SpotMarketStatsBatch => String::from("spot_market_stats"),
      Self::BoMarketStats(m) => format!("bo_market_stats:{m}"),
      Self::AllBoMarketStats => String::from("bo_market_stats:all"),
      Self::BoMarketStatsBatch => String::from("bo_market_stats"),
      Self::Trade(m) => format!("trade:{m}"),
      Self::AllTrades => String::from("trade:all"),
      Self::Candle(sub) => format!("candle:{}:{}", sub.market_id, sub.resolution),
      Self::MarkPriceCandle(sub) => {
        format!("mark_price_candle:{}:{}", sub.market_id, sub.resolution)
      }
      Self::UpDownCandle(sub) => {
        format!(
          "up_down_candle:{}:{}:{}",
          sub.symbol, sub.duration, sub.resolution
        )
      }
      Self::Height => String::from("height"),
      Self::PoolData(acc) => format!("pool_data:{acc}"),
      Self::PoolInfo(acc) => format!("pool_info:{acc}"),
      Self::AccountAll(acc) => format!("account_all:{acc}"),
      Self::AccountMarket(sub) => {
        format!("account_market:{}:{}", sub.market_id, sub.account_index)
      }
      Self::UserStats(acc) => format!("user_stats:{acc}"),
      Self::AccountTx(acc) => format!("account_tx:{acc}"),
      Self::AccountAllOrders(acc) => format!("account_all_orders:{acc}"),
      Self::AccountOrders(sub) => format!("account_orders:{}", sub.market_id),
      Self::AccountAllTrades(acc) => format!("account_all_trades:{acc}"),
      Self::AccountAggregatedTrades(acc) => format!("account_aggregated_trades:{acc}"),
      Self::AccountAllPositions(acc) => format!("account_all_positions:{acc}"),
      Self::AccountAllAssets(acc) => format!("account_all_assets:{acc}"),
      Self::AccountSpotAvgEntryPrices(acc) => format!("account_spot_avg_entry_prices:{acc}"),
      Self::Notification(acc) => format!("notification:{acc}"),
      Self::Rfq => String::from("rfq"),
      Self::LivePoints(acc) => format!("live_points:{acc}"),
    }
  }

  /// Returns `true` if subscribing to this channel requires an `"auth"` token.
  #[inline]
  pub const fn requires_auth(&self) -> bool {
    matches!(
      self,
      Self::AccountMarket(_)
        | Self::AccountTx(_)
        | Self::AccountAllOrders(_)
        | Self::AccountOrders(_)
        | Self::AccountAllAssets(_)
        | Self::AccountSpotAvgEntryPrices(_)
        | Self::Notification(_)
        | Self::Rfq
        | Self::LivePoints(_)
    )
  }
}
