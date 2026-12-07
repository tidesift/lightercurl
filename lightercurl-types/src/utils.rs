//! Internal serde helpers for Lighter wire quirks.

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
pub(crate) mod serde_helpers {
  use core::fmt;
  use serde::{
    Deserializer, Serialize, Serializer,
    de::{Error as DeError, Visitor},
  };

  use crate::Decimal;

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
}
