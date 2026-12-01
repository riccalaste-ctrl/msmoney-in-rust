//! shell/investimenti.rs — l'area Investimenti come la disegna l'originale.
//!
//! L'area ha una pagina d'ingresso e due sotto-linguette che cambiano davvero
//! pagina: «Portafoglio» e «Conti». La terza, «Ricerca», nell'originale
//! illumina la linguetta ma lascia la pagina d'ingresso: è quello che si vede
//! confrontando `investimenti_ricerca.png` con `investimenti.png` (la
//! differenza fra le due catture è di 42x8 pixel, tutti nella linguetta).
//!
//! Tutte le misure vengono dalle catture certificate in `screenshots/orig/`:
//! striscia delle linguette a y 66..86 con gli slot 150..212, 213..267,
//! 268..339; tabella del portafoglio con separatori a 180, 222, 294, 476, 542,
//! 617, 692, 767, 842, 917 e righe da 18 px (17 di cella più il filetto);
//! banda dei saldi a y 706..725.

use super::paint::{Align, Canvas, Head, Sidebar, Table};
use super::*;
use crate::engine::portfolio_view::{self, Grouping};

/// Conti esclusi dal portafoglio, come identificativi separati da virgola.
/// L'impostazione assente significa «tutti i conti investimenti inclusi».
pub(super) const PORTFOLIO_EXCLUDED_SETTING: &str = "portfolio_excluded_accounts";
/// Ordine dei conti nel portafoglio, come identificativi separati da virgola.
pub(super) const PORTFOLIO_ORDER_SETTING: &str = "portfolio_account_order";

fn setting_ids(shell: &Shell, key: &str) -> Vec<i64> {
    shell
        .app
        .db
        .setting(key)
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<i64>().ok())
        .collect()
}

/// Conti investimenti nell'ordine scelto in «Conti». I conti nuovi, non ancora
/// presenti nell'ordine salvato, restano in fondo invece di sparire.
pub(super) fn portfolio_accounts_ordered(shell: &Shell) -> Vec<Account> {
    let order = setting_ids(shell, PORTFOLIO_ORDER_SETTING);
    let mut accounts: Vec<Account> = shell
        .app
        .accounts
        .iter()
        .filter(|account| account.kind == AccountKind::Investment)
        .cloned()
        .collect();
    accounts.sort_by_key(|account| {
        order
            .iter()
            .position(|id| *id == account.id)
            .unwrap_or(usize::MAX)
    });
    accounts
}

/// Conti investimenti inclusi, nello stesso ordine del dialogo.
pub(super) fn portfolio_included_accounts(shell: &Shell) -> Vec<Account> {
    let excluded = setting_ids(shell, PORTFOLIO_EXCLUDED_SETTING);
    portfolio_accounts_ordered(shell)
        .into_iter()
        .filter(|account| !excluded.contains(&account.id))
        .collect()
}

/// Posizioni dei soli conti inclusi: la pagina e la verifica usano la stessa
/// scelta fatta in «Conti».
fn portfolio_holdings(shell: &Shell) -> Vec<HoldingView> {
    let excluded = setting_ids(shell, PORTFOLIO_EXCLUDED_SETTING);
    shell
        .holdings
        .iter()
        .filter(|holding| !excluded.contains(&holding.holding.account_id))
        .cloned()
        .collect()
}

/// Striscia delle sotto-linguette: comincia dove finisce il disegno della
/// fascia del titolo.
pub(super) const TAB_TOP: i32 = 66;
const TAB_H: i32 = 20;
const TAB_BG: u32 = SURFACE_MUTED;
const TAB_FACE: u32 = SURFACE;
/// Etichetta non scelta: bianco pieno con la frangia ClearType
/// dell'originale, non il grigio 207 che il guscio usava prima.
const TAB_TEXT: u32 = MUTED;

/// Quale delle tre pagine dell'area è a video.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Tab {
    /// Pagina d'ingresso dell'area, senza linguetta attiva.
    #[default]
    Area,
    Portfolio,
    /// «Verifica portafoglio»: la pagina di analisi, distinta dal Portafoglio.
    Analysis,
    Accounts,
    Search,
}

impl Tab {
    pub(super) fn title(self) -> &'static str {
        match self {
            Tab::Area => "Gestione degli investimenti e dei risparmi",
            Tab::Portfolio => "Portafoglio",
            Tab::Analysis => "Verifica portafoglio",
            Tab::Search => "Ricerca titoli",
            Tab::Accounts => "Conti investimenti",
        }
    }

    /// Slot attivo: `None` sulla pagina d'ingresso, dove nessuna linguetta è
    /// scelta.
    fn slot(self) -> Option<usize> {
        match self {
            // La verifica è una pagina del Portafoglio: la linguetta accesa
            // resta «Portafoglio», come nella cattura dell'originale.
            Tab::Area => None,
            Tab::Portfolio | Tab::Analysis => Some(0),
            Tab::Accounts => Some(1),
            Tab::Search => Some(2),
        }
    }

    pub(super) fn from_slot(slot: usize) -> Tab {
        match slot {
            0 => Tab::Portfolio,
            1 => Tab::Accounts,
            _ => Tab::Search,
        }
    }
}

/// Disegna la pagina. La striscia delle linguette è comune a tutte e tre.
pub(super) fn paint(shell: &mut Shell, c: &Canvas, client: Rect) {
    tabs(shell, c, client);
    match shell.invest_tab {
        Tab::Area => area(shell, c, client),
        Tab::Portfolio => portfolio_modern(shell, c, client),
        Tab::Analysis => analysis(shell, c, client),
        Tab::Accounts => accounts(shell, c),
        Tab::Search => search(shell, c, client),
    }
}

// ---------------------------------------------------------------- linguette

fn tabs(shell: &mut Shell, c: &Canvas, client: Rect) {
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: TAB_TOP,
            right: client.right.max(SIDEBAR_WIDTH + 1),
            bottom: TAB_TOP + TAB_H,
        },
        TAB_BG,
    );
    let active = shell.invest_tab.slot();
    let mut x = SIDEBAR_WIDTH + 4;
    for (index, label) in ["Portafoglio", "Conti", "Ricerca"].iter().enumerate() {
        // Larghezza dal testo: le tre etichette hanno misure diverse e con
        // gli slot fissi dell'originale, a 13 px, «Portafoglio» finiva sopra
        // «Conti».
        let width = c.measure(Style::Bold, label) + 32;
        if active == Some(index) {
            c.fill(
                Rect {
                    left: x,
                    top: TAB_TOP,
                    right: x + width,
                    bottom: TAB_TOP + TAB_H,
                },
                TAB_FACE,
            );
        }
        // Le etichette sono in grassetto, come sulla cattura: in Tahoma 11
        // normale la scritta è più stretta e più chiara dell'originale.
        let color = if active == Some(index) {
            ACCENT_DARK
        } else {
            TAB_TEXT
        };
        c.text(x + 16, TAB_TOP + 5, label, Style::Bold, color);
        if active == Some(index) {
            c.fill(
                Rect {
                    left: x,
                    top: TAB_TOP + TAB_H - 2,
                    right: x + width,
                    bottom: TAB_TOP + TAB_H,
                },
                ACCENT,
            );
        }
        shell.hits.add(
            x,
            TAB_TOP,
            x + width,
            TAB_TOP + TAB_H,
            Act::InvestTab(index),
        );
        x += width + 2;
    }
}

// ------------------------------------------------------- pagina d'ingresso

/// Inchiostro dell'area Investimenti: titolo e intestazioni di colonna sono
/// ocra (155,115,46), non il blu delle aree della Panoramica.
const OCRA: u32 = ACCENT_DARK;
/// Blu scuro del titolo «Consigli di Money» (0,41,99).
const CONSIGLI_BLUE: u32 = ACCENT_DARK;

const COL_CONTO: i32 = 158;
const COL_PORTAFOGLIO: i32 = 396;
const COL_SITUAZIONE: i32 = 634;
const COL_CONSIGLI: i32 = 872;
const RULE_CONTO: i32 = 375;
const RULE_PORTAFOGLIO: i32 = 613;
const RULE_SITUAZIONE: i32 = 851;
const RULE_CONSIGLI: i32 = 1089;

/// Dashboard precedente, tenuta come riferimento interno. La pagina visibile
/// usa le quattro colonne della cattura Money.
#[allow(dead_code)]
fn area_dashboard(shell: &mut Shell, c: &Canvas, client: Rect) {
    let hdc = c.hdc();
    let total: Money = shell
        .holdings
        .iter()
        .map(|holding| holding.market_value)
        .sum();
    let gain: Money = shell.holdings.iter().map(|holding| holding.gain).sum();
    let invested = (total - gain).abs();
    let gain_pct = if invested.is_zero() {
        0.0
    } else {
        gain.units() / invested.units() * 100.0
    };

    // -------------------------------------------------------------- hero
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 92,
            right: 868,
            bottom: 250,
        },
    );
    c.text(192, 112, "VALORE DEI TITOLI", Style::Small, MUTED);
    c.text(192, 128, &money(&shell.app, total), Style::Display, INK);
    let color = if gain.0 < 0 { NEGATIVE } else { POSITIVE };
    c.text(
        192,
        174,
        &format!(
            "{}{} ({:+.1}%) dall'acquisto",
            if gain.0 >= 0 { "+" } else { "" },
            money(&shell.app, gain),
            gain_pct
        ),
        Style::Body,
        color,
    );
    c.text(520, 112, "POSIZIONI", Style::Small, MUTED);
    c.text(
        520,
        128,
        &format!("{}", shell.holdings.len()),
        Style::Heading,
        INK,
    );
    c.text(640, 112, "CONTI", Style::Small, MUTED);
    let investment_accounts = shell
        .app
        .accounts
        .iter()
        .filter(|account| account.kind == AccountKind::Investment)
        .count();
    c.text(
        640,
        128,
        &format!("{investment_accounts}"),
        Style::Heading,
        INK,
    );
    shell.primary_button(
        hdc,
        Rect {
            left: 704,
            top: 196,
            right: 844,
            bottom: 224,
        },
        "Apri il portafoglio",
        Act::InvestTab(0),
    );

    // ------------------------------------------------------- conti e azioni
    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 92,
            right: 1336,
            bottom: 250,
        },
    );
    c.text(908, 112, "Conti investimenti", Style::Heading, INK);
    c.text(
        908,
        140,
        &format!("{investment_accounts} conti collegati"),
        Style::Body,
        MUTED,
    );
    c.text(908, 166, &money(&shell.app, total), Style::Bold, INK);
    c.text(
        908,
        186,
        "Valore di mercato dei titoli",
        Style::Small,
        MUTED,
    );
    let manage = c.measure(Style::Body, "Gestisci i conti");
    c.text(1312 - manage, 166, "Gestisci i conti", Style::Body, ACCENT);
    shell.hits.add(1160, 160, 1312, 182, Act::InvestTab(1));

    // ---------------------------------------------------------- allocazione
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 266,
            right: 868,
            bottom: 690,
        },
    );
    c.text(192, 286, "Allocazione del portafoglio", Style::Heading, INK);
    c.text(
        192,
        310,
        "Come sono distribuiti i tuoi strumenti",
        Style::Body,
        MUTED,
    );
    let mut slices: Vec<(String, Money)> = Vec::new();
    for holding in &shell.holdings {
        if holding.market_value.0 <= 0 {
            continue;
        }
        if let Some((_, value)) = slices.iter_mut().find(|(kind, _)| *kind == holding.kind) {
            *value += holding.market_value;
        } else {
            slices.push((holding.kind.clone(), holding.market_value));
        }
    }
    slices.sort_by_key(|(_, value)| std::cmp::Reverse(value.0));
    let pie = Rect {
        left: 232,
        top: 340,
        right: 392,
        bottom: 500,
    };
    if total.0 > 0 {
        let centre = Rect {
            left: 272,
            top: 380,
            right: 352,
            bottom: 460,
        };
        let mut angle = -90.0f64;
        for (index, (_, value)) in slices.iter().take(6).enumerate() {
            let sweep = value.0 as f64 / total.0 as f64 * 360.0;
            c.pie(
                pie.left,
                pie.top,
                pie.right,
                pie.bottom,
                angle,
                angle + sweep,
                PIE_COLORS[index % PIE_COLORS.len()],
            );
            angle += sweep;
        }
        c.ellipse(centre, SURFACE);
        c.text_center(
            centre.left,
            centre.right,
            398,
            "Totale",
            Style::Small,
            MUTED,
        );
        c.text_center(
            centre.left,
            centre.right,
            414,
            // Nel foro stretto del donut la valuta non ci sta: il simbolo è
            // già nella legenda e nel resto della scheda. Il solo importo
            // resta dentro il cerchio senza tagliare le cifre.
            &plain(&shell.app, total),
            Style::Small,
            INK,
        );
    } else {
        c.ellipse(pie, SURFACE_MUTED);
        c.ellipse(
            Rect {
                left: 272,
                top: 380,
                right: 352,
                bottom: 460,
            },
            SURFACE,
        );
        c.text_center(272, 352, 414, "Nessun titolo", Style::Small, MUTED);
    }
    if slices.is_empty() {
        c.text(
            470,
            360,
            "Aggiungi un titolo al portafoglio",
            Style::Body,
            MUTED,
        );
        c.text(
            470,
            382,
            "per vedere qui la distribuzione per tipo.",
            Style::Body,
            MUTED,
        );
        shell.secondary_button(
            hdc,
            Rect {
                left: 470,
                top: 416,
                right: 626,
                bottom: 444,
            },
            "Apri il portafoglio",
            Act::InvestTab(0),
        );
    }
    for (index, (kind, value)) in slices.iter().take(6).enumerate() {
        let y = 348 + index as i32 * 42;
        c.round_rect(
            Rect {
                left: 470,
                top: y + 2,
                right: 482,
                bottom: y + 14,
            },
            3,
            PIE_COLORS[index % PIE_COLORS.len()],
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        c.text(494, y, kind, Style::Bold, INK);
        let pct = value.0 as f64 / total.0 as f64 * 100.0;
        c.text(
            494,
            y + 18,
            &format!("{pct:.1}% del portafoglio"),
            Style::Small,
            MUTED,
        );
        c.text_right(844, y + 4, &money(&shell.app, *value), Style::Bold, INK);
    }

    // Sotto l'allocazione, le posizioni che pesano di più: la stessa scheda
    // racconta il portafoglio senza lasciare un vuoto sotto la legenda.
    let mut top: Vec<&HoldingView> = shell
        .holdings
        .iter()
        .filter(|holding| holding.market_value.0 > 0)
        .collect();
    top.sort_by_key(|holding| std::cmp::Reverse(holding.market_value.0));
    if !top.is_empty() {
        c.hline(192, 844, 574, BORDER);
        c.text(192, 588, "Titoli principali", Style::Bold, INK);
        let max = top
            .iter()
            .map(|holding| holding.market_value.0)
            .max()
            .unwrap_or(1) as f64;
        for (index, holding) in top.iter().take(3).enumerate() {
            let y = 612 + index as i32 * 24;
            c.text(
                192,
                y,
                &c.shorten(&holding.name, Style::Small, 260, "…"),
                Style::Small,
                INK_SOFT,
            );
            c.round_rect(
                Rect {
                    left: 470,
                    top: y + 2,
                    right: 470 + (holding.market_value.0 as f64 / max * 260.0) as i32,
                    bottom: y + 8,
                },
                3,
                ACCENT_LIGHT,
                ACCENT_LIGHT,
            );
            c.text_right(844, y, &money(&shell.app, holding.market_value), Style::Small, INK);
        }
    }

    // --------------------------------------------------------- azioni rapide
    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 266,
            right: 1336,
            bottom: 470,
        },
    );
    c.text(908, 286, "Azioni rapide", Style::Heading, INK);
    let actions: [(&str, Act); 4] = [
        ("Nuovo conto investimenti", Act::AccountNew),
        ("Immetti un'operazione", Act::Go(Page::Transactions)),
        ("Analizza il portafoglio", Act::PortfolioAnalysis),
        ("Cerca un titolo", Act::InvestTab(2)),
    ];
    for (index, (label, act)) in actions.into_iter().enumerate() {
        let top = 316 + index as i32 * 36;
        shell.secondary_button(
            hdc,
            Rect {
                left: 908,
                top,
                right: 1312,
                bottom: top + 28,
            },
            label,
            act,
        );
    }

    // ---------------------------------------------------------- suggerimenti
    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 486,
            right: 1336,
            bottom: 690,
        },
    );
    c.text(908, 506, "Suggerimenti", Style::Heading, INK);
    c.text(
        908,
        536,
        "La concentrazione è il rischio più",
        Style::Bold,
        ACCENT_DARK,
    );
    c.text(
        908,
        556,
        "facile da trascurare: controlla che",
        Style::Body,
        MUTED,
    );
    c.text(
        908,
        572,
        "un solo tipo non superi metà del",
        Style::Body,
        MUTED,
    );
    c.text(908, 588, "portafoglio.", Style::Body, MUTED);
    c.text(
        908,
        620,
        "Tutto resta sul tuo PC: nessun",
        Style::Small,
        MUTED,
    );
    c.text(908, 634, "dato viene inviato in rete.", Style::Small, MUTED);

    // La pagina d'ingresso non ha banda in fondo: resta il crema.
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: client.bottom - 20,
            right: client.right,
            bottom: client.bottom,
        },
        CREAM,
    );
}

