//! ui/theme.rs — tema e widget disegnati a mano per riprodurre l'aspetto di
//! Microsoft Money 2000 (barra menu classica, toolbar a rilievo, pannello di
//! navigazione blu, registro a righe, barre del budget).

use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

// ------------------------------------------------------------------- aree

/// Aree funzionali di Money 2000: ognuna ha il proprio colore di testata e il
/// proprio menu laterale, come nell'originale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Home,
    Conti,
    Pagamenti,
    Investimenti,
    Fatturazione,
    Rendiconti,
    Altro,
}

#[derive(Clone, Copy)]
pub struct AreaStyle {
    pub banner_top: Color32,
    pub banner_bottom: Color32,
    pub title: Color32,
    pub rail_header: Color32,
    pub rail_header_text: Color32,
    pub pattern: Color32,
}

pub fn area_style(area: Area) -> AreaStyle {
    match area {
        Area::Home => AreaStyle {
            banner_top: Color32::from_rgb(0x57, 0x65, 0x91),
            banner_bottom: Color32::WHITE,
            title: Color32::from_rgb(0x45, 0x53, 0x8F),
            rail_header: Color32::from_rgb(0x12, 0x2A, 0x42),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgba_premultiplied(120, 160, 200, 40),
        },
        // I colori sono quelli della tavolozza web-safe usata da Money nelle
        // testate delle pagine (GIF della guida): verde 336633, blu 003366,
        // teal 336666, blu chiaro 336699.
        Area::Conti => AreaStyle {
            banner_top: Color32::from_rgb(0x84, 0xA5, 0x8A),
            banner_bottom: Color32::from_rgb(0x33, 0x66, 0x33),
            title: Color32::from_rgb(0x1E, 0x3B, 0x22),
            rail_header: Color32::from_rgb(0x33, 0x66, 0x33),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgb(0x66, 0x99, 0x66),
        },
        Area::Pagamenti => AreaStyle {
            banner_top: Color32::from_rgb(0x7C, 0x9A, 0xC4),
            banner_bottom: Color32::from_rgb(0x00, 0x33, 0x66),
            title: Color32::from_rgb(0x10, 0x24, 0x3D),
            rail_header: Color32::from_rgb(0x00, 0x33, 0x66),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgb(0x33, 0x66, 0x99),
        },
        Area::Investimenti => AreaStyle {
            banner_top: Color32::from_rgb(0xC8, 0xA8, 0x70),
            banner_bottom: Color32::from_rgb(0x66, 0x33, 0x00),
            title: Color32::from_rgb(0x3B, 0x2A, 0x12),
            rail_header: Color32::from_rgb(0x66, 0x33, 0x00),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgb(0x99, 0x66, 0x33),
        },
        Area::Fatturazione => AreaStyle {
            banner_top: Color32::from_rgb(0x84, 0xB2, 0xB2),
            banner_bottom: Color32::from_rgb(0x33, 0x66, 0x66),
            title: Color32::from_rgb(0x17, 0x3B, 0x3B),
            rail_header: Color32::from_rgb(0x33, 0x66, 0x66),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgb(0x66, 0x99, 0x99),
        },
        Area::Rendiconti => AreaStyle {
            banner_top: Color32::from_rgb(0xB8, 0x84, 0x9A),
            banner_bottom: Color32::from_rgb(0x66, 0x00, 0x33),
            title: Color32::from_rgb(0x3D, 0x15, 0x24),
            rail_header: Color32::from_rgb(0x66, 0x00, 0x33),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgb(0x99, 0x33, 0x66),
        },
        Area::Altro => AreaStyle {
            banner_top: Color32::from_rgb(0x8A, 0x8A, 0xB0),
            banner_bottom: Color32::from_rgb(0x33, 0x33, 0x66),
            title: Color32::from_rgb(0x1C, 0x1C, 0x3A),
            rail_header: Color32::from_rgb(0x33, 0x33, 0x66),
            rail_header_text: Color32::WHITE,
            pattern: Color32::from_rgb(0x66, 0x66, 0x99),
        },
    }
}

// ---------------------------------------------------------------- palette

