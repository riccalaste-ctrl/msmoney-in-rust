//! pages — le pagine disegnate direttamente dal guscio e il loro smistamento.
//!
//! `paint` è l'unico punto che sa quale pagina va disegnata; ogni pagina
//! possiede il proprio disegno e i propri rettangoli di clic. Le aree più
//! grandi (Pagamenti, Investimenti, Rendiconti, Fatturazione/Pianificazione)
//! hanno già il loro file accanto a questo modulo.

use super::*;
use super::paint::Canvas;

// ---------------------------------------------------------------- pagine
// `Page` è la pagina a video, `Area` la linguetta che la contiene: sono il
// vocabolario con cui il guscio naviga, quindi vivono qui accanto a `paint`.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(super) enum Page {
    Home,
    Accounts,
    Register,
    Scheduled,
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
            Area::Home => HEAD_BLUE,
            Area::Conti => HEAD_GREEN,
            Area::Pagamenti => HEAD_GREEN,       // (49,107,64)
            Area::Investimenti => 0x002E_739B,   // (155,115,46)
            // Fatturazione e Pianificazione sono pagine di attività come la
            // Panoramica: testata azzurra (69,83,143) e stessa illustrazione.
            Area::Fatturazione | Area::Pianificazione => HEAD_BLUE,
            Area::Rendiconti => rendiconti::AREA_RGB, // (155,97,95)
            Area::Altro => 0x0060_3030,          // (48,48,96)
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
            Page::Scheduled => Area::Pagamenti,
            Page::Portfolio | Page::Investments => Area::Investimenti,
            Page::Billing | Page::Invoices => Area::Fatturazione,
            Page::Planning | Page::Budget => Area::Pianificazione,
            Page::Reports => Area::Rendiconti,
            Page::Loans | Page::Tools => Area::Altro,
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Page::Home => "Selezionare un'attività",
            Page::Accounts => "Selezionare un conto da utilizzare",
            Page::Register => "Registro dei conti",
            Page::Scheduled => "Effettuare pagamenti",
            Page::Transactions => "Tutte le operazioni",
            Page::Categories => "Impostare le categorie",
            Page::Budget => "Pianificazione budget",
            Page::Portfolio => "Portafoglio",
            Page::Investments => "Gestione degli investimenti e dei risparmi",
            Page::Loans => "Prestiti e mutui",
            // Il titolo della pagina Fatturazione è la ragione sociale
            // dell'archivio: lo compone `title_text`.
            Page::Billing => "",
            Page::Planning => "Pianificazione delle finanze",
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
            Page::Transactions => {
                "Elenco completo dei movimenti di tutti i conti, con filtro e ricerca."
            }
            Page::Categories => "Visualizza: categorie, sottocategorie e relativi raggruppamenti",
            Page::Budget => "Confronto tra importi pianificati e spese effettive del mese",
            // L'area Investimenti ha la striscia delle linguette al posto
            // della descrizione, come nell'originale.
            Page::Portfolio | Page::Investments => "",
            Page::Loans => "Piano di ammortamento con interessi calcolati sul capitale residuo",
            Page::Billing | Page::Planning => "",
            Page::Invoices => "Ciclo attivo e passivo, rubrica clienti, registro IVA e liquidazione mensile",
            // La pagina Rendiconti non ha una descrizione sotto il titolo:
            // lo spazio è del selettore o del rendiconto aperto.
            Page::Reports => "",
            Page::Tools => "File, valute, impostazioni e manutenzione dell'archivio",
        }
    }
}

