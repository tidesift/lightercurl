//! Protocol enumerations and numeric error codes for Lighter's REST, transaction, and WebSocket APIs.

use core::{fmt, str::FromStr};

use derive_more::{Display, From, Into, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::error::ParseEnumError;

#[cfg(feature = "serde")]
macro_rules! impl_int_enum_serde {
  ($ty:ty, $prim:ty, $expecting:literal) => {
    impl ::serde::Serialize for $ty {
      #[inline]
      fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
      where
        S: ::serde::Serializer,
      {
        <$prim as ::serde::Serialize>::serialize(&self.as_code(), serializer)
      }
    }

    impl<'de> ::serde::Deserialize<'de> for $ty {
      fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
      where
        D: ::serde::Deserializer<'de>,
      {
        struct IntVisitor;

        impl ::serde::de::Visitor<'_> for IntVisitor {
          type Value = $ty;

          fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            formatter.write_str($expecting)
          }

          fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
          where
            E: ::serde::de::Error,
          {
            let code = <$prim>::try_from(value)
              .map_err(|_| E::custom(format_args!("out-of-range integer {value}")))?;
            <$ty>::try_from(code).map_err(|_| E::custom(format_args!("unknown code {code}")))
          }

          fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
          where
            E: ::serde::de::Error,
          {
            let code = <$prim>::try_from(value)
              .map_err(|_| E::custom(format_args!("out-of-range integer {value}")))?;
            <$ty>::try_from(code).map_err(|_| E::custom(format_args!("unknown code {code}")))
          }
        }

        deserializer.deserialize_i64(IntVisitor)
      }
    }
  };
}

/// Lighter API numeric status / error code (`code` field in REST and WebSocket responses).
///
/// Code `200` indicates acceptance/success; `0` appears on legacy nested account records; codes
/// `20001..=71006` identify business and restriction errors. Match on numeric constants rather than
/// message strings because wording can vary across deployments.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ErrorCode(i32);

impl ErrorCode {
  /// Nested item default code (`0`).
  pub const ZERO: Self = Self(0);
  /// Standard success / acceptance code (`200`).
  pub const OK: Self = Self(200);
  /// Invalid request parameter (`20001`).
  pub const INVALID_PARAM: Self = Self(20001);
  /// Order book does not exist or is delisted (`20008`).
  pub const INACTIVE_ORDER_BOOK: Self = Self(20008);
  /// Invalid pagination cursor (`20009`).
  pub const INVALID_CURSOR: Self = Self(20009);
  /// Invalid transaction expiration timestamp (`20011`).
  pub const INVALID_EXPIRE_TIME: Self = Self(20011);
  /// Input exceeds maximum length (`20012`).
  pub const TOO_LONG_INPUT: Self = Self(20012);
  /// Invalid or expired auth token (`20013`).
  pub const INVALID_AUTH: Self = Self(20013);
  /// Account not found (`21100`).
  pub const ACCOUNT_NOT_FOUND: Self = Self(21100);
  /// Account nonce not found (`21101`).
  pub const ACCOUNT_NONCE_NOT_FOUND: Self = Self(21101);
  /// Invalid account index (`21102`).
  pub const INVALID_ACCOUNT_INDEX: Self = Self(21102);
  /// Invalid nonce (`21104`).
  pub const INVALID_NONCE: Self = Self(21104);
  /// Batch transaction nonces are not strictly increasing (`21105`).
  pub const NON_INCREASING_NONCE: Self = Self(21105);
  /// API key not found (`21109`).
  pub const API_KEY_NOT_FOUND: Self = Self(21109);
  /// Invalid API key index (`21110`).
  pub const INVALID_API_KEY_INDEX: Self = Self(21110);
  /// Invalid transaction signature (`21120`).
  pub const INVALID_SIGNATURE: Self = Self(21120);
  /// Transaction not found (`21500`).
  pub const TX_NOT_FOUND: Self = Self(21500);
  /// Invalid `tx_info` payload (`21501`).
  pub const INVALID_TX_INFO: Self = Self(21501);
  /// Too many pending transactions (`21506`).
  pub const TOO_MANY_TXS: Self = Self(21506);
  /// Maximum 50 transactions allowed per batch (`21514`).
  pub const MAX_BATCH_TX: Self = Self(21514);
  /// Order book is frozen (`21638`).
  pub const ORDER_BOOK_FROZEN: Self = Self(21638);
  /// Duplicate client order index (`21728`).
  pub const CLIENT_ORDER_INDEX_EXISTS: Self = Self(21728);
  /// Not enough margin to create the order (`21739`).
  pub const NOT_ENOUGH_ORDER_MARGIN: Self = Self(21739);
  /// API key restriction: key expired (`71001`).
  pub const API_KEY_EXPIRED: Self = Self(71001);
  /// API key restriction: market not allowed (`71002`).
  pub const API_KEY_MARKET_NOT_ALLOWED: Self = Self(71002);
  /// API key restriction: action not allowed (`71003`).
  pub const API_KEY_ACTION_NOT_ALLOWED: Self = Self(71003);
  /// API key restriction: IP address not allowed (`71006`).
  pub const API_KEY_IP_NOT_ALLOWED: Self = Self(71006);

  /// Creates an `ErrorCode` from a raw `i32`.
  #[inline]
  pub const fn new(code: i32) -> Self {
    Self(code)
  }

  /// Returns the raw numeric code.
  #[inline]
  pub const fn get(self) -> i32 {
    self.0
  }

  /// Returns `true` if `self == ErrorCode::OK` (`200`).
  #[inline]
  pub const fn is_ok(self) -> bool {
    self.0 == 200
  }
}

