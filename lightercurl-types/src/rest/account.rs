use std::{collections::BTreeMap, string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  enums::{
    AccountTradingMode, AssetMarginMode, ErrorCode, FundingDirection, KeyType, LiquidationType,
    MarginMode, MarketKind, OrderStatus, OrderType, PositionSign, TimeInForce, TriggerStatus,
  },
  ids::{
    AccountIndex, ApiKeyIndex, AssetId, BlockHeight, ClientOrderIndex, MarketId, Nonce, OrderIndex,
  },
};

/// Spot / collateral asset balance held by an account (`AccountAsset`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountAsset {
  symbol: SmolStr,
  asset_id: AssetId,
  balance: Decimal,
  locked_balance: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  margin_mode: Option<AssetMarginMode>,
  #[cfg_attr(feature = "serde", serde(default))]
  margin_balance: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  multiplier: Option<Decimal>,
}

impl AccountAsset {
  /// Returns the asset symbol (for example `"ETH"`, `"USDC"`).
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the asset ID.
  #[inline]
  pub const fn asset_id(&self) -> AssetId {
    self.asset_id
  }

  /// Returns total spot balance in coin units.
  #[inline]
  pub const fn balance(&self) -> Decimal {
    self.balance
  }

  /// Returns balance locked in open spot orders.
  #[inline]
  pub const fn locked_balance(&self) -> Decimal {
    self.locked_balance
  }

  /// Returns multi-asset margin eligibility mode, if reported.
  #[inline]
  pub const fn margin_mode(&self) -> Option<AssetMarginMode> {
    self.margin_mode
  }

  /// Returns balance allocated to margin, if reported.
  #[inline]
  pub const fn margin_balance(&self) -> Option<Decimal> {
    self.margin_balance
  }

  /// Returns asset multiplier, if reported.
  #[inline]
  pub const fn multiplier(&self) -> Option<Decimal> {
    self.multiplier
  }
}

/// Open perpetual position held by an account (`AccountPosition`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountPosition {
  market_id: MarketId,
  symbol: SmolStr,
  initial_margin_fraction: Decimal,
  open_order_count: i64,
  pending_order_count: i64,
  position_tied_order_count: i64,
  sign: PositionSign,
  position: Decimal,
  avg_entry_price: Decimal,
  position_value: Decimal,
  unrealized_pnl: Decimal,
  realized_pnl: Decimal,
  liquidation_price: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  total_funding_paid_out: Option<Decimal>,
  margin_mode: MarginMode,
  #[cfg_attr(feature = "serde", serde(default))]
  margin_set_flag: Option<i32>,
  allocated_margin: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  total_discount: Option<Decimal>,
}

impl AccountPosition {
  /// Returns the perpetual market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the market symbol.
  #[inline]
  pub fn symbol(&self) -> &str {
    self.symbol.as_str()
  }

  /// Returns the configured initial margin fraction percentage string.
  #[inline]
  pub const fn initial_margin_fraction(&self) -> Decimal {
    self.initial_margin_fraction
  }

  /// Returns the number of active resting orders on this market.
  #[inline]
  pub const fn open_order_count(&self) -> i64 {
    self.open_order_count
  }

  /// Returns the number of pending conditional orders on this market.
  #[inline]
  pub const fn pending_order_count(&self) -> i64 {
    self.pending_order_count
  }

  /// Returns the number of position-tied orders on this market.
  #[inline]
  pub const fn position_tied_order_count(&self) -> i64 {
    self.position_tied_order_count
  }

  /// Returns the signed direction (`Long` = `1`, `Short` = `-1`).
  #[inline]
  pub const fn sign(&self) -> PositionSign {
    self.sign
  }

  /// Returns the unsigned position magnitude in base units.
  #[inline]
  pub const fn position(&self) -> Decimal {
    self.position
  }

  /// Returns the average entry price.
  #[inline]
  pub const fn avg_entry_price(&self) -> Decimal {
    self.avg_entry_price
  }

  /// Returns the mark notional position value.
  #[inline]
  pub const fn position_value(&self) -> Decimal {
    self.position_value
  }

  /// Returns unrealized PnL in USDC.
  #[inline]
  pub const fn unrealized_pnl(&self) -> Decimal {
    self.unrealized_pnl
  }

  /// Returns cumulative realized PnL in USDC.
  #[inline]
  pub const fn realized_pnl(&self) -> Decimal {
    self.realized_pnl
  }

  /// Returns the estimated liquidation price (`"0"` if no liquidation price applies).
  #[inline]
  pub const fn liquidation_price(&self) -> Decimal {
    self.liquidation_price
  }

  /// Returns cumulative funding paid out (omitted when zero).
  #[inline]
  pub const fn total_funding_paid_out(&self) -> Option<Decimal> {
    self.total_funding_paid_out
  }

  /// Returns whether this market uses cross or isolated margin.
  #[inline]
  pub const fn margin_mode(&self) -> MarginMode {
    self.margin_mode
  }

  /// Returns the margin-set flag, if reported.
  #[inline]
  pub const fn margin_set_flag(&self) -> Option<i32> {
    self.margin_set_flag
  }

  /// Returns USDC margin allocated to an isolated position.
  #[inline]
  pub const fn allocated_margin(&self) -> Decimal {
    self.allocated_margin
  }

  /// Returns cumulative funding fee discount, if reported.
  #[inline]
  pub const fn total_discount(&self) -> Option<Decimal> {
    self.total_discount
  }
}

/// Binary-options position held by an account (`AccountBinaryOptionsPosition`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountBinaryOptionsPosition {
  market_id: MarketId,
  entry_quote: Decimal,
  avg_entry_price: Decimal,
  sign: PositionSign,
  size: Decimal,
}

impl AccountBinaryOptionsPosition {
  /// Returns the binary-options market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns total quote cost of the position.
  #[inline]
  pub const fn entry_quote(&self) -> Decimal {
    self.entry_quote
  }

  /// Returns average price paid for the held outcome.
  #[inline]
  pub const fn avg_entry_price(&self) -> Decimal {
    self.avg_entry_price
  }

  /// Returns `PositionSign::Long` (YES/Up) or `PositionSign::Short` (NO/Down).
  #[inline]
  pub const fn sign(&self) -> PositionSign {
    self.sign
  }

  /// Returns the unsigned contract size.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }
}

/// Account holding of public or staking pool shares (`PublicPoolShare`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicPoolShare {
  public_pool_index: AccountIndex,
  shares_amount: i64,
  entry_usdc: Decimal,
  principal_amount: Decimal,
  entry_timestamp: i64,
}

impl PublicPoolShare {
  /// Returns the pool account index.
  #[inline]
  pub const fn public_pool_index(&self) -> AccountIndex {
    self.public_pool_index
  }

