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
                && a != "--cancella-resto"
                && a != "--chiavi"
                && a != "--cancella-campo"
                && a != "--sostituisci"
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
        // `--sostituisci` con `MNY_SOSTITUISCI=hsec=58:1`: cambia il valore di
        // una cella **senza toccare la lunghezza della riga** (vedi
        // `MnyWrite::sostituisci_valore`). È l'unico modo misurato di toccare
        // `htrn` senza far scattare la verifica del file.
        if std::env::args().any(|a| a == "--sostituisci") {
            let spec = std::env::var("MNY_SOSTITUISCI").unwrap_or_default();
            let mut totale = 0usize;
            for voce in spec.split(',').filter(|v| !v.trim().is_empty()) {
                let (campo, coppia) = match voce.split_once('=') {
                    Some(p) => p,
                    None => continue,
                };
                let (da, a) = match coppia.split_once(':') {
                    Some(p) => p,
                    None => continue,
                };
                let verso = |t: &str| -> anyhow::Result<Vec<u8>> {
                    let n: u32 = t.trim().trim_start_matches("0x").parse().or_else(|_| {
                        u32::from_str_radix(t.trim().trim_start_matches("0x"), 16)
                    })?;
                    Ok(n.to_le_bytes().to_vec())
                };
                let quante = archivio.sostituisci_valore(tabella, campo.trim(), &verso(da)?, &verso(a)?)?;
                totale += quante;
            }
            println!("  {tabella}: {totale} celle sostituite sul posto");
            continue;
        }
        // `--cancella-campo` con `MNY_CANCELLA_CAMPO=hsec`: marca cancellati gli
        // slot le cui righe citano un titolo (in `htrn` sono le transazioni di
        // borsa del template). La riga non si riscrive: si alza il bit `0x8000`.
        if std::env::args().any(|a| a == "--cancella-campo") {
            let campo = std::env::var("MNY_CANCELLA_CAMPO").unwrap_or_else(|_| "hsec".to_string());
            // `MNY_CANCELLA_VALORI=1,2,3`: toglie solo le righe in cui il campo
            // vale uno di questi interi (i riferimenti come `hacct` sono a 4
            // byte). Senza, la modalità toglie tutte le righe con la cella
            // piena.
            let filtrati: Vec<u32> = std::env::var("MNY_CANCELLA_VALORI")
                .unwrap_or_default()
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            let cancellate = if filtrati.is_empty() {
                archivio.elimina_righe_con_campo(tabella, &campo)?
            } else {
                archivio.elimina_righe_con_valori(tabella, &campo, &filtrati)?
            };
            println!("  {tabella}: {cancellate} righe con {campo} marcate cancellate");
            continue;
        }
        let mut righe = donatore.row_bytes(tabella)?;
        // `MNY_DA_CHIAVE=58`: rinumera le righe in ordine da quella chiave in su.
        // Serve a farle entrare negli slot che l'indice conosce (`--chiavi`
        // accoppia per chiave): i titoli veri di `sample.mny` sono 58..62, non
        // 1..6, che sono gli indici di mercato del template.
        if let Ok(da) = std::env::var("MNY_DA_CHIAVE") {
            let da: u32 = da.trim().parse()?;
            for (indice, riga) in righe.iter_mut().enumerate() {
                MnyWrite::imposta_chiave(riga, da + indice as u32);
            }
        }
        // `MNY_MAX_RIGHE=5`: tiene solo le prime righe, per provare un blocco
        // alla volta senza portarsi dietro il resto del donatore.
        if let Ok(quante) = std::env::var("MNY_MAX_RIGHE") {
            let quante: usize = quante.trim().parse()?;
            righe.truncate(quante);
        }
        // `MNY_RIMAPPA=hsec:57`: rimappa i riferimenti del campo indicato, che
        // devono essere chiavi a 4 byte: il valore `v` diventa `base + (v - 1)`.
        // Serve dopo aver trapiantato i titoli negli slot 57..62: lotti,
        // giacenze e quotazioni devono citare le chiavi che l'indice conosce,
        // non gli id del nostro dataset.
        if let Ok(spec) = std::env::var("MNY_RIMAPPA") {
            let (campo, base) = spec.split_once(':').unwrap_or((spec.as_str(), "1"));
            let campo = campo.trim();
            let base: u32 = base.trim().parse()?;
            if let Some(schema) = archivio.tables.get(tabella) {
                let colonne = schema.cols.len();
                if let Some(pos) = schema
                    .cols
                    .iter()
                    .position(|c| c.name.eq_ignore_ascii_case(campo))
                {
                    let mut rimappate = 0usize;
                    for riga in righe.iter_mut() {
                        let Some(mut r) = mny_write::RawRow::parse(riga) else {
                            continue;
                        };
                        let vecchio = r.cella(pos as u16).and_then(|c| {
                            (c.len() == 4)
                                .then(|| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                        });
                        if let Some(v) = vecchio {
                            if v >= 1 {
                                let nuovo = base + (v - 1);
                                if r.imposta(pos as u16, Some(&nuovo.to_le_bytes()), colonne)
                                    .is_ok()
                                {
                                    *riga = r.bytes();
                                    rimappate += 1;
                                }
                            }
                        }
                    }
                    println!("  {tabella}: {rimappate} riferimenti {campo} rimappati da {base}");
                }
            }
        }
        // `MNY_FILTRO_CAMPO=hsec`: si tengono solo le righe in cui quel campo
        // ha una cella. Serve a trapiantare i soli movimenti di borsa di `htrn`
        // (le righe con `hsec` valorizzato) negli slot che l'indice gia'
        // conosce, senza toccare le altre operazioni.
        if let Ok(nome_campo) = std::env::var("MNY_FILTRO_CAMPO") {
            if let Some(schema) = donatore.tables.get(tabella) {
                if let Some((slot, _, _)) = schema
                    .cols
                    .iter()
                    .enumerate()
                    .find(|(_, c)| c.name.eq_ignore_ascii_case(&nome_campo))
                    .map(|(i, c)| (c.off_v as usize, i, c))
                {
                    righe.retain(|grezza| {
                        microsoft_money_rust::mny_write::RawRow::parse(grezza)
                            .and_then(|riga| riga.cella(slot as u16).map(|c| !c.is_empty()))
                            .unwrap_or(false)
                    });
                }
            }
        }
        // `MNY_FILTRO_VALORI=hacct:1,2,3`: si **scartano** le righe in cui quel
        // campo vale uno dei valori elencati (interi a 4 byte, little-endian).
        // Serve a togliere dai movimenti le operazioni del template che vivono
        // sui nostri id conto: Money calcola il saldo come `amtOpen` piu' i
        // movimenti del conto, e quelle somme uscivano dal formato
        // («## err ##» nell'area Conti).
        if let Ok(spec) = std::env::var("MNY_FILTRO_VALORI") {
            if let (Some((nome_campo, valori)), Some(schema)) =
                (spec.split_once(':'), donatore.tables.get(tabella))
            {
                if let Some(colonna) = schema
                    .cols
                    .iter()
                    .find(|c| c.name.eq_ignore_ascii_case(nome_campo))
                {
                    let esclusi: Vec<i32> = valori
                        .split(',')
                        .filter_map(|v| v.trim().parse().ok())
                        .collect();
                    let slot = colonna.off_v;
                    righe.retain(|grezza| {
                        let Some(riga) = microsoft_money_rust::mny_write::RawRow::parse(grezza)
                        else {
                            return false;
                        };
                        let Some(cella) = riga.cella(slot) else {
                            return true;
                        };
                        if cella.len() < 4 {
                            return true;
                        }
                        let valore = i32::from_le_bytes([cella[0], cella[1], cella[2], cella[3]]);
                        !esclusi.contains(&valore)
                    });
                    println!("  {tabella}: restano {} righe dopo il filtro {nome_campo}", righe.len());
                }
            }
        }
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
        if slot {
            let base = archivio.row_bytes(tabella)?;
            // Le righe nostre, compatte come quelle di Money: senza i testi
            // facoltativi e le celle a zero entrano in una pagina esistente
            // accanto alle sue. `MNY_SENZA_COMPATTA=1` salta la compattazione:
            // serve alla prova d'invarianza (una pagina riscritta con le sue
            // stesse righe deve dare un file byte-identico), che con le righe
            // compattate non avrebbe senso.
            let compattare = std::env::var("MNY_SENZA_COMPATTA").is_err();
            // `MNY_TIENI=szFull,szSymbol,szExchg`: i testi che la riga compatta
            // deve conservare, per tabella (predefinito: il solo `szFull`).
            let tieni: Vec<String> = std::env::var("MNY_TIENI")
                .unwrap_or_else(|_| "szFull".into())
                .split(',')
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .collect();
            let tieni: Vec<&str> = tieni.iter().map(|v| v.as_str()).collect();
            let zero: Vec<String> = std::env::var("MNY_TIENI_ZERO")
                .unwrap_or_else(|_| "amtOpen".into())
                .split(',')
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .collect();
            let zero: Vec<&str> = zero.iter().map(|v| v.as_str()).collect();
            // `MNY_SALDO_IN_APERTURA=1`: il saldo calcolato del donatore passa
            // nell'apertura del conto. Nel file trapiantato i nostri movimenti
            // non ci sono, quindi il saldo che Money mostra alla fine e' proprio
            // l'apertura: senza questo passaggio i conti senza movimenti
            // mostrerebbero 0,00 invece del nostro saldo.
            let saldo_in_apertura = std::env::var("MNY_SALDO_IN_APERTURA").is_ok();
            let nostre: Vec<Vec<u8>> = match archivio.tables.get(tabella) {
                Some(schema) if compattare => righe
                    .iter()
                    .map(|r| {
                        let r = if saldo_in_apertura {
                            mny_write::saldo_in_apertura(schema, r).unwrap_or_else(|| r.clone())
                        } else {
                            r.clone()
                        };
                        // `MNY_TIENI_ZERO=*`: tiene tutte le celle a zero (le
                        // righe tornano lunghe come quelle di Money);
                        // predefinito: solo l'apertura del conto.
                        mny_write::compatta_con(schema, &r, &tieni, &zero)
                            .unwrap_or(r)
                    })
                    .collect(),
                _ => righe.clone(),
            };
            // `--chiavi`: ogni riga prende lo slot con la sua chiave (foglie
            // ordinate come `htrn`), invece di riempire gli slot in ordine.
            let per_chiave = std::env::args().any(|a| a == "--chiavi");
            // `--cancella-resto`: gli slot che restano a Money si marcano
            // cancellati, così l'indice non trova più le righe d'esempio
            // (`hsec`: i 62 titoli del template che altrimenti restano
            // elencati nell'area Investimenti). Si tengono le righe **appena
            // scritte**: con `--chiavi` non sono le prime della pagina.
            let cancella = std::env::args().any(|a| a == "--cancella-resto");
            let scritte = if cancella {
                archivio.riscrivi_slot_cancellando(tabella, &nostre, per_chiave)?
            } else if per_chiave {
                archivio.riscrivi_slot_chiavi(tabella, &nostre)?
            } else {
                archivio.riscrivi_slot(tabella, &nostre)?
            };
            if cancella {
                println!("    slot restanti marcati cancellati");
            }
            println!(
                "  {tabella}: {} righe nostre, {scritte} scritte negli slot esistenti (base {} righe)",
                nostre.len(),
                base.len()
            );
            continue;
        }
        // `MNY_CHIAVE_DA=2000`: rinumera le righe da quella chiave in su.
        // Serve ad accodare i movimenti di borsa con chiavi piu' alte di quelle
        // della base, cosi' l'ordine della foglia resta crescente.
        if let Ok(da) = std::env::var("MNY_CHIAVE_DA") {
            let da: u32 = da.trim().parse()?;
            for (indice, riga) in righe.iter_mut().enumerate() {
                MnyWrite::imposta_chiave(riga, da + indice as u32);
            }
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
