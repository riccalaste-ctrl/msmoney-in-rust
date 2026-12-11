//! Stipendio lordo → netto (riferimento Effetto Composto, «Lordo → Netto»).
//!
//! Decisioni:
//! - E1: scaglioni IRPEF 2026 come da catalogo FIS-7 (legge 199/2025): 23% fino
//!   a 28.000 €, 33% fino a 50.000 €, 43% oltre.
//! - E2: contributi INPS a carico del dipendente al 9,19% del lordo, senza
//!   massimale: il massimale è una regola del singolo fondo e non è verificato.
//! - E3: detrazione per lavoro dipendente da TUIR art. 13 (1.955 € fino a
//!   15.000 €; 1.910 + 1.190 × (28.000 − R)/13.000 fino a 28.000 €;
//!   1.910 × (50.000 − R)/22.000 fino a 50.000 €; zero oltre).
//! - E4: addizionali regionale e comunale sono percentuali dichiarate
//!   dall'utente (default 1,23% e 0,80%), non aliquote comunali reali.
//! - E5: il netto è annuo e diviso per il numero di mensilità scelto (12–14).

pub const SALARY_RULE: &str = "Lo stipendio netto è il lordo meno i contributi INPS (9,19%), l'IRPEF netta della detrazione per lavoro dipendente e le addizionali regionale e comunale. Gli scaglioni sono quelli 2026 (23%, 33%, 43%). Le addizionali sono percentuali dichiarate: l'aliquota vera dipende dal comune e dalla regione. Non è una busta paga: non considera conguagli, bonus, fringe benefit, altre detrazioni e il massimale contributivo.";

pub const SALARY_MIN_MONTHS: u32 = 12;
pub const SALARY_MAX_MONTHS: u32 = 14;

/// Parametri del calcolatore.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SalaryParams {
    pub gross_annual_minor: i64,
    pub inps_pct: f64,
    pub regional_pct: f64,
    pub municipal_pct: f64,
    pub months: u32,
}

/// Esito del calcolatore.
#[derive(Debug, Clone, PartialEq)]
pub struct SalaryReport {
    pub gross_minor: i64,
    pub contributions_minor: i64,
    pub taxable_minor: i64,
    pub irpef_gross_minor: i64,
    pub deduction_minor: i64,
    pub irpef_net_minor: i64,
    pub regional_minor: i64,
    pub municipal_minor: i64,
    pub net_minor: i64,
    pub net_monthly_minor: i64,
    pub effective_rate_pct: f64,
    pub months: u32,
    pub rule: String,
    pub missing: Vec<String>,
}

fn finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn to_minor(euro: f64) -> i64 {
    if !euro.is_finite() {
        return 0;
    }
    (euro * 100.0).round() as i64
}

/// IRPEF lorda 2026 su un imponibile in euro.
pub fn irpef_gross(taxable: f64) -> f64 {
    let taxable = taxable.max(0.0);
    if taxable <= 28_000.0 {
        taxable * 0.23
    } else if taxable <= 50_000.0 {
        28_000.0 * 0.23 + (taxable - 28_000.0) * 0.33
    } else {
        28_000.0 * 0.23 + 22_000.0 * 0.33 + (taxable - 50_000.0) * 0.43
    }
}

/// Detrazione per lavoro dipendente (TUIR art. 13) su un reddito in euro.
pub fn employee_deduction(income: f64) -> f64 {
    let income = income.max(0.0);
    if income <= 15_000.0 {
        1_955.0
    } else if income <= 28_000.0 {
        1_910.0 + 1_190.0 * (28_000.0 - income) / 13_000.0
    } else if income <= 50_000.0 {
        1_910.0 * (50_000.0 - income) / 22_000.0
    } else {
        0.0
    }
}

