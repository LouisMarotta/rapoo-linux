//! Hand-drawn, dependency-free widgets used by the native shell.
//!
//! Everything is painted with egui primitives so the application ships without
//! icon fonts, images or a webview.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Layout, Margin, Pos2,
    Rect, Response, RichText, Sense, Shadow, Shape, Stroke, StrokeKind, TextureHandle, Ui, vec2,
};

use crate::theme::{Palette, mix, with_alpha};

/// Vector icon identifiers.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Home,
    Mouse,
    Gear,
    Shield,
    Sun,
    Moon,
    Battery,
    Bolt,
    Palette,
    Sliders,
    Keyboard,
    Lock,
    Info,
    Check,
    ChevronRight,
    Sparkle,
    Warning,
    Layers,
    Crosshair,
    Key,
    Bulb,
    Chip,
    Grid,
    Reset,
}

/// Translucent glass card.
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with_margin(ui, p, 20, add)
}

/// Glass card with custom padding.
pub fn card_with_margin<R>(
    ui: &mut Ui,
    p: &Palette,
    margin: i8,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.panel_stroke))
        .corner_radius(CornerRadius::from(24u8))
        .inner_margin(Margin::same(margin))
        .shadow(Shadow {
            offset: [0, 5],
            blur: 20,
            spread: 0,
            color: p.shadow,
        })
        .show(ui, add)
        .inner
}

/// Soft glow painted as stacked translucent circles.
pub fn glow_circle(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: Color32,
    strength: u8,
) {
    let steps = 14;
    for index in (1..=steps).rev() {
        let t = index as f32 / steps as f32;
        let alpha = (f32::from(strength) * (1.0 - t).powf(2.2)).round() as u8;
        if alpha == 0 {
            continue;
        }
        painter.circle_filled(center, radius * t, with_alpha(color, alpha));
    }
}

/// Paint the layered gradient background.
pub fn draw_background(ui: &Ui, p: &Palette) {
    let rect = ui.max_rect();
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, p.bg);

    let w = rect.width();
    let h = rect.height();
    if p.dark {
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.78, rect.top() + h * 0.10),
            w * 0.34,
            Color32::from_rgb(0x4F, 0x46, 0xE5),
            64,
        );
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.14, rect.top() + h * 0.86),
            w * 0.36,
            Color32::from_rgb(0x0E, 0x74, 0x90),
            52,
        );
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.55, rect.top() + h * 0.98),
            w * 0.26,
            Color32::from_rgb(0xBE, 0x18, 0x87),
            34,
        );
        // Vignette-ish top light
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.25, rect.top() + h * 0.05),
            w * 0.22,
            Color32::from_rgb(0x94, 0xA3, 0xB8),
            18,
        );
    } else {
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.78, rect.top() + h * 0.12),
            w * 0.36,
            Color32::from_rgb(0xB9, 0xC7, 0xFF),
            120,
        );
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.12, rect.top() + h * 0.82),
            w * 0.38,
            Color32::from_rgb(0xFF, 0xD3, 0xE4),
            110,
        );
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.62, rect.top() + h * 0.96),
            w * 0.30,
            Color32::from_rgb(0xC8, 0xF5, 0xE6),
            105,
        );
        glow_circle(
            painter,
            Pos2::new(rect.left() + w * 0.30, rect.top() + h * 0.10),
            w * 0.22,
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            140,
        );
    }
}

