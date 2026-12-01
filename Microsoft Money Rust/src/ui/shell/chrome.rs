//! chrome — la cornice della finestra: barra laterale, barra dei comandi,
//! titolo e striscia di scorrimento.

use super::paint::{Canvas, Sidebar};
use super::*;

/// Linguette delle aree, nell'ordine della build del CD: Fatturazione e
/// Pianificazione stanno fra Pagamenti e Investimenti, non in fondo. La x
/// storica resta come riferimento, ma il disegno distribuisce le etichette in
/// base alla loro larghezza: con il carattere di sistema le colonne fisse
/// dell'originale facevano sovrapporre «Pianificazione» e «Rendiconti».
pub(super) const NAV: [(&str, i32, Area); 7] = [
    ("Conti", 158, Area::Conti),
    ("Pagamenti", 194, Area::Pagamenti),
    ("Fatturazione", 255, Area::Fatturazione),
    ("Investimenti", 327, Area::Investimenti),
    ("Pianificazione", 397, Area::Pianificazione),
    ("Rendiconti", 472, Area::Rendiconti),
    ("Altro", 538, Area::Altro),
];

/// Voci del menu a discesa «Altro», con il rettangolo della cattura: il menu
/// si apre a (533,20), le voci sono alte 22 px e il testo comincia a 572.
pub(super) const ALTRO_MENU: Rect = Rect {
    left: 533,
    top: 20,
    right: 749,
    bottom: 70,
};
pub(super) const ALTRO_ITEMS: [(&str, i32); 2] =
    [("MoneyZone", 29), ("Categorie e beneficiari", 51)];
pub(super) const ALTRO_TEXT_X: i32 = 572;

/// Sottomenu «Ordina elenco conti per»: parte sotto il collegamento della
/// barra laterale, con una riga per criterio.
pub(super) const ACCOUNT_SORT_MENU: Rect = Rect {
    left: 146,
    top: 312,
    right: 338,
    bottom: 378,
};
pub(super) const ACCOUNT_SORT_ITEMS: [(&str, usize); 3] =
    [("Nome", 0), ("Saldo", 1), ("Istituto", 2)];
pub(super) const ACCOUNT_SORT_ROW_H: i32 = 22;

impl Shell {
    /// Tela su cui disegnare la colonna laterale: quella in memoria, rifatta
    /// quando cambia l'altezza della finestra. Se non si riesce ad allocarla si
    /// disegna sul DC della finestra, che è meno fedele ma si vede.
    pub(super) fn sidebar_surface(&mut self, target: Hdc, client: Rect) -> Hdc {
        // L'area Rendiconti ha nella colonna un elenco vero — le voci del
        // selettore con il rettangolo di fuoco — e l'originale lo fa disegnare
        // al controllo della finestra: quei pixel si ottengono solo sul DC
        // della finestra (con la tela in memoria restano 4.142 pixel diversi
        // di una unità, compresa la cella di fondo a 55 invece di 54).
        if self.page.area() == Area::Rendiconti {
            return target;
        }
        let size = (SIDEBAR_WIDTH + 1, client.bottom - client.top);
        if !matches!(&self.sidebar_back, Some(b) if b.size == size) {
            self.sidebar_back = Back::new(target, size);
            // La tela nasce nera: la colonna 144, che la barra laterale non
            // copre, è del crema della pagina anche nell'originale.
            if let Some(back) = &self.sidebar_back {
                fill(
                    back.dc,
                    Rect {
                        left: 0,
                        top: 0,
                        right: size.0,
                        bottom: size.1,
                    },
                    CREAM,
                );
            }
        }
        match &self.sidebar_back {
            Some(back) => back.dc,
            None => target,
        }
    }

    /// Copia la colonna laterale alla finestra: una sola `BitBlt` per disegno,
    /// come faceva l'originale.
    pub(super) fn flush_sidebar(&self, target: Hdc, client: Rect) {
        if self.page.area() == Area::Rendiconti {
            return;
        }
        if let Some(back) = &self.sidebar_back {
            let width = SIDEBAR_WIDTH + 1;
            let height = (client.bottom - client.top).min(back.size.1);
            unsafe {
                BitBlt(target, 0, 0, width, height, back.dc, 0, 0, SRCCOPY);
            }
        }
    }

