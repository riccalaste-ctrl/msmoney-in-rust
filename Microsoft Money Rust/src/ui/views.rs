//! ui/views.rs — Panoramica, registro dei conti, elenco operazioni, categorie.

use eframe::egui::{self, Align, Color32, RichText, Stroke, Ui};
use egui_extras::{Column, TableBuilder};

use crate::model::*;
use crate::money::Money;

use super::app::{Action, MoneyApp, Page, Period};
use super::theme::{self, *};

fn right_label(ui: &mut Ui, text: &str, color: Color32, strong: bool) {
    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
        let mut rich = RichText::new(text).size(11.5).color(color);
        if strong {
            rich = rich.strong();
        }
        ui.label(rich);
    });
}

fn header_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(10.5).strong().color(TEXT));
}

// ------------------------------------------------------------- PANORAMICA

pub fn home(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    let subtitle = match app.selected_account.and_then(|id| {
        app.snapshot.accounts.iter().find(|s| s.account.id == id)
    }) {
        Some(summary) => format!("Conto visualizzato: {}", summary.account.name),
        None => "Si è scelto di non visualizzare alcun conto.".to_string(),
    };
    theme::page_header(
        ui,
        app.page.area(),
        "Selezionare un'attività",
        &subtitle,
        |_ui| {},
    );

    // Cinque colonne di uguale larghezza, come nella cattura dell'originale a
    // 1360 px (circa 236 px ciascuna), separate da un piccolo spazio perché i
    // testi allineati a destra non tocchino la colonna successiva.
    // "Visualizza: Base / Completa / Personalizzata" decide quante colonne
    // mostrare, come il selettore del pannello laterale dell'originale.
    let columns = match app.view_mode {
        0 => 3,
        2 => 4,
        _ => 5,
    };
    let gap = 6.0_f32;
    let total_width = ui.available_width();
    let width = ((total_width - gap * (columns as f32 - 1.0)) / columns as f32).max(120.0);
    let top = ui.cursor().min;
    let mut cols: Vec<Ui> = Vec::with_capacity(columns);
    let mut x = top.x;
    for i in 0..columns {
        let w = if i + 1 == columns {
            (top.x + total_width - x).max(120.0)
        } else {
            width
        };
        let rect = egui::Rect::from_min_size(
            egui::pos2(x, top.y),
            egui::vec2(w, ui.available_height()),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        child.set_width(w);
        child.set_clip_rect(rect);
        cols.push(child);
        x += w + gap;
    }
    {
        section_title(&mut cols[0], "Operazioni frequenti");
        if app.selected_account.is_none() {
            cols[0].add(
                egui::Label::new(
                    RichText::new("Si è scelto di non visualizzare alcun conto collegato su questa pagina.")
                        .size(10.5)
                        .color(TEXT),
                )
                .wrap(),
            );
            cols[0].add_space(6.0);
        }
        if ui_link(&mut cols[0], "Registrare un'operazione") {
            action = Some(Action::NewTransaction);
        }
        if ui_link(&mut cols[0], "Aggiungere un'operazione all'elenco") {
            action = Some(Action::NewScheduled);
        }
        cols[0].add_space(10.0);

        section_title(&mut cols[1], "Vai ai centri finanziari di Money");
        for (label, page) in [
            ("Conti", Page::Accounts),
            ("Pagamenti e depositi", Page::Scheduled),
            ("Investimenti", Page::Investments),
            ("Pianificazione", Page::Budget),
            ("Categorie e beneficiari", Page::Categories),
            ("Rendiconti", Page::Reports),
        ] {
            if ui_link(&mut cols[1], label) {
                action = Some(Action::Goto(page));
            }
        }
        cols[1].add_space(10.0);

        section_title(&mut cols[2], "Conti giornalieri");
        two_col_row(&mut cols[2], "Conto", "Saldo finale", TEXT, false, true);
        for summary in app.snapshot.accounts.iter().take(8) {
            let balance = app.db.balance(summary.account.id).unwrap_or_default();
            let color = if balance.cents() >= 0 { TEXT } else { RED };
            let resp = two_col_row(
                &mut cols[2],
                &summary.account.name,
                &app.fmt(balance),
                color,
                true,
                false,
            );
            if resp.clicked() {
                action = Some(Action::SelectAccount(summary.account.id));
            }
        }
        cols[2].add_space(10.0);

        if cols.len() > 3 {
        section_title_with_icon(&mut cols[3], "Promemoria", true);
        if ui_link_blue(&mut cols[3], "Analizza gli interessi economici") {
            action = Some(Action::Goto(Page::Reports));
        }
        let today_date = today();
        let due = app
            .db
            .scheduled()
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.due_date <= today_date)
            .count();
        let due_resp = cols[3].add(
            egui::Label::new(
                RichText::new("Pagamenti scaduti")
                    .size(11.0)
                    .color(TEXT),
            )
            .sense(egui::Sense::click()),
        );
        if due_resp.clicked() {
            action = Some(Action::Goto(Page::Scheduled));
        }
        if due > 0 {
            cols[3].label(
                RichText::new(format!("{due} da registrare"))
                    .size(10.0)
                    .color(RED),
            );
        }
        cols[3].add_space(8.0);
        }

        if cols.len() > 4 {
        section_title_with_icon(&mut cols[4], "Annunci", false);
        cols[4].horizontal(|ui| {
            note_icon(ui, false);
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    RichText::new("Clicca qui sotto per le ultime novità di finanza personale.")
                        .size(10.0)
                        .color(TEXT),
                )
                .wrap(),
            );
        });
        cols[4].add_space(3.0);
        let clicked = cols[4]
            .horizontal(|ui| {
                note_icon(ui, false);
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    let a = ui.add(
                        egui::Label::new(
                            RichText::new("Aggiorna informazioni")
                                .size(10.0)
                                .color(TEXT),
                        )
                        .sense(egui::Sense::click()),
                    );
                    let b = ui.add(
                        egui::Label::new(
                            RichText::new(
                                "L'applicazione è offline: nessun aggiornamento scaricato.",
                            )
                            .size(10.0)
                            .color(TEXT),
                        )
                        .sense(egui::Sense::click()),
                    );
                    a.clicked() || b.clicked()
                })
                .inner
            })
            .inner;
        if clicked {
            action = Some(Action::OnlineServices);
        }
        }
    }

    let used_height = cols
        .iter()
        .map(|c| c.min_rect().height())
        .fold(0.0_f32, f32::max);
    ui.advance_cursor_after_rect(egui::Rect::from_min_size(
        top,
        egui::vec2(total_width, used_height),
    ));

    // Grafici predefiniti della schermata principale: andamento del patrimonio
    // degli ultimi dodici mesi e ripartizione delle spese dell'anno scelto.
    ui.add_space(10.0);
    ui.label(RichText::new("Grafici").size(13.0).strong().color(NAVY));
    ui.add_space(3.0);
    let today_date = today();
    let trend = crate::engine::reports::net_worth_trend(&app.db, today_date, 12).unwrap_or_default();
    let values: Vec<f64> = trend.iter().map(|p| p.net.units()).collect();
    let year = app.report_year;
    let from = chrono::NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(today_date);
    let to = chrono::NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(today_date);
    let mut expenses: Vec<_> = app
        .db
        .category_totals(from, to)
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.kind != CategoryKind::Income && t.actual.cents() != 0)
        .collect();
    expenses.sort_by_key(|t| -t.actual.abs().cents());
    expenses.truncate(6);
    let palette = [RED, NAVY, GREEN, Color32::from_rgb(0x80, 0x60, 0x00), MUTED, NAVY_LIGHT];
    let slices: Vec<(String, f64, Color32)> = expenses
        .iter()
        .enumerate()
        .map(|(i, t)| {
            (
                t.name.clone(),
                t.actual.abs().units(),
                palette[i % palette.len()],
            )
        })
        .collect();

    ui.columns(2, |cols| {
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(&mut cols[0], |ui| {
                ui.label(
                    RichText::new("Andamento del patrimonio (12 mesi)")
                        .size(11.5)
                        .strong()
                        .color(TEXT),
                );
                ui.add_space(4.0);
                if values.len() < 2 {
                    ui.label(
                        RichText::new("Dati insufficienti per il grafico.")
                            .size(10.5)
                            .color(MUTED),
                    );
                } else {
                    theme::line_chart(ui, &values, 96.0, NAVY);
                    ui.horizontal(|ui| {
                        let first = trend.first().map(|p| p.net).unwrap_or_default();
                        let last = trend.last().map(|p| p.net).unwrap_or_default();
                        let delta = last - first;
                        ui.label(
                            RichText::new(format!("{} → {}", app.fmt(first), app.fmt(last)))
                                .size(10.0)
                                .color(MUTED),
                        );
                        right_label(
                            ui,
                            &format!(
                                "{}{}",
                                if delta.cents() >= 0 { "+" } else { "" },
                                app.fmt(delta)
                            ),
                            if delta.cents() >= 0 { GREEN } else { RED },
                            true,
                        );
                    });
                }
            });
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(&mut cols[1], |ui| {
                ui.label(
                    RichText::new(format!("Spese per categoria · {year}"))
                        .size(11.5)
                        .strong()
                        .color(TEXT),
                );
                ui.add_space(4.0);
                if slices.is_empty() {
                    ui.label(
                        RichText::new("Nessuna spesa registrata nell'anno.")
                            .size(10.5)
                            .color(MUTED),
                    );
                } else {
                    theme::pie_chart(ui, &slices, 96.0);
                }
            });
    });

    action
}

