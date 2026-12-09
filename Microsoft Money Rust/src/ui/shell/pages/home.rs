//! home — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

/// Le quattro colonne della Panoramica «Base», misurate sulla cattura
/// certificata `screenshots/orig/home.png`: il filetto di ogni sezione è largo
/// 277 px e le colonne distano 297 px. La colonna «Annunci» è la quarta.
const BASE_COLUMNS: [i32; 4] = [158, 455, 752, 1049];
const BASE_RULE_WIDTH: i32 = 277;
const BASE_SECTION_Y: i32 = 82;
/// La colonna «Conti preferiti» allinea l'ultimo pixel a 1028; `text_right`
/// parte dal bordo destro, quindi il limite è 1029.
const BASE_AMOUNT_RIGHT: i32 = 1029;
const BASE_TABLE_HEADER_Y: i32 = 104;
const BASE_TABLE_ROW_Y: i32 = 122;
/// Rettangolo puntinato del fuoco sul primo collegamento della pagina.
const BASE_FOCUS_TOP: i32 = 136;
const BASE_FOCUS_BOTTOM: i32 = 148;

/// I tre radio della barra laterale, in coordinate cliente. Il disegno e le
/// etichette vengono dalla cattura; questi rettangoli rendono il controllo
/// vero, come nell'originale.
const VIEW_HITS: [(i32, i32); 3] = [(229, 246), (248, 265), (268, 285)];
/// Le quattro sezioni della Panoramica Base, nell'ordine in cui compaiono.
const HOME_ALL_SECTIONS: u8 = 0x0F;

impl Shell {
    // ---------------------------------------------------------- Panoramica

    /// La Panoramica cambia con «Visualizza: Base / Completa / Personalizzata»,
    /// come quella dell'originale. La cattura certificata è la Base; la
    /// Completa è l'impianto a cinque colonne che il guscio mostrava prima.
    pub(super) fn paint_home(&mut self, hdc: Hdc) {
        for (mode, (top, bottom)) in VIEW_HITS.iter().enumerate() {
            self.hits.add(4, *top, 140, *bottom, Act::ViewMode(mode));
        }
        // Il collegamento in fondo alla colonna laterale apre il servizio in
        // linea dell'originale; senza rete risponde come «MoneyZone».
        self.hits
            .add(4, 292, 140, 318, Act::OnlineMissing("MoneyCentral"));

        match self.app.view_mode {
            0 => self.paint_home_base(hdc, HOME_ALL_SECTIONS),
            2 => {
                let sections = self.home_sections();
                self.paint_home_base(hdc, sections);
                let label = "Personalizza la Panoramica…";
                text(hdc, self.fonts, 158, 680, label, Style::Body, INK);
                let end = 158 + measure(hdc, self.fonts, Style::Body, label);
                self.hits.add(158, 677, end + 4, 692, Act::Options);
            }
            _ => self.paint_home_completa(hdc),
        }
    }

