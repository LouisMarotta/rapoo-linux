//! Home dashboard.

use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, vec2};
use rapoo_core::catalog::Catalog;
use rapoo_core::model::DeviceKind;

use crate::app::{Action, AppState, Page};
use crate::theme::{Palette, with_alpha};
use crate::widgets::{self, Icon};

/// Render the home dashboard.
pub fn show(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    let snapshot = state.demo.snapshot();
    let stats = Catalog::global().stats();

    ui.label(
        RichText::new("LOCAL-FIRST CONTROL CENTER")
            .size(11.0)
            .strong()
            .color(p.accent),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new("Your gear, without the bloat.")
            .size(34.0)
            .strong()
            .color(p.text),
    );
    ui.label(
        RichText::new(
            "A native Rust companion for Rapoo mice, keyboards and docks. Same shared core as the CLI — no account, no ads, no telemetry.",
        )
        .size(14.0)
        .color(p.muted),
    );
    ui.add_space(16.0);

    // Hero card + safety card
    let available = ui.available_width();
    let (left_w, right_w) = widgets::split_widths(available, 18.0, 0.67);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, left_w, |ui| {
            hero_card(ui, p, state, actions);
        });
        ui.add_space(18.0);
        widgets::column(ui, right_w, |ui| {
            safety_card(ui, p);
        });
    });

    ui.add_space(18.0);

    // Stats row
    let gap = 14.0;
    let card_w = ((ui.available_width() - gap * 3.0) / 4.0).max(120.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::metric_card(
            ui,
            p,
            card_w,
            Icon::Layers,
            "SUPPORTED MODELS",
            &stats.global.to_string(),
            "in the embedded catalog",
        );
        ui.add_space(gap);
        widgets::metric_card(
            ui,
            p,
            card_w,
            Icon::Mouse,
            "MICE",
            &stats.mice.to_string(),
            "manifest-driven profiles",
        );
        ui.add_space(gap);
        widgets::metric_card(
            ui,
            p,
            card_w,
            Icon::Keyboard,
            "KEYBOARDS",
            &stats.keyboards.to_string(),
            "lighting, keys, performance",
        );
        ui.add_space(gap);
        widgets::metric_card(
            ui,
            p,
            card_w,
            Icon::Chip,
            "DOCKS & RECEIVERS",
            &(stats.bases + stats.dongles).to_string(),
            "bases and dongles",
        );
    });

    if !state.textures.featured.is_empty() {
        ui.add_space(18.0);
        gallery_card(ui, p, &state.textures.featured);
    }

    ui.add_space(18.0);

    // Families + CLI
    let available = ui.available_width();
    let (left_w, right_w) = widgets::split_widths(available, 18.0, 0.55);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, left_w, |ui| {
            families_card(ui, p, &stats);
        });
        ui.add_space(18.0);
        widgets::column(ui, right_w, |ui| {
            cli_card(ui, p);
        });
    });

    ui.add_space(18.0);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(
                "Unofficial community project · Not affiliated with Rapoo · No account, no ads, no cloud",
            )
            .size(11.5)
            .color(p.faint),
        );
    });

    let _ = (snapshot, actions);
}

