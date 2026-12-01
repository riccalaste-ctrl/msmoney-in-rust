//! mny_copia — copia le righe di una tabella da un archivio a un altro.
//!
//! Uso:
//!     mny_copia <destinazione.mny> <sorgente.mny> tabella [tabella ...]
//!     mny_copia <destinazione.mny> <sorgente.mny> --aggiungi tabella [...]
//!     mny_copia <destinazione.mny> <sorgente.mny> --aggiungi --id campo=N tabella [...]
//!
//! Senza opzioni le righe della tabella indicata nella destinazione vengono
//! **sostituite** con quelle della sorgente. Con `--aggiungi` si accodano
//! invece, lasciando le righe che c'erano: serve alla bisezione, per capire se
//! a rompere il modulo fatture sono i valori delle nostre righe o i riferimenti
//! che le altre righe dell'archivio hanno verso di loro. `--id campo=N` riscrive
//! il campo indicato (l'identificativo della riga) come N, N+1, ... così le
//! righe accodate non si sovrappongono a quelle già presenti. Nient'altro del
//! file di destinazione cambia; la sorgente non si tocca.

use anyhow::{Context, Result};
use microsoft_money_rust::mny_write::{intero, MnyWrite, RawRow};
use std::path::PathBuf;

fn main() -> Result<()> {
    let argomenti: Vec<String> = std::env::args().skip(1).collect();
    if argomenti.len() < 3 {
        println!("uso: mny_copia <destinazione.mny> <sorgente.mny> [--aggiungi] [--id campo=N] tabella [tabella ...]");
        return Ok(());
    }
    let destinazione: PathBuf = argomenti[0].clone().into();
    let sorgente: PathBuf = argomenti[1].clone().into();
    let aggiungi = argomenti.iter().any(|a| a == "--aggiungi");
    let id: Option<(String, i64)> = argomenti
        .iter()
        .position(|a| a == "--id")
        .and_then(|posizione| argomenti.get(posizione + 1))
        .and_then(|coppia| coppia.split_once('='))
        .map(|(campo, valore)| (campo.to_string(), valore.parse().unwrap_or(0)));
    // Le tabelle sono gli argomenti che non sono opzioni né il valore di
    // un'opzione (`--id campo=N`).
    let mut tabelle: Vec<String> = Vec::new();
    let mut salta_prossimo = false;
    for argomento in argomenti.iter().skip(2) {
        if salta_prossimo {
            salta_prossimo = false;
            continue;
        }
        if argomento == "--id" {
            salta_prossimo = true;
            continue;
        }
        if argomento.starts_with("--") {
            continue;
        }
        tabelle.push(argomento.clone());
    }

    let mut target = MnyWrite::open(&destinazione)?;
    let source = MnyWrite::open(&sorgente)?;
    for tabella in &tabelle {
        if !source.tables.contains_key(tabella) {
            anyhow::bail!("{tabella}: la sorgente non ha la tabella");
        }
        let mut righe = source.row_bytes(tabella)?;
        if let Some((campo, base)) = &id {
            let schema = target
                .tables
                .get(tabella)
                .cloned()
                .context(format!("{tabella}: tabella assente nella destinazione"))?;
            let ordinale = schema
                .cols
                .iter()
                .position(|c| &c.name == campo)
                .context(format!("{campo}: campo assente in {tabella}"))?;
            for (indice, grezza) in righe.iter_mut().enumerate() {
                let mut riga = RawRow::parse(grezza).context("riga illeggibile")?;
                let valore = base + indice as i64;
                riga.imposta(
                    schema.cols[ordinale].off_v,
                    Some(&intero(valore as i32)),
                    ordinale,
                )?;
                *grezza = riga.bytes();
            }
        }
        if aggiungi {
            let pagine = target.append_rows(tabella, &righe)?;
            println!("{tabella}: {} righe accodate in {pagine} pagine", righe.len());
        } else {
            // `write_rows` riempie le pagine che la tabella ha già e si ferma;
            // il resto va in pagine nuove, come fa il generatore.
            let in_pagina = target.write_rows(tabella, &righe)?;
            let pagine = if in_pagina < righe.len() {
                target.append_rows(tabella, &righe[in_pagina..])?
            } else {
                0
            };
            println!(
                "{tabella}: {} righe copiate ({in_pagina} in pagina, il resto in {pagine} nuove)",
                righe.len()
            );
        }
    }
    target.save(&destinazione)?;
    println!("scritto {}", destinazione.display());
    Ok(())
}
