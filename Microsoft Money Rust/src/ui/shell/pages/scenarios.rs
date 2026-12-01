//! scenarios — proiezioni del patrimonio costruite sul flusso di cassa reale.
//!
//! Non si inventano tassi di crescita: i tre scenari sono i valori minimo,
//! medio e massimo degli ultimi mesi con movimenti. Il patrimonio di partenza
//! è quello attuale e la proiezione è lineare sul flusso mensile scelto; la
//! pagina dichiara sempre il periodo usato e l'orizzonte.

use chrono::{Months, NaiveDate};

use super::super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scenario {
    pub name: &'static str,
    pub monthly: Money,
    pub active_months: usize,
}

pub(crate) fn build(flow: &[CashFlowMonth], fallback: Money) -> Vec<Scenario> {
    let values: Vec<Money> = flow
        .iter()
        .filter(|month| !month.inflow.is_zero() || !month.outflow.is_zero())
        .map(|month| month.net())
        .collect();
    if values.is_empty() {
        return vec![
            Scenario {
                name: "Prudente",
                monthly: fallback,
                active_months: 0,
            },
            Scenario {
                name: "Base",
                monthly: fallback,
                active_months: 0,
            },
            Scenario {
                name: "Ottimista",
                monthly: fallback,
                active_months: 0,
            },
        ];
    }
    let recent = &values[values.len().saturating_sub(6)..];
    let min = *recent.iter().min().unwrap_or(&Money::ZERO);
    let max = *recent.iter().max().unwrap_or(&Money::ZERO);
    let sum: i64 = recent.iter().map(|value| value.0).sum();
    let average = Money::from_cents(sum / recent.len() as i64);
    vec![
        Scenario {
            name: "Prudente",
            monthly: min,
            active_months: recent.len(),
        },
        Scenario {
            name: "Base",
            monthly: average,
            active_months: recent.len(),
        },
        Scenario {
            name: "Ottimista",
            monthly: max,
            active_months: recent.len(),
        },
    ]
}

pub(crate) fn project(net_worth: Money, monthly: Money, months: u32) -> Money {
    Money::from_cents(net_worth.0 + monthly.0 * months as i64)
}

const HORIZONS: [u32; 3] = [12, 36, 60];

