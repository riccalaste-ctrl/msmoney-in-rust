//! Portafoglio: posizioni, valore di mercato, P/L latente e pesi.
//!
//! Il valore di mercato usa il prezzo più recente **alla data** richiesta; se il
//! prezzo manca si usa il costo e la posizione lo dichiara (`priced = false`).

use chrono::NaiveDate;
use cifra_domain::{Period, SecurityKind};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::{SecurityMovement, Store, StoreError};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Errori di costruzione del portafoglio.
#[derive(Debug, Error)]
pub enum PortfolioError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("cambio mancante {0}→{1} al {2}")]
    MissingFx(String, String, NaiveDate),
    #[error("benchmark non trovato")]
    BenchmarkNotFound,
    #[error("benchmark senza una quotazione entro il {0}")]
    BenchmarkMissingPoint(NaiveDate),
}

/// Posizione su uno strumento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub security_id: cifra_domain::SecurityId,
    pub name: String,
    pub kind: SecurityKind,
    pub currency: Currency,
    pub quantity: Decimal,
    pub average_cost: Decimal,
    pub cost: Money,
    pub price: Decimal,
    pub market_value: Money,
    pub unrealized_gain: Money,
    pub weight: Decimal,
    /// False se la valutazione usa il costo perché manca un prezzo.
    pub priced: bool,
    pub price_on: Option<NaiveDate>,
}

/// Riepilogo del portafoglio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioSummary {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub positions: Vec<Position>,
    pub total_value: Money,
    pub total_cost: Money,
    pub unrealized_gain: Money,
    pub realized_gain: Money,
}

/// Rendimento del portafoglio in un periodo, calcolato con Modified Dietz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodPerformance {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub start_value: Money,
    pub end_value: Money,
    /// Flussi esterni netti: acquisti positivi (versamenti), vendite negative.
    pub net_flows: Money,
    /// Dividendi e cedole collegati a strumenti, convertiti nella valuta base.
    pub income: Money,
    /// Commissioni delle operazioni titoli registrate nello stesso periodo.
    pub fees: Money,
    pub realized_gain: Money,
    /// None quando il capitale iniziale non è positivo: nessun valore inventato.
    pub return_rate: Option<Decimal>,
}

/// Confronto del portafoglio con un indice importato, replicato con gli
/// stessi flussi del portafoglio e valutato nella valuta base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkComparison {
    pub benchmark_id: uuid::Uuid,
    pub name: String,
    pub currency: Currency,
    pub benchmark_start_value: Money,
    pub benchmark_end_value: Money,
    pub benchmark_return: Option<Decimal>,
    pub portfolio: PeriodPerformance,
    pub difference: Option<Decimal>,
}

fn to_base(
    store: &Store,
    amount: Money,
    base: Currency,
    on: NaiveDate,
) -> Result<Money, PortfolioError> {
    if amount.currency() == base {
        return Ok(amount);
    }
    let rate = store.fx_at(amount.currency(), base, on)?.ok_or_else(|| {
        PortfolioError::MissingFx(
            amount.currency().code().to_string(),
            base.code().to_string(),
            on,
        )
    })?;
    Ok(cifra_domain::convert(
        amount,
        rate,
        base,
        RoundingPolicy::HalfEven,
    )?)
}

