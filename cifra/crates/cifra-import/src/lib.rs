//! Import bancario: CSV con profilo banca, OFX, QIF, CAMT.053.
//!
//! Pipeline (ARCHITECTURE §11): file → profilo → normalizzazione → deduplica →
//! proposte di categorizzazione → anteprima → conferma → batch annullabile.
//! I parser non devono **mai** andare in panico: l'input è ostile per natura.

#![forbid(unsafe_code)]

pub mod mny;

use chrono::NaiveDate;
use cifra_domain::ImportRow;
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

/// Errori di import.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ImportError {
    #[error("formato non riconosciuto: {0}")]
    UnknownFormat(String),
    #[error("riga {row}: {reason}")]
    Row { row: usize, reason: String },
    #[error("profilo banca non valido: {0}")]
    InvalidProfile(String),
    #[error("file vuoto o senza movimenti")]
    Empty,
    #[error("XML non valido: {0}")]
    Xml(String),
    #[error("importo: {0}")]
    Money(#[from] cifra_money::MoneyError),
    #[error("importo non valido: {0}")]
    Amount(String),
    /// Un limite di sicurezza del parser è stato superato. Il messaggio è
    /// scritto per l'utente: dice quale limite e quanto è grande il file.
    #[error("{0}")]
    Limit(String),
}

/// Dimensione massima del testo importato (32 MiB). Si controlla **prima** di
/// interpretare il contenuto, così un file enorme viene rifiutato senza
/// costruire righe, record o alberi in memoria.
pub const MAX_IMPORT_BYTES: usize = 32 * 1024 * 1024;
/// Righe o movimenti massimi accettati da un file.
pub const MAX_IMPORT_ROWS: usize = 200_000;
/// Colonne massime di una riga CSV.
pub const MAX_IMPORT_COLUMNS: usize = 1_024;
/// Annidamento massimo accettato in un XML (CAMT.053). Un file reale arriva a
/// una decina di livelli; oltre questo valore il file è ostile o rotto.
pub const MAX_XML_DEPTH: usize = 64;
/// Elementi XML massimi accettati in tutto il documento.
pub const MAX_XML_ELEMENTS: usize = 500_000;
/// Byte massimi di un singolo elemento logico (voce CAMT, record OFX).
pub const MAX_RECORD_BYTES: usize = 1024 * 1024;

fn mi_b(value: usize) -> usize {
    value / (1024 * 1024)
}

/// Controlla la dimensione del testo prima di qualsiasi interpretazione.
pub fn check_import_text(text: &str) -> Result<(), ImportError> {
    if text.len() > MAX_IMPORT_BYTES {
        return Err(ImportError::Limit(format!(
            "file troppo grande: {} MiB, il massimo per un import è {} MiB",
            mi_b(text.len()),
            mi_b(MAX_IMPORT_BYTES)
        )));
    }
    Ok(())
}

fn too_many_rows(count: usize) -> ImportError {
    ImportError::Limit(format!(
        "file troppo lungo: {count} righe, il massimo per un import è {MAX_IMPORT_ROWS}"
    ))
}

/// Transazione normalizzata, prima della conferma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTransaction {
    pub booked_on: NaiveDate,
    pub amount: Money,
    pub description: String,
    pub payee: String,
    pub reference: Option<String>,
    pub fingerprint: String,
}

/// Formato del file importato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Csv,
    Ofx,
    Qif,
    Camt053,
}

impl Format {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Csv => "CSV",
            Self::Ofx => "OFX",
            Self::Qif => "QIF",
            Self::Camt053 => "CAMT.053",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Ofx => "ofx",
            Self::Qif => "qif",
            Self::Camt053 => "camt053",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "csv" => Some(Self::Csv),
            "ofx" | "qfx" => Some(Self::Ofx),
            "qif" => Some(Self::Qif),
            "camt053" | "camt.053" | "xml" => Some(Self::Camt053),
            _ => None,
        }
    }
}

/// Riconosce il formato dal nome e dal contenuto; non legge il file.
pub fn detect_format(file_name: &str, text: &str) -> Option<Format> {
    let extension = file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_lowercase());
    match extension.as_deref() {
        Some("csv") => return Some(Format::Csv),
        Some("ofx") | Some("qfx") => return Some(Format::Ofx),
        Some("qif") => return Some(Format::Qif),
        Some("xml") if text.contains("<Ntry>") => return Some(Format::Camt053),
        _ => {}
    }
    if text.contains("<STMTTRN>") {
        return Some(Format::Ofx);
    }
    if text.contains("!Type:")
        || text
            .lines()
            .any(|line| line.starts_with("D") && line.contains('/'))
    {
        return Some(Format::Qif);
    }
    if text.contains("<Ntry>") {
        return Some(Format::Camt053);
    }
    let first = text.lines().next().unwrap_or_default();
    if first.contains(';') || first.contains(',') || first.contains('\t') {
        return Some(Format::Csv);
    }
    None
}

/// Mappatura delle colonne di un CSV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnMap {
    pub date: usize,
    pub amount: Option<usize>,
    pub debit: Option<usize>,
    pub credit: Option<usize>,
    pub description: usize,
    pub payee: Option<usize>,
}

