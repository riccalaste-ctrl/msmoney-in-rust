//! ui/dialogs_catalog.rs — catalogo 1:1 dei template di dialogo originali.
//!
//! I dump delle risorse (`verifica-2026-10-18/ui/dialogs/*.txt`) contengono
//! 676 template con titolo, dimensione in DLU e 6.806 controlli con posizione,
//! classe e testo. Questo modulo li incorpora (`assets/dialogs.json`), li
//! elenca per titolo e li disegna alla stessa geometria dell'originale.
//!
//! È il motore su cui si appoggerà il cablaggio delle 238 finestre: la resa è
//! ancora di sola lettura, ma la disposizione e i controlli sono quelli veri.
//! La scala è tarabile per singola finestra e viene ricordata in `settings`.

use std::sync::OnceLock;

use eframe::egui::{
    self, Align, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};
use serde::Deserialize;

use super::app::MoneyApp;
#[cfg(windows)]
use super::native_dlg;
use super::template_dialog::{self, TemplateDialogForm};
use super::theme;

/// Valore di partenza: 1 DLU ≈ 1,6 px a 96 DPI con Tahoma 8pt.
pub const DEFAULT_SCALE: f32 = 1.6;

#[derive(Deserialize, Clone, Debug)]
pub struct DialogTemplate {
    pub module: String,
    pub id: i64,
    #[serde(default)]
    pub lang: u32,
    #[serde(default)]
    pub help_id: u32,
    #[serde(default)]
    pub style: u32,
    #[serde(default)]
    pub ex_style: u32,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    pub title: String,
    pub w: i32,
    pub h: i32,
    pub font: String,
    pub font_size: f32,
    #[serde(default)]
    pub font_weight: u32,
    #[serde(default)]
    pub font_italic: bool,
    #[serde(default)]
    pub font_charset: u8,
    #[serde(default)]
    pub controls: Vec<TemplateControl>,
}

/// Un controllo del template, con i bit di stile Win32 esatti letti dal
/// `RT_DIALOG` (non l'insieme ambiguo dei dump testuali).
#[derive(Deserialize, Clone, Debug)]
pub struct TemplateControl {
    pub id: i64,
    pub class: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    #[serde(default)]
    pub text: String,
    #[serde(default, rename = "style")]
    pub style_bits: u32,
    #[serde(default)]
    pub ex_style: u32,
    #[serde(default)]
    pub help_id: u32,
}

/// Un titolo del catalogo con tutte le sue varianti (fino a 31 per il
/// prestito rateale: sono le pagine della procedura guidata).
pub struct TitleEntry {
    pub title: String,
    pub templates: Vec<usize>,
}

static TEMPLATES: OnceLock<Vec<DialogTemplate>> = OnceLock::new();
static TITLES: OnceLock<Vec<TitleEntry>> = OnceLock::new();

pub fn templates() -> &'static [DialogTemplate] {
    TEMPLATES.get_or_init(|| {
        #[derive(Deserialize)]
        struct File {
            templates: Vec<DialogTemplate>,
        }
        serde_json::from_str::<File>(include_str!("../../assets/dialogs.json"))
            .map(|file| file.templates)
            .unwrap_or_default()
    })
}