// Palette fedele a Microsoft Money 2000 su Windows 98/2000: cromo grigio
// classico, area documento bianca, barra di navigazione nera, titoli blu.
pub const NAVY: Color32 = Color32::from_rgb(0x00, 0x33, 0x66);
pub const NAVY_LIGHT: Color32 = Color32::from_rgb(0x33, 0x66, 0x99);
pub const NAVY_DARK: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
pub const ACCENT: Color32 = Color32::from_rgb(0xC8, 0xA0, 0x00);
pub const CREAM: Color32 = Color32::from_rgb(0xD4, 0xD0, 0xC8);
pub const PANEL: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const BORDER: Color32 = Color32::from_rgb(0x9A, 0x9A, 0x8A);
pub const BORDER_DARK: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
pub const TEXT: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const MUTED: Color32 = Color32::from_rgb(0x4A, 0x4A, 0x4A);
pub const GREEN: Color32 = Color32::from_rgb(0x00, 0x66, 0x00);
pub const RED: Color32 = Color32::from_rgb(0xCC, 0x00, 0x00);
pub const SELECT: Color32 = Color32::from_rgb(0xDC, 0xE6, 0xF2);
pub const ROW_ALT: Color32 = Color32::from_rgb(0xF4, 0xF7, 0xFB);
pub const TITLE_BG: Color32 = Color32::from_rgb(0xD4, 0xD0, 0xC8);
pub const CHROME_LIGHT: Color32 = Color32::from_rgb(0xF0, 0xEE, 0xE4);
pub const CHROME_DARK: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);

// Cromo Windows 98: faccia dei controlli, luci e ombre del 3D, blu di
// selezione e blu dei collegamenti. Sono i valori usati da Money 2000.
pub const WIN_FACE: Color32 = Color32::from_rgb(0xD4, 0xD0, 0xC8);
pub const WIN_LIGHT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const WIN_SHADOW: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
pub const WIN_DARK: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
pub const LINK_BLUE: Color32 = Color32::from_rgb(0x00, 0x00, 0xC0);
pub const SELECT_NAVY: Color32 = Color32::from_rgb(0x00, 0x00, 0x80);

/// Installa font (Microsoft Sans Serif, il più vicino a MS Sans Serif 8pt del
/// 1999; Tahoma di riserva) e lo stile dei controlli classici.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, path) in [
        ("ms_sans", "C:/Windows/Fonts/micross.ttf"),
        ("tahoma", "C:/Windows/Fonts/tahoma.ttf"),
        ("segoe", "C:/Windows/Fonts/segoeui.ttf"),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, name.to_owned());
            break;
        }
    }
    // Famiglia in grassetto per il logo e le intestazioni.
    let bold_family = FontFamily::Name("bold".into());
    for path in [
        "C:/Windows/Fonts/micross.ttf",
        "C:/Windows/Fonts/tahomabd.ttf",
        "C:/Windows/Fonts/segoeuib.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("ui_bold".to_owned(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(bold_family.clone())
                .or_default()
                .push("ui_bold".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = WIN_FACE;
    style.visuals.window_fill = WIN_FACE;
    style.visuals.extreme_bg_color = Color32::WHITE;
    style.visuals.faint_bg_color = Color32::WHITE;
    style.visuals.selection.bg_fill = SELECT_NAVY;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    style.visuals.widgets.noninteractive.bg_fill = WIN_FACE;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, WIN_SHADOW);
    style.visuals.widgets.inactive.bg_fill = WIN_FACE;
    style.visuals.widgets.inactive.weak_bg_fill = WIN_FACE;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, WIN_SHADOW);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.hovered.bg_fill = WIN_FACE;
    style.visuals.widgets.hovered.weak_bg_fill = WIN_FACE;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, WIN_DARK);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.active.bg_fill = WIN_FACE;
    style.visuals.widgets.active.weak_bg_fill = WIN_FACE;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, WIN_DARK);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.window_stroke = Stroke::new(1.0_f32, WIN_DARK);
    // Nessun angolo arrotondato: nel 1999 non esisteva.
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.menu_corner_radius = egui::CornerRadius::ZERO;

    // Barra di scorrimento classica da 16 px, non sottile e flottante.
    style.spacing.scroll.bar_width = 16.0;
    style.spacing.scroll.bar_inner_margin = 0.0;
    style.spacing.scroll.bar_outer_margin = 0.0;
    style.spacing.scroll.floating = false;
    style.spacing.scroll.handle_min_length = 24.0;

    style.spacing.item_spacing = Vec2::new(5.0, 2.0);
    style.spacing.button_padding = Vec2::new(6.0, 1.0);
    style.spacing.interact_size.y = 19.0;
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(11.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(11.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::new(9.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(12.5, FontFamily::Proportional),
    );
    ctx.set_style(style);
}

fn fill_gradient(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    let steps = 24;
    let h = rect.height() / steps as f32;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let color = lerp_color(top, bottom, t);
        let y = rect.top() + i as f32 * h;
        ui.painter().rect_filled(
            Rect::from_min_max(
                egui::pos2(rect.left(), y),
                egui::pos2(rect.right(), y + h + 0.5),
            ),
            0,
            color,
        );
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

/// Disegna un bordo 3D a due pixel, come i controlli di Windows 98:
/// rilievo (fuori) o incavo (dentro).
pub fn bevel(p: &egui::Painter, rect: Rect, raised: bool) {
    let (outer_tl, outer_br, inner_tl, inner_br) = if raised {
        (WIN_LIGHT, WIN_DARK, WIN_FACE, WIN_SHADOW)
    } else {
        (WIN_SHADOW, WIN_LIGHT, WIN_DARK, WIN_FACE)
    };
    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, outer_tl));
    p.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, outer_tl));
    p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, outer_br));
    p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, outer_br));
    let r2 = rect.shrink(1.0);
    p.line_segment([r2.left_top(), r2.right_top()], Stroke::new(1.0_f32, inner_tl));
    p.line_segment([r2.left_top(), r2.left_bottom()], Stroke::new(1.0_f32, inner_tl));
    p.line_segment([r2.right_top(), r2.right_bottom()], Stroke::new(1.0_f32, inner_br));
    p.line_segment([r2.left_bottom(), r2.right_bottom()], Stroke::new(1.0_f32, inner_br));
}

