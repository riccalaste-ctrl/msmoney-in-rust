//! imposte.rs — i rendiconti del gruppo «Imposte».
//!
//! L'unica cattura del gruppo («Operazioni inerenti le imposte», 29/10) mostra
//! un riepilogo HTML con Tahoma 41 (37 px d'inchiostro): intervallo a 233,
//! intestazioni a 389, filetto a 428, «Totale generale» a 493, margine a 68,
//! colonne a 77/291/491/835. La misura vive nel foglio di `tabella.rs` come
//! parametro (`Misure::testata`, `Misure::corpo`, `Misure::margine`), non in
//! una seconda copia del disegno.
//!
//! Sull'archivio certificato il ramo «Imposte» non ha operazioni, né fatture né
//! prestiti: le sei voci aprono intestazioni e totale a zero, come la cattura.

use chrono::NaiveDate;

use crate::engine::investments::{self, GainRow};
use crate::engine::invoices;
use crate::engine::loans::AmortRow;
use crate::model::{Account, Category, Invoice, Party, Security, TransactionView};

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Cella, Colonna, Foglio, Misure, Riga};
use super::*;

/// La banda della cattura: il riepilogo non ha filtro, la data sta a 233 e la
/// prima riga sotto il filetto.
const MISURE: Misure = Misure {
    filtro_y: 0,
    data_y: 227,
    testata_y: 383,
    testata_alta_y: 0,
    prima_riga: 487,
    passo: 34,
    salto_gruppo: 0,
    subtotale_x: 0,
    inchiostro_testata: NAVY,
    testata: Style::SummaryBold,
    corpo: Style::Summary,
    filetto_sinistra: 68,
    margine: 68,
};

const FILETTI: [(i32, i32, i32); 1] = [(428, 68, 1224)];

const COLONNE_OPERAZIONI: [Colonna; 5] = [
    Colonna {
        titolo: "Num.",
        x: 77,
        destra: false,
    },
    Colonna {
        titolo: "Data",
        x: 291,
        destra: false,
    },
    Colonna {
        titolo: "Beneficiario",
        x: 491,
        destra: false,
    },
    Colonna {
        titolo: "Note",
        x: 835,
        destra: false,
    },
    Colonna {
        titolo: "Importo",
        x: 1224,
        destra: true,
    },
];

const COLONNE_GUADAGNI: [Colonna; 6] = [
    Colonna {
        titolo: "Data",
        x: 77,
        destra: false,
    },
    Colonna {
        titolo: "Titolo",
        x: 291,
        destra: false,
    },
    // Con Tahoma 41 «Titolo» arriva a 407 e «Quote» e' larga 124: le due
    // intestazioni si sovrapponevano con la quota della famiglia a 491.
    Colonna {
        titolo: "Quote",
        x: 560,
        destra: true,
    },
    Colonna {
        titolo: "Ricavo",
        x: 780,
        destra: true,
    },
    Colonna {
        titolo: "Costo",
        x: 960,
        destra: true,
    },
    Colonna {
        titolo: "Guadagno",
        x: 1224,
        destra: true,
    },
];

const COLONNE_INTERESSI: [Colonna; 4] = [
    Colonna {
        titolo: "Data",
        x: 77,
        destra: false,
    },
    Colonna {
        titolo: "Prestito",
        x: 291,
        destra: false,
    },
    Colonna {
        titolo: "Rata",
        x: 835,
        destra: true,
    },
    Colonna {
        titolo: "Interessi",
        x: 1224,
        destra: true,
    },
];

const COLONNE_FISCALE: [Colonna; 3] = [
    Colonna {
        titolo: "Categoria",
        x: 77,
        destra: false,
    },
    Colonna {
        titolo: "Operazioni",
        x: 835,
        destra: true,
    },
    Colonna {
        titolo: "Importo",
        x: 1224,
        destra: true,
    },
];

