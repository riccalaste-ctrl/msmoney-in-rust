//! rendiconti/mensile.rs — la pagina di un «Rendiconto mensile».
//!
//! L'originale non è il foglio del conto economico: è una pagina composta da
//! un riepilogo di due mesi, due torte «Spese mensili a confronto» e la
//! classifica delle cinque principali categorie di spesa. Le quote vengono
//! dalla cattura `orig_r_mensile-2026_03_predefinito`: fascia ruggine con
//! «USCITE <mese>», sezioni a 100/350/660, torte di 152 px a (371,427) e
//! (796,427), legende a 592/1017, tabelle su fondo crema.
//!
//! Il corpo scorre sotto la fascia: l'ultima tabella resta raggiungibile con
//! la rotella, come nella pagina HTML dell'originale.

use chrono::Datelike;

use crate::engine::reports::IncomeStatement;
use crate::model::CategoryKind;

use super::*;

/// Fondo crema delle due tabelle HTML.
const TABLE_FILL: u32 = CREAM;
/// Filetto di sezione: (148,148,99), diverso dal grigio delle cornici.
const SECTION_RULE: u32 = 0x0063_9494;
/// Fondo nero della barra laterale dei rendiconti mensili.
const REPORT_SIDEBAR: u32 = 0x0000_0000;

/// Altezza del contenuto: la classifica arriva sotto il bordo della finestra,
/// quindi la pagina deve scorrere di 125 px per mostrarla tutta.
const CONTENT_BOTTOM: i32 = 850;

const MESI: [&str; 12] = [
    "gennaio",
    "febbraio",
    "marzo",
    "aprile",
    "maggio",
    "giugno",
    "luglio",
    "agosto",
    "settembre",
    "ottobre",
    "novembre",
    "dicembre",
];

fn nome_mese(mese: NaiveDate) -> &'static str {
    MESI[(mese.month() - 1) as usize]
}

/// Scorrimento massimo della pagina mensile.
pub(super) fn max_scroll() -> i32 {
    (CONTENT_BOTTOM - 724).max(0)
}

/// Disegna la pagina mensile. Restituisce `false` solo quando la voce non ha
/// un periodo valido, così il chiamante può ripiegare sulla pagina dichiarata.
pub(super) fn paint(
    shell: &mut Shell,
    c: &Canvas,
    voce: usize,
    today: NaiveDate,
    client: Rect,
) -> bool {
    let Some((conto, _dal, _al)) = rendiconto_mensile(&shell.app.db, voce, today) else {
        return false;
    };
    let precedente = rendiconto_mensile(&shell.app.db, voce + 1, today);
    let mese = gruppi::mese(voce, today);
    let mese_precedente = gruppi::mese(voce + 1, today);

    // La pagina originale usa tutta la finestra: la barra laterale è nera e
    // il corpo bianco non ha la barra dei comandi in fondo.
    c.fill(
        Rect {
            left: 0,
            top: 66,
            right: SIDEBAR_WIDTH,
            bottom: client.bottom.max(725),
        },
        REPORT_SIDEBAR,
    );
    for (label, y) in [
        ("Spese", 78),
        ("Patrimonio netto", 108),
        ("Suggerimenti", 137),
        ("Problemi potenziali", 167),
        ("Mese successivo", 198),
    ] {
        c.text(8, y, label, Style::Body, SIDEBAR_TEXT);
    }
    if voce > 0 {
        shell
            .hits
            .add(4, 194, SIDEBAR_WIDTH, 212, Act::ReportSelect(voce - 1));
    }

    let scroll = shell.scroll;
    c.clipped(
        Rect {
            left: SIDEBAR_WIDTH,
            top: 87,
            right: 1350,
            bottom: 725,
        },
        || {
            let y = |at: i32| at - scroll;
            riepilogo(
                c,
                &conto,
                precedente.as_ref().map(|p| &p.0),
                mese,
                mese_precedente,
                y,
            );
            torte(
                c,
                &conto,
                precedente.as_ref().map(|p| &p.0),
                &shell.categories,
                mese,
                mese_precedente,
                y,
            );
            classifica(
                c,
                &conto,
                precedente.as_ref().map(|p| &p.0),
                &shell.categories,
                mese,
                mese_precedente,
                y,
            );
        },
    );

    true
}