/// Pannello incavato (riga di stato, campi di testo, tabelle).
pub fn sunken_rect(p: &egui::Painter, rect: Rect, fill: Color32) {
    p.rect_filled(rect, 0, fill);
    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, WIN_SHADOW));
    p.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, WIN_SHADOW));
    p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, WIN_LIGHT));
    p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, WIN_LIGHT));
}

/// Separatore verticale della toolbar, con la classica riga 3D.
pub fn toolbar_separator(ui: &mut Ui) {
    ui.add_space(3.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(2.0, 30.0), Sense::hover());
    ui.painter()
        .line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, WIN_SHADOW));
    ui.painter()
        .line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, WIN_LIGHT));
    ui.add_space(3.0);
}

/// Linguetta classica: inattiva a rilievo, attiva bianca e unita al pannello.
pub fn tab_button(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(11.0),
        TEXT,
    );
    let size = Vec2::new(galley.size().x + 20.0, 21.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, 0, if selected { WIN_LIGHT } else { WIN_FACE });
    if selected {
        p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, WIN_LIGHT));
        p.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, WIN_LIGHT));
        p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, WIN_SHADOW));
    } else {
        bevel(p, rect, true);
    }
    p.text(
        rect.center() + if response.is_pointer_button_down_on() { Vec2::new(1.0, 1.0) } else { Vec2::ZERO },
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.0),
        TEXT,
    );
    response
}

/// Banda grigia dietro l'intestazione di una tabella, con le righe 3D.
pub fn table_header_band(ui: &mut Ui, height: f32) {
    let rect = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), height));
    let p = ui.painter();
    p.rect_filled(rect, 0, WIN_FACE);
    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, WIN_LIGHT));
    p.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, WIN_SHADOW),
    );
}

/// Pulsante classico a rilievo, con l'etichetta centrata.
pub fn bevel_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    let height = 21.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let pressed = response.is_pointer_button_down_on();
    let p = ui.painter();
    p.rect_filled(rect, 0, WIN_FACE);
    bevel(p, rect, !pressed);
    if response.hovered() && !pressed {
        p.rect_stroke(rect.shrink(2.0), 0, Stroke::new(1.0_f32, WIN_SHADOW), StrokeKind::Inside);
    }
    p.text(
        rect.center() + if pressed { Vec2::new(1.0, 1.0) } else { Vec2::ZERO },
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.0),
        TEXT,
    );
    response
}