/// Pagina d'ingresso dell'area Investimenti: quattro colonne come Money,
/// con una lettura ampia dell'allocazione sotto. Le azioni restano quelle
/// della cattura originale; i grafici sono quelli del redesign.
fn area(shell: &mut Shell, c: &Canvas, client: Rect) {
    let hdc = c.hdc();
    let _ = client;
    let total: Money = shell
        .holdings
        .iter()
        .map(|holding| holding.market_value)
        .sum();
    let investment_accounts = shell
        .app
        .accounts
        .iter()
        .filter(|account| account.kind == AccountKind::Investment)
        .count();

    // Le card partono sotto la striscia delle linguette (66..86): con il
    // bordo a 76 coprivano le etichette Portafoglio / Conti / Ricerca.
    for (left, right) in [(148, 383), (386, 621), (624, 859), (862, 1335)] {
        shell.soft_card(
            hdc,
            Rect {
                left,
                top: 92,
                right,
                bottom: 370,
            },
        );
    }

    // ------------------------------------------------------- attività conto
    c.text(172, 96, "Attività conto", Style::Heading, INK);
    c.text(172, 120, "Conti e movimenti", Style::Body, MUTED);
    hline(hdc, 172, 359, 144, BORDER);
    let conto: [(&str, Act); 3] = [
        ("Nuovo conto investimenti", Act::AccountNew),
        ("Visualizza i conti investimenti", Act::InvestTab(1)),
        ("Immetti operazioni", Act::Go(Page::Transactions)),
    ];
    for (index, (label, act)) in conto.into_iter().enumerate() {
        let y = 164 + index as i32 * 58;
        c.text(172, y, label, Style::Body, INK);
        c.text_right(359, y, "›", Style::Body, MUTED);
        shell.hits.add(164, y - 7, 371, y + 20, act);
        if index < 2 {
            hline(hdc, 172, 359, y + 38, BORDER);
        }
    }
    c.text(
        172,
        326,
        "Tutto locale, senza servizi in linea.",
        Style::Small,
        MUTED,
    );

    // --------------------------------------------------- attività portafoglio
    c.text(410, 96, "Attività portafoglio", Style::Heading, INK);
    c.text(410, 120, "Posizioni e analisi", Style::Body, MUTED);
    hline(hdc, 410, 597, 144, BORDER);
    let portafoglio: [(&str, Act); 2] = [
        ("Visualizza intero portafoglio", Act::InvestTab(0)),
        ("Analizza portafoglio", Act::PortfolioAnalysis),
    ];
    for (index, (label, act)) in portafoglio.into_iter().enumerate() {
        let y = 164 + index as i32 * 58;
        c.text(410, y, label, Style::Body, INK);
        c.text_right(597, y, "›", Style::Body, MUTED);
        shell.hits.add(402, y - 7, 609, y + 20, act);
        if index == 0 {
            hline(hdc, 410, 597, y + 38, BORDER);
        }
    }

    // --------------------------------------------- situazione finanziaria
    c.text(648, 96, "Situazione finanziaria", Style::Heading, INK);
    c.text(648, 120, "Corrente · valore costruito", Style::Body, MUTED);
    hline(hdc, 648, 835, 144, BORDER);
    c.text(648, 160, "Verifica allocazione attività", Style::Body, INK);
    c.text_right(835, 160, "›", Style::Body, MUTED);
    shell.hits.add(640, 154, 843, 176, Act::PortfolioAnalysis);
    hline(hdc, 648, 835, 181, BORDER);
    c.text(648, 190, "Tutti i conti investimenti", Style::Body, INK);
    c.text_right(835, 190, "›", Style::Body, MUTED);
    shell.hits.add(640, 184, 843, 206, Act::InvestTab(1));
    hline(hdc, 648, 835, 211, BORDER);
    c.text(648, 228, "VALORE DEI TITOLI", Style::Small, MUTED);
    c.text(648, 244, &money(&shell.app, total), Style::Bold, INK);
    c.text(
        648,
        278,
        &format!("{} posizioni · {} conti", shell.holdings.len(), investment_accounts),
        Style::Body,
        MUTED,
    );

    // ------------------------------------------------------------- consigli
    c.text(886, 96, "Suggerimenti", Style::Heading, INK);
    c.text(886, 120, "Indicazioni locali, mai inviate", Style::Body, MUTED);
    hline(hdc, 886, 1311, 144, BORDER);
    c.text(
        886,
        164,
        "La concentrazione è il rischio",
        Style::Body,
        MUTED,
    );
    c.text(
        886,
        180,
        "più facile da trascurare.",
        Style::Body,
        MUTED,
    );
    c.text(
        886,
        212,
        "Cifra mette in evidenza le",
        Style::Body,
        MUTED,
    );
    c.text(
        886,
        228,
        "abitudini che meritano attenzione.",
        Style::Body,
        MUTED,
    );
    c.text(886, 260, "Personalizza…", Style::Body, ACCENT_DARK);
    shell.hits.add(878, 255, 1000, 280, Act::Advice);
    c.text(
        886,
        326,
        "Nessun dato lascia il tuo PC.",
        Style::Small,
        MUTED,
    );

    // ---------------------------------------------------------- allocazione
    shell.soft_card(
        hdc,
        Rect {
            left: 148,
            top: 376,
            right: 1335,
            bottom: 700,
        },
    );
    c.text(172, 396, "Allocazione del portafoglio", Style::Heading, INK);
    c.text(
        172,
        420,
        "Come sono distribuiti i tuoi strumenti",
        Style::Body,
        MUTED,
    );
    let mut slices: Vec<(String, Money)> = Vec::new();
    for holding in &shell.holdings {
        if holding.market_value.0 <= 0 {
            continue;
        }
        if let Some((_, value)) = slices.iter_mut().find(|(kind, _)| *kind == holding.kind) {
            *value += holding.market_value;
        } else {
            slices.push((holding.kind.clone(), holding.market_value));
        }
    }
    slices.sort_by_key(|(_, value)| std::cmp::Reverse(value.0));
    let pie = Rect {
        left: 196,
        top: 456,
        right: 372,
        bottom: 632,
    };
    if total.0 > 0 {
        let centre = Rect {
            left: 244,
            top: 504,
            right: 324,
            bottom: 584,
        };
        let mut angle = -90.0f64;
        for (index, (_, value)) in slices.iter().take(6).enumerate() {
            let sweep = value.0 as f64 / total.0 as f64 * 360.0;
            c.pie(
                pie.left,
                pie.top,
                pie.right,
                pie.bottom,
                angle,
                angle + sweep,
                PIE_COLORS[index % PIE_COLORS.len()],
            );
            angle += sweep;
        }
        c.ellipse(centre, SURFACE);
        c.text_center(centre.left, centre.right, 520, "Totale", Style::Small, MUTED);
        c.text_center(
            centre.left,
            centre.right,
            536,
            &plain(&shell.app, total),
            Style::Small,
            INK,
        );
    } else {
        c.ellipse(pie, SURFACE_MUTED);
        c.ellipse(
            Rect {
                left: 244,
                top: 504,
                right: 324,
                bottom: 584,
            },
            SURFACE,
        );
        c.text_center(244, 324, 536, "Nessun titolo", Style::Small, MUTED);
    }

    for (index, (kind, value)) in slices.iter().take(3).enumerate() {
        let y = 462 + index as i32 * 48;
        c.round_rect(
            Rect {
                left: 404,
                top: y + 2,
                right: 416,
                bottom: y + 14,
            },
            3,
            PIE_COLORS[index % PIE_COLORS.len()],
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        c.text(426, y, kind, Style::Bold, INK);
        let pct = value.0 as f64 / total.0 as f64 * 100.0;
        c.text(
            426,
            y + 18,
            &format!("{pct:.1}% del portafoglio"),
            Style::Small,
            MUTED,
        );
        c.text_right(714, y + 4, &money(&shell.app, *value), Style::Bold, INK);
    }

    // Titoli principali: barre proporzionali, senza griglia superflua.
    c.hline(760, 1311, 440, BORDER);
    c.text(760, 456, "Titoli principali", Style::Bold, INK);
    let mut top: Vec<&HoldingView> = shell
        .holdings
        .iter()
        .filter(|holding| holding.market_value.0 > 0)
        .collect();
    top.sort_by_key(|holding| std::cmp::Reverse(holding.market_value.0));
    let max = top
        .iter()
        .map(|holding| holding.market_value.0)
        .max()
        .unwrap_or(1) as f64;
    for (index, holding) in top.iter().take(3).enumerate() {
        let y = 494 + index as i32 * 34;
        c.text(
            760,
            y,
            &c.shorten(&holding.name, Style::Small, 170, "…"),
            Style::Small,
            INK_SOFT,
        );
        c.round_rect(
            Rect {
                left: 950,
                top: y + 2,
                right: 950 + (holding.market_value.0 as f64 / max * 210.0) as i32,
                bottom: y + 8,
            },
            3,
            ACCENT_LIGHT,
            ACCENT_LIGHT,
        );
        c.text_right(1311, y, &money(&shell.app, holding.market_value), Style::Small, INK);
    }

    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: client.bottom - 20,
            right: client.right,
            bottom: client.bottom,
        },
        CREAM,
    );
}

#[allow(dead_code)]
fn area_legacy(shell: &mut Shell, c: &Canvas, client: Rect) {
    for left in [148, 386, 624, 862] {
        let card = Rect {
            left,
            top: 92,
            right: left + 227,
            bottom: 340,
        };
        fill(c.hdc(), card, SURFACE);
        hline(c.hdc(), card.left, card.right, card.top, BORDER);
        hline(c.hdc(), card.left, card.right, card.bottom - 1, BORDER);
        vline(c.hdc(), card.left, card.top, card.bottom, BORDER);
        vline(c.hdc(), card.right - 1, card.top, card.bottom, BORDER);
        fill(
            c.hdc(),
            Rect {
                left,
                top: 92,
                right: left + 227,
                bottom: 94,
            },
            ACCENT,
        );
    }
    // I titoli di colonna sono quelli della cattura, alla stessa quota.
    shell.section_colored(c.hdc(), COL_CONTO, 102, "Attività conto", RULE_CONTO, OCRA);
    shell.link(
        c.hdc(),
        COL_CONTO,
        126,
        "Nuovo conto investimenti",
        Act::AccountNew,
    );
    shell.link(
        c.hdc(),
        COL_CONTO,
        148,
        "Visualizza i conti investimenti",
        Act::InvestTab(1),
    );
    shell.link(
        c.hdc(),
        COL_CONTO,
        170,
        "Immetti operazioni",
        Act::Go(Page::Transactions),
    );
    // La freccia del sottomenu, un triangolo nero 4x7 a (376,171): i pixel
    // sono quelli della cattura. L'asset della barra laterale è chiaro e qui
    // non si vedrebbe.
    for (row, width) in [1, 2, 3, 4, 3, 2, 1].iter().enumerate() {
        fill(
            c.hdc(),
            Rect {
                left: 376,
                top: 171 + row as i32,
                right: 376 + width,
                bottom: 172 + row as i32,
            },
            INK,
        );
    }
    // I fili chiarissimi che separano le voci dell'elenco (22 px di passo),
    // letti uno per uno sulla cattura.
    for y in [140, 162, 184] {
        hline(c.hdc(), 158, RULE_CONTO, y, 0x00EC_EEF0);
    }

    shell.section_colored(
        c.hdc(),
        COL_PORTAFOGLIO,
        102,
        "Attività portafoglio",
        RULE_PORTAFOGLIO,
        OCRA,
    );
    shell.link(
        c.hdc(),
        COL_PORTAFOGLIO,
        126,
        "Visualizza intero portafoglio",
        Act::InvestTab(0),
    );
    shell.link(
        c.hdc(),
        COL_PORTAFOGLIO,
        148,
        "Analizza portafoglio",
        Act::PortfolioAnalysis,
    );
    for y in [140, 162] {
        hline(c.hdc(), COL_PORTAFOGLIO, RULE_PORTAFOGLIO, y, 0x00EC_EEF0);
    }

    shell.section_colored(
        c.hdc(),
        COL_SITUAZIONE,
        102,
        "Situazione finanziaria corrente",
        RULE_SITUAZIONE,
        OCRA,
    );
    // Le tre righe cominciano a 644/645 nella cattura, non al bordo della
    // colonna: il testo è rientrato di 12 px rispetto all'intestazione.
    c.text(645, 130, "Verifica allocazione attività", Style::Bold, INK);
    c.text(645, 145, "Tutti i conti investimenti", Style::Body, INK);
    // Allocazione per tipo di strumento: una ciambella con il totale al
    // centro e una legenda compatta, alimentata dagli stessi titoli del
    // portafoglio.
    let mut slices: Vec<(String, Money)> = Vec::new();
    for holding in &shell.holdings {
        let value = holding.market_value;
        if value.0 <= 0 {
            continue;
        }
        if let Some((_, total)) = slices.iter_mut().find(|(kind, _)| *kind == holding.kind) {
            *total += value;
        } else {
            slices.push((holding.kind.clone(), value));
        }
    }
    slices.sort_by_key(|(_, value)| std::cmp::Reverse(value.0));
    let total: Money = slices
        .iter()
        .fold(Money::ZERO, |acc, (_, value)| acc + *value);
    let pie = Rect {
        left: 646,
        top: 176,
        right: 746,
        bottom: 276,
    };
    if total.0 > 0 {
        let mut angle = -90.0f64;
        for (index, (_, value)) in slices.iter().take(5).enumerate() {
            let sweep = value.0 as f64 / total.0 as f64 * 360.0;
            c.pie(
                pie.left,
                pie.top,
                pie.right,
                pie.bottom,
                angle,
                angle + sweep,
                PIE_COLORS[index % PIE_COLORS.len()],
            );
            angle += sweep;
        }
        c.ellipse(
            Rect {
                left: 664,
                top: 194,
                right: 728,
                bottom: 258,
            },
            SURFACE,
        );
        c.text_center(646, 746, 213, "Totale", Style::Small, MUTED);
        c.text_center(646, 746, 226, &money(&shell.app, total), Style::Small, INK);
    } else {
        c.ellipse(pie, SURFACE_MUTED);
        c.ellipse(
            Rect {
                left: 664,
                top: 194,
                right: 728,
                bottom: 258,
            },
            SURFACE,
        );
        c.text(664, 224, "Nessun dato", Style::Small, MUTED);
    }
    for (index, (kind, value)) in slices.iter().take(4).enumerate() {
        let y = 188 + index as i32 * 22;
        c.fill(
            Rect {
                left: 758,
                top: y,
                right: 766,
                bottom: y + 8,
            },
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        c.text(
            772,
            y - 4,
            &ellipsis(kind, c.hdc(), shell.fonts, Style::Small, 64),
            Style::Small,
            INK,
        );
        let percent = value.0 as f64 / total.0 as f64 * 100.0;
        c.text_right(847, y - 4, &format!("{percent:.0}%"), Style::Small, MUTED);
    }
    shell.section_colored(
        c.hdc(),
        COL_CONSIGLI,
        102,
        "Suggerimenti",
        RULE_CONSIGLI,
        OCRA,
    );
    advice(c);
    // «Personalizza...» apre le opzioni dei consigli: il testo è un
    // collegamento anche quando l'archivio non ha consigli da mostrare.
    shell
        .hits
        .add(COL_CONSIGLI - 2, 181, COL_CONSIGLI + 90, 199, Act::Advice);

    // La pagina d'ingresso non ha banda in fondo: resta il crema.
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: client.bottom - 20,
            right: client.right,
            bottom: client.bottom,
        },
        CREAM,
    );
}

