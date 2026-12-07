use std::{string::String, vec::Vec};

use derive_more::{IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use super::Subscription;
use crate::{enums::TxType, ids::MarketId};

/// Payload of a client `"subscribe"` WebSocket frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubscribeRequest {
  channel: String,
  auth: Option<String>,
  market_ids: Option<Vec<MarketId>>,
  partial: Option<bool>,
}

impl SubscribeRequest {
  /// Creates a subscribe request from a typed [`Subscription`].
  #[inline]
  pub fn from_subscription(subscription: &Subscription) -> Self {
    Self {
      channel: subscription.channel_name(),
      auth: None,
      market_ids: None,
      partial: None,
    }
  }

  /// Creates a subscribe request from a raw slash-delimited channel string.
  #[inline]
  pub fn new(channel: impl Into<String>) -> Self {
    Self {
      channel: channel.into(),
      auth: None,
      market_ids: None,
      partial: None,
    }
  }

  /// Attaches an authentication token for private channels.
  #[must_use]
  #[inline]
  pub fn with_auth(mut self, auth: impl Into<String>) -> Self {
    self.auth = Some(auth.into());
    self
  }

  /// Attaches an explicit market ID list (up to 500 markets for bare `market_stats` / `spot_market_stats`).
  #[must_use]
  #[inline]
  pub fn with_market_ids(mut self, market_ids: Vec<MarketId>) -> Self {
    self.market_ids = Some(market_ids);
    self
  }

  /// Enables or disables partial diff updates (`market_stats/all` or multi-market `market_stats`).
  #[must_use]
  #[inline]
  pub const fn with_partial(mut self, partial: bool) -> Self {
    self.partial = Some(partial);
    self
  }

  /// Returns the target channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the optional authentication token.
  #[inline]
  pub fn auth(&self) -> Option<&str> {
    self.auth.as_deref()
  }

  /// Returns the optional explicit market IDs list.
  #[inline]
  pub fn market_ids(&self) -> Option<&[MarketId]> {
    self.market_ids.as_deref()
  }

  /// Returns the optional partial-updates flag.
  #[inline]
  pub const fn partial(&self) -> Option<bool> {
    self.partial
  }
}

/// Payload of a client `"unsubscribe"` WebSocket frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnsubscribeRequest {
  channel: String,
  market_ids: Option<Vec<MarketId>>,
}

impl UnsubscribeRequest {
  /// Creates an unsubscribe request from a typed [`Subscription`].
  #[inline]
  pub fn from_subscription(subscription: &Subscription) -> Self {
    Self {
      channel: subscription.channel_name(),
      market_ids: None,
    }
  }

  /// Creates an unsubscribe request from a raw slash-delimited channel string.
  #[inline]
  pub fn new(channel: impl Into<String>) -> Self {
    Self {
      channel: channel.into(),
      market_ids: None,
    }
  }

  /// Removes only the specified markets from a multi-market `market_stats` subscription.
  #[must_use]
  #[inline]
  pub fn with_market_ids(mut self, market_ids: Vec<MarketId>) -> Self {
    self.market_ids = Some(market_ids);
    self
  }

  /// Returns the target channel name.
  #[inline]
  pub fn channel(&self) -> &str {
    self.channel.as_str()
  }

  /// Returns the optional market IDs subset to remove.
  #[inline]
  pub fn market_ids(&self) -> Option<&[MarketId]> {
    self.market_ids.as_deref()
  }
}

/// Payload of an in-band connection `"auth"` frame (`{"type":"auth","auth":"..."}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AuthRequest {
  auth: String,
}

impl AuthRequest {
  /// Creates a new connection-level authentication frame.
  #[inline]
  pub fn new(auth: impl Into<String>) -> Self {
    Self { auth: auth.into() }
  }

  /// Returns the authentication token.
  #[inline]
  pub fn auth(&self) -> &str {
    self.auth.as_str()
  }
}

/// Payload of `"type": "jsonapi/sendtx"` WebSocket transaction submission.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSendTxData {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<SmolStr>,
  tx_type: TxType,
  tx_info: String,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_protection: Option<bool>,
}

impl WsSendTxData {
  /// Creates a WebSocket `sendtx` payload.
  #[inline]
  pub fn new(tx_type: TxType, tx_info: impl Into<String>) -> Self {
    Self {
      id: None,
      tx_type,
      tx_info: tx_info.into(),
      price_protection: None,
    }
  }

  /// Attaches an optional client correlation ID echoed in the response.
  #[must_use]
  #[inline]
  pub fn with_id(mut self, id: impl Into<SmolStr>) -> Self {
    self.id = Some(id.into());
    self
  }

  /// Configures optional `price_protection`.
  #[must_use]
  #[inline]
  pub const fn with_price_protection(mut self, enabled: bool) -> Self {
    self.price_protection = Some(enabled);
    self
  }

  /// Returns the optional client correlation ID.
  #[inline]
  pub fn id(&self) -> Option<&str> {
    self.id.as_deref()
  }

  /// Returns the transaction type.
  #[inline]
  pub const fn tx_type(&self) -> TxType {
    self.tx_type
  }

  /// Returns the JSON-encoded signed transaction payload.
  #[inline]
  pub fn tx_info(&self) -> &str {
    self.tx_info.as_str()
  }

  /// Returns the optional price-protection flag.
  #[inline]
  pub const fn price_protection(&self) -> Option<bool> {
    self.price_protection
  }
}

/// Payload of `"type": "jsonapi/sendtxbatch"` WebSocket batch submission (up to 50 txs).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSendTxBatchData {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<SmolStr>,
  tx_types: String,
  tx_infos: String,
}

