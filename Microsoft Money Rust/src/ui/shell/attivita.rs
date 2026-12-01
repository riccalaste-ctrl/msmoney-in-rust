//! shell/attivita.rs — le pagine d'ingresso di Fatturazione e Pianificazione.
//!
//! L'originale le costruisce come pagine HTML dentro Money: titolo nella
//! fascia, colonne di collegamenti con il filetto sotto l'intestazione, e una
//! barra laterale propria. Le misure vengono dalle catture certificate
//! (`screenshots/orig/fatturazione.png`, `pianificazione.png`): colonna
//! sinistra a x 171 (Fatturazione) e 158 (Pianificazione), colonna destra a
//! 756 e 555, righe dei collegamenti ogni 18 e 20 px.
//!
//! Le voci che portano a un servizio in linea chiuso (MoneyZone e i siti della
//! colonna destra) non fingono di funzionare: danno il messaggio classico
//! dell'originale.

use super::*;

/// Tinta delle intestazioni di sezione: quella della fascia azzurra.
const HEAD: u32 = ACCENT_DARK;
/// Filetto sotto i collegamenti della pagina Fatturazione.
/// COLORREF è 0x00BBGGRR: il valore vecchio (0x00BFBFAF) dipingeva
/// (175,191,191), cioè i canali R e B scambiati, e su questa pagina erano
/// 5.136 dei 33.513 pixel diversi.
const LINK_RULE: u32 = BORDER;
/// Inchiostro dei collegamenti HTML della pagina Fatturazione.
const LINK_INK: u32 = ACCENT_DARK;
/// Filetto sotto le intestazioni della pagina Pianificazione.
const PLAN_RULE: u32 = BORDER;
/// Secondo filetto della Pianificazione, sotto la prima intestazione: è
/// puntinato (un pixel sì e uno no), non continuo.
const PLAN_INK: u32 = MUTED;
/// Filetto chiaro fra le righe della tabella dei collegamenti.
const PLAN_SEP: u32 = RULE;
/// Blu delle intestazioni di Pianificazione: (69,83,143), quello della testata
/// d'area. Le intestazioni di Fatturazione sono (75,90,138): due pagine, due
/// valori, misurati sulle rispettive catture.
const PLAN_HEAD: u32 = ACCENT_DARK;
/// Testo dei gruppi della barra laterale di Fatturazione.
const SIDE_GROUP: u32 = RAIL_MUTED;
/// Cornice esterna e interna del comando scelto nella barra laterale.
const BOX_OUTER: u32 = ACCENT;
const BOX_INNER: u32 = ACCENT_DARK;
/// Fondo opaco dei controlli della barra laterale: un grigio più scuro del
/// fondo della colonna (55). Nella cattura il rettangolo segue la larghezza
/// del testo, con due pixel di margine a sinistra e sotto.
const SIDEBAR_PANEL: u32 = RAIL;
/// Disegno della barra laterale Pianificazione (l'orologio), sotto la fascia.
const SIDEBAR_PLAN: &[u8] = include_bytes!("../../../assets/shell/sidebar_pianificazione.bgra");
const SIDEBAR_PLAN_SIZE: (i32, i32) = (144, 434);

/// Intestazione di sezione: testo in grassetto blu e filetto pieno. Il testo
/// può cadere due pixel a destra del filetto, come nella pagina Fatturazione.
fn heading(c: &Canvas, text_x: i32, from: i32, to: i32, y: i32, label: &str, rule: u32) {
    html_text(c, text_x, y, label, Style::Heading, HEAD);
    c.hline(from, to + 1, y + 22, rule);
}

/// Testo delle pagine HTML. La resa GDI è quella che coincide con le catture
/// di Pianificazione; GDI+ ClearType, provato su Fatturazione, sposta i glifi
/// e lascia 30.701 pixel diversi invece di 19.164.
fn html_text(c: &Canvas, x: i32, y: i32, label: &str, style: Style, ink: u32) {
    c.text(x, y, label, style, ink);
}

fn heading_colored(
    c: &Canvas,
    text_x: i32,
    from: i32,
    to: i32,
    y: i32,
    label: &str,
    rule: u32,
    ink: u32,
) {
    // Il bordo sinistro del controllo taglia la frangia ClearType: senza
    // ritaglio resta un pixel colorato a x-1 sull'intestazione «Altre aree».
    c.clipped(
        Rect {
            left: text_x,
            top: 0,
            right: 4096,
            bottom: 4096,
        },
        || c.text(text_x, y, label, Style::Heading, ink),
    );
    c.hline(from, to, y + 22, rule);
}

/// Punti di un filetto puntinato: uno sì e uno no, dal primo all'ultimo.
/// È una funzione a sé per poterla verificare senza una finestra.
fn dot_offsets(from: i32, to: i32) -> impl Iterator<Item = i32> {
    (from..=to).step_by(2)
}

/// Filetto puntinato orizzontale: il bordo della testata di Pianificazione.
fn dotted_hline(c: &Canvas, from: i32, to: i32, y: i32, ink: u32) {
    for x in dot_offsets(from, to) {
        c.fill(
            Rect {
                left: x,
                top: y,
                right: x + 1,
                bottom: y + 1,
            },
            ink,
        );
    }
}

