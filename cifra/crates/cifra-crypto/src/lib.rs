//! Crittografia di Cifra (ADR 0002, `docs/ARCHITECTURE.md` §6).
//!
//! Gerarchia delle chiavi:
//! `password` (o chiave di recupero) → **Argon2id** → KEK → decifra la **DEK**
//! casuale a 256 bit → apre il database. Cambiare password ri-cifra solo la DEK,
//! non l'intero archivio.
//!
//! Cifratura autenticata: XChaCha20-Poly1305 (nonce 24 byte, AEAD).
//! Le chiavi in memoria sono `Zeroize` e il `Debug` non le stampa mai.
//!
//! Nota di trasparenza: il backend di persistenza usa questa DEK per sigillare
//! l'immagine SQLite (vedi ADR 0009, **proposto**). La gerarchia delle chiavi è
//! quella decisa in ADR 0002 e non cambia se il backend passa a SQLCipher.

#![forbid(unsafe_code)]

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305, XNonce,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Lunghezza della chiave dati (DEK) e della chiave derivata (KEK).
pub const KEY_LEN: usize = 32;
/// Lunghezza del nonce XChaCha20-Poly1305.
pub const NONCE_LEN: usize = 24;
/// Lunghezza del sale Argon2id.
pub const SALT_LEN: usize = 16;

/// Errori crittografici. Nessun dettaglio interno (mai distinguere "utente
/// sbagliato" da "dato corrotto" in messaggi che arrivano all'interfaccia).
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CryptoError {
    #[error("parametri Argon2id non validi")]
    InvalidParams,
    #[error("password o chiave di recupero errata")]
    WrongCredentials,
    #[error("dati cifrati corrotti o manomessi")]
    Corrupt,
    #[error("chiave di recupero non valida")]
    InvalidRecoveryKey,
    #[error("entropia di sistema non disponibile")]
    Entropy,
    #[error("file di backup non riconosciuto")]
    NotABackup,
    #[error("versione del contenitore non supportata: {0}")]
    UnsupportedVersion(u8),
    #[error("errore di serializzazione del contenitore")]
    Serialization,
}

/// Parametri Argon2id. Sono **salvati** accanto al dato cifrato: cambiarli non
/// rende illeggibili gli archivi esistenti.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Argon2Params {
    /// Memoria in KiB.
    pub memory_kib: u32,
    /// Passate.
    pub iterations: u32,
    /// Lanes.
    pub parallelism: u32,
}

impl Default for Argon2Params {
    /// Calibrato su HP 250 G7 (i5-8265U, Windows 11): 96 MiB e 3 passate
    /// danno 553,5 ms di mediana su tre prove, vicino al target di ~0,5 s.
    /// 64 MiB/3 passate si fermano a 269,7 ms; 128 MiB/3 a 726,4 ms.
    /// I parametri sono salvati nell'intestazione del portachiavi, quindi
    /// cambiarli non rende illeggibili gli archivi esistenti.
    fn default() -> Self {
        Self {
            memory_kib: 98_304,
            iterations: 3,
            parallelism: 1,
        }
    }
}

impl Argon2Params {
    /// Parametri ridotti per i test (la sicurezza non è in scala ridotta: è un
    /// test di *meccanismo*, non di resistenza al brute force).
    pub fn for_tests() -> Self {
        Self {
            memory_kib: 8192,
            iterations: 1,
            parallelism: 1,
        }
    }

    fn to_argon2(self) -> Result<Params, CryptoError> {
        if self.memory_kib < 8 || self.iterations == 0 || self.parallelism == 0 {
            return Err(CryptoError::InvalidParams);
        }
        Params::new(
            self.memory_kib,
            self.iterations,
            self.parallelism,
            Some(KEY_LEN),
        )
        .map_err(|_| CryptoError::InvalidParams)
    }
}

/// Chiave segreta a 256 bit, azzerata quando esce di scope.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; KEY_LEN]);

impl SecretKey {
    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }

    pub fn generate() -> Result<Self, CryptoError> {
        let mut bytes = [0_u8; KEY_LEN];
        getrandom::getrandom(&mut bytes).map_err(|_| CryptoError::Entropy)?;
        Ok(Self(bytes))
    }

    pub fn expose(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(<redatta>)")
    }
}