/// Pulsante della toolbar con icona grande e etichetta, a rilievo.
pub fn toolbar_button(ui: &mut Ui, glyph: &str, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(58.0, 38.0), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let p = ui.painter();
    if hovered || pressed {
        p.rect_filled(rect.shrink(1.0), 0, WIN_FACE);
        bevel(p, rect.shrink(1.0), !pressed);
    }
    draw_tool_icon(p, rect.center_top() + Vec2::new(0.0, 12.0), glyph);
    p.text(
        rect.center_bottom() - Vec2::new(0.0, 6.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(10.0),
        TEXT,
    );
    response
}

/// Icone della toolbar disegnate a mano: i glifi Unicode non sono presenti
/// nei font di sistema usati da Money e verrebbero mostrati come quadrati.
fn draw_tool_icon(p: &egui::Painter, c: egui::Pos2, kind: &str) {
    let line = Stroke::new(1.0_f32, Color32::from_rgb(0x33, 0x33, 0x33));
    match kind {
        "new" => {
            let page = Rect::from_center_size(c, Vec2::new(13.0, 16.0));
            p.rect_filled(page, 0, Color32::WHITE);
            p.rect_stroke(page, 0, line, StrokeKind::Inside);
            for i in 0..3 {
                let y = page.top() + 6.0 + i as f32 * 3.0;
                p.line_segment(
                    [egui::pos2(page.left() + 2.5, y), egui::pos2(page.right() - 3.5, y)],
                    Stroke::new(1.0_f32, Color32::from_rgb(0x33, 0x66, 0x99)),
                );
            }
            p.line_segment(
                [
                    egui::pos2(page.right() - 4.5, page.top()),
                    egui::pos2(page.right(), page.top() + 4.5),
                ],
                line,
            );
        }
        "open" => {
            let folder = Rect::from_center_size(c + Vec2::new(0.0, 1.5), Vec2::new(17.0, 11.0));
            p.rect_filled(folder, 1, Color32::from_rgb(0xF0, 0xD0, 0x60));
            p.rect_stroke(folder, 1, line, StrokeKind::Inside);
            let tab = Rect::from_min_size(
                egui::pos2(folder.left(), folder.top() - 3.0),
                Vec2::new(7.0, 4.0),
            );
            p.rect_filled(tab, 1, Color32::from_rgb(0xF0, 0xD0, 0x60));
            p.rect_stroke(tab, 1, line, StrokeKind::Inside);
        }
        "save" => {
            let body = Rect::from_center_size(c, Vec2::new(15.0, 15.0));
            p.rect_filled(body, 0, Color32::from_rgb(0x33, 0x66, 0xAA));
            p.rect_stroke(body, 0, line, StrokeKind::Inside);
            let label = Rect::from_min_size(
                egui::pos2(body.left() + 2.0, body.top() + 1.5),
                Vec2::new(body.width() - 4.0, 6.0),
            );
            p.rect_filled(label, 0, Color32::WHITE);
            let slot = Rect::from_min_size(
                egui::pos2(body.left() + 3.0, body.bottom() - 5.0),
                Vec2::new(body.width() - 6.0, 4.0),
            );
            p.rect_filled(slot, 0, Color32::from_rgb(0xC8, 0xD4, 0xE8));
        }
        "print" => {
            let body = Rect::from_center_size(c + Vec2::new(0.0, 2.0), Vec2::new(16.0, 9.0));
            p.rect_filled(body, 0, Color32::from_rgb(0xB8, 0xB8, 0xB0));
            p.rect_stroke(body, 0, line, StrokeKind::Inside);
            let paper = Rect::from_min_size(
                egui::pos2(c.x - 5.0, c.y - 7.0),
                Vec2::new(10.0, 8.0),
            );
            p.rect_filled(paper, 0, Color32::WHITE);
            p.rect_stroke(paper, 0, line, StrokeKind::Inside);
            p.rect_filled(
                Rect::from_min_size(egui::pos2(c.x - 4.0, body.bottom() - 1.0), Vec2::new(8.0, 4.0)),
                0,
                Color32::WHITE,
            );
        }
        _ => {
            p.text(c, Align2::CENTER_CENTER, kind, FontId::proportional(17.0), NAVY);
        }
    }
}

/// Voce del pannello di navigazione sinistro.
pub fn nav_item(ui: &mut Ui, _glyph: &str, label: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 23.0), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 0, Color32::from_rgb(0x00, 0x00, 0x00));
        p.rect_filled(
            Rect::from_min_max(rect.left_top(), egui::pos2(rect.left() + 3.0, rect.bottom())),
            0,
            ACCENT,
        );
    } else if response.hovered() {
        p.rect_filled(rect, 0, Color32::from_rgba_premultiplied(255, 255, 255, 34));
    }
    let color = Color32::from_rgb(0xF2, 0xF2, 0xF2);
    p.text(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        color,
    );
    if response.hovered() {
        let galley = p.layout_no_wrap(label.to_owned(), FontId::proportional(11.5), color);
        p.line_segment(
            [
                egui::pos2(rect.left() + 14.0, rect.center().y + 8.0),
                egui::pos2(rect.left() + 14.0 + galley.size().x, rect.center().y + 8.0),
            ],
            Stroke::new(1.0_f32, color),
        );
    }
    response
}

