//! mny_dump — stampa le righe di una tabella di un archivio `.mny`.
//!
//! Uso: cargo run --bin mny_dump -- file.mny hbgtitm [righe]
//!      cargo run --bin mny_dump -- file.mny --tabelle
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
    // `--tabelle`: i nomi veri delle tabelle del file, in ordine. Serve ai
    // confronti prima/dopo, che non possono partire da un elenco scritto a mano.
    if args[2] == "--tabelle" {
        let mut nomi: Vec<String> = archivio.tables.keys().cloned().collect();
        nomi.sort();
        for nome in nomi {
            println!("{nome}");
        }
        return Ok(());
    }
    // `--tutte`: tutte le tabelle in un solo JSON, per il confronto
    // prima/dopo senza riaprire l'archivio una volta per tabella.
    if args[2] == "--tutte" {
        let mut nomi: Vec<String> = archivio.tables.keys().cloned().collect();
        nomi.sort();
        let mut tutte = serde_json::Map::new();
        for nome in nomi {
            let tabella = match archivio.table(&nome) {
                Some(t) => t.clone(),
                None => continue,
            };
            let righe = archivio.read_table(&nome)?;
            let righe_json: Vec<serde_json::Value> = righe
                .iter()
                .map(|riga| {
                    let mut valori = serde_json::Map::new();
                    for colonna in &tabella.cols {
                        if let Some(valore) = riga.get(&colonna.name) {
                            valori.insert(
                                colonna.name.clone(),
                                serde_json::Value::String(format!("{valore:?}")),
                            );
                        }
                    }
                    serde_json::Value::Object(valori)
                })
                .collect();
            tutte.insert(nome, serde_json::Value::Array(righe_json));
        }
        println!("{}", serde_json::Value::Object(tutte));
        return Ok(());
    }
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
    let righe = archivio.read_table(&args[2])?;
    // `--json`: tutte le righe con i valori decodificati, per i confronti
    // prima/dopo. Il Debug del valore e' la rappresentazione che il dump
    // stampa gia': qui resta una stringa, cosi' il confronto e' esatto senza
    // perdere i Text che contengono spazi o parentesi.
    if std::env::args().any(|a| a == "--json") {
        let righe_json: Vec<serde_json::Value> = righe
            .iter()
            .map(|riga| {
                let mut valori = serde_json::Map::new();
                for colonna in &tabella.cols {
                    if let Some(valore) = riga.get(&colonna.name) {
                        valori.insert(
                            colonna.name.clone(),
                            serde_json::Value::String(format!("{valore:?}")),
                        );
                    }
                }
                serde_json::Value::Object(valori)
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({"tabella": tabella.name, "righe": righe_json})
        );
        return Ok(());
    }
    println!(
        "tabella {}: {} colonne, TDEF a pagina {}",
        tabella.name,
        tabella.cols.len(),
        tabella.tdef_page
    );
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
