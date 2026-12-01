//! mny_dhd — cambia un campo della riga unica `dhd` di un archivio e salva.
//!
//! Uso:
//!     mny_dhd <sorgente.mny> <destinazione.mny> campo=hex [campo=hex ...]
//!
//! `campo` è il nome della colonna (`rgbNhdata`, `grfVersion`, `ast`, …) e
//! `hex` sono i byte esatti da scrivere (`-` per svuotare il campo). Serve
//! agli esperimenti sul file: quali byte del documento decidono se Money apre
//! la schermata principale o la Configurazione guidata.
//!
//! Il file di destinazione è sempre un altro: la sorgente non si tocca.

use anyhow::{bail, Context, Result};
use microsoft_money_rust::mny_write::{MnyWrite, RawRow};
use std::path::PathBuf;

fn byte(esadecimale: &str) -> Result<Option<Vec<u8>>> {
    if esadecimale == "-" {
        return Ok(None);
    }
    if esadecimale.len() % 2 != 0 {
        bail!("{esadecimale}: un numero dispari di cifre esadecimali");
    }
    let mut out = Vec::with_capacity(esadecimale.len() / 2);
    for i in 0..esadecimale.len() / 2 {
        out.push(
            u8::from_str_radix(&esadecimale[i * 2..i * 2 + 2], 16)
                .with_context(|| format!("{esadecimale}: non è esadecimale"))?,
        );
    }
    Ok(Some(out))
}

fn main() -> Result<()> {
    let argomenti: Vec<String> = std::env::args().skip(1).collect();
    if argomenti.len() < 3 {
        println!("uso: mny_dhd <sorgente.mny> <destinazione.mny> campo=hex [campo=hex ...]");
        return Ok(());
    }
    let sorgente: PathBuf = argomenti[0].clone().into();
    let destinazione: PathBuf = argomenti[1].clone().into();
    let mut archivio = MnyWrite::open(&sorgente)?;
    let tabella = archivio
        .tables
        .get("dhd")
        .cloned()
        .with_context(|| format!("{}: tabella dhd assente", sorgente.display()))?;
    let mut righe = archivio.row_bytes("dhd")?;
    let Some(riga) = righe.first_mut() else {
        bail!("{}: tabella dhd senza righe", sorgente.display());
    };
    let mut letta = RawRow::parse(riga).context("riga dhd illeggibile")?;
    // `--mostra campo,...`: stampa i byte esatti di quei campi, senza scrivere.
    if let Some(posizione) = argomenti.iter().position(|a| a == "--mostra") {
        for nome in argomenti[posizione + 1].split(',') {
            let col = tabella
                .cols
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(nome))
                .with_context(|| format!("{nome}: campo assente in dhd"))?;
            let valore = letta.cella(col.off_v as u16).map(|b| b.to_vec());
            let esadecimale = valore
                .as_ref()
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_else(|| "<vuoto>".into());
            println!("{nome} (slot {}, tipo {}): {esadecimale}", col.off_v, col.col_type);
        }
        return Ok(());
    }
    // `--copia-da ALTRO.mny campo,campo`: prende i byte di quei campi dalla riga
    // dhd dell'altro archivio. Serve alla bisezione: un campo alla volta si
    // riporta un valore vero senza scriverne l'esadecimale a mano.
    if let Some(posizione) = argomenti.iter().position(|a| a == "--copia-da") {
        let altro: PathBuf = argomenti[posizione + 1].clone().into();
        let campi: Vec<&str> = argomenti[posizione + 2].split(',').collect();
        let sorgente = MnyWrite::open(&altro)?;
        let tabella_altra = sorgente
            .tables
            .get("dhd")
            .cloned()
            .with_context(|| format!("{}: tabella dhd assente", altro.display()))?;
        let righe_altre = sorgente.row_bytes("dhd")?;
        let prima = righe_altre.first().context("dhd senza righe nella sorgente")?;
        let letta_altra = RawRow::parse(prima).context("riga dhd della sorgente illeggibile")?;
        for nome in campi {
            let (ordinale, col) = tabella
                .cols
                .iter()
                .enumerate()
                .find(|(_, c)| c.name.eq_ignore_ascii_case(nome))
                .with_context(|| format!("{nome}: campo assente in dhd"))?;
            let (ordinale_altro, col_altra) = tabella_altra
                .cols
                .iter()
                .enumerate()
                .find(|(_, c)| c.name.eq_ignore_ascii_case(nome))
                .with_context(|| format!("{nome}: campo assente nel dhd della sorgente"))?;
            let valore = letta_altra.cella(col_altra.off_v as u16).map(|b| b.to_vec());
            letta.imposta(col.off_v as u16, valore.as_deref(), ordinale)?;
            println!("{nome} (slot {}): copiato da {} (colonna {ordinale_altro})", col.off_v, altro.display());
        }
        let nuova = letta.bytes();
        *riga = nuova;
        archivio.write_rows("dhd", &righe)?;
        archivio.save(&destinazione)?;
        println!("scritto {}", destinazione.display());
        return Ok(());
    }
    for voce in &argomenti[2..] {
        let (nome, esadecimale) = voce
            .split_once('=')
            .with_context(|| format!("{voce}: manca «=»"))?;
        let (ordinale, col) = tabella
            .cols
            .iter()
            .enumerate()
            .find(|(_, c)| c.name.eq_ignore_ascii_case(nome))
            .with_context(|| format!("{nome}: campo assente in dhd"))?;
        let slot = col.off_v as usize;
        letta.imposta(slot as u16, byte(esadecimale)?.as_deref(), ordinale)?;
        println!("{nome} (slot {slot}): {esadecimale}");
    }
    let nuova = letta.bytes();
    *riga = nuova;
    archivio.write_rows("dhd", &righe)?;
    archivio.save(&destinazione)?;
    println!("scritto {}", destinazione.display());
    Ok(())
}
