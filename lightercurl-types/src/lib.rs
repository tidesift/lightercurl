#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), not(test), feature = "alloc"))]
extern crate alloc as std;

#[cfg(all(not(feature = "std"), test))]
extern crate std;

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod decimal;
pub use decimal::Decimal;
pub use packvec::Utf8Bytes;

pub mod enums;
pub mod error;
pub mod ids;

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod rest;

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod ws;

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod utils;

#[cfg(test)]
mod tests {
  use core::str::FromStr;

  use vitrina::Viewable;

  use super::{
    Decimal, Utf8Bytes, VERSION,
    enums::{
      AccountTradingMode, AssetRouteType, BridgeDepositStatus, BridgeDepositStep,
      CancelAllTimeInForce, CandleResolution, DisplayNameSource, ErrorCode, EventKind, EventSortBy,
      ExchangeMetricFilter, ExchangeMetricKind, ExchangeMetricPeriod, ExecuteStatsPeriod,
      ExportRecordType, ExportSideFilter, ExportTradeTypeFilter, GroupingType, GuildDuelListStatus,
      GuildDuelMetric, GuildDuelOfferStatus, GuildDuelPayoutKind, GuildDuelPayoutStatus,
      GuildDuelStatus, KeyType, L2TxAttributeType, LeaderboardTimeWindow, LeaseStatus, MarginMode,
      MarginUpdateDirection, MarketFilterKind, MarketOutcome, MyGuildDuelsStatus, NotificationKind,
      OrderFillType, OrderType, PartnerStatsPeriod, PnlLeaderboardSortBy, PointsLeaderboardType,
      PositionSign, RfqDirection, RfqStatus, RfqUpdateStatus, SelfTradeBehavior, SelfTradeEquality,
      SettlementType, TimeInForce, TokenAssetType, TokenLogoExtension, TokenMarketKind, TradeRole,
      TradeRoleFilter, TxStatus, TxType, UpDownCandleResolution, VolumeQuotaPurchaseStatus,
    },
    ids::{
      AccountIndex, ApiKeyIndex, ChainId, MAX_ACCOUNT_INDEX, MAX_API_KEY_INDEX, MAX_MARKET_INDEX,
      MAX_NONCE, MarketId, NIL_MARKET_INDEX, Nonce,
    },
  };

  #[test]
  fn version_is_non_empty() {
    assert!(!VERSION.is_empty());
  }

  #[test]
  fn decimal_preserves_trailing_zeros_and_arithmetic() {
    let price = Decimal::from_str("1490.50").unwrap();
    assert_eq!(std::format!("{price}"), "1490.50");
    assert_eq!(price.scale(), 2);
    assert!(price.is_positive());
    assert!(!price.is_zero());
    assert!(!price.is_negative());

    let neg = -price;
    assert!(neg.is_negative());
    assert_eq!(neg.abs(), price);
    assert_eq!(price.normalize().scale(), 1);

    let scaled = Decimal::from_scaled_i64(149_050, 2).unwrap();
    assert_eq!(scaled, price);
    assert!(Decimal::from_scaled_i64(1, 29).is_none());
    assert_eq!(Decimal::from_scaled_u32(100, 2).unwrap(), Decimal::ONE);
    assert!(Decimal::from_scaled_u32(1, 29).is_none());
    assert!(Decimal::ZERO.is_zero());
    assert!(!Decimal::ZERO.is_positive());
    assert!(!Decimal::ZERO.is_negative());
    assert_eq!(
      price.checked_add(Decimal::ONE).unwrap(),
      Decimal::from_str("1491.50").unwrap()
    );
    assert_eq!(
      price.checked_sub(Decimal::ONE).unwrap(),
      Decimal::from_str("1489.50").unwrap()
    );
    assert_eq!(
      Decimal::TEN.checked_mul(Decimal::TEN).unwrap(),
      Decimal::from(100u32)
    );
    assert_eq!(
      Decimal::TEN.checked_div(Decimal::from(2u8)).unwrap(),
      Decimal::from(5u16)
    );
    assert!(Decimal::ONE.checked_div(Decimal::ZERO).is_none());
    assert_eq!(Decimal::ONE + Decimal::ONE, Decimal::from(2u64));
    assert_eq!(Decimal::TEN - Decimal::ONE, Decimal::from(9i8));
    assert_eq!(Decimal::from(-10i16), -Decimal::TEN);
    assert_eq!(Decimal::from(42i32), Decimal::from(42i64));
    assert_eq!(
      Decimal::try_from("12.34").unwrap(),
      Decimal::from_str("12.34").unwrap()
    );
    assert!(Decimal::try_from("not-a-decimal").is_err());
    #[cfg(any(feature = "std", feature = "alloc"))]
    {
      let owned = std::string::String::from("56.78");
      assert_eq!(
        Decimal::try_from(owned).unwrap(),
        Decimal::from_str("56.78").unwrap()
      );
    }
  }