/// Riga a due colonne con nome a sinistra troncato e importo a destra.
fn two_col_row(
    ui: &mut Ui,
    left: &str,
    right: &str,
    color: Color32,
    clickable: bool,
    header: bool,
) -> egui::Response {
    let width = ui.available_width();
    let sense = if clickable { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 15.0), sense);
    let painter = ui.painter();
    let font = if header {
        egui::FontId::new(10.5, egui::FontFamily::Name("bold".into()))
    } else {
        egui::FontId::proportional(11.0)
    };
    let max_width = (width - 104.0).max(20.0);
    let mut text_color = color;
    if header {
        text_color = TEXT;
    }
    let mut text = left.to_owned();
    let mut galley = painter.layout_no_wrap(text.clone(), font.clone(), text_color);
    if galley.size().x > max_width {
        while !text.is_empty() {
            text.pop();
            let candidate = format!("{}…", text.trim_end());
            let candidate_galley =
                painter.layout_no_wrap(candidate.clone(), font.clone(), text_color);
            if candidate_galley.size().x <= max_width {
                galley = candidate_galley;
                break;
            }
        }
    }
    painter.galley(
        egui::pos2(rect.left(), rect.center().y - galley.size().y * 0.5),
        galley.clone(),
        text_color,
    );
    let right_font = if header {
        egui::FontId::new(10.5, egui::FontFamily::Name("bold".into()))
    } else {
        egui::FontId::proportional(10.0)
    };
    painter.text(
        egui::pos2(rect.right(), rect.center().y),
        egui::Align2::RIGHT_CENTER,
        right,
        right_font,
        color,
    );
    if resp.hovered() && clickable {
        painter.line_segment(
            [
                egui::pos2(rect.left(), rect.center().y + 7.0),
                egui::pos2(rect.left() + galley.size().x, rect.center().y + 7.0),
            ],
            Stroke::new(1.0_f32, color),
        );
    }
    resp
}

