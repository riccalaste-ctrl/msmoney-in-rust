//! Rendimento: XIRR, TWR, Modified Dietz e indicatori derivati (DOMAIN §4).
//!
//! Convenzione dei segni: **versamenti negativi**, prelievi e valore finale
//! positivi. Giorni effettivi / 365. XIRR risolto con Brent su `[−0,99; 10]`;
//! nessuna radice = errore esplicito, mai un valore inventato.
//!
//! Nota: il solver usa `f64` internamente (è analisi numerica, non contabilità);
//! gli importi restano `Money` esatti e il risultato esce in `Decimal`.

use chrono::NaiveDate;
use cifra_money::{Money, MoneyError, RoundingPolicy};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use thiserror::Error;

/// Errori di calcolo del rendimento.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ReturnError {
    #[error("servono almeno due flussi per calcolare il rendimento")]
    InsufficientFlows,
    #[error("nessuna radice reale nell'intervallo ammesso")]
    NoRoot,
    #[error("valore iniziale non positivo: impossibile calcolare il rendimento")]
    NonPositiveBase,
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
}

/// Flusso di cassa. `amount` negativo = versamento; positivo = prelievo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CashFlow {
    pub on: NaiveDate,
    pub amount: Money,
}

impl CashFlow {
    pub fn new(on: NaiveDate, amount: Money) -> Self {
        Self { on, amount }
    }
}

/// Valutazione del portafoglio a una data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Valuation {
    pub on: NaiveDate,
    pub value: Money,
    /// Flussi esterni netti **alla** data, convenzione XIRR (versamenti
    /// negativi), applicati al periodo successivo. Alla prima data è zero:
    /// il capitale iniziale è già nel valore.
    pub net_flow: Money,
}

/// Ricerca della radice con bracket esplicito.
///
/// Scansione del bracket `[−0,99; 10]` per individuare il cambio di segno, poi
/// bisezione fino a convergenza (tolleranza 1e-12). È deterministica e non può
/// divergere: se il bracket non contiene una radice, l'errore è esplicito.
fn solve_rate<F>(f: F, low: f64, high: f64) -> Option<f64>
where
    F: Fn(f64) -> f64,
{
    const STEPS: usize = 4000;
    let mut previous_x = low;
    let mut previous_y = f(low);
    if previous_y.abs() < 1e-12 {
        return Some(low);
    }
    for step in 1..=STEPS {
        let x = low + (high - low) * (step as f64) / (STEPS as f64);
        let y = f(x);
        if y.abs() < 1e-12 {
            return Some(x);
        }
        if previous_y.signum() != y.signum() {
            let mut a = previous_x;
            let mut b = x;
            let mut fa = previous_y;
            for _ in 0..300 {
                let middle = 0.5 * (a + b);
                let fm = f(middle);
                if fm.abs() < 1e-12 || (b - a).abs() < 1e-12 {
                    return Some(middle);
                }
                if fa.signum() != fm.signum() {
                    b = middle;
                } else {
                    a = middle;
                    fa = fm;
                }
            }
            return Some(0.5 * (a + b));
        }
        previous_x = x;
        previous_y = y;
    }
    None
}

/// XIRR: tasso annuo `r` tale che `Σ flusso_k / (1+r)^((d_k−d_0)/365) = 0`.
pub fn xirr(flows: &[CashFlow]) -> Result<Decimal, ReturnError> {
    if flows.len() < 2 {
        return Err(ReturnError::InsufficientFlows);
    }
    let mut ordered = flows.to_vec();
    ordered.sort_by_key(|flow| flow.on);
    let start = ordered[0].on;
    let series: Vec<(f64, f64)> = ordered
        .iter()
        .map(|flow| {
            let days = (flow.on - start).num_days() as f64;
            let amount = flow.amount.to_decimal().to_f64().unwrap_or(0.0);
            (days / 365.0, amount)
        })
        .collect();

    let npv = |rate: f64| -> f64 {
        series
            .iter()
            .map(|(years, amount)| amount / (1.0 + rate).powf(*years))
            .sum()
    };

    let rate = solve_rate(npv, -0.99, 10.0).ok_or(ReturnError::NoRoot)?;
    Decimal::from_f64_retain(rate)
        .map(|value| value.round_dp(6))
        .ok_or(ReturnError::NoRoot)
}

