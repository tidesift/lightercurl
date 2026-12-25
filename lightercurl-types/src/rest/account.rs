// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::{collections::BTreeMap, string::String, vec::Vec};

use alloy_primitives::Address;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{
    AccountTradingMode, AssetMarginMode, ErrorCode, FundingDirection, KeyType, LiquidationType,
    MarginMode, MarketKind, OrderFillType, OrderStatus, OrderType, PositionSign, TimeInForce,
    TriggerStatus, VolumeQuotaPurchaseStatus,
  },
  ids::{
    AccountIndex, ApiKeyIndex, AssetId, BlockHeight, ClientOrderIndex, MarketId, Nonce, OrderIndex,
  },
};

/// Spot / collateral asset balance held by an account (`AccountAsset`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountAsset {
  /// The asset symbol (for example `"ETH"`, `"USDC"`).
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The asset ID.
  asset_id: AssetId,
  /// Total spot balance in coin units.
  balance: Decimal,
  /// Balance locked in open spot orders.
  locked_balance: Decimal,
  /// Multi-asset margin eligibility mode, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  margin_mode: Option<AssetMarginMode>,
  /// Balance allocated to margin, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  margin_balance: Option<Decimal>,
  /// Asset multiplier, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  multiplier: Option<Decimal>,
}

/// Open perpetual position held by an account (`AccountPosition`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountPosition {
  /// The perpetual market ID.
  market_id: MarketId,
  /// The market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// The configured initial margin fraction percentage string.
  initial_margin_fraction: Decimal,
  /// The number of active resting orders on this market.
  open_order_count: i64,
  /// The number of pending conditional orders on this market.
  pending_order_count: i64,
  /// The number of position-tied orders on this market.
  position_tied_order_count: i64,
  /// The signed direction (`Long` = `1`, `Short` = `-1`).
  sign: PositionSign,
  /// The unsigned position magnitude in base units.
  position: Decimal,
  /// The average entry price.
  avg_entry_price: Decimal,
  /// The mark notional position value.
  position_value: Decimal,
  /// Unrealized PnL in USDC.
  unrealized_pnl: Decimal,
  /// Cumulative realized PnL in USDC.
  realized_pnl: Decimal,
  /// The estimated liquidation price (`"0"` if no liquidation price applies).
  liquidation_price: Decimal,
  /// Cumulative funding paid out (omitted when zero).
  #[cfg_attr(feature = "serde", serde(default))]
  total_funding_paid_out: Option<Decimal>,
  /// Whether this market uses cross or isolated margin.
  margin_mode: MarginMode,
  /// The margin-set flag, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  margin_set_flag: Option<i32>,
  /// USDC margin allocated to an isolated position.
  allocated_margin: Decimal,
  /// Cumulative funding fee discount, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_discount: Option<Decimal>,
}

/// Binary-options position held by an account (`AccountBinaryOptionsPosition`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountBinaryOptionsPosition {
  /// The binary-options market ID.
  market_id: MarketId,
  /// Total quote cost of the position.
  entry_quote: Decimal,
  /// Average price paid for the held outcome.
  avg_entry_price: Decimal,
  /// `PositionSign::Long` (YES/Up) or `PositionSign::Short` (NO/Down).
  sign: PositionSign,
  /// The unsigned contract size.
  size: Decimal,
}

/// Account holding of public or staking pool shares (`PublicPoolShare`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicPoolShare {
  /// The pool account index.
  public_pool_index: AccountIndex,
  /// The integer number of pool shares held.
  shares_amount: i64,
  /// Initial USDC entry valuation.
  entry_usdc: Decimal,
  /// Principal amount.
  principal_amount: Decimal,
  /// The entry timestamp.
  entry_timestamp: i64,
}

/// Daily return data point inside [`PublicPoolInfo`].
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DailyReturn {
  /// The day timestamp in Unix seconds.
  timestamp: i64,
  /// The fractional daily return.
  daily_return: f64,
}

/// Historical pool share price sample inside [`PublicPoolInfo`].
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SharePrice {
  /// The sample timestamp in Unix seconds.
  timestamp: i64,
  /// The share price in USDC.
  share_price: f64,
}

/// Strategy collateral slot inside [`PublicPoolInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Strategy {
  /// USDC collateral assigned to this strategy slot.
  collateral: Decimal,
}