/// Lighter transaction type discriminant (`tx_type` in `sendTx`, `EnrichedTx`, and `account_tx`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum TxType {
  /// Empty placeholder transaction (`0`).
  Empty,
  /// L1 deposit (`1`).
  L1Deposit,
  /// L1 change Schnorr public key (`2`).
  L1ChangePubKey,
  /// L1 create market (`3`).
  L1CreateMarket,
  /// L1 update market (`4`).
  L1UpdateMarket,
  /// L1 cancel all orders (`5`).
  L1CancelAllOrders,
  /// L1 withdraw (`6`).
  L1Withdraw,
  /// L1 create order (`7`).
  L1CreateOrder,
  /// L2 change Schnorr public key (`8`).
  L2ChangePubKey,
  /// L2 create sub-account (`9`).
  L2CreateSubAccount,
  /// L2 create public pool (`10`).
  L2CreatePublicPool,
  /// L2 update public pool (`11`).
  L2UpdatePublicPool,
  /// L2 transfer (`12`).
  L2Transfer,
  /// L2 withdraw (`13`).
  L2Withdraw,
  /// L2 create order (`14`).
  L2CreateOrder,
  /// L2 cancel order (`15`).
  L2CancelOrder,
  /// L2 cancel all orders (`16`).
  L2CancelAllOrders,
  /// L2 modify order (`17`).
  L2ModifyOrder,
  /// L2 mint public pool shares (`18`).
  L2MintShares,
  /// L2 burn public pool shares (`19`).
  L2BurnShares,
  /// L2 update leverage (`20`).
  L2UpdateLeverage,
  /// Sequencer internal claim order (`21`).
  InternalClaimOrder,
  /// Sequencer internal cancel order (`22`).
  InternalCancelOrder,
  /// Sequencer internal deleverage (`23`).
  InternalDeleverage,
  /// Sequencer internal exit position (`24`).
  InternalExitPosition,
  /// Sequencer internal cancel all orders (`25`).
  InternalCancelAllOrders,
  /// Sequencer internal liquidate position (`26`).
  InternalLiquidatePosition,
  /// Sequencer internal create order (`27`).
  InternalCreateOrder,
  /// L2 create grouped orders (OTO / OCO / OTOCO) (`28`).
  L2CreateGroupedOrders,
  /// L2 update isolated margin (`29`).
  L2UpdateMargin,
  /// L1 burn shares (`30`).
  L1BurnShares,
  /// L1 register asset (`31`).
  L1RegisterAsset,
  /// L1 update asset (`32`).
  L1UpdateAsset,
  /// L2 create staking pool (`33`).
  L2CreateStakingPool,
  /// L2 stake assets (`35`).
  L2StakeAssets,
  /// L2 unstake assets (`36`).
  L2UnstakeAssets,
  /// L1 unstake assets (`37`).
  L1UnstakeAssets,
  /// L1 set system config (`38`).
  L1SetSystemConfig,
  /// L2 force burn shares (`40`).
  L2ForceBurnShares,
  /// L2 update account trading mode config (`41`).
  L2UpdateAccountConfig,
  /// L2 update account asset margin config (`42`).
  L2UpdateAccountAssetConfig,
  /// L2 strategy transfer (`43`).
  L2StrategyTransfer,
  /// L2 update market config (`44`).
  L2UpdateMarketConfig,
  /// L2 approve integrator (`45`).
  L2ApproveIntegrator,
  /// Binary options operator create market (`49`).
  BinaryOptionsOperatorCreateMarket,
  /// Binary options operator settle market (`50`).
  BinaryOptionsOperatorSettleMarket,
  /// Binary options operator update market (`52`).
  BinaryOptionsOperatorUpdateMarket,
  /// L2 change secp256k1 ECDSA public key (`54`).
  L2ChangeEcdsaPubKey,
  /// Forward-compatible unknown transaction type code (rejected under `strict-serde`).
  Unknown(u8),
}