/// Intestazione di sezione del pannello di navigazione.
pub fn nav_header(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new(text.to_uppercase())
                .size(9.5)
                .color(Color32::from_rgb(0xB4, 0xB4, 0xB4)),
        );
    });
    ui.add_space(2.0);
}

/// Sfondo sfumato del pannello di navigazione.
pub fn nav_background(ui: &mut Ui, rect: Rect) {
    fill_gradient(ui, rect, Color32::from_rgb(0x4A, 0x4A, 0x4A), Color32::from_rgb(0x1A, 0x1A, 0x1A));
}

/// Trama delle testate di Money 2000: archi concentrici finissimi che si
/// sovrappongono, al posto delle sfumature moderne. Riprodotta a mano perché
/// le immagini originali sono GIF indicizzate nelle pagine della guida.
fn money_pattern(p: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0_f32, color);
    // Due famiglie di archi concentrici, come la trama delle testate Money.
    let c1 = egui::pos2(rect.left() + 20.0, rect.bottom() + 34.0);
    for i in 0..20 {
        p.circle_stroke(c1, 28.0 + i as f32 * 23.0, stroke);
    }
    let c2 = egui::pos2(rect.left() + rect.width() * 0.62, rect.bottom() + 52.0);
    for i in 0..14 {
        p.circle_stroke(c2, 30.0 + i as f32 * 21.0, stroke);
    }
}

/// Testata di pagina con il colore dell'area, come nell'originale: tinta
/// unita con trama di archi e titolo chiaro. La Panoramica mantiene il
/// fondo bianco con titolo blu.
pub fn page_header(
    ui: &mut Ui,
    area: Area,
    title: &str,
    subtitle: &str,
    actions: impl FnOnce(&mut Ui),
) {
    let style = area_style(area);
    let height = if area == Area::Home { 46.0 } else { 42.0 };
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    // Il painter va ritagliato sulla testata: gli archi hanno raggi grandi e
    // senza clip finirebbero sopra tutto il documento.
    let p = ui.painter().with_clip_rect(rect);
    // Gradiente orizzontale bianco -> colore dell'area, come le testate
    // originali (campionato: #FFFEF9 a sinistra, #84A58A per i Conti).
    let steps = (rect.width().max(1.0)) as usize;
    for i in 0..steps {
        let t = (i as f32 / steps as f32 * 0.94).clamp(0.0, 1.0);
        let color = lerp_color(Color32::WHITE, style.banner_top, t);
        p.line_segment(
            [
                egui::pos2(rect.left() + i as f32, rect.top()),
                egui::pos2(rect.left() + i as f32, rect.bottom()),
            ],
            Stroke::new(1.0_f32, color),
        );
    }
    // Trama bianca solo nella metà destra, come nell'originale.
    let art = Rect::from_min_max(
        egui::pos2(rect.left() + rect.width() * 0.42, rect.top()),
        rect.max,
    );
    let art_painter = p.with_clip_rect(art);
    money_pattern(
        &art_painter,
        art,
        Color32::from_rgba_premultiplied(255, 255, 255, 45),
    );
    p.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, Color32::WHITE),
    );
    p.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, Color32::from_rgb(0x50, 0x50, 0x48)),
    );

    p.text(
        egui::pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::new(17.0, FontFamily::Name("bold".into())),
        style.title,
    );

    ui.scope_builder(
        egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(8.0, 4.0))),
        |ui| {
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                actions(ui);
            });
        },
    );

    if !subtitle.is_empty() {
        ui.add_space(5.0);
        ui.label(RichText::new(subtitle).size(10.5).color(TEXT));
    }
    ui.add_space(9.0);
}