/// Sezione «Redditi e spese»: riepilogo dei due mesi su fondo crema.
fn riepilogo(
    c: &Canvas,
    conto: &IncomeStatement,
    precedente: Option<&IncomeStatement>,
    mese: NaiveDate,
    mese_precedente: NaiveDate,
    y: impl Fn(i32) -> i32,
) {
    c.text(166, y(100), "Redditi e spese", Style::DialogHeading, INK);
    c.fill(
        Rect {
            left: 554,
            top: y(125),
            right: 934,
            bottom: y(275),
        },
        TABLE_FILL,
    );

    let prev_income = precedente.map(|p| p.total_income).unwrap_or_default();
    let prev_expense = precedente.map(|p| p.total_expense).unwrap_or_default();
    let prev_net = precedente.map(|p| p.net).unwrap_or_default();

    let header_y = y(139);
    c.text_right(744, header_y, nome_mese(mese_precedente), Style::Bold, NAVY);
    c.text_right(815, header_y, nome_mese(mese), Style::Bold, NAVY);

    for (label, prev, current, row_y) in [
        ("Reddito totale", prev_income, conto.total_income, 168),
        ("Spese totali", prev_expense, conto.total_expense, 183),
    ] {
        c.text(575, y(row_y), label, Style::Bold, INK);
        c.text_right(744, y(row_y), &amount_text(prev), Style::Body, INK);
        c.text_right(815, y(row_y), &amount_text(current), Style::Body, INK);
    }

    c.text(575, y(211), "Risparmi potenziali", Style::Bold, NAVY);
    c.text_right(744, y(211), &amount_text(prev_net), Style::Body, NAVY);
    let net_color = if conto.net.0 < 0 { RED } else { NAVY };
    c.text_right(815, y(211), &amount_text(conto.net), Style::Body, net_color);

    nota(
        c,
        171,
        195,
        y(302),
        &nota_risparmio(precedente, conto, mese),
    );
    nota(
        c,
        171,
        205,
        y(317),
        &nota_reddito(conto, mese_precedente, prev_income),
    );
}

/// Sezione «Spese mensili a confronto»: due torte e le legende.
fn torte(
    c: &Canvas,
    conto: &IncomeStatement,
    precedente: Option<&IncomeStatement>,
    categorie: &[Category],
    mese: NaiveDate,
    mese_precedente: NaiveDate,
    y: impl Fn(i32) -> i32,
) {
    c.hline(144, 1349, y(341), SECTION_RULE);
    c.text(
        166,
        y(350),
        "Spese mensili a confronto",
        Style::DialogHeading,
        INK,
    );
    // Le due torte sono un'unica immagine HTML su fondo crema, non due
    // disegni sul bianco della pagina.
    c.fill(
        Rect {
            left: 319,
            top: y(375),
            right: 1169,
            bottom: y(601),
        },
        TABLE_FILL,
    );
    c.text(341, y(388), nome_mese(mese_precedente), Style::Bold, INK);
    c.text(766, y(388), nome_mese(mese), Style::Bold, INK);

    if let Some(prev) = precedente {
        draw_pie(
            c,
            Rect {
                left: 371,
                top: y(427),
                right: 524,
                bottom: y(580),
            },
            &slices(prev, categorie),
            592,
            y(495),
        );
    }
    draw_pie(
        c,
        Rect {
            left: 796,
            top: y(427),
            right: 949,
            bottom: y(580),
        },
        &slices(conto, categorie),
        1017,
        y(488),
    );

    nota(
        c,
        171,
        194,
        y(627),
        &nota_categoria(conto, precedente, categorie, mese),
    );
    c.hline(144, 1349, y(651), SECTION_RULE);
}

