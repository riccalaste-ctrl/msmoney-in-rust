//! Pianificazione: mutui, obiettivi, FIRE, Monte Carlo (DOMAIN §10).
//!
//! L'ammortamento alla francese è calcolato con aritmetica decimale e importi
//! interi: la rata è arrotondata una volta e l'ultima riga chiude a zero.

#![forbid(unsafe_code)]

mod fire;
pub use fire::{
    monte_carlo_fire, resolve_fire_seed, FireMonteCarloParams, FireMonteCarloResult, FirePathPoint,
};

// Dataset storico conservato come riferimento documentale; il simulatore FIRE
// usa ora i rendimenti e le volatilità dichiarati dall'utente.
#[allow(dead_code)]
mod historical;
pub use historical::{
    FIRE_HISTORICAL_FIRST_YEAR, FIRE_HISTORICAL_LAST_YEAR, FIRE_HISTORICAL_SOURCE,
    FIRE_HISTORICAL_SOURCE_URL, FIRE_HISTORICAL_YEARS,
};

mod property;
pub use property::{
    analyze_properties, PropertyHoldingInput, PropertyHoldingResult, PropertyPortfolioInput,
    PropertyPortfolioResult, RenovationResult,
};

mod debts;
pub use debts::{
    debt_position, early_repayment_outcome, rate_reset_outcome, DebtEarlyOutcome, DebtPosition,
    DebtRateOutcome, DEBTS_RULE,
};

mod risk;
pub use risk::{
    coverage_report, CoverageError, CoverageReport, RiskNeed, COVERAGE_RULE, DISABILITY_YEARS,
    LIABILITY_REFERENCE_MINOR, LIFE_EXPENSE_YEARS,
};

mod mifid;
pub use mifid::{
    analyze_mifid, MifidAdequacy, MifidAllocationRow, MifidInstrument, MifidInstrumentResult,
    MifidKnowledge, MifidObjective, MifidProfileInput, MifidReport, MifidScoreComponent,
};

mod profile;
pub use profile::{
    assess_coherence, mifid_input, profile_equity_far, profile_equity_tolerance, profile_label,
    score_questionnaire, volatility_band, AllocationCoherence, CoherenceOutcome, DimensionScore,
    ProfileCoherence, Question, QuestionAnswer, QuestionDimension, QuestionOption,
    QuestionnaireScores, VolatilityCoherence, PROFILE_DISCLAIMER, PROFILE_RULE,
    QUESTIONNAIRE_VERSION, QUESTIONS,
};

