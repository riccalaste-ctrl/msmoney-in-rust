//! disponibilita.rs — i rendiconti del gruppo «Disponibilità».
//!
//! «Patrimonio netto» e «Saldo conti» hanno la stessa cattura: la data a 111,
//! le intestazioni a 153, il filetto a 164, i gruppi da 181 con passo 14,
//! subtotali in blu rientrati a 51, importi appoggiati a 257, «Totale
//! attività» a 321, filetto a 346 e «Patrimonio netto» a 350. Cambia solo il
//! titolo nella fascia, che scrive il catalogo: le due voci sono lo stesso
//! foglio (`orig_r_patrimonio-20261231-conti-frozen_07_personalizzato.png`,
//! `orig_r_saldo-2026_07_personalizzato.png`).
//!
//! «Patrimonio netto nel tempo» è il grafico della cattura
//! `orig_r_patrimonio-tempo-2026_07_personalizzato.png`: una colonna per mese
//! dell'intervallo, con la legenda «Patrimonio netto». «Andamento storico del
//! conto» e «Dettagli conto» non hanno una cattura valida e non ne inventano
//! una: usano lo stesso foglio dei conti, con i saldi e i movimenti letti
//! dall'archivio importato invece dell'avviso «non riprodotto» che
//! mostravano prima.
//!
//! Il gruppo ha un solo proprietario dei saldi: `reports::net_worth_at`, che
//! applica `AccountKind::enters_net_worth` (il conto investimenti resta
//! fuori dal patrimonio). Il grafico e i due fogli nuovi leggono da lì; i
//! movimenti per conto vengono da `reports::account_flows`.

use chrono::{Datelike, Months, NaiveDate};

use crate::engine::reports;
use crate::model::AccountKind;
use crate::storage::Db;

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Cella, Colonna, Foglio, Misure, Riga};
use super::*;

/// I due gruppi della sezione «Attività», nell'ordine della cattura.
const GRUPPI: [(&str, [AccountKind; 2]); 2] = [
    (
        "Conti bancari e cassa",
        [AccountKind::Bank, AccountKind::Cash],
    ),
    ("Altre attività", [AccountKind::Asset, AccountKind::Invoice]),
];

const COLONNE: [Colonna; 2] = [
    Colonna {
        titolo: "Attività",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Totale",
        x: 258,
        destra: true,
    },
];

const FILETTI: [(i32, i32, i32); 2] = [(164, 17, 262), (346, 17, 262)];

const MISURE: Misure = Misure {
    filtro_y: 0,
    data_y: 111,
    testata_y: 153,
    testata_alta_y: 0,
    prima_riga: 181,
    passo: 14,
    salto_gruppo: 14,
    subtotale_x: 51,
    // La cattura ha le intestazioni nere, non blu.
    inchiostro_testata: INK,
    testata: Style::Bold,
    corpo: Style::Body,
    filetto_sinistra: 17,
    margine: 19,
};

/// Colonne di «Dettagli conto»: il conto, il suo tipo e il saldo alla data.
const COLONNE_DETTAGLI: [Colonna; 3] = [
    Colonna {
        titolo: "Conto",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Tipo",
        x: 250,
        destra: false,
    },
    Colonna {
        titolo: "Saldo",
        x: 500,
        destra: true,
    },
];

const FILETTI_DETTAGLI: [(i32, i32, i32); 1] = [(164, 17, 501)];

/// Colonne di «Andamento storico del conto»: come è cambiato il saldo di ogni
/// conto nel periodo scelto.
const COLONNE_ANDAMENTO: [Colonna; 5] = [
    Colonna {
        titolo: "Conto",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Saldo iniziale",
        x: 300,
        destra: true,
    },
    Colonna {
        titolo: "Entrate",
        x: 420,
        destra: true,
    },
    Colonna {
        titolo: "Uscite",
        x: 540,
        destra: true,
    },
    Colonna {
        titolo: "Saldo finale",
        x: 690,
        destra: true,
    },
];