/// Draw a vector icon inside `rect`.
pub fn draw_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32, width: f32) {
    let center = rect.center();
    let scale = rect.width().min(rect.height()) / 16.0;
    let p = |x: f32, y: f32| -> Pos2 {
        Pos2::new(center.x + (x - 8.0) * scale, center.y + (y - 8.0) * scale)
    };
    let stroke = Stroke::new(width, color);
    match icon {
        Icon::Home => {
            let roof = vec![p(2.0, 8.0), p(8.0, 2.4), p(14.0, 8.0)];
            painter.add(Shape::line(roof, stroke));
            let body = Rect::from_min_max(p(3.6, 7.8), p(12.4, 14.0));
            painter.rect_stroke(body, 1.5 * scale, stroke, StrokeKind::Middle);
            let door = Rect::from_min_max(p(6.8, 10.2), p(9.2, 14.0));
            painter.rect_stroke(door, 1.0 * scale, stroke, StrokeKind::Middle);
        }
        Icon::Mouse => {
            let body = Rect::from_min_max(p(4.0, 1.6), p(12.0, 14.4));
            painter.rect_stroke(body, 4.0 * scale, stroke, StrokeKind::Middle);
            painter.line_segment([p(8.0, 1.8), p(8.0, 6.4)], stroke);
            painter.line_segment([p(4.2, 6.4), p(11.8, 6.4)], stroke);
            painter.line_segment([p(8.0, 4.2), p(8.0, 5.6)], stroke);
        }
        Icon::Gear => {
            painter.circle_stroke(center, 3.0 * scale, stroke);
            for step in 0..8 {
                let angle = std::f32::consts::TAU * (step as f32) / 8.0;
                let dir = vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * (4.6 * scale), center + dir * (6.6 * scale)],
                    stroke,
                );
            }
        }
        Icon::Shield => {
            let points = vec![
                p(8.0, 1.8),
                p(13.0, 3.8),
                p(12.3, 9.8),
                p(8.0, 14.2),
                p(3.7, 9.8),
                p(3.0, 3.8),
            ];
            painter.add(Shape::closed_line(points, stroke));
            let check = vec![p(5.6, 7.8), p(7.3, 9.5), p(10.5, 5.8)];
            painter.add(Shape::line(check, stroke));
        }
        Icon::Sun => {
            painter.circle_stroke(center, 3.0 * scale, stroke);
            for step in 0..8 {
                let angle = std::f32::consts::TAU * (step as f32) / 8.0;
                let dir = vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * (4.8 * scale), center + dir * (6.6 * scale)],
                    stroke,
                );
            }
        }
        Icon::Moon => {
            let mut points = Vec::new();
            let steps = 28;
            for index in 0..=steps {
                let angle = 0.9 + (std::f32::consts::TAU - 1.8) * (index as f32 / steps as f32);
                points.push(center + vec2(angle.cos(), angle.sin()) * (5.2 * scale));
            }
            painter.add(Shape::line(points, stroke));
            painter.circle_filled(p(11.6, 4.8), 1.0 * scale, color);
            painter.circle_filled(p(13.0, 7.2), 0.7 * scale, color);
        }
        Icon::Battery => {
            let body = Rect::from_min_max(p(1.8, 4.6), p(12.8, 11.4));
            painter.rect_stroke(body, 2.0 * scale, stroke, StrokeKind::Middle);
            painter.line_segment([p(13.8, 7.0), p(13.8, 9.0)], stroke);
            let fill = Rect::from_min_max(p(3.6, 6.4), p(8.6, 9.6));
            painter.rect_filled(fill, 1.0 * scale, color);
        }
        Icon::Bolt => {
            let points = vec![
                p(9.2, 1.4),
                p(3.4, 9.0),
                p(7.6, 9.0),
                p(6.6, 14.6),
                p(12.6, 6.6),
                p(8.4, 6.6),
            ];
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Palette => {
            painter.circle_stroke(center, 5.6 * scale, stroke);
            for (x, y) in [(5.4, 6.4), (8.2, 4.7), (10.9, 6.2), (5.8, 9.8)] {
                painter.circle_filled(p(x, y), 1.0 * scale, color);
            }
        }
        Icon::Sliders => {
            for (y, knob) in [(4.2, 6.0), (8.0, 10.4), (11.8, 5.2)] {
                painter.line_segment([p(2.0, y), p(14.0, y)], stroke);
                painter.circle_filled(p(knob, y), 1.6 * scale, color);
            }
        }
        Icon::Keyboard => {
            let body = Rect::from_min_max(p(1.4, 4.2), p(14.6, 11.8));
            painter.rect_stroke(body, 2.0 * scale, stroke, StrokeKind::Middle);
            for row in 0..2 {
                for col in 0..4 {
                    let x = 4.0 + col as f32 * 2.6;
                    let y = 6.4 + row as f32 * 2.2;
                    painter.circle_filled(p(x, y), 0.65 * scale, color);
                }
            }
        }
        Icon::Lock => {
            let body = Rect::from_min_max(p(3.4, 7.0), p(12.6, 14.0));
            painter.rect_stroke(body, 2.0 * scale, stroke, StrokeKind::Middle);
            let mut arc = Vec::new();
            for index in 0..=16 {
                let angle = std::f32::consts::PI + std::f32::consts::PI * (index as f32 / 16.0);
                arc.push(
                    center + vec2(angle.cos(), angle.sin()) * (3.2 * scale) + vec2(0.0, -scale),
                );
            }
            painter.add(Shape::line(arc, stroke));
        }
        Icon::Info => {
            painter.circle_stroke(center, 5.6 * scale, stroke);
            painter.line_segment([p(8.0, 7.2), p(8.0, 11.2)], stroke);
            painter.circle_filled(p(8.0, 5.0), 0.9 * scale, color);
        }
        Icon::Check => {
            let points = vec![p(3.4, 8.4), p(6.8, 11.8), p(12.8, 4.8)];
            painter.add(Shape::line(points, stroke));
        }
        Icon::ChevronRight => {
            let points = vec![p(6.0, 3.4), p(10.6, 8.0), p(6.0, 12.6)];
            painter.add(Shape::line(points, stroke));
        }
        Icon::Sparkle => {
            painter.line_segment([p(8.0, 2.0), p(8.0, 14.0)], stroke);
            painter.line_segment([p(2.0, 8.0), p(14.0, 8.0)], stroke);
            painter.line_segment([p(4.4, 4.4), p(11.6, 11.6)], stroke);
            painter.line_segment([p(11.6, 4.4), p(4.4, 11.6)], stroke);
        }
        Icon::Warning => {
            let points = vec![p(8.0, 2.0), p(14.4, 13.2), p(1.6, 13.2)];
            painter.add(Shape::closed_line(points, stroke));
            painter.line_segment([p(8.0, 6.0), p(8.0, 9.6)], stroke);
            painter.circle_filled(p(8.0, 11.4), 0.8 * scale, color);
        }
        Icon::Layers => {
            let top = vec![p(8.0, 2.0), p(14.0, 5.4), p(8.0, 8.8), p(2.0, 5.4)];
            painter.add(Shape::closed_line(top, stroke));
            let bottom = vec![p(2.0, 9.6), p(8.0, 13.0), p(14.0, 9.6)];
            painter.add(Shape::line(bottom, stroke));
        }
        Icon::Crosshair => {
            painter.circle_stroke(center, 4.2 * scale, stroke);
            painter.line_segment([p(8.0, 1.4), p(8.0, 5.0)], stroke);
            painter.line_segment([p(8.0, 11.0), p(8.0, 14.6)], stroke);
            painter.line_segment([p(1.4, 8.0), p(5.0, 8.0)], stroke);
            painter.line_segment([p(11.0, 8.0), p(14.6, 8.0)], stroke);
            painter.circle_filled(center, 1.2 * scale, color);
        }
        Icon::Key => {
            painter.circle_stroke(p(5.6, 8.0), 3.0 * scale, stroke);
            painter.line_segment([p(8.4, 8.0), p(14.0, 8.0)], stroke);
            painter.line_segment([p(11.6, 8.0), p(11.6, 10.6)], stroke);
            painter.line_segment([p(13.6, 8.0), p(13.6, 10.0)], stroke);
        }
        Icon::Bulb => {
            painter.circle_stroke(p(8.0, 6.4), 3.8 * scale, stroke);
            painter.line_segment([p(6.0, 11.6), p(10.0, 11.6)], stroke);
            painter.line_segment([p(6.6, 13.4), p(9.4, 13.4)], stroke);
            painter.line_segment([p(8.0, 1.6), p(8.0, 2.2)], stroke);
        }
        Icon::Chip => {
            let body = Rect::from_min_max(p(4.2, 4.2), p(11.8, 11.8));
            painter.rect_stroke(body, 2.0 * scale, stroke, StrokeKind::Middle);
            let inner = Rect::from_min_max(p(6.4, 6.4), p(9.6, 9.6));
            painter.rect_filled(inner, 1.0 * scale, color);
            for offset in [5.2_f32, 8.0, 10.8] {
                painter.line_segment([p(offset, 1.8), p(offset, 3.8)], stroke);
                painter.line_segment([p(offset, 12.2), p(offset, 14.2)], stroke);
                painter.line_segment([p(1.8, offset), p(3.8, offset)], stroke);
                painter.line_segment([p(12.2, offset), p(14.2, offset)], stroke);
            }
        }
        Icon::Grid => {
            for (x, y) in [(2.2, 2.2), (8.8, 2.2), (2.2, 8.8), (8.8, 8.8)] {
                let cell = Rect::from_min_max(p(x, y), p(x + 5.0, y + 5.0));
                painter.rect_stroke(cell, 1.4 * scale, stroke, StrokeKind::Middle);
            }
        }
        Icon::Reset => {
            let mut points = Vec::new();
            for index in 0..=20 {
                let angle = -0.5 + 5.2 * (index as f32 / 20.0);
                points.push(center + vec2(angle.cos(), angle.sin()) * (4.8 * scale));
            }
            painter.add(Shape::line(points, stroke));
            let tip = center + vec2(0.4, -5.0) * scale;
            painter.line_segment([tip, tip + vec2(-2.4, -1.4) * scale], stroke);
            painter.line_segment([tip, tip + vec2(2.2, -1.6) * scale], stroke);
        }
    }
}