mod backtest;
mod chronology;
mod currency;
mod deductible;
mod network;
pub use backtest::{
    backtest_report, BacktestReport, BacktestWindow, BacktestYear, BACKTEST_FIRST_YEAR,
    BACKTEST_LAST_YEAR, BACKTEST_RULE, BACKTEST_WINDOW_YEARS, MSCI_LICENSE, MSCI_SOURCE,
    MSCI_SOURCE_URL, MSCI_WORLD_ANNUAL_RETURNS,
};
pub use currency::{
    currency_report, eur_rate, unit_rate, CurrencyExposure, CurrencyInput, CurrencyPositionInput,
    CurrencyReport, CurrencyRow, CurrencySeries, RatePoint, CURRENCY_RULE, FX_TREND_YEARS,
    RATE_CURRENCIES, RATE_FIRST_YEAR, RATE_LAST_YEAR, RATE_LICENSE, RATE_SOURCE, RATE_SOURCE_URL,
};
pub use network::{
    network_report, CallInput, ConsentInput, NetworkCallRow, NetworkConsent, NetworkQuery,
    NetworkReport, NetworkSymbol, NetworkTotals, SymbolInput, NETWORK_PAGE_LIMIT, NETWORK_POLICY,
    NETWORK_PURPOSES, NETWORK_RULE, NETWORK_WINDOWS,
};
mod tax_calendar;
pub use deductible::{
    deductible_report, rule_for, tax_rule_for, tax_year_of, DeductibleEntryInput, DeductibleGroup,
    DeductibleKind, DeductibleLine, DeductibleReport, DeductibleTagRule, DEDUCTIBLE_CATALOG,
    DEDUCTIBLE_RULE,
};
mod tax_rules;
pub use tax_calendar::{
    tax_deadlines_report, TaxDeadline, TaxDeadlineRow, TaxDeadlinesReport, TAX_DEADLINES,
    TAX_DEADLINES_RULE,
};
pub use tax_rules::{
    tax_rules_report, TaxRule, TaxRuleGroup, TaxRuleRow, TaxRulesReport, TAX_RULES, TAX_RULES_RULE,
    TAX_RULE_AREAS,
};
mod dti;
pub use dti::{dti_report, DtiParams, DtiReport, DTI_DEFAULT_THRESHOLD_PCT, DTI_RULE, DTI_WATCH_PCT};
mod payoff;
pub use payoff::{
    payoff_report, DebtInput, PayoffParams, PayoffPlan, PayoffReport, PAYOFF_MAX_MONTHS, PAYOFF_RULE,
};
mod rentbuy;
pub use rentbuy::{
    annuity_payment, rentbuy_report, RentBuyParams, RentBuyReport, RentBuyYear, RENTBUY_MAX_YEARS,
    RENTBUY_RULE,
};
mod salary;
pub use salary::{
    employee_deduction, irpef_gross, salary_report, SalaryParams, SalaryReport, SALARY_MAX_MONTHS,
    SALARY_MIN_MONTHS, SALARY_RULE,
};
mod growth;
pub use growth::{
    growth_report, GrowthParams, GrowthReport, GrowthYear, GROWTH_MAX_YEARS, GROWTH_RULE,
};
mod search;
pub use chronology::{
    chronology_report, ChronologyDay, ChronologyEntityTotal, ChronologyQuery, ChronologyRecord,
    ChronologyReport, ChronologyRow, ChronologyTotals, CHRONOLOGY_ENTITIES, CHRONOLOGY_PAGE_LIMIT,
    CHRONOLOGY_RULE, CHRONOLOGY_WINDOWS,
};
pub use search::{
    search_report, SearchGroup, SearchRecord, SearchReport, SEARCH_GROUPS, SEARCH_GROUP_LIMIT,
    SEARCH_RULE,
};

mod transfer;
pub use transfer::{
    plan_transfer, TransferEntity, TransferPlan, TransferSection, TransferSectionPlan,
    TRANSFER_FORMAT, TRANSFER_RULE, TRANSFER_VERSION,
};

mod vault;
pub use vault::{
    vault_report, vault_status, VaultEntry, VaultKindTotal, VaultLink, VaultReport, VaultStatus,
    VaultTotals, VAULT_EMPTY, VAULT_EXPIRY_WARN_DAYS, VAULT_RULE,
};

mod vehicles;
pub use vehicles::{
    analyze_vehicles, DurableGood, DurableSection, VehicleCurvePoint, VehiclesReport,
    VehiclesTotals, VEHICLES_EMPTY, VEHICLES_RULE,
};

mod pension;
pub use pension::{
    analyze_pension, PensionCurvePoint, PensionReport, PensionSection, PensionTotals,
    PublicPensionEstimate, RetirementHolding, PENSION_EMPTY, PENSION_RULE, PUBLIC_PENSION_SOURCE,
};

mod credits;
pub use credits::{
    analyze_credits, Credit, CreditCurvePoint, CreditsReport, CreditsTotals, CREDITS_EMPTY,
    CREDITS_NO_RECOVERY_ESTIMATE, CREDITS_OTHER_REDIRECT, CREDITS_RULE,
};

mod decumulation;
pub use decumulation::{
    plan_decumulation, AnnuityComparison, Bucket, BucketAmounts, DecumulationParams,
    DecumulationReport, DecumulationTotals, DecumulationYear, Guardrail, DECUMULATION_EMPTY,
    DECUMULATION_NO_ANNUITY, DECUMULATION_NO_PENSION, DECUMULATION_NO_TAXES, DECUMULATION_RULE,
    DECUMULATION_SINGLE_RETURN,
};

mod mortgage;
pub use mortgage::{
    compare_mortgage, InvestComparison, InvestOutcome, MortgageCompareParams, MortgageComparison,
    MortgageScenario, ScenarioKind, MORTGAGE_EMPTY, MORTGAGE_NO_RESET, MORTGAGE_NO_SUBROGATION,
    MORTGAGE_NO_TAXES, MORTGAGE_RATE_DIFF_NOT_INVESTED, MORTGAGE_RETURN_ASSUMPTION, MORTGAGE_RULE,
};