/// Colonna «Suggerimenti»: testo locale, senza logo o banner originali.
fn advice(c: &Canvas) {
    c.text(
        COL_CONSIGLI,
        126,
        "Nessun consiglio da mostrare",
        Style::Bold,
        CONSIGLI_BLUE,
    );
    c.text(
        COL_CONSIGLI,
        148,
        "Cifra mette in evidenza le abitudini",
        Style::Body,
        MUTED,
    );
    c.text(
        COL_CONSIGLI,
        161,
        "di spesa che meritano attenzione.",
        Style::Body,
        MUTED,
    );
    c.text(COL_CONSIGLI, 185, "Personalizza...", Style::Body, INK_SOFT);

    c.text(
        COL_CONSIGLI,
        211,
        "Le indicazioni restano locali e non",
        Style::Body,
        MUTED,
    );
    c.text(
        COL_CONSIGLI,
        224,
        "richiedono un servizio in linea.",
        Style::Body,
        MUTED,
    );
}

// -------------------------------------------------------------- portafoglio

const LEFT: i32 = 150;
const RIGHT: i32 = 918;
/// Dove finisce la tabella: la colonna «Guadagno» chiude a 886, dove la
/// cattura finisce la fascia del gruppo e i filetti scuri. Le righe chiare
/// continuano invece fino al bordo della pagina.
const BAND_RIGHT: i32 = 886;
/// Testo dei due totali («Valore complessivo del conto», «Totale generale»):
/// l'originale li scrive in grigio (80,80,80), non in nero.
const TOTAL_INK: u32 = MUTED;
/// «In linea» in fondo alla barra: più smorto delle altre voci (243,239,227),
/// perché i Servizi in linea sono spenti.
const ONLINE_DIM: u32 = RAIL_MUTED;
const HEAD_TOP: i32 = 86;
const GRID_TOP: i32 = 105;
/// Separatori delle colonne, misurati sulla fascia d'intestazione: le sei
/// colonne numeriche sono larghe 75 px e finiscono a 885, l'ultima riga della
/// fascia. Ogni separatore porta un pixel bianco alla sua destra.
const COLS: [i32; 10] = [180, 222, 294, 476, 510, 585, 660, 735, 810, 885];
/// Vista «Sintesi»: nome, valuta e valore di mercato, senza le colonne di
/// prezzo. Le posizioni restano le stesse, cambia solo la larghezza del foglio.
const COLS_COMPACT: [i32; 6] = [180, 222, 294, 476, 542, 700];
const VALUE_RIGHT_COMPACT: i32 = 696;
const ROW_H: i32 = 17;
/// Dove si appoggiano a destra i numeri delle colonne.
const PRICE_RIGHT: i32 = 583;
const CHANGE_RIGHT: i32 = 648;
const SHARES_RIGHT: i32 = 733;
const VALUE_RIGHT: i32 = 808;
const GAIN_RIGHT: i32 = 883;
const FOOTER_TOP: i32 = 706;

/// Colonne con cui il portafoglio sa ordinarsi. Il dialogo originale 25605
/// non porta l'elenco nel dump: sono le tre colonne che la pagina calcola.
pub(super) const PORTFOLIO_SORTS: [&str; 3] = ["Nome", "Valore", "Guadagno"];
pub(super) const PORTFOLIO_SORT_SETTING: &str = "portfolio_sort";
pub(super) const PORTFOLIO_DIRECTION_SETTING: &str = "portfolio_sort_desc";

pub(super) fn portfolio_sort(shell: &Shell) -> usize {
    shell
        .app
        .db
        .setting(PORTFOLIO_SORT_SETTING)
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(PORTFOLIO_SORTS.len() - 1)
}

pub(super) const PORTFOLIO_GROUP_SETTING: &str = "portfolio_group";

/// Raggruppamento scelto nella finestra originale `mpport:25606`. Le chiavi
/// legacy «0»/«1» restano valide; capitalizzazione e rischio non hanno dati
/// nel modello importato e non vengono salvati.
pub(super) fn portfolio_grouping(shell: &Shell) -> Grouping {
    match shell
        .app
        .db
        .setting(PORTFOLIO_GROUP_SETTING)
        .unwrap_or_else(|| "account".into())
        .as_str()
    {
        "none" | "0" => Grouping::None,
        "kind" => Grouping::Kind,
        "currency" => Grouping::Currency,
        _ => Grouping::Account,
    }
}

pub(super) fn portfolio_grouping_label(grouping: Grouping) -> &'static str {
    match grouping {
        Grouping::Account => "conto",
        Grouping::Kind => "tipo di investimento",
        Grouping::Currency => "valuta",
        Grouping::Capitalization => "capitalizzazione",
        Grouping::Risk => "rischio",
        Grouping::None => "nessuna intestazione",
    }
}

pub(super) fn set_portfolio_grouping(shell: &mut Shell, grouping: Grouping) -> bool {
    let value = match grouping {
        Grouping::Account => "account",
        Grouping::Kind => "kind",
        Grouping::Currency => "currency",
        Grouping::None => "none",
        Grouping::Capitalization | Grouping::Risk => return false,
    };
    let _ = shell.app.db.set_setting(PORTFOLIO_GROUP_SETTING, value);
    true
}

/// Intestazioni dei gruppi effettivamente disegnate nella tabella. Serve al
/// test del percorso utente: non basta che la scelta sia salvata, deve
/// cambiare le righe della pagina.
pub(super) fn portfolio_group_titles(shell: &Shell) -> Vec<String> {
    portfolio_lines(shell)
        .into_iter()
        .filter(|line| line.kind == Kind::Group)
        .map(|line| line.name)
        .collect()
}

/// Verso dell'ordinamento. Senza la chiave esplicita restano i default della
/// pagina: nome ascendente, valore e guadagno discendenti.
pub(super) fn portfolio_descending(shell: &Shell, sort: usize) -> bool {
    shell
        .app
        .db
        .setting(PORTFOLIO_DIRECTION_SETTING)
        .map(|v| v == "1")
        .unwrap_or(sort != 0)
}

type PortfolioRow = (String, Price, Price, f64, Money, Money, Option<i64>, String);

fn sort_portfolio_rows(rows: &mut [PortfolioRow], sort: usize, descending: bool) {
    match sort {
        1 => rows.sort_by(|a, b| {
            if descending {
                b.4.cmp(&a.4)
            } else {
                a.4.cmp(&b.4)
            }
        }),
        2 => rows.sort_by(|a, b| {
            if descending {
                b.5.cmp(&a.5)
            } else {
                a.5.cmp(&b.5)
            }
        }),
        _ => rows.sort_by(|a, b| {
            if descending {
                b.0.cmp(&a.0)
            } else {
                a.0.cmp(&b.0)
            }
        }),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Account,
    Group,
    Holding,
    Cash,
    Subtotal,
    Total,
}

struct Line {
    kind: Kind,
    account_id: i64,
    /// Riga `holdings` da aprire col clic; zero o assente per i totali e per
    /// le posizioni che nascono solo da movimenti.
    holding_id: Option<i64>,
    name: String,
    /// Simbolo del titolo, nella colonna «Abbreviazione».
    symbol: String,
    /// Valuta della posizione («Lira italiana»), vuota sulle righe di totale.
    currency: String,
    price: String,
    change: String,
    shares: String,
    value: String,
    gain: String,
}

/// Etichette della fascia, con la x d'inizio e la x di fine cella (per non
/// sbordare nella colonna accanto quando il carattere è un pixel più largo
/// dell'originale).
const HEADS_COMPACT: [Head; 6] = [
    Head {
        label: "Novità",
        x: 147,
        edge: 180,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "CdM",
        x: 192,
        edge: 222,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Abbreviazione",
        x: 226,
        edge: 294,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Nome",
        x: 298,
        edge: 476,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Valuta",
        x: 480,
        edge: 542,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Val. merc.",
        x: 695,
        edge: 543,
        align: Align::Right,
        clip: true,
    },
];

const HEADS: [Head; 10] = [
    Head {
        label: "Novità",
        x: 147,
        edge: 180,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "CdM",
        x: 192,
        edge: 222,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Abbreviazione",
        x: 226,
        edge: 294,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Nome",
        x: 298,
        edge: 476,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Valuta",
        x: 480,
        edge: 542,
        align: Align::Left,
        clip: true,
    },
    Head {
        label: "Ultimo prezzo",
        x: 582,
        edge: 513,
        align: Align::Right,
        clip: true,
    },
    Head {
        label: "Variazione",
        x: 657,
        edge: 588,
        align: Align::Right,
        clip: true,
    },
    Head {
        label: "Quantità totale",
        x: 737,
        edge: 663,
        align: Align::Right,
        clip: true,
    },
    Head {
        label: "Val. merc.",
        x: 807,
        edge: 738,
        align: Align::Right,
        clip: true,
    },
    Head {
        label: "Guadagno",
        x: 882,
        edge: 813,
        align: Align::Right,
        clip: true,
    },
];

fn portfolio(shell: &mut Shell, c: &Canvas, client: Rect) {
    let compact = shell
        .app
        .db
        .setting("portfolio_columns")
        .map(|v| v == "1")
        .unwrap_or(false);
    let lines = portfolio_lines(shell);
    if lines.is_empty() {
        c.text(
            158,
            GRID_TOP + 12,
            "Nessun conto incluso nel portafoglio. Usare Conti del portafoglio...",
            Style::Body,
            INK,
        );
    }
    // «Valore di mercato» nella banda in fondo è il totale del portafoglio:
    // posizioni più giacenze, come il «Totale generale» dell'elenco.
    let market = portfolio_total(shell);

    table_header(c, client.right, compact);
    // L'intestazione apre «Colonne e raggruppamento», come il comando
    // «Visualizza» dell'originale.
    shell.hits.add(
        SIDEBAR_WIDTH,
        HEAD_TOP,
        client.right,
        HEAD_TOP + 17,
        Act::PortfolioView,
    );
    // La prima riga (il conto) comincia a 106, alta 16: il filetto cade a
    // 122 e le posizioni partono da 123, come nella cattura.
    let mut y = GRID_TOP + 1;
    for line in &lines {
        // Solo la riga del conto scelto è più bassa di un pixel: la banda
        // dorata sta dentro il filetto scuro e il chiaro della griglia.
        let short = line.kind == Kind::Account && shell.invest_selected == Some(line.account_id);
        let height = if short { 16 } else { ROW_H };
        if y + height > FOOTER_TOP {
            break;
        }
        draw_line(shell, c, line, y, client.right, compact);
        y += height + 1;
        if line.kind == Kind::Total {
            break;
        }
    }

    // Sotto l'ultima riga la griglia continua a righe vuote fino alla banda
    // dei saldi, con i filetti che arrivano al bordo destro: è quello che fa
    // l'originale, e sono le righe che restano quando l'archivio è corto.
    let mut empty = y + ROW_H;
    while empty < FOOTER_TOP {
        // Le righe vuote della griglia arrivano alla colonna 144, come nella
        // cattura: non si fermano al bordo del foglio.
        c.hline(SIDEBAR_WIDTH, client.right, empty, 0x00EC_EEF0);
        empty += ROW_H + 1;
    }

    // Banda dei saldi: nessun filetto in testa, il fondo crema continua.
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: FOOTER_TOP,
            right: client.right,
            bottom: client.bottom,
        },
        HDR_BAND,
    );
    // La banda mostra la variazione del giorno: prezzo meno prezzo precedente
    // per le quote, nella valuta dell'archivio. Prima era la stringa fissa
    // «0,00 Lit», falsa su un archivio in euro e dopo un aggiornamento.
    let (change, previous) = portfolio_variation(shell);
    let symbol = currency_symbol(&shell.app.settings_currency);
    let strip = format!(
        "Variazione: {} {} ({})",
        plain(&shell.app, change),
        symbol,
        percent_text(change, previous)
    );
    c.text(146, 708, &strip, Style::Body, INK);
    // Il testo centrale ha il centro a 640 nella cattura: si centra lì. La
    // valuta segue l'importo, come nell'originale («17.386,36 €»).
    let centre = format!(
        "Valore di mercato: {} {}",
        plain(&shell.app, market),
        symbol
    );
    // Il centro del testo nella cattura è 624, non il centro dell'area.
    let width = c.measure(Style::Body, &centre);
    c.text(624 - width / 2, 708, &centre, Style::Body, INK);
    // L'ultimo dato non è incollato al bordo: comincia a 955. La rendita è la
    // variazione del portafoglio dal 1° gennaio, calcolata dal libro dei lotti.
    let rendita = shell
        .app
        .invest_book
        .year_to_date(&shell.securities, chrono::Local::now().year())
        .map(|percent| format!("{:+}%", percent.round() as i64))
        .unwrap_or_else(|| "0%".into());
    c.text(
        955,
        708,
        &format!("Rendita anno data odierna: {rendita}"),
        Style::Body,
        INK,
    );
}

