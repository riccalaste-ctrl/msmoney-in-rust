//! mny_ritocca — riscrive **dentro le righe esistenti** le operazioni di borsa
//! del file di Money, così che il Portafoglio mostri i nostri titoli.
//!
//! Money non legge le posizioni da `hsoq`/`hlot`: le **ricalcola** dalle
//! transazioni (`htrn`) e dal loro dettaglio (`htrn_2`, con `qty` e `dPrice`).
//! Misurato: cambiando `htrn_2.qty` da 2000 a 1234 il Portafoglio passa a
//! 1.234, mentre cambiare `hsoq.dQty` e `hlot.qty` non cambia nulla.
//!
//! Le pagine di `htrn` non si possono riscrivere (Money all'apertura dice «il
//! file è stato chiuso in modo imprevisto»): si ritoccano le celle delle righe
//! che l'indice conosce già, lasciando lunghezze e struttura identiche. Le
//! cinque operazioni di acquisto del template (chiavi 3, 4, 5, 1124, 1125)
//! diventano i nostri cinque titoli.
//!
//! Uso:
//!     mny_ritocca FILE DONATORE
//!
//! `FILE` è l'archivio già trapiantato (conti, titoli, lotti, giacenze,
//! quotazioni); `DONATORE` è il nostro dataset con le posizioni vere.

use anyhow::{anyhow, Result};
use microsoft_money_rust::mny::{MnyColumn, MnyTable};
use microsoft_money_rust::mny_write::{
    denaro, intero, reale, MnyWrite, RawRow,
};
use std::collections::HashMap;

/// Le chiavi delle cinque operazioni di acquisto del template: sono le righe
/// `htrn` che hanno un dettaglio in `htrn_2` con quote e prezzo.
const ACQUISTI: [u32; 5] = [3, 4, 5, 1124, 1125];

fn colonna<'a>(tabella: &'a MnyTable, nome: &str) -> Result<&'a MnyColumn> {
    tabella
        .cols
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(nome))
        .ok_or_else(|| anyhow!("{}: campo {nome} assente", tabella.name))
}

fn come_intero(cella: Option<&[u8]>) -> Option<i64> {
    let c = cella?;
    match c.len() {
        4 => Some(i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64),
        8 => Some(i64::from_le_bytes(c.try_into().ok()?)),
        _ => None,
    }
}

