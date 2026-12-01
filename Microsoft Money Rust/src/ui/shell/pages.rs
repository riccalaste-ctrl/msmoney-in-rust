//! pages — le pagine disegnate direttamente dal guscio e il loro smistamento.
//!
//! `paint` è l'unico punto che sa quale pagina va disegnata; ogni pagina
//! possiede il proprio disegno e i propri rettangoli di clic. Le aree più
//! grandi (Pagamenti, Investimenti, Rendiconti, Fatturazione/Pianificazione)
//! hanno già il loro file accanto a questo modulo.

use super::paint::Canvas;
use super::*;

// ---------------------------------------------------------------- pagine
// `Page` è la pagina a video, `Area` la linguetta che la contiene: sono il
// vocabolario con cui il guscio naviga, quindi vivono qui accanto a `paint`.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(super) enum Page {
    Home,
    Accounts,
    Register,
    Scheduled,
    /// Calendario mensile delle scadenze: vista distinta dall'elenco.
    Calendar,
    /// Rubrica dei beneficiari ricavata dalle operazioni e dalle scadenze.
    Beneficiaries,
    /// Piano aggregato per uscire dai debiti.
    DebtPlan,
    Transactions,
    Categories,
    Budget,
    Portfolio,
    Investments,
    Loans,
    /// Pagina d'ingresso dell'area Fatturazione (quella dell'originale).
    Billing,
    /// Pagina d'ingresso dell'area Pianificazione.
    Planning,
    /// Proiezioni del patrimonio a partire dal flusso di cassa reale.
    Scenarios,
    /// Gestione delle fatture: si apre dalla barra laterale di Fatturazione.
    Invoices,
    Reports,
    Tools,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Area {
    Home,
    Conti,
    Pagamenti,
    Investimenti,
    Fatturazione,
    Pianificazione,
    Rendiconti,
    Altro,
}

impl Area {
    pub(super) fn rgb(self) -> u32 {
        match self {
            Area::Home => AREA_HOME,
            Area::Conti => AREA_CONTI,
            Area::Pagamenti => AREA_PAGAMENTI,
            Area::Investimenti => AREA_INVESTIMENTI,
            Area::Fatturazione | Area::Pianificazione => AREA_ATTIVITA,
            Area::Rendiconti => AREA_RENDICONTI,
            Area::Altro => AREA_ALTRO,
        }
    }

    pub(super) fn home(self) -> Page {
        match self {
            Area::Home => Page::Home,
            Area::Conti => Page::Accounts,
            Area::Pagamenti => Page::Scheduled,
            Area::Investimenti => Page::Investments,
            Area::Fatturazione => Page::Billing,
            Area::Pianificazione => Page::Planning,
            Area::Rendiconti => Page::Reports,
            Area::Altro => Page::Loans,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Area::Home => "Panoramica",
            Area::Conti => "Conti",
            Area::Pagamenti => "Pagamenti",
            Area::Investimenti => "Investimenti",
            Area::Fatturazione => "Fatturazione",
            Area::Pianificazione => "Pianificazione",
            Area::Rendiconti => "Rendiconti",
            Area::Altro => "Altro",
        }
    }
}

impl Page {
    pub(super) fn area(self) -> Area {
        match self {
            Page::Home => Area::Home,
            Page::Accounts | Page::Register | Page::Transactions | Page::Categories => Area::Conti,
            Page::Scheduled | Page::Calendar | Page::Beneficiaries | Page::DebtPlan => {
                Area::Pagamenti
            }
            Page::Portfolio | Page::Investments => Area::Investimenti,
            Page::Billing | Page::Invoices => Area::Fatturazione,
            Page::Planning | Page::Budget | Page::Scenarios => Area::Pianificazione,
            Page::Reports => Area::Rendiconti,
            Page::Loans | Page::Tools => Area::Altro,
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Page::Home => "Panoramica",
            Page::Accounts => "I tuoi conti",
            Page::Register => "Registro dei conti",
            Page::Scheduled => "Effettuare pagamenti",
            Page::Calendar => "Calendario delle scadenze",
            Page::Beneficiaries => "Beneficiari",
            Page::DebtPlan => "Piano di riduzione del debito",
            Page::Transactions => "Tutte le operazioni",
            Page::Categories => "Impostare le categorie",
            Page::Budget => "Pianificazione budget",
            Page::Portfolio => "Portafoglio",
            Page::Investments => "Gestione degli investimenti e dei risparmi",
            Page::Loans => "Prestiti e mutui",
            // Il titolo della pagina Fatturazione è la ragione sociale
            // dell'archivio: lo compone `title_text`.
            Page::Billing => "Fatturazione",
            Page::Planning => "Pianificazione delle finanze",
            Page::Scenarios => "Scenari",
            Page::Invoices => "Fatture e IVA",
            Page::Reports => "Rendiconti",
            Page::Tools => "Strumenti",
        }
    }