/// Intestazione colorata del menu laterale dell'area.
pub fn area_rail_header(ui: &mut Ui, area: Area, label: &str) {
    if area == Area::Home {
        return;
    }
    let style = area_style(area);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 0, style.rail_header);
    p.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(rect.left() + 8.0, rect.center().y - 3.0),
            egui::pos2(rect.left() + 14.0, rect.center().y - 3.0),
            egui::pos2(rect.left() + 11.0, rect.center().y + 2.0),
        ],
        style.rail_header_text,
        Stroke::NONE,
    ));
    p.text(
        egui::pos2(rect.left() + 19.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(10.5, FontFamily::Name("bold".into())),
        style.rail_header_text,
    );
}

/// Voce di menu del rail chiaro delle aree: collegamento blu sottolineato,
/// come le attività di Money. La voce corrente è nera e in grassetto.
pub fn rail_link(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 0, Color32::from_rgb(0x4A, 0x4A, 0x4A));
    } else if response.hovered() {
        p.rect_filled(rect, 0, Color32::from_rgb(0x44, 0x44, 0x44));
    }
    let font = if selected {
        FontId::new(11.0, FontFamily::Name("bold".into()))
    } else {
        FontId::proportional(11.0)
    };
    // Sul pannello nero dell'originale i collegamenti sono bianchi.
    let color = Color32::from_rgb(0xF2, 0xF2, 0xF2);
    let pos = egui::pos2(rect.left() + 12.0, rect.center().y);
    p.text(pos, Align2::LEFT_CENTER, label, font.clone(), color);
    if response.hovered() {
        let galley = p.layout_no_wrap(label.to_owned(), font, color);
        p.line_segment(
            [
                egui::pos2(pos.x, pos.y + 7.0),
                egui::pos2(pos.x + galley.size().x, pos.y + 7.0),
            ],
            Stroke::new(1.0_f32, color),
        );
    }
    response
}

