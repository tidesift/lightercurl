use std::{string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{enums::ErrorCode, ids::AccountIndex};

/// Common status envelope returned by write endpoints (`code` + optional `message`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ResultCode {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
}

impl ResultCode {
  /// Returns the Lighter status / error code.
  #[inline]
  pub const fn code(&self) -> ErrorCode {
    self.code
  }

  /// Returns the optional status or error message.
  #[inline]
  pub fn message(&self) -> Option<&str> {
    self.message.as_deref()
  }
}

/// Root health check payload returned by `GET /`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Status {
  status: i32,
  network_id: i32,
  timestamp: i64,
}

impl Status {
  /// Returns the HTTP-equivalent service status code (`200`).
  #[inline]
  pub const fn status(&self) -> i32 {
    self.status
  }

  /// Returns the network identifier (`1` for mainnet).
  #[inline]
  pub const fn network_id(&self) -> i32 {
    self.network_id
  }

  /// Returns the server Unix timestamp in seconds.
  #[inline]
  pub const fn timestamp(&self) -> i64 {
    self.timestamp
  }
}

/// Core L1 rollup contract address payload returned by `GET /info`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ContractAddress {
  contract_address: Address,
}

impl ContractAddress {
  /// Returns the Ethereum L1 `ZkLighter` contract address.
  #[inline]
  pub const fn contract_address(&self) -> Address {
    self.contract_address
  }
}

/// Protocol-wide account indices, pool cooldowns, and integrator fee caps (`GET /api/v1/systemConfig`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SystemConfig {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  liquidity_pool_index: AccountIndex,
  staking_pool_index: AccountIndex,
  funding_fee_rebate_account_index: AccountIndex,
  market_maker_incentive_account_index: AccountIndex,
  fee_collector_account_index: AccountIndex,
  liquidity_pool_cooldown_period: i64,
  staking_pool_lockup_period: i64,
  max_integrator_spot_taker_fee: i32,
  max_integrator_spot_maker_fee: i32,
  max_integrator_perps_taker_fee: i32,
  max_integrator_perps_maker_fee: i32,
}

impl SystemConfig {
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

  /// Returns the Lighter Liquidity Pool (LLP) account index.
  #[inline]
  pub const fn liquidity_pool_index(&self) -> AccountIndex {
    self.liquidity_pool_index
  }

  /// Returns the LIT staking pool account index.
  #[inline]
  pub const fn staking_pool_index(&self) -> AccountIndex {
    self.staking_pool_index
  }

  /// Returns the funding fee rebate account index.
  #[inline]
  pub const fn funding_fee_rebate_account_index(&self) -> AccountIndex {
    self.funding_fee_rebate_account_index
  }

  /// Returns the market-maker incentive account index.
  #[inline]
  pub const fn market_maker_incentive_account_index(&self) -> AccountIndex {
    self.market_maker_incentive_account_index
  }

  /// Returns the fee collector account index.
  #[inline]
  pub const fn fee_collector_account_index(&self) -> AccountIndex {
    self.fee_collector_account_index
  }

  /// Returns the liquidity pool withdrawal cooldown period in milliseconds.
  #[inline]
  pub const fn liquidity_pool_cooldown_period(&self) -> i64 {
    self.liquidity_pool_cooldown_period
  }

  /// Returns the staking pool lockup period in milliseconds.
  #[inline]
  pub const fn staking_pool_lockup_period(&self) -> i64 {
    self.staking_pool_lockup_period
  }

  /// Returns the maximum integrator spot taker fee in millionths.
  #[inline]
  pub const fn max_integrator_spot_taker_fee(&self) -> i32 {
    self.max_integrator_spot_taker_fee
  }

  /// Returns the maximum integrator spot maker fee in millionths.
  #[inline]
  pub const fn max_integrator_spot_maker_fee(&self) -> i32 {
    self.max_integrator_spot_maker_fee
  }

  /// Returns the maximum integrator perpetual taker fee in millionths.
  #[inline]
  pub const fn max_integrator_perps_taker_fee(&self) -> i32 {
    self.max_integrator_perps_taker_fee
  }

  /// Returns the maximum integrator perpetual maker fee in millionths.
  #[inline]
  pub const fn max_integrator_perps_maker_fee(&self) -> i32 {
    self.max_integrator_perps_maker_fee
  }
}

