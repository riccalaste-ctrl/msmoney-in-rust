//! ui/views_finance.rs — pagine Investimenti e Fatture/IVA.

use eframe::egui::{self, Align, RichText};
use egui_extras::{Column, TableBuilder};

use crate::engine::investments;
use crate::engine::invoices as vat;
use crate::model::*;
use crate::money::Money;

use super::app::{Action, MoneyApp};
use super::dialogs::{Dialog, InvoiceForm, PartyForm};
use super::theme::{self, *};

fn header_label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(10.5).strong().color(TEXT));
}

fn right_label(ui: &mut egui::Ui, text: &str, color: egui::Color32, strong: bool) {
    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
        let mut t = RichText::new(text).size(11.0).color(color);
        if strong {
            t = t.strong();
        }
        ui.label(t);
    });
}

fn security_symbol(app: &MoneyApp, id: i64) -> String {
    app.securities
        .iter()
        .find(|s| s.id == id)
        .map(|s| s.symbol.clone())
        .unwrap_or_else(|| format!("#{id}"))
}

fn security_name(app: &MoneyApp, id: i64) -> String {
    app.securities
        .iter()
        .find(|s| s.id == id)
        .map(|s| s.name.clone())
        .unwrap_or_default()
}

/// Fetta del grafico di allocazione del portafoglio.
struct AllocSlice {
    label: String,
    value: Money,
    color: egui::Color32,
}

fn add_allocation(groups: &mut Vec<(String, Money)>, label: &str, value: Money) {
    if value.cents() <= 0 {
        return;
    }
    if let Some(group) = groups.iter_mut().find(|(name, _)| name == label) {
        group.1 += value;
    } else {
        groups.push((label.to_string(), value));
    }
}

/// Raggruppa il valore di mercato per classe di attività e aggiunge la
/// liquidità dei conti investimento, come la torta "Allocazione investimenti".
fn investment_allocation(
    app: &MoneyApp,
    positions: &[investments::Position],
) -> (Vec<AllocSlice>, Money) {
    let mut groups: Vec<(String, Money)> = Vec::new();
    for p in positions {
        let name = security_name(app, p.security_id).to_lowercase();
        let label = if name.contains("fondo") {
            "Fondi comuni"
        } else {
            "Titoli azionari"
        };
        let price = app
            .securities
            .iter()
            .find(|s| s.id == p.security_id)
            .map(|s| s.price)
            .unwrap_or_default();
        add_allocation(&mut groups, label, price.value(p.shares));
    }
    let cash: Money = app
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Investment)
        .map(|a| app.db.balance(a.id).unwrap_or_default())
        .filter(|m| m.cents() > 0)
        .sum();
    add_allocation(&mut groups, "Liquidità", cash);

    let colors = [
        egui::Color32::from_rgb(0xE0, 0xB0, 0x40),
        egui::Color32::from_rgb(0x4A, 0x86, 0xC8),
        egui::Color32::from_rgb(0x7A, 0xA0, 0x60),
        egui::Color32::from_rgb(0x9A, 0x5A, 0x6A),
    ];
    let slices: Vec<AllocSlice> = groups
        .into_iter()
        .enumerate()
        .map(|(i, (label, value))| AllocSlice {
            label,
            value,
            color: colors[i % colors.len()],
        })
        .collect();
    let total: Money = slices.iter().map(|s| s.value).sum();
    (slices, total)
}

