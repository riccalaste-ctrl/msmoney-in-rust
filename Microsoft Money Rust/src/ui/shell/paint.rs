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
const BUTTON_FACE: u32 = 0x00CD_D9DD; // (221,217,205)
const GRAYED_INK: u32 = 0x008E_949E; // (158,148,142)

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

    pub(super) fn text_right(&self, right: i32, y: i32, s: &str, style: Style, color: u32) {
        text_right(self.hdc, self.fonts, right, y, s, style, color);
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
        self.fill(rect, BUTTON_FACE);
        let thickness = if default { 2 } else { 1 };
        for i in 0..thickness {
            self.hline(rect.left + i, rect.right - i, rect.top + i, INK);
            self.hline(rect.left + i, rect.right - i, rect.bottom - 1 - i, INK);
            self.vline(rect.left + i, rect.top + i, rect.bottom - i, INK);
            self.vline(rect.right - 1 - i, rect.top + i, rect.bottom - i, INK);
        }
        let ink = if enabled { INK } else { GRAYED_INK };
        let (shown, letter) = mnemonic(label);
        let text_width = self.measure(Style::Body, &shown);
        let left = rect.left + (rect.right - rect.left - text_width) / 2;
        self.text(left, label_y, &shown, Style::Body, ink);
        if let Some(letter) = letter {
            let before = label.split_once('&').map(|(head, _)| head).unwrap_or("");
            let start = left + self.measure(Style::Body, before);
            let width = self.measure(Style::Body, &letter.to_string());
            self.hline(start, start + width, label_y + 10, ink);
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
        // `rect.bottom` è la riga del bordo inferiore: la casella occupa
        // top..=bottom, come nei 21 px della cattura.
        // Il pulsante con la freccia è largo 18 px, non 19: nella cattura il
        // suo filetto sinistro cade a right-19 e il campo bianco finisce lì.
        self.fill(
            Rect { left: rect.left + 1, top: rect.top + 1, right: rect.right - 18, bottom: rect.bottom },
            WHITE,
        );
        self.fill(
            Rect { left: rect.right - 18, top: rect.top + 1, right: rect.right - 1, bottom: rect.bottom },
            BUTTON_FACE,
        );
        self.hline(rect.left, rect.right, rect.top, INK);
        self.hline(rect.left, rect.right, rect.bottom, INK);
        self.vline(rect.left, rect.top, rect.bottom + 1, INK);
        self.vline(rect.right - 1, rect.top, rect.bottom + 1, INK);
        self.vline(rect.right - 19, rect.top, rect.bottom + 1, INK);
        // La freccia della casella è larga sette pixel e alta quattro, non un
        // triangolo alto: 7, 5, 3, 1 riga.
        let cx = rect.right - 10;
        for (i, half) in [3, 2, 1, 0].into_iter().enumerate() {
            self.hline(cx - half, cx + half + 1, rect.top + 8 + i as i32, INK);
        }
        // Il testo comincia quattro pixel dopo il bordo: la cattura lo vuole a
        // 888 con la casella a 885, non a 889.
        self.text(rect.left + 4, text_y, value, Style::Body, INK);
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

    /// Spicchio di cerchio pieno con il bordo nero: è la forma con cui
    /// l'originale disegna le torte dei rendiconti. Si costruisce con un
    /// ventaglio di punti invece di `Pie`, che ha una direzione dell'arco
    /// diversa da quella delle catture.
    pub(super) fn pie(&self, left: i32, top: i32, right: i32, bottom: i32, start: f64, end: f64, color: u32) {
        // Il centro geometrico resta 564,5: spostarlo a 564 per far combaciare
        // la linea delle dodici sposta anche il bordo esterno di un pixel e
        // allarga il diff di tutta la circonferenza.
        let cx = (left + right) as f64 / 2.0;
        let cy = (top + bottom) as f64 / 2.0;
        let radius = (right - left) as f64 / 2.0;
        let steps = (((end - start).abs() / 2.0).ceil() as usize).max(2);
        let mut points = Vec::with_capacity(steps + 2);
        points.push(Point { x: cx.round() as i32, y: cy.round() as i32 });
        for step in 0..=steps {
            let degrees = start + (end - start) * step as f64 / steps as f64;
            let radians = degrees.to_radians();
            points.push(Point {
                x: (cx + radius * radians.cos()).round() as i32,
                y: (cy + radius * radians.sin()).round() as i32,
            });
        }
        unsafe {
            let brush = CreateSolidBrush(color);
            let old = SelectObject(self.hdc, brush);
            let pen = CreatePen(0, 1, INK);
            let old_pen = SelectObject(self.hdc, pen);
            Polygon(self.hdc, points.as_ptr(), points.len() as i32);
            SelectObject(self.hdc, old_pen);
            SelectObject(self.hdc, old);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    /// Casella quadrata con il segno meno (aperta) o più (chiusa).
    pub(super) fn expand_box(&self, x: i32, y: i32, collapsed: bool) {
        // La faccia del controllo è bianca: sul fondo dorato della riga del
        // conto la casella lasciava vedere il crema (la cattura è bianca).
        self.fill(Rect { left: x + 1, top: y + 1, right: x + 8, bottom: y + 8 }, WHITE);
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
}

impl<'a> Head<'a> {
    pub(super) fn left(label: &'a str, x: i32) -> Self {
        Head { label, x, edge: 0, align: Align::Left }
    }

    pub(super) fn right(label: &'a str, x: i32, edge: i32) -> Self {
        Head { label, x, edge, align: Align::Right }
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
        c.fill(self.head, self.face);
        c.hline(self.left, self.right, self.head.bottom, self.edge);
        for head in heads {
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
                Align::Left => c.text(head.x, self.label_y, &shown, Style::Body, INK),
                Align::Right => c.text_right(head.x, self.label_y, &shown, Style::Body, INK),
            }
        }

        // I separatori passano sopra alle etichette: nella cattura il pixel in
        // cui «Importo» incrocia il filetto è del filetto, non del carattere.
        for x in self.rules {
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
                (
                    index,
                    Rect { left: body.left, top, right: body.right, bottom: top + row_h },
                )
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

/// Il registro dei rettangoli cliccabili della finestra. Le pagine ci
/// scrivono mentre disegnano; il clic legge l'ultimo che contiene il punto.
#[derive(Default)]
pub(super) struct Hits {
    areas: Vec<Hit>,
}

impl Hits {
    pub(super) fn clear(&mut self) {
        self.areas.clear();
    }

    pub(super) fn add(&mut self, left: i32, top: i32, right: i32, bottom: i32, act: Act) {
        let label = act.label();
        self.areas.push(Hit { left, top, right, bottom, act, label });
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
        self.areas.push(Hit { left, top, right, bottom, act, label });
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
        c.fill(Rect { left: 0, top, right: SIDEBAR_WIDTH, bottom }, color);
    }

    /// Fascia dell'area: rettangolo pieno, nome in bianco e, quando serve, il
    /// triangolo di espansione. La quota del testo è misurata a parte perché
    /// le aree non la scrivono alla stessa altezza.
    pub(super) fn band(c: &Canvas, rect: Rect, color: u32, label: &str, label_y: i32, arrow: bool) {
        c.fill(rect, color);
        if arrow {
            // Triangolo di espansione misurato sulla cattura: nove pixel di
            // base a x 9, una riga per volta, punta a 58.
            for (i, half) in [4, 3, 2, 1, 0].into_iter().enumerate() {
                c.hline(9 + (4 - half), 18 - (4 - half), rect.top + 7 + i as i32, SIDEBAR_TEXT);
            }
        }

        // Con il triangolo l'etichetta comincia a 25, senza a 10: sulla
        // cattura il primo pixel d'inchiostro cade a 26 quando c'è la freccia,
        // quindi il punto d'appoggio del testo è uno a sinistra.
        c.text(if arrow { 25 } else { 10 }, label_y, label, Style::Bold, SIDEBAR_TEXT);
        // Nelle aree espandibili l'originale sottolinea la lettera di scelta
        // rapida, una riga sotto l'inchiostro. Le posizioni sono lette sulle
        // catture: Conti x25..31, Rendiconti x77..81 (la «t»),
        // Pianificazione x59..64. Senza la freccia la sottolineatura non c'è.
        if arrow {
            let underline = match label {
                "Conti" => Some((25, 32)),
                "Rendiconti" => Some((77, 82)),
                "Pianificazione" => Some((59, 65)),
                _ => None,
            };
            if let Some((x0, x1)) = underline {
                c.hline(x0, x1, label_y + 10, SIDEBAR_TEXT);
            }
        }
    }

    /// Intestazione di gruppo: Tahoma 11 in grassetto, come nell'originale
    /// («Operazioni» è largo 60 px, non 51). La lettera di scelta rapida sotto
    /// la prima riga c'è solo dove la cattura la mostra.
    pub(super) fn section(c: &Canvas, y: i32, label: &str, underline: bool) {
        c.text(10, y, label, Style::Bold, 0x00B1_B1B1);
        if underline {
            if let Some(first) = label.chars().next() {
                let letter = first.to_string();
                c.hline(10, 10 + c.measure(Style::Bold, &letter), y + 10, 0x00B1_B1B1);
            }
        }
    }

    /// Filetto che chiude un gruppo della barra laterale: 124 px da x 10, del
    /// grigio (68,68,68) della cattura, una riga sotto l'intestazione.
    pub(super) fn rule(c: &Canvas, y: i32) {
        c.hline(10, 134, y, 0x0044_4444);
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
        c.text(x, y, label, Style::Body, SIDEBAR_TEXT);
        if arrow {
            // La freccia è il triangolo di 4x7 px della cattura, alla riga
            // dell'inchiostro più uno: su un collegamento che va a capo sta
            // sotto la prima riga, non sotto la seconda.
            blit_masked(c.hdc(), 134, y + 1, ROW_ARROW_SIZE, ROW_ARROW);
        }
        let width = c.measure(Style::Body, label);
        hits.add(4, y - 3, (x + width + 10).max(140), y + 13, act);
    }
}

// ---------------------------------------------------------- fascia del titolo

/// La fascia del titolo: disegno dell'area, titolo, sottotitolo e pulsanti.
/// È l'unico posto che scrive il titolo della pagina.
pub(super) fn header(shell: &mut Shell, c: &Canvas, client: Rect, title: &str) {
    let area = shell.page.area();
    let color = area.rgb();
    // Il disegno e il suo raccordo viaggiano insieme: la striscia della
    // sfumatura viene dalla stessa cattura dell'area, perché la sua tavolozza
    // non è una rampa lineare e cambia con la tinta dell'area.
    let band = match area {
        // Fatturazione e Pianificazione hanno la stessa testata della
        // Panoramica: la cattura certificata è identica in x>=700.
        Area::Home | Area::Fatturazione | Area::Pianificazione => {
            Some((HEADER_HOME, HEADER_FADE_HOME))
        }
        Area::Conti => Some((HEADER_CONTI, HEADER_FADE_CONTI)),
        Area::Pagamenti => Some((HEADER_PAGAMENTI, HEADER_FADE_PAGAMENTI)),
        Area::Investimenti => Some((HEADER_INVESTIMENTI, HEADER_FADE_INVESTIMENTI)),
        Area::Rendiconti => Some((HEADER_RENDICONTI, HEADER_FADE_RENDICONTI)),
        _ => None,
    };
    let fade = band.map(|(art, strip)| {
        c.blit(HEADER_ART_X, TOOLBAR_HEIGHT, HEADER_ART_SIZE, art);
        strip
    });
    if fade.is_none() {
        header_art(c, client, color);
    }

    // Il titolo lo scriviamo noi: la parte sinistra dell'originale è tinta
    // unita, quindi la fascia resta valida per qualsiasi nome di conto. La
    // fascia comincia a 145, con l'angolo in alto a sinistra arrotondato:
    // la colonna 144 resta grigia sopra la banda e crema da 47 in giù.
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH + 1,
            top: TOOLBAR_HEIGHT,
            right: HEADER_ART_X,
            bottom: HEADER_BAND_BOTTOM,
        },
        CREAM,
    );
    // La colonna 144 è crema dalla riga 28 in giù: la cattura la mostra
    // grigia solo sopra l'angolo della fascia, non fino alla banda dell'area.
    c.fill(
        Rect { left: SIDEBAR_WIDTH, top: 28, right: SIDEBAR_WIDTH + 1, bottom: HEADER_BAND_BOTTOM },
        CREAM,
    );
    // Angolo in alto a sinistra della fascia: la curva letta sulla cattura,
    // una riga per volta (destra esclusa). Prima mancava la riga 20 e le
    // righe 26-27 non arrivavano alla colonna 144.
    for (y, start) in [
        (20, 152),
        (21, 150),
        (22, 148),
        (23, 147),
        (24, 146),
        (25, 146),
        (26, 145),
        (27, 145),
    ] {
        c.hline(SIDEBAR_WIDTH + 1, start, y, TOOLBAR_BG);
    }

    // La sfumatura passa sopra al crema ma sotto al titolo, come
    // nell'originale: il raccordo copre x 355..700, il tratto fra il crema e
    // il disegno.
    if let Some(strip) = fade {
        header_fade_band(c, strip);
    }

    // Titolo 24 px regolare, inchiostro a 34 (misurato su Pagamenti e Conti).
    // I rendiconti aperti lo scrivono in ruggine, come l'originale.
    let title_color = if shell.page == Page::Reports {
        rendiconti::title_color(shell)
    } else {
        color
    };
    c.text(157, 32, title, Style::Title, title_color);
    let subtitle = if shell.page == Page::Home {
        // La Panoramica Base non ha la riga «Conto visualizzato»: la cattura
        // certificata comincia direttamente con le sezioni. Solo la Completa
        // dichiara il conto aperto, come faceva la versione a cinque colonne.
        if shell.app.view_mode == 0 {
            String::new()
        } else {
            shell
                .account
                .and_then(|id| shell.app.accounts.iter().find(|a| a.id == id))
                .map(|a| format!("Conto visualizzato: {}", a.name))
                .unwrap_or_default()
        }
    } else {
        shell.page.subtitle().to_string()
    };
    if !subtitle.is_empty() {
        c.text(158, 73, &subtitle, Style::Body, GRAY);
    }
    match shell.page {
        Page::Loans => {
            header_button(shell, c, client, 0, "Nuovo prestito", Act::LoanNew);
            header_button(shell, c, client, 120, "Rettifica rata", Act::LoanAdjust(0));
            header_button(shell, c, client, 232, "Rettifica interessi", Act::LoanAdjust(1));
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
        Page::Register => {
            header_button(shell, c, client, 0, "Riconcilia", Act::Reconcile);
            header_button(shell, c, client, 90, "Nuova operazione", Act::TxNew);
            // Assegni: nel registro originale erano un comando dell'area, non
            // una voce dei sei menu. Stanno qui, dove l'utente li cerca.
            header_button(shell, c, client, 200, "Assegni…", Act::ChequeSetup);
            header_button(shell, c, client, 290, "Stampa assegni…", Act::PrintCheques);
        }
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
    let width = c.measure(Style::Body, label) + 16;
    let right = client.right - 20 - from_right;
    let left = right - width;
    c.fill(Rect { left, top: 26, right, bottom: 46 }, CREAM);
    c.hline(left, right, 26, HDR_EDGE);
    c.hline(left, right, 45, HDR_EDGE);
    c.hline(left, left + 1, 26, HDR_EDGE);
    c.hline(right - 1, right, 26, HDR_EDGE);
    c.text(left + 8, 30, label, Style::Body, INK);
    shell.hits.add(left, 26, right, 46, act);
}

/// Fascia colorata delle aree diverse da Conti e Panoramica: tinta unita a
/// sinistra, filamenti diagonali a destra, come il disegno dell'originale.
fn header_art(c: &Canvas, client: Rect, color: u32) {
    let right = client.right.max(HEADER_ART_X + 10);
    c.fill(
        Rect { left: HEADER_ART_X, top: TOOLBAR_HEIGHT, right, bottom: HEADER_BAND_BOTTOM },
        color,
    );
    let light = blend(color, WHITE, 0.20);
    let mut x = HEADER_ART_X - 60;
    while x < right {
        let pen = unsafe { CreatePen(0, 1, light) };
        unsafe {
            let old = SelectObject(c.hdc, pen);
            MoveToEx(c.hdc, x, HEADER_BAND_BOTTOM - 1, std::ptr::null_mut());
            LineTo(c.hdc, x + 54, TOOLBAR_HEIGHT);
            SelectObject(c.hdc, old);
            DeleteObject(pen);
        }
        x += 4;
    }
    header_fade(c, &vec![color; HEADER_ART_SIZE.1 as usize]);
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

/// Raccordo calcolato, per le aree che non hanno un disegno da cui copiarlo:
/// una rampa dal crema al colore dell'area, riga per riga.
fn header_fade(c: &Canvas, edge: &[u32]) {
    let span = (HEADER_ART_X - HEADER_FADE_FROM) as f32;
    let rows = edge.len().min(HEADER_ART_SIZE.1 as usize);
    for (y, color) in edge.iter().take(rows).enumerate() {
        let top = TOOLBAR_HEIGHT + y as i32;
        let mut x = HEADER_FADE_FROM;
        while x < HEADER_ART_X {
            let tone = blend(*color, CREAM, (HEADER_ART_X - x) as f32 / span);
            c.fill(Rect { left: x, top, right: x + 1, bottom: top + 1 }, tone);
            x += 1;
        }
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
            body: Some(Rect { left: 10, top: 20, right: 100, bottom: 52 }),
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
    fn la_striscia_del_raccordo_e_il_disegno_hanno_i_byte_della_fascia() {
        // `blit` ignora in silenzio un buffer più corto della misura: una
        // striscia sbagliata lascerebbe una fascia vuota senza errori visibili.
        let fade = (HEADER_FADE_SIZE.0 * HEADER_FADE_SIZE.1 * 4) as usize;
        let art = (HEADER_ART_SIZE.0 * HEADER_ART_SIZE.1 * 4) as usize;
        for strip in [
            HEADER_FADE_HOME,
            HEADER_FADE_CONTI,
            HEADER_FADE_PAGAMENTI,
            HEADER_FADE_INVESTIMENTI,
            HEADER_FADE_RENDICONTI,
        ] {
            assert_eq!(strip.len(), fade);
        }
        for image in [
            HEADER_HOME,
            HEADER_CONTI,
            HEADER_PAGAMENTI,
            HEADER_INVESTIMENTI,
            HEADER_RENDICONTI,
        ] {
            assert_eq!(image.len(), art);
        }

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
