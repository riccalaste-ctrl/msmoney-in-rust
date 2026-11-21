//! Microsoft Money 2000 — reimplementazione Rust.
//!
//! Libreria indipendente dalla GUI: modello, persistenza SQLite, lettore `.mny`,
//! motori di calcolo e interfaccia desktop. Nessuna dipendenza da Jet, MDAC,
//! MFC, Internet Explorer o altre librerie Microsoft del 1999.

pub mod arith;
pub mod canon;
pub mod csv;
pub mod dataset_esteso;
pub mod engine;
pub mod help;
pub mod install;
pub mod mny;
pub mod mny_crypt;
pub mod mny_write;
pub mod model;
pub mod money;
pub mod ofx;
pub mod paths;
pub mod pdf;
pub mod qif;
pub mod schedule;
pub mod setup;
pub mod storage;
pub mod translated;
pub mod ui;

/// Versione mostrata nella finestra Informazioni.
pub const VERSION: &str = "8.0.0 (Rust Edition)";