/// Top-bar navigation pill with icon and label.
pub fn nav_pill(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, selected: bool) -> Response {
    let font = FontId::proportional(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.text);
    let width = 16.0 + 16.0 + 7.0 + galley.size().x + 16.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
    let hovered = response.hovered();
    let fill = if selected {
        p.accent
    } else if hovered {
        p.accent_soft
    } else {
        p.panel
    };
    let stroke = if selected {
        Stroke::new(1.0, p.accent)
    } else {
        Stroke::new(1.0, p.panel_stroke)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 19.0, fill);
    painter.rect_stroke(rect, 19.0, stroke, StrokeKind::Inside);
    let fg = if selected { p.on_accent } else { p.text };
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 24.0, rect.center().y),
        vec2(16.0, 16.0),
    );
    draw_icon(painter, icon_rect, icon, fg, 1.6);
    painter.galley(
        Pos2::new(
            rect.left() + 16.0 + 16.0 + 7.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        fg,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Square icon button used in the top bar and cards.
pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    let fill = if response.hovered() {
        p.accent_soft
    } else {
        p.panel
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 19.0, fill);
    painter.rect_stroke(
        rect,
        19.0,
        Stroke::new(1.0, p.panel_stroke),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(rect.center(), vec2(16.0, 16.0));
    draw_icon(painter, icon_rect, icon, p.text, 1.6);
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Solid primary action button.
pub fn primary_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    paint_text_button(ui, p, label, Some(Icon::ChevronRight), true, 42.0)
}

/// Secondary ghost button.
pub fn ghost_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    paint_text_button(ui, p, label, None, false, 38.0)
}

fn paint_text_button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    trailing_icon: Option<Icon>,
    primary: bool,
    height: f32,
) -> Response {
    let font = FontId::proportional(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.text);
    let icon_space = if trailing_icon.is_some() { 22.0 } else { 0.0 };
    let width = galley.size().x + 40.0 + icon_space;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let hovered = response.hovered();
    let (fill, stroke, fg) = if primary {
        (
            if hovered { p.accent_hover } else { p.accent },
            Stroke::new(1.0, if hovered { p.accent_hover } else { p.accent }),
            p.on_accent,
        )
    } else {
        (
            if hovered {
                p.accent_soft
            } else {
                p.panel_strong
            },
            Stroke::new(1.0, p.border),
            p.text,
        )
    };
    let painter = ui.painter();
    painter.rect_filled(rect, height / 2.0, fill);
    painter.rect_stroke(rect, height / 2.0, stroke, StrokeKind::Inside);
    let text_pos = Pos2::new(rect.left() + 20.0, rect.center().y - galley.size().y / 2.0);
    let galley_width = galley.size().x;
    painter.galley(text_pos, galley, fg);
    if let Some(icon) = trailing_icon {
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 20.0 + galley_width + 14.0, rect.center().y),
            vec2(14.0, 14.0),
        );
        draw_icon(painter, icon_rect, icon, fg, 1.6);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Small pill choice chip used for stages, effects, polling rates and actions.
