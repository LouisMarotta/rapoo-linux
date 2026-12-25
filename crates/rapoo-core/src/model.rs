//! Domain types shared between the CLI and the GUI.

use serde::{Deserialize, Serialize};

/// Kind of peripheral described by a manifest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceKind {
    /// Mouse.
    Mouse,
    /// Keyboard.
    Keyboard,
    /// Charging dock / base station.
    Base,
    /// Standalone receiver.
    Dongle,
    /// Unrecognised kind.
    #[default]
    Unknown,
}

impl DeviceKind {
    /// Parse a manifest `type` string.
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "mouse" => Self::Mouse,
            "keyboard" => Self::Keyboard,
            "base" => Self::Base,
            "dongle" => Self::Dongle,
            _ => Self::Unknown,
        }
    }

    /// Lowercase label used in the UI and CLI.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mouse => "mouse",
            Self::Keyboard => "keyboard",
            Self::Base => "base",
            Self::Dongle => "dongle",
            Self::Unknown => "unknown",
        }
    }
}

/// How the peripheral is attached.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    /// Wired USB connection (`0xff` link byte in the legacy frame).
    Wired,
    /// 2.4 GHz receiver (`0xa5` link byte in the legacy frame).
    Wireless,
    /// Bluetooth link.
    Bluetooth,
    /// Demo/mock device; no hardware is involved.
    #[default]
    Demo,
}

impl Connection {
    /// Legacy link byte used in output report `0x06`.
    pub const fn link_byte(self) -> Option<u8> {
        match self {
            Self::Wired => Some(0xFF),
            Self::Wireless => Some(0xA5),
            Self::Bluetooth | Self::Demo => None,
        }
    }

    /// Human readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wired => "USB wired",
            Self::Wireless => "2.4 GHz receiver",
            Self::Bluetooth => "Bluetooth",
            Self::Demo => "Mock (no hardware)",
        }
    }
}

/// One DPI stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    /// Horizontal CPI.
    pub x: u32,
    /// Vertical CPI.
    pub y: u32,
}

/// DPI state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiState {
    /// Ordered stages; the official software supports up to seven.
    pub stages: Vec<DpiStage>,
    /// Zero-based selected stage.
    pub active: usize,
}

impl Default for DpiState {
    fn default() -> Self {
        Self {
            stages: vec![
                DpiStage { x: 400, y: 400 },
                DpiStage { x: 800, y: 800 },
                DpiStage { x: 1600, y: 1600 },
                DpiStage { x: 3200, y: 3200 },
                DpiStage { x: 6400, y: 6400 },
                DpiStage { x: 26000, y: 26000 },
            ],
            active: 2,
        }
    }
}

/// Performance-related settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerformanceState {
    /// Polling rate in Hz.
    pub polling_hz: u32,
    /// Motion sync.
    pub motion_sync: bool,
    /// Ripple control (smoothing).
    pub ripple_control: bool,
    /// Angle snapping.
    pub angle_snap: bool,
    /// Press/release debounce in ms.
    pub debounce_ms: u16,
    /// Wireless sleep timeout in minutes.
    pub sleep_minutes: u16,
}

impl Default for PerformanceState {
    fn default() -> Self {
        Self {
            polling_hz: 4000,
            motion_sync: true,
            ripple_control: false,
            angle_snap: false,
            debounce_ms: 8,
            sleep_minutes: 10,
        }
    }
}

/// Lighting effect family.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LightEffect {
    /// Lighting off.
    Off,
    /// Solid colour.
    #[default]
    Static,
    /// Breathing pulse.
    Breath,
    /// Rainbow cycle.
    Rainbow,
    /// Directional wave.
    Wave,
    /// Reactive ripple.
    Ripple,
}

impl LightEffect {
    /// Stable lowercase identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Static => "static",
            Self::Breath => "breath",
            Self::Rainbow => "rainbow",
            Self::Wave => "wave",
            Self::Ripple => "ripple",
        }
    }

    /// Human readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Static => "Static",
            Self::Breath => "Breath",
            Self::Rainbow => "Rainbow",
            Self::Wave => "Wave",
            Self::Ripple => "Ripple",
        }
    }
}

/// Lighting state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightingState {
    /// Current effect.
    pub effect: LightEffect,
    /// Primary colour as `#rrggbb`.
    pub color: String,
    /// Brightness from 0 to 100.
    pub brightness: u8,
    /// Effect speed from 0 to 100.
    pub speed: u8,
}

impl Default for LightingState {
    fn default() -> Self {
        Self {
            effect: LightEffect::Static,
            color: "#7c5cff".to_owned(),
            brightness: 70,
            speed: 50,
        }
    }
}

/// A remappable physical button.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonBinding {
    /// Stable slot index in the device layout.
    pub index: u8,
    /// Physical button label.
    pub name: String,
    /// Assigned action identifier.
    pub action: String,
}

/// Firmware metadata shown on the firmware page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirmwareState {
    /// Installed firmware version.
    pub current: String,
    /// Latest known version; `None` in offline builds.
    pub latest: Option<String>,
    /// Whether an update mechanism is described by the manifest.
    pub update_supported: bool,
    /// Last check description without performing any network I/O.
    pub note: String,
}

impl Default for FirmwareState {
    fn default() -> Self {
        Self {
            current: "1.0.2".to_owned(),
            latest: None,
            update_supported: true,
            note: "Offline by design — updates are disabled in the demo build.".to_owned(),
        }
    }
}

/// Complete in-memory snapshot of a device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    /// Advertised product name.
    pub name: String,
    /// Manifest model string.
    pub model: String,
    /// Device kind.
    pub kind: DeviceKind,
    /// Connection type.
    pub connection: Connection,
    /// USB vendor ID.
    pub vid: u16,
    /// Active USB product ID.
    pub pid: u16,
    /// Driver name from the manifest (`VT_nrf54L`, `TelinkKeyboard`, ...).
    pub driver: String,
    /// Battery percentage, 0-100.
    pub battery: u8,
    /// Whether the battery is charging.
    pub charging: bool,
    /// Active onboard profile index (zero-based).
    pub profile_index: u8,
    /// DPI state.
    pub dpi: DpiState,
    /// Performance settings.
    pub performance: PerformanceState,
    /// Lighting settings.
    pub lighting: LightingState,
    /// Button bindings.
    pub buttons: Vec<ButtonBinding>,
    /// Firmware information.
    pub firmware: FirmwareState,
    /// True when this snapshot did not come from hardware.
    pub mocked: bool,
}

impl DeviceSnapshot {
    /// Battery state label used by the UI.
    pub const fn battery_label(&self) -> &'static str {
        if self.charging {
            "Charging"
        } else {
            "Discharging"
        }
    }
}
