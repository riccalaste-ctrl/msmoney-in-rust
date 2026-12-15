//! Errori del nucleo mobile. Nessun dettaglio crittografico interno nei messaggi
//! che arrivano all'interfaccia.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MobileError {
    #[error("archivio cifrato: {0}")]
    Crypto(#[from] cifra_crypto::CryptoError),
    #[error("archivio: {0}")]
    Store(#[from] cifra_store::StoreError),
    #[error("i/o: {0}")]
    Io(#[from] std::io::Error),
    #[error("formato non valido: {0}")]
    InvalidFormat(&'static str),
    #[error("dati cifrati corrotti o manomessi")]
    Tampered,
    #[error("entropia di sistema non disponibile")]
    Entropy,
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("evento non valido: {0}")]
    InvalidEvent(&'static str),
    #[error("evento già in coda: {0}")]
    Duplicate(String),
    #[error("dati non validi: {0}")]
    InvalidData(String),
    #[error("{0}")]
    Transfer(String),
}
