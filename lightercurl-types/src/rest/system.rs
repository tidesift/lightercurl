use std::{string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Utf8Bytes,
  enums::ErrorCode,
  ids::{AccountIndex, BlockHeight},
};

/// Common status envelope returned by write endpoints (`code` + optional `message`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ResultCode {
  /// The Lighter status / error code.
  code: ErrorCode,
  /// The optional status or error message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
}

/// Root health check payload returned by `GET /`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Status {
  /// The HTTP-equivalent service status code (`200`).
  status: i32,
  /// The network identifier (`1` for mainnet).
  network_id: i32,
  /// The server Unix timestamp in seconds.
  timestamp: i64,
}

/// Core L1 rollup contract address payload returned by `GET /info`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ContractAddress {
  /// The Ethereum L1 `ZkLighter` contract address.
  #[view(get(by = copy))]
  contract_address: Address,
}

/// Current rollup block height returned by `GET /api/v1/currentHeight`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CurrentHeight {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The current L2 rollup block height.
  height: BlockHeight,
}

/// Protocol-wide account indices, pool cooldowns, and integrator fee caps (`GET /api/v1/systemConfig`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SystemConfig {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The Lighter Liquidity Pool (LLP) account index.
  liquidity_pool_index: AccountIndex,
  /// The LIT staking pool account index.
  staking_pool_index: AccountIndex,
  /// The funding fee rebate account index.
  funding_fee_rebate_account_index: AccountIndex,
  /// The market-maker incentive account index.
  market_maker_incentive_account_index: AccountIndex,
  /// The fee collector account index.
  fee_collector_account_index: AccountIndex,
  /// The liquidity pool withdrawal cooldown period in milliseconds.
  liquidity_pool_cooldown_period: i64,
  /// The staking pool lockup period in milliseconds.
  staking_pool_lockup_period: i64,
  /// The maximum integrator spot taker fee in millionths.
  max_integrator_spot_taker_fee: i32,
  /// The maximum integrator spot maker fee in millionths.
  max_integrator_spot_maker_fee: i32,
  /// The maximum integrator perpetual taker fee in millionths.
  max_integrator_perps_taker_fee: i32,
  /// The maximum integrator perpetual maker fee in millionths.
  max_integrator_perps_maker_fee: i32,
}

/// Ethereum L1 RPC provider metadata inside [`Layer1BasicInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L1ProviderInfo {
  /// The L1 EVM chain ID.
  #[cfg_attr(feature = "serde", serde(rename = "chainId"))]
  chain_id: i64,
  /// The L1 EVM network ID.
  #[cfg_attr(feature = "serde", serde(rename = "networkId"))]
  network_id: i64,
  /// The latest observed L1 block number.
  #[cfg_attr(feature = "serde", serde(rename = "latestBlockNumber"))]
  latest_block_number: i64,
}

/// Validator entry inside [`Layer1BasicInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ValidatorInfo {
  /// The validator's Ethereum address.
  #[view(get(by = copy))]
  address: Address,
  /// Whether the validator is currently active.
  is_active: bool,
}

/// Named L1 contract address entry inside [`Layer1BasicInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NamedContractAddress {
  /// The contract name (for example `"ZkLighterContract"` or `"USDCContract"`).
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// The deployed Ethereum L1 address.
  #[view(get(by = copy))]
  address: Address,
}

/// Ethereum L1 provider and contract summary returned by `GET /api/v1/layer1BasicInfo`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Layer1BasicInfo {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Configured L1 providers.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  l1_providers: Vec<L1ProviderInfo>,
  /// Whether L1 providers are healthy.
  l1_providers_health: bool,
  /// Validator records.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  validator_info: Vec<ValidatorInfo>,
  /// Named L1 contract addresses.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  contract_addresses: Vec<NamedContractAddress>,
  /// The latest generic L1 block watermark.
  latest_l1_generic_block: i64,
  /// The latest governance L1 block watermark.
  latest_l1_governance_block: i64,
  /// The latest desert-mode L1 block watermark.
  latest_l1_desert_block: i64,
}

/// Secure L1 withdrawal delay returned by `GET /api/v1/withdrawalDelay`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawalDelay {
  /// The estimated withdrawal finality delay in seconds.
  seconds: i64,
}

/// Transfer fee estimate returned by `GET /api/v1/transferFeeInfo`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TransferFeeInfo {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// The scaled integer USDC transfer fee (6 decimals).
  transfer_fee_usdc: i64,
}

/// Exchange announcement item returned by `GET /api/v1/announcement`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Announcement {
  /// The announcement title.
  #[view(get(const = false))]
  title: Utf8Bytes,
  /// The announcement body text.
  content: String,
  /// The creation timestamp in Unix seconds.
  created_at: i64,
  /// The expiration timestamp in Unix seconds (`0` when omitted for non-expiring notices).
  #[cfg_attr(feature = "serde", serde(default))]
  expired_at: i64,
}

/// Response envelope returned by `GET /api/v1/announcement`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Announcements {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Active exchange announcements.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  announcements: Vec<Announcement>,
}

/// User trading account tier schedule entry (`GET /api/v1/feeTiers`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserFeeTier {
  /// The tier name (for example `"standard"`, `"plus"`, `"premium"`).
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// The numeric tier level.
  level: i32,
  /// Maker fee in ticks (millionths; `100` = 1 bp).
  maker_fee_ticks: i32,
  /// Taker fee in ticks (millionths; `100` = 1 bp).
  taker_fee_ticks: i32,
  /// Required staked LIT amount.
  required_lit_stakes: i64,
  /// Required trading volume threshold.
  required_volume: i64,
  /// TWAP fee in ticks.
  twap_fee_ticks: i32,
  /// Taker speed-bump latency in milliseconds.
  taker_latency_ms: i64,
  /// Per-minute `sendTx` rate limit.
  send_tx_rate_limit: i64,
  /// The maximum number of sub-accounts allowed for this tier.
  max_sub_accounts: i64,
}

/// Binary-options volume fee tier entry (`GET /api/v1/feeTiers`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BoFeeTier {
  /// The tier name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Required volume.
  required_volume: i64,
  /// The fee multiplier.
  fee_rate: f64,
}

/// LIT staking discount tier entry (`GET /api/v1/feeTiers`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingFeeTier {
  /// The tier name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Required staked LIT amount.
  required_lit_stakes: i64,
  /// The fee multiplier.
  fee_rate: f64,
}

/// Fee tier tables returned by `GET /api/v1/feeTiers`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FeeTiers {
  /// Standard/plus/premium trading tiers.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  user_tiers: Vec<UserFeeTier>,
  /// Binary-options fee tiers.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  bo_tiers: Vec<BoFeeTier>,
  /// LIT staking discount tiers.
  #[cfg_attr(
    feature = "serde",
    serde(deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec")
  )]
  staking_tiers: Vec<StakingFeeTier>,
}