pub fn choice_chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let font = FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.text);
    let width = galley.size().x + 26.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    let hovered = response.hovered();
    let fill = if selected {
        p.accent
    } else if hovered {
        p.accent_soft
    } else {
        p.panel_strong
    };
    let stroke = if selected || hovered {
        Stroke::new(1.0, p.accent)
    } else {
        Stroke::new(1.0, p.border)
    };
    let fg = if selected { p.on_accent } else { p.text };
    let painter = ui.painter();
    painter.rect_filled(rect, 16.0, fill);
    painter.rect_stroke(rect, 16.0, stroke, StrokeKind::Inside);
    painter.galley(
        Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        fg,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Read-only status badge.
pub fn badge(ui: &mut Ui, _p: &Palette, label: &str, color: Color32, wash: Color32) -> Response {
    let font = FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let width = galley.size().x + 20.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 12.0, wash);
    painter.rect_stroke(
        rect,
        12.0,
        Stroke::new(1.0, with_alpha(color, 70)),
        StrokeKind::Inside,
    );
    painter.galley(
        Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color,
    );
    response
}

/// Section heading with optional subtitle.
pub fn section_header(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(18.0).strong().color(p.text));
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(13.0).color(p.muted));
    }
}

/// Thin divider.
pub fn divider(ui: &mut Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border);
}

