use std::{string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, Utf8Bytes,
  enums::{
    DisplayNameSource, ErrorCode, GuildDuelMetric, GuildDuelOfferStatus, GuildDuelPayoutKind,
    GuildDuelPayoutStatus, GuildDuelStatus, PositionSign,
  },
  ids::{AccountIndex, MarketId},
};

/// Public trader profile attached to guild members, invitees, join applicants, and duel
/// participants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PublicProfile {
  /// Wallet Ethereum L1 address, when populated.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_address"
    )
  )]
  l1_address: Option<Address>,
  /// Public username, if configured.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  username: Option<Utf8Bytes>,
  /// Preferred display-name source (`address`, `username`, `ens`, or `x`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name_source: Option<DisplayNameSource>,
  /// Linked X user identifier, if configured.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  x_user_id: Option<Utf8Bytes>,
  /// Linked X handle, if configured.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  x_handle: Option<Utf8Bytes>,
  /// Whether the linked X account is verified.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  x_verified: Option<bool>,
  /// Whether the linked X handle is hidden from public display.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  x_hidden: Option<bool>,
  /// Guild identifier of this trader, when reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild_id: Option<i64>,
  /// Guild name of this trader, when reported.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild_name: Option<Utf8Bytes>,
}

/// Guild head-to-head duel win/loss/tie record.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelRecord {
  /// Total duel wins.
  wins: i64,
  /// Total duel losses.
  losses: i64,
  /// Total duel ties.
  ties: i64,
  /// Recent duel outcomes (up to 5 entries).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  last5: Vec<Utf8Bytes>,
}

/// Trading competition associated with a guild inside [`RespGetGuild`].
///
/// Generic over `M` (the arbitrary `metadata` JSON object) so callers can deserialize into a typed
/// metadata struct or a raw JSON value without coupling `lightercurl-types` to a specific JSON DOM
/// library.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Competition<M> {
  /// Unique competition identifier.
  competition_id: i64,
  /// Associated guild identifier, if scoped to a guild.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild_id: Option<i64>,
  /// Leaderboard key used for scoring this competition.
  #[view(get(const = false))]
  leaderboard_key: Utf8Bytes,
  /// Competition start timestamp in Unix milliseconds.
  start_time: i64,
  /// Competition end timestamp in Unix milliseconds.
  end_time: i64,
  /// Competition-specific metadata object.
  #[view(get(by = ref))]
  metadata: M,
  /// Creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Last update timestamp in Unix milliseconds.
  updated_at: i64,
}

/// Guild summary nested inside [`RespGuildMembership`] (`GET /api/v1/guild/membership`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Guild {
  /// Nested status code (`0` or `200`, defaults to `0` if omitted).
  #[cfg_attr(feature = "serde", serde(default))]
  code: ErrorCode,
  /// Optional status message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Unique guild identifier.
  guild_id: i64,
  /// Guild display name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Guild description text.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  /// Whether the guild currently accepts join applications.
  accepts_join_requests: bool,
  /// Maximum member capacity.
  max_members: i64,
  /// Guild leader's Ethereum L1 address.
  #[view(get(by = copy))]
  leader_l1: Address,
  /// Current number of active members.
  member_count: i64,
  /// Guild creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Optional guild duel record.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  duel_record: Option<GuildDuelRecord>,
}

/// Guild member record inside [`RespGetGuild`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildMember {
  /// Member's Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Member role within the guild (for example `"leader"`, `"admin"`, or `"member"`).
  #[view(get(const = false))]
  role: Utf8Bytes,
  /// Membership join timestamp in Unix milliseconds.
  joined_at: i64,
  /// Whether the member has opted in to guild duel participation.
  duel_opt_in: bool,
  /// Optional public trader profile for this member.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  profile: Option<PublicProfile>,
}

/// Guild aggregate PnL, volume, and exposure metrics inside [`RespGetGuild`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildPnlStats {
  /// Evaluation window string (for example `"30d"`).
  #[view(get(const = false))]
  time_window: Utf8Bytes,
  /// Aggregate PnL across ranked members in USD.
  pnl: f64,
  /// Aggregate trading volume in USD.
  volume: f64,
  /// Guild rank on the leaderboard for `time_window`.
  rank: i64,
  /// Number of guild members contributing to the ranked stats.
  ranked_member_count: i64,
  /// Aggregate open position exposure in USD.
  open_exposure: f64,
  /// Percentage of open exposure on the long side (omitted when `open_exposure` is zero).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  long_percentage: Option<f64>,
  /// Statistics snapshot timestamp in Unix milliseconds.
  updated_at: i64,
}

