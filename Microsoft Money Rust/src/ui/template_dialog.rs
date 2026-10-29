//! Runtime interattivo dei template di dialogo.
//!
//! Il catalogo finora mostrava i template in sola lettura. Questo modulo crea
//! i controlli veri dentro la geometria DLU del template: campi modificabili,
//! caselle e radio selezionabili, pulsanti che restituiscono il loro ID,
//! Tab tra i campi, Invio sul pulsante predefinito ed Esc su Annulla.
//!
//! Non è ancora il cablaggio alle funzioni dell'applicazione: è il banco di
//! prova che permette di verificare una finestra alla volta (stessi controlli,
//! stesso ordine, stessa geometria) prima di collegarla ai dati.

use std::collections::HashMap;

use eframe::egui::{self, Pos2, Rect, Sense, Stroke, Vec2};

use super::dialogs::window;
use super::dialogs_catalog::{
    control_rect, draw_control, self, visible_text, DialogTemplate, TemplateControl,
};
use super::theme;

const BS_TYPEMASK: u32 = 0x0000_000F;
const BS_CHECKBOX: u32 = 0x0000_0002;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const BS_RADIOBUTTON: u32 = 0x0000_0004;
const BS_3STATE: u32 = 0x0000_0005;
const BS_AUTO3STATE: u32 = 0x0000_0006;
const BS_GROUPBOX: u32 = 0x0000_0007;
const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;
const WS_GROUP: u32 = 0x0000_2000;

/// Stato modificabile di una finestra aperta in anteprima.
pub struct TemplateDialogForm {
    pub module: String,
    pub id: i64,
    values: HashMap<(i64, usize), String>,
    checked: HashMap<(i64, usize), bool>,
    pub status: String,
    pub last_button: Option<(i64, String)>,
    pub open: bool,
}

impl TemplateDialogForm {
    pub fn new(template: &DialogTemplate) -> Self {
        let mut values = HashMap::new();
        for (index, control) in template.controls.iter().enumerate() {
            if matches!(
                control.class.to_lowercase().as_str(),
                "edit" | "combobox" | "classregedit" | "classmoneyimeedit" | "classbarncombo"
            ) {
                values.insert(
                    (control.id, index),
                    visible_text(&control.text),
                );
            }
        }
        TemplateDialogForm {
            module: template.module.clone(),
            id: template.id,
            values,
            checked: HashMap::new(),
            status: String::new(),
            last_button: None,
            open: true,
        }
    }

    fn value(&mut self, control: &TemplateControl, index: usize) -> &mut String {
        self.values
            .entry((control.id, index))
            .or_insert_with(|| visible_text(&control.text))
    }

    /// Testo corrente di un campo, per ID del controllo originale.
    pub fn text(&self, id: i64) -> String {
        self.values
            .iter()
            .find(|((control_id, _), _)| *control_id == id)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    }

    /// Consuma il pulsante premuto nell'ultimo frame.
    pub fn take_button(&mut self) -> Option<(i64, String)> {
        self.last_button.take()
    }

