//! Guild discovery, membership, leaderboard, and guild duel HTTP operations (Lighter Core).

#[cfg(feature = "serde")]
use core::fmt::Write as _;
use std::{string::String, vec::Vec};

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::rest::{
  guilds::{
    RespGetGuild, RespGetGuildDuel, RespGetGuildDuelList, RespGetGuildList,
    RespGuildByReferralCode, RespGuildDuelMetrics, RespGuildJoinRequest, RespGuildLeaderboard,
    RespGuildMembership,
  },
  system::ResultCode,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::{GuildDuelListStatus, GuildDuelMetric, LeaderboardTimeWindow, MyGuildDuelsStatus},
  ids::AccountIndex,
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

#[cfg(feature = "serde")]
fn encode_l1_addresses(addresses: &[Address]) -> Result<String, EncodeError> {
  if addresses.is_empty() {
    return Err(EncodeError::InvalidInput(
      "l1_addresses must not be empty when Some",
    ));
  }
  let mut csv = String::with_capacity(addresses.len() * 43);
  for (idx, addr) in addresses.iter().enumerate() {
    if idx > 0 {
      csv.push(',');
    }
    let _ = write!(csv, "{addr:#x}");
  }
  Ok(csv)
}

/// `GET /api/v1/guild` — Looks up a guild by `guild_id`, returning its members, 30-day stats, and
/// optionally aggregated open positions (Lighter Core, public read).
///
/// Attach a token via [`HttpOperation::authenticated`](crate::http::HttpOperation::authenticated)
/// when per-L1-address rate limits are desired.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetGuild {
  /// Target guild identifier (must be greater than zero).
  guild_id: i64,
  /// Optional flag requesting aggregated open positions across guild members.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  include_positions: Option<bool>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuild {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuild<serde_json::Value>;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.guild_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "guild_id must be greater than zero",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild");
    qb.push_display("guild_id", self.guild_id);
    if let Some(include_positions) = self.include_positions {
      qb.push_bool("include_positions", include_positions);
    }
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuild::<serde_json::Value>::code,
      RespGetGuild::<serde_json::Value>::message,
    )
  }
}

/// `GET /api/v1/guild/byReferralCode` — Looks up a referral code owner's guild (Lighter Core,
/// public read).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetGuildByReferralCode {
  /// Referral code to resolve.
  #[view(new(into), get(const = false))]
  code: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildByReferralCode {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGuildByReferralCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.code.is_empty() {
      return Err(EncodeError::InvalidInput("code must not be empty"));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/byReferralCode");
    qb.push_str("code", self.code.as_str());
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGuildByReferralCode::code,
      RespGuildByReferralCode::message,
    )
  }
}

/// `GET /api/v1/guild/list` — Lists active guilds with optional search and pagination (Lighter
/// Core, public read).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetGuildList {
  /// Optional maximum number of guilds to return (`1..=100`, server default `20`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional pagination offset (`0..=100_000`, server default `0`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  offset: Option<u32>,
  /// Optional guild name search filter.
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  search: Option<String>,
}

impl GetGuildList {
  /// Queries active guilds with server-default pagination.
  #[inline]
  pub const fn new() -> Self {
    Self {
      limit: None,
      offset: None,
      search: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildList {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildList;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/list");
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_display("offset", self.offset);
    qb.push_opt_str("search", self.search.as_deref());
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildList::code,
      RespGetGuildList::message,
    )
  }
}

/// `GET /api/v1/guild/leaderboard` — Fetches the public guild leaderboard (Lighter Core, public
/// read).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetGuildLeaderboard {
  /// Optional leaderboard evaluation window (`24h`, `7d`, `30d`, `all`; server default `30d`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  time_window: Option<LeaderboardTimeWindow>,
  /// Optional guild ID filter (`>= 0`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  guild_id: Option<i64>,
  /// Optional guild name search filter.
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  search: Option<String>,
  /// Optional maximum number of ranked entries to return (`1..=100`, server default `20`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional pagination offset (`0..=100_000`, server default `0`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  offset: Option<u32>,
}

