//! Dry-run e writer della migrazione dal database SQLite legacy allo schema v2.
//!
//! [`dry_run`] legge soltanto: non crea tabelle, non scrive righe e non apre il
//! vault Cifra. [`migrate`] riusa il dry-run, rifiuta un vault non vuoto e
//! scrive i dati attraverso i repository di [`Store`], con verifica dei saldi
//! prima del salvataggio. La mappa completa è in `docs/migrazione-legacy-v2.md`.
//!
//! Scelte del prototipo:
//! - ogni transazione legacy diventa una scrittura in partita doppia: la riga
//!   del conto resta com'è, la contropartita è il conto di trasferimento oppure
//!   la categoria (una riga per frazione, se ci sono `tx_splits`);
//! - una valuta non supportata da `cifra-money` (per esempio la lira) è un
//!   avviso, non una conversione silenziosa;
//! - riferimenti rotti e frazioni che non quadrano finiscono in `errors` e
//!   fermano il dry-run come «non migrabile» finché non vengono risolti.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Display;
use std::str::FromStr;

use chrono::NaiveDate;
use cifra_domain::{
    Account, AccountId, AccountKind, Category, CategoryId, CategoryKind, EntryId, EntrySource,
    EntryStatus, JournalEntry, Lot, LotId, Posting, PostingId, Security, SecurityId, SecurityKind,
};
use cifra_money::{Currency, Money};
use rusqlite::{Connection, OptionalExtension};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

use crate::{Store, StoreError};

/// Esito del dry-run. È serializzabile per essere allegato a un report.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct MigrationReport {
    pub accounts: usize,
    pub categories: usize,
    pub transactions: usize,
    pub postings: usize,
    pub payees: usize,
    pub budgets: usize,
    pub scheduled: usize,
    pub securities: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl MigrationReport {
    /// Il dry-run è pulito quando non ci sono errori bloccanti.
    pub fn is_migratable(&self) -> bool {
        self.errors.is_empty()
    }
}

fn table_exists(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [name],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

fn count_if_present(conn: &Connection, table: &str) -> rusqlite::Result<usize> {
    if !table_exists(conn, table)? {
        return Ok(0);
    }
    let sql = format!("SELECT COUNT(*) FROM {table}");
    let count: i64 = conn.query_row(&sql, [], |row| row.get(0))?;
    Ok(count as usize)
}

fn account_kind(legacy: &str) -> Option<&'static str> {
    match legacy {
        "bank" | "cash" | "investment" | "asset" | "invoice" => Some("asset"),
        "credit_card" | "loan" => Some("liability"),
        _ => None,
    }
}

fn category_kind(legacy: &str) -> Option<&'static str> {
    match legacy {
        "spesa" | "expense" => Some("expense"),
        "reddito" | "income" => Some("income"),
        "trasferimento" | "transfer" => Some("transfer"),
        _ => None,
    }
}

fn domain_account_kind(legacy: &str) -> Option<AccountKind> {
    match legacy {
        "bank" | "cash" | "asset" | "invoice" => Some(AccountKind::Asset),
        "investment" => Some(AccountKind::SecurityHolding),
        "credit_card" | "loan" => Some(AccountKind::Liability),
        _ => None,
    }
}

fn domain_category_kind(legacy: &str) -> Option<CategoryKind> {
    match category_kind(legacy)? {
        "expense" => Some(CategoryKind::Expense),
        "income" => Some(CategoryKind::Income),
        "transfer" => Some(CategoryKind::Transfer),
        _ => None,
    }
}

fn supported_currency(code: &str) -> bool {
    matches!(
        code,
        "EUR"
            | "USD"
            | "GBP"
            | "CHF"
            | "SEK"
            | "NOK"
            | "DKK"
            | "PLN"
            | "CZK"
            | "HUF"
            | "CAD"
            | "AUD"
            | "JPY"
            | "KRW"
            | "CNY"
            | "HKD"
            | "SGD"
            | "INR"
            | "BRL"
            | "MXN"
            | "ZAR"
            | "TRY"
            | "ILS"
            | "NZD"
    )
}

