//! Protocol enumerations and numeric error codes for Lighter's REST, transaction, and WebSocket APIs.

use core::{fmt, str::FromStr};

use derive_more::{Display, From, Into};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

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
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into, View,
)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ErrorCode(
  /// The raw numeric code.
  #[view(rename = code, get(rename = get))]
  i32,
);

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

  /// Returns `true` if `self == ErrorCode::OK` (`200`).
  #[inline]
  pub const fn is_ok(self) -> bool {
    self.0 == 200
  }
}

/// Lighter transaction type discriminant (`tx_type` in `sendTx`, `EnrichedTx`, and `account_tx`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline))
)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TimeInForce {
  /// Immediate-or-Cancel (`"immediate-or-cancel"`, tx code `0`).
  #[view(str = "immediate-or-cancel")]
  #[cfg_attr(feature = "serde", serde(rename = "immediate-or-cancel"))]
  ImmediateOrCancel,
  /// Good-Till-Time (`"good-till-time"`, tx code `1`).
  #[view(str = "good-till-time")]
  #[cfg_attr(feature = "serde", serde(rename = "good-till-time"))]
  GoodTillTime,
  /// Post-Only maker limit (`"post-only"`, tx code `2`).
  #[view(str = "post-only")]
  #[cfg_attr(feature = "serde", serde(rename = "post-only"))]
  PostOnly,
  /// Unknown time-in-force reported by the API (`"Unknown"`).
  #[view(str = "Unknown")]
  #[cfg_attr(feature = "serde", serde(rename = "Unknown"))]
  Unknown,
}

impl TimeInForce {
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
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

/// Conditional trigger state of an order (`trigger_status`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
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

/// Market product category used in order-book metadata (`market_type`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MarketType {
  /// Perpetual futures market (`"perp"`).
  Perp,
  /// Spot market (`"spot"`).
  Spot,
  /// Binary options market (`"binary_options"`).
  BinaryOptions,
}

/// Market product category used in `Order` and `Trade` payloads (`market_kind`).
///
/// Differs from [`MarketType`] on the wire: `"perps"` / `"spot"` / `"bo"`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum MarketKind {
  /// Perpetual futures market (`"perps"`).
  Perps,
  /// Spot market (`"spot"`).
  Spot,
  /// Binary options market (`"bo"`).
  Bo,
}

/// Lifecycle status of a market (`status` on `OrderBook` and details).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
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

/// Multi-asset collateral margin eligibility (`margin_mode` string on `Asset` and `AccountAsset`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum AssetMarginMode {
  /// Not usable as margin (`"disabled"`).
  Disabled,
  /// Usable as multi-asset margin (`"enabled"`).
  Enabled,
  /// Index-priced only (`"priced_only"`).
  PricedOnly,
}

/// Trade execution kind (`type` on `Trade`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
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

/// Funding payment / position side (`direction` on `Funding`, `position_side` on `PositionFunding`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum FundingDirection {
  /// Long side (`"long"`).
  Long,
  /// Short side (`"short"`).
  Short,
}

/// Candlestick and funding interval resolution.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CandleResolution {
  /// 1 minute (`"1m"`).
  #[view(str = "1m")]
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  OneMinute,
  /// 5 minutes (`"5m"`).
  #[view(str = "5m")]
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  FiveMinutes,
  /// 15 minutes (`"15m"`).
  #[view(str = "15m")]
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  FifteenMinutes,
  /// 30 minutes (`"30m"`).
  #[view(str = "30m")]
  #[cfg_attr(feature = "serde", serde(rename = "30m"))]
  ThirtyMinutes,
  /// 1 hour (`"1h"`).
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  OneHour,
  /// 4 hours (`"4h"`).
  #[view(str = "4h")]
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  FourHours,
  /// 12 hours (`"12h"`).
  #[view(str = "12h")]
  #[cfg_attr(feature = "serde", serde(rename = "12h"))]
  TwelveHours,
  /// 1 day (`"1d"`).
  #[view(str = "1d")]
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  OneDay,
  /// 1 week (`"1w"`).
  #[view(str = "1w")]
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  OneWeek,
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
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

/// Withdrawal history item status (`withdraw/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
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