  /// Returns the integer number of pool shares held.
  #[inline]
  pub const fn shares_amount(&self) -> i64 {
    self.shares_amount
  }

  /// Returns initial USDC entry valuation.
  #[inline]
  pub const fn entry_usdc(&self) -> Decimal {
    self.entry_usdc
  }

  /// Returns principal amount.
  #[inline]
  pub const fn principal_amount(&self) -> Decimal {
    self.principal_amount
  }

  /// Returns the entry timestamp.
  #[inline]
  pub const fn entry_timestamp(&self) -> i64 {
    self.entry_timestamp
  }
}

/// Daily return data point inside [`PublicPoolInfo`].
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DailyReturn {
  timestamp: i64,
  daily_return: f64,
}

impl DailyReturn {
  /// Returns the day timestamp in Unix seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the fractional daily return.
  #[inline]
  pub const fn daily_return(&self) -> f64 {
    self.daily_return
  }
}

/// Historical pool share price sample inside [`PublicPoolInfo`].
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SharePrice {
  timestamp: i64,
  share_price: f64,
}

impl SharePrice {
  /// Returns the sample timestamp in Unix seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the share price in USDC.
  #[inline]
  pub const fn share_price(&self) -> f64 {
    self.share_price
  }
}

/// Strategy collateral slot inside [`PublicPoolInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Strategy {
  collateral: Decimal,
}

impl Strategy {
  /// Returns USDC collateral assigned to this strategy slot.
  #[inline]
  pub const fn collateral(&self) -> Decimal {
    self.collateral
  }
}

/// Detailed performance and share metrics for a public pool (`PublicPoolInfo`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicPoolInfo {
  status: u8,
  operator_fee: Decimal,
  min_operator_share_rate: Decimal,
  total_shares: i64,
  operator_shares: i64,
  annual_percentage_yield: f64,
  sharpe_ratio: f64,
  #[cfg_attr(feature = "serde", serde(default))]
  daily_returns: Vec<DailyReturn>,
  #[cfg_attr(feature = "serde", serde(default))]
  share_prices: Vec<SharePrice>,
  #[cfg_attr(feature = "serde", serde(default))]
  strategies: Vec<Strategy>,
}

impl PublicPoolInfo {
  /// Returns the pool status flag.
  #[inline]
  pub const fn status(&self) -> u8 {
    self.status
  }

  /// Returns the operator fee rate.
  #[inline]
  pub const fn operator_fee(&self) -> Decimal {
    self.operator_fee
  }

  /// Returns the minimum operator share ownership ratio.
  #[inline]
  pub const fn min_operator_share_rate(&self) -> Decimal {
    self.min_operator_share_rate
  }

  /// Returns total pool shares outstanding.
  #[inline]
  pub const fn total_shares(&self) -> i64 {
    self.total_shares
  }

  /// Returns shares held by the pool operator.
  #[inline]
  pub const fn operator_shares(&self) -> i64 {
    self.operator_shares
  }

  /// Returns annualized percentage yield.
  #[inline]
  pub const fn annual_percentage_yield(&self) -> f64 {
    self.annual_percentage_yield
  }

  /// Returns Sharpe ratio.
  #[inline]
  pub const fn sharpe_ratio(&self) -> f64 {
    self.sharpe_ratio
  }

  /// Returns historical daily return points.
  #[inline]
  pub fn daily_returns(&self) -> &[DailyReturn] {
    &self.daily_returns
  }

  /// Returns historical share price points.
  #[inline]
  pub fn share_prices(&self) -> &[SharePrice] {
    &self.share_prices
  }

  /// Returns per-strategy collateral allocations.
  #[inline]
  pub fn strategies(&self) -> &[Strategy] {
    &self.strategies
  }
}

/// Pending LIT staking unlock entry (`PendingUnlock`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PendingUnlock {
  unlock_timestamp: i64,
  asset_index: AssetId,
  amount: Decimal,
}

impl PendingUnlock {
  /// Returns the unlock timestamp.
  #[inline]
  pub const fn unlock_timestamp(&self) -> i64 {
    self.unlock_timestamp
  }

  /// Returns the unlocking asset ID.
  #[inline]
  pub const fn asset_index(&self) -> AssetId {
    self.asset_index
  }

  /// Returns the unlocking amount.
  #[inline]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }
}

/// Approved integrator fee cap record inside [`DetailedAccount`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApprovedIntegrator {
  account_index: AccountIndex,
  name: SmolStr,
  max_perps_taker_fee: i32,
  max_perps_maker_fee: i32,
  max_spot_taker_fee: i32,
  max_spot_maker_fee: i32,
  approval_expiry: i64,
}

impl ApprovedIntegrator {
  /// Returns the approved integrator's account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the integrator display name.
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns maximum perpetual taker fee in millionths.
  #[inline]
  pub const fn max_perps_taker_fee(&self) -> i32 {
    self.max_perps_taker_fee
  }

  /// Returns maximum perpetual maker fee in millionths.
  #[inline]
  pub const fn max_perps_maker_fee(&self) -> i32 {
    self.max_perps_maker_fee
  }

  /// Returns maximum spot taker fee in millionths.
  #[inline]
  pub const fn max_spot_taker_fee(&self) -> i32 {
    self.max_spot_taker_fee
  }

  /// Returns maximum spot maker fee in millionths.
  #[inline]
  pub const fn max_spot_maker_fee(&self) -> i32 {
    self.max_spot_maker_fee
  }

  /// Returns approval expiry timestamp in Unix milliseconds.
  #[inline]
  pub const fn approval_expiry(&self) -> i64 {
    self.approval_expiry
  }
}

/// UI metadata attached to a sub-account (`SubAccountMetadata`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountMetadata {
  #[cfg_attr(feature = "serde", serde(default))]
  color: SmolStr,
}

impl SubAccountMetadata {
  /// Returns the display color label (may be empty).
  #[inline]
  pub fn color(&self) -> &str {
    self.color.as_str()
  }
}

/// Account summary item returned inside `GET /api/v1/accountsByL1Address`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Account {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  account_type: u8,
  account_trading_mode: AccountTradingMode,
  index: AccountIndex,
  l1_address: Address,
  cancel_all_time: i64,
  total_order_count: i64,
  total_isolated_order_count: i64,
  pending_order_count: i64,
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  available_balance: Option<Decimal>,
  status: u8,
  collateral: Decimal,
  transaction_time: i64,
}

impl Account {
  /// Returns the nested status code (normally `0`).
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the account type code (`0` = regular, `2` = public pool, `3` = LLP, `4` = staking pool).
  #[inline]
  pub const fn account_type(&self) -> u8 {
    self.account_type
  }

  /// Returns the account trading mode (`Classic` or `Unified`).
  #[inline]
  pub const fn account_trading_mode(&self) -> AccountTradingMode {
    self.account_trading_mode
  }