/// Elenco dei titoli, in ordine alfabetico; le finestre senza titolo finiscono
/// in fondo con l'etichetta «(senza titolo)».
pub fn title_index() -> &'static [TitleEntry] {
    TITLES.get_or_init(|| {
        let mut entries: Vec<TitleEntry> = Vec::new();
        for (index, template) in templates().iter().enumerate() {
            let label = if template.title.trim().is_empty() {
                "(senza titolo)".to_string()
            } else {
                template.title.clone()
            };
            match entries.iter_mut().find(|e| e.title == label) {
                Some(entry) => entry.templates.push(index),
                None => entries.push(TitleEntry {
                    title: label,
                    templates: vec![index],
                }),
            }
        }
        entries.sort_by(|a, b| {
            let untitled = |s: &str| s.starts_with('(');
            untitled(&a.title)
                .cmp(&untitled(&b.title))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        entries
    })
}

/// Stato della finestra «Finestre originali».
pub struct CatalogForm {
    pub query: String,
    pub title: usize,
    pub variant: usize,
    pub scale: f32,
    pub status: String,
    /// Anteprima interattiva aperta con «Apri interattiva».
    pub live: Option<Box<TemplateDialogForm>>,
}

impl Default for CatalogForm {
    fn default() -> Self {
        CatalogForm {
            query: String::new(),
            title: 0,
            variant: 0,
            scale: DEFAULT_SCALE,
            status: String::new(),
            live: None,
        }
    }
}

impl CatalogForm {
    pub fn new() -> Self {
        Self::default()
    }
}

fn scale_key(template: &DialogTemplate) -> String {
    format!("dlgscale_{}_{}", template.module, template.id)
}

fn load_scale(app: &MoneyApp, template: &DialogTemplate) -> f32 {
    app.db
        .setting(&scale_key(template))
        .and_then(|v| v.replace(',', ".").parse::<f32>().ok())
        .filter(|v| (0.8..=3.0).contains(v))
        .unwrap_or(DEFAULT_SCALE)
}

/// Rettangolo di un controllo nella scala scelta: funzione pura, così il
/// calcolo della geometria è verificabile senza aprire una finestra.
pub fn control_rect(origin: Pos2, control: &TemplateControl, scale: f32) -> Rect {
    Rect::from_min_size(
        origin + Vec2::new(control.x as f32 * scale, control.y as f32 * scale),
        Vec2::new(
            (control.w as f32 * scale).max(1.0),
            (control.h as f32 * scale).max(1.0),
        ),
    )
}

/// Toglie gli acceleratori `&` dalle etichette Win32, lasciando `&&` come `&`.
pub fn strip_accel(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            if chars.peek() == Some(&'&') {
                chars.next();
                out.push('&');
            }
            // Un singolo & è solo un acceleratore: non si stampa.
        } else {
            out.push(c);
        }
    }
    out
}

fn text_size(template: &DialogTemplate, scale: f32) -> f32 {
    (template.font_size * 1.34 * scale / DEFAULT_SCALE).clamp(7.0, 22.0)
}

/// Disegna il testo dentro `rect` con a capo e allineamento.
fn paint_text(
    painter: &egui::Painter,
    rect: Rect,
    text: &str,
    size: f32,
    color: Color32,
    align: Align,
    wrap: bool,
    valign_center: bool,
) {
    let text = visible_text(text);
    if text.trim().is_empty() {
        return;
    }
    let mut job = egui::text::LayoutJob::single_section(
        text,
        egui::TextFormat {
            font_id: FontId::proportional(size),
            color,
            ..Default::default()
        },
    );
    job.wrap.max_width = if wrap { rect.width().max(8.0) } else { f32::INFINITY };
    job.halign = align;
    let galley = painter.layout_job(job);
    let mut pos = rect.left_top();
    pos.x = match align {
        Align::Center => rect.center().x - galley.size().x * 0.5,
        Align::RIGHT => rect.right() - galley.size().x,
        _ => rect.left(),
    };
    pos.y = if valign_center {
        rect.center().y - galley.size().y * 0.5
    } else {
        rect.top()
    };
    painter.galley(pos, galley, color);
}

fn bevel_button(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 0, theme::WIN_FACE);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, theme::WIN_LIGHT),
    );
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        Stroke::new(1.0_f32, theme::WIN_LIGHT),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, theme::WIN_DARK),
    );
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1.0_f32, theme::WIN_DARK),
    );
}

fn sunken(painter: &egui::Painter, rect: Rect, fill: Color32) {
    painter.rect_filled(rect, 0, fill);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, theme::WIN_SHADOW),
    );
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        Stroke::new(1.0_f32, theme::WIN_SHADOW),
    );
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1.0_f32, theme::WIN_LIGHT),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, theme::WIN_LIGHT),
    );
}

/// Bit di stile Win32 usati dal catalogo. I valori arrivano dai template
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
const BS_GROUPBOX: u32 = 0x0000_0007;
const BS_USERBUTTON: u32 = 0x0000_0008;
const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;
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
                    // Sentinella: `strip_accel` toglie i singoli `&`, ma questo
                    // è un carattere vero e deve restare.
                    "amp" => '\u{E000}',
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
    strip_accel(&out).replace('\u{E000}', "&")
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
        11 => {
            painter.rect_filled(rect, 0, Color32::BLACK);
        }
        12 => {
            painter.rect_filled(rect, 0, Color32::from_rgb(0xC0, 0xC0, 0xC0));
        }
        13 => {
            painter.rect_filled(rect, 0, Color32::WHITE);
        }
        14 => {
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, Color32::BLACK),
                StrokeKind::Inside,
            );
        }
        15 => {
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, theme::WIN_SHADOW),
                StrokeKind::Inside,
            );
        }
        16 => {
            painter.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, theme::WIN_LIGHT),
                StrokeKind::Inside,
            );
        }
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

