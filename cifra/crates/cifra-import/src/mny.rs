//! Lettura di archivi `.mny` (MSISAM / Jet 4).
//!
//! Il contenitore non è un semplice MDB: la pagina 0 è mascherata con una
//! maschera fissa e le pagine 1–14 sono cifrate con RC4. Il lettore Jet4
//! sottostante riceve quindi una copia in memoria con intestazione standard e
//! pagine già decifrate; il file originale non viene mai modificato.
//!
//! Un archivio protetto da password viene **rifiutato** senza tentare la
//! decifratura: l'import non aggira la protezione scelta dall'utente.

use chrono::{Datelike, Duration, NaiveDate};
use jetdb::{find_table, read_catalog, read_table_def, read_table_rows, PageReader, Value};
use rust_decimal::Decimal;
use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::str::FromStr;
use thiserror::Error;

const PAGE_SIZE: usize = 4096;
const MASK: [u8; 128] = [
    0xB5, 0x6F, 0x03, 0x62, 0x61, 0x08, 0xC2, 0x55, 0xEB, 0xA9, 0x67, 0x72, 0x43, 0x3F, 0x00, 0x9C,
    0x7A, 0x9F, 0x90, 0xFF, 0x80, 0x9A, 0x31, 0xC5, 0x79, 0xBA, 0xED, 0x30, 0xBC, 0xDF, 0xCC, 0x9D,
    0x63, 0xD9, 0xE4, 0xC3, 0x7B, 0x42, 0xFB, 0x8A, 0xBC, 0x4E, 0x86, 0xFB, 0xEC, 0x37, 0x5D, 0x44,
    0x9C, 0xFA, 0xC6, 0x5E, 0x28, 0xE6, 0x13, 0xB6, 0x8A, 0x60, 0x54, 0x94, 0x7B, 0x36, 0xF5, 0x72,
    0xDF, 0xB1, 0x77, 0xF4, 0x13, 0x43, 0xCF, 0xAF, 0xB1, 0x33, 0x34, 0x61, 0x79, 0x5B, 0x92, 0xB5,
    0x7C, 0x2A, 0x05, 0xF1, 0x7C, 0x99, 0x01, 0x1B, 0x98, 0xFD, 0x12, 0x4F, 0x4A, 0x94, 0x6C, 0x3E,
    0x60, 0x26, 0x5F, 0x95, 0xF8, 0xD0, 0x89, 0x24, 0x85, 0x67, 0xC6, 0x1F, 0x27, 0x44, 0xD2, 0xEE,
    0xCF, 0x65, 0xED, 0xFF, 0x07, 0xC7, 0x46, 0xA1, 0x78, 0x16, 0x0C, 0xED, 0xE9, 0x2D, 0x62, 0xD4,
];
const JET_HEADER_KEY: [u8; 4] = [0xC7, 0xDA, 0x39, 0x6B];
const ENGINE: &[u8] = b"MSISAM Database";
const STANDARD_ENGINE: &[u8; 16] = b"Standard Jet DB\0";

/// Errore di lettura di un archivio `.mny`.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MnyError {
    #[error("il file non è un archivio .mny riconoscibile")]
    NotMny,
    #[error("il file è troppo piccolo o troncato")]
    Truncated,
    #[error("il file è protetto da password: l'import richiede un archivio senza password")]
    PasswordProtected,
    #[error("cifratura non supportata: {0}")]
    UnsupportedEncryption(String),
    #[error("tabella {0} non trovata")]
    MissingTable(String),
    #[error("lettura del database non riuscita: {0}")]
    Database(String),
    #[error("dato non valido in {table}.{column}: {reason}")]
    InvalidValue {
        table: &'static str,
        column: &'static str,
        reason: String,
    },
}

/// Conto letto dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyAccount {
    pub source_id: i64,
    pub name: String,
    pub kind: i32,
    pub group: i32,
    pub currency: String,
    pub opened_on: NaiveDate,
    pub closed_on: Option<NaiveDate>,
    pub opening_balance: Decimal,
    pub investment: bool,
    pub credit_card: bool,
}

