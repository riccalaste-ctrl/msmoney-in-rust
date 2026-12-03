//! Conti e saldi. I saldi sono sempre `Σ posting`: non esiste un saldo scritto a mano.

use crate::{conversion_error, fmt_date, parse_currency, parse_date, Store, StoreError};
use chrono::NaiveDate;
use cifra_domain::{Account, AccountId, AccountKind};
use cifra_money::Money;
use rusqlite::{params, OptionalExtension, Row};

/// Saldo di un conto a una data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountBalance {
    pub account_id: AccountId,
    pub kind: AccountKind,
    pub name: String,
    pub currency: cifra_money::Currency,
    pub balance: Money,
    pub in_overview: bool,
}

pub(crate) fn kind_to_str(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Asset => "asset",
        AccountKind::Liability => "liability",
        AccountKind::Income => "income",
        AccountKind::Expense => "expense",
        AccountKind::Equity => "equity",
        AccountKind::SecurityHolding => "security_holding",
    }
}

pub(crate) fn kind_from_str(text: &str) -> rusqlite::Result<AccountKind> {
    match text {
        "asset" => Ok(AccountKind::Asset),
        "liability" => Ok(AccountKind::Liability),
        "income" => Ok(AccountKind::Income),
        "expense" => Ok(AccountKind::Expense),
        "equity" => Ok(AccountKind::Equity),
        "security_holding" => Ok(AccountKind::SecurityHolding),
        other => Err(conversion_error(format!(
            "tipo di conto sconosciuto: {other}"
        ))),
    }
}

pub(crate) fn map_account(row: &Row<'_>) -> rusqlite::Result<Account> {
    let id: String = row.get("id")?;
    let parent: Option<String> = row.get("parent_id")?;
    Ok(Account {
        id: AccountId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
        parent_id: parent
            .and_then(|value| uuid::Uuid::parse_str(&value).ok().map(AccountId::from_uuid)),
        kind: kind_from_str(&row.get::<_, String>("kind")?)?,
        name: row.get("name")?,
        currency: parse_currency(&row.get::<_, String>("currency")?)?,
        opened_on: parse_date(&row.get::<_, String>("opened_on")?)?,
        closed_on: row
            .get::<_, Option<String>>("closed_on")?
            .map(|value| parse_date(&value))
            .transpose()?,
        in_overview: row.get::<_, i64>("in_overview")? != 0,
    })
}

impl Store {
    pub fn insert_account(&mut self, account: &Account) -> Result<(), StoreError> {
        account.validate()?;
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(account)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO account (id, parent_id, kind, name, currency, opened_on, closed_on, in_overview)              VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                account.id.to_string(),
                account.parent_id.map(|value| value.to_string()),
                kind_to_str(account.kind),
                &account.name,
                account.currency.code(),
                fmt_date(account.opened_on),
                account.closed_on.map(fmt_date),
                i64::from(account.in_overview)
            ],
        )?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "account",
                entity_id: &account.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn update_account(&mut self, account: &Account) -> Result<(), StoreError> {
        account.validate()?;
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(account)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        let changed = tx.execute(
            "UPDATE account SET parent_id = ?2, kind = ?3, name = ?4, currency = ?5, \
             opened_on = ?6, closed_on = ?7, in_overview = ?8 WHERE id = ?1",
            params![
                account.id.to_string(),
                account.parent_id.map(|value| value.to_string()),
                kind_to_str(account.kind),
                &account.name,
                account.currency.code(),
                fmt_date(account.opened_on),
                account.closed_on.map(fmt_date),
                i64::from(account.in_overview)
            ],
        )?;
        if changed == 0 {
            return Err(StoreError::MissingEntity(account.id.to_string()));
        }
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "account",
                entity_id: &account.id.to_string(),
                op: "update",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete_account(&mut self, id: AccountId) -> Result<(), StoreError> {
        let used: i64 = self.connection().query_row(
            "SELECT COUNT(*) FROM posting WHERE account_id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )?;
        if used > 0 {
            return Err(StoreError::Conflict(
                "il conto ha movimenti: chiuderlo invece di eliminarlo".into(),
            ));
        }
        let (stamp, created_at) = self.stamp();
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute("DELETE FROM account WHERE id = ?1", [id.to_string()])?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "account",
                entity_id: &id.to_string(),
                op: "delete",
                payload: None,
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn accounts(&self) -> Result<Vec<Account>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM account ORDER BY kind, name")?;
        let rows = stmt.query_map([], map_account)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn accounts_of_kind(&self, kind: AccountKind) -> Result<Vec<Account>, StoreError> {
        Ok(self
            .accounts()?
            .into_iter()
            .filter(|account| account.kind == kind)
            .collect())
    }

    pub fn account(&self, id: AccountId) -> Result<Option<Account>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT * FROM account WHERE id = ?1",
                [id.to_string()],
                map_account,
            )
            .optional()?)
    }

    /// Saldo di un conto alla data indicata (inclusa).
    pub fn balance(&self, id: AccountId, as_of: NaiveDate) -> Result<Money, StoreError> {
        let currency = self
            .account(id)?
            .map(|account| account.currency)
            .ok_or_else(|| StoreError::MissingEntity(id.to_string()))?;
        let minor: i64 = self.connection().query_row(
            "SELECT COALESCE(SUM(amount_minor), 0) FROM daily_balance \
             WHERE account_id = ?1 AND on_date <= ?2 AND currency = ?3",
            params![id.to_string(), fmt_date(as_of), currency.code()],
            |row| row.get(0),
        )?;
        Ok(Money::from_minor(minor, currency))
    }

    /// Saldi di tutti i conti alla data indicata.
    pub fn balances(&self, as_of: NaiveDate) -> Result<Vec<AccountBalance>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT a.id, a.kind, a.name, a.currency, a.in_overview, \
                    COALESCE(SUM(d.amount_minor), 0) \
             FROM account a \
             LEFT JOIN daily_balance d ON d.account_id = a.id \
                  AND d.on_date <= ?1 \
             GROUP BY a.id ORDER BY a.kind, a.name",
        )?;
        let date = fmt_date(as_of);
        let rows = stmt.query_map([&date], |row| {
            let id: String = row.get(0)?;
            Ok(AccountBalance {
                account_id: AccountId::from_uuid(
                    uuid::Uuid::parse_str(&id).map_err(conversion_error)?,
                ),
                kind: kind_from_str(&row.get::<_, String>(1)?)?,
                name: row.get(2)?,
                currency: parse_currency(&row.get::<_, String>(3)?)?,
                in_overview: row.get::<_, i64>(4)? != 0,
                balance: Money::from_minor(row.get(5)?, parse_currency(&row.get::<_, String>(3)?)?),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Saldi per conto in un intervallo: alimenta i rendiconti per periodo.
    pub fn balance_delta(
        &self,
        id: AccountId,
        start: NaiveDate,
        end: NaiveDate,
    ) -> Result<Money, StoreError> {
        let currency = self
            .account(id)?
            .map(|account| account.currency)
            .ok_or_else(|| StoreError::MissingEntity(id.to_string()))?;
        let minor: i64 = self.connection().query_row(
            "SELECT COALESCE(SUM(amount_minor), 0) FROM daily_balance \
             WHERE account_id = ?1 AND on_date BETWEEN ?2 AND ?3",
            params![id.to_string(), fmt_date(start), fmt_date(end)],
            |row| row.get(0),
        )?;
        Ok(Money::from_minor(minor, currency))
    }
}
