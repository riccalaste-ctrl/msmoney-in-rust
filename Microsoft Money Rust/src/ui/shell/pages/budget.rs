//! budget — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ---------------------------------------------------------------- Budget

    pub(super) fn paint_budget(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let month = self.budget_month.clone();
        let rows: Vec<CategoryTotal> = self.app.db.budget_view(&month).unwrap_or_default();
        let (income, expense) = self.app.db.month_totals(&month).unwrap_or((Money::ZERO, Money::ZERO));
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

        self.kpi(hdc, 158, 112, 360, "Budget del mese", &money(&self.app, budget_total), "totale pianificato", INK);
        self.kpi(hdc, 530, 112, 360, "Speso", &money(&self.app, spent), "uscite registrate", RED);
        let color = if available.0 < 0 { RED } else { GREEN };
        self.kpi(hdc, 902, 112, 360, "Disponibile", &money(&self.app, available), "budget meno spese", color);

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
        let mut table_rows: Vec<CategoryTotal> = rows
            .iter()
            .filter(|r| r.kind == crate::model::CategoryKind::Expense)
            .cloned()
            .collect();
        // Mese senza budget: si mostrano comunque le categorie di spesa, con
        // zero da pianificare, altrimenti la pagina resterebbe vuota e non ci
        // sarebbe dove scrivere il primo importo.
        let empty_month = table_rows.is_empty();
        if empty_month {
            table_rows = self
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
            text_right(hdc, f, 640, y + 3, &money(&self.app, row.budget), Style::Body, INK);
            let category = row.category_id;
            // La riga intera apre il budget della categoria: anche il nome è
            // un bersaglio, non solo la casella dell'importo.
            self.hits.add(164, y, 648, y + 18, Act::BudgetEdit(category));
            text_right(hdc, f, 790, y + 3, &money(&self.app, row.actual.abs()), Style::Body, INK);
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
            fill(hdc, Rect { left: 970, top: y + 5, right: 970 + track, bottom: y + 13 }, 0x00E8_E8E8);
            let pct = if row.budget.is_zero() { 0.0 } else { (row.actual.abs().units() / row.budget.units()) as f32 };
            let filled = ((track as f32) * pct.min(1.0)) as i32;
            fill(
                hdc,
                Rect { left: 970, top: y + 5, right: 970 + filled.max(1), bottom: y + 13 },
                if pct > 1.0 { RED } else { GREEN },
            );
            text(hdc, f, 1190, y + 3, &format!("{:.0}%", pct * 100.0), Style::Small, GRAY);
            y += 18;
            shown += 1;
        }
        if shown == 0 {
            text(hdc, f, 170, table_top + 34, "Nessuna categoria di spesa.", Style::Body, MUTED);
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
        let fraction = if today.month() as i32 == month_num(&month) && today.year().to_string() == month[..4] {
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
            if annual_budget.0 < annual_spent.0 { RED } else { INK },
        );
    }
}