/// Categoria letta dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyCategory {
    pub source_id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub level: i32,
    pub kind: i32,
    pub income: bool,
}

/// Beneficiario letto dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyPayee {
    pub source_id: i64,
    pub name: String,
    pub hidden: bool,
}

/// Strumento finanziario letto dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnySecurity {
    pub source_id: i64,
    pub name: String,
    pub ticker: Option<String>,
    pub kind: i32,
    pub currency: String,
}

/// Dettaglio di un movimento titoli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyInvestment {
    pub quantity: Decimal,
    pub unit_price: Decimal,
}

/// Movimento letto dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyTransaction {
    pub source_id: i64,
    pub account_id: i64,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub category_id: Option<i64>,
    pub payee_id: Option<i64>,
    pub security_id: Option<i64>,
    pub memo: String,
    pub cleared: bool,
    pub transfer_to: Option<i64>,
    pub investment: Option<MnyInvestment>,
}

/// Lotto aperto letto dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyLot {
    pub source_id: i64,
    pub buy_transaction: Option<i64>,
    pub sell_transaction: Option<i64>,
    pub account_id: i64,
    pub security_id: i64,
    pub quantity: Decimal,
    pub acquired_on: NaiveDate,
    pub closed_on: Option<NaiveDate>,
}

/// Quotazione giornaliera letta dall'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyPrice {
    pub security_id: i64,
    pub on: NaiveDate,
    pub value: Decimal,
}

/// Contenuto utile di un archivio `.mny`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnyBook {
    pub accounts: Vec<MnyAccount>,
    pub categories: Vec<MnyCategory>,
    pub payees: Vec<MnyPayee>,
    pub securities: Vec<MnySecurity>,
    pub transactions: Vec<MnyTransaction>,
    pub lots: Vec<MnyLot>,
    pub prices: Vec<MnyPrice>,
    /// Righe lette ma non importabili (per esempio movimenti privi di conto).
    pub skipped: Vec<String>,
}

/// Legge un archivio `.mny` completo. Non scrive nulla e non modifica `bytes`.
pub fn read_book(bytes: &[u8]) -> Result<MnyBook, MnyError> {
    let decoded = decode_container(bytes)?;
    let mut reader = PageReader::open_reader(Cursor::new(decoded))
        .map_err(|error| MnyError::Database(error.to_string()))?;
    let catalog =
        read_catalog(&mut reader).map_err(|error| MnyError::Database(error.to_string()))?;

    let currencies = read_currencies(&mut reader, &catalog)?;
    let accounts = read_accounts(&mut reader, &catalog, &currencies)?;
    let mut categories = read_categories(&mut reader, &catalog)?;
    mark_income_categories(&mut categories);
    let payees = read_payees(&mut reader, &catalog)?;
    let securities = read_securities(&mut reader, &catalog, &currencies)?;
    let used_securities: HashSet<i64> = securities.iter().map(|s| s.source_id).collect();
    let (transactions, skipped) = read_transactions(&mut reader, &catalog, &used_securities)?;
    let lots = read_lots(&mut reader, &catalog, &used_securities)?;
    let prices = read_prices(&mut reader, &catalog, &used_securities)?;

    Ok(MnyBook {
        accounts,
        categories,
        payees,
        securities,
        transactions,
        lots,
        prices,
        skipped,
    })
}