const COLONNE_ALIQUOTE: [Colonna; 4] = [
    Colonna {
        titolo: "Aliquota %",
        x: 77,
        destra: false,
    },
    Colonna {
        titolo: "Registro",
        x: 330,
        destra: false,
    },
    Colonna {
        titolo: "Imponibile",
        x: 835,
        destra: true,
    },
    Colonna {
        titolo: "IVA",
        x: 1224,
        destra: true,
    },
];

const COLONNE_SOGGETTI: [Colonna; 3] = [
    Colonna {
        titolo: "Soggetto",
        x: 77,
        destra: false,
    },
    Colonna {
        titolo: "Imponibile",
        x: 835,
        destra: true,
    },
    Colonna {
        titolo: "IVA",
        x: 1224,
        destra: true,
    },
];

/// La quota fiscale di un'operazione: una riga per categoria del ramo, anche
/// quando l'operazione è frazionata.
struct QuotaFiscale {
    data: NaiveDate,
    numero: String,
    beneficiario: String,
    nota: String,
    categoria: String,
    importo: Money,
}

pub(super) fn paint(
    shell: &mut Shell,
    c: &Canvas,
    voce: usize,
    from: NaiveDate,
    to: NaiveDate,
) -> Periodo {
    let fatture = shell.app.db.invoices().unwrap_or_default();
    let foglio = match voce {
        0 | 3 => {
            let quote = quote_fiscali(
                &super::transactions(shell, from, to),
                &shell.app.categories,
                from,
                to,
            );
            if voce == 0 {
                operazioni_imposte(&quote, from, to)
            } else {
                rendiconto_fiscale(&quote, from, to)
            }
        }
        1 => {
            let guadagni = investments::book(
                &shell.app.db.holdings().unwrap_or_default(),
                &shell
                    .app
                    .db
                    .investment_transactions(None)
                    .unwrap_or_default(),
            )
            .gains;
            guadagni_capitale(&guadagni, &shell.securities, from, to)
        }
        2 => interessi_prestiti(
            &super::piani_prestiti(&shell.app.db, &shell.app.accounts),
            from,
            to,
        ),
        4 => iva_per_aliquota(&fatture, from, to),
        5 => iva_per_soggetto(
            &fatture,
            &shell.app.db.parties().unwrap_or_default(),
            from,
            to,
        ),
        _ => {
            super::non_riprodotto(shell, c, 4, voce);
            return Periodo::Nessuno;
        }
    };
    tabella::dipingi(c, &foglio);
    Periodo::Intervallo
}

/// Il foglio della famiglia: nessun filtro, l'intervallo scelto, la banda della
/// cattura.
fn foglio(data: String, colonne: &'static [Colonna], righe: Vec<Riga>) -> Foglio<'static> {
    Foglio {
        filtro: None,
        data,
        testata_alta: &[],
        colonne,
        filetti: &FILETTI,
        righe,
        misure: MISURE,
    }
}

fn periodo(from: NaiveDate, to: NaiveDate) -> String {
    format!("Da: {} a: {}", date_it(from), date_it(to))
}

/// Le categorie del ramo «Imposte»: la radice e tutte le sue discendenti.
fn ramo_imposte(categorie: &[Category]) -> Vec<i64> {
    categorie
        .iter()
        .filter(|c| discende_da_imposte(c, categorie))
        .map(|c| c.id)
        .collect()
}

fn discende_da_imposte(categoria: &Category, categorie: &[Category]) -> bool {
    let mut corrente = Some(categoria);
    while let Some(c) = corrente {
        if c.name.trim().eq_ignore_ascii_case("imposte") {
            return true;
        }
        corrente = c
            .parent_id
            .and_then(|id| categorie.iter().find(|p| p.id == id));
    }
    false
}

fn nome_categoria(categorie: &[Category], id: i64) -> String {
    categorie
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.name.clone())
        .unwrap_or_default()
}

