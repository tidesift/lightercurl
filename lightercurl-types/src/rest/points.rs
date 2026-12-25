use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Utf8Bytes, enums::ErrorCode};

/// Ranked entry inside [`Leaderboard`] (`GET /api/v1/leaderboard`, Lighter on Robinhood Chain).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LeaderboardEntry {
  /// Wallet L1 address (typically masked by the server, for example `"0xa4****..."`).
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  l1_address: Utf8Bytes,
  /// Accrued points score.
  #[cfg_attr(feature = "serde", serde(default))]
  points: f64,
  /// Leaderboard rank position.
  #[cfg_attr(feature = "serde", serde(default))]
  entry: i32,
  /// Entry identifier (wire key `entryId`).
  #[cfg_attr(feature = "serde", serde(rename = "entryId", default))]
  entry_id: i32,
  /// Optional entry metadata string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<Utf8Bytes>,
}

/// Bare points leaderboard payload returned by `GET /api/v1/leaderboard` (Lighter on Robinhood
/// Chain).
///
/// Successful responses return `{entries}` without a `code`/`message` envelope.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Leaderboard {
  /// Ranked points leaderboard entries.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  entries: Vec<LeaderboardEntry>,
}

/// Response envelope returned by `GET /api/v1/livePoints/total` (Lighter on Robinhood Chain).
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LivePointsTotal {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Current live points total for the account.
  #[cfg_attr(feature = "serde", serde(default))]
  total_live_points: f64,
}
