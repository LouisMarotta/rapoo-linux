//! Linux `hidraw` backend for Rapoo devices.
//!
//! Safety model:
//! - Enumeration only reads HID metadata (no device open).
//! - Opening a device performs no writes; `read_snapshot` only reads registers
//!   and waits briefly for a telemetry input report.
//! - Writes happen only through [`DeviceSession::apply_changes`], which must be
//!   called explicitly by the user (the GUI requires Apply + confirmation).
//! - Only the `VT_nrf54L` mouse register map is enabled for reading/writing in
//!   this milestone; other drivers are listed but not opened for configuration.

#![forbid(unsafe_code)]

use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use hidapi::{HidApi, HidDevice};
use rapoo_core::catalog::{Catalog, CatalogEntry};
use rapoo_core::demo::default_buttons;
use rapoo_core::error::{Error, Result};
use rapoo_core::model::{
    Connection, DeviceSnapshot, DpiStage, DpiState, FirmwareState, LightingState, PerformanceState,
};
use rapoo_core::protocol::operations::{LegacyClient, MouseTelemetry, parse_mouse_telemetry};
use rapoo_core::protocol::{legacy, registers};
use rapoo_core::transport::{DeviceInfo as CoreDeviceInfo, HidTransport};

/// Rapoo USB vendor ID.
pub const VENDOR_ID: u16 = 0x24AE;

/// A Rapoo HID collection discovered through hidapi.
#[derive(Clone, Debug)]
pub struct EnumeratedDevice {
    /// Platform path (on Linux typically `/dev/hidrawN`).
    pub path: String,
    /// USB vendor ID.
    pub vendor_id: u16,
    /// USB product ID.
    pub product_id: u16,
    /// Product string.
    pub product: String,
    /// HID usage page.
    pub usage_page: u16,
    /// HID usage.
    pub usage: u16,
    /// Interface number.
    pub interface_number: i32,
    /// Matched catalog manifest, if any.
    pub manifest: Option<CatalogEntry>,
    /// True when the manifest's default filter matches this collection.
    pub matched_default: bool,
}

impl EnumeratedDevice {
    /// Catalog model name, if matched.
    pub fn model(&self) -> Option<&str> {
        self.manifest.as_ref().map(|entry| entry.model.as_str())
    }

    /// Manifest driver name, if matched.
    pub fn driver(&self) -> Option<&str> {
        self.manifest.as_ref().map(|entry| entry.driver.as_str())
    }

    /// True when this collection uses the supported `VT_nrf54L` driver.
    pub fn is_supported(&self) -> bool {
        self.matched_default && self.driver() == Some("VT_nrf54L")
    }
}

/// Match a manifest using one or more collection usages from a descriptor.
fn match_manifest_usages(
    vendor_id: u16,
    product_id: u16,
    usages: &[(u16, u16)],
) -> Option<&'static CatalogEntry> {
    let catalog = Catalog::global();
    let candidates: Vec<&CatalogEntry> = catalog
        .entries()
        .iter()
        .filter(|entry| entry.vid == vendor_id && entry.pids.contains(&product_id))
        .collect();
    let matches_filter = |entry: &&CatalogEntry, kind: Option<&str>| {
        entry.filters.iter().any(|filter| {
            kind.is_none_or(|kind| filter.kind == kind)
                && filter
                    .usage_page
                    .zip(filter.usage)
                    .is_some_and(|usage| usages.contains(&usage))
        })
    };
    candidates
        .iter()
        .copied()
        .find(|entry| matches_filter(entry, Some("default")))
        .or_else(|| {
            candidates
                .iter()
                .copied()
                .find(|entry| matches_filter(entry, None))
        })
}

/// Match a HID collection to a manifest by VID/PID and usage filter.
pub fn match_manifest(
    vendor_id: u16,
    product_id: u16,
    usage_page: u16,
    usage: u16,
) -> Option<&'static CatalogEntry> {
    match_manifest_usages(vendor_id, product_id, &[(usage_page, usage)])
}

/// True when the collection set contains the manifest's default usage.
fn is_supported_interface(entry: &CatalogEntry, usages: &[(u16, u16)]) -> bool {
    entry.filters.iter().any(|filter| {
        filter.kind == "default"
            && filter
                .usage_page
                .zip(filter.usage)
                .is_some_and(|usage| usages.contains(&usage))
    })
}

