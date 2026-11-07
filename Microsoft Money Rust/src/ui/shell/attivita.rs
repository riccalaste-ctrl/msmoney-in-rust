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
const HEAD: u32 = 0x008A_5A4B; // (75,90,138)
/// Filetto sotto i collegamenti della pagina Fatturazione.
/// COLORREF è 0x00BBGGRR: il valore vecchio (0x00BFBFAF) dipingeva
/// (175,191,191), cioè i canali R e B scambiati, e su questa pagina erano
/// 5.136 dei 33.513 pixel diversi.
const LINK_RULE: u32 = 0x00AF_BFBF; // (191,191,175)
/// Filetto sotto le intestazioni della pagina Pianificazione.
const PLAN_RULE: u32 = 0x00BD_C9CD; // (205,201,189)
/// Secondo filetto della Pianificazione, sotto la prima intestazione: è
/// puntinato (un pixel sì e uno no), non continuo.
const PLAN_INK: u32 = 0x0070_7070; // (112,112,112)
/// Filetto chiaro fra le righe della tabella dei collegamenti.
const PLAN_SEP: u32 = 0x00EC_EEF0; // (240,238,236)
/// Blu delle intestazioni di Pianificazione: (69,83,143), quello della testata
/// d'area. Le intestazioni di Fatturazione sono (75,90,138): due pagine, due
/// valori, misurati sulle rispettive catture.
const PLAN_HEAD: u32 = 0x008F_5345; // (69,83,143)
/// Testo dei gruppi della barra laterale di Fatturazione.
const SIDE_GROUP: u32 = 0x008E_949E; // (158,148,142)
/// Cornice esterna e interna del comando scelto nella barra laterale.
const BOX_OUTER: u32 = 0x0091_9191; // (145,145,145)
const BOX_INNER: u32 = 0x0070_7070; // (112,112,112)
/// Disegno della barra laterale Pianificazione (l'orologio), sotto la fascia.
const SIDEBAR_PLAN: &[u8] = include_bytes!("../../../assets/shell/sidebar_pianificazione.bgra");
const SIDEBAR_PLAN_SIZE: (i32, i32) = (144, 434);

/// Intestazione di sezione: testo in grassetto blu e filetto pieno. Il testo
/// può cadere due pixel a destra del filetto, come nella pagina Fatturazione.
fn heading(c: &Canvas, text_x: i32, from: i32, to: i32, y: i32, label: &str, rule: u32) {
    // L'originale lascia bianca la riga sopra il filetto: è il fondo della
    // cella HTML che traspare, e sulla pagina sono 6.086 px. Pianificazione
    // non ce l'ha, quindi il tratto sta qui e non in `heading_colored`.
    // `hline` dipinge `from..to`: l'originale include anche l'ultimo pixel
    // della colonna, quindi il fondo si passa con `to + 1`.
    c.hline(from, to + 1, y + 13, WHITE);
    heading_colored(c, text_x, from, to + 1, y, label, rule, HEAD);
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
    c.text(text_x, y, label, Style::Bold, ink);
    c.hline(from, to, y + 14, rule);
}

/// Punti di un filetto puntinato: uno sì e uno no, dal primo all'ultimo.
/// È una funzione a sé per poterla verificare senza una finestra.
fn dot_offsets(from: i32, to: i32) -> impl Iterator<Item = i32> {
    (from..=to).step_by(2)
}

/// Filetto puntinato orizzontale: il bordo della testata di Pianificazione.
fn dotted_hline(c: &Canvas, from: i32, to: i32, y: i32, ink: u32) {
    for x in dot_offsets(from, to) {
        c.fill(Rect { left: x, top: y, right: x + 1, bottom: y + 1 }, ink);
    }
}

