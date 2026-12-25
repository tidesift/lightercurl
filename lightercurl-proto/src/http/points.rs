//! Points leaderboard and live points HTTP operations (Lighter on Robinhood Chain).

#[cfg(feature = "serde")]
use std::format;

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::rest::points::{Leaderboard, LivePointsTotal};
use lightercurl_types::{Utf8Bytes, enums::PointsLeaderboardType, ids::AccountIndex};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `GET /api/v1/leaderboard` — Fetches the points leaderboard (Lighter on Robinhood Chain).
///
/// Public read: attach a token via [`HttpOperation::authenticated`](crate::http::HttpOperation::authenticated)
/// when querying with authenticated rate limits or personalized context.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetLeaderboard {
  /// Leaderboard category (`weekly`, `all`, or `competition`).
  leaderboard_type: PointsLeaderboardType,
  /// Optional Ethereum L1 wallet address filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(by = copy),
    with(const, attrs(inline))
  )]
  l1_address: Option<Address>,
  /// Optional competition identifier (used when `leaderboard_type` is
  /// [`PointsLeaderboardType::Competition`]).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  competition_id: Option<Utf8Bytes>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLeaderboard {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = Leaderboard;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if let Some(comp_id) = self.competition_id.as_ref()
      && comp_id.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "competition_id must not be empty when Some",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/leaderboard");
    qb.push_str("type", self.leaderboard_type.as_str());
    if let Some(addr) = self.l1_address {
      let hex = format!("{addr:#x}");
      qb.push_str("l1_address", hex.as_str());
    }
    qb.push_opt_str(
      "competition_id",
      self.competition_id.as_ref().map(Utf8Bytes::as_str),
    );
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/livePoints/total` — Fetches the live points total for an account (Lighter on
/// Robinhood Chain, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetLivePointsTotal {
  /// Target account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetLivePointsTotal {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetLivePointsTotal")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLivePointsTotal {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = LivePointsTotal;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/livePoints/total");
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
      LivePointsTotal::code,
      LivePointsTotal::message,
    )
  }
}
