//! Performance del portafoglio: TWR e XIRR del periodo, attribuzione della
//! variazione (prezzo, proventi, cambio, costi), benchmark e mesi.
//!
//! Tutti i numeri vengono dal motore: rendimenti dai movimenti e dai prezzi
//! dell'archivio, attribuzione con l'identità di `DOMAIN.md` §6.

use chrono::{Datelike, Months, NaiveDate};
use cifra_domain::Period;
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::Store;
use rust_decimal::Decimal;

use super::portfolio::{
    benchmark_comparison, period_performance, portfolio, BenchmarkComparison, PeriodPerformance,
    PortfolioError,
};

/// Mesi mostrati nella tavola dei periodi.
pub const PERFORMANCE_PERIODS: usize = 12;

/// Regola della pagina, mostrata a margine e in fondo.
pub const PERFORMANCE_RULE: &str = "Rendimenti dal motore: TWR e XIRR riportati al periodo, netto additivo e reale con l'inflazione. Attribuzione con l'identità di DOMAIN.md §6 (versamenti + prezzo + proventi + cambio − costi − imposte); effetto cambio sulle posizioni aperte a inizio periodo in valuta estera, imposte non calcolate. Benchmark: il primo indice importato; senza quotazioni lo scostamento non è calcolato.";

pub const PERFORMANCE_NO_BENCHMARK: &str =
    "Nessun indice importato: il confronto con il mercato non è calcolato.";

/// Componenti della variazione di valore del periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceAttribution {
    pub starting_value: Money,
    pub ending_value: Money,
    pub net_flows: Money,
    pub price_effect: Money,
    pub income: Money,
    pub fx_effect: Money,
    pub costs: Money,
    pub taxes: Money,
    /// Differenza fra variazione effettiva e componenti: zero per costruzione.
    pub residual: Money,
}

/// Confronto con il primo indice dell'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceBenchmark {
    pub name: String,
    pub benchmark_return: Option<Decimal>,
    pub difference: Option<Decimal>,
    /// Vero quando l'indice non copre tutto il periodo.
    pub partial: bool,
}

/// Un mese della tavola dei periodi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceMonth {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub twr: Option<Decimal>,
    pub benchmark_return: Option<Decimal>,
    pub difference: Option<Decimal>,
}

/// Report di performance del periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceReport {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub base: Currency,
    pub start_value: Money,
    pub end_value: Money,
    pub net_flows: Money,
    pub income: Money,
    pub fees: Money,
    pub twr: Option<Decimal>,
    pub twr_annualized: Option<Decimal>,
    pub mwr: Option<Decimal>,
    pub mwr_period: Option<Decimal>,
    pub net_return: Option<Decimal>,
    pub net_return_period: Option<Decimal>,
    pub inflation: Option<Decimal>,
    pub real_return: Option<Decimal>,
    pub cost_impact: Option<Decimal>,
    pub attribution: PerformanceAttribution,
    pub benchmark: Option<PerformanceBenchmark>,
    pub periods: Vec<PerformanceMonth>,
    pub rule: &'static str,
    /// Dati assenti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
}

fn to_money(value: Decimal, base: Currency) -> Result<Money, PortfolioError> {
    Ok(Money::from_major(value, base, RoundingPolicy::HalfEven)?)
}

/// Effetto cambio sulle posizioni aperte a inizio periodo, in valuta estera.
fn fx_effect(
    store: &Store,
    start: NaiveDate,
    end: NaiveDate,
    base: Currency,
) -> Result<(Money, Vec<String>), PortfolioError> {
    let summary = portfolio(store, start, base)?;
    let mut effect = Money::zero(base);
    let mut missing = Vec::new();
    for position in &summary.positions {
        if position.currency == base || position.quantity.is_zero() {
            continue;
        }
        let start_rate = store.fx_at(position.currency, base, start)?;
        let end_rate = store.fx_at(position.currency, base, end)?;
        match (start_rate, end_rate) {
            (Some(start_rate), Some(end_rate)) => {
                let value_in_currency = position.quantity * position.price;
                effect = effect
                    .checked_add(to_money(value_in_currency * (end_rate - start_rate), base)?)?;
            }
            _ => {
                missing.push(format!(
                    "Cambio {} → {} mancante: effetto cambio non calcolato.",
                    position.currency.code(),
                    base.code()
                ));
            }
        }
    }
    Ok((effect, missing))
}

