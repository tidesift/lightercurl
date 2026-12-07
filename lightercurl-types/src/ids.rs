//! Strongly-typed Lighter protocol identifiers and range constants.

use derive_more::{Display, From, Into};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::error::{
  InvalidAccountIndexError, InvalidApiKeyIndexError, InvalidMarketIdError, InvalidNonceError,
};

/// Maximum valid account index (`2^48 - 2`). Also the index of the Lighter Liquidity Pool (LLP).
pub const MAX_ACCOUNT_INDEX: i64 = (1_i64 << 48) - 2;

/// Maximum master account index (`2^47 - 1`). Master accounts count upward from `0`.
pub const MAX_MASTER_ACCOUNT_INDEX: i64 = (1_i64 << 47) - 1;

/// Minimum sub-account / pool index (`2^47`). Sub-accounts and pools count downward from [`MAX_ACCOUNT_INDEX`].
pub const MIN_SUB_ACCOUNT_INDEX: i64 = 1_i64 << 47;

/// Maximum assignable API key index (`254`). Indices `0..=3` are reserved for Lighter's apps.
pub const MAX_API_KEY_INDEX: u8 = 254;

/// Sentinel API key index (`255`) used as a wildcard in `GET /api/v1/apikeys` and on internal txs.
pub const NIL_API_KEY_INDEX: u8 = 255;

/// Maximum valid public market index (`2^48 - 1`).
pub const MAX_MARKET_INDEX: i64 = (1_i64 << 48) - 1;

/// Sentinel market index (`255`), reserved for legacy cancel-all compatibility and never assignable.
pub const NIL_MARKET_INDEX: i64 = 255;

/// Maximum valid transaction nonce (`2^48 - 1`).
pub const MAX_NONCE: i64 = (1_i64 << 48) - 1;

/// Maximum valid skip-nonce jump (`2^47 - 1`).
pub const MAX_SKIP_NONCE_JUMP: i64 = (1_i64 << 47) - 1;

/// Maximum valid scaled order base amount (`2^48 - 1`).
pub const MAX_ORDER_BASE_AMOUNT: i64 = (1_i64 << 48) - 1;

/// Maximum valid client order index (`2^48 - 1`).
pub const MAX_CLIENT_ORDER_INDEX: i64 = (1_i64 << 48) - 1;

/// Maximum valid exchange order index (`2^60 - 1`).
pub const MAX_ORDER_INDEX: i64 = (1_i64 << 60) - 1;

/// Maximum number of transactions accepted in a single `sendTxBatch` call.
pub const MAX_BATCH_TX_COUNT: usize = 50;

/// Maximum number of `L2TxAttributes` entries per signed transaction.
pub const MAX_TX_ATTRIBUTES: usize = 4;

/// Maximum number of grouped orders in a single `CreateGroupedOrders` transaction.
pub const MAX_GROUPED_ORDER_COUNT: usize = 3;

/// Fee tick denominator (`1_000_000`; 100 ticks = 1 basis point).
pub const FEE_TICK: i64 = 1_000_000;

/// Margin fraction tick denominator (`10_000`; 500 = 5% initial margin = 20x leverage).
pub const MARGIN_FRACTION_TICK: i64 = 10_000;

/// Public market identifier (`0..=(2^48 - 1)`, excluding `255`).
///
/// Market IDs are not range-partitioned by market type; inspect market metadata (`market_type`)
/// rather than inferring perpetual vs. spot vs. binary options from the numeric value.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct MarketId(i64);

impl MarketId {
  /// Sentinel nil market ID (`255`).
  pub const NIL: Self = Self(NIL_MARKET_INDEX);

  /// Creates a `MarketId` without range validation.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Validates and constructs a tradeable `MarketId` (`0..=MAX_MARKET_INDEX`, excluding `255`).
  #[inline]
  pub const fn try_new(value: i64) -> Result<Self, InvalidMarketIdError> {
    if value < 0 || value == NIL_MARKET_INDEX || value > MAX_MARKET_INDEX {
      Err(InvalidMarketIdError(value))
    } else {
      Ok(Self(value))
    }
  }

