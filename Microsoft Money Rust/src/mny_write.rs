//! mny_write.rs — percorso inverso del lettore `.mny`: ricostruzione delle pagine.
//!
//! Pagine da 4096 byte: dati (`01 01`, intestazione 14, slot da 14, righe verso
//! il fondo) e TDEF (`02 01`, intestazione 55, indici da 12, colonne da 25, nomi
//! UTF-16LE). Riscrivere il campione deve restituire gli stessi byte: ogni
//! differenza e' un difetto del writer, non del campione.
//!
//! Regola: una riga non modificata conserva l'offset che le ha dato Money 2000 e
//! non viene mai rimpacchettata (e' il difetto che faceva rifiutare le tabelle
//! fatture al modulo Fatturazione).
//!
//! TDEF (Jet4, cfr. mdbtools HACKING.md): intestazione di pagina di 8 byte
//! (`02`, `01`, spazio libero a offset 2, `next_pg` a offset 4), poi il blocco
//! di 55 byte con `tdef_len` a offset 8, `num_idx` a 47, `num_real_idx` a 51,
//! `num_cols` a 45. Nel campione `tdef_len` e' la lunghezza della definizione
//! della catena (misurata: 15 -> 604 da 7349 byte, 292 -> 613 da 4872).
//!
//! Dopo il blocco vengono, in quest'ordine: gli indici fisici (12 byte l'uno),
//! i descrittori di colonna (25), i nomi delle colonne, poi le sezioni degli
//! indici fisici e logici e il blocco delle colonne a lunghezza variabile. Il
//! modello legge indici, colonne e nomi; cio' che segue e' la *coda* dello
//! schema, portata byte per byte: serve alla parita' esatta e non viene
//! reinterpretata. Per le tabelle semplici la coda e' vuota.
//!
//! Quando `next_pg` non e' zero la definizione continua nella pagina puntata,
//! che porta il proprio payload a partire dall'ottetto 8 senza blocco.

pub const PAGE_SIZE: usize = 4096;

const HEADER: usize = 14;
const DELETED: u16 = 0x8000;
const MASK: u16 = 0x1FFF;
const TDEF_BASE: usize = 8;
const TDEF_HEADER: usize = 55;
const TDEF_INDEX: usize = 12;
const TDEF_COLUMN: usize = 25;
const MAX_INDICI: usize = 64;
const MAX_COLONNE: usize = 200;
const MAX_CATENA: usize = 8;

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
    /// Coda dello schema dopo i nomi: sezioni degli indici e colonne variabili,
    /// portate come stanno nel file.
    pub tail: Vec<u8>,
    pub counters: (usize, usize),
    pub chain: Vec<usize>,
    pub payload: Vec<u8>,
    pub opaque: bool,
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
    pub tdef_continuations: usize,
    pub data_pages: Vec<DataPage>,
    pub skipped: Vec<(usize, String)>,
}

impl Rewritten {
    pub fn rebuilt(&self) -> usize {
        self.tdef_pages.len() + self.tdef_continuations + self.data_pages.len()
    }

    pub fn verbatim(&self) -> usize {
        self.skipped.len()
    }