impl TxType {
  /// Returns the numeric wire transaction type code.
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Empty => 0,
      Self::L1Deposit => 1,
      Self::L1ChangePubKey => 2,
      Self::L1CreateMarket => 3,
      Self::L1UpdateMarket => 4,
      Self::L1CancelAllOrders => 5,
      Self::L1Withdraw => 6,
      Self::L1CreateOrder => 7,
      Self::L2ChangePubKey => 8,
      Self::L2CreateSubAccount => 9,
      Self::L2CreatePublicPool => 10,
      Self::L2UpdatePublicPool => 11,
      Self::L2Transfer => 12,
      Self::L2Withdraw => 13,
      Self::L2CreateOrder => 14,
      Self::L2CancelOrder => 15,
      Self::L2CancelAllOrders => 16,
      Self::L2ModifyOrder => 17,
      Self::L2MintShares => 18,
      Self::L2BurnShares => 19,
      Self::L2UpdateLeverage => 20,
      Self::InternalClaimOrder => 21,
      Self::InternalCancelOrder => 22,
      Self::InternalDeleverage => 23,
      Self::InternalExitPosition => 24,
      Self::InternalCancelAllOrders => 25,
      Self::InternalLiquidatePosition => 26,
      Self::InternalCreateOrder => 27,
      Self::L2CreateGroupedOrders => 28,
      Self::L2UpdateMargin => 29,
      Self::L1BurnShares => 30,
      Self::L1RegisterAsset => 31,
      Self::L1UpdateAsset => 32,
      Self::L2CreateStakingPool => 33,
      Self::L2StakeAssets => 35,
      Self::L2UnstakeAssets => 36,
      Self::L1UnstakeAssets => 37,
      Self::L1SetSystemConfig => 38,
      Self::L2ForceBurnShares => 40,
      Self::L2UpdateAccountConfig => 41,
      Self::L2UpdateAccountAssetConfig => 42,
      Self::L2StrategyTransfer => 43,
      Self::L2UpdateMarketConfig => 44,
      Self::L2ApproveIntegrator => 45,
      Self::BinaryOptionsOperatorCreateMarket => 49,
      Self::BinaryOptionsOperatorSettleMarket => 50,
      Self::BinaryOptionsOperatorUpdateMarket => 52,
      Self::L2ChangeEcdsaPubKey => 54,
      Self::Unknown(code) => code,
    }
  }

  /// Decodes a numeric transaction type code into a `TxType`.
  #[inline]
  pub const fn from_code(code: u8) -> Self {
    match code {
      0 => Self::Empty,
      1 => Self::L1Deposit,
      2 => Self::L1ChangePubKey,
      3 => Self::L1CreateMarket,
      4 => Self::L1UpdateMarket,
      5 => Self::L1CancelAllOrders,
      6 => Self::L1Withdraw,
      7 => Self::L1CreateOrder,
      8 => Self::L2ChangePubKey,
      9 => Self::L2CreateSubAccount,
      10 => Self::L2CreatePublicPool,
      11 => Self::L2UpdatePublicPool,
      12 => Self::L2Transfer,
      13 => Self::L2Withdraw,
      14 => Self::L2CreateOrder,
      15 => Self::L2CancelOrder,
      16 => Self::L2CancelAllOrders,
      17 => Self::L2ModifyOrder,
      18 => Self::L2MintShares,
      19 => Self::L2BurnShares,
      20 => Self::L2UpdateLeverage,
      21 => Self::InternalClaimOrder,
      22 => Self::InternalCancelOrder,
      23 => Self::InternalDeleverage,
      24 => Self::InternalExitPosition,
      25 => Self::InternalCancelAllOrders,
      26 => Self::InternalLiquidatePosition,
      27 => Self::InternalCreateOrder,
      28 => Self::L2CreateGroupedOrders,
      29 => Self::L2UpdateMargin,
      30 => Self::L1BurnShares,
      31 => Self::L1RegisterAsset,
      32 => Self::L1UpdateAsset,
      33 => Self::L2CreateStakingPool,
      35 => Self::L2StakeAssets,
      36 => Self::L2UnstakeAssets,
      37 => Self::L1UnstakeAssets,
      38 => Self::L1SetSystemConfig,
      40 => Self::L2ForceBurnShares,
      41 => Self::L2UpdateAccountConfig,
      42 => Self::L2UpdateAccountAssetConfig,
      43 => Self::L2StrategyTransfer,
      44 => Self::L2UpdateMarketConfig,
      45 => Self::L2ApproveIntegrator,
      49 => Self::BinaryOptionsOperatorCreateMarket,
      50 => Self::BinaryOptionsOperatorSettleMarket,
      52 => Self::BinaryOptionsOperatorUpdateMarket,
      54 => Self::L2ChangeEcdsaPubKey,
      other => Self::Unknown(other),
    }
  }
}

impl From<u8> for TxType {
  #[inline]
  fn from(code: u8) -> Self {
    Self::from_code(code)
  }
}

impl From<TxType> for u8 {
  #[inline]
  fn from(value: TxType) -> Self {
    value.as_code()
  }
}

#[cfg(feature = "serde")]
mod tx_type_serde {
  use core::fmt;
  use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};

  use super::TxType;

  impl Serialize for TxType {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_u8(self.as_code())
    }
  }

  impl<'de> Deserialize<'de> for TxType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct TxTypeVisitor;

      impl Visitor<'_> for TxTypeVisitor {
        type Value = TxType;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Lighter transaction type integer (0..=255)")
        }

        fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
        where
          E: serde::de::Error,
        {
          let code = u8::try_from(value)
            .map_err(|_| E::custom(format_args!("tx_type out of range: {value}")))?;
          let parsed = TxType::from_code(code);
          #[cfg(feature = "strict-serde")]
          if parsed.is_unknown() {
            return Err(E::custom(format_args!("unknown Lighter tx_type {code}")));
          }
          Ok(parsed)
        }

        fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
        where
          E: serde::de::Error,
        {
          let code = u8::try_from(value)
            .map_err(|_| E::custom(format_args!("tx_type out of range: {value}")))?;
          self.visit_u64(u64::from(code))
        }
      }

      deserializer.deserialize_u64(TxTypeVisitor)
    }
  }
}

/// Execution status of an L2 transaction (`status` in `EnrichedTx` and `account_tx`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum TxStatus {
  /// Transaction failed (`0`).
  Failed,
  /// Transaction is pending execution (`1`).
  Pending,
  /// Transaction executed (`2`).
  Executed,
  /// Transaction is pending final settlement state (`3`).
  PendingFinalState,
}

impl TxStatus {
  /// Returns the wire integer status code.
  #[inline]
  pub const fn as_code(self) -> i32 {
    match self {
      Self::Failed => 0,
      Self::Pending => 1,
      Self::Executed => 2,
      Self::PendingFinalState => 3,
    }
  }
}

impl TryFrom<i32> for TxStatus {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i32) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Failed),
      1 => Ok(Self::Pending),
      2 => Ok(Self::Executed),
      3 => Ok(Self::PendingFinalState),
      _ => Err(ParseEnumError::new("TxStatus")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(TxStatus, i32, "a Lighter transaction status (0..=3)");

/// Cryptographic key algorithm registered for an API key slot (`key_type`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum KeyType {
  /// Legacy 40-byte ECgFp5 Schnorr API key (`0`).
  Schnorr,
  /// Default 32-byte secp256k1 ECDSA API key (`1`).
  Ecdsa,
}

impl KeyType {
  /// Returns the wire integer key type (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Schnorr => 0,
      Self::Ecdsa => 1,
    }
  }
}

impl TryFrom<u8> for KeyType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Schnorr),
      1 => Ok(Self::Ecdsa),
      _ => Err(ParseEnumError::new("KeyType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  KeyType,
  u8,
  "a Lighter API key type (0 = Schnorr, 1 = ECDSA)"
);

/// Position margin mode (`margin_mode` integer in positions and `UpdateLeverage`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum MarginMode {
  /// Cross margin (`0`).
  Cross,
  /// Isolated margin (`1`).
  Isolated,
}