  /// Returns the raw integer market ID.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }

  /// Returns `true` if this equals the sentinel [`NIL_MARKET_INDEX`] (`255`).
  #[inline]
  pub const fn is_nil(self) -> bool {
    self.0 == NIL_MARKET_INDEX
  }
}

/// Lighter account index (master account, sub-account, public pool, or staking pool).
///
/// Master accounts count upward from `0`; sub-accounts and pools count downward from
/// [`MAX_ACCOUNT_INDEX`] (`281_474_976_710_654`).
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct AccountIndex(i64);

impl AccountIndex {
  /// System treasury account index (`0`).
  pub const TREASURY: Self = Self(0);

  /// Insurance fund operator account index (`1`).
  pub const INSURANCE_FUND_OPERATOR: Self = Self(1);

  /// Lighter Liquidity Pool (LLP) account index (`2^48 - 2`).
  pub const LLP: Self = Self(MAX_ACCOUNT_INDEX);

  /// Creates an `AccountIndex` without range validation.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Validates and constructs an `AccountIndex` in `0..=MAX_ACCOUNT_INDEX`.
  #[inline]
  pub const fn try_new(value: i64) -> Result<Self, InvalidAccountIndexError> {
    if value < 0 || value > MAX_ACCOUNT_INDEX {
      Err(InvalidAccountIndexError(value))
    } else {
      Ok(Self(value))
    }
  }

  /// Returns the raw integer account index.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }

  /// Returns `true` if this index falls in the master-account range (`0..=2^47 - 1`).
  #[inline]
  pub const fn is_master(self) -> bool {
    self.0 >= 0 && self.0 <= MAX_MASTER_ACCOUNT_INDEX
  }

  /// Returns `true` if this index falls in the sub-account / pool range (`2^47..=2^48 - 2`).
  #[inline]
  pub const fn is_sub_account_or_pool(self) -> bool {
    self.0 >= MIN_SUB_ACCOUNT_INDEX && self.0 <= MAX_ACCOUNT_INDEX
  }
}

/// Delegated API key slot index (`0..=254`, or `255` as [`ApiKeyIndex::NIL`]).
///
/// Indices `0..=3` are reserved for Lighter's first-party applications (and `157` on Robinhood
/// Chain); programmatic integrations allocate indices from `4..=254`.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ApiKeyIndex(u8);

impl ApiKeyIndex {
  /// Sentinel wildcard / nil API key index (`255`).
  pub const NIL: Self = Self(NIL_API_KEY_INDEX);

  /// Creates an `ApiKeyIndex` without range validation.
  #[inline]
  pub const fn new(value: u8) -> Self {
    Self(value)
  }

  /// Validates and constructs an assignable `ApiKeyIndex` in `0..=254`.
  #[inline]
  pub const fn try_new(value: u8) -> Result<Self, InvalidApiKeyIndexError> {
    if value > MAX_API_KEY_INDEX {
      Err(InvalidApiKeyIndexError(value))
    } else {
      Ok(Self(value))
    }
  }

  /// Returns the raw `u8` API key index.
  #[inline]
  pub const fn get(self) -> u8 {
    self.0
  }

  /// Returns `true` if this is the sentinel nil/wildcard index (`255`).
  #[inline]
  pub const fn is_nil(self) -> bool {
    self.0 == NIL_API_KEY_INDEX
  }

  /// Returns `true` if this index is reserved for Lighter's first-party apps (`0..=3`).
  #[inline]
  pub const fn is_reserved_app_key(self) -> bool {
    self.0 <= 3
  }

  /// Returns `true` if this index is in the user-assignable range (`4..=254`).
  #[inline]
  pub const fn is_user_assignable(self) -> bool {
    self.0 >= 4 && self.0 <= MAX_API_KEY_INDEX
  }
}

/// Lighter asset identifier (`0` = nil/perp sentinel, `1` = ETH, `2` = LIT, `3` = USDC).
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct AssetId(u16);

