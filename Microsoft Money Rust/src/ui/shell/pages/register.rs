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
        self.hits.add(160, 86, 340, 102, Act::RegisterSort(0));
        self.hits.add(340, 86, 536, 102, Act::RegisterSort(1));
        self.hits.add(536, 86, 710, 102, Act::RegisterSort(2));
        self.hits.add(710, 86, 793, 102, Act::RegisterSort(3));
        self.hits.add(793, 86, 982, 102, Act::RegisterSort(4));
        self.hits.add(982, 86, 1199, 102, Act::RegisterSort(5));
        self.hits.add(1199, 86, client.right - 10, 102, Act::RegisterSort(6));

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

        // 1 euro = 1936,27 lire: la conversione che mostrava Money nel piè di pagina.
        let cents = value.units() as f64 / 1936.27;
        format_money(Money((cents * 100.0).round() as i64), "EUR")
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
        for (label, left, right) in tabs {
            let tab_top = top - 12;
            fill(hdc, Rect { left, top: tab_top, right, bottom: top + 6 }, WHITE);
            hline(hdc, left, right, tab_top, GRID);
            hline(hdc, left, right, top + 5, GRID);
            vline(hdc, left, tab_top, top + 6, GRID);
            vline(hdc, right - 1, tab_top, top + 6, GRID);
            text(hdc, f, left + 8, tab_top + 4, label, Style::Body, INK);
            self.hits.add_labeled(left, tab_top, right, top + 6, Act::TxNew, label);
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
        text(hdc, f, 484, fields_y + 3, "Preleva frequenti", Style::Body, GRAY);
        self.hits.add(480, fields_y, 810, fields_y + 16, Act::TxNew);
        fill(hdc, Rect { left: 835, top: fields_y, right: 983, bottom: fields_y + 16 }, WHITE);
        hline(hdc, 835, 983, fields_y + 15, GRID);
        text(hdc, f, 839, fields_y + 3, "Opzioni…", Style::Body, GRAY);
        self.hits.add(835, fields_y, 983, fields_y + 16, Act::Options);

        // campi bianchi del pannello, come i riquadri dell'originale
        for (left, right, row) in [
            (1090, 1200, fields_y),
            (1090, 1200, fields_y + 20),
            (1035, 1200, fields_y + 45),
            (1035, 1200, fields_y + 81),
            (250, 1010, fields_y + 57),
            (250, 1010, fields_y + 75),
            (250, 1010, fields_y + 93),
        ] {
            fill(hdc, Rect { left, top: row, right, bottom: row + 16 }, WHITE);
            hline(hdc, left, right, row, HDR_EDGE);
            hline(hdc, left, right, row + 15, HDR_EDGE);
            vline(hdc, left, row, row + 16, HDR_EDGE);
            vline(hdc, right - 1, row, row + 16, HDR_EDGE);
            // Ogni campo del pannello apre il modulo d'inserimento: i valori
            // veri si scrivono lì, non in una casella dipinta che non riceve
            // il testo.
            self.hits.add(left, row, right, row + 16, Act::TxNew);
        }

        text(hdc, f, 1035, fields_y + 3, "Num.:", Style::Body, INK);
        text(hdc, f, 1035, fields_y + 23, "Data:", Style::Body, INK);
        text(hdc, f, 1000, fields_y + 48, "Importo:", Style::Body, INK);
        text(hdc, f, 1035, fields_y + 84, "IVA:", Style::Body, INK);

        text(hdc, f, 174, fields_y + 60, "Pagare a:", Style::Body, INK);
        text(hdc, f, 174, fields_y + 78, "Categoria:", Style::Body, INK);
        text(hdc, f, 174, fields_y + 96, "Note:", Style::Body, INK);

        text_right(hdc, f, client.right - 20, client.bottom - 26, "Preleva", Style::Title, 0x00E4_E4E4);
    }
}