/// Profilo banca: come leggere un estratto conto esportato dalla banca.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankProfile {
    pub name: String,
    pub delimiter: char,
    pub date_format: String,
    pub decimal_comma: bool,
    pub columns: ColumnMap,
    /// La banca esporta le uscite in positivo: il segno va invertito.
    pub invert_sign: bool,
    pub skip_rows: usize,
    pub has_header: bool,
}

impl BankProfile {
    /// Profilo italiano tipico: `Data;Importo;Descrizione`.
    pub fn italian_default() -> Self {
        Self {
            name: "Profilo italiano".into(),
            delimiter: ';',
            date_format: "%d/%m/%Y".into(),
            decimal_comma: true,
            columns: ColumnMap {
                date: 0,
                amount: Some(1),
                debit: None,
                credit: None,
                description: 2,
                payee: None,
            },
            invert_sign: false,
            skip_rows: 0,
            has_header: true,
        }
    }
}

fn parse_date(text: &str, format: &str) -> Result<NaiveDate, ImportError> {
    let trimmed = text.trim();
    NaiveDate::parse_from_str(trimmed, format).map_err(|_| ImportError::Row {
        row: 0,
        reason: format!("data non valida «{trimmed}» (atteso {format})"),
    })
}

fn parse_amount(text: &str, currency: Currency, decimal_comma: bool) -> Result<Money, ImportError> {
    let cleaned = text.trim().replace('\u{a0}', "");
    if cleaned.is_empty() {
        return Err(ImportError::Amount("importo vuoto".into()));
    }
    if decimal_comma {
        Money::parse_it(&cleaned, currency).map_err(ImportError::Money)
    } else {
        // Formato internazionale: virgola = migliaia, punto = decimali.
        let normalised = cleaned.replace(',', "");
        let value = Decimal::from_str(&normalised)
            .map_err(|_| ImportError::Amount(format!("importo non valido «{text}»")))?;
        Money::from_major(value, currency, RoundingPolicy::HalfEven).map_err(ImportError::Money)
    }
}

/// Parser CSV tollerante: gestisce virgolette, delimitatori nei campi e CRLF.
pub fn parse_csv(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut current_row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if quoted && chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = !quoted;
                }
            }
            c if c == delimiter && !quoted => {
                current_row.push(std::mem::take(&mut field));
            }
            '\n' if !quoted => {
                if field.ends_with('\r') {
                    field.pop();
                }
                current_row.push(std::mem::take(&mut field));
                if current_row.iter().any(|cell| !cell.trim().is_empty()) {
                    rows.push(std::mem::take(&mut current_row));
                } else {
                    current_row.clear();
                }
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !current_row.is_empty() {
        if field.ends_with('\r') {
            field.pop();
        }
        current_row.push(field);
        if current_row.iter().any(|cell| !cell.trim().is_empty()) {
            rows.push(current_row);
        }
    }
    rows
}

/// Impronta di deduplica: data + importo + descrizione normalizzata + conto.
/// Due esportazioni sovrapposte della stessa banca producono la stessa impronta.
pub fn fingerprint(account: &str, date: NaiveDate, amount: Money, description: &str) -> String {
    let normalized: String = description
        .to_lowercase()
        .chars()
        .map(fold_accent)
        .filter(|ch| ch.is_alphanumeric())
        .collect();
    let payload = format!(
        "{}|{}|{}|{}",
        account,
        date.format("%Y-%m-%d"),
        amount.minor(),
        normalized
    );
    let digest = Sha256::digest(payload.as_bytes());
    digest
        .iter()
        .take(16)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Piega le lettere accentate italiane sulla forma ASCII: due esportazioni che
/// scrivono «Caffè» e «Caffe» devono produrre la stessa impronta.
fn fold_accent(ch: char) -> char {
    match ch {
        'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    }
}

/// Riga scartata durante la lettura, con il motivo leggibile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RejectedLine {
    pub row: usize,
    pub reason: String,
    pub raw: String,
}

/// Documento CSV letto ma non ancora interpretato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvDocument {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub width: usize,
}

/// Esito della lettura di un CSV: movimenti validi e righe scartate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvOutcome {
    pub transactions: Vec<ParsedTransaction>,
    pub rejected: Vec<RejectedLine>,
    pub header: Vec<String>,
    pub total_rows: usize,
    pub width: usize,
}

/// Esito della lettura di un formato strutturato (QIF/OFX): movimenti validi,
/// record scartati con motivo e numero di campi riconosciuti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredOutcome {
    pub transactions: Vec<ParsedTransaction>,
    pub rejected: Vec<RejectedLine>,
    pub total_rows: usize,
    pub field_count: usize,
}