  /// Returns the account index.
  #[inline]
  pub const fn index(&self) -> AccountIndex {
    self.index
  }

  /// Returns the owning Ethereum L1 address.
  #[inline]
  pub const fn l1_address(&self) -> Address {
    self.l1_address
  }

  /// Returns the scheduled dead-man's-switch cancel-all timestamp (`0` if unset).
  #[inline]
  pub const fn cancel_all_time(&self) -> i64 {
    self.cancel_all_time
  }

  /// Returns the total active order count.
  #[inline]
  pub const fn total_order_count(&self) -> i64 {
    self.total_order_count
  }

  /// Returns the total isolated active order count.
  #[inline]
  pub const fn total_isolated_order_count(&self) -> i64 {
    self.total_isolated_order_count
  }

  /// Returns the pending conditional order count.
  #[inline]
  pub const fn pending_order_count(&self) -> i64 {
    self.pending_order_count
  }

  /// Returns available USDC balance (`None` when the API omits or sends `""`).
  #[inline]
  pub const fn available_balance(&self) -> Option<Decimal> {
    self.available_balance
  }

  /// Returns the account status flag (`1` = active).
  #[inline]
  pub const fn status(&self) -> u8 {
    self.status
  }

  /// Returns USDC collateral.
  #[inline]
  pub const fn collateral(&self) -> Decimal {
    self.collateral
  }

  /// Returns the last update timestamp in Unix microseconds.
  #[inline]
  pub const fn transaction_time(&self) -> i64 {
    self.transaction_time
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Response envelope returned by `GET /api/v1/accountsByL1Address`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccounts {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  l1_address: Address,
  sub_accounts: Vec<Account>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<SmolStr>,
}

impl SubAccounts {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the queried Ethereum L1 address.
  #[inline]
  pub const fn l1_address(&self) -> Address {
    self.l1_address
  }

  /// Returns all accounts owned by the L1 address (the first entry is the master account).
  #[inline]
  pub fn sub_accounts(&self) -> &[Account] {
    &self.sub_accounts
  }

  /// Returns the pagination cursor, if present.
  #[inline]
  pub fn next_cursor(&self) -> Option<&str> {
    self.next_cursor.as_deref()
  }
}

/// Full account state returned inside `GET /api/v1/account`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DetailedAccount {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  account_type: u8,
  account_trading_mode: AccountTradingMode,
  index: AccountIndex,
  l1_address: Address,
  cancel_all_time: i64,
  total_order_count: i64,
  total_isolated_order_count: i64,
  pending_order_count: i64,
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  available_balance: Option<Decimal>,
  status: u8,
  collateral: Decimal,
  transaction_time: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  account_index: Option<AccountIndex>,
  #[cfg_attr(feature = "serde", serde(default))]
  name: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  #[cfg_attr(feature = "serde", serde(default))]
  can_invite: bool,
  #[cfg_attr(feature = "serde", serde(default))]
  referral_points_percentage: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  can_rfq: bool,
  #[cfg_attr(feature = "serde", serde(default))]
  can_rfq_market_ids: Vec<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  agent_enabled: bool,
  #[cfg_attr(feature = "serde", serde(default))]
  created_at: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  metadata: Option<SubAccountMetadata>,
  #[cfg_attr(feature = "serde", serde(default))]
  positions: Vec<AccountPosition>,
  #[cfg_attr(feature = "serde", serde(default))]
  bo_positions: Vec<AccountBinaryOptionsPosition>,
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Vec<AccountAsset>,
  total_asset_value: Decimal,
  cross_asset_value: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  cross_initial_margin_requirement: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  cross_maintenance_margin_requirement: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  pool_info: Option<PublicPoolInfo>,
  #[cfg_attr(feature = "serde", serde(default))]
  shares: Vec<PublicPoolShare>,
  #[cfg_attr(feature = "serde", serde(default))]
  pending_unlocks: Vec<PendingUnlock>,
  #[cfg_attr(feature = "serde", serde(default))]
  approved_integrators: Vec<ApprovedIntegrator>,
  #[cfg_attr(feature = "serde", serde(default))]
  instance: Option<SmolStr>,
}

impl DetailedAccount {
  /// Returns the account index.
  #[inline]
  pub const fn index(&self) -> AccountIndex {
    self.index
  }

  /// Returns the account type code.
  #[inline]
  pub const fn account_type(&self) -> u8 {
    self.account_type
  }

  /// Returns the account trading mode (`Classic` or `Unified`).
  #[inline]
  pub const fn account_trading_mode(&self) -> AccountTradingMode {
    self.account_trading_mode
  }

  /// Returns the owning Ethereum L1 address.
  #[inline]
  pub const fn l1_address(&self) -> Address {
    self.l1_address
  }

  /// Returns available USDC balance, if non-empty.
  #[inline]
  pub const fn available_balance(&self) -> Option<Decimal> {
    self.available_balance
  }

  /// Returns USDC collateral.
  #[inline]
  pub const fn collateral(&self) -> Decimal {
    self.collateral
  }

  /// Returns total account asset value in USD.
  #[inline]
  pub const fn total_asset_value(&self) -> Decimal {
    self.total_asset_value
  }

  /// Returns cross-margin account asset value in USD.
  #[inline]
  pub const fn cross_asset_value(&self) -> Decimal {
    self.cross_asset_value
  }

  /// Returns cross initial margin requirement, if reported.
  #[inline]
  pub const fn cross_initial_margin_requirement(&self) -> Option<Decimal> {
    self.cross_initial_margin_requirement
  }

  /// Returns cross maintenance margin requirement, if reported.
  #[inline]
  pub const fn cross_maintenance_margin_requirement(&self) -> Option<Decimal> {
    self.cross_maintenance_margin_requirement
  }

  /// Returns open perpetual positions.
  #[inline]
  pub fn positions(&self) -> &[AccountPosition] {
    &self.positions
  }

  /// Returns open binary-options positions.
  #[inline]
  pub fn bo_positions(&self) -> &[AccountBinaryOptionsPosition] {
    &self.bo_positions
  }

  /// Returns spot and collateral asset balances.
  #[inline]
  pub fn assets(&self) -> &[AccountAsset] {
    &self.assets
  }

  /// Returns public pool performance details if this account is a public pool.
  #[inline]
  pub const fn pool_info(&self) -> Option<&PublicPoolInfo> {
    self.pool_info.as_ref()
  }

  /// Returns pool shares held by this account.
  #[inline]
  pub fn shares(&self) -> &[PublicPoolShare] {
    &self.shares
  }

  /// Returns pending staking unlocks.
  #[inline]
  pub fn pending_unlocks(&self) -> &[PendingUnlock] {
    &self.pending_unlocks
  }

  /// Returns approved third-party integrators.
  #[inline]
  pub fn approved_integrators(&self) -> &[ApprovedIntegrator] {
    &self.approved_integrators
  }

