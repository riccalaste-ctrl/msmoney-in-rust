//! mny.rs — lettore nativo dei database Microsoft Money `.mny` (MSISAM / Jet 4).
//!
//! Porting Rust, senza dipendenze esterne, del parser usato durante il reverse
//! engineering: pagine da 4096 byte, TDEF, offset variabili invertiti, slot
//! cancellati (`0x8000`), overflow (`0x4000`), valute scalate `/10000`, date OLE
//! (epoch 1899-12-30) e stringhe UTF-16LE.
//!
//! Non viene mai eseguito codice Microsoft: il file viene soltanto letto.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{anyhow, Result};
use chrono::{Datelike, Duration, NaiveDate};

use crate::model::{
    Account, AccountKind, Category, CategoryKind, Holding, InvestKind, InvestmentTx, Scheduled,
    Security, Transaction,
};
use crate::money::{Money, Price};
use crate::storage::Db;

const PAGE_SIZE: usize = 4096;

const JET_BOOL: u8 = 1;
const JET_BYTE: u8 = 2;
const JET_INT: u8 = 3;
const JET_LONG: u8 = 4;
const JET_MONEY: u8 = 5;
const JET_FLOAT: u8 = 6;
const JET_DOUBLE: u8 = 7;
const JET_DATETIME: u8 = 8;
const JET_BINARY: u8 = 9;
const JET_TEXT: u8 = 10;
const JET_MEMO: u8 = 12;

#[derive(Clone, Debug)]
pub struct MnyColumn {
    pub name: String,
    pub col_type: u8,
    pub num: u16,
    pub off_v: u16,
}

#[derive(Clone, Debug)]
pub struct MnyTable {
    pub name: String,
    pub tdef_page: usize,
    pub num_rows: usize,
    pub cols: Vec<MnyColumn>,
}

/// Valore decodificato di una cella.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Int(i64),
    Float(f64),
    Text(String),
    Date(NaiveDate),
    Bytes(Vec<u8>),
}

impl Value {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(v) => Some(*v),
            Value::Float(v) => Some(*v as i64),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Int(v) => Some(*v as f64),
            Value::Float(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s),
            _ => None,
        }
    }
}

/// Riga decodificata: mappa nome colonna → valore.
pub type Row = HashMap<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum ColumnKind {
    Bool,
    Byte,
    Int,
    Long,
    Money,
    Float,
    Double,
    DateTime,
    Binary,
    Text,
}

fn column_kind(t: u8) -> ColumnKind {
    match t {
        JET_BOOL => ColumnKind::Bool,
        JET_BYTE => ColumnKind::Byte,
        JET_INT => ColumnKind::Int,
        JET_LONG => ColumnKind::Long,
        JET_MONEY => ColumnKind::Money,
        JET_FLOAT => ColumnKind::Float,
        JET_DOUBLE => ColumnKind::Double,
        JET_DATETIME => ColumnKind::DateTime,
        JET_BINARY => ColumnKind::Binary,
        JET_TEXT | JET_MEMO => ColumnKind::Text,
        _ => ColumnKind::Text,
    }
}

pub struct MnyDatabase {
    data: Vec<u8>,
    pub tables: HashMap<String, MnyTable>,
    order: Vec<String>,
    data_pages: HashMap<usize, Vec<usize>>,
}

impl MnyDatabase {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_password(path, None)
    }

    /// Apre un file anche protetto da password MSISAM. Senza password un file
    /// protetto restituisce l'errore `PasswordRequired`, così l'interfaccia può
    /// chiederla e riprovare.
    pub fn open_with_password(
        path: impl AsRef<Path>,
        password: Option<&str>,
    ) -> Result<Self> {
        let data = fs::read(path.as_ref())?;
        Self::from_bytes_with_password(data, password)
    }

    pub fn from_bytes(data: Vec<u8>) -> Result<Self> {
        Self::from_bytes_with_password(data, None)
    }

    pub fn from_bytes_with_password(data: Vec<u8>, password: Option<&str>) -> Result<Self> {
        let data = if crate::mny_crypt::needs_password(&data) {
            let Some(password) = password else {
                return Err(anyhow!(
                    "{}",
                    crate::mny_crypt::CryptError::PasswordRequired
                ));
            };
            crate::mny_crypt::decrypt(&data, password).map_err(|e| anyhow!("{e}"))?
        } else if crate::mny_crypt::is_protected(&data) {
            crate::mny_crypt::decrypt(&data, password.unwrap_or(""))
                .map_err(|e| anyhow!("{e}"))?
        } else {
            data
        };
        if data.len() < PAGE_SIZE {
            return Err(anyhow!("file troppo piccolo per essere un database .mny"));
        }
        let hdr = &data[4..19.min(data.len())];
        if hdr != b"MSISAM Database" && !hdr.windows(4).any(|w| w == b"Jet\0") {
            // Header non standard: si tenta comunque la scansione delle pagine.
            if !hdr.windows(8).any(|w| w == b"Database") {
                return Err(anyhow!("intestazione database non riconosciuta"));
            }
        }
        let mut db = MnyDatabase {
            data,
            tables: HashMap::new(),
            order: Vec::new(),
            data_pages: HashMap::new(),
        };
        db.load_schema()?;
        Ok(db)
    }

    fn page(&self, n: usize) -> Option<&[u8]> {
        let start = n * PAGE_SIZE;
        self.data.get(start..start + PAGE_SIZE)
    }

    fn load_schema(&mut self) -> Result<()> {
        let pages = self.data.len() / PAGE_SIZE;
        let mut tdef_pages = Vec::new();
        let mut data_pages: HashMap<usize, Vec<usize>> = HashMap::new();
        for pg in 0..pages {
            let Some(p) = self.page(pg) else { continue };
            let b0 = p[0];
            let b1 = p[1];
            if b1 == 0x01 {
                if b0 == 0x02 {
                    tdef_pages.push(pg);
                } else if b0 == 0x01 {
                    let tdef_pg = u32::from_le_bytes([p[4], p[5], p[6], p[7]]) as usize;
                    data_pages.entry(tdef_pg).or_default().push(pg);
                }
            }
        }

        let mut tables: HashMap<String, MnyTable> = HashMap::new();
        let mut order = Vec::new();
        for pg in tdef_pages {
            let Some(p) = self.page(pg) else { continue };
            let mut off = 8usize;
            if off + 55 > PAGE_SIZE {
                continue;
            }
            let num_rows = u32::from_le_bytes([p[off + 8], p[off + 9], p[off + 10], p[off + 11]]) as usize;
            // Layout TDEF (Python di riferimento): dopo 4I (16 byte) + B + 3s + I + 8s + B
            // restano 3H (max_cols, n_var, n_cols) e 2I (n_idx, n_real_idx).
            let n_cols = u16::from_le_bytes([p[off + 37], p[off + 38]]) as usize;
            let n_real_idx =
                u32::from_le_bytes([p[off + 43], p[off + 44], p[off + 45], p[off + 46]]) as usize;
            off += 55 + n_real_idx * 12;
            if off + n_cols * 25 > PAGE_SIZE {
                continue;
            }
            let mut cols = Vec::with_capacity(n_cols);
            for _ in 0..n_cols {
                let col_type = p[off];
                // B(0) I(1..5) 4H(5..13): col_num e off_v sono le prime due word.
                let col_num = u16::from_le_bytes([p[off + 5], p[off + 6]]);
                let off_v = u16::from_le_bytes([p[off + 7], p[off + 8]]);
                cols.push(MnyColumn { name: format!("col_{}", col_num), col_type, num: col_num, off_v });
                off += 25;
            }
            let mut names = Vec::new();
            for _ in 0..n_cols {
                if off + 2 > PAGE_SIZE {
                    break;
                }
                let nlen = u16::from_le_bytes([p[off], p[off + 1]]) as usize;
                off += 2;
                if off + nlen > PAGE_SIZE {
                    break;
                }
                names.push(utf16le(&p[off..off + nlen]));
                off += nlen;
            }
            for (i, name) in names.into_iter().enumerate() {
                if let Some(c) = cols.get_mut(i) {
                    c.name = name;
                }
            }
            let mut table_name = cols
                .first()
                .map(|c| c.name.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| format!("tbl_{}", pg));
            if tables.contains_key(&table_name) {
                let mut suffix = 2;
                while tables.contains_key(&format!("{}_{}", table_name, suffix)) {
                    suffix += 1;
                }
                table_name = format!("{}_{}", table_name, suffix);
            }
            tables.insert(
                table_name.clone(),
                MnyTable { name: table_name.clone(), tdef_page: pg, num_rows, cols },
            );
            order.push(table_name);
        }
        self.tables = tables;
        self.order = order;
        self.data_pages = data_pages;
        Ok(())
    }

    pub fn list_tables(&self) -> Vec<String> {
        let mut v = self.order.clone();
        v.sort();
        v
    }

    pub fn table(&self, name: &str) -> Option<&MnyTable> {
        self.tables.get(name)
    }

    /// Legge tutte le righe valide di una tabella.
    pub fn read_table(&self, name: &str) -> Result<Vec<Row>> {
        let tbl = self.table(name).ok_or_else(|| anyhow!("tabella '{}' non trovata", name))?;
        let Some(pages) = self.data_pages.get(&tbl.tdef_page) else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for &pg in pages {
            let Some(p) = self.page(pg) else { continue };
            let num_rows = u16::from_le_bytes([p[12], p[13]]) as usize;
            if num_rows == 0 {
                continue;
            }
            let mut raw_slots = Vec::with_capacity(num_rows);
            for i in 0..num_rows {
                let at = 14 + i * 2;
                if at + 2 > PAGE_SIZE {
                    break;
                }
                raw_slots.push(u16::from_le_bytes([p[at], p[at + 1]]));
            }
            let mut offsets: Vec<usize> = raw_slots
                .iter()
                .filter(|s| *s & 0x8000 == 0)
                .map(|s| (s & 0x1FFF) as usize)
                .collect();
            offsets.sort_unstable();
            offsets.dedup();
            for slot in &raw_slots {
                if slot & 0x8000 != 0 {
                    continue;
                }
                let start = (slot & 0x1FFF) as usize;
                let Some(idx) = offsets.iter().position(|o| *o == start) else { continue };
                let end = offsets.get(idx + 1).copied().unwrap_or(PAGE_SIZE);
                if end <= start || end > PAGE_SIZE {
                    continue;
                }
                if let Some(row) = decode_row(&p[start..end], tbl) {
                    out.push(row);
                }
            }
        }
        Ok(out)
    }
}