fn random_bytes<const N: usize>() -> Result<[u8; N], CryptoError> {
    let mut out = [0_u8; N];
    getrandom::getrandom(&mut out).map_err(|_| CryptoError::Entropy)?;
    Ok(out)
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn from_hex(text: &str) -> Result<Vec<u8>, CryptoError> {
    if !text.len().is_multiple_of(2) {
        return Err(CryptoError::Corrupt);
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    let bytes = text.as_bytes();
    for pair in bytes.chunks_exact(2) {
        let hi = (pair[0] as char).to_digit(16).ok_or(CryptoError::Corrupt)?;
        let lo = (pair[1] as char).to_digit(16).ok_or(CryptoError::Corrupt)?;
        out.push((hi as u8) << 4 | lo as u8);
    }
    Ok(out)
}

fn fixed_hex<const N: usize>(text: &str) -> Result<[u8; N], CryptoError> {
    let bytes = from_hex(text)?;
    bytes.try_into().map_err(|_| CryptoError::Corrupt)
}

/// Deriva la KEK con Argon2id da materiale binario (password UTF-8 o chiave).
/// Formula: `KEK = Argon2id(material, salt, memory, iterations, parallelism, 32 byte)`.
pub fn derive_kek_bytes(
    material: &[u8],
    salt: &[u8],
    params: Argon2Params,
) -> Result<SecretKey, CryptoError> {
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params.to_argon2()?);
    let mut kek = [0_u8; KEY_LEN];
    argon
        .hash_password_into(material, salt, &mut kek)
        .map_err(|_| CryptoError::InvalidParams)?;
    Ok(SecretKey(kek))
}

/// Deriva la KEK con Argon2id da una password testuale.
pub fn derive_kek(
    password: &str,
    salt: &[u8],
    params: Argon2Params,
) -> Result<SecretKey, CryptoError> {
    derive_kek_bytes(password.as_bytes(), salt, params)
}

/// Sigilla un messaggio con AEAD. Formato: `nonce(24) || ciphertext||tag`.
pub fn seal(key: &SecretKey, aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let cipher =
        XChaCha20Poly1305::new_from_slice(key.expose()).map_err(|_| CryptoError::InvalidParams)?;
    let nonce = random_bytes::<NONCE_LEN>()?;
    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| CryptoError::Corrupt)?;
    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Apre un messaggio sigillato da [`seal`].
pub fn open(key: &SecretKey, aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, CryptoError> {
    if sealed.len() < NONCE_LEN + 16 {
        return Err(CryptoError::Corrupt);
    }
    let cipher =
        XChaCha20Poly1305::new_from_slice(key.expose()).map_err(|_| CryptoError::InvalidParams)?;
    let (nonce, ciphertext) = sealed.split_at(NONCE_LEN);
    cipher
        .decrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| CryptoError::WrongCredentials)
}

/// Chiave protetta: sale + parametri + DEK cifrata. Non contiene la password né
/// la DEK in chiaro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrappedKey {
    pub salt_hex: String,
    pub params: Argon2Params,
    pub sealed_hex: String,
}

impl WrappedKey {
    fn finish(
        kek: SecretKey,
        dek: &SecretKey,
        salt: [u8; SALT_LEN],
        params: Argon2Params,
    ) -> Result<Self, CryptoError> {
        Ok(Self {
            salt_hex: to_hex(&salt),
            params,
            sealed_hex: to_hex(&seal(&kek, b"cifra-dek-v1", dek.expose())?),
        })
    }

    /// Avvolge la DEK con una password testuale.
    fn wrap_password(
        password: &str,
        dek: &SecretKey,
        params: Argon2Params,
    ) -> Result<Self, CryptoError> {
        let salt = random_bytes::<SALT_LEN>()?;
        let kek = derive_kek(password, &salt, params)?;
        Self::finish(kek, dek, salt, params)
    }

    /// Avvolge la DEK con materiale binario (chiave di recupero).
    fn wrap_key(
        material: &SecretKey,
        dek: &SecretKey,
        params: Argon2Params,
    ) -> Result<Self, CryptoError> {
        let salt = random_bytes::<SALT_LEN>()?;
        let kek = derive_kek_bytes(material.expose(), &salt, params)?;
        Self::finish(kek, dek, salt, params)
    }

