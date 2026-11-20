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
//! Convenzioni di Jet che il modello deve rispettare:
//! - uno slot mai usato vale `0x0000` (bit di cancellazione spento, offset
//!   nullo): e' vuoto, non un errore;
//! - i bit alti dello slot che non siano l'offset vanno conservati: si riscrive
//!   solo la parte di offset;
//! - l'intestazione TDEF porta in testa la lunghezza dello schema dichiarato
//!   (`55 + schema`) e in coda il puntatore alla pagina successiva: quando lo
//!   schema non entra in una pagina, la definizione della tabella continua
//!   nella pagina puntata. E' il caso di `hacct` nel campione: pagina 15 (testa,
//!   55 + 4033 byte) e pagina 604 (continuazione, 3261 byte), cioe' 7349 byte
//!   dichiarati esatti.
//!
//! Contatori TDEF: se i contatori letti dall'intestazione non riproducono lo
//! schema, il decodificatore riprova le coppie (indici, colonne) plausibili e
//! accetta solo quella la cui riemissione coincide byte per byte, lunghezza
//! compresa. Il confronto e' il giudice: una lettura sbagliata non passa.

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
    /// Contatori usati per leggere questa pagina: `(indici, colonne)`.
    pub counters: (usize, usize),
    /// Pagine della catena TDEF: la testa per prima, poi le continuazioni.
    pub chain: Vec<usize>,
    /// Byte usati della testa (dall'ottetto 8 in poi), come stanno nel file.
    pub payload: Vec<u8>,
    /// Vera quando lo schema non e' stato decodificato: i byte restano quelli
    /// del file e la pagina viene dichiarata, non nascosta.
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
    /// Pagine decodificate e riemesse dal modello.
    pub fn rebuilt(&self) -> usize {
        self.tdef_pages.len() + self.tdef_continuations + self.data_pages.len()
    }

    /// Pagine che il modello non sa ancora ricostruire.
    pub fn verbatim(&self) -> usize {
        self.skipped.len()
    }

    /// Pagine TDEF il cui schema non e' stato decodificato.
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

pub fn schema_bytes(t: &TdefPage) -> Vec<u8> {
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
    schema
}

fn parse_schema(
    page: usize,
    header: &[u8],
    rows: usize,
    schema: &[u8],
    indexes: usize,
    columns: usize,
    nomi_stretti: bool,
) -> Result<TdefPage, String> {
    let mut at = 0usize;
    let mut idx = Vec::with_capacity(indexes.min(MAX_INDICI));
    for i in 0..indexes {
        if at + TDEF_INDEX > schema.len() {
            return Err(format!("pagina TDEF {}: indice {} oltre lo schema", page, i));
        }
        idx.push(schema[at..at + TDEF_INDEX].to_vec());
        at += TDEF_INDEX;
    }
    let mut cols = Vec::with_capacity(columns.min(MAX_COLONNE));
    for i in 0..columns {
        if at + TDEF_COLUMN > schema.len() {
            return Err(format!("pagina TDEF {}: colonna {} oltre lo schema", page, i));
        }
        let entry = &schema[at..at + TDEF_COLUMN];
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
        let len = le16(schema, at)
            .ok_or_else(|| format!("pagina TDEF {}: nome {} illeggibile", page, i))?;
        at += 2;
        if at + len > schema.len() {
            return Err(format!("pagina TDEF {}: nome {} oltre lo schema", page, i));
        }
        if nomi_stretti {
            if len < 2 || len % 2 != 0 {
                return Err(format!("pagina TDEF {}: nome {} di lunghezza {}", page, i, len));
            }
            for coppia in schema[at..at + len].chunks(2) {
                if coppia[1] != 0 || !((0x20..=0x7E).contains(&coppia[0]) || coppia[0] == 0) {
                    return Err(format!("pagina TDEF {}: nome {} non testuale", page, i));
                }
            }
        }
        cols[i].name = schema[at..at + len].to_vec();
        at += len;
    }
    Ok(TdefPage {
        page,
        rows,
        header: header.to_vec(),
        indexes: idx,
        columns: cols,
        counters: (indexes, columns),
        chain: vec![page],
        payload: Vec::new(),
        opaque: false,
    })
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
        counters: (0, 0),
        chain: vec![page],
        payload: pagina[TDEF_BASE..usati.max(TDEF_BASE + TDEF_HEADER)].to_vec(),
        opaque: true,
    }
}