    /// Disegna la finestra. Restituisce `false` quando è stata chiusa.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        template: &DialogTemplate,
        scale: f32,
    ) -> bool {
        if !self.open {
            return false;
        }
        let mut open = true;
        let mut clicked: Option<(i64, String)> = None;
        let mut enter = false;
        let mut escape = false;
        let title = if template.title.trim().is_empty() {
            "Finestra senza titolo".to_string()
        } else {
            template.title.clone()
        };
        let body = Vec2::new(
            (template.w as f32 * scale).max(120.0),
            (template.h as f32 * scale).max(60.0),
        );
        let window_width = body.x + 18.0;

        window(&title, window_width).show(ctx, |ui| {
            ui.set_width(body.x);
            let (rect, _) = ui.allocate_exact_size(body, Sense::hover());
            let origin = rect.min;
            let painter = ui.painter().with_clip_rect(rect);
            let mut radio_groups: HashMap<usize, Vec<usize>> = HashMap::new();
            let mut group = 0usize;
            for (index, control) in template.controls.iter().enumerate() {
                if control.style_bits & WS_GROUP != 0 {
                    group = index;
                }
                if matches!(
                    control.style_bits & BS_TYPEMASK,
                    BS_RADIOBUTTON | BS_AUTORADIOBUTTON
                ) {
                    radio_groups.entry(group).or_default().push(index);
                }
            }

            for (index, control) in template.controls.iter().enumerate() {
                let rect = control_rect(origin, control, scale);
                let class = control.class.to_lowercase();
                let kind = control.style_bits & BS_TYPEMASK;
                let id = ui.id().with((&self.module, self.id, control.id, index));
                match class.as_str() {
                    "button" if kind == BS_GROUPBOX => {
                        draw_control(&painter, origin, template, control, scale);
                    }
                    "button"
                        if matches!(
                            kind,
                            BS_CHECKBOX
                                | BS_AUTOCHECKBOX
                                | BS_RADIOBUTTON
                                | BS_AUTORADIOBUTTON
                                | BS_3STATE
                                | BS_AUTO3STATE
                        ) =>
                    {
                        draw_control(&painter, origin, template, control, scale);
                        let response = ui.interact(rect, id, Sense::click());
                        if response.clicked() {
                            let entry = self.checked.entry((control.id, index)).or_insert(false);
                            *entry = !*entry;
                            if matches!(kind, BS_RADIOBUTTON | BS_AUTORADIOBUTTON) {
                                if let Some(group) = radio_groups.get(&group) {
                                    for other in group {
                                        if *other != index {
                                            let other_control = &template.controls[*other];
                                            self.checked
                                                .insert((other_control.id, *other), false);
                                        }
                                    }
                                }
                            }
                        }
                        if *self.checked.get(&(control.id, index)).unwrap_or(&false) {
                            let mark = marker_rect(rect, control, scale);
                            match kind {
                                BS_RADIOBUTTON | BS_AUTORADIOBUTTON => {
                                    painter.circle_filled(
                                        mark.center(),
                                        (mark.width() * 0.28).max(2.0),
                                        theme::TEXT,
                                    );
                                }
                                _ => {
                                    let p = painter.clone();
                                    let s = mark.shrink(mark.width() * 0.28);
                                    let pen = Stroke::new(1.6_f32, theme::TEXT);
                                    let bottom = Pos2::new(s.center().x, s.bottom());
                                    p.line_segment([Pos2::new(s.left(), s.center().y), bottom], pen);
                                    p.line_segment([bottom, Pos2::new(s.right(), s.top())], pen);
                                }
                            }
                        }
                    }
                    "button" => {
                        draw_control(&painter, origin, template, control, scale);
                        let response = ui.interact(rect, id, Sense::click());
                        if response.clicked() {
                            clicked = Some((control.id, visible_text(&control.text)));
                        }
                    }
                    "edit" | "classregedit" | "classmoneyimeedit" => {
                        let mut empty = control.clone();
                        empty.text.clear();
                        draw_control(&painter, origin, template, &empty, scale);
                        let text_rect = rect.shrink2(Vec2::new(3.0, 1.0));
                        let value = self.value(control, index);
                        let mut edit = egui::TextEdit::singleline(value)
                            .frame(false)
                            .margin(Vec2::new(2.0, 0.0));
                        if control.style_bits & 0x0020 != 0 {
                            edit = edit.password(true);
                        }
                        let _ = ui.put(text_rect, edit);
                    }
                    "combobox" | "classbarncombo" => {
                        draw_control(&painter, origin, template, control, scale);
                        let response = ui.interact(rect, id, Sense::click());
                        if response.clicked() {
                            let value = self.value(control, index);
                            *value = format!("{} ", visible_text(&control.text));
                        }
                    }
                    _ => draw_control(&painter, origin, template, control, scale),
                }
            }

            // Invio/Esc: il pulsante predefinito è quello con id 1, oppure il
            // primo con testo OK/Avanti/Fine; Annulla è il primo con quel nome.
            enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
            if enter || escape {
                let candidate = template
                    .controls
                    .iter()
                    .filter(|c| c.class.eq_ignore_ascii_case("button"))
                    .find(|c| {
                        let text = visible_text(&c.text).to_lowercase();
                        if escape {
                            text.contains("annulla") || text.contains("cancel")
                        } else {
                            c.id == 1
                                || text == "ok"
                                || text.starts_with("avanti")
                                || text.starts_with("fine")
                                || text.starts_with("chiudi")
                        }
                    });
                if let Some(control) = candidate {
                    clicked = Some((control.id, visible_text(&control.text)));
                }
            }

            if !self.status.is_empty() {
                ui.add_space(3.0);
                ui.label(
                    egui::RichText::new(&self.status)
                        .size(10.5)
                        .color(theme::MUTED),
                );
            }
        });

        if let Some((id, label)) = clicked {
            self.last_button = Some((id, label.clone()));
            if escape {
                self.status = "Annulla: anteprima chiusa senza modifiche.".into();
            } else {
                self.status = format!(
                    "Pulsante {id} «{label}»: anteprima senza azioni sull'archivio."
                );
            }
            if escape {
                open = false;
            }
        }
        self.open = open;
        open
    }
}

