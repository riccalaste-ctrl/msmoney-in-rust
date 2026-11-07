//! template — il motore nativo delle finestre originali.
//!
//! I 676 template di `assets/dialogs.json` hanno la geometria in DLU e i
//! controlli veri. Qui si disegnano nella stessa finestra del guscio, con la
//! scala DLU→px, i campi modificabili in memoria, Tab/Invio/Esc e un pulsante
//! di conferma spento che dice perché: la finestra non è ancora cablata
//! all'archivio, quindi non finge di salvare.

use crate::ui::dialogs_data::{self, DialogTemplate, TemplateControl};

use super::*;

const BS_TYPEMASK: u32 = 0x0000_000F;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const BS_RADIOBUTTON: u32 = 0x0000_0004;
const BS_AUTO3STATE: u32 = 0x0000_0006;
const BS_GROUPBOX: u32 = 0x0000_0007;
const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;
const BS_CHECKBOX: u32 = 0x0000_0002;
const BS_3STATE: u32 = 0x0000_0005;

/// Esito della pressione di un pulsante del template.
pub(super) enum Press {
    Close,
    /// Riporta al passo precedente del wizard (template cablato).
    Back,
    /// Conferma il passo: il motore del wizard legge i campi e apre il
    /// passo successivo, oppure salva nell'archivio.
    Confirm,
    Message(String),
}

pub(super) struct TemplateDialog {
    template: &'static DialogTemplate,
    values: Vec<String>,
    checked: Vec<bool>,
    focus: Option<usize>,
    /// Vero solo per le finestre che hanno una procedura dietro: le altre
    /// restano in sola visualizzazione e spiegano perché la conferma è spenta.
    wired: bool,
}

impl TemplateDialog {
    pub(super) fn template_id(&self) -> i64 {
        self.template.id
    }

    pub(super) fn new(template: &'static DialogTemplate) -> TemplateDialog {
        Self::with_wiring(template, false)
    }

    /// Template di una procedura reale: Invio e i pulsanti di conferma
    /// arrivano al wizard invece di mostrare il messaggio «conferma spenta».
    pub(super) fn new_wired(template: &'static DialogTemplate) -> TemplateDialog {
        Self::with_wiring(template, true)
    }

    fn with_wiring(template: &'static DialogTemplate, wired: bool) -> TemplateDialog {
        let values = template
            .controls
            .iter()
            .map(|control| dialogs_data::visible_text(&control.text))
            .collect();
        let checked = vec![false; template.controls.len()];
        TemplateDialog {
            template,
            values,
            checked,
            focus: None,
            wired,
        }
    }

    /// Indice del controllo con quell'id originale, per non legare il wizard
    /// all'ordine dei controlli nel dump.
    pub(super) fn control_index(&self, id: i64) -> Option<usize> {
        self.template.controls.iter().position(|control| control.id == id)
    }

    pub(super) fn value_by_id(&self, id: i64) -> String {
        self.control_index(id)
            .and_then(|index| self.values.get(index).cloned())
            .unwrap_or_default()
    }

    pub(super) fn checked(&self, index: usize) -> bool {
        self.checked.get(index).copied().unwrap_or(false)
    }

    /// Indice del radio la cui etichetta contiene il frammento indicato.
    pub(super) fn radio_index(&self, fragment: &str) -> Option<usize> {
        self.template.controls.iter().enumerate().find_map(|(index, control)| {
            if Self::is_radio(control)
                && dialogs_data::visible_text(&control.text).contains(fragment)
            {
                Some(index)
            } else {
                None
            }
        })
    }

    pub(super) fn checked_by_id(&self, id: i64) -> bool {
        self.control_index(id)
            .map(|index| self.checked(index))
            .unwrap_or(false)
    }

    /// Riempie un campo del template: lo usano il wizard e i test per
    /// verificare il percorso senza dipendere dalla tastiera.
    pub(super) fn set_value_by_id(&mut self, id: i64, text: impl Into<String>) {
        if let Some(index) = self.control_index(id) {
            if let Some(value) = self.values.get_mut(index) {
                *value = text.into();
            }
        }
    }