  /// Returns the display name.
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the display description.
  #[inline]
  pub fn description(&self) -> &str {
    self.description.as_str()
  }

  /// Returns the last update timestamp in Unix microseconds.
  #[inline]
  pub const fn transaction_time(&self) -> i64 {
    self.transaction_time
  }

  /// Returns the `code` field (`code`).
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the `cancel_all_time` field (`cancel all time`).
  #[inline]
  pub const fn cancel_all_time(&self) -> i64 {
    self.cancel_all_time
  }

  /// Returns the `total_order_count` field (`total order count`).
  #[inline]
  pub const fn total_order_count(&self) -> i64 {
    self.total_order_count
  }

  /// Returns the `total_isolated_order_count` field (`total isolated order count`).
  #[inline]
  pub const fn total_isolated_order_count(&self) -> i64 {
    self.total_isolated_order_count
  }

  /// Returns the `pending_order_count` field (`pending order count`).
  #[inline]
  pub const fn pending_order_count(&self) -> i64 {
    self.pending_order_count
  }

  /// Returns the `status` field (`status`).
  #[inline]
  pub const fn status(&self) -> u8 {
    self.status
  }

  /// Returns the optional `account_index` value.
  #[inline]
  pub const fn account_index(&self) -> Option<AccountIndex> {
    self.account_index
  }

  /// Returns the `can_invite` field (`can invite`).
  #[inline]
  pub const fn can_invite(&self) -> bool {
    self.can_invite
  }

  /// Returns the `referral_points_percentage` string.
  #[inline]
  pub fn referral_points_percentage(&self) -> &str {
    self.referral_points_percentage.as_str()
  }

  /// Returns the `can_rfq` field (`can rfq`).
  #[inline]
  pub const fn can_rfq(&self) -> bool {
    self.can_rfq
  }

  /// Returns the `can_rfq_market_ids` items.
  #[inline]
  pub fn can_rfq_market_ids(&self) -> &[SmolStr] {
    &self.can_rfq_market_ids
  }

  /// Returns the `agent_enabled` field (`agent enabled`).
  #[inline]
  pub const fn agent_enabled(&self) -> bool {
    self.agent_enabled
  }

  /// Returns the `created_at` field (`created at`).
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the optional `metadata` value.
  #[inline]
  pub const fn metadata(&self) -> Option<&SubAccountMetadata> {
    self.metadata.as_ref()
  }

  /// Returns the optional `instance` string.
  #[inline]
  pub fn instance(&self) -> Option<&str> {
    self.instance.as_deref()
  }
}

/// Response envelope returned by `GET /api/v1/account`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DetailedAccounts {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  total: i64,
  accounts: Vec<DetailedAccount>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<SmolStr>,
}

impl DetailedAccounts {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the total matching account count.
  #[inline]
  pub const fn total(&self) -> i64 {
    self.total
  }

  /// Returns the detailed account records.
  #[inline]
  pub fn accounts(&self) -> &[DetailedAccount] {
    &self.accounts
  }

  /// Returns the pagination cursor, if present.
  #[inline]
  pub fn next_cursor(&self) -> Option<&str> {
    self.next_cursor.as_deref()
  }
}

/// Public pool summary returned by `GET /api/v1/publicPoolsMetadata`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicPoolMetadata {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  account_index: AccountIndex,
  #[cfg_attr(feature = "serde", serde(default))]
  created_at: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  master_account_index: Option<AccountIndex>,
  account_type: u8,
  name: SmolStr,
  l1_address: Address,
  annual_percentage_yield: f64,
  #[cfg_attr(feature = "serde", serde(default))]
  sharpe_ratio: Option<f64>,
  status: u8,
  operator_fee: Decimal,
  total_asset_value: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  total_spot_value: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  total_perps_value: Option<Decimal>,
  total_shares: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  account_share: Option<PublicPoolShare>,
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Vec<AccountAsset>,
}

impl PublicPoolMetadata {
  /// Returns the pool account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the pool name.
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the pool operator's L1 address.
  #[inline]
  pub const fn l1_address(&self) -> Address {
    self.l1_address
  }

  /// Returns pool APY.
  #[inline]
  pub const fn annual_percentage_yield(&self) -> f64 {
    self.annual_percentage_yield
  }

  /// Returns pool Sharpe ratio, if reported.
  #[inline]
  pub const fn sharpe_ratio(&self) -> Option<f64> {
    self.sharpe_ratio
  }

  /// Returns total pool asset value in USDC.
  #[inline]
  pub const fn total_asset_value(&self) -> Decimal {
    self.total_asset_value
  }

  /// Returns total pool shares.
  #[inline]
  pub const fn total_shares(&self) -> i64 {
    self.total_shares
  }

  /// Returns pool assets.
  #[inline]
  pub fn assets(&self) -> &[AccountAsset] {
    &self.assets
  }

  /// Returns the `code` field (`code`).
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the `created_at` field (`created at`).
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the optional `master_account_index` value.
  #[inline]
  pub const fn master_account_index(&self) -> Option<AccountIndex> {
    self.master_account_index
  }

  /// Returns the `account_type` field (`account type`).
  #[inline]
  pub const fn account_type(&self) -> u8 {
    self.account_type
  }

  /// Returns the `status` field (`status`).
  #[inline]
  pub const fn status(&self) -> u8 {
    self.status
  }

  /// Returns the `operator_fee` field (`operator fee`).
  #[inline]
  pub const fn operator_fee(&self) -> Decimal {
    self.operator_fee
  }

  /// Returns the optional `total_spot_value` value.
  #[inline]
  pub const fn total_spot_value(&self) -> Option<Decimal> {
    self.total_spot_value
  }

  /// Returns the optional `total_perps_value` value.
  #[inline]
  pub const fn total_perps_value(&self) -> Option<Decimal> {
    self.total_perps_value
  }

  /// Returns the optional `account_share` value.
  #[inline]
  pub const fn account_share(&self) -> Option<PublicPoolShare> {
    self.account_share
  }
}

/// Response envelope returned by `GET /api/v1/publicPoolsMetadata`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespPublicPoolsMetadata {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  public_pools: Vec<PublicPoolMetadata>,
}

impl RespPublicPoolsMetadata {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns public pool metadata records.
  #[inline]
  pub fn public_pools(&self) -> &[PublicPoolMetadata] {
    &self.public_pools
  }
}

/// Market series whitelist entry inside [`ApiKeyRestrictions`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiKeySeries {
  creator_account_index: AccountIndex,
  tag: SmolStr,
}

impl ApiKeySeries {
  /// Returns the series creator account index.
  #[inline]
  pub const fn creator_account_index(&self) -> AccountIndex {
    self.creator_account_index
  }

  /// Returns the series tag (for example `"btc-updown-5m"`).
  #[inline]
  pub fn tag(&self) -> &str {
    self.tag.as_str()
  }
}

