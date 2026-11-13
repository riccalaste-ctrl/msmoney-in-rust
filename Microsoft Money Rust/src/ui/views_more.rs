//! ui/views_more.rs — Budget, Portafoglio, Prestiti, Rendiconti, Strumenti, Guida.

use chrono::{Datelike, NaiveDate};

use eframe::egui::{self, Align, Color32, RichText, Stroke, Ui};
use egui_extras::{Column, TableBuilder};

use crate::engine::currency;
use crate::engine::loans::{self, LoanMethod};
use crate::engine::portfolio_view::{self, Alignment, Cell};

use crate::model::*;
use crate::money::{parse_amount, parse_decimal, Money, Price};

use super::app::{Action, MoneyApp, ReportTab};
use super::dialogs::Dialog;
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
    ui.label(RichText::new(text).size(11.0).strong().color(MUTED));
}

/// Cella numerica allineata come scelto in «Colonne portafoglio».
fn aligned(ui: &mut Ui, text: &str, alignment: Alignment, color: Color32, strong: bool) {
    match alignment {
        Alignment::Right => right_label(ui, text, color, strong),
        Alignment::Left => {
            let mut rich = RichText::new(text).size(11.5).color(color);
            if strong {
                rich = rich.strong();
            }
            ui.label(rich);
        }
        Alignment::Center => {
            ui.with_layout(egui::Layout::top_down(Align::Center), |ui| {
                let mut rich = RichText::new(text).size(11.5).color(color);
                if strong {
                    rich = rich.strong();
                }
                ui.label(rich);
            });
        }
    }
}

// ----------------------------------------------------------------- BUDGET

pub fn budget(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Budget",
        "Confronto tra importi pianificati e spese effettive del mese",
        |ui| {
            if theme::bevel_button(ui, "Imposta budget", 110.0).clicked() {
                action = Some(Action::NewBudget);
            }
            if theme::bevel_button(ui, "Automatico...", 104.0)
                .on_hover_text("Ricava i budget dalle spese degli ultimi mesi")
                .clicked()
            {
                action = Some(Action::AutoBudget);
            }
        },
    );

    ui.horizontal(|ui| {
        if theme::bevel_button(ui, "◀", 30.0).clicked() {
            app.month = crate::model::shift_month(&app.month, -1);
            app.reload();
        }
        ui.label(
            RichText::new(crate::model::month_name(&app.month))
                .size(14.0)
                .strong()
                .color(NAVY),
        );
        if theme::bevel_button(ui, "▶", 30.0).clicked() {
            app.month = crate::model::shift_month(&app.month, 1);
            app.reload();
        }
        if theme::bevel_button(ui, "Mese corrente", 104.0).clicked() {
            app.month = crate::model::current_month();
            app.reload();
        }
        ui.add_space(8.0);
        if theme::bevel_button(ui, "← Anno precedente", 126.0).clicked() {
            app.month = crate::model::shift_month(&app.month, -12);
            app.reload();
        }
        if theme::bevel_button(ui, "Anno successivo →", 126.0).clicked() {
            app.month = crate::model::shift_month(&app.month, 12);
            app.reload();
        }
    });
    ui.add_space(8.0);

    let total_budget: Money = app.budget_rows.iter().map(|r| r.budget).sum();
    let total_spent: Money = app
        .budget_rows
        .iter()
        .filter(|r| r.actual.cents() < 0)
        .map(|r| r.actual.abs())
        .sum();
    let remaining = total_budget - total_spent;
    let today_date = today();
    let day = if app.month == current_month() {
        today_date.day()
    } else {
        1
    };
    let dim = 30;
    let projection = crate::engine::budget_projection(total_budget, total_spent, day, dim);

    ui.horizontal(|ui| {
        let w = (ui.available_width() - 24.0) / 3.0;
        ui.allocate_ui(egui::vec2(w, 68.0), |ui| {
            theme::stat_card(ui, "Budget del mese", &app.fmt(total_budget), "totale pianificato", NAVY);
        });
        ui.allocate_ui(egui::vec2(w, 68.0), |ui| {
            theme::stat_card(ui, "Speso", &app.fmt(total_spent), "uscite registrate", RED);
        });
        ui.allocate_ui(egui::vec2(w, 68.0), |ui| {
            theme::stat_card(
                ui,
                "Disponibile",
                &app.fmt(remaining),
                if remaining.cents() >= 0 { "ancora spendibile" } else { "budget superato" },
                if remaining.cents() >= 0 { GREEN } else { RED },
            );
        });
    });
    ui.label(
        RichText::new(format!(
            "Proiezione a fine mese: {}",
            app.fmt(projection)
        ))
        .size(10.5)
        .color(MUTED),
    );
    ui.add_space(6.0);

    let rows = app.budget_rows.clone();
    let mut edits = app.budget_edits.clone();
    let mut commit: Vec<(i64, String)> = Vec::new();
    let mut delete: Option<i64> = None;

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("budget_grid")
                    .num_columns(5)
                    .spacing([12.0, 5.0])
                    .striped(true)
                    .show(ui, |ui| {
                        header_label(ui, "Categoria");
                        header_label(ui, "Budget");
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Speso");
                        });
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Differenza");
                        });
                        header_label(ui, "Avanzamento");
                        ui.end_row();

                        for r in &rows {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&r.name).size(11.5));
                                if r.kind == CategoryKind::Income {
                                    theme::badge(ui, "Entrata", GREEN);
                                }
                            });
                            let buf = edits.entry(r.category_id).or_default();
                            let resp = ui.add(
                                egui::TextEdit::singleline(buf)
                                    // Larghezza pensata per «1667000,00»: con 100
                                    // px il budget importato si leggeva mutilato.
                                    .desired_width(148.0)
                                    .font(egui::FontId::proportional(11.0)),
                            );
                            if resp.lost_focus() || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                                commit.push((r.category_id, buf.clone()));
                            }
                            let spent = r.actual.abs();
                            right_label(ui, &app.fmt(spent), if r.actual.cents() < 0 { RED } else { GREEN }, false);
                            let diff = r.budget - spent;
                            right_label(
                                ui,
                                &app.fmt(diff),
                                if diff.cents() >= 0 { GREEN } else { RED },
                                false,
                            );
                            ui.horizontal(|ui| {
                                let pct = r.used_pct();
                                let color = if pct > 100.0 {
                                    RED
                                } else if pct > 80.0 {
                                    Color32::from_rgb(0xC9, 0x7A, 0x00)
                                } else {
                                    GREEN
                                };
                                theme::progress_bar(ui, pct, color, 150.0);
                                ui.label(RichText::new(format!("{pct:.0}%")).size(10.5).color(MUTED));
                                if !r.budget.is_zero() {
                                    if ui.small_button("✕").on_hover_text("Rimuovi budget").clicked() {
                                        delete = Some(r.category_id);
                                    }
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
        });

    if rows.is_empty() {
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Nessun budget impostato per questo mese. Usare «Imposta budget» o \
                 «Automatico...» per ricavarlo dalle spese registrate.",
            )
                .size(11.5)
                .color(MUTED),
        );
    }

    app.budget_edits = edits;
    for (cat, value) in commit {
        if let Some(amount) = parse_amount(&value) {
            let _ = app.db.set_budget(cat, &app.month, amount);
        }
    }
    if let Some(cat) = delete {
        let _ = app.db.set_budget(cat, &app.month, Money::ZERO);
        app.reload();
    }

    action
}

// ------------------------------------------------------------ PORTAFOGLIO