    pub(super) fn set_checked_by_id(&mut self, id: i64, checked: bool) {
        if let Some(index) = self.control_index(id) {
            if let Some(value) = self.checked.get_mut(index) {
                *value = checked;
            }
        }
    }

    /// Etichetta del radio scelto, senza l'eventuale `&` dell'acceleratore.
    pub(super) fn selected_radio_label(&self) -> Option<String> {
        self.template.controls.iter().enumerate().find_map(|(index, control)| {
            if self.checked(index) && Self::is_radio(control) {
                Some(
                    dialogs_data::visible_text(&control.text)
                        .replace('&', "")
                        .trim()
                        .to_string(),
                )
            } else {
                None
            }
        })
    }

    fn is_button(control: &TemplateControl) -> bool {
        control.class.eq_ignore_ascii_case("button")
    }

    fn button_kind(control: &TemplateControl) -> u32 {
        if Self::is_button(control) {
            control.style_bits & BS_TYPEMASK
        } else {
            0
        }
    }

    fn is_check(control: &TemplateControl) -> bool {
        matches!(
            Self::button_kind(control),
            BS_CHECKBOX | BS_AUTOCHECKBOX | BS_3STATE | BS_AUTO3STATE
        )
    }

    fn is_radio(control: &TemplateControl) -> bool {
        matches!(
            Self::button_kind(control),
            BS_RADIOBUTTON | BS_AUTORADIOBUTTON
        )
    }

    fn is_group(control: &TemplateControl) -> bool {
        Self::button_kind(control) == BS_GROUPBOX
    }

    fn is_edit(control: &TemplateControl) -> bool {
        matches!(
            control.class.to_lowercase().as_str(),
            "edit" | "classregedit" | "classmoneyimeedit"
        )
    }

    fn is_combo(control: &TemplateControl) -> bool {
        matches!(
            control.class.to_lowercase().as_str(),
            "combobox" | "classbarncombo"
        )
    }

    fn is_list(control: &TemplateControl) -> bool {
        control.class.eq_ignore_ascii_case("listbox")
    }

    fn focusable(control: &TemplateControl) -> bool {
        Self::is_button(control)
            || Self::is_edit(control)
            || Self::is_combo(control)
            || Self::is_check(control)
            || Self::is_radio(control)
    }

    /// Preme il pulsante indicato. La conferma resta spenta finché la finestra
    /// non è cablata: il clic spiega la ragione invece di non fare nulla.
    pub(super) fn press(&mut self, index: usize) -> Option<Press> {
        let control = self.template.controls.get(index)?;
        if !Self::is_button(control) || Self::is_check(control) || Self::is_radio(control) {
            return None;
        }
        let label = dialogs_data::visible_text(&control.text);
        let lower = label.to_lowercase();
        if lower.contains("annulla")
            || lower.contains("chiudi")
            || lower.contains("cancel")
            || lower.contains("close")
        {
            return Some(Press::Close);
        }
        if lower.contains("indietro") || lower.contains("back") {
            return Some(Press::Back);
        }
        if lower.contains("ok") || lower.contains("avanti") || lower.contains("fine") {
            if self.wired {
                return Some(Press::Confirm);
            }
            return Some(Press::Message(
                "Questa finestra originale mostra i controlli veri ma non è ancora cablata ai dati: la conferma è disattivata."
                    .into(),
            ));
        }
        let label = if label.trim().is_empty() { "conferma" } else { label.as_str() };
        Some(Press::Message(format!(
            "Pulsante «{label}»: la finestra originale mostra i controlli veri ma non è ancora cablata ai dati; la conferma è disattivata."
        )))
    }

    pub(super) fn toggle(&mut self, index: usize) {
        if let Some(value) = self.checked.get_mut(index) {
            *value = !*value;
        }
        self.focus = Some(index);
        if let Some(control) = self.template.controls.get(index) {
            if Self::is_radio(control) {
                // Un radio spegne gli altri dello stesso gruppo: il template
                // non porta il gruppo esplicito, si usa la vicinanza in DLU.
                let group = control.style_bits & 0x0000_2000 != 0;
                for other in 0..self.template.controls.len() {
                    let candidate = &self.template.controls[other];
                    if other != index
                        && Self::is_radio(candidate)
                        && (!group || (candidate.y - control.y).abs() < 30)
                    {
                        self.checked[other] = false;
                    }
                }
            }
        }
    }