/// Optional market, IP, and expiry restrictions configured on an [`ApiKey`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiKeyRestrictions {
  #[cfg_attr(feature = "serde", serde(default))]
  market_ids: Vec<MarketId>,
  #[cfg_attr(feature = "serde", serde(default))]
  series: Vec<ApiKeySeries>,
  #[cfg_attr(feature = "serde", serde(default))]
  allowed_ips: Vec<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  valid_until: i64,
}

impl ApiKeyRestrictions {
  /// Returns whitelisted market IDs (empty means unrestricted).
  #[inline]
  pub fn market_ids(&self) -> &[MarketId] {
    &self.market_ids
  }

  /// Returns whitelisted binary-options series.
  #[inline]
  pub fn series(&self) -> &[ApiKeySeries] {
    &self.series
  }

  /// Returns whitelisted client IP addresses (empty means unrestricted).
  #[inline]
  pub fn allowed_ips(&self) -> &[SmolStr] {
    &self.allowed_ips
  }

  /// Returns expiry timestamp in Unix seconds (`0` means no expiry).
  #[inline]
  pub const fn valid_until(&self) -> i64 {
    self.valid_until
  }
}

/// Registered delegated API key slot (`GET /api/v1/apikeys`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiKey {
  account_index: AccountIndex,
  api_key_index: ApiKeyIndex,
  nonce: Nonce,
  #[cfg_attr(feature = "serde", serde(default))]
  key_type: Option<KeyType>,
  public_key: SmolStr,
  transaction_time: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  restrictions: Option<ApiKeyRestrictions>,
}

impl ApiKey {
  /// Returns the owning account index.
  #[inline]
  pub const fn account_index(&self) -> AccountIndex {
    self.account_index
  }

  /// Returns the API key slot index (`0..=254`).
  #[inline]
  pub const fn api_key_index(&self) -> ApiKeyIndex {
    self.api_key_index
  }

  /// Returns the current on-chain nonce for this API key.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the cryptographic key type (`Schnorr` or `Ecdsa`), if reported.
  #[inline]
  pub const fn key_type(&self) -> Option<KeyType> {
    self.key_type
  }

  /// Returns the lowercase hex-encoded public key (40-byte Schnorr or 33-byte compressed ECDSA).
  #[inline]
  pub fn public_key(&self) -> &str {
    self.public_key.as_str()
  }

  /// Returns the last-update transaction time in Unix microseconds.
  #[inline]
  pub const fn transaction_time(&self) -> i64 {
    self.transaction_time
  }

  /// Returns optional IP/market/expiry restrictions configured on this key.
  #[inline]
  pub const fn restrictions(&self) -> Option<&ApiKeyRestrictions> {
    self.restrictions.as_ref()
  }
}

/// Response envelope returned by `GET /api/v1/apikeys`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountApiKeys {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  api_keys: Vec<ApiKey>,
}

impl AccountApiKeys {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns registered API keys for the account.
  #[inline]
  pub fn api_keys(&self) -> &[ApiKey] {
    &self.api_keys
  }
}

/// Next expected nonce returned by `GET /api/v1/nextNonce`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NextNonce {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  nonce: Nonce,
}

impl NextNonce {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the next expected transaction nonce for the queried `(account_index, api_key_index)`.
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }
}

/// Account trading limits and tier configuration (`GET /api/v1/accountLimits`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountLimits {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  max_llp_percentage: i32,
  user_tier: SmolStr,
  can_create_public_pool: bool,
  max_llp_amount: Decimal,
  current_maker_fee_tick: i32,
  current_taker_fee_tick: i32,
  effective_lit_stakes: Decimal,
  leased_lit: Decimal,
  user_tier_name: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  user_tier_last_update: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  bo_user_tier_name: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  bo_fee_rate: Option<f64>,
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_remaining: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_cap: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  volume_quota_purchase_cap: Option<SmolStr>,
}

impl AccountLimits {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the current tier slug.
  #[inline]
  pub fn user_tier(&self) -> &str {
    self.user_tier.as_str()
  }

  /// Returns the current maker fee in ticks.
  #[inline]
  pub const fn current_maker_fee_tick(&self) -> i32 {
    self.current_maker_fee_tick
  }

  /// Returns the current taker fee in ticks.
  #[inline]
  pub const fn current_taker_fee_tick(&self) -> i32 {
    self.current_taker_fee_tick
  }

  /// Returns remaining transaction volume quota, if reported.
  #[inline]
  pub fn volume_quota_remaining(&self) -> Option<&str> {
    self.volume_quota_remaining.as_deref()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the `max_llp_percentage` field (`max llp percentage`).
  #[inline]
  pub const fn max_llp_percentage(&self) -> i32 {
    self.max_llp_percentage
  }

  /// Returns the `can_create_public_pool` field (`can create public pool`).
  #[inline]
  pub const fn can_create_public_pool(&self) -> bool {
    self.can_create_public_pool
  }

  /// Returns the `max_llp_amount` field (`max llp amount`).
  #[inline]
  pub const fn max_llp_amount(&self) -> Decimal {
    self.max_llp_amount
  }

  /// Returns the `effective_lit_stakes` field (`effective lit stakes`).
  #[inline]
  pub const fn effective_lit_stakes(&self) -> Decimal {
    self.effective_lit_stakes
  }

  /// Returns the `leased_lit` field (`leased lit`).
  #[inline]
  pub const fn leased_lit(&self) -> Decimal {
    self.leased_lit
  }

  /// Returns the `user_tier_name` string.
  #[inline]
  pub fn user_tier_name(&self) -> &str {
    self.user_tier_name.as_str()
  }

  /// Returns the optional `user_tier_last_update` value.
  #[inline]
  pub const fn user_tier_last_update(&self) -> Option<i64> {
    self.user_tier_last_update
  }

  /// Returns the optional `bo_user_tier_name` string.
  #[inline]
  pub fn bo_user_tier_name(&self) -> Option<&str> {
    self.bo_user_tier_name.as_deref()
  }

  /// Returns the optional `bo_fee_rate` value.
  #[inline]
  pub const fn bo_fee_rate(&self) -> Option<f64> {
    self.bo_fee_rate
  }

  /// Returns the optional `volume_quota_cap` string.
  #[inline]
  pub fn volume_quota_cap(&self) -> Option<&str> {
    self.volume_quota_cap.as_deref()
  }

  /// Returns the optional `volume_quota_purchase_cap` string.
  #[inline]
  pub fn volume_quota_purchase_cap(&self) -> Option<&str> {
    self.volume_quota_purchase_cap.as_deref()
  }
}

/// Account PnL time-series point inside [`AccountPnL`].
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PnLEntry {
  timestamp: i64,
  trade_pnl: f64,
  inflow: f64,
  outflow: f64,
  pool_pnl: f64,
  pool_inflow: f64,
  pool_outflow: f64,
  pool_total_shares: f64,
  spot_inflow: f64,
  spot_outflow: f64,
  #[cfg_attr(feature = "serde", serde(default))]
  staked_lit: Option<f64>,
  staking_inflow: f64,
  staking_outflow: f64,
  staking_pnl: f64,
  trade_spot_pnl: f64,
  volume: f64,
}

impl PnLEntry {
  /// Returns the sample timestamp in Unix seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns cumulative perpetual trade PnL.
  #[inline]
  pub const fn trade_pnl(&self) -> f64 {
    self.trade_pnl
  }

