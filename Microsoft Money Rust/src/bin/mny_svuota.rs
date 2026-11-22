//! mny_svuota — toglie le righe da tutte le tabelle di un archivio di Money.
//!
//! Uso:
//!     mny_svuota ARCHIVIO USCITA [TABELLA,TABELLA...]
//!
//! Serve a ricavare uno scheletro da un archivio in cui Money ha davvero creato
//! tutte le sue tabelle (comprese quelle delle fatture e il catalogo che le
//! elenca), senza portarsi dietro i dati: le definizioni restano, le righe no.
//! Con l'elenco delle tabelle svuota solo quelle. L'archivio di partenza non si
//! tocca.

use std::path::PathBuf;

use microsoft_money_rust::mny_write::MnyWrite;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("uso: mny_svuota ARCHIVIO USCITA");
        return Ok(());
    }
    let mut archivio = MnyWrite::open(&args[1])?;
    let uscita = PathBuf::from(&args[2]);
    let mut nomi: Vec<String> = match args.get(3) {
        Some(elenco) => elenco.split(',').map(|s| s.trim().to_string()).collect(),
        None => archivio.tables.keys().cloned().collect(),
    };
    nomi.sort();
    let mut righe_tolte = 0usize;
    let mut tabelle = 0usize;
    for nome in &nomi {
        let quante = archivio.row_bytes(nome)?.len();
        if quante == 0 {
            continue;
        }
        archivio.write_rows(nome, &[])?;
        righe_tolte += quante;
        tabelle += 1;
    }
    archivio.save(&uscita)?;
    println!(
        "svuotate {tabelle} tabelle ({righe_tolte} righe) su {} -> {}",
        nomi.len(),
        uscita.display()
    );
    Ok(())
}
