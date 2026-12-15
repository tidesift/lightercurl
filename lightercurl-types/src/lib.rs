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
    enums::{CandleResolution, ErrorCode, KeyType, MarginMode, OrderType, TimeInForce, TxType},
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
    assert_eq!(Decimal::from_scaled_u32(100, 2).unwrap(), Decimal::ONE);
    assert_eq!(
      price.checked_add(Decimal::ONE).unwrap(),
      Decimal::from_str("1491.50").unwrap()
    );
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
    assert_eq!(TxType::from_code(14), TxType::L2CreateOrder);
    assert_eq!(TxType::L2ChangeEcdsaPubKey.as_code(), 54);
    assert_eq!(TxType::from_code(200), TxType::Unknown(200));
    assert!(TxType::from_code(200).is_unknown());
    assert_eq!(TxType::from_code(200).unwrap_unknown(), 200);
    assert_eq!(std::format!("{}", TxType::L2CreateOrder), "14");

    assert_eq!(OrderType::from_tx_code(0).unwrap(), OrderType::Limit);
    assert_eq!(
      OrderType::from_str("stop-loss-limit").unwrap(),
      OrderType::StopLossLimit
    );
    assert_eq!(TimeInForce::from_tx_code(2).unwrap(), TimeInForce::PostOnly);
    assert_eq!(TimeInForce::Unknown.as_tx_code(), None);
    assert_eq!(
      CandleResolution::from_str("15m").unwrap(),
      CandleResolution::FifteenMinutes
    );
    assert_eq!(KeyType::try_from(1).unwrap(), KeyType::Ecdsa);
    assert_eq!(MarginMode::try_from(0).unwrap(), MarginMode::Cross);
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
