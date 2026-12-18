//! Operazioni sul portachiavi fuori dal database finanziario.
//!
//! Il portachiavi è un file separato (`keys.json`): cambiare password o
//! ruotare la chiave di recupero ri-avvolge solo la DEK. La scrittura è
//! atomica (file temporaneo + rename) e avviene **dopo** che tutte le nuove
//! buste sono state costruite, così un errore non lascia un portachiavi a metà.

use crate::{ApiError, PasswordChangeRequest, RecoveryKeyDto, RecoveryUnlockRequest};
use cifra_crypto::{CryptoError, Keyring, RecoveryKey};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Il portachiavi non è leggibile dagli altri utenti del dispositivo: su Unix
/// nasce a 0600. Su Windows eredita i permessi della cartella del profilo
/// (`%LOCALAPPDATA%\Cifra`); le ACL esplicite non sono ancora impostate.
#[cfg(unix)]
fn restrict_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) {}

/// Password minima accettata dal prodotto.
pub const PASSWORD_MIN_LENGTH: usize = crate::password::MIN_CHARS;

/// Dimensione massima accettata per `keys.json`. Un portachiavi vero sta in
/// pochi kilobyte (sale, parametri e due buste in esadecimale); un file molto
/// più grande è manomesso o non è un portachiavi. Il limite evita di leggere in
/// memoria un file arbitrario prima ancora di capire che cos'è.
const MAX_KEYRING_BYTES: u64 = 64 * 1024;

/// Servizio sul file `keys.json` accanto all'archivio cifrato.
#[derive(Debug, Clone)]
pub struct SecurityVault {
    path: PathBuf,
}

impl SecurityVault {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn load(&self) -> Result<Keyring, ApiError> {
        let size = std::fs::metadata(&self.path)
            .map_err(|_| ApiError::NotFound("portachiavi dell'archivio non trovato".into()))?
            .len();
        if size > MAX_KEYRING_BYTES {
            return Err(ApiError::Crypto("portachiavi troppo grande".into()));
        }
        let text = std::fs::read_to_string(&self.path)
            .map_err(|_| ApiError::NotFound("portachiavi dell'archivio non trovato".into()))?;
        Keyring::from_json(&text).map_err(|_| ApiError::Crypto("portachiavi illeggibile".into()))
    }

