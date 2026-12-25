use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, Utf8Bytes, enums::ErrorCode};

/// Referral code envelope returned by `POST /api/v1/referral/create` and `GET /api/v1/referral/get`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralCode {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Account referral code string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  referral_code: Utf8Bytes,
  /// Whether the account has already customized its referral code, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  code_updated: Option<bool>,
}

/// Response envelope returned by `POST /api/v1/referral/kickback/update`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespUpdateKickback {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Whether the kickback percentage update succeeded.
  success: bool,
}

/// Response envelope returned by `POST /api/v1/referral/update`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespUpdateReferralCode {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Whether the referral code update succeeded.
  success: bool,
}

/// Per-referee points breakdown entry inside [`ReferralPoints`] (`GET /api/v1/referral/points`,
/// Lighter on Robinhood Chain).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralPointEntry {
  /// Referred wallet L1 address string (preserved verbatim if masked or omitted when empty).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  l1_address: Utf8Bytes,
  /// Cumulative points earned by the referred user.
  #[cfg_attr(feature = "serde", serde(default))]
  total_points: f64,
  /// Points earned by the referred user during the current week.
  #[cfg_attr(feature = "serde", serde(default))]
  week_points: f64,
  /// Cumulative referral reward points attributed to the referrer.
  #[cfg_attr(feature = "serde", serde(default))]
  total_reward_points: f64,
  /// Weekly referral reward points attributed to the referrer.
  #[cfg_attr(feature = "serde", serde(default))]
  week_reward_points: f64,
  /// Referral reward point multiplier (`None` when empty or omitted).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  reward_point_multiplier: Option<Decimal>,
}

/// Bare referral points summary returned by `GET /api/v1/referral/points` (Lighter on Robinhood
/// Chain).
///
/// Successful responses return this object bare without a `code`/`message` envelope.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralPoints {
  /// Per-referee point entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  referrals: Vec<ReferralPointEntry>,
  /// Referrer's total points.
  #[cfg_attr(feature = "serde", serde(default))]
  user_total_points: f64,
  /// Referrer's points from last week.
  #[cfg_attr(feature = "serde", serde(default))]
  user_last_week_points: f64,
  /// Referrer's total referral reward points.
  #[cfg_attr(feature = "serde", serde(default))]
  user_total_referral_reward_points: f64,
  /// Referrer's referral reward points from last week.
  #[cfg_attr(feature = "serde", serde(default))]
  user_last_week_referral_reward_points: f64,
  /// Referrer's reward point multiplier (`None` when empty or omitted).
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_decimal")
  )]
  reward_point_multiplier: Option<Decimal>,
}

/// Referred-user trade volume, count, and fee metrics inside [`ReferralStat`] and [`Referral`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeStats {
  /// Total trade count.
  #[cfg_attr(feature = "serde", serde(default))]
  count: i64,
  /// Total trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  volume: Decimal,
  /// Trade count submitted via web.
  #[cfg_attr(feature = "serde", serde(default))]
  web_count: i64,
  /// Trading volume submitted via web.
  #[cfg_attr(feature = "serde", serde(default))]
  web_volume: Decimal,
  /// Trade count submitted via native mobile app.
  #[cfg_attr(feature = "serde", serde(default))]
  mobile_app_count: i64,
  /// Trading volume submitted via native mobile app.
  #[cfg_attr(feature = "serde", serde(default))]
  mobile_app_volume: Decimal,
  /// Trade count submitted via mobile browser.
  #[cfg_attr(feature = "serde", serde(default))]
  mobile_browser_count: i64,
  /// Trading volume submitted via mobile browser.
  #[cfg_attr(feature = "serde", serde(default))]
  mobile_browser_volume: Decimal,
  /// Zero-fee maker trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  free_maker_volume: Decimal,
  /// Zero-fee taker trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  free_taker_volume: Decimal,
  /// Fee-bearing maker trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  non_free_maker_volume: Decimal,
  /// Fee-bearing taker trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  non_free_taker_volume: Decimal,
  /// Referral-program-eligible maker fees paid in USDC.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_fees_paid: Decimal,
  /// Referral-program-eligible taker fees paid in USDC.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_fees_paid: Decimal,
}

