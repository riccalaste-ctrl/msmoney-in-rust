# -*- coding: utf-8 -*-
import io

p = 'src/ui/dialogs.rs'
s = io.open(p, encoding='utf-8', newline='').read()

anchor = '''pub enum Dialog {
    Transaction(TxForm),'''
forms = '''/// Riga in modifica nel dialogo di frazionamento.
pub struct SplitDraft {
    pub category_id: Option<i64>,
    pub amount: String,
    pub memo: String,
}

/// Frazionamento di un'operazione: più categorie per lo stesso movimento.
pub struct SplitForm {
    pub tx_id: i64,
    pub payee: String,
    pub total: Money,
    pub lines: Vec<SplitDraft>,
}

impl SplitForm {
    pub fn from_tx(tx: &Transaction, splits: Vec<SplitLine>) -> Self {
        SplitForm {
            tx_id: tx.id,
            payee: if tx.payee.is_empty() {
                "Operazione".into()
            } else {
                tx.payee.clone()
            },
            total: tx.amount,
            lines: splits
                .into_iter()
                .map(|s| SplitDraft {
                    category_id: s.category_id,
                    amount: format!("{:.2}", s.amount.units()).replace('.', ","),
                    memo: s.memo,
                })
                .collect(),
        }
    }
}

pub enum Dialog {
    Transaction(TxForm),
    Split(SplitForm),'''
assert s.count(anchor) == 1
s = s.replace(anchor, forms, 1)

s = s.replace(
    "            Dialog::Transaction(form) => show_transaction(ctx, app, form),",
    "            Dialog::Transaction(form) => show_transaction(ctx, app, form),\n"
    "            Dialog::Split(form) => show_split(ctx, app, form),",
    1,
)

# ------------------------------------------------------------ pulsante nel form
old = '''            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                    save = true;
                }'''
new = '''            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                    save = true;
                }
                if form.id != 0 && theme::bevel_button(ui, "Fraziona...", 100.0).clicked() {
                    open_split = true;
                }'''
assert s.count(old) == 1
s = s.replace(old, new, 1)

s = s.replace(
    '''    let mut save = false;
    let mut close = false;
    let mut delete = false;
    window(if form.id == 0 { "Nuova operazione" } else { "Modifica operazione" }, 500.0)''',
    '''    let mut save = false;
    let mut close = false;
    let mut delete = false;
    let mut open_split = false;
    window(if form.id == 0 { "Nuova operazione" } else { "Modifica operazione" }, 500.0)''',
    1,
)

old = '''    if save {
        let date = parse_date(&form.date).unwrap_or_else(today);'''
new = '''    if open_split {
        if let Ok(tx) = app.db.transaction(form.id) {
            if let Some(tx) = tx {
                let splits = app.db.splits_for(form.id).unwrap_or_default();
                app.dialog = Some(Dialog::Split(SplitForm::from_tx(&tx, splits)));
            }
        }
        return false;
    }
    if save {
        let date = parse_date(&form.date).unwrap_or_else(today);'''
assert s.count(old) == 1
s = s.replace(old, new, 1)

# ------------------------------------------------------------- show_split
dialog = '''fn show_split(ctx: &egui::Context, app: &mut MoneyApp, form: &mut SplitForm) -> bool {
    let mut open = true;
    let mut save = false;
    let mut close = false;
    let mut reset = false;
    window("Fraziona operazione", 640.0).show(ctx, |ui| {
        ui.set_width(620.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&form.payee).size(12.5).strong());
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Importo {}", app.fmt(form.total)))
                        .size(11.5)
                        .color(theme::MUTED),
                );
            });
        });
        ui.add_space(6.0);
        egui::Grid::new("split_grid")
            .num_columns(4)
            .striping(true)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Categoria").size(10.5).strong());
                ui.label(RichText::new("Importo").size(10.5).strong());
                ui.label(RichText::new("Memo").size(10.5).strong());
                ui.label("");
                ui.end_row();

                let mut remove = None;
                for (index, line) in form.lines.iter_mut().enumerate() {
                    ui.menu_button(app.category_name(line.category_id), |ui| {
                        if ui.button("(nessuna)").clicked() {
                            line.category_id = None;
                            ui.close_menu();
                        }
                        egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                            for c in &app.categories {
                                if ui
                                    .selectable_label(
                                        line.category_id == Some(c.id),
                                        format!("{}  ·  {}", c.name, c.kind.label()),
                                    )
                                    .clicked()
                                {
                                    line.category_id = Some(c.id);
                                    ui.close_menu();
                                }
                            }
                        });
                    });
                    ui.add(egui::TextEdit::singleline(&mut line.amount).desired_width(110.0));
                    ui.add(egui::TextEdit::singleline(&mut line.memo).desired_width(180.0));
                    if ui.small_button("✕").on_hover_text("Rimuovi riga").clicked() {
                        remove = Some(index);
                    }
                    ui.end_row();
                }
                if let Some(index) = remove {
                    form.lines.remove(index);
                }
            });
        ui.add_space(4.0);
        if theme::bevel_button(ui, "Aggiungi riga", 110.0).clicked() {
            form.lines.push(SplitDraft {
                category_id: None,
                amount: String::new(),
                memo: String::new(),
            });
        }
        ui.add_space(6.0);

        let assigned: Money = form
            .lines
            .iter()
            .filter_map(|l| parse_amount(&l.amount))
            .sum();
        let difference = form.total - assigned;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Assegnato {} di {}",
                    app.fmt(assigned),
                    app.fmt(form.total)
                ))
                .size(11.0)
                .color(theme::MUTED),
            );
            ui.add_space(12.0);
            if difference.is_zero() {
                ui.label(RichText::new("Bilanciato").size(11.0).strong().color(theme::GREEN));
            } else {
                ui.label(
                    RichText::new(format!("Differenza {}", app.fmt(difference)))
                        .size(11.0)
                        .strong()
                        .color(theme::RED),
                );
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                close = true;
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if theme::bevel_button(ui, "Rimuovi frazionamento", 176.0).clicked() {
                    reset = true;
                }
            });
        });
    });

    if reset {
        if let Err(err) = app.db.set_splits(form.tx_id, &[]) {
            app.notify(format!("Rimozione non riuscita: {err}"));
        } else {
            app.reload();
            app.notify("Frazionamento rimosso.");
            return false;
        }
    }
    if save {
        let mut lines = Vec::new();
        let mut invalid = false;
        for line in &form.lines {
            match parse_amount(&line.amount) {
                Some(amount) => lines.push(SplitLine {
                    id: 0,
                    transaction_id: form.tx_id,
                    category_id: line.category_id,
                    amount,
                    memo: line.memo.clone(),
                }),
                None => invalid = true,
            }
        }
        let assigned: Money = lines.iter().map(|l| l.amount).sum();
        if invalid {
            app.notify("Importo non valido in una riga del frazionamento.");
        } else if assigned != form.total {
            app.notify("La somma delle righe deve essere uguale all'importo dell'operazione.");
        } else if let Err(err) = app.db.set_splits(form.tx_id, &lines) {
            app.notify(format!("Salvataggio non riuscito: {err}"));
        } else {
            app.reload();
            app.notify("Frazionamento salvato.");
            return false;
        }
    }
    if close {
        open = false;
    }
    if !open {
        app.dialog = None;
    }
    open
}

'''
marker = "fn show_account("
assert s.count(marker) == 1
s = s.replace(marker, dialog + marker, 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('dialogo frazionamento aggiunto')
