//! Batch di import, righe e regole di categorizzazione.

use crate::{conversion_error, fmt_date, parse_currency, parse_date, Store, StoreError};
use cifra_domain::{
    BatchStatus, CategoryId, CategoryRule, ImportBatch, ImportRow, JournalEntry, RuleKind,
};
use cifra_money::Money;
use rusqlite::{params, OptionalExtension, Row};
use std::collections::HashSet;
use uuid::Uuid;

fn status_to_str(status: BatchStatus) -> &'static str {
    match status {
        BatchStatus::Draft => "draft",
        BatchStatus::Committed => "committed",
        BatchStatus::Undone => "undone",
    }
}

fn status_from_str(text: &str) -> rusqlite::Result<BatchStatus> {
    match text {
        "draft" => Ok(BatchStatus::Draft),
        "committed" => Ok(BatchStatus::Committed),
        "undone" => Ok(BatchStatus::Undone),
        other => Err(conversion_error(format!(
            "stato batch sconosciuto: {other}"
        ))),
    }
}

fn rule_kind_to_str(kind: RuleKind) -> &'static str {
    match kind {
        RuleKind::Contains => "contains",
        RuleKind::StartsWith => "starts_with",
        RuleKind::Exact => "exact",
    }
}

fn rule_kind_from_str(text: &str) -> rusqlite::Result<RuleKind> {
    match text {
        "contains" => Ok(RuleKind::Contains),
        "starts_with" => Ok(RuleKind::StartsWith),
        "exact" => Ok(RuleKind::Exact),
        other => Err(conversion_error(format!(
            "tipo regola sconosciuto: {other}"
        ))),
    }
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<ImportRow> {
    let id: String = row.get("id")?;
    let batch: String = row.get("batch_id")?;
    let category: Option<String> = row.get("candidate_category_id")?;
    let currency = parse_currency(&row.get::<_, String>("currency")?)?;
    Ok(ImportRow {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        batch_id: Uuid::parse_str(&batch).map_err(conversion_error)?,
        booked_on: parse_date(&row.get::<_, String>("booked_on")?)?,
        amount: Money::from_minor(row.get::<_, i64>("amount_minor")?, currency),
        description: row.get("description")?,
        payee: row.get("payee")?,
        candidate_category_id: category
            .and_then(|value| Uuid::parse_str(&value).ok())
            .map(CategoryId::from_uuid),
        fingerprint: row.get("fingerprint")?,
        duplicate: row.get::<_, i64>("duplicate")? != 0,
    })
}

impl Store {
    pub fn create_import_batch(&mut self, batch: &ImportBatch) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO import_batch (id, source_name, format, imported_at, row_count, status) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                batch.id.to_string(),
                &batch.source_name,
                &batch.format,
                &batch.imported_at,
                i64::from(batch.row_count),
                status_to_str(batch.status)
            ],
        )?;
        Ok(())
    }

    pub fn set_batch_status(&mut self, id: Uuid, status: BatchStatus) -> Result<(), StoreError> {
        self.connection().execute(
            "UPDATE import_batch SET status = ?2 WHERE id = ?1",
            params![id.to_string(), status_to_str(status)],
        )?;
        Ok(())
    }

    pub fn add_import_rows(&mut self, rows: &[ImportRow]) -> Result<(), StoreError> {
        let tx = self.connection_mut().transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO import_row (id, batch_id, booked_on, amount_minor, currency, description, \
                 payee, candidate_category_id, fingerprint, duplicate) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for row in rows {
                stmt.execute(params![
                    row.id.to_string(),
                    row.batch_id.to_string(),
                    fmt_date(row.booked_on),
                    row.amount.minor(),
                    row.amount.currency().code(),
                    &row.description,
                    &row.payee,
                    row.candidate_category_id.map(|value| value.to_string()),
                    &row.fingerprint,
                    i64::from(row.duplicate)
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Conferma un import in **un'unica transazione**: batch, righe, scritture e
    /// change log. Se una qualsiasi parte fallisce non resta nulla a metà.
    pub fn commit_import_batch(
        &mut self,
        batch: &ImportBatch,
        rows: &[ImportRow],
        entries: &[JournalEntry],
    ) -> Result<(), StoreError> {
        for entry in entries {
            entry.validate()?;
        }
        let (stamp, created_at) = self.stamp();
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO import_batch (id, source_name, format, imported_at, row_count, status) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                batch.id.to_string(),
                &batch.source_name,
                &batch.format,
                &batch.imported_at,
                i64::from(batch.row_count),
                "draft"
            ],
        )?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO import_row (id, batch_id, booked_on, amount_minor, currency, description, \
                 payee, candidate_category_id, fingerprint, duplicate) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for row in rows {
                stmt.execute(params![
                    row.id.to_string(),
                    row.batch_id.to_string(),
                    fmt_date(row.booked_on),
                    row.amount.minor(),
                    row.amount.currency().code(),
                    &row.description,
                    &row.payee,
                    row.candidate_category_id.map(|value| value.to_string()),
                    &row.fingerprint,
                    i64::from(row.duplicate)
                ])?;
            }
        }
        for entry in entries {
            crate::entries::insert_entry_row(&tx, entry, &created_at)?;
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
        tx.execute(
            "UPDATE import_batch SET status = 'committed' WHERE id = ?1",
            [batch.id.to_string()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Annulla un intero batch di import in un'unica transazione.
    ///
    /// Le scritture importate vengono eliminate (con le loro postings), i log
    /// generati dall'import vengono ritirati insieme a loro e il batch passa a
    /// `undone`. Il log è append-only per le operazioni normali: l'undo del
    /// batch è l'unica eccezione controllata, perché deve riportare l'archivio
    /// esattamente allo stato precedente all'import. Se una verifica fallisce,
    /// la transazione non lascia né movimenti né log a metà.
    pub fn undo_import_batch(&mut self, id: Uuid) -> Result<usize, StoreError> {
        let tx = self.connection_mut().transaction()?;
        let status: Option<String> = tx
            .query_row(
                "SELECT status FROM import_batch WHERE id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        match status.as_deref() {
            Some("committed") => {}
            Some("undone") => {
                return Err(StoreError::Conflict(
                    "questo batch è già stato annullato".into(),
                ))
            }
            Some(_) => {
                return Err(StoreError::Conflict(
                    "questo batch non è ancora confermato".into(),
                ))
            }
            None => return Err(StoreError::MissingEntity(id.to_string())),
        }
        let entry_ids: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT id FROM journal_entry WHERE import_batch_id = ?1 ORDER BY booked_on, id",
            )?;
            let rows = stmt.query_map([id.to_string()], |row| row.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        if !entry_ids.is_empty() {
            // Il trigger impedisce le cancellazioni normali; qui va sospeso
            // dentro la stessa transazione e ripristinato prima del commit.
            tx.execute("DROP TRIGGER IF EXISTS trg_change_log_no_delete", [])?;
            {
                let mut stmt = tx.prepare(
                    "DELETE FROM change_log WHERE entity = 'journal_entry' AND entity_id = ?1",
                )?;
                for entry_id in &entry_ids {
                    stmt.execute([entry_id])?;
                }
            }
            tx.execute(
                "CREATE TRIGGER trg_change_log_no_delete \
                 BEFORE DELETE ON change_log \
                 BEGIN \
                     SELECT RAISE(ABORT, 'change_log e append-only'); \
                 END",
                [],
            )?;
            // L'undo rimuove le righe di change_log del batch: la sequenza
            // materializzata deve tornare al massimo realmente presente.
            tx.execute(
                "UPDATE materialized_state SET last_change_seq = \
                 COALESCE((SELECT MAX(seq) FROM change_log), 0) WHERE id = 1",
                [],
            )?;
            // I lotti aperti dalle scritture del batch non devono restare
            // orfani: senza le scritture non sarebbero più ricostruibili.
            tx.execute(
                "DELETE FROM lot WHERE opened_entry_id IN (\
                 SELECT id FROM journal_entry WHERE import_batch_id = ?1)",
                [id.to_string()],
            )?;
            tx.execute(
                "DELETE FROM journal_entry WHERE import_batch_id = ?1",
                [id.to_string()],
            )?;
        }
        tx.execute(
            "UPDATE import_batch SET status = 'undone' WHERE id = ?1",
            [id.to_string()],
        )?;
        tx.commit()?;
        Ok(entry_ids.len())
    }

    /// Profilo di mappatura salvato per una firma di intestazione.
    pub fn import_profile(&self, signature: &str) -> Result<Option<(String, String)>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT name, profile_json FROM import_profile WHERE signature = ?1",
                [signature],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    }

    /// Salva o aggiorna il profilo per una firma di intestazione.
    pub fn save_import_profile(
        &mut self,
        signature: &str,
        name: &str,
        profile_json: &str,
        updated_at: &str,
    ) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO import_profile (signature, name, profile_json, updated_at) \
             VALUES (?1, ?2, ?3, ?4) \
             ON CONFLICT(signature) DO UPDATE SET name = excluded.name, \
                 profile_json = excluded.profile_json, updated_at = excluded.updated_at",
            params![signature, name, profile_json, updated_at],
        )?;
        Ok(())
    }

    pub fn import_rows(&self, batch: Uuid) -> Result<Vec<ImportRow>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM import_row WHERE batch_id = ?1 ORDER BY booked_on, id")?;
        let rows = stmt.query_map([batch.to_string()], map_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn import_batches(&self) -> Result<Vec<ImportBatch>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM import_batch ORDER BY imported_at DESC")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            Ok(ImportBatch {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                source_name: row.get("source_name")?,
                format: row.get("format")?,
                imported_at: row.get("imported_at")?,
                row_count: row.get::<_, i64>("row_count")? as u32,
                status: status_from_str(&row.get::<_, String>("status")?)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Impronte dei soli batch confermati: un batch annullato non deve rendere
    /// duplicato un movimento che l'utente può reimportare.
    pub fn known_fingerprints(&self) -> Result<HashSet<String>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT r.fingerprint FROM import_row r \
             JOIN import_batch b ON b.id = r.batch_id \
             WHERE b.status = 'committed'",
        )?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<Result<HashSet<_>, _>>()?)
    }

    pub fn insert_rule(&mut self, rule: &CategoryRule) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO category_rule (id, priority, kind, pattern, category_id, min_minor, max_minor, enabled) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                rule.id.to_string(),
                rule.priority,
                rule_kind_to_str(rule.kind),
                &rule.pattern,
                rule.category_id.to_string(),
                rule.min_minor,
                rule.max_minor,
                i64::from(rule.enabled)
            ],
        )?;
        Ok(())
    }

    /// Inserisce o aggiorna una regola esistente. La UI usa lo stesso percorso
    /// per creare e per modificare, senza duplicare la regola.
    pub fn save_rule(&mut self, rule: &CategoryRule) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO category_rule (id, priority, kind, pattern, category_id, min_minor, max_minor, enabled) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
             ON CONFLICT(id) DO UPDATE SET priority = excluded.priority, kind = excluded.kind, \
                 pattern = excluded.pattern, category_id = excluded.category_id, \
                 min_minor = excluded.min_minor, max_minor = excluded.max_minor, enabled = excluded.enabled",
            params![
                rule.id.to_string(),
                rule.priority,
                rule_kind_to_str(rule.kind),
                &rule.pattern,
                rule.category_id.to_string(),
                rule.min_minor,
                rule.max_minor,
                i64::from(rule.enabled)
            ],
        )?;
        Ok(())
    }

    pub fn delete_rule(&mut self, id: Uuid) -> Result<(), StoreError> {
        let changed = self
            .connection()
            .execute("DELETE FROM category_rule WHERE id = ?1", [id.to_string()])?;
        if changed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }

    pub fn rules(&self) -> Result<Vec<CategoryRule>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM category_rule ORDER BY priority, pattern")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let category: String = row.get("category_id")?;
            Ok(CategoryRule {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                priority: row.get("priority")?,
                kind: rule_kind_from_str(&row.get::<_, String>("kind")?)?,
                pattern: row.get("pattern")?,
                category_id: CategoryId::from_uuid(
                    Uuid::parse_str(&category).map_err(conversion_error)?,
                ),
                min_minor: row.get("min_minor")?,
                max_minor: row.get("max_minor")?,
                enabled: row.get::<_, i64>("enabled")? != 0,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn set_rule_enabled(&mut self, id: Uuid, enabled: bool) -> Result<(), StoreError> {
        self.connection().execute(
            "UPDATE category_rule SET enabled = ?2 WHERE id = ?1",
            params![id.to_string(), i64::from(enabled)],
        )?;
        Ok(())
    }

    /// Prima regola che vince, nell'ordine di applicazione (priorità, pattern).
    /// Serve anche a spiegare l'esito su un movimento reale, non solo in import.
    pub fn matching_rule(
        &self,
        description: &str,
        amount: &Money,
    ) -> Result<Option<CategoryRule>, StoreError> {
        Ok(self
            .rules()?
            .into_iter()
            .find(|rule| rule.matches(description, amount)))
    }

    /// Applica le regole in ordine di priorità. Restituisce la categoria e la
    /// spiegazione da mostrare all'utente ("regola: contiene «esselunga»").
    pub fn categorise(
        &self,
        description: &str,
        amount: &Money,
    ) -> Result<Option<(CategoryId, String)>, StoreError> {
        Ok(self.matching_rule(description, amount)?.map(|rule| {
            let explanation = format!(
                "regola: {} «{}»",
                match rule.kind {
                    RuleKind::Contains => "contiene",
                    RuleKind::StartsWith => "inizia con",
                    RuleKind::Exact => "uguale a",
                },
                rule.pattern
            );
            (rule.category_id, explanation)
        }))
    }
}