pub fn portfolio(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Portafoglio titoli",
        "Posizioni, quotazioni manuali e guadagni in conto capitale",
        |ui| {
            if theme::bevel_button(ui, "Nuova posizione", 118.0).clicked() {
                action = Some(Action::NewHolding);
            }
            if theme::bevel_button(ui, "Colonne...", 92.0).clicked() {
                action = Some(Action::PortfolioColumns);
            }
            if theme::bevel_button(ui, "Raggruppa...", 100.0).clicked() {
                action = Some(Action::PortfolioGrouping);
            }
        },
    );

    let market: Money = app.holdings.iter().map(|h| h.market_value).sum();
    let cost: Money = app.holdings.iter().map(|h| h.holding.cost_basis).sum();
    let gain = market - cost;
    let gain_pct = if cost.is_zero() { 0.0 } else { gain.units() / cost.units() * 100.0 };
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 18.0) / 3.0;
        ui.allocate_ui(egui::vec2(w, 66.0), |ui| {
            theme::stat_card(ui, "Valore di mercato", &app.fmt(market), "quotazioni correnti", NAVY);
        });
        ui.allocate_ui(egui::vec2(w, 66.0), |ui| {
            theme::stat_card(ui, "Costo di acquisto", &app.fmt(cost), "base di carico", MUTED);
        });
        ui.allocate_ui(egui::vec2(w, 66.0), |ui| {
            theme::stat_card(
                ui,
                "Guadagno / perdita",
                &app.fmt(gain),
                &format!("{gain_pct:+.2}%"),
                if gain.cents() >= 0 { GREEN } else { RED },
            );
        });
    });
    ui.add_space(8.0);

    let mut edit_holding = None;
    let mut delete_holding = None;

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            // Colonne e raggruppamento vengono dalle due finestre originali
            // («Colonne portafoglio» e «Raggruppamento») e sono salvati in
            // `settings`: chi non li tocca vede la vista storica.
            let columns = app.portfolio_view.shown();
            let alignment = app.portfolio_view.alignment;
            let decimals = app.portfolio_view.decimals;
            let groups = portfolio_view::groups(&app.holdings, app.portfolio_view.grouping);
            let total: Money = app.holdings.iter().map(|h| h.market_value).sum();
            theme::table_header_band(ui, 22.0);
            let mut table = TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center));
            for (index, column) in columns.iter().enumerate() {
                table = table.column(if index == 0 {
                    Column::remainder().at_least(column.width)
                } else {
                    Column::initial(column.width).at_least(44.0)
                });
            }
            table
                .column(Column::exact(49.3))
                .header(22.0, |mut header| {
                    for column in &columns {
                        header.col(|ui| header_label(ui, column.label));
                    }
                    header.col(|_ui| {});
                })
                .body(|body| {
                    // Intestazioni e righe in un unico elenco piatto: il
                    // raggruppamento è una riga in più, non una seconda tabella.
                    let mut flat: Vec<(Option<usize>, usize)> = Vec::new();
                    for (index, group) in groups.iter().enumerate() {
                        if !group.title.is_empty() {
                            flat.push((Some(index), 0));
                        }
                        for row in &group.rows {
                            flat.push((None, *row));
                        }
                    }
                    body.rows(21.0, flat.len(), |mut row| {
                        let (heading, index) = flat[row.index()];
                        if let Some(group_index) = heading {
                            let group = &groups[group_index];
                            // Il totale del gruppo va sotto «Valore»: sotto
                            // «Guadagno» si leggerebbe come un guadagno.
                            let total_column = columns
                                .iter()
                                .position(|c| c.key == "value")
                                .unwrap_or(columns.len().saturating_sub(1));
                            for (position, _) in columns.iter().enumerate() {
                                row.col(|ui| {
                                    if position == 0 {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}  ({} posizioni)",
                                                group.title,
                                                group.rows.len()
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(NAVY),
                                        );
                                    } else if position == total_column {
                                        aligned(
                                            ui,
                                            &app.fmt(group.market_value),
                                            alignment,
                                            NAVY,
                                            true,
                                        );
                                    }
                                });
                            }
                            row.col(|_ui| {});
                            return;
                        }
                        let h = &app.holdings[index];
                        for column in &columns {
                            row.col(|ui| {
                                let value = portfolio_view::cell(h, column.key, total);
                                match value {
                                    Cell::Text(text) => {
                                        let mut rich = RichText::new(text).size(11.0);
                                        rich = match column.key {
                                            "symbol" => rich.strong(),
                                            "name" => rich.color(MUTED),
                                            _ => rich,
                                        };
                                        ui.add(egui::Label::new(rich).truncate());
                                    }
                                    Cell::Number(number) => {
                                        let text = format!("{number:.decimals$}");
                                        aligned(ui, &text, alignment, TEXT, false);
                                    }
                                    Cell::Percent(percent) => {
                                        let text = format!("{percent:+.1}%");
                                        let colour = if percent >= 0.0 { GREEN } else { RED };
                                        aligned(ui, &text, alignment, colour, false);
                                    }
                                    Cell::Amount(amount) => {
                                        let colour = match column.key {
                                            "gain" if amount.cents() < 0 => RED,
                                            "gain" => GREEN,
                                            _ => TEXT,
                                        };
                                        aligned(ui, &app.fmt(amount), alignment, colour, false);
                                    }
                                }
                            });
                        }
                        row.col(|ui| {
                            // Le posizioni nate da movimenti importati non hanno
                            // una riga in `holdings`: si gestiscono da Investimenti.
                            if h.holding.id != 0 {
                                if ui.small_button("✎").clicked() {
                                    edit_holding = Some(h.holding.clone());
                                }
                                if ui.small_button("✕").clicked() {
                                    delete_holding = Some(h.holding.id);
                                }
                            }
                        });
                    });
                });
        });

    if let Some(h) = edit_holding {
        let sec = app.securities.iter().find(|s| s.id == h.security_id);
        app.dialog = Some(Dialog::Holding(super::dialogs::HoldingForm {
            id: h.id,
            account_id: h.account_id,
            symbol: sec.map(|s| s.symbol.clone()).unwrap_or_default(),
            name: sec.map(|s| s.name.clone()).unwrap_or_default(),
            shares: format!("{:.4}", h.shares),
            price: format!("{:.2}", sec.map(|s| s.price.units()).unwrap_or(0.0)).replace('.', ","),
            date: h.date.format("%d/%m/%Y").to_string(),
        }));
    }
    if let Some(id) = delete_holding {
        app.dialog = Some(Dialog::Confirm {
            message: "Eliminare la posizione dal portafoglio?".into(),
            action: super::dialogs::ConfirmAction::DeleteHolding(id),
        });
    }

    ui.add_space(8.0);
    ui.label(RichText::new("Quotazioni").size(13.0).strong().color(NAVY));
    ui.label(
        RichText::new("Modificare il prezzo e premere Invio per aggiornare la quotazione.")
            .size(10.5)
            .color(MUTED),
    );
    ui.add_space(3.0);
    let mut prices = app.price_edits.clone();
    let mut commits: Vec<(i64, String)> = Vec::new();
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                egui::Grid::new("quotes_grid")
                    .num_columns(4)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        header_label(ui, "Simbolo");
                        header_label(ui, "Titolo");
                        header_label(ui, "Prezzo");
                        header_label(ui, "Variazione");
                        ui.end_row();
                        for s in &app.securities {
                            ui.label(RichText::new(&s.symbol).size(11.0).strong());
                            ui.label(RichText::new(&s.name).size(11.0).color(MUTED));
                            let buf = prices.entry(s.id).or_default();
                            let resp = ui.add(
                                egui::TextEdit::singleline(buf)
                                    .desired_width(90.0)
                                    .font(egui::FontId::proportional(11.0)),
                            );
                            if resp.lost_focus() || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                                commits.push((s.id, buf.clone()));
                            }
                            let delta = s.price - s.prev_close;
                            right_label(
                                ui,
                                &if s.prev_close.is_zero() {
                                    "—".into()
                                } else {
                                    format!("{}", app.fmt(delta.money()))
                                },
                                if delta.milli() >= 0 { GREEN } else { RED },
                                false,
                            );
                            ui.end_row();
                        }
                    });
            });
        });
    app.price_edits = prices;
    for (id, value) in commits {
        if let Some(price) = parse_amount(&value) {
            let _ = app.db.set_security_price(id, Price::from_money(price));
            app.reload();
        }
    }

    action
}

// --------------------------------------------------------------- PRESTITI

