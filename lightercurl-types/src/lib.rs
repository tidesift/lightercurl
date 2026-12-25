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
      AccountTradingMode, AssetRouteType, CancelAllTimeInForce, CandleResolution, ErrorCode,
      GroupingType, KeyType, L2TxAttributeType, MarginMode, MarginUpdateDirection, MarketOutcome,
      OrderType, PositionSign, RfqDirection, SelfTradeBehavior, SelfTradeEquality, SettlementType,
      TimeInForce, TxStatus, TxType,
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