    pub fn tdef_opache(&self) -> Vec<usize> {
        self.tdef_pages.iter().filter(|t| t.opaque).map(|t| t.page).collect()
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

/// Corpo dello schema: indici, colonne, nomi e coda. Sono i byte che seguono il
/// blocco di intestazione TDEF; e' questo che si confronta con il file.
pub fn schema_body(t: &TdefPage) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    for index in &t.indexes {
        body.extend_from_slice(index);
    }
    for column in &t.columns {
        body.push(column.col_type);
        body.extend_from_slice(&column.rest[0..4]);
        body.extend_from_slice(&column.num.to_le_bytes());
        body.extend_from_slice(&column.off_v.to_le_bytes());
        body.extend_from_slice(&column.rest[4..]);
    }
    for column in &t.columns {
        body.extend_from_slice(&(column.name.len() as u16).to_le_bytes());
        body.extend_from_slice(&column.name);
    }
    body.extend_from_slice(&t.tail);
    body
}

/// Blocco di intestazione + corpo: i byte della definizione a partire
/// dall'ottetto 8 della testa.
pub fn schema_bytes(t: &TdefPage) -> Vec<u8> {
    let mut schema: Vec<u8> = Vec::new();
    schema.extend_from_slice(&t.header[0..8]);
    schema.extend_from_slice(&(t.rows as u32).to_le_bytes());
    schema.extend_from_slice(&t.header[12..TDEF_HEADER]);
    schema.extend_from_slice(&schema_body(t));
    schema
}

fn parse_schema(
    page: usize,
    header: &[u8],
    rows: usize,
    body: &[u8],
    indexes: usize,
    columns: usize,
    nomi_stretti: bool,
    raccogli_coda: bool,
) -> Result<TdefPage, String> {
    let mut at = 0usize;
    let mut idx = Vec::with_capacity(indexes.min(MAX_INDICI));
    for i in 0..indexes {
        if at + TDEF_INDEX > body.len() {
            return Err(format!("pagina TDEF {}: indice {} oltre lo schema", page, i));
        }
        idx.push(body[at..at + TDEF_INDEX].to_vec());
        at += TDEF_INDEX;
    }
    let mut cols = Vec::with_capacity(columns.min(MAX_COLONNE));
    for i in 0..columns {
        if at + TDEF_COLUMN > body.len() {
            return Err(format!("pagina TDEF {}: colonna {} oltre lo schema", page, i));
        }
        let entry = &body[at..at + TDEF_COLUMN];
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
        let len = le16(body, at)
            .ok_or_else(|| format!("pagina TDEF {}: nome {} illeggibile", page, i))?;
        at += 2;
        if at + len > body.len() {
            return Err(format!("pagina TDEF {}: nome {} oltre lo schema", page, i));
        }
        if nomi_stretti {
            if len < 2 || len % 2 != 0 {
                return Err(format!("pagina TDEF {}: nome {} di lunghezza {}", page, i, len));
            }
            for coppia in body[at..at + len].chunks(2) {
                if coppia[1] != 0 || !((0x20..=0x7E).contains(&coppia[0]) || coppia[0] == 0) {
                    return Err(format!("pagina TDEF {}: nome {} non testuale", page, i));
                }
            }
        }
        cols[i].name = body[at..at + len].to_vec();
        at += len;
    }
    let tail = if raccogli_coda { body[at..].to_vec() } else { Vec::new() };
    if !raccogli_coda && at != body.len() {
        return Err(format!(
            "pagina TDEF {}: {} byte dopo i nomi",
            page,
            body.len() - at
        ));
    }
    Ok(TdefPage {
        page,
        rows,
        header: header.to_vec(),
        indexes: idx,
        columns: cols,
        tail,
        counters: (indexes, columns),
        chain: vec![page],
        payload: Vec::new(),
        opaque: false,
    })
}

/// Lettura a pagina singola: vale per le pagine senza continuazione. Usa i soli
/// contatori dichiarati, come il lettore di riferimento, e verifica che il corpo
/// riemesso coincida con i byte che seguono il blocco di intestazione.
fn tdef_pagina_singola(page: usize, head: &[u8]) -> Option<TdefPage> {
    if le32(head, 4)? != 0 {
        return None;
    }
    let header = head[TDEF_BASE..TDEF_BASE + TDEF_HEADER].to_vec();
    let rows = le32(head, TDEF_BASE + 8)?;
    let indici = le32(head, TDEF_BASE + 43)?;
    let colonne = le16(head, TDEF_BASE + 37)?;
    let disponibili = &head[TDEF_BASE + TDEF_HEADER..];
    let mut candidate: Vec<(usize, usize)> = vec![(indici, colonne)];
    let singoli = (head[TDEF_BASE + 43] as usize, head[TDEF_BASE + 37] as usize);
    if !candidate.contains(&singoli) {
        candidate.push(singoli);
    }
    for (i, c) in candidate {
        if let Ok(t) = parse_schema(page, &header, rows, disponibili, i, c, false, true) {
            let body = schema_body(&t);
            if body.len() <= disponibili.len() && disponibili[..body.len()] == body[..] {
                let fine = (TDEF_BASE + TDEF_HEADER + body.len()).min(PAGE_SIZE);
                let payload = head[TDEF_BASE..fine].to_vec();
                return Some(TdefPage { chain: vec![page], payload, ..t });
            }
        }
    }
    None
}

/// Lettura a catena: la definizione continua nelle pagine puntate da `next_pg`.
/// Il corpo si ricompone (testa dopo il blocco, continuazioni dall'ottetto 8) e
/// si accetta solo la lettura che lo riproduce byte per byte; i nomi devono
/// essere testuali, cosi' i contatori dichiarati restano verificati.
fn tdef_catena(page: usize, data: &[u8], head: &[u8]) -> Option<TdefPage> {
    let libero = le16(head, 2)?;
    if libero > PAGE_SIZE {
        return None;
    }
    let usati = PAGE_SIZE - libero;
    let header = head[TDEF_BASE..TDEF_BASE + TDEF_HEADER].to_vec();
    let rows = le32(head, TDEF_BASE + 8)?;
    let totale = le32(head, TDEF_BASE)?;
    if totale < TDEF_HEADER {
        return None;
    }
    let necessari = totale - TDEF_HEADER;
    let indici = le32(head, TDEF_BASE + 43)?;
    let colonne = le16(head, TDEF_BASE + 37)?;
    let mut body: Vec<u8> = Vec::new();
    if usati > TDEF_BASE + TDEF_HEADER {
        body.extend_from_slice(&head[TDEF_BASE + TDEF_HEADER..usati]);
    }
    let mut payload = head[TDEF_BASE..usati.max(TDEF_BASE + TDEF_HEADER)].to_vec();
    let mut catena = vec![page];
    let mut prossimo = le32(head, 4)?;
    while body.len() < necessari && catena.len() < MAX_CATENA {
        if prossimo == 0 || (prossimo + 1) * PAGE_SIZE > data.len() {
            break;
        }
        let p = &data[prossimo * PAGE_SIZE..(prossimo + 1) * PAGE_SIZE];
        if p[0] != 0x02 || p[1] != 0x01 {
            break;
        }
        let usati_p = match le16(p, 2) {
            Some(l) if l <= PAGE_SIZE && l >= TDEF_BASE => PAGE_SIZE - l,
            _ => break,
        };
        let quanti = (usati_p - TDEF_BASE).min(necessari - body.len());
        if quanti == 0 {
            break;
        }
        body.extend_from_slice(&p[TDEF_BASE..TDEF_BASE + quanti]);
        payload.extend_from_slice(&p[TDEF_BASE..usati_p]);
        catena.push(prossimo);
        prossimo = le32(p, 4)?;
    }
    if body.len() > necessari {
        body.truncate(necessari);
    }
    if body.len() != necessari {
        return None;
    }
    let mut candidate: Vec<(usize, usize)> = vec![(indici, colonne)];
    let singoli = (head[TDEF_BASE + 43] as usize, head[TDEF_BASE + 37] as usize);
    if !candidate.contains(&singoli) {
        candidate.push(singoli);
    }
    for (i, c) in candidate {
        if let Ok(t) = parse_schema(page, &header, rows, &body, i, c, true, true) {
            if schema_body(&t) == body {
                return Some(TdefPage { chain: catena.clone(), payload: payload.clone(), ..t });
            }
        }
    }
    for colonne in 1..=MAX_COLONNE {
        for indici in 0..=MAX_INDICI {
            let minimo = indici * TDEF_INDEX + colonne * (TDEF_COLUMN + 2);
            if minimo > body.len() {
                continue;
            }
            if let Ok(t) = parse_schema(page, &header, rows, &body, indici, colonne, true, true) {
                if schema_body(&t) == body {
                    return Some(TdefPage { chain: catena.clone(), payload: payload.clone(), ..t });
                }
            }
        }
    }
    None
}

fn tdef_opaca(page: usize, pagina: &[u8]) -> TdefPage {
    let usati = match le16(pagina, 2) {
        Some(libero) if libero <= PAGE_SIZE && libero >= TDEF_BASE => PAGE_SIZE - libero,
        _ => PAGE_SIZE,
    };
    TdefPage {
        page,
        rows: le32(pagina, TDEF_BASE + 8).unwrap_or(0),
        header: pagina[TDEF_BASE..TDEF_BASE + TDEF_HEADER].to_vec(),
        indexes: Vec::new(),
        columns: Vec::new(),
        tail: Vec::new(),
        counters: (0, 0),
        chain: vec![page],
        payload: pagina[TDEF_BASE..usati.max(TDEF_BASE + TDEF_HEADER)].to_vec(),
        opaque: true,
    }
}

pub fn parse_tdef_chain(page: usize, data: &[u8]) -> Result<TdefPage, String> {
    let inizio = page * PAGE_SIZE;
    if inizio + PAGE_SIZE > data.len() {
        return Err(format!("pagina TDEF {}: oltre il file", page));
    }
    let head = &data[inizio..inizio + PAGE_SIZE];
    if head[0] != 0x02 || head[1] != 0x01 {
        return Err(format!("pagina {}: non e' una TDEF", page));
    }
    if let Some(t) = tdef_pagina_singola(page, head) {
        return Ok(t);
    }
    if let Some(t) = tdef_catena(page, data, head) {
        return Ok(t);
    }
    Ok(tdef_opaca(page, head))
}

pub fn parse_tdef_page(page: usize, data: &[u8]) -> Result<TdefPage, String> {
    parse_tdef_chain(page, data)
}

pub fn encode_tdef_page(t: &TdefPage, original: &[u8]) -> Result<Vec<u8>, String> {
    let body = schema_body(t);
    let inizio = TDEF_BASE + TDEF_HEADER;
    if inizio + body.len() > PAGE_SIZE {
        return Err(format!("pagina TDEF {}: schema oltre la pagina", t.page));
    }
    let stored = &original[inizio..inizio + body.len()];
    if stored != body.as_slice() {
        let mut diff = 0usize;
        while diff < body.len() && stored[diff] == body[diff] {
            diff += 1;
        }
        return Err(format!(
            "pagina TDEF {}: schema diverso al byte {} (atteso {:#04x}, ottenuto {:#04x})",
            t.page,
            inizio + diff,
            stored.get(diff).copied().unwrap_or(0),
            body.get(diff).copied().unwrap_or(0)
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
    let mut tdef_continuations = 0usize;
    let mut data_pages = Vec::new();
    let mut skipped: Vec<(usize, String)> = Vec::new();
    let mut consumate = vec![false; pages];
    for n in 0..pages {
        if consumate[n] {
            continue;
        }
        let start = n * PAGE_SIZE;
        let page = &data[start..start + PAGE_SIZE];
        if page[1] != 0x01 {
            continue;
        }
        if page[0] == 0x02 {
            match parse_tdef_chain(n, data) {
                Ok(t) => {
                    for altra in &t.chain {
                        if *altra < pages && *altra != n {
                            consumate[*altra] = true;
                            tdef_continuations += 1;
                        }
                    }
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
    Ok(Rewritten { bytes, pages, tdef_pages, tdef_continuations, data_pages, skipped })
}
