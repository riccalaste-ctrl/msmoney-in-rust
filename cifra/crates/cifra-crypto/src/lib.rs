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
    #[error("parametri Argon2id fuori dai limiti dichiarati: rifiutati prima della derivazione")]
    ParamsOutOfLimits,
    #[error("portachiavi non riconosciuto: magic assente o errato")]
    NotAKeyring,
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

/// Limiti accettati sui parametri Argon2id **letti da un file** (`keys.json`,
/// `.cifrabak`, pacchetto di trasferimento).
///
/// Senza limiti superiori un file manomesso può chiedere gigabyte di memoria o
/// milioni di passate: la derivazione blocca l'app o la fa terminare per memoria
/// esaurita. Questi valori coprono con margine i parametri di prodotto
/// (98 MiB, 3 passate) e i parametri dei test (8 MiB, 1 passata).
pub const ARGON2_MEMORY_MIN_KIB: u32 = 8;
/// 256 MiB. Il prodotto usa 96 MiB: il doppio e mezzo basta per un archivio
/// creato da una build futura più severa, e resta un tetto che un telefono
/// accetta senza terminare per memoria esaurita.
pub const ARGON2_MEMORY_MAX_KIB: u32 = 262_144;
pub const ARGON2_ITERATIONS_MIN: u32 = 1;
/// 32 passate: con il tetto di memoria il caso peggiore resta di pochi secondi,
/// non di minuti.
pub const ARGON2_ITERATIONS_MAX: u32 = 32;
pub const ARGON2_PARALLELISM_MIN: u32 = 1;
pub const ARGON2_PARALLELISM_MAX: u32 = 16;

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

    /// Vero se i parametri stanno nei limiti di sicurezza dichiarati.
    pub fn within_limits(self) -> bool {
        (ARGON2_MEMORY_MIN_KIB..=ARGON2_MEMORY_MAX_KIB).contains(&self.memory_kib)
            && (ARGON2_ITERATIONS_MIN..=ARGON2_ITERATIONS_MAX).contains(&self.iterations)
            && (ARGON2_PARALLELISM_MIN..=ARGON2_PARALLELISM_MAX).contains(&self.parallelism)
    }

    fn to_argon2(self) -> Result<Params, CryptoError> {
        if !self.within_limits() {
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

/// Buffer che contiene dati sensibili: immagine SQLite in chiaro, busta
/// sigillata, materiale di chiave. Azzera i byte quando esce di scope, così la
/// memoria non resta leggibile dopo l'uso.
///
/// Limite dichiarato: l'azzeramento vale per questo buffer. Copie fatte da
/// `Vec::clone`, dai log o dal sistema operativo (swap, crash dump) non sono
/// sotto il nostro controllo.
pub struct SensitiveBytes(Vec<u8>);

impl SensitiveBytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn from_slice(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::ops::Deref for SensitiveBytes {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Drop for SensitiveBytes {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

impl fmt::Debug for SensitiveBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SensitiveBytes({} byte, redatti)", self.0.len())
    }
}

/// Numero di buffer sensibili azzerati da questo processo. Serve ai test e
/// alle verifiche: non contiene dati e non è un segreto.
static WIPED_BUFFERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Quanti buffer sensibili sono stati azzerati finora (dall'avvio del processo).
pub fn wiped_buffers() -> usize {
    WIPED_BUFFERS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Azzera i byte di un buffer e lo svuota. La capacità non si riduce, quindi il
/// blocco di memoria resta dell'allocatore ma non contiene più i dati.
pub fn wipe(bytes: &mut Vec<u8>) {
    for byte in bytes.iter_mut() {
        *byte = 0;
    }
    bytes.zeroize();
    WIPED_BUFFERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Azzera una password o una chiave testuale in un `String` già esistente.
pub fn wipe_string(text: &mut String) {
    let mut bytes = std::mem::take(text).into_bytes();
    wipe(&mut bytes);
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
    /// Versione dell'intestazione che questa busta autentica: 1 = storica
    /// (sale e parametri fuori dall'AAD), 2 = intestazione dentro l'AAD.
    #[serde(default = "legacy_wrapped_header")]
    pub header_version: u8,
    pub salt_hex: String,
    pub params: Argon2Params,
    pub sealed_hex: String,
}

/// Le buste scritte prima della versione 2 non hanno il campo: valgono 1.
fn legacy_wrapped_header() -> u8 {
    KEYRING_VERSION_LEGACY
}

impl WrappedKey {
    fn finish(
        kek: SecretKey,
        dek: &SecretKey,
        salt: [u8; SALT_LEN],
        params: Argon2Params,
        slot: KeySlot,
    ) -> Result<Self, CryptoError> {
        // Magic, versione, sale e parametri KDF stanno nell'AAD: cambiarli sul
        // disco cambia l'AAD e la busta non si apre più.
        let aad = dek_aad(KEYRING_MAGIC, KEYRING_VERSION, slot, &salt, params);
        Ok(Self {
            header_version: KEYRING_VERSION,
            salt_hex: to_hex(&salt),
            params,
            sealed_hex: to_hex(&seal(&kek, &aad, dek.expose())?),
        })
    }

    /// Avvolge la DEK con una password testuale (busta della password).
    fn wrap_password(
        password: &str,
        dek: &SecretKey,
        params: Argon2Params,
    ) -> Result<Self, CryptoError> {
        let salt = random_bytes::<SALT_LEN>()?;
        let kek = derive_kek(password, &salt, params)?;
        Self::finish(kek, dek, salt, params, KeySlot::Password)
    }

    /// Avvolge la DEK con materiale binario (busta della chiave di recupero).
    fn wrap_key(
        material: &SecretKey,
        dek: &SecretKey,
        params: Argon2Params,
    ) -> Result<Self, CryptoError> {
        let salt = random_bytes::<SALT_LEN>()?;
        let kek = derive_kek_bytes(material.expose(), &salt, params)?;
        Self::finish(kek, dek, salt, params, KeySlot::Recovery)
    }

    /// Apre la busta. L'AAD è ricostruito **dai valori letti dal file**: se uno
    /// di essi è stato cambiato sul disco, l'apertura fallisce. I parametri KDF
    /// sono validati prima di chiamare Argon2id, così un file ostile non può
    /// imporre memoria o passate fuori misura.
    fn unwrap_with(
        &self,
        magic: &str,
        version: u8,
        slot: KeySlot,
        derive: impl FnOnce(&[u8], Argon2Params) -> Result<SecretKey, CryptoError>,
    ) -> Result<SecretKey, CryptoError> {
        if self.header_version == 0 || self.header_version > KEYRING_VERSION {
            return Err(CryptoError::UnsupportedVersion(self.header_version));
        }
        if !self.params.within_limits() {
            return Err(CryptoError::ParamsOutOfLimits);
        }
        let salt = fixed_hex::<SALT_LEN>(&self.salt_hex)?;
        let aad = if self.header_version == KEYRING_VERSION {
            dek_aad(magic, version, slot, &salt, self.params)
        } else {
            DEK_AAD_LEGACY.to_vec()
        };
        let kek = derive(&salt, self.params)?;
        // La busta decifrata e il buffer letto dall'esadecimale contengono la
        // DEK in chiaro: escono di scope azzerati.
        let sealed = SensitiveBytes::new(from_hex(&self.sealed_hex)?);
        let dek = SensitiveBytes::new(
            open(&kek, &aad, sealed.as_slice()).map_err(|_| CryptoError::WrongCredentials)?,
        );
        let bytes: [u8; KEY_LEN] = dek
            .as_slice()
            .try_into()
            .map_err(|_| CryptoError::Corrupt)?;
        Ok(SecretKey(bytes))
    }

    fn unwrap_password(
        &self,
        magic: &str,
        version: u8,
        password: &str,
    ) -> Result<SecretKey, CryptoError> {
        self.unwrap_with(magic, version, KeySlot::Password, |salt, params| {
            derive_kek(password, salt, params)
        })
    }

    fn unwrap_material(
        &self,
        magic: &str,
        version: u8,
        material: &SecretKey,
    ) -> Result<SecretKey, CryptoError> {
        self.unwrap_with(magic, version, KeySlot::Recovery, |salt, params| {
            derive_kek_bytes(material.expose(), salt, params)
        })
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

    /// Formato: 34 byte (32 di chiave + 2 di checksum SHA-256) in Base32
    /// Crockford, 55 caratteri in 11 gruppi di 5, es. `XXXXX-XXXXX-…`.
    /// È anche il formato del kit stampabile: si legge a occhio e `parse`
    /// ignora maiuscole, spazi e trattini.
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
    /// Magic del file: assente nei portachiavi della versione 1.
    #[serde(default)]
    pub magic: String,
    pub version: u8,
    pub created_at: String,
    pub password: WrappedKey,
    pub recovery: WrappedKey,
}

/// Magic del portachiavi: entra nell'AAD delle buste della versione 2.
pub const KEYRING_MAGIC: &str = "CIFRAKEY";
/// Versione corrente del portachiavi: intestazione (magic, versione, sale,
/// parametri KDF) autenticata dentro l'AAD delle buste.
pub const KEYRING_VERSION: u8 = 2;
/// Prima versione del portachiavi: sale e parametri in chiaro, fuori dall'AAD.
pub const KEYRING_VERSION_LEGACY: u8 = 1;
/// AAD storico delle buste della versione 1: una costante, nessun dato del file.
pub const DEK_AAD_LEGACY: &[u8] = b"cifra-dek-v1";
/// Dominio delle buste della versione 2.
const DEK_AAD_DOMAIN: &[u8] = b"cifra-dek-v2";

/// Busta a cui appartiene un AAD: impedisce di scambiare la busta della
/// password con quella della chiave di recupero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySlot {
    Password,
    Recovery,
}

impl KeySlot {
    fn code(self) -> u8 {
        match self {
            Self::Password => 1,
            Self::Recovery => 2,
        }
    }
}

/// AAD della versione 2: contiene ogni valore dell'intestazione che sta nel file.
/// Lunghezze esplicite per magic e sale: due valori diversi non possono dare lo
/// stesso AAD concatenandosi in modo diverso.
fn dek_aad(
    magic: &str,
    version: u8,
    slot: KeySlot,
    salt: &[u8],
    params: Argon2Params,
) -> Vec<u8> {
    let mut aad = Vec::with_capacity(48 + magic.len() + salt.len());
    aad.extend_from_slice(DEK_AAD_DOMAIN);
    aad.push(version);
    aad.push(slot.code());
    aad.extend_from_slice(&(magic.len() as u16).to_le_bytes());
    aad.extend_from_slice(magic.as_bytes());
    aad.extend_from_slice(&(salt.len() as u16).to_le_bytes());
    aad.extend_from_slice(salt);
    aad.extend_from_slice(&params.memory_kib.to_le_bytes());
    aad.extend_from_slice(&params.iterations.to_le_bytes());
    aad.extend_from_slice(&params.parallelism.to_le_bytes());
    aad
}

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
            magic: KEYRING_MAGIC.to_string(),
            version: KEYRING_VERSION,
            created_at: created_at.to_string(),
            password: WrappedKey::wrap_password(password, &dek, params)?,
            recovery: WrappedKey::wrap_key(&recovery.as_secret(), &dek, params)?,
        };
        Ok((keyring, dek, recovery))
    }

    /// Sblocca con la password.
    pub fn unlock_password(&self, password: &str) -> Result<SecretKey, CryptoError> {
        self.password
            .unwrap_password(&self.magic, self.version, password)
    }

    /// Sblocca con la chiave di recupero.
    pub fn unlock_recovery(&self, key: &RecoveryKey) -> Result<SecretKey, CryptoError> {
        self.recovery
            .unwrap_material(&self.magic, self.version, &key.as_secret())
    }

    /// Porta magic e versione del file alla versione corrente. Va chiamato prima
    /// di ri-avvolgere una busta, così la nuova busta autentica l'intestazione
    /// nuova e non quella vecchia.
    fn promote_header(&mut self) {
        self.magic = KEYRING_MAGIC.to_string();
        self.version = KEYRING_VERSION;
    }

    /// Vero se il file va aggiornato alla versione corrente.
    ///
    /// La busta della chiave di recupero non si può ri-sigillare all'apertura
    /// (la chiave sta su carta, non in memoria): resta nella versione vecchia
    /// finché l'utente non ruota la chiave o non recupera l'archivio.
    pub fn needs_upgrade(&self) -> bool {
        self.version != KEYRING_VERSION
            || self.magic != KEYRING_MAGIC
            || self.password.header_version != KEYRING_VERSION
    }

    /// Sblocca con la password e, se il file è in una versione precedente,
    /// restituisce anche il portachiavi aggiornato da scrivere al posto di
    /// quello vecchio. La DEK non cambia: l'archivio non viene ri-cifrato.
    pub fn unlock_password_upgrading(
        &self,
        password: &str,
    ) -> Result<(SecretKey, Option<Self>), CryptoError> {
        let dek = self.unlock_password(password)?;
        if !self.needs_upgrade() {
            return Ok((dek, None));
        }
        let mut upgraded = self.clone();
        upgraded.promote_header();
        upgraded.password = WrappedKey::wrap_password(password, &dek, self.password.params)?;
        Ok((dek, Some(upgraded)))
    }

    /// Cambia password senza ri-cifrare l'archivio: verifica la vecchia password,
    /// ri-avvolge **solo la DEK**.
    pub fn change_password(&mut self, old: &str, new: &str) -> Result<(), CryptoError> {
        if new.len() < 8 {
            return Err(CryptoError::InvalidParams);
        }
        let dek = self.unlock_password(old)?;
        let params = self.password.params;
        self.promote_header();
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
        let password_params = self.password.params;
        let recovery_params = self.recovery.params;
        self.promote_header();
        let password = WrappedKey::wrap_password(new_password, &dek, password_params)?;
        let recovery_wrapped = WrappedKey::wrap_key(&next_recovery.as_secret(), &dek, recovery_params)?;
        self.password = password;
        self.recovery = recovery_wrapped;
        Ok((dek, next_recovery))
    }

    /// Rigenera la chiave di recupero (la vecchia smette di funzionare).
    pub fn rotate_recovery(&mut self, password: &str) -> Result<RecoveryKey, CryptoError> {
        let dek = self.unlock_password(password)?;
        let recovery = RecoveryKey::generate()?;
        let params = self.recovery.params;
        self.promote_header();
        self.recovery = WrappedKey::wrap_key(&recovery.as_secret(), &dek, params)?;
        Ok(recovery)
    }

    pub fn to_json(&self) -> Result<String, CryptoError> {
        serde_json::to_string_pretty(self).map_err(|_| CryptoError::Serialization)
    }

    /// Legge un portachiavi. Accetta la versione precedente (1) e quella
    /// corrente (2); rifiuta le altre. I parametri KDF sono controllati qui,
    /// prima che qualcuno possa eseguire Argon2id.
    pub fn from_json(text: &str) -> Result<Self, CryptoError> {
        let mut keyring: Self =
            serde_json::from_str(text).map_err(|_| CryptoError::Serialization)?;
        if keyring.version == 0 || keyring.version > KEYRING_VERSION {
            return Err(CryptoError::UnsupportedVersion(keyring.version));
        }
        if keyring.version == KEYRING_VERSION {
            if keyring.magic != KEYRING_MAGIC {
                return Err(CryptoError::NotAKeyring);
            }
        } else {
            // La versione 1 non aveva il magic: non c'è niente da confrontare.
            keyring.magic = String::new();
        }
        for wrapped in [&keyring.password, &keyring.recovery] {
            if wrapped.header_version == 0 || wrapped.header_version > KEYRING_VERSION {
                return Err(CryptoError::UnsupportedVersion(wrapped.header_version));
            }
            if !wrapped.params.within_limits() {
                return Err(CryptoError::ParamsOutOfLimits);
            }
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
    // L'immagine del database esce già in un buffer che si azzera da sé: il
    // chiamante la consuma e la lascia cadere, senza copie durevoli.
    let image =
        open(&kek, &aad, &sealed[header_end..]).map_err(|_| CryptoError::WrongCredentials)?;
    Ok(image)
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

    /// Un portachiavi o un backup manomesso non deve poter chiedere memoria o
    /// tempo illimitati: i parametri fuori dai limiti dichiarati vengono
    /// rifiutati prima di toccare Argon2id.
    #[test]
    fn parametri_argon2_fuori_limite_sono_rifiutati() {
        let salt = [3_u8; SALT_LEN];
        let fuori_limite = [
            Argon2Params {
                memory_kib: 4_194_304,
                iterations: 3,
                parallelism: 1,
            },
            Argon2Params {
                memory_kib: 98_304,
                iterations: 100_000,
                parallelism: 1,
            },
            Argon2Params {
                memory_kib: 98_304,
                iterations: 3,
                parallelism: 1_024,
            },
            Argon2Params {
                memory_kib: 0,
                iterations: 3,
                parallelism: 1,
            },
            Argon2Params {
                memory_kib: 98_304,
                iterations: 0,
                parallelism: 1,
            },
        ];
        for params in fuori_limite {
            assert!(!params.within_limits(), "parametri accettati: {params:?}");
            assert_eq!(
                derive_kek(PASSWORD, &salt, params).unwrap_err(),
                CryptoError::InvalidParams
            );
        }
        assert!(Argon2Params::default().within_limits());
        assert!(Argon2Params::for_tests().within_limits());
    }

    /// Portachiavi della versione 1: sale e parametri fuori dall'AAD, AAD
    /// costante `cifra-dek-v1`. Serve a provare la compatibilità.
    fn v1_fixture(password: &str) -> (String, [u8; KEY_LEN]) {
        let salt = [5_u8; SALT_LEN];
        let dek = SecretKey::generate().unwrap();
        let kek = derive_kek(password, &salt, params()).unwrap();
        let password_sealed = to_hex(&seal(&kek, DEK_AAD_LEGACY, dek.expose()).unwrap());
        let recovery_sealed =
            to_hex(&seal(&kek, DEK_AAD_LEGACY, &[9_u8; KEY_LEN]).unwrap());
        let p = params();
        let json = serde_json::json!({
            "version": 1,
            "created_at": "2026-12-02T10:00:00Z",
            "password": {
                "salt_hex": to_hex(&salt),
                "params": {"memory_kib": p.memory_kib, "iterations": p.iterations, "parallelism": p.parallelism},
                "sealed_hex": password_sealed,
            },
            "recovery": {
                "salt_hex": to_hex(&salt),
                "params": {"memory_kib": p.memory_kib, "iterations": p.iterations, "parallelism": p.parallelism},
                "sealed_hex": recovery_sealed,
            },
        });
        (json.to_string(), *dek.expose())
    }

    /// Il portachiavi nuovo autentica l'intestazione: magic, versione, sale e
    /// parametri KDF stanno nell'AAD. Un byte cambiato nel file non apre più.
    #[test]
    fn intestazione_manomessa_non_apre_il_portachiavi() {
        let (keyring, dek, _) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        assert!(!keyring.needs_upgrade(), "il file nuovo non va aggiornato");
        assert_eq!(keyring.magic, KEYRING_MAGIC);
        assert_eq!(keyring.version, KEYRING_VERSION);

        let mut magic = keyring.clone();
        magic.magic = "ALTROKEY".to_string();
        assert_eq!(
            magic.unlock_password(PASSWORD).unwrap_err(),
            CryptoError::WrongCredentials,
            "un magic diverso non deve aprire"
        );

        let mut version = keyring.clone();
        version.version = KEYRING_VERSION_LEGACY;
        assert_eq!(
            version.unlock_password(PASSWORD).unwrap_err(),
            CryptoError::WrongCredentials,
            "una versione diversa non deve aprire"
        );

        let mut salt = keyring.clone();
        salt.password.salt_hex = to_hex(&[6_u8; SALT_LEN]);
        assert_eq!(
            salt.unlock_password(PASSWORD).unwrap_err(),
            CryptoError::WrongCredentials,
            "un sale diverso non deve aprire"
        );

        let mut kdf = keyring.clone();
        kdf.password.params.memory_kib += 1;
        assert_eq!(
            kdf.unlock_password(PASSWORD).unwrap_err(),
            CryptoError::WrongCredentials,
            "parametri diversi non devono aprire"
        );

        let mut iteration = keyring.clone();
        iteration.password.params.iterations += 1;
        assert_eq!(
            iteration.unlock_password(PASSWORD).unwrap_err(),
            CryptoError::WrongCredentials,
            "passate diverse non devono aprire"
        );

        // Il file intatto apre: il rifiuto di sopra non è un falso negativo.
        assert_eq!(keyring.unlock_password(PASSWORD).unwrap().expose(), dek.expose());
    }

    /// Un portachiavi con parametri assurdi viene rifiutato alla lettura, prima
    /// di eseguire Argon2id: nessuna attesa lunga, nessuna allocazione enorme.
    #[test]
    fn parametri_assurdi_nel_file_sono_rifiutati_prima_della_kdf() {
        let (json, _) = v1_fixture(PASSWORD);
        let assurdi = json.replace("\"memory_kib\":8192", "\"memory_kib\":4194304");
        assert_ne!(assurdi, json, "fixture senza il campo atteso");
        let started = std::time::Instant::now();
        assert_eq!(
            Keyring::from_json(&assurdi).unwrap_err(),
            CryptoError::ParamsOutOfLimits
        );
        let mils = started.elapsed().as_millis();
        assert!(mils < 500, "rifiuto lento: {mils} ms");

        let passate = json.replace("\"iterations\":1", "\"iterations\":1000000");
        assert_ne!(passate, json);
        assert_eq!(
            Keyring::from_json(&passate).unwrap_err(),
            CryptoError::ParamsOutOfLimits
        );
    }

    /// Il file nuovo e quello vecchio si distinguono dal magic: un file nuovo
    /// senza magic viene rifiutato, uno vecchio senza magic viene letto.
    #[test]
    fn il_magic_distingue_le_due_versioni() {
        let (keyring, _, _) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        let json = keyring.to_json().unwrap();
        let senza_magic = json.replace(&format!("\"magic\": \"{KEYRING_MAGIC}\","), "");
        assert_ne!(senza_magic, json, "il JSON non contiene il magic");
        assert_eq!(
            Keyring::from_json(&senza_magic).unwrap_err(),
            CryptoError::NotAKeyring
        );

        let (legacy, dek) = v1_fixture(PASSWORD);
        let letto = Keyring::from_json(&legacy).unwrap();
        assert_eq!(letto.version, KEYRING_VERSION_LEGACY);
        assert_eq!(letto.unlock_password(PASSWORD).unwrap().expose(), &dek);
    }

    /// Un portachiavi della versione 1 si apre, si aggiorna in place e resta
    /// leggibile: la DEK non cambia, quindi l'archivio non va ri-cifrato.
    #[test]
    fn un_portachiavi_v1_si_apre_e_si_aggiorna_senza_cambiare_la_dek() {
        let (legacy, dek) = v1_fixture(PASSWORD);
        let keyring = Keyring::from_json(&legacy).unwrap();
        assert!(keyring.needs_upgrade(), "il file vecchio va aggiornato");

        let (unlocked, upgraded) = keyring.unlock_password_upgrading(PASSWORD).unwrap();
        assert_eq!(unlocked.expose(), &dek);
        let upgraded = upgraded.expect("aggiornamento atteso");
        assert_eq!(upgraded.version, KEYRING_VERSION);
        assert_eq!(upgraded.magic, KEYRING_MAGIC);
        assert_eq!(upgraded.password.header_version, KEYRING_VERSION);
        assert_eq!(
            upgraded.recovery.header_version, KEYRING_VERSION_LEGACY,
            "la busta di recupero resta vecchia finché non si ruota"
        );
        assert!(!upgraded.needs_upgrade(), "aggiornato due volte di fila");

        // Il file scritto si rilegge e apre la stessa DEK, con la busta nuova.
        let reloaded = Keyring::from_json(&upgraded.to_json().unwrap()).unwrap();
        assert_eq!(reloaded.unlock_password(PASSWORD).unwrap().expose(), &dek);
        let mut vecchia_aad = reloaded.password.clone();
        vecchia_aad.header_version = KEYRING_VERSION_LEGACY;
        assert_eq!(
            vecchia_aad.unwrap_with(KEYRING_MAGIC, KEYRING_VERSION, KeySlot::Password, |salt, params| {
                derive_kek(PASSWORD, salt, params)
            }).unwrap_err(),
            CryptoError::WrongCredentials,
            "la busta aggiornata non deve aprirsi con l'AAD vecchio"
        );
    }

    #[test]
    fn wipe_lascia_zeri_e_cancella_il_contenuto() {
        let mut buffer = vec![9_u8; 64];
        let before = wiped_buffers();
        wipe(&mut buffer);
        assert!(buffer.is_empty(), "il buffer non è stato svuotato");
        assert_eq!(
            wiped_buffers(),
            before + 1,
            "l'azzeramento non è stato contato"
        );
    }

    #[test]
    fn wipe_string_cancella_la_password() {
        let mut text = String::from("password-segreta-2026");
        let before = wiped_buffers();
        wipe_string(&mut text);
        assert!(text.is_empty(), "la stringa non è stata svuotata");
        assert_eq!(wiped_buffers(), before + 1);
    }

    #[test]
    fn sensitive_bytes_si_azzerano_alla_caduta() {
        let before = wiped_buffers();
        {
            let secret = SensitiveBytes::from_slice(&[7_u8; KEY_LEN]);
            assert_eq!(secret.len(), KEY_LEN);
            assert_eq!(secret.as_slice()[0], 7);
        }
        assert!(
            wiped_buffers() > before,
            "il buffer sensibile non è stato azzerato alla caduta"
        );
    }

    #[test]
    fn unlock_azzera_i_buffer_intermedi() {
        let (keyring, dek, _) =
            Keyring::create(PASSWORD, "2026-12-02T10:00:00Z", params()).unwrap();
        let before = wiped_buffers();
        let unlocked = keyring.unlock_password(PASSWORD).unwrap();
        assert_eq!(unlocked.expose(), dek.expose());
        assert!(
            wiped_buffers() >= before + 2,
            "la decifratura non azzera la busta e la DEK: {} azzeramenti",
            wiped_buffers() - before
        );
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

    /// Il kit che si stampa ha una forma fissa: 55 caratteri in 11 gruppi da 5,
    /// alfabeto Crockford (niente I, L, O, U) e ritorno identico alla chiave.
    /// Se cambia, cambia un contratto per l'utente che ricopia a mano.
    #[test]
    fn il_kit_stampabile_ha_undici_gruppi_da_cinque() {
        let key = RecoveryKey::generate().unwrap();
        let text = key.to_human_string();
        let groups: Vec<&str> = text.split('-').collect();
        assert_eq!(groups.len(), 11, "gruppi: {text}");
        assert!(groups.iter().all(|group| group.len() == 5), "gruppo corto in {text}");
        assert!(
            !text.contains(['I', 'L', 'O', 'U']),
            "lettera ambigua nel kit: {text}"
        );
        assert_eq!(RecoveryKey::parse(&text).unwrap().expose(), key.expose());
    }
}