/// Parse a HID report descriptor and collect collection usage pairs.
pub fn parse_collection_usages(descriptor: &[u8]) -> Vec<(u16, u16)> {
    let mut usages = Vec::new();
    let mut usage_page: u32 = 0;
    let mut local_usages: Vec<u32> = Vec::new();
    let mut index = 0usize;
    while index < descriptor.len() {
        let prefix = descriptor[index];
        index += 1;
        if prefix == 0xfe {
            // Long item: data size, long item tag, payload.
            if index + 2 > descriptor.len() {
                break;
            }
            let size = usize::from(descriptor[index]);
            index += 2 + size;
            continue;
        }
        let size = match prefix & 0x03 {
            0 => 0usize,
            1 => 1,
            2 => 2,
            _ => 4,
        };
        if index + size > descriptor.len() {
            break;
        }
        let mut value = 0u32;
        for offset in 0..size {
            value |= u32::from(descriptor[index + offset]) << (8 * offset);
        }
        index += size;
        let item_type = (prefix >> 2) & 0x03;
        let tag = prefix >> 4;
        match item_type {
            1 => {
                if tag == 0 {
                    usage_page = value;
                }
            }
            2 => {
                if tag == 0 {
                    local_usages.push(value);
                }
            }
            0 => {
                if tag == 0x0a {
                    let usage = local_usages.first().copied().unwrap_or(0);
                    let (page, id) = if usage > 0xffff {
                        ((usage >> 16) & 0xffff, usage & 0xffff)
                    } else {
                        (usage_page, usage)
                    };
                    usages.push((page as u16, id as u16));
                }
                local_usages.clear();
            }
            _ => {}
        }
    }
    usages
}

fn sysfs_descriptor_path(hidraw_path: &str) -> Option<PathBuf> {
    let name = Path::new(hidraw_path).file_name()?.to_str()?;
    Some(
        Path::new("/sys/class/hidraw")
            .join(name)
            .join("device/report_descriptor"),
    )
}

fn read_collection_usages(hidraw_path: &str) -> Vec<(u16, u16)> {
    let Some(path) = sysfs_descriptor_path(hidraw_path) else {
        return Vec::new();
    };
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    parse_collection_usages(&bytes)
}

fn display_usage(
    usages: &[(u16, u16)],
    manifest: Option<&CatalogEntry>,
    fallback: (u16, u16),
) -> (u16, u16) {
    if let Some(entry) = manifest {
        for filter in &entry.filters {
            if let (Some(page), Some(usage)) = (filter.usage_page, filter.usage)
                && usages.contains(&(page, usage))
            {
                return (page, usage);
            }
        }
    }
    usages
        .iter()
        .copied()
        .find(|(page, _)| *page == 0xff00)
        .or_else(|| usages.first().copied())
        .unwrap_or(fallback)
}

/// Enumerate Rapoo HID collections without opening any device.
pub fn enumerate() -> Result<Vec<EnumeratedDevice>> {
    let api = HidApi::new().map_err(hid_error)?;
    let mut devices = Vec::new();
    for device in api.device_list() {
        if device.vendor_id() != VENDOR_ID {
            continue;
        }
        let path = device.path().to_string_lossy().into_owned();
        let hidapi_usage = (device.usage_page(), device.usage());
        let descriptor_usages = read_collection_usages(&path);
        let usages = if descriptor_usages.is_empty() {
            vec![hidapi_usage]
        } else {
            descriptor_usages
        };
        let vendor_id = device.vendor_id();
        let product_id = device.product_id();
        let manifest = match_manifest_usages(vendor_id, product_id, &usages).cloned();
        let matched_default = manifest
            .as_ref()
            .is_some_and(|entry| is_supported_interface(entry, &usages));
        let (usage_page, usage) = display_usage(&usages, manifest.as_ref(), hidapi_usage);
        devices.push(EnumeratedDevice {
            path,
            vendor_id,
            product_id,
            product: device.product_string().unwrap_or("Rapoo device").to_owned(),
            usage_page,
            usage,
            interface_number: device.interface_number(),
            manifest,
            matched_default,
        });
    }
    devices.sort_by(|a, b| a.path.cmp(&b.path));
    devices.dedup_by(|a, b| a.path == b.path);
    Ok(devices)
}

