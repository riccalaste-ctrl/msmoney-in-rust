//! Test di ARC-4 «Cronologia modifiche»: il registro è quello vero dello store.

use super::*;
use chrono::NaiveDate;

const AS_OF: &str = "10/12/2026";

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn request(days: u32, entity: &str, op: &str, search: &str) -> ChronologyRequest {
    ChronologyRequest {
        as_of: AS_OF.into(),
        days,
        entity: entity.into(),
        op: op.into(),
        search: search.into(),
    }
}

/// Archivio con una scrittura vera: il registro riceve conto e movimento.
fn api_con_movimento() -> Api {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([21_u8; 32])).unwrap();
    let checking = Account::new(
        AccountKind::Asset,
        "Conto corrente",
        Currency::EUR,
        date(2026, 1, 1),
    );
    let savings = Account::new(
        AccountKind::Asset,
        "Risparmio",
        Currency::EUR,
        date(2026, 1, 1),
    );
    store.insert_account(&checking).unwrap();
    store.insert_account(&savings).unwrap();
    let entry = JournalEntry::transfer(
        date(2026, 12, 9),
        checking.id,
        savings.id,
        Money::from_minor(50_000, Currency::EUR),
        "Spesa di prova",
    )
    .unwrap();
    store.insert_entry(&entry).unwrap();
    Api::new(store, Currency::EUR)
}

#[test]
fn golden_la_cronologia_mostra_le_modifiche_vere() {
    let api = api_con_movimento();
    let report = api.chronology(&request(0, "all", "all", "")).unwrap();
    assert!(!report.empty);
    assert!(!report.filtered_empty);
    // Due conti e un movimento: tre righe, tutte inserimenti.
    assert_eq!(report.totals.records, 3);
    assert_eq!(report.totals.inserts, 3);
    assert_eq!(report.totals.updates, 0);
    assert_eq!(report.totals.deletes, 0);
    assert_eq!(report.totals.days, 1);
    assert_eq!(report.totals.devices, 1);
    assert_eq!(report.rows.len(), 3);
    assert_eq!(report.device, api.store.device_id().to_string());
    assert_eq!(report.recorded, 3);
    assert_eq!(report.rule, cifra_plan::CHRONOLOGY_RULE);
    assert_eq!(report.windows, vec![7, 30, 90, 0]);

    let movimento = report
        .rows
        .iter()
        .find(|row| row.entity == "journal_entry")
        .expect("il movimento è nel registro");
    assert_eq!(movimento.entity_label, "Movimento");
    assert_eq!(movimento.op_label, "Inserimento");
    assert_eq!(movimento.subject, "Spesa di prova");
    assert_eq!(movimento.date, report.rows[0].date);
    assert_eq!(movimento.device.len(), 8);

    let conto = report
        .rows
        .iter()
        .find(|row| row.entity == "account" && row.subject == "Conto corrente")
        .expect("il conto è nel registro");
    assert_eq!(conto.entity_label, "Conto");
    assert_eq!(conto.op_label, "Inserimento");

    // Le entità note restano in tavola anche a zero.
    assert_eq!(report.entities.len(), 7);
    assert_eq!(
        report
            .entities
            .iter()
            .find(|entity| entity.entity == "journal_entry")
            .unwrap()
            .total,
        1
    );
    assert_eq!(
        report
            .entities
            .iter()
            .find(|entity| entity.entity == "lot")
            .unwrap()
            .total,
        0
    );

    // I filtri leggono lo stesso registro.
    let solo_movimenti = api
        .chronology(&request(0, "journal_entry", "all", ""))
        .unwrap();
    assert_eq!(solo_movimenti.totals.records, 1);
    let solo_cancellazioni = api.chronology(&request(0, "all", "delete", "")).unwrap();
    assert!(solo_cancellazioni.filtered_empty);
    assert_eq!(
        solo_cancellazioni.missing[0],
        "Nessuna modifica corrisponde ai filtri scelti."
    );
    let cerca = api.chronology(&request(0, "all", "all", "spesa")).unwrap();
    assert_eq!(cerca.totals.records, 1);
    assert_eq!(cerca.rows[0].subject, "Spesa di prova");
}

#[test]
fn golden_archivio_vuoto_e_ultima_modifica() {
    let api = Api::new(
        Store::in_memory(cifra_crypto::SecretKey::from_bytes([22_u8; 32])).unwrap(),
        Currency::EUR,
    );
    let report = api.chronology(&request(7, "all", "all", "")).unwrap();
    assert!(report.empty);
    assert!(report.filtered_empty);
    assert_eq!(report.totals.records, 0);
    assert_eq!(report.recorded, 0);
    assert!(report.first_day.is_none());
    assert!(report.last_day.is_none());
    assert_eq!(report.entities.len(), 7);
    assert!(report
        .missing
        .iter()
        .any(|line| line.contains("non scrivono ancora una riga")));
    assert!(report
        .missing
        .iter()
        .any(|line| line.contains("ripristino di una versione non è in questa pagina")));
}

#[test]
fn golden_la_lettura_non_scrive_nel_registro() {
    let api = api_con_movimento();
    let before = api
        .chronology(&request(0, "all", "all", ""))
        .unwrap()
        .recorded;
    for _ in 0..3 {
        api.chronology(&request(30, "all", "all", "conto")).unwrap();
    }
    let after = api
        .chronology(&request(0, "all", "all", ""))
        .unwrap()
        .recorded;
    assert_eq!(before, after);
}
