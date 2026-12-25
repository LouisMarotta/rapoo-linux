//! Application state, action loop and eframe integration.

use std::time::{Duration, Instant};

use eframe::egui::{self, Frame, Margin};
use rapoo_core::demo::DemoDevice;
use rapoo_core::model::{DeviceSnapshot, LightEffect};
use rapoo_hidraw::{DeviceSession, HidrawTransport};

use crate::textures::DeviceTextures;
use crate::theme::{self, Palette, ThemeMode};
use crate::views;

/// Top-level page in the native shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Device configuration.
    Device,
    /// App settings.
    Settings,
}

/// Device page sections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceTab {
    /// DPI stages.
    Dpi,
    /// Polling, sensor and power settings.
    Performance,
    /// Button assignments.
    Buttons,
    /// Lighting effects.
    Lighting,
    /// Firmware information.
    Firmware,
    /// Device information and profile slots.
    Device,
}

impl DeviceTab {
    /// Parse a startup tab name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dpi" => Some(Self::Dpi),
            "performance" | "perf" => Some(Self::Performance),
            "buttons" | "keys" => Some(Self::Buttons),
            "lighting" | "light" => Some(Self::Lighting),
            "firmware" => Some(Self::Firmware),
            "device" | "settings" => Some(Self::Device),
            _ => None,
        }
    }
}

/// Startup options parsed by `main`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Startup {
    /// Initial page.
    pub page: Option<Page>,
    /// Initial device tab.
    pub tab: Option<DeviceTab>,
    /// Initial theme.
    pub theme: Option<ThemeMode>,
    /// Force the in-memory demo device and do not touch hardware.
    pub demo: bool,
}

/// All mutable UI state.
pub struct AppState {
    /// Current top-level page.
    pub page: Page,
    /// Current device tab.
    pub tab: DeviceTab,
    /// Appearance mode.
    pub theme: ThemeMode,
    /// Editable draft snapshot.
    pub device: DemoDevice,
    /// Last applied/read device snapshot.
    pub applied: DeviceSnapshot,
    /// Real hidraw session when a supported device was opened.
    pub real: Option<DeviceSession<HidrawTransport>>,
    /// Why the app is in demo mode (tooltip text).
    pub demo_reason: String,
    /// Whether the confirmation dialog for Apply is open.
    pub pending_apply: bool,
    /// Last apply/discard message.
    pub status: Option<String>,
    /// Selected button slot on the Buttons tab.
    pub selected_button: u8,
    /// Cached device images loaded into egui textures.
    pub textures: DeviceTextures,
    /// Last time input telemetry was polled from a real device.
    pub last_battery_poll: Instant,
}

impl AppState {
    /// Build state from startup flags.
    pub fn new(startup: Startup) -> Self {
        let device = DemoDevice::new();
        let applied = device.snapshot().clone();
        Self {
            page: startup.page.unwrap_or(Page::Device),
            tab: startup.tab.unwrap_or(DeviceTab::Dpi),
            theme: startup.theme.unwrap_or(ThemeMode::Light),
            device,
            applied,
            real: None,
            demo_reason: if startup.demo {
                "Demo mode was requested with --demo.".to_owned()
            } else {
                "No supported Rapoo device was found.".to_owned()
            },
            pending_apply: false,
            status: None,
            selected_button: 7,
            textures: DeviceTextures::default(),
            last_battery_poll: Instant::now(),
        }
    }

    /// True when a real device is open.
    pub fn is_real(&self) -> bool {
        self.real.is_some()
    }

    /// True when the draft differs from the applied snapshot.
    pub fn is_dirty(&self) -> bool {
        self.device.snapshot() != &self.applied
    }

    /// Top-bar mode label.
    pub fn mode_label(&self) -> &'static str {
        if self.is_real() {
            "Connected"
        } else {
            "Demo mode"
        }
    }

    /// Non-blocking poll of input report 7 for battery/telemetry updates.
    pub fn poll_battery(&mut self) {
        let Some(session) = self.real.as_mut() else {
            return;
        };
        let Ok(Some(telemetry)) = session.poll_telemetry(0) else {
            return;
        };
        let wired = self.device.snapshot().connection == rapoo_core::model::Connection::Wired;
        let charging = matches!(telemetry.battery_status, 2 | 3) || wired;
        let battery = telemetry.battery_percent;
        self.device.snapshot_mut().battery = battery;
        self.device.snapshot_mut().charging = charging;
        self.applied.battery = battery;
        self.applied.charging = charging;
    }

    /// Top-bar mode tooltip.
    pub fn mode_tooltip(&self) -> String {
        if self.is_real() {
            format!(
                "{} · changes are written only after Apply and confirmation",
                self.device.snapshot().model
            )
        } else {
            self.demo_reason.clone()
        }
    }
}