/// Legge le righe di dati del CSV, senza interpretarle.
///
/// Rifiuta un file oltre [`MAX_IMPORT_BYTES`], una riga oltre
/// [`MAX_IMPORT_COLUMNS`] colonne e un file oltre [`MAX_IMPORT_ROWS`] righe: i
/// limiti si applicano mentre si legge, non dopo.
pub fn read_csv(text: &str, profile: &BankProfile) -> Result<CsvDocument, ImportError> {
    check_import_text(text)?;
    let all = parse_csv(text, profile.delimiter);
    let width = all.iter().map(Vec::len).max().unwrap_or(0);
    if width > MAX_IMPORT_COLUMNS {
        return Err(ImportError::Limit(format!(
            "riga troppo larga: {width} colonne, il massimo è {MAX_IMPORT_COLUMNS}. Controlla il separatore."
        )));
    }
    if all.len() > MAX_IMPORT_ROWS {
        return Err(too_many_rows(all.len()));
    }
    let header = if profile.has_header {
        all.get(profile.skip_rows).cloned().unwrap_or_default()
    } else {
        (1..=width)
            .map(|index| format!("Colonna {index}"))
            .collect()
    };
    let start = (profile.skip_rows + usize::from(profile.has_header)).min(all.len());
    let rows = all
        .into_iter()
        .skip(start)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .filter(|row| !profile.has_header || row.as_slice() != header.as_slice())
        .collect();
    Ok(CsvDocument {
        header,
        rows,
        width,
    })
}

/// Controlla che la mappatura non punti fuori dal file: un errore qui è
/// strutturale e deve fermare l'import prima di scrivere qualsiasi cosa.
pub fn validate_profile(profile: &BankProfile, width: usize) -> Result<(), ImportError> {
    if width == 0 {
        return Err(ImportError::InvalidProfile(
            "il file non contiene colonne leggibili".into(),
        ));
    }
    let check = |index: usize, label: &str| -> Result<(), ImportError> {
        if index >= width {
            Err(ImportError::InvalidProfile(format!(
                "la colonna {label} indicata ({}) non esiste: il file ha {width} colonne. Controlla il separatore e la mappatura.",
                index + 1
            )))
        } else {
            Ok(())
        }
    };
    check(profile.columns.date, "Data")?;
    check(profile.columns.description, "Descrizione")?;
    if let Some(index) = profile.columns.amount {
        check(index, "Importo")?;
    }
    if let Some(index) = profile.columns.debit {
        check(index, "Dare")?;
    }
    if let Some(index) = profile.columns.credit {
        check(index, "Avere")?;
    }
    if let Some(index) = profile.columns.payee {
        check(index, "Beneficiario")?;
    }
    if profile.columns.amount.is_none()
        && profile.columns.debit.is_none()
        && profile.columns.credit.is_none()
    {
        return Err(ImportError::InvalidProfile(
            "indica una colonna Importo oppure le colonne Dare/Avere".into(),
        ));
    }
    Ok(())
}

fn rejection_reason(error: &ImportError) -> String {
    match error {
        ImportError::Row { reason, .. } => reason.clone(),
        ImportError::Amount(reason) => reason.clone(),
        ImportError::Money(reason) => reason.to_string(),
        other => other.to_string(),
    }
}

fn at_row<T>(result: Result<T, ImportError>, row: usize) -> Result<T, ImportError> {
    result.map_err(|error| ImportError::Row {
        row,
        reason: rejection_reason(&error),
    })
}

/// Importa un CSV raccogliendo le righe scartate invece di fermarsi alla prima.
/// Un errore strutturale (colonne mancanti, file vuoto) resta un errore.
pub fn import_csv_lenient(
    text: &str,
    profile: &BankProfile,
    currency: Currency,
    account: &str,
) -> Result<CsvOutcome, ImportError> {
    let document = read_csv(text, profile)?;
    validate_profile(profile, document.width)?;
    if document.rows.is_empty() {
        return Err(ImportError::Empty);
    }
    let start = profile.skip_rows + usize::from(profile.has_header);
    let mut transactions = Vec::new();
    let mut rejected = Vec::new();

    for (offset, row) in document.rows.iter().enumerate() {
        let row_number = start + offset + 1;
        let cell = |position: Option<usize>| -> String {
            position
                .and_then(|position| row.get(position))
                .map(|value| value.trim().to_string())
                .unwrap_or_default()
        };
        let parsed = (|| -> Result<ParsedTransaction, ImportError> {
            let date_text = cell(Some(profile.columns.date));
            let booked_on = at_row(parse_date(&date_text, &profile.date_format), row_number)?;

            let mut amount = if let Some(position) = profile.columns.amount {
                at_row(
                    parse_amount(&cell(Some(position)), currency, profile.decimal_comma),
                    row_number,
                )?
            } else {
                let debit = profile
                    .columns
                    .debit
                    .map(|position| cell(Some(position)))
                    .unwrap_or_default();
                let credit = profile
                    .columns
                    .credit
                    .map(|position| cell(Some(position)))
                    .unwrap_or_default();
                if !debit.trim().is_empty() {
                    let value = at_row(
                        parse_amount(&debit, currency, profile.decimal_comma),
                        row_number,
                    )?;
                    at_row(value.checked_neg().map_err(ImportError::Money), row_number)?
                } else {
                    at_row(
                        parse_amount(&credit, currency, profile.decimal_comma),
                        row_number,
                    )?
                }
            };
            if profile.invert_sign {
                amount = at_row(amount.checked_neg().map_err(ImportError::Money), row_number)?;
            }
            if amount.is_zero() {
                return Err(ImportError::Row {
                    row: row_number,
                    reason: "importo nullo".into(),
                });
            }
            let description = cell(Some(profile.columns.description));
            if description.is_empty() {
                return Err(ImportError::Row {
                    row: row_number,
                    reason: "descrizione mancante".into(),
                });
            }
            let payee = if profile.columns.payee.is_some() {
                let value = cell(profile.columns.payee);
                if value.is_empty() {
                    description.clone()
                } else {
                    value
                }
            } else {
                description.clone()
            };
            Ok(ParsedTransaction {
                booked_on,
                amount,
                description: description.clone(),
                payee,
                reference: None,
                fingerprint: fingerprint(account, booked_on, amount, &description),
            })
        })();
        match parsed {
            Ok(transaction) => transactions.push(transaction),
            Err(error) => rejected.push(RejectedLine {
                row: row_number,
                reason: rejection_reason(&error),
                raw: row.join(&profile.delimiter.to_string()),
            }),
        }
    }

    Ok(CsvOutcome {
        transactions,
        rejected,
        header: document.header,
        total_rows: document.rows.len(),
        width: document.width,
    })
}