/// Metric card used on the home and overview pages.
pub fn metric_card(
    ui: &mut Ui,
    p: &Palette,
    width: f32,
    icon: Icon,
    label: &str,
    value: &str,
    sub: &str,
) {
    let response =
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            card_with_margin(ui, p, 16, |ui| {
                ui.set_min_width(width - 32.0);
                ui.horizontal(|ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                    ui.painter()
                        .circle_filled(icon_rect.center(), 13.0, p.accent_soft);
                    draw_icon(
                        ui.painter(),
                        Rect::from_center_size(icon_rect.center(), vec2(14.0, 14.0)),
                        icon,
                        p.accent,
                        1.5,
                    );
                    ui.add_space(2.0);
                    ui.label(RichText::new(label).size(12.0).color(p.muted));
                });
                ui.add_space(2.0);
                ui.label(RichText::new(value).size(24.0).strong().color(p.text));
                if !sub.is_empty() {
                    ui.label(RichText::new(sub).size(11.5).color(p.faint));
                }
            });
        });
    let _ = response;
}

/// Fixed-width stat block with a small uppercase label and a value.
pub fn stat_block(ui: &mut Ui, p: &Palette, width: f32, label: &str, value: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 46.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.top() + 7.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(10.5),
        p.faint,
    );
    painter.text(
        Pos2::new(rect.left(), rect.top() + 21.0),
        Align2::LEFT_TOP,
        value,
        FontId::proportional(17.0),
        p.text,
    );
}