pub fn loans(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Prestiti e mutui",
        "Piano di ammortamento con interessi calcolati sul capitale residuo",
        |ui| {
            if theme::bevel_button(ui, "Nuovo prestito", 112.0).clicked() {
                action = Some(Action::NewLoan);
            }
            for (kind, label) in [
                (0usize, "Rettifica rata"),
                (1, "Rettifica interessi"),
                (2, "Rettifica saldo"),
            ] {
                if theme::bevel_button(ui, label, 112.0).clicked() {
                    action = Some(Action::AdjustLoan(kind));
                }
            }
        },
    );

    let loan_accounts: Vec<Account> = app
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Loan)
        .cloned()
        .collect();
    if !loan_accounts.is_empty() {
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Conto prestito:").size(11.5).color(MUTED));
                    egui::ComboBox::from_id_salt("loan_account")
                        .selected_text(
                            app.loan_account_id
                                .map(|id| app.account_name(id))
                                .unwrap_or_else(|| "Calcolatore libero".into()),
                        )
                        .width(240.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(app.loan_account_id.is_none(), "Calcolatore libero")
                                .clicked()
                            {
                                app.load_loan_account(None);
                            }
                            for a in &loan_accounts {
                                if ui
                                    .selectable_label(
                                        app.loan_account_id == Some(a.id),
                                        &a.name,
                                    )
                                    .clicked()
                                {
                                    app.load_loan_account(Some(a.id));
                                }
                            }
                        });
                    if let Some(id) = app.loan_account_id {
                        match app.db.loan_terms(id).ok().flatten() {
                            Some(terms) => {
                                ui.label(
                                    RichText::new(format!(
                                        "Rate registrate: {}/{}",
                                        terms.paid, terms.months
                                    ))
                                    .size(10.5)
                                    .color(MUTED),
                                );
                                if theme::bevel_button(ui, "Registra rata", 104.0).clicked() {
                                    app.dialog = Some(Dialog::Confirm {
                                        message: format!(
                                            "Registrare la rata {} del prestito '{}'?",
                                            terms.paid + 1,
                                            app.account_name(id)
                                        ),
                                        action: super::dialogs::ConfirmAction::PayLoanInstallment,
                                    });
                                }
                                if theme::bevel_button(ui, "Condizioni...", 100.0).clicked() {
                                    action = Some(Action::LoanSetup);
                                }
                            }
                            None => {
                                ui.label(
                                    RichText::new("Nessun piano rate configurato")
                                        .size(10.5)
                                        .color(MUTED),
                                );
                                if theme::bevel_button(ui, "Configura prestito...", 150.0)
                                    .clicked()
                                {
                                    action = Some(Action::LoanSetup);
                                }
                            }
                        }
                    }
                });
            });
        ui.add_space(8.0);
    }

    if app.loan.schedule.is_empty() {
        app.refresh_loan();
    }

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Capitale:").size(11.5).color(MUTED));
                ui.add(egui::TextEdit::singleline(&mut app.loan.principal).desired_width(120.0));
                ui.add_space(8.0);
                ui.label(RichText::new("Tasso annuo %:").size(11.5).color(MUTED));
                ui.add(egui::TextEdit::singleline(&mut app.loan.rate).desired_width(70.0));
                ui.add_space(8.0);
                ui.label(RichText::new("Rate (mesi):").size(11.5).color(MUTED));
                ui.add(egui::TextEdit::singleline(&mut app.loan.months).desired_width(70.0));
                ui.add_space(8.0);
                ui.label(RichText::new("Metodo:").size(11.5).color(MUTED));
                egui::ComboBox::from_id_salt("loan_method")
                    .selected_text(LoanMethod::ALL[app.loan.method.min(2)].label())
                    .width(250.0)
                    .show_ui(ui, |ui| {
                        for (i, m) in LoanMethod::ALL.iter().enumerate() {
                            ui.selectable_value(&mut app.loan.method, i, m.label());
                        }
                    });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Data inizio:").size(11.5).color(MUTED));
                ui.add(egui::TextEdit::singleline(&mut app.loan.start).desired_width(100.0));
                ui.add_space(8.0);
                ui.label(RichText::new("Rata extra:").size(11.5).color(MUTED));
                ui.add(egui::TextEdit::singleline(&mut app.loan.extra).desired_width(100.0));
                ui.add_space(8.0);
                if theme::bevel_button(ui, "Calcola piano", 108.0).clicked() {
                    app.refresh_loan();
                }
                ui.label(
                    RichText::new("La rata extra riduce il capitale residuo.")
                        .size(10.5)
                        .color(MUTED),
                );
            });
        });
    ui.add_space(8.0);

    let rows = app.loan.schedule.clone();
    let interest = loans::total_interest(&rows);
    let paid = loans::total_paid(&rows);
    let first_payment = rows.first().map(|r| r.payment).unwrap_or_default();
    let last_balance = rows.last().map(|r| r.balance).unwrap_or_default();

    ui.horizontal(|ui| {
        let w = (ui.available_width() - 24.0) / 4.0;
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(ui, "Prima rata", &app.fmt(first_payment), &format!("{} rate", rows.len()), NAVY);
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(ui, "Totale interessi", &app.fmt(interest), "costo del prestito", RED);
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(ui, "Totale pagato", &app.fmt(paid), "capitale + interessi", TEXT);
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                "Residuo finale",
                &app.fmt(last_balance),
                if last_balance.is_zero() { "piano chiuso" } else { "verificare i dati" },
                if last_balance.is_zero() { GREEN } else { RED },
            );
        });
    });
    ui.add_space(8.0);

    let extra = parse_amount(&app.loan.extra).unwrap_or(Money::ZERO);
    if extra.cents() > 0 && !rows.is_empty() {
        let principal = parse_amount(&app.loan.principal).unwrap_or(Money::ZERO);
        let rate = parse_decimal(&app.loan.rate).unwrap_or(0.0);
        let months: u32 = app.loan.months.trim().parse().unwrap_or(120);
        let mut p = crate::engine::loans::LoanParams::new(principal, rate, months);
        p.method = LoanMethod::ALL[app.loan.method.min(2)];
        let (n, saved) = loans::payoff_simulation(&p, extra, months * 2);
        ui.label(
            RichText::new(format!(
                "Con la rata extra di {} il prestito si chiude in {} rate, risparmiando {} di interessi.",
                app.fmt(extra),
                n,
                app.fmt(saved)
            ))
            .size(11.0)
            .color(GREEN),
        );
        ui.add_space(4.0);
    }

    if !rows.is_empty() {
        draw_balance_chart(ui, &rows, app);
        ui.add_space(6.0);
    }

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Estinzione anticipata:")
                        .size(11.5)
                        .strong()
                        .color(NAVY),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.loan_prepay)
                        .desired_width(110.0)
                        .hint_text("importo"),
                );
                let mut reduce_instalment = app.loan_reduce_payment;
                if ui
                    .checkbox(
                        &mut reduce_instalment,
                        RichText::new("riduci la rata").size(10.5),
                    )
                    .changed()
                {
                    app.loan_reduce_payment = reduce_instalment;
                }
                let mut reduce_duration = !app.loan_reduce_payment;
                if ui
                    .checkbox(
                        &mut reduce_duration,
                        RichText::new("riduci la durata").size(10.5),
                    )
                    .changed()
                {
                    app.loan_reduce_payment = !reduce_duration;
                }
                ui.label(
                    RichText::new("Importo versato subito sul capitale residuo.")
                        .size(10.0)
                        .color(MUTED),
                );
            });
            let lump = parse_amount(&app.loan_prepay).unwrap_or(Money::ZERO);
            if lump.cents() > 0 && !rows.is_empty() {
                let principal = parse_amount(&app.loan.principal).unwrap_or(Money::ZERO);
                let rate = parse_decimal(&app.loan.rate).unwrap_or(0.0);
                let months: u32 = app.loan.months.trim().parse().unwrap_or(120);
                let mut p = crate::engine::loans::LoanParams::new(principal, rate, months);
                p.method = LoanMethod::ALL[app.loan.method.min(2)];
                let result = crate::engine::loans::prepayment(&p, lump, app.loan_reduce_payment);
                ui.add_space(3.0);
                if result.rows.is_empty() {
                    ui.label(
                        RichText::new("L'importo estingue l'intero debito.")
                            .size(11.0)
                            .color(GREEN),
                    );
                } else if app.loan_reduce_payment {
                    ui.label(
                        RichText::new(format!(
                            "Nuova rata {} per {} rate; interessi risparmiati {}.",
                            app.fmt(result.new_payment),
                            result.rows.len(),
                            app.fmt(result.saved_interest)
                        ))
                        .size(11.0)
                        .color(GREEN),
                    );
                } else {
                    ui.label(
                        RichText::new(format!(
                            "Il prestito si chiude in {} rate anziché {}; interessi risparmiati {}.",
                            result.rows.len(),
                            rows.len(),
                            app.fmt(result.saved_interest)
                        ))
                        .size(11.0)
                        .color(GREEN),
                    );
                }
            }
        });
    ui.add_space(8.0);

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            let spacing = ui.spacing().item_spacing.x;
            let residuo_w =
                (ui.available_width() - 374.0 - spacing * 5.0 - 40.0).max(90.0);
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(36.0))
                .column(Column::exact(70.0))
                .column(Column::exact(86.0))
                .column(Column::exact(86.0))
                .column(Column::exact(96.0))
                .column(Column::exact(residuo_w))
                .header(22.0, |mut header| {
                    header.col(|ui| header_label(ui, "N."));
                    header.col(|ui| header_label(ui, "Data"));
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Rata");
                        });
                    });
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Interessi");
                        });
                    });
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Capitale");
                        });
                    });
                    header.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            header_label(ui, "Residuo");
                        });
                    });
                })
                .body(|body| {
                    body.rows(20.0, rows.len(), |mut row| {
                        let idx = row.index();
                        let r = &rows[idx];
                        row.col(|ui| {
                            ui.label(RichText::new(r.number.to_string()).size(10.5).color(MUTED));
                        });
                        row.col(|ui| {
                            ui.label(RichText::new(r.date.format("%d/%m/%Y").to_string()).size(10.5));
                        });
                        row.col(|ui| right_label(ui, &app.fmt(r.payment), TEXT, false));
                        row.col(|ui| right_label(ui, &app.fmt(r.interest), RED, false));
                        row.col(|ui| right_label(ui, &app.fmt(r.principal), TEXT, false));
                        row.col(|ui| right_label(ui, &app.fmt(r.balance), MUTED, false));
                    });
                });
        });

    egui::Frame::NONE
        .fill(Color32::from_rgb(0xF4, 0xF2, 0xE6))
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} rate", rows.len())).size(11.0).strong());
                ui.add_space(18.0);
                ui.label(
                    RichText::new(format!("Totale rate: {}", app.fmt(paid)))
                        .size(11.0),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!("di cui interessi: {}", app.fmt(interest)))
                        .size(11.0)
                        .color(RED),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!("capitale: {}", app.fmt(paid - interest)))
                        .size(11.0)
                        .color(MUTED),
                );
            });
        });

    action
}