fn draw_pie(ui: &mut egui::Ui, slices: &[AllocSlice], size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let center = rect.center();
    let radius = size * 0.46;
    let total: f64 = slices.iter().map(|s| s.value.units().abs()).sum();
    if total <= 0.0 {
        ui.painter().circle_stroke(
            center,
            radius,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xA0, 0xA0, 0xA0)),
        );
        return;
    }
    let painter = ui.painter();
    let mut start = -std::f32::consts::FRAC_PI_2;
    for slice in slices {
        let fraction = (slice.value.units().abs() / total) as f32;
        let end = start + fraction * std::f32::consts::TAU;
        let segments = ((fraction * 72.0).ceil() as usize).max(2);
        for i in 0..segments {
            let a0 = start + (end - start) * (i as f32 / segments as f32);
            let a1 = start + (end - start) * ((i + 1) as f32 / segments as f32);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center,
                    egui::pos2(center.x + radius * a0.cos(), center.y + radius * a0.sin()),
                    egui::pos2(center.x + radius * a1.cos(), center.y + radius * a1.sin()),
                ],
                slice.color,
                egui::Stroke::NONE,
            ));
        }
        start = end;
    }
    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x70, 0x70, 0x70)),
    );
}

/// Suggerimenti dinamici mostrati nel riquadro "Consigli di Money".
fn investment_tips(
    app: &MoneyApp,
    positions: &[investments::Position],
    market: Money,
    cash: Money,
) -> Vec<(String, String)> {
    let mut tips: Vec<(String, String)> = Vec::new();
    let missing_price = positions
        .iter()
        .filter(|p| {
            app.securities
                .iter()
                .find(|s| s.id == p.security_id)
                .map(|s| s.price.is_zero())
                .unwrap_or(true)
        })
        .count();
    if missing_price > 0 {
        tips.push((
            "Aggiornare il valore dell'investimento".into(),
            format!(
                "{} titoli non hanno un prezzo: il valore di mercato e la plusvalenza non sono aggiornati.",
                missing_price
            ),
        ));
    }
    let total = market + cash;
    if let Some(worst) = positions.iter().max_by_key(|p| {
        app.securities
            .iter()
            .find(|s| s.id == p.security_id)
            .map(|s| s.price.value(p.shares).cents())
            .unwrap_or(0)
            .abs()
    }) {
        let value = app
            .securities
            .iter()
            .find(|s| s.id == worst.security_id)
            .map(|s| s.price.value(worst.shares))
            .unwrap_or_default();
        if total.cents() > 0 && value.units() / total.units() > 0.4 {
            tips.push((
                "Posizione concentrata".into(),
                format!(
                    "{} vale il {:.0}% del portafoglio: valutare una diversificazione.",
                    security_name(app, worst.security_id),
                    value.units() / total.units() * 100.0
                ),
            ));
        }
    }
    if !cash.is_zero() && total.cents() > 0 && cash.units() / total.units() > 0.2 {
        tips.push((
            "Liquidità da investire".into(),
            "Una parte rilevante del portafoglio è liquida: valutare un impiego o un piano di accumulo."
                .into(),
        ));
    }
    if app.invest_book.gains.is_empty() {
        tips.push((
            "Creazione di un piano finanziario".into(),
            "All'inizio di un nuovo anno è consigliabile definire obiettivi e risparmio previsto nel Budget."
                .into(),
        ));
    }
    tips.truncate(4);
    tips
}

// ------------------------------------------------------------ INVESTIMENTI

