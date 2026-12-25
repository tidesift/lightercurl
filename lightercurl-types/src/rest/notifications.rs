use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Utf8Bytes,
  enums::{ErrorCode, NotificationKind},
  ids::AccountIndex,
};

/// Account notification record inside [`RespGetNotificationHistory`]
/// (`GET /api/v1/notification/history`).
///
/// Generic over `C` (the kind-dependent `content` JSON object) so callers can deserialize into a
/// typed struct or a raw JSON value without coupling `lightercurl-types` to a specific JSON DOM
/// library.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Notification<C> {
  /// Unique notification identifier.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// Notification creation timestamp.
  created_at: i64,
  /// Notification last-update timestamp.
  updated_at: i64,
  /// Notification category (`liquidation`, `deleverage`, `announcement`, `cash_flow`,
  /// `price_alert`).
  kind: NotificationKind,
  /// Target account index.
  account_index: AccountIndex,
  /// Kind-dependent notification payload object.
  #[view(get(by = ref))]
  content: C,
  /// Whether the notification has been acknowledged.
  ack: bool,
}

/// Paginated response envelope returned by `GET /api/v1/notification/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RespGetNotificationHistory<C> {
  /// The response status code.
  code: ErrorCode,
  /// The optional response message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Account notifications, newest first.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      bound(deserialize = "C: Deserialize<'de>"),
      deserialize_with = "crate::utils::serde_helpers::null_as_empty_vec"
    )
  )]
  notifications: Vec<Notification<C>>,
  /// Opaque pagination cursor for the next page, if more notifications exist.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}
