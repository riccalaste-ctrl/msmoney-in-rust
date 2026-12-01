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

use crate::model::Scheduled;

use super::paint::Canvas;
use super::*;

/// Nuova cornice dell'elenco: scheda unica, righe da 30 px.
const LEFT: i32 = 168;
const RIGHT: i32 = 1336;
const HEAD_TOP: i32 = 178;
const HEAD_BOTTOM: i32 = 214;
const BODY_TOP: i32 = 214;
const ROW_H: i32 = 30;
const BODY_ROWS: i32 = 10;
const BODY_BOTTOM: i32 = BODY_TOP + BODY_ROWS * ROW_H;
/// Colonna della barra di scorrimento interna all'elenco (1330..1345).
const TRACK_LEFT: i32 = 1318;
/// Ultima colonna del corpo: il bianco a 1329 separa l'elenco dalla barra.
const BODY_RIGHT: i32 = 1316;
const FOOTER_TOP: i32 = 534;
const FOOTER_BOTTOM: i32 = 578;
const COMMAND_TOP: i32 = 592;

const COL_DATE: i32 = 222;
const COL_PAYEE: i32 = 340;
const COL_ACCOUNT: i32 = 760;
/// L'importo è allineato a destra sul numero con la valuta (1096); il segno
/// «≈» delle rate stimate si aggiunge dopo, fuori dall'allineamento, come
/// nell'originale (1097..1104).
const COL_AMOUNT: i32 = 1160;
const ESTIMATE_AT: i32 = 1160;
const COL_STATUS: i32 = 1190;

/// L'elenco: fascia a 145..164, righe da 16 px che scorrono dentro la cornice
/// e barra di scorrimento interna a destra.
/// Suggerimento della prima riga quando non c'è nessuna scadenza.
const HINT: &str = "Per aggiungere una nuova operazione ricorrente, fare clic su Nuovo";

/// Quante occorrenze mostra ogni serie: un anno di rate mensili. Oltre non
/// serve, l'elenco scorre.
const OCCURRENCES: usize = 12;

const GRID_LINE: u32 = BORDER;
const SELECTED: u32 = ACCENT_SOFT;
/// Pollice della barra interna all'elenco: due pixel larghi, 133 con la
/// prima e l'ultima riga a 147.
const SCROLL_BODY: u32 = RAIL_MUTED;
/// Posizione dell'icona di riga nella cattura: x 165, quattro pixel sotto il
/// bordo superiore della riga.
const ROW_ICON_X: i32 = 188;
const ROW_ICON_TOP: i32 = 7;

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
    // Il riferimento è la data reale della sessione, ma su un archivio
    // storico non si va oltre la fine del mese aperto: la pagina deve poter
    // mostrare rate passate e future senza dichiarare «scaduta» ogni rata
    // solo perché l'ultima scadenza della serie è più avanti nel tempo.
    let archive_end = crate::model::month_bounds(&shell.app.month).1;
    let today = crate::model::today().min(archive_end);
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
        _ => {
            date <= today
                .checked_add_months(chrono::Months::new(1))
                .unwrap_or(today)
        }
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
        assert!(!passes(0, next_month.succ_opt().unwrap(), today));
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
/// Disegna la pagina. Chiamata dal guscio al posto di un ramo del suo
/// `paint`: l'area ha qui il suo layout e le sue misure.
pub(super) fn paint(shell: &mut Shell, c: &Canvas) {
    let rows = rows(shell);
    if !rows.is_empty() && shell.schedule_selected >= rows.len() {
        shell.schedule_selected = rows.len() - 1;
    }

    let hdc = c.hdc();
    // Introduzione e filtro dentro una scheda, come le dashboard dell'area.
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 80,
            right: 1336,
            bottom: 124,
        },
    );
    c.text(
        192,
        94,
        "Fai clic su un pagamento e registralo nel Registro conti. Puoi registrare anche depositi regolari, ad esempio stipendi o rimborsi.",
        Style::Body,
        MUTED,
    );
    view_line(shell, c);
    table(shell, c, &rows);
    balances(shell, c, &rows);
    commands(shell, c, &rows);
    c.text_right(1160, 604, "~Valori stimati", Style::Small, MUTED);

    // Stato vuoto o suggerimento a tutta larghezza sotto i comandi.
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 640,
            right: 1336,
            bottom: 690,
        },
    );
    let (title, body) = if rows.is_empty() {
        (
            "Suggerimento",
            "Le scadenze ricorrenti compaiono qui da sole: registra un pagamento o un deposito per pianificarle.",
        )
    } else {
        (
            "Scadenze sotto controllo",
            "Seleziona una riga per registrarla nel Registro, modificarla o ignorare questa occorrenza.",
        )
    };
    c.text(192, 652, title, Style::Bold, INK);
    c.text(192, 670, body, Style::Small, MUTED);
}