/// Circular battery gauge.
pub fn battery_ring(ui: &mut Ui, p: &Palette, size: f32, percent: u8) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = size / 2.0 - 5.0;
    painter.circle_stroke(center, radius, Stroke::new(6.0, p.track));
    let fraction = f32::from(percent.min(100)) / 100.0;
    let color = if percent <= 20 { p.warn } else { p.good };
    let steps = 48;
    let mut points = Vec::with_capacity(steps + 1);
    for index in 0..=steps {
        let angle = -std::f32::consts::FRAC_PI_2
            + std::f32::consts::TAU * fraction * (index as f32 / steps as f32);
        points.push(center + vec2(angle.cos(), angle.sin()) * radius);
    }
    if fraction > 0.01 {
        painter.add(Shape::line(points, Stroke::new(6.0, color)));
    }
    painter.text(
        center,
        Align2::CENTER_CENTER,
        format!("{percent}%"),
        FontId::proportional(if size > 70.0 { 18.0 } else { 13.0 }),
        p.text,
    );
}

/// Stylised mouse illustration drawn entirely with vector primitives.
pub fn mouse_art(ui: &mut Ui, p: &Palette, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    glow_circle(painter, center, width * 0.48, p.accent, 40);
    let body_w = width * 0.44;
    let body_h = height * 0.84;
    let body = Rect::from_center_size(
        Pos2::new(center.x, center.y + height * 0.02),
        vec2(body_w, body_h),
    );
    let radius = body_w / 2.0;
    // shadow
    painter.rect_filled(
        Rect::from_center_size(body.center() + vec2(0.0, 8.0), body.size()),
        radius,
        with_alpha(Color32::BLACK, if p.dark { 90 } else { 26 }),
    );
    // body
    let body_fill = if p.dark {
        mix(p.panel_strong, p.accent, 0.12)
    } else {
        mix(Color32::WHITE, p.accent, 0.08)
    };
    painter.rect_filled(body, radius, body_fill);
    painter.rect_stroke(
        body,
        radius,
        Stroke::new(1.5, with_alpha(p.text, if p.dark { 50 } else { 30 })),
        StrokeKind::Inside,
    );
    // top button split
    let split_y = body.top() + body.height() * 0.34;
    painter.line_segment(
        [
            Pos2::new(body.left() + 2.0, split_y),
            Pos2::new(body.right() - 2.0, split_y),
        ],
        Stroke::new(1.2, with_alpha(p.text, 40)),
    );
    painter.line_segment(
        [
            Pos2::new(body.center().x, body.top() + 2.0),
            Pos2::new(body.center().x, split_y),
        ],
        Stroke::new(1.2, with_alpha(p.text, 40)),
    );
    // scroll wheel
    let wheel = Rect::from_center_size(
        Pos2::new(body.center().x, body.top() + body.height() * 0.17),
        vec2(body_w * 0.13, body.height() * 0.16),
    );
    painter.rect_filled(wheel, wheel.width() / 2.0, p.accent);
    // side buttons
    let side_x = body.left() + 1.0;
    for offset in [0.40_f32, 0.48] {
        let y = body.top() + body.height() * offset;
        let button = Rect::from_center_size(
            Pos2::new(side_x, y),
            vec2(body_w * 0.10, body.height() * 0.055),
        );
        painter.rect_filled(button, button.width() / 2.0, with_alpha(p.accent, 200));
    }
    // palm highlight
    let highlight = Rect::from_center_size(
        Pos2::new(body.center().x, body.top() + body.height() * 0.72),
        vec2(body_w * 0.36, body.height() * 0.18),
    );
    painter.rect_filled(
        highlight,
        highlight.width() / 2.0,
        with_alpha(Color32::WHITE, if p.dark { 10 } else { 70 }),
    );
    // cable hint
    painter.line_segment(
        [
            Pos2::new(body.center().x, body.top()),
            Pos2::new(body.center().x, body.top() - height * 0.05),
        ],
        Stroke::new(2.0, with_alpha(p.muted, 120)),
    );
}

