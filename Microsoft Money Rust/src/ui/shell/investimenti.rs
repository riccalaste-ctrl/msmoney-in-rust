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
const TAB_BG: u32 = 0x0070_7070; // (112,112,112)
const TAB_FACE: u32 = 0x00CF_CFCF; // (207,207,207), linguetta attiva
/// Etichetta non scelta: bianco pieno con la frangia ClearType
/// dell'originale, non il grigio 207 che il guscio usava prima.
const TAB_TEXT: u32 = 0x00FF_FFFF;

/// Etichetta, inizio e larghezza dello slot, e punto d'appoggio del testo:
/// tutti letti sulla cattura. Le tre etichette non sono centrate negli slot
/// (l'inchiostro di Tahoma 11 grassetto comincia a 152, 228 e 276), quindi la
/// x è esplicita: con una x di un pixel più alta la frangia cade a 153 e la
/// linguetta resta fuori posto.
const TABS: [(&str, i32, i32, i32); 3] = [
    ("Portafoglio", 144, 69, 152),
    ("Conti", 213, 54, 228),
    ("Ricerca", 267, 72, 276),
];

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
            Tab::Accounts => "Selezionare un conto investimenti da utilizzare",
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
        Tab::Portfolio => portfolio(shell, c, client),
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
    for (index, (label, x, width, text_x)) in TABS.iter().enumerate() {
        if active == Some(index) {
            c.fill(
                Rect { left: *x, top: TAB_TOP, right: x + width, bottom: TAB_TOP + TAB_H },
                TAB_FACE,
            );
        }
        // Le etichette sono in grassetto, come sulla cattura: in Tahoma 11
        // normale la scritta è più stretta e più chiara dell'originale.
        let color = if active == Some(index) { INK } else { TAB_TEXT };
        c.text(*text_x, TAB_TOP + 5, label, Style::Bold, color);
        shell.hits.add(*x, TAB_TOP, x + width, TAB_TOP + TAB_H, Act::InvestTab(index));
    }
}

// ------------------------------------------------------- pagina d'ingresso

/// Inchiostro dell'area Investimenti: titolo e intestazioni di colonna sono
/// ocra (155,115,46), non il blu delle aree della Panoramica.
const OCRA: u32 = 0x002E_739B;
/// Blu scuro del titolo «Consigli di Money» (0,41,99).
const CONSIGLI_BLUE: u32 = 0x0063_2900;

const COL_CONTO: i32 = 158;
const COL_PORTAFOGLIO: i32 = 396;
const COL_SITUAZIONE: i32 = 634;
const COL_CONSIGLI: i32 = 872;
const RULE_CONTO: i32 = 375;
const RULE_PORTAFOGLIO: i32 = 613;
const RULE_SITUAZIONE: i32 = 851;
const RULE_CONSIGLI: i32 = 1089;