fn decode_row(bytes: &[u8], tbl: &MnyTable) -> Option<Row> {
    if bytes.len() < 6 {
        return None;
    }
    let num_cols = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    let null_len = (num_cols + 7) / 8;
    if bytes.len() <= null_len + 2 {
        return None;
    }
    let var_end = bytes.len() - null_len - 2;
    let var_len = u16::from_le_bytes([bytes[var_end], bytes[var_end + 1]]) as usize;
    let var_start = var_end as isize - ((var_len + 1) * 2) as isize;
    if var_start < 2 {
        return None;
    }
    let var_start = var_start as usize;
    let mut raw = Vec::with_capacity(var_len + 1);
    for i in 0..=var_len {
        let at = var_start + i * 2;
        if at + 2 > bytes.len() {
            return None;
        }
        raw.push(u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize);
    }
    raw.reverse(); // gli offset variabili sono memorizzati in ordine inverso

    let mut row = HashMap::new();
    for col in &tbl.cols {
        let ov = col.off_v as usize;
        let value = if ov + 1 >= raw.len() {
            Value::Null
        } else {
            let s = raw[ov];
            let e = raw[ov + 1];
            if e <= s || s >= bytes.len() {
                Value::Null
            } else {
                decode_value(&bytes[s..e.min(bytes.len())], col.col_type)
            }
        };
        row.insert(col.name.clone(), value);
    }
    Some(row)
}

fn decode_value(chunk: &[u8], col_type: u8) -> Value {
    if chunk.is_empty() {
        return Value::Null;
    }
    match column_kind(col_type) {
        ColumnKind::Bool => Value::Int((chunk[0] != 0) as i64),
        ColumnKind::Byte => Value::Int(chunk[0] as i64),
        ColumnKind::Int => {
            if chunk.len() >= 2 {
                Value::Int(i16::from_le_bytes([chunk[0], chunk[1]]) as i64)
            } else {
                Value::Null
            }
        }
        ColumnKind::Long => {
            if chunk.len() >= 4 {
                let v = i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as i64;
                if v == -1 {
                    Value::Null
                } else {
                    Value::Int(v)
                }
            } else {
                Value::Null
            }
        }
        ColumnKind::Money => {
            if chunk.len() >= 8 {
                let raw = i64::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7]]);
                Value::Float((raw as f64 / 10000.0 * 100.0).round() / 100.0)
            } else {
                Value::Null
            }
        }
        ColumnKind::Float => {
            if chunk.len() >= 4 {
                let v = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                Value::Float((v as f64 * 10000.0).round() / 10000.0)
            } else {
                Value::Null
            }
        }
        ColumnKind::Double => {
            if chunk.len() >= 8 {
                Value::Float(f64::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7]]))
            } else {
                Value::Null
            }
        }
        ColumnKind::DateTime => {
            if chunk.len() >= 8 {
                let days = f64::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7]]);
                if days > 0.0 && days < 100000.0 {
                    let base = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap();
                    base.checked_add_signed(Duration::days(days as i64))
                        .map(Value::Date)
                        .unwrap_or(Value::Null)
                } else {
                    Value::Null
                }
            } else {
                Value::Null
            }
        }
        ColumnKind::Binary => Value::Bytes(chunk.to_vec()),
        ColumnKind::Text => {
            let s = utf16le(chunk);
            if s.is_empty() {
                Value::Null
            } else {
                Value::Text(s)
            }
        }
    }
}

fn utf16le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let s: String = char::decode_utf16(units)
        .map(|r| r.unwrap_or('\u{FFFD}'))
        .collect();
    s.trim_matches('\0').trim().to_string()
}

/// Statistiche dell'importazione, mostrate nel dialogo di esito.
#[derive(Debug, Default, Clone)]
pub struct ImportReport {
    /// Valuta base riconosciuta dai conti dell'archivio (`EUR`, `ITL`, …).
    pub base_currency: String,
    pub accounts: usize,
    pub categories: usize,
    pub transactions: usize,
    /// Serie ricorrenti di `htrn` (`frq` impostato) importate come scadenze.
    pub scheduled: usize,
    pub securities: usize,
    pub holdings: usize,
    pub investments: usize,
    pub budgets: usize,
    pub source: String,
}

fn s(row: &Row, key: &str) -> String {
    row.get(key).and_then(|v| v.as_str()).unwrap_or("").trim().to_string()
}

fn i(row: &Row, key: &str) -> Option<i64> {
    row.get(key).and_then(|v| v.as_i64())
}

fn f(row: &Row, key: &str) -> Option<f64> {
    row.get(key).and_then(|v| v.as_f64())
}

