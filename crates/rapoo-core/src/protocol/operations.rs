//! High-level request helpers built on [`HidTransport`].
//!
//! These implement the legacy register transport handshake (output report
//! `0x06`, feature report `0x08`, busy `0x02` / OK `0x01`) plus firmware
//! version query and input-report telemetry parsing.

use std::time::{Duration, Instant};

use crate::error::{Error, Result};
use crate::protocol::legacy::{self, FeatureReply};
use crate::transport::HidTransport;

/// How long a single register request waits for a non-busy acknowledgement.
const REQUEST_TIMEOUT: Duration = Duration::from_millis(450);
/// Delay between acknowledgement polls.
const POLL_DELAY: Duration = Duration::from_millis(4);

/// Mouse telemetry decoded from input report `0x07`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MouseTelemetry {
    /// Connection protocol nibble.
    pub connection_protocol: u8,
    /// Sensor id nibble.
    pub sensor: u8,
    /// Active DPI stage index.
    pub dpi_level: u8,
    /// Current X CPI.
    pub x_cpi: u16,
    /// Current Y CPI.
    pub y_cpi: u16,
    /// Battery status code (`1` discharging, `2`/`3` charging).
    pub battery_status: u8,
    /// Battery percentage (clamped to 0–100).
    pub battery_percent: u8,
    /// Raw report-rate code, when present.
    pub report_rate: Option<u8>,
    /// Current config index, when present.
    pub config_index: Option<u8>,
    /// Sensor mode, when present.
    pub sensor_mode: Option<u8>,
    /// Receiver link flag, when present.
    pub rf_connected: Option<bool>,
    /// Receiver RSSI, when present.
    pub rf_rssi: Option<u8>,
}

/// Parse input report `0x07` payload (report ID excluded).
pub fn parse_mouse_telemetry(data: &[u8]) -> Option<MouseTelemetry> {
    if data.len() < 8 {
        return None;
    }
    let x_cpi = u16::from_le_bytes([data[2], data[3]]);
    let y_cpi = u16::from_le_bytes([data[4], data[5]]);
    let rf_byte = data.get(17).copied();
    Some(MouseTelemetry {
        connection_protocol: data[0] & 0x0f,
        sensor: (data[0] >> 4) & 0x0f,
        dpi_level: data[1],
        x_cpi,
        y_cpi,
        battery_status: data[6],
        battery_percent: data[7].min(100),
        report_rate: data.get(10).copied(),
        config_index: data.get(11).copied(),
        sensor_mode: data.get(16).copied(),
        rf_connected: rf_byte.map(|byte| (byte >> 7) & 1 != 0),
        rf_rssi: rf_byte.map(|byte| byte & 0x7f),
    })
}

/// Register/firmware client for a transport.
pub struct LegacyClient<'a, T: HidTransport> {
    transport: &'a mut T,
}

impl<'a, T: HidTransport> LegacyClient<'a, T> {
    /// Wrap a transport.
    pub fn new(transport: &'a mut T) -> Self {
        Self { transport }
    }

    /// Send an output report `0x06` frame and poll feature report `0x08`
    /// until the device returns a non-busy OK acknowledgement.
    fn exchange(&mut self, payload: &[u8]) -> Result<FeatureReply> {
        self.transport
            .send_output_report(legacy::OUTPUT_REPORT_ID, payload)?;
        let started = Instant::now();
        let mut last_error: Option<Error> = None;
        while started.elapsed() < REQUEST_TIMEOUT {
            match self.transport.get_feature_report(legacy::FEATURE_REPORT_ID) {
                Ok(buffer) => match legacy::parse_feature_reply(&buffer) {
                    Ok(reply) if reply.is_ok() => return Ok(reply),
                    Ok(reply) if reply.is_busy() => {
                        last_error = Some(Error::Busy);
                    }
                    Ok(_) => {}
                    Err(error) => last_error = Some(error),
                },
                Err(error) => last_error = Some(error),
            }
            std::thread::sleep(POLL_DELAY);
        }
        Err(last_error.unwrap_or_else(|| {
            Error::Transport("device did not acknowledge the request".to_owned())
        }))
    }

    fn parse_read_reply(reply: &FeatureReply, address: u32, length: u8) -> Result<Vec<u8>> {
        let data = reply.payload();
        let expected = usize::from(length);
        if data.len() < expected {
            return Err(Error::Protocol(format!(
                "short register read at 0x{address:04x}: got {} bytes, expected {expected}",
                data.len()
            )));
        }
        Ok(data[..expected].to_vec())
    }

