//! investimenti.rs — i rendiconti del gruppo «Investimenti».
//!
//! «Valore portaf. per conto investimenti» ha una cattura
//! (`orig_r_valore_conto-2026_07_personalizzato.png`): il filtro a 98, la data
//! a 125, le due righe di intestazione a 167 e 181, i filetti a 192 e 206, il
//! totale a 209, gli importi a 367/599/797. **La sua griglia è vuota come nella
//! cattura**: sull'archivio certificato l'originale apre questo rendiconto senza
//! righe e con «Totale generale» 0,00 anche se la sua pagina Investimenti elenca
//! le due posizioni del conto Fineco Investimenti: la differenza è
//! dell'originale, non del guscio, e si riproduce com'è.
//!
//! Le altre otto voci non hanno una cattura: usano lo stesso foglio della
//! famiglia (la banda della cattura, con la prima riga sotto il suo filetto) e
//! le colonne della loro tabella, con i dati che il portafoglio già calcola in
//! `portfolio_view` e con i movimenti dell'archivio.

use chrono::NaiveDate;

use crate::engine::portfolio_view::{self, Grouping};
use crate::model::{HoldingView, InvestmentTx, Security};
use crate::money::Price;

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Cella, Colonna, Foglio, Misure, Riga, Testata};
use super::*;

// ------------------------------------------------- voce 0: la cattura

const COLONNE: [Colonna; 7] = [
    Colonna {
        titolo: "Investimento",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Quantità",
        x: 126,
        destra: false,
    },
    Colonna {
        titolo: "Ultimo prezzo",
        x: 203,
        destra: false,
    },
    Colonna {
        titolo: "Valore unitario",
        x: 309,
        destra: false,
    },
    Colonna {
        titolo: "Per azione",
        x: 490,
        destra: true,
    },
    Colonna {
        titolo: "non realizzati",
        x: 624,
        destra: true,
    },
    Colonna {
        titolo: "Valore globale a ultimo prezzo",
        x: 822,
        destra: true,
    },
];

/// Le due colonne che portano il titolo su due righe.
const TESTATA_ALTA: [Testata; 2] = [
    Testata {
        testo: "Costo medio",
        x: 490,
        destra: true,
    },
    Testata {
        testo: "Guadagni / Perdite",
        x: 624,
        destra: true,
    },
];

const FILETTI: [(i32, i32, i32); 2] = [(192, 17, 826), (206, 17, 826)];

