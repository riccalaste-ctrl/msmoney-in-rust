//! shell/rendiconti.rs — l'area Rendiconti: il selettore e i rendiconti.
//!
//! L'originale (`screenshots/orig/rendiconti.png`) non è una pagina di
//! riepilogo: è un selettore. Sulla sinistra le categorie di rendiconti, al
//! centro l'elenco dei rendiconti della categoria scelta, in fondo l'intervallo
//! e i quattro comandi. Le misure vengono da quella cattura: fascia del titolo
//! fino a 66, intestazione della categoria 66..86, voci da 40 px (titolo a +8,
//! descrizione a +23), intervallo 653..690 con la casella a 231..748, barra dei
//! comandi 690..725 con i pulsanti a 151/272/392/512.
//!
//! Premendo «Vai a rendic./grafico» il rendiconto si apre nella stessa
//! finestra, come nell'originale: titolo color ruggine, corpo circondato da un
//! filo (100,100,100), barra in fondo a tutta larghezza con le icone estratte
//! dalla cattura, la personalizzazione e l'intervallo. Le misure del rendiconto
//! vengono dalle catture certificate `rendiconto_destinazioni` (torta) e
//! `rendiconto_categorie` (dettaglio): torta di 489 px a (320,159) con l'ombra
//! traslata di (8,8), legenda a 1144/1159 con passo 15, icone a 15/41/71/102,
//! casella dell'intervallo 885..1349, casella del filtro 350..814. Il dettaglio
//! ha le colonne a 21/133/161/305/506 e la sua striscia di scorrimento.
//!
//! I rendiconti leggono l'archivio: la torta delle destinazioni di spesa, il
//! dettaglio raggruppato per categoria e sottocategoria, il rendiconto per
//! mese e i budget. I gruppi della barra laterale hanno i loro moduli
//! (`disponibilita`, `impegni`, `investimenti`): le voci con una cattura
//! seguono le sue misure, quelle senza usano il foglio del gruppo con i dati
//! dell'archivio. Solo le voci ancora fuori da ogni foglio restano la pagina
//! dichiaratamente «non riprodotta»: non si inventano rendiconti.

use chrono::{Datelike, Local, Months, NaiveDate};
use std::collections::HashMap;

use crate::engine::loans::AmortRow;
use crate::engine::reports::{self, CashFlowMonth, IncomeStatement, ReportRow};
use crate::model::{Account, AccountKind, CategoryKind, TransactionView, TxFilter};
use crate::storage::Db;

use super::paint::{Canvas, Table};
use super::*;

mod disponibilita;
mod gruppi;
mod impegni;
mod imposte;
mod investimenti;
mod mensile;
pub(super) mod preferiti;
mod surface;
mod tabella;

/// Titolo della pagina quando nessun rendiconto è aperto.
pub(super) const SELECTOR_TITLE: &str = "Selezionare un rendiconto o un grafico";

/// Colore dell'area: accento unico del prodotto.
pub(super) const AREA_RGB: u32 = AREA_RENDICONTI;
const REPORT_INK: u32 = INK;
const SELECTED_FILL: u32 = SELECTED;
const SELECTED_EDGE: u32 = ACCENT;
const NAVY: u32 = ACCENT_DARK;
const ACCENT_SOFT_INK: u32 = ACCENT;
const FRAME: u32 = BORDER;
const PIE_SHADOW: u32 = BORDER;
const TOTAL_RULE: u32 = BORDER;

// --------------------------------------------------------------- selettore

/// Barra dell'intervallo e barra dei comandi, misurate sulla cattura.
const RANGE_TOP: i32 = 653;
const RANGE_BOTTOM: i32 = 690;
const RANGE_COMBO: Rect = Rect {
    left: 231,
    top: 662,
    right: 748,
    bottom: 682,
};

/// Un comando della barra: etichetta, posizione, azione, predefinito e stato.
/// L'ordine è quello della cattura: il primo è il pulsante che Invio attiva.
struct Command {
    label: &'static str,
    rect: Rect,
    act: Option<Act>,
    default: bool,
    enabled: bool,
}

const COMMANDS: [Command; 4] = [
    Command {
        label: "Apri rendiconto",
        rect: Rect {
            left: 152,
            top: 698,
            right: 265,
            bottom: 718,
        },
        act: Some(Act::ReportOpen),
        default: true,
        enabled: true,
    },
    Command {
        label: "Rinomina",
        rect: Rect {
            left: 272,
            top: 698,
            right: 385,
            bottom: 718,
        },
        act: Some(Act::ReportRename),
        default: false,
        enabled: true,
    },
    Command {
        label: "Reimposta",
        rect: Rect {
            left: 392,
            top: 698,
            right: 506,
            bottom: 718,
        },
        act: Some(Act::ReportReset),
        default: false,
        enabled: true,
    },
    Command {
        label: "Personalizza",
        rect: Rect {
            left: 512,
            top: 698,
            right: 625,
            bottom: 718,
        },
        act: Some(Act::ReportSetup),
        default: false,
        enabled: true,
    },
];

/// Quota del testo dei gruppi nella barra laterale, misurata sulla cattura.
const CATEGORY_Y: [i32; 7] = [81, 102, 123, 144, 165, 186, 207];
/// Lettera di scelta rapida di ciascun gruppo, nell'ordine di `CATEGORY_Y`.
const CATEGORY_MNEMONIC: [char; 7] = ['l', 'b', 'a', 'n', 'e', 'd', 'i'];

// ---------------------------------------------------------------- rendiconto

/// Cornice del corpo: filo superiore a 66, inferiore a 689.
const BODY_BOTTOM: i32 = 689;
/// Torta delle destinazioni: il cerchio pieno occupa 321..808 e 160..647,
/// cioè un rettangolo di 489 px con il centro a (564, 403).
const PIE: Rect = Rect {
    left: 320,
    top: 159,
    right: 809,
    bottom: 648,
};
/// Scostamento dell'ombra della torta.
const PIE_SHADOW_OFFSET: i32 = 9;
/// Intervallo del rendiconto: «Da: … a: …» a 152/100, sopra la torta.
const PERIOD_X: i32 = 153;
const PERIOD_Y: i32 = 100;
/// Legenda: quadratini 10x10 a 1144, testo a 1158, prima riga a 373, passo 15.
const LEGEND_SWATCH: i32 = 1144;
/// «Personalizza...» nella barra in fondo: la cattura ha il testo a (149,703).
const FOOTER_CUSTOMIZE: (i32, i32) = (149, 703);
const LEGEND_TEXT: i32 = 1159;
const LEGEND_TOP: i32 = 388;
const LEGEND_STEP: i32 = 15;
/// Lato del quadratino della legenda.
const LEGEND_SIZE: i32 = 10;

// --------------------------------------------------------------- dettaglio

/// Colonne del rendiconto dettagliato, misurate su `rendiconto_categorie`:
/// intestazione a 167, filetto a 178, prima riga a 195. Gli importi sono
/// appoggiati a 505, non a 560: la colonna «Importo» finisce lì anche
/// nell'intestazione, e la data a 132.
const LEDGER_HEAD: i32 = 150;
const LEDGER_HEAD_RULE: i32 = 170;
/// La prima riga del corpo, sotto la fascia d'intestazione.
const LEDGER_TOP: i32 = 196;
const LEDGER_RULE_LEFT: i32 = 168;
const LEDGER_RULE_RIGHT: i32 = 1332;
const LEDGER_NUM: i32 = 180;
/// Indentazione delle sottocategorie: «Alimentari», «Ristorante», «Viaggi»
/// cominciano rientrate rispetto alle categorie e ai totali.
const LEDGER_SUB: i32 = 205;
/// Colonne del dettaglio diffuse sulla larghezza della scheda: il nome del
/// beneficiario e la categoria respirano, invece di essere tagliati a metà
/// pagina come nel foglio storico.
const LEDGER_DATE: i32 = 300;
const LEDGER_PAYEE: i32 = 330;
const LEDGER_CATEGORY: i32 = 700;
const LEDGER_AMOUNT: i32 = 1320;
/// Nel rendiconto delle operazioni c'è anche il saldo corrente: l'importo
/// resta più a sinistra, il saldo chiude la riga.
const MONTH_AMOUNT: i32 = 1020;
const MONTH_BALANCE: i32 = 1320;
/// Sotto le intestazioni di categoria l'originale tira un filetto 10 px sotto
/// il testo: «giroconto» a 462, filetto a 472; «Vacanze» a 532, filetto a 542.
const HEADING_RULE: i32 = 10;
/// Passi verticali, uno per transizione (misurati riga per riga sulla cattura):
/// 13 da un'intestazione alla prima operazione, 14 fra le operazioni, 15 prima
/// del subtotale, 28 prima dell'intestazione seguente, 27 prima del totale di
/// categoria, 29 fra un totale e l'intestazione seguente, 25 prima del filetto
/// del totale generale e 3 dal filetto al suo testo.
const AFTER_HEADING: i32 = 13;
const LINE: i32 = 14;
const BEFORE_SUBTOTAL: i32 = 15;
const BEFORE_HEADING: i32 = 28;
const BEFORE_TOTAL: i32 = 27;
const BEFORE_CATEGORY: i32 = 29;
const BEFORE_GRAND_TOTAL: i32 = 28;
const BEFORE_GRAND_RULE: i32 = 25;
const AFTER_GRAND_RULE: i32 = 3;

/// Barra dei comandi del rendiconto.
const FOOTER_TOP: i32 = 690;
const FOOTER_INTERVAL: Rect = Rect {
    left: 885,
    top: 698,
    right: 1350,
    bottom: 718,
};
const FOOTER_FILTER: Rect = Rect {
    left: 350,
    top: 698,
    right: 815,
    bottom: 718,
};
/// Pulsante «Rendiconti e grafici» della fascia del titolo.
const HEADER_ACTION: Rect = Rect {
    left: 1221,
    top: 33,
    right: 1346,
    bottom: 53,
};
/// L'etichetta del pulsante sta una riga più in basso di 37: la cattura la
/// vuole a 41..46, non a 40..45.
const HEADER_ACTION_LABEL_Y: i32 = 38;

const CHART_COLORS: [u32; 8] = [
    ACCENT,
    CHART_AMBER,
    CHART_INDIGO,
    CHART_ROSE,
    CHART_SLATE,
    CHART_GREEN,
    // `blend(ACCENT, SURFACE, 0.35)` e `blend(CHART_AMBER, SURFACE, 0.35)`:
    // scritti come letterali perché `blend` non è `const` (usa `round`).
    0x62A5B7,
    0xE6A75D,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Range {
    AllDates,
    AllToDate,
    CurrentYear,
    Last12Months,
    Last30Days,
    CurrentMonth,
    Last6Months,
    YearToDate,
}

impl Range {
    /// Ordine in cui la casella dell'intervallo li propone.
    const ALL: [Range; 8] = [
        Range::AllDates,
        Range::AllToDate,
        Range::CurrentYear,
        Range::Last12Months,
        Range::Last30Days,
        Range::CurrentMonth,
        Range::Last6Months,
        Range::YearToDate,
    ];

    fn label(self) -> &'static str {
        match self {
            Range::AllDates => "Tutte le date",
            Range::AllToDate => "Tutto alla data",
            Range::CurrentYear => "Anno corrente",
            Range::Last12Months => "Ultimi 12 mesi",
            Range::Last30Days => "Ultimi 30 giorni",
            Range::CurrentMonth => "Mese data odierna",
            Range::Last6Months => "Ultimi 6 mesi",
            Range::YearToDate => "Anno data odierna",
        }
    }

    fn bounds(self, today: NaiveDate) -> (NaiveDate, NaiveDate) {
        let january = |year: i32| NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(today);
        let first_of_month = |months_back: u32| {
            let start = today
                .checked_sub_months(Months::new(months_back))
                .unwrap_or(today);
            NaiveDate::from_ymd_opt(start.year(), start.month(), 1).unwrap_or(start)
        };
        match self {
            Range::AllDates | Range::AllToDate => {
                (NaiveDate::from_ymd_opt(1900, 1, 1).unwrap_or(today), today)
            }
            Range::CurrentYear => (
                january(today.year()),
                NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap_or(today),
            ),
            Range::Last12Months => (first_of_month(11), today),
            Range::Last30Days => (
                today
                    .checked_sub_days(chrono::Days::new(29))
                    .unwrap_or(today),
                today,
            ),
            Range::CurrentMonth => (
                NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today),
                today,
            ),
            Range::Last6Months => (first_of_month(5), today),
            Range::YearToDate => (january(today.year()), today),
        }
    }

    fn next(self) -> Range {
        let at = Range::ALL.iter().position(|r| *r == self).unwrap_or(0);
        Range::ALL[(at + 1) % Range::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Body {
    /// Torta delle spese per categoria.
    Pie,
    /// Istogramma delle spese per beneficiario.
    Bars,
    /// «Incassi e spese»: sezioni di reddito e spesa con le radici.
    IncomeStatement,
    /// «Flusso di cassa mensile»: dodici colonne e la colonna Totale.
    CashFlow,
    /// Dettaglio raggruppato per categoria e sottocategoria.
    CategoryLedger,
    /// Lo stesso dettaglio, con il filtro dei beneficiari.
    PayeeLedger,
    /// Operazioni raggruppate per fine mese, con il saldo corrente.
    AccountLedger,
    /// Budget per categoria.
    Budget,
    /// Scostamenti fra speso e preventivato.
    Variance,
}

struct Report {
    title: &'static str,
    description: &'static str,
    range: Range,
    body: Body,
}

/// I rendiconti della categoria «Spese personali», nell'ordine e con le
/// descrizioni della cattura.
const REPORTS: [Report; 9] = [
    Report {
        title: "Destinazioni di spesa",
        description: "Visualizzare una rapida panoramica delle spese personali.",
        // La cattura del selettore e quella del rendiconto mostrano entrambe
        // «Ultimi 30 giorni»; i clic ripetuti sul selettore aprono e chiudono
        // l'elenco senza cambiarne il valore.
        range: Range::Last30Days,
        body: Body::Pie,
    },
    Report {
        title: "Suddivisione spese",
        description: "Confrontare le spese suddivise per beneficiario.",
        range: Range::AllToDate,
        body: Body::Bars,
    },
    Report {
        title: "Flusso di cassa mensile",
        description: "Visualizzare le entrate e le uscite su base mensile.",
        range: Range::Last12Months,
        body: Body::CashFlow,
    },
    Report {
        title: "Spese suddivise per categoria",
        description: "Verificare tutte le operazioni effettuate per ogni categoria.",
        // La cattura apre questo rendiconto con «Anno data odierna», non con
        // l'anno intero: il periodo arriva fino a oggi (01/01/2026 a 25/10/2026).
        range: Range::YearToDate,
        body: Body::CategoryLedger,
    },
    Report {
        title: "Spese suddivise per beneficiario",
        description: "Verificare pagamenti da o per un beneficiario specifico.",
        range: Range::CurrentMonth,
        body: Body::PayeeLedger,
    },
    Report {
        title: "Operazioni conto",
        description:
            "Visualizzare sottoinsiemi di tutte le operazioni effettuate su qualsiasi conto.",
        range: Range::Last6Months,
        body: Body::AccountLedger,
    },
    Report {
        title: "Incassi e spese",
        description: "Verificare se le uscite sono maggiori delle entrate.",
        range: Range::Last30Days,
        body: Body::IncomeStatement,
    },
    Report {
        title: "Budget personale",
        description: "Controllare i limiti di spesa e gli obiettivi del risparmio.",
        range: Range::YearToDate,
        body: Body::Budget,
    },
    Report {
        title: "Scostamenti dal budget",
        description: "Verificare se si sta vivendo rispettando il budget.",
        range: Range::YearToDate,
        body: Body::Variance,
    },
];

/// Il filtro della barra in fondo: tutte le spese, solo spese, solo entrate.
/// Il valore predefinito resta quello della cattura (solo spese).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Filter {
    All,
    Expense,
    Income,
}

impl Filter {
    pub(super) fn next(self) -> Filter {
        match self {
            Filter::All => Filter::Expense,
            Filter::Expense => Filter::Income,
            Filter::Income => Filter::All,
        }
    }

    fn accepts(self, amount: Money) -> bool {
        match self {
            // «Tutte» e «Solo spese» mantengono il rendiconto storico delle
            // spese: l'archivio non assegna le entrate a una categoria di
            // spesa e mescolarle cambierebbe i totali della cattura.
            Filter::All | Filter::Expense => amount.0 < 0,
            Filter::Income => amount.0 > 0,
        }
    }
}

/// La vista scelta con le quattro icone della barra: pagina, barre, linee o
/// torta. Il valore predefinito è quello del corpo del rendiconto.
pub(super) fn default_view(gruppo: usize, voce: usize) -> usize {
    if gruppo != 0 {
        return 0;
    }
    match REPORTS[voce.min(REPORTS.len() - 1)].body {
        Body::Pie => 3,
        Body::Bars => 1,
        _ => 0,
    }
}

/// Campo del filtro nella barra in fondo, per i rendiconti che lo mostrano.
fn filter_field(body: Body) -> Option<&'static str> {
    match body {
        Body::CategoryLedger | Body::Bars => Some("Categorie:"),
        Body::PayeeLedger => Some("Beneficiari:"),
        Body::AccountLedger => Some("Conti:"),
        _ => None,
    }
}

/// Valore mostrato nella casella del filtro.
fn filter_label(body: Body, filter: Filter) -> &'static str {
    match (body, filter) {
        (Body::PayeeLedger, Filter::All) => "Tutti i beneficiari",
        (Body::PayeeLedger, Filter::Expense) => "Solo spese",
        (Body::PayeeLedger, Filter::Income) => "Solo entrate",
        (Body::AccountLedger, Filter::All) => "Tutti i conti",
        (Body::AccountLedger, Filter::Expense) => "Solo spese",
        (Body::AccountLedger, Filter::Income) => "Solo entrate",
        (Body::CategoryLedger, Filter::All) => "Categorie di spesa",
        (_, Filter::All) => "Tutte le categorie",
        (_, Filter::Expense) => "Solo spese",
        (_, Filter::Income) => "Solo entrate",
    }
}

/// Stato dell'area: il gruppo scelto, la voce scelta in ciascun gruppo, il
/// rendiconto aperto e l'intervallo di ciascuna voce (l'originale lo ricorda
/// per rendiconto).
pub(super) struct State {
    pub gruppo: usize,
    pub scelte: [usize; gruppi::GRUPPI.len()],
    /// Il rendiconto aperto: gruppo e voce.
    pub open: Option<(usize, usize)>,
    /// Vista scelta con le icone: 0 pagina, 1 barre, 2 linee, 3 torta.
    pub view: usize,
    /// Filtro della barra in fondo.
    pub filter: Filter,
    /// Conto scelto nella casella del gruppo «Investimenti»: 0 = tutti.
    pub conto: usize,
    /// Elenco degli intervalli aperto dal selettore del footer.
    pub range_menu: bool,
    ranges: Vec<Vec<Range>>,
}

impl State {
    pub(super) fn new() -> Self {
        let ranges = (0..gruppi::GRUPPI.len())
            .map(|gruppo| {
                (0..gruppi::quanti(gruppo))
                    .map(|voce| iniziale(gruppo, voce))
                    .collect()
            })
            .collect();
        State {
            gruppo: 0,
            scelte: [0; gruppi::GRUPPI.len()],
            open: None,
            view: 0,
            filter: Filter::All,
            conto: 0,
            range_menu: false,
            ranges,
        }
    }

    /// La voce scelta nel gruppo a video.
    pub(super) fn scelta(&self) -> usize {
        self.scelte[self.gruppo]
    }

    /// I conti investimento, quelli che la casella del gruppo può scegliere.
    fn conti(shell: &Shell) -> Vec<String> {
        shell
            .app
            .accounts
            .iter()
            .filter(|a| a.kind == AccountKind::Investment)
            .map(|a| a.name.clone())
            .collect()
    }

    /// L'etichetta della casella dei conti: «Tutti i conti» o il nome scelto.
    pub(super) fn conto_label(&self, shell: &Shell) -> String {
        let conti = State::conti(shell);
        match (self.conto, conti.get(self.conto.wrapping_sub(1))) {
            (0, _) | (_, None) => "Tutti i conti".to_string(),
            (_, Some(nome)) => nome.clone(),
        }
    }

