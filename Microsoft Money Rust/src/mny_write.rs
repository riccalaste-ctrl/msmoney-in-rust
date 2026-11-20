//! mny_write.rs — percorso inverso del lettore `.mny`: ricostruzione delle pagine.
//!
//! Il database MSISAM e' una sequenza di pagine da 4096 byte: pagine dati
//! (`01 01`) con intestazione di 14 byte, tabella degli slot da 14 e righe
//! impacchettate verso il fondo; pagine TDEF (`02 01`) con intestazione di 55
//! byte, indici da 12, colonne da 25 e nomi UTF-16LE.
//!
//! Qui ogni pagina viene decodificata e riemessa; tutto cio' che il lettore non
//! modella (pagine di sistema, mappe, riempimento, byte delle righe non
//! toccate) resta copiato alla lettera. Riscrivere il campione deve quindi
//! restituire gli stessi byte: ogni differenza e' un difetto del writer.
//!
//! Regola di impaginazione: una riga non modificata conserva l'offset che le ha
//! dato Money 2000 e non viene mai rimpacchettata. E' il difetto che faceva
//! rifiutare le tabelle fatture (`hUKInv*`) al modulo Fatturazione, dove una
//! riscrittura identica spostava comunque 153 byte della pagina dati.
//!
//! Due convenzioni di Jet che il modello deve rispettare, altrimenti lo slot
//! torna indietro diverso da com'era:
//! - uno slot mai usato vale `0x0000` (bit di cancellazione spento, offset
//!   nullo): e' vuoto, non un errore;
//! - i bit alti dello slot che non siano l'offset (`0x8000` cancellato, ma
//!   anche i flag che Money usa per le righe lunghe) vanno conservati cosi'
//!   come sono: si riscrive solo la parte di offset.

pub const PAGE_SIZE: usize = 4096;

const HEADER: usize = 14;
const DELETED: u16 = 0x8000;
const MASK: u16 = 0x1FFF;
const TDEF_BASE: usize = 8;
const TDEF_HEADER: usize = 55;
const TDEF_INDEX: usize = 12;
const TDEF_COLUMN: usize = 25;

fn le16(bytes: &[u8], at: usize) -> Option<usize> {
    if at + 2 > bytes.len() {
        return None;
    }
    Some(u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize)
}

