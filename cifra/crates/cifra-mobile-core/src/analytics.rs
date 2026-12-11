//! Analisi e pianificazione per il telefono.
//!
//! Nessuna formula nuova: il mobile chiama gli stessi motori del desktop
//! (`cifra-plan` per FIRE, Monte Carlo e mutuo, `cifra-invest` per la scala
//! obbligazionaria) e restituisce numeri pronti da mostrare. Gli importi sono
//! in unità minori (centesimi), i tassi sono frazioni decimali (0,04 = 4 %).

use chrono::NaiveDate;
use cifra_invest::bonds::{analyze_bond_ladder, BondPosition};
use cifra_money::{Currency, Money};
use cifra_plan::{
    amortize, monte_carlo, monte_carlo_fire, FireMonteCarloParams, MonteCarloParams,
};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::MobileError;

/// Etichetta fissa: i risultati sono simulazioni, non previsioni.
pub const DISCLAIMER: &str = "Scenario simulato, non previsione.";

fn invalid(message: impl Into<String>) -> MobileError {
    MobileError::InvalidData(message.into())
}

fn money(minor: i64) -> Money {
    Money::from_minor(minor, Currency::EUR)
}

fn decimal(value: f64) -> Result<Decimal, MobileError> {
    if !value.is_finite() {
        return Err(invalid("numero non valido"));
    }
    Decimal::from_f64_retain(value).ok_or_else(|| invalid("numero non valido"))
}

fn date(text: &str) -> Result<NaiveDate, MobileError> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d")
        .map_err(|_| invalid("data non valida: usa AAAA-MM-GG"))
}

fn rate(value: f64) -> Result<f64, MobileError> {
    if !value.is_finite() {
        return Err(invalid("tasso non valido"));
    }
    Ok(value)
}

/* ---------- FIRE e Monte Carlo ---------- */