impl GetGuildLeaderboard {
  /// Queries the default 30-day guild leaderboard without filters.
  #[inline]
  pub const fn new() -> Self {
    Self {
      time_window: None,
      guild_id: None,
      search: None,
      limit: None,
      offset: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildLeaderboard {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGuildLeaderboard;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(guild_id) = self.guild_id
      && guild_id < 0
    {
      return Err(EncodeError::InvalidInput(
        "guild_id must be non-negative when Some",
      ));
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/leaderboard");
    qb.push_opt_str(
      "time_window",
      self.time_window.as_ref().map(LeaderboardTimeWindow::as_str),
    );
    qb.push_opt_display("guild_id", self.guild_id);
    qb.push_opt_str("search", self.search.as_deref());
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_display("offset", self.offset);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGuildLeaderboard::code,
      RespGuildLeaderboard::message,
    )
  }
}

/// `GET /api/v1/guild/duel` — Fetches public details, offer history, locked rosters, stakes,
/// payouts, and scores for a guild duel (Lighter Core, public read).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetGuildDuel {
  /// Target duel identifier (must be greater than zero).
  duel_id: i64,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildDuel {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuel;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.duel_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "duel_id must be greater than zero",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/duel");
    qb.push_display("duel_id", self.duel_id);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuel::code,
      RespGetGuildDuel::message,
    )
  }
}

/// `GET /api/v1/guild/duel/list` — Lists public guild duels or open challenges (Lighter Core,
/// public read).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetGuildDuelList {
  /// Optional guild ID filter (`>= 0`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  guild_id: Option<i64>,
  /// Optional status bucket filter (`open`, `upcoming`, `live`, `finished`, or `all`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  status: Option<GuildDuelListStatus>,
  /// Optional maximum number of duels to return (`1..=100`, server default `20`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional opaque pagination cursor from the previous response.
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

impl GetGuildDuelList {
  /// Queries public guild duels with server-default filters.
  #[inline]
  pub const fn new() -> Self {
    Self {
      guild_id: None,
      status: None,
      limit: None,
      cursor: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildDuelList {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuelList;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(guild_id) = self.guild_id
      && guild_id < 0
    {
      return Err(EncodeError::InvalidInput(
        "guild_id must be non-negative when Some",
      ));
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/duel/list");
    qb.push_opt_display("guild_id", self.guild_id);
    qb.push_opt_str(
      "status",
      self.status.as_ref().map(GuildDuelListStatus::as_str),
    );
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuelList::code,
      RespGetGuildDuelList::message,
    )
  }
}

/// `GET /api/v1/guild/duel/metrics` — Lists scoring metrics available for new guild duel
/// challenges (Lighter Core, public read).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetGuildDuelMetrics;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildDuelMetrics {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGuildDuelMetrics;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/guild/duel/metrics",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGuildDuelMetrics::code,
      RespGuildDuelMetrics::message,
    )
  }
}

/// `GET /api/v1/guild/membership` — Fetches the caller's guild membership, role, pending join
/// requests, and pending invitations (Lighter Core, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetGuildMembership {
  /// Target account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetGuildMembership {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetGuildMembership")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetGuildMembership {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGuildMembership;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/membership");
    qb.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGuildMembership::code,
      RespGuildMembership::message,
    )
  }
}

/// `GET /api/v1/guild/myDuel` — Fetches one of the caller's guild duels by `duel_id`, including
/// the caller's draft roster and any locked rosters (Lighter Core, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetMyGuildDuel {
  /// Caller's account index.
  account_index: AccountIndex,
  /// Target duel identifier (must be greater than zero).
  duel_id: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetMyGuildDuel {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetMyGuildDuel")
      .field("account_index", &self.account_index)
      .field("duel_id", &self.duel_id)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetMyGuildDuel {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuel;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.duel_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "duel_id must be greater than zero",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/myDuel");
    qb.push_display("account_index", self.account_index);
    qb.push_display("duel_id", self.duel_id);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuel::code,
      RespGetGuildDuel::message,
    )
  }
}

/// `GET /api/v1/guild/myDuels` — Lists the caller's guild duels including proposals (Lighter Core,
/// authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetMyGuildDuels {
  /// Caller's account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional status filter (`active`, `live`, `finished`, or `all`; server default `all`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  status: Option<MyGuildDuelsStatus>,
  /// Optional maximum number of duels to return (`1..=100`, server default `20`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
  /// Optional opaque pagination cursor from the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

impl core::fmt::Debug for GetMyGuildDuels {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetMyGuildDuels")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .field("status", &self.status)
      .field("limit", &self.limit)
      .field("cursor", &self.cursor)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetMyGuildDuels {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuelList;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/guild/myDuels");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_str(
      "status",
      self.status.as_ref().map(MyGuildDuelsStatus::as_str),
    );
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuelList::code,
      RespGetGuildDuelList::message,
    )
  }
}