    /// Read a profile register block using a 4-byte address.
    pub fn read_block(&mut self, link: u8, address: u32, length: u8) -> Result<Vec<u8>> {
        if length == 0 {
            return Ok(Vec::new());
        }
        let payload = legacy::read_request(link, address, length);
        let reply = self.exchange(&payload)?;
        Self::parse_read_reply(&reply, address, length)
    }

    /// Read a direct register using a 2-byte address (vendor `[lo, hi]` form).
    pub fn read_direct(&mut self, link: u8, address: u16, length: u8) -> Result<Vec<u8>> {
        if length == 0 {
            return Ok(Vec::new());
        }
        let payload = legacy::read_request_bytes(link, &address.to_le_bytes(), length);
        let reply = self.exchange(&payload)?;
        Self::parse_read_reply(&reply, u32::from(address), length)
    }

    /// Write a register block.
    pub fn write_block(&mut self, link: u8, address: u32, data: &[u8]) -> Result<()> {
        let payload = legacy::write_request(link, address, data)?;
        let _reply = self.exchange(&payload)?;
        Ok(())
    }

    /// Read the mouse firmware version using the vendor version command.
    pub fn read_firmware_version(&mut self, link: u8) -> Result<String> {
        // `[link, 0xa3, 0x00]` — command 163, index 0 (mouse USB firmware).
        let reply = self.exchange(&[link, 0xa3, 0x00])?;
        let raw = &reply.raw;
        if raw.len() < 5 {
            return Err(Error::Protocol("short firmware version reply".to_owned()));
        }
        let version = u32::from_le_bytes([raw[1], raw[2], raw[3], raw[4]]);
        Ok(format!("{}.{}", version / 100, version % 100))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::{DeviceInfo, ReplayTransport};

    fn transport() -> ReplayTransport {
        ReplayTransport::new(DeviceInfo::default())
    }

    #[test]
    fn telemetry_decodes_known_offsets() {
        let mut data = vec![0u8; 20];
        data[0] = 0x12;
        data[1] = 2;
        data[2..4].copy_from_slice(&1600u16.to_le_bytes());
        data[4..6].copy_from_slice(&3200u16.to_le_bytes());
        data[6] = 2;
        data[7] = 87;
        data[10] = 130;
        data[11] = 1;
        data[16] = 3;
        data[17] = 0x80 | 38;
        let telemetry = parse_mouse_telemetry(&data).expect("telemetry");
        assert_eq!(telemetry.x_cpi, 1600);
        assert_eq!(telemetry.y_cpi, 3200);
        assert_eq!(telemetry.battery_percent, 87);
        assert_eq!(telemetry.battery_status, 2);
        assert_eq!(telemetry.report_rate, Some(130));
        assert_eq!(telemetry.config_index, Some(1));
        assert_eq!(telemetry.rf_connected, Some(true));
        assert_eq!(telemetry.rf_rssi, Some(38));
    }

    #[test]
    fn read_block_parses_ack_and_payload() {
        let mut transport = transport();
        transport.push_feature_reply([0x01, 0xa4, 0x04, 0x00, 0x90, 0x01, 0x20, 0x03]);
        let mut client = LegacyClient::new(&mut transport);
        let block = client
            .read_block(legacy::LINK_WIRED, 0x0888, 4)
            .expect("read");
        assert_eq!(block, vec![0x90, 0x01, 0x20, 0x03]);
        assert_eq!(
            transport.outputs[0],
            (
                legacy::OUTPUT_REPORT_ID,
                vec![0xff, 0xa4, 0x04, 0x88, 0x08, 0x00, 0x00]
            )
        );
    }

    #[test]
    fn busy_reply_is_polled_until_ok() {
        let mut transport = transport();
        transport.push_feature_reply([0x02, 0x00]);
        transport.push_feature_reply([0x01, 0xa4, 0x01, 0x00, 0x05]);
        let mut client = LegacyClient::new(&mut transport);
        let block = client
            .read_block(legacy::LINK_WIRELESS, 0x010c, 1)
            .expect("read");
        assert_eq!(block, vec![5]);
    }

    #[test]
    fn firmware_version_reply_is_decoded() {
        let mut transport = transport();
        let mut reply = vec![0u8; 16];
        reply[0] = 0x01;
        reply[1..5].copy_from_slice(&102u32.to_le_bytes());
        transport.push_feature_reply(reply);
        let mut client = LegacyClient::new(&mut transport);
        assert_eq!(
            client
                .read_firmware_version(legacy::LINK_WIRED)
                .expect("version"),
            "1.2"
        );
    }
}
