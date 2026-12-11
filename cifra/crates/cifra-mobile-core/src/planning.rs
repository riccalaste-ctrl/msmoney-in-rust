//! Pianificazione e investimenti sul telefono.
//!
//! Come `analytics.rs`, questo modulo non contiene formule: chiama i motori di
//! `cifra-plan` e `cifra-invest` con i dati inseriti dall'utente e converte i
//! risultati in DTO per il webview. Importi in unità minori, tassi in frazioni.

use chrono::NaiveDate;
use cifra_domain::{
    AssetValuation, CostMethod, LifeEvent, LifeEventEffect, LifeEventKind, LifeEventRecurrence,
    ValuationKind,
};
use cifra_invest::lots::{dispose, dispose_specific, LotPosition};
use cifra_invest::tax::{compensate, CapitalLoss};
use cifra_money::{Currency, Money};
use cifra_plan::{
    analyze_pension, growth_report, plan_decumulation, preset_scenarios, project_lifeline,
    project_scenario, Bucket, BucketAmounts, DecumulationParams, GrowthParams, LifeLineParams,
    LifeLineYear, PublicPensionEstimate, RetirementHolding, ScenarioParams, DECUMULATION_RULE,
    LIFELINE_RULE, PENSION_RULE, SCENARIO_RULE,
};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::MobileError;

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

