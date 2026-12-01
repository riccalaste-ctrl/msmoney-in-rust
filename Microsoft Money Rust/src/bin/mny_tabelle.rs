//! mny_tabelle — elenca le tabelle di un archivio con colonne, righe e pagina.
//!
//! Uso: mny_tabelle <file.mny> [testo ...]
//!
//! Senza testo stampa tutte le tabelle. Con uno o più testi stampa solo le
//! tabelle il cui nome lo contiene (senza badare alle maiuscole): serve a
//! confrontare in fretta le tabelle di due archivi.

use microsoft_money_rust::mny::MnyDatabase;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("uso: mny_tabelle <file.mny> [testo ...]");
        return Ok(());
    }
    let archivio = MnyDatabase::open(&args[0])?;
    let filtri: Vec<String> = args[1..].iter().map(|t| t.to_lowercase()).collect();
    let mut nomi: Vec<&String> = archivio.tables.keys().collect();
    nomi.sort();
    let mut totale = 0usize;
    for nome in nomi {
        let minuscolo = nome.to_lowercase();
        if !filtri.is_empty() && !filtri.iter().any(|f| minuscolo.contains(f)) {
            continue;
        }
        let Some(tabella) = archivio.table(nome) else {
            continue;
        };
        totale += 1;
        println!(
            "{nome:<28} {:>3} colonne {:>6} righe  TDEF {:>5}",
            tabella.cols.len(),
            tabella.num_rows,
            tabella.tdef_page
        );
    }
    println!("tabelle: {totale} di {}", archivio.tables.len());
    Ok(())
}
