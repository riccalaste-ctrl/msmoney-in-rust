//! Parita' byte a byte della riscrittura `.mny`.
//!
//! Il campione certificato `assets/sample.mny` viene decodificato pagina per
//! pagina e riemesso: il risultato deve essere identico all'originale. Se un
//! solo byte cambia, il difetto e' nel writer, non nel campione.

use std::fs;
use std::path::{Path, PathBuf};

use microsoft_money_rust::mny::MnyDatabase;
use microsoft_money_rust::mny_write;

fn campione() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.mny")
}

#[test]
fn riscrittura_identica_di_ogni_pagina() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");

    assert_eq!(esito.bytes.len(), originale.len(), "lunghezza del file riscritto");
    assert!(
        esito.skipped.is_empty(),
        "pagine non ricostruite: {:?}",
        esito.skipped
    );
    println!(
        "pagine: {} | TDEF: {} | dati: {} | righe: {}",
        esito.pages,
        esito.tdef_pages.len(),
        esito.data_pages.len(),
        esito.data_pages.iter().map(|p| p.rows.len()).sum::<usize>()
    );

    let mut diversi: Vec<(usize, usize, u8, u8)> = Vec::new();
    for (i, (atteso, ottenuto)) in originale.iter().zip(esito.bytes.iter()).enumerate() {
        if atteso != ottenuto {
            diversi.push((i / mny_write::PAGE_SIZE, i % mny_write::PAGE_SIZE, *atteso, *ottenuto));
            if diversi.len() == 12 {
                break;
            }
        }
    }
    assert!(
        diversi.is_empty(),
        "byte diversi (pagina, offset, atteso, ottenuto): {:?}",
        diversi
    );
    assert!(esito.pages >= 100, "pagine esaminate: {}", esito.pages);
    assert!(!esito.data_pages.is_empty(), "nessuna pagina dati ricostruita");
}

#[test]
fn ogni_tabella_del_campione_ha_pagine_ricostruite() {
    let originale = fs::read(campione()).expect("lettura di assets/sample.mny");
    let db = MnyDatabase::open(campione()).expect("apertura del campione");
    let tabelle = db.list_tables();
    assert!(tabelle.len() >= 70, "tabelle lette: {}", tabelle.len());

    let esito = mny_write::reserialize(&originale).expect("riscrittura del campione");
    assert!(
        esito.tdef_pages.len() >= tabelle.len(),
        "TDEF ricostruiti {} per {} tabelle",
        esito.tdef_pages.len(),
        tabelle.len()
    );

    let mut mancanti: Vec<(String, usize, usize)> = Vec::new();
    for nome in &tabelle {
        let tabella = match db.table(nome) {
            Some(t) => t,
            None => continue,
        };
        if tabella.num_rows == 0 {
            continue;
        }
        let pagine = esito
            .data_pages
            .iter()
            .filter(|p| p.owner_tdef == tabella.tdef_page)
            .count();
        if pagine == 0 {
            mancanti.push((nome.clone(), tabella.num_rows, tabella.tdef_page));
        }
    }
    assert!(
        mancanti.is_empty(),
        "tabelle con righe senza pagine ricostruite: {:?}",
        mancanti
    );

    let fatture = db.table("hUKInvForm").expect("tabella hUKInvForm");
    let righe: usize = esito
        .data_pages
        .iter()
        .filter(|p| p.owner_tdef == fatture.tdef_page)
        .map(|p| p.rows.iter().filter(|r| !r.deleted).count())
        .sum();
    assert!(righe > 0, "nessuna riga della tabella fatture ricostruita");
    assert_eq!(righe, fatture.num_rows, "righe della tabella fatture");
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
        println!("{}", riga);
    }
}
