//! Categorie analitiche e beneficiari.

use crate::{conversion_error, fmt_date, Store, StoreError};
use chrono::NaiveDate;
use cifra_domain::{Category, CategoryId, CategoryKind, PayeeId};
use rusqlite::{params, OptionalExtension, Row};
use uuid::Uuid;

/// Utilizzo di una categoria (guardia per l'eliminazione).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryUsage {
    pub postings: i64,
}

pub(crate) fn category_kind_to_str(kind: CategoryKind) -> &'static str {
    match kind {
        CategoryKind::Income => "income",
        CategoryKind::Expense => "expense",
        CategoryKind::Transfer => "transfer",
        CategoryKind::Other => "other",
    }
}

pub(crate) fn category_kind_from_str(text: &str) -> rusqlite::Result<CategoryKind> {
    match text {
        "income" => Ok(CategoryKind::Income),
        "expense" => Ok(CategoryKind::Expense),
        "transfer" => Ok(CategoryKind::Transfer),
        "other" => Ok(CategoryKind::Other),
        other => Err(conversion_error(format!("categoria sconosciuta: {other}"))),
    }
}

fn map_category(row: &Row<'_>) -> rusqlite::Result<Category> {
    let id: String = row.get("id")?;
    let parent: Option<String> = row.get("parent_id")?;
    Ok(Category {
        id: CategoryId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
        parent_id: parent.and_then(|value| {
            uuid::Uuid::parse_str(&value)
                .ok()
                .map(CategoryId::from_uuid)
        }),
        name: row.get("name")?,
        kind: category_kind_from_str(&row.get::<_, String>("kind")?)?,
        essential: row.get::<_, i64>("essential")? != 0,
    })
}

