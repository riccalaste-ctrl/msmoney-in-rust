//! Parita' byte a byte della riscrittura `.mny`.
//!
//! Il campione certificato `assets/sample.mny` viene decodificato pagina per
//! pagina e riemesso: il risultato deve essere identico all'originale. Se un
//! solo byte cambia, il difetto e' nel writer, non nel campione.
//!
//! Le diagnosi di fallimento escono come annotazioni `::error::` cosi' restano
//! leggibili anche quando il log del job viene troncato: pagina, offset e byte
//! del primo scarto, senza dover rileggere l'intero output.

use std::fs;
use std::path::{Path, PathBuf};

use microsoft_money_rust::mny::MnyDatabase;
use microsoft_money_rust::mny_write;

fn campione() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.mny")
}

fn esadecimale(bytes: &[u8]) -> String {
    let mut testo = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        testo.push_str(&format!("{:02x}", byte));
    }
    testo
}

fn pagina_del(originale: &[u8], numero: usize) -> &[u8] {
    let inizio = numero * mny_write::PAGE_SIZE;
    &originale[inizio..inizio + mny_write::PAGE_SIZE]
}

#[test]
fn riscrittura_identica_di_ogni_pagina() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    println!(
        "pagine: {} | ricostruite: {} (TDEF {} dati {}) | copiate intatte: {} | righe: {}",
        esito.pages,
        esito.rebuilt(),
        esito.tdef_pages.len(),
        esito.data_pages.len(),
        esito.verbatim(),
        esito.data_pages.iter().map(|p| p.rows.len()).sum::<usize>()
    );

    if !esito.skipped.is_empty() {
        println!(
            "::error::pagine copiate intatte: {} su {} (TDEF {} dati {})",
            esito.skipped.len(),
            esito.pages,
            esito.tdef_pages.len(),
            esito.data_pages.len()
        );
        for (pagina, motivo) in esito.skipped.iter().take(12) {
            println!("::error::pagina {} copiata intatta: {}", pagina, motivo);
        }
    }

    let mut diversi: Vec<(usize, usize, u8, u8)> = Vec::new();
    for (i, (atteso, ottenuto)) in originale.iter().zip(esito.bytes.iter()).enumerate() {
        if atteso != ottenuto {
            diversi.push((i / mny_write::PAGE_SIZE, i % mny_write::PAGE_SIZE, *atteso, *ottenuto));
            if diversi.len() == 12 {
                break;
            }
        }
    }
    for (pagina, offset, atteso, ottenuto) in &diversi {
        println!(
            "::error::byte diverso a pagina {} offset {}: atteso {:#04x} ottenuto {:#04x}",
            pagina, offset, atteso, ottenuto
        );
    }

    assert_eq!(esito.bytes.len(), originale.len(), "lunghezza del file riscritto");
    assert!(esito.skipped.is_empty(), "pagine copiate intatte invece che ricostruite");
    assert!(diversi.is_empty(), "byte diversi nella riscrittura");
    assert!(esito.pages >= 100, "pagine esaminate: {}", esito.pages);
    assert!(!esito.data_pages.is_empty(), "nessuna pagina dati ricostruita");
    assert!(esito.rebuilt() <= esito.pages, "pagine ricostruite oltre il file");
}

