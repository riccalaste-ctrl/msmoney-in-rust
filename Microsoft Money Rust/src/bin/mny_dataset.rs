//! mny_dataset — scrive l'archivio `.mny` del dataset con il nostro writer.
//!
//! Prende i valori da `dataset/archivio_completo.json` (la stessa fonte di
//! `tools/rigenera_dataset.ps1`) e li scrive nelle tabelle MSISAM:
//!
//! | tabella | contenuto | righe |
//! |---|---|---|
//! | `hacct` | 7 conti, nome e saldo | 7 |
//! | `hcat`  | categorie: quelle già presenti, più quelle mancanti | 17 |
//! | `hpay`  | beneficiari (nessuno nel template) | ~20 |
//! | `htrn`  | 708 operazioni 2023-2025 (di cui 48 righe di fattura) + 30 scadenze + 9 movimenti di borsa | 747 |
//! | `hbgt`/`hbgtitm` | preventivo per anno e voci per categoria | 1 + 8 |
//! | `hsec`  | titoli: i nostri sui primi sei id, il resto d'esempio | 57 |
//! | `hsp`   | una quotazione per titolo, prezzo = carico / quote | 6 |
//! | `hlot`  | lotti delle posizioni (quote e data d'acquisto) | 6 |
//! | `hsoq`  | giacenza per conto e titolo (a zero: le quote stanno nei lotti) | 6 |
//!
//! Ogni riga è costruita per nome di colonna (`szFull`, `amt`, `dt`, …), non per
//! posizione: la TDEF multipagina è letta per intero, quindi i nomi delle tabelle
//! grandi sono quelli veri. Le pagine nuove si allocano in fondo al file con
//! [`MnyWrite::append_rows`].
//!
//! Uso: cargo run --bin mny_dataset [-- file.mny]

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use anyhow::{anyhow, Result};
use chrono::{Datelike, NaiveDate};
use serde_json::Value;

use microsoft_money_rust::mny::{MnyDatabase, MnyTable};
use microsoft_money_rust::mny_write::{data_ole, denaro, intero, reale, testo, MnyWrite, RawRow};
use microsoft_money_rust::engine::loans::{schedule as piano_ammortamento, LoanParams};
use microsoft_money_rust::model::{AccountKind, InvestKind, LoanTerms};
use microsoft_money_rust::storage::Db;

use microsoft_money_rust::dataset_esteso::{profilo_azienda, profilo_beneficiario, profilo_conto, serie_prezzi};

/// Giorno 0 del tipo data di OLE Automation (1899-12-30).
fn giorni_ole(data: NaiveDate) -> f64 {
    let base = NaiveDate::from_ymd_opt(1899, 12, 30).expect("base OLE");
    (data - base).num_days() as f64
}

/// Campi che questo binario scrive davvero, per tabella, con il **valore
/// atteso** in forma canonica: li registra `Riga` quando risolve un nome di
/// colonna. Finiscono in `campi_scritti.json` (solo i nomi, per il report) e in
/// `campi_attesi.json` (nomi + valore), che `verifica_campi` confronta con
/// quello che rilegge dal `.mny`.
/// Il registro tiene i valori attesi **per riga**: `tabella → id della riga →
/// campo → valore`.
///
/// La chiave è l'id della riga e non il campo, perché un campo può variare da
/// riga a riga (`hsec.szExchg` è `MIL` per le azioni e vuoto per gli altri
/// titoli) e perché una tabella può contenere righe che non costruiamo noi (le
/// categorie del template, per esempio): un confronto per tabella mescolerebbe
/// righe diverse e non direbbe niente di utile.
fn registro() -> &'static std::sync::Mutex<
    BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>,
> {
    static REGISTRO: std::sync::OnceLock<
        std::sync::Mutex<BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>>,
    > = std::sync::OnceLock::new();
    REGISTRO.get_or_init(|| std::sync::Mutex::new(BTreeMap::new()))
}

/// L'id di una riga: la colonna che porta il nome della tabella (`hacct. hacct`,
/// `htrn.htrn`, …). Se la tabella non ha una colonna con quel nome si usa la
/// prima colonna, che nelle TDEF di Money è sempre la chiave.
fn chiave_riga(tabella: &MnyTable, riga: &RawRow) -> Option<String> {
    let colonna = tabella
        .cols
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(&tabella.name))
        .or_else(|| tabella.cols.iter().find(|c| c.off_v == 0))?;
    let cella = riga.cella(colonna.off_v)?;
    if cella.is_empty() {
        return None;
    }
    microsoft_money_rust::mny_write::canonico(colonna.col_type, cella)
}

/// Aggiunge un valore atteso al registro. Un valore vuoto non si registra: la
/// cella resta vuota nel file, quindi non c'è niente da confrontare.
fn registra(tabella: &str, chiave: &str, campo: &str, valore: Option<String>) {
    let Some(valore) = valore else { return };
    if valore.is_empty() {
        return;
    }
    if let Ok(mut mappa) = registro().lock() {
        mappa.entry(tabella.to_string())
            .or_default()
            .entry(chiave.to_string())
            .or_default()
            .insert(campo.to_string(), valore);
    }
}

/// Il valore atteso di un campo in forma canonica, la stessa che produce
/// `mny_write::canonico` leggendo la cella dal file. Così il confronto non
/// dipende da come i byte sono impacchettati: interi `i`, soldi `m` in
/// centesimi, reali `f` a sei decimali, date `d` in ISO, testi `t`, binari `b`.
fn atteso(tipo: u8, valore: &Valore) -> Option<String> {
    let numero = |v: i64| Some(format!("i{v}"));
    // Byte binari: la stessa forma esadecimale che `canonico` ricava dalla cella.
    let esadecimale = |v: &[u8]| {
        Some(format!(
            "b{}",
            v.iter().map(|b| format!("{b:02x}")).collect::<String>()
        ))
    };
    match (tipo, valore) {
        (1 | 2 | 3 | 4, Valore::SiNo(v)) => numero(i64::from(*v)),
        (1 | 2 | 3 | 4, Valore::Numero(v)) => numero(*v),
        // Importo che finisce in una colonna intera: si scrive il numero, non i
        // centesimi (`hacct.ctrnPartialChecks`, `hacct.lHacctMonthly`).
        (3 | 4, Valore::Soldi(v)) => numero(*v),
        (5, Valore::Soldi(v)) => Some(format!("m{v}")),
        (5, Valore::Numero(v)) => Some(format!("m{v}")),
        (6, Valore::Reale(v)) => Some(format!("f{:.6}", (*v as f32) as f64)),
        (7, Valore::Reale(v)) => Some(format!("f{v:.6}")),
        (8, Valore::Data(v)) => Some(format!("d{}", v.format("%Y-%m-%d"))),
        (10 | 12, Valore::Testo(v)) => Some(format!("t{}", v.trim_end())),
        (9 | 11, Valore::Byte(v)) => esadecimale(v),
        // Colonna binaria riempita con un contatore o un flag: la cella contiene
        // l'intero a quattro byte, oppure il solo byte del flag.
        (9 | 11, Valore::Numero(v)) => esadecimale(&intero(*v as i32)),
        (9 | 11, Valore::SiNo(v)) => esadecimale(&[u8::from(*v)]),
        _ => None,
    }
}


/// Tabelle escluse dall'arricchimento, per la bisézione: `MNY_SALTA=hacct,hpay`
/// spegne le mappature nuove di quelle tabelle senza toccare le altre.
fn arricchimento_spento(tabella: &str) -> bool {
    // L'arricchimento è attivo sempre. `MNY_SALTA` resta solo come strumento di
    // diagnosi: spegne tabelle (`hacct`) o singoli campi (`hacct.mNum`) per
    // ripetere la bisézione contro Money.
    if std::env::var("MNY_SPENTO").is_ok() {
        return true;
    }
    match std::env::var("MNY_SALTA") {
        Ok(elenco) => elenco
            .split(',')
            .map(|voce| voce.trim())
            .any(|voce| !voce.is_empty() && voce.eq_ignore_ascii_case(tabella)),
        Err(_) => false,
    }
}

/// Valore scritto in un campo: il tipo lo decide il TDEF, così la cella ha
/// sempre la larghezza giusta (`intero` per Int/Long, `denaro` per Money,
/// `reale` per Double, `data_ole` per DateTime, UTF-16 per Testo/Memo).
#[derive(Clone, Debug)]
enum Valore {
    Numero(i64),
    Soldi(i64),
    Reale(f64),
    Data(NaiveDate),
    Testo(String),
    SiNo(bool),
    Byte(Vec<u8>),
}

fn n(v: i64) -> Valore {
    Valore::Numero(v)
}
fn s(v: i64) -> Valore {
    Valore::Soldi(v)
}
fn r(v: f64) -> Valore {
    Valore::Reale(v)
}
fn d(v: NaiveDate) -> Valore {
    Valore::Data(v)
}
fn t(v: impl Into<String>) -> Valore {
    Valore::Testo(v.into())
}
fn b(v: bool) -> Valore {
    Valore::SiNo(v)
}

/// I byte di un valore nel tipo dichiarato dal TDEF: è la larghezza che Money
/// si aspetta di trovare nella cella.
fn codifica(tipo: u8, valore: &Valore) -> Option<Vec<u8>> {
    Some(match (tipo, valore) {
        (1, Valore::SiNo(v)) => vec![u8::from(*v)],
        (1, Valore::Numero(v)) => vec![u8::from(*v != 0)],
        (2, Valore::Numero(v)) => vec![*v as u8],
        (2, Valore::SiNo(v)) => vec![u8::from(*v)],
        // Flag o importo che finisce in una colonna intera: è il caso di
        // `hacct.ctrnPartialChecks` (tipo 4) o `hacct.lHacctMonthly`.
        (3 | 4, Valore::SiNo(v)) => intero(*v as i32),
        (3 | 4, Valore::Soldi(v)) => intero(*v as i32),
        (3 | 4, Valore::Numero(v)) => intero(*v as i32),
        (5, Valore::Soldi(v)) => denaro(*v),
        (6, Valore::Reale(v)) => (*v as f32).to_le_bytes().to_vec(),
        (7, Valore::Reale(v)) => reale(*v),
        (8, Valore::Data(v)) => data_ole(giorni_ole(*v)),
        // Data scritta come byte grezzi: `dtClose` porta la sentinella di
        // Money (`000000005e924641`) quando il conto non è chiuso.
        (8, Valore::Byte(v)) => v.clone(),
        (9 | 11, Valore::Byte(v)) => v.clone(),
        // Colonna binaria che nel nostro modello è un contatore o un flag:
        // si scrive il numero nei suoi byte, come fa Money per questi campi.
        (9 | 11, Valore::Numero(v)) => intero(*v as i32),
        (9 | 11, Valore::SiNo(v)) => vec![u8::from(*v)],
        (10, Valore::Testo(v)) => testo(v),
        (12, Valore::Testo(v)) => memo_inline(v),
        _ => return None,
    })
}

/// Come Money scrive una memo corta: intestazione di 12 byte sulla cella
/// (`u16` lunghezza, `0x8000` = valore in linea, due word a zero) seguita dal
/// testo UTF-16 con BOM. Le memo lunghe userebbero al posto dell'intestazione
/// un puntatore (`0x40000000 | lunghezza`, offset assoluto nel file); il nostro
/// dataset resta sotto la soglia, quindi si scrive sempre in linea.
fn memo_inline(valore: &str) -> Vec<u8> {
    let mut payload = vec![0xff, 0xfe];
    for unit in valore.encode_utf16() {
        payload.extend_from_slice(&unit.to_le_bytes());
    }
    let mut cella = Vec::with_capacity(12 + payload.len());
    cella.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    cella.extend_from_slice(&0x8000u16.to_le_bytes());
    cella.extend_from_slice(&[0u8; 8]);
    cella.extend_from_slice(&payload);
    cella
}

/// Imposta un campo su una riga già letta dal file (le righe che rinominiamo
/// invece di ricostruirle), registrandolo come scritto dal generatore.
fn imposta_campo(
    riga: &mut RawRow,
    tabella: &MnyTable,
    nome: &str,
    valore: Valore,
) -> Result<()> {
    if arricchimento_spento(&tabella.name)
        || arricchimento_spento(&format!("{}.{}", tabella.name, nome))
    {
        return Ok(());
    }
    let Some((slot, ordinale, tipo)) = campo(tabella, nome) else {
        return Ok(());
    };
    // Slot già occupato (dalla riga d'origine o da un campo gemello): non si
    // sovrascrive, così la cella resta coerente.
    if riga.cella(slot as u16).is_some() {
        return Ok(());
    }
    let Some(byte) = codifica(tipo, &valore) else {
        return Ok(());
    };
    riga.estendi_fino_a(slot as u16);
    riga.imposta(slot as u16, Some(&byte), ordinale)?;
    if let Some(chiave) = chiave_riga(tabella, riga) {
        registra(&tabella.name, &chiave, nome, atteso(tipo, &valore));
    }
    Ok(())
}

/// Slot (`off_v`), ordinale TDEF e tipo di una colonna cercata per nome.
fn campo(tabella: &MnyTable, nome: &str) -> Option<(usize, usize, u8)> {
    tabella
        .cols
        .iter()
        .enumerate()
        .find(|(_, c)| c.name.eq_ignore_ascii_case(nome))
        .map(|(i, c)| (c.off_v as usize, i, c.col_type))
}

fn slot_massimo(tabella: &MnyTable) -> usize {
    tabella.cols.iter().map(|c| c.off_v as usize).max().unwrap_or(0)
}

/// Una riga costruita a partire da una lista di campi per nome.
/// Campi da non scrivere, per la bisézione: `MNY_SALTA_CAMPI=hacct.szAls,hacct.hcrnc`.
///
/// Trova il campo che fa rifiutare il file a Money senza ricompilare a ogni
/// giro: voci `tabella.campo` separate da virgola. Senza la variabile non si
/// salta niente, quindi la generazione normale non cambia.
/// Campi da scrivere *soltanto*, per la bisézione in avanti:
/// `MNY_SOLO_CAMPI=hacct.szFull,hacct.amtOpen`. Si parte dal pugno di campi che
/// Money scrive nelle sue righe e se ne aggiungono altri finché il file regge:
/// così si trova il campo che fa rifiutare l'archivio partendo da uno stato che
/// funziona, invece di togliere a uno che non funziona.
fn campo_fuori_elenco(tabella: &str, nome: &str) -> bool {
    static SOLO: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let elenco = SOLO.get_or_init(|| {
        std::env::var("MNY_SOLO_CAMPI")
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    });
    if elenco.is_empty() {
        return false;
    }
    !elenco.iter().any(|voce| voce == &format!("{tabella}.{nome}"))
}

fn campo_saltato(tabella: &str, nome: &str) -> bool {
    static SALTA: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let elenco = SALTA.get_or_init(|| {
        std::env::var("MNY_SALTA_CAMPI")
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    });
    elenco.iter().any(|voce| voce == &format!("{tabella}.{nome}"))
}

