//! Scritture, righe e viste del registro.

use crate::accounts::kind_from_str;
use crate::catalog::category_kind_from_str;
use crate::{
    conversion_error, fmt_date, parse_currency, parse_date, parse_decimal, Store, StoreError,
};
use chrono::NaiveDate;
use cifra_domain::{
    AccountId, CategoryId, CategoryKind, EntryId, EntrySource, EntryStatus, JournalEntry, PayeeId,
    Period, Posting, PostingId,
};
use cifra_money::Money;
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, OptionalExtension, Row};
use std::collections::BTreeMap;

pub(crate) fn status_to_str(status: EntryStatus) -> &'static str {
    match status {
        EntryStatus::Pending => "pending",
        EntryStatus::Cleared => "cleared",
        EntryStatus::Reconciled => "reconciled",
    }
}

pub(crate) fn status_from_str(text: &str) -> rusqlite::Result<EntryStatus> {
    match text {
        "pending" => Ok(EntryStatus::Pending),
        "cleared" => Ok(EntryStatus::Cleared),
        "reconciled" => Ok(EntryStatus::Reconciled),
        other => Err(conversion_error(format!("stato sconosciuto: {other}"))),
    }
}

pub(crate) fn source_to_str(source: EntrySource) -> &'static str {
    match source {
        EntrySource::Manual => "manual",
        EntrySource::Import => "import",
        EntrySource::Rule => "rule",
        EntrySource::System => "system",
    }
}

pub(crate) fn source_from_str(text: &str) -> rusqlite::Result<EntrySource> {
    match text {
        "manual" => Ok(EntrySource::Manual),
        "import" => Ok(EntrySource::Import),
        "rule" => Ok(EntrySource::Rule),
        "system" => Ok(EntrySource::System),
        other => Err(conversion_error(format!("origine sconosciuta: {other}"))),
    }
}

fn map_entry(row: &Row<'_>) -> rusqlite::Result<JournalEntry> {
    let id: String = row.get("id")?;
    let payee: Option<String> = row.get("payee_id")?;
    Ok(JournalEntry {
        id: EntryId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
        booked_on: parse_date(&row.get::<_, String>("booked_on")?)?,
        value_on: parse_date(&row.get::<_, String>("value_on")?)?,
        payee_id: payee
            .and_then(|value| uuid::Uuid::parse_str(&value).ok().map(PayeeId::from_uuid)),
        memo: row.get("memo")?,
        status: status_from_str(&row.get::<_, String>("status")?)?,
        source: source_from_str(&row.get::<_, String>("source")?)?,
        import_batch_id: row
            .get::<_, Option<String>>("import_batch_id")?
            .and_then(|value| uuid::Uuid::parse_str(&value).ok()),
        postings: Vec::new(),
    })
}

fn map_posting(row: &Row<'_>) -> rusqlite::Result<Posting> {
    let id: String = row.get("id")?;
    let entry: String = row.get("entry_id")?;
    let account: String = row.get("account_id")?;
    let lot: Option<String> = row.get("lot_id")?;
    let category: Option<String> = row.get("category_id")?;
    let currency = parse_currency(&row.get::<_, String>("currency")?)?;
    Ok(Posting {
        id: PostingId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
        entry_id: EntryId::from_uuid(uuid::Uuid::parse_str(&entry).map_err(conversion_error)?),
        account_id: AccountId::from_uuid(
            uuid::Uuid::parse_str(&account).map_err(conversion_error)?,
        ),
        amount: Money::from_minor(row.get("amount_minor")?, currency),
        quantity: row
            .get::<_, Option<String>>("quantity")?
            .map(|value| parse_decimal(&value))
            .transpose()?,
        unit_price: row
            .get::<_, Option<String>>("unit_price")?
            .map(|value| parse_decimal(&value))
            .transpose()?,
        fx_rate: row
            .get::<_, Option<String>>("fx_rate")?
            .map(|value| parse_decimal(&value))
            .transpose()?,
        lot_id: lot.and_then(|value| {
            uuid::Uuid::parse_str(&value)
                .ok()
                .map(cifra_domain::LotId::from_uuid)
        }),
        category_id: category.and_then(|value| {
            uuid::Uuid::parse_str(&value)
                .ok()
                .map(CategoryId::from_uuid)
        }),
    })
}

