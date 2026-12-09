//! Registro dei lotti: lotti aperti e chiusi, costo fiscale per lotto,
//! plus/minus realizzato e latente, metodo registrato sugli scarichi.
//!
//! I numeri sono quelli del motore: costo e valore dei lotti aperti sono
//! convertiti nella valuta base alla data di valutazione, il realizzato al
//! giorno dello scarico, con la stessa definizione della scheda strumento.

use chrono::NaiveDate;
use cifra_domain::{AccountId, CostMethod, SecurityId};
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::Store;
use rust_decimal::Decimal;

use super::portfolio::{portfolio, to_base, PortfolioError};

/// Lotti mostrati al massimo dal registro.
pub const LOTS_LIMIT: usize = 500;

/// Regola del registro, mostrata nella barra di stato.
pub const LOTS_RULE: &str = "Lotti ricostruiti dai dati dello strumento: quantità aperta e scaricata alla data, costo unitario rettificato dagli split, costo e valore convertiti nella valuta base alla data di valutazione, realizzato (ricavo meno costo del lotto scaricato) convertito al giorno dello scarico, al lordo di imposte e commissioni. Senza prezzo il lotto aperto è valutato al costo. Il metodo è quello registrato sugli scarichi del lotto: FIFO, LIFO, costo medio o lotto specifico; per i lotti aperti non c'è ancora un metodo e la scelta del metodo fiscale dipende dalle regole dell'anno, non da questa pagina. I totali sommano tutti i lotti che corrispondono ai filtri, anche oltre le righe mostrate. Nessun valore è calcolato nell'interfaccia.";

pub const LOTS_EMPTY_ARCHIVE: &str = "Nessun lotto registrato nell'archivio.";
pub const LOTS_EMPTY_FILTERS: &str = "Nessun lotto corrisponde ai filtri scelti.";

/// Una scelta dei filtri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotOption {
    pub id: String,
    pub label: String,
}

/// Filtri del registro dei lotti.
#[derive(Debug, Clone, Default)]
pub struct LotsFilter {
    /// `open` o `closed`.
    pub status: Option<String>,
    pub account_id: Option<AccountId>,
    pub security_id: Option<SecurityId>,
}

/// Un lotto, aperto o chiuso, con costo e plus/minus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotRow {
    pub id: String,
    pub security_id: SecurityId,
    pub security_name: String,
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
    /// `fifo`, `lifo`, `average`, `specific`, vuoto se nessuno scarico.
    pub method: String,
    pub method_label: String,
    /// `open` o `closed`: deciso dalla quantità aperta alla data.
    pub status: String,
    /// Falso quando il lotto aperto non ha un prezzo e vale al costo.
    pub priced: bool,
}

/// Registro dei lotti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotsRegister {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub rows: Vec<LotRow>,
    pub accounts: Vec<LotOption>,
    pub securities: Vec<LotOption>,
    pub matching: usize,
    pub limit: usize,
    pub truncated: bool,
    pub open_count: usize,
    pub closed_count: usize,
    pub open_cost: Money,
    pub open_value: Money,
    pub unrealized_gain: Money,
    pub realized_gain: Money,
    pub empty: Option<String>,
    pub rule: &'static str,
    /// Dati assenti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
}

fn option(id: String, label: String) -> LotOption {
    LotOption { id, label }
}

fn method_code(method: CostMethod) -> &'static str {
    match method {
        CostMethod::Fifo => "fifo",
        CostMethod::Lifo => "lifo",
        CostMethod::Average => "average",
        CostMethod::Specific => "specific",
    }
}

fn method_label(method: CostMethod) -> &'static str {
    match method {
        CostMethod::Fifo => "FIFO",
        CostMethod::Lifo => "LIFO",
        CostMethod::Average => "Costo medio",
        CostMethod::Specific => "Lotto specifico",
    }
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

