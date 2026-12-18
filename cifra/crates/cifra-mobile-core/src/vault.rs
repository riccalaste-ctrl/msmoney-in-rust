//! Vault mobile: stesso formato `.cifra` e stesso portachiavi Argon2id del
//! desktop, più la chiave privata di cattura conservata **dentro** l'archivio
//! cifrato (metadato `capture_key_v2`).
//!
//! Il portachiavi è un file affiancato `<archivio>.keys`, come nella preview
//! desktop: contiene solo la DEK avvolta, mai la password.
//!
//! # Aggiornamento del portachiavi (versione 1 → 2)
//!
//! La versione 1 teneva il magic, la versione, il sale e i parametri KDF fuori
//! dall'AAD: modificarli sul disco non faceva fallire l'apertura. La versione 2
//! li mette nell'AAD (vedi `cifra_crypto::Keyring`).
//!
//! * **Quando avviene:** alla prima apertura con la password di un portachiavi
//!   ancora in versione 1. Non serve un comando separato e non serve una
//!   migrazione dell'archivio: la DEK non cambia, il file `.cifra` non viene
//!   ri-scritto.
//! * **Cosa viene riscritto:** solo `<archivio>.keys`, con la busta della
//!   password ri-sigillata sull'intestazione nuova.
//! * **Chiave di recupero:** la busta resta nella versione 1 finché l'utente non
//!   ruota la chiave o non recupera l'archivio: la chiave sta su carta e non è
//!   in memoria, quindi non si può ri-sigillare all'apertura. Le due buste
//!   possono quindi avere versioni diverse nello stesso file.
//! * **Se l'aggiornamento fallisce:** si scrive un file temporaneo e si rinomina
//!   (atomico). Un errore di scrittura lascia il portachiavi vecchio valido e
//!   l'apertura restituisce errore; nessun dato dell'archivio viene toccato.
//!   Un'interruzione dopo la rinomina lascia il portachiavi nuovo completo.

use crate::capture::{CapturePublic, CaptureSecret};
use crate::error::MobileError;
use crate::queue;
use crate::META_CAPTURE_KEY;
use cifra_api::Api;
use cifra_crypto::{Argon2Params, Keyring};
use cifra_money::Currency;
use cifra_store::Store;
use std::fs;
use std::path::{Path, PathBuf};

/// Dimensione massima del portachiavi accanto all'archivio. Un portachiavi
/// vero sta in pochi kilobyte: oltre il limite il file è manomesso o non è un
/// portachiavi, e non va letto in memoria.
const MAX_KEYRING_BYTES: u64 = 64 * 1024;

/// Vault aperto: archivio cifrato più chiave di cattura in memoria.
pub struct MobileVault {
    /// Stessi motori del desktop: il registro investimenti passa da `Api`,
    /// non da una seconda copia di logica.
    api: Api,
    capture: CaptureSecret,
    path: PathBuf,
}

impl MobileVault {
    /// Crea un archivio nuovo e restituisce la chiave di recupero da mostrare
    /// all'utente (va salvata subito: senza di essa un cambio di firma o un
    /// errore rendono l'archivio irrecuperabile).
    pub fn create(
        path: impl AsRef<Path>,
        password: &str,
    ) -> Result<(Self, String), MobileError> {
        let path = path.as_ref().to_path_buf();
        if path.exists() || keyring_path(&path).exists() {
            return Err(MobileError::InvalidFormat("archivio già esistente"));
        }
        let (keyring, dek, recovery) = Keyring::create(
            password,
            &chrono::Utc::now().to_rfc3339(),
            Argon2Params::default(),
        )?;
        if password.chars().count() < 8 {
            return Err(MobileError::InvalidFormat("password troppo corta"));
        }
        let keyring_json = keyring.to_json()?;
        fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
        write_keyring(&path, keyring_json.as_bytes())?;

        let mut store = Store::create(&path, dek)?;
        let capture = CaptureSecret::generate()?;
        store.meta_set(META_CAPTURE_KEY, &capture.encode())?;
        store.save()?;
        Ok((
            Self {
                api: Api::new(store, Currency::EUR),
                capture,
                path,
            },
            recovery.to_human_string(),
        ))
    }

