//! CBOR helpers for the SMP/JSON-style command channel.
//!
//! The official web bundle encodes command payloads with `cbor-x` (exported
//! as the functions called `Ii`/`I3` in the minified source). We use
//! `ciborium`, which produces standard CBOR and is deterministic for the
//! subset of maps/arrays used by the protocol.

use serde::{Serialize, de::DeserializeOwned};

use crate::error::{Error, Result};

/// Encode a value as CBOR.
pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out)
        .map_err(|error| Error::Protocol(format!("CBOR encode failed: {error}")))?;
    Ok(out)
}

/// Decode a CBOR value.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    ciborium::from_reader(bytes)
        .map_err(|error| Error::Protocol(format!("CBOR decode failed: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        op: String,
        value: u16,
    }

    #[test]
    fn round_trip() {
        let sample = Sample {
            op: "get".to_owned(),
            value: 400,
        };
        let bytes = encode(&sample).expect("encode");
        let decoded: Sample = decode(&bytes).expect("decode");
        assert_eq!(sample, decoded);
    }
}