/// Detailed performance and share metrics for a public pool (`PublicPoolInfo`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicPoolInfo {
  /// The pool status flag.
  status: u8,
  /// The operator fee rate.
  operator_fee: Decimal,
  /// The minimum operator share ownership ratio.
  min_operator_share_rate: Decimal,
  /// Total pool shares outstanding.
  total_shares: i64,
  /// Shares held by the pool operator.
  operator_shares: i64,
  /// Annualized percentage yield.
  annual_percentage_yield: f64,
  /// Sharpe ratio.
  sharpe_ratio: f64,
  /// Historical daily return points.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  daily_returns: Vec<DailyReturn>,
  /// Historical share price points.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  share_prices: Vec<SharePrice>,
  /// Per-strategy collateral allocations.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  strategies: Vec<Strategy>,
}

/// Pending LIT staking unlock entry (`PendingUnlock`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PendingUnlock {
  /// The unlock timestamp.
  unlock_timestamp: i64,
  /// The unlocking asset ID.
  asset_index: AssetId,
  /// The unlocking amount.
  amount: Decimal,
}

/// Approved integrator fee cap record inside [`DetailedAccount`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApprovedIntegrator {
  /// The approved integrator's account index.
  account_index: AccountIndex,
  /// The integrator display name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Maximum perpetual taker fee in millionths.
  max_perps_taker_fee: i32,
  /// Maximum perpetual maker fee in millionths.
  max_perps_maker_fee: i32,
  /// Maximum spot taker fee in millionths.
  max_spot_taker_fee: i32,
  /// Maximum spot maker fee in millionths.
  max_spot_maker_fee: i32,
  /// Approval expiry timestamp in Unix milliseconds.
  approval_expiry: i64,
}

/// UI metadata attached to a sub-account (`SubAccountMetadata`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountMetadata {
  /// The display color label (may be empty).
  #[cfg_attr(feature = "serde", serde(default))]
  color: Utf8Bytes,
}

/// Account summary item returned inside `GET /api/v1/accountsByL1Address`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Account {
  /// The nested status code (normally `0`).
  code: ErrorCode,
  /// The optional status message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The account type code (`0` = regular, `2` = public pool, `3` = LLP, `4` = staking pool).
  account_type: u8,
  /// The account trading mode (`Classic` or `Unified`).
  account_trading_mode: AccountTradingMode,
  /// The account index.
  index: AccountIndex,
  /// The owning Ethereum L1 address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// The scheduled dead-man's-switch cancel-all timestamp (`0` if unset).
  cancel_all_time: i64,
  /// The total active order count.
  total_order_count: i64,
  /// The total isolated active order count.
  total_isolated_order_count: i64,
  /// The pending conditional order count.
  pending_order_count: i64,
  /// Available USDC balance (`None` when the API omits or sends `""`).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  available_balance: Option<Decimal>,
  /// The account status flag (`1` = active).
  status: u8,
  /// USDC collateral.
  collateral: Decimal,
  /// The last update timestamp in Unix microseconds.
  transaction_time: i64,
}

/// Response envelope returned by `GET /api/v1/accountsByL1Address`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccounts {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The queried Ethereum L1 address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// All accounts owned by the L1 address (the first entry is the master account).
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  sub_accounts: Vec<Account>,
  /// The pagination cursor, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}

