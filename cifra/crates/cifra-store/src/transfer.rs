//! Esporta e importa (ARC-3): registro delle esportazioni e sigillo con la
//! chiave dell'archivio.
//!
//! Il pacchetto di esportazione non passa da una tabella: è un file. Lo store
//! conserva soltanto il **registro** delle esportazioni fatte (data, modalità
//! della chiave, nome, dimensione, impronta, conteggi) e offre due funzioni per
//! sigillare e aprire byte con la DEK, così la chiave dell'archivio non esce
//! mai dallo store.
//!
//! Decisioni (E):
//! - E1: il registro è descrittivo; non contiene il pacchetto né la passphrase.
//! - E2: l'impronta SHA-256 è quella del file completo, quindi identifica
//!   esattamente ciò che è stato scaricato.

use crate::{conversion_error, fmt_date, parse_date, Store, StoreError};
use cifra_crypto::{open as aead_open, seal as aead_seal};
use rusqlite::params;
use uuid::Uuid;

/// Una esportazione registrata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportJob {
    pub id: Uuid,
    pub created_at: chrono::NaiveDate,
    /// `archive` (chiave dell'archivio) oppure `passphrase`.
    pub key_mode: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub sha256: String,
    /// Conteggi per sezione in JSON, come mostrati nella pagina.
    pub counts_json: String,
}

impl Store {
    /// Esportazioni registrate, dalla più recente.
    pub fn export_jobs(&self) -> Result<Vec<ExportJob>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM export_job ORDER BY created_at DESC, id DESC")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            Ok(ExportJob {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                created_at: parse_date(&row.get::<_, String>("created_at")?)?,
                key_mode: row.get("key_mode")?,
                file_name: row.get("file_name")?,
                size_bytes: row.get::<_, i64>("size_bytes")?.max(0) as u64,
                sha256: row.get("sha256")?,
                counts_json: row.get("counts_json")?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Registra una esportazione appena prodotta.
    pub fn record_export(&mut self, job: &ExportJob) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO export_job (id, created_at, key_mode, file_name, size_bytes, sha256, counts_json) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                job.id.to_string(),
                fmt_date(job.created_at),
                &job.key_mode,
                &job.file_name,
                job.size_bytes as i64,
                &job.sha256,
                &job.counts_json
            ],
        )?;
        Ok(())
    }

    /// Sigilla byte con la DEK dell'archivio; l'AAD lega il contenuto al suo uso.
    pub fn seal_with_archive_key(&self, aad: &[u8], plain: &[u8]) -> Result<Vec<u8>, StoreError> {
        Ok(aead_seal(&self.dek, aad, plain)?)
    }

    /// Apre byte sigillati con la DEK dell'archivio.
    pub fn open_with_archive_key(&self, aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, StoreError> {
        Ok(aead_open(&self.dek, aad, sealed)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;

    fn store() -> Store {
        Store::in_memory(SecretKey::from_bytes([82_u8; 32])).unwrap()
    }

    fn job(file_name: &str) -> ExportJob {
        ExportJob {
            id: Uuid::now_v7(),
            created_at: NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            key_mode: "archive".into(),
            file_name: file_name.into(),
            size_bytes: 1_024,
            sha256: "ab".repeat(32),
            counts_json: "{\"accounts\":3}".into(),
        }
    }

    #[test]
    fn registra_e_rilegge_le_esportazioni() {
        let mut store = store();
        assert!(store.export_jobs().unwrap().is_empty());
        store.record_export(&job("prima.cifraexp")).unwrap();
        store.record_export(&job("seconda.cifraexp")).unwrap();
        let jobs = store.export_jobs().unwrap();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].size_bytes, 1_024);
        assert_eq!(jobs[0].sha256.len(), 64);
        assert_eq!(jobs[0].key_mode, "archive");
        assert_eq!(jobs[0].counts_json, "{\"accounts\":3}");
    }

    #[test]
    fn sigilla_e_apre_con_la_chiave_dell_archivio() {
        let store = store();
        let sealed = store
            .seal_with_archive_key(b"cifra-export-v1:x", b"contenuto del pacchetto")
            .unwrap();
        assert!(!sealed.windows(9).any(|window| window == b"contenuto"));
        assert_eq!(
            store
                .open_with_archive_key(b"cifra-export-v1:x", &sealed)
                .unwrap(),
            b"contenuto del pacchetto"
        );
        // AAD diverso = rifiuto.
        assert!(store
            .open_with_archive_key(b"cifra-export-v1:y", &sealed)
            .is_err());
    }
}
