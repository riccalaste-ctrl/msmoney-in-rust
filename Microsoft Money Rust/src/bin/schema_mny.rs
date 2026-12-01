//! schema_mny — stampa il TDEF delle tabelle: ordinale, nome, tipo e slot.
//!
//! Uso: cargo run --bin schema_mny -- file.mny [tabella ...]
//!
//! Senza nomi stampa tutte le tabelle. Per ogni colonna dice anche se lo slot
//! è condiviso con un'altra colonna (una cella sola, più nomi): è la ragione
//! per cui una tabella con 20 colonne può coprire meno di 20 campi.

use microsoft_money_rust::mny::MnyDatabase;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("uso: schema_mny <file.mny> [tabella ...]");
        return Ok(());
    }
    let archivio = MnyDatabase::open(&args[1])?;
    let richieste: Vec<String> = args[2..].to_vec();
    let mut nomi: Vec<String> = if richieste.is_empty() {
        archivio.tables.keys().cloned().collect()
    } else {
        richieste
    };
    nomi.sort();
    for nome in nomi {
        let Some(tabella) = archivio.table(&nome) else {
            println!("{nome}: tabella assente");
            continue;
        };
        let celle: std::collections::BTreeSet<u16> = tabella.cols.iter().map(|c| c.off_v).collect();
        println!(
            "\n{nome}: {} colonne, {} celle distinte, pagina TDEF {}",
            tabella.cols.len(),
            celle.len(),
            tabella.tdef_page
        );
        for (ordinale, colonna) in tabella.cols.iter().enumerate() {
            let condiviso = tabella
                .cols
                .iter()
                .filter(|c| c.off_v == colonna.off_v)
                .count();
            let nota = if condiviso > 1 { " [slot condiviso]" } else { "" };
            println!(
                "  {ordinale:>3} {:<28} tipo {:<3} slot {}{nota}",
                colonna.name, colonna.col_type, colonna.off_v
            );
        }
    }
    Ok(())
}