fn read_accounts(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
    currencies: &HashMap<i64, String>,
) -> Result<Vec<MnyAccount>, MnyError> {
    let table = load(reader, catalog, "ACCT")?;
    let mut out = Vec::new();
    for row in &table.rows {
        let source_id = table.required_i64(row, "hacct")?;
        let name = table.required_text(row, "szFull")?;
        let kind = table.i64(row, "at").unwrap_or(0) as i32;
        let group = table.i64(row, "grp").unwrap_or(0) as i32;
        let currency = table
            .i64(row, "hcrnc")
            .and_then(|id| currencies.get(&id).cloned())
            .unwrap_or_else(|| "EUR".into());
        let opened_on = table
            .date(row, "dtOpen")
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(1900, 1, 1).unwrap_or_default());
        let closed_on = table.date(row, "dtClose");
        let opening_balance = table.decimal(row, "amtOpen").unwrap_or(Decimal::ZERO);
        let is_closed = table.bool(row, "fClosed").unwrap_or(false);
        let investment = kind == 5;
        let credit_card = name.to_lowercase().contains("carta di credito");
        out.push(MnyAccount {
            source_id,
            name,
            kind,
            group,
            currency,
            opened_on,
            closed_on: if is_closed { closed_on } else { None },
            opening_balance,
            investment,
            credit_card,
        });
    }
    Ok(out)
}

fn read_currencies(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
) -> Result<HashMap<i64, String>, MnyError> {
    let table = load(reader, catalog, "CRNC")?;
    let mut map = HashMap::new();
    for row in &table.rows {
        if let (Some(id), Some(code)) = (table.i64(row, "hcrnc"), table.text(row, "szIsoCode")) {
            if !code.trim().is_empty() {
                map.insert(id, code.trim().to_uppercase());
            }
        }
    }
    Ok(map)
}

fn read_categories(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
) -> Result<Vec<MnyCategory>, MnyError> {
    let table = load(reader, catalog, "CAT")?;
    let mut out = Vec::new();
    for row in &table.rows {
        let source_id = table.required_i64(row, "hcat")?;
        let name = table.required_text(row, "szFull")?;
        let parent_id = table.i64(row, "hcatParent");
        let level = table.i64(row, "nLevel").unwrap_or(0) as i32;
        let kind = table.i64(row, "hct").unwrap_or(0) as i32;
        out.push(MnyCategory {
            source_id,
            parent_id,
            name,
            level,
            kind,
            income: false,
        });
    }
    Ok(out)
}

fn mark_income_categories(categories: &mut [MnyCategory]) {
    let by_id: HashMap<i64, (Option<i64>, bool)> = categories
        .iter()
        .map(|category| {
            let root_income = category.name.eq_ignore_ascii_case("REDDITO");
            (category.source_id, (category.parent_id, root_income))
        })
        .collect();
    for category in categories.iter_mut() {
        let mut current = Some(category.source_id);
        let mut seen = HashSet::new();
        while let Some(id) = current {
            if !seen.insert(id) {
                break;
            }
            let Some((parent, root_income)) = by_id.get(&id) else {
                break;
            };
            if *root_income || category.name.to_lowercase().contains("reddito") {
                category.income = true;
                break;
            }
            current = *parent;
        }
    }
}

fn read_payees(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
) -> Result<Vec<MnyPayee>, MnyError> {
    let table = load(reader, catalog, "PAY")?;
    let mut out = Vec::new();
    for row in &table.rows {
        let source_id = table.required_i64(row, "hpay")?;
        let name = table.required_text(row, "szFull")?;
        out.push(MnyPayee {
            source_id,
            name,
            hidden: table.bool(row, "fHidden").unwrap_or(false),
        });
    }
    Ok(out)
}

fn read_securities(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
    currencies: &HashMap<i64, String>,
) -> Result<Vec<MnySecurity>, MnyError> {
    let table = load(reader, catalog, "SEC")?;
    let mut out = Vec::new();
    for row in &table.rows {
        let source_id = table.required_i64(row, "hsec")?;
        let name = table.required_text(row, "szFull")?;
        let ticker = table
            .text(row, "szSymbol")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let kind = table.i64(row, "sct").unwrap_or(0) as i32;
        let currency = table
            .i64(row, "hcrnc")
            .and_then(|id| currencies.get(&id).cloned())
            .unwrap_or_else(|| "EUR".into());
        out.push(MnySecurity {
            source_id,
            name,
            ticker,
            kind,
            currency,
        });
    }
    Ok(out)
}