    /// La Panoramica «Base»: quattro colonne, nessun grafico e nessun riquadro
    /// di riepilogo. Le quote vengono dalla cattura del 26/10/2026, non da
    /// proporzioni: se qualcuno le sposta, il confronto al pixel peggiora.
    fn paint_home_base(&mut self, hdc: Hdc, sections: u8) {
        let f = self.fonts;

        if sections & 0x01 != 0 {
            self.section(
                hdc,
                BASE_COLUMNS[0],
                BASE_SECTION_Y,
                "Operazioni frequenti",
                BASE_COLUMNS[0] + BASE_RULE_WIDTH,
            );
            text(
                hdc,
                f,
                158,
                112,
                "Si è scelto di non visualizzare alcun collegamento su",
                Style::Body,
                INK,
            );
            text(hdc, f, 158, 125, "questa pagina.", Style::Body, INK);
            let frequente = "Aggiungere un'operazione all'elenco";
            // La cattura mostra il collegamento con il rettangolo puntinato del
            // fuoco (il primo elemento della pagina): testo a 138, bordo in alto a
            // 136, in basso a 148, lati a 158 e 328. Il grigio del bordo è 112.
            let end = 158 + measure(hdc, f, Style::Body, frequente);
            text(hdc, f, 158, BASE_FOCUS_TOP + 2, frequente, Style::Body, INK);
            self.hits.add_labeled(
                158 - 3,
                BASE_FOCUS_TOP - 3,
                end + 3,
                BASE_FOCUS_BOTTOM + 1,
                Act::TxNew,
                frequente,
            );
            dotted_rect(
                hdc,
                158,
                BASE_FOCUS_TOP,
                end,
                BASE_FOCUS_BOTTOM,
                0x0070_7070,
            );
        }

        if sections & 0x02 != 0 {
            self.section(
                hdc,
                BASE_COLUMNS[1],
                BASE_SECTION_Y,
                "Vai ai centri finanziari di Money",
                BASE_COLUMNS[1] + BASE_RULE_WIDTH,
            );
            let centri: [(&str, i32, Page); 7] = [
                ("Conti", 102, Page::Accounts),
                ("Pagamenti e depositi", 122, Page::Scheduled),
                ("Fatturazione", 142, Page::Billing),
                ("Investimenti", 162, Page::Investments),
                ("Pianificazione", 182, Page::Budget),
                ("Categorie e beneficiari", 202, Page::Categories),
                ("Rendiconti", 222, Page::Reports),
            ];
            for (label, y, page) in centri {
                self.link(hdc, BASE_COLUMNS[1], y, label, Act::Go(page));
            }
        }

        if sections & 0x04 != 0 {
            self.section(
                hdc,
                BASE_COLUMNS[2],
                BASE_SECTION_Y,
                "Conti preferiti",
                BASE_COLUMNS[2] + BASE_RULE_WIDTH,
            );
            text(hdc, f, 752, BASE_TABLE_HEADER_Y, "Conto", Style::Bold, INK);
            text_right(
                hdc,
                f,
                BASE_AMOUNT_RIGHT,
                BASE_TABLE_HEADER_Y,
                "Saldo finale",
                Style::Bold,
                INK,
            );
            let banks = self.home_accounts();
            let mut row = BASE_TABLE_ROW_Y;
            for account in &banks {
                let name = ellipsis(&account.name, hdc, f, Style::Body, 240);
                text(hdc, f, 752, row, &name, Style::Body, INK);
                let balance = self.app.db.balance(account.id).unwrap_or_default();
                text_right(
                    hdc,
                    f,
                    BASE_AMOUNT_RIGHT,
                    row,
                    &saldo(&self.app, balance),
                    Style::Body,
                    INK,
                );
                let id = account.id;
                self.hits
                    .add(752, row - 3, 1028, row + 12, Act::OpenAccount(id));
                row += 18;
            }
            self.link(
                hdc,
                752,
                178,
                "Vai all'elenco conti",
                Act::Go(Page::Accounts),
            );
        }

        if sections & 0x08 != 0 {
            // Quarta colonna: «Annunci». L'icona è ritagliata dalla cattura (è il
            // globo con la freccia rossa), non ridisegnata: misurata 20x16 e
            // identica nelle due posizioni.
            blit(hdc, 1046, 78, (20, 16), HOME_IE);
            text(hdc, f, 1069, 82, "Annunci", Style::Bold, HEAD_BLUE);
            hline(hdc, 1049, 1326, 96, RULE);
            text(
                hdc,
                f,
                1049,
                102,
                "Click below to get the latest on personal finance from",
                Style::Body,
                INK,
            );
            text(hdc, f, 1049, 115, "MSN MoneyCentral.", Style::Body, INK);
            blit(hdc, 1046, 136, (20, 16), HOME_IE);
            let aggiorna = "Aggiorna informazioni via Internet";
            // Il collegamento in linea è grigio scuro (42,42,42), non nero: è il
            // colore che l'originale usa per le voci «via Internet» della pagina.
            let link_gray = 0x002A_2A2A;
            text(hdc, f, 1071, 138, aggiorna, Style::Body, link_gray);
            let end = 1071 + measure(hdc, f, Style::Body, aggiorna);
            self.hits
                .add(1068, 135, end + 4, 149, Act::OnlineMissing("MoneyCentral"));
            hline(hdc, 1071, end, 148, link_gray);
            text(
                hdc,
                f,
                1071,
                151,
                "Nessun aggiornamento recente",
                Style::Body,
                GRAY,
            );
        }

        if sections == 0 {
            text(
                hdc,
                f,
                158,
                112,
                "Nessuna sezione selezionata: aprire Strumenti > Opzioni per sceglierla.",
                Style::Body,
                INK,
            );
        }
    }

