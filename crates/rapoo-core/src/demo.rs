//! Deterministic in-memory demo device.
//!
//! The demo backend exists so the CLI and GUI can be developed and tested
//! without ever opening a real HID node. All mutations stay in process memory
//! and are clearly marked with `mocked: true` in [`DeviceSnapshot`].

use crate::catalog::Catalog;
use crate::error::{Error, Result};
use crate::model::{
    ButtonBinding, Connection, DeviceKind, DeviceSnapshot, DpiStage, DpiState, FirmwareState,
    LightEffect, LightingState, PerformanceState,
};

/// Polling rates accepted by the demo validation, mirroring the vendor UI.
pub const POLLING_RATES: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

/// DPI floor for the demo device.
pub const MIN_DPI: u32 = 100;
/// DPI ceiling for the demo device family.
pub const MAX_DPI: u32 = 26000;

/// A mutable mock device backed by a [`DeviceSnapshot`].
#[derive(Clone, Debug)]
pub struct DemoDevice {
    snapshot: DeviceSnapshot,
}

impl Default for DemoDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoDevice {
    /// Wrap an existing snapshot (used for real devices as an editable draft).
    pub fn from_snapshot(snapshot: DeviceSnapshot) -> Self {
        Self { snapshot }
    }

    /// Build the standard demo device (`VT9 MAX V2`, receiver PID `0x1b08`).
    pub fn new() -> Self {
        let (model, vid, pid, driver) = Catalog::global()
            .find("VT9 MAX V2")
            .map(|entry| {
                (
                    entry.model.clone(),
                    entry.vid,
                    *entry.pids.get(1).unwrap_or(&entry.current_pid),
                    entry.driver.clone(),
                )
            })
            .unwrap_or_else(|| {
                (
                    "VT9 MAX V2".to_owned(),
                    0x24AE,
                    0x1B08,
                    "VT_nrf54L".to_owned(),
                )
            });

        let snapshot = DeviceSnapshot {
            name: format!("{model} (Demo)"),
            model,
            kind: DeviceKind::Mouse,
            connection: Connection::Demo,
            vid,
            pid,
            driver,
            battery: 87,
            charging: false,
            profile_index: 0,
            dpi: DpiState::default(),
            performance: PerformanceState::default(),
            lighting: LightingState::default(),
            buttons: default_buttons(),
            firmware: FirmwareState::default(),
            mocked: true,
        };
        Self { snapshot }
    }

    /// Immutable view of the mock device.
    pub fn snapshot(&self) -> &DeviceSnapshot {
        &self.snapshot
    }

    /// Mutable view for the UI's in-memory editing.
    pub fn snapshot_mut(&mut self) -> &mut DeviceSnapshot {
        &mut self.snapshot
    }

    /// Select the active DPI stage.
    pub fn set_active_stage(&mut self, stage: usize) -> Result<()> {
        if stage >= self.snapshot.dpi.stages.len() {
            return Err(Error::InvalidInput(format!(
                "DPI stage index {stage} is out of range (0..{})",
                self.snapshot.dpi.stages.len()
            )));
        }
        self.snapshot.dpi.active = stage;
        Ok(())
    }

    /// Update an existing DPI stage.
    pub fn set_dpi_stage(&mut self, stage: usize, x: u32, y: u32) -> Result<()> {
        if stage >= self.snapshot.dpi.stages.len() {
            return Err(Error::InvalidInput(format!(
                "DPI stage index {stage} is out of range"
            )));
        }
        for (axis, value) in [("x", x), ("y", y)] {
            if !(MIN_DPI..=MAX_DPI).contains(&value) {
                return Err(Error::InvalidInput(format!(
                    "DPI {axis}={value} outside {MIN_DPI}..={MAX_DPI}"
                )));
            }
        }
        self.snapshot.dpi.stages[stage] = DpiStage { x, y };
        Ok(())
    }

    /// Update performance settings with validation.
    pub fn set_polling_rate(&mut self, hz: u32) -> Result<()> {
        if !POLLING_RATES.contains(&hz) {
            return Err(Error::InvalidInput(format!(
                "polling rate {hz} Hz is not one of {POLLING_RATES:?}"
            )));
        }
        self.snapshot.performance.polling_hz = hz;
        Ok(())
    }

    /// Set debounce in milliseconds (0..=32 in the vendor UI).
    pub fn set_debounce(&mut self, ms: u16) -> Result<()> {
        if ms > 32 {
            return Err(Error::InvalidInput(format!(
                "debounce {ms} ms exceeds 32 ms"
            )));
        }
        self.snapshot.performance.debounce_ms = ms;
        Ok(())
    }

    /// Set sleep timeout in minutes (5..=120, matching the vendor UI).
    pub fn set_sleep_minutes(&mut self, minutes: u16) -> Result<()> {
        if !(5..=120).contains(&minutes) {
            return Err(Error::InvalidInput(format!(
                "sleep timeout {minutes} min outside 5..=120"
            )));
        }
        self.snapshot.performance.sleep_minutes = minutes;
        Ok(())
    }

