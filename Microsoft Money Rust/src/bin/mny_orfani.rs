//! mny_orfani — elenca le righe che un `.mny` porta senza il genitore.
//!
//! L'import in SQLite accende le chiavi esterne: se il file cita un conto, una
//! categoria o un titolo che non c'è, l'import muore con
//! «FOREIGN KEY constraint failed» e non dice dove. Questo strumento importa
//! con i vincoli spenti e poi chiede a SQLite `PRAGMA foreign_key_check`:
//! stampa tabella, riga e tabella padre di ogni riferimento orfano.
//!
//! Uso:
//!     mny_orfani ARCHIVIO.mny [--max N]

use anyhow::Result;
use microsoft_money_rust::mny;
use microsoft_money_rust::storage::Db;

/// Mostra i valori della riga orfana: senza i numeri il referto non si legge.
fn stampa_riga(db: &Db, tabella: &str, rowid: i64) -> Result<()> {
    let sql = format!("SELECT * FROM {tabella} WHERE rowid = ?1");
    let mut istruzione = db.conn.prepare(&sql)?;
    let colonne: Vec<String> = istruzione
        .column_names()
        .into_iter()
        .map(|nome| nome.to_string())
        .collect();
    let valori: Vec<String> = istruzione.query_row([rowid], |riga| {
        let mut celle = Vec::new();
        for indice in 0..colonne.len() {
            let valore = riga.get_ref(indice)?;
            celle.push(match valore {
                rusqlite::types::ValueRef::Null => "NULL".to_string(),
                rusqlite::types::ValueRef::Integer(n) => n.to_string(),
                rusqlite::types::ValueRef::Real(f) => format!("{f}"),
                rusqlite::types::ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
                rusqlite::types::ValueRef::Blob(b) => format!("<{} byte>", b.len()),
            });
        }
        Ok(celle)
    })?;
    let coppie: Vec<String> = colonne
        .iter()
        .zip(valori.iter())
        .map(|(nome, valore)| format!("{nome}={valore}"))
        .collect();
    println!("           {}", coppie.join(" "));
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let percorso = args.get(1).cloned().unwrap_or_else(|| {
        println!("uso: mny_orfani ARCHIVIO.mny [--max N]");
        std::process::exit(2);
    });
    let massimo: usize = args
        .iter()
        .position(|a| a == "--max")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);

    let mut db = Db::memory(false)?;
    db.conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    db.clear_data()?;
    let rapporto = mny::import_mny(&mut db, &percorso)?;
    println!(
        "import : {} conti, {} categorie, {} operazioni, {} titoli, {} posizioni, {} prestiti",
        rapporto.accounts,
        rapporto.categories,
        rapporto.transactions,
        rapporto.securities,
        rapporto.holdings,
        rapporto.loans
    );

    let mut istruzione = db.conn.prepare("PRAGMA foreign_key_check")?;
    let righe = istruzione.query_map([], |riga| {
        Ok((
            riga.get::<_, String>(0)?,
            riga.get::<_, Option<i64>>(1)?,
            riga.get::<_, String>(2)?,
            riga.get::<_, i64>(3)?,
        ))
    })?;
    let mut totale = 0usize;
    for riga in righe {
        let (tabella, rowid, padre, indice) = riga?;
        totale += 1;
        if totale <= massimo {
            println!("  orfano: {tabella} riga {rowid:?} → {padre} (vincolo {indice})");
            if let Some(rowid) = rowid {
                stampa_riga(&db, &tabella, rowid)?;
            }
        }
    }
    println!("orfani: {totale}");
    Ok(())
}