  /// Returns cumulative trading volume.
  #[inline]
  pub const fn volume(&self) -> f64 {
    self.volume
  }

  /// Returns the `inflow` field (`inflow`).
  #[inline]
  pub const fn inflow(&self) -> f64 {
    self.inflow
  }

  /// Returns the `outflow` field (`outflow`).
  #[inline]
  pub const fn outflow(&self) -> f64 {
    self.outflow
  }

  /// Returns the `pool_pnl` field (`pool pnl`).
  #[inline]
  pub const fn pool_pnl(&self) -> f64 {
    self.pool_pnl
  }

  /// Returns the `pool_inflow` field (`pool inflow`).
  #[inline]
  pub const fn pool_inflow(&self) -> f64 {
    self.pool_inflow
  }

  /// Returns the `pool_outflow` field (`pool outflow`).
  #[inline]
  pub const fn pool_outflow(&self) -> f64 {
    self.pool_outflow
  }

  /// Returns the `pool_total_shares` field (`pool total shares`).
  #[inline]
  pub const fn pool_total_shares(&self) -> f64 {
    self.pool_total_shares
  }

  /// Returns the `spot_inflow` field (`spot inflow`).
  #[inline]
  pub const fn spot_inflow(&self) -> f64 {
    self.spot_inflow
  }

  /// Returns the `spot_outflow` field (`spot outflow`).
  #[inline]
  pub const fn spot_outflow(&self) -> f64 {
    self.spot_outflow
  }

  /// Returns the optional `staked_lit` value.
  #[inline]
  pub const fn staked_lit(&self) -> Option<f64> {
    self.staked_lit
  }

  /// Returns the `staking_inflow` field (`staking inflow`).
  #[inline]
  pub const fn staking_inflow(&self) -> f64 {
    self.staking_inflow
  }

  /// Returns the `staking_outflow` field (`staking outflow`).
  #[inline]
  pub const fn staking_outflow(&self) -> f64 {
    self.staking_outflow
  }

  /// Returns the `staking_pnl` field (`staking pnl`).
  #[inline]
  pub const fn staking_pnl(&self) -> f64 {
    self.staking_pnl
  }

  /// Returns the `trade_spot_pnl` field (`trade spot pnl`).
  #[inline]
  pub const fn trade_spot_pnl(&self) -> f64 {
    self.trade_spot_pnl
  }
}

/// Response envelope returned by `GET /api/v1/pnl`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountPnL {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  resolution: SmolStr,
  pnl: Vec<PnLEntry>,
}

impl AccountPnL {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the requested resolution.
  #[inline]
  pub fn resolution(&self) -> &str {
    self.resolution.as_str()
  }

  /// Returns historical PnL points.
  #[inline]
  pub fn pnl(&self) -> &[PnLEntry] {
    &self.pnl
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Funding payment record for an account position (`GET /api/v1/positionFunding` and WS).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionFunding {
  timestamp: i64,
  market_id: MarketId,
  funding_id: i64,
  change: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  discount: Option<Decimal>,
  rate: Decimal,
  position_size: Decimal,
  position_side: FundingDirection,
}

impl PositionFunding {
  /// Returns the payment timestamp in Unix seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the perpetual market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns the funding interval identifier.
  #[inline]
  pub const fn funding_id(&self) -> i64 {
    self.funding_id
  }

  /// Returns the signed USDC funding payment delta.
  #[inline]
  pub const fn change(&self) -> Decimal {
    self.change
  }

  /// Returns the applied funding fee discount, if present.
  #[inline]
  pub const fn discount(&self) -> Option<Decimal> {
    self.discount
  }

  /// Returns the funding rate applied.
  #[inline]
  pub const fn rate(&self) -> Decimal {
    self.rate
  }

  /// Returns the position size at funding time.
  #[inline]
  pub const fn position_size(&self) -> Decimal {
    self.position_size
  }

  /// Returns the position side (`long` or `short`).
  #[inline]
  pub const fn position_side(&self) -> FundingDirection {
    self.position_side
  }
}

/// Response envelope returned by `GET /api/v1/positionFunding`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionFundings {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  position_fundings: Vec<PositionFunding>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<SmolStr>,
}

impl PositionFundings {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns funding payment records.
  #[inline]
  pub fn position_fundings(&self) -> &[PositionFunding] {
    &self.position_fundings
  }

