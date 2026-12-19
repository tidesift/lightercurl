#![cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use core::str::FromStr;

use lightercurl_types::{
  Decimal, Utf8Bytes,
  enums::{
    AccountTradingMode, BatchStatus, CancelAllTimeInForce, CandleResolution, ErrorCode,
    FundingDirection, GroupingType, KeyType, L2TxAttributeType, MarginMode, MarginUpdateDirection,
    MarketStatus, MarketType, OrderStatus, OrderType, PositionSign, TimeInForce, TradeType,
    TxStatus, TxType,
  },
  error::ApiError,
  ids::{AccountIndex, ApiKeyIndex, AssetId, MarketId, Nonce},
  rest::{
    account::{
      AccountApiKeys, AccountLimits, DetailedAccounts, NextNonce, RespPublicPoolsMetadata,
      SubAccounts,
    },
    explorer::{
      ExplorerBatch, ExplorerBlock, ExplorerLog, ExplorerMarket, ExplorerTotalValues,
      ExplorerTradePubDataEnvelope,
    },
    market::{
      AssetDetails, Candles, ExchangeStats, FundingRates, Fundings, MarkPriceCandles,
      OrderBookDetails, OrderBookOrders, OrderBooks, Trades,
    },
    system::{
      Announcements, ContractAddress, FeeTiers, Layer1BasicInfo, Status, SystemConfig,
      TransferFeeInfo, WithdrawalDelay,
    },
    tx::{
      BridgeSupportedNetworks, CancelAllOrdersTxInfo, CancelOrderTxInfo, CreateGroupedOrdersTxInfo,
      CreateOrderTxInfo, EnrichedTx, L2TxAttributes, ModifyOrderTxInfo, ReqSendTx, ReqSendTxBatch,
      RespGetFastBridgeInfo, UpdateLeverageTxInfo, UpdateMarginTxInfo,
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