/// Filtro del registro. Tutti i campi sono facoltativi e combinabili.
#[derive(Debug, Clone, Default)]
pub struct EntryFilter {
    pub period: Option<Period>,
    pub account_id: Option<AccountId>,
    pub category_id: Option<CategoryId>,
    pub payee_id: Option<PayeeId>,
    pub status: Option<EntryStatus>,
    /// Ricerca libera su descrizione e beneficiario.
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// Riga della vista `v_posting_detail`: la forma comune a registro, rendiconti
/// e Sankey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostingDetail {
    pub posting_id: PostingId,
    pub entry_id: EntryId,
    pub booked_on: NaiveDate,
    pub memo: String,
    pub status: EntryStatus,
    pub source: EntrySource,
    pub account_id: AccountId,
    pub account_kind: cifra_domain::AccountKind,
    pub account_name: String,
    pub amount: Money,
    pub category_id: Option<CategoryId>,
    pub category_name: Option<String>,
    pub category_kind: Option<CategoryKind>,
    pub essential: bool,
    pub payee_id: Option<PayeeId>,
    pub payee_name: Option<String>,
}

fn map_detail(row: &Row<'_>) -> rusqlite::Result<PostingDetail> {
    let posting: String = row.get("posting_id")?;
    let entry: String = row.get("entry_id")?;
    let account: String = row.get("account_id")?;
    let category: Option<String> = row.get("category_id")?;
    let payee: Option<String> = row.get("payee_id")?;
    let currency: String = row.get("currency")?;
    Ok(PostingDetail {
        posting_id: PostingId::from_uuid(
            uuid::Uuid::parse_str(&posting).map_err(conversion_error)?,
        ),
        entry_id: EntryId::from_uuid(uuid::Uuid::parse_str(&entry).map_err(conversion_error)?),
        booked_on: parse_date(&row.get::<_, String>("booked_on")?)?,
        memo: row.get("memo")?,
        status: status_from_str(&row.get::<_, String>("status")?)?,
        source: source_from_str(&row.get::<_, String>("source")?)?,
        account_id: AccountId::from_uuid(
            uuid::Uuid::parse_str(&account).map_err(conversion_error)?,
        ),
        account_kind: kind_from_str(&row.get::<_, String>("account_kind")?)?,
        account_name: row.get("account_name")?,
        amount: Money::from_minor(row.get("amount_minor")?, parse_currency(&currency)?),
        category_id: category.and_then(|value| {
            uuid::Uuid::parse_str(&value)
                .ok()
                .map(CategoryId::from_uuid)
        }),
        category_name: row.get("category_name")?,
        category_kind: row
            .get::<_, Option<String>>("category_kind")?
            .map(|value| category_kind_from_str(&value))
            .transpose()?,
        essential: row.get::<_, Option<i64>>("essential")?.unwrap_or(0) != 0,
        payee_id: payee
            .and_then(|value| uuid::Uuid::parse_str(&value).ok().map(PayeeId::from_uuid)),
        payee_name: row.get("payee_name")?,
    })
}