    /// Toggle motion sync.
    pub fn set_motion_sync(&mut self, enabled: bool) {
        self.snapshot.performance.motion_sync = enabled;
    }

    /// Toggle ripple control.
    pub fn set_ripple_control(&mut self, enabled: bool) {
        self.snapshot.performance.ripple_control = enabled;
    }

    /// Toggle angle snapping.
    pub fn set_angle_snap(&mut self, enabled: bool) {
        self.snapshot.performance.angle_snap = enabled;
    }

    /// Set lighting effect.
    pub fn set_light_effect(&mut self, effect: LightEffect) {
        self.snapshot.lighting.effect = effect;
    }

    /// Set lighting colour, validating `#rrggbb`.
    pub fn set_light_color(&mut self, color: &str) -> Result<()> {
        let parsed = parse_hex_color(color)
            .ok_or_else(|| Error::InvalidInput(format!("invalid colour {color:?}; use #rrggbb")))?;
        self.snapshot.lighting.color =
            format!("#{:02x}{:02x}{:02x}", parsed[0], parsed[1], parsed[2]);
        Ok(())
    }

    /// Set brightness (0..=100).
    pub fn set_brightness(&mut self, brightness: u8) -> Result<()> {
        if brightness > 100 {
            return Err(Error::InvalidInput(format!(
                "brightness {brightness} exceeds 100"
            )));
        }
        self.snapshot.lighting.brightness = brightness;
        Ok(())
    }

    /// Set effect speed (0..=100).
    pub fn set_speed(&mut self, speed: u8) -> Result<()> {
        if speed > 100 {
            return Err(Error::InvalidInput(format!("speed {speed} exceeds 100")));
        }
        self.snapshot.lighting.speed = speed;
        Ok(())
    }

    /// Assign an action to a button slot.
    pub fn set_button_action(&mut self, index: u8, action: &str) -> Result<()> {
        let action = action.trim();
        if action.is_empty() {
            return Err(Error::InvalidInput(
                "button action must not be empty".to_owned(),
            ));
        }
        let binding = self
            .snapshot
            .buttons
            .iter_mut()
            .find(|button| button.index == index)
            .ok_or_else(|| Error::NotFound(format!("button slot {index}")))?;
        binding.action = action.to_owned();
        Ok(())
    }

    /// Select an onboard profile slot (0..=7).
    pub fn set_profile(&mut self, profile: u8) -> Result<()> {
        if profile > 7 {
            return Err(Error::InvalidInput(format!(
                "profile index {profile} outside 0..=7"
            )));
        }
        self.snapshot.profile_index = profile;
        Ok(())
    }
}

/// Parse `#rrggbb` or `rrggbb`.
pub fn parse_hex_color(input: &str) -> Option<[u8; 3]> {
    let text = input.trim().strip_prefix('#').unwrap_or(input.trim());
    if text.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(text, 16).ok()?;
    Some([
        ((value >> 16) & 0xFF) as u8,
        ((value >> 8) & 0xFF) as u8,
        (value & 0xFF) as u8,
    ])
}

/// Default button labels used for demo and real-device placeholders.
pub fn default_buttons() -> Vec<ButtonBinding> {
    [
        (0, "Left click", "Left click"),
        (1, "Right click", "Right click"),
        (2, "Middle click", "Middle click"),
        (3, "Back", "Back"),
        (4, "Forward", "Forward"),
        (5, "DPI +", "DPI +"),
        (6, "DPI -", "DPI -"),
        (7, "Fire", "Fire"),
    ]
    .into_iter()
    .map(|(index, name, action)| ButtonBinding {
        index,
        name: name.to_owned(),
        action: action.to_owned(),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_is_mocked_and_validated() {
        let mut demo = DemoDevice::new();
        assert!(demo.snapshot().mocked);
        assert_eq!(demo.snapshot().vid, 0x24AE);
        assert!(demo.set_polling_rate(500).is_ok());
        assert!(demo.set_polling_rate(123).is_err());
        assert!(demo.set_dpi_stage(0, 50, 400).is_err());
        assert!(demo.set_dpi_stage(0, 3200, 3200).is_ok());
        assert!(demo.set_light_color("#A1b2C3").is_ok());
        assert_eq!(demo.snapshot().lighting.color, "#a1b2c3");
        assert!(demo.set_light_color("nope").is_err());
    }

    #[test]
    fn demo_button_assignment() {
        let mut demo = DemoDevice::new();
        assert!(demo.set_button_action(7, "Copy").is_ok());
        assert!(demo.set_button_action(99, "Copy").is_err());
        assert!(demo.set_button_action(0, "  ").is_err());
    }
}