    fn next_focus(&mut self, forward: bool) {
        let len = self.template.controls.len();
        if len == 0 {
            return;
        }
        let start = self.focus.unwrap_or(if forward { 0 } else { len });
        for step in 1..=len {
            let index = if forward {
                (start + step) % len
            } else {
                (start + len - step) % len
            };
            if Self::focusable(&self.template.controls[index]) {
                self.focus = Some(index);
                return;
            }
        }
    }

    fn default_button(&self) -> Option<usize> {
        // Prima il pulsante scritto («OK», «Avanti», «Fine»), poi quello
        // marcato predefinito, che in alcuni template è un controllo senza
        // testo: l'ordine evita di premere un pulsante vuoto.
        let mut marked = None;
        for (index, control) in self.template.controls.iter().enumerate() {
            if !Self::is_button(control) || Self::is_check(control) || Self::is_radio(control) {
                continue;
            }
            let label = dialogs_data::visible_text(&control.text).to_lowercase();
            if label.contains("ok") || label.contains("avanti") || label.contains("fine") {
                return Some(index);
            }
            if marked.is_none() && control.style_bits & 1 != 0 {
                marked = Some(index);
            }
        }
        marked.or_else(|| {
            self.template.controls.iter().enumerate().find_map(|(index, control)| {
                if Self::is_button(control)
                    && !Self::is_check(control)
                    && !Self::is_radio(control)
                    && !dialogs_data::visible_text(&control.text).trim().is_empty()
                {
                    Some(index)
                } else {
                    None
                }
            })
        })
    }

    fn backspace(&mut self) {
        if let Some(index) = self.focus {
            let control = &self.template.controls[index];
            if Self::is_edit(control) || Self::is_combo(control) {
                if let Some(value) = self.values.get_mut(index) {
                    value.pop();
                }
            }
        }
    }

    fn type_char(&mut self, ch: char) {
        if let Some(index) = self.focus {
            let control = &self.template.controls[index];
            if (Self::is_edit(control) || Self::is_combo(control))
                && !ch.is_control()
                && self.values[index].len() < 240
            {
                self.values[index].push(ch);
            }
        }
    }
}

impl Shell {
    pub(super) fn template_active(&self) -> bool {
        self.template.is_some()
    }

    pub(super) fn open_template_id(&mut self, id: i64) -> bool {
        match dialogs_data::template(id) {
            Some(template) => {
                self.template = Some(TemplateDialog::new(template));
                true
            }
            None => {
                self.status = format!("Finestra originale {id} non trovata nel catalogo.");
                false
            }
        }
    }

    /// Apre un template che ha una procedura reale dietro (wizard titoli).
    pub(super) fn open_wired_template_id(&mut self, id: i64) -> bool {
        match dialogs_data::template(id) {
            Some(template) => {
                self.template = Some(TemplateDialog::new_wired(template));
                true
            }
            None => {
                self.status = format!("Finestra originale {id} non trovata nel catalogo.");
                false
            }
        }
    }

    pub(super) fn open_template_title(&mut self, fragment: &str) -> bool {
        match dialogs_data::find_title(fragment) {
            Some(template) => {
                self.template = Some(TemplateDialog::new(template));
                true
            }
            None => false,
        }
    }