pub(crate) fn draw_control(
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
    // Win32 ritaglia il testo al rettangolo del controllo: senza questo,
    // le istruzioni lunghe dei template invadono i controlli vicini.
    let outer_painter = painter;
    let clipped = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    let painter = &clipped;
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
                    outer_painter.rect_filled(label, 0, theme::WIN_FACE);
                    paint_text(
                        outer_painter,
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
            } else if kind == 5 || kind == 6 {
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
            } else if kind == 4 || kind == BS_AUTORADIOBUTTON {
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

fn draw_template(ui: &mut egui::Ui, origin: Pos2, template: &DialogTemplate, scale: f32) {
    let title_h = (20.0 * scale / DEFAULT_SCALE).clamp(17.0, 30.0);
    let content = Rect::from_min_size(
        origin + Vec2::new(0.0, title_h),
        Vec2::new(
            (template.w as f32 * scale).max(40.0),
            (template.h as f32 * scale).max(30.0),
        ),
    );
    let outer = Rect::from_min_size(
        origin,
        Vec2::new(content.width(), title_h + content.height()),
    );
    let painter = ui.painter();

    // Ombra e faccia della finestra.
    painter.rect_filled(
        outer.translate(Vec2::new(3.0, 3.0)),
        0,
        Color32::from_black_alpha(60),
    );
    painter.rect_filled(outer, 0, theme::WIN_FACE);
    painter.rect_stroke(
        outer,
        0,
        Stroke::new(1.0_f32, theme::WIN_DARK),
        StrokeKind::Inside,
    );
    // Barra del titolo blu con il nome della finestra.
    let bar = Rect::from_min_size(origin, Vec2::new(outer.width(), title_h));
    painter.rect_filled(bar, 0, theme::SELECT_NAVY);
    paint_text(
        painter,
        bar.shrink2(Vec2::new(6.0, 0.0)),
        if template.title.trim().is_empty() {
            "Microsoft Money"
        } else {
            &template.title
        },
        (title_h * 0.55).clamp(9.0, 16.0),
        Color32::WHITE,
        Align::LEFT,
        false,
        true,
    );
    let close = Rect::from_center_size(
        Pos2::new(bar.right() - title_h * 0.55, bar.center().y),
        Vec2::splat((title_h * 0.62).clamp(11.0, 20.0)),
    );
    painter.rect_filled(close, 0, theme::WIN_FACE);
    painter.rect_stroke(
        close,
        0,
        Stroke::new(1.0_f32, theme::WIN_DARK),
        StrokeKind::Inside,
    );
    paint_text(
        painter,
        close,
        "✕",
        (title_h * 0.45).clamp(7.0, 13.0),
        theme::TEXT,
        Align::Center,
        false,
        true,
    );

    // Corpo del dialogo.
    painter.rect_stroke(
        content,
        0,
        Stroke::new(1.0_f32, theme::BORDER),
        StrokeKind::Inside,
    );
    let clipped = painter.with_clip_rect(content.intersect(ui.clip_rect()));
    for control in &template.controls {
        draw_control(&clipped, content.min, template, control, scale);
    }
}

/// Finestra «Finestre originali»: elenco per titolo, varianti e anteprima 1:1.
pub fn show_catalog(ctx: &egui::Context, app: &mut MoneyApp, form: &mut CatalogForm) -> bool {
    let mut open = true;
    egui::Window::new("Finestre originali")
        .collapsible(false)
        .resizable(true)
        .default_size([1010.0, 660.0])
        .min_width(720.0)
        .open(&mut open)
        .show(ctx, |ui| {
            let entries = title_index();
            if form.title >= entries.len() {
                form.title = 0;
            }
            let needle = form.query.trim().to_lowercase();
            let visible: Vec<usize> = entries
                .iter()
                .enumerate()
                .filter(|(_, e)| needle.is_empty() || e.title.to_lowercase().contains(&needle))
                .map(|(i, _)| i)
                .collect();

            let height = ui.available_height().max(320.0);
            ui.horizontal_top(|ui| {
                // Dentro un layout orizzontale il figlio eredita la direzione:
                // senza top_down l'elenco dei titoli si distende su una riga
                // sola e spinge fuori schermo l'anteprima.
                ui.allocate_ui_with_layout(
                    Vec2::new(310.0, height),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} finestre · {} template · {} controlli",
                            entries.len(),
                            templates().len(),
                            templates().iter().map(|t| t.controls.len()).sum::<usize>()
                        ))
                        .size(10.5)
                        .color(theme::MUTED),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut form.query)
                            .desired_width(290.0)
                            .hint_text("Cerca una finestra…"),
                    );
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("template_titles")
                        .auto_shrink([false, false])
                        .max_height(height - 64.0)
                        .show(ui, |ui| {
                            for index in &visible {
                                let entry = &entries[*index];
                                let label = format!("{}  ({})", entry.title, entry.templates.len());
                                if ui
                                    .selectable_label(form.title == *index, label)
                                    .clicked()
                                    && form.title != *index
                                {
                                    form.title = *index;
                                    form.variant = 0;
                                    form.status.clear();
                                    let first = entry.templates[0];
                                    form.scale = load_scale(app, &templates()[first]);
                                }
                            }
                        });
                    },
                );
                ui.separator();
                ui.vertical(|ui| {
                    let entry = &entries[form.title];
                    if form.variant >= entry.templates.len() {
                        form.variant = 0;
                    }
                    let template = &templates()[entry.templates[form.variant]];
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(if template.title.trim().is_empty() {
                                "(senza titolo)"
                            } else {
                                &template.title
                            })
                            .size(14.0)
                            .strong()
                            .color(theme::NAVY),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} · DIALOG {} · {}×{} DLU · {} controlli",
                                template.module,
                                template.id,
                                template.w,
                                template.h,
                                template.controls.len()
                            ))
                            .size(10.5)
                            .color(theme::MUTED),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Variante").size(10.5).color(theme::MUTED));
                        if entry.templates.len() > 1 {
                            let mut variant = form.variant;
                            egui::ComboBox::from_id_salt("template_variant")
                                .selected_text(format!(
                                    "{} di {}",
                                    variant + 1,
                                    entry.templates.len()
                                ))
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    for i in 0..entry.templates.len() {
                                        ui.selectable_value(&mut variant, i, format!("{}", i + 1));
                                    }
                                });
                            if variant != form.variant {
                                form.variant = variant;
                                form.scale =
                                    load_scale(app, &templates()[entry.templates[variant]]);
                                form.status.clear();
                            }
                        } else {
                            ui.label(RichText::new("unica").size(10.5));
                        }
                        ui.add_space(12.0);
                        ui.label(RichText::new("Scala").size(10.5).color(theme::MUTED));
                        ui.add(
                            egui::Slider::new(&mut form.scale, 1.0..=2.4)
                                .step_by(0.05)
                                .fixed_decimals(2)
                                .suffix(" px/DLU"),
                        );
                        if theme::bevel_button(ui, "Salva scala", 100.0).clicked() {
                            let _ = app
                                .db
                                .set_setting(&scale_key(template), &format!("{:.2}", form.scale));
                            form.status = format!("Scala {:.2} salvata per questa finestra.", form.scale);
                        }
                        if theme::bevel_button(ui, "Predefinita", 96.0).clicked() {
                            form.scale = DEFAULT_SCALE;
                        }
                        if theme::bevel_button(ui, "Apri interattiva", 128.0).clicked() {
                            form.live = Some(Box::new(TemplateDialogForm::new(template)));
                        }
                        // La stessa finestra, però creata da Windows dal template:
                        // il confronto fra le due è la misura della fedeltà.
                        #[cfg(windows)]
                        if theme::bevel_button(ui, "Apri come Windows", 150.0).clicked() {
                            form.status = match native_dlg::open(template) {
                                Ok(_) => format!(
                                    "Finestra nativa aperta: {}x{} px, {} controlli.",
                                    template.w,
                                    template.h,
                                    template.controls.len()
                                ),
                                Err(err) => format!("Finestra nativa non aperta: {err}"),
                            };
                        }
                    });
                    if !form.status.is_empty() {
                        ui.label(
                            RichText::new(&form.status)
                                .size(10.5)
                                .color(theme::GREEN),
                        );
                    }
                    ui.add_space(4.0);
                    let total = Vec2::new(
                        template.w as f32 * form.scale + 40.0,
                        template.h as f32 * form.scale
                            + (20.0 * form.scale / DEFAULT_SCALE).clamp(17.0, 30.0)
                            + 40.0,
                    );
                    egui::ScrollArea::both()
                        .id_salt("template_canvas")
                        .auto_shrink([false, false])
                        .max_height((height - 76.0).max(200.0))
                        .show(ui, |ui| {
                            let (rect, _) = ui.allocate_exact_size(
                                total.max(Vec2::new(320.0, 180.0)),
                                Sense::hover(),
                            );
                            draw_template(ui, rect.left_top() + Vec2::splat(10.0), template, form.scale);
                        });
                });
            });
        });
    if let Some(live) = form.live.as_mut() {
        template_dialog::show_live(ctx, live, &mut form.status);
        let closed = !live.open;
        if closed {
            form.live = None;
        }
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_completo_dai_dialoghi_originali() {
        assert_eq!(templates().len(), 676, "template attesi da RT_DIALOG");
        let controls: usize = templates().iter().map(|t| t.controls.len()).sum();
        assert_eq!(controls, 6_806, "controlli attesi da RT_DIALOG");
        // 237 titoli distinti + il gruppo «senza titolo» = le 238 finestre
        // scelte come obiettivo di parità.
        assert_eq!(title_index().len(), 238, "finestre distinte");
        assert!(title_index().iter().any(|t| t.title == "(senza titolo)"));
        assert!(templates().iter().any(|t| t.title == "Nuovo conto"));
        assert!(templates().iter().any(|t| t.title == "Righe e colonne"));
        // Ogni controllo ha i bit di stile veri: niente più insiemi ambigui.
        assert!(templates()
            .iter()
            .flat_map(|t| t.controls.iter())
            .all(|c| c.style_bits != 0 && !c.class.trim().is_empty()));
    }

    #[test]
    fn i_tipi_di_controllo_vengono_dai_bit_win32() {
        let mut push = 0usize;
        let mut defpush = 0usize;
        let mut checkbox = 0usize;
        let mut tristate = 0usize;
        let mut radio = 0usize;
        let mut groupbox = 0usize;
        let mut tabstop = 0usize;
        for control in templates().iter().flat_map(|t| t.controls.iter()) {
            if control.class.eq_ignore_ascii_case("button") {
                match button_kind(control.style_bits) {
                    0 => push += 1,
                    1 => defpush += 1,
                    2 | 3 => checkbox += 1,
                    4 | 9 => radio += 1,
                    5 | 6 => tristate += 1,
                    7 => groupbox += 1,
                    _ => {}
                }
            }
            if control.style_bits & 0x0001_0000 != 0 {
                tabstop += 1;
            }
        }
        assert_eq!(push, 840);
        assert_eq!(defpush, 348);
        assert_eq!(checkbox, 330);
        assert_eq!(tristate, 0);
        assert_eq!(radio, 484);
        assert_eq!(groupbox, 267);
        assert_eq!(tabstop, 2_547);
    }

    #[test]
    fn marcatori_e_tag_spariscono_dal_testo() {
        assert_eq!(visible_text("Creazione guidata{{fnts=6}}"), "Creazione guidata");
        assert_eq!(visible_text("<b>Importo</b> &amp; totale"), "Importo & totale");
        assert_eq!(visible_text("&Password:"), "Password:");
        assert_eq!(visible_text("a &lt; b"), "a < b");
    }

    #[test]
    fn geometria_scalata_senza_perdite() {
        let control = TemplateControl {
            id: 1,
            class: "STATIC".into(),
            x: 10,
            y: 20,
            w: 30,
            h: 12,
            text: "Ciao".into(),
            style_bits: 0,
            ex_style: 0,
            help_id: 0,
        };
        let rect = control_rect(Pos2::new(100.0, 50.0), &control, 2.0);
        assert_eq!(rect.left(), 120.0);
        assert_eq!(rect.top(), 90.0);
        assert_eq!(rect.width(), 60.0);
        assert_eq!(rect.height(), 24.0);
    }

    #[test]
    fn etichette_senza_acceleratori() {
        assert_eq!(strip_accel("&Soggetto a tassazione"), "Soggetto a tassazione");
        assert_eq!(strip_accel("C&onto"), "Conto");
        assert_eq!(strip_accel("Cassa && banca"), "Cassa & banca");
        assert_eq!(strip_accel("Nessun &"), "Nessun ");
    }
}