/// Rettangolo del segno di spunta o del pallino, ricavato dalle stesse misure
/// usate dal renderer del catalogo.
fn marker_rect(rect: Rect, control: &TemplateControl, scale: f32) -> Rect {
    let side = (11.0 * scale / dialogs_catalog::DEFAULT_SCALE).clamp(9.0, 16.0);
    match control.style_bits & BS_TYPEMASK {
        BS_RADIOBUTTON | BS_AUTORADIOBUTTON => {
            let r = (5.5 * scale / dialogs_catalog::DEFAULT_SCALE).clamp(4.5, 8.0);
            Rect::from_center_size(Pos2::new(rect.left() + r, rect.center().y), Vec2::splat(r * 2.0))
        }
        _ => Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - side * 0.5),
            Vec2::splat(side),
        ),
    }
}

/// Cerca un template per modulo e ID.
pub fn find(module: &str, id: i64) -> Option<&'static DialogTemplate> {
    dialogs_catalog::templates()
        .iter()
        .find(|t| t.module == module && t.id == id)
}

/// Anteprima interattiva aperta dal catalogo.
pub fn show_live(
    ctx: &egui::Context,
    form: &mut TemplateDialogForm,
    status: &mut String,
) {
    let Some(template) = find(&form.module, form.id) else {
        *status = "Template non trovato.".into();
        form.open = false;
        return;
    };
    if !form.show(ctx, template, dialogs_catalog::DEFAULT_SCALE) {
        *status = form
            .last_button
            .as_ref()
            .map(|(id, label)| format!("Ultima azione: {id} «{label}»."))
            .unwrap_or_else(|| "Anteprima chiusa.".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trova_i_template_per_id() {
        let template = find("mnyob99", 12373).expect("template Categorie");
        assert_eq!(template.title.trim(), "Categorie");
        assert_eq!(template.controls.len(), 11);
    }

    #[test]
    fn anteprima_inizializza_i_campi_dagli_edit() {
        let template = find("mnyagent", 136).expect("template Password");
        let form = TemplateDialogForm::new(template);
        assert_eq!(form.id, 136);
        assert!(form.open);
        assert_eq!(form.values.len(), 1, "un solo campo password");
        assert!(form.values.values().all(|v| v.is_empty()));
    }

    #[test]
    fn i_template_semplici_si_disegnano_senza_panic() {
        for id in [12041_i64, 12042, 12373] {
            let template = find("mnyob99", id).expect("template");
            let mut form = TemplateDialogForm::new(template);
            let ctx = egui::Context::default();
            let _ = ctx.run(Default::default(), |ctx| {
                form.show(ctx, template, 1.6);
            });
        }
    }

    #[test]
    fn marker_resta_dentro_il_controllo() {
        let template = find("mnyob99", 12373).expect("template Categorie");
        let control = template
            .controls
            .iter()
            .find(|c| c.class.eq_ignore_ascii_case("button") && c.id == 17014)
            .expect("casella");
        let rect = control_rect(Pos2::ZERO, control, 1.6);
        let mark = marker_rect(rect, control, 1.6);
        assert!(rect.contains(mark.min) && rect.contains(mark.max));
    }
}
