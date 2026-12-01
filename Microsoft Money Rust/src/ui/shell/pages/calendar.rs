//! calendar — il calendario mensile delle scadenze.
//!
//! È la facciata che l'originale apriva da «Vai al Calendario»: una griglia
//! del mese, non il filtro dell'elenco Pagamenti. Le occorrenze vengono dalle
//! stesse serie di `Scheduled` usate da Pagamenti; il giorno scelto apre il
//! dettaglio a destra e conserva le azioni Registra/Modifica della vecchia
//! vista egui.

use chrono::{Datelike, Months, NaiveDate};

use super::super::*;

const LEFT: i32 = 168;
const LEFT_RIGHT: i32 = 896;
const DETAIL_LEFT: i32 = 916;
const CELL_TOP: i32 = 222;
const CELL_H: i32 = 64;
const WEEKDAYS: [&str; 7] = ["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"];

#[derive(Clone)]
struct Item {
    series: i64,
    date: NaiveDate,
    payee: String,
    account: String,
    amount: Money,
}

fn month_start(month: &str) -> Option<NaiveDate> {
    let mut parts = month.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, 1)
}

fn month_end(first: NaiveDate) -> NaiveDate {
    first
        .checked_add_months(Months::new(1))
        .and_then(|next| next.pred_opt())
        .unwrap_or(first)
}

/// Le occorrenze della serie che cadono nel mese. `remaining` limita le rate,
/// come nell'elenco Pagamenti; un massimo di 400 iterazioni protegge da una
/// ricorrenza malformata.
fn occurrences_in_month(scheduled: &[Scheduled], first: NaiveDate, last: NaiveDate) -> Vec<Item> {
    let mut out = Vec::new();
    for series in scheduled {
        for index in 0..400u32 {
            if series.remaining.is_some_and(|left| index >= left) {
                break;
            }
            let Some(date) = series.occurrence(index) else {
                break;
            };
            if date > last {
                break;
            }
            if date >= first {
                out.push(Item {
                    series: series.id,
                    date,
                    payee: if series.payee.trim().is_empty() {
                        if series.amount.0 < 0 {
                            "<Prelievo>".into()
                        } else {
                            "<Deposito>".into()
                        }
                    } else {
                        series.payee.clone()
                    },
                    account: String::new(),
                    amount: series.amount,
                });
            }
            if !series.recurring() {
                break;
            }
        }
    }
    out.sort_by(|a, b| a.date.cmp(&b.date).then(a.payee.cmp(&b.payee)));
    out
}

