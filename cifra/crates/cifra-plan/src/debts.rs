//! Debiti e prestiti (PAT-6, DOMAIN §18).
//!
//! Stato di un piano a una data e simulazioni di estinzione anticipata e di
//! tasso variabile. Nessuna formula nuova: si contano le rate già scadute del
//! piano di §10 e si applicano `early_repayment`/`rate_reset` al residuo.

use chrono::NaiveDate;
use cifra_money::Money;

use crate::{early_repayment, rate_reset, AmortizationPlan, EarlyRepayment, PlanError};

/// Regola dichiarata dalla pagina e dai test.
pub const DEBTS_RULE: &str = "Una rata è pagata quando la sua scadenza è al massimo la data scelta. Il residuo è il saldo del piano dopo l'ultima rata pagata. L'estinzione parziale toglie l'importo dal residuo e ricalcola il piano dalla rata successiva: stessa rata con durata più corta, oppure stessa durata con rata più bassa. Il tasso variabile ricalcola la rata dal residuo alla data di reset con il nuovo tasso. Gli interessi risparmiati sono gli interessi che restavano meno quelli del nuovo piano.";

/// Stato di un debito alla data scelta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebtPosition {
    pub paid: u32,
    pub remaining: u32,
    pub outstanding: Money,
    pub interest_paid: Money,
    pub interest_remaining: Money,
    pub next_due: Option<NaiveDate>,
    pub next_payment: Option<Money>,
    pub closed: bool,
}

/// Interessi del piano dopo `month` rate.
fn interest_after(plan: &AmortizationPlan, month: u32) -> Result<Money, PlanError> {
    let mut total = Money::zero(plan.principal.currency());
    for row in plan.rows.iter().filter(|row| row.index > month) {
        total = total.checked_add(row.interest)?;
    }
    Ok(total)
}

/// Rate pagate, residuo e interessi alla data scelta.
pub fn debt_position(plan: &AmortizationPlan, as_of: NaiveDate) -> Result<DebtPosition, PlanError> {
    let mut paid = 0_u32;
    let mut outstanding = plan.principal;
    let mut interest_paid = Money::zero(plan.principal.currency());
    for row in &plan.rows {
        if row.due_on <= as_of {
            paid += 1;
            outstanding = row.balance;
            interest_paid = interest_paid.checked_add(row.interest)?;
        }
    }
    let next = plan.rows.iter().find(|row| row.due_on > as_of);
    Ok(DebtPosition {
        paid,
        remaining: plan.months.saturating_sub(paid),
        outstanding,
        interest_paid,
        interest_remaining: interest_after(plan, paid)?,
        next_due: next.map(|row| row.due_on),
        next_payment: next.map(|row| row.payment),
        closed: outstanding.is_zero(),
    })
}

/// Esito di un'estinzione anticipata parziale sul residuo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebtEarlyOutcome {
    pub residual_before: Money,
    pub amount: Money,
    pub new_payment: Money,
    pub new_months: u32,
    /// Rata nuova meno rata del piano: negativa quando la rata scende.
    pub payment_delta: Money,
    pub interest_before: Money,
    pub interest_after: Money,
    pub interest_saved: Money,
}

/// Estinzione parziale applicata alla rata `month` (0 = nessuna rata pagata).
pub fn early_repayment_outcome(
    plan: &AmortizationPlan,
    month: u32,
    amount: Money,
    mode: EarlyRepayment,
    start: NaiveDate,
) -> Result<DebtEarlyOutcome, PlanError> {
    if month >= plan.months {
        return Err(PlanError::Invalid("prestito già estinto".into()));
    }
    let residual_before = plan.balance_after(month);
    let interest_before = interest_after(plan, month)?;
    let next = early_repayment(plan, month, amount, mode, start)?;
    Ok(DebtEarlyOutcome {
        residual_before,
        amount,
        new_payment: next.payment,
        new_months: next.months,
        payment_delta: next.payment.checked_sub(plan.payment)?,
        interest_before,
        interest_after: next.total_interest,
        interest_saved: interest_before.checked_sub(next.total_interest)?,
    })
}

/// Esito di un reset del tasso variabile sul residuo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebtRateOutcome {
    pub residual_before: Money,
    pub old_payment: Money,
    pub new_payment: Money,
    pub payment_delta: Money,
    pub new_months: u32,
    pub interest_before: Money,
    pub interest_after: Money,
    /// Interessi nuovi meno interessi che restavano: positiva = più cari.
    pub interest_delta: Money,
}

