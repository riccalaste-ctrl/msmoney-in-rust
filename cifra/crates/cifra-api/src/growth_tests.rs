//! Test del comando «Crescita del capitale»: piano annuo, saldo reale, limiti.

use super::*;

fn api() -> Api {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([59_u8; 32])).unwrap();
    Api::new(store, Currency::EUR)
}

fn request() -> GrowthRequest {
    GrowthRequest {
        initial_minor: 1_000_000,
        monthly_minor: 30_000,
        annual_rate_pct: 6.0,
        inflation_pct: 2.0,
        years: 20,
    }
}

#[test]
fn golden_il_comando_restituisce_lo_stesso_piano_del_motore() {
    let dto = api().growth(&request()).unwrap();
    let report = cifra_plan::growth_report(&cifra_plan::GrowthParams {
        initial_minor: 1_000_000,
        monthly_minor: 30_000,
        annual_rate_pct: 6.0,
        inflation_pct: 2.0,
        years: 20,
    });
    assert_eq!(dto.rows.len(), 20);
    assert_eq!(dto.final_minor, report.final_minor);
    assert_eq!(dto.final_real_minor, report.final_real_minor);
    assert_eq!(dto.deposited_minor, 8_200_000);
    assert_eq!(dto.interest_minor, 8_971_431);
    assert_eq!(dto.rule, cifra_plan::GROWTH_RULE);
    assert_eq!(dto.missing.len(), 3);
    assert!(dto.final_real_minor < dto.final_minor);
    assert_eq!(
        dto.rows.last().map(|row| row.year),
        Some(20),
        "l'ultima riga è l'anno dell'orizzonte"
    );
}

#[test]
fn valori_degeneri_non_producono_numeri_rotti() {
    let dto = api()
        .growth(&GrowthRequest {
            initial_minor: 0,
            monthly_minor: 0,
            annual_rate_pct: f64::NAN,
            inflation_pct: f64::NAN,
            years: 0,
        })
        .unwrap();
    assert_eq!(dto.rows.len(), 1);
    assert_eq!(dto.final_minor, 0);
    assert!(dto.multiplier_nominal.is_finite());
    assert!(dto.purchasing_power_loss_pct.is_finite());
    assert!(dto.doubling_years.is_none());
}
