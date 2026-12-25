//! Phosphor icon subset and semantic icon mapping.
//!
//! The `subset!` macro generates a tiny TTF containing only the glyphs used by
//! the app, instead of shipping the full ~478 KB Phosphor font. Icons are
//! registered as a fallback for proportional text, so they render inline in
//! labels and via `widgets::draw_icon`.

use crate::widgets::Icon;

egui_phosphor::subset! {
    pub mod phosphor {
        use regular::{
            ARROW_CLOCKWISE, BATTERY_HIGH, CARET_RIGHT, CHECK, CROSSHAIR, CPU, GEAR, GRID_FOUR,
            HOUSE, INFO, KEY, KEYBOARD, LIGHTBULB, LIGHTNING, LOCK_SIMPLE, MOON, MOUSE, PALETTE,
            SHIELD_CHECK, SLIDERS_HORIZONTAL, SPARKLE, STACK, SUN, TERMINAL, WARNING,
        };
    }
}

/// Install the subsetted Phosphor font into egui's font definitions.
pub fn install_fonts(fonts: &mut eframe::egui::FontDefinitions) {
    phosphor::regular::add_to_fonts(fonts);
}

/// Map a semantic [`Icon`] to its Phosphor glyph.
pub const fn glyph(icon: Icon) -> &'static str {
    match icon {
        Icon::Home => phosphor::regular::HOUSE,
        Icon::Mouse => phosphor::regular::MOUSE,
        Icon::Gear => phosphor::regular::GEAR,
        Icon::Shield => phosphor::regular::SHIELD_CHECK,
        Icon::Sun => phosphor::regular::SUN,
        Icon::Moon => phosphor::regular::MOON,
        Icon::Battery => phosphor::regular::BATTERY_HIGH,
        Icon::Bolt => phosphor::regular::LIGHTNING,
        Icon::Palette => phosphor::regular::PALETTE,
        Icon::Sliders => phosphor::regular::SLIDERS_HORIZONTAL,
        Icon::Keyboard => phosphor::regular::KEYBOARD,
        Icon::Lock => phosphor::regular::LOCK_SIMPLE,
        Icon::Info => phosphor::regular::INFO,
        Icon::Check => phosphor::regular::CHECK,
        Icon::ChevronRight => phosphor::regular::CARET_RIGHT,
        Icon::Sparkle => phosphor::regular::SPARKLE,
        Icon::Warning => phosphor::regular::WARNING,
        Icon::Layers => phosphor::regular::STACK,
        Icon::Crosshair => phosphor::regular::CROSSHAIR,
        Icon::Key => phosphor::regular::KEY,
        Icon::Bulb => phosphor::regular::LIGHTBULB,
        Icon::Chip => phosphor::regular::CPU,
        Icon::Grid => phosphor::regular::GRID_FOUR,
        Icon::Reset => phosphor::regular::ARROW_CLOCKWISE,
        Icon::Terminal => phosphor::regular::TERMINAL,
    }
}