/// TWR: `Π(1 + r_i) − 1`, con `r_i = V_fine / (V_inizio + flusso) − 1`.
pub fn twr(valuations: &[Valuation]) -> Result<Decimal, ReturnError> {
    if valuations.len() < 2 {
        return Err(ReturnError::InsufficientFlows);
    }
    let mut ordered = valuations.to_vec();
    ordered.sort_by_key(|point| point.on);
    let mut product = Decimal::ONE;
    for window in ordered.windows(2) {
        // Versamento (negativo) → aumenta la base del periodo: value − net_flow.
        let start = window[0].value.minor() - window[0].net_flow.minor();
        if start <= 0 {
            return Err(ReturnError::NonPositiveBase);
        }
        let ratio = Decimal::from(window[1].value.minor()) / Decimal::from(start);
        product *= ratio;
    }
    Ok(product - Decimal::ONE)
}

/// Modified Dietz: `(V_fine − V_inizio − F) / (V_inizio + Σ w_k·F_k)`,
/// `w_k = (T − t_k) / T`.
pub fn modified_dietz(
    start_value: Money,
    end_value: Money,
    flows: &[CashFlow],
    start: NaiveDate,
    end: NaiveDate,
) -> Result<Decimal, ReturnError> {
    let total_days = (end - start).num_days();
    if total_days <= 0 {
        return Err(ReturnError::NonPositiveBase);
    }
    let total_days_dec = Decimal::from(total_days);
    let mut net_flow = 0_i128;
    let mut weighted = Decimal::ZERO;
    for flow in flows {
        if flow.on < start || flow.on > end {
            continue;
        }
        let amount = flow.amount.minor();
        net_flow += i128::from(amount);
        let days_invested = Decimal::from((end - flow.on).num_days());
        weighted += Decimal::from(amount) * days_invested / total_days_dec;
    }
    let base = Decimal::from(start_value.minor()) + weighted;
    if base <= Decimal::ZERO {
        return Err(ReturnError::NonPositiveBase);
    }
    let numerator = Decimal::from(end_value.minor())
        - Decimal::from(start_value.minor())
        - Decimal::from(net_flow);
    Ok(numerator / base)
}

/// Valore reale: `nominale / (CPI_t / CPI_0)`. Esempio DOMAIN: 110 con CPI 100→105 = 104,76.
pub fn real_value(nominal: Decimal, cpi_start: Decimal, cpi_end: Decimal) -> Decimal {
    if cpi_end.is_zero() || cpi_start.is_zero() {
        return nominal;
    }
    nominal / (cpi_end / cpi_start)
}

/// Rendimento reale a partire da quello nominale e dall'inflazione.
pub fn real_return(nominal: Decimal, inflation: Decimal) -> Decimal {
    (Decimal::ONE + nominal) / (Decimal::ONE + inflation) - Decimal::ONE
}

/// Yield on cost: proventi annui / costo di acquisto.
pub fn yield_on_cost(annual_income: Money, cost: Money) -> Result<Decimal, ReturnError> {
    if cost.minor() == 0 {
        return Err(ReturnError::NonPositiveBase);
    }
    Ok(Decimal::from(annual_income.minor()) / Decimal::from(cost.minor()))
}

