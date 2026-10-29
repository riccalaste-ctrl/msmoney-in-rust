# -*- coding: utf-8 -*-
import io

def load(path):
    with io.open(path, encoding='utf-8', newline='') as f:
        return f.read().replace('\r\n', '\n')

def save(path, text):
    with io.open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)

# ------------------------------------------------------------------ app.rs
p = 'src/ui/app.rs'
s = load(p)

if 'pub scheduled_view' not in s:
    s = s.replace('''    pub report_year: i32,
    pub year_initialized: bool,
    pub report_tab: ReportTab,''', '''    pub report_year: i32,
    pub year_initialized: bool,
    pub report_tab: ReportTab,
    pub report_interval: usize,
    pub report_detail: bool,
    pub report_title: String,
    pub report_rename: bool,
    pub scheduled_view: usize,
    pub calendar_month: String,
    pub calendar_day: Option<NaiveDate>,''')

    s = s.replace('''            report_year: today().year(),
            year_initialized: false,
            report_tab: ReportTab::Income,''', '''            report_year: today().year(),
            year_initialized: false,
            report_tab: ReportTab::Income,
            report_interval: 0,
            report_detail: true,
            report_title: "Rendiconto".into(),
            report_rename: false,
            scheduled_view: 0,
            calendar_month: today().format("%Y-%m").to_string(),
            calendar_day: None,''')

s = s.replace('''        let year_start = chrono::NaiveDate::from_ymd_opt(self.report_year, 1, 1).unwrap_or_else(today);
        let year_end = chrono::NaiveDate::from_ymd_opt(self.report_year, 12, 31).unwrap_or_else(today);''', '''        let (year_start, year_end) = if self.report_interval == 2 {
            (
                chrono::NaiveDate::from_ymd_opt(1900, 1, 1).unwrap_or_else(today),
                chrono::NaiveDate::from_ymd_opt(2100, 12, 31).unwrap_or_else(today),
            )
        } else {
            (
                chrono::NaiveDate::from_ymd_opt(self.report_year, 1, 1).unwrap_or_else(today),
                chrono::NaiveDate::from_ymd_opt(self.report_year, 12, 31).unwrap_or_else(today),
            )
        };''')
save(p, s)

# -------------------------------------------------------------- views_more.rs
p = 'src/ui/views_more.rs'
s = load(p)