fn pct(value: Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

/* ---------- crescita del capitale ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct GrowthInput {
    pub initial_minor: i64,
    pub monthly_minor: i64,
    pub annual_rate_pct: f64,
    pub inflation_pct: f64,
    pub years: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct GrowthRow {
    pub year: u32,
    pub deposited_minor: i64,
    pub balance_minor: i64,
    pub real_balance_minor: i64,
    pub interest_minor: i64,
    pub real_interest_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GrowthResult {
    pub rows: Vec<GrowthRow>,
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

pub fn growth(input: &GrowthInput) -> Result<GrowthResult, MobileError> {
    let report = growth_report(&GrowthParams {
        initial_minor: input.initial_minor,
        monthly_minor: input.monthly_minor,
        annual_rate_pct: input.annual_rate_pct,
        inflation_pct: input.inflation_pct,
        years: input.years,
    });
    Ok(GrowthResult {
        rows: report
            .rows
            .into_iter()
            .map(|row| GrowthRow {
                year: row.year,
                deposited_minor: row.deposited_minor,
                balance_minor: row.balance_minor,
                real_balance_minor: row.real_balance_minor,
                interest_minor: row.interest_minor,
                real_interest_minor: row.real_interest_minor,
            })
            .collect(),
        final_minor: report.final_minor,
        final_real_minor: report.final_real_minor,
        deposited_minor: report.deposited_minor,
        interest_minor: report.interest_minor,
        interest_real_minor: report.interest_real_minor,
        multiplier_nominal: report.multiplier_nominal,
        multiplier_real: report.multiplier_real,
        effective_annual_pct: report.effective_annual_pct,
        doubling_years: report.doubling_years,
        doubling_years_real: report.doubling_years_real,
        purchasing_power_loss_pct: report.purchasing_power_loss_pct,
        rule: report.rule,
        missing: report.missing,
    })
}

/* ---------- previdenza e TFR ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct PensionValuationInput {
    /// `tfr` oppure `pension`.
    pub kind: String,
    pub label: String,
    pub valued_on: String,
    pub value_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PensionInput {
    pub as_of: String,
    pub valuations: Vec<PensionValuationInput>,
    pub public_pension_minor: i64,
    pub public_pension_age: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PensionPoint {
    pub valued_on: String,
    pub value_minor: i64,
    pub change_minor: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PensionHolding {
    pub label: String,
    pub section: String,
    pub initial_on: String,
    pub initial_minor: i64,
    pub current_on: String,
    pub current_minor: i64,
    pub growth_minor: i64,
    pub growth_percent: Option<f64>,
    pub points: Vec<PensionPoint>,
    pub days: i64,
    pub years: Option<f64>,
    pub average_linear_rate_per_year_minor: Option<i64>,
    pub single_valuation: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PensionTotalsDto {
    pub initial_minor: i64,
    pub current_minor: i64,
    pub growth_minor: i64,
    pub growth_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PensionResult {
    pub tfr: Vec<PensionHolding>,
    pub pension_funds: Vec<PensionHolding>,
    pub totals: PensionTotalsDto,
    pub public_pension_monthly_minor: Option<i64>,
    pub public_pension_age: Option<u32>,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

fn holding(value: RetirementHolding) -> PensionHolding {
    PensionHolding {
        label: value.label,
        section: value.section.key().to_string(),
        initial_on: value.initial_on.format("%Y-%m-%d").to_string(),
        initial_minor: value.initial_value.minor(),
        current_on: value.current_on.format("%Y-%m-%d").to_string(),
        current_minor: value.current_value.minor(),
        growth_minor: value.growth.minor(),
        growth_percent: value.growth_percent.map(pct),
        points: value
            .points
            .into_iter()
            .map(|point| PensionPoint {
                valued_on: point.valued_on.format("%Y-%m-%d").to_string(),
                value_minor: point.value.minor(),
                change_minor: point.change.map(|change| change.minor()),
            })
            .collect(),
        days: value.days,
        years: value.years.map(pct),
        average_linear_rate_per_year_minor: value
            .average_linear_rate_per_year
            .map(|rate| rate.minor()),
        single_valuation: value.single_valuation,
    }
}

pub fn pension(input: &PensionInput) -> Result<PensionResult, MobileError> {
    let as_of = date(&input.as_of)?;
    let mut valuations = Vec::with_capacity(input.valuations.len());
    for item in &input.valuations {
        if item.label.trim().is_empty() {
            return Err(invalid("ogni valutazione deve avere un nome"));
        }
        let kind = match item.kind.as_str() {
            "tfr" => ValuationKind::Tfr,
            "pension" => ValuationKind::Pension,
            _ => return Err(invalid("tipo di valutazione non valido: usa tfr o pension")),
        };
        valuations.push(AssetValuation::new(
            kind,
            item.label.trim(),
            date(&item.valued_on)?,
            money(item.value_minor),
        ));
    }
    let public_pension = if input.public_pension_minor > 0 {
        Some(PublicPensionEstimate {
            monthly: money(input.public_pension_minor),
            from_age: input.public_pension_age,
        })
    } else {
        None
    };
    let report = analyze_pension(&valuations, as_of, Currency::EUR, public_pension)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(PensionResult {
        tfr: report.tfr.into_iter().map(holding).collect(),
        pension_funds: report.pension_funds.into_iter().map(holding).collect(),
        totals: PensionTotalsDto {
            initial_minor: report.totals.initial.minor(),
            current_minor: report.totals.current.minor(),
            growth_minor: report.totals.growth.minor(),
            growth_percent: report.totals.growth_percent.map(pct),
        },
        public_pension_monthly_minor: report.public_pension.as_ref().map(|item| item.monthly.minor()),
        public_pension_age: report.public_pension.as_ref().map(|item| item.from_age),
        rule: PENSION_RULE.to_string(),
        missing: report.missing,
        empty: report.empty,
    })
}

/* ---------- linea della vita ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct LifeEventInput {
    pub name: String,
    /// `income`, `spending` oppure `capital`.
    pub effect: String,
    /// `once` oppure `recurring`.
    pub recurrence: String,
    pub amount_minor: i64,
    pub starts_on: String,
    pub ends_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LifeLineInput {
    pub as_of: String,
    pub initial_minor: i64,
    pub income_minor: i64,
    pub spending_minor: i64,
    pub net_return: f64,
    pub inflation: f64,
    pub horizon_years: u32,
    pub events: Vec<LifeEventInput>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeYear {
    pub year: u32,
    pub calendar_year: i32,
    pub start_minor: i64,
    pub income_minor: i64,
    pub spending_minor: i64,
    pub total_return_minor: i64,
    pub capital_events_minor: i64,
    pub end_minor: i64,
    pub shortfall_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeLineResult {
    pub years: Vec<LifeYear>,
    pub income_total_minor: i64,
    pub spending_total_minor: i64,
    pub return_total_minor: i64,
    pub capital_events_total_minor: i64,
    pub shortfall_total_minor: i64,
    pub final_capital_minor: i64,
    pub baseline_final_minor: i64,
    pub impact_minor: i64,
    pub first_below_baseline_year: Option<u32>,
    pub depletion_year: Option<u32>,
    pub excluded_count: u32,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

fn life_event(item: &LifeEventInput) -> Result<LifeEvent, MobileError> {
    let effect = match item.effect.as_str() {
        "income" => LifeEventEffect::Income,
        "spending" => LifeEventEffect::Spending,
        "capital" => LifeEventEffect::Capital,
        _ => return Err(invalid("effetto non valido: usa income, spending o capital")),
    };
    let recurrence = match item.recurrence.as_str() {
        "once" => LifeEventRecurrence::Once,
        "recurring" => LifeEventRecurrence::Recurring,
        _ => return Err(invalid("ricorrenza non valida: usa once o recurring")),
    };
    let mut event = LifeEvent::new(
        item.name.trim(),
        LifeEventKind::Other,
        effect,
        recurrence,
        money(item.amount_minor),
        date(&item.starts_on)?,
    );
    event.ends_on = match &item.ends_on {
        Some(text) if !text.trim().is_empty() => Some(date(text)?),
        _ => None,
    };
    Ok(event)
}

fn lifeline_params(input: &LifeLineInput) -> Result<LifeLineParams, MobileError> {
    Ok(LifeLineParams {
        as_of: date(&input.as_of)?,
        initial_capital: money(input.initial_minor),
        base_income: money(input.income_minor),
        base_spending: money(input.spending_minor),
        net_return: decimal(input.net_return)?,
        inflation: decimal(input.inflation)?,
        horizon_years: input.horizon_years,
        events: input
            .events
            .iter()
            .map(life_event)
            .collect::<Result<Vec<_>, _>>()?,
        base: Currency::EUR,
    })
}

fn life_years(years: &[LifeLineYear]) -> Vec<LifeYear> {
    years
        .iter()
        .map(|year| LifeYear {
            year: year.year,
            calendar_year: year.calendar_year,
            start_minor: year.start.minor(),
            income_minor: year.income.minor(),
            spending_minor: year.spending.minor(),
            total_return_minor: year.total_return.minor(),
            capital_events_minor: year.capital_events.minor(),
            end_minor: year.end.minor(),
            shortfall_minor: year.shortfall.minor(),
        })
        .collect()
}

pub fn lifeline(input: &LifeLineInput) -> Result<LifeLineResult, MobileError> {
    let report = project_lifeline(&lifeline_params(input)?)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(LifeLineResult {
        years: life_years(&report.years),
        income_total_minor: report.totals.income_total.minor(),
        spending_total_minor: report.totals.spending_total.minor(),
        return_total_minor: report.totals.return_total.minor(),
        capital_events_total_minor: report.totals.capital_events_total.minor(),
        shortfall_total_minor: report.totals.shortfall_total.minor(),
        final_capital_minor: report.totals.final_capital.minor(),
        baseline_final_minor: report.totals.baseline_final.minor(),
        impact_minor: report.totals.impact.minor(),
        first_below_baseline_year: report.totals.first_below_baseline_year,
        depletion_year: report.totals.depletion_year,
        excluded_count: report.excluded.len() as u32,
        rule: LIFELINE_RULE.to_string(),
        missing: report.missing,
        empty: report.empty,
    })
}

/* ---------- scenari ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct ScenarioInput {
    pub base: LifeLineInput,
    /// Indice del modello predefinito: 0 perdita del lavoro, 1 crollo dei
    /// mercati, 2 inflazione alta.
    pub preset: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScenarioYear {
    pub year: u32,
    pub start_minor: i64,
    pub end_minor: i64,
    pub plan_end_minor: i64,
    pub shortfall_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShockImpact {
    pub label: String,
    pub impact_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScenarioResult {
    pub preset_name: String,
    pub years: Vec<ScenarioYear>,
    pub final_capital_minor: i64,
    pub plan_final_minor: i64,
    pub impact_minor: i64,
    pub final_real_minor: i64,
    pub plan_final_real_minor: i64,
    pub shortfall_total_minor: i64,
    pub first_below_plan_year: Option<u32>,
    pub depletion_year: Option<u32>,
    pub decomposition: Vec<ShockImpact>,
    pub interaction_minor: i64,
    pub excluded_count: u32,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn scenario(input: &ScenarioInput) -> Result<ScenarioResult, MobileError> {
    let presets = preset_scenarios(Currency::EUR);
    let preset = presets
        .get(input.preset as usize)
        .cloned()
        .ok_or_else(|| invalid("modello di scenario non valido"))?;
    let preset_name = preset.name.clone();
    let report = project_scenario(&ScenarioParams {
        base: lifeline_params(&input.base)?,
        scenario: preset,
    })
    .map_err(|error| invalid(error.to_string()))?;
    Ok(ScenarioResult {
        preset_name,
        years: report
            .years
            .into_iter()
            .map(|year| ScenarioYear {
                year: year.year,
                start_minor: year.start.minor(),
                end_minor: year.end.minor(),
                plan_end_minor: year.plan_end.minor(),
                shortfall_minor: year.shortfall.minor(),
            })
            .collect(),
        final_capital_minor: report.totals.final_capital.minor(),
        plan_final_minor: report.totals.plan_final.minor(),
        impact_minor: report.totals.impact.minor(),
        final_real_minor: report.totals.final_real.minor(),
        plan_final_real_minor: report.totals.plan_final_real.minor(),
        shortfall_total_minor: report.totals.shortfall_total.minor(),
        first_below_plan_year: report.totals.first_below_plan_year,
        depletion_year: report.totals.depletion_year,
        decomposition: report
            .decomposition
            .into_iter()
            .map(|item| ShockImpact {
                label: item.label,
                impact_minor: item.impact.minor(),
            })
            .collect(),
        interaction_minor: report.interaction.minor(),
        excluded_count: report.excluded.len() as u32,
        rule: SCENARIO_RULE.to_string(),
        missing: report.missing,
    })
}

/* ---------- decumulo ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct DecumulationInput {
    pub liquid_minor: i64,
    pub invested_minor: i64,
    pub pension_minor: i64,
    pub annual_expenses_minor: i64,
    pub pension_monthly_minor: i64,
    pub pension_start_year: Option<u32>,
    pub net_return: f64,
    pub inflation: f64,
    pub horizon_years: u32,
    pub guard_high: f64,
    pub guard_low: f64,
    pub cut: f64,
    pub boost: f64,
    pub annuity_rate: Option<f64>,
    pub current_age: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DecumulationYear {
    pub year: u32,
    pub age: Option<u32>,
    pub start_minor: i64,
    pub target_spending_minor: i64,
    pub withdrawal_rate: Option<f64>,
    pub guardrail: String,
    pub effective_spending_minor: i64,
    pub pension_minor: i64,
    pub need_minor: i64,
    pub total_return_minor: i64,
    pub withdrawal_minor: i64,
    pub end_minor: i64,
    pub shortfall_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DecumulationResult {
    pub years: Vec<DecumulationYear>,
    pub effective_spending_total_minor: i64,
    pub pension_total_minor: i64,
    pub withdrawal_total_minor: i64,
    pub return_total_minor: i64,
    pub final_capital_minor: i64,
    pub average_withdrawal_minor: i64,
    pub average_effective_spending_minor: i64,
    pub depletion_year: Option<u32>,
    pub guard_high_years: u32,
    pub guard_low_years: u32,
    pub annuity_annual_minor: Option<i64>,
    pub annuity_average_withdrawal_minor: Option<i64>,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

pub fn decumulation(input: &DecumulationInput) -> Result<DecumulationResult, MobileError> {
    let report = plan_decumulation(&DecumulationParams {
        buckets: BucketAmounts {
            liquid: money(input.liquid_minor),
            invested: money(input.invested_minor),
            pension: money(input.pension_minor),
        },
        annual_expenses: money(input.annual_expenses_minor),
        pension_monthly: money(input.pension_monthly_minor),
        pension_start_year: input.pension_start_year,
        net_return: decimal(input.net_return)?,
        inflation: decimal(input.inflation)?,
        horizon_years: input.horizon_years,
        guard_high: decimal(input.guard_high)?,
        guard_low: decimal(input.guard_low)?,
        cut: decimal(input.cut)?,
        boost: decimal(input.boost)?,
        order: [Bucket::Liquid, Bucket::Invested, Bucket::Pension],
        annuity_rate: match input.annuity_rate {
            Some(value) => Some(decimal(value)?),
            None => None,
        },
        current_age: input.current_age,
        base: Currency::EUR,
    })
    .map_err(|error| invalid(error.to_string()))?;
    Ok(DecumulationResult {
        years: report
            .years
            .into_iter()
            .map(|year| DecumulationYear {
                year: year.year,
                age: year.age,
                start_minor: year.start.minor(),
                target_spending_minor: year.target_spending.minor(),
                withdrawal_rate: year.withdrawal_rate.map(pct),
                guardrail: year.guardrail.key().to_string(),
                effective_spending_minor: year.effective_spending.minor(),
                pension_minor: year.pension.minor(),
                need_minor: year.need.minor(),
                total_return_minor: year.total_return.minor(),
                withdrawal_minor: year.withdrawal.minor(),
                end_minor: year.end.minor(),
                shortfall_minor: year.shortfall.minor(),
            })
            .collect(),
        effective_spending_total_minor: report.totals.effective_spending_total.minor(),
        pension_total_minor: report.totals.pension_total.minor(),
        withdrawal_total_minor: report.totals.withdrawal_total.minor(),
        return_total_minor: report.totals.return_total.minor(),
        final_capital_minor: report.totals.final_capital.minor(),
        average_withdrawal_minor: report.totals.average_withdrawal.minor(),
        average_effective_spending_minor: report.totals.average_effective_spending.minor(),
        depletion_year: report.totals.depletion_year,
        guard_high_years: report.totals.guard_high_years,
        guard_low_years: report.totals.guard_low_years,
        annuity_annual_minor: report.annuity.as_ref().map(|item| item.annual_annuity.minor()),
        annuity_average_withdrawal_minor: report
            .annuity
            .as_ref()
            .map(|item| item.average_withdrawal.minor()),
        rule: DECUMULATION_RULE.to_string(),
        missing: report.missing,
        empty: report.empty,
    })
}

/* ---------- lotti e vendita ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct LotInput {
    pub id: String,
    pub acquired_on: String,
    pub qty: f64,
    pub unit_cost: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DisposalInput {
    pub lots: Vec<LotInput>,
    /// `fifo`, `lifo`, `average` oppure `specific`.
    pub method: String,
    pub specific_lot: Option<String>,
    pub sale_qty: f64,
    pub proceeds_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LotSliceDto {
    pub lot_id: String,
    pub qty: f64,
    pub unit_cost: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DisposalResult {
    pub method: String,
    pub qty: f64,
    pub cost_minor: i64,
    pub proceeds_minor: i64,
    pub gain_minor: i64,
    pub gain_percent: f64,
    pub slices: Vec<LotSliceDto>,
    pub remaining_qty: f64,
    pub disclaimer: String,
}

fn cost_method(text: &str) -> Option<CostMethod> {
    match text {
        "fifo" => Some(CostMethod::Fifo),
        "lifo" => Some(CostMethod::Lifo),
        "average" => Some(CostMethod::Average),
        "specific" => Some(CostMethod::Specific),
        _ => None,
    }
}

pub fn disposal(input: &DisposalInput) -> Result<DisposalResult, MobileError> {
    if input.lots.is_empty() {
        return Err(invalid("aggiungi almeno un lotto"));
    }
    let method = cost_method(&input.method)
        .ok_or_else(|| invalid("metodo non valido: usa fifo, lifo, average o specific"))?;
    let mut lots = Vec::with_capacity(input.lots.len());
    for lot in &input.lots {
        if lot.id.trim().is_empty() {
            return Err(invalid("ogni lotto deve avere un nome"));
        }
        lots.push(LotPosition::new(
            lot.id.trim(),
            date(&lot.acquired_on)?,
            decimal(lot.qty)?,
            decimal(lot.unit_cost)?,
        ));
    }
    let qty = decimal(input.sale_qty)?;
    let proceeds = money(input.proceeds_minor);
    let outcome = if method == CostMethod::Specific {
        let id = input
            .specific_lot
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| invalid("indica il lotto da vendere"))?;
        dispose_specific(&lots, id, qty, proceeds)
    } else {
        dispose(&lots, qty, proceeds, method)
    }
    .map_err(|error| invalid(error.to_string()))?;
    let gain_percent = if outcome.cost.minor() > 0 {
        outcome.gain.minor() as f64 / outcome.cost.minor() as f64
    } else {
        0.0
    };
    let method_label = match outcome.method {
        CostMethod::Fifo => "FIFO",
        CostMethod::Lifo => "LIFO",
        CostMethod::Average => "Costo medio",
        CostMethod::Specific => "Lotto specifico",
    };
    Ok(DisposalResult {
        method: method_label.to_string(),
        qty: outcome.qty.to_f64().unwrap_or(0.0),
        cost_minor: outcome.cost.minor(),
        proceeds_minor: outcome.proceeds.minor(),
        gain_minor: outcome.gain.minor(),
        gain_percent,
        slices: outcome
            .slices
            .into_iter()
            .map(|slice| LotSliceDto {
                lot_id: slice.lot_id,
                qty: slice.qty.to_f64().unwrap_or(0.0),
                unit_cost: slice.unit_cost.to_f64().unwrap_or(0.0),
            })
            .collect(),
        remaining_qty: remaining(&lots, outcome.qty),
        disclaimer: "Plusvalenza al lordo delle imposte; nessun ordine viene inviato.".to_string(),
    })
}

fn remaining(lots: &[LotPosition], qty: Decimal) -> f64 {
    let total: Decimal = lots.iter().map(|lot| lot.qty).sum();
    (total - qty).to_f64().unwrap_or(0.0)
}

/* ---------- tasse sulle plusvalenze ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct LossInput {
    pub year: i32,
    pub amount_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaxInput {
    pub gain_minor: i64,
    pub losses: Vec<LossInput>,
    pub tax_year: i32,
    pub carry_years: u32,
    pub rate: f64,
    pub sold_value_minor: i64,
    pub cost_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LossDto {
    pub year: i32,
    pub amount_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaxResult {
    pub gross_gain_minor: i64,
    pub compensable_loss_minor: i64,
    pub taxable_gain_minor: i64,
    pub tax_minor: i64,
    pub net_gain_minor: i64,
    pub effective_rate: f64,
    pub remaining_losses: Vec<LossDto>,
    pub expiring: Vec<LossDto>,
    pub disclaimer: String,
}

pub fn taxes(input: &TaxInput) -> Result<TaxResult, MobileError> {
    // La vendita è coerente solo se il ricavo non è inferiore al costo:
    // altrimenti la rettifica va fatta sui dati, non nascosta nel calcolo.
    if input.cost_minor < 0 {
        return Err(invalid("il costo non può essere negativo"));
    }
    if input.sold_value_minor > 0 && input.gain_minor != input.sold_value_minor - input.cost_minor {
        return Err(invalid("plusvalenza incoerente con ricavo e costo"));
    }
    let losses: Vec<CapitalLoss> = input
        .losses
        .iter()
        .map(|loss| CapitalLoss {
            year: loss.year,
            amount: money(loss.amount_minor),
        })
        .collect();
    let result = compensate(
        money(input.gain_minor),
        &losses,
        input.tax_year,
        input.carry_years,
        decimal(input.rate)?,
    )
    .map_err(|error| invalid(error.to_string()))?;
    let effective_rate = if result.gross_gain.minor() > 0 {
        result.tax.minor() as f64 / result.gross_gain.minor() as f64
    } else {
        0.0
    };
    Ok(TaxResult {
        gross_gain_minor: result.gross_gain.minor(),
        compensable_loss_minor: result.compensable_loss.minor(),
        taxable_gain_minor: result.taxable_gain.minor(),
        tax_minor: result.tax.minor(),
        net_gain_minor: result.gross_gain.minor() - result.tax.minor(),
        effective_rate,
        remaining_losses: result
            .remaining_losses
            .into_iter()
            .map(|loss| LossDto {
                year: loss.year,
                amount_minor: loss.amount.minor(),
            })
            .collect(),
        expiring: result
            .expiring
            .into_iter()
            .map(|loss| LossDto {
                year: loss.year,
                amount_minor: loss.amount.minor(),
            })
            .collect(),
        disclaimer: "Stima di supporto con l'aliquota inserita, non una dichiarazione.".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_life() -> LifeLineInput {
        LifeLineInput {
            as_of: "2026-01-01".to_string(),
            initial_minor: 20_000_000,
            income_minor: 4_800_000,
            spending_minor: 3_600_000,
            net_return: 0.04,
            inflation: 0.02,
            horizon_years: 10,
            events: vec![LifeEventInput {
                name: "Pensionamento".to_string(),
                effect: "income".to_string(),
                recurrence: "recurring".to_string(),
                amount_minor: -3_000_000,
                starts_on: "2031-01-01".to_string(),
                ends_on: None,
            }],
        }
    }

    #[test]
    fn crescita_calcola_interesse_composto() {
        let result = growth(&GrowthInput {
            initial_minor: 1_000_000,
            monthly_minor: 10_000,
            annual_rate_pct: 6.0,
            inflation_pct: 2.0,
            years: 10,
        })
        .unwrap();
        assert_eq!(result.rows.len(), 10);
        assert!(result.final_minor > result.deposited_minor);
        assert!(result.final_real_minor < result.final_minor);
        assert!(result.effective_annual_pct > 6.0);
    }

    #[test]
    fn previdenza_unisce_le_valutazioni() {
        let result = pension(&PensionInput {
            as_of: "2026-12-31".to_string(),
            valuations: vec![
                PensionValuationInput {
                    kind: "tfr".to_string(),
                    label: "TFR".to_string(),
                    valued_on: "2025-01-01".to_string(),
                    value_minor: 1_000_000,
                },
                PensionValuationInput {
                    kind: "tfr".to_string(),
                    label: "TFR".to_string(),
                    valued_on: "2026-01-01".to_string(),
                    value_minor: 1_200_000,
                },
            ],
            public_pension_minor: 150_000,
            public_pension_age: 67,
        })
        .unwrap();
        assert_eq!(result.tfr.len(), 1);
        assert_eq!(result.tfr[0].growth_minor, 200_000);
        assert_eq!(result.totals.current_minor, 1_200_000);
        assert_eq!(result.public_pension_age, Some(67));
        assert!(!result.empty);
    }

    #[test]
    fn linea_della_vita_applica_gli_eventi() {
        let result = lifeline(&base_life()).unwrap();
        assert_eq!(result.years.len(), 10);
        assert!(result.impact_minor < 0);
        assert_eq!(result.excluded_count, 0);
        assert!(result.final_capital_minor < result.baseline_final_minor);
    }

    #[test]
    fn scenario_predefinito_riduce_il_capitale() {
        let result = scenario(&ScenarioInput {
            base: base_life(),
            preset: 1,
        })
        .unwrap();
        assert_eq!(result.preset_name, "Crollo dei mercati");
        assert!(!result.decomposition.is_empty());
        assert!(result.final_capital_minor < result.plan_final_minor);
    }

    #[test]
    fn decumulo_rispetta_orizzonte_e_spesa() {
        let result = decumulation(&DecumulationInput {
            liquid_minor: 5_000_000,
            invested_minor: 30_000_000,
            pension_minor: 0,
            annual_expenses_minor: 3_000_000,
            pension_monthly_minor: 0,
            pension_start_year: None,
            net_return: 0.04,
            inflation: 0.02,
            horizon_years: 30,
            guard_high: 0.06,
            guard_low: 0.03,
            cut: 0.1,
            boost: 0.1,
            annuity_rate: None,
            current_age: Some(60),
        })
        .unwrap();
        assert_eq!(result.years.len(), 30);
        assert!(result.average_withdrawal_minor > 0);
        assert!(result.final_capital_minor >= 0);
    }

    #[test]
    fn vendita_fifo_usa_il_primo_lotto() {
        let result = disposal(&DisposalInput {
            lots: vec![
                LotInput {
                    id: "A".to_string(),
                    acquired_on: "2024-01-01".to_string(),
                    qty: 10.0,
                    unit_cost: 10.0,
                },
                LotInput {
                    id: "B".to_string(),
                    acquired_on: "2025-01-01".to_string(),
                    qty: 10.0,
                    unit_cost: 20.0,
                },
            ],
            method: "fifo".to_string(),
            specific_lot: None,
            sale_qty: 15.0,
            proceeds_minor: 30_000,
        })
        .unwrap();
        assert_eq!(result.cost_minor, 20_000);
        assert_eq!(result.gain_minor, 10_000);
        assert_eq!(result.slices.len(), 2);
        assert_eq!(result.remaining_qty, 5.0);
    }

    #[test]
    fn tasse_compensano_le_minusvalenze() {
        let result = taxes(&TaxInput {
            gain_minor: 10_000,
            losses: vec![LossInput {
                year: 2025,
                amount_minor: 4_000,
            }],
            tax_year: 2026,
            carry_years: 4,
            rate: 0.26,
            sold_value_minor: 30_000,
            cost_minor: 20_000,
        })
        .unwrap();
        assert_eq!(result.compensable_loss_minor, 4_000);
        assert_eq!(result.taxable_gain_minor, 6_000);
        assert_eq!(result.tax_minor, 1_560);
        assert!(result.remaining_losses.is_empty());
    }
}
