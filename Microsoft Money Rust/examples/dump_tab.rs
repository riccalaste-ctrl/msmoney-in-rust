use microsoft_money_rust::mny_write::{MnyWrite, RawRow};

fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("file");
    let tabella = match std::env::args().nth(2) {
        Some(t) => t,
        None => {
            let archivio = MnyWrite::open(&path)?;
            let mut schemi: Vec<_> = archivio.tables.values().collect();
            schemi.sort_by_key(|s| s.tdef_page);
            for schema in schemi {
                println!(
                    "{:<20} tdef {:<6} colonne {:<4} pagine {:?}",
                    schema.name,
                    schema.tdef_page,
                    schema.cols.len(),
                    archivio.pages_of(&schema.name).len()
                );
            }
            return Ok(());
        }
    };
    let campi: Vec<String> = std::env::args().skip(3).collect();
    let archivio = MnyWrite::open(&path)?;
    let schema = match archivio.tables.get(&tabella) {
        Some(s) => s.clone(),
        None => {
            println!("{path}: tabella {tabella} assente");
            return Ok(());
        }
    };
    if campi.iter().any(|c| c == "pagine") {
        for (pg, chiavi) in archivio.chiavi_per_pagina(&tabella)? {
            println!("pagina {pg}: {chiavi:?}");
        }
        return Ok(());
    }
    let righe = archivio.row_bytes(&tabella)?;
    println!(
        "{path}: {tabella} tdef {} colonne {} righe {} pagine {:?}",
        schema.tdef_page,
        schema.cols.len(),
        righe.len(),
        archivio.pages_of(&tabella)
    );
    for (i, grezza) in righe.iter().enumerate() {
        let Some(riga) = RawRow::parse(grezza) else {
            println!("  riga {i}: illeggibile ({} byte)", grezza.len());
            continue;
        };
        let mut parti: Vec<String> = vec![format!(
            "chiave {} ({} byte)",
            MnyWrite::chiave_riga(grezza),
            grezza.len()
        )];
        if campi.iter().any(|c| c == "*") {
            // `*`: tutte le celle in esadecimale, per confrontare le righe di due
            // archivi cella per cella.
            let mut celle: Vec<String> = Vec::new();
            for c in &schema.cols {
                let testo = match riga.cella(c.off_v) {
                    Some(v) if v.is_empty() => "--".to_string(),
                    Some(v) => v.iter().map(|b| format!("{b:02x}")).collect::<String>(),
                    None => "--".to_string(),
                };
                celle.push(format!("{}={}", c.name, testo));
            }
            println!("  riga {i}: {}", parti.join(" "));
            println!("     {}", celle.join(" "));
            continue;
        }
        for nome in &campi {
            let cella = schema
                .cols
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(nome))
                .and_then(|c| riga.cella(c.off_v));
            let testo = match cella {
                Some(c) if c.is_empty() => "-".to_string(),
                Some(c) if c.len() >= 4 && c.iter().all(|b| b.is_ascii() || *b == 0) => {
                    String::from_utf8_lossy(c).replace('\0', "")
                }
                Some(c) => {
                    let n = c.len().min(8);
                    c[..n].iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join("")
                }
                None => "assente".to_string(),
            };
            parti.push(format!("{nome}={testo}"));
        }
        println!("  riga {i}: {}", parti.join(" "));
    }
    Ok(())
}

