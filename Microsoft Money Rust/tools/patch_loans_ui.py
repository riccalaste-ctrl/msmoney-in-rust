# -*- coding: utf-8 -*-
import io

p = 'src/ui/views_more.rs'
s = io.open(p, encoding='utf-8', newline='').read()

anchor = '''    egui::Frame::NONE
        .fill(PANEL)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(2, 2))
        .show(ui, |ui| {
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(39.1))'''

insert = '''    if !rows.is_empty() {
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
                if ui
                    .checkbox(
                        &mut app.loan_reduce_payment,
                        RichText::new("riduci la rata").size(10.5),
                    )
                    .clicked()
                {
                    // una sola modalità alla volta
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
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::exact(39.1))'''

assert s.count(anchor) == 1
s = s.replace(anchor, insert, 1)

# Totali sotto la tabella
anchor2 = '''                        row.col(|ui| right_label(ui, &app.fmt(r.balance), MUTED, false));
                    });
                });
        });

    action
}

// -------------------------------------------------------------- RENDICONTI'''
insert2 = '''                        row.col(|ui| right_label(ui, &app.fmt(r.balance), MUTED, false));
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
    let plot = rect.shrink2(egui::vec2(38.0, 14.0));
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
            app.fmt(Money::from_cents((max * k as f64 / 4.0) as i64)),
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

// -------------------------------------------------------------- RENDICONTI'''
assert s.count(anchor2) == 1
s = s.replace(anchor2, insert2, 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('prestiti: grafico, estinzione e totali aggiunti')
