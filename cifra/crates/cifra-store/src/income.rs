//! Proventi datati (dividendi, cedole, affitti, altri) per il calendario.

use crate::{conversion_error, fmt_date, parse_currency, parse_date, Store, StoreError};
use chrono::{NaiveDate, Utc};
use cifra_domain::{AccountId, EntryId, IncomeEvent, IncomeEventKind, SecurityId};
use cifra_money::Money;
use rusqlite::{params, Row};
use uuid::Uuid;

fn kind_to_str(kind: IncomeEventKind) -> &'static str {
    match kind {
        IncomeEventKind::Dividend => "dividend",
        IncomeEventKind::Coupon => "coupon",
        IncomeEventKind::Rent => "rent",
        IncomeEventKind::Other => "other",
    }
}

fn kind_from_str(text: &str) -> rusqlite::Result<IncomeEventKind> {
    match text {
        "dividend" => Ok(IncomeEventKind::Dividend),
        "coupon" => Ok(IncomeEventKind::Coupon),
        "rent" => Ok(IncomeEventKind::Rent),
        "other" => Ok(IncomeEventKind::Other),
        other => Err(conversion_error(format!(
            "tipo di provento sconosciuto: {other}"
        ))),
    }
}

fn map_event(row: &Row<'_>) -> rusqlite::Result<IncomeEvent> {
    let id: String = row.get("id")?;
    let security: Option<String> = row.get("security_id")?;
    let account: String = row.get("account_id")?;
    let entry: Option<String> = row.get("entry_id")?;
    let currency = parse_currency(&row.get::<_, String>("currency")?)?;
    Ok(IncomeEvent {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        security_id: security
            .map(|value| Uuid::parse_str(&value).map(SecurityId::from_uuid))
            .transpose()
            .map_err(conversion_error)?,
        account_id: AccountId::from_uuid(Uuid::parse_str(&account).map_err(conversion_error)?),
        entry_id: entry
            .map(|value| Uuid::parse_str(&value).map(EntryId::from_uuid))
            .transpose()
            .map_err(conversion_error)?,
        kind: kind_from_str(&row.get::<_, String>("kind")?)?,
        paid_on: parse_date(&row.get::<_, String>("paid_on")?)?,
        gross: Money::from_minor(row.get::<_, i64>("gross_minor")?, currency),
        memo: row.get("memo")?,
    })
}

impl Store {
    pub fn insert_income_event(&mut self, event: &IncomeEvent) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO income_event \
             (id, security_id, account_id, entry_id, kind, paid_on, gross_minor, currency, memo, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                event.id.to_string(),
                event.security_id.map(|value| value.to_string()),
                event.account_id.to_string(),
                event.entry_id.map(|value| value.to_string()),
                kind_to_str(event.kind),
                fmt_date(event.paid_on),
                event.gross.minor(),
                event.gross.currency().code(),
                &event.memo,
                Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }

    /// Proventi con data nel periodo, ordinati dal più recente.
    pub fn income_events(
        &self,
        from: NaiveDate,
        to: NaiveDate,
        security: Option<SecurityId>,
    ) -> Result<Vec<IncomeEvent>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT * FROM income_event \
             WHERE paid_on >= ?1 AND paid_on <= ?2 \
               AND (?3 IS NULL OR security_id = ?3) \
             ORDER BY paid_on DESC, id DESC",
        )?;
        let rows = stmt.query_map(
            params![
                fmt_date(from),
                fmt_date(to),
                security.map(|value| value.to_string())
            ],
            map_event,
        )?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