const FILETTI_ANDAMENTO: [(i32, i32, i32); 1] = [(164, 17, 691)];

/// Una pagina del gruppo: un foglio tabellare o il grafico del patrimonio.
enum Pagina {
    Foglio(Foglio<'static>),
    /// Serie temporale: il periodo sopra il grafico e una barra per mese.
    Serie {
        periodo: String,
        barre: Vec<(String, Money)>,
        legenda: &'static str,
    },
}

/// Disegna il rendiconto della voce `voce`. Il grafico e l'andamento sono
/// rendiconti a periodo e mostrano la casella dell'intervallo nella barra in
/// fondo, come la cattura di «Patrimonio netto nel tempo»; i due rendiconti
/// «in data» non ne hanno una.
pub(super) fn paint(
    shell: &mut Shell,
    c: &Canvas,
    voce: usize,
    from: NaiveDate,
    to: NaiveDate,
) -> Periodo {
    match pagina(&shell.app.db, voce, from, to) {
        Some(Pagina::Foglio(foglio)) => tabella::dipingi(c, &foglio),
        Some(Pagina::Serie {
            periodo,
            barre,
            legenda,
        }) => {
            c.text(148, 100, &periodo, Style::Body, INK);
            // Sette intervalli, come l'asse della cattura (0…1.400, passo
            // 200); con sei il passo sarebbe 500 e la cima 3.000.
            super::istogramma(c, &barre, true, legenda, "€", 7);
        }
        None => super::non_riprodotto(shell, c, 1, voce),
    }
    match voce {
        1 | 3 => Periodo::Intervallo,
        _ => Periodo::Nessuno,
    }
}

/// La pagina della voce: `None` solo per una voce che il gruppo non ha.
fn pagina(db: &Db, voce: usize, from: NaiveDate, to: NaiveDate) -> Option<Pagina> {
    match voce {
        // «Patrimonio netto» e «Saldo conti» sono lo stesso foglio.
        0 | 2 => Some(Pagina::Foglio(patrimonio(db, to))),
        1 => Some(Pagina::Serie {
            periodo: period_text(Range::AllDates, from, to),
            barre: serie_patrimonio(db, from, to),
            legenda: "Patrimonio netto",
        }),
        3 => Some(Pagina::Foglio(andamento(db, from, to))),
        4 => Some(Pagina::Foglio(dettagli(db, to))),
        _ => None,
    }
}

/// Il patrimonio netto alla fine di ogni mese dell'intervallo, etichettato
/// «MM/AAAA» come le colonne della cattura. Un intervallo più lungo di dodici
/// mesi mostra gli ultimi dodici: l'originale ha una colonna per mese e non
/// comprime l'asse.
fn serie_patrimonio(db: &Db, from: NaiveDate, to: NaiveDate) -> Vec<(String, Money)> {
    let mesi = months_in(from, to);
    let mut serie = Vec::with_capacity(mesi);
    for indietro in (0..mesi).rev() {
        let mese = to
            .checked_sub_months(Months::new(indietro as u32))
            .unwrap_or(to);
        let fine = last_day(&format!("{:04}-{:02}", mese.year(), mese.month()));
        let netto = reports::net_worth_at(db, fine)
            .map(|nw| nw.net)
            .unwrap_or(Money::ZERO);
        serie.push((format!("{:02}/{:04}", mese.month(), mese.year()), netto));
    }
    serie
}

/// Somma dei saldi dei tipi indicati: è il subtotale del gruppo, preso dal
/// rendiconto e non ricalcolato conto per conto.
fn somma(nw: &reports::NetWorth, tipi: &[AccountKind]) -> Money {
    nw.by_kind
        .iter()
        .filter(|(kind, _)| tipi.contains(kind))
        .map(|(_, valore)| *valore)
        .sum()
}

/// I conti del gruppo, nell'ordine in cui il rendiconto li elenca.
fn conti<'a>(nw: &'a reports::NetWorth, tipi: &[AccountKind]) -> Vec<(&'a str, Money)> {
    nw.accounts
        .iter()
        .filter(|(_, kind, _)| tipi.contains(kind))
        .map(|(nome, _, saldo)| (nome.as_str(), *saldo))
        .collect()
}

