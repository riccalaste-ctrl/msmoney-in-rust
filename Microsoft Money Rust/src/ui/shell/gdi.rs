//! gdi — il livello sotto `paint`: superfici, font e primitive GDI.
//!
//! Una pagina disegna con `Canvas` (in `paint`); la cornice e le pagine usano
//! questi verbi quando devono scrivere direttamente su un HDC. Le tele fuori
//! schermo (`Back`) stanno qui perché sono superfici di disegno, non stato
//! della finestra.

use std::ffi::c_void;
use std::cell::{Cell, RefCell};

use super::*;

/// Un testo dipinto durante l'audit. Serve a distinguere un'etichetta
/// decorativa da un controllo che l'utente vede come cliccabile.
#[derive(Clone)]
pub(super) struct PaintedText {
    pub(super) label: String,
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) right: i32,
    pub(super) bottom: i32,
    pub(super) style: Style,
    pub(super) color: u32,
}

thread_local! {
    static CAPTURE_PAINTED: Cell<bool> = Cell::new(false);
    static PAINTED: RefCell<Vec<PaintedText>> = RefCell::new(Vec::new());
}

pub(super) fn begin_painted() {
    PAINTED.with(|painted| painted.borrow_mut().clear());
    CAPTURE_PAINTED.with(|capture| capture.set(true));
}

pub(super) fn end_painted() {
    CAPTURE_PAINTED.with(|capture| capture.set(false));
}

pub(super) fn take_painted() -> Vec<PaintedText> {
    PAINTED.with(|painted| std::mem::take(&mut *painted.borrow_mut()))
}

fn record_painted(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str, style: Style, color: u32) {
    if !CAPTURE_PAINTED.with(|capture| capture.get()) {
        return;
    }
    let width = measure(hdc, f, style, s);
    PAINTED.with(|painted| {
        painted.borrow_mut().push(PaintedText {
            label: s.to_string(),
            left: x,
            top: y,
            right: x + width,
            bottom: y + 12,
            style,
            color,
        });
    });
}

/// Il testo in GDI parte dal bordo superiore della cella, non dall'inchiostro:
/// 3 px sotto il top della cella è dove comincia il disegno dei caratteri.
/// Distanza fra il bordo superiore della cella di `TextOutW` e il primo pixel
/// di inchiostro. Non è la stessa per tutte le misure: misurata sulle catture
/// dell'originale, Tahoma 11 ha l'inchiostro 2 px sotto la cella e Tahoma 20
/// grassetto 3 px. Prima era 4 per tutte e il testo cadeva 2 px troppo in alto.
pub(super) fn ink_offset(style: Style) -> i32 {
    match style {
        Style::Body | Style::Bold | Style::Small | Style::Toolbar | Style::ToolbarDim => 2,
        Style::Title | Style::Number => 3,
        Style::Summary | Style::SummaryBold => 4,
    }
}