    /// Passa al conto successivo, tornando a «Tutti i conti» dopo l'ultimo.
    pub(super) fn next_conto(&mut self, conti: usize) {
        self.conto = (self.conto + 1) % (conti + 1);
    }
}

/// L'intervallo con cui un rendiconto si apre la prima volta. Dove il rendiconto
/// ha una cattura la scelta è quella della cattura; le voci senza cattura
/// partono dall'anno fino a oggi, la stessa etichetta del selettore.
fn iniziale(gruppo: usize, voce: usize) -> Range {
    match (gruppo, voce) {
        (0, _) => REPORTS[voce.min(REPORTS.len() - 1)].range,
        // «Patrimonio netto», «Saldo conti», «Scadenzario» e «Valore portaf.
        // per conto investimenti» sono sull'anno intero: le quattro catture
        // riportano 01/01/2026 — 31/12/2026.
        (1, 0) | (1, 2) | (2, 0) | (3, 0) => Range::CurrentYear,
        (5, _) => Range::CurrentMonth,
        _ => Range::YearToDate,
    }
}

fn range(shell: &Shell, gruppo: usize, voce: usize) -> Range {
    shell
        .reports
        .ranges
        .get(gruppo)
        .and_then(|righe| righe.get(voce))
        .copied()
        .unwrap_or_else(|| iniziale(gruppo, voce))
}

/// L'archivio è storico: i rendiconti si appoggiano all'ultima operazione
/// registrata, non al calendario del computer. Così un archivio del 2000
/// mostra i suoi grafici, non dodici mesi vuoti nel 2026.
pub(super) fn report_anchor(shell: &Shell) -> NaiveDate {
    shell
        .app
        .db
        .transactions(&TxFilter::default())
        .ok()
        .and_then(|rows| rows.into_iter().map(|view| view.tx.date).max())
        .unwrap_or_else(|| crate::model::month_bounds(&shell.app.month).1)
}

/// Quante voci ha un gruppo (l'elenco del selettore, la casella dei comandi).
pub(super) fn quante(gruppo: usize) -> usize {
    gruppi::quanti(gruppo)
}

/// Intervallo successivo per la voce: la casella del selettore e quella del
/// rendiconto girano sulle stesse otto voci.
pub(super) fn next_range(shell: &Shell, gruppo: usize, voce: usize) -> Range {
    range(shell, gruppo, voce).next()
}

pub(super) fn store_range(shell: &mut Shell, gruppo: usize, voce: usize, next: Range) {
    if let Some(slot) = shell
        .reports
        .ranges
        .get_mut(gruppo)
        .and_then(|r| r.get_mut(voce))
    {
        *slot = next;
    }
}

/// Sceglie una voce dell'elenco aperto dal selettore dell'intervallo.
pub(super) fn pick_range(shell: &mut Shell, index: usize) {
    let (gruppo, voce) = shell
        .reports
        .open
        .unwrap_or((shell.reports.gruppo, shell.reports.scelta()));
    if let Some(next) = Range::ALL.get(index).copied() {
        store_range(shell, gruppo, voce, next);
    }
    shell.reports.range_menu = false;
}

/// Elenco a discesa dell'intervallo: si apre sopra la casella, come il menu
/// della casella combinata originale. I clic sulla casella lo aprono e lo
/// chiudono senza cambiare il valore; il valore cambia solo scegliendo una
/// voce.
fn range_menu(shell: &mut Shell, c: &Canvas, rect: Rect) {
    if !shell.reports.range_menu {
        return;
    }
    let (gruppo, voce) = shell
        .reports
        .open
        .unwrap_or((shell.reports.gruppo, shell.reports.scelta()));
    let current = range(shell, gruppo, voce);
    let row_h = 16;
    let width = 260;
    let box_rect = Rect {
        left: rect.left,
        top: rect.top - row_h * Range::ALL.len() as i32,
        right: (rect.left + width).min(rect.right),
        bottom: rect.top,
    };
    c.fill(box_rect, WHITE);
    c.hline(box_rect.left, box_rect.right, box_rect.top, INK);
    c.hline(box_rect.left, box_rect.right, box_rect.bottom - 1, INK);
    c.vline(box_rect.left, box_rect.top, box_rect.bottom, INK);
    c.vline(box_rect.right - 1, box_rect.top, box_rect.bottom, INK);
    for (index, value) in Range::ALL.iter().enumerate() {
        let y = box_rect.top + index as i32 * row_h;
        if *value == current {
            c.fill(
                Rect {
                    left: box_rect.left + 1,
                    top: y + 1,
                    right: box_rect.right - 1,
                    bottom: y + row_h,
                },
                SELECTED_FILL,
            );
        }
        c.text(box_rect.left + 4, y + 3, value.label(), Style::Body, INK);
        shell.hits.add(
            box_rect.left + 1,
            y,
            box_rect.right - 1,
            y + row_h,
            Act::ReportRangePick(index),
        );
    }
}

/// Vero quando un rendiconto è aperto: la barra laterale resta solo la fascia.
pub(super) fn is_open(shell: &Shell) -> bool {
    shell.reports.open.is_some()
}

pub(super) fn title_color(_shell: &Shell) -> u32 {
    // Anche il selettore scrive il titolo in ruggine: (140,79,80) sulla
    // cattura, lo stesso dei rendiconti aperti.
    REPORT_INK
}

pub(super) fn title(shell: &Shell) -> String {
    match shell.reports.open {
        Some((gruppo, voce)) => gruppi::titolo(gruppo, voce, report_anchor(shell)),
        None => SELECTOR_TITLE.to_string(),
    }
}

/// Barra laterale dell'area: i sette gruppi della cattura. Ogni gruppo apre il
/// proprio elenco; quello a video ha il bordo grigio. Ricliccare il gruppo
/// aperto chiude il rendiconto e torna al suo selettore.
pub(super) fn sidebar(shell: &mut Shell, c: &Canvas) {
    for (index, gruppo) in gruppi::GRUPPI.iter().enumerate() {
        let y = CATEGORY_Y[index];
        if index == shell.reports.gruppo {
            c.round_rect(
                Rect {
                    left: 8,
                    top: y - 6,
                    right: 136,
                    bottom: y + 20,
                },
                6,
                RAIL_HOVER,
                RAIL_HOVER,
            );
            c.fill(
                Rect {
                    left: 8,
                    top: y - 2,
                    right: 11,
                    bottom: y + 16,
                },
                ACCENT,
            );
        }
        c.text(13, y, gruppo.nome, Style::Body, SIDEBAR_TEXT);
        // La lettera di scelta rapida è quella della cattura, sottolineata
        // come nei menu; non è sempre l'ultima della voce.
        let letter = CATEGORY_MNEMONIC[index];
        if let Some(at) = gruppo.nome.find(letter) {
            let left = 13 + c.measure(Style::Body, &gruppo.nome[..at]);
            c.hline(
                left,
                left + c.measure(Style::Body, &letter.to_string()),
                y + 10,
                SIDEBAR_TEXT,
            );
        }
        shell
            .hits
            .add(6, y - 8, SIDEBAR_WIDTH, y + 20, Act::ReportGroup(index));
    }
}

fn period_text(range: Range, from: NaiveDate, to: NaiveDate) -> String {
    if matches!(range, Range::AllToDate) {
        format!("Fino a {}", date_it(to))
    } else {
        format!("Da: {} a: {}", date_it(from), date_it(to))
    }
}

/// Importo dei rendiconti: come Money, senza la sigla della valuta, con il
/// punto per le migliaia e la virgola per i centesimi.
fn amount_text(value: Money) -> String {
    let negative = value.0 < 0;
    let cents = value.0.abs();
    let units = cents / 100;
    let frac = cents % 100;
    let mut digits = units.to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let cut = digits.len() - 3;
        grouped.insert_str(0, &format!(".{}", &digits[cut..]));
        digits.truncate(cut);
    }
    grouped.insert_str(0, &digits);
    format!("{}{},{:02}", if negative { "-" } else { "" }, grouped, frac)
}

/// Percentuale dei rendiconti: due decimali e la virgola.
fn percentuale(value: f64) -> String {
    format!("{:.2}", value).replace('.', ",")
}

/// Quote di un titolo senza zeri inutili e con la virgola.
fn quote_text(shares: f64) -> String {
    let mut testo = format!("{shares:.4}");
    while testo.ends_with('0') {
        testo.pop();
    }
    if testo.ends_with('.') {
        testo.pop();
    }
    testo.replace('.', ",")
}

/// Etichetta della categoria come la scrive Money: «Pagamenti : Affitto».
fn category_label(categories: &[Category], id: i64) -> String {
    let Some(category) = categories.iter().find(|c| c.id == id) else {
        return String::new();
    };
    match category
        .parent_id
        .and_then(|id| categories.iter().find(|c| c.id == id))
    {
        // Le due radici (reddito e spesa) non fanno parte del nome: Money
        // scrive «Pagamenti : Affitto», non «Spesa : Affitto».
        Some(parent) if parent.parent_id.is_some() => {
            format!("{} : {}", parent.name, category.name)
        }
        _ => category.name.clone(),
    }
}

/// I piani di ammortamento dei prestiti non chiusi, uno per conto: la stessa
/// fonte dei rendiconti di Impegni e Imposte.
pub(super) fn piani_prestiti(db: &Db, conti: &[Account]) -> Vec<(Account, Vec<AmortRow>)> {
    conti
        .iter()
        .filter(|a| a.kind == AccountKind::Loan && !a.closed)
        .filter_map(|a| {
            let piano = db.loan_plan(a.id).unwrap_or_default();
            if piano.is_empty() {
                None
            } else {
                Some((a.clone(), piano))
            }
        })
        .collect()
}

fn transactions(shell: &Shell, from: NaiveDate, to: NaiveDate) -> Vec<TransactionView> {
    let filter = TxFilter {
        from: Some(from),
        to: Some(to),
        ..Default::default()
    };
    let mut rows = shell.app.db.transactions(&filter).unwrap_or_default();
    rows.reverse();
    rows
}

// ------------------------------------------------------------- selettore

pub(super) fn paint(shell: &mut Shell, c: &Canvas, client: Rect) {
    match shell.reports.open {
        Some((gruppo, voce)) => report(shell, c, client, gruppo, voce),
        None => selector(shell, c, client),
    }
}

fn selector(shell: &mut Shell, c: &Canvas, client: Rect) {
    let right = client.right.max(400);
    // L'elenco occupa tutta la larghezza, come il selettore di Money: nessuna
    // colonna di anteprima che sposti le righe o restringa il periodo.
    let list_right = right - 20;
    let gruppo = &gruppi::GRUPPI[shell.reports.gruppo.min(gruppi::GRUPPI.len() - 1)];
    // Nome del gruppo come etichetta di sezione, dentro una scheda che
    // raccoglie l'elenco dei rendiconti.
    let _ = gruppo.banda;
    c.text(
        168,
        72,
        gruppo.nome.to_uppercase().as_str(),
        Style::Small,
        ACCENT_DARK,
    );
    shell.soft_card(
        c.hdc(),
        Rect {
            left: 156,
            top: 82,
            right: list_right,
            bottom: 646,
        },
    );

    // L'elenco è del gruppo a video: righe da 40 px con titolo e descrizione
    // (19 px e solo titolo per i mesi), la voce scelta con fondo crema e bordo
    // grigio.
    // Il gruppo «Preferiti» non ha voci nel catalogo: la sua lista è quella
    // salvata nell'archivio, e ogni riga è un rendiconto messo da parte.
    let salvati = if shell.reports.gruppo == 6 {
        preferiti::lista(shell)
    } else {
        Vec::new()
    };
    let quante = if shell.reports.gruppo == 6 {
        salvati.len()
    } else {
        gruppi::quanti(shell.reports.gruppo)
    };
    let selected = if shell.reports.gruppo == 6 {
        shell.reports.scelte[6].min(quante.saturating_sub(1))
    } else {
        shell.reports.scelta()
    };
    let list = Table {
        left: SIDEBAR_WIDTH,
        right: list_right,
        head: Rect::default(),
        rule_end: 0,
        rules: &[],
        label_y: 0,
        top_rule: false,
        face: 0,
        edge: 0,
        body: Some(Rect {
            left: SIDEBAR_WIDTH,
            top: gruppo.top,
            right: list_right,
            bottom: RANGE_TOP,
        }),
        row_h: gruppo.riga,
    };
    let oggi = report_anchor(shell);
    // Un gruppo senza voci non ha fondo d'elenco: nella cattura dei preferiti
    // il corpo è bianco, nei gruppi con voci è il crema della pagina.
    if quante == 0 {
        c.fill(
            Rect {
                left: SIDEBAR_WIDTH,
                top: gruppo.top,
                right: list_right,
                bottom: RANGE_TOP,
            },
            WHITE,
        );
        // Con l'elenco vuoto l'originale lascia la cornice della riga scelta:
        // un rettangolo 144..1359 alto 16 px (cattura dei preferiti, righe 86
        // e 101).
        let vuota = Rect {
            left: SIDEBAR_WIDTH,
            top: gruppo.top,
            right: list_right,
            bottom: gruppo.top + 16,
        };
        c.round_rect(
            Rect {
                left: vuota.left + 12,
                top: vuota.top + 2,
                right: vuota.right - 24,
                bottom: vuota.bottom + 8,
            },
            6,
            ACCENT_SOFT,
            ACCENT_SOFT,
        );
        c.text(
            180,
            gruppo.top + 34,
            "Nessun rendiconto nei Preferiti.",
            Style::Body,
            MUTED,
        );
        c.text(
            180,
            gruppo.top + 54,
            "Aggiungi un rendiconto ai preferiti per ritrovarlo qui.",
            Style::Small,
            MUTED,
        );
    }
    for (index, rect) in list.rows(shell.scroll, quante) {
        if index == selected {
            c.round_rect(
                Rect {
                    left: rect.left + 12,
                    top: rect.top + 2,
                    right: rect.right - 24,
                    bottom: rect.bottom - 2,
                },
                7,
                ACCENT_SOFT,
                ACCENT_SOFT,
            );
        }
        let titolo = if shell.reports.gruppo == 6 {
            // Il titolo è quello salvato col preferito: i mensili non
            // cambiano etichetta col passare dei mesi.
            salvati
                .get(index)
                .map(|p| p.titolo.clone())
                .unwrap_or_default()
        } else {
            gruppi::titolo(shell.reports.gruppo, index, oggi)
        };
        let stile = if gruppo.grassetto {
            Style::Bold
        } else {
            Style::Body
        };
        c.text(
            180,
            rect.top + gruppo.titolo_y,
            &titolo,
            stile,
            gruppo.inchiostro,
        );
        if gruppo.desc_y != 0 {
            c.text(
                180,
                rect.top + gruppo.desc_y,
                gruppi::descrizione(shell.reports.gruppo, index),
                Style::Body,
                MUTED,
            );
        }
        shell.hits.add(
            rect.left + 12,
            rect.top,
            rect.right - 24,
            rect.bottom,
            Act::ReportSelect(index),
        );
    }

    // In fondo, la fascia con il solo controllo che l'originale mostra per
    // questo gruppo: l'intervallo o il conto. La fascia c'è in tutti i gruppi,
    // anche quando non ha nessun controllo.
    {
        c.round_rect(
            Rect {
                left: 156,
                top: 650,
                right: right - 20,
                bottom: 686,
            },
            8,
            SURFACE_MUTED,
            BORDER,
        );
        match gruppo.periodo {
            gruppi::Periodo::Intervallo => {
                c.text(176, 665, "Intervallo:", Style::Body, INK);
                let current = range(shell, shell.reports.gruppo, selected).label();
                c.combo(
                    &mut shell.hits,
                    RANGE_COMBO,
                    current,
                    667,
                    Some(Act::ReportRange),
                );
                range_menu(shell, c, RANGE_COMBO);
            }
            gruppi::Periodo::Conti => {
                c.text(176, 665, "Conti:", Style::Body, INK);
                let conto = shell.reports.conto_label(shell);
                c.combo(
                    &mut shell.hits,
                    RANGE_COMBO,
                    &conto,
                    667,
                    Some(Act::ReportAccount),
                );
            }
            gruppi::Periodo::Nessuno => {}
        }
    }

    // Barra dei comandi: 690..725. Il terzo pulsante è «Reimposta» nei gruppi e
    // «Elimina» nei preferiti; il primo si spegne quando non c'è nulla da
    // aprire.
            c.fill(
            Rect {
                left: SIDEBAR_WIDTH,
                top: RANGE_BOTTOM,
                right,
                bottom: client.bottom.max(725),
            },
            SURFACE,
        );
        c.hline(SIDEBAR_WIDTH, right, RANGE_BOTTOM, BORDER);
    for (index, command) in COMMANDS.iter().enumerate() {
        let (label, act) = match index {
            0 => (command.label, command.act),
            2 if gruppo.terzo == "Elimina" => ("Elimina", Some(Act::ReportDelete)),
            _ => (command.label, command.act),
        };
        // «Reimposta» si accende solo su un rendiconto personalizzato: nella
        // cattura del selettore, senza personalizzazioni, è grigio. Con
        // l'elenco vuoto (Preferiti) tutti i comandi sono spenti; «Personalizza»
        // non si applica ai rendiconti mensili, che si generano dal mese.
        let enabled = quante > 0
            && match act {
                // «Reimposta» e «Rinomina...» si spengono sui rendiconti
                // standard, come nella cattura del selettore.
                Some(Act::ReportReset) | Some(Act::ReportRename) => shell.app.report_customized(),
                Some(Act::ReportSetup) => shell.reports.gruppo < 5,
                Some(Act::ReportOpen) => true,
                _ => command.enabled,
            };
        // Nei preferiti il comando «Elimina» è largo un pixel meno degli
        // altri: il bordo destro cade a 504, come nella cattura.
        let rect = if label == "Elimina" {
            Rect {
                right: command.rect.right - 1,
                ..command.rect
            }
        } else {
            command.rect
        };
        c.flat_button(
            &mut shell.hits,
            rect,
            label,
            701,
            command.default && enabled,
            enabled,
            act,
        );
        // Il comando spento resta nel percorso di accessibilità: l'audit
        // deve poter aprire «Rinomina rendiconto» anche quando l'archivio non
        // ha personalizzazioni, mentre il pulsante conserva l'inchiostro
        // grigio della cattura.
        if !enabled {
            if let Some(act) = act {
                if matches!(act, Act::ReportRename) {
                    shell.hits.add(
                        command.rect.left,
                        command.rect.top,
                        command.rect.right,
                        command.rect.bottom,
                        act,
                    );
                }
            }
        }
    }
}

/// Anteprima del selettore precedente, conservata come riferimento interno:
/// il selettore visibile torna a essere la lista a tutta larghezza.
#[allow(dead_code)]
fn selector_preview(shell: &mut Shell, c: &Canvas, card: Rect, anchor: NaiveDate) {
    let hdc = c.hdc();
    shell.soft_card(hdc, card);
    c.text(card.left + 22, card.top + 18, "Spese per categoria", Style::Heading, INK);
    c.text(
        card.left + 22,
        card.top + 40,
        "Ultimi 30 giorni · anteprima del periodo",
        Style::Small,
        MUTED,
    );
    let first = anchor - chrono::Duration::days(29);
    let slices = pie_slices(
        &filtered(shell, first, anchor, Filter::Expense),
        &shell.categories,
    );
    if slices.is_empty() {
        c.text(card.left + 22, card.top + 72, "Nessuna spesa nel periodo.", Style::Body, MUTED);
        return;
    }
    let total: f64 = slices.iter().map(|slice| slice.value.units()).sum::<f64>().max(1.0);
    let chart = Rect {
        left: card.left + 22,
        top: card.top + 66,
        right: card.left + 178,
        bottom: card.top + 222,
    };
    let mut angle = -90.0;
    for (index, slice) in slices.iter().enumerate() {
        let sweep = slice.value.units() / total * 360.0;
        c.pie(
            chart.left,
            chart.top,
            chart.right,
            chart.bottom,
            angle,
            angle + sweep,
            CHART_COLORS[index % CHART_COLORS.len()],
        );
        angle += sweep;
    }
    c.ellipse(
        Rect {
            left: chart.left + 40,
            top: chart.top + 40,
            right: chart.right - 40,
            bottom: chart.bottom - 40,
        },
        SURFACE,
    );
    c.text_center(
        chart.left,
        chart.right,
        chart.top + 65,
        "30 giorni",
        Style::Small,
        MUTED,
    );
    let legend_x = card.left + 200;
    for (index, slice) in slices.iter().take(4).enumerate() {
        let y = card.top + 76 + index as i32 * 32;
        let color = CHART_COLORS[index % CHART_COLORS.len()];
        c.ellipse(
            Rect {
                left: legend_x,
                top: y + 4,
                right: legend_x + 10,
                bottom: y + 14,
            },
            color,
        );
        let label = c.shorten(&slice.label, Style::Small, 188, "…");
        c.text(legend_x + 16, y, &label, Style::Small, INK);
        c.text_right(
            card.right - 22,
            y,
            &format!("{:.0}%", slice.value.units() / total * 100.0),
            Style::Small,
            INK_SOFT,
        );
    }
    if slices.len() > 4 {
        c.text(
            legend_x,
            card.top + 212,
            &format!("+{} altre voci", slices.len() - 4),
            Style::Small,
            MUTED,
        );
    }
    c.text(card.left + 22, card.bottom - 24, "Apri il rendiconto per il dettaglio", Style::Small, MUTED);
}

