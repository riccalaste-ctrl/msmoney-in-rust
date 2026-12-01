//! mny_write.rs — scrittura di righe nei database Microsoft Money `.mny` (MSISAM).
//!
//! Il lettore ([`crate::mny`]) decodifica ogni campo; questo modulo fa
//! l'operazione inversa sulle stesse strutture, senza eseguire codice Microsoft.
//!
//! # Pagina di dati (4096 byte)
//!
//! ```text
//! 0   u8   tipo pagina (0x01 = dati)
//! 1   u8   0x01
//! 2   u16  inizio dello spazio libero
//! 4   u32  pagina TDEF della tabella proprietaria
//! 8   u32  0
//! 12  u16  numero di slot (righe, comprese le cancellate)
//! 14  ...  slot: u16, bit 0x8000 = cancellata, 13 bit bassi = offset della riga
//! ```
//!
//! Le righe crescono dal fondo: la prima finisce a 4096, la seconda subito sotto.
//!
//! # Riga
//!
//! ```text
//! u16  numero di colonne
//! ...  area dei dati: i byte delle colonne, una dopo l'altra
//! ...  (n+1) u16 di offset assoluti nella riga, memorizzati in ordine inverso
//! u16  numero di voci della tabella offset (contata a parte: è il numero di
//!      colonne *con dati variabili*, non il numero di colonne della tabella)
//! ...  bitmap delle colonne presenti, (ncol+7)/8 byte
//! ```
//!
//! Il punto che rende la riga non banale: `n` nella tabella offset **non** è il
//! numero di colonne. In `hacct` (104 colonne) la tabella ha 53 voci, perché solo
//! le colonne variabili vi compaiono. Per questo [`RawRow`] conserva lo scheletro
//! (area dati, tabella offset, bitmap) invece di rigenerarlo: riscriverlo dal
//! solo elenco delle colonne produce righe più lunghe del dovuto (505 byte contro
//! 401 sulla riga d'esempio di `hacct`).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{anyhow, Result};

use crate::mny::MnyTable;

const PAGE_SIZE: usize = 4096;
const PAGE_HEADER: usize = 14;

/// Una riga scomposta nelle sue parti, con lo scheletro intatto.
#[derive(Clone, Debug, PartialEq)]
pub struct RawRow {
    /// Numero di colonne dichiarato dalla riga (può superare le voci offset).
    pub ncols: u16,
    /// Area dei dati: i byte delle colonne, consecutivi.
    pub data: Vec<u8>,
    /// Offset assoluti nella riga, in ordine crescente (la riga li memorizza
    /// invertiti). `offsets[0]` è 2: subito dopo il contatore di colonne.
    pub offsets: Vec<u16>,
    /// Bitmap delle colonne presenti, `(ncols+7)/8` byte.
    pub bitmap: Vec<u8>,
}

impl RawRow {
    /// Costruisce una riga da zero a partire dai soli valori delle colonne.
    ///
    /// La tabella offset copre le colonne da 0 fino all'ultima presente:
    /// `offsets[0]` è 2 (subito dopo il contatore) e `offsets[i]` è la fine
    /// della colonna `i - 1`; le colonne assenti non occupano byte.
    /// Costruisce una riga dai valori delle colonne, indicati come
    /// `(slot off_v, ordinale TDEF, byte)`.
    ///
    /// Misurato sulle righe scritte da Money: la tabella offset ha una voce per
    /// ogni slot da 0 a `slot_max` (la prima è l'inizio, 2, e l'ultima voce
    /// chiude lo slot `slot_max - 1`), l'area dati è la concatenazione degli
    /// slot, la bitmap marca gli **ordinali** delle colonne che hanno un valore.
    pub fn nuovo(
        ncols: usize,
        slot_max: usize,
        valori: &[(usize, usize, Vec<u8>)],
    ) -> Option<RawRow> {
        if slot_max == 0 {
            return None;
        }
        let mut data: Vec<u8> = Vec::new();
        let mut offsets: Vec<u16> = vec![2];
        let mut bitmap = vec![0u8; (ncols + 7) / 8];
        // Gli slot vanno da 0 a `slot_max` **compreso**: l'ultimo nome della
        // TDEF sta proprio su `slot_max` e con l'intervallo aperto la sua cella
        // non aveva voce nella tabella offset, quindi il valore si perdeva
        // (era il caso di `hacct.fAdvBelow`, `hsec.dAdvLast`, `hsoq.fUpdated`).
        for slot in 0..=slot_max {
            if let Some((_, ordinale, bytes)) = valori.iter().find(|(s, _, _)| *s == slot) {
                data.extend_from_slice(bytes);
                if let Some(byte) = bitmap.get_mut(ordinale / 8) {
                    *byte |= 1 << (ordinale % 8);
                }
            }
            offsets.push((2 + data.len()) as u16);
        }
        Some(RawRow {
            ncols: ncols as u16,
            data,
            offsets,
            bitmap,
        })
    }

    /// Interpreta i byte di una riga. `None` se la struttura non è coerente.
    pub fn parse(bytes: &[u8]) -> Option<RawRow> {
        if bytes.len() < 6 {
            return None;
        }
        let ncols = u16::from_le_bytes([bytes[0], bytes[1]]);
        let null_len = (ncols as usize + 7) / 8;
        if bytes.len() <= null_len + 2 {
            return None;
        }
        let var_end = bytes.len() - null_len - 2;
        let voci = u16::from_le_bytes([bytes[var_end], bytes[var_end + 1]]) as usize;
        let var_start = var_end.checked_sub((voci + 1) * 2)?;
        if var_start < 2 {
            return None;
        }
        let mut offsets: Vec<u16> = (0..=voci)
            .map(|i| {
                let at = var_start + i * 2;
                u16::from_le_bytes([bytes[at], bytes[at + 1]])
            })
            .collect();
        offsets.reverse();
        Some(RawRow {
            ncols,
            data: bytes[2..var_start].to_vec(),
            offsets,
            bitmap: bytes[var_end + 2..].to_vec(),
        })
    }

    /// I byte della riga, ricomposti.
    pub fn bytes(&self) -> Vec<u8> {
        let voci = self.offsets.len().saturating_sub(1);
        let mut out = Vec::with_capacity(2 + self.data.len() + (voci + 1) * 2 + self.bitmap.len() + 2);
        out.extend_from_slice(&self.ncols.to_le_bytes());
        out.extend_from_slice(&self.data);
        for off in self.offsets.iter().rev() {
            out.extend_from_slice(&off.to_le_bytes());
        }
        out.extend_from_slice(&(voci as u16).to_le_bytes());
        out.extend_from_slice(&self.bitmap);
        out
    }

    /// I byte della colonna `indice` (indice nella tabella offset), se presente.
    pub fn cella(&self, indice: u16) -> Option<&[u8]> {
        let i = indice as usize;
        let s = *self.offsets.get(i)? as usize;
        let e = *self.offsets.get(i + 1)? as usize;
        if e > s && e >= 2 && e <= 2 + self.data.len() {
            Some(&self.data[s - 2..e - 2])
        } else {
            None
        }
    }

    /// Allunga la tabella offset fino allo slot `indice`, aggiungendo colonne
    /// vuote in coda.
    ///
    /// Le righe lette da un file vero hanno tante voci quanti slot usava Money
    /// quando le ha scritte: per riempire un campo che sta più avanti (una
    /// categoria del template ha 14 voci, `fAdvChart` sta allo slot 12) la
    /// tabella va estesa, non troncata.
    pub fn estendi_fino_a(&mut self, indice: u16) {
        while self.offsets.len() <= indice as usize + 1 {
            let fine = *self.offsets.last().unwrap_or(&2);
            self.offsets.push(fine);
        }
    }

    /// Sostituisce il valore di una colonna, aggiornando offset e bitmap.
    ///
    /// È l'operazione che serve al writer: la lunghezza nuova può essere
    /// qualunque, gli offset successivi slittano del delta.
    pub fn imposta(&mut self, indice: u16, valore: Option<&[u8]>, colonna: usize) -> Result<()> {
        let i = indice as usize;
        if i + 1 >= self.offsets.len() {
            return Err(anyhow!(
                "colonna {indice} fuori dalla tabella offset ({} voci)",
                self.offsets.len()
            ));
        }
        let s = self.offsets[i] as usize;
        let e = self.offsets[i + 1] as usize;
        if e < s || e > 2 + self.data.len() || s < 2 {
            return Err(anyhow!("offset della colonna {indice} incoerenti: {s}..{e}"));
        }
        let vecchio = e - s;
        let nuovo = valore.map(|v| v.len()).unwrap_or(0);
        let mut dati = Vec::with_capacity(self.data.len() + nuovo);
        dati.extend_from_slice(&self.data[..s - 2]);
        if let Some(v) = valore {
            dati.extend_from_slice(v);
        }
        dati.extend_from_slice(&self.data[e - 2..]);
        self.data = dati;
        let delta = nuovo as isize - vecchio as isize;
        for off in self.offsets.iter_mut().skip(i + 1) {
            *off = (*off as isize + delta) as u16;
        }
        let bit = colonna / 8;
        if bit < self.bitmap.len() {
            if valore.is_some() {
                self.bitmap[bit] |= 1 << (colonna % 8);
            } else {
                self.bitmap[bit] &= !(1 << (colonna % 8));
            }
        }
        Ok(())
    }
}

/// Una cella che vale zero non porta informazione: MSISAM la omette (la bitmap
/// delle colonne presenti non la marca) e la riga resta più corta senza perdere
/// niente. Misurato: le 11 celle a zero dei nostri conti pesavano 48 byte e
/// nelle righe di Money non ci sono.
fn tutta_zeri(cella: &[u8]) -> bool {
    cella.iter().all(|b| *b == 0)
}

