//! Esportazione: CSV (universale) e PDF stampabile (DOMAIN §12, ARCHITECTURE §9).
//!
//! Il PDF è generato senza dipendenze esterne: font base Helvetica, A4,
//! codifica WinAnsi per le lettere accentate e il simbolo dell'euro. Il file
//! contiene sempre la dichiarazione «stima di supporto» quando riguarda il fisco.

#![forbid(unsafe_code)]

use std::fmt::Write as _;
use thiserror::Error;

/// Errori di esportazione.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ReportError {
    #[error("report vuoto")]
    Empty,
    #[error("tabella senza colonne")]
    NoColumns,
}

/// Allineamento di una colonna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
}

/// Tabella semplice, con intestazioni e celle già formattate in italiano.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub columns: Vec<String>,
    pub align: Vec<Align>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(columns: &[&str]) -> Self {
        Self {
            columns: columns.iter().map(|column| (*column).to_string()).collect(),
            align: vec![Align::Left; columns.len()],
            rows: Vec::new(),
        }
    }

    pub fn right(mut self, indexes: &[usize]) -> Self {
        for index in indexes {
            if let Some(align) = self.align.get_mut(*index) {
                *align = Align::Right;
            }
        }
        self
    }

    pub fn push(&mut self, row: &[&str]) {
        self.rows
            .push(row.iter().map(|cell| (*cell).to_string()).collect());
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Sezione del report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heading: String,
    pub paragraphs: Vec<String>,
    pub table: Option<Table>,
    pub note: Option<String>,
}

impl Section {
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            paragraphs: Vec::new(),
            table: None,
            note: None,
        }
    }

    pub fn paragraph(mut self, text: impl Into<String>) -> Self {
        self.paragraphs.push(text.into());
        self
    }

    pub fn table(mut self, table: Table) -> Self {
        self.table = Some(table);
        self
    }

    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.note = Some(text.into());
        self
    }
}

/// Documento esportabile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub title: String,
    pub subtitle: String,
    /// Es. «Generato il 02/12/2026 · Dati locali».
    pub footer: String,
    pub sections: Vec<Section>,
}

impl Report {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: String::new(),
            footer: "Generato da Cifra · dati locali".into(),
            sections: Vec::new(),
        }
    }

    pub fn section(mut self, section: Section) -> Self {
        self.sections.push(section);
        self
    }
}

fn escape_csv(text: &str) -> String {
    if text.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

/// CSV con separatore `;`, BOM UTF-8 e CRLF: si apre correttamente in Excel
/// italiano senza passaggi di importazione.
pub fn to_csv(table: &Table) -> Result<Vec<u8>, ReportError> {
    if table.columns.is_empty() {
        return Err(ReportError::NoColumns);
    }
    let mut out = String::from("\u{feff}");
    let header = table
        .columns
        .iter()
        .map(|column| escape_csv(column))
        .collect::<Vec<_>>()
        .join(";");
    let _ = writeln!(out, "{header}\r");
    for row in &table.rows {
        let line = row
            .iter()
            .map(|cell| escape_csv(cell))
            .collect::<Vec<_>>()
            .join(";");
        let _ = writeln!(out, "{line}\r");
    }
    Ok(out.into_bytes())
}

// --- PDF -------------------------------------------------------------------

const PAGE_WIDTH: f64 = 595.28;
const PAGE_HEIGHT: f64 = 841.89;
const MARGIN: f64 = 56.0;
const BODY_SIZE: f64 = 10.5;
const LINE: f64 = 14.5;
const SMALL: f64 = 8.5;

fn encode_text(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        let byte = match ch {
            '€' => 0x80,
            '\u{2013}' | '\u{2014}' => b'-',
            '\u{2019}' => b'\'',
            '\u{201c}' | '\u{201d}' => b'"',
            ch if (ch as u32) < 256 => ch as u32 as u8,
            _ => b'?',
        };
        out.push(byte);
    }
    out
}

fn escape_pdf(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for byte in encode_text(text) {
        match byte {
            b'(' | b')' | b'\\' => {
                out.push(b'\\');
                out.push(byte);
            }
            _ => out.push(byte),
        }
    }
    out
}

fn text_width(text: &str, size: f64) -> f64 {
    // Stima per Helvetica: sufficiente per andare a capo senza uscire dal foglio.
    text.chars().count() as f64 * size * 0.52
}