impl WsSendTxBatchData {
  /// Creates a WebSocket `sendtxbatch` payload from JSON-encoded `tx_types` and `tx_infos` arrays.
  #[inline]
  pub fn new(tx_types: impl Into<String>, tx_infos: impl Into<String>) -> Self {
    Self {
      id: None,
      tx_types: tx_types.into(),
      tx_infos: tx_infos.into(),
    }
  }

  /// Attaches an optional client correlation ID echoed in the response.
  #[must_use]
  #[inline]
  pub fn with_id(mut self, id: impl Into<SmolStr>) -> Self {
    self.id = Some(id.into());
    self
  }

  /// Returns the optional client correlation ID.
  #[inline]
  pub fn id(&self) -> Option<&str> {
    self.id.as_deref()
  }

  /// Returns the JSON-encoded transaction types array string.
  #[inline]
  pub fn tx_types(&self) -> &str {
    self.tx_types.as_str()
  }

  /// Returns the JSON-encoded transaction infos array string.
  #[inline]
  pub fn tx_infos(&self) -> &str {
    self.tx_infos.as_str()
  }
}

/// Outbound client-to-server Lighter WebSocket JSON frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsRequest {
  /// Subscribe to a public or private channel (`"type": "subscribe"`).
  Subscribe(SubscribeRequest),
  /// Unsubscribe from a channel (`"type": "unsubscribe"`).
  Unsubscribe(UnsubscribeRequest),
  /// Authenticate an open connection (`"type": "auth"`).
  Auth(AuthRequest),
  /// Application-level ping (`{"type":"ping"}`).
  Ping,
  /// Application-level pong reply (`{"type":"pong"}`).
  Pong,
  /// Submit a single signed L2 transaction (`"type": "jsonapi/sendtx"`).
  SendTx(WsSendTxData),
  /// Submit a batch of up to 50 signed L2 transactions (`"type": "jsonapi/sendtxbatch"`).
  SendTxBatch(WsSendTxBatchData),
}

#[cfg(feature = "serde")]
mod serde_impls {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  use super::*;

  #[derive(Serialize)]
  #[serde(tag = "type")]
  enum WsRequestWireRef<'a> {
    #[serde(rename = "subscribe")]
    Subscribe {
      channel: &'a str,
      #[serde(skip_serializing_if = "Option::is_none")]
      auth: Option<&'a str>,
      #[serde(skip_serializing_if = "Option::is_none")]
      market_ids: Option<&'a [MarketId]>,
      #[serde(skip_serializing_if = "Option::is_none")]
      partial: Option<bool>,
    },
    #[serde(rename = "unsubscribe")]
    Unsubscribe {
      channel: &'a str,
      #[serde(skip_serializing_if = "Option::is_none")]
      market_ids: Option<&'a [MarketId]>,
    },
    #[serde(rename = "auth")]
    Auth { auth: &'a str },
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "jsonapi/sendtx")]
    SendTx { data: &'a WsSendTxData },
    #[serde(rename = "jsonapi/sendtxbatch")]
    SendTxBatch { data: &'a WsSendTxBatchData },
  }

  #[derive(Deserialize)]
  #[serde(tag = "type")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  enum WsRequestWire {
    #[serde(rename = "subscribe")]
    Subscribe {
      channel: String,
      #[serde(default)]
      auth: Option<String>,
      #[serde(default)]
      market_ids: Option<Vec<MarketId>>,
      #[serde(default)]
      partial: Option<bool>,
    },
    #[serde(rename = "unsubscribe")]
    Unsubscribe {
      channel: String,
      #[serde(default)]
      market_ids: Option<Vec<MarketId>>,
    },
    #[serde(rename = "auth")]
    Auth { auth: String },
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "jsonapi/sendtx")]
    SendTx { data: WsSendTxData },
    #[serde(rename = "jsonapi/sendtxbatch")]
    SendTxBatch { data: WsSendTxBatchData },
  }

  impl Serialize for WsRequest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let wire = match self {
        Self::Subscribe(req) => WsRequestWireRef::Subscribe {
          channel: req.channel.as_str(),
          auth: req.auth.as_deref(),
          market_ids: req.market_ids.as_deref(),
          partial: req.partial,
        },
        Self::Unsubscribe(req) => WsRequestWireRef::Unsubscribe {
          channel: req.channel.as_str(),
          market_ids: req.market_ids.as_deref(),
        },
        Self::Auth(req) => WsRequestWireRef::Auth {
          auth: req.auth.as_str(),
        },
        Self::Ping => WsRequestWireRef::Ping,
        Self::Pong => WsRequestWireRef::Pong,
        Self::SendTx(data) => WsRequestWireRef::SendTx { data },
        Self::SendTxBatch(data) => WsRequestWireRef::SendTxBatch { data },
      };
      wire.serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for WsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let wire = WsRequestWire::deserialize(deserializer)?;
      Ok(match wire {
        WsRequestWire::Subscribe {
          channel,
          auth,
          market_ids,
          partial,
        } => Self::Subscribe(SubscribeRequest {
          channel,
          auth,
          market_ids,
          partial,
        }),
        WsRequestWire::Unsubscribe {
          channel,
          market_ids,
        } => Self::Unsubscribe(UnsubscribeRequest {
          channel,
          market_ids,
        }),
        WsRequestWire::Auth { auth } => Self::Auth(AuthRequest { auth }),
        WsRequestWire::Ping => Self::Ping,
        WsRequestWire::Pong => Self::Pong,
        WsRequestWire::SendTx { data } => Self::SendTx(data),
        WsRequestWire::SendTxBatch { data } => Self::SendTxBatch(data),
      })
    }
  }
}
