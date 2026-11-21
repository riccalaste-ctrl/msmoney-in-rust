//! pdf.rs — generatore PDF minimale (PDF 1.4, A4 verticale).
//!
//! Serve a stampare rendiconti, registri IVA e fatture senza dipendenze
//! esterne, né componenti Microsoft o motori di stampa del 1999. Il documento
//! usa i font base Helvetica e Helvetica-Bold con codifica WinAnsi, pagine
//! multiple, tabelle semplici e xref corretta.
//!
//! Tutti i contenuti sono deterministici: nessun timestamp o identificativo
//! casuale, così i test possono confrontare la struttura del file.

use std::fmt::Write as _;
use std::io::Write as _;

const PAGE_WIDTH: f32 = 595.0;
const PAGE_HEIGHT: f32 = 842.0;
const MARGIN: f32 = 42.0;

/// Documento PDF in costruzione.
pub struct PdfDoc {
    title: String,
    /// Contenuto testuale di ogni pagina (già in coordinate PDF).
    pages: Vec<String>,
    /// Coordinata verticale corrente (origine in basso a sinistra).
    y: f32,
    /// Larghezza del foglio in punti (A4 verticale per impostazione predefinita).
    width: f32,
    /// Altezza del foglio in punti.
    height: f32,
    /// Margine sinistro/destro/inferiore in punti.
    margin: f32,
    /// Etichetta del piè di pagina: se presente, ogni pagina riceve
    /// «etichetta — Pagina N di M». È ciò che rende leggibile un registro
    /// stampato su più fogli, come nell'originale.
    footer: Option<String>,
}

impl PdfDoc {
    /// Geometria del foglio A4 verticale, in punti PDF (1 pt = 1/72 di pollice).
    pub const WIDTH: f32 = PAGE_WIDTH;
    pub const HEIGHT: f32 = PAGE_HEIGHT;
    pub const MARGIN: f32 = MARGIN;

    pub fn new(title: &str) -> Self {
        PdfDoc {
            title: sanitize_metadata(title),
            pages: vec![String::new()],
            y: PAGE_HEIGHT - MARGIN,
            width: PAGE_WIDTH,
            height: PAGE_HEIGHT,
            margin: MARGIN,
            footer: None,
        }
    }

    /// Attiva la numerazione delle pagine con l'etichetta indicata.
    pub fn set_footer(&mut self, label: &str) {
        self.footer = Some(sanitize_metadata(label));
    }

    /// Cambia formato e margini del foglio: è ciò che rende effettiva la voce
    /// "Imposta stampante" del menu File. Va chiamato subito dopo `new`.
    pub fn set_page(&mut self, width: f32, height: f32, margin: f32) {
        self.width = width.clamp(200.0, 2000.0);
        self.height = height.clamp(200.0, 2000.0);
        self.margin = margin.clamp(0.0, 150.0);
        self.y = self.height - self.margin;
    }

    fn content_width(&self) -> f32 {
        (self.width - self.margin * 2.0).max(80.0)
    }

    fn page(&mut self) -> &mut String {
        self.pages.last_mut().expect("almeno una pagina")
    }

    fn new_page(&mut self) {
        self.pages.push(String::new());
        self.y = self.height - self.margin;
    }

    /// Garantisce che ci sia spazio per `height` punti; altrimenti nuova pagina.
    fn ensure(&mut self, height: f32) {
        if self.y - height < self.margin {
            self.new_page();
        }
    }

    fn draw_line(&mut self, text: &str, font: &str, size: f32) {
        let escaped = escape_text(text);
        let x = self.margin;
        let y = self.y;
        let page = self.page();
        let _ = write!(
            page,
            "0 g BT /{font} {size} Tf {x:.2} {y:.2} Td ({escaped}) Tj ET\n"
        );
        self.y -= size * 1.4;
    }

    pub fn heading(&mut self, text: &str) {
        self.ensure(30.0);
        self.y -= 4.0;
        self.draw_line(text, "F2", 16.0);
        self.y -= 4.0;
    }