/// Aggregated open position across guild members inside [`RespGetGuild`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildPosition {
  /// Public market ID.
  market_id: MarketId,
  /// Market symbol.
  #[view(get(const = false))]
  symbol: Utf8Bytes,
  /// Net position direction (`Long` = `1`, `Short` = `-1`).
  sign: PositionSign,
  /// Net unsigned position magnitude across guild members.
  position: Decimal,
  /// Sum of long member position sizes.
  long_size: Decimal,
  /// Sum of short member position sizes.
  short_size: Decimal,
  /// Aggregate position notional value in USD.
  position_value: Decimal,
  /// Aggregate unrealized PnL in USD.
  unrealized_pnl: Decimal,
  /// Weighted average entry price.
  avg_entry_price: Decimal,
  /// Aggregate return on investment percentage.
  roi: f64,
  /// Number of distinct guild members holding a position in this market.
  member_count: i64,
  /// Number of distinct L2 accounts holding a position in this market.
  account_count: i64,
}

/// Detailed guild response envelope returned by `GET /api/v1/guild`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetGuild<M> {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Unique guild identifier.
  guild_id: i64,
  /// Guild display name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Guild description text.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  description: String,
  /// Whether the guild accepts join requests.
  accepts_join_requests: bool,
  /// Maximum member capacity.
  max_members: i64,
  /// Guild leader's Ethereum L1 address.
  #[view(get(by = copy))]
  leader_l1: Address,
  /// Current active member count.
  member_count: i64,
  /// Guild creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Optional guild duel record.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  duel_record: Option<GuildDuelRecord>,
  /// Current guild members.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  members: Vec<GuildMember>,
  /// Optional 30-day aggregate guild performance statistics.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stats: Option<GuildPnlStats>,
  /// Optional aggregated open positions (populated when `include_positions=true` and positions
  /// exist).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  positions: Option<Vec<GuildPosition>>,
  /// Optional timestamp in Unix milliseconds when `positions` was last refreshed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  positions_updated_at: Option<i64>,
  /// Competitions associated with this guild.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      bound(deserialize = "M: Deserialize<'de>"),
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  competitions: Vec<Competition<M>>,
  /// Whether the guild is currently participating in an active duel.
  in_duel: bool,
}

/// Guild list summary item returned inside [`RespGetGuildList`] and [`RespGuildByReferralCode`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildListItem {
  /// Unique guild identifier.
  guild_id: i64,
  /// Guild display name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Whether the guild accepts join requests.
  accepts_join_requests: bool,
  /// Maximum member capacity.
  max_members: i64,
  /// Current active member count.
  member_count: i64,
  /// Optional guild duel record.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  duel_record: Option<GuildDuelRecord>,
  /// Whether the guild is currently in an active duel.
  in_duel: bool,
}

/// Paginated guild directory envelope returned by `GET /api/v1/guild/list`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetGuildList {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Total number of matching active guilds.
  total: i64,
  /// Guild summary entries in this page.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  guilds: Vec<GuildListItem>,
}

/// Response envelope returned by `GET /api/v1/guild/byReferralCode`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGuildByReferralCode {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Guild owned by the referral code's holder, or `None` when none exists.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild: Option<GuildListItem>,
}

/// Ranked guild entry inside [`RespGuildLeaderboard`] (`GET /api/v1/guild/leaderboard`).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildLeaderboardEntry {
  /// Guild rank for the requested time window.
  rank: i64,
  /// Unique guild identifier.
  guild_id: i64,
  /// Guild display name.
  #[view(get(const = false))]
  name: Utf8Bytes,
  /// Whether the guild accepts join requests.
  accepts_join_requests: bool,
  /// Total active member count.
  member_count: i64,
  /// Number of guild members counted in the ranking.
  ranked_member_count: i64,
  /// Aggregate PnL in USD.
  pnl: f64,
  /// Aggregate trading volume in USD.
  volume: f64,
  /// Aggregate open position exposure in USD.
  open_exposure: f64,
  /// Percentage of open exposure on the long side (omitted when `open_exposure` is zero).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  long_percentage: Option<f64>,
  /// Optional guild duel record.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  duel_record: Option<GuildDuelRecord>,
}