/// Open the first supported device and read its snapshot (read-only).
pub fn open_first_supported() -> Result<DeviceSession<HidrawTransport>> {
    let devices = enumerate()?;
    if devices.is_empty() {
        return Err(Error::NotFound("no Rapoo HID device found".to_owned()));
    }
    let Some(index) = devices.iter().position(EnumeratedDevice::is_supported) else {
        let mut names: Vec<String> = devices
            .iter()
            .filter_map(|device| device.model().map(str::to_owned))
            .collect();
        names.sort();
        names.dedup();
        if names.is_empty() {
            return Err(Error::Unsupported(
                "Rapoo device found, but its interface did not match a catalog manifest".to_owned(),
            ));
        }
        return Err(Error::Unsupported(format!(
            "device found ({}) but this driver is not supported yet",
            names.join(", ")
        )));
    };
    DeviceSession::open_hidraw(&devices[index])
}

fn hid_error(error: hidapi::HidError) -> Error {
    match error {
        hidapi::HidError::IoError { error }
            if error.kind() == std::io::ErrorKind::PermissionDenied =>
        {
            Error::Transport(
                "permission denied opening the HID device (install a udev rule for 24ae devices)"
                    .to_owned(),
            )
        }
        other => Error::Transport(other.to_string()),
    }
}

/// `hidapi`-backed transport.
pub struct HidrawTransport {
    device: HidDevice,
    info: CoreDeviceInfo,
}

impl HidrawTransport {
    /// Open a HID collection by path. This does not send any report.
    pub fn open(path: &str, info: CoreDeviceInfo) -> Result<Self> {
        let api = HidApi::new().map_err(hid_error)?;
        let c_path = CString::new(path.as_bytes())
            .map_err(|_| Error::InvalidInput("HID path contains a NUL byte".to_owned()))?;
        let device = api.open_path(&c_path).map_err(hid_error)?;
        Ok(Self { device, info })
    }
}

impl HidTransport for HidrawTransport {
    fn info(&self) -> &CoreDeviceInfo {
        &self.info
    }

    fn send_output_report(&mut self, report_id: u8, data: &[u8]) -> Result<()> {
        let buffer = legacy_report(report_id, data)?;
        let written = self.device.write(&buffer).map_err(hid_error)?;
        if written != buffer.len() {
            return Err(Error::Transport(format!(
                "short output report write: {written}/{} bytes",
                buffer.len()
            )));
        }
        Ok(())
    }

    fn send_feature_report(&mut self, report_id: u8, data: &[u8]) -> Result<()> {
        let buffer = legacy_report(report_id, data)?;
        self.device.send_feature_report(&buffer).map_err(hid_error)
    }

    fn get_feature_report(&mut self, report_id: u8) -> Result<Vec<u8>> {
        let mut buffer = [0u8; LEGACY_REPORT_SIZE + 1];
        buffer[0] = report_id;
        let read = self
            .device
            .get_feature_report(&mut buffer)
            .map_err(hid_error)?;
        if read == 0 {
            return Err(Error::Transport("empty feature report reply".to_owned()));
        }
        Ok(buffer[..read.min(buffer.len())].to_vec())
    }

    fn read_input_report(&mut self, timeout_ms: u16) -> Result<Option<(u8, Vec<u8>)>> {
        let mut buffer = [0u8; 65];
        let read = self
            .device
            .read_timeout(&mut buffer, i32::from(timeout_ms))
            .map_err(hid_error)?;
        if read == 0 {
            return Ok(None);
        }
        let report_id = buffer[0];
        let end = read.min(buffer.len());
        Ok(Some((report_id, buffer[1..end].to_vec())))
    }
}

/// Result of an explicit apply operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplyReport {
    /// Number of register writes performed.
    pub changed: usize,
}

/// An opened Rapoo device session generic over the transport (for replay tests).
pub struct DeviceSession<T: HidTransport> {
    /// Discovery metadata.
    pub enumerated: EnumeratedDevice,
    /// Matched manifest.
    pub manifest: CatalogEntry,
    /// Connection mode.
    pub connection: Connection,
    /// Legacy link byte (`0xff` wired, `0xa5` receiver).
    pub link: u8,
    transport: T,
}