/// Full account state returned inside `GET /api/v1/account`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DetailedAccount {
  /// The nested status code.
  code: ErrorCode,
  /// The optional status message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The account type code.
  account_type: u8,
  /// The account trading mode (`Classic` or `Unified`).
  account_trading_mode: AccountTradingMode,
  /// The account index.
  index: AccountIndex,
  /// The owning Ethereum L1 address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// The scheduled dead-man's-switch cancel-all timestamp (`0` if unset).
  cancel_all_time: i64,
  /// The total active order count.
  total_order_count: i64,
  /// The total isolated active order count.
  total_isolated_order_count: i64,
  /// The pending conditional order count.
  pending_order_count: i64,
  /// Available USDC balance, if non-empty.
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  available_balance: Option<Decimal>,
  /// The account status flag (`1` = active).
  status: u8,
  /// USDC collateral.
  collateral: Decimal,
  /// The last update timestamp in Unix microseconds.
  transaction_time: i64,
  /// Duplicate account index echoed by some responses, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  account_index: Option<AccountIndex>,
  /// The display name.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  name: Utf8Bytes,
  /// The display description.
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  /// Whether this account can invite referrals.
  #[cfg_attr(feature = "serde", serde(default))]
  can_invite: bool,
  /// Referral points share percentage string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  referral_points_percentage: Utf8Bytes,
  /// Whether this account is eligible for RFQ.
  #[cfg_attr(feature = "serde", serde(default))]
  can_rfq: bool,
  /// Market IDs on which this account may submit RFQs.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  can_rfq_market_ids: Vec<Utf8Bytes>,
  /// Whether delegated agent execution is enabled.
  #[cfg_attr(feature = "serde", serde(default))]
  agent_enabled: bool,
  /// Account creation timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  created_at: i64,
  /// Optional sub-account UI metadata.
  #[cfg_attr(feature = "serde", serde(default))]
  metadata: Option<SubAccountMetadata>,
  /// Open perpetual positions.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  positions: Vec<AccountPosition>,
  /// Open binary-options positions.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  bo_positions: Vec<AccountBinaryOptionsPosition>,
  /// Spot and collateral asset balances.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  assets: Vec<AccountAsset>,
  /// Total account asset value in USD.
  total_asset_value: Decimal,
  /// Cross-margin account asset value in USD.
  cross_asset_value: Decimal,
  /// Cross initial margin requirement, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  cross_initial_margin_requirement: Option<Decimal>,
  /// Cross maintenance margin requirement, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  cross_maintenance_margin_requirement: Option<Decimal>,
  /// Public pool performance details if this account is a public pool.
  #[cfg_attr(feature = "serde", serde(default))]
  pool_info: Option<PublicPoolInfo>,
  /// Pool shares held by this account.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  shares: Vec<PublicPoolShare>,
  /// Pending staking unlocks.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  pending_unlocks: Vec<PendingUnlock>,
  /// Approved third-party integrators.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  approved_integrators: Vec<ApprovedIntegrator>,
  /// Optional deployment instance identifier.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  instance: Option<Utf8Bytes>,
}

/// Response envelope returned by `GET /api/v1/account`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DetailedAccounts {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The total matching account count.
  total: i64,
  /// The detailed account records.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  accounts: Vec<DetailedAccount>,
  /// The pagination cursor, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}

/// Public pool summary returned by `GET /api/v1/publicPoolsMetadata`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicPoolMetadata {
  /// The nested status code.
  code: ErrorCode,
  /// The optional status message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The pool account index.
  account_index: AccountIndex,
  /// Pool creation timestamp in Unix milliseconds.
  #[cfg_attr(feature = "serde", serde(default))]
  created_at: i64,
  /// Master account index of the pool operator, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  master_account_index: Option<AccountIndex>,
  /// The account type code.
  account_type: u8,
  /// The pool name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// The pool operator's L1 address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Pool APY.
  annual_percentage_yield: f64,
  /// Pool Sharpe ratio, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  sharpe_ratio: Option<f64>,
  /// Pool status flag.
  status: u8,
  /// Operator performance fee rate.
  operator_fee: Decimal,
  /// Total pool asset value in USDC.
  total_asset_value: Decimal,
  /// Total spot balance value in USDC, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_spot_value: Option<Decimal>,
  /// Total perpetual margin value in USDC, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_perps_value: Option<Decimal>,
  /// Total pool shares.
  total_shares: i64,
  /// Queried account's share position in this pool, if any.
  #[cfg_attr(feature = "serde", serde(default))]
  account_share: Option<PublicPoolShare>,
  /// Pool assets.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  assets: Vec<AccountAsset>,
}

/// Response envelope returned by `GET /api/v1/publicPoolsMetadata`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespPublicPoolsMetadata {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Public pool metadata records.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  public_pools: Vec<PublicPoolMetadata>,
}

/// Market series whitelist entry inside [`ApiKeyRestrictions`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiKeySeries {
  /// The series creator account index.
  creator_account_index: AccountIndex,
  /// The series tag (for example `"btc-updown-5m"`).
  #[view(get(const = false))]
  tag: Utf8Bytes,
}

/// Optional market, IP, and expiry restrictions configured on an [`ApiKey`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiKeyRestrictions {
  /// Whitelisted market IDs (empty means unrestricted).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  market_ids: Vec<MarketId>,
  /// Whitelisted binary-options series.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  series: Vec<ApiKeySeries>,
  /// Whitelisted client IP addresses (empty means unrestricted).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  allowed_ips: Vec<Utf8Bytes>,
  /// Expiry timestamp in Unix seconds (`0` means no expiry).
  #[cfg_attr(feature = "serde", serde(default))]
  valid_until: i64,
}