/// Time-windowed trade statistics entry inside [`ReferralStats`] (`GET /api/v1/referral/stats`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralStat {
  /// Window start timestamp.
  start_timestamp: i64,
  /// Window end timestamp.
  end_timestamp: i64,
  /// Aggregated trade stats summed across referred users in this window.
  trade_stats: TradeStats,
}

/// Response envelope returned by `GET /api/v1/referral/stats`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralStats {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Windowed referral trade statistics.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  stats: Vec<ReferralStat>,
}

/// Individual referred user record inside [`UserReferrals`] (`GET /api/v1/referral/userReferrals`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Referral {
  /// Referred wallet L1 address string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  l1_address: Utf8Bytes,
  /// Referral code bound by this user.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  referral_code: Utf8Bytes,
  /// Binding timestamp.
  #[cfg_attr(feature = "serde", serde(default))]
  used_at: i64,
  /// Aggregated trade statistics for this referred user.
  trade_stats: TradeStats,
  /// Full account tier of the referred user (for example `"advanced"` or `"advanced_3"`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  tier: Utf8Bytes,
  /// Attribution source string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  source: Utf8Bytes,
  /// Optional live points accrued by this user (Lighter on Robinhood Chain).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  live_points: Option<f64>,
  /// Optional weekly points accrued by this user (Lighter on Robinhood Chain).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  weekly_points: Option<f64>,
}

/// Aggregate referral counters and volumes inside [`UserReferrals`].
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralTotals {
  /// Total referred trade count.
  #[cfg_attr(feature = "serde", serde(default))]
  count: i64,
  /// Total referred trading volume.
  #[cfg_attr(feature = "serde", serde(default))]
  volume: Decimal,
  /// Zero-fee maker volume across referred users.
  #[cfg_attr(feature = "serde", serde(default))]
  free_maker_volume: Decimal,
  /// Zero-fee taker volume across referred users.
  #[cfg_attr(feature = "serde", serde(default))]
  free_taker_volume: Decimal,
  /// Fee-bearing maker volume across referred users.
  #[cfg_attr(feature = "serde", serde(default))]
  non_free_maker_volume: Decimal,
  /// Fee-bearing taker volume across referred users.
  #[cfg_attr(feature = "serde", serde(default))]
  non_free_taker_volume: Decimal,
  /// Referral-program-eligible maker fees paid in USDC.
  #[cfg_attr(feature = "serde", serde(default))]
  maker_fees_paid: Decimal,
  /// Referral-program-eligible taker fees paid in USDC.
  #[cfg_attr(feature = "serde", serde(default))]
  taker_fees_paid: Decimal,
  /// Total number of referred users.
  #[cfg_attr(feature = "serde", serde(default))]
  total_referrals: i64,
  /// Number of referred users on premium/advanced tiers.
  #[cfg_attr(feature = "serde", serde(default))]
  total_premium_referrals: i64,
  /// Optional total live points across referred users (Lighter on Robinhood Chain).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  live_points: Option<f64>,
  /// Optional weekly points across referred users (Lighter on Robinhood Chain).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  weekly_points: Option<f64>,
}

/// Paginated response envelope returned by `GET /api/v1/referral/userReferrals`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserReferrals {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Opaque pagination cursor (empty when no further page exists).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  cursor: Utf8Bytes,
  /// Referred user entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  referrals: Vec<Referral>,
  /// Referral code currently bound by the queried wallet (empty if none).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_utf8_bytes"
    )
  )]
  used_code: Utf8Bytes,
  /// Aggregate totals across all referrals.
  totals: ReferralTotals,
  /// Whether the bound `used_code` is eligible for referral rebates.
  #[cfg_attr(feature = "serde", serde(default))]
  used_code_eligible: bool,
  /// Whether the queried L1 address is eligible for referee rebates.
  #[cfg_attr(feature = "serde", serde(default))]
  l1_eligible: bool,
}
