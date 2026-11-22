//! Giro di andata e ritorno sui byte di riga: `mny_giro FILE TABELLA`.
//!
//! Per ogni riga viva della tabella prende i byte che stanno nella pagina,
//! li interpreta con [`RawRow::parse`] e li ricompone con [`RawRow::bytes`]:
//! se i due byte coincidono, il nostro modo di serializzare una riga è quello
//! di Money, e un eventuale rifiuto va cercato nei valori o in *quali* celle
//! scriviamo. Se non coincidono, la differenza è la forma che Money pretende:
//! lo strumento stampa la prima riga diversa, byte per byte.
//!
//! Non scrive niente: si usa sulle copie in `%TEMP%` e su `assets/sample.mny`.

use anyhow::Result;
use microsoft_money_rust::mny_write::{MnyWrite, RawRow};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("uso: mny_giro FILE TABELLA [ALTRO_FILE]");
        return Ok(());
    }
    let file = MnyWrite::open(&args[1])?;
    let tabella = &args[2];
    if args.len() > 3 && args[3] == "--gruppi" {
        // Colonne che condividono lo stesso slot: la cella è una sola, quindi il
        // tipo della più larga decide i byte e i bit delle colonne `tipo 1`
        // stanno dentro quella cella.
        let tab = file.tables.get(tabella).ok_or_else(|| anyhow::anyhow!("tabella assente"))?;
        let mut per_slot: std::collections::BTreeMap<u16, Vec<(usize, String, u8)>> =
            std::collections::BTreeMap::new();
        for (i, c) in tab.cols.iter().enumerate() {
            per_slot
                .entry(c.off_v)
                .or_default()
                .push((i, c.name.clone(), c.col_type));
        }
        for (slot, colonne) in per_slot {
            if colonne.len() > 1 {
                let elenco: Vec<String> = colonne
                    .iter()
                    .map(|(i, n, t)| format!("{n}#{i}(t{t})"))
                    .collect();
                println!("slot {slot}: {}", elenco.join(", "));
            }
        }
        return Ok(());
    }
    if args.len() > 3 {
        // Confronto per colonna contro le righe che ha scritto Money: la cella di
        // una colonna deve avere la stessa *forma* (lunghezza) nei due archivi,
        // altrimenti Money legge un valore di un altro tipo.
        let altro = MnyWrite::open(&args[3])?;
        let mia = file.tables.get(tabella).ok_or_else(|| anyhow::anyhow!("tabella assente"))?;
        let sue = altro
            .tables
            .get(tabella)
            .ok_or_else(|| anyhow::anyhow!("tabella assente nell'altro file"))?;
        let mie = file.row_bytes(tabella)?;
        let sue_righe = altro.row_bytes(tabella)?;
        let mut diversi = 0usize;
        for colonna in &mia.cols {
            let miei: Vec<usize> = mie
                .iter()
                .filter_map(|g| RawRow::parse(g))
                .filter_map(|r| r.cella(colonna.off_v).map(|c| c.len()))
                .collect();
            let suoi: Vec<usize> = sue_righe
                .iter()
                .filter_map(|g| RawRow::parse(g))
                .filter_map(|r| r.cella(colonna.off_v).map(|c| c.len()))
                .collect();
            if miei.is_empty() && suoi.is_empty() {
                continue;
            }
            let mut a = miei.clone();
            a.sort_unstable();
            a.dedup();
            let mut b = suoi.clone();
            b.sort_unstable();
            b.dedup();
            if a != b {
                diversi += 1;
                println!(
                    "{} slot {} tipo {}: nostro {:?} ({}) · Money {:?} ({})",
                    colonna.name,
                    colonna.off_v,
                    colonna.col_type,
                    a,
                    miei.len(),
                    b,
                    suoi.len()
                );
            }
        }
        println!("{tabella}: {diversi} colonne con forma diversa da {}", args[3]);
        return Ok(());
    }
    let righe = file.row_bytes(tabella)?;
    let mut uguali = 0usize;
    let mut diversi = 0usize;
    let mut primi: Option<(usize, Vec<u8>, Vec<u8>)> = None;
    for (i, grezza) in righe.iter().enumerate() {
        let Some(riga) = RawRow::parse(grezza) else {
            println!("riga {i}: non interpretabile ({} byte)", grezza.len());
            diversi += 1;
            continue;
        };
        let ricomposta = riga.bytes();
        if ricomposta == *grezza {
            uguali += 1;
        } else {
            diversi += 1;
            if primi.is_none() {
                primi = Some((i, grezza.clone(), ricomposta));
            }
        }
    }
    println!("{tabella}: {} righe · uguali {uguali} · diversi {diversi}", righe.len());
    if let Some((i, originale, ricomposta)) = primi {
        println!("prima riga diversa: {i} (originale {} byte, ricomposta {} byte)", originale.len(), ricomposta.len());
        let n = originale.len().max(ricomposta.len());
        let mut mostrati = 0usize;
        let mut at = 0usize;
        while at < n && mostrati < 8 {
            let a = originale.get(at).copied();
            let b = ricomposta.get(at).copied();
            if a != b {
                println!("  byte {at}: originale {a:02x?} ricomposta {b:02x?}");
                mostrati += 1;
            }
            at += 1;
        }
    }
    Ok(())
}