/// Registered delegated API key slot (`GET /api/v1/apikeys`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiKey {
  /// The owning account index.
  account_index: AccountIndex,
  /// The API key slot index (`0..=254`).
  api_key_index: ApiKeyIndex,
  /// The current on-chain nonce for this API key.
  nonce: Nonce,
  /// The cryptographic key type (`Schnorr` or `Ecdsa`), if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  key_type: Option<KeyType>,
  /// The lowercase hex-encoded public key (40-byte Schnorr or 33-byte compressed ECDSA).
  #[view(get(const = false))]
  public_key: Utf8Bytes,
  /// The last-update transaction time in Unix microseconds.
  transaction_time: i64,
  /// Optional IP/market/expiry restrictions configured on this key.
  #[cfg_attr(feature = "serde", serde(default))]
  restrictions: Option<ApiKeyRestrictions>,
}

/// Response envelope returned by `GET /api/v1/apikeys`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountApiKeys {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Registered API keys for the account.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  api_keys: Vec<ApiKey>,
}

/// Read-only API token metadata returned inside [`RespGetApiTokens`].
///
/// Redacts [`api_token`](Self::api_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiToken {
  /// The unique read-only token identifier.
  token_id: i64,
  /// The bearer read-only API token string, when returned by the server.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  api_token: Option<Utf8Bytes>,
  /// The human-readable token label.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  name: Utf8Bytes,
  /// The owning account index.
  account_index: AccountIndex,
  /// The token expiration timestamp in Unix seconds.
  expiry: i64,
  /// Whether the token grants read access to sub-accounts as well.
  #[cfg_attr(feature = "serde", serde(default))]
  sub_account_access: bool,
  /// Whether the token has been revoked.
  #[cfg_attr(feature = "serde", serde(default))]
  revoked: bool,
  /// Granted read-only scopes (for example `"read.*"`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  scopes: Utf8Bytes,
}

impl core::fmt::Debug for ApiToken {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("ApiToken")
      .field("token_id", &self.token_id)
      .field("api_token", &self.api_token.as_ref().map(|_| "[REDACTED]"))
      .field("name", &self.name)
      .field("account_index", &self.account_index)
      .field("expiry", &self.expiry)
      .field("sub_account_access", &self.sub_account_access)
      .field("revoked", &self.revoked)
      .field("scopes", &self.scopes)
      .finish()
  }
}

/// Response envelope returned by `GET /api/v1/tokens`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetApiTokens {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Read-only API tokens registered for the account.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  api_tokens: Vec<ApiToken>,
}

/// Created read-only API token returned by `POST /api/v1/tokens/create`.
///
/// Redacts [`api_token`](Self::api_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespPostApiToken {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The unique read-only token identifier.
  token_id: i64,
  /// The newly created bearer read-only API token string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  api_token: Option<Utf8Bytes>,
  /// The human-readable token label.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  name: Utf8Bytes,
  /// The owning account index.
  account_index: AccountIndex,
  /// The token expiration timestamp in Unix seconds.
  expiry: i64,
  /// Whether the token grants read access to sub-accounts as well.
  #[cfg_attr(feature = "serde", serde(default))]
  sub_account_access: bool,
  /// Whether the token has been revoked.
  #[cfg_attr(feature = "serde", serde(default))]
  revoked: bool,
  /// Granted read-only scopes (for example `"read.*"`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  scopes: Utf8Bytes,
}

impl core::fmt::Debug for RespPostApiToken {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("RespPostApiToken")
      .field("code", &self.code)
      .field("message", &self.message)
      .field("token_id", &self.token_id)
      .field("api_token", &self.api_token.as_ref().map(|_| "[REDACTED]"))
      .field("name", &self.name)
      .field("account_index", &self.account_index)
      .field("expiry", &self.expiry)
      .field("sub_account_access", &self.sub_account_access)
      .field("revoked", &self.revoked)
      .field("scopes", &self.scopes)
      .finish()
  }
}

/// Response envelope returned by `POST /api/v1/tokens/revoke`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespRevokeApiToken {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The revoked read-only token identifier.
  token_id: i64,
  /// Whether the token is now revoked.
  #[cfg_attr(feature = "serde", serde(default))]
  revoked: bool,
}

/// Next expected nonce returned by `GET /api/v1/nextNonce`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NextNonce {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The next expected transaction nonce for the queried `(account_index, api_key_index)`.
  nonce: Nonce,
}

