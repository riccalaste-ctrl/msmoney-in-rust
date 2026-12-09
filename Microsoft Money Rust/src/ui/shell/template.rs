//! template — il motore nativo delle finestre originali.
//!
//! I 676 template di `assets/dialogs.json` hanno la geometria in DLU e i
//! controlli veri. Qui si disegnano nella stessa finestra del guscio, con la
//! scala DLU→px, i campi modificabili in memoria, Tab/Invio/Esc e un pulsante
//! di conferma spento che dice perché: la finestra non è ancora cablata
//! all'archivio, quindi non finge di salvare.

use crate::ui::dialogs_catalog;
use crate::ui::dialogs_data::{self, DialogTemplate, TemplateControl};

use super::*;

const BS_TYPEMASK: u32 = 0x0000_000F;
const WS_VISIBLE: u32 = 0x1000_0000;

/// Testi che il dump lascia come segnaposto simbolico (il runtime Money li
/// risolve dalla tabella stringhe). Senza questa risoluzione l'utente vede
/// `IDS_DISCLAIMER` al posto della nota, che è il difetto segnalato.
const IDS_DISCLAIMER: &str = "<b>Nota</b>: i servizi bancari in linea, l'intermediazione, la domiciliazione e i servizi di pagamenti elettronici a cui si accede attraverso Microsoft Money sono forniti da istituti finanziari indipendenti che devono essere considerati gli unici responsabili dei servizi offerti all'utente. Microsoft declina ogni responsabilità per i servizi offerti e non sostiene o consiglia i servizi offerti da alcun istituto finanziario.";
const CONTO_NON_TENUTO: &str = "&Conto non tenuto presso una banca, una società finanziaria o un altro istituto finanziario.";