/// Grafico del capitale residuo lungo il piano di ammortamento.
fn draw_balance_chart(ui: &mut Ui, rows: &[crate::engine::loans::AmortRow], app: &MoneyApp) {
    let height = 96.0;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0, Color32::WHITE);
    painter.rect_stroke(
        rect,
        0,
        egui::Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );
    let plot = rect.shrink2(egui::vec2(58.0, 14.0));
    let max = rows
        .iter()
        .map(|r| r.balance.cents() as f64 + r.principal.cents() as f64)
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let n = rows.len().max(1);
    let point = |i: usize, value: f64| {
        let x = plot.left() + plot.width() * (i as f32 / (n - 1).max(1) as f32);
        let y = plot.bottom() - plot.height() * (value / max) as f32;
        egui::pos2(x, y)
    };
    // griglia
    for k in 0..=4 {
        let y = plot.bottom() - plot.height() * k as f32 / 4.0;
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            egui::Stroke::new(1.0_f32, Color32::from_rgb(0xE4, 0xE4, 0xDC)),
        );
        painter.text(
            egui::pos2(plot.left() - 4.0, y),
            egui::Align2::RIGHT_CENTER,
            crate::money::format_compact(
                Money::from_cents((max * k as f64 / 4.0) as i64),
                &app.settings_currency,
            ),
            egui::FontId::proportional(8.5),
            MUTED,
        );
    }
    // area + linea del residuo
    let mut points: Vec<egui::Pos2> = Vec::with_capacity(rows.len() + 1);
    points.push(point(0, max));
    for (i, r) in rows.iter().enumerate() {
        points.push(point(i, r.balance.cents() as f64));
    }
    let mut area = points.clone();
    area.push(egui::pos2(plot.right(), plot.bottom()));
    area.push(egui::pos2(plot.left(), plot.bottom()));
    painter.add(egui::Shape::convex_polygon(
        area,
        Color32::from_rgba_unmultiplied(0x2B, 0x4B, 0x7B, 40),
        egui::Stroke::NONE,
    ));
    for pair in points.windows(2) {
        painter.line_segment(
            [pair[0], pair[1]],
            egui::Stroke::new(1.5_f32, Color32::from_rgb(0x2B, 0x4B, 0x7B)),
        );
    }
    painter.text(
        egui::pos2(plot.left(), rect.top() + 3.0),
        egui::Align2::LEFT_TOP,
        "Capitale residuo",
        egui::FontId::proportional(9.5),
        NAVY,
    );
}

// -------------------------------------------------------------- RENDICONTI

// ---------------------------------------------------------------- SCADENZE

/// "Mensile · ogni 2 · auto" — riassunto della ricorrenza per la lista.
fn recurrence_summary(s: &Scheduled) -> String {
    let mut out = crate::schedule::Unit::from_key(&s.recurrence)
        .label()
        .to_string();
    if s.every > 1 {
        out = format!("{out} · ogni {}", s.every);
    }
    if let Some(left) = s.remaining {
        out = format!("{out} · {left} rate");
    }
    if s.auto {
        out = format!("{out} · auto");
    }
    out
}

/// Calendario mensile delle scadenze, con navigazione e dettaglio del giorno.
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
                            Stroke::new(1.0_f32, Color32::from_rgb(0xB8, 0xB8, 0xB0)),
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

pub fn scheduled(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Scadenze e pagamenti",
        "Bollette, rate e pagamenti programmati: registrali nel conto con un clic",
        |ui| {
            if theme::bevel_button(ui, "Nuova scadenza...", 150.0).clicked() {
                action = Some(Action::NewScheduled);
            }
        },
    );

    let items = app.db.scheduled().unwrap_or_default();
    let today = today();

    ui.horizontal(|ui| {
        ui.label(RichText::new("Vista:").size(11.0).color(MUTED));
        if theme::tab_button(ui, "Elenco", app.scheduled_view == 0).clicked() {
            app.scheduled_view = 0;
        }
        if theme::tab_button(ui, "Calendario", app.scheduled_view == 1).clicked() {
            app.scheduled_view = 1;
        }
    });
    ui.add_space(4.0);
    let due_soon = items
        .iter()
        .filter(|s| (s.due_date - today).num_days() <= 7)
        .count();
    // Impegno mensile medio: le ricorrenze non mensili vengono normalizzate.
    let monthly: Money = items
        .iter()
        .map(|s| {
            let every = s.every.max(1) as f64;
            match s.recurrence.as_str() {
                "weekly" => s.amount.mul_f64(52.0 / 12.0 / every),
                "monthly" => s.amount.mul_f64(1.0 / every),
                "quarterly" => s.amount.mul_f64(1.0 / (3.0 * every)),
                "yearly" => s.amount.mul_f64(1.0 / (12.0 * every)),
                _ => Money::ZERO,
            }
        })
        .sum();

    ui.horizontal(|ui| {
        let w = (ui.available_width() - 16.0) / 3.0;
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                "Scadenze aperte",
                &items.len().to_string(),
                "pagamenti programmati",
                NAVY,
            );
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                "Entro 7 giorni",
                &due_soon.to_string(),
                "da pagare a breve",
                if due_soon > 0 { RED } else { GREEN },
            );
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                "Impegno mensile",
                &app.fmt(monthly.abs()),
                "media delle ricorrenze",
                MUTED,
            );
        });
    });
    ui.add_space(8.0);

    if app.scheduled_view == 1 {
        draw_calendar(app, ui, &items, today);
    } else {
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            if items.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Nessuna scadenza registrata.")
                        .size(12.5)
                        .strong()
                        .color(NAVY),
                );
                ui.label(
                    RichText::new(
                        "Usare 'Nuova scadenza...' per programmare una bolletta o una rata. \
                         Alla scadenza premere 'Registra' per creare l'operazione nel conto.",
                    )
                    .size(11.0)
                    .color(MUTED),
                );
                ui.add_space(8.0);
            } else {
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    egui::Grid::new("scheduled_rows")
                        .num_columns(8)
                        .spacing([8.0, 5.0])
                        .striped(true)
                        .show(ui, |ui| {
                            // Prima cella vuota: la riga dati inizia con l'icona.
                            for h in [
                                "",
                                "Scadenza",
                                "Descrizione",
                                "Conto",
                                "Categoria",
                                "Ricorrenza",
                                "Importo",
                                "",
                            ] {
                                header_label(ui, h);
                            }
                            ui.end_row();
                            for s in &items {
                                let overdue = s.due_date < today;
                                let soon = !overdue
                                    && (s.due_date - today).num_days() <= s.notice as i64;
                                super::icons::image(
                                    ui,
                                    if overdue { "overdue" } else { "money" },
                                    14.0,
                                );
                                ui.label(
                                    RichText::new(s.due_date.format("%d/%m/%Y").to_string())
                                        .size(11.0)
                                        .color(if overdue {
                                            RED
                                        } else if soon {
                                            ACCENT
                                        } else {
                                            TEXT
                                        }),
                                );
                                ui.label(RichText::new(&s.payee).size(11.0));
                                ui.label(
                                    RichText::new(app.account_name(s.account_id))
                                        .size(10.5)
                                        .color(MUTED),
                                );
                                let category = if s.splits.is_empty() {
                                    app.category_name(s.category_id)
                                } else {
                                    format!("Frazionata ({} righe)", s.splits.len())
                                };
                                let resp = ui.label(RichText::new(category).size(10.5).color(MUTED));
                                if !s.splits.is_empty() {
                                    resp.on_hover_text(
                                        s.splits
                                            .iter()
                                            .map(|line| {
                                                format!(
                                                    "{}  {}",
                                                    app.category_name(line.category_id),
                                                    app.fmt(line.amount)
                                                )
                                            })
                                            .collect::<Vec<_>>()
                                            .join("\n"),
                                    );
                                }
                                ui.label(RichText::new(recurrence_summary(s)).size(10.0));
                                right_label(
                                    ui,
                                    &app.fmt(s.amount),
                                    if s.amount.cents() >= 0 { GREEN } else { RED },
                                    true,
                                );
                                ui.horizontal(|ui| {
                                    if theme::bevel_button(ui, "Apri", 44.0).clicked() {
                                        app.dialog = Some(Dialog::Scheduled(
                                            super::dialogs::ScheduledForm::from_scheduled(s),
                                        ));
                                    }
                                    if theme::bevel_button(ui, "Registra", 62.0).clicked() {
                                        app.dialog = Some(Dialog::Confirm {
                                            message: format!(
                                                "Registrare la scadenza '{}' di {} nel conto '{}'?",
                                                s.payee,
                                                app.fmt(s.amount),
                                                app.account_name(s.account_id)
                                            ),
                                            action: super::dialogs::ConfirmAction::RegisterScheduled(
                                                s.id,
                                            ),
                                        });
                                    }
                                    // Le azioni rare stanno nel menu per non allargare la riga.
                                    ui.menu_button("Altro", |ui| {
                                        if s.recurring() && ui.button("Salta occorrenza").clicked() {
                                            match app.skip_scheduled(s.id) {
                                                Ok(msg) => app.notify(msg),
                                                Err(err) => app.notify(format!(
                                                    "Occorrenza non saltata: {err}"
                                                )),
                                            }
                                            ui.close_menu();
                                        }
                                        if ui.button("Elimina scadenza").clicked() {
                                            app.dialog = Some(Dialog::Confirm {
                                                message: format!(
                                                    "Eliminare la scadenza '{}'?",
                                                    s.payee
                                                ),
                                                action: super::dialogs::ConfirmAction::DeleteScheduled(
                                                    s.id,
                                                ),
                                            });
                                            ui.close_menu();
                                        }
                                    });
                                });
                                ui.end_row();
                            }
                        });
                });
            }
        });
    }

    action
}

