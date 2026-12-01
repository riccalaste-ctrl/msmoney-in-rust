//! mny_pulisci — svuota o imposta campi su tutte le righe di una tabella.
//!
//! Uso:
//!     mny_pulisci <file.mny> <tabella> --svuota campo[,campo...]
//!     mny_pulisci <file.mny> <tabella> --testo campo=valore[,...]
//!     mny_pulisci <file.mny> <tabella> --intero campo=numero[,...]
//!
//! Serve alla bisezione: per capire quale campo di una riga fa fallire il
//! modulo fatture, si parte da una copia di un archivio che funziona e si
//! azzerano i campi sospetti uno alla volta.

use anyhow::{Context, Result};
use microsoft_money_rust::mny_write::{data_ole, denaro, intero, testo, MnyWrite, RawRow};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        println!("uso: mny_pulisci <file.mny> <tabella> --svuota campo[,...] | --testo campo=valore | --intero campo=n");
        return Ok(());
    }
    let file = &args[0];
    let nome = &args[1];
    let mut archivio = MnyWrite::open(file)?;
    let tabella = archivio
        .tables
        .get(nome)
        .cloned()
        .context(format!("{nome}: tabella assente"))?;
    let ordinale = |campo: &str| -> Result<usize> {
        tabella
            .cols
            .iter()
            .position(|c| c.name == campo)
            .ok_or_else(|| anyhow::anyhow!("{campo}: campo assente in {nome}"))
    };

    let mut righe = archivio.row_bytes(nome)?;
    for grezza in righe.iter_mut() {
        let mut riga = RawRow::parse(grezza).context("riga illeggibile")?;
        let mut i = 2;
        while i < args.len() {
            match args[i].as_str() {
                "--svuota" => {
                    i += 1;
                    for campo in args[i].split(',') {
                        let ord = ordinale(campo)?;
                        riga.imposta(tabella.cols[ord].off_v, None, ord)?;
                    }
                }
                "--testo" => {
                    i += 1;
                    for coppia in args[i].split(',') {
                        let (campo, valore) = coppia
                            .split_once('=')
                            .context("manca `=` in --testo")?;
                        let ord = ordinale(campo)?;
                        riga.imposta(tabella.cols[ord].off_v, Some(&testo(valore)), ord)?;
                    }
                }
                "--soldi" => {
                    i += 1;
                    for coppia in args[i].split(',') {
                        let (campo, valore) = coppia
                            .split_once('=')
                            .context("manca `=` in --soldi")?;
                        let ord = ordinale(campo)?;
                        let centesimi: i64 = valore.parse()?;
                        riga.imposta(
                            tabella.cols[ord].off_v,
                            Some(&denaro(centesimi)),
                            ord,
                        )?;
                    }
                }
                "--data" => {
                    i += 1;
                    for coppia in args[i].split(',') {
                        let (campo, valore) = coppia
                            .split_once('=')
                            .context("manca `=` in --data")?;
                        let ord = ordinale(campo)?;
                        let giorno = chrono::NaiveDate::parse_from_str(valore, "%Y-%m-%d")?;
                        let seriale = giorno.signed_duration_since(chrono::NaiveDate::from_ymd_opt(1899, 12, 30).unwrap());
                        riga.imposta(
                            tabella.cols[ord].off_v,
                            Some(&data_ole(seriale.num_days() as f64)),
                            ord,
                        )?;
                    }
                }
                "--intero" => {
                    i += 1;
                    for coppia in args[i].split(',') {
                        let (campo, valore) = coppia
                            .split_once('=')
                            .context("manca `=` in --intero")?;
                        let ord = ordinale(campo)?;
                        let numero: i32 = valore.parse()?;
                        riga.imposta(tabella.cols[ord].off_v, Some(&intero(numero)), ord)?;
                    }
                }
                altro => anyhow::bail!("opzione sconosciuta: {altro}"),
            }
            i += 1;
        }
        *grezza = riga.bytes();
    }
    let quante = righe.len();
    let mut scritte = archivio.write_rows(nome, &righe)?;
    if scritte < quante {
        archivio.append_rows(nome, &righe[scritte..])?;
        scritte = quante;
    }
    archivio.save(file)?;
    println!("{nome}: {scritte} righe aggiornate");
    Ok(())
}