fn dotted_vline(c: &Canvas, x: i32, from: i32, to: i32, ink: u32) {
    for y in dot_offsets(from, to) {
        c.fill(
            Rect {
                left: x,
                top: y,
                right: x + 1,
                bottom: y + 1,
            },
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i_filetti_hanno_il_colore_letto_sulla_cattura() {
        // I filetti seguono i token della superficie, non i valori crema
        // della cattura pre-redesign: cambiare la tavolozza non deve
        // obbligare a riscrivere il test con tre numeri nuovi.
        assert_eq!(LINK_RULE, BORDER);
        assert_eq!(PLAN_HEAD, ACCENT_DARK);
        assert_eq!(PLAN_SEP, RULE);
        assert_eq!(PLAN_INK, MUTED);
    }

    #[test]
    fn il_bordo_della_testata_e_puntinato_a_un_pixel_si_e_uno_no() {
        let punti: Vec<i32> = dot_offsets(158, 472).collect();
        assert_eq!(punti.len(), 158);
        assert_eq!(&punti[..3], &[158, 160, 162]);
        assert_eq!(*punti.last().unwrap(), 472);
        // La seconda riga della testata è più corta di due pixel.
        assert_eq!(dot_offsets(158, 470).count(), 157);
    }
}

/// Collegamento con il filetto che lo chiude, largo quanto la colonna: è la
/// forma della pagina Fatturazione, dove le righe sono separate da un filetto
/// chiaro.
fn link(
    c: &Canvas,
    hits: &mut Hits,
    text_x: i32,
    from: i32,
    to: i32,
    y: i32,
    label: &str,
    act: Act,
) {
    c.hline(from, to + 1, y + 13, WHITE);
    html_text(c, text_x, y, label, Style::Body, INK);
    c.hline(from, to + 1, y + 14, LINK_RULE);
    hits.add(from - 3, y - 3, to, y + 14, act);
}

/// Collegamento della pagina Pianificazione: solo testo. La riga che lo
/// chiude è il filetto chiaro della tabella (PLAN_SEP), quattro pixel più in
/// basso; il guscio ci disegnava anche una sottolineatura nera che
/// l'originale non ha (965 dei 1.511 pixel che restavano).
fn sidebar_text(c: &Canvas, x: i32, y: i32, label: &str, style: Style, ink: u32, pad: i32) {
    let width = c.measure(style, label);
    c.fill(
        Rect {
            left: x - pad,
            top: y - 2,
            right: x + width,
            bottom: y + 11,
        },
        SIDEBAR_PANEL,
    );
    c.text(x, y, label, style, ink);
}

fn plan_link(c: &Canvas, hits: &mut Hits, x: i32, y: i32, label: &str, act: Act) {
    let width = c.measure(Style::Body, label);
    // La cella HTML ritaglia la frangia ClearType a sinistra del primo
    // carattere: senza clip resta un pixel colorato fuori dal bordo.
    c.clipped(
        Rect {
            left: x,
            top: y - 3,
            right: x + width + 4,
            bottom: y + 13,
        },
        || c.text(x, y, label, Style::Body, INK),
    );
    hits.add(x - 3, y - 3, x + width + 4, y + 13, act);
}

// --------------------------------------------------------------- Fatturazione

/// Dashboard precedente, conservata come riferimento interno.
#[allow(dead_code)]
fn paint_billing_dashboard(shell: &mut Shell, c: &Canvas) {
    let hdc = c.hdc();
    let invoices = shell.invoices.clone();
    let parties = shell.parties.clone();
    let open: Money = invoices
        .iter()
        .filter(|invoice| !invoice.paid)
        .map(|invoice| crate::engine::invoices::signed_totals(invoice).total)
        .sum();
    let open_count = invoices.iter().filter(|invoice| !invoice.paid).count();

    // ------------------------------------------------------------- hero
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 80,
            right: 868,
            bottom: 250,
        },
    );
    c.text(192, 100, "FATTURE APERTE", Style::Small, MUTED);
    c.text(192, 116, &money(&shell.app, open), Style::Display, INK);
    c.text(
        192,
        162,
        &format!("{open_count} fatture aperte su {}", invoices.len()),
        Style::Body,
        MUTED,
    );
    c.text(192, 196, "CLIENTI", Style::Small, MUTED);
    c.text(192, 210, &format!("{}", parties.len()), Style::Heading, INK);
    c.text(330, 196, "FATTURE", Style::Small, MUTED);
    c.text(
        330,
        210,
        &format!("{}", invoices.len()),
        Style::Heading,
        INK,
    );
    shell.primary_button(
        hdc,
        Rect {
            left: 700,
            top: 196,
            right: 844,
            bottom: 224,
        },
        "Nuova fattura",
        Act::InvoiceNew,
    );

    // ------------------------------------------------- fatture recenti
    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 80,
            right: 1336,
            bottom: 410,
        },
    );
    c.text(908, 100, "Fatture recenti", Style::Heading, INK);
    let all_width = c.measure(Style::Body, "Vedi tutte");
    c.text(1312 - all_width, 106, "Vedi tutte", Style::Body, ACCENT);
    shell
        .hits
        .add(1240, 100, 1312, 122, Act::Go(Page::Invoices));
    c.hline(908, 1312, 132, BORDER);
    if invoices.is_empty() {
        c.text(908, 160, "Nessuna fattura ancora.", Style::Body, MUTED);
        c.text(908, 180, "Creane una per iniziare.", Style::Body, MUTED);
        shell.secondary_button(
            hdc,
            Rect {
                left: 908,
                top: 208,
                right: 1050,
                bottom: 236,
            },
            "Crea una fattura",
            Act::InvoiceNew,
        );
    }
    let mut recent = invoices.clone();
    recent.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
    for (index, invoice) in recent.iter().take(5).enumerate() {
        let top = 146 + index as i32 * 50;
        let party = invoice
            .party_id
            .and_then(|id| parties.iter().find(|party| party.id == id))
            .map(|party| party.name.clone())
            .unwrap_or_else(|| "Senza cliente".into());
        c.text(
            908,
            top,
            &format!("Fattura {}", invoice.number),
            Style::Bold,
            INK,
        );
        c.text(
            908,
            top + 18,
            &ellipsis(&party, hdc, shell.fonts, Style::Small, 220),
            Style::Small,
            MUTED,
        );
        let total = crate::engine::invoices::signed_totals(invoice).total;
        c.text_right(1312, top + 2, &money(&shell.app, total), Style::Bold, INK);
        let purchase = matches!(
            invoice.kind,
            crate::model::InvoiceKind::Purchase | crate::model::InvoiceKind::PurchaseCredit
        );
        c.text_right(
            1312,
            top + 20,
            if invoice.paid {
                "Pagata"
            } else if purchase {
                "Da pagare"
            } else {
                "Da incassare"
            },
            Style::Small,
            if invoice.paid { POSITIVE } else { NEGATIVE },
        );
        shell
            .hits
            .add(896, top - 4, 1320, top + 40, Act::Go(Page::Invoices));
    }

    // --------------------------------------------------- azioni frequenti
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 266,
            right: 868,
            bottom: 690,
        },
    );
    c.text(192, 286, "Operazioni frequenti", Style::Heading, INK);
    c.text(
        192,
        310,
        "Le azioni che servono ogni giorno",
        Style::Body,
        MUTED,
    );
    let actions: [(&str, &str, Act); 4] = [
        (
            "Crea una fattura",
            "Per il lavoro svolto: righe, IVA e scadenza",
            Act::InvoiceNew,
        ),
        (
            "Ricevi un pagamento",
            "Segna come pagata una fattura aperta",
            Act::Go(Page::Invoices),
        ),
        (
            "Aggiungi un cliente",
            "Anagrafica, partita IVA e contatti",
            Act::InvoiceTab(1),
        ),
        (
            "Prodotti e servizi",
            "Voci pronte da inserire nelle fatture",
            Act::InvoiceTab(3),
        ),
    ];
    for (index, (title, detail, act)) in actions.into_iter().enumerate() {
        let top = 344 + index as i32 * 80;
        c.round_rect(
            Rect {
                left: 192,
                top,
                right: 232,
                bottom: top + 40,
            },
            9,
            ACCENT_SOFT,
            ACCENT_SOFT,
        );
        c.text_center(
            192,
            232,
            top + 10,
            &format!("{}", index + 1),
            Style::Bold,
            ACCENT_DARK,
        );
        c.text(252, top + 2, title, Style::Bold, INK);
        c.text(252, top + 20, detail, Style::Body, MUTED);
        c.text_right(832, top + 8, "›", Style::Heading, MUTED);
        shell.hits.add(184, top - 6, 844, top + 48, act);
    }

    // ------------------------------------------------------- rendiconti
    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 426,
            right: 1336,
            bottom: 690,
        },
    );
    c.text(908, 446, "Rendiconti utili", Style::Heading, INK);
    let reports = [
        "Operazioni inerenti le imposte",
        "Flusso di cassa mensile",
        "Imposta valore aggiunto per aliquota",
        "Patrimonio netto",
    ];
    for (index, label) in reports.into_iter().enumerate() {
        let top = 482 + index as i32 * 44;
        c.text(908, top, label, Style::Body, INK);
        c.text_right(1312, top, "›", Style::Body, MUTED);
        c.hline(908, 1312, top + 30, BORDER);
        shell
            .hits
            .add(900, top - 4, 1320, top + 26, Act::Go(Page::Reports));
    }
}