/// Account trading limits and tier configuration (`GET /api/v1/accountLimits`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountLimits {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Maximum LLP ownership percentage.
  max_llp_percentage: i32,
  /// The current tier slug.
  #[view(get(const = false))]
  user_tier: Utf8Bytes,
  /// Whether this account can create a public pool.
  can_create_public_pool: bool,
  /// Maximum LLP deposit amount.
  max_llp_amount: Decimal,
  /// The current maker fee in ticks.
  current_maker_fee_tick: i32,
  /// The current taker fee in ticks.
  current_taker_fee_tick: i32,
  /// Effective staked LIT amount.
  effective_lit_stakes: Decimal,
  /// Leased LIT amount.
  leased_lit: Decimal,
  /// Human-readable tier name.
  #[view(get(const = false))]
  user_tier_name: Utf8Bytes,
  /// Last tier update timestamp in Unix milliseconds, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  user_tier_last_update: Option<i64>,
  /// Binary-options tier name, if reported.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  bo_user_tier_name: Option<Utf8Bytes>,
  /// Binary-options fee multiplier, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  bo_fee_rate: Option<f64>,
  /// Binary-options maker fee multiplier, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  bo_maker_fee_rate: Option<f64>,
  /// Remaining transaction volume quota, if reported.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_remaining: Option<Utf8Bytes>,
  /// Total volume quota cap, if reported.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_cap: Option<Utf8Bytes>,
  /// Volume quota purchase cap, if reported.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_purchase_cap: Option<Utf8Bytes>,
}

/// Account PnL time-series point inside [`AccountPnL`].
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PnLEntry {
  /// The sample timestamp in Unix seconds.
  timestamp: i64,
  /// Cumulative perpetual trade PnL.
  trade_pnl: f64,
  /// Cumulative account inflow.
  inflow: f64,
  /// Cumulative account outflow.
  outflow: f64,
  /// Cumulative public pool PnL.
  pool_pnl: f64,
  /// Cumulative public pool inflow.
  pool_inflow: f64,
  /// Cumulative public pool outflow.
  pool_outflow: f64,
  /// Total pool shares held at sample time.
  pool_total_shares: f64,
  /// Cumulative spot inflow.
  spot_inflow: f64,
  /// Cumulative spot outflow.
  spot_outflow: f64,
  /// Staked LIT balance, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  staked_lit: Option<f64>,
  /// Cumulative staking inflow.
  staking_inflow: f64,
  /// Cumulative staking outflow.
  staking_outflow: f64,
  /// Cumulative staking PnL.
  staking_pnl: f64,
  /// Cumulative spot trade PnL.
  trade_spot_pnl: f64,
  /// Cumulative trading volume.
  volume: f64,
}

/// Response envelope returned by `GET /api/v1/pnl`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountPnL {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The requested resolution.
  #[view(get(const = false))]
  resolution: Utf8Bytes,
  /// Historical PnL points.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  pnl: Vec<PnLEntry>,
}

/// Funding payment record for an account position (`GET /api/v1/positionFunding` and WS).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionFunding {
  /// The payment timestamp in Unix seconds.
  timestamp: i64,
  /// The perpetual market ID.
  market_id: MarketId,
  /// The funding interval identifier.
  funding_id: i64,
  /// The signed USDC funding payment delta.
  change: Decimal,
  /// The applied funding fee discount, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  discount: Option<Decimal>,
  /// The funding rate applied.
  rate: Decimal,
  /// The position size at funding time.
  position_size: Decimal,
  /// The position side (`long` or `short`).
  position_side: FundingDirection,
}

/// Response envelope returned by `GET /api/v1/positionFunding`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionFundings {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Funding payment records.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  position_fundings: Vec<PositionFunding>,
  /// The pagination cursor, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}

/// Liquidation trade summary inside [`Liquidation`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiqTrade {
  /// The liquidation fill price.
  price: Decimal,
  /// The liquidated size.
  size: Decimal,
  /// The taker fee applied.
  taker_fee: Decimal,
  /// The maker fee applied.
  maker_fee: Decimal,
  /// Execution timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  /// The bid account index.
  bid_account_id: AccountIndex,
  /// The ask account index.
  ask_account_id: AccountIndex,
}