    fn unwrap_with(
        &self,
        derive: impl FnOnce(&[u8], Argon2Params) -> Result<SecretKey, CryptoError>,
    ) -> Result<SecretKey, CryptoError> {
        let salt = fixed_hex::<SALT_LEN>(&self.salt_hex)?;
        let kek = derive(&salt, self.params)?;
        let sealed = from_hex(&self.sealed_hex)?;
        let dek =
            open(&kek, b"cifra-dek-v1", &sealed).map_err(|_| CryptoError::WrongCredentials)?;
        let bytes: [u8; KEY_LEN] = dek.try_into().map_err(|_| CryptoError::Corrupt)?;
        Ok(SecretKey(bytes))
    }

    fn unwrap_password(&self, password: &str) -> Result<SecretKey, CryptoError> {
        self.unwrap_with(|salt, params| derive_kek(password, salt, params))
    }

    fn unwrap_material(&self, material: &SecretKey) -> Result<SecretKey, CryptoError> {
        self.unwrap_with(|salt, params| derive_kek_bytes(material.expose(), salt, params))
    }
}

/// Deriva direttamente una chiave da una password testuale (nome storico usato
/// dai chiamanti applicativi).
pub fn kek_from_password(
    password: &str,
    salt: &[u8],
    params: Argon2Params,
) -> Result<SecretKey, CryptoError> {
    derive_kek(password, salt, params)
}

/// Chiave di recupero stampabile: 32 byte in Base32 Crockford con checksum.
/// Mostrata **una sola volta** alla creazione dell'archivio.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct RecoveryKey([u8; KEY_LEN]);

impl RecoveryKey {
    pub fn generate() -> Result<Self, CryptoError> {
        Ok(Self(random_bytes::<KEY_LEN>()?))
    }

    pub fn expose(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    /// Formato: 7 gruppi di 5 caratteri + checksum, es. `XXXXX-XXXXX-…`.
    pub fn to_human_string(&self) -> String {
        let mut payload = self.0.to_vec();
        let checksum = Sha256::digest(self.0);
        payload.extend_from_slice(&checksum[..2]);
        let encoded = base32_encode(&payload);
        encoded
            .as_bytes()
            .chunks(5)
            .map(|chunk| std::str::from_utf8(chunk).unwrap_or(""))
            .collect::<Vec<_>>()
            .join("-")
    }

    pub fn parse(text: &str) -> Result<Self, CryptoError> {
        let cleaned: String = text
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_uppercase();
        let decoded = base32_decode(&cleaned)?;
        if decoded.len() != KEY_LEN + 2 {
            return Err(CryptoError::InvalidRecoveryKey);
        }
        let (payload, checksum) = decoded.split_at(KEY_LEN);
        let expected = Sha256::digest(payload);
        if checksum != &expected[..2] {
            return Err(CryptoError::InvalidRecoveryKey);
        }
        let mut key = [0_u8; KEY_LEN];
        key.copy_from_slice(payload);
        Ok(Self(key))
    }

    fn as_secret(&self) -> SecretKey {
        SecretKey(self.0)
    }
}

impl fmt::Debug for RecoveryKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RecoveryKey(<redatta>)")
    }
}

const BASE32_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn base32_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in data {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            let index = ((buffer >> (bits - 5)) & 0x1f) as usize;
            out.push(BASE32_ALPHABET[index] as char);
            bits -= 5;
        }
    }
    if bits > 0 {
        let index = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(BASE32_ALPHABET[index] as char);
    }
    out
}

fn base32_decode(text: &str) -> Result<Vec<u8>, CryptoError> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for ch in text.chars() {
        let normalised = match ch {
            'I' | 'L' => '1',
            'O' => '0',
            other => other,
        };
        let index = BASE32_ALPHABET
            .iter()
            .position(|c| *c as char == normalised)
            .ok_or(CryptoError::InvalidRecoveryKey)?;
        buffer = (buffer << 5) | index as u32;
        bits += 5;
        if bits >= 8 {
            out.push(((buffer >> (bits - 8)) & 0xff) as u8);
            bits -= 8;
        }
    }
    Ok(out)
}

/// Portachiavi da salvare in `keys.json` accanto all'archivio cifrato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keyring {
    pub version: u8,
    pub created_at: String,
    pub password: WrappedKey,
    pub recovery: WrappedKey,
}

/// Versione corrente del formato del portachiavi.
pub const KEYRING_VERSION: u8 = 1;