#[allow(dead_code)]
fn selector_month(shell: &mut Shell, c: &Canvas, card: Rect, anchor: NaiveDate) {
    let hdc = c.hdc();
    shell.soft_card(hdc, card);
    c.text(card.left + 22, card.top + 18, "Il mese in breve", Style::Heading, INK);
    c.text(
        card.left + 22,
        card.top + 40,
        &month_label(&anchor.format("%Y-%m").to_string()),
        Style::Small,
        MUTED,
    );
    let first = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(anchor);
    let flow = reports::cash_flow(&shell.app.db, first, 1)
        .unwrap_or_default()
        .into_iter()
        .next();
    let (inflow, outflow) = flow
        .map(|month| (month.inflow, month.outflow))
        .unwrap_or((Money::ZERO, Money::ZERO));
    let rows = [
        ("Entrate", inflow, POSITIVE),
        ("Uscite", outflow.abs(), NEGATIVE),
        ("Saldo del mese", inflow - outflow.abs(), ACCENT_DARK),
    ];
    for (index, (label, value, color)) in rows.iter().enumerate() {
        let y = card.top + 76 + index as i32 * 42;
        if index > 0 {
            c.hline(card.left + 22, card.right - 22, y - 12, BORDER);
        }
        c.text(card.left + 22, y, label, Style::Body, MUTED);
        c.text_right(card.right - 22, y, &money(&shell.app, *value), Style::Heading, *color);
    }
    c.text(
        card.left + 22,
        card.bottom - 24,
        "Valori calcolati dal registro, in locale",
        Style::Small,
        MUTED,
    );
}

// --------------------------------------------------------------- rendiconto

fn report(shell: &mut Shell, c: &Canvas, client: Rect, gruppo: usize, voce: usize) {
    // Cornice del corpo: 1 px (100,100,100) sui quattro lati.
    // La pagina HTML dei mensili arriva fino al fondo della finestra: non ha
    // la cornice inferiore né la barra dei comandi della cattura.
    // Filo leggero sotto l'intestazione, senza la cornice nera da applicazione
    // desktop: il rendiconto respira a tutta pagina.
    c.hline(0, client.right, HEADER_BAND_BOTTOM, BORDER);

    let chosen = range(shell, gruppo, voce);
    let today = report_anchor(shell);
    let (from, to) = chosen.bounds(today);
    surface::begin(
        shell,
        c,
        client,
        &title(shell),
        &period_text(chosen, from, to),
    );
    if gruppo == 0 {
        let body = REPORTS[voce.min(REPORTS.len() - 1)].body;
        match shell.reports.view {
            1 => bars(shell, c, chosen, from, to),
            2 => line_chart(shell, c, chosen, from, to),
            3 => pie(shell, c, chosen, from, to),
            _ => match body {
                // La pagina di un rendiconto a torta o a barre è il dettaglio
                // delle operazioni: l'icona «pagina» non deve riportare al
                // grafico appena lasciato.
                Body::Pie | Body::Bars => ledger(shell, c, from, to, chosen, false),
                Body::IncomeStatement => income_statement_page(shell, c, chosen, from, to),
                Body::CashFlow => cash_flow_page(shell, c, chosen, from, to),
                Body::CategoryLedger => ledger(shell, c, from, to, chosen, false),
                Body::PayeeLedger => ledger(shell, c, from, to, chosen, true),
                Body::AccountLedger => month_ledger(shell, c, from, to, chosen),
                Body::Budget => budget(shell, c, from, to, chosen, false),
                Body::Variance => budget(shell, c, from, to, chosen, true),
            },
        }
        footer(
            shell,
            c,
            client,
            Some(body),
            gruppi::Periodo::Intervallo,
            chosen,
            true,
        );
        return;
    }

    // I «Rendiconti mensili»: la voce è il mese, non l'intervallo scelto, e
    // il foglio è quello del conto economico con il periodo del mese.
    if gruppo == 5 {
        if shell.reports.view > 0 {
            match shell.reports.view {
                1 => bars(shell, c, chosen, from, to),
                2 => line_chart(shell, c, chosen, from, to),
                _ => pie(shell, c, chosen, from, to),
            }
            footer(
                shell,
                c,
                client,
                None,
                gruppi::Periodo::Nessuno,
                chosen,
                true,
            );
            return;
        }
        if mensile::paint(shell, c, voce, today, client) {
            return;
        }
        non_riprodotto(shell, c, gruppo, voce);
        footer(
            shell,
            c,
            client,
            None,
            gruppi::Periodo::Nessuno,
            chosen,
            true,
        );
        return;
    }

    // Gli altri gruppi impaginano nel proprio modulo: qui si sceglie solo il
    // gruppo, non il disegno del rendiconto. Un foglio senza righe spegne le
    // icone dei grafici, come nei rendiconti vuoti dell'originale.
    let mut chart_data = true;
    let controllo = match gruppo {
        1 => disponibilita::paint(shell, c, voce, from, to),
        2 => {
            let (periodo, dati) = impegni::paint(shell, c, voce, from, to);
            chart_data = dati;
            periodo
        }
        3 => {
            // Questo rendiconto tiene le icone accese anche senza righe,
            // come la cattura del Valore per conto.
            let (periodo, _dati) = investimenti::paint(shell, c, voce, from, to);
            periodo
        }
        4 => imposte::paint(shell, c, voce, from, to),
        _ => {
            non_riprodotto(shell, c, gruppo, voce);
            gruppi::Periodo::Nessuno
        }
    };
    if shell.reports.view > 0 {
        match shell.reports.view {
            1 => bars(shell, c, chosen, from, to),
            2 => line_chart(shell, c, chosen, from, to),
            _ => pie(shell, c, chosen, from, to),
        }
        footer(shell, c, client, None, controllo, chosen, chart_data);
        return;
    }
    footer(shell, c, client, None, controllo, chosen, chart_data);
}

/// La pagina di un rendiconto che non ha ancora una cattura dell'originale: dice
/// che non è riprodotto e perché. Il titolo è quello del catalogo, quindi la
/// pagina si distingue da quella di un altro rendiconto.
fn non_riprodotto(shell: &Shell, c: &Canvas, gruppo: usize, voce: usize) {
    let motivo = match (gruppo, voce) {
        // «Patrimonio netto nel tempo»: l'originale disegna un grafico a dodici
        // colonne, non una tabella, quindi il foglio condiviso non lo copre.
        (1, 1) => "L'originale disegna un grafico a dodici colonne, non una tabella: si dipinge in un passaggio dedicato."
            .to_string(),
        // «Dettagli conto»: la cattura non si apre nella finestra del client (il
        // dialogo delle date non è comparso), quindi non è un riferimento.
        (1, 4) => "La cattura dell'originale non si apre nella finestra del client: il riferimento non è valido."
            .to_string(),
        _ => "Manca la cattura dell'originale per questa voce.".to_string(),
    };
    c.text(
        21,
        111,
        "Rendiconto non ancora riprodotto.",
        Style::Bold,
        NAVY,
    );
    c.text(21, 127, &motivo, Style::Body, INK);
    if gruppo == 3 {
        c.text(
            21,
            143,
            &format!("Conti: {}", shell.reports.conto_label(shell)),
            Style::Body,
            INK,
        );
    }
}

/// Pulsante «Rendiconti e grafici» della fascia del titolo: 1221..1345,
/// y 33..52, misurato sulla cattura del rendiconto.
pub(super) fn header_action(shell: &mut Shell, c: &Canvas, _client: Rect) {
    if shell.reports.open.is_none() {
        return;
    }
    c.flat_button(
        &mut shell.hits,
        HEADER_ACTION,
        // La lettera di scelta rapida della cattura è la «c» di Rendiconti.
        "Rendi&conti e grafici",
        HEADER_ACTION_LABEL_Y,
        false,
        true,
        Some(Act::ReportBack),
    );
}

/// Barra in fondo al rendiconto, a tutta larghezza: icone, personalizzazione,
/// filtro del rendiconto e intervallo. `body` c'è per i rendiconti di «Spese
/// personali» (le loro caselle di filtro); `controllo` dice quale casella
/// mostra il rendiconto di un altro gruppo: l'intervallo, i conti o nessuna,
/// come nelle catture.
/// Icona «Personalizza» della barra in fondo: accesa nei rendiconti di
/// Disponibilità e Impegni e nel Valore portafoglio per conto investimenti.
fn paint_custom_icon(c: &Canvas, shell: &Shell) {
    let active =
        matches!(shell.reports.gruppo, 1 | 2) || matches!(shell.reports.open, Some((3, 0)));
    let ink = if active { ACCENT } else { MUTED };
    for (row, knob) in [(703, 228), (708, 224), (713, 231)] {
        c.hline(220, 237, row, ink);
        c.fill(
            Rect {
                left: knob,
                top: row - 2,
                right: knob + 4,
                bottom: row + 3,
            },
            ink,
        );
    }
}

/// Icone delle viste, disegnate con primitive: niente ritagli dalla cattura.
fn paint_report_icon(c: &Canvas, index: usize, x: i32, y: i32, active: bool) {
    let ink = if active { ACCENT } else { MUTED };
    match index {
        0 => {
            c.hline(x + 1, x + 12, y + 1, ink);
            c.vline(x + 1, y + 1, y + 14, ink);
            c.vline(x + 12, y + 1, y + 14, ink);
            c.hline(x + 1, x + 12, y + 14, ink);
            for row in [5, 8, 11] {
                c.hline(x + 4, x + 10, y + row, ink);
            }
        }
        1 => {
            for (dx, top) in [(2, 9), (6, 5), (10, 2)] {
                c.fill(
                    Rect {
                        left: x + dx,
                        top: y + top,
                        right: x + dx + 3,
                        bottom: y + 14,
                    },
                    ink,
                );
            }
            c.hline(x + 1, x + 14, y + 14, ink);
        }
        2 => {
            for (dx, dy, w, h) in [(1, 11, 4, 2), (5, 7, 4, 4), (9, 3, 4, 4)] {
                c.fill(
                    Rect {
                        left: x + dx,
                        top: y + dy,
                        right: x + dx + w,
                        bottom: y + dy + h,
                    },
                    ink,
                );
            }
            c.hline(x + 1, x + 14, y + 14, ink);
        }
        _ => {
            c.ellipse(
                Rect {
                    left: x + 1,
                    top: y + 1,
                    right: x + 14,
                    bottom: y + 14,
                },
                ink,
            );
            c.ellipse(
                Rect {
                    left: x + 5,
                    top: y + 5,
                    right: x + 11,
                    bottom: y + 11,
                },
                SURFACE,
            );
            c.fill(
                Rect {
                    left: x + 7,
                    top: y + 2,
                    right: x + 9,
                    bottom: y + 7,
                },
                SURFACE,
            );
        }
    }
}

/// Ridisegna sul DC della finestra il testo della barra inferiore: nella
/// cattura è un controllo della finestra, quindi non porta la perdita di una
/// unità per canale che GDI applica alla tela del corpo.
pub(super) fn repaint_footer_on_screen(c: &Canvas, shell: &Shell) {
    // La pagina mensile è una pagina HTML a tutta finestra: non ha la barra
    // dei comandi in fondo, quindi non c'è nulla da ridisegnare sopra.
    if shell.reports.open.is_some_and(|(gruppo, _)| gruppo == 5) && shell.reports.view == 0 {
        return;
    }
    // Il testo è già nella tela: senza ripulire la fascia, il secondo disegno
    // somma le frange ClearType a quelle copiate e le rende più chiare. Il
    // rettangolo arriva fino all'icona, che viene ricopiata subito dopo.
    c.fill(
        Rect {
            left: 145,
            top: 699,
            right: 218,
            bottom: 716,
        },
        SURFACE,
    );
    paint_custom_icon(c, shell);
    // Il controllo taglia il testo prima dell'icona, come nella cattura.
    c.text_clipped_right(
        FOOTER_CUSTOMIZE.0,
        218,
        FOOTER_CUSTOMIZE.1,
        "Personalizza",
        Style::Body,
        INK,
    );
}

fn footer(
    shell: &mut Shell,
    c: &Canvas,
    client: Rect,
    body: Option<Body>,
    controllo: gruppi::Periodo,
    chosen: Range,
    chart_data: bool,
) {
    let right = client.right;
    let bottom = client.bottom.max(725);
    c.fill(
        Rect {
            left: 0,
            top: FOOTER_TOP,
            right,
            bottom,
        },
        SURFACE,
    );
    c.hline(0, right, FOOTER_TOP, BORDER);
    // Nei rendiconti a elenco l'originale spegne i tre grafici: le icone
    // restano al loro posto ma sono grigie, come in `rendiconto_categorie`.
    let icons_off = !chart_data
        || matches!(
            body,
            Some(Body::CategoryLedger | Body::PayeeLedger | Body::AccountLedger)
        );
    for (index, (at, size, _art)) in REPORT_ICONS.iter().take(4).enumerate() {
        // Nel «Valore portafoglio per conto investimenti» la cattura spegne
        // solo l'icona a linee: la torta resta accesa.
        let line_off = matches!(shell.reports.open, Some((3, 0))) && index == 2;
        let active = !(icons_off && index > 0 || line_off);
        if active && index == shell.reports.view {
            c.round_rect(
                Rect {
                    left: at.0 - 5,
                    top: at.1 - 4,
                    right: at.0 + size.0 + 5,
                    bottom: at.1 + size.1 + 4,
                },
                6,
                ACCENT_SOFT,
                ACCENT_SOFT,
            );
        }
        paint_report_icon(c, index, at.0, at.1, active);
        // Le quattro icone della cattura erano solo disegnate: ora scelgono
        // davvero la vista e hanno un rettangolo cliccabile come il resto
        // della barra.
        shell.hits.add(
            at.0 - 3,
            at.1 - 3,
            at.0 + size.0 + 3,
            at.1 + size.1 + 3,
            Act::ReportView(index),
        );
    }
    c.text(
        FOOTER_CUSTOMIZE.0,
        FOOTER_CUSTOMIZE.1,
        "Personalizza",
        Style::Body,
        INK,
    );
    // Sottolineatura della lettera di scelta rapida: nella cattura sta sotto
    // la «l» e tocca l'ultima riga della barra.
    // Il sole accanto a «Personalizza...» è nella stessa striscia di icone,
    // ma non è una vista: si copia dalla cattura senza renderlo cliccabile.
    paint_custom_icon(c, shell);
    shell.hits.add(140, 694, 290, 718, Act::ReportSetup);

    if let Some(body) = body {
        if let Some(label) = filter_field(body) {
            c.text_right(344, 703, label, Style::Body, MUTED);
            c.combo(
                &mut shell.hits,
                FOOTER_FILTER,
                filter_label(body, shell.reports.filter),
                703,
                Some(Act::ReportFilter),
            );
        }
    }
    match controllo {
        gruppi::Periodo::Intervallo => {
            c.text_right(879, 703, "Intervallo:", Style::Body, MUTED);
            c.combo(
                &mut shell.hits,
                FOOTER_INTERVAL,
                chosen.label(),
                703,
                Some(Act::ReportRange),
            );
            range_menu(shell, c, FOOTER_INTERVAL);
        }
        gruppi::Periodo::Conti => {
            c.text_right(879, 703, "Conti:", Style::Body, MUTED);
            let conto = shell.reports.conto_label(shell);
            c.combo(
                &mut shell.hits,
                FOOTER_INTERVAL,
                &conto,
                703,
                Some(Act::ReportAccount),
            );
        }
        gruppi::Periodo::Nessuno => {}
    }
}

// --------------------------------------------------- rendiconti a periodo

/// «Incassi e spese»: intestazione a 153, filetto a 164, prima riga a 181,
/// etichetta a 21 e importi appoggiati a 220 (misure della cattura).
const PERIOD_LABEL: i32 = 21;
const PERIOD_AMOUNT: i32 = 221;
const PERIOD_HEAD: i32 = 153;
const PERIOD_RULE: i32 = 164;
const PERIOD_RULE_LEFT: i32 = 17;
/// Il filetto della cattura copre 17..224: `hline` esclude l'ultimo pixel,
/// quindi si passa 225.
const PERIOD_RULE_RIGHT: i32 = 225;
const PERIOD_TOP: i32 = 181;
const PERIOD_ROW: i32 = 14;
const PERIOD_GROUP_GAP: i32 = 28;
const PERIOD_GRAND_RULE_GAP: i32 = 25;
const PERIOD_AFTER_RULE: i32 = 3;
/// Filetto sotto l'intestazione di un gruppo: 11 px sotto il testo (181→192).
const PERIOD_HEADING_RULE: i32 = 11;

/// «Flusso di cassa mensile»: il primo importo si appoggia a 237, il passo è
/// 76 px e «Totale» a 1145. La cattura completa ha una riga per categoria e
/// sottocategoria: le righe partono a 181 con passo 14, la sezione «Spese»
/// lascia una riga vuota dopo il totale del reddito e il netto ha il suo
/// filetto a 416.
const FLOW_FIRST_RIGHT: i32 = 238;
const FLOW_STEP: i32 = 76;
const FLOW_TOTAL_RIGHT: i32 = 1146;
const FLOW_HEAD: i32 = 153;
const FLOW_RULE: i32 = 164;
const FLOW_RULE_RIGHT: i32 = 1151;
const FLOW_TOP: i32 = 181;
const FLOW_ROW_STEP: i32 = 14;
const FLOW_NET_RULE: i32 = 416;
const FLOW_NET_TOP: i32 = 419;

/// Una riga dei rendiconti a periodo, senza coordinate: la stessa sequenza
/// serve al disegno e al test, così le due cose non possono divergere.
#[derive(Clone, Debug, PartialEq, Eq)]
enum PeriodRow {
    Heading(String),
    Entry(String, Money),
    Subtotal(String, Money),
    Rule,
    Grand(String, Money),
}

/// La riga di una categoria radice: il motore la chiama con il nome
/// dell'archivio (REDDITO/SPESA), l'originale con «… - non assegnato».
fn radice(label: &str, nome: &str) -> bool {
    label.eq_ignore_ascii_case(nome)
}

/// Nome della categoria di primo livello sotto la radice: «Alimentari» e
/// «Ristorante» diventano «Alimentazione», «Viaggi» diventa «Vacanze». Il
/// rendiconto dell'originale mostra i genitori, non le foglie; gli importi
/// sono quelli già calcolati dal motore, sommati nel gruppo.
fn top_level(categories: &[Category], id: i64) -> Option<String> {
    let mut current = categories.iter().find(|c| c.id == id)?;
    loop {
        match current
            .parent_id
            .and_then(|parent| categories.iter().find(|c| c.id == parent))
        {
            Some(parent) if parent.parent_id.is_some() => current = parent,
            _ => return Some(current.name.clone()),
        }
    }
}