/// `POST /api/v1/guild/duel/accept` — Accepts a pending duel offer and locks both rosters (Lighter
/// Core, guild leader only, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct AcceptGuildDuel {
  /// Accepting guild leader's account index.
  account_index: AccountIndex,
  /// Target duel identifier (must be greater than zero).
  duel_id: i64,
  /// Pending offer identifier (`pending_offer.offer_id`, must be greater than zero).
  offer_id: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional L1 addresses forming the accepting side's draft roster (encoded comma-separated).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  l1_addresses: Option<Vec<Address>>,
}

impl core::fmt::Debug for AcceptGuildDuel {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("AcceptGuildDuel")
      .field("account_index", &self.account_index)
      .field("duel_id", &self.duel_id)
      .field("offer_id", &self.offer_id)
      .field("auth_token", &"[REDACTED]")
      .field("l1_addresses", &self.l1_addresses)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for AcceptGuildDuel {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuel;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.duel_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "duel_id must be greater than zero",
      ));
    }
    if self.offer_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "offer_id must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_display("duel_id", self.duel_id);
    form.push_display("offer_id", self.offer_id);
    if let Some(addresses) = self.l1_addresses.as_deref() {
      let csv = encode_l1_addresses(addresses)?;
      form.push_str("l1_addresses", csv.as_str());
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/guild/duel/accept",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuel::code,
      RespGetGuildDuel::message,
    )
  }
}

/// `POST /api/v1/guild/duel/challenge` — Issues an open or targeted guild duel challenge (Lighter
/// Core, guild leader only, authenticated).
///
/// Omit [`target_guild_id`](Self::target_guild_id) (or pass `0`) for an open challenge.
/// `stake_amount` is denominated in USDC base units (`10^6` per USDC; published range
/// `1_000_000_000..=100_000_000_000`), and `duration_secs` is a whole number of hours (published
/// range `172_800..=604_800`). Only [`GuildDuelMetric::PnlSqrtCapital`] is currently accepted for
/// new challenges. Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct ChallengeGuildDuel {
  /// Challenging guild leader's account index.
  account_index: AccountIndex,
  /// Duel scoring metric (`GuildDuelMetric::PnlSqrtCapital` for new challenges).
  metric: GuildDuelMetric,
  /// Required per-side USDC stake in base units (`10^6` per USDC, must be positive).
  stake_amount: i64,
  /// Proposed competition start timestamp in Unix milliseconds (wire field `start_time`).
  start_time_ms: i64,
  /// Proposed competition duration in seconds (whole hours, must be positive).
  duration_secs: i64,
  /// Minimum required members per side (must be greater than zero).
  min_members: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional target guild ID for a targeted challenge (omit or `0` for an open challenge).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  target_guild_id: Option<i64>,
  /// Optional challenge message shown on the offer.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  message: Option<String>,
  /// Optional L1 addresses forming the challenger's draft roster (encoded comma-separated).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  l1_addresses: Option<Vec<Address>>,
}