impl DeviceSession<HidrawTransport> {
    /// Open a real device by path.
    pub fn open_hidraw(enumerated: &EnumeratedDevice) -> Result<Self> {
        let manifest = enumerated.manifest.clone().ok_or_else(|| {
            Error::Unsupported("device did not match a catalog manifest".to_owned())
        })?;
        if !enumerated.matched_default {
            return Err(Error::Unsupported(
                "device interface does not match the manifest default filter".to_owned(),
            ));
        }
        if manifest.driver != "VT_nrf54L" {
            return Err(Error::Unsupported(format!(
                "driver {} is not supported yet",
                manifest.driver
            )));
        }
        let info = CoreDeviceInfo {
            vendor_id: enumerated.vendor_id,
            product_id: enumerated.product_id,
            product: enumerated.product.clone(),
            path: Some(enumerated.path.clone()),
            usage_page: enumerated.usage_page,
            usage: enumerated.usage,
        };
        let transport = HidrawTransport::open(&enumerated.path, info)?;
        let connection = detect_connection(enumerated, &manifest);
        let link = connection
            .link_byte()
            .ok_or_else(|| Error::Unsupported("unsupported connection type".to_owned()))?;
        Ok(Self {
            enumerated: enumerated.clone(),
            manifest,
            connection,
            link,
            transport,
        })
    }
}

const LEGACY_REPORT_SIZE: usize = 32;

fn legacy_report(report_id: u8, data: &[u8]) -> Result<Vec<u8>> {
    if data.len() > LEGACY_REPORT_SIZE {
        return Err(Error::InvalidInput(format!(
            "report 0x{report_id:02x} payload {} exceeds {LEGACY_REPORT_SIZE} bytes",
            data.len()
        )));
    }
    let mut buffer = vec![0u8; LEGACY_REPORT_SIZE + 1];
    buffer[0] = report_id;
    buffer[1..1 + data.len()].copy_from_slice(data);
    Ok(buffer)
}

fn detect_connection(enumerated: &EnumeratedDevice, manifest: &CatalogEntry) -> Connection {
    let receiver_pid = manifest.pids.get(1).copied();
    let product = enumerated.product.to_ascii_lowercase();
    if receiver_pid == Some(enumerated.product_id)
        || product.contains("receiver")
        || product.contains("dongle")
    {
        Connection::Wireless
    } else {
        Connection::Wired
    }
}

impl<T: HidTransport> DeviceSession<T> {
    /// Create a session from a custom transport (used by replay tests).
    pub fn from_transport(
        enumerated: EnumeratedDevice,
        manifest: CatalogEntry,
        connection: Connection,
        transport: T,
    ) -> Result<Self> {
        let link = connection
            .link_byte()
            .ok_or_else(|| Error::Unsupported("unsupported connection type".to_owned()))?;
        Ok(Self {
            enumerated,
            manifest,
            connection,
            link,
            transport,
        })
    }