/// Sezione «Le 5 principali categorie di spesa», due colonne sui due mesi.
fn classifica(
    c: &Canvas,
    conto: &IncomeStatement,
    precedente: Option<&IncomeStatement>,
    categorie: &[Category],
    mese: NaiveDate,
    mese_precedente: NaiveDate,
    y: impl Fn(i32) -> i32,
) {
    c.text(
        166,
        y(660),
        "Le 5 principali categorie di spesa",
        Style::DialogHeading,
        INK,
    );
    c.fill(
        Rect {
            left: 171,
            top: y(685),
            right: 1317,
            bottom: y(CONTENT_BOTTOM),
        },
        TABLE_FILL,
    );

    c.text(192, y(704), nome_mese(mese_precedente), Style::Bold, NAVY);
    c.text(765, y(704), nome_mese(mese), Style::Bold, NAVY);
    for (x, label) in [
        (207, "Categoria"),
        (420, "Spesa"),
        (780, "Categoria"),
        (993, "Spesa"),
    ] {
        c.text(x, y(716), label, Style::Bold, INK);
    }

    if let Some(prev) = precedente {
        righe_categorie(c, prev, categorie, 207, 480, &y, 739);
    }
    righe_categorie(c, conto, categorie, 780, 1053, &y, 739);
}

fn righe_categorie(
    c: &Canvas,
    conto: &IncomeStatement,
    categorie: &[Category],
    left: i32,
    right: i32,
    y: impl Fn(i32) -> i32,
    mut row_y: i32,
) {
    for row in conto.expenses.iter().take(5) {
        let testo = etichetta(row, categorie);
        let label = c.shorten(&testo, Style::Body, 250, "...");
        c.text(left, y(row_y), &label, Style::Body, INK);
        c.text_right(right, y(row_y), &amount_text(row.amount), Style::Body, INK);
        row_y += 23;
    }
}

/// Una torta con ombra, spicchi e legenda a destra.
fn draw_pie(c: &Canvas, rect: Rect, slices: &[Slice], legend_x: i32, legend_y: i32) {
    // Un mese senza spese non ha torta: disegnare l'ombra da sola lascerebbe
    // un disco grigio, che l'originale non mostra.
    if slices.is_empty() {
        return;
    }
    c.ellipse(
        Rect {
            left: rect.left + 9,
            top: rect.top + 9,
            right: rect.right + 9,
            bottom: rect.bottom + 9,
        },
        PIE_SHADOW,
    );
    let total: f64 = slices.iter().map(|s| s.value.units()).sum::<f64>().max(1.0);
    let mut angle = -90.0;
    for (index, slice) in slices.iter().enumerate() {
        let sweep = slice.value.units() / total * 360.0;
        c.pie(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            angle,
            angle + sweep,
            CHART_COLORS[index % CHART_COLORS.len()],
        );
        angle += sweep;
    }
    for (index, slice) in slices.iter().enumerate() {
        let y = legend_y + index as i32 * 15;
        c.fill(
            Rect {
                left: legend_x,
                top: y,
                right: legend_x + 10,
                bottom: y + 10,
            },
            CHART_COLORS[index % CHART_COLORS.len()],
        );
        c.text(legend_x + 15, y, &slice.label, Style::Body, INK);
    }
}

/// Le fette delle torte mensili. L'originale chiama per nome le categorie di
/// primo livello («giroconto») e raccoglie le sottocategorie sotto «Altre».
fn slices(conto: &IncomeStatement, categorie: &[Category]) -> Vec<Slice> {
    let mut out: Vec<Slice> = Vec::new();
    for row in &conto.expenses {
        if row.amount.is_zero() {
            continue;
        }
        let label = match row
            .category_id
            .and_then(|id| categorie.iter().find(|c| c.id == id))
        {
            Some(cat) if cat.parent_id.is_none() => match cat.kind {
                CategoryKind::Income => non_assegnato(cat.kind).to_string(),
                _ => non_assegnato(CategoryKind::Expense).to_string(),
            },
            Some(cat) => match cat
                .parent_id
                .and_then(|pid| categorie.iter().find(|p| p.id == pid))
            {
                Some(parent) if parent.parent_id.is_none() => cat.name.clone(),
                _ => "Altre".to_string(),
            },
            None => row.label.clone(),
        };
        match out.iter_mut().find(|s| s.label == label) {
            Some(slice) => slice.value += row.amount,
            None => out.push(Slice {
                label,
                value: row.amount,
            }),
        }
    }
    out.sort_by(|a, b| b.value.cmp(&a.value).then(a.label.cmp(&b.label)));
    out
}