/// Copia un'immagine BGRA a 32 bit sull'HDC.
pub(super) fn blit(hdc: Hdc, x: i32, y: i32, size: (i32, i32), pixels: &[u8]) {
    let (w, h) = size;
    if pixels.len() < (w * h * 4) as usize {
        return;
    }
    unsafe {
        let info = BitmapInfo {
            header: BitmapInfoHeader {
                size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                width: w,
                height: -h,
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                x_pels: 0,
                y_pels: 0,
                clr_used: 0,
                clr_important: 0,
            },
            colors: [0; 3],
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(hdc, &info, 0, &mut bits, 0, 0);
        if dib == 0 || bits.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, (w * h * 4) as usize);
        let mem = CreateCompatibleDC(hdc);
        let old = SelectObject(mem, dib);
        BitBlt(hdc, x, y, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteDC(mem);
        DeleteObject(dib);
    }
}

/// Copia un'immagine BGRA il cui fondo è il colore sentinella (255,0,255):
/// ogni pixel sentinella prende il colore di `bg`. Serve alle icone di riga,
/// ritagliate dalla cattura sul fondo crema ma dipinte anche sulla riga scelta,
/// che è gialla.
/// Copia solo i pixel che non sono il colore sentinella: il fondo resta quello
/// che c'è sotto. Serve ai glifi puri, senza antialiasing, come la freccia dei
/// sottomenu, che cade su barre laterali di colori diversi.
pub(super) fn blit_masked(hdc: Hdc, x: i32, y: i32, size: (i32, i32), pixels: &[u8]) {
    let (w, h) = size;
    if pixels.len() < (w * h * 4) as usize {
        return;
    }
    let mut buf = pixels.to_vec();
    for row in 0..h {
        for col in 0..w {
            let i = ((row * w + col) * 4) as usize;
            if buf[i] == 0xFF && buf[i + 1] == 0x00 && buf[i + 2] == 0xFF {
                // `GetPixel` restituisce un COLORREF in ordine 0x00BBGGRR, mentre
                // i byte dell'asset sono B, G, R, A: il blu sta alto nel
                // COLORREF e basso nel buffer. Scambiarli dipinge il fondo
                // sentinella con rosso e blu invertiti (si vedeva sulla fascia
                // dorata della riga del conto, dove il fondo non è grigio).
                let under = unsafe { GetPixel(hdc, x + col, y + row) };
                buf[i] = ((under >> 16) & 0xFF) as u8;
                buf[i + 1] = ((under >> 8) & 0xFF) as u8;
                buf[i + 2] = (under & 0xFF) as u8;
            }
        }
    }
    blit(hdc, x, y, size, &buf);
}

pub(super) fn blit_keyed(hdc: Hdc, x: i32, y: i32, size: (i32, i32), pixels: &[u8], bg: u32) {
    let (w, h) = size;
    if pixels.len() < (w * h * 4) as usize {
        return;
    }
    let mut buf = pixels.to_vec();
    let r = (bg & 0xFF) as u8;
    let g = ((bg >> 8) & 0xFF) as u8;
    let b = ((bg >> 16) & 0xFF) as u8;
    for px in buf.chunks_exact_mut(4) {
        if px[0] == 0xFF && px[1] == 0x00 && px[2] == 0xFF {
            px[0] = b;
            px[1] = g;
            px[2] = r;
        }
    }
    blit(hdc, x, y, size, &buf);
}

/// Tela fuori schermo: si disegna qui e si copia alla finestra con una sola
/// `BitBlt`, come fa l'originale. Non è una preferenza di stile: GDI applica la
/// correzione di gamma del ClearType solo quando scrive su una superficie dello
/// schermo, quindi lo stesso testo esce di una unità per canale diverso sulle
/// due superfici. Quale delle due serva lo dice la cattura dell'originale, e
/// non è la stessa per tutte le parti del guscio: la colonna laterale delle
/// aree diverse dai Rendiconti vuole la tela (con il DC della finestra sono
/// 9.463 pixel diversi sui soli Pagamenti), la colonna dei Rendiconti — un
/// elenco vero, disegnato dal controllo della finestra — vuole il DC (4.142
/// pixel con la tela, compresa la cella di fondo a 55 invece di 54), e il
/// corpo del portafoglio e dei rendiconti aperti vuole la tela (vedi `paint`).
pub(super) struct Back {
    pub(super) dc: Hdc,
    pub(super) bitmap: isize,
    /// Pixel BGRA della superficie: l'audit li salva su BMP per le catture
    /// delle pagine, senza aprire una finestra.
    pub(super) bits: *mut c_void,
    pub(super) size: (i32, i32),
}

impl Back {
    pub(super) fn new(target: Hdc, size: (i32, i32)) -> Option<Back> {
        if size.0 <= 0 || size.1 <= 0 {
            return None;
        }
        unsafe {
            let info = BitmapInfo {
                header: BitmapInfoHeader {
                    size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    width: size.0,
                    height: -size.1,
                    planes: 1,
                    bit_count: 32,
                    compression: 0,
                    size_image: 0,
                    x_pels: 0,
                    y_pels: 0,
                    clr_used: 0,
                    clr_important: 0,
                },
                colors: [0; 3],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(target, &info, 0, &mut bits, 0, 0);
            if bitmap == 0 || bits.is_null() {
                return None;
            }
            let dc = CreateCompatibleDC(target);
            if dc == 0 {
                DeleteObject(bitmap);
                return None;
            }
            SelectObject(dc, bitmap);
            Some(Back { dc, bitmap, bits, size })
        }
    }
}

impl Drop for Back {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}

/// Cerchio pieno con bordo: serve al pallino dei radio originali, che non è
/// una casella quadrata. Usa le stesse primitive GDI del resto del guscio.
pub(super) fn circle(hdc: Hdc, rect: Rect, fill_color: u32, border_color: u32) {
    unsafe {
        let brush = CreateSolidBrush(fill_color);
        let pen = CreatePen(0, 1, border_color);
        let old_brush = SelectObject(hdc, brush);
        let old_pen = SelectObject(hdc, pen);
        Ellipse(hdc, rect.left, rect.top, rect.right, rect.bottom);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        DeleteObject(brush);
        DeleteObject(pen);
    }
}

pub(super) fn fill(hdc: Hdc, rect: Rect, color: u32) {
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return;
    }
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &rect, brush);
        DeleteObject(brush);
    }
}

