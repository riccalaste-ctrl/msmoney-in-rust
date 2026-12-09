//! loans — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------------------ Portafoglio

    pub(super) fn paint_loans(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let terms = self.loan_terms.clone();
        let plan = self.loan_plan.clone();
        let principal = terms
            .as_ref()
            .map(|t| t.principal)
            .unwrap_or(Money::from_units(12_000_000));
        let rate = terms.as_ref().map(|t| t.annual_rate).unwrap_or(6.5);
        let months = terms.as_ref().map(|t| t.months).unwrap_or(plan.len() as u32);
        let method = terms
            .as_ref()
            .map(|t| t.method.clone())
            .unwrap_or_else(|| "francese".into());
        let start = terms
            .as_ref()
            .map(|t| t.start)
            .unwrap_or_else(|| chrono::Local::now().date_naive());
        let extra = terms.as_ref().map(|t| t.extra_payment).unwrap_or(Money::ZERO);

        // modulo del piano
        let fields: [(&str, String, i32, i32); 4] = [
            ("Capitale:", money(&self.app, principal), 158, 86),
            ("Tasso annuo %:", format!("{rate:.2}").replace('.', ","), 420, 86),
            ("Rate (mesi):", months.to_string(), 590, 86),
            ("Metodo:", loans::LoanMethod::parse(&method).label().to_string(), 730, 86),
        ];
        for (label, value, x, y) in fields {
            let label_width = measure(hdc, f, Style::Body, label) + 8;
            text(hdc, f, x, y + 4, label, Style::Body, INK);
            let left = x + label_width;
            let right = left + 170;
            fill(hdc, Rect { left, top: y, right, bottom: y + 20 }, WHITE);
            hline(hdc, left, right, y, HDR_EDGE);
            hline(hdc, left, right, y + 19, HDR_EDGE);
            text(hdc, f, left + 4, y + 4, &ellipsis(&value, hdc, f, Style::Body, 160), Style::Body, INK);
            // Il campo apre il modulo delle condizioni: la casella dipinta non
            // riceve testo, il modulo sì.
            self.hits.add(left, y, right, y + 20, Act::LoanEdit);
        }
        text(hdc, f, 158, 116, "Data inizio:", Style::Body, INK);
        fill(hdc, Rect { left: 230, top: 112, right: 390, bottom: 132 }, WHITE);
        hline(hdc, 230, 390, 112, HDR_EDGE);
        hline(hdc, 230, 390, 131, HDR_EDGE);
        text(hdc, f, 234, 116, &date_it(start), Style::Body, INK);
        self.hits.add(230, 112, 390, 132, Act::LoanEdit);
        text(hdc, f, 410, 116, "Rata extra:", Style::Body, INK);
        fill(hdc, Rect { left: 482, top: 112, right: 612, bottom: 132 }, WHITE);
        hline(hdc, 482, 612, 112, HDR_EDGE);
        hline(hdc, 482, 612, 131, HDR_EDGE);
        text(hdc, f, 486, 116, &money(&self.app, extra), Style::Body, INK);
        self.hits.add(482, 112, 612, 132, Act::LoanEdit);
        self.action_button(hdc, 630, 112, 110, "Calcola piano", Act::LoanCalc);
        self.action_button(hdc, 760, 112, 170, "Modifica prestito...", Act::LoanModify);

        let first = plan.first().map(|r| r.payment).unwrap_or(Money::ZERO);
        let interest = loans::total_interest(&plan);
        let paid = loans::total_paid(&plan);
        let residual = plan.last().map(|r| r.balance).unwrap_or(Money::ZERO);
        self.kpi(hdc, 158, 148, 250, "Prima rata", &money(&self.app, first), &format!("{} rate", plan.len()), INK);
        self.kpi(hdc, 420, 148, 250, "Totale interessi", &money(&self.app, interest), "costo del prestito", RED);
        self.kpi(hdc, 682, 148, 250, "Totale pagato", &money(&self.app, paid), "capitale + interessi", INK);
        self.kpi(
            hdc,
            944,
            148,
            250,
            "Residuo finale",
            &money(&self.app, residual),
            if residual.is_zero() { "piano chiuso" } else { "capitale residuo" },
            GREEN,
        );
        if !self.status.is_empty() {
            let status = ellipsis(&self.status, hdc, f, Style::Small, 700);
            text(hdc, f, 520, 218, &status, Style::Small, MUTED);
        } else if terms.is_none() {
            let message = if self.loan_account.is_some() {
                "Condizioni del prestito non disponibili: aprire le condizioni."
            } else {
                "Nessun prestito registrato: il piano mostrato è un esempio."
            };
            text(hdc, f, 640, 218, message, Style::Small, MUTED);
        }

        // grafico del capitale residuo
        let chart_top = 236;
        let chart_bottom = 330;
        let chart_left = 250;
        let chart_right = client.right - 40;
        text(hdc, f, 158, 216, "Capitale residuo", Style::Body, INK);
        hline(hdc, chart_left, chart_right, chart_bottom, GRID);
        vline(hdc, chart_left, chart_top, chart_bottom, GRID);
        if plan.len() > 1 {
            let max = plan[0].balance.max(principal).units().max(1.0);
            for i in 0..4 {
                let value = max * (i as f64) / 3.0;
                let y = chart_bottom - ((chart_bottom - chart_top) as f64 * (i as f64) / 3.0) as i32;
                hline(hdc, chart_left, chart_right, y, 0x00EE_EEEE);
                text_right(
                    hdc,
                    f,
                    chart_left - 6,
                    y - 4,
                    &money(&self.app, Money::from_float(value)),
                    Style::Small,
                    GRAY,
                );
            }
            let count = plan.len() as f32;
            let width = (chart_right - chart_left) as f32;
            let height = (chart_bottom - chart_top) as f32;
            let pen = unsafe { CreatePen(0, 1, HEAD_BLUE) };
            unsafe {
                let old = SelectObject(hdc, pen);
                let first_balance = plan[0].balance.units() as f32;
                MoveToEx(
                    hdc,
                    chart_left,
                    chart_bottom - (first_balance / max as f32 * height) as i32,
                    std::ptr::null_mut(),
                );
                for (i, row) in plan.iter().enumerate() {
                    let x = chart_left + (width * i as f32 / (count - 1.0)) as i32;
                    let y = chart_bottom - (row.balance.units() as f32 / max as f32 * height) as i32;
                    LineTo(hdc, x, y);
                }
                SelectObject(hdc, old);
                DeleteObject(pen);
            }
        }

        // tabella del piano
        let table_top = 348;
        self.table_head(
            hdc,
            158,
            client.right - 28,
            table_top,
            &[
                ("N.", 164, false),
                ("Data", 210, false),
                ("Rata", 700, true),
                ("Interessi", 850, true),
                ("Capitale", 1000, true),
                ("Residuo", 1200, true),
            ],
        );
        let start = self.scroll / 16;
        let mut y = table_top + 20 - (self.scroll % 16);
        let mut shown = 0;
        for row in plan.iter().skip(start as usize) {
            if y + 16 > client.bottom - 26 {
                break;
            }
            self.table_row(hdc, 158, client.right - 28, y, (shown as i32) % 2 == 1);
            text(hdc, f, 164, y + 2, &row.number.to_string(), Style::Body, MUTED);
            text(hdc, f, 210, y + 2, &date_it(row.date), Style::Body, INK);
            text_right(hdc, f, 700, y + 2, &money(&self.app, row.payment), Style::Body, INK);
            text_right(hdc, f, 850, y + 2, &money(&self.app, row.interest), Style::Body, RED);
            text_right(hdc, f, 1000, y + 2, &money(&self.app, row.principal), Style::Body, INK);
            text_right(hdc, f, 1200, y + 2, &money(&self.app, row.balance), Style::Body, MUTED);
            y += 16;
            shown += 1;
        }
    }
}