impl Keyring {
    /// Crea un archivio nuovo: DEK casuale, portachiavi e chiave di recupero.
    /// La DEK restituita è l'unica copia in chiaro: il chiamante la usa per aprire
    /// il database e non deve mai scriverla su disco.
    pub fn create(
        password: &str,
        created_at: &str,
        params: Argon2Params,
    ) -> Result<(Self, SecretKey, RecoveryKey), CryptoError> {
        if password.len() < 8 {
            // Regola minima di prodotto: la UI mostra un messaggio con la soglia.
            return Err(CryptoError::InvalidParams);
        }
        let dek = SecretKey::generate()?;
        let recovery = RecoveryKey::generate()?;
        let keyring = Self {
            version: KEYRING_VERSION,
            created_at: created_at.to_string(),
            password: WrappedKey::wrap_password(password, &dek, params)?,
            recovery: WrappedKey::wrap_key(&recovery.as_secret(), &dek, params)?,
        };
        Ok((keyring, dek, recovery))
    }

    /// Sblocca con la password.
    pub fn unlock_password(&self, password: &str) -> Result<SecretKey, CryptoError> {
        self.password.unwrap_password(password)
    }

    /// Sblocca con la chiave di recupero.
    pub fn unlock_recovery(&self, key: &RecoveryKey) -> Result<SecretKey, CryptoError> {
        self.recovery.unwrap_material(&key.as_secret())
    }

    /// Cambia password senza ri-cifrare l'archivio: verifica la vecchia password,
    /// ri-avvolge **solo la DEK**.
    pub fn change_password(&mut self, old: &str, new: &str) -> Result<(), CryptoError> {
        if new.len() < 8 {
            return Err(CryptoError::InvalidParams);
        }
        let dek = self.unlock_password(old)?;
        let params = self.password.params;
        self.password = WrappedKey::wrap_password(new, &dek, params)?;
        Ok(())
    }

    /// Recupera l'archivio con la chiave di recupero, imposta una nuova password
    /// e sostituisce la chiave usata con una nuova. La vecchia chiave smette di
    /// funzionare: il recupero è monouso e non lascia mai il portachiavi con una
    /// chiave già consumata.
    pub fn recover_with_new_password(
        &mut self,
        recovery: &RecoveryKey,
        new_password: &str,
    ) -> Result<(SecretKey, RecoveryKey), CryptoError> {
        if new_password.len() < 8 {
            return Err(CryptoError::InvalidParams);
        }
        let dek = self.unlock_recovery(recovery)?;
        let next_recovery = RecoveryKey::generate()?;
        let password = WrappedKey::wrap_password(new_password, &dek, self.password.params)?;
        let recovery_wrapped =
            WrappedKey::wrap_key(&next_recovery.as_secret(), &dek, self.recovery.params)?;
        self.password = password;
        self.recovery = recovery_wrapped;
        Ok((dek, next_recovery))
    }

    /// Rigenera la chiave di recupero (la vecchia smette di funzionare).
    pub fn rotate_recovery(&mut self, password: &str) -> Result<RecoveryKey, CryptoError> {
        let dek = self.unlock_password(password)?;
        let recovery = RecoveryKey::generate()?;
        let params = self.recovery.params;
        self.recovery = WrappedKey::wrap_key(&recovery.as_secret(), &dek, params)?;
        Ok(recovery)
    }

    pub fn to_json(&self) -> Result<String, CryptoError> {
        serde_json::to_string_pretty(self).map_err(|_| CryptoError::Serialization)
    }

    pub fn from_json(text: &str) -> Result<Self, CryptoError> {
        let keyring: Self = serde_json::from_str(text).map_err(|_| CryptoError::Serialization)?;
        if keyring.version != KEYRING_VERSION {
            return Err(CryptoError::UnsupportedVersion(keyring.version));
        }
        Ok(keyring)
    }
}

const BACKUP_MAGIC: &[u8; 8] = b"CIFRABAK";
const BACKUP_VERSION: u8 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupHeader {
    created_at: String,
    app_version: String,
    params: Argon2Params,
    salt_hex: String,
}