/// Costo annuo di un TER: `valore × TER`.
pub fn ter_cost(value: Money, ter: Decimal) -> Result<Money, ReturnError> {
    Ok(Money::from_major(
        value.to_decimal() * ter,
        value.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    #[test]
    fn golden_41_simple_xirr() {
        let flows = vec![
            CashFlow::new(date(2025, 1, 1), euros(-100000)),
            CashFlow::new(date(2026, 1, 1), euros(110000)),
        ];
        let rate = xirr(&flows).unwrap();
        assert!(
            (rate - Decimal::from_str("0.10").unwrap()).abs()
                < Decimal::from_str("0.000001").unwrap()
        );
    }

    #[test]
    fn golden_42_xirr_with_contribution() {
        let flows = vec![
            CashFlow::new(date(2025, 1, 1), euros(-100000)),
            CashFlow::new(date(2026, 1, 1), euros(-100000)),
            CashFlow::new(date(2027, 1, 1), euros(231000)),
        ];
        let rate = xirr(&flows).unwrap();
        assert!(
            (rate - Decimal::from_str("0.10").unwrap()).abs()
                < Decimal::from_str("0.00001").unwrap()
        );

        let valuations = vec![
            Valuation {
                on: date(2025, 1, 1),
                value: euros(100000),
                net_flow: euros(0),
            },
            Valuation {
                on: date(2026, 1, 1),
                value: euros(110000),
                net_flow: euros(-100000),
            },
            Valuation {
                on: date(2027, 1, 1),
                value: euros(231000),
                net_flow: euros(0),
            },
        ];
        let total = twr(&valuations).unwrap();
        assert!(
            (total - Decimal::from_str("0.21").unwrap()).abs()
                < Decimal::from_str("0.00001").unwrap()
        );
    }

    #[test]
    fn golden_43_twr_is_not_xirr() {
        let valuations = vec![
            Valuation {
                on: date(2025, 1, 1),
                value: euros(100000),
                net_flow: euros(0),
            },
            Valuation {
                on: date(2026, 1, 1),
                value: euros(120000),
                net_flow: euros(-100000),
            },
            Valuation {
                on: date(2027, 1, 1),
                value: euros(198000),
                net_flow: euros(0),
            },
        ];
        let time_weighted = twr(&valuations).unwrap();
        assert!(
            (time_weighted - Decimal::from_str("0.08").unwrap()).abs()
                < Decimal::from_str("0.00001").unwrap()
        );

        let flows = vec![
            CashFlow::new(date(2025, 1, 1), euros(-100000)),
            CashFlow::new(date(2026, 1, 1), euros(-100000)),
            CashFlow::new(date(2027, 1, 1), euros(198000)),
        ];
        let money_weighted = xirr(&flows).unwrap();
        assert!(
            (money_weighted - Decimal::from_str("-0.006682").unwrap()).abs()
                < Decimal::from_str("0.00001").unwrap(),
            "XIRR atteso −0,6682 %, ottenuto {money_weighted}"
        );
    }

    #[test]
    fn no_root_is_an_explicit_error() {
        let flows = vec![
            CashFlow::new(date(2025, 1, 1), euros(-100000)),
            CashFlow::new(date(2026, 1, 1), euros(-100000)),
        ];
        assert!(xirr(&flows).is_err());
    }

    #[test]
    fn real_value_example() {
        let value = real_value(Decimal::from(110), Decimal::from(100), Decimal::from(105));
        assert_eq!(value.round_dp(2), Decimal::from_str("104.76").unwrap());
    }

    #[test]
    fn yield_and_ter_examples() {
        assert_eq!(
            yield_on_cost(euros(30000), euros(1000000)).unwrap(),
            Decimal::from_str("0.03").unwrap()
        );
        assert_eq!(
            ter_cost(euros(5000000), Decimal::from_str("0.0020").unwrap())
                .unwrap()
                .minor(),
            10000
        );
    }

    #[test]
    fn modified_dietz_matches_definition() {
        // 1.000 → 1.100 con versamento 100 a metà anno.
        let start = date(2025, 1, 1);
        let end = date(2026, 1, 1);
        let flows = vec![CashFlow::new(date(2025, 7, 2), euros(10000))];
        let rate = modified_dietz(euros(100000), euros(110000), &flows, start, end).unwrap();
        // (110000 − 100000 − 10000) / (100000 + 10000×0,5) ≈ 0
        assert!(rate.abs() < Decimal::from_str("0.0001").unwrap());
    }
}