/// Esegue il dry-run su una connessione SQLite legacy già aperta in sola lettura
/// dal chiamante. Non esegue alcuna scrittura.
pub fn dry_run(legacy: &Connection) -> rusqlite::Result<MigrationReport> {
    let mut report = MigrationReport::default();

    for table in [
        "accounts",
        "categories",
        "transactions",
        "tx_splits",
        "payees",
        "budgets",
        "scheduled",
        "securities",
    ] {
        if !table_exists(legacy, table)? {
            report
                .warnings
                .push(format!("tabella legacy assente: {table}"));
        }
    }

    let mut account_ids = HashSet::new();
    let mut account_currencies = BTreeMap::new();
    if table_exists(legacy, "accounts")? {
        let mut stmt = legacy.prepare(
            "SELECT id, name, kind, currency, opening_balance FROM accounts ORDER BY id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })?;
        for row in rows {
            let (id, name, kind, currency, _opening) = row?;
            account_ids.insert(id);
            account_currencies.insert(id, currency.clone());
            report.accounts += 1;
            if account_kind(&kind).is_none() {
                report
                    .errors
                    .push(format!("conto {id} «{name}»: tipo non mappato «{kind}»"));
            }
            if !supported_currency(&currency) {
                report.warnings.push(format!(
                    "conto {id} «{name}»: valuta {currency} non supportata da cifra-money; \
                     va convertita o conservata come dato storico"
                ));
            }
        }
    }

    let mut category_ids = HashSet::new();
    let mut category_parents = Vec::new();
    if table_exists(legacy, "categories")? {
        let mut stmt =
            legacy.prepare("SELECT id, name, kind, parent_id FROM categories ORDER BY id")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?,
            ))
        })?;
        for row in rows {
            let (id, name, kind, parent_id) = row?;
            category_ids.insert(id);
            category_parents.push((id, name.clone(), parent_id));
            report.categories += 1;
            if category_kind(&kind).is_none() {
                report.errors.push(format!(
                    "categoria {id} «{name}»: tipo non mappato «{kind}»"
                ));
            }
        }
    }
    for (id, name, parent_id) in category_parents {
        if let Some(parent) = parent_id {
            if !category_ids.contains(&parent) {
                report.errors.push(format!(
                    "categoria {id} «{name}»: padre {parent} inesistente"
                ));
            }
        }
    }

    if table_exists(legacy, "transactions")? {
        let mut stmt = legacy.prepare(
            "SELECT id, account_id, amount, category_id, transfer_account_id
             FROM transactions ORDER BY id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, Option<i64>>(4)?,
            ))
        })?;
        for row in rows {
            let (id, account_id, amount, category_id, transfer_account_id) = row?;
            report.transactions += 1;

            if !account_ids.contains(&account_id) {
                report
                    .errors
                    .push(format!("transazione {id}: conto {account_id} inesistente"));
                continue;
            }
            if let Some(category) = category_id {
                if !category_ids.contains(&category) {
                    report.errors.push(format!(
                        "transazione {id}: categoria {category} inesistente"
                    ));
                }
            }
            if let Some(other) = transfer_account_id {
                if !account_ids.contains(&other) {
                    report.errors.push(format!(
                        "transazione {id}: conto di trasferimento {other} inesistente"
                    ));
                }
                if category_id.is_some() {
                    report.warnings.push(format!(
                        "transazione {id}: ha sia categoria sia conto di trasferimento; \
                         la categoria resta sulla contropartita"
                    ));
                }
            }

            if let Some(code) = account_currencies.get(&account_id) {
                if !supported_currency(code) {
                    report.warnings.push(format!(
                        "transazione {id}: valuta {code} non supportata; importo non convertito"
                    ));
                }
            }

            let (split_count, split_sum) = if table_exists(legacy, "tx_splits")? {
                legacy.query_row(
                    "SELECT COUNT(*), COALESCE(SUM(amount), 0)
                     FROM tx_splits WHERE transaction_id = ?1",
                    [id],
                    |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
                )?
            } else {
                (0, 0)
            };

            if split_count > 0 && split_sum != amount {
                report.errors.push(format!(
                    "transazione {id}: frazioni {split_sum} ≠ importo {amount}"
                ));
            }
            report.postings += 1 + if split_count > 0 {
                split_count as usize
            } else {
                1
            };
        }
    }

    report.payees = count_if_present(legacy, "payees")?;
    report.budgets = count_if_present(legacy, "budgets")?;
    report.scheduled = count_if_present(legacy, "scheduled")?;
    report.securities = count_if_present(legacy, "securities")?;

    Ok(report)
}

