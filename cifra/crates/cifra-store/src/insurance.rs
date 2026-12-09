//! Polizze assicurative (INV-6, PAT-7).
//!
//! Una polizza è un dato dichiarato dall'utente: tipo, assicuratore, capitale
//! assicurato, premio annuo, inizio e scadenza. Nessun valore viene stimato.

use crate::{conversion_error, fmt_date, parse_currency, parse_date, Store, StoreError};
use cifra_domain::{InsuranceKind, InsurancePolicy};
use rusqlite::params;
use uuid::Uuid;

fn kind_to_str(kind: InsuranceKind) -> &'static str {
    kind.key()
}

fn kind_from_str(text: &str) -> rusqlite::Result<InsuranceKind> {
    InsuranceKind::from_key(text)
        .ok_or_else(|| conversion_error(format!("tipo di polizza sconosciuto: {text}")))
}

impl Store {
    /// Polizze in ordine di tipo e nome dell'assicuratore.
    pub fn policies(&self) -> Result<Vec<InsurancePolicy>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM insurance_policy ORDER BY kind, insurer, starts_on")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            Ok(InsurancePolicy {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                kind: kind_from_str(&row.get::<_, String>("kind")?)?,
                insurer: row.get("insurer")?,
                capital: cifra_money::Money::from_minor(
                    row.get::<_, i64>("capital_minor")?,
                    currency,
                ),
                premium: cifra_money::Money::from_minor(
                    row.get::<_, i64>("premium_minor")?,
                    currency,
                ),
                starts_on: parse_date(&row.get::<_, String>("starts_on")?)?,
                expires_on: match row.get::<_, Option<String>>("expires_on")? {
                    Some(text) if !text.trim().is_empty() => Some(parse_date(&text)?),
                    _ => None,
                },
                note: row.get("note")?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Inserisce o aggiorna una polizza: l'identificativo resta quello scelto.
    pub fn upsert_policy(&mut self, policy: &InsurancePolicy) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO insurance_policy (id, kind, insurer, capital_minor, currency, premium_minor, starts_on, expires_on, note) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
             ON CONFLICT(id) DO UPDATE SET \
             kind = excluded.kind, insurer = excluded.insurer, \
             capital_minor = excluded.capital_minor, currency = excluded.currency, \
             premium_minor = excluded.premium_minor, starts_on = excluded.starts_on, \
             expires_on = excluded.expires_on, note = excluded.note",
            params![
                policy.id.to_string(),
                kind_to_str(policy.kind),
                &policy.insurer,
                policy.capital.minor(),
                policy.capital.currency().code(),
                policy.premium.minor(),
                fmt_date(policy.starts_on),
                policy.expires_on.map(fmt_date),
                &policy.note
            ],
        )?;
        Ok(())
    }

    /// Cancella una polizza; errore se non esiste.
    pub fn delete_policy(&mut self, id: &str) -> Result<(), StoreError> {
        let removed = self
            .connection()
            .execute("DELETE FROM insurance_policy WHERE id = ?1", params![id])?;
        if removed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }
}
