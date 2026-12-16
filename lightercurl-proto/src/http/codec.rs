//! Pluggable JSON wire codecs and Lighter HTTP response decoders.

use std::vec::Vec;

use lightercurl_types::{Utf8Bytes, enums::ErrorCode, error::ApiError};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::error::{DecodeError, EncodeError};

/// Pluggable JSON wire codec used by [`HttpOperation`](super::HttpOperation) encoders and decoders.
pub trait JsonCodec {
  /// Encodes `value` into compact UTF-8 JSON bytes.
  fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, EncodeError>;

  /// Decodes UTF-8 JSON bytes from `body` into `T`.
  fn from_slice<T: DeserializeOwned>(body: &[u8]) -> Result<T, DecodeError>;
}

/// Default portable JSON codec backed by `serde_json` (`no_std + alloc` and `wasm32` compatible).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct SerdeJson;

impl JsonCodec for SerdeJson {
  #[inline]
  fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, EncodeError> {
    serde_json::to_vec(value).map_err(EncodeError::from)
  }

  #[inline]
  fn from_slice<T: DeserializeOwned>(body: &[u8]) -> Result<T, DecodeError> {
    serde_json::from_slice(body).map_err(DecodeError::from)
  }
}

/// Active default JSON codec for `lightercurl-proto`.
pub type DefaultJsonCodec = SerdeJson;

/// Encodes `value` into JSON bytes using the explicit [`JsonCodec`] `C`.
#[inline]
pub fn encode_json_with<T, C>(value: &T) -> Result<Vec<u8>, EncodeError>
where
  T: Serialize + ?Sized,
  C: JsonCodec,
{
  C::to_vec(value)
}

/// Encodes `value` into JSON bytes using [`DefaultJsonCodec`].
#[inline]
pub fn encode_json<T>(value: &T) -> Result<Vec<u8>, EncodeError>
where
  T: Serialize + ?Sized,
{
  DefaultJsonCodec::to_vec(value)
}

/// Decodes `body` JSON bytes into `T` using the explicit [`JsonCodec`] `C`.
#[inline]
pub fn decode_json_with<T, C>(body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
  C: JsonCodec,
{
  C::from_slice(body)
}

/// Decodes `body` JSON bytes into `T` using [`DefaultJsonCodec`].
#[inline]
pub fn decode_json<T>(body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
{
  DefaultJsonCodec::from_slice(body)
}

#[derive(Deserialize)]
struct RawApiError {
  code: ErrorCode,
  #[serde(default)]
  message: Option<Utf8Bytes>,
}

#[derive(Deserialize)]
struct RawExplorerError {
  error: Utf8Bytes,
}

fn try_decode_api_error<C: JsonCodec>(body: &[u8]) -> Option<ApiError> {
  let raw = C::from_slice::<RawApiError>(body).ok()?;
  if raw.code.is_ok() {
    return None;
  }
  Some(ApiError::new(raw.code, raw.message.unwrap_or_default()))
}

fn try_decode_explorer_error<C: JsonCodec>(body: &[u8]) -> Option<Utf8Bytes> {
  let raw = C::from_slice::<RawExplorerError>(body).ok()?;
  Some(raw.error)
}

/// Decodes a bare Lighter REST response (such as `/`, `/info`, `/api/v1/tx`) using codec `C`.
///
/// On non-2xx statuses, attempts to parse a structured Lighter `{code, message}` [`ApiError`]
/// before falling back to [`DecodeError::HttpStatus`].
pub fn decode_lighter_response_with<T, C>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
  C: JsonCodec,
{
  if !(200..=299).contains(&status) {
    if let Some(api_err) = try_decode_api_error::<C>(body) {
      return Err(DecodeError::Api(api_err));
    }
    return Err(DecodeError::http_status(status, body));
  }
  match C::from_slice::<T>(body) {
    Ok(value) => Ok(value),
    Err(json_err) => {
      if let Some(api_err) = try_decode_api_error::<C>(body) {
        return Err(DecodeError::Api(api_err));
      }
      Err(json_err)
    }
  }
}

/// Decodes a bare Lighter REST response using [`DefaultJsonCodec`].
#[inline]
pub fn decode_lighter_response<T>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
{
  decode_lighter_response_with::<T, DefaultJsonCodec>(status, body)
}

/// Decodes a Lighter enveloped REST response carrying `code: ErrorCode` and optional `message`
/// using codec `C`.
///
/// Rejects both HTTP errors and application-level `code != 200` responses as [`DecodeError::Api`].
pub fn decode_enveloped_response_with<T, C>(
  status: u16,
  body: &[u8],
  code_of: fn(&T) -> ErrorCode,
  message_of: fn(&T) -> Option<&str>,
) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
  C: JsonCodec,
{
  let value = decode_lighter_response_with::<T, C>(status, body)?;
  let code = code_of(&value);
  if !code.is_ok() {
    let msg = message_of(&value)
      .map(Utf8Bytes::copy_from_str)
      .unwrap_or_default();
    return Err(DecodeError::Api(ApiError::new(code, msg)));
  }
  Ok(value)
}

/// Decodes a Lighter enveloped REST response using [`DefaultJsonCodec`].
#[inline]
pub fn decode_enveloped_response<T>(
  status: u16,
  body: &[u8],
  code_of: fn(&T) -> ErrorCode,
  message_of: fn(&T) -> Option<&str>,
) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
{
  decode_enveloped_response_with::<T, DefaultJsonCodec>(status, body, code_of, message_of)
}

/// Decodes a Lighter Explorer API response using codec `C`.
///
/// Maps `{"error": "..."}` payloads into [`DecodeError::Explorer`] and other non-2xx statuses into
/// [`DecodeError::HttpStatus`].
pub fn decode_explorer_response_with<T, C>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
  C: JsonCodec,
{
  if !(200..=299).contains(&status) {
    if let Some(msg) = try_decode_explorer_error::<C>(body) {
      return Err(DecodeError::Explorer(msg));
    }
    return Err(DecodeError::http_status(status, body));
  }
  match C::from_slice::<T>(body) {
    Ok(value) => Ok(value),
    Err(json_err) => {
      if let Some(msg) = try_decode_explorer_error::<C>(body) {
        return Err(DecodeError::Explorer(msg));
      }
      Err(json_err)
    }
  }
}

/// Decodes a Lighter Explorer API response using [`DefaultJsonCodec`].
#[inline]
pub fn decode_explorer_response<T>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
{
  decode_explorer_response_with::<T, DefaultJsonCodec>(status, body)
}