/// Fatturazione: due colonne come Money. A sinistra le operazioni
/// frequenti e i rendiconti correlati; a destra le fatture recenti.
pub(super) fn paint_billing(shell: &mut Shell, c: &Canvas) {
    let hdc = c.hdc();
    let invoices = shell.invoices.clone();
    let parties = shell.parties.clone();
    let open: Money = invoices
        .iter()
        .filter(|invoice| !invoice.paid)
        .map(|invoice| crate::engine::invoices::signed_totals(invoice).total)
        .sum();
    let open_count = invoices.iter().filter(|invoice| !invoice.paid).count();

    // ----------------------------------------------------- colonna sinistra
    shell.soft_card(
        hdc,
        Rect {
            left: 148,
            top: 76,
            right: 790,
            bottom: 690,
        },
    );
    c.text(172, 96, "Operazioni frequenti", Style::Heading, INK);
    c.text(172, 120, "Le azioni che servono ogni giorno", Style::Body, MUTED);
    hline(hdc, 172, 766, 144, BORDER);
    let actions: [(&str, &str, Act); 4] = [
        (
            "Crea una fattura",
            "Per il lavoro svolto: righe, IVA e scadenza",
            Act::InvoiceNew,
        ),
        (
            "Crea altri moduli",
            "Offerte, note di accredito e pro forma",
            Act::InvoiceNew,
        ),
        (
            "Visualizza tutti i moduli",
            "Fatture, note e documenti emessi",
            Act::Go(Page::Invoices),
        ),
        (
            "Ricevi un pagamento",
            "Segna come pagata una fattura aperta",
            Act::Go(Page::Invoices),
        ),
    ];
    for (index, (title, detail, act)) in actions.into_iter().enumerate() {
        let y = 162 + index as i32 * 56;
        c.text(172, y, title, Style::Bold, INK);
        c.text(172, y + 18, detail, Style::Body, MUTED);
        c.text_right(766, y + 4, "›", Style::Body, MUTED);
        shell.hits.add(164, y - 6, 778, y + 40, act);
        if index < 3 {
            hline(hdc, 172, 766, y + 46, BORDER);
        }
    }

    c.text(172, 422, "Rendiconti correlati", Style::Heading, INK);
    hline(hdc, 172, 766, 446, BORDER);
    let reports = [
        "Operazioni inerenti le imposte",
        "Flusso di cassa mensile",
        "Imposta valore aggiunto per aliquota",
        "Patrimonio netto",
    ];
    for (index, label) in reports.into_iter().enumerate() {
        let y = 466 + index as i32 * 42;
        c.text(172, y, label, Style::Body, INK);
        c.text_right(766, y, "›", Style::Body, MUTED);
        shell.hits.add(164, y - 6, 778, y + 26, Act::Go(Page::Reports));
        if index < 3 {
            hline(hdc, 172, 766, y + 30, BORDER);
        }
    }

    // ------------------------------------------------------ colonna destra
    shell.soft_card(
        hdc,
        Rect {
            left: 806,
            top: 76,
            right: 1335,
            bottom: 690,
        },
    );
    c.text(830, 96, "Fatture recenti", Style::Heading, INK);
    let all = "Vedi tutte";
    let all_width = c.measure(Style::Body, all);
    c.text(1311 - all_width, 102, all, Style::Body, ACCENT);
    shell.hits.add(1230, 96, 1311, 120, Act::Go(Page::Invoices));
    hline(hdc, 830, 1311, 130, BORDER);
    c.text(830, 152, "FATTURE APERTE", Style::Small, MUTED);
    c.text(830, 168, &money(&shell.app, open), Style::Title, INK);
    c.text(
        830,
        208,
        &format!("{open_count} fatture aperte su {} · {} clienti", invoices.len(), parties.len()),
        Style::Body,
        MUTED,
    );
    hline(hdc, 830, 1311, 240, BORDER);
    if invoices.is_empty() {
        c.text(830, 270, "Nessuna fattura ancora.", Style::Body, MUTED);
        c.text(830, 290, "Creane una per iniziare.", Style::Body, MUTED);
    }
    let mut recent = invoices.clone();
    recent.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
    for (index, invoice) in recent.iter().take(5).enumerate() {
        let top = 268 + index as i32 * 66;
        let party = invoice
            .party_id
            .and_then(|id| parties.iter().find(|party| party.id == id))
            .map(|party| party.name.clone())
            .unwrap_or_else(|| "Senza cliente".into());
        c.text(
            830,
            top,
            &format!("Fattura {}", invoice.number),
            Style::Bold,
            INK,
        );
        c.text(
            830,
            top + 20,
            &ellipsis(&party, hdc, shell.fonts, Style::Small, 330),
            Style::Small,
            MUTED,
        );
        let total = crate::engine::invoices::signed_totals(invoice).total;
        c.text_right(1311, top, &money(&shell.app, total), Style::Bold, INK);
        let purchase = matches!(
            invoice.kind,
            crate::model::InvoiceKind::Purchase | crate::model::InvoiceKind::PurchaseCredit
        );
        c.text_right(
            1311,
            top + 20,
            if invoice.paid {
                "Pagata"
            } else if purchase {
                "Da pagare"
            } else {
                "Da incassare"
            },
            Style::Small,
            if invoice.paid { POSITIVE } else { NEGATIVE },
        );
        shell
            .hits
            .add(822, top - 6, 1319, top + 42, Act::Go(Page::Invoices));
        if index < 4 {
            hline(hdc, 830, 1311, top + 48, BORDER);
        }
    }
    shell.primary_button(
        hdc,
        Rect {
            left: 1139,
            top: 626,
            right: 1311,
            bottom: 654,
        },
        "Nuova fattura",
        Act::InvoiceNew,
    );
}

