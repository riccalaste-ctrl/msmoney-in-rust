//! chrome — la cornice della finestra: barra laterale, barra dei comandi,
//! titolo e striscia di scorrimento.

use super::*;
use super::paint::{Canvas, Sidebar};

/// Linguette delle aree, con la x dell'inchiostro misurata sulla cattura
/// certificata (`screenshots/orig/home.png`): Conti 158, Pagamenti 194,
/// Fatturazione 255, Investimenti 327, Pianificazione 397, Rendiconti 472,
/// Altro 538. Sono sette, come la build del CD: Fatturazione e Pianificazione
/// stanno fra Pagamenti e Investimenti, non in fondo.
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
pub(super) const ALTRO_MENU: Rect = Rect { left: 533, top: 20, right: 749, bottom: 70 };
pub(super) const ALTRO_ITEMS: [(&str, i32); 2] = [("MoneyZone", 29), ("Categorie e beneficiari", 51)];
pub(super) const ALTRO_TEXT_X: i32 = 572;

/// Sottomenu «Ordina elenco conti per»: parte sotto il collegamento della
/// barra laterale, con una riga per criterio.
pub(super) const ACCOUNT_SORT_MENU: Rect = Rect { left: 146, top: 244, right: 338, bottom: 310 };
pub(super) const ACCOUNT_SORT_ITEMS: [(&str, usize); 3] = [("Nome", 0), ("Saldo", 1), ("Istituto", 2)];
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
                    Rect { left: 0, top: 0, right: size.0, bottom: size.1 },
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

    /// Sottomenu vero dei conti: bordo, tre righe e segno di spunta sul
    /// criterio attivo. I rettangoli sono registrati come `AccountSortBy`.
    pub(super) fn paint_account_sort_menu(&mut self, hdc: Hdc) {
        let f = self.fonts;
        fill(hdc, ACCOUNT_SORT_MENU, 0x00FF_FFFF);
        hline(hdc, ACCOUNT_SORT_MENU.left, ACCOUNT_SORT_MENU.right, ACCOUNT_SORT_MENU.top, GRAY);
        hline(hdc, ACCOUNT_SORT_MENU.left, ACCOUNT_SORT_MENU.right, ACCOUNT_SORT_MENU.bottom - 1, GRAY);
        vline(hdc, ACCOUNT_SORT_MENU.left, ACCOUNT_SORT_MENU.top, ACCOUNT_SORT_MENU.bottom, GRAY);
        vline(hdc, ACCOUNT_SORT_MENU.right - 1, ACCOUNT_SORT_MENU.top, ACCOUNT_SORT_MENU.bottom, GRAY);
        for (index, (label, value)) in ACCOUNT_SORT_ITEMS.iter().enumerate() {
            let top = ACCOUNT_SORT_MENU.top + 3 + index as i32 * ACCOUNT_SORT_ROW_H;
            let rect = Rect {
                left: ACCOUNT_SORT_MENU.left + 2,
                top,
                right: ACCOUNT_SORT_MENU.right - 2,
                bottom: top + ACCOUNT_SORT_ROW_H - 2,
            };
            if *value == self.account_sort {
                fill(hdc, Rect { left: rect.left + 4, top: rect.top + 7, right: rect.left + 10, bottom: rect.top + 13 }, HEAD_GREEN);
            }
            text(hdc, f, rect.left + 16, rect.top + 4, label, Style::Body, INK);
            self.hits.add(rect.left, rect.top, rect.right, rect.bottom, Act::AccountSortBy(*value));
        }
    }

    pub(super) fn paint_toolbar(&mut self, hdc: Hdc) {
        fill(hdc, Rect { left: 0, top: 0, right: 4000, bottom: TOOLBAR_HEIGHT }, TOOLBAR_BG);
        let icons = if self.history_pos > 0 { NAV_ICONS_BACK } else { NAV_ICONS };
        blit(hdc, 0, 0, NAV_ICONS_SIZE, icons);
        let f = self.fonts;
        // L'originale non evidenzia l'area corrente: le sette linguette sono
        // tutte dello stesso grigio chiaro. La freccia dopo «Altro» apre il
        // menu a discesa ed è larga cinque pixel, tre, uno.
        for (label, x, area) in NAV {
            // L'inchiostro cade una riga sotto la cella: la cattura lo vuole a 5.
            // Il ritaglio a sinistra toglie la colonna di frangia che ClearType
            // lascia a x-1: l'originale la taglia sul bordo del controllo.
            text_clipped(hdc, f, x, 5, label, Style::Body, TOOLBAR_TEXT);
            let width = measure(hdc, f, Style::Body, label);
            let right = if area == Area::Altro { x + width + 14 } else { x + width + 8 };
            let act = if area == Area::Altro {
                Act::AltroMenu
            } else {
                Act::Go(area.home())
            };
            self.hits.add(x - 4, 0, right, TOOLBAR_HEIGHT, act);
        }

        // Triangolo del menu «Altro»: cinque, tre e una colonna a x 565..570.
        for (left, right, y) in [(565, 570, 8), (566, 569, 9), (567, 568, 10)] {
            hline(hdc, left, right, y, TOOLBAR_TEXT);
        }
        blit(hdc, HELP_ICON_AT.0, HELP_ICON_AT.1, HELP_ICON_SIZE, HELP_ICON);
        self.hits.add(1332, 0, 1360, TOOLBAR_HEIGHT, Act::Help);
        // Sotto le tre icone l'originale scrive il nome del comando, grigio
        // quando il comando non è disponibile. Le colonne sono quelle della
        // cattura: testo a 7, 56 e 98, inchiostro a 26.
        let back = self.history_pos > 0;
        let forward = self.history_pos + 1 < self.history.len();
        for (label, x, enabled) in [
            ("Indietro", 5, back),
            ("Avanti", 56, forward),
            // La «P» cade a 97 sulla cattura, non a 98.
            ("Principale", 97, self.page != Page::Home),
        ] {
            // Accesi: ClearType, come l'originale (la barra ha la frangia
            // colorata). Spenti: la retinatura di DrawState, che è come
            // l'originale compone le voci non disponibili.
            if enabled {
                text(hdc, f, x, 25, label, Style::Toolbar, TOOLBAR_TEXT);
            } else if self.page == Page::Home {
                // La cattura della Home conserva GrayString/quality 4; sulle
                // altre pagine la stessa resa costa 205–209 px (misurato).
                text_disabled_dim(hdc, f, x, 25, label, Style::ToolbarDim);
            } else {
                text_disabled(hdc, f, x, 25, label);
            }
        }

        // pulsanti Indietro / Avanti / Principale, sopra il disegno della striscia
        self.hits.add(4, 0, 46, 40, Act::Back);
        self.hits.add(48, 0, 90, 40, Act::Forward);
        self.hits.add(92, 0, 144, 40, Act::Go(Page::Home));
    }

    /// Menu a discesa della linguetta «Altro»: due voci, come la build del CD.
    /// «MoneyZone» non è più un servizio: dà il messaggio classico.
    pub(super) fn paint_altro_menu(&mut self, hdc: Hdc) {
        let f = self.fonts;
        fill(hdc, ALTRO_MENU, 0x00F9_F9F9);
        hline(hdc, ALTRO_MENU.left, ALTRO_MENU.right, ALTRO_MENU.top, 0x00C8_C8C8);
        hline(
            hdc,
            ALTRO_MENU.left,
            ALTRO_MENU.right,
            ALTRO_MENU.bottom - 1,
            0x00C8_C8C8,
        );
        vline(hdc, ALTRO_MENU.left, ALTRO_MENU.top, ALTRO_MENU.bottom, 0x00C8_C8C8);
        vline(
            hdc,
            ALTRO_MENU.right - 1,
            ALTRO_MENU.top,
            ALTRO_MENU.bottom,
            0x00C8_C8C8,
        );
        for (index, (label, y)) in ALTRO_ITEMS.iter().enumerate() {
            text(hdc, f, ALTRO_TEXT_X, *y, label, Style::Body, INK);
            let top = ALTRO_MENU.top + 3 + index as i32 * 22;
            let act = if index == 0 {
                Act::OnlineMissing("MoneyZone")
            } else {
                Act::Go(Page::Categories)
            };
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
                Rect { left: 0, top: TOOLBAR_HEIGHT, right: SIDEBAR_WIDTH, bottom: 47 },
                TOOLBAR_BG,
            );
            Sidebar::band(
                &Canvas::new(hdc, self.fonts),
                Rect { left: 0, top: 47, right: SIDEBAR_WIDTH, bottom: 66 },
                rendiconti::AREA_RGB,
                area.label(),
                52,
                true,
            );
            fill(
                hdc,
                Rect { left: SIDEBAR_WIDTH, top: TOOLBAR_HEIGHT, right: SIDEBAR_WIDTH + 1, bottom: 47 },
                TOOLBAR_BG,
            );
            // Sotto la fascia il rendiconto occupa tutta la larghezza: la
            // colonna è del crema della pagina, non della striscia laterale.
            // La tela è riusata fra una pagina e l'altra, quindi va ridipinta.
            fill(
                hdc,
                Rect { left: 0, top: 66, right: SIDEBAR_WIDTH + 1, bottom: client.bottom },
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
            // La cattura certificata è la vista Base; le altre due varianti
            // hanno solo il pallino del radio spostato, non il resto ridisegnato.
            let art = match self.app.view_mode {
                1 => SIDEBAR_ART_COMPLETA,
                2 => SIDEBAR_ART_PERSONALIZZATA,
                _ => SIDEBAR_ART,
            };
            blit(hdc, 0, TOOLBAR_HEIGHT, SIDEBAR_SIZE, art);
            // Sotto il disegno la Panoramica è più scura (25,25,25) della
            // barra laterale delle altre aree (55,55,55).
            fill(
                hdc,
                Rect { left: 0, top: TOOLBAR_HEIGHT + SIDEBAR_SIZE.1, right: SIDEBAR_WIDTH, bottom: client.bottom },
                HOME_SIDEBAR_BG,
            );
        } else {
            // Sopra la fascia dell'area la colonna laterale è del grigio della
            // striscia degli strumenti (91,91,91); sotto è (55,55,55).
            Sidebar::strip(&Canvas::new(hdc, self.fonts), TOOLBAR_HEIGHT, 47, TOOLBAR_BG);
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
            Rect { left: SIDEBAR_WIDTH, top: TOOLBAR_HEIGHT, right: SIDEBAR_WIDTH + 1, bottom: 47 },
            TOOLBAR_BG,
        );
        fill(
            hdc,
            Rect { left: SIDEBAR_WIDTH, top: 47, right: SIDEBAR_WIDTH + 1, bottom: client.bottom },
            CREAM,
        );
    }

    pub(super) fn sidebar_section(&mut self, hdc: Hdc, y: i32, label: &str, underline: bool) {
        Sidebar::section(&Canvas::new(hdc, self.fonts), y, label, underline);
    }

    pub(super) fn sidebar_rule(&mut self, hdc: Hdc, y: i32) {
        Sidebar::rule(&Canvas::new(hdc, self.fonts), y);
    }

    pub(super) fn sidebar_link(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, act: Act, arrow: bool) {
        Sidebar::link(&Canvas::new(hdc, self.fonts), &mut self.hits, x, y, label, act, arrow);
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
            Rect { left: 0, top: 47, right: SIDEBAR_WIDTH, bottom: 66 },
            band,
            area.label(),
            52,
            area != Area::Pagamenti,
        );
        match area {
            Area::Conti => {
                // Quote d'inchiostro della cattura: prima riga 79, collegamenti
                // a 101/119, continuazioni a 132 e 189.
                self.sidebar_section(hdc, 78, "Operazioni", true);
                self.sidebar_rule(hdc, 92);
                self.sidebar_link(hdc, 8, 102, "Imposta conti", Act::AccountNew, false);
                self.sidebar_link(
                    hdc,
                    8,
                    119,
                    "Ricevi estratti conto in",
                    Act::OnlineMissing("MoneyCentral"),
                    false,
                );
                self.sidebar_link(hdc, 8, 132, "linea", Act::OnlineMissing("MoneyCentral"), false);
                self.sidebar_link(
                    hdc,
                    8,
                    151,
                    "Effettua pagamenti",
                    Act::OnlineMissing("Servizi di pagamento"),
                    false,
                );
                self.sidebar_link(hdc, 8, 170, "Riconcilia conto", Act::Reconcile, false);
                self.sidebar_link(hdc, 8, 189, "Trova operazione", Act::Find, false);
                // «Crea fattura» (righe d'inchiostro 209..216) c'è nella cattura
                // del CD e mancava qui: apre il registro fatture.
                self.sidebar_link(hdc, 8, 208, "Crea fattura", Act::InvoiceNew, false);
                self.sidebar_section(hdc, 220, "Modifica", false);
                self.sidebar_section(hdc, 233, "visualizzazione:", false);
                self.sidebar_rule(hdc, 247);
                self.sidebar_link(hdc, 8, 255, "Ordina elenco conti per", Act::AccountSort, true);
            }
            Area::Pagamenti => {
                // Le voci e le righe sono quelle della cattura: due sezioni
                // sottolineate, non la fascia verde delle altre aree.
                // Le quote sono quelle delle strisce di inchiostro della
                // cattura: prima riga 79, collegamenti a 100/119, continuazioni
                // a 133 e 164 (il testo va a capo due pixel più stretto di noi).
                self.sidebar_section(hdc, 78, "Operazioni", true);
                self.sidebar_rule(hdc, 92);
                self.sidebar_link(hdc, 8, 100, "Prevedi saldo conto", Act::Forecast, false);
                self.sidebar_link(
                    hdc,
                    8,
                    119,
                    "Verifica effettuazione",
                    Act::OnlineMissing("Servizi di pagamento"),
                    false,
                );
                self.sidebar_link(
                    hdc,
                    8,
                    132,
                    "pagamento",
                    Act::OnlineMissing("Servizi di pagamento"),
                    false,
                );
                self.sidebar_link(hdc, 8, 151, "Imposta pagamenti e", Act::ScheduleNew, false);
                self.sidebar_link(hdc, 8, 164, "depositi", Act::ScheduleNew, false);
                self.sidebar_section(hdc, 195, "Altre operazioni", false);
                self.sidebar_rule(hdc, 209);
                self.sidebar_link(hdc, 8, 217, "Visualizza dettagli dei", Act::TemplateOpen(12022), true);
                self.sidebar_link(hdc, 8, 230, "beneficiari", Act::TemplateOpen(12022), false);
                self.sidebar_link(hdc, 8, 249, "Vai al Calendario", Act::Go(Page::Scheduled), false);
                self.sidebar_link(hdc, 8, 268, "Visualizza saldi correnti", Act::Go(Page::Accounts), false);
                self.sidebar_link(hdc, 8, 287, "Crea piano di debito", Act::LoanNew, false);
            }
            Area::Investimenti => {}
            Area::Rendiconti => rendiconti::sidebar(self, &Canvas::new(hdc, self.fonts)),
            Area::Altro => {
                self.sidebar_link(hdc, 8, 71, "Prestiti e mutui", Act::Go(Page::Loans), false);
                self.sidebar_link(hdc, 8, 87, "Strumenti", Act::Go(Page::Tools), false);
                self.sidebar_link(hdc, 8, 103, "Guida in linea", Act::Help, false);
                self.sidebar_section(hdc, 131, "Informazioni", false);
                text(hdc, f, 8, 153, "Archivio locale", Style::Body, SIDEBAR_TEXT);
                text(hdc, f, 8, 169, "Nessun dato inviato", Style::Small, TOOLBAR_TEXT);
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
            Rect { left, top, right: client.right, bottom },
            SCROLL_STRIP,
        );
        vline(hdc, left - 1, top, bottom, WHITE);
        let canvas = Canvas::new(hdc, self.fonts);
        canvas.scroll_arrow(left + 8, top + 7, true);
        // La freccia in basso ha il centro a 7 px dal fondo (righe 714..719
        // sulla cattura); con 6 cadeva una riga troppo in basso.
        canvas.scroll_arrow(left + 8, bottom - 7, false);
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
            Rect { left: left + 1, top, right: client.right - 1, bottom: top + thumb as i32 },
            SCROLL_THUMB,
        );
        hline(hdc, left + 1, client.right - 1, top, WHITE);
        vline(hdc, left + 1, top, top + thumb as i32, WHITE);
    }
}
