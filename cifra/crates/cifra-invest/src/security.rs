//! Scheda di un singolo strumento: identità, posizione, lotti, contributi,
//! movimenti, proventi e storico prezzi.
//!
//! I numeri sono quelli del motore: la posizione viene dallo stesso riepilogo
//! del portafoglio, il realizzato è per lotto (ricavo meno costo dei lotti
//! scaricati), i proventi dagli eventi datati, i prezzi dall'archivio.

use chrono::NaiveDate;
use cifra_domain::{IncomeEventKind, SecurityId, SecurityKind};
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::Store;
use rust_decimal::Decimal;

use super::portfolio::{portfolio, to_base, PortfolioError};

/// Ultimi prezzi mostrati nella scheda.
pub const SECURITY_CARD_PRICES: usize = 12;

/// Regola della scheda, mostrata a margine.
pub const SECURITY_CARD_RULE: &str = "Valore all'ultimo prezzo disponibile alla data, costo al PMC del conto quando presente e al costo dei lotti altrimenti. Il realizzato è per lotto (ricavo meno costo dei lotti scaricati), al lordo di imposte e commissioni: è la stessa definizione dichiarata nel registro del portafoglio. I contributi sommano latente, realizzato e proventi incassati: non sono un rendimento di periodo. Acquisti, vendite, dividendi e cedole vengono dai lotti, dagli scarichi e dai proventi registrati; split e trasferimenti dai lotti. Nessun valore è calcolato nell'interfaccia.";

/// Anagrafica dello strumento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCardSecurity {
    pub id: SecurityId,
    pub name: String,
    pub kind: SecurityKind,
    pub ticker: Option<String>,
    pub isin: Option<String>,
    pub currency: Currency,
    pub ter: Option<Decimal>,
}

/// Posizione alla data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCardPosition {
    pub quantity: Decimal,
    pub average_cost: Decimal,
    pub price: Decimal,
    pub price_on: Option<NaiveDate>,
    pub priced: bool,
    pub cost: Money,
    pub market_value: Money,
    pub unrealized_gain: Money,
    pub weight: Decimal,
}

/// Contributi della posizione: latente, realizzato per lotto e proventi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCardContributions {
    pub unrealized_gain: Money,
    pub realized_gain: Money,
    pub income: Money,
    pub total: Money,
}

/// Un lotto, aperto o chiuso, con il suo realizzato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCardLot {
    pub id: String,
    pub account: String,
    pub acquired_on: NaiveDate,
    pub quantity_open: Decimal,
    pub quantity_disposed: Decimal,
    pub unit_cost: Decimal,
    pub cost_currency: Currency,
    pub cost: Money,
    pub market_value: Money,
    pub unrealized_gain: Money,
    pub realized_gain: Money,
    /// `open` o `closed`: deciso dalla quantità aperta alla data.
    pub status: String,
}

/// Un movimento ricostruito dai dati dello strumento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCardMovement {
    pub on: NaiveDate,
    /// `buy`, `sell`, `dividend`, `coupon`, `split`, `transfer`, `income`.
    pub kind: String,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    pub amount: Money,
    pub memo: String,
}

/// Un prezzo datato dello strumento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCardPrice {
    pub on: NaiveDate,
    pub value: Decimal,
}

/// La scheda completa di uno strumento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityCard {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub security: SecurityCardSecurity,
    pub position: SecurityCardPosition,
    pub contributions: SecurityCardContributions,
    pub lots: Vec<SecurityCardLot>,
    pub movements: Vec<SecurityCardMovement>,
    pub prices: Vec<SecurityCardPrice>,
    pub rule: &'static str,
    /// Dati assenti, dichiarati invece di lasciare sezioni mute.
    pub missing: Vec<String>,
}

fn to_money(
    value: Decimal,
    currency: Currency,
    store: &Store,
    base: Currency,
    on: NaiveDate,
) -> Result<Money, PortfolioError> {
    let money = Money::from_major(value, currency, RoundingPolicy::HalfEven)?;
    to_base(store, money, base, on)
}