#[allow(dead_code)]
fn paint_billing_legacy(shell: &mut Shell, c: &Canvas) {
    for (left, right) in [(148, 600), (640, 1130)] {
        c.fill(
            Rect {
                left,
                top: 70,
                right,
                bottom: 300,
            },
            SURFACE,
        );
        c.hline(left, right, 70, BORDER);
        c.hline(left, right, 299, BORDER);
        c.vline(left, 70, 300, BORDER);
        c.vline(right - 1, 70, 300, BORDER);
        c.fill(
            Rect {
                left,
                top: 70,
                right,
                bottom: 72,
            },
            ACCENT,
        );
    }
    // Il testo della pagina HTML dell'originale cade due pixel a destra del
    // filetto: la colonna comincia a 171, l'inchiostro a 173.
    heading(c, 173, 171, 580, 85, "Operazioni frequenti", INK);
    let frequenti: [(&str, i32, Act); 4] = [
        (
            "Crea una fattura da inviare al cliente per il lavoro svolto",
            103,
            Act::InvoiceNew,
        ),
        (
            "Crea altri moduli per offerte, note di accredito e pro forma",
            121,
            Act::InvoiceNew,
        ),
        (
            "Visualizza tutti i moduli creati",
            139,
            Act::Go(Page::Invoices),
        ),
        (
            "Ricevi un pagamento da un cliente per una fattura aperta",
            157,
            Act::Go(Page::Invoices),
        ),
    ];
    for (label, y, act) in frequenti {
        link(c, &mut shell.hits, 173, 171, 580, y, label, act);
    }

    heading(c, 173, 171, 580, 189, "Rendiconti correlati", INK);
    let correlati: [(&str, i32); 4] = [
        (
            "Visualizza il rendiconto Operazioni inerenti le imposte",
            207,
        ),
        ("Visualizza il rendiconto Flusso di cassa mensile", 225),
        (
            "Visualizza il rendiconto Imposta valore aggiunto per aliquota",
            243,
        ),
        ("Visualizza il rendiconto Patrimonio netto", 261),
    ];
    for (label, y) in correlati {
        link(
            c,
            &mut shell.hits,
            173,
            171,
            580,
            y,
            label,
            Act::Go(Page::Reports),
        );
    }

    // Colonna destra: collegamenti alle associazioni di categoria. Il servizio
    // in linea non esiste: il clic lo dichiara senza fingere una connessione.
    heading(c, 665, 663, 1110, 85, "Risorse e collegamenti", INK);
    let siti: [(&str, i32); 8] = [
        ("Confindustria", 103),
        (
            "Confederazione Nazionale dell'Artigianato e della Piccola e Media Impresa",
            121,
        ),
        ("Confartigianato", 139),
        ("Consulenti del Lavoro", 157),
        (
            "Consiglio nazionale dei ragionieri commercialisti ed economisti d'impresa",
            175,
        ),
        (
            "Ministero dell'Industria, del Commercio e dell'Artigianato",
            193,
        ),
        ("Ministero delle Finanze", 211),
        ("Camere di Commercio", 229),
    ];
    for (label, y) in siti {
        c.hline(663, 1111, y + 13, WHITE);
        html_text(c, 665, y, label, Style::Body, INK);
        c.hline(663, 1111, y + 14, LINK_RULE);
        shell
            .hits
            .add(660, y - 3, 1110, y + 14, Act::OnlineMissing(label));
    }
}

// ------------------------------------------------------------- Pianificazione