/// Fascia del portafoglio: arriva al bordo destro della pagina, non alla fine
/// delle colonne; sotto la riga bianca il fondo è crema.
fn table_header(c: &Canvas, right: i32, compact: bool) {
    let (rules, heads): (&[i32], &[Head]) = if compact {
        (&COLS_COMPACT, &HEADS_COMPACT)
    } else {
        (&COLS, &HEADS)
    };
    let table = Table {
        left: SIDEBAR_WIDTH,
        right,
        head: Rect {
            left: SIDEBAR_WIDTH,
            top: HEAD_TOP,
            right,
            bottom: HEAD_TOP + 15,
        },
        rule_end: HEAD_TOP + 16,
        rules,
        label_y: HEAD_TOP + 4,
        top_rule: false,
        face: HDR_BAND,
        edge: 0x00A0_A0A0,
        body: None,
        row_h: 0,
    };
    table.header(c, heads);
    // Nella cattura ogni separatore è seguito da una colonna bianca alta quanto
    // la fascia più il filetto: è il rilievo del controllo, non una riga di
    // griglia.
    for x in rules {
        c.vline(x + 1, HEAD_TOP, HEAD_TOP + 17, WHITE);
    }
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: HEAD_TOP + 16,
            right,
            bottom: HEAD_TOP + 17,
        },
        WHITE,
    );
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: HEAD_TOP + 17,
            right,
            bottom: GRID_TOP,
        },
        CREAM,
    );
    c.hline(SIDEBAR_WIDTH, BAND_RIGHT + 1, GRID_TOP, 0x0091_9191);
}

fn draw_line(shell: &mut Shell, c: &Canvas, line: &Line, top: i32, right: i32, compact: bool) {
    let selected =
        matches!(line.kind, Kind::Account) && shell.invest_selected == Some(line.account_id);
    if line.kind == Kind::Account {
        // Riga del conto: la cattura la disegna come un riquadro grigio
        // (145,145,145) da 144 a 886 con dentro la fascia dorata 145..885,
        // alta 15 px; sotto il filetto scuro e il chiaro della griglia un
        // pixel più giù.
        if selected {
            c.fill(
                Rect {
                    left: SIDEBAR_WIDTH,
                    top,
                    right: BAND_RIGHT + 1,
                    bottom: top + 16,
                },
                0x0091_9191,
            );
            c.fill(
                Rect {
                    left: SIDEBAR_WIDTH + 1,
                    top,
                    right: BAND_RIGHT,
                    bottom: top + 15,
                },
                SELECTED_ROW,
            );
        }

        // Casella di espansione e nome del conto, in grassetto; il nome cade
        // due pixel più in alto e uno più a sinistra di prima, come la
        // cattura, e subito dopo porta il segno del gruppo.
        // La casella del gruppo sta a 148,109 nella cattura: un pixel a
        // sinistra e due più in alto di prima, alla stessa quota dell'inchiostro
        // del nome.
        c.expand_box(
            148,
            top + 3,
            shell.invest_collapsed.contains(&line.account_id),
        );
        c.text(163, top + 2, &line.name, Style::Bold, INK);
        // Il segno comincia un pixel dopo l'inchiostro del nome: in Tahoma 11
        // grassetto l'ultima lettera lascia cinque pixel d'avanzata vuota
        // (misurato sulla cattura: inchiostro fino a 269, avanzata 112 px).
        blit_masked(
            c.hdc(),
            163 + c.measure(Style::Bold, &line.name) - 5,
            top + 3,
            GROUP_MARK_SIZE,
            GROUP_MARK,
        );
        shell.hits.add(
            LEFT,
            top,
            RIGHT,
            top + ROW_H,
            Act::InvestGroup(line.account_id),
        );
        if selected {
            c.hline(SIDEBAR_WIDTH, BAND_RIGHT + 1, top + 15, 0x0091_9191);
            // La fascia lascia due pixel di coda a sinistra sotto il filetto.
            c.hline(SIDEBAR_WIDTH, SIDEBAR_WIDTH + 2, top + 16, SELECTED_ROW);
            c.hline(SIDEBAR_WIDTH + 2, right, top + 16, 0x00EC_EEF0);
        } else {
            c.hline(SIDEBAR_WIDTH + 2, right, top + ROW_H, 0x00EC_EEF0);
        }
        return;
    }
    // Clic sulla posizione: si apre «Modifica posizione» sulla riga vera di
    // `holdings`. Alcune posizioni della vista aggregata non portano l'id:
    // si ritrova dal nome, così nessuna riga resta muta. La riga di cassa
    // apre il conto collegato.
    let target = match line.kind {
        Kind::Holding => line
            .holding_id
            .or_else(|| {
                shell
                    .holdings
                    .iter()
                    .find(|h| h.name == line.name)
                    .map(|h| h.holding.id)
            })
            .map(Act::HoldingEdit),
        Kind::Cash => Some(Act::OpenAccount(line.account_id)),
        _ => None,
    };
    if let Some(act) = target {
        shell
            .hits
            .add(SIDEBAR_WIDTH + 1, top, RIGHT, top + ROW_H, act);
    }
    let ink = top + 3;
    match line.kind {
        Kind::Group => {
            c.text(163, ink, &line.name, Style::Bold, TOTAL_INK);
            if !line.value.is_empty() {
                c.text_right(VALUE_RIGHT, ink, &line.value, Style::Bold, TOTAL_INK);
            }
            if !line.gain.is_empty() {
                c.text_right(GAIN_RIGHT, ink, &line.gain, Style::Bold, TOTAL_INK);
            }
        }
        Kind::Holding | Kind::Cash => {
            if !line.symbol.is_empty() {
                let symbol = c.shorten(&line.symbol, Style::Body, 294 - 226, "...");
                c.text(226, ink, &symbol, Style::Body, INK);
            }
            c.text(298, ink, &line.name, Style::Body, INK);
            c.text(480, ink, &line.currency, Style::Body, INK);
            if compact {
                c.amount(VALUE_RIGHT_COMPACT, ink, &line.value, false, Style::Body);
                c.hline(SIDEBAR_WIDTH + 2, right, top + ROW_H, 0x00EC_EEF0);
                return;
            }
            if !line.price.is_empty() {
                let price = c.shorten(&line.price, Style::Body, PRICE_RIGHT - 543, "...");
                c.amount(PRICE_RIGHT, ink, &price, false, Style::Body);
            }
            if !line.change.is_empty() {
                c.amount(CHANGE_RIGHT, ink, &line.change, false, Style::Body);
            }
            if !line.shares.is_empty() {
                c.amount(SHARES_RIGHT, ink, &line.shares, false, Style::Body);
            }
            c.amount(VALUE_RIGHT, ink, &line.value, false, Style::Body);
            if !line.gain.is_empty() {
                c.amount(GAIN_RIGHT, ink, &line.gain, false, Style::Body);
            }
        }
        Kind::Subtotal | Kind::Total => {
            c.text(298, ink, &line.name, Style::Bold, TOTAL_INK);
            // Il totale è allineato al bordo della colonna «Val. merc.» e
            // scavalca il filetto, come nella cattura: non si tronca.
            let right_edge = if compact {
                VALUE_RIGHT_COMPACT
            } else {
                VALUE_RIGHT
            };
            c.text_right(right_edge, ink, &line.value, Style::Bold, TOTAL_INK);
            // Il totale parziale porta anche il guadagno complessivo del conto
            // (4.521,73 sull'archivio di riferimento), in grassetto come il
            // valore accanto.
            if !line.gain.is_empty() {
                c.text_right(GAIN_RIGHT, ink, &line.gain, Style::Bold, TOTAL_INK);
            }
        }
        Kind::Account => {}
    }
    if line.kind == Kind::Subtotal {
        // Il conto si chiude con il filetto scuro del totale parziale, che
        // finisce a 886 come la fascia; oltre riprende il chiaro della griglia.
        c.hline(SIDEBAR_WIDTH + 2, BAND_RIGHT + 1, top + ROW_H, 0x00B1_B1B1);
        c.hline(BAND_RIGHT + 1, right, top + ROW_H, 0x00EC_EEF0);
    } else {
        c.hline(SIDEBAR_WIDTH + 2, right, top + ROW_H, 0x00EC_EEF0);
    }
}

/// Vero se il conto compare ancora nelle righe del portafoglio. Serve ai
/// test del dialogo per osservare l'effetto senza esporre `Line`.
#[cfg(test)]
pub(super) fn portfolio_has_account_line(shell: &Shell, account_id: i64) -> bool {
    portfolio_lines(shell)
        .iter()
        .any(|line| line.account_id == account_id)
}

/// Totale del portafoglio: per ogni conto investimenti il valore delle
/// posizioni più la giacenza, come il «Totale generale» dell'elenco.
pub(super) fn portfolio_total(shell: &Shell) -> Money {
    let mut total = Money::ZERO;
    for account in &portfolio_included_accounts(shell) {
        let market: Money = shell
            .holdings
            .iter()
            .filter(|h| h.holding.account_id == account.id)
            .map(|h| h.market_value)
            .fold(Money::ZERO, |a, b| a + b);
        total += account_total(shell, account, market);
    }
    total
}

/// Valore di un conto investimenti: posizioni, giacenza residua e il conto
/// di cassa collegato (vedi `linked_account`).
fn account_total(shell: &Shell, account: &Account, market: Money) -> Money {
    let balance = shell.app.db.balance(account.id).unwrap_or(Money::ZERO);
    let extra = (balance - market).0.max(0);
    let linked = linked_balance(shell, account);
    market + linked + Money(extra)
}

/// Righe del portafoglio: un blocco per conto investimenti, con le posizioni,
/// la giacenza in contanti e i totali.
fn portfolio_lines(shell: &Shell) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let currency = currency_label(&shell.app.settings_currency);
    // Scelte di «Visualizza»: ordine delle posizioni e raggruppamento per conto.
    let sort = portfolio_sort(shell);
    let descending = portfolio_descending(shell, sort);
    let grouping = portfolio_grouping(shell);
    // «Nessuna intestazione» conserva il vecchio elenco senza righe di conto
    // (e le sue righe di cassa); solo tipo e valuta cambiano il raggruppamento.
    if matches!(grouping, Grouping::Kind | Grouping::Currency) {
        return portfolio_lines_grouped(shell, grouping, sort, descending);
    }
    let group = grouping == Grouping::Account;
    let mut grand = Money::ZERO;
    let mut grand_gain = Money::ZERO;
    for account in &portfolio_included_accounts(shell) {
        let mut holdings: Vec<&HoldingView> = shell
            .holdings
            .iter()
            .filter(|h| h.holding.account_id == account.id)
            .collect();
        holdings.sort_by(|a, b| a.name.cmp(&b.name));
        let market: Money = holdings
            .iter()
            .map(|h| h.market_value)
            .fold(Money::ZERO, |a, b| a + b);
        let balance = shell.app.db.balance(account.id).unwrap_or(Money::ZERO);
        let extra = (balance - market).0.max(0);
        // La riga di cassa è il saldo del conto collegato, non il residuo del
        // conto titoli: nei blocchi pensionistici l'originale scrive
        // «Versamenti» 3.000.000 e chiude a 10.000.000, con i 7.000.000 di
        // posizioni non elencate che restano nel totale.
        let cash = linked_balance(shell, account);
        let total = market + cash + Money(extra);
        grand += total;

        let collapsed = shell.invest_collapsed.contains(&account.id);
        if group {
            out.push(Line {
                kind: Kind::Account,
                account_id: account.id,
                holding_id: None,
                name: account.name.clone(),
                symbol: String::new(),
                price: String::new(),
                change: String::new(),
                shares: String::new(),
                value: String::new(),
                gain: String::new(),
                currency: String::new(),
            });
        }
        if !collapsed {
            // Nome, ultimo prezzo, prezzo precedente, quote, valore e
            // guadagno di ogni riga. Il prezzo precedente serve alla colonna
            // «Variazione»: senza quotazione resta una variazione nulla.
            let mut rows: Vec<PortfolioRow> = holdings
                .iter()
                .map(|h| {
                    let prev = shell
                        .securities
                        .iter()
                        .find(|s| s.id == h.holding.security_id)
                        .map(|s| s.prev_close)
                        .unwrap_or(Price::ZERO);
                    (
                        h.name.clone(),
                        h.price,
                        prev,
                        h.holding.shares,
                        h.market_value,
                        h.gain,
                        (h.holding.id != 0).then_some(h.holding.id),
                        h.symbol.clone(),
                    )
                })
                .collect();
            // I titoli comprati e poi usciti restano in elenco con zero quote,
            // come gli indici dell'archivio di riferimento.
            for movement in shell
                .app
                .db
                .investment_transactions(Some(account.id))
                .unwrap_or_default()
            {
                if holdings
                    .iter()
                    .any(|h| h.holding.security_id == movement.security_id)
                {
                    continue;
                }
                let Some(security) = shell
                    .securities
                    .iter()
                    .find(|s| s.id == movement.security_id)
                else {
                    continue;
                };
                if rows.iter().any(|(name, ..)| *name == security.name) {
                    continue;
                }
                rows.push((
                    security.name.clone(),
                    security.price,
                    security.prev_close,
                    0.0,
                    Money::ZERO,
                    Money::ZERO,
                    None,
                    security.symbol.clone(),
                ));
            }
            sort_portfolio_rows(&mut rows, sort, descending);
            for (name, price, prev, shares, value, gain, holding_id, symbol) in &rows {
                let priced = !price.is_zero();
                out.push(Line {
                    kind: Kind::Holding,
                    account_id: account.id,
                    holding_id: *holding_id,
                    name: name.clone(),
                    symbol: symbol.clone(),
                    price: if priced {
                        super::price_number(*price)
                    } else {
                        String::new()
                    },
                    // La variazione è quella del titolo, a tre decimali: è la
                    // colonna che l'originale mostra accanto al prezzo.
                    change: change_text(*price, *prev),
                    shares: if *shares == 0.0 {
                        String::new()
                    } else {
                        shares_text(*shares)
                    },
                    value: if *shares == 0.0 {
                        String::new()
                    } else {
                        plain(&shell.app, *value)
                    },
                    gain: if gain.is_zero() {
                        String::new()
                    } else {
                        plain(&shell.app, *gain)
                    },
                    currency: currency.clone(),
                });
            }
            if cash.0 != 0 {
                out.push(Line {
                    kind: Kind::Cash,
                    account_id: account.id,
                    holding_id: None,
                    name: format!("{} --- {currency}", account.cash_row_label()),
                    symbol: String::new(),
                    price: String::new(),
                    change: String::new(),
                    shares: String::new(),
                    value: plain(&shell.app, cash),
                    gain: String::new(),
                    currency: currency.clone(),
                });
            }
            if group {
                out.push(Line {
                    kind: Kind::Subtotal,
                    account_id: account.id,
                    holding_id: None,
                    name: "Valore complessivo del conto".into(),
                    symbol: String::new(),
                    price: String::new(),
                    change: String::new(),
                    shares: String::new(),
                    // I totali dell'originale sono cifre senza valuta, come le
                    // celle sopra.
                    value: plain(&shell.app, total),
                    gain: {
                        let sum = holdings
                            .iter()
                            .map(|h| h.gain)
                            .fold(Money::ZERO, |a, b| a + b);
                        grand_gain += sum;
                        if sum.is_zero() {
                            String::new()
                        } else {
                            plain(&shell.app, sum)
                        }
                    },
                    currency: String::new(),
                });
            }
        }
    }
    out.push(Line {
        kind: Kind::Total,
        account_id: 0,
        holding_id: None,
        name: "Totale generale".into(),
        symbol: String::new(),
        price: String::new(),
        change: String::new(),
        shares: String::new(),
        value: plain(&shell.app, grand),
        // La riga «Totale generale» porta il guadagno complessivo nella colonna
        // «Guadagno»: la cattura ci scrive 4.521,73 sopra i 17.386,36.
        gain: if grand_gain.is_zero() {
            String::new()
        } else {
            plain(&shell.app, grand_gain)
        },
        currency: String::new(),
    });
    out
}

