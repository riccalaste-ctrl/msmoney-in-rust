//! Tag detraibile o deducibile su un movimento (FIS-5).
//!
//! Decisioni (E):
//! - E1: un movimento porta al massimo un tag; riassegnarlo sostituisce quello
//!   precedente nella stessa transazione, senza righe orfane.
//! - E2: lo store salva solo il tag e la nota; gli importi riconosciuti li
//!   deriva il motore dalle regole verificate, mai il database.
//! - E3: l'importo del movimento è la somma firmata delle scritture sui conti
//!   di spesa (costo), non la somma di tutte le scritture (che è zero).
//! - E4: tag e rimozione scrivono una riga nel registro delle modifiche, così
//!   la cronologia resta vera.

use crate::ChangeLog;
use crate::{Store, StoreError};
use rusqlite::Connection;

/// Tag ammessi, nell'ordine del catalogo.
pub const DEDUCTIBLE_TAGS: [&str; 5] = [
    "health",
    "mortgage_interest",
    "insurance",
    "pension",
    "other",
];

/// Un movimento dell'anno con il suo tag, se ne ha uno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaggedEntry {
    pub entry_id: String,
    pub booked_on: String,
    pub title: String,
    pub amount_minor: i64,
    pub currency: String,
    pub tag: Option<String>,
    pub note: String,
}

fn validate_tag(tag: &str) -> Result<(), StoreError> {
    if DEDUCTIBLE_TAGS.contains(&tag) {
        Ok(())
    } else {
        Err(StoreError::Conflict(format!("tag sconosciuto: {tag}")))
    }
}

fn aggregate(conn: &Connection, year: i32) -> Result<Vec<TaggedEntry>, StoreError> {
    let from = format!("{year:04}-01-01");
    let to = format!("{year:04}-12-31");
    let mut statement = conn.prepare(
        "SELECT e.id, e.booked_on,
                COALESCE(NULLIF(e.memo, ''), p.name, c.name, e.id),
                COALESCE((SELECT SUM(-po.amount_minor) FROM posting po
                          JOIN account a ON a.id = po.account_id
                          WHERE po.entry_id = e.id AND a.kind = 'expense'), 0),
                COALESCE((SELECT po.currency FROM posting po WHERE po.entry_id = e.id LIMIT 1), 'EUR'),
                t.tag, COALESCE(t.note, '')
         FROM journal_entry e
         LEFT JOIN payee p ON p.id = e.payee_id
         LEFT JOIN posting pc ON pc.entry_id = e.id AND pc.category_id IS NOT NULL
         LEFT JOIN category c ON c.id = pc.category_id
         LEFT JOIN entry_deductible_tag t ON t.entry_id = e.id
         WHERE e.booked_on >= ?1 AND e.booked_on <= ?2
         GROUP BY e.id
         ORDER BY e.booked_on DESC, e.id DESC",
    )?;
    let rows = statement.query_map(rusqlite::params![from, to], |row| {
        Ok(TaggedEntry {
            entry_id: row.get(0)?,
            booked_on: row.get(1)?,
            title: row.get(2)?,
            amount_minor: row.get(3)?,
            currency: row.get(4)?,
            tag: row.get(5)?,
            note: row.get(6)?,
        })
    })?;
    let mut entries = Vec::new();
    for row in rows {
        entries.push(row?);
    }
    Ok(entries)
}

impl Store {
    /// Movimenti dell'anno d'imposta (per data di registrazione) con il tag.
    pub fn deductible_entries(&self, year: i32) -> Result<Vec<TaggedEntry>, StoreError> {
        aggregate(self.connection(), year)
    }

    /// Anni che hanno almeno un movimento con un tag.
    pub fn deductible_years(&self) -> Result<Vec<i32>, StoreError> {
        let conn = self.connection();
        let mut statement = conn.prepare(
            "SELECT DISTINCT CAST(substr(e.booked_on, 1, 4) AS INTEGER) AS y
             FROM entry_deductible_tag t
             JOIN journal_entry e ON e.id = t.entry_id
             ORDER BY y DESC",
        )?;
        let rows = statement.query_map([], |row| row.get::<_, i32>(0))?;
        let mut years = Vec::new();
        for row in rows {
            years.push(row?);
        }
        Ok(years)
    }

