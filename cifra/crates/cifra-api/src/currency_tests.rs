//! Test di IMP-3 «Valute e cambi»: tassi incorporati, nessuna rete.

use super::*;

fn date(day: u32, month: u32, year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("data")
}

/// Archivio vero con un titolo in dollari comprato nel 2015 e un conto in
/// dollari: il caso che la pagina deve saper leggere.
fn api_with_dollars() -> Api {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([62_u8; 32])).unwrap();
    let account = Account::new(
        AccountKind::Asset,
        "Conto titoli",
        Currency::EUR,
        date(1, 3, 2015),
    );
    store.insert_account(&account).unwrap();
    let security = Security::new("ETF Mondo", SecurityKind::Etf, Currency::USD);
    store.insert_security(&security).unwrap();
    let mut lot = Lot::new(
        security.id,
        account.id,
        Decimal::from(100),
        Decimal::from(10),
        Currency::USD,
        date(15, 6, 2015),
    );
    lot.fees = Money::zero(Currency::USD);
    store.insert_lot(&lot).unwrap();
    store
        .upsert_price(&PricePoint {
            security_id: security.id,
            on: date(30, 11, 2026),
            value: Decimal::from(11),
            currency: Currency::USD,
            source: "test".into(),
            fetched_at: None,
        })
        .unwrap();
    Api::new(store, Currency::EUR)
}

#[test]
fn golden_la_pagina_converte_e_separa_l_effetto_cambio() {
    let api = api_with_dollars();
    let report = api.currency(date(30, 11, 2026)).unwrap();
    assert_eq!(report.as_of, "30/11/2026");
    assert_eq!(report.base, "EUR");
    assert_eq!(report.as_of_year, 2026);
    assert_eq!(report.rate_year, 2025, "il 2026 non c'è: si usa il 2025");
    assert_eq!(report.first_year, 2000);
    assert_eq!(report.last_year, 2025);

    let row = report
        .rows
        .iter()
        .find(|row| row.name == "ETF Mondo")
        .expect("ETF Mondo");
    assert!(row.foreign);
    assert_eq!(row.currency, "USD");
    assert_eq!(row.acquired_year, Some(2015));
    // 100 quote a 11 dollari = 1.100 dollari; costo 1.000 dollari.
    assert!(
        row.native_value.text.contains("1.100,00"),
        "{}",
        row.native_value.text
    );
    assert_eq!(row.local_return.as_deref(), Some("10,00 %"));
    // Cambio 2015 → 2025: il rendimento in euro è più basso di quello in dollari.
    assert_eq!(row.base_return.as_deref(), Some("8,00 %"));
    assert_eq!(row.fx_effect.as_deref(), Some("-1,81 %"));
    assert_eq!(row.fx_1y.as_deref(), Some("-4,21 %"));

    assert_eq!(report.exposures.len(), 1);
    assert_eq!(report.exposures[0].code, "USD");
    assert_eq!(report.exposures[0].share, "100,00 %");
    assert_eq!(report.foreign_share, "100,00 %");
    assert_eq!(report.covered_share, "100,00 %");
    assert_eq!(report.series.len(), 1);
    assert_eq!(report.series[0].points.len(), 26, "2000-2025");
    assert_eq!(report.series[0].points.last().unwrap().year, 2025);

    // Provenienza, licenza e anno in pagina: niente download live.
    assert!(report.quote.contains("non un download live"));
    assert!(report.quote.contains("2025"));
    assert!(report.source.contains("Eurostat"));
    assert!(report.source_url.contains("eurostat"));
    assert!(report.license.contains("CC BY 4.0"));
    assert!(report.rule.contains("non sommato a mano"));
    assert!(report
        .missing
        .iter()
        .any(|line| line.contains("2026") && line.contains("2025")));
}

#[test]
fn golden_senza_posizioni_estere_i_totali_sono_zero_e_la_pagina_lo_dice() {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([63_u8; 32])).unwrap();
    let api = Api::new(store, Currency::EUR);
    let report = api.currency(date(30, 11, 2026)).unwrap();
    assert!(report.rows.is_empty());
    assert!(report.exposures.is_empty());
    assert!(report.series.is_empty());
    assert!(
        report.total_value.text.starts_with("0,00"),
        "{}",
        report.total_value.text
    );
    assert!(
        report.foreign_value.text.starts_with("0,00"),
        "{}",
        report.foreign_value.text
    );
    assert_eq!(report.foreign_share, "0,00 %");
    assert_eq!(report.covered_share, "0,00 %");
    assert_eq!(report.weighted_fx_effect, None);
    assert_eq!(report.rate_year, 2025);
    assert!(report.source.contains("ert_bil_eur_a"));
}

#[test]
fn golden_un_conto_in_valuta_estera_entra_senza_effetto_cambio() {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([64_u8; 32])).unwrap();
    let chf = Account::new(
        AccountKind::Asset,
        "Conto CHF",
        Currency::CHF,
        date(1, 1, 2024),
    );
    let equity = Account::new(
        AccountKind::Equity,
        "Apertura",
        Currency::CHF,
        date(1, 1, 2024),
    );
    store.insert_account(&chf).unwrap();
    store.insert_account(&equity).unwrap();
    let amount = Money::from_major(
        Decimal::from(2_000),
        Currency::CHF,
        RoundingPolicy::HalfEven,
    )
    .unwrap();
    let entry =
        JournalEntry::transfer(date(1, 1, 2024), chf.id, equity.id, amount, "apertura").unwrap();
    store.insert_entry(&entry).unwrap();

    let report = Api::new(store, Currency::EUR)
        .currency(date(30, 11, 2026))
        .unwrap();
    let row = report
        .rows
        .iter()
        .find(|row| row.name == "Conto CHF")
        .expect("Conto CHF");
    assert!(row.foreign);
    assert_eq!(row.kind, "liquidità");
    // La liquidità non ha un costo di acquisto: nessun rendimento e nessun
    // effetto cambio inventato.
    assert_eq!(row.local_return, None);
    assert_eq!(row.base_return, None);
    assert_eq!(row.fx_effect, None);
    // 2.000 CHF al cambio medio 2025 (0,9370 CHF per euro).
    assert!(row
        .base_value
        .as_ref()
        .unwrap()
        .text
        .starts_with("2.134,47"));
    assert_eq!(report.foreign_share, "100,00 %");
    assert_eq!(report.covered_share, "100,00 %");
    // Il conto in franchi resta anche se è l'unica posizione estera.
    assert_eq!(report.exposures[0].code, "CHF");
    assert_eq!(report.exposures[0].fx_1y.as_deref(), Some("1,66 %"));
}