mod lifeline;
pub use lifeline::{
    project_lifeline, validate_life_event, LifeLineParams, LifeLineReport, LifeLineTotals,
    LifeLineYear, YearAdjustment, LIFELINE_EMPTY, LIFELINE_NO_PENSION, LIFELINE_NO_TAXES,
    LIFELINE_RULE, LIFELINE_SINGLE_RETURN,
};

mod scenario;
pub use scenario::{
    preset_scenarios, project_scenario, validate_scenario, validate_shock, ScenarioParams,
    ScenarioReport, ScenarioTotals, ScenarioYear, ShockDecomposition, SCENARIO_EMPTY,
    SCENARIO_NO_MORTGAGE_RATE, SCENARIO_NO_TAXES, SCENARIO_PARTIAL_PARAMETRIC_NOT_IN_MC,
    SCENARIO_RULE, SCENARIO_SINGLE_RETURN,
};

use chrono::{Datelike, Months, NaiveDate};
use cifra_money::{Money, MoneyError, RoundingPolicy};
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errori di pianificazione.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PlanError {
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("parametri non validi: {0}")]
    Invalid(String),
    #[error("nessun scenario generato")]
    EmptySimulation,
}

/// Riga del piano di ammortamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmortizationRow {
    pub index: u32,
    pub due_on: NaiveDate,
    pub payment: Money,
    pub interest: Money,
    pub principal: Money,
    pub balance: Money,
}

/// Piano di ammortamento completo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmortizationPlan {
    pub principal: Money,
    pub annual_rate: Decimal,
    pub months: u32,
    pub payment: Money,
    pub rows: Vec<AmortizationRow>,
    pub total_interest: Money,
    pub total_paid: Money,
}

impl AmortizationPlan {
    /// Residuo dopo `month` rate.
    pub fn balance_after(&self, month: u32) -> Money {
        self.rows
            .iter()
            .find(|row| row.index == month)
            .map(|row| row.balance)
            .unwrap_or_else(|| Money::zero(self.principal.currency()))
    }
}

/// Tasso mensile da TAN annuo.
fn monthly_rate(annual: Decimal) -> Decimal {
    annual / Decimal::from(12)
}