    fn save(&self, keyring: &Keyring) -> Result<(), ApiError> {
        let json = keyring
            .to_json()
            .map_err(|error| ApiError::Crypto(error.to_string()))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|error| ApiError::Crypto(error.to_string()))?;
        restrict_permissions(&tmp);
        std::fs::rename(&tmp, &self.path).map_err(|error| {
            let _ = std::fs::remove_file(&tmp);
            ApiError::Crypto(format!("salvataggio del portachiavi non riuscito: {error}"))
        })
    }

    fn crypto_error(error: CryptoError) -> ApiError {
        match error {
            CryptoError::WrongCredentials => {
                ApiError::Conflict("password attuale non corretta".into())
            }
            CryptoError::InvalidParams => ApiError::Invalid(format!(
                "la nuova password deve avere almeno {PASSWORD_MIN_LENGTH} caratteri"
            )),
            CryptoError::InvalidRecoveryKey => {
                ApiError::Invalid("formato della chiave di recupero non valido".into())
            }
            other => ApiError::Crypto(other.to_string()),
        }
    }

    fn recovery_error(error: CryptoError) -> ApiError {
        match error {
            CryptoError::WrongCredentials => ApiError::Conflict(
                "chiave di recupero errata o già usata; generane una nuova dall'archivio aperto"
                    .into(),
            ),
            CryptoError::InvalidRecoveryKey => {
                ApiError::Invalid("formato della chiave di recupero non valido".into())
            }
            CryptoError::InvalidParams => ApiError::Invalid(format!(
                "la nuova password deve avere almeno {PASSWORD_MIN_LENGTH} caratteri"
            )),
            other => ApiError::Crypto(other.to_string()),
        }
    }

    pub fn verify_password(&self, password: &str) -> Result<bool, ApiError> {
        // Copia azzerata: la password del chiamante resta sua, questa no.
        let password = Zeroizing::new(password.to_string());
        let keyring = self.load()?;
        match keyring.unlock_password(password.as_str()) {
            Ok(_) => Ok(true),
            Err(CryptoError::WrongCredentials) => Ok(false),
            Err(error) => Err(Self::crypto_error(error)),
        }
    }

    pub fn change_password(&self, request: &PasswordChangeRequest) -> Result<(), ApiError> {
        // Copie azzerate alla caduta: nessuna password in chiaro resta in questo
        // modulo dopo il ritorno, anche se una verifica fallisce.
        let current = Zeroizing::new(request.current_password.clone());
        let new = Zeroizing::new(request.new_password.clone());
        // Il controllo autorevole sulla forza vive nel core: la UI mostra la
        // stessa stima, ma non può aggirare questo punto.
        crate::password::check(new.as_str()).map_err(ApiError::Invalid)?;
        if current.as_str() == new.as_str() {
            return Err(ApiError::Invalid(
                "la nuova password deve essere diversa da quella attuale".into(),
            ));
        }
        let mut keyring = self.load()?;
        keyring
            .change_password(current.as_str(), new.as_str())
            .map_err(Self::crypto_error)?;
        self.save(&keyring)
    }

    pub fn rotate_recovery(&self, current_password: &str) -> Result<RecoveryKeyDto, ApiError> {
        let current_password = Zeroizing::new(current_password.to_string());
        let mut keyring = self.load()?;
        let recovery = keyring
            .rotate_recovery(current_password.as_str())
            .map_err(Self::crypto_error)?;
        self.save(&keyring)?;
        Ok(RecoveryKeyDto {
            recovery_key: recovery.to_human_string(),
        })
    }

    /// Consuma la chiave di recupero e imposta una nuova password. La chiave
    /// usata viene sostituita: il secondo tentativo con la stessa fallisce.
    pub fn recover(&self, request: &RecoveryUnlockRequest) -> Result<RecoveryKeyDto, ApiError> {
        // La chiave di recupero è un segreto quanto la password: viaggia in
        // copie azzerate e non resta nel modulo dopo il ritorno.
        let recovery_text = Zeroizing::new(request.recovery_key.clone());
        let new_password = Zeroizing::new(request.new_password.clone());
        let key = RecoveryKey::parse(recovery_text.as_str()).map_err(Self::recovery_error)?;
        crate::password::check(new_password.as_str()).map_err(ApiError::Invalid)?;
        let mut keyring = self.load()?;
        let (_, next) = keyring
            .recover_with_new_password(&key, new_password.as_str())
            .map_err(Self::recovery_error)?;
        self.save(&keyring)?;
        Ok(RecoveryKeyDto {
            recovery_key: next.to_human_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::Argon2Params;

    const OLD: &str = "password-di-prova-2026";
    const NEW: &str = "password-nuova-2026";

    fn vault() -> (SecurityVault, RecoveryKey, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        let (keyring, _, recovery) =
            Keyring::create(OLD, "2026-12-03T10:00:00Z", Argon2Params::for_tests()).unwrap();
        std::fs::write(&path, keyring.to_json().unwrap()).unwrap();
        (SecurityVault::new(path), recovery, dir)
    }

    #[test]
    fn un_portachiavi_enorme_viene_rifiutato_prima_di_leggerlo() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        std::fs::write(&path, vec![b'0'; (MAX_KEYRING_BYTES + 1) as usize]).unwrap();
        let vault = SecurityVault::new(&path);
        assert!(matches!(vault.verify_password(OLD), Err(ApiError::Crypto(_))));
    }

    #[test]
    fn password_change_rejects_wrong_and_weak_before_writing() {
        let (vault, _, _dir) = vault();
        assert!(matches!(
            vault
                .change_password(&PasswordChangeRequest {
                    current_password: "sbagliata".into(),
                    new_password: NEW.into(),
                })
                .unwrap_err(),
            ApiError::Conflict(_)
        ));
        assert!(matches!(
            vault
                .change_password(&PasswordChangeRequest {
                    current_password: OLD.into(),
                    new_password: "breve".into(),
                })
                .unwrap_err(),
            ApiError::Invalid(_)
        ));
        assert!(matches!(
            vault
                .change_password(&PasswordChangeRequest {
                    current_password: OLD.into(),
                    new_password: OLD.into(),
                })
                .unwrap_err(),
            ApiError::Invalid(_)
        ));
        assert!(vault.verify_password(OLD).unwrap());
        assert!(!vault.verify_password(NEW).unwrap());
        vault
            .change_password(&PasswordChangeRequest {
                current_password: OLD.into(),
                new_password: NEW.into(),
            })
            .unwrap();
        assert!(!vault.verify_password(OLD).unwrap());
        assert!(vault.verify_password(NEW).unwrap());
    }

    #[test]
    fn il_percorso_di_sicurezza_azzera_i_buffer_sensibili() {
        let (vault, recovery, _dir) = vault();
        let before = cifra_crypto::wiped_buffers();
        vault
            .change_password(&PasswordChangeRequest {
                current_password: OLD.into(),
                new_password: NEW.into(),
            })
            .unwrap();
        assert!(
            cifra_crypto::wiped_buffers() > before,
            "il cambio password non azzera i buffer intermedi"
        );

        let before = cifra_crypto::wiped_buffers();
        vault
            .recover(&RecoveryUnlockRequest {
                recovery_key: recovery.to_human_string(),
                new_password: "terza-password-2026".into(),
            })
            .unwrap();
        assert!(
            cifra_crypto::wiped_buffers() > before,
            "il recupero non azzera i buffer intermedi"
        );
        assert!(vault.verify_password("terza-password-2026").unwrap());
    }

    #[test]
    fn recovery_key_is_single_use_and_returns_a_fresh_key() {
        let (vault, recovery, _dir) = vault();
        let old_text = recovery.to_human_string();
        let first = vault
            .recover(&RecoveryUnlockRequest {
                recovery_key: old_text.clone(),
                new_password: NEW.into(),
            })
            .unwrap();
        assert!(!first.recovery_key.is_empty());
        assert!(!vault.verify_password(OLD).unwrap());
        assert!(vault.verify_password(NEW).unwrap());

        let second = vault.recover(&RecoveryUnlockRequest {
            recovery_key: old_text,
            new_password: "altra-password-2026".into(),
        });
        assert!(matches!(second.unwrap_err(), ApiError::Conflict(_)));

        // La chiave nuova, mostrata una volta, è quella attiva.
        let third = vault
            .recover(&RecoveryUnlockRequest {
                recovery_key: first.recovery_key,
                new_password: "terza-password-2026".into(),
            })
            .unwrap();
        assert!(!third.recovery_key.is_empty());
    }

    #[test]
    fn malformed_or_weak_recovery_requests_do_not_consume_the_key() {
        let (vault, recovery, _dir) = vault();
        assert!(matches!(
            vault
                .recover(&RecoveryUnlockRequest {
                    recovery_key: "non-una-chiave".into(),
                    new_password: NEW.into(),
                })
                .unwrap_err(),
            ApiError::Invalid(_)
        ));
        assert!(matches!(
            vault
                .recover(&RecoveryUnlockRequest {
                    recovery_key: recovery.to_human_string(),
                    new_password: "corta".into(),
                })
                .unwrap_err(),
            ApiError::Invalid(_)
        ));
        let valid = vault
            .recover(&RecoveryUnlockRequest {
                recovery_key: recovery.to_human_string(),
                new_password: NEW.into(),
            })
            .unwrap();
        assert!(!valid.recovery_key.is_empty());
    }

    #[test]
    fn recovery_generation_requires_current_password() {
        let (vault, _, _dir) = vault();
        assert!(matches!(
            vault.rotate_recovery("sbagliata").unwrap_err(),
            ApiError::Conflict(_)
        ));
        let generated = vault.rotate_recovery(OLD).unwrap();
        assert!(!generated.recovery_key.is_empty());
    }
}
