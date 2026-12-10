//! Test di FIS-6 «Scadenze fiscali»: calendario ordinato, prossima scadenza, fonti.

use super::*;

fn api() -> Api {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([47_u8; 32])).unwrap();
    Api::new(store, Currency::EUR)
}

fn request(as_of: &str) -> TaxDeadlinesRequest {
    TaxDeadlinesRequest {
        as_of: as_of.into(),
    }
}

#[test]
fn golden_la_prossima_scadenza_e_quella_giusta_con_i_giorni() {
    let report = api().tax_deadlines(&request("2026-12-10")).unwrap();
    assert_eq!(report.as_of, "10/12/2026");
    assert_eq!(report.rows.len(), 6);
    assert_eq!(report.next_id.as_deref(), Some("imu-saldo"));
    assert_eq!(report.next_title.as_deref(), Some("IMU 2026, seconda rata"));
    assert_eq!(report.next_date.as_deref(), Some("16/12/2026"));
    assert_eq!(report.days_to_next, Some(6));
    assert_eq!(report.future, 1);
    assert_eq!(report.past, 5);
    assert_eq!(report.rule, cifra_plan::TAX_DEADLINES_RULE);

    // Ordinamento per data reale, non per testo.
    let dates: Vec<&str> = report.rows.iter().map(|row| row.date.as_str()).collect();
    assert_eq!(
        dates,
        vec![
            "16/06/2026",
            "30/06/2026",
            "30/09/2026",
            "02/11/2026",
            "30/11/2026",
            "16/12/2026",
        ]
    );
    for row in &report.rows {
        assert!(!row.source.is_empty());
        assert!(row.source_url.starts_with("https://"));
        assert_eq!(
            row.state,
            if row.days > 0 {
                "future"
            } else if row.days == 0 {
                "today"
            } else {
                "past"
            }
        );
    }
}

#[test]
fn golden_il_giorno_della_scadenza_e_oggi_e_una_data_storta_e_un_errore() {
    let api = api();
    let today = api.tax_deadlines(&request("2026-06-30")).unwrap();
    assert_eq!(today.days_to_next, Some(0));
    let row = today
        .rows
        .iter()
        .find(|row| row.id == "saldo-e-acconto")
        .expect("saldo e acconto");
    assert_eq!(row.state, "today");
    // Solo l'acconto IMU è passato: la scadenza di oggi conta fra quelle da fare.
    assert_eq!(today.past, 1);
    assert_eq!(today.future, 5);

    assert!(api.tax_deadlines(&request("non-una-data")).is_err());
    // Dopo l'ultima data non c'è una prossima scadenza: la pagina lo dice.
    let after = api.tax_deadlines(&request("2027-01-31")).unwrap();
    assert_eq!(after.next_id, None);
    assert_eq!(after.days_to_next, None);
    assert_eq!(after.future, 0);
    assert!(after.missing[0].contains("Non verificato"));
}