fn read_transactions(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
    securities: &HashSet<i64>,
) -> Result<(Vec<MnyTransaction>, Vec<String>), MnyError> {
    let table = load(reader, catalog, "TRN")?;
    let investments = load(reader, catalog, "TRN_INV")?;
    let transfers = load(reader, catalog, "TRN_XFER")?;
    let mut investment_by_txn = HashMap::new();
    for row in &investments.rows {
        let Some(source_id) = investments.i64(row, "htrn") else {
            continue;
        };
        let quantity = investments.decimal(row, "qty").unwrap_or(Decimal::ZERO);
        let unit_price = investments.decimal(row, "dPrice").unwrap_or(Decimal::ZERO);
        if quantity.is_zero() {
            continue;
        }
        investment_by_txn.insert(
            source_id,
            MnyInvestment {
                quantity,
                unit_price,
            },
        );
    }
    let mut transfer_by_source = HashMap::new();
    for row in &transfers.rows {
        if let (Some(from), Some(to)) = (
            transfers.i64(row, "htrnFrom"),
            transfers.i64(row, "htrnLink"),
        ) {
            transfer_by_source.insert(from, to);
        }
    }

    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for row in &table.rows {
        let Some(source_id) = table.i64(row, "htrn") else {
            continue;
        };
        let Some(account_id) = table.i64(row, "hacct") else {
            skipped.push(format!("movimento {source_id}: conto mancante"));
            continue;
        };
        let Some(date) = table.date(row, "dt") else {
            skipped.push(format!("movimento {source_id}: data mancante"));
            continue;
        };
        let Some(amount) = table.decimal(row, "amt") else {
            skipped.push(format!("movimento {source_id}: importo mancante"));
            continue;
        };
        if amount.is_zero() {
            skipped.push(format!("movimento {source_id}: importo nullo"));
            continue;
        }
        if table.bool(row, "fDefPmt").unwrap_or(false) {
            skipped.push(format!("movimento {source_id}: pagamento ricorrente"));
            continue;
        }
        let security_id = table.i64(row, "hsec").filter(|id| securities.contains(id));
        let investment = investment_by_txn.get(&source_id).cloned();
        if security_id.is_some() && investment.is_none() {
            skipped.push(format!("movimento {source_id}: dettaglio titolo mancante"));
            continue;
        }
        let memo = table.text(row, "mMemo").unwrap_or_default();
        // `TRN_XFER` può contenere solo un lato: il lato senza collegamento
        // resta un movimento normale e non viene duplicato.
        let transfer_to = transfer_by_source
            .get(&source_id)
            .copied()
            .filter(|to| *to != source_id);
        out.push(MnyTransaction {
            source_id,
            account_id,
            date,
            amount,
            category_id: table.i64(row, "hcat"),
            payee_id: table.i64(row, "hpay"),
            security_id,
            memo,
            cleared: table.i64(row, "cs").unwrap_or(0) != 2,
            transfer_to,
            investment,
        });
    }
    Ok((out, skipped))
}

fn read_lots(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
    securities: &HashSet<i64>,
) -> Result<Vec<MnyLot>, MnyError> {
    let table = load(reader, catalog, "LOT")?;
    let mut out = Vec::new();
    for row in &table.rows {
        let Some(source_id) = table.i64(row, "hlot") else {
            continue;
        };
        let Some(account_id) = table.i64(row, "hacct") else {
            continue;
        };
        let Some(security_id) = table.i64(row, "hsec").filter(|id| securities.contains(id)) else {
            continue;
        };
        let quantity = table.decimal(row, "qty").unwrap_or(Decimal::ZERO);
        if quantity <= Decimal::ZERO {
            continue;
        }
        let Some(acquired_on) = table.date(row, "dtOpen") else {
            continue;
        };
        out.push(MnyLot {
            source_id,
            buy_transaction: table.i64(row, "htrnBuy"),
            sell_transaction: table.i64(row, "htrnSell"),
            account_id,
            security_id,
            quantity,
            acquired_on,
            closed_on: table.date(row, "dtClose"),
        });
    }
    Ok(out)
}

