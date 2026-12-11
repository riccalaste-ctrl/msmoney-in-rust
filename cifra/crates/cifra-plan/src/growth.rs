//! Crescita del capitale e inflazione (riferimento: Effetto Composto).
//!
//! Decisioni:
//! - E1: il tasso annuo è nominale con capitalizzazione mensile; il tasso
//!   annuo effettivo è `(1 + r/12)^12 - 1`, dichiarato in pagina, mai confuso
//!   con il nominale.
//! - E2: i versamenti sono a fine mese e non vengono rivalutati: il totale
//!   versato è la somma aritmetica di capitale iniziale e versamenti.
//! - E3: il valore reale è il saldo scontato con l'inflazione dello stesso
//!   anno, così importi e rendimento reale restano nella stessa unità.
//! - E4: input non finiti valgono zero; anni limitati a 1–60; tassi inferiori
//!   a −99% sono portati a −99% per non annullare il fattore di crescita.
//! - E5: il tempo di raddoppio è esatto (`ln 2 / ln(1 + tasso)`), non la
//!   regola del 72, ed è assente quando il tasso non è positivo.

/// Limiti dichiarati nella pagina.
pub const GROWTH_MAX_YEARS: u32 = 60;
pub const GROWTH_RULE: &str = "Il saldo cresce con il tasso annuo nominale capitalizzato ogni mese; i versamenti sono a fine mese e il capitale iniziale è investito dal primo mese. Il valore reale sconta l'inflazione dello stesso anno. Il tempo di raddoppio è calcolato sul tasso effettivo, non con la regola del 72. È uno scenario aritmetico, non una previsione: non considera tasse, costi e volatilità.";

/// Parametri del calcolatore.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrowthParams {
    pub initial_minor: i64,
    pub monthly_minor: i64,
    pub annual_rate_pct: f64,
    pub inflation_pct: f64,
    pub years: u32,
}

/// Una riga per anno.
#[derive(Debug, Clone, PartialEq)]
pub struct GrowthYear {
    pub year: u32,
    pub deposited_minor: i64,
    pub balance_minor: i64,
    pub real_balance_minor: i64,
    pub interest_minor: i64,
    pub real_interest_minor: i64,
}

