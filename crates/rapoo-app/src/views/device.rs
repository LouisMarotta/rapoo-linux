//! Device configuration pages.

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, RichText, Sense, Stroke, Ui, vec2,
};
use rapoo_core::demo::POLLING_RATES;
use rapoo_core::model::{DeviceSnapshot, LightEffect};

use crate::app::{Action, AppState, DeviceTab};
use crate::theme::{Palette, parse_hex_color};
use crate::widgets::{self, Icon};

const LIGHT_COLORS: [(&str, &str); 8] = [
    ("Violet", "#7c5cff"),
    ("Blue", "#3b82f6"),
    ("Teal", "#14b8a6"),
    ("Green", "#22c55e"),
    ("Amber", "#f59e0b"),
    ("Rose", "#f43f5e"),
    ("White", "#ffffff"),
    ("Orange", "#f97316"),
];

/// Render the device page.
pub fn show(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    let snapshot = state.device.snapshot();
    let available = ui.available_width();
    let (sidebar_w, main_w) = widgets::split_widths(available, 24.0, 0.24);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, sidebar_w, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            sidebar(ui, p, state, snapshot, actions);
        });
        ui.add_space(24.0);
        widgets::column(ui, main_w, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            status_bar(ui, p, state, actions);
            match state.tab {
                DeviceTab::Dpi => tab_dpi(ui, p, snapshot, actions),
                DeviceTab::Performance => tab_performance(ui, p, snapshot, actions),
                DeviceTab::Buttons => tab_buttons(ui, p, state, snapshot, actions),
                DeviceTab::Lighting => tab_lighting(ui, p, state, snapshot, actions),
                DeviceTab::Firmware => tab_firmware(ui, p, snapshot),
                DeviceTab::Device => tab_device(ui, p, state, snapshot, actions),
            }
        });
    });
}

fn status_bar(ui: &mut Ui, p: &Palette, state: &AppState, actions: &mut Vec<Action>) {
    if state.is_dirty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Unsaved changes").size(12.5).color(p.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary_button(ui, p, "Apply").clicked() {
                    actions.push(Action::Apply);
                }
                if widgets::ghost_button(ui, p, "Discard").clicked() {
                    actions.push(Action::Discard);
                }
            });
        });
        ui.add_space(8.0);
    } else if let Some(status) = state.status.as_deref() {
        ui.label(RichText::new(status).size(12.5).color(p.muted));
        ui.add_space(8.0);
    }
}

fn unsupported_card(ui: &mut Ui, p: &Palette, section: &str) {
    widgets::section_title(ui, p, section, "");
    ui.add_space(10.0);
    widgets::card(ui, p, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new("This section is not available for your device yet.")
                .size(13.0)
                .color(p.muted),
        );
    });
}

fn sidebar(
    ui: &mut Ui,
    p: &Palette,
    state: &AppState,
    snapshot: &DeviceSnapshot,
    actions: &mut Vec<Action>,
) {
    widgets::card_with_margin(ui, p, 16, |ui| {
        ui.vertical_centered(|ui| {
            if let Some(texture) = state.textures.thumb.as_ref() {
                widgets::device_picture(ui, p, Some(texture), 148.0, 112.0, Icon::Mouse);
            } else {
                widgets::device_picture(ui, p, None, 148.0, 112.0, Icon::Mouse);
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new(&snapshot.model)
                    .size(15.0)
                    .strong()
                    .color(p.text),
            );
            let battery_text = if snapshot.battery == 0 && state.is_real() {
                "Battery —".to_owned()
            } else {
                format!("{}% battery", snapshot.battery)
            };
            ui.label(RichText::new(battery_text).size(12.0).color(p.muted));
        });
        ui.add_space(8.0);
        let charging = snapshot.charging;
        ui.horizontal(|ui| {
            let gap = ui.spacing().item_spacing.x;
            let icon_width = if charging { 16.0 } else { 0.0 };
            let width = if charging {
                (ui.available_width() - icon_width - gap).max(40.0)
            } else {
                ui.available_width()
            };
            let color = if charging { p.accent } else { p.good };
            widgets::progress_bar_sized(ui, p, width, f32::from(snapshot.battery) / 100.0, color);
            if charging {
                let (rect, response) =
                    ui.allocate_exact_size(vec2(icon_width, 16.0), Sense::hover());
                widgets::draw_icon(ui.painter(), rect, Icon::Bolt, p.accent, 1.6);
                response.on_hover_text("Charging");
            }
        });
        ui.add_space(10.0);
        widgets::divider(ui, p);
        ui.add_space(6.0);

        let tabs = [
            (DeviceTab::Dpi, Icon::Crosshair, "DPI"),
            (DeviceTab::Performance, Icon::Bolt, "Performance"),
            (DeviceTab::Buttons, Icon::Key, "Buttons"),
            (DeviceTab::Lighting, Icon::Bulb, "Lighting"),
            (DeviceTab::Firmware, Icon::Chip, "Firmware"),
            (DeviceTab::Device, Icon::Gear, "Device"),
        ];
        for (tab, icon, label) in tabs {
            if widgets::sidebar_item(ui, p, icon, label, state.tab == tab).clicked() {
                actions.push(Action::SelectTab(tab));
            }
        }
    });
}

