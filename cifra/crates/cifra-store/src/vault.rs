//! Cassaforte documenti (ARC-2).
//!
//! Due tabelle: `vault_document` con i metadati e `vault_blob` con il contenuto
//! **sigillato con la DEK** dell'archivio (XChaCha20-Poly1305). La cifratura è
//! per file, quindi resta vera anche quando il backend di persistenza non è
//! ancora cifrato (ADR 0009): il contenuto non sta mai in chiaro nel database.
//!
//! Decisioni (E):
//! - E4: l'AAD lega il contenuto all'identificativo e all'impronta del file:
//!   uno scambio di allegati fra due documenti viene rifiutato in apertura.
//! - E5: dimensione e SHA-256 sono calcolati sui byte reali; il chiamante non
//!   può dichiararli.
//! - E6: la cancellazione elimina metadati e contenuto (ON DELETE CASCADE).

use crate::{conversion_error, fmt_date, parse_date, Store, StoreError};
use cifra_crypto::{open as aead_open, seal as aead_seal, sha256, SecretKey};
use cifra_domain::{VaultDocument, VaultKind, VaultLinkKind};
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

const VAULT_AAD_PREFIX: &str = "cifra-vault-v1";

fn kind_to_str(kind: VaultKind) -> &'static str {
    kind.key()
}

fn kind_from_str(text: &str) -> rusqlite::Result<VaultKind> {
    VaultKind::from_key(text)
        .ok_or_else(|| conversion_error(format!("tipo di documento sconosciuto: {text}")))
}

fn link_to_str(kind: VaultLinkKind) -> &'static str {
    kind.key()
}

