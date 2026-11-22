//! mny_viste_prova — prova l'apertura di un archivio con le viste di un altro.
//!
//! Uso:
//!     mny_viste_prova ARCHIVIO DONATORE USCITA TABELLA[,TABELLA...]
//!
//! Sostituisce le righe delle tabelle elencate con quelle del donatore e
//! scrive il risultato in un file nuovo: serve a capire quale tabella fa
//! aprire Money sulla Configurazione guidata invece che sulle aree. Non tocca
//! l'archivio di partenza.

use std::path::PathBuf;

use microsoft_money_rust::mny_write::MnyWrite;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        println!("uso: mny_viste_prova ARCHIVIO DONATORE USCITA TABELLA[,TABELLA...]");
        return Ok(());
    }
    let mut archivio = MnyWrite::open(&args[1])?;
    let donatore = MnyWrite::open(&args[2])?;
    let uscita = PathBuf::from(&args[3]);
    for tabella in args[4].split(',') {
        let tabella = tabella.trim();
        if !archivio.tables.contains_key(tabella) {
            println!("  {tabella}: tabella assente nell'archivio");
            continue;
        }
        let righe = donatore.row_bytes(tabella)?;
        // Una tabella che nel nostro archivio non ha ancora pagine di dati non
        // si può sovrascrivere: le righe si accodano, che è il modo con cui il
        // builder le scrive.
        let pagine = if archivio.row_bytes(tabella)?.is_empty() {
            archivio.append_rows(tabella, &righe)?
        } else {
            let in_pagina = archivio.write_rows(tabella, &righe)?;
            if in_pagina < righe.len() {
                archivio.append_rows(tabella, &righe[in_pagina..])?;
            }
            in_pagina
        };
        println!("  {tabella}: {} righe dal donatore in {} pagine", righe.len(), pagine);
    }
    archivio.save(&uscita)?;
    println!("scritto {}", uscita.display());
    Ok(())
}
