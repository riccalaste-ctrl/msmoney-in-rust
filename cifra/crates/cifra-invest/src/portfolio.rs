//! Portafoglio: posizioni, valore di mercato, P/L latente e pesi.
//!
//! Il valore di mercato usa il prezzo più recente **alla data** richiesta; se il
//! prezzo manca si usa il costo e la posizione lo dichiara (`priced = false`).

use chrono::NaiveDate;
use cifra_domain::SecurityKind;
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::{Store, StoreError};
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
    Ok(PortfolioSummary {
        as_of,
        base,
        positions,
        total_value,
        total_cost,
        unrealized_gain,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, Lot, Security};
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
}
