//! `rapoo` command line interface.
//!
//! Every command runs against the in-memory demo backend unless a future
//! `hidraw` backend is explicitly compiled in and selected. This milestone
//! never opens real HID devices.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use rapoo_core::assets;
use rapoo_core::catalog::Catalog;
use rapoo_core::demo::{DemoDevice, MAX_DPI, MIN_DPI, POLLING_RATES};
use rapoo_core::model::{DeviceKind, LightEffect};
use rapoo_core::protocol::{hex, legacy, parse_hex, smp};
use serde_json::json;

#[derive(Debug, Parser)]
#[command(
    name = "rapoo",
    version,
    about = "Local-first Rapoo device toolkit (mock backend, no hardware access)",
    long_about = "Unofficial Linux companion for Rapoo HID peripherals.\n\n`devices` lists Rapoo HID collections without opening them; `read` opens the first supported device read-only and prints its state. The remaining editing commands operate on the in-memory demo device only."
)]
struct Cli {
    /// Emit machine-readable JSON.
    #[arg(long, global = true)]
    json: bool,

    /// Include region-specific manifests in `models`.
    #[arg(long, global = true)]
    regional: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List Rapoo HID devices on this machine (does not open them).
    Devices,
    /// Read the current state of the first supported Rapoo device (read-only).
    Read,
    /// List devices from the mock backend.
    List,
    /// Show the demo device overview.
    Info,
    /// Show battery and connection status.
    Status,
    /// Browse the embedded device catalog.
    Models {
        /// Filter by device kind.
        #[arg(long, value_enum)]
        kind: Option<KindArg>,
        /// Substring match on model or driver.
        #[arg(long, default_value = "")]
        query: String,
    },
    /// Read or edit DPI stages (in memory).
    Dpi {
        #[command(subcommand)]
        action: DpiAction,
    },
    /// Read or edit performance settings (in memory).
    Perf {
        #[command(subcommand)]
        action: PerfAction,
    },
    /// Read or edit lighting settings (in memory).
    Lighting {
        #[command(subcommand)]
        action: LightingAction,
    },
    /// Edit button assignments (in memory).
    Button {
        /// Button slot index (0-7).
        index: u8,
        /// New action label.
        action: String,
    },
    /// Select the active onboard profile (0-7).
    Profile {
        /// Zero-based profile index.
        index: u8,
    },
    /// Offline protocol encoders and decoders.
    Protocol {
        #[command(subcommand)]
        action: ProtocolAction,
    },
    /// Show or download official device images into the local cache.
    Assets {
        #[command(subcommand)]
        action: AssetsAction,
    },
    /// Print environment and safety diagnostics without touching hardware.
    Doctor,
    /// Start the interactive native shell.
    Shell,
}