    /// Mutable access to the transport (tests/diagnostics).
    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Read the current device state. Performs reads only.
    pub fn read_snapshot(&mut self) -> Result<DeviceSnapshot> {
        let link = self.link;
        let profile = {
            let mut client = LegacyClient::new(&mut self.transport);
            let block = client.read_direct(link, registers::REG_CONFIG_CURRENT as u16, 1)?;
            block.first().copied().unwrap_or(0).min(7)
        };

        let (dpi_x, dpi_y, active, enable_gear, perf, timing, firmware_version) = {
            let mut client = LegacyClient::new(&mut self.transport);
            let dpi_x = registers::decode_stage_list(&client.read_block(
                link,
                registers::profile_addr(profile, registers::OFFSET_DPI_X),
                14,
            )?);
            let dpi_y = registers::decode_stage_list(&client.read_block(
                link,
                registers::profile_addr(profile, registers::OFFSET_DPI_Y),
                14,
            )?);
            let active = client
                .read_block(
                    link,
                    registers::profile_addr(profile, registers::OFFSET_DPI_CUR),
                    1,
                )?
                .first()
                .copied()
                .unwrap_or(0);
            let enable_gear = client
                .read_block(
                    link,
                    registers::profile_addr(profile, registers::OFFSET_DPI_ENABLE_GEAR),
                    1,
                )?
                .first()
                .copied()
                .unwrap_or(0);
            let perf = client.read_block(
                link,
                registers::profile_addr(profile, registers::OFFSET_REPORT_RATE),
                6,
            )?;
            let timing = client.read_block(
                link,
                registers::profile_addr(profile, registers::OFFSET_DOWNDELAY),
                6,
            )?;
            let firmware = client
                .read_firmware_version(link)
                .unwrap_or_else(|_| "Unknown".to_owned());
            (dpi_x, dpi_y, active, enable_gear, perf, timing, firmware)
        };

        let enabled_count = (usize::from(enable_gear) + 1).clamp(1, registers::DPI_STAGE_COUNT);
        let stages: Vec<DpiStage> = (0..enabled_count)
            .map(|index| DpiStage {
                x: u32::from(dpi_x.get(index).copied().unwrap_or(0)),
                y: u32::from(dpi_y.get(index).copied().unwrap_or(0)),
            })
            .collect();
        let active_index = (usize::from(active)).min(stages.len().saturating_sub(1));

        let polling_hz = registers::polling_hz_from_code(perf[0]).unwrap_or(1000);
        let motion_sync = perf.get(5).copied().unwrap_or(0) != 0;
        let (angle_snap, ripple_control) =
            registers::decode_correction_flags(timing.get(3).copied().unwrap_or(0));
        let debounce_ms = u16::from(timing[0]).min(32);
        let raw_sleep = u16::from(timing[2]);
        let sleep_minutes = if (5..=120).contains(&raw_sleep) {
            raw_sleep
        } else {
            10
        };

        let telemetry = self.poll_telemetry(180).unwrap_or(None);
        let battery = telemetry
            .as_ref()
            .map(|value| value.battery_percent)
            .unwrap_or(0);
        let charging = telemetry
            .as_ref()
            .map(|value| {
                matches!(value.battery_status, 2 | 3) || self.connection == Connection::Wired
            })
            .unwrap_or(self.connection == Connection::Wired);

        Ok(DeviceSnapshot {
            name: self.manifest.model.clone(),
            model: self.manifest.model.clone(),
            kind: self.manifest.kind,
            connection: self.connection,
            vid: self.enumerated.vendor_id,
            pid: self.enumerated.product_id,
            driver: self.manifest.driver.clone(),
            battery,
            charging,
            profile_index: profile,
            dpi: DpiState {
                stages,
                active: active_index,
            },
            performance: PerformanceState {
                polling_hz,
                motion_sync,
                ripple_control,
                angle_snap,
                debounce_ms,
                sleep_minutes,
            },
            lighting: LightingState::default(),
            buttons: default_buttons(),
            firmware: FirmwareState {
                current: firmware_version,
                latest: None,
                update_supported: false,
                note: "Firmware updates are not available in this build.".to_owned(),
            },
            mocked: false,
        })
    }

    /// Wait briefly for input report `0x07` telemetry.
    pub fn poll_telemetry(&mut self, timeout_ms: u16) -> Result<Option<MouseTelemetry>> {
        for _ in 0..3 {
            match self.transport.read_input_report(timeout_ms)? {
                Some((legacy::INPUT_REPORT_ID, data)) => {
                    return Ok(parse_mouse_telemetry(&data));
                }
                Some(_) => continue,
                None => return Ok(None),
            }
        }
        Ok(None)
    }