  /// Returns the pagination cursor, if present.
  #[inline]
  pub fn next_cursor(&self) -> Option<&str> {
    self.next_cursor.as_deref()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Liquidation trade summary inside [`Liquidation`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiqTrade {
  price: Decimal,
  size: Decimal,
  taker_fee: Decimal,
  maker_fee: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  bid_account_id: AccountIndex,
  ask_account_id: AccountIndex,
}

impl LiqTrade {
  /// Returns the liquidation fill price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the liquidated size.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Returns the bid account index.
  #[inline]
  pub const fn bid_account_id(&self) -> AccountIndex {
    self.bid_account_id
  }

  /// Returns the ask account index.
  #[inline]
  pub const fn ask_account_id(&self) -> AccountIndex {
    self.ask_account_id
  }

  /// Returns the `taker_fee` field (`taker fee`).
  #[inline]
  pub const fn taker_fee(&self) -> Decimal {
    self.taker_fee
  }

  /// Returns the `maker_fee` field (`maker fee`).
  #[inline]
  pub const fn maker_fee(&self) -> Decimal {
    self.maker_fee
  }

  /// Returns the optional `transaction_time` value.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }
}

/// Margin/risk snapshot inside [`RiskInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskParameters {
  market_id: MarketId,
  collateral: Decimal,
  total_account_value: Decimal,
  initial_margin_req: Decimal,
  maintenance_margin_req: Decimal,
  close_out_margin_req: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  total_account_liquidation_threshold: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  usdc_collateral_with_funding: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  usdc_portfolio_value: Option<Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  total_portfolio_value: Option<Decimal>,
}

impl RiskParameters {
  /// Returns the market ID (or `0` for cross-margin summary).
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns collateral value.
  #[inline]
  pub const fn collateral(&self) -> Decimal {
    self.collateral
  }

  /// Returns total account value.
  #[inline]
  pub const fn total_account_value(&self) -> Decimal {
    self.total_account_value
  }

  /// Returns the `initial_margin_req` field (`initial margin req`).
  #[inline]
  pub const fn initial_margin_req(&self) -> Decimal {
    self.initial_margin_req
  }

  /// Returns the `maintenance_margin_req` field (`maintenance margin req`).
  #[inline]
  pub const fn maintenance_margin_req(&self) -> Decimal {
    self.maintenance_margin_req
  }

  /// Returns the `close_out_margin_req` field (`close out margin req`).
  #[inline]
  pub const fn close_out_margin_req(&self) -> Decimal {
    self.close_out_margin_req
  }

  /// Returns the optional `total_account_liquidation_threshold` value.
  #[inline]
  pub const fn total_account_liquidation_threshold(&self) -> Option<Decimal> {
    self.total_account_liquidation_threshold
  }

  /// Returns the optional `usdc_collateral_with_funding` value.
  #[inline]
  pub const fn usdc_collateral_with_funding(&self) -> Option<Decimal> {
    self.usdc_collateral_with_funding
  }

  /// Returns the optional `usdc_portfolio_value` value.
  #[inline]
  pub const fn usdc_portfolio_value(&self) -> Option<Decimal> {
    self.usdc_portfolio_value
  }

  /// Returns the optional `total_portfolio_value` value.
  #[inline]
  pub const fn total_portfolio_value(&self) -> Option<Decimal> {
    self.total_portfolio_value
  }
}

/// Cross and isolated risk snapshots before or after liquidation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskInfo {
  cross_risk_parameters: RiskParameters,
  #[cfg_attr(feature = "serde", serde(default))]
  isolated_risk_parameters: Vec<RiskParameters>,
}

impl RiskInfo {
  /// Returns the cross-margin risk parameters.
  #[inline]
  pub const fn cross_risk_parameters(&self) -> &RiskParameters {
    &self.cross_risk_parameters
  }

  /// Returns per-market isolated risk parameters.
  #[inline]
  pub fn isolated_risk_parameters(&self) -> &[RiskParameters] {
    &self.isolated_risk_parameters
  }
}

/// Detailed state snapshot captured during a liquidation event.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationInfo {
  #[cfg_attr(feature = "serde", serde(default))]
  positions: Vec<AccountPosition>,
  risk_info_before: RiskInfo,
  risk_info_after: RiskInfo,
  #[cfg_attr(feature = "serde", serde(default))]
  mark_prices: BTreeMap<SmolStr, Decimal>,
  #[cfg_attr(feature = "serde", serde(default))]
  assets: Vec<AccountAsset>,
  #[cfg_attr(feature = "serde", serde(default))]
  asset_index_prices: BTreeMap<SmolStr, Decimal>,
}

impl LiquidationInfo {
  /// Returns positions snapshot.
  #[inline]
  pub fn positions(&self) -> &[AccountPosition] {
    &self.positions
  }

  /// Returns risk metrics immediately prior to liquidation.
  #[inline]
  pub const fn risk_info_before(&self) -> &RiskInfo {
    &self.risk_info_before
  }

  /// Returns risk metrics immediately after liquidation.
  #[inline]
  pub const fn risk_info_after(&self) -> &RiskInfo {
    &self.risk_info_after
  }

  /// Returns the `mark_prices` value.
  #[inline]
  pub const fn mark_prices(&self) -> &BTreeMap<SmolStr, Decimal> {
    &self.mark_prices
  }

  /// Returns the `assets` items.
  #[inline]
  pub fn assets(&self) -> &[AccountAsset] {
    &self.assets
  }

  /// Returns the `asset_index_prices` value.
  #[inline]
  pub const fn asset_index_prices(&self) -> &BTreeMap<SmolStr, Decimal> {
    &self.asset_index_prices
  }
}

/// Account liquidation or deleverage record (`GET /api/v1/liquidations`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Liquidation {
  id: i64,
  market_id: MarketId,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: LiquidationType,
  trade: LiqTrade,
  info: LiquidationInfo,
  executed_at: i64,
}

impl Liquidation {
  /// Returns the liquidation event ID.
  #[inline]
  pub const fn id(&self) -> i64 {
    self.id
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_id(&self) -> MarketId {
    self.market_id
  }

  /// Returns whether this was a partial liquidation or deleverage.
  #[inline]
  pub const fn kind(&self) -> LiquidationType {
    self.kind
  }

  /// Returns the executing trade summary.
  #[inline]
  pub const fn trade(&self) -> &LiqTrade {
    &self.trade
  }

  /// Returns before/after risk snapshots.
  #[inline]
  pub const fn info(&self) -> &LiquidationInfo {
    &self.info
  }

  /// Returns the execution timestamp in Unix milliseconds.
  #[inline]
  pub const fn executed_at(&self) -> i64 {
    self.executed_at
  }
}

/// Response envelope returned by `GET /api/v1/liquidations`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationInfos {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  liquidations: Vec<Liquidation>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<SmolStr>,
}

impl LiquidationInfos {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns liquidation records.
  #[inline]
  pub fn liquidations(&self) -> &[Liquidation] {
    &self.liquidations
  }

  /// Returns the pagination cursor, if present.
  #[inline]
  pub fn next_cursor(&self) -> Option<&str> {
    self.next_cursor.as_deref()
  }

  /// Returns the optional `message` string.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Full order record shared across REST (`accountActiveOrders`, `accountInactiveOrders`, `accountOrders`)
/// and WebSocket (`account_all_orders`, `account_orders`, `account_market`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Order {
  order_index: OrderIndex,
  client_order_index: ClientOrderIndex,
  order_id: SmolStr,
  client_order_id: SmolStr,
  market_index: MarketId,
  #[cfg_attr(feature = "serde", serde(default))]
  market_symbol: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  market_kind: Option<MarketKind>,
  owner_account_index: AccountIndex,
  initial_base_amount: Decimal,
  price: Decimal,
  nonce: Nonce,
  remaining_base_amount: Decimal,
  is_ask: bool,
  base_size: i64,
  base_price: u32,
  filled_base_amount: Decimal,
  filled_quote_amount: Decimal,
  side: SmolStr,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  order_type: OrderType,
  time_in_force: TimeInForce,
  reduce_only: bool,
  trigger_price: Decimal,
  order_expiry: i64,
  status: OrderStatus,
  trigger_status: TriggerStatus,
  trigger_time: i64,
  parent_order_index: OrderIndex,
  parent_order_id: SmolStr,
  to_trigger_order_id_0: SmolStr,
  to_trigger_order_id_1: SmolStr,
  to_cancel_order_id_0: SmolStr,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_fee_collector_index: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_taker_fee: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  integrator_maker_fee: Option<SmolStr>,
  #[cfg_attr(feature = "serde", serde(default))]
  order_flags: Option<i64>,
  block_height: BlockHeight,
  timestamp: i64,
  created_at: i64,
  updated_at: i64,
  #[cfg_attr(feature = "serde", serde(default))]
  transaction_time: Option<i64>,
  #[cfg_attr(feature = "serde", serde(default))]
  order_version: Option<i64>,
}