#[derive(Debug, Subcommand)]
enum AssetsAction {
    /// Show the cache directory and how many manifest images are cached.
    Status {
        /// Limit to one model.
        #[arg(long)]
        model: Option<String>,
    },
    /// Download official AHUB device images into the local cache.
    ///
    /// Requires the optional `assets-fetch` feature. The default build has no
    /// network client; only this explicit command downloads images, and it
    /// only writes into the local cache directory.
    Fetch {
        /// Only fetch assets for this model.
        #[arg(long)]
        model: Option<String>,
        /// Include all declared colour variants (not just the current one).
        #[arg(long)]
        all_colors: bool,
        /// Re-download files that are already cached.
        #[arg(long)]
        force: bool,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum KindArg {
    Mouse,
    Keyboard,
    Base,
    Dongle,
}

impl From<KindArg> for DeviceKind {
    fn from(value: KindArg) -> Self {
        match value {
            KindArg::Mouse => Self::Mouse,
            KindArg::Keyboard => Self::Keyboard,
            KindArg::Base => Self::Base,
            KindArg::Dongle => Self::Dongle,
        }
    }
}

#[derive(Debug, Subcommand)]
enum DpiAction {
    /// Show DPI stages.
    Get,
    /// Select the active DPI stage.
    Use {
        /// Zero-based stage index.
        stage: usize,
    },
    /// Update one DPI stage.
    Set {
        /// Zero-based stage index.
        stage: usize,
        /// Horizontal CPI.
        x: u32,
        /// Vertical CPI.
        y: u32,
    },
}

#[derive(Debug, Subcommand)]
enum PerfAction {
    /// Show performance settings.
    Get,
    /// Set polling rate in Hz.
    Polling {
        #[arg(value_parser = parse_polling)]
        hz: u32,
    },
    /// Enable or disable motion sync.
    MotionSync {
        #[arg(value_parser = parse_on_off)]
        on: bool,
    },
    /// Enable or disable ripple control.
    Ripple {
        #[arg(value_parser = parse_on_off)]
        on: bool,
    },
    /// Enable or disable angle snapping.
    AngleSnap {
        #[arg(value_parser = parse_on_off)]
        on: bool,
    },
    /// Set debounce in milliseconds (0-32).
    Debounce { ms: u16 },
    /// Set sleep timeout in minutes (1-60).
    Sleep { minutes: u16 },
}

#[derive(Debug, Subcommand)]
enum LightingAction {
    /// Show lighting settings.
    Get,
    /// Set the lighting effect.
    Effect {
        #[arg(value_parser = parse_effect)]
        effect: LightEffect,
    },
    /// Set the primary colour (#rrggbb).
    Color { color: String },
    /// Set brightness (0-100).
    Brightness { value: u8 },
    /// Set effect speed (0-100).
    Speed { value: u8 },
}

#[derive(Debug, Subcommand)]
enum ProtocolAction {
    /// Encode a legacy read frame (output report 0x06).
    EncodeRead {
        /// Register address (hex or decimal).
        #[arg(value_parser = parse_u32)]
        addr: u32,
        /// Number of bytes to read.
        #[arg(long, default_value_t = 4)]
        len: u8,
        /// Connection link.
        #[arg(long, value_enum, default_value_t = LinkArg::Wired)]
        link: LinkArg,
    },
    /// Encode a legacy write frame (output report 0x06).
    EncodeWrite {
        /// Register address (hex or decimal).
        #[arg(value_parser = parse_u32)]
        addr: u32,
        /// Payload bytes as hex.
        data: String,
        /// Connection link.
        #[arg(long, value_enum, default_value_t = LinkArg::Wired)]
        link: LinkArg,
    },
    /// Parse a feature report 0x08 reply.
    DecodeReply { hex: String },
    /// Encode a CBOR payload in the SMP wire envelope.
    SmpEncode { text: String },
    /// Decode an SMP wire frame into hex/UTF-8.
    SmpDecode { hex: String },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LinkArg {
    Wired,
    Wireless,
}

impl LinkArg {
    fn byte(self) -> u8 {
        match self {
            Self::Wired => legacy::LINK_WIRED,
            Self::Wireless => legacy::LINK_WIRELESS,
        }
    }
}

fn parse_on_off(value: &str) -> Result<bool, String> {
    match value.to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => Ok(true),
        "off" | "false" | "0" | "no" => Ok(false),
        other => Err(format!("expected on/off, got {other:?}")),
    }
}

fn parse_effect(value: &str) -> Result<LightEffect, String> {
    match value.to_ascii_lowercase().as_str() {
        "off" => Ok(LightEffect::Off),
        "static" => Ok(LightEffect::Static),
        "breath" => Ok(LightEffect::Breath),
        "rainbow" => Ok(LightEffect::Rainbow),
        "wave" => Ok(LightEffect::Wave),
        "ripple" => Ok(LightEffect::Ripple),
        other => Err(format!("unknown effect {other:?}")),
    }
}

fn parse_polling(value: &str) -> Result<u32, String> {
    let hz: u32 = value
        .parse()
        .map_err(|_| format!("invalid polling rate {value:?}"))?;
    if POLLING_RATES.contains(&hz) {
        Ok(hz)
    } else {
        Err(format!("supported rates: {POLLING_RATES:?}"))
    }
}

fn parse_u32(value: &str) -> Result<u32, String> {
    let trimmed = value.trim();
    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).map_err(|_| format!("invalid hex number {value:?}"))
    } else {
        trimmed
            .parse()
            .map_err(|_| format!("invalid number {value:?}"))
    }
}

struct Output {
    json: bool,
}