fn section_title_with_icon(ui: &mut Ui, text: &str, warning: bool) {
    ui.horizontal(|ui| {
        note_icon(ui, warning);
        ui.label(RichText::new(text).size(11.5).strong().color(TEXT));
    });
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 3.0), egui::Sense::hover());
    ui.painter().line_segment(
        [egui::pos2(rect.left(), rect.top()), egui::pos2(rect.right(), rect.top())],
        Stroke::new(1.0_f32, Color32::from_rgb(0xC8, 0xC8, 0xC8)),
    );
    ui.add_space(3.0);
}

/// Icona "nota" in stile Money: triangolo di avviso o foglio colorato.
fn note_icon(ui: &mut Ui, warning: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 13.0), egui::Sense::hover());
    let painter = ui.painter();
    if warning {
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(rect.center().x, rect.top()),
                egui::pos2(rect.right() - 1.0, rect.bottom()),
                egui::pos2(rect.left() + 1.0, rect.bottom()),
            ],
            Color32::from_rgb(0xF0, 0xC0, 0x30),
            Stroke::new(1.0_f32, Color32::from_rgb(0x80, 0x60, 0x00)),
        ));
        painter.text(
            rect.center() + egui::vec2(0.0, 1.0),
            egui::Align2::CENTER_CENTER,
            "!",
            egui::FontId::proportional(9.0),
            Color32::BLACK,
        );
    } else {
        let page = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 2.0, rect.top()),
            egui::pos2(rect.right() - 2.0, rect.bottom()),
        );
        painter.rect_filled(page, 0, Color32::WHITE);
        painter.rect_stroke(
            page,
            0,
            Stroke::new(1.0_f32, Color32::from_rgb(0x60, 0x80, 0xA0)),
            egui::StrokeKind::Inside,
        );
        painter.circle_filled(
            egui::pos2(page.left() + 3.0, page.top() + 4.0),
            2.0,
            Color32::from_rgb(0xC8, 0x30, 0x30),
        );
        painter.line_segment(
            [
                egui::pos2(page.left() + 2.0, page.top() + 8.0),
                egui::pos2(page.right() - 2.0, page.top() + 8.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(0x60, 0x80, 0xA0)),
        );
    }
}