/// Response envelope returned by `GET /api/v1/guild/leaderboard`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGuildLeaderboard {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Number of guilds currently ranked on the leaderboard.
  ranked_guild_count: i64,
  /// Total number of active guilds.
  total_guild_count: i64,
  /// Leaderboard snapshot timestamp in Unix milliseconds.
  updated_at: i64,
  /// Ranked guild entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  entries: Vec<GuildLeaderboardEntry>,
}

/// Pending guild invitation code returned inside [`RespGuildMembership`].
///
/// Redacts [`code`](Self::code) in [`Debug`](core::fmt::Debug) output so bearer invite codes are
/// not leaked into logs.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildInviteCode {
  /// Redeemable invite code string.
  #[view(get(const = false))]
  code: Utf8Bytes,
  /// Target guild identifier.
  guild_id: i64,
  /// Target guild display name.
  #[view(get(const = false))]
  guild_name: Utf8Bytes,
  /// Optional Ethereum L1 address this invite is bound to.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_address"
    )
  )]
  bound_l1: Option<Address>,
  /// Ethereum L1 address of the guild member who created the invite.
  #[view(get(by = copy))]
  created_by_l1: Address,
  /// Invite lifecycle status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
  /// Invite creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Invite expiration timestamp in Unix milliseconds.
  expires_at: i64,
  /// Optional timestamp in Unix milliseconds when the invite was resolved.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  resolved_at: Option<i64>,
  /// Optional Ethereum L1 address that redeemed the invite.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde_helpers::empty_str_address"
    )
  )]
  redeemed_by_l1: Option<Address>,
  /// Optional public profile of the invitee bound to this invite.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  bound_profile: Option<PublicProfile>,
}

impl core::fmt::Debug for GuildInviteCode {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GuildInviteCode")
      .field("code", &"[REDACTED]")
      .field("guild_id", &self.guild_id)
      .field("guild_name", &self.guild_name)
      .field("bound_l1", &self.bound_l1)
      .field("created_by_l1", &self.created_by_l1)
      .field("status", &self.status)
      .field("created_at", &self.created_at)
      .field("expires_at", &self.expires_at)
      .field("resolved_at", &self.resolved_at)
      .field("redeemed_by_l1", &self.redeemed_by_l1)
      .field("bound_profile", &self.bound_profile)
      .finish()
  }
}

/// Guild membership application record inside [`RespGuildJoinRequest`] and [`RespGuildMembership`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildJoinRequest {
  /// Unique join-request identifier.
  request_id: i64,
  /// Target guild identifier.
  guild_id: i64,
  /// Target guild display name.
  #[view(get(const = false))]
  guild_name: Utf8Bytes,
  /// Applicant's Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Application status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
  /// Application attribution source string (for example `"referral_prompt"`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  source: Utf8Bytes,
  /// Application creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Application expiration timestamp in Unix milliseconds.
  expires_at: i64,
  /// Optional public profile of the applicant.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  profile: Option<PublicProfile>,
}

/// Response envelope returned by `POST /api/v1/guild/join/request`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGuildJoinRequest {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Submitted join request record.
  request: GuildJoinRequest,
}

/// Response envelope returned by `GET /api/v1/guild/membership`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGuildMembership {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Account's guild membership status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
  /// Optional role within the current guild (for example `"leader"`, `"admin"`, or `"member"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  role: Option<Utf8Bytes>,
  /// Optional current guild summary when the account belongs to a guild.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  guild: Option<Guild>,
  /// Pending outbound join applications.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  pending_requests: Vec<GuildJoinRequest>,
  /// Pending inbound guild invitations.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  pending_invites: Vec<GuildInviteCode>,
}