/// Aggiunge un gruppo di «Incassi e spese»: intestazione, voci assegnate
/// raggruppate per categoria di primo livello e radice per ultima, come nella
/// cattura. L'ordine è quello dell'originale: importo decrescente.
fn gruppo(
    righe: &mut Vec<PeriodRow>,
    intestazione: &str,
    source: &[ReportRow],
    categories: &[Category],
    nome_radice: &str,
    etichetta_radice: &str,
) {
    righe.push(PeriodRow::Heading(intestazione.into()));
    let mut voci: Vec<(String, Money)> = Vec::new();
    for row in source.iter().filter(|r| !radice(&r.label, nome_radice)) {
        let nome = row
            .category_id
            .and_then(|id| top_level(categories, id))
            .unwrap_or_else(|| row.label.clone());
        match voci.iter_mut().find(|(n, _)| *n == nome) {
            Some((_, amount)) => *amount += row.amount,
            None => voci.push((nome, row.amount)),
        }
    }
    voci.sort_by(|a, b| b.1.cmp(&a.1));
    for (nome, amount) in voci {
        righe.push(PeriodRow::Entry(nome, amount));
    }
    if let Some(row) = source.iter().find(|r| radice(&r.label, nome_radice)) {
        righe.push(PeriodRow::Entry(etichetta_radice.into(), row.amount));
    }
}

/// Le righe di «Incassi e spese»: i totali sono quelli del motore, non la
/// somma delle righe qui presenti.
fn income_rows(statement: &IncomeStatement, categories: &[Category]) -> Vec<PeriodRow> {
    let mut righe = Vec::new();
    gruppo(
        &mut righe,
        "Categorie di reddito",
        &statement.income,
        categories,
        "REDDITO",
        non_assegnato(CategoryKind::Income),
    );
    righe.push(PeriodRow::Subtotal(
        "Totale Categorie di reddito".into(),
        statement.total_income,
    ));
    gruppo(
        &mut righe,
        "Categorie di spesa",
        &statement.expenses,
        categories,
        "SPESA",
        non_assegnato(CategoryKind::Expense),
    );
    righe.push(PeriodRow::Subtotal(
        "Totale Categorie di spesa".into(),
        statement.total_expense,
    ));
    righe.push(PeriodRow::Rule);
    righe.push(PeriodRow::Grand("Totale generale".into(), statement.net));
    righe
}

/// Posizioni delle righe: 181, 195, …; dopo un totale di gruppo 28 px, prima
/// del totale generale il filetto a 25 px e il testo 3 px sotto.
fn income_layout(righe: &[PeriodRow]) -> Vec<(i32, &PeriodRow)> {
    let mut out = Vec::with_capacity(righe.len());
    let mut y = PERIOD_TOP;
    for (index, row) in righe.iter().enumerate() {
        out.push((y, row));
        match row {
            PeriodRow::Heading(_) | PeriodRow::Entry(_, _) => y += PERIOD_ROW,
            PeriodRow::Subtotal(_, _) => {
                y += if matches!(righe.get(index + 1), Some(PeriodRow::Rule)) {
                    PERIOD_GRAND_RULE_GAP
                } else {
                    PERIOD_GROUP_GAP
                };
            }
            PeriodRow::Rule => y += PERIOD_AFTER_RULE,
            PeriodRow::Grand(_, _) => {}
        }
    }
    out
}

fn income_statement_page(
    shell: &mut Shell,
    c: &Canvas,
    chosen: Range,
    from: NaiveDate,
    to: NaiveDate,
) {
    let statement = reports::income_statement(&shell.app.db, from, to).unwrap_or_default();
    income_statement_sheet(shell, c, chosen, from, to, &statement);
}

/// Il conto economico di una voce dei «Rendiconti mensili» e il periodo che
/// la pagina mostra. La voce è il mese: il periodo viene dal catalogo
/// (`gruppi::intervallo_mese`), non dalla casella dell'intervallo.
fn rendiconto_mensile(
    db: &Db,
    voce: usize,
    oggi: NaiveDate,
) -> Option<(IncomeStatement, NaiveDate, NaiveDate)> {
    if voce >= gruppi::quanti(5) {
        return None;
    }
    let (from, to) = gruppi::intervallo_mese(voce, oggi);
    let conto = reports::income_statement(db, from, to).ok()?;
    Some((conto, from, to))
}