/// Reset del tasso alla rata `month` con il nuovo tasso annuo.
pub fn rate_reset_outcome(
    plan: &AmortizationPlan,
    month: u32,
    new_rate: impl Into<rust_decimal::Decimal>,
    start: NaiveDate,
) -> Result<DebtRateOutcome, PlanError> {
    if month >= plan.months {
        return Err(PlanError::Invalid("prestito già estinto".into()));
    }
    let interest_before = interest_after(plan, month)?;
    let next = rate_reset(plan, month, new_rate.into(), start)?;
    Ok(DebtRateOutcome {
        residual_before: plan.balance_after(month),
        old_payment: plan.payment,
        new_payment: next.payment,
        payment_delta: next.payment.checked_sub(plan.payment)?,
        new_months: next.months,
        interest_before,
        interest_after: next.total_interest,
        interest_delta: next.total_interest.checked_sub(interest_before)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amortize;
    use cifra_money::Currency;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn golden_10_1() -> AmortizationPlan {
        amortize(
            euros(10_000_000),
            Decimal::from_str("0.036").unwrap(),
            240,
            date(2026, 1, 1),
        )
        .unwrap()
    }

    /// Golden 18.1: prestito a tasso zero di 1.200 € in 12 rate.
    #[test]
    fn golden_18_1_state_and_early_repayment() {
        let plan = amortize(euros(120_000), Decimal::ZERO, 12, date(2026, 1, 1)).unwrap();
        let position = debt_position(&plan, date(2026, 4, 30)).unwrap();
        assert_eq!(position.paid, 4);
        assert_eq!(position.remaining, 8);
        assert_eq!(position.outstanding.minor(), 80_000);
        assert_eq!(position.interest_paid.minor(), 0);
        assert_eq!(position.next_due, Some(date(2026, 5, 1)));
        assert_eq!(position.next_payment.unwrap().minor(), 10_000);
        assert!(!position.closed);

        let shorter = early_repayment_outcome(
            &plan,
            4,
            euros(30_000),
            EarlyRepayment::ReduceDuration,
            date(2026, 1, 1),
        )
        .unwrap();
        assert_eq!(shorter.residual_before.minor(), 80_000);
        assert_eq!(shorter.new_payment.minor(), 10_000);
        assert_eq!(shorter.new_months, 5);
        assert!(shorter.interest_saved.is_zero());

        let cheaper = early_repayment_outcome(
            &plan,
            4,
            euros(30_000),
            EarlyRepayment::ReducePayment,
            date(2026, 1, 1),
        )
        .unwrap();
        assert_eq!(cheaper.new_months, 8);
        assert_eq!(cheaper.new_payment.minor(), 6_250);
        assert_eq!(cheaper.payment_delta.minor(), -3_750);
    }

    #[test]
    fn before_start_nothing_is_paid_and_after_the_end_the_debt_is_closed() {
        let plan = amortize(euros(120_000), Decimal::ZERO, 12, date(2026, 1, 1)).unwrap();
        let before = debt_position(&plan, date(2025, 12, 31)).unwrap();
        assert_eq!(before.paid, 0);
        assert_eq!(before.outstanding.minor(), 120_000);
        assert_eq!(before.next_due, Some(date(2026, 1, 1)));

        let after = debt_position(&plan, date(2027, 6, 30)).unwrap();
        assert_eq!(after.paid, 12);
        assert_eq!(after.remaining, 0);
        assert!(after.outstanding.is_zero());
        assert!(after.closed);
        assert!(after.next_due.is_none());
    }

    #[test]
    fn paid_and_remaining_interest_add_up_to_the_plan_total() {
        let plan = golden_10_1();
        let position = debt_position(&plan, date(2026, 12, 31)).unwrap();
        assert_eq!(position.paid, 12);
        assert_eq!(position.remaining, 228);
        assert_eq!(position.next_due, Some(date(2027, 1, 1)));
        assert_eq!(
            position.interest_paid.minor() + position.interest_remaining.minor(),
            plan.total_interest.minor()
        );
    }

    #[test]
    fn rate_reset_on_the_residual_makes_the_payment_rise() {
        let plan = golden_10_1();
        let outcome = rate_reset_outcome(
            &plan,
            12,
            Decimal::from_str("0.05").unwrap(),
            date(2026, 1, 1),
        )
        .unwrap();
        assert_eq!(outcome.new_months, 228);
        assert_eq!(outcome.residual_before, plan.balance_after(12));
        assert!(outcome.new_payment.minor() > outcome.old_payment.minor());
        assert!(outcome.payment_delta.minor() > 0);
        assert!(outcome.interest_delta.minor() > 0);
        assert_eq!(
            outcome.interest_delta.minor(),
            outcome.interest_after.minor() - outcome.interest_before.minor()
        );
    }

    #[test]
    fn early_repayment_rejects_bad_amounts_and_closed_loans() {
        let plan = amortize(euros(120_000), Decimal::ZERO, 12, date(2026, 1, 1)).unwrap();
        assert!(early_repayment_outcome(
            &plan,
            4,
            euros(0),
            EarlyRepayment::ReduceDuration,
            date(2026, 1, 1)
        )
        .is_err());
        assert!(early_repayment_outcome(
            &plan,
            4,
            euros(80_000),
            EarlyRepayment::ReduceDuration,
            date(2026, 1, 1)
        )
        .is_err());
        assert!(early_repayment_outcome(
            &plan,
            12,
            euros(1_000),
            EarlyRepayment::ReduceDuration,
            date(2026, 1, 1)
        )
        .is_err());
    }

    #[test]
    fn rule_mentions_the_paid_installment_rule() {
        assert!(DEBTS_RULE.contains("scadenza"));
        assert!(DEBTS_RULE.contains("residuo"));
    }
}
