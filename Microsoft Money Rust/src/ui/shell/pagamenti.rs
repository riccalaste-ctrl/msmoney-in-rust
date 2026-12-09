//! shell/pagamenti.rs — l'area Pagamenti, la pagina «Effettuare pagamenti».
//!
//! L'originale (`screenshots/orig/pagamenti.png`) non è una pagina di
//! riepilogo: è un elenco filtrabile con una barra di comandi. Da quella
//! cattura vengono le misure — descrizione a y=84, riga «Visualizza» con il
//! triangolo, intestazione a 145..164, righe da 16 px con i separatori di
//! colonna a 354/640/927/1099, banda dei saldi a 607..626, pulsanti a 639 e
//! OK a 692. I contenuti vengono da `money.db`: ogni riga è un'occorrenza di
//! una scadenza, avanzata di `recurrence`/`every` come fa Money, e i saldi
//! «Oggi» e «Succ.» sono il saldo del conto e il saldo dopo la prossima rata.
//!
//! Le azioni lavorano sulla serie della riga scelta: «Reg. pagamento» registra
//! la rata in scadenza, «Modifica dettagli» apre il modulo precompilato,
//! «Ignora operazione» salta l'occorrenza, «Nuovo…» apre una scadenza vuota.

use chrono::Local;
use crate::model::{AccountKind, Scheduled};

use super::paint::{Align, Canvas, Head, Table};
use super::*;

/// Cornice dell'elenco, misurata sulla cattura.
const LEFT: i32 = 158;
const RIGHT: i32 = 1346;
const HEAD_TOP: i32 = 145;
const HEAD_BOTTOM: i32 = 164;
const BODY_TOP: i32 = 165;
const ROW_H: i32 = 16;
/// L'elenco è una cornice di cinque righe, non tutta la pagina: sotto stanno
/// la banda dei saldi e i comandi.
const BODY_ROWS: i32 = 5;
const BODY_BOTTOM: i32 = BODY_TOP + BODY_ROWS * ROW_H;
/// Colonna della barra di scorrimento interna all'elenco (1330..1345).
const TRACK_LEFT: i32 = 1330;
/// Ultima colonna del corpo: il bianco a 1329 separa l'elenco dalla barra.
const BODY_RIGHT: i32 = 1328;
const FOOTER_TOP: i32 = 246;
const FOOTER_BOTTOM: i32 = 265;
const COMMAND_TOP: i32 = 278;
const RULE_TOP: i32 = 325;
const OK_TOP: i32 = 331;

/// Separatori verticali dell'intestazione: Data, Beneficiario, Conto, (vuota),
/// Importo, Situazione.
const COLUMNS: [i32; 4] = [354, 640, 927, 1099];
const COL_DATE: i32 = 185;
const COL_PAYEE: i32 = 359;
const COL_ACCOUNT: i32 = 645;
/// L'importo è allineato a destra sul numero con la valuta (1096); il segno
/// «≈» delle rate stimate si aggiunge dopo, fuori dall'allineamento, come
/// nell'originale (1097..1104).
const COL_AMOUNT: i32 = 1097;
const ESTIMATE_AT: i32 = 1097;
const COL_STATUS: i32 = 1116;

/// L'elenco: fascia a 145..164, righe da 16 px che scorrono dentro la cornice
/// e barra di scorrimento interna a destra.
const LIST: Table = Table {
    left: LEFT,
    right: RIGHT,
    head: Rect { left: LEFT + 1, top: HEAD_TOP + 1, right: RIGHT, bottom: HEAD_BOTTOM },
    rule_end: HEAD_BOTTOM,
    rules: &COLUMNS,
    label_y: HEAD_TOP + 5,
    top_rule: true,
    face: BAND,
    edge: EDGE,
    body: Some(Rect { left: LEFT + 1, top: BODY_TOP, right: TRACK_LEFT, bottom: BODY_BOTTOM }),
    row_h: ROW_H,
};

