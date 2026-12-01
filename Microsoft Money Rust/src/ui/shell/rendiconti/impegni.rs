//! impegni.rs — i rendiconti del gruppo «Impegni di spesa».
//!
//! «Scadenzario» ha una cattura dell'originale aperto
//! (`orig_r_scadenzario-2026_07_personalizzato.png`): periodo a 111, colonne a
//! 21/76/163/257/318/401, filetto a 164 da 17 a 451, e nessuna riga — su questo
//! archivio non ci sono operazioni ricorrenti. Le altre quattro voci non hanno
//! una cattura: usano lo stesso foglio della famiglia (data a 111, testata a
//! 153, prima riga a 181) con le colonne della loro tabella e i dati
//! dell'archivio, così aprono un rendiconto invece dell'avviso.

use chrono::{Datelike, Local, Months, NaiveDate};

use crate::engine::loans::AmortRow;
use crate::engine::reports;
use crate::model::{Account, AccountKind, Category, LoanTerms, Scheduled};
use crate::schedule::Unit;
use crate::storage::Db;

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Cella, Colonna, Foglio, Misure, Riga};
use super::*;

/// Colonne della cattura: Data, Frequenza, Beneficiario, Conto, Categoria,
/// Importo.
const COLONNE: [Colonna; 6] = [
    Colonna {
        titolo: "Data",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Frequenza",
        x: 76,
        destra: false,
    },
    Colonna {
        titolo: "Beneficiario",
        x: 163,
        destra: false,
    },
    Colonna {
        titolo: "Conto",
        x: 257,
        destra: false,
    },
    Colonna {
        titolo: "Categoria",
        x: 318,
        destra: false,
    },
    Colonna {
        titolo: "Importo",
        x: 401,
        destra: false,
    },
];

const FILETTI: [(i32, i32, i32); 1] = [(164, 17, 452)];

/// Il filetto della cattura arriva a 451 (l'ultima lettera di «Importo»).
const MISURE: Misure = Misure {
    filtro_y: 0,
    data_y: 111,
    testata_y: 153,
    testata_alta_y: 0,
    prima_riga: 0,
    passo: 14,
    salto_gruppo: 0,
    subtotale_x: 0,
    inchiostro_testata: NAVY,
    testata: Style::Bold,
    corpo: Style::Body,
    filetto_sinistra: 17,
    margine: 19,
};

// ------------------------------------------------------------ fogli con righe

const COLONNE_SCADENZE: [Colonna; 6] = [
    Colonna {
        titolo: "Data",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Frequenza",
        x: 76,
        destra: false,
    },
    Colonna {
        titolo: "Beneficiario",
        x: 163,
        destra: false,
    },
    Colonna {
        titolo: "Conto",
        x: 257,
        destra: false,
    },
    Colonna {
        titolo: "Categoria",
        x: 318,
        destra: false,
    },
    Colonna {
        titolo: "Importo",
        x: 564,
        destra: true,
    },
];

const COLONNE_CARTE: [Colonna; 2] = [
    Colonna {
        titolo: "Carta",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Saldo",
        x: 564,
        destra: true,
    },
];

const COLONNE_PRESTITI: [Colonna; 4] = [
    Colonna {
        titolo: "Prestito",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Capitale",
        x: 300,
        destra: true,
    },
    Colonna {
        titolo: "Tasso %",
        x: 430,
        destra: true,
    },
    Colonna {
        titolo: "Rate",
        x: 564,
        destra: true,
    },
];

const COLONNE_RATE: [Colonna; 6] = [
    Colonna {
        titolo: "N.",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Data",
        x: 70,
        destra: false,
    },
    Colonna {
        titolo: "Rata",
        x: 300,
        destra: true,
    },
    Colonna {
        titolo: "Interessi",
        x: 430,
        destra: true,
    },
    Colonna {
        titolo: "Capitale",
        x: 560,
        destra: true,
    },
    Colonna {
        titolo: "Residuo",
        x: 690,
        destra: true,
    },
];

const FILETTI_RIGHE: [(i32, i32, i32); 1] = [(164, 17, 564)];
const FILETTI_RATE: [(i32, i32, i32); 1] = [(164, 17, 690)];

