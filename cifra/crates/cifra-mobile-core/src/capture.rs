//! Chiave di cattura ibrida e busta cifrata dei singoli eventi.
//!
//! Schema (composizione, non primitiva nuova):
//!
//! 1. il mittente genera una coppia X25519 effimera e un incapsulamento
//!    ML-KEM-768 verso la chiave pubblica del vault;
//! 2. i due segreti condivisi (32 + 32 byte) sono passati a HKDF-SHA256 con
//!    salt e info di dominio, per ottenere la chiave AEAD;
//! 3. il messaggio è sigillato con XChaCha20-Poly1305 (nonce casuale 24 byte)
//!    e l'intestazione completa è l'AAD.
//!
//! La chiave privata ML-KEM è conservata come seme di 64 byte: è la forma
//! preferita da FIPS 203 e ricostruisce la chiave in modo deterministico.

use crate::error::MobileError;
use crate::{
    ALG_DEM_XCHACHA20_POLY1305, ALG_KEM_HYBRID_X25519_MLKEM768, FORMAT_VERSION,
    PUBLIC_KEY_MAGIC, QUEUE_MAGIC, SECRET_MAGIC,
};
use cifra_crypto::SecretKey;
use hkdf::Hkdf;
use ml_kem::kem::{Decapsulate, Encapsulate, Kem, KeyExport, TryKeyInit};
use ml_kem::{Ciphertext, DecapsulationKey768, EncapsulationKey768, MlKem768};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

/// Salt e info di dominio della derivazione ibrida.
const HKDF_SALT: &[u8] = b"cifra-capture-salt-v2";
const HKDF_INFO: &[u8] = b"cifra-capture-queue-key-v2";

/// Lunghezze fisse del formato.
const X25519_KEY_LEN: usize = 32;
const MLKEM_SEED_LEN: usize = 64;
const MLKEM_EK_LEN: usize = 1184;
const MLKEM_CT_LEN: usize = 1088;
pub(crate) const KEM_CT_LEN: usize = X25519_KEY_LEN + MLKEM_CT_LEN;
/// Intestazione del file di coda, senza la parte KEM.
const QUEUE_HEADER_LEN: usize = 8 + 1 + 1 + 1 + 2;
/// Intestazione della chiave pubblica.
const PUBLIC_HEADER_LEN: usize = 8 + 1 + 1;

/// Chiave pubblica di cattura: la possono avere widget ed estensioni.
#[derive(Clone)]
pub struct CapturePublic {
    mlkem: EncapsulationKey768,
    x25519: PublicKey,
}

/// Chiave privata di cattura: vive solo nel vault.
pub struct CaptureSecret {
    mlkem_seed: [u8; MLKEM_SEED_LEN],
    x25519: StaticSecret,
}

impl Drop for CaptureSecret {
    fn drop(&mut self) {
        self.mlkem_seed.zeroize();
    }
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn from_hex(text: &str) -> Result<Vec<u8>, MobileError> {
    if !text.len().is_multiple_of(2) {
        return Err(MobileError::InvalidFormat("esadecimale troncato"));
    }
    let raw = text.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.chunks_exact(2) {
        let hi = (pair[0] as char)
            .to_digit(16)
            .ok_or(MobileError::InvalidFormat("esadecimale non valido"))?;
        let lo = (pair[1] as char)
            .to_digit(16)
            .ok_or(MobileError::InvalidFormat("esadecimale non valido"))?;
        out.push(((hi as u8) << 4) | lo as u8);
    }
    Ok(out)
}

impl CaptureSecret {
    /// Genera una coppia nuova. La parte X25519 è statica: la chiave pubblica
    /// non cambia quando il vault viene riaperto.
    pub fn generate() -> Result<Self, MobileError> {
        let (mlkem_dk, _) = MlKem768::generate_keypair();
        let seed = mlkem_dk
            .to_seed()
            .ok_or(MobileError::InvalidFormat("seme ML-KEM non esportabile"))?;
        let mut mlkem_seed = [0_u8; MLKEM_SEED_LEN];
        mlkem_seed.copy_from_slice(seed.as_slice());
        let x25519 = StaticSecret::random_from_rng(rand_core::OsRng);
        Ok(Self {
            mlkem_seed,
            x25519,
        })
    }