    /// La Panoramica «Completa»: cinque colonne, grafici e riepiloghi.
    fn paint_home_completa(&mut self, hdc: Hdc) {
        let f = self.fonts;

        self.section(hdc, 158, 82, "Operazioni frequenti", 375);
        // L'elenco dei collegamenti frequenti: Money lo riempie con le voci che
        // si usano di più. Prima qui compariva la frase dell'elenco vuoto
        // («Si è scelto di non visualizzare alcun collegamento…»), che è lo
        // stato che l'archivio dell'utente mostrava all'origine.
        let frequenti: [(&str, i32, Act); 3] = [
            ("Registrare un'operazione", 112, Act::TxNew),
            ("Aggiungere un'operazione all'elenco", 127, Act::TxNew),
            ("Trova un'operazione", 142, Act::Find),
        ];
        for (label, y, act) in frequenti {
            self.link(hdc, 158, y, label, act);
        }

        self.section(hdc, 158, 167, "Situazione finanziaria corrente", 375);
        text(hdc, f, 158, 187, "Passività correnti", Style::Body, INK);
        let today = chrono::Local::now().date_naive();
        text(
            hdc,
            f,
            158,
            202,
            &format!("In data {}", date_it(today)),
            Style::Body,
            INK,
        );
        // Gli importi vengono da `net_worth`, la stessa funzione del rendiconto
        // Patrimonio: esclude il conto di investimento, come fa l'originale
        // (RENDICONTI_ORIGINALE.md). Lo `snapshot` somma invece il saldo di
        // tutti i conti aperti e sul riferimento contava la gamba di cassa
        // degli investimenti come passività, facendo leggere −11.863,33 dove
        // il rendiconto dice 1.001,30.
        let worth = &self.app.net_worth;
        text(hdc, f, 158, 222, "Patrimonio netto", Style::Body, INK);
        text_right(
            hdc,
            f,
            375,
            222,
            &money(&self.app, worth.net),
            Style::Body,
            if worth.net.0 < 0 { RED } else { GREEN },
        );
        text(hdc, f, 158, 238, "Attività", Style::Body, INK);
        text_right(
            hdc,
            f,
            375,
            238,
            &money(&self.app, worth.assets),
            Style::Body,
            INK,
        );
        text(hdc, f, 158, 254, "Passività", Style::Body, INK);
        text_right(
            hdc,
            f,
            375,
            254,
            &money(&self.app, worth.liabilities),
            Style::Body,
            RED,
        );
        let total = worth.assets.units() + worth.liabilities.units();
        if total > 0.0 {
            let bar_width = 217;
            let assets_width = (bar_width as f64 * worth.assets.units() / total) as i32;
            fill(
                hdc,
                Rect {
                    left: 158,
                    top: 274,
                    right: 158 + assets_width,
                    bottom: 282,
                },
                GREEN,
            );
            fill(
                hdc,
                Rect {
                    left: 158 + assets_width,
                    top: 274,
                    right: 158 + bar_width,
                    bottom: 282,
                },
                RED,
            );
        }

        // colonna 2 — centri finanziari, riepilogo investimenti
        self.section(hdc, 396, 82, "Vai ai centri finanziari di Money", 613);
        let links: [(&str, i32, Page); 6] = [
            ("Conti", 103, Page::Accounts),
            ("Pagamenti e depositi", 122, Page::Scheduled),
            ("Investimenti", 143, Page::Investments),
            ("Pianificazione", 162, Page::Budget),
            ("Categorie e beneficiari", 182, Page::Categories),
            ("Rendiconti", 202, Page::Reports),
        ];
        for (label, y, page) in links {
            self.link(hdc, 396, y, label, Act::Go(page));
        }
        self.section(hdc, 396, 236, "Riepilogo investimenti", 613);
        let head = ellipsis("Investimento", hdc, f, Style::Bold, 60);
        text(hdc, f, 396, 263, &head, Style::Bold, INK);
        text_right(hdc, f, 543, 263, "Ultimo", Style::Bold, INK);
        text_right(hdc, f, 613, 263, "Variazione", Style::Bold, INK);
        let mut positions: Vec<(String, Price, Money)> = self
            .app
            .holdings
            .iter()
            .map(|h| (h.name.clone(), h.price, h.gain))
            .collect();
        positions.sort_by(|a, b| a.0.cmp(&b.0));
        let mut y = 282;
        for (name, price, gain) in positions.iter().take(3) {
            let short = ellipsis(name, hdc, f, Style::Body, 66);
            text(hdc, f, 396, y, &short, Style::Body, INK);
            text_right(
                hdc,
                f,
                543,
                y,
                &price_text(*price, &self.app.settings_currency),
                Style::Body,
                INK,
            );
            if !gain.is_zero() {
                text_right(hdc, f, 613, y, &money(&self.app, *gain), Style::Body, INK);
            }
            y += 17;
        }
        self.section(hdc, 396, 353, "Aggiornamento Quotazioni in linea", 613);
        // La sezione è il comando: un clic chiede i prezzi, come il
        // collegamento dell'originale.
        self.hits.add(396, 353, 613, 368, Act::UpdateQuotes);
        let updated = if self.quotes_pending {
            "Aggiornamento in corso…".to_string()
        } else {
            match self.app.db.setting(QUOTES_UPDATED_KEY) {
                Some(stamp) => format!("Ultimo aggiornamento: {stamp}"),
                None => "Nessun ultimo aggiornamento".to_string(),
            }
        };
        text(hdc, f, 418, 366, &updated, Style::Small, GRAY);

        // colonna 3 — conti giornalieri, due gruppi
        let banks: Vec<Account> = self
            .app
            .accounts
            .iter()
            .filter(|a| a.kind == AccountKind::Bank)
            .cloned()
            .collect();
        self.account_group(hdc, 634, 82, &banks, false);
        self.account_group(hdc, 634, 189, &banks, true);

        // colonna 4 — promemoria e pagamenti
        self.section_icon(hdc, 872, 80, "Promemoria", 1089, Icon::Warning);
        text(
            hdc,
            f,
            890,
            104,
            "Analizza gli interessi economici",
            Style::Body,
            INK,
        );
        self.hits.add(888, 101, 1089, 116, Act::Go(Page::Reports));
        text(hdc, f, 890, 124, "Pagamenti scaduti", Style::Body, INK);
        self.hits.add(888, 121, 1089, 136, Act::Go(Page::Scheduled));

        self.section(hdc, 872, 160, "Pagamenti e depositi", 1089);
        text(hdc, f, 872, 180, "Scaduto", Style::Bold, RED);
        let scheduled = self.app.db.scheduled().unwrap_or_default();
        let mut overdue: Vec<&Scheduled> =
            scheduled.iter().filter(|s| s.due_date <= today).collect();
        overdue.sort_by_key(|s| s.due_date);
        let mut pay_y = 200;
        for item in overdue.iter().take(4) {
            text(
                hdc,
                f,
                872,
                pay_y,
                &date_it(item.due_date),
                Style::Body,
                INK,
            );
            self.hits
                .add(872, pay_y - 3, 1089, pay_y + 12, Act::Go(Page::Scheduled));
            let amount = money(&self.app, item.amount);
            let room = 1089 - measure(hdc, f, Style::Body, &amount) - 8 - 937;
            let name = ellipsis(&item.payee, hdc, f, Style::Body, room.max(40));
            text(hdc, f, 937, pay_y, &name, Style::Body, INK);
            text_right(hdc, f, 1089, pay_y, &amount, Style::Body, INK);
            pay_y += 19;
        }
        let link_y = 368;
        self.link(
            hdc,
            872,
            link_y,
            "Visualizza altri pagamenti e depositi",
            Act::Go(Page::Scheduled),
        );

        text(hdc, f, 872, 395, "Immissione automatica", Style::Bold, INK);
        // La serie che Money inserisce da sola: prima quelle marcate come
        // automatiche, altrimenti la prossima in scadenza, come fa l'originale
        // quando l'archivio non ha il contrassegno.
        let next = scheduled
            .iter()
            .filter(|s| s.auto)
            .min_by_key(|s| s.due_date)
            .or_else(|| scheduled.iter().min_by_key(|s| s.due_date));
        if let Some(item) = next {
            let y = 414;
            text(hdc, f, 872, y, &date_it(item.due_date), Style::Body, INK);
            let amount = money(&self.app, item.amount);
            text_right(hdc, f, 1089, y, &amount, Style::Body, INK);
            let label = format!("Trasferisci a: {}", item.payee);
            let room = (1089 - measure(hdc, f, Style::Body, &amount) - 10 - 937).max(50);
            for (i, line) in wrap_lines(hdc, f, &label, room, 3).iter().enumerate() {
                text(hdc, f, 937, y + 14 * i as i32, line, Style::Body, INK);
            }
        }

        // colonna 5 — annunci e consigli
        self.section_icon(hdc, 1110, 80, "Annunci", 1327, Icon::Globe);
        text(
            hdc,
            f,
            1110,
            102,
            "Click below to get the latest on personal",
            Style::Body,
            INK,
        );
        text(
            hdc,
            f,
            1110,
            115,
            "finance from MSN MoneyCentral.",
            Style::Body,
            INK,
        );
        text(
            hdc,
            f,
            1110,
            138,
            "Aggiorna informazioni via Internet",
            Style::Body,
            GREEN_DARK,
        );
        self.hits
            .add(1108, 135, 1320, 150, Act::OnlineMissing("MoneyCentral"));
        text(
            hdc,
            f,
            1132,
            152,
            "Nessun aggiornamento recente",
            Style::Small,
            GRAY,
        );
        self.section_icon(hdc, 1110, 180, "Consigli di Money", 1327, Icon::Tip);
        text(
            hdc,
            f,
            1110,
            203,
            "Consigli di Money",
            Style::Bold,
            0x0033_0000,
        );
        self.hits.add(1108, 200, 1200, 216, Act::Advice);
        text(hdc, f, 1110, 232, "Personalizza…", Style::Body, INK);
        self.hits.add(1108, 229, 1190, 244, Act::Advice);
        text(
            hdc,
            f,
            1110,
            258,
            "Grazie a Money è possibile ricevere consigli",
            Style::Body,
            INK,
        );
        text(
            hdc,
            f,
            1110,
            271,
            "personalizzati sulla gestione finanziaria.",
            Style::Body,
            INK,
        );
    }

