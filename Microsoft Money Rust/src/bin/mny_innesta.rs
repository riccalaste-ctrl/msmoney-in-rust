//! mny_innesta — mette i dati di un archivio dentro la struttura di un altro.
//!
//! Uso:
//!     mny_innesta BASE DONATORE USCITA [TABELLE-DA-LASCIARE-ALLA-BASE]
//!
//! Money non riesce ad aprire il modulo Fatturazione quando le tabelle
//! `hUKInv*` non sono nate con l'archivio ma aggiunte dopo (misurato: la stessa
//! area legge il database delle fatture su `assets/sample.mny` e risponde
//! «Errore: impossibile accedere al database delle fatture» su un archivio in
//! cui quelle tabelle le ha scritte il builder). La correzione è tenere la
//! struttura — le definizioni di tabella e le pagine di servizio che Money ha
//! scritto lui — e metterci dentro le righe del nostro dataset.
//!
//! Le tabelle elencate come quarto argomento restano quelle della base: sono le
//! tabelle di servizio legate alla struttura del file (per esempio `hclidat`,
//! che con le nostre righe fa rifiutare l'archivio a Money).

use std::path::PathBuf;

use microsoft_money_rust::mny_write::MnyWrite;

/// Tabelle che restano quelle della base anche quando il donatore le ha.
///
/// Misurate una per una sul modulo Fatturazione:
///
/// * `hclidat` — con le nostre righe Money non apre più l'archivio (chiude
///   senza finestra): è il client dei dati in cache, legato al file.
/// * `hview`, `hcrit`, `hitm` — le definizioni degli elenchi: prese insieme al
///   nostro `hitm` fanno rispondere «Errore: impossibile accedere al database
///   delle fatture», perché il nostro archivio ne porta 101 righe contro le 302
///   dell'archivio di Money e le altre viste della base restano appese a quelle
///   che togliamo. Tenendo quelle di Money il modulo funziona.
pub const SERVIZIO: &[&str] = &["hclidat", "hview", "hcrit", "hitm"];

fn main() -> anyhow::Result<()> {
    let mut args: Vec<String> = std::env::args().collect();
    // `--marca`: le righe della base non si riscrivono e non si tolgono, si
    // marcano cancellate e le nostre si accodano. È la forma che MSISAM usa per
    // accorciare una tabella, e l'unica che finora non fa dire a Money che il
    // file è danneggiato.
    let marca = args.iter().any(|a| a == "--marca");
    args.retain(|a| a != "--marca");
    if args.len() < 4 {
        println!("uso: mny_innesta [--marca] BASE DONATORE USCITA [TABELLE-DA-LASCIARE-ALLA-BASE]");
        return Ok(());
    }
    let mut base = MnyWrite::open(&args[1])?;
    let donatore = MnyWrite::open(&args[2])?;
    let uscita = PathBuf::from(&args[3]);
    let escluse: Vec<String> = match args.get(4) {
        Some(elenco) => elenco.split(',').map(|s| s.trim().to_string()).collect(),
        None => SERVIZIO.iter().map(|s| s.to_string()).collect(),
    };
    let mut nomi: Vec<String> = donatore.tables.keys().cloned().collect();
    nomi.sort();
    let mut righe = 0usize;
    let mut tabelle = 0usize;
    for nome in &nomi {
        if escluse.iter().any(|e| e == nome) {
            continue;
        }
        let quante = if marca {
            let righe = donatore.row_bytes(nome)?;
            base.svuota_marcando(nome)?;
            if !righe.is_empty() {
                base.append_rows(nome, &righe)?;
            }
            righe.len()
        } else {
            base.sostituisci_righe_da(&donatore, nome)?
        };
        if quante > 0 {
            righe += quante;
            tabelle += 1;
        }
    }
    base.save(&uscita)?;
    println!(
        "innestate {righe} righe da {tabelle} tabelle su {} -> {}",
        args[1],
        uscita.display()
    );
    Ok(())
}