/// Withdrawal settlement path (`withdraw/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum WithdrawType {
  /// Standard ZK-verified L1 withdrawal (`"secure"`).
  Secure,
  /// Fast-bridge withdrawal (`"fast"`).
  Fast,
}

/// Route name used in transfer history items (`from_route`, `to_route`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TransferRoute {
  /// Spot balance route (`"spot"`).
  Spot,
  /// Perpetual margin route (`"perps"`).
  Perps,
}

/// Liquidation event kind (`type` on `Liquidation`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum LiquidationType {
  /// Partial liquidation (`"partial"`).
  Partial,
  /// Auto-deleverage (`"deleverage"`).
  Deleverage,
}

/// L1 rollup proof batch lifecycle status reported by the Explorer API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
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

/// RFQ lifecycle status (`status` on `RfqEntry`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RfqStatus {
  /// Open for quotes (`"opened"`).
  Opened,
  /// Order created from quote (`"order_created"`).
  OrderCreated,
  /// Closed (`"closed"`).
  Closed,
}

/// RFQ market-maker response status (`status` on `RfqResponseEntry`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RfqResponseStatus {
  /// Market maker acknowledged the RFQ (`"acknowledged"`).
  Acknowledged,
  /// Liquidity provided (`"liquidity_provided"`).
  LiquidityProvided,
  /// Market maker declined (`"not_interested"`).
  NotInterested,
}

/// Volume quota purchase credit status (`status` on `RespBuyVolumeQuota`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum VolumeQuotaPurchaseStatus {
  /// Quota has been added to the target L1 address (`"credited"`).
  Credited,
  /// Transfer has not yet executed within the synchronous wait window (`"pending"`).
  Pending,
}

/// PnL leaderboard time window (`time_window` query parameter on `GET /api/v1/pnlLeaderboard`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LeaderboardTimeWindow {
  /// Rolling 24-hour window (`"24h"`).
  #[view(str = "24h")]
  #[cfg_attr(feature = "serde", serde(rename = "24h"))]
  TwentyFourHours,
  /// Rolling 7-day window (`"7d"`).
  #[view(str = "7d")]
  #[cfg_attr(feature = "serde", serde(rename = "7d"))]
  SevenDays,
  /// Rolling 30-day window (`"30d"`).
  #[view(str = "30d")]
  #[cfg_attr(feature = "serde", serde(rename = "30d"))]
  ThirtyDays,
  /// All-time window (`"all"`).
  #[default]
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
}

impl FromStr for LeaderboardTimeWindow {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "24h" => Ok(Self::TwentyFourHours),
      "7d" => Ok(Self::SevenDays),
      "30d" => Ok(Self::ThirtyDays),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("LeaderboardTimeWindow")),
    }
  }
}

/// Sort metric for `GET /api/v1/pnlLeaderboard` (`sort_by` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum PnlLeaderboardSortBy {
  /// Sort by realized/unrealized PnL (`"pnl"`).
  #[default]
  Pnl,
  /// Sort by return on investment (`"roi"`).
  Roi,
  /// Sort by trading volume (`"volume"`).
  Volume,
  /// Sort by account value (`"account_value"`).
  AccountValue,
  /// Sort by profitable streak (`"streak"`).
  Streak,
}

/// Execution role of an account on a fill (`role` on `AggregatedTrade` and `aggregatedTrades`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TradeRole {
  /// Resting maker order (`"maker"`).
  Maker,
  /// Crossing taker order (`"taker"`).
  Taker,
}

/// Role filter accepting `"all"`, `"maker"`, or `"taker"` (`export` and `trades` queries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TradeRoleFilter {
  /// Both maker and taker fills (`"all"`).
  #[default]
  All,
  /// Maker fills only (`"maker"`).
  Maker,
  /// Taker fills only (`"taker"`).
  Taker,
}

/// Fill kind returned inside `GET /api/v1/accountOrderFills` (`type` on `OrderFill`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum OrderFillType {
  /// Filled user order (`"order"`).
  Order,
  /// Auto-deleverage fill (`"deleverage"`).
  Deleverage,
  /// Binary-options market settlement fill (`"market-settlement"`).
  MarketSettlement,
}

/// Market category token accepted in `GET /api/v1/aggregatedTrades` (`market_type` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum MarketFilterKind {
  /// Perpetual futures markets (`"perp"`).
  Perp,
  /// Spot markets (`"spot"`).
  Spot,
  /// Binary-options markets (`"bo"`).
  Bo,
}