/// La riga **compatta** da trapiantare in uno slot esistente: via i testi
/// facoltativi e le celle a zero, dentro tutto il resto.
///
/// Il dataset completo scrive quasi tutte le 78 voci di `hacct`, compresi testi
/// di anagrafica che pesano 30-120 byte ciascuno: la riga arriva a 1037 byte,
/// mentre quelle di Money ne occupano 395-427, e in una pagina esistente non ne
/// entra nessuna. Tolti i testi (tranne `szFull`) e le celle a zero la riga
/// scende a 327-429 byte, la stessa misura di Money, e i sette conti entrano
/// negli otto slot di pagina 35 di `sample.mny`. Il dataset completo resta
/// quello di `mny_dataset`: questa è solo la forma che si trapianta.
pub fn compatta(tabella: &crate::mny::MnyTable, riga: &[u8]) -> Option<Vec<u8>> {
    compatta_con(tabella, riga, &["szFull"], &["amtOpen"])
}

/// Porta il saldo calcolato (`amtBalance`) nell'apertura (`amtOpen`).
///
/// Serve al trapianto: in `dataset_conto.mny` i movimenti sono quelli del file
/// di Money (i nostri non ci sono), quindi il saldo che Money legge alla fine
/// coincide con l'apertura. Scrivendo lì il saldo del motore il conto mostra il
/// nostro numero invece di 0,00.
///
/// Restituisce `None` quando la tabella non ha i due campi o la riga non si
/// legge: chi chiama tiene la riga com'e'.
pub fn saldo_in_apertura(tabella: &crate::mny::MnyTable, riga: &[u8]) -> Option<Vec<u8>> {
    let mut r = RawRow::parse(riga)?;
    let cerca = |nome: &str| {
        tabella
            .cols
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(nome))
            .map(|i| (i as u16, tabella.cols[i].off_v as u16))
    };
    let (ordinale_apertura, slot_apertura) = cerca("amtOpen")?;
    let (_, slot_saldo) = cerca("amtBalance")?;
    let valore = r.cella(slot_saldo)?.to_vec();
    r.estendi_fino_a(slot_apertura.max(slot_saldo));
    r.imposta(slot_apertura, Some(&valore), ordinale_apertura as usize)
        .ok()?;
    Some(r.bytes())
}

/// La stessa riga compatta, tenendo i testi elencati in `tieni`.
///
/// `hacct` ha bisogno del solo nome, `hsec` anche del simbolo e della piazza
/// (`szSymbol`, `szExchg`): senza il simbolo l'elenco dei titoli di Money
/// mostra il nome ma non il codice.
pub fn compatta_con(
    tabella: &crate::mny::MnyTable,
    riga: &[u8],
    tieni: &[&str],
    zero_utili: &[&str],
) -> Option<Vec<u8>> {
    let mut r = RawRow::parse(riga)?;
    let voci = r.offsets.len().saturating_sub(1);
    for slot in 0..voci {
        // Lo slot fisico **non** è l'ordinale della colonna: più colonne
        // condividono lo stesso slot (`hacct.mComment`, `mContact`, `mVoice`
        // stanno tutti sullo slot 14 con `fFavorite`). Cercando la colonna per
        // ordinale i testi restavano nella riga: le righe compatte venivano
        // 933-1049 byte invece dei 353-391 di Money, e in una pagina esistente
        // non ne entrava nessuna (misurato su `dataset_nostro.mny`).
        let condivise: Vec<&crate::mny::MnyColumn> =
            tabella.cols.iter().filter(|c| c.off_v as usize == slot).collect();
        if condivise.is_empty() {
            continue;
        }
        let ha_nome = condivise
            .iter()
            .any(|c| tieni.iter().any(|t| c.name.eq_ignore_ascii_case(t)));
        let solo_testo = condivise
            .iter()
            .all(|c| c.col_type == 10 || c.col_type == 12);
        if solo_testo && !ha_nome {
            r.imposta(slot as u16, None, slot).ok()?;
            continue;
        }
        // Uno slot numerico non può portare la cella di un testo che lo divide
        // con lui (`hacct.frq` condivide lo slot 54 con `szAls`): una cella di
        // quattro o otto byte è un numero, una più lunga è un testo e resta
        // fuori. Entrambe le misure sono buone: `cFrqInst` è un double di otto
        // byte, `rateAPR` dello stesso tipo quattro.
        let numerico = condivise
            .iter()
            .any(|c| matches!(c.col_type, 1 | 4 | 5 | 7 | 8));
        if numerico {
            if let Some(cella) = r.cella(slot as u16) {
                if !cella.is_empty() && !matches!(cella.len(), 4 | 8) {
                    r.imposta(slot as u16, None, slot).ok()?;
                }
            }
        }
        // Una cella a zero si butta, **tranne** quando il suo zero è un fatto:
        // `hacct.amtOpen` a zero dice «questo conto parte da zero», e senza la
        // cella Money non ha nulla da cui aprire il saldo e l'area Conti scrive
        // «## err ##» (misurato: i tre conti senza apertura).
        // `"*"` tiene **tutte** le celle a zero: le righe tornano lunghe come
        // quelle di Money (43-48 celle invece di 32) e i flag che l'archivio
        // scrive sempre, anche a zero, restano al loro posto.
        let zero_significa = zero_utili.iter().any(|z| *z == "*")
            || condivise
                .iter()
                .any(|c| zero_utili.iter().any(|z| c.name.eq_ignore_ascii_case(z)));
        if !zero_significa && r.cella(slot as u16).is_some_and(tutta_zeri) {
            r.imposta(slot as u16, None, slot).ok()?;
        }
    }
    Some(r.bytes())
}

/// Un archivio `.mny` aperto per la scrittura: i byte del file e lo schema.
pub struct MnyWrite {
    pub data: Vec<u8>,
    pub tables: HashMap<String, MnyTable>,
    data_pages: HashMap<usize, Vec<usize>>,
    /// Tabelle già svuotate dal modo [`MnyWrite::svuota_al_primo_uso`].
    pulite: Option<std::collections::HashSet<String>>,
}

