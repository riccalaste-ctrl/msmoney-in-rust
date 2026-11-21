//! mny_dump — stampa le righe di una tabella di un archivio `.mny`.
//!
//! Uso: cargo run --bin mny_dump -- file.mny hbgtitm [righe]
//!
//! Serve per guardare quello che il nostro lettore vede davvero: nomi di
//! colonna veri (TDEF multipagina) e valori decodificati.

use microsoft_money_rust::mny::MnyDatabase;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("uso: mny_dump <file.mny> <tabella> [righe]");
        return Ok(());
    }
    let limite: usize = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(5);
    let archivio = MnyDatabase::open(&args[1])?;
    // `cerca:<colonna>`: ogni tabella che ha quella colonna, con quante righe
    // e quanti valori non nulli. Serve a sapere chi punta a un id prima di
    // accorciare una tabella (un riferimento appeso fa fallire il salvataggio
    // di Money con «Internal application error»).
    if let Some(colonna) = args[2].strip_prefix("cerca:") {
        let mut nomi: Vec<String> = archivio.tables.keys().cloned().collect();
        nomi.sort();
        for nome in nomi {
            let tabella = match archivio.table(&nome) {
                Some(t) => t,
                None => continue,
            };
            if !tabella.cols.iter().any(|c| c.name.eq_ignore_ascii_case(colonna)) {
                continue;
            }
            let righe = archivio.read_table(&nome).unwrap_or_default();
            let pieni = righe
                .iter()
                .filter(|r| r.get(colonna).map(|v| format!("{v:?}").contains("Int")).unwrap_or(false))
                .count();
            if pieni > 0 {
                println!("{nome}: {} righe, {pieni} con {colonna}", righe.len());
            }
        }
        return Ok(());
    }
    let tabella = archivio
        .table(&args[2])
        .ok_or_else(|| anyhow::anyhow!("tabella {} assente", args[2]))?
        .clone();
    println!(
        "tabella {}: {} colonne, TDEF a pagina {}",
        tabella.name,
        tabella.cols.len(),
        tabella.tdef_page
    );
    let righe = archivio.read_table(&args[2])?;
    if std::env::args().any(|a| a == "--colonne") {
        for colonna in &tabella.cols {
            println!("  {} {:?} slot {}", colonna.name, colonna.col_type, colonna.off_v);
        }
    }
    println!("righe: {}", righe.len());
    for riga in righe.iter().take(limite) {
        let mut valori: Vec<String> = Vec::new();
        for colonna in &tabella.cols {
            if let Some(valore) = riga.get(&colonna.name) {
                if !format!("{valore:?}").contains("Null") {
                    valori.push(format!("{}={valore:?}", colonna.name));
                }
            }
        }
        println!("  {}", valori.join(" "));
    }
    Ok(())
}