/// Record category requested from `GET /api/v1/export` (`type` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum ExportRecordType {
  /// Funding payment history (`"funding"`).
  Funding,
  /// Trade fill history (`"trade"`).
  Trade,
}

/// Side filter accepting `"all"`, `"long"`, or `"short"` (`export` and `positionFunding` queries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum ExportSideFilter {
  /// Both long and short sides (`"all"`).
  #[default]
  All,
  /// Long side only (`"long"`).
  Long,
  /// Short side only (`"short"`).
  Short,
}

/// Trade type filter accepting `"all"` or a specific [`TradeType`] (`export` and `trades` queries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum ExportTradeTypeFilter {
  /// All trade execution types (`"all"`).
  #[default]
  All,
  /// Regular CLOB fill (`"trade"`).
  Trade,
  /// Liquidation execution (`"liquidation"`).
  Liquidation,
  /// Auto-deleverage execution (`"deleverage"`).
  Deleverage,
  /// Binary-options settlement record (`"market-settlement"`).
  MarketSettlement,
}

/// CCTP bridge deposit progress status (`status` on `Deposit` from `GET /api/v1/deposit/latest`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum BridgeDepositStatus {
  /// Bridge deposit is in progress (`"pending"`).
  Pending,
  /// Bridge deposit has completed (`"completed"`).
  Completed,
}

/// CCTP bridge deposit stage (`step` on `Deposit` from `GET /api/v1/deposit/latest`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BridgeDepositStep {
  /// Stage `0`: waiting for deposit (`"0"`).
  #[view(str = "0")]
  #[cfg_attr(feature = "serde", serde(rename = "0"))]
  WaitingForDeposit,
  /// Stage `1`: deposited (`"1"`).
  #[view(str = "1")]
  #[cfg_attr(feature = "serde", serde(rename = "1"))]
  Deposited,
  /// Stage `2`: CCTP burn initiated (`"2"`).
  #[view(str = "2")]
  #[cfg_attr(feature = "serde", serde(rename = "2"))]
  CctpBurnInitiated,
  /// Stage `4`: fast bridge initiated (`"4"`).
  #[view(str = "4")]
  #[cfg_attr(feature = "serde", serde(rename = "4"))]
  FastBridgeInitiated,
  /// Stage `5`: fast bridge completed (`"5"`).
  #[view(str = "5")]
  #[cfg_attr(feature = "serde", serde(rename = "5"))]
  FastBridgeCompleted,
  /// Stage `6`: attestation ready (`"6"`).
  #[view(str = "6")]
  #[cfg_attr(feature = "serde", serde(rename = "6"))]
  AttestationReady,
  /// Stage `7`: claim initiated (`"7"`).
  #[view(str = "7")]
  #[cfg_attr(feature = "serde", serde(rename = "7"))]
  ClaimInitiated,
  /// Stage `8`: claim completed (`"8"`).
  #[view(str = "8")]
  #[cfg_attr(feature = "serde", serde(rename = "8"))]
  ClaimCompleted,
  /// Stage `9`: bridge completed (`"9"`).
  #[view(str = "9")]
  #[cfg_attr(feature = "serde", serde(rename = "9"))]
  BridgeCompleted,
}

impl FromStr for BridgeDepositStep {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "0" => Ok(Self::WaitingForDeposit),
      "1" => Ok(Self::Deposited),
      "2" => Ok(Self::CctpBurnInitiated),
      "4" => Ok(Self::FastBridgeInitiated),
      "5" => Ok(Self::FastBridgeCompleted),
      "6" => Ok(Self::AttestationReady),
      "7" => Ok(Self::ClaimInitiated),
      "8" => Ok(Self::ClaimCompleted),
      "9" => Ok(Self::BridgeCompleted),
      _ => Err(ParseEnumError::new("BridgeDepositStep")),
    }
  }
}

/// LIT fee-credit lease lifecycle status (`status` on `LeaseEntry` from `GET /api/v1/leases`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum LeaseStatus {
  /// Waiting for the lease fee payment (`"waiting_fee"`).
  WaitingFee,
  /// Lease is currently active (`"leased"`).
  Leased,
  /// Lease duration has elapsed (`"expired"`).
  Expired,
  /// Lease was canceled (`"canceled"`).
  Canceled,
}