fn wrap(text: &str, size: f64, max_width: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if text_width(&candidate, size) > max_width && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current = word.to_string();
            } else {
                current = candidate;
            }
        }
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

struct Page {
    ops: Vec<u8>,
    y: f64,
}

impl Page {
    fn new() -> Self {
        Self {
            ops: Vec::new(),
            y: PAGE_HEIGHT - MARGIN,
        }
    }

    fn text(&mut self, x: f64, y: f64, size: f64, font: &str, text: &str) {
        if text.is_empty() {
            return;
        }
        let command = format!("BT /{font} {size} Tf 0.08 0.12 0.12 rg {x:.2} {y:.2} Td (");
        self.ops.extend_from_slice(command.as_bytes());
        self.ops.extend(escape_pdf(text));
        self.ops.extend_from_slice(b") Tj ET\n");
    }

    fn rule(&mut self, y: f64) {
        let command = format!(
            "0.82 0.82 0.80 RG 0.7 w {MARGIN:.2} {y:.2} m {:.2} {y:.2} l S\n",
            PAGE_WIDTH - MARGIN
        );
        self.ops.extend_from_slice(command.as_bytes());
    }
}

/// Accumulatore di pagine con gestione automatica delle interruzioni.
struct Doc {
    pages: Vec<Page>,
}

impl Doc {
    fn new() -> Self {
        Self {
            pages: vec![Page::new()],
        }
    }

    fn ensure(&mut self, needed: f64) {
        let needs_page = self
            .pages
            .last()
            .map(|page| page.y - needed < MARGIN)
            .unwrap_or(true);
        if needs_page {
            self.pages.push(Page::new());
        }
    }

    fn put(&mut self, x: f64, size: f64, font: &str, text: &str) {
        if let Some(page) = self.pages.last_mut() {
            let y = page.y;
            page.text(x, y, size, font, text);
        }
    }

    fn advance(&mut self, delta: f64) {
        if let Some(page) = self.pages.last_mut() {
            page.y -= delta;
        }
    }

    fn rule(&mut self) {
        if let Some(page) = self.pages.last_mut() {
            let y = page.y;
            page.rule(y);
        }
    }
}

fn build_content(report: &Report) -> Result<Vec<Vec<u8>>, ReportError> {
    if report.sections.is_empty() {
        return Err(ReportError::Empty);
    }
    let mut doc = Doc::new();
    let content_width = PAGE_WIDTH - 2.0 * MARGIN;

    doc.advance(18.0);
    doc.put(MARGIN, 20.0, "F2", &report.title);
    doc.advance(22.0);
    if !report.subtitle.is_empty() {
        doc.put(MARGIN, 10.5, "F1", &report.subtitle);
        doc.advance(18.0);
    }
    doc.rule();
    doc.advance(14.0);

    for section in &report.sections {
        doc.ensure(40.0);
        doc.advance(6.0);
        doc.put(MARGIN, 13.0, "F2", &section.heading);
        doc.advance(16.0);

        for paragraph in &section.paragraphs {
            for line in wrap(paragraph, BODY_SIZE, content_width) {
                doc.ensure(LINE);
                doc.put(MARGIN, BODY_SIZE, "F1", &line);
                doc.advance(LINE);
            }
            doc.advance(3.0);
        }

        if let Some(table) = &section.table {
            if table.columns.is_empty() {
                return Err(ReportError::NoColumns);
            }
            let column_width = content_width / table.columns.len() as f64;
            doc.ensure(LINE + 6.0);
            for (index, column) in table.columns.iter().enumerate() {
                let x = MARGIN + index as f64 * column_width;
                doc.put(x, SMALL + 0.5, "F2", column);
            }
            doc.advance(4.0);
            doc.rule();
            doc.advance(11.0);
            for row in &table.rows {
                doc.ensure(LINE);
                for (index, cell) in row.iter().enumerate() {
                    let x = MARGIN + index as f64 * column_width;
                    let clipped: String = if text_width(cell, SMALL) > column_width - 6.0 {
                        let max = ((column_width - 6.0) / (SMALL * 0.52)) as usize;
                        let mut short: String = cell.chars().take(max.saturating_sub(1)).collect();
                        short.push('…');
                        short
                    } else {
                        cell.clone()
                    };
                    let offset = if table.align.get(index) == Some(&Align::Right) {
                        (column_width - 6.0 - text_width(&clipped, SMALL)).max(0.0)
                    } else {
                        0.0
                    };
                    doc.put(x + offset, SMALL, "F1", &clipped);
                }
                doc.advance(LINE - 1.0);
            }
            doc.advance(6.0);
        }

        if let Some(note) = &section.note {
            for line in wrap(note, SMALL, content_width) {
                doc.ensure(LINE);
                doc.put(MARGIN, SMALL, "F1", &line);
                doc.advance(LINE);
            }
            doc.advance(4.0);
        }
    }

    let total = doc.pages.len();
    for (index, page) in doc.pages.iter_mut().enumerate() {
        let label = format!("{} · pagina {} di {total}", report.footer, index + 1);
        page.text(MARGIN, MARGIN - 18.0, SMALL, "F1", &label);
    }

    Ok(doc.pages.into_iter().map(|page| page.ops).collect())
}

