//! Strategia di estinzione debiti: snowball contro avalanche.
//!
//! Decisioni:
//! - E1: ogni mese maturano gli interessi sul saldo (tasso annuo / 12), poi si
//!   pagano le rate minime e con il resto si attacca un solo debito.
//! - E2: snowball attacca il saldo più piccolo, avalanche il tasso più alto;
//!   a parità vince il saldo più piccolo, poi il nome.
//! - E3: il budget mensile è la somma delle rate minime più l'extra e resta
//!   costante: quando un debito si chiude, la sua rata passa al successivo.
//! - E4: il confronto è con il pagamento delle sole rate minime, senza extra.
//! - E5: se il budget non copre gli interessi il piano non chiude entro 100
//!   anni e lo dichiara, invece di restituire un numero inventato.

pub const PAYOFF_RULE: &str = "Ogni mese maturano gli interessi sul saldo, si pagano le rate minime e con il resto si attacca un debito solo: snowball il saldo più piccolo, avalanche il tasso più alto. Il budget è la somma delle rate minime più l'extra e resta costante, così la rata di un debito chiuso passa al successivo. Il confronto è con le sole rate minime. Non considera penali di estinzione anticipata, tassi variabili e nuovi acquisti.";

pub const PAYOFF_MAX_MONTHS: u32 = 1_200;

/// Un debito in ingresso.
#[derive(Debug, Clone, PartialEq)]
pub struct DebtInput {
    pub name: String,
    pub balance_minor: i64,
    pub rate_pct: f64,
    pub min_payment_minor: i64,
}

/// Parametri del confronto.
#[derive(Debug, Clone, PartialEq)]
pub struct PayoffParams {
    pub debts: Vec<DebtInput>,
    pub extra_minor: i64,
}

/// Esito di una strategia.
#[derive(Debug, Clone, PartialEq)]
pub struct PayoffPlan {
    /// `snowball`, `avalanche` oppure `minimum`.
    pub strategy: String,
    pub months: u32,
    pub interest_minor: i64,
    pub paid_minor: i64,
    pub order: Vec<String>,
    pub closed: bool,
}