/// UI intents collected during a frame and applied after painting.
#[derive(Clone, Debug)]
pub enum Action {
    /// Navigate to a page.
    Navigate(Page),
    /// Select a device tab.
    SelectTab(DeviceTab),
    /// Set an explicit theme.
    SetTheme(ThemeMode),
    /// Toggle light/dark.
    ToggleTheme,
    /// Select a button slot.
    SelectButton(u8),
    /// Activate a DPI stage.
    DpiUse(usize),
    /// Update a DPI stage.
    DpiSet { stage: usize, x: u32, y: u32 },
    /// Update polling rate.
    SetPolling(u32),
    /// Toggle motion sync.
    ToggleMotion,
    /// Toggle ripple control.
    ToggleRipple,
    /// Toggle angle snapping.
    ToggleAngle,
    /// Update debounce.
    SetDebounce(u16),
    /// Update sleep timeout.
    SetSleep(u16),
    /// Update lighting effect.
    SetEffect(LightEffect),
    /// Update lighting color.
    SetColor(String),
    /// Update brightness.
    SetBrightness(u8),
    /// Update effect speed.
    SetSpeed(u8),
    /// Assign a button action.
    BindButton { index: u8, action: String },
    /// Select a profile slot.
    SetProfile(u8),
    /// Request apply (opens confirmation for real devices).
    Apply,
    /// Discard draft changes.
    Discard,
    /// Confirm the pending apply.
    ConfirmApply,
    /// Cancel the pending apply.
    CancelApply,
}

/// eframe application.
pub struct RapooApp {
    state: AppState,
    applied_style: Option<ThemeMode>,
}

impl RapooApp {
    /// Create the app and apply the initial style.
    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        crate::icons::install_fonts(&mut fonts);
        cc.egui_ctx.set_fonts(fonts);

        let mut state = AppState::new(startup);
        if !startup.demo {
            load_real_device(&mut state);
        }
        state.textures = DeviceTextures::load(&cc.egui_ctx, &state.device.snapshot().model);
        let palette = Palette::new(state.theme);
        let applied = state.theme;
        theme::apply_style(&cc.egui_ctx, &palette);
        Self {
            state,
            applied_style: Some(applied),
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::Navigate(page) => self.state.page = page,
            Action::SelectTab(tab) => self.state.tab = tab,
            Action::SetTheme(theme) => self.state.theme = theme,
            Action::ToggleTheme => self.state.theme = self.state.theme.toggled(),
            Action::SelectButton(index) => self.state.selected_button = index,
            Action::DpiUse(stage) => {
                let _ = self.state.device.set_active_stage(stage);
            }
            Action::DpiSet { stage, x, y } => {
                let _ = self.state.device.set_dpi_stage(stage, x, y);
            }
            Action::SetPolling(hz) => {
                let _ = self.state.device.set_polling_rate(hz);
            }
            Action::ToggleMotion => {
                let next = !self.state.device.snapshot().performance.motion_sync;
                self.state.device.set_motion_sync(next);
            }
            Action::ToggleRipple => {
                let next = !self.state.device.snapshot().performance.ripple_control;
                self.state.device.set_ripple_control(next);
            }
            Action::ToggleAngle => {
                let next = !self.state.device.snapshot().performance.angle_snap;
                self.state.device.set_angle_snap(next);
            }
            Action::SetDebounce(ms) => {
                let _ = self.state.device.set_debounce(ms);
            }
            Action::SetSleep(minutes) => {
                let _ = self.state.device.set_sleep_minutes(minutes);
            }
            Action::SetEffect(effect) => self.state.device.set_light_effect(effect),
            Action::SetColor(color) => {
                let _ = self.state.device.set_light_color(&color);
            }
            Action::SetBrightness(value) => {
                let _ = self.state.device.set_brightness(value);
            }
            Action::SetSpeed(value) => {
                let _ = self.state.device.set_speed(value);
            }
            Action::BindButton { index, action } => {
                let _ = self.state.device.set_button_action(index, &action);
            }
            Action::SetProfile(index) => {
                let _ = self.state.device.set_profile(index);
            }
            Action::Apply => {
                if self.state.is_dirty() {
                    if self.state.is_real() {
                        self.state.pending_apply = true;
                    } else {
                        self.state.applied = self.state.device.snapshot().clone();
                        self.state.status = Some("Saved (demo)".to_owned());
                    }
                }
            }
            Action::Discard => {
                self.state.device = DemoDevice::from_snapshot(self.state.applied.clone());
                self.state.status = None;
            }
            Action::ConfirmApply => {
                self.state.pending_apply = false;
                self.apply_pending();
            }
            Action::CancelApply => {
                self.state.pending_apply = false;
            }
        }
    }

    fn apply_pending(&mut self) {
        let target = self.state.device.snapshot().clone();
        let current = self.state.applied.clone();
        if target == current {
            self.state.status = Some("No changes to apply.".to_owned());
            return;
        }
        let Some(session) = self.state.real.as_mut() else {
            self.state.applied = target;
            self.state.status = Some("Saved (demo)".to_owned());
            return;
        };
        let backup = match rapoo_hidraw::backup_snapshot(&current) {
            Ok(path) => path,
            Err(error) => {
                self.state.status = Some(format!("Backup failed; nothing written: {error}"));
                return;
            }
        };
        match session.apply_changes(&current, &target) {
            Ok(report) => match session.read_snapshot() {
                Ok(fresh) => {
                    self.state.device = DemoDevice::from_snapshot(fresh.clone());
                    self.state.applied = fresh;
                    self.state.status = Some(format!(
                        "Applied {} change(s). Backup: {}",
                        report.changed,
                        backup.display()
                    ));
                }
                Err(error) => {
                    self.state.applied = target;
                    self.state.status = Some(format!(
                        "Applied {} change(s), but refreshing failed: {error}",
                        report.changed
                    ));
                }
            },
            Err(error) => {
                self.state.status = Some(format!("Apply failed: {error}"));
            }
        }
    }
}

