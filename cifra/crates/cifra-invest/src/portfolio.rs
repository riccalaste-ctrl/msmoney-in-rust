//! Portafoglio: posizioni, valore di mercato, P/L latente e pesi.
//!
//! Il valore di mercato usa il prezzo più recente **alla data** richiesta; se il
//! prezzo manca si usa il costo e la posizione lo dichiara (`priced = false`).

use chrono::NaiveDate;
use cifra_domain::{Period, SecurityKind};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::{SecurityMovement, Store, StoreError};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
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
    pub realized_gain: Money,
    /// None quando il capitale iniziale non è positivo: nessun valore inventato.
    pub return_rate: Option<Decimal>,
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
        let quantity = lot.qty_open_at(as_of, &disposals);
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
        entry.1 += quantity * lot.unit_cost;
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
/// acquisti (versamenti) e le vendite (prelievi) di titoli; dividendi, cedole e
/// commissioni restano fuori dal perimetro del solo portafoglio titoli.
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
    let mut realized = Money::zero(base);
    let mut flows = Vec::new();
    for movement in movements
        .iter()
        .filter(|movement| movement.on >= period.start)
    {
        let gross = movement_gross(movement)?;
        let flow = if movement.amount.minor() > 0 {
            gross
        } else {
            gross.checked_neg()?
        };
        let flow = to_base(store, flow, base, movement.on)?;
        net_flows = net_flows.checked_add(flow)?;
        flows.push(crate::returns::CashFlow::new(movement.on, flow));
        if movement.amount.minor() < 0 {
            let gain = gross.checked_add(movement.amount)?;
            realized = realized.checked_add(to_base(store, gain, base, movement.on)?)?;
        }
    }
    let return_rate = crate::returns::modified_dietz(
        start_summary.total_value,
        end_summary.total_value,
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
        realized_gain: realized,
        return_rate,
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
}