/// Massimo scorrimento dell'elenco: le righe che non entrano nella cornice.
pub(super) fn max_scroll(shell: &Shell) -> i32 {
    (rows(shell).len() as i32 * ROW_H - (BODY_BOTTOM - BODY_TOP)).max(0)
}

/// Riga «Visualizza: …» con il triangolo che apre l'elenco delle viste.
fn view_line(shell: &mut Shell, c: &Canvas) {
    let filter = shell.schedule_filter.min(VIEWS.len() - 1);
    c.round_rect(
        Rect {
            left: 168,
            top: 136,
            right: 690,
            bottom: 168,
        },
        8,
        SURFACE,
        BORDER_STRONG,
    );
    c.text(188, 145, "Visualizza:", Style::Small, MUTED);
    c.text(260, 143, VIEWS[filter], Style::Bold, INK);
    let cx = 666;
    for (i, half) in [3, 2, 1, 0].into_iter().enumerate() {
        c.hline(cx - half, cx + half + 1, 148 + i as i32, ACCENT_DARK);
    }
    shell.hits.add(168, 136, 690, 168, Act::ScheduleFilter(1));

    let rows = rows(shell);
    let outgoing: Money = rows
        .iter()
        .filter(|row| row.amount.0 < 0)
        .map(|row| row.amount.abs())
        .sum();
    let incoming: Money = rows
        .iter()
        .filter(|row| row.amount.0 > 0)
        .map(|row| row.amount)
        .sum();
    c.text_right(
        1304,
        143,
        &format!(
            "{} scadenze · uscite {} · entrate {}",
            rows.len(),
            money(&shell.app, outgoing),
            money(&shell.app, incoming)
        ),
        Style::Small,
        MUTED,
    );
}

fn table(shell: &mut Shell, c: &Canvas, rows: &[Row]) {
    let hdc = c.hdc();
    shell.soft_card(
        hdc,
        Rect {
            left: LEFT,
            top: HEAD_TOP,
            right: RIGHT,
            bottom: BODY_BOTTOM + 8,
        },
    );
    c.fill(
        Rect {
            left: LEFT + 12,
            top: HEAD_TOP + 8,
            right: RIGHT - 12,
            bottom: HEAD_BOTTOM,
        },
        SURFACE_MUTED,
    );
    let heads: [(&str, i32, bool); 5] = [
        ("Data", COL_DATE, false),
        ("Beneficiario", COL_PAYEE, false),
        ("Conto", COL_ACCOUNT, false),
        ("Importo", 1160, true),
        ("Situazione", COL_STATUS, false),
    ];
    for (label, x, right) in heads {
        if right {
            c.text_right(x, HEAD_TOP + 15, label, Style::Small, MUTED);
        } else {
            c.text(x, HEAD_TOP + 15, label, Style::Small, MUTED);
        }
    }
    // Righe: dieci slot visibili, separatori leggeri, selezione in accento.
    let first = shell.scroll.max(0) / ROW_H;
    for slot in 0..BODY_ROWS {
        let index = first + slot;
        let Some(row) = rows.get(index as usize) else {
            break;
        };
        let top = BODY_TOP + slot * ROW_H;
        let selected = index as usize == shell.schedule_selected;
        row_line(c, row, top, selected);
        shell.hits.add(
            LEFT + 8,
            top,
            BODY_RIGHT,
            top + ROW_H,
            Act::ScheduleSelect(index as usize),
        );
    }
    if rows.is_empty() {
        hint(c);
        shell.primary_button(
            c.hdc(),
            Rect {
                left: 602,
                top: BODY_TOP + 186,
                right: 758,
                bottom: BODY_TOP + 214,
            },
            "Nuovo pagamento",
            Act::ScheduleNew,
        );
    }
    c.hline(LEFT + 12, RIGHT - 12, BODY_BOTTOM + 8, BORDER);
    scrollbar(shell, c, rows.len());
}