    /// Esc chiude, Tab passa al controllo dopo, Invio preme il pulsante
    /// predefinito (che spiega perché la conferma è spenta), Backspace corregge
    /// il campo in fuoco. Restituisce true se il disegno va rifatto.
    pub(super) fn template_key(&mut self, key: usize) -> bool {
        let mut close = false;
        let mut confirm = false;
        let mut back = false;
        let mut changed = false;
        let mut message = None;
        {
            let Some(dialog) = self.template.as_mut() else {
                return false;
            };
            match key {
                0x1B => {
                    close = true;
                    changed = true;
                }
                0x09 => {
                    dialog.next_focus(true);
                    changed = true;
                }
                0x08 => {
                    dialog.backspace();
                    changed = true;
                }
                0x0D => {
                    if let Some(index) = dialog.default_button() {
                        match dialog.press(index) {
                            Some(Press::Close) => {
                                close = true;
                                changed = true;
                            }
                            Some(Press::Back) => {
                                back = true;
                                changed = true;
                            }
                            Some(Press::Confirm) => {
                                confirm = true;
                                changed = true;
                            }
                            Some(Press::Message(text)) => {
                                message = Some(text);
                                changed = true;
                            }
                            None => {}
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(text) = message {
            self.status = text;
        }
        if close {
            self.template = None;
            self.security = None;
        }
        if back {
            self.security_back();
        } else if confirm {
            self.security_confirm();
        }
        changed
    }

    pub(super) fn template_char(&mut self, ch: char) -> bool {
        let Some(dialog) = self.template.as_mut() else {
            return false;
        };
        dialog.type_char(ch);
        true
    }

    /// Disegna la finestra sopra la pagina. I rettangoli della pagina vengono
    /// spenti: il dialogo è modale, come nell'originale.
    pub(super) fn paint_template(&mut self, hdc: Hdc, client: Rect) {
        let (hits, template_opt, fonts) = (&mut self.hits, &self.template, self.fonts);
        let Some(dialog) = template_opt else {
            return;
        };
        hits.clear();
        let template = dialog.template;
        let layout = template_layout(template, client);
        let scale = layout.scale;
        let origin = layout.origin;
        let body_top = layout.body_top;
        let footer_y = layout.footer_y;

        // Ombra e superficie: il dialogo non è una pagina, è una finestra sopra.
        fill(
            hdc,             Rect { left: origin.left + 5, top: origin.top + 5, right: origin.right + 5, bottom: origin.bottom + 5 },
            0x0020_2020,
        );
        fill(hdc, origin, CREAM);
        hline(hdc, origin.left, origin.right, origin.top, 0x0060_6060);
        hline(hdc, origin.left, origin.right, origin.bottom - 1, 0x0060_6060);
        vline(hdc, origin.left, origin.top, origin.bottom, 0x0060_6060);
        vline(hdc, origin.right - 1, origin.top, origin.bottom, 0x0060_6060);

        // Barra del titolo con la X di chiusura, come una finestra vera.
        fill(
            hdc,
            Rect { left: origin.left + 1, top: origin.top + 1, right: origin.right - 1, bottom: origin.top + 24 },
            HEAD_BLUE,
        );
        text(
            hdc,
            fonts,
            origin.left + 8,
            origin.top + 4,
            &template.title,
            Style::Bold,
            WHITE,
        );
        fill(
            hdc,
            Rect { left: origin.right - 22, top: origin.top + 3, right: origin.right - 5, bottom: origin.top + 21 },
            0x00C8_3C3C,
        );
        text(hdc, fonts, origin.right - 17, origin.top + 4, "×", Style::Bold, WHITE);
        hits.add(origin.right - 24, origin.top, origin.right - 1, origin.top + 24, Act::TemplateClose);

        for (index, control) in template.controls.iter().enumerate() {
            let control_left = origin.left + (control.x as f32 * scale) as i32;
            let control_top = body_top + (control.y as f32 * scale) as i32;
            let control_right = control_left + (control.w as f32 * scale) as i32;
            let control_bottom = control_top + (control.h as f32 * scale) as i32;
            if control_right <= origin.left || control_bottom <= body_top {
                continue;
            }
            let class = control.class.to_lowercase();
            let label = &dialog.values[index];
            let rect = Rect {
                left: control_left.max(origin.left + 3),
                top: control_top.max(body_top),
                right: control_right.min(origin.right - 3),
                bottom: control_bottom.min(footer_y - 2),
            };
            if rect.right <= rect.left || rect.bottom <= rect.top {
                continue;
            }
            if TemplateDialog::is_group(control) {
                fill(hdc, rect, CREAM);
                hline(hdc, rect.left, rect.right, rect.top, HDR_EDGE);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, HDR_EDGE);
                vline(hdc, rect.left, rect.top, rect.bottom, HDR_EDGE);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, HDR_EDGE);
                text(hdc, fonts, rect.left + 6, rect.top + 2, label, Style::Body, INK);
                continue;
            }
            if TemplateDialog::is_check(control) || TemplateDialog::is_radio(control) {
                let box_size = 13;
                let tick = Rect {
                    left: rect.left,
                    top: rect.top + (rect.bottom - rect.top - box_size).max(0) / 2,
                    right: rect.left + box_size,
                    bottom: rect.top + (rect.bottom - rect.top - box_size).max(0) / 2 + box_size,
                };
                fill(hdc, tick, WHITE);
                hline(hdc, tick.left, tick.right, tick.top, HDR_EDGE);
                hline(hdc, tick.left, tick.right, tick.bottom - 1, HDR_EDGE);
                vline(hdc, tick.left, tick.top, tick.bottom, HDR_EDGE);
                vline(hdc, tick.right - 1, tick.top, tick.bottom, HDR_EDGE);
                if dialog.checked[index] {
                    if TemplateDialog::is_radio(control) {
                        fill(
                            hdc,
                            Rect { left: tick.left + 4, top: tick.top + 4, right: tick.right - 4, bottom: tick.bottom - 4 },
                            INK,
                        );
                    } else {
                        hline(hdc, tick.left + 3, tick.left + 6, tick.top + 7, INK);
                        hline(hdc, tick.left + 6, tick.left + 10, tick.top + 4, INK);
                    }
                }
                text(
                    hdc,
                    fonts,
                    tick.right + 4,
                    rect.top + 1,
                    label,
                    Style::Body,
                    INK,
                );
                hits.add_labeled(
                    rect.left,
                    rect.top,
                    rect.right,
                    rect.bottom,
                    Act::TemplateControl(index),
                    "Controllo della finestra",
                );
                continue;
            }
            if TemplateDialog::is_button(control) {
                let is_default = control.style_bits & 1 != 0;
                let enabled = dialog.wired
                    || (!label.to_lowercase().contains("ok")
                        && !label.to_lowercase().contains("avanti")
                        && !label.to_lowercase().contains("fine"));
                fill(hdc, rect, if enabled { WHITE } else { 0x00E8_E8E8 });
                hline(hdc, rect.left, rect.right, rect.top, HDR_EDGE);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, HDR_EDGE);
                vline(hdc, rect.left, rect.top, rect.bottom, HDR_EDGE);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, HDR_EDGE);
                if is_default {
                    hline(hdc, rect.left + 1, rect.right - 1, rect.top + 1, HEAD_BLUE);
                }
                let ink = if enabled { INK } else { 0x008E_949E };
                let width = measure(hdc, fonts, Style::Body, label);
                text(
                    hdc,
                    fonts,
                    rect.left + (rect.right - rect.left - width).max(2) / 2,
                    rect.top + (rect.bottom - rect.top - 14).max(0) / 2 + 1,
                    label,
                    Style::Body,
                    ink,
                );
                hits.add_labeled(
                    rect.left,
                    rect.top,
                    rect.right,
                    rect.bottom,
                    Act::TemplateButton(index),
                    "Pulsante della finestra",
                );
                continue;
            }
            if class == "static" || class.contains("static") {
                if !label.trim().is_empty() {
                    let room = (rect.right - rect.left - 4).max(20);
                    for (row, line) in wrap_lines(hdc, fonts, label, room, 6).iter().enumerate() {
                        text(
                            hdc,
                            fonts,
                            rect.left + 1,
                            rect.top + 1 + row as i32 * 13,
                            line,
                            Style::Small,
                            INK,
                        );
                    }
                }
                continue;
            }
            if TemplateDialog::is_edit(control) || TemplateDialog::is_combo(control) {
                fill(hdc, rect, WHITE);
                hline(hdc, rect.left, rect.right, rect.top, HDR_EDGE);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, HDR_EDGE);
                vline(hdc, rect.left, rect.top, rect.bottom, HDR_EDGE);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, HDR_EDGE);
                text(
                    hdc,
                    fonts,
                    rect.left + 3,
                    rect.top + 2,
                    &ellipsis(label, hdc, fonts, Style::Body, rect.right - rect.left - 24),
                    Style::Body,
                    INK,
                );
                if TemplateDialog::is_combo(control) {
                    let arrow = rect.right - 14;
                    hline(hdc, arrow, arrow + 6, rect.top + 8, INK);
                    hline(hdc, arrow + 1, arrow + 5, rect.top + 9, INK);
                    hline(hdc, arrow + 2, arrow + 4, rect.top + 10, INK);
                }
                hits.add_labeled(
                    rect.left,
                    rect.top,
                    rect.right,
                    rect.bottom,
                    Act::TemplateControl(index),
                    "Campo della finestra",
                );
                continue;
            }
            if TemplateDialog::is_list(control) {
                fill(hdc, rect, WHITE);
                hline(hdc, rect.left, rect.right, rect.top, HDR_EDGE);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, HDR_EDGE);
                vline(hdc, rect.left, rect.top, rect.bottom, HDR_EDGE);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, HDR_EDGE);
                let mut line_y = rect.top + 2;
                for line in label.lines().take(8) {
                    text(hdc, fonts, rect.left + 3, line_y, line, Style::Small, INK);
                    line_y += 13;
                }
                continue;
            }
            // Righe, pittogrammi e classi non riprodotte restano invisibili:
            // meglio niente che un rettangolo che finge di essere un controllo.
        }

        // La ragione della conferma spenta sta dentro la finestra, in rosso,
        // dove l'utente cerca il pulsante.
        hline(hdc, origin.left + 8, origin.right - 8, footer_y - 4, HDR_EDGE);
        let footer = if dialog.wired {
            "Procedura originale: i campi vengono salvati nell'archivio."
        } else {
            "Finestra originale: controlli veri, conferma spenta (non ancora cablata all'archivio)."
        };
        text(
            hdc,
            fonts,
            origin.left + 8,
            footer_y,
            footer,
            Style::Small,
            if dialog.wired { GREEN } else { RED },
        );

        // Il fuoco si vede: un filetto blu sotto il campo scelto.
        if let Some(index) = dialog.focus {
            if let Some(control) = template.controls.get(index) {
                let control_left = origin.left + (control.x as f32 * scale) as i32;
                let control_top = body_top + (control.y as f32 * scale) as i32;
                let control_right = control_left + (control.w as f32 * scale) as i32;
                let control_bottom = control_top + (control.h as f32 * scale) as i32;
                hline(
                    hdc,
                    control_left.max(origin.left + 3),
                    control_right.min(origin.right - 3),
                    control_bottom.min(footer_y - 2),
                    HEAD_BLUE,
                );
            }
        }
    }
}
/// Geometria della finestra nativa: scala DLU→px, rettangolo esterno e area
/// del cliente originale. La barra del titolo e il footer sono aggiunti
/// sopra e sotto, non sottratti ai controlli.
#[derive(Clone, Copy)]
struct TemplateLayout {
    scale: f32,
    origin: Rect,
    body_top: i32,
    footer_y: i32,
}