    pub(super) fn subtitle(self) -> &'static str {
        match self {
            // Il conto visualizzato lo aggiunge il disegno: dipende
            // dall'archivio aperto, non dalla cattura di riferimento.
            Page::Home => "",
            // L'originale non ha una descrizione sopra l'elenco: la prima riga
            // è l'intestazione del gruppo, quindi qui non si scrive nulla.
            Page::Accounts => "",
            Page::Register => "",
            // La descrizione della pagina Pagamenti la scrive il suo modulo,
            // sotto la fascia del titolo.
            Page::Scheduled => "",
            Page::Calendar => {
                "Scadenze ricorrenti del mese, con il dettaglio del giorno selezionato."
            }
            Page::Beneficiaries => "Operazioni e scadenze raggruppate per beneficiario",
            Page::DebtPlan => "Ordine di estinzione e costo residuo dei debiti",
            Page::Transactions => "Movimenti di tutti i conti, con filtro e ricerca.",
            Page::Categories => "Visualizza: categorie, sottocategorie e relativi raggruppamenti",
            Page::Budget => "Confronto tra importi pianificati e spese effettive del mese",
            // L'area Investimenti ha la striscia delle linguette al posto
            // della descrizione, come nell'originale.
            Page::Portfolio | Page::Investments => "",
            Page::Loans => "Piano di ammortamento con interessi calcolati sul capitale residuo",
            Page::Billing | Page::Planning => "",
            Page::Scenarios => "Proiezioni del patrimonio con il flusso di cassa degli ultimi mesi",
            Page::Invoices => {
                "Ciclo attivo e passivo, rubrica clienti, registro IVA e liquidazione mensile"
            }
            // La pagina Rendiconti non ha una descrizione sotto il titolo:
            // lo spazio è del selettore o del rendiconto aperto.
            Page::Reports => "",
            Page::Tools => "File, valute, impostazioni e manutenzione dell'archivio",
        }
    }

    /// Chiave stabile delle facciate: il manifest e i test dei percorsi non
    /// dipendono dal titolo, che può cambiare con il prodotto.
    pub(super) fn key(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Accounts => "accounts",
            Page::Register => "register",
            Page::Scheduled => "scheduled",
            Page::Calendar => "calendar",
            Page::Beneficiaries => "beneficiaries",
            Page::DebtPlan => "debt-plan",
            Page::Transactions => "transactions",
            Page::Categories => "categories",
            Page::Budget => "budget",
            Page::Portfolio => "portfolio",
            Page::Investments => "investments",
            Page::Loans => "loans",
            Page::Billing => "billing",
            Page::Planning => "planning",
            Page::Scenarios => "scenarios",
            Page::Invoices => "invoices",
            Page::Reports => "reports",
            Page::Tools => "tools",
        }
    }

    pub(super) fn from_key(key: &str) -> Option<Page> {
        Page::ALL.into_iter().find(|page| page.key() == key)
    }

    pub(super) const ALL: [Page; 19] = [
        Page::Home,
        Page::Accounts,
        Page::Register,
        Page::Scheduled,
        Page::Calendar,
        Page::Beneficiaries,
        Page::DebtPlan,
        Page::Transactions,
        Page::Categories,
        Page::Budget,
        Page::Portfolio,
        Page::Investments,
        Page::Loans,
        Page::Billing,
        Page::Planning,
        Page::Scenarios,
        Page::Invoices,
        Page::Reports,
        Page::Tools,
    ];
}

