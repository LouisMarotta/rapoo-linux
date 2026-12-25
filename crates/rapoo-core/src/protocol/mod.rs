//! Pure protocol codecs derived from the AHUB 2.0 bundle.
//!
//! See `docs/protocol.md` for the annotated wire captures and open questions.
//! No code in this module performs I/O.

pub mod cbor;
pub mod legacy;
pub mod operations;
pub mod registers;
pub mod smp;

use crate::error::{Error, Result};

/// Format bytes as lowercase hex separated by spaces.
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (index, byte) in bytes.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Parse hex, allowing spaces, `0x` prefixes, commas and underscores.
pub fn parse_hex(input: &str) -> Result<Vec<u8>> {
    let cleaned: String = input
        .replace("0x", "")
        .chars()
        .filter(|ch| !ch.is_whitespace() && *ch != ',' && *ch != '_')
        .collect();
    if cleaned.is_empty() {
        return Err(Error::InvalidInput("empty hex string".to_owned()));
    }
    if !cleaned.len().is_multiple_of(2) {
        return Err(Error::InvalidInput(
            "hex string must contain an even number of digits".to_owned(),
        ));
    }
    let mut bytes = Vec::with_capacity(cleaned.len() / 2);
    for pair in cleaned.as_bytes().as_chunks::<2>().0 {
        let text = std::str::from_utf8(pair)
            .map_err(|_| Error::InvalidInput("hex contains non-ASCII characters".to_owned()))?;
        let byte = u8::from_str_radix(text, 16)
            .map_err(|_| Error::InvalidInput(format!("invalid hex byte: {text}")))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let bytes = parse_hex("0x06, 0xa4 0x04").expect("valid hex");
        assert_eq!(bytes, vec![0x06, 0xA4, 0x04]);
        assert_eq!(hex(&bytes), "06 a4 04");
    }
}
