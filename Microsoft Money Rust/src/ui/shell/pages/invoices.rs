//! invoices — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // --------------------------------------------------------------- Fatture

    pub(super) fn invoice_rows(&self) -> Vec<InvLine> {
        let mut rows: Vec<InvLine> = self
            .invoices
            .iter()
            .map(|inv| {
                let totals = crate::engine::invoices::signed_totals(inv);
                let party = inv
                    .party_id
                    .and_then(|id| self.parties.iter().find(|p| p.id == id))
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                InvLine {
                    id: inv.id,
                    number: inv.number.clone(),
                    kind: inv.kind.short_label().into(),
                    date: date_it(inv.date),
                    party,
                    taxable: money(&self.app, totals.taxable),
                    vat: money(&self.app, totals.vat),
                    total: money(&self.app, totals.total),
                    state: if inv.paid { "Pagata" } else { "Da incassare" },
                }
            })
            .collect();
        rows.sort_by(|a, b| b.date.cmp(&a.date));
        rows
    }

    pub(super) fn paint_invoices(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let rows = self.invoice_rows();
        let tabs = ["Fatture", "Clienti e fornitori", "Registro IVA", "Prodotti e servizi"];
        let mut x = 158;
        for (index, label) in tabs.iter().enumerate() {
            let width = measure(hdc, f, Style::Body, label) + 22;
            let active = self.invoice_tab == index;
            if active {
                fill(hdc, Rect { left: x, top: 80, right: x + width, bottom: 100 }, HEAD_BLUE);
                text(hdc, f, x + 11, 84, label, Style::Body, WHITE);
            } else {
                fill(hdc, Rect { left: x, top: 80, right: x + width, bottom: 100 }, WHITE);
                hline(hdc, x, x + width, 99, HDR_EDGE);
                text(hdc, f, x + 11, 84, label, Style::Body, INK);
            }
            self.hits.add(x, 80, x + width, 100, Act::InvoiceTab(index));
            x += width + 4;
        }
        hline(hdc, 158, client.right - 28, 100, HDR_EDGE);

        let taxable: Money = self
            .invoices
            .iter()
            .map(|i| crate::engine::invoices::signed_totals(i).taxable)
            .fold(Money::ZERO, |a, b| a + b);
        let purchases: Money = self
            .invoices
            .iter()
            .filter(|i| !i.kind.is_sale())
            .map(|i| crate::engine::invoices::signed_totals(i).taxable)
            .fold(Money::ZERO, |a, b| a + b);
        let due: Money = self
            .invoices
            .iter()
            .filter(|i| !i.paid)
            .map(|i| crate::engine::invoices::signed_totals(i).total)
            .fold(Money::ZERO, |a, b| a + b);
        self.kpi(hdc, 158, 110, 360, "Fatturato emesso", &money(&self.app, taxable), "documenti di vendita", INK);
        self.kpi(hdc, 530, 110, 360, "Acquisti registrati", &money(&self.app, purchases), "documenti ricevuti", INK);
        self.kpi(hdc, 902, 110, 360, "Da incassare / pagare", &money(&self.app, due), "fatture non saldate", if due.0 < 0 { RED } else { GREEN });

        let table_top = 190;
        match self.invoice_tab {
            0 => {
                self.table_head(
                    hdc,
                    158,
                    client.right - 28,
                    table_top,
                    &[
                        ("Numero", 164, false),
                        ("Tipo", 300, false),
                        ("Data", 470, true),
                        ("Cliente / fornitore", 490, false),
                        ("Imponibile", 820, true),
                        ("IVA", 920, true),
                        ("Totale", 1040, true),
                        ("Stato", 1060, false),
                    ],
                );
                let start = self.scroll / 18;
                let mut y = table_top + 20 - (self.scroll % 18);
                let mut shown = 0;
                for row in rows.iter().skip(start as usize) {
                    if y + 18 > client.bottom - 40 {
                        break;
                    }
                    self.table_row(hdc, 158, client.right - 28, y, shown % 2 == 1);
                    if row.id == self.invoice_selected {
                        fill(
                            hdc,
                            Rect { left: 158, top: y, right: client.right - 28, bottom: y + 18 },
                            0x00E8_F0D8,
                        );
                    }
                    self.hits.add(158, y, client.right - 28, y + 18, Act::InvoiceSelect(row.id));
                    text(hdc, f, 164, y + 3, &row.number, Style::Body, INK);
                    text(hdc, f, 300, y + 3, &row.kind, Style::Body, INK);
                    text_right(hdc, f, 470, y + 3, &row.date, Style::Body, INK);
                    let party = ellipsis(&row.party, hdc, f, Style::Body, 300);
                    text(hdc, f, 490, y + 3, &party, Style::Body, INK);
                    text_right(hdc, f, 820, y + 3, &row.taxable, Style::Body, INK);
                    text_right(hdc, f, 920, y + 3, &row.vat, Style::Body, INK);
                    text_right(hdc, f, 1040, y + 3, &row.total, Style::Body, INK);
                    text(hdc, f, 1060, y + 3, row.state, Style::Body, if row.state == "Pagata" { GREEN } else { RED });
                    y += 18;
                    shown += 1;
                }
                if shown == 0 {
                    text(hdc, f, 170, table_top + 34, "Nessuna fattura: creare un documento con il pulsante in alto.", Style::Body, MUTED);
                }
            }
            1 => {
                self.table_head(
                    hdc,
                    158,
                    client.right - 28,
                    table_top,
                    &[
                        ("Nome", 164, false),
                        ("Partita IVA", 480, false),
                        ("Codice fiscale", 660, false),
                        ("Email", 850, false),
                        ("Tipo", 1080, false),
                    ],
                );
                let start = self.scroll / 18;
                let mut y = table_top + 20 - (self.scroll % 18);
                let mut shown = 0;
                for party in self.parties.iter().skip(start as usize) {
                    if y + 18 > client.bottom - 40 {
                        break;
                    }
                    self.table_row(hdc, 158, client.right - 28, y, shown % 2 == 1);
                    text(hdc, f, 164, y + 3, &party.name, Style::Body, INK);
                    text(hdc, f, 480, y + 3, &party.vat_number, Style::Body, INK);
                    text(hdc, f, 660, y + 3, &party.tax_code, Style::Body, INK);
                    let email = ellipsis(&party.email, hdc, f, Style::Body, 220);
                    text(hdc, f, 850, y + 3, &email, Style::Body, INK);
                    text(hdc, f, 1080, y + 3, if party.supplier { "Fornitore" } else { "Cliente" }, Style::Body, MUTED);
                    y += 18;
                    shown += 1;
                }
                if shown == 0 {
                    text(hdc, f, 170, table_top + 34, "Nessun soggetto in rubrica.", Style::Body, MUTED);
                }
            }
            3 => {
                self.table_head(
                    hdc,
                    158,
                    client.right - 28,
                    table_top,
                    &[
                        ("Nome", 164, false),
                        ("Unità", 540, false),
                        ("Prezzo", 760, true),
                        ("IVA", 880, true),
                        ("", 1010, false),
                    ],
                );
                let mut y = table_top + 20;
                for product in &self.products {
                    if y + 18 > client.bottom - 40 {
                        break;
                    }
                    self.table_row(hdc, 158, client.right - 28, y, false);
                    text(hdc, f, 164, y + 3, &product.name, Style::Body, INK);
                    text(hdc, f, 540, y + 3, &product.unit, Style::Body, MUTED);
                    text_right(hdc, f, 760, y + 3, &money(&self.app, product.price), Style::Body, INK);
                    text_right(hdc, f, 880, y + 3, &format!("{:.1}%", product.vat).replace('.', ","), Style::Body, INK);
                    self.hits.add(158, y, client.right - 28, y + 18, Act::ProductEdit(product.id));
                    self.hits.add(1010, y, 1100, y + 18, Act::ProductDelete(product.id));
                    text(hdc, f, 1018, y + 3, "Elimina", Style::Small, RED);
                    y += 18;
                }
                if self.products.is_empty() {
                    text(hdc, f, 170, table_top + 34, "Nessun prodotto: aggiungere una voce al catalogo.", Style::Body, MUTED);
                }
            }
            _ => {
                self.table_head(
                    hdc,
                    158,
                    client.right - 28,
                    table_top,
                    &[
                        ("Periodo", 164, false),
                        ("Vendite", 360, true),
                        ("IVA vendite", 520, true),
                        ("Acquisti", 700, true),
                        ("IVA acquisti", 880, true),
                        ("Saldo", 1300, true),
                    ],
                );
                let mut y = table_top + 20;
                let mut shown = 0;
                let mut months: Vec<String> = self
                    .invoices
                    .iter()
                    .map(|i| i.date.format("%Y-%m").to_string())
                    .collect();
                months.sort();
                months.dedup();
                for month in months.iter().rev() {
                    if y + 18 > client.bottom - 40 {
                        break;
                    }
                    let sales: Money = self
                        .invoices
                        .iter()
                        .filter(|i| i.date.format("%Y-%m").to_string() == *month && i.kind.is_sale() && !i.kind.is_credit())
                        .map(|i| crate::engine::invoices::signed_totals(i).taxable)
                        .fold(Money::ZERO, |a, b| a + b);
                    let purchases: Money = self
                        .invoices
                        .iter()
                        .filter(|i| i.date.format("%Y-%m").to_string() == *month && !i.kind.is_sale())
                        .map(|i| crate::engine::invoices::signed_totals(i).taxable)
                        .fold(Money::ZERO, |a, b| a + b);
                    // L'IVA viene dai documenti (aliquota per riga), non da una
                    // percentuale fissa: il registro deve tornare con le fatture.
                    let vat_sales: Money = self
                        .invoices
                        .iter()
                        .filter(|i| i.date.format("%Y-%m").to_string() == *month && i.kind.is_sale())
                        .map(|i| crate::engine::invoices::signed_totals(i).vat)
                        .fold(Money::ZERO, |a, b| a + b);
                    let vat_purchases: Money = self
                        .invoices
                        .iter()
                        .filter(|i| i.date.format("%Y-%m").to_string() == *month && !i.kind.is_sale())
                        .map(|i| crate::engine::invoices::signed_totals(i).vat)
                        .fold(Money::ZERO, |a, b| a + b);
                    self.table_row(hdc, 158, client.right - 28, y, shown % 2 == 1);
                    text(hdc, f, 164, y + 3, &month_label(month), Style::Body, INK);
                    text_right(hdc, f, 360, y + 3, &money(&self.app, sales), Style::Body, INK);
                    text_right(hdc, f, 520, y + 3, &money(&self.app, vat_sales), Style::Body, MUTED);
                    text_right(hdc, f, 700, y + 3, &money(&self.app, purchases), Style::Body, INK);
                    text_right(hdc, f, 880, y + 3, &money(&self.app, vat_purchases), Style::Body, MUTED);
                    let balance = vat_sales - vat_purchases;
                    text_right(hdc, f, 1300, y + 3, &money(&self.app, balance), Style::Body, if balance.0 < 0 { RED } else { GREEN });
                    y += 18;
                    shown += 1;
                }
                if shown == 0 {
                    text(hdc, f, 170, table_top + 34, "Nessun documento registrato nel periodo.", Style::Body, MUTED);
                }
            }
        }

        // Comandi in fondo, come i pulsanti delle fatture originali.
        let paid = self
            .invoices
            .iter()
            .find(|i| i.id == self.invoice_selected)
            .map(|i| i.paid)
            .unwrap_or(false);
        let pay_label = if paid { "Segna da incassare" } else { "Segna pagata" };
        if self.invoice_tab == 3 {
            let width = measure(hdc, f, Style::Body, "Nuovo prodotto…") + 24;
            self.action_button(hdc, 158, client.bottom - 30, width.max(170), "Nuovo prodotto…", Act::ProductNew);
        } else {
            let buttons: [(&str, i32, Act); 4] = [
                ("Nuova fattura…", 158, Act::InvoiceNew),
                ("Nuovo soggetto…", 286, Act::PartyNew),
                (pay_label, 424, Act::InvoicePay(self.invoice_selected)),
                ("Elimina fattura", 570, Act::InvoiceDelete(self.invoice_selected)),
            ];
            for (label, x, act) in buttons {
                let width = measure(hdc, f, Style::Body, label) + 24;
                self.action_button(hdc, x, client.bottom - 30, width, label, act);
            }
        }
        if !self.status.is_empty() {
            text_right(
                hdc,
                f,
                client.right - 28,
                client.bottom - 24,
                &self.status,
                Style::Small,
                MUTED,
            );
        }
    }
}