/// Margin/risk snapshot inside [`RiskInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskParameters {
  /// The market ID (or `0` for cross-margin summary).
  market_id: MarketId,
  /// Collateral value.
  collateral: Decimal,
  /// Total account value.
  total_account_value: Decimal,
  /// Initial margin requirement.
  initial_margin_req: Decimal,
  /// Maintenance margin requirement.
  maintenance_margin_req: Decimal,
  /// Close-out margin requirement.
  close_out_margin_req: Decimal,
  /// Total account liquidation threshold, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_account_liquidation_threshold: Option<Decimal>,
  /// USDC collateral including unsettled funding, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  usdc_collateral_with_funding: Option<Decimal>,
  /// USDC portfolio value, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  usdc_portfolio_value: Option<Decimal>,
  /// Total portfolio value, if reported.
  #[cfg_attr(feature = "serde", serde(default))]
  total_portfolio_value: Option<Decimal>,
}

/// Cross and isolated risk snapshots before or after liquidation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskInfo {
  /// The cross-margin risk parameters.
  cross_risk_parameters: RiskParameters,
  /// Per-market isolated risk parameters.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  isolated_risk_parameters: Vec<RiskParameters>,
}

/// Detailed state snapshot captured during a liquidation event.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationInfo {
  /// Positions snapshot.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  positions: Vec<AccountPosition>,
  /// Risk metrics immediately prior to liquidation.
  risk_info_before: RiskInfo,
  /// Risk metrics immediately after liquidation.
  risk_info_after: RiskInfo,
  /// Mark prices keyed by market identifier.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  mark_prices: BTreeMap<Utf8Bytes, Decimal>,
  /// Account collateral asset balances snapshot.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  assets: Vec<AccountAsset>,
  /// Asset oracle index prices keyed by asset identifier.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_btree_map"
    )
  )]
  asset_index_prices: BTreeMap<Utf8Bytes, Decimal>,
}

/// Account liquidation or deleverage record (`GET /api/v1/liquidations`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Liquidation {
  /// The liquidation event ID.
  id: i64,
  /// The market ID.
  market_id: MarketId,
  /// Whether this was a partial liquidation or deleverage.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: LiquidationType,
  /// The executing trade summary.
  trade: LiqTrade,
  /// Before/after risk snapshots.
  info: LiquidationInfo,
  /// The execution timestamp in Unix milliseconds.
  executed_at: i64,
}

/// Response envelope returned by `GET /api/v1/liquidations`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationInfos {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Liquidation records.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  liquidations: Vec<Liquidation>,
  /// The pagination cursor, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}

/// Full order record shared across REST (`accountActiveOrders`, `accountInactiveOrders`, `accountOrders`)
/// and WebSocket (`account_all_orders`, `account_orders`, `account_market`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Order {
  /// The exchange order index.
  order_index: OrderIndex,
  /// The client order index.
  client_order_index: ClientOrderIndex,
  /// The string-encoded order ID.
  #[view(get(const = false))]
  order_id: Utf8Bytes,
  /// The string-encoded client order ID.
  #[view(get(const = false))]
  client_order_id: Utf8Bytes,
  /// The market ID.
  market_index: MarketId,
  /// The market symbol, if present.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  market_symbol: Option<Utf8Bytes>,
  /// The market product kind, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  market_kind: Option<MarketKind>,
  /// The owning account index.
  owner_account_index: AccountIndex,
  /// The initial order size.
  initial_base_amount: Decimal,
  /// The limit/worst price.
  price: Decimal,
  /// The transaction nonce that created this order.
  nonce: Nonce,
  /// The remaining unfilled base size.
  remaining_base_amount: Decimal,
  /// `true` for an ask (sell) order, `false` for a bid (buy) order.
  is_ask: bool,
  /// The integer scaled base size.
  base_size: i64,
  /// The integer scaled price.
  base_price: u32,
  /// The filled base amount.
  filled_base_amount: Decimal,
  /// The filled quote amount.
  filled_quote_amount: Decimal,
  /// Order side label string.
  #[view(get(const = false))]
  side: Utf8Bytes,
  /// The order type.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  order_type: OrderType,
  /// The time-in-force mode.
  time_in_force: TimeInForce,
  /// Whether the order is reduce-only.
  reduce_only: bool,
  /// The trigger price (`"0"` for non-conditional orders).
  trigger_price: Decimal,
  /// The order expiry in Unix milliseconds.
  order_expiry: i64,
  /// The lifecycle status.
  status: OrderStatus,
  /// The trigger status.
  trigger_status: TriggerStatus,
  /// The trigger timestamp in Unix milliseconds (`0` if unset).
  trigger_time: i64,
  /// The parent order index for grouped/TWAP child orders (`0` if none).
  parent_order_index: OrderIndex,
  /// The string-encoded parent order ID.
  #[view(get(const = false))]
  parent_order_id: Utf8Bytes,
  /// First triggered child order ID string.
  #[view(get(const = false))]
  to_trigger_order_id_0: Utf8Bytes,
  /// Second triggered child order ID string.
  #[view(get(const = false))]
  to_trigger_order_id_1: Utf8Bytes,
  /// Sibling order ID string to cancel on fill.
  #[view(get(const = false))]
  to_cancel_order_id_0: Utf8Bytes,
  /// Optional integrator fee collector account index string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_fee_collector_index: Option<Utf8Bytes>,
  /// Optional integrator taker fee string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee: Option<Utf8Bytes>,
  /// Optional integrator maker fee string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee: Option<Utf8Bytes>,
  /// Optional order flags bitmask.
  #[cfg_attr(feature = "serde", serde(default))]
  order_flags: Option<i64>,
  /// The L2 block height.
  block_height: BlockHeight,
  /// The order timestamp in Unix seconds.
  timestamp: i64,
  /// Order creation timestamp in Unix seconds.
  created_at: i64,
  /// Order last-update timestamp in Unix seconds.
  updated_at: i64,
  /// The execution timestamp in Unix microseconds, if present.
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  /// Optional monotonic order version.
  #[cfg_attr(feature = "serde", serde(default))]
  order_version: Option<i64>,
}

