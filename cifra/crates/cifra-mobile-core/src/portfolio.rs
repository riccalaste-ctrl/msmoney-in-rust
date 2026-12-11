//! Analisi patrimoniali, debiti, protezione e mercati sul telefono.
//!
//! Ogni funzione chiama il motore del desktop con i dati inseriti dall'utente.
//! Nessuna formula è riscritta qui. Importi in unità minori, tassi in frazioni.

use chrono::NaiveDate;
use cifra_domain::{
    AssetValuation, InsuranceKind, InsurancePolicy, ValuationKind,
};
use cifra_invest::analysis::{
    allocation, effective_n, hhi, max_drawdown, rebalance, sharpe, volatility,
};
use cifra_invest::returns::{real_return, xirr, CashFlow};
use cifra_money::{Currency, Money};
use cifra_plan::{
    amortize, analyze_credits, analyze_mifid, analyze_properties, analyze_vehicles, backtest_report,
    coverage_report, currency_report, debt_position, dti_report, early_repayment_outcome,
    payoff_report, rate_reset_outcome, rentbuy_report, salary_report, CurrencyInput,
    CurrencyPositionInput, DebtInput, DtiParams, EarlyRepayment, MifidInstrument, MifidKnowledge,
    MifidObjective, MifidProfileInput, PayoffParams, PropertyHoldingInput, PropertyPortfolioInput,
    RentBuyParams, RiskNeed, SalaryParams,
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

fn dec(value: f64) -> Result<Decimal, MobileError> {
    if !value.is_finite() {
        return Err(invalid("numero non valido"));
    }
    Decimal::from_f64_retain(value).ok_or_else(|| invalid("numero non valido"))
}

fn date(text: &str) -> Result<NaiveDate, MobileError> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d")
        .map_err(|_| invalid("data non valida: usa AAAA-MM-GG"))
}