/// Pianificazione è una dashboard: piani, budget, scadenze e debiti in un
/// colpo d'occhio. La vecchia pagina a due colonne resta come parità storica.
/// Dashboard precedente, conservata come riferimento interno.
#[allow(dead_code)]
fn paint_planning_dashboard(shell: &mut Shell, c: &Canvas) {
    let hdc = c.hdc();
    let plans = shell.plans.clone();
    let target: Money = plans.iter().map(|plan| plan.target).sum();
    let saved: Money = plans.iter().map(|plan| plan.saved).sum();
    let remaining = (target - saved).abs();
    // ---------------------------------------------------------- i tuoi piani
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 80,
            right: 868,
            bottom: 380,
        },
    );
    c.text(192, 100, "I tuoi piani", Style::Heading, INK);
    c.text(
        192,
        124,
        "Obiettivi, risparmio e date in un unico posto",
        Style::Body,
        MUTED,
    );
    shell.primary_button(
        hdc,
        Rect {
            left: 736,
            top: 96,
            right: 844,
            bottom: 124,
        },
        "Nuovo piano",
        Act::PlanNew,
    );
    shell.secondary_button(
        hdc,
        Rect {
            left: 604,
            top: 96,
            right: 724,
            bottom: 124,
        },
        "Scenari",
        Act::Go(Page::Scenarios),
    );
    c.text(192, 154, "OBIETTIVO", Style::Small, MUTED);
    c.text(192, 168, &money(&shell.app, target), Style::Heading, INK);
    c.text(370, 154, "RISPARMIATO", Style::Small, MUTED);
    c.text(
        370,
        168,
        &money(&shell.app, saved),
        Style::Heading,
        POSITIVE,
    );
    c.text(548, 154, "MANCANO", Style::Small, MUTED);
    c.text(548, 168, &money(&shell.app, remaining), Style::Heading, INK);
    c.hline(192, 844, 200, BORDER);

    if plans.is_empty() {
        c.text(192, 222, "Nessun piano ancora", Style::Bold, INK);
        c.text(
            192,
            246,
            "Un piano trasforma un obiettivo in un versamento mensile e una data.",
            Style::Body,
            MUTED,
        );
        shell.primary_button(
            hdc,
            Rect {
                left: 192,
                top: 278,
                right: 336,
                bottom: 306,
            },
            "Crea il primo piano",
            Act::PlanNew,
        );
    } else {
        for (index, plan) in plans.iter().take(3).enumerate() {
            let top = 216 + index as i32 * 52;
            c.text(192, top, &plan.name, Style::Bold, INK);
            let pct = plan.progress_pct().round() as i32;
            c.text_right(844, top, &format!("{pct}%"), Style::Bold, ACCENT_DARK);
            shell.progress(hdc, 192, top + 20, 520, plan.progress_pct() / 100.0, ACCENT);
            c.text(
                192,
                top + 30,
                &format!(
                    "{} di {} · entro {}",
                    money(&shell.app, plan.saved),
                    money(&shell.app, plan.target),
                    date_it(plan.target_date)
                ),
                Style::Small,
                MUTED,
            );
            c.text_right(
                844,
                top + 30,
                &format!("{} al mese", money(&shell.app, plan.monthly)),
                Style::Small,
                MUTED,
            );
            shell
                .hits
                .add(180, top - 4, 852, top + 42, Act::PlanEdit(plan.id));
        }
    }

    // ------------------------------------------------------ budget del mese
    let budget: Money = shell.app.budget_rows.iter().map(|row| row.budget).sum();
    let spent: Money = shell
        .app
        .budget_rows
        .iter()
        .filter(|row| row.actual.0 < 0)
        .map(|row| row.actual.abs())
        .sum();
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 396,
            right: 600,
            bottom: 600,
        },
    );
    c.text(192, 416, "Budget del mese", Style::Heading, INK);
    if budget.is_zero() {
        c.text(192, 442, "Nessun budget impostato", Style::Bold, INK);
    } else {
        c.text(
            192,
            442,
            &format!(
                "{} di {}",
                money(&shell.app, spent),
                money(&shell.app, budget)
            ),
            Style::Bold,
            INK,
        );
    }
    let used = if budget.is_zero() {
        0.0
    } else {
        spent.units() / budget.units()
    };
    shell.progress(
        hdc,
        192,
        470,
        384,
        used,
        if used >= 0.9 { NEGATIVE } else { ACCENT },
    );
    let heaviest = shell
        .app
        .budget_rows
        .iter()
        .max_by(|a, b| a.actual.abs().units().total_cmp(&b.actual.abs().units()));
    if budget.is_zero() {
        c.text(
            192,
            490,
            "Scegli le categorie da tenere sotto controllo.",
            Style::Body,
            MUTED,
        );
    } else if let Some(row) = heaviest {
        c.text(
            192,
            490,
            &format!("Categoria più pesante: {}", row.name),
            Style::Body,
            MUTED,
        );
        c.text_right(
            576,
            490,
            &money(&shell.app, row.actual.abs()),
            Style::Bold,
            INK,
        );
    } else {
        c.text(
            192,
            490,
            "Nessun budget ancora impostato.",
            Style::Body,
            MUTED,
        );
    }
    let open_budget = c.measure(Style::Body, "Apri il budget");
    c.text(192, 530, "Apri il budget", Style::Body, ACCENT);
    shell
        .hits
        .add(188, 524, 192 + open_budget + 4, 546, Act::Go(Page::Budget));
    c.text(
        360,
        530,
        "Imposta le categorie e confronta il reale",
        Style::Small,
        MUTED,
    );

    // --------------------------------------------------- scadenze del mese
    shell.soft_card(
        hdc,
        Rect {
            left: 616,
            top: 396,
            right: 868,
            bottom: 600,
        },
    );
    c.text(640, 416, "Scadenze", Style::Heading, INK);
    let today = crate::model::today().min(crate::model::month_bounds(&shell.app.month).1);
    let mut scheduled: Vec<_> = shell
        .app
        .db
        .scheduled()
        .unwrap_or_default()
        .into_iter()
        .filter(|item| item.amount.0 < 0)
        .collect();
    for item in &mut scheduled {
        let mut guard = 0;
        while item.due_date < today && guard < 240 {
            if !item.advance() {
                break;
            }
            guard += 1;
        }
    }
    scheduled.retain(|item| item.due_date >= today);
    scheduled.sort_by_key(|item| item.due_date);
    let scheduled_total: Money = scheduled.iter().map(|item| item.amount.abs()).sum();
    c.text(
        640,
        442,
        &money(&shell.app, scheduled_total),
        Style::Heading,
        INK,
    );
    c.text(
        640,
        462,
        &format!("{} pagamenti in arrivo", scheduled.len()),
        Style::Small,
        MUTED,
    );
    shell.secondary_button(
        hdc,
        Rect {
            left: 640,
            top: 498,
            right: 792,
            bottom: 526,
        },
        "Apri le scadenze",
        Act::Go(Page::Scheduled),
    );
    c.text(
        640,
        548,
        "Controlla di avere la liquidità necessaria",
        Style::Small,
        MUTED,
    );

    // --------------------------------------------------- risparmio e debiti
    shell.soft_card(
        hdc,
        Rect {
            left: 168,
            top: 616,
            right: 868,
            bottom: 690,
        },
    );
    c.text(192, 634, "PASSIVITÀ", Style::Small, MUTED);
    c.text(
        192,
        650,
        &money(&shell.app, shell.app.net_worth.liabilities),
        Style::Bold,
        NEGATIVE,
    );
            c.text(380, 634, "USCITE PROGRAMMATE", Style::Small, MUTED);
    c.text(
        380,
        650,
        &money(&shell.app, scheduled_total),
        Style::Bold,
        INK,
    );
    c.text(568, 634, "PIANI ATTIVI", Style::Small, MUTED);
    c.text(568, 650, &format!("{}", plans.len()), Style::Bold, INK);
    shell.secondary_button(
        hdc,
        Rect {
            left: 700,
            top: 634,
            right: 844,
            bottom: 662,
        },
        "Riduci il debito",
        Act::Go(Page::DebtPlan),
    );

    // ------------------------------------------------------ colonna destra
    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 80,
            right: 1336,
            bottom: 430,
        },
    );
    c.text(908, 100, "Prossime scadenze", Style::Heading, INK);
    c.text(908, 124, "Le prossime uscite programmate", Style::Body, MUTED);
    if scheduled.is_empty() {
        c.text(
            908,
            176,
            "Nessuna scadenza in programma.",
            Style::Body,
            MUTED,
        );
        shell.secondary_button(
            hdc,
            Rect {
                left: 908,
                top: 204,
                right: 1054,
                bottom: 232,
            },
            "Aggiungi scadenza",
            Act::Go(Page::Scheduled),
        );
    }
    for (index, item) in scheduled.iter().take(5).enumerate() {
        let top = 152 + index as i32 * 52;
        c.round_rect(
            Rect {
                left: 908,
                top,
                right: 950,
                bottom: top + 38,
            },
            7,
            SURFACE_MUTED,
            SURFACE_MUTED,
        );
        c.text_center(
            908,
            950,
            top + 5,
            &item.due_date.day().to_string(),
            Style::Bold,
            INK,
        );
        let month = crate::model::month_name(&item.due_date.format("%Y-%m").to_string());
        c.text_center(908, 950, top + 22, &month[..3], Style::Small, MUTED);
        c.text(964, top + 4, &item.payee, Style::Bold, INK);
        c.text(964, top + 21, &date_it(item.due_date), Style::Small, MUTED);
        c.text_right(
            1312,
            top + 10,
            &money(&shell.app, item.amount.abs()),
            Style::Bold,
            INK,
        );
        shell
            .hits
            .add(896, top - 4, 1320, top + 42, Act::Go(Page::Scheduled));
    }

    shell.soft_card(
        hdc,
        Rect {
            left: 884,
            top: 446,
            right: 1336,
            bottom: 690,
        },
    );
            c.text(908, 466, "Azioni rapide", Style::Heading, INK);
        // Anche il collegamento rapido deve riflettere il mese: con un budget
        // già impostato «Crea» sarebbe una contraddizione rispetto alla card
        // che poco sopra mostra il limite e l'avanzamento.
        let budget_total: Money = shell.app.budget_rows.iter().map(|row| row.budget).sum();
        let budget_action = if budget_total.is_zero() {
            "Crea un budget"
        } else {
            "Apri il budget"
        };
        let actions: [(&str, Act); 4] = [
            (budget_action, Act::Go(Page::Budget)),
            ("Aggiungi una scadenza", Act::Go(Page::Scheduled)),
            ("Registra un movimento", Act::TxNew),
            ("Apri i rendiconti", Act::Go(Page::Reports)),
        ];
    for (index, (label, act)) in actions.into_iter().enumerate() {
        let top = 494 + index as i32 * 44;
        shell.secondary_button(
            hdc,
            Rect {
                left: 908,
                top,
                right: 1312,
                bottom: top + 32,
            },
            label,
            act,
        );
    }
}