pub(super) fn hline(hdc: Hdc, x0: i32, x1: i32, y: i32, color: u32) {
    fill(hdc, Rect { left: x0, top: y, right: x1, bottom: y + 1 }, color);
}

pub(super) fn vline(hdc: Hdc, x: i32, y0: i32, y1: i32, color: u32) {
    fill(hdc, Rect { left: x, top: y0, right: x + 1, bottom: y1 }, color);
}

pub(super) fn blend(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |shift: u32| {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        ((ca * (1.0 - t) + cb * t).round() as u32) & 0xFF
    };
    (mix(0) | (mix(8) << 8) | (mix(16) << 16)) & 0x00FF_FFFF
}

#[derive(Clone, Copy)]
pub(super) struct Fonts {
    regular: Hfont,
    bold: Hfont,
    title: Hfont,
    number: Hfont,
    small: Hfont,
    toolbar: Hfont,
    toolbar_dim: Hfont,
    summary: Hfont,
    summary_bold: Hfont,
}

pub(super) fn make_font(px: i32, weight: i32) -> Hfont {
    make_face(px, weight, "Tahoma")
}

fn make_face(px: i32, weight: i32, face: &str) -> Hfont {
    make_face_quality(px, weight, face, 5)
}

fn make_face_quality(px: i32, weight: i32, face: &str, quality: u32) -> Hfont {
    unsafe {
        let face = wide(face);
        CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            quality,
            0,
            face.as_ptr(),
        )
    }
}

impl Fonts {
    pub(super) fn new() -> Self {
        Fonts {
            regular: make_font(11, 400),
            bold: make_font(11, 700),
            title: make_font(24, 400),
            number: make_font(19, 400),
            small: make_font(9, 400),
            // Le etichette Indietro/Avanti/Principale sono Tahoma 11 come le
            // pagine, in ClearType anche da spente: la voce non disponibile
            // conserva la frangia colorata, cambia solo il grigio.
            toolbar: make_face_quality(11, 400, "Tahoma", 5),
            toolbar_dim: make_face_quality(11, 400, "Tahoma", 4),
            // Il riepilogo dei rendiconti Imposte: l'originale lo rende in una
            // finestra HTML con un carattere alto 37 px d'inchiostro, cioe' la
            // cella Tahoma di 41 px.
            summary: make_font(41, 400),
            summary_bold: make_font(41, 700),
        }
    }

    pub(super) fn delete(&self) {
        unsafe {
            DeleteObject(self.regular);
            DeleteObject(self.bold);
            DeleteObject(self.title);
            DeleteObject(self.number);
            DeleteObject(self.small);
            DeleteObject(self.toolbar);
            DeleteObject(self.toolbar_dim);
            DeleteObject(self.summary);
            DeleteObject(self.summary_bold);
        }
    }