    /// Sezioni scelte per la Panoramica Personalizzata: bit 0 operazioni,
    /// bit 1 centri, bit 2 conti preferiti, bit 3 annunci. Il valore 15 è la
    /// vista Base completa, così un archivio nuovo si apre come l'originale.
    fn home_sections(&self) -> u8 {
        self.app
            .db
            .setting("home_sections")
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(HOME_ALL_SECTIONS)
            & HOME_ALL_SECTIONS
    }

    /// Conti della colonna «Conti preferiti»: il conto scelto in Preferiti
    /// viene per primo; senza scelta restano i primi tre conti correnti, come
    /// nella cattura certificata.
    fn home_accounts(&self) -> Vec<Account> {
        let saved = self.app.db.setting("favorite_accounts").unwrap_or_default();
        let mut rows: Vec<Account> = saved
            .split(',')
            .filter_map(|value| value.trim().parse::<i64>().ok())
            .filter_map(|id| {
                self.app
                    .accounts
                    .iter()
                    .find(|account| account.id == id)
                    .cloned()
            })
            .fold(Vec::new(), |mut rows, account| {
                if rows.len() < 3 && !rows.iter().any(|row| row.id == account.id) {
                    rows.push(account);
                }
                rows
            });
        if !rows.is_empty() {
            return rows;
        }
        let favorite = self
            .app
            .db
            .setting("favorite_account")
            .and_then(|value| value.parse::<i64>().ok())
            .and_then(|id| self.app.accounts.iter().find(|account| account.id == id));
        if let Some(account) = favorite {
            rows.push(account.clone());
        }
        for account in self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
        {
            if rows.len() >= 3 {
                break;
            }
            if !rows.iter().any(|row| row.id == account.id) {
                rows.push(account.clone());
            }
        }
        if rows.is_empty() {
            rows.extend(self.app.accounts.iter().take(3).cloned());
        }
        rows.truncate(3);
        rows
    }
}