fn load_real_device(state: &mut AppState) {
    let mut session = match rapoo_hidraw::open_first_supported() {
        Ok(session) => session,
        Err(error) => {
            state.demo_reason = format!("Demo mode — {error}");
            return;
        }
    };
    match session.read_snapshot() {
        Ok(snapshot) => {
            state.device = DemoDevice::from_snapshot(snapshot.clone());
            state.applied = snapshot;
            state.real = Some(session);
            state.demo_reason.clear();
        }
        Err(error) => {
            state.demo_reason = format!("Demo mode — could not read device: {error}");
        }
    }
}

impl eframe::App for RapooApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let p = Palette::new(self.state.theme);
        [
            f32::from(p.bg.r()) / 255.0,
            f32::from(p.bg.g()) / 255.0,
            f32::from(p.bg.b()) / 255.0,
            1.0,
        ]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let palette = Palette::new(self.state.theme);
        if self.applied_style != Some(self.state.theme) {
            theme::apply_style(ui.ctx(), &palette);
            self.applied_style = Some(self.state.theme);
        }

        let mut actions = Vec::new();
        egui::CentralPanel::default()
            .frame(Frame::new().fill(palette.bg))
            .show(ui, |ui| {
                views::top_bar(ui, &self.state, &palette, &mut actions);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::new()
                            .inner_margin(Margin::symmetric(24, 16))
                            .show(ui, |ui| match self.state.page {
                                Page::Device => {
                                    views::device::show(ui, &self.state, &palette, &mut actions);
                                }
                                Page::Settings => {
                                    views::settings::show(ui, &self.state, &palette, &mut actions);
                                }
                            });
                    });
            });

        if self.state.pending_apply {
            let model = self.state.device.snapshot().model.clone();
            egui::Window::new("Apply changes")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    ui.label(format!("Write the changed settings to {model}?"));
                    ui.label("A backup of the current settings will be saved first.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if crate::widgets::ghost_button(ui, &palette, "Cancel").clicked() {
                            actions.push(Action::CancelApply);
                        }
                        if crate::widgets::primary_button(ui, &palette, "Apply").clicked() {
                            actions.push(Action::ConfirmApply);
                        }
                    });
                });
        }

        for action in actions {
            self.apply(action);
        }

        if self.state.is_real() {
            let now = Instant::now();
            if now.duration_since(self.state.last_battery_poll) >= Duration::from_millis(500) {
                self.state.last_battery_poll = now;
                self.state.poll_battery();
            }
            ui.ctx().request_repaint_after(Duration::from_millis(1000));
        }
    }
}