impl MarginMode {
  /// Returns the wire integer margin mode (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Cross => 0,
      Self::Isolated => 1,
    }
  }
}

impl TryFrom<u8> for MarginMode {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Cross),
      1 => Ok(Self::Isolated),
      _ => Err(ParseEnumError::new("MarginMode")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  MarginMode,
  u8,
  "a Lighter margin mode (0 = cross, 1 = isolated)"
);

/// Direction of an isolated-margin adjustment (`UpdateMargin`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum MarginUpdateDirection {
  /// Remove USDC from isolated margin (`0`).
  Remove,
  /// Add USDC to isolated margin (`1`).
  Add,
}

impl MarginUpdateDirection {
  /// Returns the wire integer direction (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Remove => 0,
      Self::Add => 1,
    }
  }
}

impl TryFrom<u8> for MarginUpdateDirection {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Remove),
      1 => Ok(Self::Add),
      _ => Err(ParseEnumError::new("MarginUpdateDirection")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  MarginUpdateDirection,
  u8,
  "a margin update direction (0 = remove, 1 = add)"
);

/// Account trading mode (`account_trading_mode` integer).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum AccountTradingMode {
  /// Classic / standard trading mode (`0`).
  Classic,
  /// Unified trading account mode (`1`).
  Unified,
}

impl AccountTradingMode {
  /// Returns the wire integer trading mode (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Classic => 0,
      Self::Unified => 1,
    }
  }
}

impl TryFrom<u8> for AccountTradingMode {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Classic),
      1 => Ok(Self::Unified),
      _ => Err(ParseEnumError::new("AccountTradingMode")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  AccountTradingMode,
  u8,
  "an account trading mode (0 = classic, 1 = unified)"
);

/// Signed position direction (`sign` integer: `-1` for short / NO, `1` for long / YES).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum PositionSign {
  /// Short perpetual position or NO/Down binary-options position (`-1`).
  Short,
  /// Long perpetual position or YES/Up binary-options position (`1`).
  Long,
}

impl PositionSign {
  /// Returns the wire integer sign (`-1` or `1`).
  #[inline]
  pub const fn as_code(self) -> i8 {
    match self {
      Self::Short => -1,
      Self::Long => 1,
    }
  }
}

impl TryFrom<i8> for PositionSign {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i8) -> Result<Self, Self::Error> {
    match value {
      -1 => Ok(Self::Short),
      1 => Ok(Self::Long),
      _ => Err(ParseEnumError::new("PositionSign")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(PositionSign, i8, "a position sign (-1 or 1)");

/// Grouped order execution type (`GroupingType` in `L2CreateGroupedOrders`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum GroupingType {
  /// Single/ungrouped (`0`).
  None,
  /// One-Triggers-the-Other (`1`).
  OneTriggersTheOther,
  /// One-Cancels-the-Other (`2`).
  OneCancelsTheOther,
  /// One-Triggers-a-One-Cancels-the-Other (`3`).
  OneTriggersAOneCancelsTheOther,
}

impl GroupingType {
  /// Returns the wire integer grouping code (`0..=3`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::None => 0,
      Self::OneTriggersTheOther => 1,
      Self::OneCancelsTheOther => 2,
      Self::OneTriggersAOneCancelsTheOther => 3,
    }
  }
}

impl TryFrom<u8> for GroupingType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::None),
      1 => Ok(Self::OneTriggersTheOther),
      2 => Ok(Self::OneCancelsTheOther),
      3 => Ok(Self::OneTriggersAOneCancelsTheOther),
      _ => Err(ParseEnumError::new("GroupingType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(GroupingType, u8, "a grouping type (0..=3)");

/// Time-in-force mode for `L2CancelAllOrders`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum CancelAllTimeInForce {
  /// Cancel all orders immediately (`0`).
  Immediate,
  /// Schedule a dead-man's-switch cancel-all at `Time` (`1`).
  Scheduled,
  /// Abort an existing scheduled cancel-all (`2`).
  AbortScheduled,
}

impl CancelAllTimeInForce {
  /// Returns the wire integer cancel-all time-in-force (`0..=2`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Immediate => 0,
      Self::Scheduled => 1,
      Self::AbortScheduled => 2,
    }
  }
}

impl TryFrom<u8> for CancelAllTimeInForce {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Immediate),
      1 => Ok(Self::Scheduled),
      2 => Ok(Self::AbortScheduled),
      _ => Err(ParseEnumError::new("CancelAllTimeInForce")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  CancelAllTimeInForce,
  u8,
  "a cancel-all time-in-force (0..=2)"
);

/// Asset routing destination/source in L2 transfers and withdrawals.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum AssetRouteType {
  /// Perpetual margin balance route (`0`).
  Perps,
  /// Spot asset balance route (`1`).
  Spot,
}

impl AssetRouteType {
  /// Returns the wire integer route type (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Perps => 0,
      Self::Spot => 1,
    }
  }
}

impl TryFrom<u8> for AssetRouteType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Perps),
      1 => Ok(Self::Spot),
      _ => Err(ParseEnumError::new("AssetRouteType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  AssetRouteType,
  u8,
  "an asset route type (0 = perps, 1 = spot)"
);

/// Self-trade prevention action (`AttributeTypeSelfTradeBehaviorMode = 6`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum SelfTradeBehavior {
  /// Cancel the resting maker order (`0`).
  ExpireMaker,
  /// Cancel the incoming taker order (`1`).
  ExpireTaker,
  /// Cancel both orders (`2`).
  CancelBoth,
  /// Reduce sizes symmetrically (`3`). Not allowed with [`SelfTradeEquality::MasterAccountIndex`].
  Reduce,
}

impl SelfTradeBehavior {
  /// Returns the wire integer behavior mode (`0..=3`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::ExpireMaker => 0,
      Self::ExpireTaker => 1,
      Self::CancelBoth => 2,
      Self::Reduce => 3,
    }
  }
}