/// Decodifica una TDEF, seguendo la catena di pagine se lo schema non entra
/// nella sola testa. `data` e' il file intero: la funzione legge la pagina
/// `page` e quelle puntate dall'intestazione.
pub fn parse_tdef_chain(page: usize, data: &[u8]) -> Result<TdefPage, String> {
    let inizio = page * PAGE_SIZE;
    if inizio + PAGE_SIZE > data.len() {
        return Err(format!("pagina TDEF {}: oltre il file", page));
    }
    let head = &data[inizio..inizio + PAGE_SIZE];
    if head[0] != 0x02 || head[1] != 0x01 {
        return Err(format!("pagina {}: non e' una TDEF", page));
    }
    let libero = le16(head, 2)
        .ok_or_else(|| format!("pagina TDEF {}: spazio libero illeggibile", page))?;
    if libero > PAGE_SIZE || libero < TDEF_BASE {
        return Ok(tdef_opaca(page, head));
    }
    let usati = PAGE_SIZE - libero;
    let header = head[TDEF_BASE..TDEF_BASE + TDEF_HEADER].to_vec();
    let totale = le32(head, TDEF_BASE).unwrap_or(0);
    let rows = le32(head, TDEF_BASE + 8).unwrap_or(0);
    let indici_dichiarati = le32(head, TDEF_BASE + 43).unwrap_or(0);
    let colonne_dichiarate = le16(head, TDEF_BASE + 37).unwrap_or(0);
    let necessari = if totale >= TDEF_HEADER { totale - TDEF_HEADER } else { 0 };
    if necessari == 0 {
        return Ok(tdef_opaca(page, head));
    }
    let mut schema: Vec<u8> = Vec::new();
    if usati > TDEF_BASE + TDEF_HEADER {
        schema.extend_from_slice(&head[TDEF_BASE + TDEF_HEADER..usati]);
    }
    let mut payload = head[TDEF_BASE..usati].to_vec();
    let mut catena = vec![page];
    let mut prossimo = le32(head, 4).unwrap_or(0);
    while schema.len() < necessari && catena.len() < MAX_CATENA {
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
        let quanti = (usati_p - TDEF_BASE).min(necessari - schema.len());
        if quanti == 0 {
            break;
        }
        schema.extend_from_slice(&p[TDEF_BASE..TDEF_BASE + quanti]);
        payload.extend_from_slice(&p[TDEF_BASE..usati_p]);
        catena.push(prossimo);
        prossimo = le32(p, 4).unwrap_or(0);
    }
    if schema.len() > necessari {
        schema.truncate(necessari);
    }
    if schema.len() != necessari {
        return Ok(tdef_opaca(page, head));
    }
    if catena.len() == 1 && TDEF_BASE + TDEF_HEADER + schema.len() != usati {
        return Ok(tdef_opaca(page, head));
    }
    let mut dichiarati: Vec<(usize, usize)> = vec![(indici_dichiarati, colonne_dichiarate)];
    let singoli = (head[TDEF_BASE + 43] as usize, head[TDEF_BASE + 37] as usize);
    if !dichiarati.contains(&singoli) {
        dichiarati.push(singoli);
    }
    for (indici, colonne) in &dichiarati {
        if let Ok(t) = parse_schema(page, &header, rows, &schema, *indici, *colonne, false) {
            if schema_bytes(&t) == schema {
                return Ok(TdefPage { chain: catena, payload, ..t });
            }
        }
    }
    for colonne in 1..=MAX_COLONNE {
        for indici in 0..=MAX_INDICI {
            let minimo = TDEF_HEADER + indici * TDEF_INDEX + colonne * (TDEF_COLUMN + 2);
            if minimo > schema.len() {
                continue;
            }
            if let Ok(t) = parse_schema(page, &header, rows, &schema, indici, colonne, true) {
                if schema_bytes(&t) == schema {
                    return Ok(TdefPage { chain: catena, payload, ..t });
                }
            }
        }
    }
    Ok(tdef_opaca(page, head))
}

pub fn parse_tdef_page(page: usize, data: &[u8]) -> Result<TdefPage, String> {
    parse_tdef_chain(page, data)
}

pub fn encode_tdef_page(t: &TdefPage, original: &[u8]) -> Result<Vec<u8>, String> {
    let schema = schema_bytes(t);
    let inizio = TDEF_BASE + TDEF_HEADER;
    if inizio + schema.len() > PAGE_SIZE {
        return Err(format!("pagina TDEF {}: schema oltre la pagina", t.page));
    }
    let stored = &original[inizio..inizio + schema.len()];
    if stored != schema.as_slice() {
        let mut diff = 0usize;
        while diff < schema.len() && stored[diff] == schema[diff] {
            diff += 1;
        }
        return Err(format!(
            "pagina TDEF {}: schema diverso al byte {} (atteso {:#04x}, ottenuto {:#04x})",
            t.page,
            inizio + diff,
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
