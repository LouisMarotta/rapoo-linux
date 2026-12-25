//! View modules and the shared top navigation bar.

pub mod device;
pub mod settings;

use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, vec2};

use crate::app::{Action, AppState, Page};
use crate::theme::Palette;
use crate::widgets::{self, Icon};

/// Persistent top bar: brand, page tabs and theme toggle.
pub fn top_bar(ui: &mut Ui, state: &AppState, p: &Palette, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        let (logo_rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
        ui.painter().rect_filled(logo_rect, 7.0, p.accent);
        widgets::draw_icon(
            ui.painter(),
            egui::Rect::from_center_size(logo_rect.center(), vec2(16.0, 16.0)),
            Icon::Mouse,
            p.on_accent,
            1.5,
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new("Rapoo Linux")
                .size(15.0)
                .strong()
                .color(p.text),
        );
        ui.add_space(16.0);

        if widgets::nav_tab(ui, p, Icon::Mouse, "Device", state.page == Page::Device).clicked() {
            actions.push(Action::Navigate(Page::Device));
        }
        if widgets::nav_tab(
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
            ui.add_space(24.0);
            let theme_icon = if p.dark { Icon::Sun } else { Icon::Moon };
            if widgets::icon_button(ui, p, theme_icon, "Toggle light/dark").clicked() {
                actions.push(Action::ToggleTheme);
            }
            ui.label(RichText::new("Demo mode").size(12.0).color(p.faint))
                .on_hover_text("Hardware access is disabled in this build.");
        });
    });
    ui.add_space(4.0);
    widgets::divider(ui, p);
    ui.add_space(4.0);
}