fn ui_link_blue(ui: &mut Ui, text: &str) -> bool {
    ui.link(RichText::new(text).size(11.0).color(Color32::from_rgb(0x1F, 0x3D, 0x7A))).clicked()
}

fn section_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).strong().color(TEXT));
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 3.0), egui::Sense::hover());
    ui.painter().line_segment(
        [egui::pos2(rect.left(), rect.top()), egui::pos2(rect.right(), rect.top())],
        Stroke::new(1.0_f32, Color32::from_rgb(0xC8, 0xC8, 0xC8)),
    );
    ui.add_space(3.0);
}

fn ui_link(ui: &mut Ui, text: &str) -> bool {
    ui.link(RichText::new(text).size(11.0).color(TEXT)).clicked()
}

// ------------------------------------------------------- ELENCO DEI CONTI

fn group_of(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Bank | AccountKind::Cash => "Conti bancari",
        AccountKind::Investment => "Conti investimenti",
        AccountKind::Invoice | AccountKind::Asset => "Conti attività",
        AccountKind::CreditCard | AccountKind::Loan => "Conti passività",
    }
}

/// Elenco dei conti raggruppati per tipo, con subtotali e istituti
/// finanziari, come la pagina "Selezionare un conto da utilizzare".
pub fn accounts(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Selezionare un conto da utilizzare",
        "Scegliere un conto per aprire il registro delle operazioni.",
        |ui| {
            if theme::bevel_button(ui, "Nuovo conto", 104.0).clicked() {
                action = Some(Action::NewAccount);
            }
        },
    );

    if app.snapshot.accounts.is_empty() {
        ui.label(
            RichText::new("Nessun conto registrato. Creare il primo conto per iniziare.")
                .size(11.0)
                .color(MUTED),
        );
        return Some(Action::NewAccount);
    }

    let mut groups: Vec<(&'static str, Vec<&AccountSummary>)> = Vec::new();
    for label in [
        "Conti bancari",
        "Conti investimenti",
        "Conti attività",
        "Conti passività",
    ] {
        let mut members: Vec<&AccountSummary> = app
            .snapshot
            .accounts
            .iter()
            .filter(|summary| group_of(summary.account.kind) == label)
            .collect();
        members.sort_by_key(|summary| summary.account.name.to_lowercase());
        if !members.is_empty() {
            groups.push((label, members));
        }
    }

    let mut total = Money::ZERO;
    for (label, members) in groups {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, 0, Color32::WHITE);
            p.rect_stroke(
                rect,
                0,
                Stroke::new(1.0_f32, Color32::from_rgb(0x60, 0x60, 0x60)),
                egui::StrokeKind::Inside,
            );
            p.line_segment(
                [
                    egui::pos2(rect.left() + 2.5, rect.center().y),
                    egui::pos2(rect.right() - 2.5, rect.center().y),
                ],
                Stroke::new(1.0_f32, Color32::from_rgb(0x20, 0x20, 0x20)),
            );
            ui.add_space(4.0);
            let icon = match label {
                "Conti bancari" => "money",
                "Conti investimenti" => "invest",
                "Conti attività" => "register",
                _ => "overdue",
            };
            super::icons::image(ui, icon, 16.0);
            ui.label(RichText::new(label).size(11.5).strong().color(TEXT));
        });
        ui.add_space(2.0);

        let mut subtotal = Money::ZERO;
        for summary in members {
            let balance = summary.balance;
            subtotal += balance;
            total += balance;
            let color = if balance.cents() >= 0 { TEXT } else { RED };
            let resp = two_col_row(ui, &summary.account.name, &app.fmt(balance), color, true, false);
            if resp.clicked() {
                action = Some(Action::SelectAccount(summary.account.id));
            }
        }
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Subtotale: {}", app.fmt(subtotal)))
                        .size(10.5)
                        .strong()
                        .color(TEXT),
                );
            });
        });
        theme::separator(ui);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Saldo conti totale: {}", app.fmt(total)))
                    .size(12.0)
                    .strong()
                    .color(TEXT),
            );
        });
    });

    let mut institutions: Vec<String> = app
        .snapshot
        .accounts
        .iter()
        .map(|s| s.account.institution.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    institutions.sort_by_key(|s| s.to_lowercase());
    institutions.dedup_by_key(|s| s.to_lowercase());
    ui.add_space(12.0);
    theme::separator(ui);
    ui.add_space(6.0);
    ui.label(RichText::new("Istituti finanziari").size(11.5).strong().color(TEXT));
    ui.add_space(2.0);
    ui.label(
        RichText::new(
            "Selezionare una banca o una società di intermediazione per visualizzarne i conti.",
        )
        .size(10.0)
        .color(TEXT),
    );
    ui.add_space(3.0);
    if institutions.is_empty() {
        ui.label(
            RichText::new("Nessun istituto finanziario registrato nei conti.")
                .size(10.5)
                .color(MUTED),
        );
    }
    for name in institutions {
        if ui_link(ui, &name) {
            if let Some(summary) = app
                .snapshot
                .accounts
                .iter()
                .find(|s| s.account.institution.eq_ignore_ascii_case(&name))
            {
                action = Some(Action::SelectAccount(summary.account.id));
            }
        }
    }

    action
}