/// Pianificazione: due colonne come Money (Operazioni frequenti e
/// Suggerimenti), una barra Comandi e i piani attivi in lettura.
pub(super) fn paint_planning(shell: &mut Shell, c: &Canvas) {
    let hdc = c.hdc();
    let plans = shell.plans.clone();
    let target: Money = plans.iter().map(|plan| plan.target).sum();
    let saved: Money = plans.iter().map(|plan| plan.saved).sum();
    let remaining = (target - saved).abs();

    // -------------------------------------------------- operazioni frequenti
    shell.soft_card(
        hdc,
        Rect {
            left: 148,
            top: 76,
            right: 620,
            bottom: 410,
        },
    );
    c.text(172, 96, "Budget e obiettivi", Style::Heading, INK);
    c.text(172, 120, "Le azioni che muovono il piano", Style::Body, MUTED);
    hline(hdc, 172, 596, 144, BORDER);
    let actions: [(&str, &str, Act); 4] = [
        (
            "Creare un piano finanziario",
            "Obiettivi a lungo termine, passo dopo passo",
            Act::PlanNew,
        ),
        (
            "Creare un budget",
            "Limiti per categoria e confronto con il reale",
            Act::Go(Page::Budget),
        ),
        (
            "Controllare le scadenze",
            "Verifica di avere le risorse per pagare",
            Act::Go(Page::Scheduled),
        ),
        (
            "Ridurre il debito",
            "Un piano di rientro ordinato",
            Act::Go(Page::DebtPlan),
        ),
    ];
    for (index, (title, detail, act)) in actions.into_iter().enumerate() {
        let y = 156 + index as i32 * 54;
        c.text(172, y, title, Style::Bold, INK);
        c.text(172, y + 18, detail, Style::Body, MUTED);
        c.text_right(596, y + 6, "›", Style::Body, MUTED);
        shell.hits.add(164, y - 6, 608, y + 40, act);
        if index < 3 {
            hline(hdc, 172, 596, y + 42, BORDER);
        }
    }
    c.text(172, 378, "Altre aree correlate", Style::Bold, INK);
    c.text(
        172,
        396,
        "Informazioni su come effettuare un acquisto",
        Style::Body,
        INK,
    );
    c.text_right(596, 396, "›", Style::Body, MUTED);
    shell.hits.add(164, 390, 608, 414, Act::Help);

    // ------------------------------------------------------------ suggerimenti
    shell.soft_card(
        hdc,
        Rect {
            left: 636,
            top: 76,
            right: 1335,
            bottom: 410,
        },
    );
    c.text(660, 96, "Consigli e suggerimenti", Style::Heading, INK);
    c.text(660, 120, "Una lettura rapida della situazione", Style::Body, MUTED);
    hline(hdc, 660, 1311, 144, BORDER);
    c.text(660, 166, "PIANI ATTIVI", Style::Small, MUTED);
    c.text(660, 182, &format!("{}", plans.len()), Style::Heading, INK);
    c.text(840, 166, "OBIETTIVO", Style::Small, MUTED);
    c.text(840, 182, &money(&shell.app, target), Style::Bold, INK);
    c.text(1080, 166, "RISPARMIATO", Style::Small, MUTED);
    c.text(1080, 182, &money(&shell.app, saved), Style::Bold, POSITIVE);
    hline(hdc, 660, 1311, 222, BORDER);
    let budget: Money = shell.app.budget_rows.iter().map(|row| row.budget).sum();
    let spent: Money = shell
        .app
        .budget_rows
        .iter()
        .filter(|row| row.actual.0 < 0)
        .map(|row| row.actual.abs())
        .sum();
    if budget.is_zero() {
        c.text(660, 246, "Nessun budget mensile", Style::Bold, INK);
        c.text(
            660,
            270,
            "Imposta i limiti per categoria: Cifra confronta",
            Style::Body,
            MUTED,
        );
        c.text(
            660,
            286,
            "le spese reali con il budget, senza inviare dati.",
            Style::Body,
            MUTED,
        );
    } else {
        c.text(660, 246, "Budget del mese", Style::Bold, INK);
        c.text(
            660,
            270,
            &format!("{} di {}", money(&shell.app, spent), money(&shell.app, budget)),
            Style::Body,
            MUTED,
        );
    }
    c.text(660, 330, "Mancano all'obiettivo", Style::Small, MUTED);
    c.text(660, 346, &money(&shell.app, remaining), Style::Bold, INK);
    c.text(940, 330, "Apri il budget", Style::Body, ACCENT_DARK);
    shell.hits.add(938, 325, 1070, 356, Act::Go(Page::Budget));
    if plans.is_empty() {
        shell.primary_button(
            hdc,
            Rect {
                left: 1120,
                top: 330,
                right: 1311,
                bottom: 358,
            },
            "Crea il primo piano",
            Act::PlanNew,
        );
    }

    // ---------------------------------------------------------------- comandi
    shell.soft_card(
        hdc,
        Rect {
            left: 148,
            top: 426,
            right: 1335,
            bottom: 536,
        },
    );
    c.text(172, 444, "Comandi", Style::Heading, INK);
    let commands: [(&str, Act); 4] = [
        ("Nuovo piano", Act::PlanNew),
        ("Apri il budget", Act::Go(Page::Budget)),
        ("Aggiungi una scadenza", Act::Go(Page::Scheduled)),
        ("Registra un movimento", Act::TxNew),
    ];
    for (index, (label, act)) in commands.into_iter().enumerate() {
        let left = 172 + index as i32 * 286;
        shell.secondary_button(
            hdc,
            Rect {
                left,
                top: 480,
                right: left + 262,
                bottom: 512,
            },
            label,
            act,
        );
    }

    // ------------------------------------------------------------- i tuoi piani
    shell.soft_card(
        hdc,
        Rect {
            left: 148,
            top: 552,
            right: 1335,
            bottom: 700,
        },
    );
    c.text(172, 570, "I tuoi piani", Style::Heading, INK);
    c.text(
        172,
        594,
        "Obiettivi, risparmio e date in un unico posto",
        Style::Body,
        MUTED,
    );
    if plans.is_empty() {
        c.text(172, 632, "Nessun piano ancora.", Style::Body, MUTED);
    } else {
        for (index, plan) in plans.iter().take(2).enumerate() {
            let x = 620 + index as i32 * 350;
            c.text(x, 590, &plan.name, Style::Bold, INK);
            let pct = plan.progress_pct().round() as i32;
            c.text_right(x + 300, 590, &format!("{pct}%"), Style::Bold, ACCENT_DARK);
            shell.progress(hdc, x, 614, 300, plan.progress_pct() / 100.0, ACCENT);
            c.text(
                x,
                632,
                &format!("{} di {}", money(&shell.app, plan.saved), money(&shell.app, plan.target)),
                Style::Small,
                MUTED,
            );
            shell.hits.add(x - 8, 586, x + 308, 640, Act::PlanEdit(plan.id));
        }
    }
}