/// Testo realmente leggibile: i campi memo possono contenere dati binari e
/// vanno scartati invece di finire nel modello con caratteri di controllo.
fn printable(text: &str) -> Option<String> {
    if text.is_empty() || text.chars().any(|c| c.is_control() || c == '\u{FFFD}') {
        return None;
    }
    Some(text.to_string())
}

/// Primo valore testuale non vuoto fra più nomi di colonna possibili: le
/// versioni di Money non usano ovunque lo stesso nome.
fn first_s(row: &Row, keys: &[&str]) -> String {
    for key in keys {
        let value = s(row, key);
        if !value.is_empty() {
            return value;
        }
    }
    String::new()
}

fn first_i(row: &Row, keys: &[&str]) -> Option<i64> {
    keys.iter().find_map(|key| i(row, key))
}

fn first_f(row: &Row, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| f(row, key))
}

fn first_d(row: &Row, keys: &[&str]) -> Option<NaiveDate> {
    keys.iter().find_map(|key| d(row, key))
}

/// Tipo di conto. Nei file Money 2000 il tipo è la colonna `at` di `hacct`
/// (sottotipo in `ast`): 0/1/2 bancari e contanti, 3 registro fatture,
/// 5 conto investimenti. Le versioni successive di Money usavano nomi diversi,
/// quindi si accettano anche i nomi alternativi; se il campo manca si ricade
/// sull'euristica storica basata sull'id del conto.
fn account_kind(row: &Row, id: i64) -> AccountKind {
    let raw = first_i(
        row,
        &["at", "acctType", "nType", "hacctType", "type", "nAcctType"],
    );
    match raw {
        Some(3) => AccountKind::Invoice,
        Some(4) => AccountKind::CreditCard,
        Some(5) => AccountKind::Investment,
        Some(6) => AccountKind::Loan,
        Some(7) => AccountKind::Asset,
        Some(8) => AccountKind::Cash,
        Some(0..=2) => AccountKind::Bank,
        _ => {
            if matches!(id, 1 | 9 | 10) {
                AccountKind::Investment
            } else if id == 11 {
                AccountKind::Invoice
            } else {
                AccountKind::Bank
            }
        }
    }
}

/// Tipo di titolo dai codici `sct` di `hsec`.
fn security_kind(row: &Row) -> &'static str {
    match i(row, "sct") {
        Some(0) => "fondo",
        Some(1) => "obbligazione",
        Some(2) => "certificato",
        Some(3) => "titolo",
        Some(6) => "indice",
        _ => "titolo",
    }
}

/// Azione di un movimento di investimento dal campo `act`; se assente si
/// deduce dal segno dell'importo.
fn invest_kind(row: &Row, amount: f64) -> InvestKind {
    match i(row, "act") {
        Some(1) => InvestKind::Sell,
        Some(2) => InvestKind::Reinvest,
        Some(3) => InvestKind::Split,
        Some(4) => InvestKind::AddShares,
        Some(5) => InvestKind::RemoveShares,
        // `act`=0 è l'acquisto: Money registra il denaro che esce (importo
        // negativo), quindi il segno conferma, non contraddice. Leggerlo al
        // contrario trasformava ogni acquisto in una vendita.
        Some(0) => InvestKind::Buy,
        _ if amount < 0.0 => InvestKind::Buy,
        _ if amount > 0.0 => InvestKind::Sell,
        _ => InvestKind::AddShares,
    }
}

fn d(row: &Row, key: &str) -> Option<NaiveDate> {
    match row.get(key) {
        Some(Value::Date(d)) => Some(*d),
        Some(Value::Text(t)) => crate::model::parse_date(t),
        _ => None,
    }
}

/// True se il file richiede una password prima di poterlo leggere.
pub fn requires_password(path: impl AsRef<Path>) -> bool {
    fs::read(path.as_ref())
        .map(|data| crate::mny_crypt::needs_password(&data))
        .unwrap_or(false)
}

/// Unità e passo di una serie ricorrente di `htrn`.
///
/// `frq` è l'unità (2 = ogni due settimane: il resto dell'applicazione conosce
/// solo le unità più `every`, non una stringa «quindicinale» che nessuno sa
/// avanzare). `cFrqInst` dice quante occorrenze cadono in quell'unità: 1 = una
/// per unità, 0,5 = una ogni due — è il caso delle tre serie di trasferimento
/// e della rata del parrucchiere, che l'originale mostra ogni due mesi e che
/// senza questo campo finivano tutte su `every` = 1. Le frequenze multiple
/// (2 = due volte al mese o all'anno) non hanno un equivalente con un `every`
/// intero e restano sull'unità singola.
fn recurrence_of(frq: i64, instances: Option<f64>) -> (&'static str, u32) {
    let (unit, base) = match frq {
        1 => ("weekly", 1),
        2 => ("weekly", 2),
        3 => ("monthly", 1),
        4 => ("quarterly", 1),
        5 => ("yearly", 1),
        _ => ("", 1),
    };
    let every = match instances {
        Some(n) if n > 0.0 && n < 1.0 => ((base as f64 / n).round() as u32).max(1),
        _ => base,
    };
    (unit, every)
}

/// Importa un file `.mny` nel database applicativo, sostituendo i dati esistenti.
pub fn import_mny(db: &mut Db, path: impl AsRef<Path>) -> Result<ImportReport> {
    import_mny_with_password(db, path, None)
}

