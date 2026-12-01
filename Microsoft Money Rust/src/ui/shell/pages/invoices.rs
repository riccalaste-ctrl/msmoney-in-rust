//! invoices — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // --------------------------------------------------------------- Fatture

    pub(super) fn invoice_rows(&self) -> Vec<InvLine> {
        // L'elenco si ordina sulla data vera, non sulla stringa "gg/mm/aaaa":
        // confrontando il testo, il 31/12/1999 finirebbe davanti al 01/01/2000.
        let mut sorted: Vec<&crate::model::Invoice> = self.invoices.iter().collect();
        sorted.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        sorted
            .into_iter()
            .map(|inv| {
                let totals = crate::engine::invoices::signed_totals(inv);
                let party = inv
                    .party_id
                    .and_then(|id| self.parties.iter().find(|p| p.id == id))
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                let purchase = matches!(
                    inv.kind,
                    crate::model::InvoiceKind::Purchase
                        | crate::model::InvoiceKind::PurchaseCredit
                );
                InvLine {
                    id: inv.id,
                    number: inv.number.clone(),
                    kind: inv.kind.short_label().into(),
                    date: date_it(inv.date),
                    due_date: date_it(inv.due_date),
                    party,
                    taxable: money(&self.app, totals.taxable),
                    vat: money(&self.app, totals.vat),
                    total: money(&self.app, totals.total),
                    state: if inv.paid {
                        "Pagata"
                    } else if purchase {
                        "Da pagare"
                    } else {
                        "Da incassare"
                    },
                    overdue: !inv.paid && inv.due_date < crate::model::today(),
                }
            })
            .collect()
    }

    pub(super) fn paint_invoices(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 20;
        let rows = self.invoice_rows();
        // Le tre linguette della cattura Money. «Prodotti e servizi» resta
        // raggiungibile dalla barra laterale, senza aggiungere una quarta
        // linguetta alla testata della pagina.
        let tabs = ["Fatture", "Clienti e fornitori", "Registro IVA"];
        // «Fatturato emesso» è solo il venduto: gli acquisti hanno la loro
        // scheda accanto e non vanno sommati a questa cifra.
        let taxable: Money = self
            .invoices
            .iter()
            .filter(|i| i.kind.is_sale())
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
        // ------------------------------------------------------------- KPI
        let gap = 12;
        let card_width = (right - 156 - gap * 2) / 3;
        self.kpi(
            hdc,
            156,
            88,
            card_width,
            "FATTURATO EMESSO",
            &money(&self.app, taxable),
            "documenti di vendita",
            INK,
        );
        self.kpi(
            hdc,
            156 + card_width + gap,
            88,
            card_width,
            "ACQUISTI REGISTRATI",
            &money(&self.app, purchases),
            "documenti ricevuti",
            INK,
        );
        self.kpi(
            hdc,
            156 + (card_width + gap) * 2,
            88,
            card_width,
            "DA INCASSARE / PAGARE",
            &money(&self.app, due),
            "fatture non saldate",
            if due.0 < 0 {
                NEGATIVE
            } else if due.is_zero() {
                ACCENT_DARK
            } else {
                POSITIVE
            },
        );

        // ----------------------------------------------------------- scheda
        let has_footer = matches!(self.invoice_tab, 0 | 1);
        let table_bottom = if has_footer {
            client.bottom - 56
        } else {
            client.bottom - 14
        };
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 166,
                right,
                bottom: table_bottom,
            },
        );
        let mut x = 172;
        for (index, label) in tabs.iter().enumerate() {
            let width = measure(hdc, f, Style::Body, label) + 28;
            let rect = Rect {
                left: x,
                top: 180,
                right: x + width,
                bottom: 206,
            };
            if self.invoice_tab == index {
                c.round_rect(rect, 13, ACCENT, ACCENT);
                text_center(hdc, f, rect.left, rect.right, 186, label, Style::Bold, WHITE);
            } else {
                c.round_rect(rect, 13, SURFACE, BORDER);
                text_center(hdc, f, rect.left, rect.right, 186, label, Style::Body, INK_SOFT);
            }
            self.hits
                .add(rect.left, rect.top, rect.right, rect.bottom, Act::InvoiceTab(index));
            x += width + 8;
        }
        if self.invoice_tab == 3 {
            self.primary_button(
                hdc,
                Rect {
                    left: right - 190,
                    top: 176,
                    right: right - 20,
                    bottom: 204,
                },
                "Nuovo prodotto",
                Act::ProductNew,
            );
        }
        let count = match self.invoice_tab {
            0 => rows.len(),
            1 => self.parties.len(),
            2 => {
                let mut months: Vec<String> = self
                    .invoices
                    .iter()
                    .map(|i| i.date.format("%Y-%m").to_string())
                    .collect();
                months.sort();
                months.dedup();
                months.len()
            }
            _ => self.products.len(),
        };
        let unit = match self.invoice_tab {
            0 => "documenti",
            1 => "soggetti",
            2 => "periodi",
            _ => "prodotti",
        };
        text_right(
            hdc,
            f,
            right - 24,
            188,
            &format!("{count} {unit}"),
            Style::Small,
            MUTED,
        );

        let table_top = 222;
        let rows_bottom = table_bottom - 28;
        match self.invoice_tab {
            0 => {
                self.table_head(
                    hdc,
                    164,
                    right - 16,
                    table_top,
                    &[
                        ("Numero", 176, false),
                        ("Tipo", 304, false),
                        ("Data", 462, true),
                        ("Cliente / fornitore", 480, false),
                        ("Imponibile", 860, true),
                        ("IVA", 970, true),
                        ("Totale", 1080, true),
                        ("Stato", 1180, true),
                        ("Azioni", right - 24, true),
                    ],
                );
                let start = self.scroll.max(0) as usize / 20;
                let mut y = table_top + 20;
                let mut shown = 0;
                for row in rows.iter().skip(start) {
                    if y + 20 > rows_bottom {
                        break;
                    }
                    self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
                    if row.id == self.invoice_selected {
                        fill(
                            hdc,
                            Rect {
                                left: 164,
                                top: y,
                                right: right - 16,
                                bottom: y + 20,
                            },
                            ACCENT_SOFT,
                        );
                        fill(
                            hdc,
                            Rect {
                                left: 160,
                                top: y,
                                right: 163,
                                bottom: y + 20,
                            },
                            ACCENT,
                        );
                    }
                    self.hits.add(
                        164,
                        y,
                        right - 16,
                        y + 20,
                        Act::InvoiceSelect(row.id),
                    );
                    text(hdc, f, 176, y + 3, &row.number, Style::Body, INK);
                    text(hdc, f, 304, y + 3, &row.kind, Style::Body, MUTED);
                    text_right(hdc, f, 462, y + 3, &row.date, Style::Body, INK);
                    let party = ellipsis(&row.party, hdc, f, Style::Body, 300);
                    text(hdc, f, 480, y + 3, &party, Style::Body, INK);
                    // Le colonne numeriche usano il corpo piccolo: con il
                    // suffisso «Lit» e il segno meno delle note di credito,
                    // il corpo normale faceva toccare imponibile e IVA.
                    text_right(hdc, f, 860, y + 3, &row.taxable, Style::Small, INK);
                    text_right(hdc, f, 970, y + 3, &row.vat, Style::Small, MUTED);
                    text_right(hdc, f, 1080, y + 3, &row.total, Style::Small, INK);
                    text_right(
                        hdc,
                        f,
                        1180,
                        y + 3,
                        row.state,
                        Style::Body,
                        if row.state == "Pagata" { POSITIVE } else { NEGATIVE },
                    );
                    text_right(hdc, f, right - 24, y + 3, "›", Style::Body, MUTED);
                    y += 20;
                    shown += 1;
                }
                if shown == 0 {
                    let empty = Rect {
                        left: 176,
                        top: table_top + 26,
                        right: right - 24,
                        bottom: table_top + 104,
                    };
                    c.round_rect(empty, 8, ACCENT_SOFT, ACCENT_SOFT);
                    c.text(
                        194,
                        table_top + 42,
                        "Nessuna fattura ancora",
                        Style::Bold,
                        ACCENT_DARK,
                    );
                    c.text(
                        194,
                        table_top + 64,
                        "Crea il primo documento con «Nuova fattura».",
                        Style::Small,
                        INK_SOFT,
                    );
                }
            }
            1 => {
                self.table_head(
                    hdc,
                    164,
                    right - 16,
                    table_top,
                    &[
                        ("Nome", 176, false),
                        ("Partita IVA", 500, false),
                        ("Codice fiscale", 680, false),
                        ("Email", 860, false),
                        ("Tipo", right - 24, true),
                    ],
                );
                let start = self.scroll.max(0) as usize / 20;
                let mut y = table_top + 20;
                let mut shown = 0;
                for party in self.parties.iter().skip(start) {
                    if y + 20 > rows_bottom {
                        break;
                    }
                    self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
                    text(
                        hdc,
                        f,
                        176,
                        y + 3,
                        &ellipsis(&party.name, hdc, f, Style::Body, 300),
                        Style::Body,
                        INK,
                    );
                    text(hdc, f, 500, y + 3, &party.vat_number, Style::Body, INK);
                    text(hdc, f, 680, y + 3, &party.tax_code, Style::Body, INK);
                    let email = ellipsis(&party.email, hdc, f, Style::Body, 240);
                    text(hdc, f, 860, y + 3, &email, Style::Body, MUTED);
                    text_right(
                        hdc,
                        f,
                        right - 24,
                        y + 3,
                        if party.supplier {
                            "Fornitore"
                        } else {
                            "Cliente"
                        },
                        Style::Body,
                        MUTED,
                    );
                    y += 20;
                    shown += 1;
                }
                if shown == 0 {
                    let empty = Rect {
                        left: 176,
                        top: table_top + 26,
                        right: right - 24,
                        bottom: table_top + 104,
                    };
                    c.round_rect(empty, 8, ACCENT_SOFT, ACCENT_SOFT);
                    c.text(
                        194,
                        table_top + 42,
                        "Nessun soggetto in rubrica",
                        Style::Bold,
                        ACCENT_DARK,
                    );
                    c.text(
                        194,
                        table_top + 64,
                        "Aggiungi clienti e fornitori con «Nuovo soggetto».",
                        Style::Small,
                        INK_SOFT,
                    );
                }
            }
            3 => {
                self.table_head(
                    hdc,
                    164,
                    right - 16,
                    table_top,
                    &[
                        ("Nome", 176, false),
                        ("Unità", 540, false),
                        ("Prezzo", 780, true),
                        ("IVA", 900, true),
                        ("", 1040, false),
                    ],
                );
                let mut y = table_top + 20;
                let mut shown = 0;
                let start = (self.scroll.max(0) as usize / 20).min(self.products.len());
                for product in self.products.iter().skip(start) {
                    if y + 20 > rows_bottom {
                        break;
                    }
                    self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
                    text(
                        hdc,
                        f,
                        176,
                        y + 3,
                        &ellipsis(&product.name, hdc, f, Style::Body, 340),
                        Style::Body,
                        INK,
                    );
                    text(
                        hdc,
                        f,
                        540,
                        y + 3,
                        &ellipsis(&product.unit, hdc, f, Style::Body, 210),
                        Style::Body,
                        MUTED,
                    );
                    text_right(
                        hdc,
                        f,
                        780,
                        y + 3,
                        &money(&self.app, product.price),
                        Style::Body,
                        INK,
                    );
                    text_right(
                        hdc,
                        f,
                        900,
                        y + 3,
                        &format!("{:.1}%", product.vat).replace('.', ","),
                        Style::Body,
                        INK,
                    );
                    self.hits.add(
                        164,
                        y,
                        right - 16,
                        y + 20,
                        Act::ProductEdit(product.id),
                    );
                    self.hits
                        .add(1040, y, 1110, y + 20, Act::ProductDelete(product.id));
                    text(hdc, f, 1048, y + 3, "Elimina", Style::Small, RED);
                    y += 20;
                    shown += 1;
                }
                if shown == 0 {
                    let empty = Rect {
                        left: 176,
                        top: table_top + 26,
                        right: right - 24,
                        bottom: table_top + 104,
                    };
                    c.round_rect(empty, 8, ACCENT_SOFT, ACCENT_SOFT);
                    c.text(
                        194,
                        table_top + 42,
                        "Nessun prodotto a catalogo",
                        Style::Bold,
                        ACCENT_DARK,
                    );
                    c.text(
                        194,
                        table_top + 64,
                        "Aggiungi una voce con «Nuovo prodotto».",
                        Style::Small,
                        INK_SOFT,
                    );
                }
            }
            _ => {
                self.table_head(
                    hdc,
                    164,
                    right - 16,
                    table_top,
                    &[
                        ("Periodo", 176, false),
                        ("Vendite", 400, true),
                        ("IVA vendite", 560, true),
                        ("Acquisti", 740, true),
                        ("IVA acquisti", 920, true),
                        ("Saldo", right - 24, true),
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
                    if y + 20 > rows_bottom {
                        break;
                    }
                    let sales: Money = self
                        .invoices
                        .iter()
                        .filter(|i| {
                            i.date.format("%Y-%m").to_string() == *month && i.kind.is_sale()
                        })
                        .map(|i| crate::engine::invoices::signed_totals(i).taxable)
                        .fold(Money::ZERO, |a, b| a + b);
                    let purchases: Money = self
                        .invoices
                        .iter()
                        .filter(|i| {
                            i.date.format("%Y-%m").to_string() == *month && !i.kind.is_sale()
                        })
                        .map(|i| crate::engine::invoices::signed_totals(i).taxable)
                        .fold(Money::ZERO, |a, b| a + b);
                    // L'IVA viene dai documenti (aliquota per riga), non da una
                    // percentuale fissa: il registro deve tornare con le fatture.
                    let vat_sales: Money = self
                        .invoices
                        .iter()
                        .filter(|i| {
                            i.date.format("%Y-%m").to_string() == *month && i.kind.is_sale()
                        })
                        .map(|i| crate::engine::invoices::signed_totals(i).vat)
                        .fold(Money::ZERO, |a, b| a + b);
                    let vat_purchases: Money = self
                        .invoices
                        .iter()
                        .filter(|i| {
                            i.date.format("%Y-%m").to_string() == *month && !i.kind.is_sale()
                        })
                        .map(|i| crate::engine::invoices::signed_totals(i).vat)
                        .fold(Money::ZERO, |a, b| a + b);
                    self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
                    text(hdc, f, 176, y + 3, &month_label(month), Style::Body, INK);
                    text_right(
                        hdc,
                        f,
                        400,
                        y + 3,
                        &money(&self.app, sales),
                        Style::Body,
                        INK,
                    );
                    text_right(
                        hdc,
                        f,
                        560,
                        y + 3,
                        &money(&self.app, vat_sales),
                        Style::Body,
                        MUTED,
                    );
                    text_right(
                        hdc,
                        f,
                        740,
                        y + 3,
                        &money(&self.app, purchases),
                        Style::Body,
                        INK,
                    );
                    text_right(
                        hdc,
                        f,
                        920,
                        y + 3,
                        &money(&self.app, vat_purchases),
                        Style::Body,
                        MUTED,
                    );
                    let balance = vat_sales - vat_purchases;
                    text_right(
                        hdc,
                        f,
                        right - 24,
                        y + 3,
                        &money(&self.app, balance),
                        Style::Body,
                        if balance.0 < 0 { NEGATIVE } else { POSITIVE },
                    );
                    y += 20;
                    shown += 1;
                }
                if shown == 0 {
                    let empty = Rect {
                        left: 176,
                        top: table_top + 26,
                        right: right - 24,
                        bottom: table_top + 104,
                    };
                    c.round_rect(empty, 8, ACCENT_SOFT, ACCENT_SOFT);
                    c.text(
                        194,
                        table_top + 42,
                        "Nessun documento nel periodo",
                        Style::Bold,
                        ACCENT_DARK,
                    );
                    c.text(
                        194,
                        table_top + 64,
                        "Le fatture registrate alimentano il registro IVA.",
                        Style::Small,
                        INK_SOFT,
                    );
                }
            }
        }

        // ----------------------------------------------------------- comandi
        let selected = self.invoices.iter().find(|i| i.id == self.invoice_selected);
        let paid = selected.map(|i| i.paid).unwrap_or(false);
        let purchase = matches!(
            selected.map(|i| i.kind),
            Some(
                crate::model::InvoiceKind::Purchase | crate::model::InvoiceKind::PurchaseCredit
            )
        );
        let pay_label = if paid {
            if purchase {
                "Segna da pagare"
            } else {
                "Segna da incassare"
            }
        } else {
            "Segna pagata"
        };
        if has_footer {
            let buttons: Vec<(&str, Act)> = match self.invoice_tab {
                0 => vec![
                    ("Nuovo soggetto", Act::PartyNew),
                    (pay_label, Act::InvoicePay(self.invoice_selected)),
                    ("Elimina fattura", Act::InvoiceDelete(self.invoice_selected)),
                ],
                1 => vec![("Nuovo soggetto", Act::PartyNew)],
                _ => Vec::new(),
            };
            let y = client.bottom - 40;
            let mut x = 156;
            for (label, act) in buttons {
                let width = measure(hdc, f, Style::Body, label) + 28;
                self.secondary_button(
                    hdc,
                    Rect {
                        left: x,
                        top: y,
                        right: x + width,
                        bottom: y + 26,
                    },
                    label,
                    act,
                );
                x += width + 8;
            }
        }
        if !self.status.is_empty() {
            text(
                hdc,
                f,
                176,
                table_bottom - 19,
                &ellipsis(&self.status, hdc, f, Style::Small, 900),
                Style::Small,
                MUTED,
            );
        }
    }
}