// --------------------------------------------------------------- REGISTRO

pub fn register(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    let Some(account_id) = app.selected_account else {
        ui.label("Nessun conto disponibile. Creare un conto dal menu File.");
        return Some(Action::NewAccount);
    };
    let account = match app.accounts.iter().find(|a| a.id == account_id) {
        Some(a) => a.clone(),
        None => return None,
    };
    let balance = app.db.balance(account_id).unwrap_or_default();

    theme::page_header(
        ui,
        app.page.area(),
        &account.name,
        &format!(
            "{}  ·  {}  ·  saldo {}",
            account.kind.label(),
            account.currency,
            app.fmt(balance)
        ),
        |ui| {
            if theme::bevel_button(ui, "Riconcilia", 92.0).clicked() {
                action = Some(Action::Reconcile);
            }
            if theme::bevel_button(ui, "Stampa", 82.0).clicked() {
                action = Some(Action::PrintRegister);
            }
            if theme::bevel_button(ui, "Nuova operazione", 128.0).clicked() {
                action = Some(Action::NewTransaction);
            }
        },
    );

    ui.horizontal(|ui| {
        ui.label(RichText::new("Conto:").size(11.5).color(MUTED));
        egui::ComboBox::from_id_salt("reg_account")
            .selected_text(account.name.clone())
            .width(210.0)
            .show_ui(ui, |ui| {
                for a in app.accounts.clone() {
                    if ui.selectable_label(a.id == account_id, a.name.clone()).clicked() {
                        action = Some(Action::SelectAccount(a.id));
                    }
                }
            });
        ui.add_space(8.0);
        let mut search = app.search.clone();
        ui.label(RichText::new("Cerca:").size(11.5).color(MUTED));
        if ui
            .add(
                egui::TextEdit::singleline(&mut search)
                    .desired_width(200.0)
                    .hint_text("descrizione, categoria..."),
            )
            .changed()
        {
            app.search = search;
            app.reload();
        }
        ui.add_space(6.0);
        if theme::bevel_button(ui, "Modifica", 82.0).clicked() {
            if let Some(id) = app.selected_tx {
                action = Some(Action::Goto(Page::Register));
                app.edit_transaction(id);
            }
        }
        if theme::bevel_button(ui, "Fraziona...", 100.0).clicked() {
            if let Some(id) = app.selected_tx {
                if let Ok(Some(tx)) = app.db.transaction(id) {
                    let splits = app.db.splits_for(id).unwrap_or_default();
                    app.dialog = Some(super::dialogs::Dialog::Split(
                        super::dialogs::SplitForm::from_tx(&tx, splits),
                    ));
                }
            }
        }
        if theme::bevel_button(ui, "Elimina", 82.0).clicked() {
            if let Some(id) = app.selected_tx {
                app.dialog = Some(super::dialogs::Dialog::Confirm {
                    message: "Eliminare l'operazione selezionata?".into(),
                    action: super::dialogs::ConfirmAction::DeleteTransaction(id),
                });
            }
        }
    });
    ui.add_space(4.0);

    let selected = app.selected_tx;
    let views = &app.views;
    let mut clicked: Option<i64> = None;
    let mut double: Option<i64> = None;
    let fmt = |m: Money| app.fmt(m);

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(1))
        .show(ui, |ui| {
            let gap = ui.spacing().item_spacing.x;
            let desc_w = (ui.available_width() - 492.0 - gap * 5.0).max(150.0);
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(false)
                .sense(egui::Sense::click())
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(76.0))
                .column(Column::exact(desc_w))
                .column(Column::exact(150.0))
                .column(Column::exact(112.0))
                .column(Column::exact(112.0))
                .column(Column::exact(26.0))
                .header(22.0, |mut header| {
                    header.col(|ui| header_label(ui, "Data"));
                    header.col(|ui| header_label(ui, "Descrizione"));
                    header.col(|ui| header_label(ui, "Categoria"));
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Importo");
                        });
                    });
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Saldo");
                        });
                    });
                    header.col(|ui| header_label(ui, "R"));
                })
                .body(|body| {
                    body.rows(21.0, views.len(), |mut row| {
                        let idx = row.index();
                        let v = &views[idx];
                        row.set_selected(selected == Some(v.tx.id));
                        row.col(|ui| {
                            ui.label(RichText::new(v.tx.date.format("%d/%m/%Y").to_string()).size(11.0));
                        });
                        row.col(|ui| {
                            let text = if v.tx.payee.is_empty() {
                                if v.tx.memo.is_empty() { "—".to_string() } else { v.tx.memo.clone() }
                            } else if v.tx.memo.is_empty() {
                                v.tx.payee.clone()
                            } else {
                                format!("{}  ·  {}", v.tx.payee, v.tx.memo)
                            };
                            ui.add(egui::Label::new(RichText::new(text).size(11.0)).truncate());
                        });
                        row.col(|ui| {
                            let text = if v.tx.transfer_account_id.is_some() {
                                format!("Trasf. → {}", v.transfer_name)
                            } else {
                                v.category_name.clone()
                            };
                            ui.add(egui::Label::new(RichText::new(text).size(11.0).color(MUTED)).truncate());
                        });
                        row.col(|ui| {
                            right_label(
                                ui,
                                &fmt(v.tx.amount),
                                if v.tx.amount.cents() >= 0 { TEXT } else { RED },
                                false,
                            );
                        });
                        row.col(|ui| {
                            right_label(ui, &fmt(v.running_balance), TEXT, false);
                        });
                        row.col(|ui| {
                            if v.tx.cleared {
                                ui.label(RichText::new("✓").size(12.0).color(GREEN));
                            }
                        });
                        let resp = row.response();
                        if resp.clicked() {
                            clicked = Some(v.tx.id);
                        }
                        if resp.double_clicked() {
                            double = Some(v.tx.id);
                        }
                    });
                });
        });

    if let Some(id) = clicked {
        app.selected_tx = Some(id);
    }
    if let Some(id) = double {
        app.edit_transaction(id);
    }

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let income: Money = app.views.iter().filter(|v| v.tx.amount.cents() > 0).map(|v| v.tx.amount).sum();
        let expense: Money = app.views.iter().filter(|v| v.tx.amount.cents() < 0).map(|v| v.tx.amount).sum();
        ui.label(RichText::new(format!("Entrate: {}", app.fmt(income))).size(11.0).color(GREEN));
        ui.add_space(12.0);
        ui.label(RichText::new(format!("Uscite: {}", app.fmt(expense.abs()))).size(11.0).color(RED));
        ui.add_space(12.0);
        ui.label(RichText::new(format!("Saldo conto: {}", app.fmt(balance))).size(11.5).strong());
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new("Doppio clic su una riga per modificarla")
                    .size(10.5)
                    .color(MUTED),
            );
        });
    });

    action
}

