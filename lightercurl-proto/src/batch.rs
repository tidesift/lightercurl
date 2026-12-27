use std::vec::Vec;

use lightercurl_types::ids::MAX_BATCH_TX_COUNT;
use serde::de::IgnoredAny;

use crate::EncodeError;

pub(crate) fn validate_batch_arrays(tx_types: &str, tx_infos: &str) -> Result<(), EncodeError> {
  let types: Vec<IgnoredAny> = serde_json::from_str(tx_types)
    .map_err(|_| EncodeError::InvalidInput("tx_types must be a JSON array"))?;
  let infos: Vec<IgnoredAny> = serde_json::from_str(tx_infos)
    .map_err(|_| EncodeError::InvalidInput("tx_infos must be a JSON array"))?;
  if types.is_empty() || types.len() > MAX_BATCH_TX_COUNT || types.len() != infos.len() {
    return Err(EncodeError::InvalidInput(
      "transaction batch arrays must have equal lengths from 1 to 50",
    ));
  }
  Ok(())
}