/// One participating guild side inside [`GuildDuel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelSide {
  /// Participating guild identifier (`0` on the `challenged` side of an unaccepted open
  /// challenge).
  guild_id: i64,
  /// Participating guild display name (`""` on the `challenged` side of an open challenge).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  name: Utf8Bytes,
  /// Guild leader's Ethereum L1 address (`None` when the wire emits `""` on an open challenge).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde_helpers::empty_str_address")
  )]
  leader_l1: Option<Address>,
  /// Number of members on this side's roster.
  roster_size: i64,
  /// Optional timestamp in Unix milliseconds when this side's roster was locked.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  roster_locked_at: Option<i64>,
  /// Escrow staking status string (may be `""` while proposed).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stake_status: Utf8Bytes,
  /// Total USDC staked so far in base units (`10^6` per USDC).
  staked_amount: i64,
  /// Stake transaction hash string (may be `""` before staking).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stake_tx_hash: Utf8Bytes,
  /// Optional public profile of this side's guild leader.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  leader_profile: Option<PublicProfile>,
}

/// Agreed duel terms nested inside [`GuildDuel`] once an offer has been accepted.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelTerms {
  /// Scoring metric for the duel.
  metric: GuildDuelMetric,
  /// Required per-side USDC stake in base units (`10^6` per USDC).
  stake_amount: i64,
  /// Competition window start timestamp in Unix milliseconds.
  start_time: i64,
  /// Competition window duration in seconds.
  duration_secs: i64,
  /// Minimum required members per side.
  min_members: i64,
  /// Competition window end timestamp in Unix milliseconds.
  end_time: i64,
}

/// Challenge proposal or counteroffer entry inside [`GuildDuel`] and [`RespGetGuildDuel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelOffer {
  /// Unique offer identifier.
  offer_id: i64,
  /// Monotonic offer sequence number within the duel.
  seq: i64,
  /// Guild identifier that submitted this offer.
  from_guild_id: i64,
  /// Ethereum L1 address of the guild leader who submitted this offer.
  #[view(get(by = copy))]
  created_by_l1: Address,
  /// Proposed scoring metric.
  metric: GuildDuelMetric,
  /// Proposed per-side USDC stake in base units (`10^6` per USDC).
  stake_amount: i64,
  /// Proposed competition start timestamp in Unix milliseconds.
  start_time: i64,
  /// Proposed competition duration in seconds.
  duration_secs: i64,
  /// Proposed minimum members per side.
  min_members: i64,
  /// Proposed competition end timestamp in Unix milliseconds.
  end_time: i64,
  /// Optional challenge message attached by the proposer.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<String>,
  /// Offer resolution status.
  status: GuildDuelOfferStatus,
  /// Offer creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Offer expiration timestamp in Unix milliseconds.
  expires_at: i64,
  /// Optional timestamp in Unix milliseconds when this offer was resolved.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  resolved_at: Option<i64>,
}

/// Top-level duel score summary nested inside [`GuildDuel`].
#[derive(Debug, Copy, Clone, PartialEq, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelScore {
  /// Challenger guild's composite score.
  challenger_score: f64,
  /// Challenged guild's composite score.
  challenged_score: f64,
  /// Score calculation timestamp in Unix milliseconds.
  scored_at: i64,
}

/// Guild duel summary nested inside [`RespGetGuildDuel`] and [`RespGetGuildDuelList`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuel {
  /// Unique duel identifier.
  duel_id: i64,
  /// Current lifecycle status of the duel.
  status: GuildDuelStatus,
  /// Challenger guild side.
  challenger: GuildDuelSide,
  /// Challenged guild side (`guild_id == 0` for an unaccepted open challenge).
  challenged: GuildDuelSide,
  /// Locked duel terms once an offer has been accepted.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  terms: Option<GuildDuelTerms>,
  /// Currently pending offer while the duel is proposed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pending_offer: Option<GuildDuelOffer>,
  /// Optional expiration timestamp of the pending offer in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  offer_expires_at: Option<i64>,
  /// Optional escrow funding deadline in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding_deadline: Option<i64>,
  /// Optional winning guild identifier once finished/settled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  winner_guild_id: Option<i64>,
  /// Optional composite duel score snapshot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  score: Option<GuildDuelScore>,
  /// Duel creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Optional acceptance timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  accepted_at: Option<i64>,
  /// Optional live-start timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  live_at: Option<i64>,
  /// Optional completion timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  finished_at: Option<i64>,
  /// Optional settlement timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  settled_at: Option<i64>,
}

/// Roster entry for a guild duel participant inside [`RespGetGuildDuel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelRosterMember {
  /// Participating member's Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Guild identifier this member represents.
  guild_id: i64,
  /// Ethereum L1 address of the guild leader who selected this member.
  #[view(get(by = copy))]
  selected_by_l1: Address,
  /// Optional public trader profile.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  profile: Option<PublicProfile>,
}

