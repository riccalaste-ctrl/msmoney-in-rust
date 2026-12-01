//! mny_importa — importa un `.mny` in un archivio SQLite a parte.
//!
//! Uso: cargo run --bin mny_importa -- file.mny uscita.db
//!
//! Serve a guardare il risultato dell'importazione con gli strumenti SQLite
//! (budget, scadenze, prestiti) senza toccare `dataset/archivio_completo.db`.

use std::path::PathBuf;

use microsoft_money_rust::mny::import_mny;
use microsoft_money_rust::storage::Db;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("uso: mny_importa <file.mny> <uscita.db>");
        return Ok(());
    }
    let uscita = PathBuf::from(&args[2]);
    let _ = std::fs::remove_file(&uscita);
    let mut db = Db::open(&uscita)?;
    db.clear_data()?;
    let rapporto = import_mny(&mut db, &args[1])?;
    println!(
        "importati {} conti, {} operazioni, {} budget, {} fatture, {} categorie",
        rapporto.accounts, rapporto.transactions, rapporto.budgets, rapporto.invoices, rapporto.categories
    );
    Ok(())
}