mod accounts;
pub(super) mod beneficiaries;
mod budget;
mod calendar;
mod categories;
pub(super) mod debt;
mod home;
mod invoices;
mod loans;
mod register;
mod scenarios;
mod tools;
mod transactions;
mod widgets;

impl Shell {
    // ------------------------------------------------------------- cornice

    pub(super) fn paint(&mut self, hwnd: Hwnd) {
        let mut ps = PaintStruct {
            hdc: 0,
            erase: 0,
            paint: Rect::default(),
            restore: 0,
            inc_update: 0,
            reserved: [0; 32],
        };
        unsafe {
            let screen = BeginPaint(hwnd, &mut ps);
            let mut client = Rect::default();
            GetClientRect(hwnd, &mut client);
            self.client = client;
            self.hits.clear();
            self.paint_scene(screen, client);
            EndPaint(hwnd, &ps);
        }
    }

    /// Disegna l'intera scena su un DC già pronto: la finestra lo fa in `paint`,
    /// l'audit dei clic su un DC in memoria, senza aprire nulla.
    pub(super) fn paint_scene(&mut self, screen: Hdc, client: Rect) {
        unsafe {
            // Una sola tela per l'intera finestra. Prima ogni pagina dipingeva
            // direttamente sul DC della finestra: durante il cambio pagina si
            // vedevano il fondo, la colonna e le schede comparire una dopo
            // l'altra. Con la tela il frame si compone fuori schermo e arriva
            // alla finestra con una sola BitBlt, senza sfarfallio né scatti.
            let size = (client.right, client.bottom);
            if !matches!(&self.body_back, Some(b) if b.size == size) {
                self.body_back = Back::new(screen, size);
            }
            let hdc = self.body_back.as_ref().map(|b| b.dc).unwrap_or(screen);
            fill(hdc, client, CREAM);

            let title = self.title_text();
            let canvas = Canvas::new(hdc, self.fonts);
            let column = self.sidebar_surface(hdc, client);
            self.paint_sidebar(column, client);
            self.flush_sidebar(hdc, client);
            paint::header(self, &canvas, client, &title);

            match self.page {
                Page::Home => self.paint_home(hdc),
                Page::Accounts => self.paint_accounts(hdc),
                Page::Register => self.paint_register(hdc, client),
                Page::Scheduled => pagamenti::paint(self, &canvas),
                Page::Calendar => self.paint_calendar(hdc, client),
                Page::Beneficiaries => self.paint_beneficiaries(hdc, client),
                Page::DebtPlan => self.paint_debt_plan(hdc, client),
                Page::Transactions => self.paint_transactions(hdc, client),
                Page::Categories => self.paint_categories(hdc, client),
                Page::Budget => self.paint_budget(hdc, client),
                Page::Portfolio | Page::Investments => investimenti::paint(self, &canvas, client),
                Page::Loans => self.paint_loans(hdc, client),
                Page::Billing => attivita::paint_billing(self, &canvas),
                Page::Planning => attivita::paint_planning(self, &canvas),
                Page::Scenarios => self.paint_scenarios(hdc, client),
                Page::Invoices => self.paint_invoices(hdc, client),
                Page::Reports => rendiconti::paint(self, &canvas, client),
                Page::Tools => self.paint_tools(hdc, client),
            }
            if self.account_sort_menu && self.page == Page::Accounts {
                self.paint_account_sort_menu(hdc);
            }
            // L'esito dell'ultima azione si legge dove l'azione avviene:
            // Strumenti e Rendiconti (stampa) non hanno una riga propria.
            if !self.status.is_empty() && matches!(self.page, Page::Tools | Page::Reports) {
                text_right(
                    hdc,
                    self.fonts,
                    client.right - 16,
                    client.bottom - 16,
                    &self.status,
                    Style::Small,
                    GRAY,
                );
            }

            // L'elenco dei pagamenti ha la sua barra interna: quella della
            // pagina coprirebbe il bordo destro della tabella. Il portafoglio
            // non ne ha affatto, come nella cattura dell'originale.
            // La pagina Fatturazione dell'originale non ha la striscia di
            // scorrimento: la sua colonna destra è crema fino al bordo.
            if self.page != Page::Scheduled
                && self.page != Page::Portfolio
                && self.page != Page::Reports
                && self.page != Page::Billing
            {
                self.paint_scrollbar(hdc, client);
            }
            // I rendiconti a elenco hanno la loro striscia, più stretta e senza
            // frecce; il selettore e i grafici non ne hanno.
            if self.page == Page::Reports && rendiconti::has_scrollbar(self) {
                rendiconti::scrollbar(self, hdc, client);
            }
            self.paint_toolbar(hdc);
            // La guida sta a destra, sopra il corpo della pagina; il documento
            // è una finestra figlia, la fascia la disegna il guscio.
            help_pane::header(self, &Canvas::new(hdc, self.fonts), client);
            // Il menu a discesa si disegna sopra la pagina e sotto al modulo:
            // i suoi rettangoli entrano nel registro dopo quelli della pagina.
            if self.altro_menu {
                self.paint_altro_menu(hdc);
            }

            // Il modulo si disegna per ultimo e filtra i comandi della pagina.
            self.paint_form(hdc, client);
            if self.template.is_some() {
                self.paint_template(hdc, client);
            }
            // La configurazione guidata è modale e si disegna sopra tutto.
            self.paint_setup(hdc, client);
            // Il testo intero di un'etichetta accorciata, sopra ogni strato.
            self.paint_tooltip(hdc, client);
            if std::env::var_os("MONEY_HITS").is_some() {
                self.paint_hit_overlay(hdc);
            }
            if hdc != screen {
                BitBlt(screen, 0, 0, client.right, client.bottom, hdc, 0, 0, SRCCOPY);
            }
        }
    }
}

