//! Risposte al questionario del profilo investitore (INV-11).
//!
//! Una riga per compilazione: versione del questionario, data, risposte e
//! livello calcolato alla data. Il livello salvato è un'istantanea storica:
//! lo storico non ricalcola, mostra ciò che fu calcolato alla data.

use std::collections::BTreeMap;

use crate::{conversion_error, fmt_date, parse_date, Store, StoreError};
use chrono::NaiveDate;
use rusqlite::params;
use uuid::Uuid;

/// Una compilazione del questionario. `answers` mappa l'id della domanda
/// (`q01`…`q12`) all'indice dell'opzione scelta (0–3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvestorProfileResponse {
    pub id: Uuid,
    pub questionnaire_version: u32,
    pub completed_on: NaiveDate,
    pub answers: BTreeMap<String, u8>,
    pub profile_level: u8,
    pub profile_label: String,
}

impl InvestorProfileResponse {
    pub fn new(
        questionnaire_version: u32,
        completed_on: NaiveDate,
        answers: BTreeMap<String, u8>,
        profile_level: u8,
        profile_label: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            questionnaire_version,
            completed_on,
            answers,
            profile_level,
            profile_label: profile_label.into(),
        }
    }
}

fn parse_answers(json: &str) -> Result<BTreeMap<String, u8>, StoreError> {
    serde_json::from_str(json).map_err(|error| {
        StoreError::InvalidFile(format!("risposte del profilo non leggibili: {error}"))
    })
}

impl Store {
    /// Risposte salvate, dalla più recente alla più vecchia.
    pub fn profile_responses(&self) -> Result<Vec<InvestorProfileResponse>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT id, questionnaire_version, completed_on, answers_json, profile_level, profile_label \
             FROM investor_profile_response ORDER BY completed_on DESC, created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let answers_json: String = row.get("answers_json")?;
            Ok((
                id,
                row.get::<_, i64>("questionnaire_version")?,
                row.get::<_, String>("completed_on")?,
                answers_json,
                row.get::<_, i64>("profile_level")?,
                row.get::<_, String>("profile_label")?,
            ))
        })?;
        let mut responses = Vec::new();
        for row in rows {
            let (id, version, completed_on, answers_json, level, label) = row?;
            responses.push(InvestorProfileResponse {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                questionnaire_version: u32::try_from(version).map_err(conversion_error)?,
                completed_on: parse_date(&completed_on)?,
                answers: parse_answers(&answers_json)?,
                profile_level: u8::try_from(level).map_err(conversion_error)?,
                profile_label: label,
            });
        }
        Ok(responses)
    }

    /// Ultima risposta salvata, se c'è.
    pub fn latest_profile_response(&self) -> Result<Option<InvestorProfileResponse>, StoreError> {
        Ok(self.profile_responses()?.into_iter().next())
    }

    /// Inserisce una compilazione del questionario e registra la scrittura
    /// nel `change_log` nella stessa transazione.
    pub fn insert_profile_response(
        &mut self,
        response: &InvestorProfileResponse,
    ) -> Result<(), StoreError> {
        if response.answers.is_empty() {
            return Err(StoreError::InvalidFile(
                "le risposte del profilo non possono essere vuote".into(),
            ));
        }
        if !(1..=7).contains(&response.profile_level) {
            return Err(StoreError::InvalidFile(
                "il livello del profilo deve essere fra 1 e 7".into(),
            ));
        }
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(&response.answers)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO investor_profile_response \
             (id, questionnaire_version, completed_on, answers_json, profile_level, profile_label, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                response.id.to_string(),
                response.questionnaire_version,
                fmt_date(response.completed_on),
                &payload,
                response.profile_level,
                &response.profile_label,
                &created_at
            ],
        )?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "investor_profile_response",
                entity_id: &response.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::SCHEMA_VERSION;
    use cifra_crypto::SecretKey;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn answers(values: &[(&str, u8)]) -> BTreeMap<String, u8> {
        values
            .iter()
            .map(|(key, value)| (key.to_string(), *value))
            .collect()
    }

    #[test]
    fn schema_corrente_contiene_la_tabella_del_profilo() {
        assert_eq!(SCHEMA_VERSION, 20);
        let store = Store::in_memory(SecretKey::from_bytes([91_u8; 32])).unwrap();
        assert!(store.profile_responses().unwrap().is_empty());
        assert!(store.latest_profile_response().unwrap().is_none());
    }

    #[test]
    fn inserimento_lettura_e_ultima_risposta() {
        let mut store = Store::in_memory(SecretKey::from_bytes([92_u8; 32])).unwrap();
        let before = store.change_log_len().unwrap();
        let first = InvestorProfileResponse::new(
            1,
            date(2026, 6, 1),
            answers(&[("q01", 3), ("q12", 2)]),
            5,
            "Bilanciato",
        );
        store.insert_profile_response(&first).unwrap();
        let second = InvestorProfileResponse::new(
            1,
            date(2026, 12, 9),
            answers(&[("q01", 3), ("q12", 3)]),
            6,
            "Dinamico",
        );
        store.insert_profile_response(&second).unwrap();
        assert_eq!(store.change_log_len().unwrap(), before + 2);

        let all = store.profile_responses().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].id, second.id);
        assert_eq!(all[0].profile_label, "Dinamico");
        assert_eq!(all[1].id, first.id);
        assert_eq!(all[1].answers.get("q12"), Some(&2));
        assert_eq!(
            store.latest_profile_response().unwrap().unwrap().id,
            second.id
        );
    }

    #[test]
    fn inserimento_rifiuta_risposte_vuote_e_livello_fuori_scala() {
        let mut store = Store::in_memory(SecretKey::from_bytes([93_u8; 32])).unwrap();
        let empty =
            InvestorProfileResponse::new(1, date(2026, 12, 9), BTreeMap::new(), 5, "Bilanciato");
        assert!(store.insert_profile_response(&empty).is_err());
        let level = InvestorProfileResponse::new(
            1,
            date(2026, 12, 9),
            answers(&[("q01", 3)]),
            9,
            "Bilanciato",
        );
        assert!(store.insert_profile_response(&level).is_err());
        assert!(store.profile_responses().unwrap().is_empty());
    }

    #[test]
    fn risposte_sopravvivono_al_reload_dell_archivio() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cifra.vault");
        let key = SecretKey::from_bytes([94_u8; 32]);
        let mut store = Store::create(&path, key).unwrap();
        let response = InvestorProfileResponse::new(
            1,
            date(2026, 12, 9),
            answers(&[("q01", 3), ("q12", 2)]),
            5,
            "Bilanciato",
        );
        store.insert_profile_response(&response).unwrap();
        store.save().unwrap();
        drop(store);
        let reopened = Store::open(&path, SecretKey::from_bytes([94_u8; 32])).unwrap();
        let saved = reopened.latest_profile_response().unwrap().unwrap();
        assert_eq!(saved.id, response.id);
        assert_eq!(saved.profile_level, 5);
        assert_eq!(saved.answers.get("q01"), Some(&3));
    }
}