impl Store {
    pub fn insert_category(&mut self, category: &Category) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO category (id, parent_id, name, kind, essential) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                category.id.to_string(),
                category.parent_id.map(|value| value.to_string()),
                &category.name,
                category_kind_to_str(category.kind),
                i64::from(category.essential)
            ],
        )?;
        Ok(())
    }

    pub fn categories(&self) -> Result<Vec<Category>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM category ORDER BY kind, name")?;
        let rows = stmt.query_map([], map_category)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn category(&self, id: CategoryId) -> Result<Option<Category>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT * FROM category WHERE id = ?1",
                [id.to_string()],
                map_category,
            )
            .optional()?)
    }

    pub fn category_by_name(&self, name: &str) -> Result<Option<Category>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT * FROM category WHERE name = ?1 COLLATE NOCASE",
                [name],
                map_category,
            )
            .optional()?)
    }

    pub fn delete_category(&mut self, id: CategoryId) -> Result<(), StoreError> {
        self.connection()
            .execute("DELETE FROM category WHERE id = ?1", [id.to_string()])?;
        Ok(())
    }

    /// Restituisce il beneficiario con quel nome, creandolo se manca.
    /// Il nome è la chiave naturale: evita duplicati "Esselunga"/"esselunga".
    pub fn ensure_payee(&mut self, name: &str) -> Result<PayeeId, StoreError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(StoreError::Conflict("nome del beneficiario vuoto".into()));
        }
        if let Some(existing) = self.payee_by_name(trimmed)? {
            return Ok(existing);
        }
        let id = PayeeId::new();
        self.connection().execute(
            "INSERT INTO payee (id, name) VALUES (?1, ?2)",
            params![id.to_string(), trimmed],
        )?;
        Ok(id)
    }

    pub fn payee_by_name(&self, name: &str) -> Result<Option<PayeeId>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id FROM payee WHERE name = ?1 COLLATE NOCASE",
                [name],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .and_then(|value| uuid::Uuid::parse_str(&value).ok())
            .map(PayeeId::from_uuid))
    }

    pub fn payees(&self) -> Result<Vec<(PayeeId, String)>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT id, name FROM payee ORDER BY name")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            Ok((
                PayeeId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
                row.get::<_, String>(1)?,
            ))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Inserisce un beneficiario con un ID già deciso: lo usa l'undo per
    /// ricreare esattamente l'anagrafica che l'operazione aveva creato.
    pub fn insert_payee(&mut self, id: PayeeId, name: &str) -> Result<(), StoreError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(StoreError::Conflict("nome del beneficiario vuoto".into()));
        }
        self.connection().execute(
            "INSERT INTO payee (id, name) VALUES (?1, ?2)",
            params![id.to_string(), trimmed],
        )?;
        Ok(())
    }

    /// Unisce due beneficiari: le scritture del secondo passano al primo e il
    /// secondo viene eliminato. Atomico: o si spostano tutte, o nessuna.
    pub fn merge_payee(&mut self, keep: PayeeId, merge: PayeeId) -> Result<u64, StoreError> {
        if keep == merge {
            return Err(StoreError::Conflict(
                "un beneficiario non può essere unito a se stesso".into(),
            ));
        }
        let exists = |connection: &rusqlite::Connection, id: PayeeId| -> Result<bool, StoreError> {
            let found: i64 = connection.query_row(
                "SELECT COUNT(*) FROM payee WHERE id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )?;
            Ok(found > 0)
        };
        let tx = self.connection_mut().transaction()?;
        if !exists(&tx, keep)? {
            return Err(StoreError::MissingEntity(keep.to_string()));
        }
        if !exists(&tx, merge)? {
            return Err(StoreError::MissingEntity(merge.to_string()));
        }
        let moved = tx.execute(
            "UPDATE journal_entry SET payee_id = ?1 WHERE payee_id = ?2",
            params![keep.to_string(), merge.to_string()],
        )?;
        tx.execute("DELETE FROM payee WHERE id = ?1", [merge.to_string()])?;
        tx.commit()?;
        Ok(moved as u64)
    }

    /// Elimina un beneficiario solo se nessuna scrittura lo referenzia più:
    /// l'ordine delle operazioni inverse garantisce che le scritture siano già
    /// state ripristinate prima di questo passaggio.
    pub fn delete_payee(&mut self, id: PayeeId) -> Result<(), StoreError> {
        let used: i64 = self.connection().query_row(
            "SELECT COUNT(*) FROM journal_entry WHERE payee_id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )?;
        if used > 0 {
            return Err(StoreError::Conflict(
                "il beneficiario è ancora usato da una scrittura".into(),
            ));
        }
        let changed = self
            .connection()
            .execute("DELETE FROM payee WHERE id = ?1", [id.to_string()])?;
        if changed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }

    /// Conta le scritture che usano una categoria (guardia per l'eliminazione).
    pub fn category_usage(&self, id: CategoryId) -> Result<CategoryUsage, StoreError> {
        let postings = self.connection().query_row(
            "SELECT COUNT(*) FROM posting WHERE category_id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )?;
        Ok(CategoryUsage { postings })
    }

    /// Tutti i tag, ordinati per nome (minuscolo/normale).
    pub fn tags(&self) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT id, name FROM tag ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Coppie (categoria, tag) assegnate.
    pub fn category_tags(&self) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT category_id, tag_id FROM category_tag ORDER BY category_id")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Restituisce il tag con quel nome (senza distinzione di maiuscole),
    /// creandolo se manca: il nome è la chiave naturale del tag.
    pub fn ensure_tag(&mut self, name: &str) -> Result<String, StoreError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(StoreError::Conflict("nome del tag vuoto".into()));
        }
        let existing: Option<String> = self
            .connection()
            .query_row(
                "SELECT id FROM tag WHERE name = ?1 COLLATE NOCASE",
                [trimmed],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            return Ok(id);
        }
        let id = Uuid::now_v7().to_string();
        self.connection().execute(
            "INSERT INTO tag (id, name) VALUES (?1, ?2)",
            params![id, trimmed],
        )?;
        Ok(id)
    }

    /// Assegna un tag a una categoria. Idempotente; rifiuta entità inesistenti.
    pub fn assign_tag(&mut self, category: CategoryId, tag_id: &str) -> Result<(), StoreError> {
        if self.category(category)?.is_none() {
            return Err(StoreError::MissingEntity(category.to_string()));
        }
        let tag_exists: Option<String> = self
            .connection()
            .query_row("SELECT id FROM tag WHERE id = ?1", [tag_id], |row| {
                row.get(0)
            })
            .optional()?;
        if tag_exists.is_none() {
            return Err(StoreError::MissingEntity(tag_id.to_string()));
        }
        self.connection().execute(
            "INSERT OR IGNORE INTO category_tag (category_id, tag_id) VALUES (?1, ?2)",
            params![category.to_string(), tag_id],
        )?;
        Ok(())
    }

    /// Toglie un tag da una categoria.
    pub fn unassign_tag(&mut self, category: CategoryId, tag_id: &str) -> Result<(), StoreError> {
        self.connection().execute(
            "DELETE FROM category_tag WHERE category_id = ?1 AND tag_id = ?2",
            params![category.to_string(), tag_id],
        )?;
        Ok(())
    }

    /// Cancella un tag rimasto senza categorie. Restituisce `true` se è stato
    /// tolto: un tag senza categorie non è un dato, è un residuo.
    pub fn delete_tag_if_unused(&mut self, tag_id: &str) -> Result<bool, StoreError> {
        let used: i64 = self.connection().query_row(
            "SELECT COUNT(*) FROM category_tag WHERE tag_id = ?1",
            [tag_id],
            |row| row.get(0),
        )?;
        if used > 0 {
            return Ok(false);
        }
        let changed = self
            .connection()
            .execute("DELETE FROM tag WHERE id = ?1", [tag_id])?;
        Ok(changed > 0)
    }

    /// Marca una categoria come essenziale o discrezionale.
    pub fn set_category_essential(
        &mut self,
        category: CategoryId,
        essential: bool,
    ) -> Result<(), StoreError> {
        let changed = self.connection().execute(
            "UPDATE category SET essential = ?2 WHERE id = ?1",
            params![category.to_string(), i64::from(essential)],
        )?;
        if changed == 0 {
            return Err(StoreError::MissingEntity(category.to_string()));
        }
        Ok(())
    }

    /// Prima data con movimenti: serve per lo slider "macchina del tempo".
    pub fn first_entry_date(&self) -> Result<Option<NaiveDate>, StoreError> {
        let value: Option<String> = self
            .connection()
            .query_row("SELECT MIN(booked_on) FROM journal_entry", [], |row| {
                row.get(0)
            })
            .optional()?
            .flatten();
        value
            .map(|text| crate::parse_date(&text))
            .transpose()
            .map_err(StoreError::from)
    }

    /// Data dell'ultima scrittura registrata.
    pub fn last_entry_date(&self) -> Result<Option<NaiveDate>, StoreError> {
        let value: Option<String> = self
            .connection()
            .query_row("SELECT MAX(booked_on) FROM journal_entry", [], |row| {
                row.get(0)
            })
            .optional()?
            .flatten();
        value
            .map(|text| crate::parse_date(&text))
            .transpose()
            .map_err(StoreError::from)
    }

    /// Data formattata per la UI (gg/mm/aaaa).
    pub fn format_date_it(date: NaiveDate) -> String {
        fmt_date(date)
    }
}
