//! Device configuration pages.

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, RichText, Sense, Stroke, StrokeKind, Ui, vec2,
};
use rapoo_core::catalog::Catalog;
use rapoo_core::demo::POLLING_RATES;
use rapoo_core::model::{DeviceSnapshot, LightEffect};

use crate::app::{Action, AppState, DeviceTab};
use crate::theme::{Palette, parse_hex_color, with_alpha};
use crate::widgets::{self, Icon};

const LIGHT_COLORS: [(&str, &str); 8] = [
    ("Violet", "#7c5cff"),
    ("Blue", "#3b82f6"),
    ("Teal", "#14b8a6"),
    ("Green", "#22c55e"),
    ("Amber", "#f59e0b"),
    ("Rose", "#f43f5e"),
    ("White", "#ffffff"),
    ("Warm", "#f97316"),
];

/// Render the device page.
pub fn show(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    let snapshot = state.demo.snapshot();

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("DEVICE").size(11.0).strong().color(p.accent));
            ui.label(
                RichText::new(&snapshot.name)
                    .size(30.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(format!(
                    "{} · {} · {:04x}:{:04x}",
                    snapshot.model, snapshot.driver, snapshot.vid, snapshot.pid
                ))
                .size(12.5)
                .color(p.muted),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            widgets::badge(ui, p, "MOCK SNAPSHOT", p.warn, p.warn_soft);
            widgets::badge(ui, p, "CONNECTED", p.good, p.good_soft);
        });
    });
    ui.add_space(12.0);

    let available = ui.available_width();
    let (sidebar_w, main_w) = widgets::split_widths(available, 18.0, 0.235);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, sidebar_w, |ui| {
            sidebar(ui, p, state, snapshot, actions);
        });
        ui.add_space(18.0);
        widgets::column(ui, main_w, |ui| match state.tab {
            DeviceTab::Overview => tab_overview(ui, p, snapshot),
            DeviceTab::Dpi => tab_dpi(ui, p, snapshot, actions),
            DeviceTab::Performance => tab_performance(ui, p, snapshot, actions),
            DeviceTab::Buttons => tab_buttons(ui, p, state, snapshot, actions),
            DeviceTab::Lighting => tab_lighting(ui, p, snapshot, actions),
            DeviceTab::Firmware => tab_firmware(ui, p, snapshot),
            DeviceTab::Settings => tab_device_settings(ui, p, snapshot, actions),
        });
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
                widgets::device_picture(ui, p, Some(texture), 150.0, 118.0, Icon::Mouse);
            } else {
                widgets::mouse_art(ui, p, 150.0, 126.0);
            }
            ui.label(
                RichText::new(&snapshot.model)
                    .size(15.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(format!("{:04x}:{:04x}", snapshot.vid, snapshot.pid))
                    .size(11.5)
                    .monospace()
                    .color(p.muted),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            widgets::battery_ring(ui, p, 42.0, snapshot.battery);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(RichText::new("Battery").size(11.0).color(p.muted));
                ui.label(
                    RichText::new(format!(
                        "{}% · {}",
                        snapshot.battery,
                        snapshot.battery_label()
                    ))
                    .size(12.5)
                    .strong()
                    .color(p.text),
                );
            });
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(6.0);

        let tabs = [
            (DeviceTab::Overview, Icon::Info, "Overview"),
            (DeviceTab::Dpi, Icon::Crosshair, "DPI & Sensor"),
            (DeviceTab::Performance, Icon::Bolt, "Performance"),
            (DeviceTab::Buttons, Icon::Key, "Buttons"),
            (DeviceTab::Lighting, Icon::Bulb, "Lighting"),
            (DeviceTab::Firmware, Icon::Chip, "Firmware"),
            (DeviceTab::Settings, Icon::Gear, "Device settings"),
        ];
        for (tab, icon, label) in tabs {
            if widgets::sidebar_item(ui, p, icon, label, state.tab == tab).clicked() {
                actions.push(Action::SelectTab(tab));
            }
        }
        ui.add_space(6.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
            widgets::draw_icon(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), vec2(14.0, 14.0)),
                Icon::Lock,
                p.muted,
                1.4,
            );
            ui.label(RichText::new("Demo data only").size(11.5).color(p.muted));
        });
    });
}

