//! Lotti e plus/minusvalenze (DOMAIN §5).
//!
//! Metodi: FIFO, LIFO, costo medio ponderato, lotto specifico. Il metodo
//! "fiscale" è un parametro delle regole per anno (ADR 0006), non una scelta
//! nascosta nel codice.

use chrono::NaiveDate;
use cifra_domain::CostMethod;
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use rust_decimal::Decimal;
use thiserror::Error;

/// Errore di calcolo sui lotti.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LotError {
    #[error("quantità non disponibile: richiesta {requested}, disponibile {available}")]
    InsufficientQuantity {
        requested: Decimal,
        available: Decimal,
    },
    #[error("quantità non valida")]
    InvalidQuantity,
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("indice del lotto non valido")]
    InvalidLot,
}

/// Lotto in posizione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotPosition {
    pub id: String,
    pub acquired_on: NaiveDate,
    pub qty: Decimal,
    pub unit_cost: Decimal,
}

impl LotPosition {
    pub fn new(
        id: impl Into<String>,
        acquired_on: NaiveDate,
        qty: Decimal,
        unit_cost: Decimal,
    ) -> Self {
        Self {
            id: id.into(),
            acquired_on,
            qty,
            unit_cost,
        }
    }
}

/// Quota di un lotto consumata dalla vendita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotSlice {
    pub lot_id: String,
    pub qty: Decimal,
    pub unit_cost: Decimal,
}

/// Esito di uno scarico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisposalOutcome {
    pub method: CostMethod,
    pub qty: Decimal,
    /// Costo fiscale, arrotondato **una sola volta** sul totale.
    pub cost: Money,
    pub proceeds: Money,
    /// Plusvalenza (positiva) o minusvalenza (negativa).
    pub gain: Money,
    pub slices: Vec<LotSlice>,
}

/// Ordina i lotti secondo il metodo (il lotto specifico è gestito a parte).
fn ordered(lots: &[LotPosition], method: CostMethod) -> Vec<LotPosition> {
    let mut sorted = lots.to_vec();
    match method {
        CostMethod::Fifo => {
            sorted.sort_by(|a, b| a.acquired_on.cmp(&b.acquired_on).then(a.id.cmp(&b.id)))
        }
        CostMethod::Lifo => {
            sorted.sort_by(|a, b| b.acquired_on.cmp(&a.acquired_on).then(b.id.cmp(&a.id)))
        }
        // Il costo medio e il lotto specifico consumano i lotti in ordine di
        // anzianità ma con costo ricalcolato / puntuale.
        CostMethod::Average | CostMethod::Specific => {
            sorted.sort_by(|a, b| a.acquired_on.cmp(&b.acquired_on).then(a.id.cmp(&b.id)))
        }
    }
    sorted
}

/// Scarica `qty` da un insieme di lotti con il metodo indicato.
/// `proceeds` è il ricavo netto delle commissioni.
pub fn dispose(
    lots: &[LotPosition],
    qty: Decimal,
    proceeds: Money,
    method: CostMethod,
) -> Result<DisposalOutcome, LotError> {
    if qty <= Decimal::ZERO {
        return Err(LotError::InvalidQuantity);
    }
    let available: Decimal = lots.iter().map(|lot| lot.qty).sum();
    if qty > available {
        return Err(LotError::InsufficientQuantity {
            requested: qty,
            available,
        });
    }

    let currency = proceeds.currency();
    let ordered_lots = ordered(lots, method);
    let mut remaining = qty;
    let mut slices = Vec::new();
    let mut cost_decimal = Decimal::ZERO;

    let average_cost = if method == CostMethod::Average {
        let total_qty: Decimal = lots.iter().map(|lot| lot.qty).sum();
        let total_cost: Decimal = lots.iter().map(|lot| lot.qty * lot.unit_cost).sum();
        if total_qty.is_zero() {
            Decimal::ZERO
        } else {
            total_cost / total_qty
        }
    } else {
        Decimal::ZERO
    };

    for lot in &ordered_lots {
        if remaining.is_zero() {
            break;
        }
        let take = remaining.min(lot.qty);
        if take.is_zero() {
            continue;
        }
        let unit_cost = if method == CostMethod::Average {
            average_cost
        } else {
            lot.unit_cost
        };
        cost_decimal += take * unit_cost;
        slices.push(LotSlice {
            lot_id: lot.id.clone(),
            qty: take,
            unit_cost,
        });
        remaining -= take;
    }

    // Una sola conversione in unità minori: nessun centesimo perso nei passaggi.
    let cost = Money::from_major(cost_decimal, currency, RoundingPolicy::HalfEven)?;
    let gain = proceeds.checked_sub(cost)?;
    Ok(DisposalOutcome {
        method,
        qty,
        cost,
        proceeds,
        gain,
        slices,
    })
}