// Le etichette dell'intestazione cominciano un pixel prima delle colonne del
// corpo (185, 358, 644, 1115): il riquadro interno della cella le rientra di
// uno. «Importo» è allineata a destra e il suo inchiostro finisce a 1094,
// quindi l'appoggio è 1096 (due pixel di margine destro come per le altre).
const HEADS: [Head; 5] = [
    Head { label: "Data", x: 185, edge: 0, align: Align::Left },
    Head { label: "Beneficiario", x: 358, edge: 0, align: Align::Left },
    Head { label: "Conto", x: 644, edge: 0, align: Align::Left },
    Head { label: "Importo", x: 1096, edge: 0, align: Align::Right },
    Head { label: "Situazione", x: 1115, edge: 0, align: Align::Left },
];

/// Suggerimento della prima riga quando non c'è nessuna scadenza.
const HINT: &str = "Per aggiungere una nuova operazione ricorrente, fare clic su Nuovo";

/// Descrizione della pagina: una riga sola, sotto la fascia del titolo.
pub(super) const DESCRIPTION: &str = "Fare clic su un pagamento, quindi sul pulsante per la registrazione per \
immettere l'operazione corrispondente nel Registro conti. È possibile utilizzare questa pagina \
anche per registrare depositi regolari, ad esempio lo stipendio.";

/// Quante occorrenze mostra ogni serie: un anno di rate mensili. Oltre non
/// serve, l'elenco scorre.
const OCCURRENCES: usize = 12;

const BAND: u32 = 0x00D9_E5E9; // (233,229,217)
const EDGE: u32 = 0x00B3_BFC3; // (195,191,179)
const EDGE_LIGHT: u32 = 0x00CD_D9DD; // (221,217,205)
const GRID_LINE: u32 = 0x00EC_EEF0; // (240,238,236)
const SELECTED: u32 = 0x00C2_F0FF; // (255,240,194)
const SELECTED_EDGE: u32 = 0x0091_9191; // (145,145,145)
const TRACK: u32 = 0x00F0_F0F0; // (240,240,240)
/// Pollice della barra interna all'elenco: due pixel larghi, 133 con la
/// prima e l'ultima riga a 147.
const SCROLL_BODY: u32 = 0x0085_8585; // (133,133,133)
const SCROLL_EDGE: u32 = 0x0093_9393; // (147,147,147)
/// Il grigio del triangolo delle viste e della sua asta: non è il nero del
/// testo, sulla cattura è (42,42,42).
const INK_SOFT: u32 = 0x002A_2A2A;
/// Posizione dell'icona di riga nella cattura: x 165, quattro pixel sotto il
/// bordo superiore della riga.
const ROW_ICON_X: i32 = 165;
const ROW_ICON_TOP: i32 = 4;
const ROW_ICON_SIZE: (i32, i32) = (11, 9);

/// Etichette della riga «Visualizza»: l'elenco filtra le occorrenze.
const VIEWS: [&str; 3] = [
    "pagamenti e depositi in scadenza entro 1 mese",
    "pagamenti e depositi scaduti",
    "pagamenti e depositi non ancora scaduti",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Payment,
    Deposit,
    Transfer,
}

impl Kind {
    /// Ordine dell'elenco: prima i trasferimenti, poi gli altri per nome.
    fn rank(self) -> u8 {
        match self {
            Kind::Transfer => 0,
            _ => 1,
        }
    }
}

/// Una riga dell'elenco: un'occorrenza di una scadenza.
#[derive(Clone)]
pub(super) struct Row {
    pub series: i64,
    pub date: NaiveDate,
    pub payee: String,
    pub account: String,
    pub account_id: i64,
    pub amount: Money,
    /// Importo già formattato nella valuta dell'archivio.
    pub amount_text: String,
    /// «Scaduta» per le uscite passate, vuoto per entrate e rate future.
    pub status: &'static str,
    pub kind: Kind,
    /// Vero per le occorrenze oltre la prima: importo stimato, non la rata
    /// in scadenza.
    pub estimated: bool,
}

impl Row {
    pub fn date_text(&self) -> String {
        date_it(self.date)
    }
}

/// Nome del conto, o vuoto se l'archivio non lo contiene più.
fn account_name(shell: &Shell, id: i64) -> String {
    shell
        .app
        .accounts
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.name.clone())
        .unwrap_or_default()
}

/// La gamba di contropartita di un trasferimento programmato: stessa data,
/// conto diverso, importo opposto.
fn counterpart<'a>(series: &Scheduled, all: &'a [Scheduled]) -> Option<&'a Scheduled> {
    if !series.payee.is_empty() {
        return None;
    }
    all.iter().find(|other| {
        other.id != series.id
            && other.due_date == series.due_date
            && other.account_id != series.account_id
            && other.amount == -series.amount
    })
}