pub fn investments(app: &mut MoneyApp, ui: &mut egui::Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Investimenti",
        "Acquisti, vendite, frazionamenti e plusvalenze calcolate a lotti FIFO",
        |ui| {
            if theme::bevel_button(ui, "Nuovo titolo", 104.0).clicked() {
                action = Some(Action::NewSecurity);
            }
            if theme::bevel_button(ui, "Frazionamento", 112.0).clicked() {
                action = Some(Action::NewInvestment(1));
            }
            if theme::bevel_button(ui, "Rettifica", 82.0).clicked() {
                action = Some(Action::NewInvestment(2));
            }
            if theme::bevel_button(ui, "Acquisto / vendita", 130.0).clicked() {
                action = Some(Action::NewInvestment(0));
            }
        },
    );

    let positions: Vec<investments::Position> = app
        .invest_book
        .positions
        .iter()
        .filter(|p| p.shares.abs() > 1e-9 || !p.cost_basis.is_zero())
        .cloned()
        .collect();

    let market: Money = positions
        .iter()
        .map(|p| {
            app.securities
                .iter()
                .find(|s| s.id == p.security_id)
                .map(|s| s.price)
                .unwrap_or_default()
                .value(p.shares)
        })
        .sum();
    let cost: Money = positions.iter().map(|p| p.cost_basis).sum();
    let unrealized = market - cost;
    let realized = app.invest_book.realized_total();

    ui.horizontal(|ui| {
        let w = (ui.available_width() - 18.0) / 3.0;
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(ui, "Valore di mercato", &app.fmt(market), "quote × ultimo prezzo", NAVY);
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                "Guadagno non realizzato",
                &app.fmt(unrealized),
                &format!(
                    "{:+.2}%",
                    if cost.is_zero() { 0.0 } else { unrealized.units() / cost.units() * 100.0 }
                ),
                if unrealized.cents() >= 0 { GREEN } else { RED },
            );
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                "Plusvalenze realizzate",
                &app.fmt(realized),
                "vendite al netto del costo FIFO",
                if realized.cents() >= 0 { GREEN } else { RED },
            );
        });
    });
    ui.add_space(8.0);

    let cash: Money = app
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Investment)
        .map(|a| app.db.balance(a.id).unwrap_or_default())
        .filter(|m| m.cents() > 0)
        .sum();
    let (allocation, allocation_total) = investment_allocation(app, &positions);

    ui.columns(2, |cols| {
        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(&mut cols[0], |ui| {
                ui.label(
                    RichText::new("Allocazione investimenti")
                        .size(12.5)
                        .strong()
                        .color(NAVY),
                );
                ui.add_space(4.0);
                if allocation_total.is_zero() {
                    ui.label(
                        RichText::new("Nessuna allocazione disponibile.")
                            .size(10.5)
                            .color(MUTED),
                    );
                } else {
                    ui.horizontal(|ui| {
                        draw_pie(ui, &allocation, 116.0);
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            for slice in &allocation {
                                let pct = slice.value.units() / allocation_total.units() * 100.0;
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::vec2(10.0, 10.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(rect, 0, slice.color);
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(format!(
                                            "{}  {:.1}%",
                                            slice.label, pct
                                        ))
                                        .size(10.5)
                                        .color(TEXT),
                                    );
                                });
                                ui.label(
                                    RichText::new(app.fmt(slice.value))
                                        .size(9.5)
                                        .color(MUTED),
                                );
                                ui.add_space(2.0);
                            }
                        });
                    });
                }
            });

        egui::Frame::NONE
            .fill(PANEL)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(&mut cols[1], |ui| {
                if super::icons::banner(ui, "tips", 22.0).is_none() {
                    ui.label(
                        RichText::new("Consigli di Money")
                            .size(12.5)
                            .strong()
                            .color(NAVY),
                    );
                }
                ui.add_space(4.0);
                // "Personalizza i Consigli di Money" può spegnere il riquadro.
                let tips = if app.advice.portfolio {
                    investment_tips(app, &positions, market, cash)
                } else {
                    Vec::new()
                };
                if tips.is_empty() {
                    ui.label(
                        RichText::new(
                            "Portafoglio aggiornato: nessun avviso al momento.",
                        )
                        .size(10.5)
                        .color(GREEN),
                    );
                }
                for (title, body) in tips {
                    ui.label(
                        RichText::new(title)
                            .size(11.0)
                            .strong()
                            .color(NAVY_LIGHT),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(body).size(10.0).color(TEXT),
                        )
                        .wrap(),
                    );
                    ui.add_space(4.0);
                }
            });
    });
    ui.add_space(10.0);

    ui.label(RichText::new("Posizioni").size(13.0).strong().color(NAVY));
    ui.add_space(3.0);
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(110.5))
                .column(Column::exact(61.2))
                .column(Column::remainder().at_least(120.0))
                .column(Column::exact(69.7))
                .column(Column::exact(78.2))
                .column(Column::exact(88.4))
                .column(Column::exact(88.4))
                .column(Column::exact(85.0))
                .header(22.0, |mut header| {
                    for label in ["Conto", "Simbolo", "Titolo", "Quote", "Prezzo", "Valore", "Costo", "Guadagno"] {
                        header.col(|ui| header_label(ui, label));
                    }
                })
                .body(|mut body| {
                    if positions.is_empty() {
                        body.row(28.0, |mut row| {
                            row.col(|ui| {
                                ui.label(
                                    RichText::new("Nessuna posizione: registrare un acquisto con il pulsante in alto.")
                                        .size(11.0)
                                        .color(MUTED),
                                );
                            });
                        });
                    }
                    for p in &positions {
                        let price = app
                            .securities
                            .iter()
                            .find(|s| s.id == p.security_id)
                            .map(|s| s.price)
                            .unwrap_or_default();
                        let value = price.value(p.shares);
                        let gain = value - p.cost_basis;
                        body.row(21.0, |mut row| {
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(app.account_name(p.account_id)).size(11.0)).truncate());
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(security_symbol(app, p.security_id)).size(11.0).strong());
                            });
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(security_name(app, p.security_id)).size(11.0).color(MUTED)).truncate());
                            });
                            row.col(|ui| right_label(ui, &format!("{:.4}", p.shares), TEXT, false));
                            row.col(|ui| right_label(ui, &app.fmt(price.money()), TEXT, false));
                            row.col(|ui| right_label(ui, &app.fmt(value), TEXT, false));
                            row.col(|ui| right_label(ui, &app.fmt(p.cost_basis), MUTED, false));
                            row.col(|ui| right_label(ui, &app.fmt(gain), if gain.cents() >= 0 { GREEN } else { RED }, true));
                        });
                    }
                });
        });

    ui.add_space(10.0);
    ui.label(RichText::new("Plusvalenze e minusvalenze realizzate").size(13.0).strong().color(NAVY));
    ui.label(
        RichText::new("Le vendite consumano i lotti più antichi (FIFO); il costo residuo resta nella posizione.")
            .size(10.5)
            .color(MUTED),
    );
    ui.add_space(3.0);
    let mut gains = app.invest_book.gains.clone();
    gains.sort_by(|a, b| b.date.cmp(&a.date).then(b.account_id.cmp(&a.account_id)));
    gains.truncate(40);
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(73.1))
                .column(Column::exact(119.0))
                .column(Column::exact(61.2))
                .column(Column::exact(73.1))
                .column(Column::remainder().at_least(100.0))
                .column(Column::exact(93.5))
                .column(Column::exact(93.5))
                .column(Column::exact(93.5))
                .header(22.0, |mut header| {
                    for label in ["Data", "Conto", "Simbolo", "Quote", "Titolo", "Incasso", "Costo", "Risultato"] {
                        header.col(|ui| header_label(ui, label));
                    }
                })
                .body(|mut body| {
                    if gains.is_empty() {
                        body.row(26.0, |mut row| {
                            row.col(|ui| {
                                ui.label(RichText::new("Nessuna vendita registrata.").size(11.0).color(MUTED));
                            });
                        });
                    }
                    for g in &gains {
                        let gain = g.gain();
                        body.row(21.0, |mut row| {
                            row.col(|ui| {
                                ui.label(RichText::new(g.date.format("%d/%m/%Y").to_string()).size(11.0));
                            });
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(app.account_name(g.account_id)).size(11.0).color(MUTED)).truncate());
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(security_symbol(app, g.security_id)).size(11.0).strong());
                            });
                            row.col(|ui| right_label(ui, &format!("{:.4}", g.shares), TEXT, false));
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(security_name(app, g.security_id)).size(11.0).color(MUTED)).truncate());
                            });
                            row.col(|ui| right_label(ui, &app.fmt(g.proceeds), TEXT, false));
                            row.col(|ui| right_label(ui, &app.fmt(g.cost), MUTED, false));
                            row.col(|ui| right_label(ui, &app.fmt(gain), if gain.cents() >= 0 { GREEN } else { RED }, true));
                        });
                    }
                });
        });

    ui.add_space(10.0);
    ui.label(RichText::new("Registro movimenti").size(13.0).strong().color(NAVY));
    ui.label(
        RichText::new("Ogni acquisto e vendita genera anche l'operazione nel registro del conto; l'eliminazione rimuove entrambe.")
            .size(10.5)
            .color(MUTED),
    );
    ui.add_space(3.0);
    let movements = app.db.investment_transactions(None).unwrap_or_default();
    let mut delete_movement = None;
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(73.1))
                .column(Column::exact(95.2))
                .column(Column::exact(61.2))
                .column(Column::remainder().at_least(110.0))
                .column(Column::exact(66.3))
                .column(Column::exact(81.6))
                .column(Column::exact(93.5))
                .column(Column::exact(44.2))
                .header(22.0, |mut header| {
                    for label in ["Data", "Tipo", "Simbolo", "Titolo", "Quote", "Prezzo", "Importo", ""] {
                        header.col(|ui| header_label(ui, label));
                    }
                })
                .body(|mut body| {
                    if movements.is_empty() {
                        body.row(26.0, |mut row| {
                            row.col(|ui| {
                                ui.label(RichText::new("Nessun movimento registrato.").size(11.0).color(MUTED));
                            });
                        });
                    }
                    for m in movements.iter().rev().take(60) {
                        body.row(21.0, |mut row| {
                            row.col(|ui| {
                                ui.label(RichText::new(m.date.format("%d/%m/%Y").to_string()).size(11.0));
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(m.kind.label()).size(11.0).color(MUTED));
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(security_symbol(app, m.security_id)).size(11.0).strong());
                            });
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(security_name(app, m.security_id)).size(11.0).color(MUTED)).truncate());
                            });
                            row.col(|ui| right_label(ui, &format!("{:.4}", m.shares), TEXT, false));
                            row.col(|ui| {
                                let price = format!("{:.3}", m.price.units()).replace('.', ",");
                                let shown = match app.settings_currency.as_str() {
                                    "EUR" => format!("{price} €"),
                                    "ITL" | "LIT" => format!("{price} Lit"),
                                    currency => format!("{currency} {price}"),
                                };
                                right_label(ui, &shown, TEXT, false);
                            });
                            row.col(|ui| right_label(ui, &app.fmt(m.amount), if m.amount.cents() >= 0 { GREEN } else { TEXT }, false));
                            row.col(|ui| {
                                if ui.small_button("✕").on_hover_text("Elimina movimento").clicked() {
                                    delete_movement = Some(m.id);
                                }
                            });
                        });
                    }
                });
        });
    if let Some(id) = delete_movement {
        app.dialog = Some(Dialog::Confirm {
            message: "Eliminare il movimento e l'operazione di registro collegata?".into(),
            action: super::dialogs::ConfirmAction::DeleteInvestment(id),
        });
    }

    action
}