fn tab_overview(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Overview",
            "A quick snapshot of the in-memory demo device.",
        );
        ui.add_space(6.0);
        let gap = 12.0;
        let card_w = ((ui.available_width() - gap * 3.0) / 4.0).max(110.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let active = &snapshot.dpi.stages[snapshot.dpi.active];
            widgets::metric_card(
                ui,
                p,
                card_w,
                Icon::Battery,
                "BATTERY",
                &format!("{}%", snapshot.battery),
                snapshot.battery_label(),
            );
            ui.add_space(gap);
            widgets::metric_card(
                ui,
                p,
                card_w,
                Icon::Crosshair,
                "ACTIVE DPI",
                &active.x.to_string(),
                &format!(
                    "stage {} of {}",
                    snapshot.dpi.active + 1,
                    snapshot.dpi.stages.len()
                ),
            );
            ui.add_space(gap);
            widgets::metric_card(
                ui,
                p,
                card_w,
                Icon::Bolt,
                "POLLING",
                &format!("{} Hz", snapshot.performance.polling_hz),
                "receiver rate (mock)",
            );
            ui.add_space(gap);
            widgets::metric_card(
                ui,
                p,
                card_w,
                Icon::Layers,
                "PROFILE",
                &format!("{}", snapshot.profile_index + 1),
                "onboard slot",
            );
        });
    });
    ui.add_space(14.0);

    let available = ui.available_width();
    let (left_w, right_w) = widgets::split_widths(available, 14.0, 0.56);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, left_w, |ui| {
            widgets::card(ui, p, |ui| {
                widgets::section_header(ui, p, "Connection", "Values reported by the manifest.");
                ui.add_space(4.0);
                widgets::info_row(
                    ui,
                    p,
                    "USB IDs",
                    &format!("{:04x}:{:04x}", snapshot.vid, snapshot.pid),
                    true,
                );
                widgets::info_row(ui, p, "Driver", &snapshot.driver, false);
                widgets::info_row(ui, p, "Connection", snapshot.connection.label(), false);
                widgets::info_row(ui, p, "Transport", "HID (mock)", false);
                widgets::info_row(ui, p, "Main control", &snapshot.model, false);
            });
        });
        ui.add_space(14.0);
        widgets::column(ui, right_w, |ui| {
            widgets::card(ui, p, |ui| {
                widgets::section_header(ui, p, "Firmware", "Read-only in this build.");
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&snapshot.firmware.current)
                            .size(24.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        widgets::badge(ui, p, "OFFLINE", p.warn, p.warn_soft);
                    });
                });
                ui.label(
                    RichText::new(&snapshot.firmware.note)
                        .size(12.0)
                        .color(p.muted),
                );
                ui.add_space(6.0);
                widgets::divider(ui, p);
                ui.add_space(6.0);
                widgets::info_row(ui, p, "Update path", "SMP / WCH staged", false);
                widgets::info_row(ui, p, "Latest known", "Not checked", false);
            });
        });
    });
    ui.add_space(14.0);
    widgets::card(ui, p, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
            widgets::draw_icon(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), vec2(18.0, 18.0)),
                Icon::Shield,
                p.good,
                1.6,
            );
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("This snapshot cannot touch hardware")
                        .size(13.5)
                        .strong()
                        .color(p.text),
                );
                ui.label(
                    RichText::new(
                        "Controls on the other tabs edit the demo state in memory and never enqueue HID reports.",
                    )
                    .size(12.0)
                    .color(p.muted),
                );
            });
        });
    });
}

fn tab_dpi(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot, actions: &mut Vec<Action>) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "DPI & Sensor",
            "Choose a stage to make it active, then tune X and Y sensitivity.",
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (index, stage) in snapshot.dpi.stages.iter().enumerate() {
                let label = format!("Stage {} · {}", index + 1, stage.x);
                if widgets::choice_chip(ui, p, &label, index == snapshot.dpi.active).clicked() {
                    actions.push(Action::DpiUse(index));
                }
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);

        let active = snapshot.dpi.active;
        let current = snapshot.dpi.stages[active];
        let mut x = current.x as f32;
        let mut y = current.y as f32;
        let changed_x = widgets::slider_row(
            ui,
            p,
            "Horizontal sensitivity",
            &mut x,
            100.0..=26000.0,
            100.0,
            |value| format!("{} DPI", value.round() as u32),
        );
        let changed_y = widgets::slider_row(
            ui,
            p,
            "Vertical sensitivity",
            &mut y,
            100.0..=26000.0,
            100.0,
            |value| format!("{} DPI", value.round() as u32),
        );
        if changed_x || changed_y {
            actions.push(Action::DpiSet {
                stage: active,
                x: x.round() as u32,
                y: y.round() as u32,
            });
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Quick presets").size(12.5).color(p.muted));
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
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Validation mirrors the vendor UI: 100–26000 CPI, up to 6 stages in this demo.",
            )
            .size(11.5)
            .color(p.faint),
        );
    });
}