impl TryFrom<u8> for SelfTradeBehavior {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::ExpireMaker),
      1 => Ok(Self::ExpireTaker),
      2 => Ok(Self::CancelBoth),
      3 => Ok(Self::Reduce),
      _ => Err(ParseEnumError::new("SelfTradeBehavior")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(SelfTradeBehavior, u8, "a self-trade behavior mode (0..=3)");

/// Self-trade account matching scope (`AttributeTypeSelfTradeEqualityMode = 7`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum SelfTradeEquality {
  /// Prevent self-trades within the same account/sub-account (`0`).
  AccountIndex,
  /// Prevent self-trades across all sub-accounts sharing a master account (`1`).
  MasterAccountIndex,
}

impl SelfTradeEquality {
  /// Returns the wire integer equality mode (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::AccountIndex => 0,
      Self::MasterAccountIndex => 1,
    }
  }
}

impl TryFrom<u8> for SelfTradeEquality {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::AccountIndex),
      1 => Ok(Self::MasterAccountIndex),
      _ => Err(ParseEnumError::new("SelfTradeEquality")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(SelfTradeEquality, u8, "a self-trade equality mode (0 or 1)");

/// Optional L2 transaction attribute key (`L2TxAttributes` map keys `1..=9`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, IsVariant)]
pub enum L2TxAttributeType {
  /// Integrator fee collector account index (`1`).
  IntegratorAccountIndex,
  /// Integrator taker fee in millionths (`2`).
  IntegratorTakerFee,
  /// Integrator maker fee in millionths (`3`).
  IntegratorMakerFee,
  /// Skip sequential nonce enforcement when set to `1` (`4`).
  SkipTxNonce,
  /// Target a single market ID in `CancelAllOrders` (`5`).
  CancelAllMarketIndex,
  /// Self-trade prevention behavior mode (`6`).
  SelfTradeBehaviorMode,
  /// Self-trade prevention equality scope (`7`).
  SelfTradeEqualityMode,
  /// Monotonic order version for modify/cancel ordering (`8`).
  OrderVersion,
  /// Revoke an API public key without L1 signature (`9`).
  RevokePubKeyWithoutL1Signature,
}

impl L2TxAttributeType {
  /// Returns the wire attribute type ID (`1..=9`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::IntegratorAccountIndex => 1,
      Self::IntegratorTakerFee => 2,
      Self::IntegratorMakerFee => 3,
      Self::SkipTxNonce => 4,
      Self::CancelAllMarketIndex => 5,
      Self::SelfTradeBehaviorMode => 6,
      Self::SelfTradeEqualityMode => 7,
      Self::OrderVersion => 8,
      Self::RevokePubKeyWithoutL1Signature => 9,
    }
  }
}

impl TryFrom<u8> for L2TxAttributeType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      1 => Ok(Self::IntegratorAccountIndex),
      2 => Ok(Self::IntegratorTakerFee),
      3 => Ok(Self::IntegratorMakerFee),
      4 => Ok(Self::SkipTxNonce),
      5 => Ok(Self::CancelAllMarketIndex),
      6 => Ok(Self::SelfTradeBehaviorMode),
      7 => Ok(Self::SelfTradeEqualityMode),
      8 => Ok(Self::OrderVersion),
      9 => Ok(Self::RevokePubKeyWithoutL1Signature),
      _ => Err(ParseEnumError::new("L2TxAttributeType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  L2TxAttributeType,
  u8,
  "an L2 transaction attribute type (1..=9)"
);

/// Binary-options settlement outcome (`outcome` integer).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum MarketOutcome {
  /// Unsettled or refunded (`0`).
  None,
  /// Settled No / Down (`1`).
  No,
  /// Settled Yes / Up (`2`).
  Yes,
}

impl MarketOutcome {
  /// Returns the wire integer outcome (`0..=2`).
  #[inline]
  pub const fn as_code(self) -> i32 {
    match self {
      Self::None => 0,
      Self::No => 1,
      Self::Yes => 2,
    }
  }
}

impl TryFrom<i32> for MarketOutcome {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i32) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::None),
      1 => Ok(Self::No),
      2 => Ok(Self::Yes),
      _ => Err(ParseEnumError::new("MarketOutcome")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(MarketOutcome, i32, "a binary-options outcome (0..=2)");

/// Binary-options settlement curve type (`settlement_type` integer).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum SettlementType {
  /// Discrete payout (`0`).
  Discrete,
  /// Continuous payout (`1`).
  Continuous,
}

impl SettlementType {
  /// Returns the wire integer settlement type (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> i32 {
    match self {
      Self::Discrete => 0,
      Self::Continuous => 1,
    }
  }
}