// -------------------------------------------------------------- FATTURE

pub fn invoices(app: &mut MoneyApp, ui: &mut egui::Ui) -> Option<Action> {
    let mut action = None;
    theme::page_header(
        ui,
        app.page.area(),
        "Fatture e IVA",
        "Ciclo attivo e passivo, rubrica clienti, registro IVA e liquidazione mensile",
        |ui| {
            if theme::bevel_button(ui, "Nuovo soggetto", 112.0).clicked() {
                action = Some(Action::NewParty);
            }
            if theme::bevel_button(ui, "Nota di credito", 118.0).clicked() {
                action = Some(Action::NewInvoice(2));
            }
            if theme::bevel_button(ui, "Nuova fattura", 112.0).clicked() {
                action = Some(Action::NewInvoice(0));
            }
        },
    );

    ui.horizontal(|ui| {
        for (i, label) in ["Fatture", "Clienti e fornitori", "Registro IVA"].iter().enumerate() {
            let selected = app.invoice_tab == i;
            if theme::tab_button(ui, label, selected).clicked() {
                app.invoice_tab = i;
            }
            ui.add_space(2.0);
        }
    });
    theme::separator(ui);
    ui.add_space(6.0);

    match app.invoice_tab {
        1 => party_list(app, ui),
        2 => vat_register(app, ui),
        _ => invoice_list(app, ui),
    }
    action
}