fn push_object(objects: &mut Vec<Vec<u8>>, body: Vec<u8>) {
    objects.push(body);
}

/// Rende il report in PDF (A4, testi in italiano, nessuna dipendenza esterna).
pub fn render_pdf(report: &Report) -> Result<Vec<u8>, ReportError> {
    let contents = build_content(report)?;
    let page_count = contents.len();

    let mut objects: Vec<Vec<u8>> = Vec::new();
    // 1 catalogo, 2 pagine, 3 Helvetica, 4 Helvetica-Bold.
    push_object(&mut objects, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..page_count)
        .map(|index| format!("{} 0 R", 5 + index * 2))
        .collect();
    push_object(
        &mut objects,
        format!(
            "<< /Type /Pages /Kids [{}] /Count {page_count} >>",
            kids.join(" ")
        )
        .into_bytes(),
    );
    push_object(
        &mut objects,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    push_object(
        &mut objects,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    for (index, content) in contents.iter().enumerate() {
        let page_id = 5 + index * 2;
        let content_id = page_id + 1;
        push_object(
            &mut objects,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH:.2} {PAGE_HEIGHT:.2}] \
                 /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend_from_slice(content);
        stream.extend_from_slice(b"endstream");
        push_object(&mut objects, stream);
    }

    let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        pdf.extend_from_slice(object);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    Ok(pdf)
}

/// Intestazione obbligatoria per i report fiscali (mai «calcolo definitivo»).
pub const TAX_DISCLAIMER: &str =
    "Stima di supporto: non sostituisce il parere di un commercialista. Le regole \
     fiscali applicate sono riportate con la loro fonte; verificarle prima dell'uso.";

// --- Excel (XLSX) ----------------------------------------------------------

/// Foglio di lavoro già composto in righe. Le righe con `bold` diventano
/// titoli o intestazioni; nessun valore viene ricalcolato qui.
struct SheetRow {
    cells: Vec<String>,
    bold: bool,
}

fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            ch => out.push(ch),
        }
    }
    out
}

fn column_name(mut index: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, (b'A' + (index % 26) as u8) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    name
}

fn report_rows(report: &Report) -> Result<Vec<SheetRow>, ReportError> {
    if report.sections.is_empty() {
        return Err(ReportError::Empty);
    }
    let mut rows = vec![SheetRow {
        cells: vec![report.title.clone()],
        bold: true,
    }];
    if !report.subtitle.is_empty() {
        rows.push(SheetRow {
            cells: vec![report.subtitle.clone()],
            bold: false,
        });
    }
    rows.push(SheetRow {
        cells: Vec::new(),
        bold: false,
    });
    for section in &report.sections {
        rows.push(SheetRow {
            cells: vec![section.heading.clone()],
            bold: true,
        });
        for paragraph in &section.paragraphs {
            rows.push(SheetRow {
                cells: vec![paragraph.clone()],
                bold: false,
            });
        }
        if let Some(table) = &section.table {
            if table.columns.is_empty() {
                return Err(ReportError::NoColumns);
            }
            rows.push(SheetRow {
                cells: table.columns.clone(),
                bold: true,
            });
            for row in &table.rows {
                rows.push(SheetRow {
                    cells: row.clone(),
                    bold: false,
                });
            }
        }
        if let Some(note) = &section.note {
            rows.push(SheetRow {
                cells: vec![note.clone()],
                bold: false,
            });
        }
        rows.push(SheetRow {
            cells: Vec::new(),
            bold: false,
        });
    }
    rows.push(SheetRow {
        cells: vec![report.footer.clone()],
        bold: false,
    });
    Ok(rows)
}

