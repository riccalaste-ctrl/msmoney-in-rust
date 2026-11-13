//! register — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------- Registro dei conti

    pub(super) fn paint_register(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;

        // riga di filtro sopra la griglia
        text(hdc, f, 174, 62, "Visualizza: tutte, per data", Style::Body, INK);
        fill(hdc, Rect { left: 1213, top: 56, right: 1225, bottom: 68 }, WHITE);
        hline(hdc, 1213, 1225, 56, HDR_EDGE);
        hline(hdc, 1213, 1225, 67, HDR_EDGE);
        vline(hdc, 1213, 56, 68, HDR_EDGE);
        vline(hdc, 1224, 56, 68, HDR_EDGE);
        let toggle = "Mostra moduli operazione";
        text(hdc, f, 1230, 56, toggle, Style::Body, INK);
        if self.show_entry {
            text(hdc, f, 1215, 57, "X", Style::Small, INK);
        }
        // Il controllo comprende anche l'etichetta, non solo il quadratino:
        // l'utente clicca la scritta, non un bersaglio di 12 px.
        self.hits.add(
            1213,
            56,
            1230 + measure(hdc, f, Style::Body, toggle),
            68,
            Act::ToggleEntry,
        );

        // intestazione della griglia
        let top = 86;
        fill(
            hdc,
            Rect { left: 160, top, right: client.right - 10, bottom: 102 },
            HDR_BAND,
        );
        hline(hdc, 160, client.right - 10, 102, HDR_EDGE);
        text(hdc, f, 205, 90, "Num.", Style::Body, INK);
        text(hdc, f, 346, 90, "Data", Style::Body, INK);
        text(hdc, f, 542, 90, "Beneficiario", Style::Body, INK);
        text(hdc, f, 714, 90, "C", Style::Body, INK);
        text(hdc, f, 797, 90, "Pagamento", Style::Body, INK);
        text(hdc, f, 986, 90, "Deposito", Style::Body, INK);
        text(hdc, f, 1203, 90, "Saldo", Style::Body, INK);
        // Le intestazioni ordinano la griglia, come nell'originale; il verso
        // si inverte al secondo clic sulla stessa colonna.
        self.hits.add_labeled(160, 86, 340, 102, Act::RegisterSort(0), "Num.");
        self.hits.add_labeled(340, 86, 536, 102, Act::RegisterSort(1), "Data");
        self.hits.add_labeled(536, 86, 710, 102, Act::RegisterSort(2), "Beneficiario");
        self.hits.add_labeled(710, 86, 793, 102, Act::RegisterSort(3), "C");
        self.hits.add_labeled(793, 86, 982, 102, Act::RegisterSort(4), "Pagamento");
        self.hits.add_labeled(982, 86, 1199, 102, Act::RegisterSort(5), "Deposito");
        self.hits.add_labeled(1199, 86, client.right - 10, 102, Act::RegisterSort(6), "Saldo");

        // righe
        let view_top = REGISTER_TOP;
        let view_bottom = 476;
        let first = self.scroll / ROW_HEIGHT;
        let mut index = first as usize;
        let mut y = view_top - (self.scroll % ROW_HEIGHT);
        while y + ROW_HEIGHT <= view_bottom && index < self.register.len() {
            let row = self.register[index].clone();
            if y + ROW_HEIGHT > view_top {
                let selected = index == self.register_selected;
                fill(
                    hdc,
                    Rect { left: 160, top: y, right: client.right - 10, bottom: y + ROW_HEIGHT },
                    if selected { 0x00CD_E0F5 } else { ROW_BG },
                );
                self.hits.add_labeled(
                    160,
                    y,
                    client.right - 10,
                    y + ROW_HEIGHT,
                    Act::RegisterSelect(index),
                    "Riga del registro",
                );
                hline(hdc, 160, client.right - 10, y + ROW_HEIGHT - 1, GRID);
                let tx = &row.tx;
                text_right(hdc, f, 337, y + 3, &date_it(tx.date), Style::Body, INK);
                // I trasferimenti non hanno un beneficiario scritto: Money
                // compone la riga dal conto di contropartita.
                let label = if tx.payee.is_empty() && !row.transfer_name.is_empty() {
                    let verso = if tx.amount.0 < 0 { "Trasferisci a : " } else { "Trasferisci da : " };
                    format!("{verso}{}", row.transfer_name)
                } else {
                    tx.payee.clone()
                };
                let payee = ellipsis(&label, hdc, f, Style::Body, 250);
                text(hdc, f, 439, y + 3, &payee, Style::Body, INK);
                if tx.cleared {
                    text(hdc, f, 714, y + 3, "C", Style::Body, INK);
                }
                if tx.amount.0 < 0 {
                    let amount = money(&self.app, tx.amount.abs());
                    text_right(hdc, f, 920, y + 3, &amount, Style::Body, INK);
                } else {
                    let amount = money(&self.app, tx.amount);
                    text_right(hdc, f, 1094, y + 3, &amount, Style::Body, INK);
                }
                let balance = money(&self.app, row.running_balance);
                text_right(hdc, f, 1324, y + 3, &balance, Style::Body, INK);
            }
            y += ROW_HEIGHT;
            index += 1;
        }

        // piè di pagina con i due saldi
        hline(hdc, 160, client.right - 10, 476, GRID);
        let balance = self
            .account
            .and_then(|id| self.app.db.balance(id).ok())
            .unwrap_or_default();
        text(hdc, f, 160, 490, "Saldo odierno:", Style::Body, INK);
        text_right(hdc, f, 633, 492, &money(&self.app, balance), Style::Body, INK);
        text_right(hdc, f, 1010, 492, "Saldo finale:", Style::Body, INK);
        text_right(hdc, f, 1320, 492, &money(&self.app, balance), Style::Body, INK);
        let euro = self.convert_euro(balance);
        text_right(hdc, f, 633, 506, &euro, Style::Small, GRAY);
        text_right(hdc, f, 1320, 506, &euro, Style::Small, GRAY);

        if self.show_entry {
            self.paint_entry_panel(hdc, client);
        }
    }

    pub(super) fn convert_euro(&self, value: Money) -> String {
        if self.app.settings_currency == "EUR" {
            return format_money(value, "EUR");
        }
        // La conversione che mostrava Money nel piè di pagina usa i cambi
        // dell'archivio: il tasso fisso per la lira, quello storico per le
        // altre valute base.
        let eur = self
            .app
            .db
            .convert_currency(value, &self.app.settings_currency, "EUR", 1.0)
            .unwrap_or_else(|_| {
                crate::engine::currency::convert(value, &self.app.settings_currency, "EUR", 1.0)
            });
        format_money(eur, "EUR")
    }

    /// Pannello di inserimento sotto il registro: linguette, pulsanti e campi.
    pub(super) fn paint_entry_panel(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let top = 528;
        fill(
            hdc,
            Rect { left: 160, top: top - 10, right: client.right - 10, bottom: client.bottom },
            CREAM,
        );
        // linguette: riquadri bianchi con la scritta dentro
        let tabs = [("Preleva", 160, 337), ("Deposito", 385, 530), ("Trasferimento", 562, 866)];
        for (kind, (label, left, right)) in tabs.into_iter().enumerate() {
            let tab_top = top - 12;
            fill(
                hdc,
                Rect { left, top: tab_top, right, bottom: top + 6 },
                if self.register_entry.kind == kind { 0x00F7_F3E4 } else { WHITE },
            );
            hline(hdc, left, right, tab_top, GRID);
            hline(hdc, left, right, top + 5, GRID);
            vline(hdc, left, tab_top, top + 6, GRID);
            vline(hdc, right - 1, tab_top, top + 6, GRID);
            text(hdc, f, left + 8, tab_top + 4, label, Style::Body, INK);
            self.hits.add_labeled(
                left,
                tab_top,
                right,
                top + 6,
                Act::RegisterTab(kind),
                label,
            );
        }

        // pulsanti
        let fields_y = top + 20;
        let buttons = [
            ("Nuovo", 174, 314, Act::TxNew),
            ("Modifica", 322, 456, Act::TxEdit(self.register_selected)),
        ];
        for (label, left, right, act) in buttons {
            fill(hdc, Rect { left, top: fields_y, right, bottom: fields_y + 16 }, WHITE);
            hline(hdc, left, right, fields_y, GRID);
            hline(hdc, left, right, fields_y + 15, GRID);
            text(hdc, f, left + 4, fields_y + 3, label, Style::Body, INK);
            self.hits.add(left, fields_y, right, fields_y + 16, act);
        }
        fill(hdc, Rect { left: 480, top: fields_y, right: 810, bottom: fields_y + 16 }, WHITE);
        hline(hdc, 480, 810, fields_y + 15, GRID);
        text(hdc, f, 484, fields_y + 3, "Preleva frequenti", Style::Body, INK);
        self.hits.add_labeled(
            480,
            fields_y,
            810,
            fields_y + 16,
            Act::FrequentWithdraw,
            "Preleva frequenti",
        );
        fill(hdc, Rect { left: 835, top: fields_y, right: 983, bottom: fields_y + 16 }, WHITE);
        hline(hdc, 835, 983, fields_y + 15, GRID);
        text(hdc, f, 839, fields_y + 3, "Opzioni…", Style::Body, GRAY);
        self.hits.add(835, fields_y, 983, fields_y + 16, Act::Options);

        let entry = self.register_entry.clone();
        // Campi bianchi del pannello: i valori vengono dallo stato, non da
        // didascalie. Il clic porta il fuoco e la tastiera scrive nel campo.
        let mut fields = vec![
            (0, 1090, 1200, fields_y, "Num."),
            (1, 1090, 1200, fields_y + 20, "Data"),
            (2, 1035, 1200, fields_y + 45, "Importo"),
            (3, 250, 1010, fields_y + 57, "Pagare a"),
            (4, 250, 1010, fields_y + 75, "Categoria"),
            (5, 250, 1010, fields_y + 93, "Note"),
        ];
        if entry.kind == 2 {
            fields.push((6, 250, 960, fields_y + 111, "Conto destinazione"));
        } else {
            fields.push((6, 1035, 1200, fields_y + 81, "IVA"));
        }
        for (index, left, right, row, label) in fields {
            fill(hdc, Rect { left, top: row, right, bottom: row + 16 }, WHITE);
            hline(hdc, left, right, row, HDR_EDGE);
            hline(hdc, left, right, row + 15, HDR_EDGE);
            vline(hdc, left, row, row + 16, HDR_EDGE);
            vline(hdc, right - 1, row, row + 16, HDR_EDGE);
            let shown = entry.value(index);
            let clipped = ellipsis(shown, hdc, f, Style::Body, right - left - 12);
            text(hdc, f, left + 5, row + 3, &clipped, Style::Body, INK);
            if entry.focus == Some(index) {
                let caret = left + 6 + measure(hdc, f, Style::Body, shown).min(right - left - 12);
                fill(hdc, Rect { left: caret, top: row + 3, right: caret + 1, bottom: row + 14 }, INK);
            }
            self.hits.add_labeled(left, row, right, row + 16, Act::EntryFocus(index), label);
        }

        text(hdc, f, 1035, fields_y + 3, "Num.:", Style::Body, INK);
        text(hdc, f, 1035, fields_y + 23, "Data:", Style::Body, INK);
        text(hdc, f, 1000, fields_y + 48, "Importo:", Style::Body, INK);
        if entry.kind == 2 {
            text(hdc, f, 174, fields_y + 114, "Conto dest.:", Style::Body, INK);
        } else {
            text(hdc, f, 1000, fields_y + 84, "IVA:", Style::Body, INK);
        }

        text(hdc, f, 174, fields_y + 60, "Pagare a:", Style::Body, INK);
        text(hdc, f, 174, fields_y + 78, "Categoria:", Style::Body, INK);
        text(hdc, f, 174, fields_y + 96, "Note:", Style::Body, INK);

        self.action_button(hdc, 1035, fields_y + 111, 165, "Registra", Act::EntrySave);
        text(hdc, f, 174, client.bottom - 20, "Invio registra · Tab cambia campo", Style::Small, MUTED);
        if !self.status.is_empty() {
            text(hdc, f, 420, client.bottom - 20, &ellipsis(&self.status, hdc, f, Style::Small, 550), Style::Small, MUTED);
        }

        text_right(hdc, f, client.right - 20, client.bottom - 26, "Preleva", Style::Title, 0x00E4_E4E4);
    }

    pub(in crate::ui::shell) fn entry_active(&self) -> bool {
        self.page == Page::Register && self.show_entry && self.register_entry.focus.is_some()
    }

    /// Aliquota della categoria scritta nel pannello (0 = nessuna IVA).
    fn entry_vat_rate(&self) -> f64 {
        let name = self.register_entry.category.trim();
        if name.is_empty() {
            return 0.0;
        }
        self.categories
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name))
            .map(|c| c.vat_rate)
            .unwrap_or(0.0)
    }

    /// Mostra nel campo IVA il calcolo dal lordo, senza toccare l'archivio:
    /// l'override manuale resta quello che l'utente scrive dopo.
    fn refresh_entry_vat(&mut self) {
        if self.register_entry.kind == 2 {
            self.register_entry.vat.clear();
            return;
        }
        let rate = self.entry_vat_rate();
        if rate <= 0.0 {
            self.register_entry.vat.clear();
            return;
        }
        let Some(amount) = crate::money::parse_amount(&self.register_entry.amount) else {
            return;
        };
        if let Some(vat) = crate::model::vat_from_gross(amount, rate) {
            let shown = format_money(vat, &self.app.settings_currency);
            self.register_entry.vat = shown
                .split_whitespace()
                .next()
                .unwrap_or(&shown)
                .to_string();
            self.register_entry.vat_auto = true;
        }
    }

    /// Tasti del pannello: Tab cambia campo, Invio registra, Esc lascia il
    /// pannello. Il pannello non è un modulo separato: la pagina resta visibile
    /// e il record compare nella griglia appena salvato.
    pub(in crate::ui::shell) fn entry_key(&mut self, code: usize) -> bool {
        if !self.entry_active() {
            return false;
        }
        match code {
            0x1B => {
                self.register_entry.focus = None;
                true
            }
            0x0D => self.entry_save(),
            0x09 => {
                // Lasciando Importo o Categoria l'IVA si ricalcola dal lordo,
                // come nell'originale; il valore resta modificabile a mano.
                if matches!(self.register_entry.focus, Some(2) | Some(4)) {
                    self.refresh_entry_vat();
                }
                let last = 6;
                let next = self
                    .register_entry
                    .focus
                    .map(|focus| if focus >= last { 0 } else { focus + 1 })
                    .unwrap_or(0);
                self.register_entry.focus = Some(next);
                self.register_entry.replace = true;
                true
            }
            0x08 => {
                if let Some(field) = self
                    .register_entry
                    .focus
                    .and_then(|focus| self.register_entry.value_mut(focus))
                {
                    field.pop();
                }
                if self.register_entry.focus == Some(6) {
                    self.register_entry.vat_auto = false;
                }
                true
            }
            _ => false,
        }
    }

    pub(in crate::ui::shell) fn entry_char(&mut self, ch: char) -> bool {
        if !self.entry_active() || ch.is_control() {
            return false;
        }
        let Some(focus) = self.register_entry.focus else {
            return false;
        };
        let replace = std::mem::take(&mut self.register_entry.replace);
        let kind = self.register_entry.kind;
        let Some(field) = self.register_entry.value_mut(focus) else {
            return false;
        };
        if replace {
            field.clear();
        }
        let accepted = match focus {
            1 => ch.is_ascii_digit() || ch == '/',
            2 => ch.is_ascii_digit() || ch == ',' || ch == '.' || ch == '-',
            6 if kind != 2 => ch.is_ascii_digit() || ch == ',' || ch == '.' || ch == '-',
            _ => !ch.is_control(),
        };
        if accepted && field.len() < 70 {
            field.push(ch);
        }
        if focus == 6 {
            self.register_entry.vat_auto = false;
        }
        self.status.clear();
        true
    }

    /// Scrive nell'archivio i valori del pannello. La categoria e il conto di
    /// destinazione si cercano per nome: un nome inesistente non viene
    /// ignorato in silenzio.
    pub(in crate::ui::shell) fn entry_save(&mut self) -> bool {
        let entry = self.register_entry.clone();
        let date = match entry_date(&entry.date) {
            Some(date) => date,
            None => {
                self.status = "Data non valida: usare gg/mm/aaaa.".into();
                return true;
            }
        };
        let amount = match crate::money::parse_amount(&entry.amount) {
            Some(amount) if !amount.is_zero() => amount.abs(),
            _ => {
                self.status = "Importo non valido o zero.".into();
                return true;
            }
        };
        let source = self
            .account
            .or_else(|| {
                self.app
                    .accounts
                    .iter()
                    .find(|a| a.kind == AccountKind::Bank)
                    .map(|a| a.id)
            })
            .or_else(|| self.app.accounts.first().map(|a| a.id));
        let Some(source) = source else {
            self.status = "Nessun conto disponibile: crearne uno da Imposta conti.".into();
            return true;
        };
        let category = if entry.category.trim().is_empty() {
            None
        } else {
            match self
                .categories
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(entry.category.trim()))
            {
                Some(category) => Some(category.id),
                None => {
                    self.status = format!("Categoria «{}» inesistente.", entry.category.trim());
                    return true;
                }
            }
        };

        let saved = if entry.kind == 2 {
            let Some(destination) = self
                .app
                .accounts
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(entry.destination.trim()))
                .map(|a| a.id)
            else {
                self.status = "Conto di destinazione inesistente: scriverne il nome esatto.".into();
                return true;
            };
            self.save_transfer(
                source,
                destination,
                date,
                amount,
                &entry.payee,
                &entry.number,
                &entry.memo,
            )
        } else {
            let mut tx = Transaction::new(
                source,
                date,
                if entry.kind == 1 { amount } else { -amount },
            );
            tx.number = entry.number.trim().to_string();
            tx.payee = entry.payee.trim().to_string();
            tx.category_id = category;
            tx.memo = entry.memo.trim().to_string();
            let rate = category
                .and_then(|id| self.categories.iter().find(|c| c.id == id))
                .map(|c| c.vat_rate)
                .unwrap_or(0.0);
            let typed = crate::money::parse_amount(&entry.vat).unwrap_or(Money::ZERO);
            if rate > 0.0 {
                if typed.is_zero() || entry.vat_auto {
                    tx.recalculate_vat(rate);
                } else {
                    tx.set_vat_user(typed);
                }
            } else if !typed.is_zero() && !entry.vat_auto {
                self.status =
                    "La categoria non applica l'IVA: togliere l'importo IVA.".into();
                return true;
            }
            self.app
                .db
                .save_transaction(&mut tx)
                .map(|_| tx.id)
                .map_err(|e| format!("Operazione non salvata: {e}"))
        };

        match saved {
            Ok(id) => {
                self.register_selected_id = Some(id);
                self.tx_selected_id = Some(id);
                self.load_register();
                self.reload();
                self.register_entry = RegisterEntry::new();
                self.status = format!("Operazione registrata: {}", date_it(date));
            }
            Err(error) => self.status = error,
        }
        true
    }
}

