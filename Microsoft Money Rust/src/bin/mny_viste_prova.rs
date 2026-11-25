//! mny_viste_prova — prova l'apertura di un archivio con le viste di un altro.
//!
//! Uso:
//!     mny_viste_prova ARCHIVIO DONATORE USCITA TABELLA[,TABELLA...]
//!
//! Sostituisce le righe delle tabelle elencate con quelle del donatore e
//! scrive il risultato in un file nuovo: serve a capire quale tabella fa
//! aprire Money sulla Configurazione guidata invece che sulle aree. Non tocca
//! l'archivio di partenza.

use std::path::PathBuf;

use microsoft_money_rust::mny_write::{self, MnyWrite};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        println!("uso: mny_viste_prova ARCHIVIO DONATORE USCITA TABELLA[,TABELLA...]");
        return Ok(());
    }
    // La modalità `--marca` può stare in qualunque posizione: si toglie prima di
    // leggere gli argomenti posizionali, altrimenti slitta tutto di uno.
    let opzioni: Vec<String> = std::env::args()
        .filter(|a| {
            a != "--marca"
                && a != "--accoda"
                && a != "--spazio"
                && a != "--slot"
                && a != "--sovrapponi"
        })
        .collect();
    let args = &opzioni;
    let mut archivio = MnyWrite::open(&args[1])?;
    let donatore = MnyWrite::open(&args[2])?;
    let uscita = PathBuf::from(&args[3]);
    for tabella in args[4].split(',') {
        let tabella = tabella.trim();
        if !archivio.tables.contains_key(tabella) {
            println!("  {tabella}: tabella assente nell'archivio");
            continue;
        }
        let mut righe = donatore.row_bytes(tabella)?;
        // `MNY_MANCA=idData,oft`: si accodano soltanto le righe del donatore la
        // cui chiave non esiste già nella base. Serve a trapiantare **solo i
        // record mancanti** (le impostazioni del documento in `hclidat`), senza
        // portarsi dietro quelli che la base ha già con i suoi valori.
        if let Ok(chiave) = std::env::var("MNY_MANCA") {
            let campi: Vec<&str> = chiave.split(',').map(|c| c.trim()).collect();
            let estrai = |tabella: &microsoft_money_rust::mny::MnyTable,
                          riga: &microsoft_money_rust::mny_write::RawRow|
             -> Option<Vec<u8>> {
                let mut out = Vec::new();
                for campo in &campi {
                    let colonna = tabella.cols.iter().find(|c| c.name == *campo)?;
                    let cella = riga.cella(colonna.off_v)?;
                    out.extend_from_slice(cella);
                }
                Some(out)
            };
            let tabella_base = archivio.tables.get(tabella).cloned();
            let tabella_donatore = donatore.tables.get(tabella).cloned();
            if let (Some(tb), Some(td)) = (tabella_base, tabella_donatore) {
                let mut presenti: Vec<Vec<u8>> = Vec::new();
                for grezza in archivio.row_bytes(tabella)? {
                    if let Some(riga) = microsoft_money_rust::mny_write::RawRow::parse(&grezza) {
                        if let Some(k) = estrai(&tb, &riga) {
                            presenti.push(k);
                        }
                    }
                }
                righe.retain(|grezza| {
                    match microsoft_money_rust::mny_write::RawRow::parse(grezza) {
                        Some(riga) => match estrai(&td, &riga) {
                            Some(k) => !presenti.contains(&k),
                            None => false,
                        },
                        None => false,
                    }
                });
                println!("  {tabella}: {} righe mancanti da accodare", righe.len());
            }
        }
        // Una tabella che nel nostro archivio non ha ancora pagine di dati non
        // si può sovrascrivere: le righe si accodano, che è il modo con cui il
        // builder le scrive.
        // `--marca`: le righe della base si marcano cancellate (come fa MSISAM
        // per accorciare una tabella) e le nostre si accodano, senza riscrivere
        // le pagine che ha scritto Money.
        let marca = std::env::args().any(|a| a == "--marca");
        let accoda = std::env::args().any(|a| a == "--accoda");
        // `--slot`: le nostre righe prendono il posto di quelle della base
        // **dentro gli stessi slot**, con la chiave della riga sostituita. E' la
        // forma che l'indice gia' conosce: il numero di slot per pagina e il
        // conteggio della TDEF restano quelli della base.
        let slot = std::env::args().any(|a| a == "--slot");
        // `--sovrapponi`: i nostri valori vanno **sopra** la riga della base,
        // che resta la forma di partenza (comprese le celle a `-1` che Money
        // scrive per gli identificativi assenti).
        let sovrapponi = std::env::args().any(|a| a == "--sovrapponi");
        if slot {
            let base = archivio.row_bytes(tabella)?;
            // Le righe nostre, compatte come quelle di Money: senza i testi
            // facoltativi e le celle a zero entrano in una pagina esistente
            // accanto alle sue. `MNY_SENZA_COMPATTA=1` salta la compattazione:
            // serve alla prova d'invarianza (una pagina riscritta con le sue
            // stesse righe deve dare un file byte-identico), che con le righe
            // compattate non avrebbe senso.
            let compattare = std::env::var("MNY_SENZA_COMPATTA").is_err();
            let nostre: Vec<Vec<u8>> = match archivio.tables.get(tabella) {
                Some(schema) if compattare => righe
                    .iter()
                    .map(|r| mny_write::compatta(schema, r).unwrap_or_else(|| r.clone()))
                    .collect(),
                _ => righe.clone(),
            };
            let righe = &nostre;
            let mut finali: Vec<Vec<u8>> = righe.clone();
            if sovrapponi {
                finali = base.clone();
                // Quante righe sovrapporre (per bisecare: una sola alla volta).
                let quante: usize = std::env::var("MNY_SOVRAPPONI_RIGA")
                    .ok()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(base.len());
                for (i, nostra) in righe.iter().enumerate().take(base.len().min(quante)) {
                    if let Some(mista) = mny_write::sovrapponi(&base[i], nostra) {
                        finali[i] = mista;
                    }
                }
            }
            let scritte = archivio.riscrivi_slot(tabella, &finali)?;
            println!(
                "  {tabella}: {} righe nostre, {scritte} scritte negli slot esistenti (base {} righe)",
                righe.len(),
                base.len()
            );
            continue;
        }
        let spazio = std::env::args().any(|a| a == "--spazio");
        if spazio {
            // Solo lo spazio libero delle pagine che la tabella ha gia': il file
            // non cresce di una pagina, che e' la condizione perche' Money
            // veda davvero le righe.
            let (byte, slot) = archivio.posto_libero(tabella)?;
            let scritti = archivio.append_in_spazio(tabella, &righe)?;
            println!(
                "  {tabella}: {} righe dal donatore, {scritti} entrate in {byte} byte liberi ({slot} slot gia' presenti), {} fuori",
                righe.len(),
                righe.len() - scritti
            );
            continue;
        }
        let pagine = if archivio.row_bytes(tabella)?.is_empty() || accoda {
            archivio.append_rows(tabella, &righe)?
        } else if marca {
            archivio.svuota_marcando(tabella)?;
            archivio.append_rows(tabella, &righe)?
        } else {
            let in_pagina = archivio.write_rows(tabella, &righe)?;
            if in_pagina < righe.len() {
                archivio.append_rows(tabella, &righe[in_pagina..])?;
            }
            in_pagina
        };
        println!("  {tabella}: {} righe dal donatore in {} pagine", righe.len(), pagine);
    }
    archivio.save(&uscita)?;
    println!("scritto {}", uscita.display());
    Ok(())
}