/// Escrow funding instructions returned inside [`RespGetGuildDuel`] while the duel is `accepted`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelStakeInfo {
  /// Escrow destination L2 account index for stake transfers.
  escrow_account_index: AccountIndex,
  /// Total required stake amount in USDC base units (`10^6` per USDC).
  amount: i64,
  /// Memo string required on the stake transfer.
  #[view(get(const = false))]
  memo: Utf8Bytes,
  /// Funding deadline timestamp in Unix milliseconds.
  funding_deadline: i64,
}

/// Stake contribution record inside [`RespGetGuildDuel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelContribution {
  /// Guild identifier credited with this contribution.
  guild_id: i64,
  /// Contributor's Ethereum L1 address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Contributor's L2 account index.
  account_index: AccountIndex,
  /// Contributed USDC amount in base units (`10^6` per USDC).
  amount: i64,
  /// Contribution timestamp in Unix milliseconds.
  created_at: i64,
  /// Optional public profile of the contributor.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  profile: Option<PublicProfile>,
}

/// Settlement payout or refund transfer record inside [`RespGetGuildDuel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelPayout {
  /// Recipient guild identifier.
  guild_id: i64,
  /// Recipient L2 account index.
  to_account_index: AccountIndex,
  /// Payout or refund USDC amount in base units (`10^6` per USDC).
  amount: i64,
  /// Transfer category (`payout` or `refund`).
  kind: GuildDuelPayoutKind,
  /// Transfer confirmation status (`pending` or `confirmed`).
  status: GuildDuelPayoutStatus,
  /// L2 transfer transaction hash string.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  tx_hash: Utf8Bytes,
  /// Transfer creation timestamp in Unix milliseconds.
  created_at: i64,
  /// Transfer confirmation timestamp in Unix milliseconds (`0` while pending).
  #[cfg_attr(feature = "serde", serde(default))]
  confirmed_at: i64,
}

/// Per-member duel performance breakdown inside [`RespGetGuildDuel`].
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GuildDuelMemberScore {
  /// Member's guild identifier.
  guild_id: i64,
  /// Member's Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Member PnL during the duel in USDC base units (`10^6` per USDC).
  pnl: i64,
  /// Member starting/reference capital in USDC base units (`10^6` per USDC).
  capital: i64,
  /// Member return on investment.
  roi: f64,
  /// Member trading volume during the duel in USDC base units (`10^6` per USDC).
  volume: i64,
  /// Optional public profile of the member.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  profile: Option<PublicProfile>,
}

/// Detailed guild duel response envelope returned by `GET /api/v1/guild/duel`,
/// `GET /api/v1/guild/myDuel`, `POST /api/v1/guild/duel/accept`,
/// `POST /api/v1/guild/duel/challenge`, `POST /api/v1/guild/duel/decline`, and
/// `POST /api/v1/guild/duel/stake`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetGuildDuel {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Core duel metadata and status.
  duel: GuildDuel,
  /// Complete offer and counteroffer history for this duel.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  offers: Vec<GuildDuelOffer>,
  /// Locked rosters (and caller's draft roster on `GET /api/v1/guild/myDuel`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  roster: Vec<GuildDuelRosterMember>,
  /// Optional escrow funding instructions (populated while the duel is `accepted`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stake_info: Option<GuildDuelStakeInfo>,
  /// Recorded stake contributions.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  stakes: Vec<GuildDuelContribution>,
  /// Settlement payouts and refunds.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  payouts: Vec<GuildDuelPayout>,
  /// Per-member duel performance scores.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  scores: Vec<GuildDuelMemberScore>,
}

/// Paginated guild duel list envelope returned by `GET /api/v1/guild/duel/list` and
/// `GET /api/v1/guild/myDuels`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetGuildDuelList {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Opaque pagination cursor for the next page, if more duels exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Matching guild duel summaries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  duels: Vec<GuildDuel>,
}

/// Response envelope returned by `GET /api/v1/guild/duel/metrics`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGuildDuelMetrics {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Challenge scoring metric identifiers accepted for new duels (for example
  /// `"pnl_sqrt_capital"`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  metrics: Vec<Utf8Bytes>,
}