    /// Assegna (o sostituisce) il tag di un movimento e lo registra.
    pub fn set_deductible_tag(
        &mut self,
        entry_id: &str,
        tag: &str,
        note: &str,
    ) -> Result<(), StoreError> {
        validate_tag(tag)?;
        let exists: i64 = self.connection().query_row(
            "SELECT COUNT(*) FROM journal_entry WHERE id = ?1",
            [entry_id],
            |row| row.get(0),
        )?;
        if exists == 0 {
            return Err(StoreError::NotFound(format!("movimento {entry_id}")));
        }
        let previous: Option<String> = self
            .connection()
            .query_row(
                "SELECT tag FROM entry_deductible_tag WHERE entry_id = ?1",
                [entry_id],
                |row| row.get(0),
            )
            .ok();
        let (stamp, created_at) = self.stamp();
        let device_id = self.device_id;
        let payload =
            serde_json::json!({ "entry_id": entry_id, "tag": tag, "note": note }).to_string();
        let op = if previous.is_some() {
            "update"
        } else {
            "insert"
        };
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO entry_deductible_tag (entry_id, tag, note, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT(entry_id) DO UPDATE SET tag = excluded.tag, note = excluded.note,
                                                updated_at = excluded.updated_at",
            rusqlite::params![entry_id, tag, note, created_at],
        )?;
        crate::log_change(
            &tx,
            device_id,
            ChangeLog {
                entity: "deductible_tag",
                entity_id: entry_id,
                op,
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Toglie il tag a un movimento. Senza tag la riga non esiste: niente errore.
    pub fn clear_deductible_tag(&mut self, entry_id: &str) -> Result<bool, StoreError> {
        let (stamp, created_at) = self.stamp();
        let device_id = self.device_id;
        let payload = serde_json::json!({ "entry_id": entry_id }).to_string();
        let tx = self.connection_mut().transaction()?;
        let removed = tx.execute(
            "DELETE FROM entry_deductible_tag WHERE entry_id = ?1",
            [entry_id],
        )?;
        if removed > 0 {
            crate::log_change(
                &tx,
                device_id,
                ChangeLog {
                    entity: "deductible_tag",
                    entity_id: entry_id,
                    op: "delete",
                    payload: Some(&payload),
                    stamp: &stamp,
                    created_at: &created_at,
                },
            )?;
        }
        tx.commit()?;
        Ok(removed > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, JournalEntry};
    use cifra_money::{Currency, Money};

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn store_with_entry() -> (Store, String) {
        let mut store = Store::in_memory(SecretKey::from_bytes([53_u8; 32])).unwrap();
        let checking = Account::new(AccountKind::Asset, "Conto", Currency::EUR, day(2026, 1, 1));
        let expenses = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            day(2026, 1, 1),
        );
        store.insert_account(&checking).unwrap();
        store.insert_account(&expenses).unwrap();
        // La parte economica è la scrittura sul conto di spesa: quella che il
        // prospetto somma. Un giro fra due conti non ha importo economico.
        let entry = JournalEntry::transfer(
            day(2026, 3, 4),
            checking.id,
            expenses.id,
            Money::from_minor(25_000, Currency::EUR),
            "Visita specialistica",
        )
        .unwrap();
        store.insert_entry(&entry).unwrap();
        let id = entry.id.to_string();
        (store, id)
    }

    #[test]
    fn il_tag_si_assegna_si_sostituisce_e_si_toglie() {
        let (mut store, entry_id) = store_with_entry();
        assert!(store.deductible_entries(2026).unwrap()[0].tag.is_none());

        store
            .set_deductible_tag(&entry_id, "health", "ricevuta 12")
            .unwrap();
        let rows = store.deductible_entries(2026).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].tag.as_deref(), Some("health"));
        assert_eq!(rows[0].note, "ricevuta 12");
        assert_eq!(rows[0].amount_minor, 25_000);
        assert_eq!(store.deductible_years().unwrap(), vec![2026]);

        // Riassegnare sostituisce: una sola riga, nessun duplicato.
        store
            .set_deductible_tag(&entry_id, "insurance", "")
            .unwrap();
        let rows = store.deductible_entries(2026).unwrap();
        assert_eq!(rows[0].tag.as_deref(), Some("insurance"));
        assert_eq!(rows[0].note, "");

        // Tag sconosciuto e movimento inesistente sono errori, non silenzi.
        assert!(store.set_deductible_tag(&entry_id, "boh", "").is_err());
        assert!(store
            .set_deductible_tag("inesistente", "health", "")
            .is_err());

        assert!(store.clear_deductible_tag(&entry_id).unwrap());
        assert!(!store.clear_deductible_tag(&entry_id).unwrap());
        assert!(store.deductible_entries(2026).unwrap()[0].tag.is_none());
    }

    #[test]
    fn i_tag_scrivono_nel_registro_e_restano_per_anno() {
        let (mut store, entry_id) = store_with_entry();
        store.set_deductible_tag(&entry_id, "health", "").unwrap();
        store.set_deductible_tag(&entry_id, "pension", "").unwrap();
        store.clear_deductible_tag(&entry_id).unwrap();
        let log = store
            .changes(&crate::ChangeQuery {
                entity: None,
                op: None,
                from: None,
                to: None,
                search: None,
                limit: 50,
                offset: 0,
            })
            .unwrap();
        let tags: Vec<&str> = log
            .iter()
            .filter(|record| record.entity == "deductible_tag")
            .map(|record| record.op.as_str())
            .collect();
        assert_eq!(tags, vec!["delete", "update", "insert"]);
        assert!(store.deductible_entries(2025).unwrap().is_empty());
        assert!(store.deductible_years().unwrap().is_empty());
    }
}
