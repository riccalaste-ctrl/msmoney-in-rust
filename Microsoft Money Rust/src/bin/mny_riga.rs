//! mny_riga — stampa una riga con TUTTE le colonne, slot e valore grezzo.
//!
//! Uso: mny_riga <file.mny> <tabella> <indice> [--slot]
//!
//! Serve a confrontare due archivi colonna per colonna: `mny_dump` salta le
//! celle vuote, e proprio le celle vuote/zero sono spesso la differenza che
//! conta (un riferimento che il modulo si aspetta e noi non scriviamo).
//! Con `--slot` stampa solo slot e byte, senza decodifica.

use microsoft_money_rust::mny::MnyDatabase;
use microsoft_money_rust::mny_write::{canonico, MnyWrite};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        println!("uso: mny_riga <file.mny> <tabella> <indice> [--slot]");
        println!("     mny_riga <file.mny> <tabella> --colonna <nome> [--conta]");
        return Ok(());
    }
    let solo_slot = args.iter().any(|a| a == "--slot");
    let archivio = MnyDatabase::open(&args[0])?;
    let tabella = archivio
        .table(&args[1])
        .ok_or_else(|| anyhow::anyhow!("tabella assente: {}", args[1]))?
        .clone();

    // `--colonna`: stampa un campo su tutte le righe (o quanti valori distinti
    // ha, con `--conta`). È il modo più rapido per confrontare due archivi:
    // la stessa colonna, gli stessi valori, riga per riga.
    if let Some(posizione) = args.iter().position(|a| a == "--colonna") {
        let nome = args
            .get(posizione + 1)
            .ok_or_else(|| anyhow::anyhow!("--colonna vuole il nome del campo"))?;
        let colonna = tabella
            .cols
            .iter()
            .find(|c| c.name == *nome)
            .ok_or_else(|| anyhow::anyhow!("{nome}: campo assente in {}", args[1]))?;
        let scrittura = MnyWrite::open(&args[0])?;
        let righe = scrittura.row_bytes(&args[1])?;
        let mut valori: Vec<String> = Vec::new();
        for grezza in &righe {
            let vuoto = String::new();
            let valore = microsoft_money_rust::mny_write::RawRow::parse(grezza)
                .and_then(|r| r.cella(colonna.off_v).map(|c| c.to_vec()))
                .and_then(|c| {
                    if c.is_empty() {
                        Some(vuoto.clone())
                    } else {
                        canonico(colonna.col_type, &c)
                    }
                })
                .unwrap_or_default();
            valori.push(valore);
        }
        if args.iter().any(|a| a == "--conta") {
            let mut conteggi: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            for valore in &valori {
                *conteggi.entry(valore.clone()).or_insert(0) += 1;
            }
            for (valore, quante) in conteggi {
                let mostrato = if valore.is_empty() { "(vuota)" } else { &valore };
                println!("{quante:>4}  {mostrato}");
            }
        } else {
            for (indice, valore) in valori.iter().enumerate() {
                let mostrato = if valore.is_empty() { "(vuota)" } else { valore };
                println!("{indice:>4}  {mostrato}");
            }
        }
        return Ok(());
    }

    let indice: usize = args[2].parse()?;
    let scrittura = MnyWrite::open(&args[0])?;
    let righe = scrittura.row_bytes(&args[1])?;
    let riga = righe
        .get(indice)
        .ok_or_else(|| anyhow::anyhow!("{}: solo {} righe", args[1], righe.len()))?;
    let letta = microsoft_money_rust::mny_write::RawRow::parse(riga)
        .ok_or_else(|| anyhow::anyhow!("riga illeggibile"))?;
    println!(
        "{} riga {} di {} — {} colonne, TDEF pagina {}",
        args[1],
        indice,
        righe.len(),
        tabella.cols.len(),
        tabella.tdef_page
    );
    for colonna in &tabella.cols {
        let cella = letta.cella(colonna.off_v).unwrap_or(&[]);
        if solo_slot {
            println!("  {:>3} {} = {:02x?}", colonna.off_v, colonna.name, cella);
            continue;
        }
        let valore = canonico(colonna.col_type, cella)
            .map(|v| v.replace('\r', "\\r").replace('\n', "\\n"))
            .unwrap_or_else(|| format!("{cella:02x?}"));
        let vuota = if cella.is_empty() { "  (vuota)" } else { "" };
        println!(
            "  {:>3} tipo {:>2} {:<22} {}{}",
            colonna.off_v, colonna.col_type, colonna.name, valore, vuota
        );
    }
    Ok(())
}
