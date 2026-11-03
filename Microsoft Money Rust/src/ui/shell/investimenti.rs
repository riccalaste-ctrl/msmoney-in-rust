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
    Accounts,
    Search,
}

impl Tab {
    pub(super) fn title(self) -> &'static str {
        match self {
            Tab::Area | Tab::Search => "Gestione degli investimenti e dei risparmi",
            Tab::Portfolio => "Portafoglio",
            Tab::Accounts => "Selezionare un conto investimenti da utilizzare",
        }
    }

    /// Slot attivo: `None` sulla pagina d'ingresso, dove nessuna linguetta è
    /// scelta.
    fn slot(self) -> Option<usize> {
        match self {
            // «Ricerca» non accende una linguetta nell'originale: il clic
            // lascia la pagina com'è (le due catture differiscono solo per le
            // lettere dell'etichetta).
            Tab::Area | Tab::Search => None,
            Tab::Portfolio => Some(0),
            Tab::Accounts => Some(1),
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
        Tab::Area | Tab::Search => area(shell, c, client),
        Tab::Portfolio => portfolio(shell, c, client),
        Tab::Accounts => accounts(shell, c),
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
    shell.link(c.hdc(), COL_PORTAFOGLIO, 148, "Analizza portafoglio", Act::InvestTab(0));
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Account,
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
    // «Valore di mercato» nella banda in fondo è il totale del portafoglio:
    // posizioni più giacenze, come il «Totale generale» dell'elenco.
    let market = portfolio_total(shell);

    table_header(c, client.right, compact);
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
    if let Some(id) = line.holding_id {
        // Clic sulla posizione: si apre «Modifica posizione» sulla riga vera
        // di `holdings`, non sulla vista aggregata del portafoglio.
        shell
            .hits
            .add(SIDEBAR_WIDTH + 1, top, RIGHT, top + ROW_H, Act::HoldingEdit(id));
    }
    let ink = top + 3;
    match line.kind {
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

/// Totale del portafoglio: per ogni conto investimenti il valore delle
/// posizioni più la giacenza, come il «Totale generale» dell'elenco.
fn portfolio_total(shell: &Shell) -> Money {
    let mut total = Money::ZERO;
    for account in shell.app.accounts.iter().filter(|a| a.kind == AccountKind::Investment) {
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
    let sort = shell
        .app
        .db
        .setting("portfolio_sort")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(2);
    let group = shell
        .app
        .db
        .setting("portfolio_group")
        .map(|v| v != "0")
        .unwrap_or(true);
    let mut grand = Money::ZERO;
    let mut grand_gain = Money::ZERO;
    for account in shell.app.accounts.iter().filter(|a| a.kind == AccountKind::Investment) {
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
            let mut rows: Vec<(String, Price, Price, f64, Money, Money, Option<i64>, String)> = holdings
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
            match sort {
                1 => rows.sort_by(|a, b| b.4.cmp(&a.4)),
                2 => rows.sort_by(|a, b| b.5.cmp(&a.5)),
                _ => rows.sort_by(|a, b| a.0.cmp(&b.0)),
            }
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
    for h in &shell.holdings {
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
        Tab::Area | Tab::Search => INK,
        Tab::Portfolio | Tab::Accounts => WHITE,
    };
    c.text(10, TAB_TOP + 5, "Investimenti", Style::Bold, ink);
    Sidebar::strip(&c, TAB_TOP + TAB_H, client.bottom, SIDEBAR_BG);
    match shell.invest_tab {
        Tab::Area | Tab::Search => {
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
        Tab::Accounts => account_commands(shell, &c),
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
    Sidebar::link(c, hits, 8, 158, "Utilizza investimenti", Act::InvestTab(0), true);
    Sidebar::link(c, hits, 8, 177, "Registra attività", Act::Go(Page::Transactions), true);
    Sidebar::link(c, hits, 8, 196, "Visualizza", Act::PortfolioView, true);
    Sidebar::section(c, 227, "Altre operazioni", false);
    Sidebar::rule(c, 241);
    Sidebar::link(c, hits, 8, 249, "Immetti operazioni", Act::Go(Page::Transactions), true);
    Sidebar::link(c, hits, 8, 268, "Analizza portafoglio", Act::InvestTab(0), true);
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
        Act::Info("I Servizi in linea non sono disponibili: l'archivio è locale."),
    );
    // La cattura non ha «Nuova posizione» in questa barra: la voce non si
    // disegna (aggiungere una posizione resta su «Aggiungi investimento»).
}

fn account_commands(shell: &mut Shell, c: &Canvas) {
    let hits = &mut shell.hits;
    Sidebar::section(c, 98, "Operazioni", true);
    Sidebar::rule(c, 112);
    Sidebar::link(c, hits, 8, 120, "Imposta conti", Act::Go(Page::Accounts), false);
    Sidebar::link(c, hits, 8, 139, "Ricevi estratti conto in", Act::Info("Gli estratti conto in linea non sono disponibili: l'archivio è locale."), false);
    Sidebar::link(c, hits, 8, 152, "linea", Act::Info("Gli estratti conto in linea non sono disponibili: l'archivio è locale."), false);
    Sidebar::link(c, hits, 8, 171, "Effettua pagamenti", Act::Go(Page::Scheduled), false);
    Sidebar::link(c, hits, 8, 190, "Trova operazione", Act::Go(Page::Transactions), false);
    // «Attività speciali» sono i titoli che non nascono da un acquisto:
    // l'archivio li crea qui, come faceva il pulsante della vecchia pagina.
    Sidebar::link(c, hits, 8, 209, "Registra attività speciale", Act::SecurityNew, true);
    Sidebar::section(c, 240, "Modifica", false);
    Sidebar::section(c, 253, "visualizzazione:", false);
    Sidebar::rule(c, 267);
    Sidebar::link(c, hits, 8, 275, "Ordina elenco conti per", Act::PortfolioView, true);
    Sidebar::link(c, hits, 8, 294, "Visualizza tutti gli altri", Act::Go(Page::Accounts), false);
    Sidebar::link(c, hits, 8, 307, "conti", Act::Go(Page::Accounts), false);
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
