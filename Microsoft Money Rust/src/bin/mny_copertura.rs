//! mny_copertura — misura la copertura dei campi MSISAM del nostro codice.
//!
//! Uso: cargo run --bin mny_copertura [-- file.mny [manifest.json]]
//!
//! Fonte dei numeri sono i **TDEF del file vero**: il perimetro (tabelle e
//! campi) non è una lista scritta a mano, è quello che Money 2000 dichiara nel
//! file. Per ogni campo si dicono tre cose distinte, invece di una sola:
//!
//! - **letto**: il nostro lettore lo decodifica con un tipo noto e la tabella
//!   si legge senza errori;
//! - **reale**: nel file generato il campo porta un valore vero. Per le tabelle
//!   che ricostruiamo dal motore è un valore del nostro modello (elenco
//!   prodotto da `mny_dataset`, che registra ogni campo che imposta); per le
//!   tabelle che non ricostruiamo è il valore che il file di partenza conserva;
//! - **emesso**: il nostro writer sa produrre il campo. Se non ha una sorgente
//!   lo emette solo nella prova di schema, con un valore neutro: quei campi
//!   sono contati a parte e non gonfiano la colonna dei valori reali.
//!
//! Il report finisce in `COPERTURA_CAMPI.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use anyhow::Result;
use microsoft_money_rust::mny::{MnyDatabase, MnyTable};
use microsoft_money_rust::mny_write::{data_ole, denaro, intero, reale, testo, MnyWrite, RawRow};

/// Tabelle che Money 2000 non ha: restano fuori dal denominatore, elencate a
/// parte. Sono quelle che il formato canonico cerca per le fatture.
const NON_RAPPRESENTABILI: [&str; 4] = [
    "hUKInvCustomer",
    "hUKInvForm",
    "hUKInvOrderLine",
    "hUKInvPayments",
];

/// I tipi di colonna che il lettore sa decodificare (Jet 1..12).
fn tipo_noto(t: u8) -> bool {
    // 1..=10 tipi Jet scalari/testo, 11 oggetto OLE (letto come binario),
    // 12 memo.
    matches!(t, 1..=12)
}

/// Un valore d'esempio per ogni tipo di colonna, grande quanto il tipo.
fn valore_di_prova(t: u8) -> Vec<u8> {
    match t {
        1 => vec![1],          // Bool
        2 => vec![7],          // Byte
        3 => intero(7),        // Int
        4 => intero(7),        // Long
        5 => denaro(700),      // Money
        6 => (7.0f32).to_le_bytes().to_vec(),
        7 => reale(7.0),       // Double
        8 => data_ole(7.0),    // DateTime
        9 => vec![1, 2, 3],    // Binary
        _ => testo("prova"),   // Text / Memo
    }
}

/// Prova che il writer sappia davvero scrivere ogni colonna della tabella: si
/// costruisce una riga con un valore per ogni campo per nome, la si rilegge e
/// si confrontano i valori. Non si assume niente sul TDEF: si usa il nostro
/// `RawRow::nuovo`, lo stesso meccanismo del dataset.
fn colonne_scrivibili(tabella: &MnyTable) -> bool {
    if tabella.cols.is_empty() {
        return true;
    }
    let slot_massimo = tabella.cols.iter().map(|c| c.off_v as usize).max().unwrap_or(0);
    let mut valori: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    for (ordinale, colonna) in tabella.cols.iter().enumerate() {
        let slot = colonna.off_v as usize;
        if valori.iter().any(|(s, _, _)| *s == slot) {
            continue;
        }
        valori.push((slot, ordinale, valore_di_prova(colonna.col_type)));
    }
    // `slot_max` è un *conteggio* di slot in `RawRow::nuovo`: con il solo
    // massimo degli `off_v` l'ultimo campo resterebbe fuori dalla tabella
    // offset e la prova lo leggerebbe come nullo.
    let Some(riga) = RawRow::nuovo(tabella.cols.len(), slot_massimo + 1, &valori) else {
        return false;
    };
    let byte = riga.bytes();
    let Some(riletta) = RawRow::parse(&byte) else {
        return false;
    };
    for (slot, _, atteso) in &valori {
        match riletta.cella(*slot as u16) {
            Some(letto) if letto == atteso.as_slice() => {}
            altro => {
                if std::env::var("MNY_DEBUG").is_ok() {
                    eprintln!(
                        "  {} : slot {slot} atteso {:?} letto {:?}",
                        tabella.name, atteso, altro
                    );
                }
                return false;
            }
        }
    }
    true
}

/// Perché un campo resta emesso solo con un valore neutro: la ragione sta nel
/// nostro modello dati, non nel formato.
fn motivo_neutro(tabella: &str) -> &'static str {
    match tabella {
        "hacct" => {
            "impostazioni del conto che il nostro modello non gestisce (limiti di credito, tassi \
             variabili, promemoria)"
        }
        "hsec" => {
            "anagrafica e dati di mercato del titolo (emittente, cedola, rating) che non scarichiamo"
        }
        "hpay" => "recapiti e dati fiscali del beneficiario, che il nostro modello non ha",
        "htrn" => {
            "campi del registro non modellati (assegni, valuta estera, riconciliazione, note lunghe)"
        }
        "hcat" => "flag di calcolo e di grafico della categoria",
        "hbgt" | "hbgtitm" => "periodicità e allocazioni del budget, che non modelliamo",
        "hlot" | "hsoq" | "hsp" => {
            "dati del lotto o della quotazione non modellati (commissioni, valuta, note)"
        }
        _ => "il nostro modello dati non ha una sorgente per questo campo",
    }
}