/// Saldo della Panoramica. La valuta sta dopo il numero perché è così che
/// `format_money` la scrive per tutti gli importi dell'applicazione.
fn saldo(app: &MoneyApp, value: Money) -> String {
    money(app, value)
}

/// Rettangolo puntinato del fuoco: un pixel ogni due, sulle quattro cornici.
/// L'originale lo disegna sul collegamento scelto della Panoramica Base.
fn dotted_rect(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32, color: u32) {
    let mut x = left;
    while x <= right {
        fill(
            hdc,
            Rect {
                left: x,
                top,
                right: x + 1,
                bottom: top + 1,
            },
            color,
        );
        fill(
            hdc,
            Rect {
                left: x,
                top: bottom,
                right: x + 1,
                bottom: bottom + 1,
            },
            color,
        );
        x += 2;
    }
    let mut y = top;
    while y <= bottom {
        fill(
            hdc,
            Rect {
                left,
                top: y,
                right: left + 1,
                bottom: y + 1,
            },
            color,
        );
        fill(
            hdc,
            Rect {
                left: right,
                top: y,
                right: right + 1,
                bottom: y + 1,
            },
            color,
        );
        y += 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Geometria misurata sulla cattura certificata `screenshots/orig/home.png`
    /// (1360x725, Panoramica Base del 26/10/2026) e verificata dal confronto
    /// al pixel descritto in `PARITA_HOME.md`: quattro colonne a 297 px di
    /// passo, filetto di 277, tabella dei saldi a 104/122 e rettangolo del
    /// fuoco 136..148. Se qualcuno riporta la pagina alle quote della vecchia
    /// Completa, questo test cade prima del confronto al pixel.
    #[test]
    fn la_panoramica_base_ha_le_misure_della_cattura() {
        assert_eq!(BASE_COLUMNS, [158, 455, 752, 1049]);
        assert_eq!(BASE_COLUMNS[1] - BASE_COLUMNS[0], 297);
        assert_eq!(BASE_COLUMNS[2] - BASE_COLUMNS[1], 297);
        assert_eq!(BASE_COLUMNS[3] - BASE_COLUMNS[2], 297);
        assert_eq!(BASE_RULE_WIDTH, 277);
        assert_eq!(BASE_SECTION_Y, 82);
        assert_eq!(BASE_AMOUNT_RIGHT, 1029);
        assert_eq!(BASE_TABLE_HEADER_Y, 104);
        assert_eq!(BASE_TABLE_ROW_Y, 122);
        assert_eq!((BASE_FOCUS_TOP, BASE_FOCUS_BOTTOM), (136, 148));
        assert_eq!(VIEW_HITS, [(229, 246), (248, 265), (268, 285)]);
    }

    /// L'originale scrive «649,28 €», non «€ 649,28»: la differenza non è
    /// solo estetica, è l'ordine di valuta e numero letto dalla cattura.
    #[test]
    fn i_saldi_della_panoramica_mettono_la_valuta_dopo_il_numero() {
        assert_eq!(format_money(Money::from_cents(64_928), "EUR"), "649,28 €");
        assert_eq!(format_money(Money::from_cents(-500), "EUR"), "-5,00 €");
        assert_eq!(
            format_money(Money::from_cents(450_000_000), "ITL"),
            "4.500.000,00 Lit"
        );
    }

    #[test]
    fn il_conto_preferito_viene_prima_nella_panoramica() {
        let app = crate::ui::app::headless_app();
        let bank = app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
            .nth(1)
            .or_else(|| {
                app.accounts
                    .iter()
                    .find(|account| account.kind == AccountKind::Bank)
            })
            .map(|account| account.id)
            .expect("archivio headless senza conti correnti");
        let shell = Shell::new(app);
        shell
            .app
            .db
            .set_setting("favorite_account", &bank.to_string())
            .unwrap();
        let rows = shell.home_accounts();
        assert_eq!(rows.first().map(|account| account.id), Some(bank));
    }

    #[test]
    fn i_tre_conti_preferiti_sono_letti_in_ordine() {
        let app = crate::ui::app::headless_app();
        let ids: Vec<i64> = app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
            .take(2)
            .map(|account| account.id)
            .collect();
        assert_eq!(ids.len(), 2, "servono due conti correnti nella fixture");
        let shell = Shell::new(app);
        shell
            .app
            .db
            .set_setting("favorite_accounts", &format!("{},{}", ids[1], ids[0]))
            .unwrap();
        let rows = shell.home_accounts();
        assert_eq!(
            rows.iter().map(|account| account.id).collect::<Vec<_>>(),
            vec![ids[1], ids[0]]
        );
    }

    #[test]
    fn la_panoramica_personalizzata_legge_le_sezioni_salvate() {
        let shell = Shell::new(crate::ui::app::headless_app());
        shell.app.db.set_setting("home_sections", "5").unwrap();
        assert_eq!(shell.home_sections(), 5);
        shell.app.db.set_setting("home_sections", "15").unwrap();
        assert_eq!(shell.home_sections(), HOME_ALL_SECTIONS);
    }
}