/// Costruisce la scheda. `None` se lo strumento non esiste nell'anagrafica.
pub fn security_card(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    security_id: SecurityId,
) -> Result<Option<SecurityCard>, PortfolioError> {
    let Some(security) = store.security(security_id)? else {
        return Ok(None);
    };
    let summary = portfolio(store, as_of, base)?;
    let position = summary
        .positions
        .iter()
        .find(|item| item.security_id == security_id);
    let accounts = store.accounts()?;
    let lots = store.lots(Some(security_id))?;
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;
    let latest = store.price_at(security_id, as_of)?;

    let quantity = position.map(|item| item.quantity).unwrap_or(Decimal::ZERO);
    let price = position
        .map(|item| item.price)
        .or_else(|| latest.as_ref().map(|point| point.value))
        .unwrap_or(Decimal::ZERO);
    let price_on = position
        .and_then(|item| item.price_on)
        .or_else(|| latest.as_ref().map(|point| point.on));
    let priced = position.map(|item| item.priced).unwrap_or(latest.is_some());
    let weight = position.map(|item| item.weight).unwrap_or(Decimal::ZERO);
    let cost = position
        .map(|item| item.cost)
        .unwrap_or_else(|| Money::zero(base));
    let market_value = position
        .map(|item| item.market_value)
        .unwrap_or_else(|| Money::zero(base));
    let unrealized_gain = position
        .map(|item| item.unrealized_gain)
        .unwrap_or_else(|| Money::zero(base));

    let lot_ids: Vec<_> = lots.iter().map(|lot| lot.id).collect();
    let mut realized_total = Money::zero(base);
    let mut lot_rows: Vec<SecurityCardLot> = Vec::new();
    let mut movements: Vec<SecurityCardMovement> = Vec::new();

    for lot in &lots {
        if lot.acquired_on > as_of {
            continue;
        }
        let open = lot.qty_open_at_with_events(as_of, &disposals, &splits, &transfers);
        let disposed: Decimal = disposals
            .iter()
            .filter(|item| item.lot_id == lot.id && item.disposed_on <= as_of)
            .map(|item| item.qty)
            .sum();
        let unit_cost = lot.unit_cost_at(as_of, &splits);
        let lot_cost = to_money(open * unit_cost, lot.cost_currency, store, base, as_of)?;
        let lot_value = to_money(open * price, security.currency, store, base, as_of)?;
        let mut lot_realized = Money::zero(base);
        for disposal in disposals
            .iter()
            .filter(|item| item.lot_id == lot.id && item.disposed_on <= as_of)
        {
            let basis = Money::from_major(
                disposal.qty * lot.unit_cost_at(disposal.disposed_on, &splits),
                disposal.proceeds.currency(),
                RoundingPolicy::HalfEven,
            )?;
            lot_realized = lot_realized.checked_add(to_base(
                store,
                disposal.proceeds.checked_sub(basis)?,
                base,
                disposal.disposed_on,
            )?)?;
            movements.push(SecurityCardMovement {
                on: disposal.disposed_on,
                kind: "sell".into(),
                quantity: Some(disposal.qty),
                unit_price: None,
                amount: disposal.proceeds,
                memo: String::new(),
            });
        }
        realized_total = realized_total.checked_add(lot_realized)?;
        lot_rows.push(SecurityCardLot {
            id: lot.id.to_string(),
            account: accounts
                .iter()
                .find(|item| item.id == lot.account_id)
                .map(|item| item.name.clone())
                .unwrap_or_default(),
            acquired_on: lot.acquired_on,
            quantity_open: open,
            quantity_disposed: disposed,
            unit_cost,
            cost_currency: lot.cost_currency,
            cost: lot_cost,
            market_value: lot_value,
            unrealized_gain: lot_value.checked_sub(lot_cost)?,
            realized_gain: lot_realized,
            status: if open > Decimal::ZERO {
                "open".into()
            } else {
                "closed".into()
            },
        });
        movements.push(SecurityCardMovement {
            on: lot.acquired_on,
            kind: "buy".into(),
            quantity: Some(lot.qty_open),
            unit_price: Some(lot.unit_cost),
            amount: Money::from_major(
                lot.qty_open * lot.unit_cost,
                lot.cost_currency,
                RoundingPolicy::HalfEven,
            )?,
            memo: String::new(),
        });
    }
    lot_rows.sort_by_key(|lot| std::cmp::Reverse(lot.acquired_on));

    let income_events = store.income_events(
        NaiveDate::from_ymd_opt(1900, 1, 1).expect("data valida"),
        as_of,
        Some(security_id),
    )?;
    let mut income_total = Money::zero(base);
    for event in &income_events {
        income_total =
            income_total.checked_add(to_base(store, event.gross, base, event.paid_on)?)?;
        movements.push(SecurityCardMovement {
            on: event.paid_on,
            kind: match event.kind {
                IncomeEventKind::Dividend => "dividend",
                IncomeEventKind::Coupon => "coupon",
                _ => "income",
            }
            .into(),
            quantity: None,
            unit_price: None,
            amount: event.gross,
            memo: event.memo.clone(),
        });
    }

    for split in splits
        .iter()
        .filter(|item| lot_ids.contains(&item.lot_id) && item.on <= as_of)
    {
        movements.push(SecurityCardMovement {
            on: split.on,
            kind: "split".into(),
            quantity: None,
            unit_price: None,
            amount: Money::zero(security.currency),
            memo: String::new(),
        });
    }
    for transfer in transfers
        .iter()
        .filter(|item| lot_ids.contains(&item.to_lot_id) && item.on <= as_of)
    {
        movements.push(SecurityCardMovement {
            on: transfer.on,
            kind: "transfer".into(),
            quantity: Some(transfer.qty),
            unit_price: None,
            amount: Money::zero(security.currency),
            memo: String::new(),
        });
    }
    movements.sort_by_key(|item| std::cmp::Reverse((item.on, item.kind.clone())));

    let mut prices: Vec<SecurityCardPrice> = store
        .prices_for(security_id)?
        .into_iter()
        .filter(|point| point.on <= as_of)
        .map(|point| SecurityCardPrice {
            on: point.on,
            value: point.value,
        })
        .collect();
    prices.sort_by_key(|point| std::cmp::Reverse(point.on));
    prices.truncate(SECURITY_CARD_PRICES);

    let mut missing = Vec::new();
    if lots.is_empty() {
        missing.push("Nessun lotto registrato per questo strumento.".to_string());
    }
    if quantity.is_zero() {
        missing.push("Nessuna quota aperta alla data.".to_string());
    }
    if prices.is_empty() {
        missing.push("Nessun prezzo registrato: nessuna valorizzazione di mercato.".to_string());
    }
    if income_events.is_empty() {
        missing.push("Nessun dividendo o cedola registrato.".to_string());
    }
    if movements.is_empty() {
        missing.push("Nessun movimento registrato.".to_string());
    }

    let contributions = SecurityCardContributions {
        unrealized_gain,
        realized_gain: realized_total,
        income: income_total,
        total: unrealized_gain
            .checked_add(realized_total)?
            .checked_add(income_total)?,
    };

    Ok(Some(SecurityCard {
        as_of,
        base,
        security: SecurityCardSecurity {
            id: security.id,
            name: security.name,
            kind: security.kind,
            ticker: security.ticker,
            isin: security.isin,
            currency: security.currency,
            ter: security.ter,
        },
        position: SecurityCardPosition {
            quantity,
            average_cost: position
                .map(|item| item.average_cost)
                .unwrap_or(Decimal::ZERO),
            price,
            price_on,
            priced,
            cost,
            market_value,
            unrealized_gain,
            weight,
        },
        contributions,
        lots: lot_rows,
        movements,
        prices,
        rule: SECURITY_CARD_RULE,
        missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, CostMethod, IncomeEvent, IncomeEventKind, Lot, LotDisposal,
        PricePoint, Security,
    };
    use cifra_store::Store;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn card_store() -> (Store, SecurityId) {
        let mut store = Store::in_memory(SecretKey::from_bytes([31_u8; 32])).unwrap();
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
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_lot(&lot).unwrap();
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                qty: Decimal::from(4),
                proceeds: Money::from_minor(48_000, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 2, 1),
            })
            .unwrap();
        store
            .upsert_price(&PricePoint {
                security_id: security.id,
                on: date(2026, 2, 10),
                value: Decimal::from(120),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();
        store
            .insert_income_event(&IncomeEvent {
                id: uuid::Uuid::now_v7(),
                security_id: Some(security.id),
                account_id: cash.id,
                entry_id: None,
                kind: IncomeEventKind::Dividend,
                paid_on: date(2026, 2, 5),
                gross: Money::from_minor(5_000, Currency::EUR),
                memo: "Dividendo".into(),
            })
            .unwrap();
        (store, security.id)
    }

    /// La scheda legge posizione, lotti, realizzato per lotto, proventi,
    /// movimenti e prezzi dall'archivio, con la stessa definizione del registro.
    #[test]
    fn card_reads_position_lots_income_and_prices() {
        let (store, id) = card_store();
        let card = security_card(&store, date(2026, 2, 15), Currency::EUR, id)
            .unwrap()
            .unwrap();

        assert_eq!(card.security.name, "ETF mondo");
        assert_eq!(card.position.quantity, Decimal::from(6));
        assert_eq!(card.position.price, Decimal::from(120));
        assert_eq!(card.position.price_on, Some(date(2026, 2, 10)));
        assert!(card.position.priced);
        assert_eq!(card.position.market_value.minor(), 72_000);
        assert_eq!(card.position.cost.minor(), 60_000);
        assert_eq!(card.position.unrealized_gain.minor(), 12_000);
        assert_eq!(card.position.weight, Decimal::ONE);

        assert_eq!(card.lots.len(), 1);
        let lot = &card.lots[0];
        assert_eq!(lot.status, "open");
        assert_eq!(lot.quantity_open, Decimal::from(6));
        assert_eq!(lot.quantity_disposed, Decimal::from(4));
        assert_eq!(lot.realized_gain.minor(), 8_000);
        assert_eq!(lot.unrealized_gain.minor(), 12_000);

        assert_eq!(card.contributions.unrealized_gain.minor(), 12_000);
        assert_eq!(card.contributions.realized_gain.minor(), 8_000);
        assert_eq!(card.contributions.income.minor(), 5_000);
        assert_eq!(card.contributions.total.minor(), 25_000);

        let kinds: Vec<&str> = card
            .movements
            .iter()
            .map(|item| item.kind.as_str())
            .collect();
        assert!(kinds.contains(&"buy"));
        assert!(kinds.contains(&"sell"));
        assert!(kinds.contains(&"dividend"));
        assert_eq!(card.movements.first().unwrap().on, date(2026, 2, 5));

        assert_eq!(card.prices.len(), 1);
        assert_eq!(card.prices[0].value, Decimal::from(120));
        assert!(card.missing.is_empty());
        assert!(card.rule.contains("per lotto"));
    }

    /// Senza lotti né prezzi la scheda dichiara cosa manca invece di inventare.
    #[test]
    fn card_declares_missing_lots_prices_and_income() {
        let mut store = Store::in_memory(SecretKey::from_bytes([32_u8; 32])).unwrap();
        let security = Security::new("Strumento nuovo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        let card = security_card(&store, date(2026, 2, 15), Currency::EUR, security.id)
            .unwrap()
            .unwrap();
        assert_eq!(card.lots.len(), 0);
        assert_eq!(card.position.quantity, Decimal::ZERO);
        assert!(card.missing.iter().any(|line| line.contains("lotto")));
        assert!(card
            .missing
            .iter()
            .any(|line| line.contains("quota aperta")));
        assert!(card.missing.iter().any(|line| line.contains("prezzo")));
        assert!(card.missing.iter().any(|line| line.contains("dividendo")));

        assert!(
            security_card(&store, date(2026, 2, 15), Currency::EUR, SecurityId::new())
                .unwrap()
                .is_none()
        );
    }
}
