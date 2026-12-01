//! help_pane — la Guida in linea di Cifra, dentro il guscio.
//!
//! Non usa HTML Help né file CHM: il pannello è disegnato con GDI, come il
//! resto del cromo. I contenuti sono originali e cambiano con la pagina.

use super::*;

/// Larghezza del pannello; il corpo della pagina resta cliccabile a sinistra.
const PANE_WIDTH: i32 = 320;
/// Fascia del titolo e domanda iniziale.
const HEADER_HEIGHT: i32 = 82;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pane;

impl Shell {
    /// F1 e «Guida in linea»: apre il pannello.
    pub(super) fn open_help(&mut self) {
        self.help = Some(Pane);
    }

    /// Chiude il pannello.
    pub(super) fn close_help(&mut self) {
        self.help = None;
    }

    /// Il pannello segue la pagina senza riaperre finestre esterne.
    pub(super) fn follow_help(&mut self) {
        // Il contenuto è derivato dalla pagina nel disegno: non c'è stato da
        // ricostruire quando si cambia area.
    }
}

/// Fascia e contenuto del pannello, disegnati sopra il corpo della pagina.
pub(super) fn header(shell: &mut Shell, c: &Canvas, client: Rect) {
    if shell.help.is_none() {
        return;
    }
    let pane = help_rect(client);
    c.fill(
        Rect {
            left: pane.left,
            top: pane.top,
            right: pane.right,
            bottom: client.bottom,
        },
        SURFACE,
    );
    c.vline(pane.left, pane.top, client.bottom, BORDER_STRONG);
    c.fill(
        Rect {
            left: pane.left,
            top: pane.top,
            right: pane.right,
            bottom: pane.top + 3,
        },
        ACCENT,
    );
    c.text(
        pane.left + 14,
        pane.top + 12,
        "Guida di Cifra",
        Style::Bold,
        INK,
    );
    c.text(
        pane.left + 14,
        pane.top + 38,
        "Come si desidera procedere?",
        Style::Bold,
        MUTED,
    );

    let close = Rect {
        left: pane.right - 26,
        top: pane.top + 8,
        right: pane.right - 10,
        bottom: pane.top + 24,
    };
    Canvas::new(c.hdc(), shell.fonts).ellipse(close, SURFACE_MUTED);
    c.text_center(
        close.left,
        close.right,
        close.top + 1,
        "×",
        Style::Bold,
        MUTED,
    );
    shell.hits.add(
        close.left,
        close.top,
        close.right,
        close.bottom,
        Act::HelpClose,
    );

    let (title, lines) = content(shell.page);
    let mut y = pane.top + HEADER_HEIGHT + 8;
    c.text(pane.left + 14, y, title, Style::Bold, ACCENT_DARK);
    y += 22;
    for line in lines {
        c.text(pane.left + 14, y, line, Style::Small, INK_SOFT);
        y += 16;
    }

    y += 10;
    c.hline(pane.left + 14, pane.right - 14, y, RULE);
    y += 12;
    for (label, act) in links(shell.page) {
        c.text(pane.left + 14, y, label, Style::Body, ACCENT_DARK);
        shell
            .hits
            .add(pane.left + 10, y - 3, pane.right - 8, y + 14, act);
        y += 23;
    }
}

fn help_rect(client: Rect) -> Rect {
    Rect {
        left: (client.right - PANE_WIDTH).max(SIDEBAR_WIDTH),
        top: HEADER_BAND_BOTTOM,
        right: client.right,
        bottom: client.bottom,
    }
}