    /// Chiave pubblica corrispondente.
    pub fn public(&self) -> CapturePublic {
        let dk = DecapsulationKey768::from_seed(seed_array(&self.mlkem_seed));
        let ek = dk_to_ek(&dk);
        CapturePublic {
            mlkem: ek,
            x25519: PublicKey::from(&self.x25519),
        }
    }

    /// Serializzazione per il vault: `CIFRAVK2 | versione | alg | seme | sk`.
    /// Restituisce esadecimale, perché il vault conserva metadati testuali.
    pub fn encode(&self) -> String {
        let mut out = Vec::with_capacity(10 + MLKEM_SEED_LEN + X25519_KEY_LEN);
        out.extend_from_slice(SECRET_MAGIC);
        out.push(FORMAT_VERSION);
        out.push(ALG_KEM_HYBRID_X25519_MLKEM768);
        out.extend_from_slice(&self.mlkem_seed);
        out.extend_from_slice(self.x25519.as_bytes());
        to_hex(&out)
    }

    /// Rilegge la chiave salvata nel vault.
    pub fn decode(text: &str) -> Result<Self, MobileError> {
        let raw = from_hex(text)?;
        if raw.len() != 10 + MLKEM_SEED_LEN + X25519_KEY_LEN {
            return Err(MobileError::InvalidFormat("lunghezza chiave di cattura"));
        }
        if &raw[..8] != SECRET_MAGIC {
            return Err(MobileError::InvalidFormat("magic della chiave di cattura"));
        }
        if raw[8] != FORMAT_VERSION || raw[9] != ALG_KEM_HYBRID_X25519_MLKEM768 {
            return Err(MobileError::InvalidFormat("versione della chiave di cattura"));
        }
        let mut mlkem_seed = [0_u8; MLKEM_SEED_LEN];
        mlkem_seed.copy_from_slice(&raw[10..10 + MLKEM_SEED_LEN]);
        let mut sk = [0_u8; X25519_KEY_LEN];
        sk.copy_from_slice(&raw[10 + MLKEM_SEED_LEN..]);
        let secret = Self {
            mlkem_seed,
            x25519: StaticSecret::from(sk),
        };
        Ok(secret)
    }

