//! paint.rs — il livello di disegno su cui sono scritte le pagine.
//!
//! Una pagina non parla con GDI: prende una `Canvas` (l'HDC della finestra e i
//! font) e usa i verbi di qui — testo, cella d'importo, tabella, pulsante,
//! barra laterale. Le misure comuni alle pagine stanno in cima a questo file:
//! sono le uniche che più pagine leggono insieme. Le colonne di un singolo
//! elenco restano invece accanto al suo contenuto, perché sono la sua
//! impaginazione e non il guscio.
//!
//! I rettangoli cliccabili hanno un registro solo, `Hits`: la fascia del
//! titolo, la barra laterale e le pagine scrivono lì, e la finestra legge lì.
//! La fascia del titolo ha un pittore solo, `header`; gli elenchi hanno un
//! pittore solo, `Table`, che porta con sé la cella d'importo.

use super::*;

/// Fascia della barra dei comandi, in cima alla finestra.
pub(super) const TOOLBAR_HEIGHT: i32 = 20;
/// Larghezza della barra laterale.
pub(super) const SIDEBAR_WIDTH: i32 = 144;
/// Dove comincia la pagina, sotto la fascia del titolo.
pub(super) const CONTENT_TOP: i32 = 86;
/// Fondo della fascia del titolo: sotto questa riga comincia la pagina. Il
/// disegno della fascia finisce qui, non 8 px più in basso (era il margine
/// della cattura usata per estrarre le immagini).
pub(super) const HEADER_BAND_BOTTOM: i32 = 66;

/// Il disegno della fascia comincia dove nell'originale non arriva nessun
/// titolo; prima c'è la sfumatura, che disegna il codice. Le righe sono 46:
/// dalla striscia degli strumenti (20) al fondo della fascia (66).
const HEADER_ART_X: i32 = 700;
const HEADER_ART_SIZE: (i32, i32) = (660, HEADER_BAND_BOTTOM - TOOLBAR_HEIGHT);
/// Raccordo fra il crema del titolo e il disegno: la striscia copiata occupa
/// x 355..700, cioè tutto lo spazio fra il crema e il disegno.
const HEADER_FADE_FROM: i32 = 355;
const HEADER_FADE_SIZE: (i32, i32) = (HEADER_ART_X - HEADER_FADE_FROM, 1);

/// Faccia del pulsante e inchiostro della variante disattivata.
const BUTTON_FACE: u32 = SURFACE_MUTED;
const GRAYED_INK: u32 = RAIL_MUTED;

/// Tela di una pagina: l'HDC della finestra e i font. Non tiene stato: due
/// copie della stessa tela disegnano gli stessi pixel.
#[derive(Clone, Copy)]
pub(super) struct Canvas {
    hdc: Hdc,
    fonts: Fonts,
}

impl Canvas {
    pub(super) fn new(hdc: Hdc, fonts: Fonts) -> Self {
        Canvas { hdc, fonts }
    }

    pub(super) fn hdc(&self) -> Hdc {
        self.hdc
    }

    pub(super) fn text(&self, x: i32, y: i32, s: &str, style: Style, color: u32) {
        text(self.hdc, self.fonts, x, y, s, style, color);
    }

    /// Testo ritagliato sul bordo sinistro del controllo: niente frangia a x-1.
    pub(super) fn text_clipped(&self, x: i32, y: i32, s: &str, style: Style, color: u32) {
        text_clipped(self.hdc, self.fonts, x, y, s, style, color);
    }

    pub(super) fn text_clipped_from(
        &self,
        clip_left: i32,
        x: i32,
        y: i32,
        s: &str,
        style: Style,
        color: u32,
    ) {
        text_clipped_from(self.hdc, self.fonts, clip_left, x, y, s, style, color);
    }

    pub(super) fn text_clipped_right(
        &self,
        x: i32,
        right: i32,
        y: i32,
        s: &str,
        style: Style,
        color: u32,
    ) {
        text_clipped_right(self.hdc, self.fonts, x, right, y, s, style, color);
    }

    pub(super) fn text_right(&self, right: i32, y: i32, s: &str, style: Style, color: u32) {
        text_right(self.hdc, self.fonts, right, y, s, style, color);
    }

    pub(super) fn text_right_clipped(&self, right: i32, y: i32, s: &str, style: Style, color: u32) {
        text_right_clipped(self.hdc, self.fonts, right, y, s, style, color);
    }

    pub(super) fn text_center(
        &self,
        left: i32,
        right: i32,
        y: i32,
        s: &str,
        style: Style,
        color: u32,
    ) {
        text_center(self.hdc, self.fonts, left, right, y, s, style, color);
    }

    pub(super) fn measure(&self, style: Style, s: &str) -> i32 {
        measure(self.hdc, self.fonts, style, s)
    }

