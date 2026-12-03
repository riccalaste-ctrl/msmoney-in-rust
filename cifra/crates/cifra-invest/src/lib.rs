//! Investimenti: lotti, rendimenti, rischio, ribilanciamento e fiscalità.
//!
//! Ogni calcolo è deterministico e testato con i valori di `docs/DOMAIN.md`,
//! ricalcolati in modo indipendente. Nessuna raccomandazione: solo numeri,
//! scenari e scostamenti dal target scelto dall'utente.

#![forbid(unsafe_code)]

pub mod analysis;
pub mod lots;
pub mod portfolio;
pub mod returns;
pub mod tax;

pub use analysis::{
    allocation, correlation, effective_n, hhi, max_drawdown, rebalance, sharpe, volatility,
    Allocation, Attribution, RebalanceLine,
};
pub use lots::{dispose, dispose_specific, DisposalOutcome, LotPosition};
pub use portfolio::{
    benchmark_comparison, period_performance, portfolio, BenchmarkComparison, PeriodPerformance,
    PortfolioSummary, Position,
};
pub use returns::{
    modified_dietz, real_return, real_value, ter_cost, twr, xirr, yield_on_cost, CashFlow,
    Valuation,
};
pub use tax::{capital_gains_tax, compensate, ivafe, ivie, stamp_duty, IncomeKind, TaxRules};
