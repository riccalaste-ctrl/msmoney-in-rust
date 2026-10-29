# -*- coding: utf-8 -*-
"""Patch temporaneo: sostituisce draw_control con il renderer a bit di stile."""
from pathlib import Path

p = Path("src/ui/dialogs_catalog.rs")
s = p.read_text(encoding="utf-8")
start = s.index("fn draw_control(")
end = s.index("\nfn draw_template(", start)

new = r'''/// Bit di stile Win32 usati dal catalogo. I valori arrivano dai template
/// originali (`RT_DIALOG`), non da un'euristica sul testo dei dump.
const BS_TYPEMASK: u32 = 0x0000_000F;
const SS_TYPEMASK: u32 = 0x0000_001F;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_HSCROLL: u32 = 0x0010_0000;
const SS_CENTERIMAGE: u32 = 0x0000_0200;

const ES_CENTER: u32 = 0x0001;
const ES_RIGHT: u32 = 0x0002;
const ES_PASSWORD: u32 = 0x0020;
const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;
const BS_GROUPBOX: u32 = 0x0000_0008;
const BS_USERBUTTON: u32 = 0x0000_0009;
const BS_OWNERDRAW: u32 = 0x0000_000B;

/// Toglie i marcatori `{{...}}` del motore Money e i tag HTML più comuni,
/// lasciando il testo che l'utente vede davvero.
pub fn visible_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' && chars.peek() == Some(&'{') {
            chars.next();
            while let Some(ch) = chars.next() {
                if ch == '}' && chars.peek() == Some(&'}') {
                    chars.next();
                    break;
                }
            }
        } else if c == '<' {
            let mut tag = String::new();
            while let Some(ch) = chars.next() {
                if ch == '>' {
                    break;
                }
                tag.push(ch);
            }
            if tag.eq_ignore_ascii_case("br") || tag.eq_ignore_ascii_case("br/") {
                out.push(' ');
            }
        } else if c == '&' {
            let rest: String = chars.clone().take(8).collect();
            let mut entity = String::new();
            let mut consumed = 0usize;
            for (i, ch) in rest.chars().enumerate() {
                if ch == ';' {
                    consumed = i + 1;
                    break;
                }
                entity.push(ch);
                if i >= 7 {
                    break;
                }
            }
            if consumed > 0 {
                for _ in 0..consumed {
                    chars.next();
                }
                out.push(match entity.as_str() {
                    "amp" => '&',
                    "lt" => '<',
                    "gt" => '>',
                    "quot" => '"',
                    "apos" => '\'',
                    "nbsp" => ' ',
                    _ => ' ',
                });
            } else {
                out.push('&');
            }
        } else {
            out.push(c);
        }
    }
    strip_accel(&out)
}

fn button_kind(style: u32) -> u32 {
    style & BS_TYPEMASK
}

fn static_kind(style: u32) -> u32 {
    style & SS_TYPEMASK
}

fn draw_static(painter: &egui::Painter, rect: Rect, control: &TemplateControl, px: f32) {
    let kind = static_kind(control.style_bits);
    match kind {
        3 | 5 => {
            painter.rect_filled(rect, 0, Color32::from_rgb(0xE9, 0xEE, 0xF7));
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, Color32::from_rgb(0xC2, 0xC8, 0xD4)),
                StrokeKind::Inside,
            );
        }
        4 | 6 => {
            painter.rect_filled(rect, 0, Color32::from_rgb(0xF4, 0xF4, 0xF0));
            if !control.text.trim().is_empty() {
                paint_text(
                    painter,
                    rect,
                    &control.text,
                    (px * 0.8).max(7.0),
                    theme::MUTED,
                    Align::Center,
                    false,
                    true,
                );
            }
        }
        7 => {
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, theme::WIN_SHADOW),
                StrokeKind::Inside,
            );
        }
        8 | 9 => {
            let y = rect.center().y;
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, theme::WIN_SHADOW),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left(), y + 1.0),
                    Pos2::new(rect.right(), y + 1.0),
                ],
                Stroke::new(1.0_f32, theme::WIN_LIGHT),
            );
        }
        10 => {
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, theme::WIN_SHADOW),
                StrokeKind::Inside,
            );
            painter.rect_stroke(
                rect.shrink(1.0),
                0,
                Stroke::new(1.0_f32, theme::WIN_LIGHT),
                StrokeKind::Inside,
            );
        }
        11 => painter.rect_filled(rect, 0, Color32::BLACK),
        12 => painter.rect_filled(rect, 0, Color32::from_rgb(0xC0, 0xC0, 0xC0)),
        13 => painter.rect_filled(rect, 0, Color32::WHITE),
        14 => painter.rect_stroke(
            rect,
            0,
            Stroke::new(1.0_f32, Color32::BLACK),
            StrokeKind::Inside,
        ),
        15 => painter.rect_stroke(
            rect,
            0,
            Stroke::new(1.0_f32, theme::WIN_SHADOW),
            StrokeKind::Inside,
        ),
        16 => painter.rect_stroke(
            rect,
            0,
            Stroke::new(1.0_f32, theme::WIN_LIGHT),
            StrokeKind::Inside,
        ),
        _ => {
            let align = match kind {
                1 => Align::RIGHT,
                2 => Align::Center,
                _ => Align::LEFT,
            };
            let center = control.style_bits & SS_CENTERIMAGE != 0;
            paint_text(
                painter,
                rect,
                &control.text,
                px,
                theme::TEXT,
                align,
                true,
                center,
            );
        }
    }
}

fn draw_scrollbar(painter: &egui::Painter, rect: Rect, vertical: bool, scale: f32) {
    painter.rect_filled(rect, 0, theme::WIN_FACE);
    bevel_button(painter, rect);
    let arrow = (9.0 * scale / DEFAULT_SCALE).clamp(7.0, 15.0);
    if vertical {
        let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), arrow));
        let bottom = Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - arrow),
            Vec2::new(rect.width(), arrow),
        );
        for (r, up) in [(top, true), (bottom, false)] {
            bevel_button(painter, r);
            let c = r.center();
            let t = (arrow * 0.22).clamp(2.0, 4.0);
            let points = if up {
                vec![
                    Pos2::new(c.x - t, c.y + t * 0.5),
                    Pos2::new(c.x + t, c.y + t * 0.5),
                    Pos2::new(c.x, c.y - t * 0.6),
                ]
            } else {
                vec![
                    Pos2::new(c.x - t, c.y - t * 0.5),
                    Pos2::new(c.x + t, c.y - t * 0.5),
                    Pos2::new(c.x, c.y + t * 0.6),
                ]
            };
            painter.add(egui::Shape::convex_polygon(points, theme::TEXT, Stroke::NONE));
        }
        let track = Rect::from_min_max(
            Pos2::new(rect.left() + 1.0, top.bottom()),
            Pos2::new(rect.right() - 1.0, bottom.top()),
        );
        if track.height() > 6.0 {
            let thumb = Rect::from_min_size(
                Pos2::new(track.left() + 1.0, track.top() + 2.0),
                Vec2::new(track.width() - 2.0, (track.height() * 0.35).max(8.0)),
            );
            bevel_button(painter, thumb);
        }
    } else {
        let left = Rect::from_min_size(rect.min, Vec2::new(arrow, rect.height()));
        let right = Rect::from_min_size(
            Pos2::new(rect.right() - arrow, rect.top()),
            Vec2::new(arrow, rect.height()),
        );
        for (r, left_arrow) in [(left, true), (right, false)] {
            bevel_button(painter, r);
            let c = r.center();
            let t = (arrow * 0.22).clamp(2.0, 4.0);
            let points = if left_arrow {
                vec![
                    Pos2::new(c.x + t * 0.5, c.y - t),
                    Pos2::new(c.x + t * 0.5, c.y + t),
                    Pos2::new(c.x - t * 0.6, c.y),
                ]
            } else {
                vec![
                    Pos2::new(c.x - t * 0.5, c.y - t),
                    Pos2::new(c.x - t * 0.5, c.y + t),
                    Pos2::new(c.x + t * 0.6, c.y),
                ]
            };
            painter.add(egui::Shape::convex_polygon(points, theme::TEXT, Stroke::NONE));
        }
    }
}

fn draw_updown(painter: &egui::Painter, rect: Rect, _scale: f32) {
    let half = rect.height() / 2.0;
    let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), half));
    let bottom = Rect::from_min_size(
        Pos2::new(rect.left(), rect.top() + half),
        Vec2::new(rect.width(), half),
    );
    for (r, up) in [(top, true), (bottom, false)] {
        bevel_button(painter, r);
        let c = r.center();
        let t = (rect.width() * 0.18).clamp(2.0, 4.0);
        let points = if up {
            vec![
                Pos2::new(c.x - t, c.y + t * 0.5),
                Pos2::new(c.x + t, c.y + t * 0.5),
                Pos2::new(c.x, c.y - t * 0.6),
            ]
        } else {
            vec![
                Pos2::new(c.x - t, c.y - t * 0.5),
                Pos2::new(c.x + t, c.y - t * 0.5),
                Pos2::new(c.x, c.y + t * 0.6),
            ]
        };
        painter.add(egui::Shape::convex_polygon(points, theme::TEXT, Stroke::NONE));
    }
}

fn draw_tabs(painter: &egui::Painter, rect: Rect) {
    let height = (rect.height() * 0.28).clamp(14.0, 26.0);
    let width = (rect.width() / 3.0).max(24.0);
    for i in 0..3 {
        let tab = Rect::from_min_size(
            Pos2::new(rect.left() + i as f32 * width, rect.top()),
            Vec2::new(width, height),
        );
        painter.rect_filled(
            tab,
            0,
            if i == 0 { Color32::WHITE } else { theme::WIN_FACE },
        );
        painter.rect_stroke(
            tab,
            0,
            Stroke::new(1.0_f32, theme::WIN_SHADOW),
            StrokeKind::Inside,
        );
    }
}

fn draw_control(
    painter: &egui::Painter,
    origin: Pos2,
    template: &DialogTemplate,
    control: &TemplateControl,
    scale: f32,
) {
    let rect = control_rect(origin, control, scale);
    let inner = rect.shrink(1.0);
    let px = text_size(template, scale);
    let class = control.class.to_lowercase();
    let style = control.style_bits;
    match class.as_str() {
        "classbarnpict" => {
            painter.rect_filled(rect, 0, Color32::from_rgb(0xE9, 0xEE, 0xF7));
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, Color32::from_rgb(0xC2, 0xC8, 0xD4)),
                StrokeKind::Inside,
            );
            paint_text(
                painter,
                rect,
                &control.text,
                (px * 0.8).max(7.0),
                Color32::from_rgb(0x7A, 0x85, 0x99),
                Align::Center,
                false,
                true,
            );
        }
        "classbarnpenline" => {
            let y = rect.center().y;
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, theme::BORDER),
            );
        }
        "static" => draw_static(painter, rect, control, px),
        "button" => {
            let kind = button_kind(style);
            if kind == BS_GROUPBOX {
                painter.rect_stroke(
                    rect,
                    0,
                    Stroke::new(1.0_f32, theme::WIN_SHADOW),
                    StrokeKind::Inside,
                );
                if !control.text.trim().is_empty() {
                    let label = Rect::from_min_size(
                        rect.left_top() + Vec2::new(6.0 * scale, -px * 0.55),
                        Vec2::new(rect.width() - 12.0 * scale, px * 1.2),
                    );
                    painter.rect_filled(label, 0, theme::WIN_FACE);
                    paint_text(
                        painter,
                        label,
                        &control.text,
                        px,
                        theme::TEXT,
                        Align::LEFT,
                        false,
                        true,
                    );
                }
            } else if kind == 2 || kind == 3 {
                let box_side = (11.0 * scale / DEFAULT_SCALE).clamp(9.0, 16.0);
                let b = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.center().y - box_side * 0.5),
                    Vec2::splat(box_side),
                );
                sunken(painter, b, Color32::WHITE);
                paint_text(
                    painter,
                    rect.translate(Vec2::new(box_side + 4.0, 0.0)),
                    &control.text,
                    px,
                    theme::TEXT,
                    Align::LEFT,
                    false,
                    true,
                );
            } else if kind == 6 || kind == 7 {
                let box_side = (11.0 * scale / DEFAULT_SCALE).clamp(9.0, 16.0);
                let b = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.center().y - box_side * 0.5),
                    Vec2::splat(box_side),
                );
                sunken(painter, b, Color32::from_rgb(0xB8, 0xB8, 0xB8));
                paint_text(
                    painter,
                    rect.translate(Vec2::new(box_side + 4.0, 0.0)),
                    &control.text,
                    px,
                    theme::TEXT,
                    Align::LEFT,
                    false,
                    true,
                );
            } else if kind == 4 || kind == 5 {
                let r = (5.5 * scale / DEFAULT_SCALE).clamp(4.5, 8.0);
                let center = Pos2::new(rect.left() + r, rect.center().y);
                painter.circle_filled(center, r, Color32::WHITE);
                painter.circle_stroke(center, r, Stroke::new(1.0_f32, theme::WIN_SHADOW));
                paint_text(
                    painter,
                    rect.translate(Vec2::new(r * 2.0 + 4.0, 0.0)),
                    &control.text,
                    px,
                    theme::TEXT,
                    Align::LEFT,
                    false,
                    true,
                );
            } else if kind == BS_USERBUTTON || kind == BS_OWNERDRAW {
                painter.rect_filled(rect, 0, theme::WIN_FACE);
                if !control.text.trim().is_empty() {
                    paint_text(
                        painter,
                        rect,
                        &control.text,
                        px,
                        theme::TEXT,
                        Align::LEFT,
                        true,
                        true,
                    );
                }
            } else {
                bevel_button(painter, rect);
                if style & BS_DEFPUSHBUTTON != 0 {
                    painter.rect_stroke(
                        rect.shrink(3.0),
                        0,
                        Stroke::new(1.0_f32, theme::TEXT),
                        StrokeKind::Inside,
                    );
                }
                paint_text(
                    painter,
                    inner,
                    &control.text,
                    px,
                    theme::TEXT,
                    Align::Center,
                    false,
                    true,
                );
            }
        }
        "edit" | "classregedit" | "classmoneyimeedit" => {
            sunken(painter, rect, Color32::WHITE);
            let align = if style & ES_CENTER != 0 {
                Align::Center
            } else if style & ES_RIGHT != 0 {
                Align::RIGHT
            } else {
                Align::LEFT
            };
            let text = if style & ES_PASSWORD != 0 && !control.text.is_empty() {
                "•".repeat(control.text.chars().count())
            } else {
                control.text.clone()
            };
            paint_text(
                painter,
                inner.shrink2(Vec2::new(3.0, 0.0)),
                &text,
                px,
                theme::TEXT,
                align,
                false,
                true,
            );
        }
        "combobox" | "classbarncombo" => {
            sunken(painter, rect, Color32::WHITE);
            let list_style = style & 0x0000_0003;
            if list_style != 1 {
                let arrow_w = (18.0 * scale / DEFAULT_SCALE).clamp(12.0, 26.0);
                let arrow = Rect::from_min_max(
                    Pos2::new(rect.right() - arrow_w, rect.top()),
                    Pos2::new(rect.right(), rect.bottom()),
                );
                bevel_button(painter, arrow);
                let c = arrow.center();
                let tri = (arrow_w * 0.22).clamp(3.0, 6.0);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(c.x - tri, c.y - tri * 0.5),
                        Pos2::new(c.x + tri, c.y - tri * 0.5),
                        Pos2::new(c.x, c.y + tri * 0.7),
                    ],
                    theme::TEXT,
                    Stroke::NONE,
                ));
            }
            paint_text(
                painter,
                inner.shrink2(Vec2::new(3.0, 0.0)),
                &control.text,
                px,
                theme::TEXT,
                Align::LEFT,
                false,
                true,
            );
        }
        "listbox" | "syslistview32" | "systreeview32" => {
            sunken(painter, rect, Color32::WHITE);
            let scroll = (14.0 * scale / DEFAULT_SCALE).clamp(11.0, 20.0);
            if style & WS_VSCROLL != 0 {
                let bar = Rect::from_min_max(
                    Pos2::new(rect.right() - scroll, rect.top() + 1.0),
                    Pos2::new(rect.right() - 1.0, rect.bottom() - 1.0),
                );
                draw_scrollbar(painter, bar, true, scale);
            }
            if style & WS_HSCROLL != 0 {
                let bar = Rect::from_min_max(
                    Pos2::new(rect.left() + 1.0, rect.bottom() - scroll),
                    Pos2::new(rect.right() - 1.0, rect.bottom() - 1.0),
                );
                draw_scrollbar(painter, bar, false, scale);
            }
            paint_text(
                painter,
                inner.shrink2(Vec2::new(3.0, 2.0)),
                &control.text,
                px,
                theme::TEXT,
                Align::LEFT,
                true,
                false,
            );
        }
        "msctls_updown32" => draw_updown(painter, rect, scale),
        "msctls_progress32" => {
            sunken(painter, rect, Color32::WHITE);
            let fill = Rect::from_min_size(
                rect.shrink(2.0).min,
                Vec2::new(rect.width() * 0.55, rect.height() - 4.0),
            );
            painter.rect_filled(fill, 0, theme::WIN_FACE);
        }
        "systabcontrol32" => draw_tabs(painter, rect),
        "classmoneytitle" => {
            paint_text(
                painter,
                rect,
                &control.text,
                (px * 1.15).max(px + 1.0),
                theme::TEXT,
                Align::LEFT,
                false,
                true,
            );
        }
        "classmoneystatic" => draw_static(painter, rect, control, px),
        "classmoneytasklist" => {
            sunken(painter, rect, Color32::WHITE);
            for i in 0..4 {
                let y = rect.top() + 6.0 + i as f32 * (px + 4.0);
                if y + px > rect.bottom() {
                    break;
                }
                painter.line_segment(
                    [
                        Pos2::new(rect.left() + 6.0, y),
                        Pos2::new(rect.right() - 6.0, y),
                    ],
                    Stroke::new(1.0_f32, theme::BORDER),
                );
            }
        }
        "classbarndibicon" => {
            painter.rect_filled(rect, 0, Color32::from_rgb(0xE9, 0xEE, 0xF7));
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, Color32::from_rgb(0xC2, 0xC8, 0xD4)),
                StrokeKind::Inside,
            );
        }
        "classmoneyoverlay" => {}
        "classcrtwin" => {
            sunken(painter, rect, Color32::from_rgb(0xE9, 0xEE, 0xF7));
        }
        "classbarnbox" => {
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, theme::BORDER),
                StrokeKind::Inside,
            );
        }
        "classbarnbracket" => {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.left(), rect.bottom()),
                ],
                Stroke::new(1.0_f32, theme::BORDER),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.center().y),
                    Pos2::new(rect.right(), rect.center().y),
                ],
                Stroke::new(1.0_f32, theme::BORDER),
            );
        }
        _ => {
            if !control.text.trim().is_empty() {
                paint_text(
                    painter,
                    rect,
                    &control.text,
                    px,
                    theme::TEXT,
                    Align::LEFT,
                    true,
                    true,
                );
            }
        }
    }
}
'''

p.write_text(s[:start] + new + s[end:], encoding="utf-8")
print("ok", len(s), "->", len(s[:start] + new + s[end:]))