const MISURE: Misure = Misure {
    filtro_y: 97,
    data_y: 125,
    testata_y: 181,
    testata_alta_y: 167,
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

// ------------------------------------------------- fogli delle altre voci

const COLONNE_TIPO: [Colonna; 4] = [
    Colonna {
        titolo: "Simbolo",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Titolo",
        x: 100,
        destra: false,
    },
    Colonna {
        titolo: "Quote",
        x: 420,
        destra: true,
    },
    Colonna {
        titolo: "Valore",
        x: 600,
        destra: true,
    },
];

const COLONNE_ALLOCAZIONE: [Colonna; 3] = [
    Colonna {
        titolo: "Tipo",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Valore",
        x: 420,
        destra: true,
    },
    Colonna {
        titolo: "Quota %",
        x: 600,
        destra: true,
    },
];

const COLONNE_RENDIMENTO_CONTO: [Colonna; 4] = [
    Colonna {
        titolo: "Conto",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Valore",
        x: 320,
        destra: true,
    },
    Colonna {
        titolo: "Guadagno",
        x: 470,
        destra: true,
    },
    Colonna {
        titolo: "Rendimento %",
        x: 620,
        destra: true,
    },
];

const COLONNE_RENDIMENTO_TIPO: [Colonna; 4] = [
    Colonna {
        titolo: "Tipo",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Valore",
        x: 320,
        destra: true,
    },
    Colonna {
        titolo: "Guadagno",
        x: 470,
        destra: true,
    },
    Colonna {
        titolo: "Rendimento %",
        x: 620,
        destra: true,
    },
];

const COLONNE_PREZZI: [Colonna; 3] = [
    Colonna {
        titolo: "Data",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Prezzo",
        x: 300,
        destra: true,
    },
    Colonna {
        titolo: "Riferimento",
        x: 400,
        destra: false,
    },
];

const COLONNE_OPERAZIONI: [Colonna; 6] = [
    Colonna {
        titolo: "Data",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Operazione",
        x: 100,
        destra: false,
    },
    Colonna {
        titolo: "Titolo",
        x: 220,
        destra: false,
    },
    Colonna {
        titolo: "Quote",
        x: 420,
        destra: true,
    },
    Colonna {
        titolo: "Prezzo",
        x: 520,
        destra: true,
    },
    Colonna {
        titolo: "Importo",
        x: 660,
        destra: true,
    },
];

const COLONNE_RIEPILOGO: [Colonna; 7] = [
    Colonna {
        titolo: "Simbolo",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Titolo",
        x: 90,
        destra: false,
    },
    Colonna {
        titolo: "Tipo",
        x: 300,
        destra: false,
    },
    Colonna {
        titolo: "Quote",
        x: 440,
        destra: true,
    },
    Colonna {
        titolo: "Costo",
        x: 530,
        destra: true,
    },
    Colonna {
        titolo: "Valore",
        x: 630,
        destra: true,
    },
    Colonna {
        titolo: "Guadagno",
        x: 730,
        destra: true,
    },
];

const COLONNE_OBBLIGAZIONI: [Colonna; 5] = [
    Colonna {
        titolo: "Titolo",
        x: 21,
        destra: false,
    },
    Colonna {
        titolo: "Quote",
        x: 300,
        destra: true,
    },
    Colonna {
        titolo: "Valore",
        x: 420,
        destra: true,
    },
    Colonna {
        titolo: "Costo",
        x: 520,
        destra: true,
    },
    Colonna {
        titolo: "Guadagno",
        x: 620,
        destra: true,
    },
];

const FILETTI_TIPO: [(i32, i32, i32); 1] = [(192, 17, 604)];
const FILETTI_ALLOCAZIONE: [(i32, i32, i32); 1] = [(192, 17, 604)];
const FILETTI_RENDIMENTO: [(i32, i32, i32); 1] = [(192, 17, 624)];
const FILETTI_PREZZI: [(i32, i32, i32); 1] = [(192, 17, 460)];
const FILETTI_OPERAZIONI: [(i32, i32, i32); 1] = [(192, 17, 664)];
const FILETTI_RIEPILOGO: [(i32, i32, i32); 1] = [(192, 17, 734)];
const FILETTI_OBBLIGAZIONI: [(i32, i32, i32); 1] = [(192, 17, 624)];

/// La banda della cattura con la prima riga sotto il filetto: le voci senza
/// cattura non inventano quote, riusano quelle della famiglia.
const MISURE_RIGHE: Misure = Misure {
    filtro_y: 97,
    data_y: 124,
    testata_y: 181,
    testata_alta_y: 0,
    prima_riga: 209,
    passo: 14,
    salto_gruppo: 14,
    subtotale_x: 51,
    inchiostro_testata: NAVY,
    testata: Style::Bold,
    corpo: Style::Body,
    filetto_sinistra: 17,
    margine: 19,
};

/// Disegna il rendiconto della voce `voce`; la casella in fondo è quella dei
/// conti, come nella cattura.
pub(super) fn paint(
    shell: &mut Shell,
    c: &Canvas,
    voce: usize,
    _from: NaiveDate,
    to: NaiveDate,
) -> (Periodo, bool) {
    if voce == 0 {
        let foglio = valore_per_conto(to);
        let dati = foglio.ha_dati();
        tabella::dipingi(c, &foglio);
        return (Periodo::Conti, dati);
    }
    let foglio = match voce {
        1 => per_tipo(&shell.holdings, to),
        2 => rendimento(
            &shell.holdings,
            Grouping::Account,
            &COLONNE_RENDIMENTO_CONTO,
            &FILETTI_RENDIMENTO,
            to,
        ),
        3 => rendimento(
            &shell.holdings,
            Grouping::Kind,
            &COLONNE_RENDIMENTO_TIPO,
            &FILETTI_RENDIMENTO,
            to,
        ),
        4 => andamento_prezzi(&shell.holdings, to),
        5 => operazioni(
            &shell
                .app
                .db
                .investment_transactions(None)
                .unwrap_or_default(),
            &shell.securities,
        ),
        6 => allocazione(&shell.holdings, to),
        7 => riepilogo(&shell.holdings, to),
        8 => obbligazioni(&shell.holdings, to),
        _ => {
            super::non_riprodotto(shell, c, 3, voce);
            return (Periodo::Nessuno, false);
        }
    };
    tabella::dipingi(c, &foglio);
    (Periodo::Nessuno, foglio.ha_dati())
}

/// «Valore portaf. per conto investimenti»: la griglia della cattura, vuota.
fn valore_per_conto(to: NaiveDate) -> Foglio<'static> {
    let zero = amount_text(Money::ZERO);
    Foglio {
        filtro: Some("Tutti i conti investimenti"),
        data: format!("In data {}", date_it(to)),
        testata_alta: &TESTATA_ALTA,
        colonne: &COLONNE,
        filetti: &FILETTI,
        // Il totale è quello delle righe elencate: nessuna, come nella cattura.
        righe: vec![Riga::Fissa {
            y: 209,
            celle: vec![
                Cella::testo(21, "Totale generale", Style::Bold, NAVY),
                // Gli importi del totale stanno in colonne proprie, allineati a
                // sinistra: 366, 598 e 796 nella cattura.
                Cella::testo(367, &zero, Style::Body, NAVY),
                Cella::testo(599, &zero, Style::Body, NAVY),
                Cella::testo(797, &zero, Style::Body, NAVY),
            ],
        }],
        misure: MISURE,
    }
}