impl Store {
    /// Inserisce una scrittura bilanciata e la registra nel change log, nella
    /// stessa transazione.
    pub fn insert_entry(&mut self, entry: &JournalEntry) -> Result<(), StoreError> {
        entry.validate()?;
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(entry)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        insert_entry_row(&tx, entry, &created_at)?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "journal_entry",
                entity_id: &entry.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Inserisce più scritture in un'unica transazione (import, dataset).
    pub fn insert_entries(&mut self, entries: &[JournalEntry]) -> Result<(), StoreError> {
        for entry in entries {
            entry.validate()?;
        }
        let (stamp, created_at) = self.stamp();
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        for entry in entries {
            insert_entry_row(&tx, entry, &created_at)?;
            let payload = serde_json::to_string(entry)?;
            crate::log_change(
                &tx,
                device_id,
                crate::ChangeLog {
                    entity: "journal_entry",
                    entity_id: &entry.id.to_string(),
                    op: "insert",
                    payload: Some(&payload),
                    stamp: &stamp,
                    created_at: &created_at,
                },
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn update_entry(&mut self, entry: &JournalEntry) -> Result<(), StoreError> {
        entry.validate()?;
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(entry)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        // Prima si rimuovono i posting: i trigger leggono la testata ancora
        // vecchia e possono scaricare il giorno/beneficiario corretti. Se la
        // testata venisse aggiornata prima, una modifica della data o del
        // beneficiario lascerebbe righe materializzate orfane.
        tx.execute(
            "DELETE FROM posting WHERE entry_id = ?1",
            [entry.id.to_string()],
        )?;
        let changed = tx.execute(
            "UPDATE journal_entry SET booked_on = ?2, value_on = ?3, payee_id = ?4, memo = ?5, \
             status = ?6, source = ?7, import_batch_id = ?8 WHERE id = ?1",
            params![
                entry.id.to_string(),
                fmt_date(entry.booked_on),
                fmt_date(entry.value_on),
                entry.payee_id.map(|value| value.to_string()),
                &entry.memo,
                status_to_str(entry.status),
                source_to_str(entry.source),
                entry.import_batch_id.map(|value| value.to_string())
            ],
        )?;
        if changed == 0 {
            return Err(StoreError::MissingEntity(entry.id.to_string()));
        }
        insert_postings(&tx, entry)?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "journal_entry",
                entity_id: &entry.id.to_string(),
                op: "update",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Elimina una scrittura conservando il payload nel change log: è quello che
    /// rende possibile l'undo e l'audit.
    pub fn delete_entry(&mut self, id: EntryId) -> Result<(), StoreError> {
        let Some(entry) = self.entry(id)? else {
            return Err(StoreError::MissingEntity(id.to_string()));
        };
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(&entry)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute("DELETE FROM journal_entry WHERE id = ?1", [id.to_string()])?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "journal_entry",
                entity_id: &id.to_string(),
                op: "delete",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn entry(&self, id: EntryId) -> Result<Option<JournalEntry>, StoreError> {
        let Some(mut entry) = self
            .connection()
            .query_row(
                "SELECT * FROM journal_entry WHERE id = ?1",
                [id.to_string()],
                map_entry,
            )
            .optional()?
        else {
            return Ok(None);
        };
        entry.postings = self.postings_for(id)?;
        Ok(Some(entry))
    }

    pub fn postings_for(&self, entry_id: EntryId) -> Result<Vec<Posting>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM posting WHERE entry_id = ?1 ORDER BY rowid")?;
        let rows = stmt.query_map([entry_id.to_string()], map_posting)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Registro filtrato, dal più recente.
    pub fn entries(&self, filter: &EntryFilter) -> Result<Vec<JournalEntry>, StoreError> {
        let mut sql = String::from(
            "SELECT DISTINCT e.id FROM journal_entry e LEFT JOIN payee pa ON pa.id = e.payee_id",
        );
        let mut conditions: Vec<String> = Vec::new();
        let mut args: Vec<Value> = Vec::new();

        if filter.account_id.is_some() || filter.category_id.is_some() {
            sql.push_str(" LEFT JOIN posting p ON p.entry_id = e.id");
        }
        if let Some(period) = &filter.period {
            conditions.push("e.booked_on >= ?".into());
            args.push(Value::Text(fmt_date(period.start)));
            conditions.push("e.booked_on <= ?".into());
            args.push(Value::Text(fmt_date(period.end)));
        }
        if let Some(account) = filter.account_id {
            conditions.push("p.account_id = ?".into());
            args.push(Value::Text(account.to_string()));
        }
        if let Some(category) = filter.category_id {
            conditions.push("p.category_id = ?".into());
            args.push(Value::Text(category.to_string()));
        }
        if let Some(payee) = filter.payee_id {
            conditions.push("e.payee_id = ?".into());
            args.push(Value::Text(payee.to_string()));
        }
        if let Some(status) = filter.status {
            conditions.push("e.status = ?".into());
            args.push(Value::Text(status_to_str(status).into()));
        }
        if let Some(search) = &filter.search {
            let needle = format!("%{}%", search.trim().to_lowercase());
            conditions.push("(LOWER(e.memo) LIKE ? OR LOWER(COALESCE(pa.name, '')) LIKE ?)".into());
            args.push(Value::Text(needle.clone()));
            args.push(Value::Text(needle));
        }
        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }
        sql.push_str(" ORDER BY e.booked_on DESC, e.created_at DESC, e.id DESC LIMIT ? OFFSET ?");
        args.push(Value::Integer(i64::from(filter.limit.unwrap_or(200))));
        args.push(Value::Integer(i64::from(filter.offset.unwrap_or(0))));

        let ids: Vec<String> = {
            let mut stmt = self.connection().prepare(&sql)?;
            let rows =
                stmt.query_map(params_from_iter(args.iter()), |row| row.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        let mut entries = Vec::with_capacity(ids.len());
        for id in ids {
            if let Ok(uuid) = uuid::Uuid::parse_str(&id) {
                if let Some(entry) = self.entry(EntryId::from_uuid(uuid))? {
                    entries.push(entry);
                }
            }
        }
        Ok(entries)
    }

    /// Numero di scritture che rispettano il filtro (per la paginazione).
    pub fn count_entries(&self, filter: &EntryFilter) -> Result<u64, StoreError> {
        let mut sql = String::from("SELECT COUNT(DISTINCT e.id) FROM journal_entry e");
        let mut conditions: Vec<String> = Vec::new();
        let mut args: Vec<Value> = Vec::new();
        if filter.account_id.is_some() || filter.category_id.is_some() {
            sql.push_str(" LEFT JOIN posting p ON p.entry_id = e.id");
        }
        if let Some(period) = &filter.period {
            conditions.push("e.booked_on >= ?".into());
            args.push(Value::Text(fmt_date(period.start)));
            conditions.push("e.booked_on <= ?".into());
            args.push(Value::Text(fmt_date(period.end)));
        }
        if let Some(account) = filter.account_id {
            conditions.push("p.account_id = ?".into());
            args.push(Value::Text(account.to_string()));
        }
        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }
        let mut stmt = self.connection().prepare(&sql)?;
        let count: i64 = stmt.query_row(params_from_iter(args.iter()), |row| row.get(0))?;
        Ok(count.max(0) as u64)
    }

    /// Vista piatta dei movimenti: rendiconti, Sankey, budget e patrimonio
    /// leggono tutti da qui.
    pub fn postings_detail(
        &self,
        period: Option<Period>,
    ) -> Result<Vec<PostingDetail>, StoreError> {
        let (sql, args): (&str, Vec<Value>) = match &period {
            Some(period) => (
                "SELECT * FROM v_posting_detail WHERE booked_on >= ? AND booked_on <= ? \
                 ORDER BY booked_on, booking_order, posting_id",
                vec![
                    Value::Text(fmt_date(period.start)),
                    Value::Text(fmt_date(period.end)),
                ],
            ),
            None => (
                "SELECT * FROM v_posting_detail ORDER BY booked_on, booking_order, posting_id",
                Vec::new(),
            ),
        };
        let mut stmt = self.connection().prepare(sql)?;
        let rows = stmt.query_map(params_from_iter(args.iter()), map_detail)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn set_entry_status(&mut self, id: EntryId, status: EntryStatus) -> Result<(), StoreError> {
        self.set_entries_status(&[id], status).map(|_| ())
    }

    /// Cambia lo stato di più scritture in **un'unica transazione**. Se anche
    /// un solo id non esiste, non viene aggiornato nulla: la riconciliazione
    /// non può lasciare un gruppo di movimenti a metà.
    pub fn set_entries_status(
        &mut self,
        ids: &[EntryId],
        status: EntryStatus,
    ) -> Result<usize, StoreError> {
        if ids.is_empty() {
            return Ok(0);
        }
        let (stamp, created_at) = self.stamp();
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        let mut updated = 0_usize;
        let mut seen = std::collections::HashSet::new();
        for id in ids {
            if !seen.insert(*id) {
                continue;
            }
            let changed = tx.execute(
                "UPDATE journal_entry SET status = ?2 WHERE id = ?1",
                params![id.to_string(), status_to_str(status)],
            )?;
            if changed == 0 {
                return Err(StoreError::MissingEntity(id.to_string()));
            }
            crate::log_change(
                &tx,
                device_id,
                crate::ChangeLog {
                    entity: "journal_entry",
                    entity_id: &id.to_string(),
                    op: "update",
                    payload: Some(&format!("{{\"status\":\"{}\"}}", status_to_str(status))),
                    stamp: &stamp,
                    created_at: &created_at,
                },
            )?;
            updated += 1;
        }
        tx.commit()?;
        Ok(updated)
    }

    /// Totali per categoria nel periodo: base dei rendiconti e del Sankey.
    pub fn totals_by_category(
        &self,
        period: Period,
    ) -> Result<BTreeMap<Option<CategoryId>, Money>, StoreError> {
        let details = self.postings_detail(Some(period))?;
        let mut totals: BTreeMap<Option<CategoryId>, Money> = BTreeMap::new();
        for detail in details {
            let category = detail.category_id;
            let entry = totals
                .entry(category)
                .or_insert_with(|| Money::zero(detail.amount.currency()));
            *entry = entry.checked_add(detail.amount)?;
        }
        Ok(totals)
    }
}

pub(crate) fn insert_entry_row(
    tx: &rusqlite::Transaction<'_>,
    entry: &JournalEntry,
    created_at: &str,
) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO journal_entry \
         (id, booked_on, value_on, payee_id, memo, status, source, import_batch_id, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            entry.id.to_string(),
            fmt_date(entry.booked_on),
            fmt_date(entry.value_on),
            entry.payee_id.map(|value| value.to_string()),
            &entry.memo,
            status_to_str(entry.status),
            source_to_str(entry.source),
            entry.import_batch_id.map(|value| value.to_string()),
            created_at
        ],
    )?;
    insert_postings(tx, entry)?;
    Ok(())
}

fn insert_postings(tx: &rusqlite::Transaction<'_>, entry: &JournalEntry) -> Result<(), StoreError> {
    let mut stmt = tx.prepare(
        "INSERT INTO posting \
         (id, entry_id, account_id, amount_minor, currency, quantity, unit_price, fx_rate, lot_id, category_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    for posting in &entry.postings {
        stmt.execute(params![
            posting.id.to_string(),
            posting.entry_id.to_string(),
            posting.account_id.to_string(),
            posting.amount.minor(),
            posting.amount.currency().code(),
            posting.quantity.map(|value| value.to_string()),
            posting.unit_price.map(|value| value.to_string()),
            posting.fx_rate.map(|value| value.to_string()),
            posting.lot_id.map(|value| value.to_string()),
            posting.category_id.map(|value| value.to_string())
        ])?;
    }
    Ok(())
}