  #[test]
  fn id_validation_bounds() {
    assert!(MarketId::try_new(0).is_ok());
    assert!(MarketId::try_new(2048).is_ok());
    assert!(MarketId::try_new(MAX_MARKET_INDEX).is_ok());
    assert!(MarketId::try_new(-1).is_err());
    assert!(MarketId::try_new(NIL_MARKET_INDEX).is_err());
    assert!(MarketId::try_new(MAX_MARKET_INDEX + 1).is_err());
    assert!(MarketId::NIL.is_nil());

    assert!(AccountIndex::TREASURY.is_master());
    assert!(!AccountIndex::TREASURY.is_sub_account_or_pool());
    assert!(AccountIndex::LLP.is_sub_account_or_pool());
    assert!(!AccountIndex::LLP.is_master());
    assert!(AccountIndex::try_new(MAX_ACCOUNT_INDEX).is_ok());
    assert!(AccountIndex::try_new(MAX_ACCOUNT_INDEX + 1).is_err());
    assert!(AccountIndex::try_new(-1).is_err());

    assert!(ApiKeyIndex::try_new(0).unwrap().is_reserved_app_key());
    assert!(ApiKeyIndex::try_new(3).unwrap().is_reserved_app_key());
    assert!(ApiKeyIndex::try_new(4).unwrap().is_user_assignable());
    assert!(
      ApiKeyIndex::try_new(MAX_API_KEY_INDEX)
        .unwrap()
        .is_user_assignable()
    );
    assert!(ApiKeyIndex::try_new(255).is_err());
    assert!(ApiKeyIndex::NIL.is_nil());

    assert!(Nonce::try_new(0).is_ok());
    assert!(Nonce::try_new(MAX_NONCE).is_ok());
    assert!(Nonce::try_new(-1).is_err());
    assert!(Nonce::NIL.is_nil());

    assert_eq!(ChainId::LIGHTER_MAINNET.get(), 304);
    assert_eq!(ChainId::LIGHTER_TESTNET.get(), 300);
    assert_eq!(ChainId::ROBINHOOD_MAINNET.get(), 466_324);
  }