fn invoice_list(app: &mut MoneyApp, ui: &mut egui::Ui) {
    let invoices = app.invoices.clone();
    let mut edit = None;
    let mut delete = None;
    let mut toggle_paid = None;
    let mut print = None;

    // Le note di credito entrano con il segno negativo: il fatturato mostrato
    // è quello netto, come nella liquidazione IVA.
    let sales: Money = invoices
        .iter()
        .filter(|i| i.kind.is_sale())
        .map(|i| vat::signed_totals(i).total)
        .sum();
    let purchases: Money = invoices
        .iter()
        .filter(|i| !i.kind.is_sale())
        .map(|i| vat::signed_totals(i).total)
        .sum();
    let open: Money = invoices
        .iter()
        .filter(|i| !i.paid)
        .map(|i| vat::signed_totals(i).total)
        .sum();
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 18.0) / 3.0;
        ui.allocate_ui(egui::vec2(w, 62.0), |ui| {
            theme::stat_card(ui, "Fatturato emesso", &app.fmt(sales), "documenti di vendita", NAVY);
        });
        ui.allocate_ui(egui::vec2(w, 62.0), |ui| {
            theme::stat_card(ui, "Acquisti registrati", &app.fmt(purchases), "documenti ricevuti", MUTED);
        });
        ui.allocate_ui(egui::vec2(w, 62.0), |ui| {
            theme::stat_card(ui, "Da incassare / pagare", &app.fmt(open), "fatture non saldate", if open.is_zero() { GREEN } else { RED });
        });
    });
    ui.add_space(8.0);

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(59.5))
                .column(Column::exact(54.4))
                .column(Column::exact(66.3))
                .column(Column::remainder().at_least(130.0))
                .column(Column::exact(81.6))
                .column(Column::exact(69.7))
                .column(Column::exact(81.6))
                .column(Column::exact(61.2))
                .column(Column::exact(81.6))
                .header(22.0, |mut header| {
                    for label in ["Numero", "Tipo", "Data", "Cliente / fornitore", "Imponibile", "IVA", "Totale", "Stato", "Azioni"] {
                        header.col(|ui| header_label(ui, label));
                    }
                })
                .body(|mut body| {
                    for inv in &invoices {
                        let t = vat::signed_totals(inv);
                        body.row(22.0, |mut row| {
                            row.col(|ui| {
                                ui.label(RichText::new(&inv.number).size(11.0).strong());
                            });
                            row.col(|ui| {
                                ui.label(
                                    RichText::new(inv.kind.short_label())
                                        .size(10.5)
                                        .color(if inv.kind.is_credit() { RED } else { MUTED }),
                                );
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(inv.date.format("%d/%m/%Y").to_string()).size(11.0));
                            });
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(app.party_name(inv.party_id)).size(11.0)).truncate());
                            });
                            row.col(|ui| right_label(ui, &app.fmt(t.taxable), TEXT, false));
                            row.col(|ui| right_label(ui, &app.fmt(t.vat), MUTED, false));
                            row.col(|ui| {
                                right_label(
                                    ui,
                                    &app.fmt(t.total),
                                    if inv.kind.is_credit() { RED } else { TEXT },
                                    true,
                                )
                            });
                            row.col(|ui| {
                                theme::badge(ui, if inv.paid { "Saldata" } else { "Aperta" }, if inv.paid { GREEN } else { RED });
                            });
                            row.col(|ui| {
                                if ui.small_button("✎").on_hover_text("Modifica fattura").clicked() {
                                    edit = Some(inv.id);
                                }
                                if ui.small_button("€").on_hover_text("Segna saldata / riaperta").clicked() {
                                    toggle_paid = Some((inv.id, !inv.paid));
                                }
                                if ui.small_button("PDF").on_hover_text("Stampa fattura in PDF").clicked() {
                                    print = Some(inv.id);
                                }
                                if ui.small_button("✕").on_hover_text("Elimina fattura").clicked() {
                                    delete = Some(inv.id);
                                }
                            });
                        });
                    }
                });
        });

    if invoices.is_empty() {
        ui.add_space(6.0);
        ui.label(
            RichText::new("Nessuna fattura: creare un documento con il pulsante in alto.")
                .size(11.0)
                .color(MUTED),
        );
    }

    if let Some(id) = edit {
        if let Some(inv) = invoices.iter().find(|i| i.id == id) {
            app.dialog = Some(Dialog::Invoice(InvoiceForm::from_invoice(inv)));
        }
    }
    if let Some((id, paid)) = toggle_paid {
        if let Err(err) = app.db.set_invoice_paid(id, paid) {
            app.notify(format!("Aggiornamento non riuscito: {err}"));
        } else {
            app.reload();
            app.notify(if paid { "Fattura segnata come saldata." } else { "Fattura riaperta." });
        }
    }
    if let Some(id) = print {
        if let Err(err) = app.print_invoice(id) {
            app.notify(format!("Stampa non riuscita: {err}"));
        }
    }
    if let Some(id) = delete {
        app.dialog = Some(Dialog::Confirm {
            message: "Eliminare la fattura e le sue righe?".into(),
            action: super::dialogs::ConfirmAction::DeleteInvoice(id),
        });
    }
}