impl Shell {
    pub(crate) fn reload_scenarios(&mut self) {
        let today = crate::model::today();
        let end = self
            .app
            .db
            .latest_transaction_month()
            .and_then(|month| NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d").ok())
            .unwrap_or(today);
        let start = end.checked_sub_months(Months::new(11)).unwrap_or(end);
        self.scenario_flow =
            crate::engine::reports::cash_flow(&self.app.db, start, 12).unwrap_or_default();
    }

    pub(super) fn paint_scenarios(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 28;
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 414,
            },
        );
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 426,
                right,
                bottom: 690,
            },
        );
        let fallback = self.app.snapshot.month_income - self.app.snapshot.month_expense;
        let scenarios = build(&self.scenario_flow, fallback);
        let horizon = HORIZONS[self.scenario_horizon.min(HORIZONS.len() - 1)];
        let net = self.app.snapshot.net_worth;
        let base = scenarios
            .iter()
            .find(|scenario| scenario.name == "Base")
            .map(|scenario| scenario.monthly)
            .unwrap_or(Money::ZERO);
        let active = scenarios
            .first()
            .map(|scenario| scenario.active_months)
            .unwrap_or(0);

        // Linguette dell'orizzonte, come le linguette delle fatture.
        let labels = ["1 anno", "3 anni", "5 anni"];
        let mut left = 158;
        for (index, label) in labels.iter().enumerate() {
            let width = measure(hdc, f, Style::Body, label) + 22;
            let rect = Rect {
                left,
                top: 84,
                right: left + width,
                bottom: 108,
            };
            if self.scenario_horizon == index {
                self.primary_button(hdc, rect, label, Act::ScenarioHorizon(index));
            } else {
                self.secondary_button(hdc, rect, label, Act::ScenarioHorizon(index));
            }
            left += width + 4;
        }
        hline(hdc, 158, right, 106, HDR_EDGE);

        let note = if active == 0 {
            "Dati insufficienti: uso l'ultimo mese dell'archivio.".to_string()
        } else {
            format!(
                "Patrimonio netto {} · flusso base {} · proiezione lineare sugli ultimi {active} mesi",
                money(&self.app, net),
                money(&self.app, base)
            )
        };
        c.text(
            158,
            110,
            &ellipsis(&note, hdc, f, Style::Small, right - 158),
            Style::Small,
            MUTED,
        );

        c.text(
            158,
            132,
            "Andamento previsto del patrimonio",
            Style::Bold,
            HEAD_BLUE,
        );
        hline(hdc, 158, right, 146, RULE);
        let mut legend_left = right - 340;
        for (index, scenario) in scenarios.iter().enumerate() {
            let color = scenario_color(index);
            fill(
                hdc,
                Rect {
                    left: legend_left,
                    top: 136,
                    right: legend_left + 14,
                    bottom: 139,
                },
                color,
            );
            c.text(legend_left + 20, 132, scenario.name, Style::Small, MUTED);
            legend_left += 115;
        }
        draw_scenario_chart(hdc, self, &scenarios, net, horizon, client);

        self.section(hdc, 158, 422, "Confronto per orizzonte", right);
        let table_top = 462;
        self.table_head(
            hdc,
            158,
            right,
            table_top,
            &[
                ("Scenario", 164, false),
                ("Flusso mensile", 700, true),
                ("1 anno", 890, true),
                ("3 anni", 1080, true),
                ("5 anni", 1300, true),
            ],
        );
        let mut y = table_top + 20;
        let mut shown = 0usize;
        for scenario in &scenarios {
            self.table_row(hdc, 158, right, y, shown % 2 == 1);
            c.text(164, y + 3, scenario.name, Style::Body, INK);
            text_right(
                hdc,
                f,
                700,
                y + 3,
                &money(&self.app, scenario.monthly),
                Style::Body,
                if scenario.monthly.0 < 0 {
                    NEGATIVE
                } else {
                    POSITIVE
                },
            );
            for (column, months) in [(890, 12), (1080, 36), (1300, 60)] {
                let value = project(net, scenario.monthly, months);
                text_right(
                    hdc,
                    f,
                    column,
                    y + 3,
                    &money(&self.app, value),
                    Style::Body,
                    if value.0 < 0 { NEGATIVE } else { INK },
                );
            }
            y += 20;
            shown += 1;
        }

        c.text(
            158,
            client.bottom - 46,
            "I dati vengono dal flusso di cassa locale; nessun valore viene inviato in rete.",
            Style::Small,
            MUTED,
        );
        let y_btn = client.bottom - 28;
        self.action_button(
            hdc,
            right - 360,
            y_btn,
            150,
            "Apri i piani",
            Act::Go(Page::Planning),
        );
        self.action_button(
            hdc,
            right - 200,
            y_btn,
            200,
            "Riduci il debito",
            Act::Go(Page::DebtPlan),
        );
    }
}

fn scenario_color(index: usize) -> u32 {
    match index {
        0 => WARNING,
        1 => ACCENT_DARK,
        _ => POSITIVE,
    }
}