impl MnyWrite {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_bytes(fs::read(path.as_ref())?)
    }

    pub fn from_bytes(data: Vec<u8>) -> Result<Self> {
        let lettore = crate::mny::MnyDatabase::from_bytes(data.clone())?;
        let mut tables = HashMap::new();
        for nome in lettore.list_tables() {
            if let Some(tabella) = lettore.table(&nome) {
                tables.insert(nome, tabella.clone());
            }
        }
        let mut data_pages: HashMap<usize, Vec<usize>> = HashMap::new();
        for pg in 0..data.len() / PAGE_SIZE {
            let p = &data[pg * PAGE_SIZE..(pg + 1) * PAGE_SIZE];
            if p[1] == 0x01 && p[0] == 0x01 {
                let tdef = u32::from_le_bytes([p[4], p[5], p[6], p[7]]) as usize;
                data_pages.entry(tdef).or_default().push(pg);
            }
        }
        for pagine in data_pages.values_mut() {
            pagine.sort_unstable();
        }
        Ok(MnyWrite {
            data,
            tables,
            data_pages,
            pulite: None,
        })
    }

    /// Da qui in poi, la prima volta che si scrive in una tabella le si tolgono
    /// prima le righe che l'archivio di partenza aveva.
    ///
    /// Serve a costruire sopra un archivio in cui Money ha creato tutte le sue
    /// tabelle (comprese quelle delle fatture e il catalogo che le elenca)
    /// senza portarsene dietro i dati. A differenza di uno svuotamento iniziale
    /// di tutte le tabelle, questa non tocca quelle che il builder non scrive
    /// mai — le anagrafiche di riferimento dello scheletro (categorie, valute,
    /// paesi, voci) restano quelle che Money ha scritto, che è il motivo per cui
    /// ci sono.
    pub fn svuota_al_primo_uso(&mut self) {
        self.pulite = Some(std::collections::HashSet::new());
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        fs::write(path.as_ref(), &self.data)?;
        Ok(())
    }

    fn page(&self, n: usize) -> &[u8] {
        &self.data[n * PAGE_SIZE..(n + 1) * PAGE_SIZE]
    }

    fn page_mut(&mut self, n: usize) -> &mut [u8] {
        &mut self.data[n * PAGE_SIZE..(n + 1) * PAGE_SIZE]
    }

    /// Le pagine di dati di una tabella, in ordine di pagina.
    pub fn pages_of(&self, table: &str) -> Vec<usize> {
        self.tables
            .get(table)
            .and_then(|tabella| self.data_pages.get(&tabella.tdef_page))
            .cloned()
            .unwrap_or_default()
    }

    /// Le righe grezze di una tabella, nell'ordine degli slot.
    pub fn row_bytes(&self, table: &str) -> Result<Vec<Vec<u8>>> {
        if !self.tables.contains_key(table) {
            return Err(anyhow!("tabella '{table}' non trovata"));
        }
        let mut righe = Vec::new();
        for pg in self.pages_of(table) {
            let p = self.page(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            // L'estensione di una riga arriva dall'allocazione fisica
            // successiva, **anche se cancellata**: marcare uno slot non libera i
            // suoi byte, e misurando solo gli slot vivi la riga buona risulta
            // lunga quanto le righe cancellate che le stanno sopra (misurato:
            // il nostro titolo a chiave 58 letto come 1872 byte invece di 393).
            let mut tutti: Vec<usize> = (0..n)
                .map(|i| {
                    let s = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                    (s & 0x1FFF) as usize
                })
                .collect();
            tutti.sort_unstable();
            let mut offset: Vec<usize> = (0..n)
                .filter_map(|i| {
                    let s = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                    (s & 0x8000 == 0).then_some((s & 0x1FFF) as usize)
                })
                .collect();
            offset.sort_unstable();
            for i in 0..n {
                let s = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                if s & 0x8000 != 0 {
                    continue;
                }
                // L'ordine restituito e' quello degli **slot**, non quello
                // degli offset: la tabella degli slot non e' ordinata per
                // posizione (pagina 36 di `sample.mny`: `[3673, 3278]`, quindi
                // lo slot 0 sta piu' in basso nel file). Restituendo le righe
                // ordinate per offset si invertiva la corrispondenza slot/riga:
                // riscrivendo una pagina con le sue stesse righe le chiavi
                // risultavano rinominate (9->1, 8->2 ... su pagina 35, 0x0b/0x0a
                // scambiate su pagina 36) e Money chiudeva il file come
                // danneggiato.
                let start = (s & 0x1FFF) as usize;
                let Some(pos) = tutti.iter().position(|o| *o == start) else {
                    continue;
                };
                let end = tutti.get(pos + 1).copied().unwrap_or(PAGE_SIZE);
                if end > start {
                    righe.push(p[start..end].to_vec());
                }
            }
        }
        Ok(righe)
    }

    /// Le chiavi delle righe raggruppate per pagina di dati, nell'ordine del
    /// file. Serve a sapere **dove** vive una riga: Money legge le pagine in
    /// ordine e l'indice punta a `(pagina, slot)`.
    pub fn chiavi_per_pagina(&self, table: &str) -> Result<Vec<(usize, Vec<u32>)>> {
        if !self.tables.contains_key(table) {
            return Err(anyhow!("tabella '{table}' non trovata"));
        }
        let mut out = Vec::new();
        for pg in self.pages_of(table) {
            let p = self.page(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            let mut tutti: Vec<usize> = (0..n)
                .map(|i| {
                    let s = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                    (s & 0x1FFF) as usize
                })
                .collect();
            tutti.sort_unstable();
            let mut chiavi = Vec::new();
            for i in 0..n {
                let s = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                if s & 0x8000 != 0 {
                    continue;
                }
                let start = (s & 0x1FFF) as usize;
                let Some(pos) = tutti.iter().position(|o| *o == start) else {
                    continue;
                };
                let end = tutti.get(pos + 1).copied().unwrap_or(PAGE_SIZE);
                if end > start {
                    chiavi.push(MnyWrite::chiave_riga(&p[start..end]));
                }
            }
            out.push((pg, chiavi));
        }
        Ok(out)
    }

    /// Riscrive le righe di una tabella nelle sue pagine di dati e dice quante
    /// ne sono entrate: le altre vanno messe con [`MnyWrite::append_rows`].
    /// Le pagine di dati di una tabella, nell'ordine in cui stanno nel file.
    fn pagine_dati(&self, table: &str) -> Result<Vec<usize>> {
        let tabella = self
            .tables
            .get(table)
            .ok_or_else(|| anyhow!("tabella '{table}' non trovata"))?
            .clone();
        let pagine = self
            .data_pages
            .get(&tabella.tdef_page)
            .cloned()
            .unwrap_or_default();
        if pagine.is_empty() {
            return Err(anyhow!(
                "la tabella '{table}' non ha pagine di dati: il writer non alloca ancora pagine"
            ));
        }
        Ok(pagine)
    }

    /// Riscrive una pagina dati con le righe date, restituendo quante ne sono
    /// entrate (la pagina si ferma quando lo spazio finisce).
    fn riscrivi_pagina(&mut self, pg: usize, righe: &[Vec<u8>]) -> usize {
        let slot_massimi = (PAGE_SIZE - PAGE_HEADER) / 2;
        let p = self.page_mut(pg);
        // **La pagina non si azzera**: lo spazio libero di una pagina di Money
        // non e' riempimento, e' una struttura sua (misurato su `sample.mny`
        // pagina 36: byte 18-93 con una scala di `u16` decrescenti e byte
        // 480-927 con una catena di marcatori `7f 8f` ogni 28 byte). Azzerandola
        // il file viene rifiutato con «Il file potrebbe essere danneggiato»
        // anche quando le righe riscritte sono identiche a quelle di partenza:
        // bastava riscrivere le due pagine `hacct` con le loro stesse righe
        // perche' Money non lo aprisse piu'. Si sovrascrivono quindi solo le
        // righe, la tabella degli slot e i contatori; il resto resta com'e'.
        let tdef = [p[4], p[5], p[6], p[7]];
        p[0] = 0x01;
        p[1] = 0x01;
        p[4..8].copy_from_slice(&tdef);
        p[8..12].copy_from_slice(&[0, 0, 0, 0]);
        let mut offset = PAGE_SIZE;
        let mut nuovi: Vec<u16> = Vec::new();
        for riga in righe {
            if nuovi.len() >= slot_massimi {
                break;
            }
            if riga.len() + PAGE_HEADER + (nuovi.len() + 1) * 2 > offset {
                break;
            }
            offset -= riga.len();
            p[offset..offset + riga.len()].copy_from_slice(riga);
            nuovi.push(offset as u16);
        }
        let n = nuovi.len();
        for (i, off) in nuovi.iter().enumerate() {
            let at = PAGE_HEADER + i * 2;
            p[at..at + 2].copy_from_slice(&off.to_le_bytes());
        }
        p[12..14].copy_from_slice(&(n as u16).to_le_bytes());
        let libero = offset.saturating_sub(PAGE_HEADER + n * 2);
        p[2..4].copy_from_slice(&(libero as u16).to_le_bytes());
        n
    }

    /// Marca come cancellati gli slot oltre i primi `tieni` della tabella.
    ///
    /// MSISAM non elimina una riga togliendola dalla pagina: mette il bit
    /// `0x8000` sulla voce di slot e lascia intatti offset, spazio libero e
    /// numero di slot. Sia il nostro lettore sia Money saltano quegli slot,
    /// quindi la tabella perde le righe **senza cambiare la forma della
    /// pagina**: è il modo per accorciare un'anagrafica che Money, con le righe
    /// tolte davvero, rifiuterebbe («Internal application error.»).
    ///
    /// Restituisce quante righe sono state cancellate.
    pub fn elimina_slot_dopo(&mut self, table: &str, tieni: usize) -> Result<usize> {
        let pagine = self.pagine_dati(table)?;
        let mut viste = 0usize;
        let mut cancellate = 0usize;
        for pg in pagine {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                if slot & 0x8000 != 0 {
                    continue;
                }
                if viste < tieni {
                    viste += 1;
                    continue;
                }
                p[at..at + 2].copy_from_slice(&(slot | 0x8000).to_le_bytes());
                cancellate += 1;
            }
        }
        // Il conteggio nella TDEF resta quello degli slot allocati: è il valore
        // che Money si aspetta di trovare in una pagina con righe cancellate.
        Ok(cancellate)
    }

    /// Sostituisce, cella per cella e **senza cambiare la lunghezza della
    /// riga**, il valore `da` con `a` nel campo `campo` di `table`.
    ///
    /// È la scrittura più leggera che esiste su una tabella come `htrn`, dove
    /// riscrivere pagine o accorciare righe fa scattare la verifica del file
    /// all'apertura: qui cambiano solo i byte di una cella, gli offset e la
    /// struttura della pagina restano identici. `da` e `a` devono avere la
    /// stessa lunghezza (4 byte per i riferimenti come `hsec`/`hacct`).
    pub fn sostituisci_valore(
        &mut self,
        table: &str,
        campo: &str,
        da: &[u8],
        a: &[u8],
    ) -> Result<usize> {
        if da.len() != a.len() {
            anyhow::bail!("sostituisci_valore: {da:?} e {a:?} hanno lunghezze diverse");
        }
        let colonne = match self.tables.get(table) {
            Some(schema) => schema.cols.len(),
            None => return Ok(0),
        };
        let campo_pos = match self.tables[table]
            .cols
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(campo))
        {
            Some(i) => i as u16,
            None => return Ok(0),
        };
        let mut cambiate = 0usize;
        for pg in self.pagine_dati(table)? {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            let mut alti: Vec<usize> = Vec::new();
            let mut tutti: Vec<usize> = Vec::new();
            for i in 0..n {
                let slot = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                let offset = (slot & 0x1FFF) as usize;
                tutti.push(offset);
                if slot & 0x8000 == 0 {
                    alti.push(offset);
                }
            }
            tutti.sort_unstable();
            alti.sort_unstable();
            let tocchi: Vec<(usize, usize)> = alti
                .iter()
                .map(|inizio| {
                    let posizione = tutti.iter().position(|o| o == inizio).unwrap_or(0);
                    (*inizio, tutti.get(posizione + 1).copied().unwrap_or(PAGE_SIZE))
                })
                .filter(|(inizio, fine)| inizio + 2 < *fine && *fine <= PAGE_SIZE)
                .collect();
            for (inizio, fine) in tocchi {
                if u16::from_le_bytes([p[inizio], p[inizio + 1]]) as usize != colonne {
                    continue;
                }
                if let Some(riga) = RawRow::parse(&p[inizio..fine]) {
                    if riga.cella(campo_pos) == Some(da) {
                        let mut nuova = riga;
                        nuova.imposta(campo_pos, Some(a), colonne)?;
                        let byte = nuova.bytes();
                        // La riga deve restare lunga uguale, altrimenti gli
                        // offset della pagina non tornano più.
                        if byte.len() == fine - inizio {
                            p[inizio..fine].copy_from_slice(&byte);
                            cambiate += 1;
                        }
                    }
                }
            }
        }
        Ok(cambiate)
    }

    /// Ritocca in place le celle di **una** riga della tabella, scelta per chiave.
    ///
    /// `celle` sono coppie (slot fisico, byte nuovi). Una cella può essere
    /// scritta solo se esiste già e resta della stessa lunghezza: gli offset
    /// della pagina non si muovono e la riga resta quella che l'indice conosce.
    /// È la scrittura che serve alle operazioni di borsa: Money ricalcola le
    /// posizioni da `htrn` e `htrn_2` a ogni apertura, e riscrivere le pagine di
    /// quelle tabelle fa scattare la verifica del file («il file è stato chiuso
    /// in modo imprevisto»), mentre il ritocco dentro la riga no.
    /// Restituisce `(celle scritte, celle saltate perché assenti nella riga)`:
    /// una cella assente non si può aggiungere senza allungare la riga.
    pub fn ritocca_riga(
        &mut self,
        table: &str,
        chiave: u32,
        celle: &[(u16, Vec<u8>)],
    ) -> Result<(usize, usize)> {
        let colonne = match self.tables.get(table) {
            Some(tabella) => tabella.cols.len(),
            None => return Ok((0, celle.len())),
        };
        for pg in self.pagine_dati(table)? {
            let mut intervallo: Option<(usize, usize)> = None;
            {
                let p = self.page(pg);
                let n = u16::from_le_bytes([p[12], p[13]]) as usize;
                let mut offset: Vec<usize> = Vec::new();
                let mut ordinati: Vec<usize> = Vec::new();
                for i in 0..n {
                    let s = u16::from_le_bytes([p[PAGE_HEADER + i * 2], p[PAGE_HEADER + i * 2 + 1]]);
                    let inizio = (s & 0x1FFF) as usize;
                    ordinati.push(inizio);
                    if s & 0x8000 == 0 {
                        offset.push(inizio);
                    }
                }
                ordinati.sort_unstable();
                for inizio in offset {
                    let Some(pos) = ordinati.iter().position(|o| *o == inizio) else {
                        continue;
                    };
                    let fine = ordinati.get(pos + 1).copied().unwrap_or(PAGE_SIZE);
                    if fine <= inizio || fine > PAGE_SIZE || inizio + 6 > fine {
                        continue;
                    }
                    if MnyWrite::chiave_riga(&p[inizio..fine]) == chiave
                        && u16::from_le_bytes([p[inizio], p[inizio + 1]]) as usize == colonne
                    {
                        intervallo = Some((inizio, fine));
                        break;
                    }
                }
            }
            let Some((inizio, fine)) = intervallo else {
                continue;
            };
            let mut riga = RawRow::parse(&self.page(pg)[inizio..fine])
                .ok_or_else(|| anyhow!("{table}: riga {chiave} illeggibile"))?;
            let mut scritte = 0usize;
            let mut saltate = 0usize;
            for (slot, byte) in celle {
                if riga.cella(*slot).is_none() {
                    saltate += 1;
                    continue;
                }
                riga.imposta(*slot, Some(byte), colonne)?;
                scritte += 1;
            }
            let nuovo = riga.bytes();
            if nuovo.len() != fine - inizio {
                anyhow::bail!(
                    "{table} {chiave}: la riga passerebbe da {} a {} byte",
                    fine - inizio,
                    nuovo.len()
                );
            }
            self.page_mut(pg)[inizio..fine].copy_from_slice(&nuovo);
            return Ok((scritte, saltate));
        }
        Ok((0, celle.len()))
    }

    /// Marca cancellati gli slot della tabella in cui il campo `campo` ha una
    /// cella (non vuota).
    ///
    /// Serve a togliere dal file le operazioni del template che citano i suoi
    /// titoli: in `htrn` le transazioni di borsa sono quelle con `hsec`
    /// valorizzato. La riga non si riscrive — si alza solo il bit `0x8000`
    /// dello slot, come fa MSISAM quando accorcia un'anagrafica — e il
    /// conteggio della TDEF resta quello degli slot allocati.
    pub fn elimina_righe_con_campo(&mut self, table: &str, campo: &str) -> Result<usize> {
        let colonne = match self.tables.get(table) {
            Some(schema) => schema.cols.len(),
            None => return Ok(0),
        };
        let slot_campo = match self.tables[table]
            .cols
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(campo))
        {
            Some(i) => i as u16,
            None => return Ok(0),
        };
        let con_cella = |grezza: &[u8]| -> bool {
            RawRow::parse(grezza)
                .and_then(|riga| riga.cella(slot_campo).map(|c| !c.is_empty()))
                .unwrap_or(false)
        };
        // Si raccolgono prima le chiavi da togliere: la scansione legge gli
        // offset originali, che la marcatura non cambia, ma così ogni pagina si
        // tocca una volta sola ed è chiaro quante righe si sono cancellate.
        let mut chiavi: Vec<u32> = Vec::new();
        for pg in self.pagine_dati(table)? {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
                            let mut alti: Vec<(usize, usize)> = Vec::new();
                let mut tutti: Vec<usize> = Vec::new();
                for i in 0..n {
                    let at = PAGE_HEADER + i * 2;
                    let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                    let offset = (slot & 0x1FFF) as usize;
                    tutti.push(offset);
                    if slot & 0x8000 == 0 {
                        alti.push((i, offset));
                    }
                }
                tutti.sort_unstable();
                // Gli slot non sono in ordine di offset: l'estensione di una riga
                // arriva dalla riga che comincia dopo, quindi si ordina per offset.
                alti.sort_by_key(|(_, offset)| *offset);
                for (_, inizio) in alti.iter() {
                    let posizione = tutti.iter().position(|o| o == inizio).unwrap_or(0);
                    let fine = tutti
                        .get(posizione + 1)
                        .copied()
                        .unwrap_or(PAGE_SIZE);
                if *inizio >= fine || fine > p.len() {
                    continue;
                }
                let grezza = &p[*inizio..fine];
                if grezza.len() >= 2
                    && u16::from_le_bytes([grezza[0], grezza[1]]) as usize == colonne
                    && con_cella(grezza)
                {
                    chiavi.push(MnyWrite::chiave_riga(grezza));
                }
            }
        }
        let cancellate = chiavi.len();
        for pg in self.pagine_dati(table)? {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                if slot & 0x8000 != 0 {
                    continue;
                }
                let inizio = (slot & 0x1FFF) as usize;
                if inizio + 4 <= p.len() && chiavi.contains(&MnyWrite::chiave_riga(&p[inizio..])) {
                    p[at..at + 2].copy_from_slice(&(slot | 0x8000).to_le_bytes());
                }
            }
        }
        Ok(cancellate)
    }

    /// Marca cancellati gli slot della tabella in cui il campo `campo` vale uno
    /// dei `valori` dati (interi a 4 byte, il tipo dei riferimenti come
    /// `hacct`).
    ///
    /// A differenza di [`MnyWrite::elimina_righe_con_campo`], che toglie tutte
    /// le righe con la cella piena, questa lascia stare le righe che citano
    /// altri conti: e' il modo per togliere dai nostri conti i movimenti che il
    /// template ci ha lasciato sopra senza toccare quelli dei conti sani.
    /// La riga non si riscrive: si alza il bit `0x8000` dello slot, come fa
    /// MSISAM quando accorcia un'anagrafica, quindi gli offset, lo spazio
    /// libero e il conteggio della TDEF restano quelli di partenza.
    pub fn elimina_righe_con_valori(
        &mut self,
        table: &str,
        campo: &str,
        valori: &[u32],
    ) -> Result<usize> {
        let colonne = match self.tables.get(table) {
            Some(schema) => schema.cols.len(),
            None => return Ok(0),
        };
        let slot_campo = match self.tables[table]
            .cols
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(campo))
        {
            Some(i) => i as u16,
            None => return Ok(0),
        };
        let da_togliere = |grezza: &[u8]| -> bool {
            let Some(riga) = RawRow::parse(grezza) else {
                return false;
            };
            let Some(cella) = riga.cella(slot_campo) else {
                return false;
            };
            if cella.len() < 4 {
                return false;
            }
            let v = u32::from_le_bytes([cella[0], cella[1], cella[2], cella[3]]);
            valori.contains(&v)
        };
        // Come per `elimina_righe_con_campo`: prima si raccolgono le chiavi, poi
        // si marca, così ogni pagina si tocca una volta sola.
        let mut chiavi: Vec<u32> = Vec::new();
        for pg in self.pagine_dati(table)? {
            let p = self.page(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            let mut tutti: Vec<usize> = Vec::new();
            let mut alti: Vec<usize> = Vec::new();
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                let offset = (slot & 0x1FFF) as usize;
                tutti.push(offset);
                if slot & 0x8000 == 0 {
                    alti.push(offset);
                }
            }
            tutti.sort_unstable();
            alti.sort_unstable();
            for inizio in alti {
                let posizione = tutti.iter().position(|o| *o == inizio).unwrap_or(0);
                let fine = tutti.get(posizione + 1).copied().unwrap_or(PAGE_SIZE);
                if inizio >= fine || fine > p.len() {
                    continue;
                }
                let grezza = &p[inizio..fine];
                if grezza.len() >= 2
                    && u16::from_le_bytes([grezza[0], grezza[1]]) as usize == colonne
                    && da_togliere(grezza)
                {
                    chiavi.push(MnyWrite::chiave_riga(grezza));
                }
            }
        }
        let cancellate = chiavi.len();
        for pg in self.pagine_dati(table)? {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                if slot & 0x8000 != 0 {
                    continue;
                }
                let inizio = (slot & 0x1FFF) as usize;
                if inizio + 4 <= p.len() && chiavi.contains(&MnyWrite::chiave_riga(&p[inizio..])) {
                    p[at..at + 2].copy_from_slice(&(slot | 0x8000).to_le_bytes());
                }
            }
        }
        Ok(cancellate)
    }

    /// Marca cancellati gli slot della tabella in cui il campo `campo` **non**
    /// vale nessuno dei `valori` dati.
    ///
    /// Serve alle giacenze del template: `hsoq` e `hlot` citano i titoli 1..57
    /// di `sample.mny`, che il trapianto sostituisce con i nostri 58..62. Le
    /// righe rimaste citano un titolo che nel file non esiste piu' e l'area
    /// Conti, che somma il valore dei titoli di ogni conto, va in «## err ##»
    /// sui conti che le portavano.
    pub fn elimina_righe_tranne_valori(
        &mut self,
        table: &str,
        campo: &str,
        valori: &[u32],
    ) -> Result<usize> {
        let colonne = match self.tables.get(table) {
            Some(schema) => schema.cols.len(),
            None => return Ok(0),
        };
        let slot_campo = match self.tables[table]
            .cols
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(campo))
        {
            Some(i) => i as u16,
            None => return Ok(0),
        };
        let da_togliere = |grezza: &[u8]| -> bool {
            let Some(riga) = RawRow::parse(grezza) else {
                return false;
            };
            let Some(cella) = riga.cella(slot_campo) else {
                return false;
            };
            if cella.len() < 4 {
                return false;
            }
            let v = u32::from_le_bytes([cella[0], cella[1], cella[2], cella[3]]);
            !valori.contains(&v)
        };
        let mut chiavi: Vec<u32> = Vec::new();
        for pg in self.pagine_dati(table)? {
            let p = self.page(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            let mut tutti: Vec<usize> = Vec::new();
            let mut alti: Vec<usize> = Vec::new();
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                let offset = (slot & 0x1FFF) as usize;
                tutti.push(offset);
                if slot & 0x8000 == 0 {
                    alti.push(offset);
                }
            }
            tutti.sort_unstable();
            alti.sort_unstable();
            for inizio in alti {
                let posizione = tutti.iter().position(|o| *o == inizio).unwrap_or(0);
                let fine = tutti.get(posizione + 1).copied().unwrap_or(PAGE_SIZE);
                if inizio >= fine || fine > p.len() {
                    continue;
                }
                let grezza = &p[inizio..fine];
                if grezza.len() >= 2
                    && u16::from_le_bytes([grezza[0], grezza[1]]) as usize == colonne
                    && da_togliere(grezza)
                {
                    chiavi.push(MnyWrite::chiave_riga(grezza));
                }
            }
        }
        let cancellate = chiavi.len();
        for pg in self.pagine_dati(table)? {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                if slot & 0x8000 != 0 {
                    continue;
                }
                let inizio = (slot & 0x1FFF) as usize;
                if inizio + 4 <= p.len() && chiavi.contains(&MnyWrite::chiave_riga(&p[inizio..])) {
                    p[at..at + 2].copy_from_slice(&(slot | 0x8000).to_le_bytes());
                }
            }
        }
        Ok(cancellate)
    }

    /// Svuota una tabella marcando cancellati i suoi slot.
    ///
    /// È il modo con cui MSISAM accorcia un'anagrafica: la pagina non si
    /// riscrive, si marca il bit `0x8000` sugli slot che non servono più. Le
    /// righe nuove si aggiungono poi con [`MnyWrite::append_rows`]. Serve
    /// all'innesto: riscrivere le pagine di un archivio scritto da Money ne
    /// lascia fuori posto i contatori e Money arriva a dire «Il file potrebbe
    /// essere danneggiato».
    pub fn svuota_marcando(&mut self, table: &str) -> Result<usize> {
        if self.pages_of(table).is_empty() {
            return Ok(0);
        }
        self.elimina_slot_dopo(table, 0)
    }

    /// Sostituisce le righe di `table` con quelle che ha `donatore`.
    ///
    /// La tabella deve esistere già in questo archivio: si riempiono le sue
    /// pagine di dati e, se le righe non ci stanno, se ne aggiungono di nuove in
    /// fondo. È il modo con cui il dataset prende la struttura da un archivio di
    /// Money e i dati dai nostri.
    pub fn sostituisci_righe_da(&mut self, donatore: &MnyWrite, table: &str) -> Result<usize> {
        if !self.tables.contains_key(table) {
            return Ok(0);
        }
        let righe = donatore.row_bytes(table)?;
        let quante = righe.len();
        if self.pages_of(table).is_empty() {
            self.append_rows(table, &righe)?;
            return Ok(quante);
        }
        let in_pagina = self.write_rows(table, &righe)?;
        if in_pagina < quante {
            self.append_rows(table, &righe[in_pagina..])?;
        }
        Ok(quante)
    }

    pub fn write_rows(&mut self, table: &str, righe: &[Vec<u8>]) -> Result<usize> {
        // Questa è la forma che il builder usa da sempre e che lascia il file
        // apribile da Money. La variante «marca cancellato + accoda» è provata
        // in `tools/fattura_stato.py` e `mny_viste_prova --marca`: sul trapianto
        // di una sola tabella funziona, ma applicata a tutte le tabelle fa
        // comparire all'apertura «Il file non è stato chiuso prima di uscire
        // dal programma» e, dopo la verifica, «Per avviare il programma è
        // necessario disporre di un file di Money valido» (misurato). Resta
        // quindi disponibile come strumento di diagnosi, non come scrittura
        // predefinita finché non si capisce quale pagina di servizio la
        // marcatura rende incoerente.
        let pagine = self.pagine_dati(table)?;
        let mut cursore = 0usize;
        for pg in pagine {
            cursore += self.riscrivi_pagina(pg, &righe[cursore..]);
        }
        self.aggiorna_conteggio(table, cursore)?;
        Ok(cursore)
    }

    /// La chiave di una riga: il `u16` in testa e' il numero di colonne, il
    /// `u32` a offset 2 e' l'identificatore che l'indice usa come chiave.
    ///
    /// Misurato su `hacct` di `sample.mny`: la riga «Registro fatture» di pagina
    /// 36 porta `10`, la nostra riga porta `3`. Con la chiave sbagliata Money
    /// non mostra il conto (l'indice punta a quella locazione ma la chiave non
    /// torna); con la chiave allineata il nome del nostro conto compare nella
    /// pagina iniziale.
    pub fn chiave_riga(riga: &[u8]) -> u32 {
        if riga.len() < 6 {
            return 0;
        }
        u32::from_le_bytes([riga[2], riga[3], riga[4], riga[5]])
    }

    /// Scrive `chiave` nella testata della riga (offset 2..6), lasciando intatti
    /// numero di colonne e resto della riga.
    pub fn imposta_chiave(riga: &mut [u8], chiave: u32) {
        if riga.len() >= 6 {
            riga[2..6].copy_from_slice(&chiave.to_le_bytes());
        }
    }

    /// Sostituisce le righe della tabella **mantenendo il numero di slot di ogni
    /// pagina**, cioe' la forma che l'indice gia' conosce.
    ///
    /// `righe` sono le righe nuove; quelle che non entrano nella pagina (perche'
    /// piu' lunghe delle originali) restano fuori e la pagina viene impacchettata
    /// con quelle che entrano. Il conteggio nella TDEF non si tocca: le voci di
    /// indice puntano a `(pagina, slot)` e restano valide finche' lo slot esiste.
    /// Restituisce quante righe sono state scritte.
    pub fn riscrivi_slot(&mut self, table: &str, righe: &[Vec<u8>]) -> Result<usize> {
        Ok(self.riscrivi_slot_impl(table, righe, false)?.0)
    }

    /// Come [`MnyWrite::riscrivi_slot`], ma ogni riga prende lo slot che ha **la
    /// sua chiave** e gli altri restano quelli di Money.
    ///
    /// Serve alle foglie ordinate per chiave: `htrn` è una di queste e Money va
    /// in verifica del file se le chiavi non crescono (`Internal application
    /// error.` al salvataggio). Le nostre operazioni hanno id alti (768-776) e
    /// mettendole nei primi nove slot la tabella usciva fuori ordine; con lo slot
    /// della propria chiave l'ordine resta quello di Money e l'indice continua a
    /// puntare alle righe giuste.
    pub fn riscrivi_slot_chiavi(&mut self, table: &str, righe: &[Vec<u8>]) -> Result<usize> {
        Ok(self.riscrivi_slot_impl(table, righe, true)?.0)
    }

    /// Come [`MnyWrite::riscrivi_slot_chiavi`], e in più marca cancellati gli
    /// slot che restano a Money.
    ///
    /// La differenza con [`MnyWrite::elimina_slot_dopo`] è che qui si tengono le
    /// righe **appena scritte**, non le prime N della pagina: con `--chiavi` le
    /// nostre righe finiscono negli slot 58..62 e le prime cinque della pagina
    /// restano quelle del template, che verrebbero conservate al posto delle
    /// nostre (misurato: i titoli sparivano dal Portafoglio).
    pub fn riscrivi_slot_cancellando(
        &mut self,
        table: &str,
        righe: &[Vec<u8>],
        per_chiave: bool,
    ) -> Result<usize> {
        let (scritte, chiavi) = self.riscrivi_slot_impl(table, righe, per_chiave)?;
        self.elimina_slot_tranne(table, &chiavi)?;
        Ok(scritte)
    }

    /// Marca cancellati gli slot vivi la cui chiave non è in `tenere`.
    pub fn elimina_slot_tranne(&mut self, table: &str, tenere: &[u32]) -> Result<usize> {
        let mut cancellate = 0usize;
        for pg in self.pagine_dati(table)? {
            let p = self.page_mut(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                if slot & 0x8000 != 0 {
                    continue;
                }
                let inizio = (slot & 0x1FFF) as usize;
                if inizio + 6 > p.len() {
                    continue;
                }
                if !tenere.contains(&MnyWrite::chiave_riga(&p[inizio..])) {
                    p[at..at + 2].copy_from_slice(&(slot | 0x8000).to_le_bytes());
                    cancellate += 1;
                }
            }
        }
        Ok(cancellate)
    }

    fn riscrivi_slot_impl(
        &mut self,
        table: &str,
        righe: &[Vec<u8>],
        per_chiave: bool,
    ) -> Result<(usize, Vec<u32>)> {
        // Il numero di colonne dichiarato dallo schema: una riga che ne ha un
        // altro numero **non è un dato della tabella**. In `sample.mny` lo slot
        // 0 di pagina 35 è la riga di testata dell'indice `ACCT` (257 colonne,
        // chiave 983383) e lo slot 1 di pagina 36 è la coda della pagina (207
        // byte, 16710 colonne). Sovrascrivendoli con i nostri conti l'indice
        // perdeva la testata e Money chiudeva il file come danneggiato: le
        // righe si sostituiscono **solo negli slot che contengono un dato**.
        let colonne = self
            .tables
            .get(table)
            .map(|t| t.cols.len())
            .ok_or_else(|| anyhow!("tabella '{table}' non trovata"))?;
        // Anche le righe in ingresso vanno filtrate: `row_bytes` restituisce
        // tutto ciò che sta negli slot, compresa la testata della tabella (257
        // colonne in `hacct`). Senza filtro la testata scivolava nel primo slot
        // di dato e la riscrittura di una pagina con le sue stesse righe non era
        // più identica all'originale (misurato: primo byte diverso a 144152).
        let nostre: Vec<Vec<u8>> = righe
            .iter()
            .filter(|r| {
                r.len() >= 2 && u16::from_le_bytes([r[0], r[1]]) as usize == colonne
            })
            .cloned()
            .collect();
        let righe = &nostre;
        let pagine = self.pagine_dati(table)?;
        let mut cursore = 0usize;
        let mut scritte = 0usize;
        let mut chiavi: Vec<u32> = Vec::new();
        for pg in pagine {
            if cursore >= righe.len() {
                break;
            }
            let n = {
                let p = self.page(pg);
                u16::from_le_bytes([p[12], p[13]]) as usize
            };
            if n == 0 {
                continue;
            }
            // Le righe originali della pagina, in **ordine di slot**: la
            // tabella degli slot non è ordinata per posizione, perché lo slot 0
            // sta all'offset più alto (pagina 36 di `sample.mny`: `[3678, 3278]`).
            // Seguendo gli offset crescente le righe si scambiavano di posto e la
            // chiave dello slot non corrispondeva più al contenuto (misurato: 10
            // byte diversi fra il file riscritto e quello di partenza).
            let originali: Vec<Vec<u8>> = {
                let p = self.page(pg);
                let mut inizio: Vec<usize> = Vec::new();
                // Tutte le allocazioni, cancellate comprese: l'estensione di una
                // riga finisce dove comincia la successiva, anche se questa è
                // marcata cancellata (i suoi byte restano nella pagina).
                let mut ordinati: Vec<usize> = Vec::new();
                for i in 0..n {
                    let at = PAGE_HEADER + i * 2;
                    let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                    let offset = (slot & 0x1FFF) as usize;
                    ordinati.push(offset);
                    if slot & 0x8000 == 0 {
                        // L'offset sta nei 13 bit bassi: i bit 0x4000 e 0x2000
                        // sono altri flag di MSISAM (pagina 294 di `sample.mny`
                        // ha uno slot `0xcaa4` = cancellato, 0x4000 e 0x2000,
                        // offset 0x0AA4). Leggendo la voce intera l'offset
                        // diventava 16736 e la riscrittura andava in panico.
                        inizio.push(offset);
                    }
                }
                ordinati.sort_unstable();
                let lunghezza = |s: usize| -> usize {
                    match ordinati.iter().position(|o| *o == s) {
                        Some(k) => ordinati.get(k + 1).copied().unwrap_or(PAGE_SIZE) - s,
                        None => 0,
                    }
                };
                inizio
                    .into_iter()
                    .map(|s| p[s..s + lunghezza(s)].to_vec())
                    .collect()
            };
            if originali.is_empty() {
                continue;
            }
            // Cambia slot per slot: dove c'è un dato nostro prende il posto di
            // quello di Money con **la sua chiave** (l'indice è indicizzato su
            // quella), gli altri restano come sono. La capienza si conta slot per
            // slot: una riga che non entra lascia il suo slot a quella di Money,
            // invece di far sparire righe dalla pagina.
            let mut finale: Vec<Vec<u8>> = Vec::with_capacity(originali.len());
            let mut capienza = PAGE_SIZE - PAGE_HEADER - 2 * originali.len();
            for originale in &originali {
                let ncols = if originale.len() >= 2 {
                    u16::from_le_bytes([originale[0], originale[1]]) as usize
                } else {
                    0
                };
                if ncols == colonne {
                    let scelta = if per_chiave {
                        let chiave = MnyWrite::chiave_riga(originale);
                        righe.iter().find(|r| MnyWrite::chiave_riga(r) == chiave)
                                                    .cloned()
                    } else if cursore < righe.len() {
                        Some(righe[cursore].clone())
                    } else {
                        None
                    };
                    if let Some(mut nuova) = scelta {
                        let chiave = MnyWrite::chiave_riga(originale);
                        MnyWrite::imposta_chiave(&mut nuova, chiave);
                        if nuova.len() <= capienza {
                            capienza -= nuova.len();
                            finale.push(nuova);
                            if !per_chiave {
                                cursore += 1;
                            }
                            scritte += 1;
                            chiavi.push(chiave);
                            continue;
                        }
                    }
                }
                if originale.len() <= capienza {
                    capienza -= originale.len();
                }
                finale.push(originale.clone());
            }
            self.riscrivi_pagina(pg, &finale);
            if cursore >= righe.len() {
                break;
            }
        }
        Ok((scritte, chiavi))
    }

    /// Byte liberi che restano nelle pagine di dati gia' presenti di `table`.
    ///
    /// Serve a sapere in anticipo se le righe nostre stanno dentro la forma che
    /// il file ha gia': le pagine nuove in fondo al file non sono visibili a
    /// Money (misurato: 7 conti accodati in pagine nuove, l'area Conti resta
    /// «Selezionare un conto», mentre lo stesso nome cambio'*dentro* una pagina
    /// esistente compare), quindi la capienza e' il vincolo vero.
    pub fn posto_libero(&self, table: &str) -> Result<(usize, usize)> {
        let pagine = self.pagine_dati(table)?;
        let mut byte = 0usize;
        let mut slot = 0usize;
        for pg in pagine {
            let p = self.page(pg);
            let n = u16::from_le_bytes([p[12], p[13]]) as usize;
            let libero = u16::from_le_bytes([p[2], p[3]]) as usize;
            byte += libero;
            slot += n;
        }
        Ok((byte, slot))
    }

    /// Scrive `righe` **solo** nello spazio libero delle pagine che la tabella ha
    /// gia', senza aggiungere pagine.
    ///
    /// Le righe si impacchettano come in [`MnyWrite::append_rows`]: offset che
    /// scendono dal fondo della pagina, tabella degli slot subito dopo la
    /// testata di 14 byte, spazio libero ricalcolato. Una riga entra se c'e'
    /// posto sia per i suoi byte sia per la sua voce di slot (2 byte).
    /// Restituisce quante righe sono entrate; quelle che restano non sono state
    /// scritte e vanno accodate o scartate da chi chiama.
    pub fn append_in_spazio(&mut self, table: &str, righe: &[Vec<u8>]) -> Result<usize> {
        let pagine = self.pagine_dati(table)?;
        let mut scritte = 0usize;
        for pg in pagine {
            if scritte >= righe.len() {
                break;
            }
            let p = self.page_mut(pg);
            let mut n = u16::from_le_bytes([p[12], p[13]]) as usize;
            let mut primo = PAGE_SIZE;
            for i in 0..n {
                let at = PAGE_HEADER + i * 2;
                let slot = u16::from_le_bytes([p[at], p[at + 1]]);
                if slot & 0x8000 == 0 && (slot as usize) < primo {
                    primo = slot as usize;
                }
            }
            let mut libero = primo.saturating_sub(PAGE_HEADER + n * 2);
            while scritte < righe.len() {
                let riga = &righe[scritte];
                if riga.len() + 2 > libero {
                    break;
                }
                let offset = primo - riga.len();
                p[offset..offset + riga.len()].copy_from_slice(riga);
                let at = PAGE_HEADER + n * 2;
                p[at..at + 2].copy_from_slice(&(offset as u16).to_le_bytes());
                n += 1;
                primo = offset;
                libero = primo.saturating_sub(PAGE_HEADER + n * 2);
                scritte += 1;
            }
            p[12..14].copy_from_slice(&(n as u16).to_le_bytes());
            p[2..4].copy_from_slice(&(libero as u16).to_le_bytes());
        }
        if scritte > 0 {
            let precedenti = self.tdef_rows(table).unwrap_or(0);
            self.aggiorna_conteggio(table, precedenti + scritte)?;
        }
        Ok(scritte)
    }

    /// Aggiunge in fondo al file le pagine che servono per `righe` e le riempie.
    ///
    /// Una pagina nuova nasce come pagina di dati della tabella: `01 01`, il
    /// puntatore di spazio libero a `p[2..4]`, la pagina TDEF a `p[4..8]`, il
    /// contatore slot a `p[12..14]`. Non tocca le pagine esistenti.
    pub fn append_rows(&mut self, table: &str, righe: &[Vec<u8>]) -> Result<usize> {
        if self.pulite.is_some() {
            let gia = self
                .pulite
                .as_ref()
                .map(|p| p.contains(table))
                .unwrap_or(true);
            if !gia {
                if !self.pages_of(table).is_empty() {
                    self.write_rows(table, &[])?;
                }
                if let Some(p) = self.pulite.as_mut() {
                    p.insert(table.to_string());
                }
            }
        }
        let tabella = self
            .tables
            .get(table)
            .ok_or_else(|| anyhow!("tabella '{table}' non trovata"))?
            .clone();
        let mut scritte = 0usize;
        let mut pagine_nuove = 0usize;
        while scritte < righe.len() {
            let mut pagina = vec![0u8; PAGE_SIZE];
            pagina[0] = 0x01;
            pagina[1] = 0x01;
            pagina[4..8].copy_from_slice(&(tabella.tdef_page as u32).to_le_bytes());
            let indice = self.data.len() / PAGE_SIZE;
            self.data.extend_from_slice(&pagina);
            pagine_nuove += 1;

            let p = self.page_mut(indice);
            let mut offset = PAGE_SIZE;
            let mut slot: Vec<u16> = Vec::new();
            while scritte < righe.len() {
                let riga = &righe[scritte];
                if riga.len() + PAGE_HEADER + (slot.len() + 1) * 2 > offset {
                    break;
                }
                offset -= riga.len();
                p[offset..offset + riga.len()].copy_from_slice(riga);
                slot.push(offset as u16);
                scritte += 1;
            }
            let n = slot.len();
            for (i, off) in slot.iter().enumerate() {
                let at = PAGE_HEADER + i * 2;
                p[at..at + 2].copy_from_slice(&off.to_le_bytes());
            }
            p[12..14].copy_from_slice(&(n as u16).to_le_bytes());
            let libero = offset.saturating_sub(PAGE_HEADER + n * 2);
            p[2..4].copy_from_slice(&(libero as u16).to_le_bytes());
            self.data_pages
                .entry(tabella.tdef_page)
                .or_default()
                .push(indice);
        }
        let precedenti = self.tdef_rows(table).unwrap_or(0);
        self.aggiorna_conteggio(table, precedenti + righe.len())?;
        Ok(pagine_nuove)
    }

    /// Aggiunge una tabella che il file di partenza non ha, copiandone la
    /// definizione (la pagina TDEF e le sue continuazioni) da un altro
    /// archivio di Money.
    ///
    /// Serve per le tabelle `hUKInv*` delle fatture: il nostro archivio di
    /// partenza non le porta, ma un archivio di Money sì. La definizione è
    /// quella del formato, non un'invenzione: si copiano i byte della TDEF e si
    /// rimappano i soli puntatori alle pagine di continuazione. La tabella nasce
    /// vuota (conteggio righe a zero) e le righe si aggiungono poi con
    /// [`MnyWrite::append_rows`].
    pub fn aggiungi_tabella_da(&mut self, sorgente: &MnyWrite, table: &str) -> Result<bool> {
        if self.tables.contains_key(table) {
            return Ok(false);
        }
        let tabella = sorgente
            .tables
            .get(table)
            .ok_or_else(|| anyhow!("tabella '{table}' assente nell'archivio di riferimento"))?
            .clone();
        // La catena delle pagine TDEF: la testa e le continuazioni con i nomi
        // delle colonne oltre i 4096 byte.
        let mut catena = vec![tabella.tdef_page];
        let mut cont = u32::from_le_bytes(
            sorgente.page(tabella.tdef_page)[4..8]
                .try_into()
                .unwrap_or([0; 4]),
        ) as usize;
        let mut giri = 0;
        while cont != 0 && cont < sorgente.data.len() / PAGE_SIZE && giri < 64 {
            catena.push(cont);
            let p = sorgente.page(cont);
            cont = u32::from_le_bytes([p[4], p[5], p[6], p[7]]) as usize;
            giri += 1;
        }
        let mut nuove = Vec::with_capacity(catena.len());
        for pg in &catena {
            let indice = self.data.len() / PAGE_SIZE;
            let pagina = sorgente.page(*pg).to_vec();
            self.data.extend_from_slice(&pagina);
            nuove.push(indice);
        }
        for (i, indice) in nuove.iter().enumerate() {
            let link = nuove.get(i + 1).copied().unwrap_or(0) as u32;
            self.page_mut(*indice)[4..8].copy_from_slice(&link.to_le_bytes());
        }
        // La testa dice quante righe ha la tabella: la nuova ne ha zero.
        self.page_mut(nuove[0])[16..20].copy_from_slice(&0u32.to_le_bytes());
        let mut meta = tabella;
        meta.tdef_page = nuove[0];
        meta.num_rows = 0;
        self.tables.insert(table.to_string(), meta);
        self.data_pages.insert(nuove[0], Vec::new());
        Ok(true)
    }

    fn aggiorna_conteggio(&mut self, table: &str, righe: usize) -> Result<()> {
        let Some(tabella) = self.tables.get(table).cloned() else {
            return Ok(());
        };
        let p = self.page_mut(tabella.tdef_page);
        p[16..20].copy_from_slice(&(righe as u32).to_le_bytes());
        Ok(())
    }

    /// Il numero di righe dichiarato oggi nella TDEF.
    pub fn tdef_rows(&self, table: &str) -> Option<usize> {
        let tabella = self.tables.get(table)?;
        let p = self.page(tabella.tdef_page);
        Some(u32::from_le_bytes([p[16], p[17], p[18], p[19]]) as usize)
    }
}