/// Response envelope returned by account order endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Orders {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The pagination cursor, if more pages exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// The orders.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  orders: Vec<Order>,
}

/// Account metadata entry returned inside `GET /api/v1/accountMetadata`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountMetadata {
  /// The account index.
  account_index: AccountIndex,
  /// The display name (empty when redacted or unset).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  name: Utf8Bytes,
  /// The display description (empty when redacted or unset).
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  /// Whether this account can invite referrals.
  #[cfg_attr(feature = "serde", serde(default))]
  can_invite: bool,
  /// Referral points share percentage string (`None` when empty or omitted).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  referral_points_percentage: Option<Decimal>,
  /// Whether this account is eligible for RFQ.
  #[cfg_attr(feature = "serde", serde(default))]
  can_rfq: bool,
  /// Market IDs on which this account may submit RFQs.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  can_rfq_market_ids: Vec<Utf8Bytes>,
  /// Whether delegated agent execution is enabled.
  #[cfg_attr(feature = "serde", serde(default))]
  agent_enabled: bool,
  /// Account creation timestamp.
  #[cfg_attr(feature = "serde", serde(default))]
  created_at: i64,
  /// Optional sub-account UI metadata.
  #[cfg_attr(feature = "serde", serde(default))]
  metadata: Option<SubAccountMetadata>,
  /// Optional deployment instance identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  instance: Option<Utf8Bytes>,
}

/// Response envelope returned by `GET /api/v1/accountMetadata`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountMetadatas {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Account metadata entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  account_metadatas: Vec<AccountMetadata>,
  /// The pagination cursor, if more pages exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}

/// Response envelope returned by `POST /api/v1/buyVolumeQuota`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespBuyVolumeQuota {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The L2 USDC payment transfer hash.
  #[view(get(const = false))]
  tx_hash: Utf8Bytes,
  /// The L1 address credited (or to be credited) with the purchased quota.
  #[view(get(by = copy))]
  l1_address: Address,
  /// The purchased volume quota in transactions.
  quota: i64,
  /// Remaining volume quota balance after the purchase (omitted while pending).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  volume_quota_remaining: Option<i64>,
  /// Whether the purchase has been credited or is still pending transfer execution.
  status: VolumeQuotaPurchaseStatus,
}

/// Response envelope returned by `POST /api/v1/changeAccountTier`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespChangeAccountTier {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
}

/// Historical referral kickback rate entry inside [`L1Metadata`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralProgramKickback {
  /// The update timestamp.
  date: i64,
  /// The kickback percentage.
  percentage: Decimal,
}

/// L1 wallet referral and guild-eligibility metadata returned by `GET /api/v1/l1Metadata`.
///
/// Successful responses return this object bare without a top-level `code` field, though optional
/// `code` and `message` fields are accepted if an intermediary includes them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L1Metadata {
  /// Optional status code when included on the wire.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  code: Option<ErrorCode>,
  /// Optional status message when included on the wire.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The queried Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Whether the wallet can invite referrals.
  can_invite: bool,
  /// Referral points share percentage (`None` when empty).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  referral_points_percentage: Option<Decimal>,
  /// Current referral program kickback percentage (`None` when empty).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  referral_program_kickback: Option<Decimal>,
  /// Historical referral kickback percentage updates.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  referral_program_kickback_history: Vec<ReferralProgramKickback>,
  /// Whether the wallet is eligible to create a guild.
  #[cfg_attr(feature = "serde", serde(default))]
  can_create_guild: bool,
}

