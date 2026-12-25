//! Flat, high-contrast color tokens and egui style setup.

use eframe::egui::{self, Color32, Context, FontId, Stroke, TextStyle, ThemePreference};

/// Selected appearance mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    /// Light appearance.
    Light,
    /// Dark appearance.
    Dark,
}

impl ThemeMode {
    /// Toggle between light and dark.
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Resolved color tokens for one theme.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// True for dark mode.
    pub dark: bool,
    /// Window background.
    pub bg: Color32,
    /// Card/panel surface.
    pub panel: Color32,
    /// Slightly stronger surface for nested controls.
    pub panel_strong: Color32,
    /// Card outline.
    pub panel_stroke: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text.
    pub muted: Color32,
    /// Tertiary text.
    pub faint: Color32,
    /// Accent fill.
    pub accent: Color32,
    /// Accent hover fill.
    pub accent_hover: Color32,
    /// Low-alpha accent wash.
    pub accent_soft: Color32,
    /// Text/icon color on top of accent.
    pub on_accent: Color32,
    /// Positive status.
    pub good: Color32,
    /// Hairline borders.
    pub border: Color32,
    /// Track/disabled fill.
    pub track: Color32,
}

impl Palette {
    /// Build a palette for the selected theme.
    pub fn new(theme: ThemeMode) -> Self {
        match theme {
            ThemeMode::Light => Self {
                dark: false,
                bg: rgb(0xF4, 0xF5, 0xF7),
                panel: rgb(0xFF, 0xFF, 0xFF),
                panel_strong: rgb(0xFF, 0xFF, 0xFF),
                panel_stroke: rgb(0xE3, 0xE6, 0xEB),
                text: rgb(0x14, 0x17, 0x1C),
                muted: rgb(0x5F, 0x6B, 0x7A),
                faint: rgb(0x8A, 0x94, 0xA3),
                accent: rgb(0x25, 0x63, 0xEB),
                accent_hover: rgb(0x1D, 0x4E, 0xD8),
                accent_soft: rgb(0xEA, 0xF1, 0xFF),
                on_accent: Color32::WHITE,
                good: rgb(0x12, 0x80, 0x5C),
                border: rgb(0xE3, 0xE6, 0xEB),
                track: rgb(0xEE, 0xF0, 0xF3),
            },
            ThemeMode::Dark => Self {
                dark: true,
                bg: rgb(0x10, 0x11, 0x13),
                panel: rgb(0x18, 0x1A, 0x1D),
                panel_strong: rgb(0x1D, 0x20, 0x24),
                panel_stroke: rgb(0x2A, 0x2D, 0x33),
                text: rgb(0xF1, 0xF3, 0xF5),
                muted: rgb(0x9A, 0xA3, 0xAF),
                faint: rgb(0x6B, 0x72, 0x80),
                accent: rgb(0x4D, 0x8D, 0xFF),
                accent_hover: rgb(0x6A, 0xA0, 0xFF),
                accent_soft: rgba(77, 141, 255, 36),
                on_accent: Color32::WHITE,
                good: rgb(0x34, 0xC3, 0x8F),
                border: rgb(0x2A, 0x2D, 0x33),
                track: rgb(0x24, 0x27, 0x2C),
            },
        }
    }

    /// Slightly different fill for hovered/selected rows.
    pub fn subtle_fill(&self) -> Color32 {
        if self.dark {
            rgba(255, 255, 255, 8)
        } else {
            rgba(15, 23, 42, 8)
        }
    }
}

/// Apply the egui style for the given palette.
pub fn apply_style(ctx: &Context, palette: &Palette) {
    ctx.set_theme(if palette.dark {
        ThemePreference::Dark
    } else {
        ThemePreference::Light
    });
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.slider_width = 260.0;
        style.spacing.interact_size.y = 32.0;

        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(20.0));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(12.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(13.0));

        let visuals = &mut style.visuals;
        visuals.dark_mode = palette.dark;
        visuals.override_text_color = Some(palette.text);
        visuals.panel_fill = palette.bg;
        visuals.window_fill = palette.panel;
        visuals.window_stroke = Stroke::new(1.0, palette.panel_stroke);
        visuals.window_corner_radius = 10.into();
        visuals.faint_bg_color = palette.subtle_fill();
        visuals.extreme_bg_color = palette.track;
        visuals.selection.bg_fill = palette.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0, palette.accent);
        visuals.hyperlink_color = palette.accent;

        let widgets = &mut visuals.widgets;
        for widget in [
            &mut widgets.noninteractive,
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            widget.corner_radius = 8.into();
        }
        widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
        widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.muted);
        widgets.inactive.bg_fill = palette.track;
        widgets.inactive.weak_bg_fill = palette.panel_strong;
        widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
        widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
        widgets.hovered.bg_fill = palette.accent_soft;
        widgets.hovered.weak_bg_fill = palette.accent_soft;
        widgets.hovered.bg_stroke = Stroke::new(1.0, palette.accent);
        widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
        widgets.active.bg_fill = palette.accent_soft;
        widgets.active.weak_bg_fill = palette.accent_soft;
        widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
        widgets.active.fg_stroke = Stroke::new(1.0, palette.text);
        widgets.open.bg_fill = palette.subtle_fill();
        widgets.open.weak_bg_fill = palette.subtle_fill();
        widgets.open.bg_stroke = Stroke::new(1.0, palette.border);
        widgets.open.fg_stroke = Stroke::new(1.0, palette.text);
    });
}

/// RGB helper.
pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// RGBA helper.
pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Parse `#rrggbb`.
pub fn parse_hex_color(text: &str) -> Option<Color32> {
    let value = u32::from_str_radix(text.trim().trim_start_matches('#'), 16).ok()?;
    Some(Color32::from_rgb(
        ((value >> 16) & 0xFF) as u8,
        ((value >> 8) & 0xFF) as u8,
        (value & 0xFF) as u8,
    ))
}