fn read_prices(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
    securities: &HashSet<i64>,
) -> Result<Vec<MnyPrice>, MnyError> {
    let table = load(reader, catalog, "SP")?;
    let mut out = Vec::new();
    for row in &table.rows {
        let Some(security_id) = table.i64(row, "hsec").filter(|id| securities.contains(id)) else {
            continue;
        };
        let Some(on) = table.date(row, "dt") else {
            continue;
        };
        let Some(value) = table.decimal(row, "dPrice") else {
            continue;
        };
        if value <= Decimal::ZERO {
            continue;
        }
        out.push(MnyPrice {
            security_id,
            on,
            value,
        });
    }
    Ok(out)
}

struct Table {
    columns: Vec<String>,
    rows: Vec<Vec<Value>>,
}

impl Table {
    fn index(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|column| column.eq_ignore_ascii_case(name))
    }

    fn value<'a>(&self, row: &'a [Value], name: &str) -> Option<&'a Value> {
        self.index(name)
            .and_then(|index| row.get(index))
            .filter(|value| !matches!(value, Value::Null))
    }

    fn text(&self, row: &[Value], name: &str) -> Option<String> {
        self.value(row, name).and_then(value_text)
    }

    fn required_text(&self, row: &[Value], name: &'static str) -> Result<String, MnyError> {
        self.text(row, name)
            .filter(|value| !value.trim().is_empty())
            .ok_or(MnyError::InvalidValue {
                table: "archivio",
                column: name,
                reason: "valore mancante".into(),
            })
    }

    fn i64(&self, row: &[Value], name: &str) -> Option<i64> {
        self.value(row, name).and_then(value_i64)
    }

    fn required_i64(&self, row: &[Value], name: &'static str) -> Result<i64, MnyError> {
        self.i64(row, name).ok_or(MnyError::InvalidValue {
            table: "archivio",
            column: name,
            reason: "identificativo mancante".into(),
        })
    }

    fn decimal(&self, row: &[Value], name: &str) -> Option<Decimal> {
        self.value(row, name).and_then(value_decimal)
    }

    fn bool(&self, row: &[Value], name: &str) -> Option<bool> {
        self.value(row, name).and_then(value_bool)
    }

    fn date(&self, row: &[Value], name: &str) -> Option<NaiveDate> {
        self.value(row, name).and_then(value_date)
    }
}

fn load(
    reader: &mut PageReader,
    catalog: &[jetdb::CatalogEntry],
    name: &str,
) -> Result<Table, MnyError> {
    let entry = find_table(catalog, name).map_err(|_| MnyError::MissingTable(name.into()))?;
    let definition = read_table_def(reader, name, entry.table_page)
        .map_err(|error| MnyError::Database(error.to_string()))?;
    let result = read_table_rows(reader, &definition)
        .map_err(|error| MnyError::Database(error.to_string()))?;
    Ok(Table {
        columns: definition
            .columns
            .iter()
            .map(|column| column.name.clone())
            .collect(),
        rows: result.rows,
    })
}

fn value_text(value: &Value) -> Option<String> {
    match value {
        Value::Text(text) | Value::Guid(text) => Some(text.clone()),
        Value::Money(text) | Value::Numeric(text) | Value::DateTimeExtended(text) => {
            Some(text.clone())
        }
        _ => None,
    }
}

fn value_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Byte(value) => Some(i64::from(*value)),
        Value::Int(value) => Some(i64::from(*value)),
        Value::Long(value) => Some(i64::from(*value)),
        Value::BigInt(value) => Some(*value),
        Value::Bool(value) => Some(i64::from(*value)),
        Value::Double(value) => Some(*value as i64),
        Value::Money(text) | Value::Numeric(text) | Value::Text(text) => text.parse().ok(),
        Value::Null => None,
        _ => None,
    }
}

fn value_decimal(value: &Value) -> Option<Decimal> {
    match value {
        Value::Money(text) | Value::Numeric(text) | Value::Text(text) => {
            Decimal::from_str(text).ok()
        }
        Value::Byte(value) => Some(Decimal::from(*value)),
        Value::Int(value) => Some(Decimal::from(*value)),
        Value::Long(value) => Some(Decimal::from(*value)),
        Value::BigInt(value) => Some(Decimal::from(*value)),
        Value::Double(value) => Decimal::from_str(&format!("{value:.10}")).ok(),
        Value::Null => None,
        _ => None,
    }
}

