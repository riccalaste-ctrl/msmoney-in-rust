//! Investimenti: lotti, rendimenti, rischio, ribilanciamento e fiscalità.
//!
//! Ogni calcolo è deterministico e testato con i valori di `docs/DOMAIN.md`,
//! ricalcolati in modo indipendente. Nessuna raccomandazione: solo numeri,
//! scenari e scostamenti dal target scelto dall'utente.

#![forbid(unsafe_code)]

pub mod allocation_report;
pub mod analysis;
pub mod annual_tax;
pub mod bonds;
pub mod costs;
pub mod declaration;
pub mod lot_register;
pub mod lots;
pub mod operations;
pub mod performance;
pub mod portfolio;
pub mod realized;
pub mod rebalance;
pub mod returns;
pub mod risk;
pub mod security;
pub mod sell_simulator;
pub mod tax;

pub use allocation_report::{
    allocation_report, AllocationConcentration, AllocationDimension, AllocationReport,
    AllocationShare, ALLOCATION_EMPTY, ALLOCATION_ISSUER_NOTE, ALLOCATION_RULE,
};
pub use analysis::{
    allocation, correlation, effective_n, hhi, max_drawdown, rebalance, rebalance_full, sharpe,
    volatility, Allocation, Attribution, RebalanceFullLine, RebalanceLine,
};
pub use annual_tax::{annual_tax_report, AnnualTaxError, AnnualTaxReport, ANNUAL_TAX_RULE};
pub use bonds::{
    accrued_interest, analyze_bond_ladder, bond_cash_flows, clean_price, convexity, dirty_price,
    dv01, macaulay_duration, modified_duration, BondCashFlow, BondLadderAnalysis,
    BondLadderDiagnostics, BondLadderRow, BondLadderRung, BondPosition,
};
pub use costs::{
    compound_impact, costs_report, CompoundImpact, CostAssumptions, CostLine, CostsError,
    CostsReport, COSTS_EMPTY, COSTS_HORIZONS, COSTS_IMPACT_NO_RETURN, COSTS_RULE,
    COSTS_STAMP_DUTY_UNAVAILABLE,
};
pub use declaration::{
    declaration_support, DeclarationCarry, DeclarationError, DeclarationReport, DeclarationRow,
    DECLARATION_RULE,
};
pub use lot_register::{
    lots_register, LotOption, LotRow, LotsFilter, LotsRegister, LOTS_EMPTY_ARCHIVE,
    LOTS_EMPTY_FILTERS, LOTS_LIMIT, LOTS_RULE,
};
pub use lots::{dispose, dispose_specific, DisposalOutcome, LotPosition};
pub use operations::{
    security_operations_register, SecurityOperationOption, SecurityOperationRow,
    SecurityOperationsFilter, SecurityOperationsRegister, SECURITY_OPERATIONS_EMPTY_ARCHIVE,
    SECURITY_OPERATIONS_EMPTY_FILTERS, SECURITY_OPERATIONS_LIMIT, SECURITY_OPERATIONS_RULE,
};
pub use performance::{
    performance_report, PerformanceAttribution, PerformanceBenchmark, PerformanceMonth,
    PerformanceReport, PERFORMANCE_NO_BENCHMARK, PERFORMANCE_PERIODS, PERFORMANCE_RULE,
};
pub use portfolio::{
    benchmark_comparison, cost_impact, period_performance, portfolio, portfolio_register,
    BenchmarkComparison, PeriodPerformance, PortfolioFilter, PortfolioLine, PortfolioLineAccount,
    PortfolioRegister, PortfolioSummary, Position, PORTFOLIO_EMPTY_ARCHIVE,
    PORTFOLIO_EMPTY_FILTERS, PORTFOLIO_LIMIT, PORTFOLIO_RULE,
};
pub use realized::{
    realized_report, CarryLoss, RealizedError, RealizedLine, RealizedReport, REALIZED_RULE,
};
pub use rebalance::{
    rebalance_flag_threshold_points, rebalance_report, RebalanceReport, RebalanceRow,
    REBALANCE_EMPTY, REBALANCE_RULE, REBALANCE_TARGETS_MISSING,
};
pub use returns::{
    modified_dietz, real_return, real_value, ter_cost, twr, xirr, yield_on_cost, CashFlow,
    Valuation,
};
pub use risk::{
    market_risk, MarketMetrics, MarketRiskReport, MarketStress, RiskConcentration, RiskPoint,
    RISK_CONCENTRATION_WARN, RISK_EMPTY, RISK_MIN_SAMPLES, RISK_OUTLIER_MONTH, RISK_RULE,
    RISK_SAMPLES_MISSING, RISK_WINDOW_MONTHS,
};
pub use security::{
    security_card, SecurityCard, SecurityCardContributions, SecurityCardLot, SecurityCardMovement,
    SecurityCardPosition, SecurityCardPrice, SecurityCardSecurity, SECURITY_CARD_PRICES,
    SECURITY_CARD_RULE,
};
pub use sell_simulator::{
    sell_simulator, SellLine, SellSimulatorError, SellSimulatorReport, SELL_SIMULATOR_EMPTY,
    SELL_SIMULATOR_RULE,
};
pub use tax::{
    bundled_year, capital_gains_tax, compensate, ivafe, ivie, load_verified_year, load_year,
    stamp_duty, IncomeKind, TaxError, TaxRules,
};
