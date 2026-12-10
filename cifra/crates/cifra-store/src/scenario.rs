//! Scenari «e se…» salvati (PIA-9).
//!
//! Uno scenario è un dato dichiarato dall'utente: nome univoco, nota e
//! insieme di shock (tipo in elenco chiuso, importo facoltativo in unità
//! minori, percentuale facoltativa come TEXT decimale esatto, anno di
//! inizio, durata facoltativa, recupero facoltativo). La base non è
//! salvata: è sempre la linea della vita corrente al momento del
//! confronto (E5). Nessun valore viene stimato e nessuna regola fiscale
//! è applicata.

use crate::{conversion_error, parse_currency, parse_decimal, Store, StoreError};
use cifra_domain::{Scenario, Shock, ShockKind};
use rusqlite::params;
use uuid::Uuid;

fn kind_from_str(text: &str) -> rusqlite::Result<ShockKind> {
    ShockKind::from_key(text)
        .ok_or_else(|| conversion_error(format!("tipo di shock sconosciuto: {text}")))
}

impl Store {
    /// Scenari salvati, in ordine di nome.
    pub fn scenarios(&self) -> Result<Vec<Scenario>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM scenario ORDER BY name")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            Ok((
                id,
                row.get::<_, String>("name")?,
                row.get::<_, String>("note")?,
            ))
        })?;
        let mut scenarios = Vec::new();
        for item in rows {
            let (id, name, note) = item?;
            let shocks = self.scenario_shocks(&id)?;
            scenarios.push(Scenario {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                name,
                note,
                shocks,
            });
        }
        Ok(scenarios)
    }

    fn scenario_shocks(&self, scenario_id: &str) -> Result<Vec<Shock>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM scenario_shock WHERE scenario_id = ?1 ORDER BY rowid")?;
        let rows = stmt.query_map(params![scenario_id], |row| {
            let id: String = row.get("id")?;
            let amount_minor: Option<i64> = row.get("amount_minor")?;
            let pct_text: Option<String> = row.get("pct")?;
            let recovery_text: Option<String> = row.get("recovery_pct")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            Ok(Shock {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                kind: kind_from_str(&row.get::<_, String>("kind")?)?,
                amount: amount_minor.map(|minor| cifra_money::Money::from_minor(minor, currency)),
                pct: match pct_text {
                    Some(text) => Some(parse_decimal(&text)?),
                    None => None,
                },
                start_year: row.get::<_, i64>("start_year")? as u32,
                duration_years: row
                    .get::<_, Option<i64>>("duration_years")?
                    .map(|value| value as u32),
                recovery_pct: match recovery_text {
                    Some(text) => Some(parse_decimal(&text)?),
                    None => None,
                },
                recovery_year: row
                    .get::<_, Option<i64>>("recovery_year")?
                    .map(|value| value as u32),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Inserisce o aggiorna uno scenario con i suoi shock (sostituzione
    /// dell'insieme di shock, nessuna versione storica in v1).
    /// L'identificativo resta quello scelto.
    pub fn upsert_scenario(&mut self, scenario: &Scenario) -> Result<(), StoreError> {
        let now = chrono::Utc::now().to_rfc3339();
        self.connection().execute(
            "INSERT INTO scenario (id, name, note, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, note = excluded.note, updated_at = excluded.updated_at",
            params![
                scenario.id.to_string(),
                &scenario.name,
                &scenario.note,
                &now,
                &now,
            ],
        )?;
        self.connection().execute(
            "DELETE FROM scenario_shock WHERE scenario_id = ?1",
            params![scenario.id.to_string()],
        )?;
        for shock in &scenario.shocks {
            let currency = shock
                .amount
                .map(|amount| amount.currency().code().to_string())
                .unwrap_or_else(|| "EUR".to_string());
            self.connection().execute(
                "INSERT INTO scenario_shock (id, scenario_id, kind, amount_minor, currency, pct, start_year, duration_years, recovery_pct, recovery_year, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    shock.id.to_string(),
                    scenario.id.to_string(),
                    shock.kind.key(),
                    shock.amount.map(|amount| amount.minor()),
                    currency,
                    shock.pct.map(|value| value.to_string()),
                    shock.start_year,
                    shock.duration_years,
                    shock.recovery_pct.map(|value| value.to_string()),
                    shock.recovery_year,
                    &now,
                ],
            )?;
        }
        Ok(())
    }

    /// Cancella uno scenario e i suoi shock; errore se non esiste.
    pub fn delete_scenario(&mut self, id: &str) -> Result<(), StoreError> {
        self.connection().execute(
            "DELETE FROM scenario_shock WHERE scenario_id = ?1",
            params![id],
        )?;
        let removed = self
            .connection()
            .execute("DELETE FROM scenario WHERE id = ?1", params![id])?;
        if removed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;
    use rust_decimal::Decimal;

    fn eur(minor: i64) -> cifra_money::Money {
        cifra_money::Money::from_minor(minor, Currency::EUR)
    }

    fn test_store() -> Store {
        Store::in_memory(cifra_crypto::SecretKey::from_bytes([41_u8; 32])).unwrap()
    }

    fn crash_scenario() -> Scenario {
        let mut scenario = Scenario::new("Crollo dei mercati");
        let mut crash = Shock::new(ShockKind::MarketCrash, 5);
        crash.pct = Some(Decimal::new(30, 2));
        crash.recovery_pct = Some(Decimal::new(40, 2));
        crash.recovery_year = Some(7);
        scenario.shocks.push(crash);
        scenario
    }

    #[test]
    fn scenario_round_trip_con_shock() {
        let mut store = test_store();
        let scenario = crash_scenario();
        store.upsert_scenario(&scenario).unwrap();
        let loaded = store.scenarios().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, scenario.id);
        assert_eq!(loaded[0].name, "Crollo dei mercati");
        assert_eq!(loaded[0].shocks.len(), 1);
        let shock = &loaded[0].shocks[0];
        assert_eq!(shock.kind, ShockKind::MarketCrash);
        assert_eq!(shock.pct, Some(Decimal::new(30, 2)));
        assert_eq!(shock.recovery_pct, Some(Decimal::new(40, 2)));
        assert_eq!(shock.recovery_year, Some(7));
        assert_eq!(shock.start_year, 5);
        assert!(shock.amount.is_none());
    }

    #[test]
    fn scenario_modifica_sostituisce_gli_shock() {
        let mut store = test_store();
        let mut scenario = crash_scenario();
        store.upsert_scenario(&scenario).unwrap();
        let mut loss = Shock::new(ShockKind::IncomeLoss, 4);
        loss.amount = Some(eur(1_800_000));
        loss.duration_years = Some(3);
        scenario.shocks = vec![loss];
        scenario.note = "Modificato".to_string();
        store.upsert_scenario(&scenario).unwrap();
        let loaded = store.scenarios().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].note, "Modificato");
        assert_eq!(loaded[0].shocks.len(), 1);
        assert_eq!(loaded[0].shocks[0].kind, ShockKind::IncomeLoss);
        assert_eq!(loaded[0].shocks[0].amount, Some(eur(1_800_000)));
    }

    #[test]
    fn scenario_cancellazione_toglie_anche_gli_shock() {
        let mut store = test_store();
        let scenario = crash_scenario();
        store.upsert_scenario(&scenario).unwrap();
        store.delete_scenario(&scenario.id.to_string()).unwrap();
        assert!(store.scenarios().unwrap().is_empty());
        assert!(store.delete_scenario(&scenario.id.to_string()).is_err());
    }

    #[test]
    fn scenario_percentuale_resta_esatta() {
        // `pct` è TEXT decimale, non REAL: 0,2 non diventa 0,2000000001.
        let mut store = test_store();
        let mut scenario = Scenario::new("Crollo preciso");
        let mut crash = Shock::new(ShockKind::MarketCrash, 6);
        crash.pct = Some(Decimal::new(2, 1));
        scenario.shocks.push(crash);
        store.upsert_scenario(&scenario).unwrap();
        let loaded = store.scenarios().unwrap();
        assert_eq!(loaded[0].shocks[0].pct, Some(Decimal::new(2, 1)));
    }
}