/// Grafico a linee dei tre scenari: assi, griglia e legenda sono disegnati a
/// mano, così le linee restano nette e non dipendono da una bitmap.
fn draw_scenario_chart(
    hdc: Hdc,
    shell: &Shell,
    scenarios: &[Scenario],
    net: Money,
    horizon: u32,
    client: Rect,
) {
    let f = shell.fonts;
    let c = Canvas::new(hdc, f);
    let left = 280;
    let right = client.right - 40;
    let top = 154;
    let bottom = 400;
    fill(
        hdc,
        Rect {
            left,
            top,
            right,
            bottom,
        },
        WHITE,
    );

    let mut low = 0.0f64;
    let mut high = 0.0f64;
    for scenario in scenarios {
        for value in [net, project(net, scenario.monthly, horizon)] {
            low = low.min(value.units());
            high = high.max(value.units());
        }
    }
    if (high - low).abs() < 1.0 {
        high = low + 1.0;
    }
    let span = high - low;
    let y_of =
        |value: f64| bottom - (((value - low) / span) * (bottom - top) as f64).round() as i32;

    for step in 0..=4 {
        let value = high - span * step as f64 / 4.0;
        let y = y_of(value);
        hline(hdc, left, right, y, GRID);
        text_right(
            hdc,
            f,
            left - 8,
            y - 4,
            &money(&shell.app, Money::from_float(value)),
            Style::Small,
            MUTED,
        );
    }
    for step in 0..=4 {
        let x = left + (right - left) * step / 4;
        let months = horizon * step as u32 / 4;
        let label = if step == 0 {
            "oggi".to_string()
        } else {
            format!("{months} mesi")
        };
        let width = measure(hdc, f, Style::Small, &label);
        // Anche la prima e l'ultima etichetta restano dentro l'area del
        // grafico, con un margine dalla verticale e dal bordo destro: appoggiate
        // al pixel del bordo, «oggi» e «12 mesi» toccavano l'asse.
        let text_x = (x - width / 2).max(left + 4).min(right - width - 4);
        text(
            hdc,
            f,
            text_x,
            bottom + 4,
            &label,
            Style::Small,
            MUTED,
        );
    }
    vline(hdc, left, top, bottom, BORDER_STRONG);
    hline(hdc, left, right, bottom, BORDER_STRONG);

    for (index, scenario) in scenarios.iter().enumerate() {
        let color = scenario_color(index);
        let pen = unsafe { CreatePen(0, 2, color) };
        let old = unsafe { SelectObject(hdc, pen) };
        let steps = 36;
        for step in 0..=steps {
            let month = (horizon as f64 * step as f64 / steps as f64).round() as u32;
            let x = left + (right - left) * step / steps;
            let y = y_of(project(net, scenario.monthly, month).units());
            if step == 0 {
                unsafe {
                    MoveToEx(hdc, x, y, std::ptr::null_mut());
                }
            } else {
                unsafe {
                    LineTo(hdc, x, y);
                }
            }
        }
        unsafe {
            SelectObject(hdc, old);
            DeleteObject(pen);
        }
        let end_y = y_of(project(net, scenario.monthly, horizon).units());
        // Il marcatore terminale resta dentro l'area del grafico: sul valore
        // massimo/minimo il quadratino non deve sbordare oltre la griglia.
        let marker_y = end_y.clamp(top + 3, bottom - 3);
        fill(
            hdc,
            Rect {
                left: right - 7,
                top: marker_y - 3,
                right: right - 1,
                bottom: marker_y + 3,
            },
            color,
        );
    }
    let _ = c;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::reports::CashFlowMonth;

    fn month(inflow: i64, outflow: i64) -> CashFlowMonth {
        CashFlowMonth {
            month: "2026-01".into(),
            inflow: Money(inflow),
            outflow: Money(outflow),
            categories: Vec::new(),
        }
    }

    #[test]
    fn gli_scenari_usano_minimo_medio_e_massimo() {
        let flow = [
            month(100_00, 40_00),
            month(100_00, 70_00),
            month(120_00, 40_00),
        ];
        let rows = build(&flow, Money::ZERO);
        assert_eq!(rows[0].name, "Prudente");
        assert_eq!(rows[0].monthly, Money(30_00));
        assert_eq!(rows[1].monthly, Money(56_66));
        assert_eq!(rows[2].monthly, Money(80_00));
    }

    #[test]
    fn la_proiezione_e_lineare_e_parte_dal_patrimonio() {
        let start = Money(1_000_00);
        assert_eq!(project(start, Money(100_00), 12), Money(2_200_00));
        assert_eq!(project(start, Money(-50_00), 3), Money(850_00));
    }

    #[test]
    fn senza_storico_si_usa_il_fallback_senza_inventare_mesi() {
        let rows = build(&[], Money(25_00));
        assert!(rows.iter().all(|scenario| scenario.monthly == Money(25_00)));
        assert!(rows.iter().all(|scenario| scenario.active_months == 0));
    }
}
