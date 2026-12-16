//! JSON text frame codecs for Lighter WebSocket requests and server messages.

use std::string::String;

use lightercurl_types::ws::{WsMessage, WsRequest};

use crate::error::{DecodeError, EncodeError};

/// Encodes an outbound Lighter [`WsRequest`] into a compact UTF-8 JSON text frame.
#[inline]
pub fn encode_ws_request(request: &WsRequest) -> Result<String, EncodeError> {
  serde_json::to_string(request).map_err(EncodeError::from)
}

/// Decodes a raw UTF-8 JSON byte slice from Lighter's `/stream` endpoint into a [`WsMessage`].
#[inline]
pub fn decode_ws_message(bytes: &[u8]) -> Result<WsMessage, DecodeError> {
  serde_json::from_slice(bytes).map_err(DecodeError::from)
}

/// Decodes a UTF-8 JSON text frame string from Lighter's `/stream` endpoint into a [`WsMessage`].
#[inline]
pub fn decode_ws_message_str(text: &str) -> Result<WsMessage, DecodeError> {
  serde_json::from_str(text).map_err(DecodeError::from)
}