fn value_bool(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(value) => Some(*value),
        Value::Byte(value) => Some(*value != 0),
        Value::Int(value) => Some(*value != 0),
        Value::Long(value) => Some(*value != 0),
        Value::BigInt(value) => Some(*value != 0),
        _ => None,
    }
}

fn value_date(value: &Value) -> Option<NaiveDate> {
    let raw = match value {
        Value::Timestamp(days) => {
            if !days.is_finite() || *days < -100_000.0 || *days > 2_000_000.0 {
                return None;
            }
            let millis = (*days * 86_400_000.0).round() as i64;
            let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
            return base.checked_add_signed(Duration::milliseconds(millis));
        }
        Value::DateTimeExtended(text) | Value::Text(text) => text.as_str(),
        _ => return None,
    };
    let first = raw.get(0..10)?;
    let date = NaiveDate::parse_from_str(first, "%Y-%m-%d").ok()?;
    (date.year() >= 1900 && date.year() <= 2100).then_some(date)
}

fn decode_container(raw: &[u8]) -> Result<Vec<u8>, MnyError> {
    if raw.len() < PAGE_SIZE || !raw.len().is_multiple_of(PAGE_SIZE) {
        return Err(MnyError::Truncated);
    }
    if raw.get(4..4 + ENGINE.len()) != Some(ENGINE) {
        return Err(MnyError::NotMny);
    }
    let mut page0 = raw[..PAGE_SIZE].to_vec();
    for (index, mask) in MASK.iter().enumerate() {
        if let Some(byte) = page0.get_mut(0x18 + index) {
            *byte ^= mask;
        }
    }
    let flags = *page0.get(0x298).ok_or(MnyError::Truncated)?;
    let (key, new_scheme) = if flags & 0x06 == 0 {
        // Nel vecchio schema il controllo password è a offset fisso 0x2e9.
        // Un archivio senza password lo lascia a zero; un valore diverso
        // richiede una password che non abbiamo e non dobbiamo indovinare.
        let check = page0.get(0x2e9..0x2ed).ok_or(MnyError::Truncated)?;
        if check != [0_u8; 4] {
            return Err(MnyError::PasswordProtected);
        }
        (old_encoding_key(&page0)?.to_vec(), false)
    } else {
        (verify_blank_password(&page0, flags)?.to_vec(), true)
    };
    let mut out = raw.to_vec();
    let last_encrypted = 0x0e_usize.min(out.len() / PAGE_SIZE - 1);
    for page in 1..=last_encrypted {
        let start = page * PAGE_SIZE;
        let end = start + PAGE_SIZE;
        let page_key = page_key(&key, page, new_scheme);
        rc4(&page_key, &mut out[start..end]);
    }
    page0[0x04..0x04 + 16].copy_from_slice(STANDARD_ENGINE);
    page0[0x14] = 1;
    page0[0x3c..0x3e].copy_from_slice(&1252_u16.to_le_bytes());
    page0[0x3e..0x42].fill(0);
    // `jetdb` decifra sempre questa area con la chiave fissa: la cifriamo qui
    // perché dopo la sua decifratura torni esattamente il page0 demascherato.
    let mut header = page0[0x18..0x98].to_vec();
    rc4(&JET_HEADER_KEY, &mut header);
    page0[0x18..0x98].copy_from_slice(&header);
    out[..PAGE_SIZE].copy_from_slice(&page0);
    Ok(out)
}