impl core::fmt::Debug for ChallengeGuildDuel {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("ChallengeGuildDuel")
      .field("account_index", &self.account_index)
      .field("metric", &self.metric)
      .field("stake_amount", &self.stake_amount)
      .field("start_time_ms", &self.start_time_ms)
      .field("duration_secs", &self.duration_secs)
      .field("min_members", &self.min_members)
      .field("auth_token", &"[REDACTED]")
      .field("target_guild_id", &self.target_guild_id)
      .field("message", &self.message)
      .field("l1_addresses", &self.l1_addresses)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for ChallengeGuildDuel {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuel;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if let Some(target_guild_id) = self.target_guild_id
      && target_guild_id < 0
    {
      return Err(EncodeError::InvalidInput(
        "target_guild_id must be non-negative when Some",
      ));
    }
    if self.stake_amount <= 0 {
      return Err(EncodeError::InvalidInput(
        "stake_amount must be greater than zero",
      ));
    }
    if self.start_time_ms <= 0 {
      return Err(EncodeError::InvalidInput(
        "start_time_ms must be greater than zero",
      ));
    }
    if self.duration_secs <= 0 {
      return Err(EncodeError::InvalidInput(
        "duration_secs must be greater than zero",
      ));
    }
    if self.min_members <= 0 {
      return Err(EncodeError::InvalidInput(
        "min_members must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    if let Some(target_guild_id) = self.target_guild_id {
      form.push_display("target_guild_id", target_guild_id);
    }
    form.push_str("metric", self.metric.as_str());
    form.push_display("stake_amount", self.stake_amount);
    form.push_display("start_time", self.start_time_ms);
    form.push_display("duration_secs", self.duration_secs);
    form.push_display("min_members", self.min_members);
    if let Some(message) = self.message.as_deref() {
      form.push_str("message", message);
    }
    if let Some(addresses) = self.l1_addresses.as_deref() {
      let csv = encode_l1_addresses(addresses)?;
      form.push_str("l1_addresses", csv.as_str());
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/guild/duel/challenge",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuel::code,
      RespGetGuildDuel::message,
    )
  }
}

/// `POST /api/v1/guild/duel/decline` — Declines a pending targeted guild duel offer (Lighter Core,
/// receiving guild leader only, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct DeclineGuildDuel {
  /// Receiving guild leader's account index.
  account_index: AccountIndex,
  /// Target duel identifier (must be greater than zero).
  duel_id: i64,
  /// Pending targeted offer identifier (must be greater than zero).
  offer_id: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for DeclineGuildDuel {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("DeclineGuildDuel")
      .field("account_index", &self.account_index)
      .field("duel_id", &self.duel_id)
      .field("offer_id", &self.offer_id)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for DeclineGuildDuel {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuel;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.duel_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "duel_id must be greater than zero",
      ));
    }
    if self.offer_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "offer_id must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_display("duel_id", self.duel_id);
    form.push_display("offer_id", self.offer_id);
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/guild/duel/decline",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuel::code,
      RespGetGuildDuel::message,
    )
  }
}

/// `POST /api/v1/guild/duel/stake` — Reports an executed USDC stake transfer to duel escrow by its
/// `tx_hash` (Lighter Core, locked-roster member, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct StakeGuildDuel {
  /// Contributing roster member's account index.
  account_index: AccountIndex,
  /// Target duel identifier (must be greater than zero).
  duel_id: i64,
  /// Hash of the executed USDC transfer to the duel escrow account.
  #[view(new(into), get(const = false))]
  tx_hash: Utf8Bytes,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for StakeGuildDuel {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("StakeGuildDuel")
      .field("account_index", &self.account_index)
      .field("duel_id", &self.duel_id)
      .field("tx_hash", &self.tx_hash)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for StakeGuildDuel {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespGetGuildDuel;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.duel_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "duel_id must be greater than zero",
      ));
    }
    if self.tx_hash.is_empty() {
      return Err(EncodeError::InvalidInput("tx_hash must not be empty"));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_display("duel_id", self.duel_id);
    form.push_str("tx_hash", self.tx_hash.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/guild/duel/stake",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetGuildDuel::code,
      RespGetGuildDuel::message,
    )
  }
}

/// `POST /api/v1/guild/join/request` — Submits a membership application to a guild that accepts
/// join requests (Lighter Core, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RequestJoinGuild {
  /// Applicant's account index.
  account_index: AccountIndex,
  /// Target guild identifier (must be greater than zero).
  guild_id: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional attribution source (for example `"referral_prompt"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  source: Option<Utf8Bytes>,
}

impl core::fmt::Debug for RequestJoinGuild {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("RequestJoinGuild")
      .field("account_index", &self.account_index)
      .field("guild_id", &self.guild_id)
      .field("auth_token", &"[REDACTED]")
      .field("source", &self.source)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for RequestJoinGuild {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespGuildJoinRequest;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.guild_id <= 0 {
      return Err(EncodeError::InvalidInput(
        "guild_id must be greater than zero",
      ));
    }
    if let Some(source) = self.source.as_ref()
      && source.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "source must not be empty when Some",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_display("guild_id", self.guild_id);
    if let Some(source) = self.source.as_ref() {
      form.push_str("source", source.as_str());
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/guild/join/request",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGuildJoinRequest::code,
      RespGuildJoinRequest::message,
    )
  }
}

/// `POST /api/v1/guild/leave` — Leaves the caller's current guild (Lighter Core, authenticated).
///
/// Guild leaders must transfer leadership before leaving. Redacts
/// [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct LeaveGuild {
  /// Departing member's account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for LeaveGuild {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("LeaveGuild")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for LeaveGuild {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/guild/leave",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ResultCode::code, ResultCode::message)
  }
}
