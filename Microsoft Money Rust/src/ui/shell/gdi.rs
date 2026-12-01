//! gdi — il livello sotto `paint`: superfici, font e primitive GDI.
//!
//! Una pagina disegna con `Canvas` (in `paint`); la cornice e le pagine usano
//! questi verbi quando devono scrivere direttamente su un HDC. Le tele fuori
//! schermo (`Back`) stanno qui perché sono superfici di disegno, non stato
//! della finestra.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::Once;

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
    /// Indice del controllo che ha prodotto il testo, `usize::MAX` per il
    /// cromo della finestra (titolo, note).
    pub(super) owner: usize,
}

thread_local! {
    static CAPTURE_PAINTED: Cell<bool> = Cell::new(false);
    static PAINTED: RefCell<Vec<PaintedText>> = RefCell::new(Vec::new());
    /// Controllo che sta dipingendo in questo momento: serve a distinguere
    /// il testo di un'etichetta da quello del controllo vicino.
    static OWNER: Cell<usize> = Cell::new(usize::MAX);
    /// Testi che `ellipsis` ha dovuto accorciare: il catalogo non deve
    /// mostrarne nemmeno uno.
    static CAPTURE_OVERFLOW: Cell<bool> = Cell::new(false);
    /// Il testo non entra nemmeno con il corpo più piccolo: per leggerlo
    /// servirebbe spostare un controllo, cosa che il catalogo non consente.
    /// Il test lo elenca a parte invece di fingere che sia un difetto nuovo.
    static NEXT_IMPOSSIBLE: Cell<bool> = Cell::new(false);
    static OVERFLOW: RefCell<Vec<Overflow>> = RefCell::new(Vec::new());
}