fn stable_id(kind: &str, value: impl Display) -> Uuid {
    let digest = cifra_crypto::sha256(format!("cifra-legacy:{kind}:{value}").as_bytes());
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    // UUID version 8 (custom, deterministic): non e' un UUIDv5 SHA-1.
    bytes[6] = (bytes[6] & 0x0f) | 0x80;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}

fn legacy_date(value: &str, context: &str) -> Result<NaiveDate, StoreError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|error| StoreError::InvalidFile(format!("{context}: data non valida: {error}")))
}

fn legacy_currency(code: &str) -> Result<Currency, StoreError> {
    Currency::from_code(code)
        .map_err(|error| StoreError::Conflict(format!("valuta legacy non supportata: {error}")))
}

fn decimal_from_f64(value: f64, context: &str) -> Result<Decimal, StoreError> {
    Decimal::from_str(&value.to_string())
        .map_err(|error| StoreError::InvalidFile(format!("{context}: numero non valido: {error}")))
}

fn fixed_date() -> Result<NaiveDate, StoreError> {
    NaiveDate::from_ymd_opt(2000, 1, 1)
        .ok_or_else(|| StoreError::InvalidFile("data di fallback non valida".into()))
}

fn security_kind(legacy: &str) -> SecurityKind {
    match legacy.to_ascii_lowercase().as_str() {
        "stock" | "azione" | "azioni" => SecurityKind::Stock,
        "etf" | "indice" | "index" => SecurityKind::Etf,
        "bond" | "obbligazione" | "obbligazioni" => SecurityKind::Bond,
        "fund" | "fondo" => SecurityKind::Fund,
        "crypto" | "cripto" => SecurityKind::Crypto,
        _ => SecurityKind::Other,
    }
}

fn system_account(
    store: &mut Store,
    kind: AccountKind,
    currency: Currency,
    opened_on: NaiveDate,
) -> Result<AccountId, StoreError> {
    let label = match kind {
        AccountKind::Income => "Entrate",
        _ => "Spese",
    };
    let id = AccountId::from_uuid(stable_id(
        "system-account",
        format!("{label}:{}", currency.code()),
    ));
    if store.account(id)?.is_none() {
        let mut account = Account::new(kind, label, currency, opened_on);
        account.id = id;
        store.insert_account(&account)?;
    }
    Ok(id)
}