#[test]
fn ogni_tabella_del_campione_ha_pagine_ricostruite() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let db = MnyDatabase::open(campione()).expect("apertura del campione");
    let tabelle = db.list_tables();
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    println!(
        "tabelle: {} | TDEF ricostruiti: {} | pagine dati: {}",
        tabelle.len(),
        esito.tdef_pages.len(),
        esito.data_pages.len()
    );

    let mut senza_tdef: Vec<(String, usize)> = Vec::new();
    let mut senza_pagine: Vec<(String, usize, usize)> = Vec::new();
    for nome in &tabelle {
        let tabella = match db.table(nome) {
            Some(t) => t,
            None => continue,
        };
        if !esito.tdef_pages.iter().any(|t| t.page == tabella.tdef_page) {
            senza_tdef.push((nome.clone(), tabella.tdef_page));
        }
        if tabella.num_rows == 0 {
            continue;
        }
        let pagine = esito
            .data_pages
            .iter()
            .filter(|p| p.owner_tdef == tabella.tdef_page)
            .count();
        if pagine == 0 {
            senza_pagine.push((nome.clone(), tabella.num_rows, tabella.tdef_page));
        }
    }
    for (nome, pagina) in senza_tdef.iter().take(10) {
        println!("::error::TDEF non ricostruita per {} (pagina {})", nome, pagina);
    }
    for (nome, righe, pagina) in senza_pagine.iter().take(10) {
        println!(
            "::error::nessuna pagina dati per {} ({} righe, TDEF {})",
            nome, righe, pagina
        );
    }

    // Le TDEF che il modello non sa ancora decodificare: si stampa l'intestazione
    // e l'inizio del corpo, cosi' la diagnosi arriva anche dal log troncato.
    for (numero, motivo) in esito.skipped.iter().take(6) {
        let pagina = pagina_del(&originale, *numero);
        println!(
            "::error::dump TDEF {} libero={} testa={} corpo={} ({})",
            numero,
            u16::from_le_bytes([pagina[2], pagina[3]]),
            esadecimale(&pagina[0..16]),
            esadecimale(&pagina[8..63]),
            motivo
        );
    }
    if let Some(buona) = esito.tdef_pages.first() {
        let pagina = pagina_del(&originale, buona.page);
        println!(
            "::error::dump TDEF buona {} righe={} colonne={} indici={} libero={} testa={} corpo={}",
            buona.page,
            buona.rows,
            buona.columns.len(),
            buona.indexes.len(),
            u16::from_le_bytes([pagina[2], pagina[3]]),
            esadecimale(&pagina[0..16]),
            esadecimale(&pagina[8..63])
        );
    }

    let fatture = db.table("hUKInvForm").expect("tabella hUKInvForm");
    let pagine_fatture: Vec<&mny_write::DataPage> = esito
        .data_pages
        .iter()
        .filter(|p| p.owner_tdef == fatture.tdef_page)
        .collect();
    let mut vive = 0usize;
    let mut cancellate = 0usize;
    let mut vuoti = 0usize;
    for pagina in &pagine_fatture {
        vive += pagina.rows.iter().filter(|r| !r.deleted).count();
        cancellate += pagina.rows.iter().filter(|r| r.deleted).count();
        vuoti += pagina.empty_slots;
    }
    println!(
        "fatture: pagine {} | vive {} | cancellate {} | slot vuoti {} | TDEF dichiara {} righe (pagina {})",
        pagine_fatture.len(),
        vive,
        cancellate,
        vuoti,
        fatture.num_rows,
        fatture.tdef_page
    );
    if vive + cancellate != fatture.num_rows {
        println!(
            "::error::fatture: {} vive + {} cancellate != {} dichiarate dal TDEF ({} slot vuoti su {} pagine)",
            vive,
            cancellate,
            fatture.num_rows,
            vuoti,
            pagine_fatture.len()
        );
    }

    assert!(tabelle.len() >= 70, "tabelle lette: {}", tabelle.len());
    assert!(senza_tdef.is_empty(), "TDEF non ricostruite: {:?}", senza_tdef);
    assert!(
        senza_pagine.is_empty(),
        "tabelle con righe senza pagine ricostruite: {:?}",
        senza_pagine
    );
    assert!(!pagine_fatture.is_empty(), "pagine della tabella fatture non ricostruite");
    assert!(vive > 0, "nessuna riga viva della tabella fatture ricostruita");
    assert_eq!(
        vive + cancellate,
        fatture.num_rows,
        "righe della tabella fatture ricostruite rispetto al TDEF"
    );
}

#[test]
fn rapporto_dello_spazio_libero() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    let mut solo_gap = 0usize;
    let mut con_cancellati = 0usize;
    let mut altre = 0usize;
    let mut esempi: Vec<String> = Vec::new();
    for pagina in &esito.data_pages {
        let gap = pagina.gap_bytes;
        let pieno = pagina.gap_bytes + pagina.deleted_bytes;
        if pagina.stored_free == gap {
            solo_gap += 1;
        } else if pagina.stored_free == pieno {
            con_cancellati += 1;
        } else {
            altre += 1;
            if esempi.len() < 8 {
                esempi.push(format!(
                    "pagina {} slot {} libero {} gap {} cancellati {}",
                    pagina.page, pagina.slots, pagina.stored_free, gap, pagina.deleted_bytes
                ));
            }
        }
        assert!(
            pagina.stored_free <= mny_write::PAGE_SIZE,
            "spazio libero assurdo a pagina {}",
            pagina.page
        );
        assert!(
            pagina.first_row_start >= 14 + pagina.slots * 2,
            "righe sovrapposte agli slot a pagina {}",
            pagina.page
        );
    }
    println!(
        "pagine dati: {} | libero = solo gap: {} | libero = gap + cancellati: {} | altre: {}",
        esito.data_pages.len(),
        solo_gap,
        con_cancellati,
        altre
    );
    for riga in &esempi {
        println!("::warning::{} ", riga);
    }
}