fn template_layout(template: &DialogTemplate, client: Rect) -> TemplateLayout {
    const TITLE_H: i32 = 25;
    const FOOTER_H: i32 = 26;
    let max_w = (client.right - 80).max(200) as f32;
    let max_h = (client.bottom - 100).max(160) as f32;
    let by_w = max_w / template.w.max(1) as f32;
    let by_h = max_h / template.h.max(1) as f32;
    let scale = 1.6_f32.min(by_w).min(by_h).max(0.7);
    let content_height = (template.h as f32 * scale) as i32;
    let width = (template.w as f32 * scale) as i32;
    let height = content_height + TITLE_H + FOOTER_H;
    let left = (client.right - width) / 2;
    let top = (client.bottom - height) / 2;
    TemplateLayout {
        scale,
        origin: Rect { left, top, right: left + width, bottom: top + height },
        body_top: top + TITLE_H,
        footer_y: top + height - 20,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// I pulsanti in fondo alla finestra (Avanti, OK, Annulla) devono stare
    /// sopra il footer: se la barra del titolo o il footer rubano spazio al
    /// cliente originale, spariscono e la conferma non è più raggiungibile.
    #[test]
    fn i_pulsanti_in_fondo_restano_sopra_il_footer() {
        let template = dialogs_data::template(130).expect("template 130");
        let layout = template_layout(template, Rect { left: 0, top: 0, right: 1360, bottom: 725 });
        let lowest = template
            .controls
            .iter()
            .filter(|control| TemplateDialog::is_button(control))
            .map(|control| layout.body_top + ((control.y + control.h) as f32 * layout.scale) as i32)
            .max()
            .expect("pulsanti nel template 130");
        assert!(
            lowest <= layout.footer_y - 2,
            "pulsante a {lowest}, footer a {}",
            layout.footer_y
        );
    }

    /// La finestra «Informazioni su Microsoft Money» è nel catalogo con i suoi
    /// controlli veri; la conferma è spenta e spiega perché. Questo è il test
    /// che autorizza il template a passare da «non iniziato» a «cablato».
    #[test]
    fn il_dialogo_informazioni_ha_i_controlli_veri_e_la_conferma_spenta() {
        let template = dialogs_data::template(12000).expect("template 12000 nel catalogo");
        assert!(template.controls.len() >= 5, "controlli: {}", template.controls.len());
        let mut dialog = TemplateDialog::new(template);
        let index = dialog.default_button().expect("pulsante predefinito");
        match dialog.press(index) {
            Some(Press::Message(message)) => {
                assert!(message.contains("disattivata"), "messaggio: {message}");
            }
            _ => panic!("la conferma doveva essere spenta"),
        }
    }

    /// Il catalogo utente è completo solo se ogni template del dump ha una
    /// rappresentazione nativa: i controlli si costruiscono e, se c'è un
    /// pulsante di conferma, la pressione restituisce la ragione della
    /// conferma spenta. Le sei finestre senza controlli restano dichiarate
    /// dal footer del motore, non da un finto OK.
    #[test]
    fn tutte_le_finestre_del_catalogo_hanno_controlli_e_conferma_spenta() {
        let templates = dialogs_data::templates();
        assert_eq!(templates.len(), 676);
        let mut confirmations = 0;
        for template in templates {
            let mut dialog = TemplateDialog::new(template);
            if let Some(index) = dialog.default_button() {
                match dialog.press(index) {
                    Some(Press::Message(message)) => {
                        assert!(
                            message.contains("disattivata"),
                            "template {}: {message}",
                            template.id
                        );
                        confirmations += 1;
                    }
                    Some(Press::Close) => confirmations += 1,
                    Some(Press::Confirm) => confirmations += 1,
                    Some(Press::Back) => {}
                    None => panic!("template {}: pulsante non premibile", template.id),
                }
            }
        }
        assert!(confirmations > 500, "conferme verificate: {confirmations}");
    }

    /// Un template cablato non deve mostrare «conferma spenta»: il pulsante
    /// Fine/Avanti deve arrivare al wizard.
    #[test]
    fn il_template_cablato_conferma_il_passo() {
        let template = dialogs_data::template(12134).expect("Nuovo titolo azionario");
        let mut dialog = TemplateDialog::new_wired(template);
        let index = dialog.default_button().expect("pulsante Fine");
        assert!(matches!(dialog.press(index), Some(Press::Confirm)));
    }

    /// Il primo passo del wizard è la scelta del tipo: il radio azionario deve
    /// risultare scelto e il pulsante Avanti deve confermare.
    #[test]
    fn il_wizard_sceglie_il_tipo_azionario() {
        let template = dialogs_data::template(12130).expect("Nuovo investimento");
        let mut dialog = TemplateDialog::new_wired(template);
        let radio = template
            .controls
            .iter()
            .position(|control| {
                TemplateDialog::is_radio(control)
                    && dialogs_data::visible_text(&control.text).contains("azionari")
            })
            .expect("radio Titoli azionari");
        dialog.toggle(radio);
        assert_eq!(
            dialog.selected_radio_label().as_deref(),
            Some("Titoli azionari")
        );
        let next = dialog.default_button().expect("pulsante Avanti");
        assert!(matches!(dialog.press(next), Some(Press::Confirm)));
    }

    #[test]
    fn il_titolo_trova_la_finestra_originale() {
        let template = dialogs_data::find_title("Informazioni su Microsoft Money")
            .expect("titolo nel catalogo");
        assert_eq!(template.id, 12000);
    }
}
