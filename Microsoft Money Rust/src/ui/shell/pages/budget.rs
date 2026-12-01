//! budget — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ---------------------------------------------------------------- Budget

    /// Righe della tabella, comprese le categorie di spesa di un mese senza
    /// budget, ordinate secondo l'intestazione scelta.
    pub(crate) fn budget_table(&self) -> (Vec<CategoryTotal>, bool) {
        let mut rows: Vec<CategoryTotal> = self
            .app
            .db
            .budget_view(&self.budget_month)
            .unwrap_or_default()
            .into_iter()
            .filter(|row| row.kind == crate::model::CategoryKind::Expense)
            .collect();
        let empty_month = rows.is_empty();
        if empty_month {
            rows = self
                .categories
                .iter()
                .filter(|c| c.kind == crate::model::CategoryKind::Expense && c.parent_id.is_some())
                .take(14)
                .map(|c| CategoryTotal {
                    category_id: c.id,
                    name: c.name.clone(),
                    kind: c.kind,
                    budget: Money::ZERO,
                    actual: Money::ZERO,
                    count: 0,
                })
                .collect();
        }
        let (column, ascending) = self.budget_sort;
        rows.sort_by(|a, b| {
            let order = match column {
                1 => a.budget.0.cmp(&b.budget.0),
                2 => a.actual.abs().0.cmp(&b.actual.abs().0),
                3 => a.remaining().0.cmp(&b.remaining().0),
                4 => a
                    .used_pct()
                    .partial_cmp(&b.used_pct())
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => a
                    .name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then(a.category_id.cmp(&b.category_id)),
            };
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
        (rows, empty_month)
    }

    pub(super) fn paint_budget(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let right = client.right - 20;
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 180,
            },
        );
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 190,
                right,
                bottom: 710,
            },
        );
        let month = self.budget_month.clone();
        let rows: Vec<CategoryTotal> = self.app.db.budget_view(&month).unwrap_or_default();
        let (income, expense) = self
            .app
            .db
            .month_totals(&month)
            .unwrap_or((Money::ZERO, Money::ZERO));
        // Solo le categorie di spesa entrano nel budget: le entrate hanno un
        // riquadro proprio, altrimenti il «Disponibile» somma mele e pere.
        let expense_rows = |r: &&CategoryTotal| r.kind == crate::model::CategoryKind::Expense;
        let budget_total: Money = rows
            .iter()
            .filter(expense_rows)
            .map(|r| r.budget)
            .fold(Money::ZERO, |a, b| a + b);
        let spent: Money = rows
            .iter()
            .filter(expense_rows)
            .map(|r| r.actual.abs())
            .fold(Money::ZERO, |a, b| a + b);
        let available = budget_total - spent;

        // navigazione fra i mesi
        self.action_button(hdc, 158, 82, 24, "◀", Act::BudgetMonth(-1));
        text(hdc, f, 190, 86, &month_label(&month), Style::Bold, INK);
        self.action_button(hdc, 300, 82, 24, "▶", Act::BudgetMonth(1));
        self.action_button(hdc, 336, 82, 100, "Mese corrente", Act::BudgetMonth(0));
        self.action_button(hdc, 448, 82, 108, "Anno precedente", Act::BudgetMonth(-12));
        self.action_button(hdc, 566, 82, 112, "Anno successivo", Act::BudgetMonth(12));

        self.kpi(
            hdc,
            158,
            106,
            360,
            "Budget del mese",
            &money(&self.app, budget_total),
            "totale pianificato",
            INK,
        );
        self.kpi(
            hdc,
            530,
            106,
            360,
            "Speso",
            &money(&self.app, spent),
            "uscite registrate",
            RED,
        );
        let color = if available.0 < 0 { RED } else { GREEN };
        self.kpi(
            hdc,
            902,
            106,
            360,
            "Disponibile",
            &money(&self.app, available),
            "budget meno spese",
            color,
        );

        let table_top = 192;
        self.table_head(
            hdc,
            158,
            client.right - 28,
            table_top,
            &[
                ("Categoria", 164, false),
                ("Budget", 640, true),
                ("Speso", 790, true),
                ("Differenza", 940, true),
                ("Avanzamento", 970, false),
            ],
        );
        self.hits.add_labeled(
            158,
            table_top,
            630,
            table_top + 19,
            Act::BudgetSort(0),
            "Categoria",
        );
        self.hits.add_labeled(
            630,
            table_top,
            780,
            table_top + 19,
            Act::BudgetSort(1),
            "Budget",
        );
        self.hits.add_labeled(
            780,
            table_top,
            930,
            table_top + 19,
            Act::BudgetSort(2),
            "Speso",
        );
        self.hits.add_labeled(
            930,
            table_top,
            965,
            table_top + 19,
            Act::BudgetSort(3),
            "Differenza",
        );
        self.hits.add_labeled(
            965,
            table_top,
            client.right - 28,
            table_top + 19,
            Act::BudgetSort(4),
            "Avanzamento",
        );
        // Mese senza budget: si mostrano comunque le categorie di spesa, con
        // zero da pianificare, altrimenti la pagina resterebbe vuota e non ci
        // sarebbe dove scrivere il primo importo.
        let (table_rows, empty_month) = self.budget_table();
        let start = self.scroll / 18;
        let mut y = table_top + 20 - (self.scroll % 18);
        let mut shown = 0;
        for (index, row) in table_rows.iter().enumerate().skip(start as usize) {
            if y + 18 > client.bottom - 60 {
                break;
            }
            self.table_row(hdc, 158, client.right - 28, y, index % 2 == 1);
            let name = ellipsis(&row.name, hdc, f, Style::Body, 420);
            text(hdc, f, 164, y + 3, &name, Style::Body, INK);
            text_right(
                hdc,
                f,
                640,
                y + 3,
                &money(&self.app, row.budget),
                Style::Body,
                INK,
            );
            let category = row.category_id;
            // La riga intera apre il budget della categoria: anche il nome è
            // un bersaglio, non solo la casella dell'importo.
            self.hits
                .add(164, y, 648, y + 18, Act::BudgetEdit(category));
            text_right(
                hdc,
                f,
                790,
                y + 3,
                &money(&self.app, row.actual.abs()),
                Style::Body,
                INK,
            );
            let diff = row.budget - row.actual.abs();
            text_right(
                hdc,
                f,
                940,
                y + 3,
                &money(&self.app, diff),
                Style::Body,
                if diff.0 < 0 { RED } else { GREEN },
            );
            // barra di avanzamento
            let track = 210;
            fill(
                hdc,
                Rect {
                    left: 970,
                    top: y + 5,
                    right: 970 + track,
                    bottom: y + 13,
                },
                0x00E8_E8E8,
            );
            let pct = if row.budget.is_zero() {
                0.0
            } else {
                (row.actual.abs().units() / row.budget.units()) as f32
            };
            let filled = ((track as f32) * pct.min(1.0)) as i32;
            fill(
                hdc,
                Rect {
                    left: 970,
                    top: y + 5,
                    right: 970 + filled.max(1),
                    bottom: y + 13,
                },
                if pct > 1.0 { RED } else { GREEN },
            );
            text(
                hdc,
                f,
                1190,
                y + 3,
                &format!("{:.0}%", pct * 100.0),
                Style::Small,
                GRAY,
            );
            y += 18;
            shown += 1;
        }
        if shown == 0 {
            text(
                hdc,
                f,
                170,
                table_top + 34,
                "Nessuna categoria di spesa.",
                Style::Body,
                MUTED,
            );
        }
        if budget_total.is_zero() && shown > 0 {
            let top = (y + 28).min(client.bottom - 260);
            let bottom = top + 170;
            self.soft_card(
                hdc,
                Rect {
                    left: 178,
                    top,
                    right: client.right - 36,
                    bottom,
                },
            );
            text(
                hdc,
                f,
                200,
                top + 22,
                "Nessun limite impostato",
                Style::Heading,
                INK,
            );
            text(
                hdc,
                f,
                200,
                top + 52,
                "Il mese ha già delle uscite, ma manca il budget di riferimento.",
                Style::Body,
                MUTED,
            );
            text(
                hdc,
                f,
                200,
                top + 72,
                "Imposta un limite per categoria: Cifra calcola lo scostamento e l'avanzamento.",
                Style::Body,
                MUTED,
            );
            self.primary_button(
                hdc,
                Rect {
                    left: 200,
                    top: top + 108,
                    right: 388,
                    bottom: top + 138,
                },
                "Budget automatico",
                Act::AutoBudget,
            );
        }
        if empty_month {
            text(
                hdc,
                f,
                158,
                client.bottom - 92,
                "Nessun budget in questo mese: fare clic su un importo della colonna Budget per impostarlo.",
                Style::Body,
                MUTED,
            );
        }
        let days = days_in_month(&month);
        let today = chrono::Local::now().date_naive();
        let fraction = if today.month() as i32 == month_num(&month)
            && today.year().to_string() == month[..4]
        {
            today.day() as f64 / days as f64
        } else {
            1.0
        };
        let projection = Money((spent.units() / fraction.max(0.05) * 100.0).round() as i64);
        text(
            hdc,
            f,
            158,
            client.bottom - 50,
            &format!(
                "Proiezione a fine mese: {}   ·   Entrate {}   ·   Uscite {}",
                money(&self.app, projection),
                money(&self.app, income),
                money(&self.app, expense)
            ),
            Style::Body,
            GRAY,
        );
        let advice = if available.0 < 0 {
            "Il budget del mese è superato: ridurre le spese o aumentare il budget pianificato."
        } else {
            "Il budget del mese è in equilibrio: le spese rientrano nell'importo pianificato."
        };
        icon(hdc, 160, client.bottom - 30, Icon::Warning);
        text(hdc, f, 178, client.bottom - 30, advice, Style::Body, INK);

        // Riepilogo annuale: somma dei dodici budget e delle uscite registrate.
        let year = month[..4].to_string();
        let mut annual_budget = Money::ZERO;
        let mut annual_spent = Money::ZERO;
        for m in 1..=12 {
            let key = format!("{year}-{m:02}");
            if let Ok(rows) = self.app.db.budget_view(&key) {
                for row in rows {
                    if row.kind != crate::model::CategoryKind::Expense {
                        continue;
                    }
                    annual_budget = annual_budget + row.budget;
                    annual_spent = annual_spent + row.actual.abs();
                }
            }
        }
        text(
            hdc,
            f,
            158,
            client.bottom - 70,
            &format!(
                "Anno {year}: budget {}  ·  speso {}  ·  residuo {}",
                money(&self.app, annual_budget),
                money(&self.app, annual_spent),
                money(&self.app, annual_budget - annual_spent)
            ),
            Style::Body,
            if annual_budget.0 < annual_spent.0 {
                RED
            } else {
                INK
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> Shell {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.activate(Act::Go(Page::Budget));
        shell
    }

    #[test]
    fn le_intestazioni_ordinano_la_tabella_e_il_secondo_clic_inverte() {
        let mut shell = budget();
        assert!(!shell.budget_table().0.is_empty());
        shell.activate(Act::BudgetSort(1));
        let ascending = shell.budget_table().0;
        assert!(ascending
            .windows(2)
            .all(|pair| pair[0].budget.0 <= pair[1].budget.0));

        shell.activate(Act::BudgetSort(1));
        let descending = shell.budget_table().0;
        assert!(descending
            .windows(2)
            .all(|pair| pair[0].budget.0 >= pair[1].budget.0));
    }
}