/// Importa un CSV secondo il profilo. Mantiene il comportamento rigoroso:
/// al primo errore di riga restituisce l'errore. La UI usa la variante lenient.
pub fn import_csv(
    text: &str,
    profile: &BankProfile,
    currency: Currency,
    account: &str,
) -> Result<Vec<ParsedTransaction>, ImportError> {
    let outcome = import_csv_lenient(text, profile, currency, account)?;
    if let Some(first) = outcome.rejected.first() {
        return Err(ImportError::Row {
            row: first.row,
            reason: first.reason.clone(),
        });
    }
    if outcome.transactions.is_empty() {
        return Err(ImportError::Empty);
    }
    Ok(outcome.transactions)
}

/// Estrae il contenuto di un tag, sia XML (`<T>v</T>`) sia SGML OFX 1.x
/// (`<T>v` fino a fine riga o al tag successivo). Mai panico su input rotto.
fn tag_value(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let start = block.find(&open)? + open.len();
    let rest = &block[start..];
    if let Some(end) = rest.find(&format!("</{tag}>")) {
        let value = rest[..end].trim();
        return if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        };
    }
    let end = rest.find('<').unwrap_or(rest.len());
    let value = rest[..end].lines().next().unwrap_or("").trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_ofx_date(text: &str) -> Option<NaiveDate> {
    let digits: String = text.chars().filter(|ch| ch.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return None;
    }
    NaiveDate::from_ymd_opt(
        digits[0..4].parse().ok()?,
        digits[4..6].parse().ok()?,
        digits[6..8].parse().ok()?,
    )
}

/// Importa un estratto OFX in modo tollerante: i record incompleti finiscono
/// negli scarti con un motivo, i record validi restano importabili. Un file
/// senza `STMTTRN` è un errore strutturale, non un import vuoto.
pub fn import_ofx_lenient(
    text: &str,
    currency: Currency,
    account: &str,
    invert_sign: bool,
) -> Result<StructuredOutcome, ImportError> {
    check_import_text(text)?;
    if !text.contains("<STMTTRN>") {
        return Err(ImportError::UnknownFormat("manca STMTTRN".into()));
    }
    let mut transactions = Vec::new();
    let mut rejected = Vec::new();
    let mut total_rows = 0;
    for (index, raw) in text
        .split("<STMTTRN>")
        .skip(1)
        .map(|block| block.split("</STMTTRN>").next().unwrap_or(block))
        .filter(|block| !block.trim().is_empty())
        .enumerate()
    {
        total_rows += 1;
        if total_rows > MAX_IMPORT_ROWS {
            return Err(too_many_rows(total_rows));
        }
        if raw.len() > MAX_RECORD_BYTES {
            return Err(ImportError::Limit(format!(
                "record OFX troppo grande: {} MiB, il massimo è {} MiB",
                mi_b(raw.len()),
                mi_b(MAX_RECORD_BYTES)
            )));
        }
        let row = index + 1;
        match parse_ofx_record(raw, currency, account, invert_sign, row) {
            Ok(transaction) => transactions.push(transaction),
            Err(error) => rejected.push(RejectedLine {
                row,
                reason: rejection_reason(&error),
                raw: raw.trim().lines().take(8).collect::<Vec<_>>().join(" "),
            }),
        }
    }
    Ok(StructuredOutcome {
        transactions,
        rejected,
        total_rows,
        field_count: 5,
    })
}

fn parse_ofx_record(
    block: &str,
    currency: Currency,
    account: &str,
    invert_sign: bool,
    row: usize,
) -> Result<ParsedTransaction, ImportError> {
    let date_text = tag_value(block, "DTPOSTED").ok_or_else(|| ImportError::Row {
        row,
        reason: "manca DTPOSTED".into(),
    })?;
    let booked_on = parse_ofx_date(&date_text).ok_or_else(|| ImportError::Row {
        row,
        reason: format!("data OFX non valida: {date_text}"),
    })?;
    let amount_text = tag_value(block, "TRNAMT").ok_or_else(|| ImportError::Row {
        row,
        reason: "manca TRNAMT".into(),
    })?;
    let mut amount = parse_amount(&amount_text, currency, false)?;
    if invert_sign {
        amount = amount.checked_neg()?;
    }
    if amount.is_zero() {
        return Err(ImportError::Row {
            row,
            reason: "importo nullo".into(),
        });
    }
    let name = tag_value(block, "NAME").unwrap_or_default();
    let memo = tag_value(block, "MEMO").unwrap_or_default();
    let description = if memo.is_empty() {
        name.clone()
    } else if name.is_empty() {
        memo.clone()
    } else {
        format!("{name} — {memo}")
    };
    if description.trim().is_empty() {
        return Err(ImportError::Row {
            row,
            reason: "descrizione mancante".into(),
        });
    }
    Ok(ParsedTransaction {
        booked_on,
        amount,
        description: description.clone(),
        payee: if name.is_empty() {
            description.clone()
        } else {
            name
        },
        reference: tag_value(block, "FITID"),
        fingerprint: fingerprint(account, booked_on, amount, &description),
    })
}