/// Elenco raggruppato per tipo o valuta: le posizioni sono quelle reali di
/// `holdings`, i totali sono la somma del gruppo. Non inventa righe di cassa
/// che il raggruppamento per tipo/valuta non sa attribuire.
fn portfolio_lines_grouped(
    shell: &Shell,
    grouping: Grouping,
    sort: usize,
    descending: bool,
) -> Vec<Line> {
    let mut out = Vec::new();
    let mut total = Money::ZERO;
    let mut total_gain = Money::ZERO;
    let holdings = portfolio_holdings(shell);
    for group in portfolio_view::groups(&holdings, grouping) {
        if grouping != Grouping::None {
            out.push(Line {
                kind: Kind::Group,
                account_id: 0,
                holding_id: None,
                name: group.title.clone(),
                symbol: String::new(),
                currency: String::new(),
                price: String::new(),
                change: String::new(),
                shares: String::new(),
                value: plain(&shell.app, group.market_value),
                gain: if group.gain.is_zero() {
                    String::new()
                } else {
                    plain(&shell.app, group.gain)
                },
            });
        }
        let mut rows: Vec<&HoldingView> = group
            .rows
            .iter()
            .filter_map(|index| holdings.get(*index))
            .collect();
        rows.sort_by(|a, b| match sort {
            1 => a.market_value.cmp(&b.market_value),
            2 => a.gain.cmp(&b.gain),
            _ => a.name.cmp(&b.name),
        });
        if descending {
            rows.reverse();
        }
        for holding in rows {
            let previous = shell
                .securities
                .iter()
                .find(|security| security.id == holding.holding.security_id)
                .map(|security| security.prev_close)
                .unwrap_or(Price::ZERO);
            out.push(Line {
                kind: Kind::Holding,
                account_id: holding.holding.account_id,
                holding_id: (holding.holding.id != 0).then_some(holding.holding.id),
                name: holding.name.clone(),
                symbol: holding.symbol.clone(),
                currency: currency_label(&holding.currency),
                price: if holding.price.is_zero() {
                    String::new()
                } else {
                    super::price_number(holding.price)
                },
                change: change_text(holding.price, previous),
                shares: shares_text(holding.holding.shares),
                value: plain(&shell.app, holding.market_value),
                gain: if holding.gain.is_zero() {
                    String::new()
                } else {
                    plain(&shell.app, holding.gain)
                },
            });
        }
        if grouping != Grouping::None {
            out.push(Line {
                kind: Kind::Subtotal,
                account_id: 0,
                holding_id: None,
                name: format!("Totale {}", group.title),
                symbol: String::new(),
                currency: String::new(),
                price: String::new(),
                change: String::new(),
                shares: String::new(),
                value: plain(&shell.app, group.market_value),
                gain: if group.gain.is_zero() {
                    String::new()
                } else {
                    plain(&shell.app, group.gain)
                },
            });
        }
        total += group.market_value;
        total_gain += group.gain;
    }
    out.push(Line {
        kind: Kind::Total,
        account_id: 0,
        holding_id: None,
        name: "Totale generale".into(),
        symbol: String::new(),
        currency: String::new(),
        price: String::new(),
        change: String::new(),
        shares: String::new(),
        value: plain(&shell.app, total),
        gain: if total_gain.is_zero() {
            String::new()
        } else {
            plain(&shell.app, total_gain)
        },
    });
    out
}

/// Conto corrente che alimenta un conto investimenti: l'archivio lo dichiara
/// con `hacctRel`, non con il nome. Il conto titoli non tiene la liquidità in
/// sé, la tiene il conto accanto.
fn linked_account<'a>(shell: &'a Shell, account: &Account) -> Option<&'a Account> {
    let id = account.linked_account_id?;
    shell.app.accounts.iter().find(|a| a.id == id)
}

/// Saldo del conto collegato, se c'è.
fn linked_balance(shell: &Shell, account: &Account) -> Money {
    linked_account(shell, account)
        .and_then(|a| shell.app.db.balance(a.id).ok())
        .unwrap_or(Money::ZERO)
}

/// Quantità con tre decimali e separatore delle migliaia, come le mostra
/// Money: 1.500,000.
fn shares_text(shares: f64) -> String {
    let total = (shares * 1000.0).round() as i64;
    format!("{},{:03}", grouped(total / 1000), (total % 1000).abs())
}

/// Variazione fra prezzo e prezzo precedente, a tre decimali come il prezzo
/// (colonna «Variazione»). Senza un prezzo precedente non c'è variazione.
fn change_text(price: Price, prev: Price) -> String {
    if prev.is_zero() {
        "0,000".into()
    } else {
        super::price_number(price - prev)
    }
}

/// Intero con il punto ogni tre cifre: 356500000 → «356.500.000».
fn grouped(value: i64) -> String {
    let digits: Vec<char> = value.abs().to_string().chars().collect();
    let mut out = String::new();
    for (index, digit) in digits.iter().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push('.');
        }
        out.push(*digit);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Variazione del giorno e totale precedente: somma di (ultimo prezzo −
/// prezzo precedente) × quote, e di prezzo precedente × quote. Le posizioni
/// senza prezzo precedente non entrano in nessuno dei due (non c'è un
/// termine di paragone), così il conto resta onesto anche dopo un import.
fn portfolio_variation(shell: &Shell) -> (Money, Money) {
    let mut change = Money::ZERO;
    let mut previous = Money::ZERO;
    let holdings = portfolio_holdings(shell);
    for h in &holdings {
        let Some(sec) = shell
            .securities
            .iter()
            .find(|s| s.id == h.holding.security_id)
        else {
            continue;
        };
        if sec.prev_close.is_zero() {
            continue;
        }
        change += (sec.price - sec.prev_close).value(h.holding.shares);
        previous += sec.prev_close.value(h.holding.shares);
    }
    (change, previous)
}

/// Segno e arrotondamento della variazione percentuale: «0%» quando non c'è
/// nulla da confrontare, «+1%»/«-1%» altrimenti (come la banda dell'originale).
fn percent_text(change: Money, previous: Money) -> String {
    if previous.is_zero() {
        return "0%".into();
    }
    let percent = change.units() / previous.units() * 100.0;
    if percent.abs() < 0.5 {
        "0%".into()
    } else {
        format!("{percent:+.0}%")
    }
}

/// Simbolo della valuta come lo scrive la banda: «€», «Lit», o il codice.
fn currency_symbol(code: &str) -> String {
    match code {
        "ITL" | "LIT" => "Lit".into(),
        "EUR" => "€".into(),
        other => other.into(),
    }
}

/// Importo senza valuta e con due decimali: le celle della tabella non
/// ripetono «Lit» a ogni riga.
fn plain(app: &MoneyApp, value: Money) -> String {
    strip_currency(&money(app, value), &app.settings_currency)
}

/// Toglie la valuta da un importo già formattato: la valuta segue il numero
/// («150,00 €», «150,00 Lit»). Il codice sconosciuto resta davanti come lo
/// scrive `format_money`.
fn strip_currency(shown: &str, code: &str) -> String {
    match code {
        "ITL" | "LIT" => shown.trim_end_matches(" Lit").to_string(),
        "EUR" | "€" => shown.trim_end_matches(" €").to_string(),
        other => {
            let prefix = format!("{other} ");
            shown.strip_prefix(&prefix).unwrap_or(shown).to_string()
        }
    }
}

fn currency_label(code: &str) -> String {
    match code {
        "ITL" | "LIT" => "Lira italiana".into(),
        "EUR" => "Euro".into(),
        other => other.into(),
    }
}

// -------------------------------------------------------------------- conti

fn accounts(shell: &mut Shell, c: &Canvas) {
    let hdc = c.hdc();
    let right = 1336;
    let list: Vec<Account> = shell
        .app
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Investment)
        .cloned()
        .collect();
    let market: Money = shell
        .holdings
        .iter()
        .map(|holding| holding.market_value)
        .sum();

    // ---------------------------------------------------------- testata
    shell.soft_card(
        hdc,
        Rect {
            left: 156,
            top: 92,
            right,
            bottom: 196,
        },
    );
    c.text(178, 108, "CONTI INVESTIMENTI", Style::Label, ACCENT_DARK);
    c.text(178, 124, "I tuoi conti di investimento", Style::Heading, INK);
    c.text(
        178,
        150,
        &format!("{} conti collegati · titoli {}", list.len(), money(&shell.app, market)),
        Style::Body,
        MUTED,
    );
    shell.primary_button(
        hdc,
        Rect {
            left: 1120,
            top: 106,
            right: 1318,
            bottom: 134,
        },
        "Imposta conti",
        Act::AccountNew,
    );

    // ------------------------------------------------------------ elenco
    shell.soft_card(
        hdc,
        Rect {
            left: 156,
            top: 206,
            right,
            bottom: 690,
        },
    );
    c.text(178, 222, "Conti", Style::Heading, INK);
    c.text_right(
        1318,
        226,
        &format!("Totale titoli {}", money(&shell.app, market)),
        Style::Small,
        MUTED,
    );
    c.hline(178, 1318, 250, BORDER);
    if list.is_empty() {
        c.text(178, 286, "Nessun conto di investimento.", Style::Body, MUTED);
        shell.primary_button(
            hdc,
            Rect {
                left: 178,
                top: 312,
                right: 360,
                bottom: 340,
            },
            "Apri un conto",
            Act::AccountNew,
        );
        return;
    }
    let mut y = 270;
    for account in &list {
        let value: Money = shell
            .holdings
            .iter()
            .filter(|holding| holding.holding.account_id == account.id)
            .map(|holding| holding.market_value)
            .sum();
        let balance = shell.app.db.balance(account.id).unwrap_or(Money::ZERO);
        c.ellipse(
            Rect {
                left: 178,
                top: y + 5,
                right: 190,
                bottom: y + 17,
            },
            ACCENT,
        );
        c.text(
            204,
            y,
            &ellipsis(&account.name, hdc, shell.fonts, Style::Bold, 420),
            Style::Bold,
            INK,
        );
        let detail = if account.institution.is_empty() {
            account.kind.label().to_string()
        } else {
            account.institution.clone()
        };
        c.text(
            204,
            y + 18,
            &ellipsis(&detail, hdc, shell.fonts, Style::Small, 360),
            Style::Small,
            MUTED,
        );
        c.text_right(1030, y, &money(&shell.app, value), Style::Bold, INK);
        c.text_right(1030, y + 18, "Valore di mercato", Style::Small, MUTED);
        c.text_right(1318, y, &money(&shell.app, balance), Style::Bold, INK);
        c.text_right(1318, y + 18, "Liquidità", Style::Small, MUTED);
        shell.hits.add_labeled(
            166,
            y - 4,
            right - 12,
            y + 38,
            Act::Account(account.id),
            "Conto investimenti",
        );
        c.hline(178, 1318, y + 46, BORDER);
        y += 54;
    }
}

// ------------------------------------------------------------ barra laterale

/// Barra laterale dell'area: fondo grigio, fascia dorata a y 66..86 e, sulla
/// pagina d'ingresso, l'illustrazione al posto dei comandi.
pub(super) fn paint_sidebar(shell: &mut Shell, hdc: Hdc, client: Rect) {
    let c = Canvas::new(hdc, shell.fonts);
    Sidebar::strip(&c, TOOLBAR_HEIGHT, TAB_TOP, TOOLBAR_BG);
    // La fascia è un rettangolo pieno (195,153,71) con l'etichetta che comincia
    // a 10: nessun filetto, nessuna sfumatura. Qui l'etichetta è bianca piena
    // (255,255,255), come sulla cattura; la costante condivisa della barra è un
    // bianco caldo (247,247,239) che su questa fascia si vedeva.
    // La scheda «Conti» mostra il ramo padre chiuso sopra la fascia
    // dell'area: triangolo, «Conti» bianco e sottolineatura della lettera
    // di scelta rapida.
    if shell.invest_tab == Tab::Accounts {
        for (row, left, right) in [
            (54, 9, 17),
            (55, 10, 16),
            (56, 11, 15),
            (57, 12, 14),
            (58, 13, 13),
        ] {
            c.fill(
                Rect {
                    left,
                    top: row,
                    right: right + 1,
                    bottom: row + 1,
                },
                WHITE,
            );
        }
        c.text(25, 53, "Conti", Style::Bold, WHITE);
        c.hline(25, 31, 62, WHITE);
    }
    c.fill(
        Rect {
            left: 0,
            top: TAB_TOP,
            right: SIDEBAR_WIDTH,
            bottom: TAB_TOP + TAB_H,
        },
        RAIL_HOVER,
    );
    c.fill(
        Rect {
            left: 0,
            top: TAB_TOP + 4,
            right: 3,
            bottom: TAB_TOP + TAB_H - 4,
        },
        ACCENT,
    );
    // Sulla pagina d'ingresso (HTML) l'originale scrive l'etichetta in nero;
    // su Portafoglio e Conti, che sono native, in bianco pieno.
    c.text(10, TAB_TOP + 5, "Investimenti", Style::Bold, WHITE);
    Sidebar::strip(&c, TAB_TOP + TAB_H, client.bottom, SIDEBAR_BG);
    match shell.invest_tab {
        Tab::Area => {
            // La colonna serve a raggiungere le pagine dell'area, non a
            // ripetere un grafico che vive già nel corpo della pagina.
            Sidebar::section(&c, 98, "Operazioni", true);
            Sidebar::rule(&c, 112);
            Sidebar::link(
                &c,
                &mut shell.hits,
                8,
                120,
                "Apri il portafoglio",
                Act::InvestTab(0),
                true,
            );
            Sidebar::link(
                &c,
                &mut shell.hits,
                8,
                139,
                "Conti investimenti",
                Act::InvestTab(1),
                true,
            );
            Sidebar::link(
                &c,
                &mut shell.hits,
                8,
                158,
                "Cerca un titolo",
                Act::InvestTab(2),
                true,
            );
            Sidebar::link(
                &c,
                &mut shell.hits,
                8,
                177,
                "Aggiorna prezzi",
                Act::PriceEdit(0),
                true,
            );
        }
        Tab::Portfolio => portfolio_commands(shell, &c),
        Tab::Analysis => analysis_commands(shell, &c),
        Tab::Accounts => account_commands(shell, &c),
        Tab::Search => search_commands(shell, &c),
    }
    // La colonna 144 è grigia sopra l'angolo della fascia (righe 20..27) e
    // crema dalla 28 in giù, come nelle altre aree.
    fill(
        hdc,
        Rect {
            left: SIDEBAR_WIDTH,
            top: TOOLBAR_HEIGHT,
            right: SIDEBAR_WIDTH + 1,
            bottom: 28,
        },
        TOOLBAR_BG,
    );
    fill(
        hdc,
        Rect {
            left: SIDEBAR_WIDTH,
            top: 28,
            right: SIDEBAR_WIDTH + 1,
            bottom: client.bottom,
        },
        CREAM,
    );
    // La pagina Conti chiude la colonna con la riga verde della cattura.
    if shell.invest_tab == Tab::Accounts {
        fill(
            hdc,
            Rect {
                left: 0,
                top: client.bottom - 1,
                right: SIDEBAR_WIDTH,
                bottom: client.bottom,
            },
            0x00BF_D8BF,
        );
    }
}