/// Riquadro del testo completo di un'etichetta accorciata. Il layout è una
/// funzione pura: il guscio la usa per disegnare, il test per misurare che il
/// testo ci stia per intero. `lines` non ha un tetto: il tooltip deve mostrare
/// tutto, anche quando l'etichetta è un paragrafo.
pub(super) struct TooltipBox {
    pub(super) rect: Rect,
    pub(super) lines: Vec<String>,
}

pub(super) fn tooltip_layout(
    hdc: Hdc,
    fonts: Fonts,
    client: Rect,
    anchor: Rect,
    text: &str,
) -> Option<TooltipBox> {
    if text.trim().is_empty() {
        return None;
    }
    let max_width = 420.min((client.right - 40).max(160));
    let lines = wrap_lines_style(hdc, fonts, text, max_width - 20, 512, Style::Small);
    let width = lines
        .iter()
        .map(|line| measure(hdc, fonts, Style::Small, line))
        .max()
        .unwrap_or(0)
        + 20;
    let height = lines.len() as i32 * 15 + 12;
    let mut left = anchor.left;
    if left + width > client.right - 8 {
        left = client.right - 8 - width;
    }
    let left = left.max(8);
    let mut top = anchor.bottom + 6;
    if top + height > client.bottom - 8 {
        top = (anchor.top - 6 - height).max(8);
    }
    let top = top.min((client.bottom - 8 - height).max(8));
    Some(TooltipBox {
        rect: Rect {
            left,
            top,
            right: left + width,
            bottom: top + height,
        },
        lines,
    })
}

/// Disegna il tooltip e restituisce il rettangolo occupato. Con
/// `MONEY_TIP_LOG` attivo annota il disegno: è il banco di prova del puntatore
/// (tools/shell_pages.py `hoverall`).
pub(super) fn paint_tooltip_box(
    hdc: Hdc,
    fonts: Fonts,
    client: Rect,
    anchor: Rect,
    tip: &str,
) -> Option<Rect> {
    let layout = tooltip_layout(hdc, fonts, client, anchor, tip)?;
    let rect = layout.rect;
    fill(hdc, rect, SURFACE);
    hline(hdc, rect.left, rect.right, rect.top, BORDER_STRONG);
    hline(hdc, rect.left, rect.right, rect.bottom - 1, BORDER_STRONG);
    vline(hdc, rect.left, rect.top, rect.bottom, BORDER_STRONG);
    vline(hdc, rect.right - 1, rect.top, rect.bottom, BORDER_STRONG);
    for (row, line) in layout.lines.iter().enumerate() {
        text(
            hdc,
            fonts,
            rect.left + 10,
            rect.top + 6 + row as i32 * 15,
            line,
            Style::Small,
            INK,
        );
    }
    super::paint::tip_log(&format!(
        "DRAW\t{}\t{}\t{}\t{}\t{}",
        rect.left, rect.top, rect.right, rect.bottom, tip
    ));
    Some(rect)
}

