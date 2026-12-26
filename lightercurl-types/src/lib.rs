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
      ExplorerSearchResultType, ExplorerStatsPeriod, ExportRecordType, ExportSideFilter,
      ExportTradeTypeFilter, FeeTierFilter, GroupingType, GuildDuelListStatus, GuildDuelMetric,
      GuildDuelOfferStatus, GuildDuelPayoutKind, GuildDuelPayoutStatus, GuildDuelStatus, KeyType,
      L2TxAttributeType, LeaderboardTimeWindow, LeaseStatus, MarginMode, MarginUpdateDirection,
      MarketFilterKind, MarketOutcome, MyGuildDuelsStatus, NotificationKind, OrderFillType,
      OrderType, PartnerStatsPeriod, PnlLeaderboardSortBy, PointsLeaderboardType, PositionSide,
      PositionSign, RfqDirection, RfqStatus, RfqUpdateStatus, SelfTradeBehavior, SelfTradeEquality,
      SettlementType, TimeInForce, TokenAssetType, TokenLogoExtension, TokenMarketKind, TradeRole,
      TradeRoleFilter, TransferHistoryType, TxStatus, TxType, UpDownCandleResolution,
      VolumeQuotaPurchaseStatus,
    },
    ids::{
      AccountIndex, ApiKeyIndex, AssetId, ChainId, MAX_ACCOUNT_INDEX, MAX_API_KEY_INDEX,
      MAX_ASSET_INDEX, MAX_MARKET_INDEX, MAX_NONCE, MAX_TIMESTAMP, MAX_TRANSFER_AMOUNT,
      MAX_WITHDRAWAL_AMOUNT, MIN_ASSET_INDEX, MIN_TRANSFER_AMOUNT, MarketId, NIL_ASSET_INDEX,
      NIL_MARKET_INDEX, Nonce, validate_timestamp, validate_transfer_amount,
      validate_withdrawal_amount,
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
    assert!(Nonce::try_new(MAX_NONCE + 1).is_err());
    assert!(Nonce::NIL.is_nil());
    assert_eq!(MAX_NONCE, (1_i64 << 48) - 1);
    assert_eq!(MAX_MARKET_INDEX, (1_i64 << 48) - 1);

    assert_eq!(AssetId::NIL.get(), NIL_ASSET_INDEX);
    assert!(AssetId::NIL.is_nil());
    assert!(!AssetId::ETH.is_nil());
    let zero_asset_err = AssetId::try_new(NIL_ASSET_INDEX).unwrap_err();
    assert_eq!(u16::from(zero_asset_err), 0);
    assert!(!std::format!("{zero_asset_err}").is_empty());
    assert_eq!(AssetId::try_new(MIN_ASSET_INDEX).unwrap(), AssetId::ETH);
    assert_eq!(AssetId::try_new(3).unwrap(), AssetId::USDC);
    assert_eq!(
      AssetId::try_new(MAX_ASSET_INDEX).unwrap(),
      AssetId::new(MAX_ASSET_INDEX)
    );
    assert!(AssetId::try_new(MAX_ASSET_INDEX + 1).is_err());
    assert!(AssetId::try_new(u16::MAX).is_err());

    assert_eq!(MIN_TRANSFER_AMOUNT, 1);
    assert_eq!(MAX_TRANSFER_AMOUNT, (1_i64 << 60) - 1);
    assert!(validate_transfer_amount(i64::MIN).is_err());
    assert!(validate_transfer_amount(-1).is_err());
    let zero_transfer_err = validate_transfer_amount(0).unwrap_err();
    assert_eq!(i64::from(zero_transfer_err), 0);
    assert!(!std::format!("{zero_transfer_err}").is_empty());
    assert_eq!(validate_transfer_amount(MIN_TRANSFER_AMOUNT), Ok(1));
    assert_eq!(
      validate_transfer_amount(MAX_TRANSFER_AMOUNT),
      Ok(MAX_TRANSFER_AMOUNT)
    );
    assert!(validate_transfer_amount(MAX_TRANSFER_AMOUNT + 1).is_err());
    assert!(validate_transfer_amount(i64::MAX).is_err());

    assert_eq!(MAX_WITHDRAWAL_AMOUNT, (1_u64 << 60) - 1);
    assert_eq!(validate_withdrawal_amount(0), Ok(0));
    assert_eq!(validate_withdrawal_amount(1), Ok(1));
    assert_eq!(
      validate_withdrawal_amount(MAX_WITHDRAWAL_AMOUNT),
      Ok(MAX_WITHDRAWAL_AMOUNT)
    );
    let over_withdraw_err = validate_withdrawal_amount(MAX_WITHDRAWAL_AMOUNT + 1).unwrap_err();
    assert_eq!(u64::from(over_withdraw_err), MAX_WITHDRAWAL_AMOUNT + 1);
    assert!(!std::format!("{over_withdraw_err}").is_empty());
    assert!(validate_withdrawal_amount(u64::MAX).is_err());

    assert_eq!(MAX_TIMESTAMP, (1_i64 << 48) - 1);
    assert!(validate_timestamp(i64::MIN).is_err());
    let neg_ts_err = validate_timestamp(-1).unwrap_err();
    assert_eq!(i64::from(neg_ts_err), -1);
    assert!(!std::format!("{neg_ts_err}").is_empty());
    assert_eq!(validate_timestamp(0), Ok(0));
    assert_eq!(validate_timestamp(1_796_625_000_000), Ok(1_796_625_000_000));
    assert_eq!(validate_timestamp(MAX_TIMESTAMP), Ok(MAX_TIMESTAMP));
    assert!(validate_timestamp(MAX_TIMESTAMP + 1).is_err());
    assert!(validate_timestamp(i64::MAX).is_err());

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

    for (s, expected) in [("short", PositionSide::Short), ("long", PositionSide::Long)] {
      assert_eq!(PositionSide::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(PositionSide::from_str("flat").is_err());

    for (s, expected) in [
      ("account", ExplorerSearchResultType::Account),
      ("block", ExplorerSearchResultType::Block),
      ("batch", ExplorerSearchResultType::Batch),
      ("log", ExplorerSearchResultType::Log),
    ] {
      assert_eq!(ExplorerSearchResultType::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert!(ExplorerSearchResultType::from_str("market").is_err());

    assert_eq!(
      ExplorerStatsPeriod::from_str("1h").unwrap(),
      ExplorerStatsPeriod::OneHour
    );
    assert_eq!(ExplorerStatsPeriod::default(), ExplorerStatsPeriod::OneHour);
    assert_eq!(ExplorerStatsPeriod::OneHour.as_str(), "1h");
    assert!(ExplorerStatsPeriod::from_str("1d").is_err());

    for (s, expected) in [
      ("all", FeeTierFilter::All),
      ("bo", FeeTierFilter::Bo),
      ("perps", FeeTierFilter::Perps),
      ("spot", FeeTierFilter::Spot),
    ] {
      assert_eq!(FeeTierFilter::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(FeeTierFilter::default(), FeeTierFilter::All);
    assert!(FeeTierFilter::from_str("perp").is_err());

    for (s, expected) in [
      ("all", TransferHistoryType::All),
      ("L2Transfer", TransferHistoryType::L2Transfer),
      ("L2MintShares", TransferHistoryType::L2MintShares),
      ("L2BurnShares", TransferHistoryType::L2BurnShares),
      ("L2StakeAssets", TransferHistoryType::L2StakeAssets),
      ("L2UnstakeAssets", TransferHistoryType::L2UnstakeAssets),
      (
        "L2CreatePublicPool",
        TransferHistoryType::L2CreatePublicPool,
      ),
      (
        "L2CreateStakingPool",
        TransferHistoryType::L2CreateStakingPool,
      ),
      ("L1BurnShares", TransferHistoryType::L1BurnShares),
      ("L1UnstakeAssets", TransferHistoryType::L1UnstakeAssets),
      (
        "ReferralProgramPayout",
        TransferHistoryType::ReferralProgramPayout,
      ),
    ] {
      assert_eq!(TransferHistoryType::from_str(s).unwrap(), expected);
      assert_eq!(expected.as_str(), s);
    }
    assert_eq!(TransferHistoryType::default(), TransferHistoryType::All);
    assert!(TransferHistoryType::from_str("L2Deposit").is_err());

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
  fn all_trades_has_its_two_names() {
    use crate::ws::Subscription;

    let all_trades = Subscription::AllTrades;
    assert_eq!(all_trades.channel_name(), "trade/all");
    assert_eq!(all_trades.response_channel(), "trade:all");
    assert!(!all_trades.requires_auth());

    let bo_batch = Subscription::BoMarketStatsBatch;
    assert_eq!(bo_batch.channel_name(), "bo_market_stats");
    assert_eq!(bo_batch.response_channel(), "bo_market_stats");
    assert!(!bo_batch.requires_auth());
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

  #[test]
  fn error_code_constants_have_no_duplicate_numbers_and_are_sorted() {
    let documented: [ErrorCode; 372] = [
      ErrorCode::INVALID_PARAM,
      ErrorCode::INACTIVE_ORDER_BOOK,
      ErrorCode::INVALID_CURSOR,
      ErrorCode::INVALID_EXPIRE_TIME,
      ErrorCode::TOO_LONG_INPUT,
      ErrorCode::INVALID_AUTH,
      ErrorCode::ACCOUNT_NOT_FOUND,
      ErrorCode::ACCOUNT_NONCE_NOT_FOUND,
      ErrorCode::INVALID_ACCOUNT_INDEX,
      ErrorCode::INVALID_ACCOUNT_L1_ADDRESS,
      ErrorCode::INVALID_NONCE,
      ErrorCode::NON_INCREASING_NONCE,
      ErrorCode::ACCOUNT_INVALID_TO_ACCOUNT,
      ErrorCode::INVALID_ACCOUNT,
      ErrorCode::INVALID_PUBLIC_KEY,
      ErrorCode::API_KEY_NOT_FOUND,
      ErrorCode::INVALID_API_KEY_INDEX,
      ErrorCode::PRE_LIQUIDATION,
      ErrorCode::ACCOUNT_IS_IN_LIQUIDATION,
      ErrorCode::INVALID_INITIAL_MARGIN_FRACTION,
      ErrorCode::FAULTY_LIQUIDATION,
      ErrorCode::WITHDRAWAL_AMOUNT_TOO_LOW,
      ErrorCode::WITHDRAWAL_AMOUNT_TOO_HIGH,
      ErrorCode::TRANSFER_AMOUNT_TOO_LOW,
      ErrorCode::TRANSFER_AMOUNT_TOO_HIGH,
      ErrorCode::INVALID_SIGNATURE,
      ErrorCode::BATCH_TX_MULTIPLE_OWNER,
      ErrorCode::DEAD_MANS_SWITCH_SHOULD_BE_TRIGGERED,
      ErrorCode::INVALID_ACCOUNT_TYPE,
      ErrorCode::INVALID_ROUTE_TYPE,
      ErrorCode::WITNESS_NOT_FOUND,
      ErrorCode::ACCOUNT_HAS_ZERO_COLLATERAL,
      ErrorCode::WITHDRAWAL_FROM_PUBLIC_POOL,
      ErrorCode::INVALID_MASTER_ACCOUNT_INDEX,
      ErrorCode::TOO_MANY_SUB_ACCOUNTS,
      ErrorCode::TOO_MANY_PUBLIC_POOLS,
      ErrorCode::INVALID_L1_ADDRESS,
      ErrorCode::MARGIN_MODE_CHANGE_ON_ACTIVE_POSITION,
      ErrorCode::INVALID_RISK_CHANGE,
      ErrorCode::INVALID_FEE,
      ErrorCode::ASSET_ALREADY_EXIST,
      ErrorCode::PUBLIC_KEY_UPDATE_SDK,
      ErrorCode::RESTRICTED_WITHDRAWAL,
      ErrorCode::MAX_PENDING_UNLOCKS_EXCEEDED,
      ErrorCode::NO_PENDING_UNLOCKS,
      ErrorCode::PENDING_UNLOCK_STILL_WAITING,
      ErrorCode::PENDING_UNLOCK_INVALID_ASSET,
      ErrorCode::ACCOUNT_TRADING_MODE_ALREADY_IN_USE,
      ErrorCode::ACCOUNT_HAS_LOCKED_BALANCE,
      ErrorCode::ACCOUNT_REACHED_MAX_APPROVED_INTEGRATORS,
      ErrorCode::SYSTEM_ACCOUNT_CANNOT_BE_INTEGRATOR,
      ErrorCode::INVALID_APPROVAL_EXPIRY,
      ErrorCode::INTEGRATOR_IS_NOT_APPROVED,
      ErrorCode::GIVEN_INTEGRATOR_FEE_EXCEEDS_APPROVED_LIMIT,
      ErrorCode::INVALID_INTEGRATOR_ACCOUNT_TYPE,
      ErrorCode::INTEGRATOR_FEE_EXCEEDS_SYSTEM_LIMIT,
      ErrorCode::INTEGRATOR_ACCOUNT_INDEX_REQUIRED_FOR_NON_ZERO_FEES,
      ErrorCode::INTEGRATOR_ACCOUNT_INDEX_INVALID_RANGE,
      ErrorCode::INTEGRATOR_FEE_INVALID_RANGE,
      ErrorCode::ACCOUNT_ASSET_MARGIN_MODE_ALREADY_IN_USE,
      ErrorCode::MARGIN_MODE_DISABLED_FOR_SIMPLE_ACCOUNT,
      ErrorCode::CANNOT_EXIT_UNIFIED_MODE_WITH_MARGIN_ASSETS,
      ErrorCode::SELF_TRADE_SPECIFICATION_NOT_ALLOWED_WITH_NON_ZERO_FEES,
      ErrorCode::REDUCE_MODE_NOT_ALLOWED_WITH_MASTER_ACCOUNT_INDEX_EQUALITY_MODE,
      ErrorCode::SELF_TRADE_BEHAVIOR_MODE_INVALID_RANGE,
      ErrorCode::SELF_TRADE_EQUALITY_MODE_INVALID_RANGE,
      ErrorCode::MARGIN_MODE_NOT_ALLOWED_ON_MARKET,
      ErrorCode::INVALID_PUBLIC_POOL_INDEX,
      ErrorCode::INVALID_OPERATOR_FEE,
      ErrorCode::INVALID_PUBLIC_POOL_STATUS,
      ErrorCode::PUBLIC_POOL_IS_FROZEN,
      ErrorCode::POOL_INITIAL_TOTAL_SHARES_INVALID,
      ErrorCode::INVALID_MIN_OPERATOR_SHARE_RATE,
      ErrorCode::TOO_MANY_INVESTED_PUBLIC_POOLS,
      ErrorCode::INSUFFICIENT_AVAILABLE_SHARES,
      ErrorCode::OWNER_DROPS_BELOW_MINIMUM_OWNERSHIP,
      ErrorCode::INVALID_MINT_SHARE_AMOUNT,
      ErrorCode::INVALID_BURN_SHARE_AMOUNT,
      ErrorCode::SHARE_USDC_AMOUNT_TOO_HIGH,
      ErrorCode::ENTRY_USDC_AMOUNT_TOO_HIGH,
      ErrorCode::INVALID_UPDATE_PUBLIC_POOL_STATUS,
      ErrorCode::INVALID_POOL_POSITION_TO_TRANSFER,
      ErrorCode::INVALID_MASTER_ACCOUNT,
      ErrorCode::POOL_IN_LIQUIDATION,
      ErrorCode::POOL_REACHED_MAXIMUM_INVESTED_POOLS,
      ErrorCode::POOL_CREATION_DISABLED,
      ErrorCode::MAX_LLP_PERCENTAGE_EXCEEDED,
      ErrorCode::PUBLIC_POOL_HAS_OPEN_POSITIONS,
      ErrorCode::PUBLIC_POOL_HAS_ACTIVE_ORDERS,
      ErrorCode::POOL_HAS_NO_SHARES,
      ErrorCode::MAX_LLP_AMOUNT_EXCEEDED,
      ErrorCode::STAKING_POOL_IS_FROZEN,
      ErrorCode::INVALID_STAKING_POOL_INDEX,
      ErrorCode::ENTRY_STAKED_AMOUNT_TOO_HIGH,
      ErrorCode::SHARE_LIT_AMOUNT_TOO_HIGH,
      ErrorCode::INSUFFICIENT_AVAILABLE_STAKING_SHARES,
      ErrorCode::INVALID_UNSTAKE_AMOUNT,
      ErrorCode::STAKING_POOL_ALREADY_INITIALIZED,
      ErrorCode::MINT_SHARE_AMOUNT_EXCEEDS_STAKED_LIT,
      ErrorCode::INVALID_STAKE_ASSET_AMOUNT,
      ErrorCode::INVALID_UNSTAKE_ASSET_AMOUNT,
      ErrorCode::LIQUIDITY_POOL_COOLDOWN_PERIOD_NOT_PASSED,
      ErrorCode::STAKING_POOL_DOES_NOT_EXIST,
      ErrorCode::INVALID_ASSET_AMOUNT,
      ErrorCode::NOT_ENOUGH_COLLATERAL,
      ErrorCode::INVALID_RECEIVER_ASSET_AMOUNT,
      ErrorCode::INVALID_FEE_ACCOUNT_ASSET_AMOUNT,
      ErrorCode::NOT_ENOUGH_ASSET_BALANCE,
      ErrorCode::NOT_ENOUGH_ASSET_BALANCE_FOR_FEE,
      ErrorCode::ASSET_BALANCE_EXCEEDS_LIMIT,
      ErrorCode::ASSET_MARGIN_BALANCE_EXCEEDS_LIMIT,
      ErrorCode::COLLATERAL_EXCEEDS_LIMIT,
      ErrorCode::BLOCK_NOT_FOUND,
      ErrorCode::INVALID_BLOCK_HEIGHT,
      ErrorCode::TX_NOT_FOUND,
      ErrorCode::INVALID_TX_INFO,
      ErrorCode::MARSHAL_TX_FAILED,
      ErrorCode::MARSHAL_EVENTS_FAILED,
      ErrorCode::FAIL_TO_L1_SIGNATURE,
      ErrorCode::UNSUPPORTED_TX_TYPE,
      ErrorCode::TOO_MANY_TXS,
      ErrorCode::ACCOUNT_BELOW_MAINTENANCE_MARGIN,
      ErrorCode::ACCOUNT_BELOW_INITIAL_MARGIN,
      ErrorCode::INVALID_TX_TYPE_FOR_ACCOUNT,
      ErrorCode::INVALID_L1_REQUEST_ID,
      ErrorCode::TX_INFO_TX_TYPE_LENGTH_MISMATCH,
      ErrorCode::MAX_BATCH_TX,
      ErrorCode::CANNOT_CREATE_TX_ON_ASSET,
      ErrorCode::TREASURY_OUTGOING_TRANSFER_NOT_ALLOWED,
      ErrorCode::INVALID_ATTRIBUTES,
      ErrorCode::TREASURY_SUB_ACCOUNT_OUTGOING_TRANSFER_NOT_ALLOWED,
      ErrorCode::INTEGRATOR_CANNOT_CHARGE_FREE_TIER,
      ErrorCode::ONLY_SPOT_TRADING_ALLOWED,
      ErrorCode::INACTIVE_CANCEL,
      ErrorCode::ORDER_BOOK_FULL,
      ErrorCode::INVALID_MARKET_INDEX,
      ErrorCode::INVALID_MIN_AMOUNTS_FOR_MARKET,
      ErrorCode::INVALID_MARKET_STATUS,
      ErrorCode::MARKET_ALREADY_EXIST,
      ErrorCode::INVALID_MARKET_FEES,
      ErrorCode::INVALID_QUOTE_MULTIPLIER,
      ErrorCode::INVALID_INTEREST_RATE,
      ErrorCode::INVALID_OPEN_INTEREST,
      ErrorCode::INVALID_MARGIN_MODE,
      ErrorCode::NO_POSITION_FOUND,
      ErrorCode::INVALID_UPDATE_MARGIN_DIRECTION,
      ErrorCode::ASSET_NOT_EXIST,
      ErrorCode::INVALID_CREATE_MARKET_PARAMETERS,
      ErrorCode::INVALID_ORDER_TYPE_FOR_MARKET,
      ErrorCode::INVALID_MARKET_TYPE,
      ErrorCode::INVALID_FUNDING_CLAMP,
      ErrorCode::INVALID_PERPS_MARKET_INDEX,
      ErrorCode::INVALID_ORDER_QUOTE_LIMIT,
      ErrorCode::INVALID_OPEN_INTEREST_LIMIT,
      ErrorCode::INVALID_MIN_BASE_AMOUNT,
      ErrorCode::INVALID_MIN_QUOTE_AMOUNT,
      ErrorCode::INVALID_MARGIN_FRACTION,
      ErrorCode::NOT_MARKET_OPERATOR,
      ErrorCode::MARKET_NOT_IN_TRADING_WINDOW,
      ErrorCode::PRICE_EXCEEDS_PAYOUT,
      ErrorCode::INVALID_SETTLEMENT_PRICE,
      ErrorCode::MARKET_SLOT_RELEASED_RECENTLY,
      ErrorCode::MARKET_ALREADY_STARTED,
      ErrorCode::PUBLIC_MARKET_INDEX_MISMATCH,
      ErrorCode::ORDER_BOOK_FROZEN,
      ErrorCode::INVALID_ORDER_INDEX,
      ErrorCode::INVALID_BASE_AMOUNT,
      ErrorCode::INVALID_PRICE,
      ErrorCode::INVALID_IS_ASK,
      ErrorCode::INVALID_ORDER_TYPE,
      ErrorCode::INVALID_ORDER_TIME_IN_FORCE,
      ErrorCode::INVALID_ORDER_AMOUNT,
      ErrorCode::INVALID_ORDER_OWNER,
      ErrorCode::EMPTY_ORDER,
      ErrorCode::INACTIVE_ORDER,
      ErrorCode::UNSUPPORTED_ORDER_TYPE,
      ErrorCode::INVALID_ORDER_EXPIRY,
      ErrorCode::ACCOUNT_HAS_A_QUEUED_CANCEL_ALL_ORDERS_REQUEST,
      ErrorCode::INVALID_CANCEL_ALL_TIME_IN_FORCE,
      ErrorCode::INVALID_CANCEL_ALL_TIME,
      ErrorCode::INCTIVE_ORDER,
      ErrorCode::ORDER_NOT_EXPIRED,
      ErrorCode::MAX_ORDERS_PER_ACCOUNT,
      ErrorCode::MAX_ORDERS_PER_ACCOUNT_PER_MARKET,
      ErrorCode::MAX_PENDING_ORDERS_PER_ACCOUNT,
      ErrorCode::MAX_PENDING_ORDERS_PER_ACCOUNT_PER_MARKET,
      ErrorCode::MAX_TWAP_ORDERS_IN_EXCHANGE,
      ErrorCode::MAX_CONDITIONAL_ORDERS_IN_EXCHANGE,
      ErrorCode::INVALID_ACCOUNT_HEALTH,
      ErrorCode::INVALID_LIQUIDATION_SIZE,
      ErrorCode::INVALID_LIQUIDATION_PRICE,
      ErrorCode::INSURANCE_FUND_CANNOT_BE_PARTIALLY_LIQUIDATED,
      ErrorCode::INVALID_CLIENT_ORDER_INDEX,
      ErrorCode::CLIENT_ORDER_INDEX_EXISTS,
      ErrorCode::INVALID_ORDER_TRIGGER_PRICE,
      ErrorCode::FAT_FINGER_PRICE,
      ErrorCode::PRICE_TOO_FAR_FROM_MARK_PRICE,
      ErrorCode::PRICE_TOO_FAR_FROM_TRIGGER,
      ErrorCode::INVALID_ORDER_TRIGGER_STATUS,
      ErrorCode::INVALID_ORDER_STATUS,
      ErrorCode::INVALID_REDUCE_ONLY_DIRECTION,
      ErrorCode::NOT_ENOUGH_ORDER_MARGIN,
      ErrorCode::INVALID_REDUCE_ONLY_MODE,
      ErrorCode::INVALID_GROUPING_TYPE,
      ErrorCode::INVALID_ORDER_GROUP_SIZE,
      ErrorCode::INVALID_ORDER_INFO,
      ErrorCode::INVALID_ACCOUNT_TYPE_FOR_SPOT_MARKET,
      ErrorCode::INVALID_MARKET_TYPE_FOR_L1_ORDER,
      ErrorCode::PUBLIC_POOL_NOT_ALLOWED_IN_ISOLATED_ONLY_MARKET,
      ErrorCode::MARGIN_MODE_CONFLICTS_WITH_MARKET,
      ErrorCode::INVALID_ORDER_ORDER_VERSION,
      ErrorCode::INVALID_ACCOUNT_TYPE_FOR_BINARY_OPTIONS_MARKET,
      ErrorCode::PRICE_TOO_FAR_FROM_INDEX_PRICE,
      ErrorCode::INVALID_ASSET_INDEX,
      ErrorCode::INVALID_ASSET_MARGIN_MODE,
      ErrorCode::ASSET_ALREADY_EXISTS,
      ErrorCode::ASSET_DOES_NOT_EXISTS,
      ErrorCode::ONLY_USDC_TRANSFER_SUPPORTED,
      ErrorCode::INVALID_EXTENSION_MULTIPLIER,
      ErrorCode::INVALID_MIN_TRANSFER_AMOUNT,
      ErrorCode::INVALID_MIN_WITHDRAWAL_AMOUNT,
      ErrorCode::ASSET_NOT_FOUND,
      ErrorCode::ASSET_SUPPLY_CAP_EXCEEDED,
      ErrorCode::DELEVERAGE_AGAINST_ITSELF,
      ErrorCode::DELEVERAGE_DOES_NOT_MATCH_LIQUIDATION_STATUS,
      ErrorCode::DELEVERAGE_WITH_OPEN_ORDERS,
      ErrorCode::INVALID_DELEVERAGE_SIZE,
      ErrorCode::INVALID_DELEVERAGE_PRICE,
      ErrorCode::INVALID_DELEVERAGE_SIDE,
      ErrorCode::INVALID_TIMESTAMPS,
      ErrorCode::INVALID_TIMESTAMP,
      ErrorCode::INVALID_RESOLUTION,
      ErrorCode::TIME_RANGE_EXCEEDS_LIMIT,
      ErrorCode::EXPORT_INVALID_TIMESTAMP_RANGE,
      ErrorCode::EXPORT_TIMESTAMP_REQUIRED,
      ErrorCode::EXPORT_NO_DATA_FOUND,
      ErrorCode::EXPORT_QUEUE_FULL,
      ErrorCode::EXPORT_INVALID_TYPE,
      ErrorCode::EXPORT_TIMESTAMP_RANGE_TOO_LARGE,
      ErrorCode::EXPORT_HISTORICAL_DISABLED,
      ErrorCode::EXPORT_PAYMENT_REQUIRED,
      ErrorCode::TOO_MANY_REQUEST,
      ErrorCode::TOO_MANY_SUBSCRIPTIONS,
      ErrorCode::TOO_MANY_DIFFERENT_ACCOUNTS,
      ErrorCode::TOO_MANY_CONNECTIONS,
      ErrorCode::TOO_MANY_L2_WITHDRAWALS,
      ErrorCode::TOO_MANY_FAST_WITHDRAWALS,
      ErrorCode::TOO_MANY_GASLESS_DEPOSITS,
      ErrorCode::FAST_WITHDRAW_IN_PROGRESS,
      ErrorCode::PERMISSION_FORBIDDEN,
      ErrorCode::NOT_FOUND,
      ErrorCode::INTERNAL,
      ErrorCode::WEBSOCKET_INVALID_JSON,
      ErrorCode::WEBSOCKET_INVALID_TYPE,
      ErrorCode::WEBSOCKET_NOT_SUBSCRIBED,
      ErrorCode::WEBSOCKET_ALREADY_SUBSCRIBED,
      ErrorCode::WEBSOCKET_FETCH_FAILED,
      ErrorCode::WEBSOCKET_INVALID_CHANNEL,
      ErrorCode::WEBSOCKET_NOT_SUPPORTED,
      ErrorCode::WEBSOCKET_INVALID_DATA,
      ErrorCode::WEBSOCKET_INVALID_ACCOUNT_TYPE,
      ErrorCode::WEBSOCKET_RATE_LIMIT,
      ErrorCode::WEBSOCKET_TOO_MANY_INFLIGHT,
      ErrorCode::WEBSOCKET_FAILED_TO_CONNECT,
      ErrorCode::WEBSOCKET_FAILED_TO_SUBSCRIBE,
      ErrorCode::WEBSOCKET_MESSAGE_TOO_LARGE,
      ErrorCode::REFERRAL_ALREADY_EXISTS,
      ErrorCode::REFERRAL_EXPIRED,
      ErrorCode::REFERRAL_ALREADY_USED,
      ErrorCode::REFERRAL_USER_HAS_ACCESS,
      ErrorCode::REFERRAL_USER_CANT_INVITE,
      ErrorCode::REFERRAL_INVALID,
      ErrorCode::REFERRAL_REQUIRED,
      ErrorCode::REFERRAL_KICKBACK_UPDATE,
      ErrorCode::REFERRAL_CODE_ALREADY_UPDATED,
      ErrorCode::REFERRAL_CODE_INVALID,
      ErrorCode::REFERRAL_ONLY_MAIN_ACCOUNT,
      ErrorCode::REFERRAL_CANNOT_USE_OWN_CODE,
      ErrorCode::REFERRAL_VOLUME_TOO_HIGH,
      ErrorCode::GUILD_CREATION_NOT_ALLOWED,
      ErrorCode::GUILD_ALREADY_LEADER,
      ErrorCode::GUILD_ALREADY_MEMBER,
      ErrorCode::GUILD_NAME_INVALID,
      ErrorCode::GUILD_NAME_TAKEN,
      ErrorCode::GUILD_DESCRIPTION_TOO_LONG,
      ErrorCode::GUILD_NOT_MEMBER,
      ErrorCode::GUILD_NOT_LEADER,
      ErrorCode::GUILD_RENAME_COOLDOWN,
      ErrorCode::GUILD_NOT_EMPTY,
      ErrorCode::GUILD_NOT_ADMIN,
      ErrorCode::GUILD_JOIN_REQUESTS_OFF,
      ErrorCode::GUILD_JOIN_REQUEST_EXISTS,
      ErrorCode::GUILD_JOIN_REQUEST_MISSING,
      ErrorCode::GUILD_INVITE_MISSING,
      ErrorCode::GUILD_INVITE_EXPIRED,
      ErrorCode::GUILD_INVITE_EXISTS,
      ErrorCode::GUILD_TOO_MANY_INVITES,
      ErrorCode::GUILD_INVALID_ADDRESS,
      ErrorCode::GUILD_LEADER_CANNOT_LEAVE,
      ErrorCode::GUILD_TARGET_NOT_MEMBER,
      ErrorCode::GUILD_ROLE_NOT_ALLOWED,
      ErrorCode::GUILD_FULL,
      ErrorCode::GUILD_MAX_MEMBERS_TOO_LOW,
      ErrorCode::GUILD_DUEL_NOT_FOUND,
      ErrorCode::GUILD_DUEL_ALREADY_ACTIVE,
      ErrorCode::GUILD_DUEL_TARGET_BUSY,
      ErrorCode::GUILD_DUEL_SELF,
      ErrorCode::GUILD_DUEL_NOT_YOUR_TURN,
      ErrorCode::GUILD_DUEL_OFFER_STALE,
      ErrorCode::GUILD_DUEL_INVALID_TERMS,
      ErrorCode::GUILD_DUEL_BAD_STATUS,
      ErrorCode::GUILD_DUEL_INVALID_STAKE,
      ErrorCode::GUILD_DUEL_MEMO_MISMATCH,
      ErrorCode::GUILD_DUEL_STAKE_EXISTS,
      ErrorCode::GUILD_DUEL_STAKE_TX_NOT_FOUND,
      ErrorCode::GUILD_DUEL_DISABLED,
      ErrorCode::GUILD_DUEL_IN_PROGRESS,
      ErrorCode::GUILD_DUEL_REFUND_QUEUED,
      ErrorCode::GUILD_DUEL_ROSTER_TOO_SMALL,
      ErrorCode::GUILD_DUEL_CHALLENGE_PENDING,
      ErrorCode::GUILD_DUEL_TOO_MANY_OUTGOING,
      ErrorCode::GUILD_BUSY,
      ErrorCode::BLACKLIST_BLOCKS_ACTION,
      ErrorCode::ENCOURAGE_PREMIUM,
      ErrorCode::API_TOKEN_EXPIRY_BEFORE_MIN_ALLOWED,
      ErrorCode::API_TOKEN_EXPIRY_AFTER_MAX_ALLOWED,
      ErrorCode::API_TOKEN_MAX_TOKENS_EXCEEDED,
      ErrorCode::API_TOKEN_CUSTOM_SCOPES_NOT_SUPPORTED,
      ErrorCode::API_TOKEN_NOT_FOUND,
      ErrorCode::API_TOKEN_ALREADY_REVOKED,
      ErrorCode::API_TOKEN_NAME_EMPTY,
      ErrorCode::API_TOKEN_NAME_TOO_LONG,
      ErrorCode::API_TOKEN_NAME_INVALID_CHARS,
      ErrorCode::TIER_CHANGE_IN_PROGRESS,
      ErrorCode::TIER_CHANGE_INVALID_TIER,
      ErrorCode::TIER_CHANGE_SAME_TIER,
      ErrorCode::TIER_CHANGE_TOO_MANY_REQUEST,
      ErrorCode::MAKER_ONLY_KEY_NON_MAKER_TX,
      ErrorCode::MAKER_ONLY_CHANGE_TOO_FREQUENT,
      ErrorCode::MAKER_ONLY_KEY_REQUIRES_PREMIUM,
      ErrorCode::TIER_CHANGE_TOO_MANY_SUB_ACCOUNTS,
      ErrorCode::TIER_CHANGE_FORCE_PREMIUM,
      ErrorCode::TIER_INTEGRATOR_FEE_REQUIRED,
      ErrorCode::RFQ_NOT_FOUND,
      ErrorCode::RFQ_INVALID_MARKET_INDEX,
      ErrorCode::RFQ_INVALID_BASE_AMOUNT,
      ErrorCode::RFQ_INSUFFICIENT_BALANCE,
      ErrorCode::RFQ_NOT_WHITELISTED,
      ErrorCode::RFQ_ALREADY_CLOSED,
      ErrorCode::RFQ_INVALID_STATUS_TRANSITION,
      ErrorCode::RFQ_NOT_OWNER,
      ErrorCode::RFQ_LOCKED,
      ErrorCode::RFQ_INVALID_QUOTE_AMOUNT,
      ErrorCode::RFQ_MISSING_AMOUNT,
      ErrorCode::RFQ_ACTIVE_EXISTS,
      ErrorCode::BUY_VOLUME_QUOTA_DISABLED,
      ErrorCode::BUY_VOLUME_QUOTA_INVALID_AMOUNT,
      ErrorCode::BUY_VOLUME_QUOTA_PAYMENT,
      ErrorCode::BUY_VOLUME_QUOTA_DESTINATION,
      ErrorCode::BUY_VOLUME_QUOTA_OVER_CAP,
      ErrorCode::BUY_VOLUME_QUOTA_NOT_ENFORCED,
      ErrorCode::BUY_VOLUME_QUOTA_BELOW_MINIMUM,
      ErrorCode::BUY_VOLUME_QUOTA_PAYMENT_FAILED,
      ErrorCode::BUY_VOLUME_QUOTA_PAYMENT_PENDING,
      ErrorCode::BUY_VOLUME_QUOTA_ALREADY_CREDITED,
      ErrorCode::BUY_VOLUME_QUOTA_UNKNOWN_PURCHASE,
      ErrorCode::API_KEY_EXPIRED,
      ErrorCode::API_KEY_MARKET_NOT_ALLOWED,
      ErrorCode::API_KEY_ACTION_NOT_ALLOWED,
      ErrorCode::API_KEY_RESTRICTION_STALE,
      ErrorCode::API_KEY_RESTRICTION_KEY_CHANGED,
      ErrorCode::API_KEY_IP_NOT_ALLOWED,
    ];

    let mut seen = std::collections::BTreeSet::new();
    assert!(seen.insert(ErrorCode::ZERO.get()));
    assert!(seen.insert(ErrorCode::OK.get()));

    let mut prev = ErrorCode::OK.get();
    for code in documented {
      let raw = code.get();
      assert!(seen.insert(raw), "duplicate ErrorCode numeric value: {raw}");
      assert!(
        raw > prev,
        "ErrorCode constants must be sorted in ascending numeric order: {prev} followed by {raw}"
      );
      assert!(!code.is_ok());
      prev = raw;
    }
    assert_eq!(seen.len(), 374);

    for unlisted in [-1_i32, 20002, 29999, 71007, 99999] {
      assert!(!seen.contains(&unlisted));
      let code = ErrorCode::new(unlisted);
      assert_eq!(code.get(), unlisted);
      assert_eq!(ErrorCode::from(unlisted), code);
      assert_eq!(i32::from(code), unlisted);
      assert!(!code.is_ok());
      assert_eq!(std::format!("{code}"), std::format!("{unlisted}"));

      #[cfg(feature = "serde")]
      {
        let json = std::format!("{unlisted}");
        let decoded: ErrorCode = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, code);
        assert_eq!(decoded.get(), unlisted);
        assert_eq!(serde_json::to_string(&decoded).unwrap(), json);
      }

      #[cfg(all(
        feature = "serde",
        any(feature = "std", feature = "alloc"),
        target_has_atomic = "ptr"
      ))]
      {
        let payload = std::format!(r#"{{"code":{unlisted},"message":"unlisted error code"}}"#);
        let api_err: super::error::ApiError = serde_json::from_str(&payload).unwrap();
        assert_eq!(api_err.code(), code);
        assert_eq!(api_err.code().get(), unlisted);
        assert_eq!(api_err.message(), "unlisted error code");
      }
    }
  }
}