/// Reporting period for `GET /api/v1/exchangeMetrics` (`period` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExchangeMetricPeriod {
  /// Trailing hour (`"h"`, supported for `tps`).
  #[view(str = "h")]
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  Hour,
  /// Trailing day (`"d"`, supported for `tps`).
  #[view(str = "d")]
  #[cfg_attr(feature = "serde", serde(rename = "d"))]
  Day,
  /// Trailing week (`"w"`).
  #[view(str = "w")]
  #[cfg_attr(feature = "serde", serde(rename = "w"))]
  Week,
  /// Trailing month (`"m"`).
  #[view(str = "m")]
  #[cfg_attr(feature = "serde", serde(rename = "m"))]
  Month,
  /// Trailing quarter (`"q"`).
  #[view(str = "q")]
  #[cfg_attr(feature = "serde", serde(rename = "q"))]
  Quarter,
  /// Trailing year (`"y"`).
  #[view(str = "y")]
  #[cfg_attr(feature = "serde", serde(rename = "y"))]
  Year,
  /// All-time history (`"all"`).
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
}

impl FromStr for ExchangeMetricPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "h" => Ok(Self::Hour),
      "d" => Ok(Self::Day),
      "w" => Ok(Self::Week),
      "m" => Ok(Self::Month),
      "q" => Ok(Self::Quarter),
      "y" => Ok(Self::Year),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("ExchangeMetricPeriod")),
    }
  }
}

/// Metric series selector for `GET /api/v1/exchangeMetrics` (`kind` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ExchangeMetricKind {
  /// Trading volume (`"volume"`).
  Volume,
  /// Maker fees collected (`"maker_fee"`).
  MakerFee,
  /// Taker fees collected (`"taker_fee"`).
  TakerFee,
  /// Liquidation fees collected (`"liquidation_fee"`).
  LiquidationFee,
  /// Number of trades executed (`"trade_count"`).
  TradeCount,
  /// Number of liquidations (`"liquidation_count"`).
  LiquidationCount,
  /// Liquidation trading volume (`"liquidation_volume"`).
  LiquidationVolume,
  /// Deposit inflows (`"inflow"`).
  Inflow,
  /// Withdrawal outflows (`"outflow"`).
  Outflow,
  /// Transfer fees collected (`"transfer_fee"`).
  TransferFee,
  /// Withdrawal fees collected (`"withdraw_fee"`).
  WithdrawFee,
  /// Aggregate open interest (`"open_interest"`).
  OpenInterest,
  /// Total registered accounts (`"account_count"`).
  AccountCount,
  /// Active accounts count (`"active_account_count"`).
  ActiveAccountCount,
  /// Transactions per second (`"tps"`).
  Tps,
  /// Buyback amount (`"buyback"`).
  Buyback,
  /// Buyback USDC value (`"buyback_usdc"`).
  BuybackUsdc,
  /// Integrator-attributed maker fees (`"attribution_maker_fee"`).
  AttributionMakerFee,
  /// Integrator-attributed taker fees (`"attribution_taker_fee"`).
  AttributionTakerFee,
}

/// Filter selector for `GET /api/v1/exchangeMetrics` (`filter` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExchangeMetricFilter {
  /// Restrict trade-related metrics to a single market symbol (`"byMarket"`).
  #[view(str = "byMarket")]
  #[cfg_attr(feature = "serde", serde(rename = "byMarket"))]
  ByMarket,
}

/// Reporting period for `GET /api/v1/executeStats` (`period` parameter and response field).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExecuteStatsPeriod {
  /// Trailing day (`"d"`).
  #[view(str = "d")]
  #[cfg_attr(feature = "serde", serde(rename = "d"))]
  Day,
  /// Trailing week (`"w"`).
  #[view(str = "w")]
  #[cfg_attr(feature = "serde", serde(rename = "w"))]
  Week,
  /// Trailing month (`"m"`).
  #[view(str = "m")]
  #[cfg_attr(feature = "serde", serde(rename = "m"))]
  Month,
  /// Trailing quarter (`"q"`).
  #[view(str = "q")]
  #[cfg_attr(feature = "serde", serde(rename = "q"))]
  Quarter,
  /// Trailing year (`"y"`).
  #[view(str = "y")]
  #[cfg_attr(feature = "serde", serde(rename = "y"))]
  Year,
  /// All-time history (`"all"`).
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
}

