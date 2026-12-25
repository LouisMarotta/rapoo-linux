//! Phosphor icon subset and semantic icon mapping.

use crate::widgets::Icon;

egui_phosphor::subset! {
    pub mod phosphor {
        use regular::{
            CPU, CROSSHAIR, LIGHTBULB, GEAR, KEY, LIGHTNING, MOON, MOUSE, SLIDERS, SUN,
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
        Icon::Mouse => phosphor::regular::MOUSE,
        Icon::Sliders => phosphor::regular::SLIDERS,
        Icon::Gear => phosphor::regular::GEAR,
        Icon::Sun => phosphor::regular::SUN,
        Icon::Moon => phosphor::regular::MOON,
        Icon::Crosshair => phosphor::regular::CROSSHAIR,
        Icon::Bolt => phosphor::regular::LIGHTNING,
        Icon::Key => phosphor::regular::KEY,
        Icon::Bulb => phosphor::regular::LIGHTBULB,
        Icon::Chip => phosphor::regular::CPU,
    }
}
