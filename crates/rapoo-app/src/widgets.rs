//! Minimal flat widgets used by the native shell.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Layout, Margin, Pos2, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui, vec2,
};

use crate::theme::Palette;

/// Semantic icon identifiers backed by the Phosphor subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Mouse,
    Sliders,
    Gear,
    Sun,
    Moon,
    Crosshair,
    Bolt,
    Key,
    Bulb,
    Chip,
}

/// Flat card surface.
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with_margin(ui, p, 20, add)
}

/// Flat card with custom padding.
pub fn card_with_margin<R>(
    ui: &mut Ui,
    p: &Palette,
    margin: i8,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.panel_stroke))
        .corner_radius(CornerRadius::from(12u8))
        .inner_margin(Margin::same(margin))
        .show(ui, add)
        .inner
}

/// Draw a Phosphor icon centered inside `rect`.
pub fn draw_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32, _width: f32) {
    let size = rect.width().min(rect.height());
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        crate::icons::glyph(icon),
        FontId::proportional(size),
        color,
    );
}

/// Top-bar navigation tab.
pub fn nav_tab(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, selected: bool) -> Response {
    let font = FontId::proportional(14.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.text);
    let width = 10.0 + 16.0 + 6.0 + galley.size().x + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let hovered = response.hovered();
    let fill = if selected {
        p.accent_soft
    } else if hovered {
        p.subtle_fill()
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    let fg = if selected { p.accent } else { p.muted };
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 18.0, rect.center().y),
        vec2(16.0, 16.0),
    );
    draw_icon(painter, icon_rect, icon, fg, 1.5);
    painter.galley(
        Pos2::new(
            rect.left() + 10.0 + 16.0 + 6.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        fg,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Square icon button.
pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    let fill = if response.hovered() {
        p.subtle_fill()
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    let icon_rect = Rect::from_center_size(rect.center(), vec2(17.0, 17.0));
    draw_icon(painter, icon_rect, icon, p.muted, 1.5);
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Primary action button.
pub fn primary_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    paint_text_button(ui, p, label, true)
}

/// Secondary outlined button.
pub fn ghost_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    paint_text_button(ui, p, label, false)
}

fn paint_text_button(ui: &mut Ui, p: &Palette, label: &str, primary: bool) -> Response {
    let font = FontId::proportional(14.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.text);
    let width = galley.size().x + 28.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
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
                p.subtle_fill()
            } else {
                p.panel_strong
            },
            Stroke::new(1.0, p.border),
            p.text,
        )
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(rect, 8.0, stroke, StrokeKind::Inside);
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

/// Compact segmented-choice button.
pub fn choice_chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let font = FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.text);
    let width = galley.size().x + 22.0;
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
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(rect, 8.0, stroke, StrokeKind::Inside);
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

/// Thin divider line.
pub fn divider(ui: &mut Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border);
}

/// Section title with optional muted subtitle.
pub fn section_title(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(20.0).strong().color(p.text));
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(13.0).color(p.muted));
    }
}

/// Full-width toggle row with title, subtitle and a switch on the right.
pub fn toggle_row(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str, on: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 54.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, 8.0, p.subtle_fill());
    }
    painter.text(
        Pos2::new(rect.left() + 4.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(14.0),
        p.text,
    );
    if !subtitle.is_empty() {
        painter.text(
            Pos2::new(rect.left() + 4.0, rect.top() + 37.0),
            Align2::LEFT_CENTER,
            subtitle,
            FontId::proportional(12.0),
            p.muted,
        );
    }
    let switch_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 26.0, rect.center().y),
        vec2(40.0, 22.0),
    );
    let track = if on { p.accent } else { p.track };
    painter.rect_filled(switch_rect, 11.0, track);
    if !on {
        painter.rect_stroke(
            switch_rect,
            11.0,
            Stroke::new(1.0, p.border),
            StrokeKind::Inside,
        );
    }
    let knob_x = if on {
        switch_rect.right() - 11.0
    } else {
        switch_rect.left() + 11.0
    };
    painter.circle_filled(
        Pos2::new(knob_x, switch_rect.center().y),
        8.0,
        Color32::WHITE,
    );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Label/value row.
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

/// Horizontal slider with an accent-filled track and circular knob.
pub fn slider(
    ui: &mut Ui,
    p: &Palette,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click_and_drag());
    let left = rect.left() + 9.0;
    let right = rect.right() - 9.0;
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);
    let fraction = ((*value - min) / span).clamp(0.0, 1.0);
    let painter = ui.painter();
    let track_rect = Rect::from_min_max(
        Pos2::new(left, rect.center().y - 2.5),
        Pos2::new(right, rect.center().y + 2.5),
    );
    painter.rect_filled(track_rect, 2.5, p.track);
    let filled_right = left + (right - left) * fraction;
    let filled = Rect::from_min_max(
        Pos2::new(left, rect.center().y - 2.5),
        Pos2::new(filled_right.max(left + 2.5), rect.center().y + 2.5),
    );
    painter.rect_filled(filled, 2.5, p.accent);
    let knob_center = Pos2::new(filled_right, rect.center().y);
    painter.circle_filled(knob_center, 8.0, Color32::WHITE);
    painter.circle_stroke(knob_center, 8.0, Stroke::new(2.0, p.accent));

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
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format(*value)).size(13.0).color(p.text));
        });
    });
    slider(ui, p, value, range, step)
}

/// Horizontal progress bar with a fixed width.
pub fn progress_bar_sized(ui: &mut Ui, p: &Palette, width: f32, fraction: f32, color: Color32) {
    let width = width.max(1.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, p.track);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let fill = Rect::from_min_size(rect.min, vec2(width * fraction, rect.height()));
        painter.rect_filled(fill, 3.0, color);
    }
}

/// Sidebar navigation item.
pub fn sidebar_item(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 8.0, p.accent_soft);
    } else if response.hovered() {
        painter.rect_filled(rect, 8.0, p.subtle_fill());
    }
    let fg = if selected { p.accent } else { p.muted };
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 20.0, rect.center().y),
        vec2(16.0, 16.0),
    );
    draw_icon(painter, icon_rect, icon, fg, 1.5);
    painter.text(
        Pos2::new(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        if selected { p.accent } else { p.text },
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Paint a cached device image fitted into the allocated area.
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
        let icon_rect = Rect::from_center_size(
            rect.center(),
            vec2(width.min(height) * 0.4, width.min(height) * 0.4),
        );
        draw_icon(painter, icon_rect, fallback, p.muted, 1.5);
    }
}

/// Lighting preview strip.
pub fn lighting_preview(ui: &mut Ui, p: &Palette, color: Color32, effect: &str, brightness: u8) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    let painter = ui.painter();
    let alpha = (f32::from(brightness) / 100.0 * 255.0).round() as u8;
    painter.rect_filled(rect, 8.0, p.track);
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
            painter.rect_filled(seg, 0.0, with_alpha_local(hsv_to_rgb(hue), alpha));
        }
    } else {
        painter.rect_filled(rect, 8.0, with_alpha_local(color, alpha / 3));
        let inner = rect.shrink2(vec2(8.0, 11.0));
        painter.rect_filled(inner, 6.0, with_alpha_local(color, alpha));
    }
    painter.rect_stroke(rect, 8.0, Stroke::new(1.0, p.border), StrokeKind::Inside);
}

fn with_alpha_local(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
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
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(egui::Align::Min), add)
        .inner
}
