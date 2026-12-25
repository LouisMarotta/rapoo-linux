//! `rapoo-battery` — read-only Rapoo battery bridge for UPower.
//!
//! Reads battery telemetry from a supported Rapoo receiver's input report
//! `0x07` and republishes it as a standard HID Battery Strength device via
//! `/dev/uhid`. The kernel creates a `power_supply` device that UPower exposes
//! to GNOME/KDE. This daemon never writes to the mouse.

mod install;
mod uhid;

use std::process::ExitCode;
use std::time::{Duration, Instant};

/// Rapoo telemetry status codes that mean the mouse is charging.
fn is_charging(battery_status: u8) -> bool {
    matches!(battery_status, 2 | 3)
}

use rapoo_core::protocol::operations::parse_mouse_telemetry;
use rapoo_core::transport::{DeviceInfo as CoreDeviceInfo, HidTransport};
use rapoo_hidraw::{EnumeratedDevice, HidrawTransport};
use uhid::VirtualBattery;

const UNIQ: &str = "rapoo-linux-battery";
const VENDOR: u32 = 0x24ae;

const HELP: &str = "\
rapoo-battery — publish Rapoo mouse battery to UPower via a virtual HID battery

USAGE:
    rapoo-battery run         Run the bridge daemon (systemd service)
    rapoo-battery status      Read the current battery once (read-only, no root)
    rapoo-battery install     Install binary, systemd service and udev rule (root)
    rapoo-battery uninstall   Remove them again (root)
    rapoo-battery --help
    rapoo-battery --version

The daemon only reads input report 0x07; it never changes mouse settings.
";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "run".to_owned());
    let result = match command.as_str() {
        "-h" | "--help" | "help" => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        "-V" | "--version" => {
            println!("rapoo-battery {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        "run" => run_daemon(),
        "status" => status(),
        "install" => install::install().map_err(Into::into),
        "uninstall" => install::uninstall().map_err(Into::into),
        other => {
            eprintln!("error: unknown command {other:?}\n\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn open_supported() -> Result<(EnumeratedDevice, HidrawTransport), Box<dyn std::error::Error>> {
    let devices = rapoo_hidraw::enumerate()?;
    let Some(device) = devices.into_iter().find(EnumeratedDevice::is_supported) else {
        return Err(
            rapoo_core::Error::NotFound("no supported Rapoo device found".to_owned()).into(),
        );
    };
    let info = CoreDeviceInfo {
        vendor_id: device.vendor_id,
        product_id: device.product_id,
        product: device.product.clone(),
        path: Some(device.path.clone()),
        usage_page: device.usage_page,
        usage: device.usage,
    };
    let transport = HidrawTransport::open(&device.path, info)?;
    Ok((device, transport))
}

fn status() -> Result<(), Box<dyn std::error::Error>> {
    let (device, mut transport) = open_supported()?;
    for _ in 0..16 {
        match transport.read_input_report(250)? {
            Some((7, data)) => {
                if let Some(telemetry) = parse_mouse_telemetry(&data) {
                    let state = match telemetry.battery_status {
                        2 | 3 => "charging",
                        1 => "discharging",
                        _ => "unknown",
                    };
                    println!(
                        "{}: {}% ({state})",
                        device.model().unwrap_or("Rapoo device"),
                        telemetry.battery_percent
                    );
                    return Ok(());
                }
            }
            Some(_) => continue,
            None => continue,
        }
    }
    Err(rapoo_core::Error::Transport(
        "no battery telemetry received (is the mouse awake?)".to_owned(),
    )
    .into())
}

fn run_daemon() -> Result<(), Box<dyn std::error::Error>> {
    let mut battery: Option<VirtualBattery> = None;
    let mut last_percent: Option<u8> = None;
    let mut last_charging: Option<bool> = None;
    let mut last_sent = Instant::now() - Duration::from_secs(60);

    loop {
        let (device, mut transport) = match open_supported() {
            Ok(value) => value,
            Err(error) => {
                eprintln!("waiting for a supported Rapoo device: {error}");
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
        };
        let model = device.model().unwrap_or("Rapoo device").to_owned();
        let product_id = u32::from(device.product_id);

        loop {
            match transport.read_input_report(1000) {
                Ok(Some((7, data))) => {
                    let Some(telemetry) = parse_mouse_telemetry(&data) else {
                        continue;
                    };
                    let percent = telemetry.battery_percent.min(100);
                    let charging = is_charging(telemetry.battery_status);
                    if battery.is_none() {
                        match VirtualBattery::create(
                            &format!("Rapoo {model}"),
                            UNIQ,
                            VENDOR,
                            product_id,
                        ) {
                            Ok(created) => battery = Some(created),
                            Err(error) => {
                                return Err(Box::new(std::io::Error::other(format!(
                                    "could not create virtual HID battery: {error}"
                                ))));
                            }
                        }
                    }
                    let changed = last_percent != Some(percent) || last_charging != Some(charging);
                    if changed || last_sent.elapsed() >= Duration::from_secs(30) {
                        if let Some(virtual_battery) = battery.as_ref()
                            && let Err(error) = virtual_battery.update(percent, charging)
                        {
                            eprintln!("failed to publish battery: {error}");
                        }
                        if changed {
                            let state = if charging { " charging" } else { "" };
                            eprintln!("{model}: {percent}%{state}");
                        }
                        last_percent = Some(percent);
                        last_charging = Some(charging);
                        last_sent = Instant::now();
                    }
                }
                Ok(Some(_)) => continue,
                Ok(None) => {
                    if let (Some(virtual_battery), Some(percent), Some(charging)) =
                        (battery.as_ref(), last_percent, last_charging)
                        && last_sent.elapsed() >= Duration::from_secs(30)
                    {
                        let _ = virtual_battery.update(percent, charging);
                        last_sent = Instant::now();
                    }
                }
                Err(error) => {
                    eprintln!("device read failed ({error}); reconnecting");
                    std::thread::sleep(Duration::from_secs(1));
                    break;
                }
            }
        }
    }
}