/// Scarico "lotto specifico": l'utente indica quale lotto vendere.
pub fn dispose_specific(
    lots: &[LotPosition],
    lot_id: &str,
    qty: Decimal,
    proceeds: Money,
) -> Result<DisposalOutcome, LotError> {
    if qty <= Decimal::ZERO {
        return Err(LotError::InvalidQuantity);
    }
    let lot = lots
        .iter()
        .find(|lot| lot.id == lot_id)
        .ok_or(LotError::InvalidLot)?;
    if qty > lot.qty {
        return Err(LotError::InsufficientQuantity {
            requested: qty,
            available: lot.qty,
        });
    }
    let cost = Money::from_major(
        qty * lot.unit_cost,
        proceeds.currency(),
        RoundingPolicy::HalfEven,
    )?;
    let gain = proceeds.checked_sub(cost)?;
    Ok(DisposalOutcome {
        method: CostMethod::Specific,
        qty,
        cost,
        proceeds,
        gain,
        slices: vec![LotSlice {
            lot_id: lot.id.clone(),
            qty,
            unit_cost: lot.unit_cost,
        }],
    })
}

/// Posizione residua dopo uno scarico.
pub fn remaining_quantity(lots: &[LotPosition], outcome: &DisposalOutcome) -> Decimal {
    let mut total: Decimal = lots.iter().map(|lot| lot.qty).sum();
    total -= outcome.qty;
    total
}

/// Valore di mercato di una posizione: quantità × prezzo.
pub fn market_value(qty: Decimal, price: Decimal, currency: Currency) -> Result<Money, LotError> {
    Ok(Money::from_major(
        qty * price,
        currency,
        RoundingPolicy::HalfEven,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn lots() -> Vec<LotPosition> {
        vec![
            LotPosition::new(
                "L1",
                date(2025, 1, 10),
                Decimal::from(10),
                Decimal::from(100),
            ),
            LotPosition::new(
                "L2",
                date(2025, 6, 10),
                Decimal::from(10),
                Decimal::from(120),
            ),
        ]
    }

    #[test]
    fn golden_51_fifo_lifo_average() {
        let proceeds = Money::from_minor(195000, Currency::EUR);
        let fifo = dispose(&lots(), Decimal::from(15), proceeds, CostMethod::Fifo).unwrap();
        assert_eq!(fifo.cost.minor(), 160000);
        assert_eq!(fifo.gain.minor(), 35000);

        let lifo = dispose(&lots(), Decimal::from(15), proceeds, CostMethod::Lifo).unwrap();
        assert_eq!(lifo.cost.minor(), 170000);
        assert_eq!(lifo.gain.minor(), 25000);

        let average = dispose(&lots(), Decimal::from(15), proceeds, CostMethod::Average).unwrap();
        assert_eq!(average.cost.minor(), 165000);
        assert_eq!(average.gain.minor(), 30000);

        // Imposta sostitutiva di esempio al 26 % su 350,00 € = 91,00 €.
        let tax_minor = fifo.gain.minor() * 26 / 100;
        assert_eq!(tax_minor, 9100);
    }

    #[test]
    fn specific_lot_is_respected() {
        let outcome = dispose_specific(
            &lots(),
            "L2",
            Decimal::from(4),
            Money::from_minor(52000, Currency::EUR),
        )
        .unwrap();
        assert_eq!(outcome.cost.minor(), 48000);
        assert_eq!(outcome.gain.minor(), 4000);
        assert_eq!(outcome.slices[0].lot_id, "L2");
    }

    #[test]
    fn cannot_sell_more_than_available() {
        let error = dispose(
            &lots(),
            Decimal::from(21),
            Money::from_minor(1, Currency::EUR),
            CostMethod::Fifo,
        )
        .unwrap_err();
        assert!(matches!(error, LotError::InsufficientQuantity { .. }));
    }

    #[test]
    fn fractional_crypto_quantities_keep_18_decimals() {
        let lots = vec![LotPosition::new(
            "BTC",
            date(2025, 3, 1),
            Decimal::from_str("0.123456789012345678").unwrap(),
            Decimal::from_str("60000.00").unwrap(),
        )];
        let outcome = dispose(
            &lots,
            Decimal::from_str("0.023456789012345678").unwrap(),
            Money::from_minor(150000, Currency::EUR),
            CostMethod::Fifo,
        )
        .unwrap();
        assert!(outcome.cost.is_positive());
        assert_eq!(
            remaining_quantity(&lots, &outcome).to_string(),
            "0.100000000000000000"
        );
    }
}
