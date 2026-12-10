//! Cronologia delle modifiche (ARC-4): lettura del registro append-only.
//!
//! Il registro esiste dallo schema v1 (`change_log`, protetto da trigger che
//! rifiutano UPDATE e DELETE). Qui c'è solo la lettura con i filtri che la
//! pagina usa; il contenuto non esce dal file cifrato se non per i campi che la
//! pagina mostra (entità, operazione, oggetto, data, dispositivo).
//!
//! Decisioni (E):
//! - E1: il registro non si modifica e non si cancella: la cronologia è
//!   consultazione, non editing.
//! - E2: il filtro di periodo confronta i primi 10 caratteri di `created_at`
//!   (data ISO in UTC), così non dipende dal fuso della macchina.
//! - E3: la ricerca è libera su entità, identificativo e payload, senza
//!   distinguere maiuscole.

use crate::{Store, StoreError};
use chrono::NaiveDate;

/// Filtri della cronologia. Tutti facoltativi tranne il limite.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChangeQuery {
    pub entity: Option<String>,
    pub op: Option<String>,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub search: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

/// Riga del registro, come sta su disco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRow {
    pub seq: i64,
    pub id: String,
    pub device_id: String,
    pub entity: String,
    pub entity_id: String,
    pub op: String,
    pub payload: Option<String>,
    /// RFC 3339 in UTC, come scritto dallo store.
    pub created_at: String,
}

impl Store {
    /// Righe del registro, dalla più recente, con i filtri richiesti.
    pub fn changes(&self, query: &ChangeQuery) -> Result<Vec<ChangeRow>, StoreError> {
        let mut sql = String::from(
            "SELECT seq, id, device_id, entity, entity_id, op, payload, created_at \
             FROM change_log WHERE 1 = 1",
        );
        let mut values: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        if let Some(entity) = &query.entity {
            sql.push_str(" AND entity = ?");
            values.push(Box::new(entity.clone()));
        }
        if let Some(op) = &query.op {
            sql.push_str(" AND op = ?");
            values.push(Box::new(op.clone()));
        }
        if let Some(from) = query.from {
            sql.push_str(" AND substr(created_at, 1, 10) >= ?");
            values.push(Box::new(from.format("%Y-%m-%d").to_string()));
        }
        if let Some(to) = query.to {
            sql.push_str(" AND substr(created_at, 1, 10) <= ?");
            values.push(Box::new(to.format("%Y-%m-%d").to_string()));
        }
        if let Some(search) = query.search.as_ref().filter(|text| !text.trim().is_empty()) {
            sql.push_str(
                " AND (instr(lower(entity), lower(?)) > 0 \
                   OR instr(lower(entity_id), lower(?)) > 0 \
                   OR instr(lower(COALESCE(payload, '')), lower(?)) > 0)",
            );
            let term = search.trim().to_string();
            values.push(Box::new(term.clone()));
            values.push(Box::new(term.clone()));
            values.push(Box::new(term));
        }
        sql.push_str(" ORDER BY seq DESC LIMIT ? OFFSET ?");
        values.push(Box::new(i64::from(query.limit.max(1))));
        values.push(Box::new(i64::from(query.offset)));

        let mut stmt = self.connection().prepare(&sql)?;
        let params: Vec<&dyn rusqlite::ToSql> = values.iter().map(|value| value.as_ref()).collect();
        let rows = stmt.query_map(params.as_slice(), |row| {
            Ok(ChangeRow {
                seq: row.get(0)?,
                id: row.get(1)?,
                device_id: row.get(2)?,
                entity: row.get(3)?,
                entity_id: row.get(4)?,
                op: row.get(5)?,
                payload: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Prima e ultima data del registro (ISO), più il numero di righe.
    pub fn change_span(&self) -> Result<(Option<String>, Option<String>, u64), StoreError> {
        let (first, last, count): (Option<String>, Option<String>, i64) =
            self.connection().query_row(
                "SELECT MIN(created_at), MAX(created_at), COUNT(*) FROM change_log",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
        Ok((first, last, count.max(0) as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn store() -> Store {
        Store::in_memory(SecretKey::from_bytes([44_u8; 32])).unwrap()
    }

    fn log(store: &mut Store, entity: &str, op: &str, payload: &str) {
        let (stamp, created_at) = store.stamp();
        let device_id = store.device_id();
        let tx = store.connection_mut().transaction().unwrap();
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity,
                entity_id: "e-1",
                op,
                payload: Some(payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )
        .unwrap();
        tx.commit().unwrap();
    }

    #[test]
    fn legge_le_righe_dalla_piu_recente() {
        let mut store = store();
        log(&mut store, "account", "insert", "{\"name\":\"Conto\"}");
        log(
            &mut store,
            "journal_entry",
            "insert",
            "{\"memo\":\"Spesa\"}",
        );
        log(
            &mut store,
            "journal_entry",
            "delete",
            "{\"memo\":\"Spesa\"}",
        );
        let rows = store
            .changes(&ChangeQuery {
                limit: 10,
                ..ChangeQuery::default()
            })
            .unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].op, "delete");
        assert_eq!(rows[2].entity, "account");
        assert_eq!(rows[0].device_id, store.device_id().to_string());
        let (_, _, count) = store.change_span().unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn filtra_per_entita_operazione_ricerca_e_data() {
        let mut store = store();
        log(
            &mut store,
            "account",
            "insert",
            "{\"name\":\"Conto corrente\"}",
        );
        log(
            &mut store,
            "journal_entry",
            "insert",
            "{\"memo\":\"Spesa Enel\"}",
        );
        let only_entries = store
            .changes(&ChangeQuery {
                entity: Some("journal_entry".into()),
                limit: 10,
                ..ChangeQuery::default()
            })
            .unwrap();
        assert_eq!(only_entries.len(), 1);

        let only_deletes = store
            .changes(&ChangeQuery {
                op: Some("delete".into()),
                limit: 10,
                ..ChangeQuery::default()
            })
            .unwrap();
        assert!(only_deletes.is_empty());

        let by_text = store
            .changes(&ChangeQuery {
                search: Some("enel".into()),
                limit: 10,
                ..ChangeQuery::default()
            })
            .unwrap();
        assert_eq!(by_text.len(), 1);
        assert_eq!(by_text[0].entity, "journal_entry");

        // La data di oggi è dentro l'intervallo, quella di domani no.
        let today = chrono::Utc::now().date_naive();
        let inside = store
            .changes(&ChangeQuery {
                from: Some(today),
                to: Some(today),
                limit: 10,
                ..ChangeQuery::default()
            })
            .unwrap();
        assert_eq!(inside.len(), 2);
        let outside = store
            .changes(&ChangeQuery {
                from: Some(date(2099, 1, 1)),
                limit: 10,
                ..ChangeQuery::default()
            })
            .unwrap();
        assert!(outside.is_empty());
    }
}