impl Order {
  /// Returns the exchange order index.
  #[inline]
  pub const fn order_index(&self) -> OrderIndex {
    self.order_index
  }

  /// Returns the client order index.
  #[inline]
  pub const fn client_order_index(&self) -> ClientOrderIndex {
    self.client_order_index
  }

  /// Returns the string-encoded order ID.
  #[inline]
  pub fn order_id(&self) -> &str {
    self.order_id.as_str()
  }

  /// Returns the string-encoded client order ID.
  #[inline]
  pub fn client_order_id(&self) -> &str {
    self.client_order_id.as_str()
  }

  /// Returns the market ID.
  #[inline]
  pub const fn market_index(&self) -> MarketId {
    self.market_index
  }

  /// Returns the market symbol, if present.
  #[inline]
  pub fn market_symbol(&self) -> Option<&str> {
    self.market_symbol.as_deref()
  }

  /// Returns the market product kind, if present.
  #[inline]
  pub const fn market_kind(&self) -> Option<MarketKind> {
    self.market_kind
  }

  /// Returns the owning account index.
  #[inline]
  pub const fn owner_account_index(&self) -> AccountIndex {
    self.owner_account_index
  }

  /// Returns the initial order size.
  #[inline]
  pub const fn initial_base_amount(&self) -> Decimal {
    self.initial_base_amount
  }

  /// Returns the limit/worst price.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Returns the remaining unfilled base size.
  #[inline]
  pub const fn remaining_base_amount(&self) -> Decimal {
    self.remaining_base_amount
  }

  /// Returns `true` for an ask (sell) order, `false` for a bid (buy) order.
  #[inline]
  pub const fn is_ask(&self) -> bool {
    self.is_ask
  }

  /// Returns the integer scaled base size.
  #[inline]
  pub const fn base_size(&self) -> i64 {
    self.base_size
  }

  /// Returns the integer scaled price.
  #[inline]
  pub const fn base_price(&self) -> u32 {
    self.base_price
  }

  /// Returns the filled base amount.
  #[inline]
  pub const fn filled_base_amount(&self) -> Decimal {
    self.filled_base_amount
  }

  /// Returns the filled quote amount.
  #[inline]
  pub const fn filled_quote_amount(&self) -> Decimal {
    self.filled_quote_amount
  }

  /// Returns the order type.
  #[inline]
  pub const fn order_type(&self) -> OrderType {
    self.order_type
  }

  /// Returns the time-in-force mode.
  #[inline]
  pub const fn time_in_force(&self) -> TimeInForce {
    self.time_in_force
  }

  /// Returns whether the order is reduce-only.
  #[inline]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only
  }

  /// Returns the trigger price (`"0"` for non-conditional orders).
  #[inline]
  pub const fn trigger_price(&self) -> Decimal {
    self.trigger_price
  }

  /// Returns the order expiry in Unix milliseconds.
  #[inline]
  pub const fn order_expiry(&self) -> i64 {
    self.order_expiry
  }

  /// Returns the lifecycle status.
  #[inline]
  pub const fn status(&self) -> OrderStatus {
    self.status
  }

  /// Returns the trigger status.
  #[inline]
  pub const fn trigger_status(&self) -> TriggerStatus {
    self.trigger_status
  }

  /// Returns the L2 block height.
  #[inline]
  pub const fn block_height(&self) -> BlockHeight {
    self.block_height
  }

  /// Returns the order timestamp in Unix seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }

  /// Returns the execution timestamp in Unix microseconds, if present.
  #[inline]
  pub const fn transaction_time(&self) -> Option<i64> {
    self.transaction_time
  }

  /// Returns the `nonce` field (`nonce`).
  #[inline]
  pub const fn nonce(&self) -> Nonce {
    self.nonce
  }

  /// Returns the `side` string.
  #[inline]
  pub fn side(&self) -> &str {
    self.side.as_str()
  }

  /// Returns the `trigger_time` field (`trigger time`).
  #[inline]
  pub const fn trigger_time(&self) -> i64 {
    self.trigger_time
  }

  /// Returns the `parent_order_index` field (`parent order index`).
  #[inline]
  pub const fn parent_order_index(&self) -> OrderIndex {
    self.parent_order_index
  }

  /// Returns the `parent_order_id` string.
  #[inline]
  pub fn parent_order_id(&self) -> &str {
    self.parent_order_id.as_str()
  }

  /// Returns the `to_trigger_order_id_0` string.
  #[inline]
  pub fn to_trigger_order_id_0(&self) -> &str {
    self.to_trigger_order_id_0.as_str()
  }

  /// Returns the `to_trigger_order_id_1` string.
  #[inline]
  pub fn to_trigger_order_id_1(&self) -> &str {
    self.to_trigger_order_id_1.as_str()
  }

  /// Returns the `to_cancel_order_id_0` string.
  #[inline]
  pub fn to_cancel_order_id_0(&self) -> &str {
    self.to_cancel_order_id_0.as_str()
  }

  /// Returns the optional `integrator_fee_collector_index` string.
  #[inline]
  pub fn integrator_fee_collector_index(&self) -> Option<&str> {
    self.integrator_fee_collector_index.as_deref()
  }

  /// Returns the optional `integrator_taker_fee` string.
  #[inline]
  pub fn integrator_taker_fee(&self) -> Option<&str> {
    self.integrator_taker_fee.as_deref()
  }

  /// Returns the optional `integrator_maker_fee` string.
  #[inline]
  pub fn integrator_maker_fee(&self) -> Option<&str> {
    self.integrator_maker_fee.as_deref()
  }

  /// Returns the optional `order_flags` value.
  #[inline]
  pub const fn order_flags(&self) -> Option<i64> {
    self.order_flags
  }

  /// Returns the `created_at` field (`created at`).
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the `updated_at` field (`updated at`).
  #[inline]
  pub const fn updated_at(&self) -> i64 {
    self.updated_at
  }

  /// Returns the optional `order_version` value.
  #[inline]
  pub const fn order_version(&self) -> Option<i64> {
    self.order_version
  }
}

/// Response envelope returned by account order endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Orders {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<SmolStr>,
  orders: Vec<Order>,
}

impl Orders {
  /// Returns the response status code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional response message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }

  /// Returns the pagination cursor, if more pages exist.
  #[inline]
  pub fn next_cursor(&self) -> Option<&str> {
    self.next_cursor.as_deref()
  }

  /// Returns the orders.
  #[inline]
  pub fn orders(&self) -> &[Order] {
    &self.orders
  }
}