fn display_text(template_id: i64, control: &TemplateControl) -> String {
    let raw = if template_id == 131 && control.id == 1209 {
        CONTO_NON_TENUTO
    } else {
        control.text.as_str()
    };
    // Il dump del copyright ISV contiene un segnaposto di sviluppo, non il
    // testo localizzato: meglio lasciare vuota la riga che mostrarlo.
    if raw.starts_with("Copyright ISV riga") {
        return String::new();
    }
    let raw = raw.replace("IDS_DISCLAIMER", IDS_DISCLAIMER);
    let mut text = dialogs_catalog::visible_text(&raw);
    // I valori calcolati a runtime non sono nel template: un segnaposto
    // visibile è meglio di `%1`, ma non finge di essere un dato reale.
    for slot in ["%1", "%2", "%3", "%4"] {
        text = text.replace(slot, "…");
    }
    text
}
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
    /// Righe vere delle LISTBOX: le popola la procedura che apre la finestra.
    list_rows: Vec<Vec<String>>,
    /// Riga scelta in ogni LISTBOX, se c'è.
    list_selection: Vec<Option<usize>>,
    focus: Option<usize>,
    /// Vero solo per le finestre che hanno una procedura dietro: le altre
    /// restano in sola visualizzazione e spiegano perché la conferma è spenta.
    wired: bool,
    /// Finestra popolata con dati reali ma senza scrittura (es. previsione).
    data_view: bool,
    /// Riga di stato propria della procedura (prestito scelto, tasso).
    custom_footer: Option<String>,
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

    /// Template popolato con dati calcolati dall'archivio: la conferma resta
    /// spenta, ma il piè di pagina dice che i valori sono reali e in sola
    /// lettura, non che la finestra è scollegata.
    pub(super) fn new_data_view(template: &'static DialogTemplate) -> TemplateDialog {
        let mut dialog = Self::with_wiring(template, false);
        dialog.data_view = true;
        dialog
    }

    fn with_wiring(template: &'static DialogTemplate, wired: bool) -> TemplateDialog {
        let values = template
            .controls
            .iter()
            .map(|control| display_text(template.id, control))
            .collect();
        let mut checked = vec![false; template.controls.len()];
        // Il passo «Assegnare un istituto finanziario» dell'originale ha già
        // selezionato «Conto tenuto presso»; il dump non porta lo stato, ma
        // il primo radio del gruppo è quello scelto nell'originale.
        if template.id == 131 {
            if let Some(index) = template.controls.iter().position(|c| c.id == 1208) {
                checked[index] = true;
            }
        }
        let list_rows = vec![Vec::new(); template.controls.len()];
        let list_selection = vec![None; template.controls.len()];
        TemplateDialog {
            template,
            values,
            checked,
            list_rows,
            list_selection,
            focus: None,
            wired,
            data_view: false,
            custom_footer: None,
        }
    }

    /// Indice del controllo con quell'id originale, per non legare il wizard
    /// all'ordine dei controlli nel dump.
    pub(super) fn control_index(&self, id: i64) -> Option<usize> {
        self.template.controls.iter().position(|control| control.id == id)
    }

    /// Identificativo originale del controllo in quella posizione: serve ai
    /// dialoghi che devono distinguere combo, radio e pulsanti senza legarsi
    /// all'ordine del dump.
    pub(super) fn control_id(&self, index: usize) -> Option<i64> {
        self.template.controls.get(index).map(|control| control.id)
    }

    /// Azione del controllo: il titolo della 12395 non è un pulsante, ma
    /// l'interruttore della variante compatta 12417.
    pub(super) fn control_action(&self, index: usize) -> Act {
        let control = self.template.controls.get(index);
        if self.template.id == 12395 && control.map(|control| control.id) == Some(2311) {
            Act::ForecastToggle
        } else {
            Act::TemplateControl(index)
        }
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
                && display_text(self.template.id, control).contains(fragment)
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

    /// Popola una LISTBOX con righe vere. La selezione resta sulla riga già
    /// scelta, se esiste ancora; altrimenti passa alla prima.
    pub(super) fn set_list_rows(&mut self, id: i64, rows: &[String]) {
        if let Some(index) = self.control_index(id) {
            if let Some(value) = self.values.get_mut(index) {
                *value = rows.join("\n");
            }
            if let Some(slot) = self.list_rows.get_mut(index) {
                *slot = rows.to_vec();
            }
            if let Some(selection) = self.list_selection.get_mut(index) {
                *selection = if rows.is_empty() {
                    None
                } else {
                    Some(selection.unwrap_or(0).min(rows.len() - 1))
                };
            }
        }
    }

    pub(super) fn list_len(&self, id: i64) -> usize {
        self.control_index(id)
            .and_then(|index| self.list_rows.get(index))
            .map(|rows| rows.len())
            .unwrap_or(0)
    }

    pub(super) fn selected_list_row(&self, id: i64) -> Option<usize> {
        self.control_index(id)
            .and_then(|index| self.list_selection.get(index).copied().flatten())
    }

    pub(super) fn select_list_row(&mut self, id: i64, row: usize) -> bool {
        let Some(index) = self.control_index(id) else {
            return false;
        };
        let len = self.list_rows.get(index).map(|rows| rows.len()).unwrap_or(0);
        if row >= len {
            return false;
        }
        if let Some(selection) = self.list_selection.get_mut(index) {
            *selection = Some(row);
        }
        self.focus = Some(index);
        true
    }

    /// Sposta la scelta di `delta` righe, senza uscire dall'elenco.
    pub(super) fn move_list_selection(&mut self, id: i64, delta: i32) -> bool {
        let len = self.list_len(id);
        if len == 0 {
            return false;
        }
        let current = self.selected_list_row(id).unwrap_or(0) as i32;
        let next = (current + delta).clamp(0, len as i32 - 1) as usize;
        self.select_list_row(id, next)
    }

    /// Porta il fuoco sul controllo senza cambiarne il valore.
    pub(super) fn focus_control(&mut self, index: usize) {
        if index < self.template.controls.len() {
            self.focus = Some(index);
        }
    }

    /// Controllo attualmente in fuoco: Invio lo attiva nelle finestre che non
    /// hanno un pulsante predefinito (per esempio la scelta 12345).
    pub(super) fn focus_index(&self) -> Option<usize> {
        self.focus
    }

    /// Riga di stato della procedura: nome del prestito e tasso vero, senza
    /// aggiungere testo dentro i controlli originali (che hanno altezza fissa).
    pub(super) fn set_footer(&mut self, footer: impl Into<String>) {
        self.custom_footer = Some(footer.into());
    }

    pub(super) fn is_wired(&self) -> bool {
        self.wired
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
        let label = display_text(self.template.id, control);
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
            if self.data_view {
                return Some(Press::Message(
                    "Questa finestra mostra dati reali in sola lettura: usare Chiudi per tornare alla pagina."
                        .into(),
                ));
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
            let label = display_text(self.template.id, control).to_lowercase();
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
                    && !display_text(self.template.id, control).trim().is_empty()
                    && !display_text(self.template.id, control)
                        .to_lowercase()
                        .contains("predefinite")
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

    /// Apre un template popolato con dati calcolati (previsione del saldo).
    pub(super) fn open_data_template_id(&mut self, id: i64) -> bool {
        match dialogs_data::template(id) {
            Some(template) => {
                self.template = Some(TemplateDialog::new_data_view(template));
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
        let mut investment_advance = false;
        let mut portfolio_shares_confirm = false;
        let mut portfolio_delete_select = false;
        let mut portfolio_delete_confirm = false;
        let mut portfolio_accounts_toggle = false;
        let mut portfolio_accounts_enter = false;
        let mut loan_choice_button = None;
        let mut loan_rate_preview = false;
        let mut loan_payment_preview = false;
        let mut loan_rate_apply = false;
        let mut loan_rename_confirm = false;
        let mut list_moved = false;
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
                0x26 => {
                    let list_id = if dialog.template_id() == 25604 { 1005 } else { 2032 };
                    list_moved = dialog.move_list_selection(list_id, -1);
                    changed = true;
                }
                0x28 => {
                    let list_id = if dialog.template_id() == 25604 { 1005 } else { 2032 };
                    list_moved = dialog.move_list_selection(list_id, 1);
                    changed = true;
                }
                0x20 if dialog.template_id() == 25604 => {
                    portfolio_accounts_toggle = true;
                    changed = true;
                }
                0x08 => {
                    dialog.backspace();
                    changed = true;
                }
                0x0D => {
                    if dialog.template_id() == 12348 {
                        loan_rate_preview = true;
                        changed = true;
                    } else if dialog.template_id() == 12347 && dialog.is_wired() {
                        loan_payment_preview = true;
                        changed = true;
                    } else if dialog.template_id() == 12346 {
                        loan_rate_apply = true;
                        changed = true;
                    } else if matches!(dialog.template_id(), 16168 | 16169) && dialog.is_wired() {
                        loan_rename_confirm = true;
                        changed = true;
                    } else if dialog.template_id() == 12345 && dialog.is_wired() {
                        loan_choice_button = dialog.focus_index();
                        changed = true;
                    } else if dialog.template_id() == 25604 {
                        portfolio_accounts_enter = true;
                        changed = true;
                    } else if dialog.template_id() == 25615 {
                        portfolio_shares_confirm = true;
                        changed = true;
                    } else if dialog.template_id() == 18437 && dialog.is_wired() {
                        portfolio_delete_select = true;
                        changed = true;
                    } else if dialog.template_id() == 25608 && dialog.is_wired() {
                        portfolio_delete_confirm = true;
                        changed = true;
                    } else if dialog.template_id() == 25600 {
                        investment_advance = true;
                        changed = true;
                    } else if let Some(index) = dialog.default_button() {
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
        if list_moved {
            self.refresh_portfolio_delete_summary();
        }
        if close {
            self.template = None;
            self.security = None;
            self.loan_pending = None;
        }
        if let Some(index) = loan_choice_button {
            self.loan_modify_button(index);
        } else if loan_rate_preview {
            self.loan_rate_preview();
        } else if loan_payment_preview {
            self.loan_payment_preview();
        } else if loan_rate_apply {
            self.loan_rate_apply();
        } else if loan_rename_confirm {
            self.loan_rename_confirm();
        } else if portfolio_accounts_toggle {
            self.portfolio_accounts_toggle_selected();
        } else if portfolio_accounts_enter {
            self.status =
                "Usare Spazio o il clic per includere/escludere un conto; le modifiche sono immediate."
                    .into();
        } else if portfolio_delete_select {
            self.portfolio_delete_select_confirm();
        } else if portfolio_delete_confirm {
            self.portfolio_delete_confirm();
        } else if portfolio_shares_confirm {
            self.portfolio_shares_confirm();
        } else if investment_advance {
            self.investment_choice_advance();
        } else if back {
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
        // Il cliente dei dialoghi originali è grigio-beige (233,229,217),
        // non il crema delle pagine: con il colore sbagliato ogni pixel del
        // dialogo risultava diverso anche quando il testo era corretto.
        fill(hdc, origin, HDR_BAND);
        hline(hdc, origin.left, origin.right, origin.top, 0x0060_6060);
        hline(hdc, origin.left, origin.right, origin.bottom - 1, 0x0060_6060);
        vline(hdc, origin.left, origin.top, origin.bottom, 0x0060_6060);
        vline(hdc, origin.right - 1, origin.top, origin.bottom, 0x0060_6060);

        // I template originali sono catturati nel solo cliente: niente barra
        // del titolo finta, che sposterebbe ogni controllo rispetto all'originale.
        let mut order: Vec<usize> = (0..template.controls.len()).collect();
        order.sort_by_key(|index| {
            if TemplateDialog::is_group(&template.controls[*index]) { 0 } else { 1 }
        });
        for index in order {
            let control = &template.controls[index];
            if control.style_bits & WS_VISIBLE == 0 {
                continue;
            }
            let (cx, mut cy, cw, mut ch) = template_control_box(template.id, control);
            if TemplateDialog::is_combo(control) {
                // Un COMBOBOX porta l'altezza della lista aperta; chiuso deve
                // occupare una sola riga, altrimenti copre le etichette sotto.
                ch = ch.min(14);
            }
            if cy < 0 {
                cy = 0;
            }
            let control_left = origin.left + (cx as f32 * scale) as i32;
            let control_top = body_top + (cy as f32 * scale) as i32;
            let control_right = control_left + (cw as f32 * scale) as i32;
            let control_bottom = control_top + (ch as f32 * scale) as i32;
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
            if class.contains("classbarnpenline") {
                // Il filetto originale è un controllo del template, non una
                // riga aggiunta a fondo finestra: disegnarlo alla sua y tiene
                // i pulsanti sotto la linea come nell'originale.
                hline(hdc, rect.left, rect.right, rect.top.max(body_top), HDR_EDGE);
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
                if TemplateDialog::is_radio(control) {
                    // I radio originali sono tondi; la casella quadrata è il
                    // segno più visibile che il dialogo non è quello vero.
                    circle(hdc, tick, WHITE, HDR_EDGE);
                    if dialog.checked[index] {
                        circle(
                            hdc,
                            Rect { left: tick.left + 4, top: tick.top + 4, right: tick.right - 4, bottom: tick.bottom - 4 },
                            INK,
                            INK,
                        );
                    }
                } else {
                    fill(hdc, tick, WHITE);
                    hline(hdc, tick.left, tick.right, tick.top, HDR_EDGE);
                    hline(hdc, tick.left, tick.right, tick.bottom - 1, HDR_EDGE);
                    vline(hdc, tick.left, tick.top, tick.bottom, HDR_EDGE);
                    vline(hdc, tick.right - 1, tick.top, tick.bottom, HDR_EDGE);
                    if dialog.checked[index] {
                        hline(hdc, tick.left + 3, tick.left + 6, tick.top + 7, INK);
                        hline(hdc, tick.left + 6, tick.left + 10, tick.top + 4, INK);
                    }
                }
                let room = (rect.right - tick.right - 6).max(30);
                let max_lines = (((rect.bottom - rect.top) / 12).max(1) as usize).min(3);
                if max_lines == 1 {
                    text(
                        hdc,
                        fonts,
                        tick.right + 4,
                        rect.top + 1,
                        &ellipsis(label, hdc, fonts, Style::Small, room),
                        Style::Small,
                        INK,
                    );
                } else {
                    for (row, line) in wrap_lines_style(hdc, fonts, label, room, max_lines, Style::Small)
                        .iter()
                        .enumerate()
                    {
                        text(
                            hdc,
                            fonts,
                            tick.right + 4,
                            rect.top + 1 + row as i32 * 12,
                            line,
                            Style::Small,
                            INK,
                        );
                    }
                }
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
                let label = ellipsis(label, hdc, fonts, Style::Body, (rect.right - rect.left - 8).max(10));
                let width = measure(hdc, fonts, Style::Body, &label);
                text(
                    hdc,
                    fonts,
                    rect.left + (rect.right - rect.left - width).max(2) / 2,
                    rect.top + (rect.bottom - rect.top - 14).max(0) / 2 + 1,
                    &label,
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
            if class.contains("moneytitle") {
                if !label.trim().is_empty() {
                    text(
                        hdc,
                        fonts,
                        rect.left + 1,
                        rect.top,
                        label,
                        Style::Bold,
                        INK,
                    );
                }
                // Il titolo della previsione completa è l'interruttore della
                // variante compatta originale 12417.
                let action = dialog.control_action(index);
                if action == Act::ForecastToggle {
                    hits.add_labeled(
                        rect.left,
                        rect.top,
                        rect.right,
                        rect.bottom,
                        action,
                        "Visualizza i dettagli della previsione",
                    );
                }
                continue;
            }
            if class == "static" || class.contains("static") {
                if !label.trim().is_empty() {
                    let room = (rect.right - rect.left - 4).max(20);
                    // `{{fnts=6}}` è il titolo del passo della procedura:
                    // nell'originale è più grande e in grassetto, non una
                    // normale etichetta da 8 pt.
                    let heading = control.text.contains("{{fnts=6}}");
                    let style = if heading { Style::Bold } else { Style::Small };
                    let line_h = if heading { 15 } else { 12 };
                    let max_lines = (((rect.bottom - rect.top) / line_h).max(1) as usize).min(12);
                    if max_lines == 1 {
                        // Etichetta di una riga: il testo lungo si accorcia
                        // con i puntini invece di invadere il campo sotto.
                        text(
                            hdc,
                            fonts,
                            rect.left + 1,
                            rect.top + 1,
                            &ellipsis(label, hdc, fonts, style, room),
                            style,
                            INK,
                        );
                    } else {
                        for (row, line) in wrap_lines_style(hdc, fonts, label, room, max_lines, style)
                            .iter()
                            .take(max_lines)
                            .enumerate()
                        {
                            text(
                                hdc,
                                fonts,
                                rect.left + 1,
                                rect.top + 1 + row as i32 * line_h,
                                line,
                                style,
                                INK,
                            );
                        }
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
                let rows = &dialog.list_rows[index];
                if rows.is_empty() {
                    text(
                        hdc,
                        fonts,
                        rect.left + 3,
                        rect.top + 2,
                        "Nessun elemento",
                        Style::Small,
                        0x008E_949E,
                    );
                    continue;
                }
                let row_h = 13;
                let visible = ((rect.bottom - rect.top - 4) / row_h).max(1) as usize;
                let selected = dialog.list_selection[index];
                for (row, line) in rows.iter().enumerate().take(visible) {
                    let row_top = rect.top + 2 + row as i32 * row_h;
                    if Some(row) == selected {
                        fill(
                            hdc,
                            Rect { left: rect.left + 2, top: row_top, right: rect.right - 2, bottom: row_top + row_h - 1 },
                            HEAD_BLUE,
                        );
                    }
                    text(
                        hdc,
                        fonts,
                        rect.left + 4,
                        row_top + 1,
                        &ellipsis(line, hdc, fonts, Style::Small, rect.right - rect.left - 8),
                        Style::Small,
                        if Some(row) == selected { WHITE } else { INK },
                    );
                    hits.add_labeled(
                        rect.left + 2,
                        row_top,
                        rect.right - 2,
                        row_top + row_h - 1,
                        Act::TemplateListItem(index, row),
                        "Voce dell'elenco della finestra",
                    );
                }
                continue;
            }
            // Righe, pittogrammi e classi non riprodotte restano invisibili:
            // meglio niente che un rettangolo che finge di essere un controllo.
        }

        // I quattro passi della modifica prestito non portano i pulsanti nel
        // RT_DIALOG: nell'originale sono il footer standard della procedura.
        // Senza di essi la scheda sembra un modulo senza uscita.
        if matches!(template.id, 12345 | 12346 | 12347 | 12348) {
            let targets: (Option<i64>, Option<i64>) = match template.id {
                12345 => (None, Some(12346)),
                12346 => (Some(12345), Some(12347)),
                12347 => (Some(12346), Some(12348)),
                12348 => (Some(12347), None),
                _ => (None, None),
            };
            let by = origin.bottom - 30;
            hline(hdc, origin.left + 8, origin.right - 8, by - 6, HDR_EDGE);
            let width = 70;
            let gap = 5;
            let cancel_left = origin.right - 10 - width;
            let next_left = cancel_left - gap - width;
            let back_left = next_left - gap - width;
            let mut button = |left: i32, label: &str, action: Option<Act>| {
                let rect = Rect { left, top: by, right: left + width, bottom: by + 18 };
                fill(hdc, rect, if action.is_some() { WHITE } else { 0x00E8_E8E8 });
                hline(hdc, rect.left, rect.right, rect.top, HDR_EDGE);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, HDR_EDGE);
                vline(hdc, rect.left, rect.top, rect.bottom, HDR_EDGE);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, HDR_EDGE);
                let ink = if action.is_some() { INK } else { 0x008E_949E };
                let text_width = measure(hdc, fonts, Style::Body, label);
                text(hdc, fonts, left + (width - text_width).max(2) / 2, by + 2, label, Style::Body, ink);
                if let Some(action) = action {
                    hits.add_labeled(left, by, left + width, by + 18, action, "Pulsante della procedura");
                }
            };
            button(back_left, "< Indietro", targets.0.map(Act::TemplateOpen));
            button(next_left, "Avanti >", targets.1.map(Act::TemplateOpen));
            button(cancel_left, "Annulla", Some(Act::TemplateClose));
        }

        // Il fuoco si vede: un filetto blu sotto il campo scelto.
        if let Some(index) = dialog.focus {
            if let Some(control) = template.controls.get(index) {
                let (cx, cy, cw, ch) = template_control_box(template.id, control);
                let control_left = origin.left + (cx as f32 * scale) as i32;
                let control_top = body_top + (cy as f32 * scale) as i32;
                let control_right = control_left + (cw as f32 * scale) as i32;
                let control_bottom = control_top + (ch as f32 * scale) as i32;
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

/// Geometria dei controlli. Il dump della 12347 ha due campi e due etichette
/// nello stesso punto (13146/13149 e 13436/13437): sono varianti alternative
/// dell'originale, ma il nostro flusso usa entrambi. Qui vengono distanziate
/// in due righe, senza toccare il resto della finestra.
fn template_control_box(template_id: i64, control: &TemplateControl) -> (i32, i32, i32, i32) {
    if template_id == 12347 {
        return match control.id {
            13436 => (187, 36, 77, 10),
            13437 => (85, 68, 99, 8),
            13146 => (187, 52, 76, 12),
            13149 => (187, 68, 76, 12),
            13119 => (85, 84, 103, 8),
            1067 => (189, 84, 75, 8),
            13450 => (189, 94, 75, 8),
            _ => (control.x, control.y, control.w, control.h),
        };
    }
    (control.x, control.y, control.w, control.h)
}

fn template_layout(template: &DialogTemplate, client: Rect) -> TemplateLayout {
    // I dialoghi originali a 96 DPI usano 1,5 px per DLU (Tahoma 8).
    // La barra del titolo non fa parte del cliente catturato; il footer
    // originale è di 27 px e contiene i pulsanti del template.
    const FOOTER_H: i32 = 27;
    let max_w = (client.right - 80).max(200) as f32;
    let max_h = (client.bottom - 100).max(160) as f32;
    let by_w = max_w / template.w.max(1) as f32;
    let by_h = max_h / template.h.max(1) as f32;
    let scale = 1.5_f32.min(by_w).min(by_h).max(0.7);
    let content_height = (template.h as f32 * scale) as i32;
    let width = (template.w as f32 * scale) as i32;
    let height = content_height + FOOTER_H;
    let left = (client.right - width) / 2;
    let top = (client.bottom - height) / 2;
    TemplateLayout {
        scale,
        origin: Rect { left, top, right: left + width, bottom: top + height },
        body_top: top,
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