/// Importa un estratto OFX (SGML o XML) con il comportamento rigoroso.
pub fn import_ofx(
    text: &str,
    currency: Currency,
    account: &str,
) -> Result<Vec<ParsedTransaction>, ImportError> {
    let outcome = import_ofx_lenient(text, currency, account, false)?;
    strict_outcome(outcome)
}

/// Importa un estratto QIF in modo tollerante. Il record è delimitato da `^`;
/// data e importo sono obbligatori, mentre `P`/`M` compongono descrizione e
/// beneficiario. `day_first` decide l'ordine del primo e del secondo numero.
pub fn import_qif_lenient(
    text: &str,
    currency: Currency,
    account: &str,
    day_first: bool,
    invert_sign: bool,
) -> Result<StructuredOutcome, ImportError> {
    check_import_text(text)?;
    let mut records: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.lines() {
        let line = line.trim_end();
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with('^') {
            if current.iter().any(|line| !line.trim().is_empty()) {
                records.push(std::mem::take(&mut current));
                if records.len() > MAX_IMPORT_ROWS {
                    return Err(too_many_rows(records.len()));
                }
            }
        } else {
            current.push(line);
        }
    }
    if current.iter().any(|line| !line.trim().is_empty()) {
        records.push(current);
    }
    if records.is_empty() {
        return Err(ImportError::Empty);
    }
    let mut transactions = Vec::new();
    let mut rejected = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let row = index + 1;
        match parse_qif_record(record, currency, account, day_first, invert_sign, row) {
            Ok(transaction) => transactions.push(transaction),
            Err(error) => rejected.push(RejectedLine {
                row,
                reason: rejection_reason(&error),
                raw: record.join(" "),
            }),
        }
    }
    Ok(StructuredOutcome {
        transactions,
        rejected,
        total_rows: records.len(),
        field_count: 4,
    })
}

fn parse_qif_record(
    record: &[&str],
    currency: Currency,
    account: &str,
    day_first: bool,
    invert_sign: bool,
    row: usize,
) -> Result<ParsedTransaction, ImportError> {
    let mut date_text = None;
    let mut amount_text = None;
    let mut payee = String::new();
    let mut memo = String::new();
    for line in record {
        let mut chars = line.chars();
        let Some(code) = chars.next() else { continue };
        let value = chars.as_str().trim();
        match code {
            'D' if date_text.is_none() => date_text = Some(value),
            'T' if amount_text.is_none() => amount_text = Some(value),
            'P' if payee.is_empty() => payee = value.to_string(),
            'M' if memo.is_empty() => memo = value.to_string(),
            _ => {}
        }
    }
    let date_text = date_text.ok_or_else(|| ImportError::Row {
        row,
        reason: "movimento QIF senza data".into(),
    })?;
    if date_text.trim().is_empty() {
        return Err(ImportError::Row {
            row,
            reason: "movimento QIF senza data".into(),
        });
    }
    let booked_on = parse_qif_date(date_text, day_first).ok_or_else(|| ImportError::Row {
        row,
        reason: format!("data QIF non valida: {date_text}"),
    })?;
    let amount_text = amount_text.ok_or_else(|| ImportError::Row {
        row,
        reason: "movimento QIF senza importo".into(),
    })?;
    let mut amount = parse_amount(amount_text, currency, true)?;
    if invert_sign {
        amount = amount.checked_neg()?;
    }
    if amount.is_zero() {
        return Err(ImportError::Row {
            row,
            reason: "importo nullo".into(),
        });
    }
    let description = if memo.is_empty() {
        payee.clone()
    } else if payee.is_empty() {
        memo.clone()
    } else {
        format!("{payee} — {memo}")
    };
    if description.trim().is_empty() {
        return Err(ImportError::Row {
            row,
            reason: "descrizione mancante".into(),
        });
    }
    Ok(ParsedTransaction {
        booked_on,
        amount,
        description: description.clone(),
        payee: if payee.is_empty() {
            description.clone()
        } else {
            payee
        },
        reference: None,
        fingerprint: fingerprint(account, booked_on, amount, &description),
    })
}

/// Importa un estratto QIF con il comportamento rigoroso.
pub fn import_qif(
    text: &str,
    currency: Currency,
    account: &str,
    day_first: bool,
) -> Result<Vec<ParsedTransaction>, ImportError> {
    let outcome = import_qif_lenient(text, currency, account, day_first, false)?;
    strict_outcome(outcome)
}

fn strict_outcome(outcome: StructuredOutcome) -> Result<Vec<ParsedTransaction>, ImportError> {
    if let Some(first) = outcome.rejected.first() {
        return Err(ImportError::Row {
            row: first.row,
            reason: first.reason.clone(),
        });
    }
    if outcome.transactions.is_empty() {
        return Err(ImportError::Empty);
    }
    Ok(outcome.transactions)
}