/// Esito del calcolatore.
#[derive(Debug, Clone, PartialEq)]
pub struct GrowthReport {
    pub rows: Vec<GrowthYear>,
    pub final_minor: i64,
    pub final_real_minor: i64,
    pub deposited_minor: i64,
    pub interest_minor: i64,
    pub interest_real_minor: i64,
    pub multiplier_nominal: f64,
    pub multiplier_real: f64,
    pub effective_annual_pct: f64,
    pub doubling_years: Option<f64>,
    pub doubling_years_real: Option<f64>,
    pub purchasing_power_loss_pct: f64,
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

fn non_negative(value: f64) -> f64 {
    finite(value).max(0.0)
}

fn clamp_rate(value: f64) -> f64 {
    finite(value).clamp(-99.0, 1000.0)
}

fn to_minor(value: f64) -> i64 {
    if !value.is_finite() {
        return 0;
    }
    value.round() as i64
}

fn doubling_years(rate: f64) -> Option<f64> {
    if rate <= 0.0 || !rate.is_finite() {
        return None;
    }
    let base = 1.0 + rate;
    if base <= 1.0 {
        return None;
    }
    Some(std::f64::consts::LN_2 / base.ln())
}

/// Costruisce il piano anno per anno.
pub fn growth_report(params: &GrowthParams) -> GrowthReport {
    let years = params.years.clamp(1, GROWTH_MAX_YEARS);
    let initial = non_negative(params.initial_minor as f64);
    let monthly = non_negative(params.monthly_minor as f64);
    let nominal_pct = clamp_rate(params.annual_rate_pct) / 100.0;
    let inflation_pct = clamp_rate(params.inflation_pct) / 100.0;
    let monthly_rate = nominal_pct / 12.0;
    let yearly_factor = (1.0 + monthly_rate).powi(12);
    let inflation_factor = 1.0 + inflation_pct;
    let effective = if monthly_rate == 0.0 {
        0.0
    } else if 1.0 + monthly_rate <= 0.0 {
        -1.0
    } else {
        yearly_factor - 1.0
    };

    let mut rows = Vec::with_capacity(years as usize);
    let mut balance = initial;
    let mut deposited = initial;
    for year in 1..=years {
        for _ in 0..12 {
            balance = balance * (1.0 + monthly_rate) + monthly;
            deposited += monthly;
        }
        let deflator = if inflation_factor > 0.0 {
            inflation_factor.powi(year as i32)
        } else {
            1.0
        };
        let real_balance = if deflator > 0.0 { balance / deflator } else { balance };
        let interest = balance - deposited;
        let real_interest = real_balance - deposited;
        rows.push(GrowthYear {
            year,
            deposited_minor: to_minor(deposited),
            balance_minor: to_minor(balance),
            real_balance_minor: to_minor(real_balance),
            interest_minor: to_minor(interest),
            real_interest_minor: to_minor(real_interest),
        });
    }

    let last = rows.last().expect("almeno un anno");
    let multiplier_nominal = if deposited > 0.0 {
        balance / deposited
    } else {
        0.0
    };
    let multiplier_real = if deposited > 0.0 {
        (last.real_balance_minor as f64) / deposited
    } else {
        0.0
    };
    let purchasing_power_loss = if balance > 0.0 {
        ((balance - last.real_balance_minor as f64) / balance) * 100.0
    } else {
        0.0
    };

    GrowthReport {
        final_minor: last.balance_minor,
        final_real_minor: last.real_balance_minor,
        deposited_minor: last.deposited_minor,
        interest_minor: last.interest_minor,
        interest_real_minor: last.real_interest_minor,
        multiplier_nominal,
        multiplier_real,
        effective_annual_pct: effective * 100.0,
        doubling_years: doubling_years(effective),
        doubling_years_real: doubling_years(effective - inflation_pct),
        purchasing_power_loss_pct: purchasing_power_loss,
        rows,
        rule: GROWTH_RULE.to_string(),
        missing: vec![
            "Tasse e costi non sono calcolati: il saldo è lordo e senza commissioni.".to_string(),
            "Il rendimento è costante per tutti gli anni: la volatilità e le sequenze di rendimenti sono nella simulazione FIRE.".to_string(),
            "L'inflazione è un tasso unico: l'inflazione personale non è misurata.".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> GrowthParams {
        GrowthParams {
            initial_minor: 1_000_000,
            monthly_minor: 30_000,
            annual_rate_pct: 6.0,
            inflation_pct: 2.0,
            years: 20,
        }
    }

    #[test]
    fn golden_venti_anni_di_versamenti() {
        let report = growth_report(&base());
        assert_eq!(report.rows.len(), 20);
        assert_eq!(report.deposited_minor, 1_000_000 + 30_000 * 240);
        // 10.000 € a 6% nominale mensile per 20 anni + 300 € al mese.
        assert_eq!(report.final_minor, 17_171_431);
        assert_eq!(report.interest_minor, 8_971_431);
        assert!((report.effective_annual_pct - 6.167_781).abs() < 1e-4);
        assert!((report.multiplier_nominal - 2.094_077).abs() < 1e-4);
        let doubling = report.doubling_years.expect("tasso positivo");
        assert!((doubling - 11.5813).abs() < 1e-3, "raddoppio {doubling}");
        assert_eq!(report.final_real_minor, 11_555_881);
        assert_eq!(report.interest_real_minor, 3_355_881);
    }

    #[test]
    fn golden_senza_versamenti_il_saldo_e_solo_capitale() {
        let report = growth_report(&GrowthParams {
            initial_minor: 500_000,
            monthly_minor: 0,
            annual_rate_pct: 0.0,
            inflation_pct: 0.0,
            years: 10,
        });
        assert_eq!(report.final_minor, 500_000);
        assert_eq!(report.interest_minor, 0);
        assert_eq!(report.multiplier_nominal, 1.0);
        assert_eq!(report.doubling_years, None);
        assert_eq!(report.rows[9].balance_minor, 500_000);
    }

    #[test]
    fn il_valore_reale_scende_con_l_inflazione() {
        let nominal = growth_report(&GrowthParams {
            inflation_pct: 0.0,
            ..base()
        });
        let inflato = base();
        let real = growth_report(&inflato);
        assert_eq!(nominal.final_minor, real.final_minor);
        assert!(real.final_real_minor < nominal.final_minor);
        assert!(real.purchasing_power_loss_pct > 0.0);
        assert_eq!(real.interest_real_minor, real.final_real_minor - real.deposited_minor);
    }

    #[test]
    fn i_tassi_negativi_tolgono_capitale_senza_esplodere() {
        let report = growth_report(&GrowthParams {
            annual_rate_pct: -50.0,
            inflation_pct: 0.0,
            ..base()
        });
        assert!(report.final_minor < report.deposited_minor);
        assert_eq!(report.doubling_years, None);
        assert_eq!(report.doubling_years_real, None);
    }

    #[test]
    fn input_degeneri_restano_finiti() {
        let report = growth_report(&GrowthParams {
            initial_minor: 100,
            monthly_minor: -500,
            annual_rate_pct: f64::NAN,
            inflation_pct: f64::INFINITY,
            years: 0,
        });
        assert_eq!(report.rows.len(), 1);
        assert_eq!(report.final_minor, 100);
        assert_eq!(report.rows[0].deposited_minor, 100, "versamenti negativi a zero");
        assert!(report.multiplier_nominal.is_finite());
        assert!(report.purchasing_power_loss_pct.is_finite());
    }

    #[test]
    fn anni_limitati_e_crescita_monotona() {
        let report = growth_report(&GrowthParams {
            years: 500,
            ..base()
        });
        assert_eq!(report.rows.len(), GROWTH_MAX_YEARS as usize);
        for pair in report.rows.windows(2) {
            assert!(pair[1].balance_minor >= pair[0].balance_minor);
        }
    }

    #[test]
    fn la_regola_dichiara_i_limiti() {
        let report = growth_report(&base());
        assert!(report.rule.contains("non una previsione"));
        assert_eq!(report.missing.len(), 3);
    }
}