fn tab_dpi(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot, actions: &mut Vec<Action>) {
    widgets::section_title(ui, p, "DPI", "Sensitivity stages for this profile.");
    ui.add_space(10.0);
    widgets::card(ui, p, |ui| {
        ui.label(RichText::new("Stages").size(14.0).strong().color(p.text));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (index, stage) in snapshot.dpi.stages.iter().enumerate() {
                let label = format!("Stage {} · {}", index + 1, stage.x);
                if widgets::choice_chip(ui, p, &label, index == snapshot.dpi.active).clicked() {
                    actions.push(Action::DpiUse(index));
                }
            }
        });
        ui.add_space(10.0);
        widgets::divider(ui, p);
        ui.add_space(10.0);
        ui.label(
            RichText::new("Sensitivity")
                .size(14.0)
                .strong()
                .color(p.text),
        );
        ui.add_space(4.0);

        let active = snapshot.dpi.active;
        let current = snapshot.dpi.stages[active];
        let mut x = current.x as f32;
        let mut y = current.y as f32;
        let changed_x = widgets::slider_row(
            ui,
            p,
            "Horizontal",
            &mut x,
            100.0..=26000.0,
            100.0,
            |value| format!("{} DPI", value.round() as u32),
        );
        let changed_y =
            widgets::slider_row(ui, p, "Vertical", &mut y, 100.0..=26000.0, 100.0, |value| {
                format!("{} DPI", value.round() as u32)
            });
        if changed_x || changed_y {
            actions.push(Action::DpiSet {
                stage: active,
                x: x.round() as u32,
                y: y.round() as u32,
            });
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Presets").size(13.0).color(p.muted));
        ui.horizontal_wrapped(|ui| {
            for preset in [400_u32, 800, 1600, 3200, 6400, 26000] {
                if widgets::choice_chip(ui, p, &format!("{preset}"), false).clicked() {
                    actions.push(Action::DpiSet {
                        stage: active,
                        x: preset,
                        y: preset,
                    });
                }
            }
        });
    });
}