fn row_line(c: &Canvas, row: &Row, top: i32, selected: bool) {
    let bottom = top + ROW_H;
    if selected {
        c.round_rect(
            Rect {
                left: LEFT + 8,
                top: top + 2,
                right: BODY_RIGHT,
                bottom: bottom - 2,
            },
            7,
            SELECTED,
            SELECTED,
        );
        c.round_rect(
            Rect {
                left: LEFT + 8,
                top: top + 7,
                right: LEFT + 11,
                bottom: bottom - 7,
            },
            2,
            ACCENT,
            ACCENT,
        );
    } else {
        c.hline(LEFT + 16, BODY_RIGHT - 4, bottom - 1, GRID_LINE);
    }
    let ink = top + 7;
    icon(c, top, row.kind, selected);
    c.text(COL_DATE, ink, &row.date_text(), Style::Small, MUTED);
    let payee = c.shorten(&row.payee, Style::Bold, 360, "…");
    c.text(COL_PAYEE, top + 5, &payee, Style::Bold, INK);
    let account = c.shorten(&row.account, Style::Small, 300, "…");
    c.text(COL_ACCOUNT, top + 8, &account, Style::Small, MUTED);
    c.amount(
        COL_AMOUNT,
        top + 5,
        &row.amount_text,
        row.amount.0 < 0,
        Style::Bold,
    );
    if row.estimated {
        c.text(ESTIMATE_AT + 2, top + 9, "≈", Style::Small, MUTED);
    }
    if !row.status.is_empty() {
        c.text(COL_STATUS, top + 8, row.status, Style::Small, NEGATIVE);
    }
}

/// Banda dei saldi: conto, saldo di oggi e saldo dopo la prossima rata.
fn balances(shell: &mut Shell, c: &Canvas, rows: &[Row]) {
    let selected = rows.get(shell.schedule_selected).or_else(|| rows.first());
    // Senza una scadenza selezionata non si mostra il conto investimenti
    // dell'area precedente: la banda dei saldi parla del conto operativo.
    let account_id = selected.map(|row| row.account_id).or_else(|| {
        shell.account.filter(|id| {
            shell.app.accounts.iter().any(|account| {
                account.id == *id
                    && !matches!(
                        account.kind,
                        crate::model::AccountKind::Investment
                            | crate::model::AccountKind::Asset
                            | crate::model::AccountKind::Invoice
                    )
            })
        })
    }).or_else(|| {
        shell
            .app
            .accounts
            .iter()
            .find(|account| {
                matches!(
                    account.kind,
                    crate::model::AccountKind::Bank | crate::model::AccountKind::Cash
                )
            })
            .map(|account| account.id)
    });
    let account = account_id
        .and_then(|id| shell.app.accounts.iter().find(|account| account.id == id))
        .map(|account| account.name.clone())
        .unwrap_or_else(|| "Nessun conto selezionato".into());
    let today = account_id
        .and_then(|id| shell.app.db.balance(id).ok())
        .unwrap_or_default();
    let next = selected.map(|row| today + row.amount).unwrap_or(today);
    shell.soft_card(
        c.hdc(),
        Rect {
            left: LEFT,
            top: FOOTER_TOP,
            right: RIGHT,
            bottom: FOOTER_BOTTOM,
        },
    );
    c.text(
        192,
        FOOTER_TOP + 12,
        &format!("Saldo del conto · {account}"),
        Style::Bold,
        INK,
    );
    c.text(760, FOOTER_TOP + 8, "OGGI", Style::Small, MUTED);
    c.text(
        760,
        FOOTER_TOP + 24,
        &money(&shell.app, today),
        Style::Bold,
        if today.0 < 0 { NEGATIVE } else { INK },
    );
    c.text(
        1010,
        FOOTER_TOP + 8,
        "DOPO LA PROSSIMA SCADENZA",
        Style::Small,
        MUTED,
    );
    c.text(
        1010,
        FOOTER_TOP + 24,
        &money(&shell.app, next),
        Style::Bold,
        if next.0 < 0 { NEGATIVE } else { INK },
    );
}