/// Codifica un testo come lo memorizza Money: UTF-16LE senza terminatore.
pub fn testo(valore: &str) -> Vec<u8> {
    let mut byte = Vec::with_capacity(valore.len() * 2);
    for unita in valore.encode_utf16() {
        byte.extend_from_slice(&unita.to_le_bytes());
    }
    byte
}

/// Legge un testo da una cella grezza.
pub fn leggi_testo(byte: &[u8]) -> String {
    let unita: Vec<u16> = byte
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|u| *u != 0)
        .collect();
    String::from_utf16_lossy(&unita)
}

/// Valuta Jet: intero in diecimillesimi.
pub fn denaro(cents: i64) -> Vec<u8> {
    let scalato = cents as i128 * 100;
    (scalato as i64).to_le_bytes().to_vec()
}

/// Data OLE (giorni dalla base 1899-12-30) come double.
pub fn data_ole(giorni: f64) -> Vec<u8> {
    giorni.to_le_bytes().to_vec()
}

/// Reale a doppia precisione: il tipo 7 del TDEF è `Double` (8 byte, f64), non
/// `Float` (tipo 6, 4 byte). Scriverlo a 4 byte lo fa leggere come nullo: era
/// il motivo per cui il tasso del prestito arrivava a zero.
pub fn reale(valore: f64) -> Vec<u8> {
    valore.to_le_bytes().to_vec()
}