/// Come `import_mny`, ma accetta la password dei file MSISAM protetti.
pub fn import_mny_with_password(
    db: &mut Db,
    path: impl AsRef<Path>,
    password: Option<&str>,
) -> Result<ImportReport> {
    let path = path.as_ref();
    let mny = MnyDatabase::open_with_password(path, password)?;
    let mut report = ImportReport { source: path.display().to_string(), ..Default::default() };

    let accounts_rows = mny.read_table("hacct")?;
    let categories_rows = mny.read_table("hcat")?;
    let securities_rows = mny.read_table("hsec")?;
    let tx_rows = mny.read_table("htrn")?;
    let payees_rows = mny.read_table("hpay")?;
    let lot_rows = mny.read_table("hlot").unwrap_or_default();
    let price_rows = mny.read_table("hsp").unwrap_or_default();
    let budget_rows = mny.read_table("hbgtitm").unwrap_or_default();
    // Tabelle necessarie ai conti di investimento. Sono opzionali: un file
    // senza portafoglio deve comunque importare conti e operazioni.
    let quote_rows = mny.read_table("hsoq").unwrap_or_default();
    let currency_rows = mny.read_table("hcrnc").unwrap_or_default();
    let institution_rows = mny.read_table("hfi").unwrap_or_default();
    // Ragione sociale del modulo fatture: è il titolo della pagina Fatturazione
    // dell'originale («riccardo lastella» sull'archivio di riferimento).
    let company = mny
        .read_table("hUKInvCompany")
        .unwrap_or_default()
        .first()
        .map(|r| first_s(r, &["szCompanyName"]))
        .unwrap_or_default();

    let payees: HashMap<i64, String> = payees_rows
        .iter()
        .filter_map(|r| i(r, "hpay").map(|id| (id, s(r, "szFull"))))
        .collect();
    let cat_names: HashMap<i64, String> = categories_rows
        .iter()
        .filter_map(|r| i(r, "hcat").map(|id| (id, s(r, "szFull"))))
        .collect();
    let cat_parents: HashMap<i64, Option<i64>> = categories_rows
        .iter()
        .filter_map(|r| i(r, "hcat").map(|id| (id, i(r, "hcatParent"))))
        .collect();
    let currencies: HashMap<i64, String> = currency_rows
        .iter()
        .filter_map(|r| {
            let id = i(r, "hcrnc")?;
            let iso = first_s(r, &["szIsoCode", "szSymbol", "szName"]);
            if iso.is_empty() {
                None
            } else {
                Some((id, iso))
            }
        })
        .collect();
    let institutions: HashMap<i64, String> = institution_rows
        .iter()
        .filter_map(|r| i(r, "hfi").map(|id| (id, s(r, "szFull"))))
        .collect();

    let mut accounts = Vec::new();
    for r in &accounts_rows {
        let Some(id) = i(r, "hacct") else { continue };
        let kind = account_kind(r, id);
        let name = first_s(r, &["szFull", "szName", "name"]);
        let mut a = Account::new(
            if name.is_empty() { format!("Conto {}", id) } else { name },
            kind,
        );
        a.id = id;
        a.currency = first_s(r, &["szCurr", "currency", "szCurrency"]);
        if a.currency.is_empty() {
            // Nei file Money la valuta è un id verso `hcrnc`, non una stringa.
            a.currency = i(r, "hcrnc")
                .and_then(|c| currencies.get(&c).cloned())
                .unwrap_or_else(|| "ITL".into());
        }
        a.opening_balance = Money::from_cents(
            (first_f(r, &["amtOpen", "amtOpening", "amtStart"]).unwrap_or(0.0) * 100.0).round()
                as i64,
        );
        a.number = first_s(r, &["szAcct", "szNumber", "szAccountNo", "acctNo"]);
        if a.number.is_empty() {
            // `mNum` è un campo memo (t12) che in molti archivi contiene byte
            // binari, non testo: senza il filtro il numero del conto arrivava
            // nel modello come sequenza di caratteri incomprensibile.
            a.number = printable(&first_s(r, &["mNum", "szIdMost"])).unwrap_or_default();
        }
        a.institution = first_s(r, &["szInstitution", "szBank", "szInst", "institution"]);
        if a.institution.is_empty() {
            a.institution = i(r, "hfi")
                .and_then(|f| institutions.get(&f).cloned())
                .unwrap_or_default();
        }
        a.note = first_s(r, &["szMemo", "szNote", "memo", "note"]);
        a.closed = i(r, "fClosed").map(|v| v != 0).unwrap_or(false);
        // Conto di cassa collegato e natura pensionistica: sono i due campi
        // che decidono riga di cassa e saldo del conto titoli.
        a.linked_account_id = i(r, "hacctRel");
        a.retirement = i(r, "fEmpMatch").is_some() || i(r, "hcatEmpMatch").is_some();
        accounts.push(a);
    }

    let mut categories = Vec::new();
    for r in &categories_rows {
        let Some(id) = i(r, "hcat") else { continue };
        let parent = i(r, "hcatParent");
        categories.push(Category {
            id,
            name: cat_names.get(&id).cloned().unwrap_or_else(|| format!("Categoria {}", id)),
            kind: CategoryKind::Expense,
            parent_id: parent,
        });
    }
    // Classifica reddito/spesa risalendo la gerarchia (radice 130 = REDDITO).
    for c in categories.iter_mut() {
        let mut cur = c.parent_id;
        let mut depth = 0;
        while let Some(p) = cur {
            if p == 130 {
                c.kind = CategoryKind::Income;
                break;
            }
            if let Some(next) = cat_parents.get(&p).copied().flatten() {
                cur = Some(next);
            } else {
                cur = None;
            }
            depth += 1;
            if depth > 20 {
                break;
            }
        }
        if c.name.eq_ignore_ascii_case("REDDITO") {
            c.kind = CategoryKind::Income;
        }
    }

    let mut securities = Vec::new();
    let mut latest_price: HashMap<i64, Price> = HashMap::new();
    let mut prices_by_date: Vec<(i64, NaiveDate, Price)> = Vec::new();
    for r in &price_rows {
        if let (Some(id), Some(price)) = (i(r, "hsec"), f(r, "dPrice")) {
            if let Some(date) = d(r, "dt") {
                prices_by_date.push((id, date, Price::from_float(price)));
            }
        }
    }
    prices_by_date.sort_by_key(|(_, date, _)| *date);
    for (id, _, price) in &prices_by_date {
        latest_price.insert(*id, *price);
    }
    // «Data odierna» per l'archivio è il giorno della sua ultima quotazione:
    // la rendita dall'inizio dell'anno si misura dall'ultimo prezzo di prima,
    // non da un orologio che l'archivio non conosce.
    let year_start = prices_by_date
        .iter()
        .map(|(_, date, _)| date.year())
        .max()
        .and_then(|year| NaiveDate::from_ymd_opt(year, 1, 1));
    let mut prev_year_price: HashMap<i64, Price> = HashMap::new();
    if let Some(first) = year_start {
        for (id, date, price) in &prices_by_date {
            if *date < first {
                prev_year_price.insert(*id, *price);
            }
        }
    }
    // Il simbolo è UNIQUE nello schema: i titoli senza simbolo ricevono
    // `SEC<id>` e gli eventuali duplicati un suffisso, così nessun titolo va perso.
    let mut used_symbols: HashSet<String> = HashSet::new();
    for r in &securities_rows {
        let Some(id) = i(r, "hsec") else { continue };
        let mut symbol = s(r, "szSymbol");
        if symbol.is_empty() {
            symbol = format!("SEC{}", id);
        }
        if !used_symbols.insert(symbol.clone()) {
            symbol = format!("{}-{}", symbol, id);
            used_symbols.insert(symbol.clone());
        }
        securities.push(Security {
            id,
            symbol,
            name: s(r, "szFull"),
            kind: security_kind(r).into(),
            price: latest_price.get(&id).copied().unwrap_or(Price::ZERO),
            prev_close: Price::ZERO,
            prev_year_close: prev_year_price.get(&id).copied().unwrap_or(Price::ZERO),
        });
    }
    let symbols: HashMap<i64, String> =
        securities.iter().map(|s| (s.id, s.symbol.clone())).collect();

    // ----------------------------------------------------------------
    // Movimenti di investimento (`htrn` con `hsec`): acquisti, vendite,
    // reinvestimenti, frazionamenti e aggiunte/prelievi di quote.
    // Le quote vengono ricostruite, nell'ordine, da `hlot` (lotto -> acquisto),
    // dalla giacenza `hsoq` e infine da importo/prezzo. Tutto offline: gli
    // ultimi prezzi arrivano da `hsp`, nessuna quotazione viene scaricata.
    // ----------------------------------------------------------------
    let htrn_amounts: HashMap<i64, f64> = tx_rows
        .iter()
        .filter_map(|r| i(r, "htrn").map(|id| (id, f(r, "amt").unwrap_or(0.0))))
        .collect();
    let mut pair_tx_count: HashMap<(i64, i64), usize> = HashMap::new();
    for r in &tx_rows {
        if let (Some(account), Some(security)) = (i(r, "hacct"), i(r, "hsec")) {
            *pair_tx_count.entry((account, security)).or_default() += 1;
        }
    }
    // Giacenza per conto/titolo: in `hsoq` la riga con `hacct` è quella del
    // conto, quella senza conto è il totale del monitoraggio.
    let mut qty_by_pair: HashMap<(i64, i64), f64> = HashMap::new();
    for r in &quote_rows {
        if let (Some(account), Some(security)) = (i(r, "hacct"), i(r, "hsec")) {
            let qty = f(r, "dQty").unwrap_or(0.0);
            if qty.abs() > 1e-9 {
                qty_by_pair.insert((account, security), qty);
            }
        }
    }
    let mut lot_qty_by_tx: HashMap<i64, f64> = HashMap::new();
    let mut lot_cost_by_tx: HashMap<i64, Money> = HashMap::new();
    for r in &lot_rows {
        let Some(buy) = i(r, "htrnBuy") else { continue };
        let qty = f(r, "qty").unwrap_or(0.0);
        if qty.abs() <= 1e-9 {
            continue;
        }
        *lot_qty_by_tx.entry(buy).or_default() += qty;
        if let Some(amount) = htrn_amounts.get(&buy).copied() {
            if amount.abs() > 0.0 {
                *lot_cost_by_tx.entry(buy).or_default() +=
                    Money::from_cents((amount.abs() * 100.0).round() as i64);
            }
        }
    }

    let mut invest_txs: Vec<InvestmentTx> = Vec::new();
    let mut shares_by_htrn: HashMap<i64, f64> = HashMap::new();
    for r in &tx_rows {
        let Some(id) = i(r, "htrn") else { continue };
        let (Some(account_id), Some(security_id)) = (i(r, "hacct"), i(r, "hsec")) else {
            continue;
        };
        let Some(date) = d(r, "dt") else { continue };
        let amount = f(r, "amt").unwrap_or(0.0);
        let unit_price = f(r, "ps").unwrap_or(0.0);
        let mut shares = lot_qty_by_tx.get(&id).copied().unwrap_or(0.0);
        if shares.abs() <= 1e-9
            && pair_tx_count.get(&(account_id, security_id)).copied().unwrap_or(0) == 1
        {
            shares = qty_by_pair.get(&(account_id, security_id)).copied().unwrap_or(0.0);
        }
        if shares.abs() <= 1e-9 && unit_price.abs() > 1e-9 && amount.abs() > 1e-9 {
            shares = amount.abs() / unit_price.abs();
        }
        let kind = invest_kind(r, amount);
        let price = if unit_price.abs() > 1e-9 {
            Money::from_cents((unit_price * 100.0).round() as i64)
        } else if shares.abs() > 1e-9 && amount.abs() > 1e-9 {
            Money::from_cents((amount.abs() / shares * 100.0).round() as i64)
        } else {
            latest_price
                .get(&security_id)
                .map(|p| p.money())
                .unwrap_or(Money::ZERO)
        };
        shares_by_htrn.insert(id, shares);
        invest_txs.push(InvestmentTx {
            id: 0,
            account_id,
            security_id,
            date,
            kind,
            shares,
            price,
            fee: Money::ZERO,
            amount: Money::from_cents((amount.abs() * 100.0).round() as i64),
            memo: first_s(r, &["mMemo", "mComment"]),
            tx_id: Some(id),
        });
    }

    let mut transactions = Vec::new();
    // `frq` segna la riga di una serie (bolletta o pagamento ricorrente), non
    // un'operazione avvenuta: importarla come operazione la contava due volte,
    // una come serie e una come occorrenza. Va in `scheduled`.
    let mut scheduled = Vec::new();
    for r in &tx_rows {
        let Some(id) = i(r, "htrn") else { continue };
        let Some(account_id) = i(r, "hacct") else { continue };
        let Some(date) = d(r, "dt") else { continue };
        let amount = f(r, "amt").unwrap_or(0.0);
        if let Some(frq) = i(r, "frq") {
            let payee = i(r, "hpay")
                .and_then(|p| payees.get(&p).cloned())
                .unwrap_or_default();
            let (recurrence, every) = recurrence_of(frq, f(r, "cFrqInst"));
            scheduled.push(Scheduled {
                id,
                account_id,
                due_date: date,
                amount: Money::from_cents((amount * 100.0).round() as i64),
                payee,
                category_id: i(r, "hcat").filter(|c| cat_names.contains_key(c)),
                recurrence: recurrence.into(),
                every,
                anchor_day: date.day(),
                remaining: i(r, "cpmtsRemaining").map(|v| v.max(0) as u32),
                auto: false,
                notice: 0,
                memo: first_s(r, &["mMemo", "mComment", "szMemo", "memo", "szNote"]),
                splits: Vec::new(),
            });
            // Le serie di investimento restano anche come movimento: la
            // ricostruzione delle posizioni si appoggia a quelle righe.
            if i(r, "hsec").is_some() {
                // resta un'operazione
            } else {
                continue;
            }
        }
        // `grftt` con il bit 0x1000 segna l'occorrenza di una serie non ancora
        // registrata: Money la mostra nel registro ma **non la conta nel
        // saldo**. Importandola si contava due volte lo stesso trasferimento
        // (serie più occorrenza) e la cassa della Società Finanziaria veniva
        // 8 milioni più alta dell'originale.
        if i(r, "grftt").map(|f| f & 0x1000 != 0).unwrap_or(false) {
            continue;
        }
        let security_id = i(r, "hsec");
        let mut payee = i(r, "hpay").and_then(|p| payees.get(&p).cloned()).unwrap_or_default();
        if payee.is_empty() {
            if let Some(sec) = security_id {
                let symbol = symbols.get(&sec).cloned().unwrap_or_else(|| format!("SEC{}", sec));
                payee = format!("{} {}", invest_kind(r, amount).label(), symbol);
            }
        }
        transactions.push(Transaction {
            id,
            account_id,
            date,
            amount: Money::from_cents((amount * 100.0).round() as i64),
            payee,
            category_id: i(r, "hcat").filter(|c| cat_names.contains_key(c)),
            memo: first_s(r, &["mMemo", "mComment", "szMemo", "memo", "szNote"]),
            number: first_s(r, &["szId", "szNumber", "number"]),
            cleared: matches!(i(r, "cs"), Some(1..=3)),
            transfer_account_id: i(r, "hacctLink"),
            security_id,
            shares: shares_by_htrn.get(&id).copied().unwrap_or(0.0),
        });
    }
    transactions.sort_by_key(|t| (t.date, t.id));

    // ----------------------------------------------------------------
    // Posizioni di apertura. I lotti gia coperti da un movimento importato
    // non vengono duplicati: `holdings` contiene solo la parte di giacenza
    // che i movimenti non spiegano, cosi il libro FIFO non conta due volte.
    // ----------------------------------------------------------------
    let mut net_by_pair: HashMap<(i64, i64), f64> = HashMap::new();
    for t in &invest_txs {
        let sign = match t.kind {
            InvestKind::Sell | InvestKind::RemoveShares => -1.0,
            InvestKind::Buy | InvestKind::Reinvest | InvestKind::AddShares => 1.0,
            InvestKind::Split | InvestKind::Adjust => 0.0,
        };
        *net_by_pair.entry((t.account_id, t.security_id)).or_default() += t.shares * sign;
    }
    let mut opening_by_pair: HashMap<(i64, i64), (f64, Money, NaiveDate)> = HashMap::new();
    let default_date = NaiveDate::from_ymd_opt(1999, 1, 1).unwrap();
    for ((account_id, security_id), qty) in &qty_by_pair {
        let explained = net_by_pair.get(&(*account_id, *security_id)).copied().unwrap_or(0.0);
        let residual = qty - explained;
        if residual.abs() <= 1e-9 {
            continue;
        }
        let price = latest_price.get(security_id).copied().unwrap_or(Price::ZERO);
        let date = invest_txs
            .iter()
            .filter(|t| t.account_id == *account_id && t.security_id == *security_id)
            .map(|t| t.date)
            .min()
            .unwrap_or(default_date);
        opening_by_pair.insert(
            (*account_id, *security_id),
            (residual, price.value(residual), date),
        );
    }
    // Lotti non collegati a un'operazione importata (acquisti precedenti al
    // periodo presente nel file): restano posizioni di apertura.
    for r in &lot_rows {
        let (Some(account_id), Some(security_id)) = (i(r, "hacct"), i(r, "hsec")) else {
            continue;
        };
        let qty = f(r, "qty").unwrap_or(0.0);
        if qty.abs() <= 1e-9 {
            continue;
        }
        let linked = i(r, "htrnBuy");
        if linked
            .map(|id| invest_txs.iter().any(|t| t.tx_id == Some(id)))
            .unwrap_or(false)
        {
            continue;
        }
        let price = latest_price.get(&security_id).copied().unwrap_or(Price::ZERO);
        let cost = linked
            .and_then(|id| htrn_amounts.get(&id).copied())
            .map(|v| Money::from_cents((v.abs() * 100.0).round() as i64))
            .unwrap_or_else(|| price.value(qty));
        let date = d(r, "dtBuy").unwrap_or(default_date);
        let entry = opening_by_pair
            .entry((account_id, security_id))
            .or_insert((0.0, Money::ZERO, date));
        entry.0 += qty;
        entry.1 += cost;
        if date < entry.2 {
            entry.2 = date;
        }
    }
    let mut holdings = Vec::new();
    let mut opening_keys: Vec<(i64, i64)> = opening_by_pair.keys().copied().collect();
    opening_keys.sort_unstable();
    for (n, key) in opening_keys.into_iter().enumerate() {
        let (shares, cost_basis, date) = opening_by_pair[&key];
        holdings.push(Holding {
            id: n as i64 + 1,
            account_id: key.0,
            security_id: key.1,
            shares,
            cost_basis,
            date,
        });
    }
    report.holdings = {
        let mut keys: HashSet<(i64, i64)> = net_by_pair
            .iter()
            .filter(|(_, shares)| shares.abs() > 1e-9)
            .map(|(key, _)| *key)
            .collect();
        keys.extend(opening_by_pair.keys().copied());
        keys.len()
    };
    report.investments = invest_txs.len();

    // Sostituzione atomica dei dati.
    let tx = db.conn.transaction()?;
    // L'import sostituisce l'intero file personale: si svuotano anche le
    // tabelle collegate (fatture, scadenze, prestiti, estratti) perché i loro
    // riferimenti ai conti cancellati resterebbero appesi.
    tx.execute_batch(
        "DELETE FROM investment_tx; DELETE FROM tx_splits; DELETE FROM transactions;
         DELETE FROM holdings; DELETE FROM budgets; DELETE FROM securities;
         DELETE FROM categories; DELETE FROM invoice_lines; DELETE FROM invoices;
         DELETE FROM parties; DELETE FROM scheduled_splits; DELETE FROM scheduled;
         DELETE FROM loan_plan; DELETE FROM loan_terms; DELETE FROM ofx_import;
         DELETE FROM accounts;",
    )?;
    for a in &accounts {
        tx.execute(
            "INSERT INTO accounts(id,name,kind,currency,opening_balance,number,institution,note,closed,
                                linked_account_id,retirement)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            rusqlite::params![
                a.id,
                a.name,
                a.kind.as_str(),
                a.currency,
                a.opening_balance.cents(),
                a.number,
                a.institution,
                a.note,
                a.closed as i32,
                a.linked_account_id,
                a.retirement as i32
            ],
        )?;
    }
    for c in &categories {
        tx.execute(
            "INSERT INTO categories(id,name,kind,parent_id) VALUES(?1,?2,?3,?4)",
            rusqlite::params![c.id, c.name, c.kind.as_str(), c.parent_id],
        )?;
    }
    for sec in &securities {
        tx.execute(
            "INSERT INTO securities(id,symbol,name,kind,price,prev_close,prev_year_close)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            rusqlite::params![
                sec.id,
                sec.symbol,
                sec.name,
                sec.kind,
                sec.price.milli(),
                sec.prev_close.milli(),
                sec.prev_year_close.milli()
            ],
        )?;
    }
    for t in &transactions {
        tx.execute(
            "INSERT INTO transactions(id,account_id,date,amount,payee,category_id,memo,number,
             cleared,transfer_account_id,security_id,shares)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            rusqlite::params![
                t.id,
                t.account_id,
                t.date.to_string(),
                t.amount.cents(),
                t.payee,
                t.category_id,
                t.memo,
                t.number,
                t.cleared as i32,
                t.transfer_account_id,
                t.security_id,
                t.shares
            ],
        )?;
    }
    for s in &scheduled {
        // Il passo (`every`), l'ancoraggio e le rate residue fanno parte della
        // serie: senza scriverli le colonne restavano ai valori predefiniti e
        // ogni serie importata diventava mensile con il giorno della rata.
        tx.execute(
            "INSERT INTO scheduled(id,account_id,due_date,amount,payee,category_id,recurrence,memo,every,anchor_day,remaining,auto,notice)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            rusqlite::params![
                s.id,
                s.account_id,
                s.due_date.to_string(),
                s.amount.cents(),
                s.payee,
                s.category_id,
                s.recurrence,
                s.memo,
                s.every as i64,
                s.anchor_day as i64,
                s.remaining.map(|n| n as i64),
                s.auto as i32,
                s.notice as i64
            ],
        )?;
    }
    report.scheduled = scheduled.len();
    for h in &holdings {
        tx.execute(
            "INSERT INTO holdings(id,account_id,security_id,shares,cost_basis,date) VALUES(?1,?2,?3,?4,?5,?6)",
            rusqlite::params![h.id, h.account_id, h.security_id, h.shares, h.cost_basis.cents(), h.date.to_string()],
        )?;
    }
    for m in &invest_txs {
        tx.execute(
            "INSERT INTO investment_tx(account_id,security_id,date,kind,shares,price,fee,amount,memo,tx_id)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                m.account_id,
                m.security_id,
                m.date.to_string(),
                m.kind.as_str(),
                m.shares,
                m.price.cents(),
                m.fee.cents(),
                m.amount.cents(),
                m.memo,
                m.tx_id
            ],
        )?;
    }
    let mut budgets = 0usize;
    for r in &budget_rows {
        let Some(cat) = first_i(r, &["hcat", "hcatBudget", "category"]) else {
            continue;
        };
        let monthly = first_f(r, &["amtMonthly", "amtBudget", "amt", "dAmount"]).unwrap_or(0.0);
        if monthly <= 0.0 {
            continue;
        }
        let month = if let Some(date) = first_d(r, &["dt", "dtMonth", "date"]) {
            date.format("%Y-%m").to_string()
        } else if let (Some(year), Some(month)) = (first_i(r, &["year", "nYear"]), first_i(r, &["month", "nMonth"])) {
            format!("{:04}-{:02}", year, month.clamp(1, 12))
        } else {
            "2000-01".to_string()
        };
        tx.execute(
            "INSERT OR REPLACE INTO budgets(category_id,month,amount) VALUES(?1,?2,?3)",
            rusqlite::params![cat, month, (monthly * 100.0).round() as i64],
        )?;
        budgets += 1;
    }
    tx.execute(
        "INSERT OR REPLACE INTO settings(key,value) VALUES('last_mny_import',?1)",
        rusqlite::params![path.display().to_string()],
    )?;
    // La valuta dell'archivio è quella dei suoi conti: Money tiene conti e
    // operazioni nella valuta base, salvo quelli aperti in valuta estera.
    // Senza questa riga un archivio in euro si apriva con «Lit» addosso,
    // perché il guscio ripiegava sul valore predefinito.
    let base_currency = {
        let mut conta: HashMap<String, usize> = HashMap::new();
        for a in &accounts {
            *conta.entry(a.currency.clone()).or_default() += 1;
        }
        conta
            .into_iter()
            .max_by(|(ca, na), (cb, nb)| na.cmp(nb).then_with(|| cb.cmp(ca)))
            .map(|(codice, _)| codice)
            .unwrap_or_else(|| "ITL".into())
    };
    tx.execute(
        "INSERT OR REPLACE INTO settings(key,value) VALUES('base_currency',?1)",
        rusqlite::params![base_currency],
    )?;
    if !company.trim().is_empty() {
        tx.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('societa',?1)",
            rusqlite::params![company.trim()],
        )?;
    }
    tx.commit()?;
    report.base_currency = base_currency;

    report.accounts = accounts.len();
    report.categories = categories.len();
    report.transactions = transactions.len();
    report.securities = securities.len();
    report.budgets = budgets;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::investments;

    fn sample() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.mny")
    }

    #[test]
    fn legge_schema_e_tabelle() {
        let db = MnyDatabase::open(sample()).unwrap();
        let tables = db.list_tables();
        assert!(tables.len() >= 70, "tabelle trovate: {}", tables.len());
        assert!(db.table("htrn").is_some());
        assert!(db.table("hacct").is_some());
        assert_eq!(db.table("htrn").unwrap().num_rows, 701);
    }

    #[test]
    fn legge_conteggi_reali() {
        let db = MnyDatabase::open(sample()).unwrap();
        assert_eq!(db.read_table("hacct").unwrap().len(), 11);
        assert_eq!(db.read_table("hcat").unwrap().len(), 106);
        assert_eq!(db.read_table("htrn").unwrap().len(), 701);
        assert_eq!(db.read_table("hsec").unwrap().len(), 62);
        assert_eq!(db.read_table("hpay").unwrap().len(), 9);
    }

    /// L'import sostituisce il file personale: i dati di lavoro precedenti
    /// (fatture, scadenze, prestiti) non devono sopravvivere con riferimenti
    /// a conti che non esistono più.
    #[test]
    fn import_sostituisce_anche_i_dati_collegati() {
        let path = sample();
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(true).unwrap();
        // Dati di lavoro preesistenti: una fattura e una scadenza legate ai
        // conti dell'archivio di esempio.
        let account = app.accounts().unwrap()[0].id;
        app.conn
            .execute(
                "INSERT INTO invoices(kind,number,date,due_date,paid,notes)
                 VALUES('sale','1/2026','2026-01-10','2026-02-10',0,'')",
                [],
            )
            .unwrap();
        app.conn
            .execute(
                "INSERT INTO scheduled(account_id,due_date,amount,payee,recurrence,memo)
                 VALUES(?1,'2026-01-15',1000,'Prova','mensile','')",
                rusqlite::params![account],
            )
            .unwrap();
        let report = import_mny(&mut app, &path).unwrap();
        for table in ["invoice_lines", "invoices", "parties"] {
            let count: i64 = app
                .conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "tabella {table} non svuotata");
        }
        // Le scadenze sono sostituite, non accumulate: restano solo quelle del
        // file importato (le serie di `htrn`), non quella di prova.
        let stale: i64 = app
            .conn
            .query_row("SELECT COUNT(*) FROM scheduled WHERE payee = 'Prova'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stale, 0, "la scadenza di prova è sopravvissuta all'import");
        let scheduled: i64 = app
            .conn
            .query_row("SELECT COUNT(*) FROM scheduled", [], |r| r.get(0))
            .unwrap();
        assert_eq!(scheduled as usize, report.scheduled);
        assert!(report.scheduled > 0, "il file di esempio ha serie ricorrenti");
        assert_eq!(app.accounts().unwrap().len(), 11);
    }

    /// Un archivio protetto da password MSISAM si importa solo con la
    /// password giusta: senza, l'errore è esplicito e nessun dato viene scritto.
    #[test]
    fn archivio_protetto_si_importa_solo_con_la_password() {
        let path = sample();
        if !path.exists() {
            return;
        }
        let data = std::fs::read(&path).unwrap();
        let protected = crate::mny_crypt::protect(&data, "prova2000", [9, 8, 7, 6, 5, 4, 3, 2]);
        let temp = std::env::temp_dir().join(format!(
            "money2000-protetto-{}.mny",
            std::process::id()
        ));
        std::fs::write(&temp, &protected).unwrap();
        assert!(requires_password(&temp));

        // Senza password: errore e database intatto.
        let mut app = Db::memory(false).unwrap();
        let err = import_mny(&mut app, &temp).unwrap_err().to_string();
        assert!(err.contains("password"), "errore inatteso: {err}");
        assert_eq!(app.accounts().unwrap().len(), 0);

        // Password errata: rifiutata.
        let err = import_mny_with_password(&mut app, &temp, Some("sbagliata"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("non corretta"), "errore inatteso: {err}");

        // Password giusta: gli stessi numeri del file in chiaro.
        let report = import_mny_with_password(&mut app, &temp, Some("prova2000")).unwrap();
        assert_eq!(report.accounts, 11);
        assert_eq!(report.transactions, 665);
        assert_eq!(report.categories, 106);
        assert_eq!(report.securities, 62);

        let _ = std::fs::remove_file(&temp);
    }

    /// L'archivio del riferimento aggiornato si importa così com'è: cinque
    /// conti in euro, il conto «Registro fatture», 1.063 operazioni. Il numero
    /// di conti è la prova che natura e valuta si riconoscono su questo file;
    /// la valuta base viene dai conti, non dal valore predefinito.
    ///
    /// Il legame di cassa (`hacctRel`) e le occorrenze di serie non registrate
    /// (`grftt` bit 0x1000) restano coperti da
    /// `importa_conti_investimento_titoli_e_movimenti` su `sample.mny`, che li
    /// ha; il nuovo archivio non ha conti di cassa collegati.
    #[test]
    fn il_riferimento_aggiornato_si_importa() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".parity/reference_aggiornato.mny");
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        let report = import_mny(&mut app, &path).unwrap();
        assert_eq!(report.accounts, 5);
        assert_eq!(report.transactions, 1063);
        assert_eq!(report.base_currency, "EUR");
        let accounts = app.accounts().unwrap();
        assert!(accounts.iter().any(|a| a.name == "Registro fatture"));
        assert!(accounts.iter().all(|a| a.currency == "EUR"));
        assert_eq!(app.base_currency(), "EUR");
    }

    /// `act`=0 è l'acquisto. Money registra il denaro che esce (importo
    /// negativo): leggerlo come vendita trasformava ogni acquisto del
    /// portafoglio in una vendita e azzerava il guadagno.
    #[test]
    fn act_zero_e_un_acquisto_anche_con_importo_negativo() {
        let mut row = Row::new();
        row.insert("act".into(), Value::Int(0));
        assert_eq!(invest_kind(&row, -2076.47), InvestKind::Buy);
        assert_eq!(invest_kind(&row, 2076.47), InvestKind::Buy);
        row.insert("act".into(), Value::Int(1));
        assert_eq!(invest_kind(&row, 2076.47), InvestKind::Sell);
        // Senza `act` il verso lo dice il segno del denaro.
        let empty = Row::new();
        assert_eq!(invest_kind(&empty, -2076.47), InvestKind::Buy);
        assert_eq!(invest_kind(&empty, 2076.47), InvestKind::Sell);
    }

    /// Il portafoglio dell'archivio di riferimento, fino ai numeri che
    /// l'originale mostra: cinque acquisti (quattro sul fondo CSSPX, uno su
    /// SPXS), il costo di carico che ne segue e il guadagno al prezzo
    /// dell'archivio. La rendita dall'inizio dell'anno confronta il valore di
    /// oggi con il prezzo di fine anno scorso (594,7) più il costo degli
    /// acquisti fatti nell'anno.
    #[test]
    fn il_portafoglio_del_riferimento_ha_i_numeri_dell_originale() {
        use crate::engine::investments;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity/reference.mny");
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        import_mny(&mut app, &path).unwrap();

        let txs = app.investment_transactions(None).unwrap();
        assert_eq!(txs.len(), 5);
        assert!(
            txs.iter().all(|t| t.kind == InvestKind::Buy),
            "acquisti letti come vendite: {:?}",
            txs.iter().map(|t| t.kind).collect::<Vec<_>>()
        );

        let securities = app.securities().unwrap();
        let cspx = securities.iter().find(|s| s.id == 58).expect("CSSPX.MI");
        let spxs = securities.iter().find(|s| s.id == 59).expect("SPXS.MI");
        assert_eq!(cspx.price, Price::from_float(744.870), "ultimo prezzo CSSPX");
        assert_eq!(spxs.price, Price::from_float(13.878), "ultimo prezzo SPXS");
        assert_eq!(cspx.prev_year_close, Price::from_float(594.7));
        assert_eq!(spxs.prev_year_close, Price::ZERO, "SPXS non quotato a gennaio");

        let book = investments::book(&app.holdings().unwrap(), &txs);
        let p58 = book.position(1, 58).expect("posizione CSSPX");
        let p59 = book.position(1, 59).expect("posizione SPXS");
        assert_eq!(p58.shares, 22.0);
        assert_eq!(p58.cost_basis, Money::from_cents(1_192_712), "costo di carico CSSPX");
        assert_eq!(p59.cost_basis, Money::from_cents(93_751), "costo di carico SPXS");
        assert_eq!(p58.market(cspx.price), (Money::from_cents(1_638_714), Money::from_cents(446_002)));
        assert_eq!(p59.market(spxs.price), (Money::from_cents(99_922), Money::from_cents(6_171)));

        let rendita = book.year_to_date(&securities, 2026).expect("base dell'anno");
        assert!(
            (rendita - 24.0037).abs() < 0.001,
            "rendita {rendita:.4}% invece di +24%"
        );
        assert_eq!(rendita.round() as i64, 24);
    }

    #[test]
    fn importa_campione_se_presente() {
        let path = sample();
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        let report = import_mny(&mut app, &path).unwrap();
        assert!(report.accounts > 0);
        assert!(report.categories > 0);
        assert!(report.transactions > 0);
        assert!(report.securities > 0);
    }

    /// La valuta base si legge dai conti dell'archivio, non dal valore
    /// predefinito: un archivio in euro si apriva con «Lit» addosso.
    #[test]
    fn la_valuta_base_viene_dai_conti() {
        let path = sample();
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        let report = import_mny(&mut app, &path).unwrap();
        assert_eq!(report.base_currency, "ITL");
        assert_eq!(app.base_currency(), "ITL");
    }

    #[test]
    fn importa_nel_database() {
        let mut app = Db::memory(false).unwrap();
        let report = import_mny(&mut app, sample()).unwrap();
        assert_eq!(report.accounts, 11);
        assert_eq!(report.categories, 106);
        // Delle 701 righe di `htrn`, 18 sono serie ricorrenti (`frq`) e 18 le
        // occorrenze generate da quelle serie (`grftt` bit 0x1000): nessuna
        // delle due è un'operazione registrata, e importarle contava due volte
        // lo stesso trasferimento. Le serie restano in `scheduled`.
        assert_eq!(report.transactions, 665);
        assert_eq!(report.scheduled, 18);
        assert_eq!(report.securities, 62);
        let snap = app.snapshot().unwrap();
        assert_eq!(snap.tx_count, 665);
        assert!(!app.accounts().unwrap().is_empty());
    }

    #[test]
    fn importa_il_passo_delle_serie_da_cfrqinst() {
        // `cFrqInst` dice quante rate cadono nell'unità di `frq`: 0,5 = una
        // ogni due. Senza leggerlo le tre serie di trasferimento e la rata del
        // parrucchiere entravano mensili, e le righe della pagina Pagamenti
        // slittavano di tre posizioni già da luglio 2000.
        assert_eq!(recurrence_of(3, Some(0.5)), ("monthly", 2));
        assert_eq!(recurrence_of(3, Some(1.0)), ("monthly", 1));
        assert_eq!(recurrence_of(3, Some(2.0)), ("monthly", 1));
        // «Ogni due settimane» è l'unità settimanale ripetuta, non una
        // ricorrenza che nessuno sa avanzare.
        assert_eq!(recurrence_of(2, None), ("weekly", 2));

        let path = sample();
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        import_mny(&mut app, &path).unwrap();
        let rows = app.scheduled().unwrap();
        let series_of = |id: i64| {
            rows.iter().find(|s| s.id == id).expect("serie importata")
        };
        let every_of = |id: i64| {
            let series = series_of(id);
            (series.recurrence.clone(), series.every)
        };
        for id in [255, 256, 259, 260, 263, 264, 995] {
            assert_eq!(every_of(id), ("monthly".to_string(), 2), "serie {id}");
        }
        for id in [627, 855] {
            assert_eq!(every_of(id), ("monthly".to_string(), 1), "serie {id}");
        }
        assert_eq!(every_of(749), ("quarterly".to_string(), 1));
        assert_eq!(every_of(1059), ("yearly".to_string(), 1));
        // L'ancoraggio è il giorno della prima rata: il 31 delle rate di fine
        // mese, il 1 dei trasferimenti, il 15 del parrucchiere.
        for id in [627, 855, 749] {
            assert_eq!(series_of(id).anchor_day, 31, "serie {id}");
        }
        for id in [255, 256, 995] {
            let expected = if id == 995 { 15 } else { 1 };
            assert_eq!(series_of(id).anchor_day, expected, "serie {id}");
        }
    }

    #[test]
    fn importa_conti_investimento_titoli_e_movimenti() {
        let mut app = Db::memory(false).unwrap();
        let report = import_mny(&mut app, sample()).unwrap();

        // Tipi di conto dalla colonna `at` (prima erano tutti bancari).
        let accounts = app.accounts().unwrap();
        let kind = |id: i64| accounts.iter().find(|a| a.id == id).unwrap().kind;
        assert_eq!(kind(1), AccountKind::Investment);
        assert_eq!(kind(4), AccountKind::Investment);
        assert_eq!(kind(9), AccountKind::Investment);
        assert_eq!(kind(11), AccountKind::Invoice);
        assert_eq!(kind(2), AccountKind::Bank);
        // Valuta da `hcrnc` e istituto da `hfi`.
        assert_eq!(accounts.iter().find(|a| a.id == 2).unwrap().currency, "ITL");
        assert_eq!(
            accounts.iter().find(|a| a.id == 8).unwrap().institution,
            "Banca Nazionale"
        );
        assert!(accounts.iter().find(|a| a.id == 11).unwrap().closed);

        // Tutti i titoli, compresi gli indici di mercato salvati nel file.
        let securities = app.securities().unwrap();
        assert_eq!(securities.len(), 62);
        assert!(securities.iter().any(|s| s.symbol == "999" && s.kind == "indice"));

        // Movimenti di investimento ricostruiti da htrn/hlot/hsoq, senza rete.
        let movements = app.investment_transactions(None).unwrap();
        assert_eq!(movements.len(), 7);
        assert_eq!(report.investments, 7);
        assert_eq!(report.holdings, 5);

        // Il libro FIFO non conta due volte lotti di apertura e acquisti.
        let book = investments::book(&app.holdings().unwrap(), &movements);
        let mut shares: Vec<(i64, f64)> = book
            .positions
            .iter()
            .filter(|p| p.shares.abs() > 1e-9)
            .map(|p| (p.security_id, p.shares))
            .collect();
        shares.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            shares,
            vec![(58, 2000.0), (59, 1000.0), (60, 1.0), (61, 1500.0), (62, 2000.0)]
        );
        assert!(app.holdings().unwrap().is_empty());
    }
}
