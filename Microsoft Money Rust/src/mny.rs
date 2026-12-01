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

use anyhow::Context;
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
/// Tipo 11: oggetto OLE/GUID (blob binario, es. `rgbEntryId` dei beneficiari).
const JET_OLE: u8 = 11;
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
        JET_BINARY | JET_OLE => ColumnKind::Binary,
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
            // Le tabelle con molte colonne non stanno in una pagina: l'elenco
            // dei nomi è un flusso che continua nella pagina indicata da
            // `p[4..8]` (0 = fine catena), a partire dall'offset 8 della
            // pagina di continuazione, che ha lo stesso tipo `02 01`. Senza
            // questa catena i nomi oltre i 4096 byte si perdono e le colonne
            // restano senza nome (o con nomi slittati).
            let mut flusso: Vec<u8> = p[off..].to_vec();
            let mut cont = u32::from_le_bytes([p[4], p[5], p[6], p[7]]) as usize;
            let mut anelli = 0;
            while cont != 0 && cont < pages && anelli < 64 {
                let Some(q) = self.page(cont) else { break };
                if q[0] != 0x02 {
                    break;
                }
                flusso.extend_from_slice(&q[8..]);
                cont = u32::from_le_bytes([q[4], q[5], q[6], q[7]]) as usize;
                anelli += 1;
            }
            let mut names = Vec::new();
            let mut at = 0usize;
            while names.len() < n_cols && at + 2 <= flusso.len() {
                let nlen = u16::from_le_bytes([flusso[at], flusso[at + 1]]) as usize;
                at += 2;
                if nlen == 0 || at + nlen > flusso.len() {
                    break;
                }
                names.push(utf16le(&flusso[at..at + nlen]));
                at += nlen;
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
        self.walk(name, decode_row)
    }

    /// Come [`MnyDatabase::read_table`], ma senza arrotondare: la valuta resta
    /// un intero scalato 1/10000, la data resta il seriale OLE con la frazione,
    /// i binari restano byte. È la sorgente del formato canonico X.
    pub fn read_table_exact(&self, name: &str) -> Result<Vec<ExactRow>> {
        self.walk(name, decode_row_exact)
    }

    fn walk<T>(&self, name: &str, decode: fn(&[u8], &MnyTable) -> Option<T>) -> Result<Vec<T>> {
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
            // I confini delle righe si calcolano su **tutti** gli slot, anche
            // quelli marcati cancellati: i byte di una riga cancellata restano
            // nella pagina e la riga viva che le sta sopra finisce dove comincia
            // la cancellata, non dove comincia la prossima viva. Filtrando prima
            // del calcolo, la riga viva accanto assorbiva i byte della cancellata
            // e si leggeva come spazzatura (misurato: quattro righe `hsoq` con
            // quote 7,6e294 e `hacct` vuoto dopo la marcatura delle righe dei
            // conti 1..3).
            let mut offsets: Vec<usize> = raw_slots
                .iter()
                .map(|s| (s & 0x1FFF) as usize)
                .collect();
            offsets.sort_unstable();
            offsets.dedup();
            for slot in &raw_slots {
                if slot & 0x8000 != 0 {
                    continue;
                }
                let start = (slot & 0x1FFF) as usize;
                // Il confine è il primo offset successivo che lascia la coda
                // della riga coerente. Sui file scritti da Money è subito la
                // riga dopo (anche cancellata); sui nostri, dove il writer
                // riusa lo spazio e uno slot cancellato può cadere dentro la
                // riga viva, si allunga fino al primo confine che torna.
                let candidati = offsets
                    .iter()
                    .copied()
                    .filter(|o| *o > start)
                    .chain(std::iter::once(PAGE_SIZE));
                for end in candidati {
                    if end <= start || end > PAGE_SIZE {
                        continue;
                    }
                    let Some(bytes) = p.get(start..end) else { continue };
                    if offset_vari(bytes, tbl.cols.len()).is_none() {
                        continue;
                    }
                    if let Some(row) = decode(bytes, tbl) {
                        out.push(row);
                    }
                    break;
                }
            }
        }
        Ok(out)
    }
}