fn tab_performance(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot, actions: &mut Vec<Action>) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Performance",
            "Polling, sensor behaviour and power settings.",
        );
        ui.add_space(8.0);
        ui.label(RichText::new("Polling rate").size(13.0).color(p.muted));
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
        ui.add_space(6.0);
        widgets::divider(ui, p);
        if widgets::toggle_row(
            ui,
            p,
            "Motion Sync",
            "Align sensor sampling with the host polling interval.",
            snapshot.performance.motion_sync,
        ) {
            actions.push(Action::ToggleMotion);
        }
        if widgets::toggle_row(
            ui,
            p,
            "Ripple control",
            "Smooth high-DPI jitter (vendor smoothing).",
            snapshot.performance.ripple_control,
        ) {
            actions.push(Action::ToggleRipple);
        }
        if widgets::toggle_row(
            ui,
            p,
            "Angle snapping",
            "Constrain near-straight movements to an axis.",
            snapshot.performance.angle_snap,
        ) {
            actions.push(Action::ToggleAngle);
        }
        ui.add_space(6.0);
        widgets::divider(ui, p);
        ui.add_space(6.0);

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
            "Wireless sleep timeout",
            &mut sleep,
            1.0..=60.0,
            1.0,
            |value| format!("{} min", value.round() as u16),
        ) {
            actions.push(Action::SetSleep(sleep.round() as u16));
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Changes update the in-memory snapshot immediately; no HID report is sent.",
            )
            .size(11.5)
            .color(p.faint),
        );
    });
}

fn tab_buttons(
    ui: &mut Ui,
    p: &Palette,
    state: &AppState,
    snapshot: &DeviceSnapshot,
    actions: &mut Vec<Action>,
) {
    let selected = state.selected_button;
    let binding = snapshot
        .buttons
        .iter()
        .find(|button| button.index == selected)
        .or_else(|| snapshot.buttons.first());
    let available = ui.available_width();
    let (left_w, right_w) = widgets::split_widths(available, 14.0, 0.44);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, left_w, |ui| {
            widgets::card(ui, p, |ui| {
                widgets::section_header(ui, p, "Buttons", "Select a physical button to remap.");
                ui.add_space(4.0);
                ui.vertical_centered(|ui| {
                    if let Some(texture) = state
                        .textures
                        .func
                        .as_ref()
                        .or(state.textures.thumb.as_ref())
                    {
                        widgets::device_picture(ui, p, Some(texture), 240.0, 138.0, Icon::Mouse);
                    } else {
                        widgets::mouse_art(ui, p, 132.0, 112.0);
                    }
                });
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
        ui.add_space(14.0);
        widgets::column(ui, right_w, |ui| {
            widgets::card(ui, p, |ui| {
                if let Some(binding) = binding {
                    widgets::section_header(
                        ui,
                        p,
                        &format!("Action for {}", binding.name),
                        "Assign one of the vendor-style actions (mock).",
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Current").size(12.0).color(p.muted));
                        widgets::badge(ui, p, &binding.action, p.accent, p.accent_soft);
                    });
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
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "Button remapping is stored in the demo snapshot; real macro payload encoding is documented as a later phase.",
                        )
                        .size(11.5)
                        .color(p.faint),
                    );
                }
            });
        });
    });
}

fn tab_lighting(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot, actions: &mut Vec<Action>) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Lighting",
            "Effect, colour, brightness and speed for the mock device.",
        );
        ui.add_space(8.0);
        ui.label(RichText::new("Effect").size(13.0).color(p.muted));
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
        ui.add_space(8.0);
        ui.label(RichText::new("Colour").size(13.0).color(p.muted));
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
        ui.add_space(8.0);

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
        ui.add_space(8.0);
        ui.label(RichText::new("Preview (mock)").size(12.5).color(p.muted));
        let color = parse_hex_color(&snapshot.lighting.color).unwrap_or(p.accent);
        widgets::lighting_preview(
            ui,
            p,
            color,
            snapshot.lighting.effect.id(),
            snapshot.lighting.brightness,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("Lighting writes are mocked; no LED report is sent to a device.")
                .size(11.5)
                .color(p.faint),
        );
    });
}

fn tab_firmware(ui: &mut Ui, p: &Palette, snapshot: &DeviceSnapshot) {
    widgets::card(ui, p, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                widgets::section_header(
                    ui,
                    p,
                    "Firmware",
                    "Read-only in this milestone; flashing stays out of scope.",
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::badge(ui, p, "OFFLINE", p.warn, p.warn_soft);
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&snapshot.firmware.current)
                    .size(30.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(RichText::new("installed").size(12.0).color(p.muted));
        });
        ui.add_space(6.0);
        widgets::info_row(ui, p, "Latest known", "Not checked (offline)", false);
        widgets::info_row(
            ui,
            p,
            "Update mechanism",
            update_mechanism(&snapshot.driver),
            false,
        );
        widgets::info_row(ui, p, "Manifest model", &snapshot.model, false);
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);

        let frame = egui::Frame::new()
            .fill(p.warn_soft)
            .corner_radius(14.0)
            .inner_margin(egui::Margin::symmetric(14, 12))
            .stroke(Stroke::new(1.0, with_alpha(p.warn, 80)));
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                widgets::draw_icon(
                    ui.painter(),
                    egui::Rect::from_center_size(rect.center(), vec2(17.0, 17.0)),
                    Icon::Warning,
                    p.warn,
                    1.6,
                );
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Firmware updates are disabled in the demo build")
                            .size(13.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(
                            "The protocol notes cover the SMP, WCH and bootloader flows for a future, explicitly opt-in phase with backups and recovery guidance.",
                        )
                        .size(11.5)
                        .color(p.muted),
                    );
                });
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_enabled(
                false,
                egui::Button::new(RichText::new("Check for updates").size(13.0)),
            );
            ui.add_enabled(
                false,
                egui::Button::new(RichText::new("Update firmware").size(13.0)),
            );
        });
        ui.label(
            RichText::new("Reference: docs/protocol.md · Firmware download base: hwsoft.rapoo.com/RapooDriver/Firmware")
                .size(11.5)
                .color(p.faint),
        );
    });
}