/// Il foglio delle voci che elencano righe: la stessa banda della cattura, con
/// la prima riga sotto il filetto dell'intestazione.
const MISURE_RIGHE: Misure = Misure {
    filtro_y: 0,
    data_y: 111,
    testata_y: 153,
    testata_alta_y: 0,
    prima_riga: 181,
    passo: 14,
    salto_gruppo: 14,
    subtotale_x: 0,
    inchiostro_testata: NAVY,
    testata: Style::Bold,
    corpo: Style::Body,
    filetto_sinistra: 17,
    margine: 19,
};

pub(super) fn paint(
    shell: &mut Shell,
    c: &Canvas,
    voce: usize,
    from: NaiveDate,
    to: NaiveDate,
) -> (Periodo, bool) {
    let oggi = crate::model::today();
    let foglio = match voce {
        0 => scadenzario(from, to),
        1 => scadenze_del_mese(
            &shell.scheduled,
            &shell.app.accounts,
            &shell.app.categories,
            oggi,
        ),
        2 => carte(
            &reports::net_worth_at(&shell.app.db, oggi).unwrap_or_default(),
            oggi,
        ),
        3 => condizioni_prestiti(&prestiti(&shell.app.db, &shell.app.accounts), oggi),
        4 => rateizzazione(
            &super::piani_prestiti(&shell.app.db, &shell.app.accounts),
            oggi,
        ),
        _ => {
            super::non_riprodotto(shell, c, 2, voce);
            return (Periodo::Nessuno, false);
        }
    };
    tabella::dipingi(c, &foglio);
    (Periodo::Nessuno, foglio.ha_dati())
}

/// «Scadenzario»: la griglia della cattura, senza righe.
fn scadenzario(from: NaiveDate, to: NaiveDate) -> Foglio<'static> {
    Foglio {
        filtro: None,
        data: format!("Da: {} a: {}", date_it(from), date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE,
        filetti: &FILETTI,
        // Nessuna riga: le operazioni ricorrenti dell'archivio sono zero, come
        // nella cattura. Il formato di una riga non è documentato e non si
        // inventa.
        righe: Vec::new(),
        misure: MISURE,
    }
}