    /// Apply explicit changes from `target` relative to `current`.
    ///
    /// Only supported registers are written; every write is followed by a
    /// read-back comparison. The caller must save a backup and require explicit
    /// user confirmation before invoking this.
    pub fn apply_changes(
        &mut self,
        current: &DeviceSnapshot,
        target: &DeviceSnapshot,
    ) -> Result<ApplyReport> {
        if self.manifest.driver != "VT_nrf54L" {
            return Err(Error::Unsupported(format!(
                "driver {} is not supported for writes",
                self.manifest.driver
            )));
        }
        if target.buttons != current.buttons || target.lighting != current.lighting {
            return Err(Error::Unsupported(
                "button and lighting changes are not supported for this device yet".to_owned(),
            ));
        }
        if target.profile_index != current.profile_index
            && (target.dpi != current.dpi || target.performance != current.performance)
        {
            return Err(Error::InvalidInput(
                "switch profile first, then adjust settings".to_owned(),
            ));
        }

        let link = self.link;
        let mut changed = 0usize;
        let mut client = LegacyClient::new(&mut self.transport);

        if target.profile_index != current.profile_index {
            registers::validate_profile(target.profile_index)?;
            let value = target.profile_index;
            client.write_block(link, registers::REG_CONFIG_CURRENT, &[value, value])?;
            let read_back = client.read_direct(link, registers::REG_CONFIG_CURRENT as u16, 1)?;
            if read_back.first() != Some(&value) {
                return Err(Error::Protocol(
                    "profile switch read-back mismatch".to_owned(),
                ));
            }
            return Ok(ApplyReport { changed: 1 });
        }

        let profile = target.profile_index.min(7);
        let current_x: Vec<u16> = current.dpi.stages.iter().map(|s| s.x as u16).collect();
        let current_y: Vec<u16> = current.dpi.stages.iter().map(|s| s.y as u16).collect();
        let mut target_x: Vec<u16> = current_x.clone();
        let mut target_y: Vec<u16> = current_y.clone();
        for (index, stage) in target.dpi.stages.iter().enumerate() {
            if index >= registers::DPI_STAGE_COUNT {
                break;
            }
            target_x[index] = stage.x as u16;
            target_y[index] = stage.y as u16;
        }
        for value in target_x.iter().chain(target_y.iter()) {
            if *value != 0 {
                registers::validate_dpi(*value)?;
            }
        }
        let current_x_bytes = registers::encode_stage_list(&current_x);
        let current_y_bytes = registers::encode_stage_list(&current_y);
        let target_x_bytes = registers::encode_stage_list(&target_x);
        let target_y_bytes = registers::encode_stage_list(&target_y);

        if target_x_bytes != current_x_bytes {
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_DPI_X),
                &target_x_bytes,
            )?;
            changed += 1;
        }
        if target_y_bytes != current_y_bytes {
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_DPI_Y),
                &target_y_bytes,
            )?;
            changed += 1;
        }
        if target.dpi.active != current.dpi.active {
            let active = u8::try_from(target.dpi.active)
                .map_err(|_| Error::InvalidInput("DPI stage index too large".to_owned()))?;
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_DPI_CUR),
                &[active],
            )?;
            changed += 1;
        }

        if target.performance.polling_hz != current.performance.polling_hz {
            let code = registers::polling_code_from_hz(target.performance.polling_hz)
                .ok_or_else(|| Error::InvalidInput("unsupported polling rate".to_owned()))?;
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_REPORT_RATE),
                &[code],
            )?;
            changed += 1;
        }
        if target.performance.motion_sync != current.performance.motion_sync {
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_MOTION),
                &[u8::from(target.performance.motion_sync)],
            )?;
            changed += 1;
        }
        if target.performance.angle_snap != current.performance.angle_snap
            || target.performance.ripple_control != current.performance.ripple_control
        {
            let flags = registers::encode_correction_flags(
                target.performance.angle_snap,
                target.performance.ripple_control,
            );
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_LINEAR_RIPPLE),
                &[flags],
            )?;
            changed += 1;
        }
        if target.performance.debounce_ms != current.performance.debounce_ms {
            let value = u8::try_from(target.performance.debounce_ms).map_err(|_| {
                Error::InvalidInput("debounce value must be between 0 and 255".to_owned())
            })?;
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_DOWNDELAY),
                &[value],
            )?;
            changed += 1;
        }
        if target.performance.sleep_minutes != current.performance.sleep_minutes {
            let value = target.performance.sleep_minutes;
            if !(5..=120).contains(&value) {
                return Err(Error::InvalidInput(format!(
                    "sleep timeout {value} min outside 5..=120"
                )));
            }
            let value = u8::try_from(value)
                .map_err(|_| Error::InvalidInput("sleep timeout too large".to_owned()))?;
            write_verified(
                &mut client,
                link,
                registers::profile_addr(profile, registers::OFFSET_SLEEPTIME),
                &[value],
            )?;
            changed += 1;
        }

        Ok(ApplyReport { changed })
    }
}

fn write_verified<T: HidTransport>(
    client: &mut LegacyClient<'_, T>,
    link: u8,
    address: u32,
    data: &[u8],
) -> Result<()> {
    client.write_block(link, address, data)?;
    let read_back = client.read_block(link, address, data.len() as u8)?;
    if read_back != data {
        return Err(Error::Protocol(format!(
            "read-back mismatch at 0x{address:04x}: wrote {data:02x?}, read {read_back:02x?}"
        )));
    }
    Ok(())
}

