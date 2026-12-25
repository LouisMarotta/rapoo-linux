//! HID transport boundary and an in-memory replay implementation.
//!
//! The real Linux `hidraw` backend is intentionally not part of this initial
//! milestone. It will be added behind an explicit feature flag in a later
//! phase and must never be exercised by the default test suite.

use std::collections::VecDeque;

use crate::error::{Error, Result};

/// Stable information about an opened HID collection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceInfo {
    /// USB vendor ID.
    pub vendor_id: u16,
    /// USB product ID.
    pub product_id: u16,
    /// Product string.
    pub product: String,
    /// Optional hidraw path (never populated by the mock backend).
    pub path: Option<String>,
    /// HID usage page.
    pub usage_page: u16,
    /// HID usage.
    pub usage: u16,
}

/// Minimal synchronous HID interface used by the protocol layer.
///
/// Implementations must not buffer reports silently; every call maps to one
/// HID operation so retry/ack semantics stay visible to the core.
pub trait HidTransport {
    /// Metadata for the open collection.
    fn info(&self) -> &DeviceInfo;

    /// Send an output report (report ID is passed separately, matching WebHID).
    fn send_output_report(&mut self, report_id: u8, data: &[u8]) -> Result<()>;

    /// Send a feature report.
    fn send_feature_report(&mut self, report_id: u8, data: &[u8]) -> Result<()>;

    /// Fetch a feature report. The returned buffer may or may not include the
    /// report ID; callers use the vendor-compatible parsers in [`crate::protocol`].
    fn get_feature_report(&mut self, report_id: u8) -> Result<Vec<u8>>;

    /// Read an input report if one is pending within `timeout_ms`.
    fn read_input_report(&mut self, timeout_ms: u16) -> Result<Option<(u8, Vec<u8>)>>;
}

/// Scripted transport for tests and offline protocol exploration.
#[derive(Clone, Debug, Default)]
pub struct ReplayTransport {
    info: DeviceInfo,
    /// Every output report sent, in order.
    pub outputs: Vec<(u8, Vec<u8>)>,
    /// Every feature report sent, in order.
    pub features: Vec<(u8, Vec<u8>)>,
    /// Queued feature responses returned by [`get_feature_report`](Self::get_feature_report).
    pub feature_replies: VecDeque<Vec<u8>>,
    /// Queued input reports returned by [`read_input_report`](Self::read_input_report).
    pub input_reports: VecDeque<(u8, Vec<u8>)>,
}

impl ReplayTransport {
    /// Create a replay transport for a device.
    pub fn new(info: DeviceInfo) -> Self {
        Self {
            info,
            ..Self::default()
        }
    }

    /// Queue a feature report reply.
    pub fn push_feature_reply(&mut self, bytes: impl Into<Vec<u8>>) {
        self.feature_replies.push_back(bytes.into());
    }

    /// Queue an input report.
    pub fn push_input_report(&mut self, report_id: u8, bytes: impl Into<Vec<u8>>) {
        self.input_reports.push_back((report_id, bytes.into()));
    }
}

impl HidTransport for ReplayTransport {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    fn send_output_report(&mut self, report_id: u8, data: &[u8]) -> Result<()> {
        self.outputs.push((report_id, data.to_vec()));
        Ok(())
    }

    fn send_feature_report(&mut self, report_id: u8, data: &[u8]) -> Result<()> {
        self.features.push((report_id, data.to_vec()));
        Ok(())
    }

    fn get_feature_report(&mut self, report_id: u8) -> Result<Vec<u8>> {
        match self.feature_replies.pop_front() {
            Some(mut reply) => {
                // Match Linux hidraw behaviour: replies often include the ID.
                if reply.first() != Some(&report_id) {
                    reply.insert(0, report_id);
                }
                Ok(reply)
            }
            None => Err(Error::Transport(format!(
                "no queued feature reply for report 0x{report_id:02x}"
            ))),
        }
    }

    fn read_input_report(&mut self, _timeout_ms: u16) -> Result<Option<(u8, Vec<u8>)>> {
        Ok(self.input_reports.pop_front())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_transport_records_outputs() {
        let mut transport = ReplayTransport::new(DeviceInfo {
            vendor_id: 0x24AE,
            product_id: 0x1B08,
            product: "Mock receiver".to_owned(),
            path: None,
            usage_page: 0xFF00,
            usage: 0x02,
        });
        transport
            .send_output_report(0x06, &[0xFF, 0xA4, 0x04])
            .expect("send");
        transport.push_feature_reply([0x01, 0xA4, 0x04, 0x00, 0xAA]);
        let reply = transport.get_feature_report(0x08).expect("reply");
        assert_eq!(reply[0], 0x08);
        assert_eq!(transport.outputs.len(), 1);
    }
}
