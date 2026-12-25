#![cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use core::str::FromStr;

use lightercurl_types::{
  Decimal, Utf8Bytes,
  enums::{
    AccountTradingMode, AssetRouteType, BatchStatus, BridgeDepositStatus, BridgeDepositStep,
    CancelAllTimeInForce, CandleResolution, DisplayNameSource, ErrorCode, EventKind,
    ExecuteStatsPeriod, ExplorerSearchResultType, ExplorerStatsPeriod, FundingDirection,
    GroupingType, GuildDuelMetric, GuildDuelOfferStatus, GuildDuelPayoutKind,
    GuildDuelPayoutStatus, GuildDuelStatus, KeyType, L2TxAttributeType, LeaseStatus, MarginMode,
    MarginUpdateDirection, MarketKind, MarketOutcome, MarketStatus, MarketType, NotificationKind,
    OrderFillType, OrderStatus, OrderType, PositionSide, PositionSign, RfqDirection,
    RfqResponseStatus, RfqStatus, SelfTradeBehavior, SelfTradeEquality, SettlementType,
    TimeInForce, TokenAssetType, TokenLogoExtension, TokenMarketKind, TradeRole, TradeType,
    TxStatus, TxType, UpDownCandleResolution, VolumeQuotaPurchaseStatus,
  },
  error::ApiError,
  ids::{AccountIndex, ApiKeyIndex, AssetId, BlockHeight, MarketId, Nonce, TradeId},
  rest::{
    account::{
      Account, AccountApiKeys, AccountLimits, AccountMetadatas, ApiToken, DetailedAccounts,
      ExportData, HistoricalTradesExportData, L1Metadata, NextNonce, OrderFills, PnlLeaderboard,
      RespBuyVolumeQuota, RespChangeAccountTier, RespGetApiTokens, RespGetMakerOnlyApiKeys,
      RespPostApiToken, RespPublicPoolsMetadata, RespRevokeApiToken, RespSetMakerOnlyApiKeys,
      SubAccounts,
    },
    binary_options::{
      RespCreateEvent, RespGetBoPnL, RespGetEvents, RespGetOperatorMarkets, RespGetUpDownCandles,
      RespRegisterEventOrderBook,
    },
    explorer::{
      ExplorerAccountAssets, ExplorerAccountPositions, ExplorerBatch, ExplorerBatchDetail,
      ExplorerBlock, ExplorerBlockDetail, ExplorerLog, ExplorerMarket, ExplorerMarketLog,
      ExplorerSearchResult, ExplorerTotalValues, ExplorerTradePubDataEnvelope, ExplorerTx,
      ExplorerTxStats,
    },
    fee_credits::{RespGetLeaseOptions, RespGetLeases},
    guilds::{
      GuildDuelSide, GuildInviteCode, PublicProfile, RespGetGuild, RespGetGuildDuel,
      RespGetGuildDuelList, RespGetGuildList, RespGuildByReferralCode, RespGuildDuelMetrics,
      RespGuildJoinRequest, RespGuildLeaderboard, RespGuildMembership,
    },
    info::{
      PartnerStats, PartnerStatsV2, RespGetExchangeMetrics, RespGetExecuteStats,
      RespPriceOracleInfo, RespSyntheticSpotInfo, TokenList,
    },
    market::{
      AggregatedTrades, AssetDetails, Candles, ExchangeStats, FundingRates, Fundings,
      MarkPriceCandles, MarketPriceCharts, OrderBook, OrderBookDetails, OrderBookOrders,
      OrderBooks, Trades,
    },
    notifications::RespGetNotificationHistory,
    points::{Leaderboard, LivePointsTotal},
    referral::{
      ReferralCode, ReferralPoints, ReferralStats, RespUpdateKickback, RespUpdateReferralCode,
      UserReferrals,
    },
    rfq::{RespCreateRfq, RespGetRfq, RespListRfqs, RespRespondToRfq, RespUpdateRfq, RfqMetadata},
    system::{
      Announcements, ContractAddress, CurrentHeight, FeeTiers, Layer1BasicInfo, ResultCode, Status,
      SystemConfig, TransferFeeInfo, WithdrawalDelay,
    },
    tx::{
      AccountTxs, ApproveIntegratorTxInfo, BinaryOptionsOperatorCreateMarketTxInfo,
      BinaryOptionsOperatorSettleMarketTxInfo, BinaryOptionsOperatorUpdateMarketTxInfo,
      BridgeSupportedNetworks, BurnSharesTxInfo, CancelAllOrdersTxInfo, CancelOrderTxInfo,
      ChangeEcdsaPubKeyTxInfo, ChangePubKeyTxInfo, CreateGroupedOrdersTxInfo,
      CreateIntentAddressResp, CreateOrderTxInfo, CreatePublicPoolTxInfo, CreateSubAccountTxInfo,
      Deposit, EnrichedTx, L2TxAttributes, MintSharesTxInfo, ModifyOrderTxInfo, ReqSendTx,
      ReqSendTxBatch, RespFastWithdraw, RespGetFastBridgeInfo, StakeAssetsTxInfo, TransferTxInfo,
      TxHash, UnstakeAssetsTxInfo, UpdateAccountAssetConfigTxInfo, UpdateAccountConfigTxInfo,
      UpdateLeverageTxInfo, UpdateMarginTxInfo, UpdatePublicPoolTxInfo, WithdrawTxInfo,
    },
  },
  ws::{
    AccountMarketSubscription, AuthRequest, CandleSubscription, SubscribeRequest, Subscription,
    UnsubscribeRequest, UpDownCandleSubscription, WsMessage, WsRequest, WsSendTxBatchData,
    WsSendTxData,
  },
};

fn decode<T: serde::de::DeserializeOwned>(raw: &str) -> T {
  serde_json::from_str(raw).unwrap_or_else(|err| panic!("failed to decode fixture: {err}\n{raw}"))
}

#[test]
fn rest_system_live_fixtures() {
  let status: Status = decode(include_str!("fixtures/status.json"));
  assert_eq!(status.status(), 200);
  assert_eq!(status.network_id(), 1);
  assert!(status.timestamp() > 0);

  let info: ContractAddress = decode(include_str!("fixtures/info.json"));
  assert_eq!(
    format!("{:#x}", info.contract_address()),
    "0x3b4d794a66304f130a4db8f2551b0070dfcf5ca7"
  );

  let cfg: SystemConfig = decode(include_str!("fixtures/system_config.json"));
  assert!(cfg.code().is_ok());
  assert_eq!(cfg.liquidity_pool_index(), AccountIndex::LLP);
  assert!(cfg.staking_pool_index().is_sub_account_or_pool());

  let l1: Layer1BasicInfo = decode(include_str!("fixtures/layer1_basic_info.json"));
  assert!(l1.code().is_ok());
  assert!(l1.l1_providers_health());
  assert!(!l1.contract_addresses().is_empty());

  let delay: WithdrawalDelay = decode(include_str!("fixtures/withdrawal_delay.json"));
  assert!(delay.seconds() > 0);

  let transfer_fee: TransferFeeInfo = decode(include_str!("fixtures/transfer_fee_info.json"));
  assert!(transfer_fee.code().is_ok());
  assert_eq!(transfer_fee.transfer_fee_usdc(), 0);

  let ann: Announcements = decode(include_str!("fixtures/announcement.json"));
  assert!(ann.code().is_ok());
  assert!(!ann.announcements().is_empty());

  let perm_ann: Announcements = decode(
    r#"{"code":200,"announcements":[{"title":"Notice","content":"Ongoing.","created_at":1796141281}]}"#,
  );
  assert!(perm_ann.code().is_ok());
  assert_eq!(perm_ann.announcements().len(), 1);
  assert_eq!(perm_ann.announcements()[0].expired_at(), 0);

  let tiers: FeeTiers = decode(include_str!("fixtures/fee_tiers.json"));
  assert!(!tiers.user_tiers().is_empty());
  assert_eq!(tiers.user_tiers()[0].name(), "standard");
}

#[test]
fn rest_market_live_fixtures() {
  let books: OrderBooks = decode(include_str!("fixtures/order_books.json"));
  assert!(books.code().is_ok());
  assert!(!books.order_books().is_empty());
  assert!(books.order_books()[0].created_at() > 0);

  let perps: OrderBookDetails = decode(include_str!("fixtures/order_book_details.json"));
  assert!(perps.code().is_ok());
  assert_eq!(perps.order_book_details().len(), 1);
  let eth = &perps.order_book_details()[0];
  assert_eq!(eth.symbol(), "ETH");
  assert_eq!(eth.market_id(), MarketId::new(0));
  assert_eq!(eth.market_type(), MarketType::Perp);
  assert_eq!(eth.status(), MarketStatus::Active);

  let spot: OrderBookDetails = decode(include_str!("fixtures/order_book_details_spot.json"));
  assert!(spot.code().is_ok());
  assert!(spot.order_book_details().is_empty());
  assert!(!spot.spot_order_book_details().is_empty());
  assert_eq!(
    spot.spot_order_book_details()[0].market_type(),
    MarketType::Spot
  );

  let depth: OrderBookOrders = decode(include_str!("fixtures/order_book_orders.json"));
  assert!(depth.code().is_ok());
  assert!(!depth.asks().is_empty());
  assert!(!depth.bids().is_empty());

  let recent: Trades = decode(include_str!("fixtures/recent_trades.json"));
  assert!(recent.code().is_ok());
  assert!(!recent.trades().is_empty());
  assert_eq!(recent.trades()[0].kind(), TradeType::Trade);

  let trades: Trades = decode(include_str!("fixtures/trades.json"));
  assert!(trades.code().is_ok());
  assert!(trades.next_cursor().is_some());

  let candles: Candles = decode(include_str!("fixtures/candles.json"));
  assert!(candles.code().is_ok());
  assert_eq!(candles.resolution(), CandleResolution::OneHour);
  assert!(!candles.candles().is_empty());

  let mark_candles: MarkPriceCandles = decode(include_str!("fixtures/mark_price_candles.json"));
  assert!(mark_candles.code().is_ok());
  assert_eq!(mark_candles.resolution(), CandleResolution::OneHour);
  assert!(!mark_candles.candles().is_empty());

  let fr: FundingRates = decode(include_str!("fixtures/funding_rates.json"));
  assert!(fr.code().is_ok());
  assert!(!fr.funding_rates().is_empty());

  let fundings: Fundings = decode(include_str!("fixtures/fundings.json"));
  assert!(fundings.code().is_ok());
  assert_eq!(fundings.resolution(), CandleResolution::OneHour);
  assert_eq!(fundings.fundings()[0].direction(), FundingDirection::Long);

  let stats: ExchangeStats = decode(include_str!("fixtures/exchange_stats.json"));
  assert!(stats.code().is_ok());
  assert!(stats.total() > 0);
  assert!(!stats.order_book_stats().is_empty());

  let assets: AssetDetails = decode(include_str!("fixtures/asset_details.json"));
  assert!(assets.code().is_ok());
  assert!(
    assets
      .asset_details()
      .iter()
      .any(|a| a.asset_id() == AssetId::LIT)
  );
}

#[test]
fn rest_account_and_tx_live_fixtures() {
  let acc: DetailedAccounts = decode(include_str!("fixtures/account_by_index.json"));
  assert!(acc.code().is_ok());
  assert_eq!(acc.accounts().len(), 1);
  assert_eq!(acc.accounts()[0].index(), AccountIndex::TREASURY);
  assert_eq!(
    acc.accounts()[0].account_trading_mode(),
    AccountTradingMode::Classic
  );
  assert!(acc.accounts()[0].available_balance().is_some());

  let llp: DetailedAccounts = decode(include_str!("fixtures/account_llp.json"));
  assert!(llp.code().is_ok());
  assert_eq!(llp.accounts()[0].index(), AccountIndex::LLP);
  assert_eq!(
    llp.accounts()[0].account_trading_mode(),
    AccountTradingMode::Unified
  );
  assert!(llp.accounts()[0].pool_info().is_some());

  let subs: SubAccounts = decode(include_str!("fixtures/accounts_by_l1_zero.json"));
  assert!(subs.code().is_ok());
  assert!(!subs.sub_accounts().is_empty());
  assert_eq!(subs.sub_accounts()[0].available_balance(), None);

  let keys: AccountApiKeys = decode(include_str!("fixtures/apikeys.json"));
  assert!(keys.code().is_ok());
  assert!(!keys.api_keys().is_empty());
  assert_eq!(keys.api_keys()[0].key_type(), Some(KeyType::Schnorr));

  let nonce: NextNonce = decode(include_str!("fixtures/next_nonce.json"));
  assert!(nonce.code().is_ok());
  assert_eq!(nonce.nonce(), Nonce::new(0));

  let tx: EnrichedTx = decode(include_str!("fixtures/tx_by_hash.json"));
  assert_eq!(tx.code(), Some(ErrorCode::OK));
  assert_eq!(tx.tx_type(), TxType::InternalClaimOrder);
  assert_eq!(tx.status(), TxStatus::PendingFinalState);
  assert!(tx.nonce().is_nil());
  assert!(tx.api_key_index().is_nil());

  let pools: RespPublicPoolsMetadata =
    decode(include_str!("fixtures/public_pools_metadata_llp.json"));
  assert!(pools.code().is_ok());
  assert!(!pools.public_pools().is_empty());

  let nets: BridgeSupportedNetworks = decode(include_str!("fixtures/deposit_networks.json"));
  assert!(nets.code().is_ok());
  assert!(!nets.networks().is_empty());

  let fb: RespGetFastBridgeInfo = decode(include_str!("fixtures/fastbridge_info.json"));
  assert!(fb.code().is_ok());
  assert_eq!(fb.fast_bridge_limit(), Decimal::ZERO);

  let err: ApiError = decode(include_str!("fixtures/error_invalid_param.json"));
  assert_eq!(err.code(), ErrorCode::INVALID_PARAM);
  assert!(err.message().contains("invalid param"));
}

#[test]
fn explorer_live_fixtures() {
  let blocks: Vec<ExplorerBlock> = decode(include_str!("fixtures/explorer_blocks.json"));
  assert!(!blocks.is_empty());
  assert!(blocks[0].block_height().get() > 0);

  let batches: Vec<ExplorerBatch> = decode(include_str!("fixtures/explorer_batches.json"));
  assert!(!batches.is_empty());
  assert_eq!(batches[0].batch_status(), Some(BatchStatus::Committed));
  assert!(
    batches
      .iter()
      .any(|b| b.batch_status() == Some(BatchStatus::NothingToExecute))
  );

  let markets: Vec<ExplorerMarket> = decode(include_str!("fixtures/explorer_markets.json"));
  assert!(!markets.is_empty());

  let total: ExplorerTotalValues = decode(include_str!("fixtures/explorer_total.json"));
  assert!(total.blocks() > 0);
  assert!(total.txs() > 0);

  let log: ExplorerLog<ExplorerTradePubDataEnvelope> =
    decode(include_str!("fixtures/explorer_log_by_hash.json"));
  assert_eq!(log.tx_type(), "InternalClaimOrder");
  assert_eq!(log.pubdata_type(), "Trade");
  assert_eq!(
    log.pubdata().trade_pubdata().market_index(),
    MarketId::new(0)
  );
}

#[test]
fn websocket_live_fixtures() {
  let msg: WsMessage = decode(include_str!("fixtures/ws_connected.json"));
  assert!(msg.is_connected());
  assert_eq!(msg.message_type(), Some("connected"));
  assert!(msg.unwrap_connected().session_id().is_some());

  let msg: WsMessage = decode(include_str!("fixtures/ws_pong.json"));
  assert!(msg.is_pong());
  assert_eq!(msg.message_type(), Some("pong"));

  let msg: WsMessage = decode(include_str!("fixtures/ws_error.json"));
  assert!(msg.is_error());
  assert_eq!(msg.message_type(), None);
  let err = msg.unwrap_error();
  assert_eq!(err.error().code(), ErrorCode::new(30005));
  assert_eq!(err.error().message(), "Invalid Channel");

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_ticker.json"));
  let ticker = msg.unwrap_subscribed_ticker();
  assert_eq!(ticker.channel(), "ticker:0");
  assert_eq!(ticker.ticker().symbol(), "ETH");
  assert!(ticker.ticker().best_ask().is_some());
  assert!(ticker.ticker().best_bid().is_some());

  let msg: WsMessage = decode(include_str!(
    "fixtures/ws_subscribed_market_stats_single.json"
  ));
  let ms = msg.unwrap_subscribed_market_stats();
  assert_eq!(ms.channel(), "market_stats:0");
  let single = ms.market_stats().try_unwrap_single_ref().unwrap();
  assert_eq!(single.symbol(), Some("ETH"));
  assert!(single.open_interest_usd().is_some());

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_market_stats_all.json"));
  let ms_all = msg.unwrap_subscribed_market_stats();
  assert_eq!(ms_all.channel(), "market_stats:all");
  let many = ms_all.market_stats().try_unwrap_many_ref().unwrap();
  assert!(many.contains_key("0"));

  let msg: WsMessage = decode(include_str!(
    "fixtures/ws_subscribed_spot_market_stats_single.json"
  ));
  let sms = msg.unwrap_subscribed_spot_market_stats();
  let spot_single = sms.spot_market_stats().try_unwrap_single_ref().unwrap();
  assert_eq!(spot_single.symbol(), Some("ETH/USDC"));
  assert!(spot_single.best_ask_price().is_some());

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_order_book.json"));
  let ob = msg.unwrap_subscribed_order_book();
  assert_eq!(ob.channel(), "order_book:0");
  assert!(!ob.order_book().asks().is_empty());
  assert!(!ob.order_book().bids().is_empty());

  let msg: WsMessage = decode(include_str!("fixtures/ws_update_order_book.json"));
  let ob_upd = msg.unwrap_update_order_book();
  assert!(ob_upd.order_book().begin_nonce().is_some());

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_trade.json"));
  let tr = msg.unwrap_subscribed_trade();
  assert!(!tr.trades().is_empty());
  assert!(!tr.liquidation_trades().is_empty());

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_candle.json"));
  assert_eq!(msg.unwrap_subscribed_candle().channel(), "candle:0:1m");

  let msg: WsMessage = decode(include_str!(
    "fixtures/ws_subscribed_mark_price_candle.json"
  ));
  assert_eq!(
    msg.unwrap_subscribed_mark_price_candle().channel(),
    "mark_price_candle:0:1m"
  );

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_height.json"));
  let h = msg.unwrap_subscribed_height();
  assert_eq!(h.channel(), "height");
  assert!(h.height().get() > 0);

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_user_stats.json"));
  let us = msg.unwrap_subscribed_user_stats();
  assert_eq!(us.channel(), "user_stats:1");
  assert!(us.stats().cross_stats().is_some());
  assert!(us.stats().total_stats().is_some());

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_pool_info.json"));
  let pi = msg.unwrap_subscribed_pool_info();
  assert_eq!(pi.channel(), "pool_info:281474976710654");
  assert!(!pi.pool_info().strategies().is_empty());

  let msg: WsMessage = decode(include_str!("fixtures/ws_subscribed_account_all.json"));
  let aa = msg.unwrap_subscribed_account_all();
  assert_eq!(aa.account(), AccountIndex::LLP);
  assert!(aa.assets().is_some());
  assert!(!aa.positions().is_empty());

  let msg: WsMessage = decode(include_str!("fixtures/ws_update_account_all.json"));
  let aa_upd = msg.unwrap_update_account_all();
  assert!(aa_upd.assets().is_none());

  let msg: WsMessage = decode(include_str!(
    "fixtures/ws_subscribed_account_all_trades.json"
  ));
  assert!(
    !msg
      .unwrap_subscribed_account_all_trades()
      .trades()
      .is_empty()
  );

  let msg: WsMessage = decode(include_str!(
    "fixtures/ws_subscribed_account_all_positions.json"
  ));
  let aap = msg.unwrap_subscribed_account_all_positions();
  assert!(!aap.positions().is_empty());
  let first_pos = aap.positions().values().next().unwrap();
  assert!(matches!(
    first_pos.sign(),
    PositionSign::Long | PositionSign::Short
  ));
}