    pub(super) fn pick(&self, style: Style) -> Hfont {
        match style {
            Style::Body => self.regular,
            Style::Bold => self.bold,
            Style::Title => self.title,
            Style::Number => self.number,
            Style::Small => self.small,
            Style::Toolbar => self.toolbar,
            Style::ToolbarDim => self.toolbar_dim,
            Style::Summary => self.summary,
            Style::SummaryBold => self.summary_bold,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    Body,
    Bold,
    Title,
    Number,
    Small,
    Toolbar,
    /// Etichetta spenta: GrayString quality 4, resa della sola Home.
    ToolbarDim,
    /// Tahoma 41: il riepilogo dei rendiconti Imposte.
    Summary,
    SummaryBold,
}

pub(super) fn prepare(hdc: Hdc, f: Fonts, style: Style, color: u32) -> Hfont {
    unsafe {
        let old = SelectObject(hdc, f.pick(style));
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, color);
        old
    }
}

/// Testo a sinistra, con `y` inteso come primo pixel di inchiostro.
pub(super) fn text(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str, style: Style, color: u32) {
    if s.is_empty() {
        return;
    }
    record_painted(hdc, f, x, y, s, style, color);
    unsafe {
        let old = prepare(hdc, f, style, color);
        let t: Vec<u16> = s.encode_utf16().collect();
        TextOutW(hdc, x, y - ink_offset(style), t.as_ptr(), t.len() as i32);
        SelectObject(hdc, old);
    }
}

/// Colore di un'etichetta spenta della barra dei comandi: sulla cattura il
/// pixel pieno è (128,128,128), non un grigio chiaro.
pub(super) const DISABLED_TEXT: u32 = 0x0080_8080;

/// Etichetta spenta: grigio pieno in ClearType, come l'originale.
///
/// `GrayString` (la retinatura classica di Windows) lasciava passare il nero
/// del testo: sulla cattura l'etichetta è un glifo intero a basso contrasto,
/// non pochi pixel neri alternati, e le frange hanno la sbavatura di colore
/// del ClearType.
pub(super) fn text_disabled(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str) {
    text(hdc, f, x, y, s, Style::Toolbar, DISABLED_TEXT);
}

/// Variante usata solo dalla toolbar della Home: la cattura certificata
/// conserva la vecchia retinatura `GrayString`/quality 4. Sulle altre pagine
/// la stessa reversione peggiora la parità (Conti +205 px, Registro +209 px),
/// quindi non è globale.
pub(super) fn text_disabled_dim(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str, style: Style) {
    if s.is_empty() {
        return;
    }
    record_painted(hdc, f, x, y, s, style, 0x00C0_C0C0);
    unsafe {
        let old = SelectObject(hdc, f.pick(style));
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, 0x00C0_C0C0);
        let t: Vec<u16> = s.encode_utf16().collect();
        GrayStringW(
            hdc,
            0,
            0,
            t.as_ptr() as isize,
            t.len() as i32,
            x,
            y - ink_offset(style),
            0,
            0,
        );
        SelectObject(hdc, old);
    }
}

/// Come `text`, ma il disegno è ritagliato a partire da `x`: ClearType lascia
/// una colonna di frangia a `x-1` che l'originale non ha sulle linguette, dove
/// il controllo taglia il testo al proprio bordo sinistro.
pub(super) fn text_clipped(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str, style: Style, color: u32) {
    if s.is_empty() {
        return;
    }
    unsafe {
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, x, 0, 4096, 4096);
        text(hdc, f, x, y, s, style, color);
        RestoreDC(hdc, saved);
    }
}

pub(super) fn measure(hdc: Hdc, f: Fonts, style: Style, s: &str) -> i32 {
    unsafe {
        let old = SelectObject(hdc, f.pick(style));
        let t: Vec<u16> = s.encode_utf16().collect();
        let mut size = Size { cx: 0, cy: 0 };
        GetTextExtentPoint32W(hdc, t.as_ptr(), t.len() as i32, &mut size);
        SelectObject(hdc, old);
        size.cx
    }
}

/// Testo allineato a destra: si misura la larghezza e si parte da lì.
pub(super) fn text_right(hdc: Hdc, f: Fonts, right: i32, y: i32, s: &str, style: Style, color: u32) {
    let width = measure(hdc, f, style, s);
    text(hdc, f, right - width, y, s, style, color);
}

/// Testo centrato fra due estremi.
pub(super) fn text_center(hdc: Hdc, f: Fonts, left: i32, right: i32, y: i32, s: &str, style: Style, color: u32) {
    let width = measure(hdc, f, style, s);
    text(hdc, f, left + (right - left - width) / 2, y, s, style, color);
}