fn area(shell: &mut Shell, c: &Canvas, client: Rect) {
    // I titoli di colonna sono quelli della cattura, alla stessa quota.
    shell.section_colored(c.hdc(), COL_CONTO, 102, "Attività conto", RULE_CONTO, OCRA);
    shell.link(c.hdc(), COL_CONTO, 126, "Nuovo conto investimenti", Act::AccountNew);
    shell.link(c.hdc(), COL_CONTO, 148, "Visualizza i conti investimenti", Act::InvestTab(1));
    shell.link(c.hdc(), COL_CONTO, 170, "Immetti operazioni", Act::Go(Page::Transactions));
    // La freccia del sottomenu, un triangolo nero 4x7 a (376,171): i pixel
    // sono quelli della cattura. L'asset della barra laterale è chiaro e qui
    // non si vedrebbe.
    for (row, width) in [1, 2, 3, 4, 3, 2, 1].iter().enumerate() {
        fill(
            c.hdc(),
            Rect { left: 376, top: 171 + row as i32, right: 376 + width, bottom: 172 + row as i32 },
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
    shell.link(c.hdc(), COL_PORTAFOGLIO, 126, "Visualizza intero portafoglio", Act::InvestTab(0));
    shell.link(c.hdc(), COL_PORTAFOGLIO, 148, "Analizza portafoglio", Act::PortfolioAnalysis);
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
    c.text(645, 130, "Rendimento per investimento", Style::Bold, INK);
    c.text(645, 145, "Tutti i conti investimenti", Style::Body, INK);
    let today = chrono::Local::now().date_naive();
    let from = today.with_year(today.year() - 1).unwrap_or(today);
    c.text(
        645,
        160,
        &format!("Da: {} a: {}", date_it(from), date_it(today)),
        Style::Body,
        INK,
    );
    shell.section_colored(c.hdc(), COL_CONSIGLI, 102, "Consigli di Money", RULE_CONSIGLI, OCRA);
    advice(c);
    // «Personalizza...» apre le opzioni dei consigli: il testo è un
    // collegamento anche quando l'archivio non ha consigli da mostrare.
    shell
        .hits
        .add(COL_CONSIGLI - 2, 151, COL_CONSIGLI + 90, 167, Act::Advice);

    // La pagina d'ingresso non ha banda in fondo: resta il crema.
    c.fill(
        Rect { left: SIDEBAR_WIDTH, top: client.bottom - 20, right: client.right, bottom: client.bottom },
        CREAM,
    );
}

/// Colonna «Consigli di Money»: intestazione, logo, «Personalizza…» e il
/// paragrafo generico. La cattura certificata non mostra consigli: il guscio
/// non ne inventa, come non li inventa l'archivio di riferimento.
fn advice(c: &Canvas) {
    // Il ricciolo del logo è il disegno della cattura, 16x18 a (872,126).
    let hdc = c.hdc();
    blit_masked(hdc, 872, 126, CONSIGLI_ICON_SIZE, CONSIGLI_ICON);
    c.text(889, 122, "Consigli di Money", Style::Title, CONSIGLI_BLUE);
    c.text(COL_CONSIGLI, 154, "Personalizza...", Style::Body, INK);

    c.text(
        COL_CONSIGLI,
        180,
        "Grazie a Money è possibile ricevere consigli",
        Style::Body,
        INK,
    );
    c.text(
        COL_CONSIGLI,
        193,
        "personalizzati sulla gestione finanziaria.",
        Style::Body,
        INK,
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
const TOTAL_INK: u32 = 0x0050_5050;
/// «In linea» in fondo alla barra: più smorto delle altre voci (243,239,227),
/// perché i Servizi in linea sono spenti.
const ONLINE_DIM: u32 = 0x00E3_EFF3;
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
    Head { label: "Novità", x: 147, edge: 180, align: Align::Left },
    Head { label: "CdM", x: 192, edge: 222, align: Align::Left },
    Head { label: "Abbreviazione", x: 226, edge: 294, align: Align::Left },
    Head { label: "Nome", x: 298, edge: 476, align: Align::Left },
    Head { label: "Valuta", x: 480, edge: 542, align: Align::Left },
    Head { label: "Val. merc.", x: 695, edge: 543, align: Align::Right },
];

const HEADS: [Head; 10] = [
    Head { label: "Novità", x: 147, edge: 180, align: Align::Left },
    Head { label: "CdM", x: 192, edge: 222, align: Align::Left },
    Head { label: "Abbreviazione", x: 226, edge: 294, align: Align::Left },
    Head { label: "Nome", x: 298, edge: 476, align: Align::Left },
    Head { label: "Valuta", x: 480, edge: 542, align: Align::Left },
    Head { label: "Ultimo prezzo", x: 582, edge: 513, align: Align::Right },
    Head { label: "Variazione", x: 657, edge: 588, align: Align::Right },
    Head { label: "Quantità totale", x: 737, edge: 663, align: Align::Right },
    Head { label: "Val. merc.", x: 807, edge: 738, align: Align::Right },
    Head { label: "Guadagno", x: 882, edge: 813, align: Align::Right },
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
        let short = line.kind == Kind::Account
            && shell.invest_selected == Some(line.account_id);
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
        Rect { left: SIDEBAR_WIDTH, top: FOOTER_TOP, right: client.right, bottom: client.bottom },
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
        head: Rect { left: SIDEBAR_WIDTH, top: HEAD_TOP, right, bottom: HEAD_TOP + 15 },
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
    c.fill(Rect { left: SIDEBAR_WIDTH, top: HEAD_TOP + 16, right, bottom: HEAD_TOP + 17 }, WHITE);
    c.fill(Rect { left: SIDEBAR_WIDTH, top: HEAD_TOP + 17, right, bottom: GRID_TOP }, CREAM);
    c.hline(SIDEBAR_WIDTH, BAND_RIGHT + 1, GRID_TOP, 0x0091_9191);
}

fn draw_line(shell: &mut Shell, c: &Canvas, line: &Line, top: i32, right: i32, compact: bool) {
    let selected = matches!(line.kind, Kind::Account) && shell.invest_selected == Some(line.account_id);
    if line.kind == Kind::Account {
        // Riga del conto: la cattura la disegna come un riquadro grigio
        // (145,145,145) da 144 a 886 con dentro la fascia dorata 145..885,
        // alta 15 px; sotto il filetto scuro e il chiaro della griglia un
        // pixel più giù.
        if selected {
            c.fill(
                Rect { left: SIDEBAR_WIDTH, top, right: BAND_RIGHT + 1, bottom: top + 16 },
                0x0091_9191,
            );
            c.fill(
                Rect { left: SIDEBAR_WIDTH + 1, top, right: BAND_RIGHT, bottom: top + 15 },
                SELECTED_ROW,
            );
        }

        // Casella di espansione e nome del conto, in grassetto; il nome cade
        // due pixel più in alto e uno più a sinistra di prima, come la
        // cattura, e subito dopo porta il segno del gruppo.
        // La casella del gruppo sta a 148,109 nella cattura: un pixel a
        // sinistra e due più in alto di prima, alla stessa quota dell'inchiostro
        // del nome.
        c.expand_box(148, top + 3, shell.invest_collapsed.contains(&line.account_id));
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
            let right_edge = if compact { VALUE_RIGHT_COMPACT } else { VALUE_RIGHT };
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
        let market: Money = holdings.iter().map(|h| h.market_value).fold(Money::ZERO, |a, b| a + b);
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
                if holdings.iter().any(|h| h.holding.security_id == movement.security_id) {
                    continue;
                }
                let Some(security) = shell.securities.iter().find(|s| s.id == movement.security_id) else {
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
                    price: if priced { super::price_number(*price) } else { String::new() },
                    // La variazione è quella del titolo, a tre decimali: è la
                    // colonna che l'originale mostra accanto al prezzo.
                    change: change_text(*price, *prev),
                    shares: if *shares == 0.0 { String::new() } else { shares_text(*shares) },
                    value: if *shares == 0.0 { String::new() } else { plain(&shell.app, *value) },
                    gain: if gain.is_zero() { String::new() } else { plain(&shell.app, *gain) },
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
                        let sum = holdings.iter().map(|h| h.gain).fold(Money::ZERO, |a, b| a + b);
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
        let Some(sec) = shell.securities.iter().find(|s| s.id == h.holding.security_id) else {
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
    let accounts: Vec<Account> = shell
        .app
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Investment)
        .cloned()
        .collect();
    // Intestazione con la casella di espansione, come l'albero dell'originale.
    // Il filetto alla base della riga è quello della cattura: 172..606 a 110.
    c.expand_box(158, 94, false);
    c.text(173, 93, "Conti investimenti", Style::Bold, INK);
    c.hline(172, 607, 110, 0x00B3_BFC3);
    // La prima riga dell'albero ha l'inchiostro a 117 (la quota è il bordo del
    // testo, un pixel sopra).
    let mut y = 116;
    // Stessa regola dell'elenco dei conti e del rendiconto Patrimonio: il conto
    // investimenti non mostra importo e non entra nei totali, quindi qui il
    // subtotale e il «Saldo conti totale» sono 0,00 come nella pagina Conti.
    let subtotal = shell.app.db.listed_total(&accounts).unwrap_or(Money::ZERO);
    for account in &accounts {
        c.text(172, y, &account.name, Style::Body, INK);
        if let Some(balance) = shell.app.db.listed_balance(account).unwrap_or(None) {
            c.amount(600, y, &money(&shell.app, balance), false, Style::Body);
        }
        let id = account.id;
        shell.hits.add(172, y - 3, 600, y + 11, Act::Account(id));
        y += 21;
    }
    // Due filetti sopra il subtotale e sopra il totale: il primo chiaro
    // (243,239,227) a 131, il secondo scuro (42,42,42) a 172.
    c.hline(172, 607, y - 6, 0x00E3_EFF3);
    c.text_right(600, y, &format!("Subtotale: {}", money(&shell.app, subtotal)), Style::Bold, INK);
    c.hline(172, 607, y + 35, 0x002A_2A2A);
    c.text_right(600, y + 43, &format!("Saldo conti totale: {}", money(&shell.app, subtotal)), Style::Bold, INK);
    // Sotto il totale la cattura non ha altro: il blocco «Istituti finanziari»
    // che il guscio disegnava qui non esiste nella pagina dell'originale.
}

// ------------------------------------------------------------ barra laterale

const BAND_EDGE: u32 = 0x0047_99C3; // (195,153,71)

/// Barra laterale dell'area: fondo grigio, fascia dorata a y 66..86 e, sulla
/// pagina d'ingresso, l'illustrazione al posto dei comandi.
pub(super) fn paint_sidebar(shell: &mut Shell, hdc: Hdc, client: Rect) {
    let c = Canvas::new(hdc, shell.fonts);
    Sidebar::strip(&c, TOOLBAR_HEIGHT, TAB_TOP, TOOLBAR_BG);
    // La fascia è un rettangolo pieno (195,153,71) con l'etichetta che comincia
    // a 10: nessun filetto, nessuna sfumatura. Qui l'etichetta è bianca piena
    // (255,255,255), come sulla cattura; la costante condivisa della barra è un
    // bianco caldo (247,247,239) che su questa fascia si vedeva.
    c.fill(
        Rect { left: 0, top: TAB_TOP, right: SIDEBAR_WIDTH, bottom: TAB_TOP + TAB_H },
        BAND_EDGE,
    );
    // Sulla pagina d'ingresso (HTML) l'originale scrive l'etichetta in nero;
    // su Portafoglio e Conti, che sono native, in bianco pieno.
    let ink = match shell.invest_tab {
        Tab::Area => INK,
        Tab::Portfolio | Tab::Analysis | Tab::Accounts | Tab::Search => WHITE,
    };
    c.text(10, TAB_TOP + 5, "Investimenti", Style::Bold, ink);
    Sidebar::strip(&c, TAB_TOP + TAB_H, client.bottom, SIDEBAR_BG);
    match shell.invest_tab {
        Tab::Area => {
            c.blit(0, TAB_TOP + TAB_H, SIDEBAR_INVEST_SIZE, SIDEBAR_INVEST);
            // Sotto il disegno l'originale è nero (25,25,25) fino al bordo: il
            // grigio 55 della striscia restava visibile per 47 righe.
            c.fill(
                Rect {
                    left: 0,
                    top: TAB_TOP + TAB_H + SIDEBAR_INVEST_SIZE.1,
                    right: SIDEBAR_WIDTH,
                    bottom: client.bottom,
                },
                HOME_SIDEBAR_BG,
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
        Rect { left: SIDEBAR_WIDTH, top: TOOLBAR_HEIGHT, right: SIDEBAR_WIDTH + 1, bottom: 28 },
        TOOLBAR_BG,
    );
    fill(
        hdc,
        Rect { left: SIDEBAR_WIDTH, top: 28, right: SIDEBAR_WIDTH + 1, bottom: client.bottom },
        CREAM,
    );
}

fn portfolio_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::link(c, hits, 8, 139, "Aggiungi investimento", Act::TradeNew, false);
    Sidebar::link(c, hits, 8, 158, "Utilizza investimenti", Act::InvestTab(1), true);
    Sidebar::link(c, hits, 8, 177, "Registra attività", Act::Go(Page::Transactions), true);
    // La voce «Visualizza» apre il raggruppamento originale 25606. Le colonne
    // restano sul clic dell'intestazione, che apre il modulo 25503.
    Sidebar::link(c, hits, 8, 196, "Visualizza", Act::PortfolioGrouping, true);
    Sidebar::section(c, 227, "Altre operazioni", false);
    Sidebar::rule(c, 241);
    Sidebar::link(c, hits, 8, 249, "Immetti operazioni", Act::Go(Page::Transactions), true);
    Sidebar::link(c, hits, 8, 268, "Analizza portafoglio", Act::PortfolioAnalysis, true);
    Sidebar::link(c, hits, 8, 287, "Cambia quote...", Act::PortfolioShares, true);
    Sidebar::link(c, hits, 8, 306, "Elimina investimento...", Act::PortfolioDelete, true);
    Sidebar::link(
        c,
        hits,
        8,
        325,
        "Conti del portafoglio...",
        Act::PortfolioAccounts,
        true,
    );
    // In fondo l'originale scrive «In linea», più smorto delle altre voci:
    // i Servizi in linea sono chiusi e il clic lo dice.
    // La scritta sta dentro un rettangolo di fondo più scuro (54,54,54):
    // l'originale la disegna con il fondo opaco, non trasparente.
    c.fill(Rect { left: 8, top: 618, right: 44, bottom: 631 }, 0x0036_3636);
    c.text(8, 620, "In linea", Style::Body, ONLINE_DIM);
    hits.add(
        4,
        616,
        132,
        632,
        Act::OnlineMissing("MoneyCentral"),
    );
    // La cattura non ha «Nuova posizione» in questa barra: la voce non si
    // disegna (aggiungere una posizione resta su «Aggiungi investimento»).
}

fn analysis_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::link(c, hits, 8, 139, "Visualizza portafoglio", Act::InvestTab(0), true);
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
    Sidebar::link(c, hits, 8, 120, "Cerca sul Web", Act::SecuritySearchWeb, true);
    Sidebar::link(c, hits, 8, 139, "Visualizza portafoglio", Act::InvestTab(0), true);
    Sidebar::link(c, hits, 8, 158, "Verifica portafoglio", Act::PortfolioAnalysis, true);
    Sidebar::link(c, hits, 8, 177, "Aggiorna prezzi", Act::PriceEdit(0), true);
    Sidebar::section(c, 209, "Altre operazioni", false);
    Sidebar::rule(c, 223);
    Sidebar::link(c, hits, 8, 231, "Aggiungi investimento", Act::TradeNew, true);
}

fn account_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Imposta conti", Act::AccountNew, false);
    Sidebar::link(c, hits, 8, 139, "Ricevi estratti conto in", Act::OnlineMissing("MoneyCentral"), false);
    Sidebar::link(c, hits, 8, 152, "linea", Act::OnlineMissing("MoneyCentral"), false);
    Sidebar::link(c, hits, 8, 171, "Effettua pagamenti", Act::Go(Page::Scheduled), false);
    Sidebar::link(c, hits, 8, 190, "Trova operazione", Act::Find, false);
    // «Attività speciali» sono i titoli che non nascono da un acquisto:
    // l'archivio li crea qui, come faceva il pulsante della vecchia pagina.
    Sidebar::link(c, hits, 8, 209, "Registra attività speciale", Act::SecurityNew, true);
    Sidebar::section(c, 240, "Modifica", false);
    Sidebar::section(c, 253, "visualizzazione:", false);
    Sidebar::rule(c, 267);
    Sidebar::link(c, hits, 8, 275, "Ordina elenco conti per", Act::TemplateOpen(25605), true);
    Sidebar::link(c, hits, 8, 294, "Visualizza tutti gli altri", Act::Go(Page::Accounts), false);
    Sidebar::link(c, hits, 8, 307, "conti", Act::Go(Page::Accounts), false);
}

// ------------------------------------------------------- verifica portafoglio

/// Tinta delle fasce della verifica: è l'ocra (195,153,71) delle catture.
const ANALYSIS_BAND: u32 = 0x0047_99C3;
/// Pastelli delle torte, nello stesso ordine delle righe. Sono COLORREF
/// (0x00BBGGRR): il rosso è il canale basso, il blu quello alto.
const PIE_COLORS: [u32; 5] = [
    0x0050_B4F0, // (240,180,80) ocra
    0x00C0_8040, // (64,128,192) blu
    0x00A0_50A0, // (160,80,160) magenta
    0x0070_A070, // (112,160,112) verde
    0x0060_60C0, // (192,96,96) ruggine
];

fn analysis(shell: &mut Shell, c: &Canvas, client: Rect) {
    let today = chrono::Local::now().date_naive();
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
    let report = crate::engine::portfolio_analysis::analyze(
        &accounts,
        &holdings,
        &balances,
        &txs,
        today,
    );
    let right = (client.right - 20).max(900);
    c.fill(
        Rect { left: SIDEBAR_WIDTH, top: 86, right, bottom: client.bottom },
        WHITE,
    );
    c.text_center(158, right, 126, "Verifica portafoglio Microsoft Money", Style::Title, INK);
    c.text_center(158, right, 154, &format!("In data {}", date_it(today)), Style::Body, INK);

    // ---------------------------------------------------- allocazione attività
    c.fill(Rect { left: 158, top: 184, right, bottom: 204 }, ANALYSIS_BAND);
    c.text(163, 188, "Allocazione portafoglio investimenti corrente", Style::Bold, WHITE);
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
    c.text(172, y + 10, "Valore di mercato complessivo", Style::Body, INK);
    c.text_right(680, y + 10, &money(&shell.app, report.total), Style::Body, INK);
    c.text_right(800, y + 10, &percent_label(if report.total.is_zero() { 0.0 } else { 100.0 }), Style::Body, INK);
    let first: Vec<(String, Money)> = report
        .allocation
        .iter()
        .map(|r| (r.label.to_string(), r.value))
        .collect();
    pie_chart(c, 1004, 300, 62, &first, report.total);
    legend(c, 1080, 270, &first);

    // ------------------------------------------------------- tipi di titolo
    c.text(172, 402, "Il portafoglio è suddiviso nei seguenti tipi di investimenti:", Style::Bold, INK);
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
    c.text(172, y2 + 10, "Valore di mercato complessivo", Style::Body, INK);
    c.text_right(680, y2 + 10, &money(&shell.app, report.total), Style::Body, INK);
    c.text_right(800, y2 + 10, &percent_label(if report.total.is_zero() { 0.0 } else { 100.0 }), Style::Body, INK);
    let types: Vec<(String, Money)> = report.types.iter().map(|r| (r.label.clone(), r.value)).collect();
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
    c.fill(Rect { left: 158, top: 594, right, bottom: 614 }, ANALYSIS_BAND);
    c.text(163, 598, "Rendimento", Style::Bold, WHITE);
    c.text_right(700, 622, "Anno data odierna", Style::Bold, INK);
    c.text_right(880, 622, "Ultimi 12 mesi", Style::Bold, INK);
    c.hline(630, 890, 636, 0x00B1_B1B1);
    c.text(172, 644, "Portafoglio", Style::Body, INK);
    c.text_right(700, 644, &return_label(report.ytd_return), Style::Body, INK);
    c.text_right(880, 644, &return_label(report.year_return), Style::Body, INK);
    c.text(
        172,
        672,
        "Il rendimento è calcolato sui flussi di cassa del portafoglio (XIRR); se i movimenti non bastano compare n/d.",
        Style::Small,
        MUTED,
    );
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
        c.fill(Rect { left: x, top: y + 2, right: x + 11, bottom: y + 10 }, PIE_COLORS[index % PIE_COLORS.len()]);
        c.text(x + 16, y, label, Style::Small, INK);
        y += 17;
    }
}

// ------------------------------------------------------------------- ricerca

fn search(shell: &mut Shell, c: &Canvas, client: Rect) {
    let right = (client.right - 20).max(900);
    c.fill(
        Rect { left: SIDEBAR_WIDTH, top: 86, right, bottom: client.bottom },
        WHITE,
    );
    c.text(172, 104, "Ricerca titoli su Yahoo Finance", Style::Title, INK);
    c.text(172, 132, "Cerca un titolo per nome o simbolo:", Style::Body, INK);
    let field = Rect { left: 172, top: 152, right: 610, bottom: 176 };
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
    shell.hits.add(field.left, field.top, field.right, field.bottom, Act::SecuritySearchFocus);
    c.flat_button(
        &mut shell.hits,
        Rect { left: 622, top: 150, right: 704, bottom: 178 },
        "Cerca",
        157,
        true,
        true,
        Some(Act::SecuritySearch),
    );
    c.flat_button(
        &mut shell.hits,
        Rect { left: 716, top: 150, right: 846, bottom: 178 },
        "Cerca sul Web",
        157,
        false,
        true,
        Some(Act::SecuritySearchWeb),
    );
    if shell.security_pending {
        c.text(172, 190, "Ricerca in corso…", Style::Body, MUTED);
    } else if !shell.security_status.is_empty() {
        c.text(172, 190, &shell.security_status, Style::Body, if shell.security_results.is_empty() { MUTED } else { INK });
    }

    if !shell.security_results.is_empty() {
        c.fill(Rect { left: 172, top: 212, right, bottom: 234 }, HDR_BAND);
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
                c.fill(Rect { left: 172, top: y, right, bottom: y + 20 }, 0x00F7_F3E8);
            }
            c.text(178, y + 3, &hit.symbol, Style::Body, INK);
            c.text(330, y + 3, &c.shorten(&hit.name, Style::Body, 380, "..."), Style::Body, INK);
            c.text(720, y + 3, &hit.exchange, Style::Body, MUTED);
            c.text(900, y + 3, &hit.quote_type, Style::Body, MUTED);
            shell.hits.add(172, y, right, y + 20, Act::SecurityResult(index));
            c.hline(172, right, y + 20, 0x00EC_EEF0);
            y += 21;
        }
        c.text(172, client.bottom - 28, "Clic su un risultato per aprire la pagina Yahoo Finance del titolo.", Style::Small, MUTED);
    } else if !shell.security_pending && shell.security_status.is_empty() {
        c.text(
            172,
            220,
            "Scrivere un nome o un simbolo e premere Cerca. I risultati arrivano da Yahoo Finance senza bloccare la finestra.",
            Style::Body,
            MUTED,
        );
    }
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
        assert_eq!(super::super::price_number(Price::from_float(744.87)), "744,870");
        assert_eq!(super::super::price_number(Price::from_float(13.878)), "13,878");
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
            [PRICE_RIGHT, CHANGE_RIGHT, SHARES_RIGHT, VALUE_RIGHT, GAIN_RIGHT],
            [583, 648, 733, 808, 883]
        );
        // «Novità» comincia a 147: a 146 un pixel d'inchiostro cadeva a 145,
        // dove la cattura ha ancora il crema della fascia.
        assert_eq!(HEADS[0].x, 147);
        let intestazioni: Vec<i32> = HEADS.iter().skip(5).map(|h| h.x).collect();
        assert_eq!(intestazioni, vec![582, 657, 737, 807, 882]);
    }

    /// La fascia del gruppo finisce a 886 e le etichette delle sotto-linguette
    /// partono un pixel prima: sono le due misure che questa passata ha
    /// corretto, e tornare indietro si vede subito sulla cattura.
    #[test]
    fn la_fascia_del_gruppo_e_le_sotto_linguette_hanno_la_quota_della_cattura() {
        assert_eq!(BAND_RIGHT, 886);
        let avvii: Vec<i32> = TABS.iter().map(|t| t.3).collect();
        assert_eq!(avvii, vec![152, 228, 276]);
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
        assert_eq!(percent_text(Money::from_units(150), Money::from_units(17_386)), "+1%");
        assert_eq!(percent_text(Money::from_units(-150), Money::from_units(17_386)), "-1%");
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
        let names = |rows: &[PortfolioRow]| {
            rows.iter().map(|row| row.0.clone()).collect::<Vec<_>>()
        };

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
