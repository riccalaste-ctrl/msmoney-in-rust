//! patch_riga — ritocca in place le celle di **una** riga scelta per chiave.
//!
//! Uso:
//!     patch_riga FILE TABELLA CHIAVE CAMPO=VALORE [CAMPO=VALORE ...]
//!
//! Il valore si interpreta secondo il tipo dichiarato nel TDEF:
//! date `AAAA-MM-GG`, reali `12.5`, soldi in centesimi `1234`, interi `3`,
//! byte `h:0100ff`, testi `testo`. La riga deve restare **lunga uguale**: la
//! cella di un testo può cambiare solo se il testo nuovo non è più lungo.
//!
//! Serve alle operazioni di borsa: Money ricalcola le posizioni da `htrn` e
//! `htrn_2`, e riscrivere le pagine di quella tabella fa scattare la verifica
//! del file all'apertura. Cambiando le celle dentro la riga che l'indice già
//! conosce, la struttura non si muove.

use chrono::NaiveDate;
use microsoft_money_rust::mny_write::{data_ole, denaro, intero, reale, testo, MnyWrite, RawRow};

const BASE_OLE: (i32, u32, u32) = (1899, 12, 30);

fn valore(tipo: u8, grezzo: &str) -> anyhow::Result<Vec<u8>> {
    let t = grezzo.trim();
    // `h:...`: byte grezzi, per rimettere una cella al valore che ha in un
    // archivio di Money senza conoscerne il tipo (le date sentinella).
    if let Some(esa) = t.strip_prefix("h:") {
        return Ok((0..esa.len() / 2)
            .map(|i| u8::from_str_radix(&esa[i * 2..i * 2 + 2], 16))
            .collect::<Result<Vec<u8>, _>>()?);
    }
    Ok(match tipo {
        8 => {
            let giorno = NaiveDate::parse_from_str(t, "%Y-%m-%d")?;
            let base = NaiveDate::from_ymd_opt(BASE_OLE.0, BASE_OLE.1, BASE_OLE.2).expect("base OLE");
            data_ole((giorno - base).num_days() as f64)
        }
        7 => reale(t.parse::<f64>()?),
        6 => (t.parse::<f32>()?).to_le_bytes().to_vec(),
        5 => denaro(t.parse::<i64>()?),
        3 | 4 => intero(t.parse::<i32>()?),
        1 | 2 => vec![t.parse::<u8>()?],
        9 | 11 => {
            let esa = t.trim_start_matches("h:");
            (0..esa.len() / 2)
                .map(|i| u8::from_str_radix(&esa[i * 2..i * 2 + 2], 16))
                .collect::<Result<Vec<u8>, _>>()?
        }
        10 | 12 => testo(t),
        altro => anyhow::bail!("tipo di colonna {altro} non gestito"),
    })
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        println!("uso: patch_riga FILE TABELLA CHIAVE CAMPO=VALORE ...");
        return Ok(());
    }
    let percorso = &args[0];
    let tabella = &args[1];
    let chiave: u32 = args[2].trim().parse()?;
    let mut archivio = MnyWrite::open(percorso)?;
    let schema = archivio
        .tables
        .get(tabella)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("tabella {tabella} assente"))?;
    let colonne = schema.cols.len();
    // La riga si cerca per chiave nella tabella degli slot, tenendo l'intervallo
    // che la separa dalla successiva: è lo stesso che legge `row_bytes`.
    let mut trovata: Option<(usize, usize, usize)> = None; // pagina, inizio, fine
    for pg in archivio.pages_of(tabella) {
        let p = &archivio.data[pg * 4096..(pg + 1) * 4096];
        let n = u16::from_le_bytes([p[12], p[13]]) as usize;
        let mut offset: Vec<usize> = Vec::new();
        for i in 0..n {
            let s = u16::from_le_bytes([p[14 + i * 2], p[14 + i * 2 + 1]]);
            if s & 0x8000 == 0 {
                offset.push((s & 0x1FFF) as usize);
            }
        }
        let mut ordinati = offset.clone();
        ordinati.sort_unstable();
        for inizio in offset {
            let Some(pos) = ordinati.iter().position(|o| *o == inizio) else {
                continue;
            };
            let fine = ordinati.get(pos + 1).copied().unwrap_or(4096);
            if fine <= inizio || fine > 4096 || inizio + 6 > fine {
                continue;
            }
            if MnyWrite::chiave_riga(&p[inizio..fine]) == chiave
                && u16::from_le_bytes([p[inizio], p[inizio + 1]]) as usize == colonne
            {
                trovata = Some((pg, inizio, fine));
                break;
            }
        }
        if trovata.is_some() {
            break;
        }
    }
    let Some((pg, inizio, fine)) = trovata else {
        anyhow::bail!("{tabella}: chiave {chiave} non trovata");
    };
    let mut riga = RawRow::parse(&archivio.data[pg * 4096 + inizio..pg * 4096 + fine])
        .ok_or_else(|| anyhow::anyhow!("{tabella}: riga {chiave} illeggibile"))?;
    for modifica in &args[3..] {
        let (campo, grezzo) = modifica
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!("{modifica}: manca `=`"))?;
        let colonna = schema
            .cols
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(campo.trim()))
            .ok_or_else(|| anyhow::anyhow!("{tabella}: campo {campo} assente"))?;
        let byte = valore(colonna.col_type, grezzo)?;
        riga.imposta(colonna.off_v, Some(&byte), colonne)?;
        println!(
            "  {tabella} {chiave}: {campo} (tipo {}) = {grezzo}",
            colonna.col_type
        );
    }
    let nuovo = riga.bytes();
    if nuovo.len() != fine - inizio {
        anyhow::bail!(
            "{tabella} {chiave}: la riga passerebbe da {} a {} byte",
            fine - inizio,
            nuovo.len()
        );
    }
    archivio.data[pg * 4096 + inizio..pg * 4096 + fine].copy_from_slice(&nuovo);
    archivio.save(percorso)?;
    println!("scritto {percorso}");
    Ok(())
}