    pub fn text(&mut self, text: &str) {
        let width = self.content_width();
        for line in wrap(text, 10.0, width) {
            self.ensure(16.0);
            self.draw_line(&line, "F1", 10.0);
        }
    }

    pub fn small(&mut self, text: &str) {
        let width = self.content_width();
        for line in wrap(text, 8.0, width) {
            self.ensure(13.0);
            self.draw_line(&line, "F1", 8.0);
        }
    }

    pub fn space(&mut self, points: f32) {
        self.y -= points.max(0.0);
        if self.y < self.margin {
            self.new_page();
        }
    }

    /// Riga tabellare: prima colonna a sinistra, le altre allineate a destra.
    pub fn row(&mut self, cols: &[String], widths: &[f32]) {
        self.ensure(16.0);
        let size = 9.0;
        let mut x = self.margin;
        let mut line = String::new();
        for (i, col) in cols.iter().enumerate() {
            let width = widths.get(i).copied().unwrap_or(80.0);
            let text = truncate_to_width(col, size, width, i > 0);
            let draw_x = if i == 0 {
                x
            } else {
                x + width - text_width(&text, size)
            };
            let _ = write!(
                line,
                "BT /F1 {size} Tf {draw_x:.2} {:.2} Td ({}) Tj ET\n",
                self.y,
                escape_text(&text)
            );
            x += width;
        }
        self.page().push_str(&line);
        self.y -= 14.0;
    }

    pub fn separator(&mut self) {
        self.ensure(8.0);
        let y = self.y;
        let (left, right) = (self.margin, self.width - self.margin);
        let page = self.page();
        let _ = write!(
            page,
            "0.55 0.55 0.55 RG 0.5 w {left:.2} {y:.2} m {right:.2} {y:.2} l S\n"
        );
        self.y -= 6.0;
    }

    // ------------------------------------------------------ disegno assoluto

    /// Posizione verticale corrente (origine in basso a sinistra).
    pub fn cursor(&self) -> f32 {
        self.y
    }

    pub fn set_cursor(&mut self, y: f32) {
        self.y = y;
    }

    /// Testo in una posizione assoluta; non muove il cursore.
    pub fn at(&mut self, x: f32, y: f32, text: &str, bold: bool, size: f32) {
        let font = if bold { "F2" } else { "F1" };
        let escaped = escape_text(text);
        let page = self.page();
        let _ = write!(
            page,
            "0 g BT /{font} {size} Tf {x:.2} {y:.2} Td ({escaped}) Tj ET\n"
        );
    }

    /// Testo allineato al bordo destro.
    pub fn right(&mut self, x_right: f32, y: f32, text: &str, bold: bool, size: f32) {
        let width = text_width(text, size);
        self.at(x_right - width, y, text, bold, size);
    }

    /// Rettangolo pieno (grigio 0..1) usato per bande e intestazioni.
    pub fn band(&mut self, x: f32, y: f32, width: f32, height: f32, gray: f32) {
        let page = self.page();
        let _ = write!(
            page,
            "{gray:.3} {gray:.3} {gray:.3} rg {x:.2} {y:.2} {width:.2} {height:.2} re f\n"
        );
    }