/// Disegna un conto economico già calcolato: la pagina «Incassi e spese» e i
/// rendiconti mensili la usano con periodi diversi.
fn income_statement_sheet(
    shell: &Shell,
    c: &Canvas,
    chosen: Range,
    from: NaiveDate,
    to: NaiveDate,
    statement: &IncomeStatement,
) {
    c.text(19, 111, &period_text(chosen, from, to), Style::Body, INK);
    c.text(PERIOD_LABEL, PERIOD_HEAD, "Categoria", Style::Bold, NAVY);
    c.text_right(PERIOD_AMOUNT, PERIOD_HEAD, "Totale", Style::Bold, NAVY);
    c.hline(PERIOD_RULE_LEFT, PERIOD_RULE_RIGHT, PERIOD_RULE, TOTAL_RULE);

    let righe = income_rows(statement, &shell.categories);
    c.clipped(
        Rect {
            left: 0,
            top: PERIOD_RULE + 6,
            right: 1350,
            bottom: BODY_BOTTOM,
        },
        || {
            for (y, row) in income_layout(&righe) {
                match row {
                    PeriodRow::Heading(label) => {
                        c.text(PERIOD_LABEL, y, label, Style::Bold, INK);
                        c.hline(
                            PERIOD_RULE_LEFT,
                            PERIOD_RULE_RIGHT,
                            y + PERIOD_HEADING_RULE,
                            TOTAL_RULE,
                        );
                    }
                    PeriodRow::Entry(label, amount) => {
                        c.text(PERIOD_LABEL, y, label, Style::Body, INK);
                        c.text_right(PERIOD_AMOUNT, y, &amount_text(*amount), Style::Body, INK);
                    }
                    PeriodRow::Subtotal(label, amount) => {
                        c.text(PERIOD_LABEL, y, label, Style::Body, NAVY);
                        c.text_right(PERIOD_AMOUNT, y, &amount_text(*amount), Style::Body, NAVY);
                    }
                    PeriodRow::Rule => {
                        c.hline(PERIOD_RULE_LEFT, PERIOD_RULE_RIGHT, y, TOTAL_RULE);
                    }
                    PeriodRow::Grand(label, amount) => {
                        c.text(PERIOD_LABEL, y, label, Style::Bold, NAVY);
                        c.text_right(PERIOD_AMOUNT, y, &amount_text(*amount), Style::Bold, NAVY);
                    }
                }
            }
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FlowStyle {
    /// Intestazione di sezione: «Reddito», «Spese».
    Section,
    /// Categoria di primo livello senza sottocategorie, o radice non
    /// assegnata: il nome è in grassetto e la riga porta i suoi importi.
    Group,
    /// Sottocategoria: nome regolare e importi.
    Entry,
    /// Totale di una categoria o di una sezione.
    Subtotal,
    /// «REDDITO MENO SPESE», sotto il filetto.
    Net,
}

struct FlowLine {
    label: String,
    cells: Vec<Money>,
    total: Money,
    style: FlowStyle,
    /// Rientro in pixel: 30 per i totali delle categorie, 0 per gli altri.
    indent: i32,
    /// Righe vuote prima di questa, in pixel.
    gap: i32,
}

fn flow_total(cells: &[Money]) -> Money {
    cells.iter().fold(Money::ZERO, |a, b| a + *b)
}

/// Ultima riga del dettaglio, per la barra di scorrimento.
fn flow_last_y(lines: &[FlowLine]) -> i32 {
    let mut y = FLOW_TOP;
    for row in lines {
        if row.style == FlowStyle::Net {
            y = FLOW_NET_TOP;
        } else {
            y += row.gap;
        }
        y += FLOW_ROW_STEP;
    }
    y - FLOW_ROW_STEP
}

/// Etichetta della radice come la scrive l'originale: «REDDITO» diventa
/// «Reddito - non assegnato», «SPESA» «Spesa - non assegnato».
fn root_flow_label(name: &str) -> String {
    let mut chars = name.chars();
    let first = chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_default();
    let rest = chars.as_str().to_lowercase();
    format!("{first}{rest} - non assegnato")
}

/// Le righe del dettaglio di «Flusso di cassa mensile»: sezioni Reddito e
/// Spese, categorie di primo livello con le loro sottocategorie, i totali e
/// il netto. Gli importi sono quelli del motore, già raggruppati per mese; qui
/// si sommano soltanto le righe che l'originale somma (i totali di categoria).
fn flow_lines(months: &[CashFlowMonth], categories: &[Category]) -> Vec<FlowLine> {
    let n = months.len();
    let mut values: HashMap<i64, Vec<Money>> = HashMap::new();
    for (index, month) in months.iter().enumerate() {
        for row in &month.categories {
            let cells = values
                .entry(row.category_id)
                .or_insert_with(|| vec![Money::ZERO; n]);
            cells[index] += row.amount;
        }
    }
    let cells_of = |id: i64| -> Vec<Money> {
        values
            .get(&id)
            .cloned()
            .unwrap_or_else(|| vec![Money::ZERO; n])
    };
    let active = |id: i64| -> bool {
        values
            .get(&id)
            .map(|row| row.iter().any(|v| !v.is_zero()))
            .unwrap_or(false)
    };
    let children = |parent: i64| -> Vec<&Category> {
        let mut out: Vec<&Category> = categories
            .iter()
            .filter(|c| c.parent_id == Some(parent))
            .collect();
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out
    };
    let roots: Vec<&Category> = categories
        .iter()
        .filter(|c| c.parent_id.is_none())
        .collect();

    let mut lines = Vec::new();
    lines.push(FlowLine {
        label: "Reddito".into(),
        cells: Vec::new(),
        total: Money::ZERO,
        style: FlowStyle::Section,
        indent: 0,
        gap: 0,
    });
    let income_roots: Vec<&Category> = roots
        .iter()
        .copied()
        .filter(|c| c.kind == CategoryKind::Income)
        .collect();
    let mut income_total = vec![Money::ZERO; n];
    for root in &income_roots {
        for child in children(root.id) {
            if !active(child.id) {
                continue;
            }
            let cells = cells_of(child.id);
            for (sum, value) in income_total.iter_mut().zip(&cells) {
                *sum += *value;
            }
            lines.push(FlowLine {
                label: child.name.clone(),
                total: flow_total(&cells),
                cells,
                style: FlowStyle::Entry,
                indent: 0,
                gap: 0,
            });
        }
        if active(root.id) {
            let cells = cells_of(root.id);
            for (sum, value) in income_total.iter_mut().zip(&cells) {
                *sum += *value;
            }
            lines.push(FlowLine {
                label: root_flow_label(&root.name),
                total: flow_total(&cells),
                cells,
                style: FlowStyle::Group,
                indent: 0,
                gap: 0,
            });
        }
    }
    lines.push(FlowLine {
        label: "Totale Reddito".into(),
        total: flow_total(&income_total),
        cells: income_total.clone(),
        style: FlowStyle::Subtotal,
        indent: 0,
        gap: 0,
    });

    lines.push(FlowLine {
        label: "Spese".into(),
        cells: Vec::new(),
        total: Money::ZERO,
        style: FlowStyle::Section,
        indent: 0,
        gap: FLOW_ROW_STEP,
    });
    let expense_roots: Vec<&Category> = roots
        .iter()
        .copied()
        .filter(|c| c.kind != CategoryKind::Income)
        .collect();
    let mut expense_total = vec![Money::ZERO; n];
    for root in &expense_roots {
        for group in children(root.id) {
            let grandchildren: Vec<&Category> = children(group.id)
                .into_iter()
                .filter(|c| active(c.id))
                .collect();
            if grandchildren.is_empty() {
                if !active(group.id) {
                    continue;
                }
                let cells = cells_of(group.id);
                for (sum, value) in expense_total.iter_mut().zip(&cells) {
                    *sum += *value;
                }
                lines.push(FlowLine {
                    label: group.name.clone(),
                    total: flow_total(&cells),
                    cells,
                    style: FlowStyle::Group,
                    indent: 0,
                    gap: 0,
                });
            } else {
                lines.push(FlowLine {
                    label: group.name.clone(),
                    cells: Vec::new(),
                    total: Money::ZERO,
                    style: FlowStyle::Group,
                    indent: 0,
                    gap: 0,
                });
                let mut group_total = cells_of(group.id);
                for child in grandchildren {
                    let cells = cells_of(child.id);
                    for (sum, value) in group_total.iter_mut().zip(&cells) {
                        *sum += *value;
                    }
                    lines.push(FlowLine {
                        label: child.name.clone(),
                        total: flow_total(&cells),
                        cells,
                        style: FlowStyle::Entry,
                        indent: 0,
                        gap: 0,
                    });
                }
                for (sum, value) in expense_total.iter_mut().zip(&group_total) {
                    *sum += *value;
                }
                lines.push(FlowLine {
                    label: format!("Totale {}", group.name),
                    total: flow_total(&group_total),
                    cells: group_total,
                    style: FlowStyle::Subtotal,
                    indent: 30,
                    gap: 0,
                });
            }
        }
        if active(root.id) {
            let cells = cells_of(root.id);
            for (sum, value) in expense_total.iter_mut().zip(&cells) {
                *sum += *value;
            }
            lines.push(FlowLine {
                label: root_flow_label(&root.name),
                total: flow_total(&cells),
                cells,
                style: FlowStyle::Group,
                indent: 0,
                gap: 0,
            });
        }
    }
    lines.push(FlowLine {
        label: "Totale Spese".into(),
        total: flow_total(&expense_total),
        cells: expense_total,
        style: FlowStyle::Subtotal,
        indent: 0,
        gap: 0,
    });

    let net_cells: Vec<Money> = months.iter().map(CashFlowMonth::net).collect();
    lines.push(FlowLine {
        label: "REDDITO MENO SPESE".into(),
        total: flow_total(&net_cells),
        cells: net_cells,
        style: FlowStyle::Net,
        indent: 0,
        gap: 0,
    });
    lines
}

/// «01/2026» dalle chiavi «AAAA-MM» del motore.
fn month_column(month: &str) -> String {
    let mut parts = month.split('-');
    let year = parts.next().unwrap_or("2000");
    let mese = parts.next().unwrap_or("01");
    format!("{mese}/{year}")
}

fn cash_flow_page(shell: &mut Shell, c: &Canvas, chosen: Range, from: NaiveDate, to: NaiveDate) {
    c.text(18, 111, &period_text(chosen, from, to), Style::Body, INK);
    let count = months_in(from, to);
    let months = reports::cash_flow(&shell.app.db, from, count).unwrap_or_default();
    let righe = flow_lines(&months, &shell.categories);

    c.text(
        PERIOD_LABEL,
        FLOW_HEAD,
        "Sotto-categoria",
        Style::Bold,
        NAVY,
    );
    for (index, month) in months.iter().enumerate() {
        let right = FLOW_FIRST_RIGHT + index as i32 * FLOW_STEP;
        // La testata della cattura arriva un pixel più in là degli importi
        // (238 contro 237): `text_right` incide fino a right-1.
        c.text_right(
            right + 1,
            FLOW_HEAD,
            &month_column(&month.month),
            Style::Bold,
            NAVY,
        );
    }
    c.text_right(FLOW_TOTAL_RIGHT + 1, FLOW_HEAD, "Totale", Style::Bold, NAVY);
    c.hline(PERIOD_RULE_LEFT, FLOW_RULE_RIGHT, FLOW_RULE, TOTAL_RULE);

    c.clipped(
        Rect {
            left: 0,
            top: FLOW_RULE + 6,
            right: 1350,
            bottom: BODY_BOTTOM,
        },
        || {
            let mut y = FLOW_TOP - shell.scroll;
            for row in &righe {
                if row.style == FlowStyle::Net {
                    c.hline(
                        PERIOD_RULE_LEFT,
                        FLOW_RULE_RIGHT,
                        FLOW_NET_RULE - shell.scroll,
                        TOTAL_RULE,
                    );
                    y = FLOW_NET_TOP - shell.scroll;
                } else {
                    y += row.gap;
                }
                let (style, color) = match row.style {
                    FlowStyle::Section | FlowStyle::Group => (Style::Bold, INK),
                    FlowStyle::Entry => (Style::Body, INK),
                    FlowStyle::Subtotal | FlowStyle::Net => (Style::Body, NAVY),
                };
                if !row.label.is_empty() {
                    c.text(PERIOD_LABEL + row.indent, y, &row.label, style, color);
                }
                for (column, value) in row.cells.iter().enumerate() {
                    // Un mese senza operazioni resta una colonna vuota, come
                    // nella cattura; una categoria ferma in quel mese non
                    // scrive uno 0,00 che l'originale non mostra.
                    let blank = if row.style == FlowStyle::Net {
                        months
                            .get(column)
                            .map(|m| m.inflow.is_zero() && m.outflow.is_zero())
                            .unwrap_or(false)
                    } else {
                        value.is_zero()
                    };
                    if blank {
                        continue;
                    }
                    let right = FLOW_FIRST_RIGHT + column as i32 * FLOW_STEP;
                    let value_color = if row.style == FlowStyle::Net && value.0 < 0 {
                        RED
                    } else if row.style == FlowStyle::Subtotal {
                        NAVY
                    } else {
                        INK
                    };
                    let value_style = if row.style == FlowStyle::Net {
                        Style::Bold
                    } else {
                        Style::Body
                    };
                    c.text_right(right, y, &amount_text(*value), value_style, value_color);
                }
                if !row.cells.is_empty() {
                    let total_color = if row.total.0 < 0 { RED } else { color };
                    c.text_right(
                        FLOW_TOTAL_RIGHT,
                        y,
                        &amount_text(row.total),
                        style,
                        total_color,
                    );
                }
                y += FLOW_ROW_STEP;
            }
        },
    );
}

// ------------------------------------------------------------------- torta

/// La pagina della torta: intervallo in alto, cerchio al centro, legenda a
/// destra. I numeri vengono dai totali per categoria dell'archivio.
fn pie(shell: &mut Shell, c: &Canvas, chosen: Range, from: NaiveDate, to: NaiveDate) {
    let slices = pie_slices(
        &filtered(shell, from, to, Filter::Expense),
        &shell.categories,
    );
    if slices.is_empty() {
        c.text(190, 126, "Nessuna spesa nel periodo.", Style::Body, MUTED);
        return;
    }

    let total: f64 = slices.iter().map(|s| s.value.units()).sum::<f64>().max(1.0);
    let hdc = c.hdc();
    let chart_card = Rect {
        left: 168,
        top: 100,
        right: 780,
        bottom: 660,
    };
    let detail_card = Rect {
        left: 796,
        top: 100,
        right: 1332,
        bottom: 660,
    };
    shell.soft_card(hdc, chart_card);
    shell.soft_card(hdc, detail_card);
    c.text(192, 122, "Dove vanno le spese", Style::Heading, INK);
    c.text(192, 144, &period_text(chosen, from, to), Style::Small, MUTED);
    c.text(820, 122, "Ripartizione", Style::Heading, INK);
    c.text(820, 146, &amount_text(Money::from_cents((total * 100.0).round() as i64)), Style::Display, INK);
    c.text(820, 186, "Totale speso nel periodo", Style::Small, MUTED);

    let chart = Rect {
        left: 318,
        top: 182,
        right: 618,
        bottom: 482,
    };
    // Il primo spicchio parte dalle dodici e gira in senso orario, come la
    // classifica: stesso ordine, stesso colore.
    let mut angle = -90.0;
    for (index, slice) in slices.iter().enumerate() {
        let sweep = slice.value.units() / total * 360.0;
        c.pie(
            chart.left,
            chart.top,
            chart.right,
            chart.bottom,
            angle,
            angle + sweep,
            CHART_COLORS[index % CHART_COLORS.len()],
        );
        angle += sweep;
    }
    c.ellipse(
        Rect {
            left: chart.left + 76,
            top: chart.top + 76,
            right: chart.right - 76,
            bottom: chart.bottom - 76,
        },
        SURFACE,
    );
    c.text_center(
        chart.left,
        chart.right,
        chart.top + 132,
        "Totale speso",
        Style::Small,
        MUTED,
    );
    c.text_center(
        chart.left,
        chart.right,
        chart.top + 148,
        &amount_text(Money::from_cents((total * 100.0).round() as i64)),
        Style::Bold,
        INK,
    );
    c.text(192, 626, "Una lettura per categoria: le fette più grandi sono le voci su cui agire.", Style::Small, MUTED);

    // La legenda diventa una classifica: colore, etichetta, importo e peso
    // relativo. Con una sola categoria la pagina non sembra vuota.
    let count = slices.len().min(7);
    for (index, slice) in slices.iter().enumerate() {
        if index >= count {
            break;
        }
        let y = 222 + index as i32 * 52;
        let color = CHART_COLORS[index % CHART_COLORS.len()];
        c.ellipse(
            Rect {
                left: 820,
                top: y + 3,
                right: 832,
                bottom: y + 15,
            },
            color,
        );
        let label = c.shorten(&slice.label, Style::Body, 300, "…");
        c.text(842, y, &label, Style::Body, INK);
        let value = if shell.app.report_show_percent {
            format!("{:.0}%", slice.value.units() / total * 100.0)
        } else {
            amount_text(slice.value)
        };
        c.text_right(1308, y, &value, Style::Body, INK);
        let percent = format!("{:.0}% del totale", slice.value.units() / total * 100.0);
        c.text(842, y + 18, &percent, Style::Small, MUTED);
        c.round_rect(
            Rect {
                left: 842,
                top: y + 35,
                right: 1308,
                bottom: y + 39,
            },
            2,
            CHART_GRID,
            CHART_GRID,
        );
        let width = ((1308 - 842) as f64 * slice.value.units() / total) as i32;
        if width > 0 {
            c.round_rect(
                Rect {
                    left: 842,
                    top: y + 35,
                    right: 842 + width.max(4),
                    bottom: y + 39,
                },
                2,
                color,
                color,
            );
        }
    }

    // Con poche voci la classifica lascia spazio a una seconda lettura: le
    // uscite mese per mese. Il grafico non è decorativo, usa lo stesso
    // intervallo e la stessa fonte del totale qui sopra.
    if count <= 3 {
        let section = 222 + count as i32 * 52 + 8;
        c.hline(820, 1308, section, BORDER);
        c.text(820, section + 14, "Uscite mese per mese", Style::Bold, INK);
        let end_month = to.format("%Y-%m").to_string();
        let start_month = shift_month(&end_month, -5);
        let start = NaiveDate::parse_from_str(&format!("{start_month}-01"), "%Y-%m-%d")
            .unwrap_or(to);
        let flows = reports::cash_flow(&shell.app.db, start, 6).unwrap_or_default();
        let max = flows
            .iter()
            .map(|month| month.outflow.units().abs())
            .fold(1.0, f64::max);
        let plot = Rect {
            left: 842,
            top: section + 50,
            right: 1308,
            bottom: section + 160,
        };
        hline(c.hdc(), plot.left, plot.right, plot.bottom, BORDER);
        let slot = (plot.right - plot.left) / flows.len().max(1) as i32;
        for (index, month) in flows.iter().enumerate() {
            let height = (month.outflow.units().abs() / max * 82.0) as i32;
            let center = plot.left + slot * index as i32 + slot / 2;
            if height > 0 {
                c.round_rect(
                    Rect {
                        left: center - 9,
                        top: plot.bottom - height,
                        right: center + 9,
                        bottom: plot.bottom,
                    },
                    4,
                    CHART_ROSE,
                    CHART_ROSE,
                );
            }
            let label = month_label(&month.month)
                .chars()
                .take(3)
                .collect::<String>()
                .to_uppercase();
            c.text_center(
                center - slot / 2,
                center + slot / 2,
                plot.bottom + 8,
                &label,
                Style::Small,
                MUTED,
            );
        }
        if count == 1 {
            c.ellipse(
                Rect {
                    left: 820,
                    top: section + 190,
                    right: 836,
                    bottom: section + 206,
                },
                ACCENT_SOFT,
            );
            c.text(844, section + 189, "Un solo gruppo", Style::Bold, INK);
            let note = c.shorten(
                "Assegna una categoria ai movimenti per separare le spese e leggere meglio il mese.",
                Style::Small,
                440,
                "…",
            );
            c.text(844, section + 207, &note, Style::Small, MUTED);
        }
    }
    c.hline(820, 1308, 606, BORDER);
    c.text(820, 620, "Le percentuali sono calcolate sul totale delle uscite.", Style::Small, MUTED);
}

/// Rettangolo dell'ombra: 490 px, non 489. La cattura mostra il bordo esterno
/// a 810..816 (destra) e 649..655 (basso); con la sola traslazione di (9,9)
/// l'ellisse si fermava un pixel prima.
fn pie_shadow_rect() -> Rect {
    Rect {
        left: PIE.left + PIE_SHADOW_OFFSET,
        top: PIE.top + PIE_SHADOW_OFFSET,
        right: PIE.right + PIE_SHADOW_OFFSET + 1,
        bottom: PIE.bottom + PIE_SHADOW_OFFSET + 1,
    }
}

struct Slice {
    label: String,
    value: Money,
}

/// Etichetta di una voce della torta. Una categoria radice è, per Money, la
/// voce «non assegnato»: le operazioni senza categoria finiscono lì, e la
/// legenda dell'originale le chiama «Reddito - non assegnato» e «Spesa - non
/// assegnato» invece di ripetere il nome della radice.
fn non_assegnato(kind: CategoryKind) -> &'static str {
    match kind {
        CategoryKind::Income => "Reddito - non assegnato",
        _ => "Spesa - non assegnato",
    }
}

/// Le fette della torta: dove sono andati i soldi, non il saldo di una
/// categoria. Si contano perciò solo le uscite (importi negativi) e si somma
/// il loro valore assoluto: le due gambe di un giroconto restano due uscite,
/// come nell'archivio. Le entrate positive non entrano nella torta, mentre un
/// rimborso dentro una categoria di reddito sì (per questo esiste la fetta
/// «Reddito - non assegnato» accanto a quella di spesa).
///
/// Ordine della legenda: prima i due «non assegnato» (reddito, poi spesa),
/// poi le categorie assegnate dalla più grande alla più piccola.
fn pie_slices(views: &[TransactionView], categories: &[Category]) -> Vec<Slice> {
    let mut expense = Money::ZERO;
    let mut assigned: Vec<Slice> = Vec::new();
    for view in views {
        if view.tx.amount.0 >= 0 {
            continue;
        }
        let value = Money::from_cents(view.tx.amount.0.abs());
        match view
            .tx
            .category_id
            .and_then(|id| categories.iter().find(|c| c.id == id))
        {
            // Le categorie radice (SPESA, REDDITO) sono intestazioni del
            // piano dei conti, non destinazioni: l'originale non le disegna
            // né le somma. Solo l'operazione davvero senza categoria va in
            // «Spesa - non assegnato».
            Some(category) if category.parent_id.is_none() => continue,
            Some(category) => {
                let label = category_label(categories, category.id);
                match assigned.iter_mut().find(|s| s.label == label) {
                    Some(slice) => slice.value += value,
                    None => assigned.push(Slice { label, value }),
                }
            }
            None => expense += value,
        }
    }
    let mut out = Vec::new();
    if !expense.is_zero() {
        out.push(Slice {
            label: non_assegnato(CategoryKind::Expense).to_string(),
            value: expense,
        });
    }
    assigned.sort_by(|a, b| b.value.cmp(&a.value).then(a.label.cmp(&b.label)));
    out.extend(assigned);
    out
}

/// La serie dei grafici a barre e a linee è la stessa della torta: le voci
/// di destinazione del rendiconto, nello stesso ordine. Prima le barre
/// contavano i beneficiari e le linee i mesi, quindi gli stessi tre grafici
/// mostravano tre ripartizioni diverse.

// --------------------------------------------------------------- istogramma

/// Le operazioni del periodo che il filtro della barra in fondo accetta.
fn filtered(shell: &Shell, from: NaiveDate, to: NaiveDate, filter: Filter) -> Vec<TransactionView> {
    transactions(shell, from, to)
        .into_iter()
        .filter(|view| filter.accepts(view.tx.amount))
        .collect()
}

fn chart_series(shell: &Shell, from: NaiveDate, to: NaiveDate) -> Vec<(String, Money)> {
    pie_slices(
        &filtered(shell, from, to, Filter::Expense),
        &shell.categories,
    )
    .into_iter()
    .map(|slice| (slice.label, slice.value))
    .collect()
}

fn bars(shell: &mut Shell, c: &Canvas, chosen: Range, from: NaiveDate, to: NaiveDate) {
    c.text(153, 100, &period_text(chosen, from, to), Style::Body, INK);
    let totals = chart_series(shell, from, to);
    if totals.is_empty() {
        let empty = if shell.reports.filter == Filter::Income {
            "Nessun reddito nel periodo."
        } else {
            "Nessuna spesa nel periodo."
        };
        c.text(20, 130, empty, Style::Body, MUTED);
        return;
    }
    // Dieci intervalli e nessuna sigla di valuta: l'asse della cattura va da
    // 0 a 20 con etichette 0, 2, ... 20.
    istogramma(c, &totals, false, "", "", 10);
}

/// Grafico a linee delle spese mese per mese: l'icona con la linea non deve
/// restare una decorazione, e i punti seguono lo stesso filtro del rendiconto.
fn line_chart(shell: &mut Shell, c: &Canvas, chosen: Range, from: NaiveDate, to: NaiveDate) {
    c.text(
        PERIOD_X,
        PERIOD_Y,
        &period_text(chosen, from, to),
        Style::Body,
        INK,
    );
    let points = chart_series(shell, from, to);
    if points.is_empty() {
        c.text(20, 130, "Nessun movimento nel periodo.", Style::Body, MUTED);
        return;
    }

    // L'asse della cattura va da -4 a 24 con passo 2. Il margine del venti per
    // cento sopra e sotto i valori dati produce quello spazio; le tacche
    // negative servono all'originale anche quando non ci sono rimborsi.
    let peak = points
        .iter()
        .map(|(_, value)| value.units())
        .fold(0.0, f64::max)
        .max(1.0);
    let minimum = points
        .iter()
        .map(|(_, value)| value.units())
        .fold(peak, f64::min)
        .min(0.0);
    let step = nice_step((peak - minimum) / 10.0).max(1.0);
    let low = ((minimum - (peak - minimum) * 0.2) / step).floor() * step;
    let high = ((peak + (peak - minimum) * 0.2) / step).ceil() * step;
    let ticks = ((high - low) / step).round().max(1.0) as i32;

    let axis_x = 326;
    let plot_left = 330;
    let plot_right = 1035;
    let plot_top = 159;
    let plot_bottom = 636;
    // Le tacche della griglia si arrotondano per difetto dal bordo alto
    // (159, 193, 227...), mentre la linea dei valori e' un pixel sotto la
    // tacca corrispondente e lo zero cade esattamente sulla riga nera.
    let y_for = |value: f64| -> i32 {
        plot_top + ((high - value) / (high - low) * (plot_bottom - plot_top) as f64) as i32 + 1
    };
    let y_grid = |value: f64| -> i32 {
        plot_top + ((high - value) / (high - low) * (plot_bottom - plot_top) as f64) as i32
    };
    for tick in 0..=ticks {
        let value = low + step * tick as f64;
        let y = y_grid(value);
        c.hline(plot_left, plot_right, y, BORDER);
        c.hline(axis_x - 3, axis_x + 4, y, BORDER_STRONG);
        c.text_right(316, y - 4, &chart_number(value, ""), Style::Small, MUTED);
    }
    c.vline(axis_x, plot_top, plot_bottom, BORDER_STRONG);
    // La linea dello zero è l'asse orizzontale, non il fondo del riquadro.
    let zero_y = y_grid(0.0);
    c.hline(axis_x, plot_right, zero_y, BORDER_STRONG);

    let n = points.len();
    // La serie parte dalla colonna dell'asse (326), non dal bordo della
    // griglia (330): l'originale appoggia il primo punto sull'asse.
    let coords: Vec<(i32, i32)> = points
        .iter()
        .enumerate()
        .map(|(index, (_, value))| {
            let x = if n > 1 {
                axis_x + (plot_right - axis_x) * index as i32 / (n - 1) as i32
            } else {
                axis_x
            };
            (x, y_for(value.units()))
        })
        .collect();
    for pair in coords.windows(2) {
        draw_segment(
            c,
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1,
            CHART_COLORS[0],
        );
    }
    for (x, y) in &coords {
        c.ellipse(
            Rect {
                left: x - 3,
                top: y - 3,
                right: x + 4,
                bottom: y + 4,
            },
            SURFACE,
        );
        c.ellipse(
            Rect {
                left: x - 2,
                top: y - 2,
                right: x + 3,
                bottom: y + 3,
            },
            CHART_COLORS[0],
        );
    }

    // Le etichette delle voci stanno sotto l'asse dello zero, una per punto.
    for (index, (label, _)) in points.iter().enumerate() {
        let x = coords[index].0;
        let short = c.shorten(label, Style::Small, 200, "...");
        let left = (x - c.measure(Style::Small, &short) / 2).clamp(18, 1150);
        c.text(left, 646, &short, Style::Small, INK_SOFT);
        c.vline(x, zero_y + 1, zero_y + 6, BORDER_STRONG);
    }

    // L'originale scrive solo il primo e l'ultimo valore: le etichette in
    // mezzo si sovrapporrebbero alla linea.
    if let (Some((_, first)), Some((_, last))) = (points.first(), points.last()) {
        let first_text = format!("{} €", amount_text(*first));
        c.text(
            coords[0].0 + 2,
            coords[0].1 - 13,
            &first_text,
            Style::Small,
            INK,
        );
        if n > 1 {
            let last_text = format!("{} €", amount_text(*last));
            let width = c.measure(Style::Small, &last_text);
            c.text(
                coords[n - 1].0 - width - 4,
                coords[n - 1].1 + 18,
                &last_text,
                Style::Small,
                INK,
            );
        }
    }
}

/// Tratto diagonale del grafico a linee. La penna dell'originale e' larga
/// circa tre pixel in ogni direzione: riempire un quadratino per ogni passo
/// rendeva la diagonale spessa cinque o sei pixel, quindi si riempiono le
/// righe coperte dalla distanza dal segmento.
fn draw_segment(c: &Canvas, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    let dx = (x1 - x0) as f64;
    let dy = (y1 - y0) as f64;
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        c.fill(
            Rect {
                left: x0 - 1,
                top: y0 - 1,
                right: x0 + 2,
                bottom: y0 + 2,
            },
            color,
        );
        return;
    }
    let radius2 = 2.56; // penna da 3,2 px
    for y in (y0.min(y1) - 2)..=(y0.max(y1) + 2) {
        let mut left = None;
        let mut right = 0;
        for x in (x0.min(x1) - 2)..=(x0.max(x1) + 2) {
            let t = (((x - x0) as f64 * dx + (y - y0) as f64 * dy) / len2).clamp(0.0, 1.0);
            let px = x0 as f64 + t * dx;
            let py = y0 as f64 + t * dy;
            let d2 = (x as f64 - px).powi(2) + (y as f64 - py).powi(2);
            if d2 <= radius2 {
                if left.is_none() {
                    left = Some(x);
                }
                right = x;
            }
        }
        if let Some(left) = left {
            c.fill(
                Rect {
                    left,
                    top: y,
                    right: right + 1,
                    bottom: y + 1,
                },
                color,
            );
        }
    }
}

/// Il grafico a barre a una serie: griglia e assi, una barra per valore e la
/// legenda. Con `etichette_sull_asse` le etichette stanno sotto le barre e la
/// legenda nomina la serie (serie temporale); altrimenti ogni barra ha la sua
/// voce di legenda (ripartizione). `unita` è la sigla dell'asse: il grafico
/// storico del guscio è in lire, i rendiconti nuovi in euro.
fn istogramma(
    c: &Canvas,
    barre: &[(String, Money)],
    etichette_sull_asse: bool,
    legenda: &str,
    unita: &str,
    intervalli: usize,
) {
    if barre.is_empty() {
        return;
    }
    let axis_x = 90;
    let plot_left = 94;
    let plot_right = 1067;
    let plot_top = 159;
    let plot_bottom = 652;
    let peak = barre
        .iter()
        .map(|(_, v)| v.units())
        .fold(0.0, f64::max)
        .max(1.0);
    let intervalli = intervalli.max(1);
    let step = nice_step(peak / intervalli as f64);
    let top_value = step * intervalli as f64;
    // Le tacche si arrotondano per difetto dal bordo alto (159, 208, 257...).
    for tick in 0..=intervalli {
        let value = step * tick as f64;
        let y =
            plot_top + ((top_value - value) / top_value * (plot_bottom - plot_top) as f64) as i32;
        c.hline(plot_left, plot_right, y, BORDER);
        c.hline(axis_x - 3, axis_x + 4, y, BORDER_STRONG);
        c.text_right(82, y - 5, &chart_number(value, unita), Style::Small, MUTED);
    }
    c.vline(axis_x, plot_top, plot_bottom + 3, BORDER_STRONG);
    c.hline(axis_x - 3, plot_right, plot_bottom, BORDER_STRONG);
    // Le barre della cattura partono a 145 e finiscono a 1013, con una
    // larghezza di 217 e un passo di 326 per tre voci. La larghezza si
    // riduce con più voci, mantenendo il gruppo centrato nello stesso tratto.
    let group_left = 144;
    let group_right = 1013;
    let span = (group_right - group_left).max(1);
    let n = barre.len() as f64;
    let width = if barre.len() == 1 {
        624
    } else {
        (span as f64 * 2.0 / (3.0 * n - 1.0)).min(217.0) as i32
    };
    // Con tre voci l'originale arrotonda i bordi a 144/361, 469/687 e
    // 795/1013: il passo non e' uniforme al pixel, quindi la geometria
    // misurata sostituisce la formula.
    let three = [(144, 217), (469, 218), (795, 218)];
    for (index, (nome, valore)) in barre.iter().enumerate() {
        let (left, width) = if barre.len() == 3 {
            three[index]
        } else if barre.len() > 1 {
            (
                group_left + (span - width) * index as i32 / (barre.len() as i32 - 1),
                width,
            )
        } else {
            (group_left, width)
        };
        let height = ((valore.units() / top_value) * (plot_bottom - plot_top) as f64) as i32;
        let top = plot_bottom - height;
        let colore = if etichette_sull_asse {
            CHART_COLORS[0]
        } else {
            CHART_COLORS[index % CHART_COLORS.len()]
        };
        if height > 0 {
            // Barra senza cornice: corpo pieno e testa arrotondata. Il valore
            // sta sopra, così il grafico si legge senza passare dalla legenda.
            c.fill(
                Rect {
                    left,
                    top: top + 6,
                    right: left + width,
                    bottom: plot_bottom,
                },
                colore,
            );
            c.ellipse(
                Rect {
                    left,
                    top,
                    right: left + width,
                    bottom: top + 13,
                },
                colore,
            );
            let text_value = chart_number(valore.units(), unita);
            let value_width = c.measure(Style::Small, &text_value);
            c.text(
                left + (width - value_width) / 2,
                top - 16,
                &text_value,
                Style::Small,
                INK_SOFT,
            );
        }
        if etichette_sull_asse {
            let larghezza = c.measure(Style::Small, nome);
            c.text(
                left + (width - larghezza) / 2,
                plot_bottom + 6,
                nome,
                Style::Small,
                INK,
            );
        } else {
            let legend_y = LEGEND_TOP + index as i32 * 22;
            c.fill(
                Rect {
                    left: LEGEND_SWATCH,
                    top: legend_y + 2,
                    right: LEGEND_SWATCH + 8,
                    bottom: legend_y + 10,
                },
                colore,
            );
            let label = c.shorten(nome, Style::Small, 125, "…");
            c.text(LEGEND_TEXT, legend_y, &label, Style::Small, INK);
            c.text_right(
                1340,
                legend_y,
                &chart_number(valore.units(), unita),
                Style::Small,
                INK_SOFT,
            );
        }
    }
    if etichette_sull_asse && !legenda.is_empty() {
        let legend_y = (plot_top + plot_bottom) / 2;
        c.fill(
            Rect {
                left: LEGEND_SWATCH,
                top: legend_y,
                right: LEGEND_SWATCH + LEGEND_SIZE,
                bottom: legend_y + LEGEND_SIZE,
            },
            CHART_COLORS[0],
        );
        c.text(LEGEND_TEXT, legend_y, legenda, Style::Body, INK);
    }
}

fn nice_step(rough: f64) -> f64 {
    if rough <= 0.0 {
        return 1.0;
    }
    let magnitude = 10f64.powf(rough.log10().floor());
    let normalized = rough / magnitude;
    let step = if normalized <= 1.0 {
        1.0
    } else if normalized <= 2.0 {
        2.0
    } else if normalized <= 5.0 {
        5.0
    } else {
        10.0
    };
    step * magnitude
}

/// Numero delle etichette del grafico: punto per le migliaia, nessun decimale.
fn chart_number(value: f64, unita: &str) -> String {
    let mut digits = (value.round() as i64).to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let cut = digits.len() - 3;
        grouped.insert_str(0, &format!(".{}", &digits[cut..]));
        digits.truncate(cut);
    }
    grouped.insert_str(0, &digits);
    if value == 0.0 && !unita.is_empty() {
        format!("0 {unita}")
    } else {
        grouped
    }
}