#[test]
fn websocket_requests_and_synthetic_envelopes_round_trip() {
  let sub = Subscription::Candle(CandleSubscription::new(
    MarketId::new(0),
    CandleResolution::FiveMinutes,
  ));
  assert_eq!(sub.channel_name(), "candle/0/5m");
  assert_eq!(sub.response_channel(), "candle:0:5m");
  assert!(!sub.requires_auth());

  let priv_sub = Subscription::AccountOrders(AccountMarketSubscription::new(
    MarketId::new(0),
    AccountIndex::new(42),
  ));
  assert_eq!(priv_sub.channel_name(), "account_orders/0/42");
  assert_eq!(priv_sub.response_channel(), "account_orders:0");
  assert!(priv_sub.requires_auth());

  let updown = Subscription::UpDownCandle(UpDownCandleSubscription::new("eth", "15m", "1s"));
  assert_eq!(updown.channel_name(), "up_down_candle/eth/15m/1s");

  let req = WsRequest::Subscribe(
    SubscribeRequest::from_subscription(&Subscription::MarketStatsBatch)
      .with_market_ids(vec![MarketId::new(0), MarketId::new(1)])
      .with_partial(true),
  );
  let json = serde_json::to_string(&req).unwrap();
  let back: WsRequest = serde_json::from_str(&json).unwrap();
  assert_eq!(back, req);

  let unsub = WsRequest::Unsubscribe(UnsubscribeRequest::from_subscription(
    &Subscription::OrderBook(MarketId::new(0)),
  ));
  assert_eq!(
    serde_json::from_str::<WsRequest>(&serde_json::to_string(&unsub).unwrap()).unwrap(),
    unsub
  );

  let auth = WsRequest::Auth(AuthRequest::new("1700000000:42:4:deadbeef"));
  assert_eq!(
    serde_json::from_str::<WsRequest>(&serde_json::to_string(&auth).unwrap()).unwrap(),
    auth
  );

  let send_tx = WsRequest::SendTx(
    WsSendTxData::new(
      TxType::L2CancelAllOrders,
      r#"{"AccountIndex":42,"ApiKeyIndex":4,"TimeInForce":0,"Time":0,"ExpiredAt":1796625000000,"Nonce":9,"Sig":"CC\"CC\\n\u0041","Extra":{"neg":-7,"arr":[true,false,null,1.5],"empty":{}}}"#,
    )
    .with_id("req-1")
    .with_price_protection(true),
  );
  let send_tx_json = serde_json::to_string(&send_tx).unwrap();
  let send_tx_val: serde_json::Value = serde_json::from_str(&send_tx_json).unwrap();
  assert!(
    send_tx_val["data"]["tx_info"].is_object(),
    "WS jsonapi/sendtx must encode data.tx_info as a JSON object, got {send_tx_json}"
  );
  assert_eq!(send_tx_val["data"]["tx_info"]["AccountIndex"], 42);
  assert_eq!(send_tx_val["data"]["tx_info"]["Nonce"], 9);
  assert_eq!(send_tx_val["data"]["tx_info"]["Extra"]["neg"], -7);
  assert_eq!(send_tx_val["data"]["tx_info"]["Sig"], "CC\"CC\\nA");
  let round_tripped = serde_json::from_str::<WsRequest>(&send_tx_json).unwrap();
  assert_eq!(serde_json::to_string(&round_tripped).unwrap(), send_tx_json);
  // Non-object or malformed tx_info must be rejected during WS serialization.
  assert!(
    serde_json::to_string(&WsRequest::SendTx(WsSendTxData::new(
      TxType::L2CancelAllOrders,
      "[1,2,3]"
    )))
    .is_err()
  );
  assert!(
    serde_json::to_string(&WsRequest::SendTx(WsSendTxData::new(
      TxType::L2CancelAllOrders,
      "not-json"
    )))
    .is_err()
  );

  let send_tx_resp_msg: WsMessage = decode(
    r#"{"type":"jsonapi/sendtx","id":"example","code":200,"tx_hash":"0xdeadbeef","predicted_execution_time_ms":1797646532844}"#,
  );
  assert_eq!(send_tx_resp_msg.message_type(), Some("jsonapi/sendtx"));
  let send_tx_resp = send_tx_resp_msg.unwrap_send_tx_response();
  assert_eq!(send_tx_resp.id(), Some("example"));
  assert_eq!(send_tx_resp.code(), ErrorCode::OK);
  assert_eq!(send_tx_resp.tx_hash(), "0xdeadbeef");
  assert_eq!(
    send_tx_resp.predicted_execution_time_ms(),
    Some(1_797_646_532_844)
  );

  // Error reply carrying `"type":"jsonapi/sendtx"` must still decode as `WsMessage::Error`.
  let send_tx_err_msg: WsMessage = decode(
    r#"{"type":"jsonapi/sendtx","id":"example","error":{"code":21501,"message":"invalid tx info"}}"#,
  );
  let send_tx_err = send_tx_err_msg.unwrap_error();
  assert_eq!(send_tx_err.kind(), Some("jsonapi/sendtx"));
  assert_eq!(send_tx_err.id(), Some("example"));
  assert_eq!(send_tx_err.error().code(), ErrorCode::new(21501));

  let send_batch_resp_msg: WsMessage = decode(
    r#"{"type":"jsonapi/sendtxbatch","id":"batch-1","code":200,"tx_hash":["0xaa","0xbb"],"predicted_execution_time_ms":1797646532844}"#,
  );
  assert_eq!(
    send_batch_resp_msg.message_type(),
    Some("jsonapi/sendtxbatch")
  );
  let send_batch_resp = send_batch_resp_msg.unwrap_send_tx_batch_response();
  assert_eq!(send_batch_resp.id(), Some("batch-1"));
  assert_eq!(send_batch_resp.tx_hash().len(), 2);

  let unsub_ack_msg: WsMessage = decode(r#"{"type":"unsubscribed","channel":"order_book:4096"}"#);
  assert_eq!(unsub_ack_msg.message_type(), Some("unsubscribed"));
  assert_eq!(
    unsub_ack_msg.unwrap_unsubscribed().channel(),
    "order_book:4096"
  );

  // AccountLimits strict-serde regression: accept responses both with and without bo_maker_fee_rate.
  let limits_with: AccountLimits = decode(
    r#"{"code":200,"max_llp_percentage":50,"user_tier":"standard","can_create_public_pool":false,"max_llp_amount":"0","current_maker_fee_tick":0,"current_taker_fee_tick":0,"effective_lit_stakes":"0","leased_lit":"0","user_tier_name":"Standard","bo_user_tier_name":"bo_0","bo_fee_rate":1,"bo_maker_fee_rate":1}"#,
  );
  assert_eq!(limits_with.bo_user_tier_name(), Some("bo_0"));
  assert_eq!(limits_with.bo_fee_rate(), Some(1.0));
  assert_eq!(limits_with.bo_maker_fee_rate(), Some(1.0));

  let limits_without: AccountLimits = decode(
    r#"{"code":200,"max_llp_percentage":50,"user_tier":"standard","can_create_public_pool":false,"max_llp_amount":"0","current_maker_fee_tick":0,"current_taker_fee_tick":0,"effective_lit_stakes":"0","leased_lit":"0","user_tier_name":"Standard","bo_user_tier_name":"bo_0","bo_fee_rate":1}"#,
  );
  assert_eq!(limits_without.bo_fee_rate(), Some(1.0));
  assert_eq!(limits_without.bo_maker_fee_rate(), None);

  let send_batch =
    WsRequest::SendTxBatch(WsSendTxBatchData::new("[14,15]", "[{},{}]").with_id("batch-1"));
  assert_eq!(
    serde_json::from_str::<WsRequest>(&serde_json::to_string(&send_batch).unwrap()).unwrap(),
    send_batch
  );

  let auth_msg: WsMessage = decode(r#"{"type":"authenticated"}"#);
  assert!(auth_msg.is_authenticated());

  let shutdown_msg: WsMessage = decode(r#"{"type":"shutdown","close_in_ms":7350}"#);
  assert_eq!(shutdown_msg.unwrap_shutdown().close_in_ms(), 7350);

  let notif_msg: WsMessage = decode(
    r#"{"channel":"notification:42","notifs":[{"id":"n1","created_at":"2026-12-07T00:00:00Z","updated_at":"2026-12-07T00:00:00Z","kind":"announcement","account_index":42,"content":{"title":"Maintenance","content":"Window","created_at":1796600000},"ack":false}],"type":"update/notification"}"#,
  );
  let notif = notif_msg.unwrap_update_notification();
  assert_eq!(notif.notifs().len(), 1);
  assert!(notif.notifs()[0].content().is_announcement());

  let points_msg: WsMessage =
    decode(r#"{"channel":"live_points:42","total_live_points":125.5,"type":"update/live_points"}"#);
  assert_eq!(
    points_msg.unwrap_update_live_points().total_live_points(),
    125.5
  );
}

#[test]
fn signed_tx_info_payloads_round_trip() {
  let mut attrs = L2TxAttributes::new();
  attrs.insert(L2TxAttributeType::SkipTxNonce, 1);
  assert_eq!(attrs.len(), 1);
  assert_eq!(attrs.get(L2TxAttributeType::SkipTxNonce), Some(1));

  let create_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"ClientOrderIndex":1001,"BaseAmount":10000,"Price":149050,"IsAsk":0,"Type":0,"TimeInForce":1,"ReduceOnly":0,"TriggerPrice":0,"OrderExpiry":1796700000000,"ExpiredAt":1796625000000,"Nonce":7,"Sig":"AAAA","L2TxAttributes":{"4":1}}"#;
  let create: CreateOrderTxInfo = decode(create_json);
  assert_eq!(create.account_index(), AccountIndex::new(42));
  assert_eq!(create.api_key_index(), ApiKeyIndex::new(4));
  assert!(!create.is_ask());
  assert_eq!(
    OrderType::from_tx_code(create.order_type()).unwrap(),
    OrderType::Limit
  );
  assert_eq!(
    TimeInForce::from_tx_code(create.time_in_force()).unwrap(),
    TimeInForce::GoodTillTime
  );
  assert_eq!(
    create.attributes().get(L2TxAttributeType::SkipTxNonce),
    Some(1)
  );
  let re_encoded = serde_json::to_string(&create).unwrap();
  assert_eq!(decode::<CreateOrderTxInfo>(&re_encoded), create);

  let cancel_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"Index":1001,"ExpiredAt":1796625000000,"Nonce":8,"Sig":"BBBB"}"#;
  let cancel: CancelOrderTxInfo = decode(cancel_json);
  assert_eq!(cancel.nonce(), Nonce::new(8));
  assert!(cancel.attributes().is_empty());

  let cancel_all_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"TimeInForce":0,"Time":0,"ExpiredAt":1796625000000,"Nonce":9,"Sig":"CCCC"}"#;
  let cancel_all: CancelAllOrdersTxInfo = decode(cancel_all_json);
  assert_eq!(cancel_all.time_in_force(), CancelAllTimeInForce::Immediate);

  let modify_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"Index":1001,"BaseAmount":20000,"Price":149100,"TriggerPrice":0,"ExpiredAt":1796625000000,"Nonce":10,"Sig":"DDDD"}"#;
  let modify: ModifyOrderTxInfo = decode(modify_json);
  assert_eq!(modify.base_amount(), 20000);

  let grouped_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"GroupingType":1,"Orders":[{"MarketIndex":0,"ClientOrderIndex":1,"BaseAmount":1000,"Price":149000,"IsAsk":0,"Type":0,"TimeInForce":1,"ReduceOnly":0,"TriggerPrice":0,"OrderExpiry":1796700000000}],"ExpiredAt":1796625000000,"Nonce":11,"Sig":"EEEE"}"#;
  let grouped: CreateGroupedOrdersTxInfo = decode(grouped_json);
  assert_eq!(grouped.grouping_type(), GroupingType::OneTriggersTheOther);
  assert_eq!(grouped.orders().len(), 1);

  let lev_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"InitialMarginFraction":500,"MarginMode":1,"ExpiredAt":1796625000000,"Nonce":12,"Sig":"FFFF"}"#;
  let lev: UpdateLeverageTxInfo = decode(lev_json);
  assert_eq!(lev.margin_mode(), MarginMode::Isolated);

  let margin_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"USDCAmount":5000000,"Direction":1,"ExpiredAt":1796625000000,"Nonce":13,"Sig":"GGGG"}"#;
  let margin: UpdateMarginTxInfo = decode(margin_json);
  assert_eq!(margin.direction(), MarginUpdateDirection::Add);
  assert_eq!(margin.usdc_amount(), 5_000_000);

  let req = ReqSendTx::new(TxType::L2CreateOrder, create_json).with_price_protection(true);
  assert_eq!(
    decode::<ReqSendTx>(&serde_json::to_string(&req).unwrap()),
    req
  );

  let batch = ReqSendTxBatch::new("[14]", format!("[{create_json}]"));
  assert_eq!(
    decode::<ReqSendTxBatch>(&serde_json::to_string(&batch).unwrap()),
    batch
  );

  let order_status: OrderStatus = decode(r#""canceled-post-only""#);
  assert_eq!(order_status, OrderStatus::CanceledPostOnly);
  assert_eq!(
    Decimal::from_str("0.000100").unwrap().to_string(),
    "0.000100"
  );

  let long_hash = "0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
  let utf8 = Utf8Bytes::copy_from_str(long_hash);
  let encoded = serde_json::to_string(&utf8).unwrap();
  assert_eq!(decode::<Utf8Bytes>(&encoded), long_hash);
}