/// Ricavo lordo di un movimento titoli. Quantità e prezzo sono quelli
/// originali, quindi il valore non dipende dal metodo di scarico dei lotti.
fn movement_gross(movement: &SecurityMovement) -> Result<Money, PortfolioError> {
    Ok(Money::from_major(
        movement.quantity * movement.unit_price,
        movement.amount.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Plusvalenza/minusvalenza realizzata da vendite fino alla data, al lordo di
/// imposte e commissioni. Le commissioni sono una spesa separata.
fn realized_gain(store: &Store, as_of: NaiveDate, base: Currency) -> Result<Money, PortfolioError> {
    let mut total = Money::zero(base);
    for movement in store.security_movements(Some(as_of))? {
        if movement.amount.minor() >= 0 {
            continue;
        }
        let gain = movement_gross(&movement)?.checked_add(movement.amount)?;
        total = total.checked_add(to_base(store, gain, base, movement.on)?)?;
    }
    Ok(total)
}

/// Costruisce le posizioni raggruppando i lotti per strumento.
pub fn portfolio(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<PortfolioSummary, PortfolioError> {
    let securities = store.securities()?;
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;
    let mut by_security: BTreeMap<
        cifra_domain::SecurityId,
        (Decimal, Decimal, Currency, String, SecurityKind),
    > = BTreeMap::new();

    for lot in store.lots(None)? {
        if lot.acquired_on > as_of {
            continue;
        }
        let Some(security) = securities.iter().find(|item| item.id == lot.security_id) else {
            continue;
        };
        let quantity = lot.qty_open_at_with_events(as_of, &disposals, &splits, &transfers);
        if quantity <= Decimal::ZERO {
            continue;
        }
        let entry = by_security.entry(lot.security_id).or_insert_with(|| {
            (
                Decimal::ZERO,
                Decimal::ZERO,
                security.currency,
                security.name.clone(),
                security.kind,
            )
        });
        entry.0 += quantity;
        entry.1 += quantity * lot.unit_cost_at(as_of, &splits);
    }

    let mut positions = Vec::new();
    let mut total_value = Money::zero(base);
    let mut total_cost = Money::zero(base);

    for (security_id, (quantity, cost_decimal, currency, name, kind)) in by_security {
        if quantity.is_zero() {
            continue;
        }
        let latest = store.price_at(security_id, as_of)?;
        let (price, priced, price_on) = match &latest {
            Some(point) => (point.value, true, Some(point.on)),
            None => {
                let average = if quantity.is_zero() {
                    Decimal::ZERO
                } else {
                    cost_decimal / quantity
                };
                (average, false, None)
            }
        };
        let cost = Money::from_major(cost_decimal, currency, RoundingPolicy::HalfEven)?;
        let market_value = Money::from_major(
            quantity * price,
            latest
                .as_ref()
                .map(|point| point.currency)
                .unwrap_or(currency),
            RoundingPolicy::HalfEven,
        )?;
        let cost_base = to_base(store, cost, base, as_of)?;
        let value_base = to_base(store, market_value, base, as_of)?;
        let gain = value_base.checked_sub(cost_base)?;
        total_value = total_value.checked_add(value_base)?;
        total_cost = total_cost.checked_add(cost_base)?;
        positions.push(Position {
            security_id,
            name,
            kind,
            currency: market_value.currency(),
            quantity,
            average_cost: if quantity.is_zero() {
                Decimal::ZERO
            } else {
                cost_decimal / quantity
            },
            cost: cost_base,
            price,
            market_value: value_base,
            unrealized_gain: gain,
            weight: Decimal::ZERO,
            priced,
            price_on,
        });
    }

    for position in &mut positions {
        position.weight = if total_value.is_zero() {
            Decimal::ZERO
        } else {
            Decimal::from(position.market_value.minor()) / Decimal::from(total_value.minor())
        };
    }
    positions.sort_by_key(|item| std::cmp::Reverse(item.market_value.minor()));

    let unrealized_gain = total_value.checked_sub(total_cost)?;
    let realized_gain = realized_gain(store, as_of, base)?;
    Ok(PortfolioSummary {
        as_of,
        base,
        positions,
        total_value,
        total_cost,
        unrealized_gain,
        realized_gain,
    })
}

/// Rendimento del periodo con Modified Dietz. I flussi esterni sono gli
/// acquisti (versamenti) e le vendite (prelievi) di titoli, al netto delle
/// commissioni. I dividendi e le cedole collegati a strumenti sono aggiunti al
/// valore finale come proventi del periodo; le imposte restano fuori perché non
/// esiste ancora una regola fiscale verificata.
pub fn period_performance(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<PeriodPerformance, PortfolioError> {
    let start_before = period.start.pred_opt().unwrap_or(period.start);
    let start_summary = portfolio(store, start_before, base)?;
    let end_summary = portfolio(store, period.end, base)?;
    let movements = store.security_movements(Some(period.end))?;
    let mut net_flows = Money::zero(base);
    let mut fees = Money::zero(base);
    let mut realized = Money::zero(base);
    let mut flows = Vec::new();
    let mut fee_entries = BTreeSet::new();
    for movement in movements
        .iter()
        .filter(|movement| movement.on >= period.start)
    {
        let gross = movement_gross(movement)?;
        let fee = if movement.fees.minor() != 0 && fee_entries.insert(movement.entry_id) {
            movement.fees
        } else {
            Money::zero(movement.fees.currency())
        };
        if fee.minor() != 0 {
            let fee_base = to_base(store, fee, base, movement.on)?;
            fees = fees.checked_add(fee_base)?;
        }
        let flow = if movement.amount.minor() > 0 {
            gross.checked_add(fee)?
        } else {
            gross.checked_sub(fee)?
        };
        let flow = if movement.amount.minor() > 0 {
            to_base(store, flow, base, movement.on)?
        } else {
            to_base(store, flow, base, movement.on)?.checked_neg()?
        };
        net_flows = net_flows.checked_add(flow)?;
        flows.push(crate::returns::CashFlow::new(movement.on, flow));
        if movement.amount.minor() < 0 {
            let gain = gross.checked_add(movement.amount)?;
            realized = realized.checked_add(to_base(store, gain, base, movement.on)?)?;
        }
    }
    let mut income = Money::zero(base);
    for event in store.income_events(period.start, period.end, None)? {
        if event.security_id.is_none() {
            continue;
        }
        income = income.checked_add(to_base(store, event.gross, base, event.paid_on)?)?;
    }
    let adjusted_end = end_summary.total_value.checked_add(income)?;
    let return_rate = crate::returns::modified_dietz(
        start_summary.total_value,
        adjusted_end,
        &flows,
        start_before,
        period.end,
    )
    .ok();
    Ok(PeriodPerformance {
        start: period.start,
        end: period.end,
        start_value: start_summary.total_value,
        end_value: end_summary.total_value,
        net_flows,
        income,
        fees,
        realized_gain: realized,
        return_rate,
    })
}

fn benchmark_price(
    store: &Store,
    benchmark: &cifra_store::Benchmark,
    on: NaiveDate,
    base: Currency,
) -> Result<Decimal, PortfolioError> {
    let point = store
        .benchmark_point_at(benchmark.id, on)?
        .ok_or(PortfolioError::BenchmarkMissingPoint(on))?;
    let price = Money::from_major(point.value, benchmark.currency, RoundingPolicy::HalfEven)?;
    Ok(to_base(store, price, base, point.on)?.to_decimal())
}

/// Confronta il rendimento del portafoglio con un benchmark importato.
///
/// Il benchmark parte dallo stesso capitale del portafoglio e riceve gli
/// stessi acquisti/vendite alle stesse date; i proventi non sono reinvestiti
/// perché non sono movimenti titoli. Le quotazioni sono convertite nella
/// valuta base alla data del punto usato, con cambio esplicito.
pub fn benchmark_comparison(
    store: &Store,
    benchmark_id: uuid::Uuid,
    period: Period,
    base: Currency,
) -> Result<BenchmarkComparison, PortfolioError> {
    let benchmark = store
        .benchmark(benchmark_id)?
        .ok_or(PortfolioError::BenchmarkNotFound)?;
    let portfolio = period_performance(store, period, base)?;
    let start_before = period.start.pred_opt().unwrap_or(period.start);
    let start_price = benchmark_price(store, &benchmark, start_before, base)?;
    let end_price = benchmark_price(store, &benchmark, period.end, base)?;
    let mut units = if start_price.is_zero() {
        Decimal::ZERO
    } else {
        portfolio.start_value.to_decimal() / start_price
    };
    let mut flows = Vec::new();
    for movement in store.security_movements(Some(period.end))? {
        if movement.on < period.start {
            continue;
        }
        let gross = movement_gross(&movement)?;
        let flow = if movement.amount.minor() > 0 {
            gross
        } else {
            gross.checked_neg()?
        };
        let flow = to_base(store, flow, base, movement.on)?;
        let price = benchmark_price(store, &benchmark, movement.on, base)?;
        if !price.is_zero() {
            units += flow.to_decimal() / price;
        }
        flows.push(crate::returns::CashFlow::new(movement.on, flow));
    }
    let benchmark_end_value = Money::from_major(units * end_price, base, RoundingPolicy::HalfEven)?;
    let benchmark_return = crate::returns::modified_dietz(
        portfolio.start_value,
        benchmark_end_value,
        &flows,
        start_before,
        period.end,
    )
    .ok();
    let difference = match (portfolio.return_rate, benchmark_return) {
        (Some(portfolio), Some(benchmark)) => Some(portfolio - benchmark),
        _ => None,
    };
    Ok(BenchmarkComparison {
        benchmark_id,
        name: benchmark.name,
        currency: benchmark.currency,
        benchmark_start_value: portfolio.start_value,
        benchmark_end_value,
        benchmark_return,
        portfolio,
        difference,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, EntryId, EntrySource, EntryStatus, JournalEntry, Lot, Posting,
        Security,
    };
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn positions_use_market_price_and_cost() {
        let mut store = Store::in_memory(SecretKey::from_bytes([5_u8; 32])).unwrap();
        let account = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&account).unwrap();
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut lot = Lot::new(
            security.id,
            account.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 1, 10),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 1, 1),
                value: Decimal::from_str("120").unwrap(),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();

        let summary = portfolio(&store, date(2026, 1, 1), Currency::EUR).unwrap();
        assert_eq!(summary.positions.len(), 1);
        assert_eq!(summary.total_value.minor(), 120000);
        assert_eq!(summary.total_cost.minor(), 100000);
        assert_eq!(summary.unrealized_gain.minor(), 20000);
        assert!(summary.positions[0].priced);
        assert_eq!(summary.positions[0].weight, Decimal::ONE);
    }

    fn entry(date: NaiveDate, memo: &str, mut postings: Vec<Posting>) -> JournalEntry {
        let id = EntryId::new();
        for posting in &mut postings {
            posting.entry_id = id;
        }
        JournalEntry {
            id,
            booked_on: date,
            value_on: date,
            payee_id: None,
            memo: memo.into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings,
        }
    }

    #[test]
    fn realized_gain_uses_sale_proceeds_and_cost_basis() {
        let mut store = Store::in_memory(SecretKey::from_bytes([6_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let income = Account::new(
            AccountKind::Income,
            "Entrate",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        store.insert_account(&income).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        let buy = entry(
            date(2026, 1, 10),
            "Acquisto",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(100_000, Currency::EUR),
                )
                .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-100_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&buy).unwrap();

        let sell = entry(
            date(2026, 2, 10),
            "Vendita",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(-40_000, Currency::EUR),
                )
                .with_security(Decimal::from(4), Decimal::from(150), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(60_000, Currency::EUR),
                ),
                Posting::new(
                    EntryId::new(),
                    income.id,
                    Money::from_minor(-20_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&sell).unwrap();

        let summary = portfolio(&store, date(2026, 12, 31), Currency::EUR).unwrap();
        assert_eq!(summary.realized_gain.minor(), 20_000);
        assert!(summary.positions.is_empty());
    }

    #[test]
    fn period_performance_uses_modified_dietz_with_purchases() {
        let mut store = Store::in_memory(SecretKey::from_bytes([8_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        let mut first = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        first.fees = Money::zero(Currency::EUR);
        store.insert_lot(&first).unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 11, 30),
                value: Decimal::from(100),
                currency: Currency::EUR,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 12, 31),
                value: Decimal::from(120),
                currency: Currency::EUR,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();

        let buy_id = EntryId::new();
        let buy = JournalEntry {
            id: buy_id,
            booked_on: date(2026, 12, 15),
            value_on: date(2026, 12, 15),
            payee_id: None,
            memo: "Acquisto".into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings: vec![
                Posting::new(buy_id, broker.id, Money::from_minor(100_000, Currency::EUR))
                    .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(buy_id, cash.id, Money::from_minor(-100_000, Currency::EUR)),
            ],
        };
        store.insert_entry(&buy).unwrap();
        let mut second = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 12, 15),
        );
        second.fees = Money::zero(Currency::EUR);
        store.insert_lot(&second).unwrap();

        let period = Period::new(date(2026, 12, 1), date(2026, 12, 31)).unwrap();
        let performance = period_performance(&store, period, Currency::EUR).unwrap();
        assert_eq!(performance.start_value.minor(), 100_000);
        assert_eq!(performance.end_value.minor(), 240_000);
        assert_eq!(performance.net_flows.minor(), 100_000);
        assert_eq!(performance.realized_gain.minor(), 0);
        let rate = performance.return_rate.unwrap();
        assert!(rate > Decimal::from_str("0.26").unwrap());
        assert!(rate < Decimal::from_str("0.27").unwrap());
    }

    fn benchmark_store() -> (Store, uuid::Uuid) {
        let mut store = Store::in_memory(SecretKey::from_bytes([9_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 1),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();
        for (on, value) in [(date(2025, 12, 31), 100), (date(2026, 1, 31), 110)] {
            store
                .upsert_price(&cifra_domain::PricePoint {
                    security_id: security.id,
                    on,
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        let id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id,
                name: "Indice test".into(),
                currency: Currency::EUR,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(200),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(210),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        (store, id)
    }

    #[test]
    fn benchmark_replicates_flows_and_compares_returns() {
        let (store, benchmark_id) = benchmark_store();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, benchmark_id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.portfolio.start_value.minor(), 100_000);
        assert_eq!(comparison.portfolio.end_value.minor(), 110_000);
        assert_eq!(comparison.benchmark_start_value.minor(), 100_000);
        assert_eq!(comparison.benchmark_end_value.minor(), 105_000);
        assert_eq!(
            comparison.portfolio.return_rate.unwrap(),
            Decimal::from_str("0.1").unwrap()
        );
        assert_eq!(
            comparison.benchmark_return.unwrap(),
            Decimal::from_str("0.05").unwrap()
        );
        assert_eq!(
            comparison.difference.unwrap(),
            Decimal::from_str("0.05").unwrap()
        );
    }

    #[test]
    fn benchmark_with_short_history_is_an_explicit_error() {
        let (mut store, benchmark_id) = benchmark_store();
        store
            .replace_benchmark_points(
                benchmark_id,
                &[cifra_store::BenchmarkPoint {
                    on: date(2026, 1, 31),
                    value: Decimal::from(210),
                    source: "CSV".into(),
                    fetched_at: None,
                }],
            )
            .unwrap();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let error = benchmark_comparison(&store, benchmark_id, period, Currency::EUR).unwrap_err();
        assert!(matches!(
            error,
            PortfolioError::BenchmarkMissingPoint(on) if on == date(2025, 12, 31)
        ));
    }

    #[test]
    fn benchmark_converts_a_foreign_currency_at_the_point_date() {
        let (mut store, _) = benchmark_store();
        let benchmark_id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id: benchmark_id,
                name: "Indice test USD".into(),
                currency: Currency::USD,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                benchmark_id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(100),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(110),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        for on in [date(2025, 12, 31), date(2026, 1, 31)] {
            store
                .upsert_fx(&cifra_domain::FxPoint {
                    on,
                    base: Currency::USD,
                    quote: Currency::EUR,
                    value: Decimal::from_str("0.9").unwrap(),
                    source: "test".into(),
                })
                .unwrap();
        }
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, benchmark_id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.benchmark_start_value.minor(), 100_000);
        assert_eq!(comparison.benchmark_end_value.minor(), 110_000);
    }

    #[test]
    fn benchmark_replicates_the_portfolio_flows_at_their_dates() {
        let mut store = Store::in_memory(SecretKey::from_bytes([11_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut first = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 1),
        );
        first.fees = Money::zero(Currency::EUR);
        store.insert_lot(&first).unwrap();
        for (on, value) in [
            (date(2025, 12, 31), 100),
            (date(2026, 1, 15), 100),
            (date(2026, 1, 31), 120),
        ] {
            store
                .upsert_price(&cifra_domain::PricePoint {
                    security_id: security.id,
                    on,
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        let buy = entry(
            date(2026, 1, 15),
            "Acquisto",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(100_000, Currency::EUR),
                )
                .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-100_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&buy).unwrap();
        let mut second = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 15),
        );
        second.fees = Money::zero(Currency::EUR);
        store.insert_lot(&second).unwrap();

        let id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id,
                name: "Indice flussi".into(),
                currency: Currency::EUR,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(200),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 15),
                        value: Decimal::from(200),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(250),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.portfolio.net_flows.minor(), 100_000);
        assert_eq!(comparison.portfolio.end_value.minor(), 240_000);
        assert_eq!(comparison.benchmark_end_value.minor(), 250_000);
        assert!(comparison.benchmark_return.unwrap() > comparison.portfolio.return_rate.unwrap());
        assert!(comparison.difference.unwrap() < Decimal::ZERO);
    }

    #[test]
    fn benchmark_on_an_empty_portfolio_has_no_invented_return() {
        let mut store = Store::in_memory(SecretKey::from_bytes([10_u8; 32])).unwrap();
        let id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id,
                name: "Indice vuoto".into(),
                currency: Currency::EUR,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(100),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(110),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.benchmark_start_value.minor(), 0);
        assert_eq!(comparison.benchmark_end_value.minor(), 0);
        assert_eq!(comparison.benchmark_return, None);
        assert_eq!(comparison.difference, None);
    }
}