/// Paint a cached device image fitted into the allocated area.
///
/// Falls back to a soft glow + vector icon when no texture is available, so the
/// UI still works on machines where no assets have been cached.
pub fn device_picture(
    ui: &mut Ui,
    p: &Palette,
    texture: Option<&TextureHandle>,
    width: f32,
    height: f32,
    fallback: Icon,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();
    if let Some(texture) = texture {
        let size = texture.resolution_vec2();
        let scale = (width / size.x.max(1.0)).min(height / size.y.max(1.0));
        let draw_size = size * scale;
        let draw_rect = Rect::from_center_size(rect.center(), draw_size);
        painter.image(
            texture.id(),
            draw_rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        let diameter = width.min(height) * 0.42;
        glow_circle(painter, rect.center(), diameter * 1.1, p.accent, 36);
        draw_icon(
            painter,
            Rect::from_center_size(rect.center(), vec2(diameter * 0.6, diameter * 0.6)),
            fallback,
            p.muted,
            1.6,
        );
    }
}

/// Full-width toggle row with title, subtitle and a switch on the right.
pub fn toggle_row(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str, on: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 54.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        14.0,
        if hovered {
            p.subtle_fill()
        } else {
            Color32::TRANSPARENT
        },
    );
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(14.0),
        p.text,
    );
    if !subtitle.is_empty() {
        painter.text(
            Pos2::new(rect.left() + 12.0, rect.top() + 36.0),
            Align2::LEFT_CENTER,
            subtitle,
            FontId::proportional(12.0),
            p.muted,
        );
    }
    let switch_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 34.0, rect.center().y),
        vec2(44.0, 24.0),
    );
    let track = if on { p.accent } else { p.track };
    painter.rect_filled(switch_rect, 12.0, track);
    if !on {
        painter.rect_stroke(
            switch_rect,
            12.0,
            Stroke::new(1.0, p.border),
            StrokeKind::Inside,
        );
    }
    let knob_x = if on {
        switch_rect.right() - 12.0
    } else {
        switch_rect.left() + 12.0
    };
    painter.circle_filled(
        Pos2::new(knob_x, switch_rect.center().y),
        9.0,
        Color32::WHITE,
    );
    response.clicked()
}

/// Label/value row with optional monospace value.
pub fn info_row(ui: &mut Ui, p: &Palette, label: &str, value: &str, mono: bool) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        p.muted,
    );
    let font = if mono {
        FontId::monospace(12.5)
    } else {
        FontId::proportional(13.0)
    };
    painter.text(
        Pos2::new(rect.right(), rect.center().y),
        Align2::RIGHT_CENTER,
        value,
        font,
        p.text,
    );
}

/// Custom horizontal slider with an accent-filled track and circular knob.
pub fn slider(
    ui: &mut Ui,
    p: &Palette,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click_and_drag());
    let left = rect.left() + 10.0;
    let right = rect.right() - 10.0;
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);
    let fraction = ((*value - min) / span).clamp(0.0, 1.0);
    let painter = ui.painter();
    let track_rect = Rect::from_min_max(
        Pos2::new(left, rect.center().y - 3.0),
        Pos2::new(right, rect.center().y + 3.0),
    );
    painter.rect_filled(track_rect, 3.0, p.track);
    let filled_right = left + (right - left) * fraction;
    let filled = Rect::from_min_max(
        Pos2::new(left, rect.center().y - 3.0),
        Pos2::new(filled_right.max(left + 3.0), rect.center().y + 3.0),
    );
    painter.rect_filled(filled, 3.0, p.accent);
    let knob_center = Pos2::new(filled_right, rect.center().y);
    painter.circle_filled(
        knob_center + vec2(0.0, 1.5),
        10.0,
        with_alpha(Color32::BLACK, 28),
    );
    painter.circle_filled(knob_center, 9.0, Color32::WHITE);
    painter.circle_stroke(knob_center, 9.0, Stroke::new(2.5, p.accent));

    let mut changed = false;
    if (response.dragged() || response.clicked())
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let t = ((pointer.x - left) / (right - left)).clamp(0.0, 1.0);
        let mut next = min + t * span;
        if step > 0.0 {
            next = (next / step).round() * step;
        }
        next = next.clamp(min, max);
        if (next - *value).abs() > f32::EPSILON {
            *value = next;
            changed = true;
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand);
    changed
}

