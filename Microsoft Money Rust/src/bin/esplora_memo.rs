//! Sonda sulle colonne memo: mostra i byte grezzi delle celle di tipo 12 di un
//! archivio scritto da Money, per ricostruire com'è fatto il puntatore alla
//! catena memo (invece di dedurlo dalla sola TDEF).

use anyhow::Result;
use microsoft_money_rust::mny::{ExactValue, MnyDatabase};
use std::path::PathBuf;

fn main() -> Result<()> {
    let percorso = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("dataset/mny/archivio_completo.mny"));
    let db = MnyDatabase::open_with_password(&percorso, None)?;
    // Censimento delle celle: colonne per tabella, celle fisiche distinte e
    // quali celle sono ancora vuote (nessun nome della cella ha un valore).
    for nome in ["hacct", "hsec", "htrn", "hpay", "hcat", "hlot", "hsp", "hsoq"] {
        let Some(tabella) = db.table(nome) else { continue };
        let mut celle: std::collections::BTreeMap<u16, Vec<String>> = Default::default();
        for colonna in &tabella.cols {
            celle.entry(colonna.off_v).or_default().push(colonna.name.clone());
        }
        let righe = db.read_table_exact(nome).unwrap_or_default();
        let mut vuote = Vec::new();
        for (slot, nomi) in &celle {
            let piena = righe.iter().any(|riga| {
                nomi.iter().any(|n| matches!(riga.get(n), Some(v) if !matches!(v, ExactValue::Null)))
            });
            if !piena {
                vuote.push(format!("{}@{}", nomi[0], slot));
            }
        }
        println!(
            "{nome}: {} colonne, {} celle, {} vuote: {vuote:?}",
            tabella.cols.len(),
            celle.len(),
            vuote.len()
        );
    }
    // Misura vera dal file: per ogni tabella, quante colonne hanno almeno un
    // valore non nullo (la stessa regola che deve usare la copertura).
    let mut totale_vere = 0usize;
    let mut totale_colonne = 0usize;
    for nome in db.list_tables() {
        let Some(tabella) = db.table(&nome) else { continue };
        let righe = db.read_table_exact(&nome).unwrap_or_default();
        let vere = tabella
            .cols
            .iter()
            .filter(|colonna| {
                righe.iter().any(|riga| {
                    matches!(riga.get(&colonna.name), Some(v) if !matches!(v, ExactValue::Null))
                })
            })
            .count();
        totale_vere += vere;
        totale_colonne += tabella.cols.len();
        if vere < tabella.cols.len() {
            println!("{nome}: {} colonne, {vere} con valore", tabella.cols.len());
        }
    }
    println!("TOTALE: {totale_vere} colonne con valore su {totale_colonne}");

    for (tabella, campo) in [
        ("hacct", "ctrnPartialChecks"), ("hacct", "lHacctMonthly"), ("hacct", "Balance Sort"),
        ("hsec", "dtSplit"), ("hsec", "dtCall"),
        ("htrn", "szId"), ("htrn", "hcls1"), ("htrn", "hcls2"), ("htrn", "olst"), ("htrn", "grftf"),
        ("hlot", "dtSell"), ("hlot", "dtClose"),
    ] {
        if let Some(t) = db.table(tabella) {
            if let Some(c) = t.cols.iter().find(|c| c.name.eq_ignore_ascii_case(campo)) {
                println!("{tabella}.{campo}: tipo {} slot {}", c.col_type, c.off_v);
            }
        }
    }
    for nome in db.list_tables() {
        let Some(tabella) = db.table(&nome) else { continue };
        let memo: Vec<String> = tabella
            .cols
            .iter()
            .filter(|c| c.col_type == 12)
            .map(|c| format!("{}@{}", c.name, c.off_v))
            .collect();
        if memo.is_empty() {
            continue;
        }
        let righe = db.read_table_exact(&nome)?;
        for (i, riga) in righe.iter().enumerate() {
            for (colonna, valore) in riga {
                let Some(col) = tabella.cols.iter().find(|c| &c.name == colonna) else {
                    continue;
                };
                if col.col_type != 12 {
                    continue;
                }
                let esadecimale = match valore {
                    ExactValue::Null => continue,
                    ExactValue::Bytes(b) => b
                        .iter()
                        .map(|v| format!("{v:02x}"))
                        .collect::<Vec<_>>()
                        .join(" "),
                    ExactValue::Text(t) => {
                        let mut byte = Vec::new();
                        for unit in t.encode_utf16() {
                            byte.extend_from_slice(&unit.to_le_bytes());
                        }
                        format!(
                            "{} byte | {:?}",
                            byte.len(),
                            byte.iter().map(|v| format!("{v:02x}")).collect::<Vec<_>>().join(" ")
                        )
                    }
                    altro => format!("{altro:?}"),
                };
                println!("{nome} riga {i} {} = {esadecimale}", col.name);
            }
        }
        println!("{nome}: colonne memo {memo:?}");
    }
    Ok(())
}