/// Le quote delle operazioni del periodo che cadono nel ramo «Imposte»: una
/// riga per categoria, anche quando l'operazione è frazionata.
fn quote_fiscali(
    transazioni: &[TransactionView],
    categorie: &[Category],
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<QuotaFiscale> {
    let ramo = ramo_imposte(categorie);
    let mut quote = Vec::new();
    for vista in transazioni
        .iter()
        .filter(|t| t.tx.date >= from && t.tx.date <= to)
    {
        if vista.splits.is_empty() {
            let Some(id) = vista.tx.category_id.filter(|id| ramo.contains(id)) else {
                continue;
            };
            quote.push(QuotaFiscale {
                data: vista.tx.date,
                numero: vista.tx.number.clone(),
                beneficiario: vista.tx.payee.clone(),
                nota: vista.tx.memo.clone(),
                categoria: nome_categoria(categorie, id),
                importo: vista.tx.amount,
            });
        } else {
            for quota in &vista.splits {
                let Some(id) = quota.category_id.filter(|id| ramo.contains(id)) else {
                    continue;
                };
                quote.push(QuotaFiscale {
                    data: vista.tx.date,
                    numero: vista.tx.number.clone(),
                    beneficiario: vista.tx.payee.clone(),
                    nota: if quota.memo.is_empty() {
                        vista.tx.memo.clone()
                    } else {
                        quota.memo.clone()
                    },
                    categoria: nome_categoria(categorie, id),
                    importo: quota.amount,
                });
            }
        }
    }
    quote.sort_by_key(|q| q.data);
    quote
}

fn totale(importo: Money, x: i32) -> Riga {
    Riga::Totale(vec![
        Cella::testo(77, "Totale generale", Style::SummaryBold, NAVY),
        Cella::importo(x, importo, Style::Summary, NAVY),
    ])
}

fn operazioni_imposte(quote: &[QuotaFiscale], from: NaiveDate, to: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let mut totale_importo = Money::ZERO;
    for q in quote {
        righe.push(Riga::Valori(vec![
            q.numero.clone(),
            date_it(q.data),
            q.beneficiario.clone(),
            q.nota.clone(),
            amount_text(q.importo),
        ]));
        totale_importo += q.importo;
    }
    righe.push(totale(totale_importo, 1224));
    foglio(periodo(from, to), &COLONNE_OPERAZIONI, righe)
}

fn rendiconto_fiscale(quote: &[QuotaFiscale], from: NaiveDate, to: NaiveDate) -> Foglio<'static> {
    let mut gruppi: Vec<(String, usize, Money)> = Vec::new();
    for q in quote {
        match gruppi.iter_mut().find(|(nome, _, _)| *nome == q.categoria) {
            Some((_, operazioni, importo)) => {
                *operazioni += 1;
                *importo += q.importo;
            }
            None => gruppi.push((q.categoria.clone(), 1, q.importo)),
        }
    }
    gruppi.sort_by(|a, b| a.0.cmp(&b.0));
    let mut righe = Vec::new();
    let mut totale_importo = Money::ZERO;
    for (nome, operazioni, importo) in &gruppi {
        righe.push(Riga::Valori(vec![
            nome.clone(),
            operazioni.to_string(),
            amount_text(*importo),
        ]));
        totale_importo += *importo;
    }
    righe.push(totale(totale_importo, 1224));
    foglio(periodo(from, to), &COLONNE_FISCALE, righe)
}

fn guadagni_capitale(
    guadagni: &[GainRow],
    titoli: &[Security],
    from: NaiveDate,
    to: NaiveDate,
) -> Foglio<'static> {
    let mut righe = Vec::new();
    let mut totale_guadagno = Money::ZERO;
    for g in guadagni.iter().filter(|g| g.date >= from && g.date <= to) {
        let simbolo = titoli
            .iter()
            .find(|t| t.id == g.security_id)
            .map(|t| t.symbol.clone())
            .unwrap_or_default();
        righe.push(Riga::Valori(vec![
            date_it(g.date),
            simbolo,
            quote_text(g.shares),
            amount_text(g.proceeds),
            amount_text(g.cost),
            amount_text(g.gain()),
        ]));
        totale_guadagno += g.gain();
    }
    righe.push(totale(totale_guadagno, 1224));
    foglio(periodo(from, to), &COLONNE_GUADAGNI, righe)
}