#[cfg(feature = "strict-serde")]
#[test]
fn strict_serde_rejects_unknown_fields_and_tx_types() {
  assert!(
    serde_json::from_str::<Status>(r#"{"status":200,"network_id":1,"timestamp":1,"extra":true}"#)
      .is_err()
  );
  assert!(
    serde_json::from_str::<WsMessage>(r#"{"type":"shutdown","close_in_ms":1000,"extra":1}"#)
      .is_err()
  );
  assert!(serde_json::from_str::<WsRequest>(r#"{"type":"ping","extra":1}"#).is_err());
  assert!(serde_json::from_str::<WsRequest>(r#"{"type":"pong","extra":1}"#).is_err());
  assert!(serde_json::from_str::<WsMessage>(r#"{"type":"ping","extra":1}"#).is_err());
  assert!(serde_json::from_str::<WsMessage>(r#"{"type":"pong","extra":1}"#).is_err());
  assert!(serde_json::from_str::<WsMessage>(r#"{"type":"authenticated","extra":1}"#).is_err());
  assert!(
    serde_json::from_str::<WsMessage>(
      r#"{"type":"unsubscribed","channel":"order_book:0","extra":1}"#
    )
    .is_err()
  );
  assert!(
    serde_json::from_str::<WsMessage>(
      r#"{"type":"jsonapi/sendtx","id":"1","code":200,"tx_hash":"0x1","extra":1}"#
    )
    .is_err()
  );
  assert!(serde_json::from_str::<TxType>("200").is_err());
}

#[cfg(not(feature = "strict-serde"))]
#[test]
fn non_strict_serde_tolerates_unknown_fields_and_tx_types() {
  let status: Status = decode(r#"{"status":200,"network_id":1,"timestamp":1,"extra":true}"#);
  assert_eq!(status.status(), 200);
  let req: WsRequest = decode(r#"{"type":"ping","extra":1}"#);
  assert!(req.is_ping());
  let msg: WsMessage = decode(r#"{"type":"pong","extra":1}"#);
  assert!(msg.is_pong());
  let tx_type: TxType = decode("200");
  assert_eq!(tx_type, TxType::Unknown(200));
}

#[test]
fn all_int_enums_serde_round_trip_and_error_paths() {
  fn check_int_enum<T>(valid: &[T], invalid_json: &[&str])
  where
    T: Copy + core::fmt::Debug + PartialEq + serde::Serialize + serde::de::DeserializeOwned,
  {
    for &item in valid {
      let raw = serde_json::to_string(&item).unwrap();
      let back: T = serde_json::from_str(&raw).unwrap();
      assert_eq!(back, item);
    }
    for &bad in invalid_json {
      assert!(
        serde_json::from_str::<T>(bad).is_err(),
        "expected error decoding {bad} into {}",
        core::any::type_name::<T>()
      );
    }
  }

  check_int_enum(
    &[
      TxType::Empty,
      TxType::L2CreateOrder,
      TxType::L2CancelAllOrders,
      TxType::L2ChangeEcdsaPubKey,
    ],
    &["-1", "256", "99999999999999999999", r#""14""#],
  );
  check_int_enum(
    &[
      TxStatus::Failed,
      TxStatus::Pending,
      TxStatus::Executed,
      TxStatus::PendingFinalState,
    ],
    &["-1", "4", "9999999999999", "-9999999999999", r#""ok""#],
  );
  check_int_enum(
    &[KeyType::Schnorr, KeyType::Ecdsa],
    &["-1", "2", "300", r#""ecdsa""#],
  );
  check_int_enum(
    &[MarginMode::Cross, MarginMode::Isolated],
    &["-1", "2", "300", "true"],
  );
  check_int_enum(
    &[MarginUpdateDirection::Remove, MarginUpdateDirection::Add],
    &["-1", "2", "300", "null"],
  );
  check_int_enum(
    &[AccountTradingMode::Classic, AccountTradingMode::Unified],
    &["-1", "2", "300", "{}"],
  );
  check_int_enum(
    &[PositionSign::Short, PositionSign::Long],
    &["0", "-2", "2", "-999", "999", r#""long""#],
  );
  check_int_enum(
    &[
      GroupingType::None,
      GroupingType::OneTriggersTheOther,
      GroupingType::OneCancelsTheOther,
      GroupingType::OneTriggersAOneCancelsTheOther,
    ],
    &["-1", "4", "300", "[]"],
  );
  check_int_enum(
    &[
      CancelAllTimeInForce::Immediate,
      CancelAllTimeInForce::Scheduled,
      CancelAllTimeInForce::AbortScheduled,
    ],
    &["-1", "3", "300", "false"],
  );
  check_int_enum(
    &[AssetRouteType::Perps, AssetRouteType::Spot],
    &["-1", "2", "300", r#""spot""#],
  );
  check_int_enum(
    &[
      SelfTradeBehavior::ExpireMaker,
      SelfTradeBehavior::ExpireTaker,
      SelfTradeBehavior::CancelBoth,
      SelfTradeBehavior::Reduce,
    ],
    &["-1", "4", "300", "null"],
  );
  check_int_enum(
    &[
      SelfTradeEquality::AccountIndex,
      SelfTradeEquality::MasterAccountIndex,
    ],
    &["-1", "2", "300", "null"],
  );
  check_int_enum(
    &[
      L2TxAttributeType::IntegratorAccountIndex,
      L2TxAttributeType::IntegratorTakerFee,
      L2TxAttributeType::IntegratorMakerFee,
      L2TxAttributeType::SkipTxNonce,
      L2TxAttributeType::CancelAllMarketIndex,
      L2TxAttributeType::SelfTradeBehaviorMode,
      L2TxAttributeType::SelfTradeEqualityMode,
      L2TxAttributeType::OrderVersion,
      L2TxAttributeType::RevokePubKeyWithoutL1Signature,
    ],
    &["-1", "0", "10", "300", "null"],
  );
  check_int_enum(
    &[MarketOutcome::None, MarketOutcome::No, MarketOutcome::Yes],
    &["-1", "3", "9999999999999", "-9999999999999", "null"],
  );
  check_int_enum(
    &[SettlementType::Discrete, SettlementType::Continuous],
    &["-1", "2", "9999999999999", "-9999999999999", "null"],
  );
  check_int_enum(
    &[RfqDirection::Hidden, RfqDirection::Sell, RfqDirection::Buy],
    &["-2", "2", "-99999", "99999", "null"],
  );
}

#[test]
fn all_subscriptions_channel_names_and_auth() {
  let m = MarketId::new(7);
  let acc = AccountIndex::new(42);
  let candle = CandleSubscription::new(m, CandleResolution::OneHour);
  let am = AccountMarketSubscription::new(m, acc);
  let ud = UpDownCandleSubscription::new("btc", "15m", "30s");

  let cases: &[(Subscription, &str, &str, bool)] = &[
    (
      Subscription::OrderBook(m),
      "order_book/7",
      "order_book:7",
      false,
    ),
    (Subscription::Ticker(m), "ticker/7", "ticker:7", false),
    (
      Subscription::MarketStats(m),
      "market_stats/7",
      "market_stats:7",
      false,
    ),
    (
      Subscription::AllMarketStats,
      "market_stats/all",
      "market_stats:all",
      false,
    ),
    (
      Subscription::MarketStatsBatch,
      "market_stats",
      "market_stats",
      false,
    ),
    (
      Subscription::SpotMarketStats(m),
      "spot_market_stats/7",
      "spot_market_stats:7",
      false,
    ),
    (
      Subscription::AllSpotMarketStats,
      "spot_market_stats/all",
      "spot_market_stats:all",
      false,
    ),
    (
      Subscription::SpotMarketStatsBatch,
      "spot_market_stats",
      "spot_market_stats",
      false,
    ),
    (
      Subscription::BoMarketStats(m),
      "bo_market_stats/7",
      "bo_market_stats:7",
      false,
    ),
    (
      Subscription::AllBoMarketStats,
      "bo_market_stats/all",
      "bo_market_stats:all",
      false,
    ),
    (
      Subscription::BoMarketStatsBatch,
      "bo_market_stats",
      "bo_market_stats",
      false,
    ),
    (Subscription::Trade(m), "trade/7", "trade:7", false),
    (Subscription::AllTrades, "trade/all", "trade:all", false),
    (
      Subscription::Candle(candle),
      "candle/7/1h",
      "candle:7:1h",
      false,
    ),
    (
      Subscription::MarkPriceCandle(candle),
      "mark_price_candle/7/1h",
      "mark_price_candle:7:1h",
      false,
    ),
    (
      Subscription::UpDownCandle(ud),
      "up_down_candle/btc/15m/30s",
      "up_down_candle:btc:15m:30s",
      false,
    ),
    (Subscription::Height, "height", "height", false),
    (
      Subscription::PoolData(acc),
      "pool_data/42",
      "pool_data:42",
      false,
    ),
    (
      Subscription::PoolInfo(acc),
      "pool_info/42",
      "pool_info:42",
      false,
    ),
    (
      Subscription::AccountAll(acc),
      "account_all/42",
      "account_all:42",
      false,
    ),
    (
      Subscription::AccountMarket(am),
      "account_market/7/42",
      "account_market:7:42",
      true,
    ),
    (
      Subscription::UserStats(acc),
      "user_stats/42",
      "user_stats:42",
      false,
    ),
    (
      Subscription::AccountTx(acc),
      "account_tx/42",
      "account_tx:42",
      true,
    ),
    (
      Subscription::AccountAllOrders(acc),
      "account_all_orders/42",
      "account_all_orders:42",
      true,
    ),
    (
      Subscription::AccountOrders(am),
      "account_orders/7/42",
      "account_orders:7",
      true,
    ),
    (
      Subscription::AccountAllTrades(acc),
      "account_all_trades/42",
      "account_all_trades:42",
      false,
    ),
    (
      Subscription::AccountAllPositions(acc),
      "account_all_positions/42",
      "account_all_positions:42",
      false,
    ),
    (
      Subscription::AccountAllAssets(acc),
      "account_all_assets/42",
      "account_all_assets:42",
      true,
    ),
    (
      Subscription::AccountSpotAvgEntryPrices(acc),
      "account_spot_avg_entry_prices/42",
      "account_spot_avg_entry_prices:42",
      true,
    ),
    (
      Subscription::Notification(acc),
      "notification/42",
      "notification:42",
      true,
    ),
    (Subscription::Rfq, "rfq", "rfq", true),
    (
      Subscription::LivePoints(acc),
      "live_points/42",
      "live_points:42",
      true,
    ),
  ];

  for (sub, chan, resp, needs_auth) in cases {
    assert_eq!(sub.channel_name(), *chan);
    assert_eq!(sub.response_channel(), *resp);
    assert_eq!(sub.requires_auth(), *needs_auth);
  }

  for req in [WsRequest::Ping, WsRequest::Pong] {
    let raw = serde_json::to_string(&req).unwrap();
    let back: WsRequest = serde_json::from_str(&raw).unwrap();
    assert_eq!(back, req);
  }
}

#[test]
fn all_trades_reads_the_documented_messages() {
  let trades_json = r#"[
      {
        "trade_id": 16164557907,
        "trade_id_str": "16164557907",
        "tx_hash": "019f2b9c9cc609196316a569541e135a739728e0837fcfb05c913534e305e503c01d5dcfeabeaf81",
        "type": "trade",
        "market_id": 0,
        "size": "0.1336",
        "price": "2181.83",
        "usd_amount": "291.492488",
        "ask_id": 281476612587355,
        "ask_id_str": "281476612587355",
        "bid_id": 562948334068259,
        "bid_id_str": "562948334068259",
        "ask_client_id": 363283,
        "ask_client_id_str": "363283",
        "bid_client_id": 23004521241,
        "bid_client_id_str": "23004521241",
        "ask_account_id": 57890,
        "bid_account_id": 317068,
        "is_maker_ask": false,
        "block_height": 198321831,
        "timestamp": 1773854156654,
        "taker_fee": 196,
        "maker_fee": 28,
        "transaction_time": 1773854156686065
      },
      {
        "trade_id": 16164557908,
        "trade_id_str": "16164557908",
        "tx_hash": "029f2b9c9cc609196316a569541e135a739728e0837fcfb05c913534e305e503c01d5dcfeabeaf82",
        "type": "trade",
        "market_id": 1,
        "size": "0.0250",
        "price": "84210.50",
        "usd_amount": "2105.2625",
        "ask_id": 281476612587400,
        "ask_id_str": "281476612587400",
        "bid_id": 562948334068300,
        "bid_id_str": "562948334068300",
        "ask_client_id": 363284,
        "ask_client_id_str": "363284",
        "bid_client_id": 23004521242,
        "bid_client_id_str": "23004521242",
        "ask_account_id": 57891,
        "bid_account_id": 317069,
        "is_maker_ask": true,
        "block_height": 198321832,
        "timestamp": 1773854156900,
        "taker_fee": 196,
        "maker_fee": 28,
        "transaction_time": 1773854156901234
      }
    ]"#;

  // Snapshot and update without `liquidation_trades` and without `nonce`.
  let subscribed_raw =
    format!(r#"{{"type":"subscribed/trade","channel":"trade:all","trades":{trades_json}}}"#);
  let subscribed: WsMessage = decode(&subscribed_raw);
  assert_eq!(subscribed.message_type(), Some("subscribed/trade"));
  let snap = subscribed.unwrap_subscribed_trade();
  assert_eq!(snap.channel(), "trade:all");
  assert_eq!(snap.nonce(), None);
  assert!(snap.liquidation_trades().is_empty());
  assert_eq!(snap.trades().len(), 2);
  assert_eq!(snap.trades()[0].market_id(), MarketId::new(0));
  assert_eq!(snap.trades()[1].market_id(), MarketId::new(1));
  assert_eq!(snap.trades()[0].trade_id(), TradeId::new(16_164_557_907));
  assert_eq!(snap.trades()[1].trade_id(), TradeId::new(16_164_557_908));

  let update_raw =
    format!(r#"{{"type":"update/trade","channel":"trade:all","trades":{trades_json}}}"#);
  let update: WsMessage = decode(&update_raw);
  assert_eq!(update.message_type(), Some("update/trade"));
  let upd = update.unwrap_update_trade();
  assert_eq!(upd.channel(), "trade:all");
  assert_eq!(upd.nonce(), None);
  assert!(upd.liquidation_trades().is_empty());
  assert_eq!(upd.trades().len(), 2);
  assert_eq!(upd.trades()[0].market_id(), MarketId::new(0));
  assert_eq!(upd.trades()[1].market_id(), MarketId::new(1));
}

#[test]
fn all_ws_messages_round_trip_and_message_type() {
  let control_cases: &[(&str, Option<&str>)] = &[
    (
      include_str!("fixtures/ws_connected.json"),
      Some("connected"),
    ),
    (r#"{"type":"authenticated"}"#, Some("authenticated")),
    (r#"{"type":"ping"}"#, Some("ping")),
    (include_str!("fixtures/ws_pong.json"), Some("pong")),
    (
      r#"{"type":"shutdown","close_in_ms":5000}"#,
      Some("shutdown"),
    ),
    (
      r#"{"type":"unsubscribed","channel":"order_book:0"}"#,
      Some("unsubscribed"),
    ),
    (
      r#"{"type":"jsonapi/sendtx","id":"tx1","code":200,"tx_hash":"0xaa"}"#,
      Some("jsonapi/sendtx"),
    ),
    (
      r#"{"type":"jsonapi/sendtxbatch","id":"b1","code":200,"tx_hash":["0xaa"]}"#,
      Some("jsonapi/sendtxbatch"),
    ),
    (include_str!("fixtures/ws_error.json"), None),
  ];

  for (raw, expected_type) in control_cases {
    let msg: WsMessage = decode(raw);
    assert_eq!(msg.message_type(), *expected_type);
    let encoded = serde_json::to_string(&msg).unwrap();
    let back: WsMessage = decode(&encoded);
    assert_eq!(back, msg);
  }

  let channel_pairs: &[(&str, &str)] = &[
    (
      include_str!("fixtures/ws_subscribed_order_book.json"),
      "order_book",
    ),
    (include_str!("fixtures/ws_subscribed_ticker.json"), "ticker"),
    (
      include_str!("fixtures/ws_subscribed_market_stats_single.json"),
      "market_stats",
    ),
    (
      include_str!("fixtures/ws_subscribed_spot_market_stats_single.json"),
      "spot_market_stats",
    ),
    (include_str!("fixtures/ws_subscribed_trade.json"), "trade"),
    (include_str!("fixtures/ws_subscribed_candle.json"), "candle"),
    (
      include_str!("fixtures/ws_subscribed_mark_price_candle.json"),
      "mark_price_candle",
    ),
    (include_str!("fixtures/ws_subscribed_height.json"), "height"),
    (
      include_str!("fixtures/ws_subscribed_account_all.json"),
      "account_all",
    ),
    (
      r#"{"type":"subscribed/account_market","account":42,"channel":"account_market:0:42"}"#,
      "account_market",
    ),
    (
      include_str!("fixtures/ws_subscribed_user_stats.json"),
      "user_stats",
    ),
    (
      r#"{"type":"subscribed/account_tx","channel":"account_tx:42","txs":[]}"#,
      "account_tx",
    ),
    (
      r#"{"type":"subscribed/account_all_orders","channel":"account_all_orders:42","orders":{}}"#,
      "account_all_orders",
    ),
    (
      r#"{"type":"subscribed/account_orders","account":42,"channel":"account_orders:0","nonce":1,"orders":{}}"#,
      "account_orders",
    ),
    (
      include_str!("fixtures/ws_subscribed_account_all_trades.json"),
      "account_all_trades",
    ),
    (
      include_str!("fixtures/ws_subscribed_account_all_positions.json"),
      "account_all_positions",
    ),
    (
      r#"{"type":"subscribed/account_all_assets","assets":{},"channel":"account_all_assets:42","timestamp":1796600000000}"#,
      "account_all_assets",
    ),
    (
      r#"{"type":"subscribed/account_spot_avg_entry_prices","avg_entry_prices":{},"channel":"account_spot_avg_entry_prices:42","timestamp":1796600000000}"#,
      "account_spot_avg_entry_prices",
    ),
    (
      r#"{"type":"subscribed/pool_data","channel":"pool_data:42","account":42}"#,
      "pool_data",
    ),
    (
      include_str!("fixtures/ws_subscribed_pool_info.json"),
      "pool_info",
    ),
    (
      r#"{"type":"subscribed/notification","channel":"notification:42","notifs":[]}"#,
      "notification",
    ),
    (
      r#"{"type":"subscribed/live_points","channel":"live_points:42","total_live_points":42.5}"#,
      "live_points",
    ),
  ];

  for (sub_raw, suffix) in channel_pairs {
    let expected_sub = format!("subscribed/{suffix}");
    let sub_msg: WsMessage = decode(sub_raw);
    assert_eq!(sub_msg.message_type(), Some(expected_sub.as_str()));
    let sub_enc = serde_json::to_string(&sub_msg).unwrap();
    let sub_back: WsMessage = decode(&sub_enc);
    assert_eq!(sub_back, sub_msg);

    let upd_raw = sub_raw.replacen("\"subscribed/", "\"update/", 1);
    let expected_upd = format!("update/{suffix}");
    let upd_msg: WsMessage = decode(&upd_raw);
    assert_eq!(upd_msg.message_type(), Some(expected_upd.as_str()));
    let upd_enc = serde_json::to_string(&upd_msg).unwrap();
    let upd_back: WsMessage = decode(&upd_enc);
    assert_eq!(upd_back, upd_msg);
  }
}

#[test]
fn utils_serde_helpers_and_tx_explorer_coverage() {
  // empty_str_decimal via Account (Some, "", null, serialize round-trip, and errors)
  let base_acc = r#"{"code":0,"account_type":0,"account_trading_mode":0,"index":1,"l1_address":"0x3b4d794a66304f130a4db8f2551b0070dfcf5ca7","cancel_all_time":0,"total_order_count":0,"total_isolated_order_count":0,"pending_order_count":0,"available_balance":"__VAL__","status":1,"collateral":"0","transaction_time":0}"#;
  let acc_some: Account = decode(&base_acc.replace("__VAL__", "123.45"));
  assert_eq!(
    acc_some.available_balance(),
    Some(Decimal::from_str("123.45").unwrap())
  );
  let acc_some_json = serde_json::to_string(&acc_some).unwrap();
  assert_eq!(decode::<Account>(&acc_some_json), acc_some);

  let acc_empty: Account = decode(&base_acc.replace("__VAL__", ""));
  assert_eq!(acc_empty.available_balance(), None);
  let acc_empty_json = serde_json::to_string(&acc_empty).unwrap();
  assert_eq!(decode::<Account>(&acc_empty_json), acc_empty);

  let acc_null: Account = decode(&base_acc.replace("\"__VAL__\"", "null"));
  assert_eq!(acc_null.available_balance(), None);
  assert!(serde_json::from_str::<Account>(&base_acc.replace("__VAL__", "not-a-num")).is_err());
  assert!(serde_json::from_str::<Account>(&base_acc.replace("\"__VAL__\"", "123")).is_err());

  // str_i64 via OrderBook (serialize, string/i64/u64 deserialize, and errors)
  let books: OrderBooks = decode(include_str!("fixtures/order_books.json"));
  let ob = &books.order_books()[0];
  let ob_json = serde_json::to_string(ob).unwrap();
  assert_eq!(decode::<OrderBook>(&ob_json), *ob);
  let ob_num_json = ob_json.replace(
    &format!("\"created_at\":\"{}\"", ob.created_at()),
    &format!("\"created_at\":{}", ob.created_at()),
  );
  assert_eq!(
    decode::<OrderBook>(&ob_num_json).created_at(),
    ob.created_at()
  );
  let ob_neg_json = ob_json.replace(
    &format!("\"created_at\":\"{}\"", ob.created_at()),
    "\"created_at\":-5",
  );
  assert_eq!(decode::<OrderBook>(&ob_neg_json).created_at(), -5);
  let ob_overflow_json = ob_json.replace(
    &format!("\"created_at\":\"{}\"", ob.created_at()),
    "\"created_at\":18446744073709551615",
  );
  assert!(serde_json::from_str::<OrderBook>(&ob_overflow_json).is_err());
  let ob_bad_type = ob_json.replace(
    &format!("\"created_at\":\"{}\"", ob.created_at()),
    "\"created_at\":true",
  );
  assert!(serde_json::from_str::<OrderBook>(&ob_bad_type).is_err());

  // json_object_str rich round-trip: escapes, surrogates, numbers, arrays, nested objects, whitespace
  let rich_info = " \t\r\n{\"s\":\"a\\\"b\\\\c\\/d\\be\\ff\\ng\\rh\\ti\\u0001\\u0041\\uD83D\\uDE00\",\"zero\":0,\"u\":18446744073709551615,\"neg\":-9223372036854775808,\"f1\":1.25,\"f2\":1.25e+1,\"f3\":-2.5E-1,\"t\":true,\"f\":false,\"n\":null,\"arr\":[],\"arr2\":[1,\"x\",null,{\"k\":true}],\"obj\":{}} \n";
  let rich_req = WsRequest::SendTx(WsSendTxData::new(TxType::L2CancelAllOrders, rich_info));
  let rich_wire = serde_json::to_string(&rich_req).unwrap();
  let rich_back: WsRequest = decode(&rich_wire);
  let rich_wire2 = serde_json::to_string(&rich_back).unwrap();
  assert_eq!(rich_wire, rich_wire2);

  // json_object_str serialize error paths
  let deep = format!("{}1{}", "{\"a\":".repeat(66), "}".repeat(66));
  let bad_tx_infos: &[&str] = &[
    "",
    "[]",
    "{} trailing",
    deep.as_str(),
    "{1:2}",
    r#"{"a":?}"#,
    r#"{"a":tru}"#,
    r#"{"a":fals}"#,
    r#"{"a":nul}"#,
    r#"{"a" 1}"#,
    r#"{"a":1 "b":2}"#,
    r#"{"a":[1 2]}"#,
    r#"{"a":"unterminated"#,
    "{\"a\":\"\\",
    r#"{"a":"\x"}"#,
    "{\"a\":\"\x01\"}",
    r#"{"a":"\u12"}"#,
    r#"{"a":"\uZZZZ"}"#,
    r#"{"a":"\uD83D"}"#,
    r#"{"a":"\uD83Dabc"}"#,
    r#"{"a":"\uD83D\u0041"}"#,
    r#"{"a":"\uDC00"}"#,
    r#"{"a":-a}"#,
    r#"{"a":1.}"#,
    r#"{"a":1e+}"#,
    r#"{"a":1e400}"#,
  ];
  for bad in bad_tx_infos {
    let req = WsRequest::SendTx(WsSendTxData::new(TxType::L2CancelAllOrders, *bad));
    assert!(
      serde_json::to_string(&req).is_err(),
      "expected json_object_str error for {bad:?}"
    );
  }

  // json_object_str deserialize error paths (non-object & max depth)
  assert!(serde_json::from_str::<WsSendTxData>(r#"{"tx_type":16,"tx_info":[1,2]}"#).is_err());
  let deep_de = format!(r#"{{"tx_type":16,"tx_info":{deep}}}"#);
  assert!(serde_json::from_str::<WsSendTxData>(&deep_de).is_err());

  // L2TxAttributes + CreateOrderTxInfo + ExplorerTradePubData helpers
  let mut attrs = L2TxAttributes::new();
  assert!(attrs.is_empty());
  assert_eq!(attrs.insert(L2TxAttributeType::OrderVersion, 3), None);
  assert_eq!(attrs.as_raw().get(&8), Some(&3));

  let ask_create: CreateOrderTxInfo = decode(
    r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"ClientOrderIndex":1001,"BaseAmount":10000,"Price":149050,"IsAsk":1,"Type":0,"TimeInForce":1,"ReduceOnly":1,"TriggerPrice":0,"OrderExpiry":1796700000000,"ExpiredAt":1796625000000,"Nonce":7,"Sig":"AAAA"}"#,
  );
  assert!(ask_create.is_ask());
  assert!(ask_create.reduce_only());

  let log: ExplorerLog<ExplorerTradePubDataEnvelope> =
    decode(include_str!("fixtures/explorer_log_by_hash.json"));
  let _ = log.pubdata().trade_pubdata().is_taker_ask();
}

#[test]
fn signed_tx_bodies_accept_null_attributes_and_sig() {
  fn assert_body<T>(
    base_fields: &str,
    attributes: impl Fn(&T) -> &L2TxAttributes,
    sig: impl Fn(&T) -> &str,
  ) where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + core::fmt::Debug,
  {
    let missing_attrs: T = decode(&format!("{{{base_fields},\"Sig\":\"AAAA\"}}"));
    let null_attrs: T = decode(&format!(
      "{{{base_fields},\"Sig\":\"AAAA\",\"L2TxAttributes\":null}}"
    ));
    let empty_attrs: T = decode(&format!(
      "{{{base_fields},\"Sig\":\"AAAA\",\"L2TxAttributes\":{{}}}}"
    ));
    assert!(attributes(&missing_attrs).is_empty());
    assert_eq!(null_attrs, missing_attrs);
    assert_eq!(empty_attrs, missing_attrs);

    // Serialization does not emit `L2TxAttributes` when empty.
    let encoded_empty = serde_json::to_string(&null_attrs).unwrap();
    assert!(!encoded_empty.contains("L2TxAttributes"));
    assert_eq!(decode::<T>(&encoded_empty), missing_attrs);

    let one_attr: T = decode(&format!(
      "{{{base_fields},\"Sig\":\"AAAA\",\"L2TxAttributes\":{{\"4\":1}}}}"
    ));
    assert_eq!(attributes(&one_attr).len(), 1);
    assert_eq!(
      attributes(&one_attr).get(L2TxAttributeType::SkipTxNonce),
      Some(1)
    );
    let encoded_one = serde_json::to_string(&one_attr).unwrap();
    assert!(encoded_one.contains("\"L2TxAttributes\":{\"4\":1}"));
    assert_eq!(decode::<T>(&encoded_one), one_attr);

    // Non-map / non-null `L2TxAttributes` values must still fail.
    assert!(
      serde_json::from_str::<T>(&format!(
        "{{{base_fields},\"Sig\":\"AAAA\",\"L2TxAttributes\":123}}"
      ))
      .is_err()
    );
    assert!(
      serde_json::from_str::<T>(&format!(
        "{{{base_fields},\"Sig\":\"AAAA\",\"L2TxAttributes\":[]}}"
      ))
      .is_err()
    );

    // `Sig` accepts missing key, `null`, `""`, and base64 string; empty serializes as `""`.
    let missing_sig: T = decode(&format!("{{{base_fields},\"L2TxAttributes\":null}}"));
    let null_sig: T = decode(&format!(
      "{{{base_fields},\"Sig\":null,\"L2TxAttributes\":null}}"
    ));
    let empty_sig: T = decode(&format!(
      "{{{base_fields},\"Sig\":\"\",\"L2TxAttributes\":null}}"
    ));
    assert_eq!(sig(&missing_sig), "");
    assert_eq!(null_sig, missing_sig);
    assert_eq!(empty_sig, missing_sig);
    assert_eq!(sig(&null_attrs), "AAAA");

    let encoded_null_sig = serde_json::to_string(&null_sig).unwrap();
    assert!(encoded_null_sig.contains("\"Sig\":\"\""));
    assert_eq!(decode::<T>(&encoded_null_sig), missing_sig);

    assert!(
      serde_json::from_str::<T>(&format!(
        "{{{base_fields},\"Sig\":123,\"L2TxAttributes\":null}}"
      ))
      .is_err()
    );

    #[cfg(feature = "strict-serde")]
    assert!(
      serde_json::from_str::<T>(&format!(
        "{{{base_fields},\"Sig\":null,\"L2TxAttributes\":null,\"Unexpected\":1}}"
      ))
      .is_err()
    );

    #[cfg(not(feature = "strict-serde"))]
    {
      let tolerated: T = decode(&format!(
        "{{{base_fields},\"Sig\":null,\"L2TxAttributes\":null,\"Unexpected\":1}}"
      ));
      assert_eq!(tolerated, null_sig);
    }
  }

  // Standalone `L2TxAttributes` deserialization accepts `null`, `{}`, and populated maps.
  assert!(decode::<L2TxAttributes>("null").is_empty());
  assert!(decode::<L2TxAttributes>("{}").is_empty());
  assert_eq!(
    decode::<L2TxAttributes>(r#"{"4":1}"#).get(L2TxAttributeType::SkipTxNonce),
    Some(1)
  );
  assert!(serde_json::from_str::<L2TxAttributes>("[]").is_err());
  assert!(serde_json::from_str::<L2TxAttributes>(r#""bad""#).is_err());

  assert_body::<CreateOrderTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"ClientOrderIndex":1001,"BaseAmount":10000,"Price":149050,"IsAsk":0,"Type":0,"TimeInForce":1,"ReduceOnly":0,"TriggerPrice":0,"OrderExpiry":1796700000000,"ExpiredAt":1796625000000,"Nonce":7"#,
    CreateOrderTxInfo::attributes,
    CreateOrderTxInfo::sig,
  );
  assert_body::<CancelOrderTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"Index":1001,"ExpiredAt":1796625000000,"Nonce":8"#,
    CancelOrderTxInfo::attributes,
    CancelOrderTxInfo::sig,
  );
  assert_body::<CancelAllOrdersTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"TimeInForce":0,"Time":0,"ExpiredAt":1796625000000,"Nonce":9"#,
    CancelAllOrdersTxInfo::attributes,
    CancelAllOrdersTxInfo::sig,
  );
  assert_body::<ModifyOrderTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"Index":1001,"BaseAmount":20000,"Price":149100,"TriggerPrice":0,"ExpiredAt":1796625000000,"Nonce":10"#,
    ModifyOrderTxInfo::attributes,
    ModifyOrderTxInfo::sig,
  );
  assert_body::<CreateGroupedOrdersTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"GroupingType":1,"Orders":[{"MarketIndex":0,"ClientOrderIndex":1,"BaseAmount":1000,"Price":149000,"IsAsk":0,"Type":0,"TimeInForce":1,"ReduceOnly":0,"TriggerPrice":0,"OrderExpiry":1796700000000}],"ExpiredAt":1796625000000,"Nonce":11"#,
    CreateGroupedOrdersTxInfo::attributes,
    CreateGroupedOrdersTxInfo::sig,
  );
  assert_body::<UpdateLeverageTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"InitialMarginFraction":500,"MarginMode":1,"ExpiredAt":1796625000000,"Nonce":12"#,
    UpdateLeverageTxInfo::attributes,
    UpdateLeverageTxInfo::sig,
  );
  assert_body::<UpdateMarginTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"USDCAmount":5000000,"Direction":1,"ExpiredAt":1796625000000,"Nonce":13"#,
    UpdateMarginTxInfo::attributes,
    UpdateMarginTxInfo::sig,
  );

  let pk40 = "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40]";
  let pk33 =
    "[2,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32]";
  let memo32 = "[10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41]";
  let sym32 = "[66,84,67,45,85,80,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]";

  assert_body::<ChangePubKeyTxInfo>(
    &format!(
      r#""AccountIndex":42,"ApiKeyIndex":4,"PubKey":{pk40},"L1Sig":"0x01020304","ExpiredAt":1796625000000,"Nonce":14"#
    ),
    ChangePubKeyTxInfo::attributes,
    ChangePubKeyTxInfo::sig,
  );
  assert_body::<CreateSubAccountTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"ExpiredAt":1796625000000,"Nonce":15"#,
    CreateSubAccountTxInfo::attributes,
    CreateSubAccountTxInfo::sig,
  );
  assert_body::<CreatePublicPoolTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"OperatorFee":100000,"InitialTotalShares":1000000,"MinOperatorShareRate":500,"ExpiredAt":1796625000000,"Nonce":16"#,
    CreatePublicPoolTxInfo::attributes,
    CreatePublicPoolTxInfo::sig,
  );
  assert_body::<UpdatePublicPoolTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"PublicPoolIndex":281474976710600,"Status":1,"OperatorFee":50000,"MinOperatorShareRate":250,"ExpiredAt":1796625000000,"Nonce":17"#,
    UpdatePublicPoolTxInfo::attributes,
    UpdatePublicPoolTxInfo::sig,
  );
  assert_body::<TransferTxInfo>(
    &format!(
      r#""FromAccountIndex":42,"ApiKeyIndex":4,"ToAccountIndex":43,"AssetIndex":3,"FromRouteType":0,"ToRouteType":1,"Amount":1500000,"USDCFee":0,"Memo":{memo32},"ExpiredAt":1796625000000,"Nonce":18,"L1Sig":"0x05060708""#
    ),
    TransferTxInfo::attributes,
    TransferTxInfo::sig,
  );
  assert_body::<WithdrawTxInfo>(
    r#""FromAccountIndex":42,"ApiKeyIndex":4,"AssetIndex":3,"RouteType":1,"Amount":2500000,"ExpiredAt":1796625000000,"Nonce":19"#,
    WithdrawTxInfo::attributes,
    WithdrawTxInfo::sig,
  );
  assert_body::<MintSharesTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"PublicPoolIndex":281474976710600,"ShareAmount":5000,"ExpiredAt":1796625000000,"Nonce":20"#,
    MintSharesTxInfo::attributes,
    MintSharesTxInfo::sig,
  );
  assert_body::<BurnSharesTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"PublicPoolIndex":281474976710600,"ShareAmount":2500,"ExpiredAt":1796625000000,"Nonce":21"#,
    BurnSharesTxInfo::attributes,
    BurnSharesTxInfo::sig,
  );
  assert_body::<StakeAssetsTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"StakingPoolIndex":281474976710500,"ShareAmount":10000,"ExpiredAt":1796625000000,"Nonce":22"#,
    StakeAssetsTxInfo::attributes,
    StakeAssetsTxInfo::sig,
  );
  assert_body::<UnstakeAssetsTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"StakingPoolIndex":281474976710500,"ShareAmount":4000,"ExpiredAt":1796625000000,"Nonce":23"#,
    UnstakeAssetsTxInfo::attributes,
    UnstakeAssetsTxInfo::sig,
  );
  assert_body::<UpdateAccountConfigTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"AccountTradingMode":1,"ExpiredAt":1796625000000,"Nonce":24"#,
    UpdateAccountConfigTxInfo::attributes,
    UpdateAccountConfigTxInfo::sig,
  );
  assert_body::<UpdateAccountAssetConfigTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"AssetIndex":1,"AssetMarginMode":1,"ExpiredAt":1796625000000,"Nonce":25"#,
    UpdateAccountAssetConfigTxInfo::attributes,
    UpdateAccountAssetConfigTxInfo::sig,
  );
  assert_body::<ApproveIntegratorTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"IntegratorAccountIndex":99,"MaxPerpsTakerFee":1000,"MaxPerpsMakerFee":500,"MaxSpotTakerFee":2000,"MaxSpotMakerFee":1000,"ApprovalExpiry":1796700000000,"ExpiredAt":1796625000000,"Nonce":26,"L1Sig":"0x090a0b0c""#,
    ApproveIntegratorTxInfo::attributes,
    ApproveIntegratorTxInfo::sig,
  );
  assert_body::<BinaryOptionsOperatorCreateMarketTxInfo>(
    &format!(
      r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":3,"MarketType":2,"BaseAssetId":0,"QuoteAssetId":3,"StartTimestamp":1796600000000,"EndTimestamp":1796700000000,"SizeExtensionMultiplier":1000,"QuoteExtensionMultiplier":1000000,"SettlementCap":1000000,"SettlementType":0,"DefaultPrice":500000,"TakerFee":100,"MakerFee":50,"MinBaseAmount":10,"MinQuoteAmount":1000,"OrderQuoteLimit":50000000,"OpenInterestLimit":100000000,"IsFrozen":0,"Symbol":{sym32},"SizeDecimals":2,"PriceDecimals":6,"ExpiredAt":1796625000000,"Nonce":27"#
    ),
    BinaryOptionsOperatorCreateMarketTxInfo::attributes,
    BinaryOptionsOperatorCreateMarketTxInfo::sig,
  );
  assert_body::<BinaryOptionsOperatorSettleMarketTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":3,"PublicMarketIndex":4096,"SettlementPrice":1000000,"IsRefund":0,"ExpiredAt":1796625000000,"Nonce":28"#,
    BinaryOptionsOperatorSettleMarketTxInfo::attributes,
    BinaryOptionsOperatorSettleMarketTxInfo::sig,
  );
  assert_body::<BinaryOptionsOperatorUpdateMarketTxInfo>(
    r#""AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":3,"PublicMarketIndex":4096,"StartTimestamp":1796600000000,"EndTimestamp":1796800000000,"TakerFee":120,"MakerFee":60,"LiquidationFee":200,"MinBaseAmount":20,"MinQuoteAmount":2000,"OrderQuoteLimit":60000000,"OpenInterestLimit":120000000,"IsFrozen":1,"ExpiredAt":1796625000000,"Nonce":29"#,
    BinaryOptionsOperatorUpdateMarketTxInfo::attributes,
    BinaryOptionsOperatorUpdateMarketTxInfo::sig,
  );
  assert_body::<ChangeEcdsaPubKeyTxInfo>(
    &format!(
      r#""AccountIndex":42,"ApiKeyIndex":4,"PubKey":{pk33},"L1Sig":"0x0d0e0f10","ExpiredAt":1796625000000,"Nonce":30"#
    ),
    ChangeEcdsaPubKeyTxInfo::attributes,
    ChangeEcdsaPubKeyTxInfo::sig,
  );

  // `EnrichedTx::info` keeps the raw JSON string verbatim, and callers can decode it directly.
  let raw_info = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":0,"Index":1001,"ExpiredAt":1796625000000,"Nonce":8,"Sig":null,"L2TxAttributes":null}"#;
  let enriched_json = format!(
    r#"{{"code":200,"hash":"0x1","type":15,"info":{},"event_info":"{{}}","status":2,"transaction_index":0,"l1_address":"0x0","account_index":42,"nonce":8,"expire_at":1796625000000,"block_height":1,"queued_at":1,"executed_at":1,"sequence_index":1,"parent_hash":"","api_key_index":4}}"#,
    serde_json::to_string(raw_info).unwrap()
  );
  let enriched: EnrichedTx = decode(&enriched_json);
  assert_eq!(enriched.info(), raw_info);
  let parsed_info: CancelOrderTxInfo = decode(enriched.info());
  assert_eq!(parsed_info.sig(), "");
  assert!(parsed_info.attributes().is_empty());
}

#[test]
fn additional_signed_tx_bodies_accessors_and_byte_arrays() {
  let expected_pk40: [u8; 40] = core::array::from_fn(|i| (i + 1) as u8);
  let change_pk_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"PubKey":[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40],"L1Sig":"0x01020304","ExpiredAt":1796625000000,"Nonce":14,"Sig":"AAAA"}"#;
  let change_pk: ChangePubKeyTxInfo = decode(change_pk_json);
  assert_eq!(change_pk.account_index(), AccountIndex::new(42));
  assert_eq!(change_pk.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(change_pk.pub_key(), &expected_pk40);
  assert_eq!(change_pk.l1_sig(), "0x01020304");
  assert_eq!(change_pk.expired_at(), 1_796_625_000_000);
  assert_eq!(change_pk.nonce(), Nonce::new(14));
  assert_eq!(change_pk.sig(), "AAAA");
  assert_eq!(serde_json::to_string(&change_pk).unwrap(), change_pk_json);

  // `L1Sig` accepts omitted, `null`, and `""` (server-stripped `EnrichedTx::info`), and rejects non-strings.
  let change_pk_null_l1: ChangePubKeyTxInfo =
    decode(&change_pk_json.replace(r#""L1Sig":"0x01020304""#, r#""L1Sig":null"#));
  let change_pk_no_l1: ChangePubKeyTxInfo =
    decode(&change_pk_json.replace(r#","L1Sig":"0x01020304""#, ""));
  assert_eq!(change_pk_null_l1.l1_sig(), "");
  assert_eq!(change_pk_null_l1, change_pk_no_l1);
  assert!(
    serde_json::from_str::<ChangePubKeyTxInfo>(
      &change_pk_json.replace(r#""L1Sig":"0x01020304""#, r#""L1Sig":123"#)
    )
    .is_err()
  );

  // Fixed `[40]byte` array rejects short, long, out-of-range, string, and null inputs.
  let short_39 = "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39]";
  let long_41 = "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41]";
  let overflow_40 = "[256,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40]";
  for bad_pk in [short_39, long_41, overflow_40, r#""AAAA""#, "null", "{}"] {
    let raw = format!(
      r#"{{"AccountIndex":42,"ApiKeyIndex":4,"PubKey":{bad_pk},"L1Sig":"","ExpiredAt":1796625000000,"Nonce":14,"Sig":"AAAA"}}"#
    );
    assert!(
      serde_json::from_str::<ChangePubKeyTxInfo>(&raw).is_err(),
      "expected [u8; 40] decode error for PubKey={bad_pk}"
    );
  }

  let sub_json =
    r#"{"AccountIndex":42,"ApiKeyIndex":4,"ExpiredAt":1796625000000,"Nonce":15,"Sig":"BBBB"}"#;
  let sub: CreateSubAccountTxInfo = decode(sub_json);
  assert_eq!(sub.account_index(), AccountIndex::new(42));
  assert_eq!(sub.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(sub.expired_at(), 1_796_625_000_000);
  assert_eq!(sub.nonce(), Nonce::new(15));
  assert_eq!(serde_json::to_string(&sub).unwrap(), sub_json);

  let create_pool_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"OperatorFee":100000,"InitialTotalShares":1000000,"MinOperatorShareRate":500,"ExpiredAt":1796625000000,"Nonce":16,"Sig":"CCCC"}"#;
  let create_pool: CreatePublicPoolTxInfo = decode(create_pool_json);
  assert_eq!(create_pool.account_index(), AccountIndex::new(42));
  assert_eq!(create_pool.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(create_pool.operator_fee(), 100_000);
  assert_eq!(create_pool.initial_total_shares(), 1_000_000);
  assert_eq!(create_pool.min_operator_share_rate(), 500);
  assert_eq!(create_pool.expired_at(), 1_796_625_000_000);
  assert_eq!(create_pool.nonce(), Nonce::new(16));
  assert_eq!(
    serde_json::to_string(&create_pool).unwrap(),
    create_pool_json
  );

  let update_pool_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"PublicPoolIndex":281474976710600,"Status":1,"OperatorFee":50000,"MinOperatorShareRate":250,"ExpiredAt":1796625000000,"Nonce":17,"Sig":"DDDD"}"#;
  let update_pool: UpdatePublicPoolTxInfo = decode(update_pool_json);
  assert_eq!(update_pool.account_index(), AccountIndex::new(42));
  assert_eq!(update_pool.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(
    update_pool.public_pool_index(),
    AccountIndex::new(281_474_976_710_600)
  );
  assert_eq!(update_pool.status(), 1);
  assert_eq!(update_pool.operator_fee(), 50_000);
  assert_eq!(update_pool.min_operator_share_rate(), 250);
  assert_eq!(update_pool.expired_at(), 1_796_625_000_000);
  assert_eq!(update_pool.nonce(), Nonce::new(17));
  assert_eq!(
    serde_json::to_string(&update_pool).unwrap(),
    update_pool_json
  );

  let expected_memo: [u8; 32] = core::array::from_fn(|i| (i + 10) as u8);
  let transfer_json = r#"{"FromAccountIndex":42,"ApiKeyIndex":4,"ToAccountIndex":43,"AssetIndex":3,"FromRouteType":0,"ToRouteType":1,"Amount":1500000,"USDCFee":250,"Memo":[10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41],"ExpiredAt":1796625000000,"Nonce":18,"Sig":"EEEE","L1Sig":"0x05060708"}"#;
  let transfer: TransferTxInfo = decode(transfer_json);
  assert_eq!(transfer.from_account_index(), AccountIndex::new(42));
  assert_eq!(transfer.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(transfer.to_account_index(), AccountIndex::new(43));
  assert_eq!(transfer.asset_index(), AssetId::USDC);
  assert_eq!(transfer.from_route_type(), AssetRouteType::Perps);
  assert_eq!(transfer.to_route_type(), AssetRouteType::Spot);
  assert_eq!(transfer.amount(), 1_500_000);
  assert_eq!(transfer.usdc_fee(), 250);
  assert_eq!(transfer.memo(), &expected_memo);
  assert_eq!(transfer.expired_at(), 1_796_625_000_000);
  assert_eq!(transfer.nonce(), Nonce::new(18));
  assert_eq!(transfer.sig(), "EEEE");
  assert_eq!(transfer.l1_sig(), "0x05060708");
  assert_eq!(serde_json::to_string(&transfer).unwrap(), transfer_json);

  let withdraw_json = r#"{"FromAccountIndex":42,"ApiKeyIndex":4,"AssetIndex":3,"RouteType":1,"Amount":1152921504606846975,"ExpiredAt":1796625000000,"Nonce":19,"Sig":"FFFF"}"#;
  let withdraw: WithdrawTxInfo = decode(withdraw_json);
  assert_eq!(withdraw.from_account_index(), AccountIndex::new(42));
  assert_eq!(withdraw.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(withdraw.asset_index(), AssetId::USDC);
  assert_eq!(withdraw.route_type(), AssetRouteType::Spot);
  assert_eq!(withdraw.amount(), (1_u64 << 60) - 1);
  assert_eq!(withdraw.expired_at(), 1_796_625_000_000);
  assert_eq!(withdraw.nonce(), Nonce::new(19));
  assert_eq!(serde_json::to_string(&withdraw).unwrap(), withdraw_json);

  let mint_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"PublicPoolIndex":281474976710600,"ShareAmount":5000,"ExpiredAt":1796625000000,"Nonce":20,"Sig":"GGGG"}"#;
  let mint: MintSharesTxInfo = decode(mint_json);
  assert_eq!(mint.account_index(), AccountIndex::new(42));
  assert_eq!(mint.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(
    mint.public_pool_index(),
    AccountIndex::new(281_474_976_710_600)
  );
  assert_eq!(mint.share_amount(), 5_000);
  assert_eq!(mint.expired_at(), 1_796_625_000_000);
  assert_eq!(mint.nonce(), Nonce::new(20));
  assert_eq!(serde_json::to_string(&mint).unwrap(), mint_json);

  let burn_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"PublicPoolIndex":281474976710600,"ShareAmount":2500,"ExpiredAt":1796625000000,"Nonce":21,"Sig":"HHHH"}"#;
  let burn: BurnSharesTxInfo = decode(burn_json);
  assert_eq!(burn.account_index(), AccountIndex::new(42));
  assert_eq!(burn.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(
    burn.public_pool_index(),
    AccountIndex::new(281_474_976_710_600)
  );
  assert_eq!(burn.share_amount(), 2_500);
  assert_eq!(burn.expired_at(), 1_796_625_000_000);
  assert_eq!(burn.nonce(), Nonce::new(21));
  assert_eq!(serde_json::to_string(&burn).unwrap(), burn_json);

  let stake_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"StakingPoolIndex":281474976710500,"ShareAmount":10000,"ExpiredAt":1796625000000,"Nonce":22,"Sig":"IIII"}"#;
  let stake: StakeAssetsTxInfo = decode(stake_json);
  assert_eq!(stake.account_index(), AccountIndex::new(42));
  assert_eq!(stake.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(
    stake.staking_pool_index(),
    AccountIndex::new(281_474_976_710_500)
  );
  assert_eq!(stake.share_amount(), 10_000);
  assert_eq!(stake.expired_at(), 1_796_625_000_000);
  assert_eq!(stake.nonce(), Nonce::new(22));
  assert_eq!(serde_json::to_string(&stake).unwrap(), stake_json);

  let unstake_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"StakingPoolIndex":281474976710500,"ShareAmount":4000,"ExpiredAt":1796625000000,"Nonce":23,"Sig":"JJJJ"}"#;
  let unstake: UnstakeAssetsTxInfo = decode(unstake_json);
  assert_eq!(unstake.account_index(), AccountIndex::new(42));
  assert_eq!(unstake.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(
    unstake.staking_pool_index(),
    AccountIndex::new(281_474_976_710_500)
  );
  assert_eq!(unstake.share_amount(), 4_000);
  assert_eq!(unstake.expired_at(), 1_796_625_000_000);
  assert_eq!(unstake.nonce(), Nonce::new(23));
  assert_eq!(serde_json::to_string(&unstake).unwrap(), unstake_json);

  let acc_cfg_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"AccountTradingMode":1,"ExpiredAt":1796625000000,"Nonce":24,"Sig":"KKKK"}"#;
  let acc_cfg: UpdateAccountConfigTxInfo = decode(acc_cfg_json);
  assert_eq!(acc_cfg.account_index(), AccountIndex::new(42));
  assert_eq!(acc_cfg.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(acc_cfg.account_trading_mode(), AccountTradingMode::Unified);
  assert_eq!(acc_cfg.expired_at(), 1_796_625_000_000);
  assert_eq!(acc_cfg.nonce(), Nonce::new(24));
  assert_eq!(serde_json::to_string(&acc_cfg).unwrap(), acc_cfg_json);

  let asset_cfg_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"AssetIndex":1,"AssetMarginMode":1,"ExpiredAt":1796625000000,"Nonce":25,"Sig":"LLLL"}"#;
  let asset_cfg: UpdateAccountAssetConfigTxInfo = decode(asset_cfg_json);
  assert_eq!(asset_cfg.account_index(), AccountIndex::new(42));
  assert_eq!(asset_cfg.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(asset_cfg.asset_index(), AssetId::ETH);
  assert_eq!(asset_cfg.asset_margin_mode(), 1);
  assert_eq!(asset_cfg.expired_at(), 1_796_625_000_000);
  assert_eq!(asset_cfg.nonce(), Nonce::new(25));
  assert_eq!(serde_json::to_string(&asset_cfg).unwrap(), asset_cfg_json);

  let approve_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"IntegratorAccountIndex":99,"MaxPerpsTakerFee":1000,"MaxPerpsMakerFee":500,"MaxSpotTakerFee":2000,"MaxSpotMakerFee":1000,"ApprovalExpiry":1796700000000,"ExpiredAt":1796625000000,"Nonce":26,"Sig":"MMMM","L1Sig":"0x090a0b0c"}"#;
  let approve: ApproveIntegratorTxInfo = decode(approve_json);
  assert_eq!(approve.account_index(), AccountIndex::new(42));
  assert_eq!(approve.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(approve.integrator_account_index(), AccountIndex::new(99));
  assert_eq!(approve.max_perps_taker_fee(), 1_000);
  assert_eq!(approve.max_perps_maker_fee(), 500);
  assert_eq!(approve.max_spot_taker_fee(), 2_000);
  assert_eq!(approve.max_spot_maker_fee(), 1_000);
  assert_eq!(approve.approval_expiry(), 1_796_700_000_000);
  assert_eq!(approve.expired_at(), 1_796_625_000_000);
  assert_eq!(approve.nonce(), Nonce::new(26));
  assert_eq!(approve.sig(), "MMMM");
  assert_eq!(approve.l1_sig(), "0x090a0b0c");
  assert_eq!(serde_json::to_string(&approve).unwrap(), approve_json);

  let mut expected_sym = [0_u8; 32];
  expected_sym[..6].copy_from_slice(b"BTC-UP");
  let bo_create_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":3,"MarketType":2,"BaseAssetId":0,"QuoteAssetId":3,"StartTimestamp":1796600000000,"EndTimestamp":1796700000000,"SizeExtensionMultiplier":1000,"QuoteExtensionMultiplier":1000000,"SettlementCap":1000000,"SettlementType":1,"DefaultPrice":500000,"TakerFee":100,"MakerFee":50,"MinBaseAmount":10,"MinQuoteAmount":1000,"OrderQuoteLimit":50000000,"OpenInterestLimit":100000000,"IsFrozen":1,"Symbol":[66,84,67,45,85,80,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"SizeDecimals":2,"PriceDecimals":6,"ExpiredAt":1796625000000,"Nonce":27,"Sig":"NNNN"}"#;
  let bo_create: BinaryOptionsOperatorCreateMarketTxInfo = decode(bo_create_json);
  assert_eq!(bo_create.account_index(), AccountIndex::new(42));
  assert_eq!(bo_create.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(bo_create.market_slot(), 3);
  assert_eq!(bo_create.market_type(), 2);
  assert_eq!(bo_create.base_asset_id(), AssetId::NIL);
  assert_eq!(bo_create.quote_asset_id(), AssetId::USDC);
  assert_eq!(bo_create.start_timestamp(), 1_796_600_000_000);
  assert_eq!(bo_create.end_timestamp(), 1_796_700_000_000);
  assert_eq!(bo_create.size_extension_multiplier(), 1_000);
  assert_eq!(bo_create.quote_extension_multiplier(), 1_000_000);
  assert_eq!(bo_create.settlement_cap(), 1_000_000);
  assert_eq!(bo_create.settlement_type(), SettlementType::Continuous);
  assert_eq!(bo_create.default_price(), 500_000);
  assert_eq!(bo_create.taker_fee(), 100);
  assert_eq!(bo_create.maker_fee(), 50);
  assert_eq!(bo_create.min_base_amount(), 10);
  assert_eq!(bo_create.min_quote_amount(), 1_000);
  assert_eq!(bo_create.order_quote_limit(), 50_000_000);
  assert_eq!(bo_create.open_interest_limit(), 100_000_000);
  assert!(bo_create.is_frozen());
  assert_eq!(bo_create.symbol(), &expected_sym);
  assert_eq!(bo_create.size_decimals(), 2);
  assert_eq!(bo_create.price_decimals(), 6);
  assert_eq!(bo_create.expired_at(), 1_796_625_000_000);
  assert_eq!(bo_create.nonce(), Nonce::new(27));
  assert_eq!(serde_json::to_string(&bo_create).unwrap(), bo_create_json);
  let bo_create_unfrozen: BinaryOptionsOperatorCreateMarketTxInfo =
    decode(&bo_create_json.replace(r#""IsFrozen":1"#, r#""IsFrozen":0"#));
  assert!(!bo_create_unfrozen.is_frozen());

  let bo_settle_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":3,"PublicMarketIndex":4096,"SettlementPrice":1000000,"IsRefund":1,"ExpiredAt":1796625000000,"Nonce":28,"Sig":"OOOO"}"#;
  let bo_settle: BinaryOptionsOperatorSettleMarketTxInfo = decode(bo_settle_json);
  assert_eq!(bo_settle.account_index(), AccountIndex::new(42));
  assert_eq!(bo_settle.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(bo_settle.market_slot(), 3);
  assert_eq!(bo_settle.public_market_index(), MarketId::new(4096));
  assert_eq!(bo_settle.settlement_price(), 1_000_000);
  assert!(bo_settle.is_refund());
  assert_eq!(bo_settle.expired_at(), 1_796_625_000_000);
  assert_eq!(bo_settle.nonce(), Nonce::new(28));
  assert_eq!(serde_json::to_string(&bo_settle).unwrap(), bo_settle_json);
  let bo_settle_no_refund: BinaryOptionsOperatorSettleMarketTxInfo =
    decode(&bo_settle_json.replace(r#""IsRefund":1"#, r#""IsRefund":0"#));
  assert!(!bo_settle_no_refund.is_refund());

  let bo_update_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"MarketIndex":3,"PublicMarketIndex":4096,"StartTimestamp":1796600000000,"EndTimestamp":1796800000000,"TakerFee":120,"MakerFee":60,"LiquidationFee":200,"MinBaseAmount":20,"MinQuoteAmount":2000,"OrderQuoteLimit":60000000,"OpenInterestLimit":120000000,"IsFrozen":0,"ExpiredAt":1796625000000,"Nonce":29,"Sig":"PPPP"}"#;
  let bo_update: BinaryOptionsOperatorUpdateMarketTxInfo = decode(bo_update_json);
  assert_eq!(bo_update.account_index(), AccountIndex::new(42));
  assert_eq!(bo_update.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(bo_update.market_slot(), 3);
  assert_eq!(bo_update.public_market_index(), MarketId::new(4096));
  assert_eq!(bo_update.start_timestamp(), 1_796_600_000_000);
  assert_eq!(bo_update.end_timestamp(), 1_796_800_000_000);
  assert_eq!(bo_update.taker_fee(), 120);
  assert_eq!(bo_update.maker_fee(), 60);
  assert_eq!(bo_update.liquidation_fee(), 200);
  assert_eq!(bo_update.min_base_amount(), 20);
  assert_eq!(bo_update.min_quote_amount(), 2_000);
  assert_eq!(bo_update.order_quote_limit(), 60_000_000);
  assert_eq!(bo_update.open_interest_limit(), 120_000_000);
  assert!(!bo_update.is_frozen());
  assert_eq!(bo_update.expired_at(), 1_796_625_000_000);
  assert_eq!(bo_update.nonce(), Nonce::new(29));
  assert_eq!(serde_json::to_string(&bo_update).unwrap(), bo_update_json);
  let bo_update_frozen: BinaryOptionsOperatorUpdateMarketTxInfo =
    decode(&bo_update_json.replace(r#""IsFrozen":0"#, r#""IsFrozen":1"#));
  assert!(bo_update_frozen.is_frozen());

  let mut expected_pk33 = [0_u8; 33];
  expected_pk33[0] = 2;
  for (idx, slot) in expected_pk33[1..].iter_mut().enumerate() {
    *slot = (idx + 1) as u8;
  }
  let change_ecdsa_json = r#"{"AccountIndex":42,"ApiKeyIndex":4,"PubKey":[2,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32],"L1Sig":"0x0d0e0f10","ExpiredAt":1796625000000,"Nonce":30,"Sig":"QQQQ"}"#;
  let change_ecdsa: ChangeEcdsaPubKeyTxInfo = decode(change_ecdsa_json);
  assert_eq!(change_ecdsa.account_index(), AccountIndex::new(42));
  assert_eq!(change_ecdsa.api_key_index(), ApiKeyIndex::new(4));
  assert_eq!(change_ecdsa.pub_key(), &expected_pk33);
  assert_eq!(change_ecdsa.l1_sig(), "0x0d0e0f10");
  assert_eq!(change_ecdsa.expired_at(), 1_796_625_000_000);
  assert_eq!(change_ecdsa.nonce(), Nonce::new(30));
  assert_eq!(change_ecdsa.sig(), "QQQQ");
  assert_eq!(
    serde_json::to_string(&change_ecdsa).unwrap(),
    change_ecdsa_json
  );

  let short_32 =
    "[2,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31]";
  let long_34 =
    "[2,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33]";
  let neg_33 =
    "[-1,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32]";
  for bad_pk in [short_32, long_34, neg_33, r#""QQQQ""#, "null"] {
    let raw = format!(
      r#"{{"AccountIndex":42,"ApiKeyIndex":4,"PubKey":{bad_pk},"L1Sig":"","ExpiredAt":1796625000000,"Nonce":30,"Sig":"QQQQ"}}"#
    );
    assert!(
      serde_json::from_str::<ChangeEcdsaPubKeyTxInfo>(&raw).is_err(),
      "expected [u8; 33] decode error for PubKey={bad_pk}"
    );
  }
}

#[test]
fn account_txs_height_tokens_fastwithdraw_and_faucet_models() {
  // Live testnet capture for `GET /api/v1/currentHeight`.
  let height: CurrentHeight = decode(include_str!("fixtures/current_height.json"));
  assert_eq!(height.code(), ErrorCode::OK);
  assert_eq!(height.message(), None);
  assert_eq!(height.height(), BlockHeight::new(4575));
  assert_eq!(
    decode::<CurrentHeight>(&serde_json::to_string(&height).unwrap()),
    height
  );

  // Documented `GET /api/v1/accountTxs` envelope.
  let account_txs: AccountTxs = decode(include_str!("fixtures/documented_account_txs.json"));
  assert_eq!(account_txs.code(), ErrorCode::OK);
  assert_eq!(account_txs.message(), None);
  assert_eq!(account_txs.txs().len(), 1);
  assert_eq!(account_txs.txs()[0].account_index(), AccountIndex::new(42));
  assert_eq!(account_txs.txs()[0].tx_type(), TxType::L2CreateOrder);
  assert_eq!(account_txs.txs()[0].sequence_index(), 1001);
  assert_eq!(
    decode::<AccountTxs>(&serde_json::to_string(&account_txs).unwrap()),
    account_txs
  );

  // Documented `GET /api/v1/tokens` envelope + `Debug` redaction of `api_token`.
  let tokens: RespGetApiTokens = decode(include_str!("fixtures/documented_api_tokens.json"));
  assert_eq!(tokens.code(), ErrorCode::OK);
  assert_eq!(tokens.message(), None);
  assert_eq!(tokens.api_tokens().len(), 2);

  let first: &ApiToken = &tokens.api_tokens()[0];
  assert_eq!(first.token_id(), 1);
  assert_eq!(first.api_token(), None);
  assert_eq!(first.name(), "dashboard");
  assert_eq!(first.account_index(), AccountIndex::new(42));
  assert_eq!(first.expiry(), 1_800_000_000);
  assert!(!first.sub_account_access());
  assert!(!first.revoked());
  assert_eq!(first.scopes(), "read.*");

  let second: &ApiToken = &tokens.api_tokens()[1];
  let list_secret = "ro:42:all:1800000000:0000000000000000";
  assert_eq!(second.token_id(), 2);
  assert_eq!(second.api_token(), Some(list_secret));
  assert!(second.sub_account_access());

  let tokens_dbg = format!("{tokens:?}");
  let tokens_pretty_dbg = format!("{tokens:#?}");
  let second_dbg = format!("{second:?}");
  assert!(!tokens_dbg.contains(list_secret));
  assert!(!tokens_pretty_dbg.contains(list_secret));
  assert!(!second_dbg.contains(list_secret));
  assert!(tokens_dbg.contains("[REDACTED]"));
  assert!(second_dbg.contains("[REDACTED]"));
  assert_eq!(
    decode::<RespGetApiTokens>(&serde_json::to_string(&tokens).unwrap()),
    tokens
  );

  // Documented `POST /api/v1/tokens/create` envelope + `Debug` redaction of `api_token`.
  let created: RespPostApiToken = decode(include_str!("fixtures/documented_post_api_token.json"));
  let created_secret = "ro:42:single:1800000000:0000000000000000";
  assert_eq!(created.code(), ErrorCode::OK);
  assert_eq!(created.message(), None);
  assert_eq!(created.token_id(), 3);
  assert_eq!(created.api_token(), Some(created_secret));
  assert_eq!(created.name(), "bot-reader");
  assert_eq!(created.account_index(), AccountIndex::new(42));
  assert_eq!(created.expiry(), 1_800_000_000);
  assert!(!created.sub_account_access());
  assert!(!created.revoked());
  assert_eq!(created.scopes(), "read.*");

  let created_dbg = format!("{created:?}");
  let created_pretty_dbg = format!("{created:#?}");
  assert!(!created_dbg.contains(created_secret));
  assert!(!created_pretty_dbg.contains(created_secret));
  assert!(created_dbg.contains("[REDACTED]"));
  assert_eq!(
    decode::<RespPostApiToken>(&serde_json::to_string(&created).unwrap()),
    created
  );

  // Documented `POST /api/v1/tokens/revoke` envelope.
  let revoked: RespRevokeApiToken =
    decode(include_str!("fixtures/documented_revoke_api_token.json"));
  assert_eq!(revoked.code(), ErrorCode::OK);
  assert_eq!(revoked.message(), None);
  assert_eq!(revoked.token_id(), 3);
  assert!(revoked.revoked());
  assert_eq!(
    decode::<RespRevokeApiToken>(&serde_json::to_string(&revoked).unwrap()),
    revoked
  );

  // Documented `POST /api/v1/fastwithdraw` envelope with and without `predicted_execution_time_ms`.
  let fast_with_time: RespFastWithdraw =
    decode(include_str!("fixtures/documented_fastwithdraw.json"));
  assert_eq!(fast_with_time.code(), ErrorCode::OK);
  assert_eq!(fast_with_time.message(), None);
  assert_eq!(
    fast_with_time.tx_hash(),
    "00000000000000000000000000000000000000000000000000000000000000000000000000000002"
  );
  assert_eq!(
    fast_with_time.predicted_execution_time_ms(),
    Some(1_797_646_532_844)
  );
  assert_eq!(
    decode::<RespFastWithdraw>(&serde_json::to_string(&fast_with_time).unwrap()),
    fast_with_time
  );

  let fast_without_time: RespFastWithdraw =
    decode(r#"{"code":200,"message":"accepted","tx_hash":"0xabc"}"#);
  assert_eq!(fast_without_time.code(), ErrorCode::OK);
  assert_eq!(fast_without_time.message(), Some("accepted"));
  assert_eq!(fast_without_time.tx_hash(), "0xabc");
  assert_eq!(fast_without_time.predicted_execution_time_ms(), None);
  assert_eq!(
    decode::<RespFastWithdraw>(&serde_json::to_string(&fast_without_time).unwrap()),
    fast_without_time
  );

  // Documented `GET /api/v1/faucet` envelope (`ResultCode`).
  let faucet: ResultCode = decode(include_str!("fixtures/documented_faucet.json"));
  assert_eq!(faucet.code(), ErrorCode::OK);
  assert_eq!(faucet.message(), Some("faucet deposit queued"));
  assert_eq!(
    decode::<ResultCode>(&serde_json::to_string(&faucet).unwrap()),
    faucet
  );

  #[cfg(feature = "strict-serde")]
  {
    assert!(serde_json::from_str::<CurrentHeight>(r#"{"code":200,"height":1,"extra":1}"#).is_err());
    assert!(serde_json::from_str::<AccountTxs>(r#"{"code":200,"txs":[],"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<RespGetApiTokens>(r#"{"code":200,"api_tokens":[],"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<ApiToken>(
        r#"{"token_id":1,"name":"n","account_index":1,"expiry":1,"sub_account_access":false,"revoked":false,"scopes":"read.*","extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespPostApiToken>(
        r#"{"code":200,"token_id":1,"api_token":"ro:1:single:1:00","name":"n","account_index":1,"expiry":1,"sub_account_access":false,"revoked":false,"scopes":"read.*","extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespRevokeApiToken>(
        r#"{"code":200,"token_id":1,"revoked":true,"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespFastWithdraw>(
        r#"{"code":200,"tx_hash":"0x1","predicted_execution_time_ms":1,"extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<ResultCode>(r#"{"code":200,"extra":1}"#).is_err());
  }
}

#[test]
fn pr6_trading_account_and_money_models() {
  // 1. Live testnet capture: `GET /api/v1/accountMetadata`
  let metas: AccountMetadatas = decode(include_str!("fixtures/account_metadata_llp.json"));
  assert_eq!(metas.code(), ErrorCode::OK);
  assert_eq!(metas.message(), None);
  assert_eq!(metas.next_cursor(), None);
  assert_eq!(metas.account_metadatas().len(), 1);
  let meta0 = &metas.account_metadatas()[0];
  assert_eq!(meta0.account_index(), AccountIndex::LLP);
  assert_eq!(meta0.name(), "");
  assert_eq!(meta0.description(), "");
  assert!(meta0.can_invite());
  assert_eq!(meta0.referral_points_percentage(), None);
  assert!(meta0.can_rfq());
  assert!(meta0.can_rfq_market_ids().is_empty());
  assert!(!meta0.agent_enabled());
  assert_eq!(meta0.created_at(), 0);
  assert_eq!(meta0.metadata().unwrap().color(), "");
  assert_eq!(meta0.instance(), None);
  assert_eq!(
    decode::<AccountMetadatas>(&serde_json::to_string(&metas).unwrap()),
    metas
  );

  // Also test populated referral_points_percentage, next_cursor, and instance.
  let metas_full: AccountMetadatas = decode(
    r##"{"code":200,"account_metadatas":[{"account_index":42,"name":"Desk A","description":"Main","can_invite":true,"referral_points_percentage":"10.0","can_rfq":true,"can_rfq_market_ids":["0"],"agent_enabled":true,"created_at":1737098583,"metadata":{"color":"#112233"},"instance":"core"}],"next_cursor":"c2"}"##,
  );
  assert_eq!(metas_full.next_cursor(), Some("c2"));
  assert_eq!(
    metas_full.account_metadatas()[0].referral_points_percentage(),
    Some(Decimal::from_str("10.0").unwrap())
  );
  assert_eq!(metas_full.account_metadatas()[0].instance(), Some("core"));
  assert_eq!(
    decode::<AccountMetadatas>(&serde_json::to_string(&metas_full).unwrap()),
    metas_full
  );

  // 2. Documented `POST /api/v1/buyVolumeQuota` (`credited` and `pending`)
  let bvq: RespBuyVolumeQuota = decode(include_str!("fixtures/documented_buy_volume_quota.json"));
  assert_eq!(bvq.code(), ErrorCode::OK);
  assert_eq!(bvq.quota(), 1_000_000);
  assert_eq!(bvq.volume_quota_remaining(), Some(2_500_000));
  assert_eq!(bvq.status(), VolumeQuotaPurchaseStatus::Credited);
  assert_eq!(
    decode::<RespBuyVolumeQuota>(&serde_json::to_string(&bvq).unwrap()),
    bvq
  );
  let bvq_pending: RespBuyVolumeQuota = decode(
    r#"{"code":200,"tx_hash":"0x03","l1_address":"0x0000000000000000000000000000000000000001","quota":500000,"status":"pending"}"#,
  );
  assert_eq!(bvq_pending.volume_quota_remaining(), None);
  assert_eq!(bvq_pending.status(), VolumeQuotaPurchaseStatus::Pending);

  // 3. Documented `POST /api/v1/changeAccountTier`
  let cat: RespChangeAccountTier =
    decode(include_str!("fixtures/documented_change_account_tier.json"));
  assert_eq!(cat.code(), ErrorCode::OK);
  assert_eq!(cat.message(), Some("tier updated"));
  assert_eq!(
    decode::<RespChangeAccountTier>(&serde_json::to_string(&cat).unwrap()),
    cat
  );

  // 4. Documented `GET /api/v1/l1Metadata`
  let l1_meta: L1Metadata = decode(include_str!("fixtures/documented_l1_metadata.json"));
  assert_eq!(l1_meta.code(), None);
  assert!(l1_meta.can_invite());
  assert_eq!(
    l1_meta.referral_points_percentage(),
    Some(Decimal::from_str("10.0").unwrap())
  );
  assert_eq!(
    l1_meta.referral_program_kickback(),
    Some(Decimal::from_str("5.0").unwrap())
  );
  assert_eq!(l1_meta.referral_program_kickback_history().len(), 1);
  assert_eq!(
    l1_meta.referral_program_kickback_history()[0].date(),
    1_796_600_000
  );
  assert_eq!(
    l1_meta.referral_program_kickback_history()[0].percentage(),
    Decimal::from_str("5.0").unwrap()
  );
  assert!(l1_meta.can_create_guild());
  assert_eq!(
    decode::<L1Metadata>(&serde_json::to_string(&l1_meta).unwrap()),
    l1_meta
  );

  // 5. Documented `GET /api/v1/pnlLeaderboard`
  let lb: PnlLeaderboard = decode(include_str!("fixtures/documented_pnl_leaderboard.json"));
  assert_eq!(lb.code(), ErrorCode::OK);
  assert_eq!(lb.total(), 1);
  assert_eq!(lb.updated_at(), 1_798_171_200);
  assert_eq!(lb.entries().len(), 1);
  let e0 = &lb.entries()[0];
  assert_eq!(e0.rank(), 1);
  assert_eq!(e0.streak(), 4);
  assert_eq!(e0.longest_streak(), 13);
  assert_eq!(e0.biggest_position_asset(), Some("ETH"));
  assert_eq!(e0.global_rank(), Some(1));
  assert_eq!(e0.guild_id(), Some(7));
  assert_eq!(e0.guild_name(), Some("Alpha Guild"));
  assert_eq!(
    decode::<PnlLeaderboard>(&serde_json::to_string(&lb).unwrap()),
    lb
  );

  // 6 & 7 & 8. Maker-only API keys & restrictions
  let mo_get: RespGetMakerOnlyApiKeys = decode(include_str!(
    "fixtures/documented_get_maker_only_api_keys.json"
  ));
  assert_eq!(mo_get.code(), ErrorCode::OK);
  assert_eq!(
    mo_get.api_key_indexes(),
    &[ApiKeyIndex::new(4), ApiKeyIndex::new(5)]
  );
  assert_eq!(mo_get.next_change_at(), None);
  assert_eq!(
    decode::<RespGetMakerOnlyApiKeys>(&serde_json::to_string(&mo_get).unwrap()),
    mo_get
  );

  let mo_get_live: RespGetMakerOnlyApiKeys =
    decode(r#"{"code":200,"api_key_indexes":[],"next_change_at":0}"#);
  assert_eq!(mo_get_live.code(), ErrorCode::OK);
  assert!(mo_get_live.api_key_indexes().is_empty());
  assert_eq!(mo_get_live.next_change_at(), Some(0));
  assert_eq!(
    decode::<RespGetMakerOnlyApiKeys>(&serde_json::to_string(&mo_get_live).unwrap()),
    mo_get_live
  );

  let mo_set: RespSetMakerOnlyApiKeys = decode(include_str!(
    "fixtures/documented_set_maker_only_api_keys.json"
  ));
  assert_eq!(mo_set.code(), ErrorCode::OK);
  assert_eq!(mo_set.message(), Some("ok"));
  assert_eq!(
    decode::<RespSetMakerOnlyApiKeys>(&serde_json::to_string(&mo_set).unwrap()),
    mo_set
  );

  let restr: ResultCode = decode(include_str!(
    "fixtures/documented_set_api_key_restrictions.json"
  ));
  assert_eq!(restr.code(), ErrorCode::OK);
  assert_eq!(restr.message(), Some("restrictions updated"));

  // 9 & 10. Bridge intent address & latest deposit
  let intent: CreateIntentAddressResp = decode(include_str!(
    "fixtures/documented_create_intent_address.json"
  ));
  assert_eq!(intent.code(), ErrorCode::OK);
  assert_eq!(
    format!("{:#x}", intent.intent_address()),
    "0x0000000000000000000000000000000000000002"
  );
  assert_eq!(
    decode::<CreateIntentAddressResp>(&serde_json::to_string(&intent).unwrap()),
    intent
  );

  let dep: Deposit = decode(include_str!("fixtures/documented_deposit_latest.json"));
  assert_eq!(dep.code(), ErrorCode::OK);
  assert_eq!(dep.source(), "Arbitrum One");
  assert_eq!(dep.source_chain_id(), "42161");
  assert_eq!(dep.amount(), Decimal::from_str("250.50").unwrap());
  assert_eq!(dep.status(), BridgeDepositStatus::Completed);
  assert_eq!(dep.step(), BridgeDepositStep::BridgeCompleted);
  assert_eq!(dep.description(), "Bridge completed");
  assert!(!dep.is_external_deposit());
  assert!(dep.is_next_bridge_fast());
  assert_eq!(
    decode::<Deposit>(&serde_json::to_string(&dep).unwrap()),
    dep
  );

  // 11. Live testnet capture: `GET /api/v1/marketPriceCharts` (+ `null` slice fallback)
  let charts: MarketPriceCharts = decode(include_str!("fixtures/market_price_charts.json"));
  assert_eq!(charts.code(), ErrorCode::OK);
  assert_eq!(charts.resolution(), CandleResolution::OneHour);
  assert_eq!(charts.price_charts().len(), 2);
  assert_eq!(charts.price_charts()[0].market_id(), MarketId::new(4095));
  assert_eq!(charts.price_charts()[0].prices().len(), 12);
  assert_eq!(
    decode::<MarketPriceCharts>(&serde_json::to_string(&charts).unwrap()),
    charts
  );
  let null_charts: MarketPriceCharts =
    decode(r#"{"code":200,"resolution":"1h","price_charts":[{"market_id":0,"prices":null}]}"#);
  assert!(null_charts.price_charts()[0].prices().is_empty());
  let null_trades: Trades = decode(r#"{"code":200,"trades":null}"#);
  assert!(null_trades.trades().is_empty());

  // 12. Documented `GET /api/v1/accountOrderFills`
  let fills: OrderFills = decode(include_str!("fixtures/documented_account_order_fills.json"));
  assert_eq!(fills.code(), ErrorCode::OK);
  assert_eq!(fills.next_cursor(), Some("cursor-fills-2"));
  assert_eq!(fills.market_id(), MarketId::new(4096));
  assert_eq!(fills.fills().len(), 2);
  assert_eq!(fills.fills()[0].fill_type(), OrderFillType::Order);
  assert!(fills.fills()[0].is_ask());
  assert_eq!(fills.fills()[1].fill_type(), OrderFillType::Deleverage);
  assert_eq!(
    decode::<OrderFills>(&serde_json::to_string(&fills).unwrap()),
    fills
  );

  // 13. Live testnet capture: `GET /api/v1/aggregatedTrades` (with `closed_size` / `closed_usd_amount`
  //     and documented variant without them)
  let agg: AggregatedTrades = decode(include_str!("fixtures/aggregated_trades.json"));
  assert_eq!(agg.code(), ErrorCode::OK);
  assert!(agg.next_cursor().is_some());
  assert_eq!(agg.trades().len(), 2);
  let t0 = &agg.trades()[0];
  assert_eq!(t0.account_index(), AccountIndex::new(28));
  assert_eq!(t0.market_id(), MarketId::new(4096));
  assert_eq!(t0.market_symbol(), "BTC");
  assert_eq!(t0.market_kind(), MarketKind::Perps);
  assert!(t0.is_ask());
  assert_eq!(t0.trade_type(), TradeType::Trade);
  assert_eq!(t0.role(), TradeRole::Maker);
  assert_eq!(t0.fill_count(), 1);
  assert_eq!(
    t0.closed_size(),
    Some(Decimal::from_str("0.00023").unwrap())
  );
  assert_eq!(
    t0.closed_usd_amount(),
    Some(Decimal::from_str("11.336148").unwrap())
  );
  assert_eq!(t0.pnl(), Some(Decimal::from_str("-0.013549").unwrap()));
  assert_eq!(t0.fee_asset_id(), AssetId::USDC);
  assert_eq!(agg.trades()[1].pnl(), None);
  assert_eq!(
    decode::<AggregatedTrades>(&serde_json::to_string(&agg).unwrap()),
    agg
  );

  let agg_without_closed: AggregatedTrades = decode(
    r#"{"code":200,"trades":[{"account_index":42,"order_id":"1","grouping_id":null,"master_twap_id":null,"market_id":0,"market_symbol":"ETH","market_kind":"perps","is_ask":false,"type":"trade","role":"taker","first_trade_id":"10","last_trade_id":"11","first_timestamp":1793807287488,"last_timestamp":1793808698879,"first_block_height":100,"last_block_height":101,"fill_count":2,"size":"1.0","usd_amount":"1500.0","pnl":null,"average_price":"1500.0","fee":"0.15","integrator_fee":"0.0","fee_asset_id":3,"position_size_before":null,"entry_quote_before":null,"position_sign_changed":null,"initial_margin_fraction_before":500,"allocated_margin_usdc_before":0,"allocated_margin_usdc_after":0}]}"#,
  );
  assert_eq!(agg_without_closed.trades()[0].closed_size(), None);
  assert_eq!(agg_without_closed.trades()[0].closed_usd_amount(), None);
  assert_eq!(agg_without_closed.trades()[0].grouping_id(), None);
  assert_eq!(agg_without_closed.trades()[0].position_sign_changed(), None);

  // 14 & 15 & 16. Export, historical trades export, and setAccountMetadata
  let exp: ExportData = decode(include_str!("fixtures/documented_export.json"));
  assert_eq!(exp.code(), ErrorCode::OK);
  assert_eq!(
    exp.data_url(),
    "https://exports.lighter.example/account-42-trades.csv"
  );
  assert_eq!(
    decode::<ExportData>(&serde_json::to_string(&exp).unwrap()),
    exp
  );

  let hist_exp: HistoricalTradesExportData = decode(include_str!(
    "fixtures/documented_export_historical_trades.json"
  ));
  assert_eq!(hist_exp.code(), ErrorCode::OK);
  assert!(hist_exp.data_url().ends_with(".parquet"));
  assert_eq!(hist_exp.expires_at().as_second(), 1_798_178_400);
  assert_eq!(
    decode::<HistoricalTradesExportData>(&serde_json::to_string(&hist_exp).unwrap()),
    hist_exp
  );

  let set_meta: ResultCode = decode(include_str!(
    "fixtures/documented_set_account_metadata.json"
  ));
  assert_eq!(set_meta.code(), ErrorCode::OK);
  assert_eq!(set_meta.message(), Some("metadata updated"));

  #[cfg(feature = "strict-serde")]
  {
    assert!(
      serde_json::from_str::<AccountMetadatas>(r#"{"code":200,"account_metadatas":[],"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<RespBuyVolumeQuota>(
        r#"{"code":200,"tx_hash":"0x1","l1_address":"0x0000000000000000000000000000000000000001","quota":1,"status":"credited","extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<RespChangeAccountTier>(r#"{"code":200,"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<L1Metadata>(
        r#"{"l1_address":"0x0000000000000000000000000000000000000001","can_invite":false,"referral_points_percentage":"","referral_program_kickback":"","referral_program_kickback_history":[],"can_create_guild":false,"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<PnlLeaderboard>(
        r#"{"code":200,"entries":[],"total":0,"updated_at":1,"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetMakerOnlyApiKeys>(
        r#"{"code":200,"api_key_indexes":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<RespSetMakerOnlyApiKeys>(r#"{"code":200,"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<CreateIntentAddressResp>(
        r#"{"code":200,"intent_address":"0x0000000000000000000000000000000000000002","extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<Deposit>(
        r#"{"code":200,"source":"Base","source_chain_id":"8453","fast_bridge_tx_hash":"","batch_claim_tx_hash":"","cctp_burn_tx_hash":"","amount":"10","intent_address":"0x0000000000000000000000000000000000000002","status":"pending","step":"0","description":"","created_at":1,"updated_at":1,"is_external_deposit":false,"is_next_bridge_fast":false,"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<MarketPriceCharts>(
        r#"{"code":200,"resolution":"1h","price_charts":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<OrderFills>(r#"{"code":200,"market_id":0,"fills":[],"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<AggregatedTrades>(r#"{"code":200,"trades":[],"extra":1}"#).is_err()
    );
    assert!(
      serde_json::from_str::<ExportData>(r#"{"code":200,"data_url":"https://x","extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<HistoricalTradesExportData>(
        r#"{"code":200,"data_url":"https://x","expires_at":"2026-12-25T06:00:00Z","extra":1}"#
      )
      .is_err()
    );
  }
}

#[test]
fn info_fee_credits_notifications_points_and_referral_models() {
  // 1. Live testnet capture: `GET /api/v1/leaseOptions`
  let lease_opts: RespGetLeaseOptions = decode(include_str!("fixtures/lease_options.json"));
  assert_eq!(lease_opts.code(), ErrorCode::OK);
  assert_eq!(lease_opts.message(), None);
  assert_eq!(lease_opts.options().len(), 6);
  assert_eq!(lease_opts.options()[0].duration_days(), 360);
  assert!((lease_opts.options()[1].annual_rate() - 12.5).abs() < 1e-9);
  assert_eq!(
    lease_opts.lit_incentives_account_index(),
    AccountIndex::new(4)
  );
  assert_eq!(
    decode::<RespGetLeaseOptions>(&serde_json::to_string(&lease_opts).unwrap()),
    lease_opts
  );

  // 2. Documented `GET /api/v1/leases`
  let leases: RespGetLeases = decode(include_str!("fixtures/documented_leases.json"));
  assert_eq!(leases.code(), ErrorCode::OK);
  assert_eq!(leases.next_cursor(), Some("cursor-leases-2"));
  assert_eq!(leases.leases().len(), 2);
  assert_eq!(leases.leases()[0].id(), 101);
  assert_eq!(
    leases.leases()[0].master_account_index(),
    AccountIndex::new(42)
  );
  assert_eq!(leases.leases()[0].lease_amount(), 100_000_000_000);
  assert_eq!(leases.leases()[0].fee_amount(), 1_250_000_000);
  assert_eq!(leases.leases()[0].start(), 1_798_000_000_000);
  assert_eq!(leases.leases()[0].end(), 1_800_592_000_000);
  assert_eq!(leases.leases()[0].status(), LeaseStatus::Leased);
  assert_eq!(leases.leases()[0].error(), None);
  assert_eq!(leases.leases()[1].status(), LeaseStatus::Canceled);
  assert_eq!(leases.leases()[1].error(), Some("insufficient balance"));
  assert_eq!(
    decode::<RespGetLeases>(&serde_json::to_string(&leases).unwrap()),
    leases
  );

  // 3. Documented `POST /api/v1/litLease` (`TxHash`)
  let lit_lease: TxHash = decode(include_str!("fixtures/documented_lit_lease.json"));
  assert_eq!(lit_lease.code(), ErrorCode::OK);
  assert!(lit_lease.tx_hash().ends_with("00aa"));
  assert_eq!(
    decode::<TxHash>(&serde_json::to_string(&lit_lease).unwrap()),
    lit_lease
  );

  // 4. Live testnet capture: `GET /api/v1/exchangeMetrics`
  let metrics: RespGetExchangeMetrics = decode(include_str!("fixtures/exchange_metrics.json"));
  assert_eq!(metrics.code(), ErrorCode::OK);
  assert_eq!(metrics.metrics().len(), 1);
  assert_eq!(metrics.metrics()[0].timestamp(), 1_798_070_400);
  assert!(metrics.metrics()[0].data() > 0.0);
  assert_eq!(
    decode::<RespGetExchangeMetrics>(&serde_json::to_string(&metrics).unwrap()),
    metrics
  );

  // 5. Live testnet capture: `GET /api/v1/executeStats` (bare response without `code`)
  let exec_stats: RespGetExecuteStats = decode(include_str!("fixtures/execute_stats.json"));
  assert_eq!(exec_stats.period(), ExecuteStatsPeriod::Day);
  assert_eq!(exec_stats.result().len(), 1);
  assert_eq!(exec_stats.result()[0].timestamp(), 1_798_156_800);
  assert_eq!(exec_stats.result()[0].slippage().len(), 4);
  assert_eq!(
    exec_stats.result()[0].slippage()[0].exchange(),
    "hyperliquid"
  );
  assert_eq!(exec_stats.result()[0].slippage()[0].market(), "BTC");
  assert_eq!(exec_stats.result()[0].slippage()[0].size_usd(), 10_000);
  assert_eq!(exec_stats.result()[0].slippage()[0].data_count(), 60);
  assert!((exec_stats.result()[0].slippage()[0].avg_slippage() - 0.2012).abs() < 1e-9);
  assert_eq!(
    decode::<RespGetExecuteStats>(&serde_json::to_string(&exec_stats).unwrap()),
    exec_stats
  );

  // 6. Live testnet capture: `GET /api/v1/partnerStats` (with `daily_stats` and without)
  let pstats: PartnerStats = decode(include_str!("fixtures/partner_stats.json"));
  assert_eq!(pstats.code(), ErrorCode::OK);
  assert_eq!(
    pstats.total_fees_earned(),
    Decimal::from_str("0.000000").unwrap()
  );
  assert_eq!(
    pstats.total_volume(),
    Decimal::from_str("480990.472548").unwrap()
  );
  assert_eq!(pstats.total_trades(), 1759);
  assert_eq!(pstats.unique_clients(), 31);
  let daily = pstats.daily_stats().expect("daily_stats present for 7d");
  assert_eq!(daily.len(), 2);
  assert_eq!(daily[0].date(), "2026-12-24");
  assert_eq!(daily[0].total_trades(), 1015);
  assert_eq!(
    decode::<PartnerStats>(&serde_json::to_string(&pstats).unwrap()),
    pstats
  );
  let pstats_all_time: PartnerStats = decode(
    r#"{"code":200,"total_fees_earned":"0.000000","total_taker_fees_earned":"0.000000","total_maker_fees_earned":"0.000000","total_volume":"480990.472548","total_taker_volume":"196126.688838","total_maker_volume":"284863.783710","total_trades":1759,"total_taker_trades":864,"total_maker_trades":895,"unique_clients":31}"#,
  );
  assert_eq!(pstats_all_time.daily_stats(), None);

  // 7. Live testnet capture: `GET /api/v2/partnerStats`
  let pstats_v2: PartnerStatsV2 = decode(include_str!("fixtures/partner_stats_v2.json"));
  assert_eq!(pstats_v2.code(), ErrorCode::OK);
  assert_eq!(pstats_v2.total_trades(), 1759);
  assert_eq!(pstats_v2.unique_clients(), 31);
  assert_eq!(pstats_v2.accounts().len(), 2);
  assert_eq!(
    pstats_v2.accounts()[0].account_index(),
    AccountIndex::new(0)
  );
  assert_eq!(pstats_v2.accounts()[0].daily_stats().len(), 2);
  assert_eq!(pstats_v2.accounts()[1].account_index(), AccountIndex::LLP);
  assert!(pstats_v2.accounts()[1].daily_stats().is_empty());
  assert_eq!(
    decode::<PartnerStatsV2>(&serde_json::to_string(&pstats_v2).unwrap()),
    pstats_v2
  );

  // 8. Live mainnet capture: `GET /api/v1/priceOracleInfo` (+ documented `underlying` / omitted `pre_market`)
  let oracle: RespPriceOracleInfo = decode(include_str!("fixtures/price_oracle_info.json"));
  assert_eq!(oracle.code(), ErrorCode::OK);
  assert_eq!(oracle.computed_at_ms(), 1_798_176_230_773);
  assert_eq!(oracle.markets().len(), 2);
  let eth_oracle = &oracle.markets()[0];
  assert_eq!(eth_oracle.symbol(), "ETH");
  assert_eq!(eth_oracle.pre_market(), Some(false));
  assert_eq!(eth_oracle.index().source(), "median");
  assert!(eth_oracle.index().using_median());
  assert!(!eth_oracle.index().using_internal_price());
  assert_eq!(eth_oracle.index().median_sources().len(), 5);
  assert_eq!(
    eth_oracle.index().last_accepted_at_ms(),
    Some(1_798_176_228_174)
  );
  assert_eq!(eth_oracle.index().stale(), Some(false));
  assert_eq!(eth_oracle.index().underlying(), None);
  assert_eq!(oracle.markets()[1].pre_market(), Some(true));
  assert!((oracle.markets()[1].mark().price_cap_bps() - 1000.0).abs() < 1e-9);
  assert_eq!(
    decode::<RespPriceOracleInfo>(&serde_json::to_string(&oracle).unwrap()),
    oracle
  );
  let oracle_doc_shape: RespPriceOracleInfo = decode(
    r#"{"code":200,"computed_at_ms":1798176230773,"markets":[{"symbol":"SPY","index":{"source":"pyth","using_median":false,"using_internal_price":false,"median_sources":[],"price_cap_bps":0,"price_cap_reference_price":0,"underlying":"pyth:SPY"},"mark":{"source":"pyth","using_median":false,"using_internal_price":false,"median_sources":[],"price_cap_bps":0,"price_cap_reference_price":0}}]}"#,
  );
  assert_eq!(oracle_doc_shape.markets()[0].pre_market(), None);
  assert_eq!(
    oracle_doc_shape.markets()[0].index().underlying(),
    Some("pyth:SPY")
  );
  assert_eq!(oracle_doc_shape.markets()[0].index().stale(), None);

  // 9. Live mainnet capture: `GET /api/v1/syntheticSpotInfo`
  let synth: RespSyntheticSpotInfo = decode(include_str!("fixtures/synthetic_spot_info.json"));
  assert_eq!(synth.code(), ErrorCode::OK);
  assert!((synth.bps_per_day() - 1.923_760_799_214_987_2).abs() < 1e-12);
  assert_eq!(synth.expiry_time_ms(), 1_789_761_600_000);
  assert_eq!(synth.spot_close_ms(), 1_789_588_800_000);
  assert_eq!(synth.source(), "pythlazer");
  assert_eq!(synth.symbol(), "EMU6");
  assert_eq!(
    decode::<RespSyntheticSpotInfo>(&serde_json::to_string(&synth).unwrap()),
    synth
  );

  // 10. Live mainnet capture: `GET /api/v1/tokenlist`
  let tokens: TokenList = decode(include_str!("fixtures/token_list.json"));
  assert_eq!(tokens.code(), ErrorCode::OK);
  assert_eq!(tokens.tokens().len(), 3);
  assert_eq!(tokens.tokens()[0].symbol(), "ETH");
  assert_eq!(
    tokens.tokens()[0].logo_extension(),
    Some(TokenLogoExtension::Svg)
  );
  assert_eq!(tokens.tokens()[0].market(), TokenMarketKind::Perps);
  assert_eq!(tokens.tokens()[0].asset_type(), TokenAssetType::Crypto);
  assert_eq!(tokens.tokens()[0].backend_symbol(), None);
  assert_eq!(tokens.tokens()[1].symbol(), "SPY");
  assert_eq!(tokens.tokens()[1].backend_symbol(), Some("rhSPY"));
  assert_eq!(tokens.tokens()[1].market(), TokenMarketKind::Spot);
  assert_eq!(tokens.tokens()[1].asset_type(), TokenAssetType::Rwa);
  assert_eq!(
    tokens.tokens()[2].logo_extension(),
    Some(TokenLogoExtension::Png)
  );
  assert_eq!(
    decode::<TokenList>(&serde_json::to_string(&tokens).unwrap()),
    tokens
  );

  // 11 & 12. Documented `POST /api/v1/notification/ack` & `GET /api/v1/notification/history`
  let ack: ResultCode = decode(include_str!("fixtures/documented_notification_ack.json"));
  assert_eq!(ack.code(), ErrorCode::OK);
  assert_eq!(ack.message(), Some("notification acknowledged"));

  let history: RespGetNotificationHistory<serde_json::Value> = decode(include_str!(
    "fixtures/documented_notification_history.json"
  ));
  assert_eq!(history.code(), ErrorCode::OK);
  assert_eq!(history.next_cursor(), Some("cursor-notif-2"));
  assert_eq!(history.notifications().len(), 2);
  assert_eq!(history.notifications()[0].id(), "notif-1002");
  assert_eq!(
    history.notifications()[0].kind(),
    NotificationKind::PriceAlert
  );
  assert_eq!(
    history.notifications()[0].account_index(),
    AccountIndex::new(42)
  );
  assert!(!history.notifications()[0].ack());
  assert_eq!(history.notifications()[0].content()["symbol"], "ETH");
  assert_eq!(
    history.notifications()[1].kind(),
    NotificationKind::CashFlow
  );
  assert!(history.notifications()[1].ack());
  assert_eq!(
    decode::<RespGetNotificationHistory<serde_json::Value>>(
      &serde_json::to_string(&history).unwrap()
    ),
    history
  );

  // 13 & 14. Live RH capture `GET /api/v1/leaderboard` (bare) & documented `GET /api/v1/livePoints/total`
  let points_lb: Leaderboard = decode(include_str!("fixtures/leaderboard.json"));
  assert_eq!(points_lb.entries().len(), 3);
  assert!(points_lb.entries()[0].l1_address().starts_with("0xa4"));
  assert!(points_lb.entries()[0].l1_address().contains('*'));
  assert_eq!(points_lb.entries()[0].entry(), 1);
  assert_eq!(points_lb.entries()[0].entry_id(), 1);
  assert_eq!(points_lb.entries()[0].metadata(), None);
  assert_eq!(
    decode::<Leaderboard>(&serde_json::to_string(&points_lb).unwrap()),
    points_lb
  );
  let lb_with_meta: Leaderboard = decode(
    r#"{"entries":[{"l1_address":"0x0000000000000000000000000000000000000001","points":10.5,"entry":1,"entryId":99,"metadata":"season-1"}]}"#,
  );
  assert_eq!(lb_with_meta.entries()[0].entry_id(), 99);
  assert_eq!(lb_with_meta.entries()[0].metadata(), Some("season-1"));

  let live_pts: LivePointsTotal =
    decode(include_str!("fixtures/documented_live_points_total.json"));
  assert_eq!(live_pts.code(), ErrorCode::OK);
  assert!((live_pts.total_live_points() - 1234.56).abs() < 1e-9);
  assert_eq!(
    decode::<LivePointsTotal>(&serde_json::to_string(&live_pts).unwrap()),
    live_pts
  );

  // 15..=22. Documented referral responses
  let ref_code: ReferralCode = decode(include_str!("fixtures/documented_referral_code.json"));
  assert_eq!(ref_code.code(), ErrorCode::OK);
  assert_eq!(ref_code.referral_code(), "LIGHTER42");
  assert_eq!(ref_code.code_updated(), None);
  assert_eq!(
    decode::<ReferralCode>(&serde_json::to_string(&ref_code).unwrap()),
    ref_code
  );

  let ref_code_live: ReferralCode =
    decode(r#"{"code":200,"referral_code":"LIGHTER42","code_updated":false}"#);
  assert_eq!(ref_code_live.code(), ErrorCode::OK);
  assert_eq!(ref_code_live.referral_code(), "LIGHTER42");
  assert_eq!(ref_code_live.code_updated(), Some(false));
  assert_eq!(
    decode::<ReferralCode>(&serde_json::to_string(&ref_code_live).unwrap()),
    ref_code_live
  );

  let upd_kb: RespUpdateKickback = decode(include_str!(
    "fixtures/documented_referral_update_kickback.json"
  ));
  assert_eq!(upd_kb.code(), ErrorCode::OK);
  assert!(upd_kb.success());
  assert_eq!(
    decode::<RespUpdateKickback>(&serde_json::to_string(&upd_kb).unwrap()),
    upd_kb
  );

  let ref_pts: ReferralPoints = decode(include_str!("fixtures/documented_referral_points.json"));
  assert_eq!(ref_pts.referrals().len(), 1);
  assert_eq!(
    ref_pts.referrals()[0].reward_point_multiplier(),
    Some(Decimal::from_str("0.10").unwrap())
  );
  assert_eq!(
    ref_pts.reward_point_multiplier(),
    Some(Decimal::from_str("0.10").unwrap())
  );
  assert!((ref_pts.user_total_points() - 1500.0).abs() < 1e-9);
  assert_eq!(
    decode::<ReferralPoints>(&serde_json::to_string(&ref_pts).unwrap()),
    ref_pts
  );
  let ref_pts_empty_mult: ReferralPoints = decode(
    r#"{"referrals":[],"user_total_points":0,"user_last_week_points":0,"user_total_referral_reward_points":0,"user_last_week_referral_reward_points":0,"reward_point_multiplier":""}"#,
  );
  assert_eq!(ref_pts_empty_mult.reward_point_multiplier(), None);

  let ref_stats: ReferralStats = decode(include_str!("fixtures/documented_referral_stats.json"));
  assert_eq!(ref_stats.code(), ErrorCode::OK);
  assert_eq!(ref_stats.stats().len(), 1);
  assert_eq!(ref_stats.stats()[0].start_timestamp(), 1_797_552_000);
  assert_eq!(ref_stats.stats()[0].trade_stats().count(), 120);
  assert_eq!(
    ref_stats.stats()[0].trade_stats().taker_fees_paid(),
    Decimal::from_str("50.25").unwrap()
  );
  assert_eq!(
    decode::<ReferralStats>(&serde_json::to_string(&ref_stats).unwrap()),
    ref_stats
  );

  let upd_ref: RespUpdateReferralCode =
    decode(include_str!("fixtures/documented_referral_update.json"));
  assert_eq!(upd_ref.code(), ErrorCode::OK);
  assert!(upd_ref.success());
  assert_eq!(
    decode::<RespUpdateReferralCode>(&serde_json::to_string(&upd_ref).unwrap()),
    upd_ref
  );

  let use_ref: ResultCode = decode(include_str!("fixtures/documented_referral_use.json"));
  assert_eq!(use_ref.code(), ErrorCode::OK);
  assert_eq!(use_ref.message(), Some("referral code applied"));

  let user_refs: UserReferrals = decode(include_str!("fixtures/documented_user_referrals.json"));
  assert_eq!(user_refs.code(), ErrorCode::OK);
  assert_eq!(user_refs.cursor(), "cursor-ref-2");
  assert_eq!(user_refs.used_code(), "PARTNER1");
  assert!(user_refs.used_code_eligible());
  assert!(user_refs.l1_eligible());
  assert_eq!(user_refs.referrals().len(), 1);
  assert_eq!(user_refs.referrals()[0].tier(), "advanced");
  assert_eq!(user_refs.referrals()[0].live_points(), Some(312.5));
  assert_eq!(user_refs.totals().total_referrals(), 1);
  assert_eq!(user_refs.totals().weekly_points(), Some(48.0));
  assert_eq!(
    decode::<UserReferrals>(&serde_json::to_string(&user_refs).unwrap()),
    user_refs
  );

  // Null-slice fallback checks
  let null_leases: RespGetLeases = decode(r#"{"code":200,"leases":null}"#);
  assert!(null_leases.leases().is_empty());
  let null_metrics: RespGetExchangeMetrics = decode(r#"{"code":200,"metrics":null}"#);
  assert!(null_metrics.metrics().is_empty());
  let null_tokens: TokenList = decode(r#"{"code":200,"tokens":null}"#);
  assert!(null_tokens.tokens().is_empty());
  let null_notifs: RespGetNotificationHistory<serde_json::Value> =
    decode(r#"{"code":200,"notifications":null}"#);
  assert!(null_notifs.notifications().is_empty());
  let null_lb: Leaderboard = decode(r#"{"entries":null}"#);
  assert!(null_lb.entries().is_empty());

  #[cfg(feature = "strict-serde")]
  {
    assert!(
      serde_json::from_str::<RespGetLeaseOptions>(
        r#"{"code":200,"options":[],"lit_incentives_account_index":4,"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetLeases>(r#"{"code":200,"leases":[],"extra":1}"#).is_err()
    );
    assert!(
      serde_json::from_str::<RespGetExchangeMetrics>(r#"{"code":200,"metrics":[],"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetExecuteStats>(r#"{"period":"d","result":[],"extra":1}"#)
        .is_err()
    );
    assert!(serde_json::from_str::<PartnerStats>(r#"{"code":200,"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<PartnerStatsV2>(r#"{"code":200,"accounts":[],"extra":1}"#).is_err()
    );
    assert!(
      serde_json::from_str::<RespPriceOracleInfo>(
        r#"{"code":200,"computed_at_ms":1,"markets":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespSyntheticSpotInfo>(
        r#"{"code":200,"bps_per_day":1.0,"expiry_time_ms":1,"spot_close_ms":1,"source":"s","symbol":"X","extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<TokenList>(r#"{"code":200,"tokens":[],"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<RespGetNotificationHistory<serde_json::Value>>(
        r#"{"code":200,"notifications":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<Leaderboard>(r#"{"entries":[],"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<LivePointsTotal>(r#"{"code":200,"total_live_points":1.0,"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<ReferralCode>(r#"{"code":200,"referral_code":"A","extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<RespUpdateKickback>(r#"{"code":200,"success":true,"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<ReferralPoints>(
        r#"{"referrals":[],"user_total_points":0,"user_last_week_points":0,"user_total_referral_reward_points":0,"user_last_week_referral_reward_points":0,"reward_point_multiplier":"","extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<ReferralStats>(r#"{"code":200,"stats":[],"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<RespUpdateReferralCode>(r#"{"code":200,"success":true,"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<UserReferrals>(
        r#"{"code":200,"cursor":"","referrals":[],"used_code":"","totals":{"count":0,"volume":"0","free_maker_volume":"0","free_taker_volume":"0","non_free_maker_volume":"0","non_free_taker_volume":"0","maker_fees_paid":"0","taker_fees_paid":"0","total_referrals":0,"total_premium_referrals":0},"used_code_eligible":false,"l1_eligible":false,"extra":1}"#
      )
      .is_err()
    );
  }
}

#[test]
fn binary_options_and_rfq_models() {
  // 1. Documented `POST /api/v1/event/create`
  let created_ev: RespCreateEvent = decode(include_str!("fixtures/documented_create_event.json"));
  assert_eq!(created_ev.code(), ErrorCode::OK);
  assert_eq!(created_ev.message(), None);
  assert_eq!(created_ev.event_id(), 1001);
  assert_eq!(
    decode::<RespCreateEvent>(&serde_json::to_string(&created_ev).unwrap()),
    created_ev
  );

  // 2. Documented `POST /api/v1/event/registerOrderBook`
  let reg_ob: RespRegisterEventOrderBook = decode(include_str!(
    "fixtures/documented_register_event_order_book.json"
  ));
  assert_eq!(reg_ob.code(), ErrorCode::OK);
  assert_eq!(reg_ob.message(), None);
  assert!(reg_ob.success());
  assert_eq!(
    decode::<RespRegisterEventOrderBook>(&serde_json::to_string(&reg_ob).unwrap()),
    reg_ob
  );

  // 3. Documented `POST /api/v1/event/update` (`ResultCode`)
  let upd_ev: ResultCode = decode(include_str!("fixtures/documented_update_event.json"));
  assert_eq!(upd_ev.code(), ErrorCode::OK);
  assert_eq!(upd_ev.message(), Some("event updated"));

  // 4. Live testnet capture: `GET /api/v1/events`
  let events: RespGetEvents<serde_json::Value> = decode(include_str!("fixtures/events.json"));
  assert_eq!(events.code(), ErrorCode::OK);
  assert_eq!(events.message(), None);
  assert_eq!(events.next_cursor(), Some(7));
  assert_eq!(events.events().len(), 1);
  let ev = &events.events()[0];
  assert_eq!(ev.event_id(), 7);
  assert_eq!(ev.title(), "T1 vs Gen.G");
  assert_eq!(ev.creator_account_index(), AccountIndex::new(13));
  assert_eq!(ev.tag(), "esports-lol");
  assert_eq!(ev.event_kind(), EventKind::OneOff);
  assert_eq!(ev.recurrence_period_seconds(), 0);
  assert_eq!(ev.metadata()["category"], "esports");
  assert_eq!(ev.order_books().len(), 1);
  let ob = &ev.order_books()[0];
  assert_eq!(ob.symbol(), "LOL-LCK27-T1-GEN-0107-S");
  assert_eq!(ob.market_id(), MarketId::new(4116));
  assert_eq!(ob.market_type(), MarketType::BinaryOptions);
  assert_eq!(ob.base_asset_id(), AssetId::USDC);
  assert_eq!(ob.quote_asset_id(), AssetId::USDC);
  assert_eq!(ob.status(), MarketStatus::Active);
  assert_eq!(ob.created_at(), 1_798_170_337_381);
  assert_eq!(
    ob.open_interest_limit(),
    Some(Decimal::from_str("5000.0000").unwrap())
  );
  assert_eq!(ob.open_interest_usd(), None);
  assert_eq!(ob.outcome(), MarketOutcome::None);
  assert_eq!(ob.operator_account_index(), AccountIndex::new(13));
  assert_eq!(ob.fee_collector_account_index(), Some(AccountIndex::new(0)));
  assert_eq!(ob.settlement_type(), SettlementType::Discrete);
  assert_eq!(ob.market_deployer(), "lighter");
  assert_eq!(ob.stats().mid_price(), None);
  assert_eq!(ob.stats().best_ask_price(), None);
  assert_eq!(ob.stats().best_bid_price(), None);
  assert_eq!(
    ob.stats().last_trade_price(),
    Decimal::from_str("0.00").unwrap()
  );
  assert_eq!(ob.stats().status(), MarketStatus::Active);
  assert_eq!(ob.stats().outcome(), MarketOutcome::None);
  assert_eq!(
    decode::<RespGetEvents<serde_json::Value>>(&serde_json::to_string(&events).unwrap()),
    events
  );

  // Also verify populated `mid_price`/`best_bid_price`/`best_ask_price` and `open_interest_usd`.
  let quoted_event: RespGetEvents<serde_json::Value> = decode(
    r#"{"code":200,"events":[{"event_id":20166,"title":"ETH Up or Down","description":"","creator_account_index":761897,"created_at":1798109401393,"tag":"eth-updown-5m","event_kind":"recurrent","recurrence_period_seconds":300,"start_at":1798181100000,"end_at":1798181400000,"metadata":{"type":"updown"},"order_books":[{"symbol":"ETH-UPDOWN-5M-1798181100","market_id":24214,"market_type":"binary_options","base_asset_id":3,"quote_asset_id":3,"status":"active","taker_fee":"1.0000","is_taker_fee_enabled":true,"maker_fee":"0.0000","is_maker_fee_enabled":false,"liquidation_fee":"0.0000","min_base_amount":"5.0000","min_quote_amount":"0.000001","order_quote_limit":"281474976.710655","supported_size_decimals":4,"supported_price_decimals":2,"supported_quote_decimals":6,"created_at":"1798109401288","multiplier":"1.000000000000000000","start_timestamp":1798177500000,"end_timestamp":1798181400000,"open_interest":"10.0000","open_interest_limit":"1000.0000","open_interest_usd":"5.00","outcome":0,"operator_account_index":761897,"settlement_cap":100,"settlement_type":0,"settlement_price":0,"default_price":50,"is_frozen":false,"market_deployer":"lighter","size_decimals":4,"price_decimals":2,"stats":{"symbol":"ETH-UPDOWN-5M-1798181100","market_id":24214,"mid_price":"0.50","best_ask_price":"0.51","best_bid_price":"0.49","last_trade_price":"0.50","daily_base_token_volume":10.0,"daily_quote_token_volume":5.0,"daily_price_low":0.45,"daily_price_high":0.55,"daily_price_change":0.02,"lifetime_quote_token_volume":5.0,"lifetime_base_token_volume":10.0,"open_interest":"10.0000","status":"active","outcome":0}}],"lifetime_quote_token_volume":5.0}]}"#,
  );
  assert_eq!(quoted_event.events()[0].event_kind(), EventKind::Recurrent);
  let quoted_ob = &quoted_event.events()[0].order_books()[0];
  assert_eq!(
    quoted_ob.open_interest_usd(),
    Some(Decimal::from_str("5.00").unwrap())
  );
  assert_eq!(quoted_ob.fee_collector_account_index(), None);
  assert_eq!(
    quoted_ob.stats().mid_price(),
    Some(Decimal::from_str("0.50").unwrap())
  );
  assert_eq!(
    quoted_ob.stats().best_bid_price(),
    Some(Decimal::from_str("0.49").unwrap())
  );
  assert_eq!(
    quoted_ob.stats().best_ask_price(),
    Some(Decimal::from_str("0.51").unwrap())
  );

  // 5. Live testnet capture: `GET /api/v1/operatorMarkets`
  let op_mkts: RespGetOperatorMarkets = decode(include_str!("fixtures/operator_markets.json"));
  assert_eq!(op_mkts.code(), ErrorCode::OK);
  assert_eq!(op_mkts.next_cursor(), Some(1416));
  assert_eq!(op_mkts.slots().len(), 3);
  assert_eq!(op_mkts.slots()[0].market_slot(), 1414);
  let occupied = op_mkts.slots()[0].market().expect("occupied slot");
  assert_eq!(occupied.market_id(), MarketId::new(4114));
  assert_eq!(occupied.symbol(), "DOTA2-M4PO26-FROG-CYBE-1225-M2");
  assert_eq!(occupied.status(), MarketStatus::Active);
  assert_eq!(
    occupied.open_interest_limit(),
    Decimal::from_str("5000.0000").unwrap()
  );
  assert_eq!(op_mkts.slots()[1].market_slot(), 1415);
  assert!(op_mkts.slots()[1].market().is_none());
  assert_eq!(
    decode::<RespGetOperatorMarkets>(&serde_json::to_string(&op_mkts).unwrap()),
    op_mkts
  );

  // 6. Documented `GET /api/v1/portfolio/boPnl`
  let bo_pnl: RespGetBoPnL = decode(include_str!("fixtures/documented_bo_pnl.json"));
  assert_eq!(bo_pnl.code(), ErrorCode::OK);
  assert_eq!(bo_pnl.next_cursor(), Some(1000));
  assert_eq!(bo_pnl.events().len(), 1);
  assert_eq!(bo_pnl.events()[0].event_id(), 1001);
  assert_eq!(bo_pnl.events()[0].event_title(), "BTC Up or Down");
  assert_eq!(
    bo_pnl.events()[0].total_pnl(),
    Decimal::from_str("42.50").unwrap()
  );
  assert_eq!(bo_pnl.events()[0].outcomes().len(), 2);
  let settled_out = &bo_pnl.events()[0].outcomes()[0];
  assert_eq!(settled_out.market_id(), MarketId::new(4116));
  assert_eq!(settled_out.outcome(), MarketOutcome::Yes);
  assert_eq!(
    settled_out.settlement_pnl(),
    Some(Decimal::from_str("50.00").unwrap())
  );
  assert_eq!(settled_out.last_trade_id(), TradeId::new(900_123));
  let open_out = &bo_pnl.events()[0].outcomes()[1];
  assert_eq!(open_out.outcome(), MarketOutcome::None);
  assert_eq!(open_out.settlement_pnl(), None);
  assert_eq!(open_out.total_pnl(), Decimal::from_str("-7.50").unwrap());
  assert_eq!(
    decode::<RespGetBoPnL>(&serde_json::to_string(&bo_pnl).unwrap()),
    bo_pnl
  );

  // 7. Live testnet capture: `GET /api/v1/upDownCandles`
  let ud_candles: RespGetUpDownCandles = decode(include_str!("fixtures/up_down_candles.json"));
  assert_eq!(ud_candles.code(), ErrorCode::OK);
  assert_eq!(ud_candles.next_cursor(), Some(1_798_160_100));
  assert_eq!(ud_candles.candles().len(), 3);
  let c0 = &ud_candles.candles()[0];
  assert_eq!(c0.symbol(), "btc");
  assert_eq!(c0.duration(), "5m");
  assert_eq!(c0.resolution(), UpDownCandleResolution::ThirtySeconds);
  assert_eq!(c0.timestamp(), 1_798_160_010);
  assert_eq!(
    c0.open(),
    Decimal::from_str("49371.361672094493442048").unwrap()
  );
  assert_eq!(c0.provider(), "chainlink");
  assert!(c0.feed_id().starts_with("0x0002ee67"));
  assert_eq!(
    decode::<RespGetUpDownCandles>(&serde_json::to_string(&ud_candles).unwrap()),
    ud_candles
  );

  // 8..=12. Documented RFQ responses (`create`, `get`, `list`, `respond`, `update`)
  let create_rfq: RespCreateRfq = decode(include_str!("fixtures/documented_create_rfq.json"));
  assert_eq!(create_rfq.code(), ErrorCode::OK);
  assert_eq!(create_rfq.id(), 5001);
  assert_eq!(create_rfq.account_index(), AccountIndex::new(42));
  assert_eq!(create_rfq.market_index(), MarketId::new(0));
  assert_eq!(create_rfq.direction(), RfqDirection::Buy);
  assert_eq!(
    create_rfq.base_amount(),
    Some(Decimal::from_str("10.50").unwrap())
  );
  assert_eq!(create_rfq.quote_amount(), None);
  assert_eq!(create_rfq.status(), RfqStatus::Opened);
  assert_eq!(
    create_rfq.metadata().unwrap().requested_est_price(),
    Some(Decimal::from_str("2500.00").unwrap())
  );
  assert!(create_rfq.responses().is_empty());
  assert_eq!(
    decode::<RespCreateRfq>(&serde_json::to_string(&create_rfq).unwrap()),
    create_rfq
  );

  let get_rfq: RespGetRfq = decode(include_str!("fixtures/documented_get_rfq.json"));
  assert_eq!(get_rfq.responses().len(), 2);
  assert_eq!(
    get_rfq.responses()[0].status(),
    RfqResponseStatus::Acknowledged
  );
  assert_eq!(
    get_rfq.responses()[1].status(),
    RfqResponseStatus::LiquidityProvided
  );
  assert_eq!(
    get_rfq.metadata().unwrap().requested_est_fill_fraction(),
    Some(Decimal::from_str("1.0").unwrap())
  );
  assert_eq!(
    decode::<RespGetRfq>(&serde_json::to_string(&get_rfq).unwrap()),
    get_rfq
  );

  let list_rfqs: RespListRfqs = decode(include_str!("fixtures/documented_list_rfqs.json"));
  assert_eq!(list_rfqs.code(), ErrorCode::OK);
  assert_eq!(list_rfqs.next_cursor(), Some("cursor-rfq-2"));
  assert_eq!(list_rfqs.rfqs().len(), 2);
  assert_eq!(list_rfqs.rfqs()[0].direction(), RfqDirection::Hidden);
  assert_eq!(list_rfqs.rfqs()[0].base_amount(), None);
  assert_eq!(
    list_rfqs.rfqs()[0].quote_amount(),
    Some(Decimal::from_str("50000.00").unwrap())
  );
  assert_eq!(
    list_rfqs.rfqs()[0].responses()[0].status(),
    RfqResponseStatus::NotInterested
  );
  assert_eq!(list_rfqs.rfqs()[1].direction(), RfqDirection::Sell);
  assert_eq!(list_rfqs.rfqs()[1].status(), RfqStatus::Closed);
  assert_eq!(
    decode::<RespListRfqs>(&serde_json::to_string(&list_rfqs).unwrap()),
    list_rfqs
  );

  let respond_rfq: RespRespondToRfq =
    decode(include_str!("fixtures/documented_respond_to_rfq.json"));
  assert_eq!(respond_rfq.direction(), RfqDirection::Hidden);
  assert_eq!(respond_rfq.responses().len(), 1);
  assert_eq!(
    decode::<RespRespondToRfq>(&serde_json::to_string(&respond_rfq).unwrap()),
    respond_rfq
  );

  let update_rfq: RespUpdateRfq = decode(include_str!("fixtures/documented_update_rfq.json"));
  assert_eq!(update_rfq.status(), RfqStatus::OrderCreated);
  assert_eq!(
    decode::<RespUpdateRfq>(&serde_json::to_string(&update_rfq).unwrap()),
    update_rfq
  );

  // `RfqMetadata` builder round-trip
  let meta = RfqMetadata::new()
    .with_requested_est_price(Decimal::from_str("2500.00").unwrap())
    .with_requested_max_slippage(Decimal::from_str("0.005").unwrap())
    .with_worst_price(Decimal::from_str("2512.50").unwrap());
  let meta_json = serde_json::to_string(&meta).unwrap();
  assert_eq!(decode::<RfqMetadata>(&meta_json), meta);

  // Null-slice fallback checks
  let null_events: RespGetEvents<serde_json::Value> = decode(r#"{"code":200,"events":null}"#);
  assert!(null_events.events().is_empty());
  let null_slots: RespGetOperatorMarkets = decode(r#"{"code":200,"slots":null}"#);
  assert!(null_slots.slots().is_empty());
  let null_bo_pnl: RespGetBoPnL = decode(r#"{"code":200,"events":null}"#);
  assert!(null_bo_pnl.events().is_empty());
  let null_candles: RespGetUpDownCandles = decode(r#"{"code":200,"candles":null}"#);
  assert!(null_candles.candles().is_empty());
  let null_rfqs: RespListRfqs = decode(r#"{"code":200,"rfqs":null}"#);
  assert!(null_rfqs.rfqs().is_empty());
  let null_responses: RespGetRfq = decode(
    r#"{"code":200,"id":1,"account_index":42,"market_index":0,"direction":1,"base_amount":"1","quote_amount":"","status":"opened","metadata":{},"responses":null,"created_at":1,"updated_at":1}"#,
  );
  assert!(null_responses.responses().is_empty());

  #[cfg(feature = "strict-serde")]
  {
    assert!(
      serde_json::from_str::<RespCreateEvent>(r#"{"code":200,"event_id":1,"extra":1}"#).is_err()
    );
    assert!(
      serde_json::from_str::<RespRegisterEventOrderBook>(
        r#"{"code":200,"success":true,"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetEvents<serde_json::Value>>(
        r#"{"code":200,"events":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetOperatorMarkets>(r#"{"code":200,"slots":[],"extra":1}"#)
        .is_err()
    );
    assert!(serde_json::from_str::<RespGetBoPnL>(r#"{"code":200,"events":[],"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<RespGetUpDownCandles>(r#"{"code":200,"candles":[],"extra":1}"#)
        .is_err()
    );
    assert!(serde_json::from_str::<RfqMetadata>(r#"{"extra":"1"}"#).is_err());
    assert!(
      serde_json::from_str::<RespGetRfq>(
        r#"{"code":200,"id":1,"account_index":42,"market_index":0,"direction":1,"base_amount":"1","quote_amount":"","status":"opened","metadata":{},"responses":[],"created_at":1,"updated_at":1,"extra":1}"#
      )
      .is_err()
    );
    assert!(serde_json::from_str::<RespListRfqs>(r#"{"code":200,"rfqs":[],"extra":1}"#).is_err());
  }
}

#[test]
fn guilds_and_duels_models() {
  // 1. Live testnet capture: `GET /api/v1/guild/duel/metrics`
  let metrics: RespGuildDuelMetrics = decode(include_str!("fixtures/guild_duel_metrics.json"));
  assert_eq!(metrics.code(), ErrorCode::OK);
  assert_eq!(metrics.message(), None);
  assert_eq!(metrics.metrics().len(), 1);
  assert_eq!(metrics.metrics()[0].as_str(), "pnl_sqrt_capital");
  assert_eq!(
    decode::<RespGuildDuelMetrics>(&serde_json::to_string(&metrics).unwrap()),
    metrics
  );

  // 2. Live mainnet capture: `GET /api/v1/guild/list`
  let guild_list: RespGetGuildList = decode(include_str!("fixtures/guild_list.json"));
  assert_eq!(guild_list.code(), ErrorCode::OK);
  assert_eq!(guild_list.total(), 18);
  assert_eq!(guild_list.guilds().len(), 3);
  assert_eq!(guild_list.guilds()[0].guild_id(), 1);
  assert_eq!(guild_list.guilds()[0].name(), "FUEGO");
  assert!(guild_list.guilds()[0].accepts_join_requests());
  assert_eq!(guild_list.guilds()[0].max_members(), 200);
  assert_eq!(guild_list.guilds()[0].member_count(), 108);
  assert!(!guild_list.guilds()[0].in_duel());
  assert_eq!(guild_list.guilds()[0].duel_record().unwrap().wins(), 0);
  assert_eq!(guild_list.guilds()[2].name(), "中国人能飞");
  assert_eq!(
    decode::<RespGetGuildList>(&serde_json::to_string(&guild_list).unwrap()),
    guild_list
  );

  // 3. Live mainnet capture: `GET /api/v1/guild?guild_id=34&include_positions=true`
  let guild: RespGetGuild<serde_json::Value> = decode(include_str!("fixtures/guild.json"));
  assert_eq!(guild.code(), ErrorCode::OK);
  assert_eq!(guild.guild_id(), 34);
  assert_eq!(guild.name(), "Indonesia");
  assert!(guild.description().contains("Indonesian trading community"));
  assert!(guild.accepts_join_requests());
  assert_eq!(guild.max_members(), 100);
  assert_eq!(guild.member_count(), 3);
  assert_eq!(guild.created_at(), 1_794_267_206_899);
  assert!(!guild.in_duel());
  assert_eq!(guild.members().len(), 3);
  assert_eq!(guild.members()[0].role(), "leader");
  assert!(guild.members()[0].duel_opt_in());
  assert_eq!(
    guild.members()[0].profile().unwrap().x_handle(),
    Some("cperkkk")
  );
  assert_eq!(
    guild.members()[0].profile().unwrap().x_verified(),
    Some(true)
  );
  assert_eq!(
    guild.members()[1].profile().unwrap().display_name_source(),
    Some(DisplayNameSource::Username)
  );
  assert!(guild.members()[2].profile().is_none());
  let stats = guild.stats().expect("stats present");
  assert_eq!(stats.time_window(), "30d");
  assert_eq!(stats.rank(), 2);
  assert_eq!(stats.ranked_member_count(), 3);
  assert_eq!(stats.long_percentage(), Some(0.0));
  let positions = guild.positions().expect("positions present");
  assert_eq!(positions.len(), 1);
  assert_eq!(positions[0].market_id(), MarketId::new(1));
  assert_eq!(positions[0].symbol(), "BTC");
  assert_eq!(positions[0].sign(), PositionSign::Long);
  assert_eq!(
    positions[0].position(),
    Decimal::from_str("0.00025").unwrap()
  );
  assert_eq!(
    positions[0].unrealized_pnl(),
    Decimal::from_str("-0.001250").unwrap()
  );
  assert_eq!(guild.positions_updated_at(), Some(1_798_179_187_566));
  assert!(guild.competitions().is_empty());
  assert_eq!(
    decode::<RespGetGuild<serde_json::Value>>(&serde_json::to_string(&guild).unwrap()),
    guild
  );

  // Also verify `RespGetGuild` without positions and with a `Competition` entry.
  let guild_with_comp: RespGetGuild<serde_json::Value> = decode(
    r#"{"code":200,"guild_id":7,"name":"Alpha","description":"","accepts_join_requests":false,"max_members":50,"leader_l1":"0x0000000000000000000000000000000000000001","member_count":1,"created_at":1,"members":[],"competitions":[{"competition_id":99,"guild_id":7,"leaderboard_key":"s1","start_time":10,"end_time":20,"metadata":{"prize_pool":50000},"created_at":5,"updated_at":6}],"in_duel":false}"#,
  );
  assert_eq!(guild_with_comp.positions(), None);
  assert_eq!(guild_with_comp.positions_updated_at(), None);
  assert_eq!(guild_with_comp.competitions().len(), 1);
  assert_eq!(guild_with_comp.competitions()[0].competition_id(), 99);
  assert_eq!(guild_with_comp.competitions()[0].guild_id(), Some(7));
  assert_eq!(
    guild_with_comp.competitions()[0].metadata()["prize_pool"],
    50000
  );

  // 4. Live mainnet capture: `GET /api/v1/guild/leaderboard`
  let lb: RespGuildLeaderboard = decode(include_str!("fixtures/guild_leaderboard.json"));
  assert_eq!(lb.code(), ErrorCode::OK);
  assert_eq!(lb.ranked_guild_count(), 17);
  assert_eq!(lb.total_guild_count(), 18);
  assert_eq!(lb.entries().len(), 3);
  assert_eq!(lb.entries()[0].rank(), 1);
  assert_eq!(lb.entries()[0].guild_id(), 529);
  assert!(lb.entries()[0].long_percentage().is_some());
  assert_eq!(lb.entries()[2].rank(), 3);
  assert_eq!(lb.entries()[2].long_percentage(), None);
  assert_eq!(
    decode::<RespGuildLeaderboard>(&serde_json::to_string(&lb).unwrap()),
    lb
  );

  // 5. Live testnet & documented captures: `GET /api/v1/guild/byReferralCode`
  let by_ref_empty: RespGuildByReferralCode =
    decode(include_str!("fixtures/guild_by_referral_code.json"));
  assert_eq!(by_ref_empty.code(), ErrorCode::OK);
  assert!(by_ref_empty.guild().is_none());
  assert_eq!(
    decode::<RespGuildByReferralCode>(&serde_json::to_string(&by_ref_empty).unwrap()),
    by_ref_empty
  );

  let by_ref_found: RespGuildByReferralCode = decode(include_str!(
    "fixtures/documented_guild_by_referral_code.json"
  ));
  assert_eq!(by_ref_found.code(), ErrorCode::OK);
  let found_guild = by_ref_found.guild().expect("guild present");
  assert_eq!(found_guild.guild_id(), 7);
  assert_eq!(found_guild.name(), "Alpha Guild");
  assert!(found_guild.in_duel());
  assert_eq!(found_guild.duel_record().unwrap().wins(), 3);
  assert_eq!(found_guild.duel_record().unwrap().last5().len(), 4);
  assert_eq!(found_guild.duel_record().unwrap().last5()[2].as_str(), "L");
  assert_eq!(
    decode::<RespGuildByReferralCode>(&serde_json::to_string(&by_ref_found).unwrap()),
    by_ref_found
  );

  // 6. Live mainnet captures: `GET /api/v1/guild/duel` & `GET /api/v1/guild/duel/list`
  let open_duel: RespGetGuildDuel = decode(include_str!("fixtures/guild_duel.json"));
  assert_eq!(open_duel.code(), ErrorCode::OK);
  assert_eq!(open_duel.duel().duel_id(), 1);
  assert_eq!(open_duel.duel().status(), GuildDuelStatus::Proposed);
  assert_eq!(open_duel.duel().challenger().guild_id(), 496);
  assert!(open_duel.duel().challenger().leader_l1().is_some());
  assert_eq!(open_duel.duel().challenged().guild_id(), 0);
  assert_eq!(open_duel.duel().challenged().name(), "");
  assert_eq!(open_duel.duel().challenged().leader_l1(), None);
  let pending = open_duel
    .duel()
    .pending_offer()
    .expect("pending_offer present");
  assert_eq!(pending.offer_id(), 1);
  assert_eq!(pending.metric(), GuildDuelMetric::PnlSqrtCapital);
  assert_eq!(pending.status(), GuildDuelOfferStatus::Pending);
  assert_eq!(open_duel.offers().len(), 1);
  assert!(open_duel.roster().is_empty());
  assert!(open_duel.stake_info().is_none());
  assert_eq!(
    decode::<RespGetGuildDuel>(&serde_json::to_string(&open_duel).unwrap()),
    open_duel
  );

  let open_duels: RespGetGuildDuelList = decode(include_str!("fixtures/guild_duel_list.json"));
  assert_eq!(open_duels.code(), ErrorCode::OK);
  assert_eq!(open_duels.next_cursor(), None);
  assert_eq!(open_duels.duels().len(), 1);
  assert_eq!(open_duels.duels()[0].duel_id(), 1);
  assert_eq!(open_duels.duels()[0].challenged().leader_l1(), None);
  assert_eq!(
    decode::<RespGetGuildDuelList>(&serde_json::to_string(&open_duels).unwrap()),
    open_duels
  );

  // 7. Documented settled duel (`terms`, `score`, `roster`, `stake_info`, `stakes`, `payouts`,
  //    `scores`)
  let settled: RespGetGuildDuel =
    decode(include_str!("fixtures/documented_guild_duel_settled.json"));
  assert_eq!(settled.code(), ErrorCode::OK);
  assert_eq!(settled.duel().duel_id(), 42);
  assert_eq!(settled.duel().status(), GuildDuelStatus::Settled);
  assert_eq!(settled.duel().winner_guild_id(), Some(7));
  assert_eq!(
    settled.duel().terms().unwrap().metric(),
    GuildDuelMetric::PnlSqrtCapital
  );
  assert_eq!(
    settled.duel().terms().unwrap().stake_amount(),
    2_000_000_000
  );
  assert!((settled.duel().score().unwrap().challenger_score() - 142.75).abs() < 1e-9);
  assert_eq!(settled.offers()[0].message(), Some("48h showdown"));
  assert_eq!(settled.offers()[0].status(), GuildDuelOfferStatus::Accepted);
  assert_eq!(settled.offers()[0].resolved_at(), Some(1_798_100_000_000));
  assert_eq!(settled.roster().len(), 1);
  assert_eq!(settled.roster()[0].guild_id(), 7);
  let stake_info = settled.stake_info().expect("stake_info present");
  assert_eq!(
    stake_info.escrow_account_index(),
    AccountIndex::new(281_474_976_710_650)
  );
  assert_eq!(stake_info.memo(), "duel-42-guild-7");
  assert_eq!(settled.stakes().len(), 1);
  assert_eq!(settled.stakes()[0].account_index(), AccountIndex::new(42));
  assert_eq!(
    settled.stakes()[0].profile().unwrap().display_name_source(),
    Some(DisplayNameSource::Ens)
  );
  assert_eq!(settled.payouts().len(), 2);
  assert_eq!(settled.payouts()[0].kind(), GuildDuelPayoutKind::Payout);
  assert_eq!(
    settled.payouts()[0].status(),
    GuildDuelPayoutStatus::Confirmed
  );
  assert_eq!(settled.payouts()[1].kind(), GuildDuelPayoutKind::Refund);
  assert_eq!(
    settled.payouts()[1].status(),
    GuildDuelPayoutStatus::Pending
  );
  assert_eq!(settled.scores().len(), 1);
  assert_eq!(settled.scores()[0].pnl(), 5_500_000_000);
  assert_eq!(
    settled.scores()[0].profile().unwrap().display_name_source(),
    Some(DisplayNameSource::X)
  );
  assert_eq!(
    decode::<RespGetGuildDuel>(&serde_json::to_string(&settled).unwrap()),
    settled
  );

  // 8. Documented `POST /api/v1/guild/join/request`, `POST /api/v1/guild/leave`,
  //    `GET /api/v1/guild/membership`, and `GET /api/v1/guild/myDuels`
  let join_req: RespGuildJoinRequest =
    decode(include_str!("fixtures/documented_guild_join_request.json"));
  assert_eq!(join_req.code(), ErrorCode::OK);
  assert_eq!(join_req.request().request_id(), 301);
  assert_eq!(join_req.request().guild_id(), 7);
  assert_eq!(join_req.request().source(), "referral_prompt");
  assert_eq!(
    join_req.request().profile().unwrap().display_name_source(),
    Some(DisplayNameSource::Address)
  );
  assert_eq!(
    decode::<RespGuildJoinRequest>(&serde_json::to_string(&join_req).unwrap()),
    join_req
  );

  let leave_resp: ResultCode = decode(include_str!("fixtures/documented_guild_leave.json"));
  assert_eq!(leave_resp.code(), ErrorCode::OK);
  assert_eq!(leave_resp.message(), Some("left guild"));

  let membership: RespGuildMembership =
    decode(include_str!("fixtures/documented_guild_membership.json"));
  assert_eq!(membership.code(), ErrorCode::OK);
  assert_eq!(membership.status(), "member");
  assert_eq!(membership.role(), Some("member"));
  assert_eq!(membership.guild().unwrap().guild_id(), 7);
  assert_eq!(membership.guild().unwrap().code(), ErrorCode::ZERO);
  assert_eq!(membership.pending_requests().len(), 1);
  assert_eq!(membership.pending_invites().len(), 1);
  let invite: &GuildInviteCode = &membership.pending_invites()[0];
  let secret_code = "INVITE-SECRET-42";
  assert_eq!(invite.code(), secret_code);
  assert_eq!(invite.guild_id(), 9);
  assert!(invite.bound_l1().is_some());
  assert_eq!(invite.redeemed_by_l1(), None);
  let invite_dbg = format!("{invite:?}");
  let invite_pretty = format!("{invite:#?}");
  let membership_dbg = format!("{membership:?}");
  assert!(!invite_dbg.contains(secret_code));
  assert!(!invite_pretty.contains(secret_code));
  assert!(!membership_dbg.contains(secret_code));
  assert!(invite_dbg.contains("[REDACTED]"));
  assert_eq!(
    decode::<RespGuildMembership>(&serde_json::to_string(&membership).unwrap()),
    membership
  );

  let my_duels: RespGetGuildDuelList =
    decode(include_str!("fixtures/documented_guild_my_duels.json"));
  assert_eq!(my_duels.code(), ErrorCode::OK);
  assert_eq!(my_duels.next_cursor(), Some("cursor-duel-2"));
  assert_eq!(my_duels.duels().len(), 1);
  assert_eq!(my_duels.duels()[0].status(), GuildDuelStatus::Live);
  assert_eq!(
    decode::<RespGetGuildDuelList>(&serde_json::to_string(&my_duels).unwrap()),
    my_duels
  );

  // `empty_str_address` helper edge cases (empty string, null, valid address, errors)
  let side_null: GuildDuelSide = decode(
    r#"{"guild_id":0,"name":"","leader_l1":null,"roster_size":0,"stake_status":"","staked_amount":0,"stake_tx_hash":""}"#,
  );
  assert_eq!(side_null.leader_l1(), None);
  assert!(
    serde_json::to_string(&side_null)
      .unwrap()
      .contains(r#""leader_l1":"""#)
  );
  let prof_empty: PublicProfile = decode(r#"{"l1_address":""}"#);
  assert_eq!(prof_empty.l1_address(), None);
  assert!(
    !serde_json::to_string(&prof_empty)
      .unwrap()
      .contains("l1_address")
  );
  assert!(serde_json::from_str::<PublicProfile>(r#"{"l1_address":"not-an-address"}"#).is_err());
  assert!(serde_json::from_str::<PublicProfile>(r#"{"l1_address":123}"#).is_err());

  // Null-slice fallback checks
  let null_guilds: RespGetGuildList = decode(r#"{"code":200,"total":0,"guilds":null}"#);
  assert!(null_guilds.guilds().is_empty());
  let null_lb: RespGuildLeaderboard = decode(
    r#"{"code":200,"ranked_guild_count":0,"total_guild_count":0,"updated_at":0,"entries":null}"#,
  );
  assert!(null_lb.entries().is_empty());
  let null_metrics: RespGuildDuelMetrics = decode(r#"{"code":200,"metrics":null}"#);
  assert!(null_metrics.metrics().is_empty());
  let null_duels: RespGetGuildDuelList = decode(r#"{"code":200,"duels":null}"#);
  assert!(null_duels.duels().is_empty());
  let null_membership: RespGuildMembership =
    decode(r#"{"code":200,"status":"none","pending_requests":null,"pending_invites":null}"#);
  assert!(null_membership.pending_requests().is_empty());
  assert!(null_membership.pending_invites().is_empty());

  #[cfg(feature = "strict-serde")]
  {
    assert!(
      serde_json::from_str::<RespGuildDuelMetrics>(r#"{"code":200,"metrics":[],"extra":1}"#)
        .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetGuildList>(r#"{"code":200,"total":0,"guilds":[],"extra":1}"#)
        .is_err()
    );
    assert!(serde_json::from_str::<RespGuildByReferralCode>(r#"{"code":200,"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<RespGuildLeaderboard>(
        r#"{"code":200,"ranked_guild_count":0,"total_guild_count":0,"updated_at":0,"entries":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespGuildMembership>(
        r#"{"code":200,"status":"none","pending_requests":[],"pending_invites":[],"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<RespGetGuildDuelList>(r#"{"code":200,"duels":[],"extra":1}"#).is_err()
    );
    assert!(serde_json::from_str::<PublicProfile>(r#"{"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<RespGetGuild<serde_json::Value>>(
        r#"{"code":200,"guild_id":1,"name":"A","description":"","accepts_join_requests":false,"max_members":10,"leader_l1":"0x0000000000000000000000000000000000000001","member_count":1,"created_at":1,"members":[],"competitions":[],"in_duel":false,"extra":1}"#
      )
      .is_err()
    );
  }
}

#[test]
fn explorer_remaining_endpoints_and_ws_aggregated_trades_fixtures() {
  // 1. Explorer GET /accounts/{param}/assets (live mainnet capture)
  let acc_assets: ExplorerAccountAssets =
    decode(include_str!("fixtures/explorer_account_assets.json"));
  assert_eq!(acc_assets.assets().len(), 2);
  let usdc = acc_assets.assets().get("3").expect("USDC entry");
  assert_eq!(usdc.asset_id(), AssetId::USDC);
  assert_eq!(usdc.symbol(), "USDC");
  assert_eq!(
    usdc.locked_balance(),
    Decimal::from_str("0.000000").unwrap()
  );
  assert_eq!(
    decode::<ExplorerAccountAssets>(&serde_json::to_string(&acc_assets).unwrap()),
    acc_assets
  );

  // 2. Explorer GET /accounts/{param}/positions (live mainnet capture)
  let acc_pos: ExplorerAccountPositions =
    decode(include_str!("fixtures/explorer_account_positions.json"));
  assert!(!acc_pos.positions().is_empty());
  assert!(
    acc_pos
      .positions()
      .values()
      .any(|p| p.side() == PositionSide::Long)
  );
  assert!(
    acc_pos
      .positions()
      .values()
      .any(|p| p.side() == PositionSide::Short)
  );
  assert_eq!(
    decode::<ExplorerAccountPositions>(&serde_json::to_string(&acc_pos).unwrap()),
    acc_pos
  );

  // 3. Explorer GET /markets/{symbol}/logs (live mainnet capture)
  let mlogs: std::vec::Vec<ExplorerMarketLog<serde_json::Value>> =
    decode(include_str!("fixtures/explorer_market_logs.json"));
  assert_eq!(mlogs.len(), 2);
  assert_eq!(mlogs[0].pubdata_type(), "Trade");
  assert_eq!(mlogs[1].pubdata_type(), "TradeWithFunding");
  assert!(!mlogs[0].hash().is_empty());
  assert_eq!(
    decode::<std::vec::Vec<ExplorerMarketLog<serde_json::Value>>>(
      &serde_json::to_string(&mlogs).unwrap()
    ),
    mlogs
  );

  // 4. Explorer GET /search (live mainnet captures covering account, block, batch, and log)
  let s_acc: std::vec::Vec<ExplorerSearchResult<serde_json::Value>> =
    decode(include_str!("fixtures/explorer_search_account.json"));
  assert_eq!(s_acc.len(), 1);
  assert_eq!(s_acc[0].result_type(), ExplorerSearchResultType::Account);
  assert!(s_acc[0].account_assets().is_some());
  assert!(s_acc[0].account_positions().is_some());
  assert_eq!(s_acc[0].account_logs().unwrap().len(), 2);
  assert_eq!(
    s_acc[0].account_logs().unwrap()[0].status(),
    Some(BatchStatus::Executed)
  );

  let s_blk: std::vec::Vec<ExplorerSearchResult<serde_json::Value>> =
    decode(include_str!("fixtures/explorer_search_block.json"));
  assert_eq!(s_blk.len(), 1);
  assert_eq!(s_blk[0].result_type(), ExplorerSearchResultType::Block);
  let blk = s_blk[0].block().expect("block payload");
  assert_eq!(blk.batch_status(), Some(BatchStatus::NothingToExecute));
  assert!(blk.batch_status_time().is_some());
  assert!(blk.batch_number().is_some());
  assert!(!blk.logs().is_empty());
  assert!(!blk.markets().is_empty());

  let s_ublk: std::vec::Vec<ExplorerSearchResult<serde_json::Value>> = decode(include_str!(
    "fixtures/explorer_search_block_unbatched.json"
  ));
  assert_eq!(s_ublk.len(), 1);
  let ublk = s_ublk[0].block().expect("unbatched block payload");
  assert_eq!(ublk.batch_number(), None);
  assert_eq!(ublk.batch_status(), None);
  assert_eq!(ublk.batch_status_time(), None);
  assert_eq!(ublk.batch_details(), None);

  let s_bat: std::vec::Vec<ExplorerSearchResult<serde_json::Value>> =
    decode(include_str!("fixtures/explorer_search_batch.json"));
  assert_eq!(s_bat.len(), 1);
  assert_eq!(s_bat[0].result_type(), ExplorerSearchResultType::Batch);
  let bat = s_bat[0].batch().expect("batch payload");
  assert!(!bat.blocks().is_empty());
  assert_eq!(bat.status_changes().len(), 2);
  assert_eq!(
    bat.status_changes()[0].batch_status(),
    BatchStatus::Committed
  );
  assert_eq!(
    bat.status_changes()[1].batch_status(),
    BatchStatus::NothingToExecute
  );

  let s_log: std::vec::Vec<ExplorerSearchResult<serde_json::Value>> =
    decode(include_str!("fixtures/explorer_search_log.json"));
  assert_eq!(s_log.len(), 1);
  assert_eq!(s_log[0].result_type(), ExplorerSearchResultType::Log);
  assert!(s_log[0].log().is_some());
  assert_eq!(
    decode::<std::vec::Vec<ExplorerSearchResult<serde_json::Value>>>(
      &serde_json::to_string(&s_log).unwrap()
    ),
    s_log
  );

  // 5. Explorer GET /stats/tx (live mainnet capture)
  let stats: ExplorerTxStats = decode(include_str!("fixtures/explorer_stats_tx.json"));
  assert_eq!(stats.data().chart().types().len(), 3);
  assert_eq!(stats.data().chart().types()[0], "timestamp");
  assert_eq!(stats.data().chart().data().len(), 5);
  assert_eq!(stats.data().chart().data()[0].len(), 3);
  assert_eq!(
    decode::<ExplorerTxStats>(&serde_json::to_string(&stats).unwrap()),
    stats
  );
  assert_eq!(
    serde_json::to_string(&ExplorerStatsPeriod::OneHour).unwrap(),
    "\"1h\""
  );

  // 5b. Explorer GET /blocks/{blockId}, GET /batches/{batchId}, GET /accounts/{param}/logs
  //     (live mainnet captures matching the single-item detail and account-log schemas)
  let block_detail: ExplorerBlockDetail<serde_json::Value> =
    decode(include_str!("fixtures/explorer_block_detail.json"));
  assert_eq!(block_detail.block_number(), BlockHeight::new(440_719_752));
  assert_eq!(block_detail.batch_status(), Some(BatchStatus::Committed));
  assert_eq!(block_detail.logs().len(), 2);
  assert_eq!(block_detail.markets().len(), 2);
  assert_eq!(
    decode::<ExplorerBlockDetail<serde_json::Value>>(
      &serde_json::to_string(&block_detail).unwrap()
    ),
    block_detail
  );

  let batch_detail: ExplorerBatchDetail =
    decode(include_str!("fixtures/explorer_batch_detail.json"));
  assert_eq!(batch_detail.blocks().len(), 2);
  assert_eq!(batch_detail.status_changes().len(), 1);
  assert_eq!(
    batch_detail.status_changes()[0].batch_status(),
    BatchStatus::Committed
  );
  assert_eq!(
    decode::<ExplorerBatchDetail>(&serde_json::to_string(&batch_detail).unwrap()),
    batch_detail
  );

  let account_logs: std::vec::Vec<ExplorerTx<serde_json::Value>> =
    decode(include_str!("fixtures/explorer_account_logs.json"));
  assert_eq!(account_logs.len(), 2);
  assert_eq!(account_logs[0].status(), None);
  assert_eq!(account_logs[1].status(), Some(BatchStatus::Committed));
  assert_eq!(
    decode::<std::vec::Vec<ExplorerTx<serde_json::Value>>>(
      &serde_json::to_string(&account_logs).unwrap()
    ),
    account_logs
  );

  // 6. WebSocket `account_aggregated_trades` subscription and documented message fixtures
  let sub = Subscription::AccountAggregatedTrades(AccountIndex::new(28));
  assert_eq!(sub.channel_name(), "account_aggregated_trades/28");
  assert_eq!(sub.response_channel(), "account_aggregated_trades:28");
  assert!(!sub.requires_auth());

  let ws_sub: WsMessage = decode(include_str!(
    "fixtures/documented_ws_subscribed_account_aggregated_trades.json"
  ));
  assert_eq!(
    ws_sub.message_type(),
    Some("subscribed/account_aggregated_trades")
  );
  assert_eq!(
    decode::<WsMessage>(&serde_json::to_string(&ws_sub).unwrap()),
    ws_sub
  );
  let sub_payload = ws_sub.unwrap_subscribed_account_aggregated_trades();
  assert_eq!(sub_payload.channel(), "account_aggregated_trades:28");
  assert!(sub_payload.trades().is_empty());

  let ws_upd: WsMessage = decode(include_str!(
    "fixtures/documented_ws_update_account_aggregated_trades.json"
  ));
  assert_eq!(
    ws_upd.message_type(),
    Some("update/account_aggregated_trades")
  );
  assert_eq!(
    decode::<WsMessage>(&serde_json::to_string(&ws_upd).unwrap()),
    ws_upd
  );
  let upd_payload = ws_upd.unwrap_update_account_aggregated_trades();
  assert_eq!(upd_payload.channel(), "account_aggregated_trades:28");
  assert_eq!(upd_payload.trades().len(), 2);
  assert_eq!(upd_payload.trades()[0].market_symbol(), "BTC");
  assert_eq!(upd_payload.trades()[0].role(), TradeRole::Maker);

  // 7. Null-collection resilience (null -> empty map/vec)
  let null_assets: ExplorerAccountAssets = decode(r#"{"assets":null}"#);
  assert!(null_assets.assets().is_empty());
  let null_pos: ExplorerAccountPositions = decode(r#"{"positions":null}"#);
  assert!(null_pos.positions().is_empty());
  let null_block: ExplorerBlockDetail<serde_json::Value> = decode(
    r#"{"block_number":1,"batch_number":null,"batch_status":null,"batch_status_time":null,"batch_details":null,"total_transactions":0,"logs":null,"markets":null}"#,
  );
  assert!(null_block.logs().is_empty());
  assert!(null_block.markets().is_empty());
  let null_batch: ExplorerBatchDetail = decode(
    r#"{"batch_number":1,"updated_at":"2026-12-25T07:00:00Z","batch_details":null,"blocks":null,"status_changes":null}"#,
  );
  assert!(null_batch.blocks().is_empty());
  assert!(null_batch.status_changes().is_empty());
  let null_stats: ExplorerTxStats = decode(r#"{"data":{"chart":{"types":null,"data":null}}}"#);
  assert!(null_stats.data().chart().types().is_empty());
  assert!(null_stats.data().chart().data().is_empty());
  let null_ws: WsMessage = decode(
    r#"{"type":"update/account_aggregated_trades","channel":"account_aggregated_trades:28","trades":null}"#,
  );
  assert!(
    null_ws
      .unwrap_update_account_aggregated_trades()
      .trades()
      .is_empty()
  );

  #[cfg(feature = "strict-serde")]
  {
    assert!(serde_json::from_str::<ExplorerAccountAssets>(r#"{"assets":{},"extra":1}"#).is_err());
    assert!(
      serde_json::from_str::<ExplorerAccountPositions>(r#"{"positions":{},"extra":1}"#).is_err()
    );
    assert!(
      serde_json::from_str::<ExplorerTxStats>(
        r#"{"data":{"chart":{"types":[],"data":[]}},"extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<ExplorerSearchResult<serde_json::Value>>(
        r#"{"type":"account","extra":1}"#
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<WsMessage>(
        r#"{"type":"subscribed/account_aggregated_trades","channel":"account_aggregated_trades:1","trades":[],"extra":1}"#
      )
      .is_err()
    );
  }
}