impl TryFrom<i32> for SettlementType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i32) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Discrete),
      1 => Ok(Self::Continuous),
      _ => Err(ParseEnumError::new("SettlementType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(SettlementType, i32, "a settlement type (0 or 1)");

/// RFQ trade direction (`-1` = redacted/hidden, `0` = sell, `1` = buy).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum RfqDirection {
  /// Direction redacted from non-requester (`-1`).
  Hidden,
  /// Sell (`0`).
  Sell,
  /// Buy (`1`).
  Buy,
}

impl RfqDirection {
  /// Returns the wire integer RFQ direction (`-1`, `0`, or `1`).
  #[inline]
  pub const fn as_code(self) -> i16 {
    match self {
      Self::Hidden => -1,
      Self::Sell => 0,
      Self::Buy => 1,
    }
  }
}

impl TryFrom<i16> for RfqDirection {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i16) -> Result<Self, Self::Error> {
    match value {
      -1 => Ok(Self::Hidden),
      0 => Ok(Self::Sell),
      1 => Ok(Self::Buy),
      _ => Err(ParseEnumError::new("RfqDirection")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(RfqDirection, i16, "an RFQ direction (-1, 0, or 1)");

/// Order type on Lighter (`type` string on REST/WS `Order`, plus numeric `tx_info` conversion).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[display("{}", self.as_str())]
pub enum OrderType {
  /// Limit order (`"limit"`, tx code `0`).
  Limit,
  /// Market order (`"market"`, tx code `1`).
  Market,
  /// Stop-loss market order (`"stop-loss"`, tx code `2`).
  StopLoss,
  /// Stop-loss limit order (`"stop-loss-limit"`, tx code `3`).
  StopLossLimit,
  /// Take-profit market order (`"take-profit"`, tx code `4`).
  TakeProfit,
  /// Take-profit limit order (`"take-profit-limit"`, tx code `5`).
  TakeProfitLimit,
  /// TWAP parent order (`"twap"`, tx code `6`).
  Twap,
  /// Internal TWAP child slice (`"twap-sub"`, tx code `7`).
  TwapSub,
  /// Internal liquidation order (`"liquidation"`, tx code `8`).
  Liquidation,
}

impl OrderType {
  /// Returns the canonical kebab-case wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Limit => "limit",
      Self::Market => "market",
      Self::StopLoss => "stop-loss",
      Self::StopLossLimit => "stop-loss-limit",
      Self::TakeProfit => "take-profit",
      Self::TakeProfitLimit => "take-profit-limit",
      Self::Twap => "twap",
      Self::TwapSub => "twap-sub",
      Self::Liquidation => "liquidation",
    }
  }

  /// Returns the numeric code used inside signed `L2CreateOrder` transactions (`0..=8`).
  #[inline]
  pub const fn as_tx_code(self) -> u8 {
    match self {
      Self::Limit => 0,
      Self::Market => 1,
      Self::StopLoss => 2,
      Self::StopLossLimit => 3,
      Self::TakeProfit => 4,
      Self::TakeProfitLimit => 5,
      Self::Twap => 6,
      Self::TwapSub => 7,
      Self::Liquidation => 8,
    }
  }

  /// Decodes a signed `L2CreateOrder` numeric order type (`0..=8`).
  #[inline]
  pub const fn from_tx_code(code: u8) -> Result<Self, ParseEnumError> {
    match code {
      0 => Ok(Self::Limit),
      1 => Ok(Self::Market),
      2 => Ok(Self::StopLoss),
      3 => Ok(Self::StopLossLimit),
      4 => Ok(Self::TakeProfit),
      5 => Ok(Self::TakeProfitLimit),
      6 => Ok(Self::Twap),
      7 => Ok(Self::TwapSub),
      8 => Ok(Self::Liquidation),
      _ => Err(ParseEnumError::new("OrderType")),
    }
  }
}

impl FromStr for OrderType {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "limit" => Ok(Self::Limit),
      "market" => Ok(Self::Market),
      "stop-loss" => Ok(Self::StopLoss),
      "stop-loss-limit" => Ok(Self::StopLossLimit),
      "take-profit" => Ok(Self::TakeProfit),
      "take-profit-limit" => Ok(Self::TakeProfitLimit),
      "twap" => Ok(Self::Twap),
      "twap-sub" => Ok(Self::TwapSub),
      "liquidation" => Ok(Self::Liquidation),
      _ => Err(ParseEnumError::new("OrderType")),
    }
  }
}

/// Order time-in-force (`time_in_force` string on REST/WS `Order`, plus numeric tx code).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[display("{}", self.as_str())]
pub enum TimeInForce {
  /// Immediate-or-Cancel (`"immediate-or-cancel"`, tx code `0`).
  #[cfg_attr(feature = "serde", serde(rename = "immediate-or-cancel"))]
  ImmediateOrCancel,
  /// Good-Till-Time (`"good-till-time"`, tx code `1`).
  #[cfg_attr(feature = "serde", serde(rename = "good-till-time"))]
  GoodTillTime,
  /// Post-Only maker limit (`"post-only"`, tx code `2`).
  #[cfg_attr(feature = "serde", serde(rename = "post-only"))]
  PostOnly,
  /// Unknown time-in-force reported by the API (`"Unknown"`).
  #[cfg_attr(feature = "serde", serde(rename = "Unknown"))]
  Unknown,
}

impl TimeInForce {
  /// Returns the wire string representation.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::ImmediateOrCancel => "immediate-or-cancel",
      Self::GoodTillTime => "good-till-time",
      Self::PostOnly => "post-only",
      Self::Unknown => "Unknown",
    }
  }

  /// Returns the numeric code used inside signed `L2CreateOrder` transactions (`0..=2`), or `None` for `Unknown`.
  #[inline]
  pub const fn as_tx_code(self) -> Option<u8> {
    match self {
      Self::ImmediateOrCancel => Some(0),
      Self::GoodTillTime => Some(1),
      Self::PostOnly => Some(2),
      Self::Unknown => None,
    }
  }

  /// Decodes a signed `L2CreateOrder` numeric time-in-force (`0..=2`).
  #[inline]
  pub const fn from_tx_code(code: u8) -> Result<Self, ParseEnumError> {
    match code {
      0 => Ok(Self::ImmediateOrCancel),
      1 => Ok(Self::GoodTillTime),
      2 => Ok(Self::PostOnly),
      _ => Err(ParseEnumError::new("TimeInForce")),
    }
  }
}

