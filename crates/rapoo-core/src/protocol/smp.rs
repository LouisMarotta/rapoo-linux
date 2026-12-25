//! Chunked SMP/uart transport used for CBOR firmware traffic.
//!
//! The bundle contains two framing markers, `[0x06, 0x09]` and `[0x04, 0x14]`,
//! followed by a base64 payload and a newline. The decoded payload is:
//!
//! ```text
//! [len_hi, len_lo, body..., crc_hi, crc_lo]
//! ```
//!
//! where `len` counts the body plus the two CRC bytes and the checksum is
//! CRC-16/XMODEM (poly `0x1021`, init `0x0000`, no reflection). The encoded
//! wire bytes are then split into 30-byte chunks and sent through output
//! report `0x09`; each report carries `[chunk_len + 1, sequence, chunk...]`.
//! Sequence and chunking details are documented in `docs/protocol.md`; this
//! module implements the pure codec.

use base64::Engine as _;

use crate::error::{Error, Result};
use crate::protocol::legacy::SMP_OUTPUT_REPORT_ID;

/// Primary framing marker.
pub const PREFIX_MAIN: [u8; 2] = [0x06, 0x09];
/// Secondary framing marker observed on the same channel.
pub const PREFIX_ALT: [u8; 2] = [0x04, 0x14];
/// Maximum wire bytes per output report chunk.
pub const CHUNK_SIZE: usize = 30;

/// CRC-16/XMODEM (poly `0x1021`, init 0, no reflection, xorout 0).
pub fn crc16_xmodem(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in data {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Encode the length/CRC envelope for an SMP payload.
pub fn encode_payload(payload: &[u8]) -> Result<Vec<u8>> {
    let length = payload
        .len()
        .checked_add(2)
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| Error::InvalidInput("SMP payload exceeds 65533 bytes".to_owned()))?;
    let crc = crc16_xmodem(payload);
    let mut out = Vec::with_capacity(payload.len() + 4);
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&crc.to_be_bytes());
    Ok(out)
}

/// Encode a complete SMP wire frame for the given marker.
///
/// The result begins with the two-byte marker, continues with base64 of the
/// length/CRC envelope and ends with `\n`.
pub fn encode_wire(prefix: [u8; 2], payload: &[u8]) -> Result<Vec<u8>> {
    let envelope = encode_payload(payload)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(envelope);
    let mut wire = Vec::with_capacity(prefix.len() + encoded.len() + 1);
    wire.extend_from_slice(&prefix);
    wire.extend_from_slice(encoded.as_bytes());
    wire.push(b'\n');
    Ok(wire)
}

/// Decode one wire frame (prefix through newline) into the original payload.
pub fn decode_wire(frame: &[u8]) -> Result<Vec<u8>> {
    let (prefix, rest) = frame.split_at_checked(2).ok_or_else(|| {
        Error::Protocol("SMP frame is shorter than its two-byte marker".to_owned())
    })?;
    if prefix != PREFIX_MAIN && prefix != PREFIX_ALT {
        return Err(Error::Protocol(format!(
            "unknown SMP marker: {:02x?}",
            prefix
        )));
    }
    let text = rest.strip_suffix(b"\n").unwrap_or(rest);
    let envelope = base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|error| Error::Protocol(format!("invalid base64 in SMP frame: {error}")))?;
    decode_payload(&envelope)
}

/// Decode the length/CRC envelope back into the payload.
pub fn decode_payload(envelope: &[u8]) -> Result<Vec<u8>> {
    if envelope.len() < 4 {
        return Err(Error::Protocol(
            "SMP envelope is shorter than 4 bytes".to_owned(),
        ));
    }
    let length = usize::from(u16::from_be_bytes([envelope[0], envelope[1]]));
    if length < 2 || length + 2 != envelope.len() {
        return Err(Error::Protocol(format!(
            "SMP length field {length} does not match envelope size {}",
            envelope.len()
        )));
    }
    let body = &envelope[2..envelope.len() - 2];
    let expected = u16::from_be_bytes([envelope[envelope.len() - 2], envelope[envelope.len() - 1]]);
    let actual = crc16_xmodem(body);
    if expected != actual {
        return Err(Error::Protocol(format!(
            "SMP CRC mismatch: frame says 0x{expected:04x}, computed 0x{actual:04x}"
        )));
    }
    Ok(body.to_vec())
}

/// Split wire bytes into output-report data payloads (without report ID).
///
/// Each chunk is prefixed with `chunk_len + 1` and a rolling sequence byte.
/// The returned payloads are meant to be sent on report [`SMP_OUTPUT_REPORT_ID`].
pub fn chunk_for_output_reports(wire: &[u8], start_sequence: u8) -> Vec<Vec<u8>> {
    wire.chunks(CHUNK_SIZE)
        .enumerate()
        .map(|(offset, chunk)| {
            let mut payload = Vec::with_capacity(chunk.len() + 2);
            payload.push(u8::try_from(chunk.len() + 1).unwrap_or(u8::MAX));
            payload.push(start_sequence.wrapping_add(u8::try_from(offset).unwrap_or(u8::MAX)));
            payload.extend_from_slice(chunk);
            payload
        })
        .collect()
}

/// Extract every SMP frame from a stream (e.g. captured input reports).
pub fn extract_frames(stream: &[u8]) -> Vec<Vec<u8>> {
    let mut frames = Vec::new();
    let mut cursor = 0;
    while cursor + 2 <= stream.len() {
        let marker = [stream[cursor], stream[cursor + 1]];
        if marker == PREFIX_MAIN || marker == PREFIX_ALT {
            if let Some(relative_end) = stream[cursor + 2..].iter().position(|&b| b == b'\n') {
                let end = cursor + 2 + relative_end + 1;
                frames.push(stream[cursor..end].to_vec());
                cursor = end;
                continue;
            }
            break;
        }
        cursor += 1;
    }
    frames
}

/// Report ID used for the chunked channel.
pub const fn output_report_id() -> u8 {
    SMP_OUTPUT_REPORT_ID
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_reference_vector() {
        assert_eq!(crc16_xmodem(b"123456789"), 0x31C3);
    }

    #[test]
    fn wire_round_trip() {
        let payload = b"hello smp";
        let wire = encode_wire(PREFIX_MAIN, payload).expect("wire");
        assert!(wire.starts_with(&PREFIX_MAIN));
        assert!(wire.ends_with(b"\n"));
        let frames = extract_frames(&wire);
        assert_eq!(frames.len(), 1);
        let decoded = decode_wire(&frames[0]).expect("decode");
        assert_eq!(decoded, payload);
    }

    #[test]
    fn corrupt_crc_is_rejected() {
        let mut wire = encode_wire(PREFIX_MAIN, b"payload").expect("wire");
        let pos = wire.len() - 3;
        wire[pos] = if wire[pos] == b'A' { b'B' } else { b'A' };
        assert!(decode_wire(&wire).is_err());
    }

    #[test]
    fn chunks_are_thirty_bytes_with_header() {
        let wire = vec![0u8; 75];
        let chunks = chunk_for_output_reports(&wire, 7);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0][0], (30 + 1) as u8);
        assert_eq!(chunks[0][1], 7);
        assert_eq!(chunks[1][1], 8);
        assert_eq!(chunks[2][0], (15 + 1) as u8);
        assert_eq!(chunks[2].len(), 17);
    }
}
