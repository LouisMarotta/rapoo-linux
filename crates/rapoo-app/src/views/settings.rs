//! Application settings: appearance, safety, shared core and about.

use eframe::egui::{
    self, Align2, CursorIcon, FontId, RichText, Sense, Stroke, StrokeKind, Ui, vec2,
};

use crate::app::{Action, AppState};
use crate::theme::{ACCENTS, Palette, ThemeMode, color_from_u32, with_alpha};
use crate::widgets::{self, Icon};

/// Render the settings page.
pub fn show(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    ui.label(
        RichText::new("SETTINGS")
            .size(11.0)
            .strong()
            .color(p.accent),
    );
    ui.label(
        RichText::new("Preferences")
            .size(30.0)
            .strong()
            .color(p.text),
    );
    ui.label(
        RichText::new("Everything is local to this process; nothing is persisted or uploaded yet.")
            .size(13.5)
            .color(p.muted),
    );
    ui.add_space(14.0);

    // Appearance
    widgets::card(ui, p, |ui| {
        widgets::section_header(
            ui,
            p,
            "Appearance",
            "Pick a theme and an accent. The palette drives every custom widget.",
        );
        ui.add_space(8.0);
        let available = ui.available_width();
        let (left_w, right_w) = widgets::split_widths(available, 14.0, 0.5);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            widgets::column(ui, left_w, |ui| {
                if theme_tile(ui, p, ThemeMode::Light, state.theme == ThemeMode::Light).clicked() {
                    actions.push(Action::SetTheme(ThemeMode::Light));
                }
            });
            ui.add_space(14.0);
            widgets::column(ui, right_w, |ui| {
                if theme_tile(ui, p, ThemeMode::Dark, state.theme == ThemeMode::Dark).clicked() {
                    actions.push(Action::SetTheme(ThemeMode::Dark));
                }
            });
        });
        ui.add_space(10.0);
        ui.label(RichText::new("Accent").size(12.5).color(p.muted));
        ui.horizontal_wrapped(|ui| {
            for (index, (name, hex)) in ACCENTS.iter().enumerate() {
                let selected = state.accent == index;
                let (rect, response) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
                let color = color_from_u32(*hex);
                let painter = ui.painter();
                if selected {
                    painter.circle_stroke(rect.center(), 17.0, Stroke::new(2.0, color));
                } else if response.hovered() {
                    painter.circle_stroke(rect.center(), 17.0, Stroke::new(1.0, p.border));
                }
                painter.circle_filled(rect.center(), 12.0, color);
                let response = response
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(*name);
                if response.clicked() {
                    actions.push(Action::SetAccent(index));
                }
            }
            ui.label(
                RichText::new(ACCENTS[state.accent.min(ACCENTS.len() - 1)].0)
                    .size(12.0)
                    .color(p.muted),
            );
        });
    });

    ui.add_space(14.0);

    // Safety + shared core
    let available = ui.available_width();
    let (left_w, right_w) = widgets::split_widths(available, 14.0, 0.5);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        widgets::column(ui, left_w, |ui| {
            widgets::card(ui, p, |ui| {
                widgets::section_header(
                    ui,
                    p,
                    "Safety & privacy",
                    "Rails that stay on in this milestone.",
                );
                ui.add_space(4.0);
                widgets::info_row(ui, p, "Hardware backend", "Mock only", false);
                widgets::info_row(ui, p, "/dev/hidraw", "Never opened", false);
                widgets::info_row(ui, p, "Device writes", "Disabled", false);
                widgets::info_row(ui, p, "Network access", "None", false);
                widgets::info_row(ui, p, "Telemetry / ads", "None", false);
                widgets::info_row(ui, p, "Account required", "No", false);
                ui.add_space(6.0);
                widgets::divider(ui, p);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                    widgets::draw_icon(
                        ui.painter(),
                        egui::Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
                        Icon::Lock,
                        p.good,
                        1.5,
                    );
                    ui.label(
                        RichText::new("The real hidraw transport is a separate, opt-in phase.")
                            .size(11.5)
                            .color(p.muted),
                    );
                });
            });
        });
        ui.add_space(14.0);
        widgets::column(ui, right_w, |ui| {
            widgets::card(ui, p, |ui| {
                widgets::section_header(
                    ui,
                    p,
                    "Shared core",
                    "The CLI and GUI consume the same Rust crate.",
                );
                ui.add_space(6.0);
                for path in [
                    "crates/rapoo-core/src/protocol/",
                    "crates/rapoo-core/data/catalog.json",
                    "crates/rapoo-cli/src/main.rs",
                    "docs/protocol.md",
                    "AGENTS.md",
                ] {
                    ui.horizontal(|ui| {
                        let (icon_rect, _) = ui.allocate_exact_size(vec2(13.0, 13.0), Sense::hover());
                        widgets::draw_icon(
                            ui.painter(),
                            icon_rect,
                            Icon::ChevronRight,
                            p.accent,
                            1.4,
                        );
                        ui.label(RichText::new(path).monospace().size(11.5).color(p.text));
                    });
                }
                ui.add_space(6.0);
                widgets::divider(ui, p);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "CLI: rapoo list · info · models · dpi · perf · lighting · protocol · doctor · shell",
                    )
                    .size(11.5)
                    .color(p.muted),
                );
            });
        });
    });

    ui.add_space(14.0);

    widgets::card(ui, p, |ui| {
        widgets::section_header(ui, p, "About", "Rapoo Linux native shell");
        ui.add_space(4.0);
        widgets::info_row(
            ui,
            p,
            "Version",
            &format!("{} (milestone 0)", env!("CARGO_PKG_VERSION")),
            false,
        );
        widgets::info_row(ui, p, "UI stack", "Rust + egui/eframe (glow)", false);
        widgets::info_row(ui, p, "Runtime", "No Electron, no WebView, no JS", false);
        widgets::info_row(ui, p, "License", "MIT OR Apache-2.0", false);
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Unofficial community project. Not affiliated with or endorsed by Rapoo. Device names and protocol details were derived from the public AHUB 2.0 web driver for interoperability.",
            )
            .size(11.5)
            .color(p.faint),
        );
    });
}