impl Shell {
    /// Riquadro del testo completo per un'etichetta accorciata. Segue il
    /// puntatore tramite il rettangolo del controllo, non il cursore: non
    /// copre ciò che si sta leggendo e resta dentro il cliente.
    fn paint_tooltip(&self, hdc: Hdc, client: Rect) {
        let Some(anchor) = self.tip_rect else {
            return;
        };
        paint_tooltip_box(hdc, self.fonts, client, anchor, &self.tip_text);
    }

    /// La fascia dell'area si ridipinge sul DC della finestra dopo che la
    /// colonna laterale è stata copiata. GDI applica la correzione di gamma del
    /// ClearType solo sul DC dello schermo: la stessa etichetta sulla tela
    /// perde una unità per canale sulle frange, e l'originale la mostra sul DC
    /// della finestra. Il colore e la freccia si leggono dal pixel già copiato,
    /// così la stessa riparazione vale per tutte le aree; i Rendiconti sono già
    /// disegnati sul DC della finestra e non vanno ridipinti.
    fn repaint_band_on_screen(&self, screen: Hdc) {
        let area = self.page.area();
        // Nella scheda Conti dell'area Investimenti la fascia laterale è il
        // ramo padre «Conti», già dipinto sulla tela della colonna: non va
        // sostituita con il nome dell'area.
        if area == Area::Investimenti && self.invest_tab == investimenti::Tab::Accounts {
            return;
        }
        let band = unsafe { GetPixel(screen, 2, 50) };
        if band == u32::MAX {
            return;
        }
        // La Panoramica ha la fascia vuota: senza inchiostro non c'è
        // un'etichetta da ridipingere e la fascia resta com'è.
        let has_ink =
            (10..140).any(|x| (52..62).any(|y| unsafe { GetPixel(screen, x, y) } != band));
        if !has_ink {
            return;
        }
        // Pagamenti, Fatturazione e Panoramica non hanno il triangolo: la
        // cattura mostra l'etichetta a x 10, non a 25.
        let arrow = !matches!(area, Area::Pagamenti | Area::Fatturazione | Area::Home);
        Sidebar::band(
            &Canvas::new(screen, self.fonts),
            Rect {
                left: 0,
                top: 47,
                right: SIDEBAR_WIDTH,
                bottom: 66,
            },
            area.rgb(),
            area.label(),
            52,
            arrow,
        );
    }

    /// Contorno di ogni rettangolo cliccabile. Si accende con `MONEY_HITS=1`:
    /// un testo che sembra un collegamento e non ha contorno è un controllo
    /// morto, e si vede a occhio senza leggere il codice.
    fn paint_hit_overlay(&self, hdc: Hdc) {
        for hit in self.hits.all() {
            let top = Rect {
                left: hit.left,
                top: hit.top,
                right: hit.right,
                bottom: hit.top + 1,
            };
            let bottom = Rect {
                left: hit.left,
                top: hit.bottom - 1,
                right: hit.right,
                bottom: hit.bottom,
            };
            let left = Rect {
                left: hit.left,
                top: hit.top,
                right: hit.left + 1,
                bottom: hit.bottom,
            };
            let right = Rect {
                left: hit.right - 1,
                top: hit.top,
                right: hit.right,
                bottom: hit.bottom,
            };
            fill(hdc, top, 0x00FF00FF);
            fill(hdc, bottom, 0x00FF00FF);
            fill(hdc, left, 0x00FF00FF);
            fill(hdc, right, 0x00FF00FF);
        }
    }
}
