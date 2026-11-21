//! verifica_campi — confronto **di valore**, riga per riga, fra ciò che il
//! builder ha scritto e ciò che c'è davvero nel `.mny`.
//!
//! `mny_dataset` registra per ogni riga costruita i valori che le ha dato:
//! `dataset/mny/campi_attesi.json` ha la forma
//! `{tabella: {id_riga: {campo: valore canonico}}}`. Questo comando riapre il
//! file, trova la riga con lo stesso id, legge la cella grezza di ogni campo e
//! la decodifica con [`microsoft_money_rust::mny_write::canonico`]: se il valore
//! riletto non è quello atteso, il campo è uno scarto.
//!
//! La chiave è l'id della riga perché il confronto deve essere esatto: un campo
//! può variare da riga a riga e una tabella può contenere righe che non
//! costruiamo noi, quindi un confronto per tabella o per insieme di valori
//! lascerebbe passare righe sbagliate.
//!
//! Se anche un solo valore differisce, manca o non si decodifica, il comando
//! esce con codice 1 e stampa tabella, id, campo, slot, atteso e riletto.
//!
//! Uso: cargo run --bin verifica_campi [-- file.mny [campi_attesi.json]]

use anyhow::Result;
use microsoft_money_rust::mny::{MnyDatabase, MnyTable};
use microsoft_money_rust::mny_write::{canonico, MnyWrite, RawRow};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// L'id di una riga, con la stessa regola del generatore: la colonna che porta
/// il nome della tabella, altrimenti la prima colonna.
fn chiave_riga(tabella: &MnyTable, riga: &RawRow) -> Option<String> {
    let colonna = tabella
        .cols
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(&tabella.name))
        .or_else(|| tabella.cols.iter().find(|c| c.off_v == 0))?;
    let cella = riga.cella(colonna.off_v)?;
    if cella.is_empty() {
        return None;
    }
    canonico(colonna.col_type, cella)
}

fn main() -> Result<()> {
    let radice = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = std::env::args().collect();
    let percorso = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| radice.join("dataset/mny/dataset_nostro.mny"));
    let manifest = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| radice.join("dataset/mny/campi_attesi.json"));
    let attesi: BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>> =
        serde_json::from_str(&std::fs::read_to_string(&manifest)?)?;
    let db = MnyDatabase::open(&percorso)?;
    let archivio = MnyWrite::open(&percorso)?;

    let mut scarti: Vec<String> = Vec::new();
    let mut campi_verificati = 0usize;
    let mut righe_verificate = 0usize;

    for (tabella, righe_attese) in &attesi {
        let Some(schema) = db.table(tabella) else {
            for campi in righe_attese.values() {
                for campo in campi.keys() {
                    scarti.push(format!("{tabella}.{campo}: tabella assente dal file"));
                }
            }
            continue;
        };
        // Righe grezze del file, raggruppate per id: un id può ripetersi (le
        // righe scadenze e quelle normali di `htrn` hanno contatori diversi),
        // quindi si consumano in ordine.
        let mut per_chiave: BTreeMap<String, Vec<RawRow>> = BTreeMap::new();
        for grezza in archivio.row_bytes(tabella).unwrap_or_default() {
            let Some(riga) = RawRow::parse(&grezza) else { continue };
            let Some(chiave) = chiave_riga(&schema, &riga) else { continue };
            per_chiave.entry(chiave).or_default().push(riga);
        }

        let mut consumati: BTreeMap<String, usize> = BTreeMap::new();
        for (chiave, campi) in righe_attese {
            let indice = consumati.entry(chiave.clone()).or_insert(0);
            let Some(riga) = per_chiave.get(chiave).and_then(|righe| righe.get(*indice)) else {
                for campo in campi.keys() {
                    scarti.push(format!(
                        "{tabella}.{campo}: riga {chiave} assente dal file"
                    ));
                }
                continue;
            };
            *indice += 1;
            righe_verificate += 1;

            for (campo, atteso) in campi {
                let Some(colonna) = schema
                    .cols
                    .iter()
                    .find(|c| c.name.eq_ignore_ascii_case(campo))
                else {
                    scarti.push(format!("{tabella}.{campo}: colonna assente dalla TDEF"));
                    continue;
                };
                let slot = colonna.off_v;
                let letto = riga
                    .cella(slot)
                    .filter(|cella| !cella.is_empty())
                    .and_then(|cella| canonico(colonna.col_type, cella));
                match letto {
                    Some(letto) if &letto == atteso => campi_verificati += 1,
                    altro => scarti.push(format!(
                        "{tabella}.{campo} riga {chiave} slot {slot} atteso {atteso} riletto {}",
                        altro.unwrap_or_else(|| "(vuoto)".to_string())
                    )),
                }
            }
        }
    }

    println!("righe confrontate: {righe_verificate}");
    println!("campi confrontati per valore: {campi_verificati}");
    println!("scarti: {}", scarti.len());
    for riga in &scarti {
        println!("  {riga}");
    }
    if !scarti.is_empty() {
        std::process::exit(1);
    }
    Ok(())
}