/// Costruisce il prospetto annuo.
pub fn salary_report(params: &SalaryParams) -> SalaryReport {
    let gross = (params.gross_annual_minor.max(0) as f64) / 100.0;
    let inps_pct = finite(params.inps_pct).clamp(0.0, 100.0);
    let regional_pct = finite(params.regional_pct).clamp(0.0, 100.0);
    let municipal_pct = finite(params.municipal_pct).clamp(0.0, 100.0);
    let months = params.months.clamp(SALARY_MIN_MONTHS, SALARY_MAX_MONTHS);

    let contributions = gross * inps_pct / 100.0;
    let taxable = (gross - contributions).max(0.0);
    let irpef_gross_value = irpef_gross(taxable);
    let deduction = employee_deduction(taxable).min(irpef_gross_value);
    let irpef_net = (irpef_gross_value - deduction).max(0.0);
    let regional = taxable * regional_pct / 100.0;
    let municipal = taxable * municipal_pct / 100.0;
    let net = (gross - contributions - irpef_net - regional - municipal).max(0.0);
    let effective_rate = if gross > 0.0 {
        (gross - net) / gross * 100.0
    } else {
        0.0
    };

    SalaryReport {
        gross_minor: to_minor(gross),
        contributions_minor: to_minor(contributions),
        taxable_minor: to_minor(taxable),
        irpef_gross_minor: to_minor(irpef_gross_value),
        deduction_minor: to_minor(deduction),
        irpef_net_minor: to_minor(irpef_net),
        regional_minor: to_minor(regional),
        municipal_minor: to_minor(municipal),
        net_minor: to_minor(net),
        net_monthly_minor: to_minor(net / months as f64),
        effective_rate_pct: effective_rate,
        months,
        rule: SALARY_RULE.to_string(),
        missing: vec![
            "Il massimale contributivo e le riduzioni INPS per redditi bassi non sono applicati.".to_string(),
            "Bonus, fringe benefit, conguagli e altre detrazioni non sono calcolati.".to_string(),
            "Le addizionali usano le percentuali dichiarate, non l'aliquota del tuo comune.".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> SalaryParams {
        SalaryParams {
            gross_annual_minor: 3_000_000,
            inps_pct: 9.19,
            regional_pct: 1.23,
            municipal_pct: 0.8,
            months: 12,
        }
    }

    #[test]
    fn golden_trentamila_lordi() {
        let report = salary_report(&base());
        assert_eq!(report.contributions_minor, 275_700);
        assert_eq!(report.taxable_minor, 2_724_300);
        assert_eq!(report.irpef_gross_minor, 626_589);
        assert_eq!(report.deduction_minor, 197_929);
        assert_eq!(report.irpef_net_minor, 428_660);
        assert_eq!(report.regional_minor, 33_509);
        assert_eq!(report.municipal_minor, 21_794);
        assert_eq!(report.net_minor, 2_240_337);
        assert_eq!(report.net_monthly_minor, 186_695);
        assert!((report.effective_rate_pct - 25.32).abs() < 0.01);
    }

    #[test]
    fn golden_scaglioni_2026() {
        // 28.000 € di imponibile: tutto al 23%.
        assert!((irpef_gross(28_000.0) - 6_440.0).abs() < 1e-9);
        // 50.000 €: 6.440 + 22.000 × 33%.
        assert!((irpef_gross(50_000.0) - 13_700.0).abs() < 1e-9);
        // Oltre 50.000: 13.700 + 43% dell'eccedenza.
        assert!((irpef_gross(60_000.0) - 18_000.0).abs() < 1e-9);
        // Detrazioni: piena sotto 15.000, zero sopra 50.000.
        assert!((employee_deduction(10_000.0) - 1_955.0).abs() < 1e-9);
        assert!((employee_deduction(28_000.0) - 1_910.0).abs() < 1e-9);
        assert!((employee_deduction(50_000.0)).abs() < 1e-9);
    }

    #[test]
    fn golden_reddito_basso_e_alto() {
        let low = salary_report(&SalaryParams {
            gross_annual_minor: 1_200_000,
            ..base()
        });
        assert!(low.irpef_net_minor > 0 && low.irpef_net_minor < low.irpef_gross_minor);
        assert!(low.net_minor > 0);
        let high = salary_report(&SalaryParams {
            gross_annual_minor: 8_000_000,
            ..base()
        });
        assert!(high.effective_rate_pct > low.effective_rate_pct);
        assert!(high.net_minor < high.gross_minor);
    }

    #[test]
    fn input_degeneri_restano_finiti() {
        let report = salary_report(&SalaryParams {
            gross_annual_minor: -500,
            inps_pct: f64::NAN,
            regional_pct: f64::INFINITY,
            municipal_pct: -3.0,
            months: 0,
        });
        assert_eq!(report.gross_minor, 0);
        assert_eq!(report.net_minor, 0);
        assert_eq!(report.months, SALARY_MIN_MONTHS);
        assert!(report.effective_rate_pct.is_finite());
    }

    #[test]
    fn le_mensilita_cambiano_il_mensile_non_il_netto() {
        let dodici = salary_report(&base());
        let quattordici = salary_report(&SalaryParams { months: 14, ..base() });
        assert_eq!(dodici.net_minor, quattordici.net_minor);
        assert!(quattordici.net_monthly_minor < dodici.net_monthly_minor);
    }
}
