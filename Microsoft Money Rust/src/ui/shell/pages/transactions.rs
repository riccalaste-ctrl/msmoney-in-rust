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
        // filtri
        let account_label = self
            .tx_account
            .and_then(|id| self.app.accounts.iter().find(|a| a.id == id))
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Tutto".into());
        fill(hdc, Rect { left: 158, top: 84, right: 315, bottom: 104 }, WHITE);
        hline(hdc, 158, 315, 84, HDR_EDGE);
        hline(hdc, 158, 315, 103, HDR_EDGE);
        text(hdc, f, 164, 88, &ellipsis(&account_label, hdc, f, Style::Body, 120), Style::Body, INK);
        text_right(hdc, f, 306, 88, "▾", Style::Small, GRAY);
        self.hits.add(158, 84, 315, 104, Act::AccountFilter);

        fill(hdc, Rect { left: 328, top: 84, right: 900, bottom: 104 }, WHITE);
        hline(hdc, 328, 900, 84, HDR_EDGE);
        hline(hdc, 328, 900, 103, HDR_EDGE);
        if self.tx_filter.is_empty() {
            text(hdc, f, 334, 88, "Cerca in descrizione, categoria, memo…", Style::Body, MUTED);
        } else {
            text(hdc, f, 334, 88, &self.tx_filter, Style::Body, INK);
        }
        if self.search_focus {
            hline(hdc, 328, 900, 103, HEAD_BLUE);
        }
        self.hits.add(328, 84, 900, 104, Act::FocusSearch);
        self.action_button(hdc, 912, 84, 110, "Azzera filtri", Act::ClearFilters);

        let table_top = 116;
        // Intestazioni cliccabili: ogni colonna ordina l'elenco, come in Money.
        fill(
            hdc,
            Rect { left: 158, top: table_top, right: client.right - 28, bottom: table_top + 20 },
            HDR_BAND,
        );
        hline(hdc, 158, client.right - 28, table_top + 19, HDR_EDGE);
        let columns: [(&str, i32, bool, i32); 5] = [
            ("Data", 158, false, 60),
            ("Conto", 258, false, 150),
            ("Descrizione", 430, false, 340),
            ("Categoria", 900, false, 240),
            ("Importo", 1180, true, 130),
        ];
        for (index, (label, x, right_aligned, width)) in columns.iter().enumerate() {
            let marker = if self.tx_sort.0 == index {
                if self.tx_sort.1 { " ▲" } else { " ▼" }
            } else {
                ""
            };
            let caption = format!("{label}{marker}");
            if *right_aligned {
                text_right(hdc, f, *x, table_top + 4, &caption, Style::Body, INK);
            } else {
                text(hdc, f, *x, table_top + 4, &caption, Style::Body, INK);
            }
            let left = if *right_aligned { *x - *width } else { *x - 6 };
            self.hits.add(left, table_top, left + width, table_top + 20, Act::TxSort(index));
        }
        let start = self.scroll / 16;
        let mut y = table_top + 20 - (self.scroll % 16);
        let mut shown = 0;
        let rows = self.transactions.clone();
        for (index, view) in rows.iter().enumerate().skip(start as usize) {
            if y + 16 > client.bottom - 34 {
                break;
            }
            self.table_row(hdc, 158, client.right - 28, y, index % 2 == 1);
            if index == self.tx_selected {
                fill(
                    hdc,
                    Rect { left: 158, top: y, right: client.right - 28, bottom: y + 16 },
                    0x00E8_F0D8,
                );
            }
            text(hdc, f, 158, y + 2, &date_it(view.tx.date), Style::Body, INK);
            let account = ellipsis(&view.account_name, hdc, f, Style::Body, 160);
            text(hdc, f, 258, y + 2, &account, Style::Body, MUTED);
            let description = if view.tx.payee.is_empty() && !view.transfer_name.is_empty() {
                let verso = if view.tx.amount.0 < 0 { "Trasf. → " } else { "Trasf. ← " };
                format!("{verso}{}", view.transfer_name)
            } else {
                view.tx.payee.clone()
            };
            let payee = ellipsis(&description, hdc, f, Style::Body, 450);
            text(hdc, f, 430, y + 2, &payee, Style::Body, INK);
            let category = if view.category_name.is_empty() {
                "—".to_string()
            } else {
                ellipsis(&view.category_name, hdc, f, Style::Body, 260)
            };
            text(hdc, f, 900, y + 2, &category, Style::Body, INK);
            let color = if view.tx.amount.0 < 0 { RED } else { GREEN };
            text_right(hdc, f, 1180, y + 2, &money(&self.app, view.tx.amount.abs()), Style::Body, color);
            self.hits.add(158, y, client.right - 28, y + 16, Act::TxSelect(index));
            y += 16;
            shown += 1;
        }
        if shown == 0 {
            text(hdc, f, 170, table_top + 34, "Nessuna operazione corrisponde al filtro.", Style::Body, MUTED);
        }

        // Comandi sulla selezione, come i pulsanti in fondo alla pagina.
        let buttons: [(&str, i32, Act); 6] = [
            ("Nuova operazione…", 158, Act::TxNew),
            ("Modifica operazione…", 276, Act::TxEdit(self.tx_selected)),
            ("Elimina operazione", 428, Act::TxDelete(self.tx_selected)),
            ("Trova e sostituisci…", 570, Act::Find),
            ("Apri conto", 720, Act::TxOpenAccount),
            ("Fraziona…", 836, Act::Split),
        ];
        for (label, x, act) in buttons {
            let width = measure(hdc, f, Style::Body, label) + 24;
            self.action_button(hdc, x, client.bottom - 34, width, label, act);
        }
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
        text_right(
            hdc,
            f,
            client.right - 28,
            client.bottom - 28,
            &format!(
                "{} operazioni · Entrate {} · Uscite {}",
                self.transactions.len(),
                money(&self.app, income),
                money(&self.app, expense)
            ),
            Style::Body,
            GRAY,
        );
        if !self.status.is_empty() {
            text(hdc, f, 158, client.bottom - 58, &self.status, Style::Small, MUTED);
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
