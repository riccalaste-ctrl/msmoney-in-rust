//! prova_writer — scrittura verificata di una riga conto in un archivio `.mny`.
//!
//! Fase 1: la riga si scompone e si ricompone byte per byte (test in
//! [`microsoft_money_rust::mny_write`]).
//!
//! Fase 2 (questo binario): si cambia il nome del conto con una stringa di
//! lunghezza diversa da quella originale, si ridispone la pagina (righe dal
//! fondo, slot, puntatore di spazio libero, conteggio righe nella TDEF) e si
//! rilegge con [`MnyDatabase`]: il valore nuovo deve tornare.
//!
//! Uso:
//!   cargo run --bin prova_writer -- ingresso.mny uscita.mny "Nome nuovo"

use anyhow::{anyhow, Result};
use microsoft_money_rust::mny::MnyDatabase;
use microsoft_money_rust::mny_write::{testo, MnyWrite, RawRow};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        println!("uso: prova_writer <ingresso.mny> <uscita.mny> <nome nuovo>");
        return Ok(());
    }
    let (ingresso, uscita, nome) = (&args[1], &args[2], &args[3]);

    let mut archivio = MnyWrite::open(ingresso)?;
    let tabella = archivio
        .tables
        .get("hacct")
        .cloned()
        .ok_or_else(|| anyhow!("tabella hacct assente"))?;

    // `szIdMost` è la quinta colonna; sulla TDEF a 104 colonne i nomi oltre la
    // pagina non vengono ricostruiti, quindi si usa la posizione confermata
    // dalla TDEF ridotta dello stesso archivio.
    let off_nome = tabella
        .cols
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case("szIdMost"))
        .map(|c| c.off_v)
        .unwrap_or(4);

    let grezze = archivio.row_bytes("hacct")?;
    println!(
        "hacct: {} righe (dichiarate {}), pagine {:?}",
        grezze.len(),
        archivio.tdef_rows("hacct").unwrap_or(0),
        archivio.pages_of("hacct")
    );

    let mut righe: Vec<Vec<u8>> = Vec::new();
    let mut prima_lunghezza = 0usize;
    for (indice, grezza) in grezze.iter().enumerate() {
        let mut riga = RawRow::parse(grezza).ok_or_else(|| anyhow!("riga non leggibile"))?;
        if indice == 0 {
            prima_lunghezza = grezza.len();
            let vecchio = riga.cella(off_nome).map(|c| c.to_vec()).unwrap_or_default();
            println!(
                "nome attuale: {:?} ({} byte)",
                String::from_utf16_lossy(
                    &vecchio
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect::<Vec<_>>()
                ),
                riga.bytes().len()
            );
            riga.imposta(off_nome, Some(&testo(nome)), 4)?;
        }
        righe.push(riga.bytes());
    }
    println!("riga riscritta: {} byte (prima {})", righe[0].len(), prima_lunghezza);

    archivio.write_rows("hacct", &righe)?;
    archivio.save(uscita)?;
    println!("salvato {uscita}");

    // La prova è la rilettura.
    let letto = MnyDatabase::open(uscita)?;
    if let Some(tabella) = letto.table("hacct") {
        let nomi: Vec<String> = tabella
            .cols
            .iter()
            .take(8)
            .map(|c| format!("{}:{}@{}", c.name, c.col_type, c.off_v))
            .collect();
        println!("colonne lette ({}): {}", tabella.cols.len(), nomi.join("  "));
        let coda: Vec<String> = tabella
            .cols
            .iter()
            .rev()
            .take(8)
            .map(|c| format!("{}@{}", c.name, c.off_v))
            .collect();
        println!("coda: {}", coda.join("  "));
    }
    let mut trovate = 0;
    for riga in letto.read_table("hacct")? {
        let nome = riga
            .get("szFull")
            .and_then(|v| v.as_str())
            .or_else(|| riga.get("szIdMost").and_then(|v| v.as_str()))
            .unwrap_or("");
        let id = riga.get("hacct").and_then(|v| v.as_i64()).unwrap_or(0);
        println!("riletto dal lettore: id {id} nome {nome:?}");
        trovate += 1;
    }
    println!("righe rilette: {trovate}");
    Ok(())
}