    /// Rettangolo con solo bordo.
    pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, gray: f32, lw: f32) {
        let page = self.page();
        let _ = write!(
            page,
            "{gray:.3} {gray:.3} {gray:.3} RG {lw:.2} w {x:.2} {y:.2} {width:.2} {height:.2} re S\n"
        );
    }

    /// Segmento orizzontale o verticale.
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, gray: f32, lw: f32) {
        let page = self.page();
        let _ = write!(
            page,
            "{gray:.3} {gray:.3} {gray:.3} RG {lw:.2} w {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"
        );
    }

    pub fn page_break(&mut self) {
        self.new_page();
    }

    /// Numero di pagine costruite finora: è ciò che la finestra di stampa
    /// mostra come limite dell'intervallo «Da / A».
    pub fn page_count(&self) -> usize {
        self.pages.len().max(1)
    }

    /// Tiene solo le pagine `from..=to` (1-based): rende effettiva la scelta
    /// «Pagine» della finestra di stampa.
    pub fn keep_pages(&mut self, from: usize, to: usize) {
        if self.pages.is_empty() {
            return;
        }
        let last = self.pages.len();
        let from = from.clamp(1, last);
        let to = to.clamp(from, last);
        self.pages = self.pages[from - 1..to].to_vec();
    }

    /// Costruisce il file PDF completo con xref e trailer.
    pub fn finish(&mut self) -> Vec<u8> {
        if self.pages.is_empty() {
            self.pages.push(String::new());
        }
        // Il piè di pagina si aggiunge quando il numero di pagine è definitivo:
        // così «Pagina N di M» non può mentire su un documento lungo.
        if let Some(label) = self.footer.clone() {
            let total = self.pages.len();
            let (width, margin) = (self.width, self.margin);
            for (i, page) in self.pages.iter_mut().enumerate() {
                let text = format!("{label} — Pagina {} di {total}", i + 1);
                let x = width - margin - text_width(&text, 7.5);
                let y = (margin * 0.42).max(10.0);
                let _ = write!(
                    page,
                    "0.45 0.45 0.45 rg BT /F1 7.5 Tf {x:.2} {y:.2} Td ({}) Tj ET\n",
                    escape_text(&text)
                );
            }
        }
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

        let page_count = self.pages.len();
        let mut offsets: Vec<(usize, usize)> = Vec::new(); // (numero, offset)

        // 1 catalogo, 2 albero pagine, 3/4 font, poi coppie pagina/contenuto.
        let mut objects: Vec<(usize, String)> = Vec::new();
        objects.push((
            1,
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        ));
        let kids: Vec<String> = (0..page_count)
            .map(|i| format!("{} 0 R", 5 + i * 2))
            .collect();
        objects.push((
            2,
            format!(
                "<< /Type /Pages /Kids [{}] /Count {page_count} >>",
                kids.join(" ")
            ),
        ));
        objects.push((
            3,
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .to_string(),
        ));
        objects.push((
            4,
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
                .to_string(),
        ));

        for (i, page) in self.pages.iter().enumerate() {
            let page_obj = 5 + i * 2;
            let content_obj = page_obj + 1;
            objects.push((
                page_obj,
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.0} {:.0}] \
                     /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_obj} 0 R >>",
                    self.width,
                    self.height
                ),
            ));
            // Il contenuto è già stato convertito in WinAnsi ed escapato da
            // `escape_text`: una seconda conversione trasformerebbe i byte
            // 0x80-0xFF (€, —) nel carattere di sostituzione.
            let content = page.clone();
            objects.push((
                content_obj,
                format!(
                    "<< /Length {} >>\nstream\n{}\nendstream",
                    content.len(),
                    content
                ),
            ));
        }

        for (number, body) in &objects {
            offsets.push((*number, out.len()));
            let _ = write!(&mut out, "{number} 0 obj\n{body}\nendobj\n");
        }

        let xref_at = out.len();
        let _ = write!(&mut out, "xref\n0 {}\n", objects.len() + 1);
        out.extend_from_slice(b"0000000000 65535 f \n");
        for number in 1..=objects.len() {
            let offset = offsets
                .iter()
                .find(|(n, _)| *n == number)
                .map(|(_, o)| *o)
                .unwrap_or(0);
            let _ = write!(&mut out, "{offset:010} 00000 n \n");
        }
        let _ = write!(
            &mut out,
            "trailer\n<< /Size {} /Root 1 0 R /Info << /Title ({}) /Producer (Cifra) >> >>\nstartxref\n{xref_at}\n%%EOF\n",
            objects.len() + 1,
            escape_text(&self.title)
        );
        out
    }

    pub fn save(&mut self, path: impl AsRef<std::path::Path>) -> anyhow::Result<()> {
        let bytes = self.finish();
        std::fs::write(path, bytes)?;
        Ok(())
    }
}

/// Spezza un testo in righe che stanno nella larghezza indicata.
pub fn wrap(text: &str, size: f32, max_width: f32) -> Vec<String> {
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if text_width(&candidate, size) > max_width && !line.is_empty() {
                out.push(line);
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        out.push(line);
    }
    out
}

