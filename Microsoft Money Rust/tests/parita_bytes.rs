//! Parita' byte a byte della riscrittura `.mny`.
//!
//! Il campione viene decodificato pagina per pagina e riemesso: il risultato
//! deve essere identico all'originale. Le diagnosi escono come annotazioni
//! `::error::` perche' il log dei job viene troncato.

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

fn numero32(pagina: &[u8], at: usize) -> usize {
    u32::from_le_bytes([pagina[at], pagina[at + 1], pagina[at + 2], pagina[at + 3]]) as usize
}

fn numero16(pagina: &[u8], at: usize) -> usize {
    u16::from_le_bytes([pagina[at], pagina[at + 1]]) as usize
}

fn pagine_tdef(originale: &[u8]) -> usize {
    let mut conto = 0usize;
    for n in 0..originale.len() / mny_write::PAGE_SIZE {
        let pagina = pagina_del(originale, n);
        if pagina[0] == 0x02 && pagina[1] == 0x01 {
            conto += 1;
        }
    }
    conto
}

#[test]
fn riscrittura_identica_di_ogni_pagina() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    println!(
        "pagine: {} | ricostruite: {} (TDEF {} + continuazioni {} + dati {}) | copiate intatte: {}",
        esito.pages,
        esito.rebuilt(),
        esito.tdef_pages.len(),
        esito.tdef_continuations,
        esito.data_pages.len(),
        esito.verbatim()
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
    assert!(diversi.is_empty(), "byte diversi nella riscrittura");
    assert!(esito.skipped.is_empty(), "pagine copiate intatte invece che ricostruite");
    assert!(
        esito.tdef_opache().is_empty(),
        "TDEF non strutturate: {:?}",
        esito.tdef_opache()
    );
    assert!(esito.pages >= 100, "pagine esaminate: {}", esito.pages);
    assert!(!esito.data_pages.is_empty(), "nessuna pagina dati ricostruita");
    assert!(
        esito.tdef_continuations > 0,
        "nessuna catena TDEF riconosciuta: il campione ne ha almeno una (hacct)"
    );
    assert_eq!(
        esito.tdef_pages.len() + esito.tdef_continuations,
        pagine_tdef(&originale),
        "pagine TDEF del campione: ogni pagina deve essere decodificata (testa o continuazione)"
    );
}

#[test]
fn ogni_tabella_del_campione_ha_pagine_ricostruite() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let db = MnyDatabase::open(campione()).expect("apertura del campione");
    let tabelle = db.list_tables();
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    println!(
        "tabelle: {} | TDEF ricostruite: {} | continuazioni: {} | pagine dati: {} | opache: {:?}",
        tabelle.len(),
        esito.tdef_pages.len(),
        esito.tdef_continuations,
        esito.data_pages.len(),
        esito.tdef_opache()
    );

    let mut senza_tdef: Vec<(String, usize)> = Vec::new();
    let mut senza_pagine: Vec<(String, usize, usize)> = Vec::new();
    let mut tdef_opaca_di_tabella: Vec<(String, usize)> = Vec::new();
    for nome in &tabelle {
        let tabella = match db.table(nome) {
            Some(t) => t,
            None => continue,
        };
        match esito.tdef_pages.iter().find(|t| t.page == tabella.tdef_page) {
            Some(t) if t.opaque => tdef_opaca_di_tabella.push((nome.clone(), tabella.tdef_page)),
            Some(_) => {}
            None => senza_tdef.push((nome.clone(), tabella.tdef_page)),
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
    for (nome, pagina) in tdef_opaca_di_tabella.iter().take(10) {
        println!("::error::TDEF non strutturata per {} (pagina {})", nome, pagina);
    }
    for (nome, righe, pagina) in senza_pagine.iter().take(10) {
        println!(
            "::error::nessuna pagina dati per {} ({} righe, TDEF {})",
            nome, righe, pagina
        );
    }

    // Mappa delle TDEF: serve a chiudere le pagine ancora non strutturate.
    let opache = esito.tdef_opache();
    if !opache.is_empty() {
        let mut righe: Vec<String> = Vec::new();
        for n in 0..esito.pages {
            let pagina = pagina_del(&originale, n);
            if pagina[0] != 0x02 || pagina[1] != 0x01 {
                continue;
            }
            let libero = numero16(pagina, 2);
            let usati = mny_write::PAGE_SIZE.saturating_sub(libero);
            let totale = numero32(pagina, 8);
            let prossimo = numero32(pagina, 4);
            let colonne = numero16(pagina, 45);
            let indici = numero32(pagina, 51);
            let stato = if opache.contains(&n) { "OPACA" } else { "ok" };
            righe.push(format!(
                "p{}:lib{} us{} tot{} nx{} c{} i{} {}",
                n, libero, usati, totale, prossimo, colonne, indici, stato
            ));
        }
        for blocco in righe.chunks(6) {
            println!("::error::mappa TDEF {}", blocco.join(" | "));
        }
        for (numero, motivo) in esito.skipped.iter().take(6) {
            let pagina = pagina_del(&originale, *numero);
            println!(
                "::error::dump {} libero={} testa={} corpo={} ({})",
                numero,
                numero16(pagina, 2),
                esadecimale(&pagina[0..16]),
                esadecimale(&pagina[8..63]),
                motivo
            );
        }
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

    assert!(tabelle.len() >= 70, "tabelle lette: {}", tabelle.len());
    assert!(senza_tdef.is_empty(), "TDEF non ricostruite: {:?}", senza_tdef);
    assert!(
        tdef_opaca_di_tabella.is_empty(),
        "TDEF di tabella non strutturate: {:?}",
        tdef_opaca_di_tabella
    );
    assert!(
        senza_pagine.is_empty(),
        "tabelle con righe senza pagine ricostruite: {:?}",
        senza_pagine
    );
    assert!(!pagine_fatture.is_empty(), "pagine della tabella fatture non ricostruite");
    assert_eq!(
        vive,
        fatture.num_rows,
        "righe vive della tabella fatture rispetto al TDEF"
    );
}

#[test]
fn rapporto_dello_spazio_libero() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    for pagina in &esito.data_pages {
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
    println!("pagine dati: {}", esito.data_pages.len());
}