    /// Decifra un file di coda.
    pub fn open(&self, bytes: &[u8]) -> Result<Vec<u8>, MobileError> {
        if bytes.len() < QUEUE_HEADER_LEN + KEM_CT_LEN + 24 + 16 {
            return Err(MobileError::InvalidFormat("file di coda troppo corto"));
        }
        if &bytes[..8] != QUEUE_MAGIC {
            return Err(MobileError::InvalidFormat("magic della coda"));
        }
        if bytes[8] != FORMAT_VERSION {
            return Err(MobileError::InvalidFormat("versione della coda"));
        }
        if bytes[9] != ALG_KEM_HYBRID_X25519_MLKEM768
            || bytes[10] != ALG_DEM_XCHACHA20_POLY1305
        {
            return Err(MobileError::InvalidFormat("algoritmo della coda"));
        }
        let kem_len = u16::from_be_bytes([bytes[11], bytes[12]]) as usize;
        if kem_len != KEM_CT_LEN {
            return Err(MobileError::InvalidFormat("lunghezza del KEM"));
        }
        let header = &bytes[..QUEUE_HEADER_LEN + KEM_CT_LEN];
        let kem = &bytes[QUEUE_HEADER_LEN..QUEUE_HEADER_LEN + KEM_CT_LEN];
        let sealed = &bytes[QUEUE_HEADER_LEN + KEM_CT_LEN..];

        let mut eph = [0_u8; X25519_KEY_LEN];
        eph.copy_from_slice(&kem[..X25519_KEY_LEN]);
        let ephemeral = PublicKey::from(eph);
        let x_shared = self.x25519.diffie_hellman(&ephemeral);

        let dk = DecapsulationKey768::from_seed(seed_array(&self.mlkem_seed));
        let ciphertext = Ciphertext::<MlKem768>::try_from(&kem[X25519_KEY_LEN..])
            .map_err(|_| MobileError::InvalidFormat("cifrato ML-KEM"))?;
        let pq_shared = dk.decapsulate(&ciphertext);

        let key = combine(
            x_shared.as_bytes(),
            pq_shared.as_slice(),
            header,
        )?;
        cifra_crypto::open(&key, header, sealed).map_err(|_| MobileError::Tampered)
    }
}

impl CapturePublic {
    /// Serializza la chiave pubblica per le estensioni.
    pub fn encode(&self) -> Vec<u8> {
        let ek = self.mlkem.to_bytes();
        let mut out = Vec::with_capacity(PUBLIC_HEADER_LEN + MLKEM_EK_LEN + X25519_KEY_LEN);
        out.extend_from_slice(PUBLIC_KEY_MAGIC);
        out.push(FORMAT_VERSION);
        out.push(ALG_KEM_HYBRID_X25519_MLKEM768);
        out.extend_from_slice(ek.as_slice());
        out.extend_from_slice(self.x25519.as_bytes());
        out
    }

    /// Rilegge la chiave pubblica scritta nella cartella condivisa.
    pub fn decode(bytes: &[u8]) -> Result<Self, MobileError> {
        if bytes.len() != PUBLIC_HEADER_LEN + MLKEM_EK_LEN + X25519_KEY_LEN {
            return Err(MobileError::InvalidFormat("lunghezza chiave pubblica"));
        }
        if &bytes[..8] != PUBLIC_KEY_MAGIC {
            return Err(MobileError::InvalidFormat("magic chiave pubblica"));
        }
        if bytes[8] != FORMAT_VERSION || bytes[9] != ALG_KEM_HYBRID_X25519_MLKEM768 {
            return Err(MobileError::InvalidFormat("versione chiave pubblica"));
        }
        let ek = EncapsulationKey768::new_from_slice(&bytes[PUBLIC_HEADER_LEN..PUBLIC_HEADER_LEN + MLKEM_EK_LEN])
            .map_err(|_| MobileError::InvalidFormat("chiave ML-KEM"))?;
        let mut pk = [0_u8; X25519_KEY_LEN];
        pk.copy_from_slice(&bytes[PUBLIC_HEADER_LEN + MLKEM_EK_LEN..]);
        Ok(Self {
            mlkem: ek,
            x25519: PublicKey::from(pk),
        })
    }

