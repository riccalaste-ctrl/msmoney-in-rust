//! Eventi pianificati della linea della vita (PIA-8).
//!
//! Un evento è un dato dichiarato dall'utente: tipo ed effetto in elenco
//! chiuso, ricorrenza, importo firmato in unità minori, inizio e fine
//! facoltativa, obiettivo collegato facoltativo (sola lettura). Nessun
//! valore viene stimato e nessuna regola fiscale è applicata.

use crate::{conversion_error, fmt_date, parse_currency, parse_date, Store, StoreError};
use cifra_domain::{LifeEvent, LifeEventEffect, LifeEventKind, LifeEventRecurrence};
use rusqlite::params;
use uuid::Uuid;

fn kind_from_str(text: &str) -> rusqlite::Result<LifeEventKind> {
    LifeEventKind::from_key(text)
        .ok_or_else(|| conversion_error(format!("tipo di evento sconosciuto: {text}")))
}

fn effect_from_str(text: &str) -> rusqlite::Result<LifeEventEffect> {
    LifeEventEffect::from_key(text)
        .ok_or_else(|| conversion_error(format!("effetto di evento sconosciuto: {text}")))
}

fn recurrence_from_str(text: &str) -> rusqlite::Result<LifeEventRecurrence> {
    LifeEventRecurrence::from_key(text)
        .ok_or_else(|| conversion_error(format!("ricorrenza di evento sconosciuta: {text}")))
}

impl Store {
    /// Eventi in ordine di data di inizio e nome.
    pub fn life_events(&self) -> Result<Vec<LifeEvent>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM life_event ORDER BY starts_on, name")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            let goal: Option<String> = row.get("goal_id")?;
            Ok(LifeEvent {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                name: row.get("name")?,
                kind: kind_from_str(&row.get::<_, String>("kind")?)?,
                effect: effect_from_str(&row.get::<_, String>("effect")?)?,
                recurrence: recurrence_from_str(&row.get::<_, String>("recurrence")?)?,
                amount: cifra_money::Money::from_minor(
                    row.get::<_, i64>("amount_minor")?,
                    currency,
                ),
                starts_on: parse_date(&row.get::<_, String>("starts_on")?)?,
                ends_on: match row.get::<_, Option<String>>("ends_on")? {
                    Some(text) if !text.trim().is_empty() => Some(parse_date(&text)?),
                    _ => None,
                },
                goal_id: goal.and_then(|value| Uuid::parse_str(&value).ok()),
                note: row.get("note")?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Inserisce o aggiorna un evento: l'identificativo resta quello scelto.
    pub fn upsert_life_event(&mut self, event: &LifeEvent) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO life_event (id, name, kind, effect, recurrence, amount_minor, currency, starts_on, ends_on, goal_id, note, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12) \
             ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, kind = excluded.kind, effect = excluded.effect, \
             recurrence = excluded.recurrence, amount_minor = excluded.amount_minor, \
             currency = excluded.currency, starts_on = excluded.starts_on, \
             ends_on = excluded.ends_on, goal_id = excluded.goal_id, note = excluded.note",
            params![
                event.id.to_string(),
                &event.name,
                event.kind.key(),
                event.effect.key(),
                event.recurrence.key(),
                event.amount.minor(),
                event.amount.currency().code(),
                fmt_date(event.starts_on),
                event.ends_on.map(fmt_date),
                event.goal_id.map(|id| id.to_string()),
                &event.note,
                chrono::Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    /// Cancella un evento; errore se non esiste.
    pub fn delete_life_event(&mut self, id: &str) -> Result<(), StoreError> {
        let removed = self
            .connection()
            .execute("DELETE FROM life_event WHERE id = ?1", params![id])?;
        if removed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }
}