impl FromStr for ExecuteStatsPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "d" => Ok(Self::Day),
      "w" => Ok(Self::Week),
      "m" => Ok(Self::Month),
      "q" => Ok(Self::Quarter),
      "y" => Ok(Self::Year),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("ExecuteStatsPeriod")),
    }
  }
}

/// Rolling window period for `GET /api/v2/partnerStats` (`period` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PartnerStatsPeriod {
  /// Rolling 7-day window (`"7d"`).
  #[view(str = "7d")]
  #[cfg_attr(feature = "serde", serde(rename = "7d"))]
  SevenDays,
  /// Rolling 30-day window (`"30d"`).
  #[view(str = "30d")]
  #[cfg_attr(feature = "serde", serde(rename = "30d"))]
  ThirtyDays,
}

impl FromStr for PartnerStatsPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "7d" => Ok(Self::SevenDays),
      "30d" => Ok(Self::ThirtyDays),
      _ => Err(ParseEnumError::new("PartnerStatsPeriod")),
    }
  }
}

/// Token logo image file extension (`logo_extension` on `Token` from `GET /api/v1/tokenlist`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TokenLogoExtension {
  /// Vector SVG asset (`"svg"`).
  Svg,
  /// Raster PNG asset (`"png"`).
  Png,
}

/// Token market category (`market` on `Token` from `GET /api/v1/tokenlist`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TokenMarketKind {
  /// Spot market token (`"SPOT"`).
  #[view(str = "SPOT")]
  #[cfg_attr(feature = "serde", serde(rename = "SPOT"))]
  Spot,
  /// Perpetual futures market token (`"PERPS"`).
  #[view(str = "PERPS")]
  #[cfg_attr(feature = "serde", serde(rename = "PERPS"))]
  Perps,
}

/// Token asset class (`asset_type` on `Token` from `GET /api/v1/tokenlist`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TokenAssetType {
  /// Crypto-native asset (`"CRYPTO"`).
  #[view(str = "CRYPTO")]
  #[cfg_attr(feature = "serde", serde(rename = "CRYPTO"))]
  Crypto,
  /// Real-world asset (`"RWA"`).
  #[view(str = "RWA")]
  #[cfg_attr(feature = "serde", serde(rename = "RWA"))]
  Rwa,
}

/// Notification category (`kind` on `Notification` and `GET /api/v1/notification/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum NotificationKind {
  /// Position liquidation notice (`"liquidation"`).
  Liquidation,
  /// Auto-deleveraging notice (`"deleverage"`).
  Deleverage,
  /// Exchange announcement notice (`"announcement"`).
  Announcement,
  /// Deposit, withdrawal, or transfer cash-flow notice (`"cash_flow"`).
  CashFlow,
  /// Triggered price alert notice (`"price_alert"`).
  PriceAlert,
}

/// Points leaderboard category (`type` query parameter on `GET /api/v1/leaderboard`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum PointsLeaderboardType {
  /// Weekly points leaderboard (`"weekly"`).
  Weekly,
  /// All-time points leaderboard (`"all"`).
  All,
  /// Competition leaderboard (`"competition"`).
  Competition,
}

/// Binary-options event recurrence category (`event_kind` on `EventDetail` and event endpoints).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum EventKind {
  /// Single non-repeating event (`"one_off"`).
  #[default]
  OneOff,
  /// Repeating series event (`"recurrent"`).
  Recurrent,
}

impl FromStr for EventKind {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "one_off" => Ok(Self::OneOff),
      "recurrent" => Ok(Self::Recurrent),
      _ => Err(ParseEnumError::new("EventKind")),
    }
  }
}

/// Sort field for `GET /api/v1/events` (`sort` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum EventSortBy {
  /// Sort by event identifier (`"id"`).
  #[default]
  Id,
  /// Sort by event observation start timestamp (`"start_at"`).
  StartAt,
}