fn come_reale(cella: Option<&[u8]>) -> Option<f64> {
    let c = cella?;
    (c.len() == 8).then(|| f64::from_le_bytes(c.try_into().expect("otto byte")))
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        println!("uso: mny_ritocca FILE DONATORE");
        return Ok(());
    }
    let percorso = &args[0];
    let donatore = &args[1];
    let mut archivio = MnyWrite::open(percorso)?;
    let fonte = MnyWrite::open(donatore)?;
    // `MNY_SALTA=htrn_2,hlot`: spegne una parte del ritocco, per la bisézione.
    let salta = |nome: &str| {
        std::env::var("MNY_SALTA")
            .map(|elenco| elenco.split(',').any(|voce| voce.trim() == nome))
            .unwrap_or(false)
    };

    // Dal donatore: il prezzo di ogni titolo (ultima quotazione) e la data del
    // lotto aperto. Servono a dare all'acquisto un prezzo e una data coerenti
    // con la posizione, invece di quelli del template.
    let tab_hsp = fonte
        .tables
        .get("hsp")
        .cloned()
        .ok_or_else(|| anyhow!("donatore: hsp assente"))?;
    let (hsp_hsec, hsp_prezzo) = (
        colonna(&tab_hsp, "hsec")?.off_v,
        colonna(&tab_hsp, "dPrice")?.off_v,
    );
    let hsp_data = colonna(&tab_hsp, "dt")?.off_v;
    let mut prezzi: HashMap<i64, f64> = HashMap::new();
    let mut giorni: HashMap<i64, Vec<u8>> = HashMap::new();
    for grezza in fonte.row_bytes("hsp")? {
        let Some(riga) = RawRow::parse(&grezza) else {
            continue;
        };
        if let (Some(hsec), Some(prezzo)) = (
            come_intero(riga.cella(hsp_hsec)),
            come_reale(riga.cella(hsp_prezzo)),
        ) {
            prezzi.insert(hsec, prezzo);
            if let Some(data) = riga.cella(hsp_data) {
                giorni.insert(hsec, data.to_vec());
            }
        }
    }

    let tab_hlot = fonte
        .tables
        .get("hlot")
        .cloned()
        .ok_or_else(|| anyhow!("donatore: hlot assente"))?;
    let (hlot_hsec, hlot_data) = (
        colonna(&tab_hlot, "hsec")?.off_v,
        colonna(&tab_hlot, "dtBuy")?.off_v,
    );
    let mut date_lotto: HashMap<i64, Vec<u8>> = HashMap::new();
    for grezza in fonte.row_bytes("hlot")? {
        let Some(riga) = RawRow::parse(&grezza) else {
            continue;
        };
        if let (Some(hsec), Some(data)) = (
            come_intero(riga.cella(hlot_hsec)),
            riga.cella(hlot_data),
        ) {
            date_lotto.entry(hsec).or_insert_with(|| data.to_vec());
        }
    }

    // Le posizioni: una riga `hsoq` per conto e titolo (quelle senza `hacct`
    // sono i totali per titolo). Si tengono le prime cinque: il file di Money
    // ha cinque slot per i titoli veri (58..62), cinque prezzi e cinque lotti.
    let tab_hsoq = fonte
        .tables
        .get("hsoq")
        .cloned()
        .ok_or_else(|| anyhow!("donatore: hsoq assente"))?;
    let (hsoq_hsec, hsoq_hacct, hsoq_quote) = (
        colonna(&tab_hsoq, "hsec")?.off_v,
        colonna(&tab_hsoq, "hacct")?.off_v,
        colonna(&tab_hsoq, "dQty")?.off_v,
    );
    let mut posizioni: Vec<(i64, i64, f64)> = Vec::new();
    for grezza in fonte.row_bytes("hsoq")? {
        let Some(riga) = RawRow::parse(&grezza) else {
            continue;
        };
        let Some(hsec) = come_intero(riga.cella(hsoq_hsec)) else {
            continue;
        };
        let Some(hacct) = come_intero(riga.cella(hsoq_hacct)) else {
            continue;
        };
        let Some(quote) = come_reale(riga.cella(hsoq_quote)) else {
            continue;
        };
        if quote.abs() < 1e-9 || hsec < 1 || hsec > 5 {
            continue;
        }
        posizioni.push((hsec, hacct, quote));
    }
    posizioni.sort_by_key(|(hsec, _, _)| *hsec);
    posizioni.dedup_by_key(|(hsec, _, _)| *hsec);
    if posizioni.len() != 5 {
        anyhow::bail!(
            "donatore: {} posizioni con conto invece di 5",
            posizioni.len()
        );
    }

    // Le righe `hsp` del file, per titolo: la quotazione si ritocca in place,
    // com'è per le operazioni, perché riscrivere la pagina fa scattare la
    // verifica all'apertura.
    let tab_sp_base = archivio
        .tables
        .get("hsp")
        .cloned()
        .ok_or_else(|| anyhow!("hsp assente"))?;
    let (sp_hsec, sp_chiave) = (
        colonna(&tab_sp_base, "hsec")?.off_v,
        colonna(&tab_sp_base, "hsp")?.off_v,
    );
    let mut chiavi_sp: HashMap<i64, u32> = HashMap::new();
    for grezza in archivio.row_bytes("hsp")? {
        let Some(riga) = RawRow::parse(&grezza) else {
            continue;
        };
        if let (Some(hsec), Some(chiave)) = (
            come_intero(riga.cella(sp_hsec)),
            come_intero(riga.cella(sp_chiave)),
        ) {
            if chiave >= 0 {
                chiavi_sp.insert(hsec, chiave as u32);
            }
        }
    }

    // `MNY_CONTO=7`: forza il conto di tutte le posizioni, per capire quali
    // conti Money usa davvero quando elenca il Portafoglio (il 6 non elenca).
    let conto_forzato: Option<i64> = std::env::var("MNY_CONTO")
        .ok()
        .and_then(|v| v.parse().ok());
    // `MNY_SCARTO=3`: i conti nostri entrano negli slot 4..10 del file di
    // Money, quindi ogni riferimento del donatore (1..7) va spostato dello
    // stesso scarto, altrimenti le posizioni finiscono su conti altrui.
    let scarto: i64 = std::env::var("MNY_SCARTO")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    for (indice, (hsec, hacct, quote)) in posizioni.iter().enumerate() {
        let hacct = &conto_forzato.unwrap_or(*hacct + scarto);
        let chiave_titolo = 58 + indice as i64;
        let chiave_acquisto = ACQUISTI[indice];
        let prezzo = prezzi
            .get(hsec)
            .copied()
            .ok_or_else(|| anyhow!("donatore: nessun prezzo per il titolo {hsec}"))?;
        let data = date_lotto
            .get(hsec)
            .cloned()
            .ok_or_else(|| anyhow!("donatore: nessun lotto per il titolo {hsec}"))?;
        let centesimi = (quote * prezzo * 100.0).round() as i64;

        let tab_htrn = archivio
            .tables
            .get("htrn")
            .cloned()
            .ok_or_else(|| anyhow!("htrn assente"))?;
        let celle_htrn = vec![
            (colonna(&tab_htrn, "hsec")?.off_v, intero(chiave_titolo as i32)),
            (colonna(&tab_htrn, "hacct")?.off_v, intero(*hacct as i32)),
            (colonna(&tab_htrn, "dt")?.off_v, data.clone()),
            (colonna(&tab_htrn, "amt")?.off_v, denaro(centesimi)),
            (
                colonna(&tab_htrn, "amtUser")?.off_v,
                denaro(centesimi),
            ),
            (
                colonna(&tab_htrn, "dtSerial")?.off_v,
                data.clone(),
            ),
        ];
        let (scritte, saltate) = archivio.ritocca_riga("htrn", chiave_acquisto, &celle_htrn)?;
        if scritte == 0 {
            anyhow::bail!("htrn: chiave {chiave_acquisto} non trovata");
        }
        if saltate > 0 {
            println!("  htrn {chiave_acquisto}: {saltate} celle assenti, lasciate");
        }

        if !salta("htrn_2") {
        let tab_htrn2 = archivio
            .tables
            .get("htrn_2")
            .cloned()
            .ok_or_else(|| anyhow!("htrn_2 assente"))?;
        let celle_htrn2 = vec![
            (
                colonna(&tab_htrn2, "qty")?.off_v,
                reale(*quote),
            ),
            (
                colonna(&tab_htrn2, "dPrice")?.off_v,
                reale(prezzo),
            ),
            (colonna(&tab_htrn2, "amtCmn")?.off_v, denaro(0)),
        ];
        let (scritte, saltate) = archivio.ritocca_riga("htrn_2", chiave_acquisto, &celle_htrn2)?;
        if scritte == 0 {
            anyhow::bail!("htrn_2: chiave {chiave_acquisto} non trovata");
        }
        if saltate > 0 {
            println!("  htrn_2 {chiave_acquisto}: {saltate} celle assenti, lasciate");
        }

        }
        // La giacenza: la riga del template punta a un conto che nei nostri
        // archivi non esiste più (il 9), e Money non mostra le posizioni dei
        // conti mancanti. Si riporta la giacenza sul conto dell'acquisto.
        let tab_soq_base = archivio
            .tables
            .get("hsoq")
            .cloned()
            .ok_or_else(|| anyhow!("hsoq assente"))?;
        let (soq_hsec, soq_chiave, soq_hacct) = (
            colonna(&tab_soq_base, "hsec")?.off_v,
            colonna(&tab_soq_base, "hsoq")?.off_v,
            colonna(&tab_soq_base, "hacct")?.off_v,
        );
        let mut righe_soq: Vec<(u32, i64)> = Vec::new();
        for grezza in archivio.row_bytes("hsoq")? {
            let Some(riga) = RawRow::parse(&grezza) else {
                continue;
            };
            if let (Some(hsec), Some(chiave)) = (
                come_intero(riga.cella(soq_hsec)),
                come_intero(riga.cella(soq_chiave)),
            ) {
                // Solo le righe del conto morto del template (il 9): quelle dei
                // totali non hanno conto e non vanno toccate.
                if hsec == chiave_titolo
                    && chiave >= 0
                    && come_intero(riga.cella(soq_hacct)) == Some(9)
                {
                    righe_soq.push((chiave as u32, hsec));
                }
            }
        }
        for (chiave_soq, _) in righe_soq {
            let celle_soq = vec![(
                colonna(&tab_soq_base, "hacct")?.off_v,
                intero(*hacct as i32),
            )];
            let _ = archivio.ritocca_riga("hsoq", chiave_soq, &celle_soq)?;
        }

        // Il prezzo di mercato: la riga `hsp` del titolo riceve il nostro
        // prezzo e il giorno della quotazione, senza toccare la struttura.
        if let (Some(prezzo_mercato), Some(chiave_sp)) =
            (prezzi.get(hsec), chiavi_sp.get(&chiave_titolo))
        {
            let mut celle_sp = vec![(
                colonna(&tab_sp_base, "dPrice")?.off_v,
                reale(*prezzo_mercato),
            )];
            if let Some(giorno) = giorni.get(hsec) {
                celle_sp.push((colonna(&tab_sp_base, "dt")?.off_v, giorno.clone()));
            }
            let _ = archivio.ritocca_riga("hsp", *chiave_sp, &celle_sp)?;
        }

        // Il lotto che Money mostra accanto alla posizione: stessa data, stesse
        // quote e il richiamo all'acquisto che lo ha aperto.
        if salta("hlot") {
            println!("titolo {chiave_titolo}: acquisto {chiave_acquisto} (lotto non toccato)");
            continue;
        }
        let tab_hlot_base = archivio
            .tables
            .get("hlot")
            .cloned()
            .ok_or_else(|| anyhow!("hlot assente"))?;
        let celle_hlot = vec![
            (colonna(&tab_hlot_base, "hsec")?.off_v, intero(chiave_titolo as i32)),
            (colonna(&tab_hlot_base, "hacct")?.off_v, intero(*hacct as i32)),
            (colonna(&tab_hlot_base, "qty")?.off_v, reale(*quote)),
            (
                colonna(&tab_hlot_base, "htrnBuy")?.off_v,
                intero(chiave_acquisto as i32),
            ),
            (colonna(&tab_hlot_base, "lott")?.off_v, intero(0)),
            (colonna(&tab_hlot_base, "dtBuy")?.off_v, data.clone()),
            (colonna(&tab_hlot_base, "dtOpen")?.off_v, data.clone()),
            (
                colonna(&tab_hlot_base, "dtSerial")?.off_v,
                data.clone(),
            ),
        ];
        let _ = archivio.ritocca_riga("hlot", indice as u32 + 1, &celle_hlot)?;

        println!(
            "titolo {chiave_titolo}: {quote} quote a {prezzo:.4} = {:.2} (acquisto {chiave_acquisto} sul conto {hacct})",
            centesimi as f64 / 100.0
        );
    }
    archivio.save(percorso)?;
    println!("scritto {percorso}");
    Ok(())
}