fn tab_device_settings(
    ui: &mut Ui,
    p: &Palette,
    snapshot: &DeviceSnapshot,
    actions: &mut Vec<Action>,
) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Device settings",
            "Profile slots, identity and safety boundaries.",
        );
        ui.add_space(8.0);
        ui.label(RichText::new("Active profile").size(13.0).color(p.muted));
        ui.horizontal_wrapped(|ui| {
            for index in 0..5_u8 {
                let label = format!("Profile {}", index + 1);
                if widgets::choice_chip(ui, p, &label, snapshot.profile_index == index).clicked() {
                    actions.push(Action::SetProfile(index));
                }
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);
        widgets::info_row(ui, p, "Model", &snapshot.model, false);
        let catalog_entry = Catalog::global().find(&snapshot.model);
        widgets::info_row(
            ui,
            p,
            "Main control",
            catalog_entry
                .map(|entry| entry.main_control.as_str())
                .unwrap_or(&snapshot.model),
            false,
        );
        widgets::info_row(ui, p, "Driver", &snapshot.driver, false);
        widgets::info_row(
            ui,
            p,
            "USB IDs",
            &format!("{:04x}:{:04x}", snapshot.vid, snapshot.pid),
            true,
        );
        widgets::info_row(
            ui,
            p,
            "Manifest regions",
            catalog_entry
                .map(|entry| entry.regions.join(", "))
                .as_deref()
                .unwrap_or("global"),
            false,
        );
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
            widgets::draw_icon(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), vec2(17.0, 17.0)),
                Icon::Lock,
                p.muted,
                1.5,
            );
            ui.label(
                RichText::new("Factory reset and config writes are disabled in this build.")
                    .size(12.5)
                    .color(p.muted),
            );
        });
        ui.add_space(4.0);
        ui.add_enabled(
            false,
            egui::Button::new(RichText::new("Factory reset (disabled)").size(13.0)),
        );
    });
}

fn update_mechanism(driver: &str) -> &'static str {
    match driver {
        "VT_nrf54L" => "SMP/CBOR + WCH staged (documented, not enabled)",
        "VT_nrf54L_Base" | "Telink_Base" => "Base staged modules (WCH / Nordic / screen)",
        "TelinkKeyboard" => "Telink bootloader / WCH",
        "GCOME_AP" => "GCOME_AP bootloader",
        "VT_CH584" | "CH585M" => "CH585 WCH serial updater",
        _ => "Manifest-defined update channel",
    }
}

fn list_row(ui: &mut Ui, p: &Palette, name: &str, action: &str, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 40.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 12.0, p.accent_soft);
        painter.rect_stroke(
            rect,
            12.0,
            Stroke::new(1.0, with_alpha(p.accent, 100)),
            StrokeKind::Inside,
        );
    } else if response.hovered() {
        painter.rect_filled(rect, 12.0, p.subtle_fill());
    }
    painter.text(
        egui::Pos2::new(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.0),
        p.text,
    );
    painter.text(
        egui::Pos2::new(rect.right() - 12.0, rect.center().y),
        Align2::RIGHT_CENTER,
        action,
        FontId::proportional(12.0),
        if selected { p.accent } else { p.muted },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn color_swatch(ui: &mut Ui, p: &Palette, hex: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    let color = parse_hex_color(hex).unwrap_or(p.accent);
    let painter = ui.painter();
    if selected {
        painter.circle_stroke(rect.center(), 16.0, Stroke::new(2.0, p.accent));
    } else if response.hovered() {
        painter.circle_stroke(rect.center(), 16.0, Stroke::new(1.0, p.border));
    }
    painter.circle_filled(rect.center(), 12.0, color);
    painter.circle_stroke(
        rect.center(),
        12.0,
        Stroke::new(1.0, with_alpha(Color32::BLACK, 30)),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