fn parse_qif_date(text: &str, day_first: bool) -> Option<NaiveDate> {
    let cleaned = text.replace(['\'', ' '], "/");
    let parts: Vec<&str> = cleaned
        .split(['/', '-', '.'])
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 3 {
        return None;
    }
    let first: u32 = parts[0].parse().ok()?;
    let second: u32 = parts[1].parse().ok()?;
    let year_text = parts[2];
    let year: i32 = if year_text.len() == 2 {
        2000 + year_text.parse::<i32>().ok()?
    } else {
        year_text.parse().ok()?
    };
    let (day, month) = if day_first {
        (first, second)
    } else {
        (second, first)
    };
    NaiveDate::from_ymd_opt(year, month, day)
}

/// Importa un CAMT.053 (ISO 20022) estraendo gli `Ntry`.
pub fn import_camt053(
    text: &str,
    currency: Currency,
    account: &str,
) -> Result<Vec<ParsedTransaction>, ImportError> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    check_import_text(text)?;
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    let mut buffer = String::new();
    let mut entry = String::new();
    let mut in_entry = false;
    let mut depth = 0_u32;
    // Contatori di sicurezza: si aggiornano mentre si legge il documento.
    // Un XML con milioni di elementi o annidato a migliaia di livelli viene
    // fermato subito, senza costruire l'albero né consumare memoria.
    let mut elements = 0_usize;
    let mut total_depth = 0_usize;

    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                elements += 1;
                if elements > MAX_XML_ELEMENTS {
                    return Err(ImportError::Limit(format!(
                        "XML troppo grande: oltre {MAX_XML_ELEMENTS} elementi"
                    )));
                }
                total_depth += 1;
                if total_depth > MAX_XML_DEPTH {
                    return Err(ImportError::Limit(format!(
                        "XML troppo annidato: oltre {MAX_XML_DEPTH} livelli"
                    )));
                }
                let name = String::from_utf8_lossy(element.name().as_ref()).to_string();
                if name == "Ntry" {
                    in_entry = true;
                    entry.clear();
                    depth = 1;
                } else if in_entry {
                    depth += 1;
                    entry.push_str(&format!("<{name}>"));
                    if entry.len() > MAX_RECORD_BYTES {
                        return Err(ImportError::Limit(format!(
                            "voce CAMT.053 troppo grande: il massimo è {} MiB",
                            mi_b(MAX_RECORD_BYTES)
                        )));
                    }
                }
            }
            Ok(Event::Text(value)) => {
                if in_entry {
                    let text = value
                        .unescape()
                        .map_err(|error| ImportError::Xml(error.to_string()))?;
                    buffer.push_str(&text);
                    entry.push_str(&text);
                    if entry.len() > MAX_RECORD_BYTES {
                        return Err(ImportError::Limit(format!(
                            "voce CAMT.053 troppo grande: il massimo è {} MiB",
                            mi_b(MAX_RECORD_BYTES)
                        )));
                    }
                }
            }
            Ok(Event::End(element)) => {
                total_depth = total_depth.saturating_sub(1);
                let name = String::from_utf8_lossy(element.name().as_ref()).to_string();
                if name == "Ntry" && in_entry {
                    in_entry = false;
                    if out.len() >= MAX_IMPORT_ROWS {
                        return Err(too_many_rows(out.len() + 1));
                    }
                    out.push(parse_camt_entry(&entry, currency, account, out.len() + 1)?);
                } else if in_entry {
                    depth = depth.saturating_sub(1);
                    entry.push_str(&format!("</{name}>"));
                    buffer.push('|');
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => return Err(ImportError::Xml(error.to_string())),
            _ => {}
        }
    }
    let _ = buffer;
    if out.is_empty() {
        return Err(ImportError::Empty);
    }
    Ok(out)
}

fn parse_camt_entry(
    entry: &str,
    currency: Currency,
    account: &str,
    row: usize,
) -> Result<ParsedTransaction, ImportError> {
    let amount_text = tag_value(entry, "Amt").ok_or_else(|| ImportError::Row {
        row,
        reason: "manca Amt".into(),
    })?;
    let credit = tag_value(entry, "CdtDbtInd")
        .map(|value| value.eq_ignore_ascii_case("CRDT"))
        .unwrap_or(true);
    let amount = parse_amount(&amount_text, currency, false)?;
    let amount = if credit {
        amount
    } else {
        amount.checked_neg()?
    };
    let date_text = tag_value(entry, "Dt").ok_or_else(|| ImportError::Row {
        row,
        reason: "manca BookgDt".into(),
    })?;
    let booked_on =
        NaiveDate::parse_from_str(&date_text, "%Y-%m-%d").map_err(|_| ImportError::Row {
            row,
            reason: format!("data CAMT non valida: {date_text}"),
        })?;
    let description = tag_value(entry, "Ustrd")
        .or_else(|| tag_value(entry, "AddtlNtryInf"))
        .unwrap_or_default();
    let payee = tag_value(entry, "Nm").unwrap_or_else(|| description.clone());
    Ok(ParsedTransaction {
        booked_on,
        amount,
        description: description.clone(),
        payee,
        reference: tag_value(entry, "AcctSvcrRef"),
        fingerprint: fingerprint(account, booked_on, amount, &description),
    })
}