fn portfolio_commands(shell: &mut Shell, c: &Canvas) {
    // La cattura non ha il conto evidenziato: in quello stato l'originale
    // mostra solo «Immetti operazioni» e «Analizza portafoglio». Le azioni
    // sul titolo compaiono dopo aver scelto un conto (riga evidenziata),
    // così restano raggiungibili senza alterare la schermata iniziale.
    let actions = shell.invest_focus && shell.invest_selected.is_some();
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::link(
        c,
        hits,
        8,
        139,
        "Aggiungi investimento",
        Act::TradeNew,
        false,
    );
    Sidebar::link(
        c,
        hits,
        8,
        158,
        "Utilizza investimenti",
        Act::InvestTab(1),
        true,
    );
    Sidebar::link(
        c,
        hits,
        8,
        177,
        "Registra attività",
        Act::Go(Page::Transactions),
        true,
    );
    // La voce «Visualizza» apre il raggruppamento originale 25606. Le colonne
    // restano sul clic dell'intestazione, che apre il modulo 25503.
    Sidebar::link(c, hits, 8, 196, "Visualizza", Act::PortfolioGrouping, true);
    Sidebar::section(c, 227, "Altre operazioni", false);
    Sidebar::rule(c, 241);
    Sidebar::link(
        c,
        hits,
        8,
        249,
        "Immetti operazioni",
        Act::Go(Page::Transactions),
        true,
    );
    Sidebar::link(
        c,
        hits,
        8,
        268,
        "Analizza portafoglio",
        Act::PortfolioAnalysis,
        true,
    );
    if actions {
        Sidebar::link(
            c,
            hits,
            8,
            287,
            "Cambia quote...",
            Act::PortfolioShares,
            true,
        );
        Sidebar::link(
            c,
            hits,
            8,
            306,
            "Elimina investimento...",
            Act::PortfolioDelete,
            true,
        );
        Sidebar::link(
            c,
            hits,
            8,
            325,
            "Conti del portafoglio...",
            Act::PortfolioAccounts,
            true,
        );
        // Finestre originali del lotto 1A.1: percorso diretto dalla pagina.
        Sidebar::link(
            c,
            hits,
            8,
            344,
            "Verifica portafoglio...",
            Act::TemplateOpen(25612),
            true,
        );
        Sidebar::link(
            c,
            hits,
            8,
            363,
            "Imposta stampa...",
            Act::TemplateOpen(12506),
            true,
        );
        Sidebar::link(
            c,
            hits,
            8,
            382,
            "Colonne portafoglio...",
            Act::TemplateOpen(25503),
            true,
        );
        Sidebar::link(
            c,
            hits,
            8,
            401,
            "Personalizza visualizzazione...",
            Act::TemplateOpen(25607),
            true,
        );
        Sidebar::link(
            c,
            hits,
            8,
            420,
            "Ricerca quotazione...",
            Act::TemplateOpen(25618),
            true,
        );
    }
    // In fondo l'originale scrive «In linea», più smorto delle altre voci:
    // i Servizi in linea sono chiusi e il clic lo dice.
    // La scritta sta dentro un rettangolo di fondo più scuro (54,54,54):
    // l'originale la disegna con il fondo opaco, non trasparente.
    c.fill(
        Rect {
            left: 8,
            top: 618,
            right: 44,
            bottom: 631,
        },
        0x0036_3636,
    );
    c.text(8, 620, "In linea", Style::Body, ONLINE_DIM);
    hits.add(4, 616, 132, 632, Act::OnlineMissing("Servizi in linea"));
    // La cattura non ha «Nuova posizione» in questa barra: la voce non si
    // disegna (aggiungere una posizione resta su «Aggiungi investimento»).
}

#[allow(dead_code)]
fn analysis_commands_legacy(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::link(
        c,
        hits,
        8,
        139,
        "Visualizza portafoglio",
        Act::InvestTab(0),
        true,
    );
    Sidebar::link(c, hits, 8, 158, "Ricerca titoli", Act::InvestTab(2), true);
    Sidebar::section(c, 190, "Altre operazioni", false);
    Sidebar::rule(c, 204);
    Sidebar::link(c, hits, 8, 212, "Personalizza...", Act::PortfolioView, true);
    Sidebar::link(c, hits, 8, 231, "Esporta CSV", Act::ExportCsv, true);
}

fn analysis_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Verifica", true);
    Sidebar::rule(c, 112);
    Sidebar::link(
        c,
        hits,
        8,
        120,
        "Torna al portafoglio",
        Act::InvestTab(0),
        true,
    );
    Sidebar::link(c, hits, 8, 139, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::link(c, hits, 8, 158, "Ricerca titoli", Act::InvestTab(2), true);
    Sidebar::section(c, 190, "Altre operazioni", false);
    Sidebar::rule(c, 204);
    Sidebar::link(c, hits, 8, 212, "Personalizza...", Act::PortfolioView, true);
    Sidebar::link(c, hits, 8, 231, "Esporta CSV", Act::ExportCsv, true);
}

fn search_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(
        c,
        hits,
        8,
        120,
        "Cerca sul Web",
        Act::SecuritySearchWeb,
        true,
    );
    Sidebar::link(
        c,
        hits,
        8,
        139,
        "Visualizza portafoglio",
        Act::InvestTab(0),
        true,
    );
    Sidebar::link(
        c,
        hits,
        8,
        158,
        "Verifica portafoglio",
        Act::PortfolioAnalysis,
        true,
    );
    Sidebar::link(c, hits, 8, 177, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::section(c, 209, "Altre operazioni", false);
    Sidebar::rule(c, 223);
    Sidebar::link(
        c,
        hits,
        8,
        231,
        "Aggiungi investimento",
        Act::TradeNew,
        true,
    );
}

fn account_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Imposta conti", Act::AccountNew, false);
    Sidebar::link(
        c,
        hits,
        8,
        139,
        "Ricevi estratti conto in",
        Act::OnlineMissing("Servizi in linea"),
        false,
    );
    Sidebar::link(
        c,
        hits,
        8,
        152,
        "linea",
        Act::OnlineMissing("Servizi in linea"),
        false,
    );
    Sidebar::link(
        c,
        hits,
        8,
        171,
        "Effettua pagamenti",
        Act::Go(Page::Scheduled),
        false,
    );
    Sidebar::link(c, hits, 8, 190, "Trova operazione", Act::Find, false);
    // «Attività speciali» sono i titoli che non nascono da un acquisto:
    // l'archivio li crea qui, come faceva il pulsante della vecchia pagina.
    Sidebar::link(
        c,
        hits,
        8,
        209,
        "Registra attività",
        Act::SecurityNew,
        true,
    );
    Sidebar::section(c, 240, "Modifica", false);
    Sidebar::section(c, 253, "visualizzazione:", false);
    Sidebar::rule(c, 267);
    Sidebar::link(
        c,
        hits,
        8,
        275,
        "Ordina conti per",
        Act::TemplateOpen(25605),
        true,
    );
    Sidebar::link(
        c,
        hits,
        8,
        294,
        "Visualizza tutti gli altri",
        Act::Go(Page::Accounts),
        false,
    );
    Sidebar::link(c, hits, 8, 307, "conti", Act::Go(Page::Accounts), false);
}

// ------------------------------------------------------- verifica portafoglio

/// Tinta delle fasce della verifica: è l'ocra (195,153,71) delle catture.
const ANALYSIS_BAND: u32 = ACCENT_DARK;
/// Pastelli delle torte, nello stesso ordine delle righe. Sono COLORREF
/// (0x00BBGGRR): il rosso è il canale basso, il blu quello alto.
const PIE_COLORS: [u32; 5] = [ACCENT, CHART_AMBER, CHART_INDIGO, CHART_ROSE, CHART_SLATE];

#[allow(dead_code)]
fn analysis_legacy(shell: &mut Shell, c: &Canvas, client: Rect) {
    let today = crate::model::today();
    let balances: Vec<(i64, Money)> = shell
        .app
        .accounts
        .iter()
        .map(|a| (a.id, shell.app.db.balance(a.id).unwrap_or(Money::ZERO)))
        .collect();
    let excluded = setting_ids(shell, PORTFOLIO_EXCLUDED_SETTING);
    let accounts: Vec<Account> = shell
        .app
        .accounts
        .iter()
        .filter(|account| {
            account.kind != AccountKind::Investment || !excluded.contains(&account.id)
        })
        .cloned()
        .collect();
    let holdings = portfolio_holdings(shell);
    let txs: Vec<_> = shell
        .app
        .db
        .investment_transactions(None)
        .unwrap_or_default()
        .into_iter()
        .filter(|movement| !excluded.contains(&movement.account_id))
        .collect();
    let report =
        crate::engine::portfolio_analysis::analyze(&accounts, &holdings, &balances, &txs, today);
    let right = (client.right - 20).max(900);
    c.fill(
        Rect {
            left: SIDEBAR_WIDTH,
            top: 86,
            right,
            bottom: client.bottom,
        },
        WHITE,
    );
    c.text_center(
        158,
        right,
        126,
        "Verifica portafoglio Cifra",
        Style::Title,
        INK,
    );
    c.text_center(
        158,
        right,
        154,
        &format!("In data {}", date_it(today)),
        Style::Body,
        INK,
    );

    // ---------------------------------------------------- allocazione attività
    c.fill(
        Rect {
            left: 158,
            top: 184,
            right,
            bottom: 204,
        },
        ANALYSIS_BAND,
    );
    c.text(
        163,
        188,
        "Allocazione portafoglio investimenti corrente",
        Style::Bold,
        WHITE,
    );
    c.text(172, 220, "Il portafoglio è allocato tra:", Style::Bold, INK);
    c.text_right(680, 244, "Valore", Style::Bold, INK);
    c.text_right(800, 244, "Percentuale", Style::Bold, INK);
    c.hline(520, 805, 259, 0x00B1_B1B1);
    let mut y = 262;
    for row in &report.allocation {
        c.text(172, y, row.label, Style::Body, INK);
        c.text_right(680, y, &money(&shell.app, row.value), Style::Body, INK);
        c.text_right(800, y, &percent_label(row.percent), Style::Body, INK);
        y += 17;
    }
    c.hline(520, 805, y + 4, 0x00B1_B1B1);
    c.text(
        172,
        y + 10,
        "Valore di mercato complessivo",
        Style::Body,
        INK,
    );
    c.text_right(
        680,
        y + 10,
        &money(&shell.app, report.total),
        Style::Body,
        INK,
    );
    c.text_right(
        800,
        y + 10,
        &percent_label(if report.total.is_zero() { 0.0 } else { 100.0 }),
        Style::Body,
        INK,
    );
    let first: Vec<(String, Money)> = report
        .allocation
        .iter()
        .map(|r| (r.label.to_string(), r.value))
        .collect();
    pie_chart(c, 1004, 300, 62, &first, report.total);
    legend(c, 1080, 270, &first);

    // ------------------------------------------------------- tipi di titolo
    c.text(
        172,
        402,
        "Il portafoglio è suddiviso nei seguenti tipi di investimenti:",
        Style::Bold,
        INK,
    );
    c.text_right(680, 424, "Valore", Style::Bold, INK);
    c.text_right(800, 424, "Percentuale", Style::Bold, INK);
    c.hline(520, 805, 439, 0x00B1_B1B1);
    let mut y2 = 442;
    for row in &report.types {
        c.text(172, y2, &row.label, Style::Body, INK);
        c.text_right(680, y2, &money(&shell.app, row.value), Style::Body, INK);
        c.text_right(800, y2, &percent_label(row.percent), Style::Body, INK);
        y2 += 17;
    }
    if report.types.is_empty() {
        c.text(172, y2, "Nessun titolo in portafoglio.", Style::Body, MUTED);
        y2 += 17;
    }
    c.hline(520, 805, y2 + 4, 0x00B1_B1B1);
    c.text(
        172,
        y2 + 10,
        "Valore di mercato complessivo",
        Style::Body,
        INK,
    );
    c.text_right(
        680,
        y2 + 10,
        &money(&shell.app, report.total),
        Style::Body,
        INK,
    );
    c.text_right(
        800,
        y2 + 10,
        &percent_label(if report.total.is_zero() { 0.0 } else { 100.0 }),
        Style::Body,
        INK,
    );
    let types: Vec<(String, Money)> = report
        .types
        .iter()
        .map(|r| (r.label.clone(), r.value))
        .collect();
    let type_total: Money = types.iter().map(|(_, v)| *v).sum();
    pie_chart(c, 1004, 480, 62, &types, type_total);
    legend(c, 1080, 450, &types);

    c.text(
        172,
        568,
        "• Per visualizzare tutti gli investimenti raggruppati per tipo di investimento, personalizzare la visualizzazione del Portafoglio in modo che raggruppi gli investimenti per tipo di investimento.",
        Style::Small,
        MUTED,
    );

    // ------------------------------------------------------------- rendimento
    c.fill(
        Rect {
            left: 158,
            top: 594,
            right,
            bottom: 614,
        },
        ANALYSIS_BAND,
    );
    c.text(163, 598, "Rendimento", Style::Bold, WHITE);
    c.text_right(700, 622, "Anno data odierna", Style::Bold, INK);
    c.text_right(880, 622, "Ultimi 12 mesi", Style::Bold, INK);
    c.hline(630, 890, 636, 0x00B1_B1B1);
    c.text(172, 644, "Portafoglio", Style::Body, INK);
    c.text_right(700, 644, &return_label(report.ytd_return), Style::Body, INK);
    c.text_right(
        880,
        644,
        &return_label(report.year_return),
        Style::Body,
        INK,
    );
    c.text(
        172,
        672,
        "Il rendimento è calcolato sui flussi di cassa del portafoglio (XIRR); se i movimenti non bastano compare n/d.",
        Style::Small,
        MUTED,
    );
}