/// Larghezza approssimata del testo (sufficiente per l'impaginazione).
fn text_width(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|c| match c {
            'i' | 'l' | 'j' | 'I' | '.' | ',' | ':' | ';' | '!' | '\'' | '|' => 0.28,
            'm' | 'w' | 'M' | 'W' => 0.82,
            ' ' => 0.28,
            c if c.is_uppercase() => 0.66,
            _ => 0.5,
        })
        .sum::<f32>()
        * size
}

pub fn truncate_to_width(text: &str, size: f32, width: f32, from_right: bool) -> String {
    if text_width(text, size) <= width {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() && text_width(&chars.iter().collect::<String>(), size) > width - 4.0 {
        if from_right {
            chars.remove(0);
        } else {
            chars.pop();
        }
    }
    let mut out: String = chars.into_iter().collect();
    if from_right {
        out.insert(0, '…');
    } else {
        out.push('…');
    }
    out
}

/// Converte i caratteri tipografici italiani nei byte WinAnsi corrispondenti.
fn winansi_char(c: char) -> char {
    match c {
        '€' => '\u{80}',
        '‚' => '\u{82}',
        'ƒ' => '\u{83}',
        '„' => '\u{84}',
        '…' => '\u{85}',
        '†' => '\u{86}',
        '‡' => '\u{87}',
        'ˆ' => '\u{88}',
        '‰' => '\u{89}',
        'Š' => '\u{8a}',
        '‹' => '\u{8b}',
        '‘' => '\u{91}',
        '’' => '\u{92}',
        '“' => '\u{93}',
        '”' => '\u{94}',
        '•' => '\u{95}',
        '·' => '\u{b7}',
        '–' => '\u{96}',
        '—' => '\u{97}',
        '™' => '\u{99}',
        '›' => '\u{9b}',
        'Œ' => '\u{8c}',
        'œ' => '\u{9c}',
        'š' => '\u{9a}',
        '§' => '\u{a7}',
        '°' => '\u{b0}',
        'À' => '\u{c0}',
        'Á' => '\u{c1}',
        'Â' => '\u{c2}',
        'Ã' => '\u{c3}',
        'Ä' => '\u{c4}',
        'Å' => '\u{c5}',
        'Æ' => '\u{c6}',
        'Ç' => '\u{c7}',
        'È' => '\u{c8}',
        'É' => '\u{c9}',
        'Ê' => '\u{ca}',
        'Ë' => '\u{cb}',
        'Ì' => '\u{cc}',
        'Í' => '\u{cd}',
        'Î' => '\u{ce}',
        'Ï' => '\u{cf}',
        'Ð' => '\u{d0}',
        'Ñ' => '\u{d1}',
        'Ò' => '\u{d2}',
        'Ó' => '\u{d3}',
        'Ô' => '\u{d4}',
        'Õ' => '\u{d5}',
        'Ö' => '\u{d6}',
        '×' => '\u{d7}',
        'Ø' => '\u{d8}',
        'Ù' => '\u{d9}',
        'Ú' => '\u{da}',
        'Û' => '\u{db}',
        'Ü' => '\u{dc}',
        'Ý' => '\u{dd}',
        'Þ' => '\u{de}',
        'ß' => '\u{df}',
        'à' => '\u{e0}',
        'á' => '\u{e1}',
        'â' => '\u{e2}',
        'ã' => '\u{e3}',
        'ä' => '\u{e4}',
        'å' => '\u{e5}',
        'æ' => '\u{e6}',
        'ç' => '\u{e7}',
        'è' => '\u{e8}',
        'é' => '\u{e9}',
        'ê' => '\u{ea}',
        'ë' => '\u{eb}',
        'ì' => '\u{ec}',
        'í' => '\u{ed}',
        'î' => '\u{ee}',
        'ï' => '\u{ef}',
        'ð' => '\u{f0}',
        'ñ' => '\u{f1}',
        'ò' => '\u{f2}',
        'ó' => '\u{f3}',
        'ô' => '\u{f4}',
        'õ' => '\u{f5}',
        'ö' => '\u{f6}',
        '÷' => '\u{f7}',
        'ø' => '\u{f8}',
        'ù' => '\u{f9}',
        'ú' => '\u{fa}',
        'û' => '\u{fb}',
        'ü' => '\u{fc}',
        'ý' => '\u{fd}',
        'þ' => '\u{fe}',
        'ÿ' => '\u{ff}',
        'Ÿ' => '\u{9f}',
        c if c.is_ascii() => c,
        _ => '?',
    }
}

fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match winansi_char(c) {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if (c as u32) < 32 || (c as u32) > 126 => {
                // La stringa PDF è una sequenza di byte WinAnsi: i caratteri
                // accentati vanno scritti in ottale, non in UTF-8.
                if (c as u32) <= 255 {
                    let _ = write!(out, "\\{:03o}", c as u32);
                } else {
                    out.push('?');
                }
            }
            c => out.push(c),
        }
    }
    out
}