/// Riga di suggerimento dell'elenco vuoto: fondo giallo e testo dell'originale.
fn hint(c: &Canvas) {
    c.text_center(
        LEFT,
        RIGHT,
        BODY_TOP + 120,
        "Nessuna scadenza in questa vista",
        Style::Heading,
        MUTED,
    );
    c.text_center(LEFT, RIGHT, BODY_TOP + 150, HINT, Style::Body, MUTED);
}

/// Barra di scorrimento interna all'elenco: fondo, frecce e pollice.
fn scrollbar(shell: &Shell, c: &Canvas, count: usize) {
    c.round_rect(
        Rect {
            left: TRACK_LEFT,
            top: BODY_TOP + 6,
            right: TRACK_LEFT + 8,
            bottom: BODY_BOTTOM - 6,
        },
        4,
        SURFACE_MUTED,
        SURFACE_MUTED,
    );
    if count <= BODY_ROWS as usize {
        return;
    }
    let track_top = BODY_TOP + 10;
    let track_bottom = BODY_BOTTOM - 10;
    let span = (track_bottom - track_top) as f32;
    let thumb = (span * BODY_ROWS as f32 / count as f32).max(28.0);
    let max = (count as i32 - BODY_ROWS) * ROW_H;
    let position =
        track_top as f32 + (span - thumb) * (shell.scroll.min(max) as f32 / max.max(1) as f32);
    let top = position as i32;
    let bottom = top + thumb as i32;
    c.round_rect(
        Rect {
            left: TRACK_LEFT + 1,
            top,
            right: TRACK_LEFT + 7,
            bottom,
        },
        3,
        SCROLL_BODY,
        SCROLL_BODY,
    );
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
    button(
        hits,
        LEFT,
        LEFT + 140,
        if active {
            "Registra pagamento"
        } else {
            "Registra tutti"
        },
        true,
        Act::SchedulePay(selected),
    );
    button(
        hits,
        320,
        470,
        "Modifica dettagli",
        false,
        Act::ScheduleEdit(selected),
    );
    button(
        hits,
        482,
        620,
        "Ignora operazione",
        false,
        Act::ScheduleSkip(selected),
    );
    // Anche da spenti i tre comandi restano aree vive: il clic spiega che
    // manca una scadenza invece di cadere nel vuoto.
    if !active {
        hits.add(
            LEFT,
            COMMAND_TOP,
            LEFT + 96,
            COMMAND_TOP + 20,
            Act::SchedulePay(selected),
        );
        hits.add(
            320,
            COMMAND_TOP,
            470,
            COMMAND_TOP + 20,
            Act::ScheduleEdit(selected),
        );
        hits.add(
            482,
            COMMAND_TOP,
            620,
            COMMAND_TOP + 20,
            Act::ScheduleSkip(selected),
        );
    }
    c.flat_button(
        hits,
        Rect {
            left: 632,
            top: COMMAND_TOP,
            right: 720,
            bottom: COMMAND_TOP + 20,
        },
        "Nuovo...",
        COMMAND_TOP + 5,
        true,
        true,
        Some(Act::ScheduleNew),
    );
    c.flat_button(
        hits,
        Rect {
            left: 1240,
            top: COMMAND_TOP,
            right: 1336,
            bottom: COMMAND_TOP + 20,
        },
        "OK",
        COMMAND_TOP + 5,
        false,
        true,
        Some(Act::ScheduleOk),
    );
}

/// Icona della riga: la freccia sottile nel riquadro nero, ritagliata dalla
/// cattura certificata a (165, riga+4). Il fondo crema dell'immagine è
/// sentinella, così sulla riga scelta prende il giallo della selezione.
fn icon(c: &Canvas, top: i32, kind: Kind, selected: bool) {
    let (glyph, ink) = match kind {
        Kind::Payment => ("−", NEGATIVE),
        Kind::Deposit => ("+", POSITIVE),
        Kind::Transfer => ("⇄", ACCENT),
    };
    let bg = if selected { SURFACE } else { SURFACE_MUTED };
    c.round_rect(
        Rect {
            left: ROW_ICON_X,
            top: top + ROW_ICON_TOP,
            right: ROW_ICON_X + 18,
            bottom: top + ROW_ICON_TOP + 18,
        },
        9,
        bg,
        bg,
    );
    c.text_center(
        ROW_ICON_X,
        ROW_ICON_X + 18,
        top + ROW_ICON_TOP + 3,
        glyph,
        Style::Small,
        ink,
    );
}