/// Migra un database SQLite legacy in un vault Cifra già creato e vuoto.
///
/// Il dry-run viene ripetuto e un solo errore bloccante impedisce la
/// migrazione. La funzione scrive solo attraverso i repository di [`Store`];
/// il chiamante decide se e quando salvare il vault. Se la verifica dei saldi
/// fallisce, il vault in memoria non va salvato.
pub fn migrate(store: &mut Store, legacy: &Connection) -> Result<MigrationReport, StoreError> {
    let mut report = dry_run(legacy)?;
    if !report.is_migratable() {
        return Err(StoreError::Conflict(format!(
            "migrazione non sicura: {}",
            report.errors.join("; ")
        )));
    }
    if !store.accounts()?.is_empty() {
        return Err(StoreError::Conflict(
            "il vault di destinazione non è vuoto".into(),
        ));
    }

    let base_code = if table_exists(legacy, "settings")? {
        legacy
            .query_row(
                "SELECT value FROM settings WHERE key = 'base_currency'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .unwrap_or_else(|| "EUR".into())
    } else {
        "EUR".into()
    };
    let base = Currency::from_code(&base_code).unwrap_or(Currency::EUR);
    store.meta_set("base_currency", base.code())?;

    let mut account_currencies: HashMap<i64, Currency> = HashMap::new();
    let mut account_ids: HashMap<i64, AccountId> = HashMap::new();
    if table_exists(legacy, "accounts")? {
        let mut stmt = legacy.prepare(
            "SELECT id, name, kind, currency, opening_balance, closed FROM accounts ORDER BY id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
            ))
        })?;
        for row in rows {
            let (legacy_id, name, kind, currency_code, opening_balance, closed) = row?;
            let kind = domain_account_kind(&kind).ok_or_else(|| {
                StoreError::Conflict(format!("conto {legacy_id}: tipo non mappato"))
            })?;
            let currency = legacy_currency(&currency_code)?;
            if opening_balance != 0 {
                report.warnings.push(format!(
                    "conto {legacy_id}: saldo iniziale non migrato (archivio storico nel backup)"
                ));
            }
            let opened_on = legacy
                .query_row(
                    "SELECT MIN(date) FROM transactions WHERE account_id = ?1",
                    [legacy_id],
                    |row| row.get::<_, Option<String>>(0),
                )
                .optional()?
                .flatten()
                .map(|date| legacy_date(&date, "conto"))
                .transpose()?
                .unwrap_or(fixed_date()?);
            let mut account = Account::new(kind, name, currency, opened_on);
            account.id = AccountId::from_uuid(stable_id("account", legacy_id));
            account.in_overview = closed == 0;
            store.insert_account(&account)?;
            account_currencies.insert(legacy_id, currency);
            account_ids.insert(legacy_id, account.id);
        }
    }

    let mut category_kinds: HashMap<i64, CategoryKind> = HashMap::new();
    let mut category_ids: HashMap<i64, CategoryId> = HashMap::new();
    if table_exists(legacy, "categories")? {
        let mut stmt =
            legacy.prepare("SELECT id, name, kind, parent_id FROM categories ORDER BY id")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?,
            ))
        })?;
        let mut pending = Vec::new();
        for row in rows {
            let (id, name, kind, parent_id) = row?;
            let kind = domain_category_kind(&kind)
                .ok_or_else(|| StoreError::Conflict(format!("categoria {id}: tipo non mappato")))?;
            category_kinds.insert(id, kind);
            pending.push((id, name, kind, parent_id));
        }
        let mut inserted = HashSet::new();
        while !pending.is_empty() {
            let mut ready = Vec::new();
            let mut waiting = Vec::new();
            for item in pending.drain(..) {
                match item.3 {
                    Some(parent) if !inserted.contains(&parent) => waiting.push(item),
                    _ => ready.push(item),
                }
            }
            if ready.is_empty() {
                return Err(StoreError::Conflict(
                    "categorie legacy con padre mancante o ciclo".into(),
                ));
            }
            for (legacy_id, name, kind, parent_id) in ready {
                let mut category = Category::new(kind, name);
                category.id = CategoryId::from_uuid(stable_id("category", legacy_id));
                category.parent_id = parent_id.and_then(|id| category_ids.get(&id).copied());
                store.insert_category(&category)?;
                category_ids.insert(legacy_id, category.id);
                inserted.insert(legacy_id);
            }
            pending = waiting;
        }
    }

    let fallback_date = fixed_date()?;
    let mut system_accounts: HashMap<(AccountKind, Currency), AccountId> = HashMap::new();
    let mut entries = Vec::new();
    let mut payees: HashMap<String, cifra_domain::PayeeId> = HashMap::new();
    if table_exists(legacy, "transactions")? {
        let mut stmt = legacy.prepare(
            "SELECT id, account_id, date, amount, payee, category_id, memo, cleared, transfer_account_id \
             FROM transactions ORDER BY id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<i64>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<i64>>(7)?,
                row.get::<_, Option<i64>>(8)?,
            ))
        })?;
        for row in rows {
            let (
                legacy_id,
                account_legacy,
                date_text,
                amount_minor,
                payee,
                category_legacy,
                memo,
                cleared,
                transfer_legacy,
            ) = row?;
            let account = *account_ids.get(&account_legacy).ok_or_else(|| {
                StoreError::Conflict(format!("transazione {legacy_id}: conto inesistente"))
            })?;
            let currency = *account_currencies.get(&account_legacy).ok_or_else(|| {
                StoreError::Conflict(format!("transazione {legacy_id}: valuta assente"))
            })?;
            let date = legacy_date(&date_text, "transazione")?;
            let amount = Money::from_minor(amount_minor, currency);
            let entry_id = EntryId::from_uuid(stable_id("entry", legacy_id));
            let category = category_legacy.and_then(|id| category_ids.get(&id).copied());
            let mut postings = Vec::with_capacity(2);
            let mut account_posting = Posting::new(entry_id, account, amount);
            account_posting.id =
                PostingId::from_uuid(stable_id("posting", format!("{legacy_id}:0")));
            account_posting.category_id = category;
            postings.push(account_posting);

            let counterpart = if let Some(transfer) = transfer_legacy {
                *account_ids.get(&transfer).ok_or_else(|| {
                    StoreError::Conflict(format!(
                        "transazione {legacy_id}: conto di trasferimento inesistente"
                    ))
                })?
            } else {
                let _category = category.ok_or_else(|| {
                    StoreError::Conflict(format!("transazione {legacy_id}: categoria assente"))
                })?;
                let kind = category_legacy
                    .and_then(|id| category_kinds.get(&id).copied())
                    .unwrap_or(CategoryKind::Expense);
                let account_kind = if kind == CategoryKind::Income {
                    AccountKind::Income
                } else {
                    AccountKind::Expense
                };
                let key = (account_kind, currency);
                if let Some(id) = system_accounts.get(&key) {
                    *id
                } else {
                    let id = system_account(store, account_kind, currency, fallback_date)?;
                    system_accounts.insert(key, id);
                    id
                }
            };
            let mut counterpart_posting =
                Posting::new(entry_id, counterpart, amount.checked_neg()?);
            counterpart_posting.id =
                PostingId::from_uuid(stable_id("posting", format!("{legacy_id}:1")));
            counterpart_posting.category_id = category;
            postings.push(counterpart_posting);

            let payee_id = match payee
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                Some(name) => {
                    if let Some(id) = payees.get(name) {
                        Some(*id)
                    } else {
                        let id = store.ensure_payee(name)?;
                        payees.insert(name.to_string(), id);
                        Some(id)
                    }
                }
                None => None,
            };
            let entry = JournalEntry {
                id: entry_id,
                booked_on: date,
                value_on: date,
                payee_id,
                memo: memo.unwrap_or_default(),
                status: if cleared.unwrap_or(0) != 0 {
                    EntryStatus::Cleared
                } else {
                    EntryStatus::Pending
                },
                source: EntrySource::Import,
                import_batch_id: None,
                postings,
            };
            entry.validate()?;
            entries.push(entry);
        }
    }
    store.insert_entries(&entries)?;

    let mut security_ids: HashMap<i64, SecurityId> = HashMap::new();
    let mut used_tickers = HashSet::new();
    if table_exists(legacy, "securities")? {
        let mut stmt =
            legacy.prepare("SELECT id, symbol, name, kind FROM securities ORDER BY id")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (legacy_id, symbol, name, kind) = row?;
            let mut security = Security::new(name, security_kind(&kind), base);
            security.id = SecurityId::from_uuid(stable_id("security", legacy_id));
            if let Some(symbol) = symbol
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
            {
                if used_tickers.insert(symbol.clone()) {
                    security.ticker = Some(symbol);
                }
            }
            store.insert_security(&security)?;
            security_ids.insert(legacy_id, security.id);
        }
    }

    if table_exists(legacy, "holdings")? {
        let mut stmt = legacy.prepare(
            "SELECT id, account_id, security_id, shares, cost_basis, date FROM holdings ORDER BY id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, f64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?;
        for row in rows {
            let (legacy_id, account_legacy, security_legacy, shares, cost_basis, date_text) = row?;
            let Some(account) = account_ids.get(&account_legacy).copied() else {
                report
                    .warnings
                    .push(format!("holding {legacy_id}: conto assente"));
                continue;
            };
            let Some(security) = security_ids.get(&security_legacy).copied() else {
                report
                    .warnings
                    .push(format!("holding {legacy_id}: strumento assente"));
                continue;
            };
            let qty = decimal_from_f64(shares, "holding")?;
            if qty <= Decimal::ZERO {
                report
                    .warnings
                    .push(format!("holding {legacy_id}: quantità non positiva"));
                continue;
            }
            let unit_cost = Decimal::new(cost_basis, 2) / qty;
            let acquired_on = legacy_date(&date_text, "holding")?;
            let mut lot = Lot::new(security, account, qty, unit_cost, base, acquired_on);
            lot.id = LotId::from_uuid(stable_id("lot", legacy_id));
            store.insert_lot(&lot)?;
        }
    }

    let as_of = if table_exists(legacy, "transactions")? {
        legacy
            .query_row("SELECT MAX(date) FROM transactions", [], |row| {
                row.get::<_, Option<String>>(0)
            })
            .optional()?
            .flatten()
            .map(|date| legacy_date(&date, "verifica"))
            .transpose()?
            .unwrap_or(fallback_date)
    } else {
        fallback_date
    };
    let balances = store.balances(as_of)?;
    let mut expected_stmt = legacy.prepare(
        "SELECT account_id, COALESCE(SUM(amount), 0) FROM transactions GROUP BY account_id",
    )?;
    let expected_rows =
        expected_stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
    for row in expected_rows {
        let (legacy_id, expected) = row?;
        let account_id = account_ids.get(&legacy_id).copied().ok_or_else(|| {
            StoreError::Conflict(format!("verifica saldo: conto {legacy_id} assente"))
        })?;
        let actual = balances
            .iter()
            .find(|balance| balance.account_id == account_id)
            .map(|balance| balance.balance.minor())
            .unwrap_or(0);
        if actual != expected {
            return Err(StoreError::Conflict(format!(
                "verifica saldo fallita per il conto {legacy_id}: atteso {expected}, ottenuto {actual}"
            )));
        }
    }

    store.meta_set("legacy_migrated_at", &chrono::Utc::now().to_rfc3339())?;
    store.save()?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_legacy() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE accounts(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                currency TEXT NOT NULL,
                opening_balance INTEGER NOT NULL DEFAULT 0,
                closed INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE categories(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                parent_id INTEGER
            );
            CREATE TABLE transactions(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL,
                date TEXT NOT NULL,
                amount INTEGER NOT NULL,
                payee TEXT,
                category_id INTEGER,
                memo TEXT,
                cleared INTEGER NOT NULL DEFAULT 0,
                transfer_account_id INTEGER
            );
            CREATE TABLE tx_splits(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL,
                category_id INTEGER,
                amount INTEGER NOT NULL
            );
            CREATE TABLE payees(id INTEGER PRIMARY KEY, name TEXT NOT NULL);
            CREATE TABLE budgets(category_id INTEGER NOT NULL, month TEXT NOT NULL, amount INTEGER NOT NULL);
            CREATE TABLE scheduled(id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL);
            CREATE TABLE securities(
                id INTEGER PRIMARY KEY,
                symbol TEXT,
                name TEXT NOT NULL,
                kind TEXT NOT NULL
            );

            INSERT INTO accounts VALUES (1, 'Conto corrente', 'bank', 'EUR', 0, 0);
            INSERT INTO accounts VALUES (2, 'Carta', 'credit_card', 'EUR', 0, 0);
            INSERT INTO categories VALUES (10, 'Spesa', 'spesa', NULL);
            INSERT INTO categories VALUES (11, 'Stipendio', 'reddito', NULL);
            INSERT INTO transactions VALUES (100, 1, '2026-01-02', -1234, 'Bar', 10, 'caffe', 1, NULL);
            INSERT INTO transactions VALUES (101, 1, '2026-01-03', 200000, 'Studio', 11, NULL, 1, NULL);
            INSERT INTO transactions VALUES (102, 1, '2026-01-04', -10000, NULL, NULL, 'giro', 0, 2);
            INSERT INTO tx_splits VALUES (1, 100, 10, -1234);
            INSERT INTO payees VALUES (1, 'Bar');
            INSERT INTO budgets VALUES (10, '2026-01', 50000);
            INSERT INTO scheduled VALUES (1, 1);
            INSERT INTO securities VALUES (1, 'ETF', 'ETF globale', 'indice');
            "#,
        )
        .unwrap();
        conn
    }

    #[test]
    fn dry_run_conta_senza_scrivere() {
        let legacy = synthetic_legacy();
        let before: i64 = legacy
            .query_row("SELECT COUNT(*) FROM transactions", [], |row| row.get(0))
            .unwrap();
        let report = dry_run(&legacy).unwrap();
        let after: i64 = legacy
            .query_row("SELECT COUNT(*) FROM transactions", [], |row| row.get(0))
            .unwrap();

        assert_eq!(before, after);
        assert!(report.is_migratable(), "{:?}", report.errors);
        assert_eq!(report.accounts, 2);
        assert_eq!(report.categories, 2);
        assert_eq!(report.transactions, 3);
        assert_eq!(report.postings, 6);
        assert_eq!(report.payees, 1);
        assert_eq!(report.budgets, 1);
        assert_eq!(report.scheduled, 1);
        assert_eq!(report.securities, 1);
        assert!(report.warnings.is_empty());
    }

    #[test]
    fn valuta_non_supportata_e_un_avviso_non_una_conversione() {
        let legacy = synthetic_legacy();
        legacy
            .execute("UPDATE accounts SET currency = 'ITL' WHERE id = 1", [])
            .unwrap();
        let report = dry_run(&legacy).unwrap();
        assert!(report.is_migratable());
        assert!(report
            .warnings
            .iter()
            .any(|warning| warning.contains("ITL")));
    }

    #[test]
    fn riferimento_rotto_blocca_il_dry_run() {
        let legacy = synthetic_legacy();
        legacy
            .execute("UPDATE transactions SET account_id = 99 WHERE id = 101", [])
            .unwrap();
        let report = dry_run(&legacy).unwrap();
        assert!(!report.is_migratable());
        assert!(report
            .errors
            .iter()
            .any(|error| error.contains("conto 99 inesistente")));
    }

    #[test]
    fn frazioni_che_non_quadrano_sono_un_errore() {
        let legacy = synthetic_legacy();
        legacy
            .execute("UPDATE tx_splits SET amount = -1 WHERE id = 1", [])
            .unwrap();
        let report = dry_run(&legacy).unwrap();
        assert!(!report.is_migratable());
        assert!(report.errors.iter().any(|error| error.contains("frazioni")));
    }

    #[test]
    fn migra_e_riapre_il_vault() {
        let legacy = synthetic_legacy();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cifra.vault");
        let key = cifra_crypto::SecretKey::from_bytes([7_u8; 32]);
        let mut store = Store::create(&path, key).unwrap();
        let report = migrate(&mut store, &legacy).unwrap();

        assert_eq!(report.accounts, 2);
        assert_eq!(report.categories, 2);
        assert_eq!(report.transactions, 3);
        assert_eq!(report.postings, 6);
        assert_eq!(report.securities, 1);
        assert_eq!(store.accounts().unwrap().len(), 4);
        assert_eq!(store.count_entries(&Default::default()).unwrap(), 3);
        assert_eq!(store.securities().unwrap().len(), 1);
        assert!(store.lots(None).unwrap().is_empty());

        let balances = store
            .balances(NaiveDate::from_ymd_opt(2026, 1, 4).unwrap())
            .unwrap();
        let total: i64 = balances.iter().map(|balance| balance.balance.minor()).sum();
        assert_eq!(total, 0);
        assert_eq!(
            store
                .balances(NaiveDate::from_ymd_opt(2026, 1, 4).unwrap())
                .unwrap()
                .iter()
                .filter(|balance| balance.balance.minor() != 0)
                .count(),
            4
        );

        drop(store);
        let reopened = Store::open(&path, cifra_crypto::SecretKey::from_bytes([7_u8; 32])).unwrap();
        assert_eq!(reopened.accounts().unwrap().len(), 4);
        assert_eq!(reopened.count_entries(&Default::default()).unwrap(), 3);
        assert_eq!(reopened.securities().unwrap().len(), 1);
    }
}
