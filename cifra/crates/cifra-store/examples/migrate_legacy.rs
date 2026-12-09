//! Importa un database SQLite della vecchia Cifra in un nuovo vault Cifra.
//!
//! Uso:
//! `CIFRA_MIGRATION_PASSWORD_FILE=... cargo run -p cifra-store --example migrate_legacy -- <legacy.db> <cartella-vault>`
//!
//! Il file password non viene mai stampato. L'esempio rifiuta di sovrascrivere
//! un vault o un portachiavi esistente e, se la migrazione fallisce, rimuove il
//! vault parziale. La verifica dei saldi avviene dentro `migrate_legacy`.

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use chrono::Utc;
use cifra_crypto::{Argon2Params, Keyring};
use cifra_store::{migrate_legacy, Store};
use rusqlite::{Connection, OpenFlags};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let legacy_path = PathBuf::from(
        args.next()
            .ok_or("uso: migrate_legacy <legacy.db> <cartella-vault>")?,
    );
    let vault_dir = PathBuf::from(
        args.next()
            .ok_or("uso: migrate_legacy <legacy.db> <cartella-vault>")?,
    );
    if args.next().is_some() {
        return Err("argomenti in eccesso".into());
    }

    let password_file = env::var("CIFRA_MIGRATION_PASSWORD_FILE")
        .map_err(|_| "CIFRA_MIGRATION_PASSWORD_FILE non impostata")?;
    let password = fs::read_to_string(&password_file)?.trim().to_string();
    if password.len() < 8 {
        return Err("la password del vault deve avere almeno 8 caratteri".into());
    }

    fs::create_dir_all(&vault_dir)?;
    let vault_path = vault_dir.join("cifra.vault");
    let keyring_path = vault_dir.join("keys.json");
    if vault_path.exists() || keyring_path.exists() {
        return Err(format!("destinazione non vuota: {}", vault_dir.display()).into());
    }
    if !legacy_path.is_file() {
        return Err(format!("database legacy non trovato: {}", legacy_path.display()).into());
    }

    let legacy = Connection::open_with_flags(&legacy_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let (keyring, dek, _recovery) =
        Keyring::create(&password, &Utc::now().to_rfc3339(), Argon2Params::default())?;
    let mut store = Store::create(&vault_path, dek)?;

    let report = match migrate_legacy(&mut store, &legacy) {
        Ok(report) => report,
        Err(error) => {
            drop(store);
            let _ = fs::remove_file(&vault_path);
            return Err(error.into());
        }
    };
    store.save()?;
    fs::write(&keyring_path, keyring.to_json()?)?;

    println!(
        "migrazione completata: {} conti, {} categorie, {} movimenti, {} posting, {} titoli",
        report.accounts, report.categories, report.transactions, report.postings, report.securities
    );
    println!("vault: {}", vault_path.display());
    Ok(())
}
