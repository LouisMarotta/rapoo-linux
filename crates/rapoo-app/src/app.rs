//! Application state, action loop and eframe integration.

use eframe::egui::{self, Frame, Margin};
use rapoo_core::demo::DemoDevice;
use rapoo_core::model::LightEffect;

use crate::textures::DeviceTextures;
use crate::theme::{self, Palette, ThemeMode};
use crate::views;
use crate::widgets;

/// Top-level page in the native shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Home dashboard.
    Home,
    /// Device configuration.
    Device,
    /// App settings.
    Settings,
}

/// Device page sections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceTab {
    /// Overview metrics.
    Overview,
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
    Settings,
}

impl DeviceTab {
    /// Parse a CLI/startup tab name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "overview" => Some(Self::Overview),
            "dpi" => Some(Self::Dpi),
            "performance" | "perf" => Some(Self::Performance),
            "buttons" | "keys" => Some(Self::Buttons),
            "lighting" | "light" => Some(Self::Lighting),
            "firmware" => Some(Self::Firmware),
            "settings" | "device-settings" => Some(Self::Settings),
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
    /// Initial accent index.
    pub accent: Option<usize>,
}

/// All mutable UI state. Kept separate from eframe so views stay easy to test.
pub struct AppState {
    /// Current top-level page.
    pub page: Page,
    /// Current device tab.
    pub tab: DeviceTab,
    /// Appearance mode.
    pub theme: ThemeMode,
    /// Accent index into [`theme::ACCENTS`].
    pub accent: usize,
    /// In-memory demo device.
    pub demo: DemoDevice,
    /// Selected button slot on the Buttons tab.
    pub selected_button: u8,
    /// Small status line shown in the top bar after an action.
    pub status: String,
    /// Cached device images loaded into egui textures.
    pub textures: DeviceTextures,
}

impl AppState {
    /// Build state from startup flags.
    pub fn new(startup: Startup) -> Self {
        let mut demo = DemoDevice::new();
        demo.set_light_effect(LightEffect::Static);
        Self {
            page: startup.page.unwrap_or(Page::Home),
            tab: startup.tab.unwrap_or(DeviceTab::Overview),
            theme: startup.theme.unwrap_or(ThemeMode::Light),
            accent: startup.accent.unwrap_or(0).min(theme::ACCENTS.len() - 1),
            demo,
            selected_button: 7,
            status: String::new(),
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
    /// Select an accent.
    SetAccent(usize),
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
    applied_style: Option<(ThemeMode, usize)>,
}

impl RapooApp {
    /// Create the app and apply the initial style.
    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        crate::icons::install_fonts(&mut fonts);
        cc.egui_ctx.set_fonts(fonts);

        let mut state = AppState::new(startup);
        state.textures = DeviceTextures::load(&cc.egui_ctx, &state.demo.snapshot().model);
        let palette = Palette::new(state.theme, state.accent);
        let applied = (state.theme, state.accent);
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
            Action::SetAccent(index) => {
                self.state.accent = index.min(theme::ACCENTS.len() - 1);
            }
            Action::SelectButton(index) => self.state.selected_button = index,
            Action::DpiUse(stage) => {
                if let Err(error) = self.state.demo.set_active_stage(stage) {
                    self.state.status = error.to_string();
                }
            }
            Action::DpiSet { stage, x, y } => {
                if let Err(error) = self.state.demo.set_dpi_stage(stage, x, y) {
                    self.state.status = error.to_string();
                }
            }
            Action::SetPolling(hz) => {
                if let Err(error) = self.state.demo.set_polling_rate(hz) {
                    self.state.status = error.to_string();
                }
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
                if let Err(error) = self.state.demo.set_debounce(ms) {
                    self.state.status = error.to_string();
                }
            }
            Action::SetSleep(minutes) => {
                if let Err(error) = self.state.demo.set_sleep_minutes(minutes) {
                    self.state.status = error.to_string();
                }
            }
            Action::SetEffect(effect) => self.state.demo.set_light_effect(effect),
            Action::SetColor(color) => {
                if let Err(error) = self.state.demo.set_light_color(&color) {
                    self.state.status = error.to_string();
                }
            }
            Action::SetBrightness(value) => {
                if let Err(error) = self.state.demo.set_brightness(value) {
                    self.state.status = error.to_string();
                }
            }
            Action::SetSpeed(value) => {
                if let Err(error) = self.state.demo.set_speed(value) {
                    self.state.status = error.to_string();
                }
            }
            Action::BindButton { index, action } => {
                if let Err(error) = self.state.demo.set_button_action(index, &action) {
                    self.state.status = error.to_string();
                }
            }
            Action::SetProfile(index) => {
                if let Err(error) = self.state.demo.set_profile(index) {
                    self.state.status = error.to_string();
                }
            }
        }
    }
}

impl eframe::App for RapooApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let palette = Palette::new(self.state.theme, self.state.accent);
        let key = (self.state.theme, self.state.accent);
        if self.applied_style != Some(key) {
            theme::apply_style(ui.ctx(), &palette);
            self.applied_style = Some(key);
        }

        let mut actions = Vec::new();
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                widgets::draw_background(ui, &palette);
                views::top_bar(ui, &self.state, &palette, &mut actions);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::new()
                            .inner_margin(Margin::symmetric(28, 4))
                            .show(ui, |ui| {
                                ui.add_space(10.0);
                                match self.state.page {
                                    Page::Home => {
                                        views::home::show(ui, &self.state, &palette, &mut actions);
                                    }
                                    Page::Device => {
                                        views::device::show(
                                            ui,
                                            &self.state,
                                            &palette,
                                            &mut actions,
                                        );
                                    }
                                    Page::Settings => {
                                        views::settings::show(
                                            ui,
                                            &self.state,
                                            &palette,
                                            &mut actions,
                                        );
                                    }
                                }
                                ui.add_space(30.0);
                            });
                    });
            });

        for action in actions {
            self.apply(action);
        }
    }
}