/// Parametri FIRE. Le percentuali sono frazioni: 0,26 = 26 %.
#[derive(Debug, Clone, Deserialize)]
pub struct FireInput {
    pub current_age: u32,
    pub independence_age: u32,
    pub final_age: u32,
    pub initial_minor: i64,
    pub annual_contribution_minor: i64,
    pub annual_expenses_minor: i64,
    pub pension_monthly_minor: i64,
    pub pension_age: u32,
    pub buffer_years: f64,
    pub equity_share: f64,
    pub cost_basis_share: f64,
    pub capital_gain_tax: f64,
    pub annual_wealth_tax: f64,
    pub withdrawal_fee: f64,
    pub pension_tax: f64,
    pub inflation: f64,
    pub expected_equity_return: f64,
    pub equity_volatility: f64,
    pub expected_bond_return: f64,
    pub bond_volatility: f64,
    pub withdrawal_rate: f64,
    pub scenarios: u32,
    pub seed: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FirePath {
    pub age: u32,
    pub median_minor: i64,
    pub p10_minor: i64,
    pub p90_minor: i64,
    pub survival: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FireResult {
    pub success_probability: f64,
    pub success_ci95_low: f64,
    pub success_ci95_high: f64,
    pub fire_number_minor: i64,
    pub fire_reached_probability: f64,
    pub p10_final_nominal_minor: i64,
    pub p50_final_nominal_minor: i64,
    pub p90_final_nominal_minor: i64,
    pub p10_final_minor: i64,
    pub p50_final_minor: i64,
    pub p90_final_minor: i64,
    pub p10_at_independence_minor: i64,
    pub p50_at_independence_minor: i64,
    pub p90_at_independence_minor: i64,
    pub fire_number_at_independence_minor: i64,
    pub sustainable_monthly_withdrawal_minor: i64,
    pub required_capital_at_independence_minor: i64,
    pub funding_gap_minor: i64,
    pub median_years_to_fire: Option<u32>,
    pub median_fire_age: Option<u32>,
    pub median_depletion_age: Option<u32>,
    pub years_to_independence: u32,
    pub paths: Vec<FirePath>,
    pub scenarios: u32,
    pub seed: u64,
    pub disclaimer: String,
}

pub fn fire(input: &FireInput) -> Result<FireResult, MobileError> {
    let params = FireMonteCarloParams {
        current_age: input.current_age,
        independence_age: input.independence_age,
        final_age: input.final_age,
        initial_capital: money(input.initial_minor),
        annual_contribution: money(input.annual_contribution_minor),
        annual_expenses: money(input.annual_expenses_minor),
        pension_monthly: money(input.pension_monthly_minor),
        pension_age: input.pension_age,
        buffer_years: input.buffer_years,
        equity_share: input.equity_share,
        cost_basis_share: input.cost_basis_share,
        capital_gain_tax: input.capital_gain_tax,
        annual_wealth_tax: input.annual_wealth_tax,
        withdrawal_fee: input.withdrawal_fee,
        pension_tax: input.pension_tax,
        inflation: input.inflation,
        expected_equity_return: input.expected_equity_return,
        equity_volatility: input.equity_volatility,
        expected_bond_return: input.expected_bond_return,
        bond_volatility: input.bond_volatility,
        withdrawal_rate: input.withdrawal_rate,
        scenarios: input.scenarios,
        seed: input.seed,
        yearly_adjustments: Vec::new(),
    };
    let result = monte_carlo_fire(&params).map_err(|error| invalid(error.to_string()))?;
    Ok(FireResult {
        success_probability: result.success_probability,
        success_ci95_low: result.success_rate_ci95_low,
        success_ci95_high: result.success_rate_ci95_high,
        fire_number_minor: result.fire_number.minor(),
        fire_reached_probability: result.fire_reached_probability,
        p10_final_nominal_minor: result.p10_final_nominal.minor(),
        p50_final_nominal_minor: result.p50_final_nominal.minor(),
        p90_final_nominal_minor: result.p90_final_nominal.minor(),
        p10_final_minor: result.p10_final.minor(),
        p50_final_minor: result.p50_final.minor(),
        p90_final_minor: result.p90_final.minor(),
        p10_at_independence_minor: result.p10_at_independence.minor(),
        p50_at_independence_minor: result.p50_at_independence.minor(),
        p90_at_independence_minor: result.p90_at_independence.minor(),
        fire_number_at_independence_minor: result.fire_number_nominal_at_independence.minor(),
        sustainable_monthly_withdrawal_minor: result.sustainable_monthly_withdrawal.minor(),
        required_capital_at_independence_minor: result.required_capital_at_independence.minor(),
        funding_gap_minor: result.funding_gap.minor(),
        median_years_to_fire: result.median_years_to_fire,
        median_fire_age: result.median_fire_age,
        median_depletion_age: result.median_depletion_age,
        years_to_independence: result.years_to_independence,
        paths: result
            .paths
            .into_iter()
            .map(|point| FirePath {
                age: point.age,
                median_minor: point.median.minor(),
                p10_minor: point.p10.minor(),
                p90_minor: point.p90.minor(),
                survival: point.survival,
            })
            .collect(),
        scenarios: result.scenarios,
        seed: result.seed,
        disclaimer: DISCLAIMER.to_string(),
    })
}

/// Monte Carlo semplice: quanto vale il capitale dopo `years` anni.
#[derive(Debug, Clone, Deserialize)]
pub struct MonteCarloInput {
    pub initial_minor: i64,
    pub monthly_contribution_minor: i64,
    pub years: u32,
    pub expected_return: f64,
    pub volatility: f64,
    pub inflation: f64,
    pub target_minor: i64,
    pub scenarios: u32,
    pub seed: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MonteCarloResult {
    pub p10_minor: i64,
    pub p50_minor: i64,
    pub p90_minor: i64,
    pub success_probability: f64,
    pub success_ci95_low: f64,
    pub success_ci95_high: f64,
    pub scenarios: u32,
    pub seed: u64,
    pub disclaimer: String,
}

pub fn montecarlo(input: &MonteCarloInput) -> Result<MonteCarloResult, MobileError> {
    let params = MonteCarloParams {
        initial: money(input.initial_minor),
        monthly_contribution: money(input.monthly_contribution_minor),
        years: input.years,
        expected_return: rate(input.expected_return)?,
        volatility: rate(input.volatility)?,
        inflation: rate(input.inflation)?,
        target: money(input.target_minor),
        scenarios: input.scenarios,
        seed: input.seed,
    };
    let result = monte_carlo(&params).map_err(|error| invalid(error.to_string()))?;
    Ok(MonteCarloResult {
        p10_minor: result.p10.minor(),
        p50_minor: result.p50.minor(),
        p90_minor: result.p90.minor(),
        success_probability: result.success_probability,
        success_ci95_low: result.success_rate_ci95_low,
        success_ci95_high: result.success_rate_ci95_high,
        scenarios: result.scenarios,
        seed: result.seed,
        disclaimer: DISCLAIMER.to_string(),
    })
}

/* ---------- scala obbligazionaria ---------- */

/// Un titolo inserito dall'utente. Prezzo per 100 di nominale.
#[derive(Debug, Clone, Deserialize)]
pub struct BondInput {
    pub name: String,
    pub isin: Option<String>,
    pub nominal_minor: i64,
    pub purchase_price_per_100: f64,
    /// Tasso cedolare annuo come frazione (0,035 = 3,5 %).
    pub coupon_rate: f64,
    /// Cedole per anno; 0 = zero-coupon.
    pub frequency: u32,
    /// Rendimento effettivo annuo come frazione (0,032 = 3,2 %).
    pub ytm: f64,
    pub maturity: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BondLadderInput {
    pub settlement: String,
    pub positions: Vec<BondInput>,
    pub shock_bp: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BondRow {
    pub name: String,
    pub isin: Option<String>,
    pub maturity: String,
    pub nominal_minor: i64,
    pub book_value_minor: i64,
    pub market_value_minor: i64,
    pub clean_market_value_minor: i64,
    pub accrued_interest_minor: i64,
    pub market_value_after_shock_minor: i64,
    pub pnl_minor: i64,
    pub pnl_percent: f64,
    pub macaulay_duration: f64,
    pub modified_duration: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BondRung {
    pub year: i32,
    pub positions: u32,
    pub nominal_minor: i64,
    pub market_value_minor: i64,
    pub nominal_share: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BondLadderResult {
    pub rows: Vec<BondRow>,
    pub nominal_total_minor: i64,
    pub book_total_minor: i64,
    pub market_total_minor: i64,
    pub monthly_coupon_minor: i64,
    pub forward_coupon_minor: i64,
    pub weighted_duration: f64,
    pub weighted_modified_duration: f64,
    pub dv01_minor: i64,
    pub rungs: Vec<BondRung>,
    pub missing_years: Vec<i32>,
    pub warnings: Vec<String>,
    pub shock_bp: u32,
    pub disclaimer: String,
}

pub fn bond_ladder(input: &BondLadderInput) -> Result<BondLadderResult, MobileError> {
    if input.positions.is_empty() {
        return Err(invalid("aggiungi almeno un titolo"));
    }
    if input.positions.len() > 60 {
        return Err(invalid("massimo 60 titoli per scala"));
    }
    let settlement = date(&input.settlement)?;
    let mut positions = Vec::with_capacity(input.positions.len());
    for item in &input.positions {
        if item.name.trim().is_empty() {
            return Err(invalid("ogni titolo deve avere un nome"));
        }
        let nominal = decimal(item.nominal_minor as f64 / 100.0)?;
        positions.push(BondPosition {
            name: item.name.trim().to_string(),
            isin: item.isin.clone().filter(|value| !value.trim().is_empty()),
            nominal,
            purchase_price_per_100: decimal(item.purchase_price_per_100)?,
            coupon_rate: decimal(item.coupon_rate)?,
            frequency: item.frequency,
            ytm: decimal(item.ytm)?,
            maturity: date(&item.maturity)?,
        });
    }
    let shock_bp = input.shock_bp.unwrap_or(100).min(10_000);
    let analysis = analyze_bond_ladder(&positions, settlement, Currency::EUR, shock_bp)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(BondLadderResult {
        rows: analysis
            .rows
            .into_iter()
            .map(|row| BondRow {
                name: row.name,
                isin: row.isin,
                maturity: row.maturity.format("%Y-%m-%d").to_string(),
                nominal_minor: row.nominal.minor(),
                book_value_minor: row.book_value.minor(),
                market_value_minor: row.market_value.minor(),
                clean_market_value_minor: row.clean_market_value.minor(),
                accrued_interest_minor: row.accrued_interest.minor(),
                market_value_after_shock_minor: row.market_value_after_shock.minor(),
                pnl_minor: row.pnl_vs_book.minor(),
                pnl_percent: row.pnl_vs_book_percent.to_f64().unwrap_or(0.0),
                macaulay_duration: row.macaulay_duration.to_f64().unwrap_or(0.0),
                modified_duration: row.modified_duration.to_f64().unwrap_or(0.0),
            })
            .collect(),
        nominal_total_minor: analysis.nominal_total.minor(),
        book_total_minor: analysis.book_value_total.minor(),
        market_total_minor: analysis.market_value_total.minor(),
        monthly_coupon_minor: analysis.monthly_coupon_income.minor(),
        forward_coupon_minor: analysis.forward_annual_coupon_income.minor(),
        weighted_duration: analysis.weighted_duration.to_f64().unwrap_or(0.0),
        weighted_modified_duration: analysis.weighted_modified_duration.to_f64().unwrap_or(0.0),
        dv01_minor: analysis.dv01.minor(),
        rungs: analysis
            .diagnostics
            .rungs
            .into_iter()
            .map(|rung| BondRung {
                year: rung.year,
                positions: rung.positions,
                nominal_minor: rung.nominal.minor(),
                market_value_minor: rung.market_value.minor(),
                nominal_share: rung.nominal_share.to_f64().unwrap_or(0.0),
            })
            .collect(),
        missing_years: analysis.diagnostics.missing_years,
        warnings: analysis.diagnostics.warnings,
        shock_bp,
        disclaimer: "Valori al lordo delle imposte.".to_string(),
    })
}

/* ---------- mutuo ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct MortgageInput {
    pub principal_minor: i64,
    pub annual_rate: f64,
    pub months: u32,
    pub start: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MortgageRow {
    pub index: u32,
    pub due_on: String,
    pub payment_minor: i64,
    pub interest_minor: i64,
    pub principal_minor: i64,
    pub balance_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MortgageResult {
    pub payment_minor: i64,
    pub total_interest_minor: i64,
    pub total_paid_minor: i64,
    pub months: u32,
    pub rows: Vec<MortgageRow>,
}

pub fn mortgage(input: &MortgageInput) -> Result<MortgageResult, MobileError> {
    let plan = amortize(
        money(input.principal_minor),
        decimal(input.annual_rate)?,
        input.months,
        date(&input.start)?,
    )
    .map_err(|error| invalid(error.to_string()))?;
    Ok(MortgageResult {
        payment_minor: plan.payment.minor(),
        total_interest_minor: plan.total_interest.minor(),
        total_paid_minor: plan.total_paid.minor(),
        months: plan.months,
        rows: plan
            .rows
            .into_iter()
            .map(|row| MortgageRow {
                index: row.index,
                due_on: row.due_on.format("%Y-%m-%d").to_string(),
                payment_minor: row.payment.minor(),
                interest_minor: row.interest.minor(),
                principal_minor: row.principal.minor(),
                balance_minor: row.balance.minor(),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fire_input() -> FireInput {
        FireInput {
            current_age: 40,
            independence_age: 55,
            final_age: 85,
            initial_minor: 10_000_000,
            annual_contribution_minor: 1_200_000,
            annual_expenses_minor: 3_000_000,
            pension_monthly_minor: 150_000,
            pension_age: 67,
            buffer_years: 2.0,
            equity_share: 0.6,
            cost_basis_share: 0.7,
            capital_gain_tax: 0.26,
            annual_wealth_tax: 0.002,
            withdrawal_fee: 0.002,
            pension_tax: 0.26,
            inflation: 0.02,
            expected_equity_return: 0.07,
            equity_volatility: 0.15,
            expected_bond_return: 0.03,
            bond_volatility: 0.05,
            withdrawal_rate: 0.04,
            scenarios: 500,
            seed: 42,
        }
    }

    #[test]
    fn fire_e_riproducibile() {
        let first = fire(&fire_input()).unwrap();
        let second = fire(&fire_input()).unwrap();
        assert_eq!(first.p50_final_minor, second.p50_final_minor);
        assert_eq!(first.seed, 42);
        assert_eq!(first.fire_number_minor, 75_000_000);
        assert!((0.0..=1.0).contains(&first.success_probability));
        assert!(!first.paths.is_empty());
        assert!(first.paths.iter().all(|point| point.p10_minor <= point.p90_minor));
    }

    #[test]
    fn montecarlo_cresce_con_il_rendimento() {
        let mut low = MonteCarloInput {
            initial_minor: 1_000_000,
            monthly_contribution_minor: 50_000,
            years: 20,
            expected_return: 0.03,
            volatility: 0.1,
            inflation: 0.02,
            target_minor: 3_000_000,
            scenarios: 300,
            seed: 7,
        };
        let base = montecarlo(&low).unwrap();
        low.expected_return = 0.08;
        let high = montecarlo(&low).unwrap();
        assert!(high.p50_minor > base.p50_minor);
    }

    #[test]
    fn scala_obbligazionaria_conta_gli_scalini() {
        let input = BondLadderInput {
            settlement: "2026-01-01".to_string(),
            shock_bp: Some(100),
            positions: vec![
                BondInput {
                    name: "BTP 2028".to_string(),
                    isin: None,
                    nominal_minor: 1_000_000,
                    purchase_price_per_100: 98.0,
                    coupon_rate: 0.03,
                    frequency: 2,
                    ytm: 0.032,
                    maturity: "2028-01-01".to_string(),
                },
                BondInput {
                    name: "BTP 2030".to_string(),
                    isin: None,
                    nominal_minor: 1_000_000,
                    purchase_price_per_100: 97.0,
                    coupon_rate: 0.035,
                    frequency: 2,
                    ytm: 0.034,
                    maturity: "2030-01-01".to_string(),
                },
            ],
        };
        let result = bond_ladder(&input).unwrap();
        assert_eq!(result.rows.len(), 2);
        assert_eq!(result.nominal_total_minor, 2_000_000);
        assert!(result.market_total_minor > 0);
        assert_eq!(result.rungs.len(), 2);
        assert!(result.rows[0].maturity < result.rows[1].maturity);
    }

    #[test]
    fn mutuo_ha_la_rata_del_desktop() {
        let result = mortgage(&MortgageInput {
            principal_minor: 10_000_000,
            annual_rate: 0.036,
            months: 240,
            start: "2026-01-01".to_string(),
        })
        .unwrap();
        assert_eq!(result.payment_minor, 58_511);
        assert_eq!(result.months, 240);
        assert_eq!(result.rows.last().unwrap().balance_minor, 0);
    }
}