/// Segmento incavato della barra di stato, con testo a sinistra.
pub fn status_panel(ui: &mut Ui, text: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    sunken_rect(ui.painter(), rect, WIN_FACE);
    ui.painter().text(
        egui::pos2(rect.left() + 5.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(10.5),
        TEXT,
    );
}

/// Fascia di navigazione in alto (Indietro / Avanti / Principale): faccia
/// grigia dei controlli, con riga di stacco in basso.
pub fn top_nav_background(ui: &Ui, rect: Rect) {
    let p = ui.painter();
    // Grigio scuro della fascia toolbar/linguette dell'originale (#5B5B5B).
    p.rect_filled(rect, 0, Color32::from_rgb(0x5B, 0x5B, 0x5B));
    p.line_segment(
        [egui::pos2(rect.left(), rect.top()), egui::pos2(rect.right(), rect.top())],
        Stroke::new(1.0_f32, Color32::from_rgb(0x7A, 0x7A, 0x7A)),
    );
    p.line_segment(
        [egui::pos2(rect.left(), rect.bottom() - 1.0), egui::pos2(rect.right(), rect.bottom() - 1.0)],
        Stroke::new(1.0_f32, Color32::from_rgb(0x16, 0x16, 0x16)),
    );
}

/// Pulsante della fascia di navigazione: icona disegnata e etichetta.
pub fn nav_bar_button(ui: &mut Ui, kind: &str, label: &str, enabled: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(50.0, 30.0), Sense::click());
    let hovered = response.hovered() && enabled;
    let pressed = response.is_pointer_button_down_on() && enabled;
    let p = ui.painter();
    if hovered || pressed {
        p.rect_filled(rect.shrink(1.0), 0, Color32::from_rgb(0x6E, 0x6E, 0x6E));
        bevel(p, rect.shrink(1.0), !pressed);
    }
    let color = if enabled {
        Color32::from_rgb(0xF2, 0xF2, 0xF2)
    } else {
        Color32::from_rgb(0x9A, 0x9A, 0x9A)
    };
    let c = egui::pos2(rect.center().x, rect.top() + 10.0);
    let arrow = if enabled {
        Color32::from_rgb(0xE8, 0xE8, 0xE8)
    } else {
        Color32::from_rgb(0x8A, 0x8A, 0x8A)
    };
    let outline = Stroke::new(1.0_f32, WIN_DARK);
    match kind {
        "back" => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - 7.0, c.y),
                    egui::pos2(c.x + 6.0, c.y - 8.0),
                    egui::pos2(c.x + 6.0, c.y + 8.0),
                ],
                arrow,
                outline,
            ));
            p.line_segment(
                [egui::pos2(c.x - 7.0, c.y - 8.0), egui::pos2(c.x - 7.0, c.y + 8.0)],
                Stroke::new(2.0_f32, arrow),
            );
        }
        "forward" => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x + 7.0, c.y),
                    egui::pos2(c.x - 6.0, c.y - 8.0),
                    egui::pos2(c.x - 6.0, c.y + 8.0),
                ],
                arrow,
                outline,
            ));
            p.line_segment(
                [egui::pos2(c.x + 7.0, c.y - 8.0), egui::pos2(c.x + 7.0, c.y + 8.0)],
                Stroke::new(2.0_f32, arrow),
            );
        }
        "new" | "print" => {
            draw_tool_icon(p, c + Vec2::new(0.0, 1.0), kind);
        }
        _ => {
            // Casa stilizzata: tetto, corpo e porta.
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - 10.0, c.y - 1.0),
                    egui::pos2(c.x, c.y - 10.0),
                    egui::pos2(c.x + 10.0, c.y - 1.0),
                ],
                Color32::from_rgb(0x00, 0x66, 0x33),
                outline,
            ));
            let body = Rect::from_min_max(
                egui::pos2(c.x - 7.0, c.y - 1.0),
                egui::pos2(c.x + 7.0, c.y + 8.0),
            );
            p.rect_filled(body, 0, Color32::from_rgb(0xF0, 0xF0, 0xD8));
            p.rect_stroke(body, 0, outline, StrokeKind::Inside);
            p.rect_filled(
                Rect::from_min_max(
                    egui::pos2(c.x - 2.0, c.y + 3.0),
                    egui::pos2(c.x + 2.0, c.y + 8.0),
                ),
                0,
                Color32::from_rgb(0x66, 0x33, 0x00),
            );
        }
    }
    p.text(
        egui::pos2(rect.center().x, rect.bottom() - 5.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(8.5),
        color,
    );
    response
}

pub fn separator(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    let p = ui.painter();
    p.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, BORDER),
    );
    p.line_segment(
        [rect.left_top() + Vec2::new(0.0, 1.0), rect.right_top() + Vec2::new(0.0, 1.0)],
        Stroke::new(1.0_f32, Color32::from_rgb(0xFF, 0xFF, 0xFF)),
    );
}

/// Riquadro bianco con bordo, in stile pannello Money.
pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// Riquadro riepilogativo con etichetta, valore grande e nota.
pub fn stat_card(ui: &mut Ui, label: &str, value: &str, note: &str, color: Color32) {
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            let width = ui.available_width().max(120.0);
            ui.set_width(width);
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.add(egui::Label::new(RichText::new(label).size(10.5).color(MUTED)).truncate());
                ui.add_space(1.0);
                ui.add(egui::Label::new(RichText::new(value).size(18.0).strong().color(color)).truncate());
                if !note.is_empty() {
                    ui.add(egui::Label::new(RichText::new(note).size(9.5).color(MUTED)).truncate());
                }
            });
        });
}

/// Barra di avanzamento orizzontale.
pub fn progress_bar(ui: &mut Ui, pct: f32, color: Color32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 12.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2, Color32::from_rgb(0xE6, 0xE2, 0xD4));
    p.rect_stroke(rect, 2, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let w = (rect.width() - 2.0) * (pct / 100.0).clamp(0.0, 1.0);
    if w > 0.0 {
        p.rect_filled(
            Rect::from_min_size(rect.min + Vec2::new(1.0, 1.0), Vec2::new(w, rect.height() - 2.0)),
            1,
            color,
        );
    }
}

/// Pastiglia colorata per tipi e stati.
pub fn badge(ui: &mut Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(10.0),
        Color32::WHITE,
    );
    let size = galley.size() + Vec2::new(10.0, 3.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 1, color);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        Color32::WHITE,
    );
}