/// Lifecycle status of an order (`status` on REST/WS `Order`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[display("{}", self.as_str())]
pub enum OrderStatus {
  /// Order registered and in progress (`"in-progress"`).
  InProgress,
  /// Conditional order pending trigger (`"pending"`).
  Pending,
  /// Resting active limit order (`"open"`).
  Open,
  /// Completely filled (`"filled"`).
  Filled,
  /// Canceled by user (`"canceled"`).
  Canceled,
  /// Canceled because post-only order would have crossed (`"canceled-post-only"`).
  CanceledPostOnly,
  /// Canceled by reduce-only constraint (`"canceled-reduce-only"`).
  CanceledReduceOnly,
  /// Canceled because position is not allowed (`"canceled-position-not-allowed"`).
  CanceledPositionNotAllowed,
  /// Canceled due to insufficient margin (`"canceled-margin-not-allowed"`).
  CanceledMarginNotAllowed,
  /// Canceled due to excessive slippage (`"canceled-too-much-slippage"`).
  CanceledTooMuchSlippage,
  /// Canceled due to insufficient liquidity (`"canceled-not-enough-liquidity"`).
  CanceledNotEnoughLiquidity,
  /// Canceled by self-trade prevention (`"canceled-self-trade"`).
  CanceledSelfTrade,
  /// Canceled due to expiry (`"canceled-expired"`).
  CanceledExpired,
  /// Canceled by an OCO sibling fill (`"canceled-oco"`).
  CanceledOco,
  /// Canceled as a child of a canceled grouped order (`"canceled-child"`).
  CanceledChild,
  /// Canceled due to account liquidation (`"canceled-liquidation"`).
  CanceledLiquidation,
  /// Canceled due to invalid spot balance (`"canceled-invalid-balance"`).
  CanceledInvalidBalance,
}

impl OrderStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::InProgress => "in-progress",
      Self::Pending => "pending",
      Self::Open => "open",
      Self::Filled => "filled",
      Self::Canceled => "canceled",
      Self::CanceledPostOnly => "canceled-post-only",
      Self::CanceledReduceOnly => "canceled-reduce-only",
      Self::CanceledPositionNotAllowed => "canceled-position-not-allowed",
      Self::CanceledMarginNotAllowed => "canceled-margin-not-allowed",
      Self::CanceledTooMuchSlippage => "canceled-too-much-slippage",
      Self::CanceledNotEnoughLiquidity => "canceled-not-enough-liquidity",
      Self::CanceledSelfTrade => "canceled-self-trade",
      Self::CanceledExpired => "canceled-expired",
      Self::CanceledOco => "canceled-oco",
      Self::CanceledChild => "canceled-child",
      Self::CanceledLiquidation => "canceled-liquidation",
      Self::CanceledInvalidBalance => "canceled-invalid-balance",
    }
  }
}

/// Conditional trigger state of an order (`trigger_status`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[display("{}", self.as_str())]
pub enum TriggerStatus {
  /// Not a conditional order (`"na"`).
  Na,
  /// Ready to trigger (`"ready"`).
  Ready,
  /// Triggered by mark price (`"mark-price"`).
  MarkPrice,
  /// Triggered on TWAP schedule (`"twap"`).
  Twap,
  /// Triggered by parent order fill (`"parent-order"`).
  ParentOrder,
}

impl TriggerStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Na => "na",
      Self::Ready => "ready",
      Self::MarkPrice => "mark-price",
      Self::Twap => "twap",
      Self::ParentOrder => "parent-order",
    }
  }
}

/// Market product category used in order-book metadata (`market_type`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[display("{}", self.as_str())]
pub enum MarketType {
  /// Perpetual futures market (`"perp"`).
  Perp,
  /// Spot market (`"spot"`).
  Spot,
  /// Binary options market (`"binary_options"`).
  BinaryOptions,
}

impl MarketType {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Perp => "perp",
      Self::Spot => "spot",
      Self::BinaryOptions => "binary_options",
    }
  }
}

/// Market product category used in `Order` and `Trade` payloads (`market_kind`).
///
/// Differs from [`MarketType`] on the wire: `"perps"` / `"spot"` / `"bo"`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum MarketKind {
  /// Perpetual futures market (`"perps"`).
  Perps,
  /// Spot market (`"spot"`).
  Spot,
  /// Binary options market (`"bo"`).
  Bo,
}

impl MarketKind {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Perps => "perps",
      Self::Spot => "spot",
      Self::Bo => "bo",
    }
  }
}

/// Lifecycle status of a market (`status` on `OrderBook` and details).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[display("{}", self.as_str())]
pub enum MarketStatus {
  /// Market is inactive or delisted (`"inactive"`).
  Inactive,
  /// Market is open for trading (`"active"`).
  Active,
  /// Binary-options market waiting for settlement (`"waiting-for-settlement"`).
  WaitingForSettlement,
  /// Binary-options market currently settling (`"in-settlement"`).
  InSettlement,
  /// Binary-options market settled (`"settled"`).
  Settled,
}

impl MarketStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Inactive => "inactive",
      Self::Active => "active",
      Self::WaitingForSettlement => "waiting-for-settlement",
      Self::InSettlement => "in-settlement",
      Self::Settled => "settled",
    }
  }
}

/// Multi-asset collateral margin eligibility (`margin_mode` string on `Asset` and `AccountAsset`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[display("{}", self.as_str())]
pub enum AssetMarginMode {
  /// Not usable as margin (`"disabled"`).
  Disabled,
  /// Usable as multi-asset margin (`"enabled"`).
  Enabled,
  /// Index-priced only (`"priced_only"`).
  PricedOnly,
}

impl AssetMarginMode {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Disabled => "disabled",
      Self::Enabled => "enabled",
      Self::PricedOnly => "priced_only",
    }
  }
}

/// Trade execution kind (`type` on `Trade`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[display("{}", self.as_str())]
pub enum TradeType {
  /// Regular CLOB fill (`"trade"`).
  Trade,
  /// Liquidation execution (`"liquidation"`).
  Liquidation,
  /// Auto-deleverage execution (`"deleverage"`).
  Deleverage,
  /// Binary-options settlement record (`"market-settlement"`).
  MarketSettlement,
}

impl TradeType {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Trade => "trade",
      Self::Liquidation => "liquidation",
      Self::Deleverage => "deleverage",
      Self::MarketSettlement => "market-settlement",
    }
  }
}

/// Funding payment / position side (`direction` on `Funding`, `position_side` on `PositionFunding`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum FundingDirection {
  /// Long side (`"long"`).
  Long,
  /// Short side (`"short"`).
  Short,
}