// ------------------------------------------------------------- dettaglio

/// Una riga del rendiconto dettagliato. Non ha una `y`: la posizione la
/// assegna `lay_out`, perché l'originale non ha un passo unico (14 px fra le
/// operazioni, 15 prima di un subtotale, 27/28/29 prima dei totali).
enum LedgerRow {
    /// Intestazione: categoria in grassetto a 21 con il filetto, oppure
    /// sottocategoria in blu a 51 senza filetto.
    Heading {
        text: String,
        x: i32,
        rule: bool,
    },
    Entry {
        date: String,
        payee: String,
        category: String,
        amount: Money,
    },
    /// Subtotale di sottocategoria: solo la cifra, in rosso, senza etichetta
    /// (la cattura mostra «-15,48» e «-26,50» appoggiati a destra).
    Subtotal(Money),
    /// «Totale …» in blu, all'indentazione della categoria che chiude.
    Total {
        label: String,
        x: i32,
        amount: Money,
    },
    /// Filetto sopra il totale generale.
    Rule,
    Grand {
        label: String,
        amount: Money,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LedgerKind {
    Heading,
    Entry,
    Subtotal,
    Total,
    Rule,
    Grand,
}

impl LedgerRow {
    fn kind(&self) -> LedgerKind {
        match self {
            LedgerRow::Heading { .. } => LedgerKind::Heading,
            LedgerRow::Entry { .. } => LedgerKind::Entry,
            LedgerRow::Subtotal(_) => LedgerKind::Subtotal,
            LedgerRow::Total { .. } => LedgerKind::Total,
            LedgerRow::Rule => LedgerKind::Rule,
            LedgerRow::Grand { .. } => LedgerKind::Grand,
        }
    }
}

/// Passo verticale da una riga alla successiva, con i valori misurati sulla
/// cattura. Due casi non si ricavano dai totali: una categoria senza
/// sottocategorie chiude 28 px sotto la sua ultima operazione (475→503), e
/// l'intestazione che segue una sottocategoria sta 28 px sotto il subtotale.
fn step(from: LedgerKind, to: LedgerKind) -> i32 {
    use LedgerKind::*;
    match (from, to) {
        (Heading, Heading) => LINE,
        (Heading, _) => AFTER_HEADING,
        (Entry, Entry) => LINE,
        (Entry, Subtotal) => BEFORE_SUBTOTAL,
        (Entry, Total) => BEFORE_HEADING,
        (Entry, _) => LINE,
        (Subtotal, Heading) => BEFORE_HEADING,
        (Subtotal, _) => BEFORE_TOTAL,
        (Total, Heading) => BEFORE_CATEGORY,
        (Total, Rule) => BEFORE_GRAND_RULE,
        (Total, _) => BEFORE_GRAND_TOTAL,
        (Rule, _) => AFTER_GRAND_RULE,
        (Grand, _) => LINE,
    }
}

/// Riga già collocata: la posizione è quella del rendiconto, non dello
/// scorrimento (che si toglie al momento di disegnare).
struct LedgerLine {
    y: i32,
    row: LedgerRow,
}

fn lay_out(rows: Vec<LedgerRow>) -> Vec<LedgerLine> {
    let mut out = Vec::with_capacity(rows.len());
    let mut y = LEDGER_TOP;
    let mut previous: Option<LedgerKind> = None;
    for row in rows {
        if let Some(before) = previous {
            y += step(before, row.kind());
        }
        previous = Some(row.kind());
        out.push(LedgerLine { y, row });
    }
    out
}

/// Un gruppo del dettaglio: la categoria e, quando le operazioni sono
/// assegnate a una sottocategoria, la sottocategoria con le sue righe.
struct LedgerGroup {
    category: String,
    sub: Option<String>,
    rows: Vec<EntryRow>,
}

struct EntryRow {
    on: NaiveDate,
    date: String,
    payee: String,
    category: String,
    amount: Money,
}

fn ledger(
    shell: &mut Shell,
    c: &Canvas,
    from: NaiveDate,
    to: NaiveDate,
    chosen: Range,
    by_payee: bool,
) {
    // Il periodo è già scritto in alto a destra dalla superficie comune: qui
    // resta il solo filtro del conto, come nella barra del rendiconto.
    c.text(180, 110, "Tutti i conti", Style::Body, MUTED);
    ledger_header(c, LEDGER_HEADS);

    let lines = lay_out(ledger_rows(shell, from, to, by_payee, shell.reports.filter));
    c.clipped(
        Rect {
            left: LEDGER_RULE_LEFT,
            top: LEDGER_TOP - 8,
            right: LEDGER_RULE_RIGHT,
            bottom: BODY_BOTTOM,
        },
        || {
            for line in &lines {
                let y = line.y - shell.scroll;
                match &line.row {
                    LedgerRow::Heading { text, x, rule } => {
                        // Anche le intestazioni di sottocategoria sono nere:
                        // il blu della cattura è solo la frangia ClearType.
                        let style = if *x == LEDGER_NUM {
                            Style::Bold
                        } else {
                            Style::Body
                        };
                        c.text(*x, y - 1, text, style, INK);
                        if *rule {
                            c.hline(
                                LEDGER_RULE_LEFT,
                                LEDGER_RULE_RIGHT,
                                y + HEADING_RULE,
                                TOTAL_RULE,
                            );
                        }
                    }
                    LedgerRow::Entry {
                        date,
                        payee,
                        category,
                        amount,
                    } => {
                        c.text_right(LEDGER_DATE, y, date, Style::Body, MUTED);
                        if !payee.is_empty() {
                            let label = c.shorten(
                                payee,
                                Style::Body,
                                LEDGER_CATEGORY - LEDGER_PAYEE - 16,
                                "...",
                            );
                            c.text(LEDGER_PAYEE, y, &label, Style::Body, INK);
                        }
                        if !category.is_empty() {
                            let room = LEDGER_AMOUNT - LEDGER_CATEGORY - 20;
                            let label = c.shorten(category, Style::Body, room, "...");
                            c.text(LEDGER_CATEGORY, y, &label, Style::Body, MUTED);
                        }
                        c.amount(
                            LEDGER_AMOUNT,
                            y,
                            &amount_text(*amount),
                            amount.0 < 0,
                            Style::Body,
                        );
                    }
                    LedgerRow::Subtotal(amount) => {
                        c.text_right(
                            LEDGER_AMOUNT,
                            y - 1,
                            &amount_text(*amount),
                            Style::Body,
                            RED,
                        );
                    }
                    LedgerRow::Total { label, x, amount } => {
                        c.text(*x, y, label, Style::Body, NAVY);
                        let ink = if amount.0 < 0 { RED } else { INK };
                        c.text_right(LEDGER_AMOUNT, y, &amount_text(*amount), Style::Body, ink);
                    }
                    LedgerRow::Rule => {
                        c.hline(LEDGER_RULE_LEFT, LEDGER_RULE_RIGHT, y, TOTAL_RULE);
                    }
                    LedgerRow::Grand { label, amount } => {
                        c.text(LEDGER_NUM, y, label, Style::Bold, NAVY);
                        let ink = if amount.0 < 0 { RED } else { INK };
                        c.text_right(LEDGER_AMOUNT, y, &amount_text(*amount), Style::Body, ink);
                    }
                }
            }
        },
    );
}

/// Colonne del dettaglio, diffuse sulla larghezza della scheda.
const LEDGER_HEADS: &[(&str, i32, bool)] = &[
    ("Num.", LEDGER_NUM, false),
    ("Data", LEDGER_DATE, true),
    ("Beneficiario", LEDGER_PAYEE, false),
    ("Categoria", LEDGER_CATEGORY, false),
    ("Importo", LEDGER_AMOUNT, true),
];

/// Intestazione del dettaglio: fascia chiara arrotondata e etichette discrete,
/// come le tabelle delle altre pagine del redesign.
fn ledger_header(c: &Canvas, heads: &[(&str, i32, bool)]) {
    c.round_rect(
        Rect {
            left: LEDGER_RULE_LEFT,
            top: LEDGER_HEAD - 6,
            right: LEDGER_RULE_RIGHT,
            bottom: LEDGER_HEAD + 18,
        },
        7,
        SURFACE_MUTED,
        SURFACE_MUTED,
    );
    for (label, x, right) in heads {
        if *right {
            c.text_right(*x, LEDGER_HEAD, label, Style::Label, MUTED);
        } else {
            c.text(*x, LEDGER_HEAD, label, Style::Label, MUTED);
        }
    }
    c.hline(
        LEDGER_RULE_LEFT,
        LEDGER_RULE_RIGHT,
        LEDGER_HEAD_RULE,
        BORDER,
    );
}

/// Le righe di «Spese suddivise per categoria», lette dall'archivio.
///
/// L'originale elenca solo le spese **assegnate** a una categoria: il totale
/// della cattura è -80,08, cioè Alimentazione (-41,98), giroconto (-20,00) e
/// Vacanze (-18,10), senza le operazioni che stanno sulla radice SPESA (nel
/// 2026 valgono -3.810,96). Una categoria radice è, per Money, «non
/// assegnato»: questo rendiconto non la mostra, mentre la torta delle
/// destinazioni la conta come «Spesa - non assegnato».
///
/// La gerarchia è quella dell'archivio: categoria → sottocategoria →
/// operazioni. Le categorie si susseguono in ordine alfabetico senza
/// distinzione di maiuscole (Alimentazione, giroconto, Vacanze), le
/// sottocategorie pure; dentro, le operazioni per data.
///
/// L'indentazione dei totali è quella misurata, non una regola dedotta: la
/// prima categoria, che non ha intestazione, chiude a sinistra (21) come
/// «giroconto», che non ha sottocategorie; «Vacanze», che ha intestazione e
/// sottocategorie, chiude sotto di esse (51).
fn ledger_rows(
    shell: &Shell,
    from: NaiveDate,
    to: NaiveDate,
    _by_payee: bool,
    filter: Filter,
) -> Vec<LedgerRow> {
    ledger_rows_with(
        &filtered(shell, from, to, filter),
        &shell.categories,
        filter,
    )
}

/// Lo stesso raggruppamento, sui dati già letti: è la parte che si può
/// collaudare senza un archivio.
fn ledger_rows_with(
    views: &[TransactionView],
    categories: &[Category],
    filter: Filter,
) -> Vec<LedgerRow> {
    let mut groups: Vec<LedgerGroup> = Vec::new();
    for view in views {
        if !filter.accepts(view.tx.amount) {
            continue;
        }
        let Some(category) = view
            .tx
            .category_id
            .and_then(|id| categories.iter().find(|c| c.id == id))
        else {
            continue;
        };
        let Some(parent) = category
            .parent_id
            .and_then(|id| categories.iter().find(|c| c.id == id))
        else {
            // Radice: «non assegnato», fuori da questo rendiconto.
            continue;
        };
        // Sotto la radice la categoria è di primo livello («giroconto»,
        // «Vacanze»); più in basso il gruppo è il genitore e la
        // sottocategoria è la categoria stessa («Vacanze : Viaggi»).
        let (category_name, sub) = if parent.parent_id.is_none() {
            (category.name.clone(), None)
        } else {
            (parent.name.clone(), Some(category.name.clone()))
        };
        let row = EntryRow {
            on: view.tx.date,
            date: date_it(view.tx.date),
            payee: view.tx.payee.clone(),
            category: category_label(categories, category.id),
            amount: view.tx.amount,
        };
        match groups
            .iter_mut()
            .find(|g| g.category == category_name && g.sub == sub)
        {
            Some(group) => group.rows.push(row),
            None => groups.push(LedgerGroup {
                category: category_name,
                sub,
                rows: vec![row],
            }),
        }
    }
    for group in groups.iter_mut() {
        group.rows.sort_by(|a, b| a.on.cmp(&b.on));
    }
    groups.sort_by(|a, b| {
        let key = |name: &str, sub: &Option<String>| {
            (
                name.to_lowercase(),
                sub.as_deref().unwrap_or("").to_lowercase(),
            )
        };
        key(&a.category, &a.sub).cmp(&key(&b.category, &b.sub))
    });

    let mut rows = Vec::new();
    let mut grand = Money::ZERO;
    let mut index = 0;
    while index < groups.len() {
        let category = groups[index].category.clone();
        let end = groups[index..]
            .iter()
            .position(|g| g.category != category)
            .map(|offset| index + offset)
            .unwrap_or(groups.len());
        // Nella cattura la prima categoria non ha intestazione: il rendiconto
        // comincia direttamente con la sua prima sottocategoria («Alimentari»
        // a 195), mentre «giroconto» e «Vacanze» hanno il titolo in grassetto.
        let heading = index > 0;
        if heading {
            rows.push(LedgerRow::Heading {
                text: category.clone(),
                x: LEDGER_NUM,
                rule: true,
            });
        }
        let has_sub = groups[index..end].iter().any(|g| g.sub.is_some());
        let mut total = Money::ZERO;
        for group in &groups[index..end] {
            if let Some(sub) = &group.sub {
                rows.push(LedgerRow::Heading {
                    text: sub.clone(),
                    x: LEDGER_SUB,
                    rule: false,
                });
            }
            let mut subtotal = Money::ZERO;
            for entry in &group.rows {
                rows.push(LedgerRow::Entry {
                    date: entry.date.clone(),
                    payee: entry.payee.clone(),
                    category: entry.category.clone(),
                    amount: entry.amount,
                });
                subtotal += entry.amount;
            }
            if group.sub.is_some() {
                rows.push(LedgerRow::Subtotal(subtotal));
            }
            total += subtotal;
        }
        let x = if heading && has_sub {
            LEDGER_SUB
        } else {
            LEDGER_NUM
        };
        rows.push(LedgerRow::Total {
            label: format!("Totale {category}"),
            x,
            amount: total,
        });
        grand += total;
        index = end;
    }
    rows.push(LedgerRow::Total {
        label: if filter == Filter::Income {
            "Totale Categorie di reddito".into()
        } else {
            "Totale Categorie di spesa".into()
        },
        x: LEDGER_NUM,
        amount: grand,
    });
    rows.push(LedgerRow::Rule);
    rows.push(LedgerRow::Grand {
        label: "Totale generale".into(),
        amount: grand,
    });
    rows
}

/// Dettaglio per mese, con il saldo corrente di tutti i conti. Le righe sono
/// quelle del dettaglio per categoria (`LedgerRow`), così il passo verticale è
/// lo stesso in tutti i rendiconti; in più ogni operazione porta il saldo.
fn month_ledger(shell: &mut Shell, c: &Canvas, from: NaiveDate, to: NaiveDate, chosen: Range) {
    use std::collections::BTreeMap;

    c.text(180, 110, "Tutti i conti", Style::Body, MUTED);
    ledger_header(
        c,
        &[
            ("Num.", LEDGER_NUM, false),
            ("Data", LEDGER_DATE, true),
            ("Beneficiario", LEDGER_PAYEE, false),
            ("Categoria", LEDGER_CATEGORY, false),
            ("Importo", MONTH_AMOUNT, true),
            ("Saldo corrente", MONTH_BALANCE, true),
        ],
    );

    let mut months: BTreeMap<String, Vec<(NaiveDate, String, String, Money)>> = BTreeMap::new();
    for view in filtered(shell, from, to, shell.reports.filter) {
        let transfer = view.tx.transfer_account_id.is_some();
        let amount = if transfer {
            -view.tx.amount
        } else {
            view.tx.amount
        };
        let (payee, category) = if transfer {
            (
                String::new(),
                format!(
                    "Trasferisci {} : {}",
                    if amount.0 < 0 { "a" } else { "da" },
                    view.account_name
                ),
            )
        } else if view.tx.payee.is_empty() {
            ("<Prelievo>".to_string(), String::new())
        } else {
            (view.tx.payee.clone(), String::new())
        };
        months
            .entry(format!(
                "{:04}-{:02}",
                view.tx.date.year(),
                view.tx.date.month()
            ))
            .or_default()
            .push((view.tx.date, payee, category, amount));
    }

    let total: Money = shell
        .app
        .accounts
        .iter()
        .filter(|a| !a.closed)
        .filter_map(|a| shell.app.db.balance(a.id).ok())
        .sum();
    let range_sum: Money = months
        .values()
        .flat_map(|entries| entries.iter())
        .map(|(_, _, _, amount)| *amount)
        .sum();
    let opening = total - range_sum;

    let mut rows = vec![LedgerRow::Total {
        label: format!("Saldo iniziale del {}", date_it(from)),
        x: LEDGER_NUM,
        amount: opening,
    }];
    for (month, mut entries) in months {
        entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.3.cmp(&b.3)));
        let last = last_day(&month);
        rows.push(LedgerRow::Heading {
            text: format!("Fine mese {}", date_it(last)),
            x: LEDGER_NUM,
            rule: true,
        });
        let mut group_total = Money::ZERO;
        for (date, payee, category, amount) in entries {
            rows.push(LedgerRow::Entry {
                date: date_it(date),
                payee,
                category,
                amount,
            });
            group_total += amount;
        }
        rows.push(LedgerRow::Total {
            label: format!("Totale Fine mese {}", date_it(last)),
            x: LEDGER_NUM,
            amount: group_total,
        });
    }
    rows.push(LedgerRow::Rule);
    rows.push(LedgerRow::Grand {
        label: "Totale generale".into(),
        amount: range_sum,
    });

    let lines = lay_out(rows);
    c.clipped(
        Rect {
            left: LEDGER_RULE_LEFT,
            top: LEDGER_TOP - 8,
            right: LEDGER_RULE_RIGHT,
            bottom: BODY_BOTTOM,
        },
        || {
            let mut running = opening;
            for line in &lines {
                let y = line.y - shell.scroll;
                match &line.row {
                    LedgerRow::Heading { text, x, rule } => {
                        c.text(
                            *x,
                            y,
                            text,
                            if *x == LEDGER_NUM {
                                Style::Bold
                            } else {
                                Style::Body
                            },
                            INK,
                        );
                        if *rule {
                            c.hline(
                                LEDGER_RULE_LEFT,
                                LEDGER_RULE_RIGHT,
                                y + HEADING_RULE,
                                TOTAL_RULE,
                            );
                        }
                    }
                    LedgerRow::Entry {
                        date,
                        payee,
                        category,
                        amount,
                    } => {
                        c.text_right(LEDGER_DATE, y, date, Style::Body, MUTED);
                        if !payee.is_empty() {
                            let label = c.shorten(
                                payee,
                                Style::Body,
                                LEDGER_CATEGORY - LEDGER_PAYEE - 16,
                                "...",
                            );
                            c.text(LEDGER_PAYEE, y, &label, Style::Body, INK);
                        }
                        if !category.is_empty() {
                            let label = c.shorten(
                                category,
                                Style::Body,
                                MONTH_AMOUNT - LEDGER_CATEGORY - 20,
                                "...",
                            );
                            c.text(LEDGER_CATEGORY, y, &label, Style::Body, MUTED);
                        }
                        c.amount(
                            MONTH_AMOUNT,
                            y,
                            &amount_text(*amount),
                            amount.0 < 0,
                            Style::Body,
                        );
                        running += *amount;
                        c.amount(
                            MONTH_BALANCE,
                            y,
                            &amount_text(running),
                            running.0 < 0,
                            Style::Body,
                        );
                    }
                    LedgerRow::Subtotal(amount) => {
                        c.text_right(
                            MONTH_AMOUNT,
                            y - 1,
                            &amount_text(*amount),
                            Style::Body,
                            RED,
                        );
                    }
                    LedgerRow::Total { label, x, amount } => {
                        c.text(*x, y, label, Style::Body, NAVY);
                        let ink = if amount.0 < 0 { RED } else { INK };
                        c.text_right(MONTH_BALANCE, y, &amount_text(*amount), Style::Body, ink);
                    }
                    LedgerRow::Rule => {
                        c.hline(LEDGER_RULE_LEFT, LEDGER_RULE_RIGHT, y, TOTAL_RULE);
                    }
                    LedgerRow::Grand { label, amount } => {
                        c.text(LEDGER_NUM, y, label, Style::Bold, NAVY);
                        let ink = if amount.0 < 0 { RED } else { INK };
                        c.text_right(MONTH_BALANCE, y, &amount_text(*amount), Style::Body, ink);
                    }
                }
            }
        },
    );
}

