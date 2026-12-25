//! Legacy register transport used by the `VT_nrf54L`, Telink and OHID drivers.
//!
//! Wire format on output report `0x06`:
//!
//! ```text
//! read : [link, 0xa4, len, addr0, addr1, addr2, addr3]
//! write: [link, 0xa5, len, addr0, addr1, addr2, addr3, data...]
//! ```
//!
//! `link` is `0xff` for wired and `0xa5` for a 2.4 GHz receiver. Replies are
//! fetched from feature report `0x08`: `0x01` means OK, `0x02` means busy and
//! the caller must poll again. Register data starts at offset 4.

use crate::error::{Error, Result};

/// Output report carrying register read/write frames.
pub const OUTPUT_REPORT_ID: u8 = 0x06;
/// Feature report used to read replies and acknowledgements.
pub const FEATURE_REPORT_ID: u8 = 0x08;
/// Input report carrying telemetry (battery, DPI, connection).
pub const INPUT_REPORT_ID: u8 = 0x07;
/// Output report used by the SMP/CBOR chunked channel.
pub const SMP_OUTPUT_REPORT_ID: u8 = 0x09;

/// Command byte: read register block.
pub const CMD_READ: u8 = 0xA4;
/// Command byte: write register block.
pub const CMD_WRITE: u8 = 0xA5;
/// Command byte: battery query (newer generation).
pub const CMD_BATTERY: u8 = 0xAA;

/// Acknowledgement value for a completed request.
pub const ACK_OK: u8 = 0x01;
/// Acknowledgement value while the device is still processing.
pub const ACK_BUSY: u8 = 0x02;

/// Link byte for a wired connection.
pub const LINK_WIRED: u8 = 0xFF;
/// Link byte for a 2.4 GHz receiver.
pub const LINK_WIRELESS: u8 = 0xA5;

/// Build a legacy read request with an explicit address byte slice.
///
/// The vendor bundle sends 2-byte addresses for direct registers (for example
/// `CONFIG_CURRENT` = `[0x0c, 0x01]`) and 4-byte addresses for profile
/// registers (for example `0x0880` = `[0x80, 0x08, 0x00, 0x00]`).
pub fn read_request_bytes(link: u8, address: &[u8], length: u8) -> Vec<u8> {
    let mut frame = Vec::with_capacity(3 + address.len());
    frame.extend_from_slice(&[link, CMD_READ, length]);
    frame.extend_from_slice(address);
    frame
}

/// Build a legacy read request with a 4-byte address (without the report ID).
pub fn read_request(link: u8, address: u32, length: u8) -> Vec<u8> {
    read_request_bytes(link, &address.to_le_bytes(), length)
}

/// Build a legacy write request (without the report ID).
///
/// Returns an error when the payload is longer than 255 bytes.
pub fn write_request(link: u8, address: u32, data: &[u8]) -> Result<Vec<u8>> {
    let length = u8::try_from(data.len()).map_err(|_| {
        Error::InvalidInput(format!(
            "write payload is {} bytes; the 8-bit length field allows at most 255",
            data.len()
        ))
    })?;
    let addr = address.to_le_bytes();
    let mut frame = Vec::with_capacity(8 + data.len());
    frame.extend_from_slice(&[link, CMD_WRITE, length, addr[0], addr[1], addr[2], addr[3]]);
    frame.extend_from_slice(data);
    Ok(frame)
}

/// Parsed feature report `0x08` reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureReply {
    /// Raw reply bytes with any leading report ID stripped.
    pub raw: Vec<u8>,
    /// Acknowledgement byte (`0x01` OK, `0x02` busy).
    pub ack: u8,
}

impl FeatureReply {
    /// True when the device acknowledged the request without being busy.
    pub fn is_ok(&self) -> bool {
        self.ack == ACK_OK
    }

    /// True when the device asked the caller to poll again.
    pub fn is_busy(&self) -> bool {
        self.ack == ACK_BUSY
    }

    /// Register data, which starts at offset 4 in the vendor stack.
    pub fn payload(&self) -> &[u8] {
        self.raw.get(4..).unwrap_or(&[])
    }
}

/// Parse a feature report reply.
///
/// Platforms differ on whether the report ID is included in the buffer, so
/// both `08 01 ...` and `01 ...` are accepted, mirroring the vendor code.
pub fn parse_feature_reply(buffer: &[u8]) -> Result<FeatureReply> {
    let raw = if buffer.first() == Some(&FEATURE_REPORT_ID) && buffer.len() > 1 {
        &buffer[1..]
    } else {
        buffer
    };
    let Some(&ack) = raw.first() else {
        return Err(Error::Protocol("empty feature report".to_owned()));
    };
    if ack != ACK_OK && ack != ACK_BUSY {
        return Err(Error::Protocol(format!(
            "unexpected acknowledgement byte 0x{ack:02x}"
        )));
    }
    Ok(FeatureReply {
        raw: raw.to_vec(),
        ack,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_frame_matches_vendor_layout() {
        let frame = read_request(LINK_WIRED, 0x0880, 4);
        assert_eq!(frame, vec![0xFF, 0xA4, 0x04, 0x80, 0x08, 0x00, 0x00]);
        let direct = read_request_bytes(LINK_WIRELESS, &0x010Cu16.to_le_bytes(), 1);
        assert_eq!(direct, vec![0xA5, 0xA4, 0x01, 0x0C, 0x01]);
    }

    #[test]
    fn write_frame_matches_vendor_layout() {
        let frame = write_request(LINK_WIRELESS, 0x0880, &[0x82, 0x00, 0x82, 0xFF]).expect("frame");
        assert_eq!(
            frame,
            vec![
                0xA5, 0xA5, 0x04, 0x80, 0x08, 0x00, 0x00, 0x82, 0x00, 0x82, 0xFF
            ]
        );
    }

    #[test]
    fn write_rejects_oversized_payload() {
        let data = vec![0u8; 256];
        assert!(matches!(
            write_request(LINK_WIRED, 0, &data),
            Err(Error::InvalidInput(_))
        ));
    }

    #[test]
    fn feature_reply_accepts_optional_report_id() {
        let with_id = [0x08, 0x01, 0xA4, 0x04, 0x00, 0x90, 0x01, 0x20, 0x03];
        let reply = parse_feature_reply(&with_id).expect("reply");
        assert!(reply.is_ok());
        assert_eq!(reply.payload(), &[0x90, 0x01, 0x20, 0x03]);

        let without_id = [0x02, 0x00];
        let reply = parse_feature_reply(&without_id).expect("reply");
        assert!(reply.is_busy());
    }
}