impl Output {
    fn emit<T: serde::Serialize>(&self, value: &T, human: impl FnOnce() -> String) {
        if self.json {
            match serde_json::to_string_pretty(value) {
                Ok(text) => println!("{text}"),
                Err(error) => eprintln!("error: could not serialize output: {error}"),
            }
        } else {
            println!("{}", human());
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let output = Output { json: cli.json };
    match run(&cli, &output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if cli.json {
                println!("{}", json!({ "ok": false, "error": error.to_string() }));
            } else {
                eprintln!("error: {error}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli, out: &Output) -> Result<(), Box<dyn std::error::Error>> {
    let mut demo = DemoDevice::new();
    match &cli.command {
        Command::Devices => run_devices(out)?,
        Command::Read => run_read(out)?,
        Command::List => {
            let snapshot = demo.snapshot();
            out.emit(
                &json!([{
                    "id": "demo-0",
                    "name": snapshot.name,
                    "model": snapshot.model,
                    "kind": snapshot.kind.label(),
                    "vid": format!("0x{:04x}", snapshot.vid),
                    "pid": format!("0x{:04x}", snapshot.pid),
                    "connection": snapshot.connection.label(),
                    "mocked": true,
                }]),
                || {
                    format!(
                        "{:<10} {:<22} {:<7} {:04x}:{:04x}  {}",
                        "demo-0",
                        snapshot.name,
                        snapshot.kind.label(),
                        snapshot.vid,
                        snapshot.pid,
                        snapshot.connection.label()
                    )
                },
            );
        }
        Command::Info => {
            let snapshot = demo.snapshot();
            out.emit(snapshot, || {
                let mut text = String::new();
                text.push_str(&format!("Device      : {}\n", snapshot.name));
                text.push_str(&format!("Model       : {}\n", snapshot.model));
                text.push_str(&format!("Kind        : {}\n", snapshot.kind.label()));
                text.push_str(&format!("Driver      : {}\n", snapshot.driver));
                text.push_str(&format!(
                    "IDs         : {:04x}:{:04x}\n",
                    snapshot.vid, snapshot.pid
                ));
                text.push_str(&format!("Connection  : {}\n", snapshot.connection.label()));
                text.push_str(&format!(
                    "Battery     : {}% ({})\n",
                    snapshot.battery,
                    snapshot.battery_label()
                ));
                text.push_str(&format!("Profile     : {}\n", snapshot.profile_index + 1));
                text.push_str(&format!(
                    "DPI         : {} / {} @ stage {}\n",
                    snapshot.dpi.stages[snapshot.dpi.active].x,
                    snapshot.dpi.stages[snapshot.dpi.active].y,
                    snapshot.dpi.active + 1
                ));
                text.push_str(&format!(
                    "Polling     : {} Hz\n",
                    snapshot.performance.polling_hz
                ));
                text.push_str("Note        : MOCK device — no hardware was opened");
                text
            });
        }
        Command::Status => {
            let snapshot = demo.snapshot();
            out.emit(
                &json!({
                    "device": snapshot.name,
                    "mocked": true,
                    "battery_percent": snapshot.battery,
                    "charging": snapshot.charging,
                    "connection": snapshot.connection.label(),
                    "dpi": snapshot.dpi.stages[snapshot.dpi.active],
                    "polling_hz": snapshot.performance.polling_hz,
                }),
                || {
                    format!(
                        "battery  {}% ({})\nlink     {}\ndpi      {} / {}\npolling  {} Hz\nmock     yes (no hardware access)",
                        snapshot.battery,
                        snapshot.battery_label(),
                        snapshot.connection.label(),
                        snapshot.dpi.stages[snapshot.dpi.active].x,
                        snapshot.dpi.stages[snapshot.dpi.active].y,
                        snapshot.performance.polling_hz
                    )
                },
            );
        }
        Command::Models { kind, query } => {
            let catalog = Catalog::global();
            let entries = catalog.filter(kind.map(DeviceKind::from), cli.regional, query);
            out.emit(&entries, || {
                let stats = catalog.stats();
                let mut text = format!(
                    "{} models shown ({} global: {} mice, {} keyboards, {} bases, {} dongles)\n",
                    entries.len(),
                    stats.global,
                    stats.mice,
                    stats.keyboards,
                    stats.bases,
                    stats.dongles
                );
                for entry in &entries {
                    text.push_str(&format!(
                        "{:<26} {:<8} {:<18} {:04x}:{:04x}\n",
                        entry.model,
                        entry.kind.label(),
                        entry.driver,
                        entry.vid,
                        entry.current_pid
                    ));
                }
                text
            });
        }
        Command::Dpi { action } => match action {
            DpiAction::Get => {
                let snapshot = demo.snapshot();
                out.emit(&snapshot.dpi, || {
                    let mut text = String::new();
                    for (index, stage) in snapshot.dpi.stages.iter().enumerate() {
                        let marker = if index == snapshot.dpi.active {
                            "*"
                        } else {
                            " "
                        };
                        text.push_str(&format!(
                            "{marker} {}: {} x {} DPI\n",
                            index + 1,
                            stage.x,
                            stage.y
                        ));
                    }
                    text
                });
            }
            DpiAction::Use { stage } => {
                let zero = stage
                    .checked_sub(1)
                    .ok_or("stage index is 1-based and must be >= 1")?;
                demo.set_active_stage(zero)?;
                out.emit(&demo.snapshot().dpi, || {
                    format!("active DPI stage set to {} (mock)", zero + 1)
                });
            }
            DpiAction::Set { stage, x, y } => {
                let zero = stage
                    .checked_sub(1)
                    .ok_or("stage index is 1-based and must be >= 1")?;
                demo.set_dpi_stage(zero, *x, *y)?;
                out.emit(&demo.snapshot().dpi, || {
                    format!(
                        "stage {} set to {x} x {y} DPI (mock; valid range {MIN_DPI}-{MAX_DPI})",
                        zero + 1
                    )
                });
            }
        },
        Command::Perf { action } => match action {
            PerfAction::Get => {
                out.emit(&demo.snapshot().performance, || {
                    let perf = &demo.snapshot().performance;
                    format!(
                        "polling      {} Hz\nmotion sync  {}\nripple ctrl  {}\nangle snap   {}\ndebounce     {} ms\nsleep        {} min",
                        perf.polling_hz,
                        on_off(perf.motion_sync),
                        on_off(perf.ripple_control),
                        on_off(perf.angle_snap),
                        perf.debounce_ms,
                        perf.sleep_minutes
                    )
                });
            }
            PerfAction::Polling { hz } => {
                demo.set_polling_rate(*hz)?;
                out.emit(&demo.snapshot().performance, || {
                    format!("polling rate set to {hz} Hz (mock)")
                });
            }
            PerfAction::MotionSync { on } => {
                demo.set_motion_sync(*on);
                out.emit(&demo.snapshot().performance, || {
                    format!("motion sync {} (mock)", on_off(*on))
                });
            }
            PerfAction::Ripple { on } => {
                demo.set_ripple_control(*on);
                out.emit(&demo.snapshot().performance, || {
                    format!("ripple control {} (mock)", on_off(*on))
                });
            }
            PerfAction::AngleSnap { on } => {
                demo.set_angle_snap(*on);
                out.emit(&demo.snapshot().performance, || {
                    format!("angle snapping {} (mock)", on_off(*on))
                });
            }
            PerfAction::Debounce { ms } => {
                demo.set_debounce(*ms)?;
                out.emit(&demo.snapshot().performance, || {
                    format!("debounce set to {ms} ms (mock)")
                });
            }
            PerfAction::Sleep { minutes } => {
                demo.set_sleep_minutes(*minutes)?;
                out.emit(&demo.snapshot().performance, || {
                    format!("sleep timeout set to {minutes} min (mock)")
                });
            }
        },
        Command::Lighting { action } => match action {
            LightingAction::Get => {
                out.emit(&demo.snapshot().lighting, || {
                    let light = &demo.snapshot().lighting;
                    format!(
                        "effect      {}\ncolor       {}\nbrightness  {}%\nspeed       {}%",
                        light.effect.label(),
                        light.color,
                        light.brightness,
                        light.speed
                    )
                });
            }
            LightingAction::Effect { effect } => {
                demo.set_light_effect(*effect);
                out.emit(&demo.snapshot().lighting, || {
                    format!("lighting effect set to {} (mock)", effect.label())
                });
            }
            LightingAction::Color { color } => {
                demo.set_light_color(color)?;
                out.emit(&demo.snapshot().lighting, || {
                    format!(
                        "lighting colour set to {} (mock)",
                        demo.snapshot().lighting.color
                    )
                });
            }
            LightingAction::Brightness { value } => {
                demo.set_brightness(*value)?;
                out.emit(&demo.snapshot().lighting, || {
                    format!("brightness set to {value}% (mock)")
                });
            }
            LightingAction::Speed { value } => {
                demo.set_speed(*value)?;
                out.emit(&demo.snapshot().lighting, || {
                    format!("effect speed set to {value}% (mock)")
                });
            }
        },
        Command::Button { index, action } => {
            demo.set_button_action(*index, action)?;
            out.emit(&demo.snapshot().buttons, || {
                format!("button {index} assigned to {action:?} (mock)")
            });
        }
        Command::Profile { index } => {
            demo.set_profile(*index)?;
            out.emit(
                &json!({ "profile_index": demo.snapshot().profile_index, "mocked": true }),
                || format!("active profile set to {} (mock)", index + 1),
            );
        }
        Command::Protocol { action } => run_protocol(action, out)?,
        Command::Assets { action } => run_assets(action, out, cli.regional)?,
        Command::Doctor => run_doctor(out),
        Command::Shell => run_shell(&mut demo)?,
    }
    Ok(())
}

fn run_protocol(action: &ProtocolAction, out: &Output) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ProtocolAction::EncodeRead { addr, len, link } => {
            let frame = legacy::read_request(link.byte(), *addr, *len);
            out.emit(
                &json!({
                    "report_id": legacy::OUTPUT_REPORT_ID,
                    "bytes": frame,
                    "hex": hex(&frame),
                }),
                || {
                    format!(
                        "output report 0x{:02x}: {}",
                        legacy::OUTPUT_REPORT_ID,
                        hex(&frame)
                    )
                },
            );
        }
        ProtocolAction::EncodeWrite { addr, data, link } => {
            let payload = parse_hex(data)?;
            let frame = legacy::write_request(link.byte(), *addr, &payload)?;
            out.emit(
                &json!({
                    "report_id": legacy::OUTPUT_REPORT_ID,
                    "bytes": frame,
                    "hex": hex(&frame),
                }),
                || {
                    format!(
                        "output report 0x{:02x}: {}",
                        legacy::OUTPUT_REPORT_ID,
                        hex(&frame)
                    )
                },
            );
        }
        ProtocolAction::DecodeReply { hex: input } => {
            let bytes = parse_hex(input)?;
            let reply = legacy::parse_feature_reply(&bytes)?;
            out.emit(
                &json!({
                    "ack": reply.ack,
                    "ok": reply.is_ok(),
                    "busy": reply.is_busy(),
                    "payload_hex": hex(reply.payload()),
                    "payload_len": reply.payload().len(),
                }),
                || {
                    format!(
                        "ack     0x{:02x} ({})\npayload {} bytes: {}",
                        reply.ack,
                        if reply.is_ok() { "ok" } else { "busy" },
                        reply.payload().len(),
                        hex(reply.payload())
                    )
                },
            );
        }
        ProtocolAction::SmpEncode { text } => {
            let wire = smp::encode_wire(smp::PREFIX_MAIN, text.as_bytes())?;
            let chunks = smp::chunk_for_output_reports(&wire, 0);
            out.emit(
                &json!({
                    "wire_hex": hex(&wire),
                    "wire_text": String::from_utf8_lossy(&wire),
                    "chunks": chunks.iter().map(|c| hex(c)).collect::<Vec<_>>(),
                    "report_id": smp::output_report_id(),
                }),
                || {
                    format!(
                        "wire (report 0x{:02x}, {} bytes, {} chunk(s)):\n{}",
                        smp::output_report_id(),
                        wire.len(),
                        chunks.len(),
                        String::from_utf8_lossy(&wire)
                    )
                },
            );
        }
        ProtocolAction::SmpDecode { hex: input } => {
            let bytes = parse_hex(input)?;
            let payload = smp::decode_wire(&bytes)?;
            out.emit(
                &json!({
                    "payload_hex": hex(&payload),
                    "payload_text": String::from_utf8_lossy(&payload),
                }),
                || {
                    format!(
                        "payload {} bytes: {}\ntext: {}",
                        payload.len(),
                        hex(&payload),
                        String::from_utf8_lossy(&payload)
                    )
                },
            );
        }
    }
    Ok(())
}

fn run_devices(out: &Output) -> Result<(), Box<dyn std::error::Error>> {
    let devices = rapoo_hidraw::enumerate()?;
    let payload: Vec<serde_json::Value> = devices
        .iter()
        .map(|device| {
            json!({
                "path": device.path,
                "product": device.product,
                "vid": format!("0x{:04x}", device.vendor_id),
                "pid": format!("0x{:04x}", device.product_id),
                "usage_page": format!("0x{:04x}", device.usage_page),
                "usage": format!("0x{:04x}", device.usage),
                "model": device.model(),
                "driver": device.driver(),
                "supported": device.is_supported(),
            })
        })
        .collect();
    out.emit(&payload, || {
        if devices.is_empty() {
            return "No Rapoo HID devices found.".to_owned();
        }
        let mut text = String::new();
        for device in &devices {
            text.push_str(&format!(
                "{:<16} {:<22} {:<16} {:04x}:{:04x} usage {:04x}:{:04x} {}\n",
                device.path,
                device.product,
                device.model().unwrap_or("unknown"),
                device.vendor_id,
                device.product_id,
                device.usage_page,
                device.usage,
                if device.is_supported() {
                    "supported"
                } else {
                    ""
                }
            ));
        }
        text.push_str("(no device was opened)");
        text
    });
    Ok(())
}

fn run_read(out: &Output) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = rapoo_hidraw::open_first_supported()?;
    let mut snapshot = session.read_snapshot()?;
    if snapshot.battery == 0 {
        for _ in 0..12 {
            if let Some(telemetry) = session.poll_telemetry(250)? {
                snapshot.battery = telemetry.battery_percent;
                snapshot.charging = matches!(telemetry.battery_status, 2 | 3)
                    || snapshot.connection == rapoo_core::model::Connection::Wired;
                break;
            }
        }
    }
    out.emit(&snapshot, || {
        let active = &snapshot.dpi.stages[snapshot.dpi.active];
        format!(
            "device      : {} ({:04x}:{:04x})\nconnection  : {}\nbattery     : {}% ({})\nprofile     : {}\ndpi         : {} / {} (stage {})\npolling     : {} Hz\nfirmware    : {}\nsource      : real device (read-only, no settings written)",
            snapshot.model,
            snapshot.vid,
            snapshot.pid,
            snapshot.connection.label(),
            snapshot.battery,
            snapshot.battery_label(),
            snapshot.profile_index + 1,
            active.x,
            active.y,
            snapshot.dpi.active + 1,
            snapshot.performance.polling_hz,
            snapshot.firmware.current
        )
    });
    Ok(())
}

fn run_assets(
    action: &AssetsAction,
    out: &Output,
    regional: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let catalog = Catalog::global();
    match action {
        AssetsAction::Status { model } => {
            let entries = select_asset_entries(catalog, model.as_deref(), regional)?;
            let mut total = 0usize;
            let mut cached = 0usize;
            let mut models = Vec::new();
            for entry in &entries {
                let candidates = assets::fetch_candidates(entry, false);
                let entry_cached = candidates
                    .iter()
                    .filter(|relative| assets::is_cached(relative))
                    .count();
                total += candidates.len();
                cached += entry_cached;
                if model.is_some() {
                    models.push(json!({
                        "model": entry.model,
                        "cached": entry_cached,
                        "total": candidates.len(),
                        "assets": candidates.iter().map(|relative| json!({
                            "path": relative,
                            "cached": assets::is_cached(relative),
                            "url": assets::asset_url(relative),
                        })).collect::<Vec<_>>(),
                    }));
                }
            }
            let payload = json!({
                "cache_root": assets::cache_root(),
                "assets_dir": assets::cache_assets_dir(),
                "cached": cached,
                "total": total,
                "models": models,
            });
            out.emit(&payload, || {
                let mut text = format!(
                    "asset cache : {}\ncached      : {cached} / {total} files across {} models",
                    assets::cache_assets_dir().display(),
                    entries.len()
                );
                for row in &models {
                    text.push_str(&format!(
                        "\n  {:<22} {} / {} files",
                        row["model"], row["cached"], row["total"]
                    ));
                }
                if entries.len() > 1 {
                    text.push_str(
                        "\nRun `rapoo assets status --model <name>` to see individual files.",
                    );
                }
                text
            });
        }
        AssetsAction::Fetch {
            model,
            all_colors,
            force,
        } => {
            #[cfg(not(feature = "assets-fetch"))]
            {
                let _ = (model, all_colors, force);
                return Err(
                    "asset fetching requires the optional feature: cargo run -p rapoo-cli --features assets-fetch -- assets fetch".into(),
                );
            }
            #[cfg(feature = "assets-fetch")]
            {
                let entries = select_asset_entries(catalog, model.as_deref(), regional)?;
                let mut fetched = 0usize;
                let mut existing = 0usize;
                let mut missing = 0usize;
                let mut failed = 0usize;
                for entry in &entries {
                    for relative in assets::fetch_candidates(entry, *all_colors) {
                        if !force && assets::is_cached(&relative) {
                            existing += 1;
                            continue;
                        }
                        let Some(url) = assets::asset_url(&relative) else {
                            failed += 1;
                            continue;
                        };
                        match download_asset(&url) {
                            Ok(Some(bytes)) if !bytes.is_empty() => {
                                match write_cached_asset(&relative, &bytes) {
                                    Ok(()) => fetched += 1,
                                    Err(error) => {
                                        eprintln!("warn: {relative}: {error}");
                                        failed += 1;
                                    }
                                }
                            }
                            Ok(_) => missing += 1,
                            Err(error) => {
                                eprintln!("warn: {url}: {error}");
                                failed += 1;
                            }
                        }
                    }
                }
                let payload = json!({
                    "fetched": fetched,
                    "already_cached": existing,
                    "missing_on_cdn": missing,
                    "failed": failed,
                    "cache_root": assets::cache_root(),
                    "assets_dir": assets::cache_assets_dir(),
                });
                out.emit(&payload, || {
                    format!(
                        "downloaded   : {fetched}\nalready cached: {existing}\nmissing on CDN: {missing}\nfailed       : {failed}\ncache        : {}",
                        assets::cache_assets_dir().display()
                    )
                });
            }
        }
    }
    Ok(())
}

fn select_asset_entries(
    catalog: &'static Catalog,
    model: Option<&str>,
    regional: bool,
) -> Result<Vec<&'static rapoo_core::catalog::CatalogEntry>, Box<dyn std::error::Error>> {
    if let Some(name) = model {
        let entry = catalog
            .find(name)
            .ok_or_else(|| format!("model not found: {name}"))?;
        Ok(vec![entry])
    } else {
        Ok(catalog.filter(None, regional, ""))
    }
}

#[cfg(feature = "assets-fetch")]
fn download_asset(url: &str) -> Result<Option<Vec<u8>>, String> {
    use curl::easy::Easy;
    use std::sync::{Arc, Mutex};

    let mut easy = Easy::new();
    easy.url(url).map_err(|error| error.to_string())?;
    easy.follow_location(true)
        .map_err(|error| error.to_string())?;
    easy.useragent("rapoo-linux asset cache (offline app)")
        .map_err(|error| error.to_string())?;
    easy.fail_on_error(false)
        .map_err(|error| error.to_string())?;

    let buffer = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&buffer);
    {
        let mut transfer = easy.transfer();
        transfer
            .write_function(move |chunk| {
                let mut guard = sink.lock().unwrap_or_else(|poison| poison.into_inner());
                guard.extend_from_slice(chunk);
                Ok(chunk.len())
            })
            .map_err(|error| error.to_string())?;
        transfer.perform().map_err(|error| error.to_string())?;
    }
    let status = easy.response_code().map_err(|error| error.to_string())?;
    let bytes = buffer
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    match status {
        200 => Ok(Some(bytes)),
        403 | 404 => Ok(None),
        other => Err(format!("HTTP {other}")),
    }
}