fn party_list(app: &mut MoneyApp, ui: &mut egui::Ui) {
    let parties = app.parties.clone();
    let mut edit = None;
    let mut delete = None;
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            theme::table_header_band(ui, 22.0);
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::remainder().at_least(150.0))
                .column(Column::exact(102.0))
                .column(Column::exact(102.0))
                .column(Column::exact(136.0))
                .column(Column::exact(64.6))
                .column(Column::exact(59.5))
                .header(22.0, |mut header| {
                    for label in ["Nome", "Partita IVA", "Codice fiscale", "Email", "Tipo", "Azioni"] {
                        header.col(|ui| header_label(ui, label));
                    }
                })
                .body(|mut body| {
                    if parties.is_empty() {
                        body.row(26.0, |mut row| {
                            row.col(|ui| {
                                ui.label(RichText::new("Rubrica vuota: aggiungere un cliente o un fornitore.").size(11.0).color(MUTED));
                            });
                        });
                    }
                    for p in &parties {
                        body.row(22.0, |mut row| {
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(&p.name).size(11.0)).truncate());
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(&p.vat_number).size(11.0));
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(&p.tax_code).size(11.0));
                            });
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(&p.email).size(11.0).color(MUTED)).truncate());
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(if p.supplier { "Fornitore" } else { "Cliente" }).size(10.5).color(MUTED));
                            });
                            row.col(|ui| {
                                if ui.small_button("✎").clicked() {
                                    edit = Some(p.clone());
                                }
                                if ui.small_button("✕").clicked() {
                                    delete = Some(p.id);
                                }
                            });
                        });
                    }
                });
        });
    if let Some(p) = edit {
        app.dialog = Some(Dialog::Party(PartyForm::from_party(&p)));
    }
    if let Some(id) = delete {
        app.dialog = Some(Dialog::Confirm {
            message: "Eliminare il soggetto dalla rubrica?".into(),
            action: super::dialogs::ConfirmAction::DeleteParty(id),
        });
    }
}

