//! Color tokens and egui style setup for the native shell.

use eframe::egui::{self, Color32, Context, FontId, Stroke, TextStyle, ThemePreference};

/// Accent palette offered in Settings.
pub const ACCENTS: [(&str, u32); 6] = [
    ("Violet", 0x7C5CFF),
    ("Blue", 0x3B82F6),
    ("Teal", 0x14B8A6),
    ("Lime", 0x84CC16),
    ("Amber", 0xF59E0B),
    ("Rose", 0xF43F5E),
];

/// Selected appearance mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    /// Airy light glass.
    Light,
    /// Deep dark glass.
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

/// Resolved color tokens for one theme/accent combination.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// True for dark mode.
    pub dark: bool,
    /// Window background base.
    pub bg: Color32,
    /// Translucent glass panel fill.
    pub panel: Color32,
    /// Stronger panel fill for nested cards.
    pub panel_strong: Color32,
    /// Panel outline.
    pub panel_stroke: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text.
    pub muted: Color32,
    /// Tertiary/faint text.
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
    /// Low-alpha positive wash.
    pub good_soft: Color32,
    /// Warning status.
    pub warn: Color32,
    /// Low-alpha warning wash.
    pub warn_soft: Color32,
    /// Hairline borders inside cards.
    pub border: Color32,
    /// Track/disabled fill.
    pub track: Color32,
    /// Shadow color.
    pub shadow: Color32,
}

impl Palette {
    /// Build a palette from theme and accent index.
    pub fn new(theme: ThemeMode, accent_index: usize) -> Self {
        let (_, accent_hex) = ACCENTS
            .get(accent_index % ACCENTS.len())
            .copied()
            .unwrap_or(ACCENTS[0]);
        let accent = color_from_u32(accent_hex);
        match theme {
            ThemeMode::Light => Self {
                dark: false,
                bg: rgb(0xF2, 0xF3, 0xF8),
                panel: rgba(255, 255, 255, 196),
                panel_strong: rgba(255, 255, 255, 236),
                panel_stroke: rgba(255, 255, 255, 230),
                text: rgb(0x10, 0x13, 0x1A),
                muted: rgb(0x5B, 0x64, 0x74),
                faint: rgb(0x8A, 0x93, 0xA3),
                accent,
                accent_hover: lighten(accent, 0.12),
                accent_soft: with_alpha(accent, 30),
                on_accent: Color32::WHITE,
                good: rgb(0x0E, 0x9F, 0x6E),
                good_soft: rgba(16, 185, 129, 28),
                warn: rgb(0xB4, 0x53, 0x09),
                warn_soft: rgba(245, 158, 11, 32),
                border: rgba(15, 23, 42, 20),
                track: rgba(15, 23, 42, 16),
                shadow: rgba(15, 23, 42, 24),
            },
            ThemeMode::Dark => Self {
                dark: true,
                bg: rgb(0x0B, 0x0E, 0x14),
                panel: rgba(22, 27, 38, 210),
                panel_strong: rgba(28, 34, 48, 240),
                panel_stroke: rgba(255, 255, 255, 20),
                text: rgb(0xF2, 0xF5, 0xFA),
                muted: rgb(0x9A, 0xA5, 0xB8),
                faint: rgb(0x6B, 0x76, 0x8A),
                accent,
                accent_hover: lighten(accent, 0.12),
                accent_soft: with_alpha(accent, 44),
                on_accent: Color32::WHITE,
                good: rgb(0x34, 0xD3, 0x99),
                good_soft: rgba(52, 211, 153, 30),
                warn: rgb(0xFB, 0xBF, 0x24),
                warn_soft: rgba(251, 191, 36, 28),
                border: rgba(255, 255, 255, 18),
                track: rgba(255, 255, 255, 14),
                shadow: rgba(0, 0, 0, 90),
            },
        }
    }

    /// A panel fill with an extra alpha multiplier for nested surfaces.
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
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.spacing.slider_width = 260.0;
        style.spacing.interact_size.y = 32.0;

        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(26.0));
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
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = palette.panel_strong;
        visuals.window_stroke = Stroke::new(1.0, palette.panel_stroke);
        visuals.window_corner_radius = 18.into();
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
            widget.corner_radius = 12.into();
        }
        widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
        widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.muted);
        widgets.inactive.bg_fill = palette.track;
        widgets.inactive.weak_bg_fill = palette.subtle_fill();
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

/// Convert a packed `0xRRGGBB` value to a color.
pub const fn color_from_u32(value: u32) -> Color32 {
    Color32::from_rgb(
        ((value >> 16) & 0xFF) as u8,
        ((value >> 8) & 0xFF) as u8,
        (value & 0xFF) as u8,
    )
}

/// Parse `#rrggbb`.
pub fn parse_hex_color(text: &str) -> Option<Color32> {
    let value = u32::from_str_radix(text.trim().trim_start_matches('#'), 16).ok()?;
    Some(color_from_u32(value))
}

/// Set alpha on a color.
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// Lighten a color toward white by `amount` in 0..=1.
pub fn lighten(color: Color32, amount: f32) -> Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let lerp = |channel: u8| -> u8 {
        (f32::from(channel) + (255.0 - f32::from(channel)) * amount).round() as u8
    };
    Color32::from_rgb(lerp(color.r()), lerp(color.g()), lerp(color.b()))
}

/// Mix two colors.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}