if 'draw_calendar' not in s:
    s = s.replace('''    let items = app.db.scheduled().unwrap_or_default();
    let today = today();''', '''    let items = app.db.scheduled().unwrap_or_default();
    let today = today();

    ui.horizontal(|ui| {
        ui.label(RichText::new("Vista:").size(11.0).color(MUTED));
        if ui
            .selectable_label(app.scheduled_view == 0, RichText::new("Elenco").size(11.5))
            .clicked()
        {
            app.scheduled_view = 0;
        }
        if ui
            .selectable_label(app.scheduled_view == 1, RichText::new("Calendario").size(11.5))
            .clicked()
        {
            app.scheduled_view = 1;
        }
    });
    ui.add_space(4.0);''')

    marker = '''    egui::Frame::none()
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            if items.is_empty() {'''
    calendar = '''    if app.scheduled_view == 1 {
        draw_calendar(app, ui, &items, today);
    } else {
    egui::Frame::none()
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            if items.is_empty() {'''
    assert marker in s
    s = s.replace(marker, calendar, 1)

    marker_end = '''                });
            }
        });

    action
}

pub fn reports'''
    replacement_end = '''                });
            }
        });
    }

    action
}

pub fn reports'''
    assert marker_end in s
    s = s.replace(marker_end, replacement_end, 1)

    helper = '''/// Calendario mensile delle scadenze, con navigazione e dettaglio del giorno.
fn draw_calendar(app: &mut MoneyApp, ui: &mut Ui, items: &[Scheduled], today: NaiveDate) {
    let month = app.calendar_month.clone();
    let first = NaiveDate::parse_from_str(&format!("{}-01", month), "%Y-%m-%d")
        .unwrap_or_else(|_| today);
    let prev_seed = first - chrono::Duration::days(1);
    let prev_month =
        NaiveDate::from_ymd_opt(prev_seed.year(), prev_seed.month(), 1).unwrap_or(first);
    let next_seed = first + chrono::Duration::days(32);
    let next_month =
        NaiveDate::from_ymd_opt(next_seed.year(), next_seed.month(), 1).unwrap_or(first);
    let days_in_month = {
        let next = if first.month() == 12 {
            NaiveDate::from_ymd_opt(first.year() + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(first.year(), first.month() + 1, 1)
        }
        .unwrap_or(first);
        (next - first).num_days()
    };

    ui.horizontal(|ui| {
        if theme::bevel_button(ui, "◀", 30.0).clicked() {
            app.calendar_month = prev_month.format("%Y-%m").to_string();
        }
        ui.label(
            RichText::new(crate::model::month_name(&month))
                .size(13.0)
                .strong()
                .color(NAVY),
        );
        if theme::bevel_button(ui, "▶", 30.0).clicked() {
            app.calendar_month = next_month.format("%Y-%m").to_string();
        }
        if theme::bevel_button(ui, "Oggi", 52.0).clicked() {
            app.calendar_month = today.format("%Y-%m").to_string();
            app.calendar_day = Some(today);
        }
    });
    ui.add_space(4.0);

    let available = ui.available_width();
    let cell_w = ((available - 18.0) / 7.0).max(60.0);
    egui::Grid::new("scheduled_calendar")
        .num_columns(7)
        .spacing([3.0, 3.0])
        .show(ui, |ui| {
            for label in ["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"] {
                ui.allocate_ui(egui::vec2(cell_w, 16.0), |ui| {
                    ui.label(RichText::new(label).size(10.0).strong().color(MUTED));
                });
            }
            ui.end_row();

            let offset = first.weekday().num_days_from_monday() as i64;
            let mut day = 1 - offset;
            while day <= days_in_month {
                for _ in 0..7 {
                    if day < 1 || day > days_in_month {
                        ui.allocate_ui(egui::vec2(cell_w, 58.0), |_ui| {});
                    } else {
                        let date = first + chrono::Duration::days(day - 1);
                        let daily: Vec<&Scheduled> =
                            items.iter().filter(|s| s.due_date == date).collect();
                        let selected = app.calendar_day == Some(date);
                        let (rect, resp) = ui.allocate_exact_size(
                            egui::vec2(cell_w, 58.0),
                            egui::Sense::click(),
                        );
                        let painter = ui.painter();
                        painter.rect_filled(
                            rect,
                            0,
                            if selected {
                                Color32::from_rgb(0xDC, 0xE6, 0xD2)
                            } else if date == today {
                                Color32::from_rgb(0xEE, 0xF3, 0xFA)
                            } else {
                                Color32::WHITE
                            },
                        );
                        painter.rect_stroke(
                            rect,
                            0,
                            Stroke::new(1.0, Color32::from_rgb(0xB8, 0xB8, 0xB0)),
                            egui::StrokeKind::Inside,
                        );
                        painter.text(
                            egui::pos2(rect.left() + 4.0, rect.top() + 3.0),
                            egui::Align2::LEFT_TOP,
                            day.to_string(),
                            egui::FontId::proportional(10.0),
                            if date == today { NAVY } else { TEXT },
                        );
                        for (index, s) in daily.iter().take(2).enumerate() {
                            painter.text(
                                egui::pos2(
                                    rect.left() + 4.0,
                                    rect.top() + 18.0 + index as f32 * 13.0,
                                ),
                                egui::Align2::LEFT_TOP,
                                format!("• {}", s.payee),
                                egui::FontId::proportional(8.5),
                                if s.due_date < today { RED } else { TEXT },
                            );
                        }
                        if daily.len() > 2 {
                            painter.text(
                                egui::pos2(rect.left() + 4.0, rect.bottom() - 11.0),
                                egui::Align2::LEFT_TOP,
                                format!("+{} altre", daily.len() - 2),
                                egui::FontId::proportional(8.0),
                                MUTED,
                            );
                        }
                        if resp.clicked() {
                            app.calendar_day = Some(date);
                        }
                    }
                    day += 1;
                }
                ui.end_row();
            }
        });

    if let Some(date) = app.calendar_day {
        let daily: Vec<Scheduled> = items
            .iter()
            .filter(|s| s.due_date == date)
            .cloned()
            .collect();
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!("Scadenze del {}", date.format("%d/%m/%Y")))
                .size(11.5)
                .strong()
                .color(NAVY),
        );
        ui.add_space(3.0);
        if daily.is_empty() {
            ui.label(
                RichText::new("Nessuna scadenza in questa data.")
                    .size(10.5)
                    .color(MUTED),
            );
        }
        for s in daily {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&s.payee).size(11.0));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(app.account_name(s.account_id))
                        .size(10.0)
                        .color(MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if theme::bevel_button(ui, "Elimina", 72.0).clicked() {
                        app.dialog = Some(Dialog::Confirm {
                            message: format!("Eliminare la scadenza '{}'?", s.payee),
                            action: super::dialogs::ConfirmAction::DeleteScheduled(s.id),
                        });
                    }
                    if theme::bevel_button(ui, "Registra", 76.0).clicked() {
                        app.dialog = Some(Dialog::Confirm {
                            message: format!(
                                "Registrare la scadenza '{}' di {} nel conto '{}'?",
                                s.payee,
                                app.fmt(s.amount),
                                app.account_name(s.account_id)
                            ),
                            action: super::dialogs::ConfirmAction::RegisterScheduled(s.id),
                        });
                    }
                    right_label(
                        ui,
                        &app.fmt(s.amount),
                        if s.amount.cents() >= 0 { GREEN } else { RED },
                        true,
                    );
                });
            });
            theme::separator(ui);
        }
    }
}

pub fn scheduled'''
    s = s.replace('pub fn scheduled', helper, 1)

    s = s.replace('''        "Rendiconti",
        "Conto economico, patrimonio, flusso di cassa e riepilogo fiscale",''', '''        "Rendiconti",
        &format!(
            "{} · conto economico, patrimonio, flusso di cassa e riepilogo fiscale",
            app.report_title
        ),''')

    s = s.replace('''                                        for r in rows {
                                            ui.label(format!("    {}", r.label));''', '''                                        for r in rows {
                                            if !app.report_detail {
                                                continue;
                                            }
                                            ui.label(format!("    {}", r.label));''')

    marker = '''    action
}

fn export_current_report(app: &mut MoneyApp) {'''
    footer = '''    ui.add_space(10.0);
    theme::separator(ui);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Intervallo:").size(11.0).color(MUTED));
        let intervals = ["Anno selezionato", "Anno corrente", "Tutte le date"];
        let mut interval = app.report_interval.min(2);
        egui::ComboBox::from_id_salt("report_interval")
            .selected_text(intervals[interval])
            .width(160.0)
            .show_ui(ui, |ui| {
                for (i, label) in intervals.iter().enumerate() {
                    ui.selectable_value(&mut interval, i, *label);
                }
            });
        if interval != app.report_interval {
            app.report_interval = interval;
            if interval == 1 {
                app.report_year = today().year();
            }
            app.reload();
        }
        ui.add_space(10.0);
        if theme::bevel_button(ui, "Vai a rendiconto/grafico", 170.0).clicked() {
            app.report_tab = if app.report_tab == ReportTab::Worth {
                ReportTab::Flow
            } else {
                ReportTab::Worth
            };
            app.notify("Grafico del patrimonio e flusso di cassa.");
        }
        if theme::bevel_button(ui, "Rinomina...", 96.0).clicked() {
            app.report_rename = true;
        }
        if theme::bevel_button(ui, "Reimposta", 92.0).clicked() {
            app.report_interval = 0;
            app.report_year = today().year();
            app.report_tab = ReportTab::Income;
            app.report_detail = true;
            app.report_title = "Rendiconto".into();
            app.notify("Rendiconto reimpostato sull'anno corrente.");
            app.reload();
        }
        if theme::bevel_button(ui, "Personalizza...", 112.0).clicked() {
            app.report_detail = !app.report_detail;
            app.notify(if app.report_detail {
                "Dettaglio analitico attivo."
            } else {
                "Dettaglio analitico nascosto: restano i totali."
            });
        }
    });

    if app.report_rename {
        let mut open = true;
        let mut title = app.report_title.clone();
        egui::Window::new("Rinomina rendiconto")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.label(RichText::new("Nome del rendiconto:").size(11.0));
                ui.add(egui::TextEdit::singleline(&mut title).desired_width(260.0));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if theme::bevel_button(ui, "OK", 70.0).clicked() {
                        app.report_title = title.clone();
                        app.report_rename = false;
                    }
                    if theme::bevel_button(ui, "Annulla", 80.0).clicked() {
                        app.report_rename = false;
                    }
                });
            });
        if !open {
            app.report_rename = false;
        }
    }

    action
}

fn export_current_report(app: &mut MoneyApp) {'''
    assert marker in s
    s = s.replace(marker, footer, 1)

save(p, s)
print('scadenze calendario e rendiconti aggiornati')