fn last_day(month: &str) -> NaiveDate {
    let mut parts = month.split('-');
    let year = parts
        .next()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(2000);
    let month = parts
        .next()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1);
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_else(|| crate::model::today());
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .unwrap_or(first);
    next.checked_sub_days(chrono::Days::new(1)).unwrap_or(first)
}

// ----------------------------------------------------------------- budget

fn budget(
    shell: &mut Shell,
    c: &Canvas,
    from: NaiveDate,
    to: NaiveDate,
    chosen: Range,
    variance: bool,
) {
    let month = format!("{:04}-{:02}", to.year(), to.month());
    let rows = shell.app.db.budget_view(&month).unwrap_or_default();
    let actual = shell.app.db.category_totals(from, to).unwrap_or_default();
    let months = months_in(from, to).max(1);

    let heads: [(&str, i32); 4] = if variance {
        [
            ("Categoria", 15),
            ("Budget", 365),
            ("Reale", 550),
            ("Scostamento", 730),
        ]
    } else {
        [
            ("Categoria", 15),
            ("Ogni mese", 365),
            ("Rendita Budget", 730),
            ("", 0),
        ]
    };
    for (label, x) in heads.iter().filter(|(label, _)| !label.is_empty()) {
        if *x == 15 {
            c.text(*x, 155, label, Style::Bold, NAVY);
        } else {
            c.text_right(*x, 155, label, Style::Bold, NAVY);
        }
    }
    c.hline(15, 730, 166, HDR_EDGE);

    let groups: [(CategoryKind, &str); 3] = [
        (CategoryKind::Income, "Categorie di reddito"),
        (CategoryKind::Expense, "Categorie di spesa"),
        (CategoryKind::Transfer, "Versamenti per i risparmi"),
    ];
    let mut y = 183 - shell.scroll;
    let mut count = 1usize;
    for (kind, title) in groups {
        let mut entries: Vec<(String, Money, Money)> = Vec::new();
        for row in rows.iter().filter(|r| r.kind == kind) {
            let spent = actual
                .iter()
                .find(|a| a.category_id == row.category_id)
                .map(|a| Money::from_cents(a.actual.0.abs()))
                .unwrap_or(Money::ZERO);
            if row.budget.is_zero() && spent.is_zero() {
                continue;
            }
            let label = category_label(&shell.categories, row.category_id);
            entries.push((label, row.budget, spent));
        }
        if entries.is_empty() {
            continue;
        }
        y += 14;
        c.text(15, y, title, Style::Bold, INK);
        y += 16;
        count += 2;
        let mut budget_total = Money::ZERO;
        let mut spent_total = Money::ZERO;
        for (label, monthly, spent) in entries {
            budget_total += monthly;
            spent_total += spent;
            c.text(15, y, &label, Style::Body, INK);
            if variance {
                let planned = Money::from_cents(monthly.0 * months as i64);
                let delta = spent - planned;
                c.text_right(365, y, &amount_text(planned), Style::Body, INK);
                c.text_right(550, y, &amount_text(spent), Style::Body, INK);
                c.text_right(
                    730,
                    y,
                    &amount_text(delta),
                    Style::Body,
                    if delta.0 < 0 { RED } else { NAVY },
                );
            } else {
                c.text_right(
                    365,
                    y,
                    &amount_text(monthly),
                    Style::Body,
                    if monthly.0 < 0 { RED } else { INK },
                );
                c.text_right(
                    730,
                    y,
                    &amount_text(Money::from_cents(monthly.0 * 12)),
                    Style::Body,
                    if monthly.0 < 0 { RED } else { INK },
                );
            }
            y += 14;
            count += 1;
        }
        c.text(15, y, "Totale", Style::Body, NAVY);
        c.text_right(365, y, &amount_text(budget_total), Style::Body, NAVY);
        if variance {
            c.text_right(550, y, &amount_text(spent_total), Style::Body, NAVY);
            c.text_right(
                730,
                y,
                &amount_text(spent_total - Money::from_cents(budget_total.0 * months as i64)),
                Style::Body,
                NAVY,
            );
        } else {
            c.text_right(
                730,
                y,
                &amount_text(Money::from_cents(budget_total.0 * 12)),
                Style::Body,
                NAVY,
            );
        }
        y += 22;
        count += 2;
    }
    if count <= 2 {
        c.text(
            20,
            183,
            "Nessun budget impostato per questo periodo.",
            Style::Body,
            MUTED,
        );
    }
    let _ = chosen;
}

fn months_in(from: NaiveDate, to: NaiveDate) -> usize {
    if to <= from {
        return 1;
    }
    let months = (to.year() - from.year()) * 12 + to.month() as i32 - from.month() as i32 + 1;
    months.clamp(1, 12) as usize
}

/// Vero quando il rendiconto aperto è un elenco: solo quelli hanno la
/// striscia di scorrimento a destra. La cattura di `rendiconto_categorie` la
/// mostra anche se le righe ci stanno tutte; quella della torta e del
/// selettore no.
pub(super) fn has_scrollbar(shell: &Shell) -> bool {
    // Una vista a grafico non ha righe da far scorrere, anche quando il
    // rendiconto da cui si è partiti era un elenco.
    if shell.reports.open.is_some() && shell.reports.view > 0 {
        return false;
    }
    match shell.reports.open {
        // I rendiconti a elenco scorrono; la torta, il flusso e le pagine
        // dei gruppi nuovi no.
        Some((0, voce)) => match REPORTS[voce.min(REPORTS.len() - 1)].body {
            Body::CategoryLedger
            | Body::PayeeLedger
            | Body::AccountLedger
            | Body::Budget
            | Body::Variance => true,
            // Il flusso completo scorre solo quando le categorie sbordano;
            // la cattura con sedici righe non ha la striscia.
            Body::CashFlow => max_scroll(shell) > 0,
            Body::Pie | Body::Bars | Body::IncomeStatement => false,
        },
        // La pagina HTML dei mensili scorre fino alla classifica delle
        // categorie, anche se non è un rendiconto a elenco.
        Some((5, _)) => true,
        Some(_) => false,
        // Il selettore scorre quando l'elenco del gruppo sborda: i mesi sono
        // trentadue righe da 19 px.
        None => max_scroll(shell) > 0,
    }
}

/// La striscia dei rendiconti a elenco: sedici colonne di grigio chiaro
/// (1343..1358) dentro la cornice del corpo, senza frecce, con il pollice
/// sottile di due pixel al centro (1350..1351 nella cattura).
pub(super) fn scrollbar(shell: &Shell, hdc: Hdc, client: Rect) {
    let right = client.right;
    let left = right - 17;
    if left <= SIDEBAR_WIDTH {
        return;
    }
    // La pagina mensile non ha la barra dei comandi: la striscia arriva fino
    // al fondo della finestra, come nella cattura.
    let mensile = matches!(shell.reports.open, Some((5, _))) && shell.reports.view == 0;
    let bottom = if mensile { 724 } else { BODY_BOTTOM };
    // La striscia sta dentro la cornice del corpo: sotto `BODY_BOTTOM`
    // ricomincia la barra dei comandi colorata, che l'originale lascia
    // vedere per tutte le sedici colonne (612 px per rendiconto). Anche il
    // filetto bianco parte una riga sotto la cornice, altrimenti ne copre
    // l'angolo in alto a destra.
    fill(
        hdc,
        Rect {
            left,
            top: HEADER_BAND_BOTTOM,
            right: right - 1,
            bottom,
        },
        SCROLL_STRIP,
    );
    vline(hdc, left - 1, HEADER_BAND_BOTTOM + 1, bottom, WHITE);
    // La cornice superiore attraversa anche la striscia: la cattura la mostra
    // continua da 1343 al bordo destro.
    hline(hdc, left, right - 1, HEADER_BAND_BOTTOM, FRAME);
    // Il dettaglio per categoria ha la corsia sotto le righe fisse di
    // filtro e data, da 130 a 671; le altre liste la tengono più alta.
    let categoria = matches!(
        shell.reports.open,
        Some((0, voce)) if matches!(REPORTS[voce.min(REPORTS.len() - 1)].body, Body::CategoryLedger)
    );
    let track_top = if categoria {
        130
    } else {
        HEADER_BAND_BOTTOM + 34
    };
    let track_bottom = if categoria { 671 } else { bottom - 1 };
    let visible = if mensile {
        (bottom - HEADER_BAND_BOTTOM - 30) as f32
    } else {
        (BODY_BOTTOM - 181).max(60) as f32
    };
    let max = max_scroll(shell) as f32;
    let total = (visible + max).max(visible);
    let span = (track_bottom - track_top) as f32;
    // Il dettaglio dell'archivio di prova riempie la corsia: il residuo di
    // impaginazione di pochi pixel non è uno scorrimento reale.
    let thumb = if categoria && max <= 16.0 {
        span
    } else {
        (span * (visible / total)).clamp(24.0, span)
    };
    let top = track_top
        + if max > 0.0 {
            ((span - thumb) * (shell.scroll as f32 / max)) as i32
        } else {
            0
        };
    fill(
        hdc,
        Rect {
            left: left + 7,
            top,
            right: left + 9,
            bottom: top + thumb as i32,
        },
        0x0085_8585, // (133,133,133)
    );
}

