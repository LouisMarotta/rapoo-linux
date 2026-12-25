//! Application state, action loop and eframe integration.

use eframe::egui::{self, Frame, Margin};
use rapoo_core::demo::DemoDevice;
use rapoo_core::model::LightEffect;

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
}

/// All mutable UI state.
pub struct AppState {
    /// Current top-level page.
    pub page: Page,
    /// Current device tab.
    pub tab: DeviceTab,
    /// Appearance mode.
    pub theme: ThemeMode,
    /// In-memory demo device.
    pub demo: DemoDevice,
    /// Selected button slot on the Buttons tab.
    pub selected_button: u8,
    /// Cached device images loaded into egui textures.
    pub textures: DeviceTextures,
}

impl AppState {
    /// Build state from startup flags.
    pub fn new(startup: Startup) -> Self {
        Self {
            page: startup.page.unwrap_or(Page::Device),
            tab: startup.tab.unwrap_or(DeviceTab::Dpi),
            theme: startup.theme.unwrap_or(ThemeMode::Light),
            demo: DemoDevice::new(),
            selected_button: 7,
            textures: DeviceTextures::default(),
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
        state.textures = DeviceTextures::load(&cc.egui_ctx, &state.demo.snapshot().model);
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
                let _ = self.state.demo.set_active_stage(stage);
            }
            Action::DpiSet { stage, x, y } => {
                let _ = self.state.demo.set_dpi_stage(stage, x, y);
            }
            Action::SetPolling(hz) => {
                let _ = self.state.demo.set_polling_rate(hz);
            }
            Action::ToggleMotion => {
                let next = !self.state.demo.snapshot().performance.motion_sync;
                self.state.demo.set_motion_sync(next);
            }
            Action::ToggleRipple => {
                let next = !self.state.demo.snapshot().performance.ripple_control;
                self.state.demo.set_ripple_control(next);
            }
            Action::ToggleAngle => {
                let next = !self.state.demo.snapshot().performance.angle_snap;
                self.state.demo.set_angle_snap(next);
            }
            Action::SetDebounce(ms) => {
                let _ = self.state.demo.set_debounce(ms);
            }
            Action::SetSleep(minutes) => {
                let _ = self.state.demo.set_sleep_minutes(minutes);
            }
            Action::SetEffect(effect) => self.state.demo.set_light_effect(effect),
            Action::SetColor(color) => {
                let _ = self.state.demo.set_light_color(&color);
            }
            Action::SetBrightness(value) => {
                let _ = self.state.demo.set_brightness(value);
            }
            Action::SetSpeed(value) => {
                let _ = self.state.demo.set_speed(value);
            }
            Action::BindButton { index, action } => {
                let _ = self.state.demo.set_button_action(index, &action);
            }
            Action::SetProfile(index) => {
                let _ = self.state.demo.set_profile(index);
            }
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

        for action in actions {
            self.apply(action);
        }
    }
}