fn patrimonio(db: &Db, to: NaiveDate) -> Foglio<'static> {
    let nw = reports::net_worth_at(db, to).unwrap_or_default();
    let mut righe = Vec::new();
    for (titolo, tipi) in GRUPPI {
        righe.push(Riga::Gruppo(titolo.to_string()));
        for (nome, saldo) in conti(&nw, &tipi) {
            righe.push(Riga::Valori(vec![nome.to_string(), amount_text(saldo)]));
        }
        righe.push(Riga::Subtotale {
            etichetta: format!("Totale {titolo}"),
            importo: somma(&nw, &tipi),
        });
    }
    righe.push(Riga::Fissa {
        y: 321,
        celle: vec![
            Cella::testo(21, "Totale attività", Style::Body, NAVY),
            Cella::importo(258, nw.assets, Style::Body, NAVY),
        ],
    });
    righe.push(Riga::Fissa {
        y: 349,
        celle: vec![
            Cella::testo(21, "Patrimonio netto", Style::Bold, NAVY),
            // Nella cattura l'importo è in chiaro: solo l'etichetta è grassa.
            Cella::importo(258, nw.net, Style::Body, NAVY),
        ],
    });

    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE,
        filetti: &FILETTI,
        righe,
        misure: MISURE,
    }
}

/// «Dettagli conto»: tutti i conti del patrimonio, con il tipo e il saldo,
/// chiusi dal totale delle attività e dal patrimonio netto.
fn dettagli(db: &Db, to: NaiveDate) -> Foglio<'static> {
    let nw = reports::net_worth_at(db, to).unwrap_or_default();
    let mut righe = Vec::new();
    for (nome, kind, saldo) in &nw.accounts {
        righe.push(Riga::Valori(vec![
            nome.clone(),
            kind.label().to_string(),
            amount_text(*saldo),
        ]));
    }
    righe.push(Riga::Totale(vec![
        Cella::testo(21, "Totale attività", Style::Bold, NAVY),
        Cella::importo(500, nw.assets, Style::Body, NAVY),
    ]));
    righe.push(Riga::Totale(vec![
        Cella::testo(21, "Patrimonio netto", Style::Bold, NAVY),
        Cella::importo(500, nw.net, Style::Body, NAVY),
    ]));

    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE_DETTAGLI,
        filetti: &FILETTI_DETTAGLI,
        righe,
        misure: MISURE,
    }
}