fn hero_card(ui: &mut Ui, p: &Palette, state: &AppState, actions: &mut Vec<Action>) {
    let snapshot = state.demo.snapshot();
    widgets::card(ui, p, |ui| {
        ui.horizontal_top(|ui| {
            if let Some(texture) = state.textures.thumb.as_ref() {
                widgets::device_picture(ui, p, Some(texture), 196.0, 220.0, Icon::Mouse);
            } else {
                widgets::mouse_art(ui, p, 188.0, 238.0);
            }
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    widgets::badge(ui, p, "CONNECTED", p.good, p.good_soft);
                    widgets::badge(ui, p, "DEMO · NO HARDWARE", p.warn, p.warn_soft);
                    widgets::badge(
                        ui,
                        p,
                        &format!("PROFILE {}", snapshot.profile_index + 1),
                        p.accent,
                        p.accent_soft,
                    );
                    widgets::badge(ui, p, &snapshot.driver, p.accent, p.accent_soft);
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(&snapshot.name)
                        .size(27.0)
                        .strong()
                        .color(p.text),
                );
                ui.label(
                    RichText::new(format!(
                        "Rapoo {} · {:04x}:{:04x} · 2.4 GHz receiver (mock)",
                        snapshot.model, snapshot.vid, snapshot.pid
                    ))
                    .size(12.5)
                    .color(p.muted),
                );
                ui.add_space(14.0);

                ui.horizontal(|ui| {
                    widgets::battery_ring(ui, p, 58.0, snapshot.battery);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new("Battery").size(12.0).color(p.muted));
                        ui.label(
                            RichText::new(format!(
                                "{}% · {}",
                                snapshot.battery,
                                snapshot.battery_label()
                            ))
                            .size(15.0)
                            .strong()
                            .color(p.text),
                        );
                    });
                    ui.add_space(16.0);
                    let active = &snapshot.dpi.stages[snapshot.dpi.active];
                    widgets::stat_block(ui, p, 86.0, "ACTIVE DPI", &active.x.to_string());
                    ui.add_space(6.0);
                    widgets::stat_block(
                        ui,
                        p,
                        90.0,
                        "POLLING",
                        &format!("{} Hz", snapshot.performance.polling_hz),
                    );
                });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, p, "Open device").clicked() {
                        actions.push(Action::Navigate(Page::Device));
                    }
                    ui.add_space(4.0);
                    if widgets::ghost_button(ui, p, "DPI settings").clicked() {
                        actions.push(Action::Navigate(Page::Device));
                        actions.push(Action::SelectTab(crate::app::DeviceTab::Dpi));
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Snapshot is generated in memory. No USB or HID request is made by this build.",
                    )
                    .size(11.5)
                    .color(p.faint),
                );
            });
        });
    });
}

fn safety_card(ui: &mut Ui, p: &Palette) {
    widgets::card(ui, p, |ui| {
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            ui.painter()
                .circle_filled(icon_rect.center(), 17.0, p.good_soft);
            widgets::draw_icon(
                ui.painter(),
                egui::Rect::from_center_size(icon_rect.center(), vec2(18.0, 18.0)),
                Icon::Shield,
                p.good,
                1.6,
            );
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Hardware access is off")
                        .size(16.0)
                        .strong()
                        .color(p.text),
                );
                ui.label(
                    RichText::new("Safe by default for planning and UI work.")
                        .size(12.0)
                        .color(p.muted),
                );
            });
        });
        ui.add_space(10.0);
        safety_item(
            ui,
            p,
            Icon::Check,
            "Mock backend only",
            "Every value is deterministic demo state.",
        );
        safety_item(
            ui,
            p,
            Icon::Check,
            "No /dev/hidraw opened",
            "The real transport is not in this milestone.",
        );
        safety_item(
            ui,
            p,
            Icon::Check,
            "No network, no telemetry",
            "No cloud login, ads or analytics.",
        );
        ui.add_space(6.0);
        widgets::divider(ui, p);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            widgets::draw_icon(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
                Icon::Lock,
                p.muted,
                1.5,
            );
            ui.label(
                RichText::new("Read-only safety rail")
                    .size(12.5)
                    .color(p.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::badge(ui, p, "LOCKED ON", p.good, p.good_soft);
            });
        });
    });
}

fn safety_item(ui: &mut Ui, p: &Palette, icon: Icon, title: &str, detail: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
        widgets::draw_icon(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
            icon,
            p.good,
            1.6,
        );
        ui.vertical(|ui| {
            ui.add_space(1.0);
            ui.label(RichText::new(title).size(13.0).strong().color(p.text));
            ui.label(RichText::new(detail).size(11.5).color(p.muted));
        });
    });
}