/// Va a capo per parole entro `width`, al massimo `lines` righe: è il modo in
/// cui la Panoramica scrive il nome del pagamento automatico (tre righe da 14).
pub(super) fn wrap_lines(hdc: Hdc, f: Fonts, s: &str, width: i32, lines: usize) -> Vec<String> {
    wrap_lines_style(hdc, f, s, width, lines, Style::Body)
}

/// Come `wrap_lines`, ma misura con lo stile con cui il testo verrà davvero
/// disegnato. Senza questo, un titolo in grassetto misurava con il font normale
/// e l'ultima parola usciva dal bordo destro.
pub(super) fn wrap_lines_style(hdc: Hdc, f: Fonts, s: &str, width: i32, lines: usize, style: Style) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in s.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if measure(hdc, f, style, &candidate) <= width || current.is_empty() {
            current = candidate;
        } else {
            out.push(current);
            current = word.to_string();
            if out.len() == lines {
                break;
            }
        }
    }
    if !current.is_empty() && out.len() < lines {
        out.push(current);
    }
    out
}

/// Testo accorciato con i puntini quando non ci sta.
pub(super) fn ellipsis(s: &str, hdc: Hdc, f: Fonts, style: Style, width: i32) -> String {
    if measure(hdc, f, style, s) <= width {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut end = chars.len();
    while end > 0 {
        let candidate: String = chars[..end].iter().collect::<String>() + "…";
        if measure(hdc, f, style, &candidate) <= width {
            return candidate;
        }
        end -= 1;
    }
    "…".into()
}

// ------------------------------------------------------------------ icone
#[derive(Clone, Copy)]
pub(super) enum Icon {
    Warning,
    Tip,
    Globe,
}

/// Icone di sezione disegnate con le primitive GDI: niente immagini esterne,
/// stesse dimensioni (12x12) di quelle dell'originale.
pub(super) fn icon(hdc: Hdc, x: i32, y: i32, kind: Icon) {
    unsafe {
        match kind {
            Icon::Warning => {
                let brush = CreateSolidBrush(YELLOW);
                let old = SelectObject(hdc, brush);
                let pen = CreatePen(0, 1, GRAY);
                let old_pen = SelectObject(hdc, pen);
                let pts = [
                    Point { x: x + 6, y: y },
                    Point { x: x + 12, y: y + 11 },
                    Point { x, y: y + 11 },
                ];
                Polygon(hdc, pts.as_ptr(), 3);
                SelectObject(hdc, old_pen);
                SelectObject(hdc, old);
                DeleteObject(pen);
                DeleteObject(brush);
                // punto esclamativo
                fill(hdc, Rect { left: x + 5, top: y + 3, right: x + 7, bottom: y + 8 }, INK);
                fill(hdc, Rect { left: x + 5, top: y + 9, right: x + 7, bottom: y + 10 }, INK);
            }
            Icon::Tip => {
                let brush = CreateSolidBrush(0x00E0_8A2B); // blu chiaro
                let old = SelectObject(hdc, brush);
                let pen = GetStockObject(NULL_PEN);
                let old_pen = SelectObject(hdc, pen);
                Ellipse(hdc, x, y, x + 12, y + 12);
                SelectObject(hdc, old_pen);
                SelectObject(hdc, old);
                DeleteObject(brush);
                fill(hdc, Rect { left: x + 5, top: y + 3, right: x + 7, bottom: y + 8 }, WHITE);
                fill(hdc, Rect { left: x + 5, top: y + 9, right: x + 7, bottom: y + 10 }, WHITE);
            }
            Icon::Globe => {
                let brush = CreateSolidBrush(0x00C0_6020);
                let old = SelectObject(hdc, brush);
                let pen = GetStockObject(NULL_PEN);
                let old_pen = SelectObject(hdc, pen);
                Ellipse(hdc, x, y, x + 12, y + 12);
                SelectObject(hdc, old_pen);
                SelectObject(hdc, old);
                DeleteObject(brush);
                hline(hdc, x + 2, x + 11, y + 6, WHITE);
                vline(hdc, x + 6, y + 1, y + 12, WHITE);
            }
        }
    }
}