/// Rata costante: `P·i / (1 − (1+i)^−n)`.
/// Il fattore di sconto è calcolato con moltiplicazioni decimali (nessun float),
/// quindi la rata è arrotondata una sola volta.
pub fn payment_for(
    principal: Money,
    annual_rate: Decimal,
    months: u32,
) -> Result<Money, PlanError> {
    if months == 0 {
        return Err(PlanError::Invalid("durata nulla".into()));
    }
    let capital = principal.to_decimal();
    let rate = monthly_rate(annual_rate);
    if rate.is_zero() {
        return Ok(Money::from_major(
            capital / Decimal::from(months),
            principal.currency(),
            RoundingPolicy::HalfEven,
        )?);
    }
    let mut growth = Decimal::ONE;
    for _ in 0..months {
        growth *= Decimal::ONE + rate;
    }
    let payment = capital * rate * growth / (growth - Decimal::ONE);
    Ok(Money::from_major(
        payment,
        principal.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Piano di ammortamento alla francese, rata costante.
pub fn amortize(
    principal: Money,
    annual_rate: Decimal,
    months: u32,
    start: NaiveDate,
) -> Result<AmortizationPlan, PlanError> {
    if principal.minor() <= 0 || months == 0 {
        return Err(PlanError::Invalid("capitale o durata non validi".into()));
    }
    let rate = monthly_rate(annual_rate);
    let payment = payment_for(principal, annual_rate, months)?;
    let mut balance = principal;
    let mut rows = Vec::with_capacity(months as usize);
    let mut total_interest = Money::zero(principal.currency());

    for index in 1..=months {
        let interest = Money::from_major(
            balance.to_decimal() * rate,
            principal.currency(),
            RoundingPolicy::HalfEven,
        )?;
        let mut principal_part = payment.checked_sub(interest)?;
        let mut actual_payment = payment;
        let mut new_balance = balance.checked_sub(principal_part)?;

        // Ultima rata (o residuo minimo): chiude esattamente a zero.
        if index == months || new_balance.is_negative() {
            principal_part = balance;
            actual_payment = balance.checked_add(interest)?;
            new_balance = Money::zero(principal.currency());
        }

        total_interest = total_interest.checked_add(interest)?;
        rows.push(AmortizationRow {
            index,
            due_on: start
                .checked_add_months(Months::new(index - 1))
                .unwrap_or(start),
            payment: actual_payment,
            interest,
            principal: principal_part,
            balance: new_balance,
        });
        balance = new_balance;
    }

    let total_paid = principal.checked_add(total_interest)?;
    Ok(AmortizationPlan {
        principal,
        annual_rate,
        months,
        payment,
        rows,
        total_interest,
        total_paid,
    })
}

/// Modalità di estinzione anticipata parziale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EarlyRepayment {
    /// Riduce la rata, stessa durata residua.
    ReducePayment,
    /// Mantiene la rata, riduce la durata.
    ReduceDuration,
}

/// Estinzione anticipata parziale applicata al residuo di un piano.
pub fn early_repayment(
    plan: &AmortizationPlan,
    month: u32,
    amount: Money,
    mode: EarlyRepayment,
    start: NaiveDate,
) -> Result<AmortizationPlan, PlanError> {
    let residual = plan.balance_after(month);
    if amount.minor() <= 0 || amount.minor() >= residual.minor() {
        return Err(PlanError::Invalid(
            "l'estinzione parziale deve essere minore del residuo".into(),
        ));
    }
    let new_balance = residual.checked_sub(amount)?;
    let remaining = plan.months - month;
    let restart = start
        .checked_add_months(Months::new(month))
        .unwrap_or(start);
    match mode {
        EarlyRepayment::ReducePayment => {
            amortize(new_balance, plan.annual_rate, remaining, restart)
        }
        EarlyRepayment::ReduceDuration => {
            // Stessa rata: si simula il residuo finché non si azzera.
            plan_with_fixed_payment(new_balance, plan.annual_rate, plan.payment, restart)
        }
    }
}

/// Piano con rata **fissa** (usato dall'estinzione anticipata che accorcia la
/// durata): si simula il residuo finché non arriva a zero.
pub fn plan_with_fixed_payment(
    principal: Money,
    annual_rate: Decimal,
    payment: Money,
    start: NaiveDate,
) -> Result<AmortizationPlan, PlanError> {
    if payment.minor() <= 0 || principal.minor() <= 0 {
        return Err(PlanError::Invalid("rata o capitale non validi".into()));
    }
    let rate = monthly_rate(annual_rate);
    let mut balance = principal;
    let mut rows = Vec::new();
    let mut total_interest = Money::zero(principal.currency());
    for index in 1..=1200_u32 {
        let interest = Money::from_major(
            balance.to_decimal() * rate,
            principal.currency(),
            RoundingPolicy::HalfEven,
        )?;
        let principal_part = payment.checked_sub(interest)?;
        if principal_part.minor() <= 0 {
            return Err(PlanError::Invalid(
                "la rata non copre gli interessi: durata infinita".into(),
            ));
        }
        let new_balance = if principal_part.minor() >= balance.minor() {
            Money::zero(principal.currency())
        } else {
            balance.checked_sub(principal_part)?
        };
        let actual_payment = if new_balance.is_zero() {
            balance.checked_add(interest)?
        } else {
            payment
        };
        total_interest = total_interest.checked_add(interest)?;
        rows.push(AmortizationRow {
            index,
            due_on: start
                .checked_add_months(Months::new(index - 1))
                .unwrap_or(start),
            payment: actual_payment,
            interest,
            principal: if new_balance.is_zero() {
                balance
            } else {
                principal_part
            },
            balance: new_balance,
        });
        balance = new_balance;
        if balance.is_zero() {
            break;
        }
    }
    if !balance.is_zero() {
        return Err(PlanError::Invalid(
            "durata oltre il limite di 100 anni".into(),
        ));
    }
    let months = rows.len() as u32;
    let total_paid = principal.checked_add(total_interest)?;
    Ok(AmortizationPlan {
        principal,
        annual_rate,
        months,
        payment,
        rows,
        total_interest,
        total_paid,
    })
}

/// Tasso variabile: ricalcola il piano dal residuo a una data di reset.
pub fn rate_reset(
    plan: &AmortizationPlan,
    month: u32,
    new_annual_rate: Decimal,
    start: NaiveDate,
) -> Result<AmortizationPlan, PlanError> {
    let residual = plan.balance_after(month);
    let remaining = plan.months - month;
    let restart = start
        .checked_add_months(Months::new(month))
        .unwrap_or(start);
    amortize(residual, new_annual_rate, remaining, restart)
}

/// Tasso di risparmio: `(entrate − uscite) / entrate`.
pub fn savings_rate(income: Money, expenses: Money) -> Result<Decimal, PlanError> {
    if income.minor() <= 0 {
        return Err(PlanError::Invalid("entrate non positive".into()));
    }
    Ok(Decimal::from(income.minor() - expenses.minor()) / Decimal::from(income.minor()))
}

/// Mesi di fondo di emergenza: `liquidità / spesa mensile essenziale`.
pub fn emergency_fund_months(
    liquid: Money,
    monthly_essential: Money,
) -> Result<Decimal, PlanError> {
    if monthly_essential.minor() <= 0 {
        return Err(PlanError::Invalid("spesa mensile non positiva".into()));
    }
    Ok(Decimal::from(liquid.minor()) / Decimal::from(monthly_essential.minor()))
}

/// Numero FIRE: `spesa annua / tasso di prelievo`.
pub fn fire_number(annual_expenses: Money, withdrawal_rate: Decimal) -> Result<Money, PlanError> {
    if withdrawal_rate <= Decimal::ZERO {
        return Err(PlanError::Invalid("tasso di prelievo non positivo".into()));
    }
    Ok(Money::from_major(
        annual_expenses.to_decimal() / withdrawal_rate,
        annual_expenses.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Sensibilità del numero FIRE ai tassi di prelievo indicati (3 %, 3,5 %, 4 %).
pub fn fire_sensitivity(
    annual_expenses: Money,
    rates: &[Decimal],
) -> Result<Vec<(Decimal, Money)>, PlanError> {
    rates
        .iter()
        .map(|rate| Ok((*rate, fire_number(annual_expenses, *rate)?)))
        .collect()
}

/// Contributo mensile necessario per raggiungere un obiettivo.
/// Con rendimento atteso `r` mensile: `rata = gap × r / ((1+r)^n − 1)`.
pub fn goal_monthly_contribution(
    gap: Money,
    months: u32,
    annual_return: Decimal,
) -> Result<Money, PlanError> {
    if months == 0 {
        return Err(PlanError::Invalid("orizzonte nullo".into()));
    }
    let rate = annual_return / Decimal::from(12);
    let contribution = if rate.is_zero() {
        gap.to_decimal() / Decimal::from(months)
    } else {
        let mut growth = Decimal::ONE;
        for _ in 0..months {
            growth *= Decimal::ONE + rate;
        }
        gap.to_decimal() * rate / (growth - Decimal::ONE)
    };
    Ok(Money::from_major(
        contribution,
        gap.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Parametri di una simulazione Monte Carlo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonteCarloParams {
    pub initial: Money,
    pub monthly_contribution: Money,
    pub years: u32,
    /// Rendimento annuo atteso in forma decimale (0,06 = 6 %).
    pub expected_return: f64,
    pub volatility: f64,
    pub inflation: f64,
    /// Obiettivo in valuta reale (oggi).
    pub target: Money,
    pub scenarios: u32,
    /// Seme esplicito: stessa semente ⇒ stesso risultato.
    pub seed: u64,
}

/// Esito della simulazione.
#[derive(Debug, Clone, PartialEq)]
pub struct MonteCarloResult {
    pub p10: Money,
    pub p50: Money,
    pub p90: Money,
    pub success_probability: f64,
    /// Errore standard della proporzione stimata (Glasserman 2004, §1.1).
    pub success_rate_standard_error: f64,
    /// Estremo inferiore dell'intervallo di confidenza al 95%.
    pub success_rate_ci95_low: f64,
    /// Estremo superiore dell'intervallo di confidenza al 95%.
    pub success_rate_ci95_high: f64,
    pub scenarios: u32,
    pub seed: u64,
}

/// Monte Carlo con `ChaCha8` e seme esplicito (DOMAIN §10).
/// L'etichetta "Scenario simulato, non previsione" è responsabilità della UI.
pub fn monte_carlo(params: &MonteCarloParams) -> Result<MonteCarloResult, PlanError> {
    if params.scenarios == 0 || params.years == 0 {
        return Err(PlanError::EmptySimulation);
    }
    let months = params.years * 12;
    let currency = params.initial.currency();
    let mut rng = ChaCha8Rng::seed_from_u64(params.seed);
    let mut outcomes: Vec<i64> = Vec::with_capacity(params.scenarios as usize);
    let monthly_return = params.expected_return / 12.0;
    let monthly_vol = params.volatility / 12.0_f64.sqrt();
    let monthly_inflation = (1.0 + params.inflation).powf(1.0 / 12.0) - 1.0;

    for _ in 0..params.scenarios {
        let mut value = params.initial.minor() as f64;
        let mut deflator = 1.0_f64;
        for _ in 0..months {
            // Normale standard: Box-Muller sui bit del generatore.
            let u1 = (rng.next_u64() as f64 + 1.0) / (u64::MAX as f64 + 1.0);
            let u2 = (rng.next_u64() as f64 + 1.0) / (u64::MAX as f64 + 1.0);
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            let rate = monthly_return + monthly_vol * z;
            value = value * (1.0 + rate) + params.monthly_contribution.minor() as f64;
            deflator *= 1.0 + monthly_inflation;
        }
        outcomes.push((value / deflator).round() as i64);
    }

    outcomes.sort_unstable();
    let percentile = |p: f64| -> i64 {
        let index = ((outcomes.len() - 1) as f64 * p).round() as usize;
        outcomes[index.min(outcomes.len() - 1)]
    };
    let successful = outcomes
        .iter()
        .filter(|value| **value >= params.target.minor())
        .count();
    let success_probability = successful as f64 / outcomes.len() as f64;
    let (success_rate_standard_error, success_rate_ci95_low, success_rate_ci95_high) =
        proportion_confidence_interval_95(success_probability, params.scenarios);

    Ok(MonteCarloResult {
        p10: Money::from_minor(percentile(0.10), currency),
        p50: Money::from_minor(percentile(0.50), currency),
        p90: Money::from_minor(percentile(0.90), currency),
        success_probability,
        success_rate_standard_error,
        success_rate_ci95_low,
        success_rate_ci95_high,
        scenarios: params.scenarios,
        seed: params.seed,
    })
}

/// Errore standard e intervallo di confidenza al 95% per una proporzione
/// stimata con `scenarios` simulazioni indipendenti.
pub fn proportion_confidence_interval_95(success_rate: f64, scenarios: u32) -> (f64, f64, f64) {
    if !success_rate.is_finite() || scenarios < 2 {
        return (
            0.0,
            success_rate.clamp(0.0, 1.0),
            success_rate.clamp(0.0, 1.0),
        );
    }
    let p = success_rate.clamp(0.0, 1.0);
    let n = f64::from(scenarios);
    let sample_std_dev = ((n / (n - 1.0)) * p * (1.0 - p)).sqrt();
    let standard_error = sample_std_dev / n.sqrt();
    let half_width = 1.959_963_984_540_054 * standard_error;
    (
        standard_error,
        (p - half_width).max(0.0),
        (p + half_width).min(1.0),
    )
}

/// Tasso di prelievo sicuro usato per FIRE, con sensibilità mostrata in UI.
pub fn default_withdrawal_rates() -> [Decimal; 3] {
    [Decimal::new(3, 2), Decimal::new(35, 3), Decimal::new(4, 2)]
}

/// Costo totale di un mutuo comprensivo di commissioni.
pub fn loan_total_cost(plan: &AmortizationPlan, fees: Money) -> Result<Money, PlanError> {
    Ok(plan.total_interest.checked_add(fees)?)
}

/// Anno di calendario di una rata (utile per la UI).
pub fn installment_year(start: NaiveDate, index: u32) -> i32 {
    start
        .checked_add_months(Months::new(index.saturating_sub(1)))
        .map(|date| date.year())
        .unwrap_or_else(|| start.year())
}

/// Conversione di comodo per la UI: percentuale leggibile.
pub fn as_percent(value: Decimal) -> Decimal {
    (value * Decimal::from(100)).round_dp(2)
}

/// Importo mensile in unità minori (solo per diagnostica interna).
pub fn monthly_minor(value: Money) -> i64 {
    value.minor()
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
    fn golden_101_french_amortization() {
        let plan = amortize(
            euros(10000000),
            Decimal::from_str("0.036").unwrap(),
            240,
            date(2026, 1, 1),
        )
        .unwrap();
        assert_eq!(plan.payment.minor(), 58511);
        assert_eq!(plan.rows[0].interest.minor(), 30000);
        assert_eq!(plan.rows[0].principal.minor(), 28511);
        assert_eq!(plan.rows[0].balance.minor(), 9971489);
        assert_eq!(plan.rows[1].interest.minor(), 29914);
        assert_eq!(plan.rows[1].principal.minor(), 28597);
        assert_eq!(plan.rows[1].balance.minor(), 9942892);
        assert_eq!(plan.rows[2].interest.minor(), 29829);
        assert_eq!(plan.rows[2].principal.minor(), 28682);
        assert_eq!(plan.rows[2].balance.minor(), 9914210);
        // L'ultima rata chiude esattamente a zero.
        assert!(plan.rows.last().unwrap().balance.is_zero());
    }

    #[test]
    fn zero_rate_is_simple_division() {
        let plan = amortize(euros(120000), Decimal::ZERO, 12, date(2026, 1, 1)).unwrap();
        assert_eq!(plan.payment.minor(), 10000);
        assert!(plan.total_interest.is_zero());
        assert!(plan.rows.last().unwrap().balance.is_zero());
    }

    #[test]
    fn early_repayment_reduces_duration_or_payment() {
        let plan = amortize(
            euros(10000000),
            Decimal::from_str("0.036").unwrap(),
            240,
            date(2026, 1, 1),
        )
        .unwrap();
        let shorter = early_repayment(
            &plan,
            12,
            euros(1000000),
            EarlyRepayment::ReduceDuration,
            date(2026, 1, 1),
        )
        .unwrap();
        assert!(shorter.months < 228);
        assert!(shorter.payment.minor() <= plan.payment.minor());

        let cheaper = early_repayment(
            &plan,
            12,
            euros(1000000),
            EarlyRepayment::ReducePayment,
            date(2026, 1, 1),
        )
        .unwrap();
        assert!(cheaper.payment.minor() < plan.payment.minor());
        assert_eq!(cheaper.months, 228);
    }

    #[test]
    fn rate_reset_recomputes_from_residual() {
        let plan = amortize(
            euros(10000000),
            Decimal::from_str("0.036").unwrap(),
            240,
            date(2026, 1, 1),
        )
        .unwrap();
        let reset = rate_reset(
            &plan,
            60,
            Decimal::from_str("0.05").unwrap(),
            date(2026, 1, 1),
        )
        .unwrap();
        assert!(reset.payment.minor() > plan.payment.minor());
        assert!(reset.rows.last().unwrap().balance.is_zero());
    }

    #[test]
    fn golden_10_savings_and_fire() {
        assert_eq!(
            savings_rate(euros(300000), euros(240000)).unwrap(),
            Decimal::from_str("0.2").unwrap()
        );
        assert_eq!(
            fire_number(euros(3000000), Decimal::from_str("0.04").unwrap())
                .unwrap()
                .minor(),
            75000000
        );
        let rates = default_withdrawal_rates();
        let sensitivity = fire_sensitivity(euros(3000000), &rates).unwrap();
        assert_eq!(sensitivity.len(), 3);
        assert!(sensitivity[0].1.minor() > sensitivity[2].1.minor());
    }

    #[test]
    fn emergency_fund_covers_months() {
        assert_eq!(
            emergency_fund_months(euros(900000), euros(150000)).unwrap(),
            Decimal::from_str("6").unwrap()
        );
    }

    #[test]
    fn monte_carlo_is_reproducible_and_increasing() {
        let params = MonteCarloParams {
            initial: euros(1000000),
            monthly_contribution: euros(50000),
            years: 20,
            expected_return: 0.06,
            volatility: 0.15,
            inflation: 0.02,
            target: euros(30000000),
            scenarios: 2000,
            seed: 42,
        };
        let first = monte_carlo(&params).unwrap();
        let second = monte_carlo(&params).unwrap();
        assert_eq!(first.p50, second.p50);
        assert!(first.p10.minor() < first.p50.minor());
        assert!(first.p50.minor() < first.p90.minor());
        assert!((0.0..=1.0).contains(&first.success_probability));
        assert!(first.success_rate_ci95_low <= first.success_probability);
        assert!(first.success_probability <= first.success_rate_ci95_high);
        assert!(first.success_rate_standard_error >= 0.0);

        let mut other = params.clone();
        other.seed = 43;
        assert_ne!(monte_carlo(&other).unwrap().p50, first.p50);
    }
}
