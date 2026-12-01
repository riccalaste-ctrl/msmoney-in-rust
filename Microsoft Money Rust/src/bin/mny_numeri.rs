//! mny_numeri — riscrive i numeri delle fatture in cifre semplici e uniche.
//!
//! Uso: mny_numeri <file.mny> [numero di partenza]
//!
//! Serve alla bisezione del modulo fatture: le nostre fatture si chiamano
//! «100/2023», «100/2024»… e il modulo può tenere l'indice per numero. Qui il
//! numero di ogni testata diventa 1, 2, 3… e le righe e i pagamenti che lo
//! citano vengono aggiornati con lo stesso valore.

use anyhow::{Context, Result};
use microsoft_money_rust::mny_write::{testo, MnyWrite, RawRow};
use std::collections::HashMap;

fn campo(
    archivio: &MnyWrite,
    tabella: &str,
    nome: &str,
) -> Result<(u16, usize, Vec<Vec<u8>>)> {
    let schema = archivio
        .tables
        .get(tabella)
        .cloned()
        .context(format!("{tabella}: tabella assente"))?;
    let ordinale = schema
        .cols
        .iter()
        .position(|c| c.name == nome)
        .context(format!("{nome}: campo assente in {tabella}"))?;
    let righe = archivio.row_bytes(tabella)?;
    Ok((schema.cols[ordinale].off_v, ordinale, righe))
}

fn valore(riga: &[u8], slot: u16) -> String {
    RawRow::parse(riga)
        .and_then(|r| r.cella(slot).map(|c| c.to_vec()))
        .map(|c| microsoft_money_rust::mny_write::leggi_testo(&c))
        .unwrap_or_default()
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("uso: mny_numeri <file.mny> [numero di partenza]");
        return Ok(());
    }
    let percorso = &args[0];
    let partenza: i64 = args
        .get(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(1);
    let mut archivio = MnyWrite::open(percorso)?;

    // Testate: numero nuovo per ogni riga, nello stesso ordine.
    let (slot_numero, ord_numero, mut testate) = campo(&archivio, "hUKInvForm", "szFormNumber")?;
    let mut mappa: HashMap<String, String> = HashMap::new();
    for (indice, grezza) in testate.iter_mut().enumerate() {
        let vecchio = valore(grezza, slot_numero);
        let nuovo = format!("{}", partenza + indice as i64);
        mappa.insert(vecchio, nuovo.clone());
        let mut riga = RawRow::parse(grezza).context("testata illeggibile")?;
        for nome in ["szFormNumber", "szInvoiceNumber"] {
            if let Some(schema) = archivio.tables.get("hUKInvForm") {
                if let Some(pos) = schema.cols.iter().position(|c| c.name == nome) {
                    riga.imposta(schema.cols[pos].off_v, Some(&testo(&nuovo)), pos)?;
                }
            }
        }
        *grezza = riga.bytes();
    }
    archivio.write_rows("hUKInvForm", &testate)?;

    // Righe e pagamenti: ogni riferimento al vecchio numero diventa il nuovo.
    for tabella in ["hUKInvOrderLine", "hUKInvPayments"] {
        if !archivio.tables.contains_key(tabella) {
            continue;
        }
        for nome in ["szFormNumber", "szNumber"] {
            let Ok((slot, ordinale, mut righe)) = campo(&archivio, tabella, nome) else {
                continue;
            };
            for grezza in righe.iter_mut() {
                let vecchio = valore(grezza, slot);
                if let Some(nuovo) = mappa.get(&vecchio) {
                    let mut riga = RawRow::parse(grezza).context("riga illeggibile")?;
                    riga.imposta(slot, Some(&testo(nuovo)), ordinale)?;
                    *grezza = riga.bytes();
                }
            }
            archivio.write_rows(tabella, &righe)?;
        }
    }
    let _ = ord_numero;
    archivio.save(percorso)?;
    println!("{percorso}: {} numeri riscritti", mappa.len());
    Ok(())
}