fn theme_tile(ui: &mut Ui, p: &Palette, mode: ThemeMode, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 86.0), Sense::click());
    let painter = ui.painter();
    let fill = if selected {
        p.accent_soft
    } else if response.hovered() {
        p.subtle_fill()
    } else {
        p.panel_strong
    };
    painter.rect_filled(rect, 16.0, fill);
    painter.rect_stroke(
        rect,
        16.0,
        Stroke::new(
            if selected { 1.5 } else { 1.0 },
            if selected { p.accent } else { p.border },
        ),
        StrokeKind::Inside,
    );
    let icon_center = egui::Pos2::new(rect.left() + 34.0, rect.center().y);
    painter.circle_filled(icon_center, 18.0, with_alpha(p.accent, 34));
    widgets::draw_icon(
        painter,
        egui::Rect::from_center_size(icon_center, vec2(19.0, 19.0)),
        if mode == ThemeMode::Light {
            Icon::Sun
        } else {
            Icon::Moon
        },
        p.accent,
        1.6,
    );
    let (title, subtitle) = match mode {
        ThemeMode::Light => ("Light glass", "Airy, bright and low-contrast surfaces"),
        ThemeMode::Dark => ("Dark glass", "Deep panels with soft accent glows"),
    };
    painter.text(
        egui::Pos2::new(rect.left() + 64.0, rect.center().y - 10.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(15.0),
        p.text,
    );
    painter.text(
        egui::Pos2::new(rect.left() + 64.0, rect.center().y + 11.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.5),
        p.muted,
    );
    if selected {
        let check_center = egui::Pos2::new(rect.right() - 26.0, rect.center().y);
        painter.circle_filled(check_center, 12.0, p.accent);
        widgets::draw_icon(
            painter,
            egui::Rect::from_center_size(check_center, vec2(13.0, 13.0)),
            Icon::Check,
            p.on_accent,
            1.8,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}
