//! Persistenza cifrata di Cifra.
//!
//! # Perché un "vault" e non SQLCipher (in questa sessione)
//!
//! ADR 0002 sceglie SQLCipher. La build `bundled-sqlcipher-vendored-openssl`
//! **non compila su questa macchina**: la Configure di OpenSSL per MSVC fallisce
//! con il Perl disponibile (Cygwin), verificato. La decisione di ripiego è
//! registrata in ADR 0009 come **proposta** e va confermata dal proprietario.
//!
//! Implementazione attuale, comunque a cifratura reale a riposo:
//! - il database vive in memoria (SQLite, SQL completo);
//! - a ogni [`Store::save`] l'immagine SQLite viene sigillata con la DEK
//!   (XChaCha20-Poly1305) e scritta in modo atomico;
//! - il file su disco non contiene mai testo in chiaro (test dedicato);
//! - la gerarchia delle chiavi è quella di ADR 0002, quindi il passaggio a
//!   SQLCipher è una sostituzione di backend, non un cambio di modello.
//!
//! # Sync-ready (ADR 0007)
//! Ogni scrittura registra una riga in `change_log` (append-only, protetto da
//! trigger) con `device_id` e hybrid logical clock. Nessun trasporto: il flusso
//! di eventi è già serializzabile e cifrabile lato client.

#![forbid(unsafe_code)]

mod accounts;
mod assets;
mod billing;
mod catalog;
mod chronology;
mod deductible;
mod entries;
mod importing;
mod income;
mod inflation;
mod insurance;
mod lifeline;
pub mod migration;
mod network;
mod overview;
mod planning;
mod profile;
mod scenario;
mod schema;
mod search;
mod transfer;
mod vault;

pub use accounts::AccountBalance;
pub use assets::{Benchmark, BenchmarkPoint, SecurityMovement};
pub use catalog::CategoryUsage;
pub use chronology::{ChangeQuery, ChangeRow};
pub use deductible::{TaggedEntry, DEDUCTIBLE_TAGS};
pub use entries::{EntryFilter, PostingDetail};
pub use migration::{
    dry_run as dry_run_legacy_migration, migrate as migrate_legacy, MigrationReport,
};
pub use network::NetworkCallRow;
pub use overview::OverviewFact;
pub use profile::InvestorProfileResponse;
pub use schema::SCHEMA_VERSION;
pub use transfer::ExportJob;

use chrono::Utc;
use cifra_crypto::{
    open as aead_open, seal as aead_seal, sha256, CryptoError, SecretKey, SensitiveBytes,
};
use cifra_domain::DomainError;
use rusqlite::{params, Connection, OptionalExtension};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

/// Magic del file archivio cifrato.
const VAULT_MAGIC: &[u8; 8] = b"CIFRADB1";
/// Magic del file archivio in chiaro (modalità senza password).
const PLAIN_MAGIC: &[u8; 8] = b"CIFRAPL1";
/// Magic del payload `.cifrabak` che porta immagine SQLite e DEK del vault di
/// origine: serve a ri-sigillare gli allegati della cassaforte sul destinatario.
const BACKUP_PAYLOAD_MAGIC: &[u8; 8] = b"CIFRAVK2";
/// Intestazione SQLite in chiaro.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";
/// Lunghezza della DEK nel payload del backup.
const DEK_LEN: usize = 32;
/// Versione del contenitore scritta oggi.
///
/// La versione 2 **autentica l'intestazione**: magic e versione entrano
/// nell'AAD del sigillo, quindi cambiarli invalida il tag. La versione 1
/// teneva l'intestazione fuori dall'AAD e resta leggibile per gli archivi già
/// esistenti; non viene più scritta.
const VAULT_VERSION: u8 = 2;
/// Prima versione del contenitore, ancora letta per compatibilità.
const VAULT_VERSION_LEGACY: u8 = 1;
/// AAD del sigillo dell'immagine SQLite, versione 1 (intestazione esclusa).
const DB_AAD: &[u8] = b"cifra-db-v1";
/// AAD del sigillo dell'immagine SQLite, versione 2 (intestazione inclusa).
const DB_AAD_V2: &[u8] = b"cifra-db-v2";

/// AAD del contenitore sigillato.
///
/// Dalla versione 2 comprende magic e versione: sostituire l'intestazione di un
/// archivio cifrato con quella di un altro file non produce più un'apertura
/// valida. La versione 1 usa la costante storica e resta decifrabile.
///
/// # Politica di aggiornamento del contenitore
///
/// * **Quando:** `Store::open` di un file cifrato con versione 1 riscrive subito
///   il file in versione 2. Non c'è un comando separato e la DEK non cambia.
/// * **Come:** `save` sigilla con l'AAD v2 e scrive un temporaneo, poi rinomina
///   (atomico).
/// * **Se fallisce a metà:** il file temporaneo viene rimosso, il file v1 resta
///   leggibile e l'apertura restituisce errore. Nessuna scrittura parziale sul
///   file buono.
/// * **Dopo la rinomina:** il file è completo, perché la rinomina è atomica; un
///   processo interrotto subito dopo lascia un archivio v2 valido.
fn vault_aad(version: u8) -> Vec<u8> {
    if version >= 2 {
        let mut aad = Vec::with_capacity(DB_AAD_V2.len() + 9);
        aad.extend_from_slice(DB_AAD_V2);
        aad.extend_from_slice(VAULT_MAGIC);
        aad.push(version);
        aad
    } else {
        DB_AAD.to_vec()
    }
}