fn vat_register(app: &mut MoneyApp, ui: &mut egui::Ui) {
    let month = app.vat_month.clone();
    ui.horizontal(|ui| {
        if ui.small_button("◀").clicked() {
            app.vat_month = shift_month(&month, -1);
        }
        ui.label(RichText::new(month_name(&app.vat_month)).size(13.0).strong().color(NAVY));
        if ui.small_button("▶").clicked() {
            app.vat_month = shift_month(&month, 1);
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new("Liquidazione mensile: IVA a debito meno IVA a credito e credito precedente.")
                .size(10.5)
                .color(MUTED),
        );
    });
    ui.add_space(6.0);

    let year: i32 = app.vat_month.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
    let m: u32 = app.vat_month.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    let previous = shift_month(&app.vat_month, -1);
    let credit_previous = app
        .db
        .setting(&format!("vat_credit_{previous}"))
        .and_then(|v| v.parse::<i64>().ok())
        .map(Money::from_cents)
        .unwrap_or(Money::ZERO);
    let period = vat::vat_period(&app.invoices, year, m, credit_previous);

    ui.horizontal(|ui| {
        let w = (ui.available_width() - 18.0) / 3.0;
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(ui, "IVA a debito", &app.fmt(period.sales_vat), "vendite", NAVY);
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(ui, "IVA a credito", &app.fmt(period.purchases_vat), "acquisti", MUTED);
        });
        ui.allocate_ui(egui::vec2(w, 64.0), |ui| {
            theme::stat_card(
                ui,
                if period.payable.is_zero() { "Credito riportato" } else { "IVA da versare" },
                &app.fmt(if period.payable.is_zero() { period.credit_forward } else { period.payable }),
                &format!("credito precedente {}", app.fmt(period.credit_previous)),
                if period.payable.is_zero() { GREEN } else { RED },
            );
        });
    });
    ui.add_space(8.0);

    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            egui::Grid::new("vat_summary")
                .num_columns(2)
                .spacing([18.0, 6.0])
                .show(ui, |ui| {
                    for (label, value) in [
                        ("Imponibile vendite", period.sales_taxable),
                        ("IVA vendite", period.sales_vat),
                        ("Imponibile acquisti", period.purchases_taxable),
                        ("IVA acquisti", period.purchases_vat),
                        ("Credito periodo precedente", period.credit_previous),
                        ("Saldo a debito", period.balance),
                        ("IVA da versare", period.payable),
                        ("Credito da riportare", period.credit_forward),
                    ] {
                        ui.label(RichText::new(label).size(11.5).color(MUTED));
                        right_label(ui, &app.fmt(value), TEXT, true);
                        ui.end_row();
                    }
                });
        });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if theme::bevel_button(ui, "Chiudi liquidazione", 150.0).clicked() {
            if let Err(err) = app
                .db
                .set_setting(&format!("vat_credit_{}", app.vat_month), &period.credit_forward.cents().to_string())
            {
                app.notify(format!("Salvataggio non riuscito: {err}"));
            } else {
                app.notify(format!(
                    "Liquidazione {} chiusa: credito riportato {}.",
                    month_name(&app.vat_month),
                    app.fmt(period.credit_forward)
                ));
            }
        }
        if theme::bevel_button(ui, "Stampa registro IVA", 168.0).clicked() {
            if let Err(err) = app.print_vat_register(&app.vat_month.clone()) {
                app.notify(format!("Stampa non riuscita: {err}"));
            }
        }
        if theme::bevel_button(ui, "Nuova fattura di acquisto", 190.0).clicked() {
            app.dialog = Some(Dialog::Invoice(InvoiceForm::new(
                1,
                app.parties.iter().find(|p| p.supplier).map(|p| p.id),
                &app.parties,
            )));
        }
    });
}