fn tab_performance(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot, actions: &mut Vec<Action>) {
    widgets::section_title(
        ui,
        p,
        "Performance",
        "Polling rate, sensor behavior and power.",
    );
    ui.add_space(10.0);
    widgets::card(ui, p, |ui| {
        ui.label(
            RichText::new("Polling rate")
                .size(14.0)
                .strong()
                .color(p.text),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for hz in POLLING_RATES {
                let label = format!("{hz} Hz");
                if widgets::choice_chip(ui, p, &label, snapshot.performance.polling_hz == hz)
                    .clicked()
                {
                    actions.push(Action::SetPolling(hz));
                }
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        if widgets::toggle_row(
            ui,
            p,
            "Motion Sync",
            "Sync sensor sampling with the polling rate.",
            snapshot.performance.motion_sync,
        ) {
            actions.push(Action::ToggleMotion);
        }
        if widgets::toggle_row(
            ui,
            p,
            "Ripple control",
            "Smooth jitter at high DPI.",
            snapshot.performance.ripple_control,
        ) {
            actions.push(Action::ToggleRipple);
        }
        if widgets::toggle_row(
            ui,
            p,
            "Angle snapping",
            "Keep near-straight movements on an axis.",
            snapshot.performance.angle_snap,
        ) {
            actions.push(Action::ToggleAngle);
        }
        ui.add_space(6.0);
        widgets::divider(ui, p);
        ui.add_space(10.0);

        let mut debounce = f32::from(snapshot.performance.debounce_ms);
        if widgets::slider_row(ui, p, "Debounce", &mut debounce, 0.0..=32.0, 1.0, |value| {
            format!("{} ms", value.round() as u16)
        }) {
            actions.push(Action::SetDebounce(debounce.round() as u16));
        }
        let mut sleep = f32::from(snapshot.performance.sleep_minutes);
        if widgets::slider_row(
            ui,
            p,
            "Sleep timeout",
            &mut sleep,
            5.0..=120.0,
            1.0,
            |value| format!("{} min", value.round() as u16),
        ) {
            actions.push(Action::SetSleep(sleep.round() as u16));
        }
    });
}

fn tab_buttons(
    ui: &mut Ui,
    p: &Palette,
    state: &AppState,
    snapshot: &DeviceSnapshot,
    actions: &mut Vec<Action>,
) {
    if state.is_real() {
        unsupported_card(ui, p, "Buttons");
        return;
    }
    let selected = state.selected_button;
    let binding = snapshot
        .buttons
        .iter()
        .find(|button| button.index == selected)
        .or_else(|| snapshot.buttons.first());
    widgets::section_title(ui, p, "Buttons", "Choose a button, then assign an action.");
    ui.add_space(10.0);
    let available = ui.available_width();
    let (left_w, right_w) = widgets::split_widths(available, 16.0, 0.44);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, left_w, |ui| {
            widgets::card(ui, p, |ui| {
                ui.vertical_centered(|ui| {
                    let texture = state
                        .textures
                        .func
                        .as_ref()
                        .or(state.textures.thumb.as_ref());
                    widgets::device_picture(ui, p, texture, 220.0, 126.0, Icon::Mouse);
                });
                ui.add_space(6.0);
                for button in &snapshot.buttons {
                    if list_row(
                        ui,
                        p,
                        &button.name,
                        &button.action,
                        button.index == selected,
                    )
                    .clicked()
                    {
                        actions.push(Action::SelectButton(button.index));
                    }
                }
            });
        });
        ui.add_space(16.0);
        widgets::column(ui, right_w, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            widgets::card(ui, p, |ui| {
                if let Some(binding) = binding {
                    ui.label(
                        RichText::new(&binding.name)
                            .size(14.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(format!("Current action: {}", binding.action))
                            .size(12.5)
                            .color(p.muted),
                    );
                    ui.add_space(8.0);
                    widgets::divider(ui, p);
                    ui.add_space(8.0);
                    let choices = [
                        "Left click",
                        "Right click",
                        "Middle click",
                        "Back",
                        "Forward",
                        "DPI +",
                        "DPI -",
                        "Fire",
                        "Copy",
                        "Paste",
                        "Media Play",
                        "Lock PC",
                    ];
                    ui.horizontal_wrapped(|ui| {
                        for choice in choices {
                            if widgets::choice_chip(
                                ui,
                                p,
                                choice,
                                binding.action.eq_ignore_ascii_case(choice),
                            )
                            .clicked()
                            {
                                actions.push(Action::BindButton {
                                    index: binding.index,
                                    action: choice.to_owned(),
                                });
                            }
                        }
                    });
                }
            });
        });
    });
}