/// Piccolo grafico a barre orizzontali con etichette.
pub fn bar_row(ui: &mut Ui, label: &str, value: f64, max: f64, text: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.add_sized([190.0, 18.0], egui::Label::new(RichText::new(label).size(11.5)));
        let pct = if max > 0.0 { (value / max * 100.0) as f32 } else { 0.0 };
        progress_bar(ui, pct, color, (ui.available_width() - 120.0).max(60.0));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(text).size(11.5).color(TEXT));
        });
    });
}

/// Grafico a linee semplice su un rettangolo.
pub fn line_chart(ui: &mut Ui, values: &[f64], height: f32, color: Color32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 0, Color32::from_rgb(0xFB, 0xFC, 0xFE));
    p.rect_stroke(rect, 0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    if values.len() < 2 {
        return;
    }
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = (max - min).max(1.0);
    let pts: Vec<egui::Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + 8.0 + (rect.width() - 16.0) * i as f32 / (values.len() - 1) as f32;
            let y = rect.bottom() - 8.0 - ((v - min) / span) as f32 * (rect.height() - 16.0);
            egui::pos2(x, y)
        })
        .collect();
    for pair in pts.windows(2) {
        p.line_segment([pair[0], pair[1]], Stroke::new(1.0_f32, color));
    }
    for pt in &pts {
        p.circle_filled(*pt, 2.0, color);
    }
}

/// Grafico a torta con legenda: `slices` è (etichetta, valore, colore).
/// Le fette sono proporzionali alla somma dei valori; la legenda mostra la
/// percentuale, come nei grafici di ripartizione dell'originale.
pub fn pie_chart(ui: &mut Ui, slices: &[(String, f64, Color32)], height: f32) {
    let total: f64 = slices.iter().map(|s| s.1.max(0.0)).sum();
    ui.horizontal(|ui| {
        let diameter = height;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
        let p = ui.painter();
        let center = rect.center();
        let radius = diameter * 0.46;
        if total <= 0.0 || slices.is_empty() {
            p.circle_stroke(center, radius, Stroke::new(1.0_f32, BORDER));
            return;
        }
        let mut start = -std::f64::consts::FRAC_PI_2;
        let steps = 48;
        for (_, value, color) in slices {
            let sweep = value.max(0.0) / total * std::f64::consts::TAU;
            let segments = ((sweep / std::f64::consts::TAU) * steps as f64).ceil().max(1.0) as usize;
            let mut points = vec![center];
            for i in 0..=segments {
                let angle = start + sweep * i as f64 / segments as f64;
                points.push(egui::pos2(
                    center.x + radius * angle.cos() as f32,
                    center.y + radius * angle.sin() as f32,
                ));
            }
            p.add(egui::Shape::convex_polygon(points, *color, Stroke::new(0.8_f32, Color32::WHITE)));
            start += sweep;
        }
        ui.add_space(10.0);
        ui.vertical(|ui| {
            for (label, value, color) in slices {
                let pct = value.max(0.0) / total * 100.0;
                ui.horizontal(|ui| {
                    let (swatch, _) = ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                    ui.painter().rect_filled(swatch, 0, *color);
                    ui.allocate_ui_with_layout(
                        Vec2::new(190.0, 16.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(label).size(11.0).color(TEXT))
                                    .truncate(),
                            );
                        },
                    );
                    ui.label(
                        RichText::new(format!("{:.1}%", pct).replace('.', ","))
                            .size(11.0)
                            .color(MUTED),
                    );
                });
            }
        });
    });
}

/// Icona "M$" disegnata (logo dell'applicazione, nessuna risorsa Microsoft).
pub fn app_icon(ui: &mut Ui, center: egui::Pos2, radius: f32) {
    let p = ui.painter();
    p.circle_filled(center, radius, NAVY);
    p.circle_stroke(center, radius, Stroke::new(1.0_f32, ACCENT));
    p.text(
        center,
        Align2::CENTER_CENTER,
        "$",
        FontId::proportional(radius * 1.25),
        ACCENT,
    );
}

/// Testo di importo colorato (verde entrata, rosso uscita).
pub fn amount_text(ui: &mut Ui, text: &str, positive: bool) {
    ui.label(
        RichText::new(text)
            .size(12.0)
            .color(if positive { GREEN } else { RED }),
    );
}
