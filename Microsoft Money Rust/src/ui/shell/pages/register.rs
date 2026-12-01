//! register — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------- Registro dei conti

    pub(super) fn paint_register(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let right = client.right - 10;
        let account_id = self.account;
        let account = account_id
            .and_then(|id| self.app.accounts.iter().find(|a| a.id == id))
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Registro".into());
        let balance = account_id
            .and_then(|id| self.app.db.balance(id).ok())
            .unwrap_or_default();
        let month = self.app.month.clone();
        let latest_month = self
            .register
            .iter()
            .map(|row| row.tx.date.format("%Y-%m").to_string())
            .max()
            .unwrap_or_else(|| month.clone());
        let display_month = if self
            .register
            .iter()
            .any(|row| row.tx.date.format("%Y-%m").to_string() == month)
        {
            month.clone()
        } else {
            latest_month
        };
        let mut inflow = Money::ZERO;
        let mut outflow = Money::ZERO;
        for row in &self.register {
            if row.tx.date.format("%Y-%m").to_string() != display_month {
                continue;
            }
            if row.tx.amount.0 < 0 {
                outflow += row.tx.amount.abs();
            } else {
                inflow += row.tx.amount;
            }
        }
        let count = self.register.len();
        let table_bottom = if self.show_entry { 512 } else { 690 };

        // ---------------------------------------------------------- testata
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 184,
            },
        );
        text(hdc, f, 176, 92, "REGISTRO DEI CONTI", Style::Label, ACCENT_DARK);
        text(hdc, f, 176, 108, &account, Style::Heading, INK);
        text(
            hdc,
            f,
            176,
            136,
            &format!(
                "{} movimenti · saldo {} · {}",
                count,
                money(&self.app, balance),
                month_label(&display_month)
            ),
            Style::Body,
            MUTED,
        );
        self.primary_button(
            hdc,
            Rect {
                left: 1120,
                top: 94,
                right: 1318,
                bottom: 122,
            },
            "Nuova operazione",
            Act::TxNew,
        );
        let toggle = if self.show_entry {
            "Nascondi moduli"
        } else {
            "Mostra moduli"
        };
        self.secondary_button(
            hdc,
            Rect {
                left: 1120,
                top: 130,
                right: 1318,
                bottom: 158,
            },
            toggle,
            Act::ToggleEntry,
        );

        // ------------------------------------------------------------ mese
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 196,
                right,
                bottom: 252,
            },
        );
        let kpis = [
            ("ENTRATE DEL MESE", inflow, POSITIVE),
            ("USCITE DEL MESE", outflow, NEGATIVE),
            ("SALDO ATTUALE", balance, INK),
        ];
        for (index, (label, value, color)) in kpis.iter().enumerate() {
            let x = 176 + index as i32 * 390;
            text(hdc, f, x, 212, label, Style::Label, MUTED);
            text(hdc, f, x, 228, &money(&self.app, *value), Style::Heading, *color);
        }

        // ---------------------------------------------------------- elenco
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 268,
                right,
                bottom: table_bottom,
            },
        );
        text(
            hdc,
            f,
            176,
            284,
            "Visualizza: tutte, per data",
            Style::Body,
            MUTED,
        );
        let count_text = format!("{count} movimenti");
        text_right(hdc, f, right - 20, 284, &count_text, Style::Small, MUTED);
        let header_y = 314;
        let header_rect = Rect {
            left: 166,
            top: header_y - 6,
            right: right - 16,
            bottom: header_y + 14,
        };
        fill(hdc, header_rect, SURFACE_MUTED);
        let heads: [(&str, i32, bool); 5] = [
            ("Data", 180, false),
            ("Beneficiario", 300, false),
            ("Categoria", 760, false),
            ("Importo", 1100, true),
            ("Saldo", right - 24, true),
        ];
        for (label, x, right_aligned) in heads {
            if right_aligned {
                text_right(hdc, f, x, header_y, label, Style::Small, MUTED);
            } else {
                text(hdc, f, x, header_y, label, Style::Small, MUTED);
            }
        }
        self.hits.add_labeled(
            166,
            header_y - 6,
            294,
            header_y + 14,
            Act::RegisterSort(1),
            "Data",
        );
        self.hits.add_labeled(
            294,
            header_y - 6,
            754,
            header_y + 14,
            Act::RegisterSort(2),
            "Beneficiario",
        );
        self.hits.add_labeled(
            754,
            header_y - 6,
            1090,
            header_y + 14,
            Act::RegisterSort(3),
            "Categoria",
        );
        self.hits.add_labeled(
            1090,
            header_y - 6,
            1224,
            header_y + 14,
            Act::RegisterSort(4),
            "Importo",
        );
        self.hits.add_labeled(
            1224,
            header_y - 6,
            right - 16,
            header_y + 14,
            Act::RegisterSort(6),
            "Saldo",
        );

        let row_h = 26;
        let view_top = header_y + 20;
        let view_bottom = table_bottom - 36;
        let visible_rows = ((view_bottom - view_top) / row_h).max(1) as usize;
        let mut ordered: Vec<(usize, TransactionView)> = self
            .register
            .iter()
            .cloned()
            .enumerate()
            .collect();
        ordered.sort_by(|a, b| {
            b.1.tx
                .date
                .cmp(&a.1.tx.date)
                .then(b.1.tx.id.cmp(&a.1.tx.id))
        });
        let first = (self.scroll.max(0) as usize / row_h as usize)
            .min(ordered.len().saturating_sub(visible_rows));
        let mut y = view_top;
        for (index, row) in ordered.iter().skip(first).take(visible_rows) {
            if y + row_h > view_bottom {
                break;
            }
            let selected = *index == self.register_selected;
            if selected {
                fill(
                    hdc,
                    Rect {
                        left: 166,
                        top: y + 1,
                        right: right - 16,
                        bottom: y + row_h - 1,
                    },
                    ACCENT_SOFT,
                );
            }
            let ink = y + 6;
            text(hdc, f, 180, ink + 1, &date_it(row.tx.date), Style::Small, MUTED);
            let payee = if row.tx.payee.is_empty() && !row.transfer_name.is_empty() {
                format!(
                    "{} : {}",
                    if row.tx.amount.0 < 0 {
                        "Trasferisci a"
                    } else {
                        "Trasferisci da"
                    },
                    row.transfer_name
                )
            } else {
                row.tx.payee.clone()
            };
            text(
                hdc,
                f,
                300,
                ink,
                &ellipsis(&payee, hdc, f, Style::Bold, 410),
                Style::Bold,
                INK,
            );
            let detail = if row.category_name.is_empty() {
                row.account_name.clone()
            } else {
                row.category_name.clone()
            };
            text(
                hdc,
                f,
                760,
                ink + 1,
                &ellipsis(&detail, hdc, f, Style::Small, 290),
                Style::Small,
                MUTED,
            );
            let amount = money(&self.app, row.tx.amount.abs());
            text_right(
                hdc,
                f,
                1100,
                ink,
                &amount,
                Style::Bold,
                if row.tx.amount.0 < 0 { NEGATIVE } else { POSITIVE },
            );
            text_right(
                hdc,
                f,
                right - 24,
                ink + 1,
                &money(&self.app, row.running_balance),
                Style::Small,
                MUTED,
            );
            self.hits.add_labeled(
                166,
                y,
                right - 16,
                y + row_h,
                Act::RegisterSelect(*index),
                "Riga del registro",
            );
            hline(hdc, 166, right - 16, y + row_h, BORDER);
            y += row_h;
        }
        if self.register.is_empty() {
            text_center(
                hdc,
                f,
                166,
                right - 16,
                view_top + 58,
                "Nessun movimento in questo conto",
                Style::Heading,
                MUTED,
            );
            text_center(
                hdc,
                f,
                166,
                right - 16,
                view_top + 84,
                "Registra la prima operazione per iniziare.",
                Style::Body,
                MUTED,
            );
            self.primary_button(
                hdc,
                Rect {
                    left: 590,
                    top: view_top + 104,
                    right: 770,
                    bottom: view_top + 132,
                },
                "Nuova operazione",
                Act::TxNew,
            );
        }
        hline(hdc, 166, right - 16, view_bottom + 4, BORDER);
        text(hdc, f, 176, view_bottom + 14, "Saldo conto", Style::Small, MUTED);
        text_right(
            hdc,
            f,
            right - 24,
            view_bottom + 12,
            &money(&self.app, balance),
            Style::Bold,
            if balance.0 < 0 { NEGATIVE } else { INK },
        );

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

    /// Pannello di inserimento compatto, con gli stessi campi e gli stessi
    /// comandi del registro Money.
    pub(super) fn paint_entry_panel(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let right = client.right - 10;
        let card = Rect {
            left: 156,
            top: 528,
            right,
            bottom: 708,
        };
        self.soft_card(hdc, card);
        let entry = self.register_entry.clone();
        let tabs = ["Preleva", "Deposito", "Trasferimento"];
        for (kind, label) in tabs.into_iter().enumerate() {
            let x = 176 + kind as i32 * 126;
            let rect = Rect {
                left: x,
                top: 540,
                right: x + 116,
                bottom: 566,
            };
            if entry.kind == kind {
                self.primary_button(hdc, rect, label, Act::RegisterTab(kind));
            } else {
                self.secondary_button(hdc, rect, label, Act::RegisterTab(kind));
            }
        }
        let actions = [
            ("Nuovo", Act::TxNew),
            ("Modifica", Act::TxEdit(self.register_selected)),
            ("Preleva frequenti", Act::FrequentWithdraw),
            ("Opzioni…", Act::Options),
        ];
        for (index, (label, act)) in actions.into_iter().enumerate() {
            let x = 640 + index as i32 * 112;
            text(hdc, f, x, 548, label, Style::Body, ACCENT_DARK);
            self.hits.add_labeled(x, 540, x + 100, 564, act, label);
        }
        let fields = [
            (0, "Num.", 0, 0),
            (2, "Importo", 1, 0),
            (1, "Data", 2, 0),
            (5, "Note", 0, 1),
            (3, "Pagare a", 1, 1),
            (4, "Categoria", 2, 1),
        ];
        for (index, label, row, column) in fields {
            let x = if column == 0 { 176 } else { 700 };
            let field_x = if column == 0 { 286 } else { 840 };
            let field_w = if column == 0 { 360 } else { 330 };
            let y = 584 + row * 28;
            text(hdc, f, x, y + 4, label, Style::Small, MUTED);
            let rect = Rect {
                left: field_x,
                top: y,
                right: field_x + field_w,
                bottom: y + 22,
            };
            self.entry_field(hdc, rect, entry.focus == Some(index));
            let shown = ellipsis(entry.value(index), hdc, f, Style::Body, field_w - 16);
            text(hdc, f, field_x + 8, y + 4, &shown, Style::Body, INK);
            self.hits
                .add_labeled(field_x, y, field_x + field_w, y + 22, Act::EntryFocus(index), label);
        }
        let account_label = if entry.kind == 2 {
            "Conto destinazione"
        } else {
            "IVA"
        };
        let extra = if entry.kind == 2 {
            entry.value(6).to_string()
        } else {
            entry.value(6).to_string()
        };
        let extra_rect = Rect {
            left: 1190,
            top: 584,
            right: 1318,
            bottom: 606,
        };
        self.entry_field(hdc, extra_rect, entry.focus == Some(6));
        let extra_shown = if extra.is_empty() {
            account_label.to_string()
        } else {
            ellipsis(&extra, hdc, f, Style::Body, 112)
        };
        text(
            hdc,
            f,
            1198,
            588,
            &extra_shown,
            Style::Body,
            if extra.is_empty() { MUTED } else { INK },
        );
        self.hits.add_labeled(
            1190,
            584,
            1318,
            606,
            Act::EntryFocus(6),
            account_label,
        );
        self.primary_button(
            hdc,
            Rect {
                left: 1180,
                top: 548,
                right: 1318,
                bottom: 576,
            },
            "Registra",
            Act::EntrySave,
        );
        if !self.status.is_empty() {
            text(
                hdc,
                f,
                176,
                690,
                &ellipsis(&self.status, hdc, f, Style::Small, 900),
                Style::Small,
                MUTED,
            );
        }
        text(
            hdc,
            f,
            1040,
            690,
            "Invio registra · Tab cambia campo",
            Style::Small,
            MUTED,
        );
    }

    fn entry_field(&self, hdc: Hdc, rect: Rect, focused: bool) {
        Canvas::new(hdc, self.fonts).round_rect(
            rect,
            6,
            SURFACE,
            if focused { ACCENT } else { BORDER },
        );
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
            let mut tx =
                Transaction::new(source, date, if entry.kind == 1 { amount } else { -amount });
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
                self.status = "La categoria non applica l'IVA: togliere l'importo IVA.".into();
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
        let before = shell
            .app
            .db
            .transactions(&TxFilter::default())
            .unwrap()
            .len();
        shell.register_entry.focus = Some(2);
        shell.register_entry.date = "01/01/2026".into();
        shell.register_entry.amount = "12,34".into();
        shell.register_entry.payee = "Prova L1".into();
        shell.register_entry.memo = "scritto dalla tastiera".into();
        assert!(shell.entry_save());
        let after = shell
            .app
            .db
            .transactions(&TxFilter::default())
            .unwrap()
            .len();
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
        let incoming = shell
            .app
            .db
            .transaction(incoming)
            .unwrap()
            .expect("entrata");
        assert!(outgoing.amount.0 < 0);
        assert!(incoming.amount.0 > 0);
        assert_eq!(incoming.transfer_account_id, Some(outgoing.id));
    }

    #[test]
    fn il_pannello_calcola_l_iva_della_categoria_e_la_salva() {
        let mut shell = registro();
        let mut category =
            crate::model::Category::new("Fatture IVA", crate::model::CategoryKind::Income, None);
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
        let mut category =
            crate::model::Category::new("Fatture IVA", crate::model::CategoryKind::Income, None);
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
        let before = shell
            .app
            .db
            .transactions(&TxFilter::default())
            .unwrap()
            .len();
        shell.register_entry.focus = Some(6);
        shell.register_entry.date = "01/01/2026".into();
        shell.register_entry.amount = "12,34".into();
        shell.register_entry.vat = "2,00".into();
        assert!(shell.entry_save());
        let after = shell
            .app
            .db
            .transactions(&TxFilter::default())
            .unwrap()
            .len();
        assert_eq!(
            after, before,
            "l'operazione con IVA non applicabile non si salva"
        );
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