/// Errori dello strato di persistenza.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("cifratura: {0}")]
    Crypto(#[from] CryptoError),
    #[error("dominio: {0}")]
    Domain(#[from] DomainError),
    #[error("importo: {0}")]
    Money(#[from] cifra_money::MoneyError),
    #[error("archivio non trovato: {0}")]
    NotFound(String),
    #[error("archivio già esistente: {0}")]
    AlreadyExists(String),
    #[error("file non valido: {0}")]
    InvalidFile(String),
    #[error("i/o: {0}")]
    Io(#[from] std::io::Error),
    #[error("serializzazione: {0}")]
    Json(#[from] serde_json::Error),
    #[error("operazione non consentita: {0}")]
    Conflict(String),
    #[error("entità non trovata: {0}")]
    MissingEntity(String),
}

/// Payload in chiaro del backup: immagine SQLite più la DEK del vault che lo
/// ha prodotto. Il payload viaggia dentro `seal_backup` (cifrato con la
/// password del backup): la DEK serve solo a chi apre il backup per ri-sigillare
/// gli allegati della cassaforte con la DEK del nuovo archivio.
pub fn encode_backup_payload(image: &[u8], dek: &SecretKey) -> Vec<u8> {
    let mut payload = Vec::with_capacity(12 + image.len() + DEK_LEN);
    payload.extend_from_slice(BACKUP_PAYLOAD_MAGIC);
    payload.extend_from_slice(&(image.len() as u32).to_le_bytes());
    payload.extend_from_slice(image);
    payload.extend_from_slice(dek.expose());
    payload
}

/// Legge il payload di un `.cifrabak`: immagine SQLite e, se presente, la DEK
/// del vault di origine. Accetta anche il formato storico (sola immagine).
pub fn decode_backup_payload(payload: &[u8]) -> Result<(Vec<u8>, Option<SecretKey>), StoreError> {
    if payload.starts_with(BACKUP_PAYLOAD_MAGIC) {
        if payload.len() < 12 + DEK_LEN {
            return Err(StoreError::InvalidFile("payload del backup troncato".into()));
        }
        let image_len = u32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]]) as usize;
        let image_end = 12usize
            .checked_add(image_len)
            .ok_or_else(|| StoreError::InvalidFile("payload del backup non valido".into()))?;
        let key_end = image_end
            .checked_add(DEK_LEN)
            .ok_or_else(|| StoreError::InvalidFile("payload del backup non valido".into()))?;
        if payload.len() != key_end || image_len < SQLITE_MAGIC.len() {
            return Err(StoreError::InvalidFile("payload del backup non valido".into()));
        }
        let image = &payload[12..image_end];
        if &image[..SQLITE_MAGIC.len()] != SQLITE_MAGIC {
            return Err(StoreError::InvalidFile("payload del backup non valido".into()));
        }
        let mut key = [0_u8; DEK_LEN];
        key.copy_from_slice(&payload[image_end..key_end]);
        Ok((image.to_vec(), Some(SecretKey::from_bytes(key))))
    } else if payload.len() >= SQLITE_MAGIC.len() && &payload[..SQLITE_MAGIC.len()] == SQLITE_MAGIC {
        Ok((payload.to_vec(), None))
    } else {
        Err(StoreError::InvalidFile("payload del backup non valido".into()))
    }
}

/// Hybrid logical clock: monotona anche se l'orologio di sistema torna indietro.
/// Formato `millisecondi:contatore`, ordinabile come stringa.
#[derive(Debug, Clone)]
pub struct Hlc {
    millis: i64,
    counter: u32,
}

impl Hlc {
    fn new() -> Self {
        Self {
            millis: Utc::now().timestamp_millis(),
            counter: 0,
        }
    }

    fn next(&mut self) -> String {
        let now = Utc::now().timestamp_millis();
        if now > self.millis {
            self.millis = now;
            self.counter = 0;
        } else {
            self.counter = self.counter.saturating_add(1);
        }
        format!("{:013}-{:04}", self.millis, self.counter)
    }
}

/// Archivio cifrato. Single-process: il core non condivide connessioni.
pub struct Store {
    conn: Connection,
    path: Option<PathBuf>,
    dek: SecretKey,
    device_id: Uuid,
    hlc: Hlc,
    encrypted: bool,
}

impl Store {
    /// Crea un archivio nuovo. Fallisce se il file esiste già.
    pub fn create(path: impl AsRef<Path>, dek: SecretKey) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            return Err(StoreError::AlreadyExists(path.display().to_string()));
        }
        let mut store = Self::in_memory(dek)?;
        store.path = Some(path);
        store.encrypted = true;
        store.save()?;
        Ok(store)
    }

    /// Crea un archivio nuovo senza cifratura (modalità senza password).
    pub fn create_plaintext(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            return Err(StoreError::AlreadyExists(path.display().to_string()));
        }
        let mut store = Self::in_memory_with_mode(SecretKey::from_bytes([0_u8; 32]), false)?;
        store.path = Some(path);
        store.save()?;
        Ok(store)
    }

    /// Apre un archivio esistente decifrandolo con la DEK.
    pub fn open(path: impl AsRef<Path>, dek: SecretKey) -> Result<Self, StoreError> {
        Self::open_with_optional_key(path, Some(dek))
    }

    /// Apre un archivio esistente in chiaro, senza password.
    pub fn open_plaintext(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        Self::open_with_optional_key(path, None)
    }

    /// Indica se il file è un archivio in chiaro leggibile senza password.
    pub fn is_plaintext(path: impl AsRef<Path>) -> bool {
        let Ok(raw) = fs::read(path) else {
            return false;
        };
        raw.len() >= PLAIN_MAGIC.len() && &raw[..PLAIN_MAGIC.len()] == PLAIN_MAGIC
    }

    fn open_with_optional_key(
        path: impl AsRef<Path>,
        dek: Option<SecretKey>,
    ) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        // `raw` è il file letto e `image` è il database in chiaro: due buffer che
        // non devono restare in memoria dopo l'apertura.
        let raw = SensitiveBytes::new(
            fs::read(&path).map_err(|_| StoreError::NotFound(path.display().to_string()))?,
        );
        if raw.len() < 9 {
            return Err(StoreError::InvalidFile(
                "intestazione non riconosciuta".into(),
            ));
        }
        let magic = &raw[..8];
        let version = raw[8];
        if magic != VAULT_MAGIC && magic != PLAIN_MAGIC {
            return Err(StoreError::InvalidFile(
                "intestazione non riconosciuta".into(),
            ));
        }
        if version != VAULT_VERSION && version != VAULT_VERSION_LEGACY {
            return Err(StoreError::InvalidFile(format!(
                "versione del contenitore {version} non supportata"
            )));
        }
        let store_dek = dek
            .clone()
            .unwrap_or_else(|| SecretKey::from_bytes([0_u8; 32]));
        let (image, encrypted) = if magic == PLAIN_MAGIC {
            // Un archivio in chiaro non si apre "per caso" con una chiave: chi
            // ha la chiave deve passare dalla modalità cifrata. Senza questo
            // controllo un file sostituito con uno in chiaro aprirebbe una
            // sessione cifrata e la prima `save` riscriverebbe tutto leggibile.
            if dek.is_some() {
                return Err(StoreError::InvalidFile(
                    "l'archivio è senza cifratura: va aperto senza password".into(),
                ));
            }
            (SensitiveBytes::from_slice(&raw[9..]), false)
        } else {
            let key = dek
                .as_ref()
                .ok_or(StoreError::Crypto(CryptoError::WrongCredentials))?;
            let image = aead_open(key, &vault_aad(version), &raw[9..])
                .map_err(|_| StoreError::Crypto(CryptoError::WrongCredentials))?;
            (SensitiveBytes::new(image), true)
        };
        let mut store = Self::from_image(store_dek, image.as_slice(), encrypted)?;
        store.path = Some(path);
        if encrypted && version == VAULT_VERSION_LEGACY {
            // Aggiornamento in place del contenitore: si riscrive subito il file
            // in versione 2, così l'intestazione autenticata non dipende dal
            // prossimo salvataggio dell'utente. `save` scrive un file
            // temporaneo e lo rinomina: un errore lascia intatto il file v1 e
            // l'apertura restituisce errore, un'interruzione dopo la rinomina
            // lascia il file nuovo completo.
            store.save()?;
        }
        Ok(store)
    }

    /// Archivio in memoria (test, prime esecuzioni, import massivi).
    pub fn in_memory(dek: SecretKey) -> Result<Self, StoreError> {
        Self::in_memory_with_mode(dek, true)
    }

    fn in_memory_with_mode(dek: SecretKey, encrypted: bool) -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        let mut store = Self {
            conn,
            path: None,
            dek,
            device_id: Uuid::now_v7(),
            hlc: Hlc::new(),
            encrypted,
        };
        store.prepare()?;
        store.migrate()?;
        Ok(store)
    }

    fn from_image(dek: SecretKey, image: &[u8], encrypted: bool) -> Result<Self, StoreError> {
        let mut conn = Connection::open_in_memory()?;
        conn.deserialize_read_exact(rusqlite::MAIN_DB, image, image.len(), false)?;
        let mut store = Self {
            conn,
            path: None,
            dek,
            device_id: Uuid::now_v7(),
            hlc: Hlc::new(),
            encrypted,
        };
        store.prepare()?;
        // Un archivio aperto può essere più vecchio del codice: si migra in avanti.
        store.migrate()?;
        if let Some(device) = store.meta_get("device_id")? {
            store.device_id = Uuid::parse_str(&device).unwrap_or_else(|_| Uuid::now_v7());
        } else {
            store.meta_set("device_id", &store.device_id.to_string())?;
        }
        Ok(store)
    }

    fn prepare(&mut self) -> Result<(), StoreError> {
        self.conn.pragma_update(None, "foreign_keys", "ON")?;
        self.conn.pragma_update(None, "journal_mode", "MEMORY")?;
        self.conn.pragma_update(None, "synchronous", "OFF")?;
        Ok(())
    }

    fn migrate(&mut self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migration (\
                 version INTEGER PRIMARY KEY,\
                 applied_at TEXT NOT NULL\
             );",
        )?;
        let current: u32 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migration",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        for (version, sql) in schema::MIGRATIONS {
            if *version <= current {
                continue;
            }
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_migration (version, applied_at) VALUES (?1, ?2)",
                params![version, Utc::now().to_rfc3339()],
            )?;
            tx.commit()?;
        }

        if self.meta_get("device_id")?.is_none() {
            self.meta_set("device_id", &self.device_id.to_string())?;
        }
        self.meta_set("schema_version", &SCHEMA_VERSION.to_string())?;
        Ok(())
    }

    /// Percorso del file, se l'archivio è su disco.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn device_id(&self) -> Uuid {
        self.device_id
    }

    /// Immagine SQLite in chiaro. Solo per backup e test: non va mai scritta così.
    pub fn image(&self) -> Result<Vec<u8>, StoreError> {
        let data = self.conn.serialize(rusqlite::MAIN_DB)?;
        Ok(data.to_vec())
    }

    /// Sostituisce l'immagine del database (restore). Non salva: chiamare `save`.
    pub fn load_image(&mut self, image: &[u8]) -> Result<(), StoreError> {
        if image.len() < 16 || &image[..16] != b"SQLite format 3\0" {
            return Err(StoreError::InvalidFile("immagine SQLite non valida".into()));
        }
        self.conn
            .deserialize_read_exact(rusqlite::MAIN_DB, image, image.len(), false)?;
        self.prepare()?;
        self.migrate()?;
        Ok(())
    }

    /// Vero se l'archivio è sigillato con la DEK.
    pub fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    /// Toglie la cifratura e riscrive subito il file in chiaro.
    pub fn disable_encryption(&mut self) -> Result<(), StoreError> {
        if self.encrypted {
            self.encrypted = false;
            self.save()?;
        }
        Ok(())
    }

    /// Attiva la cifratura con una nuova DEK e riscrive subito il file.
    pub fn enable_encryption(&mut self, dek: SecretKey) -> Result<(), StoreError> {
        self.dek = dek;
        self.encrypted = true;
        self.save()
    }

    /// Sigilla e scrive l'archivio (atomico: temporaneo + rinomina).
    #[allow(clippy::needless_pass_by_ref_mut)]
    pub fn save(&mut self) -> Result<(), StoreError> {
        let image = SensitiveBytes::new(self.image()?);
        let Some(path) = self.path.clone() else {
            return Ok(());
        };
        let mut payload = Vec::new();
        if self.encrypted {
            let sealed = aead_seal(&self.dek, &vault_aad(VAULT_VERSION), image.as_slice())?;
            payload.reserve(9 + sealed.len());
            payload.extend_from_slice(VAULT_MAGIC);
            payload.push(VAULT_VERSION);
            payload.extend_from_slice(&sealed);
        } else {
            payload.reserve(9 + image.len());
            payload.extend_from_slice(PLAIN_MAGIC);
            payload.push(VAULT_VERSION);
            payload.extend_from_slice(image.as_slice());
        }
        // Anche nel caso in chiaro il payload contiene il database leggibile:
        // esce di scope azzerato, come l'immagine.
        let payload = SensitiveBytes::new(payload);
        write_atomic(&path, payload.as_slice())
    }

    /// Impronta dell'immagine: serve a verificare un restore identico.
    pub fn image_hash(&self) -> Result<[u8; 32], StoreError> {
        let image = SensitiveBytes::new(self.image()?);
        Ok(sha256(image.as_slice()))
    }

    /// Payload in chiaro del backup: immagine SQLite e DEK corrente.
    pub fn backup_payload(&self) -> Result<Vec<u8>, StoreError> {
        let image = SensitiveBytes::new(self.image()?);
        Ok(encode_backup_payload(image.as_slice(), &self.dek))
    }

    /// Backup cifrato `.cifrabak` (contenitore versionato, ADR 0002).
    pub fn backup_bytes(&self, password: &str, app_version: &str) -> Result<Vec<u8>, StoreError> {
        let payload = SensitiveBytes::new(self.backup_payload()?);
        let created_at = Utc::now().to_rfc3339();
        Ok(cifra_crypto::seal_backup(
            payload.as_slice(),
            password,
            app_version,
            &created_at,
            cifra_crypto::Argon2Params::default(),
        )?)
    }

    /// Scrive un backup cifrato su file.
    pub fn backup_to(
        &self,
        path: impl AsRef<Path>,
        password: &str,
        app_version: &str,
    ) -> Result<(), StoreError> {
        let bytes = self.backup_bytes(password, app_version)?;
        write_atomic(path.as_ref(), &bytes)
    }

    /// Ripristina da un `.cifrabak` e salva.
    ///
    /// Il backup viene aperto e caricato in un archivio di appoggio prima di
    /// toccare quello corrente: password errata, file corrotto o schema non
    /// valido lasciano dati e file esistenti esattamente com'erano. Solo dopo
    /// la validazione l'archivio viene sostituito e salvato in modo atomico.
    pub fn restore_from_bytes(&mut self, sealed: &[u8], password: &str) -> Result<(), StoreError> {
        let payload = SensitiveBytes::new(cifra_crypto::open_backup(sealed, password)?);
        let (image, source_dek) = decode_backup_payload(payload.as_slice())?;
        let image = SensitiveBytes::new(image);
        let mut staged = Self::from_image(self.dek.clone(), image.as_slice(), self.encrypted)?;
        if let Some(source_dek) = source_dek {
            if source_dek.expose() != self.dek.expose() {
                staged.reencrypt_vault_blobs(&source_dek)?;
            }
        }
        staged.path = self.path.clone();
        staged.hlc = self.hlc.clone();
        if staged.path.is_some() {
            staged.save()?;
        }
        *self = staged;
        Ok(())
    }

    /// Ripristina da file.
    pub fn restore_from_file(
        &mut self,
        path: impl AsRef<Path>,
        password: &str,
    ) -> Result<(), StoreError> {
        let bytes = fs::read(path.as_ref())?;
        self.restore_from_bytes(&bytes, password)
    }

    /// Svuota il ledger (usato dal dataset dimostrativo e dai test).
    pub fn clear_ledger(&mut self) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM posting", [])?;
        tx.execute("DELETE FROM journal_entry", [])?;
        tx.commit()?;
        Ok(())
    }

    pub fn meta_get(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT value FROM app_meta WHERE key = ?1", [key], |row| {
                row.get::<_, String>(0)
            })
            .optional()?)
    }

    pub fn meta_set(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO app_meta (key, value) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Numero di righe del change log (diagnostica e test).
    pub fn change_log_len(&self) -> Result<u64, StoreError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM change_log", [], |row| row.get(0))?;
        Ok(count.max(0) as u64)
    }

    /// Ultime modifiche, più recenti prima.
    pub fn recent_changes(&self, limit: u32) -> Result<Vec<ChangeRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, entity, entity_id, op, payload, hlc, created_at \
             FROM change_log ORDER BY seq DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit], |row| {
            Ok(ChangeRecord {
                id: row.get(0)?,
                entity: row.get(1)?,
                entity_id: row.get(2)?,
                op: row.get(3)?,
                payload: row.get(4)?,
                hlc: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // ---- helper interni -------------------------------------------------

    /// Connessione SQLite. Visibile **solo** dentro il crate: la persistenza
    /// passa dai repository, mai da SQL sparso nei crate superiori.
    pub(crate) fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Accesso mutabile, per aprire una transazione.
    pub(crate) fn connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    /// Timbro da usare **prima** di aprire una transazione (evita prestiti
    /// sovrapposti su `self`).
    pub(crate) fn stamp(&mut self) -> (String, String) {
        (self.hlc.next(), Utc::now().to_rfc3339())
    }
}

/// Scrive una riga nel change log **dentro** la transazione della modifica.
/// Funzione libera (non metodo) per non creare due prestiti su `Store` mentre
/// la transazione tiene il borrow mutabile della connessione.
pub(crate) struct ChangeLog<'a> {
    pub entity: &'a str,
    pub entity_id: &'a str,
    pub op: &'a str,
    pub payload: Option<&'a str>,
    pub stamp: &'a str,
    pub created_at: &'a str,
}

pub(crate) fn log_change(
    tx: &rusqlite::Transaction<'_>,
    device_id: Uuid,
    change: ChangeLog<'_>,
) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO change_log \
         (id, device_id, hlc, entity, entity_id, op, payload, schema_version, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            Uuid::now_v7().to_string(),
            device_id.to_string(),
            change.stamp,
            change.entity,
            change.entity_id,
            change.op,
            change.payload,
            SCHEMA_VERSION,
            change.created_at
        ],
    )?;
    Ok(())
}