fn tab_lighting(
    ui: &mut Ui,
    p: &Palette,
    state: &AppState,
    snapshot: &DeviceSnapshot,
    actions: &mut Vec<Action>,
) {
    if state.is_real() {
        unsupported_card(ui, p, "Lighting");
        return;
    }
    widgets::section_title(ui, p, "Lighting", "Effect, color and brightness.");
    ui.add_space(10.0);
    widgets::card(ui, p, |ui| {
        ui.label(RichText::new("Effect").size(14.0).strong().color(p.text));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for effect in [
                LightEffect::Off,
                LightEffect::Static,
                LightEffect::Breath,
                LightEffect::Rainbow,
                LightEffect::Wave,
                LightEffect::Ripple,
            ] {
                if widgets::choice_chip(ui, p, effect.label(), snapshot.lighting.effect == effect)
                    .clicked()
                {
                    actions.push(Action::SetEffect(effect));
                }
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(10.0);
        ui.label(RichText::new("Color").size(14.0).strong().color(p.text));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (name, hex) in LIGHT_COLORS {
                let selected = snapshot.lighting.color.eq_ignore_ascii_case(hex);
                if color_swatch(ui, p, hex, selected)
                    .on_hover_text(name)
                    .clicked()
                {
                    actions.push(Action::SetColor(hex.to_owned()));
                }
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(10.0);

        let mut brightness = f32::from(snapshot.lighting.brightness);
        if widgets::slider_row(
            ui,
            p,
            "Brightness",
            &mut brightness,
            0.0..=100.0,
            1.0,
            |value| format!("{}%", value.round() as u8),
        ) {
            actions.push(Action::SetBrightness(brightness.round() as u8));
        }
        let mut speed = f32::from(snapshot.lighting.speed);
        if widgets::slider_row(
            ui,
            p,
            "Effect speed",
            &mut speed,
            0.0..=100.0,
            1.0,
            |value| format!("{}%", value.round() as u8),
        ) {
            actions.push(Action::SetSpeed(speed.round() as u8));
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Preview").size(13.0).color(p.muted));
        let color = parse_hex_color(&snapshot.lighting.color).unwrap_or(p.accent);
        widgets::lighting_preview(
            ui,
            p,
            color,
            snapshot.lighting.effect.id(),
            snapshot.lighting.brightness,
        );
    });
}

fn tab_firmware(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot) {
    widgets::section_title(ui, p, "Firmware", "Installed version.");
    ui.add_space(10.0);
    widgets::card(ui, p, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&snapshot.firmware.current)
                    .size(24.0)
                    .strong()
                    .color(p.text),
            );
            ui.add_space(6.0);
            ui.label(RichText::new("installed").size(12.5).color(p.muted));
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new("Firmware updates are not available in this build.")
                .size(13.0)
                .color(p.muted),
        );
        ui.add_space(10.0);
        ui.add_enabled(
            false,
            egui::Button::new(RichText::new("Check for updates").size(13.0)),
        );
    });
}

fn tab_device(
    ui: &mut Ui,
    p: &Palette,
    state: &AppState,
    snapshot: &DeviceSnapshot,
    actions: &mut Vec<Action>,
) {
    widgets::section_title(ui, p, "Device", "Profile and connection.");
    ui.add_space(10.0);
    widgets::card(ui, p, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("Profile").size(14.0).strong().color(p.text));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for index in 0..8_u8 {
                let label = format!("Profile {}", index + 1);
                if widgets::choice_chip(ui, p, &label, snapshot.profile_index == index).clicked() {
                    actions.push(Action::SetProfile(index));
                }
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);
        widgets::info_row(ui, p, "Name", &snapshot.model, false);
        widgets::info_row(ui, p, "Battery", &format!("{}%", snapshot.battery), false);
        widgets::info_row(
            ui,
            p,
            "Connection",
            if state.is_real() {
                snapshot.connection.label()
            } else {
                "Demo device"
            },
            false,
        );
        widgets::info_row(ui, p, "Firmware", &snapshot.firmware.current, false);
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(10.0);
        ui.add_enabled(
            false,
            egui::Button::new(RichText::new("Reset to defaults").size(13.0)),
        );
    });
}

fn list_row(ui: &mut Ui, p: &Palette, name: &str, action: &str, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 8.0, p.accent_soft);
    } else if response.hovered() {
        painter.rect_filled(rect, 8.0, p.subtle_fill());
    }
    painter.text(
        egui::Pos2::new(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.0),
        if selected { p.accent } else { p.text },
    );
    painter.text(
        egui::Pos2::new(rect.right() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        action,
        FontId::proportional(12.0),
        p.muted,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn color_swatch(ui: &mut Ui, p: &Palette, hex: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let color = parse_hex_color(hex).unwrap_or(p.accent);
    let painter = ui.painter();
    if selected {
        painter.circle_stroke(rect.center(), 15.0, Stroke::new(2.0, p.accent));
    } else if response.hovered() {
        painter.circle_stroke(rect.center(), 15.0, Stroke::new(1.0, p.border));
    }
    painter.circle_filled(rect.center(), 11.0, color);
    painter.circle_stroke(
        rect.center(),
        11.0,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 30)),
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}
