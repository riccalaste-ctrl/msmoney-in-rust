//! Formato canonico X (`money-archive/v0`).
//!
//! Il contratto è in `CONTRATTO_X.md`; l'audit che lo precede in
//! `AUDIT_FORMATO_X.md`. Due adattatori producono lo stesso documento — uno
//! dall'originale `.mny`, uno dalla replica SQLite — e il confronto misura il
//! comportamento, non la persistenza.

pub mod diff;
pub mod from_db;
pub mod from_mny;
pub mod hash;
pub mod model;

#[cfg(test)]
mod tests;

pub use diff::{diff, DiffReport, Status};
pub use model::*;

use anyhow::Result;

/// Serializzazione canonica: pretty, ordine stabile, newline finale.
pub fn to_json(canon: &Canon) -> Result<String> {
    Ok(serde_json::to_string_pretty(canon)? + "\n")
}

pub fn from_json(text: &str) -> Result<Canon> {
    Ok(serde_json::from_str(text)?)
}

pub fn from_mny_file(path: impl AsRef<std::path::Path>) -> Result<Canon> {
    from_mny::from_path(path)
}

pub fn from_db_file(path: impl AsRef<std::path::Path>) -> Result<Canon> {
    from_db::from_path(path)
}
