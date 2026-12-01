//! loans — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------------------ Portafoglio

    pub(super) fn paint_loans(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 20;
        let bottom = client.bottom - 14;
        let terms = self.loan_terms.clone();
        let plan = self.loan_plan.clone();
        let principal = terms
            .as_ref()
            .map(|t| t.principal)
            .unwrap_or(Money::from_units(12_000_000));
        let rate = terms.as_ref().map(|t| t.annual_rate).unwrap_or(6.5);
        let months = terms
            .as_ref()
            .map(|t| t.months)
            .unwrap_or(plan.len() as u32);
        let method = terms
            .as_ref()
            .map(|t| t.method.clone())
            .unwrap_or_else(|| "francese".into());
        let start = terms
            .as_ref()
            .map(|t| t.start)
            .unwrap_or_else(|| crate::model::month_bounds(&self.app.month).0);
        let extra = terms
            .as_ref()
            .map(|t| t.extra_payment)
            .unwrap_or(Money::ZERO);

        // ---------------------------------------------------------- testata
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 168,
            },
        );
        text(hdc, f, 176, 90, "PRESTITI E MUTUI", Style::Label, ACCENT_DARK);
        text(hdc, f, 176, 104, "Piano di ammortamento", Style::Heading, INK);
        let subtitle = if !self.status.is_empty() {
            ellipsis(&self.status, hdc, f, Style::Body, 760)
        } else if terms.is_none() {
            if self.loan_account.is_some() {
                "Condizioni non disponibili: apri le condizioni del prestito.".into()
            } else {
                "Nessun prestito registrato: il piano mostrato è un esempio.".into()
            }
        } else {
            format!(
                "Capitale {} · tasso {:.2}% · {} rate · metodo {}",
                money(&self.app, principal),
                rate,
                months,
                loans::LoanMethod::parse(&method).label()
            )
        };
        text(hdc, f, 176, 136, &subtitle, Style::Body, MUTED);
        self.primary_button(
            hdc,
            Rect {
                left: right - 210,
                top: 94,
                right: right - 20,
                bottom: 122,
            },
            "Modifica prestito…",
            Act::LoanModify,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 210,
                top: 128,
                right: right - 20,
                bottom: 154,
            },
            "Calcola piano",
            Act::LoanCalc,
        );

        // ---------------------------------------------------------- condizioni
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 176,
                right,
                bottom: 288,
            },
        );
        let fields: [(&str, String, i32, i32); 4] = [
            ("CAPITALE", money(&self.app, principal), 176, 190),
            (
                "TASSO ANNUO",
                format!("{rate:.2}%").replace('.', ","),
                470,
                190,
            ),
            ("RATE (MESI)", months.to_string(), 700, 190),
            (
                "METODO",
                loans::LoanMethod::parse(&method).label().to_string(),
                900,
                190,
            ),
        ];
        for (label, value, x, y) in &fields {
            text(hdc, f, *x, *y, label, Style::Label, MUTED);
            text(
                hdc,
                f,
                *x,
                *y + 16,
                &ellipsis(value, hdc, f, Style::Bold, 220),
                Style::Bold,
                INK,
            );
            self.hits.add(*x, *y - 2, *x + 240, *y + 34, Act::LoanEdit);
        }
        let start_fields: [(&str, String, i32); 2] = [
            ("DATA INIZIO", date_it(start), 176),
            ("RATA EXTRA", money(&self.app, extra), 470),
        ];
        for (label, value, x) in &start_fields {
            text(hdc, f, *x, 242, label, Style::Label, MUTED);
            text(
                hdc,
                f,
                *x,
                258,
                &ellipsis(value, hdc, f, Style::Bold, 220),
                Style::Bold,
                INK,
            );
            self.hits.add(*x, 240, *x + 240, 276, Act::LoanEdit);
        }
        text_right(
            hdc,
            f,
            right - 24,
            250,
            "Clic su un valore per aprire le condizioni",
            Style::Small,
            GRAY,
        );

        // ------------------------------------------------------------- KPI
        let first = plan.first().map(|r| r.payment).unwrap_or(Money::ZERO);
        let interest = loans::total_interest(&plan);
        let paid = loans::total_paid(&plan);
        let residual = plan.last().map(|r| r.balance).unwrap_or(Money::ZERO);
        let gap = 10;
        let card_width = (right - 156 - gap * 3) / 4;
        let kpis = [
            (
                "PRIMA RATA",
                first,
                format!("{} rate", plan.len()),
                INK,
            ),
            (
                "TOTALE INTERESSI",
                interest,
                "costo del prestito".into(),
                RED,
            ),
            (
                "TOTALE PAGATO",
                paid,
                "capitale + interessi".into(),
                INK,
            ),
            (
                "RESIDUO FINALE",
                residual,
                if residual.is_zero() {
                    "piano chiuso".into()
                } else {
                    "capitale residuo".into()
                },
                if residual.is_zero() { GREEN } else { INK },
            ),
        ];
        for (index, (label, value, caption, color)) in kpis.iter().enumerate() {
            self.kpi(
                hdc,
                156 + index as i32 * (card_width + gap),
                298,
                card_width,
                label,
                &money(&self.app, *value),
                caption,
                *color,
            );
        }

        // ------------------------------------------------------------ grafico
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 372,
                right,
                bottom: 478,
            },
        );
        text(hdc, f, 176, 386, "Capitale residuo", Style::Bold, INK);
        let chart_left = 250;
        let chart_right = right - 40;
        let chart_top = 410;
        let chart_bottom = 456;
        if plan.len() > 1 {
            let start_balance = plan[0].balance.max(principal).units().max(1.0);
            let count = plan.len() as f32;
            let width = (chart_right - chart_left) as f32;
            let height = (chart_bottom - chart_top) as f32;
            let y_at = |value: f32| chart_bottom - (value / start_balance as f32 * height) as i32;
            text_right(
                hdc,
                f,
                right - 24,
                386,
                &format!(
                    "{} — {}",
                    date_it(start),
                    plan.last().map(|row| date_it(row.date)).unwrap_or_default()
                ),
                Style::Small,
                MUTED,
            );
            // Riempimento tenue sotto la curva: dà profondità al grafico senza
            // spostare né il titolo né la tabella.
            let mut x = chart_left;
            while x < chart_right {
                let pos = (x - chart_left) as f32 / width * (count - 1.0);
                let index = (pos.floor() as usize).min(plan.len() - 1);
                let next = (index + 1).min(plan.len() - 1);
                let fraction = pos - index as f32;
                let balance = plan[index].balance.units() as f32
                    + (plan[next].balance.units() as f32 - plan[index].balance.units() as f32)
                        * fraction;
                let top = y_at(balance);
                fill(
                    hdc,
                    Rect {
                        left: x,
                        top,
                        right: (x + 2).min(chart_right),
                        bottom: chart_bottom,
                    },
                    ACCENT_SOFT,
                );
                x += 2;
            }
            for i in 0..4 {
                let value = start_balance * (i as f64) / 3.0;
                let y = y_at((i as f64 / 3.0 * start_balance) as f32);
                hline(hdc, chart_left, chart_right, y, CHART_GRID);
                text_right(
                    hdc,
                    f,
                    chart_left - 8,
                    y - 4,
                    &money(&self.app, Money::from_float(value)),
                    Style::Small,
                    GRAY,
                );
            }
            hline(hdc, chart_left, chart_right, chart_bottom, BORDER);
            vline(hdc, chart_left, chart_top, chart_bottom, BORDER);

            let pen = unsafe { CreatePen(0, 2, ACCENT) };
            unsafe {
                let old = SelectObject(hdc, pen);
                MoveToEx(
                    hdc,
                    chart_left,
                    y_at(plan[0].balance.units() as f32),
                    std::ptr::null_mut(),
                );
                for (i, row) in plan.iter().enumerate() {
                    let x = chart_left + (width * i as f32 / (count - 1.0)) as i32;
                    LineTo(hdc, x, y_at(row.balance.units() as f32));
                }
                SelectObject(hdc, old);
                DeleteObject(pen);
            }
            // Punto finale: chiude la curva e rende leggibile il residuo.
            let last = plan.last().expect("piano non vuoto");
            let end_y = y_at(last.balance.units() as f32);
            let dot = Rect {
                left: chart_right - 4,
                top: end_y - 4,
                right: chart_right + 4,
                bottom: end_y + 4,
            };
            c.round_rect(dot, 4, ACCENT, ACCENT);
            // Le due etichette restano dentro il grafico: appoggiate alla
            // verticale e al bordo destro, la prima lettera finiva sopra la
            // linea dell'asse.
            text(hdc, f, chart_left + 4, chart_bottom + 5, "Inizio", Style::Small, MUTED);
            let end = plan.last().map(|row| date_it(row.date)).unwrap_or_default();
            text_right(
                hdc,
                f,
                chart_right - 4,
                chart_bottom + 5,
                &end,
                Style::Small,
                MUTED,
            );
        } else {
            text(
                hdc,
                f,
                176,
                414,
                "Il piano non contiene rate da disegnare.",
                Style::Body,
                MUTED,
            );
        }

        // ------------------------------------------------------------ tabella
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 486,
                right,
                bottom,
            },
        );
        self.table_head(
            hdc,
            164,
            right - 16,
            500,
            &[
                ("N.", 178, false),
                ("Data", 224, false),
                ("Rata", 700, true),
                ("Interessi", 850, true),
                ("Capitale", 1010, true),
                ("Residuo", right - 24, true),
            ],
        );
        let start_row = self.scroll.max(0) as usize / 16;
        let mut y = 520;
        let rows_bottom = bottom - 12;
        let mut shown = 0;
        for row in plan.iter().skip(start_row) {
            if y + 16 > rows_bottom {
                break;
            }
            self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
            text(
                hdc,
                f,
                178,
                y + 2,
                &row.number.to_string(),
                Style::Body,
                MUTED,
            );
            text(hdc, f, 224, y + 2, &date_it(row.date), Style::Body, INK);
            text_right(
                hdc,
                f,
                700,
                y + 2,
                &money(&self.app, row.payment),
                Style::Body,
                INK,
            );
            text_right(
                hdc,
                f,
                850,
                y + 2,
                &money(&self.app, row.interest),
                Style::Body,
                NEGATIVE,
            );
            text_right(
                hdc,
                f,
                1010,
                y + 2,
                &money(&self.app, row.principal),
                Style::Body,
                INK,
            );
            text_right(
                hdc,
                f,
                right - 24,
                y + 2,
                &money(&self.app, row.balance),
                Style::Body,
                MUTED,
            );
            y += 16;
            shown += 1;
        }
        if shown == 0 {
            text(
                hdc,
                f,
                178,
                538,
                "Nessuna rata nel piano.",
                Style::Body,
                MUTED,
            );
        }
    }
}
