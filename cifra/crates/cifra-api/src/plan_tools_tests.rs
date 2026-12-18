//! Test dei quattro strumenti di calcolo: stipendio, DTI, comprare/affittare,
//! estinzione debiti. Ogni comando deve restituire gli stessi numeri del
//! motore e non rompersi con input degeneri.

use super::*;

fn api() -> Api {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([61_u8; 32])).unwrap();
    Api::new(store, Currency::EUR)
}

#[test]
fn golden_stipendio_lordo_netto() {
    let dto = api()
        .salary(&SalaryRequest {
            gross_annual_minor: 3_000_000,
            inps_pct: 9.19,
            regional_pct: 1.23,
            municipal_pct: 0.8,
            months: 12,
        })
        .unwrap();
    assert_eq!(dto.gross_minor, 3_000_000);
    assert_eq!(dto.contributions_minor, 275_700);
    assert_eq!(dto.taxable_minor, 2_724_300);
    assert_eq!(dto.irpef_gross_minor, 626_589);
    assert_eq!(dto.deduction_minor, 197_929);
    assert_eq!(dto.irpef_net_minor, 428_660);
    assert_eq!(dto.regional_minor, 33_509);
    assert_eq!(dto.municipal_minor, 21_794);
    assert_eq!(dto.net_minor, 2_240_337);
    assert_eq!(dto.net_monthly_minor, 186_695);
    assert_eq!(dto.rule, cifra_plan::SALARY_RULE);
    assert_eq!(dto.missing.len(), 3);
}

#[test]
fn golden_dti_con_due_finanziamenti() {
    let dto = api()
        .dti(&DtiRequest {
            monthly_income_minor: 250_000,
            installments_minor: vec![60_000, 15_000],
            threshold_pct: 35.0,
        })
        .unwrap();
    assert_eq!(dto.total_minor, 75_000);
    assert_eq!(dto.count, 2);
    assert!((dto.ratio_pct - 30.0).abs() < 1e-9);
    assert_eq!(dto.state, "ok");
    assert_eq!(dto.max_installment_minor, 87_500);
    assert_eq!(dto.headroom_minor, 12_500);
    assert_eq!(dto.rule, cifra_plan::DTI_RULE);
}

#[test]
fn golden_comprare_o_affittare() {
    let dto = api()
        .rentbuy(&RentBuyRequest {
            price_minor: 25_000_000,
            down_payment_minor: 5_000_000,
            mortgage_rate_pct: 3.0,
            mortgage_years: 25,
            purchase_costs_pct: 9.0,
            maintenance_pct: 1.0,
            property_growth_pct: 2.0,
            rent_monthly_minor: 90_000,
            rent_growth_pct: 2.0,
            invest_return_pct: 5.0,
            horizon_years: 20,
        })
        .unwrap();
    assert_eq!(dto.rows.len(), 20);
    assert_eq!(dto.payment_minor, 94_842);
    assert_eq!(dto.buyer_monthly_minor, 115_676);
    assert_eq!(dto.buyer_final_minor, 32_005_006);
    assert_eq!(dto.renter_final_minor, 23_245_966);
    assert_eq!(dto.difference_minor, 8_759_039);
    assert_eq!(dto.break_even_year, Some(6));
    assert_eq!(dto.winner, "buy");
    assert_eq!(dto.rule, cifra_plan::RENTBUY_RULE);
}

#[test]
fn golden_estinzione_debiti() {
    let dto = api()
        .payoff(&PayoffRequest {
            debts: vec![
                PayoffDebtDto {
                    name: "Carta".into(),
                    balance_minor: 500_000,
                    rate_pct: 18.0,
                    min_payment_minor: 15_000,
                },
                PayoffDebtDto {
                    name: "Prestito".into(),
                    balance_minor: 300_000,
                    rate_pct: 6.0,
                    min_payment_minor: 8_000,
                },
            ],
            extra_minor: 20_000,
        })
        .unwrap();
    assert_eq!(dto.snowball.months, 22);
    assert_eq!(dto.snowball.interest_minor, 121_332);
    assert_eq!(dto.snowball.order, vec!["Prestito", "Carta"]);
    assert_eq!(dto.avalanche.months, 21);
    assert_eq!(dto.avalanche.interest_minor, 89_798);
    assert_eq!(dto.avalanche.order, vec!["Carta", "Prestito"]);
    assert_eq!(dto.minimum_only.months, 45);
    assert_eq!(dto.minimum_only.interest_minor, 230_455);
    assert_eq!(dto.best, "avalanche");
    assert_eq!(dto.interest_saved_minor, 140_657);
    assert_eq!(dto.months_saved, 24);
    assert_eq!(dto.total_balance_minor, 800_000);
    assert_eq!(dto.rule, cifra_plan::PAYOFF_RULE);
}

#[test]
fn valori_degeneri_non_producono_numeri_rotti() {
    let api = api();
    let salary = api
        .salary(&SalaryRequest {
            gross_annual_minor: 0,
            inps_pct: f64::NAN,
            regional_pct: f64::NAN,
            municipal_pct: f64::NAN,
            months: 0,
        })
        .unwrap();
    assert_eq!(salary.net_minor, 0);
    assert_eq!(salary.months, cifra_plan::SALARY_MIN_MONTHS);
    assert!(salary.effective_rate_pct.is_finite());

    let dti = api
        .dti(&DtiRequest {
            monthly_income_minor: 0,
            installments_minor: vec![],
            threshold_pct: f64::NAN,
        })
        .unwrap();
    assert_eq!(dti.ratio_pct, 0.0);
    assert_eq!(dti.state, "high");

    let rentbuy = api
        .rentbuy(&RentBuyRequest {
            price_minor: 0,
            down_payment_minor: 0,
            mortgage_rate_pct: f64::NAN,
            mortgage_years: 0,
            purchase_costs_pct: f64::NAN,
            maintenance_pct: f64::NAN,
            property_growth_pct: f64::NAN,
            rent_monthly_minor: 0,
            rent_growth_pct: f64::NAN,
            invest_return_pct: f64::NAN,
            horizon_years: 0,
        })
        .unwrap();
    assert_eq!(rentbuy.rows.len(), 1);
    assert!(rentbuy.difference_minor.abs() < 1);

    let payoff = api
        .payoff(&PayoffRequest {
            debts: vec![],
            extra_minor: 0,
        })
        .unwrap();
    assert_eq!(payoff.snowball.months, 0);
    assert_eq!(payoff.total_balance_minor, 0);
}