// ------------------------------------------------------------- OPERAZIONI

pub fn transactions(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Tutte le operazioni",
        "Elenco completo dei movimenti di tutti i conti, con filtri e ricerca",
        |ui| {
            if theme::bevel_button(ui, "Esporta CSV", 100.0).clicked() {
                action = Some(Action::ExportCsv);
            }
            if theme::bevel_button(ui, "Nuova operazione", 128.0).clicked() {
                action = Some(Action::NewTransaction);
            }
        },
    );

    ui.horizontal(|ui| {
        let mut period = app.period;
        egui::ComboBox::from_id_salt("tx_period")
            .selected_text(period.label())
            .width(130.0)
            .show_ui(ui, |ui| {
                for p in [Period::All, Period::Year, Period::Month] {
                    ui.selectable_value(&mut period, p, p.label());
                }
            });
        if period != app.period {
            app.period = period;
            app.reload();
        }
        ui.add_space(6.0);
        let mut search = app.search.clone();
        if ui
            .add(
                egui::TextEdit::singleline(&mut search)
                    .desired_width(240.0)
                    .hint_text("Cerca in descrizione, categoria, memo..."),
            )
            .changed()
        {
            app.search = search;
            app.reload();
        }
        ui.add_space(6.0);
        if theme::bevel_button(ui, "Azzera filtri", 96.0).clicked() {
            app.search.clear();
            app.period = Period::All;
            app.reload();
        }
    });
    ui.add_space(4.0);

    let selected = app.selected_tx;
    let mut clicked = None;
    let mut double = None;
    let views = &app.views;
    let fmt = |m: Money| app.fmt(m);

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(1))
        .show(ui, |ui| {
            let gap = ui.spacing().item_spacing.x;
            let tx_desc_w = (ui.available_width() - 494.0 - gap * 4.0).max(140.0);
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .sense(egui::Sense::click())
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(76.0))
                .column(Column::exact(150.0))
                .column(Column::exact(tx_desc_w))
                .column(Column::exact(140.0))
                .column(Column::exact(112.0))
                .header(22.0, |mut header| {
                    header.col(|ui| header_label(ui, "Data"));
                    header.col(|ui| header_label(ui, "Conto"));
                    header.col(|ui| header_label(ui, "Descrizione"));
                    header.col(|ui| header_label(ui, "Categoria"));
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Importo");
                        });
                    });
                })
                .body(|body| {
                    body.rows(21.0, views.len(), |mut row| {
                        let idx = row.index();
                        let v = &views[idx];
                        row.set_selected(selected == Some(v.tx.id));
                        row.col(|ui| {
                            ui.label(RichText::new(v.tx.date.format("%d/%m/%Y").to_string()).size(11.0));
                        });
                        row.col(|ui| {
                            ui.add(egui::Label::new(RichText::new(&v.account_name).size(11.0).color(MUTED)).truncate());
                        });
                        row.col(|ui| {
                            let text = if v.tx.payee.is_empty() { "—" } else { &v.tx.payee };
                            ui.add(egui::Label::new(RichText::new(text).size(11.0)).truncate());
                        });
                        row.col(|ui| {
                            let text = if v.tx.transfer_account_id.is_some() {
                                format!("Trasf. → {}", v.transfer_name)
                            } else {
                                v.category_name.clone()
                            };
                            ui.add(egui::Label::new(RichText::new(text).size(11.0).color(MUTED)).truncate());
                        });
                        row.col(|ui| {
                            right_label(
                                ui,
                                &fmt(v.tx.amount),
                                if v.tx.amount.cents() >= 0 { TEXT } else { RED },
                                false,
                            );
                        });
                        let resp = row.response();
                        if resp.clicked() {
                            clicked = Some(v.tx.id);
                        }
                        if resp.double_clicked() {
                            double = Some(v.tx.id);
                        }
                    });
                });
        });

    if let Some(id) = clicked {
        app.selected_tx = Some(id);
    }
    if let Some(id) = double {
        app.edit_transaction(id);
    }

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let income: Money = app.views.iter().filter(|v| v.tx.amount.cents() > 0).map(|v| v.tx.amount).sum();
        let expense: Money = app.views.iter().filter(|v| v.tx.amount.cents() < 0).map(|v| v.tx.amount).sum();
        ui.label(RichText::new(format!("{} operazioni", app.views.len())).size(11.0).color(MUTED));
        ui.add_space(10.0);
        ui.label(RichText::new(format!("Entrate {}", app.fmt(income))).size(11.0).color(GREEN));
        ui.add_space(10.0);
        ui.label(RichText::new(format!("Uscite {}", app.fmt(expense.abs()))).size(11.0).color(RED));
        ui.add_space(10.0);
        ui.label(RichText::new(format!("Differenza {}", app.fmt(income + expense))).size(11.0).strong());
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            if let Some(id) = app.selected_tx {
                if theme::bevel_button(ui, "Modifica", 82.0).clicked() {
                    app.edit_transaction(id);
                }
            }
        });
    });

    action
}

