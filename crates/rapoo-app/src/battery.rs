//! Passive background battery monitor.
//!
//! The mouse/receiver emits input report `0x07` on its own (roughly every 3 s
//! while active). We only listen for that report with blocking `hidraw` reads
//! and wake the UI when the value actually changes. No output/feature reports
//! are sent, so the monitor neither wakes the device nor increases its radio
//! traffic or battery drain.

use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use eframe::egui::Context;
use rapoo_core::protocol::operations::parse_mouse_telemetry;
use rapoo_core::transport::{DeviceInfo as CoreDeviceInfo, HidTransport};
use rapoo_hidraw::{EnumeratedDevice, HidrawTransport};

/// Battery/charging update pushed to the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatteryUpdate {
    /// Battery percentage (0–100).
    pub percent: u8,
    /// Whether the device reports charging (or is wired).
    pub charging: bool,
}

/// Spawn the passive monitor and return the receiver for UI updates.
pub fn spawn(device: EnumeratedDevice, wired: bool, ctx: Context) -> Receiver<BatteryUpdate> {
    let (sender, receiver) = mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("rapoo-battery-monitor".to_owned())
        .spawn(move || {
            let mut last: Option<(u8, bool)> = None;
            loop {
                let info = CoreDeviceInfo {
                    vendor_id: device.vendor_id,
                    product_id: device.product_id,
                    product: device.product.clone(),
                    path: Some(device.path.clone()),
                    usage_page: device.usage_page,
                    usage: device.usage,
                };
                let mut transport = match HidrawTransport::open(&device.path, info) {
                    Ok(transport) => transport,
                    Err(_) => {
                        std::thread::sleep(Duration::from_secs(3));
                        continue;
                    }
                };
                loop {
                    match transport.read_input_report(1000) {
                        Ok(Some((7, data))) => {
                            let Some(telemetry) = parse_mouse_telemetry(&data) else {
                                continue;
                            };
                            let percent = telemetry.battery_percent.min(100);
                            let charging = matches!(telemetry.battery_status, 2 | 3) || wired;
                            if last != Some((percent, charging)) {
                                last = Some((percent, charging));
                                if sender.send(BatteryUpdate { percent, charging }).is_err() {
                                    return;
                                }
                                ctx.request_repaint();
                            }
                        }
                        Ok(Some(_)) | Ok(None) => {}
                        Err(_) => {
                            std::thread::sleep(Duration::from_secs(2));
                            break;
                        }
                    }
                }
            }
        });
    receiver
}
