//! transactions — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------------------ Scadenze

    // La pagina Pagamenti ha un modulo suo (`shell/pagamenti.rs`): tabella,
    // barra dei comandi e banda dei saldi hanno misure proprie e non passano
    // da questo file.

    // ----------------------------------------------------- Tutte le operazioni

    pub(super) fn paint_transactions(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 20;
        let bottom = client.bottom;
        let account_label = self
            .tx_account
            .and_then(|id| self.app.accounts.iter().find(|a| a.id == id))
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Tutti i conti".into());
        let count = self.transactions.len();
        let income: Money = self
            .transactions
            .iter()
            .filter(|v| v.tx.amount.0 > 0)
            .map(|v| v.tx.amount)
            .fold(Money::ZERO, |a, b| a + b);
        let expense: Money = self
            .transactions
            .iter()
            .filter(|v| v.tx.amount.0 < 0)
            .map(|v| v.tx.amount.abs())
            .fold(Money::ZERO, |a, b| a + b);
        let balance = income - expense;
        let income_count = self
            .transactions
            .iter()
            .filter(|v| v.tx.amount.0 > 0)
            .count();
        let expense_count = self
            .transactions
            .iter()
            .filter(|v| v.tx.amount.0 < 0)
            .count();
        let first_date = self.transactions.iter().map(|v| v.tx.date).min();
        let last_date = self.transactions.iter().map(|v| v.tx.date).max();
        let period = match (first_date, last_date) {
            (Some(first), Some(last)) => format!("{} – {}", date_it(first), date_it(last)),
            _ => "nessun periodo".into(),
        };

        // ---------------------------------------------------------- testata
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 160,
            },
        );
        text(hdc, f, 176, 90, "TUTTE LE OPERAZIONI", Style::Label, ACCENT_DARK);
        text(hdc, f, 176, 104, "Movimenti", Style::Heading, INK);
        text(
            hdc,
            f,
            176,
            136,
            &format!("{count} operazioni · {period}"),
            Style::Body,
            MUTED,
        );
        self.primary_button(
            hdc,
            Rect {
                left: right - 190,
                top: 94,
                right: right - 20,
                bottom: 122,
            },
            "Nuova operazione",
            Act::TxNew,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 190,
                top: 128,
                right: right - 20,
                bottom: 154,
            },
            "Apri conto",
            Act::TxOpenAccount,
        );

        // ------------------------------------------------------------- KPI
        let gap = 12;
        let card_width = (right - 156 - gap * 2) / 3;
        let kpis = [
            (
                "ENTRATE",
                income,
                format!("{income_count} operazioni in entrata"),
                POSITIVE,
            ),
            (
                "USCITE",
                expense,
                format!("{expense_count} operazioni in uscita"),
                NEGATIVE,
            ),
            (
                "SALDO DEL PERIODO",
                balance,
                format!("{count} operazioni in elenco"),
                if balance.0 < 0 { NEGATIVE } else { INK },
            ),
        ];
        for (index, (label, value, caption, color)) in kpis.iter().enumerate() {
            self.kpi(
                hdc,
                156 + index as i32 * (card_width + gap),
                170,
                card_width,
                label,
                &money(&self.app, *value),
                caption,
                *color,
            );
        }

        // ---------------------------------------------------------- filtri
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 244,
                right,
                bottom: 292,
            },
        );
        let account_rect = Rect {
            left: 170,
            top: 256,
            right: 400,
            bottom: 280,
        };
        c.round_rect(
            account_rect,
            6,
            SURFACE,
            if self.tx_account.is_some() {
                ACCENT
            } else {
                BORDER
            },
        );
        text(
            hdc,
            f,
            178,
            260,
            &ellipsis(&account_label, hdc, f, Style::Body, 186),
            Style::Body,
            if self.tx_account.is_some() {
                ACCENT_DARK
            } else {
                INK
            },
        );
        text_right(hdc, f, 392, 260, "▾", Style::Small, MUTED);
        self.hits.add(170, 256, 400, 280, Act::AccountFilter);

        let search = Rect {
            left: 412,
            top: 256,
            right: right - 136,
            bottom: 280,
        };
        c.round_rect(
            search,
            6,
            SURFACE,
            if self.search_focus {
                ACCENT
            } else {
                BORDER
            },
        );
        if self.tx_filter.is_empty() {
            text(
                hdc,
                f,
                422,
                260,
                "Cerca in descrizione, categoria, memo…",
                Style::Body,
                MUTED,
            );
        } else {
            text(
                hdc,
                f,
                422,
                260,
                &ellipsis(&self.tx_filter, hdc, f, Style::Body, search.right - 440),
                Style::Body,
                INK,
            );
        }
        self.hits.add(412, 256, search.right, 280, Act::FocusSearch);
        self.secondary_button(
            hdc,
            Rect {
                left: right - 124,
                top: 256,
                right: right - 20,
                bottom: 280,
            },
            "Azzera",
            Act::ClearFilters,
        );

        // ---------------------------------------------------------- elenco
        let actions_y = bottom - 36;
        let table_bottom = actions_y - 14;
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 300,
                right,
                bottom: table_bottom,
            },
        );
        let table_top = 314;
        let columns: [(&str, i32, bool, i32); 5] = [
            ("Data", 168, false, 70),
            ("Conto", 268, false, 160),
            ("Descrizione", 440, false, 340),
            ("Categoria", 908, false, 180),
            ("Importo", right - 24, true, 140),
        ];
        self.table_head(
            hdc,
            164,
            right - 16,
            table_top,
            &columns
                .iter()
                .map(|(label, x, right_aligned, _)| (*label, *x, *right_aligned))
                .collect::<Vec<_>>(),
        );
        for (index, (_, x, right_aligned, width)) in columns.iter().enumerate() {
            let left = if *right_aligned { *x - *width } else { *x - 8 };
            self.hits.add(
                left,
                table_top,
                left + *width,
                table_top + 20,
                Act::TxSort(index),
            );
        }
        // Il verso dell'ordinamento si legge nell'intestazione.
        for (index, (label, x, right_aligned, _)) in columns.iter().enumerate() {
            if self.tx_sort.0 == index {
                let marker = if self.tx_sort.1 { " ▲" } else { " ▼" };
                if *right_aligned {
                    text_right(
                        hdc,
                        f,
                        *x,
                        table_top + 4,
                        &format!("{label}{marker}"),
                        Style::Bold,
                        ACCENT_DARK,
                    );
                } else {
                    text(
                        hdc,
                        f,
                        *x,
                        table_top + 4,
                        &format!("{label}{marker}"),
                        Style::Bold,
                        ACCENT_DARK,
                    );
                }
            }
        }

        let start = self.scroll / 16;
        let mut y = table_top + 20 - (self.scroll % 16);
        let mut shown = 0;
        let rows = self.transactions.clone();
        let rows_bottom = table_bottom - 22;
        for (index, view) in rows.iter().enumerate().skip(start as usize) {
            if y + 16 > rows_bottom {
                break;
            }
            self.table_row(hdc, 164, right - 16, y, index % 2 == 1);
            if index == self.tx_selected {
                fill(
                    hdc,
                    Rect {
                        left: 164,
                        top: y,
                        right: right - 16,
                        bottom: y + 16,
                    },
                    ACCENT_SOFT,
                );
                fill(
                    hdc,
                    Rect {
                        left: 160,
                        top: y,
                        right: 163,
                        bottom: y + 16,
                    },
                    ACCENT,
                );
            }
            text(hdc, f, 168, y + 2, &date_it(view.tx.date), Style::Body, INK);
            let account = ellipsis(&view.account_name, hdc, f, Style::Body, 160);
            text(hdc, f, 268, y + 2, &account, Style::Body, MUTED);
            let description = if view.tx.payee.is_empty() && !view.transfer_name.is_empty() {
                let verso = if view.tx.amount.0 < 0 {
                    "Trasf. → "
                } else {
                    "Trasf. ← "
                };
                format!("{verso}{}", view.transfer_name)
            } else {
                view.tx.payee.clone()
            };
            let payee = ellipsis(&description, hdc, f, Style::Body, 450);
            text(hdc, f, 440, y + 2, &payee, Style::Body, INK);
            let category = if view.category_name.is_empty() {
                "—".to_string()
            } else {
                ellipsis(&view.category_name, hdc, f, Style::Body, 180)
            };
            text(hdc, f, 908, y + 2, &category, Style::Body, MUTED);
            let color = if view.tx.amount.0 < 0 { NEGATIVE } else { POSITIVE };
            text_right(
                hdc,
                f,
                right - 24,
                y + 2,
                &money(&self.app, view.tx.amount.abs()),
                Style::Body,
                color,
            );
            self.hits
                .add(164, y, right - 16, y + 16, Act::TxSelect(index));
            y += 16;
            shown += 1;
        }
        if shown == 0 {
            text(
                hdc,
                f,
                176,
                table_top + 34,
                "Nessuna operazione corrisponde al filtro.",
                Style::Body,
                MUTED,
            );
            text(
                hdc,
                f,
                176,
                table_top + 52,
                "Azzera i filtri o registra una nuova operazione.",
                Style::Small,
                GRAY,
            );
        }
        if !self.status.is_empty() {
            text(
                hdc,
                f,
                176,
                table_bottom - 17,
                &ellipsis(&self.status, hdc, f, Style::Small, 760),
                Style::Small,
                MUTED,
            );
        }

        // ----------------------------------------------- comandi sulla selezione
        let buttons: [(&str, Act, bool); 6] = [
            ("Nuova operazione…", Act::TxNew, true),
            ("Modifica operazione…", Act::TxEdit(self.tx_selected), false),
            ("Elimina operazione", Act::TxDelete(self.tx_selected), false),
            ("Trova e sostituisci…", Act::Find, false),
            ("Apri conto", Act::TxOpenAccount, false),
            ("Fraziona…", Act::Split, false),
        ];
        let mut x = 156;
        for (label, act, primary) in buttons {
            let width = measure(hdc, f, Style::Body, label) + if primary { 32 } else { 28 };
            let rect = Rect {
                left: x,
                top: actions_y,
                right: x + width,
                bottom: actions_y + 26,
            };
            if primary {
                self.primary_button(hdc, rect, label, act);
            } else {
                self.secondary_button(hdc, rect, label, act);
            }
            x += width + 8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_intestazioni_ordinano_e_la_selezione_resta_sulla_riga() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.activate(Act::Go(Page::Transactions));
        assert!(!shell.transactions.is_empty());
        shell.activate(Act::TxSelect(0));
        let id = shell.transactions[0].tx.id;

        assert!(shell.activate(Act::TxSort(2)));
        let payees: Vec<String> = shell
            .transactions
            .iter()
            .map(|row| row.tx.payee.clone())
            .collect();
        assert!(payees.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(shell.tx_selected_id, Some(id));
        assert_eq!(shell.transactions[shell.tx_selected].tx.id, id);

        assert!(shell.activate(Act::TxSort(2)));
        let payees: Vec<String> = shell
            .transactions
            .iter()
            .map(|row| row.tx.payee.clone())
            .collect();
        assert!(payees.windows(2).all(|pair| pair[0] >= pair[1]));
    }
}