/// Marca le transazioni già presenti (deduplica) e restituisce l'anteprima.
pub fn preview(
    transactions: Vec<ParsedTransaction>,
    known: &std::collections::HashSet<String>,
    batch_id: Uuid,
    default_category: Option<cifra_domain::CategoryId>,
) -> (Vec<ImportRow>, usize) {
    let mut duplicates = 0;
    let mut seen = std::collections::HashSet::new();
    let rows = transactions
        .into_iter()
        .map(|transaction| {
            let duplicate = known.contains(&transaction.fingerprint)
                || !seen.insert(transaction.fingerprint.clone());
            if duplicate {
                duplicates += 1;
            }
            ImportRow {
                id: Uuid::now_v7(),
                batch_id,
                booked_on: transaction.booked_on,
                amount: transaction.amount,
                description: transaction.description,
                payee: transaction.payee,
                candidate_category_id: default_category,
                fingerprint: transaction.fingerprint,
                duplicate,
            }
        })
        .collect();
    (rows, duplicates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    const CSV: &str = "Data;Importo;Descrizione;Beneficiario\n\
01/10/2025;-1.234,56;Spesa supermercato;Esselunga\n\
02/10/2025;2.000,00;Stipendio ottobre;ACME SpA\n";

    #[test]
    fn csv_italian_profile_parses_signs_and_amounts() {
        let mut profile = BankProfile::italian_default();
        profile.columns.payee = Some(3);
        let rows = import_csv(CSV, &profile, Currency::EUR, "conto-1").unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].amount.minor(), -123456);
        assert_eq!(
            rows[0].booked_on,
            NaiveDate::from_ymd_opt(2025, 10, 1).unwrap()
        );
        assert_eq!(rows[0].payee, "Esselunga");
        assert_eq!(rows[1].amount.minor(), 200000);
    }

    #[test]
    fn csv_with_tab_delimiter_and_no_header() {
        let text = "01/10/2025\t-10,00\tCaffè\n";
        let profile = BankProfile {
            name: "Tab".into(),
            delimiter: '\t',
            date_format: "%d/%m/%Y".into(),
            decimal_comma: true,
            columns: ColumnMap {
                date: 0,
                amount: Some(1),
                debit: None,
                credit: None,
                description: 2,
                payee: None,
            },
            invert_sign: false,
            skip_rows: 0,
            has_header: false,
        };
        let rows = import_csv(text, &profile, Currency::EUR, "conto").unwrap();
        assert_eq!(rows[0].amount.minor(), -1000);
    }

    #[test]
    fn ofx_parses_two_transactions() {
        let text = std::fs::read_to_string("../../fixtures/estratto.ofx").unwrap();
        let rows = import_ofx(&text, Currency::EUR, "conto-1").unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].amount.minor(), -123456);
        assert_eq!(
            rows[0].booked_on,
            NaiveDate::from_ymd_opt(2025, 10, 1).unwrap()
        );
        assert_eq!(rows[1].amount.minor(), 200000);
    }

    #[test]
    fn qif_parses_records() {
        let text = std::fs::read_to_string("../../fixtures/estratto.qif").unwrap();
        let rows = import_qif(&text, Currency::EUR, "conto-1", true).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].amount.minor(), -1234);
        assert_eq!(rows[0].payee, "Bar Centrale");
    }

    #[test]
    fn camt053_parses_entries() {
        let text = std::fs::read_to_string("../../fixtures/camt053.xml").unwrap();
        let rows = import_camt053(&text, Currency::EUR, "conto-1").unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].amount.minor(), -12345);
        assert_eq!(
            rows[0].booked_on,
            NaiveDate::from_ymd_opt(2025, 10, 1).unwrap()
        );
        assert_eq!(rows[1].amount.minor(), 200000);
    }

    #[test]
    fn dedup_marks_repeated_fingerprints() {
        let text = format!("{CSV}{CSV}");
        let profile = BankProfile::italian_default();
        let rows = import_csv(&text, &profile, Currency::EUR, "conto-1").unwrap();
        assert_eq!(rows.len(), 4);
        let (preview_rows, duplicates) = preview(
            rows,
            &std::collections::HashSet::new(),
            Uuid::now_v7(),
            None,
        );
        assert_eq!(preview_rows.len(), 4);
        assert_eq!(duplicates, 2, "la seconda esportazione è un duplicato");
        assert!(preview_rows[2].duplicate);
    }

    #[test]
    fn parser_never_panics_on_garbage() {
        for seed in [
            "\"non chiuso;1;2",
            ";;;;",
            "<STMTTRN><DTPOSTED>garbage</STMTTRN>",
            "^D^T^",
            "<Document/>",
            "",
        ] {
            let _ = import_csv(seed, &BankProfile::italian_default(), Currency::EUR, "a");
            let _ = import_ofx(seed, Currency::EUR, "a");
            let _ = import_qif(seed, Currency::EUR, "a", true);
            let _ = import_camt053(seed, Currency::EUR, "a");
        }
    }

    #[test]
    fn fingerprint_is_stable_across_formatting() {
        let amount = Money::from_minor(-1234, Currency::EUR);
        let date = NaiveDate::from_ymd_opt(2025, 10, 1).unwrap();
        let first = fingerprint("conto", date, amount, "Caffè  Al Bar");
        let second = fingerprint("conto", date, amount, "caffe al bar");
        assert_eq!(first, second);
        assert_ne!(first, fingerprint("altro", date, amount, "caffè al bar"));
    }

    #[test]
    fn lenient_csv_keeps_good_rows_and_explains_rejects() {
        let text = "Data;Importo;Descrizione\n\
01/10/2025;-10,00;Caffè\n\
non-una-data;-20,00;Riga rotta\n\
03/10/2025;;Senza importo\n\
04/10/2025;+50,00;Rimborso\n";
        let profile = BankProfile::italian_default();
        let outcome = import_csv_lenient(text, &profile, Currency::EUR, "conto").unwrap();
        assert_eq!(outcome.total_rows, 4);
        assert_eq!(outcome.transactions.len(), 2);
        assert_eq!(outcome.rejected.len(), 2);
        assert_eq!(outcome.rejected[0].row, 3);
        assert!(outcome.rejected[0].reason.contains("data non valida"));
        assert_eq!(outcome.rejected[1].row, 4);
        assert!(outcome.rejected[1].reason.contains("importo"));
    }

    #[test]
    fn mapping_outside_the_file_is_a_structural_error() {
        let text = "Data;Importo\n01/10/2025;-10,00\n";
        let mut profile = BankProfile::italian_default();
        profile.columns.description = 7;
        let error = import_csv_lenient(text, &profile, Currency::EUR, "conto").unwrap_err();
        assert!(matches!(error, ImportError::InvalidProfile(_)));
        assert!(error.to_string().contains("non esiste"));
    }

    #[test]
    fn detects_formats_from_name_and_content() {
        assert_eq!(detect_format("x.csv", "Data;Importo"), Some(Format::Csv));
        assert_eq!(
            detect_format("x.ofx", "<STMTTRN><TRNAMT>-1</STMTTRN>"),
            Some(Format::Ofx)
        );
        assert_eq!(
            detect_format("x.qif", "!Type:Bank\nD01/10/2025"),
            Some(Format::Qif)
        );
        assert_eq!(
            detect_format("x.xml", "<Document><Ntry></Ntry></Document>"),
            Some(Format::Camt053)
        );
        assert_eq!(detect_format("x.txt", "niente"), None);
    }

    #[test]
    fn bank_profile_serialises_for_saved_profiles() {
        let profile = BankProfile::italian_default();
        let json = serde_json::to_string(&profile).unwrap();
        let parsed: BankProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, profile);
    }

    #[test]
    fn amounts_with_international_format() {
        assert_eq!(
            parse_amount("1,234.56", Currency::EUR, false)
                .unwrap()
                .minor(),
            123456
        );
        assert_eq!(
            parse_amount("-1.234,56", Currency::EUR, true)
                .unwrap()
                .minor(),
            -123456
        );
        assert!(parse_amount("", Currency::EUR, true).is_err());
        assert_eq!(
            Decimal::from_str("1.5").unwrap(),
            Decimal::from_str("1.5").unwrap()
        );
    }

    #[test]
    fn lenient_qif_keeps_good_records_and_explains_rejects() {
        let text = "!Type:Bank\nD03/11/2026\nT-18,50\nPPanificio\nMPane\n^\nD05/11/2026\nT\nPSenza importo\n^\nD06/11/2026\nT-7,20\nPEdicola\nMGiornale\n^\n";
        let outcome = import_qif_lenient(text, Currency::EUR, "conto", true, false).unwrap();
        assert_eq!(outcome.total_rows, 3);
        assert_eq!(outcome.transactions.len(), 2);
        assert_eq!(outcome.rejected.len(), 1);
        assert_eq!(outcome.rejected[0].row, 2);
        assert!(outcome.rejected[0].reason.contains("importo"));
        assert_eq!(outcome.transactions[0].amount.minor(), -1850);
    }

    #[test]
    fn qif_month_first_and_sign_inversion_are_honoured() {
        let text = "D03/11/2026\nT10,00\nPProva\n^\n";
        let outcome = import_qif_lenient(text, Currency::EUR, "conto", false, true).unwrap();
        let row = &outcome.transactions[0];
        assert_eq!(row.booked_on, NaiveDate::from_ymd_opt(2026, 3, 11).unwrap());
        assert_eq!(row.amount.minor(), -1000);
    }

    #[test]
    fn lenient_ofx_keeps_good_records_and_explains_rejects() {
        let text = "<OFX><STMTTRN><DTPOSTED>20261103<TRNAMT>-23.00<NAME>Cena</STMTTRN>\
<STMTTRN><DTPOSTED>20261105<NAME>Senza importo</STMTTRN>\
<STMTTRN><DTPOSTED>20261112<TRNAMT>350.00<NAME>Rimborso</STMTTRN></OFX>";
        let outcome = import_ofx_lenient(text, Currency::EUR, "conto", false).unwrap();
        assert_eq!(outcome.total_rows, 3);
        assert_eq!(outcome.transactions.len(), 2);
        assert_eq!(outcome.rejected.len(), 1);
        assert_eq!(outcome.rejected[0].row, 2);
        assert!(outcome.rejected[0].reason.contains("TRNAMT"));
        assert!(import_ofx_lenient("<OFX></OFX>", Currency::EUR, "conto", false).is_err());
    }
}