fn sanitize_metadata(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_pages_tiene_solo_l_intervallo() {
        let mut doc = PdfDoc::new("Prova");
        doc.text("pagina 1");
        doc.page_break();
        doc.text("pagina 2");
        doc.page_break();
        doc.text("pagina 3");
        assert_eq!(doc.page_count(), 3);
        doc.keep_pages(2, 3);
        assert_eq!(doc.page_count(), 2);
        let bytes = doc.finish();
        assert!(bytes.starts_with(b"%PDF-1.4"));
    }

    #[test]
    fn struttura_pdf_valida() {
        let mut doc = PdfDoc::new("Prova");
        doc.heading("Rendiconto");
        doc.text("Contenuto di prova");
        let bytes = doc.finish();
        assert!(bytes.starts_with(b"%PDF-1.4"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.ends_with("%%EOF\n"));
        let marker = text.rfind("startxref").unwrap();
        let offset: usize = text[marker + "startxref".len()..]
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(&bytes[offset..offset + 4], b"xref");
        assert!(text.contains("/Type /Page"));
    }

    #[test]
    fn contenuto_lungo_crea_piu_pagine() {
        let mut doc = PdfDoc::new("Lungo");
        for i in 0..120 {
            doc.text(&format!("Riga numero {i} del documento di prova"));
        }
        let text = String::from_utf8_lossy(&doc.finish()).to_string();
        assert!(text.contains("/Count 2") || text.contains("/Count 3"));
    }

    #[test]
    fn accenti_e_parentesi() {
        let mut doc = PdfDoc::new("Città");
        doc.text("Città (perché) — € 1.234,56 °");
        let text = String::from_utf8_lossy(&doc.finish()).to_string();
        assert!(text.contains("Citt\\340"));
        assert!(text.contains("\\(perch\\351\\)"));
        assert!(text.contains("\\200"));
        assert!(text.contains("\\260"));
    }

    #[test]
    fn numerazione_delle_pagine() {
        let mut doc = PdfDoc::new("Registro");
        doc.set_footer("Registro");
        for i in 0..60 {
            doc.text(&format!("Riga {i}"));
        }
        let text = String::from_utf8_lossy(&doc.finish()).to_string();
        // Con 120 righe il documento supera una pagina: il piè di pagina deve
        // dichiarare il totale esatto su ogni foglio.
        assert!(text.contains("Pagina 1 di 2"), "manca il piè di pagina");
        assert!(text.contains("Pagina 2 di 2"), "manca la seconda pagina");
    }

    #[test]
    fn righe_tabellari_e_separatore() {
        let mut doc = PdfDoc::new("Tabella");
        doc.row(
            &["Descrizione".into(), "Importo".into()],
            &[300.0, 100.0],
        );
        doc.separator();
        doc.row(&["Consulenza".into(), "1.000,00".into()], &[300.0, 100.0]);
        let text = String::from_utf8_lossy(&doc.finish()).to_string();
        assert!(text.contains("Descrizione"));
        assert!(text.contains("Consulenza"));
        assert!(text.contains(" l S"));
    }
}