fn dotted_vline(c: &Canvas, x: i32, from: i32, to: i32, ink: u32) {
    for y in dot_offsets(from, to) {
        c.fill(Rect { left: x, top: y, right: x + 1, bottom: y + 1 }, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// I colori sono COLORREF (0x00BBGGRR), non RGB: è l'ordine sbagliato che
    /// aveva dipinto la regola di Fatturazione (175,191,191) invece di
    /// (191,191,175).
    fn rgb(colorref: u32) -> (u8, u8, u8) {
        (
            (colorref & 0xFF) as u8,
            ((colorref >> 8) & 0xFF) as u8,
            ((colorref >> 16) & 0xFF) as u8,
        )
    }

    #[test]
    fn i_filetti_hanno_il_colore_letto_sulla_cattura() {
        assert_eq!(rgb(LINK_RULE), (191, 191, 175));
        assert_eq!(rgb(PLAN_HEAD), (69, 83, 143));
        assert_eq!(rgb(PLAN_SEP), (240, 238, 236));
        assert_eq!(rgb(PLAN_INK), (112, 112, 112));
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
    c.text(text_x, y, label, Style::Body, INK);
    c.hline(from, to + 1, y + 14, LINK_RULE);
    hits.add(from - 3, y - 3, to, y + 14, act);
}

/// Collegamento della pagina Pianificazione: solo testo. La riga che lo
/// chiude è il filetto chiaro della tabella (PLAN_SEP), quattro pixel più in
/// basso; il guscio ci disegnava anche una sottolineatura nera che
/// l'originale non ha (965 dei 1.511 pixel che restavano).
fn plan_link(c: &Canvas, hits: &mut Hits, x: i32, y: i32, label: &str, act: Act) {
    c.text(x, y, label, Style::Body, INK);
    let width = c.measure(Style::Body, label);
    hits.add(x - 3, y - 3, x + width + 4, y + 13, act);
}

// --------------------------------------------------------------- Fatturazione

pub(super) fn paint_billing(shell: &mut Shell, c: &Canvas) {
    // Il testo della pagina HTML dell'originale cade due pixel a destra del
    // filetto: la colonna comincia a 171, l'inchiostro a 173.
    heading(c, 173, 171, 460, 85, "Operazioni frequenti", INK);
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
        ("Visualizza tutti i moduli creati", 139, Act::Go(Page::Invoices)),
        (
            "Ricevi un pagamento da un cliente per una fattura aperta",
            157,
            Act::Go(Page::Invoices),
        ),
    ];
    for (label, y, act) in frequenti {
        link(c, &mut shell.hits, 173, 171, 460, y, label, act);
    }

    heading(c, 173, 171, 460, 189, "Rendiconti correlati", INK);
    let correlati: [(&str, i32); 4] = [
        ("Visualizza il rendiconto Operazioni inerenti le imposte", 207),
        ("Visualizza il rendiconto Flusso di cassa mensile", 225),
        (
            "Visualizza il rendiconto Imposta valore aggiunto per aliquota",
            243,
        ),
        ("Visualizza il rendiconto Patrimonio netto", 261),
    ];
    for (label, y) in correlati {
        link(c, &mut shell.hits, 173, 171, 460, y, label, Act::Go(Page::Reports));
    }

    // Colonna destra: i siti delle associazioni di categoria. Sono indirizzi
    // del 1999 e il servizio non esiste più: il clic dà il messaggio classico.
    heading(
        c,
        758,
        756,
        1109,
        85,
        "Siti su Internet con informazioni utili",
        INK,
    );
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
        c.hline(756, 1110, y + 13, WHITE);
        c.text(758, y, label, Style::Body, INK);
        c.hline(756, 1110, y + 14, LINK_RULE);
        shell
            .hits
            .add(753, y - 3, 1109, y + 14, Act::OnlineMissing(label));
    }
}

// ------------------------------------------------------------- Pianificazione

pub(super) fn paint_planning(shell: &mut Shell, c: &Canvas) {
    heading_colored(c, 158, 158, 534, 82, "Operazioni frequenti", PLAN_RULE, PLAN_HEAD);
    // La testata della tabella dei collegamenti ha un bordo puntinato su tre
    // lati, misurato sulla cattura: x 158..472 a y=100, x 158..470 a y=112 e
    // la colonna sinistra fra le due righe.
    dotted_hline(c, 158, 472, 100, PLAN_INK);
    dotted_hline(c, 158, 470, 112, PLAN_INK);
    dotted_vline(c, 158, 100, 112, PLAN_INK);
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
            Act::Go(Page::Loans),
        ),
    ];
    for (label, y, act) in frequenti {
        plan_link(c, &mut shell.hits, 158, y, label, act);
        c.hline(158, 534, y + 14, PLAN_SEP);
    }

    heading_colored(c, 158, 158, 534, 192, "Altre aree correlate", PLAN_RULE, PLAN_HEAD);
    plan_link(
        c,
        &mut shell.hits,
        158,
        212,
        "Informazioni su come effettuare un acquisto",
        Act::Help,
    );
    c.hline(158, 534, 226, PLAN_SEP);

    heading_colored(c, 555, 555, 931, 82, "I tuoi piani finanziari", PLAN_RULE, PLAN_HEAD);
    let mut y = 104;
    for plan in shell.plans.clone() {
        if y + 36 > 300 {
            break;
        }
        plan_link(c, &mut shell.hits, 555, y, &plan.name, Act::PlanEdit(plan.id));
        shell.hits.add(844, y - 3, 931, y + 13, Act::PlanDelete(plan.id));
        c.text_right(931, y, "Elimina", Style::Small, RED);
        let detail = format!(
            "{} su {} · {} al mese · previsto {}",
            money(&shell.app, plan.saved),
            money(&shell.app, plan.target),
            money(&shell.app, plan.monthly),
            plan.projected_date(chrono::Local::now().date_naive())
                .map(date_it)
                .unwrap_or_else(|| "n/d".into())
        );
        c.text(555, y + 15, &detail, Style::Small, MUTED);
        c.hline(555, 931, y + 29, PLAN_SEP);
        y += 34;
    }
    if shell.plans.is_empty() {
        c.text(555, 108, "Nessun piano: creare un obiettivo con il collegamento a sinistra.", Style::Small, MUTED);
    }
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
        Rect { left: 0, top: 47, right: SIDEBAR_WIDTH, bottom: 66 },
        AREA_BAND_BLUE,
        area.label(),
        52,
        area == Area::Pianificazione,
    );
    if area == Area::Pianificazione {
        // L'orologio dell'area: pittura presa dalla cattura, dalla riga sotto
        // la fascia in giù.
        if client.bottom > 66 {
            blit(hdc, 0, 66, SIDEBAR_PLAN_SIZE, SIDEBAR_PLAN);
        }
    } else {
        fatturazione_links(shell, &c);
    }

    // La colonna 144 non è un filetto: sopra la fascia resta grigia, sotto è
    // crema. La tela è riusata fra una pagina e l'altra, quindi va ridipinta.
    fill(
        hdc,
        Rect { left: SIDEBAR_WIDTH, top: TOOLBAR_HEIGHT, right: SIDEBAR_WIDTH + 1, bottom: 47 },
        TOOLBAR_BG,
    );
    fill(
        hdc,
        Rect { left: SIDEBAR_WIDTH, top: 47, right: SIDEBAR_WIDTH + 1, bottom: client.bottom },
        CREAM,
    );
}

