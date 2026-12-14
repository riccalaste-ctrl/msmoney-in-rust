//! Nucleo condiviso delle app Cifra per Android e iOS.
//!
//! Contiene solo ciò che deve stare fuori dal webview e fuori dalle estensioni:
//!
//! - la **cattura** di transazioni per widget, tile, Share Extension e testo:
//!   una chiave pubblica ibrida X25519 + ML-KEM-768 e file di coda cifrati con
//!   XChaCha20-Poly1305 (ADR 0014);
//! - il **vault mobile**: apre il formato `.cifra` del desktop con lo stesso
//!   portachiavi Argon2id e conserva la chiave privata di cattura dentro
//!   l'archivio cifrato, mai in chiaro su disco;
//! - la **coda**: lettura, deduplica per identificativo e conferma di presa in
//!   carico (`ack`) solo dopo che l'evento è stato applicato.
//!
//! Le primitive crittografiche non sono scritte qui: si usano i crate
//! `ml-kem`, `x25519-dalek`, `hkdf` e `chacha20poly1305` (via `cifra-crypto`).
//! Questo crate compone soltanto uno schema ibrido documentato e versionato.
//!
//! # Formato del file di coda (`*.cifraev`)
//!
//! ```text
//! "CIFRAQ2\0" | versione | alg_kem | alg_dem | len(ct_kem) u16 |
//! ct_kem (x25519_pk 32 || mlkem_ct 1088) | nonce 24 | ciphertext+tag
//! ```
//!
//! L'AAD dell'AEAD è l'intestazione completa (magic + versione + algoritmi +
//! lunghezza). Cambiare un solo byte dell'intestazione invalida il file: un
//! downgrade di algoritmo non può passare inosservato.
//!
//! # Formato della chiave pubblica (`capture.pub`)
//!
//! ```text
//! "CIFRAK2\0" | versione | alg_kem | mlkem_ek 1184 | x25519_pk 32
//! ```

#![forbid(unsafe_code)]

pub mod analytics;
pub mod capture;
pub mod planning;
pub mod portfolio;
pub mod error;
pub mod event;
pub mod grammar;
pub mod investments;
pub mod ledger;
pub mod quotes;
pub mod queue;
pub mod scriptable;
pub mod transfer;
pub mod vault;
pub mod widget;

pub use capture::{CapturePublic, CaptureSecret};
pub use error::MobileError;
pub use event::{CaptureEvent, CaptureSource, EventState};
pub use grammar::{parse_text, ParsedCapture};
pub use queue::{QueueIssue, QueuedEvent};
pub use vault::MobileVault;

/// Magic del file di evento in coda.
pub const QUEUE_MAGIC: &[u8; 8] = b"CIFRAQ2\0";
/// Magic del file della chiave pubblica di cattura.
pub const PUBLIC_KEY_MAGIC: &[u8; 8] = b"CIFRAK2\0";
/// Magic del segreto di cattura serializzato (dentro il vault).
pub const SECRET_MAGIC: &[u8; 8] = b"CIFRAVK2";
/// Versione dei formati di cattura: cambiarla rende i file vecchi non leggibili.
pub const FORMAT_VERSION: u8 = 1;
/// Algoritmo KEM: X25519 + ML-KEM-768, chiave combinata con HKDF-SHA256.
pub const ALG_KEM_HYBRID_X25519_MLKEM768: u8 = 1;
/// Algoritmo DEM: XChaCha20-Poly1305.
pub const ALG_DEM_XCHACHA20_POLY1305: u8 = 1;

/// Chiave di cattura pubblica salvata nel vault.
pub(crate) const META_CAPTURE_KEY: &str = "capture_key_v2";