fn f(value: Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

/* ---------- immobili ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct PropertyInput {
    pub label: String,
    pub current_minor: i64,
    pub purchase_minor: i64,
    pub purchase_on: String,
    pub annual_rent_minor: i64,
    pub annual_expenses_minor: i64,
    pub mortgage_minor: i64,
    pub net_worth_minor: i64,
    pub liquid_minor: i64,
    pub years: u32,
    pub revaluation: f64,
    pub inflation: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PropertyResult {
    pub label: String,
    pub current_minor: Option<i64>,
    pub projected_minor: Option<i64>,
    pub real_projected_minor: Option<i64>,
    pub equity_minor: Option<i64>,
    pub noi_minor: Option<i64>,
    pub gross_yield: Option<f64>,
    pub net_yield: Option<f64>,
    pub ltv: Option<f64>,
    pub value_gain_minor: Option<i64>,
    pub cagr: Option<f64>,
    pub share_of_net_worth: Option<f64>,
    pub warnings: Vec<String>,
    pub missing: Vec<String>,
}

pub fn property(input: &PropertyInput) -> Result<PropertyResult, MobileError> {
    let report = analyze_properties(&PropertyPortfolioInput {
        as_of: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        net_worth: money(input.net_worth_minor),
        liquid_assets: money(input.liquid_minor),
        projection_years: input.years.clamp(1, 100),
        annual_revaluation: dec(input.revaluation)?,
        inflation: dec(input.inflation)?,
        properties: vec![PropertyHoldingInput {
            label: input.label.trim().to_string(),
            current_value: Some(money(input.current_minor)),
            purchase_price: Some(money(input.purchase_minor)),
            purchase_date: Some(date(&input.purchase_on)?),
            annual_rent: (input.annual_rent_minor > 0).then(|| money(input.annual_rent_minor)),
            annual_expenses: (input.annual_expenses_minor > 0)
                .then(|| money(input.annual_expenses_minor)),
            mortgage_balance: (input.mortgage_minor > 0).then(|| money(input.mortgage_minor)),
            construction_year: None,
            renovation_cost: None,
            renovation_uplift: None,
            renovation_annual_rent_uplift: None,
        }],
    })
    .map_err(|error| invalid(error.to_string()))?;
    let item = report
        .properties
        .first()
        .ok_or_else(|| invalid("immobile non calcolato"))?;
    Ok(PropertyResult {
        label: item.label.clone(),
        current_minor: item.current_value.map(|value| value.minor()),
        projected_minor: item.projected_value.map(|value| value.minor()),
        real_projected_minor: item.real_projected_value.map(|value| value.minor()),
        equity_minor: item.equity.map(|value| value.minor()),
        noi_minor: item.net_operating_income.map(|value| value.minor()),
        gross_yield: item.gross_yield.map(f),
        net_yield: item.net_yield.map(f),
        ltv: item.ltv.map(f),
        value_gain_minor: item.value_gain.map(|value| value.minor()),
        cagr: item.revaluation_cagr.map(f),
        share_of_net_worth: item.share_of_net_worth.map(f),
        warnings: report
            .warnings
            .into_iter()
            .chain(item.notes.iter().cloned())
            .collect(),
        missing: item.missing.clone(),
    })
}

/* ---------- veicoli ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct VehicleInput {
    pub as_of: String,
    pub label: String,
    pub purchase_on: String,
    pub purchase_minor: i64,
    pub current_on: String,
    pub current_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct VehicleResult {
    pub label: String,
    pub purchase_minor: i64,
    pub current_minor: i64,
    pub depreciation_minor: i64,
    pub depreciation_percent: Option<f64>,
    pub total_purchase_minor: i64,
    pub total_current_minor: i64,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn vehicles(input: &VehicleInput) -> Result<VehicleResult, MobileError> {
    let valuations = vec![
        AssetValuation::new(
            ValuationKind::Vehicle,
            input.label.trim(),
            date(&input.purchase_on)?,
            money(input.purchase_minor),
        ),
        AssetValuation::new(
            ValuationKind::Vehicle,
            input.label.trim(),
            date(&input.current_on)?,
            money(input.current_minor),
        ),
    ];
    let report = analyze_vehicles(&valuations, date(&input.as_of)?, Currency::EUR)
        .map_err(|error| invalid(error.to_string()))?;
    let item = report
        .vehicles
        .first()
        .ok_or_else(|| invalid("veicolo non calcolato"))?;
    Ok(VehicleResult {
        label: item.label.clone(),
        purchase_minor: item.purchase_value.minor(),
        current_minor: item.current_value.minor(),
        depreciation_minor: item.depreciation.minor(),
        depreciation_percent: item.depreciation_percent.map(f),
        total_purchase_minor: report.totals.purchase.minor(),
        total_current_minor: report.totals.current.minor(),
        rule: report.rule.to_string(),
        missing: report.missing,
    })
}

/* ---------- crediti ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct CreditRowInput {
    pub label: String,
    pub valued_on: String,
    pub value_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreditsInput {
    pub as_of: String,
    pub rows: Vec<CreditRowInput>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreditsResult {
    pub initial_minor: i64,
    pub current_minor: i64,
    pub change_minor: i64,
    pub change_percent: Option<f64>,
    pub count: u32,
    pub empty: bool,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn credits(input: &CreditsInput) -> Result<CreditsResult, MobileError> {
    let valuations: Vec<AssetValuation> = input
        .rows
        .iter()
        .map(|row| {
            Ok(AssetValuation::new(
                ValuationKind::Receivable,
                row.label.trim(),
                date(&row.valued_on)?,
                money(row.value_minor),
            ))
        })
        .collect::<Result<_, MobileError>>()?;
    let report = analyze_credits(&valuations, date(&input.as_of)?, Currency::EUR)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(CreditsResult {
        initial_minor: report.totals.initial.minor(),
        current_minor: report.totals.current.minor(),
        change_minor: report.totals.change.minor(),
        change_percent: report.totals.change_percent.map(f),
        count: report.credits.len() as u32,
        empty: report.empty,
        rule: report.rule.to_string(),
        missing: report.missing,
    })
}

/* ---------- allocazione e ribilanciamento ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct HoldingInput {
    pub label: String,
    pub value_minor: i64,
    /// Peso target in percentuale (solo ribilanciamento); 0 se assente.
    pub target_pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PortfolioInput {
    pub holdings: Vec<HoldingInput>,
    pub contribution_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AllocationRow {
    pub label: String,
    pub value_minor: i64,
    pub weight: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortfolioResult {
    pub total_minor: i64,
    pub rows: Vec<AllocationRow>,
    pub hhi: f64,
    pub effective_positions: f64,
    pub rebalance: Vec<RebalanceRowDto>,
    pub contribution_minor: i64,
    pub demo: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebalanceRowDto {
    pub label: String,
    pub current_minor: i64,
    pub target_minor: i64,
    pub drift_minor: i64,
    pub add_minor: i64,
    pub weight_after: f64,
}

pub fn portfolio(input: &PortfolioInput) -> Result<PortfolioResult, MobileError> {
    if input.holdings.is_empty() {
        return Err(invalid("aggiungi almeno una posizione"));
    }
    let values: Vec<(String, Money)> = input
        .holdings
        .iter()
        .map(|row| (row.label.trim().to_string(), money(row.value_minor)))
        .collect();
    let rows = allocation(&values).map_err(|error| invalid(error.to_string()))?;
    let weights: Vec<Decimal> = rows.iter().map(|row| row.weight).collect();
    let mut rebalance_rows = Vec::new();
    let targets: Vec<f64> = input.holdings.iter().map(|row| row.target_pct).collect();
    let sum: f64 = targets.iter().sum();
    if sum > 0.0 {
        let target_decimals: Vec<Decimal> = targets
            .iter()
            .map(|value| dec(value / 100.0))
            .collect::<Result<_, _>>()?;
        let lines = rebalance(
            &values,
            &target_decimals,
            money(input.contribution_minor),
        )
        .map_err(|error| invalid(error.to_string()))?;
        rebalance_rows = lines
            .into_iter()
            .map(|line| RebalanceRowDto {
                label: line.label,
                current_minor: line.current.minor(),
                target_minor: line.target.minor(),
                drift_minor: line.drift.minor(),
                add_minor: line.add.minor(),
                weight_after: f(line.weight_after),
            })
            .collect();
    }
    Ok(PortfolioResult {
        total_minor: rows.iter().map(|row| row.value.minor()).sum(),
        rows: rows
            .into_iter()
            .map(|row| AllocationRow {
                label: row.label,
                value_minor: row.value.minor(),
                weight: f(row.weight),
            })
            .collect(),
        hhi: f(hhi(&weights)),
        effective_positions: f(effective_n(&weights)),
        rebalance: rebalance_rows,
        contribution_minor: input.contribution_minor,
        demo: false,
    })
}

/* ---------- rendimenti ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct FlowInput {
    pub on: String,
    pub amount_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReturnsInput {
    pub flows: Vec<FlowInput>,
    /// Rendimenti mensili in frazione (0,01 = +1 %).
    pub monthly_returns: Vec<f64>,
    pub risk_free: f64,
    pub inflation: f64,
    pub nominal: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReturnsResult {
    pub xirr: Option<f64>,
    pub volatility: f64,
    pub sharpe: Option<f64>,
    pub max_drawdown: f64,
    pub real_return: f64,
    pub periods_per_year: u32,
    pub missing: Vec<String>,
    pub demo: bool,
}

pub fn returns(input: &ReturnsInput) -> Result<ReturnsResult, MobileError> {
    let mut missing = Vec::new();
    let flows: Vec<CashFlow> = input
        .flows
        .iter()
        .map(|flow| Ok(CashFlow::new(date(&flow.on)?, money(flow.amount_minor))))
        .collect::<Result<_, MobileError>>()?;
    let xirr_value = if flows.len() >= 2 {
        match xirr(&flows) {
            Ok(value) => Some(f(value)),
            Err(error) => {
                missing.push(error.to_string());
                None
            }
        }
    } else {
        missing.push("servono almeno due flussi".to_string());
        None
    };
    let monthly: Vec<Decimal> = input
        .monthly_returns
        .iter()
        .map(|value| dec(*value))
        .collect::<Result<_, _>>()?;
    let vol = volatility(&monthly, 12);
    let mean = if monthly.is_empty() {
        Decimal::ZERO
    } else {
        monthly.iter().copied().sum::<Decimal>() / Decimal::from(monthly.len())
    };
    let sharpe_value = sharpe(mean, dec(input.risk_free)?, vol)
        .ok()
        .map(f);
    let values: Vec<Decimal> = {
        let mut index = Decimal::ONE;
        let mut series = vec![index];
        for item in &monthly {
            index *= Decimal::ONE + *item;
            series.push(index);
        }
        series
    };
    Ok(ReturnsResult {
        xirr: xirr_value,
        volatility: f(vol),
        sharpe: sharpe_value,
        max_drawdown: f(max_drawdown(&values)),
        real_return: f(real_return(dec(input.nominal)?, dec(input.inflation)?)),
        periods_per_year: 12,
        missing,
        demo: false,
    })
}

/* ---------- stipendio, affitto-acquisto, DTI ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct SalaryInput {
    pub gross_annual_minor: i64,
    pub inps_pct: f64,
    pub regional_pct: f64,
    pub municipal_pct: f64,
    pub months: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct SalaryResult {
    pub gross_minor: i64,
    pub contributions_minor: i64,
    pub taxable_minor: i64,
    pub irpef_minor: i64,
    pub regional_minor: i64,
    pub municipal_minor: i64,
    pub net_minor: i64,
    pub net_monthly_minor: i64,
    pub effective_rate_pct: f64,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn salary(input: &SalaryInput) -> Result<SalaryResult, MobileError> {
    let report = salary_report(&SalaryParams {
        gross_annual_minor: input.gross_annual_minor,
        inps_pct: input.inps_pct,
        regional_pct: input.regional_pct,
        municipal_pct: input.municipal_pct,
        months: input.months,
    });
    Ok(SalaryResult {
        gross_minor: report.gross_minor,
        contributions_minor: report.contributions_minor,
        taxable_minor: report.taxable_minor,
        irpef_minor: report.irpef_net_minor,
        regional_minor: report.regional_minor,
        municipal_minor: report.municipal_minor,
        net_minor: report.net_minor,
        net_monthly_minor: report.net_monthly_minor,
        effective_rate_pct: report.effective_rate_pct,
        rule: report.rule,
        missing: report.missing,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct RentBuyInput {
    pub price_minor: i64,
    pub down_payment_minor: i64,
    pub mortgage_rate_pct: f64,
    pub mortgage_years: u32,
    pub purchase_costs_pct: f64,
    pub maintenance_pct: f64,
    pub property_growth_pct: f64,
    pub rent_monthly_minor: i64,
    pub rent_growth_pct: f64,
    pub invest_return_pct: f64,
    pub horizon_years: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct RentBuyResult {
    pub payment_minor: i64,
    pub buyer_monthly_minor: i64,
    pub buyer_final_minor: i64,
    pub renter_final_minor: i64,
    pub difference_minor: i64,
    pub break_even_year: Option<u32>,
    pub winner: String,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn rentbuy(input: &RentBuyInput) -> Result<RentBuyResult, MobileError> {
    let report = rentbuy_report(&RentBuyParams {
        price_minor: input.price_minor,
        down_payment_minor: input.down_payment_minor,
        mortgage_rate_pct: input.mortgage_rate_pct,
        mortgage_years: input.mortgage_years,
        purchase_costs_pct: input.purchase_costs_pct,
        maintenance_pct: input.maintenance_pct,
        property_growth_pct: input.property_growth_pct,
        rent_monthly_minor: input.rent_monthly_minor,
        rent_growth_pct: input.rent_growth_pct,
        invest_return_pct: input.invest_return_pct,
        horizon_years: input.horizon_years,
    });
    Ok(RentBuyResult {
        payment_minor: report.payment_minor,
        buyer_monthly_minor: report.buyer_monthly_minor,
        buyer_final_minor: report.buyer_final_minor,
        renter_final_minor: report.renter_final_minor,
        difference_minor: report.difference_minor,
        break_even_year: report.break_even_year,
        winner: report.winner,
        rule: report.rule,
        missing: report.missing,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct DtiInput {
    pub monthly_income_minor: i64,
    pub installments_minor: Vec<i64>,
    pub threshold_pct: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DtiResult {
    pub total_minor: i64,
    pub count: u32,
    pub ratio_pct: f64,
    pub state: String,
    pub threshold_pct: f64,
    pub max_installment_minor: i64,
    pub headroom_minor: i64,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn dti(input: &DtiInput) -> Result<DtiResult, MobileError> {
    let report = dti_report(&DtiParams {
        monthly_income_minor: input.monthly_income_minor,
        installments_minor: input.installments_minor.clone(),
        threshold_pct: input.threshold_pct,
    });
    Ok(DtiResult {
        total_minor: report.total_minor,
        count: report.count,
        ratio_pct: report.ratio_pct,
        state: report.state,
        threshold_pct: report.threshold_pct,
        max_installment_minor: report.max_installment_minor,
        headroom_minor: report.headroom_minor,
        rule: report.rule,
        missing: report.missing,
    })
}

/* ---------- estinzione del debito ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct DebtRowInput {
    pub name: String,
    pub balance_minor: i64,
    pub rate_pct: f64,
    pub minimum_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PayoffInput {
    pub debts: Vec<DebtRowInput>,
    pub extra_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PayoffPlanDto {
    pub strategy: String,
    pub months: u32,
    pub interest_minor: i64,
    pub paid_minor: i64,
    pub order: Vec<String>,
    pub closed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PayoffResultDto {
    pub snowball: PayoffPlanDto,
    pub avalanche: PayoffPlanDto,
    pub minimum_only: PayoffPlanDto,
    pub best: String,
    pub interest_saved_minor: i64,
    pub months_saved: u32,
    pub total_balance_minor: i64,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn payoff(input: &PayoffInput) -> Result<PayoffResultDto, MobileError> {
    let report = payoff_report(&PayoffParams {
        debts: input
            .debts
            .iter()
            .map(|row| DebtInput {
                name: row.name.trim().to_string(),
                balance_minor: row.balance_minor,
                rate_pct: row.rate_pct,
                min_payment_minor: row.minimum_minor,
            })
            .collect(),
        extra_minor: input.extra_minor,
    });
    let plan = |value: cifra_plan::PayoffPlan| PayoffPlanDto {
        strategy: value.strategy,
        months: value.months,
        interest_minor: value.interest_minor,
        paid_minor: value.paid_minor,
        order: value.order,
        closed: value.closed,
    };
    Ok(PayoffResultDto {
        snowball: plan(report.snowball),
        avalanche: plan(report.avalanche),
        minimum_only: plan(report.minimum_only),
        best: report.best,
        interest_saved_minor: report.interest_saved_minor,
        months_saved: report.months_saved,
        total_balance_minor: report.total_balance_minor,
        rule: report.rule,
        missing: report.missing,
    })
}

/* ---------- copertura assicurativa ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct PolicyInput {
    pub kind: String,
    pub insurer: String,
    pub capital_minor: i64,
    pub premium_minor: i64,
    pub starts_on: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoverageInput {
    pub as_of: String,
    pub essential_annual_minor: i64,
    pub debts_minor: i64,
    pub policies: Vec<PolicyInput>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CoverageRow {
    pub kind: String,
    pub need_minor: i64,
    pub coverage_minor: i64,
    pub gap_minor: i64,
    pub status: String,
    pub premium_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CoverageResult {
    pub rows: Vec<CoverageRow>,
    pub total_premium_minor: i64,
    pub gaps: u32,
    pub rule: String,
}

pub fn coverage(input: &CoverageInput) -> Result<CoverageResult, MobileError> {
    let as_of = date(&input.as_of)?;
    let policies: Vec<InsurancePolicy> = input
        .policies
        .iter()
        .map(|row| {
            let kind = match row.kind.as_str() {
                "life" => InsuranceKind::Life,
                "disability" => InsuranceKind::Disability,
                "liability" => InsuranceKind::Liability,
                "home" => InsuranceKind::Home,
                _ => InsuranceKind::Other,
            };
            Ok(InsurancePolicy {
                id: uuid::Uuid::now_v7(),
                kind,
                insurer: row.insurer.clone(),
                capital: money(row.capital_minor),
                premium: money(row.premium_minor),
                starts_on: as_of,
                expires_on: None,
                note: String::new(),
            })
        })
        .collect::<Result<_, MobileError>>()?;
    let report = coverage_report(
        as_of,
        Currency::EUR,
        money(input.essential_annual_minor),
        money(input.debts_minor),
        &policies,
    )
    .map_err(|error| invalid(error.to_string()))?;
    Ok(CoverageResult {
        rows: report
            .needs
            .iter()
            .map(|need: &RiskNeed| CoverageRow {
                kind: need.kind.key().to_string(),
                need_minor: need.need.minor(),
                coverage_minor: need.coverage.minor(),
                gap_minor: need.gap.minor(),
                status: need.status.to_string(),
                premium_minor: need.premium.minor(),
            })
            .collect(),
        total_premium_minor: report.total_premium.minor(),
        gaps: report.gaps,
        rule: report.rule.to_string(),
    })
}

/* ---------- adeguatezza MiFID ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct MifidInput {
    pub net_worth_minor: i64,
    pub income_minor: i64,
    pub expenses_minor: i64,
    pub liquidity_minor: i64,
    pub horizon_years: u32,
    pub risk_tolerance: u32,
    pub loss_capacity_minor: i64,
    /// `preservation`, `income`, `growth`, `speculation`.
    pub objective: String,
    pub equity_knowledge: u32,
    pub bonds_knowledge: u32,
    pub funds_knowledge: u32,
    pub complex_knowledge: u32,
    pub instrument_name: String,
    pub instrument_value_minor: i64,
    pub instrument_risk: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct MifidResult {
    pub client_score: u32,
    pub client_category: String,
    pub portfolio_class: Option<u32>,
    pub adequacy: String,
    pub adequacy_label: String,
    pub classified_weight: f64,
    pub max_loss_minor: Option<i64>,
    pub max_loss_ratio: Option<f64>,
    pub liquidity_months: Option<f64>,
    pub reasons: Vec<String>,
}

pub fn mifid(input: &MifidInput) -> Result<MifidResult, MobileError> {
    let objective = match input.objective.as_str() {
        "preservation" => MifidObjective::Preservation,
        "income" => MifidObjective::Income,
        "growth" => MifidObjective::Growth,
        "speculation" => MifidObjective::Speculation,
        _ => return Err(invalid("obiettivo non valido")),
    };
    let profile = MifidProfileInput {
        net_worth: money(input.net_worth_minor),
        annual_income: money(input.income_minor),
        annual_expenses: money(input.expenses_minor),
        liquidity_reserve: money(input.liquidity_minor),
        investment_horizon_years: input.horizon_years,
        risk_tolerance: input.risk_tolerance as u8,
        loss_capacity: money(input.loss_capacity_minor),
        objective,
        knowledge: MifidKnowledge {
            equity: input.equity_knowledge as u8,
            bonds: input.bonds_knowledge as u8,
            funds: input.funds_knowledge as u8,
            complex: input.complex_knowledge as u8,
        },
    };
    let instruments = vec![MifidInstrument {
        name: input.instrument_name.clone(),
        kind_label: "Strumento".to_string(),
        asset_class: Some("Azioni".to_string()),
        market_value: money(input.instrument_value_minor),
        weight: Decimal::ONE,
        risk_class: Some(input.instrument_risk as u8),
        risk_source: Some("inserito dall'utente".to_string()),
        unclassified_reason: None,
    }];
    let report = analyze_mifid(&profile, &instruments)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(MifidResult {
        client_score: u32::from(report.client_score),
        client_category: report.client_category,
        portfolio_class: report.portfolio_class.map(u32::from),
        adequacy: format!("{:?}", report.adequacy).to_lowercase(),
        adequacy_label: report.adequacy.label_it().to_string(),
        classified_weight: f(report.classified_weight),
        max_loss_minor: report.max_theoretical_loss.map(|value| value.minor()),
        max_loss_ratio: report.max_loss_ratio.map(f),
        liquidity_months: report.liquidity_months.map(f),
        reasons: report.reasons,
    })
}

/* ---------- backtest e cambi ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct BacktestInput {
    /// Quota azionaria in punti base (6000 = 60 %).
    pub equity_share_bp: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct BacktestRow {
    pub year: i32,
    pub portfolio: f64,
    pub sp500: f64,
    pub msci_world: f64,
    pub drawdown: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BacktestResult {
    pub first_year: i32,
    pub last_year: i32,
    pub portfolio_cagr: f64,
    pub sp500_cagr: f64,
    pub msci_cagr: f64,
    pub max_drawdown: f64,
    pub max_drawdown_year: i32,
    pub median_window_cagr: f64,
    pub best_year: (i32, f64),
    pub worst_year: (i32, f64),
    pub rows: Vec<BacktestRow>,
    pub quote: String,
    pub missing: Vec<String>,
}

pub fn backtest(input: &BacktestInput) -> Result<BacktestResult, MobileError> {
    let report = backtest_report(input.equity_share_bp.min(10_000));
    Ok(BacktestResult {
        first_year: report.first_year,
        last_year: report.last_year,
        portfolio_cagr: report.portfolio_cagr,
        sp500_cagr: report.sp500_cagr,
        msci_cagr: report.msci_cagr,
        max_drawdown: report.max_drawdown,
        max_drawdown_year: report.max_drawdown_year,
        median_window_cagr: report.median_window_cagr,
        best_year: report.best_year,
        worst_year: report.worst_year,
        rows: report
            .years
            .into_iter()
            .map(|row| BacktestRow {
                year: row.year,
                portfolio: row.portfolio,
                sp500: row.sp500,
                msci_world: row.msci_world,
                drawdown: row.drawdown,
            })
            .collect(),
        quote: report.quote,
        missing: report.missing,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct CurrencyRowInput {
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub native_value_minor: i64,
    pub native_cost_minor: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CurrencyInputDto {
    pub as_of_year: i32,
    pub rows: Vec<CurrencyRowInput>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CurrencyRowDto {
    pub name: String,
    pub currency: String,
    pub base_value_minor: Option<i64>,
    pub weight: f64,
    pub rate: Option<f64>,
    pub local_return: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CurrencyResult {
    pub total_value_minor: i64,
    pub foreign_value_minor: i64,
    pub foreign_share: f64,
    pub covered_share: f64,
    pub weighted_fx_effect: Option<f64>,
    pub rows: Vec<CurrencyRowDto>,
    pub rule: String,
    pub missing: Vec<String>,
}

pub fn currency(input: &CurrencyInputDto) -> Result<CurrencyResult, MobileError> {
    let report = currency_report(&CurrencyInput {
        base: "EUR".to_string(),
        as_of_year: input.as_of_year,
        positions: input
            .rows
            .iter()
            .map(|row| CurrencyPositionInput {
                name: row.name.clone(),
                kind: row.kind.clone(),
                currency: row.currency.to_ascii_uppercase(),
                native_value_minor: row.native_value_minor,
                native_cost_minor: row.native_cost_minor,
                acquired_year: None,
                priced: true,
            })
            .collect(),
    });
    Ok(CurrencyResult {
        total_value_minor: report.total_value_minor,
        foreign_value_minor: report.foreign_value_minor,
        foreign_share: report.foreign_share,
        covered_share: report.covered_share,
        weighted_fx_effect: report.weighted_fx_effect,
        rows: report
            .rows
            .into_iter()
            .map(|row| CurrencyRowDto {
                name: row.name,
                currency: row.currency,
                base_value_minor: row.base_value_minor,
                weight: row.weight,
                rate: row.rate,
                local_return: row.local_return,
            })
            .collect(),
        rule: report.rule,
        missing: report.missing,
    })
}

/* ---------- debito: stato, estinzione, reset ---------- */

#[derive(Debug, Clone, Deserialize)]
pub struct DebtInputDto {
    pub principal_minor: i64,
    pub annual_rate: f64,
    pub months: u32,
    pub start: String,
    pub as_of: String,
    pub extra_minor: i64,
    /// `payment` (rata più bassa) oppure `duration` (durata più corta).
    pub extra_mode: String,
    pub new_rate: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DebtResult {
    pub payment_minor: i64,
    pub paid: u32,
    pub remaining: u32,
    pub outstanding_minor: i64,
    pub interest_remaining_minor: i64,
    pub next_due: Option<String>,
    pub next_payment_minor: Option<i64>,
    pub early_residual_minor: i64,
    pub early_interest_saved_minor: i64,
    pub early_new_months: u32,
    pub rate_interest_delta_minor: i64,
    pub rate_new_payment_minor: i64,
}

pub fn debt(input: &DebtInputDto) -> Result<DebtResult, MobileError> {
    let start = date(&input.start)?;
    let plan = amortize(
        money(input.principal_minor),
        dec(input.annual_rate)?,
        input.months,
        start,
    )
    .map_err(|error| invalid(error.to_string()))?;
    let position = debt_position(&plan, date(&input.as_of)?)
        .map_err(|error| invalid(error.to_string()))?;
    let month = position.paid;
    let early = early_repayment_outcome(
        &plan,
        month,
        money(input.extra_minor),
        if input.extra_mode == "duration" {
            EarlyRepayment::ReduceDuration
        } else {
            EarlyRepayment::ReducePayment
        },
        start,
    );
    let reset = rate_reset_outcome(&plan, month, dec(input.new_rate)?, start);
    Ok(DebtResult {
        payment_minor: plan.payment.minor(),
        paid: position.paid,
        remaining: position.remaining,
        outstanding_minor: position.outstanding.minor(),
        interest_remaining_minor: position.interest_remaining.minor(),
        next_due: position.next_due.map(|value| value.format("%Y-%m-%d").to_string()),
        next_payment_minor: position.next_payment.map(|value| value.minor()),
        early_residual_minor: early.as_ref().map(|value| value.residual_before.minor()).unwrap_or(0),
        early_interest_saved_minor: early.as_ref().map(|value| value.interest_saved.minor()).unwrap_or(0),
        early_new_months: early.as_ref().map(|value| value.new_months).unwrap_or(0),
        rate_interest_delta_minor: reset.as_ref().map(|value| value.interest_delta.minor()).unwrap_or(0),
        rate_new_payment_minor: reset.as_ref().map(|value| value.new_payment.minor()).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immobile_calcola_rendita_e_ltv() {
        let result = property(&PropertyInput {
            label: "Casa".into(),
            current_minor: 300_000_00,
            purchase_minor: 200_000_00,
            purchase_on: "2016-01-01".into(),
            annual_rent_minor: 12_000_00,
            annual_expenses_minor: 2_000_00,
            mortgage_minor: 100_000_00,
            net_worth_minor: 500_000_00,
            liquid_minor: 50_000_00,
            years: 10,
            revaluation: 0.02,
            inflation: 0.02,
        })
        .unwrap();
        assert_eq!(result.current_minor, Some(30_000_000));
        assert!(result.net_yield.unwrap() > 0.03);
        assert!((result.ltv.unwrap() - 0.3333).abs() < 0.001);
    }

    #[test]
    fn veicolo_mostra_deprezzamento() {
        let result = vehicles(&VehicleInput {
            as_of: "2026-01-01".into(),
            label: "Auto".into(),
            purchase_on: "2020-01-01".into(),
            purchase_minor: 20_000_00,
            current_on: "2026-01-01".into(),
            current_minor: 12_000_00,
        })
        .unwrap();
        assert_eq!(result.depreciation_minor, 8_000_00);
        assert!((result.depreciation_percent.unwrap() + 0.4).abs() < 0.001);
    }

    #[test]
    fn crediti_sommano_le_valutazioni() {
        let result = credits(&CreditsInput {
            as_of: "2026-01-01".into(),
            rows: vec![
                CreditRowInput { label: "Amico".into(), valued_on: "2025-01-01".into(), value_minor: 1_000_00 },
                CreditRowInput { label: "Amico".into(), valued_on: "2026-01-01".into(), value_minor: 600_00 },
            ],
        })
        .unwrap();
        assert_eq!(result.current_minor, 600_00);
        assert_eq!(result.change_minor, -400_00);
        assert_eq!(result.count, 1);
    }

    #[test]
    fn allocazione_e_ribilanciamento() {
        let result = portfolio(&PortfolioInput {
            holdings: vec![
                HoldingInput { label: "Azioni".into(), value_minor: 60_000_00, target_pct: 50.0 },
                HoldingInput { label: "Obbligazioni".into(), value_minor: 40_000_00, target_pct: 50.0 },
            ],
            contribution_minor: 10_000_00,
        })
        .unwrap();
        assert_eq!(result.total_minor, 100_000_00);
        assert!((result.rows[0].weight - 0.6).abs() < 0.001);
        assert_eq!(result.rebalance.len(), 2);
        assert!(result.rebalance[1].add_minor > result.rebalance[0].add_minor);
    }

    #[test]
    fn rendimenti_calcolano_xirr_e_volatilita() {
        let result = returns(&ReturnsInput {
            flows: vec![
                FlowInput { on: "2024-01-01".into(), amount_minor: -10_000_00 },
                FlowInput { on: "2026-01-01".into(), amount_minor: 12_100_00 },
            ],
            monthly_returns: vec![0.01, -0.02, 0.03, 0.0],
            risk_free: 0.0,
            inflation: 0.02,
            nominal: 0.05,
        })
        .unwrap();
        assert!(result.xirr.unwrap() > 0.09);
        assert!(result.volatility > 0.0);
        assert!(result.max_drawdown <= 0.0);
    }

    #[test]
    fn stipendio_ha_netto_mensile() {
        let result = salary(&SalaryInput {
            gross_annual_minor: 30_000_00,
            inps_pct: 9.19,
            regional_pct: 1.23,
            municipal_pct: 0.8,
            months: 13,
        })
        .unwrap();
        assert!(result.net_minor < result.gross_minor);
        assert!(result.net_monthly_minor > 0);
    }

    #[test]
    fn affitto_contro_acquisto_ha_un_vincitore() {
        let result = rentbuy(&RentBuyInput {
            price_minor: 250_000_00,
            down_payment_minor: 50_000_00,
            mortgage_rate_pct: 3.5,
            mortgage_years: 25,
            purchase_costs_pct: 8.0,
            maintenance_pct: 1.0,
            property_growth_pct: 2.0,
            rent_monthly_minor: 800_00,
            rent_growth_pct: 2.0,
            invest_return_pct: 5.0,
            horizon_years: 20,
        })
        .unwrap();
        assert!(["buy", "rent", "tie"].contains(&result.winner.as_str()));
        assert!(result.payment_minor > 0);
    }

    #[test]
    fn dti_misura_le_rate() {
        let result = dti(&DtiInput {
            monthly_income_minor: 3_000_00,
            installments_minor: vec![600_00, 300_00],
            threshold_pct: 35.0,
        })
        .unwrap();
        assert!((result.ratio_pct - 30.0).abs() < 0.01);
        assert_eq!(result.state, "ok");
    }

    #[test]
    fn payoff_confronta_le_strategie() {
        let result = payoff(&PayoffInput {
            debts: vec![
                DebtRowInput { name: "Carta".into(), balance_minor: 2_000_00, rate_pct: 18.0, minimum_minor: 80_00 },
                DebtRowInput { name: "Auto".into(), balance_minor: 8_000_00, rate_pct: 5.0, minimum_minor: 200_00 },
            ],
            extra_minor: 300_00,
        })
        .unwrap();
        assert!(result.avalanche.interest_minor <= result.snowball.interest_minor);
        assert!(result.interest_saved_minor > 0);
    }

    #[test]
    fn copertura_trova_i_vuoti() {
        let result = coverage(&CoverageInput {
            as_of: "2026-01-01".into(),
            essential_annual_minor: 20_000_00,
            debts_minor: 50_000_00,
            policies: vec![PolicyInput {
                kind: "life".into(),
                insurer: "Demo".into(),
                capital_minor: 100_000_00,
                premium_minor: 400_00,
                starts_on: "2025-01-01".into(),
            }],
        })
        .unwrap();
        assert_eq!(result.rows.len(), 3);
        assert_eq!(result.gaps, 2);
    }

    #[test]
    fn mifid_valuta_un_portafoglio() {
        let result = mifid(&MifidInput {
            net_worth_minor: 100_000_00,
            income_minor: 40_000_00,
            expenses_minor: 30_000_00,
            liquidity_minor: 10_000_00,
            horizon_years: 10,
            risk_tolerance: 4,
            loss_capacity_minor: 10_000_00,
            objective: "growth".into(),
            equity_knowledge: 2,
            bonds_knowledge: 2,
            funds_knowledge: 2,
            complex_knowledge: 1,
            instrument_name: "ETF".into(),
            instrument_value_minor: 20_000_00,
            instrument_risk: 4,
        })
        .unwrap();
        assert!((1..=7).contains(&result.client_score));
        assert!(!result.adequacy_label.is_empty());
    }

    #[test]
    fn backtest_ha_serie_storica() {
        let result = backtest(&BacktestInput { equity_share_bp: 6000 }).unwrap();
        assert!(result.rows.len() > 10);
        assert!(result.max_drawdown <= 0.0);
    }

    #[test]
    fn cambi_mostrano_la_quota_estera() {
        let result = currency(&CurrencyInputDto {
            as_of_year: 2024,
            rows: vec![
                CurrencyRowInput { name: "ETF USA".into(), kind: "titolo".into(), currency: "USD".into(), native_value_minor: 10_000_00, native_cost_minor: Some(8_000_00) },
                CurrencyRowInput { name: "Conto".into(), kind: "liquidità".into(), currency: "EUR".into(), native_value_minor: 5_000_00, native_cost_minor: None },
            ],
        })
        .unwrap();
        assert!(result.total_value_minor > 0);
        assert!(result.foreign_share > 0.0);
    }

    #[test]
    fn debito_calcola_posizione_ed_estinzione() {
        let result = debt(&DebtInputDto {
            principal_minor: 150_000_00,
            annual_rate: 0.035,
            months: 240,
            start: "2026-01-01".into(),
            as_of: "2030-12-31".into(),
            extra_minor: 10_000_00,
            extra_mode: "duration".into(),
            new_rate: 0.045,
        })
        .unwrap();
        assert_eq!(result.paid, 60);
        assert!(result.outstanding_minor > 0);
        assert!(result.interest_remaining_minor > 0);
        assert!(result.rate_interest_delta_minor > 0);
    }
}