impl FundingDirection {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Long => "long",
      Self::Short => "short",
    }
  }
}

/// Candlestick and funding interval resolution.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[display("{}", self.as_str())]
pub enum CandleResolution {
  /// 1 minute (`"1m"`).
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  OneMinute,
  /// 5 minutes (`"5m"`).
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  FiveMinutes,
  /// 15 minutes (`"15m"`).
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  FifteenMinutes,
  /// 30 minutes (`"30m"`).
  #[cfg_attr(feature = "serde", serde(rename = "30m"))]
  ThirtyMinutes,
  /// 1 hour (`"1h"`).
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  OneHour,
  /// 4 hours (`"4h"`).
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  FourHours,
  /// 12 hours (`"12h"`).
  #[cfg_attr(feature = "serde", serde(rename = "12h"))]
  TwelveHours,
  /// 1 day (`"1d"`).
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  OneDay,
  /// 1 week (`"1w"`).
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  OneWeek,
}

impl CandleResolution {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::OneMinute => "1m",
      Self::FiveMinutes => "5m",
      Self::FifteenMinutes => "15m",
      Self::ThirtyMinutes => "30m",
      Self::OneHour => "1h",
      Self::FourHours => "4h",
      Self::TwelveHours => "12h",
      Self::OneDay => "1d",
      Self::OneWeek => "1w",
    }
  }
}

impl FromStr for CandleResolution {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "1m" => Ok(Self::OneMinute),
      "5m" => Ok(Self::FiveMinutes),
      "15m" => Ok(Self::FifteenMinutes),
      "30m" => Ok(Self::ThirtyMinutes),
      "1h" => Ok(Self::OneHour),
      "4h" => Ok(Self::FourHours),
      "12h" => Ok(Self::TwelveHours),
      "1d" => Ok(Self::OneDay),
      "1w" => Ok(Self::OneWeek),
      _ => Err(ParseEnumError::new("CandleResolution")),
    }
  }
}

/// Deposit history item status (`deposit/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum DepositStatus {
  /// Deposit failed (`"failed"`).
  Failed,
  /// Deposit pending (`"pending"`).
  Pending,
  /// Deposit completed (`"completed"`).
  Completed,
  /// Deposit claimable (`"claimable"`).
  Claimable,
}

impl DepositStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Failed => "failed",
      Self::Pending => "pending",
      Self::Completed => "completed",
      Self::Claimable => "claimable",
    }
  }
}

/// Withdrawal history item status (`withdraw/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum WithdrawStatus {
  /// Withdrawal failed (`"failed"`).
  Failed,
  /// Withdrawal pending (`"pending"`).
  Pending,
  /// Withdrawal ready to claim on L1 (`"claimable"`).
  Claimable,
  /// Fast withdrawal refunded (`"refunded"`).
  Refunded,
  /// Withdrawal completed (`"completed"`).
  Completed,
}

impl WithdrawStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Failed => "failed",
      Self::Pending => "pending",
      Self::Claimable => "claimable",
      Self::Refunded => "refunded",
      Self::Completed => "completed",
    }
  }
}

/// Withdrawal settlement path (`withdraw/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum WithdrawType {
  /// Standard ZK-verified L1 withdrawal (`"secure"`).
  Secure,
  /// Fast-bridge withdrawal (`"fast"`).
  Fast,
}

impl WithdrawType {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Secure => "secure",
      Self::Fast => "fast",
    }
  }
}

/// Route name used in transfer history items (`from_route`, `to_route`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum TransferRoute {
  /// Spot balance route (`"spot"`).
  Spot,
  /// Perpetual margin route (`"perps"`).
  Perps,
}

impl TransferRoute {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Spot => "spot",
      Self::Perps => "perps",
    }
  }
}

/// Liquidation event kind (`type` on `Liquidation`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[display("{}", self.as_str())]
pub enum LiquidationType {
  /// Partial liquidation (`"partial"`).
  Partial,
  /// Auto-deleverage (`"deleverage"`).
  Deleverage,
}

impl LiquidationType {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Partial => "partial",
      Self::Deleverage => "deleverage",
    }
  }
}

/// L1 rollup proof batch lifecycle status reported by the Explorer API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[display("{}", self.as_str())]
pub enum BatchStatus {
  /// Batch data committed on L1 (`"committed"`).
  Committed,
  /// ZK proof verified on L1 (`"verified"`).
  Verified,
  /// Batch finalized/executed on L1 (`"executed"`).
  Executed,
  /// Batch verified with no L1 state exits to execute (`"nothing_to_execute"`).
  NothingToExecute,
}

impl BatchStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Committed => "committed",
      Self::Verified => "verified",
      Self::Executed => "executed",
      Self::NothingToExecute => "nothing_to_execute",
    }
  }
}

/// RFQ lifecycle status (`status` on `RfqEntry`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[display("{}", self.as_str())]
pub enum RfqStatus {
  /// Open for quotes (`"opened"`).
  Opened,
  /// Order created from quote (`"order_created"`).
  OrderCreated,
  /// Closed (`"closed"`).
  Closed,
}

impl RfqStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Opened => "opened",
      Self::OrderCreated => "order_created",
      Self::Closed => "closed",
    }
  }
}

/// RFQ market-maker response status (`status` on `RfqResponseEntry`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[display("{}", self.as_str())]
pub enum RfqResponseStatus {
  /// Market maker acknowledged the RFQ (`"acknowledged"`).
  Acknowledged,
  /// Liquidity provided (`"liquidity_provided"`).
  LiquidityProvided,
  /// Market maker declined (`"not_interested"`).
  NotInterested,
}

impl RfqResponseStatus {
  /// Returns the canonical wire string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Acknowledged => "acknowledged",
      Self::LiquidityProvided => "liquidity_provided",
      Self::NotInterested => "not_interested",
    }
  }
}

impl fmt::Display for TxType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.as_code())
  }
}