pub fn reports(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Rendiconti",
        &format!(
            "{} · conto economico, patrimonio, flusso di cassa e riepilogo fiscale",
            app.report_title
        ),
        |ui| {
            if theme::bevel_button(ui, "Esporta CSV", 100.0).clicked() {
                export_current_report(app);
            }
            if theme::bevel_button(ui, "Excel", 78.0).clicked() {
                if let Err(err) = app.export_report_excel() {
                    app.notify(format!("Esportazione non riuscita: {err}"));
                }
            }
            if theme::bevel_button(ui, "Anteprima", 92.0).clicked() {
                app.dialog = Some(super::dialogs::Dialog::PrintPreview(
                    super::dialogs::PreviewKind::Report,
                ));
            }
        },
    );

    ui.horizontal(|ui| {
        for (tab, label) in [
            (ReportTab::Income, "Conto economico"),
            (ReportTab::Worth, "Patrimonio"),
            (ReportTab::Flow, "Flusso di cassa"),
            (ReportTab::Tax, "Fisco"),
        ] {
            let selected = app.report_tab == tab;
            if theme::tab_button(ui, label, selected).clicked() {
                app.report_tab = tab;
            }
            ui.add_space(2.0);
        }
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let mut year = app.report_year.to_string();
            if ui
                .add(egui::TextEdit::singleline(&mut year).desired_width(54.0))
                .changed()
            {
                if let Ok(y) = year.parse::<i32>() {
                    if (1900..=2100).contains(&y) {
                        app.report_year = y;
                        app.reload();
                    }
                }
            }
            ui.label(RichText::new("Anno:").size(11.5).color(MUTED));
            // In un layout da destra, aggiunto per ultimo finisce a sinistra:
            // così l'etichetta non viene tagliata dal bordo della finestra.
            if app.report_interval != 2 {
                ui.checkbox(
                    &mut app.report_compare,
                    RichText::new("Confronta anno prec.").size(11.0),
                )
                .on_hover_text("Aggiunge la colonna dell'anno precedente e la variazione");
            }
        });
    });
    ui.add_space(8.0);

    let fmt = |m: Money| app.fmt(m);
    match app.report_tab {
        ReportTab::Income => {
            if let Some(inc) = &app.income {
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 16.0) / 3.0;
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(ui, "Entrate", &fmt(inc.total_income), "anno selezionato", GREEN);
                    });
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(ui, "Spese", &fmt(inc.total_expense), "anno selezionato", RED);
                    });
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(
                            ui,
                            "Risultato",
                            &fmt(inc.net),
                            &format!("{:.1}% delle entrate", crate::engine::savings_rate(inc.total_income, inc.total_expense)),
                            if inc.net.cents() >= 0 { GREEN } else { RED },
                        );
                    });
                });
                ui.add_space(8.0);

                egui::Frame::NONE
                    .fill(PANEL)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        let compare = app.report_compare && app.income_prev.is_some();
                        let prev = app.income_prev.clone();
                        let prev_amount = |label: &str| -> Money {
                            prev.as_ref()
                                .and_then(|p| {
                                    p.income
                                        .iter()
                                        .chain(p.expenses.iter())
                                        .find(|r| r.label == label)
                                        .map(|r| r.amount)
                                })
                                .unwrap_or_default()
                        };
                        // (voce, dettaglio, importo, precedente, variazione, colore, forte)
                        // (voce, dettaglio, importo, precedente, variazione, colore, forte, %)
                        #[allow(clippy::type_complexity)]
                        let mut lines: Vec<(
                            String,
                            String,
                            Money,
                            Money,
                            Money,
                            Color32,
                            bool,
                            String,
                        )> = Vec::new();
                        for (title, rows, total, color) in [
                            ("ENTRATE", &inc.income, inc.total_income, GREEN),
                            ("SPESE", &inc.expenses, inc.total_expense, RED),
                        ] {
                            let before = prev
                                .as_ref()
                                .map(|p| {
                                    if color == GREEN {
                                        p.total_income
                                    } else {
                                        p.total_expense
                                    }
                                })
                                .unwrap_or_default();
                            lines.push((
                                title.into(),
                                String::new(),
                                total,
                                before,
                                total - before,
                                color,
                                true,
                                if app.report_show_percent {
                                    "100,0%".to_string()
                                } else {
                                    String::new()
                                },
                            ));
                            if app.report_detail {
                                for r in rows {
                                    // Stesso filtro del PDF e del CSV: le voci
                                    // nascoste non compaiono in nessuna uscita,
                                    // mentre i totali restano quelli completi.
                                    if !app.report_row_visible(&r.label, &r.detail) {
                                        continue;
                                    }
                                    let b = prev_amount(&r.label);
                                    let pct = if app.report_show_percent && !total.is_zero() {
                                        format!(
                                            "{:.1}%",
                                            r.amount.units() / total.units() * 100.0
                                        )
                                        .replace('.', ",")
                                    } else {
                                        String::new()
                                    };
                                    lines.push((
                                        format!("    {}", r.label),
                                        r.detail.clone(),
                                        r.amount,
                                        b,
                                        r.amount - b,
                                        TEXT,
                                        false,
                                        pct,
                                    ));
                                }
                            }
                        }
                        let net_before = prev.as_ref().map(|p| p.net).unwrap_or_default();
                        lines.push((
                            "RISULTATO NETTO".into(),
                            String::new(),
                            inc.net,
                            net_before,
                            inc.net - net_before,
                            NAVY,
                            true,
                            String::new(),
                        ));

                        theme::table_header_band(ui, 22.0);
                        let mut table = TableBuilder::new(ui)
                            .striped(true)
                            .cell_layout(egui::Layout::left_to_right(Align::Center))
                            .column(Column::remainder().at_least(150.0))
                            .column(Column::exact(88.0))
                            .column(Column::exact(118.0));
                        if app.report_show_percent {
                            table = table.column(Column::exact(62.0));
                        }
                        if compare {
                            table = table
                                .column(Column::exact(118.0))
                                .column(Column::exact(118.0));
                        }
                        table
                            .header(20.0, |mut header| {
                                header.col(|ui| header_label(ui, "Voce"));
                                header.col(|ui| header_label(ui, "Dettaglio"));
                                header.col(|ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(Align::Center),
                                        |ui| header_label(ui, "Importo"),
                                    );
                                });
                                if app.report_show_percent {
                                    header.col(|ui| {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(Align::Center),
                                            |ui| header_label(ui, "%"),
                                        );
                                    });
                                }
                                if compare {
                                    header.col(|ui| {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(Align::Center),
                                            |ui| {
                                                header_label(
                                                    ui,
                                                    &format!("Anno {}", app.report_year - 1),
                                                )
                                            },
                                        );
                                    });
                                    header.col(|ui| {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(Align::Center),
                                            |ui| header_label(ui, "Variazione"),
                                        );
                                    });
                                }
                            })
                            .body(|body| {
                                body.rows(20.0, lines.len(), |mut row| {
                                    let (label, detail, amount, before, delta, color, strong, pct) =
                                        &lines[row.index()];
                                    row.col(|ui| {
                                        let mut text = RichText::new(label).size(11.0).color(*color);
                                        if *strong {
                                            text = text.strong();
                                        }
                                        ui.add(egui::Label::new(text).truncate());
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(detail).size(10.5).color(MUTED),
                                        );
                                    });
                                    row.col(|ui| right_label(ui, &fmt(*amount), *color, *strong));
                                    if app.report_show_percent {
                                        row.col(|ui| right_label(ui, pct, MUTED, false));
                                    }
                                    if compare {
                                        row.col(|ui| {
                                            right_label(ui, &fmt(*before), MUTED, false)
                                        });
                                        row.col(|ui| {
                                            // Per le spese un aumento è negativo.
                                            let delta_color = if *color == RED {
                                                if delta.cents() >= 0 { RED } else { GREEN }
                                            } else if delta.cents() >= 0 {
                                                GREEN
                                            } else {
                                                RED
                                            };
                                            right_label(ui, &fmt(*delta), delta_color, false)
                                        });
                                    }
                                });
                            });
                    });
                // Grafico delle spese, come nei rendiconti originali di Money:
                // barre per categoria, torta di ripartizione oppure linea
                // dell'andamento mensile.
                let mut bars: Vec<&crate::model::CategoryTotal> = app
                    .cat_totals
                    .iter()
                    .filter(|c| c.kind == CategoryKind::Expense && c.actual.cents() != 0)
                    .collect();
                bars.sort_by_key(|c| -c.actual.cents().abs());
                bars.truncate(app.report_bars.clamp(1, 12));
                if app.report_graph && !bars.is_empty() {
                    const PIE_COLORS: [Color32; 12] = [
                        Color32::from_rgb(0x1F, 0x3B, 0x73),
                        Color32::from_rgb(0xB0, 0x3A, 0x2E),
                        Color32::from_rgb(0x2E, 0x6B, 0x3A),
                        Color32::from_rgb(0xC7, 0x8B, 0x1E),
                        Color32::from_rgb(0x4A, 0x5A, 0x9B),
                        Color32::from_rgb(0x8A, 0x3B, 0x6B),
                        Color32::from_rgb(0x3C, 0x7A, 0x7A),
                        Color32::from_rgb(0x6B, 0x5A, 0x3C),
                        Color32::from_rgb(0x9B, 0x4A, 0x1E),
                        Color32::from_rgb(0x51, 0x51, 0x51),
                        Color32::from_rgb(0x2F, 0x7B, 0xA8),
                        Color32::from_rgb(0x7A, 0x2E, 0x2E),
                    ];
                    ui.add_space(8.0);
                    egui::Frame::NONE
                        .fill(PANEL)
                        .stroke(egui::Stroke::new(1.0_f32, BORDER))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            let title = match app.report_chart {
                                1 => "Ripartizione delle spese",
                                2 => "Andamento mensile delle spese",
                                _ => "Spese per categoria",
                            };
                            ui.label(RichText::new(title).size(12.5).strong().color(NAVY));
                            ui.add_space(4.0);
                            match app.report_chart {
                                1 => {
                                    let slices: Vec<(String, f64, Color32)> = bars
                                        .iter()
                                        .enumerate()
                                        .map(|(i, c)| {
                                            (
                                                c.name.clone(),
                                                c.actual.units().abs(),
                                                PIE_COLORS[i % PIE_COLORS.len()],
                                            )
                                        })
                                        .collect();
                                    theme::pie_chart(ui, &slices, 150.0);
                                }
                                2 => {
                                    let monthly = app.report_monthly_expenses();
                                    let values: Vec<f64> =
                                        monthly.iter().map(|(_, v)| *v).collect();
                                    if values.len() >= 2 && values.iter().any(|v| *v > 0.0) {
                                        theme::line_chart(ui, &values, 120.0, RED);
                                        ui.add_space(2.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for (month, _) in monthly.iter().step_by(2) {
                                                ui.label(
                                                    RichText::new(month_name(month))
                                                        .size(9.5)
                                                        .color(MUTED),
                                                );
                                                ui.add_space(6.0);
                                            }
                                        });
                                    } else {
                                        ui.label(
                                            RichText::new(format!(
                                                "Nessuna spesa registrata nel {}.",
                                                app.report_year
                                            ))
                                            .size(10.5)
                                            .color(MUTED),
                                        );
                                    }
                                }
                                _ => {
                                    let max = bars
                                        .iter()
                                        .map(|c| c.actual.units().abs())
                                        .fold(1.0, f64::max);
                                    for c in &bars {
                                        theme::bar_row(
                                            ui,
                                            &c.name,
                                            c.actual.units().abs(),
                                            max,
                                            &app.fmt(c.actual.abs()),
                                            RED,
                                        );
                                    }
                                }
                            }
                        });
                }
            } else {
                ui.label("Nessun dato per l'anno selezionato.");
            }
        }
        ReportTab::Worth => {
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 16.0) / 3.0;
                ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                    theme::stat_card(ui, "Attività", &fmt(app.net_worth.assets), "conti e portafoglio", GREEN);
                });
                ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                    theme::stat_card(ui, "Passività", &fmt(app.net_worth.liabilities), "debiti", RED);
                });
                ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                    theme::stat_card(ui, "Patrimonio netto", &fmt(app.net_worth.net), "attività − passività", NAVY);
                });
            });
            ui.add_space(8.0);
            ui.columns(2, |cols| {
                egui::Frame::NONE
                    .fill(PANEL)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(&mut cols[0], |ui| {
                        ui.label(RichText::new("Conti").size(12.5).strong().color(NAVY));
                        egui::Grid::new("worth_accounts").num_columns(2).striped(true).show(ui, |ui| {
                            for (name, _, bal) in &app.net_worth.accounts {
                                ui.label(RichText::new(name).size(11.0));
                                right_label(ui, &fmt(*bal), if bal.cents() >= 0 { TEXT } else { RED }, false);
                                ui.end_row();
                            }
                            ui.label(RichText::new("Portafoglio titoli").size(11.0).strong());
                            right_label(ui, &fmt(app.net_worth.investments), NAVY, true);
                            ui.end_row();
                        });
                    });
                egui::Frame::NONE
                    .fill(PANEL)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(&mut cols[1], |ui| {
                        ui.label(RichText::new("Andamento del patrimonio").size(12.5).strong().color(NAVY));
                        let values: Vec<f64> = app.worth_trend.iter().map(|p| p.net.units()).collect();
                        theme::line_chart(ui, &values, 120.0, NAVY_LIGHT);
                        ui.add_space(4.0);
                        egui::Grid::new("worth_trend").num_columns(2).show(ui, |ui| {
                            for p in app.worth_trend.iter().rev().take(6) {
                                ui.label(RichText::new(crate::model::month_name(&p.month)).size(10.5).color(MUTED));
                                right_label(ui, &fmt(p.net), TEXT, false);
                                ui.end_row();
                            }
                        });
                    });
            });
        }
        ReportTab::Flow => {
            let inflow: Money = app.cashflow.iter().map(|m| m.inflow).sum();
            let outflow: Money = app.cashflow.iter().map(|m| m.outflow).sum();
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 16.0) / 3.0;
                ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                    theme::stat_card(ui, "Entrate 12 mesi", &fmt(inflow), "totale", GREEN);
                });
                ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                    theme::stat_card(ui, "Uscite 12 mesi", &fmt(outflow), "totale", RED);
                });
                ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                    theme::stat_card(ui, "Flusso netto", &fmt(inflow - outflow), "entrate − uscite", NAVY);
                });
            });
            ui.add_space(8.0);
            let max = app
                .cashflow
                .iter()
                .map(|m| m.inflow.units().max(m.outflow.units()))
                .fold(1.0, f64::max);
            egui::Frame::NONE
                .fill(PANEL)
                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                        egui::Grid::new("flow_grid")
                            .num_columns(4)
                            .spacing([14.0, 5.0])
                            .striped(true)
                            .show(ui, |ui| {
                                header_label(ui, "Mese");
                                header_label(ui, "Entrate");
                                header_label(ui, "Uscite");
                                header_label(ui, "Netto");
                                ui.end_row();
                                for m in &app.cashflow {
                                    ui.label(RichText::new(crate::model::month_name(&m.month)).size(11.0));
                                    right_label(ui, &fmt(m.inflow), GREEN, false);
                                    right_label(ui, &fmt(m.outflow), RED, false);
                                    right_label(
                                        ui,
                                        &fmt(m.net()),
                                        if m.net().cents() >= 0 { GREEN } else { RED },
                                        true,
                                    );
                                    ui.end_row();
                                    ui.label("");
                                    ui.horizontal(|ui| {
                                        theme::progress_bar(ui, (m.inflow.units() / max * 100.0) as f32, GREEN, 140.0);
                                    });
                                    ui.horizontal(|ui| {
                                        theme::progress_bar(ui, (m.outflow.units() / max * 100.0) as f32, RED, 140.0);
                                    });
                                    ui.label("");
                                    ui.end_row();
                                }
                            });
                    });
                });
        }
        ReportTab::Tax => {
            if let Some(tax) = &app.tax {
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 24.0) / 4.0;
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(ui, "Redditi", &fmt(tax.income), &format!("anno {}", tax.year), GREEN);
                    });
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(ui, "Oneri deducibili", &fmt(tax.deductible), "stima 19%", MUTED);
                    });
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(ui, "Imponibile", &fmt(tax.taxable), "redditi − oneri", TEXT);
                    });
                    ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
                        theme::stat_card(ui, "IRPEF stimata", &fmt(tax.estimated_tax), "aliquote 2026", RED);
                    });
                });
                ui.add_space(8.0);
                egui::Frame::NONE
                    .fill(PANEL)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        egui::Grid::new("tax_grid")
                            .num_columns(3)
                            .spacing([14.0, 4.0])
                            .striped(true)
                            .show(ui, |ui| {
                                header_label(ui, "Voce");
                                header_label(ui, "Dettaglio");
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    header_label(ui, "Importo");
                                });
                                ui.end_row();
                                for r in &tax.rows {
                                    ui.label(RichText::new(&r.label).size(11.5));
                                    ui.label(RichText::new(&r.detail).size(10.5).color(MUTED));
                                    if r.detail == "%" {
                                        right_label(ui, &format!("{:.1}%", r.amount.units() / 100.0), TEXT, false);
                                    } else {
                                        right_label(ui, &fmt(r.amount), TEXT, false);
                                    }
                                    ui.end_row();
                                }
                            });
                        ui.add_space(8.0);
                        ui.label(RichText::new("Scaglioni IRPEF applicati").size(11.5).strong().color(NAVY));
                        for (label, amount) in &tax.brackets {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(label).size(11.0));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new(fmt(*amount)).size(11.0));
                                });
                            });
                        }
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Stima indicativa: non sostituisce il calcolo di un professionista. \
                                 Le aliquote sono applicate al reddito convertito in euro.",
                            )
                            .size(10.0)
                            .color(MUTED),
                        );
                    });
            } else {
                ui.label("Nessun dato fiscale disponibile.");
            }
        }
    }

    ui.add_space(10.0);
    theme::separator(ui);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Rendiconto salvato:").size(11.0).color(MUTED));
        let selected = app
            .report_preset
            .clone()
            .unwrap_or_else(|| "—".to_string());
        let mut chosen: Option<String> = None;
        egui::ComboBox::from_id_salt("report_preset_pick")
            .selected_text(selected)
            .width(170.0)
            .show_ui(ui, |ui| {
                if app.report_presets.is_empty() {
                    ui.label(RichText::new("Nessuno salvato").size(10.5).color(MUTED));
                }
                for preset in &app.report_presets {
                    if ui.selectable_label(false, &preset.name).clicked() {
                        chosen = Some(preset.name.clone());
                    }
                }
            });
        if let Some(name) = chosen {
            if app.apply_report_preset(&name) {
                app.notify(format!("Rendiconto '{name}' applicato."));
            }
        }
        if theme::bevel_button(ui, "Salva...", 78.0).clicked() {
            let name = app
                .report_preset
                .clone()
                .unwrap_or_else(|| app.report_title.clone());
            app.dialog = Some(Dialog::ReportPreset(
                super::dialogs::ReportPresetForm::new(name),
            ));
        }
        if app.report_preset.is_some() && theme::bevel_button(ui, "Elimina", 78.0).clicked() {
            if let Some(name) = app.report_preset.clone() {
                match app.delete_report_preset(&name) {
                    Ok(()) => app.notify(format!("Rendiconto '{name}' eliminato.")),
                    Err(err) => app.notify(format!("Eliminazione non riuscita: {err}")),
                }
            }
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Filtro voci:").size(11.0).color(MUTED));
        ui.add(
            egui::TextEdit::singleline(&mut app.report_filter)
                .desired_width(150.0)
                .hint_text("es. affitto"),
        )
        .on_hover_text("Mostra solo le voci di entrata e spesa che contengono il testo");
        if !app.report_filter.is_empty() && theme::bevel_button(ui, "×", 26.0).clicked() {
            app.report_filter.clear();
        }
        if !app.report_filter.trim().is_empty() {
            ui.label(
                RichText::new("i totali restano completi")
                    .size(10.0)
                    .color(MUTED),
            );
        }
    });
    ui.add_space(3.0);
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
            app.report_compare = false;
            app.report_show_percent = false;
            app.report_graph = true;
            app.report_bars = 8;
            app.report_chart = 0;
            app.report_title = "Rendiconto".into();
            app.save_report_settings();
            app.notify("Rendiconto reimpostato sull'anno corrente.");
            app.reload();
        }
        if theme::bevel_button(ui, "Personalizza...", 112.0).clicked() {
            app.dialog = Some(super::dialogs::Dialog::ReportSetup(
                super::dialogs::ReportSetupForm::new(app),
            ));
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

/// Testo CSV del rendiconto corrente: stessa selezione di voci della pagina,
/// filtro compreso, così foglio e schermo non divergono.
fn report_csv(app: &MoneyApp) -> String {
    let mut out = String::new();
    match app.report_tab {
        ReportTab::Income => {
            if app.report_show_percent {
                out.push_str("Tipo;Voce;Importo;Percentuale\n");
            } else {
                out.push_str("Tipo;Voce;Importo\n");
            }
            if let Some(inc) = &app.income {
                let pct = |amount: Money, total: Money| {
                    if total.is_zero() {
                        String::new()
                    } else {
                        format!("{:.1}", amount.units() / total.units() * 100.0)
                    }
                };
                for r in &inc.income {
                    if !app.report_row_visible(&r.label, &r.detail) {
                        continue;
                    }
                    if app.report_show_percent {
                        out.push_str(&format!(
                            "Entrata;{};{:.2};{}\n",
                            r.label,
                            r.amount.units(),
                            pct(r.amount, inc.total_income)
                        ));
                    } else {
                        out.push_str(&format!("Entrata;{};{:.2}\n", r.label, r.amount.units()));
                    }
                }
                for r in &inc.expenses {
                    if !app.report_row_visible(&r.label, &r.detail) {
                        continue;
                    }
                    if app.report_show_percent {
                        out.push_str(&format!(
                            "Spesa;{};{:.2};{}\n",
                            r.label,
                            r.amount.units(),
                            pct(r.amount, inc.total_expense)
                        ));
                    } else {
                        out.push_str(&format!("Spesa;{};{:.2}\n", r.label, r.amount.units()));
                    }
                }
                out.push_str(&format!("Totale;Entrate;{:.2}\n", inc.total_income.units()));
                out.push_str(&format!("Totale;Spese;{:.2}\n", inc.total_expense.units()));
                out.push_str(&format!("Totale;Risultato;{:.2}\n", inc.net.units()));
            }
        }
        ReportTab::Worth => {
            out.push_str("Conto;Saldo\n");
            for (name, _, bal) in &app.net_worth.accounts {
                out.push_str(&format!("{};{:.2}\n", name, bal.units()));
            }
            out.push_str(&format!("Portafoglio;{:.2}\n", app.net_worth.investments.units()));
            out.push_str(&format!("Patrimonio netto;{:.2}\n", app.net_worth.net.units()));
        }
        ReportTab::Flow => {
            out.push_str("Mese;Entrate;Uscite;Netto\n");
            for m in &app.cashflow {
                out.push_str(&format!(
                    "{};{:.2};{:.2};{:.2}\n",
                    m.month,
                    m.inflow.units(),
                    m.outflow.units(),
                    m.net().units()
                ));
            }
        }
        ReportTab::Tax => {
            out.push_str("Voce;Importo\n");
            if let Some(tax) = &app.tax {
                for r in &tax.rows {
                    out.push_str(&format!("{};{:.2}\n", r.label, r.amount.units()));
                }
            }
        }
    }
    out
}

fn export_current_report(app: &mut MoneyApp) {
    let file = rfd::FileDialog::new()
        .set_title("Esporta rendiconto")
        .set_file_name(format!("rendiconto_{}.csv", app.report_year))
        .add_filter("CSV", &["csv"])
        .save_file();
    let Some(path) = file else { return };
    match std::fs::write(&path, report_csv(app)) {
        Ok(()) => app.notify(format!("Rendiconto esportato in {}", path.display())),
        Err(err) => app.notify(format!("Esportazione non riuscita: {err}")),
    }
}

// --------------------------------------------------------------- STRUMENTI

pub fn tools(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Strumenti",
        "File, valute, impostazioni e manutenzione dell'archivio",
        |_ui| {},
    );

    ui.columns(2, |cols| {
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(&mut cols[0], |ui| {
                ui.label(RichText::new("File di Money").size(13.0).strong().color(NAVY));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Aprire un archivio .mny originale (MSISAM/Jet 4) senza installare \
                         Jet, MDAC o componenti Microsoft.",
                    )
                    .size(11.0)
                    .color(MUTED),
                );
                ui.add_space(6.0);
                if theme::bevel_button(ui, "Apri file .mny...", 180.0).clicked() {
                    action = Some(Action::ImportMny);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Importa operazioni QIF...", 200.0).clicked() {
                    action = Some(Action::ImportQif);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Importa estratto OFX/QFX...", 214.0).clicked() {
                    action = Some(Action::ImportOfx);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Esporta operazioni QIF...", 200.0).clicked() {
                    action = Some(Action::ExportQif);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Esporta operazioni CSV...", 200.0).clicked() {
                    action = Some(Action::ExportCsv);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Backup archivio...", 180.0).clicked() {
                    action = Some(Action::Backup);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Ripristina backup...", 180.0).clicked() {
                    action = Some(Action::Restore);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Ripristina dati originali...", 210.0).clicked() {
                    action = Some(Action::Reset);
                }
                ui.add_space(4.0);
                if theme::bevel_button(ui, "Riconcilia conto...", 180.0).clicked() {
                    action = Some(Action::Reconcile);
                }
                ui.add_space(8.0);
                theme::separator(ui);
                ui.add_space(6.0);
                ui.label(RichText::new("Archivio corrente").size(11.5).strong());
                ui.label(
                    RichText::new(app.db_path.display().to_string())
                        .size(10.0)
                        .color(MUTED),
                );
                ui.label(
                    RichText::new(format!(
                        "{} conti · {} operazioni · {} categorie · {} titoli",
                        app.accounts.len(),
                        app.snapshot.tx_count,
                        app.categories.len(),
                        app.securities.len()
                    ))
                    .size(10.5)
                    .color(MUTED),
                );
            });

        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(&mut cols[1], |ui| {
                ui.label(RichText::new("Convertitore valute").size(13.0).strong().color(NAVY));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.converter_amount)
                            .desired_width(110.0),
                    );
                    egui::ComboBox::from_id_salt("conv_from")
                        .selected_text(currency::code_at(app.converter_from))
                        .width(64.0)
                        .show_ui(ui, |ui| {
                            for (i, c) in currency::CURRENCIES.iter().enumerate() {
                                ui.selectable_value(&mut app.converter_from, i, c.code);
                            }
                        });
                    ui.label("→");
                    egui::ComboBox::from_id_salt("conv_to")
                        .selected_text(currency::code_at(app.converter_to))
                        .width(64.0)
                        .show_ui(ui, |ui| {
                            for (i, c) in currency::CURRENCIES.iter().enumerate() {
                                ui.selectable_value(&mut app.converter_to, i, c.code);
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Tasso valute non euro (per 1 EUR)").size(10.5).color(MUTED));
                    ui.add(egui::TextEdit::singleline(&mut app.converter_rate).desired_width(70.0));
                });
                let amount = parse_amount(&app.converter_amount).unwrap_or_default();
                let manual = parse_decimal(&app.converter_rate).unwrap_or(1.0);
                let from = currency::code_at(app.converter_from);
                let to = currency::code_at(app.converter_to);
                let result = app
                    .db
                    .convert_currency(amount, from, to, manual)
                    .unwrap_or_else(|_| currency::convert(amount, from, to, manual));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{} = {}", currency::format(amount, from), currency::format(result, to)))
                        .size(15.0)
                        .strong()
                        .color(NAVY),
                );
                let historical = app.db.historical_rate(from).ok().flatten();
                if let Some(note) = currency::rate_note(from, historical) {
                    ui.label(RichText::new(note).size(10.0).color(MUTED));
                }
                ui.add_space(10.0);
                theme::separator(ui);
                ui.add_space(8.0);
                ui.label(RichText::new("Impostazioni").size(13.0).strong().color(NAVY));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Valuta di visualizzazione").size(11.0).color(MUTED));
                    let mut cur = app.settings_currency.clone();
                    egui::ComboBox::from_id_salt("base_currency")
                        .selected_text(cur.clone())
                        .width(80.0)
                        .show_ui(ui, |ui| {
                            for c in ["ITL", "EUR", "USD"] {
                                ui.selectable_value(&mut cur, c.to_string(), c);
                            }
                        });
                    if cur != app.settings_currency {
                        app.settings_currency = cur.clone();
                        let _ = app.db.set_setting("base_currency", &cur);
                        app.reload();
                    }
                });
                ui.add_space(6.0);
                if theme::bevel_button(ui, "Informazioni su Money...", 190.0).clicked() {
                    app.dialog = Some(Dialog::About);
                }
            });
    });

    ui.add_space(8.0);
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.label(RichText::new("Compatibilità").size(12.5).strong().color(NAVY));
            ui.label(
                RichText::new(
                    "Questa applicazione non richiede Internet Explorer, MFC42, MSJET35/MSJET40, \
                     MDAC, DAO, Visual Basic 6 né runtime VC++ legacy. L'eseguibile è un binario \
                     Rust x64 autonomo; il database è SQLite incorporato e i file .mny vengono \
                     decodificati direttamente in memoria.",
                )
                .size(11.0)
                .color(MUTED),
            );
        });

    action
}