fn entry_date(text: &str) -> Option<NaiveDate> {
    let mut parts = text.split(['/', '.', '-']);
    let day = parts.next()?.trim().parse::<u32>().ok()?;
    let month = parts.next()?.trim().parse::<u32>().ok()?;
    let mut year = parts.next()?.trim().parse::<i32>().ok()?;
    if year < 100 {
        year += 2000;
    }
    NaiveDate::from_ymd_opt(year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registro() -> Shell {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.activate(Act::Go(Page::Register));
        assert!(!shell.register.is_empty(), "il registro di prova è vuoto");
        shell
    }

    #[test]
    fn le_linguette_aprono_il_tipo_di_operazione_scelto() {
        let mut shell = registro();
        for (kind, expected) in [(0, 0), (1, 1), (2, 2)] {
            shell.form = None;
            assert!(shell.activate(Act::RegisterTab(kind)));
            let form = shell.form.as_ref().expect("modulo operazione");
            assert_eq!(form.kind, FormKind::TxNew);
            assert_eq!(form.fields[0].index, expected);
        }
    }

    #[test]
    fn preleva_frequenti_apre_un_prelievo() {
        let mut shell = registro();
        assert!(shell.activate(Act::FrequentWithdraw));
        let form = shell.form.as_ref().expect("modulo prelievo");
        assert_eq!(form.kind, FormKind::TxNew);
        assert_eq!(form.fields[0].index, 0);
    }

    #[test]
    fn le_intestazioni_ordinano_e_il_secondo_clic_inverte() {
        let mut shell = registro();
        assert!(shell.activate(Act::RegisterSort(1)));
        let ascending: Vec<(NaiveDate, i64)> = shell
            .register
            .iter()
            .map(|row| (row.tx.date, row.tx.id))
            .collect();
        assert!(ascending.windows(2).all(|pair| pair[0] <= pair[1]));

        assert!(shell.activate(Act::RegisterSort(1)));
        let descending: Vec<(NaiveDate, i64)> = shell
            .register
            .iter()
            .map(|row| (row.tx.date, row.tx.id))
            .collect();
        assert!(descending.windows(2).all(|pair| pair[0] >= pair[1]));
    }

    #[test]
    fn la_riga_scelta_resta_la_stessa_dopo_un_ordinamento() {
        let mut shell = registro();
        shell.activate(Act::RegisterSelect(2));
        let id = shell.register[2].tx.id;
        shell.activate(Act::RegisterSort(2));
        assert_eq!(shell.register_selected_id, Some(id));
        assert_eq!(shell.register[shell.register_selected].tx.id, id);
        let visible = ((476 - REGISTER_TOP) / ROW_HEIGHT) as usize;
        let first = shell.scroll as usize / ROW_HEIGHT as usize;
        assert!(shell.register_selected >= first);
        assert!(shell.register_selected < first + visible);
        assert!(shell.activate(Act::TxEdit(shell.register_selected)));
        assert_eq!(shell.form.as_ref().expect("modulo modifica").target, id);
    }

    #[test]
    fn l_eliminazione_agisce_sulla_riga_scelta() {
        let mut shell = registro();
        shell.activate(Act::RegisterSelect(1));
        let id = shell.register[1].tx.id;
        assert!(shell.activate(Act::TxDelete(0)));
        assert!(shell.app.db.transaction(id).unwrap().is_none());
        assert_ne!(shell.register_selected_id, Some(id));
    }

    #[test]
    fn i_campi_del_pannello_ricevono_la_tastiera() {
        let mut shell = registro();
        shell.activate(Act::EntryFocus(2));
        assert_eq!(shell.register_entry.focus, Some(2));
        for ch in "7,50".chars() {
            assert!(shell.entry_char(ch));
        }
        assert_eq!(shell.register_entry.amount, "7,50");
        assert!(shell.entry_key(0x09));
        assert_eq!(shell.register_entry.focus, Some(3));
    }

    #[test]
    fn il_pannello_salva_i_campi_digitati_nell_archivio() {
        let mut shell = registro();
        let before = shell.app.db.transactions(&TxFilter::default()).unwrap().len();
        shell.register_entry.focus = Some(2);
        shell.register_entry.date = "01/01/2026".into();
        shell.register_entry.amount = "12,34".into();
        shell.register_entry.payee = "Prova L1".into();
        shell.register_entry.memo = "scritto dalla tastiera".into();
        assert!(shell.entry_save());
        let after = shell.app.db.transactions(&TxFilter::default()).unwrap().len();
        assert_eq!(after, before + 1);
        let id = shell.register_selected_id.expect("riga salvata");
        let tx = shell.app.db.transaction(id).unwrap().expect("operazione");
        assert_eq!(tx.payee, "Prova L1");
        assert_eq!(tx.memo, "scritto dalla tastiera");
        assert_eq!(tx.amount, Money::from_cents(-1_234));
    }

    #[test]
    fn il_trasferimento_salva_entrambi_i_lati() {
        let mut shell = registro();
        let destination = shell
            .app
            .accounts
            .iter()
            .find(|account| Some(account.id) != shell.account)
            .map(|account| account.name.clone())
            .expect("secondo conto");
        shell.register_entry.kind = 2;
        shell.register_entry.focus = Some(2);
        shell.register_entry.amount = "5,00".into();
        // L'indice 6 del trasferimento è il conto destinazione: deve accettare
        // lettere e spazi, non solo cifre come il campo IVA.
        shell.register_entry.focus = Some(6);
        for ch in destination.chars() {
            assert!(shell.entry_char(ch));
        }
        assert_eq!(shell.register_entry.destination, destination);
        assert!(shell.entry_save());
        let outgoing = shell
            .app
            .db
            .transaction(shell.register_selected_id.expect("trasferimento"))
            .unwrap()
            .expect("operazione");
        let incoming = outgoing.transfer_account_id.expect("contropartita");
        let incoming = shell.app.db.transaction(incoming).unwrap().expect("entrata");
        assert!(outgoing.amount.0 < 0);
        assert!(incoming.amount.0 > 0);
        assert_eq!(incoming.transfer_account_id, Some(outgoing.id));
    }

    #[test]
    fn il_pannello_calcola_l_iva_della_categoria_e_la_salva() {
        let mut shell = registro();
        let mut category = crate::model::Category::new(
            "Fatture IVA",
            crate::model::CategoryKind::Income,
            None,
        );
        category.vat_rate = 20.0;
        shell.app.db.save_category(&mut category).unwrap();
        shell.categories = shell.app.db.categories().unwrap();
        shell.register_entry.kind = 1;
        shell.register_entry.focus = Some(2);
        shell.register_entry.date = "01/01/2026".into();
        shell.register_entry.amount = "1.234.567,00".into();
        shell.register_entry.category = "Fatture IVA".into();
        assert!(shell.entry_key(0x09));
        assert_eq!(shell.register_entry.vat, "205.761,17");
        assert!(shell.entry_save());
        let id = shell.register_selected_id.expect("riga salvata");
        let tx = shell.app.db.transaction(id).unwrap().expect("operazione");
        assert_eq!(tx.vat, Some(Money::from_cents(20_576_117)));
        assert_eq!(tx.vat_user, None);
    }

    #[test]
    fn il_pannello_salva_l_iva_scritta_a_mano_in_entrambi_i_campi() {
        let mut shell = registro();
        let mut category = crate::model::Category::new(
            "Fatture IVA",
            crate::model::CategoryKind::Income,
            None,
        );
        category.vat_rate = 20.0;
        shell.app.db.save_category(&mut category).unwrap();
        shell.categories = shell.app.db.categories().unwrap();
        shell.register_entry.kind = 1;
        shell.register_entry.focus = Some(6);
        shell.register_entry.date = "01/01/2026".into();
        shell.register_entry.amount = "1.234.567,00".into();
        shell.register_entry.category = "Fatture IVA".into();
        shell.register_entry.vat = "250.000,00".into();
        assert!(shell.entry_save());
        let id = shell.register_selected_id.expect("riga salvata");
        let tx = shell.app.db.transaction(id).unwrap().expect("operazione");
        assert_eq!(tx.vat, Some(Money::from_units(250_000)));
        assert_eq!(tx.vat_user, Some(Money::from_units(250_000)));
    }

    #[test]
    fn il_pannello_rifiuta_l_iva_di_una_categoria_senza_aliquota() {
        let mut shell = registro();
        let before = shell.app.db.transactions(&TxFilter::default()).unwrap().len();
        shell.register_entry.focus = Some(6);
        shell.register_entry.date = "01/01/2026".into();
        shell.register_entry.amount = "12,34".into();
        shell.register_entry.vat = "2,00".into();
        assert!(shell.entry_save());
        let after = shell.app.db.transactions(&TxFilter::default()).unwrap().len();
        assert_eq!(after, before, "l'operazione con IVA non applicabile non si salva");
        assert!(
            shell.status.contains("non applica l'IVA"),
            "stato inatteso: {}",
            shell.status
        );
    }

    #[test]
    fn mostra_moduli_apre_e_chiude_il_pannello() {
        let mut shell = registro();
        assert!(shell.show_entry);
        shell.activate(Act::ToggleEntry);
        assert!(!shell.show_entry);
        shell.activate(Act::ToggleEntry);
        assert!(shell.show_entry);
    }
}