impl FromStr for EventSortBy {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "id" => Ok(Self::Id),
      "start_at" => Ok(Self::StartAt),
      _ => Err(ParseEnumError::new("EventSortBy")),
    }
  }
}

/// Candlestick interval for `GET /api/v1/upDownCandles` and `UpDownCandle` (`"1s"` or `"30s"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum UpDownCandleResolution {
  /// 1-second resolution (exact price observations, `"1s"`).
  #[default]
  #[view(str = "1s")]
  #[cfg_attr(feature = "serde", serde(rename = "1s"))]
  OneSecond,
  /// 30-second OHLC aggregation (`"30s"`).
  #[view(str = "30s")]
  #[cfg_attr(feature = "serde", serde(rename = "30s"))]
  ThirtySeconds,
}

impl FromStr for UpDownCandleResolution {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "1s" => Ok(Self::OneSecond),
      "30s" => Ok(Self::ThirtySeconds),
      _ => Err(ParseEnumError::new("UpDownCandleResolution")),
    }
  }
}

/// Target RFQ status accepted by `POST /api/v1/rfq/update` (`"order_created"` or `"closed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RfqUpdateStatus {
  /// Transition RFQ after creating a matching order (`"order_created"`).
  OrderCreated,
  /// Close the RFQ (`"closed"`).
  Closed,
}

impl From<RfqUpdateStatus> for RfqStatus {
  #[inline]
  fn from(value: RfqUpdateStatus) -> Self {
    match value {
      RfqUpdateStatus::OrderCreated => Self::OrderCreated,
      RfqUpdateStatus::Closed => Self::Closed,
    }
  }
}

impl FromStr for RfqUpdateStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "order_created" => Ok(Self::OrderCreated),
      "closed" => Ok(Self::Closed),
      _ => Err(ParseEnumError::new("RfqUpdateStatus")),
    }
  }
}

/// Source used to render a wallet's public display name in guild profiles (`PublicProfile`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum DisplayNameSource {
  /// Display raw L1 Ethereum address (`"address"`).
  Address,
  /// Display custom Lighter username (`"username"`).
  Username,
  /// Display ENS name (`"ens"`).
  Ens,
  /// Display linked X handle (`"x"`).
  X,
}

impl FromStr for DisplayNameSource {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "address" => Ok(Self::Address),
      "username" => Ok(Self::Username),
      "ens" => Ok(Self::Ens),
      "x" => Ok(Self::X),
      _ => Err(ParseEnumError::new("DisplayNameSource")),
    }
  }
}

/// Lifecycle status of a guild duel (`GuildDuel`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelStatus {
  /// Pending challenge or counteroffer awaiting acceptance (`"proposed"`).
  Proposed,
  /// Offer accepted and rosters locked; awaiting stake funding (`"accepted"`).
  Accepted,
  /// Both sides funded escrow; waiting for `start_time` (`"funded"`).
  Funded,
  /// Duel competition currently running (`"live"`).
  Live,
  /// Trading window ended; awaiting payout settlement (`"finished"`).
  Finished,
  /// Escrow settled and payouts confirmed (`"settled"`).
  Settled,
  /// Targeted offer declined by the receiving guild (`"declined"`).
  Declined,
  /// Duel cancelled before completion (`"cancelled"`).
  Cancelled,
  /// Offer expired without acceptance (`"expired"`).
  Expired,
  /// Duel voided and stakes refunded (`"voided"`).
  Voided,
}

impl FromStr for GuildDuelStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "proposed" => Ok(Self::Proposed),
      "accepted" => Ok(Self::Accepted),
      "funded" => Ok(Self::Funded),
      "live" => Ok(Self::Live),
      "finished" => Ok(Self::Finished),
      "settled" => Ok(Self::Settled),
      "declined" => Ok(Self::Declined),
      "cancelled" => Ok(Self::Cancelled),
      "expired" => Ok(Self::Expired),
      "voided" => Ok(Self::Voided),
      _ => Err(ParseEnumError::new("GuildDuelStatus")),
    }
  }
}