fn content(page: Page) -> (&'static str, &'static [&'static str]) {
    match page {
        Page::Home => (
            "Panoramica",
            &[
                "Saldi, attività e scadenze in un colpo",
                "d'occhio. Il rail a sinistra cambia area;",
                "le card mostrano i dati dell'archivio.",
                "Usa «Base», «Completa» o «Personalizzata»",
                "per scegliere quante sezioni vedere.",
            ],
        ),
        Page::Accounts => (
            "Conti",
            &[
                "L'elenco raggruppa i conti per tipo e",
                "mostra saldo e subtotale. Apri un conto",
                "per il registro, oppure scegli «Imposta",
                "conti» per modificare nomi e saldi.",
            ],
        ),
        Page::Register | Page::Transactions => (
            "Registro",
            &[
                "Il registro elenca le operazioni del conto",
                "con data, beneficiario, categoria e importo.",
                "«Nuova operazione» apre il modulo di",
                "inserimento; il filtro riduce l'elenco.",
            ],
        ),
        Page::Scheduled | Page::Calendar => (
            "Pagamenti e depositi",
            &[
                "Le scadenze ricorrenti sono ordinate per",
                "data. Seleziona una riga e registra il",
                "pagamento, oppure rimanda la scadenza.",
                "Il piano di debito usa gli stessi dati.",
            ],
        ),
        Page::Beneficiaries => (
            "Beneficiari",
            &[
                "I nomi scritti sulle operazioni e sulle",
                "scadenze sono raggruppati qui. Scegli una",
                "riga per vedere spese, entrate e ultimo",
                "movimento, poi apri il registro filtrato.",
            ],
        ),
        Page::DebtPlan => (
            "Piano di riduzione del debito",
            &[
                "Il piano somma i saldi negativi dei conti.",
                "«Valanga» ordina per tasso, «neve» per",
                "saldo; per i prestiti usa condizioni e",
                "piano rate già salvati nell'archivio.",
            ],
        ),
        Page::Reports => (
            "Rendiconti e grafici",
            &[
                "Scegli un rendiconto dal catalogo. Le",
                "icone in fondo cambiano vista: elenco,",
                "torta, barre e linee usano gli stessi",
                "importi certificati dei calcoli.",
            ],
        ),
        Page::Budget => (
            "Budget",
            &[
                "Imposta un limite per categoria e mese.",
                "Le barre confrontano speso e previsto;",
                "il budget automatico parte dalle medie",
                "degli ultimi mesi dell'archivio.",
            ],
        ),
        Page::Portfolio | Page::Investments => (
            "Investimenti",
            &[
                "Il portafoglio somma posizioni e valori",
                "di mercato. Aggiorna i prezzi, cambia",
                "quote o raggruppa per conto, tipo e",
                "valuta dalla barra laterale.",
            ],
        ),
        Page::Planning => (
            "Pianificazione",
            &[
                "Gli strumenti di pianificazione stimano",
                "risparmi, obiettivi e debiti nel tempo.",
                "I risultati dipendono dai dati inseriti",
                "e restano salvati nell'archivio locale.",
            ],
        ),
        Page::Scenarios => (
            "Scenari",
            &[
                "Le proiezioni partono dal patrimonio attuale",
                "e dal flusso di cassa degli ultimi mesi.",
                "Prudente, Base e Ottimista sono il minimo,",
                "la media e il massimo dei mesi osservati.",
            ],
        ),
        Page::Loans => (
            "Prestiti",
            &[
                "Qui trovi capitale, interessi e rate dei",
                "prestiti. Il piano di ammortamento usa",
                "la stessa formula del calcolatore e non",
                "modifica le operazioni già registrate.",
            ],
        ),
        Page::Tools => (
            "Strumenti",
            &[
                "Apri archivi .mny, importa o esporta QIF",
                "e CSV, crea backup e ripristina i dati.",
                "Tutto avviene in locale: nessun dato",
                "viene inviato a servizi esterni.",
            ],
        ),
        _ => (
            "Guida",
            &[
                "Cifra è un archivio finanziario locale.",
                "Usa il rail per cambiare area e il menu",
                "? per riaprire questa guida. I calcoli",
                "restano gli stessi dei rendiconti.",
            ],
        ),
    }
}

fn links(page: Page) -> [(&'static str, Act); 3] {
    [
        ("Apri i rendiconti", Act::Go(Page::Reports)),
        ("Vai alla panoramica", Act::Go(Page::Home)),
        (
            match page {
                Page::Tools => "Torna agli strumenti",
                _ => "Torna alla pagina",
            },
            Act::HelpClose,
        ),
    ]
}
