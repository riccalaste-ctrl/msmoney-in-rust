//! Registro delle operazioni titoli: acquisti, vendite, proventi, split e
//! trasferimenti, ricostruiti dai dati datati dello strumento.
//!
//! Le commissioni note sono quelle registrate sui lotti di acquisto (incluse
//! nel costo fiscale); le vendite non le portano con sé e le operazioni di
//! sola commissione non hanno uno strumento: la pagina lo dichiara.

use chrono::NaiveDate;
use cifra_domain::{AccountId, IncomeEventKind, SecurityId};
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::Store;
use rust_decimal::Decimal;

use super::portfolio::{to_base, PortfolioError};

/// Righe mostrate al massimo dal registro.
pub const SECURITY_OPERATIONS_LIMIT: usize = 200;

/// Regola mostrata nella barra di stato.
pub const SECURITY_OPERATIONS_RULE: &str = "Operazioni del periodo ricostruite dai dati dello strumento: acquisti dai lotti, vendite dagli scarichi, dividendi e cedole dai proventi registrati, split e trasferimenti dagli eventi dei lotti. Gli importi sono convertiti nella valuta base al giorno dell'operazione; il prezzo unitario resta nella valuta dello strumento. Le commissioni note sono quelle registrate sui lotti di acquisto; le vendite non le portano con sé e le commissioni inserite come operazione a sé non sono attribuite a uno strumento. Nessun valore è calcolato nell'interfaccia.";

pub const SECURITY_OPERATIONS_EMPTY_ARCHIVE: &str = "Nessuna operazione registrata nel periodo.";
pub const SECURITY_OPERATIONS_EMPTY_FILTERS: &str =
    "Nessuna operazione corrisponde ai filtri scelti.";

/// Una scelta dei filtri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityOperationOption {
    pub id: String,
    pub label: String,
}

/// Filtri del registro.
#[derive(Debug, Clone, Default)]
pub struct SecurityOperationsFilter {
    pub kind: Option<String>,
    pub account_id: Option<AccountId>,
    pub security_id: Option<SecurityId>,
}

/// Una operazione titoli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityOperationRow {
    pub id: String,
    pub on: NaiveDate,
    /// `buy`, `sell`, `dividend`, `coupon`, `split`, `transfer`.
    pub kind: String,
    pub security_id: SecurityId,
    pub security_name: String,
    pub security_currency: Currency,
    pub account: String,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    /// Rapporto dello split, quando l'operazione è uno split.
    pub ratio: Option<Decimal>,
    /// Controvalore nella valuta base al giorno dell'operazione.
    pub amount: Money,
    /// Commissioni note (solo acquisti), nella valuta base.
    pub fees: Option<Money>,
    pub memo: String,
    pub entry_id: Option<String>,
}

/// Registro delle operazioni del periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityOperationsRegister {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub base: Currency,
    pub rows: Vec<SecurityOperationRow>,
    pub kinds: Vec<SecurityOperationOption>,
    pub accounts: Vec<SecurityOperationOption>,
    pub securities: Vec<SecurityOperationOption>,
    pub matching: usize,
    pub limit: usize,
    pub truncated: bool,
    pub purchase_total: Money,
    pub sale_total: Money,
    pub income_total: Money,
    /// Somma delle commissioni note (acquisti).
    pub fees_total: Money,
    pub empty: Option<String>,
    pub rule: &'static str,
    pub missing: Vec<String>,
}

fn option(id: String, label: String) -> SecurityOperationOption {
    SecurityOperationOption { id, label }
}

