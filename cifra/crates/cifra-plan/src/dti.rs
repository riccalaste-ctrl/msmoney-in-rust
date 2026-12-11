//! Rapporto debito/reddito (DTI) su più finanziamenti.
//!
//! Decisioni:
//! - E1: il DTI è la somma delle rate mensili divisa per il reddito netto
//!   mensile; le rate sono quelle dichiarate, non ricalcolate.
//! - E2: soglie dichiarate: fino al 30% «sostenibile», fino al 35%
//!   «attenzione», oltre «alto». La soglia di riferimento è modificabile.
//! - E3: la rata massima è quella che porta il rapporto esattamente alla
//!   soglia; il margine è la differenza fra rata massima e rate attuali.

pub const DTI_RULE: &str = "Il rapporto debito/reddito è la somma delle rate mensili divisa per il reddito netto mensile. Fino al 30% il rapporto è sostenibile, fino al 35% richiede attenzione, oltre è alto. La rata massima è quella che porta il rapporto alla soglia scelta. Le rate sono quelle che dichiari: Cifra non le ricalcola e non conosce le altre rate che non inserisci.";

pub const DTI_WATCH_PCT: f64 = 30.0;
pub const DTI_DEFAULT_THRESHOLD_PCT: f64 = 35.0;

/// Parametri del calcolatore.
#[derive(Debug, Clone, PartialEq)]
pub struct DtiParams {
    pub monthly_income_minor: i64,
    pub installments_minor: Vec<i64>,
    pub threshold_pct: f64,
}

/// Esito del calcolatore.
#[derive(Debug, Clone, PartialEq)]
pub struct DtiReport {
    pub income_minor: i64,
    pub total_minor: i64,
    pub count: u32,
    pub ratio_pct: f64,
    /// `ok`, `watch` oppure `high`.
    pub state: String,
    pub threshold_pct: f64,
    pub max_installment_minor: i64,
    pub headroom_minor: i64,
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

/// Costruisce il rapporto.
pub fn dti_report(params: &DtiParams) -> DtiReport {
    let income = (params.monthly_income_minor.max(0) as f64) / 100.0;
    let installments: Vec<f64> = params
        .installments_minor
        .iter()
        .map(|value| ((*value).max(0) as f64) / 100.0)
        .collect();
    let total: f64 = installments.iter().sum();
    let threshold = finite(params.threshold_pct).clamp(1.0, 100.0);
    let ratio = if income > 0.0 {
        total / income * 100.0
    } else {
        0.0
    };
    let state = if income <= 0.0 {
        "high"
    } else if ratio <= DTI_WATCH_PCT {
        "ok"
    } else if ratio <= threshold {
        "watch"
    } else {
        "high"
    };
    let max_installment = income * threshold / 100.0;

    DtiReport {
        income_minor: to_minor(income),
        total_minor: to_minor(total),
        count: installments.len() as u32,
        ratio_pct: ratio,
        state: state.to_string(),
        threshold_pct: threshold,
        max_installment_minor: to_minor(max_installment),
        headroom_minor: to_minor(max_installment - total),
        rule: DTI_RULE.to_string(),
        missing: vec![
            "Il reddito è quello netto che dichiari: Cifra non legge la busta paga.".to_string(),
            "Le rate non inserite non sono contate: il rapporto può essere più alto di quello mostrato.".to_string(),
            "Le banche usano anche altri criteri (stabilità del reddito, garanzie, storico): il DTI non è un'approvazione.".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> DtiParams {
        DtiParams {
            monthly_income_minor: 250_000,
            installments_minor: vec![60_000, 15_000],
            threshold_pct: DTI_DEFAULT_THRESHOLD_PCT,
        }
    }

    #[test]
    fn golden_due_finanziamenti_su_dueemilacinquecento() {
        let report = dti_report(&base());
        assert_eq!(report.income_minor, 250_000);
        assert_eq!(report.total_minor, 75_000);
        assert_eq!(report.count, 2);
        assert!((report.ratio_pct - 30.0).abs() < 1e-9);
        assert_eq!(report.state, "ok", "30% è ancora sostenibile");
        assert_eq!(report.max_installment_minor, 87_500);
        assert_eq!(report.headroom_minor, 12_500);
    }

    #[test]
    fn golden_soglie_e_stati() {
        let watch = dti_report(&DtiParams {
            installments_minor: vec![82_500],
            ..base()
        });
        assert_eq!(watch.state, "watch");
        assert!((watch.ratio_pct - 33.0).abs() < 1e-9);
        let high = dti_report(&DtiParams {
            installments_minor: vec![100_000],
            ..base()
        });
        assert_eq!(high.state, "high");
        assert!(high.headroom_minor < 0);
    }

    #[test]
    fn golden_reddito_zero_non_divide() {
        let report = dti_report(&DtiParams {
            monthly_income_minor: 0,
            installments_minor: vec![50_000],
            threshold_pct: 35.0,
        });
        assert_eq!(report.ratio_pct, 0.0);
        assert_eq!(report.state, "high");
        assert_eq!(report.max_installment_minor, 0);
    }

    #[test]
    fn rate_negative_e_input_non_finiti_sono_zero() {
        let report = dti_report(&DtiParams {
            monthly_income_minor: 100_000,
            installments_minor: vec![-5_000, 0],
            threshold_pct: f64::NAN,
        });
        assert_eq!(report.total_minor, 0);
        assert_eq!(report.state, "ok");
        assert_eq!(report.threshold_pct, 1.0, "soglia non finita portata al minimo");
    }

    #[test]
    fn la_regola_dichiara_i_limiti() {
        let report = dti_report(&base());
        assert!(report.rule.contains("non le ricalcola"));
        assert_eq!(report.missing.len(), 3);
    }
}