/// Scoring metric for a guild duel (`GuildDuelOffer`, `GuildDuelTerms`, and
/// `POST /api/v1/guild/duel/challenge`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelMetric {
  /// Median member ROI (`"median_roi"`).
  MedianRoi,
  /// Aggregate guild ROI (`"guild_roi"`).
  GuildRoi,
  /// Total realized and unrealized PnL (`"pnl"`).
  Pnl,
  /// Total trading volume (`"volume"`).
  Volume,
  /// ROI weighted by square root of volume (`"roi_sqrt_volume"`).
  RoiSqrtVolume,
  /// PnL weighted by square root of capital (`"pnl_sqrt_capital"`).
  PnlSqrtCapital,
}

impl FromStr for GuildDuelMetric {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "median_roi" => Ok(Self::MedianRoi),
      "guild_roi" => Ok(Self::GuildRoi),
      "pnl" => Ok(Self::Pnl),
      "volume" => Ok(Self::Volume),
      "roi_sqrt_volume" => Ok(Self::RoiSqrtVolume),
      "pnl_sqrt_capital" => Ok(Self::PnlSqrtCapital),
      _ => Err(ParseEnumError::new("GuildDuelMetric")),
    }
  }
}

/// Status of a single guild duel offer (`GuildDuelOffer`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelOfferStatus {
  /// Offer awaiting response (`"pending"`).
  Pending,
  /// Offer accepted by the opposing guild (`"accepted"`).
  Accepted,
  /// Offer declined (`"declined"`).
  Declined,
  /// Offer replaced by a counteroffer (`"superseded"`).
  Superseded,
  /// Offer expired before acceptance (`"expired"`).
  Expired,
}

impl FromStr for GuildDuelOfferStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "pending" => Ok(Self::Pending),
      "accepted" => Ok(Self::Accepted),
      "declined" => Ok(Self::Declined),
      "superseded" => Ok(Self::Superseded),
      "expired" => Ok(Self::Expired),
      _ => Err(ParseEnumError::new("GuildDuelOfferStatus")),
    }
  }
}

/// Settlement transfer category inside `GuildDuelPayout` (`"payout"` or `"refund"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelPayoutKind {
  /// Winnings payout (`"payout"`).
  Payout,
  /// Stake refund (`"refund"`).
  Refund,
}

impl FromStr for GuildDuelPayoutKind {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "payout" => Ok(Self::Payout),
      "refund" => Ok(Self::Refund),
      _ => Err(ParseEnumError::new("GuildDuelPayoutKind")),
    }
  }
}

/// Settlement transfer confirmation status inside `GuildDuelPayout` (`"pending"` or
/// `"confirmed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelPayoutStatus {
  /// Payout transfer queued or in flight (`"pending"`).
  Pending,
  /// Payout transfer confirmed on L2 (`"confirmed"`).
  Confirmed,
}

impl FromStr for GuildDuelPayoutStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "pending" => Ok(Self::Pending),
      "confirmed" => Ok(Self::Confirmed),
      _ => Err(ParseEnumError::new("GuildDuelPayoutStatus")),
    }
  }
}

/// Status filter accepted by `GET /api/v1/guild/duel/list`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelListStatus {
  /// Unexpired open challenges with pending offers (`"open"`).
  Open,
  /// Funded duels waiting to start (`"upcoming"`).
  Upcoming,
  /// Currently live duels (`"live"`).
  Live,
  /// Finished or settled duels (`"finished"`).
  Finished,
  /// All funded, live, finished, and settled duels (`"all"`, default).
  #[default]
  All,
}

impl FromStr for GuildDuelListStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "open" => Ok(Self::Open),
      "upcoming" => Ok(Self::Upcoming),
      "live" => Ok(Self::Live),
      "finished" => Ok(Self::Finished),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("GuildDuelListStatus")),
    }
  }
}

/// Status filter accepted by `GET /api/v1/guild/myDuels`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MyGuildDuelsStatus {
  /// Proposals, accepted, and funded duels (`"active"`).
  Active,
  /// Currently live duels (`"live"`).
  Live,
  /// Finished, settled, declined, cancelled, expired, or voided duels (`"finished"`).
  Finished,
  /// All guild duels including proposals (`"all"`, default).
  #[default]
  All,
}

impl FromStr for MyGuildDuelsStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "active" => Ok(Self::Active),
      "live" => Ok(Self::Live),
      "finished" => Ok(Self::Finished),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("MyGuildDuelsStatus")),
    }
  }
}

impl fmt::Display for TxType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.as_code())
  }
}