/// Costruisce il registro delle operazioni nel periodo `[from, to]`.
pub fn security_operations_register(
    store: &Store,
    from: NaiveDate,
    to: NaiveDate,
    base: Currency,
    filter: &SecurityOperationsFilter,
) -> Result<SecurityOperationsRegister, PortfolioError> {
    let securities = store.securities()?;
    let accounts = store.accounts()?;
    let lots = store.lots(None)?;
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;
    let income_events = store.income_events(from, to, None)?;

    let security_name = |id: SecurityId| {
        securities
            .iter()
            .find(|security| security.id == id)
            .map(|security| security.name.clone())
            .unwrap_or_default()
    };
    let security_currency = |id: SecurityId| {
        securities
            .iter()
            .find(|security| security.id == id)
            .map(|security| security.currency)
            .unwrap_or(base)
    };
    let account_name = |id: AccountId| {
        accounts
            .iter()
            .find(|account| account.id == id)
            .map(|account| account.name.clone())
            .unwrap_or_default()
    };

    let mut rows: Vec<SecurityOperationRow> = Vec::new();
    let mut purchase_total = Money::zero(base);
    let mut sale_total = Money::zero(base);
    let mut income_total = Money::zero(base);
    let mut fees_total = Money::zero(base);

    for lot in &lots {
        if lot.acquired_on < from || lot.acquired_on > to {
            continue;
        }
        let gross = Money::from_major(
            lot.qty_open * lot.unit_cost,
            lot.cost_currency,
            RoundingPolicy::HalfEven,
        )?;
        let amount = to_base(store, gross, base, lot.acquired_on)?;
        let fees = to_base(store, lot.fees, base, lot.acquired_on)?;
        purchase_total = purchase_total.checked_add(amount)?;
        fees_total = fees_total.checked_add(fees)?;
        rows.push(SecurityOperationRow {
            id: lot.id.to_string(),
            on: lot.acquired_on,
            kind: "buy".into(),
            security_id: lot.security_id,
            security_name: security_name(lot.security_id),
            security_currency: security_currency(lot.security_id),
            account: account_name(lot.account_id),
            quantity: Some(lot.qty_open),
            unit_price: Some(lot.unit_cost),
            ratio: None,
            amount,
            fees: Some(fees),
            memo: String::new(),
            entry_id: lot.opened_entry_id.map(|id| id.to_string()),
        });
    }

    for disposal in &disposals {
        if disposal.disposed_on < from || disposal.disposed_on > to {
            continue;
        }
        let Some(lot) = lots.iter().find(|lot| lot.id == disposal.lot_id) else {
            continue;
        };
        let amount = to_base(store, disposal.proceeds, base, disposal.disposed_on)?;
        sale_total = sale_total.checked_add(amount)?;
        rows.push(SecurityOperationRow {
            id: disposal.id.to_string(),
            on: disposal.disposed_on,
            kind: "sell".into(),
            security_id: lot.security_id,
            security_name: security_name(lot.security_id),
            security_currency: security_currency(lot.security_id),
            account: account_name(lot.account_id),
            quantity: Some(disposal.qty),
            unit_price: None,
            ratio: None,
            amount,
            fees: None,
            memo: String::new(),
            entry_id: disposal.entry_id.map(|id| id.to_string()),
        });
    }

    for event in &income_events {
        let Some(security_id) = event.security_id else {
            continue;
        };
        let amount = to_base(store, event.gross, base, event.paid_on)?;
        income_total = income_total.checked_add(amount)?;
        rows.push(SecurityOperationRow {
            id: event.id.to_string(),
            on: event.paid_on,
            kind: match event.kind {
                IncomeEventKind::Dividend => "dividend",
                IncomeEventKind::Coupon => "coupon",
                _ => "income",
            }
            .into(),
            security_id,
            security_name: security_name(security_id),
            security_currency: security_currency(security_id),
            account: account_name(event.account_id),
            quantity: None,
            unit_price: None,
            ratio: None,
            amount,
            fees: None,
            memo: event.memo.clone(),
            entry_id: event.entry_id.map(|id| id.to_string()),
        });
    }

    for split in &splits {
        if split.on < from || split.on > to {
            continue;
        }
        let Some(lot) = lots.iter().find(|lot| lot.id == split.lot_id) else {
            continue;
        };
        rows.push(SecurityOperationRow {
            id: split.id.to_string(),
            on: split.on,
            kind: "split".into(),
            security_id: lot.security_id,
            security_name: security_name(lot.security_id),
            security_currency: security_currency(lot.security_id),
            account: account_name(lot.account_id),
            quantity: None,
            unit_price: None,
            ratio: Some(split.ratio),
            amount: Money::zero(base),
            fees: None,
            memo: String::new(),
            entry_id: split.entry_id.map(|id| id.to_string()),
        });
    }

    for transfer in &transfers {
        if transfer.on < from || transfer.on > to {
            continue;
        }
        let Some(lot) = lots.iter().find(|lot| lot.id == transfer.to_lot_id) else {
            continue;
        };
        rows.push(SecurityOperationRow {
            id: uuid::Uuid::now_v7().to_string(),
            on: transfer.on,
            kind: "transfer".into(),
            security_id: lot.security_id,
            security_name: security_name(lot.security_id),
            security_currency: security_currency(lot.security_id),
            account: account_name(lot.account_id),
            quantity: Some(transfer.qty),
            unit_price: None,
            ratio: None,
            amount: Money::zero(base),
            fees: None,
            memo: String::new(),
            entry_id: None,
        });
    }

    rows.sort_by_key(|row| {
        std::cmp::Reverse((row.on, row.kind.clone(), row.security_name.clone()))
    });

    let mut kinds: Vec<SecurityOperationOption> = Vec::new();
    for (id, label) in [
        ("buy", "Acquisti"),
        ("sell", "Vendite"),
        ("dividend", "Dividendi"),
        ("coupon", "Cedole"),
        ("split", "Split"),
        ("transfer", "Trasferimenti"),
    ] {
        if rows.iter().any(|row| row.kind == id) {
            kinds.push(option(id.to_string(), label.to_string()));
        }
    }
    let mut account_options: Vec<SecurityOperationOption> = rows
        .iter()
        .map(|row| option(row.account.clone(), row.account.clone()))
        .collect();
    account_options.sort_by(|a, b| a.label.cmp(&b.label));
    account_options.dedup_by(|a, b| a.id == b.id);
    let mut security_options: Vec<SecurityOperationOption> = rows
        .iter()
        .map(|row| option(row.security_id.0.to_string(), row.security_name.clone()))
        .collect();
    security_options.sort_by(|a, b| a.label.cmp(&b.label));
    security_options.dedup_by(|a, b| a.id == b.id);

    let matching_rows: Vec<&SecurityOperationRow> = rows
        .iter()
        .filter(|row| {
            filter.kind.as_deref().is_none_or(|kind| row.kind == kind)
                && filter
                    .account_id
                    .is_none_or(|id| row.account == account_name(id))
                && filter.security_id.is_none_or(|id| row.security_id == id)
        })
        .collect();
    let matching = matching_rows.len();
    let truncated = matching > SECURITY_OPERATIONS_LIMIT;
    let rows: Vec<SecurityOperationRow> = matching_rows
        .into_iter()
        .take(SECURITY_OPERATIONS_LIMIT)
        .cloned()
        .collect();

    let empty = if matching == 0 {
        Some(
            if filter.kind.is_some() || filter.account_id.is_some() || filter.security_id.is_some()
            {
                SECURITY_OPERATIONS_EMPTY_FILTERS
            } else {
                SECURITY_OPERATIONS_EMPTY_ARCHIVE
            }
            .to_string(),
        )
    } else {
        None
    };

    let missing = if rows.is_empty() {
        Vec::new()
    } else {
        vec![
            "Le commissioni delle vendite non sono registrate nello scarico: la colonna resta vuota per quelle righe.".to_string(),
            "Le commissioni inserite come operazione a sé non hanno uno strumento e non compaiono in questo registro.".to_string(),
        ]
    };

    Ok(SecurityOperationsRegister {
        from,
        to,
        base,
        rows,
        kinds,
        accounts: account_options,
        securities: security_options,
        matching,
        limit: SECURITY_OPERATIONS_LIMIT,
        truncated,
        purchase_total,
        sale_total,
        income_total,
        fees_total,
        empty,
        rule: SECURITY_OPERATIONS_RULE,
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, CostMethod, IncomeEvent, IncomeEventKind, Lot, LotDisposal, LotSplit,
        Security, SecurityKind,
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn operations_store() -> (Store, SecurityId, AccountId) {
        let mut store = Store::in_memory(SecretKey::from_bytes([41_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Conto titoli",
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
            date(2026, 2, 1),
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
                disposed_on: date(2026, 3, 1),
            })
            .unwrap();
        store
            .insert_income_event(&IncomeEvent {
                id: uuid::Uuid::now_v7(),
                security_id: Some(security.id),
                account_id: cash.id,
                entry_id: None,
                kind: IncomeEventKind::Dividend,
                paid_on: date(2026, 3, 5),
                gross: Money::from_minor(5_000, Currency::EUR),
                memo: "Dividendo".into(),
            })
            .unwrap();
        store
            .insert_lot_split(&LotSplit {
                id: uuid::Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                ratio: Decimal::from(2),
                on: date(2026, 3, 10),
            })
            .unwrap();
        (store, security.id, broker.id)
    }

    /// Il registro legge acquisti, vendite, proventi e split dall'archivio,
    /// li ordina dal più recente e somma i controvalori del periodo.
    #[test]
    fn register_reads_operations_and_totals() {
        let (store, _, _) = operations_store();
        let register = security_operations_register(
            &store,
            date(2026, 1, 1),
            date(2026, 3, 31),
            Currency::EUR,
            &SecurityOperationsFilter::default(),
        )
        .unwrap();

        assert_eq!(register.rows.len(), 4);
        assert_eq!(register.matching, 4);
        assert!(!register.truncated);
        assert_eq!(register.rows[0].kind, "split");
        assert_eq!(register.rows[0].ratio, Some(Decimal::from(2)));
        assert_eq!(register.rows[1].kind, "dividend");
        assert_eq!(register.rows[2].kind, "sell");
        assert_eq!(register.rows[3].kind, "buy");
        assert_eq!(register.rows[3].quantity, Some(Decimal::from(10)));
        assert_eq!(register.rows[3].unit_price, Some(Decimal::from(100)));
        assert_eq!(register.rows[3].amount.minor(), 100_000);
        assert_eq!(register.rows[3].fees, Some(Money::zero(Currency::EUR)));
        assert_eq!(register.purchase_total.minor(), 100_000);
        assert_eq!(register.sale_total.minor(), 48_000);
        assert_eq!(register.income_total.minor(), 5_000);
        assert!(register.empty.is_none());
        assert_eq!(register.kinds.len(), 4);
        assert!(register.rule.contains("commissioni note"));

        let dividends = security_operations_register(
            &store,
            date(2026, 1, 1),
            date(2026, 3, 31),
            Currency::EUR,
            &SecurityOperationsFilter {
                kind: Some("dividend".into()),
                ..SecurityOperationsFilter::default()
            },
        )
        .unwrap();
        assert_eq!(dividends.rows.len(), 1);
        assert_eq!(dividends.matching, 1);
    }

    /// Periodo senza operazioni e filtro senza righe si dichiarano;
    /// oltre il limite il registro dichiara il troncamento.
    #[test]
    fn register_declares_empty_filters_and_limit() {
        let (mut store, security, account) = operations_store();
        let empty = security_operations_register(
            &store,
            date(2026, 4, 1),
            date(2026, 4, 30),
            Currency::EUR,
            &SecurityOperationsFilter::default(),
        )
        .unwrap();
        assert_eq!(
            empty.empty.as_deref(),
            Some(SECURITY_OPERATIONS_EMPTY_ARCHIVE)
        );

        let filtered = security_operations_register(
            &store,
            date(2026, 1, 1),
            date(2026, 3, 31),
            Currency::EUR,
            &SecurityOperationsFilter {
                kind: Some("coupon".into()),
                ..SecurityOperationsFilter::default()
            },
        )
        .unwrap();
        assert_eq!(
            filtered.empty.as_deref(),
            Some(SECURITY_OPERATIONS_EMPTY_FILTERS)
        );

        for index in 0..=SECURITY_OPERATIONS_LIMIT {
            store
                .insert_lot(&Lot::new(
                    security,
                    account,
                    Decimal::ONE,
                    Decimal::from(10 + index as u32),
                    Currency::EUR,
                    date(2026, 5, 1),
                ))
                .unwrap();
        }
        let limited = security_operations_register(
            &store,
            date(2026, 5, 1),
            date(2026, 5, 31),
            Currency::EUR,
            &SecurityOperationsFilter::default(),
        )
        .unwrap();
        assert_eq!(limited.rows.len(), SECURITY_OPERATIONS_LIMIT);
        assert_eq!(limited.matching, SECURITY_OPERATIONS_LIMIT + 1);
        assert!(limited.truncated);
    }
}