/// Save a JSON backup of the current snapshot before writing.
pub fn backup_snapshot(snapshot: &DeviceSnapshot) -> Result<PathBuf> {
    let root = if let Some(value) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(value).join("rapoo-linux")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".local/share/rapoo-linux")
    } else {
        PathBuf::from(".rapoo-linux-data")
    };
    let dir = root.join("backups");
    std::fs::create_dir_all(&dir)
        .map_err(|error| Error::Transport(format!("could not create backup directory: {error}")))?;
    let safe_model: String = snapshot
        .model
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("{safe_model}-{timestamp}.json"));
    let json = serde_json::to_string_pretty(snapshot)?;
    std::fs::write(&path, json)
        .map_err(|error| Error::Transport(format!("could not write backup: {error}")))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rapoo_core::model::DeviceKind;
    use rapoo_core::protocol::legacy::ACK_OK;
    use rapoo_core::transport::ReplayTransport;

    fn reply(data: &[u8]) -> Vec<u8> {
        let mut out = vec![ACK_OK, 0xa4, data.len() as u8, 0];
        out.extend_from_slice(data);
        out
    }

    fn sample_manifest() -> CatalogEntry {
        Catalog::global()
            .find("VT9 MAX V2")
            .expect("VT9 MAX V2")
            .clone()
    }

    fn sample_enumerated() -> EnumeratedDevice {
        EnumeratedDevice {
            path: "/dev/hidraw-test".to_owned(),
            vendor_id: VENDOR_ID,
            product_id: 0x1b08,
            product: "Rapoo Receiver".to_owned(),
            usage_page: 0xff00,
            usage: 2,
            interface_number: 0,
            manifest: Some(sample_manifest()),
            matched_default: true,
        }
    }

    fn sample_transport() -> ReplayTransport {
        let mut transport = ReplayTransport::new(CoreDeviceInfo::default());
        // config current = 0
        transport.push_feature_reply(reply(&[0]));
        // DPI X (7 stages)
        transport.push_feature_reply(reply(&registers::encode_stage_list(&[
            400, 800, 1600, 3200, 6400, 26000, 0,
        ])));
        // DPI Y
        transport.push_feature_reply(reply(&registers::encode_stage_list(&[
            400, 800, 1600, 3200, 6400, 26000, 0,
        ])));
        // active stage = 2
        transport.push_feature_reply(reply(&[2]));
        // enable gear = 5 (six stages enabled)
        transport.push_feature_reply(reply(&[5]));
        // report rate block: 130 (4000 Hz), scan, ?, ?, silent, motion sync
        transport.push_feature_reply(reply(&[130, 0, 0, 0, 0, 1]));
        // timing block: debounce 8, release 8, sleep 10, flags 2 (ripple), angle, glass
        transport.push_feature_reply(reply(&[8, 8, 10, 2, 0, 0]));
        // firmware version 102 -> 1.2
        let mut fw = vec![0u8; 16];
        fw[0] = ACK_OK;
        fw[1..5].copy_from_slice(&102u32.to_le_bytes());
        transport.push_feature_reply(fw);
        // input report 7 telemetry
        let mut telemetry = vec![0u8; 20];
        telemetry[1] = 2;
        telemetry[2..4].copy_from_slice(&1600u16.to_le_bytes());
        telemetry[4..6].copy_from_slice(&1600u16.to_le_bytes());
        telemetry[6] = 1;
        telemetry[7] = 87;
        transport.push_input_report(legacy::INPUT_REPORT_ID, telemetry);
        transport
    }

    #[test]
    fn manifest_matching_requires_usage_filter() {
        let entry = match_manifest(VENDOR_ID, 0x1b08, 0xff00, 2).expect("match");
        assert_eq!(entry.model, "VT9 MAX V2");
        assert!(match_manifest(VENDOR_ID, 0x1b08, 0x0001, 0).is_none());
    }

    #[test]
    fn vt2_vendor_collection_matches_default_interface() {
        let entry = match_manifest(VENDOR_ID, 0x1422, 0xff00, 1).expect("VT2 match");
        assert_eq!(entry.model, "VT2");
        assert_eq!(entry.driver, "VT_nrf54L");
        let keyboard_interface = [(0x0001, 0x0006)];
        let config_interface = [(0xff00, 0x0002), (0xff00, 0x000e), (0xff00, 0x000f)];
        let firmware_interface = [(0xff00, 0x0001)];
        assert!(!is_supported_interface(entry, &keyboard_interface));
        assert!(!is_supported_interface(entry, &firmware_interface));
        assert!(is_supported_interface(entry, &config_interface));
    }

    #[test]
    fn descriptor_parser_finds_vendor_collections() {
        // Tail of the real VT2 receiver interface 1 descriptor (vendor
        // collections with usages 0x0e, 0x0f, 0x10, 0x11, 0x02, 0x12).
        let descriptor = [
            0x06, 0x00, 0xff, 0x09, 0x0e, 0xa1, 0x01, 0x85, 0x06, 0x75, 0x08, 0x95, 0x20, 0x15,
            0x00, 0x26, 0xff, 0x00, 0x09, 0x01, 0x81, 0x00, 0x09, 0x01, 0x91, 0x00, 0xc0, 0x06,
            0x00, 0xff, 0x09, 0x0f, 0xa1, 0x01, 0x85, 0x08, 0x75, 0x08, 0x95, 0x20, 0x15, 0x00,
            0x25, 0xff, 0x09, 0x03, 0xb1, 0x02, 0xc0, 0x06, 0x00, 0xff, 0x09, 0x02, 0xa1, 0x01,
            0x85, 0x07, 0x75, 0x08, 0x95, 0x12, 0x15, 0x00, 0x26, 0xff, 0x00, 0x09, 0x02, 0x81,
            0x00, 0x09, 0x02, 0x91, 0x00, 0xc0,
        ];
        let usages = parse_collection_usages(&descriptor);
        assert!(usages.contains(&(0xff00, 0x000e)));
        assert!(usages.contains(&(0xff00, 0x000f)));
        assert!(usages.contains(&(0xff00, 0x0002)));
        assert_eq!(
            match_manifest_usages(VENDOR_ID, 0x1422, &usages).map(|e| e.model.as_str()),
            Some("VT2")
        );
    }

    #[test]
    fn read_snapshot_parses_registers_and_telemetry() {
        let transport = sample_transport();
        let mut session = DeviceSession::from_transport(
            sample_enumerated(),
            sample_manifest(),
            Connection::Wireless,
            transport,
        )
        .expect("session");
        let snapshot = session.read_snapshot().expect("snapshot");
        assert!(!snapshot.mocked);
        assert_eq!(snapshot.model, "VT9 MAX V2");
        assert_eq!(snapshot.connection, Connection::Wireless);
        assert_eq!(snapshot.battery, 87);
        assert_eq!(snapshot.profile_index, 0);
        assert_eq!(snapshot.dpi.active, 2);
        assert_eq!(snapshot.dpi.stages[2].x, 1600);
        assert_eq!(snapshot.performance.polling_hz, 4000);
        assert!(snapshot.performance.motion_sync);
        assert!(!snapshot.performance.angle_snap);
        assert!(snapshot.performance.ripple_control);
        assert_eq!(snapshot.performance.debounce_ms, 8);
        assert_eq!(snapshot.performance.sleep_minutes, 10);
        assert_eq!(snapshot.firmware.current, "1.2");
    }

    #[test]
    fn apply_writes_only_changed_register_and_verifies() {
        let mut transport = ReplayTransport::new(CoreDeviceInfo::default());
        // write ack
        transport.push_feature_reply(reply(&[]));
        // read-back value
        transport.push_feature_reply(reply(&[
            registers::polling_code_from_hz(8000).expect("code")
        ]));
        let mut session = DeviceSession::from_transport(
            sample_enumerated(),
            sample_manifest(),
            Connection::Wired,
            transport,
        )
        .expect("session");
        let current = DeviceSnapshot {
            name: "VT9 MAX V2".to_owned(),
            model: "VT9 MAX V2".to_owned(),
            kind: DeviceKind::Mouse,
            connection: Connection::Wired,
            vid: VENDOR_ID,
            pid: 0x1b08,
            driver: "VT_nrf54L".to_owned(),
            battery: 80,
            charging: true,
            profile_index: 0,
            dpi: DpiState {
                stages: vec![DpiStage { x: 800, y: 800 }],
                active: 0,
            },
            performance: PerformanceState {
                polling_hz: 4000,
                motion_sync: true,
                ripple_control: false,
                angle_snap: false,
                debounce_ms: 8,
                sleep_minutes: 10,
            },
            lighting: LightingState::default(),
            buttons: default_buttons(),
            firmware: FirmwareState::default(),
            mocked: false,
        };
        let mut target = current.clone();
        target.performance.polling_hz = 8000;
        let report = session.apply_changes(&current, &target).expect("apply");
        assert_eq!(report.changed, 1);
        let (report_id, payload) = &session.transport_mut().outputs[0];
        assert_eq!(*report_id, legacy::OUTPUT_REPORT_ID);
        assert_eq!(payload, &vec![0xff, 0xa5, 1, 0x80, 0x08, 0, 0, 129]);
        assert_eq!(session.transport_mut().features.len(), 0);
    }
}
