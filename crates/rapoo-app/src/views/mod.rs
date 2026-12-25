//! View modules and the shared top navigation bar.

pub mod device;
pub mod home;
pub mod settings;

use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, vec2};

use crate::app::{Action, AppState, Page};
use crate::theme::Palette;
use crate::widgets::{self, Icon};

/// Persistent top bar: brand, navigation pills, demo badge, theme and settings.
pub fn top_bar(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(28.0);
        let (logo_rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
        ui.painter().rect_filled(logo_rect, 12.0, p.accent);
        widgets::draw_icon(
            ui.painter(),
            egui::Rect::from_center_size(logo_rect.center(), vec2(19.0, 19.0)),
            Icon::Mouse,
            p.on_accent,
            1.7,
        );
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.add_space(1.0);
            ui.label(
                RichText::new("Rapoo Linux")
                    .size(15.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(RichText::new("native hub").size(10.5).color(p.faint));
        });
        ui.add_space(16.0);

        if widgets::nav_pill(ui, p, Icon::Home, "Home", state.page == Page::Home).clicked() {
            actions.push(Action::Navigate(Page::Home));
        }
        if widgets::nav_pill(ui, p, Icon::Mouse, "Device", state.page == Page::Device).clicked() {
            actions.push(Action::Navigate(Page::Device));
        }
        if widgets::nav_pill(
            ui,
            p,
            Icon::Sliders,
            "Settings",
            state.page == Page::Settings,
        )
        .clicked()
        {
            actions.push(Action::Navigate(Page::Settings));
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(28.0);
            if widgets::icon_button(ui, p, Icon::Gear, "Settings").clicked() {
                actions.push(Action::Navigate(Page::Settings));
            }
            let theme_icon = if p.dark { Icon::Sun } else { Icon::Moon };
            if widgets::icon_button(ui, p, theme_icon, "Toggle light/dark").clicked() {
                actions.push(Action::ToggleTheme);
            }
            widgets::badge(ui, p, "DEMO · HARDWARE OFF", p.warn, p.warn_soft);
        });
    });
    ui.add_space(4.0);
}