impl AssetId {
  /// Nil asset sentinel (`0`), used on perpetual markets where margin is USDC-denominated.
  pub const NIL: Self = Self(0);

  /// Native ETH asset index (`1`).
  pub const ETH: Self = Self(1);

  /// LIT token asset index (`2`).
  pub const LIT: Self = Self(2);

  /// USDC collateral asset index (`3`).
  pub const USDC: Self = Self(3);

  /// Creates an `AssetId`.
  #[inline]
  pub const fn new(value: u16) -> Self {
    Self(value)
  }

  /// Returns the raw integer asset ID.
  #[inline]
  pub const fn get(self) -> u16 {
    self.0
  }
}

/// Exchange-assigned order index (`order_index`).
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct OrderIndex(i64);

impl OrderIndex {
  /// Sentinel nil order index (`0`).
  pub const NIL: Self = Self(0);

  /// Creates an `OrderIndex`.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Returns the raw integer order index.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }
}

/// Client-assigned order index (`client_order_index`, `0` for auto/nil, `1..=(2^48 - 1)` otherwise).
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ClientOrderIndex(i64);

impl ClientOrderIndex {
  /// Sentinel nil client order index (`0`).
  pub const NIL: Self = Self(0);

  /// Creates a `ClientOrderIndex`.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Returns the raw integer client order index.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }
}

/// Per-API-key transaction nonce (`0..=(2^48 - 1)`, or `-1` on internal non-user transactions).
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Nonce(i64);

impl Nonce {
  /// Sentinel nil nonce (`-1`), emitted on sequencer-generated internal transactions.
  pub const NIL: Self = Self(-1);

  /// Creates a `Nonce` without range validation.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Validates and constructs a user-signable `Nonce` in `0..=MAX_NONCE`.
  #[inline]
  pub const fn try_new(value: i64) -> Result<Self, InvalidNonceError> {
    if value < 0 || value > MAX_NONCE {
      Err(InvalidNonceError(value))
    } else {
      Ok(Self(value))
    }
  }

  /// Returns the raw `i64` nonce value.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }

  /// Returns `true` if the nonce is negative (sentinel on internal transactions).
  #[inline]
  pub const fn is_nil(self) -> bool {
    self.0 < 0
  }
}

/// Rollup block height.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BlockHeight(i64);

impl BlockHeight {
  /// Creates a `BlockHeight`.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Returns the raw integer block height.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }
}

/// Rollup batch sequence number.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BatchNumber(i64);

impl BatchNumber {
  /// Creates a `BatchNumber`.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Returns the raw integer batch number.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }
}

/// Unique exchange trade identifier (`trade_id`).
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into,
)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TradeId(i64);

impl TradeId {
  /// Creates a `TradeId`.
  #[inline]
  pub const fn new(value: i64) -> Self {
    Self(value)
  }

  /// Returns the raw integer trade ID.
  #[inline]
  pub const fn get(self) -> i64 {
    self.0
  }
}

/// Lighter L2 chain ID included in Poseidon2 transaction hash preimages.
///
/// Note that Lighter testnet and Lighter on Robinhood Chain testnet both use chain ID `300`;
/// distinguish environments by pairing `ChainId` with the target endpoint URL.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Display, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ChainId(u32);

impl ChainId {
  /// Lighter Ethereum mainnet (`304`).
  pub const LIGHTER_MAINNET: Self = Self(304);

  /// Lighter testnet (`300`).
  pub const LIGHTER_TESTNET: Self = Self(300);

  /// Lighter on Robinhood Chain mainnet (`466324`).
  pub const ROBINHOOD_MAINNET: Self = Self(466_324);

  /// Lighter on Robinhood Chain testnet (`300`).
  pub const ROBINHOOD_TESTNET: Self = Self(300);

  /// Creates a `ChainId`.
  #[inline]
  pub const fn new(value: u32) -> Self {
    Self(value)
  }

  /// Returns the raw `u32` chain ID.
  #[inline]
  pub const fn get(self) -> u32 {
    self.0
  }
}