fn gallery_card(ui: &mut Ui, p: &Palette, featured: &[crate::textures::FeaturedTexture]) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Device gallery",
            "Cached from the official AHUB asset tree and loaded offline.",
        );
        ui.add_space(6.0);
        let count = featured.len() as f32;
        let gap = 12.0;
        let item_w = ((ui.available_width() - gap * (count - 1.0)) / count).max(140.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, item) in featured.iter().enumerate() {
                if index > 0 {
                    ui.add_space(gap);
                }
                widgets::column(ui, item_w, |ui| {
                    egui::Frame::new()
                        .fill(p.subtle_fill())
                        .corner_radius(16.0)
                        .inner_margin(egui::Margin::symmetric(10, 10))
                        .show(ui, |ui| {
                            ui.set_min_width(item_w - 20.0);
                            ui.vertical_centered(|ui| {
                                widgets::device_picture(
                                    ui,
                                    p,
                                    Some(&item.texture),
                                    item_w - 24.0,
                                    100.0,
                                    Icon::Mouse,
                                );
                                ui.label(
                                    RichText::new(&item.model).size(13.0).strong().color(p.text),
                                );
                                ui.label(
                                    RichText::new(item.kind.label()).size(11.0).color(p.muted),
                                );
                            });
                        });
                });
            }
        });
    });
}

fn families_card(ui: &mut Ui, p: &Palette, stats: &rapoo_core::CatalogStats) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Supported families",
            "Extracted from the 108 manifests bundled by AHUB 2.0.",
        );
        ui.add_space(4.0);
        let catalog = Catalog::global();
        let rows = [
            (DeviceKind::Mouse, Icon::Mouse, "Mice", stats.mice),
            (
                DeviceKind::Keyboard,
                Icon::Keyboard,
                "Keyboards",
                stats.keyboards,
            ),
            (DeviceKind::Base, Icon::Layers, "Bases / docks", stats.bases),
            (DeviceKind::Dongle, Icon::Chip, "Dongles", stats.dongles),
        ];
        for (kind, icon, label, count) in rows {
            let samples: Vec<&str> = catalog
                .filter(Some(kind), false, "")
                .into_iter()
                .take(3)
                .map(|entry| entry.model.as_str())
                .collect();
            family_row(
                ui,
                p,
                icon,
                label,
                count,
                stats.global,
                &samples.join(" · "),
            );
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn family_row(
    ui: &mut Ui,
    p: &Palette,
    icon: Icon,
    label: &str,
    count: usize,
    total: usize,
    samples: &str,
) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 13.0, p.accent_soft);
        widgets::draw_icon(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), vec2(14.0, 14.0)),
            icon,
            p.accent,
            1.5,
        );
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).size(13.0).strong().color(p.text));
                ui.label(RichText::new(format!("{count}")).size(13.0).color(p.accent));
            });
            ui.label(RichText::new(samples).size(11.0).color(p.faint));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(2.0);
            let fraction = if total == 0 {
                0.0
            } else {
                count as f32 / total as f32
            };
            ui.allocate_ui_with_layout(
                vec2(120.0, 8.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    widgets::progress_bar(ui, p, fraction, p.accent);
                },
            );
        });
    });
}

fn cli_card(ui: &mut Ui, p: &Palette) {
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Try the shared core",
            "Every command runs against the same in-memory backend.",
        );
        ui.add_space(6.0);
        let commands = [
            "rapoo list",
            "rapoo info",
            "rapoo dpi set 1 3200 3200",
            "rapoo protocol encode-read 0x0880",
            "rapoo shell",
        ];
        for command in commands {
            let frame = egui::Frame::new()
                .fill(p.subtle_fill())
                .corner_radius(10.0)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .stroke(egui::Stroke::new(1.0, with_alpha(p.border, 255)));
            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("›").size(13.0).strong().color(p.accent));
                    ui.label(RichText::new(command).monospace().size(12.0).color(p.text));
                });
            });
        }
        ui.add_space(2.0);
        ui.label(
            RichText::new("Native shell also available via `rapoo shell`.")
                .size(11.5)
                .color(p.faint),
        );
    });
}