/// Labelled slider row with value readout.
pub fn slider_row(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    format: impl Fn(f32) -> String,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(13.0).color(p.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format(*value))
                    .size(13.0)
                    .strong()
                    .color(p.accent),
            );
        });
    });
    slider(ui, p, value, range, step)
}

/// Horizontal progress bar.
pub fn progress_bar(ui: &mut Ui, p: &Palette, fraction: f32, color: Color32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 8.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, p.track);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let fill = Rect::from_min_size(rect.min, vec2(width * fraction, rect.height()));
        painter.rect_filled(fill, 4.0, color);
    }
}

/// Sidebar navigation item.
pub fn sidebar_item(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 40.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 14.0, p.accent_soft);
        painter.rect_stroke(
            rect,
            14.0,
            Stroke::new(1.0, with_alpha(p.accent, 90)),
            StrokeKind::Inside,
        );
    } else if response.hovered() {
        painter.rect_filled(rect, 14.0, p.subtle_fill());
    }
    let fg = if selected { p.accent } else { p.muted };
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 24.0, rect.center().y),
        vec2(16.0, 16.0),
    );
    draw_icon(painter, icon_rect, icon, fg, 1.6);
    painter.text(
        Pos2::new(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        p.text,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Draw a vertical gradient-like swatch for the lighting preview.
pub fn lighting_preview(ui: &mut Ui, p: &Palette, color: Color32, effect: &str, brightness: u8) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 46.0), Sense::hover());
    let painter = ui.painter();
    let alpha = (f32::from(brightness) / 100.0 * 255.0).round() as u8;
    painter.rect_filled(rect, 14.0, p.track);
    if effect == "off" {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Lighting off",
            FontId::proportional(13.0),
            p.muted,
        );
        return;
    }
    if effect == "rainbow" {
        let segments = 48;
        for index in 0..segments {
            let t = index as f32 / segments as f32;
            let seg = Rect::from_min_size(
                Pos2::new(rect.left() + rect.width() * t, rect.top()),
                vec2(rect.width() / segments as f32 + 1.0, rect.height()),
            );
            let hue = t * 360.0;
            painter.rect_filled(seg, 0.0, with_alpha(hsv_to_rgb(hue), alpha));
        }
    } else {
        let glow = with_alpha(color, alpha);
        painter.rect_filled(rect, 14.0, with_alpha(color, alpha / 3));
        let inner = rect.shrink2(vec2(10.0, 14.0));
        painter.rect_filled(inner, 9.0, glow);
    }
    painter.rect_stroke(rect, 14.0, Stroke::new(1.0, p.border), StrokeKind::Inside);
}

/// Minimal HSV-to-RGB for the rainbow preview.
pub fn hsv_to_rgb(hue_degrees: f32) -> Color32 {
    let h = (hue_degrees.rem_euclid(360.0)) / 60.0;
    let c = 1.0_f32;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Two-column split helper: returns widths for a left/right layout with a gap.
pub fn split_widths(available: f32, gap: f32, left_fraction: f32) -> (f32, f32) {
    let usable = (available - gap).max(0.0);
    let left = (usable * left_fraction).round();
    (left, usable - left)
}

/// Allocate a fixed-width column inside a horizontal row.
pub fn column<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), add)
        .inner
}