/// Le righe che la pagina mostra: occorrenze ordinate per data, poi per tipo e
/// nome, come nell'elenco dell'originale.
pub(super) fn rows(shell: &Shell) -> Vec<Row> {
    let all = shell.schedule_list();
    let today = Local::now().date_naive();
    let mut out: Vec<Row> = Vec::new();
    for series in &all {
        let other = counterpart(series, &all);
        // La gamba in entrata di un trasferimento non è una scadenza da pagare.
        if other.is_some() && series.amount.0 >= 0 {
            continue;
        }
        let (payee, kind) = match other {
            Some(other) => (
                format!(
                    "<Trasferisci a : {}>",
                    account_name(shell, other.account_id)
                ),
                Kind::Transfer,
            ),
            None if series.payee.is_empty() && series.amount.0 < 0 => {
                ("<Prelievo>".to_string(), Kind::Payment)
            }
            None if series.payee.is_empty() => ("<Deposito>".to_string(), Kind::Deposit),
            None => (
                series.payee.clone(),
                if series.amount.0 < 0 {
                    Kind::Payment
                } else {
                    Kind::Deposit
                },
            ),
        };
        let account = account_name(shell, series.account_id);
        for index in 0..OCCURRENCES {
            if let Some(left) = series.remaining {
                if index as u32 >= left {
                    break;
                }
            }

            // La serie conosce le proprie date: il giorno d'ancoraggio
            // riporta il 31 al 31 dopo i mesi corti.
            let Some(date) = series.occurrence(index as u32) else {
                break;
            };
            if passes(shell.schedule_filter, date, today) {
                out.push(Row {
                    series: series.id,
                    date,
                    payee: payee.clone(),
                    account: account.clone(),
                    account_id: series.account_id,
                    amount: series.amount,
                    amount_text: money(&shell.app, series.amount),
                    status: if series.amount.0 < 0 && date <= today {
                        "Scaduta"
                    } else {
                        ""
                    },
                    kind,
                    estimated: index > 0,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then(a.kind.rank().cmp(&b.kind.rank()))
            .then_with(|| match a.kind {
                Kind::Transfer => a.series.cmp(&b.series),
                _ => a.payee.cmp(&b.payee),
            })
    });
    out
}

fn passes(filter: usize, date: NaiveDate, today: NaiveDate) -> bool {
    match filter {
        1 => date <= today,
        2 => date > today,
        // «In scadenza entro 1 mese»: le scadute restano visibili, le rate
        // oltre il mese passano alla vista «non ancora scadute».
        _ => date <= today
            .checked_add_months(chrono::Months::new(1))
            .unwrap_or(today),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
    }

    #[test]
    fn le_viste_delle_scadenze_hanno_confini_diversi() {
        let today = day(7);
        let next_month = today.checked_add_months(chrono::Months::new(1)).unwrap();
        // Entro un mese: le scadute comprese, la rata oltre il mese no.
        assert!(passes(0, day(1), today));
        assert!(passes(0, today, today));
        assert!(passes(0, next_month, today));
        assert!(!passes(
            0,
            next_month.succ_opt().unwrap(),
            today
        ));
        // Scaduti: oggi compreso.
        assert!(passes(1, today, today));
        assert!(!passes(1, day(8), today));
        // Non ancora scaduti: domani sì, oggi no.
        assert!(!passes(2, today, today));
        assert!(passes(2, day(8), today));
    }
}

/// Il conto della banda dei saldi: quello aperto se è un conto corrente,
/// altrimenti quello della prima scadenza.
fn footer_account<'a>(shell: &'a Shell, rows: &[Row]) -> Option<&'a Account> {
    let accounts = &shell.app.accounts;
    shell
        .account
        .filter(|id| {
            accounts
                .iter()
                .any(|a| a.id == *id && a.kind == AccountKind::Bank)
        })
        .or_else(|| rows.first().map(|r| r.account_id))
        .and_then(|id| accounts.iter().find(|a| a.id == id))
}

/// Disegna la pagina. Chiamata dal guscio al posto di un ramo del suo
/// `paint`: l'area ha qui il suo layout e le sue misure.
pub(super) fn paint(shell: &mut Shell, c: &Canvas) {
    let rows = rows(shell);
    if !rows.is_empty() && shell.schedule_selected >= rows.len() {
        shell.schedule_selected = rows.len() - 1;
    }

    c.text(158, 81, DESCRIPTION, Style::Body, INK);
    view_line(shell, c);
    table(shell, c, &rows);
    balances(shell, c, &rows);
    commands(shell, c, &rows);
    c.flat_button(
        &mut shell.hits,
        Rect {
            left: LEFT,
            top: OK_TOP,
            right: LEFT + 75,
            bottom: OK_TOP + 20,
        },
        "OK",
        OK_TOP + 5,
        false,
        true,
        Some(Act::ScheduleOk),
    );
    c.text_right(1351, 285, "~Valori stimati", Style::Body, INK);
}

/// Massimo scorrimento dell'elenco: le righe che non entrano nella cornice.
pub(super) fn max_scroll(shell: &Shell) -> i32 {
    (rows(shell).len() as i32 * ROW_H - (BODY_BOTTOM - BODY_TOP)).max(0)
}

/// Riga «Visualizza: …» con il triangolo che apre l'elenco delle viste.
fn view_line(shell: &mut Shell, c: &Canvas) {
    let filter = shell.schedule_filter.min(VIEWS.len() - 1);
    // Il triangolo è ritagliato dalla cattura: otto pixel di base, quattro
    // righe, grigio (42,42,42), non il triangolo nero di GDI.
    c.blit(165, 133, VIEW_TRIANGLE_SIZE, VIEW_TRIANGLE);
    c.vline(178, 129, 141, INK_SOFT);
    // «Visualizza» è il collegamento che apre l'elenco delle viste: sulla
    // cattura è regolare, in grigio scuro (42,42,42) come il triangolo, con la
    // lettera di scelta rapida sottolineata (sette pixel a 203..209, riga 140).
    // Le quote sono quelle dell'inchiostro: la parola a 187, i due punti a 242,
    // il nome della vista a 247.
    c.text(187, 130, "Visualizza", Style::Bold, INK_SOFT);
    c.hline(203, 210, 140, INK_SOFT);
    c.text(242, 130, ":", Style::Bold, INK_SOFT);
    c.text(248, 130, VIEWS[filter], Style::Bold, INK_SOFT);
    shell.hits.add(LEFT, 124, RIGHT, 144, Act::ScheduleFilter(1));
}

fn table(shell: &mut Shell, c: &Canvas, rows: &[Row]) {
    LIST.header(c, &HEADS);
    // Cornice dell'elenco: un pixel di bordo a sinistra (158) e a destra
    // (1346), grigio scuro sull'intestazione e chiaro sul corpo.
    c.vline(LEFT, HEAD_TOP, HEAD_BOTTOM + 1, EDGE);
    c.vline(RIGHT, HEAD_TOP, HEAD_BOTTOM + 1, EDGE);
    c.vline(LEFT, BODY_TOP, BODY_BOTTOM, EDGE_LIGHT);
    c.vline(RIGHT, BODY_TOP, BODY_BOTTOM, EDGE_LIGHT);

    // I separatori delle cinque righe ci sono anche a elenco vuoto: sotto il
    // suggerimento restano quattro righe libere.
    for slot in 1..=BODY_ROWS {
        c.hline(LEFT + 1, BODY_RIGHT + 1, BODY_TOP + slot * ROW_H - 1, GRID_LINE);
    }

    // Corpo: le righe scorrono dentro la cornice, l'ultima viene tagliata.
    if rows.is_empty() {
        hint(c);
    } else if let Some(body) = LIST.body {
        c.clipped(body, || {
            for (index, rect) in LIST.rows(shell.scroll, rows.len()) {
                row_line(c, &rows[index], rect.top, index == shell.schedule_selected);
            }
        });
    }
    c.hline(LEFT, RIGHT + 1, BODY_BOTTOM, EDGE_LIGHT);
    // Il bianco fra l'elenco e la barra non è il fondo della pagina.
    c.vline(BODY_RIGHT + 1, BODY_TOP, BODY_BOTTOM, WHITE);

    scrollbar(shell, c, rows.len());

    // Le righe si cliccano per intero; la selezione la disegna `row_line`.
    for (index, rect) in LIST.rows(shell.scroll, rows.len()) {
        shell.hits.add(
            rect.left,
            rect.top.max(BODY_TOP),
            rect.right,
            rect.bottom.min(BODY_BOTTOM),
            Act::ScheduleSelect(index),
        );
    }
}

fn row_line(c: &Canvas, row: &Row, top: i32, selected: bool) {
    let bottom = top + ROW_H;
    // Il separatore si dipinge prima della selezione: sulla riga scelta il
    // bordo inferiore è quello della selezione (145,145,145), non il filo
    // chiaro dell'elenco.
    c.hline(LEFT + 1, BODY_RIGHT + 1, bottom - 1, GRID_LINE);
    if selected {
        selected_row(c, top);
    }
    let ink = top + 2;
    icon(c.hdc(), top, row.kind, selected);
    c.text(COL_DATE, ink, &row.date_text(), Style::Body, INK);
    let payee = c.shorten(&row.payee, Style::Body, COL_ACCOUNT - COL_PAYEE - 4, "…");
    c.text(COL_PAYEE, ink, &payee, Style::Body, INK);
    let account = c.shorten(&row.account, Style::Body, 278, "…");
    c.text(COL_ACCOUNT, ink, &account, Style::Body, INK);
    c.amount(COL_AMOUNT, ink, &row.amount_text, row.amount.0 < 0, Style::Body);
    if row.estimated {
        // Il segno è piccolo e appoggiato alla valuta: quattro righe di pixel,
        // tre sotto l'inchiostro dell'importo.
        c.text(ESTIMATE_AT, ink + 3, "≈", Style::Small, RED);
    }
    if !row.status.is_empty() {
        c.text(COL_STATUS, ink, row.status, Style::Body, RED);
    }
}

/// Banda dei saldi: conto, saldo di oggi e saldo dopo la prossima rata.
fn balances(shell: &mut Shell, c: &Canvas, rows: &[Row]) {
    c.fill(
        Rect {
            left: LEFT + 1,
            top: FOOTER_TOP,
            right: RIGHT,
            bottom: FOOTER_BOTTOM,
        },
        BAND,
    );
    c.hline(LEFT, RIGHT + 1, FOOTER_TOP, EDGE);
    c.hline(LEFT, RIGHT + 1, FOOTER_BOTTOM, EDGE);
    c.vline(LEFT, FOOTER_TOP, FOOTER_BOTTOM, EDGE);
    c.vline(RIGHT, FOOTER_TOP, FOOTER_BOTTOM, EDGE);
    let Some(account) = footer_account(shell, rows).cloned() else {
        return;
    };
    let today = shell
        .app
        .db
        .balance(account.id)
        .unwrap_or(Money::ZERO);
    let next = rows
        .iter()
        .find(|r| r.account_id == account.id)
        .map(|r| r.amount);
    let after = next.map(|amount| today + amount).unwrap_or(today);
    let y = FOOTER_TOP + 5;
    c.text(162, y, &format!("Saldo di {}", account.name), Style::Body, INK);
    c.text(735, y, "Oggi:", Style::Body, INK);
    c.amount(878, y, &money(&shell.app, today), false, Style::Body);
    c.text(1029, y, "Succ.:", Style::Body, INK);
    c.amount(1174, y, &money(&shell.app, after), false, Style::Body);
}

/// Riga di suggerimento dell'elenco vuoto: fondo giallo e testo dell'originale.
fn hint(c: &Canvas) {
    selected_row(c, BODY_TOP);
    c.text(162, 167, HINT, Style::Body, INK);
}

/// Fondo e bordo della riga scelta: giallo dentro, grigio di un pixel attorno.
fn selected_row(c: &Canvas, top: i32) {
    let bottom = top + ROW_H;
    c.fill(
        Rect {
            left: LEFT + 2,
            top: top + 1,
            right: BODY_RIGHT,
            bottom: bottom - 1,
        },
        SELECTED,
    );
    c.hline(LEFT + 1, BODY_RIGHT + 1, top, SELECTED_EDGE);
    c.hline(LEFT + 1, BODY_RIGHT + 1, bottom - 1, SELECTED_EDGE);
    c.vline(LEFT + 1, top, bottom, SELECTED_EDGE);
    c.vline(BODY_RIGHT, top, bottom, SELECTED_EDGE);
}

/// Barra di scorrimento interna all'elenco: fondo, frecce e pollice.
fn scrollbar(shell: &Shell, c: &Canvas, count: usize) {
    c.fill(
        Rect {
            left: TRACK_LEFT,
            top: BODY_TOP,
            right: RIGHT,
            bottom: BODY_BOTTOM,
        },
        TRACK,
    );
    c.blit(1333, BODY_TOP + 6, SCROLL_ARROW_SIZE, SCROLL_UP);
    c.blit(1333, BODY_BOTTOM - 11, SCROLL_ARROW_SIZE, SCROLL_DOWN);
    if count <= BODY_ROWS as usize {
        return;
    }
    let track_top = BODY_TOP + 12;
    let track_bottom = BODY_BOTTOM - 12;
    let span = (track_bottom - track_top) as f32;
    let thumb = (span * BODY_ROWS as f32 / count as f32).max(18.0);
    let max = (count as i32 - BODY_ROWS) * ROW_H;
    let position = track_top as f32
        + (span - thumb) * (shell.scroll.min(max) as f32 / max.max(1) as f32);
    let top = position as i32;
    // Il pollice dell'originale è largo due pixel a x 1337, grigio 133 con la
    // prima e l'ultima riga più chiare (147).
    let bottom = top + thumb as i32;
    c.fill(
        Rect {
            left: TRACK_LEFT + 7,
            top,
            right: TRACK_LEFT + 9,
            bottom,
        },
        SCROLL_BODY,
    );
    c.hline(TRACK_LEFT + 7, TRACK_LEFT + 9, top, SCROLL_EDGE);
    c.hline(TRACK_LEFT + 7, TRACK_LEFT + 9, bottom - 1, SCROLL_EDGE);
}

/// Barra dei comandi. Senza una riga scelta restano attivi solo «Nuovo…» e OK,
/// come nell'originale; il primo pulsante è «Registra tutti» finché l'elenco è
/// vuoto e diventa quello della riga scelta appena ce n'è una.
fn commands(shell: &mut Shell, c: &Canvas, rows: &[Row]) {
    let selected = shell.schedule_selected;
    let active = !rows.is_empty();
    let hits = &mut shell.hits;
    let button = |hits: &mut Hits, left: i32, right: i32, label: &str, default: bool, act: Act| {
        c.flat_button(
            hits,
            Rect {
                left,
                top: COMMAND_TOP,
                right,
                bottom: COMMAND_TOP + 20,
            },
            label,
            COMMAND_TOP + 5,
            default,
            active,
            Some(act),
        )
    };
    button(hits, LEFT, LEFT + 96, if active { "Reg. pagamento" } else { "Registra tutti" }, false, Act::SchedulePay(selected));
    button(hits, 350, 446, "Mo&difica dettagli", false, Act::ScheduleEdit(selected));
    button(hits, 450, 546, "Ignora operazione", false, Act::ScheduleSkip(selected));
    c.flat_button(
        hits,
        Rect {
            left: 551,
            top: COMMAND_TOP,
            right: 602,
            bottom: COMMAND_TOP + 20,
        },
        "Nuovo...",
        COMMAND_TOP + 5,
        true,
        true,
        Some(Act::ScheduleNew),
    );
    c.hline(LEFT, RIGHT + 1, RULE_TOP, RULE);
}

/// Icona della riga: la freccia sottile nel riquadro nero, ritagliata dalla
/// cattura certificata a (165, riga+4). Il fondo crema dell'immagine è
/// sentinella, così sulla riga scelta prende il giallo della selezione.
fn icon(hdc: Hdc, top: i32, kind: Kind, selected: bool) {
    let art = match kind {
        Kind::Payment => ROW_PAYMENT,
        Kind::Deposit => ROW_DEPOSIT,
        Kind::Transfer => ROW_TRANSFER,
    };
    let bg = if selected { SELECTED } else { CREAM };
    blit_keyed(hdc, ROW_ICON_X, top + ROW_ICON_TOP, ROW_ICON_SIZE, art, bg);
}
