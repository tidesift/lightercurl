//! Internal serde helpers for Lighter wire quirks.

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
pub(crate) mod serde_helpers {
  use core::fmt;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as DeError, Visitor},
  };

  use crate::{Decimal, Utf8Bytes};

  /// Deserializes an optional string, accepting JSON `null` as an empty [`Utf8Bytes`].
  ///
  /// Go serializes a `nil` `[]byte` (such as `Sig` on unsigned or server-stripped L2 transactions)
  /// as JSON `null`.
  pub(crate) fn null_as_empty_utf8_bytes<'de, D>(deserializer: D) -> Result<Utf8Bytes, D::Error>
  where
    D: Deserializer<'de>,
  {
    Ok(Option::<Utf8Bytes>::deserialize(deserializer)?.unwrap_or_default())
  }

  /// Serializes and deserializes a fixed-size `[u8; N]` array as a JSON array of `N` integers
  /// (`0..=255`), matching Go's `encoding/json` representation for `[N]byte` (such as `[33]byte`
  /// and `[40]byte`, where `N > 32` exceeds `serde`'s built-in array impls).
  pub(crate) mod byte_array {
    use core::fmt;
    use serde::{
      Deserializer, Serializer,
      de::{Error as DeError, SeqAccess, Visitor},
      ser::SerializeTuple,
    };

    pub(crate) fn serialize<S, const N: usize>(
      bytes: &[u8; N],
      serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut tup = serializer.serialize_tuple(N)?;
      for byte in bytes {
        tup.serialize_element(byte)?;
      }
      tup.end()
    }

    pub(crate) fn deserialize<'de, D, const N: usize>(deserializer: D) -> Result<[u8; N], D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ByteArrayVisitor<const N: usize>;

      impl<'de, const N: usize> Visitor<'de> for ByteArrayVisitor<N> {
        type Value = [u8; N];

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          write!(formatter, "an array of {N} bytes")
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
          A: SeqAccess<'de>,
        {
          let mut out = [0_u8; N];
          for (idx, slot) in out.iter_mut().enumerate() {
            *slot = seq
              .next_element()?
              .ok_or_else(|| A::Error::invalid_length(idx, &self))?;
          }
          Ok(out)
        }
      }

      deserializer.deserialize_tuple(N, ByteArrayVisitor::<N>)
    }
  }

  /// Deserializes a `Vec<T>`, accepting JSON `null` (from Go `nil` slices) as an empty vector.
  pub(crate) fn null_as_empty_vec<'de, D, T>(deserializer: D) -> Result<std::vec::Vec<T>, D::Error>
  where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
  {
    Ok(Option::<std::vec::Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
  }

  /// Deserializes a `Vec<Vec<T>>`, accepting JSON `null` (from Go `nil` slices) for both the
  /// outer slice and any inner slice as empty vectors.
  pub(crate) fn null_as_empty_vec_of_vecs<'de, D, T>(
    deserializer: D,
  ) -> Result<std::vec::Vec<std::vec::Vec<T>>, D::Error>
  where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
  {
    let Some(raw) = Option::<std::vec::Vec<Option<std::vec::Vec<T>>>>::deserialize(deserializer)?
    else {
      return Ok(std::vec::Vec::new());
    };
    Ok(raw.into_iter().map(Option::unwrap_or_default).collect())
  }

  /// Deserializes a `BTreeMap<K, V>`, accepting JSON `null` (from Go `nil` maps) as an empty map.
  pub(crate) fn null_as_empty_btree_map<'de, D, K, V>(
    deserializer: D,
  ) -> Result<std::collections::BTreeMap<K, V>, D::Error>
  where
    D: Deserializer<'de>,
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
  {
    Ok(Option::<std::collections::BTreeMap<K, V>>::deserialize(deserializer)?.unwrap_or_default())
  }

  /// Deserializes a `BTreeMap<K, Vec<V>>`, accepting JSON `null` (from Go `nil` maps) as an empty
  /// map and JSON `null` entry values (from Go `nil` slices) as empty vectors.
  pub(crate) fn null_as_empty_btree_map_of_vecs<'de, D, K, V>(
    deserializer: D,
  ) -> Result<std::collections::BTreeMap<K, std::vec::Vec<V>>, D::Error>
  where
    D: Deserializer<'de>,
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
  {
    let Some(raw) =
      Option::<std::collections::BTreeMap<K, Option<std::vec::Vec<V>>>>::deserialize(deserializer)?
    else {
      return Ok(std::collections::BTreeMap::new());
    };
    Ok(
      raw
        .into_iter()
        .map(|(k, v)| (k, v.unwrap_or_default()))
        .collect(),
    )
  }

  /// Serializes `Option<Decimal>` as a string (`""` when `None`) and deserializes `""` or `null`
  /// as `None`.
  ///
  /// Live mainnet `/api/v1/accountsByL1Address` returns `"available_balance": ""` on sub-account
  /// summary records.
  pub(crate) mod empty_str_decimal {
    use super::*;

    pub(crate) fn serialize<S>(value: &Option<Decimal>, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match value {
        Some(dec) => dec.serialize(serializer),
        None => serializer.serialize_str(""),
      }
    }

    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Option<Decimal>, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct OptDecVisitor;

      impl<'de> Visitor<'de> for OptDecVisitor {
        type Value = Option<Decimal>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a decimal string, empty string, or null")
        }

        fn visit_none<E>(self) -> Result<Self::Value, E> {
          Ok(None)
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E> {
          Ok(None)
        }

        fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
          D: Deserializer<'de>,
        {
          deserializer.deserialize_str(Self)
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: DeError,
        {
          if value.is_empty() {
            Ok(None)
          } else {
            value.parse::<Decimal>().map(Some).map_err(E::custom)
          }
        }
      }

      deserializer.deserialize_option(OptDecVisitor)
    }
  }

  /// Serializes `Option<Address>` as a hex string (`""` when `None`) and deserializes `""` or
  /// `null` as `None`.
  ///
  /// Live mainnet `/api/v1/guild/duel` and `/api/v1/guild/duel/list?status=open` emit
  /// `"leader_l1": ""` on the unaccepted `challenged` side of an open challenge.
  pub(crate) mod empty_str_address {
    use alloy_primitives::Address;

    use super::*;

    pub(crate) fn serialize<S>(value: &Option<Address>, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match value {
        Some(addr) => addr.serialize(serializer),
        None => serializer.serialize_str(""),
      }
    }

    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Option<Address>, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct OptAddrVisitor;

      impl<'de> Visitor<'de> for OptAddrVisitor {
        type Value = Option<Address>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an Ethereum L1 address string, empty string, or null")
        }

        fn visit_none<E>(self) -> Result<Self::Value, E> {
          Ok(None)
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E> {
          Ok(None)
        }

        fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
          D: Deserializer<'de>,
        {
          deserializer.deserialize_str(Self)
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: DeError,
        {
          if value.is_empty() {
            Ok(None)
          } else {
            value.parse::<Address>().map(Some).map_err(E::custom)
          }
        }
      }

      deserializer.deserialize_option(OptAddrVisitor)
    }
  }

  /// Serializes and deserializes an `i64` encoded as a base-10 JSON string (e.g. `"1737098461100"`
  /// in `OrderBook.created_at`).
  pub(crate) mod str_i64 {
    use super::*;

    pub(crate) fn serialize<S>(value: &i64, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut buf = itoa::Buffer::new();
      serializer.serialize_str(buf.format(*value))
    }

    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<i64, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct StrI64Visitor;

      impl Visitor<'_> for StrI64Visitor {
        type Value = i64;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a base-10 integer string")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: DeError,
        {
          value.parse::<i64>().map_err(E::custom)
        }

        fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
          Ok(value)
        }

        fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
        where
          E: DeError,
        {
          i64::try_from(value).map_err(E::custom)
        }
      }

      deserializer.deserialize_any(StrI64Visitor)
    }
  }

  /// Serializes a JSON-object string (`WsSendTxData::tx_info`) as a nested JSON object on the
  /// wire and deserializes a JSON object back into a compact JSON string.
  ///
  /// Lighter's REST `POST /api/v1/sendTx` accepts `tx_info` as a form-encoded string, whereas
  /// WebSocket `"type": "jsonapi/sendtx"` requires `data.tx_info` to be a JSON object.
  pub(crate) mod json_object_str {
    use core::fmt::{self, Write as _};
    use std::{string::String, vec::Vec};

    use serde::{
      Deserializer, Serialize, Serializer,
      de::{DeserializeSeed, Error as DeError, MapAccess, SeqAccess, Visitor},
      ser::{Error as SerError, SerializeMap, SerializeSeq},
    };

    const MAX_JSON_DEPTH: usize = 64;

    enum JsonValue {
      Null,
      Bool(bool),
      PosInt(u64),
      NegInt(i64),
      Float(f64),
      String(String),
      Array(Vec<JsonValue>),
      Object(Vec<(String, JsonValue)>),
    }

    impl Serialize for JsonValue {
      fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
      where
        S: Serializer,
      {
        match self {
          Self::Null => serializer.serialize_unit(),
          Self::Bool(v) => serializer.serialize_bool(*v),
          Self::PosInt(v) => serializer.serialize_u64(*v),
          Self::NegInt(v) => serializer.serialize_i64(*v),
          Self::Float(v) => serializer.serialize_f64(*v),
          Self::String(v) => serializer.serialize_str(v.as_str()),
          Self::Array(items) => {
            let mut seq = serializer.serialize_seq(Some(items.len()))?;
            for item in items {
              seq.serialize_element(item)?;
            }
            seq.end()
          }
          Self::Object(entries) => {
            let mut map = serializer.serialize_map(Some(entries.len()))?;
            for (k, v) in entries {
              map.serialize_entry(k.as_str(), v)?;
            }
            map.end()
          }
        }
      }
    }

    struct JsonValueSeed(usize);

    impl<'de> DeserializeSeed<'de> for JsonValueSeed {
      type Value = JsonValue;

      fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
      where
        D: Deserializer<'de>,
      {
        if self.0 > MAX_JSON_DEPTH {
          return Err(D::Error::custom(
            "JSON object exceeds maximum nesting depth",
          ));
        }
        deserializer.deserialize_any(JsonValueVisitor(self.0))
      }
    }

    struct JsonValueVisitor(usize);

    impl<'de> Visitor<'de> for JsonValueVisitor {
      type Value = JsonValue;

      fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value")
      }

      fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> {
        Ok(JsonValue::Bool(v))
      }

      fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
        match u64::try_from(v) {
          Ok(u) => Ok(JsonValue::PosInt(u)),
          Err(_) => Ok(JsonValue::NegInt(v)),
        }
      }

      fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
        Ok(JsonValue::PosInt(v))
      }

      fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
      where
        E: DeError,
      {
        if v.is_finite() {
          Ok(JsonValue::Float(v))
        } else {
          Err(E::custom("non-finite floating-point number in JSON"))
        }
      }

      fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(JsonValue::String(String::from(v)))
      }

      fn visit_string<E>(self, v: String) -> Result<Self::Value, E> {
        Ok(JsonValue::String(v))
      }

      fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(JsonValue::Null)
      }

      fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(JsonValue::Null)
      }

      fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
      where
        A: SeqAccess<'de>,
      {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(JsonValueSeed(self.0 + 1))? {
          items.push(item);
        }
        Ok(JsonValue::Array(items))
      }

      fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
      where
        A: MapAccess<'de>,
      {
        let mut entries = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
          let val = map.next_value_seed(JsonValueSeed(self.0 + 1))?;
          entries.push((key, val));
        }
        Ok(JsonValue::Object(entries))
      }
    }

    struct Parser<'a> {
      src: &'a str,
      bytes: &'a [u8],
      pos: usize,
    }

    impl<'a> Parser<'a> {
      fn new(src: &'a str) -> Self {
        Self {
          src,
          bytes: src.as_bytes(),
          pos: 0,
        }
      }

      fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
          if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
          } else {
            break;
          }
        }
      }

      fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
      }

      fn next_byte(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
      }

      fn parse_root_object(&mut self) -> Result<JsonValue, &'static str> {
        self.skip_ws();
        if self.peek() != Some(b'{') {
          return Err("ws tx_info must be a valid JSON object");
        }
        let obj = self.parse_object(0)?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
          return Err("trailing characters after JSON object in ws tx_info");
        }
        Ok(obj)
      }

      fn parse_value(&mut self, depth: usize) -> Result<JsonValue, &'static str> {
        if depth > MAX_JSON_DEPTH {
          return Err("ws tx_info JSON exceeds maximum nesting depth");
        }
        self.skip_ws();
        match self.peek() {
          Some(b'{') => self.parse_object(depth + 1),
          Some(b'[') => self.parse_array(depth + 1),
          Some(b'"') => self.parse_string().map(JsonValue::String),
          Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
          Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
          Some(b'n') => self.parse_literal(b"null", JsonValue::Null),
          Some(b'-' | b'0'..=b'9') => self.parse_number(),
          _ => Err("invalid JSON value in ws tx_info"),
        }
      }

      fn parse_literal(
        &mut self,
        expected: &[u8],
        value: JsonValue,
      ) -> Result<JsonValue, &'static str> {
        if self.bytes[self.pos..].starts_with(expected) {
          self.pos += expected.len();
          Ok(value)
        } else {
          Err("invalid JSON literal in ws tx_info")
        }
      }

      fn parse_object(&mut self, depth: usize) -> Result<JsonValue, &'static str> {
        if self.next_byte() != Some(b'{') {
          return Err("expected '{' in ws tx_info");
        }
        self.skip_ws();
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
          self.pos += 1;
          return Ok(JsonValue::Object(entries));
        }
        loop {
          self.skip_ws();
          let key = self.parse_string()?;
          self.skip_ws();
          if self.next_byte() != Some(b':') {
            return Err("expected ':' after object key in ws tx_info");
          }
          let val = self.parse_value(depth)?;
          entries.push((key, val));
          self.skip_ws();
          match self.next_byte() {
            Some(b',') => continue,
            Some(b'}') => return Ok(JsonValue::Object(entries)),
            _ => return Err("expected ',' or '}' in ws tx_info object"),
          }
        }
      }

      fn parse_array(&mut self, depth: usize) -> Result<JsonValue, &'static str> {
        if self.next_byte() != Some(b'[') {
          return Err("expected '[' in ws tx_info");
        }
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
          self.pos += 1;
          return Ok(JsonValue::Array(items));
        }
        loop {
          let val = self.parse_value(depth)?;
          items.push(val);
          self.skip_ws();
          match self.next_byte() {
            Some(b',') => continue,
            Some(b']') => return Ok(JsonValue::Array(items)),
            _ => return Err("expected ',' or ']' in ws tx_info array"),
          }
        }
      }

      fn parse_hex4(&mut self) -> Result<u16, &'static str> {
        let end = self
          .pos
          .checked_add(4)
          .ok_or("truncated \\uXXXX escape in ws tx_info")?;
        let slice = self
          .src
          .get(self.pos..end)
          .ok_or("truncated \\uXXXX escape in ws tx_info")?;
        let val =
          u16::from_str_radix(slice, 16).map_err(|_| "invalid \\uXXXX escape in ws tx_info")?;
        self.pos = end;
        Ok(val)
      }

      fn parse_string(&mut self) -> Result<String, &'static str> {
        if self.next_byte() != Some(b'"') {
          return Err("expected '\"' in ws tx_info");
        }
        let mut out = String::new();
        let mut chunk_start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
          match b {
            b'"' => {
              out.push_str(&self.src[chunk_start..self.pos]);
              self.pos += 1;
              return Ok(out);
            }
            b'\\' => {
              out.push_str(&self.src[chunk_start..self.pos]);
              self.pos += 1;
              let esc = self
                .next_byte()
                .ok_or("unterminated escape sequence in ws tx_info")?;
              match esc {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'b' => out.push('\u{0008}'),
                b'f' => out.push('\u{000C}'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                  let code = self.parse_hex4()?;
                  if (0xD800..=0xDBFF).contains(&code) {
                    if !self.bytes[self.pos..].starts_with(b"\\u") {
                      return Err("unpaired UTF-16 high surrogate in ws tx_info");
                    }
                    self.pos += 2;
                    let low = self.parse_hex4()?;
                    if !(0xDC00..=0xDFFF).contains(&low) {
                      return Err("invalid UTF-16 low surrogate in ws tx_info");
                    }
                    let cp =
                      0x10000 + ((u32::from(code) - 0xD800) << 10) + (u32::from(low) - 0xDC00);
                    let ch = char::from_u32(cp).ok_or("invalid Unicode scalar in ws tx_info")?;
                    out.push(ch);
                  } else if (0xDC00..=0xDFFF).contains(&code) {
                    return Err("unpaired UTF-16 low surrogate in ws tx_info");
                  } else {
                    let ch = char::from_u32(u32::from(code))
                      .ok_or("invalid Unicode scalar in ws tx_info")?;
                    out.push(ch);
                  }
                }
                _ => return Err("unknown JSON escape sequence in ws tx_info"),
              }
              chunk_start = self.pos;
            }
            0x00..=0x1F => return Err("unescaped control character in ws tx_info string"),
            _ => self.pos += 1,
          }
        }
        Err("unterminated JSON string in ws tx_info")
      }

      fn parse_number(&mut self) -> Result<JsonValue, &'static str> {
        let start = self.pos;
        let negative = if self.peek() == Some(b'-') {
          self.pos += 1;
          true
        } else {
          false
        };
        match self.peek() {
          Some(b'0') => self.pos += 1,
          Some(b'1'..=b'9') => {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
              self.pos += 1;
            }
          }
          _ => return Err("invalid JSON number in ws tx_info"),
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
          is_float = true;
          self.pos += 1;
          if !matches!(self.peek(), Some(b'0'..=b'9')) {
            return Err("invalid fractional number in ws tx_info");
          }
          while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
          }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
          is_float = true;
          self.pos += 1;
          if matches!(self.peek(), Some(b'+' | b'-')) {
            self.pos += 1;
          }
          if !matches!(self.peek(), Some(b'0'..=b'9')) {
            return Err("invalid exponent in ws tx_info number");
          }
          while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
          }
        }
        let raw = &self.src[start..self.pos];
        if !is_float {
          if negative {
            if let Ok(v) = raw.parse::<i64>() {
              return Ok(JsonValue::NegInt(v));
            }
          } else if let Ok(v) = raw.parse::<u64>() {
            return Ok(JsonValue::PosInt(v));
          }
        }
        let v = raw
          .parse::<f64>()
          .map_err(|_| "invalid floating-point number in ws tx_info")?;
        if v.is_finite() {
          Ok(JsonValue::Float(v))
        } else {
          Err("non-finite floating-point number in ws tx_info")
        }
      }
    }

    fn write_escaped_str(out: &mut String, s: &str) {
      out.push('"');
      for ch in s.chars() {
        match ch {
          '"' => out.push_str("\\\""),
          '\\' => out.push_str("\\\\"),
          '\u{0008}' => out.push_str("\\b"),
          '\u{000C}' => out.push_str("\\f"),
          '\n' => out.push_str("\\n"),
          '\r' => out.push_str("\\r"),
          '\t' => out.push_str("\\t"),
          c if (c as u32) < 0x20 => {
            let _ = write!(out, "\\u{:04x}", c as u32);
          }
          c => out.push(c),
        }
      }
      out.push('"');
    }

    fn write_json_value(out: &mut String, val: &JsonValue) {
      match val {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(true) => out.push_str("true"),
        JsonValue::Bool(false) => out.push_str("false"),
        JsonValue::PosInt(v) => {
          let mut buf = itoa::Buffer::new();
          out.push_str(buf.format(*v));
        }
        JsonValue::NegInt(v) => {
          let mut buf = itoa::Buffer::new();
          out.push_str(buf.format(*v));
        }
        JsonValue::Float(v) => {
          let _ = write!(out, "{v}");
        }
        JsonValue::String(s) => write_escaped_str(out, s.as_str()),
        JsonValue::Array(items) => {
          out.push('[');
          for (idx, item) in items.iter().enumerate() {
            if idx > 0 {
              out.push(',');
            }
            write_json_value(out, item);
          }
          out.push(']');
        }
        JsonValue::Object(entries) => {
          out.push('{');
          for (idx, (k, v)) in entries.iter().enumerate() {
            if idx > 0 {
              out.push(',');
            }
            write_escaped_str(out, k.as_str());
            out.push(':');
            write_json_value(out, v);
          }
          out.push('}');
        }
      }
    }

    pub(crate) fn serialize<S>(value: &str, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let parsed = Parser::new(value)
        .parse_root_object()
        .map_err(S::Error::custom)?;
      parsed.serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<String, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ObjectStrVisitor;

      impl<'de> Visitor<'de> for ObjectStrVisitor {
        type Value = String;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a JSON object for ws tx_info")
        }

        fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let obj = JsonValueVisitor(0).visit_map(map)?;
          let mut out = String::new();
          write_json_value(&mut out, &obj);
          Ok(out)
        }
      }

      deserializer.deserialize_map(ObjectStrVisitor)
    }
  }
}