fn interessi_prestiti(
    piani: &[(Account, Vec<AmortRow>)],
    from: NaiveDate,
    to: NaiveDate,
) -> Foglio<'static> {
    let mut rate: Vec<(NaiveDate, String, Money, Money)> = Vec::new();
    for (conto, piano) in piani {
        for rata in piano.iter().filter(|r| r.date >= from && r.date <= to) {
            rate.push((rata.date, conto.name.clone(), rata.payment, rata.interest));
        }
    }
    rate.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut righe = Vec::new();
    let mut totale_interessi = Money::ZERO;
    for (data, conto, rata, interessi) in &rate {
        righe.push(Riga::Valori(vec![
            date_it(*data),
            conto.clone(),
            amount_text(*rata),
            amount_text(*interessi),
        ]));
        totale_interessi += *interessi;
    }
    righe.push(totale(totale_interessi, 1224));
    foglio(periodo(from, to), &COLONNE_INTERESSI, righe)
}

fn iva_per_aliquota(fatture: &[Invoice], from: NaiveDate, to: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let (mut imponibile, mut iva) = (Money::ZERO, Money::ZERO);
    for riga in invoices::vat_rows(fatture, from, to) {
        righe.push(Riga::Valori(vec![
            percentuale(riga.rate),
            if riga.sales {
                "Vendite".into()
            } else {
                "Acquisti".into()
            },
            amount_text(riga.taxable),
            amount_text(riga.vat),
        ]));
        imponibile += riga.taxable;
        iva += riga.vat;
    }
    righe.push(Riga::Totale(vec![
        Cella::testo(77, "Totale generale", Style::SummaryBold, NAVY),
        Cella::importo(835, imponibile, Style::Summary, NAVY),
        Cella::importo(1224, iva, Style::Summary, NAVY),
    ]));
    foglio(periodo(from, to), &COLONNE_ALIQUOTE, righe)
}