fn worksheet_xml(rows: &[SheetRow]) -> String {
    let mut sheet = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
    );
    for (row_index, row) in rows.iter().enumerate() {
        let number = row_index + 1;
        let _ = write!(sheet, "<row r=\"{number}\">");
        for (column_index, cell) in row.cells.iter().enumerate() {
            let reference = format!("{}{number}", column_name(column_index));
            if row.bold {
                let _ = write!(
                    sheet,
                    "<c r=\"{reference}\" t=\"inlineStr\" s=\"1\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                    xml_escape(cell)
                );
            } else if let Some((value, style)) = numeric_cell(cell) {
                let _ = write!(
                    sheet,
                    "<c r=\"{reference}\" s=\"{style}\"><v>{value}</v></c>"
                );
            } else {
                let _ = write!(
                    sheet,
                    "<c r=\"{reference}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                    xml_escape(cell)
                );
            }
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");
    sheet
}

/// Converte gli importi formattati dal motore in valori Excel, così il foglio
/// può essere sommato e filtrato. Le date e le etichette restano testo.
fn numeric_cell(text: &str) -> Option<(String, u8)> {
    let cleaned = text.trim().replace(['\u{a0}', ' '], "");
    if cleaned.is_empty() {
        return None;
    }
    if let Some(raw) = cleaned.strip_suffix('%') {
        let value = raw.replace(',', ".").parse::<f64>().ok()?;
        return Some(((value / 100.0).to_string(), 3));
    }
    if cleaned.contains('€') {
        let raw = cleaned.replace('€', "");
        let negative = raw.starts_with('-');
        let raw = raw
            .trim_start_matches('-')
            .replace('.', "")
            .replace(',', ".");
        let value = raw.parse::<f64>().ok()?;
        return Some(((if negative { -value } else { value }).to_string(), 2));
    }
    if cleaned.chars().all(|ch| ch.is_ascii_digit() || ch == '-') {
        let value = cleaned.parse::<i64>().ok()?;
        return Some((value.to_string(), 0));
    }
    if cleaned.contains(',')
        && cleaned
            .chars()
            .all(|ch| ch.is_ascii_digit() || ch == ',' || ch == '-')
    {
        let value = cleaned.replace(',', ".").parse::<f64>().ok()?;
        return Some((value.to_string(), 0));
    }
    None
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn zip_store(files: &[(&str, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut offsets: Vec<u32> = Vec::new();
    for (name, body) in files {
        let data = body.as_bytes();
        let crc = crc32(data);
        offsets.push(out.len() as u32);
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0x0800u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0x21u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
    }
    for (index, (name, body)) in files.iter().enumerate() {
        let data = body.as_bytes();
        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x21u16.to_le_bytes());
        central.extend_from_slice(&crc32(data).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offsets[index].to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let central_offset = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

/// Rende il report in un file XLSX senza dipendenze: le parti XML sono
/// conservate in un archivio ZIP non compresso, accettato da Excel e LibreOffice.
pub fn render_xlsx(report: &Report) -> Result<Vec<u8>, ReportError> {
    let rows = report_rows(report)?;
    let sheet = worksheet_xml(&rows);
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\
<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\
</Types>"
        .to_string();
    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>"
        .to_string();
    let workbook = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<sheets><sheet name=\"Report\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"
        .to_string();
    let workbook_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
</Relationships>"
        .to_string();
    let styles = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
<numFmts count=\"2\"><numFmt numFmtId=\"164\" formatCode=\"#,##0.00&quot; €&quot;\"/><numFmt numFmtId=\"165\" formatCode=\"0.0%\"/></numFmts>\
<fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>\
<fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills>\
<borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
<cellXfs count=\"4\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/><xf numFmtId=\"164\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/><xf numFmtId=\"165\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/></cellXfs>\
<cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>"
        .to_string();
    Ok(zip_store(&[
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", workbook_rels),
        ("xl/styles.xml", styles),
        ("xl/worksheets/sheet1.xml", sheet),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_table() -> Table {
        let mut table = Table::new(&["Categoria", "Spesa", "Quota"]).right(&[1, 2]);
        table.push(&["Casa", "1.200,00 €", "48,0%"]);
        table.push(&["Spesa; alimentare", "800,00 €", "32,0%"]);
        table
    }

    #[test]
    fn csv_is_excel_italian_friendly() {
        let bytes = to_csv(&sample_table()).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with('\u{feff}'), "BOM per Excel");
        assert!(text.contains("Categoria;Spesa;Quota"));
        assert!(text.contains("\"Spesa; alimentare\";800,00 €;32,0%"));
        assert!(text.contains("\r\n"));
    }

    #[test]
    fn csv_escapes_quotes() {
        let mut table = Table::new(&["Voce"]);
        table.push(&["Il \"bar\" sotto casa"]);
        let text = String::from_utf8(to_csv(&table).unwrap()).unwrap();
        assert!(text.contains("\"Il \"\"bar\"\" sotto casa\""));
    }

    #[test]
    fn pdf_has_structure_and_euro_sign() {
        let report = Report::new("Report di prova").section(
            Section::new("Spese del mese")
                .paragraph("Totale 2.000,00 € con accenti: perché, città, più.")
                .table(sample_table())
                .note(TAX_DISCLAIMER),
        );
        let pdf = render_pdf(&report).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Type /Catalog"));
        assert!(text.contains("/Count 1"));
        // L'euro è codificato in WinAnsi: 0x80, non UTF-8.
        assert!(
            pdf.contains(&0x80),
            "il simbolo dell'euro è in WinAnsi (0x80)"
        );
        assert!(
            !String::from_utf8_lossy(&pdf).contains("€"),
            "niente UTF-8 nel flusso PDF"
        );
        assert!(text.contains("startxref"));
    }

    #[test]
    fn long_report_paginates_and_pdf_is_parseable() {
        let mut section = Section::new("Movimenti");
        for index in 0..160 {
            section = section.paragraph(format!(
                "Riga numero {index}: descrizione lunga del movimento"
            ));
        }
        let report = Report::new("Registro").section(section);
        let pdf = render_pdf(&report).unwrap();
        let text = String::from_utf8_lossy(&pdf);
        let pages = text.matches("/Type /Page ").count();
        assert!(pages >= 2, "un registro lungo deve andare su più pagine");
        assert!(text.contains(&format!("/Count {pages}")));
        // L'offset dello xref deve puntare davvero alla tabella xref.
        let start = text.rfind("startxref\n").unwrap() + "startxref\n".len();
        let offset: usize = text[start..]
            .split('\n')
            .next()
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(pdf[offset..].starts_with(b"xref"));
    }

    #[test]
    fn empty_report_is_refused() {
        assert_eq!(
            render_pdf(&Report::new("Vuoto")).unwrap_err(),
            ReportError::Empty
        );
        assert_eq!(
            to_csv(&Table::new(&[])).unwrap_err(),
            ReportError::NoColumns
        );
    }

    #[test]
    fn xlsx_is_a_stored_zip_with_the_report_text() {
        let report = Report::new("Report di prova")
            .section(
                Section::new("Spese del mese")
                    .paragraph("Totale 2.000,00 €")
                    .table(sample_table()),
            )
            .section(Section::new("Note").note("Dati locali"));
        let xlsx = render_xlsx(&report).unwrap();
        assert!(xlsx.starts_with(b"PK\x03\x04"));
        let text = String::from_utf8_lossy(&xlsx);
        assert!(text.contains("xl/worksheets/sheet1.xml"));
        assert!(text.contains("xl/styles.xml"));
        assert!(text.contains("Report di prova"));
        assert!(text.contains("Spese del mese"));
        assert!(text.contains("Spesa; alimentare"));
        assert!(text.contains("<v>1200</v>"), "importi Excel numerici");
        assert!(text.contains("<v>0.48</v>"), "percentuali Excel numeriche");
        assert!(text.contains("Dati locali"));
    }

    #[test]
    fn xlsx_refuses_an_empty_report() {
        assert_eq!(
            render_xlsx(&Report::new("Vuoto")).unwrap_err(),
            ReportError::Empty
        );
    }
}