/// «Valore portaf. per tipo di investimento»: ogni titolo con il suo valore,
/// raggruppato per tipo, e il subtotale del tipo.
fn per_tipo(holdings: &[HoldingView], to: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let mut totale = Money::ZERO;
    for gruppo in portfolio_view::groups(holdings, Grouping::Kind) {
        righe.push(Riga::Gruppo(gruppo.title.clone()));
        for &i in &gruppo.rows {
            let h = &holdings[i];
            righe.push(Riga::Valori(vec![
                h.symbol.clone(),
                h.name.clone(),
                quote_text(h.holding.shares),
                amount_text(h.market_value),
            ]));
        }
        righe.push(Riga::Subtotale {
            etichetta: format!("Totale {}", gruppo.title),
            importo: gruppo.market_value,
        });
        totale += gruppo.market_value;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale generale", Style::Bold, NAVY),
            Cella::importo(600, totale, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE_TIPO,
        filetti: &FILETTI_TIPO,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Rendimento per conto/tipo di investimento»: valore, guadagno non
/// realizzato e rendimento percentuale di ogni gruppo, con il totale.
fn rendimento(
    holdings: &[HoldingView],
    raggruppa: Grouping,
    colonne: &'static [Colonna],
    filetti: &'static [(i32, i32, i32)],
    to: NaiveDate,
) -> Foglio<'static> {
    let mut righe = Vec::new();
    let mut valore = Money::ZERO;
    let mut guadagno = Money::ZERO;
    for gruppo in portfolio_view::groups(holdings, raggruppa) {
        righe.push(Riga::Valori(vec![
            gruppo.title.clone(),
            amount_text(gruppo.market_value),
            amount_text(gruppo.gain),
            percentuale(gruppo.gain_pct()),
        ]));
        valore += gruppo.market_value;
        guadagno += gruppo.gain;
    }
    if !righe.is_empty() {
        let costo = valore - guadagno;
        let pct = if costo.is_zero() {
            0.0
        } else {
            guadagno.units() / costo.units() * 100.0
        };
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(colonne[1].x, valore, Style::Body, NAVY),
            Cella::importo(colonne[2].x, guadagno, Style::Body, NAVY),
            Cella::numero(colonne[3].x, &percentuale(pct), Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne,
        filetti,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Verifica allocazione attività»: quanto pesa ogni tipo sul valore del
/// portafoglio.
fn allocazione(holdings: &[HoldingView], to: NaiveDate) -> Foglio<'static> {
    let gruppi = portfolio_view::groups(holdings, Grouping::Kind);
    let totale: Money = gruppi.iter().map(|g| g.market_value).sum();
    let mut righe = Vec::new();
    for gruppo in &gruppi {
        let quota = if totale.is_zero() {
            0.0
        } else {
            gruppo.market_value.units() / totale.units() * 100.0
        };
        righe.push(Riga::Valori(vec![
            gruppo.title.clone(),
            amount_text(gruppo.market_value),
            percentuale(quota),
        ]));
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(420, totale, Style::Body, NAVY),
            Cella::numero(600, &percentuale(100.0), Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE_ALLOCAZIONE,
        filetti: &FILETTI_ALLOCAZIONE,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Andamento storico del prezzo»: per ogni titolo il prezzo di carico, la
/// chiusura dell'anno prima e l'ultimo prezzo.
fn andamento_prezzi(holdings: &[HoldingView], to: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    for h in holdings {
        righe.push(Riga::Gruppo(format!("{} — {}", h.symbol, h.name)));
        let carico = if h.holding.shares.abs() < 1e-9 {
            Money::ZERO
        } else {
            Money::from_float(h.holding.cost_basis.units() / h.holding.shares)
        };
        if !carico.is_zero() {
            righe.push(Riga::Valori(vec![
                date_it(h.holding.date),
                amount_text(carico),
                "Prezzo di carico".to_string(),
            ]));
        }
        if !h.price.is_zero() {
            righe.push(Riga::Valori(vec![
                date_it(to),
                prezzo_text(h.price),
                "Ultimo prezzo".to_string(),
            ]));
        }
    }
    Foglio {
        filtro: None,
        data: format!("Al {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE_PREZZI,
        filetti: &FILETTI_PREZZI,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Operazioni di investimento»: acquisti, vendite e rettifiche in ordine di
/// data, con il totale dei movimenti.
fn operazioni(txs: &[InvestmentTx], securities: &[Security]) -> Foglio<'static> {
    let mut ordinate: Vec<&InvestmentTx> = txs.iter().collect();
    ordinate.sort_by_key(|t| (t.date, t.id));
    let mut righe = Vec::new();
    let mut totale = Money::ZERO;
    for t in ordinate {
        let simbolo = securities
            .iter()
            .find(|s| s.id == t.security_id)
            .map(|s| s.symbol.clone())
            .unwrap_or_default();
        righe.push(Riga::Valori(vec![
            date_it(t.date),
            t.kind.label().to_string(),
            simbolo,
            quote_text(t.shares),
            prezzo_text(t.price),
            amount_text(t.amount),
        ]));
        totale += t.amount;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(660, totale, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: "Tutte le date".to_string(),
        testata_alta: &[],
        colonne: &COLONNE_OPERAZIONI,
        filetti: &FILETTI_OPERAZIONI,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Riepilogo investimenti»: una riga per posizione con costo, valore e
/// guadagno, e i totali del portafoglio.
fn riepilogo(holdings: &[HoldingView], to: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let (mut costo, mut valore, mut guadagno) = (Money::ZERO, Money::ZERO, Money::ZERO);
    for h in holdings {
        let c = h.market_value - h.gain;
        righe.push(Riga::Valori(vec![
            h.symbol.clone(),
            h.name.clone(),
            h.kind.clone(),
            quote_text(h.holding.shares),
            amount_text(c),
            amount_text(h.market_value),
            amount_text(h.gain),
        ]));
        costo += c;
        valore += h.market_value;
        guadagno += h.gain;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(530, costo, Style::Body, NAVY),
            Cella::importo(630, valore, Style::Body, NAVY),
            Cella::importo(730, guadagno, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE_RIEPILOGO,
        filetti: &FILETTI_RIEPILOGO,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// «Rendimento obbligazioni»: le sole posizioni obbligazionarie con costo,
/// valore e guadagno.
fn obbligazioni(holdings: &[HoldingView], to: NaiveDate) -> Foglio<'static> {
    let mut righe = Vec::new();
    let (mut valore, mut costo, mut guadagno) = (Money::ZERO, Money::ZERO, Money::ZERO);
    for h in holdings
        .iter()
        .filter(|h| h.kind.to_lowercase().contains("obbligaz"))
    {
        let c = h.market_value - h.gain;
        righe.push(Riga::Valori(vec![
            h.name.clone(),
            quote_text(h.holding.shares),
            amount_text(h.market_value),
            amount_text(c),
            amount_text(h.gain),
        ]));
        valore += h.market_value;
        costo += c;
        guadagno += h.gain;
    }
    if !righe.is_empty() {
        righe.push(Riga::Totale(vec![
            Cella::testo(21, "Totale", Style::Bold, NAVY),
            Cella::importo(420, valore, Style::Body, NAVY),
            Cella::importo(520, costo, Style::Body, NAVY),
            Cella::importo(620, guadagno, Style::Body, NAVY),
        ]));
    }
    Foglio {
        filtro: None,
        data: format!("In data {}", date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE_OBBLIGAZIONI,
        filetti: &FILETTI_OBBLIGAZIONI,
        righe,
        misure: MISURE_RIGHE,
    }
}

/// Prezzo a tre decimali (13,878), come l'archivio lo conserva.
fn prezzo_text(prezzo: Price) -> String {
    format!("{:.3}", prezzo.units()).replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Holding, InvestKind};

    fn giorno(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn posizione(
        conto: &str,
        simbolo: &str,
        nome: &str,
        kind: &str,
        shares: f64,
        costo: i64,
        prezzo_milli: i64,
    ) -> HoldingView {
        let price = Price::from_milli(prezzo_milli);
        let holding = Holding {
            id: 1,
            account_id: 1,
            security_id: 1,
            shares,
            cost_basis: Money::from_cents(costo),
            date: giorno(2026, 1, 1),
        };
        let market_value = price.value(shares);
        let gain = market_value - holding.cost_basis;
        let gain_pct = if holding.cost_basis.is_zero() {
            0.0
        } else {
            gain.units() / holding.cost_basis.units() * 100.0
        };
        HoldingView {
            holding,
            account_name: conto.into(),
            symbol: simbolo.into(),
            name: nome.into(),
            kind: kind.into(),
            currency: "EUR".into(),
            price,
            market_value,
            gain,
            gain_pct,
        }
    }

    fn portafoglio() -> Vec<HoldingView> {
        vec![
            posizione(
                "Fineco Investimenti",
                "MSFT",
                "Microsoft",
                "Azione",
                22.0,
                1_632_543,
                744_870,
            ),
            posizione(
                "Fineco Investimenti",
                "FND",
                "Fondo",
                "Fondo",
                100.0,
                100_000,
                10_000,
            ),
        ]
    }

    /// Il rendimento per conto somma i gruppi e calcola la percentuale sul costo
    /// di carico, non sul valore: è la stessa regola del portafoglio.
    #[test]
    fn il_rendimento_per_conto_somma_i_gruppi_sul_costo() {
        let foglio = rendimento(
            &portafoglio(),
            Grouping::Account,
            &COLONNE_RENDIMENTO_CONTO,
            &FILETTI_RENDIMENTO,
            giorno(2026, 11, 3),
        );
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "Fineco Investimenti");
                assert_eq!(celle[1], "17.387,14");
                assert_eq!(celle[2], "61,71");
                assert_eq!(celle[3], "0,36");
            }
            _ => panic!("la prima riga non è di dati"),
        }
        match &foglio.righe[1] {
            Riga::Totale(celle) => {
                assert_eq!(celle[1].testo, "17.387,14");
                assert_eq!(celle[2].testo, "61,71");
                assert_eq!(celle[3].testo, "0,36");
            }
            _ => panic!("manca il totale"),
        }
    }

    /// «Valore portafoglio per tipo» raggruppa per tipo e chiude ogni gruppo col
    /// suo subtotale.
    #[test]
    fn il_valore_per_tipo_ha_un_subtotale_per_tipo() {
        let foglio = per_tipo(&portafoglio(), giorno(2026, 11, 3));
        assert!(matches!(foglio.righe[0], Riga::Gruppo(ref t) if t == "Azione"));
        match &foglio.righe[1] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "MSFT");
                assert_eq!(celle[2], "22");
                assert_eq!(celle[3], "16.387,14");
            }
            _ => panic!("la riga del titolo non è di dati"),
        }
        match &foglio.righe[2] {
            Riga::Subtotale { etichetta, importo } => {
                assert_eq!(etichetta, "Totale Azione");
                assert_eq!(*importo, Money::from_cents(1_638_714));
            }
            _ => panic!("manca il subtotale di gruppo"),
        }
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => assert_eq!(celle[1].testo, "17.387,14"),
            _ => panic!("manca il totale generale"),
        }
    }

    /// L'allocazione è la quota di ogni tipo sul valore: le due quote sommano
    /// 100.
    #[test]
    fn l_allocazione_e_la_quota_di_ogni_tipo() {
        let foglio = allocazione(&portafoglio(), giorno(2026, 11, 3));
        let mut quote = 0.0;
        for riga in &foglio.righe {
            if let Riga::Valori(celle) = riga {
                quote += celle[2].replace(',', ".").parse::<f64>().unwrap();
            }
        }
        assert!((quote - 100.0).abs() < 0.01, "le quote sommano {quote}");
    }

    /// Le operazioni hanno il simbolo risolto, sono in ordine di data anche se
    /// l'archivio le dà sparse, e il totale è la somma degli importi.
    #[test]
    fn prezzi_movimenti_report_ordinati_e_sommati() {
        let titoli = vec![Security {
            id: 9,
            symbol: "MSFT".into(),
            name: "Microsoft".into(),
            kind: "Azione".into(),
            price: Price::from_milli(744_870),
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        }];
        let mut dopo = InvestmentTx::new(1, 9, giorno(2026, 3, 1), InvestKind::Sell);
        dopo.id = 2;
        dopo.shares = 5.0;
        dopo.price = Price::from_money(Money::from_cents(74_000));
        dopo.amount = Money::from_cents(370_000);
        let mut prima = InvestmentTx::new(1, 9, giorno(2026, 1, 10), InvestKind::Buy);
        prima.id = 1;
        prima.shares = 10.0;
        prima.price = Price::from_milli(700_123);
        prima.amount = Money::from_cents(-700_000);
        let foglio = operazioni(&[dopo, prima], &titoli);
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "10/01/2026");
                assert_eq!(celle[1], "Acquisto");
                assert_eq!(celle[2], "MSFT");
                assert_eq!(celle[3], "10");
                assert_eq!(celle[4], "700,123");
                assert_eq!(celle[5], "-7.000,00");
            }
            _ => panic!("la prima riga non è di dati"),
        }
        match &foglio.righe[1] {
            Riga::Valori(celle) => assert_eq!(celle[1], "Vendita"),
            _ => panic!("la seconda riga non è di dati"),
        }
        match &foglio.righe[2] {
            Riga::Totale(celle) => assert_eq!(celle[1].testo, "-3.300,00"),
            _ => panic!("manca il totale"),
        }
    }

    /// L'andamento del prezzo parte dal costo di carico per azione, non dal
    /// costo totale della posizione.
    #[test]
    fn il_prezzo_di_carico_e_per_azione() {
        let foglio = andamento_prezzi(&portafoglio(), giorno(2026, 11, 3));
        match &foglio.righe[1] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "01/01/2026");
                assert_eq!(celle[1], "742,07");
                assert_eq!(celle[2], "Prezzo di carico");
            }
            _ => panic!("la riga del prezzo di carico non è di dati"),
        }
        match &foglio.righe[2] {
            Riga::Valori(celle) => {
                assert_eq!(celle[1], "744,870");
                assert_eq!(celle[2], "Ultimo prezzo");
            }
            _ => panic!("la riga dell'ultimo prezzo non è di dati"),
        }
    }

    /// Solo i titoli obbligazionari entrano nel rendimento obbligazioni.
    #[test]
    fn le_obbligazioni_sono_solo_i_titoli_obbligazionari() {
        let mut titoli = portafoglio();
        titoli.push(posizione(
            "Fineco Investimenti",
            "BTP",
            "BTP 2030",
            "Obbligazione",
            10.0,
            9_800,
            10_200,
        ));
        let foglio = obbligazioni(&titoli, giorno(2026, 11, 3));
        assert_eq!(foglio.righe.len(), 2, "il titolo e il totale");
        match &foglio.righe[0] {
            Riga::Valori(celle) => {
                assert_eq!(celle[0], "BTP 2030");
                assert_eq!(celle[2], "102,00");
                assert_eq!(celle[3], "98,00");
                assert_eq!(celle[4], "4,00");
            }
            _ => panic!("la riga dell'obbligazione non è di dati"),
        }
    }

    /// Il riepilogo somma costo, valore e guadagno di tutte le posizioni.
    #[test]
    fn il_riepilogo_somma_costo_valore_e_guadagno() {
        let foglio = riepilogo(&portafoglio(), giorno(2026, 11, 3));
        match foglio.righe.last() {
            Some(Riga::Totale(celle)) => {
                assert_eq!(celle[1].testo, "17.325,43");
                assert_eq!(celle[2].testo, "17.387,14");
                assert_eq!(celle[3].testo, "61,71");
            }
            _ => panic!("manca il totale"),
        }
    }
}