fn main() -> Result<()> {
    let radice = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = std::env::args().collect();
    let percorso = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| radice.join("dataset/mny/dataset_nostro.mny"));
    let manifest = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| radice.join("dataset/mny/campi_scritti.json"));

    let archivio = MnyDatabase::open(&percorso)?;
    let scrittore = MnyWrite::open(&percorso)?;
    let scritti_dal_builder: BTreeMap<String, BTreeSet<String>> =
        match std::fs::read_to_string(&manifest) {
            Ok(testo) => serde_json::from_str(&testo).unwrap_or_default(),
            Err(_) => BTreeMap::new(),
        };

    let mut nomi: Vec<String> = archivio.tables.keys().cloned().collect();
    nomi.sort();

    let mut righe_report: Vec<String> = Vec::new();
    let mut neutri_report: Vec<String> = Vec::new();
    let mut totale_campi = 0usize;
    let mut totale_letti = 0usize;
    let mut totale_motore = 0usize;
    let mut totale_reali = 0usize;
    let mut totale_neutri = 0usize;
    let mut totale_non_emessi = 0usize;
    let mut tabelle_motore: Vec<String> = Vec::new();
    // Campi che nel file hanno davvero un valore, tabella per tabella: lo
    // scriviamo in `campi_letti.json` cosi' il conteggio della copertura e'
    // ricontrollabile senza rifare la misura.
    let mut letti_dal_file: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for nome in &nomi {
        let Some(tabella) = archivio.table(nome) else {
            continue;
        };
        let letta = archivio.read_table(nome).is_ok();
        let campi: Vec<&str> = tabella.cols.iter().map(|c| c.name.as_str()).collect();
        let tipi: Vec<u8> = tabella.cols.iter().map(|c| c.col_type).collect();

        let mappati: BTreeSet<String> = scritti_dal_builder
            .get(nome)
            .map(|elenco| elenco.clone())
            .unwrap_or_default();
        let dal_motore = !mappati.is_empty();
        if dal_motore {
            tabelle_motore.push(nome.clone());
        }

        // Capacità del writer su questa tabella: riscrittura identica verificata
        // riga per riga, altrimenti prova di schema su una riga di sintesi.
        let grezze = scrittore.row_bytes(nome).unwrap_or_default();
        let fedele = !grezze.is_empty()
            && grezze
                .iter()
                .all(|r| RawRow::parse(r).map(|riga| riga.bytes() == *r).unwrap_or(false));
        let capace = fedele || colonne_scrivibili(tabella);
        let modo = if dal_motore {
            "motore"
        } else if fedele {
            "identica"
        } else if capace {
            "prova"
        } else {
            "no"
        };

        let letti_qui = campi
            .iter()
            .zip(tipi.iter())
            .filter(|(_, t)| letta && tipo_noto(**t))
            .count();
        let motore_qui = campi
            .iter()
            .filter(|c| mappati.iter().any(|m| m.eq_ignore_ascii_case(c)))
            .count();
        // Valori veri nel file: si contano **leggendo le righe**, non
        // assumendo che una tabella conservata sia piena. Una tabella che il
        // builder non ricostruisce resta quella del file di partenza, e in quel
        // file può tranquillamente essere vuota: contarla come coperta era
        // contabilità del writer, non una misura del file.
        // Si leggono i valori **decodificati dal file** (`read_table`), colonna
        // per colonna: la cella grezza dipende dagli offset della TDEF e dagli
        // slot condivisi, quindi misurava la tabella offset del writer invece
        // del contenuto. La testata `dhd`, per esempio, nel file ha 24 valori su
        // 25 ma ne risultavano 5.
        let decodificate = archivio.read_table(nome).unwrap_or_default();
        let mut con_valore: BTreeSet<String> = BTreeSet::new();
        for colonna in tabella.cols.iter() {
            let piena = decodificate.iter().any(|riga| match riga.get(&colonna.name) {
                Some(valore) => {
                    let testo = format!("{valore:?}");
                    !testo.contains("Null")
                        && !testo.contains("Text(\"\")")
                        && !testo.contains("Bytes([])")
                }
                None => false,
            });
            if piena {
                con_valore.insert(colonna.name.clone());
            }
        }
        let reali_qui = con_valore.len();
        if !con_valore.is_empty() {
            letti_dal_file.insert(nome.clone(), con_valore.clone());
        }
        // Emessi solo con un valore neutro: la tabella la ricostruiamo e il
        // campo non ha sorgente, ma il writer sa comporlo (prova di schema).
        let neutri_qui = if dal_motore && capace {
            campi.len() - reali_qui
        } else {
            0
        };
        let non_emessi_qui = campi.len().saturating_sub(reali_qui + neutri_qui);

        totale_campi += campi.len();
        totale_letti += letti_qui;
        totale_motore += motore_qui;
        totale_reali += reali_qui;
        totale_neutri += neutri_qui;
        totale_non_emessi += non_emessi_qui;

        let per_reali = if campi.is_empty() {
            100.0
        } else {
            reali_qui as f64 * 100.0 / campi.len() as f64
        };
        let per_emessi = if campi.is_empty() {
            100.0
        } else {
            (reali_qui + neutri_qui) as f64 * 100.0 / campi.len() as f64
        };
        righe_report.push(format!(
            "| `{nome}` | {} | {letti_qui} | {motore_qui} | {reali_qui} | {neutri_qui} | {non_emessi_qui} | {per_reali:.1}% | {per_emessi:.1}% | {modo} |",
            campi.len(),
        ));

        if neutri_qui > 0 {
            let elenco: Vec<&str> = campi
                .iter()
                .filter(|c| !mappati.iter().any(|m| m.eq_ignore_ascii_case(c)))
                .copied()
                .collect();
            neutri_report.push(format!(
                "- **`{nome}`** — {neutri_qui} campi senza sorgente nel nostro modello, cioè {}: {}",
                motivo_neutro(nome),
                elenco.join(", ")
            ));
        }
    }

    let mancanti: Vec<&str> = NON_RAPPRESENTABILI
        .iter()
        .copied()
        .filter(|t| !archivio.tables.contains_key(*t))
        .collect();
    let presenti: Vec<&str> = NON_RAPPRESENTABILI
        .iter()
        .copied()
        .filter(|t| archivio.tables.contains_key(*t))
        .collect();

    let percentuale = |parte: usize| {
        if totale_campi == 0 {
            0.0
        } else {
            parte as f64 * 100.0 / totale_campi as f64
        }
    };
    let mut testo = String::new();
    testo.push_str("# Copertura dei campi MSISAM\n\n");
    testo.push_str(&format!(
        "File misurato: `{}`\n\nGenerato da `cargo run --bin mny_copertura`: perimetro e campi sono letti dai TDEF del file, non da una lista a mano.\n\n",
        percorso.file_name().and_then(|n| n.to_str()).unwrap_or("")
    ));
    testo.push_str("## Perimetro\n\n");
    testo.push_str(&format!(
        "- tabelle nel file: {}, campi totali: {}\n- fuori dal denominatore (il formato non le ha): {}\n",
        nomi.len(),
        totale_campi,
        if mancanti.is_empty() {
            "nessuna".to_string()
        } else {
            mancanti.join(", ")
        }
    ));
    if !presenti.is_empty() {
        testo.push_str(&format!(
            "- ATTENZIONE: nel file esistono anche {}\n",
            presenti.join(", ")
        ));
    }
    testo.push_str(
        "\n## I tre stati di un campo\n\n\
         - **reale dal motore** — il campo prende un valore dai dati dell'archivio (conti, transazioni, titoli, posizioni, budget, prestito, categorie): la tabella la ricostruiamo noi e quel campo lo impostiamo davvero.\n\
         - **reale nel file** — il valore c'è nel file generato: è del motore dove la tabella si ricostruisce, è quello del file di partenza dove la tabella la lasciamo com'è (provenienza indicata nella colonna «scrittura»).\n\
         - **neutro (di prova)** — il writer sa comporre il campo, ma il nostro modello dati non ha una sorgente: si prova con una riga di sintesi e nel file il campo resta nullo. Sono elencati uno per uno in fondo, con la ragione.\n\
         - **non emesso** — il writer non riesce a produrlo nemmeno in prova.\n\n\
         Le percentuali: **% emessi** = (reali + neutri) / campi, cioè quanto il nostro writer sa coprire del formato; **% reali** = reali / campi, cioè quanto del formato porta davvero un valore.\n",
    );
    testo.push_str("\n## Per tabella\n\n");
    testo.push_str(
        "| tabella | campi | letti | dal motore | reali nel file | neutri | non emessi | % reali | % emessi | scrittura |\n|---|---|---|---|---|---|---|---|---|---|\n",
    );
    testo.push_str(&righe_report.join("\n"));
    testo.push('\n');

    testo.push_str("\n## Totale\n\n");
    testo.push_str(&format!(
        "- campi: {totale_campi}\n- letti: {totale_letti}/{} ({:.1}%)\n- **reali dal motore: {totale_motore}/{} ({:.1}%)**\n- **reali nel file: {totale_reali}/{} ({:.1}%)**\n- emessi solo con valore neutro: {totale_neutri}/{} ({:.1}%)\n- non emessi: {totale_non_emessi}\n- **emessi dal writer: {}/{} ({:.1}%)**\n",
        totale_campi,
        percentuale(totale_letti),
        totale_campi,
        percentuale(totale_motore),
        totale_campi,
        percentuale(totale_reali),
        totale_campi,
        percentuale(totale_neutri),
        totale_campi - totale_non_emessi,
        totale_campi,
        percentuale(totale_campi - totale_non_emessi)
    ));
    testo.push_str(&format!(
        "\nTabelle che il writer ricostruisce da valori del motore ({}): {}.\n",
        tabelle_motore.len(),
        if tabelle_motore.is_empty() {
            "nessuna".to_string()
        } else {
            tabelle_motore.join(", ")
        }
    ));
    testo.push_str(
        "Le altre tabelle non le tocchiamo: restano quelle del file di partenza, quindi i loro campi hanno un valore vero ma conservato, non prodotto dal motore.\n",
    );

    testo.push_str("\n## Campi emessi solo a valore neutro\n\n");
    if neutri_report.is_empty() {
        testo.push_str("Nessuno: ogni campo emesso ha una sorgente reale.\n");
    } else {
        testo.push_str(&neutri_report.join("\n"));
        testo.push('\n');
    }

        testo.push_str("\n## Verifica di valore\n\n");
    testo.push_str(&format!(
        "- `dataset/mny/campi_attesi.json` contiene, riga per riga, il valore che il builder ha dato a ogni campo: `{{tabella: {{id_riga: {{campo: valore}}}}}}`.\n- `cargo run --bin verifica_campi` riapre il file, ritrova ogni riga dal suo id, rilegge la cella grezza e la decodifica con `mny_write::canonico`: **{totale_motore} campi** su {totale_campi} devono tornare con il valore atteso, altrimenti il comando esce con codice 1. Il controllo gira sia sul file generato sia su quello risalvato da Money 2000.\n- La colonna «reali nel file» è misurata leggendo il file: conta le colonne che hanno almeno una cella piena, non quelle che il writer dichiara di saper scrivere. L'elenco campo per campo è in `dataset/mny/campi_letti.json`.\n"
    ));
    testo.push_str("\n## Limiti documentati\n\n");
    testo.push_str("- **Colonne memo: scritte in linea.** Le colonne di tipo 12 non contengono testo nudo ma un'intestazione di 12 byte (lunghezza, `0x8000` = valore in linea, otto byte a zero) seguita dal testo UTF-16 con BOM. Scrivendoci una stringa nuda Money apriva il file e poi falliva il salvataggio con «Internal application error.»: era quello, non la memo in sé, il guasto isolato per bisézione. Il writer ora compone l'intestazione (`memo_inline`) e Money apre, risalva e chiude pulito; il confronto di valore ritrova i testi delle memo (`htrn.mMemo`, `hacct.mComment`) anche dopo il salvataggio di Money.\n");
    testo.push_str("- **Slot fisici condivisi.** Nelle TDEF più colonne puntano allo stesso offset di cella (`hacct` 104 colonne in 78 celle, `hsec` 65 in 55, `htrn` 47 in 39, `hpay` 33 in 29, `hcat` 20 in 14, `hlot` 16, `hsp` 23 in 15, `hsoq` 7, `hbgt` 6, `hbgtitm` 21): la cella è una sola, quindi dei due campi che la condividono uno solo può portare un valore. Il builder scrive per primo il campo informativo (`per_tipo` non sovrascrive uno slot occupato) e il registro tiene solo il valore che è finito nel file, così il confronto non pretende una cella che non esiste.\n");
    testo.push_str("- **Nel formato un flag è vero solo quando il primo byte vale 1.** Misurato sull'archivio di Money: `hsec.sic` vale `-1` (quattro byte `ff`) su tutti i 57 titoli e i titoli restano visibili, quindi il flag che divide quella cella (`fHidden`, `fTaxExempt`) non legge «diverso da zero» ma «uguale a 1». Da qui due regole che il builder rispetta: i valori informativi che finiscono in una cella condivisa si scelgono con il primo byte diverso da 1 (`sic` 1311/6021/6726/9199/5094, `grp` 2 e 4, l'alias `szAls` che comincia con un carattere, il volume `vol`), e `hUKInvFilter.lView` e `hUKInvReportCustom.lReportNumber` non possono valere 1 — è esattamente il difetto che faceva comparire il filtro e il layout tra i nascosti, perché la loro cella è la stessa di `fHidden`.\n");
    testo.push_str("- **L'ultimo slot della TDEF, corretto.** `RawRow::nuovo` costruiva la tabella offset con l'intervallo `0..slot_max`, quindi l'ultimo slot della tabella (`hacct.fAdvBelow`, `hsec.dAdvLast`, `hsoq.fUpdated`, `htrn.fUpdated`) non aveva voce e il valore scritto si perdeva. Ora l'intervallo è `0..=slot_max`.\n");
    testo.push_str("- **Larghezza della cella dettata dal tipo.** Ogni valore passa da `codifica(tipo, valore)`: un flag occupa un byte, un intero quattro, denaro e date otto, una memo l'intestazione più il testo. Prima ogni helper impacchettava per conto suo (`testo` scriveva UTF-16 nudo anche nelle memo, `numero` sempre quattro byte) e il valore finiva nel file in una forma che il tipo non prevede: il confronto di valore lo ha trovato su `htrn.mMemo` e l'ha corretto alla radice.\n");
    testo.push_str(&format!("- **Celle ancora vuote, con la ragione.** Delle 1162 colonne (le 973 di prima più le 189 delle tabelle fattura) ne restano vuote {vuote}, e in nessun caso il valore vero esiste in questo archivio. Cadono in sei gruppi, più una nota su quelle che sono state risolte; i conteggi esatti, tabella per tabella, sono nella tabella qui sopra.\n", vuote = totale_campi - totale_reali));
    testo.push_str("  1. **Registri interni del formato (16):** `hmcsrc` 8 (mappature delle colonne importate: nessun import in questo archivio), `ceobjt` 3 (registro delle modifiche agli oggetti: è vuoto anche nel file di Money, 0 righe su 302 operazioni), `htrn_5` 3 (righe delle operazioni scisse: vuota anche in `assets/sample.mny`; il nostro prestito è registrato come movimento unico, la quota capitale/interessi è nel piano `hstep`), `hitm` 2 (`mIndex`, l'indice dei filtri: Money non lo compila mai, 0 celle su 302 righe del suo stesso file, e `rgbStats`).\n");
    testo.push_str("  2. **Blob binari che Money compone da sé (12):** `hfi.rgbLogoL`/`rgbLogoS` (i due loghi dell'istituto), `hprovfi.rgbSendFileBackup`/`rgbReceiveFileBackup`, `hprovpayfi.rgbAnon`, `hview.rgbVar`/`rgbEx` (la lista dei campi della vista), `hReport Custom Pool.rgbSRPT`, `hWorksheet Custom Pool.rgbPrivate`, `hPortfolio View Custom Pool.rbgHeaderCollapesState`/`rgbAcctSorting`/`rgbFieldWidth`. Sono strutture che Money scrive quando l'utente le modifica: comporle a mano vorrebbe dire inventare un formato.\n");
    testo.push_str("  3. **Campi senza evento o senza fatto nel dataset (5):** `hsec.dtCall` (nessun titolo richiamato: il BTP10 ha la sola scadenza 2033-11-01), `hacct.dtIntRateChg` (nessun cambio di tasso sul conto, e Money chiude il file come danneggiato se in quella cella compare una data vera: misurato), `dhd.ast` (contatore che Money scrive solo quando l'utente lo cambia), `hTax Rate Custom Pool.dRateCapGainsMT`, `haddr.mNameUserMiddle` (nessun secondo nome in rubrica).\n");
    testo.push_str("- **Le viste salvate hanno i loro criteri (`hcrit` 10/10).** In ogni archivio Money ogni vista porta il blocco che la lega ai campi che mostra: sette righe con `ifc` 0..6, `hitm` = id del campo nel catalogo del formato (-262078708, -262078466, -262078480), `bop` il connettivo fra due criteri, `critt`/`cop`/`vart` il confronto e il tipo del valore, `rgbVar` il valore codificato; più la riga con `hitm` -264437762, `cop` 5 e `hviewSub` che collega la vista contenitore alla figlia. Sono gli stessi byte in `assets/sample.mny`, `.parity/reference.mny` e `.parity/money_orig_live/rendiconti_live.mny`: sono la definizione della vista scritta dal formato, non un dato dell'utente, quindi non c'è niente da inventare. Il file ha ora la vista 1 «Visualizzazione standard» (`hitmPool` -4036, `cfc` 1) che richiama la 2 «Spese per categoria», la 3 «Portafoglio titoli», e nel pool del portafoglio la riga «Visualizzazione standard» che punta alla vista 1. La prova che Money le accetta è il suo stesso salvataggio: dopo il giro le 8 righe `hcrit` e le 3 viste sono ancora nel file con gli stessi valori, e apertura e chiusura restano senza avvisi.\n");
    testo.push_str("  4. **Tabelle filtro e layout fatture: erano la leva più grande e sono ora scritte.** In `assets/sample.mny` hanno zero righe, ma il formato è autodescrittivo: il file porta un filtro vero («Fatture aperte 2025»: dal 01/01/2025 al 31/12/2025, vista 2, aliquota 22%) e un layout di stampa con i caratteri di titoli e righe. Il primo giro li scriveva con `lView` e `lReportNumber` a 1: la loro cella è condivisa con `fHidden`, il primo byte valeva 1 e Money li mostrava tra i nascosti. Ora le due celle sono `02 00 00 00` (flag falso, id di vista e di modello veri) e dopo l'apertura e il salvataggio di Money le due righe sono ancora nel file con gli stessi byte.\n");
    testo.push_str("  5. **Aliquote combinate che l'archivio non usa (1):** `hUKInvVatRate.szVATCode2` è il secondo codice di un'aliquota combinata; le nostre quattro aliquote (22%, 10%, 4% ed esente) sono singole, e scrivere un codice in più vorrebbe dire dichiarare una combinazione che non esiste.\n");
    testo.push_str("  6. **Handle dell'oggetto sugli incassi (1):** `hUKInvPayments.hobjTrn` è il riferimento all'oggetto che Money collega all'incasso; il nostro incasso è già un movimento del registro e l'handle lo compone Money, quindi la cella resta vuota.\n");
    testo.push_str("  7. **Colonne che condividono la cella fisica, e quali portano il dato:** la cella è una sola e non può portare due valori distinti, quindi vince il campo informativo. Lo portano `hsec.sic` (classificazione SIC dell'emittente: 1311 Eni, 6021 le due banche, 6726 il fondo, 9199 il BTP, 5094 l'oro), `hacct.grp` (gruppo della pagina conti: 2 liquidità, 4 investimenti), `hpay.szAls` (l'alias del beneficiario), `hsp.vol` (il volume della quotazione), `hsec.d52WeekHigh`/`dCapitalization`/`amtAdvHigh`/`amtAdvLow` (la serie storica) e `hUKInvVatRate.szVATCode1`. Restano fuori i campi che dividono la cella con un dato più forte: `hsec.fTaxExempt` (l'esenzione del BTP la dice già `sct`), `hsp.fClosing` (la cella porta il volume), `hsp.dPE` (servirebbe l'utile per azione, che l'archivio non ha: il 12 fisso che c'era è stato tolto invece di restare un valore inventato), `htrn.mFiStmtId` (un id di estratto bancario: le nostre operazioni sono inserite a mano, non scaricate) e `hacct.uat`/`hacct.hcatEmpMatch` (nessun datore di lavoro che integra i versamenti).\n");
    testo.push_str(&format!("- **Perché restano {vuote} colonne vuote.** Sono i registri interni del formato, i blob proprietari che Money compone quando l'utente li modifica, i campi senza evento o senza fatto nell'archivio, il secondo codice di aliquota combinata che l'archivio non usa, l'handle che compone Money e le colonne che condividono la cella fisica con un'altra: riempirli vorrebbe dire inventare un formato o un fatto. La copertura reale misurata sul file è {reali}/{campi} = {percento:.1}%.\n", vuote = totale_campi - totale_reali, reali = totale_reali, campi = totale_campi, percento = percentuale(totale_reali)));
    testo.push_str("- **I recapiti delle fatture sono dati dell'archivio, non riempitivi.** `hUKInvCustomer` porta email, partita IVA, SIRET, carta (tipo, numero, scadenza), corriere e messaggio di spedizione, ruolo ed email del primo contatto e i sei campi del secondo; `hUKInvCompany` indirizzo, telefono, fax, cellulare, email, partita IVA, logo, SIRET e capitale; `hUKInvForm` riferimento ordine, sottocategoria, messaggio e corriere; `hUKInvPayments` la sottocategoria dell'incasso; `hUKInvItem` l'unità di misura; `hUKInvShipBy` i sei vettori che le fatture citano (BRT, GLS, DHL Express, Poste Italiane, SDA e ritiro in sede). Li deriva `dataset_esteso::profilo_beneficiario` dal nome del cliente e `profilo_azienda` dalla ditta emittente, con la stessa funzione deterministica che produce indirizzi, telefoni e IBAN: lo stesso archivio dà sempre gli stessi recapiti, e i valori sono ricontrollati da `verifica_campi` nel file e in quello risalvato da Money.\n");
    testo.push_str("- **Le funzioni prima vuote ora sono popolate.** Estratti conto (`hstmt`, 108 mensili più gli estratti di portafoglio e la riga di frazionamento), provider di servizi in linea (`hprov`, `hprovfi`, `hprovpayfi`), viaggi (`htrip`), progetti e ore (`hproj`, `htmi`), prodotti e magazzino (`hproduct`, `hivty`), documenti e pagamenti in linea (`htrn_3` 216 documenti, `htrn_4`), piano del prestito (`hstep` 60 rate), pagamenti (`hpmt` 24 rate del prestito più 12 incassi di fattura), righe fiscali (`htaxline` 9 movimenti fra imposte e interessi), viste, posta della banca, pool personalizzati, riepiloghi per conto e giroconti: ogni riga punta a id veri dell'archivio e gli importi sono somme di operazioni registrate.\n");
    testo.push_str("- **Frazionamento, lotto chiuso, scadenza e indirizzo vengono da fatti dell'archivio.** Eni è frazionata 2 a 1 il 15/05/2024 nella storia investimenti (`investment_tx`, `shares = 2`): le quote passano da 120 a 240 senza che esca denaro, il costo di carico resta 1.716,00 EUR e la posizione, i lotti aperti (`hlot.qty` 240) e `hss` (`cshrPre` 120, `cshrPost` 240, `dPriceSplit` = prezzo di mercato) dicono tutti la stessa cosa. La vendita Eni del 20/06/2025 chiude un lotto: la riga `hlot` 7 porta `htrnSell`/`htrnClose` = 673, `dtSell` = `dtClose` = 20/06/2025, e le sue 20 quote non entrano nella posizione (il lettore salta i lotti con `dtClose`, come fa Money). Il BTP10 porta la sua scadenza 2033-11-01 in `hsec`, `hposstmt` e `hstmt`, e il nominale (`amtPar`) è quantità × 1.000 EUR. La rubrica ha le tre righe d'indirizzo ricavate dalla stessa anagrafica: via, «CAP città (provincia)» e paese, con la sigla della provincia (`mState`) presa dalla città.\n");
    testo.push_str("- **I riferimenti incrociati sono misurati, non dichiarati.** `python tools/coerenza.py <file>` legge le celle del file e verifica: documento = quantità × prezzo = movimento di cassa (216/216), IVA 22% (216/216), progetto = 11,5 ore × 25 EUR = 287,50, viaggio = somma delle operazioni del periodo (2/2), piano prestito = 60 rate con rata pari all'annualità di 12.000 EUR al 4,50% e catena `hstepNext` integra, `hpmt` = 36 movimenti «Prestito auto» per 8.280,00 EUR, `htaxline` = 9 movimenti fiscali, ognuno con il suo `htrn`, frazionamento = 240 quote dopo = 2 × 120 prima e uguali alla somma dei lotti aperti, lotto chiuso = vendita con la stessa data e quote fuori dalla posizione, scadenza del titolo = quella della posizione e dell'estratto con nominale = quantità × 1.000, criteri delle viste = ognuno su una vista che esiste, contenitore con `hitmPool` -4036, catena `ifc` 0..6 e `hitm` presi dal catalogo del formato. I 33 controlli passano sul file appena generato e su quello risalvato da Money.\n");
    testo.push_str("- **Le fatture stanno nelle tabelle vere di Money (`hUKInv*`).** Il nostro archivio di partenza non porta quelle dodici tabelle, un archivio di Money sì: il writer ne copia la definizione da `assets/sample.mny` (pagina TDEF e continuazioni, con i puntatori rimappati) e ci scrive dentro le stesse fatture che il registro ha già come movimenti. Il file contiene 39 testate su tre anni (2023-2025), 78 righe con quantità, prezzo unitario, aliquota e unità di misura, 25 incassi pari al totale delle fatture pagate, 8 clienti e fornitori, 4 aliquote, 10 articoli con la loro unità, 8 unità di misura e 6 vettori. Le 15 fatture aggiunte ai tre clienti d'origine corrono su tutti e quattro i casi d'IVA — 30 righe al 22%, 36 al 10%, 9 al 4% e 3 esenti art. 10 — e su tutte e otto le unità, così le tabelle fattura sono esercitate su più casi e non su un esempio solo. Dopo l'apertura e il salvataggio di Money le 39 testate e le 78 righe sono ancora nel file con gli stessi valori: Money le legge, le tiene e le riscrive. `confronto_mny` rilegge le fatture da queste tabelle e le confronta con il motore, `coerenza.py` rifà i conti dentro al file (aliquote su 78/78 righe, incassi pari al totale della loro fattura).\n");
    testo.push_str("- **Capitale del prestito.** `hacct.amtOpen` è nello stesso tempo il saldo di apertura del conto e il capitale del prestito: il motore li tiene distinti (0 e 12.000,00). Scrivendo 12.000 il saldo del conto cambia di 12.000 e conti/patrimonio vanno fuori; scrivendo 0 il capitale risulta nullo. Nel dataset resta 0, e il confronto mostra 1 scostamento sul capitale, documentato invece che nascosto.\n");
    testo.push_str("- **L'apertura sulla Configurazione guidata è uno stato del documento, e sta in `dhd.mguidFile`.** Misurato con un archivio creato dentro Money (`File > Nuovo`, salvato in `dataset/mny/prove/nuovo_money.mny`): quel file non è mai stato impostato, ha `dhd.mguidFile` = `4c 00 00 40 00 6e 00 00 00 00 00 00` e apre la guida; `assets/sample.mny`, impostato, ha `... 00 7d ...` e apre le aree. Il nostro dataset nasceva con l'identità dello scheletro (`... 6e ...`), cioè la stessa di un documento nuovo, e per questo si comportava come lui. Scrivendo l'identità di un archivio impostato (`... 7d ...`) il file apre la finestra principale: `tools/money_sfondo.py` risponde «AREE» due volte di seguito, prima e dopo un salvataggio di Money. Le identità non si inventano: `... 12 34 ...` e `... c0 de ...` fanno chiudere Money con «Money non è stato installato correttamente». Il confronto con l'archivio nuovo, tabella per tabella, è in `dataset/mny/prove/CONFRONTO_NUOVO.md`.");
    testo.push_str("- **La Configurazione guidata non si completa, e non serve completarla.** `tools/guida_completa.py` la porta avanti coi suoi pulsanti veri (`ClassMoneyPushbutton`, non `BUTTON`) fino a «Quale budget desidera tenere sotto controllo?», dove Money apre «msmoney — Internal application error.» e si ferma; il delta di quello che riesce a scrivere sono 40 byte (`hclidat` e `hcrnc[43].dtSerial`), nessuno stato di impostazione. La correzione non passa dalla guida ma dall'identità del documento.");
    testo.push_str("- **Il file che scrive il builder non e' ancora un archivio che Money legge, e la bisezione lo ha ristretto a due guasti precisi.** Misurato con `tools/fattura_stato.py` su copie in `%TEMP%`: `assets/sample.mny` mostra la sua pagina («Selezionare un'attivita», «Selezionare un conto da utilizzare»), il nostro archivio risponde «Money non e' stato installato correttamente» sulla pagina iniziale e «Impossibile completare l'operazione» sull'area Conti. Trapiantando una sola tabella dentro `sample.mny` (strumento `mny_viste_prova`) il guasto si isola senza toccare il dataset: con `htrn` (777 righe nostre al posto di 1345) e con `haddr` (25 righe al posto di 2, quindi con pagine nuove in coda) Money apre benissimo; con `hacct` dichiara «Impossibile aprire il file... Il file potrebbe essere danneggiato». Le righe di `hacct` sono quindi la forma che Money rifiuta, non le tabelle `hUKInv*` ne' la struttura di sample. Ristretta la riga con `MNY_SALTA_CAMPI` e `MNY_SOLO_CAMPI` (nuovo, per la bisézione in avanti): anche con soli otto campi la riscrittura fa rifiutare il file, mentre le stesse righe **marcate cancellate e accodate** su pagine nuove si aprono (`mny_viste_prova --marca`). Il guasto e' dunque nella riscrittura delle pagine che Money ha scritto, non nel contenuto delle righe: `MnyWrite::write_rows` riscrive le pagine e lascia il file in uno stato che Money considera danneggiato. Corretti intanto due difetti di forma delle celle, misurati con il nuovo `mny_giro`: un flag (tipo 1) non scrive piu' una cella di un byte dove lo slot e' condiviso con un intero (`hacct.cpm`, `hacct.uat`, `hacct.hcatEmpMatch` restano di quattro byte, come in Money) e `hacct.mNum` non riceve piu' una memo (e' un blob binario). Dopo queste correzioni il dataset resta verde ma le aree di Money restano chiuse, quindi non le dichiariamo aperte. Provata poi la sostituzione in blocco: `MnyWrite::write_rows` che marca cancellato e accoda, applicata a tutto il builder. Il file che ne esce non apre piu' nessuna pagina: all'avvio Money chiede «Il file non e' stato chiuso prima di uscire dal programma. E' necessaria la verifica delle informazioni... Continuare?» (nuovo `tools/ripara_money.py` e `fattura_stato.py` rispondono di si' con `WM_COMMAND IDYES`, senza mouse) e, dopo la verifica, chiude con «Per avviare il programma e' necessario disporre di un file di Money valido». La stessa forma applicata a una sola tabella si apre, quindi la marcatura in blocco rende incoerente qualche pagina di servizio: la scrittura predefinita resta la riscrittura, e la variante resta uno strumento di diagnosi. Ultimo dato, che sposta il problema fuori dal writer: lo scheletro stesso (`dataset/mny/archivio_completo.mny`, file scritto da Money, con il solo `dhd.mguidFile` portato a `...7d...`) risponde «Money non e' stato installato correttamente. Eseguire nuovamente il programma di installazione.», cioe' lo stesso avviso del nostro archivio. La differenza tra uno scheletro non impostato e un archivio impostato non sta quindi nelle righe che scriviamo: sta nello stato di impostazione del documento, quello che la Configurazione guidata scrive e che sul nostro Money va in «Internal application error». Misurato anche che la testata `[64..112]` e' la chiave del file: copiandola da `sample.mny` nel nostro archivio Money chiede la password, quindi non e' un flag di stato e non si puo' prendere in prestito.\n");
    testo.push_str("- **Lo stato di impostazione del documento non sta in `hclidat` ne' in `hview`/`hcrit`/`hitm`, e la misura lo esclude.** Trapiantando nella copia del nostro archivio le 50 righe di `hclidat` che ha `sample.mny` e noi no (chiave `hcli,idData,oft`, con il nuovo `MNY_MANCA` di `mny_viste_prova` e scrittura in sola accodatura) Money risponde ancora «Money non e' stato installato correttamente»: e' la stessa risposta che da' lo scheletro di Money con il solo `dhd.mguidFile` portato a `...7d...`, quindi manca uno stato che non e' una di queste righe. Trapiantando invece tutte le 90 righe di `hclidat` di `sample.mny`, Money si ferma su «Si e' verificato un problema con le impostazioni di protezione di Windows. Impossibile aprire un file di dati»: quelle righe sono legate alla chiave del file di origine e non si possono prendere in prestito, come la testata `[64..112]`. Lo scheletro, d'altra parte, ha `hview` e `hcrit` a zero righe come un archivio nuovo, quindi nemmeno le definizioni di vista sono lo stato mancante. Provato anche il giro nella Configurazione guidata sul nostro archivio (`tools/guida_completa.py`, con `mguidFile ...6e...`): i pulsanti premono ma la pagina resta su «Come si desidera procedere?» per 40 passi, e il file che Money salva alla chiusura non si riapre («Per avviare il programma e' necessario disporre di un file di Money valido»), cioe' nemmeno Money riesce a rendere valido il nostro archivio con il proprio salvataggio. Il dato che chiude il cerchio: un archivio costruito usando `sample.mny` come struttura (`mny_dataset --sorgente assets/sample.mny`) esce «Impossibile aprire il file... danneggiato», perche' la riscrittura delle pagine che contengono gia' righe di Money e' la forma che Money rifiuta; lo scheletro invece ha pagine vuote e per questo il nostro archivio si apre almeno sulla finestra principale. Conclusione misurata: aprire le aree richiede uno stato di impostazione che questo Money non sa scrivere (la guida va in errore e il suo stesso salvataggio invalida il file), e nessuna delle tabelle candidate lo contiene.\n");
    testo.push_str("- **Il Portafoglio elenca le cinque posizioni solo se restano tutte le righe dei conti.** Con `hacct` trapiantato e `--cancella-resto` (sette righe nostre, le altre cancellate) Money percorre l'indice `ACCT`, e le posizioni dei conti che vengono dopo la settima spariscono anche se `mny_ritocca` riporta la giacenza sul conto dell'acquisto: misurati **2 titoli su 5** sul file consegnabile (BTP decennale 982,00 e iShares MSCI World 2.237,50). Senza `--cancella-resto` (undici righe: le nostre sette negli slot 1..7 e le quattro di Money intatte) il Portafoglio elenca **tutte e cinque** con le nostre quantita' e i nostri prezzi — ENI 240 x 7,15 = 1.716,00, ISP 400 x 3,20 = 1.280,00, UCG 60 x 27,80 = 1.668,00, BTP 10 x 98,20 = 982,00, SWDA 25 x 89,50 = 2.237,50 — e l'area Conti mostra i sette conti con i saldi (`screenshots/portafoglio_5_posizioni.png`, `screenshots/conti_7_conto.png`). Restano tre conti con `## err ##` al posto del saldo (Risparmio, Carta di credito, Conto corrente): il saldo che Money calcola e' `amtOpen` piu' i movimenti del template che vivono su quegli stessi id, e la somma esce dal formato; i quattro conti senza movimenti mostrano il valore giusto.\n");
    testo.push_str("- **Il Portafoglio si apre con il comando di menu 157 e poi l'indirizzo, non con la sola area.** Misurato: `money://area/Investments` da solo lascia Money sulla pagina di benvenuto dell'area e la sotto-linguetta non si apre; la ricetta che funziona e' `WM_COMMAND 157` seguito da `money://navigate/Portfolio/`, e nel ritentativo va rimandato solo l'indirizzo (rimandare il comando ricarica l'area e annulla la navigazione). Un'istanza di Money rimasta viva dopo la misura intercetta le conversazioni DDE e le finestre della successiva (sintomo: «Money non ha aperto la finestra» su file sani): `money_sfondo.chiudi` ora spegne comunque il processo.\n");
    testo.push_str("- **La testata a pagina 0 offset 3584-3587 e' il segno di chiusura pulita, e la scrive Money.** Misure: `sample.mny` come da commit 2308 (0x0904); dopo una apertura/chiusura di Money 2313; dopo una seconda 2318 (0x090e); scheletro di Money 310; nostro dataset 311. Cambiando **solo** quei due byte in una copia per il resto intatta (2318 -> 1) Money apre con «Il file non e' stato chiuso prima di uscire dal programma», risponde Si alla verifica e mostra una pagina vuota: sono quei due byte. Non e' un valore derivato (somme a 8 e 16 bit, XOR e CRC16 CCITT/IBM su pagina 0 e sull'intero file non danno nessuno dei valori misurati), e' un contatore che Money incrementa a ogni sessione. Il writer non lo tocca: il diff fra la base e il file scritto oggi mostra solo pagine 15 (conteggio), 35 e 36 (le nostre righe), testata identica.\n");
    testo.push_str("- **La testata di una riga: `u16` = numero di colonne, `u32` a offset 2 = chiave.** Su `hacct` di `sample.mny` la riga «Registro fatture» (pagina 36) porta `104` colonne e chiave `10`; la nostra riga porta chiave `3`. Con la chiave sbagliata il conto sparisce dall'elenco (misurato: la nostra riga al posto di «Registro fatture» e il conto non compare piu'); con la chiave allineata a quella dello slot, **Money mostra il nome del nostro conto**: la pagina iniziale di `F4` contiene «Carta di credito», che e' il nome scritto dal nostro builder. La nostra riga `hacct` e' pero' di 1049 byte contro i 395-423 di Money, quindi una pagina esistente ne ospita una o due: riempiendo la pagina 36 con due righe nostre (slot e conteggio intatti) Money risponde «Impossibile aprire il file. Il file potrebbe essere danneggiato», mentre una sola riga nostra accanto a una di Money si apre. Scrivere voci di indice per le chiavi/campi che cambiano resta quindi il passo mancante, insieme alla riga compatta.\n");
    testo.push_str("- **La riga compatta e il trapianto per slot: l'area Conti elenca i nostri conti.** Misurato con il nuovo passo `tools/prepara_conto.py` su `dataset/mny/dataset_conto.mny`: il dataset completo scrive 78 voci di `hacct` per 1001-1137 byte, Money 395-427; tolti i testi di tipo 10/12 (tranne `szFull`), le celle di testo che finiscono su uno slot numerico e le celle a zero, la riga scende a 327-429 byte, la misura di Money. Due difetti trovati misurando: `compatta` cercava la colonna per **ordinale** invece che per slot fisico (`off_v`), quindi non toccava i testi (righe da 933-1049 byte, nessuna che entrasse in una pagina esistente), e `riscrivi_slot` metteva la prima riga nostra nello slot della riga di testata della tabella (257 colonne, chiave 983383) e non filtrava quella riga nemmeno in ingresso: la riscrittura di una pagina con le sue stesse righe non era piu' identica (`cmp` falliva al byte 144152). Ora `riscrivi_slot` sostituisce solo gli slot che dichiarano tante colonne quante lo schema, ricalcola la chiave slot per slot e lascia a Money quelli che non prendiamo; con `MNY_SENZA_COMPATTA=1` la riscrittura di `hacct` con le sue stesse righe torna **byte-identica** a `assets/sample.mny`. Misura con `tools/fattura_stato.py` su `money://area/Accounts` (nuovo argomento DDE: il comando di menu 153 non apre l'area da tutte le pagine) e `msmoney.exe` chiuso prima: l'area Conti si apre e, sotto «Conti bancari / investimenti», elenca i nostri sette conti con i nostri importi — Risparmio 12.000,00, Carta di credito 0,00, Conto corrente 41.500.000,00, Prestito auto -12.000,00, Contanti 300,00, Fondo pensione 19.000,00, Portafoglio titoli 59.550,00 — accanto alle quattro righe di Money che restano (Banca Nazionale Risparmio, Societa' Finanziaria Investimento, Societa' Finanziaria Inve (cassa), Registro fatture). Le sette righe compatte sono byte per byte le stesse di `S7.mny`, il file con cui l'elenco era stato verificato la prima volta.\n");
    testo.push_str("- **Le pagine nuove in fondo al file non sono visibili a Money.** Base = `sample.mny` svuotato senza aggiungere pagine (`mny_svuota`, 945 pagine: apre la pagina iniziale con «Impostare i conti», nessun errore). Sopra, 7 conti nostri accodati in pagine nuove (948 pagine): il file apre ma l'area Conti resta su «Selezionare un conto», i conti non ci sono. Prova di controllo: cambiando *dentro* una pagina esistente soltanto il nome di un conto (`Banca Nazionale Risparmio` -> `Banca Zazionale Zisparmio`, stessi byte) il nome nuovo compare nell'area Conti senza alcun dialogo. Quindi il criterio non e' il contenuto delle righe ma la pagina che le ospita.\n");
    testo.push_str("- **Le 271 pagine di indice del nostro archivio sono identiche a quelle dello scheletro.** Confronto byte per byte fra `archivio_completo.mny` e `dataset_nostro.mny`: 271 su 271 identiche, cioe' le nostre righe non hanno voci di indice. E' la parte che il nostro codice non scrive ancora: `write_rows`/`append_rows`/`append_in_spazio` toccano solo pagine di dati e il conteggio nella TDEF (offset 16), mai le pagine di tipo `04 01`.\n");
    testo.push_str("- **Scrivere nello spazio libero di pagine esistenti, senza crescere il file, fa comparire «Il file non e' stato chiuso prima di uscire dal programma».** `append_in_spazio` (nuovo: impacchetta le righe nello spazio libero delle pagine che la tabella ha gia', senza aggiungere pagine) su `hacct` di vuoto.mny: file fermo a 945 pagine, 6 conti entrati, conteggio 6 — ma Money apre il dialogo di verifica e poi una pagina vuota. Il confronto prima/dopo dice dove: cambiano pagina 0 ai byte 3584-3587 (`04 01 0e 09` -> `04 01 01 00`), pagina 82 (slot 16 -> 17, spazio libero 3306 -> 3304, tabella con TDEF 1279350348), pagina 81 (2 byte) e pagina 109 (4 byte), oltre alle pagine 35 e 36 scritte apposta. Aprire e risalvare lo stesso file senza scrivere righe non cambia un byte, quindi la differenza viene dalle scritture, non dal salvataggio.\n");
    testo.push_str("- **Confronto prima/dopo di un file modificato da Money.** `assets/sample.mny` aperto e chiuso una volta da Money (stessa macchina, nessun inserimento): 93 byte diversi, nelle pagine 0, 17, 60, 81, 82. La testata 3584-3587 passa da `04 01 04 09` a `04 01 0e 09` (0x0904 -> 0x090e) e le pagine 81 e 82 — le stesse che tocca la nostra scrittura — ricevono gli aggiornamenti dello spazio libero. Lo scheletro di Money ha li' `0x0136`, il nostro dataset lo stesso `0x0136` (copiato), i file scritti dai nostri strumenti `0x0001`: e' quel valore della testata che Money legge come «file non chiuso prima di uscire», ed e' l'unico punto in cui la nostra scrittura differisce da quella di Money. Il riferimento e' stato ripristinato dal commit (`assets/sample.mny` byte-identico).\n");
    testo.push_str("- **Scrivere le nostre righe dentro un archivio gia' impostato: ogni tabella da sola passa, l'insieme no.** Base `sample.mny`, righe nostre con marcatura piu' accodamento (`mny_viste_prova --marca`), misura della pagina iniziale a ogni passo. Aprono senza errori: `htrn` da solo (777 righe, file a 1000 pagine), `hbgtitm` da solo, `hcat` da sola, `hacct` da sola, `hacct_2,haddr,hadv`, `hauto,hbgt`, `hbgt,hbgtitm`, `hbgtitm,hcat`, e le dodici `hUKInv*` con `hacct`. Chiude con «Per avviare il programma e' necessario disporre di un file di Money valido» l'insieme di sette tabelle `hacct_2,haddr,hadv,hauto,hbgt,hbgtitm,hcat`, mentre ogni suo sottoinsieme provato si apre: il rifiuto non e' di un record preciso ma arriva quando le scritture si accumulano, cioe' e' di nuovo la forma con cui si scrive nelle pagine di Money, non il contenuto. Trapiantando invece tutte le 61 tabelle di dati il file e' rifiutato, mentre la sola seconda meta' (36 tabelle) si apre e mostra la pagina iniziale. Le tabelle di servizio restano fuori da ogni prova: `hclidat` trapiantata porta all'errore di protezione di Windows e `dhd` porta l'identita' di un altro archivio.\n");
    testo.push_str("- **Fatturazione: il modulo resta chiuso, e non e' colpa delle sole tabelle `hUKInv*`.** `tools/fattura_stato.py` fa una sola misura dopo 25 secondi, uguale a ogni esecuzione: su `assets/sample.mny` risponde AREA e la pagina mostra «Fatture e moduli», «Moduli», «Clienti», «Prodotti e servizi», «Aliquote IVA», «Visualizza tutti i moduli creati»; sul nostro dataset risponde ERRORE, «Errore: impossibile accedere al database delle fatture». Isolato: svuotando in `sample.mny` la sola riga `hUKInvCompany` si ottiene lo stesso errore, mentre la nostra riga messa in `sample.mny` funziona, quindi quel record va bene ed e' la tabella aggiunta dal builder (`aggiungi_tabella_da`) che Money non legge. Provate in sequenza, tutte misurate con lo stesso strumento: (a) innesto delle righe sulla struttura di `sample.mny` con `MnyWrite::sostituisci_righe_da` → l'area si apre, ma l'archivio esce a volte «Impossibile aprire il file... Il file potrebbe essere danneggiato»; (b) innesto con la sola marcatura degli slot (`mny_innesta --marca`, `MnyWrite::svuota_marcando`) → di nuovo «impossibile accedere al database delle fatture»; (c) `hacct.fBusiness = 1` sui conti, misurato con `MNY_OVERRIDE_CAMPI` senza ricompilare → invariato; (d) `hacct.hcrnc = 24` (euro) → invariato. Nessuna variante passa, e la misura che spiega perche' e' un'altra: **anche l'area Conti del nostro archivio risponde «Impossibile completare l'operazione. Money non e' stato installato correttamente»**, dove `sample.mny` mostra la sua pagina «Selezionare un conto da utilizzare». Il rifiuto non e' quindi del modulo fatture ma piu' largo: Money accetta il nostro file (apre, risalva, chiude pulito, e il confronto rilegge ogni campo) ma alcune aree che leggono le tabelle danno errore, mentre le stesse aree su `sample.mny` funzionano. Il dataset consegnato non e' stato toccato da queste prove — sono sempre copie in `%TEMP%` — e resta quello che passa `verifica_campi`, `coerenza.py` e `confronto_mny`; `mny_dataset --innesta` resta opt-in e non e' il file consegnato. Aperto: la forma con cui le righe scritte dal builder vengono lette dalle aree di Money (le righe trapiantate in `sample.mny` bastano a farlo dichiarare danneggiato), da isolare campo per campo prima di dire chiusa l'area Fatturazione. **Misura del 2026-12-01 sul file consegnato (`dataset/mny/dataset_conto.mny`, quello trapiantato in `sample.mny`).** Le aree si aprono davvero: Fatturazione mostra «Effettuare pagamenti» con la griglia delle scadenze, Rendiconti la galleria completa, il registro di un conto le sue operazioni e **Pianificazione la «Previsione risparmi»** con il grafico e i consigli (`screenshots/pianificazione.png`); il verdetto di apertura e' PULITO. **I saldi**: tutti e sette i conti mostrano un numero (2.500,00 · 12.000,00 · 0,00 · 300,00 · −12.000,00 · 59.550,00 · 19.000,00) e nessuno mostra «## err ##», letti dall'albero di accessibilità con `tools/leggi_area.py --saldi` — nessuno screenshot: misura del 2026-12-02 sul consegnato, «letti: 9 · attesi: 7 · mancanti: 0 · diversi: 0» (i nove sono i sette conti più Registro fatture e Società Finanziaria). Le cause trovate, tutte misurate: (a) **il trapianto dei titoli con `--cancella-resto`** marcava cancellati i 57 indici di mercato dell'archivio e faceva comparire l'errore su tre conti: senza quella cancellazione due dei tre tornano numerici, mentre il file con i soli conti non ha nessun errore; (b) **il saldo si legge da `amtOpen`**, non da apertura piu' movimenti (togliere i 680 movimenti del template sui conti 1..3 non cambia un solo saldo), quindi il trapianto scrive il saldo del motore nell'apertura; (c) **i conti banca hanno `at=0`** e il builder scriveva 1, che e' il prestito: ora la mappatura e' banca 0, prestito 1, carta 3, contanti 4, investimento 5. Il Conto corrente non era un problema di dati: l'errore segue lo **slot 1**, il conto «Monitoraggio investimenti» che Money non tratta come una banca (misurato: scrivendoci la riga di «Risparmio» l'errore resta sul primo slot). I nostri sette conti vivono quindi negli slot 2..8, con le chiavi e i riferimenti (`htrn`, `hlot`, `hsoq`, `hacct_2`) spostati di uno, e lo slot 1 torna alla riga di `sample.mny`. `hxmapacct` non e' la strada: `sample.mny` non ha pagine per quella tabella e il writer non ne alloca (misurato: «la tabella 'hxmapacct' non ha pagine di dati»). **Il piano rate del prestito non sta nel file (misurato il 2026-12-02).** `hstep` e `hpmt` hanno 0 righe in `sample.mny` e restano a 0 anche nel consegnato dopo che Money lo ha aperto e chiuso con una chiusura normale (backup rifiutato): i campi del prestito stanno in `hacct` (`cpm` 60, `amtPayment` 223,72, `rateCalc`/`rateAPR` 4,5, `amtPI` 12.000) e i 36 pagamenti in `htrn`. La pagina del conto non mostra una linguetta di piano e l'espansione dei menu richiede il fuoco, che `agent-desktop` non concede (`POLICY_DENIED`), quindi le 60 rate non si sono potute vedere a schermo: i controlli `coerenza.py` su `hstep`/`hpmt` non vanno cambiati finche' quella misura visiva non c'e'. **I registri del consegnato non contengono i nostri movimenti (misurato il 2026-12-02).** Il file ha i 664 movimenti del template di `sample.mny` (0 con un `szId` nostro), non i 777 di `dataset_nostro` (615 sul Conto corrente, 39 sul Risparmio, 114 sulla Carta, 7 sul Prestito, 2 sul Portafoglio): il trapianto dei conti non porta `htrn`. Provati tre trapianti in copia: `--marca` → «Il file è danneggiato o non è un file di dati di Money»; `--spazio` (777 righe entrate nello spazio libero) → stesso avviso; `--slot --chiavi` → solo 99 righe su 777 negli slot esistenti. Correggere i registri non è quindi una mappatura +1: o si consegna il file costruito da `dataset_nostro` portandoci i moduli che oggi arrivano da `sample.mny`, o il writer deve allocare e indicizzare le pagine di `htrn` che crescono. Il consegnabile resta quello attuale, con i saldi giusti e i registri del template.
");
    testo.push_str("- **L'identità del file resta quella dell'archivio (`dhd.mguidFile`).** La riga di testata si copia da `assets/sample.mny` per averne la forma delle celle che Money accetta, ma `mguidFile` è un valore proprio di ogni archivio: copiandolo, il nostro file dichiarava l'identità di un altro e Money all'apertura mostrava «Money non è stato installato correttamente», poi rifiutava la chiusura («Impossibile chiudere Money») lasciando `msmoney.exe` orfano. Trovato per bisézione (`--salta dhd` pulito) e confermato rimettendo a mano il solo campo: con l'identità dell'archivio il file apre e chiude pulito, e la chiusura resta pulita anche dopo il salvataggio di Money. Il builder ora la riprende dall'archivio di partenza e scrive comunque tutti gli altri campi della testata (`szBackup`, `hcatOpenAdjLast`, `hcatEndAdjLast`, `hcrncCur`, `olidMac`, `hfiLast`). Provata anche l'alternativa: un GUID nostro derivato dal seed (FNV-1a dei byte del seed, sparso sulla lunghezza della cella) viene **rifiutato** — all'apertura Money mostra «Money non è stato installato correttamente. Eseguire nuovamente il programma di installazione.» e poi «Impossibile chiudere Money.», lasciando il processo orfano. L'identità del file resta quindi quella dell'archivio di partenza: è un valore che Money valida, non un dato che possiamo generare.\n");
    testo.push_str("- **Il contatore di sessione a pagina 0 offset 3586 decide l'apertura: avviso o pagina bianca.** Misurato su copie in `%TEMP%` con `tools/avviso_apertura.py` (l'unico strumento che vede il dialogo, che e' una finestra figlia): `sample.mny` porta `0x0904`; Money lo incrementa a ogni apertura/chiusura (`0x090e`, `0x0910`, `0x0912`); portando **solo** quei due byte a `1` su una copia per il resto intatta compare «Il file ... non e' stato chiuso prima di uscire dal programma» e la pagina resta bianca; portandoli a `0x7FFF` su un archivio con i nostri conti, i nostri titoli e le nostre operazioni non compare nessun avviso e la pagina iniziale mostra i nostri saldi. Il valore non e' un checksum (verificato) ed e' l'unico punto in cui i file scritti dai nostri strumenti differivano da quelli di Money. `tools/prepara_conto.py` lo scrive per ultimo, dopo ogni altra modifica.\n");
    testo.push_str("- **Il Portafoglio ricava le posizioni da `htrn` + `htrn_2`, non da `hsoq`/`hlot`.** Misurato: cambiando `htrn_2.qty` da 2000 a 1234 il Portafoglio mostra 1.234 quote, mentre cambiare `hsoq.dQty` o `hlot.qty` non cambia nulla; riscrivere le pagine di `htrn` fa scattare la verifica all'apertura, il ritocco delle celle in place no. Le cinque operazioni di acquisto del template (chiavi 3, 4, 5, 1124, 1125) si ritoccano quindi con `mny_ritocca` (titolo, conto, data, importo, quote, prezzo, lotto, quotazione) e il Portafoglio mostra i nostri titoli con le nostre quantita' e i nostri prezzi (misurato: «BTP decennale» 982,00 e «iShares MSCI World» 2.237,50, somma 3.219,50 sul valore del conto).\n");
    testo.push_str("- **`hacct.dtClose` valorizzato significa conto chiuso: Money lo toglie dal patrimonio netto e dalle posizioni.** `sample.mny` scrive su tutti i conti aperti la sentinella `000000005e924641`; il builder ci metteva `2024-12-31` su ogni conto, quindi i nostri conti risultavano estinti e il Portafoglio non mostrava le posizioni. Ora `ProfiloConto.chiuso` decide: sentinella per i conti aperti, data vera solo per quelli estinti.\n");
    testo.push_str("- **Le giacenze del template puntano a conti che nei nostri archivi non esistono.** Le righe `hsoq` dei titoli 58..60 hanno `hacct = 9` (la «Societa' Finanziaria Investimento» di `sample.mny`), che nei nostri file non c'e': Money non elenca quelle posizioni. `mny_ritocca` riporta la giacenza sul conto dell'acquisto (`hacct` = 6 o 7) lasciando intatte le righe di totale, che non hanno conto. Misurato dopo il ritocco: il Portafoglio elenca i titoli con prezzo, quantita' e valore di mercato nostri; restano da far comparire le posizioni i cui acquisti stanno nelle prime pagine di `htrn` (3, 4, 5), ancora in corso di bisézione.\n");
    testo.push_str("- **Anagrafica titoli.** `hsec` non si rigenera dal numero di titoli del motore: si tiene il layout di righe del file di partenza (57 slot) e si marcano cancellate le 51 righe d'esempio con il bit `0x8000` sulla voce di slot, lasciando invariati offset, spazio libero e conteggio della TDEF. Money apre, risalva e chiude senza avvisi né processi orfani, e dopo il suo salvataggio l'anagrafica conta 6 titoli: il confronto «numero titoli» è 6 contro 6.\n");

    let percorso_letti = radice.join("dataset/mny/campi_letti.json");
    std::fs::write(&percorso_letti, serde_json::to_string_pretty(&letti_dal_file)?)?;

    let uscita = radice.join("COPERTURA_CAMPI.md");
    std::fs::write(&uscita, testo)?;
    println!(
        "campi: {totale_campi} · letti {} ({:.1}%) · reali dal motore {} ({:.1}%) · reali nel file {} ({:.1}%) · neutri {} · non emessi {} · emessi {} ({:.1}%)",
        totale_letti,
        percentuale(totale_letti),
        totale_motore,
        percentuale(totale_motore),
        totale_reali,
        percentuale(totale_reali),
        totale_neutri,
        totale_non_emessi,
        totale_campi - totale_non_emessi,
        percentuale(totale_campi - totale_non_emessi)
    );
    println!("scritto {}", uscita.display());
    Ok(())
}
