//! Dry-run della migrazione dal database SQLite legacy allo schema v2.
//!
//! Il prototipo **legge soltanto**: non crea tabelle, non scrive righe e non
//! apre il vault Cifra. Serve a misurare un archivio legacy prima di decidere
//! se e come migrarlo (M0-16). La mappa completa è in
//! `docs/migrazione-legacy-v2.md`.
//!
//! Scelte del prototipo:
//! - ogni transazione legacy diventa una scrittura in partita doppia: la riga
//!   del conto resta com'è, la contropartita è il conto di trasferimento oppure
//!   la categoria (una riga per frazione, se ci sono `tx_splits`);
//! - una valuta non supportata da `cifra-money` (per esempio la lira) è un
//!   avviso, non una conversione silenziosa;
//! - riferimenti rotti e frazioni che non quadrano finiscono in `errors` e
//!   fermano il dry-run come «non migrabile» finché non vengono risolti.

use std::collections::{BTreeMap, HashSet};

use rusqlite::Connection;
use serde::Serialize;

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
                opening_balance INTEGER NOT NULL DEFAULT 0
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
                amount INTEGER NOT NULL,
                category_id INTEGER,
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
            CREATE TABLE securities(id INTEGER PRIMARY KEY, name TEXT NOT NULL);

            INSERT INTO accounts VALUES (1, 'Conto corrente', 'bank', 'EUR', 100000);
            INSERT INTO accounts VALUES (2, 'Carta', 'credit_card', 'EUR', 0);
            INSERT INTO categories VALUES (10, 'Spesa', 'spesa', NULL);
            INSERT INTO categories VALUES (11, 'Stipendio', 'reddito', NULL);
            INSERT INTO transactions VALUES (100, 1, -1234, 10, NULL);
            INSERT INTO transactions VALUES (101, 1, 200000, 11, NULL);
            INSERT INTO transactions VALUES (102, 1, -10000, NULL, 2);
            INSERT INTO tx_splits VALUES (1, 100, 10, -1234);
            INSERT INTO payees VALUES (1, 'Bar');
            INSERT INTO budgets VALUES (10, '2026-01', 50000);
            INSERT INTO scheduled VALUES (1, 1);
            INSERT INTO securities VALUES (1, 'ETF');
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
}