/// Ranking entry inside [`PnlLeaderboard`] (`GET /api/v1/pnlLeaderboard`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PnlLeaderboardEntry {
  /// Rank within the filtered result set.
  rank: i64,
  /// Wallet Ethereum L1 address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Total account value in USD.
  account_value: f64,
  /// Realized and unrealized PnL in USD.
  pnl: f64,
  /// Return on investment percentage.
  roi: f64,
  /// Trading volume in USD.
  volume: f64,
  /// Current profitable streak count.
  #[cfg_attr(feature = "serde", serde(default))]
  streak: i64,
  /// Longest profitable streak count.
  #[cfg_attr(feature = "serde", serde(default))]
  longest_streak: i64,
  /// Signed net open position notional in USD.
  #[cfg_attr(feature = "serde", serde(default))]
  net_position: f64,
  /// Largest single open position notional in USD.
  #[cfg_attr(feature = "serde", serde(default))]
  biggest_position_value: f64,
  /// Asset symbol of the largest open position, if any.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  biggest_position_asset: Option<Utf8Bytes>,
  /// Percentage of exposure on the long side, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  long_percentage: Option<f64>,
  /// Percentage of exposure on the short side, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  short_percentage: Option<f64>,
  /// Global leaderboard rank across all wallets, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  global_rank: Option<i64>,
  /// Associated guild identifier, if the wallet belongs to a guild.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild_id: Option<i64>,
  /// Associated guild display name, if the wallet belongs to a guild.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild_name: Option<Utf8Bytes>,
}

/// Response envelope returned by `GET /api/v1/pnlLeaderboard`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PnlLeaderboard {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Leaderboard entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  entries: Vec<PnlLeaderboardEntry>,
  /// Total number of ranked entries matching the query.
  total: i64,
  /// Leaderboard snapshot timestamp in Unix seconds.
  updated_at: i64,
}

/// Response envelope returned by `GET /api/v1/getMakerOnlyApiKeys`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetMakerOnlyApiKeys {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// API key indices currently marked as maker-only.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  api_key_indexes: Vec<ApiKeyIndex>,
  /// Unix timestamp when maker-only API key settings may next be changed, if reported
  /// (`0` when no cooldown is active).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_change_at: Option<i64>,
}

/// Response envelope returned by `POST /api/v1/setMakerOnlyApiKeys`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespSetMakerOnlyApiKeys {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
}

/// Order fill or deleverage/settlement fill entry inside [`OrderFills`] (`GET /api/v1/accountOrderFills`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderFill {
  /// The market ID.
  market_id: MarketId,
  /// Fill execution timestamp in Unix milliseconds.
  timestamp: i64,
  /// `true` for an ask (sell) fill, `false` for a bid (buy) fill.
  is_ask: bool,
  /// Filled base amount.
  base_amount: Decimal,
  /// Filled quote amount.
  quote_amount: Decimal,
  /// Whether this entry came from a filled order, deleverage, or market settlement.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  fill_type: OrderFillType,
  /// Order index string (`"0"` for deleverage and market-settlement fills).
  #[view(get(const = false))]
  order_id: Utf8Bytes,
  /// Trade ID string (`"0"` for order fills).
  #[view(get(const = false))]
  trade_id: Utf8Bytes,
}

/// Response envelope returned by `GET /api/v1/accountOrderFills`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderFills {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The pagination cursor, if more filled orders exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// The queried market ID.
  market_id: MarketId,
  /// Filled order, deleverage, and market-settlement entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  fills: Vec<OrderFill>,
}

/// Response envelope returned by `GET /api/v1/export`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExportData {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Presigned download URL for the exported account data.
  #[view(get(const = false))]
  data_url: String,
}

/// Response envelope returned by `GET /api/v1/export/historicalTrades`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HistoricalTradesExportData {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Presigned S3 URL for one UTC day of historical trades.
  #[view(get(const = false))]
  data_url: String,
  /// Presigned URL expiration timestamp (RFC 3339 UTC date-time).
  #[view(get(by = copy))]
  expires_at: Timestamp,
}