fn link_from_str(text: &str) -> rusqlite::Result<VaultLinkKind> {
    VaultLinkKind::from_key(text)
        .ok_or_else(|| conversion_error(format!("collegamento sconosciuto: {text}")))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn aad(id: &str, digest: &str) -> Vec<u8> {
    format!("{VAULT_AAD_PREFIX}:{id}:{digest}").into_bytes()
}

fn optional_date(text: Option<String>) -> rusqlite::Result<Option<chrono::NaiveDate>> {
    match text {
        Some(value) if !value.trim().is_empty() => parse_date(&value).map(Some),
        _ => Ok(None),
    }
}

impl Store {
    /// Documenti in cassaforte, dal più recente.
    pub fn vault_documents(&self) -> Result<Vec<VaultDocument>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT * FROM vault_document ORDER BY COALESCE(expires_on, '9999-12-31'), created_at DESC, title",
        )?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            Ok(VaultDocument {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                title: row.get("title")?,
                kind: kind_from_str(&row.get::<_, String>("kind")?)?,
                link_kind: link_from_str(&row.get::<_, String>("link_kind")?)?,
                link_ref: row.get("link_ref")?,
                issued_on: optional_date(row.get::<_, Option<String>>("issued_on")?)?,
                expires_on: optional_date(row.get::<_, Option<String>>("expires_on")?)?,
                note: row.get("note")?,
                file_name: row.get("file_name")?,
                mime: row.get("mime")?,
                size_bytes: row.get::<_, i64>("size_bytes")?.max(0) as u64,
                sha256: row.get("sha256")?,
                created_at: parse_date(&row.get::<_, String>("created_at")?)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Inserisce o aggiorna un documento e il suo contenuto. Il contenuto è
    /// obbligatorio: un documento senza file non esiste (E5).
    pub fn save_vault_document(
        &mut self,
        document: &VaultDocument,
        content: &[u8],
    ) -> Result<(), StoreError> {
        if content.is_empty() {
            return Err(StoreError::InvalidFile("il documento è vuoto".to_string()));
        }
        let id = document.id.to_string();
        let digest = hex(&sha256(content));
        let sealed = aead_seal(&self.dek, &aad(&id, &digest), content)?;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO vault_document (id, title, kind, link_kind, link_ref, issued_on, expires_on, note, file_name, mime, size_bytes, sha256, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13) \
             ON CONFLICT(id) DO UPDATE SET \
             title = excluded.title, kind = excluded.kind, link_kind = excluded.link_kind, \
             link_ref = excluded.link_ref, issued_on = excluded.issued_on, \
             expires_on = excluded.expires_on, note = excluded.note, \
             file_name = excluded.file_name, mime = excluded.mime, \
             size_bytes = excluded.size_bytes, sha256 = excluded.sha256",
            params![
                id,
                document.title.trim(),
                kind_to_str(document.kind),
                link_to_str(document.link_kind),
                document.link_ref.trim(),
                document.issued_on.map(fmt_date),
                document.expires_on.map(fmt_date),
                document.note.trim(),
                document.file_name.trim(),
                document.mime.trim(),
                content.len() as i64,
                digest,
                fmt_date(document.created_at)
            ],
        )?;
        tx.execute(
            "INSERT INTO vault_blob (document_id, sealed) VALUES (?1, ?2) \
             ON CONFLICT(document_id) DO UPDATE SET sealed = excluded.sealed",
            params![document.id.to_string(), sealed],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Contenuto in chiaro di un documento, `None` se non esiste.
    pub fn vault_content(&self, id: &str) -> Result<Option<Vec<u8>>, StoreError> {
        let row: Option<(String, Vec<u8>)> = self
            .connection()
            .query_row(
                "SELECT d.sha256, b.sealed FROM vault_document d \
                 JOIN vault_blob b ON b.document_id = d.id WHERE d.id = ?1",
                params![id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((digest, sealed)) = row else {
            return Ok(None);
        };
        let plain = aead_open(&self.dek, &aad(id, &digest), &sealed)?;
        Ok(Some(plain))
    }

    /// Ri-sigilla i contenuti della cassaforte da una DEK di origine alla DEK
    /// corrente dell'archivio. Serve quando un backup arriva da un vault con
    /// una DEK diversa: dopo il ripristino i file tornano leggibili.
    pub fn reencrypt_vault_blobs(&mut self, source: &SecretKey) -> Result<usize, StoreError> {
        let rows: Vec<(String, String, Vec<u8>)> = {
            let mut stmt = self.connection().prepare(
                "SELECT d.id, d.sha256, b.sealed FROM vault_document d \
                 JOIN vault_blob b ON b.document_id = d.id",
            )?;
            let mapped = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, Vec<u8>>(2)?))
            })?;
            mapped.collect::<Result<Vec<_>, _>>()?
        };
        if rows.is_empty() {
            return Ok(0);
        }
        let mut updates = Vec::with_capacity(rows.len());
        for (id, digest, sealed) in &rows {
            let plain = aead_open(source, &aad(id, digest), sealed)?;
            let resealed = aead_seal(&self.dek, &aad(id, digest), &plain)?;
            updates.push((id.clone(), resealed));
        }
        let tx = self.connection_mut().transaction()?;
        for (id, sealed) in &updates {
            tx.execute(
                "UPDATE vault_blob SET sealed = ?1 WHERE document_id = ?2",
                params![sealed, id],
            )?;
        }
        tx.commit()?;
        Ok(rows.len())
    }

    /// Cancella un documento e il suo contenuto; errore se non esiste.
    pub fn delete_vault_document(&mut self, id: &str) -> Result<(), StoreError> {

        let removed = self
            .connection()
            .execute("DELETE FROM vault_document WHERE id = ?1", params![id])?;
        if removed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;

    fn store() -> Store {
        Store::in_memory(SecretKey::from_bytes([81_u8; 32])).unwrap()
    }

    fn document() -> VaultDocument {
        VaultDocument {
            id: Uuid::now_v7(),
            title: "Contratto di locazione".into(),
            kind: VaultKind::Contract,
            link_kind: VaultLinkKind::Property,
            link_ref: "Casa di Via Roma".into(),
            issued_on: Some(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()),
            expires_on: Some(NaiveDate::from_ymd_opt(2027, 2, 28).unwrap()),
            note: "canone annuo".into(),
            file_name: "locazione.pdf".into(),
            mime: "application/pdf".into(),
            size_bytes: 0,
            sha256: String::new(),
            created_at: NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
        }
    }

    #[test]
    fn salva_rilegge_e_calcola_impronta_e_dimensione() {
        let mut store = store();
        let doc = document();
        store
            .save_vault_document(&doc, b"contenuto del contratto")
            .unwrap();
        let rows = store.vault_documents().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, doc.title);
        assert_eq!(rows[0].link_kind, VaultLinkKind::Property);
        assert_eq!(rows[0].size_bytes, 23);
        assert_eq!(rows[0].sha256, hex(&sha256(b"contenuto del contratto")));
        assert_eq!(
            store.vault_content(&doc.id.to_string()).unwrap().unwrap(),
            b"contenuto del contratto"
        );
    }

    #[test]
    fn il_contenuto_non_e_in_chiaro_nel_database() {
        let mut store = store();
        let doc = document();
        store
            .save_vault_document(&doc, b"parola-segreta-nel-file")
            .unwrap();
        let mut stmt = store
            .connection()
            .prepare("SELECT sealed FROM vault_blob")
            .unwrap();
        let sealed: Vec<u8> = stmt
            .query_map([], |row| row.get(0))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        assert!(!sealed
            .windows(b"parola-segreta".len())
            .any(|window| window == b"parola-segreta"));
    }

    #[test]
    fn uno_scambio_di_allegati_viene_rifiutato() {
        let mut store = store();
        let first = document();
        let mut second = document();
        second.title = "Polizza casa".into();
        store.save_vault_document(&first, b"primo file").unwrap();
        store.save_vault_document(&second, b"secondo file").unwrap();
        // Scambio dei contenuti fra i due documenti: l'AAD non torna.
        store
            .connection()
            .execute(
                "UPDATE vault_blob SET sealed = (SELECT sealed FROM vault_blob WHERE document_id = ?1) WHERE document_id = ?2",
                params![first.id.to_string(), second.id.to_string()],
            )
            .unwrap();
        assert!(store.vault_content(&second.id.to_string()).is_err());
        assert_eq!(
            store.vault_content(&first.id.to_string()).unwrap().unwrap(),
            b"primo file"
        );
    }

    #[test]
    fn cancella_metadati_e_contenuto() {
        let mut store = store();
        let doc = document();
        store.save_vault_document(&doc, b"file").unwrap();
        store.delete_vault_document(&doc.id.to_string()).unwrap();
        assert!(store.vault_documents().unwrap().is_empty());
        let blobs: i64 = store
            .connection()
            .query_row("SELECT COUNT(*) FROM vault_blob", [], |row| row.get(0))
            .unwrap();
        assert_eq!(blobs, 0);
        assert!(matches!(
            store.delete_vault_document(&doc.id.to_string()),
            Err(StoreError::MissingEntity(_))
        ));
    }

    #[test]
    fn un_file_vuoto_non_viene_salvato() {
        let mut store = store();
        assert!(matches!(
            store.save_vault_document(&document(), b""),
            Err(StoreError::InvalidFile(_))
        ));
    }

    #[test]
    fn il_ripristino_ri_sigilla_gli_allegati_con_la_dek_del_destinatario() {
        let dir = tempfile::tempdir().unwrap();
        let source_path = dir.path().join("origine.cifra");
        let source_dek = SecretKey::from_bytes([31_u8; 32]);
        let target_dek = SecretKey::from_bytes([97_u8; 32]);
        let doc = document();
        {
            let mut source = Store::create(&source_path, source_dek.clone()).unwrap();
            source
                .save_vault_document(&doc, b"contenuto allegato riservato")
                .unwrap();
            source.save().unwrap();
            let backup = source.backup_bytes("password-backup-2026", "test").unwrap();
            let mut target = Store::in_memory(target_dek.clone()).unwrap();
            target
                .restore_from_bytes(&backup, "password-backup-2026")
                .unwrap();
            assert_eq!(
                target.vault_content(&doc.id.to_string()).unwrap().unwrap(),
                b"contenuto allegato riservato"
            );
            assert_eq!(target.vault_documents().unwrap()[0].sha256, hex(&sha256(b"contenuto allegato riservato")));
            drop(target);
        }
        let restored = Store::open(&source_path, source_dek).unwrap();
        assert!(restored.vault_content(&doc.id.to_string()).is_ok());
    }

    #[test]
    fn un_aggiornamento_sostituisce_il_contenuto() {
        let mut store = store();
        let doc = document();
        store.save_vault_document(&doc, b"vecchio").unwrap();
        store.save_vault_document(&doc, b"nuovo contenuto").unwrap();
        let rows = store.vault_documents().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].size_bytes, 15);
        assert_eq!(
            store.vault_content(&doc.id.to_string()).unwrap().unwrap(),
            b"nuovo contenuto"
        );
    }
}
