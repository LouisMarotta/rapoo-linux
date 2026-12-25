//! Application settings.

use eframe::egui::{RichText, Ui};

use crate::app::{Action, AppState};
use crate::theme::{Palette, ThemeMode};
use crate::widgets;

/// Render the settings page.
pub fn show(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    ui.set_max_width(720.0);
    ui.label(RichText::new("Settings").size(20.0).strong().color(p.text));
    ui.add_space(12.0);

    widgets::card(ui, p, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new("Appearance")
                .size(14.0)
                .strong()
                .color(p.text),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Theme").size(13.0).color(p.muted));
            ui.add_space(12.0);
            if widgets::choice_chip(ui, p, "Light", state.theme == ThemeMode::Light).clicked() {
                actions.push(Action::SetTheme(ThemeMode::Light));
            }
            if widgets::choice_chip(ui, p, "Dark", state.theme == ThemeMode::Dark).clicked() {
                actions.push(Action::SetTheme(ThemeMode::Dark));
            }
        });
    });

    ui.add_space(12.0);

    widgets::card(ui, p, |ui| {
        ui.label(RichText::new("About").size(14.0).strong().color(p.text));
        ui.add_space(6.0);
        widgets::info_row(ui, p, "Version", env!("CARGO_PKG_VERSION"), false);
        widgets::info_row(ui, p, "Mode", state.mode_label(), false);
        ui.add_space(6.0);
        ui.label(
            RichText::new("Unofficial community project. Not affiliated with Rapoo.")
                .size(12.0)
                .color(p.faint),
        );
    });
}