fn le32(bytes: &[u8], at: usize) -> Option<usize> {
    if at + 4 > bytes.len() {
        return None;
    }
    Some(u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TdefColumn {
    pub col_type: u8,
    pub num: u16,
    pub off_v: u16,
    pub rest: Vec<u8>,
    pub name: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TdefPage {
    pub page: usize,
    pub rows: usize,
    pub header: Vec<u8>,
    pub indexes: Vec<Vec<u8>>,
    pub columns: Vec<TdefColumn>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowExtent {
    pub slot: usize,
    pub deleted: bool,
    pub raw: u16,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataPage {
    pub page: usize,
    pub owner_tdef: usize,
    pub slots: usize,
    pub empty_slots: usize,
    pub stored_free: usize,
    pub rows: Vec<RowExtent>,
    pub first_row_start: usize,
    pub gap_bytes: usize,
    pub deleted_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct Rewritten {
    pub bytes: Vec<u8>,
    pub pages: usize,
    pub tdef_pages: Vec<TdefPage>,
    pub data_pages: Vec<DataPage>,
    pub skipped: Vec<(usize, String)>,
}

impl Rewritten {
    /// Pagine decodificate e riemesse dal modello.
    pub fn rebuilt(&self) -> usize {
        self.tdef_pages.len() + self.data_pages.len()
    }

    /// Pagine che il modello non sa ancora ricostruire: restano identiche
    /// perche' non vengono toccate, ma restano anche un debito dichiarato.
    pub fn verbatim(&self) -> usize {
        self.skipped.len()
    }
}

pub fn parse_data_page(page: usize, bytes: &[u8]) -> Result<DataPage, String> {
    if bytes.len() < PAGE_SIZE {
        return Err(format!("pagina {}: troncata", page));
    }
    if bytes[1] != 0x01 || bytes[0] != 0x01 {
        return Err(format!("pagina {}: non e' una pagina dati", page));
    }
    let owner_tdef = le32(bytes, 4).ok_or_else(|| format!("pagina {}: TDEF illeggibile", page))?;
    let stored_free =
        le16(bytes, 2).ok_or_else(|| format!("pagina {}: spazio libero illeggibile", page))?;
    let slots = le16(bytes, 12).ok_or_else(|| format!("pagina {}: numero slot illeggibile", page))?;
    if HEADER + slots * 2 > PAGE_SIZE {
        return Err(format!("pagina {}: {} slot non stanno nella pagina", page, slots));
    }
    let mut raw = Vec::with_capacity(slots);
    for i in 0..slots {
        let at = HEADER + i * 2;
        raw.push(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    }
    let mut offsets: Vec<usize> = raw
        .iter()
        .filter(|s| *s & DELETED == 0)
        .map(|s| (*s & MASK) as usize)
        .filter(|o| *o != 0)
        .collect();
    offsets.sort_unstable();
    offsets.dedup();
    let mut rows = Vec::with_capacity(slots);
    let mut empty_slots = 0usize;
    let mut first_row_start = PAGE_SIZE;
    let mut deleted_bytes = 0usize;
    for (slot, value) in raw.iter().enumerate() {
        let deleted = value & DELETED != 0;
        let offset = (*value & MASK) as usize;
        if offset == 0 {
            // Slot mai usato: nessuna riga, nessun byte da contare.
            empty_slots += 1;
            continue;
        }
        if deleted {
            let valid = offset >= HEADER + slots * 2 && offset < PAGE_SIZE;
            let end = if valid {
                offsets.iter().copied().find(|o| *o > offset).unwrap_or(PAGE_SIZE)
            } else {
                offset
            };
            if valid && end > offset {
                deleted_bytes += end - offset;
                if offset < first_row_start {
                    first_row_start = offset;
                }
            }
            rows.push(RowExtent {
                slot,
                deleted,
                raw: *value,
                start: if valid { offset } else { 0 },
                end: if valid { end } else { 0 },
            });
            continue;
        }
        if offset < HEADER + slots * 2 || offset >= PAGE_SIZE {
            return Err(format!(
                "pagina {}: slot {} con offset {} fuori intervallo",
                page, slot, offset
            ));
        }
        let end = offsets.iter().copied().find(|o| *o > offset).unwrap_or(PAGE_SIZE);
        if end <= offset {
            return Err(format!(
                "pagina {}: slot {} non delimitato ({}..{})",
                page, slot, offset, end
            ));
        }
        if offset < first_row_start {
            first_row_start = offset;
        }
        rows.push(RowExtent { slot, deleted, raw: *value, start: offset, end });
    }
    let gap_bytes = if first_row_start == PAGE_SIZE {
        PAGE_SIZE - (HEADER + slots * 2)
    } else {
        first_row_start - (HEADER + slots * 2)
    };
    Ok(DataPage {
        page,
        owner_tdef,
        slots,
        empty_slots,
        stored_free,
        rows,
        first_row_start,
        gap_bytes,
        deleted_bytes,
    })
}

pub fn encode_data_page(d: &DataPage, original: &[u8]) -> Result<Vec<u8>, String> {
    if original.len() < PAGE_SIZE {
        return Err(format!("pagina {}: troncata", d.page));
    }
    let mut out = original.to_vec();
    out[12] = (d.slots & 0xFF) as u8;
    out[13] = ((d.slots >> 8) & 0xFF) as u8;
    for r in &d.rows {
        let at = HEADER + r.slot * 2;
        if at + 2 > PAGE_SIZE {
            return Err(format!("pagina {}: slot {} fuori pagina", d.page, r.slot));
        }
        // Si riscrive il solo offset: i flag alti restano quelli di Money.
        let value = if r.deleted {
            r.raw
        } else {
            (r.raw & !MASK) | ((r.start as u16) & MASK)
        };
        out[at] = (value & 0xFF) as u8;
        out[at + 1] = (value >> 8) as u8;
    }
    Ok(out)
}

pub fn parse_tdef_page(page: usize, bytes: &[u8]) -> Result<TdefPage, String> {
    if bytes.len() < PAGE_SIZE {
        return Err(format!("pagina TDEF {}: troncata", page));
    }
    if bytes[1] != 0x01 || bytes[0] != 0x02 {
        return Err(format!("pagina {}: non e' una TDEF", page));
    }
    let header = bytes[TDEF_BASE..TDEF_BASE + TDEF_HEADER].to_vec();
    let rows = le32(bytes, TDEF_BASE + 8)
        .ok_or_else(|| format!("pagina TDEF {}: righe illeggibili", page))?;
    let columns = le16(bytes, TDEF_BASE + 37)
        .ok_or_else(|| format!("pagina TDEF {}: colonne illeggibili", page))?;
    let indexes = le32(bytes, TDEF_BASE + 43)
        .ok_or_else(|| format!("pagina TDEF {}: indici illeggibili", page))?;
    let mut at = TDEF_BASE + TDEF_HEADER;
    let mut idx = Vec::with_capacity(indexes);
    for i in 0..indexes {
        if at + TDEF_INDEX > PAGE_SIZE {
            return Err(format!("pagina TDEF {}: indice {} oltre la pagina", page, i));
        }
        idx.push(bytes[at..at + TDEF_INDEX].to_vec());
        at += TDEF_INDEX;
    }
    let mut cols = Vec::with_capacity(columns);
    for i in 0..columns {
        if at + TDEF_COLUMN > PAGE_SIZE {
            return Err(format!("pagina TDEF {}: colonna {} oltre la pagina", page, i));
        }
        let entry = &bytes[at..at + TDEF_COLUMN];
        let mut rest = Vec::with_capacity(20);
        rest.extend_from_slice(&entry[1..5]);
        rest.extend_from_slice(&entry[9..25]);
        cols.push(TdefColumn {
            col_type: entry[0],
            num: u16::from_le_bytes([entry[5], entry[6]]),
            off_v: u16::from_le_bytes([entry[7], entry[8]]),
            rest,
            name: Vec::new(),
        });
        at += TDEF_COLUMN;
    }
    for i in 0..columns {
        let len = le16(bytes, at)
            .ok_or_else(|| format!("pagina TDEF {}: nome {} illeggibile", page, i))?;
        at += 2;
        if at + len > PAGE_SIZE {
            return Err(format!("pagina TDEF {}: nome {} oltre la pagina", page, i));
        }
        cols[i].name = bytes[at..at + len].to_vec();
        at += len;
    }
    Ok(TdefPage { page, rows, header, indexes: idx, columns: cols })
}

pub fn encode_tdef_page(t: &TdefPage, original: &[u8]) -> Result<Vec<u8>, String> {
    let mut schema: Vec<u8> = Vec::new();
    schema.extend_from_slice(&t.header[0..8]);
    schema.extend_from_slice(&(t.rows as u32).to_le_bytes());
    schema.extend_from_slice(&t.header[12..TDEF_HEADER]);
    for index in &t.indexes {
        schema.extend_from_slice(index);
    }
    for column in &t.columns {
        schema.push(column.col_type);
        schema.extend_from_slice(&column.rest[0..4]);
        schema.extend_from_slice(&column.num.to_le_bytes());
        schema.extend_from_slice(&column.off_v.to_le_bytes());
        schema.extend_from_slice(&column.rest[4..]);
    }
    for column in &t.columns {
        schema.extend_from_slice(&(column.name.len() as u16).to_le_bytes());
        schema.extend_from_slice(&column.name);
    }
    let end = TDEF_BASE + schema.len();
    if end > PAGE_SIZE {
        return Err(format!("pagina TDEF {}: schema oltre la pagina", t.page));
    }
    let stored = &original[TDEF_BASE..end];
    if stored != schema.as_slice() {
        let mut diff = 0usize;
        while diff < schema.len() && stored[diff] == schema[diff] {
            diff += 1;
        }
        return Err(format!(
            "pagina TDEF {}: schema diverso al byte {} (atteso {:#04x}, ottenuto {:#04x})",
            t.page,
            TDEF_BASE + diff,
            stored.get(diff).copied().unwrap_or(0),
            schema.get(diff).copied().unwrap_or(0)
        ));
    }
    Ok(original.to_vec())
}

pub fn reserialize(data: &[u8]) -> Result<Rewritten, String> {
    if data.len() < PAGE_SIZE {
        return Err(format!("file di {} byte: piu' corto di una pagina", data.len()));
    }
    let pages = data.len() / PAGE_SIZE;
    let mut bytes = data.to_vec();
    let mut tdef_pages = Vec::new();
    let mut data_pages = Vec::new();
    let mut skipped: Vec<(usize, String)> = Vec::new();
    for n in 0..pages {
        let start = n * PAGE_SIZE;
        let page = &data[start..start + PAGE_SIZE];
        if page[1] != 0x01 {
            continue;
        }
        if page[0] == 0x02 {
            let esito = parse_tdef_page(n, page)
                .and_then(|t| encode_tdef_page(&t, page).map(|b| (t, b)));
            match esito {
                Ok((t, b)) => {
                    bytes[start..start + PAGE_SIZE].copy_from_slice(&b);
                    tdef_pages.push(t);
                }
                Err(e) => skipped.push((n, e)),
            }
        } else if page[0] == 0x01 {
            let esito = parse_data_page(n, page)
                .and_then(|d| encode_data_page(&d, page).map(|b| (d, b)));
            match esito {
                Ok((d, b)) => {
                    bytes[start..start + PAGE_SIZE].copy_from_slice(&b);
                    data_pages.push(d);
                }
                Err(e) => skipped.push((n, e)),
            }
        }
    }
    Ok(Rewritten { bytes, pages, tdef_pages, data_pages, skipped })
}