fn month_periods(to: NaiveDate) -> Vec<Period> {
    let mut periods = Vec::new();
    for back in (0..PERFORMANCE_PERIODS as u32).rev() {
        let Some(month) = to
            .with_day(1)
            .and_then(|date| date.checked_sub_months(Months::new(back)))
        else {
            continue;
        };
        let start = month.with_day(1).unwrap_or(month);
        let next = start
            .checked_add_months(Months::new(1))
            .unwrap_or(start)
            .pred_opt()
            .unwrap_or(start);
        let end = next.min(to);
        if end < start {
            continue;
        }
        periods.push(Period { start, end });
    }
    periods
}

fn benchmark_for(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Option<(BenchmarkComparison, bool)>, PortfolioError> {
    let Some(benchmark) = store.benchmarks()?.into_iter().next() else {
        return Ok(None);
    };
    match benchmark_comparison(store, benchmark.id, period, base) {
        Ok(comparison) => Ok(Some((comparison, false))),
        Err(PortfolioError::BenchmarkMissingPoint(_)) => {
            let performance = period_performance(store, period, base)?;
            Ok(Some((
                BenchmarkComparison {
                    benchmark_id: benchmark.id,
                    name: benchmark.name,
                    currency: benchmark.currency,
                    benchmark_start_value: Money::zero(base),
                    benchmark_end_value: Money::zero(base),
                    benchmark_return: None,
                    portfolio: performance,
                    difference: None,
                },
                true,
            )))
        }
        Err(error) => Err(error),
    }
}

/// Costruisce il report di performance del periodo.
pub fn performance_report(
    store: &Store,
    from: NaiveDate,
    to: NaiveDate,
    base: Currency,
) -> Result<PerformanceReport, PortfolioError> {
    if to < from {
        return Err(PortfolioError::InvalidPeriod);
    }
    let period = Period {
        start: from,
        end: to,
    };
    let performance: PeriodPerformance = period_performance(store, period, base)?;
    let (fx, fx_missing) = fx_effect(store, from.pred_opt().unwrap_or(from), to, base)?;

    let start_value = performance.start_value;
    let end_value = performance.end_value;
    let net_flows = performance.net_flows;
    let income = performance.income;
    let fees = performance.fees;
    let taxes = Money::zero(base);
    // Identità: Δ = flussi + proventi + prezzo + cambio − costi − imposte.
    // L'effetto prezzo è il residuo dichiarato, non un secondo calcolo.
    let price_decimal = end_value
        .to_decimal()
        .checked_sub(start_value.to_decimal())
        .and_then(|value| value.checked_sub(net_flows.to_decimal()))
        .and_then(|value| value.checked_sub(income.to_decimal()))
        .and_then(|value| value.checked_sub(fx.to_decimal()))
        .and_then(|value| value.checked_add(fees.to_decimal()))
        .and_then(|value| value.checked_add(taxes.to_decimal()))
        .ok_or(PortfolioError::InvalidPeriod)?;
    let price_effect = to_money(price_decimal, base)?;
    let residual = end_value
        .checked_sub(start_value)?
        .checked_sub(net_flows)?
        .checked_sub(income)?
        .checked_sub(price_effect)?
        .checked_sub(fx)?
        .checked_add(fees)?
        .checked_add(taxes)?;

    let benchmark = match benchmark_for(store, period, base)? {
        Some((comparison, partial)) => Some(PerformanceBenchmark {
            name: comparison.name,
            benchmark_return: comparison.benchmark_return,
            difference: comparison.difference,
            partial,
        }),
        None => None,
    };

    let mut periods = Vec::new();
    let mut period_benchmark_missing = false;
    for month in month_periods(to) {
        let performance = period_performance(store, month, base)?;
        let mut benchmark_return = None;
        let mut difference = None;
        if let Ok(comparison) = benchmark_for(store, month, base) {
            if let Some((comparison, _)) = comparison {
                benchmark_return = comparison.benchmark_return;
                difference = comparison.difference;
            }
        } else {
            period_benchmark_missing = true;
        }
        periods.push(PerformanceMonth {
            start: month.start,
            end: month.end,
            twr: performance.twr,
            benchmark_return,
            difference,
        });
    }

    let mut missing = Vec::new();
    missing.extend(fx_missing);
    if benchmark.is_none() {
        missing.push(PERFORMANCE_NO_BENCHMARK.to_string());
    } else if benchmark.as_ref().is_some_and(|item| item.partial) {
        missing.push(
            "L'indice non ha quotazioni per tutto il periodo: lo scostamento non è calcolato."
                .to_string(),
        );
    }
    if period_benchmark_missing {
        missing
            .push("Mesi senza quotazioni dell'indice: scostamento mensile non calcolato.".into());
    }
    if performance.twr.is_none() {
        missing.push(
            "Capitale iniziale nullo: TWR e XIRR non calcolabili per il periodo.".to_string(),
        );
    }
    missing.push("Imposte e ritenute non calcolate: l'attribuzione le mostra a zero.".to_string());

    Ok(PerformanceReport {
        from,
        to,
        base,
        start_value,
        end_value,
        net_flows,
        income,
        fees,
        twr: performance.twr,
        twr_annualized: performance.twr_annualized,
        mwr: performance.mwr,
        mwr_period: performance.mwr_period,
        net_return: performance.net_return,
        net_return_period: performance.net_return_period,
        inflation: performance.inflation,
        real_return: performance.real_return,
        cost_impact: performance.cost_impact,
        attribution: PerformanceAttribution {
            starting_value: start_value,
            ending_value: end_value,
            net_flows,
            price_effect,
            income,
            fx_effect: fx,
            costs: fees,
            taxes,
            residual,
        },
        benchmark,
        periods,
        rule: PERFORMANCE_RULE,
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, Lot, PricePoint, Security, SecurityKind};
    use cifra_store::Store;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// La performance del periodo legge valore iniziale e finale, flussi,
    /// proventi, costi e TWR dai dati dell'archivio, con attribuzione coerente.
    #[test]
    fn performance_reads_values_and_attribution_holds() {
        let mut store = Store::in_memory(SecretKey::from_bytes([51_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        store
            .insert_lot(&Lot::new(
                security.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(100),
                Currency::EUR,
                date(2025, 12, 31),
            ))
            .unwrap();
        for (month, value) in [(1, 100), (2, 110), (3, 121)] {
            store
                .upsert_price(&PricePoint {
                    security_id: security.id,
                    on: date(2026, month, 1),
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "manuale".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        let report =
            performance_report(&store, date(2026, 1, 1), date(2026, 3, 31), Currency::EUR).unwrap();

        assert_eq!(report.start_value.minor(), 100_000);
        assert_eq!(report.end_value.minor(), 121_000);
        assert_eq!(report.net_flows.minor(), 0);
        assert_eq!(report.income.minor(), 0);
        assert_eq!(report.attribution.fx_effect.minor(), 0);
        assert_eq!(report.attribution.price_effect.minor(), 21_000);
        assert_eq!(report.attribution.residual.minor(), 0);
        assert!(report.twr.is_some());
        assert!(report.rule.contains("effetto cambio"));
        assert!(report.missing.iter().any(|line| line.contains("indice")));
        assert_eq!(report.periods.len(), PERFORMANCE_PERIODS);
    }

    /// Periodo invertito rifiutato; senza benchmark lo scostamento è assente.
    #[test]
    fn performance_rejects_reversed_period_and_declares_benchmark() {
        let store = Store::in_memory(SecretKey::from_bytes([52_u8; 32])).unwrap();
        assert!(matches!(
            performance_report(&store, date(2026, 3, 31), date(2026, 1, 1), Currency::EUR),
            Err(PortfolioError::InvalidPeriod)
        ));
        let report =
            performance_report(&store, date(2026, 1, 1), date(2026, 3, 31), Currency::EUR).unwrap();
        assert!(report.benchmark.is_none());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(PERFORMANCE_NO_BENCHMARK)));
        assert!(report.missing.iter().any(|line| line.contains("Imposte")));
        assert_eq!(report.periods.len(), PERFORMANCE_PERIODS);
        assert!(report.periods.iter().all(|month| month.twr.is_none()));
    }
}