/// Riga del registro delle modifiche (audit trail consultabile).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRecord {
    pub id: String,
    pub entity: String,
    pub entity_id: String,
    pub op: String,
    pub payload: Option<String>,
    pub hlc: String,
    pub created_at: String,
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let temporary = path.with_extension(format!("cifra-tmp-{}", Uuid::now_v7().simple()));
    fs::write(&temporary, bytes)?;
    restrict_permissions(&temporary)?;
    if let Err(error) = replace_file(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(StoreError::Io(error));
    }
    Ok(())
}

/// Il file dell'archivio contiene tutti i dati finanziari: su Unix nasce
/// leggibile solo dal proprietario (0600). Su Windows i permessi derivano dalla
/// cartella dell'utente (`%LOCALAPPDATA%\Cifra`), già chiusa agli altri account
/// del PC; renderla esplicita richiederebbe le ACL, non ancora fatte.
#[cfg(unix)]
fn restrict_permissions(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Sostituisce il file di destinazione conservando una copia recuperabile se
/// la sostituzione fallisce. Su Unix il rename è già atomico; su Windows il
/// file esistente va spostato prima del rename.
#[cfg(not(windows))]
fn replace_file(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(windows)]
fn replace_file(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    if !destination.exists() {
        return fs::rename(temporary, destination);
    }
    let previous = destination.with_extension(format!("cifra-prev-{}", Uuid::now_v7().simple()));
    fs::rename(destination, &previous)?;
    match fs::rename(temporary, destination) {
        Ok(()) => {
            let _ = fs::remove_file(previous);
            Ok(())
        }
        Err(error) => {
            let _ = fs::rename(&previous, destination);
            Err(error)
        }
    }
}

/// Errore testuale con `Display`, per le conversioni di colonna.
#[derive(Debug)]
struct TextError(String);

impl std::fmt::Display for TextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TextError {}

/// Errore di conversione di una colonna, con il tipo corretto.
pub(crate) fn conversion_error(error: impl std::fmt::Display) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        0,
        rusqlite::types::Type::Text,
        Box::new(TextError(error.to_string())),
    )
}