/// «Andamento storico del conto»: per ogni conto, il saldo all'inizio del
/// periodo, le entrate e le uscite registrate e il saldo alla fine, con il
/// totale che chiude sul patrimonio.
fn andamento(db: &Db, from: NaiveDate, to: NaiveDate) -> Foglio<'static> {
    let flussi = reports::account_flows(db, from, to).unwrap_or_default();
    let mut righe = Vec::new();
    for flusso in &flussi {
        righe.push(Riga::Valori(vec![
            flusso.name.clone(),
            amount_text(flusso.opening),
            amount_text(flusso.inflow),
            amount_text(flusso.outflow),
            amount_text(flusso.closing),
        ]));
    }
    let totale = |valore: fn(&reports::AccountFlow) -> Money| {
        flussi.iter().map(valore).fold(Money::ZERO, |a, b| a + b)
    };
    righe.push(Riga::Totale(vec![
        Cella::testo(21, "Totale", Style::Bold, NAVY),
        Cella::importo(300, totale(|f| f.opening), Style::Body, NAVY),
        Cella::importo(420, totale(|f| f.inflow), Style::Body, NAVY),
        Cella::importo(540, totale(|f| f.outflow), Style::Body, NAVY),
        Cella::importo(690, totale(|f| f.closing), Style::Body, NAVY),
    ]));

    Foglio {
        filtro: None,
        data: period_text(Range::AllDates, from, to),
        testata_alta: &[],
        colonne: &COLONNE_ANDAMENTO,
        filetti: &FILETTI_ANDAMENTO,
        righe,
        misure: MISURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::reports::dati_originale as dati;

    fn anno_2026() -> (NaiveDate, NaiveDate) {
        (
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        )
    }

    /// Tutte e cinque le voci del gruppo disegnano una pagina: nessuna apre
    /// più l'avviso «non riprodotto». Fuori catalogo non c'è una pagina.
    #[test]
    fn ogni_voce_del_gruppo_ha_la_sua_pagina() {
        let db = dati::archivio();
        let (from, to) = anno_2026();
        for voce in 0..super::super::quante(1) {
            assert!(pagina(&db, voce, from, to).is_some(), "voce {voce}");
        }
        assert!(pagina(&db, super::super::quante(1), from, to).is_none());
    }

    /// «Patrimonio netto nel tempo»: una colonna per mese dell'intervallo,
    /// etichettata come nella cattura, e l'ultima colonna è il patrimonio
    /// dell'archivio certificato.
    #[test]
    fn il_patrimonio_nel_tempo_ha_una_colonna_per_mese() {
        let db = dati::archivio();
        let (from, to) = anno_2026();
        let serie = serie_patrimonio(&db, from, to);
        let etichette: Vec<&str> = serie.iter().map(|(mese, _)| mese.as_str()).collect();
        assert_eq!(
            etichette,
            vec![
                "01/2026", "02/2026", "03/2026", "04/2026", "05/2026", "06/2026", "07/2026",
                "08/2026", "09/2026", "10/2026", "11/2026", "12/2026"
            ]
        );
        assert_eq!(serie[11].1.cents(), dati::PATRIMONIO_2026);
        // Le altezze delle colonne della cattura, lette sull'asse a scatti di
        // 200 €: gennaio ~775 €, giugno ~260 €, settembre ~1.335 €. La
        // tolleranza è quella della lettura (15 €), non un margine di comodo.
        for (indice, atteso) in [(0, 77_500), (5, 26_000), (8, 133_500)] {
            let valore = serie[indice].1.cents();
            assert!(
                (valore - atteso).abs() <= 1_500,
                "{}: {valore} centesimi, la cattura ne mostra {atteso}",
                serie[indice].0
            );
        }
        // Un intervallo più corto ha una colonna per mese, non dodici.
        let corto = serie_patrimonio(&db, from, NaiveDate::from_ymd_opt(2026, 3, 31).unwrap());
        assert_eq!(corto.len(), 3);
        assert_eq!(corto[2].0, "03/2026");
    }

    /// «Andamento storico del conto»: una riga per conto con saldo iniziale,
    /// entrate, uscite e saldo finale, e il totale che chiude sul patrimonio.
    #[test]
    fn l_andamento_dei_conti_chiude_sui_saldi_del_patrimonio() {
        let db = dati::archivio();
        let (from, to) = anno_2026();
        let foglio = andamento(&db, from, to);
        let mut righe: Vec<&Vec<String>> = Vec::new();
        let mut totale: Option<&Vec<Cella>> = None;
        for riga in &foglio.righe {
            match riga {
                Riga::Valori(celle) => righe.push(celle),
                Riga::Totale(celle) => totale = Some(celle),
                _ => {}
            }
        }
        let nomi: Vec<&str> = righe.iter().map(|c| c[0].as_str()).collect();
        assert_eq!(
            nomi,
            vec![
                "Fineco Corrente",
                "Postepay Evolution",
                "Revolut Corrente",
                "Registro fatture"
            ]
        );
        for (cella, (_, atteso)) in righe.iter().zip(dati::CONTI_2026) {
            assert_eq!(cella[4], amount_text(Money::from_cents(atteso)));
        }
        let totale = totale.expect("riga di totale");
        assert_eq!(totale[0].testo, "Totale");
        assert_eq!(
            totale[4].testo,
            amount_text(Money::from_cents(dati::ATTIVITA_2026))
        );
    }

    /// «Dettagli conto»: tutti i conti del patrimonio con il loro tipo e il
    /// saldo alla data, poi il totale delle attività e il patrimonio netto.
    #[test]
    fn i_dettagli_dei_conti_elencano_tipo_e_saldo() {
        let db = dati::archivio();
        let to = anno_2026().1;
        let foglio = dettagli(&db, to);
        let mut righe: Vec<&Vec<String>> = Vec::new();
        let mut totali: Vec<(String, String)> = Vec::new();
        for riga in &foglio.righe {
            match riga {
                Riga::Valori(celle) => righe.push(celle),
                Riga::Totale(celle) => {
                    let importo = celle.iter().find(|c| c.destra).expect("importo del totale");
                    totali.push((celle[0].testo.clone(), importo.testo.clone()));
                }
                _ => {}
            }
        }
        assert_eq!(righe.len(), dati::CONTI_2026.len());
        for (cella, (nome, saldo)) in righe.iter().zip(dati::CONTI_2026) {
            assert_eq!(cella[0], nome);
            assert_eq!(cella[2], amount_text(Money::from_cents(saldo)));
        }
        let registro = righe
            .iter()
            .find(|c| c[0] == "Registro fatture")
            .expect("il conto fatture");
        assert_eq!(registro[1], AccountKind::Invoice.label());
        assert_eq!(
            totali,
            vec![
                (
                    "Totale attività".to_string(),
                    amount_text(Money::from_cents(dati::ATTIVITA_2026))
                ),
                (
                    "Patrimonio netto".to_string(),
                    amount_text(Money::from_cents(dati::PATRIMONIO_2026))
                ),
            ]
        );
    }

    fn patrimonio_di_prova() -> reports::NetWorth {
        reports::NetWorth {
            assets: Money::from_units(1_030),
            liabilities: Money::from_units(20),
            net: Money::from_units(1_010),
            accounts: vec![
                (
                    "Fineco Corrente".into(),
                    AccountKind::Bank,
                    Money::from_units(1_000),
                ),
                ("Postepay".into(), AccountKind::Bank, Money::from_units(30)),
                ("Registro fatture".into(), AccountKind::Invoice, Money::ZERO),
                (
                    "Fineco Investimenti".into(),
                    AccountKind::Investment,
                    Money::from_units(500),
                ),
            ],
            investments: Money::from_units(500),
            by_kind: vec![
                (AccountKind::Bank, Money::from_units(1_030)),
                (AccountKind::Asset, Money::ZERO),
                (AccountKind::CreditCard, Money::from_units(-20)),
            ],
        }
    }

    /// Il raggruppamento delle attività è quello della cattura: conti bancari e
    /// cassa insieme, il resto in «Altre attività», il conto di investimento
    /// fuori da entrambi, e la somma delle righe è il subtotale del gruppo.
    #[test]
    fn i_gruppi_elencano_i_conti_e_il_loro_subtotale() {
        let nw = patrimonio_di_prova();
        let bancari = conti(&nw, &GRUPPI[0].1);
        assert_eq!(
            bancari,
            vec![
                ("Fineco Corrente", Money::from_units(1_000)),
                ("Postepay", Money::from_units(30))
            ]
        );
        assert_eq!(
            conti(&nw, &GRUPPI[1].1),
            vec![("Registro fatture", Money::ZERO)]
        );
        assert_eq!(somma(&nw, &GRUPPI[0].1), Money::from_units(1_030));
        assert_eq!(somma(&nw, &GRUPPI[1].1), Money::ZERO);
        // La somma dei conti elencati e il subtotale del rendiconto coincidono.
        let righe: Money = bancari.iter().map(|(_, v)| *v).sum();
        assert_eq!(righe, somma(&nw, &GRUPPI[0].1));
        // Le due sezioni coprono il totale attività.
        assert_eq!(
            somma(&nw, &GRUPPI[0].1) + somma(&nw, &GRUPPI[1].1),
            nw.assets
        );
    }
}