    /// Cifra un evento in un file di coda completo.
    pub fn seal(&self, plaintext: &[u8]) -> Result<Vec<u8>, MobileError> {
        let ephemeral = StaticSecret::random_from_rng(rand_core::OsRng);
        let ephemeral_pk = PublicKey::from(&ephemeral);
        let x_shared = ephemeral.diffie_hellman(&self.x25519);

        let (ct, pq_shared) = self.mlkem.encapsulate();

        let mut out = Vec::with_capacity(
            QUEUE_HEADER_LEN + KEM_CT_LEN + 24 + plaintext.len() + 16,
        );
        out.extend_from_slice(QUEUE_MAGIC);
        out.push(FORMAT_VERSION);
        out.push(ALG_KEM_HYBRID_X25519_MLKEM768);
        out.push(ALG_DEM_XCHACHA20_POLY1305);
        out.extend_from_slice(&(KEM_CT_LEN as u16).to_be_bytes());
        out.extend_from_slice(ephemeral_pk.as_bytes());
        out.extend_from_slice(ct.as_slice());

        let header = out.clone();
        let key = combine(x_shared.as_bytes(), pq_shared.as_slice(), &header)?;
        let sealed = cifra_crypto::seal(&key, &header, plaintext)?;
        out.extend_from_slice(&sealed);
        Ok(out)
    }
}

/// Deriva la chiave AEAD dai due segreti condivisi e dall'intestazione.
fn combine(x_shared: &[u8; 32], pq_shared: &[u8], header: &[u8]) -> Result<SecretKey, MobileError> {
    let mut ikm = [0_u8; 64];
    ikm[..32].copy_from_slice(x_shared);
    ikm[32..].copy_from_slice(&pq_shared[..32]);
    let hk = Hkdf::<Sha256>::new(Some(HKDF_SALT), &ikm);
    let mut okm = [0_u8; 32];
    let mut info = Vec::with_capacity(HKDF_INFO.len() + header.len());
    info.extend_from_slice(HKDF_INFO);
    info.extend_from_slice(header);
    hk.expand(&info, &mut okm)
        .map_err(|_| MobileError::InvalidFormat("derivazione HKDF"))?;
    ikm.zeroize();
    info.zeroize();
    let key = SecretKey::from_bytes(okm);
    okm.zeroize();
    Ok(key)
}

fn seed_array(bytes: &[u8; MLKEM_SEED_LEN]) -> ml_kem::Seed {
    let mut seed = [0_u8; MLKEM_SEED_LEN];
    seed.copy_from_slice(bytes);
    ml_kem::Seed::from(seed)
}

/// La chiave di incapsulamento si ricava dalla chiave di decapsulamento.
fn dk_to_ek(dk: &DecapsulationKey768) -> EncapsulationKey768 {
    dk.encapsulation_key().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chiave_pubblica_sopravvive_a_serializzazione() {
        let secret = CaptureSecret::generate().unwrap();
        let public = secret.public();
        let encoded = public.encode();
        assert_eq!(encoded.len(), PUBLIC_HEADER_LEN + MLKEM_EK_LEN + X25519_KEY_LEN);
        let decoded = CapturePublic::decode(&encoded).unwrap();
        assert_eq!(decoded.encode(), encoded);
    }

    #[test]
    fn segreto_sopravvive_a_serializzazione_e_riapre_i_suoi_eventi() {
        let secret = CaptureSecret::generate().unwrap();
        let public = secret.public();
        let sealed = public.seal(b"ciao").unwrap();
        let text = secret.encode();
        let reopened = CaptureSecret::decode(&text).unwrap();
        assert_eq!(reopened.open(&sealed).unwrap(), b"ciao");
    }

    #[test]
    fn chiave_diversa_non_apre_il_file() {
        let public = CaptureSecret::generate().unwrap().public();
        let sealed = public.seal(b"segreto").unwrap();
        let other = CaptureSecret::generate().unwrap();
        assert!(matches!(other.open(&sealed), Err(MobileError::Tampered)));
    }

    #[test]
    fn intestazione_manomessa_non_apre_il_file() {
        let secret = CaptureSecret::generate().unwrap();
        let public = secret.public();
        let mut header = public.seal(b"segreto").unwrap();
        header[10] = 99; // algoritmo DEM alterato: rifiutato prima di decifrare
        assert!(secret.open(&header).is_err());

        let mut body = public.seal(b"segreto").unwrap();
        let last = body.len() - 1;
        body[last] ^= 1; // ciphertext alterato: il tag non torna
        assert!(matches!(secret.open(&body), Err(MobileError::Tampered)));
    }

    #[test]
    fn stessi_dati_danno_file_diversi() {
        let public = CaptureSecret::generate().unwrap().public();
        let a = public.seal(b"uguale").unwrap();
        let b = public.seal(b"uguale").unwrap();
        assert_ne!(a, b, "nonce ed effimera devono cambiare a ogni sigillo");
    }
}