/// Vecchio schema: chiave di codifica derivata da data, hash e nome engine.
fn old_encoding_key(page0: &[u8]) -> Result<[u8; 4], MnyError> {
    let mut key = [0_u8; 4];
    key.copy_from_slice(page0.get(0x72..0x76).ok_or(MnyError::Truncated)?);
    let full = page0
        .get(0x42..0x42 + 0x28 * 2)
        .ok_or(MnyError::Truncated)?;
    let mut data = full.to_vec();
    let header_date = f64::from_le_bytes(
        page0
            .get(0x72..0x7a)
            .ok_or(MnyError::Truncated)?
            .try_into()
            .map_err(|_| MnyError::Truncated)?,
    );
    let mask = (header_date.trunc() as i64 as i32).to_le_bytes();
    for index in 0..0x28 {
        data[index] ^= mask[index % 4];
    }
    let trailing = data.len() - 20;
    for index in 0..20 {
        data[trailing + index] ^= mask[index % 4];
    }
    let hash_data: Vec<u8> = (0..0x28).map(|index| data[index * 2]).collect();
    hash_salt(&mut key, &hash_data);
    hash_salt(
        &mut key,
        page0.get(0x04..0x04 + 0x0f).ok_or(MnyError::Truncated)?,
    );
    Ok(key)
}

/// Nuovo schema: un archivio senza password ha il controllo RC4 uguale al salt.
fn verify_blank_password(page0: &[u8], flags: u8) -> Result<[u8; 20], MnyError> {
    let salt = page0.get(0x72..0x7a).ok_or(MnyError::Truncated)?;
    let offset = 0x2e9 + usize::from(page0[0x72]);
    let check = page0.get(offset..offset + 4).ok_or(MnyError::Truncated)?;
    let scheme = if flags & 0x20 != 0 { "sha1" } else { "md5" };
    let digest = password_digest("", scheme)?;
    let mut base = [0_u8; 20];
    base[..16].copy_from_slice(&digest);
    base[16..].copy_from_slice(&salt[..4]);
    let mut control = [0_u8; 4];
    control.copy_from_slice(check);
    rc4(&base, &mut control);
    if control != salt[..4] {
        return Err(MnyError::PasswordProtected);
    }
    Ok(base)
}

fn password_digest(password: &str, scheme: &str) -> Result<[u8; 16], MnyError> {
    let mut padded = [0_u8; 0x28];
    for (index, unit) in password.to_uppercase().encode_utf16().take(20).enumerate() {
        let bytes = unit.to_le_bytes();
        padded[index * 2] = bytes[0];
        padded[index * 2 + 1] = bytes[1];
    }
    let mut out = [0_u8; 16];
    if scheme == "sha1" {
        use sha1::{Digest, Sha1};
        out.copy_from_slice(&Sha1::digest(padded)[..16]);
    } else {
        use md5::{Digest, Md5};
        out.copy_from_slice(&Md5::digest(padded)[..16]);
    }
    Ok(out)
}

fn hash_salt(key: &mut [u8; 4], data: &[u8]) {
    let mut value = u32::from_le_bytes(*key);
    for (index, byte) in data.iter().enumerate() {
        value ^= u32::from(*byte) << (index % 0x18);
    }
    *key = value.to_le_bytes();
}

fn page_key(base: &[u8], page: usize, new_scheme: bool) -> Vec<u8> {
    let offset = if new_scheme { 0x10 } else { 0 };
    let mut key = base.to_vec();
    key[offset..offset + 4].copy_from_slice(&(page as u32).to_le_bytes());
    for index in offset..offset + 4 {
        key[index] ^= base[index];
    }
    key
}