/// Gli offset variabili di una riga, letti dalla sua coda.
///
/// `None` se la coda non torna: numero di colonne diverso da quello della
/// tabella, tabella inversa non crescente o offset fuori dalla riga. Serve a
/// distinguere il confine vero di una riga da uno slot cancellato che le cade
/// in mezzo (il writer riusa lo spazio, Money no).
fn offset_vari(bytes: &[u8], colonne: usize) -> Option<Vec<usize>> {
    if bytes.len() < 6 {
        return None;
    }
    let num_cols = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    if num_cols != colonne {
        return None;
    }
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
    let mut precedente = 0usize;
    for (i, offset) in raw.iter().enumerate() {
        if i > 0 && *offset < precedente {
            return None;
        }
        if *offset > var_start {
            return None;
        }
        precedente = *offset;
    }
    Some(raw)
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
                let chunk = &bytes[s..e.min(bytes.len())];
                if tbl.name.eq_ignore_ascii_case("htrn") && col.name.eq_ignore_ascii_case("ps")
                    && col.col_type == JET_MONEY && chunk.len() >= 8
                {
                    let raw = i64::from_le_bytes(chunk[..8].try_into().unwrap());
                    Value::Float(raw as f64 / 10_000.0)
                } else {
                    decode_value(chunk, col.col_type)
                }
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

/// Valore grezzo di una cella: nessun arrotondamento.
#[derive(Clone, Debug, PartialEq)]
pub enum ExactValue {
    Null,
    Int(i64),
    Real(f64),
    Text(String),
    /// Data OLE: giorni dalla base 1899-12-30, frazione compresa.
    Ole(f64),
    /// Valuta Jet: intero scalato 1/10000.
    Money(i64),
    Bytes(Vec<u8>),
}

/// Riga grezza: colonna → valore esatto.
pub type ExactRow = std::collections::BTreeMap<String, ExactValue>;

/// Gemello di `decode_row` che conserva i valori senza arrotondarli.
fn decode_row_exact(bytes: &[u8], tbl: &MnyTable) -> Option<ExactRow> {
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
    raw.reverse();

    let mut row = ExactRow::new();
    for col in &tbl.cols {
        let ov = col.off_v as usize;
        let value = if ov + 1 >= raw.len() {
            ExactValue::Null
        } else {
            let s = raw[ov];
            let e = raw[ov + 1];
            if e <= s || s >= bytes.len() {
                ExactValue::Null
            } else {
                decode_value_exact(&bytes[s..e.min(bytes.len())], col.col_type)
            }
        };
        row.insert(col.name.clone(), value);
    }
    Some(row)
}

fn decode_value_exact(chunk: &[u8], col_type: u8) -> ExactValue {
    if chunk.is_empty() {
        return ExactValue::Null;
    }
    match column_kind(col_type) {
        ColumnKind::Bool => ExactValue::Int((chunk[0] != 0) as i64),
        ColumnKind::Byte => ExactValue::Int(chunk[0] as i64),
        ColumnKind::Int => {
            if chunk.len() >= 2 {
                ExactValue::Int(i16::from_le_bytes([chunk[0], chunk[1]]) as i64)
            } else {
                ExactValue::Null
            }
        }
        ColumnKind::Long => {
            if chunk.len() >= 4 {
                let v = i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as i64;
                if v == -1 {
                    ExactValue::Null
                } else {
                    ExactValue::Int(v)
                }
            } else {
                ExactValue::Null
            }
        }
        ColumnKind::Money => {
            if chunk.len() >= 8 {
                ExactValue::Money(i64::from_le_bytes([
                    chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
                ]))
            } else {
                ExactValue::Null
            }
        }
        ColumnKind::Float => {
            if chunk.len() >= 4 {
                ExactValue::Real(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f64)
            } else {
                ExactValue::Null
            }
        }
        ColumnKind::Double => {
            if chunk.len() >= 8 {
                ExactValue::Real(f64::from_le_bytes([
                    chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
                ]))
            } else {
                ExactValue::Null
            }
        }
        ColumnKind::DateTime => {
            if chunk.len() >= 8 {
                let days = f64::from_le_bytes([
                    chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
                ]);
                if days > 0.0 && days < 100000.0 {
                    ExactValue::Ole(days)
                } else {
                    ExactValue::Null
                }
            } else {
                ExactValue::Null
            }
        }
        ColumnKind::Binary => ExactValue::Bytes(chunk.to_vec()),
        ColumnKind::Text => {
            let s = utf16le(chunk);
            if s.is_empty() {
                ExactValue::Null
            } else {
                ExactValue::Text(s)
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
    /// Occorrenze `grftt & 0x1000`, collegate alla serie da `htrnSrc`.
    pub scheduled_occurrences: usize,
    pub securities: usize,
    pub holdings: usize,
    pub investments: usize,
    pub budgets: usize,
    pub invoices: usize,
    pub invoice_lines: usize,
    pub invoice_payments: usize,
    pub lots: usize,
    pub positions: usize,
    pub loans: usize,
    /// Valute lette da `hcrnc` (catalogo completo, anche se nessun conto le usa).
    pub currencies: usize,
    /// Cambi storici letti da `hcrncFrom`, con data e verso.
    pub exchange_rates: usize,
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

// ------------------------- fatture: lettura esatta delle tabelle hUKInv*
fn ex_int(row: &ExactRow, key: &str) -> Option<i64> {
    match row.get(key) {
        Some(ExactValue::Int(v)) => Some(*v),
        _ => None,
    }
}

fn ex_real(row: &ExactRow, key: &str) -> Option<f64> {
    match row.get(key) {
        Some(ExactValue::Real(v)) => Some(*v),
        Some(ExactValue::Int(v)) => Some(*v as f64),
        _ => None,
    }
}

fn ex_text(row: &ExactRow, key: &str) -> String {
    match row.get(key) {
        Some(ExactValue::Text(s)) => s.trim_matches('\0').trim().to_string(),
        _ => String::new(),
    }
}

fn ex_money_x4(row: &ExactRow, key: &str) -> Option<i64> {
    match row.get(key) {
        Some(ExactValue::Money(v)) => Some(*v),
        Some(ExactValue::Real(v)) => Some((v * 10_000.0).round() as i64),
        Some(ExactValue::Int(v)) => Some(v * 10_000),
        _ => None,
    }
}

fn ex_date(row: &ExactRow, key: &str) -> Option<NaiveDate> {
    match row.get(key) {
        Some(ExactValue::Ole(days)) => NaiveDate::from_ymd_opt(1899, 12, 30)
            .and_then(|base| base.checked_add_signed(Duration::days(days.floor() as i64))),
        Some(ExactValue::Text(s)) => NaiveDate::parse_from_str(s, "%Y-%m-%d").ok(),
        _ => None,
    }
}

fn x4_to_cents(v: i64) -> i64 {
    if v >= 0 {
        (v + 50) / 100
    } else {
        (v - 50) / 100
    }
}

fn investment_price(unit_price: f64, shares: f64, amount: f64, latest: Price) -> Price {
    if unit_price.abs() > 1e-9 {
        Price::from_float(unit_price)
    } else if shares.abs() > 1e-9 && amount.abs() > 1e-9 {
        Price::from_float(amount.abs() / shares)
    } else {
        latest
    }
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

    // FASE 2: il mappatore Canon è costruito una sola volta ed è la fonte
    // unica anche dei beneficiari. L'import legacy non legge più `hpay`.
    let canon = crate::canon::from_mny::from_database(
        &mny,
        crate::canon::model::Source {
            kind: "mny".into(),
            path: path.display().to_string(),
            sha256: String::new(),
            bytes: 0,
        },
    )?;
    let payee_names: HashMap<i64, String> = canon
        .entities
        .payees
        .iter()
        .filter_map(|p| p.id.source.map(|id| (id, p.name.clone())))
        .collect();

    let accounts_rows = mny.read_table("hacct")?;
    let categories_rows = mny.read_table("hcat")?;
    let securities_rows = mny.read_table("hsec")?;
    let tx_rows = mny.read_table("htrn")?;
    let lot_rows = mny.read_table("hlot").unwrap_or_default();
    let price_rows = mny.read_table("hsp").unwrap_or_default();
    // Tabelle necessarie ai conti di investimento. Sono opzionali: un file
    // senza portafoglio deve comunque importare conti e operazioni.
    let quote_rows = mny.read_table("hsoq").unwrap_or_default();
    let currency_rows = mny.read_table("hcrnc").unwrap_or_default();
    let rate_rows = mny.read_table("hcrncFrom").unwrap_or_default();
    let institution_rows = mny.read_table("hfi").unwrap_or_default();
    // Ragione sociale del modulo fatture: è il titolo della pagina Fatturazione
    // dell'originale («riccardo lastella» sull'archivio di riferimento).
    let company = mny
        .read_table("hUKInvCompany")
        .unwrap_or_default()
        .first()
        .map(|r| first_s(r, &["szCompanyName"]))
        .unwrap_or_default();

    // Fatture: lettura esatta delle sei tabelle `hUKInv*`. L'import legacy non
    // le toccava; qui si conservano testata, riga, cliente e pagamento.
    let invoice_forms = mny.read_table_exact("hUKInvForm").unwrap_or_default();
    let invoice_line_rows = mny.read_table_exact("hUKInvOrderLine").unwrap_or_default();
    let invoice_payment_rows = mny.read_table_exact("hUKInvPayments").unwrap_or_default();
    let invoice_customer_rows = mny.read_table_exact("hUKInvCustomer").unwrap_or_default();

    let cat_names: HashMap<i64, String> = categories_rows
        .iter()
        .filter_map(|r| i(r, "hcat").map(|id| (id, s(r, "szFull"))))
        .collect();
    let cat_parents: HashMap<i64, Option<i64>> = categories_rows
        .iter()
        .filter_map(|r| i(r, "hcat").map(|id| (id, i(r, "hcatParent"))))
        .collect();
    // Il catalogo conserva tutte le valute dell'archivio, comprese quelle non
    // usate da un conto. `currencies` resta la mappa id → codice ISO usata dal
    // fallback dei conti; il catalogo completo viene scritto in SQLite.
    let currency_catalog: Vec<(i64, String, String, String, Option<i64>)> = currency_rows
        .iter()
        .filter_map(|r| {
            let id = i(r, "hcrnc")?;
            Some((
                id,
                first_s(r, &["szIsoCode", "szSymbol", "szName"]),
                first_s(r, &["szName"]),
                first_s(r, &["szSymbol"]),
                i(r, "lcid"),
            ))
        })
        .collect();
    let currencies: HashMap<i64, String> = currency_catalog
        .iter()
        .filter_map(|(id, iso, _, _, _)| (!iso.is_empty()).then_some((*id, iso.clone())))
        .collect();
    let exchange_rates: Vec<(i64, i64, String, f64, i64)> = rate_rows
        .iter()
        .filter_map(|r| {
            Some((
                i(r, "hcrncFrom")?,
                i(r, "hcrncTo")?,
                d(r, "dt")?.to_string(),
                f(r, "rate")?,
                i(r, "fReversed").unwrap_or(0) != 0,
            ))
        })
        .map(|(from, to, date, rate, reversed)| (from, to, date, rate, reversed as i64))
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
            vat_rate: first_f(r, &["dVat"]).filter(|v| *v > 0.0).unwrap_or(0.0),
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
    // Il simbolo è quello reale: può essere vuoto e più titoli possono
    // condividerlo. Nessun `SEC<id>` inventato (GAP-007).
    for r in &securities_rows {
        let Some(id) = i(r, "hsec") else { continue };
        securities.push(Security {
            id,
            symbol: s(r, "szSymbol"),
            name: s(r, "szFull"),
            kind: security_kind(r).into(),
            price: latest_price.get(&id).copied().unwrap_or(Price::ZERO),
            prev_close: Price::ZERO,
            prev_year_close: prev_year_price.get(&id).copied().unwrap_or(Price::ZERO),
        });
    }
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
    let mut source_investment: HashMap<i64, (i64, f64)> = HashMap::new();
    let mut shares_by_htrn: HashMap<i64, f64> = HashMap::new();
    for r in &tx_rows {
        let Some(id) = i(r, "htrn") else { continue };
        let (Some(account_id), Some(security_id)) = (i(r, "hacct"), i(r, "hsec")) else {
            continue;
        };
        let Some(date) = d(r, "dt") else { continue };
        let amount = f(r, "amt").unwrap_or(0.0);
        let unit_price = f(r, "ps").unwrap_or(0.0);
        let source_shares = lot_qty_by_tx.get(&id).copied().unwrap_or(0.0);
        let mut shares = source_shares;
        if shares.abs() <= 1e-9
            && pair_tx_count.get(&(account_id, security_id)).copied().unwrap_or(0) == 1
        {
            shares = qty_by_pair.get(&(account_id, security_id)).copied().unwrap_or(0.0);
        }
        if shares.abs() <= 1e-9 && unit_price.abs() > 1e-9 && amount.abs() > 1e-9 {
            shares = amount.abs() / unit_price.abs();
        }
        let kind = invest_kind(r, amount);
        // Il prezzo UI resta quello storico (con fallback su importo/quote);
        // il valore esatto `ps` vive in `price_x4` per il confronto X.
        let price = investment_price(
            unit_price, shares, amount, latest_price.get(&security_id).copied().unwrap_or(Price::ZERO),
        );
        let source_price_x4 = (unit_price * 10_000.0).round() as i64;
        shares_by_htrn.insert(id, shares);
        source_investment.insert(id, (source_price_x4, source_shares));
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

    // Una rata di prestito è salvata come tre righe con lo stesso `szId`:
    // capitale (0x20), pagamento (0x40) e interessi (0x80). Solo la quota
    // capitale riduce il saldo del conto prestito; importare anche le altre
    // due conteggiava il pagamento due volte (rilevato sulla fixture 12289).
    let loan_accounts: HashSet<i64> = accounts
        .iter()
        .filter(|account| account.kind == AccountKind::Loan)
        .map(|account| account.id)
        .collect();
    let loan_principal_groups: HashSet<(i64, String, NaiveDate)> = tx_rows
        .iter()
        .filter_map(|row| {
            let account = i(row, "hacct")?;
            if !loan_accounts.contains(&account) || i(row, "grftt")? & 0x20 == 0 {
                return None;
            }
            Some((account, first_s(row, &["szId"]), d(row, "dt")?))
        })
        .collect();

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
        if loan_accounts.contains(&account_id) {
            let flags = i(r, "grftt").unwrap_or(0);
            // 0x100 segna il pagamento complessivo, non la quota capitale:
            // da solo non deve muovere il saldo del prestito (la fixture ha
            // una riga cosi' datata 08/11/2026, che l'originale non conta).
            if flags & 0x100 != 0 && flags & 0x20 == 0 {
                continue;
            }
            if flags & 0x20 == 0 && flags & (0x40 | 0x80) != 0 {
                let group = (account_id, first_s(r, &["szId"]), date);
                if loan_principal_groups.contains(&group) {
                    continue;
                }
            }
        }
        if let Some(frq) = i(r, "frq") {
            let payee = i(r, "hpay")
                .and_then(|p| payee_names.get(&p).cloned())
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
        // Nessun beneficiario sintetico: se `hpay` è nullo il campo resta
        // vuoto e l'identità vera arriva dalla sovrapposizione Canon.
        let payee = i(r, "hpay")
            .and_then(|p| payee_names.get(&p).cloned())
            .unwrap_or_default();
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
            vat: f(r, "amtVat")
                .map(|v| Money::from_cents((v * 100.0).round() as i64)),
            vat_user: f(r, "amtVATUser")
                .map(|v| Money::from_cents((v * 100.0).round() as i64)),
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
        // Un lotto chiuso (`dtClose`) o consumato da una vendita (`htrnSell`)
        // non è una posizione di apertura: le sue quote sono già uscite.
        if i(r, "htrnSell").map(|id| id != 0).unwrap_or(false)
            || d(r, "dtClose").is_some()
        {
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
    // I vincoli si controllano alla fine, non riga per riga: l'archivio di
    // Money ha conti che si citano fra loro (`hacctRel`, per esempio la
    // «Società Finanziaria Inve» e la sua cassa), e inserendo il primo dei due
    // il genitore non c'è ancora. Con i vincoli immediati l'import moriva con
    // «FOREIGN KEY constraint failed» su un file che, controllato a fine
    // import, non ha nessun riferimento orfano.
    tx.execute_batch("PRAGMA defer_foreign_keys = ON;")?;
    // L'import sostituisce l'intero file personale: si svuotano anche le
    // tabelle collegate (fatture, scadenze, prestiti, estratti) perché i loro
    // riferimenti ai conti cancellati resterebbero appesi.
    tx.execute_batch(
        "DELETE FROM investment_tx; DELETE FROM tx_split_orphans; DELETE FROM tx_splits; DELETE FROM transactions;
         DELETE FROM holdings; DELETE FROM budgets; DELETE FROM security_prices;         DELETE FROM payees; DELETE FROM budget_years; DELETE FROM budget_months;
         DELETE FROM securities; DELETE FROM categories; DELETE FROM invoice_payments;
         DELETE FROM invoice_lines; DELETE FROM invoices;
         DELETE FROM parties; DELETE FROM lots; DELETE FROM positions;
         DELETE FROM scheduled_occurrences;
         DELETE FROM scheduled_splits; DELETE FROM scheduled;
         DELETE FROM loan_plan; DELETE FROM loan_terms; DELETE FROM ofx_import;
         DELETE FROM exchange_rates; DELETE FROM currencies;
         DELETE FROM accounts;",
    )?;
    for (id, iso, name, symbol, lcid) in &currency_catalog {
        tx.execute(
            "INSERT OR REPLACE INTO currencies(id,iso_code,name,symbol,lcid)
             VALUES(?1,?2,?3,?4,?5)",
            rusqlite::params![id, iso, name, symbol, lcid],
        )?;
    }
    for (from, to, date, rate, reversed) in &exchange_rates {
        tx.execute(
            "INSERT OR REPLACE INTO exchange_rates(from_currency,to_currency,date,rate,reversed)
             VALUES(?1,?2,?3,?4,?5)",
            rusqlite::params![from, to, date, rate, reversed],
        )?;
    }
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
            "INSERT INTO categories(id,name,kind,parent_id,vat_rate) VALUES(?1,?2,?3,?4,?5)",
            rusqlite::params![c.id, c.name, c.kind.as_str(), c.parent_id, c.vat_rate],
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
             cleared,transfer_account_id,security_id,shares,vat,vat_user)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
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
                t.shares,
                t.vat.map(|v| v.cents()),
                t.vat_user.map(|v| v.cents())
            ],
        )
        .with_context(|| {
            format!(
                "transazione {} conto {} categoria {:?} giroconto {:?} titolo {:?}",
                t.id, t.account_id, t.category_id, t.transfer_account_id, t.security_id
            )
        })?;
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
        let (source_price_x4, source_shares) = m
            .tx_id
            .and_then(|id| source_investment.get(&id).copied())
            .unwrap_or((m.price.milli().saturating_mul(10), m.shares));
        tx.execute(
            "INSERT INTO investment_tx(account_id,security_id,date,kind,shares,price,fee,amount,memo,tx_id,price_x4,shares_source)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            rusqlite::params![
                m.account_id,
                m.security_id,
                m.date.to_string(),
                m.kind.as_str(),
                m.shares,
                m.price.milli(),
                m.fee.cents(),
                m.amount.cents(),
                m.memo,
                m.tx_id,
                source_price_x4,
                source_shares
            ],
        )?;
    }

    // Fatture: clienti, testate, righe e pagamenti dalle sei tabelle hUKInv*.
    let mut party_by_code: HashMap<String, i64> = HashMap::new();
    for r in &invoice_customer_rows {
        let Some(id) = ex_int(r, "hUKInvCustomer") else { continue };
        let code = ex_text(r, "szCustomerCode2");
        let name = ex_text(r, "szCustomerName");
        party_by_code.insert(code.clone(), id);
        tx.execute(
            "INSERT OR REPLACE INTO parties(id,name,vat_number,tax_code,address,email,supplier,code,hidden)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            rusqlite::params![
                id,
                name,
                ex_text(r, "szVATNumber"),
                ex_text(r, "szSiret"),
                ex_text(r, "szAddress"),
                ex_text(r, "szEmail"),
                0,
                code,
                (ex_int(r, "fHidden").unwrap_or(0) != 0) as i32
            ],
        )?;
    }
    let mut form_id_by_number: HashMap<String, i64> = HashMap::new();
    let mut invoice_count = 0usize;
    for r in &invoice_forms {
        let Some(id) = ex_int(r, "hUKInvForm") else { continue };
        let number = ex_text(r, "szFormNumber");
        let date = ex_date(r, "FormDate")
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2000, 1, 1).unwrap());
        let terms = ex_int(r, "szTerms").unwrap_or(0).max(0);
        let due_date = date
            .checked_add_signed(Duration::days(terms))
            .unwrap_or(date);
        let form_type = ex_text(r, "szFormType");
        let kind = match form_type.as_str() {
            "C" => "sale_credit",
            "P" => "purchase",
            _ => "sale",
        };
        let customer_code = ex_text(r, "szCustomerCode2");
        let party_id = party_by_code.get(&customer_code).copied();
        let memo = ex_text(r, "szMemo");
        let notes = if memo.is_empty() {
            ex_text(r, "szGroup")
        } else {
            memo
        };
        let paid = ex_int(r, "lStatus").unwrap_or(0) == 2;
        tx.execute(
            "INSERT OR REPLACE INTO invoices(id,kind,party_id,number,date,due_date,paid,notes,hidden,total_x4,paid_x4)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            rusqlite::params![
                id,
                kind,
                party_id,
                number,
                date.to_string(),
                due_date.to_string(),
                paid as i32,
                notes,
                (ex_int(r, "fHidden").unwrap_or(0) != 0) as i32,
                ex_money_x4(r, "crcEndBalance"),
                ex_money_x4(r, "crcPaid")
            ],
        )?;
        form_id_by_number.insert(number, id);
        invoice_count += 1;
    }
    let mut invoice_line_count = 0usize;
    for r in &invoice_line_rows {
        let Some(id) = ex_int(r, "hUKInvOrderLine") else { continue };
        let number = ex_text(r, "szFormNumber");
        let Some(invoice_id) = form_id_by_number.get(&number).copied() else {
            continue;
        };
        let unit_x4 = ex_money_x4(r, "crcUnitPrice");
        let description = {
            let d = ex_text(r, "strDescription");
            if d.is_empty() { ex_text(r, "szItemCode") } else { d }
        };
        tx.execute(
            "INSERT OR REPLACE INTO invoice_lines(id,invoice_id,description,quantity,unit_price,vat_rate,unit_price_x4,line_balance_x4,item_code,unit)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                id,
                invoice_id,
                description,
                ex_real(r, "dQuantity").unwrap_or(1.0),
                unit_x4.map(x4_to_cents).unwrap_or(0),
                ex_real(r, "lVATRate").unwrap_or(0.0),
                unit_x4,
                ex_money_x4(r, "crcLineBalance"),
                ex_text(r, "szItemCode"),
                ex_text(r, "szUnitDescription")
            ],
        )?;
        invoice_line_count += 1;
    }
    let mut invoice_payment_count = 0usize;
    for r in &invoice_payment_rows {
        let Some(id) = ex_int(r, "hUKInvPayments") else { continue };
        let number = ex_text(r, "szFormNumber");
        let Some(invoice_id) = form_id_by_number.get(&number).copied() else {
            continue;
        };
        let Some(date) = ex_date(r, "dtDate") else { continue };
        tx.execute(
            "INSERT OR REPLACE INTO invoice_payments(id,invoice_id,date,amount_x4,account,category,subcategory,tx_id,hidden)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            rusqlite::params![
                id,
                invoice_id,
                date.to_string(),
                ex_money_x4(r, "crcAmount"),
                ex_text(r, "szAccount"),
                ex_text(r, "szCategory"),
                ex_text(r, "szSubCategory"),
                ex_int(r, "hobjTrn"),
                (ex_int(r, "fHidden").unwrap_or(0) != 0) as i32
            ],
        )?;
        invoice_payment_count += 1;
    }

    // Fatture senza le tabelle `hUKInv*`: in questo formato (Money 2000 senza
    // modulo fatture) una fattura vive come gruppo di movimenti che portano lo
    // stesso numero — ogni riga ha imponibile + IVA in `amt` e l'IVA in
    // `amtVat` — e il pagamento è la riga `hpmt` che punta al movimento
    // (`htrnInvoice`). Qui si ricostruisce quella testata: numero, data, stato,
    // e una riga per movimento con imponibile e aliquota dell'IVA.
    if invoice_count == 0 {
        let incassate: std::collections::HashSet<i64> = mny
            .read_table("hpmt")
            .unwrap_or_default()
            .iter()
            .filter_map(|r| i(r, "htrnInvoice").filter(|h| *h != 0))
            .collect();
        #[allow(clippy::type_complexity)]
        let mut movimenti: Vec<(i64, String, String, String, i64, i64, String)> = Vec::new();
        {
            // Le righe di fattura si riconoscono dalla categoria: sono i
            // movimenti delle categorie «Fatture emesse» e «Fatture ricevute»,
            // e il numero della fattura è il loro `number`.
            let mut stmt = tx.prepare(
                "SELECT t.id, t.number, t.date, t.memo, t.amount, coalesce(t.vat,0), t.payee
                 FROM transactions t JOIN categories c ON c.id = t.category_id
                 WHERE t.number <> ''
                   AND c.name IN ('Fatture emesse','Fatture ricevute')
                 ORDER BY t.number, t.id",
            )?;
            let mut righe = stmt.query([])?;
            while let Some(r) = righe.next()? {
                movimenti.push((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ));
            }
        }
        let mut id_fattura = 0i64;
        let mut id_riga = 0i64;
        let mut at = 0usize;
        while at < movimenti.len() {
            let numero = movimenti[at].1.clone();
            let mut fine = at;
            while fine < movimenti.len() && movimenti[fine].1 == numero {
                fine += 1;
            }
            let gruppo = &movimenti[at..fine];
            let date = NaiveDate::parse_from_str(&gruppo[0].2, "%Y-%m-%d")
                .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2000, 1, 1).unwrap());
            let due_date = date
                .checked_add_signed(Duration::days(30))
                .unwrap_or(date);
            let totale: i64 = gruppo.iter().map(|m| m.4).sum();
            let pagata = gruppo.iter().any(|m| incassate.contains(&m.0));
            let kind = if totale >= 0 { "sale" } else { "purchase" };
            id_fattura += 1;
            tx.execute(
                "INSERT OR REPLACE INTO invoices(id,kind,party_id,number,date,due_date,paid,notes,hidden,total_x4,paid_x4)
                 VALUES(?1,?2,NULL,?3,?4,?5,?6,?7,0,NULL,NULL)",
                rusqlite::params![
                    id_fattura,
                    kind,
                    numero,
                    date.to_string(),
                    due_date.to_string(),
                    pagata as i32,
                    gruppo[0].6.clone()
                ],
            )?;
            invoice_count += 1;
            for movimento in gruppo {
                // Gli importi di una fattura sono positivi: è il tipo
                // (vendita o acquisto) a dire il segno, e l'acquisto nel
                // registro è un'uscita.
                let imponibile = (movimento.4 - movimento.5).abs();
                let iva_riga = movimento.5.abs();
                let aliquota = if imponibile != 0 {
                    (iva_riga as f64 * 100.0 / imponibile as f64).round()
                } else {
                    0.0
                };
                id_riga += 1;
                tx.execute(
                    "INSERT OR REPLACE INTO invoice_lines(id,invoice_id,description,quantity,unit_price,vat_rate,unit_price_x4,line_balance_x4,item_code,unit)
                     VALUES(?1,?2,?3,1.0,?4,?5,NULL,NULL,'','')",
                    rusqlite::params![
                        id_riga,
                        id_fattura,
                        movimento.3,
                        imponibile,
                        aliquota
                    ],
                )?;
                invoice_line_count += 1;
            }
            at = fine;
        }
    }

    // Sovrapposizione X: il Canon è già stato costruito ed è la fonte unica
    // di beneficiari, categorie, operazioni, titoli, quotazioni e conti.
    // L'import legacy resta per le strutture non ancora modellate (lotti,
    // investimenti, scadenze, fatture).
    for a in &canon.entities.accounts {
        let Some(id) = a.id.source else { continue };
        tx.execute(
            "UPDATE accounts SET opening_balance_x4=?1 WHERE id=?2",
            rusqlite::params![a.opening_balance.as_ref().and_then(|m| m.x4()), id],
        )?;
    }
    for c in &canon.entities.categories {
        let Some(id) = c.id.source else { continue };
        // Si persistono i fatti di `hcat`; `kind` resta quello gerarchico
        // esistente, perché la UI e i rendiconti lo usano già e `lType` non
        // è una conversione univoca in reddito/spesa per ogni archivio.
        tx.execute(
            "UPDATE categories SET l_type=?1,hct=?2,n_level=?3,f_tax=?4 WHERE id=?5",
            rusqlite::params![c.l_type, c.hct, c.n_level, c.tax as i32, id],
        )?;
    }
    for p in &canon.entities.payees {
        let Some(id) = p.id.source else { continue };
        tx.execute(
            "INSERT OR REPLACE INTO payees(id,name,data) VALUES(?1,?2,?3)",
            rusqlite::params![
                id,
                p.name,
                serde_json::to_string(&p.extra).unwrap_or_default()
            ],
        )?;
    }
    for s in &canon.entities.splits {
        let (Some(id), Some(transaction)) = (s.id.source, s.transaction_id.source) else {
            continue;
        };
        // Il padre di una frazione può essere una riga di raccordo senza
        // conto (per esempio il pagamento sintetico di un prestito): in quel
        // caso la transazione non è in `transactions` e la FK non consente di
        // inserire la frazione. Si trasporta in X, ma non si forza il DB.
        let parent_exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM transactions WHERE id=?1)",
            rusqlite::params![transaction],
            |r| r.get(0),
        )?;
        let table = if parent_exists {
            "tx_splits"
        } else {
            "tx_split_orphans"
        };
        tx.execute(
            &format!(
                "INSERT OR REPLACE INTO {table}(id,transaction_id,category_id,amount,amount_x4,memo)
                 VALUES(?1,?2,?3,?4,?5,?6)"
            ),
            rusqlite::params![
                id,
                transaction,
                s.category_id.as_ref().and_then(|c| c.source),
                s.amount.as_ref().map(|m| m.cents()).unwrap_or(0),
                s.amount.as_ref().and_then(|m| m.x4()),
                s.memo
            ],
        )?;
    }
    let mut scheduled_occurrence_count = 0usize;
    for o in &canon.entities.scheduled_occurrences {
        let (Some(id), Some(series), Some(account), Some(date)) = (
            o.id.source,
            o.series_id.as_ref().and_then(|s| s.source),
            o.account_id.as_ref().and_then(|a| a.source),
            o.date.as_ref().map(|d| d.iso.clone()),
        ) else {
            continue;
        };
        let series_exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM scheduled WHERE id=?1)",
            rusqlite::params![series],
            |r| r.get(0),
        )?;
        if !series_exists {
            continue;
        }
        let payee = o
            .payee
            .as_ref()
            .map(|p| p.key.strip_prefix("name:").unwrap_or(&p.key))
            .unwrap_or("");
        tx.execute(
            "INSERT OR REPLACE INTO scheduled_occurrences(id,scheduled_id,account_id,date,amount_x4,payee,category_id,registered,memo)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            rusqlite::params![
                id,
                series,
                account,
                date,
                o.amount.as_ref().and_then(|m| m.x4()),
                payee,
                o.category_id.as_ref().and_then(|c| c.source),
                o.registered as i32,
                o.memo
            ],
        )?;
        scheduled_occurrence_count += 1;
    }
    report.scheduled_occurrences = scheduled_occurrence_count;
    let mut lot_count = 0usize;
    for l in &canon.entities.lots {
        let Some(id) = l.id.source else { continue };
        tx.execute(
            "INSERT OR REPLACE INTO lots(id,buy_tx,sell_tx,quantity,account_id,security_id,buy_date,sell_date,open_tx,close_tx,open_date,close_date,lot_type,cost_x4,fee_x4)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
            rusqlite::params![
                id,
                l.buy_tx.as_ref().and_then(|x| x.source),
                l.sell_tx.as_ref().and_then(|x| x.source),
                l.quantity,
                l.account_id.as_ref().and_then(|x| x.source),
                l.security_id.as_ref().and_then(|x| x.source),
                l.buy_date.as_ref().map(|d| d.iso.clone()),
                l.sell_date.as_ref().map(|d| d.iso.clone()),
                l.open_tx.as_ref().and_then(|x| x.source),
                l.close_tx.as_ref().and_then(|x| x.source),
                l.open_date.as_ref().map(|d| d.iso.clone()),
                l.close_date.as_ref().map(|d| d.iso.clone()),
                l.lot_type,
                l.cost.as_ref().and_then(|m| m.x4()),
                l.fee.as_ref().and_then(|m| m.x4())
            ],
        )?;
        lot_count += 1;
    }
    report.lots = lot_count;
    let mut position_count = 0usize;
    for p in &canon.entities.positions {
        let Some(id) = p.id.source else { continue };
        let Some(security) = p.security_id.source else { continue };
        tx.execute(
            "INSERT OR REPLACE INTO positions(id,security_id,account_id,quantity,mco_id,serial_date,updated)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            rusqlite::params![
                id,
                security,
                p.account_id.as_ref().and_then(|x| x.source),
                p.quantity,
                p.mco_id,
                p.serial_date.as_ref().map(|d| d.iso.clone()),
                p.updated as i32
            ],
        )?;
        position_count += 1;
    }
    report.positions = position_count;
    let mut loan_count = 0usize;
    for l in &canon.entities.loans {
        let Some(account) = l.account_id.source else { continue };
        tx.execute(
            "INSERT OR REPLACE INTO loan_terms(account_id,principal,annual_rate,months,method,start_date,extra_payment,other_expenses,paid,rate_user,payment,balloon,interest_category,principal_category,service_category)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
            rusqlite::params![
                account,
                l.principal.as_ref().map(|m| m.cents()).unwrap_or(0),
                l.annual_rate,
                l.months as i64,
                l.method,
                l.start_date.as_ref().map(|d| d.iso.clone()).unwrap_or_default(),
                0,
                l.other_expenses.as_ref().map(|m| m.cents()).unwrap_or(0),
                l.paid as i64,
                l.rate_user,
                l.payment.as_ref().map(|m| m.cents()),
                l.balloon.as_ref().map(|m| m.cents()),
                l.interest_category.as_ref().and_then(|c| c.source),
                l.principal_category.as_ref().and_then(|c| c.source),
                l.service_category.as_ref().and_then(|c| c.source)
            ],
        )?;
        loan_count += 1;
    }
    report.loans = loan_count;
    for t in &canon.entities.transactions {
        let Some(id) = t.id.source else { continue };
        let (payee_id, payee) = match &t.payee {
            Some(p) => match p.source {
                Some(pid) => (Some(pid), payee_names.get(&pid).cloned().unwrap_or_default()),
                None => (
                    None,
                    p.key.strip_prefix("name:").unwrap_or(&p.key).to_string(),
                ),
            },
            None => (None, String::new()),
        };
        tx.execute(
            "UPDATE transactions SET payee_id=?1,payee=?2,amount_x4=?3,vat_x4=?4,
             vat_user_x4=?5,dt_sent=?6,dt_cleared=?7,dt_post=?8 WHERE id=?9",
            rusqlite::params![
                payee_id,
                payee,
                t.amount.as_ref().and_then(|m| m.x4()),
                t.vat.as_ref().and_then(|m| m.x4()),
                t.vat_user.as_ref().and_then(|m| m.x4()),
                t.dt_sent.as_ref().map(|d| d.iso.clone()),
                t.dt_cleared.as_ref().map(|d| d.iso.clone()),
                t.dt_post.as_ref().map(|d| d.iso.clone()),
                id
            ],
        )?;
    }
    for s in &canon.entities.securities {
        let Some(id) = s.id.source else { continue };
        tx.execute(
            "UPDATE securities SET symbol=?1 WHERE id=?2",
            rusqlite::params![s.symbol, id],
        )?;
    }
    for p in &canon.entities.prices {
        let Some(security) = p.security_id.source else { continue };
        let Some(date) = p.date.as_ref().map(|d| d.iso.clone()) else { continue };
        let x4 = p.value.as_ref().and_then(|m| m.x4());
        let raw = p
            .extra
            .iter()
            .find(|e| e.column == "dPrice_raw")
            .and_then(|e| e.value.as_f64());
        tx.execute(
            "INSERT INTO security_prices(security_id,date,price_x4,price_milli,price_raw)
             VALUES(?1,?2,?3,?4,?5)",
            rusqlite::params![security, date, x4, x4.map(|v| v / 10), raw],
        )?;
    }

    // La valuta base serve anche ai preventivi: la stessa mappa di Canon X
    // (`map_budgets`) produce anno e dodici rate, senza passare da `f64`.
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
    let (mapped_budgets, _) = crate::canon::from_mny::map_budgets(&mny, &base_currency);
    let mut budgets = 0usize;
    for b in &mapped_budgets {
        let Some(cat) = b.category_id.source else {
            continue;
        };
        tx.execute(
            "INSERT OR REPLACE INTO budget_years(category_id,year,monthly_x4,occasional_x4) \
             VALUES(?1,?2,?3,?4)",
            rusqlite::params![
                cat,
                b.year,
                b.monthly.as_ref().and_then(|m| m.x4()),
                b.occasional.as_ref().and_then(|m| m.x4())
            ],
        )?;
        let mut explicit_months = false;
        for (i, m) in b.months.iter().enumerate() {
            let Some(m) = m else { continue };
            explicit_months = true;
            let amount_x4 = m.x4().unwrap_or(0);
            tx.execute(
                "INSERT OR REPLACE INTO budget_months(category_id,year,month,amount_x4) \
                 VALUES(?1,?2,?3,?4)",
                rusqlite::params![cat, b.year, (i + 1) as i64, amount_x4],
            )?;
            // La tabella storica resta in centesimi per la UI; l'esattezza
            // vive in `budget_months.amount_x4`.
            tx.execute(
                "INSERT OR REPLACE INTO budgets(category_id,month,amount) VALUES(?1,?2,?3)",
                rusqlite::params![cat, format!("{:04}-{:02}", b.year, i + 1), m.cents()],
            )?;
        }
        // Gli archivi che non hanno le dodici rate esplicite conservano solo
        // `amtMonthly`: la UI continua a vedere il budget in ogni mese, invece
        // di perderlo o di mostrarlo soltanto a gennaio.
        if !explicit_months {
            if let Some(monthly) = &b.monthly {
                for month in 1..=12 {
                    tx.execute(
                        "INSERT OR REPLACE INTO budgets(category_id,month,amount) VALUES(?1,?2,?3)",
                        rusqlite::params![
                            cat,
                            format!("{:04}-{:02}", b.year, month),
                            monthly.cents()
                        ],
                    )?;
                }
            }
        }
        budgets += 1;
    }
    tx.execute(
        "INSERT OR REPLACE INTO settings(key,value) VALUES('last_mny_import',?1)",
        rusqlite::params![path.display().to_string()],
    )?;
    // `base_currency` è già stata calcolata prima dei preventivi: la valuta
    // dell'archivio è quella dei suoi conti, non un valore predefinito.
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
    report.invoices = invoice_count;
    report.invoice_lines = invoice_line_count;
    report.invoice_payments = invoice_payment_count;
    report.currencies = currency_catalog.len();
    report.exchange_rates = exchange_rates.len();
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::investments;

    fn sample() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.mny")
    }

    /// Il tipo 11 del TDEF è l'oggetto OLE/GUID (per esempio `rgbEntryId` dei
    /// beneficiari): va letto come binario, non come testo. Senza questo caso
    /// il campo arrivava come nullo e risultava scoperto nel report di
    /// copertura.
    #[test]
    fn il_tipo_ole_si_legge_come_binario() {
        assert_eq!(column_kind(JET_OLE), ColumnKind::Binary);
        assert_eq!(column_kind(JET_BINARY), ColumnKind::Binary);
        assert_eq!(column_kind(JET_MEMO), ColumnKind::Text);
        let db = MnyDatabase::open(sample()).unwrap();
        let Some(tabella) = db.table("hpay") else { return };
        let ole: Vec<String> = tabella
            .cols
            .iter()
            .filter(|c| c.col_type == JET_OLE)
            .map(|c| c.name.clone())
            .collect();
        if ole.is_empty() {
            return; // fixture senza colonne OLE: niente da misurare
        }
        // Il TDEF dichiara il tipo 11: la colonna deve esistere con quel tipo e
        // la tabella deve leggersi (prima il tipo 11 cadeva nel testo).
        for nome in &ole {
            let colonna = tabella
                .cols
                .iter()
                .find(|c| &c.name == nome)
                .expect("colonna OLE nel TDEF");
            assert_eq!(colonna.col_type, JET_OLE);
            assert_eq!(column_kind(colonna.col_type), ColumnKind::Binary);
        }
        db.read_table("hpay").expect("hpay leggibile col tipo 11");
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

    /// `hcrnc` e `hcrncFrom` non sono solo un dettaglio dei conti: contengono
    /// il catalogo delle valute e i cambi con la loro data. L'import deve
    /// conservarli anche quando nessun conto usa quella valuta (GAP-009).
    #[test]
    fn import_conserva_catalogo_valute_e_cambi_storici() {
        let path = sample();
        if !path.exists() {
            return;
        }
        let mut db = Db::memory(false).unwrap();
        let report = import_mny(&mut db, &path).unwrap();
        assert_eq!(report.currencies, 44, "catalogo hcrnc");
        assert_eq!(report.exchange_rates, 11, "cambi hcrncFrom");
        let (currencies, rates): (i64, i64) = db
            .conn
            .query_row(
                "SELECT (SELECT COUNT(*) FROM currencies),
                        (SELECT COUNT(*) FROM exchange_rates)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((currencies, rates), (44, 11));
        let rate: f64 = db
            .conn
            .query_row(
                "SELECT rate FROM exchange_rates
                 WHERE from_currency = 43 AND to_currency = 24 AND date = '2000-01-16'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!((rate - 1936.27).abs() < 0.001, "cambio ITL inatteso: {rate}");
        let (historical, date) = db.historical_rate("ITL").unwrap().expect("cambio ITL");
        assert!((historical - 1936.27).abs() < 0.001);
        assert_eq!(date, NaiveDate::from_ymd_opt(2000, 1, 16).unwrap());
        assert_eq!(
            db.convert_currency(Money::from_units(1_000_000), "ITL", "EUR", 1.0)
                .unwrap(),
            Money::from_cents(51_646)
        );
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
        let invoices: i64 = app
            .conn
            .query_row("SELECT COUNT(*) FROM invoices", [], |r| r.get(0))
            .unwrap();
        assert_eq!(invoices as usize, report.invoices, "fatture del file importato");
        assert_eq!(report.invoices, 69);
        let stale_invoice: i64 = app
            .conn
            .query_row(
                "SELECT COUNT(*) FROM invoices WHERE number = '1/2026'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(stale_invoice, 0, "la fattura di prova è sopravvissuta");
        let lines: i64 = app
            .conn
            .query_row("SELECT COUNT(*) FROM invoice_lines", [], |r| r.get(0))
            .unwrap();
        assert_eq!(lines as usize, report.invoice_lines);
        let parties: i64 = app
            .conn
            .query_row("SELECT COUNT(*) FROM parties", [], |r| r.get(0))
            .unwrap();
        assert_eq!(parties, 2, "clienti del file importato");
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
        let occurrences: i64 = app
            .conn
            .query_row("SELECT COUNT(*) FROM scheduled_occurrences", [], |r| r.get(0))
            .unwrap();
        assert_eq!(occurrences as usize, report.scheduled_occurrences);
        assert_eq!(
            report.scheduled_occurrences, 18,
            "occorrenze collegate alle serie"
        );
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

    /// L'archivio di esempio ha 61 operazioni IVA al 20% (600.000 su un
    /// lordo di 3.600.000) e la categoria 153 porta `dVat=20`. Entrambi i
    /// campi IVA sono presenti nel file, quindi l'import li conserva.
    #[test]
    fn importa_aliquota_e_campi_iva_dell_originale() {
        let path = sample();
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        import_mny(&mut app, &path).unwrap();
        let category = app
            .categories()
            .unwrap()
            .into_iter()
            .find(|c| c.id == 153)
            .expect("categoria 153");
        assert_eq!(category.vat_rate, 20.0, "dVat della categoria 153");
        let vat = Money::from_units(600_000).cents();
        let (count, with_user): (i64, i64) = app
            .conn
            .query_row(
                "SELECT COUNT(*), SUM(vat_user = ?1) FROM transactions
                 WHERE vat = ?1 AND category_id = 153",
                rusqlite::params![vat],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(count, 61, "operazioni IVA al 20% importate");
        assert_eq!(with_user, 61, "amtVATUser conservato accanto ad amtVat");
    }

    /// La copia della prova live contiene l'override manuale dimostrato:
    /// lordo 1.234.567,00 con IVA 250.000,00 scritta in entrambi i campi.
    #[test]
    fn importa_l_override_manuale_dimostrato() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".parity/iva_live/session.mny");
        if !path.exists() {
            return;
        }
        let mut app = Db::memory(false).unwrap();
        import_mny(&mut app, &path).unwrap();
        let (amount, vat, user): (i64, i64, i64) = app
            .conn
            .query_row(
                "SELECT amount, vat, vat_user FROM transactions
                 WHERE vat = ?1 AND vat_user = ?1",
                rusqlite::params![Money::from_units(250_000).cents()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(amount, Money::from_units(1_234_567).cents());
        assert_eq!(vat, Money::from_units(250_000).cents());
        assert_eq!(user, Money::from_units(250_000).cents());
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
    fn prezzi_movimenti_decode_jet_money_non_perde_i_decimali() {
        let table = MnyTable {
            name: "htrn".into(), tdef_page: 0, num_rows: 1,
            cols: vec![MnyColumn { name: "ps".into(), col_type: JET_MONEY, num: 0, off_v: 0 }],
        };
        // Una riga con un solo campo variabile JET_MONEY, offset inversi e null bitmap.
        let mut bytes = vec![1, 0];
        bytes.extend_from_slice(&138_780_i64.to_le_bytes());
        bytes.extend_from_slice(&10_u16.to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.push(1);
        let row = decode_row(&bytes, &table).unwrap();
        assert_eq!(f(&row, "ps"), Some(13.878));
    }

    #[test]
    fn prezzi_movimenti_importati_rispecchiano_htrn() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".parity/reference_aggiornato.mny");
        let original = MnyDatabase::open(&path).unwrap();
        let source = original.read_table("htrn").unwrap();
        let mut app = Db::memory(false).unwrap();
        import_mny(&mut app, &path).unwrap();
        let movements = app.investment_transactions(None).unwrap();
        let mut fractional = 0;
        for movement in &movements {
            let row = source.iter().find(|row| i(row, "htrn") == movement.tx_id).unwrap();
            let unit_price = f(row, "ps").unwrap_or(0.0);
            let amount = f(row, "amt").unwrap_or(0.0);
            if unit_price.abs() > 1e-9 || (movement.shares.abs() > 1e-9 && amount.abs() > 1e-9) {
                let raw = if unit_price.abs() > 1e-9 { unit_price } else { amount.abs() / movement.shares };
                let expected = Price::from_float(raw);
                assert_eq!(movement.price, expected, "htrn {:?}", movement.tx_id);
                if expected.milli() % 10 != 0 { fractional += 1; }
            }
        }
        assert!(fractional > 0, "la fixture deve esercitare un prezzo oltre i centesimi");
        assert_eq!(investment_price(13.878, 72.0, 999.22, Price::ZERO), Price::from_milli(13_878));
        assert_eq!(investment_price(0.0, 72.0, 999.216, Price::ZERO), Price::from_milli(13_878));
        assert_eq!(investment_price(0.0, 0.0, 0.0, Price::from_milli(13_878)), Price::from_milli(13_878));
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

    #[test]
    fn beneficiari_canon_fonte_unica_e_riferimenti_coerenti() {
        let path = sample();
        let mny = MnyDatabase::open(&path).unwrap();
        let rows = mny.read_table_exact("hpay").unwrap();
        // Ricostruzione esplicita del vecchio percorso: hpay → id + szFull.
        let legacy: std::collections::BTreeMap<i64, String> = rows
            .iter()
            .filter_map(|r| match (r.get("hpay"), r.get("szFull")) {
                (Some(ExactValue::Int(id)), Some(ExactValue::Text(name))) => {
                    Some((*id, name.clone()))
                }
                _ => None,
            })
            .collect();
        let canon = crate::canon::from_mny_file(&path).expect("canon sample");
        let canon_map: std::collections::BTreeMap<i64, String> = canon
            .entities
            .payees
            .iter()
            .filter_map(|p| p.id.source.map(|id| (id, p.name.clone())))
            .collect();
        assert_eq!(legacy, canon_map, "legacy e Canon devono coincidere");
        assert_eq!(canon.entities.payees.len(), 9);

        // L'anagrafica trasportata non perde nessuna colonna di hpay.
        let table = mny.table("hpay").unwrap();
        for p in &canon.entities.payees {
            let id = p.id.source.expect("id beneficiario");
            let row = rows
                .iter()
                .find(|r| matches!(r.get("hpay"), Some(ExactValue::Int(v)) if *v == id))
                .expect("riga hpay");
            let expected: std::collections::BTreeSet<String> = table
                .cols
                .iter()
                .map(|c| c.name.clone())
                .filter(|n| n != "hpay" && n != "szFull")
                .collect();
            let actual: std::collections::BTreeSet<String> =
                p.extra.iter().map(|e| e.column.clone()).collect();
            assert_eq!(actual, expected, "campi anagrafici del beneficiario {id}");
            if let Some(ExactValue::Text(name)) = row.get("szFull") {
                assert_eq!(&p.name, name);
            }
        }

        // Ogni riferimento nel Canon punta a un beneficiario della stessa mappa.
        for t in &canon.entities.transactions {
            if let Some(p) = &t.payee {
                if let Some(id) = p.source {
                    assert_eq!(
                        canon_map.get(&id).map(String::as_str),
                        p.key.strip_prefix("name:"),
                        "riferimento beneficiario della transazione {}",
                        t.id.key
                    );
                }
            }
        }

        // Il percorso legacy e il Canon producono gli stessi riferimenti in SQLite.
        let mut db = Db::memory(false).unwrap();
        import_mny(&mut db, &path).unwrap();

        // Anche le serie ricorrenti usano la stessa mappa, non solo il registro.
        let scheduled_rows: std::collections::HashMap<i64, String> = {
            let mut stmt = db
                .conn
                .prepare("SELECT id, payee FROM scheduled")
                .unwrap();
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .map(|r| r.unwrap())
                .collect()
        };
        for s in &canon.entities.scheduled {
            let Some(id) = s.id.source else { continue };
            let expected = s
                .payee
                .as_ref()
                .map(|p| p.key.strip_prefix("name:").unwrap_or(&p.key))
                .unwrap_or("");
            assert_eq!(
                scheduled_rows.get(&id).map(String::as_str),
                Some(expected),
                "beneficiario della serie {id}"
            );
        }
        let payees: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM payees", [], |r| r.get(0))
            .unwrap();
        assert_eq!(payees, 9);
        let dangling: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions t LEFT JOIN payees p ON p.id=t.payee_id \
                 WHERE t.payee_id IS NOT NULL AND p.id IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(dangling, 0, "nessun riferimento a beneficiario inesistente");
        let mismatched: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions t JOIN payees p ON p.id=t.payee_id \
                 WHERE t.payee <> p.name",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(mismatched, 0, "il testo viene dalla stessa fonte");
        let synthetic: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions WHERE payee_id IS NULL AND payee <> ''",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(synthetic, 0, "nessun nome sintetico per hpay nullo");
    }
}
