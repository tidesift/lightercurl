//! Referral code, kickback, referral points, referral statistics, and user referral HTTP
//! operations.

#[cfg(feature = "serde")]
use std::format;
use std::string::String;

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::rest::{
  referral::{
    ReferralCode, ReferralPoints, ReferralStats, RespUpdateKickback, RespUpdateReferralCode,
    UserReferrals,
  },
  system::ResultCode,
};
use lightercurl_types::{Decimal, Utf8Bytes, ids::AccountIndex};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `POST /api/v1/referral/create` — Creates a referral code for an account (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct CreateReferralCode {
  /// Target account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for CreateReferralCode {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("CreateReferralCode")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for CreateReferralCode {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = ReferralCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/referral/create",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ReferralCode::code, ReferralCode::message)
  }
}

/// `GET /api/v1/referral/get` — Fetches the referral code for an account (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetReferralCode {
  /// Target account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetReferralCode {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetReferralCode")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetReferralCode {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ReferralCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/referral/get");
    qb.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ReferralCode::code, ReferralCode::message)
  }
}

/// `POST /api/v1/referral/kickback/update` — Updates the referral reward kickback percentage for
/// an account (allowed once per day, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct UpdateReferralKickback {
  /// Target account index.
  account_index: AccountIndex,
  /// Kickback percentage in `0..=100` (exact base-10 decimal).
  kickback_percentage: Decimal,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for UpdateReferralKickback {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("UpdateReferralKickback")
      .field("account_index", &self.account_index)
      .field("kickback_percentage", &self.kickback_percentage)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UpdateReferralKickback {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = RespUpdateKickback;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.kickback_percentage.is_negative() || self.kickback_percentage > Decimal::from(100u8) {
      return Err(EncodeError::InvalidInput(
        "kickback_percentage must be between 0 and 100",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_display("kickback_percentage", self.kickback_percentage);
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/referral/kickback/update",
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
      RespUpdateKickback::code,
      RespUpdateKickback::message,
    )
  }
}

/// `GET /api/v1/referral/points` — Fetches referral reward points breakdown (Lighter on Robinhood
/// Chain, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetReferralPoints {
  /// Target account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetReferralPoints {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetReferralPoints")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetReferralPoints {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ReferralPoints;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/referral/points");
    qb.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/referral/stats` — Fetches trade stats summed across a referrer's referred users
/// (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetReferralStats {
  /// Referrer Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional flag restricting statistics to users eligible for the referral program.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  is_eligible: Option<bool>,
}

impl core::fmt::Debug for GetReferralStats {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetReferralStats")
      .field("l1_address", &self.l1_address)
      .field("auth_token", &"[REDACTED]")
      .field("is_eligible", &self.is_eligible)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetReferralStats {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ReferralStats;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/referral/stats");
    let hex = format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", hex.as_str());
    if let Some(is_eligible) = self.is_eligible {
      qb.push_bool("is_eligible", is_eligible);
    }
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
      ReferralStats::code,
      ReferralStats::message,
    )
  }
}

/// `POST /api/v1/referral/update` — Updates an account's referral code (allowed once per account,
/// authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct UpdateReferralCode {
  /// Target account index.
  account_index: AccountIndex,
  /// New referral code string.
  #[view(new(into), get(const = false))]
  new_referral_code: Utf8Bytes,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for UpdateReferralCode {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("UpdateReferralCode")
      .field("account_index", &self.account_index)
      .field("new_referral_code", &self.new_referral_code)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UpdateReferralCode {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = RespUpdateReferralCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.new_referral_code.is_empty() {
      return Err(EncodeError::InvalidInput(
        "new_referral_code must not be empty",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_str("new_referral_code", self.new_referral_code.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/referral/update",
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
      RespUpdateReferralCode::code,
      RespUpdateReferralCode::message,
    )
  }
}

/// `POST /api/v1/referral/use` — Binds a referral code to an L1 wallet address (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) and [`signature`](Self::signature) in
/// [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct UseReferralCode {
  /// Target Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Referral code to apply.
  #[view(new(into), get(const = false))]
  referral_code: Utf8Bytes,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional Discord handle associated with the referral.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  discord: Option<Utf8Bytes>,
  /// Optional Telegram handle associated with the referral.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  telegram: Option<Utf8Bytes>,
  /// Optional X (Twitter) username associated with the referral (maximum 40 characters).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  x: Option<Utf8Bytes>,
  /// Optional wallet signature authenticating the referral binding.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  signature: Option<Utf8Bytes>,
  /// Optional attribution source tag.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  source: Option<Utf8Bytes>,
}

impl core::fmt::Debug for UseReferralCode {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("UseReferralCode")
      .field("l1_address", &self.l1_address)
      .field("referral_code", &self.referral_code)
      .field("auth_token", &"[REDACTED]")
      .field("discord", &self.discord)
      .field("telegram", &self.telegram)
      .field("x", &self.x)
      .field("signature", &self.signature.as_ref().map(|_| "[REDACTED]"))
      .field("source", &self.source)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UseReferralCode {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.referral_code.is_empty() {
      return Err(EncodeError::InvalidInput("referral_code must not be empty"));
    }
    if let Some(sig) = self.signature.as_ref()
      && sig.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "signature must not be empty when Some",
      ));
    }
    let mut form = FormBuilder::new();
    let hex = format!("{:#x}", self.l1_address);
    form.push_str("l1_address", hex.as_str());
    form.push_str("referral_code", self.referral_code.as_str());
    if let Some(discord) = self.discord.as_ref() {
      form.push_str("discord", discord.as_str());
    }
    if let Some(telegram) = self.telegram.as_ref() {
      form.push_str("telegram", telegram.as_str());
    }
    if let Some(x) = self.x.as_ref() {
      form.push_str("x", x.as_str());
    }
    if let Some(signature) = self.signature.as_ref() {
      form.push_str("signature", signature.as_str());
    }
    if let Some(source) = self.source.as_ref() {
      form.push_str("source", source.as_str());
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/referral/use",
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

/// `GET /api/v1/referral/userReferrals` — Fetches paginated referred users and aggregate referral
/// totals for an L1 wallet address (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetUserReferrals {
  /// Referrer Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional pagination cursor from the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional inclusive statistics start timestamp in Unix milliseconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  stats_start_timestamp_ms: Option<i64>,
  /// Optional statistics end timestamp in Unix milliseconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  stats_end_timestamp_ms: Option<i64>,
  /// Optional maximum number of records to return (`1..=300`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
  /// Optional flag restricting statistics to users eligible for the referral program.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  is_eligible: Option<bool>,
}

impl core::fmt::Debug for GetUserReferrals {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetUserReferrals")
      .field("l1_address", &self.l1_address)
      .field("auth_token", &"[REDACTED]")
      .field("cursor", &self.cursor)
      .field("stats_start_timestamp_ms", &self.stats_start_timestamp_ms)
      .field("stats_end_timestamp_ms", &self.stats_end_timestamp_ms)
      .field("limit", &self.limit)
      .field("is_eligible", &self.is_eligible)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetUserReferrals {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = UserReferrals;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    if let (Some(start), Some(end)) = (self.stats_start_timestamp_ms, self.stats_end_timestamp_ms)
      && start >= end
    {
      return Err(EncodeError::InvalidInput(
        "stats_start_timestamp_ms must be strictly less than stats_end_timestamp_ms",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/referral/userReferrals");
    let hex = format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", hex.as_str());
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_display("stats_start_timestamp", self.stats_start_timestamp_ms);
    qb.push_opt_display("stats_end_timestamp", self.stats_end_timestamp_ms);
    qb.push_opt_display("limit", self.limit);
    if let Some(is_eligible) = self.is_eligible {
      qb.push_bool("is_eligible", is_eligible);
    }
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
      UserReferrals::code,
      UserReferrals::message,
    )
  }
}