/// Comandi della barra laterale di Fatturazione: il comando scelto in una
/// cornice doppia, il gruppo «Vai a elenchi:» e i quattro elenchi.
fn fatturazione_links(shell: &mut Shell, c: &Canvas) {
    // «Fatture e moduli»: cornice esterna e interna, testo a 17,91.
    c.fill(
        Rect { left: 11, top: 88, right: 133, bottom: 107 },
        SIDEBAR_BG,
    );
    c.hline(11, 133, 88, BOX_OUTER);
    c.hline(11, 133, 106, BOX_OUTER);
    c.vline(11, 88, 107, BOX_OUTER);
    c.vline(133, 86, 108, BOX_OUTER);
    c.hline(15, 96, 91, BOX_INNER);
    c.hline(15, 96, 103, BOX_INNER);
    c.vline(15, 91, 104, BOX_INNER);
    c.vline(96, 91, 104, BOX_INNER);
    c.text(17, 91, "Fatture e moduli", Style::Body, SIDEBAR_TEXT);
    shell.hits.add(7, 84, 138, 110, Act::InvoiceTab(0));

    c.text(11, 117, "Vai a elenchi:", Style::Bold, SIDE_GROUP);
    let links: [(&str, i32, Act); 4] = [
        ("Moduli", 140, Act::InvoiceTab(0)),
        ("Clienti", 164, Act::InvoiceTab(1)),
        ("Prodotti e servizi", 188, Act::InvoiceTab(3)),
        ("Aliquote IVA", 212, Act::InvoiceTab(2)),
    ];
    for (label, y, act) in links {
        c.text(17, y, label, Style::Body, SIDEBAR_TEXT);
        let width = c.measure(Style::Body, label);
        c.hline(17, 17 + width, y + 10, SIDEBAR_TEXT);
        shell.hits.add(6, y - 3, 140, y + 12, act);
    }

    c.hline(10, 134, 696, 0x0044_4444);
    c.text(18, 705, "Dettagli società...", Style::Body, SIDEBAR_TEXT);
    // La lettera di scelta rapida è la «à» di «società».
    let prefix = c.measure(Style::Body, "Dettagli societ");
    c.hline(18 + prefix, 18 + prefix + c.measure(Style::Body, "à"), 714, SIDEBAR_TEXT);
    shell.hits.add(6, 700, 140, 718, Act::CompanyDetails);
}