fn nota(c: &Canvas, bullet_x: i32, text_x: i32, text_y: i32, text: &str) {
    if text.is_empty() {
        return;
    }
    c.fill(
        Rect {
            left: bullet_x,
            top: text_y + 2,
            right: bullet_x + 5,
            bottom: text_y + 7,
        },
        INK,
    );
    c.text(text_x, text_y, text, Style::Body, INK);
}

fn nota_risparmio(
    precedente: Option<&IncomeStatement>,
    conto: &IncomeStatement,
    mese: NaiveDate,
) -> String {
    let mese = nome_mese(mese);
    let Some(prev) = precedente else {
        return String::new();
    };
    let prima = if prev.net.0 > 0 {
        format!(
            "Mese precedente è stato risparmiato {} €",
            amount_text(prev.net)
        )
    } else {
        "Mese precedente non è stato risparmiato niente".to_string()
    };
    let dopo = if conto.net.0 > 0 {
        format!(
            "in {mese} sono stati risparmiati {} €.",
            amount_text(conto.net)
        )
    } else {
        format!("in {mese} non è stato risparmiato niente.")
    };
    format!("{prima}; {dopo}")
}

fn nota_reddito(
    conto: &IncomeStatement,
    mese_precedente: NaiveDate,
    reddito_precedente: Money,
) -> String {
    let diff = conto.total_income - reddito_precedente;
    let frase = if diff.0 > 0 {
        format!(
            "Tale importo è superiore di {} € rispetto al mese di {}.",
            amount_text(diff),
            nome_mese(mese_precedente)
        )
    } else if diff.0 < 0 {
        format!(
            "Tale importo è inferiore di {} € rispetto al mese di {}.",
            amount_text(Money::from_cents(diff.0.abs())),
            nome_mese(mese_precedente)
        )
    } else {
        format!(
            "Tale importo è uguale a quello del mese di {}.",
            nome_mese(mese_precedente)
        )
    };
    format!(
        "Il reddito del mese corrente è in totale di {} €. {frase}",
        amount_text(conto.total_income)
    )
}

fn nota_categoria(
    conto: &IncomeStatement,
    precedente: Option<&IncomeStatement>,
    categorie: &[Category],
    mese: NaiveDate,
) -> String {
    let Some(row) = conto.expenses.first() else {
        return String::new();
    };
    let nome = etichetta(row, categorie);
    let Some(prev) = precedente else {
        return format!(
            "Le spese nella categoria {} in {} sono state di {} €.",
            nome,
            nome_mese(mese),
            amount_text(row.amount)
        );
    };
    let prima = prev
        .expenses
        .iter()
        .find(|r| r.category_id == row.category_id)
        .or_else(|| prev.expenses.iter().find(|r| r.label == row.label));
    let Some(prima) = prima else {
        return format!(
            "Le spese nella categoria {} in {} sono state di {} €.",
            nome,
            nome_mese(mese),
            amount_text(row.amount)
        );
    };
    if prima.amount.is_zero() {
        return format!(
            "Le spese nella categoria {} in {} sono state di {} €.",
            nome,
            nome_mese(mese),
            amount_text(row.amount)
        );
    }
    let variazione = ((row.amount.units() / prima.amount.units() - 1.0) * 100.0).round() as i64;
    let verso = if variazione >= 0 {
        format!("sono aumentate del {variazione}%")
    } else {
        format!("sono diminuite del {}%", variazione.abs())
    };
    format!(
        "Le spese nella categoria {} in {} {verso} fino a un totale di {} €.",
        nome,
        nome_mese(mese),
        amount_text(row.amount)
    )
}

/// Il nome che il rendiconto mostra per una riga di categoria: le radici sono
/// le voci «non assegnato», non il nome breve dell'archivio («SPESA»).
fn etichetta(row: &ReportRow, categorie: &[Category]) -> String {
    match row
        .category_id
        .and_then(|id| categorie.iter().find(|c| c.id == id))
    {
        Some(cat) if cat.parent_id.is_none() => non_assegnato(cat.kind).to_string(),
        _ => row.label.clone(),
    }
}
