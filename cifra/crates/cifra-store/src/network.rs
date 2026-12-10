//! Registro delle chiamate di rete (IMP-4).
//!
//! Una riga per tentativo: provider, scopo, simboli, esito, dettaglio e
//! provenienza. Il registro è in sola aggiunta — il database rifiuta UPDATE e
//! DELETE — e vive dentro il file cifrato come il resto dell'archivio. Nessuna
//! richiesta parte da qui: lo store scrive solo quello che è già successo.

use crate::Store;
use crate::StoreError;
use rusqlite::{params, Row};

/// Una chiamata come è stata registrata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkCallRow {
    pub id: String,
    /// RFC 3339 in UTC.
    pub at: String,
    pub provider: String,
    /// `quotes`, `fx`, `benchmark`, `ladder`.
    pub purpose: String,
    /// Simboli richiesti, separati da virgola.
    pub symbols: String,
    /// `ok`, `cached`, `denied`, `error`.
    pub outcome: String,
    pub detail: String,
    /// `live` per una chiamata vera, `demo` per la storia dimostrativa.
    pub origin: String,
}

fn map_call(row: &Row<'_>) -> rusqlite::Result<NetworkCallRow> {
    Ok(NetworkCallRow {
        id: row.get("id")?,
        at: row.get("at")?,
        provider: row.get("provider")?,
        purpose: row.get("purpose")?,
        symbols: row.get("symbols")?,
        outcome: row.get("outcome")?,
        detail: row.get("detail")?,
        origin: row.get("origin")?,
    })
}

impl Store {
    /// Aggiunge una riga. Il registro non si modifica e non si cancella.
    pub fn insert_network_call(&self, call: &NetworkCallRow) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO network_call (id, at, provider, purpose, symbols, outcome, detail, origin)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                &call.id,
                &call.at,
                &call.provider,
                &call.purpose,
                &call.symbols,
                &call.outcome,
                &call.detail,
                &call.origin
            ],
        )?;
        Ok(())
    }

    /// Righe dalla più recente, fino al limite richiesto.
    pub fn network_calls(&self, limit: u32) -> Result<Vec<NetworkCallRow>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM network_call ORDER BY at DESC, id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![i64::from(limit.max(1))], map_call)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Numero di righe nel registro.
    pub fn network_call_count(&self) -> Result<u32, StoreError> {
        let count: i64 =
            self.connection()
                .query_row("SELECT COUNT(*) FROM network_call", [], |row| row.get(0))?;
        Ok(count.max(0) as u32)
    }
}