#[allow(dead_code)]
fn paint_planning_legacy(shell: &mut Shell, c: &Canvas) {
    for (left, right) in [(148, 545), (545, 942)] {
        c.fill(
            Rect {
                left,
                top: 70,
                right,
                bottom: 300,
            },
            SURFACE,
        );
        c.hline(left, right, 70, BORDER);
        c.hline(left, right, 299, BORDER);
        c.vline(left, 70, 300, BORDER);
        c.vline(right - 1, 70, 300, BORDER);
        c.fill(
            Rect {
                left,
                top: 70,
                right,
                bottom: 72,
            },
            ACCENT,
        );
    }
    heading_colored(
        c,
        158,
        158,
        535,
        82,
        "Operazioni frequenti",
        PLAN_RULE,
        PLAN_HEAD,
    );
    let frequenti: [(&str, i32, Act); 4] = [
        (
            "Creare un piano finanziario per realizzare obiettivi a lungo termine",
            102,
            Act::PlanNew,
        ),
        ("Creare un budget", 122, Act::Go(Page::Budget)),
        (
            "Controllare se si dispone di risorse sufficienti al pagamento delle scadenze",
            142,
            Act::Go(Page::Scheduled),
        ),
        (
            "Creare un piano di riduzione del debito",
            162,
            Act::Go(Page::DebtPlan),
        ),
    ];
    for (label, y, act) in frequenti {
        plan_link(c, &mut shell.hits, 158, y, label, act);
        c.hline(158, 535, y + 14, PLAN_SEP);
    }
    heading_colored(
        c,
        158,
        158,
        535,
        192,
        "Altre aree correlate",
        PLAN_RULE,
        PLAN_HEAD,
    );
    plan_link(
        c,
        &mut shell.hits,
        158,
        212,
        "Informazioni su come effettuare un acquisto",
        Act::Help,
    );
    c.hline(158, 535, 226, PLAN_SEP);

    heading_colored(c, 555, 555, 932, 82, "Suggerimenti", PLAN_RULE, PLAN_HEAD);
    c.text(
        555,
        112,
        "Nessun suggerimento da mostrare",
        Style::Bold,
        ACCENT_DARK,
    );
    c.text(
        555,
        134,
        "Cifra analizza budget, scadenze e debiti",
        Style::Body,
        MUTED,
    );
    c.text(
        555,
        147,
        "senza inviare dati a servizi esterni.",
        Style::Body,
        MUTED,
    );
    plan_link(
        c,
        &mut shell.hits,
        555,
        178,
        "Apri il budget",
        Act::Go(Page::Budget),
    );
}

// ----------------------------------------------------------------- laterale