    pub(super) fn title_text(&self) -> String {
        match self.page {
            Page::Investments | Page::Portfolio => self.invest_tab.title().to_string(),
            Page::Register => self
                .account
                .and_then(|id| self.app.accounts.iter().find(|a| a.id == id))
                .map(|a| a.name.clone())
                .unwrap_or_else(|| "Registro".into()),
            Page::Reports => rendiconti::title(self),
            Page::Billing if !self.company.is_empty() => self.company.clone(),
            _ => self.page.title().to_string(),
        }
    }

    /// Sottomenu vero dei conti: scheda bianca arrotondata, tre righe e
    /// segno di spunta sul criterio attivo. I rettangoli restano `AccountSortBy`.
    pub(super) fn paint_account_sort_menu(&mut self, hdc: Hdc) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        c.round_rect(
            Rect {
                left: ACCOUNT_SORT_MENU.left + 1,
                top: ACCOUNT_SORT_MENU.top + 2,
                right: ACCOUNT_SORT_MENU.right + 1,
                bottom: ACCOUNT_SORT_MENU.bottom + 2,
            },
            9,
            CARD_SHADOW,
            CARD_SHADOW,
        );
        c.round_rect(ACCOUNT_SORT_MENU, 9, SURFACE, BORDER);
        for (index, (label, value)) in ACCOUNT_SORT_ITEMS.iter().enumerate() {
            let top = ACCOUNT_SORT_MENU.top + 3 + index as i32 * ACCOUNT_SORT_ROW_H;
            let rect = Rect {
                left: ACCOUNT_SORT_MENU.left + 4,
                top,
                right: ACCOUNT_SORT_MENU.right - 4,
                bottom: top + ACCOUNT_SORT_ROW_H - 2,
            };
            if *value == self.account_sort {
                c.round_rect(rect, 5, ACCENT_SOFT, ACCENT_SOFT);
                c.round_rect(
                    Rect {
                        left: rect.left + 6,
                        top: rect.top + 7,
                        right: rect.left + 12,
                        bottom: rect.top + 13,
                    },
                    6,
                    ACCENT,
                    ACCENT,
                );
            }
            text(
                hdc,
                f,
                rect.left + 18,
                rect.top + 4,
                label,
                Style::Body,
                INK,
            );
            self.hits.add(
                rect.left,
                rect.top,
                rect.right,
                rect.bottom,
                Act::AccountSortBy(*value),
            );
        }
    }

    pub(super) fn paint_toolbar(&mut self, hdc: Hdc) {
        fill(
            hdc,
            Rect {
                left: 0,
                top: 0,
                right: 4000,
                bottom: TOOLBAR_HEIGHT,
            },
            TOOLBAR_BG,
        );
        // Marchio al posto della vecchia striscia di pulsanti tondi: le
        // linguette restano nelle stesse colonne della cattura.
        fill(
            hdc,
            Rect {
                left: 0,
                top: 0,
                right: SIDEBAR_WIDTH,
                bottom: 47,
            },
            SIDEBAR_BG,
        );
        self.paint_brand(hdc);
        let f = self.fonts;
        let active = self.page.area();
        let mut x = 158;
        let mut altro_triangle = 0;
        // Filo di base della barra: separa la navigazione dal contenuto senza
        // il vecchio rilievo grigio.
        hline(hdc, SIDEBAR_WIDTH, 4000, TOOLBAR_HEIGHT - 1, BORDER);
        for (label, _nav_x, area) in NAV {
            let width = measure(hdc, f, Style::Toolbar, label);
            let right = x + width + 6;
            let act = if area == Area::Altro {
                Act::AltroMenu
            } else {
                Act::Go(area.home())
            };
            let hover = self.hover == Some(act);
            if area == active {
                // Sottolineatura corta, non una pillola: la voce attiva si
                // legge come una sezione, non come un pulsante degli anni '90.
                hline(hdc, x - 6, right + 4, TOOLBAR_HEIGHT - 2, ACCENT);
            } else if hover {
                Canvas::new(hdc, f).round_rect(
                    Rect {
                        left: x - 6,
                        top: 2,
                        right: right + 4,
                        bottom: 18,
                    },
                    5,
                    ACCENT_SOFT,
                    ACCENT_SOFT,
                );
            }
            text(
                hdc,
                f,
                x,
                5,
                label,
                Style::Toolbar,
                if area == active {
                    ACCENT_DARK
                } else {
                    TOOLBAR_TEXT
                },
            );
            self.hits.add(x - 4, 0, right, TOOLBAR_HEIGHT, act);
            if area == Area::Altro {
                altro_triangle = x + width + 6;
            }
            x = right + 14;
        }

        // Triangolo del menu «Altro», ancorato alla sua etichetta.
        for (left, right, y) in [
            (altro_triangle, altro_triangle + 5, 8),
            (altro_triangle + 1, altro_triangle + 4, 9),
            (altro_triangle + 2, altro_triangle + 3, 10),
        ] {
            hline(hdc, left, right, y, TOOLBAR_TEXT);
        }
        let help = Rect {
            left: 1338,
            top: 2,
            right: 1354,
            bottom: 18,
        };
        let help_hover = self.hover == Some(Act::Help);
        Canvas::new(hdc, f).round_rect(
            help,
            8,
            if help_hover { ACCENT_SOFT } else { SURFACE },
            if help_hover { ACCENT } else { BORDER },
        );
        text_center(
            hdc,
            f,
            help.left,
            help.right,
            help.top + 3,
            "?",
            Style::Label,
            if help_hover { ACCENT_DARK } else { MUTED },
        );
        self.hits.add(1332, 0, 1360, TOOLBAR_HEIGHT, Act::Help);
        // Il marchio apre la Panoramica.
        self.hits.add(4, 0, SIDEBAR_WIDTH, 47, Act::Go(Page::Home));
    }

    /// Menu a discesa della linguetta «Altro»: due voci, come la build del CD.
    /// «MoneyZone» non è più un servizio: dà il messaggio classico.
    pub(super) fn paint_altro_menu(&mut self, hdc: Hdc) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        c.round_rect(
            Rect {
                left: ALTRO_MENU.left + 1,
                top: ALTRO_MENU.top + 2,
                right: ALTRO_MENU.right + 1,
                bottom: ALTRO_MENU.bottom + 2,
            },
            10,
            CARD_SHADOW,
            CARD_SHADOW,
        );
        c.round_rect(ALTRO_MENU, 10, SURFACE, BORDER);
        for (index, (label, y)) in ALTRO_ITEMS.iter().enumerate() {
            let top = ALTRO_MENU.top + 3 + index as i32 * 22;
            let act = if index == 0 {
                Act::OnlineMissing("MoneyZone")
            } else {
                Act::Go(Page::Categories)
            };
            let hover = self.hover == Some(act);
            if hover {
                c.round_rect(
                    Rect {
                        left: ALTRO_MENU.left + 4,
                        top,
                        right: ALTRO_MENU.right - 4,
                        bottom: top + 20,
                    },
                    5,
                    ACCENT_SOFT,
                    ACCENT_SOFT,
                );
            }
            text(
                hdc,
                f,
                ALTRO_TEXT_X,
                *y,
                label,
                Style::Body,
                if hover { ACCENT_DARK } else { INK },
            );
            self.hits.add(
                ALTRO_MENU.left + 3,
                top,
                ALTRO_MENU.right - 3,
                top + 22,
                act,
            );
        }
    }

    pub(super) fn paint_sidebar(&mut self, hdc: Hdc, client: Rect) {
        let area = self.page.area();
        // Un rendiconto aperto usa tutta la larghezza: resta solo la fascia
        // dell'area, senza collegamenti né striscia laterale.
        if area == Area::Rendiconti && rendiconti::is_open(self) {
            fill(
                hdc,
                Rect {
                    left: 0,
                    top: TOOLBAR_HEIGHT,
                    right: SIDEBAR_WIDTH,
                    bottom: 47,
                },
                TOOLBAR_BG,
            );
            Sidebar::band(
                &Canvas::new(hdc, self.fonts),
                Rect {
                    left: 0,
                    top: 47,
                    right: SIDEBAR_WIDTH,
                    bottom: 66,
                },
                rendiconti::AREA_RGB,
                area.label(),
                52,
                true,
            );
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
            // Sotto la fascia il rendiconto occupa tutta la larghezza: la
            // colonna è del crema della pagina, non della striscia laterale.
            // La tela è riusata fra una pagina e l'altra, quindi va ridipinta.
            fill(
                hdc,
                Rect {
                    left: 0,
                    top: 66,
                    right: SIDEBAR_WIDTH + 1,
                    bottom: client.bottom,
                },
                CREAM,
            );
            return;
        }

        // L'area Investimenti ha una barra laterale sua: fascia dorata,
        // illustrazione nella pagina d'ingresso e comandi nelle sotto-pagine.
        if area == Area::Investimenti {
            investimenti::paint_sidebar(self, hdc, client);
            return;
        }

        // Fatturazione e Pianificazione hanno la colonna delle pagine di
        // attività: fascia azzurra, fondo nero, e i loro comandi.
        if area == Area::Fatturazione || area == Area::Pianificazione {
            attivita::paint_sidebar(self, hdc, client);
            return;
        }
        if area == Area::Home {
            self.paint_home_sidebar(hdc, client);
        } else {
            // Sopra la fascia dell'area la colonna laterale è del grigio della
            // striscia degli strumenti (91,91,91); sotto è (55,55,55).
            Sidebar::strip(
                &Canvas::new(hdc, self.fonts),
                TOOLBAR_HEIGHT,
                47,
                TOOLBAR_BG,
            );
            Sidebar::strip(&Canvas::new(hdc, self.fonts), 47, client.bottom, SIDEBAR_BG);
            self.paint_area_sidebar(hdc, area);
            // L'area Conti chiude la colonna con una riga (191,216,191):
            // è l'ultima riga del disegno della barra, non un filetto del
            // guscio, e le altre aree non ce l'hanno.
            if area == Area::Conti {
                fill(
                    hdc,
                    Rect {
                        left: 0,
                        top: client.bottom - 1,
                        right: SIDEBAR_WIDTH,
                        bottom: client.bottom,
                    },
                    0x00BF_D8BF,
                );
            }
        }

        // La colonna 144 non è un filetto: sopra la fascia resta grigia come
        // la striscia degli strumenti, sotto è già crema. La cattura non ha
        // nessuna riga verticale fra barra laterale e pagina. Va ridipinta
        // tutta: la tela è la stessa da una pagina all'altra e chi ne ha
        // scritto una parte (la barra Investimenti) lascerebbe il suo colore
        // qui, 663 righe di (195,191,179) sulla Panoramica.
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

    /// Marchio e payoff nel rail: niente bitmap, solo testo e un segno.
    pub(super) fn paint_brand(&self, hdc: Hdc) {
        let c = Canvas::new(hdc, self.fonts);
        c.round_rect(
            Rect {
                left: 9,
                top: 7,
                right: 43,
                bottom: 41,
            },
            10,
            ACCENT,
            ACCENT,
        );
        c.text(18, 10, "C", Style::Heading, WHITE);
        c.text(52, 5, APP_NAME, Style::Title, SIDEBAR_TEXT);
        c.text(53, 34, "finanze personali", Style::Small, RAIL_MUTED);
    }

    fn paint_home_sidebar(&mut self, hdc: Hdc, client: Rect) {
        fill(
            hdc,
            Rect {
                left: 0,
                top: 47,
                right: SIDEBAR_WIDTH,
                bottom: client.bottom,
            },
            SIDEBAR_BG,
        );
        let c = Canvas::new(hdc, self.fonts);
        Sidebar::band(
            &c,
            Rect {
                left: 0,
                top: 47,
                right: SIDEBAR_WIDTH,
                bottom: 66,
            },
            SIDEBAR_BAND,
            "Panoramica",
            52,
            false,
        );
        c.text(12, 84, "ARCHIVIO LOCALE", Style::Label, RAIL_MUTED);
        let archive = format!(
            "{} conti · {} movimenti",
            self.app.accounts.len(),
            self.app.views.len()
        );
        c.text(
            12,
            100,
            &c.shorten(&archive, Style::Small, 126, "…"),
            Style::Small,
            SIDEBAR_TEXT,
        );
        c.text(12, 116, "Dati solo sul tuo PC", Style::Small, RAIL_MUTED);
        c.hline(12, 132, 134, RAIL_LINE);
        c.text(12, 148, "VISTA DELLA PAGINA", Style::Label, RAIL_MUTED);
        for (index, (label, top)) in [("Base", 229), ("Completa", 248), ("Personalizzata", 268)]
            .into_iter()
            .enumerate()
        {
            let selected = self.app.view_mode == index;
            if selected {
                c.round_rect(
                    Rect {
                        left: 6,
                        top: top - 3,
                        right: 140,
                        bottom: top + 16,
                    },
                    6,
                    RAIL_HOVER,
                    RAIL_HOVER,
                );
                c.round_rect(
                    Rect {
                        left: 8,
                        top: top + 3,
                        right: 11,
                        bottom: top + 14,
                    },
                    2,
                    ACCENT,
                    ACCENT,
                );
            }
            c.ellipse(
                Rect {
                    left: 12,
                    top: top + 2,
                    right: 20,
                    bottom: top + 10,
                },
                if selected { ACCENT } else { RAIL_LINE },
            );
            c.ellipse(
                Rect {
                    left: 14,
                    top: top + 4,
                    right: 18,
                    bottom: top + 8,
                },
                SURFACE,
            );
            if selected {
                c.ellipse(
                    Rect {
                        left: 16,
                        top: top + 5,
                        right: 18,
                        bottom: top + 7,
                    },
                    ACCENT,
                );
            }
            c.text(28, top + 1, label, Style::Body, SIDEBAR_TEXT);
        }
        c.hline(12, 132, 288, RAIL_LINE);
        c.text(12, 302, "Rendiconti e grafici", Style::Body, SIDEBAR_TEXT);
        self.hits.add(6, 296, 142, 316, Act::Go(Page::Reports));
        c.text(
            12,
            client.bottom - 20,
            "Cifra  ·  versione 8",
            Style::Small,
            RAIL_MUTED,
        );
    }

    pub(super) fn sidebar_section(&mut self, hdc: Hdc, y: i32, label: &str, underline: bool) {
        Sidebar::section(&Canvas::new(hdc, self.fonts), y, label, underline);
    }

    pub(super) fn sidebar_rule(&mut self, hdc: Hdc, y: i32) {
        Sidebar::rule(&Canvas::new(hdc, self.fonts), y);
    }

    pub(super) fn sidebar_link(
        &mut self,
        hdc: Hdc,
        x: i32,
        y: i32,
        label: &str,
        act: Act,
        arrow: bool,
    ) {
        if self.hover == Some(act) {
            Canvas::new(hdc, self.fonts).round_rect(
                Rect {
                    left: 4,
                    top: y - 4,
                    right: 140,
                    bottom: y + 18,
                },
                5,
                RAIL_HOVER,
                RAIL_HOVER,
            );
        }
        Sidebar::link(
            &Canvas::new(hdc, self.fonts),
            &mut self.hits,
            x,
            y,
            label,
            act,
            arrow,
        );
    }

    pub(super) fn paint_area_sidebar(&mut self, hdc: Hdc, area: Area) {
        let f = self.fonts;
        // La fascia dell'area Rendiconti è del colore dell'area, non del
        // verde delle altre: (155,97,95) sulla cattura.
        let band = if area == Area::Rendiconti {
            rendiconti::AREA_RGB
        } else {
            SIDEBAR_BAND
        };
        Sidebar::band(
            &Canvas::new(hdc, self.fonts),
            Rect {
                left: 0,
                top: 47,
                right: SIDEBAR_WIDTH,
                bottom: 66,
            },
            band,
            area.label(),
            52,
            area != Area::Pagamenti,
        );
        match area {
            Area::Conti => {
                // Stesse destinazioni della colonna Money, con la spaziatura
                // del redesign: il testo a 12 px non sta più nelle quote
                // dell'originale senza sembrare ammassato.
                self.sidebar_section(hdc, 78, "Operazioni", true);
                self.sidebar_rule(hdc, 94);
                self.sidebar_link(hdc, 8, 106, "Imposta conti", Act::AccountNew, false);
                self.sidebar_link(
                    hdc,
                    8,
                    130,
                    "Ricevi estratti conto in",
                    Act::OnlineMissing("MoneyCentral"),
                    false,
                );
                self.sidebar_link(
                    hdc,
                    8,
                    146,
                    "linea",
                    Act::OnlineMissing("MoneyCentral"),
                    false,
                );
                self.sidebar_link(
                    hdc,
                    8,
                    170,
                    "Effettua pagamenti",
                    Act::OnlineMissing("Servizi di pagamento"),
                    false,
                );
                self.sidebar_link(hdc, 8, 194, "Riconcilia conto", Act::Reconcile, false);
                self.sidebar_link(hdc, 8, 218, "Trova operazione", Act::Find, false);
                self.sidebar_link(hdc, 8, 242, "Crea fattura", Act::InvoiceNew, false);
                self.sidebar_section(hdc, 274, "Strumenti", false);
                self.sidebar_rule(hdc, 290);
                self.sidebar_link(
                    hdc,
                    8,
                    302,
                    "Ordina conti per",
                    Act::AccountSort,
                    true,
                );
                if self.page == Page::Register {
                    self.sidebar_link(hdc, 8, 326, "Imposta assegni", Act::ChequeSetup, false);
                    self.sidebar_link(hdc, 8, 350, "Stampa assegni", Act::PrintCheques, false);
                }
            }
            Area::Pagamenti => {
                // Le voci e le righe sono quelle della cattura: due sezioni
                // sottolineate, non la fascia verde delle altre aree.
                // Le quote sono quelle delle strisce di inchiostro della
                // cattura: prima riga 79, collegamenti a 100/119, continuazioni
                // a 133 e 164 (il testo va a capo due pixel più stretto di noi).
                self.sidebar_section(hdc, 78, "Operazioni", true);
                self.sidebar_rule(hdc, 94);
                self.sidebar_link(hdc, 8, 106, "Prevedi saldo conto", Act::Forecast, false);
                self.sidebar_link(
                    hdc,
                    8,
                    130,
                    "Verifica effettuazione",
                    Act::OnlineMissing("Servizi di pagamento"),
                    false,
                );
                self.sidebar_link(
                    hdc,
                    8,
                    146,
                    "pagamento",
                    Act::OnlineMissing("Servizi di pagamento"),
                    false,
                );
                self.sidebar_link(hdc, 8, 170, "Imposta pagamenti e", Act::ScheduleNew, false);
                self.sidebar_link(hdc, 8, 186, "depositi", Act::ScheduleNew, false);
                self.sidebar_section(hdc, 218, "Altre operazioni", false);
                self.sidebar_rule(hdc, 234);
                self.sidebar_link(
                    hdc,
                    8,
                    246,
                    "Visualizza dettagli dei",
                    Act::TemplateOpen(12022),
                    true,
                );
                self.sidebar_link(hdc, 8, 262, "beneficiari", Act::TemplateOpen(12022), false);
                self.sidebar_link(
                    hdc,
                    8,
                    286,
                    "Vai al Calendario",
                    Act::Go(Page::Scheduled),
                    false,
                );
                self.sidebar_link(
                    hdc,
                    8,
                    310,
                    "Visualizza saldi correnti",
                    Act::Go(Page::Accounts),
                    false,
                );
                self.sidebar_link(hdc, 8, 334, "Crea piano di debito", Act::LoanNew, false);
                // Le pagine dell'ondata 2 restano raggiungibili dalla colonna
                // dei Pagamenti, senza spostare i collegamenti certificati.
                self.sidebar_link(hdc, 8, 358, "Calendario", Act::Go(Page::Calendar), false);
                self.sidebar_link(
                    hdc,
                    8,
                    382,
                    "Beneficiari",
                    Act::Go(Page::Beneficiaries),
                    false,
                );
                self.sidebar_link(
                    hdc,
                    8,
                    406,
                    "Riduzione del debito",
                    Act::Go(Page::DebtPlan),
                    false,
                );
            }
            Area::Investimenti => {}
            Area::Rendiconti => rendiconti::sidebar(self, &Canvas::new(hdc, self.fonts)),
            Area::Altro => {
                self.sidebar_link(hdc, 8, 71, "Prestiti e mutui", Act::Go(Page::Loans), false);
                self.sidebar_link(hdc, 8, 87, "Strumenti", Act::Go(Page::Tools), false);
                self.sidebar_link(hdc, 8, 103, "Guida in linea", Act::Help, false);
                self.sidebar_section(hdc, 131, "Informazioni", false);
                text(hdc, f, 8, 153, "Archivio locale", Style::Body, SIDEBAR_TEXT);
                text(
                    hdc,
                    f,
                    8,
                    169,
                    "Nessun dato inviato",
                    Style::Small,
                    TOOLBAR_TEXT,
                );
                text(hdc, f, 8, 183, "in rete", Style::Small, TOOLBAR_TEXT);
            }

            // Fatturazione e Pianificazione hanno la barra in `attivita`.
            Area::Home | Area::Fatturazione | Area::Pianificazione => {}
        }
    }

    /// Striscia di scorrimento a destra: sedici colonne di grigio chiaro dal
    /// fondo della fascia in giù, con le frecce in alto e in basso. Misurata
    /// sulla cattura dell'originale (240,240,240), frecce (164,164,164).
    pub(super) fn paint_scrollbar(&mut self, hdc: Hdc, client: Rect) {
        let left = client.right - 16;
        if left <= SIDEBAR_WIDTH {
            return;
        }
        // L'area Investimenti ha la striscia delle sotto-linguette che arriva
        // fino al bordo destro (righe 66..85 di grigio 112): la barra comincia
        // sotto, a 86, e non alla fine della fascia del titolo.
        let top = if self.page == Page::Investments {
            86
        } else {
            HEADER_BAND_BOTTOM
        };
        // La finestra cliente misura 729 px perché Windows non accetta
        // l'ultimo passo di AdjustWindowRectEx; l'originale ne misura 725. La
        // striscia e la freccia bassa si ancorano a 725, la quota della
        // cattura: altrimenti la freccia cade 4 righe più in giù e nessuna
        // pagina può coincidere in fondo.
        let bottom = client.bottom.min(725);
        fill(
            hdc,
            Rect {
                left,
                top,
                right: client.right,
                bottom,
            },
            SCROLL_STRIP,
        );
        vline(hdc, left - 1, top, bottom, WHITE);
        let canvas = Canvas::new(hdc, self.fonts);
        canvas.scroll_arrow(left + 8, top + 7, true);
        self.hits
            .add(left, top, client.right, top + 16, Act::Scroll(-96));
        // La freccia in basso ha il centro a 7 px dal fondo (righe 714..719
        // sulla cattura); con 6 cadeva una riga troppo in basso.
        canvas.scroll_arrow(left + 8, bottom - 7, false);
        self.hits
            .add(left, bottom - 16, client.right, bottom, Act::Scroll(96));
        let max = self.max_scroll();
        if max <= 0 {
            return;
        }
        let track_top = HEADER_BAND_BOTTOM + 16;
        let track_bottom = bottom - 16;
        let span = (track_bottom - track_top) as f32;
        let visible = (client.bottom - CONTENT_TOP - 30).max(60) as f32;
        let total = (visible + max as f32).max(visible);
        let thumb = (span * (visible / total)).max(24.0);
        let position = track_top as f32 + (span - thumb) * (self.scroll as f32 / max as f32);
        let top = position as i32;
        fill(
            hdc,
            Rect {
                left: left + 1,
                top,
                right: client.right - 1,
                bottom: top + thumb as i32,
            },
            SCROLL_THUMB,
        );
        hline(hdc, left + 1, client.right - 1, top, WHITE);
        vline(hdc, left + 1, top, top + thumb as i32, WHITE);
    }
}