    pub(super) fn fill(&self, rect: Rect, color: u32) {
        fill(self.hdc, rect, color);
    }

    pub(super) fn hline(&self, x0: i32, x1: i32, y: i32, color: u32) {
        hline(self.hdc, x0, x1, y, color);
    }

    pub(super) fn vline(&self, x: i32, y0: i32, y1: i32, color: u32) {
        vline(self.hdc, x, y0, y1, color);
    }

    pub(super) fn blit(&self, x: i32, y: i32, size: (i32, i32), pixels: &[u8]) {
        blit(self.hdc, x, y, size, pixels);
    }

    /// Testo accorciato quando non ci sta, con il segno che usa la pagina:
    /// l'originale scrive «...» nelle tabelle e «…» altrove.
    pub(super) fn shorten(&self, s: &str, style: Style, width: i32, dots: &str) -> String {
        if self.measure(style, s) <= width {
            return s.to_string();
        }
        let chars: Vec<char> = s.chars().collect();
        let mut end = chars.len();
        while end > 0 {
            let head: String = chars[..end].iter().collect();
            let candidate = format!("{head}{dots}");
            if self.measure(style, &candidate) <= width {
                return candidate;
            }
            end -= 1;
        }
        dots.to_string()
    }

    /// Cella d'importo: la cifra appoggiata al bordo destro della colonna,
    /// rossa quando il valore è negativo.
    pub(super) fn amount(&self, right: i32, y: i32, s: &str, negative: bool, style: Style) {
        self.text_right(right, y, s, style, if negative { RED } else { INK });
    }

    /// Pulsante piatto: faccia chiara, bordo nero e lettera di scelta rapida
    /// sottolineata. Nel testo `&` segna la lettera da sottolineare e non
    /// compare: senza, è la prima, come nei pulsanti dell'originale; con
    /// «Modifica &dettagli» la sottolineatura cade sulla «d». `default` disegna
    /// il doppio bordo del pulsante che Invio attiva; senza `act` il pulsante
    /// resta inerte, con `enabled = false` prende l'inchiostro grigio della
    /// variante disattivata.
    pub(super) fn flat_button(
        &self,
        hits: &mut Hits,
        rect: Rect,
        label: &str,
        label_y: i32,
        default: bool,
        enabled: bool,
        act: Option<Act>,
    ) {
        let (face, edge, ink) = if !enabled {
            (SURFACE_MUTED, BORDER, GRAYED_INK)
        } else if default {
            (ACCENT, ACCENT, WHITE)
        } else {
            (SURFACE, BORDER, INK)
        };
        self.round_rect(rect, 5, face, edge);
        let (shown, letter) = mnemonic(label);
        let text_width = self.measure(Style::Body, &shown);
        let left = rect.left + (rect.right - rect.left - text_width) / 2;
        self.text(left, label_y, &shown, Style::Body, ink);
        // Solo la scelta rapida dichiarata con `&` resta sottolineata: il
        // linguaggio nuovo non usa la prima lettera come scorciatoia visibile.
        if label.contains('&') {
            if let Some(letter) = letter {
                let before = label.split_once('&').map(|(head, _)| head).unwrap_or("");
                let start = left + self.measure(Style::Body, before);
                let width = self.measure(Style::Body, &letter.to_string());
                self.hline(start, start + width, label_y + 10, ink);
            }
        }
        if let (true, Some(act)) = (enabled, act) {
            hits.add(rect.left, rect.top, rect.right, rect.bottom, act);
        }
    }

    /// Casella a discesa: campo bianco, bordo nero e pulsante con il triangolo
    /// di sette pixel. `act` la rende cliccabile; senza, resta solo il disegno.
    pub(super) fn combo(
        &self,
        hits: &mut Hits,
        rect: Rect,
        value: &str,
        text_y: i32,
        act: Option<Act>,
    ) {
        self.round_rect(rect, 5, WHITE, BORDER);
        let cx = rect.right - 10;
        for (i, half) in [3, 2, 1, 0].into_iter().enumerate() {
            self.hline(
                cx - half,
                cx + half + 1,
                rect.top + 8 + i as i32,
                ACCENT,
            );
        }
        self.text(rect.left + 10, text_y, value, Style::Body, INK);
        if let Some(act) = act {
            hits.add(rect.left, rect.top, rect.right, rect.bottom + 1, act);
        }
    }

    /// Cerchio pieno: usato dagli spicchi dei grafici.
    pub(super) fn ellipse(&self, rect: Rect, color: u32) {
        unsafe {
            let brush = CreateSolidBrush(color);
            let old = SelectObject(self.hdc, brush);
            let pen = GetStockObject(NULL_PEN);
            let old_pen = SelectObject(self.hdc, pen);
            Ellipse(self.hdc, rect.left, rect.top, rect.right, rect.bottom);
            SelectObject(self.hdc, old_pen);
            SelectObject(self.hdc, old);
            DeleteObject(brush);
        }
    }