  #[test]
  fn protocol_enums_round_trip() {
    for code in 0u8..=255 {
      let tx = TxType::from_code(code);
      assert_eq!(tx.as_code(), code);
      assert_eq!(TxType::from(code), tx);
      assert_eq!(u8::from(tx), code);
      assert_eq!(std::format!("{tx}"), std::format!("{code}"));
    }
    assert_eq!(TxType::from_code(14), TxType::L2CreateOrder);
    assert_eq!(TxType::L2ChangeEcdsaPubKey.as_code(), 54);
    assert_eq!(TxType::from_code(200), TxType::Unknown(200));
    assert!(TxType::from_code(200).is_unknown());
    assert_eq!(TxType::from_code(200).unwrap_unknown(), 200);

    for (code, expected) in [
      (0, TxStatus::Failed),
      (1, TxStatus::Pending),
      (2, TxStatus::Executed),
      (3, TxStatus::PendingFinalState),
    ] {
      assert_eq!(TxStatus::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(TxStatus::try_from(-1).is_err());
    assert!(TxStatus::try_from(4).is_err());

    for (code, expected) in [(0, KeyType::Schnorr), (1, KeyType::Ecdsa)] {
      assert_eq!(KeyType::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(KeyType::try_from(2).is_err());

    for (code, expected) in [(0, MarginMode::Cross), (1, MarginMode::Isolated)] {
      assert_eq!(MarginMode::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(MarginMode::try_from(2).is_err());

    for (code, expected) in [
      (0, MarginUpdateDirection::Remove),
      (1, MarginUpdateDirection::Add),
    ] {
      assert_eq!(MarginUpdateDirection::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(MarginUpdateDirection::try_from(2).is_err());

    for (code, expected) in [
      (0, AccountTradingMode::Classic),
      (1, AccountTradingMode::Unified),
    ] {
      assert_eq!(AccountTradingMode::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(AccountTradingMode::try_from(2).is_err());

    for (code, expected) in [(-1, PositionSign::Short), (1, PositionSign::Long)] {
      assert_eq!(PositionSign::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(PositionSign::try_from(0).is_err());

    for (code, expected) in [
      (0, GroupingType::None),
      (1, GroupingType::OneTriggersTheOther),
      (2, GroupingType::OneCancelsTheOther),
      (3, GroupingType::OneTriggersAOneCancelsTheOther),
    ] {
      assert_eq!(GroupingType::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(GroupingType::try_from(4).is_err());

    for (code, expected) in [
      (0, CancelAllTimeInForce::Immediate),
      (1, CancelAllTimeInForce::Scheduled),
      (2, CancelAllTimeInForce::AbortScheduled),
    ] {
      assert_eq!(CancelAllTimeInForce::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(CancelAllTimeInForce::try_from(3).is_err());

    for (code, expected) in [(0, AssetRouteType::Perps), (1, AssetRouteType::Spot)] {
      assert_eq!(AssetRouteType::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(AssetRouteType::try_from(2).is_err());

    for (code, expected) in [
      (0, SelfTradeBehavior::ExpireMaker),
      (1, SelfTradeBehavior::ExpireTaker),
      (2, SelfTradeBehavior::CancelBoth),
      (3, SelfTradeBehavior::Reduce),
    ] {
      assert_eq!(SelfTradeBehavior::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(SelfTradeBehavior::try_from(4).is_err());

    for (code, expected) in [
      (0, SelfTradeEquality::AccountIndex),
      (1, SelfTradeEquality::MasterAccountIndex),
    ] {
      assert_eq!(SelfTradeEquality::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(SelfTradeEquality::try_from(2).is_err());

    for (code, expected) in [
      (1, L2TxAttributeType::IntegratorAccountIndex),
      (2, L2TxAttributeType::IntegratorTakerFee),
      (3, L2TxAttributeType::IntegratorMakerFee),
      (4, L2TxAttributeType::SkipTxNonce),
      (5, L2TxAttributeType::CancelAllMarketIndex),
      (6, L2TxAttributeType::SelfTradeBehaviorMode),
      (7, L2TxAttributeType::SelfTradeEqualityMode),
      (8, L2TxAttributeType::OrderVersion),
      (9, L2TxAttributeType::RevokePubKeyWithoutL1Signature),
    ] {
      assert_eq!(L2TxAttributeType::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(L2TxAttributeType::try_from(0).is_err());
    assert!(L2TxAttributeType::try_from(10).is_err());

    for (code, expected) in [
      (0, MarketOutcome::None),
      (1, MarketOutcome::No),
      (2, MarketOutcome::Yes),
    ] {
      assert_eq!(MarketOutcome::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(MarketOutcome::try_from(-1).is_err());

    for (code, expected) in [
      (0, SettlementType::Discrete),
      (1, SettlementType::Continuous),
    ] {
      assert_eq!(SettlementType::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(SettlementType::try_from(2).is_err());

    for (code, expected) in [
      (-1, RfqDirection::Hidden),
      (0, RfqDirection::Sell),
      (1, RfqDirection::Buy),
    ] {
      assert_eq!(RfqDirection::try_from(code).unwrap(), expected);
      assert_eq!(expected.as_code(), code);
    }
    assert!(RfqDirection::try_from(2).is_err());

    for (code, s, expected) in [
      (0, "limit", OrderType::Limit),
      (1, "market", OrderType::Market),
      (2, "stop-loss", OrderType::StopLoss),
      (3, "stop-loss-limit", OrderType::StopLossLimit),
      (4, "take-profit", OrderType::TakeProfit),
      (5, "take-profit-limit", OrderType::TakeProfitLimit),
      (6, "twap", OrderType::Twap),
      (7, "twap-sub", OrderType::TwapSub),
      (8, "liquidation", OrderType::Liquidation),
    ] {
      assert_eq!(OrderType::from_tx_code(code).unwrap(), expected);
      assert_eq!(expected.as_tx_code(), code);
      assert_eq!(OrderType::from_str(s).unwrap(), expected);
    }
    assert!(OrderType::from_tx_code(9).is_err());
    assert!(OrderType::from_str("unknown").is_err());

    for (code, expected) in [
      (0, TimeInForce::ImmediateOrCancel),
      (1, TimeInForce::GoodTillTime),
      (2, TimeInForce::PostOnly),
    ] {
      assert_eq!(TimeInForce::from_tx_code(code).unwrap(), expected);
      assert_eq!(expected.as_tx_code(), Some(code));
    }
    assert_eq!(TimeInForce::Unknown.as_tx_code(), None);
    assert!(TimeInForce::from_tx_code(3).is_err());

    for (s, expected) in [
      ("1m", CandleResolution::OneMinute),
      ("5m", CandleResolution::FiveMinutes),
      ("15m", CandleResolution::FifteenMinutes),
      ("30m", CandleResolution::ThirtyMinutes),
      ("1h", CandleResolution::OneHour),
      ("4h", CandleResolution::FourHours),
      ("12h", CandleResolution::TwelveHours),
      ("1d", CandleResolution::OneDay),
      ("1w", CandleResolution::OneWeek),
    ] {
      assert_eq!(CandleResolution::from_str(s).unwrap(), expected);
    }
    assert!(CandleResolution::from_str("2h").is_err());

    for (s, expected) in [
      ("24h", LeaderboardTimeWindow::TwentyFourHours),
      ("7d", LeaderboardTimeWindow::SevenDays),
      ("30d", LeaderboardTimeWindow::ThirtyDays),
      ("all", LeaderboardTimeWindow::All),
    ] {
      assert_eq!(LeaderboardTimeWindow::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(LeaderboardTimeWindow::default(), LeaderboardTimeWindow::All);
    assert!(LeaderboardTimeWindow::from_str("1h").is_err());

    for (s, expected) in [
      ("0", BridgeDepositStep::WaitingForDeposit),
      ("1", BridgeDepositStep::Deposited),
      ("2", BridgeDepositStep::CctpBurnInitiated),
      ("4", BridgeDepositStep::FastBridgeInitiated),
      ("5", BridgeDepositStep::FastBridgeCompleted),
      ("6", BridgeDepositStep::AttestationReady),
      ("7", BridgeDepositStep::ClaimInitiated),
      ("8", BridgeDepositStep::ClaimCompleted),
      ("9", BridgeDepositStep::BridgeCompleted),
    ] {
      assert_eq!(BridgeDepositStep::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(BridgeDepositStep::from_str("3").is_err());

    assert_eq!(VolumeQuotaPurchaseStatus::Credited.as_str(), "credited");
    assert_eq!(VolumeQuotaPurchaseStatus::Pending.as_str(), "pending");
    assert_eq!(PnlLeaderboardSortBy::default().as_str(), "pnl");
    assert_eq!(PnlLeaderboardSortBy::AccountValue.as_str(), "account_value");
    assert_eq!(TradeRole::Maker.as_str(), "maker");
    assert_eq!(TradeRole::Taker.as_str(), "taker");
    assert_eq!(TradeRoleFilter::default().as_str(), "all");
    assert_eq!(
      OrderFillType::MarketSettlement.as_str(),
      "market-settlement"
    );
    assert_eq!(MarketFilterKind::Perp.as_str(), "perp");
    assert_eq!(MarketFilterKind::Spot.as_str(), "spot");
    assert_eq!(MarketFilterKind::Bo.as_str(), "bo");
    assert_eq!(ExportRecordType::Funding.as_str(), "funding");
    assert_eq!(ExportRecordType::Trade.as_str(), "trade");
    assert_eq!(ExportSideFilter::default().as_str(), "all");
    assert_eq!(
      ExportTradeTypeFilter::MarketSettlement.as_str(),
      "market-settlement"
    );
    assert_eq!(BridgeDepositStatus::Completed.as_str(), "completed");

    assert_eq!(LeaseStatus::WaitingFee.as_str(), "waiting_fee");
    assert_eq!(LeaseStatus::Leased.as_str(), "leased");
    assert_eq!(LeaseStatus::Expired.as_str(), "expired");
    assert_eq!(LeaseStatus::Canceled.as_str(), "canceled");

    for (s, expected) in [
      ("h", ExchangeMetricPeriod::Hour),
      ("d", ExchangeMetricPeriod::Day),
      ("w", ExchangeMetricPeriod::Week),
      ("m", ExchangeMetricPeriod::Month),
      ("q", ExchangeMetricPeriod::Quarter),
      ("y", ExchangeMetricPeriod::Year),
      ("all", ExchangeMetricPeriod::All),
    ] {
      assert_eq!(ExchangeMetricPeriod::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(ExchangeMetricPeriod::from_str("2w").is_err());

    assert_eq!(ExchangeMetricKind::Volume.as_str(), "volume");
    assert_eq!(ExchangeMetricKind::MakerFee.as_str(), "maker_fee");
    assert_eq!(ExchangeMetricKind::TakerFee.as_str(), "taker_fee");
    assert_eq!(
      ExchangeMetricKind::LiquidationFee.as_str(),
      "liquidation_fee"
    );
    assert_eq!(ExchangeMetricKind::TradeCount.as_str(), "trade_count");
    assert_eq!(
      ExchangeMetricKind::LiquidationCount.as_str(),
      "liquidation_count"
    );
    assert_eq!(
      ExchangeMetricKind::LiquidationVolume.as_str(),
      "liquidation_volume"
    );
    assert_eq!(ExchangeMetricKind::Inflow.as_str(), "inflow");
    assert_eq!(ExchangeMetricKind::Outflow.as_str(), "outflow");
    assert_eq!(ExchangeMetricKind::TransferFee.as_str(), "transfer_fee");
    assert_eq!(ExchangeMetricKind::WithdrawFee.as_str(), "withdraw_fee");
    assert_eq!(ExchangeMetricKind::OpenInterest.as_str(), "open_interest");
    assert_eq!(ExchangeMetricKind::AccountCount.as_str(), "account_count");
    assert_eq!(
      ExchangeMetricKind::ActiveAccountCount.as_str(),
      "active_account_count"
    );
    assert_eq!(ExchangeMetricKind::Tps.as_str(), "tps");
    assert_eq!(ExchangeMetricKind::Buyback.as_str(), "buyback");
    assert_eq!(ExchangeMetricKind::BuybackUsdc.as_str(), "buyback_usdc");
    assert_eq!(
      ExchangeMetricKind::AttributionMakerFee.as_str(),
      "attribution_maker_fee"
    );
    assert_eq!(
      ExchangeMetricKind::AttributionTakerFee.as_str(),
      "attribution_taker_fee"
    );
    assert_eq!(ExchangeMetricFilter::ByMarket.as_str(), "byMarket");

    for (s, expected) in [
      ("d", ExecuteStatsPeriod::Day),
      ("w", ExecuteStatsPeriod::Week),
      ("m", ExecuteStatsPeriod::Month),
      ("q", ExecuteStatsPeriod::Quarter),
      ("y", ExecuteStatsPeriod::Year),
      ("all", ExecuteStatsPeriod::All),
    ] {
      assert_eq!(ExecuteStatsPeriod::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(ExecuteStatsPeriod::from_str("h").is_err());

    for (s, expected) in [
      ("7d", PartnerStatsPeriod::SevenDays),
      ("30d", PartnerStatsPeriod::ThirtyDays),
    ] {
      assert_eq!(PartnerStatsPeriod::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(PartnerStatsPeriod::from_str("90d").is_err());

    assert_eq!(TokenLogoExtension::Svg.as_str(), "svg");
    assert_eq!(TokenLogoExtension::Png.as_str(), "png");
    assert_eq!(TokenMarketKind::Spot.as_str(), "SPOT");
    assert_eq!(TokenMarketKind::Perps.as_str(), "PERPS");
    assert_eq!(TokenAssetType::Crypto.as_str(), "CRYPTO");
    assert_eq!(TokenAssetType::Rwa.as_str(), "RWA");
    assert_eq!(NotificationKind::Liquidation.as_str(), "liquidation");
    assert_eq!(NotificationKind::Deleverage.as_str(), "deleverage");
    assert_eq!(NotificationKind::Announcement.as_str(), "announcement");
    assert_eq!(NotificationKind::CashFlow.as_str(), "cash_flow");
    assert_eq!(NotificationKind::PriceAlert.as_str(), "price_alert");
    assert_eq!(PointsLeaderboardType::Weekly.as_str(), "weekly");
    assert_eq!(PointsLeaderboardType::All.as_str(), "all");
    assert_eq!(PointsLeaderboardType::Competition.as_str(), "competition");

    for (s, expected) in [
      ("one_off", EventKind::OneOff),
      ("recurrent", EventKind::Recurrent),
    ] {
      assert_eq!(EventKind::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(EventKind::default(), EventKind::OneOff);
    assert!(EventKind::from_str("daily").is_err());

    for (s, expected) in [("id", EventSortBy::Id), ("start_at", EventSortBy::StartAt)] {
      assert_eq!(EventSortBy::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(EventSortBy::default(), EventSortBy::Id);
    assert!(EventSortBy::from_str("end_at").is_err());

    for (s, expected) in [
      ("1s", UpDownCandleResolution::OneSecond),
      ("30s", UpDownCandleResolution::ThirtySeconds),
    ] {
      assert_eq!(UpDownCandleResolution::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(
      UpDownCandleResolution::default(),
      UpDownCandleResolution::OneSecond
    );
    assert!(UpDownCandleResolution::from_str("1m").is_err());

    for (s, expected, full) in [
      (
        "order_created",
        RfqUpdateStatus::OrderCreated,
        RfqStatus::OrderCreated,
      ),
      ("closed", RfqUpdateStatus::Closed, RfqStatus::Closed),
    ] {
      assert_eq!(RfqUpdateStatus::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
      assert_eq!(RfqStatus::from(expected), full);
    }
    assert!(RfqUpdateStatus::from_str("opened").is_err());

    for (s, expected) in [
      ("address", DisplayNameSource::Address),
      ("username", DisplayNameSource::Username),
      ("ens", DisplayNameSource::Ens),
      ("x", DisplayNameSource::X),
    ] {
      assert_eq!(DisplayNameSource::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(DisplayNameSource::from_str("discord").is_err());

    for (s, expected) in [
      ("proposed", GuildDuelStatus::Proposed),
      ("accepted", GuildDuelStatus::Accepted),
      ("funded", GuildDuelStatus::Funded),
      ("live", GuildDuelStatus::Live),
      ("finished", GuildDuelStatus::Finished),
      ("settled", GuildDuelStatus::Settled),
      ("declined", GuildDuelStatus::Declined),
      ("cancelled", GuildDuelStatus::Cancelled),
      ("expired", GuildDuelStatus::Expired),
      ("voided", GuildDuelStatus::Voided),
    ] {
      assert_eq!(GuildDuelStatus::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(GuildDuelStatus::from_str("open").is_err());

    for (s, expected) in [
      ("median_roi", GuildDuelMetric::MedianRoi),
      ("guild_roi", GuildDuelMetric::GuildRoi),
      ("pnl", GuildDuelMetric::Pnl),
      ("volume", GuildDuelMetric::Volume),
      ("roi_sqrt_volume", GuildDuelMetric::RoiSqrtVolume),
      ("pnl_sqrt_capital", GuildDuelMetric::PnlSqrtCapital),
    ] {
      assert_eq!(GuildDuelMetric::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(GuildDuelMetric::from_str("sharpe").is_err());

    for (s, expected) in [
      ("pending", GuildDuelOfferStatus::Pending),
      ("accepted", GuildDuelOfferStatus::Accepted),
      ("declined", GuildDuelOfferStatus::Declined),
      ("superseded", GuildDuelOfferStatus::Superseded),
      ("expired", GuildDuelOfferStatus::Expired),
    ] {
      assert_eq!(GuildDuelOfferStatus::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(GuildDuelOfferStatus::from_str("cancelled").is_err());

    for (s, expected) in [
      ("payout", GuildDuelPayoutKind::Payout),
      ("refund", GuildDuelPayoutKind::Refund),
    ] {
      assert_eq!(GuildDuelPayoutKind::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(GuildDuelPayoutKind::from_str("fee").is_err());

    for (s, expected) in [
      ("pending", GuildDuelPayoutStatus::Pending),
      ("confirmed", GuildDuelPayoutStatus::Confirmed),
    ] {
      assert_eq!(GuildDuelPayoutStatus::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(GuildDuelPayoutStatus::from_str("failed").is_err());

    for (s, expected) in [
      ("open", GuildDuelListStatus::Open),
      ("upcoming", GuildDuelListStatus::Upcoming),
      ("live", GuildDuelListStatus::Live),
      ("finished", GuildDuelListStatus::Finished),
      ("all", GuildDuelListStatus::All),
    ] {
      assert_eq!(GuildDuelListStatus::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(GuildDuelListStatus::default(), GuildDuelListStatus::All);
    assert!(GuildDuelListStatus::from_str("active").is_err());

    for (s, expected) in [
      ("active", MyGuildDuelsStatus::Active),
      ("live", MyGuildDuelsStatus::Live),
      ("finished", MyGuildDuelsStatus::Finished),
      ("all", MyGuildDuelsStatus::All),
    ] {
      assert_eq!(MyGuildDuelsStatus::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(MyGuildDuelsStatus::default(), MyGuildDuelsStatus::All);
    assert!(MyGuildDuelsStatus::from_str("open").is_err());

    assert!(ErrorCode::OK.is_ok());
    assert!(!ErrorCode::INVALID_NONCE.is_ok());
  }

  #[test]
  fn utf8_bytes_core_and_view_round_trip() {
    let empty = Utf8Bytes::new();
    assert!(empty.is_empty());
    assert_eq!(empty.as_str(), "");
    assert_eq!(empty.view(), "");

    let static_sym = Utf8Bytes::from_static("ETH/USDC");
    assert_eq!(static_sym, "ETH/USDC");
    assert_eq!(static_sym.as_str(), "ETH/USDC");
    assert_eq!(static_sym.view(), "ETH/USDC");

    let copied = Utf8Bytes::copy_from_str("ETH");
    assert_eq!(copied, "ETH");
    assert_eq!(Utf8Bytes::try_copy_from_str("LIT").unwrap(), "LIT");

    let dec = Decimal::try_from(Utf8Bytes::from_static("1490.50")).unwrap();
    assert_eq!(dec, Decimal::from_str("1490.50").unwrap());
  }

  #[cfg(all(any(feature = "std", feature = "alloc"), target_has_atomic = "ptr"))]
  #[test]
  fn utf8_bytes_heap_and_api_error() {
    let long = std::string::String::from(
      "0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    );
    let owned = Utf8Bytes::from(long.clone());
    assert_eq!(owned.as_str(), long.as_str());
    assert_eq!(owned.into_string(), long);

    let err = super::error::ApiError::new(ErrorCode::INVALID_PARAM, "invalid parameter");
    assert_eq!(err.code(), ErrorCode::INVALID_PARAM);
    assert_eq!(err.message(), "invalid parameter");
  }

  #[cfg(any(feature = "std", feature = "alloc"))]
  #[test]
  fn ws_requests_redact_auth_in_debug() {
    let secret = "do-not-print-me";
    let sub = crate::ws::SubscribeRequest::from_subscription(&crate::ws::Subscription::AccountAll(
      AccountIndex::new(42),
    ))
    .with_auth(secret);
    let sub_dbg = std::format!("{sub:?}");
    assert!(!sub_dbg.contains(secret));
    assert!(sub_dbg.contains("[REDACTED]"));

    let pub_sub = crate::ws::SubscribeRequest::from_subscription(&crate::ws::Subscription::Height);
    assert!(std::format!("{pub_sub:?}").contains("auth: None"));

    let auth = crate::ws::AuthRequest::new(secret);
    let auth_dbg = std::format!("{auth:?}");
    assert!(!auth_dbg.contains(secret));
    assert!(auth_dbg.contains("[REDACTED]"));

    let ws_sub = crate::ws::WsRequest::Subscribe(sub);
    assert!(!std::format!("{ws_sub:?}").contains(secret));
    let ws_auth = crate::ws::WsRequest::Auth(auth);
    assert!(!std::format!("{ws_auth:?}").contains(secret));
  }

  #[cfg(feature = "serde")]
  #[test]
  fn utf8_bytes_serde_round_trip() {
    let value = Utf8Bytes::from_static("ETH/USDC");
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, "\"ETH/USDC\"");
    let decoded: Utf8Bytes = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, value);
  }
}