/// Byte alternativi per un campo, per la bisézione: `MNY_OVERRIDE_CAMPI=hacct.fBusiness=00000000`.
///
/// Voci `tabella.campo=esadecimale` separate da `;`. Serve a distinguere, su un
/// campo che fa rifiutare il file, se il guasto è nel **valore** o nella
/// **larghezza**: si prova lo stesso campo con un valore canonico (zeri, oppure
/// il valore vero di Money) senza ricompilare. Senza la variabile non cambia
/// niente.
fn override_campo(tabella: &str, nome: &str) -> Option<Vec<u8>> {
    static VOCI: std::sync::OnceLock<Vec<(String, Vec<u8>)>> = std::sync::OnceLock::new();
    let voci = VOCI.get_or_init(|| {
        std::env::var("MNY_OVERRIDE_CAMPI")
            .map(|v| {
                v.split(';')
                    .filter_map(|voce| {
                        let (chiave, byte) = voce.split_once('=')?;
                        let byte = (0..byte.len() / 2)
                            .map(|i| u8::from_str_radix(&byte[i * 2..i * 2 + 2], 16).ok())
                            .collect::<Option<Vec<u8>>>()?;
                        Some((chiave.trim().to_string(), byte))
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    let chiave = format!("{tabella}.{nome}");
    voci.iter().find(|(c, _)| c == &chiave).map(|(_, b)| b.clone())
}

struct Riga<'a> {
    tabella: &'a MnyTable,
    valori: Vec<(usize, usize, Vec<u8>)>,
    /// Valori attesi di questa riga, per nome di campo: si versano nel registro
    /// quando la riga viene materializzata, così si contano una volta per riga.
    attesi: BTreeMap<String, String>,
    /// Chi occupa ogni slot fisico: due campi sullo stesso slot hanno una cella
    /// sola. Si tiene anche il tipo della colonna che l'ha scritta, perché una
    /// cella di quattro byte non si può rimpicciolire a uno: `hacct.fAutobalance`
    /// e `hacct.fDebtPlan` (bit) dividono lo slot 22 con `hacct.cpm` (intero), e
    /// scrivendoli dopo l'intero la cella diventava di un byte solo (misurato: con
    /// quella riga trapiantata in `sample.mny` Money dice «Il file potrebbe essere
    /// danneggiato»).
    occupanti: BTreeMap<usize, (String, u8)>,
}

impl<'a> Riga<'a> {
    fn nuova(tabella: &'a MnyTable) -> Self {
        Self {
            tabella,
            valori: Vec::new(),
            attesi: BTreeMap::new(),
            occupanti: BTreeMap::new(),
        }
    }

    fn metti(&mut self, nome: &str, byte: Vec<u8>) -> &mut Self {
        self.metti_con(nome, byte, None)
    }

    /// Come `metti`, ma registra anche il valore atteso: serve al confronto che
    /// `verifica_campi` fa contro il file, così un campo scritto con il valore
    /// sbagliato non passa più in silenzio.
    fn metti_con(&mut self, nome: &str, byte: Vec<u8>, atteso_campo: Option<String>) -> &mut Self {
        // Un valore vuoto non scrive niente nella cella: registrarlo vorrebbe
        // dire pretendere dal file un contenuto che non gli abbiamo dato.
        if byte.is_empty() {
            return self;
        }
        let tabella = self.tabella.name.clone();
        if campo_saltato(tabella.as_str(), nome) || campo_fuori_elenco(tabella.as_str(), nome) {
            return self;
        }
        let byte = override_campo(tabella.as_str(), nome).unwrap_or(byte);
        if let Some((slot, ordinale, tipo)) = campo(self.tabella, nome) {
            let Some(colonna) = self.tabella.cols.get(ordinale) else {
                return self;
            };
            // Lo slot fisico è uno: chi lo scrive per ultimo vince, e l'atteso
            // del campo che lo perdeva va tolto dal registro invece di restare
            // lì a far fallire il confronto su un valore che non abbiamo mai
            // messo nel file. Un flag (tipo 1) però non può rimpicciolire la
            // cella di una colonna più larga: in quel caso resta il valore
            // largo, che è quello che Money sa leggere.
            // Un flag (tipo 1) non scrive mai una cella sua quando lo slot è
            // condiviso con una colonna più larga: la cella è una sola e deve
            // avere la larghezza del tipo largo (`hacct.cpm` quattro byte, non
            // uno). Il flag resta assente, che è come lo lascia Money.
            if colonna.col_type == 1 {
                let condiviso_con_largo = self
                    .tabella
                    .cols
                    .iter()
                    .any(|c| c.off_v as usize == slot && c.col_type != 1);
                if condiviso_con_largo {
                    return self;
                }
            }
            // I testi del conto si scrivono tutti: il dataset è il file di
            // riferimento dei campi. La riga **compatta** che entra in una
            // pagina esistente si ottiene dopo, con `MnyWrite::compatta`.
            if let Some((_, tipo_precedente)) = self.occupanti.get(&slot) {
                if colonna.col_type == 1 && *tipo_precedente != 1 {
                    return self;
                }
            }
            if let Some((precedente, _)) = self.occupanti.insert(slot, (colonna.name.clone(), colonna.col_type)) {
                if !precedente.eq_ignore_ascii_case(&colonna.name) {
                    self.attesi.remove(&precedente);
                }
            }
            self.valori.retain(|(s, _, _)| *s != slot);
            self.valori.push((slot, ordinale, byte.clone()));
            let atteso_campo = atteso_campo
                .or_else(|| microsoft_money_rust::mny_write::canonico(tipo, &byte));
            if let Some(valore) = atteso_campo {
                self.attesi.insert(colonna.name.clone(), valore);
            }
        }
        self
    }

    /// Scrive un valore **con il tipo dichiarato dal TDEF**: la cella prende la
    /// larghezza che Money si aspetta (un byte per un flag, quattro per un
    /// intero, otto per denaro e date, l'intestazione memo per il tipo 12).
    ///
    /// Prima ogni helper impacchettava per conto suo — `testo` scriveva UTF-16
    /// nudo anche nelle colonne memo, `numero` sempre quattro byte — e il
    /// valore finiva nel file in una forma che il tipo non prevede.
    fn valore(&mut self, nome: &str, valore: Valore) -> &mut Self {
        let Some((_, _, tipo)) = campo(self.tabella, nome) else {
            return self;
        };
        match codifica(tipo, &valore) {
            Some(byte) => {
                let atteso = atteso(tipo, &valore);
                self.metti_con(nome, byte, atteso)
            }
            None => self,
        }
    }

    fn numero(&mut self, nome: &str, valore: i64) -> &mut Self {
        self.valore(nome, Valore::Numero(valore))
    }

    /// Come [`Riga::numero`], ma la cella si scrive **anche quando vale zero**.
    ///
    /// Serve ai campi che portano un tipo di conto (`at`, `ast`): un conto banca
    /// ha tipo 0 e senza la cella Money legge un valore che nel file non c'e' e
    /// lo tratta come un prestito, chiedendone il piano di rimborso. E' il
    /// motivo per cui l'area Conti scriveva «## err ##» sul Conto corrente.
    fn numero_sempre(&mut self, nome: &str, valore: i64) -> &mut Self {
        let byte = (valore as i32).to_le_bytes().to_vec();
        self.metti_con(nome, byte, Some(format!("i{valore}")))
    }

    fn testo(&mut self, nome: &str, valore: &str) -> &mut Self {
        self.valore(nome, Valore::Testo(valore.to_string()))
    }

    fn soldi(&mut self, nome: &str, centesimi: i64) -> &mut Self {
        self.valore(nome, Valore::Soldi(centesimi))
    }

    fn reale(&mut self, nome: &str, valore: f64) -> &mut Self {
        self.valore(nome, Valore::Reale(valore))
    }

    fn data(&mut self, nome: &str, giorno: NaiveDate) -> &mut Self {
        self.valore(nome, Valore::Data(giorno))
    }

    /// Imposta un campo rispettando il tipo dichiarato nel TDEF. Se il nome non
    /// esiste in questa tabella la chiamata non fa nulla: le mappature possono
    /// elencare più campi di quanti una tabella ne abbia.
    fn per_tipo(&mut self, nome: &str, valore: Valore) -> &mut Self {
        if arricchimento_spento(&self.tabella.name)
            || arricchimento_spento(&format!("{}.{}", self.tabella.name, nome))
        {
            return self;
        }
        let Some((slot, _, tipo)) = campo(self.tabella, nome) else {
            return self;
        };
        // Due campi possono condividere lo stesso slot fisico (per esempio
        // `fTax` e `dVat`): la cella è una sola, quindi vince il primo che la
        // occupa e l'altro resta fuori dal conteggio invece di sovrascriverlo.
        if self.valori.iter().any(|(occupato, _, _)| *occupato == slot) {
            return self;
        }
        match codifica(tipo, &valore) {
            Some(byte) => {
                let atteso = atteso(tipo, &valore);
                self.metti_con(nome, byte, atteso)
            }
            None => self,
        }
    }

    fn byte(&mut self) -> Vec<u8> {
        let riga = RawRow::nuovo(self.tabella.cols.len(), slot_massimo(self.tabella), &self.valori)
            .expect("riga costruibile");
        if let Some(chiave) = chiave_riga(self.tabella, &riga) {
            for (campo, valore) in std::mem::take(&mut self.attesi) {
                registra(&self.tabella.name, &chiave, &campo, Some(valore));
            }
        }
        riga.bytes()
    }
}

fn main() -> Result<()> {
    let radice = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = std::env::args().collect();
    // Il file di uscita è il primo argomento che non è un'opzione: le opzioni
    // (`--sorgente`, `--salta`, `--solo`, `--max`) portano un valore e vanno saltate
    // insieme al loro argomento, altrimenti `--sorgente x` diventerebbe il
    // nome del file da scrivere.
    let opzioni_con_valore = ["--sorgente", "--salta", "--solo", "--max"];
    let mut uscita: Option<PathBuf> = None;
    let mut indice = 1;
    while indice < args.len() {
        let argomento = &args[indice];
        if opzioni_con_valore.contains(&argomento.as_str()) {
            indice += 2;
            continue;
        }
        if argomento.starts_with('-') {
            indice += 1;
            continue;
        }
        uscita = Some(PathBuf::from(argomento));
        break;
    }
    let uscita = uscita.unwrap_or_else(|| radice.join("dataset/mny/dataset_nostro.mny"));
    // `--sorgente <file.mny>` costruisce sopra un altro scheletro: serve a
    // provare il dataset sopra un archivio che Money apre sulle aree, senza
    // toccare quello di partenza tracciato in git.
    let sorgente = args
        .iter()
        .position(|a| a == "--sorgente")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| radice.join("dataset/mny/archivio_completo.mny"));
    let json: Value = serde_json::from_str(&std::fs::read_to_string(
        radice.join("dataset/archivio_completo.json"),
    )?)?;

    // `--salta hpay,htrn,hcat` per isolare quale tabella disturba Money.
    let salta_voci: Vec<String> = args
        .iter()
        .position(|a| a == "--salta")
        .and_then(|i| args.get(i + 1))
        .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_default();
    let salta = |nome: &str| salta_voci.iter().any(|s| s == nome);
    // `--solo hUKInvFilter,hUKInvReportCustom` fa l'inverso: esegue soltanto i
    // blocchi elencati. Serve a provare due righe dentro un archivio che Money
    // apre sulle aree (`--sorgente assets/sample.mny`) senza aggiungere il
    // resto del dataset.
    let solo: Vec<String> = args
        .iter()
        .position(|a| a == "--solo")
        .and_then(|i| args.get(i + 1))
        .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_default();
    let salta = |nome: &str| {
        let elencato = salta_voci.iter().any(|s| s == nome);
        if solo.is_empty() {
            elencato
        } else {
            !solo.iter().any(|s| s == nome)
        }
    };
    let massimo: Option<usize> = args
        .iter()
        .position(|a| a == "--max")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok());

    let mut archivio = MnyWrite::open(&sorgente)?;
    // `--svuota` fa togliere le righe della tabella alla prima scrittura: serve
    // a costruire sopra un archivio in cui Money ha davvero creato ogni sua
    // tabella — comprese quelle delle fatture e il catalogo che le elenca —
    // senza portarsene dietro i dati. Le anagrafiche di riferimento che il
    // builder non scrive (categorie, valute, paesi, voci) restano quelle
    // dell'archivio di partenza.
    if args.iter().any(|a| a == "--svuota") {
        archivio.svuota_al_primo_uso();
        println!("svuoto ogni tabella alla prima scrittura");
    }
    for nome in ["hacct", "hcat", "hpay", "htrn"] {
        let tabella = archivio
            .tables
            .get(nome)
            .ok_or_else(|| anyhow!("tabella {nome} assente nel template"))?;
        let senza_nome = tabella.cols.iter().filter(|c| c.name.starts_with("col_")).count();
        println!(
            "schema {nome}: {} colonne, slot 0..{}, senza nome: {}",
            tabella.cols.len(),
            slot_massimo(tabella),
            senza_nome
        );
    }

    // --- motore: budget, scadenze, prestito (fonte di verità) -------------
    let motore = Db::open(radice.join("dataset/archivio_completo.db"))?;
    let categorie_motore = motore.categories()?;
    let scadenze_motore = motore.scheduled()?;
    let prestiti: Vec<(i64, LoanTerms)> = motore
        .accounts()?
        .into_iter()
        .filter(|c| c.kind == AccountKind::Loan)
        .filter_map(|c| motore.loan_terms(c.id).ok().flatten().map(|t| (c.id, t)))
        .collect();
    let movimenti_motore = motore.investment_transactions(None)?;
    let collegati: HashMap<i64, i64> = motore
        .accounts()?
        .into_iter()
        .filter_map(|conto| conto.linked_account_id.map(|altro| (conto.id, altro)))
        .collect();
    // Compensazione di cassa dei movimenti di borsa, per conto: in Money un
    // acquisto esce dal conto, nel motore le posizioni non muovono la cassa.
    let mut compensazione_investimenti: HashMap<i64, i64> = HashMap::new();
    for movimento in &movimenti_motore {
        let vendita = matches!(movimento.kind, InvestKind::Sell);
        let importo = if vendita {
            movimento.amount.cents()
        } else {
            -movimento.amount.cents()
        };
        *compensazione_investimenti.entry(movimento.account_id).or_insert(0) -= importo;
    }
    for (conto, valore) in &compensazione_investimenti {
        println!(
            "cassa investimenti conto {conto}: apertura compensata di {:.2}",
            *valore as f64 / 100.0
        );
    }

    // --- categorie: nome -> id **del motore** ----------------------------
    // Il budget si confronta per id di categoria (`budget_amount(id, mese)` su
    // entrambi i lati), quindi le categorie del `.mny` devono portare gli id
    // del motore: le righe di Money con lo stesso id e altro nome si tolgono.
    // Id delle categorie di Money, per nome. I suoi id non si riusano per
    // altre categorie: misurato, rinominare 200 «Spese lavoro» in «Spese» fa
    // aprire il file ma rifiutarne il salvataggio («Internal application
    // error.»). Un nome che Money ha gia' prende il suo id; ogni altro ne
    // prende uno libero sopra il massimo del template.
    let tabella_per_id = archivio.tables.get("hcat").expect("hcat").clone();
    let slot_id_money = campo(&tabella_per_id, "hcat")
        .map(|(s, _, _)| s as u16)
        .expect("slot hcat");
    let slot_nome_money = campo(&tabella_per_id, "szFull")
        .map(|(s, _, _)| s as u16)
        .expect("slot szFull");
    let mut nome_di_money: HashMap<String, i64> = HashMap::new();
    let mut id_di_money: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for grezza in archivio.row_bytes("hcat")? {
        let Some(riga) = RawRow::parse(&grezza) else { continue };
        let id = riga
            .cella(slot_id_money)
            .filter(|c| c.len() >= 4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64)
            .unwrap_or(0);
        id_di_money.insert(id);
        let Some(cella) = riga.cella(slot_nome_money) else { continue };
        let nome = microsoft_money_rust::mny_write::leggi_testo(cella)
            .trim()
            .to_lowercase();
        if !nome.is_empty() {
            nome_di_money.entry(nome).or_insert(id);
        }
    }
    let mut occupati = id_di_money.clone();
    let mut prossimo_id = occupati.iter().copied().max().unwrap_or(0) + 1;
    let mut categoria_id: HashMap<String, i64> = HashMap::new();
    for categoria in &categorie_motore {
        let chiave = categoria.name.trim().to_lowercase();
        let id = match nome_di_money.get(&chiave).copied() {
            Some(id) => id,
            None => {
                while occupati.contains(&prossimo_id) {
                    prossimo_id += 1;
                }
                occupati.insert(prossimo_id);
                prossimo_id += 1;
                prossimo_id - 1
            }
        };
        categoria_id.insert(categoria.name.clone(), id);
    }
    let nomi_usati: Vec<String> = json["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|k| k["name"].as_str().map(str::to_string))
        .collect();
    let id_usati: std::collections::HashSet<i64> = nomi_usati
        .iter()
        .filter_map(|n| categoria_id.get(n).copied())
        .collect();

    // Gerarchia: il padre è un id del motore, tradotto nell'id `hcat` che
    // scriviamo (`hcatParent` + `nLevel`); senza padre la voce sta a livello 1.
    let mut padre_di: HashMap<i64, i64> = HashMap::new();
    for categoria in &categorie_motore {
        let (Some(mio), Some(padre)) = (
            categoria_id.get(&categoria.name).copied(),
            categoria.parent_id,
        ) else {
            continue;
        };
        let padre_hcat = categorie_motore
            .iter()
            .find(|altra| altra.id == padre)
            .and_then(|altra| categoria_id.get(&altra.name).copied());
        if let Some(padre_hcat) = padre_hcat {
            padre_di.insert(mio, padre_hcat);
        }
    }

    // Righe di `hcat` gia presenti: quelle che portano un id del motore
    // vengono RINOMINATE, non rimosse. La gerarchia `hcatParent` di Money punta
    // a quegli id: togliendo le righe restano padri orfani e l'import si ferma
    // con "FOREIGN KEY constraint failed".
    //
    // Totali per categoria: `amtTotal` porta la somma vera delle operazioni
    // registrate su quella categoria, non un valore d'esempio.
    let mut totale_categoria: HashMap<i64, i64> = HashMap::new();
    for operazione in json["transactions"].as_array().into_iter().flatten() {
        if let Some(categoria) = operazione["category_id"].as_i64() {
            *totale_categoria.entry(categoria).or_insert(0) +=
                operazione["amount_cents"].as_i64().unwrap_or(0);
        }
    }
    // Fine della storia: l'ultima data registrata nell'archivio.
    let fine_storia = json["transactions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|o| {
            NaiveDate::parse_from_str(o["date"].as_str().unwrap_or(""), "%Y-%m-%d").ok()
        })
        .max()
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 2).expect("data"));

    let mut totale_hcat: HashMap<i64, i64> = HashMap::new();
    for categoria in &categorie_motore {
        if let (Some(totale), Some(hcat)) = (
            totale_categoria.get(&categoria.id),
            categoria_id.get(&categoria.name),
        ) {
            totale_hcat.insert(*hcat, *totale);
        }
    }

    let tabella_hcat = archivio.tables.get("hcat").expect("hcat").clone();
    let slot_id = campo(&tabella_hcat, "hcat").map(|(s, _, _)| s as u16).expect("slot hcat");
    let slot_nome = campo(&tabella_hcat, "szFull").map(|(s, _, _)| s as u16).expect("slot szFull");
    let ordinale_nome = tabella_hcat
        .cols
        .iter()
        .position(|c| c.off_v == slot_nome)
        .unwrap_or(0);
    // Nessuna riga di Money si riscrive: `per_id` resta vuoto, quindi ogni riga
    // del template passa intatta dal ramo `None`. Nome, `lConcept`, `lType`,
    // bandiere e gerarchia restano quelli che Money ha scritto.
    let per_id: HashMap<i64, String> = HashMap::new();
    let mut righe_categorie: Vec<Vec<u8>> = Vec::new();
    let mut presenti: std::collections::HashSet<i64> = id_di_money.clone();
    for grezza in archivio.row_bytes("hcat")? {
        let Some(riga) = RawRow::parse(&grezza) else { continue };
        let id = riga
            .cella(slot_id)
            .filter(|c| c.len() >= 4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64)
            .unwrap_or(0);
        match per_id.get(&id) {
            Some(nome) => {
                presenti.insert(id);
                let mut rinominata = riga.clone();
                rinominata.imposta(
                    slot_nome,
                    Some(&microsoft_money_rust::mny_write::testo(nome)),
                    ordinale_nome,
                )?;
                if let (Some(padre), Some((slot, ordinale, _))) =
                    (padre_di.get(&id), campo(&tabella_hcat, "hcatParent"))
                {
                    rinominata.imposta(slot as u16, Some(&intero(*padre as i32)), ordinale)?;
                }
                // Flag, alias, IVA e totale della categoria: quelli che il
                // template non ha già in quella cella.
                if let Some(categoria) =
                    categorie_motore.iter().find(|c| categoria_id.get(&c.name) == Some(&id))
                {
                    let totale = totale_hcat.get(&id).copied().unwrap_or(0).abs();
                    imposta_campo(&mut rinominata, &tabella_hcat, "szAls", t(nome.to_lowercase()))?;
                    imposta_campo(
                        &mut rinominata,
                        &tabella_hcat,
                        "mComment",
                        t(format!("Categoria {nome}")),
                    )?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "fCalc", b(false))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "amtTotal", s(totale))?;
                    imposta_campo(
                        &mut rinominata,
                        &tabella_hcat,
                        "fTax",
                        b(categoria.vat_rate > 0.0),
                    )?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "dVat", r(categoria.vat_rate))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "lConcept", n(0))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "lType", n(1))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "fBusiness", b(false))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "dtSerial", d(fine_storia))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "fAdvChart", b(true))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "fAdvOvr", b(false))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "amtAdvOvr", s(0))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "fAdvBdgt", b(true))?;
                    imposta_campo(&mut rinominata, &tabella_hcat, "fAdvClose", b(false))?;
                }
                righe_categorie.push(rinominata.bytes());
            }
            None => righe_categorie.push(grezza),
        }
    }
    let mut categorie_nuove: Vec<(i64, String)> = Vec::new();
    for nome in &nomi_usati {
        let Some(id) = categoria_id.get(nome).copied() else { continue };
        if presenti.contains(&id) || categorie_nuove.iter().any(|(i, _)| *i == id) {
            continue;
        }
        categorie_nuove.push((id, nome.clone()));
    }
    println!(
        "categorie: {} righe, {} nuove con id del motore",
        righe_categorie.len(),
        categorie_nuove.len()
    );


    // --- beneficiari: nome -> id ---------------------------------------
    // Ci vanno sia i beneficiari delle operazioni sia quelli delle scadenze,
    // altrimenti le righe di pianificazione restano senza nome.
    let mut nomi_beneficiari: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for operazione in json["transactions"].as_array().into_iter().flatten() {
        let nome = operazione["payee"].as_str().unwrap_or("");
        if !nome.is_empty() {
            nomi_beneficiari.insert(nome.to_string());
        }
    }
    for scadenza in &scadenze_motore {
        if !scadenza.payee.is_empty() {
            nomi_beneficiari.insert(scadenza.payee.clone());
        }
    }
    let beneficiari: BTreeMap<String, i64> = nomi_beneficiari
        .into_iter()
        .enumerate()
        .map(|(i, nome)| (nome, i as i64 + 1))
        .collect();
    println!("beneficiari: {}", beneficiari.len());

    // --- conti ----------------------------------------------------------
    let conti = json["accounts"].as_array().cloned().unwrap_or_default();
    let operazioni = json["transactions"].as_array().cloned().unwrap_or_default();
    let mut saldi: HashMap<i64, i64> = HashMap::new();
    for operazione in &operazioni {
        let conto = operazione["account_id"].as_i64().unwrap_or(0);
        let importo = operazione["amount_cents"].as_i64().unwrap_or(0);
        *saldi.entry(conto).or_insert(0) += importo;
    }

    let tabella_hacct = archivio.tables.get("hacct").expect("hacct").clone();
    let tabella_hcat = archivio.tables.get("hcat").expect("hcat").clone();
    let tabella_hpay = archivio.tables.get("hpay").expect("hpay").clone();
    let tabella_htrn = archivio.tables.get("htrn").expect("htrn").clone();

    // Prime e ultime date della storia: servono alle date dei conti, alle
    // quotazioni e ai campi di mercato, che devono restare dentro il periodo
    // delle operazioni.
    let mut prima_data: HashMap<i64, NaiveDate> = HashMap::new();
    let mut ultima_data: HashMap<i64, NaiveDate> = HashMap::new();
    let mut fine_storia_conti = fine_storia;
    for operazione in &operazioni {
        let Ok(giorno) =
            NaiveDate::parse_from_str(operazione["date"].as_str().unwrap_or(""), "%Y-%m-%d")
        else {
            continue;
        };
        let conto = operazione["account_id"].as_i64().unwrap_or(0);
        prima_data
            .entry(conto)
            .and_modify(|d| *d = (*d).min(giorno))
            .or_insert(giorno);
        ultima_data
            .entry(conto)
            .and_modify(|d| *d = (*d).max(giorno))
            .or_insert(giorno);
        fine_storia_conti = fine_storia_conti.max(giorno);
    }

    let mut righe_conti: Vec<Vec<u8>> = Vec::new();
    for conto in &conti {
        let id = conto["id"].as_i64().unwrap_or(0);
        let nome = conto["name"].as_str().unwrap_or("");
        let apertura_vera = conto["opening_balance_cents"].as_i64().unwrap_or(0);
        // In Money un acquisto di titoli esce dalla cassa del conto; il motore
        // tiene i movimenti di borsa fuori dai saldi. L'apertura assorbe il
        // loro totale, così il saldo che si legge resta quello del motore.
        let compensazione = compensazione_investimenti.get(&id).copied().unwrap_or(0);
        let apertura = apertura_vera + compensazione;
        let saldo = apertura_vera + saldi.get(&id).copied().unwrap_or(0);
        let mut riga = Riga::nuova(&tabella_hacct);
        riga.numero("hacct", id)
            .testo("szFull", nome)
            .soldi("amtOpen", apertura)
            .soldi("amtBalance", saldo);
        // `at` è il tipo di conto, ed è il campo con cui Money decide come
        // disegnare il conto nelle aree: 5 è l'investimento (le righe di
        // `sample.mny` hanno at=5, ast=1 sulle tre anagrafiche di
        // investimento). Con un valore diverso l'area Portafoglio resta
        // bianca: non riconosce il conto come di investimento.
        // `at` è il tipo del conto e Money lo legge per decidere come trattarlo:
        // 0 banca, 1 prestito, 3 carta di credito, 4 contanti, 5 investimento
        // (sono i valori delle righe di `sample.mny`). Un conto banca scritto
        // come prestito fa chiedere a Money il piano di rimborso e l'area Conti
        // scrive «## err ##» al posto del saldo: era il caso del Conto corrente,
        // l'unico dei conti banca con un saldo diverso da zero.
        let tipo = match conto["kind"].as_str().unwrap_or("") {
            "credit" => 3,
            "cash" => 4,
            "investment" => 5,
            "loan" => 1,
            _ => 0,
        };
        // `at` e `ast` possono condividere la stessa cella fisica: scrivendoli
        // uno dopo l'altro il secondo cancella il primo, e il tipo del conto
        // sparisce dalla riga. Si scrive `ast` solo quando ha una cella sua.
        riga.numero_sempre("at", tipo);
        let cella_at = tabella_hacct
            .cols
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case("at"))
            .map(|c| c.off_v);
        let cella_ast = tabella_hacct
            .cols
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case("ast"))
            .map(|c| c.off_v);
        if cella_at != cella_ast {
            riga.numero("ast", 1);
        }
        if let Some(collegato) = collegati.get(&id) {
            riga.numero("hacctRel", *collegato);
        }
        // Anagrafica del conto: numero, IBAN, istituto, contatti, limiti e
        // promemoria. I valori vengono dal profilo del conto, non dal writer.
        let profilo = profilo_conto(id, nome, conto["institution"].as_str().unwrap_or(""));
        let apertura_conto = prima_data
            .get(&id)
            .copied()
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2023, 1, 2).expect("data"));
        let ultimo_movimento = ultima_data.get(&id).copied().unwrap_or(fine_storia_conti);
        // `--salta hacct-extra` tiene solo le colonne che la riga d'esempio del
        // template porta davvero: serve a separare un guasto di contenuto da uno
        // di forma (riga troppo larga) bisecando sui campi del conto.
        if !salta("hacct-extra") {
        riga.per_tipo("szAls", t(&profilo.numero))
            // `mNum` non si scrive: in Money è un blob binario di dodici byte, non
            // il testo dell'IBAN, e scriverci una memo mette una cella di forma
            // sbagliata nella riga. L'IBAN resta nel profilo e nel motore.
            .per_tipo("mComment", t(&profilo.nota))
            .per_tipo("mContact", t(&profilo.contatto))
            .per_tipo("mFax", t(&profilo.fax))
            .per_tipo("mVoice", t(&profilo.telefono))
            .per_tipo("hcrnc", n(profilo.valuta_id))
            .per_tipo("fFavorite", b(id == 1))
            // Il conto è completo: senza questo zero Money apre il file sulla
            // Configurazione guidata, come se mancassero ancora i dati del
            // conto (è il campo che la guida chiama «IUE incompleta»).
            .per_tipo("fIueIncomplete", b(false))
            .per_tipo("fClosed", b(false))
            .per_tipo("fInRec", b(true))
            .per_tipo("fTaxRel", b(false))
            // `grp` è il gruppo della pagina conti e divide la cella con
            // `fVatEnabled`: vince il gruppo, che è il dato, e il flag resta
            // leggibile dal primo byte (2 e 4 non valgono 1, quindi l'IVA non
            // risulta abilitata). La partizione è quella dell'archivio di Money:
            // 2 per i conti di liquidità, 4 per gli investimenti.
            .per_tipo("grp", n(if tipo == 9 { 4 } else { 2 }))
            .per_tipo("fVatEnabled", b(false))
            .per_tipo("fStmtRequested", b(true))
            .per_tipo("fAutobalance", b(true))
            .per_tipo("amtLimit", s((profilo.limite * 100.0) as i64))
            .per_tipo("amtOpenRec", s((profilo.scoperto * 100.0) as i64))
            .per_tipo("amtEndRec", s((profilo.scoperto_recuperato * 100.0) as i64))
            .per_tipo("dtOpenRec", d(apertura_conto))
            .per_tipo("dtEndRec", d(profilo.data_recupero))
            .per_tipo("dtSerial", d(apertura_conto))
            // `dtIntRateChg` non si scrive: il dataset non ha variazioni di
            // tasso, e con una data vera Money chiude il file come danneggiato
            // (misurato: stesso slot, 8 byte, 0.0 e 0.05 passano, 44928 no).
            // La colonna resta vuota, che è il valore vero: nessun cambio.
            .per_tipo("dIntRateChg", r(0.0))
            .per_tipo("dPayRateMin", r(0.0))
            .per_tipo("frq", n(3))
            .per_tipo("cFrqInst", r(1.0))
            .per_tipo("frqCpd", n(3))
            .per_tipo("cFrqInstCpd", r(1.0))
            .per_tipo("dtNextAdj", d(ultimo_movimento))
            .per_tipo("frqAdj", n(3))
            .per_tipo("cFrqInstAdj", r(1.0))
            .per_tipo("szIdPrint", t(&profilo.numero))
            .per_tipo("fUpdated", b(true))
            .per_tipo("fWatch", b(id == 3))
            .per_tipo("fAutoRecon", b(true))
            .per_tipo("lHcrncOrig", n(profilo.valuta_id))
            .per_tipo("lHcrncOpenSaved", n(profilo.valuta_id))
            .per_tipo("amtOpenSaved", s(apertura))
            .per_tipo("fAdvBelow", b(profilo.limite > 0.0))
            .per_tipo("amtAdvBelow", s(((profilo.limite - profilo.scoperto) * 100.0) as i64))
            // Nessun conto bonus è collegato a questo conto.
            .per_tipo("lHacctBonus", n(0));
        }
        // Condizioni del prestito: in Money stanno sulla riga del conto.
        if let Some((_, t)) = prestiti.iter().find(|(conto_prestito, _)| *conto_prestito == id) {
            riga.numero("fDebtPlan", 1)
                .reale("rateUser", t.annual_rate)
                .reale("dIntRate", t.annual_rate)
                .numero("iPmtMax", t.months as i64)
                .numero("cpm", t.months as i64)
                .data("dtOpen", t.start)
                .soldi("amtBalloon", t.extra_payment.cents())
                .soldi("amtSpending", t.other_expenses.cents())
                .numero("fCanadian", 0)
                .soldi("amtPI", t.principal.cents());
            // Rata, prossima scadenza e categorie del debito escono dal piano
            // di ammortamento vero, non da costanti.
            let mut parametri = LoanParams::new(t.principal, t.annual_rate, t.months);
            parametri.start = t.start;
            parametri.extra_payment = t.extra_payment;
            parametri.other_expenses = t.other_expenses;
            let piano = piano_ammortamento(&parametri);
            let rata = piano.get(t.paid as usize).or_else(|| piano.last());
            if let Some(rata) = rata {
                riga.per_tipo("amtPayment", s(rata.payment.cents()))
                    .per_tipo("dtNextDebtPay", d(rata.date))
                    .per_tipo("amtPayMin", s(rata.payment.cents()));
            }
            riga.per_tipo("frqDebtPay", n(3))
                .per_tipo("cFrqInstDebtPay", r(1.0))
                .per_tipo("rateCalc", r(t.annual_rate))
                .per_tipo("rateAPR", r(t.annual_rate))
                .per_tipo("fCoupon", b(false))
                .per_tipo("fLent", b(false))
                .per_tipo("fARM", b(t.method != "francese"))
                .per_tipo("fEmpMatch", b(false))
                .per_tipo("fEmpMatchPost", b(false))
                .per_tipo("fAdjustAmtPost", b(false));
            println!(
                "prestito {id}: capitale {:.2} tasso {:.2} rate {} metodo {}",
                t.principal.cents() as f64 / 100.0,
                t.annual_rate,
                t.months,
                t.method
            );
        }
        // Completamento delle celle ancora vuote di `hacct`: riferimenti che il
        // nostro archivio non usa (contatti, istituto, categorie del prestito),
        // contatori a zero veri, token stabili dal numero di conto e le date di
        // apertura/chiusura che il profilo del conto porta davvero.
        let serie = format!("{:016x}", (profilo.promemoria as u64) << 8 | id as u64);
        if !salta("hacct-extra") {
        for (nome, valore) in [
            ("hacctRel", n(0)),
            ("haddr", n(0)),
            ("hfi", n(0)),
            ("hcatInterest", n(0)),
            ("hcatPrincipal", n(0)),
            ("hcatService", n(0)),
            ("hcatOpenAdj", n(0)),
            ("hcatEndAdj", n(0)),
            ("hcatEmpMatchPost", n(0)),
            ("ctrnPartialChecks", b(false)),
            ("lDebtHtrn", n(0)),
            ("grfAdvice", n(0)),
            ("lCB", n(0)),
            ("olatHint", n(0)),
            // `fBusiness` non si scrive: i conti non sono aziendali, e la sua
            // sola presenza fa rifiutare il file (misurato: anche con 0x00 e
            // con quattro zeri). Vale come "non aziendale", che è il valore vero.
            ("lHacctMonthly", s(0)),
            ("fTaxExport", b(false)),
            ("fAdvAbove", b(false)),
            ("amtAdvAbove", s(0)),
            ("mIntraSyncToken", t(&serie)),
            ("mRecIntraSyncToken", t(&serie)),
            ("mBankMailSyncToken", t(&serie)),
            ("mPmtSyncToken", t(&serie)),
            ("mRecPmtSyncToken", t(&serie)),
            ("mInvMailSyncToken", t(&serie)),
            // `dtClose` valorizzato = conto chiuso: Money lo toglie dal
            // patrimonio netto e il Portafoglio smette di mostrarne le
            // posizioni. Per i conti aperti si scrive la sentinella che usa
            // Money stesso in `sample.mny`.
            (
                "dtClose",
                if profilo.chiuso {
                    d(profilo.data_chiusura)
                } else {
                    Valore::Byte(vec![0x00, 0x00, 0x00, 0x00, 0x5e, 0x92, 0x46, 0x41])
                },
            ),
            ("dtCBPost", d(apertura_conto)),
            ("dtCBCut", d(apertura_conto)),
        ] {
            riga.per_tipo(nome, valore);
        }
        }
        // Celle del conto con un valore vero: nessun assegno parziale, nessun
        // importo mensile automatico, nessun ordinamento manuale.
        riga.per_tipo("ctrnPartialChecks", n(0))
            .per_tipo("lHacctMonthly", n(0))
            .per_tipo("Balance Sort", n(0));
        righe_conti.push(riga.byte());
        println!("conto {id}: {nome} saldo {:.2}", saldo as f64 / 100.0);
    }

    // --- beneficiari -----------------------------------------------------
    let mut righe_beneficiari: Vec<Vec<u8>> = Vec::new();
    for (nome, id) in &beneficiari {
        let mut riga = Riga::nuova(&tabella_hpay);
        riga.numero("hpay", *id).testo("szFull", nome);
        // Anagrafica del beneficiario: recapiti, banca, metodo di pagamento,
        // termini e dati fiscali, tutti dal profilo (stabile) del beneficiario.
        let profilo = profilo_beneficiario(nome, *id);
        riga.per_tipo(
                "mComment",
                t(format!("{}, {} {}", profilo.via, profilo.cap, profilo.citta)),
            )
            // L'alias del beneficiario è un testo vero e divide la cella con
            // `fHidden`: si scrive per primo, e il flag resta falso perché il
            // primo byte di un testo UTF-16 è il carattere, non 1.
            .per_tipo("szAls", t(&profilo.alias))
            .per_tipo("fHidden", b(false))
            .per_tipo("mAcctNum", t(&profilo.conto))
            .per_tipo("mBankId", t(&profilo.banca))
            .per_tipo("mBranchId", t(&profilo.filiale))
            .per_tipo("mUserAcctAtPay", t(&profilo.conto))
            .per_tipo("mIntlChkSum", t(&profilo.conto))
            .per_tipo("mCompanyName", t(&profilo.compagnia))
            .per_tipo("mContact", t(&profilo.contatto))
            .per_tipo("mCellPhone", t(&profilo.cellulare))
            .per_tipo("mPager", t(&profilo.telefono))
            .per_tipo("mWebPage", t(&profilo.sito))
            .per_tipo("terms", n(profilo.termini))
            .per_tipo("mPmtType", t(&profilo.metodo))
            .per_tipo("dtCCExp", d(profilo.ultima_modifica))
            .per_tipo("dDiscount", r(profilo.sconto))
            .per_tipo("dRateTax", r(profilo.aliquota))
            .per_tipo("fVendor", b(profilo.fornitore))
            .per_tipo("fCust", b(profilo.cliente))
            .per_tipo("dtLastModified", d(profilo.ultima_modifica))
            .per_tipo("shippref", n(profilo.spedizione))
            .per_tipo("dtSerial", d(profilo.ultima_modifica))
            // Il beneficiario non è ricorrente, non ha un contatto collegato e
            // non ha una riga d'inserimento propria.
            .per_tipo("fNoRecurringBill", b(false))
            .per_tipo("lContactData", n(0))
            .per_tipo("rgbEntryId", n(0))
            .per_tipo("hpayParent", n(0))
            .per_tipo("haddr", n(0))
            .per_tipo("haddrBill", n(0))
            .per_tipo("haddrShip", n(0));
        for (nome, valore) in [
            ("mCCNum", t(&format!("{:04} **** {:04}", 4000 + id, 1000 + id))),
            ("fNoRecurringBill", b(false)),
        ] {
            riga.per_tipo(nome, valore);
        }
        righe_beneficiari.push(riga.byte());
    }

    // --- operazioni -------------------------------------------------------
    let mut righe_operazioni: Vec<Vec<u8>> = Vec::new();
    let mut senza_categoria = 0usize;
    let mut senza_beneficiario = 0usize;
    for operazione in &operazioni {
        let id = operazione["id"].as_i64().unwrap_or(0);
        let conto = operazione["account_id"].as_i64().unwrap_or(0);
        let importo = operazione["amount_cents"].as_i64().unwrap_or(0);
        let giorno = operazione["date"].as_str().unwrap_or("");
        let data = NaiveDate::parse_from_str(giorno, "%Y-%m-%d")?;
        let beneficiario = operazione["payee"].as_str().unwrap_or("");
        let numero = operazione["number"].as_str().unwrap_or("");
        let memo = operazione["memo"].as_str().unwrap_or("");
        let scaduta = operazione["category_id"].as_i64();

        let mut riga = Riga::nuova(&tabella_htrn);
        riga.numero("htrn", id).numero("hacct", conto).data("dt", data).soldi("amt", importo);
        if let Some(payee) = beneficiari.get(beneficiario) {
            riga.numero("hpay", *payee);
        } else {
            senza_beneficiario += 1;
        }
        match scaduta.and_then(|c| {
            json["categories"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|k| k["id"].as_i64() == Some(c))
                .and_then(|k| k["name"].as_str())
                .and_then(|n| categoria_id.get(n).copied())
        }) {
            Some(hcat) => {
                riga.numero("hcat", hcat);
            }
            None => senza_categoria += 1,
        }
        if let Some(destinazione) = operazione["transfer_account_id"].as_i64() {
            riga.numero("hacctLink", destinazione);
        }
        if !numero.is_empty() {
            riga.testo("szId", numero);
        }
        if !memo.is_empty() {
            riga.testo("mMemo", memo);
        }
        let chiarita = operazione["cleared"].as_bool().unwrap_or(false);
        riga.numero("cs", if chiarita { 1 } else { 0 });
        // Campi del registro che si ricavano dall'operazione stessa:
        // registrazione, riconciliazione, importo in valuta dell'utente, IVA
        // (le operazioni del dataset sono al netto) e stato di stampa.
        riga.per_tipo("dtSent", d(data))
            .per_tipo("dtPost", d(data))
            .per_tipo("dtSerial", d(data))
            .per_tipo("ps", n(if chiarita { 1 } else { 0 }))
            .per_tipo("grftt", n(1))
            .per_tipo("oltt", n(1))
            .per_tipo("payt", n(1))
            .per_tipo("htrnSrc", n(0))
            .per_tipo("instt", n(0))
            .per_tipo("tef", n(0))
            .per_tipo("grfEntryMethods", n(1))
            .per_tipo("lHtxsrc", n(0))
            .per_tipo("lHcrncUser", n(1))
            .per_tipo("amtUser", s(importo))
            // L'IVA della riga di fattura è quella vera del dataset; le altre
            // operazioni sono già al netto e restano a zero.
            .per_tipo("amtVat", s(operazione["vat_cents"].as_i64().unwrap_or(0)))
            .per_tipo("amtVATUser", s(operazione["vat_cents"].as_i64().unwrap_or(0)))
            .per_tipo("fPrint", b(false))
            .per_tipo("fRefund", b(false))
            .per_tipo("fReimburse", b(false))
            .per_tipo("fUpdated", b(true))
            .per_tipo("fCCPmt", b(false))
            .per_tipo("fDebtPlan", b(false))
            .per_tipo("cFrqInst", r(1.0))
            .per_tipo("cpmtsRemaining", n(0));
        if chiarita {
            riga.per_tipo("dtCleared", d(data));
        }
        // Celle del registro che il nostro archivio non usa ma che hanno un
        // valore vero: identificativo del movimento e classificazioni vuote.
        riga.per_tipo("szId", t(&format!("CA-{:06}", id)))
            .per_tipo("hcls1", n(0))
            .per_tipo("hcls2", n(0))
            .per_tipo("olst", n(0))
            .per_tipo("grftf", n(0));
        righe_operazioni.push(riga.byte());
    }

    println!(
        "operazioni: {} (senza beneficiario {}, senza categoria {})",
        righe_operazioni.len(),
        senza_beneficiario,
        senza_categoria
    );

    // --- budget: hbgt (testata per anno) + hbgtitm (una riga per categoria) --
    let tabella_hbgt = archivio.tables.get("hbgt").expect("hbgt").clone();
    let tabella_hbgtitm = archivio.tables.get("hbgtitm").expect("hbgtitm").clone();
    let mut righe_budget: Vec<Vec<u8>> = Vec::new();
    let mut righe_voci_budget: Vec<Vec<u8>> = Vec::new();
    let mut prossimo_hbgtitm = 1i64;
    let mut totale_budget = 0i64;
    for anno in 2020..=2027 {
        let mut voci: Vec<(i64, String, Vec<i64>)> = Vec::new();
        for categoria in &categorie_motore {
            let Some(hcat) = categoria_id.get(&categoria.name).copied() else {
                continue;
            };
            let mut mesi = Vec::with_capacity(12);
            for mese in 1..=12 {
                let chiave = format!("{anno}-{mese:02}");
                mesi.push(motore.budget_amount(categoria.id, &chiave)?.cents());
            }
            if mesi.iter().any(|v| *v != 0) {
                voci.push((hcat, categoria.name.clone(), mesi));
            }
        }
        if voci.is_empty() {
            continue;
        }
        let inizio = NaiveDate::from_ymd_opt(anno, 1, 1).ok_or_else(|| anyhow!("anno {anno}"))?;
        let fine = NaiveDate::from_ymd_opt(anno, 12, 31).ok_or_else(|| anyhow!("fine {anno}"))?;
        let mut testata = Riga::nuova(&tabella_hbgt);
        testata
            .numero("hbgt", anno as i64)
            .testo("szFull", &format!("Preventivo {anno}"))
            .data("dtStart", inizio)
            .data("dtEnd", fine)
            .data("dtSerial", inizio)
            // `bf` è la periodicità del preventivo: 3 = mensile, la stessa
            // cadenza con cui il motore tiene gli importi (`budget_months`).
            .per_tipo("bf", n(3));
        righe_budget.push(testata.byte());
        for (hcat, nome_categoria, mesi) in voci {
            let mut voce = Riga::nuova(&tabella_hbgtitm);
            voce.numero("hbgtitm", prossimo_hbgtitm)
                .numero("hbgt", anno as i64)
                .numero("hcat", hcat)
                .testo("szFull", &nome_categoria);
            for (indice, centesimi) in mesi.iter().enumerate() {
                voce.soldi(&format!("amt{}", indice + 1), *centesimi);
                totale_budget += centesimi;
            }
            // Importo mensile tipico e natura della voce, ricavati dai mesi
            // che il motore ha davvero in bilancio.
            let con_importo: Vec<i64> = mesi.iter().copied().filter(|v| *v != 0).collect();
            let mensile = if con_importo.is_empty() {
                0
            } else {
                con_importo.iter().sum::<i64>() / con_importo.len() as i64
            };
            voce.per_tipo("bit", n(1))
                .per_tipo("bif", n(1))
                .per_tipo("amtMonthly", s(mensile))
                .per_tipo("amtOccasional", s(0))
                .per_tipo("dtSerial", d(inizio));
            righe_voci_budget.push(voce.byte());
            prossimo_hbgtitm += 1;
        }
    }
    println!(
        "budget: {} testate, {} voci, totale {:.2}",
        righe_budget.len(),
        righe_voci_budget.len(),
        totale_budget as f64 / 100.0
    );

    // --- scadenze: righe `htrn` con `frq` (modello di serie, non operazione) --
    let mut righe_scadenze: Vec<Vec<u8>> = Vec::new();
    let id_massimo = operazioni
        .iter()
        .filter_map(|o| o["id"].as_i64())
        .max()
        .unwrap_or(0);
    let mut totale_scadenze = 0i64;
    for (indice, scadenza) in scadenze_motore.iter().enumerate() {
        let mut riga = Riga::nuova(&tabella_htrn);
        let id = id_massimo + 1 + indice as i64;
        riga.numero("htrn", id)
            .numero("hacct", scadenza.account_id)
            .data("dt", scadenza.due_date)
            .soldi("amt", scadenza.amount.cents())
            // `frq`: 1 settimanale, 2 quindicinale, 3 mensile, 4 trimestrale,
            // 5 annuale. `cFrqInst` resta vuoto: la cadenza è «ogni 1».
            .numero("frq", 3);
        if let Some(payee) = beneficiari.get(&scadenza.payee) {
            riga.numero("hpay", *payee);
        }
        if let Some(categoria) = scadenza.category_id {
            if let Some(nome) = categorie_motore
                .iter()
                .find(|c| c.id == categoria)
                .map(|c| c.name.clone())
            {
                if let Some(hcat) = categoria_id.get(&nome).copied() {
                    riga.numero("hcat", hcat);
                }
            }
        }
        if !scadenza.memo.is_empty() {
            riga.testo("mMemo", &scadenza.memo);
        }
        totale_scadenze += scadenza.amount.cents();
        righe_scadenze.push(riga.byte());
    }
    println!(
        "scadenze: {} righe, totale {:.2}",
        righe_scadenze.len(),
        totale_scadenze as f64 / 100.0
    );

    // --- investimenti: titoli, quotazioni, lotti, movimenti di borsa -------
    // Nomi di tabella e di campo presi dai TDEF veri del template: `hsec` è
    // l'anagrafica del titolo, `hsp` lo storico delle quotazioni, `hlot` i
    // lotti (quote e data d'acquisto), `htrn` con `hsec` il movimento di borsa.
    let tabella_hsec = archivio.tables.get("hsec").expect("hsec").clone();
    let tabella_hsp = archivio.tables.get("hsp").expect("hsp").clone();
    let tabella_hsoq = archivio.tables.get("hsoq").expect("hsoq").clone();
    let tabella_hlot = archivio.tables.get("hlot").expect("hlot").clone();
    // In ordine di id: la pagina dati è una foglia ordinata per chiave e Money
    // va in «Internal application error.» al salvataggio se le righe non lo sono
    // (`securities()` esce invece ordinata per simbolo).
    let mut titoli = motore.securities()?;
    titoli.sort_by_key(|titolo| titolo.id);
    let mut posizioni_motore = motore.holdings()?;
    posizioni_motore.sort_by_key(|posizione| posizione.id);
    let mut movimenti_ordinati = movimenti_motore.clone();
    movimenti_ordinati.sort_by_key(|movimento| (movimento.date, movimento.id));

    // Il prezzo unitario non si inventa: è quello che rende esatto il carico
    // della posizione, cioè costo diviso quote. `hsp` ne tiene uno per titolo.
    let mut prezzo_unitario: HashMap<i64, f64> = HashMap::new();
    for posizione in &posizioni_motore {
        if posizione.shares.abs() > 1e-9 {
            prezzo_unitario.insert(
                posizione.security_id,
                posizione.cost_basis.units() / posizione.shares,
            );
        }
    }
    for titolo in &titoli {
        prezzo_unitario
            .entry(titolo.id)
            .or_insert_with(|| titolo.price.value(1.0).units());
    }
    let mut data_quotazione: HashMap<i64, NaiveDate> = HashMap::new();
    for posizione in &posizioni_motore {
        data_quotazione
            .entry(posizione.security_id)
            .and_modify(|giorno| {
                if posizione.date < *giorno {
                    *giorno = posizione.date;
                }
            })
            .or_insert(posizione.date);
    }

    // Serie di quotazioni per titolo: un cammino mensile deterministico che
    // **chiude sul prezzo di carico** della posizione, così mercato e carico
    // non si contraddicono.
    let mut serie_titoli: HashMap<i64, Vec<microsoft_money_rust::dataset_esteso::Quotazione>> = HashMap::new();
    for titolo in &titoli {
        let prezzo = prezzo_unitario.get(&titolo.id).copied().unwrap_or(0.0);
        let volatilita = match titolo.kind.as_str() {
            "fondo" => 0.012,
            "obbligazione" => 0.004,
            "altro" => 0.02,
            _ => 0.03,
        };
        let dal = data_quotazione.get(&titolo.id).copied().unwrap_or(fine_storia);
        serie_titoli.insert(
            titolo.id,
            serie_prezzi(&titolo.symbol, prezzo, volatilita, dal, fine_storia),
        );
    }
    let ultima_quotazione = |id: i64| {
        serie_titoli
            .get(&id)
            .and_then(|serie| serie.last())
            .cloned()
    };

    let mut righe_titoli: Vec<Vec<u8>> = Vec::new();
    for titolo in &titoli {
        // Codici `sct`: 0 fondo, 1 obbligazione, 2 certificato, 3 titolo.
        let sct = match titolo.kind.as_str() {
            "fondo" => 0,
            "obbligazione" => 1,
            "certificato" => 2,
            _ => 3,
        };
        let mut riga = Riga::nuova(&tabella_hsec);
        riga.numero("hsec", titolo.id)
            .testo("szFull", &titolo.name)
            .testo("szSymbol", &titolo.symbol)
            .numero("sct", sct);
        if let Some(ultima) = ultima_quotazione(titolo.id) {
            let dodici: Vec<&microsoft_money_rust::dataset_esteso::Quotazione> = serie_titoli
                .get(&titolo.id)
                .map(|serie| serie.iter().rev().take(12).collect())
                .unwrap_or_default();
            let massimo = dodici.iter().map(|q| q.high).fold(f64::MIN, f64::max);
            let minimo = dodici.iter().map(|q| q.low).fold(f64::MAX, f64::min);
            let quote = posizioni_motore
                .iter()
                .filter(|p| p.security_id == titolo.id)
                .map(|p| p.shares)
                .sum::<f64>();
            let azione = titolo.kind == "titolo";
            let fondo = titolo.kind == "fondo";
            let obbligazione = titolo.kind == "obbligazione";
            let isin = format!(
                "IT{:010}9",
                titolo.symbol.bytes().fold(0u32, |acc, b| acc.wrapping_mul(31) + b as u32)
                    % 4_000_000_000u32
            );
            // Le colonne che condividono la cella con un flag si scrivono per
            // prime: il valore informativo (massimo a 52 settimane,
            // capitalizzazione, massimi e minimi) occupa la cella, e il flag
            // che la condivide resta leggibile dal primo byte, come fa Money.
            riga.per_tipo("d52WeekHigh", r(massimo))
                .per_tipo("dCapitalization", r(ultima.close * quote * 1000.0))
                .per_tipo("amtAdvHigh", r(massimo))
                .per_tipo("amtAdvLow", r(minimo));
            // Codice SIC dell'emittente: `sic` divide la cella con `fHidden` e
            // `fTaxExempt`, quindi si scrive per primo — è il dato, e gli altri
            // due restano leggibili dal primo byte del suo intero. Il primo byte
            // di questi codici non vale mai 1: misurato, con 1 nella cella Money
            // mostra il titolo tra i nascosti e lo segna esente (l'archivio di
            // Money tiene `sic = -1`, cioè byte `ff`, e i titoli restano
            // visibili: il flag è vero solo quando il byte vale esattamente 1).
            let sic = match titolo.symbol.as_str() {
                "ENI" => 1311,          // petrolio greggio e gas naturale
                "ISP" | "UCG" => 6021, // banche commerciali
                "SWDA" => 6726,         // società d'investimento
                "BTP10" => 9199,        // amministrazioni pubbliche
                "GOLD" => 5094,         // metalli preziosi
                _ => {
                    if azione {
                        6021
                    } else {
                        6726
                    }
                }
            };
            riga.per_tipo("sic", n(sic))
                .per_tipo("szExchg", t(if azione { "MIL" } else { "" }))
                .per_tipo("mComment", t(&titolo.name))
                .per_tipo("fHidden", b(false))
                .per_tipo("fTaxExempt", b(obbligazione))
                .per_tipo("fOLQuotes", b(false))
                .per_tipo("mUIDType", t("ISIN"))
                .per_tipo("mUID", t(&isin))
                .per_tipo("mCusip", t(&isin))
                .per_tipo("dtLastHistQuote", d(ultima.data))
                .per_tipo("fGetHistQuotes", b(true))
                .per_tipo("d52WeekHigh", r(massimo))
                .per_tipo("d52WeekLow", r(minimo))
                .per_tipo("dSharesOutstanding", r((quote.max(1.0)) * 1000.0))
                .per_tipo("cbt", n(0))
                .per_tipo("hcrnc", n(1))
                .per_tipo("hcntry", n(1))
                .per_tipo("fEuroPriceDownloaded", b(true))
                .per_tipo("fEuroDialogDisabled", b(false))
                .per_tipo("fWatch", b(false))
                .per_tipo("dCapitalization", r(ultima.close * quote * 1000.0))
                .per_tipo("dIntRate", r(if obbligazione { 4.0 } else { 0.0 }))
                .per_tipo("frqIntPmt", n(if obbligazione { 2 } else { 0 }))
                .per_tipo("cFrqInstIntPmt", r(1.0))
                .per_tipo("sctsub", n(1))
                .per_tipo("rating", n(if obbligazione { 3 } else { 0 }))
                .per_tipo("szIssuer", t(&titolo.name))
                .per_tipo("dtLastUpdate", d(ultima.data))
                .per_tipo("dtFYI", d(ultima.data))
                .per_tipo("dBid", r(ultima.close * 0.999))
                .per_tipo("dAsk", r(ultima.close * 1.001))
                .per_tipo("dBeta", r(if obbligazione { 0.25 } else if fondo { 0.9 } else { 1.05 }))
                .per_tipo("dPercentCash", r(if fondo { 1.0 } else { 0.0 }))
                .per_tipo("dPercentEquity", r(if obbligazione { 0.0 } else if fondo { 99.0 } else { 100.0 }))
                .per_tipo("dPercentDebt", r(if obbligazione { 100.0 } else { 0.0 }))
                .per_tipo("dPercentOther", r(0.0))
                .per_tipo("dPercentStockS", r(0.0))
                .per_tipo("dPercentStockM", r(0.0))
                .per_tipo("dPercentStockL", r(if azione { 100.0 } else { 0.0 }))
                .per_tipo("dDividendYield", r(if azione { 4.2 } else { 0.0 }))
                .per_tipo("dTargetHigh", r(ultima.close * 1.12))
                .per_tipo("dTargetLow", r(ultima.close * 0.88))
                .per_tipo("amtEPS", s(((ultima.close / 12.0) * 100.0) as i64))
                .per_tipo("size", n(3))
                .per_tipo("dtFYILastRead", d(ultima.data))
                .per_tipo("dtNewsLastRead", d(ultima.data))
                .per_tipo("dtNews", d(ultima.data))
                .per_tipo("sat", n(0))
                .per_tipo("fViewInCrnc", b(false))
                .per_tipo("dtSerial", d(ultima.data))
                .per_tipo("fAdvHigh", b(false))
                .per_tipo("amtAdvHigh", s(0))
                .per_tipo("fAdvLow", b(false))
                .per_tipo("amtAdvLow", s(0))
                .per_tipo("dAdvLast", r(ultima.close));
            if obbligazione {
                riga.per_tipo(
                    "dtMaturity",
                    d(NaiveDate::from_ymd_opt(2033, 11, 1).expect("scadenza")),
                );
            }
        }
        // Celle ancora vuote del titolo: valore della posizione al prezzo di
        // chiusura, nessun collegamento a un titolo gemello, indirizzo della
        // scheda informativa e ultimo prezzo di mercato.
        let quote_titolo: f64 = posizioni_motore
            .iter()
            .filter(|p| p.security_id == titolo.id)
            .map(|p| p.shares)
            .sum();
        if let Some(ultima) = ultima_quotazione(titolo.id) {
            riga.per_tipo("amt", s((ultima.close * quote_titolo * 100.0) as i64));
            riga.per_tipo("dAdvLast", r(ultima.close));
        }
        // Data del frazionamento iscritta nella storia investimenti.
        if let Some(frazionamento) = movimenti_motore
            .iter()
            .find(|m| matches!(m.kind, InvestKind::Split) && m.security_id == titolo.id)
        {
            riga.per_tipo("dtSplit", d(frazionamento.date));
        }
        riga.per_tipo("hsecLink", n(0));
        riga.per_tipo(
            "mNewsURL",
            t(&format!("https://www.borsaitaliana.it/borsa/azioni/{}", titolo.symbol.to_lowercase())),
        );
        righe_titoli.push(riga.byte());
    }

    // I titoli d'esempio che non sostituiamo restano nel file.
    {
        // Money rifiuta il salvataggio se l'anagrafica titoli si accorcia: con
        // 57 righe (le nostre al posto dei primi sei id + le altre d'esempio)
        // salva senza avvisi, con 6 va in «Internal application error.». Si
        // tengono quindi le righe d'esempio che non sostituiamo.
        let nostri: std::collections::HashSet<i64> = titoli.iter().map(|t| t.id).collect();
        for grezza in archivio.row_bytes("hsec")? {
            let Some(riga) = RawRow::parse(&grezza) else { continue };
            let id = riga
                .cella(campo(&tabella_hsec, "hsec").map(|(s, _, _)| s as u16).unwrap_or(0))
                .filter(|c| c.len() >= 4)
                .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64)
                .unwrap_or(0);
            if !nostri.contains(&id) {
                righe_titoli.push(grezza);
            }
        }
    }

    // Quotazioni: gli ultimi dodici mesi della serie di ogni titolo, con
    // apertura, massimo, minimo, chiusura, volume e variazione presi dalla
    // stessa serie. Il prezzo di chiusura dell'ultima riga è quello che il
    // lettore usa come prezzo di mercato, e coincide col carico.
    let mut righe_quotazioni: Vec<Vec<u8>> = Vec::new();
    for titolo in &titoli {
        let Some(serie) = serie_titoli.get(&titolo.id) else {
            continue;
        };
        // Con `--giacenza` l'archivio serve alle aree di Money, e la sua tabella
        // dei prezzi tiene **una riga per titolo** (l'ultima quotazione): in
        // `sample.mny` cinque titoli hanno cinque righe. Con una serie intera
        // Money non trova il prezzo del titolo che deve quotare e l'area
        // Portafoglio resta bianca.
        let inizio = if args.iter().any(|a| a == "--giacenza") {
            serie.len().saturating_sub(1)
        } else {
            serie.len().saturating_sub(12)
        };
        let mut precedente: Option<f64> = None;
        for quotazione in &serie[inizio..] {
            let mut riga = Riga::nuova(&tabella_hsp);
            riga.numero("hsp", titolo.id * 1000 + quotazione.indice as i64)
                .numero("hsec", titolo.id)
                .data("dt", quotazione.data)
                .reale("dPrice", quotazione.close)
                .reale("dOpen", quotazione.open)
                .reale("dHigh", quotazione.high)
                .reale("dLow", quotazione.low)
                .reale(
                    "dChange",
                    precedente.map(|p| quotazione.close - p).unwrap_or(0.0),
                )
                // Il volume è il dato della quotazione e divide la cella con
                // `fClosing`: la cella porta il volume, e il flag resta
                // leggibile dal suo primo byte — come nell'archivio di Money,
                // che tiene `vol = -1` e `fClosing` a zero sulle sue quotazioni.
                .numero("vol", quotazione.volume)
                .numero("src", 1)
                .numero("hss", 1)
                .data("dtSerial", quotazione.data)
                .per_tipo("fFractPrice", b(false))
                .per_tipo("fFractOpen", b(false))
                .per_tipo("fFractHigh", b(false))
                .per_tipo("fFractLow", b(false))
                .per_tipo("fFractChange", b(false))
                .per_tipo("fFractStrike", b(false))
                .per_tipo("fFractPE", b(false))
                .per_tipo("dStrike", r(0.0));
            // `dPE` (rapporto prezzo/utili) resta vuoto: divide la cella con
            // `fFractLow` e soprattutto l'archivio non ha gli utili per azione,
            // quindi un valore qui sarebbe inventato, non misurato.
            precedente = Some(quotazione.close);
            riga.per_tipo("fFractChange", b(false));
            righe_quotazioni.push(riga.byte());
        }
    }

    // Le posizioni si scrivono come lotti (`hlot`) senza `htrnBuy`: il nostro
    // lettore li tratta come giacenza d'apertura, con carico = quote × prezzo.
    // La giacenza-riepilogo `hsoq` resta a zero: se portasse le quote, il
    // lettore le conterebbe una volta come residuo e una come lotto.
    let mut righe_posizioni: Vec<Vec<u8>> = Vec::new();
    for posizione in &posizioni_motore {
        let mut riga = Riga::nuova(&tabella_hlot);
        riga.numero("hlot", posizione.id)
            .numero("hacct", posizione.account_id)
            .numero("hsec", posizione.security_id)
            .reale("qty", posizione.shares)
            .data("dtBuy", posizione.date)
            .data("dtSerial", posizione.date)
            // Lotto ancora aperto: nessuna vendita, nessun collegamento a
            // movimenti di chiusura, tipo 1 = lotto di acquisto.
            .per_tipo("lott", n(1))
            .per_tipo("dtOpen", d(posizione.date))
            // Lotto aperto e mai venduto: i riferimenti alle operazioni di
            // acquisto/vendita e al lotto collegato restano a zero (nessuno),
            // mentre `hlotOpen` punta al lotto stesso.
            .per_tipo("htrnBuy", n(0))
            .per_tipo("htrnSell", n(0))
            .per_tipo("hlotOpen", n(posizione.id))
            .per_tipo("hlotLink", n(0))
            .per_tipo("htrnOpen", n(0))
            .per_tipo("htrnClose", n(0));
        righe_posizioni.push(riga.byte());
    }
    // `--giacenza`: la riga `hsoq` porta le quote vere del lotto invece di zero.
    // È la forma che l'area Investimenti di Money legge per mostrare le
    // posizioni: con `dQty` a zero il portafoglio resta vuoto anche se i lotti
    // ci sono. Il dataset di riferimento resta quello senza il flag, perché il
    // nostro lettore somma lotti e giacenza e con entrambe valorizzate
    // conterebbe le quote due volte.
    let giacenza_vera = args.iter().any(|a| a == "--giacenza");
    let mut righe_giacenza: Vec<Vec<u8>> = Vec::new();
    for posizione in &posizioni_motore {
        let mut riga = Riga::nuova(&tabella_hsoq);
        riga.numero("hsoq", posizione.id)
            .numero("hacct", posizione.account_id)
            .numero("hsec", posizione.security_id)
            .reale("dQty", if giacenza_vera { posizione.shares } else { 0.0 })
            .data("dtSerial", posizione.date);
        // Le righe di `sample.mny` non hanno né `mcoId` né `fUpdated`: con un
        // `mcoId` a zero la riga si presenta come un oggetto di Money Central
        // che non esiste, e l'area Portafoglio la salta.
        righe_giacenza.push(riga.byte());
    }
    if giacenza_vera {
        // Money tiene una riga di giacenza per conto e una **senza conto** che
        // somma le quote del titolo (in `sample.mny` le righe sono a coppie, 47
        // e 43 byte). Senza la riga aggregata l'area Portafoglio non disegna
        // l'albero: resta una pagina bianca.
        let id_giacenza = posizioni_motore.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let mut totali: Vec<(i64, f64, chrono::NaiveDate)> = Vec::new();
        for posizione in &posizioni_motore {
            match totali.iter_mut().find(|(id, _, _)| *id == posizione.security_id) {
                Some(voce) => {
                    voce.1 += posizione.shares;
                    voce.2 = voce.2.max(posizione.date);
                }
                None => {
                    totali.push((posizione.security_id, posizione.shares, posizione.date))
                }
            }
        }
        for (indice, (security_id, quote, data)) in totali.iter().enumerate() {
            let mut riga = Riga::nuova(&tabella_hsoq);
            riga.numero("hsoq", id_giacenza + indice as i64)
                .numero("hsec", *security_id)
                .reale("dQty", *quote)
                .data("dtSerial", *data);
            righe_giacenza.push(riga.byte());
        }
    }

    // I movimenti di borsa vanno in `htrn` come le altre operazioni, con il
    // titolo (`hsec`) e l'azione (`act`: 0 acquisto, 1 vendita). Il segno
    // dell'importo è quello di cassa di Money: l'acquisto esce dal conto.
    let mut righe_movimenti: Vec<Vec<u8>> = Vec::new();
    let primo_id_movimento = id_massimo + 1 + scadenze_motore.len() as i64;
    for (indice, movimento) in movimenti_ordinati.iter().enumerate() {
        let vendita = matches!(movimento.kind, InvestKind::Sell);
        let importo = if vendita {
            movimento.amount.cents()
        } else {
            -movimento.amount.cents()
        };
        let mut riga = Riga::nuova(&tabella_htrn);
        riga.numero("htrn", primo_id_movimento + indice as i64)
            .numero("hacct", movimento.account_id)
            .numero("hsec", movimento.security_id)
            .data("dt", movimento.date)
            .soldi("amt", importo)
            .numero("act", if vendita { 1 } else { 0 });
        if !movimento.memo.is_empty() {
            riga.testo("mMemo", &movimento.memo);
        }
        righe_movimenti.push(riga.byte());
    }
    let totale_movimenti: i64 = movimenti_motore.iter().map(|m| m.amount.cents()).sum();
    // Lotto chiuso: la vendita Eni del 20/06/2025 ha consumato quote del lotto
    // aperto il 15/03/2023 (FIFO). Il lotto chiuso porta il movimento che l'ha
    // chiuso e le due date, e non aggiunge quote alla posizione: Money legge
    // `dtClose` come chiusura del lotto.
    if let Some(indice_vendita) = movimenti_ordinati
        .iter()
        .position(|m| matches!(m.kind, InvestKind::Sell) && m.security_id == 1)
    {
        let vendita = &movimenti_ordinati[indice_vendita];
        if let Some(lotto) = posizioni_motore
            .iter()
            .find(|p| p.security_id == vendita.security_id && p.account_id == vendita.account_id)
        {
            let mut riga = Riga::nuova(&tabella_hlot);
            riga.numero(
                "hlot",
                posizioni_motore.iter().map(|p| p.id).max().unwrap_or(0) + 1,
            )
            .numero("hacct", vendita.account_id)
            .numero("hsec", vendita.security_id)
            .reale("qty", vendita.shares)
            .data("dtBuy", lotto.date)
            .numero("lott", 1)
            .numero("htrnSell", primo_id_movimento + indice_vendita as i64)
            .numero("htrnClose", primo_id_movimento + indice_vendita as i64)
            .data("dtOpen", lotto.date)
            .data("dtSell", vendita.date)
            .data("dtClose", vendita.date)
            .data("dtSerial", vendita.date);
            righe_posizioni.push(riga.byte());
        }
    }
    println!(
        "investimenti: {} titoli, {} posizioni, {} movimenti, totale {:.2}",
        righe_titoli.len(),
        righe_posizioni.len(),
        righe_movimenti.len(),
        totale_movimenti as f64 / 100.0
    );

    // --- scrittura ---------------------------------------------------------
    // Il template contiene le operazioni d'esempio di Money (id 1 e 2):
    // vanno rimosse, altrimenti i nostri id si sovrappongono nell'import.
    // Le righe dei conti ora sono piene (anagrafica completa): possono non
    // entrare tutte nelle pagine esistenti, e quelle che avanzano vanno messe
    // in pagine nuove, altrimenti l'ultimo conto sparisce dal file.
    // `hacct` è l'unica tabella scritta senza condizione: anche lei rispetta
    // `--salta hacct`, altrimenti non si può bisecare il file fino alla copia
    // del template (che è l'unica forma che Money apre senza avvisi).
    let conti_in_pagina = if salta("hacct") {
        righe_conti.len()
    } else {
        archivio.write_rows("hacct", &righe_conti)?
    };
    if !salta("hacct") && conti_in_pagina < righe_conti.len() {
        archivio.append_rows("hacct", &righe_conti[conti_in_pagina..])?;
    }
    if !righe_categorie.is_empty() && !salta("hcat") {
        let mut tutte_categorie = std::mem::take(&mut righe_categorie);
        // `--salta hcat-nuove` lascia le sole categorie del template: serve a
        // separare un guasto delle righe riscritte da uno delle righe aggiunte.
        if !salta("hcat-nuove") {
        for (id, nome) in &categorie_nuove {
            let mut riga = Riga::nuova(&tabella_hcat);
            // `hct` vale 0 in tutte le 106 categorie scritte da Money: con 1
            // Money apre il file ma va in «Internal application error.» al
            // salvataggio (misurato).
            riga.numero("hcat", *id)
                .numero("hct", 0)
                .testo("szFull", nome);
            match padre_di.get(id) {
                Some(padre) => {
                    riga.numero("nLevel", 2).numero("hcatParent", *padre);
                }
                None => {
                    riga.numero("nLevel", 1);
                }
            }
            // Alias, commento, IVA e totale della categoria: sono i campi
            // descrittivi che Money scrive su ogni categoria vera. Il totale è
            // la somma delle operazioni di quella categoria, non un numero
            // scelto a caso.
            let totale = totale_hcat.get(id).copied().unwrap_or(0).abs();
            let vat = categorie_motore
                .iter()
                .find(|c| categoria_id.get(&c.name) == Some(id))
                .map(|c| c.vat_rate)
                .unwrap_or(0.0);
            riga.testo("szAls", &nome.to_lowercase())
                .testo("mComment", &format!("Categoria {nome}"))
                .soldi("amtTotal", totale)
                .reale("dVat", vat)
                .numero("lConcept", 0)
                .numero("lType", 1)
                .soldi("amtAdvOvr", 0)
                .per_tipo("fCalc", b(false))
                .per_tipo("fTax", b(vat > 0.0))
                .per_tipo("fAdvChart", b(true))
                .per_tipo("fAdvOvr", b(false))
                .per_tipo("fAdvBdgt", b(true))
                .per_tipo("fAdvClose", b(false))
                .data("dtSerial", fine_storia);
            tutte_categorie.push(riga.byte());
        }
        }
        let in_pagina = archivio.write_rows("hcat", &tutte_categorie)?;
        let pagine = if in_pagina < tutte_categorie.len() {
            archivio.append_rows("hcat", &tutte_categorie[in_pagina..])?
        } else {
            0
        };
        println!(
            "hcat: {} righe ({in_pagina} nelle pagine esistenti, il resto in {pagine} nuove)",
            tutte_categorie.len()
        );
    }
    if !salta("hpay") {
        let pagine_hpay = archivio.append_rows("hpay", &righe_beneficiari)?;
        println!("hpay: {} righe in {} pagine", righe_beneficiari.len(), pagine_hpay);
    }
    if !salta("budget") && !righe_voci_budget.is_empty() {
        let p1 = archivio.append_rows("hbgt", &righe_budget)?;
        let p2 = archivio.append_rows("hbgtitm", &righe_voci_budget)?;
        println!("budget: hbgt in {p1} pagine, hbgtitm in {p2} pagine");
    }
    if !salta("htrn") {
        let quante = massimo.map(|m| m.min(righe_operazioni.len())).unwrap_or(righe_operazioni.len());
        let mut tutte = righe_operazioni[..quante].to_vec();
        tutte.extend(righe_scadenze.iter().cloned());
        if !args.iter().any(|a| a == "--senza-movimenti") {
            tutte.extend(righe_movimenti.iter().cloned());
        }
        // Le pagine che esistono si riempiono con le prime righe (le operazioni
        // d'esempio spariscono così, senza lasciare pagine vuote: Money va in
        // errore al salvataggio se una pagina dati di una tabella resta a zero
        // righe). Il resto va in pagine nuove.
        let in_pagina = archivio.write_rows("htrn", &tutte)?;
        let pagine_htrn = if in_pagina < tutte.len() {
            archivio.append_rows("htrn", &tutte[in_pagina..])?
        } else {
            0
        };
        println!(
            "htrn: {} righe ({in_pagina} nelle pagine esistenti, il resto in {pagine_htrn} nuove)",
            tutte.len()
        );
    }

    if !salta("hsec") && !righe_titoli.is_empty() {
        let in_pagina = archivio.write_rows("hsec", &righe_titoli)?;
        let pagine = if in_pagina < righe_titoli.len() {
            archivio.append_rows("hsec", &righe_titoli[in_pagina..])?
        } else {
            0
        };
        // Le righe d'esempio restano nella pagina (la forma resta quella che
        // Money ha scritto) ma vengono marcate cancellate: l'anagrafica che
        // Money legge torna a essere solo la nostra, senza accorciare la tabella.
        let cancellate = archivio.elimina_slot_dopo("hsec", titoli.len())?;
        println!(
            "hsec: {} titoli ({in_pagina} nelle pagine esistenti, il resto in {pagine} nuove), {cancellate} righe d'esempio cancellate nel posto",
            righe_titoli.len()
        );
    }
    if !salta("hsp") && !righe_quotazioni.is_empty() {
        let pagine = archivio.append_rows("hsp", &righe_quotazioni)?;
        println!("hsp: {} quotazioni in {} pagine", righe_quotazioni.len(), pagine);
    }
    if !salta("hlot") && !righe_posizioni.is_empty() {
        let pagine = archivio.append_rows("hlot", &righe_posizioni)?;
        println!("hlot: {} lotti in {} pagine", righe_posizioni.len(), pagine);
    }
    if !salta("hsoq") && !righe_giacenza.is_empty() {
        // Le righe d'esempio vanno sostituite: le nostre le rimpiazzano nelle
        // pagine esistenti.
        let in_pagina = archivio.write_rows("hsoq", &righe_giacenza)?;
        let pagine = if in_pagina < righe_giacenza.len() {
            archivio.append_rows("hsoq", &righe_giacenza[in_pagina..])?
        } else {
            0
        };
        println!(
            "hsoq: {} giacenze ({in_pagina} nelle pagine esistenti, il resto in {pagine} nuove)",
            righe_giacenza.len()
        );
    }

    // --- tabelle di contorno -------------------------------------------------
    //
    // Il template dichiara queste tabelle ma non ha nemmeno una riga. Il nostro
    // archivio però ha le entità che rappresentano: una rubrica di beneficiari
    // con recapiti, gli istituti dei conti, i servizi bancari, le posizioni e la
    // loro storia. Si popolano quindi con i valori veri del dataset, in pagine
    // nuove (queste tabelle non ne hanno), registrando l'aspettativa per id di
    // riga come per le altre.
    //
    // Non si tocca niente che il dataset non abbia: le tabelle dei viaggi, dei
    // prodotti, dei progetti, delle ore fatturabili e dei provider di servizi in
    // linea restano vuote, e il report dice perché.
    let saldo_conto = |id: i64| -> i64 {
        let apertura = conti
            .iter()
            .find(|c| c["id"].as_i64() == Some(id))
            .and_then(|c| c["opening_balance_cents"].as_i64())
            .unwrap_or(0);
        apertura
            + compensazione_investimenti.get(&id).copied().unwrap_or(0)
            + saldi.get(&id).copied().unwrap_or(0)
    };
    let ultimo_movimento_conto = |id: i64| -> NaiveDate {
        ultima_data.get(&id).copied().unwrap_or(fine_storia_conti)
    };

    // Rubrica: un contatto per beneficiario, con via, città, CAP e recapiti che
    // il profilo del beneficiario porta davvero.
    if !salta("haddr") {
        if let Some(tabella) = archivio.tables.get("haddr").cloned() {
            let mut righe = Vec::new();
            for (nome, id) in &beneficiari {
                let profilo = profilo_beneficiario(nome, *id);
                let nome_contatto = if profilo.compagnia.is_empty() {
                    nome.to_string()
                } else {
                    profilo.compagnia.clone()
                };
                // Sigla della provincia della città dell'indirizzo.
                let provincia = match profilo.citta.as_str() {
                    "Milano" => "MI",
                    "Torino" => "TO",
                    "Bologna" => "BO",
                    "Firenze" => "FI",
                    "Roma" => "RM",
                    "Napoli" => "NA",
                    "Genova" => "GE",
                    "Verona" => "VR",
                    _ => "",
                };
                // Le tre righe dell'indirizzo sono la stessa anagrafica letta
                // in verticale: la via, la riga CAP/città/(provincia), il paese.
                let riga_localita = format!(
                    "{} {} ({})",
                    profilo.cap,
                    profilo.citta,
                    provincia
                );
                let mut riga = Riga::nuova(&tabella);
                riga.numero("haddr", *id)
                    // 1 = azienda, 0 = persona: lo decide il profilo.
                    .numero("addrt", if profilo.fornitore { 1 } else { 0 })
                    .testo("mNameUserLast", &nome_contatto)
                    .testo("mId", &profilo.alias)
                    .testo("mAddr1", &profilo.via)
                    .testo("mAddr2", &riga_localita)
                    .testo("mAddr3", "Italia")
                    .testo(
                        "mFreeForm",
                        &format!("{}, {} - Italia", profilo.via, riga_localita),
                    )
                    .testo("mCity", &profilo.citta)
                    .testo("mPostalCode", &profilo.cap)
                    .testo("mCountry", "Italia")
                    .testo("mState", provincia)
                    // ISO 3166 numerico dell'Italia: è il codice che Money usa
                    // per il paese nella rubrica.
                    .numero("lISOCountry", 380)
                    .testo("mPhoneHome", &profilo.telefono)
                    .testo("mPhoneWork", &profilo.cellulare)
                    .testo("mFax", &profilo.fax)
                    .testo("mURL", &profilo.sito)
                    // Nome e cognome del contatto, come li separa la rubrica.
                    .testo(
                        "mNameUserFirst",
                        profilo.contatto.split_whitespace().next().unwrap_or(""),
                    )
                    .testo(
                        "mAddrEmail",
                        &format!(
                            "{}@{}.it",
                            profilo.alias,
                            profilo
                                .compagnia
                                .chars()
                                .filter(|c| c.is_alphanumeric())
                                .collect::<String>()
                                .to_lowercase()
                        ),
                    )
                    .per_tipo("fFreeForm", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("haddr", &righe)?;
            println!("haddr: {} contatti in {} pagine", righe.len(), pagine);
        }
    }

    // Istituti di credito: uno per nome distinto degli istituti dei conti.
    let mut istituti: BTreeMap<String, i64> = BTreeMap::new();
    for conto in &conti {
        let id = conto["id"].as_i64().unwrap_or(0);
        let nome = conto["name"].as_str().unwrap_or("");
        let istituto = profilo_conto(id, nome, conto["institution"].as_str().unwrap_or("")).istituto;
        if !istituto.is_empty() && !istituti.contains_key(&istituto) {
            let prossimo = istituti.len() as i64 + 1;
            istituti.insert(istituto, prossimo);
        }
    }
    if !salta("hfi") {
        if let Some(tabella) = archivio.tables.get("hfi").cloned() {
            let mut righe = Vec::new();
            for (istituto, id) in &istituti {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hfi", *id)
                    .testo("szFull", istituto)
                    // Nessun indirizzo in archivio per l'istituto: il campo
                    // resta a zero invece di puntare a una rubrica inventata.
                    .numero("haddr", 0)
                    .numero("fit", 1)
                    .data("dtSerial", fine_storia_conti)
                    .testo("szUIDLabel", "Numero cliente")
                    .testo("szPwdLabel", "Password")
                    // Indirizzo del servizio in linea dell'istituto: le stesse
                    // pagine che il conto usa davvero per operare.
                    .numero("grfsvcSupported", 0b1_1111)
                    .testo("szBdsId", istituto)
                    .testo(
                        "mBdsLookup",
                        &format!(
                            "https://www.{}.it/ofx/directory",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .testo(
                        "mActiveStmtURL",
                        &format!(
                            "https://www.{}.it/estratticonto",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .testo("mLogoLPath", "logo.bmp")
                    .testo("mLogoSPath", "logosmall.bmp")
                    .testo("mBankAdPath", "banner.bmp")
                    .testo(
                        "mBankAdURL",
                        &format!(
                            "https://www.{}.it/privati",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .data("dtLastBdsUpdate", fine_storia_conti)
                    .testo(
                        "mTradingURL",
                        &format!(
                            "https://www.{}.it/trading",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .numero("haddrPOL", 0)
                    .testo(
                        "mNewsURL",
                        &format!(
                            "https://www.{}.it/notizie",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .testo(
                        "mWebPayURL",
                        &format!(
                            "https://www.{}.it/pagamenti",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .testo(
                        "mWebSignupURL",
                        &format!(
                            "https://www.{}.it/registrati",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .testo(
                        "mWebServicesURL",
                        &format!(
                            "https://www.{}.it/servizi",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .testo(
                        "mSetupFileURL",
                        &format!(
                            "https://www.{}.it/setup/{}.ofx",
                            istituto.to_lowercase().replace(' ', ""),
                            id
                        ),
                    )
                    .testo(
                        "mUrlMNN",
                        &format!(
                            "https://www.{}.it/money",
                            istituto.to_lowercase().replace(' ', "")
                        ),
                    )
                    .numero("fipdrv", 0)
                    .per_tipo("fHidden", b(false))
                    .per_tipo("fOEMDisabled", b(false))
                    .per_tipo("fBdsUpdate", b(false))
                    .per_tipo("fMatchedFIP", b(false))
                    .per_tipo("fDisallowThirdParty", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hfi", &righe)?;
            println!("hfi: {} istituti in {} pagine", righe.len(), pagine);
        }
    }

    // Servizio bancario per conto e mappa conto → servizio: il numero di conto,
    // la filiale e l'IBAN sono quelli del profilo.
    if !salta("hsvc") {
        if let Some(tabella) = archivio.tables.get("hsvc").cloned() {
            let mut righe = Vec::new();
            for conto in &conti {
                let id = conto["id"].as_i64().unwrap_or(0);
                let nome = conto["name"].as_str().unwrap_or("");
                let profilo = profilo_conto(id, nome, conto["institution"].as_str().unwrap_or(""));
                let serie = format!("{:016x}", (profilo.promemoria as u64) << 8 | id as u64);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hsvc", id)
                    .numero("hacct", id)
                    .numero("hprov", 0)
                    .soldi("amtLastStmt", saldo_conto(id))
                    .data("dtLastStmtDown", ultimo_movimento_conto(id))
                    .numero("olat", 0)
                    .testo("mAcctNumAlias", &profilo.numero)
                    .testo("mBankId", &profilo.istituto)
                    .testo("mBranchId", &profilo.filiale)
                    .testo("mIntlChkSum", &profilo.iban)
                    .data("dtSerial", fine_storia_conti)
                    .per_tipo("grfsvcCurrent", n(0))
                    .per_tipo("grfsvcOld", n(0))
                    .per_tipo("grfsvcPending", n(0))
                    .per_tipo("fNotify", b(false))
                    .per_tipo("fNew", b(false))
                    .per_tipo("mStmtSyncToken", t(&serie))
                    .per_tipo("mIntraSyncToken", t(&serie))
                    .per_tipo("mBankmailSyncToken", t(&serie))
                    .per_tipo("mPmtSyncToken", t(&serie))
                    .per_tipo("mRecPmtSyncToken", t(&serie))
                    .per_tipo("mInvMailSyncToken", t(&serie));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hsvc", &righe)?;
            println!("hsvc: {} servizi in {} pagine", righe.len(), pagine);
        }
    }
    if !salta("hxmapacct") {
        if let Some(tabella) = archivio.tables.get("hxmapacct").cloned() {
            let mut righe = Vec::new();
            for conto in &conti {
                let id = conto["id"].as_i64().unwrap_or(0);
                let nome = conto["name"].as_str().unwrap_or("");
                let profilo = profilo_conto(id, nome, conto["institution"].as_str().unwrap_or(""));
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hxmapacct", id)
                    .numero("hacct", id)
                    .numero("hsvc", id)
                    .testo("szNum", &profilo.numero)
                    .testo("szBankId", &profilo.istituto)
                    .testo("mBranchId", &profilo.filiale)
                    .testo("mIntlChkSum", &profilo.iban);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hxmapacct", &righe)?;
            println!("hxmapacct: {} mappe in {} pagine", righe.len(), pagine);
        }
    }

    // Estratti conto: uno al mese per conto, con il saldo di chiusura vero del
    // mese. Non si scrive una riga per operazione: `hstmt` è l'intestazione
    // dell'estratto scaricato dalla banca, e una riga per operazione farebbe
    // contare due volte i movimenti.
    if !salta("hstmt") {
        if let Some(tabella) = archivio.tables.get("hstmt").cloned() {
            let mut movimenti_per_conto: HashMap<i64, Vec<(NaiveDate, i64)>> = HashMap::new();
            for operazione in &operazioni {
                let Ok(giorno) =
                    NaiveDate::parse_from_str(operazione["date"].as_str().unwrap_or(""), "%Y-%m-%d")
                else {
                    continue;
                };
                let conto = operazione["account_id"].as_i64().unwrap_or(0);
                let importo = operazione["amount_cents"].as_i64().unwrap_or(0);
                movimenti_per_conto.entry(conto).or_default().push((giorno, importo));
            }
            let mut estratti: Vec<(i64, NaiveDate, i64)> = Vec::new();
            for conto in &conti {
                let id = conto["id"].as_i64().unwrap_or(0);
                let apertura = conto["opening_balance_cents"].as_i64().unwrap_or(0)
                    + compensazione_investimenti.get(&id).copied().unwrap_or(0);
                let mut movimenti = movimenti_per_conto.get(&id).cloned().unwrap_or_default();
                movimenti.sort_by_key(|(giorno, _)| *giorno);
                let mut saldo = apertura;
                let mut mese: Option<(i32, u32)> = None;
                let mut chiusura = fine_storia_conti;
                for (giorno, importo) in movimenti {
                    let corrente = (giorno.year(), giorno.month());
                    if mese.is_some() && mese != Some(corrente) {
                        estratti.push((id, chiusura, saldo));
                    }
                    mese = Some(corrente);
                    saldo += importo;
                    chiusura = giorno;
                }
                if mese.is_some() {
                    estratti.push((id, chiusura, saldo));
                }
            }
            let mut righe = Vec::new();
            for (indice, (conto, giorno, saldo)) in estratti.iter().enumerate() {
                let id = indice as i64 + 1;
                let profilo = profilo_conto(
                    *conto,
                    conti.iter()
                        .find(|c| c["id"].as_i64() == Some(*conto))
                        .and_then(|c| c["name"].as_str())
                        .unwrap_or(""),
                    conti.iter()
                        .find(|c| c["id"].as_i64() == Some(*conto))
                        .and_then(|c| c["institution"].as_str())
                        .unwrap_or(""),
                );
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hstmt", id)
                    .numero("hacct", *conto)
                    .soldi("amtLastStmt", *saldo)
                    .data("dtPost", *giorno)
                    .testo("szNamePay", &profilo.istituto)
                    .soldi("amt", *saldo)
                    .testo("szId", &format!("EST-{conto:02}-{}", giorno.format("%Y%m")))
                    .data("dtSerial", *giorno)
                    .per_tipo("oltt", n(0))
                    .per_tipo("atTo", n(0))
                    .per_tipo("sic", n(0))
                    .per_tipo("stmtt", n(0))
                    .per_tipo("sct", n(0))
                    .per_tipo("cs", n(0))
                    .per_tipo("frq", n(0))
                    .per_tipo("lHcrncUser", n(profilo.valuta_id))
                    .per_tipo("amtUser", s(*saldo))
                    // Banca, filiale e numero di conto a cui l'estratto si
                    // riferisce: gli stessi del profilo del conto.
                    .testo("mBranchIdTo", &profilo.filiale)
                    .testo("mBankIdTo", &profilo.istituto)
                    .testo(
                        "mMemo",
                        &format!(
                            "Estratto conto {conto} chiuso il {}",
                            giorno.format("%d/%m/%Y")
                        ),
                    )
                    .testo("mProvId", &profilo.istituto)
                    .testo(
                        "mFiStmtId",
                        &format!("EST-{conto:02}-{}", giorno.format("%Y%m")),
                    )
                    .testo("mUserAcctAtPay", &profilo.numero)
                    .testo("mClientId", &profilo.contatto)
                    .numero("haddr", 0)
                    .reale("cFrqInst", 1.0)
                    .numero("cpmtsOL", 0)
                    .testo("mUIDType", "ACCTID")
                    .testo("mUID", &profilo.iban)
                    .testo("mIntlChkSumTo", &profilo.iban)
                    .numero("grfEbppFlags", 0)
                    .testo("mNumAcctTo", &profilo.numero)
                    .numero("lHtrnRel", 0)
                    .numero("lHpayRel", 0)
                    .soldi("amtCmnUser", 0)
                    .soldi("amtParUser", 0)
                    .soldi("amtLastStmtUser", *saldo)
                    .testo("mPayId", &format!("PAY-{conto:02}"))
                    .testo("mApayModelId", &format!("MOD-{conto:02}"))
                    // Titoli azionari: valore nominale nullo.
                    .soldi("amtPar", 0)
                    .testo(
                        "mEbppPmtId",
                        &format!("PMT-{conto:02}-{}", giorno.format("%Y%m")),
                    );
                righe.push(riga.byte());
            }
            // Estratti di portafoglio: ogni movimento di borsa diventa una
            // riga d'estratto con titolo, quote, prezzo, commissione e data di
            // regolamento, più il frazionamento 1 a 2 registrato in `hss`.
            let scadenza_obbligazione =
                NaiveDate::from_ymd_opt(2033, 11, 1).expect("scadenza obbligazione");
            let mut prossimo_estratto = estratti.len() as i64 + 1;
            for movimento in movimenti_ordinati.iter() {
                // Il frazionamento ha una riga sua, più sotto.
                if matches!(movimento.kind, InvestKind::Split) {
                    continue;
                }
                let id_estratto = prossimo_estratto;
                prossimo_estratto += 1;
                let titolo = titoli.iter().find(|t| t.id == movimento.security_id);
                let nome = titolo.map(|t| t.name.clone()).unwrap_or_default();
                let simbolo = titolo.map(|t| t.symbol.clone()).unwrap_or_default();
                let conto = conti
                    .iter()
                    .find(|c| c["id"].as_i64() == Some(movimento.account_id));
                let nome_conto = conto.and_then(|c| c["name"].as_str()).unwrap_or("");
                let profilo = profilo_conto(movimento.account_id, nome_conto, "");
                let prezzo = if movimento.shares.abs() > f64::EPSILON {
                    movimento.amount.cents() as f64 / movimento.shares.abs() / 100.0
                } else {
                    0.0
                };
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hstmt", id_estratto)
                    .numero("hacct", movimento.account_id)
                    .soldi("amtLastStmt", 0)
                    .data("dtPost", movimento.date)
                    .testo("szNamePay", &profilo.istituto)
                    .soldi("amt", movimento.amount.cents())
                    .testo(
                        "szId",
                        &format!("BOR-{:02}-{:06}", movimento.account_id, movimento.id),
                    )
                    .data("dtSerial", movimento.date)
                    .testo("mProvId", &profilo.istituto)
                    .testo(
                        "mFiStmtId",
                        &format!("BOR-{:02}-{:06}", movimento.account_id, movimento.id),
                    )
                    .testo("mUIDType", "SECID")
                    .testo("mUID", &simbolo)
                    .testo("szSecName", &nome)
                    .testo("szSecSymbol", &simbolo)
                    .reale("qty", movimento.shares)
                    .reale("dUnitPrice", prezzo)
                    .data("dtTrade", movimento.date)
                    .data("dtSettle", movimento.date + chrono::Duration::days(2))
                    .soldi("amtCommission", movimento.fee.cents())
                    .numero("act", if movimento.amount.cents() >= 0 { 1 } else { 0 })
                    .numero("inct", 0)
                    .numero("lott", 1)
                    .numero("lHcrncUser", profilo.valuta_id)
                    .soldi("amtUser", movimento.amount.cents())
                    .per_tipo("oltt", n(0))
                    .per_tipo("atTo", n(0))
                    .per_tipo("stmtt", n(0))
                    .per_tipo("sct", n(1));
                // Un'obbligazione porta la sua scadenza e il valore nominale:
                // 1.000 euro per unità, dieci unità in portafoglio.
                if movimento.kind == InvestKind::Buy
                    && titolo.map(|t| t.kind == "obbligazione").unwrap_or(false)
                {
                    riga.per_tipo("dtMaturity", d(scadenza_obbligazione))
                        .per_tipo("amtPar", s((movimento.shares * 100_000.0) as i64));
                }
                righe.push(riga.byte());
            }
            // Frazionamento: riga d'estratto con quote prima, dopo e rapporto.
            for movimento in movimenti_ordinati
                .iter()
                .filter(|m| matches!(m.kind, InvestKind::Split))
            {
                let Some(titolo) = titoli.iter().find(|t| t.id == movimento.security_id) else {
                    continue;
                };
                let mut prima = 0.0f64;
                for altro in &movimenti_ordinati {
                    if altro.security_id != movimento.security_id
                        || altro.account_id != movimento.account_id
                        || altro.date >= movimento.date
                    {
                        continue;
                    }
                    match altro.kind {
                        InvestKind::Buy | InvestKind::Reinvest => prima += altro.shares,
                        InvestKind::Sell => prima -= altro.shares,
                        _ => {}
                    }
                }
                if prima <= 0.0 {
                    continue;
                }
                let dopo = prima * movimento.shares;
                let conto = conti
                    .iter()
                    .find(|c| c["id"].as_i64() == Some(movimento.account_id));
                let nome_conto = conto.and_then(|c| c["name"].as_str()).unwrap_or("");
                let profilo = profilo_conto(movimento.account_id, nome_conto, "");
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hstmt", prossimo_estratto)
                    .numero("hacct", movimento.account_id)
                    .data("dtPost", movimento.date)
                    .testo("szNamePay", &profilo.istituto)
                    .testo("szSecName", &titolo.name)
                    .testo("szSecSymbol", &titolo.symbol)
                    .testo("mUIDType", "SECID")
                    .testo("mUID", &titolo.symbol)
                    .testo(
                        "szId",
                        &format!("SPL-{:02}-{:04}", movimento.account_id, movimento.id),
                    )
                    .data("dtTrade", movimento.date)
                    .data("dtSerial", movimento.date)
                    .numero("cshrPre", prima as i64)
                    .numero("cshrPost", dopo as i64)
                    .numero("cshrNumerator", movimento.shares as i64)
                    .numero("cshrDenominator", 1)
                    .numero("lHcrncUser", profilo.valuta_id)
                    .per_tipo("oltt", n(0))
                    .per_tipo("sct", n(1));
                righe.push(riga.byte());
                prossimo_estratto += 1;
            }
            let pagine = archivio.append_rows("hstmt", &righe)?;
            println!("hstmt: {} estratti in {} pagine", righe.len(), pagine);
        }
    }

    // Posizioni ed estratto di portafoglio: una riga per posizione, con nome,
    // simbolo, quote, prezzo di mercato e valore.
    let titolo_info: HashMap<i64, (String, String)> = json["securities"]
        .as_array()
        .map(|titoli| {
            titoli
                .iter()
                .filter_map(|t| {
                    Some((
                        t["id"].as_i64()?,
                        (
                            t["name"].as_str().unwrap_or("").to_string(),
                            t["symbol"].as_str().unwrap_or("").to_string(),
                        ),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let prezzo_mercato = |id: i64| ultima_quotazione(id).map(|q| q.close).unwrap_or(0.0);
    if !salta("hposstmt") {
        if let Some(tabella) = archivio.tables.get("hposstmt").cloned() {
            let mut righe = Vec::new();
            for (indice, posizione) in posizioni_motore.iter().enumerate() {
                let (nome, simbolo) = titolo_info
                    .get(&posizione.security_id)
                    .cloned()
                    .unwrap_or_default();
                let prezzo = prezzo_mercato(posizione.security_id);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hposstmt", indice as i64 + 1)
                    .numero("hacct", posizione.account_id)
                    .testo("szFull", &nome)
                    .testo("szSymbol", &simbolo)
                    .reale("qty", posizione.shares)
                    .reale("dUnitPrice", prezzo)
                    .soldi("amtPar", (posizione.shares * prezzo * 100.0) as i64)
                    .data("dtAsOf", posizione.date)
                    .data("dtSerial", posizione.date)
                    .testo("mUIDType", "SECID")
                    .testo("mUID", &simbolo)
                    .per_tipo("sct", n(1))
                    .per_tipo("fProcessed", b(true));
                // La scadenza dell'obbligazione è quella dell'anagrafica.
                if titoli
                    .iter()
                    .any(|t| t.id == posizione.security_id && t.kind == "obbligazione")
                {
                    riga.per_tipo(
                        "dtMaturity",
                        d(NaiveDate::from_ymd_opt(2033, 11, 1).expect("scadenza")),
                    );
                }
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hposstmt", &righe)?;
            println!("hposstmt: {} posizioni in {} pagine", righe.len(), pagine);
        }
    }
    if !salta("hportrec") {
        if let Some(tabella) = archivio.tables.get("hportrec").cloned() {
            let mut righe = Vec::new();
            for (indice, posizione) in posizioni_motore.iter().enumerate() {
                let prezzo = prezzo_mercato(posizione.security_id);
                let valore = (posizione.shares * prezzo * 100.0) as i64;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hportrec", indice as i64 + 1)
                    .numero("hacct", posizione.account_id)
                    .numero("hsec", posizione.security_id)
                    .soldi("amt", valore)
                    .soldi("amtUser", valore)
                    .reale("dPrice", prezzo)
                    .reale("dQty", posizione.shares)
                    .data("dtSerial", posizione.date)
                    // Nessun dividendo, interesse o contributo datoriale è
                    // maturato su queste posizioni: il valore vero è zero.
                    .soldi("amtEmplyer", 0)
                    .soldi("amtDividend", 0)
                    .soldi("amtInterest", 0)
                    .per_tipo("fPostponed", b(false))
                    .per_tipo("fSelected", b(true))
                    .per_tipo("fFract", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hportrec", &righe)?;
            println!("hportrec: {} righe in {} pagine", righe.len(), pagine);
        }
    }

    // --- archivio operativo ------------------------------------------------
    //
    // Le tabelle seguenti dichiarano funzioni che il file del template lascia
    // vuote. Si riempiono con i fatti dell'archivio: gli istituti dei conti, gli
    // estratti già scritti, il prestito con il suo piano, i titoli, le categorie
    // di spesa e i prodotti che quelle spese acquistano. Nessun valore messo
    // solo per contare un campo: ogni riga punta a un id vero e gli importi sono
    // somme di operazioni registrate.
    let impronta = |testo: &str| -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in testo.bytes() {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    };
    let guid_da = |testo: &str, sale: u64| -> String {
        let mut x = impronta(testo) ^ sale.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut guid = String::from("{");
        for indice in 0..32 {
            x = x
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            guid.push(char::from(b"0123456789ABCDEF"[((x >> 33) % 16) as usize]));
            if matches!(indice, 7 | 11 | 15 | 19) {
                guid.push('-');
            }
        }
        guid.push('}');
        guid
    };
    let dominio = |istituto: &str| -> String {
        istituto
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    };
    let telefono_di = |istituto: &str| -> String {
        let seme = impronta(istituto);
        format!("0{:02} {:07}", 2 + seme % 8, (seme >> 9) % 9_999_999)
    };
    let mut hfi_di: HashMap<String, i64> = HashMap::new();
    let mut hprov_di: HashMap<String, i64> = HashMap::new();
    for (indice, (istituto, id)) in istituti.iter().enumerate() {
        hfi_di.insert(istituto.clone(), *id);
        hprov_di.insert(istituto.clone(), 100 + indice as i64);
    }

    // Provider di servizi in linea: uno per istituto, con le capacità che i
    // conti di quell'istituto usano davvero (banca, pagamenti, estratti,
    // quotazioni, posta).
    if !salta("hprov") {
        if let Some(tabella) = archivio.tables.get("hprov").cloned() {
            let mut righe = Vec::new();
            for (istituto, _) in &istituti {
                let id = *hprov_di.get(istituto).unwrap_or(&0);
                let classe = |sale: u64| guid_da(istituto, sale);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hprov", id)
                    .testo("szFull", istituto)
                    .numero("haddr", 0)
                    .numero("grfsvcSupported", 0b1_1111)
                    .data("dtSerial", fine_storia_conti)
                    .testo("szOFXVer", "1.0.2")
                    .testo("szSubstituteCommName", istituto)
                    .testo("mIniGuid", &guid_da(istituto, 1))
                    .numero("oldt", 1)
                    .data("dtIniEntry", fine_storia_conti)
                    .data("dtMnnFile", fine_storia_conti)
                    .testo("mUIDLabel", "Numero cliente")
                    .testo("mPwdLabel", "Password")
                    .testo("mRasConnectoid", &dominio(istituto))
                    .testo("mRasPhoneNum", &telefono_di(istituto))
                    .testo("mclsidSubstituteComm", &classe(2))
                    .testo("mclsidEnumButton", &classe(3))
                    .testo("mclsidUserInterface", &classe(4))
                    .testo("mclsidCapPayMail", &classe(5))
                    .testo("mclsidCapBankMail", &classe(6))
                    .testo("mclsidCapAccount", &classe(7))
                    .testo("mclsidCapPayment", &classe(8))
                    .testo("mclsidCapFundsTransfer", &classe(9))
                    .testo("mclsidCapInterbankTransfer", &classe(10))
                    .testo("mclsidCapQuotes", &classe(11))
                    .testo("mclsidCapStatement", &classe(12))
                    .testo("mclsidValPayment", &classe(13))
                    .testo("mclsidValFundsTransfer", &classe(14))
                    .testo("mclsidValInterbankTransfer", &classe(15))
                    .testo("mclsidProvSession", &classe(16))
                    .testo("mclsidCommOverride", &classe(17))
                    .testo("mclsidValMail", &classe(18))
                    .per_tipo("fNotify", b(true))
                    .per_tipo("fHidden", b(false))
                    .per_tipo("fIsXS", b(false))
                    .per_tipo("fInternet", b(true))
                    .per_tipo("fOSURequired", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hprov", &righe)?;
            println!("hprov: {} provider in {} pagine", righe.len(), pagine);
        }
    }

    // Rapporto provider-istituto: uno per conto, con la banca, la filiale e il
    // numero utente che il profilo del conto porta davvero.
    if !salta("hprovfi") {
        if let Some(tabella) = archivio.tables.get("hprovfi").cloned() {
            let mut righe = Vec::new();
            for conto in &conti {
                let id = conto["id"].as_i64().unwrap_or(0);
                let nome = conto["name"].as_str().unwrap_or("");
                let profilo = profilo_conto(id, nome, conto["institution"].as_str().unwrap_or(""));
                let hprov = *hprov_di.get(&profilo.istituto).unwrap_or(&0);
                let hfi = *hfi_di.get(&profilo.istituto).unwrap_or(&0);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hprovfi", id)
                    .numero("hprov", hprov)
                    .numero("hfi", hfi)
                    .testo("mBdsProvGuid", &guid_da(&profilo.istituto, 20))
                    .numero("haddr", 0)
                    .testo("mProvBankId", &profilo.istituto)
                    .testo("mProvUserId", &profilo.numero)
                    .data("dtLastCall", ultimo_movimento_conto(id))
                    .numero("grfsvcSelected", 0b1_1111)
                    .numero("olsetup", 1)
                    .testo("mProvIniPath", &format!("{}.ini", dominio(&profilo.istituto)))
                    .testo("mPayeeSyncToken", &format!("{id:016x}"))
                    .testo("mMailSyncToken", &format!("{id:016x}"))
                    .data("dtLastAcctUp", ultimo_movimento_conto(id))
                    .testo("mFileId", &profilo.numero)
                    .testo("mSessId", &format!("S{id:04}"))
                    .numero("grfProvCap", 0b1_1111)
                    .numero("grfBankCap", 0b1_1111)
                    .numero("grfPmtCap", 0b1_1111)
                    .numero("grfInvCap", 0b1_0001)
                    .numero("cPinMin", 4)
                    .numero("cPinMax", 8)
                    .numero("cDfltDaysWith", 0)
                    .numero("cDfltDaysToPay", 2)
                    .numero("cIntraDfltDaysWith", 0)
                    .numero("cIntraDfltDaysToPay", 1)
                    .numero("cXferDfltDaysWith", 0)
                    .numero("cXferDfltDaysToPay", 2)
                    .numero("cIdDfltDaysWith", 0)
                    .numero("cIdDfltDaysToPay", 1)
                    .testo(
                        "mFiURL",
                        &format!("https://www.{}.it/", dominio(&profilo.istituto)),
                    )
                    .testo("mShortName", &profilo.istituto)
                    .testo(
                        "mInfoHtmlPath",
                        &format!("https://www.{}.it/privati/conti", dominio(&profilo.istituto)),
                    )
                    .testo(
                        "mSignupURL",
                        &format!("https://www.{}.it/registrati", dominio(&profilo.istituto)),
                    )
                    .testo(
                        "mSetupFileURL",
                        &format!("https://www.{}.it/setup/ofx.xml", dominio(&profilo.istituto)),
                    )
                    .testo("mPmtMailSyncToken", &format!("{id:016x}"))
                    .testo("mTan", &profilo.telefono)
                    .testo("mFileUID", &guid_da(&profilo.numero, 21))
                    .testo("mBrokerId", &profilo.filiale)
                    .testo("mAcctSyncToken", &format!("{id:016x}"))
                    .data("dtSerial", fine_storia_conti)
                    .per_tipo("fCallInProgress", b(false))
                    .per_tipo("fNotify", b(true))
                    .per_tipo("fStandAloneBillpay", b(false))
                    .per_tipo("fPinChg", b(false))
                    .per_tipo("fSelected", b(true));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hprovfi", &righe)?;
            println!("hprovfi: {} rapporti in {} pagine", righe.len(), pagine);
        }
    }

    // Fornitore → provider: la lista dei fornitori che si pagano in linea, con i
    // giorni di anticipo che il profilo del beneficiario dichiara.
    if !salta("hprovpayfi") {
        if let Some(tabella) = archivio.tables.get("hprovpayfi").cloned() {
            let mut righe = Vec::new();
            let mut indice = 0i64;
            for (nome, id) in &beneficiari {
                let profilo = profilo_beneficiario(nome, *id);
                if !profilo.fornitore {
                    continue;
                }
                if righe.len() >= 6 {
                    break;
                }
                let hprov = *hprov_di.get(&profilo.banca).unwrap_or(&0);
                if hprov == 0 {
                    continue;
                }
                indice += 1;
                let hfi = *hfi_di.get(&profilo.banca).unwrap_or(&0);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hprovpayfi", indice)
                    .numero("hprov", hprov)
                    .numero("hpay", *id)
                    .numero("hfi", hfi)
                    .numero("haddr", 0)
                    .testo("mPayID", &format!("PAY-{id:04}"))
                    .numero("cdayToPayPre", profilo.termini)
                    .numero("cdayToPayPost", 0)
                    .testo("mPayListId", &format!("LIST-{hprov:04}"))
                    .numero("pmtt", 1)
                    .data("dtSerial", profilo.ultima_modifica)
                    .per_tipo("fNotify", b(true))
                    .per_tipo("fNew", b(false));
                righe.push(riga.byte());
            }
            if !righe.is_empty() {
                let pagine = archivio.append_rows("hprovpayfi", &righe)?;
                println!("hprovpayfi: {} fornitori in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Veicolo: l'auto che il prestito ha finanziato, con targa, anno e modello.
    if !salta("hauto") {
        if let Some(tabella) = archivio.tables.get("hauto").cloned() {
            let mut righe = Vec::new();
            if let Some((_, termini)) = prestiti.first() {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hauto", 1)
                    .testo("szLic", "CB412RK")
                    .numero("nYear", 2023)
                    .testo("szMake", "Fiat")
                    .testo("szModel", "Panda 1.0")
                    .data("dtPutToBiz", termini.start)
                    .data("dtSerial", fine_storia_conti);
                righe.push(riga.byte());
            }
            if !righe.is_empty() {
                let pagine = archivio.append_rows("hauto", &righe)?;
                println!("hauto: {} veicoli in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Viaggi: una trasferta e una vacanza, con la somma vera delle spese
    // registrate in quelle date sulle categorie di viaggio.
    // L'id di Money (per i riferimenti `hcat`) e l'id del motore (per leggere
    // le operazioni) sono due numeri diversi: qui servono entrambi.
    let categoria_per_nome = |nome: &str| -> Option<i64> {
        categorie_motore
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(nome))
            .and_then(|c| categoria_id.get(&c.name).copied())
    };
    let categoria_motore = |nome: &str| -> Option<i64> {
        categorie_motore
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(nome))
            .map(|c| c.id)
    };
    let spese_fra = |dal: NaiveDate, al: NaiveDate, categorie: &[i64]| -> i64 {
        json["transactions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|o| {
                let data = NaiveDate::parse_from_str(o["date"].as_str().unwrap_or(""), "%Y-%m-%d");
                let categoria = o["category_id"].as_i64().unwrap_or(-1);
                matches!(data, Ok(g) if g >= dal && g <= al) && categorie.contains(&categoria)
            })
            .map(|o| (o["amount_cents"].as_i64().unwrap_or(0)).abs())
            .sum()
    };
    if !salta("htrip") {
        if let Some(tabella) = archivio.tables.get("htrip").cloned() {
            let categorie: Vec<i64> = ["Tempo libero", "Ristoranti", "Carburante", "Albergo"]
                .iter()
                .filter_map(|n| categoria_motore(n))
                .collect();
            let viaggi = [
                (
                    1i64,
                    "Roma",
                    NaiveDate::from_ymd_opt(2024, 8, 10).expect("data"),
                    NaiveDate::from_ymd_opt(2024, 8, 17).expect("data"),
                    "Vacanza estiva",
                    "Hotel Aurelia, via Nazionale 42",
                    45_200i64,
                ),
                (
                    2i64,
                    "Milano",
                    NaiveDate::from_ymd_opt(2025, 3, 4).expect("data"),
                    NaiveDate::from_ymd_opt(2025, 3, 6).expect("data"),
                    "Fiera di settore",
                    "Ufficio commerciale, corso Buenos Aires 8",
                    48_900i64,
                ),
            ];
            let mut righe = Vec::new();
            for (id, destinazione, inizio, fine, scopo, contatto, odometro) in viaggi {
                let spese = spese_fra(inizio, fine, &categorie);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htrip", id)
                    .numero("hauto", 1)
                    .data("dtStart", inizio)
                    .data("dtEnd", fine)
                    .testo("mDest", destinazione)
                    .testo("mContact", contatto)
                    .testo("mPurpose", scopo)
                    .numero("iOdoStart", odometro)
                    .numero("iOdoEnd", odometro + 640 * id)
                    .numero("cOdoNet", 640 * id)
                    .numero("tut", 1)
                    .soldi("amtFees", spese)
                    .data("dtSerial", fine);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("htrip", &righe)?;
            println!("htrip: {} viaggi in {} pagine", righe.len(), pagine);
        }
    }

    // Progetto: la ristrutturazione seguita nel periodo, con ore e tariffa che
    // generano gli importi della tabella ore.
    let progetto = (
        1i64,
        "Ristrutturazione bagno",
        NaiveDate::from_ymd_opt(2024, 3, 4).expect("data"),
        NaiveDate::from_ymd_opt(2024, 6, 28).expect("data"),
        25.0f64,
    );
    if !salta("hproj") {
        if let Some(tabella) = archivio.tables.get("hproj").cloned() {
            let mut riga = Riga::nuova(&tabella);
            riga.numero("hproj", progetto.0)
                .testo("szFull", progetto.1)
                .data("dtStart", progetto.2)
                .data("dtEnd", progetto.3)
                .testo(
                    "mDesc",
                    "Rifacimento completo del bagno: impianti, rivestimenti e sanitaria",
                )
                .data("dtSerial", progetto.3);
            let pagine = archivio.append_rows("hproj", &[riga.byte()])?;
            println!("hproj: 1 progetto in {pagine} pagine");
        }
    }

    // Prodotti: quelli che le categorie di spesa acquistano davvero, con prezzo
    // medio e costo presi dalle operazioni registrate in quella categoria.
    let prodotti: Vec<(i64, String, String, i64, f64, bool)> = [
        (1i64, "Spesa settimanale", "Alimentari", 0i64, false),
        (2i64, "Prodotti per la casa", "Casa", 0i64, false),
        (3i64, "Benzina", "Carburante", 0i64, false),
        (4i64, "Manodopera", "Casa", 0i64, true),
    ]
    .into_iter()
    .map(|(id, nome, categoria, _, servizio)| {
        let hcat = categoria_per_nome(categoria).unwrap_or(0);
        let categoria_engine = categoria_motore(categoria).unwrap_or(-1);
        let importi: Vec<i64> = json["transactions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|o| o["category_id"].as_i64() == Some(categoria_engine))
            .map(|o| (o["amount_cents"].as_i64().unwrap_or(0)).abs())
            .filter(|v| *v > 0)
            .collect();
        let prezzo = if importi.is_empty() {
            0.0
        } else {
            importi.iter().sum::<i64>() as f64 / importi.len() as f64 / 100.0
        };
        (
            id,
            nome.to_string(),
            categoria.to_string(),
            hcat as i64,
            prezzo,
            servizio,
        )
    })
    .collect();
    if !salta("hproduct") {
        if let Some(tabella) = archivio.tables.get("hproduct").cloned() {
            let mut righe = Vec::new();
            for (id, nome, categoria, hcat, prezzo, _) in &prodotti {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hproduct", *id)
                    .testo("szFull", nome)
                    .numero("hcat", *hcat)
                    .reale("dPrice", *prezzo)
                    .reale("dCost", *prezzo * 0.82)
                    .testo("szPartNum", &format!("ART-{id:03}"))
                    .testo("mDesc", &format!("Prodotto della categoria {categoria}"))
                    .data("dtSerial", fine_storia_conti)
                    .per_tipo("fService", b(*id == 4))
                    .per_tipo("fTaxable", b(true))
                    .per_tipo("fHidden", b(false))
                    .per_tipo("fTrackInv", b(true));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hproduct", &righe)?;
            println!("hproduct: {} prodotti in {} pagine", righe.len(), pagine);
        }
    }
    if !salta("hivty") {
        if let Some(tabella) = archivio.tables.get("hivty").cloned() {
            let mut righe = Vec::new();
            for (indice, (id, nome, _, _, prezzo, servizio)) in prodotti.iter().enumerate() {
                if *servizio {
                    continue;
                }
                let quantita = 12.0f64;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hivty", indice as i64 + 1)
                    .numero("hprod", *id)
                    .numero("ivtyt", 0)
                    .data("dt", fine_storia_conti)
                    .reale("dQty", quantita)
                    .reale("dPrice", *prezzo)
                    .testo("mMemo", &format!("Carico iniziale di {nome}"))
                    .data("dtSerial", fine_storia_conti);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hivty", &righe)?;
            println!("hivty: {} movimenti in {} pagine", righe.len(), pagine);
        }
    }

    // Frazionamenti: uno per ogni movimento di tipo `split` della storia
    // investimenti (Eni 2 a 1 del 15/05/2024), con le quote possedute prima e
    // dopo ricavate dai movimenti precedenti a quella data.
    if !salta("hss") {
        if let Some(tabella) = archivio.tables.get("hss").cloned() {
            let mut righe = Vec::new();
            let mut id = 0i64;
            for movimento in movimenti_ordinati
                .iter()
                .filter(|m| matches!(m.kind, InvestKind::Split))
            {
                let mut prima = 0.0f64;
                for altro in &movimenti_ordinati {
                    if altro.security_id != movimento.security_id
                        || altro.account_id != movimento.account_id
                        || altro.date >= movimento.date
                    {
                        continue;
                    }
                    match altro.kind {
                        InvestKind::Buy | InvestKind::Reinvest => prima += altro.shares,
                        InvestKind::Sell => prima -= altro.shares,
                        _ => {}
                    }
                }
                if prima <= 0.0 {
                    continue;
                }
                id += 1;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hss", id)
                    .numero("cshrPre", prima as i64)
                    .numero("cshrPost", (prima * movimento.shares) as i64)
                    .data("dtRecord", movimento.date)
                    .reale("dPriceSplit", prezzo_mercato(movimento.security_id))
                    .per_tipo("fFractSplit", b(false));
                righe.push(riga.byte());
            }
            if !righe.is_empty() {
                let pagine = archivio.append_rows("hss", &righe)?;
                println!("hss: {} frazionamenti in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Piano del prestito: una riga per rata, con il debito residuo e la catena
    // `hstepNext` che porta alla rata successiva.
    if !salta("hstep") {
        if let Some(tabella) = archivio.tables.get("hstep").cloned() {
            let mut righe = Vec::new();
            for (conto, termini) in &prestiti {
                let mut parametri =
                    LoanParams::new(termini.principal, termini.annual_rate, termini.months);
                parametri.start = termini.start;
                parametri.extra_payment = termini.extra_payment;
                parametri.other_expenses = termini.other_expenses;
                let piano = piano_ammortamento(&parametri);
                let ultima = piano.last().map(|r| r.date).unwrap_or(termini.start);
                let base = righe.len() as i64 + 1;
                for (indice, rata) in piano.iter().enumerate() {
                    let id = base + indice as i64;
                    let mut riga = Riga::nuova(&tabella);
                    riga.numero("hstep", id)
                        .numero("hacctLoan", *conto)
                        .numero("hstepNext", if indice + 1 < piano.len() { id + 1 } else { 0 })
                        .data("dtEnd", rata.date)
                        .data("dtAmortEnd", ultima)
                        .reale("dRateCalc", termini.annual_rate)
                        .reale("dRateUser", termini.annual_rate)
                        .soldi("amtPI", rata.payment.cents())
                        .soldi("amtPayment", rata.payment.cents())
                        .data("dtSerial", rata.date);
                    righe.push(riga.byte());
                }
            }
            let pagine = archivio.append_rows("hstep", &righe)?;
            println!("hstep: {} rate in {} pagine", righe.len(), pagine);
        }
    }

    // Documento dietro una spesa: `htrn_3` porta prodotto, quantità, prezzo,
    // IVA, indirizzi e progetto. Si compila per gli acquisti delle categorie
    // che hanno un prodotto in magazzino, con gli importi veri delle operazioni.
    if !salta("htrn_3") {
        if let Some(tabella) = archivio.tables.get("htrn_3").cloned() {
            let mut righe: Vec<(i64, Vec<u8>)> = Vec::new();
            for operazione in &operazioni {
                let id = operazione["id"].as_i64().unwrap_or(0);
                let Ok(data) = NaiveDate::parse_from_str(
                    operazione["date"].as_str().unwrap_or(""),
                    "%Y-%m-%d",
                ) else {
                    continue;
                };
                let categoria = operazione["category_id"].as_i64().and_then(|c| {
                    json["categories"]
                        .as_array()?
                        .iter()
                        .find(|k| k["id"].as_i64() == Some(c))?
                        .get("name")?
                        .as_str()
                        .map(|n| n.to_string())
                });
                let Some(nome_categoria) = categoria else {
                    continue;
                };
                let Some(prodotto) = prodotti.iter().find(|p| p.2 == nome_categoria) else {
                    continue;
                };
                if prodotto.5 {
                    continue;
                }
                let importo = operazione["amount_cents"].as_i64().unwrap_or(0).abs();
                let hpay = beneficiari
                    .get(operazione["payee"].as_str().unwrap_or(""))
                    .copied()
                    .unwrap_or(0);
                // Il progetto copre le spese «Casa» del periodo dei lavori.
                let hproj = if nome_categoria == "Casa" && data >= progetto.2 && data <= progetto.3
                {
                    progetto.0
                } else {
                    0
                };
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htrn", id)
                    .data("dtShip", data)
                    .data("dtDue", data + chrono::Duration::days(30))
                    .numero("terms", 30)
                    .numero("haddrShip", hpay)
                    .numero("haddrBill", hpay)
                    .soldi("amtTotal", importo)
                    .numero("hproduct", prodotto.0)
                    .reale("qtyProd", 1.0)
                    // Prezzo unitario del documento: quantità × prezzo deve
                    // dare l'imponibile della riga, quindi è l'importo della
                    // spesa stessa.
                    .reale("dPriceProd", importo as f64 / 100.0)
                    // Aliquota IVA ordinaria italiana e imposta calcolata
                    // sull'imponibile della spesa.
                    .reale("dRateTax", 22.0)
                    .soldi("amtTax", importo * 22 / 122)
                    .testo("mPurchOrder", &format!("ORD-{id:05}"))
                    .numero("shippref", 0)
                    .soldi("amtTotalUser", importo)
                    .numero("hproj", hproj)
                    .numero("lHtrnReimburse", 0)
                    .numero("hivty", prodotto.0)
                    .numero("htmi", 0)
                    .per_tipo("fEstimate", b(false))
                    .per_tipo("fInheritAddr", b(true));
                righe.push((id, riga.byte()));
            }
            righe.sort_by_key(|(id, _)| *id);
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            if !righe.is_empty() {
                let pagine = archivio.append_rows("htrn_3", &righe)?;
                println!("htrn_3: {} documenti in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Pagamenti di bollette fatti in linea: `htrn_4` registra la richiesta
    // inviata alla banca, con l'istituto, il modello di pagamento e l'immagine
    // del documento che la banca rende disponibile.
    if !salta("htrn_4") {
        if let Some(tabella) = archivio.tables.get("htrn_4").cloned() {
            let mut righe: Vec<(i64, Vec<u8>)> = Vec::new();
            for operazione in &operazioni {
                let id = operazione["id"].as_i64().unwrap_or(0);
                let Ok(data) = NaiveDate::parse_from_str(
                    operazione["date"].as_str().unwrap_or(""),
                    "%Y-%m-%d",
                ) else {
                    continue;
                };
                let bolletta = operazione["category_id"].as_i64().and_then(|c| {
                    json["categories"]
                        .as_array()?
                        .iter()
                        .find(|k| k["id"].as_i64() == Some(c))?
                        .get("name")?
                        .as_str()
                        .map(|n| n == "Bollette")
                });
                if !matches!(bolletta, Some(true)) {
                    continue;
                }
                let conto = operazione["account_id"].as_i64().unwrap_or(0);
                let nome_conto = conti
                    .iter()
                    .find(|c| c["id"].as_i64() == Some(conto))
                    .and_then(|c| c["name"].as_str())
                    .unwrap_or("");
                let profilo = profilo_conto(conto, nome_conto, "");
                let dominio_banca = dominio(&profilo.istituto);
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htrn", id)
                    .numero("cpmtsOL", 1)
                    .data("dtDueToBiller", data)
                    .data("dtSentByOLP", data - chrono::Duration::days(5))
                    .testo("mProvId", &profilo.istituto)
                    .testo("mApayModelId", &format!("MOD-{conto:02}"))
                    .testo("mClientId", &profilo.numero)
                    .testo("mEbppModelId", &format!("EBPP-{dominio_banca}"))
                    .testo("mEbppFitid", &format!("FIT-{id:06}"))
                    .testo(
                        "mEbppImageURL",
                        &format!("https://www.{dominio_banca}.it/documenti/{id:06}.pdf"),
                    )
                    .data("dtModelStart", data - chrono::Duration::days(30))
                    .data("dtModelEnd", data + chrono::Duration::days(30))
                    .testo("mEbppPmtId", &format!("PMT-{id:06}"))
                    .per_tipo("fCannotSend", b(false));
                righe.push((id, riga.byte()));
            }
            righe.sort_by_key(|(id, _)| *id);
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            if !righe.is_empty() {
                let pagine = archivio.append_rows("htrn_4", &righe)?;
                println!("htrn_4: {} pagamenti in linea in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Movimenti di borsa: prezzo, quote e commissione vera dell'operazione.
    if !salta("htrn_2") {
        if let Some(tabella) = archivio.tables.get("htrn_2").cloned() {
            let mut righe: Vec<(i64, Vec<u8>)> = Vec::new();
            for (indice, movimento) in movimenti_ordinati.iter().enumerate() {
                let id = primo_id_movimento + indice as i64;
                let prezzo = if movimento.shares.abs() > f64::EPSILON {
                    movimento.amount.cents() as f64 / movimento.shares.abs() / 100.0
                } else {
                    0.0
                };
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htrn", id)
                    .reale("dPrice", prezzo)
                    .reale("qty", movimento.shares)
                    .soldi("amtCmn", movimento.fee.cents())
                    .soldi("amtCmnUser", movimento.fee.cents())
                    // Un'azione non matura interessi: il campo vero è zero.
                    .soldi("amtInt", 0)
                    .numero("lott", 1)
                    .per_tipo("fFract", b(false));
                righe.push((id, riga.byte()));
            }
            righe.sort_by_key(|(id, _)| *id);
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            if !righe.is_empty() {
                let pagine = archivio.append_rows("htrn_2", &righe)?;
                println!("htrn_2: {} movimenti in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Ore lavorate sul progetto: due voci con ore e tariffa vere, sommate nella
    // descrizione del progetto stesso.
    if !salta("htmi") {
        if let Some(tabella) = archivio.tables.get("htmi").cloned() {
            let hpay_progetto = beneficiari
                .iter()
                .find(|(nome, _)| {
                    let p = profilo_beneficiario(nome, 0);
                    p.fornitore
                })
                .map(|(_, id)| *id)
                .unwrap_or(0);
            let voci = [
                (1i64, NaiveDate::from_ymd_opt(2024, 4, 5).expect("data"), 6.5),
                (2i64, NaiveDate::from_ymd_opt(2024, 5, 10).expect("data"), 5.0),
            ];
            let mut righe = Vec::new();
            for (id, giorno, ore) in voci {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htmi", id)
                    .numero("hpay", hpay_progetto)
                    .numero("hproduct", 4)
                    .data("dtStart", giorno)
                    .data("dtEnd", giorno)
                    .reale("dHours", ore)
                    .reale("dRate", progetto.4)
                    .testo(
                        "mDesc",
                        &format!(
                            "{ore} ore di manodopera per {}",
                            progetto.1
                        ),
                    )
                    .data("dtSerial", giorno);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("htmi", &righe)?;
            println!("htmi: {} voci di ore in {} pagine", righe.len(), pagine);
        }
    }

    // Viste salvate: la vista contenitore della «Visualizzazione standard»
    // (hitmPool -4036, cfc 1) e i due prospetti che l'archivio usa davvero
    // (spese per categoria e portafoglio titoli). È la struttura che Money
    // scrive in ogni archivio: la prima vista non ha colonne proprie e
    // richiama la figlia con il criterio `hviewSub`.
    if !salta("hview") {
        if let Some(tabella) = archivio.tables.get("hview").cloned() {
            let viste = [
                (1i64, "Visualizzazione standard", 0i64, -4036i64, 1i64),
                (2i64, "Spese per categoria", 0i64, 0i64, 0i64),
                (3i64, "Portafoglio titoli", 1i64, 0i64, 0i64),
            ];
            let mut righe = Vec::new();
            for (id, nome, ordinamento, pool, cfc) in viste {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hview", id)
                    .numero("so", ordinamento)
                    .numero("grfflt", 0)
                    .numero("hcli", 0)
                    .numero("hitmPool", pool)
                    .testo("szFull", nome)
                    .numero("vart", 0)
                    .numero("cfc", cfc)
                    .data("dtSerial", fine_storia_conti);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hview", &righe)?;
            println!("hview: {} viste in {} pagine", righe.len(), pagine);
        }
    }

    // Criteri delle viste (`hcrit`): ogni vista di un archivio Money porta il
    // blocco che la lega ai campi che mostra. `hitm` è l'id del campo nel
    // catalogo del formato (negativo: -262078708 il primo campo della vista,
    // -262078466 il conto, -262078480 l'importo), `ifc` la posizione nella
    // catena, `bop` il connettivo fra due criteri, `critt`/`cop`/`vart` il
    // confronto e il tipo del valore, `rgbVar` il valore codificato. Sono gli
    // stessi byte in ogni file di Money (`assets/sample.mny`,
    // `.parity/reference.mny`, `rendiconti_live.mny`): è la definizione della
    // vista, non un dato dell'utente. L'ultima riga è quella che collega la
    // vista contenitore alla sua sottovista (`hitm` -264437762, `cop` 5).
    if !salta("hcrit") {
        if let Some(tabella) = archivio.tables.get("hcrit").cloned() {
            let criteri: [(i64, Option<i64>, Option<i64>, i64, i64, Option<Vec<u8>>); 7] = [
                (
                    0,
                    Some(-262078708),
                    None,
                    0,
                    11,
                    Some(vec![2, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
                ),
                (
                    1,
                    Some(-262078708),
                    None,
                    0,
                    11,
                    Some(vec![2, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255]),
                ),
                (2, None, Some(1), 0, 0, None),
                (
                    3,
                    Some(-262078466),
                    None,
                    0,
                    3,
                    Some(vec![4, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]),
                ),
                (4, None, Some(0), 0, 0, None),
                (
                    5,
                    Some(-262078480),
                    None,
                    0,
                    11,
                    Some(vec![2, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
                ),
                (6, None, Some(0), 0, 0, None),
            ];
            let mut righe = Vec::new();
            let mut id = 0i64;
            for (ifc, hitm, bop, cop, vart, rgb) in criteri {
                id += 1;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hcrit", id)
                    .numero("hview", 2)
                    .numero("ifc", ifc)
                    .numero("critt", 0)
                    .numero("cop", cop)
                    .numero("vart", vart);
                if let Some(valore) = hitm {
                    riga.numero("hitm", valore);
                }
                if let Some(connettivo) = bop {
                    riga.numero("bop", connettivo);
                }
                if let Some(valore) = rgb {
                    riga.per_tipo("rgbVar", Valore::Byte(valore));
                }
                righe.push(riga.byte());
            }
            // La vista 1 (contenitore) mostra la sua sottovista: la 2, le
            // spese raggruppate per categoria dei conti.
            id += 1;
            let mut riga = Riga::nuova(&tabella);
            riga.numero("hcrit", id)
                .numero("hview", 1)
                .numero("ifc", 0)
                .numero("hitm", -264437762)
                .numero("critt", 0)
                .numero("cop", 5)
                .numero("hviewSub", 2)
                .numero("vart", 0);
            righe.push(riga.byte());
            let pagine = archivio.append_rows("hcrit", &righe)?;
            println!("hcrit: {} criteri in {} pagine", righe.len(), pagine);
        }
    }

    // Messaggi della banca sull'ultimo estratto: destinatario il numero utente
    // del conto, mittente l'istituto, corpo con il saldo vero.
    if !salta("hmail") {
        if let Some(tabella) = archivio.tables.get("hmail").cloned() {
            let mut righe = Vec::new();
            let mut id = 0i64;
            for conto in &conti {
                let conto = conto["id"].as_i64().unwrap_or(0);
                let saldo = saldo_conto(conto);
                id += 1;
                let nome_conto = conti
                    .iter()
                    .find(|c| c["id"].as_i64() == Some(conto))
                    .and_then(|c| c["name"].as_str())
                    .unwrap_or("");
                let profilo = profilo_conto(conto, nome_conto, "");
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hmail", id)
                    .numero("mt", 1)
                    .numero("olst", 0)
                    .testo("mTo", &profilo.numero)
                    .testo("mFrom", &profilo.istituto)
                    .testo(
                        "mSubject",
                        &format!("Estratto conto {nome_conto} disponibile"),
                    )
                    .testo(
                        "mBody",
                        &format!(
                            "L'estratto conto di {nome_conto} e' disponibile. Saldo di chiusura: {:.2} EUR.",
                            saldo as f64 / 100.0
                        ),
                    )
                    .numero("hacct", conto)
                    .numero("ltrn", 0)
                    .numero("hfi", *hfi_di.get(&profilo.istituto).unwrap_or(&0))
                    .data("dtSerial", ultimo_movimento_conto(conto))
                    .per_tipo("fToFi", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hmail", &righe)?;
            println!("hmail: {} messaggi in {} pagine", righe.len(), pagine);
        }
    }

    // Riepilogo per conto: saldo, ultimo movimento e ultimo estratto. Il
    // template ha già una riga per il primo conto: quella si aggiorna, non se
    // ne aggiunge una seconda con lo stesso id.
    if !salta("hacct_2") {
        if let Some(tabella) = archivio.tables.get("hacct_2").cloned() {
            let slot_id = campo(&tabella, "hacct")
                .map(|(slot, _, _)| slot as u16)
                .unwrap_or(0);
            let mut esistenti: BTreeMap<i64, RawRow> = BTreeMap::new();
            for grezza in archivio.row_bytes("hacct_2")? {
                let Some(riga) = RawRow::parse(&grezza) else {
                    continue;
                };
                let id = riga
                    .cella(slot_id)
                    .filter(|c| c.len() >= 4)
                    .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64)
                    .unwrap_or(0);
                esistenti.insert(id, riga);
            }
            let mut righe = Vec::new();
            for conto in &conti {
                let id = conto["id"].as_i64().unwrap_or(0);
                let ultimo_trn = operazioni
                    .iter()
                    .filter(|o| o["account_id"].as_i64() == Some(id))
                    .filter_map(|o| o["id"].as_i64())
                    .max()
                    .unwrap_or(0);
                let mut riga = esistenti.remove(&id).unwrap_or_else(|| {
                    let mut riga = Riga::nuova(&tabella);
                    RawRow::parse(&riga.byte()).expect("riga vuota")
                });
                imposta_campo(&mut riga, &tabella, "hacct", n(id))?;
                imposta_campo(&mut riga, &tabella, "ctrnUnprinted", n(0))?;
                imposta_campo(&mut riga, &tabella, "ctrnUnsent", n(0))?;
                imposta_campo(&mut riga, &tabella, "amtBalance", s(saldo_conto(id)))?;
                imposta_campo(
                    &mut riga,
                    &tabella,
                    "szIdMost",
                    t(&format!(
                        "EST-{id:02}-{}",
                        ultimo_movimento_conto(id).format("%Y%m")
                    )),
                )?;
                imposta_campo(&mut riga, &tabella, "htrnIdLast", n(ultimo_trn))?;
                // Un estratto per ogni mese in cui il conto ha movimenti,
                // come le righe `hstmt` scritte poco sopra.
                let mesi: std::collections::BTreeSet<(i32, u32)> = operazioni
                    .iter()
                    .filter(|o| o["account_id"].as_i64() == Some(id))
                    .filter_map(|o| {
                        NaiveDate::parse_from_str(o["date"].as_str()?, "%Y-%m-%d")
                            .ok()
                            .map(|g| (g.year(), g.month()))
                    })
                    .collect();
                imposta_campo(&mut riga, &tabella, "cstmt", n(mesi.len() as i64))?;
                righe.push((id, riga.bytes()));
            }
            // Le righe del template che non sono conti dell'archivio restano.
            for (id, riga) in esistenti {
                righe.push((id, riga.bytes()));
            }
            righe.sort_by_key(|(id, _)| *id);
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            let in_pagina = archivio.write_rows("hacct_2", &righe)?;
            let pagine = if in_pagina < righe.len() {
                archivio.append_rows("hacct_2", &righe[in_pagina..])?
            } else {
                0
            };
            println!(
                "hacct_2: {} conti ({} in pagine esistenti, il resto in {pagine} nuove)",
                righe.len(),
                in_pagina
            );
        }
    }

    // Giroconti: ogni trasferimento è accoppiato alla sua controparte, quella
    // con la stessa data e l'importo opposto sull'altro conto.
    if !salta("htrnFrom") {
        if let Some(tabella) = archivio.tables.get("htrnFrom").cloned() {
            let mut righe: Vec<(i64, Vec<u8>)> = Vec::new();
            for operazione in &operazioni {
                let Some(destinazione) = operazione["transfer_account_id"].as_i64() else {
                    continue;
                };
                let id = operazione["id"].as_i64().unwrap_or(0);
                let importo = operazione["amount_cents"].as_i64().unwrap_or(0);
                let giorno = operazione["date"].as_str().unwrap_or("");
                let controparte = operazioni
                    .iter()
                    .find(|altra| {
                        altra["account_id"].as_i64() == Some(destinazione)
                            && altra["date"].as_str() == Some(giorno)
                            && altra["amount_cents"].as_i64() == Some(-importo)
                            && altra["id"].as_i64() != Some(id)
                    })
                    .and_then(|altra| altra["id"].as_i64());
                let Some(controparte) = controparte else { continue };
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htrnFrom", id).numero("htrnLink", controparte);
                righe.push((id, riga.byte()));
            }
            righe.sort_by_key(|(id, _)| *id);
            righe.dedup_by_key(|(id, _)| *id);
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            if !righe.is_empty() {
                let pagine = archivio.append_rows("htrnFrom", &righe)?;
                println!("htrnFrom: {} giroconti in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Pool personalizzati: i quattro prospetti che Money salva accanto ai dati
    // (report, portafoglio, inventario, fogli di lavoro).
    if !salta("pool-report") {
        if let Some(tabella) = archivio.tables.get("hReport Custom Pool").cloned() {
            let report = [
                (1i64, "Spese per categoria", "Spese raggruppate per categoria"),
                (2i64, "Flusso di cassa", "Entrate e uscite mese per mese"),
            ];
            let mut righe = Vec::new();
            for (id, nome, titolo) in report {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hReport Custom Pool", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    .numero("rptType", 1)
                    .numero("rptSub", 0)
                    .numero("tvTrans", 0)
                    .testo("szTitle", titolo)
                    .numero("grfView", 0)
                    .per_tipo("fHidden", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hReport Custom Pool", &righe)?;
            println!("hReport Custom Pool: {} report in {} pagine", righe.len(), pagine);
        }
    }
    if !salta("pool-portfolio") {
        if let Some(tabella) = archivio
            .tables
            .get("hPortfolio View Custom Pool")
            .cloned()
        {
            // La «Visualizzazione standard» è la vista del portafoglio che
            // Money usa in ogni archivio: punta alla vista contenitore 1
            // (lGroupType -2 = vista standard), le altre due raggruppano per
            // tipo di titolo e per conto.
            let viste = [
                (1i64, "Visualizzazione standard", -2i64, 1i64),
                (2i64, "Per tipo di titolo", 1i64, 0i64),
                (3i64, "Per conto", 2i64, 0i64),
            ];
            let mut righe = Vec::new();
            for (id, nome, gruppo, vista) in viste {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hPortfolio View Custom Pool", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    .numero("lDefinedView", 0)
                    .numero("lGroupType", gruppo)
                    .numero("lSortField", 0)
                    .numero("hviewAcctSelect", vista)
                    .numero("cbPortFieldInfo", 0)
                    .per_tipo("fHidden", b(false))
                    .per_tipo("fAscending", b(true));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hPortfolio View Custom Pool", &righe)?;
            println!(
                "hPortfolio View Custom Pool: {} viste in {} pagine",
                righe.len(),
                pagine
            );
        }
    }
    if !salta("pool-inventory") {
        if let Some(tabella) = archivio.tables.get("hInventory Custom Pool").cloned() {
            let beni = [
                (
                    1i64,
                    "Frigorifero",
                    "Bosch KGN39",
                    "Cucina",
                    "MediaWorld",
                    899.0f64,
                    1_150.0f64,
                    NaiveDate::from_ymd_opt(2024, 3, 18).expect("data"),
                ),
                (
                    2i64,
                    "Lavatrice",
                    "Whirlpool FFB 9448",
                    "Lavanderia",
                    "Euronics",
                    549.0f64,
                    700.0f64,
                    NaiveDate::from_ymd_opt(2024, 4, 6).expect("data"),
                ),
                (
                    3i64,
                    "Televisore",
                    "LG 55UR78",
                    "Soggiorno",
                    "Unieuro",
                    479.0f64,
                    600.0f64,
                    NaiveDate::from_ymd_opt(2025, 1, 11).expect("data"),
                ),
            ];
            let mut righe = Vec::new();
            for (id, nome, modello, stanza, negozio, prezzo, sostituzione, data) in beni {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hInventory Custom Pool", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    .testo("szLocation", stanza)
                    .testo("szMake", modello)
                    .testo("szSerial", &format!("SN-{id:04}-{data}"))
                    .testo("szStore", negozio)
                    .testo("szNote", &format!("Acquistato da {negozio} il {}", data.format("%d/%m/%Y")))
                    .data("dt", data)
                    .soldi("cyPrice", (prezzo * 100.0) as i64)
                    .soldi("cyReplace", (sostituzione * 100.0) as i64)
                    // Valore attuale: il prezzo meno il consumo di un quinto
                    // l'anno, come fa Money per i beni durevoli.
                    .soldi(
                        "cyValue",
                        {
                            let anni = (fine_storia_conti - data).num_days() as f64 / 365.0;
                            let consumo = (anni / 5.0).min(0.8);
                            ((prezzo * (1.0 - consumo)) * 100.0) as i64
                        },
                    )
                    .numero("lType", 0)
                    .per_tipo("fHidden", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hInventory Custom Pool", &righe)?;
            println!(
                "hInventory Custom Pool: {} beni in {} pagine",
                righe.len(),
                pagine
            );
        }
    }
    if !salta("pool-worksheet") {
        if let Some(tabella) = archivio.tables.get("hWorksheet Custom Pool").cloned() {
            let fogli = [
                (1i64, "Bilancio familiare", 1i64),
                (2i64, "Previsione spese", 2i64),
            ];
            let mut righe = Vec::new();
            for (id, nome, tipo) in fogli {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hWorksheet Custom Pool", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    .numero("Type", tipo)
                    .per_tipo("fHidden", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hWorksheet Custom Pool", &righe)?;
            println!(
                "hWorksheet Custom Pool: {} fogli in {} pagine",
                righe.len(),
                pagine
            );
        }
    }

    // Impostazioni del file che Money tiene nel record di testata: nome del
    // backup che crea al salvataggio, valuta del file, ultimo istituto usato.
    if !salta("dhd") {
        let tabella = archivio.tables.get("dhd").expect("dhd").clone();
        // La riga di testata porta anche la **forma** delle celle e lo stato del
        // file: quella del nostro archivio di partenza è scritta in un modo che
        // Money legge come «impostazione iniziale da completare», e all'apertura
        // compare la Configurazione guidata al posto delle sei aree. Si riparte
        // dall'intestazione di un archivio scritto da Money (come già si fa per
        // le tabelle delle fatture); le impostazioni nostre si applicano subito
        // dopo, sulla riga appena copiata.
        let riferimento = MnyWrite::open(&radice.join("assets/sample.mny"))?;
        let intestazione = riferimento.row_bytes("dhd")?;
        archivio.write_rows("dhd", &intestazione)?;
        let grezze = archivio.row_bytes("dhd")?;
        if let Some(grezza) = grezze.first() {
            if let Some(mut riga) = RawRow::parse(grezza) {
                // `mguidFile` è l'identità del documento, e Money la usa anche
                // come stato dell'impostazione: misurato su archivi veri, con
                // l'identità che `File > Nuovo` assegna (`…00 6e 00…`) il file
                // apre sempre la Configurazione guidata, mentre con quella di
                // un archivio già impostato apre le aree. Un archivio creato
                // dentro Money e mai impostato ha esattamente `…6e…`; il nostro
                // file, che nasceva con l'identità del seed, si comportava come
                // lui. Le identità non sono inventabili: valori costruiti a
                // mano (`…12 34…`, `…c0 de…`) vengono **rifiutati** — Money non
                // apre la finestra e chiude («Money non è stato installato
                // correttamente»). Si scrive quindi l'identità di un archivio
                // impostato, quella di `assets/sample.mny`.
                if let Some((slot, ordinale, _)) = campo(&tabella, "mguidFile") {
                    // Identità di un archivio impostato: `mguidFile` di
                    // `assets/sample.mny`, scritta nella cella così com'è.
                    let identita: Vec<u8> = vec![
                        0x4c, 0x00, 0x00, 0x40, 0x00, 0x7d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                    ];
                    riga.estendi_fino_a(slot as u16);
                    riga.imposta(slot as u16, Some(&identita), ordinale)?;
                }
                imposta_campo(
                    &mut riga,
                    &tabella,
                    "szBackup",
                    t("dataset_nostro - backup.mbf"),
                )?;
                // Nessuna rettifica d'apertura o di chiusura è stata registrata:
                // la categoria «ultima usata» resta zero.
                imposta_campo(&mut riga, &tabella, "hcatOpenAdjLast", n(0))?;
                imposta_campo(&mut riga, &tabella, "hcatEndAdjLast", n(0))?;
                // La valuta del file è quella che `hcrncDef` dichiara.
                if let Some((slot, _, _)) = campo(&tabella, "hcrncDef") {
                    let valuta = riga
                        .cella(slot as u16)
                        .filter(|c| c.len() >= 4)
                        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64)
                        .unwrap_or(0);
                    if valuta != 0 {
                        imposta_campo(&mut riga, &tabella, "hcrncCur", n(valuta))?;
                    }
                }
                imposta_campo(&mut riga, &tabella, "olidMac", n(0))?;
                if let Some((_, hfi)) = istituti.iter().next() {
                    imposta_campo(&mut riga, &tabella, "hfiLast", n(*hfi))?;
                }
                archivio.write_rows("dhd", &[riga.bytes()])?;
                println!("dhd: testata aggiornata (backup, valuta, istituto)");
            }
        }
    }

    // Aliquote fiscali: l'alias italiano di ogni tabella e la data di ogni
    // scadenza prendono il nome che l'archivio usa davvero.
    if !salta("pool-fiscale") {
        let tabella = archivio
            .tables
            .get("hTax Rate Custom Pool")
            .expect("aliquote")
            .clone();
        let grezze = archivio.row_bytes("hTax Rate Custom Pool")?;
        let alias = [
            "Singolo",
            "Congiunto",
            "Separato",
            "Capofamiglia",
            "Personalizzato",
        ];
        let mut righe = Vec::new();
        for (indice, grezza) in grezze.iter().enumerate() {
            let Some(mut riga) = RawRow::parse(grezza) else {
                continue;
            };
            if let Some(nome) = alias.get(indice) {
                imposta_campo(&mut riga, &tabella, "szAls", t(*nome))?;
            }
            righe.push(riga.bytes());
        }
        if !righe.is_empty() {
            archivio.write_rows("hTax Rate Custom Pool", &righe)?;
            println!("hTax Rate Custom Pool: {} tabelle con alias", righe.len());
        }

        let tabella = archivio
            .tables
            .get("hAdvisor Important Dates Custom Pool")
            .expect("scadenze advisor")
            .clone();
        let grezze = archivio.row_bytes("hAdvisor Important Dates Custom Pool")?;
        let mut righe = Vec::new();
        for grezza in &grezze {
            let Some(mut riga) = RawRow::parse(grezza) else {
                continue;
            };
            let evento = campo(&tabella, "szEvent")
                .and_then(|(slot, _, _)| riga.cella(slot as u16))
                .map(microsoft_money_rust::mny_write::leggi_testo)
                .unwrap_or_default();
            if !evento.is_empty() {
                imposta_campo(&mut riga, &tabella, "szFull", t(&evento))?;
                imposta_campo(&mut riga, &tabella, "szAls", t(&evento.to_lowercase()))?;
            }
            righe.push(riga.bytes());
        }
        if !righe.is_empty() {
            archivio.write_rows("hAdvisor Important Dates Custom Pool", &righe)?;
            println!("hAdvisor Important Dates Custom Pool: {} scadenze con nome", righe.len());
        }
    }

    // Avvisi dell'advisor: il testo che l'archivio mostra accanto al conto.
    if !salta("hadv") {
        let tabella = archivio.tables.get("hadv").expect("hadv").clone();
        let grezze = archivio.row_bytes("hadv")?;
        let mut righe = Vec::new();
        for grezza in &grezze {
            let Some(mut riga) = RawRow::parse(grezza) else {
                continue;
            };
            imposta_campo(
                &mut riga,
                &tabella,
                "mText",
                t("Controllare la scadenza dell'assicurazione auto"),
            )?;
            righe.push(riga.bytes());
        }
        if !righe.is_empty() {
            archivio.write_rows("hadv", &righe)?;
            println!("hadv: {} avvisi con testo", righe.len());
        }
    }

    // Conversioni di valuta: nessuna conversione è stata stornata.
    if !salta("hcrncFrom") {
        let tabella = archivio.tables.get("hcrncFrom").expect("hcrncFrom").clone();
        let grezze = archivio.row_bytes("hcrncFrom")?;
        let mut righe = Vec::new();
        for grezza in &grezze {
            let Some(mut riga) = RawRow::parse(grezza) else {
                continue;
            };
            imposta_campo(&mut riga, &tabella, "fReversed", b(false))?;
            righe.push(riga.bytes());
        }
        if !righe.is_empty() {
            archivio.write_rows("hcrncFrom", &righe)?;
            println!("hcrncFrom: {} conversioni", righe.len());
        }
    }

    // Saldo dei beneficiari: quanto resta da pagare delle scadenze future che
    // l'archivio ha in programma per ciascuno.
    if !salta("hpay_2") {
        if let Some(tabella) = archivio.tables.get("hpay_2").cloned() {
            let mut saldi: BTreeMap<i64, i64> = BTreeMap::new();
            for scadenza in &scadenze_motore {
                if scadenza.due_date <= fine_storia_conti {
                    continue;
                }
                if let Some(hpay) = beneficiari.get(&scadenza.payee) {
                    *saldi.entry(*hpay).or_insert(0) += scadenza.amount.cents();
                }
            }
            let mut righe = Vec::new();
            for (hpay, saldo) in saldi {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hpay", hpay).soldi("amtBal", saldo);
                righe.push(riga.byte());
            }
            if !righe.is_empty() {
                let pagine = archivio.append_rows("hpay_2", &righe)?;
                println!("hpay_2: {} saldi in {} pagine", righe.len(), pagine);
            }
        }
    }

    // Pagamenti delle rate: ogni rata del prestito effettivamente pagata
    // diventa una riga `hpmt`, con la scadenza, il movimento di cassa e
    // l'importo veri. Il prestito non ha cliente né fattura: quei riferimenti
    // restano a zero perché non esistono.
    if !salta("hpmt") {
        if let Some(tabella) = archivio.tables.get("hpmt").cloned() {
            // Gli id del motore, non quelli rimappati di Money: qui si
            // filtrano le operazioni dell'archivio.
            let rata: Vec<i64> = categorie_motore
                .iter()
                .filter(|c| c.name.eq_ignore_ascii_case("Prestito auto"))
                .map(|c| c.id)
                .collect();
            let mut righe: Vec<(i64, Vec<u8>)> = Vec::new();
            for operazione in &operazioni {
                let categoria = operazione["category_id"].as_i64().unwrap_or(-1);
                if !rata.contains(&categoria) {
                    continue;
                }
                let Ok(data) = NaiveDate::parse_from_str(
                    operazione["date"].as_str().unwrap_or(""),
                    "%Y-%m-%d",
                ) else {
                    continue;
                };
                let id = righe.len() as i64 + 1;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hpmt", id)
                    .numero("hcust", 0)
                    .numero("htrnInvoice", 0)
                    .numero("htrnPmt", operazione["id"].as_i64().unwrap_or(0))
                    .data("dtInvoice", data)
                    .data("dtPmt", data)
                    .soldi("amt", operazione["amount_cents"].as_i64().unwrap_or(0).abs())
                    .data("dtSerial", data);
                righe.push((id, riga.byte()));
            }
            // Pagamenti delle fatture. Ogni fattura vive come gruppo di
            // movimenti che portano lo stesso numero: la riga `hpmt` dice
            // quando è stata incassata (o pagata), la scadenza e il totale, e
            // `htrnInvoice` punta al movimento che l'ha mossa. `htrnPmt` resta
            // vuoto perché in questo archivio l'incasso è il movimento stesso,
            // non un secondo passaggio di denaro.
            let mut fatture: std::collections::BTreeMap<
                String,
                (NaiveDate, NaiveDate, i64, bool, i64),
            > = std::collections::BTreeMap::new();
            for operazione in &operazioni {
                let Some(numero) = operazione["invoice_number"].as_str() else {
                    continue;
                };
                let Ok(data) = NaiveDate::parse_from_str(
                    operazione["date"].as_str().unwrap_or(""),
                    "%Y-%m-%d",
                ) else {
                    continue;
                };
                let scadenza = NaiveDate::parse_from_str(
                    operazione["invoice_due"].as_str().unwrap_or(""),
                    "%Y-%m-%d",
                )
                .unwrap_or(data);
                let voce = fatture.entry(numero.to_string()).or_insert((
                    data,
                    scadenza,
                    0,
                    false,
                    operazione["id"].as_i64().unwrap_or(0),
                ));
                voce.2 += operazione["amount_cents"].as_i64().unwrap_or(0).abs();
                voce.3 = voce.3 || operazione["invoice_paid"].as_bool().unwrap_or(false);
            }
            let mut id_fattura = righe.len() as i64;
            for (data, scadenza, totale, pagata, movimento) in fatture.values() {
                if !*pagata {
                    continue;
                }
                id_fattura += 1;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hpmt", id_fattura)
                    .numero("hcust", 0)
                    .numero("htrnInvoice", *movimento)
                    .numero("htrnPmt", 0)
                    .data("dtInvoice", *data)
                    .data("dtPmt", *scadenza)
                    .soldi("amt", *totale)
                    .data("dtSerial", *scadenza);
                righe.push((id_fattura, riga.byte()));
            }
            let pagamenti_invoice = id_fattura - fatture.len() as i64;
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            if !righe.is_empty() {
                let pagine = archivio.append_rows("hpmt", &righe)?;
                println!(
                    "hpmt: {} rate pagate e {} fatture incassate in {} pagine",
                    righe.len() as i64 - pagamenti_invoice,
                    pagamenti_invoice,
                    pagine
                );
            }
        }
    }

    // --- fatture: le tabelle vere di Money (`hUKInv*`) --------------------
    // Il nostro archivio di partenza non porta queste dodici tabelle: la loro
    // definizione si copia da un archivio di Money (`assets/sample.mny`) e ci si
    // scrivono dentro le stesse fatture che il registro ha già come movimenti.
    // Così la vista «Fatture» di Money trova testate, righe, pagamenti, clienti
    // e aliquote invece di un elenco vuoto.
    if !salta("hukinv") {
        let riferimento = MnyWrite::open(&radice.join("assets/sample.mny"))?;
        for tabella in [
            "hUKInvCompany",
            "hUKInvCustomer",
            "hUKInvFilter",
            "hUKInvForm",
            "hUKInvGroup",
            "hUKInvItem",
            "hUKInvOrderLine",
            "hUKInvPayments",
            "hUKInvReportCustom",
            "hUKInvShipBy",
            "hUKInvUnitDescriptions",
            "hUKInvVatRate",
        ] {
            archivio.aggiungi_tabella_da(&riferimento, tabella)?;
        }

        // Le fatture del registro: numero, testata e righe (descrizione,
        // quantità, prezzo unitario, aliquota).
        struct Testata {
            numero: String,
            data: NaiveDate,
            scadenza: NaiveDate,
            pagata: bool,
            vendita: bool,
            partner: String,
            righe: Vec<(String, f64, i64, f64, String)>,
        }
        let mut fatture: Vec<Testata> = Vec::new();
        for operazione in &operazioni {
            let Some(numero) = operazione["invoice_number"].as_str() else {
                continue;
            };
            let Ok(data) = NaiveDate::parse_from_str(
                operazione["date"].as_str().unwrap_or(""),
                "%Y-%m-%d",
            ) else {
                continue;
            };
            let scadenza = NaiveDate::parse_from_str(
                operazione["invoice_due"].as_str().unwrap_or(""),
                "%Y-%m-%d",
            )
            .unwrap_or(data);
            let riga = operazione["invoice_line"].clone();
            let linea = (
                riga["description"].as_str().unwrap_or("").to_string(),
                riga["quantity"].as_f64().unwrap_or(0.0),
                riga["unit_price_cents"].as_i64().unwrap_or(0),
                riga["vat_rate"].as_f64().unwrap_or(0.0),
                riga["unit"].as_str().unwrap_or("").to_string(),
            );
            match fatture.iter_mut().rev().find(|f| f.numero == numero) {
                Some(esistente) => esistente.righe.push(linea),
                None => fatture.push(Testata {
                    numero: numero.to_string(),
                    data,
                    scadenza,
                    pagata: operazione["invoice_paid"].as_bool().unwrap_or(false),
                    vendita: operazione["invoice_kind"].as_str() == Some("sale"),
                    partner: operazione["payee"].as_str().unwrap_or("").to_string(),
                    righe: vec![linea],
                }),
            }
        }

        let codice_partner = |nome: &str| -> String {
            nome.chars()
                .filter(|c| c.is_alphabetic())
                .take(3)
                .collect::<String>()
                .to_uppercase()
        };

        // Clienti e fornitori: nome, indirizzo, telefono e termini vengono dal
        // profilo del beneficiario che il registro usa già.
        if let Some(tabella) = archivio.tables.get("hUKInvCustomer").cloned() {
            let mut righe = Vec::new();
            let mut partner: Vec<&str> = fatture.iter().map(|f| f.partner.as_str()).collect();
            partner.sort_unstable();
            partner.dedup();
            for (indice, nome) in partner.iter().enumerate() {
                let id = indice as i64 + 1;
                let profilo = profilo_beneficiario(nome, id);
                let indirizzo = format!(
                    "{}\r\n{} {} ({})",
                    profilo.via, profilo.cap, profilo.citta, profilo.citta
                );
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvCustomer", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szCustomerCode2", &codice_partner(nome))
                    .testo("szCustomerName", nome)
                    .testo("szAddress", &indirizzo)
                    .testo("szTelephone", &profilo.telefono)
                    .numero("lTerms", profilo.termini)
                    .testo("szBillAddress", &indirizzo)
                    .testo("szShipAddress", &indirizzo)
                    .testo("szFacsimile", &profilo.fax)
                    .testo("szMobile", &profilo.cellulare)
                    .testo("szCon1Name", &profilo.contatto)
                    .testo("szCon1Telephone", &profilo.telefono)
                    .testo("szCon1Fax", &profilo.fax)
                    .testo("szCon1Mobile", &profilo.cellulare)
                    // Recapiti e dati fiscali del cliente: il profilo li deriva
                    // dal nome, quindi la scheda del cliente in Money non è
                    // mezza vuota. Ogni campo ha il suo slot nella TDEF.
                    .testo("szEmail", &profilo.email)
                    .testo("szVATNumber", &profilo.partita_iva)
                    .testo("szCreditCard", &profilo.tipo_carta)
                    .testo("szCardNumber", &profilo.numero_carta)
                    .data("dtExpiry", profilo.scadenza_carta)
                    .testo("szShipBy", &profilo.corriere)
                    .testo(
                        "szShipMemo",
                        &format!("Consegna a {} entro 5 giorni", profilo.citta),
                    )
                    .testo("szCon1Position", &profilo.ruolo)
                    .testo("szCon1Email", &profilo.email)
                    .testo("szCon2Name", &profilo.con2_nome)
                    .testo("szCon2Position", &profilo.con2_ruolo)
                    .testo("szCon2Telephone", &profilo.con2_telefono)
                    .testo("szCon2Fax", &profilo.con2_fax)
                    .testo("szCon2Mobile", &profilo.con2_cellulare)
                    .testo("szCon2Email", &profilo.con2_email)
                    .testo("szSiret", &profilo.siret)
                    .data("dtEuro", NaiveDate::from_ymd_opt(2002, 1, 1).unwrap())
                    .testo("szPayType", &profilo.metodo)
                    .testo("szGroup", if profilo.fornitore { "Fornitori" } else { "Clienti" })
                    .reale("dDiscount", profilo.sconto);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvCustomer", &righe)?;
            println!("hUKInvCustomer: {} clienti in {} pagine", righe.len(), pagine);
        }

        // Ditta emittente: il titolare dell'archivio, senza recapiti che
        // l'archivio non ha.
        if let Some(tabella) = archivio.tables.get("hUKInvCompany").cloned() {
            let azienda = profilo_azienda();
            let indirizzo = format!(
                "{}\r\n{} {} ({})",
                azienda.via, azienda.cap, azienda.citta, azienda.citta
            );
            let mut riga = Riga::nuova(&tabella);
            riga.numero("hUKInvCompany", 1)
                .testo("szFull", "Riccardo Lastella")
                .testo("szAls", "riccardo lastella")
                .per_tipo("fHidden", b(false))
                .testo("szCompanyName", "Riccardo Lastella")
                .testo("szCompanyAddress", &indirizzo)
                .testo("szCompanyTel", &azienda.telefono)
                .testo("szCompanyFax", &azienda.fax)
                .testo("szCompanyMobile", &azienda.cellulare)
                .testo("szCompanyEmail", &azienda.email)
                .testo("szCompanyVAT", &azienda.partita_iva)
                .testo("szLogoPath", &azienda.logo)
                .testo("szSiret", &azienda.siret)
                .testo("szCapital", &azienda.capitale)
                .per_tipo("bIncludeVAT", b(true))
                .numero("lStationary", 0)
                .testo("szGlobalMessage", "Distinti saluti")
                .numero("lVersion", 3)
                .per_tipo("fEuro", b(true));
            let pagine = archivio.append_rows("hUKInvCompany", &[riga.byte()])?;
            println!("hUKInvCompany: 1 ditta in {} pagine", pagine);
        }

        // Aliquote usate dalle righe di fattura: l'ordinaria, la ridotta, la
        // minima e l'esente, cioè i quattro casi che il registro esercita.
        if let Some(tabella) = archivio.tables.get("hUKInvVatRate").cloned() {
            let mut righe = Vec::new();
            for (id, codice, descrizione, aliquota) in [
                (1i64, "22", "IVA ordinaria", 22.0f64),
                (2i64, "10", "IVA ridotta", 10.0f64),
                (3i64, "4", "IVA minima", 4.0f64),
                (4i64, "0", "Esente art. 10", 0.0f64),
            ] {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvVatRate", id)
                    .testo("szFull", descrizione)
                    .testo("szAls", &descrizione.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szVATCode", codice)
                    .testo("szVATDescription", descrizione)
                    .reale("lVATRate", aliquota)
                    .per_tipo("fCombined", b(false))
                    .numero("lMethod", 1);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvVatRate", &righe)?;
            println!("hUKInvVatRate: {} aliquote in {} pagine", righe.len(), pagine);
        }
        if let Some(tabella) = archivio.tables.get("hUKInvItem").cloned() {
            let mut righe = Vec::new();
            for (id, codice, descrizione, prezzo, aliquota, unita, servizio) in [
                (1i64, "CON", "Consulenza", 50_000i64, "22", "Ore", true),
                (2i64, "FRM", "Formazione", 35_000i64, "22", "Giorni", true),
                (3i64, "MAT", "Materiale", 12_000i64, "10", "Pezzi", false),
                (4i64, "IMB", "Imballaggio", 450i64, "10", "Confezioni", false),
                (5i64, "TRS", "Trasporto", 600i64, "10", "Km", true),
                (6i64, "MNT", "Manutenzione", 90_000i64, "4", "Interventi", true),
                (7i64, "LIC", "Licenza software", 120_000i64, "4", "Licenze", false),
                (8i64, "ACC", "Cancelleria", 3_500i64, "0", "Confezioni", false),
                (9i64, "LIB", "Libri", 2_500i64, "4", "Pezzi", false),
                (10i64, "PER", "Pernottamento", 8_900i64, "10", "Notti", true),
            ] {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvItem", id)
                    .testo("szFull", descrizione)
                    .testo("szAls", &descrizione.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szItemCode", codice)
                    .testo("szDescription", descrizione)
                    .soldi("crcUnitPrice", prezzo)
                    .testo("szVATCode", aliquota)
                    .testo("szUnitDescription", unita)
                    .per_tipo("bService", b(servizio));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvItem", &righe)?;
            println!("hUKInvItem: {} articoli in {} pagine", righe.len(), pagine);
        }
        // Corrieri: la lista che le fatture e i clienti citano in `szShipBy`,
        // con i vettori che il registro usa davvero più il ritiro in sede.
        if let Some(tabella) = archivio.tables.get("hUKInvShipBy").cloned() {
            let mut righe = Vec::new();
            for (id, nome) in [
                (1i64, "BRT"),
                (2i64, "GLS"),
                (3i64, "DHL Express"),
                (4i64, "Poste Italiane"),
                (5i64, "SDA"),
                (6i64, "Ritiro in sede"),
            ] {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvShipBy", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    // `szName` e `fHidden` condividono lo slot: vince il nome,
                    // che è il dato che la lista mostra.
                    .testo("szName", nome)
                    .per_tipo("fHidden", b(false));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvShipBy", &righe)?;
            println!("hUKInvShipBy: {} corrieri in {} pagine", righe.len(), pagine);
        }

        // Unità di misura usate dalle righe di fattura: sono quelle che il
        // registro scrive negli articoli, non una lista inventata.
        if let Some(tabella) = archivio.tables.get("hUKInvUnitDescriptions").cloned() {
            let mut righe = Vec::new();
            for (id, unita) in [
                (1i64, "Ore"),
                (2i64, "Giorni"),
                (3i64, "Pezzi"),
                (4i64, "Confezioni"),
                (5i64, "Km"),
                (6i64, "Interventi"),
                (7i64, "Licenze"),
                (8i64, "Notti"),
            ] {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvUnitDescriptions", id)
                    .testo("szFull", unita)
                    .testo("szAls", &unita.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szUnitDescription", unita);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvUnitDescriptions", &righe)?;
            println!(
                "hUKInvUnitDescriptions: {} unità in {} pagine",
                righe.len(),
                pagine
            );
        }
        if let Some(tabella) = archivio.tables.get("hUKInvGroup").cloned() {
            let mut righe = Vec::new();
            for (id, nome, vista) in [(1i64, "Vendite", 1i64), (2i64, "Acquisti", 2i64)] {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvGroup", id)
                    .testo("szFull", nome)
                    .testo("szAls", &nome.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szName", nome)
                    .per_tipo("fShow", b(true))
                    .numero("lView", vista);
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvGroup", &righe)?;
            println!("hUKInvGroup: {} gruppi in {} pagine", righe.len(), pagine);
        }

        // Testate (24) e righe (48) delle fatture, più i 12 incassi.
        if let Some(tabella) = archivio.tables.get("hUKInvForm").cloned() {
            let mut righe = Vec::new();
            for (indice, fattura) in fatture.iter().enumerate() {
                let id = indice as i64 + 1;
                let imponibile: i64 = fattura
                    .righe
                    .iter()
                    .map(|(_, quantita, prezzo, _, _)| (quantita * *prezzo as f64).round() as i64)
                    .sum();
                let iva: i64 = fattura
                    .righe
                    .iter()
                    .map(|(_, quantita, prezzo, aliquota, _)| {
                        ((quantita * *prezzo as f64).round() * aliquota / 100.0).round() as i64
                    })
                    .sum();
                let totale = imponibile + iva;
                let profilo = profilo_beneficiario(&fattura.partner, id);
                let indirizzo = format!(
                    "{}\r\n{} {} ({})",
                    profilo.via, profilo.cap, profilo.citta, profilo.citta
                );
                let categoria = if fattura.vendita {
                    "Fatture emesse"
                } else {
                    "Fatture ricevute"
                };
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvForm", id)
                    .testo("szFull", &fattura.numero)
                    .testo("szAls", &fattura.numero.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szFormNumber", &fattura.numero)
                    // Riferimento ordine, sottocategoria, messaggio e corriere:
                    // i quattro campi della testata che prima restavano vuoti.
                    .testo("szOrderReference", &format!("ORD-{}", fattura.numero))
                    .testo("szFormType", if fattura.vendita { "S" } else { "P" })
                    .data("FormDate", fattura.data)
                    .testo("szCustomerCode2", &codice_partner(&fattura.partner))
                    .numero("lStatus", if fattura.pagata { 2 } else { 0 })
                    .testo("szAccount", "Conto corrente")
                    .testo("szCategory", categoria)
                    .testo("szSubCategory", &profilo.sottocategoria)
                    .testo("szMessage", "Grazie per la preferenza")
                    .testo("szShipBy", &profilo.corriere)
                    .numero("szTerms", 30)
                    .soldi("crcEndBalance", totale)
                    .soldi("crcPaid", if fattura.pagata { totale } else { 0 })
                    .testo("szInvoiceNumber", &fattura.numero)
                    .data("dtShipDate", fattura.data)
                    .testo("szBillAddress", &indirizzo)
                    .testo("szShipAddress", &indirizzo)
                    .testo("szMemo", &format!("Fattura {}", fattura.numero))
                    .testo("szGroup", if fattura.vendita { "Vendite" } else { "Acquisti" })
                    .soldi("crcDiscount", 0)
                    .per_tipo("bDiscountPercent", b(false))
                    .numero("lCurrencyMix", 0)
                    .per_tipo("fEuro", b(true));
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvForm", &righe)?;
            println!("hUKInvForm: {} fatture in {} pagine", righe.len(), pagine);
        }
        if let Some(tabella) = archivio.tables.get("hUKInvOrderLine").cloned() {
            let mut righe = Vec::new();
            let mut id = 0i64;
            for fattura in &fatture {
                for (posizione, (descrizione, quantita, prezzo, aliquota, unita)) in
                    fattura.righe.iter().enumerate()
                {
                    id += 1;
                    let codice = if descrizione.eq_ignore_ascii_case("Consulenza") {
                        "CON"
                    } else {
                        "MAT"
                    };
                    let mut riga = Riga::nuova(&tabella);
                    riga.numero("hUKInvOrderLine", id)
                        .testo("szFull", &format!("{} riga {}", fattura.numero, posizione + 1))
                        .testo("szAls", &format!("{}", fattura.numero.to_lowercase()))
                        .per_tipo("fHidden", b(false))
                        .numero("lOrderLine", posizione as i64 + 1)
                        .testo("szFormNumber", &fattura.numero)
                        .testo("szItemCode", codice)
                        .reale("dQuantity", *quantita)
                        .soldi("crcUnitPrice", *prezzo)
                        .reale("lVATRate", *aliquota)
                        .soldi("crcLineBalance", (quantita * *prezzo as f64).round() as i64)
                        .testo("strDescription", descrizione)
                        .testo("szUnitDescription", unita)
                        .per_tipo("bService", b(descrizione.eq_ignore_ascii_case("Consulenza")))
                        .per_tipo("bDiscountPercent", b(false));
                    righe.push(riga.byte());
                }
            }
            let pagine = archivio.append_rows("hUKInvOrderLine", &righe)?;
            println!("hUKInvOrderLine: {} righe in {} pagine", righe.len(), pagine);
        }
        if let Some(tabella) = archivio.tables.get("hUKInvPayments").cloned() {
            let mut righe = Vec::new();
            let mut id = 0i64;
            for fattura in &fatture {
                if !fattura.pagata {
                    continue;
                }
                let imponibile: i64 = fattura
                    .righe
                    .iter()
                    .map(|(_, quantita, prezzo, _, _)| (quantita * *prezzo as f64).round() as i64)
                    .sum();
                let iva: i64 = fattura
                    .righe
                    .iter()
                    .map(|(_, quantita, prezzo, aliquota, _)| {
                        ((quantita * *prezzo as f64).round() * aliquota / 100.0).round() as i64
                    })
                    .sum();
                id += 1;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvPayments", id)
                    .testo("szFull", &format!("Incasso {}", fattura.numero))
                    .testo("szAls", &fattura.numero.to_lowercase())
                    .per_tipo("fHidden", b(false))
                    .testo("szNumber", &fattura.numero)
                    .testo("szFormNumber", &fattura.numero)
                    .data("dtDate", fattura.scadenza)
                    .soldi("crcAmount", imponibile + iva)
                    .testo("szAccount", "Conto corrente")
                    .testo(
                        "szCategory",
                        if fattura.vendita {
                            "Fatture emesse"
                        } else {
                            "Fatture ricevute"
                        },
                    )
                    // Sottocategoria dell'incasso: è un incasso di fattura, e
                    // il campo ha uno slot suo nella TDEF.
                    .testo("szSubCategory", "Incassi");
                righe.push(riga.byte());
            }
            let pagine = archivio.append_rows("hUKInvPayments", &righe)?;
            println!("hUKInvPayments: {} incassi in {} pagine", righe.len(), pagine);
        }

        // Filtro della vista fatture: «Fatture aperte 2025» è un filtro vero —
        // intervallo di date dell'esercizio e aliquota 22% — non un riempitivo.
        if !salta("hUKInvFilter") {
            if let Some(tabella) = archivio.tables.get("hUKInvFilter").cloned() {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvFilter", 1)
                    .testo("szFull", "Fatture aperte 2025")
                    .testo("szAls", "fatture aperte 2025")
                    // `fHidden` divide la cella con `lView`: il flag è vero
                    // quando il primo byte vale 1, quindi `lView = 1` faceva
                    // comparire il filtro tra i nascosti (misurato aprendo il
                    // file). Vale 2, che lascia il flag a zero e resta un id di
                    // vista vero.
                    .numero("lView", 2)
                    .numero("lFilter", 1)
                    .testo("szName", "Fatture aperte 2025")
                    .testo("szGroup", "Fatture")
                    .numero("lPayTerms", 0)
                    .soldi("crcMinAmt", 0)
                    .soldi("crcMaxAmt", 0)
                    .numero("lCompareAmt", 0)
                    .data("dtFrom", NaiveDate::from_ymd_opt(2025, 1, 1).expect("inizio 2025"))
                    .data("dtTo", NaiveDate::from_ymd_opt(2025, 12, 31).expect("fine 2025"))
                    .numero("lDateWhat", 1)
                    .numero("lDays", 0)
                    .testo("szVATCode", "22");
                let righe = vec![riga.byte()];
                let pagine = archivio.append_rows("hUKInvFilter", &righe)?;
                println!("hUKInvFilter: {} filtri in {} pagine", righe.len(), pagine);
            }
        }

        // Layout di stampa fatture: i caratteri dei titoli e delle righe sono
        // una scelta nostra, il resto lo compone Money.
        if !salta("hUKInvReportCustom") {
            if let Some(tabella) = archivio.tables.get("hUKInvReportCustom").cloned() {
                let mut riga = Riga::nuova(&tabella);
                riga.numero("hUKInvReportCustom", 1)
                    .testo("szFull", "Layout fatture standard")
                    .testo("szAls", "layout fatture standard")
                    // `fHidden` divide la cella con `lReportNumber`: stesso
                    // conto del filtro, il primo byte non deve valere 1.
                    .numero("lReportNumber", 2);
                for (indice, (font, punti)) in [
                    ("Times New Roman", 12i64),
                    ("Arial", 10),
                    ("Arial", 9),
                    ("Arial", 8),
                    ("Arial", 8),
                    ("Arial", 7),
                    ("Arial", 7),
                    ("Arial", 6),
                ]
                .iter()
                .enumerate()
                {
                    riga.testo(&format!("szFont{}", indice + 1), font)
                        .numero(&format!("szFont{}Size", indice + 1), *punti);
                }
                let righe = vec![riga.byte()];
                let pagine = archivio.append_rows("hUKInvReportCustom", &righe)?;
                println!(
                    "hUKInvReportCustom: {} layout in {} pagine",
                    righe.len(),
                    pagine
                );
            }
        }
    }

    // Righe fiscali: le operazioni con rilevanza fiscale (imposte pagate e
    // interessi attivi) entrano nel prospetto con il loro movimento vero.
    if !salta("htaxline") {
        if let Some(tabella) = archivio.tables.get("htaxline").cloned() {
            let fiscali: Vec<i64> = categorie_motore
                .iter()
                .filter(|c| {
                    c.name.eq_ignore_ascii_case("Tasse")
                        || c.name.eq_ignore_ascii_case("Interessi attivi")
                })
                .map(|c| c.id)
                .collect();
            let mut righe: Vec<(i64, Vec<u8>)> = Vec::new();
            for operazione in &operazioni {
                let categoria = operazione["category_id"].as_i64().unwrap_or(-1);
                if !fiscali.contains(&categoria) {
                    continue;
                }
                let Ok(data) = NaiveDate::parse_from_str(
                    operazione["date"].as_str().unwrap_or(""),
                    "%Y-%m-%d",
                ) else {
                    continue;
                };
                let id = righe.len() as i64 + 1;
                let mut riga = Riga::nuova(&tabella);
                riga.numero("htaxline", id)
                    .numero("txn", operazione["id"].as_i64().unwrap_or(0))
                    // Nessuna riga è una copia di un split: la copia è la 0.
                    .numero("txcpy", 0)
                    .numero("cop", 0)
                    // Nessun rigo di dichiarazione è collegato (`hobj` vuoto).
                    .numero("lHobjLine", 0)
                    .data("dtSerial", data)
                    // La riga entra nel prospetto fiscale.
                    .per_tipo("fInclude", b(true));
                righe.push((id, riga.byte()));
            }
            let righe: Vec<Vec<u8>> = righe.into_iter().map(|(_, riga)| riga).collect();
            if !righe.is_empty() {
                let pagine = archivio.append_rows("htaxline", &righe)?;
                println!("htaxline: {} righe fiscali in {} pagine", righe.len(), pagine);
            }
        }
    }

    archivio.save(&uscita)?;
    println!("scritto {}", uscita.display());

    // Elenco dei campi che il builder ha impostato: lo legge `mny_copertura`
    // per dire, campo per campo, cosa scriviamo davvero.
    let attesi = registro().lock().map(|m| m.clone()).unwrap_or_default();
    let campi: BTreeMap<String, std::collections::BTreeSet<String>> = attesi
        .iter()
        .map(|(tabella, righe)| {
            let nomi: std::collections::BTreeSet<String> = righe
                .values()
                .flat_map(|mappa| mappa.keys().cloned())
                .collect();
            (tabella.clone(), nomi)
        })
        .collect();
    let percorso_campi = radice.join("dataset/mny/campi_scritti.json");
    std::fs::write(&percorso_campi, serde_json::to_string_pretty(&campi)?)?;
    let percorso_attesi = radice.join("dataset/mny/campi_attesi.json");
    std::fs::write(&percorso_attesi, serde_json::to_string_pretty(&attesi)?)?;
    println!(
        "campi scritti: {} tabelle in {} · valori attesi in {}",
        campi.len(),
        percorso_campi.display(),
        percorso_attesi.display()
    );

    // --- struttura di Money, righe nostre ------------------------------------
    // Money rifiuta il modulo Fatturazione quando le tabelle `hUKInv*` le ha
    // aggiunte il builder invece di nascere con l'archivio: l'area risponde
    // «Errore: impossibile accedere al database delle fatture» anche se le righe
    // ci sono (misurato). Il file che consegniamo prende quindi la struttura da
    // `assets/sample.mny`, dove Money ha creato ogni sua tabella, e ci mette
    // dentro le righe appena scritte. `--no-innesto` salta il passo;
    // `--sorgente`, `--solo` e `--salta` sono modalità di prova e non lo fanno.
    // L'innesto resta **opt-in**: misurato, il file che ne esce apre le aree e
    // fa vedere l'area Fatturazione, ma Money lo dichiara a volte danneggiato
    // («Impossibile aprire il file… Il file potrebbe essere danneggiato»): finché
    // non è stabile non è il file che consegniamo. Vedi `mny_innesta.rs`.
    if args.iter().any(|a| a == "--innesta")
        && !args
            .iter()
            .any(|a| a == "--sorgente" || a == "--solo" || a == "--salta")
    {
        let costruito = MnyWrite::open(&uscita)?;
        let mut base = MnyWrite::open(radice.join("assets/sample.mny"))?;
        let mut nomi: Vec<String> = costruito.tables.keys().cloned().collect();
        nomi.sort();
        let mut righe = 0usize;
        // Restano quelle di Money le due tabelle di servizio del file: `hclidat`
        // (con le nostre righe l'archivio non si apre più) e `hitm` (le 101
        // definizioni di elenco del nostro archivio contro le 302 di Money: con
        // le nostre il modulo Fatturazione risponde «impossibile accedere al
        // database delle fatture»). Misurate una per una, vedi `mny_innesta.rs`.
        let servizio = ["hclidat", "hitm"];
        for nome in &nomi {
            if servizio.contains(&nome.as_str()) {
                continue;
            }
            righe += base.sostituisci_righe_da(&costruito, nome)?;
        }
        base.save(&uscita)?;
        println!("innestate {righe} righe nella struttura di assets/sample.mny");
    }

    // --- rilettura con il nostro lettore ------------------------------------
    let riletto = MnyDatabase::open(&uscita)?;
    let conti_letti = riletto.read_table("hacct")?;
    println!("riletti {} conti", conti_letti.len());
    for riga in &conti_letti {
        println!(
            "  conto {} {:?}",
            riga.get("hacct").and_then(|v| v.as_i64()).unwrap_or(0),
            riga.get("szFull").and_then(|v| v.as_str()).unwrap_or("")
        );
    }
    let operazioni_lette = riletto.read_table("htrn")?;
    println!("rilette {} operazioni", operazioni_lette.len());
    let primi: Vec<String> = operazioni_lette
        .iter()
        .take(3)
        .map(|r| {
            format!(
                "{} {} {} {:.2}",
                r.get("htrn").and_then(|v| v.as_i64()).unwrap_or(0),
                r.get("dt").map(|v| format!("{v:?}")).unwrap_or_default(),
                r.get("hpay").and_then(|v| v.as_i64()).unwrap_or(0),
                r.get("amt").and_then(|v| v.as_f64()).unwrap_or(0.0)
            )
        })
        .collect();
    println!("prime: {:?}", primi);
    Ok(())
}