    /// Rettangolo con angoli arrotondati e bordo da un pixel: la scheda del
    /// nuovo linguaggio visivo. Il raggio è in pixel, non in DLU.
    pub(super) fn round_rect(&self, rect: Rect, radius: i32, face: u32, edge: u32) {
        unsafe {
            let brush = CreateSolidBrush(face);
            let pen = CreatePen(0, 1, edge);
            let old_brush = SelectObject(self.hdc, brush);
            let old_pen = SelectObject(self.hdc, pen);
            RoundRect(
                self.hdc,
                rect.left,
                rect.top,
                rect.right,
                rect.bottom,
                radius * 2,
                radius * 2,
            );
            SelectObject(self.hdc, old_pen);
            SelectObject(self.hdc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    /// Spicchio di cerchio pieno con il bordo nero: è la forma con cui
    /// l'originale disegna le torte dei rendiconti. Si costruisce con un
    /// ventaglio di punti invece di `Pie`, che ha una direzione dell'arco
    /// diversa da quella delle catture.
    pub(super) fn pie(
        &self,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        start: f64,
        end: f64,
        color: u32,
    ) {
        // Il centro geometrico resta 564,5: spostarlo a 564 per far combaciare
        // la linea delle dodici sposta anche il bordo esterno di un pixel e
        // allarga il diff di tutta la circonferenza.
        // GDI esclude il bordo destro e quello inferiore: per ottenere gli
        // stessi 489 px della cattura il rettangolo passato a `Pie` arriva un
        // pixel più in là, e il centro/raggio seguono quel rettangolo.
        let right = right + 1;
        let bottom = bottom + 1;
        let cx = (left + right) as f64 / 2.0;
        let cy = (top + bottom) as f64 / 2.0;
        let radius = (right - left) as f64 / 2.0;
        // Un giro completo non ha due raggi da tracciare: `Pie` con gli
        // stessi due punti non disegna nulla, quindi si usa l'ellisse.
        let full = (end - start).abs() >= 359.999;
        let point = |degrees: f64| {
            let radians = degrees.to_radians();
            (
                (cx + radius * radians.cos()).round() as i32,
                (cy + radius * radians.sin()).round() as i32,
            )
        };
        let (x1, y1) = point(start);
        let (x2, y2) = point(end);
        unsafe {
            let brush = CreateSolidBrush(color);
            let old = SelectObject(self.hdc, brush);
            let pen = CreatePen(0, 1, SURFACE);
            let old_pen = SelectObject(self.hdc, pen);
            if full {
                Ellipse(self.hdc, left, top, right, bottom);
            } else {
                // GDI percorre l'arco in senso antiorario, mentre le torte
                // dell'originale girano in senso orario: si scambiano i due
                // raggi per riempire lo spicchio giusto.
                Pie(self.hdc, left, top, right, bottom, x2, y2, x1, y1);
            }
            SelectObject(self.hdc, old_pen);
            SelectObject(self.hdc, old);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    /// Casella di espansione con il rettangolo di fuoco puntinato, come
    /// quella della testata «Conti investimenti»: bordo esterno 11x11 a
    /// puntini, faccia bianca e segno meno al centro.
    pub(super) fn expand_box_focus(&self, x: i32, y: i32, collapsed: bool) {
        // Bordo puntinato: un pixel sì e uno no, come il rettangolo di fuoco
        // dell'originale.
        let mut i = 0;
        while i <= 10 {
            self.fill(
                Rect {
                    left: x + i,
                    top: y,
                    right: x + i + 1,
                    bottom: y + 1,
                },
                INK,
            );
            self.fill(
                Rect {
                    left: x + i,
                    top: y + 10,
                    right: x + i + 1,
                    bottom: y + 11,
                },
                INK,
            );
            i += 2;
        }
        for row in [y + 2, y + 4, y + 6, y + 8] {
            self.fill(
                Rect {
                    left: x,
                    top: row,
                    right: x + 1,
                    bottom: row + 1,
                },
                INK,
            );
            self.fill(
                Rect {
                    left: x + 10,
                    top: row,
                    right: x + 11,
                    bottom: row + 1,
                },
                INK,
            );
        }
        self.fill(
            Rect {
                left: x + 1,
                top: y + 1,
                right: x + 10,
                bottom: y + 10,
            },
            WHITE,
        );
        self.hline(x + 1, x + 9, y + 1, INK);
        self.hline(x + 1, x + 9, y + 9, INK);
        self.vline(x + 1, y + 1, y + 9, INK);
        self.vline(x + 9, y + 1, y + 9, INK);
        self.hline(x + 3, x + 7, y + 5, INK);
        if collapsed {
            self.vline(x + 5, y + 3, y + 8, INK);
        }
    }

    /// Casella quadrata con il segno meno (aperta) o più (chiusa).
    pub(super) fn expand_box(&self, x: i32, y: i32, collapsed: bool) {
        // La faccia del controllo è bianca: sul fondo dorato della riga del
        // conto la casella lasciava vedere il crema (la cattura è bianca).
        self.fill(
            Rect {
                left: x + 1,
                top: y + 1,
                right: x + 8,
                bottom: y + 8,
            },
            WHITE,
        );
        self.hline(x, x + 9, y, INK);
        self.hline(x, x + 9, y + 8, INK);
        self.vline(x, y, y + 9, INK);
        self.vline(x + 8, y, y + 9, INK);
        self.hline(x + 2, x + 7, y + 4, INK);
        if collapsed {
            self.vline(x + 4, y + 2, y + 7, INK);
        }
    }

    /// Frecetta della barra di scorrimento: la cattura la vuole larga 8 px e
    /// alta 6, con le righe 2-4-6-6-8-8 e il centro a `cx`. Un triangolo
    /// disegnato con `Polygon` lasciava le righe di 1 px sbagliate.
    /// Freccia della striscia: il disegno dell'originale è un bitmap 10×6 con
    /// i bordi sfumati (nucleo 164, frangia 171..237). Ridisegnarla come un
    /// triangolo pieno di 8 px lasciava 20 px diversi per freccia; il bitmap
    /// è lo stesso che la pagina Pagamenti usa già.
    pub(super) fn scroll_arrow(&self, cx: i32, cy: i32, up: bool) {
        let top = if up { cy - 1 } else { cy - 4 };
        let (art, size) = if up {
            (SCROLL_UP, SCROLL_ARROW_SIZE)
        } else {
            (SCROLL_DOWN, SCROLL_ARROW_SIZE)
        };
        self.blit(cx - size.0 / 2, top, size, art);
    }

    /// Esegue il disegno ritagliato a un rettangolo: è il corpo di un elenco
    /// che scorre sotto la sua intestazione.
    pub(super) fn clipped<T>(&self, rect: Rect, draw: impl FnOnce() -> T) -> T {
        let dc = unsafe { SaveDC(self.hdc) };
        unsafe {
            IntersectClipRect(self.hdc, rect.left, rect.top, rect.right, rect.bottom);
        }
        let out = draw();
        unsafe {
            RestoreDC(self.hdc, dc);
        }
        out
    }
}

// ------------------------------------------------------------ intestazioni

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Right,
}

/// Una cella d'intestazione: etichetta, punto d'appoggio e bordo della cella
/// (serve solo quando l'etichetta va troncata; 0 = nessun limite).
pub(super) struct Head<'a> {
    pub label: &'a str,
    pub x: i32,
    pub edge: i32,
    pub align: Align,
    /// `false` conserva la frangia ClearType a sinistra, per le intestazioni
    /// che nell'originale non sono ritagliate dal bordo del controllo.
    pub clip: bool,
}

impl<'a> Head<'a> {
    pub(super) fn left(label: &'a str, x: i32) -> Self {
        Head {
            label,
            x,
            edge: 0,
            align: Align::Left,
            clip: true,
        }
    }

    pub(super) fn right(label: &'a str, x: i32, edge: i32) -> Self {
        Head {
            label,
            x,
            edge,
            align: Align::Right,
            clip: true,
        }
    }
}

/// Un elenco tabellare: la fascia d'intestazione e, se scorre, il corpo.
/// Le misure sono quelle lette sulla cattura della pagina; qui c'è il modo di
/// disegnarle, non i valori di una pagina in particolare.
pub(super) struct Table {
    pub left: i32,
    pub right: i32,
    /// Fascia piena dell'intestazione, filetto inferiore escluso.
    pub head: Rect,
    /// Quota del filetto inferiore e fine dei separatori di colonna.
    pub rule_end: i32,
    pub rules: &'static [i32],
    pub label_y: i32,
    /// Il filetto superiore cade un pixel sopra la fascia.
    pub top_rule: bool,
    pub face: u32,
    pub edge: u32,
    /// Corpo scorrevole; `None` per gli elenchi che non scorrono.
    pub body: Option<Rect>,
    pub row_h: i32,
}

impl Table {
    /// Fascia d'intestazione: fondo, filetti, separatori di colonna ed
    /// etichette. Il troncamento usa i tre puntini dell'originale.
    pub(super) fn header(&self, c: &Canvas, heads: &[Head]) {
        if self.top_rule {
            c.hline(self.left, self.right, self.head.top - 1, self.edge);
        }
        // La fascia è una scheda arrotondata, non una striscia rettangolare
        // del vecchio gestionale. Le tabelle che non hanno una fascia (il
        // selettore dei rendiconti) restano senza disegno.
        let band = self.head.right > self.head.left && self.head.bottom > self.head.top;
        if band {
            record_geometry("tabella:intestazione", self.head);
        }
        if band && self.face != 0 {
            c.round_rect(self.head, 7, self.face, self.face);
        }
        if band {
            c.hline(self.left, self.right, self.head.bottom, self.edge);
        }
        for (index, head) in heads.iter().enumerate() {
            record_geometry(
                format!("tabella:titolo:{index}"),
                Rect {
                    left: head.x.min(head.edge),
                    top: self.label_y,
                    right: head.x.max(head.edge),
                    bottom: self.label_y + 11,
                },
            );
            let room = match head.align {
                Align::Right => head.x - head.edge,
                Align::Left => head.edge - head.x,
            };
            let shown = if head.edge != 0 {
                c.shorten(head.label, Style::Body, room, "...")
            } else {
                head.label.to_string()
            };
            match head.align {
                // L'intestazione è un controllo: il bordo sinistro taglia la
                // frangia ClearType, come nei pulsanti della barra.
                Align::Left if head.clip => {
                    c.text_clipped(head.x, self.label_y, &shown, Style::Label, MUTED)
                }
                Align::Left => c.text(head.x, self.label_y, &shown, Style::Label, MUTED),
                Align::Right => c.text_right(head.x, self.label_y, &shown, Style::Label, MUTED),
            }
        }

        // I separatori passano sopra alle etichette: nella cattura il pixel in
        // cui «Importo» incrocia il filetto è del filetto, non del carattere.
        for x in self.rules {
            record_geometry(
                format!("tabella:colonna:{x}"),
                Rect {
                    left: *x,
                    top: self.head.top,
                    right: *x + 1,
                    bottom: self.rule_end,
                },
            );
            c.vline(*x, self.head.top, self.rule_end, self.edge);
        }
    }

    /// Le righe visibili con lo scorrimento dato, già ritagliate al corpo.
    pub(super) fn rows(
        &self,
        scroll: i32,
        count: usize,
    ) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let body = self.body;
        let row_h = self.row_h.max(1);
        let scroll = scroll.max(0);
        let first = (scroll / row_h) as usize;
        let offset = scroll % row_h;
        (first..count).filter_map(move |index| {
            let body = body?;
            let top = body.top - offset + (index - first) as i32 * row_h;
            (top < body.bottom).then(|| {
                let rect = Rect {
                    left: body.left,
                    top,
                    right: body.right,
                    bottom: top + row_h,
                };
                record_geometry(format!("tabella:riga:{index}"), rect);
                (index, rect)
            })
        })
    }
}

/// Testo mostrato e lettera di scelta rapida: `&` segna la lettera da
/// sottolineare e non compare; senza, è la prima del testo.
fn mnemonic(label: &str) -> (String, Option<char>) {
    match label.split_once('&') {
        Some((head, rest)) => (format!("{head}{rest}"), rest.chars().next()),
        None => (label.to_string(), label.chars().next()),
    }
}

// -------------------------------------------------------------- cliccabili

#[derive(Clone, Copy)]
pub(super) struct Hit {
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) right: i32,
    pub(super) bottom: i32,
    pub(super) act: Act,
    /// Etichetta del comando, letta dall'audit e dal rapporto dei morti.
    pub(super) label: &'static str,
}

/// Annotazioni del banco di prova del puntatore: con `MONEY_TIP_LOG` attivo
/// ogni etichetta accorciata (`TIP`) e ogni tooltip disegnato (`DRAW`) finisce
/// nel file indicato, che tools/shell_pages.py rilegge dopo aver mosso il
/// puntatore su ogni etichetta.
pub(super) fn tip_log(line: &str) {
    use std::io::Write as _;
    let Some(path) = std::env::var_os("MONEY_TIP_LOG") else {
        return;
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}

/// Banco di prova dei clic: con `MONEY_HIT_LOG` attivo ogni finestra
/// originale annota id del template, id del controllo e rettangolo dipinto.
/// `clickid:<template>:<controllo>` in tools/shell_pages.py legge l'ultima
/// riga e clicca al centro, senza indovinare le coordinate a mano.
pub(super) fn hit_log(line: &str) {
    use std::io::Write as _;
    let Some(path) = std::env::var_os("MONEY_HIT_LOG") else {
        return;
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}

/// Il registro dei rettangoli cliccabili della finestra. Le pagine ci
/// scrivono mentre disegnano; il clic legge l'ultimo che contiene il punto.
#[derive(Default)]
pub(super) struct Hits {
    areas: Vec<Hit>,
    /// Testi completi dei controlli la cui etichetta è stata accorciata.
    /// Il guscio li mostra in un riquadro quando il puntatore ci passa sopra.
    tips: Vec<(Rect, String)>,
}

impl Hits {
    pub(super) fn clear(&mut self) {
        self.areas.clear();
        self.tips.clear();
    }

    pub(super) fn tips(&self) -> &[(Rect, String)] {
        &self.tips
    }

    pub(super) fn add_tip(&mut self, rect: Rect, text: &str) {
        if !text.trim().is_empty() {
            self.tips.push((rect, text.to_string()));
        }
    }

    pub(super) fn tip_at(&self, x: i32, y: i32) -> Option<(Rect, &str)> {
        self.tips
            .iter()
            .rev()
            .find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
            .map(|(r, t)| (*r, t.as_str()))
    }

    /// Il passaggio di puntatore vero (WM_MOUSEMOVE) e il test chiamano
    /// questa: un solo posto decide quale etichetta accorciata è sotto il
    /// puntatore e quale testo intero mostrare.
    pub(super) fn hover_tip(&self, x: i32, y: i32) -> Option<(Rect, String)> {
        self.tip_at(x, y)
            .map(|(rect, text)| (rect, text.to_string()))
    }

    /// Registro in sola lettura: il test di invarianza confronta i rettangoli
    /// cliccabili con quelli misurati prima del restyling.
    pub(super) fn areas(&self) -> &[Hit] {
        &self.areas
    }

    pub(super) fn add(&mut self, left: i32, top: i32, right: i32, bottom: i32, act: Act) {
        let label = act.label();
        self.areas.push(Hit {
            left,
            top,
            right,
            bottom,
            act,
            label,
        });
    }

    /// Aggiunge un'area con un'etichetta più precisa di quella del comando:
    /// serve alle righe e alle celle, dove `Act` è lo stesso per tutte.
    pub(super) fn add_labeled(
        &mut self,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        act: Act,
        label: &'static str,
    ) {
        self.areas.push(Hit {
            left,
            top,
            right,
            bottom,
            act,
            label,
        });
    }

    pub(super) fn all(&self) -> &[Hit] {
        &self.areas
    }

    pub(super) fn at(&self, x: i32, y: i32) -> Option<Act> {
        self.areas
            .iter()
            .rev()
            .find(|h| x >= h.left && x < h.right && y >= h.top && y < h.bottom)
            .map(|h| h.act)
    }

    /// Tiene solo i comandi indicati: un modulo aperto spegne la pagina sotto.
    pub(super) fn retain(&mut self, mut keep: impl FnMut(Act) -> bool) {
        self.areas.retain(|h| keep(h.act));
    }
}

// ------------------------------------------------------------ barra laterale

/// La barra laterale delle aree: striscia, fascia con il nome dell'area,
/// intestazioni di gruppo e collegamenti.
pub(super) struct Sidebar;

impl Sidebar {
    pub(super) fn strip(c: &Canvas, top: i32, bottom: i32, color: u32) {
        c.fill(
            Rect {
                left: 0,
                top,
                right: SIDEBAR_WIDTH,
                bottom,
            },
            color,
        );
    }

    /// Fascia dell'area: rettangolo pieno, nome in bianco e, quando serve, il
    /// triangolo di espansione. La quota del testo è misurata a parte perché
    /// le aree non la scrivono alla stessa altezza.
    pub(super) fn band(c: &Canvas, rect: Rect, color: u32, label: &str, label_y: i32, arrow: bool) {
        // La fascia dell'area è una riga scelta, non una banda colorata: un
        // fondo appena più chiaro del rail e un segno verticale dell'area.
        c.round_rect(
            Rect {
                left: 4,
                top: rect.top + 2,
                right: 140,
                bottom: rect.bottom - 2,
            },
            6,
            RAIL_HOVER,
            RAIL_HOVER,
        );
        c.round_rect(
            Rect {
                left: 6,
                top: rect.top + 6,
                right: 9,
                bottom: rect.bottom - 6,
            },
            2,
            color,
            color,
        );
        if arrow {
            // Triangolo di espansione misurato sulla cattura: nove pixel di
            // base a x 9, una riga per volta, punta a 58.
            for (i, half) in [4, 3, 2, 1, 0].into_iter().enumerate() {
                c.hline(
                    9 + (4 - half),
                    18 - (4 - half),
                    rect.top + 7 + i as i32,
                    SIDEBAR_TEXT,
                );
            }
        }

        // Con il triangolo l'etichetta comincia a 25, senza a 14: il segno
        // dell'area occupa i primi pixel della riga.
        c.text(
            if arrow { 25 } else { 14 },
            label_y,
            label,
            Style::Label,
            SIDEBAR_TEXT,
        );
    }

    /// Intestazione di gruppo: Tahoma 11 in grassetto, come nell'originale
    /// («Operazioni» è largo 60 px, non 51). La lettera di scelta rapida sotto
    /// la prima riga c'è solo dove la cattura la mostra.
    pub(super) fn section(c: &Canvas, y: i32, label: &str, underline: bool) {
        // Le intestazioni sono minuscole maiuscole da sistema: gerarchia
        // senza sottolineature e senza il rumore delle vecchie scelte rapide.
        let _ = underline;
        c.text_clipped(12, y, &label.to_uppercase(), Style::Label, RAIL_MUTED);
    }

    /// Filetto che chiude un gruppo della barra laterale: 124 px da x 10, del
    /// grigio (68,68,68) della cattura, una riga sotto l'intestazione.
    pub(super) fn rule(c: &Canvas, y: i32) {
        c.hline(12, 134, y, RAIL_LINE);
    }

    pub(super) fn link(
        c: &Canvas,
        hits: &mut Hits,
        x: i32,
        y: i32,
        label: &str,
        act: Act,
        arrow: bool,
    ) {
        let x = x.max(10);
        // Il collegamento è un controllo a sé: il testo parte dal suo bordo e
        // non porta la colonna di frangia ClearType a x-1.
        c.text_clipped(x, y, label, Style::Control, SIDEBAR_TEXT);
        if arrow {
            // La freccia è il triangolo di 4x7 px della cattura, alla riga
            // dell'inchiostro più uno: su un collegamento che va a capo sta
            // sotto la prima riga, non sotto la seconda.
            blit_masked(c.hdc(), 134, y + 1, ROW_ARROW_SIZE, ROW_ARROW);
        }
        let width = c.measure(Style::Control, label);
        hits.add(4, y - 4, (x + width + 10).max(140), y + 17, act);
    }
}

// ---------------------------------------------------------- fascia del titolo

/// La fascia del titolo: disegno dell'area, titolo, sottotitolo e pulsanti.
/// È l'unico posto che scrive il titolo della pagina.
pub(super) fn header(shell: &mut Shell, c: &Canvas, client: Rect, title: &str) {
    let area = shell.page.area();
    let color = area.rgb();
    // Testata bianca, con un solo segno del colore dell'area. Il titolo è il
    // punto più forte della gerarchia e il resto della fascia respira.
    let header = Rect {
        left: SIDEBAR_WIDTH + 1,
        top: TOOLBAR_HEIGHT,
        right: client.right,
        bottom: HEADER_BAND_BOTTOM,
    };
    c.fill(header, SURFACE);
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: 0,
            right: SIDEBAR_WIDTH + 3,
            bottom: HEADER_BAND_BOTTOM,
        },
        BORDER,
    );
    // Il colore dell'area sopravvive come barretta accanto al titolo, non come
    // fondo: distingue le aree senza tingere tutto il documento.
    c.round_rect(
        Rect {
            left: 158,
            top: 15,
            right: 162,
            bottom: 50,
        },
        2,
        color,
        color,
    );
    // La riga di chiusura della fascia è l'accento, come il filo in cima alle
    // finestre di dialogo: le due superfici appartengono allo stesso sistema.
    c.hline(header.left, header.right, HEADER_BAND_BOTTOM - 1, ACCENT_LIGHT);
    c.text(172, 15, title, Style::Title, INK);
    // Il sottotitolo vive dentro la fascia, non sopra il contenuto: è una
    // seconda riga della stessa gerarchia, non un'etichetta di pagina.
    let subtitle = shell.page.subtitle().to_string();
    if !subtitle.is_empty() {
        c.text(173, 46, &subtitle, Style::Small, MUTED);
    }
    match shell.page {
        Page::Loans => {
            header_button(shell, c, client, 0, "Nuovo prestito", Act::LoanNew);
            header_button(shell, c, client, 120, "Rettifica rata", Act::LoanAdjust(0));
            header_button(
                shell,
                c,
                client,
                232,
                "Rettifica interessi",
                Act::LoanAdjust(1),
            );
            header_button(shell, c, client, 362, "Rettifica saldo", Act::LoanAdjust(2));
        }
        Page::Invoices => {
            header_button(shell, c, client, 0, "Nuovo soggetto", Act::PartyNew);
            header_button(shell, c, client, 124, "Nuova fattura", Act::InvoiceNew);
        }
        Page::Budget => {
            header_button(shell, c, client, 0, "Imposta budget…", Act::BudgetEdit(0));
            header_button(shell, c, client, 132, "Stampa", Act::PrintPage);
            header_button(shell, c, client, 250, "Budget automatico…", Act::AutoBudget);
        }
        Page::Tools => {
            header_button(shell, c, client, 0, "Apri archivio…", Act::OpenArchive);
            header_button(shell, c, client, 130, "Opzioni…", Act::Options);
        }
        Page::Transactions => {
            header_button(shell, c, client, 0, "Esporta CSV", Act::ExportCsv);
            header_button(shell, c, client, 108, "Nuova operazione", Act::TxNew);
        }
        // I moduli assegni del registro sono operazioni: compaiono solo
        // quando l'utente spunta «Mostra moduli operazione». A riposo il
        // registro resta senza pulsanti, come nella cattura.
        // Nel registro l'originale tiene la casella spuntata ma non mostra i
        // pulsanti dei moduli nella barra: restano disponibili dal menu.
        _ => {}
    }

    // Il rendiconto aperto ha il suo pulsante in alto a destra, misurato
    // sulla cattura: è il modo per tornare al selettore.
    if shell.page == Page::Reports {
        rendiconti::header_action(shell, c, client);
    }
}

fn header_button(
    shell: &mut Shell,
    c: &Canvas,
    client: Rect,
    from_right: i32,
    label: &str,
    act: Act,
) {
    let width = c.measure(Style::Body, label) + 20;
    let right = client.right - 20 - from_right;
    let left = right - width;
    let rect = Rect {
        left,
        top: 22,
        right,
        bottom: 48,
    };
    let hover = shell.hover == Some(act);
    c.round_rect(
        rect,
        7,
        if hover { ACCENT_SOFT } else { SURFACE },
        if hover { ACCENT } else { BORDER },
    );
    c.text_center(
        left,
        right,
        28,
        label,
        Style::Bold,
        ACCENT_DARK,
    );
    shell.hits.add(left, 22, right, 48, act);
}

/// Raccordo fra il crema del titolo e il disegno della fascia: la striscia
/// di 345 colonne è la stessa su tutte le righe della fascia (misurato: riga
/// 21, 40 e 64 identiche), quindi si copia dalla cattura invece di calcolarla.
/// Calcolarla con una rampa lineare lasciava una unità per canale di scarto
/// su metà dei pixel — la tavolozza dell'originale non è lineare — e su ogni
/// pagina erano quasi 7.000 pixel diversi: il 42% del divario dei Pagamenti.
fn header_fade_band(c: &Canvas, strip: &[u8]) {
    for y in TOOLBAR_HEIGHT..HEADER_BAND_BOTTOM {
        c.blit(HEADER_FADE_FROM, y, HEADER_FADE_SIZE, strip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elenco() -> Table {
        Table {
            left: 10,
            right: 100,
            head: Rect::default(),
            rule_end: 0,
            rules: &[],
            label_y: 0,
            top_rule: false,
            face: 0,
            edge: 0,
            body: Some(Rect {
                left: 10,
                top: 20,
                right: 100,
                bottom: 52,
            }),
            row_h: 16,
        }
    }

    #[test]
    fn le_righe_stanno_nel_corpo_e_seguono_lo_scorrimento() {
        let table = elenco();
        let righe: Vec<_> = table.rows(0, 10).collect();
        assert_eq!(righe.len(), 2);
        assert_eq!((righe[0].0, righe[0].1.top), (0, 20));
        // Otto pixel di scorrimento: la prima riga esce per metà dal corpo,
        // l'ultima che comincia dentro la cornice entra.
        let righe: Vec<_> = table.rows(8, 10).collect();
        assert_eq!(righe.len(), 3);
        assert_eq!((righe[0].0, righe[0].1.top), (0, 12));
        assert_eq!((righe[2].0, righe[2].1.top), (2, 44));
        // Un elenco senza corpo non disegna righe.
        let mut senza_corpo = elenco();
        senza_corpo.body = None;
        assert_eq!(senza_corpo.rows(0, 10).count(), 0);
    }

    #[test]
    fn la_lettera_di_scelta_rapida_e_quella_segnata_dalla_e_commerciale() {
        assert_eq!(mnemonic("Nuovo..."), ("Nuovo...".to_string(), Some('N')));
        assert_eq!(
            mnemonic("Mo&difica dettagli"),
            ("Modifica dettagli".to_string(), Some('d'))
        );
        assert_eq!(mnemonic(""), (String::new(), None));
    }

    #[test]
    fn il_raccordo_della_fascia_copre_lo_spazio_fino_al_disegno() {
        // `blit` ignora in silenzio un buffer più corto della misura: una
        // striscia sbagliata lascerebbe una fascia vuota senza errori visibili.
        let fade = (HEADER_FADE_SIZE.0 * HEADER_FADE_SIZE.1 * 4) as usize;
        assert_eq!(HEADER_FADE_SIZE.1, 1);
        assert_eq!(fade, HEADER_FADE_SIZE.0 as usize * 4);

        // Il raccordo finisce dove comincia il disegno: nessuna colonna
        // scoperta fra il crema e la fascia.
        assert_eq!(HEADER_FADE_FROM + HEADER_FADE_SIZE.0, HEADER_ART_X);
    }

    #[test]
    fn vince_il_rettangolo_disegnato_per_ultimo() {
        let mut hits = Hits::default();
        hits.add(0, 0, 10, 10, Act::Back);
        hits.add(2, 2, 8, 8, Act::Forward);
        assert!(matches!(hits.at(5, 5), Some(Act::Forward)));
        assert!(matches!(hits.at(1, 1), Some(Act::Back)));
        assert!(hits.at(20, 20).is_none());
    }
}