/// Esito del confronto.
#[derive(Debug, Clone, PartialEq)]
pub struct PayoffReport {
    pub snowball: PayoffPlan,
    pub avalanche: PayoffPlan,
    pub minimum_only: PayoffPlan,
    /// `snowball`, `avalanche` oppure `tie`.
    pub best: String,
    pub interest_saved_minor: i64,
    pub months_saved: u32,
    pub total_balance_minor: i64,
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

#[derive(Debug, Clone)]
struct Debt {
    name: String,
    balance: f64,
    rate: f64,
    min: f64,
}

fn simulate(debts: &[DebtInput], extra_minor: i64, strategy: &str) -> PayoffPlan {
    let mut items: Vec<Debt> = debts
        .iter()
        .map(|debt| Debt {
            name: debt.name.clone(),
            balance: (debt.balance_minor.max(0) as f64) / 100.0,
            rate: finite(debt.rate_pct).clamp(0.0, 200.0) / 100.0,
            min: (debt.min_payment_minor.max(0) as f64) / 100.0,
        })
        .collect();
    let extra = (extra_minor.max(0) as f64) / 100.0;
    let budget: f64 = items.iter().map(|debt| debt.min).sum::<f64>() + extra;
    let mut months = 0u32;
    let mut interest = 0.0f64;
    let mut paid = 0.0f64;
    let mut order: Vec<String> = Vec::new();

    while items.iter().any(|debt| debt.balance > 0.005) && months < PAYOFF_MAX_MONTHS {
        months += 1;
        for debt in items.iter_mut() {
            if debt.balance <= 0.0 {
                continue;
            }
            let charge = debt.balance * debt.rate / 12.0;
            interest += charge;
            debt.balance += charge;
        }
        let mut left = budget;
        for debt in items.iter_mut() {
            if debt.balance <= 0.0 {
                continue;
            }
            let pay = debt.min.min(debt.balance).min(left);
            debt.balance -= pay;
            left -= pay;
            paid += pay;
        }
        while left > 0.005 {
            let target = items
                .iter()
                .enumerate()
                .filter(|(_, debt)| debt.balance > 0.005)
                .min_by(|(_, a), (_, b)| {
                    if strategy == "snowball" {
                        a.balance
                            .partial_cmp(&b.balance)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then_with(|| b.rate.partial_cmp(&a.rate).unwrap_or(std::cmp::Ordering::Equal))
                    } else {
                        b.rate
                            .partial_cmp(&a.rate)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then_with(|| a.balance.partial_cmp(&b.balance).unwrap_or(std::cmp::Ordering::Equal))
                    }
                })
                .map(|(index, _)| index);
            let Some(index) = target else { break };
            if !order.contains(&items[index].name) {
                order.push(items[index].name.clone());
            }
            let pay = left.min(items[index].balance);
            items[index].balance -= pay;
            left -= pay;
            paid += pay;
        }
    }

    let closed = items.iter().all(|debt| debt.balance <= 0.005);
    PayoffPlan {
        strategy: strategy.to_string(),
        months,
        interest_minor: to_minor(interest),
        paid_minor: to_minor(paid),
        order,
        closed,
    }
}

/// Costruisce il confronto fra le due strategie e il pagamento minimo.
pub fn payoff_report(params: &PayoffParams) -> PayoffReport {
    let snowball = simulate(&params.debts, params.extra_minor, "snowball");
    let avalanche = simulate(&params.debts, params.extra_minor, "avalanche");
    let minimum_only = simulate(&params.debts, 0, "minimum");
    let best = if avalanche.interest_minor < snowball.interest_minor {
        "avalanche"
    } else if snowball.interest_minor < avalanche.interest_minor {
        "snowball"
    } else {
        "tie"
    };
    let winner = if best == "snowball" { &snowball } else { &avalanche };
    let total_balance: f64 = params
        .debts
        .iter()
        .map(|debt| (debt.balance_minor.max(0) as f64) / 100.0)
        .sum();

    PayoffReport {
        interest_saved_minor: minimum_only.interest_minor - winner.interest_minor,
        months_saved: minimum_only.months.saturating_sub(winner.months),
        best: best.to_string(),
        snowball,
        avalanche,
        minimum_only,
        total_balance_minor: to_minor(total_balance),
        rule: PAYOFF_RULE.to_string(),
        missing: vec![
            "Penali di estinzione anticipata e commissioni non sono calcolate.".to_string(),
            "I tassi sono fissi: un tasso variabile cambia il piano.".to_string(),
            "Nuovi acquisti a debito non sono previsti: il piano vale se non ne fai.".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> PayoffParams {
        PayoffParams {
            debts: vec![
                DebtInput {
                    name: "Carta".into(),
                    balance_minor: 500_000,
                    rate_pct: 18.0,
                    min_payment_minor: 15_000,
                },
                DebtInput {
                    name: "Prestito".into(),
                    balance_minor: 300_000,
                    rate_pct: 6.0,
                    min_payment_minor: 8_000,
                },
            ],
            extra_minor: 20_000,
        }
    }

    #[test]
    fn golden_snowball_chiude_il_piu_piccolo() {
        let report = payoff_report(&base());
        assert_eq!(report.snowball.months, 22);
        assert_eq!(report.snowball.interest_minor, 121_332);
        assert_eq!(report.snowball.order, vec!["Prestito", "Carta"]);
        assert!(report.snowball.closed);
    }

    #[test]
    fn golden_avalanche_chiude_il_piu_caro_e_costa_meno() {
        let report = payoff_report(&base());
        assert_eq!(report.avalanche.months, 21);
        assert_eq!(report.avalanche.interest_minor, 89_798);
        assert_eq!(report.avalanche.order, vec!["Carta", "Prestito"]);
        assert_eq!(report.best, "avalanche");
        assert_eq!(report.interest_saved_minor, 140_657);
        assert_eq!(report.months_saved, 24);
    }

    #[test]
    fn golden_senza_extra_si_paga_il_minimo() {
        let report = payoff_report(&PayoffParams {
            extra_minor: 0,
            ..base()
        });
        assert_eq!(report.minimum_only.months, 45);
        assert_eq!(report.minimum_only.interest_minor, 230_455);
        assert_eq!(report.total_balance_minor, 800_000);
    }

    #[test]
    fn golden_un_solo_debito_le_due_strategie_coincidono() {
        let report = payoff_report(&PayoffParams {
            debts: vec![DebtInput {
                name: "Mutuo".into(),
                balance_minor: 1_000_000,
                rate_pct: 3.0,
                min_payment_minor: 50_000,
            }],
            extra_minor: 10_000,
        });
        assert_eq!(report.snowball.months, report.avalanche.months);
        assert_eq!(report.snowball.interest_minor, report.avalanche.interest_minor);
        assert_eq!(report.best, "tie");
    }

    #[test]
    fn golden_budget_troppo_basso_non_chiude_e_lo_dichiara() {
        let report = payoff_report(&PayoffParams {
            debts: vec![DebtInput {
                name: "Usura".into(),
                balance_minor: 100_000,
                rate_pct: 120.0,
                min_payment_minor: 1_000,
            }],
            extra_minor: 0,
        });
        assert!(!report.snowball.closed);
        assert_eq!(report.snowball.months, PAYOFF_MAX_MONTHS);
    }

    #[test]
    fn input_degeneri_restano_finiti() {
        let report = payoff_report(&PayoffParams {
            debts: vec![DebtInput {
                name: "".into(),
                balance_minor: -100,
                rate_pct: f64::NAN,
                min_payment_minor: -50,
            }],
            extra_minor: -10,
        });
        assert_eq!(report.snowball.months, 0);
        assert_eq!(report.total_balance_minor, 0);
        assert!(report.interest_saved_minor >= 0);
    }

    #[test]
    fn la_regola_dichiara_i_limiti() {
        let report = payoff_report(&base());
        assert!(report.rule.contains("Non considera penali"));
        assert_eq!(report.missing.len(), 3);
    }
}