pub(crate) fn parse_date(text: &str) -> rusqlite::Result<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(conversion_error)
}

pub(crate) fn parse_currency(text: &str) -> rusqlite::Result<cifra_money::Currency> {
    cifra_money::Currency::from_code(text).map_err(conversion_error)
}

pub(crate) fn parse_decimal(text: &str) -> rusqlite::Result<rust_decimal::Decimal> {
    use std::str::FromStr;
    rust_decimal::Decimal::from_str(text).map_err(conversion_error)
}

pub(crate) fn fmt_date(date: chrono::NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_domain::{
        Account, AccountKind, BatchStatus, Category, CategoryKind, ImportBatch, InflationPoint,
        JournalEntry, Security, SecurityExposure, SecurityKind,
    };
    use cifra_money::{Currency, Money};

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn test_store() -> Store {
        Store::in_memory(SecretKey::from_bytes([7_u8; 32])).unwrap()
    }

    fn bank_and_salary(store: &mut Store) -> (Account, Account) {
        let bank = Account::new(
            AccountKind::Asset,
            "Conto corrente",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let salary = Account::new(
            AccountKind::Income,
            "Stipendio",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&bank).unwrap();
        store.insert_account(&salary).unwrap();
        let entry = JournalEntry::transfer(
            date(2026, 1, 27),
            bank.id,
            salary.id,
            Money::from_minor(200000, Currency::EUR),
            "Stipendio gennaio",
        )
        .unwrap();
        store.insert_entry(&entry).unwrap();
        (bank, salary)
    }

    #[test]
    fn goals_upsert_and_delete_by_identity() {
        let mut store = test_store();
        let mut goal = cifra_domain::Goal::new(
            "Vacanza",
            Money::from_minor(120000, Currency::EUR),
            date(2026, 8, 1),
        );
        goal.allocated = Money::from_minor(20000, Currency::EUR);
        goal.monthly = Money::from_minor(10000, Currency::EUR);
        store.upsert_goal(&goal).unwrap();

        goal.monthly = Money::from_minor(15000, Currency::EUR);
        goal.allocated = Money::from_minor(30000, Currency::EUR);
        store.upsert_goal(&goal).unwrap();

        let stored = store.goals().unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, goal.id);
        assert_eq!(stored[0].monthly.minor(), 15000);
        assert_eq!(stored[0].allocated.minor(), 30000);

        store.delete_goal(&goal.id.to_string()).unwrap();
        assert!(store.goals().unwrap().is_empty());
        assert!(matches!(
            store.delete_goal(&goal.id.to_string()),
            Err(StoreError::MissingEntity(_))
        ));
    }

    #[test]
    fn migrations_are_idempotent_and_schema_is_current() {
        let mut store = test_store();
        let version: u32 = store
            .conn
            .query_row("SELECT MAX(version) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        store.migrate().unwrap();
        let count: u32 = store
            .conn
            .query_row("SELECT COUNT(*) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, SCHEMA_VERSION);
    }

    /// Un archivio fermo alla v4, senza le tabelle degli investimenti estese,
    /// si apre, si migra sul posto e conserva ogni riga già presente.
    #[test]
    fn archivio_vecchio_riceve_le_tabelle_investimenti_senza_perdere_righe() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vecchio.cifra");
        let security_id = Uuid::now_v7();
        let account_id = Uuid::now_v7();
        {
            let conn = Connection::open_in_memory().unwrap();
            conn.execute_batch(
                "CREATE TABLE schema_migration (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
            )
            .unwrap();
            for (version, sql) in schema::MIGRATIONS.iter().take(4) {
                conn.execute_batch(sql).unwrap();
                conn.execute(
                    "INSERT INTO schema_migration (version, applied_at) VALUES (?1, '2025-01-01T00:00:00Z')",
                    params![version],
                )
                .unwrap();
            }
            conn.execute(
                "INSERT INTO account (id, kind, name, currency, opened_on) VALUES (?1, 'security_holding', 'Titoli', 'EUR', '2025-01-02')",
                params![account_id.to_string()],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO security (id, isin, ticker, name, kind, currency) VALUES (?1, 'IE00B4L5Y983', 'SWDA', 'ETF vecchio', 'etf', 'EUR')",
                params![security_id.to_string()],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO lot (id, security_id, account_id, qty_open, unit_cost, cost_currency, acquired_on) VALUES (?1, ?2, ?3, '10', '100', 'EUR', '2025-03-01')",
                params![
                    Uuid::now_v7().to_string(),
                    security_id.to_string(),
                    account_id.to_string()
                ],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO price (security_id, on_date, value, currency, source) VALUES (?1, '2025-06-02', '115', 'EUR', 'manuale')",
                params![security_id.to_string()],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO allocation_target (id, label, weight) VALUES (?1, 'Azioni', '0.7')",
                params![Uuid::now_v7().to_string()],
            )
            .unwrap();
            let image = conn.serialize(rusqlite::MAIN_DB).unwrap();
            let mut file = Vec::with_capacity(9 + image.len());
            file.extend_from_slice(PLAIN_MAGIC);
            file.push(VAULT_VERSION);
            file.extend_from_slice(&image);
            fs::write(&path, file).unwrap();
        }

        let mut store = Store::open_plaintext(&path).unwrap();
        let version: u32 = store
            .conn
            .query_row("SELECT MAX(version) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);

        // Le righe vecchie restano: strumento, lotto, prezzo, target.
        assert_eq!(store.securities().unwrap().len(), 1);
        assert_eq!(store.lots(None).unwrap().len(), 1);
        assert_eq!(store.allocation_targets().unwrap().len(), 1);
        let prices: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM price", [], |row| row.get(0))
            .unwrap();
        assert_eq!(prices, 1, "il prezzo è sparito con la migrazione");

        // Le tabelle e le colonne nuove esistono e accettano scritture.
        store
            .conn
            .execute("UPDATE security SET asset_class = 'Azioni'", [])
            .unwrap();
        let exposures: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM security_exposure", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(exposures, 0);
        store.save().unwrap();
    }

    #[test]
    fn balances_come_from_postings() {
        let mut store = test_store();
        let (bank, salary) = bank_and_salary(&mut store);
        let balance = store.balance(bank.id, date(2026, 1, 31)).unwrap();
        assert_eq!(balance.minor(), 200000);
        let balance = store.balance(salary.id, date(2026, 1, 31)).unwrap();
        assert_eq!(balance.minor(), -200000);
        // Prima della scrittura il saldo è zero.
        let before = store.balance(bank.id, date(2025, 12, 31)).unwrap();
        assert_eq!(before.minor(), 0);
    }

    #[test]
    fn daily_balances_and_facts_follow_insert_update_delete_and_change_log() {
        let mut store = test_store();
        let bank = Account::new(AccountKind::Asset, "Banca", Currency::EUR, date(2025, 1, 1));
        let expense = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&bank).unwrap();
        store.insert_account(&expense).unwrap();
        let category = Category::new(CategoryKind::Expense, "Alimentari");
        store.insert_category(&category).unwrap();
        let payee = store.ensure_payee("Mercato").unwrap();

        let mut entry = JournalEntry::transfer(
            date(2025, 2, 10),
            bank.id,
            expense.id,
            Money::from_minor(-1234, Currency::EUR),
            "Spesa",
        )
        .unwrap();
        entry.postings[1].category_id = Some(category.id);
        entry.payee_id = Some(payee);
        store.insert_entry(&entry).unwrap();

        assert_eq!(
            store.balance(bank.id, date(2025, 2, 28)).unwrap().minor(),
            -1234
        );
        let facts = store
            .overview_facts(date(2025, 2, 10), date(2025, 2, 10))
            .unwrap();
        let expense_fact = facts
            .iter()
            .find(|fact| fact.account_id == expense.id)
            .expect("fatto della spesa");
        assert_eq!(expense_fact.sum_minor, 1234);
        assert_eq!(expense_fact.category_id, Some(category.id));
        assert_eq!(expense_fact.payee_id, Some(payee));
        let seq: i64 = store
            .conn
            .query_row("SELECT MAX(seq) FROM change_log", [], |row| row.get(0))
            .unwrap();
        assert_eq!(store.materialized_change_seq().unwrap(), seq as u64);

        // Modifica data e controparte: il giorno vecchio deve sparire.
        let mut changed = store.entry(entry.id).unwrap().unwrap();
        changed.booked_on = date(2025, 3, 2);
        changed.value_on = changed.booked_on;
        let other_payee = store.ensure_payee("Altro mercato").unwrap();
        changed.payee_id = Some(other_payee);
        store.update_entry(&changed).unwrap();
        assert!(!store
            .overview_facts(date(2025, 2, 10), date(2025, 2, 10))
            .unwrap()
            .iter()
            .any(|fact| fact.account_id == expense.id));
        let moved = store
            .overview_facts(date(2025, 3, 2), date(2025, 3, 2))
            .unwrap();
        assert_eq!(
            moved
                .iter()
                .find(|fact| fact.account_id == expense.id)
                .unwrap()
                .payee_id,
            Some(other_payee)
        );
        assert_eq!(
            store.balance(bank.id, date(2025, 2, 28)).unwrap().minor(),
            0
        );
        assert_eq!(
            store.balance(bank.id, date(2025, 3, 31)).unwrap().minor(),
            -1234
        );

        store.delete_entry(entry.id).unwrap();
        assert_eq!(
            store.balance(bank.id, date(2025, 3, 31)).unwrap().minor(),
            0
        );
        assert!(store
            .overview_facts(date(2025, 3, 2), date(2025, 3, 2))
            .unwrap()
            .is_empty());
        let seq: i64 = store
            .conn
            .query_row("SELECT MAX(seq) FROM change_log", [], |row| row.get(0))
            .unwrap();
        assert_eq!(store.materialized_change_seq().unwrap(), seq as u64);
    }

    #[test]
    fn overview_aggregate_equals_direct_query_and_rebuild() {
        let mut store = test_store();
        let bank = Account::new(AccountKind::Asset, "Banca", Currency::EUR, date(2025, 1, 1));
        let income = Account::new(
            AccountKind::Income,
            "Reddito",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let expense = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let usd_bank = Account::new(
            AccountKind::Asset,
            "Banca USD",
            Currency::USD,
            date(2025, 1, 1),
        );
        let usd_expense = Account::new(
            AccountKind::Expense,
            "Spese USD",
            Currency::USD,
            date(2025, 1, 1),
        );
        for account in [&bank, &income, &expense, &usd_bank, &usd_expense] {
            store.insert_account(account).unwrap();
        }
        let food = Category::new(CategoryKind::Expense, "Alimentari");
        let housing = Category::new(CategoryKind::Expense, "Casa");
        store.insert_category(&food).unwrap();
        store.insert_category(&housing).unwrap();
        let market = store.ensure_payee("Mercato").unwrap();

        let salary = JournalEntry::transfer(
            date(2025, 1, 5),
            bank.id,
            income.id,
            Money::from_minor(5000, Currency::EUR),
            "Stipendio",
        )
        .unwrap();
        store.insert_entry(&salary).unwrap();
        let mut groceries = JournalEntry::transfer(
            date(2025, 1, 10),
            bank.id,
            expense.id,
            Money::from_minor(-1200, Currency::EUR),
            "Spesa",
        )
        .unwrap();
        groceries.postings[1].category_id = Some(food.id);
        groceries.payee_id = Some(market);
        store.insert_entry(&groceries).unwrap();
        let mut rent = JournalEntry::transfer(
            date(2025, 1, 15),
            bank.id,
            expense.id,
            Money::from_minor(-800, Currency::EUR),
            "Affitto",
        )
        .unwrap();
        rent.postings[1].category_id = Some(housing.id);
        store.insert_entry(&rent).unwrap();
        let usd = JournalEntry::transfer(
            date(2025, 1, 20),
            usd_bank.id,
            usd_expense.id,
            Money::from_minor(-100, Currency::USD),
            "Spesa USD",
        )
        .unwrap();
        store.insert_entry(&usd).unwrap();

        // Una modifica di data/beneficiario e una cancellazione devono essere
        // riflesse sia nei saldi sia nei fatti, non solo nei posting.
        let mut moved = store.entry(groceries.id).unwrap().unwrap();
        moved.booked_on = date(2025, 1, 11);
        moved.value_on = moved.booked_on;
        store.update_entry(&moved).unwrap();
        store.delete_entry(rent.id).unwrap();

        let facts = store
            .overview_facts(date(2025, 1, 1), date(2025, 1, 31))
            .unwrap();
        let mut direct = std::collections::BTreeMap::new();
        {
            let mut stmt = store
                .conn
                .prepare(
                    "SELECT e.booked_on, p.account_id, COALESCE(p.category_id, ''), \
                            COALESCE(e.payee_id, ''), p.currency, COUNT(*), SUM(p.amount_minor), \
                            MIN(p.amount_minor), MAX(p.amount_minor), MIN(e.booked_on), MAX(e.booked_on) \
                     FROM posting p JOIN journal_entry e ON e.id = p.entry_id \
                     GROUP BY e.booked_on, p.account_id, COALESCE(p.category_id, ''), \
                              COALESCE(e.payee_id, ''), p.currency",
                )
                .unwrap();
            let rows = stmt
                .query_map([], |row| {
                    Ok((
                        format!(
                            "{}|{}|{}|{}|{}",
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, String>(3)?,
                            row.get::<_, String>(4)?
                        ),
                        (
                            row.get::<_, i64>(5)?,
                            row.get::<_, i64>(6)?,
                            row.get::<_, i64>(7)?,
                            row.get::<_, i64>(8)?,
                            row.get::<_, String>(9)?,
                            row.get::<_, String>(10)?,
                        ),
                    ))
                })
                .unwrap();
            for row in rows {
                let (key, value) = row.unwrap();
                direct.insert(key, value);
            }
        }
        let materialized: std::collections::BTreeMap<_, _> = facts
            .iter()
            .map(|fact| {
                (
                    format!(
                        "{}|{}|{}|{}|{}",
                        fact.on_date,
                        fact.account_id,
                        fact.category_id
                            .map(|id| id.to_string())
                            .unwrap_or_default(),
                        fact.payee_id.map(|id| id.to_string()).unwrap_or_default(),
                        fact.currency.code()
                    ),
                    (
                        fact.count as i64,
                        fact.sum_minor,
                        fact.min_minor,
                        fact.max_minor,
                        fact.first_on.to_string(),
                        fact.last_on.to_string(),
                    ),
                )
            })
            .collect();
        assert_eq!(materialized, direct);

        // Il saldo materializzato coincide con la somma diretta dei posting.
        for account in [bank.id, income.id, expense.id, usd_bank.id, usd_expense.id] {
            let direct_balance: i64 = store
                .conn
                .query_row(
                    "SELECT COALESCE(SUM(amount_minor), 0) FROM posting WHERE account_id = ?1",
                    [account.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                store.balance(account, date(2025, 12, 31)).unwrap().minor(),
                direct_balance
            );
        }

        store.rebuild_materialized().unwrap();
        let rebuilt = store
            .overview_facts(date(2025, 1, 1), date(2025, 1, 31))
            .unwrap();
        let rebuilt_map: std::collections::BTreeMap<_, _> = rebuilt
            .iter()
            .map(|fact| {
                (
                    format!(
                        "{}|{}|{}|{}|{}",
                        fact.on_date,
                        fact.account_id,
                        fact.category_id
                            .map(|id| id.to_string())
                            .unwrap_or_default(),
                        fact.payee_id.map(|id| id.to_string()).unwrap_or_default(),
                        fact.currency.code()
                    ),
                    (
                        fact.count as i64,
                        fact.sum_minor,
                        fact.min_minor,
                        fact.max_minor,
                        fact.first_on.to_string(),
                        fact.last_on.to_string(),
                    ),
                )
            })
            .collect();
        assert_eq!(rebuilt_map, direct);
    }

    #[test]
    fn daily_balances_survive_a_reopen_of_the_vault() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("m1-03.cifra");
        let key = SecretKey::from_bytes([11_u8; 32]);
        let expected_balance;
        let expected_facts;
        {
            let mut store = Store::create(&path, key.clone()).unwrap();
            let bank = Account::new(AccountKind::Asset, "Banca", Currency::EUR, date(2025, 1, 1));
            let expense = Account::new(
                AccountKind::Expense,
                "Spese",
                Currency::EUR,
                date(2025, 1, 1),
            );
            store.insert_account(&bank).unwrap();
            store.insert_account(&expense).unwrap();
            let entry = JournalEntry::transfer(
                date(2025, 4, 3),
                bank.id,
                expense.id,
                Money::from_minor(-4321, Currency::EUR),
                "Persistenza",
            )
            .unwrap();
            store.insert_entry(&entry).unwrap();
            expected_balance = store.balance(bank.id, date(2025, 12, 31)).unwrap().minor();
            expected_facts = store
                .overview_facts(date(2025, 4, 3), date(2025, 4, 3))
                .unwrap();
            store.save().unwrap();
        }
        let mut reopened = Store::open(&path, key).unwrap();
        let bank = reopened
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Banca")
            .unwrap();
        assert_eq!(
            reopened
                .balance(bank.id, date(2025, 12, 31))
                .unwrap()
                .minor(),
            expected_balance
        );
        assert_eq!(
            reopened
                .overview_facts(date(2025, 4, 3), date(2025, 4, 3))
                .unwrap(),
            expected_facts
        );
        reopened.rebuild_materialized().unwrap();
        assert_eq!(
            reopened
                .overview_facts(date(2025, 4, 3), date(2025, 4, 3))
                .unwrap(),
            expected_facts
        );
    }

    #[test]
    fn existing_v4_archive_is_backfilled_when_reopened() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v4.cifra");
        let key = SecretKey::from_bytes([12_u8; 32]);
        let bank_id;
        {
            let mut store = Store::create(&path, key.clone()).unwrap();
            let bank = Account::new(AccountKind::Asset, "Banca", Currency::EUR, date(2025, 1, 1));
            let expense = Account::new(
                AccountKind::Expense,
                "Spese",
                Currency::EUR,
                date(2025, 1, 1),
            );
            store.insert_account(&bank).unwrap();
            store.insert_account(&expense).unwrap();
            bank_id = bank.id;
            // Simula un archivio creato prima della v5: nessuna tabella
            // materializzata e nessun trigger v5, ma dati già presenti.
            for trigger in [
                "trg_change_log_materialized",
                "trg_entry_postings_before_delete",
                "trg_posting_daily_insert",
                "trg_posting_daily_delete",
                "trg_posting_daily_update",
                "trg_posting_fact_insert",
                "trg_posting_fact_delete",
                "trg_posting_fact_update",
            ] {
                store
                    .conn
                    .execute(&format!("DROP TRIGGER IF EXISTS {trigger}"), [])
                    .unwrap();
            }
            store.conn.execute("DROP TABLE overview_fact", []).unwrap();
            store.conn.execute("DROP TABLE daily_balance", []).unwrap();
            store
                .conn
                .execute("DROP TABLE materialized_state", [])
                .unwrap();
            store
                .conn
                .execute("DROP TABLE benchmark_point", [])
                .unwrap();
            store.conn.execute("DROP TABLE benchmark", []).unwrap();
            store.conn.execute("DROP TABLE income_event", []).unwrap();
            store
                .conn
                .execute("DROP TABLE inflation_index", [])
                .unwrap();
            store
                .conn
                .execute("DROP TABLE security_exposure", [])
                .unwrap();
            store.conn.execute("DROP TABLE lot_transfer", []).unwrap();
            store.conn.execute("DROP TABLE lot_split", []).unwrap();
            store.conn.execute("DROP TABLE cost_point", []).unwrap();
            // v12: tag e legame categoria-tag, da ricreare insieme alle altre.
            store.conn.execute("DROP TABLE category_tag", []).unwrap();
            store.conn.execute("DROP TABLE tag", []).unwrap();
            // v15: polizze, create dalla migrazione come le altre tabelle.
            store
                .conn
                .execute("DROP TABLE insurance_policy", [])
                .unwrap();
            // v16: risposte al questionario del profilo (INV-11).
            store
                .conn
                .execute("DROP TABLE investor_profile_response", [])
                .unwrap();
            // v17: eventi della linea della vita (PIA-8).
            store.conn.execute("DROP TABLE life_event", []).unwrap();
            // v18: scenari «e se…» (PIA-9).
            store.conn.execute("DROP TABLE scenario_shock", []).unwrap();
            store.conn.execute("DROP TABLE scenario", []).unwrap();
            // v19: cassaforte documenti (ARC-2): prima il contenuto, poi i
            // metadati, perché il contenuto li referenzia.
            store.conn.execute("DROP TABLE vault_blob", []).unwrap();
            store.conn.execute("DROP TABLE vault_document", []).unwrap();
            // v20: registro delle esportazioni (ARC-3).
            store.conn.execute("DROP TABLE export_job", []).unwrap();
            // v21: indice sulla data per il filtro di periodo della cronologia.
            store
                .conn
                .execute("DROP INDEX idx_change_log_created", [])
                .unwrap();
            // v22: tag detraibile o deducibile sui movimenti (FIS-5).
            store
                .conn
                .execute("DROP TABLE entry_deductible_tag", [])
                .unwrap();
            // v23: registro delle chiamate di rete (IMP-4).
            store.conn.execute("DROP TABLE network_call", []).unwrap();
            for column in ["asset_class", "region", "sector", "issuer"] {
                store
                    .conn
                    .execute(&format!("ALTER TABLE security DROP COLUMN {column}"), [])
                    .unwrap();
            }
            store
                .conn
                .execute("DELETE FROM schema_migration WHERE version >= 5", [])
                .unwrap();
            let entry = JournalEntry::transfer(
                date(2025, 5, 6),
                bank.id,
                expense.id,
                Money::from_minor(-777, Currency::EUR),
                "Storico",
            )
            .unwrap();
            store.insert_entry(&entry).unwrap();
            store.save().unwrap();
        }
        let reopened = Store::open(&path, key).unwrap();
        assert_eq!(
            reopened
                .balance(bank_id, date(2025, 12, 31))
                .unwrap()
                .minor(),
            -777
        );
        let facts = reopened
            .overview_facts(date(2025, 5, 6), date(2025, 5, 6))
            .unwrap();
        assert_eq!(facts.len(), 2);
        assert_eq!(
            facts
                .iter()
                .find(|fact| fact.account_id == bank_id)
                .unwrap()
                .sum_minor,
            -777
        );
    }

    #[test]
    fn bulk_status_update_is_atomic_when_an_id_is_missing() {
        let mut store = test_store();
        let (bank, _) = bank_and_salary(&mut store);
        let entry_id: String = store
            .conn
            .query_row(
                "SELECT id FROM journal_entry WHERE memo = 'Stipendio gennaio'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let entry_id = cifra_domain::EntryId(uuid::Uuid::parse_str(&entry_id).unwrap());
        let before_log = store.change_log_len().unwrap();
        let result = store.set_entries_status(
            &[entry_id, cifra_domain::EntryId::new()],
            cifra_domain::EntryStatus::Reconciled,
        );
        assert!(matches!(result, Err(StoreError::MissingEntity(_))));
        assert_eq!(
            store.entry(entry_id).unwrap().unwrap().status,
            cifra_domain::EntryStatus::Cleared
        );
        assert_eq!(store.change_log_len().unwrap(), before_log);
        let _ = bank;
    }

    #[test]
    fn fx_rates_are_positive_dated_and_triangulated_via_eur() {
        let mut store = test_store();
        store
            .upsert_fx(&cifra_domain::FxPoint {
                on: date(2026, 1, 10),
                base: Currency::EUR,
                quote: Currency::USD,
                value: rust_decimal::Decimal::new(110, 2),
                source: "test".into(),
            })
            .unwrap();
        store
            .upsert_fx(&cifra_domain::FxPoint {
                on: date(2026, 1, 10),
                base: Currency::EUR,
                quote: Currency::GBP,
                value: rust_decimal::Decimal::new(80, 2),
                source: "test".into(),
            })
            .unwrap();
        assert_eq!(
            store
                .fx_at(Currency::USD, Currency::EUR, date(2026, 1, 10))
                .unwrap(),
            Some(rust_decimal::Decimal::ONE / rust_decimal::Decimal::new(110, 2))
        );
        let expected = (rust_decimal::Decimal::ONE / rust_decimal::Decimal::new(110, 2))
            * rust_decimal::Decimal::new(80, 2);
        assert_eq!(
            store
                .fx_at(Currency::USD, Currency::GBP, date(2026, 1, 10))
                .unwrap(),
            Some(expected)
        );
        assert!(store
            .fx_at(Currency::USD, Currency::GBP, date(2026, 1, 9))
            .unwrap()
            .is_none());
        assert!(store
            .upsert_fx(&cifra_domain::FxPoint {
                on: date(2026, 1, 10),
                base: Currency::EUR,
                quote: Currency::CHF,
                value: rust_decimal::Decimal::ZERO,
                source: "test".into(),
            })
            .is_err());
        assert!(store
            .upsert_fx(&cifra_domain::FxPoint {
                on: date(2026, 1, 10),
                base: Currency::EUR,
                quote: Currency::CHF,
                value: -rust_decimal::Decimal::ONE,
                source: "test".into(),
            })
            .is_err());
    }

    #[test]
    fn change_log_is_append_only_and_written_in_transaction() {
        let mut store = test_store();
        bank_and_salary(&mut store);
        assert!(store.change_log_len().unwrap() >= 3);
        let update = store
            .conn
            .execute("UPDATE change_log SET op = 'insert'", []);
        assert!(
            update.is_err(),
            "il trigger deve impedire UPDATE sul change_log"
        );
        let delete = store.conn.execute("DELETE FROM change_log", []);
        assert!(
            delete.is_err(),
            "il trigger deve impedire DELETE sul change_log"
        );
    }

    #[test]
    fn unbalanced_entry_never_reaches_the_database() {
        let mut store = test_store();
        let (bank, salary) = bank_and_salary(&mut store);
        let mut entry = JournalEntry::transfer(
            date(2026, 2, 1),
            bank.id,
            salary.id,
            Money::from_minor(100, Currency::EUR),
            "rotto",
        )
        .unwrap();
        entry.postings[0].amount = Money::from_minor(101, Currency::EUR);
        assert!(store.insert_entry(&entry).is_err());
    }

    #[test]
    fn vault_file_contains_no_plaintext_and_reopens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("archivio.cifra");
        let dek = SecretKey::from_bytes([3_u8; 32]);
        {
            let mut store = Store::create(&path, dek.clone()).unwrap();
            bank_and_salary(&mut store);
            store.save().unwrap();
        }
        let raw = fs::read(&path).unwrap();
        assert_eq!(&raw[..8], VAULT_MAGIC);
        for needle in [
            b"Stipendio".as_slice(),
            b"Conto corrente".as_slice(),
            b"SQLite format 3".as_slice(),
        ] {
            assert!(
                !raw.windows(needle.len()).any(|window| window == needle),
                "il file cifrato non deve contenere {:?}",
                String::from_utf8_lossy(needle)
            );
        }
        let store = Store::open(&path, dek).unwrap();
        let accounts = store.accounts().unwrap();
        assert_eq!(accounts.len(), 2);
    }

    #[test]
    fn vault_preesistente_si_apre_ancora_dopo_l_hardening() {
        // Il file è costruito a mano con il formato v1 (magic, versione, corpo
        // sigillato con la DEK e l'AAD del database): è ciò che esisteva prima
        // dell'hardening, non un file scritto da `save`.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preesistente.cifra");
        let dek = SecretKey::from_bytes([11_u8; 32]);

        let mut source = Store::in_memory(dek.clone()).unwrap();
        bank_and_salary(&mut source);
        let image = source.image().unwrap();
        let sealed = aead_seal(&dek, DB_AAD, &image).unwrap();
        let mut file = Vec::new();
        file.extend_from_slice(VAULT_MAGIC);
        file.push(VAULT_VERSION_LEGACY);
        file.extend_from_slice(&sealed);
        fs::write(&path, &file).unwrap();

        let store = Store::open(&path, dek).unwrap();
        assert!(store.is_encrypted());
        assert_eq!(store.accounts().unwrap().len(), 2);
        assert!(store.image_hash().is_ok());
    }

    #[test]
    fn il_contenitore_scritto_oggi_autentica_l_intestazione() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("intestazione.cifra");
        let dek = SecretKey::from_bytes([21_u8; 32]);
        {
            let mut store = Store::create(&path, dek.clone()).unwrap();
            bank_and_salary(&mut store);
            store.save().unwrap();
        }
        let raw = fs::read(&path).unwrap();
        assert_eq!(raw[8], VAULT_VERSION, "il file nuovo deve essere v2");
        // La versione è dentro l'AAD: abbassarla a 1 cambia l'AAD e il tag non
        // torna più, quindi il file viene rifiutato invece di essere aperto.
        let mut downgraded = raw.clone();
        downgraded[8] = VAULT_VERSION_LEGACY;
        fs::write(&path, &downgraded).unwrap();
        assert!(matches!(
            Store::open(&path, dek.clone()),
            Err(StoreError::Crypto(CryptoError::WrongCredentials))
        ));
        // Magic diverso: file estraneo, rifiutato prima della crittografia.
        let mut foreign = raw.clone();
        foreign[..8].copy_from_slice(b"ALTRODB1");
        fs::write(&path, &foreign).unwrap();
        assert!(matches!(
            Store::open(&path, dek.clone()),
            Err(StoreError::InvalidFile(_))
        ));
        // Versione futura: rifiutata, nessun tentativo di interpretazione.
        let mut future = raw.clone();
        future[8] = 9;
        fs::write(&path, &future).unwrap();
        assert!(matches!(
            Store::open(&path, dek),
            Err(StoreError::InvalidFile(_))
        ));
    }

    /// Un file in chiaro al posto del vault non deve aprire una sessione
    /// cifrata: la prima `save` riscriverebbe tutto leggibile e la cifratura
    /// sparirebbe senza avviso. La modalità in chiaro si apre solo con
    /// `open_plaintext`, che la UI chiama dopo aver visto la magic `CIFRAPL1`.
    #[test]
    fn un_archivio_in_chiaro_non_si_apre_con_la_chiave() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sostituito.cifra");
        {
            let mut store = Store::create_plaintext(&path).unwrap();
            bank_and_salary(&mut store);
            store.save().unwrap();
        }
        assert!(Store::is_plaintext(&path));
        assert!(matches!(
            Store::open(&path, SecretKey::from_bytes([31_u8; 32])),
            Err(StoreError::InvalidFile(_))
        ));
        assert!(Store::open_plaintext(&path).is_ok());
    }

    #[test]
    fn apertura_e_salvataggio_azzerano_i_buffer_sensibili() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("azzera.cifra");
        let dek = SecretKey::from_bytes([13_u8; 32]);
        {
            let mut store = Store::create(&path, dek.clone()).unwrap();
            bank_and_salary(&mut store);
            store.save().unwrap();
        }

        let before = cifra_crypto::wiped_buffers();
        {
            let mut store = Store::open(&path, dek).unwrap();
            assert_eq!(store.accounts().unwrap().len(), 2);
            store.save().unwrap();
        }
        let wiped = cifra_crypto::wiped_buffers() - before;
        assert!(
            wiped >= 4,
            "il percorso di apertura e salvataggio ha azzerato solo {wiped} buffer"
        );
    }

    #[test]
    fn plaintext_vault_opens_without_password_and_can_be_encrypted_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("in-chiaro.cifra");
        let dek = SecretKey::from_bytes([5_u8; 32]);
        {
            let mut store = Store::create(&path, dek.clone()).unwrap();
            bank_and_salary(&mut store);
            store.disable_encryption().unwrap();
            assert!(!store.is_encrypted());
        }
        let raw = fs::read(&path).unwrap();
        assert_eq!(&raw[..8], PLAIN_MAGIC);
        assert!(raw.windows(16).any(|window| window == b"SQLite format 3\0"));
        assert!(Store::is_plaintext(&path));

        let mut reopened = Store::open_plaintext(&path).unwrap();
        assert!(!reopened.is_encrypted());
        assert_eq!(reopened.accounts().unwrap().len(), 2);
        reopened.enable_encryption(dek.clone()).unwrap();
        assert!(reopened.is_encrypted());
        assert!(!Store::is_plaintext(&path));

        let encrypted = Store::open(&path, dek).unwrap();
        assert_eq!(encrypted.accounts().unwrap().len(), 2);
    }

    #[test]
    fn backup_restore_is_byte_identical() {
        let mut store = test_store();
        bank_and_salary(&mut store);
        let before = store.image_hash().unwrap();
        let backup = store
            .backup_bytes("password-lunga-di-prova", "0.1.0")
            .unwrap();

        let mut restored = Store::in_memory(SecretKey::from_bytes([9_u8; 32])).unwrap();
        restored
            .restore_from_bytes(&backup, "password-lunga-di-prova")
            .unwrap();
        assert_eq!(restored.image_hash().unwrap(), before);
        assert!(restored.restore_from_bytes(&backup, "sbagliata").is_err());
    }

    #[test]
    fn restore_replaces_archive_only_after_validation() {
        let mut source = test_store();
        bank_and_salary(&mut source);
        let original_hash = source.image_hash().unwrap();
        let backup = source
            .backup_bytes("password-lunga-di-prova", "0.1.0")
            .unwrap();

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("destinazione.cifra");
        let target_key = SecretKey::from_bytes([17_u8; 32]);
        let mut target = Store::create(&path, target_key.clone()).unwrap();
        let before_hash = target.image_hash().unwrap();
        let before_file = fs::read(&path).unwrap();

        let mut corrupt = backup.clone();
        let last = corrupt.len() - 1;
        corrupt[last] ^= 0x01;
        let mut unsupported = backup.clone();
        unsupported[8] = 2;
        let cases: Vec<(&[u8], &str, &str)> = vec![
            (&backup, "password-sbagliata", "password"),
            (&corrupt, "password-lunga-di-prova", "password"),
            (&backup[..20], "password-lunga-di-prova", "corrotti"),
            (b"non e un backup", "password-lunga-di-prova", "backup"),
            (&unsupported, "password-lunga-di-prova", "non supportata"),
        ];
        for (bytes, password, expected) in cases {
            let error = target.restore_from_bytes(bytes, password).unwrap_err();
            assert!(
                error.to_string().contains(expected),
                "errore inatteso: {error}"
            );
            assert_eq!(
                target.image_hash().unwrap(),
                before_hash,
                "un restore fallito non deve cambiare l'archivio in memoria"
            );
            assert_eq!(
                fs::read(&path).unwrap(),
                before_file,
                "un restore fallito non deve riscrivere il file"
            );
        }

        target
            .restore_from_bytes(&backup, "password-lunga-di-prova")
            .unwrap();
        assert_eq!(target.image_hash().unwrap(), original_hash);
        target
            .restore_from_bytes(&backup, "password-lunga-di-prova")
            .unwrap();
        assert_eq!(
            target.image_hash().unwrap(),
            original_hash,
            "ripristinare due volte lo stesso backup è idempotente"
        );

        let reopened = Store::open(&path, target_key).unwrap();
        assert_eq!(reopened.accounts().unwrap().len(), 2);
        assert!(Store::open(&path, SecretKey::from_bytes([9_u8; 32])).is_err());
        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains("cifra-tmp") || name.contains("cifra-prev"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "file temporanei rimasti: {leftovers:?}"
        );
    }

    #[test]
    fn deleted_entry_cascades_postings() {
        let mut store = test_store();
        let (bank, salary) = bank_and_salary(&mut store);
        let entry = JournalEntry::transfer(
            date(2026, 3, 1),
            bank.id,
            salary.id,
            Money::from_minor(1000, Currency::EUR),
            "da cancellare",
        )
        .unwrap();
        store.insert_entry(&entry).unwrap();
        store.delete_entry(entry.id).unwrap();
        assert!(store.entry(entry.id).unwrap().is_none());
        let remaining: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM posting", [], |row| row.get(0))
            .unwrap();
        assert_eq!(remaining, 2);
    }
    #[test]
    fn import_commit_rolls_back_everything_on_failure() {
        let mut store = test_store();
        let (bank, salary) = bank_and_salary(&mut store);
        let batch = ImportBatch {
            id: Uuid::now_v7(),
            source_name: "estratto.csv".into(),
            format: "csv".into(),
            imported_at: "2026-12-02T10:00:00Z".into(),
            row_count: 0,
            status: BatchStatus::Draft,
        };
        let first = JournalEntry::transfer(
            date(2026, 11, 3),
            bank.id,
            salary.id,
            Money::from_minor(1000, Currency::EUR),
            "prima riga",
        )
        .unwrap();
        // Stesso id: la seconda inserzione viola la chiave primaria dopo che la
        // prima è già stata scritta nella transazione. Tutto deve tornare indietro.
        let second = first.clone();
        let result = store.commit_import_batch(&batch, &[], &[first.clone(), second]);
        assert!(result.is_err());
        assert!(store.entry(first.id).unwrap().is_none());
        let batches: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM import_batch", [], |row| row.get(0))
            .unwrap();
        assert_eq!(batches, 0);
        let rows: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM import_row", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn import_profiles_are_saved_and_reloaded_by_signature() {
        let mut store = test_store();
        assert!(store.import_profile("Data|Importo").unwrap().is_none());
        store
            .save_import_profile(
                "Data|Importo",
                "Profilo banca",
                r#"{"delimiter":";"}"#,
                "2026-12-02T10:00:00Z",
            )
            .unwrap();
        let (name, json) = store.import_profile("Data|Importo").unwrap().unwrap();
        assert_eq!(name, "Profilo banca");
        assert_eq!(json, r#"{"delimiter":";"}"#);
        store
            .save_import_profile(
                "Data|Importo",
                "Profilo aggiornato",
                r#"{"delimiter":","}"#,
                "2026-12-03T10:00:00Z",
            )
            .unwrap();
        let (name, json) = store.import_profile("Data|Importo").unwrap().unwrap();
        assert_eq!(name, "Profilo aggiornato");
        assert_eq!(json, r#"{"delimiter":","}"#);
    }

    #[test]
    fn inflation_points_pick_the_latest_observation_not_after_the_date() {
        let mut store = test_store();
        store
            .insert_inflation_point(&InflationPoint::new(
                "IT",
                date(2026, 1, 1),
                rust_decimal::Decimal::new(1015, 1),
            ))
            .unwrap();
        store
            .insert_inflation_point(&InflationPoint::new(
                "IT",
                date(2026, 3, 1),
                rust_decimal::Decimal::new(1025, 1),
            ))
            .unwrap();
        assert_eq!(
            store
                .inflation_at(date(2026, 2, 15))
                .unwrap()
                .unwrap()
                .index,
            rust_decimal::Decimal::new(1015, 1)
        );
        assert_eq!(
            store.inflation_at(date(2026, 3, 1)).unwrap().unwrap().index,
            rust_decimal::Decimal::new(1025, 1)
        );
        assert!(store.inflation_at(date(2025, 12, 31)).unwrap().is_none());
        assert_eq!(store.inflation_points().unwrap().len(), 2);
    }

    #[test]
    fn security_exposures_round_trip_and_reject_oversized_weights() {
        let mut store = test_store();
        let mut security = Security::new("ETF test", SecurityKind::Etf, Currency::EUR);
        security.asset_class = Some("Azioni".into());
        security.region = Some("Europa".into());
        security.sector = Some("Tecnologia".into());
        store.insert_security(&security).unwrap();

        let exposures = vec![
            SecurityExposure {
                security_id: security.id,
                dimension: cifra_domain::ExposureDimension::Region,
                label: "Europa".into(),
                weight: rust_decimal::Decimal::new(6, 1),
            },
            SecurityExposure {
                security_id: security.id,
                dimension: cifra_domain::ExposureDimension::Region,
                label: "Asia".into(),
                weight: rust_decimal::Decimal::new(4, 1),
            },
        ];
        store
            .replace_security_exposures(security.id, &exposures)
            .unwrap();
        let loaded = store.security(security.id).unwrap().unwrap();
        assert_eq!(loaded.asset_class.as_deref(), Some("Azioni"));
        assert_eq!(loaded.region.as_deref(), Some("Europa"));
        assert_eq!(loaded.sector.as_deref(), Some("Tecnologia"));
        assert_eq!(store.security_exposures().unwrap().len(), 2);

        let oversized = vec![
            SecurityExposure {
                security_id: security.id,
                dimension: cifra_domain::ExposureDimension::Region,
                label: "Europa".into(),
                weight: rust_decimal::Decimal::new(7, 1),
            },
            SecurityExposure {
                security_id: security.id,
                dimension: cifra_domain::ExposureDimension::Region,
                label: "Asia".into(),
                weight: rust_decimal::Decimal::new(5, 1),
            },
        ];
        assert!(matches!(
            store.replace_security_exposures(security.id, &oversized),
            Err(StoreError::Conflict(_))
        ));
        assert_eq!(
            store.security_exposures().unwrap().len(),
            2,
            "la sostituzione rifiutata non deve cancellare le quote esistenti"
        );
        assert!(matches!(
            store.insert_security_exposure(&SecurityExposure {
                security_id: security.id,
                dimension: cifra_domain::ExposureDimension::Region,
                label: "Nord America".into(),
                weight: rust_decimal::Decimal::new(1, 1),
            }),
            Err(StoreError::Conflict(_))
        ));
    }
}