fn rc4(key: &[u8], data: &mut [u8]) {
    let mut state = [0_u8; 256];
    for (index, slot) in state.iter_mut().enumerate() {
        *slot = index as u8;
    }
    let mut j = 0_u8;
    for index in 0..256 {
        j = j
            .wrapping_add(state[index])
            .wrapping_add(key[index % key.len()]);
        state.swap(index, usize::from(j));
    }
    let mut i = 0_u8;
    let mut j = 0_u8;
    for byte in data {
        i = i.wrapping_add(1);
        j = j.wrapping_add(state[usize::from(i)]);
        state.swap(usize::from(i), usize::from(j));
        let k = state[usize::from(state[usize::from(i)].wrapping_add(state[usize::from(j)]))];
        *byte ^= k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page0() -> Vec<u8> {
        let mut page = vec![0_u8; PAGE_SIZE];
        page[0x04..0x04 + ENGINE.len()].copy_from_slice(ENGINE);
        page[0x14] = 1;
        page[0x298] = 1;
        page[0x72..0x76].copy_from_slice(&[1, 2, 3, 4]);
        page
    }

    #[test]
    fn rejects_foreign_files_without_panicking() {
        assert_eq!(
            read_book(b"not a database").unwrap_err(),
            MnyError::Truncated
        );
        let mut raw = vec![0_u8; PAGE_SIZE];
        raw[4..4 + ENGINE.len()].copy_from_slice(ENGINE);
        assert!(read_book(&raw).is_err());
    }

    #[test]
    fn masks_and_unmasks_header() {
        let mut raw = page0();
        raw[0x18] ^= MASK[0];
        let decoded = decode_container(&raw).unwrap();
        let mut header = decoded[0x18..0x98].to_vec();
        rc4(&JET_HEADER_KEY, &mut header);
        assert_eq!(header[0], page0()[0x18]);
        assert_eq!(&decoded[4..20], STANDARD_ENGINE);
    }

    #[test]
    fn page_key_is_page_xor_key() {
        let base = [1, 2, 3, 4];
        assert_eq!(page_key(&base, 1, false), vec![0, 2, 3, 4]);
        assert_eq!(page_key(&base, 14, false), vec![15, 2, 3, 4]);
    }

    fn header_with(flags: u8, salt: [u8; 8], check: [u8; 4]) -> Vec<u8> {
        let mut page = vec![0_u8; PAGE_SIZE];
        page[4..4 + ENGINE.len()].copy_from_slice(ENGINE);
        page[0x298] = flags;
        page[0x72..0x7a].copy_from_slice(&salt);
        page[0x2e9..0x2ed].copy_from_slice(&check);
        for (index, mask) in MASK.iter().enumerate() {
            page[0x18 + index] ^= mask;
        }
        page
    }

    #[test]
    fn old_scheme_with_password_is_rejected() {
        let page = header_with(0x01, [0; 8], [1, 0, 0, 0]);
        assert_eq!(decode_container(&page), Err(MnyError::PasswordProtected));
    }

    #[test]
    fn new_scheme_with_password_is_rejected() {
        let page = header_with(0x06, [0x10, 0, 0, 0, 0, 0, 0, 0], [0; 4]);
        assert_eq!(decode_container(&page), Err(MnyError::PasswordProtected));
    }

    #[test]
    fn rc4_known_vector() {
        let mut data = [0_u8; 16];
        rc4(&[0x01, 0x02, 0x03, 0x04, 0x05], &mut data);
        assert_eq!(
            data,
            [
                0xb2, 0x39, 0x63, 0x05, 0xf0, 0x3d, 0xc0, 0x27, 0xcc, 0xc3, 0x52, 0x4a, 0x0a, 0x11,
                0x18, 0xa8
            ]
        );
    }

    /// Prova manuale su un archivio fornito dall'utente. Non fa parte della CI:
    /// il file reale non vive nel repository.
    #[test]
    #[ignore = "richiede CIFRA_MNY_FIXTURE"]
    fn reads_an_external_archive() {
        let path = std::env::var("CIFRA_MNY_FIXTURE")
            .expect("imposta CIFRA_MNY_FIXTURE con il percorso di un archivio .mny");
        let bytes = std::fs::read(path).unwrap();
        let book = read_book(&bytes).unwrap();
        assert_eq!(book.accounts.len(), 5);
        assert_eq!(book.categories.len(), 108);
        assert_eq!(book.payees.len(), 242);
        assert_eq!(book.securities.len(), 77);
        assert_eq!(book.transactions.len(), 1_127);
        assert_eq!(book.lots.len(), 72);
        assert_eq!(book.prices.len(), 53_776);
        assert!(book.skipped.is_empty());
        assert!(!book.accounts.is_empty());
        assert!(!book.transactions.is_empty());
    }
}