/// Ethereum L1 RPC provider metadata inside [`Layer1BasicInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L1ProviderInfo {
  #[cfg_attr(feature = "serde", serde(rename = "chainId"))]
  chain_id: i64,
  #[cfg_attr(feature = "serde", serde(rename = "networkId"))]
  network_id: i64,
  #[cfg_attr(feature = "serde", serde(rename = "latestBlockNumber"))]
  latest_block_number: i64,
}

impl L1ProviderInfo {
  /// Returns the L1 EVM chain ID.
  #[inline]
  pub const fn chain_id(&self) -> i64 {
    self.chain_id
  }

  /// Returns the L1 EVM network ID.
  #[inline]
  pub const fn network_id(&self) -> i64 {
    self.network_id
  }

  /// Returns the latest observed L1 block number.
  #[inline]
  pub const fn latest_block_number(&self) -> i64 {
    self.latest_block_number
  }
}

/// Validator entry inside [`Layer1BasicInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ValidatorInfo {
  address: Address,
  is_active: bool,
}

impl ValidatorInfo {
  /// Returns the validator's Ethereum address.
  #[inline]
  pub const fn address(&self) -> Address {
    self.address
  }

  /// Returns whether the validator is currently active.
  #[inline]
  pub const fn is_active(&self) -> bool {
    self.is_active
  }
}

/// Named L1 contract address entry inside [`Layer1BasicInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NamedContractAddress {
  name: SmolStr,
  address: Address,
}

impl NamedContractAddress {
  /// Returns the contract name (for example `"ZkLighterContract"` or `"USDCContract"`).
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the deployed Ethereum L1 address.
  #[inline]
  pub const fn address(&self) -> Address {
    self.address
  }
}

/// Ethereum L1 provider and contract summary returned by `GET /api/v1/layer1BasicInfo`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Layer1BasicInfo {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  l1_providers: Vec<L1ProviderInfo>,
  l1_providers_health: bool,
  validator_info: Vec<ValidatorInfo>,
  contract_addresses: Vec<NamedContractAddress>,
  latest_l1_generic_block: i64,
  latest_l1_governance_block: i64,
  latest_l1_desert_block: i64,
}

impl Layer1BasicInfo {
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

  /// Returns configured L1 providers.
  #[inline]
  pub fn l1_providers(&self) -> &[L1ProviderInfo] {
    &self.l1_providers
  }

  /// Returns whether L1 providers are healthy.
  #[inline]
  pub const fn l1_providers_health(&self) -> bool {
    self.l1_providers_health
  }

  /// Returns validator records.
  #[inline]
  pub fn validator_info(&self) -> &[ValidatorInfo] {
    &self.validator_info
  }

  /// Returns named L1 contract addresses.
  #[inline]
  pub fn contract_addresses(&self) -> &[NamedContractAddress] {
    &self.contract_addresses
  }

  /// Returns the latest generic L1 block watermark.
  #[inline]
  pub const fn latest_l1_generic_block(&self) -> i64 {
    self.latest_l1_generic_block
  }

  /// Returns the latest governance L1 block watermark.
  #[inline]
  pub const fn latest_l1_governance_block(&self) -> i64 {
    self.latest_l1_governance_block
  }

  /// Returns the latest desert-mode L1 block watermark.
  #[inline]
  pub const fn latest_l1_desert_block(&self) -> i64 {
    self.latest_l1_desert_block
  }
}

/// Secure L1 withdrawal delay returned by `GET /api/v1/withdrawalDelay`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawalDelay {
  seconds: i64,
}

impl WithdrawalDelay {
  /// Returns the estimated withdrawal finality delay in seconds.
  #[inline]
  pub const fn seconds(&self) -> i64 {
    self.seconds
  }
}

/// Transfer fee estimate returned by `GET /api/v1/transferFeeInfo`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TransferFeeInfo {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  transfer_fee_usdc: i64,
}

impl TransferFeeInfo {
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

  /// Returns the scaled integer USDC transfer fee (6 decimals).
  #[inline]
  pub const fn transfer_fee_usdc(&self) -> i64 {
    self.transfer_fee_usdc
  }
}

/// Exchange announcement item returned by `GET /api/v1/announcement`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Announcement {
  title: SmolStr,
  content: String,
  created_at: i64,
  expired_at: i64,
}

impl Announcement {
  /// Returns the announcement title.
  #[inline]
  pub fn title(&self) -> &str {
    self.title.as_str()
  }

  /// Returns the announcement body text.
  #[inline]
  pub fn content(&self) -> &str {
    self.content.as_str()
  }

  /// Returns the creation timestamp in Unix seconds.
  #[inline]
  pub const fn created_at(&self) -> i64 {
    self.created_at
  }

