//! Test di FIS-7 «Regole in vigore»: catalogo chiuso con la fonte accanto.

use super::*;

fn request(as_of: &str) -> TaxRulesRequest {
    TaxRulesRequest {
        as_of: as_of.into(),
    }
}

fn api() -> Api {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([43_u8; 32])).unwrap();
    Api::new(store, Currency::EUR)
}

#[test]
fn golden_il_catalogo_espone_aree_fonti_e_anni() {
    let report = api().tax_rules(&request("2026-12-10")).unwrap();
    assert_eq!(report.as_of, "10/12/2026");
    assert_eq!(report.total, 10);
    assert_eq!(report.groups.len(), 4);
    assert_eq!(report.groups[0].label, "IRPEF");
    assert_eq!(report.groups[3].label, "Cripto-attività");
    assert_eq!(report.years, vec![2025, 2026]);
    assert_eq!(report.rule, cifra_plan::TAX_RULES_RULE);
    assert_eq!(report.missing.len(), 2);

    // Ogni riga porta la fonte: nessun numero nudo.
    for group in &report.groups {
        for row in &group.rows {
            assert!(!row.source.is_empty());
            assert!(row.source_url.starts_with("https://"));
            assert!(!row.source_date.is_empty());
            assert_eq!(row.area, group.area);
            assert_eq!(row.area_label, group.label);
        }
    }
    let irpef_2026 = report.groups[0]
        .rows
        .iter()
        .find(|row| row.year == 2026)
        .expect("regola IRPEF 2026");
    assert!(irpef_2026.detail.contains("33%"));
}

#[test]
fn golden_la_data_non_valida_e_un_errore_e_il_catalogo_non_calcola_imposte() {
    let api = api();
    // Accetta sia ISO sia giorno/mese/anno; solo il testo senza senso è errore.
    assert_eq!(
        api.tax_rules(&request("10/12/2026")).unwrap().as_of,
        "10/12/2026"
    );
    assert!(api.tax_rules(&request("non-una-data")).is_err());
    let report = api.tax_rules(&request("2026-12-10")).unwrap();
    // Nessun campo di imposta: il catalogo racconta le regole, non le applica.
    assert_eq!(
        report
            .groups
            .iter()
            .map(|group| group.rows.len())
            .sum::<usize>(),
        10
    );
    assert!(report.missing[1].contains("non dice quanto devi pagare"));
}