impl Shell {
    pub(crate) fn shift_calendar_month(&mut self, delta: i32) {
        let first = month_start(&self.calendar_month).unwrap_or_else(|| {
            let today = crate::model::today();
            NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today)
        });
        let shifted = if delta >= 0 {
            first.checked_add_months(Months::new(delta as u32))
        } else {
            first.checked_sub_months(Months::new((-delta) as u32))
        }
        .unwrap_or(first);
        self.calendar_month = shifted.format("%Y-%m").to_string();
        self.calendar_day = None;
        self.scroll = 0;
    }

    pub(super) fn paint_calendar(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 20;
        let bottom = client.bottom - 14;
        let today = crate::model::today();
        let first = month_start(&self.calendar_month)
            .or_else(|| NaiveDate::from_ymd_opt(today.year(), today.month(), 1))
            .unwrap_or(today);
        let last = month_end(first);
        let days = last.day() as i32;
        let offset = first.weekday().num_days_from_monday() as i32;
        let rows = ((offset + days + 6) / 7).max(1);
        let mut items = occurrences_in_month(&self.scheduled, first, last);
        for item in &mut items {
            item.account = self
                .app
                .accounts
                .iter()
                .find(|account| {
                    account.id
                        == self
                            .scheduled
                            .iter()
                            .find(|series| series.id == item.series)
                            .map(|series| series.account_id)
                            .unwrap_or(0)
                })
                .map(|account| account.name.clone())
                .unwrap_or_default();
        }
        let total: Money = items
            .iter()
            .map(|item| item.amount)
            .fold(Money::ZERO, |a, b| a + b);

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
        text(hdc, f, 176, 90, "CALENDARIO", Style::Label, ACCENT_DARK);
        text(
            hdc,
            f,
            176,
            104,
            &month_label(&first.format("%Y-%m").to_string()),
            Style::Heading,
            INK,
        );
        let archive = if self.app.month == first.format("%Y-%m").to_string() {
            String::new()
        } else {
            format!(" · archivio {}", month_label(&self.app.month))
        };
        text(
            hdc,
            f,
            176,
            136,
            &format!(
                "{} scadenze · totale {}{}",
                items.len(),
                money(&self.app, total),
                archive
            ),
            Style::Body,
            MUTED,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 350,
                top: 92,
                right: right - 322,
                bottom: 120,
            },
            "‹",
            Act::CalendarMonth(-1),
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 316,
                top: 92,
                right: right - 288,
                bottom: 120,
            },
            "›",
            Act::CalendarMonth(1),
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 280,
                top: 92,
                right: right - 198,
                bottom: 120,
            },
            "Oggi",
            Act::CalendarToday,
        );
        self.primary_button(
            hdc,
            Rect {
                left: right - 190,
                top: 92,
                right: right - 20,
                bottom: 120,
            },
            "Nuova scadenza",
            Act::ScheduleNew,
        );

        // ---------------------------------------------------------- griglia
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 170,
                right: LEFT_RIGHT + 8,
                bottom,
            },
        );
        text(hdc, f, 176, 184, "SCADENZE DEL MESE", Style::Label, MUTED);
        let cell_w = (LEFT_RIGHT - LEFT) / 7;
        for (index, label) in WEEKDAYS.iter().enumerate() {
            // Allineate al numero del giorno: la griglia si legge per colonne.
            text(
                hdc,
                f,
                LEFT + index as i32 * cell_w + 10,
                202,
                label,
                Style::Small,
                MUTED,
            );
        }

        // Se oggi non ha scadenze, apri il primo giorno del mese che ne ha:
        // la griglia resta popolata e il pannello di dettaglio non parte
        // vuoto, pur restando «Oggi» il giorno marcato sulla griglia.
        let fallback = if today >= first && today <= last && items.iter().any(|item| item.date == today)
        {
            today
        } else {
            items
                .iter()
                .map(|item| item.date)
                .min()
                .unwrap_or(if today >= first && today <= last { today } else { first })
        };
        let selected = self
            .calendar_day
            .filter(|day| *day >= first && *day <= last)
            .unwrap_or(fallback);
        // Le settimane del mese riempiono lo spazio disponibile: agosto 2000
        // ne ha cinque, novembre 2026 sei. Con un'altezza fissa il mese corto
        // lasciava una fascia bianca prima del riepilogo.
        let summary_top = CELL_TOP + 6 * CELL_H + 12;
        let cell_h = ((summary_top - CELL_TOP) / rows).clamp(56, 80);
        let mut day = 1 - offset;
        for row in 0..rows {
            for column in 0..7 {
                let cell_left = LEFT + column * cell_w;
                let top = CELL_TOP + row * cell_h;
                let rect = Rect {
                    left: cell_left + 2,
                    top: top + 2,
                    right: cell_left + cell_w - 2,
                    bottom: top + cell_h - 2,
                };
                if day < 1 || day > days {
                    c.round_rect(rect, 6, SURFACE_MUTED, SURFACE_MUTED);
                    day += 1;
                    continue;
                }
                let date = first + chrono::Duration::days((day - 1) as i64);
                let is_today = date == today;
                let is_selected = date == selected;
                let face = if is_selected {
                    ACCENT_SOFT
                } else if date.weekday().num_days_from_monday() >= 5 {
                    SURFACE_MUTED
                } else {
                    SURFACE
                };
                let edge = if is_selected || is_today {
                    ACCENT
                } else if date.weekday().num_days_from_monday() >= 5 {
                    SURFACE_MUTED
                } else {
                    BORDER
                };
                c.round_rect(rect, 6, face, edge);
                c.text(
                    cell_left + 8,
                    top + 6,
                    &day.to_string(),
                    Style::Bold,
                    if is_today { ACCENT_DARK } else { INK },
                );
                if is_today {
                    c.text_right(
                        cell_left + cell_w - 9,
                        top + 7,
                        "oggi",
                        Style::Small,
                        ACCENT_DARK,
                    );
                }
                let daily: Vec<&Item> = items.iter().filter(|item| item.date == date).collect();
                // Con una sola voce si può usare una riga in più nei mesi di
                // cinque settimane; nei mesi da sei la cella resta compatta.
                let max_lines = if cell_h >= 74 { 4 } else { 3 };
                for (position, item) in daily.iter().take(2).enumerate() {
                    let color = if item.amount.0 < 0 { INK_SOFT } else { POSITIVE };
                    if daily.len() == 1 {
                        // Con una sola voce c'è spazio per due righe: il nome
                        // resta leggibile per intero invece di essere troncato
                        // con un'ellissi nella cella del calendario.
                        for (line_index, line) in wrap_lines(
                            hdc,
                            f,
                            &item.payee,
                            cell_w - 26,
                            max_lines,
                        )
                        .iter()
                        .enumerate()
                        {
                            let prefix = if line_index == 0 { "• " } else { "  " };
                            c.text(
                                cell_left + 8,
                                top + 25 + line_index as i32 * 13,
                                &format!("{prefix}{line}"),
                                Style::Small,
                                color,
                            );
                        }
                    } else {
                        let label = ellipsis(&item.payee, hdc, f, Style::Small, cell_w - 22);
                        c.text(
                            cell_left + 8,
                            top + 25 + position as i32 * 14,
                            &format!("• {label}"),
                            Style::Small,
                            color,
                        );
                    }
                }
                if daily.len() > 2 {
                    c.text(
                        cell_left + 8,
                        top + cell_h - 17,
                        &format!("+{} altre", daily.len() - 2),
                        Style::Small,
                        MUTED,
                    );
                }
                self.hits.add_labeled(
                    rect.left,
                    rect.top,
                    rect.right,
                    rect.bottom,
                    Act::CalendarDay(date),
                    "Giorno del calendario",
                );
                day += 1;
            }
        }

        let (summary, hint) = if items.is_empty() {
            (
                "Nessuna scadenza in questo mese".to_string(),
                "Crea una scadenza o scegli un altro mese dal calendario.",
            )
        } else {
            (
                format!("{} scadenze nel mese", items.len()),
                "Seleziona un giorno per vedere e registrare le sue scadenze.",
            )
        };
        c.text(LEFT, summary_top, &summary, Style::Bold, INK);
        c.text(LEFT, summary_top + 18, hint, Style::Body, MUTED);
        if !items.is_empty() {
            c.text_right(
                LEFT_RIGHT,
                summary_top,
                &money(&self.app, total),
                Style::Bold,
                if total.0 < 0 { NEGATIVE } else { POSITIVE },
            );
        }

        // ---------------------------------------------------------- dettaglio
        let detail_right = right;
        self.soft_card(
            hdc,
            Rect {
                left: DETAIL_LEFT,
                top: 170,
                right: detail_right,
                bottom,
            },
        );
        c.text(
            DETAIL_LEFT + 16,
            184,
            "GIORNO SELEZIONATO",
            Style::Label,
            ACCENT_DARK,
        );
        c.text(
            DETAIL_LEFT + 16,
            198,
            &date_it(selected),
            Style::Heading,
            INK,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: detail_right - 176,
                top: 182,
                right: detail_right - 20,
                bottom: 208,
            },
            "Elenco scadenze",
            Act::Go(Page::Scheduled),
        );
        hline(hdc, DETAIL_LEFT + 16, detail_right - 16, 226, GRID);

        let daily: Vec<Item> = items
            .iter()
            .filter(|item| item.date == selected)
            .cloned()
            .collect();
        let daily_total: Money = daily
            .iter()
            .map(|item| item.amount)
            .fold(Money::ZERO, |a, b| a + b);
        let table_top = 240;
        self.table_head(
            hdc,
            DETAIL_LEFT + 12,
            detail_right - 16,
            table_top,
            &[
                ("Descrizione", DETAIL_LEFT + 20, false),
                ("Importo", detail_right - 112, true),
                ("", detail_right - 88, false),
            ],
        );
        let mut y = table_top + 20;
        if daily.is_empty() {
            let empty = Rect {
                left: DETAIL_LEFT + 16,
                top: y + 12,
                right: detail_right - 20,
                bottom: y + 82,
            };
            c.round_rect(empty, 8, ACCENT_SOFT, ACCENT_SOFT);
            c.text(
                DETAIL_LEFT + 30,
                y + 26,
                "Nessuna scadenza in questa data",
                Style::Bold,
                ACCENT_DARK,
            );
            c.text(
                DETAIL_LEFT + 30,
                y + 48,
                "Scegli un altro giorno o crea una nuova scadenza.",
                Style::Small,
                INK_SOFT,
            );
        }
        for (index, item) in daily.iter().take(9).enumerate() {
            let row = Rect {
                left: DETAIL_LEFT + 12,
                top: y,
                right: detail_right - 16,
                bottom: y + 32,
            };
            fill(hdc, row, if index % 2 == 0 { WHITE } else { ROW_BG });
            hline(hdc, row.left, row.right, row.bottom - 1, GRID);
            c.text(
                DETAIL_LEFT + 20,
                y + 4,
                &ellipsis(&item.payee, hdc, f, Style::Body, 250),
                Style::Body,
                INK,
            );
            if !item.account.is_empty() {
                c.text(
                    DETAIL_LEFT + 20,
                    y + 17,
                    &ellipsis(&item.account, hdc, f, Style::Small, 220),
                    Style::Small,
                    MUTED,
                );
            }
            c.text_right(
                detail_right - 112,
                y + 6,
                &money(&self.app, item.amount),
                Style::Body,
                if item.amount.0 < 0 { INK } else { POSITIVE },
            );
            c.text(
                detail_right - 88,
                y + 8,
                "Modifica",
                Style::Small,
                ACCENT_DARK,
            );
            self.hits.add_labeled(
                DETAIL_LEFT + 12,
                y,
                detail_right - 118,
                y + 32,
                Act::CalendarRegister(item.series),
                "Registra scadenza",
            );
            self.hits.add(
                detail_right - 94,
                y + 4,
                detail_right - 20,
                y + 26,
                Act::CalendarEdit(item.series),
            );
            y += 32;
        }
        if !daily.is_empty() {
            c.hline(DETAIL_LEFT + 16, detail_right - 16, y + 6, BORDER);
            c.text(
                DETAIL_LEFT + 20,
                y + 14,
                "Totale del giorno",
                Style::Bold,
                INK,
            );
            c.text_right(
                detail_right - 20,
                y + 14,
                &money(&self.app, daily_total),
                Style::Bold,
                if daily_total.0 < 0 {
                    NEGATIVE
                } else {
                    POSITIVE
                },
            );
        }
        let hint = if self.status.is_empty() {
            "Clic su una riga per registrarla subito.".to_string()
        } else {
            ellipsis(&self.status, hdc, f, Style::Small, 380)
        };
        c.text(
            DETAIL_LEFT + 20,
            bottom - 22,
            &hint,
            Style::Small,
            MUTED,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(id: i64, due: &str, recurrence: &str, amount: i64) -> Scheduled {
        Scheduled {
            id,
            account_id: 1,
            due_date: NaiveDate::parse_from_str(due, "%Y-%m-%d").unwrap(),
            amount: Money(amount),
            payee: format!("Voce {id}"),
            category_id: None,
            recurrence: recurrence.into(),
            every: 1,
            anchor_day: 0,
            remaining: None,
            auto: false,
            notice: 0,
            memo: String::new(),
            splits: Vec::new(),
        }
    }

    #[test]
    fn il_mese_ha_confini_stabili() {
        let first = month_start("2026-02").unwrap();
        assert_eq!(first, NaiveDate::from_ymd_opt(2026, 2, 1).unwrap());
        assert_eq!(
            month_end(first),
            NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
        );
        assert_eq!(month_start("non-un-mese"), None);
    }

    #[test]
    fn le_occorrenze_del_mese_escludono_le_altre_date() {
        let scheduled = vec![
            series(1, "2026-01-31", "monthly", -100),
            series(2, "2026-02-10", "monthly", -200),
        ];
        let first = month_start("2026-02").unwrap();
        let items = occurrences_in_month(&scheduled, first, month_end(first));
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|item| item.date.month() == 2));
        assert_eq!(items[0].date, NaiveDate::from_ymd_opt(2026, 2, 10).unwrap());
        assert_eq!(items[1].date, NaiveDate::from_ymd_opt(2026, 2, 28).unwrap());
    }
}