/// Intero a 32 bit (`-1` è il "nullo" di Jet).
pub fn intero(valore: i32) -> Vec<u8> {
    valore.to_le_bytes().to_vec()
}

/// Il valore di una cella grezza in forma **canonica**, la stessa che il
/// generatore registra accanto a ogni campo scritto.
///
/// Serve al confronto di valore: `verifica_campi` prende il valore atteso da
/// `campi_attesi.json` (che viene dal dato, non dai byte) e lo paragona a quello
/// che questa funzione ricava rileggendo la cella dal `.mny`. Le forme sono:
///
/// | prefisso | significato | esempio |
/// |---|---|---|
/// | `i` | intero (flag e byte compresi) | `i1` |
/// | `m` | soldi in centesimi | `m-125050` |
/// | `f` | reale a sei decimali | `f0.052500` |
/// | `d` | data ISO | `d2025-03-14` |
/// | `t` | testo | `tConto corrente` |
/// | `b` | byte binari in esadecimale | `b01000000` |
///
/// `None` quando la cella non ha la larghezza che il tipo dichiara: è un
/// disallineamento del writer, non un valore da confrontare.
pub fn canonico(tipo: u8, byte: &[u8]) -> Option<String> {
    match tipo {
        // Byte, Boolean, Int, Long: il flag a un byte e l'intero a quattro.
        1 | 2 => match byte.len() {
            1 => Some(format!("i{}", byte[0] as i8)),
            2 => Some(format!("i{}", i16::from_le_bytes([byte[0], byte[1]]))),
            4 => Some(format!(
                "i{}",
                i32::from_le_bytes([byte[0], byte[1], byte[2], byte[3]])
            )),
            _ => None,
        },
        3 | 4 => {
            if byte.len() == 4 {
                Some(format!(
                    "i{}",
                    i32::from_le_bytes([byte[0], byte[1], byte[2], byte[3]])
                ))
            } else {
                None
            }
        }
        // Valuta Jet: intero in diecimillesimi di unità, quindi centesimi =
        // valore grezzo / 100.
        5 => {
            if byte.len() == 8 {
                let grezzo = i64::from_le_bytes([
                    byte[0], byte[1], byte[2], byte[3], byte[4], byte[5], byte[6], byte[7],
                ]);
                Some(format!("m{}", grezzo / 100))
            } else {
                None
            }
        }
        // Float a 4 byte: si legge come f32 e si stampa con la stessa
        // precisione dell'atteso, altrimenti 0,1 non tornerebbe mai uguale.
        6 => {
            if byte.len() == 4 {
                let v = f32::from_le_bytes([byte[0], byte[1], byte[2], byte[3]]);
                Some(format!("f{:.6}", v as f64))
            } else {
                None
            }
        }
        7 => {
            if byte.len() == 8 {
                let v = f64::from_le_bytes([
                    byte[0], byte[1], byte[2], byte[3], byte[4], byte[5], byte[6], byte[7],
                ]);
                Some(format!("f{v:.6}"))
            } else {
                None
            }
        }
        // Data OLE: giorni (con frazione) dalla base 1899-12-30.
        8 => {
            if byte.len() == 8 {
                let giorni = f64::from_le_bytes([
                    byte[0], byte[1], byte[2], byte[3], byte[4], byte[5], byte[6], byte[7],
                ]);
                let base = chrono::NaiveDate::from_ymd_opt(1899, 12, 30)?;
                let data = base + chrono::Duration::days(giorni.round() as i64);
                Some(format!("d{}", data.format("%Y-%m-%d")))
            } else {
                None
            }
        }
        9 | 11 => Some(format!(
            "b{}",
            byte.iter().map(|b| format!("{b:02x}")).collect::<String>()
        )),
        10 => {
            let testo = leggi_testo(byte);
            Some(format!("t{}", testo.trim_end()))
        }
        // Memo: intestazione di 12 byte, poi il testo UTF-16 con BOM. La forma
        // lunga (`0x40000000` nell'intestazione) punta a un offset assoluto nel
        // file e non è leggibile da qui: la cella non contiene il testo.
        12 => {
            if byte.len() >= 12 && byte[2..4] == [0x00, 0x80] {
                let len = u16::from_le_bytes([byte[0], byte[1]]) as usize;
                let payload = byte.get(12..12 + len)?;
                let testo = match payload {
                    [0xff, 0xfe, resto @ ..] => leggi_testo(resto),
                    altro => leggi_testo(altro),
                };
                Some(format!("t{}", testo.trim_end()))
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn percorso(nome: &str) -> String {
        format!("{}/fixtures/{}", env!("CARGO_MANIFEST_DIR"), nome)
    }

    /// Accorciare una tabella senza toccare la forma della pagina: le righe in
    /// eccesso si marcano cancellate (`0x8000` sulla voce di slot), il lettore
    /// non le vede più e il conteggio della TDEF resta quello degli slot
    /// allocati — la combinazione che Money accetta al salvataggio.
    #[test]
    fn cancellare_le_righe_non_cambia_la_pagina() {
        let mut archivio = MnyWrite::open(percorso("valuta_estera.mny")).expect("fixture");
        let quante = archivio.row_bytes("htrn").expect("htrn leggibile").len();
        if quante < 5 {
            return; // fixture senza righe a sufficienza
        }
        let conteggio = archivio.tdef_rows("htrn");
        let pagine = archivio.pages_of("htrn");
        let cancellate = archivio
            .elimina_slot_dopo("htrn", 3)
            .expect("cancellazione");
        assert_eq!(cancellate, quante - 3, "devono sparire tutte le righe oltre la terza");
        assert_eq!(archivio.row_bytes("htrn").expect("htrn").len(), 3);
        assert_eq!(
            archivio.tdef_rows("htrn"),
            conteggio,
            "il conteggio della TDEF resta quello degli slot allocati"
        );
        assert_eq!(
            archivio.pages_of("htrn"),
            pagine,
            "la tabella non deve guadagnare né perdere pagine"
        );
    }

    /// Il tipo 7 del TDEF è `Double`: otto byte. Scritto a quattro Money lo
    /// legge come nullo e il tasso del prestito arriva a zero.
    #[test]
    fn il_reale_e_un_double_di_otto_byte() {
        let byte = reale(4.5);
        assert_eq!(byte.len(), 8);
        let letto = f64::from_le_bytes(byte.as_slice().try_into().expect("otto byte"));
        assert!((letto - 4.5).abs() < 1e-9);
        // Un prezzo con quattro decimali deve restare esatto.
        let prezzo = reale(98.2045);
        let letto = f64::from_le_bytes(prezzo.as_slice().try_into().expect("otto byte"));
        assert!((letto - 98.2045).abs() < 1e-9);
    }

    /// Le righe di investimento si costruiscono solo con nomi di colonna che
    /// esistono davvero nel TDEF del formato: `hsec` (anagrafica), `hsp`
    /// (quotazioni), `hsoq` (giacenza) e `hlot` (lotti).
    #[test]
    fn i_campi_degli_investimenti_esistono_nel_tdef() {
        let archivio = match MnyWrite::open(percorso("valuta_estera.mny")) {
            Ok(a) => a,
            Err(_) => return,
        };
        let attesi: [(&str, &[&str]); 4] = [
            ("hsec", &["hsec", "szSymbol", "szFull", "sct"]),
            ("hsp", &["hsp", "hsec", "dt", "dPrice"]),
            ("hsoq", &["hsoq", "hsec", "hacct", "dQty"]),
            ("hlot", &["hlot", "hacct", "hsec", "qty", "dtBuy"]),
        ];
        for (tabella, colonne) in attesi {
            let schema = archivio.tables.get(tabella).unwrap_or_else(|| panic!("tabella {tabella}"));
            for colonna in colonne {
                assert!(
                    schema.cols.iter().any(|c| c.name.eq_ignore_ascii_case(colonna)),
                    "{tabella} non ha la colonna {colonna}"
                );
            }
        }
        // I campi del movimento di borsa stanno in `htrn`, non in una tabella a parte.
        let htrn = archivio.tables.get("htrn").expect("htrn");
        for colonna in ["hsec", "act", "amt", "ps"] {
            assert!(
                htrn.cols.iter().any(|c| c.name.eq_ignore_ascii_case(colonna)),
                "htrn non ha la colonna {colonna}"
            );
        }
    }

    /// La pagina riscritta non deve conservare i byte delle righe vecchie:
    /// con i residui Money va in «Internal application error.» al salvataggio.
    #[test]
    fn riscrivere_meno_righe_azzera_la_pagina() {
        let percorso = percorso("valuta_estera.mny");
        let mut archivio = MnyWrite::open(&percorso).expect("fixture");
        let grezze = archivio.row_bytes("hcat").expect("righe");
        assert!(grezze.len() > 3, "servono righe da ridurre");
        let pagina = archivio.pages_of("hcat")[0];

        let scritte = archivio.write_rows("hcat", &grezze[..2]).expect("riscrittura");
        assert_eq!(scritte, 2);

        let p = archivio.page(pagina);
        let slot = u16::from_le_bytes([p[12], p[13]]) as usize;
        assert_eq!(slot, 2, "gli slot devono essere quelli scritti");
        let libero = u16::from_le_bytes([p[2], p[3]]) as usize;
        let inizio_dati = p.len() - (p.len() - libero);
        for (i, byte) in p.iter().enumerate().skip(PAGE_HEADER + slot * 2) {
            if i < inizio_dati {
                assert_eq!(*byte, 0, "residuo vecchio al byte {i}");
            }
        }
        // E le righe riscritte si rileggono davvero.
        let rilette = archivio.row_bytes("hcat").expect("righe");
        assert_eq!(rilette, grezze[..2].to_vec());
    }

    /// Il criterio della fase 1: la riga scomposta e ricomposta deve essere
    /// identica byte per byte, su una riga reale di ogni tabella.
    #[test]
    fn round_trip_byte_identico_sulle_righe_reali() {
        let archivio = match MnyWrite::open(percorso("valuta_estera.mny")) {
            Ok(a) => a,
            Err(_) => return, // fixture assente: il test non ha nulla da misurare
        };
        for tabella in ["hacct", "htrn"] {
            let Ok(righe) = archivio.row_bytes(tabella) else {
                continue;
            };
            assert!(!righe.is_empty(), "nessuna riga in {tabella}");
            for (indice, grezza) in righe.iter().enumerate().take(20) {
                let riga = RawRow::parse(grezza)
                    .unwrap_or_else(|| panic!("{tabella} riga {indice}: struttura non leggibile"));
                let ricomposta = riga.bytes();
                assert_eq!(
                    ricomposta, *grezza,
                    "{tabella} riga {indice}: lunghezza {} contro {}",
                    ricomposta.len(),
                    grezza.len()
                );
            }
        }
    }

    /// Cambiare un valore con lunghezza diversa deve conservare la coerenza
    /// degli offset (ogni cella resta leggibile, la somma degli scarti torna).
    #[test]
    fn cambio_di_lunghezza_conserva_gli_offset() {
        let archivio = match MnyWrite::open(percorso("valuta_estera.mny")) {
            Ok(a) => a,
            Err(_) => return,
        };
        let Ok(righe) = archivio.row_bytes("hacct") else {
            return;
        };
        let grezza = &righe[0];
        let riga = RawRow::parse(grezza).expect("struttura");
        let tabella = archivio.tables.get("hacct").expect("tabella");
        // La colonna del nome: è quella che il writer deve poter allungare.
        // Il nome del conto è `szIdMost`. Sulla TDEF a 104 colonne i nomi
        // sconfinano oltre la pagina e il lettore non li ricostruisce, quindi
        // si ricade sulla posizione fissa che la TDEF ridotta (7 colonne, pagina
        // 303 dello stesso archivio) conferma: `szIdMost` è la quinta colonna,
        // off_v 4.
        let colonna = tabella
            .cols
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case("szIdMost"))
            .cloned()
            .unwrap_or_else(|| {
                tabella
                    .cols
                    .iter()
                    .find(|c| c.off_v == 4)
                    .cloned()
                    .expect("colonna con off_v 4")
            });
        let prima_cella = riga.cella(colonna.off_v).map(|c| c.len()).unwrap_or(0);
        let mut modificata = riga.clone();
        let nuovo = testo("Conto corrente prova lunga");
        modificata
            .imposta(colonna.off_v, Some(&nuovo), colonna.num as usize)
            .expect("imposta");
        let dopo = modificata.bytes();
        assert_eq!(
            dopo.len(),
            riga.bytes().len() + nuovo.len() - prima_cella,
            "la riga deve crescere esattamente del delta"
        );
        // Le altre celle non devono essersi mosse di significato.
        let riletta = RawRow::parse(&dopo).expect("struttura dopo la modifica");
        assert_eq!(
            riletta.cella(colonna.off_v).map(|c| c.to_vec()),
            Some(nuovo.clone()),
            "la cella riscritta deve tornare identica"
        );
        for altra in tabella.cols.iter().filter(|c| c.off_v != colonna.off_v) {
            assert_eq!(
                riletta.cella(altra.off_v).map(|c| c.to_vec()),
                riga.cella(altra.off_v).map(|c| c.to_vec()),
                "la colonna {} non doveva cambiare",
                altra.name
            );
        }
    }
}