/// Un'etichetta che non entrava nel suo spazio e ha perso caratteri.
#[derive(Clone)]
pub(super) struct Overflow {
    pub(super) wanted: String,
    pub(super) shown: String,
    pub(super) room: i32,
    pub(super) owner: usize,
    /// Nemmeno il corpo ridotto entra: la finestra è strutturalmente stretta.
    pub(super) impossible: bool,
    /// Il testo completo si legge nel tooltip: l'accorciamento è dichiarato,
    /// non è una perdita di contenuto.
    pub(super) tipped: bool,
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

thread_local! {
    /// Rettangoli con un nome per i pezzi che non sono controlli cliccabili:
    /// area del grafico, assi, barre, intestazioni e righe di tabella. Il test
    /// geometrico della finestra principale li confronta come i rettangoli
    /// dei dialoghi, così una modifica di stile che sposta una serie si vede.
    static CAPTURE_GEOMETRY: Cell<bool> = Cell::new(false);
    static GEOMETRY: RefCell<Vec<(String, Rect)>> = RefCell::new(Vec::new());
}

pub(super) fn begin_geometry() {
    GEOMETRY.with(|geometry| geometry.borrow_mut().clear());
    CAPTURE_GEOMETRY.with(|capture| capture.set(true));
}

pub(super) fn end_geometry() -> Vec<(String, Rect)> {
    CAPTURE_GEOMETRY.with(|capture| capture.set(false));
    GEOMETRY.with(|geometry| std::mem::take(&mut *geometry.borrow_mut()))
}

/// Registra un rettangolo con nome mentre si dipinge. Fuori dalla cattura non
/// costa nulla: è un flag di thread, come `record_painted`.
pub(super) fn record_geometry(label: impl Into<String>, rect: Rect) {
    if CAPTURE_GEOMETRY.with(|capture| capture.get()) {
        GEOMETRY.with(|geometry| geometry.borrow_mut().push((label.into(), rect)));
    }
}

pub(super) fn set_owner(index: usize) {
    OWNER.with(|owner| owner.set(index));
}

/// Taglio dichiarato strutturale: il chiamante sa che il testo non entra
/// nemmeno col corpo ridotto e che per leggerlo servirebbe spostare un
/// controllo. Il test lo elenca a parte, senza nascondere gli altri tagli.
pub(super) fn ellipsis_stuck(s: &str, hdc: Hdc, f: Fonts, style: Style, width: i32) -> String {
    NEXT_IMPOSSIBLE.with(|flag| flag.set(true));
    ellipsis_inner(s, hdc, f, style, width, false)
}

/// Come `ellipsis`, ma dichiara che il testo completo è nel tooltip del
/// controllo: il caso non è una perdita di contenuto.
pub(super) fn ellipsis_tipped(s: &str, hdc: Hdc, f: Fonts, style: Style, width: i32) -> String {
    ellipsis_inner(s, hdc, f, style, width, true)
}

pub(super) fn begin_overflow() {
    OVERFLOW.with(|overflow| overflow.borrow_mut().clear());
    CAPTURE_OVERFLOW.with(|capture| capture.set(true));
}

pub(super) fn end_overflow() -> Vec<Overflow> {
    CAPTURE_OVERFLOW.with(|capture| capture.set(false));
    OVERFLOW.with(|overflow| std::mem::take(&mut *overflow.borrow_mut()))
}

fn record_overflow(wanted: &str, shown: &str, room: i32, tipped: bool) {
    if !CAPTURE_OVERFLOW.with(|capture| capture.get()) || wanted == shown {
        return;
    }
    let owner = OWNER.with(|owner| owner.get());
    let impossible = NEXT_IMPOSSIBLE.with(|flag| flag.replace(false));
    OVERFLOW.with(|overflow| {
        overflow.borrow_mut().push(Overflow {
            wanted: wanted.to_string(),
            shown: shown.to_string(),
            room,
            owner,
            impossible,
            tipped,
        });
    });
}

/// Altezza dell'inchiostro di uno stile: le righe di un paragrafo distano 11
/// px l'una dall'altra, quindi il riquadro di una riga non può essere alto 12
/// o due righe consecutive risulterebbero sovrapposte.
fn ink_height(style: Style) -> i32 {
    match style {
        Style::Title => 18,
        Style::Heading | Style::DialogHeading => 14,
        Style::Display => 22,
        Style::Number => 14,
        Style::DialogSmall | Style::DialogSmallBold => 9,
        Style::DialogTiny | Style::DialogTinyBold => 8,
        _ => 10,
    }
}

#[link(name = "gdi32")]
extern "system" {
    fn SelectClipRgn(hdc: Hdc, rgn: isize) -> i32;
}

/// Azzera la regione di clipping del DC. I painter la impostano per ritagliare
/// i paragrafi e GDI la conserva sul DC: senza azzerarla, una finestra del
/// catalogo eredita il ritaglio della precedente.
pub(super) fn reset_clip(hdc: Hdc) {
    unsafe {
        SelectClipRgn(hdc, 0);
    }
}

fn record_painted(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str, style: Style, color: u32) {
    if !CAPTURE_PAINTED.with(|capture| capture.get()) {
        return;
    }
    // Uno spazio finale non ha inchiostro: misurarlo allargava il run fino
    // a toccare il valore accanto (i numeri «10.» dei questionari).
    let width = measure(hdc, f, style, s.trim_end());
    let owner = OWNER.with(|owner| owner.get());
    // Il rettangolo registrato è quello del run di testo, non della clip: la
    // clip del DC è uno stato globale che renderebbe il test dipendente
    // dall'ordine di esecuzione. I ritagli voluti dai painter sono elencati
    // in assets/dialog_known_issues.txt.
    PAINTED.with(|painted| {
        painted.borrow_mut().push(PaintedText {
            label: s.to_string(),
            left: x,
            top: y,
            right: x + width,
            bottom: y + ink_height(style),
            style,
            color,
            owner,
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
        Style::Body | Style::Bold | Style::Small | Style::Label | Style::Control
        | Style::Section => 3,
        Style::Toolbar | Style::ToolbarDim | Style::Dialog | Style::DialogBold
        | Style::DialogSmall | Style::DialogSmallBold | Style::DialogTiny
        | Style::DialogTinyBold | Style::DialogHeading
        | Style::DialogRadio | Style::DialogRadioShort | Style::DialogRadioSmall => 2,
        Style::Title | Style::Heading | Style::Number | Style::Watermark | Style::Consigli => 4,
        Style::Display => 5,
        Style::Summary | Style::SummaryBold => 4,
        Style::Agent => 2,
        Style::AgentBold => 3,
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
            Some(Back {
                dc,
                bitmap,
                bits,
                size,
            })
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
    fill(
        hdc,
        Rect {
            left: x0,
            top: y,
            right: x1,
            bottom: y + 1,
        },
        color,
    );
}

pub(super) fn vline(hdc: Hdc, x: i32, y0: i32, y1: i32, color: u32) {
    fill(
        hdc,
        Rect {
            left: x,
            top: y0,
            right: x + 1,
            bottom: y1,
        },
        color,
    );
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

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[link(name = "msimg32")]
extern "system" {
    fn AlphaBlend(
        dst: Hdc,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: Hdc,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        blend: BlendFunction,
    ) -> i32;
}

/// Vela scura sotto le finestre modali. È un vero alpha blend: la pagina
/// resta leggibile sotto il modulo, ma perde contrasto e il fuoco va sulla
/// scheda. Il rettangolo 1x1 viene stirato dal compositore GDI.
pub(super) fn dim(hdc: Hdc, rect: Rect, alpha: u8) {
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return;
    }
    let Some(back) = Back::new(hdc, (1, 1)) else {
        return;
    };
    fill(
        back.dc,
        Rect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        },
        0x0000_0000,
    );
    unsafe {
        AlphaBlend(
            hdc,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            back.dc,
            0,
            0,
            1,
            1,
            BlendFunction {
                blend_op: 0,
                blend_flags: 0,
                source_constant_alpha: alpha,
                alpha_format: 0,
            },
        );
    }
}

#[derive(Clone, Copy)]
pub(super) struct Fonts {
    regular: Hfont,
    bold: Hfont,
    display: Hfont,
    heading: Hfont,
    /// Intestazione di sezione delle pagine: 15 px semibold.
    section: Hfont,
    title: Hfont,
    /// Marchio «Consigli di Money»: Tahoma 21 grassetto (182x21 px).
    consigli: Hfont,
    dialog: Hfont,
    dialog_bold: Hfont,
    /// Corpo ridotto dei dialoghi: entra dove l'11 px non basta, senza
    /// tagliare parole. È la vecchia misura 8 pt del catalogo.
    dialog_small: Hfont,
    dialog_small_bold: Hfont,
    /// Ultimo gradino prima di dichiarare un testo impossibile: 8 px, la
    /// misura minima leggibile per un'etichetta di sistema.
    dialog_tiny: Hfont,
    dialog_tiny_bold: Hfont,
    dialog_heading: Hfont,
    dialog_radio: Hfont,
    dialog_radio_small: Hfont,
    number: Hfont,
    /// Filigrana «Prelevo» del registro: Tahoma 19 grassetto, non il numero
    /// 19 normale (la cattura la vuole alta 15 e larga 76).
    watermark: Hfont,
    small: Hfont,
    /// Etichetta compatta delle intestazioni: 10 px semibold.
    label: Hfont,
    /// Faccia dei controlli nativi: Arial 9 px.
    control: Hfont,
    toolbar: Hfont,
    toolbar_dim: Hfont,
    summary: Hfont,
    summary_bold: Hfont,
    /// Money Express (mnyagent): Tahoma -11 DEFAULT_QUALITY, come l'HTML
    /// originale. Non e' il corpo dei dialoghi: quello usa il fitter.
    agent: Hfont,
    agent_bold: Hfont,
}

pub(super) fn make_font(px: i32, weight: i32) -> Hfont {
    // Qualità del raster GDI: il tema usa ClearType (5), ma la variabile
    // permette di misurare le altre modalità senza ricompilare.
    let quality = std::env::var("MONEY_FONT_QUALITY")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(5);
    make_face_quality(px, weight, "Tahoma", quality)
}

/// Faccia del corpo template scelta dal fitter (`tools/fit_dialog_font.py`).
/// Senza variabili d'ambiente resta Tahoma 9, la migliore misura trovata.
fn dialog_face() -> Hfont {
    dialog_face_weight(400)
}

fn dialog_face_weight(default_weight: i32) -> Hfont {
    let face = std::env::var("MONEY_DIALOG_FACE").unwrap_or_else(|_| "Tahoma".into());
    let px = std::env::var("MONEY_DIALOG_PX")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(9);
    let weight = std::env::var("MONEY_DIALOG_WEIGHT")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(default_weight);
    let quality = std::env::var("MONEY_DIALOG_QUALITY")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(5);
    make_face_quality(px, weight, &face, quality)
}

fn make_face(px: i32, weight: i32, face: &str) -> Hfont {
    make_face_quality(px, weight, face, 5)
}

fn make_face_quality(px: i32, weight: i32, face: &str, quality: u32) -> Hfont {
    make_face_quality_charset(px, weight, face, quality, 1)
}

fn make_face_quality_charset(
    px: i32,
    weight: i32,
    face: &str,
    quality: u32,
    charset: u32,
) -> Hfont {
    make_face_full(px, weight, face, quality, charset, false)
}

fn make_face_full(
    px: i32,
    weight: i32,
    face: &str,
    quality: u32,
    charset: u32,
    italic: bool,
) -> Hfont {
    unsafe {
        let face = wide(face);
        CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            italic as u32,
            0,
            0,
            charset,
            0,
            0,
            quality,
            0,
            face.as_ptr(),
        )
    }
}

impl Fonts {
    /// Crea la famiglia di testo del dialogo dai dati DS_SETFONT del template:
    /// faccia, punti, peso, corsivo e charset sono quelli della risorsa, non
    /// una costante globale. I punti PostScript si convertono a 96 DPI; il
    /// nome `Tohoma` (refuso presente in cinque risorse) torna a Tahoma.
    pub(super) fn from_template(
        face: &str,
        points: f32,
        weight: i32,
        italic: bool,
        charset: u8,
    ) -> Self {
        // Il catalogo viene da un'epoca di Tahoma 8 pt. Il nuovo linguaggio
        // usa Segoe UI a 10/11 px: i controlli restano nelle stesse DLU, ma
        // l'inchiostro è leggibile senza ingrandire la finestra.
        let _ = face;
        let default_font = weight == 0;
        let px = if default_font {
            10
        } else {
            ((points * 96.0 / 72.0).round() as i32).max(11)
        };
        let weight = if default_font { 400 } else { weight };
        let charset = charset as u32;
        let mut fonts = Self::new();
        // I corpi del dialogo sostituiscono quelli di default: vanno liberati
        // subito, altrimenti ogni finestra del catalogo lascia nove handle
        // dietro di sé e dopo qualche centinaio di aperture GDI esaurisce.
        unsafe {
            for handle in [
                fonts.dialog,
                fonts.dialog_bold,
                fonts.dialog_small,
                fonts.dialog_small_bold,
                fonts.dialog_tiny,
                fonts.dialog_tiny_bold,
                fonts.dialog_heading,
                fonts.dialog_radio,
                fonts.dialog_radio_small,
            ] {
                DeleteObject(handle);
            }
        }
        fonts.dialog = make_face_full(px, weight, "Segoe UI", 5, charset, italic);
        fonts.dialog_bold = make_face_full(px, 600, "Segoe UI", 5, charset, italic);
        let small = (px - 2).max(8);
        fonts.dialog_small = make_face_full(small, weight, "Segoe UI", 5, charset, italic);
        fonts.dialog_small_bold =
            make_face_full(small, 600, "Segoe UI", 5, charset, italic);
        let tiny = (px - 3).max(8);
        fonts.dialog_tiny = make_face_full(tiny, weight, "Segoe UI", 5, charset, italic);
        fonts.dialog_tiny_bold = make_face_full(tiny, 600, "Segoe UI", 5, charset, italic);
        // Il titolo del passo è Tahoma 15/700 anche quando il corpo è il font
        // di sistema da 9 px: il LOGFONT della cattura 130 lo dichiara.
        let heading_px = if default_font { 15 } else { px + 4 };
        fonts.dialog_heading = make_face_full(heading_px, 700, "Segoe UI", 5, charset, italic);
        fonts.dialog_radio = make_face_full(px + 2, 400, "Segoe UI", 5, charset, italic);
        fonts.dialog_radio_small = make_face_full(px + 1, 400, "Segoe UI", 5, charset, italic);
        fonts
    }

    pub(super) fn new() -> Self {
        Fonts {
            regular: make_face_quality(13, 400, "Segoe UI", 5),
            bold: make_face_quality(13, 600, "Segoe UI", 5),
            display: make_face_quality(32, 600, "Segoe UI", 5),
            heading: make_face_quality(18, 600, "Segoe UI", 5),
            section: make_face_quality(15, 600, "Segoe UI", 5),
            title: make_face_quality(27, 600, "Segoe UI", 5),
            consigli: make_face_quality(16, 600, "Segoe UI", 5),
            // Il fitter esterno imposta questa faccia; i valori di default sono
            // quelli del dump (Tahoma 8 pt) finché non c'è una scelta misurata.
            dialog: dialog_face(),
            dialog_bold: dialog_face_weight(700),
            dialog_small: make_face_quality(9, 400, "Segoe UI", 5),
            dialog_small_bold: make_face_quality(9, 600, "Segoe UI", 5),
            dialog_tiny: make_face_quality(8, 400, "Segoe UI", 5),
            dialog_tiny_bold: make_face_quality(8, 600, "Segoe UI", 5),
            dialog_heading: make_face_quality(15, 700, "Tahoma", 5),
            dialog_radio: make_face_quality(11, 400, "Tahoma", 5),
            dialog_radio_small: make_face_quality(10, 400, "Tahoma", 5),
            number: make_face_quality(28, 600, "Segoe UI", 5),
            watermark: make_face_quality(19, 600, "Segoe UI", 5),
            small: make_face_quality(11, 400, "Segoe UI", 5),
            label: make_face_quality(11, 600, "Segoe UI", 5),
            control: make_face_quality(12, 400, "Segoe UI", 5),
            // Le etichette Indietro/Avanti/Principale sono Tahoma 11 come le
            // pagine, in ClearType anche da spente: la voce non disponibile
            // conserva la frangia colorata, cambia solo il grigio.
            toolbar: make_face_quality(12, 600, "Segoe UI", 5),
            toolbar_dim: make_face_quality(12, 400, "Segoe UI", 5),
            // Il riepilogo dei rendiconti Imposte: l'originale lo rende in una
            // finestra HTML con un carattere alto 37 px d'inchiostro, cioe' la
            // cella Tahoma di 41 px.
            summary: make_face_quality(40, 400, "Segoe UI", 5),
            summary_bold: make_face_quality(40, 600, "Segoe UI", 5),
            // WM_GETFONT della finestra mnyagent: Tahoma -11, peso 0,
            // charset 0, quality 0. Il testo e' quello del controllo HTML,
            // non il Tahoma 9 scelto per i dialoghi del catalogo.
            agent: make_face_quality_charset(11, 400, "Tahoma", 0, 0),
            agent_bold: make_face_quality_charset(11, 700, "Tahoma", 0, 0),
        }
    }

    pub(super) fn delete(&self) {
        unsafe {
            DeleteObject(self.regular);
            DeleteObject(self.bold);
            DeleteObject(self.display);
            DeleteObject(self.heading);
            DeleteObject(self.section);
            DeleteObject(self.control);
            DeleteObject(self.title);
            DeleteObject(self.consigli);
            DeleteObject(self.dialog);
            DeleteObject(self.dialog_bold);
            DeleteObject(self.dialog_small);
            DeleteObject(self.dialog_small_bold);
            DeleteObject(self.dialog_tiny);
            DeleteObject(self.dialog_tiny_bold);
            DeleteObject(self.dialog_heading);
            DeleteObject(self.dialog_radio);
            DeleteObject(self.dialog_radio_small);
            DeleteObject(self.number);
            DeleteObject(self.watermark);
            DeleteObject(self.small);
            DeleteObject(self.label);
            DeleteObject(self.toolbar);
            DeleteObject(self.toolbar_dim);
            DeleteObject(self.summary);
            DeleteObject(self.summary_bold);
            DeleteObject(self.agent);
            DeleteObject(self.agent_bold);
        }
    }

    pub(super) fn pick(&self, style: Style) -> Hfont {
        match style {
            Style::Body => self.regular,
            Style::Bold => self.bold,
            Style::Display => self.display,
            Style::Heading => self.heading,
            Style::Section => self.section,
            Style::Title => self.title,
            Style::Consigli => self.consigli,
            Style::Dialog => self.dialog,
            Style::DialogBold => self.dialog_bold,
            Style::DialogSmall => self.dialog_small,
            Style::DialogSmallBold => self.dialog_small_bold,
            Style::DialogTiny => self.dialog_tiny,
            Style::DialogTinyBold => self.dialog_tiny_bold,
            Style::DialogHeading => self.dialog_heading,
            Style::DialogRadio | Style::DialogRadioShort => self.dialog_radio,
            Style::DialogRadioSmall => self.dialog_radio_small,
            Style::Number => self.number,
            Style::Watermark => self.watermark,
            Style::Small => self.small,
            Style::Label => self.label,
            Style::Control => self.control,
            Style::Toolbar => self.toolbar,
            Style::ToolbarDim => self.toolbar_dim,
            Style::Summary => self.summary,
            Style::SummaryBold => self.summary_bold,
            Style::Agent => self.agent,
            Style::AgentBold => self.agent_bold,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    Body,
    Bold,
    Display,
    Heading,
    /// Intestazione delle sezioni di pagina: 15 px, un gradino sotto Heading.
    Section,
    Title,
    /// Marchio della colonna «Consigli di Money».
    Consigli,
    /// Corpo dei template, scelto dal fitter GDI.
    Dialog,
    DialogBold,
    /// Corpo ridotto: si usa solo quando il testo non entra a 10/11 px.
    DialogSmall,
    DialogSmallBold,
    /// Ultimo gradino (8 px) per le finestre più dense del catalogo.
    DialogTiny,
    DialogTinyBold,
    DialogHeading,
    /// Etichetta radio lunga: stessa faccia, tracking misurato a parte.
    DialogRadio,
    DialogRadioShort,
    DialogRadioSmall,
    Number,
    /// Filigrana grande e grassa del registro.
    Watermark,
    Small,
    /// Etichetta compatta, semibold: intestazioni di tabella e di gruppo.
    Label,
    /// Etichetta dei controlli nativi (casella «Mostra moduli»): Arial 9,
    /// un pixel più alta e più larga del carattere piccolo.
    Control,
    Toolbar,
    /// Etichetta spenta: GrayString quality 4, resa della sola Home.
    ToolbarDim,
    /// Tahoma 41: il riepilogo dei rendiconti Imposte.
    Summary,
    SummaryBold,
    /// Tahoma -11 del controllo HTML Money Express.
    Agent,
    AgentBold,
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
    // `text` è un run singolo: un a capo arrivato dalla risorsa non deve
    // disegnare un quadratino. Chi vuole andare a capo usa `wrapped_lines`.
    let flat;
    let s = if s.contains('\n') {
        flat = s.replace('\n', " ");
        flat.as_str()
    } else {
        s
    };
    record_painted(hdc, f, x, y, s, style, color);
    // Banco di prova per il raster HTML/GDI+: si attiva solo con la variabile
    // d'ambiente e serve a misurare la sfumatura del riferimento.
    if std::env::var("MONEY_TEXT_GDI_PLUS").is_ok()
        && matches!(style, Style::Body | Style::Bold | Style::Small)
    {
        let px = std::env::var("MONEY_GP_PX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(11.0f32);
        let dx = std::env::var("MONEY_GP_DX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0i32);
        let dy = std::env::var("MONEY_GP_DY")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(-3i32);
        let weight = if style == Style::Bold { 700 } else { 400 };
        gdiplus_text_weight(hdc, x + dx, y + dy, s, px, false, weight, color);
        return;
    }
    if matches!(
        style,
        Style::DialogRadio | Style::DialogRadioShort | Style::DialogRadioSmall
    ) {
        // La radio originale è disegnata dal controllo con GDI+ ClearType:
        // a parità di Tahoma le advances GDI+ sono più larghe di TextOut.
        // Il LOGFONT -11 è l'altezza cella: in GDI+ l'em che riproduce
        // l'inchiostro originale è 11,7 px sulla prima riga e 10,7 sulla
        // seconda, non la dimensione nominale -11.
        let px = match style {
            Style::DialogRadio => 11.1,
            Style::DialogRadioShort => 10.9,
            _ => 10.75,
        };
        let dx = match style {
            Style::DialogRadio => -4,
            Style::DialogRadioShort => -3,
            _ => -1,
        };
        let dy = -3;
        gdiplus_text(hdc, x + dx, y + dy, s, px, false, color);
        return;
    }
    unsafe {
        let old = prepare(hdc, f, style, color);
        let extra = tracking(style);
        let old_extra = if extra != 0 {
            SetTextCharacterExtra(hdc, extra)
        } else {
            0
        };
        let t: Vec<u16> = s.encode_utf16().collect();
        TextOutW(hdc, x, y - ink_offset(style), t.as_ptr(), t.len() as i32);
        if extra != 0 {
            SetTextCharacterExtra(hdc, old_extra);
        }
        SelectObject(hdc, old);
    }
}

/// Spaziatura fra caratteri del corpo template, in pixel. Il fitter la usa
/// per far coincidere gli a capo con quelli misurati nell'originale.
#[repr(C)]
struct GdiplusStartupInput {
    version: u32,
    callback: *mut c_void,
    suppress_background: i32,
    suppress_codecs: i32,
}

#[repr(C)]
struct RectF {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[repr(C)]
struct LogFontW {
    height: i32,
    width: i32,
    escapement: i32,
    orientation: i32,
    weight: i32,
    italic: u8,
    underline: u8,
    strike_out: u8,
    charset: u8,
    out_precision: u8,
    clip_precision: u8,
    quality: u8,
    pitch: u8,
    face: [u16; 32],
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdipCreateFromHDC(hdc: Hdc, graphics: *mut *mut c_void) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipSetTextRenderingHint(graphics: *mut c_void, hint: i32) -> i32;
    fn GdipSetTextContrast(graphics: *mut c_void, contrast: i32) -> i32;
    fn GdipCreateFontFamilyFromName(
        name: *const u16,
        collection: *mut c_void,
        family: *mut *mut c_void,
    ) -> i32;
    fn GdipDeleteFontFamily(family: *mut c_void) -> i32;
    fn GdipCreateFontFromLogfontW(
        hdc: Hdc,
        logfont: *const LogFontW,
        font: *mut *mut c_void,
    ) -> i32;
    fn GdipCreateFont(
        family: *mut c_void,
        size: f32,
        style: i32,
        unit: i32,
        font: *mut *mut c_void,
    ) -> i32;
    fn GdipDeleteFont(font: *mut c_void) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    fn GdipCreateStringFormat(flags: i32, language: u16, format: *mut *mut c_void) -> i32;
    fn GdipSetStringFormatAlign(format: *mut c_void, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(format: *mut c_void, align: i32) -> i32;
    fn GdipDeleteStringFormat(format: *mut c_void) -> i32;
    fn GdipDrawString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *mut c_void,
        layout: *const RectF,
        format: *mut c_void,
        brush: *mut c_void,
    ) -> i32;
}

fn gdiplus_text(hdc: Hdc, x: i32, y: i32, s: &str, px: f32, use_logfont: bool, color: u32) {
    gdiplus_text_weight(hdc, x, y, s, px, use_logfont, 400, color)
}

pub(super) fn gdiplus_text_weight(
    hdc: Hdc,
    x: i32,
    y: i32,
    s: &str,
    px: f32,
    use_logfont: bool,
    weight: i32,
    color: u32,
) {
    static START: Once = Once::new();
    static mut TOKEN: usize = 0;
    START.call_once(|| unsafe {
        let input = GdiplusStartupInput {
            version: 1,
            callback: std::ptr::null_mut(),
            suppress_background: 0,
            suppress_codecs: 0,
        };
        let mut token = 0usize;
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());
        TOKEN = token;
    });
    let mut graphics: *mut c_void = std::ptr::null_mut();
    let mut family: *mut c_void = std::ptr::null_mut();
    let mut font: *mut c_void = std::ptr::null_mut();
    let mut used_family = false;
    let mut brush: *mut c_void = std::ptr::null_mut();
    let mut format: *mut c_void = std::ptr::null_mut();
    unsafe {
        if GdipCreateFromHDC(hdc, &mut graphics) != 0 {
            return;
        }
        GdipSetTextRenderingHint(graphics, 5); // TextRenderingHintClearTypeGridFit
                                               // La tavolozza ClearType dell'originale (233,196,121 / 51,51,121)
                                               // corrisponde al contrasto 2, non al default 4.
        GdipSetTextContrast(graphics, 2);
        if use_logfont {
            let mut lf = LogFontW {
                height: -11,
                width: 0,
                escapement: 0,
                orientation: 0,
                weight,
                italic: 0,
                underline: 0,
                strike_out: 0,
                charset: 0,
                out_precision: 0,
                clip_precision: 0,
                quality: 0,
                pitch: 0,
                face: [0; 32],
            };
            for (i, c) in "Tahoma".encode_utf16().enumerate().take(31) {
                lf.face[i] = c;
            }
            if GdipCreateFontFromLogfontW(hdc, &lf, &mut font) != 0 {
                GdipDeleteGraphics(graphics);
                return;
            }
        } else {
            let face: Vec<u16> = "Tahoma".encode_utf16().chain(std::iter::once(0)).collect();
            if GdipCreateFontFamilyFromName(face.as_ptr(), std::ptr::null_mut(), &mut family) != 0 {
                GdipDeleteGraphics(graphics);
                return;
            }
            used_family = true;
            let style = if weight >= 600 { 1 } else { 0 };
            if GdipCreateFont(family, px, style, 2, &mut font) != 0 {
                GdipDeleteFontFamily(family);
                GdipDeleteGraphics(graphics);
                return;
            }
        }
        let r = (color & 0xff) as u32;
        let g = ((color >> 8) & 0xff) as u32;
        let b = ((color >> 16) & 0xff) as u32;
        GdipCreateSolidFill(0xff00_0000 | (r << 16) | (g << 8) | b, &mut brush);
        // NoWrap | NoClip; near/near; il rettangolo è solo un layout ampio.
        // GenericTypographic: advances senza il padding del formato generico.
        GdipCreateStringFormat(0, 0, &mut format);
        GdipSetStringFormatAlign(format, 0);
        GdipSetStringFormatLineAlign(format, 0);
        let text: Vec<u16> = s.encode_utf16().collect();
        let layout = RectF {
            x: x as f32,
            y: y as f32,
            width: 1000.0,
            height: 40.0,
        };
        GdipDrawString(
            graphics,
            text.as_ptr(),
            text.len() as i32,
            font,
            &layout,
            format,
            brush,
        );
        GdipDeleteStringFormat(format);
        GdipDeleteBrush(brush);
        GdipDeleteFont(font);
        if used_family {
            GdipDeleteFontFamily(family);
        }
        GdipDeleteGraphics(graphics);
    }
}

fn tracking(style: Style) -> i32 {
    if !matches!(
        style,
        Style::Dialog | Style::DialogRadio | Style::DialogRadioShort | Style::DialogRadioSmall
    ) {
        return 0;
    }
    let key = if matches!(
        style,
        Style::DialogRadio | Style::DialogRadioShort | Style::DialogRadioSmall
    ) {
        "MONEY_DIALOG_RADIO_TRACKING"
    } else {
        "MONEY_DIALOG_TRACKING"
    };
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0)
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

/// Etichetta spenta della Panoramica: la cattura usa il grigio caldo
/// (123,123,110) del vecchio GrayString, non il grigio neutro delle altre
/// pagine. Il testo è ritagliato sul bordo del pulsante.
pub(super) fn text_disabled_home(hdc: Hdc, _f: Fonts, x: i32, y: i32, s: &str) {
    if s.is_empty() {
        return;
    }
    unsafe {
        // GDI+ interpreta `y` come linea di base: la barra dei comandi vuole
        // l'inchiostro a 25..33, cioè undici pixel sotto la quota del controllo.
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, x, 20, 4096, 35);
        gdiplus_text_weight(hdc, x, y + 11, s, 11.0, true, 400, 0x006E_7B7B);
        RestoreDC(hdc, saved);
    }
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
    text_clipped_from(hdc, f, x, x, y, s, style, color);
}

/// Come `text_clipped`, ma il bordo del ritaglio può stare a sinistra di `x`.
/// Serve alla linguetta «Altro», l'unica che nella cattura conserva la frangia
/// a `x-1`.
pub(super) fn text_clipped_from(
    hdc: Hdc,
    f: Fonts,
    clip_left: i32,
    x: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() {
        return;
    }
    unsafe {
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, clip_left, 0, 4096, 4096);
        text(hdc, f, x, y, s, style, color);
        RestoreDC(hdc, saved);
    }
}

/// Testo ritagliato a un rettangolo: i pulsanti della barra tagliano anche la
/// riga inferiore della frangia ClearType.
pub(super) fn text_clipped_box(
    hdc: Hdc,
    f: Fonts,
    rect: Rect,
    x: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() {
        return;
    }
    unsafe {
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, rect.left, rect.top, rect.right, rect.bottom);
        text(hdc, f, x, y, s, style, color);
        RestoreDC(hdc, saved);
    }
}

/// Variante ritagliata di `text_disabled`: l'etichetta spenta del pulsante
/// non deve lasciare frange fuori dal bordo del controllo.
pub(super) fn text_disabled_clipped(hdc: Hdc, f: Fonts, x: i32, y: i32, s: &str) {
    if s.is_empty() {
        return;
    }
    unsafe {
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, x, 20, 4096, 35);
        text_disabled(hdc, f, x, y, s);
        RestoreDC(hdc, saved);
    }
}

pub(super) fn measure(hdc: Hdc, f: Fonts, style: Style, s: &str) -> i32 {
    unsafe {
        let old = SelectObject(hdc, f.pick(style));
        let extra = tracking(style);
        let old_extra = if extra != 0 {
            SetTextCharacterExtra(hdc, extra)
        } else {
            0
        };
        let t: Vec<u16> = s.encode_utf16().collect();
        let mut size = Size { cx: 0, cy: 0 };
        GetTextExtentPoint32W(hdc, t.as_ptr(), t.len() as i32, &mut size);
        if extra != 0 {
            SetTextCharacterExtra(hdc, old_extra);
        }
        SelectObject(hdc, old);
        size.cx
    }
}

/// Testo allineato a destra: si misura la larghezza e si parte da lì.
pub(super) fn text_right(
    hdc: Hdc,
    f: Fonts,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    let width = measure(hdc, f, style, s);
    text(hdc, f, right - width, y, s, style, color);
}

/// Testo a destra con un pixel di spaziatura fra i caratteri: è il passo dei
/// campi numerici del registro, più largo del TextOut normale ma con la stessa
/// altezza d'inchiostro.
pub(super) fn text_right_tracked(
    hdc: Hdc,
    f: Fonts,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() {
        return;
    }
    unsafe {
        let old = prepare(hdc, f, style, color);
        SetTextCharacterExtra(hdc, 1);
        let t: Vec<u16> = s.encode_utf16().collect();
        let mut size = Size { cx: 0, cy: 0 };
        GetTextExtentPoint32W(hdc, t.as_ptr(), t.len() as i32, &mut size);
        TextOutW(
            hdc,
            right - size.cx,
            y - ink_offset(style),
            t.as_ptr(),
            t.len() as i32,
        );
        SetTextCharacterExtra(hdc, 0);
        SelectObject(hdc, old);
    }
}

/// Testo allineato a destra ancorando la fine dell'avanzamento al bordo
/// destro (TA_RIGHT) invece di partire da `right - larghezza`. L'ultimo
/// glifo cade sulla stessa griglia del controllo originale.
pub(super) fn text_right_anchored(
    hdc: Hdc,
    f: Fonts,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() {
        return;
    }
    unsafe {
        let old = prepare(hdc, f, style, color);
        let old_align = SetTextAlign(hdc, TA_RIGHT | TA_TOP);
        let t: Vec<u16> = s.encode_utf16().collect();
        TextOutW(
            hdc,
            right,
            y - ink_offset(style),
            t.as_ptr(),
            t.len() as i32,
        );
        SetTextAlign(hdc, old_align);
        SelectObject(hdc, old);
    }
}

/// Testo ritagliato sul bordo destro del controllo: niente frangia oltre
/// `right`.
pub(super) fn text_clipped_right(
    hdc: Hdc,
    f: Fonts,
    x: i32,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() || right <= x {
        return;
    }
    unsafe {
        let saved = SaveDC(hdc);
        // La frangia ClearType del primo glifo può cadere a x-1: il controllo
        // la conserva, mentre taglia solo oltre il bordo destro.
        IntersectClipRect(hdc, x - 1, 0, right, 4096);
        text(hdc, f, x, y, s, style, color);
        RestoreDC(hdc, saved);
    }
}

/// Come `text_right`, ma il controllo taglia la frangia ClearType sul bordo
/// destro: nessun pixel cade a `right` o oltre.
pub(super) fn text_right_clipped(
    hdc: Hdc,
    f: Fonts,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() {
        return;
    }
    let width = measure(hdc, f, style, s);
    unsafe {
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, 0, 0, right, 4096);
        text(hdc, f, right - width, y, s, style, color);
        RestoreDC(hdc, saved);
    }
}

/// Testo allineato a destra con il bordo destro del controllo e la frangia
/// sinistra dell'ultimo glifo tagliata, come negli importi dei Conti: la
/// cattura non lascia il pixel a sinistra dell'ultima cifra.
pub(super) fn text_right_boxed(
    hdc: Hdc,
    f: Fonts,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    if s.is_empty() {
        return;
    }
    let start = right - measure(hdc, f, style, s);
    let mut buf = [0u8; 4];
    let last = s.chars().last().unwrap().encode_utf8(&mut buf);
    let last_start = right - measure(hdc, f, style, last);
    let clip_left = last_start;
    let prefix = &s[..s.len() - last.len()];
    unsafe {
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, 0, 0, right, 4096);
        text(hdc, f, start, y, prefix, style, color);
        RestoreDC(hdc, saved);
        // L'ultimo glifo è ridisegnato da solo: il suo bordo sinistro cade
        // sulla stessa griglia, ma la frangia a `last_start - 1` sparisce.
        let saved = SaveDC(hdc);
        IntersectClipRect(hdc, clip_left, 0, right, 4096);
        text(hdc, f, last_start, y, last, style, color);
        RestoreDC(hdc, saved);
    }
}

/// Testo centrato fra due estremi.
pub(super) fn text_center(
    hdc: Hdc,
    f: Fonts,
    left: i32,
    right: i32,
    y: i32,
    s: &str,
    style: Style,
    color: u32,
) {
    let width = measure(hdc, f, style, s);
    text(
        hdc,
        f,
        left + (right - left - width) / 2,
        y,
        s,
        style,
        color,
    );
}

/// Va a capo per parole entro `width`, al massimo `lines` righe: è il modo in
/// cui la Panoramica scrive il nome del pagamento automatico (tre righe da 14).
pub(super) fn wrap_lines(hdc: Hdc, f: Fonts, s: &str, width: i32, lines: usize) -> Vec<String> {
    wrap_lines_style(hdc, f, s, width, lines, Style::Body)
}

/// Come `wrap_lines`, ma misura con lo stile con cui il testo verrà davvero
/// disegnato. Senza questo, un titolo in grassetto misurava con il font normale
/// e l'ultima parola usciva dal bordo destro.
pub(super) fn wrap_lines_style(
    hdc: Hdc,
    f: Fonts,
    s: &str,
    width: i32,
    lines: usize,
    style: Style,
) -> Vec<String> {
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
    ellipsis_inner(s, hdc, f, style, width, false)
}

fn ellipsis_inner(
    s: &str,
    hdc: Hdc,
    f: Fonts,
    style: Style,
    width: i32,
    tipped: bool,
) -> String {
    if s.trim().is_empty() {
        return String::new();
    }
    let out = if measure(hdc, f, style, s) <= width {
        s.to_string()
    } else {
        let chars: Vec<char> = s.chars().collect();
        let mut end = chars.len();
        let mut fitted = None;
        while end > 0 {
            let candidate: String = chars[..end].iter().collect::<String>() + "…";
            if measure(hdc, f, style, &candidate) <= width {
                fitted = Some(candidate);
                break;
            }
            end -= 1;
        }
        fitted.unwrap_or_else(|| "…".into())
    };
    record_overflow(s, &out, width, tipped);
    out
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
                    Point {
                        x: x + 12,
                        y: y + 11,
                    },
                    Point { x, y: y + 11 },
                ];
                Polygon(hdc, pts.as_ptr(), 3);
                SelectObject(hdc, old_pen);
                SelectObject(hdc, old);
                DeleteObject(pen);
                DeleteObject(brush);
                // punto esclamativo
                fill(
                    hdc,
                    Rect {
                        left: x + 5,
                        top: y + 3,
                        right: x + 7,
                        bottom: y + 8,
                    },
                    INK,
                );
                fill(
                    hdc,
                    Rect {
                        left: x + 5,
                        top: y + 9,
                        right: x + 7,
                        bottom: y + 10,
                    },
                    INK,
                );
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
                fill(
                    hdc,
                    Rect {
                        left: x + 5,
                        top: y + 3,
                        right: x + 7,
                        bottom: y + 8,
                    },
                    WHITE,
                );
                fill(
                    hdc,
                    Rect {
                        left: x + 5,
                        top: y + 9,
                        right: x + 7,
                        bottom: y + 10,
                    },
                    WHITE,
                );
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
