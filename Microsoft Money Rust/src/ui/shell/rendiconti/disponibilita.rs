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
//! «Patrimonio netto nel tempo» è un grafico a dodici colonne e «Dettagli
//! conto» non ha una cattura valida: restano pagine dichiaratamente non
//! riprodotte, non fogli inventati.

use chrono::NaiveDate;

use crate::engine::reports;
use crate::model::AccountKind;

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Cella, Colonna, Foglio, Misure, Riga};
use super::*;

/// I due gruppi della sezione «Attività», nell'ordine della cattura.
const GRUPPI: [(&str, [AccountKind; 2]); 2] = [
    ("Conti bancari e cassa", [AccountKind::Bank, AccountKind::Cash]),
    ("Altre attività", [AccountKind::Asset, AccountKind::Invoice]),
];

const COLONNE: [Colonna; 2] = [
    Colonna { titolo: "Attività", x: 21, destra: false },
    Colonna { titolo: "Totale", x: 258, destra: true },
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
};

/// Disegna il rendiconto della voce `voce`; questi rendiconti non mostrano
/// nessun controllo nella barra in fondo.
pub(super) fn paint(shell: &mut Shell, c: &Canvas, voce: usize, _from: NaiveDate, to: NaiveDate) -> Periodo {
    match voce {
        // «Patrimonio netto» e «Saldo conti» sono lo stesso foglio.
        0 | 2 => tabella::dipingi(c, &patrimonio(shell, to)),
        _ => super::non_riprodotto(shell, c, 1, voce),
    }
    Periodo::Nessuno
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

fn patrimonio(shell: &Shell, to: NaiveDate) -> Foglio<'static> {
    let nw = reports::net_worth_at(&shell.app.db, to).unwrap_or_default();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn patrimonio_di_prova() -> reports::NetWorth {
        reports::NetWorth {
            assets: Money::from_units(1_030),
            liabilities: Money::from_units(20),
            net: Money::from_units(1_010),
            accounts: vec![
                ("Fineco Corrente".into(), AccountKind::Bank, Money::from_units(1_000)),
                ("Postepay".into(), AccountKind::Bank, Money::from_units(30)),
                ("Registro fatture".into(), AccountKind::Invoice, Money::ZERO),
                ("Fineco Investimenti".into(), AccountKind::Investment, Money::from_units(500)),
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
        assert_eq!(bancari, vec![("Fineco Corrente", Money::from_units(1_000)), ("Postepay", Money::from_units(30))]);
        assert_eq!(conti(&nw, &GRUPPI[1].1), vec![("Registro fatture", Money::ZERO)]);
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
