//! Pure wire data models and `serde` codecs for Lighter's WebSocket API
//! (`wss://mainnet.zklighter.elliot.ai/stream`).

mod message;
mod request;
mod subscription;

pub use message::{
  WsAccountAggregatedTrades, WsAccountAll, WsAccountAllAssets, WsAccountAllOrders,
  WsAccountAllPositions, WsAccountAllTrades, WsAccountMarket, WsAccountOrders,
  WsAccountSpotAvgEntryPrices, WsAccountTx, WsAnnouncementNotification, WsAvgEntryPrice,
  WsCandleUpdate, WsConnected, WsDeleverageNotification, WsErrorEnvelope, WsHeightUpdate,
  WsLiquidationNotification, WsLivePoints, WsMarkPriceCandleUpdate, WsMarketStats,
  WsMarketStatsPayload, WsMarketStatsUpdate, WsMessage, WsNotification, WsNotificationContent,
  WsNotificationsUpdate, WsOrderBook, WsOrderBookLevel, WsOrderBookUpdate, WsPoolData,
  WsPoolInfoUpdate, WsSendTxBatchResponse, WsSendTxResponse, WsShutdown, WsSpotMarketStats,
  WsSpotMarketStatsPayload, WsSpotMarketStatsUpdate, WsTicker, WsTickerUpdate, WsTradeUpdate,
  WsUnsubscribed, WsUserStats, WsUserStatsGroup, WsUserStatsUpdate,
};
pub use request::{
  AuthRequest, SubscribeRequest, UnsubscribeRequest, WsRequest, WsSendTxBatchData, WsSendTxData,
};
pub use subscription::{
  AccountMarketSubscription, CandleSubscription, Subscription, UpDownCandleSubscription,
};
