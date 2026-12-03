//! Dry-run della migrazione legacy, senza scrivere nulla.
//!
//! Uso: `cargo run -p cifra-store --example migrazione_dry_run -- <legacy.db>`
//!
//! Apre il database in sola lettura e stampa il report JSON. Non crea il vault
//! Cifra e non modifica il file legacy.

use std::path::PathBuf;

use cifra_store::dry_run_legacy_migration;
use rusqlite::{Connection, OpenFlags};

fn main() {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            eprintln!("uso: migrazione_dry_run <legacy.db>");
            std::process::exit(2);
        });

    let connection = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .unwrap_or_else(|error| {
        eprintln!("apertura {}: {error}", path.display());
        std::process::exit(1);
    });

    match dry_run_legacy_migration(&connection) {
        Ok(report) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&report).expect("report serializzabile")
            );
            if !report.is_migratable() {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("dry-run fallito: {error}");
            std::process::exit(1);
        }
    }
}