#[cfg(feature = "assets-fetch")]
fn write_cached_asset(relative: &str, bytes: &[u8]) -> Result<(), String> {
    let path =
        assets::cache_path(relative).ok_or_else(|| format!("unsafe asset path: {relative}"))?;
    let parent = path
        .parent()
        .ok_or_else(|| format!("asset path has no parent: {relative}"))?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let file_name = assets::file_name(relative);
    let temp = parent.join(format!(".{file_name}.tmp"));
    std::fs::write(&temp, bytes).map_err(|error| error.to_string())?;
    std::fs::rename(&temp, &path).map_err(|error| error.to_string())?;
    Ok(())
}

fn run_doctor(out: &Output) {
    let stats = Catalog::global().stats();
    let report = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "hardware_backend": "hidraw available (read-only until explicit Apply)",
        "hidraw_access": "not attempted by doctor",
        "telemetry": false,
        "network": false,
        "catalog_models": stats.global,
        "catalog_mice": stats.mice,
        "catalog_keyboards": stats.keyboards,
        "catalog_bases": stats.bases,
        "catalog_dongles": stats.dongles,
        "unsafe_code": "forbidden in workspace crates",
    });
    out.emit(&report, || {
        format!(
            "rapoo-linux {}\n  hardware backend : hidraw available (read-only until explicit Apply)\n  network          : none\n  telemetry        : none\n  catalog          : {} global models ({} mice, {} keyboards, {} bases, {} dongles)\n  safety           : writes require Apply + confirmation and save a backup",
            env!("CARGO_PKG_VERSION"),
            stats.global,
            stats.mice,
            stats.keyboards,
            stats.bases,
            stats.dongles
        )
    });
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn run_shell(demo: &mut DemoDevice) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "rapoo native shell (mock backend, no hardware access)\nType 'help' for commands, 'quit' to exit."
    );
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("rapoo> ");
        stdout.flush()?;
        let mut line = String::new();
        let read = stdin.lock().read_line(&mut line)?;
        if read == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let args: Vec<&str> = line.split_whitespace().collect();
        match shell_command(&args, demo) {
            Ok(ShellFlow::Continue) => {}
            Ok(ShellFlow::Quit) => break,
            Err(error) => eprintln!("error: {error}"),
        }
    }
    Ok(())
}