mod widgets;
mod home;
mod accounts;
mod register;
mod transactions;
mod categories;
mod budget;
mod loans;
mod invoices;
mod tools;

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
            // Il portafoglio e il rendiconto aperto l'originale li disegna su una
            // tela sua e li copia alla finestra: lì il testo esce senza la
            // correzione di gamma che GDI applica al DC dello schermo, e i due
            // percorsi differiscono di una unità per canale. Misurato: con la
            // tela il portafoglio scende da 33.018 a 29.692 pixel diversi e il
            // rendiconto per categoria da 32.491 a 27.407; sulle altre pagine
            // la tela peggiora (Pagamenti da 14.631 a 40.932), quindi resta il
            // DC della finestra. La fascia del titolo si ridipinge sullo
            // schermo dopo la copia: sulla tela il suo inchiostro perde una
            // unità (541 pixel sui Rendiconti) mentre il corpo la guadagna.
            // Numeri finali: portafoglio 29.226, rendiconto per categoria
            // 26.298, rendiconto a torta 5.961.
            let buffered = self.page == Page::Portfolio
                || (self.page == Page::Reports && rendiconti::is_open(self));
            let body = if buffered {
                let size = (client.right, client.bottom);
                if !matches!(&self.body_back, Some(b) if b.size == size) {
                    self.body_back = Back::new(screen, size);
                }
                self.body_back.as_ref().map(|b| b.dc)
            } else {
                None
            };
            let hdc = body.unwrap_or(screen);
            fill(hdc, client, CREAM);

            let title = self.title_text();
            let canvas = Canvas::new(hdc, self.fonts);
            let column = self.sidebar_surface(hdc, client);
            self.paint_sidebar(column, client);
            self.flush_sidebar(hdc, client);
            if body.is_none() {
                paint::header(self, &canvas, client, &title);
            }

            match self.page {
                Page::Home => self.paint_home(hdc),
                Page::Accounts => self.paint_accounts(hdc),
                Page::Register => self.paint_register(hdc, client),
                Page::Scheduled => pagamenti::paint(self, &canvas),
                Page::Transactions => self.paint_transactions(hdc, client),
                Page::Categories => self.paint_categories(hdc, client),
                Page::Budget => self.paint_budget(hdc, client),
                Page::Portfolio | Page::Investments => {
                    investimenti::paint(self, &canvas, client)
                }
                Page::Loans => self.paint_loans(hdc, client),
                Page::Billing => attivita::paint_billing(self, &canvas),
                Page::Planning => attivita::paint_planning(self, &canvas),
                Page::Invoices => self.paint_invoices(hdc, client),
                Page::Reports => rendiconti::paint(self, &canvas, client),
                Page::Tools => self.paint_tools(hdc, client),
            }
            if self.account_sort_menu && self.page == Page::Accounts {
                self.paint_account_sort_menu(screen);
            }
            if let Some(dc) = body {
                BitBlt(screen, 0, 0, client.right, client.bottom, dc, 0, 0, SRCCOPY);
                paint::header(self, &Canvas::new(screen, self.fonts), client, &title);
            }
            // L'esito dell'ultima azione si legge dove l'azione avviene:
            // Strumenti e Rendiconti (stampa) non hanno una riga propria.
            if !self.status.is_empty() && matches!(self.page, Page::Tools | Page::Reports) {
                text_right(
                    screen,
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
                self.paint_scrollbar(screen, client);
            }
            // I rendiconti a elenco hanno la loro striscia, più stretta e senza
            // frecce; il selettore e i grafici non ne hanno.
            if self.page == Page::Reports && rendiconti::has_scrollbar(self) {
                rendiconti::scrollbar(self, screen, client);
            }
            self.paint_toolbar(screen);
            // La guida sta a destra, sopra il corpo della pagina; il documento
            // è una finestra figlia, la fascia la disegna il guscio.
            help_pane::header(self, &Canvas::new(screen, self.fonts), client);
            // Il menu a discesa si disegna sopra la pagina e sotto al modulo:
            // i suoi rettangoli entrano nel registro dopo quelli della pagina.
            if self.altro_menu {
                self.paint_altro_menu(screen);
            }

            // Il modulo si disegna per ultimo e filtra i comandi della pagina.
            self.paint_form(screen, client);
            if self.template.is_some() {
                self.paint_template(screen, client);
            }
            if std::env::var_os("MONEY_HITS").is_some() {
                self.paint_hit_overlay(screen);
            }
        }
    }
}

impl Shell {
    /// Contorno di ogni rettangolo cliccabile. Si accende con `MONEY_HITS=1`:
    /// un testo che sembra un collegamento e non ha contorno è un controllo
    /// morto, e si vede a occhio senza leggere il codice.
    fn paint_hit_overlay(&self, hdc: Hdc) {
        for hit in self.hits.all() {
            let top = Rect { left: hit.left, top: hit.top, right: hit.right, bottom: hit.top + 1 };
            let bottom = Rect { left: hit.left, top: hit.bottom - 1, right: hit.right, bottom: hit.bottom };
            let left = Rect { left: hit.left, top: hit.top, right: hit.left + 1, bottom: hit.bottom };
            let right = Rect { left: hit.right - 1, top: hit.top, right: hit.right, bottom: hit.bottom };
            fill(hdc, top, 0x00FF00FF);
            fill(hdc, bottom, 0x00FF00FF);
            fill(hdc, left, 0x00FF00FF);
            fill(hdc, right, 0x00FF00FF);
        }
    }
}