// ------------------------------------------------------------------ GUIDA

pub fn help(app: &mut MoneyApp, ui: &mut Ui) -> Option<Action> {
    theme::page_header(
        ui,
        app.page.area(),
        "Guida in linea",
        "144 argomenti originali disponibili offline, senza Internet Explorer",
        |ui| {
            if theme::bevel_button(ui, "Informazioni...", 120.0).clicked() {
                app.dialog = Some(Dialog::About);
            }
        },
    );

    let topics = crate::help::TOPICS;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Cerca:").size(11.5).color(MUTED));
        ui.add(
            egui::TextEdit::singleline(&mut app.help_search)
                .hint_text("parola chiave, es. fattura")
                .desired_width(260.0),
        );
        if theme::bevel_button(ui, "Azzera", 70.0).clicked() {
            app.help_search.clear();
        }
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{} argomenti · F1 per la guida", topics.len()))
                    .size(10.5)
                    .color(MUTED),
            );
        });
    });
    ui.add_space(6.0);

    let query = app.help_search.trim().to_lowercase();
    let filtered: Vec<usize> = topics
        .iter()
        .enumerate()
        .filter(|(_, (title, body))| {
            query.is_empty()
                || title.to_lowercase().contains(&query)
                || body.to_lowercase().contains(&query)
        })
        .map(|(i, _)| i)
        .collect();
    if !filtered.contains(&app.help_topic) {
        if let Some(first) = filtered.first() {
            app.help_topic = *first;
        }
    }

    ui.columns(2, |cols| {
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(6, 6))
            .show(&mut cols[0], |ui| {
                ui.label(RichText::new("Argomenti").size(12.5).strong().color(NAVY));
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_salt("help_list")
                    .max_height(430.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if filtered.is_empty() {
                            ui.label(
                                RichText::new("Nessun argomento corrisponde alla ricerca.")
                                    .size(11.0)
                                    .color(MUTED),
                            );
                        }
                        for i in &filtered {
                            let selected = app.help_topic == *i;
                            if ui
                                .selectable_label(
                                    selected,
                                    RichText::new(topics[*i].0).size(11.5),
                                )
                                .clicked()
                            {
                                app.help_topic = *i;
                            }
                        }
                    });
            });

        let idx = app.help_topic.min(topics.len().saturating_sub(1));
        let (title, body) = topics[idx];
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(18, 14))
            .show(&mut cols[1], |ui| {
                ui.label(RichText::new(title).size(17.0).strong().color(NAVY));
                ui.add_space(4.0);
                theme::separator(ui);
                ui.add_space(8.0);
                egui::ScrollArea::vertical()
                    .id_salt("help_body")
                    .max_height(400.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for paragraph in body.split("

") {
                            ui.label(RichText::new(paragraph).size(12.0).color(TEXT));
                            ui.add_space(8.0);
                        }
                        ui.add_space(6.0);
                        theme::separator(ui);
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "Microsoft Money 2000 — {}  ·  archivio: {}",
                                crate::VERSION,
                                app.db_path.display()
                            ))
                            .size(10.0)
                            .color(MUTED),
                        );
                    });
            });
    });
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avanzamento_scadenze_rispetta_ricorrenza() {
        use crate::schedule::{Schedule, Unit};
        let d = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let next = |unit| Schedule::new(unit, 1, 31).next(d);
        assert_eq!(next(Unit::Weekly), NaiveDate::from_ymd_opt(2026, 2, 7));
        // Fine mese: il giorno viene riportato all'ultimo valido del mese.
        assert_eq!(next(Unit::Monthly), NaiveDate::from_ymd_opt(2026, 2, 28));
        assert_eq!(next(Unit::Quarterly), NaiveDate::from_ymd_opt(2026, 4, 30));
        assert_eq!(next(Unit::Yearly), NaiveDate::from_ymd_opt(2027, 1, 31));
        assert_eq!(next(Unit::Once), None);
    }

    #[test]
    fn csv_del_rendiconto_rispetta_il_filtro() {
        let mut app = crate::ui::app::headless_app();
        app.report_tab = ReportTab::Income;
        let inc = app.income.clone().expect("conto economico");
        let target = inc
            .expenses
            .first()
            .map(|r| r.label.clone())
            .expect("nessuna spesa nel seed");
        let other = inc
            .expenses
            .iter()
            .find(|r| r.label != target)
            .map(|r| r.label.clone())
            .expect("serve almeno un'altra voce");
        app.report_filter = target.clone();
        let csv = report_csv(&app);
        assert!(csv.contains(&format!("Spesa;{target};")), "manca la voce filtrata");
        assert!(
            !csv.contains(&format!("Spesa;{other};")),
            "voce fuori filtro esportata: {other}"
        );
        assert!(csv.contains("Totale;Spese;"), "mancano i totali completi");
    }
}
