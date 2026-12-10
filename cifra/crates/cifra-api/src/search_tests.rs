//! Test di GLO-8 «Ricerca globale»: cinque gruppi, totali veri, nessun falso.

use super::*;
use chrono::NaiveDate;

fn api_con_dati() -> Api {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([41_u8; 32])).unwrap();
    let checking = Account::new(
        AccountKind::Asset,
        "Conto corrente",
        Currency::EUR,
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
    );
    let savings = Account::new(
        AccountKind::Asset,
        "Risparmio",
        Currency::EUR,
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
    );
    store.insert_account(&checking).unwrap();
    store.insert_account(&savings).unwrap();
    let entry = JournalEntry::transfer(
        NaiveDate::from_ymd_opt(2026, 12, 9).unwrap(),
        checking.id,
        savings.id,
        Money::from_minor(50_000, Currency::EUR),
        "Bolletta luce",
    )
    .unwrap();
    store.insert_entry(&entry).unwrap();
    Api::new(store, Currency::EUR)
}

fn request(text: &str) -> SearchRequest {
    SearchRequest { text: text.into() }
}

#[test]
fn golden_la_ricerca_trova_il_movimento_e_dichiara_i_gruppi_vuoti() {
    let api = api_con_dati();
    let report = api.search(&request("bolletta")).unwrap();
    assert_eq!(report.total, 1);
    assert!(!report.empty);
    assert!(!report.no_results);
    assert!(!report.truncated);
    assert_eq!(report.groups.len(), 5);
    assert_eq!(report.groups[0].label, "Movimenti");
    assert_eq!(report.groups[0].total, 1);
    assert_eq!(report.groups[0].hits[0].title, "Bolletta luce");
    assert_eq!(report.groups[1].total, 0);
    assert_eq!(report.groups[4].label, "Scadenze");
    assert_eq!(report.limit, 20);
    assert_eq!(report.rule, cifra_plan::SEARCH_RULE);

    // Maiuscole e spazi non contano; il testo vuoto non è una ricerca.
    assert_eq!(api.search(&request("  BOLLETTA ")).unwrap().total, 1);
    let empty = api.search(&request("   ")).unwrap();
    assert!(empty.empty);
    assert_eq!(empty.total, 0);
    let nothing = api.search(&request("zzz")).unwrap();
    assert!(nothing.no_results);
    assert_eq!(nothing.total, 0);
}

#[test]
fn golden_i_wildcard_scritti_dall_utente_non_sono_jolly() {
    let api = api_con_dati();
    assert_eq!(api.search(&request("%")).unwrap().total, 0);
    assert_eq!(api.search(&request("_")).unwrap().total, 0);
    assert_eq!(
        api.search(&request("conto")).unwrap().total,
        0,
        "i nomi dei conti non sono un gruppo di ricerca"
    );
}