fn analysis(shell: &mut Shell, c: &Canvas, client: Rect) {
    let reference = crate::model::month_bounds(&shell.app.month).1;
    let balances: Vec<(i64, Money)> = shell
        .app
        .accounts
        .iter()
        .map(|a| (a.id, shell.app.db.balance(a.id).unwrap_or(Money::ZERO)))
        .collect();
    let excluded = setting_ids(shell, PORTFOLIO_EXCLUDED_SETTING);
    let accounts: Vec<Account> = shell
        .app
        .accounts
        .iter()
        .filter(|account| {
            account.kind != AccountKind::Investment || !excluded.contains(&account.id)
        })
        .cloned()
        .collect();
    let holdings = portfolio_holdings(shell);
    let txs: Vec<_> = shell
        .app
        .db
        .investment_transactions(None)
        .unwrap_or_default()
        .into_iter()
        .filter(|movement| !excluded.contains(&movement.account_id))
        .collect();
    let report =
        crate::engine::portfolio_analysis::analyze(&accounts, &holdings, &balances, &txs, reference);
    let right = (client.right - 20).max(900);
    let bottom = client.bottom - 14;
    let cash = report
        .allocation
        .iter()
        .find(|row| row.label.eq_ignore_ascii_case("Contanti"))
        .map(|row| row.value)
        .unwrap_or(Money::ZERO);
    let invested = report.total - cash;
    let ytd = return_label(report.ytd_return);
    let ytd_color = match report.ytd_return {
        Some(value) if value < 0.0 => NEGATIVE,
        Some(_) => POSITIVE,
        None => MUTED,
    };
    // Quando la fixture non ha flussi buy/sell, XIRR non è calcolabile: al
    // posto di un «n/d» la pagina mostra il guadagno non realizzato, che è
    // già documentato dal costo di carico delle posizioni.
    let unrealized: Money = holdings.iter().map(|holding| holding.gain).sum();
    let held_value: Money = holdings
        .iter()
        .map(|holding| holding.market_value)
        .sum();
    let acquisition_cost = held_value - unrealized;
    let unrealized_pct = if acquisition_cost.is_zero() {
        0.0
    } else {
        unrealized.units() / acquisition_cost.units() * 100.0
    };
    let unrealized_label = format!("{:+.1}%", unrealized_pct).replace('.', ",");
    let unrealized_color = if unrealized.0 < 0 { NEGATIVE } else { POSITIVE };

    // ---------------------------------------------------------- testata
    shell.soft_card(
        c.hdc(),
        Rect {
            left: 156,
            top: 96,
            right,
            bottom: 180,
        },
    );
    c.text(
        176,
        110,
        "VERIFICA PORTAFOGLIO",
        Style::Label,
        ACCENT_DARK,
    );
    c.text(176, 124, "Analisi del portafoglio", Style::Heading, INK);
    c.text(
        176,
        156,
        &format!(
            "Dati al {} · valore di mercato {}",
            date_it(reference),
            money(&shell.app, report.total)
        ),
        Style::Body,
        MUTED,
    );
    shell.secondary_button(
        c.hdc(),
        Rect {
            left: right - 220,
            top: 112,
            right: right - 20,
            bottom: 140,
        },
        "Torna al portafoglio",
        Act::InvestTab(0),
    );
    shell.primary_button(
        c.hdc(),
        Rect {
            left: right - 220,
            top: 146,
            right: right - 20,
            bottom: 172,
        },
        "Aggiorna prezzi",
        Act::PriceEdit(0),
    );

    // ------------------------------------------------------------- KPI
    let gap = 10;
    let card_width = (right - 156 - gap * 3) / 4;
    shell.kpi(
        c.hdc(),
        156,
        188,
        card_width,
        "VALORE TOTALE",
        &money(&shell.app, report.total),
        "valore di mercato",
        INK,
    );
    shell.kpi(
        c.hdc(),
        156 + card_width + gap,
        188,
        card_width,
        "INVESTITO",
        &money(&shell.app, invested),
        "capitale investito",
        INK,
    );
    shell.kpi(
        c.hdc(),
        156 + (card_width + gap) * 2,
        188,
        card_width,
        "LIQUIDITÀ",
        &money(&shell.app, cash),
        "conti e disponibilità",
        ACCENT_DARK,
    );
    if report.ytd_return.is_some() {
        shell.kpi(
            c.hdc(),
            156 + (card_width + gap) * 3,
            188,
            card_width,
            "RENDIMENTO YTD",
            &ytd,
            "da inizio anno",
            ytd_color,
        );
    } else {
        shell.kpi(
            c.hdc(),
            156 + (card_width + gap) * 3,
            188,
            card_width,
            "GUADAGNO DALL'ACQUISTO",
            &unrealized_label,
            "guadagno non realizzato",
            unrealized_color,
        );
    }

    // -------------------------------------------------------- allocazione
    let card_gap = 12;
    let card_w = (right - 156 - card_gap) / 2;
    let left_card = Rect {
        left: 156,
        top: 262,
        right: 156 + card_w,
        bottom: 562,
    };
    let right_card = Rect {
        left: 156 + card_w + card_gap,
        top: 262,
        right,
        bottom: 562,
    };
    shell.soft_card(c.hdc(), left_card);
    shell.soft_card(c.hdc(), right_card);

    c.text(176, 276, "Allocazione per classe", Style::Bold, INK);
    c.text(
        176,
        296,
        "Come è distribuito il valore del portafoglio",
        Style::Small,
        MUTED,
    );
    let nonzero: Vec<(String, Money)> = report
        .allocation
        .iter()
        .filter(|row| !row.value.is_zero())
        .map(|row| (row.label.to_string(), row.value))
        .collect();
    let cx = 300;
    let cy = 376;
    let radius = 58;
    if report.total.is_zero() {
        c.ellipse(
            Rect {
                left: cx - radius,
                top: cy - radius,
                right: cx + radius,
                bottom: cy + radius,
            },
            SURFACE_MUTED,
        );
        c.text_center(cx - 60, cx + 60, cy - 5, "Nessun valore", Style::Small, MUTED);
    } else {
        pie_chart(c, cx, cy, radius, &nonzero, report.total);
        // Foro centrale: il totale non viene ripetuto intorno alla torta, ma
        // resta leggibile al centro come in un riepilogo.
        c.ellipse(
            Rect {
                left: cx - 36,
                top: cy - 36,
                right: cx + 36,
                bottom: cy + 36,
            },
            SURFACE,
        );
        c.text_center(cx - 40, cx + 40, cy - 13, "TOTALE", Style::Label, MUTED);
        c.text_center(cx - 50, cx + 50, cy + 1, "100%", Style::Body, ACCENT_DARK);
    }
    let legend_left = 396;
    let legend_right = left_card.right - 20;
    let mut legend_y = 330;
    for (index, row) in report
        .allocation
        .iter()
        .filter(|row| !row.value.is_zero())
        .take(4)
        .enumerate()
    {
        c.fill(
            Rect {
                left: legend_left,
                top: legend_y + 3,
                right: legend_left + 10,
                bottom: legend_y + 11,
            },
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        c.text(
            legend_left + 16,
            legend_y,
            &ellipsis(&row.label, c.hdc(), shell.fonts, Style::Body, 210),
            Style::Body,
            INK,
        );
        c.text_right(
            legend_right - 54,
            legend_y,
            &money(&shell.app, row.value),
            Style::Small,
            INK_SOFT,
        );
        c.text_right(
            legend_right,
            legend_y,
            &percent_label(row.percent),
            Style::Small,
            MUTED,
        );
        legend_y += 28;
    }
    c.hline(176, left_card.right - 20, 512, GRID);
    c.text(176, 522, "Valore di mercato complessivo", Style::Body, MUTED);
    c.text_right(
        left_card.right - 20,
        522,
        &money(&shell.app, report.total),
        Style::Bold,
        INK,
    );

    // ------------------------------------------------------------- tipi
    c.text(770, 276, "Tipi di investimento", Style::Bold, INK);
    c.text(
        770,
        296,
        "Ripartizione del valore per tipo di titolo",
        Style::Small,
        MUTED,
    );
    let type_total: Money = report.types.iter().map(|row| row.value).sum();
    let mut type_y = 330;
    let type_rows: Vec<_> = report
        .types
        .iter()
        .filter(|row| !row.value.is_zero())
        .take(3)
        .collect();
    if type_rows.is_empty() {
        c.text(770, 342, "Nessun titolo in portafoglio.", Style::Body, MUTED);
    } else if type_rows.len() == 1 {
        c.text(
            770,
            388,
            "Il portafoglio è concentrato in un solo tipo di titolo.",
            Style::Small,
            MUTED,
        );
    }
    for (index, row) in type_rows.iter().enumerate() {
        c.fill(
            Rect {
                left: 770,
                top: type_y + 4,
                right: 780,
                bottom: type_y + 12,
            },
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        c.text(
            786,
            type_y,
            &ellipsis(&row.label, c.hdc(), shell.fonts, Style::Body, 230),
            Style::Body,
            INK,
        );
        c.text_right(
            right - 120,
            type_y,
            &money(&shell.app, row.value),
            Style::Small,
            INK_SOFT,
        );
        c.text_right(
            right - 24,
            type_y,
            &percent_label(row.percent),
            Style::Small,
            MUTED,
        );
        // La barra e la percentuale raccontano la stessa cosa: la quota sul
        // totale dei titoli, che è anche il totale scritto in fondo alla card.
        let ratio = if type_total.is_zero() {
            0.0
        } else {
            row.value.units() / type_total.units()
        };
        shell.progress(
            c.hdc(),
            770,
            type_y + 19,
            right - 24 - 770,
            ratio,
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        type_y += 46;
    }
    c.hline(770, right - 24, 504, GRID);
    c.text(770, 514, "Totale titoli", Style::Body, MUTED);
    c.text_right(
        right - 24,
        514,
        &money(&shell.app, type_total),
        Style::Bold,
        INK,
    );
    c.text(
        770,
        534,
        "Per raggruppare gli investimenti per tipo, personalizza",
        Style::Small,
        MUTED,
    );
    c.text(
        770,
        548,
        "la visualizzazione del Portafoglio.",
        Style::Small,
        MUTED,
    );

    // -------------------------------------------------------- rendimento
    shell.soft_card(
        c.hdc(),
        Rect {
            left: 156,
            top: 574,
            right,
            bottom,
        },
    );
    c.text(176, 588, "Rendimento", Style::Bold, INK);
    let has_returns = report.ytd_return.is_some() || report.year_return.is_some();
    c.text(
        176,
        608,
        if has_returns {
            "Calcolato sui flussi di cassa del portafoglio (XIRR)"
        } else {
            "Dai costi di carico delle posizioni, senza flussi XIRR"
        },
        Style::Small,
        MUTED,
    );
    if has_returns {
        c.text(176, 632, "DA INIZIO ANNO", Style::Label, MUTED);
        c.text(176, 648, &ytd, Style::Heading, ytd_color);
        let year = return_label(report.year_return);
        let year_color = match report.year_return {
            Some(value) if value < 0.0 => NEGATIVE,
            Some(_) => POSITIVE,
            None => MUTED,
        };
        c.text(420, 632, "ULTIMI 12 MESI", Style::Label, MUTED);
        c.text(420, 648, &year, Style::Heading, year_color);
        c.text(
            700,
            632,
            "Il rendimento è calcolato sui flussi di cassa; se i movimenti",
            Style::Small,
            MUTED,
        );
        c.text(
            700,
            646,
            "non bastano compare n/d.",
            Style::Small,
            MUTED,
        );
    } else {
        c.text(176, 632, "GUADAGNO NON REALIZZATO", Style::Label, MUTED);
        c.text(
            176,
            648,
            &money(&shell.app, unrealized),
            Style::Heading,
            unrealized_color,
        );
        c.text(420, 632, "RENDIMENTO SULL'ACQUISTO", Style::Label, MUTED);
        c.text(
            420,
            648,
            &unrealized_label,
            Style::Heading,
            unrealized_color,
        );
        c.text(
            700,
            632,
            "La fixture demo non contiene acquisti o vendite:",
            Style::Small,
            MUTED,
        );
        c.text(
            700,
            646,
            "il rendimento XIRR non è calcolabile.",
            Style::Small,
            MUTED,
        );
    }
}

fn percent_label(value: f64) -> String {
    format!("{:.1}%", value).replace('.', ",")
}

fn return_label(value: Option<f64>) -> String {
    value
        .map(|v| format!("{:.2}%", v).replace('.', ","))
        .unwrap_or_else(|| "n/d".into())
}

fn pie_chart(c: &Canvas, cx: i32, cy: i32, radius: i32, rows: &[(String, Money)], total: Money) {
    let rect = Rect {
        left: cx - radius,
        top: cy - radius,
        right: cx + radius,
        bottom: cy + radius,
    };
    if total.is_zero() {
        c.ellipse(rect, 0x00D8_D8D8);
        return;
    }
    let mut start = -90.0;
    for (index, (_, value)) in rows.iter().enumerate() {
        if value.is_zero() {
            continue;
        }
        let sweep = value.units() / total.units() * 360.0;
        c.pie(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            start,
            start + sweep,
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        start += sweep;
    }
}

fn legend(c: &Canvas, x: i32, top: i32, rows: &[(String, Money)]) {
    let mut y = top;
    for (index, (label, value)) in rows.iter().enumerate() {
        if value.is_zero() {
            continue;
        }
        c.fill(
            Rect {
                left: x,
                top: y + 2,
                right: x + 11,
                bottom: y + 10,
            },
            PIE_COLORS[index % PIE_COLORS.len()],
        );
        c.text(x + 16, y, label, Style::Small, INK);
        y += 17;
    }
}

// ------------------------------------------------------------------- ricerca

fn search(shell: &mut Shell, c: &Canvas, client: Rect) {
    let right = (client.right - 20).max(900);
    shell.soft_card(
        c.hdc(),
        Rect {
            left: 156,
            top: 92,
            right,
            bottom: 210,
        },
    );
    c.text(
        172,
        104,
        "Ricerca titoli su Yahoo Finance",
        Style::Title,
        INK,
    );
    c.text(
        172,
        132,
        "Cerca un titolo per nome o simbolo:",
        Style::Body,
        INK,
    );
    let field = Rect {
        left: 172,
        top: 152,
        right: 610,
        bottom: 176,
    };
    c.fill(field, WHITE);
    c.hline(field.left, field.right, field.top, HDR_EDGE);
    c.hline(field.left, field.right, field.bottom, HDR_EDGE);
    c.vline(field.left, field.top, field.bottom, HDR_EDGE);
    c.vline(field.right, field.top, field.bottom, HDR_EDGE);
    if shell.security_query.is_empty() {
        c.text(178, 157, "es. ENI, Apple, CSSPX.MI", Style::Body, MUTED);
    } else {
        c.text(178, 157, &shell.security_query, Style::Body, INK);
    }
    if shell.security_focus {
        c.hline(field.left, field.right, field.bottom, HEAD_BLUE);
    }
    shell.hits.add(
        field.left,
        field.top,
        field.right,
        field.bottom,
        Act::SecuritySearchFocus,
    );
    shell.primary_button(
        c.hdc(),
        Rect {
            left: 622,
            top: 150,
            right: 704,
            bottom: 178,
        },
        "Cerca",
        Act::SecuritySearch,
    );
    shell.secondary_button(
        c.hdc(),
        Rect {
            left: 716,
            top: 150,
            right: 846,
            bottom: 178,
        },
        "Cerca sul Web",
        Act::SecuritySearchWeb,
    );
    if shell.security_pending {
        c.text(172, 190, "Ricerca in corso…", Style::Body, MUTED);
    } else if !shell.security_status.is_empty() {
        c.text(
            172,
            190,
            &shell.security_status,
            Style::Body,
            if shell.security_results.is_empty() {
                MUTED
            } else {
                INK
            },
        );
    }

    if !shell.security_results.is_empty() {
        shell.soft_card(
            c.hdc(),
            Rect {
                left: 156,
                top: 206,
                right,
                bottom: 690,
            },
        );
        c.fill(
            Rect {
                left: 172,
                top: 212,
                right,
                bottom: 234,
            },
            SURFACE_MUTED,
        );
        c.hline(172, right, 233, HDR_EDGE);
        c.text(178, 216, "Simbolo", Style::Bold, INK);
        c.text(330, 216, "Nome", Style::Bold, INK);
        c.text(720, 216, "Mercato", Style::Bold, INK);
        c.text(900, 216, "Tipo", Style::Bold, INK);
        let mut y = 238;
        for (index, hit) in shell.security_results.iter().take(18).enumerate() {
            if y + 20 > client.bottom - 34 {
                break;
            }
            if index % 2 == 1 {
                c.fill(
                    Rect {
                        left: 172,
                        top: y,
                        right,
                        bottom: y + 20,
                    },
                    0x00F7_F3E8,
                );
            }
            c.text(178, y + 3, &hit.symbol, Style::Body, INK);
            c.text(
                330,
                y + 3,
                &c.shorten(&hit.name, Style::Body, 380, "..."),
                Style::Body,
                INK,
            );
            c.text(720, y + 3, &hit.exchange, Style::Body, MUTED);
            c.text(900, y + 3, &hit.quote_type, Style::Body, MUTED);
            shell
                .hits
                .add(172, y, right, y + 20, Act::SecurityResult(index));
            c.hline(172, right, y + 20, 0x00EC_EEF0);
            y += 21;
        }
        c.text(
            172,
            client.bottom - 28,
            "Clic su un risultato per aprire la pagina Yahoo Finance del titolo.",
            Style::Small,
            MUTED,
        );
    } else if !shell.security_pending && shell.security_status.is_empty() {
        shell.soft_card(
            c.hdc(),
            Rect {
                left: 156,
                top: 222,
                right,
                bottom: 370,
            },
        );
        c.text(178, 246, "Nessun risultato da mostrare", Style::Heading, INK);
        c.text(
            178,
            272,
            "Scrivi un nome o un simbolo e premi Cerca: i risultati arrivano da Yahoo Finance,",
            Style::Body,
            MUTED,
        );
        c.text(
            178,
            290,
            "senza bloccare la finestra né modificare l'archivio.",
            Style::Body,
            MUTED,
        );
        shell.secondary_button(
            c.hdc(),
            Rect {
                left: 178,
                top: 318,
                right: 318,
                bottom: 346,
            },
            "Cerca sul Web",
            Act::SecuritySearchWeb,
        );
    }
}

fn portfolio_modern(shell: &mut Shell, c: &Canvas, client: Rect) {
    let hdc = c.hdc();
    let f = shell.fonts;
    let right = client.right - 10;
    let lines = portfolio_lines(shell);
    let market = portfolio_total(shell);
    let (change, _previous) = portfolio_variation(shell);
    let gain_color = if change.0 < 0 { NEGATIVE } else { POSITIVE };

    // ---------------------------------------------------------- testata
    shell.soft_card(
        hdc,
        Rect {
            left: 156,
            top: 92,
            right,
            bottom: 196,
        },
    );
    c.text(178, 108, "PORTAFOGLIO", Style::Label, ACCENT_DARK);
    c.text(178, 124, "Le tue posizioni", Style::Heading, INK);
    c.text(
        178,
        150,
        "Valore di mercato, liquidità e guadagno per conto",
        Style::Body,
        MUTED,
    );
    shell.secondary_button(
        hdc,
        Rect {
            left: 918,
            top: 106,
            right: 1084,
            bottom: 134,
        },
        "Colonne",
        Act::PortfolioView,
    );
    shell.secondary_button(
        hdc,
        Rect {
            left: 1094,
            top: 106,
            right: 1318,
            bottom: 134,
        },
        "Verifica portafoglio",
        Act::PortfolioAnalysis,
    );
    shell.primary_button(
        hdc,
        Rect {
            left: 1094,
            top: 144,
            right: 1318,
            bottom: 172,
        },
        "Nuovo titolo",
        Act::SecurityWizard,
    );

    // ------------------------------------------------------------ sintesi
    shell.soft_card(
        hdc,
        Rect {
            left: 156,
            top: 206,
            right,
            bottom: 262,
        },
    );
    let kpis = [
        ("VALORE DI MERCATO", market, INK),
        ("VARIAZIONE DI OGGI", change, gain_color),
        ("POSIZIONI", Money(shell.holdings.len() as i64), INK),
    ];
    for (index, (label, value, color)) in kpis.iter().enumerate() {
        let x = 178 + index as i32 * 386;
        c.text(x, 222, label, Style::Label, MUTED);
        let shown = if index == 2 {
            value.0.to_string()
        } else {
            money(&shell.app, *value)
        };
        c.text(x, 238, &shown, Style::Heading, *color);
    }

    // -------------------------------------------------------------- elenco
    shell.soft_card(
        hdc,
        Rect {
            left: 156,
            top: 274,
            right,
            bottom: 690,
        },
    );
    c.text(178, 290, "Posizioni", Style::Heading, INK);
    c.text_right(
        1318,
        294,
        &format!("Totale {}", money(&shell.app, market)),
        Style::Small,
        MUTED,
    );
    let header_y = 322;
    fill(
        hdc,
        Rect {
            left: 166,
            top: header_y - 6,
            right: right - 12,
            bottom: header_y + 14,
        },
        SURFACE_MUTED,
    );
    for (label, x, align_right) in [
        ("Conto / titolo", 178, false),
        ("Valuta", 700, false),
        ("Quote", 840, true),
        ("Valore", 1080, true),
        ("Guadagno", right - 22, true),
    ] {
        if align_right {
            text_right(hdc, f, x, header_y, label, Style::Small, MUTED);
        } else {
            text(hdc, f, x, header_y, label, Style::Small, MUTED);
        }
    }

    let row_h = 22;
    let mut y = 348;
    let bottom = 650;
    if lines.is_empty() {
        text_center(
            hdc,
            f,
            166,
            right - 12,
            y + 70,
            "Nessuna posizione nel portafoglio",
            Style::Heading,
            MUTED,
        );
        text_center(
            hdc,
            f,
            166,
            right - 12,
            y + 96,
            "Aggiungi un titolo per iniziare a monitorare il portafoglio.",
            Style::Body,
            MUTED,
        );
        shell.primary_button(
            hdc,
            Rect {
                left: 590,
                top: y + 116,
                right: 770,
                bottom: y + 144,
            },
            "Nuovo titolo",
            Act::SecurityNew,
        );
    }
    for line in &lines {
        if y + row_h > bottom {
            break;
        }
        let is_account = line.kind == Kind::Account;
        let is_total = matches!(line.kind, Kind::Subtotal | Kind::Total);
        if is_account || is_total {
            fill(
                hdc,
                Rect {
                    left: 166,
                    top: y,
                    right: right - 12,
                    bottom: y + row_h,
                },
                if is_total { ACCENT_SOFT } else { SURFACE_MUTED },
            );
        } else if shell.invest_selected == Some(line.account_id) {
            fill(
                hdc,
                Rect {
                    left: 166,
                    top: y,
                    right: right - 12,
                    bottom: y + row_h,
                },
                SELECTED_ROW,
            );
        }
        let ink = y + 6;
        let style = if is_account || is_total {
            Style::Bold
        } else {
            Style::Body
        };
        if is_account {
            c.text(178, ink, &line.name, Style::Bold, INK);
            c.text(700, ink + 1, "Conto", Style::Small, MUTED);
            c.text_right(
                right - 22,
                ink + 1,
                &format!("Apri"),
                Style::Small,
                ACCENT,
            );
            shell.hits.add_labeled(
                166,
                y,
                right - 12,
                y + row_h,
                Act::InvestGroup(line.account_id),
                "Conto del portafoglio",
            );
        } else {
            let name = if line.symbol.is_empty() {
                line.name.clone()
            } else {
                format!("{} · {}", line.symbol, line.name)
            };
            c.text(
                178,
                ink,
                &c.shorten(&name, style, 480, "…"),
                style,
                if is_total { INK } else { INK_SOFT },
            );
            c.text(700, ink + 1, &line.currency, Style::Small, MUTED);
            if !line.shares.is_empty() {
                text_right(hdc, f, 840, ink + 1, &line.shares, Style::Small, MUTED);
            }
            if !line.value.is_empty() {
                text_right(hdc, f, 1080, ink, &line.value, style, INK);
            }
            if line.gain.is_empty() {
                text_right(hdc, f, right - 22, ink, "—", style, MUTED);
            } else {
                text_right(
                    hdc,
                    f,
                    right - 22,
                    ink,
                    &line.gain,
                    style,
                    if line.gain.starts_with('-') {
                        NEGATIVE
                    } else {
                        POSITIVE
                    },
                );
            }
            let action = match line.kind {
                Kind::Holding if line.holding_id.is_some() => {
                    Some(Act::HoldingEdit(line.holding_id.unwrap_or(0)))
                }
                Kind::Cash => Some(Act::OpenAccount(line.account_id)),
                _ => None,
            };
            if let Some(act) = action {
                shell.hits.add_labeled(
                    166,
                    y,
                    right - 12,
                    y + row_h,
                    act,
                    "Posizione del portafoglio",
                );
            }
        }
        if !is_account {
            hline(hdc, 166, right - 12, y + row_h, BORDER);
        }
        y += row_h;
    }
    hline(hdc, 166, right - 12, 662, BORDER);
    c.text(178, 672, "Liquidità inclusa nei conti del portafoglio", Style::Small, MUTED);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_verifica_e_il_portafoglio_sono_due_pagine_distinte() {
        assert_eq!(Tab::Portfolio.title(), "Portafoglio");
        assert_eq!(Tab::Analysis.title(), "Verifica portafoglio");
        // La verifica è una vista del Portafoglio: la linguetta accesa resta
        // la prima, come nella cattura dell'originale.
        assert_eq!(Tab::Analysis.slot(), Some(0));
        assert_eq!(Tab::Portfolio.slot(), Some(0));
        assert_eq!(Tab::Search.title(), "Ricerca titoli");
        assert_eq!(Tab::Search.slot(), Some(2));
        assert_eq!(Tab::from_slot(2), Tab::Search);
        assert_eq!(Tab::from_slot(1), Tab::Accounts);
    }

    #[test]
    fn prezzo_e_variazione_hanno_tre_decimali_come_l_originale() {
        assert_eq!(
            super::super::price_number(Price::from_float(744.87)),
            "744,870"
        );
        assert_eq!(
            super::super::price_number(Price::from_float(13.878)),
            "13,878"
        );
        assert_eq!(
            change_text(Price::from_float(13.75), Price::from_float(13.878)),
            "-0,128"
        );
        // Senza un prezzo precedente la variazione è zero, non il prezzo.
        assert_eq!(change_text(Price::from_float(13.75), Price::ZERO), "0,000");
    }

    /// Le colonne numeriche e le intestazioni stanno dove le misura la
    /// cattura `screenshots/orig/investimenti_portafoglio.png`: il bordo
    /// destro di ogni cella e la fine di ogni etichetta. Spostare una
    /// costante senza rimisurare la pagina rompe qui.
    #[test]
    fn le_colonne_del_portafoglio_stanno_dove_le_misura_la_cattura() {
        assert_eq!(COLS, [180, 222, 294, 476, 510, 585, 660, 735, 810, 885]);
        assert_eq!(
            [
                PRICE_RIGHT,
                CHANGE_RIGHT,
                SHARES_RIGHT,
                VALUE_RIGHT,
                GAIN_RIGHT
            ],
            [583, 648, 733, 808, 883]
        );
        // «Novità» comincia a 147: a 146 un pixel d'inchiostro cadeva a 145,
        // dove la cattura ha ancora il crema della fascia.
        assert_eq!(HEADS[0].x, 147);
        let intestazioni: Vec<i32> = HEADS.iter().skip(5).map(|h| h.x).collect();
        assert_eq!(intestazioni, vec![582, 657, 737, 807, 882]);
    }

    /// La fascia del gruppo finisce a 886. Le sotto-linguette non hanno più
    /// slot fissi: la loro larghezza segue il testo a 13 px.
    #[test]
    fn la_fascia_del_gruppo_ha_la_quota_della_cattura() {
        assert_eq!(BAND_RIGHT, 886);
    }

    #[test]
    fn le_celle_non_ripetono_la_valuta() {
        assert_eq!(strip_currency("150,00 €", "EUR"), "150,00");
        assert_eq!(strip_currency("150,00 Lit", "ITL"), "150,00");
        assert_eq!(strip_currency("USD 150,00", "USD"), "150,00");
    }

    #[test]
    fn la_banda_del_portafoglio_usa_la_valuta_dell_archivio() {
        assert_eq!(currency_symbol("EUR"), "€");
        assert_eq!(currency_symbol("ITL"), "Lit");
        assert_eq!(currency_symbol("USD"), "USD");
    }

    #[test]
    fn la_variazione_in_percento_non_mente_sullo_zero() {
        assert_eq!(percent_text(Money::ZERO, Money::from_units(1000)), "0%");
        assert_eq!(
            percent_text(Money::from_units(150), Money::from_units(17_386)),
            "+1%"
        );
        assert_eq!(
            percent_text(Money::from_units(-150), Money::from_units(17_386)),
            "-1%"
        );
        // Senza un totale precedente non si inventa una percentuale.
        assert_eq!(percent_text(Money::from_units(150), Money::ZERO), "0%");
    }

    fn portfolio_row(name: &str, value: i64, gain: i64) -> PortfolioRow {
        (
            name.into(),
            Price::ZERO,
            Price::ZERO,
            1.0,
            Money::from_cents(value),
            Money::from_cents(gain),
            None,
            String::new(),
        )
    }

    #[test]
    fn l_ordinamento_del_portafoglio_usa_colonna_e_verso() {
        let mut rows = vec![
            portfolio_row("Alfa", 300, 30),
            portfolio_row("Beta", 100, 50),
            portfolio_row("Gamma", 200, 10),
        ];
        let names =
            |rows: &[PortfolioRow]| rows.iter().map(|row| row.0.clone()).collect::<Vec<_>>();

        sort_portfolio_rows(&mut rows, 0, false);
        assert_eq!(names(&rows), ["Alfa", "Beta", "Gamma"]);
        sort_portfolio_rows(&mut rows, 0, true);
        assert_eq!(names(&rows), ["Gamma", "Beta", "Alfa"]);
        sort_portfolio_rows(&mut rows, 1, false);
        assert_eq!(names(&rows), ["Beta", "Gamma", "Alfa"]);
        sort_portfolio_rows(&mut rows, 1, true);
        assert_eq!(names(&rows), ["Alfa", "Gamma", "Beta"]);
        sort_portfolio_rows(&mut rows, 2, false);
        assert_eq!(names(&rows), ["Gamma", "Alfa", "Beta"]);
        sort_portfolio_rows(&mut rows, 2, true);
        assert_eq!(names(&rows), ["Beta", "Alfa", "Gamma"]);
    }

    #[test]
    fn il_portafoglio_mostra_l_ordinamento_scelto() {
        use crate::ui::app::headless_app;

        let shell = Shell::new(headless_app());
        let account = shell
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Investment)
            .map(|account| account.id)
            .expect("un conto investimenti nella fixture");
        let count = shell
            .holdings
            .iter()
            .filter(|holding| holding.holding.account_id == account)
            .count();
        assert!(count >= 2, "servono due posizioni, trovate {count}");

        let names = |shell: &Shell| {
            portfolio_lines(shell)
                .into_iter()
                .filter(|line| line.kind == Kind::Holding && line.account_id == account)
                .map(|line| line.name)
                .collect::<Vec<_>>()
        };

        shell
            .app
            .db
            .set_setting(PORTFOLIO_SORT_SETTING, "0")
            .unwrap();
        shell
            .app
            .db
            .set_setting(PORTFOLIO_DIRECTION_SETTING, "1")
            .unwrap();
        let mut expected = names(&shell);
        expected.sort();
        expected.reverse();
        assert_eq!(names(&shell), expected);

        shell
            .app
            .db
            .set_setting(PORTFOLIO_DIRECTION_SETTING, "0")
            .unwrap();
        let mut expected = names(&shell);
        expected.sort();
        assert_eq!(names(&shell), expected);
    }
}
