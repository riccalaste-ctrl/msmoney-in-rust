//! engine — motori di calcolo puri, indipendenti dalla GUI e dal database.

pub mod auth;
pub mod auto_budget;
pub mod cheques;
pub mod currency;
pub mod investments;
pub mod invoices;
pub mod loans;
pub mod planning;
pub mod portfolio_analysis;
pub mod portfolio_view;
pub mod products;
pub mod quotes;
pub mod reconcile;
pub mod reports;

use crate::arith::{div_round, Rounding};
use crate::money::Money;

/// Proiezione semplice del budget: quanto resterebbe a fine mese al ritmo attuale.
///
/// Il ritmo è `speso × giorni / giorno`, calcolato in interi e arrotondato una
/// volta sola: la proiezione di una spesa di 300.000 al decimo giorno di un
/// mese da 30 è esattamente 900.000, non il valore che la virgola mobile
/// sposta di un centesimo.
pub fn budget_projection(budget: Money, spent: Money, day: u32, days_in_month: u32) -> Money {
    if day == 0 || days_in_month == 0 {
        return budget;
    }
    let pace = Money(div_round(
        spent.cents() as i128 * days_in_month as i128,
        day as i128,
        Rounding::HalfUp,
    ) as i64);
    budget - pace
}

/// Tasso di risparmio (percentuale delle entrate non spese).
pub fn savings_rate(income: Money, expense: Money) -> f64 {
    if income.is_zero() {
        0.0
    } else {
        ((income.units() - expense.units()) / income.units()) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proiezione_budget() {
        let p = budget_projection(
            Money::from_units(1_000_000),
            Money::from_units(300_000),
            10,
            30,
        );
        assert_eq!(p, Money::from_units(100_000));
    }

    #[test]
    fn tasso_risparmio() {
        assert!((savings_rate(Money::from_units(1000), Money::from_units(750)) - 25.0).abs() < 1e-9);
        assert_eq!(savings_rate(Money::ZERO, Money::from_units(10)), 0.0);
    }
}