/// Contenitore `.cifrabak`: intestazione in chiaro (data, versione, parametri) e
/// corpo cifrato con la password o la chiave di recupero.
/// Formato: `CIFRABAK | versione(1) | lunghezza intestazione(4 LE) | JSON | cifrato`.
pub fn seal_backup(
    database: &[u8],
    password: &str,
    app_version: &str,
    created_at: &str,
    params: Argon2Params,
) -> Result<Vec<u8>, CryptoError> {
    let salt = random_bytes::<SALT_LEN>()?;
    let header = BackupHeader {
        created_at: created_at.to_string(),
        app_version: app_version.to_string(),
        params,
        salt_hex: to_hex(&salt),
    };
    let header_json = serde_json::to_vec(&header).map_err(|_| CryptoError::Serialization)?;

    let mut aad = Vec::new();
    aad.extend_from_slice(BACKUP_MAGIC);
    aad.push(BACKUP_VERSION);
    aad.extend_from_slice(&header_json);

    let kek = kek_from_password(password, &salt, params)?;
    let body = seal(&kek, &aad, database)?;

    let mut out = Vec::with_capacity(aad.len() + 4 + body.len());
    out.extend_from_slice(BACKUP_MAGIC);
    out.push(BACKUP_VERSION);
    out.extend_from_slice(&(header_json.len() as u32).to_le_bytes());
    out.extend_from_slice(&header_json);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Apre un `.cifrabak` e restituisce l'immagine del database.
pub fn open_backup(sealed: &[u8], password: &str) -> Result<Vec<u8>, CryptoError> {
    if sealed.len() < BACKUP_MAGIC.len() + 5 || &sealed[..8] != BACKUP_MAGIC {
        return Err(CryptoError::NotABackup);
    }
    let version = sealed[8];
    if version != BACKUP_VERSION {
        return Err(CryptoError::UnsupportedVersion(version));
    }
    let length = u32::from_le_bytes([sealed[9], sealed[10], sealed[11], sealed[12]]) as usize;
    let header_start: usize = 13;
    let header_end = header_start
        .checked_add(length)
        .ok_or(CryptoError::Corrupt)?;
    if sealed.len() <= header_end {
        return Err(CryptoError::Corrupt);
    }
    let header_json = &sealed[header_start..header_end];
    let header: BackupHeader =
        serde_json::from_slice(header_json).map_err(|_| CryptoError::Corrupt)?;
    let salt = fixed_hex::<SALT_LEN>(&header.salt_hex)?;

    let mut aad = Vec::new();
    aad.extend_from_slice(BACKUP_MAGIC);
    aad.push(BACKUP_VERSION);
    aad.extend_from_slice(header_json);

    let kek = kek_from_password(password, &salt, header.params)?;
    open(&kek, &aad, &sealed[header_end..]).map_err(|_| CryptoError::WrongCredentials)
}

/// Impronta SHA-256 di un contenuto: usata per verificare che un restore sia
/// identico byte per byte.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0_u8; 32];
    out.copy_from_slice(&digest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "password-di-prova-lunga";

    fn params() -> Argon2Params {
        Argon2Params::for_tests()
    }

    #[test]
    fn default_argon2_params_rispettano_il_budget() {
        let params = Argon2Params::default();
        assert!(params.memory_kib >= 65_536, "memoria sotto i 64 MiB");
        assert!(params.iterations >= 3, "meno di 3 passate");
        assert_eq!(params.parallelism, 1);
    }

    #[test]
    fn same_password_same_kek_and_salt_matters() {
        let salt = [7_u8; SALT_LEN];
        let a = derive_kek(PASSWORD, &salt, params()).unwrap();
        let b = derive_kek(PASSWORD, &salt, params()).unwrap();
        assert_eq!(a.expose(), b.expose());
        let c = derive_kek(PASSWORD, &[8_u8; SALT_LEN], params()).unwrap();
        assert_ne!(a.expose(), c.expose());
    }

    #[test]
    fn keyring_unlocks_and_rejects_wrong_password() {
        let (keyring, dek, _) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        let unlocked = keyring.unlock_password(PASSWORD).unwrap();
        assert_eq!(unlocked.expose(), dek.expose());
        assert_eq!(
            keyring.unlock_password("password-sbagliata").unwrap_err(),
            CryptoError::WrongCredentials
        );
        // Il file del portachiavi non contiene la password né la DEK.
        let json = keyring.to_json().unwrap();
        assert!(!json.contains(PASSWORD));
        assert!(!json.contains(&to_hex(dek.expose())));
    }

    #[test]
    fn recovery_key_roundtrip_and_checksum() {
        let (keyring, dek, recovery) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        let text = recovery.to_human_string();
        let parsed = RecoveryKey::parse(&text).unwrap();
        // La chiave di recupero è distinta dalla DEK: la sblocca.
        assert_ne!(parsed.expose(), dek.expose());
        assert_eq!(
            keyring.unlock_recovery(&parsed).unwrap().expose(),
            dek.expose()
        );
        // Una sostituzione di un carattere invalida il checksum.
        let mut broken: Vec<char> = text.chars().collect();
        let position = broken.iter().position(|c| *c != '-').unwrap();
        broken[position] = if broken[position] == 'A' { 'B' } else { 'A' };
        let broken: String = broken.into_iter().collect();
        assert!(RecoveryKey::parse(&broken).is_err());
    }

    #[test]
    fn password_change_rewraps_only_the_dek() {
        let (mut keyring, dek, _) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        let before = keyring.password.sealed_hex.clone();
        keyring
            .change_password(PASSWORD, "nuova-password-2026")
            .unwrap();
        assert_ne!(keyring.password.sealed_hex, before);
        assert!(keyring.unlock_password(PASSWORD).is_err());
        assert_eq!(
            keyring
                .unlock_password("nuova-password-2026")
                .unwrap()
                .expose(),
            dek.expose()
        );
    }

    #[test]
    fn recovery_is_single_use_and_replaces_password_and_key() {
        let (mut keyring, dek, recovery) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        let old_key = RecoveryKey::parse(&recovery.to_human_string()).unwrap();
        assert!(keyring
            .recover_with_new_password(&old_key, "breve")
            .is_err());
        // La chiave vecchia resta valida finché il recupero non va a buon fine.
        assert!(keyring.unlock_recovery(&old_key).is_ok());

        let (next_key_dek, next_recovery) = keyring
            .recover_with_new_password(&old_key, "nuova-password-recupero")
            .unwrap();
        assert_eq!(next_key_dek.expose(), dek.expose());
        assert!(keyring.unlock_recovery(&old_key).is_err());
        assert_eq!(
            keyring.unlock_recovery(&next_recovery).unwrap().expose(),
            dek.expose()
        );
        assert_eq!(
            keyring
                .unlock_password("nuova-password-recupero")
                .unwrap()
                .expose(),
            dek.expose()
        );
        assert!(keyring.unlock_password(PASSWORD).is_err());
    }

    #[test]
    fn sealed_payload_hides_the_plaintext() {
        let key = SecretKey::generate().unwrap();
        let plaintext = b"Conto corrente 1.234,56 EUR Mario Rossi";
        let sealed = seal(&key, b"aad", plaintext).unwrap();
        assert!(!sealed.windows(4).any(|w| w == b"Conto"));
        assert_eq!(open(&key, b"aad", &sealed).unwrap(), plaintext);
        // AAD diverso = rifiuto.
        assert!(open(&key, b"altro", &sealed).is_err());
        // Un bit alterato = rifiuto.
        let mut tampered = sealed.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(open(&key, b"aad", &tampered).is_err());
    }

    #[test]
    fn backup_roundtrip_and_wrong_password() {
        let payload = b"SQLite format 3\0database-di-prova".to_vec();
        let sealed = seal_backup(
            &payload,
            PASSWORD,
            "0.1.0",
            "2026-12-02T10:00:00Z",
            params(),
        )
        .unwrap();
        assert_eq!(&sealed[..8], BACKUP_MAGIC);
        assert_eq!(open_backup(&sealed, PASSWORD).unwrap(), payload);
        assert_eq!(
            open_backup(&sealed, "password-sbagliata").unwrap_err(),
            CryptoError::WrongCredentials
        );
        assert_eq!(
            open_backup(b"non e un backup", PASSWORD).unwrap_err(),
            CryptoError::NotABackup
        );
        assert_eq!(
            sha256(&payload),
            sha256(&open_backup(&sealed, PASSWORD).unwrap())
        );
    }

    #[test]
    fn base32_roundtrip() {
        let data: Vec<u8> = (0..34_u8).collect();
        let encoded = base32_encode(&data);
        assert_eq!(base32_decode(&encoded).unwrap(), data);
    }
}