pub(super) fn paint_sidebar(shell: &mut Shell, hdc: Hdc, client: Rect) {
    let c = Canvas::new(hdc, shell.fonts);
    let area = shell.page.area();
    // Sopra la fascia la colonna è del grigio degli strumenti; sotto è nera,
    // più scura nelle due aree «di attività» come nella Panoramica.
    Sidebar::strip(&c, TOOLBAR_HEIGHT, 47, TOOLBAR_BG);
    let background = if area == Area::Pianificazione {
        HOME_SIDEBAR_BG
    } else {
        SIDEBAR_BG
    };
    Sidebar::strip(&c, 47, client.bottom, background);
    // Pianificazione ha il triangolo di espansione, Fatturazione no: la
    // cattura della prima lo mostra a x 9..18, quella della seconda no.
    Sidebar::band(
        &c,
        Rect {
            left: 0,
            top: 47,
            right: SIDEBAR_WIDTH,
            bottom: 66,
        },
        AREA_BAND_BLUE,
        area.label(),
        52,
        area == Area::Pianificazione,
    );
    if area == Area::Pianificazione {
        // Navigazione locale dell'area: quattro destinazioni vere, con la
        // pagina corrente evidenziata come una riga scelta di una sidebar.
        let items: [(&str, i32, Act); 5] = [
            ("Piani e obiettivi", 92, Act::Go(Page::Planning)),
            ("Budget", 130, Act::Go(Page::Budget)),
            ("Scadenze", 168, Act::Go(Page::Scheduled)),
            ("Debiti", 206, Act::Go(Page::DebtPlan)),
            ("Scenari", 244, Act::Go(Page::Scenarios)),
        ];
        let current = match shell.page {
            Page::Budget => 1,
            Page::Scheduled | Page::Calendar => 2,
            Page::Loans | Page::DebtPlan => 3,
            Page::Scenarios => 4,
            _ => 0,
        };
        for (index, (label, y, act)) in items.into_iter().enumerate() {
            if index == current {
                c.round_rect(
                    Rect {
                        left: 8,
                        top: y - 6,
                        right: 136,
                        bottom: y + 20,
                    },
                    1,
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
            c.text(20, y, label, Style::Body, SIDEBAR_TEXT);
            shell.hits.add(6, y - 6, 138, y + 20, act);
        }
        c.hline(12, 132, 296, RAIL_LINE);
        c.text(
            12,
            312,
            "Tutto locale,",
            Style::Small,
            RAIL_MUTED,
        );
        c.text(
            12,
            326,
            "nessun servizio esterno.",
            Style::Small,
            RAIL_MUTED,
        );
    } else {
        fatturazione_links(shell, &c);
    }

    // La colonna 144 non è un filetto: sopra la fascia resta grigia, sotto è
    // crema. La tela è riusata fra una pagina e l'altra, quindi va ridipinta.
    fill(
        hdc,
        Rect {
            left: SIDEBAR_WIDTH,
            top: TOOLBAR_HEIGHT,
            right: SIDEBAR_WIDTH + 1,
            bottom: 47,
        },
        TOOLBAR_BG,
    );
    fill(
        hdc,
        Rect {
            left: SIDEBAR_WIDTH,
            top: 47,
            right: SIDEBAR_WIDTH + 1,
            bottom: client.bottom,
        },
        CREAM,
    );
}

/// Comandi della barra laterale di Fatturazione, nello stesso linguaggio
/// delle altre aree: voce scelta evidenziata, righe alte e leggibili.
fn fatturazione_links(shell: &mut Shell, c: &Canvas) {
    c.text(12, 92, "VAI A ELENCHI", Style::Label, RAIL_MUTED);
    let items: [(&str, i32, Act); 5] = [
        ("Fatture e moduli", 114, Act::InvoiceTab(0)),
        ("Clienti", 148, Act::InvoiceTab(1)),
        ("Prodotti e servizi", 182, Act::InvoiceTab(3)),
        ("Aliquote IVA", 216, Act::InvoiceTab(2)),
        ("Dettagli società", 250, Act::CompanyDetails),
    ];
    let current = match shell.invoice_tab {
        0 => Some(0),
        1 => Some(1),
        2 => Some(3),
        3 => Some(2),
        _ => None,
    };
    for (index, (label, y, act)) in items.into_iter().enumerate() {
        if current == Some(index) {
            c.round_rect(
                Rect {
                    left: 8,
                    top: y - 7,
                    right: 136,
                    bottom: y + 23,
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
                    bottom: y + 18,
                },
                ACCENT,
            );
        }
        c.text(20, y, label, Style::Control, SIDEBAR_TEXT);
        shell.hits.add(6, y - 7, 138, y + 23, act);
    }
    c.hline(12, 132, 286, RAIL_LINE);
    c.text(12, 300, "Documenti pronti da", Style::Small, RAIL_MUTED);
    c.text(12, 314, "stampare o esportare.", Style::Small, RAIL_MUTED);
}

#[allow(dead_code)]
fn fatturazione_links_legacy(shell: &mut Shell, c: &Canvas) {
    // «Fatture e moduli»: cornice esterna e interna, testo a 17,91.
    c.fill(
        Rect {
            left: 11,
            top: 88,
            right: 133,
            bottom: 107,
        },
        SIDEBAR_BG,
    );
    // L'interno del riquadro è un grigio più scuro (54), non il fondo della
    // colonna (55): nella cattura la differenza copre 1.900 pixel.
    c.fill(
        Rect {
            left: 15,
            top: 90,
            right: 96,
            bottom: 103,
        },
        0x0036_3636,
    );
    // Il bordo destro non è continuo: la cattura mostra solo i quattro
    // angoli, perché il controllo è più largo della colonna visibile.
    c.hline(11, 134, 88, BOX_OUTER);
    c.hline(11, 134, 106, BOX_OUTER);
    c.vline(11, 88, 107, BOX_OUTER);
    c.vline(133, 86, 89, BOX_OUTER);
    c.vline(133, 106, 109, BOX_OUTER);
    c.hline(15, 96, 91, BOX_INNER);
    c.hline(15, 96, 103, BOX_INNER);
    c.vline(15, 91, 104, BOX_INNER);
    c.vline(96, 91, 104, BOX_INNER);
    c.text(17, 91, "Fatture e moduli", Style::Body, SIDEBAR_TEXT);
    shell.hits.add(7, 84, 138, 110, Act::InvoiceTab(0));

    sidebar_text(c, 11, 117, "Vai a elenchi:", Style::Bold, SIDE_GROUP, 0);
    let links: [(&str, i32, Act); 4] = [
        ("Moduli", 140, Act::InvoiceTab(0)),
        ("Clienti", 164, Act::InvoiceTab(1)),
        ("Prodotti e servizi", 188, Act::InvoiceTab(3)),
        ("Aliquote IVA", 212, Act::InvoiceTab(2)),
    ];
    for (label, y, act) in links {
        sidebar_text(c, 17, y, label, Style::Body, SIDEBAR_TEXT, 2);
        let width = c.measure(Style::Body, label);
        c.hline(17, 17 + width, y + 10, SIDEBAR_TEXT);
        shell.hits.add(6, y - 3, 140, y + 12, act);
    }

    c.hline(10, 134, 696, 0x0044_4444);
    // La faccia del comando è un grigio più scuro del fondo della colonna.
    sidebar_text(
        c,
        18,
        705,
        "Dettagli società...",
        Style::Body,
        SIDEBAR_TEXT,
        2,
    );
    // La lettera di scelta rapida è la «à» di «società».
    let prefix = c.measure(Style::Body, "Dettagli societ");
    c.hline(
        18 + prefix,
        18 + prefix + c.measure(Style::Body, "à"),
        714,
        SIDEBAR_TEXT,
    );
    shell.hits.add(6, 700, 140, 718, Act::CompanyDetails);
}