/// Costruisce il registro dei lotti alla data.
pub fn lots_register(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    filter: &LotsFilter,
) -> Result<LotsRegister, PortfolioError> {
    let summary = portfolio(store, as_of, base)?;
    let accounts = store.accounts()?;
    let lots = store.lots(None)?;
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;

    let mut rows: Vec<LotRow> = Vec::new();
    for lot in &lots {
        if lot.acquired_on > as_of {
            continue;
        }
        if filter
            .account_id
            .is_some_and(|account| account != lot.account_id)
        {
            continue;
        }
        if filter
            .security_id
            .is_some_and(|security| security != lot.security_id)
        {
            continue;
        }
        let Some(security) = store.security(lot.security_id)? else {
            continue;
        };
        let position = summary
            .positions
            .iter()
            .find(|item| item.security_id == lot.security_id);
        let open = lot.qty_open_at_with_events(as_of, &disposals, &splits, &transfers);
        let disposed: Decimal = disposals
            .iter()
            .filter(|item| item.lot_id == lot.id && item.disposed_on <= as_of)
            .map(|item| item.qty)
            .sum();
        let status = if open > Decimal::ZERO {
            "open"
        } else {
            "closed"
        };
        if filter
            .status
            .as_deref()
            .is_some_and(|value| value != status)
        {
            continue;
        }
        let unit_cost = lot.unit_cost_at(as_of, &splits);
        let price = position.map(|item| item.price);
        let priced = position.map(|item| item.priced).unwrap_or(false);
        let cost = to_money(open * unit_cost, lot.cost_currency, store, base, as_of)?;
        let market_value = if priced {
            to_money(
                open * price.unwrap_or(Decimal::ZERO),
                security.currency,
                store,
                base,
                as_of,
            )?
        } else {
            cost
        };
        let mut realized = Money::zero(base);
        let mut methods: Vec<CostMethod> = Vec::new();
        for disposal in disposals
            .iter()
            .filter(|item| item.lot_id == lot.id && item.disposed_on <= as_of)
        {
            let basis = Money::from_major(
                disposal.qty * lot.unit_cost_at(disposal.disposed_on, &splits),
                disposal.proceeds.currency(),
                RoundingPolicy::HalfEven,
            )?;
            realized = realized.checked_add(to_base(
                store,
                disposal.proceeds.checked_sub(basis)?,
                base,
                disposal.disposed_on,
            )?)?;
            if !methods.contains(&disposal.method) {
                methods.push(disposal.method);
            }
        }
        let (method, method_label) = match methods.as_slice() {
            [] => (String::new(), String::new()),
            [only] => (
                method_code(*only).to_string(),
                method_label(*only).to_string(),
            ),
            _ => ("mixed".to_string(), "Metodi misti".to_string()),
        };
        rows.push(LotRow {
            id: lot.id.to_string(),
            security_id: lot.security_id,
            security_name: security.name,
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
            cost,
            market_value,
            unrealized_gain: market_value.checked_sub(cost)?,
            realized_gain: realized,
            method,
            method_label,
            status: status.to_string(),
            priced,
        });
    }

    rows.sort_by_key(|row| {
        std::cmp::Reverse((row.acquired_on, row.security_name.clone(), row.id.clone()))
    });

    let matching = rows.len();
    let truncated = matching > LOTS_LIMIT;
    // I totali sommano tutti i lotti che corrispondono, non solo le righe
    // mostrate: il troncamento riguarda la tavola, non il patrimonio.
    let mut open_count = 0;
    let mut closed_count = 0;
    let mut open_cost = Money::zero(base);
    let mut open_value = Money::zero(base);
    let mut realized_gain = Money::zero(base);
    let mut unpriced = 0;
    let mut has_disposals = false;
    for row in &rows {
        realized_gain = realized_gain.checked_add(row.realized_gain)?;
        if !row.method.is_empty() {
            has_disposals = true;
        }
        if row.status == "open" {
            open_count += 1;
            open_cost = open_cost.checked_add(row.cost)?;
            open_value = open_value.checked_add(row.market_value)?;
            if !row.priced {
                unpriced += 1;
            }
        } else {
            closed_count += 1;
        }
    }
    let mut account_options: Vec<LotOption> = rows
        .iter()
        .map(|row| option(row.account.clone(), row.account.clone()))
        .collect();
    account_options.sort_by(|a, b| a.label.cmp(&b.label));
    account_options.dedup_by(|a, b| a.id == b.id);
    let mut security_options: Vec<LotOption> = rows
        .iter()
        .map(|row| option(row.security_id.0.to_string(), row.security_name.clone()))
        .collect();
    security_options.sort_by(|a, b| a.label.cmp(&b.label));
    security_options.dedup_by(|a, b| a.id == b.id);

    let empty = if matching == 0 {
        Some(
            if filter.status.is_some()
                || filter.account_id.is_some()
                || filter.security_id.is_some()
            {
                LOTS_EMPTY_FILTERS
            } else {
                LOTS_EMPTY_ARCHIVE
            }
            .to_string(),
        )
    } else {
        None
    };

    let mut missing = Vec::new();
    if !has_disposals && !rows.is_empty() {
        missing.push(
            "Nessuno scarico registrato: nessun lotto chiuso e nessun metodo applicato."
                .to_string(),
        );
    }
    if unpriced > 0 {
        missing.push(format!(
            "{unpriced} lotti aperti senza prezzo: valutati al costo."
        ));
    }

    rows.truncate(LOTS_LIMIT);

    Ok(LotsRegister {
        as_of,
        base,
        rows,
        accounts: account_options,
        securities: security_options,
        matching,
        limit: LOTS_LIMIT,
        truncated,
        open_count,
        closed_count,
        open_cost,
        open_value,
        unrealized_gain: open_value.checked_sub(open_cost)?,
        realized_gain,
        empty,
        rule: LOTS_RULE,
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, CostMethod, Lot, LotDisposal, PricePoint, Security, SecurityKind,
    };
    use cifra_store::Store;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn lots_store() -> (Store, SecurityId) {
        let mut store = Store::in_memory(SecretKey::from_bytes([41_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let first = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_lot(&first).unwrap();
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: first.id,
                entry_id: None,
                qty: Decimal::from(4),
                proceeds: Money::from_minor(48_000, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 3, 1),
            })
            .unwrap();
        let second = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(120),
            Currency::EUR,
            date(2026, 2, 1),
        );
        store.insert_lot(&second).unwrap();
        store
            .upsert_price(&PricePoint {
                security_id: security.id,
                on: date(2026, 3, 10),
                value: Decimal::from(130),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();
        (store, security.id)
    }

    /// Il registro legge i lotti dall'archivio con costo, valore, plus/minus
    /// per lotto, il metodo registrato sullo scarico e i totali.
    #[test]
    fn register_reads_open_and_closed_lots_with_method() {
        let (store, _) = lots_store();
        let register = lots_register(
            &store,
            date(2026, 3, 15),
            Currency::EUR,
            &LotsFilter::default(),
        )
        .unwrap();

        assert_eq!(register.rows.len(), 2);
        assert_eq!(register.open_count, 2);
        assert_eq!(register.closed_count, 0);
        assert_eq!(register.open_cost.minor(), 180_000);
        assert_eq!(register.open_value.minor(), 208_000);
        assert_eq!(register.unrealized_gain.minor(), 28_000);
        assert_eq!(register.realized_gain.minor(), 8_000);
        assert!(register.rule.contains("metodo"));
        assert!(!register.truncated);

        let first = register
            .rows
            .iter()
            .find(|row| row.quantity_disposed > Decimal::ZERO)
            .unwrap();
        assert_eq!(first.quantity_open, Decimal::from(6));
        assert_eq!(first.cost.minor(), 60_000);
        assert_eq!(first.market_value.minor(), 78_000);
        assert_eq!(first.unrealized_gain.minor(), 18_000);
        assert_eq!(first.realized_gain.minor(), 8_000);
        assert_eq!(first.method, "fifo");
        assert_eq!(first.method_label, "FIFO");
        assert_eq!(first.status, "open");

        let second = register.rows.iter().find(|row| row.id != first.id).unwrap();
        assert!(second.method.is_empty());
        assert_eq!(second.realized_gain.minor(), 0);

        let by_security = lots_register(
            &store,
            date(2026, 3, 15),
            Currency::EUR,
            &LotsFilter {
                status: Some("closed".into()),
                ..LotsFilter::default()
            },
        )
        .unwrap();
        assert_eq!(by_security.rows.len(), 0);
        assert_eq!(by_security.empty.as_deref(), Some(LOTS_EMPTY_FILTERS));
        assert!(by_security.missing.is_empty());
    }

    /// Un lotto interamente scaricato è chiuso: valore zero, costo zero e
    /// realizzato nell'archivio; un archivio senza lotti è dichiarato vuoto.
    #[test]
    fn closed_lot_has_realized_gain_and_empty_archive_is_declared() {
        let mut store = Store::in_memory(SecretKey::from_bytes([42_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("Azione", SecurityKind::Stock, Currency::EUR);
        store.insert_security(&security).unwrap();
        let lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(5),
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
                qty: Decimal::from(5),
                proceeds: Money::from_minor(60_000, Currency::EUR),
                method: CostMethod::Specific,
                disposed_on: date(2026, 2, 1),
            })
            .unwrap();

        let register = lots_register(
            &store,
            date(2026, 3, 1),
            Currency::EUR,
            &LotsFilter::default(),
        )
        .unwrap();
        assert_eq!(register.rows.len(), 1);
        let row = &register.rows[0];
        assert_eq!(row.status, "closed");
        assert_eq!(row.quantity_open, Decimal::ZERO);
        assert_eq!(row.market_value.minor(), 0);
        assert_eq!(row.realized_gain.minor(), 10_000);
        assert_eq!(row.method, "specific");
        assert_eq!(register.open_count, 0);
        assert_eq!(register.closed_count, 1);
        assert_eq!(register.realized_gain.minor(), 10_000);
        assert!(register.missing.is_empty());

        let empty_store = Store::in_memory(SecretKey::from_bytes([43_u8; 32])).unwrap();
        let empty = lots_register(
            &empty_store,
            date(2026, 3, 1),
            Currency::EUR,
            &LotsFilter::default(),
        )
        .unwrap();
        assert!(empty.rows.is_empty());
        assert_eq!(empty.empty.as_deref(), Some(LOTS_EMPTY_ARCHIVE));
    }
}