fn iva_per_soggetto(
    fatture: &[Invoice],
    soggetti: &[Party],
    from: NaiveDate,
    to: NaiveDate,
) -> Foglio<'static> {
    let mut per_soggetto: Vec<(String, Money, Money)> = Vec::new();
    for (party, imponibile, iva) in invoices::vat_by_party(fatture, from, to) {
        let nome = party
            .and_then(|id| soggetti.iter().find(|p| p.id == id))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Senza soggetto".to_string());
        per_soggetto.push((nome, imponibile, iva));
    }
    per_soggetto.sort_by(|a, b| a.0.cmp(&b.0));
    let mut righe = Vec::new();
    let (mut imponibile, mut iva) = (Money::ZERO, Money::ZERO);
    for (nome, imponibile_riga, iva_riga) in &per_soggetto {
        righe.push(Riga::Valori(vec![
            nome.clone(),
            amount_text(*imponibile_riga),
            amount_text(*iva_riga),
        ]));
        imponibile += *imponibile_riga;
        iva += *iva_riga;
    }
    righe.push(Riga::Totale(vec![
        Cella::testo(77, "Totale generale", Style::SummaryBold, NAVY),
        Cella::importo(835, imponibile, Style::Summary, NAVY),
        Cella::importo(1224, iva, Style::Summary, NAVY),
    ]));
    foglio(periodo(from, to), &COLONNE_SOGGETTI, righe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        AccountKind, CategoryKind, InvoiceKind, InvoiceLine, SplitLine, Transaction,
    };

    fn giorno(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn categoria(id: i64, nome: &str, parent: Option<i64>) -> Category {
        Category {
            id,
            name: nome.into(),
            kind: CategoryKind::Expense,
            parent_id: parent,
            vat_rate: 0.0,
        }
    }

    /// Le categorie dell'archivio: il ramo Imposte sotto la radice delle spese,
    /// con una categoria fuori ramo.
    fn categorie() -> Vec<Category> {
        vec![
            categoria(1, "Spesa", None),
            categoria(2, "Imposte", Some(1)),
            categoria(3, "Imposte comunali", Some(2)),
            categoria(4, "Affitto", Some(1)),
        ]
    }

    fn transazione(
        id: i64,
        numero: &str,
        data: NaiveDate,
        importo: i64,
        categoria_id: Option<i64>,
        payee: &str,
    ) -> TransactionView {
        let mut tx = Transaction::new(1, data, Money::from_cents(importo));
        tx.id = id;
        tx.number = numero.into();
        tx.payee = payee.into();
        tx.category_id = categoria_id;
        tx.memo = "nota".into();
        TransactionView {
            tx,
            account_name: "Fineco Corrente".into(),
            category_name: String::new(),
            transfer_name: String::new(),
            running_balance: Money::ZERO,
            splits: Vec::new(),
        }
    }

    fn con_frazionamento(mut view: TransactionView, quote: &[(i64, i64)]) -> TransactionView {
        view.splits = quote
            .iter()
            .enumerate()
            .map(|(i, (categoria, importo))| SplitLine {
                id: i as i64 + 1,
                transaction_id: view.tx.id,
                category_id: Some(*categoria),
                amount: Money::from_cents(*importo),
                memo: String::new(),
            })
            .collect();
        view
    }

    /// Solo le operazioni del ramo entrano nel rendiconto, comprese le quote
    /// fiscali di un'operazione frazionata; quelle fuori periodo restano fuori.
    #[test]
    fn le_operazioni_fiscali_sono_solo_il_ramo_imposte() {
        let transazioni = vec![
            transazione(
                7,
                "IMU 2026",
                giorno(2026, 6, 16),
                -12_345,
                Some(3),
                "Comune di Milano",
            ),
            transazione(8, "", giorno(2026, 7, 1), -50_000, Some(4), "Proprietario"),
            con_frazionamento(
                transazione(9, "", giorno(2026, 8, 1), -10_000, None, "Comune"),
                &[(3, -4_000), (4, -6_000)],
            ),
            transazione(
                10,
                "",
                giorno(2027, 1, 5),
                -99_999,
                Some(3),
                "Fuori periodo",
            ),
        ];
        let quote = quote_fiscali(
            &transazioni,
            &categorie(),
            giorno(2026, 1, 1),
            giorno(2026, 12, 31),
        );
        assert_eq!(quote.len(), 2, "l'IMU e la quota fiscale del frazionamento");
        assert_eq!(quote[0].numero, "IMU 2026");
        assert_eq!(quote[0].beneficiario, "Comune di Milano");
        assert_eq!(quote[0].categoria, "Imposte comunali");
        assert_eq!(quote[0].importo, Money::from_cents(-12_345));
        assert_eq!(quote[1].importo, Money::from_cents(-4_000));

        let foglio = operazioni_imposte(&quote, giorno(2026, 1, 1), giorno(2026, 12, 31));
        assert_eq!(foglio.data, "Da: 01/01/2026 a: 31/12/2026");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "IMU 2026");
                assert_eq!(celle[1], "16/06/2026");
                assert_eq!(celle[3], "nota");
                assert_eq!(celle[4], "-123,45");
            }
            _ => panic!("la prima riga non è di dati"),
        }
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => assert_eq!(celle[1].testo, "-163,45"),
            _ => panic!("manca il totale generale"),
        }
    }

    /// Il rendiconto fiscale raggruppa le stesse quote per categoria, con il
    /// numero di operazioni.
    #[test]
    fn il_rendiconto_fiscale_raggruppa_per_categoria() {
        let transazioni = vec![
            transazione(7, "", giorno(2026, 6, 16), -12_345, Some(3), "Comune"),
            con_frazionamento(
                transazione(9, "", giorno(2026, 8, 1), -10_000, None, "Comune"),
                &[(3, -4_000), (4, -6_000)],
            ),
        ];
        let quote = quote_fiscali(
            &transazioni,
            &categorie(),
            giorno(2026, 1, 1),
            giorno(2026, 12, 31),
        );
        let foglio = rendiconto_fiscale(&quote, giorno(2026, 1, 1), giorno(2026, 12, 31));
        assert_eq!(foglio.righe.len(), 2, "una categoria e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "Imposte comunali");
                assert_eq!(celle[1], "2");
                assert_eq!(celle[2], "-163,45");
            }
            _ => panic!("la riga della categoria non è di dati"),
        }
    }

    /// I guadagni da capitale sono quelli realizzati nel periodo, con il titolo
    /// risolto.
    #[test]
    fn i_guadagni_da_capitale_sono_quelli_del_periodo() {
        let titoli = vec![Security {
            id: 9,
            symbol: "MSFT".into(),
            name: "Microsoft".into(),
            kind: "Azione".into(),
            price: Price::ZERO,
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        }];
        let guadagni = vec![
            GainRow {
                date: giorno(2026, 3, 1),
                account_id: 1,
                security_id: 9,
                shares: 10.0,
                proceeds: Money::from_cents(60_000),
                cost: Money::from_cents(55_000),
            },
            GainRow {
                date: giorno(2027, 1, 2),
                account_id: 1,
                security_id: 9,
                shares: 1.0,
                proceeds: Money::from_cents(99_999),
                cost: Money::ZERO,
            },
        ];
        let foglio =
            guadagni_capitale(&guadagni, &titoli, giorno(2026, 1, 1), giorno(2026, 12, 31));
        assert_eq!(foglio.righe.len(), 2, "la vendita e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "01/03/2026");
                assert_eq!(celle[1], "MSFT");
                assert_eq!(celle[2], "10");
                assert_eq!(celle[3], "600,00");
                assert_eq!(celle[4], "550,00");
                assert_eq!(celle[5], "50,00");
            }
            _ => panic!("la riga della vendita non è di dati"),
        }
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => assert_eq!(celle[1].testo, "50,00"),
            _ => panic!("manca il totale"),
        }
    }

    /// Gli interessi sono le quote interessi delle rate scadute nel periodo.
    #[test]
    fn gli_interessi_dei_prestiti_sono_quelli_del_periodo() {
        let piano = vec![
            AmortRow {
                number: 1,
                date: giorno(2026, 1, 1),
                payment: Money::from_cents(100_000),
                expenses: Money::ZERO,
                interest: Money::from_cents(5_000),
                principal: Money::from_cents(95_000),
                balance: Money::from_cents(905_000),
            },
            AmortRow {
                number: 2,
                date: giorno(2026, 2, 1),
                payment: Money::from_cents(100_000),
                expenses: Money::ZERO,
                interest: Money::from_cents(4_000),
                principal: Money::from_cents(96_000),
                balance: Money::from_cents(809_000),
            },
            AmortRow {
                number: 13,
                date: giorno(2027, 1, 1),
                payment: Money::from_cents(100_000),
                expenses: Money::ZERO,
                interest: Money::from_cents(9_999),
                principal: Money::from_cents(90_001),
                balance: Money::ZERO,
            },
        ];
        let mut conto = Account::new("Auto", AccountKind::Loan);
        conto.id = 4;
        let foglio =
            interessi_prestiti(&[(conto, piano)], giorno(2026, 1, 1), giorno(2026, 12, 31));
        assert_eq!(foglio.righe.len(), 3, "due rate e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "01/01/2026");
                assert_eq!(celle[1], "Auto");
                assert_eq!(celle[2], "1.000,00");
                assert_eq!(celle[3], "50,00");
            }
            _ => panic!("la riga della rata non è di dati"),
        }
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => assert_eq!(celle[1].testo, "90,00"),
            _ => panic!("manca il totale"),
        }
    }

    /// L'IVA per aliquota ha una riga per aliquota e registro, con le note di
    /// credito che stornano.
    #[test]
    fn l_iva_per_aliquota_separa_vendite_e_acquisti() {
        let mut vendita = Invoice::new(InvoiceKind::Sale, Some(1), giorno(2026, 3, 10));
        vendita.lines = vec![InvoiceLine::new(
            "Consulenza",
            1.0,
            Money::from_cents(100_000),
            22.0,
        )];
        let mut nota = Invoice::new(InvoiceKind::SaleCredit, Some(1), giorno(2026, 3, 20));
        nota.lines = vec![InvoiceLine::new(
            "Reso",
            1.0,
            Money::from_cents(20_000),
            22.0,
        )];
        let mut acquisto = Invoice::new(InvoiceKind::Purchase, Some(2), giorno(2026, 4, 2));
        acquisto.lines = vec![InvoiceLine::new(
            "Carta",
            1.0,
            Money::from_cents(50_000),
            10.0,
        )];
        let fatture = vec![vendita, nota, acquisto];
        let foglio = iva_per_aliquota(&fatture, giorno(2026, 1, 1), giorno(2026, 12, 31));
        assert_eq!(foglio.righe.len(), 3, "due aliquote e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "10,00");
                assert_eq!(celle[1], "Acquisti");
                assert_eq!(celle[2], "500,00");
                assert_eq!(celle[3], "50,00");
            }
            _ => panic!("la riga dell'aliquota non è di dati"),
        }
        match &foglio.righe[1] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "22,00");
                assert_eq!(celle[1], "Vendite");
                assert_eq!(celle[2], "800,00");
                assert_eq!(celle[3], "176,00");
            }
            _ => panic!("la seconda aliquota non è di dati"),
        }
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => {
                assert_eq!(celle[1].testo, "1.300,00");
                assert_eq!(celle[2].testo, "226,00");
            }
            _ => panic!("manca il totale"),
        }
    }

    /// L'IVA per soggetto somma per cliente o fornitore e risolve il nome.
    #[test]
    fn l_iva_per_soggetto_somma_per_cliente_o_fornitore() {
        let mut alfa = Party::new("Alfa Srl");
        alfa.id = 1;
        let mut beta = Party::new("Beta Spa");
        beta.id = 2;
        let mut vendita = Invoice::new(InvoiceKind::Sale, Some(1), giorno(2026, 3, 10));
        vendita.lines = vec![InvoiceLine::new(
            "Consulenza",
            1.0,
            Money::from_cents(100_000),
            22.0,
        )];
        let mut acquisto = Invoice::new(InvoiceKind::Purchase, Some(2), giorno(2026, 4, 2));
        acquisto.lines = vec![InvoiceLine::new(
            "Carta",
            1.0,
            Money::from_cents(50_000),
            22.0,
        )];
        let foglio = iva_per_soggetto(
            &[vendita, acquisto],
            &[alfa, beta],
            giorno(2026, 1, 1),
            giorno(2026, 12, 31),
        );
        assert_eq!(foglio.righe.len(), 3, "due soggetti e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "Alfa Srl");
                assert_eq!(celle[1], "1.000,00");
                assert_eq!(celle[2], "220,00");
            }
            _ => panic!("la riga del soggetto non è di dati"),
        }
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => {
                assert_eq!(celle[1].testo, "1.500,00");
                assert_eq!(celle[2].testo, "330,00");
            }
            _ => panic!("manca il totale"),
        }
    }

    /// Un archivio senza imposte, fatture o prestiti mostra il totale a zero e
    /// nessuna riga di dati: non si inventano valori.
    #[test]
    fn senza_dati_resta_il_solo_totale_a_zero() {
        let quote: Vec<QuotaFiscale> = Vec::new();
        let fogli = [
            operazioni_imposte(&quote, giorno(2026, 1, 1), giorno(2026, 12, 31)),
            rendiconto_fiscale(&quote, giorno(2026, 1, 1), giorno(2026, 12, 31)),
            guadagni_capitale(&[], &[], giorno(2026, 1, 1), giorno(2026, 12, 31)),
            interessi_prestiti(&[], giorno(2026, 1, 1), giorno(2026, 12, 31)),
            iva_per_aliquota(&[], giorno(2026, 1, 1), giorno(2026, 12, 31)),
            iva_per_soggetto(&[], &[], giorno(2026, 1, 1), giorno(2026, 12, 31)),
        ];
        for foglio in &fogli {
            assert_eq!(foglio.righe.len(), 1, "solo il totale generale");
            match &foglio.righe[0] {
                Riga::Totale(celle) => assert_eq!(celle[0].testo, "Totale generale"),
                _ => panic!("manca il totale generale"),
            }
        }
    }
}