enum ShellFlow {
    Continue,
    Quit,
}

fn shell_command(args: &[&str], demo: &mut DemoDevice) -> Result<ShellFlow, String> {
    let command = args[0].to_ascii_lowercase();
    match command.as_str() {
        "quit" | "exit" => return Ok(ShellFlow::Quit),
        "help" | "?" => {
            println!(
                "commands:\n  list | info | status | doctor\n  dpi [get] | dpi use <1-6> | dpi set <1-6> <x> <y>\n  perf get | perf polling <hz> | perf motion <on|off> | perf ripple <on|off> | perf angle <on|off> | perf debounce <ms> | perf sleep <min>\n  light get | light effect <off|static|breath|rainbow|wave|ripple> | light color <#rrggbb> | light brightness <0-100> | light speed <0-100>\n  button <0-7> <action...>\n  profile <0-4>\n  protocol read <addr> [len] | protocol write <addr> <hex> | protocol reply <hex>\n  models [query]\n  quit"
            );
        }
        "list" => {
            println!("demo-0  {}  (mock)", demo.snapshot().name);
        }
        "info" => {
            let snapshot = demo.snapshot();
            println!(
                "{} | {} | vid:pid {:04x}:{:04x} | driver {} | battery {}% | profile {}",
                snapshot.name,
                snapshot.kind.label(),
                snapshot.vid,
                snapshot.pid,
                snapshot.driver,
                snapshot.battery,
                snapshot.profile_index + 1
            );
        }
        "status" => {
            let snapshot = demo.snapshot();
            println!(
                "battery {}% ({}) | dpi {}x{} @ stage {} | polling {} Hz | mock",
                snapshot.battery,
                snapshot.battery_label(),
                snapshot.dpi.stages[snapshot.dpi.active].x,
                snapshot.dpi.stages[snapshot.dpi.active].y,
                snapshot.dpi.active + 1,
                snapshot.performance.polling_hz
            );
        }
        "doctor" => {
            let stats = Catalog::global().stats();
            println!(
                "hardware backend disabled (mock only) | {} catalog models | no network, no telemetry",
                stats.global
            );
        }
        "models" => {
            let query = args.get(1).copied().unwrap_or("");
            let entries = Catalog::global().filter(None, false, query);
            for entry in entries.iter().take(20) {
                println!(
                    "{:<26} {:<8} {:04x}:{:04x}",
                    entry.model,
                    entry.kind.label(),
                    entry.vid,
                    entry.current_pid
                );
            }
            if entries.len() > 20 {
                println!("... {} more", entries.len() - 20);
            }
        }
        "dpi" => match args.get(1).copied().unwrap_or("get") {
            "get" => {
                let snapshot = demo.snapshot();
                for (index, stage) in snapshot.dpi.stages.iter().enumerate() {
                    let marker = if index == snapshot.dpi.active {
                        "*"
                    } else {
                        " "
                    };
                    println!("{marker} {}: {} x {}", index + 1, stage.x, stage.y);
                }
            }
            "use" => {
                let stage = parse_shell_u32(args.get(2), "stage")?;
                let zero = stage.checked_sub(1).ok_or("stage is 1-based; use 1..=6")?;
                demo.set_active_stage(zero as usize)
                    .map_err(|e| e.to_string())?;
                println!("active stage -> {}", zero + 1);
            }
            "set" => {
                let stage = parse_shell_u32(args.get(2), "stage")?;
                let zero = stage.checked_sub(1).ok_or("stage is 1-based; use 1..=6")?;
                let x = parse_shell_u32(args.get(3), "x")?;
                let y = parse_shell_u32(args.get(4), "y")?;
                demo.set_dpi_stage(zero as usize, x, y)
                    .map_err(|e| e.to_string())?;
                println!("stage {} -> {x} x {y}", zero + 1);
            }
            other => return Err(format!("unknown dpi subcommand {other:?}")),
        },
        "perf" => {
            let snapshot_action = args.get(1).copied().unwrap_or("get");
            match snapshot_action {
                "get" => {
                    let perf = &demo.snapshot().performance;
                    println!(
                        "polling {} Hz | motion {} | ripple {} | angle {} | debounce {} ms | sleep {} min",
                        perf.polling_hz,
                        on_off(perf.motion_sync),
                        on_off(perf.ripple_control),
                        on_off(perf.angle_snap),
                        perf.debounce_ms,
                        perf.sleep_minutes
                    );
                }
                "polling" => {
                    let hz = parse_shell_u32(args.get(2), "hz")?;
                    demo.set_polling_rate(hz).map_err(|e| e.to_string())?;
                    println!("polling -> {hz} Hz");
                }
                "motion" | "ripple" | "angle" => {
                    let on = parse_shell_bool(args.get(2))?;
                    match snapshot_action {
                        "motion" => demo.set_motion_sync(on),
                        "ripple" => demo.set_ripple_control(on),
                        _ => demo.set_angle_snap(on),
                    }
                    println!("{snapshot_action} -> {}", on_off(on));
                }
                "debounce" => {
                    let ms = parse_shell_u32(args.get(2), "ms")? as u16;
                    demo.set_debounce(ms).map_err(|e| e.to_string())?;
                    println!("debounce -> {ms} ms");
                }
                "sleep" => {
                    let minutes = parse_shell_u32(args.get(2), "minutes")? as u16;
                    demo.set_sleep_minutes(minutes).map_err(|e| e.to_string())?;
                    println!("sleep -> {minutes} min");
                }
                other => return Err(format!("unknown perf subcommand {other:?}")),
            }
        }
        "light" | "lighting" => match args.get(1).copied().unwrap_or("get") {
            "get" => {
                let light = &demo.snapshot().lighting;
                println!(
                    "effect {} | color {} | brightness {}% | speed {}%",
                    light.effect.label(),
                    light.color,
                    light.brightness,
                    light.speed
                );
            }
            "effect" => {
                let effect = parse_effect(args.get(2).ok_or("missing effect")?)?;
                demo.set_light_effect(effect);
                println!("effect -> {}", effect.label());
            }
            "color" | "colour" => {
                let color = args.get(2).ok_or("missing colour")?;
                demo.set_light_color(color).map_err(|e| e.to_string())?;
                println!("color -> {}", demo.snapshot().lighting.color);
            }
            "brightness" => {
                let value = parse_shell_u32(args.get(2), "brightness")? as u8;
                demo.set_brightness(value).map_err(|e| e.to_string())?;
                println!("brightness -> {value}%");
            }
            "speed" => {
                let value = parse_shell_u32(args.get(2), "speed")? as u8;
                demo.set_speed(value).map_err(|e| e.to_string())?;
                println!("speed -> {value}%");
            }
            other => return Err(format!("unknown light subcommand {other:?}")),
        },
        "button" => {
            let index = parse_shell_u32(args.get(1), "index")? as u8;
            let action = args.get(2..).ok_or("missing action")?.join(" ");
            if action.is_empty() {
                return Err("missing action".to_owned());
            }
            demo.set_button_action(index, &action)
                .map_err(|e| e.to_string())?;
            println!("button {index} -> {action}");
        }
        "profile" => {
            let index = parse_shell_u32(args.get(1), "profile")? as u8;
            demo.set_profile(index).map_err(|e| e.to_string())?;
            println!("profile -> {} (mock)", index + 1);
        }
        "protocol" => match args.get(1).copied().unwrap_or("") {
            "read" => {
                let addr = parse_u32(args.get(2).ok_or("missing address")?)?;
                let len = args
                    .get(3)
                    .map(|v| parse_shell_u32(Some(v), "len"))
                    .transpose()?
                    .unwrap_or(4) as u8;
                let frame = legacy::read_request(legacy::LINK_WIRED, addr, len);
                println!("output 0x06: {}", hex(&frame));
            }
            "write" => {
                let addr = parse_u32(args.get(2).ok_or("missing address")?)?;
                let data =
                    parse_hex(args.get(3).ok_or("missing data")?).map_err(|e| e.to_string())?;
                let frame = legacy::write_request(legacy::LINK_WIRED, addr, &data)
                    .map_err(|e| e.to_string())?;
                println!("output 0x06: {}", hex(&frame));
            }
            "reply" => {
                let bytes =
                    parse_hex(args.get(2).ok_or("missing hex")?).map_err(|e| e.to_string())?;
                let reply = legacy::parse_feature_reply(&bytes).map_err(|e| e.to_string())?;
                println!("ack 0x{:02x} | payload {}", reply.ack, hex(reply.payload()));
            }
            other => return Err(format!("unknown protocol subcommand {other:?}")),
        },
        other => return Err(format!("unknown command {other:?}; type 'help'")),
    }
    Ok(ShellFlow::Continue)
}

fn parse_shell_u32(value: Option<&&str>, name: &str) -> Result<u32, String> {
    let raw = value.ok_or_else(|| format!("missing {name}"))?;
    parse_u32(raw)
}

fn parse_shell_bool(value: Option<&&str>) -> Result<bool, String> {
    let raw = value.ok_or("missing on/off value")?;
    parse_on_off(raw)
}