  /// Returns the expiration timestamp in Unix seconds.
  #[inline]
  pub const fn expired_at(&self) -> i64 {
    self.expired_at
  }
}

/// Response envelope returned by `GET /api/v1/announcement`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Announcements {
  code: ErrorCode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<SmolStr>,
  announcements: Vec<Announcement>,
}

impl Announcements {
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

  /// Returns active exchange announcements.
  #[inline]
  pub fn announcements(&self) -> &[Announcement] {
    &self.announcements
  }
}

/// User trading account tier schedule entry (`GET /api/v1/feeTiers`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserFeeTier {
  name: SmolStr,
  level: i32,
  maker_fee_ticks: i32,
  taker_fee_ticks: i32,
  required_lit_stakes: i64,
  required_volume: i64,
  twap_fee_ticks: i32,
  taker_latency_ms: i64,
  send_tx_rate_limit: i64,
  max_sub_accounts: i64,
}

impl UserFeeTier {
  /// Returns the tier name (for example `"standard"`, `"plus"`, `"premium"`).
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the numeric tier level.
  #[inline]
  pub const fn level(&self) -> i32 {
    self.level
  }

  /// Returns maker fee in ticks (millionths; `100` = 1 bp).
  #[inline]
  pub const fn maker_fee_ticks(&self) -> i32 {
    self.maker_fee_ticks
  }

  /// Returns taker fee in ticks (millionths; `100` = 1 bp).
  #[inline]
  pub const fn taker_fee_ticks(&self) -> i32 {
    self.taker_fee_ticks
  }

  /// Returns required staked LIT amount.
  #[inline]
  pub const fn required_lit_stakes(&self) -> i64 {
    self.required_lit_stakes
  }

  /// Returns required trading volume threshold.
  #[inline]
  pub const fn required_volume(&self) -> i64 {
    self.required_volume
  }

  /// Returns TWAP fee in ticks.
  #[inline]
  pub const fn twap_fee_ticks(&self) -> i32 {
    self.twap_fee_ticks
  }

  /// Returns taker speed-bump latency in milliseconds.
  #[inline]
  pub const fn taker_latency_ms(&self) -> i64 {
    self.taker_latency_ms
  }

  /// Returns per-minute `sendTx` rate limit.
  #[inline]
  pub const fn send_tx_rate_limit(&self) -> i64 {
    self.send_tx_rate_limit
  }

  /// Returns the maximum number of sub-accounts allowed for this tier.
  #[inline]
  pub const fn max_sub_accounts(&self) -> i64 {
    self.max_sub_accounts
  }
}

/// Binary-options volume fee tier entry (`GET /api/v1/feeTiers`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BoFeeTier {
  name: SmolStr,
  required_volume: i64,
  fee_rate: f64,
}

impl BoFeeTier {
  /// Returns the tier name.
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns required volume.
  #[inline]
  pub const fn required_volume(&self) -> i64 {
    self.required_volume
  }

  /// Returns the fee multiplier.
  #[inline]
  pub const fn fee_rate(&self) -> f64 {
    self.fee_rate
  }
}

/// LIT staking discount tier entry (`GET /api/v1/feeTiers`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingFeeTier {
  name: SmolStr,
  required_lit_stakes: i64,
  fee_rate: f64,
}

impl StakingFeeTier {
  /// Returns the tier name.
  #[inline]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns required staked LIT amount.
  #[inline]
  pub const fn required_lit_stakes(&self) -> i64 {
    self.required_lit_stakes
  }

  /// Returns the fee multiplier.
  #[inline]
  pub const fn fee_rate(&self) -> f64 {
    self.fee_rate
  }
}

/// Fee tier tables returned by `GET /api/v1/feeTiers`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FeeTiers {
  user_tiers: Vec<UserFeeTier>,
  bo_tiers: Vec<BoFeeTier>,
  staking_tiers: Vec<StakingFeeTier>,
}

impl FeeTiers {
  /// Returns standard/plus/premium trading tiers.
  #[inline]
  pub fn user_tiers(&self) -> &[UserFeeTier] {
    &self.user_tiers
  }

  /// Returns binary-options fee tiers.
  #[inline]
  pub fn bo_tiers(&self) -> &[BoFeeTier] {
    &self.bo_tiers
  }

  /// Returns LIT staking discount tiers.
  #[inline]
  pub fn staking_tiers(&self) -> &[StakingFeeTier] {
    &self.staking_tiers
  }
}