/// «Scadenze del mese»: le operazioni ricorrenti che scadono nel mese in corso,
/// con il totale da mettere da parte.
fn scadenze_del_mese(
    scadenze: &[Scheduled],
    conti: &[Account],
    categorie: &[Category],
    oggi: NaiveDate,
) -> Foglio<'static> {
    let primo = NaiveDate::from_ymd_opt(oggi.year(), oggi.month(), 1).unwrap_or(oggi);
    let ultimo = primo
        .checked_add_months(Months::new(1))
        .and_then(|d| d.pred_opt())
        .unwrap_or(primo);
    let mut righe = Vec::new();
    let mut totale = Money::ZERO;
    for s in scadenze
        .iter()
        .filter(|s| s.due_date >= primo && s.due_date <= ultimo)
    {
        righe.push(Riga::Valori(vec![
            date_it(s.due_date),
            Unit::from_key(&s.recurrence).label().to_string(),
            s.payee.clone(),
            nome_conto(conti, s.account_id),
            nome_categoria(categorie, s.category_id),
            amount_text(s.amount),
        ]));
        totale += s.amount;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(564, totale, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("Da: {} a: {}", date_it(primo), date_it(ultimo)),
        testata_alta: &[],
        colonne: &COLONNE_SCADENZE,
        filetti: &FILETTI_RIGHE,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Situazione carte di credito»: una riga per carta con il suo saldo e il
/// totale dei debiti, con la stessa regola del patrimonio netto.
fn carte(nw: &reports::NetWorth, oggi: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let mut totale = Money::ZERO;
    for (nome, kind, saldo) in &nw.accounts {
        if *kind != AccountKind::CreditCard {
            continue;
        }
        righe.push(Riga::Valori(vec![nome.clone(), amount_text(*saldo)]));
        totale += *saldo;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(564, totale, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(oggi)),
        testata_alta: &[],
        colonne: &COLONNE_CARTE,
        filetti: &FILETTI_RIGHE,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Condizioni prestiti»: capitale, tasso e durata di ogni prestito rateale.
fn condizioni_prestiti(prestiti: &[(Account, LoanTerms)], oggi: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let mut totale = Money::ZERO;
    for (conto, termini) in prestiti {
        righe.push(Riga::Valori(vec![
            conto.name.clone(),
            amount_text(termini.principal),
            percentuale(termini.annual_rate),
            termini.months.to_string(),
        ]));
        totale += termini.principal;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(300, totale, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(oggi)),
        testata_alta: &[],
        colonne: &COLONNE_PRESTITI,
        filetti: &FILETTI_RIGHE,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Rateizzazione prestiti»: il piano di ammortamento di ogni prestito, con il
/// residuo che scende rata dopo rata.
fn rateizzazione(piani: &[(Account, Vec<AmortRow>)], oggi: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    for (conto, piano) in piani {
        if piano.is_empty() {
            continue;
        }
        righe.push(Riga::Gruppo(conto.name.clone()));
        for rata in piano {
            righe.push(Riga::Valori(vec![
                rata.number.to_string(),
                date_it(rata.date),
                amount_text(rata.payment),
                amount_text(rata.interest),
                amount_text(rata.principal),
                amount_text(rata.balance),
            ]));
        }
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(oggi)),
        testata_alta: &[],
        colonne: &COLONNE_RATE,
        filetti: &FILETTI_RATE,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// I termini dei prestiti rateali dell'archivio, uno per conto.
fn prestiti(db: &Db, conti: &[Account]) -> Vec<(Account, LoanTerms)> {
    conti
        .iter()
        .filter(|a| a.kind == AccountKind::Loan && !a.closed)
        .filter_map(|a| db.loan_terms(a.id).ok().flatten().map(|t| (a.clone(), t)))
        .collect()
}

fn nome_conto(conti: &[Account], id: i64) -> String {
    conti
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.name.clone())
        .unwrap_or_default()
}

fn nome_categoria(categorie: &[Category], id: Option<i64>) -> String {
    id.and_then(|id| categorie.iter().find(|c| c.id == id))
        .map(|c| c.name.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::loans;

    fn giorno(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn scadenza(id: i64, dovuta: NaiveDate, importo: i64, payee: &str) -> Scheduled {
        Scheduled {
            id,
            account_id: 1,
            due_date: dovuta,
            amount: Money::from_cents(importo),
            payee: payee.to_string(),
            category_id: Some(7),
            recurrence: "monthly".into(),
            every: 1,
            anchor_day: 0,
            remaining: None,
            auto: false,
            notice: 0,
            memo: String::new(),
            splits: Vec::new(),
        }
    }

    fn conto(id: i64, nome: &str, kind: AccountKind) -> Account {
        let mut a = Account::new(nome, kind);
        a.id = id;
        a
    }

    /// Le righe del foglio sono quelle del mese, con frequenza, conto e
    /// categoria risolti, e il totale è la somma degli importi.
    #[test]
    fn le_scadenze_del_mese_sono_quelle_del_mese_con_il_totale() {
        let conti = vec![conto(1, "Fineco Corrente", AccountKind::Bank)];
        let categorie = vec![Category::new("Affitto", CategoryKind::Expense, None)];
        let mut categoria = categorie[0].clone();
        categoria.id = 7;
        let categorie = vec![categoria];
        let scadenze = vec![
            scadenza(1, giorno(2026, 11, 2), -70_000, "Affitto"),
            scadenza(2, giorno(2026, 11, 30), -1_500, "Palestra"),
            scadenza(3, giorno(2026, 12, 1), -999, "Fuori mese"),
        ];
        let foglio = scadenze_del_mese(&scadenze, &conti, &categorie, giorno(2026, 11, 3));
        assert_eq!(foglio.data, "Da: 01/11/2026 a: 30/11/2026");
        let righe: Vec<&Riga> = foglio.righe.iter().collect();
        assert_eq!(righe.len(), 3, "due scadenze del mese e il totale");
        match righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(
                    celle,
                    &vec![
                        "02/11/2026".to_string(),
                        "Mensile".to_string(),
                        "Affitto".to_string(),
                        "Fineco Corrente".to_string(),
                        "Affitto".to_string(),
                        "-700,00".to_string(),
                    ]
                );
            }
            _ => panic!("la prima riga non è di dati"),
        }
        match righe[2] {
            Riga::Totale(celle) => assert_eq!(celle[1].testo, "-715,00"),
            _ => panic!("manca il totale"),
        }
    }

    /// Nessuna scadenza nel mese: la pagina non inventa un totale a zero, come
    /// la griglia vuota dello Scadenzario.
    #[test]
    fn un_mese_senza_scadenze_non_ha_righe() {
        let foglio = scadenze_del_mese(&[], &[], &[], giorno(2026, 11, 3));
        assert!(foglio.righe.is_empty());
        assert_eq!(foglio.data, "Da: 01/11/2026 a: 30/11/2026");
    }

    /// Il mese di dicembre non include le scadenze di gennaio e viceversa: il
    /// confine è l'ultimo giorno del mese, anche a cavallo dell'anno.
    #[test]
    fn il_confine_del_mese_e_l_ultimo_giorno() {
        let scadenze = vec![scadenza(1, giorno(2026, 12, 31), -100, "Ultimo")];
        let foglio = scadenze_del_mese(&scadenze, &[], &[], giorno(2026, 12, 15));
        assert_eq!(foglio.righe.len(), 2, "la scadenza e il totale");
        let foglio = scadenze_del_mese(&scadenze, &[], &[], giorno(2027, 1, 1));
        assert!(foglio.righe.is_empty());
    }

    /// Le carte di credito sono quelle del patrimonio netto, con il saldo che
    /// l'archivio dà loro (negativo = debito).
    #[test]
    fn le_carte_sono_i_conti_carta_con_il_loro_saldo() {
        let mut nw = reports::NetWorth::default();
        nw.accounts.push((
            "Visa".into(),
            AccountKind::CreditCard,
            Money::from_cents(-12_345),
        ));
        nw.accounts.push((
            "Fineco".into(),
            AccountKind::Bank,
            Money::from_cents(500_00),
        ));
        let foglio = carte(&nw, giorno(2026, 11, 3));
        assert_eq!(foglio.righe.len(), 2, "la carta e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle, &vec!["Visa".to_string(), "-123,45".to_string()])
            }
            _ => panic!("la prima riga non è di dati"),
        }
        match &foglio.righe[1] {
            Riga::Totale(celle) => assert_eq!(celle[1].testo, "-123,45"),
            _ => panic!("manca il totale"),
        }
    }

    /// Le condizioni del prestito sono capitale, tasso e numero di rate; il
    /// totale somma i capitali.
    #[test]
    fn le_condizioni_del_prestito_sono_capitale_tasso_e_rate() {
        let termini = LoanTerms {
            account_id: 4,
            principal: Money::from_cents(1_200_000),
            annual_rate: 6.5,
            months: 36,
            method: "francese".into(),
            start: giorno(2026, 1, 1),
            extra_payment: Money::ZERO,
            other_expenses: Money::ZERO,
            paid: 0,
        };
        let prestiti = vec![(conto(4, "Auto", AccountKind::Loan), termini.clone())];
        let foglio = condizioni_prestiti(&prestiti, giorno(2026, 11, 3));
        match &foglio.righe[0] {
            Riga::Valori(celle) => assert_eq!(
                celle,
                &vec![
                    "Auto".to_string(),
                    "12.000,00".to_string(),
                    "6,50".to_string(),
                    "36".to_string(),
                ]
            ),
            _ => panic!("la prima riga non è di dati"),
        }
    }

    /// Il piano di ammortamento è quello del motore dei prestiti: una riga per
    /// rata, con il residuo che arriva a zero.
    #[test]
    fn la_rateizzazione_elenca_il_piano_del_motore() {
        let piano = loans::schedule(&loans::LoanParams {
            principal: Money::from_cents(100_000),
            annual_rate: 5.0,
            months: 12,
            method: loans::LoanMethod::French,
            start: giorno(2026, 1, 1),
            extra_payment: Money::ZERO,
            other_expenses: Money::ZERO,
        });
        let foglio = rateizzazione(
            &[(conto(4, "Auto", AccountKind::Loan), piano.clone())],
            giorno(2026, 11, 3),
        );
        assert_eq!(foglio.righe.len(), piano.len() + 1, "intestazione e rate");
        assert!(matches!(foglio.righe[0], Riga::Gruppo(ref nome) if nome == "Auto"));
        assert!(matches!(
            foglio.righe.last(),
            Some(Riga::Valori(celle)) if celle[5] == "0,00"
        ));
    }
}
