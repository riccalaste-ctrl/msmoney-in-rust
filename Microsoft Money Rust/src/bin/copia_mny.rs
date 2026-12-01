//! copia_mny — riscrive un `.mny` con il nostro writer senza cambiare niente.
//!
//! Uso: cargo run --bin copia_mny -- origine.mny copia.mny
//!
//! Serve a separare due guasti che si vedono uguali: se Money rifiuta il file
//! prodotto dal writer anche quando il contenuto è identico all'originale, il
//! problema è nel salvataggio; se lo accetta, il problema sono le righe scritte.

use anyhow::Result;
use microsoft_money_rust::mny_write::MnyWrite;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("uso: copia_mny <origine.mny> <copia.mny>");
        return Ok(());
    }
    let archivio = MnyWrite::open(&args[1])?;
    let pagine = archivio.data.len() / 4096;
    archivio.save(&args[2])?;
    println!("scritte {pagine} pagine in {}", args[2]);
    Ok(())
}