    /// Apre l'archivio con la password. Se arriva dal desktop e manca la
    /// chiave di cattura, la genera e la salva subito.
    pub fn open(path: impl AsRef<Path>, password: &str) -> Result<Self, MobileError> {
        let path = path.as_ref().to_path_buf();
        let size = fs::metadata(keyring_path(&path))
            .map_err(|_| {
                MobileError::InvalidFormat("portachiavi non trovato accanto all'archivio")
            })?
            .len();
        if size > MAX_KEYRING_BYTES {
            return Err(MobileError::InvalidFormat("portachiavi troppo grande"));
        }
        let raw = fs::read(keyring_path(&path)).map_err(|_| {
            MobileError::InvalidFormat("portachiavi non trovato accanto all'archivio")
        })?;
        let text = String::from_utf8(raw)
            .map_err(|_| MobileError::InvalidFormat("portachiavi illeggibile"))?;
        let keyring = Keyring::from_json(&text)?;
        let (dek, upgraded) = keyring.unlock_password_upgrading(password)?;
        if let Some(upgraded) = upgraded {
            // Aggiornamento in place, prima di restituire l'archivio: se la
            // scrittura fallisce l'apertura si ferma e il file vecchio resta.
            let json = upgraded.to_json()?;
            write_keyring(&path, json.as_bytes())?;
        }
        let mut store = Store::open(&path, dek)?;
        let capture = match store.meta_get(META_CAPTURE_KEY)? {
            Some(encoded) => CaptureSecret::decode(&encoded)?,
            None => {
                let capture = CaptureSecret::generate()?;
                store.meta_set(META_CAPTURE_KEY, &capture.encode())?;
                store.save()?;
                capture
            }
        };
        Ok(Self {
            api: Api::new(store, Currency::EUR),
            capture,
            path,
        })
    }

    /// Chiave pubblica da consegnare a widget ed estensioni.
    pub fn capture_public(&self) -> CapturePublic {
        self.capture.public()
    }

    /// Scrive `capture.pub` nella cartella condivisa e restituisce il percorso.
    pub fn write_capture_public(&self, base: &Path) -> Result<PathBuf, MobileError> {
        queue::write_public(base, &self.capture_public())
    }

    /// Legge la coda cifrata con la chiave privata del vault.
    pub fn pending(
        &self,
        base: &Path,
    ) -> Result<(Vec<queue::QueuedEvent>, Vec<queue::QueueIssue>), MobileError> {
        queue::pending(base, &self.capture)
    }

    /// Conferma un evento dopo che è stato applicato all'archivio.
    pub fn ack(&self, event: &queue::QueuedEvent) -> Result<(), MobileError> {
        queue::ack(event)
    }

    /// Conferma un evento per identificativo.
    pub fn ack_id(&self, base: &Path, id: &str) -> Result<(), MobileError> {
        queue::ack_id(base, id)
    }

    pub fn store(&self) -> &Store {
        self.api.store()
    }

    pub fn store_mut(&mut self) -> &mut Store {
        self.api.store_mut()
    }

    /// Motori degli investimenti (registro, performance, fiscalità).
    pub fn api(&self) -> &Api {
        &self.api
    }

    pub fn api_mut(&mut self) -> &mut Api {
        &mut self.api
    }

    pub fn save(&mut self) -> Result<(), MobileError> {
        self.api
            .save()
            .map_err(|error| MobileError::InvalidData(error.to_string()))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn keyring_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".keys");
    PathBuf::from(name)
}

/// Su iOS e Android il portachiavi nasce leggibile solo dall'utente dell'app.
#[cfg(unix)]
fn restrict_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) {}

fn write_keyring(path: &Path, bytes: &[u8]) -> Result<(), MobileError> {
    let target = keyring_path(path);
    let temporary = target.with_extension(format!("keys-tmp-{}", uuid::Uuid::now_v7().simple()));
    fs::write(&temporary, bytes)?;
    restrict_permissions(&temporary);
    if let Err(error) = fs::rename(&temporary, &target) {
        let _ = fs::remove_file(&temporary);
        return Err(MobileError::Io(error));
    }
    Ok(())
}