// -------------------------------------------------------------- CATEGORIE

pub fn categories(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Categorie",
        "Struttura delle categorie di spesa e di reddito con i totali dell'anno",
        |ui| {
            if theme::bevel_button(ui, "Nuova categoria", 120.0).clicked() {
                action = Some(Action::NewCategory);
            }
        },
    );

    let totals: std::collections::HashMap<i64, &CategoryTotal> =
        app.cat_totals.iter().map(|t| (t.category_id, t)).collect();
    let mut edit: Option<Category> = None;
    let mut delete: Option<i64> = None;

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("cat_grid")
                    .num_columns(5)
                    .spacing([14.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        header_label(ui, "Categoria");
                        header_label(ui, "Tipo");
                        header_label(ui, "Operazioni");
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Totale anno");
                        });
                        ui.label("");
                        ui.end_row();
                        for c in &app.categories {
                            let is_child = c.parent_id.is_some();
                            let label = if is_child {
                                format!("      {}", c.name)
                            } else {
                                c.name.clone()
                            };
                            ui.horizontal(|ui| {
                                let mut rich = RichText::new(label)
                                    .size(if is_child { 11.0 } else { 11.5 });
                                if !is_child {
                                    rich = rich.strong();
                                }
                                ui.label(rich);
                            });
                            let kind_color = match c.kind {
                                CategoryKind::Income => GREEN,
                                CategoryKind::Expense => RED,
                                CategoryKind::Transfer => NAVY_LIGHT,
                            };
                            theme::badge(ui, c.kind.label(), kind_color);
                            let t = totals.get(&c.id);
                            ui.label(
                                RichText::new(
                                    t.map(|t| t.count.to_string()).unwrap_or_else(|| "0".into()),
                                )
                                .size(11.0)
                                .color(MUTED),
                            );
                            let amount = t.map(|t| t.actual.abs()).unwrap_or_default();
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(app.fmt(amount))
                                        .size(11.0)
                                        .color(if amount.is_zero() { MUTED } else { TEXT }),
                                );
                            });
                            ui.horizontal(|ui| {
                                if ui.small_button("✎").on_hover_text("Modifica").clicked() {
                                    edit = Some(c.clone());
                                }
                                if ui.small_button("✕").on_hover_text("Elimina").clicked() {
                                    delete = Some(c.id);
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
        });

    if let Some(c) = edit {
        app.dialog = Some(super::dialogs::Dialog::Category(super::dialogs::CategoryForm {
            id: c.id,
            name: c.name,
            kind: CategoryKind::ALL.iter().position(|k| *k == c.kind).unwrap_or(0),
            parent_id: c.parent_id,
        }));
    }
    if let Some(id) = delete {
        app.dialog = Some(super::dialogs::Dialog::Confirm {
            message: "Eliminare la categoria? Le operazioni resteranno senza categoria.".into(),
            action: super::dialogs::ConfirmAction::DeleteCategory(id),
        });
    }

    action
}