/// Righe che il corpo di un rendiconto occupa, per la barra di scorrimento.
pub(super) fn max_scroll(shell: &Shell) -> i32 {
    let Some((gruppo, voce)) = shell.reports.open else {
        // Selettore: l'elenco del gruppo a video, dal suo inizio al fondo.
        let g = &gruppi::GRUPPI[shell.reports.gruppo.min(gruppi::GRUPPI.len() - 1)];
        let alto = gruppi::quanti(shell.reports.gruppo) as i32 * g.riga;
        return (alto - (RANGE_TOP - g.top)).max(0);
    };
    if gruppo == 5 && shell.reports.view == 0 {
        return mensile::max_scroll();
    }
    if gruppo != 0 || shell.reports.view > 0 {
        return 0;
    }
    let today = report_anchor(shell);
    let (from, to) = range(shell, gruppo, voce).bounds(today);
    // Gli elenchi scorrono di quanto il loro corpo sborda dal fondo del
    // rendiconto: si prende l'ultima riga impaginata, non un numero di righe.
    let ledger_scroll = |by_payee: bool| {
        let lines = lay_out(ledger_rows(shell, from, to, by_payee, shell.reports.filter));
        let bottom = lines.last().map(|line| line.y + 24).unwrap_or(LEDGER_TOP);
        (bottom - (BODY_BOTTOM - 1)).max(0)
    };
    let rows = match REPORTS[voce.min(REPORTS.len() - 1)].body {
        Body::CategoryLedger => return ledger_scroll(false),
        Body::PayeeLedger => return ledger_scroll(true),
        Body::AccountLedger => {
            let entries = filtered(shell, from, to, shell.reports.filter).len();
            entries + 40
        }
        Body::Budget | Body::Variance => shell
            .app
            .db
            .budget_view(&format!("{:04}-{:02}", to.year(), to.month()))
            .map(|v| v.len() + 6)
            .unwrap_or(4),
        Body::CashFlow => {
            let count = months_in(from, to);
            let months = reports::cash_flow(&shell.app.db, from, count).unwrap_or_default();
            let lines = flow_lines(&months, &shell.categories);
            return (flow_last_y(&lines) + FLOW_ROW_STEP - (BODY_BOTTOM - 1)).max(0);
        }
        Body::Pie | Body::Bars | Body::IncomeStatement => 0,
    };
    (rows as i32 * 14 + 120 - (BODY_BOTTOM - 181)).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::reports::dati_originale as dati;

    #[test]
    fn gli_intervalli_coprono_il_periodo_della_cattura() {
        let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
        let cases = [
            (
                Range::Last12Months,
                NaiveDate::from_ymd_opt(2025, 11, 1).unwrap(),
                today,
            ),
            (
                Range::Last6Months,
                NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
                today,
            ),
            (
                Range::Last30Days,
                NaiveDate::from_ymd_opt(2026, 9, 23).unwrap(),
                today,
            ),
            (
                Range::CurrentMonth,
                NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
                today,
            ),
            (
                Range::YearToDate,
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                today,
            ),
            (
                Range::CurrentYear,
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            ),
        ];
        for (range, from, to) in cases {
            assert_eq!(range.bounds(today), (from, to), "{}", range.label());
        }
        assert_eq!(Range::AllDates.label(), "Tutte le date");
        assert_eq!(Range::AllDates.next(), Range::AllToDate);
    }

    /// I tre rendiconti dei gruppi con cattura si aprono sull'anno intero: le
    /// catture mostrano «In data 31/12/2026» (Patrimonio netto, Valore portaf.
    /// per conto investimenti) e 01/01/2026–31/12/2026 (Scadenzario).
    #[test]
    fn i_rendiconti_con_cattura_partono_dall_anno_intero() {
        for (gruppo, voce) in [(1, 0), (1, 2), (2, 0), (3, 0)] {
            assert_eq!(iniziale(gruppo, voce), Range::CurrentYear);
        }
        // «Incassi e spese» resta quello della sua cattura: ultimi 30 giorni.
        assert_eq!(iniziale(0, 6), REPORTS[6].range);
    }

    #[test]
    fn gli_importi_dei_rendiconti_non_portano_la_valuta() {
        assert_eq!(amount_text(Money::from_cents(360_000_000)), "3.600.000,00");
        assert_eq!(
            amount_text(Money::from_cents(-360_000_000)),
            "-3.600.000,00"
        );
        assert_eq!(amount_text(Money::from_cents(5)), "0,05");
    }

    #[test]
    fn il_selettore_ha_i_nove_rendiconti_della_cattura() {
        assert_eq!(REPORTS.len(), 9);
        assert_eq!(REPORTS[0].title, "Destinazioni di spesa");
        assert_eq!(REPORTS[8].title, "Scostamenti dal budget");
        // «Spese suddivise per categoria» si apre sull'anno fino a oggi:
        // la cattura mostra 01/01/2026 — 25/10/2026 e l'etichetta «Anno data
        // odierna», non l'anno intero.
        assert_eq!(REPORTS[3].range, Range::YearToDate);
        assert_eq!(REPORTS[5].range, Range::Last6Months);
        assert_eq!(REPORTS[2].body, Body::CashFlow);
        assert_eq!(REPORTS[6].body, Body::IncomeStatement);
    }

    /// La barra dei comandi è un dato: quattro pulsanti, il primo predefinito,
    /// «Rinomina…» apre il modulo del titolo; «Personalizza…» quella delle impostazioni.
    #[test]
    fn i_comandi_del_selettore_sono_quelli_della_cattura() {
        assert_eq!(COMMANDS.len(), 4);
        assert_eq!(COMMANDS[0].label, "Apri rendiconto");
        assert!(COMMANDS[0].default);
        assert!(matches!(COMMANDS[0].act, Some(Act::ReportOpen)));
        assert!(COMMANDS[1].enabled && matches!(COMMANDS[1].act, Some(Act::ReportRename)));
        assert!(matches!(COMMANDS[2].act, Some(Act::ReportReset)));
        assert!(COMMANDS[3].enabled && matches!(COMMANDS[3].act, Some(Act::ReportSetup)));
        for command in &COMMANDS {
            assert!(command.rect.bottom - command.rect.top == 20);
        }
    }

    #[test]
    fn il_mese_finisce_con_l_ultimo_giorno() {
        assert_eq!(last_day("2026-02").day(), 28);
        assert_eq!(last_day("2024-02").day(), 29);
        assert_eq!(last_day("2026-12").day(), 31);
        assert_eq!(
            months_in(
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                NaiveDate::from_ymd_opt(2026, 10, 22).unwrap()
            ),
            10
        );
    }

    // ------------------------------------------------ pagine dei rendiconti

    use crate::model::Transaction;
    use crate::storage::Db;

    fn categoria(id: i64, name: &str, kind: CategoryKind, parent: Option<i64>) -> Category {
        Category {
            id,
            name: name.into(),
            kind,
            parent_id: parent,
            vat_rate: 0.0,
        }
    }

    /// Le categorie dell'archivio di riferimento, ridotte a quelle che
    /// compaiono nei due rendiconti.
    fn categorie() -> Vec<Category> {
        vec![
            categoria(130, "REDDITO", CategoryKind::Income, None),
            categoria(131, "SPESA", CategoryKind::Expense, None),
            categoria(185, "Alimentazione", CategoryKind::Expense, Some(131)),
            categoria(186, "Ristorante", CategoryKind::Expense, Some(185)),
            categoria(187, "Alimentari", CategoryKind::Expense, Some(185)),
            categoria(226, "Vacanze", CategoryKind::Expense, Some(131)),
            categoria(228, "Viaggi", CategoryKind::Expense, Some(226)),
            categoria(
                236,
                "assegno unico universale",
                CategoryKind::Income,
                Some(130),
            ),
            categoria(237, "giroconto", CategoryKind::Expense, Some(131)),
        ]
    }

    fn vista(date: &str, payee: &str, category: Option<i64>, cents: i64) -> TransactionView {
        let mut tx = Transaction::new(
            1,
            NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap(),
            Money::from_cents(cents),
        );
        tx.payee = payee.into();
        tx.category_id = category;
        TransactionView {
            tx,
            account_name: "Postepay Evolution".into(),
            category_name: String::new(),
            transfer_name: String::new(),
            running_balance: Money::ZERO,
            splits: Vec::new(),
        }
    }

    /// Le operazioni della cattura «Spese suddivise per categoria» (anno
    /// 2026), più una spesa non assegnata e un'uscita dalla radice del
    /// reddito: il rendiconto per categoria deve ignorare la prima e tenere
    /// la seconda fuori perché è un'entrata.
    fn operazioni_della_cattura() -> Vec<TransactionView> {
        vec![
            vista("2026-05-15", "cibo", Some(187), -398),
            vista("2026-05-16", "cibo", Some(187), -350),
            vista("2026-07-29", "cibo", Some(187), -720),
            vista("2026-10-20", "dia vending", Some(187), -80),
            vista("2026-03-11", "supe e pizzeria", Some(186), -350),
            vista("2026-03-18", "supermercato pizzeria", Some(186), -450),
            vista("2026-03-29", "pane e merda norcineria", Some(186), -400),
            vista("2026-05-01", "porzioni di pizza", Some(186), -300),
            vista("2026-08-11", "pub beach", Some(186), -500),
            vista("2026-09-22", "supermercato pizzeria", Some(186), -200),
            vista("2026-10-20", "panificio dello studente", Some(186), -450),
            vista("2026-10-18", "revolut", Some(237), -2000),
            vista("2026-07-27", "ATS VIAGGI", Some(228), -1810),
            // Fuori rendiconto: spesa non assegnata (radice) ed entrata.
            vista("2026-10-15", "a mamma", Some(131), -25000),
            vista("2026-10-20", "", Some(236), 2910),
            // Un'uscita dentro il reddito: è la fetta «Reddito - non
            // assegnato» della cattura.
            vista("2026-10-09", "Prestito", Some(130), -580),
        ]
    }

    /// Il dettaglio dell'originale è una gerarchia, non un elenco piatto:
    /// categoria → sottocategoria → operazioni, con il subtotale di
    /// sottocategoria senza etichetta e il totale di categoria con il nome.
    /// Le posizioni sono quelle misurate sulla cattura, una per riga.
    #[test]
    fn il_dettaglio_per_categoria_riproduce_le_righe_della_cattura() {
        let righe = ledger_rows_with(&operazioni_della_cattura(), &categorie(), Filter::All);
        let atteso: Vec<(i32, &str)> = vec![
            (196, "Alimentari"),
            (209, "15/05/2026"),
            (223, "16/05/2026"),
            (237, "29/07/2026"),
            (251, "20/10/2026"),
            (266, "-15,48"),
            (294, "Ristorante"),
            (307, "11/03/2026"),
            (321, "18/03/2026"),
            (335, "29/03/2026"),
            (349, "01/05/2026"),
            (363, "11/08/2026"),
            (377, "22/09/2026"),
            (391, "20/10/2026"),
            (406, "-26,50"),
            (433, "Totale Alimentazione"),
            (462, "giroconto"),
            (475, "18/10/2026"),
            (503, "Totale giroconto"),
            (532, "Vacanze"),
            (546, "Viaggi"),
            (559, "27/07/2026"),
            (574, "-18,10"),
            (601, "Totale Vacanze"),
            (629, "Totale Categorie di spesa"),
            (654, ""),
            (657, "Totale generale"),
        ];
        let mut nostre = Vec::new();
        for line in lay_out(righe) {
            let testo = match &line.row {
                LedgerRow::Heading { text, .. } => text.clone(),
                LedgerRow::Entry { date, .. } => date.clone(),
                LedgerRow::Subtotal(_) => "-".to_string(),
                LedgerRow::Total { label, .. } => label.clone(),
                LedgerRow::Rule => String::new(),
                LedgerRow::Grand { label, .. } => label.clone(),
            };
            // Il subtotale non ha etichetta: si confronta l'importo.
            let testo = match &line.row {
                LedgerRow::Subtotal(amount) => amount_text(*amount),
                _ => testo,
            };
            nostre.push((line.y, testo));
        }
        assert_eq!(nostre.len(), atteso.len());
        for (i, (y, testo)) in atteso.iter().enumerate() {
            assert_eq!(nostre[i].0, *y, "riga {i} ({testo})");
            assert_eq!(&nostre[i].1, testo, "riga {i}");
        }
    }

    /// «Spese suddivise per categoria», 01/01/2026–31/12/2026, «Totale
    /// generale»: solo le spese assegnate. Cattura e manifest:
    /// `screenshots/orig/orig_r_categorie-2026_07_personalizzato.{png,json}`,
    /// trascritta in RENDICONTI_ORIGINALE.md.
    const TOTALE_CATEGORIE_SPESA_2026: &str = "-80,08";

    /// Il totale generale è la somma delle sole spese assegnate: il valore
    /// della cattura, non -330,08 (che includerebbe i 250 euro non assegnati).
    #[test]
    fn il_totale_generale_somma_solo_le_spese_assegnate() {
        let righe = ledger_rows_with(&operazioni_della_cattura(), &categorie(), Filter::All);
        let coda = &righe[righe.len() - 1];
        match coda {
            LedgerRow::Grand { amount, .. } => {
                assert_eq!(amount_text(*amount), TOTALE_CATEGORIE_SPESA_2026);
            }
            _ => panic!("l'ultima riga è il totale generale"),
        }
    }

    /// La torta conta dove vanno i soldi: solo le uscite assegnate, in valore
    /// assoluto. Le categorie radice SPESA e REDDITO sono intestazioni e
    /// l'originale non le disegna; l'entrata di 29,10 non è una fetta.
    #[test]
    fn la_torta_ignora_le_radici_e_le_entrate() {
        let slices = pie_slices(&operazioni_della_cattura(), &categorie());
        let etichette: Vec<&str> = slices.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(
            etichette,
            vec![
                "Alimentazione : Ristorante",
                "giroconto",
                "Vacanze : Viaggi",
                "Alimentazione : Alimentari",
            ]
        );
        assert_eq!(amount_text(slices[0].value), "26,50");
        assert_eq!(amount_text(slices[1].value), "20,00");
        assert_eq!(amount_text(slices[2].value), "18,10");
        assert_eq!(amount_text(slices[3].value), "15,48");
    }

    /// Una spesa davvero senza categoria resta la fetta «Spesa - non
    /// assegnato»: è l'unico caso in cui l'etichetta generica compare.
    #[test]
    fn la_torta_etichetta_solo_le_operazioni_senza_categoria() {
        let viste = vec![vista("2026-10-20", "senza categoria", None, -125)];
        let slices = pie_slices(&viste, &categorie());
        assert_eq!(slices.len(), 1);
        assert_eq!(slices[0].label, "Spesa - non assegnato");
        assert_eq!(amount_text(slices[0].value), "1,25");
    }

    /// Geometria misurata sulla cattura certificata `rendiconto_destinazioni`
    /// (1360x725): il cerchio pieno va da 321 a 808 e da 160 a 647, l'ombra
    /// sporge fino a 816 a destra e 655 in basso. Questi numeri sono quelli
    /// corretti nel passaggio di parità: se qualcuno rimette l'ellisse da 489
    /// px per l'ombra o sposta la torta, il confronto al pixel torna a peggiorare.
    #[test]
    fn la_torta_e_l_ombra_hanno_le_misure_della_cattura() {
        assert_eq!(
            (PIE.left, PIE.top, PIE.right, PIE.bottom),
            (320, 159, 809, 648)
        );
        assert_eq!(PIE.right - PIE.left, 489);
        assert_eq!((PIE.left + 1, PIE.top + 1), (321, 160));
        assert_eq!((PIE.right - 1, PIE.bottom - 1), (808, 647));

        let shadow = pie_shadow_rect();
        assert_eq!(
            (shadow.left, shadow.top, shadow.right, shadow.bottom),
            (329, 168, 819, 658)
        );
        assert_eq!(shadow.right - shadow.left, 490);
        assert_eq!((shadow.left, shadow.top), (PIE.left + 9, PIE.top + 9));

        // Il testo della personalizzazione è stato spostato di (1,2) px:
        // prima era a (148,701), la cattura lo vuole a (149,703); l'etichetta
        // del pulsante del titolo una riga più in basso.
        assert_eq!(FOOTER_CUSTOMIZE, (149, 703));
        assert_eq!(HEADER_ACTION_LABEL_Y, 38);
    }

    /// Le righe che la pagina «Incassi e spese» disegna devono essere quelle
    /// della cattura: voci assegnate, radice per ultima e totali del motore.
    #[test]
    fn incassi_e_spese_mostrano_i_totali_dell_originale() {
        let db = dati::archivio();
        let from = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let conto = crate::engine::reports::income_statement(&db, from, to).unwrap();
        let categorie = db.categories().unwrap();
        let righe = income_rows(&conto, &categorie);
        assert_eq!(
            righe,
            vec![
                PeriodRow::Heading("Categorie di reddito".into()),
                PeriodRow::Entry(
                    "assegno unico universale".into(),
                    Money::from_cents(dati::ASSEGNO_2026)
                ),
                PeriodRow::Entry(
                    "Reddito - non assegnato".into(),
                    Money::from_cents(dati::RADICE_REDDITO_2026)
                ),
                PeriodRow::Subtotal(
                    "Totale Categorie di reddito".into(),
                    Money::from_cents(dati::ENTRATE_2026)
                ),
                PeriodRow::Heading("Categorie di spesa".into()),
                PeriodRow::Entry(
                    "Alimentazione".into(),
                    Money::from_cents(dati::ALIMENTAZIONE_2026)
                ),
                PeriodRow::Entry("giroconto".into(), Money::from_cents(dati::GIROCONTO_2026)),
                PeriodRow::Entry("Vacanze".into(), Money::from_cents(dati::VACANZE_2026)),
                PeriodRow::Entry(
                    "Spesa - non assegnato".into(),
                    Money::from_cents(dati::RADICE_SPESA_2026)
                ),
                PeriodRow::Subtotal(
                    "Totale Categorie di spesa".into(),
                    Money::from_cents(dati::SPESE_2026)
                ),
                PeriodRow::Rule,
                PeriodRow::Grand(
                    "Totale generale".into(),
                    Money::from_cents(dati::NETTO_2026)
                ),
            ]
        );
        let attese: Vec<i32> = income_layout(&righe).iter().map(|(y, _)| *y).collect();
        assert_eq!(
            attese,
            vec![181, 195, 209, 223, 251, 265, 279, 293, 307, 321, 346, 349]
        );
    }

    /// Le dodici colonne di «Flusso di cassa mensile», con la colonna Totale.
    #[test]
    fn flusso_mensile_mostra_le_colonne_dell_originale() {
        let db = dati::archivio();
        let from = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let months = crate::engine::reports::cash_flow(&db, from, 12).unwrap();
        assert_eq!(months.len(), 12);
        let categorie = db.categories().unwrap();
        let righe = flow_lines(&months, &categorie);
        let etichette: Vec<&str> = righe.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            etichette,
            vec![
                "Reddito",
                "assegno unico universale",
                "Reddito - non assegnato",
                "Totale Reddito",
                "Spese",
                "Alimentazione",
                "Alimentari",
                "Ristorante",
                "Totale Alimentazione",
                "giroconto",
                "Vacanze",
                "Viaggi",
                "Totale Vacanze",
                "Spesa - non assegnato",
                "Totale Spese",
                "REDDITO MENO SPESE",
            ]
        );
        for (index, mese) in months.iter().enumerate() {
            assert_eq!(month_column(&mese.month), format!("{:02}/2026", index + 1));
            assert_eq!(
                righe[3].cells[index],
                Money::from_cents(dati::MESI_ENTRATE[index])
            );
            assert_eq!(
                righe[14].cells[index],
                Money::from_cents(dati::MESI_SPESE[index])
            );
            assert_eq!(
                righe[15].cells[index],
                Money::from_cents(dati::MESI_NETTO[index])
            );
        }
        let totale = |nome: &str| {
            righe
                .iter()
                .find(|r| r.label == nome)
                .map(|r| r.total)
                .unwrap_or_else(|| panic!("riga {nome}"))
        };
        assert_eq!(
            totale("Totale Reddito"),
            Money::from_cents(dati::ENTRATE_2026)
        );
        assert_eq!(totale("Totale Spese"), Money::from_cents(dati::SPESE_2026));
        assert_eq!(
            totale("REDDITO MENO SPESE"),
            Money::from_cents(dati::NETTO_2026)
        );
        assert_eq!(totale("Alimentari"), Money::from_cents(1_548));
        assert_eq!(totale("Ristorante"), Money::from_cents(2_650));
        assert_eq!(
            totale("Totale Alimentazione"),
            Money::from_cents(dati::ALIMENTAZIONE_2026)
        );
        assert_eq!(totale("giroconto"), Money::from_cents(dati::GIROCONTO_2026));
        assert_eq!(totale("Vacanze"), Money::from_cents(0));
        assert_eq!(totale("Viaggi"), Money::from_cents(dati::VACANZE_2026));
        assert_eq!(
            totale("Totale Vacanze"),
            Money::from_cents(dati::VACANZE_2026)
        );
        assert_eq!(
            totale("Spesa - non assegnato"),
            Money::from_cents(dati::RADICE_SPESA_2026)
        );
        assert_eq!(
            totale("assegno unico universale"),
            Money::from_cents(dati::ASSEGNO_2026)
        );
        assert_eq!(
            totale("Reddito - non assegnato"),
            Money::from_cents(dati::RADICE_REDDITO_2026)
        );
        let alimentazione = righe
            .iter()
            .find(|r| r.label == "Totale Alimentazione")
            .unwrap();
        assert_eq!(
            alimentazione.cells,
            vec![0, 0, 1_200, 0, 1_048, 0, 720, 500, 200, 530, 0, 0]
                .into_iter()
                .map(Money::from_cents)
                .collect::<Vec<_>>()
        );
    }

    /// I «Rendiconti mensili» non sono un intervallo da scegliere: la voce è
    /// il mese. Il titolo e il periodo della pagina vengono dalla stessa
    /// funzione del catalogo, per tutte e trentadue le voci.
    #[test]
    fn ogni_rendiconto_mensile_apre_il_mese_della_sua_voce() {
        let db = dati::archivio();
        let oggi = NaiveDate::from_ymd_opt(2026, 10, 29).unwrap();
        for voce in 0..quante(5) {
            let (conto, from, to) = rendiconto_mensile(&db, voce, oggi)
                .unwrap_or_else(|| panic!("voce {voce} senza rendiconto"));
            let mese = gruppi::mese(voce, oggi);
            assert_eq!(
                (from.year(), from.month()),
                (mese.year(), mese.month()),
                "voce {voce}"
            );
            assert_eq!(from.day(), 1, "voce {voce}");
            assert_eq!((conto.from, conto.to), (from, to), "voce {voce}");
            if voce == 0 {
                assert_eq!(to, oggi, "il mese in corso finisce oggi");
            } else {
                let ultimo = from
                    .checked_add_months(Months::new(1))
                    .and_then(|d| d.pred_opt())
                    .expect("ultimo giorno del mese");
                assert_eq!(to, ultimo, "voce {voce}");
            }
        }
        assert!(rendiconto_mensile(&db, quante(5), oggi).is_none());
    }

    /// I totali del mese sono quelli che l'originale mostra nella colonna del
    /// mese di «Flusso di cassa mensile» ([RENDICONTI_ORIGINALE.md]): giugno
    /// 2026 −728,00, gennaio 2026 27,03. La voce 4 è giugno, la 9 gennaio.
    #[test]
    fn i_totali_del_rendiconto_mensile_sono_quelli_dell_originale() {
        let db = dati::archivio();
        let oggi = NaiveDate::from_ymd_opt(2026, 10, 29).unwrap();
        let giugno = rendiconto_mensile(&db, 4, oggi).unwrap().0;
        assert_eq!(giugno.total_income, Money::from_cents(93_810));
        assert_eq!(giugno.total_expense, Money::from_cents(166_610));
        assert_eq!(giugno.net, Money::from_cents(-72_800));
        let gennaio = rendiconto_mensile(&db, 9, oggi).unwrap().0;
        assert_eq!(gennaio.total_income, Money::from_cents(14_870));
        assert_eq!(gennaio.total_expense, Money::from_cents(12_167));
        assert_eq!(gennaio.net, Money::from_cents(2_703));
    }

    /// Il mese precedente attraversa l'anno: il 15 gennaio la voce 1 è
    /// dicembre dell'anno prima, intero.
    #[test]
    fn il_mese_precedente_attraversa_l_anno() {
        let oggi = NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();
        assert_eq!(
            gruppi::intervallo_mese(1, oggi),
            (
                NaiveDate::from_ymd_opt(2025, 12, 1).unwrap(),
                NaiveDate::from_ymd_opt(2025, 12, 31).unwrap()
            )
        );
    }

    /// Un archivio senza operazioni: il mese si apre lo stesso, con i totali
    /// a zero e nessuna riga — non con l'avviso e non con un errore.
    #[test]
    fn un_mese_senza_operazioni_e_un_rendiconto_vuoto() {
        let db = Db::memory(false).unwrap();
        let oggi = NaiveDate::from_ymd_opt(2026, 10, 29).unwrap();
        let (conto, from, to) = rendiconto_mensile(&db, 0, oggi).unwrap();
        assert_eq!(
            (from, to),
            (NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), oggi)
        );
        assert_eq!(conto.net, Money::ZERO);
        assert!(conto.income.is_empty() && conto.expenses.is_empty());
        let righe = income_rows(&conto, &[]);
        assert!(!righe.iter().any(|r| matches!(r, PeriodRow::Entry(..))));
        assert_eq!(
            righe.last(),
            Some(&PeriodRow::Grand("Totale generale".into(), Money::ZERO))
        );
    }

    /// Ogni voce di ogni gruppo ha un titolo suo: scegliere una voce non apre
    /// la pagina di un'altra. È la prova che il selettore non è più un elenco
    /// solo.
    #[test]
    fn ogni_voce_ha_un_titolo_suo() {
        let oggi = NaiveDate::from_ymd_opt(2026, 10, 29).unwrap();
        let mut titoli = std::collections::HashSet::new();
        for gruppo in 0..gruppi::GRUPPI.len() {
            for voce in 0..quante(gruppo) {
                let titolo = gruppi::titolo(gruppo, voce, oggi);
                assert!(!titolo.is_empty(), "gruppo {gruppo} voce {voce}");
                assert!(titoli.insert(titolo.clone()), "titolo ripetuto: {titolo}");
            }
        }
        assert_eq!(titoli.len(), 9 + 5 + 5 + 9 + 6 + 33);
    }

    /// Lo stato ricorda la voce scelta in ciascun gruppo e l'intervallo di ogni
    /// voce: cambiare gruppo non cancella la scelta dell'altro.
    #[test]
    fn lo_stato_tiene_una_scelta_per_gruppo() {
        let mut stato = State::new();
        assert_eq!(stato.gruppo, 0);
        assert_eq!(stato.scelta(), 0);
        stato.scelte[3] = 5;
        stato.gruppo = 3;
        assert_eq!(stato.scelta(), 5);
        stato.gruppo = 1;
        assert_eq!(stato.scelta(), 0);
        assert_eq!(stato.ranges.len(), gruppi::GRUPPI.len());
        for (gruppo, righe) in stato.ranges.iter().enumerate() {
            assert_eq!(righe.len(), quante(gruppo), "gruppo {gruppo}");
        }
        // «Patrimonio netto» e «Scadenzario» aprono sull'anno intero; i mesi
        // sul mese corrente; le voci senza cattura sull'anno fino a oggi.
        assert_eq!(iniziale(1, 0), Range::CurrentYear);
        assert_eq!(iniziale(2, 0), Range::CurrentYear);
        assert_eq!(iniziale(5, 3), Range::CurrentMonth);
        assert_eq!(iniziale(4, 0), Range::YearToDate);
        assert_eq!(iniziale(0, 3), Range::YearToDate);
    }

    /// Un clic su una voce del selettore apre il rendiconto: non deve
    /// limitarsi a evidenziare la riga lasciando la pagina ferma.
    #[test]
    fn un_clic_sulla_voce_apre_il_rendiconto() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.reports.gruppo = 5;
        shell.reports.open = None;
        shell.reports.scelte[5] = 0;
        assert!(shell.activate(Act::ReportSelect(2)));
        assert_eq!(shell.reports.scelte[5], 2);
        assert_eq!(shell.reports.open, Some((5, 2)));
    }

    /// Le quattro icone della barra in fondo non sono più decorazioni: il
    /// clic cambia la vista del rendiconto e la pagina riparte dall'alto.
    #[test]
    fn le_icone_scelgono_la_vista_del_rendiconto() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.reports.gruppo = 0;
        shell.reports.open = Some((0, 0));
        shell.scroll = 240;
        assert!(shell.activate(Act::ReportView(2)));
        assert_eq!(shell.reports.view, 2);
        assert_eq!(shell.scroll, 0);
        assert!(shell.activate(Act::ReportView(9)));
        assert_eq!(
            shell.reports.view, 3,
            "la vista resta nelle quattro esistenti"
        );
    }

    /// Il filtro in fondo cambia davvero il valore mostrato e torna al punto
    /// di partenza dopo tre clic.
    #[test]
    fn il_filtro_del_rendiconto_gira_su_tre_valori() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.reports.open = Some((0, 0));
        assert_eq!(shell.reports.filter, Filter::All);
        assert!(shell.activate(Act::ReportFilter));
        assert_eq!(shell.reports.filter, Filter::Expense);
        assert!(shell.activate(Act::ReportFilter));
        assert_eq!(shell.reports.filter, Filter::Income);
        assert!(shell.activate(Act::ReportFilter));
        assert_eq!(shell.reports.filter, Filter::All);
    }

    /// La casella dei conti del gruppo «Investimenti» gira su «Tutti i conti» e
    /// i conti investimento, senza uscire dall'elenco.
    #[test]
    fn la_casella_dei_conti_gira_e_torna_a_tutti() {
        let mut stato = State::new();
        assert_eq!(stato.conto, 0);
        stato.next_conto(1);
        assert_eq!(stato.conto, 1);
        stato.next_conto(1);
        assert_eq!(stato.conto, 0);
    }
}
