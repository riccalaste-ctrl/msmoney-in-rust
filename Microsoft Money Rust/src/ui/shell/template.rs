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
const IDS_DISCLAIMER: &str = "<b>Nota</b>: i servizi bancari in linea, l'intermediazione, la domiciliazione e i servizi di pagamenti elettronici a cui si accede attraverso Cifra sono forniti da istituti finanziari indipendenti, unici responsabili dei servizi offerti all'utente. Cifra declina ogni responsabilità per i servizi offerti e non sostiene o consiglia alcun istituto finanziario.";
const CONTO_NON_TENUTO: &str =
    "&Conto non tenuto presso una banca, una società finanziaria o un altro istituto finanziario.";

fn resolved_text(template_id: i64, control: &TemplateControl) -> String {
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
    text = strip_template_tokens(&text);
    text.replace("%s", "…").replace("%d", "…")
}

/// Titolo della finestra senza i segnaposto che il runtime originale
/// riempiva (`%1`): «Aggiorna conto pensionistico: %1» resta leggibile come
/// «Aggiorna conto pensionistico», senza un `%1` che sembra un guasto.
pub(super) fn clean_title(raw: &str) -> String {
    let mut text = dialogs_catalog::visible_text(raw);
    for slot in ["%1", "%2", "%3", "%4", "%s", "%d"] {
        text = text.replace(slot, "");
    }
    text.trim()
        .trim_end_matches(&[':', '·', '-', ' '][..])
        .trim()
        .to_string()
}

fn display_text(template_id: i64, control: &TemplateControl) -> String {
    let text = resolved_text(template_id, control);
    // Alcune risorse usano il nome della classe come testo segnaposto.
    let trimmed = text.trim();
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        // Descrizione risolta a runtime dall'originale: un'etichetta con
        // puntini tiene leggibile la casella o il radio, senza inventare testo.
        return "…".into();
    }
    let lower = trimmed.to_ascii_lowercase();
    let placeholder = matches!(
        lower.as_str(),
        "static" | "finto" | "widget" | "spin1" | "freq"
    ) || (lower.starts_with("button")
        && lower[6..].chars().all(|c| c.is_ascii_digit()))
        || lower.ends_with(" ctl")
        || lower.ends_with(" control")
        || lower == "datectl"
        || (!trimmed.is_empty() && trimmed.chars().all(|c| c == 'X' || c == 'x'));
    if placeholder {
        return String::new();
    }
    text
}

/// I valori dei campi del dump portano marcatori di formattazione
/// (`{{imes=5}}`, `{{fnts=2}}`) che il runtime originale interpretava. Qui non
/// sono contenuto: vanno tolti, altrimenti finiscono a video come testo.
fn strip_template_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find("}}") {
            Some(end) => rest = &after[end + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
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
    /// Voci delle caselle combinate: si scelgono dall'elenco, non si digitano.
    combo_rows: Vec<Vec<String>>,
    /// Chiave di ogni voce (id della categoria) e chiave scelta: due categorie
    /// omonime restano distinguibili anche se il testo è lo stesso.
    combo_ids: Vec<Vec<i64>>,
    combo_values: Vec<Option<i64>>,
    combo_open: Option<usize>,
    combo_filter: String,
    combo_highlight: usize,
    /// Controllo la cui voce è stata appena scelta: la procedura aggiorna le
    /// combo che dipendono da lui (categoria → sottocategoria).
    combo_picked: Option<usize>,
    /// Controlli che il flusso di prodotto toglie dalla vista (stato runtime
    /// dell'originale, non una proprietà del template).
    hidden: Vec<bool>,
    /// Controlli che la risorsa dà spenti ma che il flusso reale accende
    /// perché ha un valore calcolato (riga «Saldo finale» della sintesi).
    shown: Vec<bool>,
    /// Controlli che la procedura mostra ma non permette di usare (il testo
    /// dice «non disponibile»): restano al loro posto, si vedono grigi e non
    /// prendono né clic né fuoco, invece di sembrare caselle vive.
    disabled: Vec<bool>,
    focus: Option<usize>,
    /// Dove sta il cursore nel campo in fuoco, contato in caratteri. Si
    /// riparte dalla fine a ogni cambio di campo, come nelle caselle vere.
    caret: usize,
    /// Lo stesso indice, ma per il filtro della combo aperta: si digita e si
    /// corregge lì senza toccare il valore scelto.
    combo_caret: usize,
    /// Vero solo per le finestre che hanno una procedura dietro: le altre
    /// restano in sola visualizzazione e spiegano perché la conferma è spenta.
    wired: bool,
    /// Finestra popolata con dati reali ma senza scrittura (es. previsione).
    data_view: bool,
    /// Riga di stato propria della procedura (prestito scelto, tasso).
    custom_footer: Option<String>,
    /// Avviso breve da mostrare nella fascia della procedura.
    notice: Option<String>,
    /// Font del corpo derivati dal DS_SETFONT della risorsa.
    fonts: Fonts,
    /// Interlinea del corpo derivata dalla misura del font, non globale.
    line_h: i32,
}

impl Drop for TemplateDialog {
    fn drop(&mut self) {
        // Ogni dialogo crea i propri font GDI. Senza questa pulizia le prove
        // che aprono centinaia di template esauriscono la quota GDI del
        // processo e le finestre Win32 successive non si possono creare.
        self.fonts.delete();
    }
}

/// Lunghezza del testo in caratteri, la stessa unità del cursore.
fn caret_len(text: &str) -> usize {
    text.chars().count()
}

/// Posizione in byte dell'indice di cursore (contato in caratteri): un solo
/// modo di tradurre l'indice in un taglio, così accenti ed emoji non spostano
/// il cursore di un carattere sbagliato.
fn caret_byte(text: &str, caret: usize) -> usize {
    text.char_indices()
        .nth(caret)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

/// Editing testuale condiviso: lo usano sia il filtro delle combo sia i campi
/// dei dialoghi, così i tasti si comportano allo stesso modo in tutti e due.
fn text_insert(text: &mut String, caret: &mut usize, ch: char) {
    if caret_len(text) >= 240 {
        return;
    }
    let at = caret_byte(text, *caret);
    text.insert(at, ch);
    *caret += 1;
}

fn text_backspace(text: &mut String, caret: &mut usize) -> bool {
    if *caret == 0 {
        return false;
    }
    let start = caret_byte(text, *caret - 1);
    let end = caret_byte(text, *caret);
    text.replace_range(start..end, "");
    *caret -= 1;
    true
}

/// Cancella il carattere che sta sotto il cursore (tasto Canc).
fn text_delete(text: &mut String, caret: &mut usize) -> bool {
    if *caret >= caret_len(text) {
        return false;
    }
    let start = caret_byte(text, *caret);
    let end = caret_byte(text, *caret + 1);
    text.replace_range(start..end, "");
    true
}

fn text_move(text: &str, caret: &mut usize, delta: isize) -> bool {
    let len = caret_len(text) as isize;
    let next = (*caret as isize + delta).clamp(0, len) as usize;
    let moved = next != *caret;
    *caret = next;
    moved
}

fn text_edge(text: &str, caret: &mut usize, end: bool) -> bool {
    let next = if end { caret_len(text) } else { 0 };
    let moved = next != *caret;
    *caret = next;
    moved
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
        let combo_rows = vec![Vec::new(); template.controls.len()];
        let combo_ids = vec![Vec::new(); template.controls.len()];
        let fonts = Fonts::from_template(
            &template.font,
            template.font_size,
            template.font_weight as i32,
            template.font_italic,
            template.font_charset,
        );
        let line_h = if template.font_weight == 0 {
            11
        } else {
            ((template.font_size * 96.0 / 72.0).round() as i32 + 2).max(11)
        };
        TemplateDialog {
            template,
            values,
            checked,
            list_rows,
            list_selection,
            combo_rows,
            combo_ids,
            combo_values: vec![None; template.controls.len()],
            combo_open: None,
            combo_filter: String::new(),
            combo_highlight: 0,
            combo_picked: None,
            hidden: vec![false; template.controls.len()],
            shown: vec![false; template.controls.len()],
            disabled: vec![false; template.controls.len()],
            focus: None,
            caret: 0,
            combo_caret: 0,
            wired,
            data_view: false,
            custom_footer: None,
            notice: None,
            fonts,
            line_h,
        }
    }

    /// Indice del controllo con quell'id originale, per non legare il wizard
    /// all'ordine dei controlli nel dump.
    pub(super) fn control_index(&self, id: i64) -> Option<usize> {
        self.template
            .controls
            .iter()
            .position(|control| control.id == id)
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
        self.template
            .controls
            .iter()
            .enumerate()
            .find_map(|(index, control)| {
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

    /// Nasconde un controllo che l'originale toglie in questo stato (per
    /// esempio la registrazione in linea di un prodotto già registrato).
    pub(super) fn set_hidden_by_id(&mut self, id: i64, hidden: bool) {
        if let Some(index) = self.control_index(id) {
            if let Some(value) = self.hidden.get_mut(index) {
                *value = hidden;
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

    /// Popola una casella combinata con testo e chiave. Il valore già scelto
    /// resta: aprire il passo non deve cancellare la scelta fatta tornando
    /// indietro.
    pub(super) fn set_combo_rows(&mut self, id: i64, rows: &[(String, i64)], selected: Option<i64>) {
        if let Some(index) = self.control_index(id) {
            if let Some(slot) = self.combo_rows.get_mut(index) {
                *slot = rows.iter().map(|(label, _)| label.clone()).collect();
            }
            if let Some(slot) = self.combo_ids.get_mut(index) {
                *slot = rows.iter().map(|(_, key)| *key).collect();
            }
            if let Some(slot) = self.combo_values.get_mut(index) {
                *slot = selected;
            }
            // La casella chiusa mostra l'etichetta della voce scelta: id e
            // testo si impostano insieme, così non possono divergere. Una
            // chiave che non è più nell'elenco non lascia il vecchio nome.
            if let Some(slot) = self.values.get_mut(index) {
                *slot = selected
                    .and_then(|key| {
                        rows.iter()
                            .find(|(_, other)| *other == key)
                            .map(|(label, _)| label.clone())
                    })
                    .unwrap_or_default();
            }
        }
    }

    pub(super) fn combo_selected_id(&self, id: i64) -> Option<i64> {
        self.control_index(id)
            .and_then(|index| self.combo_values.get(index).copied().flatten())
    }

    /// Sceglie una voce per chiave dentro l'elenco già caricato: id ed
    /// etichetta si muovono insieme, come nella scelta con il mouse.
    pub(super) fn set_combo_selection(&mut self, id: i64, key: Option<i64>) {
        let Some(index) = self.control_index(id) else {
            return;
        };
        if let Some(slot) = self.combo_values.get_mut(index) {
            *slot = key;
        }
        let label = key.and_then(|key| {
            let ids = self.combo_ids.get(index)?;
            let rows = self.combo_rows.get(index)?;
            let position = ids.iter().position(|other| *other == key)?;
            rows.get(position).cloned()
        });
        if let Some(slot) = self.values.get_mut(index) {
            *slot = label.unwrap_or_default();
        }
    }

    pub(super) fn combo_len(&self, id: i64) -> usize {
        self.control_index(id)
            .and_then(|index| self.combo_rows.get(index))
            .map(|rows| rows.len())
            .unwrap_or(0)
    }

    /// Voci visibili con il filtro digitato: la freccia apre un elenco, il
    /// testo restringe le scelte ma non ne inventa una.
    fn combo_visible(&self, index: usize) -> Vec<(String, i64)> {
        let filter = self.combo_filter.to_lowercase();
        let ids = self.combo_ids.get(index);
        self.combo_rows
            .get(index)
            .map(|rows| {
                rows.iter()
                    .enumerate()
                    .filter(|(_, row)| row.to_lowercase().contains(&filter))
                    .map(|(position, row)| {
                        let key = ids.and_then(|ids| ids.get(position)).copied().unwrap_or(0);
                        (row.clone(), key)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Con un nome scritto per intero la riga esatta è quella evidenziata,
    /// anche quando altre voci lo contengono.
    fn reset_combo_highlight(&mut self) {
        let Some(index) = self.combo_open else {
            return;
        };
        let rows = self.combo_visible(index);
        let filter = self.combo_filter.trim().to_lowercase();
        self.combo_highlight = rows
            .iter()
            .position(|(row, _)| row.to_lowercase() == filter)
            .unwrap_or(0);
    }

    fn move_combo_highlight(&mut self, delta: i32) {
        let Some(index) = self.combo_open else {
            return;
        };
        let len = self.combo_visible(index).len();
        if len == 0 {
            return;
        }
        self.combo_highlight = (self.combo_highlight as i32 + delta).clamp(0, len as i32 - 1) as usize;
    }

    /// Sceglie una voce visibile: id ed etichetta si scrivono insieme, così
    /// la casella chiusa non può mostrare un testo diverso dal valore salvato.
    fn pick_combo_row(&mut self, index: usize, row: usize) {
        let rows = self.combo_visible(index);
        let Some((value, key)) = rows.get(row).cloned() else {
            return;
        };
        if let Some(slot) = self.values.get_mut(index) {
            *slot = value;
        }
        if let Some(slot) = self.combo_values.get_mut(index) {
            *slot = Some(key);
        }
        self.close_combo();
        self.combo_picked = Some(index);
        self.focus = Some(index);
    }

    /// Sceglie la voce evidenziata. Con un filtro che non trova nulla non c'è
    /// niente da scegliere: l'elenco resta aperto e il valore non cambia.
    fn pick_combo_highlight(&mut self) {
        let Some(index) = self.combo_open else {
            return;
        };
        if self.combo_visible(index).is_empty() {
            return;
        }
        self.pick_combo_row(index, self.combo_highlight);
    }

    /// Tasti dell'elenco aperto: frecce per scorrere, Invio per scegliere,
    /// Esc per chiudere solo l'elenco. Restituisce true se il tasto è stato
    /// consumato dall'elenco.
    fn combo_key(&mut self, key: usize) -> bool {
        match key {
            // Esc chiude solo l'elenco: la voce scelta resta quella di prima
            // e il filtro non resta a schermo.
            0x1B => {
                self.close_combo();
                true
            }
            0x28 => {
                self.move_combo_highlight(1);
                true
            }
            0x26 => {
                self.move_combo_highlight(-1);
                true
            }
            0x0D => {
                self.pick_combo_highlight();
                true
            }
            _ => false,
        }
    }

    pub(super) fn take_combo_picked(&mut self) -> Option<usize> {
        self.combo_picked.take()
    }

    /// Clic su una voce dell'elenco aperto.
    pub(super) fn pick_combo_list_item(&mut self, index: usize, row: usize) -> bool {
        if self.combo_open != Some(index) {
            return false;
        }
        self.pick_combo_row(index, row);
        true
    }

    /// Chiude l'elenco senza scegliere: il testo digitato come filtro se ne
    /// va con lui, e la casella torna a mostrare la voce già scelta. Senza
    /// questa pulizia il filtro restava a schermo e sembrava un valore.
    pub(super) fn close_combo(&mut self) -> bool {
        self.combo_filter.clear();
        self.combo_caret = 0;
        self.combo_open.take().is_some()
    }

    /// Combo in fuoco, se c'è: il punto unico da cui si apre l'elenco, sia
    /// dal clic sia dalla tastiera.
    fn combo_focus(&self) -> Option<usize> {
        let index = self.focus?;
        let control = self.template.controls.get(index)?;
        Self::is_combo(control).then_some(index)
    }

    /// Apre l'elenco della combo in fuoco, se c'è: la strada unica usata dalle
    /// frecce e dalla digitazione. Vero se ha aperto qualcosa.
    fn open_focused_combo(&mut self) -> bool {
        let Some(index) = self.combo_focus() else {
            return false;
        };
        self.open_combo(index);
        true
    }

    /// Apre l'elenco con il filtro vuoto e l'evidenziazione sulla voce già
    /// scelta: chi apre vede subito quale valore è impegnato.
    fn open_combo(&mut self, index: usize) {
        self.focus = Some(index);
        self.combo_open = Some(index);
        self.combo_filter.clear();
        self.combo_caret = 0;
        let selected = self.combo_values.get(index).copied().flatten();
        self.combo_highlight = selected
            .and_then(|id| {
                self.combo_ids
                    .get(index)?
                    .iter()
                    .position(|other| *other == id)
            })
            .unwrap_or(0);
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
        let len = self
            .list_rows
            .get(index)
            .map(|rows| rows.len())
            .unwrap_or(0);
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

    /// Porta il fuoco sul controllo senza cambiarne il valore; il cursore va
    /// in fondo al testo, come quando si clicca un campo nuovo.
    pub(super) fn focus_control(&mut self, index: usize) {
        if index < self.template.controls.len() {
            self.focus = Some(index);
            self.caret_to_end();
        }
    }

    /// Campo in fuoco che accetta testo: esclusi la combo aperta (lì il testo
    /// è il filtro dell'elenco) e i campi che la procedura tiene in sola
    /// lettura.
    fn text_focus(&self) -> Option<usize> {
        if self.combo_open.is_some() {
            return None;
        }
        let index = self.focus?;
        if self.is_disabled(index) {
            return None;
        }
        let control = self.template.controls.get(index)?;
        if self.read_only_wizard_field(control.id) {
            return None;
        }
        (Self::is_edit(control) || wizard_edit_field(self.template.id, control)).then_some(index)
    }

    fn caret_to_end(&mut self) {
        if let Some(index) = self.focus {
            self.caret = self
                .values
                .get(index)
                .map(|value| value.chars().count())
                .unwrap_or(0);
        }
    }

    /// Testo che si sta modificando e indice del suo cursore: il filtro della
    /// combo aperta oppure il campo in fuoco. Un solo punto decide quale, così
    /// i tasti non hanno due implementazioni.
    fn editing_text(&mut self) -> Option<(&mut String, &mut usize)> {
        if self.combo_open.is_some() {
            return Some((&mut self.combo_filter, &mut self.combo_caret));
        }
        let index = self.text_focus()?;
        Some((&mut self.values[index], &mut self.caret))
    }

    /// Spazio sul controllo in fuoco: solo caselle di spunta e radio si
    /// cambiano da tastiera, e solo quella che ha davvero il fuoco. Vero se
    /// qualcosa è cambiato (il disegno va rifatto).
    fn toggle_focused(&mut self) -> bool {
        let Some(index) = self.focus else {
            return false;
        };
        let toggleable = self
            .template
            .controls
            .get(index)
            .map(|control| Self::is_check(control) || Self::is_radio(control))
            .unwrap_or(false);
        if !toggleable {
            return false;
        }
        self.toggle(index);
        true
    }

    /// Sposta il cursore di `delta` caratteri restando nel testo editato.
    fn caret_move(&mut self, delta: isize) -> bool {
        let Some((text, caret)) = self.editing_text() else {
            return false;
        };
        text_move(text, caret, delta)
    }

    fn caret_edge(&mut self, end: bool) -> bool {
        let Some((text, caret)) = self.editing_text() else {
            return false;
        };
        text_edge(text, caret, end)
    }

    /// Cancella il carattere che sta sotto il cursore (tasto Canc).
    fn delete_at_caret(&mut self) -> bool {
        let deleted = match self.editing_text() {
            Some((text, caret)) => text_delete(text, caret),
            None => false,
        };
        if deleted && self.combo_open.is_some() {
            self.reset_combo_highlight();
        }
        deleted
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

    pub(super) fn set_notice(&mut self, notice: impl Into<String>) {
        self.notice = Some(notice.into());
    }

    #[cfg(test)]
    pub(super) fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    pub(super) fn is_wired(&self) -> bool {
        self.wired
    }

    /// Etichetta del radio scelto, senza l'eventuale `&` dell'acceleratore.
    pub(super) fn selected_radio_label(&self) -> Option<String> {
        self.template
            .controls
            .iter()
            .enumerate()
            .find_map(|(index, control)| {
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

    /// Rende visibile un controllo che la risorsa dà spento. Serve alla
    /// sintesi del prestito: la riga «Saldo finale» è nascosta nel dump del
    /// passo, ma il nostro piano la calcola e va mostrata.
    pub(super) fn show_by_id(&mut self, id: i64) {
        if let Some(index) = self.template.controls.iter().position(|c| c.id == id) {
            self.hidden[index] = false;
            self.shown[index] = true;
        }
    }

    /// Toglie dalla vista un controllo che la risorsa dà acceso: il dump del
    /// passo conserva caselle di varianti che il flusso vero non mostra e che,
    /// senza etichetta, sembrano errori di impaginazione.
    pub(super) fn hide_by_id(&mut self, id: i64) {
        if let Some(index) = self.template.controls.iter().position(|c| c.id == id) {
            self.hidden[index] = true;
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
        // Il testo d'azione resta quello risolto: un campo del dump con nome
        // segnaposto è comunque un controllo premibile e conserva la sua
        // risposta, anche se a video l'etichetta viene ripulita.
        let label = resolved_text(self.template.id, control);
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
        let label = if label.trim().is_empty() {
            "conferma"
        } else {
            label.as_str()
        };
        Some(Press::Message(format!(
            "Pulsante «{label}»: la finestra originale mostra i controlli veri ma non è ancora cablata ai dati; la conferma è disattivata."
        )))
    }

    /// Spegne un controllo senza spostarlo: la geometria resta quella del
    /// dump, cambia solo come si vede e come risponde alla tastiera. Serve ai
    /// valori che la procedura mostra ma non lascia modificare (la data del
    /// passo «Programmazione pagamenti»).
    pub(super) fn disable_by_id(&mut self, id: i64) {
        if let Some(index) = self.control_index(id) {
            self.disabled[index] = true;
        }
    }

    fn is_disabled(&self, index: usize) -> bool {
        self.disabled.get(index).copied().unwrap_or(false)
    }

    pub(super) fn toggle(&mut self, index: usize) {
        // Un controllo spento non si accende: il clic lo dice e non cambia
        // niente, invece di far credere che la scelta sia stata presa.
        if self.is_disabled(index) {
            self.set_notice("Questa scelta non è disponibile in questa procedura.");
            return;
        }
        if let Some(control) = self.template.controls.get(index) {
            if Self::is_combo(control) {
                if self.combo_open == Some(index) {
                    self.close_combo();
                } else {
                    self.open_combo(index);
                }
                return;
            }
            // Un radio già scelto resta scelto: ripremerlo non lascia il
            // gruppo senza scelta, che è lo stato che l'originale non ha.
            if Self::is_radio(control) && self.checked[index] {
                self.focus = Some(index);
                return;
            }
        }
        if let Some(value) = self.checked.get_mut(index) {
            *value = !*value;
        }
        self.focus = Some(index);
        self.caret_to_end();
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
        // Cambiare campo chiude l'elenco aperto: il filtro non segue il
        // cursore nel campo successivo.
        self.close_combo();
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
            if (Self::focusable(&self.template.controls[index])
                || wizard_edit_field(self.template.id, &self.template.controls[index]))
                && self.template.controls[index].style_bits & WS_VISIBLE != 0
                && !self.hidden[index]
                && !self.disabled[index]
                && !suppress_overlaps(self.template, self)[index]
            {
                self.focus = Some(index);
                self.caret_to_end();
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
            let label = resolved_text(self.template.id, control).to_lowercase();
            if label.contains("ok") || label.contains("avanti") || label.contains("fine") {
                return Some(index);
            }
            if marked.is_none() && control.style_bits & 1 != 0 {
                marked = Some(index);
            }
        }
        marked.or_else(|| {
            self.template
                .controls
                .iter()
                .enumerate()
                .find_map(|(index, control)| {
                    if Self::is_button(control)
                        && !Self::is_check(control)
                        && !Self::is_radio(control)
                        && !resolved_text(self.template.id, control).trim().is_empty()
                        && !resolved_text(self.template.id, control)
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
        // Su una combo chiusa il tasto apre l'elenco e agisce sul filtro: il
        // valore scelto non si tocca mai con la tastiera.
        if self.combo_open.is_none() {
            self.open_focused_combo();
        }
        let Some((text, caret)) = self.editing_text() else {
            return;
        };
        if text_backspace(text, caret) && self.combo_open.is_some() {
            self.reset_combo_highlight();
        }
    }

    fn read_only_wizard_field(&self, id: i64) -> bool {
        matches!((self.template.id, id), (12326, 13416) | (12342, 13176))
    }

    fn type_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        // Il testo digitato è sempre un filtro: su una combo chiusa apre
        // l'elenco, e non tocca mai il valore che verrà salvato.
        if self.combo_open.is_none() {
            self.open_focused_combo();
        }
        let Some((text, caret)) = self.editing_text() else {
            return;
        };
        text_insert(text, caret, ch);
        if self.combo_open.is_some() {
            self.reset_combo_highlight();
        }
    }
}

impl Shell {
    pub(super) fn template_active(&self) -> bool {
        self.template.is_some()
    }

    pub(super) fn open_template_index(&mut self, index: usize) -> bool {
        match dialogs_data::templates().get(index) {
            Some(template) => {
                // Le pagine della procedura guidata del prestito non si
                // aprono a vuoto dal catalogo: lo stato del wizard (importo,
                // tasso, durata, rata, saldo) è quello in cui l'utente le vede.
                if super::fase1a::LOAN_IDS.contains(&template.id) {
                    return self.open_fase1a(template.id);
                }
                self.template = Some(TemplateDialog::new(template));
                true
            }
            None => {
                self.status =
                    format!("Finestra originale all'indice {index} non trovata nel catalogo.");
                false
            }
        }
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

    /// Apre un template scelto per posizione nel catalogo. Serve agli id che
    /// esistono in piu' moduli (per esempio mnyagent:161 e mnyob99:161): il
    /// percorso applicativo deve poter scegliere il modulo, non il primo id.
    pub(super) fn open_wired_template_at(&mut self, index: usize) -> bool {
        match dialogs_data::templates().get(index) {
            Some(template) => {
                self.template = Some(TemplateDialog::new_wired(template));
                true
            }
            None => {
                self.status =
                    format!("Finestra originale all'indice {index} non trovata nel catalogo.");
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
        // L'elenco aperto di una combo consuma frecce, Invio ed Esc: il resto
        // della finestra non deve reagire a un tasto destinato alla scelta.
        let combo_pick = {
            let Some(dialog) = self.template.as_mut() else {
                return false;
            };
            if dialog.combo_open.is_some() && dialog.combo_key(key) {
                Some(dialog.take_combo_picked())
            } else {
                None
            }
        };
        if let Some(picked) = combo_pick {
            if picked.is_some() {
                self.after_loan_combo_pick();
            }
            return true;
        }
        let mut close = false;
        let mut confirm = false;
        let mut back = false;
        let mut fase1a_confirm = false;
        let mut fase1a_back = false;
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
            let fase1a = fase1a::handles(dialog.template_id());
            match key {
                0x1B => {
                    close = true;
                    changed = true;
                }
                0x09 => {
                    dialog.next_focus(true);
                    changed = true;
                }
                // Cursore dentro i campi di testo: frecce, Home/Fine, Canc.
                // Fuori da un campo (o in una combo aperta) non fanno nulla.
                0x25 => changed = dialog.caret_move(-1),
                0x27 => changed = dialog.caret_move(1),
                0x24 => changed = dialog.caret_edge(false),
                0x23 => changed = dialog.caret_edge(true),
                0x2E => changed = dialog.delete_at_caret(),
                // Su una combo chiusa le frecce aprono l'elenco (con la voce
                // scelta in evidenza); aperto, lo consuma `combo_key` sopra.
                0x26 | 0x28 if dialog.combo_open.is_none() && dialog.combo_focus().is_some() => {
                    dialog.open_focused_combo();
                    changed = true;
                }
                0x26 => {
                    let list_id = if dialog.template_id() == 25604 {
                        1005
                    } else {
                        2032
                    };
                    list_moved = dialog.move_list_selection(list_id, -1);
                    changed = true;
                }
                0x28 => {
                    let list_id = if dialog.template_id() == 25604 {
                        1005
                    } else {
                        2032
                    };
                    list_moved = dialog.move_list_selection(list_id, 1);
                    changed = true;
                }
                0x20 if dialog.template_id() == 25604 => {
                    portfolio_accounts_toggle = true;
                    changed = true;
                }
                // Spazio cambia la casella (o il radio) che ha il fuoco: le
                // altre non si toccano, e in un campo di testo non fa nulla.
                0x20 => changed = dialog.toggle_focused(),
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
                                if fase1a {
                                    fase1a_back = true;
                                } else {
                                    back = true;
                                }
                                changed = true;
                            }
                            Some(Press::Confirm) => {
                                if fase1a {
                                    fase1a_confirm = true;
                                } else {
                                    confirm = true;
                                }
                                changed = true;
                            }
                            Some(Press::Message(text)) => {
                                if fase1a {
                                    fase1a_confirm = true;
                                } else {
                                    message = Some(text);
                                }
                                changed = true;
                            }
                            None => {}
                        }
                    } else if fase1a {
                        // I passi del wizard 1A.1 che non portano un pulsante
                        // Avanti nel template avanzano con Invio, come la
                        // finestra originale che li conteneva.
                        fase1a_confirm = true;
                        changed = true;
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
            self.loan_wizard = None;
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
        } else if fase1a_back {
            self.fase1a_back();
        } else if fase1a_confirm {
            self.fase1a_confirm();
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
        drop(dialog);
        self.refresh_loan_expenses_preview();
        true
    }

    /// Disegna la finestra sopra la pagina. I rettangoli della pagina vengono
    /// spenti: il dialogo è modale, come nell'originale.
    pub(super) fn paint_template(&mut self, hdc: Hdc, client: Rect) {
        self.refresh_loan_expenses_preview();
        let Some(dialog) = &self.template else {
            return;
        };
        paint_template_dialog(hdc, client, dialog, &mut self.hits);
    }
}

/// Disegna una finestra del catalogo su `hdc`. È una funzione libera perché
/// il test del catalogo le dipinge tutte su un DC vero, senza una finestra:
/// così la verifica guarda lo stesso codice che l'utente vede.
pub(super) fn paint_template_dialog(
    hdc: Hdc,
    client: Rect,
    dialog: &TemplateDialog,
    hits: &mut Hits,
) {
    // Il testo del dialogo usa la famiglia DS_SETFONT della risorsa.
    let fonts = dialog.fonts;
        let dialog_line_h = dialog.line_h;
        hits.clear();
        let template = dialog.template;
        let layout = template_layout(template, client);
        let scale = layout.scale;
        let scale_y = layout.scale_y;
        let origin = layout.origin;
        let body_top = layout.body_top;
        let footer_y = layout.footer_y;
        let frame_top = layout.frame_top;

        // Le finestre con un disegno dedicato tengono il loro contenuto, ma il
        // cromo è lo stesso di tutte le altre: fascia con il nome della
        // finestra sopra il cliente. Senza, restava una striscia vuota e il
        // nome finiva nel corpo come un'etichetta qualunque.
        if template.module == "mnyagent" && template.id == 130 {
            special_chrome(hdc, fonts, template, origin, frame_top, hits);
            paint_money_express(hdc, origin, dialog, hits, fonts);
            return;
        }
        if template.id == 12454 {
            special_chrome(hdc, fonts, template, origin, frame_top, hits);
            paint_money_advice(hdc, origin, dialog, hits, fonts);
            return;
        }
        if template.id == 12072 {
            special_chrome(hdc, fonts, template, origin, frame_top, hits);
            paint_import_report(hdc, origin, dialog, hits, fonts);
            return;
        }
        if template.id == 12233 {
            special_chrome(hdc, fonts, template, origin, frame_top, hits);
            paint_printer_setup(hdc, origin, dialog, hits, fonts);
            return;
        }
        if template.id == 12000 {
            special_chrome(hdc, fonts, template, origin, frame_top, hits);
            paint_about(hdc, origin, hits, fonts);
            return;
        }
        if template.id == 12346 {
            special_chrome(hdc, fonts, template, origin, frame_top, hits);
            paint_loan_summary(hdc, origin, dialog, hits, fonts);
            return;
        }

        // La geometria dei controlli resta quella DLU del template: cambia
        // solo il cromo, identico per tutte le finestre del catalogo.
        dialog_frame(hdc, origin, frame_top);
        dialog_header(
            hdc,
            fonts,
            &dialog_window_title(template),
            Rect {
                left: origin.left,
                top: frame_top,
                right: origin.right,
                bottom: origin.top - 1,
            },
            hits,
        );

        // I template originali sono catturati nel solo cliente: niente barra
        // del titolo finta, che sposterebbe ogni controllo rispetto all'originale.
        let has_visible_control = template
            .controls
            .iter()
            .enumerate()
            .any(|(index, control)| {
                if control.style_bits & WS_VISIBLE == 0 || dialog.hidden[index] {
                    return false;
                }
                if TemplateDialog::is_button(control)
                    || TemplateDialog::is_edit(control)
                    || TemplateDialog::is_combo(control)
                    || TemplateDialog::is_list(control)
                    || TemplateDialog::is_check(control)
                    || TemplateDialog::is_radio(control)
                    || TemplateDialog::is_group(control)
                    || control.class.eq_ignore_ascii_case("classbarnpict")
                    || control.class.to_lowercase().contains("classbarnpenline")
                {
                    return true;
                }
                let class = control.class.to_lowercase();
                (class.contains("static") || class.contains("moneytitle"))
                    && !dialog.values[index].trim().is_empty()
            });
        let has_text_content = template
            .controls
            .iter()
            .enumerate()
            .any(|(index, control)| {
                if control.style_bits & WS_VISIBLE == 0 || dialog.hidden[index] {
                    return false;
                }
                let value = dialog.values[index].trim();
                let class = control.class.to_lowercase();
                if TemplateDialog::is_list(control) {
                    return dialog.list_rows[index]
                        .iter()
                        .any(|row| !row.trim().is_empty());
                }
                if class.contains("static")
                    || class.contains("moneytitle")
                    || TemplateDialog::is_group(control)
                {
                    return !value.is_empty();
                }
                if TemplateDialog::is_edit(control) || TemplateDialog::is_combo(control) {
                    return !value.is_empty();
                }
                if TemplateDialog::is_button(control)
                    && !TemplateDialog::is_check(control)
                    && !TemplateDialog::is_radio(control)
                {
                    let lower = value.to_lowercase();
                    return !value.is_empty()
                        && !matches!(
                            lower.as_str(),
                            "ok" | "annulla" | "chiudi" | "cancel" | "close"
                        );
                }
                false
            });
        let has_art = template
            .controls
            .iter()
            .enumerate()
            .any(|(index, control)| {
                control.style_bits & WS_VISIBLE != 0
                    && !dialog.hidden[index]
                    && control.class.eq_ignore_ascii_case("classbarnpict")
            });
        let mut suppressed = suppress_overlaps(template, dialog);
        // Il nome ricavato dall'intestazione del corpo non si ripete sotto la
        // fascia: una volta che il passo si chiama lì, la stessa riga nel
        // modulo sarebbe la stessa etichetta scritta due volte.
        if clean_title(&template.title).is_empty() {
            if let Some(index) = indice_intestazione(template) {
                if pulisci_etichetta(template.id, &template.controls[index])
                    == dialog_window_title(template)
                {
                    suppressed[index] = true;
                }
            }
        }
        // Pulsanti alternativi (Indietro/Avanti/Principale) hanno lo stesso
        // rettangolo a video dopo l'ancoraggio al footer: si disegna il primo.
        let mut painted_buttons: Vec<Rect> = Vec::new();
        let mut combo_rects: Vec<(usize, Rect)> = Vec::new();
        let mut order: Vec<usize> = (0..template.controls.len()).collect();
        order.sort_by_key(|index| {
            if TemplateDialog::is_group(&template.controls[*index]) {
                0
            } else {
                1
            }
        });
        for index in order {
            // Il testo che segue appartiene a questo controllo: il test del
            // catalogo lo usa per distinguerlo dai vicini.
            set_owner(index);
            let control = &template.controls[index];
            if (control.style_bits & WS_VISIBLE == 0 && !dialog.shown[index])
                || dialog.hidden[index]
                || suppressed[index]
            {
                continue;
            }
            let (cx, mut cy, cw, mut ch) = template_control_box(template.id, control);
            if TemplateDialog::is_combo(control) {
                // Un COMBOBOX porta l'altezza della lista aperta; chiuso
                // l'originale mostra 21 px (albero UIA della 1204/1124).
                ch = ch.min(21);
            }
            if cy < 0 {
                cy = 0;
            }
            let mut control_left = origin.left + (cx as f32 * scale) as i32;
            let mut control_top = body_top + (cy as f32 * scale_y) as i32;
            // I passi della modifica prestito hanno un margine cliente che il
            // dump DLU non riporta: la cattura sposta titolo e contenuto di
            // 9–13 px. Le misure sono per dialogo, non una regola comune.
            let (loan_dx, loan_dy) = loan_wizard_shift(template.id, cy);
            control_left += loan_dx;
            control_top += loan_dy;
            // I campi sono ancora due pixel a sinistra e, nella 12347, due
            // pixel in alto rispetto al bordo della cattura.
            if template.id == 12347 && control.id == 13146 {
                control_left += 2;
                control_top += 2;
            } else if template.id == 12348 && control.id == 1069 {
                control_left += 2;
                control_top -= 1;
            } else if template.id == 12347 && control.id == 65535 {
                control_top -= 1;
            } else if template.id == 12348 && control.id == 13119 {
                control_top -= 1;
            }
            let control_right = control_left + (cw as f32 * scale) as i32;
            let mut control_bottom = control_top + (ch as f32 * scale_y) as i32;
            let push_button = TemplateDialog::is_button(control)
                && !TemplateDialog::is_check(control)
                && !TemplateDialog::is_radio(control);
            if push_button {
                if template.id == 16168 {
                    // La finestra nativa 16168 non ancora i pulsanti al footer:
                    // OK è a y=20 alto 12, Annulla a y=39 alto 20.
                    let (top, height) = if control.id == 1 { (20, 12) } else { (39, 20) };
                    control_top = origin.top + top;
                    control_bottom = control_top + height;
                } else if matches!(template.id, 130 | 131) {
                    // I wizard ancorano i pulsanti al footer: 66/68×20,
                    // bordo inferiore a 13 px dal fondo cliente.
                    control_top = origin.bottom - 33;
                    control_bottom = control_top + 20;
                }
            }
            if TemplateDialog::is_combo(control) {
                // Combo chiusa originale: bordo superiore a y=88, altezza 21.
                control_top += 7;
                control_bottom = control_top + 21;
            }
            if control_right <= origin.left || control_bottom <= body_top {
                continue;
            }
            // Banco di prova dei clic: rettangolo dipinto di ogni controllo,
            // così lo script clicca per id invece di indovinare i pixel.
            super::paint::hit_log(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}",
                template.id, control.id, control_left, control_top, control_right, control_bottom
            ));
            let class = control.class.to_lowercase();
            // Le risorse contengono anche segnaposto non risolti del dump
            // (`ERROR{fnts=1}}`): non dicono nulla, quindi al loro posto si
            // mostra un trattino neutro invece del testo di errore.
            let cleaned;
            let raw = &dialog.values[index];
            let trimmed = raw.trim();
            let label = if trimmed.starts_with("ERROR{")
                || matches!(trimmed, "ERROR" | "ERRORE" | "Error")
            {
                cleaned = "—".to_string();
                &cleaned
            } else {
                raw
            };
            // Combo aperta: la casella mostra il filtro che si sta digitando,
            // in grigio perché non è ancora un valore. Chiusa, torna all'unica
            // cosa che conta: la voce scelta.
            let filter_shown = TemplateDialog::is_combo(control)
                && dialog.combo_open == Some(index)
                && !dialog.combo_filter.is_empty();
            let label = if filter_shown {
                dialog.combo_filter.as_str()
            } else {
                label
            };

            // L'etichetta può prendersi lo spazio libero sulla sua riga:
            // i rettangoli DLU sono più stretti del testo e la troncatura
            // rendeva incomprensibili i nomi dei campi.
            // Due intestazioni del dump sono frasi intere («Pagamento
            // straordinario aggiuntivo») in un riquadro da 43 DLU: la dicitura
            // corta dice la stessa cosa senza puntini.
            let caption = static_caption(template.id, control);
            let label = caption.unwrap_or(label);
            let label_limit = room_to_right(template, dialog, index, &layout);
            let bottom_limit = if push_button {
                origin.bottom - 3
            } else {
                footer_y - 2
            };
            let mut rect = Rect {
                left: control_left.max(origin.left + 3),
                top: control_top.max(body_top),
                right: control_right.min(origin.right - 3),
                bottom: control_bottom.min(bottom_limit),
            };
            // La casella combinata della 12347 è alta un pixel in più nella
            // cattura: il bordo inferiore cade a 118, non a 117.
            if template.id == 12347 && control.id == 13146 {
                rect.bottom += 1;
            }
            if rect.right <= rect.left || rect.bottom <= rect.top {
                continue;
            }
            // Due controlli con lo stesso rettangolo erano stati alternativi
            // nel runtime originale: disegnarli tutti sovrappone i testi
            // (tre pulsanti «Indietro / Avanti / Principale» sullo stesso
            // punto). Resta il primo, che è quello visibile all'apertura.
            let duplicate_rect = template
                .controls
                .iter()
                .take(index)
                .enumerate()
                .any(|(before, other)| {
                    if other.style_bits & WS_VISIBLE == 0 || dialog.hidden[before] {
                        return false;
                    }
                    let (bx, by, bw, bh) = template_control_box(template.id, other);
                    let left = origin.left + (bx as f32 * scale) as i32;
                    let top = body_top + (by as f32 * scale_y) as i32;
                    let right = origin.left + ((bx + bw) as f32 * scale) as i32;
                    let bottom = body_top + ((by + bh) as f32 * scale_y) as i32;
                    let same_rect = (left - rect.left).abs() <= 1
                        && (top - rect.top).abs() <= 1
                        && (right - rect.right).abs() <= 1
                        && (bottom - rect.bottom).abs() <= 1;
                    // Tre pulsanti sullo stesso angolo sono stati alternativi
                    // (Indietro / Avanti / Principale): uno solo si vedeva.
                    let push_control = TemplateDialog::is_button(control)
                        && !TemplateDialog::is_check(control)
                        && !TemplateDialog::is_radio(control);
                    let push_other = TemplateDialog::is_button(other)
                        && !TemplateDialog::is_check(other)
                        && !TemplateDialog::is_radio(other);
                    let same_button = push_control
                        && push_other
                        && (left - rect.left).abs() <= 1
                        && (top - rect.top).abs() <= 1;
                    same_rect || same_button
                });
            if duplicate_rect {
                continue;
            }

            if class == "classbarnpict" {
                // La vecchia striscia illustrata era una bitmap del prodotto
                // storico: ora l'arte laterale è disegnata in GDI, così tutte
                // le procedure guidate hanno lo stesso linguaggio visivo.
                let (dx, dy) = if template.id == 131 {
                    (12, 14)
                } else {
                    (12, 11)
                };
                let (label, note) = side_caption(template.id);
                paint_side_art(
                    hdc,
                    fonts,
                    Rect {
                        left: origin.left + dx,
                        top: origin.top + dy,
                        right: origin.left + dx + 116,
                        bottom: origin.top + dy + 278,
                    },
                    label,
                    note,
                );
                continue;
            }
            if class.contains("classbarnpenline") {
                // Il filetto originale è un controllo del template, non una
                // riga aggiunta a fondo finestra: disegnarlo alla sua y tiene
                // i pulsanti sotto la linea come nell'originale.
                // Il filetto del footer è a 46 px dal fondo cliente, da
                // x+12 a x-12 (411 px); il box DLU del controllo è diverso.
                hline(
                    hdc,
                    origin.left + 12,
                    origin.right - 12,
                    origin.bottom - 46,
                    BORDER_STRONG,
                );
                continue;
            }
            if TemplateDialog::is_group(control) {
                fill(hdc, rect, SURFACE);
                hline(hdc, rect.left, rect.right, rect.top, BORDER);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, BORDER);
                vline(hdc, rect.left, rect.top, rect.bottom, BORDER);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, BORDER);
                // Titolo di gruppo: barretta d'accento e maiuscoletto, come le
                // intestazioni delle schede nella finestra principale.
                fill(
                    hdc,
                    Rect {
                        left: rect.left + 1,
                        top: rect.top + 4,
                        right: rect.left + 3,
                        bottom: rect.top + 11,
                    },
                    ACCENT,
                );
                text(
                    hdc,
                    fonts,
                    rect.left + 8,
                    rect.top + 2,
                    label,
                    Style::DialogSmallBold,
                    ACCENT_DARK,
                );
                continue;
            }
            if TemplateDialog::is_check(control) || TemplateDialog::is_radio(control) {
                let long_radio = label.starts_with("Conto non tenuto");
                let box_size = if long_radio { 13 } else { 10 };
                // Nell'originale il tondo del radio è un controllo separato a
                // sinistra dell'etichetta: il testo parte dal bordo del rect,
                // non dopo il tondo.
                // Il radio lungo ha il tondo fuori dal rettangolo del testo;
                // il radio corto lo ha dentro, a sinistra dell'etichetta.
                let tick_left = rect.left - if long_radio { 16 } else { 0 };
                let tick_top = if long_radio {
                    rect.top + (rect.bottom - rect.top - box_size).max(0) / 2
                } else {
                    rect.top + (rect.bottom - rect.top - box_size).max(0) / 2
                };
                let tick = Rect {
                    left: tick_left,
                    top: tick_top,
                    right: tick_left + box_size,
                    bottom: tick_top + box_size,
                };
                if TemplateDialog::is_radio(control) {
                    // I radio originali sono tondi; la casella quadrata è il
                    // segno più visibile che il dialogo non è quello vero.
                    let checked = dialog.checked[index];
                    let off = dialog.is_disabled(index);
                    // Fuoco visibile: un alone d'accento attorno al tondo, così
                    // il Tab mostra dove è arrivato e si vede che salta i
                    // controlli spenti.
                    if dialog.focus == Some(index) && !off {
                        circle(
                            hdc,
                            Rect {
                                left: tick.left - 2,
                                top: tick.top - 2,
                                right: tick.right + 2,
                                bottom: tick.bottom + 2,
                            },
                            SURFACE,
                            ACCENT,
                        );
                    }
                    circle(
                        hdc,
                        tick,
                        if off { SURFACE_MUTED } else { WHITE },
                        if off {
                            BORDER
                        } else if checked {
                            ACCENT
                        } else {
                            BORDER_STRONG
                        },
                    );
                    if checked {
                        circle(
                            hdc,
                            Rect {
                                left: tick.left + if long_radio { 4 } else { 3 },
                                top: tick.top + if long_radio { 4 } else { 3 },
                                right: tick.right - if long_radio { 4 } else { 3 },
                                bottom: tick.bottom - if long_radio { 4 } else { 3 },
                            },
                            ACCENT,
                            ACCENT,
                        );
                    }
                } else {
                    // Fuoco visibile anche sulle caselle di spunta: un riquadro
                    // d'accento di due pixel attorno al quadrato, distinto dal
                    // bordo normale, così il Tab si vede arrivare anche qui.
                    let off = dialog.is_disabled(index);
                    if dialog.focus == Some(index) && !off {
                        let ring = Rect {
                            left: tick.left - 2,
                            top: tick.top - 2,
                            right: tick.right + 2,
                            bottom: tick.bottom + 2,
                        };
                        hline(hdc, ring.left, ring.right, ring.top, ACCENT);
                        hline(hdc, ring.left, ring.right, ring.bottom - 1, ACCENT);
                        vline(hdc, ring.left, ring.top, ring.bottom, ACCENT);
                        vline(hdc, ring.right - 1, ring.top, ring.bottom, ACCENT);
                    }
                    fill(hdc, tick, WHITE);
                    hline(hdc, tick.left, tick.right, tick.top, BORDER_STRONG);
                    hline(hdc, tick.left, tick.right, tick.bottom - 1, BORDER_STRONG);
                    vline(hdc, tick.left, tick.top, tick.bottom, BORDER_STRONG);
                    vline(hdc, tick.right - 1, tick.top, tick.bottom, BORDER_STRONG);
                    if dialog.checked[index] {
                        // Casella scelta: quadrato d'accento e spunta bianca,
                        // lo stesso segno del pulsante predefinito.
                        fill(
                            hdc,
                            Rect {
                                left: tick.left + 2,
                                top: tick.top + 2,
                                right: tick.right - 2,
                                bottom: tick.bottom - 2,
                            },
                            ACCENT,
                        );
                        hline(hdc, tick.left + 3, tick.left + 6, tick.top + 7, WHITE);
                        hline(hdc, tick.left + 6, tick.left + 9, tick.top + 4, WHITE);
                    }
                }
                if long_radio {
                    // Due righe misurate sull'originale: la seconda è rientrata
                    // sotto `non`, non sotto l'inizio del controllo.
                    text(
                        hdc,
                        fonts,
                        rect.left,
                        rect.top + 14,
                        "Conto non tenuto presso una banca, una società",
                        Style::DialogRadio,
                        INK,
                    );
                    text(
                        hdc,
                        fonts,
                        rect.left + 15,
                        rect.top + 27,
                        "finanziaria o un altro istituto finanziario.",
                        Style::DialogRadioSmall,
                        INK_SOFT,
                    );
                    continue;
                }
                if TemplateDialog::is_radio(control) {
                    // Radio corto: una riga, stesso font del radio lungo, tondo
                    // esterno al rect e testo allineato al bordo del controllo.
                    // Nella 12345 il tondo è separato dall'etichetta da 7 px:
                    // il testo non deve toccare il cerchio.
                    let gap = if template.id == 12345 { 7 } else { 2 };
                    let x = tick.right + gap;
                    let room = (label_limit - x - 2).max(20);
                    // Un radio può avere una descrizione su più righe (la
                    // 1109 di «Nuovo conto»): si va a capo dentro il proprio
                    // riquadro e, se serve, nel spazio libero sotto, invece di
                    // chiudere con «Includi gli inte…».
                    let floor = bottom_room(
                        template,
                        dialog,
                        index,
                        &layout,
                        x,
                        label_limit,
                        rect.top,
                        &suppressed,
                    );
                    let mut max_lines =
                        (((rect.bottom - rect.top) / 12).max(1) as usize).min(3);
                    max_lines = max_lines
                        .max((((floor - rect.top) / 12).max(1) as usize).min(6));
                    let fitted =
                        wrapped_lines(hdc, fonts, label, room, max_lines, floor - rect.top);
                    let elided = fitted.is_none();
                    let (style, lines) = fitted.unwrap_or_else(|| {
                        (
                            Style::DialogSmall,
                            vec![ellipsis_tipped(label, hdc, fonts, Style::DialogSmall, room)],
                        )
                    });
                    let pitch = line_pitch(style, 12);
                    let top = rect.top
                        + (rect.bottom - rect.top - lines.len() as i32 * pitch).max(0) / 2
                        + 1;
                    for (row, line) in lines.iter().enumerate() {
                        text(
                            hdc,
                            fonts,
                            x,
                            top + row as i32 * pitch,
                            line,
                            style,
                            if dialog.is_disabled(index) { MUTED } else { INK },
                        );
                    }
                    if elided {
                        hits.add_tip(rect, label);
                    }
                    // Il rettangolo del radio è stato spostato sul margine
                    // misurato; il percorso di registrazione clicca ancora
                    // sulla colonna DLU storica, quindi l'area sensibile
                    // include anche quei dieci pixel a sinistra.
                    hits.add_labeled(
                        (rect.left - loan_dx).max(origin.left),
                        (rect.top - loan_dy).max(origin.top),
                        rect.right,
                        rect.bottom,
                        Act::TemplateControl(index),
                        "Controllo della finestra",
                    );
                    continue;
                }
                let room = if long_radio {
                    247
                } else {
                    ((label_limit - tick.right - 6).min(origin.right - 4 - tick.right)).max(30)
                };
                let line_h = if long_radio { 13 } else { 12 };
                let dx = if long_radio { 1 } else { 0 };
                let dy = if long_radio { 13 } else { 0 };
                let radio_dx = if long_radio {
                    std::env::var("MONEY_DIALOG_RADIO_DX")
                        .ok()
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(0)
                } else {
                    0
                };
                let text_x = if long_radio {
                    rect.left + radio_dx
                } else {
                    tick.right + 4 + dx
                };
                let mut max_lines =
                    (((rect.bottom - rect.top) / line_h).max(1) as usize).min(3);
                let extra = bottom_room(
                    template,
                    dialog,
                    index,
                    &layout,
                    text_x,
                    label_limit,
                    rect.top,
                    &suppressed,
                );
                if !TemplateDialog::is_check(control) {
                    // Una casella alta una riga non cresce in basso: il testo
                    // finirebbe sopra l'etichetta del campo successivo.
                    max_lines = max_lines
                        .max((((extra - rect.top) / line_h).max(1) as usize).min(4));
                }
                let fitted = wrapped_lines(hdc, fonts, label, room, max_lines, extra - rect.top);
                let elided = fitted.is_none();
                let (style, lines) = fitted.unwrap_or_else(|| {
                    (
                        Style::DialogSmall,
                        vec![ellipsis_tipped(label, hdc, fonts, Style::DialogSmall, room)],
                    )
                });
                let pitch = line_pitch(style, line_h);
                for (row, line) in lines.iter().enumerate() {
                    text(
                        hdc,
                        fonts,
                        if long_radio && row > 0 {
                            // L'originale rientra la seconda riga di 15 px
                            // sotto la parola `non`, come un hanging indent.
                            text_x + 15
                        } else {
                            text_x
                        },
                        rect.top + 1 + row as i32 * pitch + dy,
                        line,
                        style,
                        if row == 0 { INK } else { INK_SOFT },
                    );
                }
                if elided {
                    hits.add_tip(rect, label);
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
                let (rect_left, rect_right) = if matches!(template.id, 130 | 131) {
                    (rect.left + 1, rect.right + 1)
                } else {
                    (rect.left, rect.right)
                };
                let rect = Rect {
                    left: rect_left,
                    top: rect.top,
                    right: rect_right,
                    bottom: rect.bottom,
                };
                if painted_buttons.iter().any(|other| {
                    let width = (other.right.min(rect.right) - other.left.max(rect.left)).max(0);
                    let height = (other.bottom.min(rect.bottom) - other.top.max(rect.top)).max(0);
                    let common = ((other.right - other.left) * (other.bottom - other.top)).max(1);
                    width * height * 100 >= common * 55
                }) {
                    // Il pulsante alternativo non si disegna, ma il suo
                    // rettangolo resta nel registro: la geometria non cambia.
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
                painted_buttons.push(rect);
                let enabled = if matches!(dialog.template_id(), 130 | 131) {
                    // Primo passo della procedura guidata: «Indietro» è spento,
                    // «Avanti» è attivo.
                    !label.to_lowercase().contains("indietro")
                } else {
                    dialog.wired
                        || (!label.to_lowercase().contains("ok")
                            && !label.to_lowercase().contains("avanti")
                            && !label.to_lowercase().contains("fine"))
                };
                let ink = dialog_button_face(hdc, rect, is_default, enabled);
                // L'etichetta del pulsante è quella del dialogo, non il corpo
                // della pagina. Se il verbo non entra si prova il peso
                // normale, poi il corpo ridotto, poi si va a capo dentro il
                // pulsante: mai «Esegui bac…».
                let room = (rect.right - rect.left - 2).max(10);
                let max_lines = (((rect.bottom - rect.top) / 10).max(1) as usize).min(3);
                let fitted =
                    wrapped_lines(hdc, fonts, label, room, max_lines, rect.bottom - rect.top);
                let elided = fitted.is_none();
                let (button_style, lines) = fitted.unwrap_or_else(|| {
                        (
                            if is_default {
                                Style::DialogSmallBold
                            } else {
                                Style::DialogSmall
                            },
                            vec![ellipsis_tipped(label, hdc, fonts, Style::DialogSmall, room)],
                        )
                    });
                // Il predefinito ha l'etichetta in grassetto quando entra: il
                // peso del carattere, non solo il colore del fondo, dice qual è
                // l'azione consigliata. Il corpo non cambia, quindi il testo
                // resta centrato dov'era.
                let (button_style, lines) = if is_default
                    && matches!(button_style, Style::Dialog)
                    && lines.len() == 1
                    && measure(hdc, fonts, Style::DialogBold, &lines[0]) <= room
                {
                    (Style::DialogBold, lines)
                } else {
                    (button_style, lines)
                };
                // Nel footer del wizard il testo nativo è centrato sul
                // pixel intero successivo: Tahoma -11 viene disegnato da
                // TextOut con l'origine a +1,+1 rispetto al bordo del
                // pulsante, come nella cattura certificata.
                let native = matches!(template.id, 130 | 131);
                let pitch = line_pitch(button_style, 12);
                let block = lines.len() as i32 * pitch;
                let top = rect.top + (rect.bottom - rect.top - block).max(0) / 2 + 1;
                let mut first = None;
                for (row, line) in lines.iter().enumerate() {
                    let width = measure(hdc, fonts, button_style, line);
                    let tx = rect.left + (rect.right - rect.left - width).max(2) / 2;
                    let ty = top + row as i32 * pitch;
                    text(hdc, fonts, tx, ty, line, button_style, ink);
                    if row == 0 {
                        first = Some((tx, ty));
                    }
                }
                if native {
                    if let (Some((tx, ty)), Some(amp)) = (first, control.text.find('&')) {
                        let before: String =
                            control.text[..amp].chars().filter(|c| *c != '&').collect();
                        let key: String = control.text[amp + 1..].chars().take(1).collect();
                        let x0 = tx + measure(hdc, fonts, button_style, &before);
                        let x1 = x0 + measure(hdc, fonts, button_style, &key);
                        hline(hdc, x0, x1, ty + 9, ink);
                    }
                }
                if elided {
                    hits.add_tip(rect, label);
                }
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
                        ACCENT_DARK,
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
            if template.id == 12289 && control.id == 115 {
                continue;
            }
            // Il campo delle «Altre spese» (12341/13168) nasce STATIC nella
            // risorsa ma la procedura lo rende inseribile: se lo trattassimo
            // come etichetta, il ramo qui sotto farebbe `continue` e il campo
            // resterebbe senza area di hit, quindi sordo al clic. Lasciandolo
            // passare, lo disegna e lo registra un solo ramo (quello dei
            // campi), e il clic sul valore porta il fuoco nel campo.
            if (class == "static" || class.contains("static"))
                && !wizard_edit_field(template.id, control)
            {
                if !label.trim().is_empty() {
                    // `{{fnts=6}}` è il titolo del passo della procedura:
                    // nell'originale è più grande e in grassetto, non una
                    // normale etichetta da 8 pt.
                    let heading = control.text.contains("{{fnts=6}}");
                    let style = static_header_style(template.id, control).unwrap_or(if heading {
                        Style::DialogHeading
                    } else {
                        Style::Dialog
                    });
                    // Larghezza utile: quella del controllo, non una costante.
                    // Il vecchio 277 era la misura di un singolo STATIC e
                    // faceva andare a capo ogni altro testo a metà finestra.
                    // Solo un'etichetta di una riga si allarga: un testo su
                    // più righe che invade la colonna dei pulsanti finirebbe
                    // sotto di loro (visto nella finestra «Inizio backup»).
                    let wide_label = (rect.bottom - rect.top) <= dialog_line_h + 2
                        // Un'etichetta che finisce con i due punti nomina un
                        // campo: va su una riga sola anche quando il riquadro
                        // DLU è più alto di una riga. In 12088 «Salva copia di
                        // backup in:» occupava 10 DLU (16 px) e si spezzava in
                        // «Salva copia di backup» / «in:», mentre in Money sta
                        // su una riga. Lo spazio resta limitato dal campo o dal
                        // controllo che ha accanto.
                        || label.trim_end().ends_with(':')
                        // La riga «Saldo finale» ha un riquadro largo 8 DLU, ma
                        // il valore accanto lascia spazio: l'etichetta può
                        // arrivarci senza puntini.
                        || (template.id == 12334
                            && matches!(control.id, 13154 | 13155 | 13157 | 13159 | 13161));
                    let room = if template.id == 16168 && matches!(control.id, 102 | 104) {
                        // Le due didascalie della 16168 sono auto-size:
                        // l'originale le lascia scorrere oltre il rettangolo
                        // DLU stretto, senza puntini.
                        (rect.right - rect.left).max(110)
                    } else if wide_label {
                        (label_limit - rect.left - 1).max((rect.right - rect.left - 4).max(20))
                    } else {
                        (rect.right - rect.left - 4).max(20)
                    };
                    // Nessuna riga può uscire dal foglio: il testo parte dal
                    // bordo del controllo e si ferma tre pixel prima del
                    // margine destro, andando a capo o al corpo ridotto.
                    let sheet_room = (origin.right - 4 - (rect.left + 1)).max(12);
                    // Anche un'etichetta su più righe non scavalca il campo
                    // che ha accanto: il limite destro vale per ogni static.
                    let neighbour_room = (label_limit - rect.left - 1).max(20);
                    let room = if template.id == 12334 && control.id == 13161 {
                        // L'etichetta del saldo ha un riquadro di 8 DLU: la
                        // frase entra nello spazio fino alla colonna dei
                        // valori, che comincia a 173 DLU.
                        114.min(sheet_room)
                    } else {
                        room.min(sheet_room).min(neighbour_room)
                    };
                    let radio = label.starts_with("Conto non tenuto");
                    let body = label.contains("servizi bancari");
                    let line_h = if heading {
                        dialog_line_h + 5
                    } else if radio {
                        dialog_line_h + 2
                    } else {
                        dialog_line_h
                    };
                    // La 12324 ha il testo ancorato 8 px più a destra della
                    // striscia illustrata rispetto al rettangolo DLU.
                    let text_dx = if template.id == 12324 { 8 } else { 0 };

                    // Il rettangolo del controllo può essere alto 25 px e
                    // contenere due righe da 13: il numero di righe è il
                    // minimo che copre l'altezza, non la divisione troncata.
                    // Le righe disponibili sono quelle che stanno tra il
                    // bordo del testo e il primo controllo sotto: usare
                    // l'altezza del solo rettangolo faceva scendere l'ultima
                    // riga sopra il testo del controllo successivo.
                    let extra = bottom_room(
                        template,
                        dialog,
                        index,
                        &layout,
                        rect.left + text_dx,
                        label_limit,
                        rect.top,
                        &suppressed,
                    );
                    let rect_lines =
                        (((rect.bottom - rect.top + line_h - 1) / line_h).max(1) as usize).min(12);
                    let extra_lines = (((extra - rect.top) / line_h).max(1) as usize).min(12);
                    let max_lines = rect_lines.max(extra_lines).max(1);
                    let dy = if body {
                        std::env::var("MONEY_DIALOG_BODY_DY")
                            .ok()
                            .and_then(|v| v.parse::<i32>().ok())
                            .unwrap_or(14)
                    } else if radio {
                        std::env::var("MONEY_DIALOG_RADIO_DY")
                            .ok()
                            .and_then(|v| v.parse::<i32>().ok())
                            .unwrap_or(13)
                    } else {
                        0
                    };
                    let dx = if style == Style::Dialog { 1 } else { 0 } + text_dx;
                    let fitted = if static_header_style(template.id, control).is_some() {
                        // Intestazione forzata piccola: una riga sola, senza
                        // scegliere il corpo grande che la farebbe a capo.
                        if measure(hdc, fonts, style, label) <= room {
                            Some((style, vec![label.to_string()]))
                        } else {
                            None
                        }
                    } else {
                        wrapped_lines(hdc, fonts, label, room, max_lines, extra - rect.top)
                    };
                    let elided = fitted.is_none();
                    let (draw_style, lines) = fitted.unwrap_or_else(|| {
                        (style, vec![ellipsis_tipped(label, hdc, fonts, style, room)])
                    });
                    report_label(
                        template,
                        control,
                        label,
                        lines.len(),
                        rect_lines,
                        elided,
                        room,
                    );
                    // Gerarchia del testo: titolo di passo in accento, prosa e
                    // testo di aiuto in inchiostro morbido, etichette dei campi
                    // in inchiostro pieno. La prosa si riconosce dal fatto che
                    // va su più righe o è lunga: una frase di due parole non è
                    // un discorso, un'etichetta non è mai una frase.
                    // La prosa scende di un gradino tipografico rispetto alle
                    // etichette dei campi: 10 px contro 11. Senza perdere
                    // parole: se il corpo ridotto non contiene tutto il testo,
                    // resta quello del corpo normale.
                    let (draw_style, lines) = if !heading
                        && !radio
                        && !body
                        && matches!(draw_style, Style::Dialog)
                        && (lines.len() > 1 || label.chars().count() > 70)
                    {
                        let piccole = wrap_lines_style(
                            hdc,
                            fonts,
                            label,
                            room,
                            max_lines,
                            Style::DialogSmall,
                        );
                        let complete = piccole
                            .join(" ")
                            .split_whitespace()
                            .eq(label.split_whitespace());
                        if complete && !piccole.is_empty() {
                            (Style::DialogSmall, piccole)
                        } else {
                            (draw_style, lines)
                        }
                    } else {
                        (draw_style, lines)
                    };
                    let prosa = lines.len() > 1 || label.chars().count() > 70;
                    let ink = if template.id == 12324 && matches!(control.id, 13119 | 13121) {
                        0x00C0_C0C0
                    } else if heading {
                        ACCENT_DARK
                    } else if prosa || body || radio {
                        INK_SOFT
                    } else {
                        INK
                    };
                    let pitch = line_pitch(draw_style, line_h);
                    // Se l'ultima riga scenderebbe sopra il controllo
                    // successivo, il blocco si alza di quanto serve invece
                    // di perdere una parola o di coprire ciò che sta sotto.
                    let shift = static_label_shift(template.id, control);
                    let start = rect.top + 1
                        + if heading { 3 } else { 0 }
                        + dy
                        + shift;
                    let end = start + lines.len() as i32 * pitch - (pitch - 9);
                    // Un'etichetta spostata a mano è già dove deve stare: il
                    // limite del controllo sotto non la tira più su, altrimenti
                    // lo spostamento verrebbe annullato dal sollevamento.
                    let lift = if shift != 0 {
                        0
                    } else {
                        (end - (extra - 2)).max(0)
                    };
                    let start = (start - lift).max(rect.top - 6);
                    for (row, line) in lines.iter().enumerate() {
                        let x = rect.left + 1 + dx;
                        let y = start + row as i32 * pitch;
                        // Il disclaimer originale apre con `Nota` in
                        // grassetto: il resto della riga riparte dopo la
                        // sua larghezza misurata, non a una x costante.
                        if body && row == 0 && line.starts_with("Nota:") {
                            // Include lo spazio nel run grassetto: così il
                            // bordo ClearType del carattere successivo cade
                            // nello stesso punto della riga originale.
                            text(hdc, fonts, x, y, "Nota: ", Style::DialogBold, ink);
                            let prefix = measure(hdc, fonts, Style::DialogBold, "Nota: ");
                            text(hdc, fonts, x + prefix, y, &line[6..], draw_style, ink);
                        } else {
                            text(hdc, fonts, x, y, line, draw_style, ink);
                        }
                    }
                    if elided {
                        hits.add_tip(rect, label);
                    }
                }
                continue;
            }
            let combo_like =
                TemplateDialog::is_combo(control) || (template.id == 12347 && control.id == 13146);
            if TemplateDialog::is_combo(control) {
                combo_rects.push((index, rect));
            }
            if TemplateDialog::is_edit(control)
                || combo_like
                || wizard_edit_field(template.id, control)
            {
                // Nel riepilogo finale i campi vuoti sono opzionali e il
                // rettangolo del campo copre l'etichetta accanto: il bordo
                // taglierebbe il testo, quindi resta bianco sul foglio.
                // In 12333 il campo senza etichetta cade sulla prima riga
                // della spiegazione: vuoto e senza testo accanto resta
                // invisibile invece di copiare il paragrafo.
                let quiet = matches!(template.id, 12343 | 12333)
                    && dialog.values[index].trim().is_empty();
                // Un campo spento resta al suo posto ma si vede recesso: fondo
                // grigio e bordo freddo, così non sembra una casella viva.
                let off = dialog.is_disabled(index);
                let edge = if quiet {
                    WHITE
                } else if off {
                    BORDER
                } else if dialog.focus == Some(index) {
                    ACCENT
                } else {
                    BORDER_STRONG
                };
                fill(hdc, rect, if quiet || !off { WHITE } else { SURFACE_MUTED });
                hline(hdc, rect.left, rect.right, rect.top, edge);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, edge);
                vline(hdc, rect.left, rect.top, rect.bottom, edge);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, edge);
                // Filo interno: il campo sembra incassato nel foglio, e in
                // fuoco prende la tinta d'accento.
                hline(
                    hdc,
                    rect.left + 1,
                    rect.right - 1,
                    rect.top + 1,
                    if quiet {
                        WHITE
                    } else if !off && dialog.focus == Some(index) {
                        ACCENT_SOFT
                    } else {
                        SURFACE_MUTED
                    },
                );
                let shown = ellipsis_tipped(
                    label,
                    hdc,
                    fonts,
                    Style::Body,
                    (rect.right - rect.left - 24).max(10),
                );
                // Un valore ridotto ai soli puntini («..», «…») non dice
                // nulla e sembra un guasto: meglio il campo vuoto, con il
                // testo intero nel tooltip.
                let shown = if shown.chars().any(|c| c.is_alphanumeric()) {
                    shown
                } else {
                    String::new()
                };
                if shown != label.trim() {
                    hits.add_tip(rect, label);
                }
                // Casella vuota: il nome del campo sta dentro come segnaposto
                // (grigio, mai salvato), così due combo vuote non sono
                // indistinguibili e non serve spostare l'etichetta.
                let placeholder = if combo_like
                    && shown.trim().is_empty()
                    && dialog.combo_open != Some(index)
                    && !off
                {
                    // La sottocategoria sa distinguere «non ancora scelta la
                    // categoria» da «la categoria non ne ha»: il primo caso è
                    // un segnaposto, il secondo un avviso in chiaro.
                    let category_chosen = dialog
                        .control_index(13150)
                        .map(|parent| !dialog.values[parent].trim().is_empty())
                        .unwrap_or(false);
                    combo_hint(
                        template.id,
                        control.id,
                        dialog.combo_rows[index].len(),
                        category_chosen,
                    )
                } else {
                    ""
                };
                let written = if placeholder.is_empty() {
                    shown.as_str()
                } else {
                    placeholder
                };
                text(
                    hdc,
                    fonts,
                    rect.left + 3,
                    rect.top + 2,
                    written,
                    Style::Body,
                    if filter_shown || off || !placeholder.is_empty() {
                        MUTED
                    } else {
                        INK
                    },
                );
                // Cursore vero: un filetto dove finisce ciò che si sta
                // scrivendo, così frecce, Home/Fine e Backspace hanno un punto
                // di riferimento visibile. Lo stesso indice dell'editing vale
                // per il campo in fuoco e per il filtro della combo aperta.
                let caret_index = if off {
                    None
                } else if combo_like && filter_shown {
                    Some(dialog.combo_caret)
                } else if dialog.focus == Some(index) && !combo_like {
                    Some(dialog.caret)
                } else {
                    None
                };
                if let Some(caret_index) = caret_index {
                    let caret = caret_index.min(shown.chars().count());
                    let prefix: String = shown.chars().take(caret).collect();
                    let x = (rect.left + 3 + measure(hdc, fonts, Style::Body, &prefix))
                        .clamp(rect.left + 2, rect.right - 3);
                    vline(hdc, x, rect.top + 2, rect.bottom - 2, INK);
                }
                if combo_like {
                    // Pulsante drop-down freddo, separato dal campo bianco.
                    fill(
                        hdc,
                        Rect {
                            left: rect.right - 19,
                            top: rect.top + 1,
                            right: rect.right - 1,
                            bottom: rect.bottom - 1,
                        },
                        SURFACE_MUTED,
                    );
                    vline(hdc, rect.right - 19, rect.top + 1, rect.bottom - 1, edge);
                    let arrow = rect.right - 14;
                    hline(hdc, arrow, arrow + 6, rect.top + 8, ACCENT_DARK);
                    hline(hdc, arrow + 1, arrow + 5, rect.top + 9, ACCENT_DARK);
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
                hline(hdc, rect.left, rect.right, rect.top, BORDER_STRONG);
                hline(hdc, rect.left, rect.right, rect.bottom - 1, BORDER_STRONG);
                vline(hdc, rect.left, rect.top, rect.bottom, BORDER_STRONG);
                vline(hdc, rect.right - 1, rect.top, rect.bottom, BORDER_STRONG);
                let rows = &dialog.list_rows[index];
                if rows.is_empty() {
                    text(
                        hdc,
                        fonts,
                        rect.left + 3,
                        rect.top + 2,
                        "Nessun elemento",
                        Style::Small,
                        MUTED,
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
                            Rect {
                                left: rect.left + 2,
                                top: row_top,
                                right: rect.right - 2,
                                bottom: row_top + row_h - 1,
                            },
                            ACCENT_SOFT,
                        );
                    }
                    text(
                        hdc,
                        fonts,
                        rect.left + 4,
                        row_top + 1,
                        &ellipsis(line, hdc, fonts, Style::Small, rect.right - rect.left - 8),
                        Style::Small,
                        if Some(row) == selected {
                            ACCENT_DARK
                        } else {
                            INK
                        },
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

        // Un pulsante primario spento senza spiegazione sembra un guasto, ma
        // una nota appoggiata sopra le etichette è peggio del silenzio: il
        // footer resta pulito e i pulsanti spenti si riconoscono dal grigio.
        if false && primary_disabled(template, dialog) {
            let lowest = template
                .controls
                .iter()
                .enumerate()
                .filter(|(index, control)| {
                    // I radio e le caselle sono BUTTON per Win32: contano
                    // come contenuto, non come pulsanti del footer.
                    let push_button = TemplateDialog::is_button(control)
                        && !TemplateDialog::is_check(control)
                        && !TemplateDialog::is_radio(control);
                    control.style_bits & WS_VISIBLE != 0
                        && !dialog.hidden[*index]
                        && !push_button
                })
                .map(|(_, control)| {
                    let (_, cy, _, ch) = template_control_box(template.id, control);
                    body_top + ((cy + ch) as f32 * scale_y) as i32
                })
                .max()
                .unwrap_or(body_top);
            if footer_y - lowest >= 18 {
                let note = "Anteprima in sola consultazione.";
                text(
                    hdc,
                    fonts,
                    origin.left + 14,
                    (lowest + 3).min(footer_y - 13),
                    &ellipsis(
                        note,
                        hdc,
                        fonts,
                        Style::Small,
                        (origin.right - origin.left - 28).max(40),
                    ),
                    Style::Small,
                    MUTED,
                );
            }
        }

        // Le risorse senza controlli visivi (finestre popolate a runtime dal
        // flusso originale) non restano un rettangolo bianco: dicono cosa sono.
        if !has_visible_control {
            let title = clean_title(&template.title);
            let title = title.trim();
            let title = if title.is_empty() {
                "Finestra del catalogo"
            } else {
                title
            };
            let width = (origin.right - origin.left - 40).max(0);
            let center_y = (origin.top + origin.bottom) / 2;
            if width >= 100 && origin.bottom - origin.top > 100 {
                let head_style = if measure(hdc, fonts, Style::DialogHeading, title) <= width {
                    Style::DialogHeading
                } else {
                    Style::DialogSmall
                };
                let head = wrap_lines_style(hdc, fonts, title, width, 2, head_style).join(" ");
                text_center(
                    hdc,
                    fonts,
                    origin.left + 20,
                    origin.right - 20,
                    center_y - 30,
                    &head,
                    head_style,
                    ACCENT_DARK,
                );
                for (row, line) in wrap_lines_style(
                    hdc,
                    fonts,
                    "Questa finestra viene popolata dal flusso originale.",
                    width,
                    3,
                    Style::Dialog,
                )
                .iter()
                .enumerate()
                {
                    text_center(
                        hdc,
                        fonts,
                        origin.left + 20,
                        origin.right - 20,
                        center_y - 2 + row as i32 * 13,
                        line,
                        Style::Dialog,
                        INK,
                    );
                }
                for (row, line) in wrap_lines_style(
                    hdc,
                    fonts,
                    "Il catalogo ne conserva titolo e geometria.",
                    width,
                    3,
                    Style::Dialog,
                )
                .iter()
                .enumerate()
                {
                    text_center(
                        hdc,
                        fonts,
                        origin.left + 20,
                        origin.right - 20,
                        center_y + 34 + row as i32 * 13,
                        line,
                        Style::Dialog,
                        MUTED,
                    );
                }
            } else if width >= 40
                && origin.bottom - origin.top > 40
                && measure(hdc, fonts, Style::DialogSmall, title) <= width
            {
                let line = wrap_lines_style(hdc, fonts, title, width, 2, Style::DialogSmall)
                    .join(" ");
                text_center(
                    hdc,
                    fonts,
                    origin.left + 8,
                    origin.right - 8,
                    center_y - 10,
                    &line,
                    Style::DialogSmall,
                    MUTED,
                );
            }
        } else if !has_text_content
            && !has_art
            && origin.bottom - origin.top > 40
            && "Contenuto della finestra popolato a runtime."
                .split_whitespace()
                .all(|word| measure(hdc, fonts, Style::Small, word) <= (origin.right - origin.left - 24).max(20))
        {
            let width = (origin.right - origin.left - 24).max(20);
            let lines = wrap_lines_style(
                hdc,
                fonts,
                "Contenuto della finestra popolato a runtime.",
                width,
                2,
                Style::Small,
            );
            for (row, line) in lines.iter().enumerate() {
                text(
                    hdc,
                    fonts,
                    origin.left + 12,
                    origin.bottom - 24 + row as i32 * 12,
                    line,
                    Style::Small,
                    INK_SOFT,
                );
            }
        }

        // I quattro passi della modifica prestito non portano i pulsanti nel
        // RT_DIALOG: nell'originale sono il footer standard della procedura.
        // Senza di essi la scheda sembra un modulo senza uscita.
        if matches!(template.id, 12324 | 12325 | 12326 | 12352 | 12354 | 12355 | 12356 | 12332 | 12333 | 12334 | 12340 | 12341 | 12342 | 12343 | 12345 | 12346 | 12347 | 12348) {
            let targets: (Option<i64>, Option<i64>) = match template.id {
                12324 => (None, Some(12325)),
                // 12345 è il primo passo: Indietro torna alla pagina prestiti,
                // mentre Avanti aspetta che il motore apra il passo scelto.
                12345 => (None, None),
                // Il riepilogo è l'ultimo passo: Indietro è spento e Fine
                // applica davvero il piano (12347 è un altro percorso).
                12346 => (None, None),
                12347 => (Some(12346), Some(12348)),
                12348 => (Some(12347), Some(12346)),
                _ => (None, None),
            };
            let loan_creation = matches!(template.id, 12324 | 12325 | 12326 | 12352 | 12354 | 12355 | 12356 | 12332 | 12333 | 12334 | 12340 | 12341 | 12342 | 12343);
            // I passi 1A.1 sono il cliente interno del wizard originale: il
            // footer appartiene al contenitore, sotto il cliente non sopra.
            let by = if loan_creation && template.id != 12324 { body_top + (template.h as f32 * scale_y) as i32 + 16 } else { origin.bottom - 33 };
            if loan_creation {
                let footer = Rect { left: origin.left, top: by - 15, right: origin.right, bottom: by + 33 };
                fill(hdc, footer, SURFACE);
                hline(hdc, footer.left, footer.right, footer.bottom - 1, BORDER);
                vline(hdc, footer.left, footer.top, footer.bottom, BORDER);
                vline(hdc, footer.right - 1, footer.top, footer.bottom, BORDER);
                if let Some(notice) = &dialog.notice {
                    text(hdc, fonts, footer.left + 12, by - 13, notice, Style::Small, INK);
                }
            }
            hline(hdc, origin.left + 11, origin.right - 10, by - 15, BORDER);
            let cancel_left = origin.right - 85;
            let next_left = cancel_left - 85;
            let back_left = next_left - 75;
            let mut button =
                |left: i32, width: i32, label: &str, action: Option<Act>, default: bool| {
                    let rect = Rect {
                        left,
                        top: by,
                        right: left + width,
                        bottom: by + 23,
                    };
                    let ink = dialog_button_face(hdc, rect, default, action.is_some());
                    let text_width = measure(hdc, fonts, Style::Body, label);
                    text(
                        hdc,
                        fonts,
                        left + (width - text_width).max(2) / 2,
                        by + 7,
                        label,
                        Style::Body,
                        ink,
                    );
                    if let Some(action) = action {
                        hits.add_labeled(
                            left,
                            by,
                            left + width,
                            by + 23,
                            action,
                            "Pulsante della procedura",
                        );
                    }
                };
            let back = if loan_creation {
                if template.id == 12324 { None } else { Some(Act::LoanWizardBack) }
            } else if template.id == 12345 {
                Some(Act::TemplateClose)
            } else {
                targets.0.map(Act::TemplateOpen)
            };
            let next_label = if matches!(template.id, 12343 | 12346) {
                "Fine"
            } else {
                "Avanti >"
            };
            let next = if loan_creation {
                Some(Act::LoanWizardNext)
            } else if template.id == 12346 {
                Some(Act::TemplateButton(1))
            } else if template.id == 12345 {
                // Il pulsante «Avanti >» della scelta apre il passo del radio
                // selezionato; senza azione resterebbe spento come il modello
                // DLU, che il pulsante non lo porta affatto.
                Some(Act::TemplateButton(1))
            } else {
                targets.1.map(Act::TemplateOpen)
            };
            button(back_left, 75, "< Indietro", back, false);
            // Nei cinque passi del wizard prestito «Avanti >» è il pulsante
            // predefinito, con il doppio bordo nero anche negli altri passi.
            button(
                next_left,
                75,
                next_label,
                next,
                true,
            );
            button(cancel_left, 75, "Annulla", Some(Act::TemplateClose), false);
        }

        // Il fuoco si vede: un filetto blu sotto il campo scelto.
        if let Some(index) = dialog.focus {
            if let Some(control) = template.controls.get(index) {
                if !control.class.eq_ignore_ascii_case("classbarnpict") {
                    let (cx, cy, cw, ch) = template_control_box(template.id, control);
                    let mut control_left = origin.left + (cx as f32 * scale) as i32;
                    let mut control_top = body_top + (cy as f32 * scale_y) as i32;
                    let control_right = control_left + (cw as f32 * scale) as i32;
                    let control_bottom = control_top + (ch as f32 * scale_y) as i32;
                    let (dx, dy) = loan_wizard_shift(template.id, cy);
                    control_left += dx;
                    control_top += dy;
                    if template.id == 12348 && control.id == 1069 {
                        control_top -= 1;
                    }
                    if template.id == 12348 && control.id == 1069 {
                        // L'originale mostra il caret nel campo vuoto, non la
                        // sottolineatura blu del fuoco generico.
                        vline(
                            hdc,
                            control_left + 5,
                            control_top + 2,
                            control_top + 15,
                            INK,
                        );
                    } else {
                        hline(
                            hdc,
                            control_left.max(origin.left + 3),
                            control_right.min(origin.right - 3),
                            control_bottom.min(footer_y - 2),
                            ACCENT,
                        );
                    }
                }
            }
        }
        // La barra si ridisegna sopra i controlli che partono da y=0: alcune
        // risorse del dump coprono il bordo superiore del cliente.
        dialog_accent(hdc, origin);
        paint_combo_list(hdc, fonts, dialog, &combo_rects, origin, hits);
        // Banco di prova del puntatore: ogni etichetta accorciata è annotata
        // con il suo rettangolo, così lo script può passarci sopra davvero.
        for (rect, tip) in hits.tips() {
            super::paint::tip_log(&format!(
                "TIP\t{}\t{}\t{}\t{}\t{}\t{}",
                template.id, rect.left, rect.top, rect.right, rect.bottom, tip
            ));
        }
    }

/// Campo che la risorsa dichiara STATIC ma che la procedura rende inseribile:
/// l'importo delle altre spese della 12341.
fn wizard_edit_field(template_id: i64, control: &TemplateControl) -> bool {
    template_id == 12341 && control.id == 13168
}

/// Elenco aperto di una casella combinata: pannello sopra il modulo, riga
/// scelta in evidenza e voci cliccabili. Filtro e frecce lo rendono usabile
/// anche con cento categorie.
fn paint_combo_list(
    hdc: Hdc,
    fonts: Fonts,
    dialog: &TemplateDialog,
    combos: &[(usize, Rect)],
    origin: Rect,
    hits: &mut Hits,
) {
    let Some(index) = dialog.combo_open else {
        return;
    };
    let Some((_, rect)) = combos.iter().find(|(other, _)| *other == index) else {
        return;
    };
    let rows = dialog.combo_visible(index);
    if rows.is_empty() {
        let panel = Rect {
            left: rect.left,
            top: rect.bottom + 1,
            right: rect.right,
            bottom: rect.bottom + 19,
        };
        fill(hdc, panel, SURFACE);
        hline(hdc, panel.left, panel.right, panel.top, BORDER_STRONG);
        hline(hdc, panel.left, panel.right, panel.bottom - 1, BORDER_STRONG);
        vline(hdc, panel.left, panel.top, panel.bottom, BORDER_STRONG);
        vline(hdc, panel.right - 1, panel.top, panel.bottom, BORDER_STRONG);
        text(
            hdc,
            fonts,
            panel.left + 4,
            panel.top + 3,
            "Nessuna voce",
            Style::Small,
            MUTED,
        );
        return;
    }
    const VISIBLE: usize = 10;
    let height = (rows.len().min(VISIBLE) as i32) * 15 + 2;
    let below = rect.bottom + 1;
    let top = if below + height <= origin.bottom - 4 {
        below
    } else {
        (rect.top - height - 1).max(origin.top + 4)
    };
    let panel = Rect {
        left: rect.left,
        top,
        right: rect.right,
        bottom: top + height,
    };
    fill(hdc, panel, SURFACE);
    hline(hdc, panel.left, panel.right, panel.top, BORDER_STRONG);
    hline(hdc, panel.left, panel.right, panel.bottom - 1, BORDER_STRONG);
    vline(hdc, panel.left, panel.top, panel.bottom, BORDER_STRONG);
    vline(hdc, panel.right - 1, panel.top, panel.bottom, BORDER_STRONG);
    let start = if dialog.combo_highlight >= VISIBLE {
        dialog.combo_highlight + 1 - VISIBLE
    } else {
        0
    };
    for (offset, (row, _)) in rows.iter().enumerate().skip(start).take(VISIBLE) {
        let row_top = panel.top + 1 + (offset - start) as i32 * 15;
        let row_rect = Rect {
            left: panel.left + 1,
            top: row_top,
            right: panel.right - 1,
            bottom: row_top + 15,
        };
        if offset == dialog.combo_highlight {
            fill(hdc, row_rect, ACCENT_SOFT);
            // Filetto d'accento sulla riga evidenziata: la tinta da sola è
            // troppo tenue per dire «è questa che sceglie Invio».
            vline(hdc, row_rect.left, row_rect.top, row_rect.bottom, ACCENT);
        }
        let label = ellipsis_tipped(
            row,
            hdc,
            fonts,
            Style::Body,
            (row_rect.right - row_rect.left - 8).max(10),
        );
        text(
            hdc,
            fonts,
            row_rect.left + 4,
            row_rect.top + 2,
            &label,
            Style::Body,
            INK,
        );
        hits.add_labeled(
            row_rect.left,
            row_rect.top,
            row_rect.right,
            row_rect.bottom,
            Act::TemplateListItem(index, offset),
            "Voce della casella combinata",
        );
    }
}

/// Barra d'accento superiore, sempre visibile anche quando un controllo
/// occupa la prima riga del cliente.
fn dialog_accent(hdc: Hdc, origin: Rect) {
    fill(
        hdc,
        Rect {
            left: origin.left + 1,
            top: origin.top + 1,
            right: origin.right - 1,
            bottom: origin.top + 2,
        },
        ACCENT,
    );
}

/// Rapporto delle etichette che non entrano come nel dump: quelle che vanno a
/// capo con più righe della risorsa e quelle che finiscono con i puntini. Le
/// righe del dump sono un a capo editoriale (`\n`), non una misura, quindi si
/// confrontano i conteggi. Scrive una riga TSV per caso su `MONEY_LABEL_LOG`;
/// senza la variabile non fa nulla. Il giro del catalogo lo usa per trovare in
/// blocco i difetti di impaginazione invece di scoprirli uno alla volta.
fn report_label(
    template: &DialogTemplate,
    control: &TemplateControl,
    label: &str,
    righe: usize,
    stanno: usize,
    elided: bool,
    room: i32,
) {
    use std::io::Write as _;
    let Ok(path) = std::env::var("MONEY_LABEL_LOG") else {
        return;
    };
    let righe_dump = label.split('\n').count().max(1);
    // `straripa` è il caso che conta: il testo occupa più righe di quelle che
    // stanno nel riquadro DLU del controllo, quindi esce dal proprio spazio.
    // `acapo` invece è solo la metrica del nostro carattere più larga di quella
    // dell'originale, dentro lo spazio che il controllo ha comunque a
    // disposizione.
    let motivo = if elided {
        "puntini"
    } else if righe > stanno {
        "straripa"
    } else if righe > righe_dump {
        "acapo"
    } else {
        return;
    };
    let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    else {
        return;
    };
    let _ = writeln!(
        file,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        template.module,
        template.id,
        control.id,
        motivo,
        righe_dump,
        stanno,
        righe,
        room,
        label.replace(['\t', '\n'], " ")
    );
}

/// Nome della finestra per la fascia del titolo. Il titolo della risorsa basta
/// quasi sempre; dove manca (o è solo un segnaposto) il nome lo dà
/// l'intestazione del template: prima il testo che la risorsa marca come
/// titolo del passo (`{{fnts=6}}`), poi la prima etichetta breve del modulo,
/// poi la sua prima riga. Meglio di una fascia vuota, e senza inventare nomi.
fn dialog_window_title(template: &DialogTemplate) -> String {
    let titolo = clean_title(&template.title);
    if !titolo.is_empty() {
        return titolo;
    }
    // La finestra di Money Express non ha un titolo nella risorsa.
    if template.module == "mnyagent" && template.id == 130 {
        return "Money Express".to_string();
    }
    let ordinate = ordinate_etichette(template);
    if let Some((_, control)) = ordinate
        .iter()
        .find(|(_, control)| control.text.contains("{{fnts=6}}"))
    {
        let testo = pulisci_etichetta(template.id, control);
        if !testo.is_empty() {
            return accorcia_nome(&testo);
        }
    }
    if let Some(testo) = ordinate
        .iter()
        .map(|(_, control)| pulisci_etichetta(template.id, control))
        .find(|testo| !testo.is_empty() && testo.chars().count() <= 40 && !testo.ends_with('.'))
    {
        return accorcia_nome(&testo);
    }
    ordinate
        .iter()
        .map(|(_, control)| pulisci_etichetta(template.id, control))
        .find(|testo| !testo.is_empty())
        .map(|testo| accorcia_nome(&testo))
        .unwrap_or_default()
}

/// Etichette del corpo in ordine di lettura, con il loro indice: servono a
/// ricavare il nome della finestra quando la risorsa non ne ha uno.
fn ordinate_etichette(template: &DialogTemplate) -> Vec<(usize, &TemplateControl)> {
    let mut ordinate: Vec<(usize, &TemplateControl)> = template
        .controls
        .iter()
        .enumerate()
        .filter(|(_, control)| {
            control.style_bits & WS_VISIBLE != 0 && control.y >= 0 && control.x >= 0
        })
        .filter(|(_, control)| {
            let class = control.class.to_lowercase();
            class.contains("static") || class.contains("moneytitle")
        })
        .collect();
    ordinate.sort_by_key(|(_, control)| (control.y, control.x));
    ordinate
}

/// Testo dell'etichetta senza acceleratore, segnaposto e due punti finali: la
/// sintassi dell'etichetta, non parte del nome.
fn pulisci_etichetta(template_id: i64, control: &TemplateControl) -> String {
    strip_template_tokens(&resolved_text(template_id, control))
        .replace('&', "")
        .trim()
        .trim_end_matches(':')
        .trim()
        .to_string()
}

/// Indice dell'etichetta che la risorsa marca come intestazione del passo
/// (`{{fnts=6}}`). È l'unica che si può togliere dal corpo senza perdere
/// contenuto: la fascia la ripete per intero.
fn indice_intestazione(template: &DialogTemplate) -> Option<usize> {
    ordinate_etichette(template)
        .into_iter()
        .find(|(_, control)| control.text.contains("{{fnts=6}}"))
        .map(|(index, _)| index)
}

/// Nome della finestra entro la misura della fascia: si chiude alla prima
/// parola che sfora, con i puntini, invece di finire tagliato a metà parola.
fn accorcia_nome(testo: &str) -> String {
    const MAX: usize = 64;
    if testo.chars().count() <= MAX {
        return testo.to_string();
    }
    let mut out = String::new();
    for parola in testo.split_whitespace() {
        let largo = out.chars().count() + if out.is_empty() { 0 } else { 1 } + parola.chars().count();
        if !out.is_empty() && largo > MAX {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(parola);
    }
    format!("{}…", out.trim_end_matches(['.', ',', ';']))
}

/// Cromo delle finestre con un disegno dedicato (Informazioni, riepilogo
/// prestito, importazione, stampa, Suggerimenti, Money Express). Loro
/// disegnano il contenuto a partire dal cliente: qui si aggiungono ombra,
/// superficie, barra d'accento e fascia con il nome della finestra.
fn special_chrome(
    hdc: Hdc,
    fonts: Fonts,
    template: &DialogTemplate,
    origin: Rect,
    frame_top: i32,
    hits: &mut Hits,
) {
    dialog_frame(hdc, origin, frame_top);
    dialog_header(
        hdc,
        fonts,
        &dialog_window_title(template),
        Rect {
            left: origin.left,
            top: frame_top,
            right: origin.right,
            bottom: origin.top - 1,
        },
        hits,
    );
}

/// Cromo unico delle finestre del catalogo: ombra fredda, superficie bianca,
/// barra d'accento in alto e bordo. I controlli restano dove sono.
fn dialog_frame(hdc: Hdc, origin: Rect, frame_top: i32) {
    let top = frame_top.min(origin.top);
    // Ombra in due passi: un guscio chiaro staccato dal foglio, non il bordo
    // grigio offset della vecchia finestra.
    fill(
        hdc,
        Rect {
            left: origin.left + 3,
            top: top + 3,
            right: origin.right + 3,
            bottom: origin.bottom + 3,
        },
        CARD_SHADOW,
    );
    fill(
        hdc,
        Rect {
            left: origin.left,
            top,
            right: origin.right,
            bottom: origin.bottom,
        },
        SURFACE,
    );
    if top < origin.top {
        // Filo fra intestazione e modulo: il contenuto resta un foglio unico,
        // ma il nome della finestra ha il suo spazio.
        hline(hdc, origin.left + 1, origin.right - 1, origin.top - 1, BORDER);
    }
    fill(
        hdc,
        Rect {
            left: origin.left,
            top: top + 1,
            right: origin.right,
            bottom: top + 3,
        },
        ACCENT,
    );
    hline(hdc, origin.left, origin.right, origin.bottom - 1, BORDER);
    vline(hdc, origin.left, top, origin.bottom, BORDER);
    vline(hdc, origin.right - 1, top, origin.bottom, BORDER);
}

/// Intestazione del foglio: nome della finestra e chiusura. Il titolo della
/// risorsa non aveva spazio e la X non esisteva: senza, un dialogo del
/// catalogo resta un rettangolo anonimo e non si sa cosa si sta per fare.
fn dialog_header(hdc: Hdc, fonts: Fonts, title: &str, rect: Rect, hits: &mut Hits) {
    if rect.bottom - rect.top < 16 || rect.right - rect.left < 60 {
        return;
    }
    let close = Rect {
        left: rect.right - 26,
        top: rect.top + 4,
        right: rect.right - 6,
        bottom: rect.bottom - 4,
    };
    // Fascia dell'intestazione: un fondo tenue e un filo d'accento separano il
    // nome della finestra dal modulo. Il corpo resta bianco, la gerarchia si
    // legge a colpo d'occhio anche su una finestra alta 60 px.
    fill(
        hdc,
        Rect {
            left: rect.left + 1,
            top: rect.top + 3,
            right: rect.right - 1,
            bottom: rect.bottom,
        },
        ACCENT_SOFT,
    );
    hline(
        hdc,
        rect.left + 1,
        rect.right - 1,
        rect.bottom,
        ACCENT_LIGHT,
    );
    if !title.is_empty() {
        let room = (rect.right - rect.left - 52).max(40);
        // Titolo di finestra: la misura dei titoli, non il corpo del modulo.
        // Se non entra, scende di un gradino invece di diventare «…».
        let style = if measure(hdc, fonts, Style::DialogHeading, title) <= room {
            Style::DialogHeading
        } else {
            Style::DialogSmallBold
        };
        if measure(hdc, fonts, style, title) <= room {
            text(
                hdc,
                fonts,
                rect.left + 14,
                rect.top + 5,
                title,
                style,
                ACCENT_DARK,
            );
        } else {
            // Titolo più lungo della barra: due righe dentro la fascia,
            // invece di un nome di finestra mozzato.
            for (row, line) in wrap_lines_style(hdc, fonts, title, room, 2, style)
                .iter()
                .enumerate()
            {
                text(
                    hdc,
                    fonts,
                    rect.left + 14,
                    rect.top + 4 + row as i32 * 12,
                    line,
                    style,
                    ACCENT_DARK,
                );
            }
        }
    }
    // Chiusura: un bottone tondo freddo, non una croce nuda sul bordo.
    {
        let face = Rect {
            left: close.left + 1,
            top: close.top + 2,
            right: close.right - 1,
            bottom: close.bottom - 2,
        };
        unsafe {
            let brush = CreateSolidBrush(SURFACE);
            let pen = CreatePen(0, 1, BORDER_STRONG);
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            RoundRect(
                hdc,
                face.left,
                face.top,
                face.right,
                face.bottom,
                8,
                8,
            );
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }
    // X di chiusura disegnata a pixel: il glifo Unicode non c'è in tutti i
    // caratteri di sistema e diventerebbe un quadrato.
    let cx = (close.left + close.right) / 2;
    let cy = (close.top + close.bottom) / 2;
    for i in 0..9 {
        fill(
            hdc,
            Rect {
                left: cx - 4 + i,
                top: cy - 4 + i,
                right: cx - 3 + i,
                bottom: cy - 3 + i,
            },
            INK_SOFT,
        );
        fill(
            hdc,
            Rect {
                left: cx + 4 - i,
                top: cy - 4 + i,
                right: cx + 5 - i,
                bottom: cy - 3 + i,
            },
            INK_SOFT,
        );
    }
    hits.add(close.left, close.top, close.right, close.bottom, Act::TemplateClose);
}

/// Spazio utile a destra di un'etichetta. I rettangoli DLU delle etichette
/// sono spesso più stretti del testo in Segoe UI: tagliarle con i puntini
/// rendeva illeggibili finestre come «Nuovo nome» («Nuovo no…»). Il limite è
/// il primo controllo interattivo che sta sulla stessa riga, oppure il bordo
/// del foglio. La posizione dei controlli non cambia: si allarga solo il testo,
/// che nell'originale era auto-size.
fn room_to_right(
    template: &DialogTemplate,
    dialog: &TemplateDialog,
    index: usize,
    layout: &TemplateLayout,
) -> i32 {
    // Un'etichetta molto corta (il «10.» di un questionario) non deve essere
    // limitata dal testo che le sta subito a destra: si accorcerebbe a «1…».
    let short_label = dialog.values[index].trim().chars().count() <= 4;
    let (cx, cy, cw, ch) = template_control_box(template.id, &template.controls[index]);
    let top = layout.body_top + (cy as f32 * layout.scale_y) as i32;
    let bottom = top + (ch as f32 * layout.scale_y) as i32;
    // Solo i controlli che stanno davvero a destra del nostro: uno alla stessa
    // x (una colonna affiancata) non deve ridurre lo spazio a zero.
    let own_right = layout.origin.left + ((cx + cw) as f32 * layout.scale) as i32;
    let mut limit = layout.origin.right - 8;
    for (other, control) in template.controls.iter().enumerate() {
        if other == index || control.style_bits & WS_VISIBLE == 0 || dialog.hidden[other] {
            continue;
        }
        let class = control.class.to_lowercase();
        // Etichette e gruppi non delimitano il testo, salvo un'etichetta con
        // un valore vero alla stessa altezza: quella è il campo accanto e il
        // testo non deve scavalcarla.
        if class.contains("static") || class.contains("moneytitle") {
            let value = dialog.values[other].trim();
            let (ox, oy, _, oh) = template_control_box(template.id, control);
            let other_top = layout.body_top + (oy as f32 * layout.scale_y) as i32;
            let other_bottom = other_top + (oh as f32 * layout.scale_y) as i32;
            let left = layout.origin.left + (ox as f32 * layout.scale) as i32;
            let own_left = layout.origin.left + (cx as f32 * layout.scale) as i32;
            // Stessa riga solo se i due riquadri si coprono davvero: le
            // colonne di «Riepilogo risultati» sono impilate a 5 DLU e un
            // contatto di un pixel non è una riga accanto. Un valore che
            // comincia a sinistra del testo non gli ruba lo spazio.
            let overlap = other_bottom.min(bottom) - other_top.max(top);
            let shorter = (bottom - top).min(other_bottom - other_top).max(1);
            let same_row = overlap * 100 >= shorter * 60;
            if value.is_empty() || short_label || !same_row || left <= own_left + 3 {
                continue;
            }
            limit = limit.min(left - 3);
            continue;
        }
        if class.contains("classbarn") || TemplateDialog::is_group(control) {
            continue;
        }
        let (ox, oy, _, oh) = template_control_box(template.id, control);
        let other_top = layout.body_top + (oy as f32 * layout.scale_y) as i32;
        let other_bottom = other_top + (oh as f32 * layout.scale_y) as i32;
        if other_bottom <= top + 1 || other_top >= bottom - 1 {
            continue;
        }
        let left = layout.origin.left + (ox as f32 * layout.scale) as i32;
        if left >= own_right {
            // Due pixel dal bordo del controllo vicino: bastano a non
            // toccarlo e recuperano lo spazio che la troncatura rubava.
            // Tre pixel dal bordo del controllo vicino: l'inchiostro
            // antialiasato arriva a due, quindi l'etichetta non tocca mai
            // il valore che le sta a destra.
            limit = limit.min(left - 3);
        }
    }
    limit
}

/// Righe che contengono tutte le parole del testo, con il font più grande che
/// ci riesce: prima il corpo del dialogo, poi quello ridotto. `None` quando
/// nemmeno il ridotto basta; il chiamante sceglie l'ultima risorsa. Il dump
/// usa `\n` per separare le righe, ma qui l'a capo lo decide la larghezza
/// reale: un testo lungo non deve mai perdere parole.
/// Passo verticale che corrisponde al corpo scelto: le righe piccole stanno
/// più strette, altrimenti due righe consecutive si toccherebbero.
fn line_pitch(style: Style, normal: i32) -> i32 {
    match style {
        Style::DialogSmall | Style::DialogSmallBold => 10,
        Style::DialogTiny | Style::DialogTinyBold => 9,
        _ => normal,
    }
}

fn wrapped_lines(
    hdc: Hdc,
    fonts: Fonts,
    label: &str,
    room: i32,
    max_lines: usize,
    avail_px: i32,
) -> Option<(Style, Vec<String>)> {
    // Il dump separa con `\n` il titolo di un radio dal suo testo di aiuto:
    // quel a capo è una scelta editoriale, non un dettaglio da appiattire.
    let paragraphs: Vec<&str> = label.split('\n').collect();
    let words: Vec<&str> = label.split_whitespace().collect();
    // Il corpo ridotto è alto 9 px: nella stessa altezza stanno più righe, con
    // passo 10 invece di 11. È la seconda possibilità prima di arrendersi.
    let small_lines = (((avail_px + 3) / 10).max(1) as usize).min(40);
    let tiny_lines = (((avail_px + 2) / 9).max(1) as usize).min(40);
    // Il numero di righe non basta: ogni riga occupa il suo passo, e se il
    // controllo sotto è a 13 px il testo non può scendere oltre. Senza questo
    // limite le etichette dei radio nei moduli fitti si stampavano una sopra
    // l'altra.
    // Un blocco editoriale (`<br>`) può usare tutto lo spazio che gli lascia
    // il controllo successivo; un'etichetta semplice no, altrimenti nei moduli
    // fitti le righe invadono il campo sotto.
    let fit = |style: Style, cap: usize| -> usize {
        if label.contains('\n') {
            return cap;
        }
        let pitch = line_pitch(style, 12).max(1) as i32;
        cap.min((((avail_px + pitch - 1) / pitch).max(1)) as usize)
    };
    for (style, cap) in [
        (Style::Dialog, fit(Style::Dialog, max_lines)),
        (Style::DialogSmall, fit(Style::DialogSmall, small_lines)),
        (Style::DialogTiny, fit(Style::DialogTiny, tiny_lines)),
    ] {
        let mut lines: Vec<String> = Vec::new();
        for paragraph in &paragraphs {
            if paragraph.trim().is_empty() {
                continue;
            }
            let left = cap.saturating_sub(lines.len()).max(1);
            lines.extend(wrap_lines_style(hdc, fonts, paragraph, room, left, style));
        }
        let shown: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        // Una parola singola più larga dello spazio non è «entrata»: senza
        // questo controllo una tabella di pulsanti stretti stampava ogni
        // etichetta a tutta larghezza sopra quella accanto.
        let fits = lines
            .iter()
            .all(|line| measure(hdc, fonts, style, line) <= room + 1);
        if shown == words && fits {
            return Some((style, lines));
        }
    }
    // Ultima possibilità: appiattire gli a capo editoriali per guadagnare
    // una riga, prima di dichiarare il caso strutturale.
    let flat = label.replace('\n', " ");
    for (style, cap) in [
        (Style::Dialog, fit(Style::Dialog, max_lines)),
        (Style::DialogSmall, fit(Style::DialogSmall, small_lines)),
        (Style::DialogTiny, fit(Style::DialogTiny, tiny_lines)),
    ] {
        let lines = wrap_lines_style(hdc, fonts, &flat, room, cap, style);
        let shown: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        let fits = lines
            .iter()
            .all(|line| measure(hdc, fonts, style, line) <= room + 1);
        if shown == words && fits {
            return Some((style, lines));
        }
    }
    None
}

/// Fondo libero sotto un controllo, prima del primo controllo visibile che
/// gli sta sotto nella stessa colonna: un'etichetta lunga può crescere in
/// basso fin lì invece di essere tagliata.
fn bottom_room(
    template: &DialogTemplate,
    dialog: &TemplateDialog,
    index: usize,
    layout: &TemplateLayout,
    left: i32,
    right: i32,
    top: i32,
    suppressed: &[bool],
) -> i32 {
    let mut limit = layout.footer_y - 2;
    for (other, control) in template.controls.iter().enumerate() {
        if other == index
            || control.style_bits & WS_VISIBLE == 0
            || dialog.hidden[other]
            || suppressed[other]
            // Un'etichetta impaginata a mano è già stata sistemata dal
            // pittore: non deve né limitare le altre né essere limitata.
            || static_label_shift(template.id, control) != 0
        {
            continue;
        }
        let (ox, oy, ow, _) = template_control_box(template.id, control);
        let other_left = layout.origin.left + (ox as f32 * layout.scale) as i32;
        let other_right = layout.origin.left + ((ox + ow) as f32 * layout.scale) as i32;
        let other_top = layout.body_top
            + (oy as f32 * layout.scale_y) as i32
            + if control.class.to_lowercase().contains("static") {
                static_label_shift(template.id, control)
            } else {
                0
            };
        if other_top <= top || other_right <= left || other_left >= right {
            continue;
        }
        limit = limit.min(other_top - 2);
    }
    limit
}

/// Vero quando la finestra ha un pulsante di conferma predefinito che il
/// motore tiene spento perché il flusso non è ancora collegato. I wizard e i
/// moduli con footer proprio hanno già la loro spiegazione e sono esclusi.
fn primary_disabled(template: &DialogTemplate, dialog: &TemplateDialog) -> bool {
    if dialog.wired {
        return false;
    }
    if matches!(
        template.id,
        130 | 131 | 12000 | 12072 | 12233 | 12324 | 12345 | 12346 | 12347 | 12348 | 12454 | 16168
    ) {
        return false;
    }
    template
        .controls
        .iter()
        .enumerate()
        .any(|(index, control)| {
            TemplateDialog::is_button(control)
                && !TemplateDialog::is_check(control)
                && !TemplateDialog::is_radio(control)
                && control.style_bits & 1 != 0
                && control.style_bits & WS_VISIBLE != 0
                && !dialog.hidden[index]
                && {
                    let label = dialog.values[index].to_lowercase();
                    label.contains("ok") || label.contains("avanti") || label.contains("fine")
                }
        })
}

/// Arte laterale delle procedure guidate: pannello procedurale, non una
/// bitmap del prodotto storico. Stessa composizione per conti e prestiti,
/// così il catalogo non torna a mescolare illustrazioni di epoche diverse.
fn paint_side_art(hdc: Hdc, fonts: Fonts, rect: Rect, label: &str, note: &str) {
    // Pannello chiaro, forme morbide e una piccola scheda: l'illustrazione
    // non deve dominare la finestra né sembrare una bitmap del 1999.
    fill(hdc, rect, SURFACE_MUTED);
    let width = rect.right - rect.left;
    let canvas = Canvas::new(hdc, fonts);
    let ox = rect.left;
    let oy = rect.top;
    canvas.ellipse(
        Rect {
            left: ox + width - 74,
            top: oy + 12,
            right: ox + width + 18,
            bottom: oy + 104,
        },
        ACCENT_SOFT,
    );
    canvas.ellipse(
        Rect {
            left: ox + width - 52,
            top: oy + 34,
            right: ox + width - 4,
            bottom: oy + 82,
        },
        ACCENT_LIGHT,
    );
    let card = Rect {
        left: ox + 14,
        top: oy + 26,
        right: rect.right - 14,
        bottom: oy + 138,
    };
    canvas.round_rect(
        Rect {
            left: card.left,
            top: card.top + 2,
            right: card.right,
            bottom: card.bottom + 2,
        },
        9,
        CARD_SHADOW,
        CARD_SHADOW,
    );
    canvas.round_rect(card, 9, SURFACE, BORDER);
    // Mini grafico dentro la scheda: barre, non una linea sintetica.
    let base = card.bottom - 20;
    let bars = [18, 30, 24, 42, 34, 50];
    for (index, height) in bars.into_iter().enumerate() {
        let x = card.left + 14 + index as i32 * 16;
        canvas.round_rect(
            Rect {
                left: x,
                top: base - height,
                right: x + 8,
                bottom: base,
            },
            2,
            if index == 5 { ACCENT } else { ACCENT_LIGHT },
            if index == 5 { ACCENT } else { ACCENT_LIGHT },
        );
    }
    fill(
        hdc,
        Rect {
            left: card.left + 32,
            top: card.top + 22,
            right: card.left + 32 + 54,
            bottom: card.top + 26,
        },
        BORDER_STRONG,
    );
    fill(
        hdc,
        Rect {
            left: card.left + 32,
            top: card.top + 34,
            right: card.left + 32 + 36,
            bottom: card.top + 38,
        },
        BORDER,
    );
    text(
        hdc,
        fonts,
        ox + 14,
        rect.bottom - 45,
        label,
        Style::Bold,
        ACCENT_DARK,
    );
    text(
        hdc,
        fonts,
        ox + 14,
        rect.bottom - 27,
        note,
        Style::Small,
        MUTED,
    );
}

/// Nome del campo scritto dentro una combo vuota. Il dump non ha etichette
/// accanto a queste caselle: senza segnaposto due elenchi vuoti sono
/// indistinguibili e non si sa quale sia categoria e quale sottocategoria.
/// Se la categoria è già scelta ma non ha figli, la sottocategoria lo dice in
/// chiaro invece di lasciare un segnaposto che sembra un campo da riempire.
fn combo_hint(
    template_id: i64,
    control_id: i64,
    rows: usize,
    category_chosen: bool,
) -> &'static str {
    match (template_id, control_id) {
        (12340, 13151) if rows == 0 && category_chosen => "Nessuna sottocategoria",
        (12340, 13150) => "Categoria",
        (12340, 13151) => "Sottocategoria",
        _ => "",
    }
}

/// Titolo e sottotitolo del pannello illustrato: dicono a che punto della
/// procedura si è, invece di ripetere il nome dell'area su ogni passo. Il
/// disegno non si sposta: cambia solo il testo dentro al pannello.
fn side_caption(id: i64) -> (&'static str, &'static str) {
    match id {
        12323 | 12324 => ("Prestito", "Introduzione"),
        12325 => ("Prestito", "Tipo di prestito"),
        12326 => ("Prestito", "Nome e valuta"),
        12328 => ("Prestito", "Registrazione pagamenti"),
        12332 => ("Prestito", "Metodo di calcolo"),
        12333 | 12334 | 12335 => ("Prestito", "Importo e durata"),
        12340 => ("Prestito", "Categorie"),
        12341 => ("Prestito", "Altre spese"),
        12342 => ("Prestito", "Programmazione"),
        12343 => ("Prestito", "Riepilogo"),
        131 => ("Conti", "Istituto finanziario"),
        _ => ("Procedura", "Passo guidato"),
    }
}

/// Cromo unico dei pulsanti dei dialoghi: superficie bianca, bordo freddo,
/// predefinito in accento. Restituisce il colore dell'inchiostro da usare per
/// l'etichetta, così i diversi renderer non duplicano la regola.
fn dialog_button_face(hdc: Hdc, rect: Rect, default: bool, enabled: bool) -> u32 {
    // Tre pesi visivi distinti: il predefinito è l'unico pieno d'accento, il
    // secondario è una superficie chiara con il bordo freddo, lo spento non ha
    // rilievo. Prima predefinito e secondario avevano lo stesso peso e in
    // «Esegui backup» / «Non eseguire» non si leggeva quale fosse l'azione
    // consigliata.
    let (face, edge, ink) = if !enabled {
        (SURFACE_MUTED, BORDER, MUTED)
    } else if default {
        // Pieno scuro, non accento chiaro: sul foglio bianco il primario deve
        // essere il punto più scuro della finestra dopo il titolo.
        (ACCENT_DARK, ACCENT_DARK, WHITE)
    } else {
        (SURFACE, BORDER_STRONG, INK)
    };
    unsafe {
        let brush = CreateSolidBrush(face);
        let pen = CreatePen(0, 1, edge);
        let old_brush = SelectObject(hdc, brush);
        let old_pen = SelectObject(hdc, pen);
        RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, 10, 10);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        DeleteObject(pen);
        DeleteObject(brush);
    }
    // Luce in cima e ombra sul fondo dentro il bordo: il pulsante acquista
    // spessore restando nel suo rettangolo, quindi i controlli non si muovono.
    if enabled {
        hline(
            hdc,
            rect.left + 5,
            rect.right - 5,
            rect.top + 1,
            if default { ACCENT } else { WHITE },
        );
        hline(
            hdc,
            rect.left + 5,
            rect.right - 5,
            rect.bottom - 2,
            if default { ACCENT_DARK } else { BORDER },
        );
    }
    ink
}

/// DLU verticale in px, derivata dal font DS_SETFONT della risorsa. Windows
/// divide l'altezza di cella del font per 8: una cella Tahoma 8 pt a 96 DPI
/// è 13 px, quindi la DLU verticale vale 1,625 px, non 1,5.
fn template_scale_y(template: &DialogTemplate) -> f32 {
    if template.font_weight == 0 {
        // Font di sistema del template (peso 0): la cattura 130/131 misura
        // 1,5 px per DLU verticale.
        1.5
    } else {
        // Tahoma 8 pt esplicito: cella di 13 px su 8 unità DLU.
        1.625
    }
}

/// Geometria della finestra nativa: scala DLU→px, rettangolo esterno e area
/// del cliente originale. La barra del titolo e il footer sono aggiunti
/// sopra e sotto, non sottratti ai controlli.
#[derive(Clone, Copy)]
struct TemplateLayout {
    scale: f32,
    /// La DLU verticale non è quella orizzontale: dipende dall'altezza di
    /// cella del font DS_SETFONT (8 unità per cella). Tahoma 8 pt a 96 DPI
    /// ha una cella di 13 px, quindi 13/8 = 1,625 px per DLU verticale.
    scale_y: f32,
    origin: Rect,
    body_top: i32,
    footer_y: i32,
    /// Bordo alto del foglio, comprensivo dell'intestazione col nome della
    /// finestra. I controlli partono da `body_top`, che non cambia: il titolo
    /// si aggiunge sopra, non ruba spazio alla geometria DLU.
    frame_top: i32,
}

/// Geometria dei controlli. Il dump della 12347 ha due campi e due etichette
/// nello stesso punto (13146/13149 e 13436/13437): sono varianti alternative
/// dell'originale, ma il nostro flusso usa entrambi. Qui vengono distanziate
/// in due righe, senza toccare il resto della finestra.
/// Margine dei passi della modifica prestito misurato sulle catture: il
/// template DLU parte dal bordo interno del cliente, mentre la finestra
/// originale aggiunge il margine della cornice. Titoli e contenuto hanno
/// scostamenti diversi, quindi si tengono separati.
fn loan_wizard_shift(template_id: i64, cy: i32) -> (i32, i32) {
    match template_id {
        12324 => (2, if cy < 10 { 9 } else { 13 }),
        12345 => (10, if cy < 10 { 9 } else { 10 }),
        12347 | 12348 => (10, if cy < 10 { 9 } else { 13 }),
        _ => (0, 0),
    }
}

/// Due intestazioni del passo «Importo della rata» sono più larghe della
/// colonna che il dump assegna loro (45 DLU): la parola che entra resta a
/// video, il nome intero passa nel tooltip del controllo.
/// Ritocchi di impaginazione delle sole etichette: i controlli non si
/// muovono. La terza riga del passo «Importo della rata» è nel dump a 2 DLU
/// dalla seconda, quindi la sua etichetta scende di una riga per non
/// stampare due testi uno sull'altro.
fn static_label_shift(template_id: i64, control: &TemplateControl) -> i32 {
    match (template_id, control.id) {
        // Le due righe del dump distano 2 DLU: la seconda scende di 4 px e la
        // terza di 16, così le tre etichette stanno su righe distinte.
        (12337, 13118) => 4,
        (12337, 13120) => 16,
        // La casella di 12336 occupa due righe (16 px) e finirebbe sopra
        // l'etichetta qui sotto: l'etichetta scende di mezza riga.
        (12336, 13120) => 8,
        // Le due intestazioni sono a 2 DLU di distanza: si allineano sulla
        // riga più alta, così «Regolare» e «Straordinario» hanno la stessa base.
        (12337, 13436) => -3,
        // In 12343 i riepiloghi distano 10 e 8 DLU, meno dell'altezza di una
        // riga: senza respiro «Tipo prestito:» finiva sopra «Prestito:».
        // Le due righe sotto scendono di 3 e 6 px, valori appaiati.
        (12343, 13443) => 3,
        (12343, 13158) => 6,
        (12343, 13160) => 6,
        // Nel riepilogo i valori e le etichette condividono la stessa riga:
        // non lasciare che il sollevamento automatico anticipi i valori.
        (12343, 13167 | 13190 | 13169 | 13178 | 13171 | 13177 | 13174 | 13191 | 13175 | 13192) => 1,
        _ => 0,
    }
}

/// Le due intestazioni di colonna della 12337 non entrano nella loro cella nel
/// corpo normale: vanno scritte piccole e con la stessa altezza, altrimenti
/// una riga sembra più alta dell'altra.
fn static_caption(template_id: i64, control: &TemplateControl) -> Option<&'static str> {
    match (template_id, control.id) {
        (12337, 13436) => Some("Regolare"),
        (12337, 13437) => Some("Straordinario"),
        _ => None,
    }
}

fn static_header_style(template_id: i64, control: &TemplateControl) -> Option<Style> {
    match (template_id, control.id) {
        (12337, 13436 | 13437) => Some(Style::DialogSmall),
        // Le quattro righe del riepilogo (più quella del saldo) hanno 13 DLU
        // di passo: a 11 pt «Capitale più interessi:» andava a capo e la
        // seconda riga finiva sopra «Saldo finale:». A 9 pt ogni etichetta
        // resta su una riga sola.
        (12334, 13154 | 13155 | 13157 | 13159 | 13161) => Some(Style::DialogSmall),
        _ => None,
    }
}

fn template_control_box(template_id: i64, control: &TemplateControl) -> (i32, i32, i32, i32) {
    // Il passo «Assegnare un istituto finanziario» usa la geometria del
    // template 130 per il paragrafo: il dump 131 lo dà a 94/185, mentre la
    // cattura certificata lo mostra a 93/189 (come il 130).
    if template_id == 131 && control.id == 1230 {
        return (93, 100, 189, 74);
    }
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

/// Riquadro del controllo nella posizione in cui il pittore lo disegna:
/// le etichette spostate per impaginazione non vanno confrontate con la
/// geometria grezza del dump.
fn shifted_box(template: &DialogTemplate, control: &TemplateControl) -> (i32, i32, i32, i32) {
    let (x, y, w, h) = template_control_box(template.id, control);
    let shift = if control.class.to_lowercase().contains("static") {
        static_label_shift(template.id, control)
    } else {
        0
    };
    if shift == 0 {
        return (x, y, w, h);
    }
    let dy = (shift as f32 / template_scale_y(template)).round() as i32;
    (x, y + dy, w, h)
}

fn overlap_area(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> i32 {
    let left = a.0.max(b.0);
    let top = a.1.max(b.1);
    let right = (a.0 + a.2).min(b.0 + b.2);
    let bottom = (a.1 + a.3).min(b.1 + b.3);
    (right - left).max(0) * (bottom - top).max(0)
}

/// Il dump contiene varianti alternative dello stesso testo o dello stesso
/// campo: il runtime originale ne mostrava una sola. Qui si sceglie la più
/// piccola per le etichette e la prima per i campi, evitando che due testi
/// finiscano uno sopra l'altro. I gruppi non entrano nella regola.
/// Per la sovrapposizione una combo vale solo per la sua riga chiusa: i 85
/// DLU del dump sono l'ingombro dell'elenco a discesa, non della casella.
fn clash_box(template: &DialogTemplate, control: &TemplateControl) -> (i32, i32, i32, i32) {
    let mut rect = shifted_box(template, control);
    if template.id == 12340 && matches!(control.id, 13150 | 13151) {
        rect.3 = rect.3.min(14);
    }
    rect
}

fn suppress_overlaps(template: &DialogTemplate, dialog: &TemplateDialog) -> Vec<bool> {
    let count = template.controls.len();
    let mut suppressed = vec![false; count];
    let visible = |index: usize| {
        template.controls[index].style_bits & WS_VISIBLE != 0 && !dialog.hidden[index]
    };
    // Le righe di «Riepilogo risultati» impilate a 5 DLU: il secondo tasso e
    // gli scaglioni oltre 6/10 anni sono varianti che il runtime originale
    // mostrava al posto delle righe principali. Il nostro prestito non le
    // calcola, quindi tenerle accese significa stampare etichette una sopra
    // l'altra; restano fuori dal disegno come le altre varianti del dump.
    const LOAN_SUMMARY_ALTERNATES: &[i64] = &[
        13418, 13419, 13420, 13421, 13422, 13423, 13429, 13431, 13432, 13433, 13435, 13440,
        13441, 13442, 13445,
    ];
    for i in 0..count {
        if !visible(i) {
            continue;
        }
        if (12333..=12338).contains(&template.id)
            && LOAN_SUMMARY_ALTERNATES.contains(&template.controls[i].id)
        {
            suppressed[i] = true;
            continue;
        }
        let ci = &template.controls[i];
        let class_i = ci.class.to_lowercase();
        let box_i = clash_box(template, ci);
        let area_i = box_i.2 * box_i.3;
        let static_i = class_i.contains("static");
        let input_i = TemplateDialog::is_edit(ci)
            || TemplateDialog::is_combo(ci)
            || TemplateDialog::is_list(ci);
        if static_i {
            for j in 0..count {
                if i == j || !visible(j) {
                    continue;
                }
                let cj = &template.controls[j];
                let class_j = cj.class.to_lowercase();
                let box_j = clash_box(template, cj);
                let overlap = overlap_area(box_i, box_j);
                if class_j.contains("static") {
                    let area_j = box_j.2 * box_j.3;
                    let common = area_i.min(area_j).max(1);
                    if overlap * 100 >= common * 55
                        && (area_i > area_j || (area_i == area_j && i > j))
                    {
                        suppressed[i] = true;
                        break;
                    }
                } else if TemplateDialog::is_edit(cj)
                    || TemplateDialog::is_combo(cj)
                    || TemplateDialog::is_list(cj)
                {
                    if overlap * 100 >= area_i.max(1) * 50 {
                        suppressed[i] = true;
                        break;
                    }
                } else if TemplateDialog::is_check(cj) || TemplateDialog::is_radio(cj) {
                    // Le didascalie lunghe del dump stanno sotto il radio, ma
                    // nella lista compatta finirebbero sopra il radio dopo.
                    // Solo se il radio non ha già un testo proprio: altrimenti
                    // lo STATIC è l'etichetta di un'altra riga e spegnerla
                    // lascia un campo senza nome (12336, «Durata prestito»).
                    if !dialog.values[j].trim().is_empty() {
                        continue;
                    }
                    if overlap * 100 >= area_i.max(1) * 40 {
                        suppressed[i] = true;
                        break;
                    }
                }
            }
        } else if TemplateDialog::is_radio(ci) || TemplateDialog::is_check(ci) {
            // Alcune risorse hanno due varianti della stessa opzione nello
            // stesso punto: una etichetta breve e una lunga. Quella lunga
            // invade i campi a destra, quindi resta la variante compatta.
            for j in 0..count {
                if i == j || !visible(j) {
                    continue;
                }
                let cj = &template.controls[j];
                let same_kind = (TemplateDialog::is_radio(ci) && TemplateDialog::is_radio(cj))
                    || (TemplateDialog::is_check(ci) && TemplateDialog::is_check(cj));
                if !same_kind {
                    continue;
                }
                let box_j = template_control_box(template.id, cj);
                let area_j = box_j.2 * box_j.3;
                let common = area_i.min(area_j).max(1);
                if overlap_area(box_i, box_j) * 100 >= common * 55
                    && (area_i > area_j || (area_i == area_j && i > j))
                {
                    suppressed[i] = true;
                    break;
                }
            }
        } else if input_i {
            for j in 0..i {
                if !visible(j) {
                    continue;
                }
                let cj = &template.controls[j];
                let same_kind = (TemplateDialog::is_edit(ci) && TemplateDialog::is_edit(cj))
                    || (TemplateDialog::is_combo(ci) && TemplateDialog::is_combo(cj))
                    || (TemplateDialog::is_list(ci) && TemplateDialog::is_list(cj));
                if !same_kind {
                    continue;
                }
                let box_j = clash_box(template, cj);
                let area_j = box_j.2 * box_j.3;
                let common = area_i.min(area_j).max(1);
                if overlap_area(box_i, box_j) * 100 >= common * 55 {
                    suppressed[i] = true;
                    break;
                }
            }
        }
    }
    suppressed
}

const AGENT_HEADER: u32 = ACCENT_DARK;
const AGENT_FOOTER: u32 = SURFACE_MUTED;
const AGENT_SCROLL: u32 = SURFACE_MUTED;
const AGENT_THUMB: u32 = BORDER_STRONG;
const AGENT_PURPLE: u32 = ACCENT;

/// Disegna la finestra Money Express originale. Non usa il corpo dei dialoghi
/// del catalogo: mnyagent ha un client 512×312, un'intestazione blu, un footer
/// beige e il contenuto HTML del controllo `ClassMoneyHtmlLite`.
/// Variante runtime del rapportino di importazione: il RT_DIALOG 12072 è il
/// file dialog classico, mentre il comando di importazione apre il picker
/// OFC/OFX con la casella informativa, «Cerca in», l'elenco e Importa.
fn paint_import_report(
    hdc: Hdc,
    origin: Rect,
    dialog: &TemplateDialog,
    hits: &mut Hits,
    fonts: Fonts,
) {
    let ox = origin.left;
    let oy = origin.top;
    dialog_frame(hdc, origin, origin.top);
    // Riquadro informativo: la cattura lo vuole da 12 a 416 e da 16 a 122,
    // con il fondo crema 247 e il filetto esterno a 11/417 e 15/123.
    let info = Rect {
        left: ox + 12,
        top: oy + 16,
        right: ox + 417,
        bottom: oy + 123,
    };
    fill(hdc, info, ACCENT_SOFT);
    hline(hdc, info.left - 1, info.right, info.top - 1, BORDER);
    hline(hdc, info.left - 1, info.right, info.bottom, BORDER);
    vline(hdc, info.left - 1, info.top - 1, info.bottom + 1, BORDER);
    vline(hdc, info.right, info.top - 1, info.bottom + 1, BORDER);
    // Il riquadro è largo 381 px utili: i testi vanno a capo dentro di lui,
    // non oltre il bordo del foglio.
    let room = (info.right - (ox + 28) - 8).max(80);
    for (row, line) in wrap_lines_style(
        hdc,
        fonts,
        "Per importare un file OFC o OFX, selezionarlo, quindi fare clic su Importa.",
        room,
        2,
        Style::Body,
    )
    .iter()
    .enumerate()
    {
        text(
            hdc,
            fonts,
            ox + 28,
            oy + 44 + row as i32 * 12,
            line,
            Style::Body,
            INK,
        );
    }
    let qif = "Per importare file in formato QIF (*.QIF), selezionare i file da importare \
               tenendo premuto CTRL mentre si fa clic sui file dell'elenco, quindi scegliere Importa.";
    for (row, line) in
        wrap_lines_style(hdc, fonts, qif, room, 3, Style::Body).iter().enumerate()
    {
        text(
            hdc,
            fonts,
            ox + 28,
            oy + 73 + row as i32 * 12,
            line,
            Style::Body,
            INK,
        );
    }

    text(hdc, fonts, ox + 16, oy + 146, "Cerca in:", Style::Body, INK);
    let combo = Rect {
        left: ox + 63,
        top: oy + 143,
        right: ox + 274,
        bottom: oy + 164,
    };
    fill(hdc, combo, WHITE);
    hline(hdc, combo.left, combo.right, combo.top, BORDER_STRONG);
    hline(
        hdc,
        combo.left,
        combo.right,
        combo.bottom - 1,
        BORDER_STRONG,
    );
    vline(hdc, combo.left, combo.top, combo.bottom, BORDER_STRONG);
    vline(hdc, combo.right - 1, combo.top, combo.bottom, BORDER_STRONG);
    // Icona cartella gialla e nome della cartella corrente.
    fill(
        hdc,
        Rect {
            left: ox + 66,
            top: oy + 152,
            right: ox + 84,
            bottom: oy + 160,
        },
        0x0000_A0E0,
    );
    fill(
        hdc,
        Rect {
            left: ox + 68,
            top: oy + 150,
            right: ox + 79,
            bottom: oy + 153,
        },
        0x0000_C0F0,
    );
    let folder = dialog.value_by_id(1088);
    let folder = if folder.is_empty() {
        "money_p03".to_string()
    } else {
        folder
    };
    text(hdc, fonts, ox + 87, oy + 149, &folder, Style::Body, INK);
    // Frecce e icone della barra: freccia indietro, nuova cartella, elenco,
    // spunta. Sono glifi del controllo, non testo del dialogo.
    for (x, kind) in [(294, 0), (316, 1), (338, 2), (360, 3)] {
        let r = Rect {
            left: ox + x,
            top: oy + 145,
            right: ox + x + 16,
            bottom: oy + 161,
        };
        if kind == 0 {
            text(hdc, fonts, r.left + 2, r.top, "<", Style::Bold, MUTED);
        } else {
            fill(hdc, r, if kind == 1 { 0x0000_C0E8 } else { 0x00E8_E8E0 });
            hline(hdc, r.left, r.right, r.top, BORDER_STRONG);
            hline(hdc, r.left, r.right, r.bottom - 1, BORDER_STRONG);
            vline(hdc, r.left, r.top, r.bottom, BORDER_STRONG);
            vline(hdc, r.right - 1, r.top, r.bottom, BORDER_STRONG);
        }
    }
    // Elenco: le righe sono i file QIF letti dalla cartella corrente.
    if let Some(index) = dialog.control_index(1120) {
        if let Some(rows) = dialog.list_rows.get(index) {
            for (row, name) in rows.iter().enumerate() {
                text(
                    hdc,
                    fonts,
                    ox + 40,
                    oy + 177 + row as i32 * 16,
                    name,
                    Style::Body,
                    INK,
                );
                if row > 20 {
                    break;
                }
            }
        }
    }
    // Barra orizzontale: pista 240 a y=300..307, pollice di un pixel a 24..300.
    let track = Rect {
        left: ox + 6,
        top: oy + 291,
        right: ox + 437,
        bottom: oy + 308,
    };
    fill(hdc, track, SURFACE_MUTED);
    hline(hdc, track.left, track.right, track.top, WHITE);
    hline(hdc, ox + 24, ox + 300, oy + 299, BORDER_STRONG);
    hline(hdc, ox + 24, ox + 300, oy + 300, BORDER_STRONG);
    // Campo del nome: l'originale lo mostra spento, con il fondo della finestra
    // e il solo filetto bianco inferiore.
    let edit = Rect {
        left: ox + 74,
        top: oy + 317,
        right: ox + 363,
        bottom: oy + 337,
    };
    fill(hdc, edit, SURFACE_MUTED);
    hline(hdc, edit.left, edit.right, edit.top, BORDER_STRONG);
    hline(hdc, edit.left, edit.right, edit.bottom - 1, BORDER_STRONG);
    vline(hdc, edit.left, edit.top, edit.bottom, BORDER_STRONG);
    vline(hdc, edit.right - 1, edit.top, edit.bottom, BORDER_STRONG);
    for (top, label, default) in [(316, "Importa", true), (345, "Annulla", false)] {
        let r = Rect {
            left: ox + 369,
            top: oy + top,
            right: ox + 436,
            bottom: oy + top + 23,
        };
        let ink = dialog_button_face(hdc, r, default, true);
        let width = measure(hdc, fonts, Style::Body, label);
        text(
            hdc,
            fonts,
            r.left + (r.right - r.left - width) / 2,
            r.top + 5,
            label,
            Style::Body,
            ink,
        );
        hits.add(
            r.left,
            r.top,
            r.right,
            r.bottom,
            if label == "Importa" {
                Act::ImportQifChoose
            } else {
                Act::TemplateClose
            },
        );
    }
}

/// Impostazione della stampa (12233). Il template ha i controlli in DLU ma
/// l'originale mostra una composizione più compatta: gruppi crema, combo
/// selezionata in blu, radio a sinistra e "Alimentazione" spenta. Il disegno
/// esplicito evita che la scala DLU sposti radio e campi di 6-7 px.
fn paint_printer_setup(
    hdc: Hdc,
    origin: Rect,
    dialog: &TemplateDialog,
    hits: &mut Hits,
    fonts: Fonts,
) {
    let ox = origin.left;
    let oy = origin.top;
    dialog_frame(hdc, origin, origin.top);
    let title = "Impostazione:  stampa grafico/rendiconto";
    text(hdc, fonts, ox + 14, oy + 9, title, Style::Body, INK);

    let group = |rect: Rect, label: &str, label_y: i32| {
        fill(hdc, rect, SURFACE_MUTED);
        hline(hdc, rect.left, rect.right, rect.top, BORDER);
        hline(hdc, rect.left, rect.right, rect.bottom - 1, BORDER);
        vline(hdc, rect.left, rect.top, rect.bottom, BORDER);
        vline(hdc, rect.right - 1, rect.top, rect.bottom, BORDER);
        text(
            hdc,
            fonts,
            rect.left + 10,
            oy + label_y,
            label,
            Style::Body,
            ACCENT_DARK,
        );
    };
    group(
        Rect {
            left: ox + 7,
            top: oy + 28,
            right: ox + 398,
            bottom: oy + 87,
        },
        "Stampante",
        33,
    );
    group(
        Rect {
            left: ox + 7,
            top: oy + 94,
            right: ox + 155,
            bottom: oy + 169,
        },
        "Orientamento",
        98,
    );
    group(
        Rect {
            left: ox + 161,
            top: oy + 94,
            right: ox + 398,
            bottom: oy + 169,
        },
        "Foglio",
        98,
    );

    // Stampante scelta: campo bianco con la selezione blu del controllo.
    let printer = Rect {
        left: ox + 14,
        top: oy + 52,
        right: ox + 388,
        bottom: oy + 73,
    };
    fill(
        hdc,
        Rect {
            left: printer.left + 1,
            top: printer.top + 1,
            right: printer.right - 19,
            bottom: printer.bottom - 1,
        },
        WHITE,
    );
    fill(
        hdc,
        Rect {
            left: printer.right - 19,
            top: printer.top + 1,
            right: printer.right - 1,
            bottom: printer.bottom - 1,
        },
        SURFACE_MUTED,
    );
    hline(hdc, printer.left, printer.right, printer.top, BORDER_STRONG);
    hline(
        hdc,
        printer.left,
        printer.right,
        printer.bottom - 1,
        BORDER_STRONG,
    );
    vline(
        hdc,
        printer.left,
        printer.top,
        printer.bottom,
        BORDER_STRONG,
    );
    vline(
        hdc,
        printer.right - 1,
        printer.top,
        printer.bottom,
        BORDER_STRONG,
    );
    vline(
        hdc,
        printer.right - 19,
        printer.top,
        printer.bottom,
        BORDER_STRONG,
    );
    fill(
        hdc,
        Rect {
            left: ox + 17,
            top: oy + 55,
            right: ox + 368,
            bottom: oy + 70,
        },
        ACCENT_SOFT,
    );
    let printer_name = dialog.value_by_id(1136);
    let printer_name = if printer_name.is_empty() {
        "Microsoft Print to PDF"
    } else {
        printer_name.as_str()
    };
    text(
        hdc,
        fonts,
        ox + 17,
        oy + 56,
        printer_name,
        Style::Body,
        ACCENT_DARK,
    );
    for (dy, half) in [(0, 4), (1, 3), (2, 2), (3, 1)] {
        hline(
            hdc,
            printer.right - 14 - half,
            printer.right - 14 + half,
            oy + 59 + dy,
            ACCENT_DARK,
        );
    }
    if let Some(index) = dialog.control_index(1136) {
        hits.add(
            printer.left,
            printer.top,
            printer.right,
            printer.bottom,
            Act::TemplateControl(index),
        );
    }

    let mut button = |left: i32, top: i32, label: &str, default: bool, action: Option<Act>| {
        let rect = Rect {
            left: ox + left,
            top: oy + top,
            right: ox + left + 68,
            bottom: oy + top + 20,
        };
        let ink = dialog_button_face(hdc, rect, default, true);
        let width = measure(hdc, fonts, Style::Body, label);
        let tx = rect.left + (68 - width).max(2) / 2;
        text(hdc, fonts, tx, rect.top + 5, label, Style::Body, ink);
        if label.len() > 2 {
            let before = measure(
                hdc,
                fonts,
                Style::Body,
                &label.chars().next().unwrap().to_string(),
            );
            hline(hdc, tx, tx + before, rect.top + 13, ink);
        }
        if let Some(action) = action {
            hits.add_labeled(
                rect.left,
                rect.top,
                rect.right,
                rect.bottom,
                action,
                "Pulsante della stampa",
            );
        }
    };
    let ok = dialog.control_index(1).map(Act::TemplateButton);
    let cancel = dialog.control_index(2).map(|_| Act::TemplateClose);
    button(407, 11, "OK", true, ok);
    button(407, 39, "Annulla", false, cancel);
    button(407, 65, "Opzioni...", false, None);
    button(407, 93, "Rete...", false, None);

    // Icona della pagina con la «A».
    let page = Rect {
        left: ox + 24,
        top: oy + 118,
        right: ox + 48,
        bottom: oy + 151,
    };
    fill(hdc, page, WHITE);
    hline(hdc, page.left, page.right, page.top, BORDER_STRONG);
    hline(hdc, page.left, page.right, page.bottom - 1, BORDER_STRONG);
    vline(hdc, page.left, page.top, page.bottom, BORDER_STRONG);
    vline(hdc, page.right - 1, page.top, page.bottom, BORDER_STRONG);
    for i in 0..8 {
        hline(
            hdc,
            page.right - 9 + i,
            page.right - 1,
            page.top + i,
            BORDER_STRONG,
        );
    }
    text(
        hdc,
        fonts,
        page.left + 3,
        page.top + 12,
        "A",
        Style::DialogHeading,
        GRAY,
    );

    let selected_vertical = dialog.checked_by_id(1056);
    let selected_landscape = dialog.checked_by_id(1057);
    let mut radio = |cx: i32, cy: i32, label: &str, selected: bool, id: i64| {
        let canvas = Canvas::new(hdc, fonts);
        canvas.ellipse(
            Rect {
                left: ox + cx - 5,
                top: oy + cy - 5,
                right: ox + cx + 6,
                bottom: oy + cy + 6,
            },
            BORDER_STRONG,
        );
        canvas.ellipse(
            Rect {
                left: ox + cx - 4,
                top: oy + cy - 4,
                right: ox + cx + 5,
                bottom: oy + cy + 5,
            },
            WHITE,
        );
        if selected {
            canvas.ellipse(
                Rect {
                    left: ox + cx - 2,
                    top: oy + cy - 2,
                    right: ox + cx + 3,
                    bottom: oy + cy + 3,
                },
                ACCENT,
            );
        }
        text(
            hdc,
            fonts,
            ox + cx + 10,
            oy + cy - 5,
            label,
            Style::Body,
            INK,
        );
        if let Some(index) = dialog.control_index(id) {
            hits.add(
                ox + cx - 9,
                oy + cy - 8,
                ox + cx + 90,
                oy + cy + 9,
                Act::TemplateControl(index),
            );
        }
    };
    radio(73, 124, "Verticale", selected_vertical, 1056);
    radio(73, 150, "Orizzontale", selected_landscape, 1057);

    text(hdc, fonts, ox + 170, oy + 117, "Formato:", Style::Body, INK);
    let paper = Rect {
        left: ox + 245,
        top: oy + 114,
        right: ox + 392,
        bottom: oy + 135,
    };
    fill(
        hdc,
        Rect {
            left: paper.left + 1,
            top: paper.top + 1,
            right: paper.right - 19,
            bottom: paper.bottom - 1,
        },
        WHITE,
    );
    fill(
        hdc,
        Rect {
            left: paper.right - 19,
            top: paper.top + 1,
            right: paper.right - 1,
            bottom: paper.bottom - 1,
        },
        SURFACE_MUTED,
    );
    hline(hdc, paper.left, paper.right, paper.top, BORDER_STRONG);
    hline(
        hdc,
        paper.left,
        paper.right,
        paper.bottom - 1,
        BORDER_STRONG,
    );
    vline(hdc, paper.left, paper.top, paper.bottom, BORDER_STRONG);
    vline(hdc, paper.right - 1, paper.top, paper.bottom, BORDER_STRONG);
    vline(
        hdc,
        paper.right - 19,
        paper.top,
        paper.bottom,
        BORDER_STRONG,
    );
    let paper_name = dialog.value_by_id(1137);
    text(
        hdc,
        fonts,
        ox + 249,
        oy + 117,
        if paper_name.is_empty() {
            "A4"
        } else {
            paper_name.as_str()
        },
        Style::Body,
        INK,
    );
    for (dy, half) in [(0, 4), (1, 3), (2, 2), (3, 1)] {
        hline(
            hdc,
            paper.right - 14 - half,
            paper.right - 14 + half,
            oy + 121 + dy,
            ACCENT_DARK,
        );
    }
    if let Some(index) = dialog.control_index(1137) {
        hits.add(
            paper.left,
            paper.top,
            paper.right,
            paper.bottom,
            Act::TemplateControl(index),
        );
    }

    text(
        hdc,
        fonts,
        ox + 170,
        oy + 144,
        "Alimentazione:",
        Style::Body,
        MUTED,
    );
    let tray = Rect {
        left: ox + 245,
        top: oy + 140,
        right: ox + 392,
        bottom: oy + 161,
    };
    fill(
        hdc,
        Rect {
            left: tray.left + 1,
            top: tray.top + 1,
            right: tray.right - 19,
            bottom: tray.bottom - 1,
        },
        SURFACE_MUTED,
    );
    fill(
        hdc,
        Rect {
            left: tray.right - 19,
            top: tray.top + 1,
            right: tray.right - 1,
            bottom: tray.bottom - 1,
        },
        SURFACE_MUTED,
    );
    hline(hdc, tray.left, tray.right, tray.top, BORDER);
    hline(hdc, tray.left, tray.right, tray.bottom - 1, BORDER);
    vline(hdc, tray.left, tray.top, tray.bottom, BORDER);
    vline(hdc, tray.right - 1, tray.top, tray.bottom, BORDER);
    vline(hdc, tray.right - 19, tray.top, tray.bottom, BORDER);
}

/// Consigli di Money: il RT_DIALOG porta solo il testo e il rettangolo della
/// lista, mentre schede, voci e colonne sono creati dal runtime originale.
/// Qui il runtime le costruisce davvero: le schede sono aree cliccabili, la
/// lista ha le nove voci certificate e il testo laterale segue la selezione.
fn paint_money_advice(
    hdc: Hdc,
    origin: Rect,
    dialog: &TemplateDialog,
    hits: &mut Hits,
    fonts: Fonts,
) {
    const TABS: [&str; 5] = [
        "Scegli i suggerimenti",
        "Saldo conti",
        "Spese mensili",
        "Date principali",
        "Prezzi degli investimenti",
    ];
    const ITEMS: [(&str, bool); 9] = [
        ("Limiti di saldo del conto", false),
        ("Spese mensili per categoria", false),
        ("Date principali", true),
        ("Prezzi degli investimenti", true),
        ("Riduzione del debito", true),
        ("Investimenti", true),
        ("Abitazione e mutuo ipotecario", true),
        ("Bilancio", true),
        ("Imposte", true),
    ];
    let ox = origin.left;
    let oy = origin.top;
    dialog_frame(hdc, origin, origin.top);

    // Schede: la prima è quella scelta e il suo fondo bianco continua nel
    // corpo; le altre restano sul grigio della finestra.
    let tab_geometry = [(8, 125), (136, 60), (201, 71), (277, 74), (356, 118)];
    let mut tab_rects = Vec::new();
    for (index, label) in TABS.iter().enumerate() {
        let (left, width) = tab_geometry[index];
        let rect = Rect {
            left: ox + left,
            top: oy + 4,
            right: ox + left + width,
            bottom: oy + 29,
        };
        fill(
            hdc,
            rect,
            if index == 0 {
                ACCENT_SOFT
            } else {
                SURFACE_MUTED
            },
        );
        hline(hdc, rect.left, rect.right, rect.top, BORDER);
        vline(hdc, rect.left, rect.top, rect.bottom, BORDER);
        if index > 0 {
            vline(hdc, rect.right - 1, rect.top, rect.bottom, BORDER);
        }
        if index == 0 {
            fill(
                hdc,
                Rect {
                    left: rect.left,
                    top: rect.bottom - 2,
                    right: rect.right,
                    bottom: rect.bottom,
                },
                ACCENT,
            );
        }
        // Le schede sono più strette del nome (la finestra originale era più
        // larga): si prova il corpo ridotto e, se serve, si accorcia con il
        // testo completo nel tooltip.
        let room = (width - 8).max(20);
        // Prima si cerca il corpo che entra per intero: l'accorciamento (con
        // il suo tooltip) scatta solo se nessuno dei tre corpi basta. Misurare
        // l'ellissi «per prova» registrava un accorciamento che poi il corpo
        // ridotto evitava, e il test del puntatore lo vedeva come un tooltip
        // promesso e mai mostrato.
        let mut chosen = None;
        for style in [Style::Body, Style::DialogSmall, Style::DialogTiny] {
            if measure(hdc, fonts, style, label) <= room {
                chosen = Some((style, label.to_string()));
                break;
            }
        }
        let chosen = chosen.unwrap_or_else(|| {
            (
                Style::DialogTiny,
                ellipsis_tipped(label, hdc, fonts, Style::DialogTiny, room),
            )
        });
        if chosen.1 != *label {
            hits.add_tip(rect, label);
        }
        text(
            hdc,
            fonts,
            rect.left + 7,
            rect.top + 9,
            &chosen.1,
            chosen.0,
            if index == 0 { ACCENT_DARK } else { INK },
        );
        tab_rects.push((rect, index));
    }
    // Bordo del corpo: la linea superiore passa sotto le schede non scelte.
    let right_edge = origin.right - 9;
    hline(hdc, ox + 8, right_edge, oy + 29, BORDER);
    vline(hdc, ox + 8, oy + 29, oy + 260, BORDER);
    vline(hdc, right_edge, oy + 29, oy + 260, BORDER);
    hline(hdc, ox + 8, right_edge, oy + 260, BORDER);

    let intro = "Per visualizzare i suggerimenti relativi a un argomento, selezionare la casella corrispondente.";
    for (row, line) in wrap_lines_style(
        hdc,
        fonts,
        intro,
        (right_edge - (ox + 22)).max(80),
        2,
        Style::Body,
    )
    .iter()
    .enumerate()
    {
        text(
            hdc,
            fonts,
            ox + 22,
            oy + 44 + row as i32 * 13,
            line,
            Style::Body,
            INK,
        );
    }

    let list = Rect {
        left: ox + 22,
        top: oy + 66,
        right: ox + 230,
        bottom: oy + 212,
    };
    fill(hdc, list, WHITE);
    hline(hdc, list.left, list.right, list.top, BORDER_STRONG);
    hline(hdc, list.left, list.right, list.bottom - 1, BORDER_STRONG);
    vline(hdc, list.left, list.top, list.bottom, BORDER_STRONG);
    vline(hdc, list.right - 1, list.top, list.bottom, BORDER_STRONG);
    for (row, (label, checked)) in ITEMS.iter().enumerate() {
        let top = list.top + 1 + row as i32 * 16;
        if row == 0 {
            // Riga scelta: fondo accento tenue, coerente con le tabelle.
            let selected = Rect {
                left: list.left + 1,
                top,
                right: list.right - 1,
                bottom: top + 16,
            };
            fill(hdc, selected, ACCENT_SOFT);
            hline(
                hdc,
                selected.left,
                selected.right,
                selected.top,
                BORDER_STRONG,
            );
            hline(
                hdc,
                selected.left,
                selected.right,
                selected.bottom - 1,
                BORDER_STRONG,
            );
            vline(
                hdc,
                selected.left,
                selected.top,
                selected.bottom,
                BORDER_STRONG,
            );
            vline(
                hdc,
                selected.right - 1,
                selected.top,
                selected.bottom,
                BORDER_STRONG,
            );
        }
        let box_rect = Rect {
            left: list.left + 6,
            top: top + 4,
            right: list.left + 15,
            bottom: top + 13,
        };
        fill(hdc, box_rect, WHITE);
        hline(
            hdc,
            box_rect.left,
            box_rect.right,
            box_rect.top,
            BORDER_STRONG,
        );
        hline(
            hdc,
            box_rect.left,
            box_rect.right,
            box_rect.bottom - 1,
            BORDER_STRONG,
        );
        vline(
            hdc,
            box_rect.left,
            box_rect.top,
            box_rect.bottom,
            BORDER_STRONG,
        );
        vline(
            hdc,
            box_rect.right - 1,
            box_rect.top,
            box_rect.bottom,
            BORDER_STRONG,
        );
        if *checked {
            // Spunta a due tratti, non un quadrato pieno.
            for i in 0..3 {
                fill(
                    hdc,
                    Rect {
                        left: box_rect.left + 2 + i,
                        top: box_rect.top + 4 + i,
                        right: box_rect.left + 3 + i,
                        bottom: box_rect.top + 5 + i,
                    },
                    ACCENT,
                );
            }
            for i in 0..4 {
                fill(
                    hdc,
                    Rect {
                        left: box_rect.left + 4 + i,
                        top: box_rect.top + 6 - i,
                        right: box_rect.left + 5 + i,
                        bottom: box_rect.top + 7 - i,
                    },
                    ACCENT,
                );
            }
        }
        text(hdc, fonts, list.left + 20, top + 2, label, Style::Body, INK);
    }

    // La colonna di destra stava 2 px oltre il bordo del foglio: si sposta
    // di quattro pixel a sinistra, dentro la cornice.
    text(
        hdc,
        fonts,
        ox + 262,
        oy + 68,
        "Limiti di saldo del conto",
        Style::Bold,
        ACCENT_DARK,
    );
    for (line, y) in [
        ("Permette di sapere se i saldi dei conti sono", 96),
        ("troppo bassi o troppo alti. Per impostare i", 109),
        ("limiti di saldo del conto, fare clic sulla", 122),
        ("scheda Saldo conti.", 135),
        ("Gli avvisi di Cifra forniscono", 161),
        ("tempestivi promemoria relativi a importanti", 174),
        ("eventi e a modifiche del conto.", 187),
    ] {
        text(hdc, fonts, ox + 262, oy + y, line, Style::Body, INK_SOFT);
    }

    let bottom = Rect {
        left: ox + 20,
        top: oy + 240,
        right: ox + 29,
        bottom: oy + 249,
    };
    fill(hdc, bottom, WHITE);
    hline(hdc, bottom.left, bottom.right, bottom.top, BORDER_STRONG);
    hline(
        hdc,
        bottom.left,
        bottom.right,
        bottom.bottom - 1,
        BORDER_STRONG,
    );
    vline(hdc, bottom.left, bottom.top, bottom.bottom, BORDER_STRONG);
    vline(
        hdc,
        bottom.right - 1,
        bottom.top,
        bottom.bottom,
        BORDER_STRONG,
    );
    text(
        hdc,
        fonts,
        ox + 35,
        oy + 238,
        "Visualizza i suggerimenti nella Panoramica",
        Style::Body,
        INK,
    );

    hline(hdc, ox + 8, ox + 509, oy + 259, BORDER);
    for (left, width, label, default) in [(357, 71, "OK", true), (437, 73, "Annulla", false)] {
        let rect = Rect {
            left: ox + left,
            top: oy + 268,
            right: ox + left + width,
            bottom: oy + 290,
        };
        let ink = dialog_button_face(hdc, rect, default, true);
        let width = measure(hdc, fonts, Style::Body, label);
        text(
            hdc,
            fonts,
            rect.left + (rect.right - rect.left - width) / 2,
            rect.top + 5,
            label,
            Style::Body,
            ink,
        );
        hits.add(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            Act::TemplateClose,
        );
    }
    for (rect, index) in tab_rects {
        hits.add(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            Act::TemplateControl(index.min(4)),
        );
    }
}

fn paint_money_express(
    hdc: Hdc,
    origin: Rect,
    dialog: &TemplateDialog,
    hits: &mut Hits,
    fonts: Fonts,
) {
    let ox = origin.left;
    let oy = origin.top;

    fill(hdc, origin, AGENT_HEADER);
    fill(
        hdc,
        Rect {
            left: ox,
            top: oy + 42,
            right: ox + 495,
            bottom: oy + 276,
        },
        CREAM,
    );
    fill(
        hdc,
        Rect {
            left: ox,
            top: oy + 276,
            right: ox + 512,
            bottom: oy + 312,
        },
        AGENT_FOOTER,
    );

    fill(
        hdc,
        Rect {
            left: ox + 8,
            top: oy + 9,
            right: ox + 46,
            bottom: oy + 33,
        },
        ACCENT,
    );
    text(hdc, fonts, ox + 16, oy + 14, "C", Style::AgentBold, WHITE);
    fill(
        hdc,
        Rect {
            left: ox + 63,
            top: oy + 5,
            right: ox + 65,
            bottom: oy + 38,
        },
        0x0070_7070,
    );
    text(
        hdc,
        fonts,
        ox + 56,
        oy + 22,
        "Cifra Express",
        Style::AgentBold,
        WHITE,
    );
    text_clipped(
        hdc,
        fonts,
        ox + 236,
        oy + 10,
        "Per immettere un'operazione",
        Style::Agent,
        WHITE,
    );
    text_clipped(
        hdc,
        fonts,
        ox + 236,
        oy + 23,
        "direttamente in Cifra:",
        Style::Agent,
        WHITE,
    );

    agent_button(
        hdc,
        fonts,
        hits,
        Rect {
            left: ox + 386,
            top: oy + 11,
            right: ox + 508,
            bottom: oy + 31,
        },
        "Nuova operazione",
        dialog.control_index(1009),
        false,
        true,
    );

    // Barra di scorrimento: l'originale disegna una pista da 16 px, una riga
    // bianca a sinistra e un pollice di 2 px, senza frecce visibili.
    fill(
        hdc,
        Rect {
            left: ox + 495,
            top: oy + 42,
            right: ox + 496,
            bottom: oy + 276,
        },
        WHITE,
    );
    fill(
        hdc,
        Rect {
            left: ox + 496,
            top: oy + 42,
            right: ox + 512,
            bottom: oy + 276,
        },
        AGENT_SCROLL,
    );
    fill(
        hdc,
        Rect {
            left: ox + 503,
            top: oy + 60,
            right: ox + 505,
            bottom: oy + 222,
        },
        AGENT_THUMB,
    );
    fill(
        hdc,
        Rect {
            left: ox + 503,
            top: oy + 59,
            right: ox + 505,
            bottom: oy + 60,
        },
        BORDER_STRONG,
    );
    fill(
        hdc,
        Rect {
            left: ox + 503,
            top: oy + 222,
            right: ox + 505,
            bottom: oy + 223,
        },
        BORDER_STRONG,
    );
    fill(
        hdc,
        Rect {
            left: ox + 504,
            top: oy + 59,
            right: ox + 505,
            bottom: oy + 60,
        },
        BORDER,
    );
    fill(
        hdc,
        Rect {
            left: ox + 504,
            top: oy + 222,
            right: ox + 505,
            bottom: oy + 223,
        },
        BORDER,
    );

    text(
        hdc,
        fonts,
        ox + 70,
        oy + 62,
        "Suggerimenti",
        Style::AgentBold,
        AGENT_PURPLE,
    );
    text(
        hdc,
        fonts,
        ox + 154,
        oy + 59,
        "Suggerimenti",
        Style::AgentBold,
        AGENT_PURPLE,
    );
    hline(hdc, ox + 70, ox + 479, oy + 76, AGENT_PURPLE);

    let clip = unsafe { SaveDC(hdc) };
    unsafe {
        IntersectClipRect(hdc, ox + 70, oy + 42, ox + 479, oy + 276);
    }
    let x = agent_runs(
        hdc,
        fonts,
        ox + 70,
        oy + 90,
        &[("Versamenti personali ", Style::AgentBold, INK)],
    );
    text(hdc, fonts, x, oy + 89, "21/10/2026", Style::Agent, INK);
    for (y, line) in [
        (
            102,
            "Impossibile trovare trasferimenti programmati dal conto corrente al conto",
        ),
        (
            115,
            "risparmio. Un sistema semplice per risparmiare è quello di versare come prima cosa",
        ),
        (
            128,
            "denaro sul conto di risparmio. In questo modo è possibile spendere denaro",
        ),
        (
            141,
            "utilizzando il conto corrente senza preoccuparsi di dover risparmiare. Per ulteriori",
        ),
        (
            154,
            "informazioni, consultare gli articoli della sezione Pianificazione portafoglio in",
        ),
    ] {
        text(hdc, fonts, ox + 70, oy + y, line, Style::Agent, INK);
    }
    text(
        hdc,
        fonts,
        ox + 70,
        oy + 167,
        "Archivio locale.",
        Style::Agent,
        INK,
    );
    hline(
        hdc,
        ox + 70,
        ox + 70 + measure(hdc, fonts, Style::Agent, "Archivio locale."),
        oy + 177,
        INK,
    );

    let x = agent_runs(
        hdc,
        fonts,
        ox + 70,
        oy + 194,
        &[("Acquisto di un'abitazione. ", Style::AgentBold, INK)],
    );
    text(hdc, fonts, x, oy + 193, "21/10/2026", Style::Agent, INK);
    for (y, line) in [
        (206, "Uno degli investimenti più importanti è quello relativo all'acquisto di un'abitazione."),
        (219, "Sono disponibili diverse caratteristiche nel programma, ideate per fornire un aiuto"),
        (232, "nell'acquisto, nella stima o nella vendita di un'abitazione. Per ulteriori informazioni,"),
    ] {
        text(hdc, fonts, ox + 70, oy + y, line, Style::Agent, INK);
    }
    let prefix = "consultare gli articoli della sezione Casa e mutuo in ";
    let x = agent_runs(
        hdc,
        fonts,
        ox + 70,
        oy + 245,
        &[(prefix, Style::Agent, INK)],
    );
    text(
        hdc,
        fonts,
        x,
        oy + 245,
        "Archivio locale.",
        Style::Agent,
        INK,
    );
    hline(
        hdc,
        x,
        x + measure(hdc, fonts, Style::Agent, "Archivio locale.") - 4,
        oy + 255,
        INK,
    );
    unsafe {
        RestoreDC(hdc, clip);
    }

    agent_button(
        hdc,
        fonts,
        hits,
        Rect {
            left: ox + 71,
            top: oy + 284,
            right: ox + 140,
            bottom: oy + 304,
        },
        "Chiudi",
        dialog.control_index(1),
        true,
        false,
    );
    agent_button(
        hdc,
        fonts,
        hits,
        Rect {
            left: ox + 146,
            top: oy + 284,
            right: ox + 215,
            bottom: oy + 304,
        },
        "Opzioni",
        dialog.control_index(1008),
        false,
        true,
    );

    if let Some(index) = dialog.control_index(1010) {
        hits.add_labeled(
            ox + 70,
            oy + 42,
            ox + 479,
            oy + 276,
            Act::TemplateControl(index),
            "Contenuto Cifra Express",
        );
    }
}

fn agent_runs(hdc: Hdc, fonts: Fonts, x: i32, y: i32, runs: &[(&str, Style, u32)]) -> i32 {
    let mut cx = x;
    for (label, style, color) in runs {
        text(hdc, fonts, cx, y, label, *style, *color);
        cx += measure(hdc, fonts, *style, label);
    }
    cx
}

/// Finestra «Informazioni su Microsoft Money»: il template 12000 ha molti
/// STATIC variante del dump, ma il prodotto mostra una sola composizione
/// (titolo, numero di serie, tre pulsanti informativi e il disclaimer). Il
/// disegno esplicito evita che i segnaposto di debug finiscano a video.
fn paint_about(hdc: Hdc, origin: Rect, hits: &mut Hits, fonts: Fonts) {
    let ox = origin.left;
    let oy = origin.top;
    dialog_frame(hdc, origin, origin.top);
    fill(
        hdc,
        Rect {
            left: ox,
            top: oy,
            right: origin.right,
            bottom: oy + 4,
        },
        ACCENT,
    );
    hline(hdc, origin.left, origin.right, origin.top, BORDER_STRONG);
    hline(
        hdc,
        origin.left,
        origin.right,
        origin.bottom - 1,
        BORDER_STRONG,
    );
    vline(hdc, origin.left, origin.top, origin.bottom, BORDER_STRONG);
    vline(
        hdc,
        origin.right - 1,
        origin.top,
        origin.bottom,
        BORDER_STRONG,
    );
    text(
        hdc,
        fonts,
        ox + 18,
        oy + 18,
        "Cifra",
        Style::DialogHeading,
        INK,
    );
    text(
        hdc,
        fonts,
        ox + 18,
        oy + 42,
        concat!("Archivio personale · versione ", env!("CARGO_PKG_VERSION")),
        Style::Dialog,
        MUTED,
    );
    text(
        hdc,
        fonts,
        ox + 18,
        oy + 68,
        "Prodotto indipendente, ispirato ai classici gestionali finanziari desktop.",
        Style::Dialog,
        INK,
    );
    text(
        hdc,
        fonts,
        ox + 18,
        oy + 84,
        "Nessuna affiliazione, approvazione o sponsorizzazione da parte di terzi.",
        Style::Dialog,
        INK,
    );

    let group = Rect {
        left: ox + 18,
        top: oy + 108,
        right: origin.right - 18,
        bottom: oy + 170,
    };
    fill(hdc, group, SURFACE_MUTED);
    hline(hdc, group.left, group.right, group.top, BORDER);
    hline(hdc, group.left, group.right, group.bottom - 1, BORDER);
    vline(hdc, group.left, group.top, group.bottom, BORDER);
    vline(hdc, group.right - 1, group.top, group.bottom, BORDER);
    text(
        hdc,
        fonts,
        group.left + 12,
        group.top + 12,
        "Licenza d'uso",
        Style::DialogBold,
        ACCENT_DARK,
    );
    text(
        hdc,
        fonts,
        group.left + 12,
        group.top + 32,
        "Uso personale. I dati restano sul computer dell'utente.",
        Style::Dialog,
        INK,
    );
    text(
        hdc,
        fonts,
        group.left + 12,
        group.top + 48,
        "Il formato .mny è supportato solo per importare archivi esistenti.",
        Style::Dialog,
        INK,
    );

    let mut button =
        |left: i32, top: i32, width: i32, label: &str, default: bool, action: Option<Act>| {
            let rect = Rect {
                left,
                top,
                right: left + width,
                bottom: top + 22,
            };
            fill(hdc, rect, if default { ACCENT } else { SURFACE_MUTED });
            hline(
                hdc,
                rect.left,
                rect.right,
                rect.top,
                if default { ACCENT } else { BORDER_STRONG },
            );
            hline(
                hdc,
                rect.left,
                rect.right,
                rect.bottom - 1,
                if default { ACCENT } else { BORDER_STRONG },
            );
            vline(
                hdc,
                rect.left,
                rect.top,
                rect.bottom,
                if default { ACCENT } else { BORDER_STRONG },
            );
            vline(
                hdc,
                rect.right - 1,
                rect.top,
                rect.bottom,
                if default { ACCENT } else { BORDER_STRONG },
            );
            let width_text = measure(hdc, fonts, Style::Dialog, label);
            let text_x = left + (width - width_text).max(2) / 2;
            text(
                hdc,
                fonts,
                text_x,
                top + 5,
                label,
                Style::Dialog,
                if default { WHITE } else { INK },
            );
            if let Some(action) = action {
                hits.add_labeled(
                    left,
                    top,
                    left + width,
                    top + 22,
                    action,
                    "Pulsante delle informazioni",
                );
            }
        };
    let right = origin.right - 18;
    button(
        right - 96,
        oy + 194,
        96,
        "OK",
        true,
        Some(Act::TemplateClose),
    );
    text(
        hdc,
        fonts,
        ox + 18,
        oy + 202,
        "Cifra non è affiliata a Microsoft.",
        Style::Dialog,
        MUTED,
    );
    text(
        hdc,
        fonts,
        ox + 18,
        oy + 218,
        "I marchi citati appartengono ai rispettivi titolari.",
        Style::Dialog,
        MUTED,
    );

    // Il cliente della finestra è più alto del testo: il riquadro inferiore
    // usa quello spazio per dire cosa fa questa copia, senza inventare dati.
    let details = Rect {
        left: ox + 18,
        top: oy + 238,
        right: origin.right - 18,
        bottom: origin.bottom - 38,
    };
    fill(hdc, details, ACCENT_SOFT);
    hline(hdc, details.left, details.right, details.top, BORDER);
    hline(hdc, details.left, details.right, details.bottom - 1, BORDER);
    vline(hdc, details.left, details.top, details.bottom, BORDER);
    vline(hdc, details.right - 1, details.top, details.bottom, BORDER);
    text(
        hdc,
        fonts,
        details.left + 12,
        details.top + 10,
        "Questa copia",
        Style::DialogBold,
        ACCENT_DARK,
    );
    hline(
        hdc,
        details.left + 12,
        details.right - 12,
        details.top + 27,
        BORDER,
    );
    for (row, (label, value)) in [
        ("Archivio", "Locale, sul computer"),
        ("Servizi in linea", "Nessun account richiesto"),
        ("Dati condivisi", "Nessuno"),
        ("Formato .mny", "Solo importazione"),
    ]
    .iter()
    .enumerate()
    {
        let y = details.top + 40 + row as i32 * 19;
        text(
            hdc,
            fonts,
            details.left + 12,
            y,
            label,
            Style::Dialog,
            MUTED,
        );
        text(
            hdc,
            fonts,
            details.right - 12 - measure(hdc, fonts, Style::Dialog, value),
            y,
            value,
            Style::Dialog,
            INK,
        );
    }
}

/// Riepilogo risultati della modifica prestito (12346). Il template ha due
/// colonne alternative e i valori nei STATIC: l'originale mostra una sola
/// colonna, con il riquadro bianco e i valori allineati a destra. Il disegno
/// esplicito usa i valori calcolati dal motore, non i segnaposto `{{fnts=2}}`.
fn paint_loan_summary(
    hdc: Hdc,
    origin: Rect,
    dialog: &TemplateDialog,
    hits: &mut Hits,
    fonts: Fonts,
) {
    dialog_frame(hdc, origin, origin.top);
    let ox = origin.left;
    let oy = origin.top;
    paint_side_art(
        hdc,
        fonts,
        Rect {
            left: ox + 13,
            top: oy + 13,
            right: ox + 129,
            bottom: oy + 288,
        },
        "Prestito",
        "Riepilogo risultati",
    );
    text(
        hdc,
        fonts,
        ox + 152,
        oy + 13,
        "Riepilogo risultati",
        Style::DialogHeading,
        ACCENT_DARK,
    );
    for (row, line) in [
        "Il prestito è stato calcolato come visualizzato nel riepilogo",
        "sottostante. Per accettare i valori scegliere Fine.",
    ]
    .iter()
    .enumerate()
    {
        text(
            hdc,
            fonts,
            ox + 150,
            oy + 55 + row as i32 * 13,
            line,
            Style::Dialog,
            INK,
        );
    }
    for (row, line) in [
        "Per modificare le informazioni immesse, scegliere",
        "Indietro.",
    ]
    .iter()
    .enumerate()
    {
        text(
            hdc,
            fonts,
            ox + 150,
            oy + 120 + row as i32 * 13,
            line,
            Style::Dialog,
            INK,
        );
    }

    let panel = Rect {
        left: ox + 133,
        top: oy + 157,
        right: ox + 417,
        bottom: oy + 287,
    };
    fill(hdc, panel, SURFACE_MUTED);
    hline(hdc, panel.left, panel.right, panel.top, BORDER);
    hline(hdc, panel.left, panel.right, panel.bottom - 1, BORDER);
    vline(hdc, panel.left, panel.top, panel.bottom, BORDER);
    vline(hdc, panel.right - 1, panel.top, panel.bottom, BORDER);
    let rows = [
        ("Capitale più interessi:", dialog.value_by_id(13141)),
        ("Altre spese:", dialog.value_by_id(1066)),
        ("Totale rata:", dialog.value_by_id(1067)),
        ("Tasso di interesse:", dialog.value_by_id(13139)),
        ("Data efficacia modifiche:", dialog.value_by_id(1068)),
        ("Pagamenti da aggiornare:", dialog.value_by_id(13143)),
    ];
    let row_y = [176, 193, 211, 229, 247, 265];
    for (row, (label, value)) in rows.iter().enumerate() {
        let y = oy + row_y[row];
        // Le due colonne del riquadro: etichette allineate a destra a 272,
        // valori a sinistra a 294, come nel riepilogo originale.
        let label_width = measure(hdc, fonts, Style::Dialog, label);
        text(
            hdc,
            fonts,
            ox + 275 - label_width,
            y,
            label,
            Style::Dialog,
            INK,
        );
        text(hdc, fonts, ox + 293, y, value, Style::DialogBold, INK);
    }

    hline(hdc, ox + 11, origin.right - 10, oy + 299, BORDER);
    let by = oy + 313;
    let cancel_left = origin.right - 85;
    let next_left = cancel_left - 85;
    let back_left = next_left - 75;
    let mut button =
        |left: i32, width: i32, label: &str, enabled: bool, default: bool, action: Option<Act>| {
            let rect = Rect {
                left,
                top: by,
                right: left + width,
                bottom: by + 23,
            };
            let ink = dialog_button_face(hdc, rect, default, enabled);
            let text_width = measure(hdc, fonts, Style::Dialog, label);
            text(
                hdc,
                fonts,
                left + (width - text_width).max(2) / 2,
                by + 7,
                label,
                Style::Dialog,
                ink,
            );
            if let Some(action) = action {
                hits.add_labeled(
                    left,
                    by,
                    left + width,
                    by + 23,
                    action,
                    "Pulsante della procedura",
                );
            }
        };
    button(
        back_left,
        75,
        "< Indietro",
        true,
        false,
        Some(Act::LoanModify),
    );
    button(
        next_left,
        75,
        "Fine",
        true,
        true,
        Some(Act::TemplateButton(1)),
    );
    button(
        cancel_left,
        75,
        "Annulla",
        true,
        false,
        Some(Act::TemplateClose),
    );
}

fn agent_button(
    hdc: Hdc,
    fonts: Fonts,
    hits: &mut Hits,
    rect: Rect,
    label: &str,
    index: Option<usize>,
    default: bool,
    arrow: bool,
) {
    let ink = dialog_button_face(hdc, rect, default, true);
    let room = (rect.right - rect.left - 4).max(10);
    // Il pulsante d'azione del diario usa il carattere del diario; se il verbo
    // non ci sta scende al corpo del dialogo e poi al ridotto, senza puntini.
    let mut style = Style::Agent;
    for candidate in [
        Style::Agent,
        Style::Small,
        Style::DialogSmall,
        Style::DialogTiny,
    ] {
        style = candidate;
        if measure(hdc, fonts, style, label) <= room - 2 {
            break;
        }
    }
    let shown = ellipsis(label, hdc, fonts, style, room);
    let width = measure(hdc, fonts, style, &shown);
    let left = rect.left + (rect.right - rect.left - width).max(2) / 2;
    text(hdc, fonts, left, rect.top + 5, &shown, style, ink);
    // L'acceleratore dell'originale e' sottolineato solo sulla prima lettera.
    let first = shown
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default();
    let underline = measure(hdc, fonts, style, &first);
    hline(hdc, left, left + underline, rect.top + 15, ink);
    if arrow {
        let x = rect.right - 12;
        let y = rect.top + 8;
        hline(hdc, x, x + 7, y, ink);
        hline(hdc, x + 1, x + 6, y + 1, ink);
        hline(hdc, x + 2, x + 5, y + 2, ink);
        hline(hdc, x + 3, x + 4, y + 3, ink);
    }
    if let Some(index) = index {
        hits.add_labeled(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            Act::TemplateButton(index),
            "Pulsante della finestra",
        );
    }
}

fn template_layout(template: &DialogTemplate, client: Rect) -> TemplateLayout {
    // Striscia del nome della finestra. Esiste per tutte le finestre del
    // catalogo: prima i dialoghi con cliente certificato la saltavano e il
    // nome finiva nel corpo, lasciando in alto una fascia vuota.
    const HEADER_H: i32 = 30;
    if template.module == "mnyagent" && template.id == 130 {
        // Money Express è un cliente 512×312: 341 DLU orizzontali a 1,5 px
        // e 192 verticali a 1,625 px. La scala verticale diversa è la
        // conversione DLU reale della finestra mnyagent, non un ritocco.
        let width = 512;
        let height = 312;
        let left = (client.right - width) / 2;
        let top = (client.bottom - height) / 2;
        return TemplateLayout {
            scale: 1.5,
            scale_y: 1.625,
            origin: Rect {
                left,
                top,
                right: left + width,
                bottom: top + height,
            },
            body_top: top,
            footer_y: top + height - 20,
            frame_top: top - HEADER_H,
        };
    }
    // Se una cattura certificata ha misurato il cliente della finestra
    // originale, il dialogo usa esattamente quell'ingombro: i DLU del
    // template non lo ricostruiscono (la finestra reale può avere più margine
    // a destra e in basso) e il ritaglio di parità deve partire dallo stesso
    // rettangolo della cattura.
    if let Some([width, height]) = dialogs_data::dialog_client(&template.module, template.id) {
        let left = (client.right - width) / 2;
        let top = (client.bottom - height) / 2;
        return TemplateLayout {
            scale: 1.5,
            scale_y: template_scale_y(template),
            origin: Rect {
                left,
                top,
                right: left + width,
                bottom: top + height,
            },
            body_top: top,
            footer_y: top + height - 20,
            frame_top: top - HEADER_H,
        };
    }
    // I dialoghi originali a 96 DPI usano 1,5 px per DLU (Tahoma 8).
    // La barra del titolo non fa parte del cliente catturato; il footer
    // originale è di 27 px e contiene i pulsanti del template.
    const FOOTER_H: i32 = 27;
    let max_w = (client.right - 80).max(200) as f32;
    let max_h = (client.bottom - 100 - HEADER_H).max(160) as f32;
    let by_w = max_w / template.w.max(1) as f32;
    let by_h = max_h / template.h.max(1) as f32;
    let scale = 1.5_f32.min(by_w).min(by_h).max(0.7);
    let scale_y = template_scale_y(template);
    let content_height = (template.h as f32 * scale_y) as i32;
    let width = (template.w as f32 * scale) as i32;
    let height = content_height + FOOTER_H;
    let left = (client.right - width) / 2;
    // Il foglio intero (intestazione compresa) resta centrato: il titolo si
    // guadagna la sua striscia sopra il cliente originale, senza spostare i
    // controlli rispetto al template.
    let top = ((client.bottom - height - HEADER_H) / 2 + HEADER_H).max(HEADER_H + 6);
    // I passi della creazione sono clienti interni senza il footer del
    // contenitore: lo spazio aggiunto non sposta il cliente né i controlli.
    let wizard_footer = if matches!(template.id, 12325 | 12326 | 12352 | 12354 | 12355 | 12356 | 12332 | 12333 | 12334 | 12340 | 12341 | 12342 | 12343) { 35 } else { 0 };
    TemplateLayout {
        scale,
        scale_y,
        origin: Rect {
            left,
            top,
            right: left + width,
            bottom: top + height + wizard_footer,
        },
        body_top: top,
        footer_y: top + height - 20,
        frame_top: top - HEADER_H,
    }
}

#[cfg(test)]
mod tests {
    use super::pages::{paint_tooltip_box, tooltip_layout};
    use super::*;

    /// I pulsanti in fondo alla finestra (Avanti, OK, Annulla) devono stare
    /// sopra il footer: se la barra del titolo o il footer rubano spazio al
    /// cliente originale, spariscono e la conferma non è più raggiungibile.
    #[test]
    fn i_pulsanti_in_fondo_restano_sopra_il_footer() {
        let template = dialogs_data::template(130).expect("template 130");
        let layout = template_layout(
            template,
            Rect {
                left: 0,
                top: 0,
                right: 1360,
                bottom: 725,
            },
        );
        let lowest = template
            .controls
            .iter()
            .filter(|control| TemplateDialog::is_button(control))
            .map(|control| {
                layout.body_top + ((control.y + control.h) as f32 * layout.scale_y) as i32
            })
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
        assert!(
            template.controls.len() >= 5,
            "controlli: {}",
            template.controls.len()
        );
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
        if std::env::var("MONEY_LIST_TEMPLATES").is_ok() {
            for (index, template) in templates.iter().enumerate() {
                println!("{index}\t{}:{}", template.module, template.id);
            }
        }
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
        let template =
            dialogs_data::find_title("Informazioni su Cifra").expect("titolo nel catalogo");
        assert_eq!(template.id, 12000);
    }

    /// Controllo di leggibilità sull'intero catalogo. Il test dipinge ogni
    /// finestra sul percorso di disegno vero (non su una copia della regola)
    /// e verifica tre cose:
    /// - nessun testo accorciato con i puntini: `ellipsis` non ha mai dovuto
    ///   togliere caratteri a un'etichetta;
    /// - nessun testo fuori dal foglio della finestra;
    /// - nessuna coppia di testi sovrapposti.
    /// È il controllo che il caso «Nuovo conto» non superava: la descrizione
    /// del radio finiva in «Includi gli inte…».
    /// Il controllo richiesto dalla missione: per ogni finestra del catalogo,
    /// ogni etichetta che il painter ha dovuto accorciare deve essere
    /// raggiungibile con un passaggio di puntatore e il tooltip deve
    /// contenere il testo intero, senza righe tagliate. Il test usa le stesse
    /// funzioni del guscio: `Hits::hover_tip` (la WM_MOUSEMOVE vera) e
    /// `tooltip_layout`/`paint_tooltip_box` (il disegno vero).
    /// `assets/dialog_known_issues.txt` non ha più righe: dopo la misura
    /// della riga vera e lo spegnimento delle varianti impilate del dump
    /// nessun testo resta accorciato o sovrapposto. Qualunque riga futura va
    /// giustificata una per una: qui si rilegge che quei due testi siano
    /// ancora dipinti a quelle coordinate e ancora sovrapposti.
    #[test]
    fn ogni_etichetta_accorciata_mostra_il_testo_intero_sotto_il_puntatore() {
        let screen = unsafe { GetDC(0) };
        assert!(screen != 0, "serve un DC per misurare i caratteri");
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        let mut failures: Vec<String> = Vec::new();
        let mut tips_total = 0usize;
        let mut windows_with_tips = 0usize;
        let mut runs_per_window: std::collections::BTreeMap<(String, i64), Vec<PaintedText>> =
            std::collections::BTreeMap::new();
        for template in dialogs_data::templates() {
            let dialog = TemplateDialog::new(template);
            let mut hits = Hits::default();
            set_owner(usize::MAX);
            begin_painted();
            begin_overflow();
            let back = Back::new(screen, (1360, 725)).expect("tela fuori schermo");
            reset_clip(back.dc);
            paint_template_dialog(back.dc, client, &dialog, &mut hits);
            let runs = take_painted();
            let overflow = end_overflow();
            end_painted();
            if template.id == 12261
                || (12333..=12338).contains(&template.id)
                || template.id == 12343
                || template.id == 12357
            {
                runs_per_window.insert((template.module.to_string(), template.id), runs.clone());
            }
            // Ogni accorciamento dichiarato con tooltip deve avere davvero un
            // tip con il testo voluto: il painter non può «dichiarare» un
            // tooltip che poi non registra.
            for item in &overflow {
                if item.tipped
                    && !hits.tips().iter().any(|(_, text)| text == &item.wanted)
                {
                    failures.push(format!(
                        "{}:{} etichetta «{}» dichiarata con tooltip ma nessun tip registrato",
                        template.module, template.id, item.wanted
                    ));
                }
            }
            if !hits.tips().is_empty() {
                windows_with_tips += 1;
            }
            for (rect, text) in hits.tips() {
                tips_total += 1;
                let cx = (rect.left + rect.right - 1) / 2;
                let cy = (rect.top + rect.bottom - 1) / 2;
                // Il puntatore passa davvero: stessa funzione di WM_MOUSEMOVE.
                match hits.hover_tip(cx, cy) {
                    Some((_, shown)) if shown == *text => {}
                    Some((_, shown)) => failures.push(format!(
                        "{}:{} «{text}» sotto il puntatore mostra «{shown}»",
                        template.module, template.id
                    )),
                    None => failures.push(format!(
                        "{}:{} «{text}» non ha tooltip al centro ({cx},{cy})",
                        template.module, template.id
                    )),
                }
                match tooltip_layout(back.dc, dialog.fonts, client, *rect, text) {
                    None => failures.push(format!(
                        "{}:{} «{text}» con tooltip vuoto",
                        template.module, template.id
                    )),
                    Some(layout) => {
                        let boxed = layout.rect;
                        if boxed.left < 8
                            || boxed.top < 8
                            || boxed.right > client.right - 8
                            || boxed.bottom > client.bottom - 8
                        {
                            failures.push(format!(
                                "{}:{} «{text}» tooltip fuori dal cliente ({},{})-({},{})",
                                template.module,
                                template.id,
                                boxed.left,
                                boxed.top,
                                boxed.right,
                                boxed.bottom
                            ));
                        }
                        let words_shown: Vec<&str> =
                            layout.lines.iter().flat_map(|l| l.split_whitespace()).collect();
                        let words_wanted: Vec<&str> = text.split_whitespace().collect();
                        if words_shown != words_wanted {
                            failures.push(format!(
                                "{}:{} «{text}» tooltip troncato in «{}»",
                                template.module,
                                template.id,
                                layout.lines.join(" ")
                            ));
                        }
                        for line in &layout.lines {
                            if measure(back.dc, dialog.fonts, Style::Small, line)
                                > boxed.right - boxed.left - 20
                            {
                                failures.push(format!(
                                    "{}:{} «{text}» riga del tooltip troppo larga: «{line}»",
                                    template.module, template.id
                                ));
                            }
                        }
                        // Il disegno deve avvenire esattamente nel rettangolo
                        // misurato: se il painter cambia regola, il test lo vede.
                        match paint_tooltip_box(back.dc, dialog.fonts, client, *rect, text) {
                            Some(drawn) if drawn == boxed => {}
                            other => failures.push(format!(
                                "{}:{} «{text}» tooltip disegnato in {:?}, misurato ({},{})-({},{})",
                                template.module,
                                template.id,
                                other.map(|r| (r.left, r.top, r.right, r.bottom)),
                                boxed.left,
                                boxed.top,
                                boxed.right,
                                boxed.bottom
                            )),
                        }
                    }
                }
            }
        }
        // Conferma una per una delle 15 sovrapposizioni note: la riga del file
        // deve corrispondere ancora a due testi dipinti e sovrapposti.
        let known_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("dialog_known_issues.txt");
        let known_text = std::fs::read_to_string(&known_path).expect("elenco dei casi noti");
        let mut known_lines = 0usize;
        let mut known_windows = std::collections::BTreeSet::new();
        for line in known_text.lines().filter(|l| !l.trim().is_empty()) {
            known_lines += 1;
            let (key, rest) = line.split_once(' ').expect("chiave della riga nota");
            let (module, id) = key.split_once(':').expect("modulo:finestra");
            let id: i64 = id.parse().expect("id della finestra");
            known_windows.insert((module.to_string(), id));
            let quoted: Vec<&str> = rest
                .split('«')
                .skip(1)
                .filter_map(|piece| piece.split_once('»').map(|(text, _)| text))
                .collect();
            let coords: Vec<(i32, i32)> = rest
                .split('(')
                .skip(1)
                .filter_map(|piece| {
                    let (inside, _) = piece.split_once(')')?;
                    let (x, y) = inside.split_once(',')?;
                    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
                })
                .collect();
            if quoted.len() != 2 || coords.len() != 2 {
                failures.push(format!("riga nota non leggibile: {line}"));
                continue;
            }
            let runs = runs_per_window
                .get(&(module.to_string(), id))
                .unwrap_or_else(|| panic!("finestra nota {module}:{id} non dipinta"));
            let find = |text: &str, (x, y): (i32, i32)| {
                runs.iter().find(|run| {
                    run.label == text && run.left == x && run.top == y
                })
            };
            let (a, b) = (find(quoted[0], coords[0]), find(quoted[1], coords[1]));
            match (a, b) {
                (Some(a), Some(b)) => {
                    let overlap_x =
                        (a.right.min(b.right) - a.left.max(b.left)).max(0);
                    let overlap_y =
                        (a.bottom.min(b.bottom) - a.top.max(b.top)).max(0);
                    if overlap_x <= 3 || overlap_y <= 3 {
                        failures.push(format!(
                            "sovrapposizione nota non più presente: {line}"
                        ));
                    }
                }
                _ => failures.push(format!(
                    "testi della sovrapposizione nota non più a quelle coordinate: {line}"
                )),
            }
        }
        unsafe {
            ReleaseDC(0, screen);
        }
        println!(
            "tooltip verificati: {tips_total} etichette accorciate in {windows_with_tips} finestre; \
             sovrapposizioni note confermate: {known_lines} in {} finestre",
            known_windows.len()
        );
        assert!(tips_total > 0, "nessuna etichetta accorciata nel catalogo");
        // Il file dei casi noti è vuoto: nessuna sovrapposizione del dump
        // resta da giustificare. Se ne compare una, `tutte_le_finestre...`
        // fallisce e va sistemata, non registrata.
        assert_eq!(
            known_lines, 0,
            "nessun caso noto deve restare: il file dice {known_lines} righe"
        );
        assert!(
            failures.is_empty(),
            "tooltip incompleti ({}):\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    #[test]
    fn tutte_le_finestre_sono_leggibili_e_non_si_sovrappongono() {
        let screen = unsafe { GetDC(0) };
        assert!(screen != 0, "serve un DC per misurare i caratteri");
        // Ogni finestra parte da una tela nuova: un painter che lascia un
        // ritaglio aperto non può influenzare le finestre successive, e la
        // misura non dipende dall'ordine dei test nel processo.

        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        let mut clipped: Vec<String> = Vec::new();
        let mut stuck: Vec<String> = Vec::new();
        let mut outside: Vec<String> = Vec::new();
        let mut overlapping: Vec<String> = Vec::new();
        for template in dialogs_data::templates() {
            let dialog = TemplateDialog::new(template);
            let mut hits = Hits::default();
            set_owner(usize::MAX);
            begin_painted();
            begin_overflow();
            let started = std::time::Instant::now();
            let back = Back::new(screen, (1360, 725)).expect("tela fuori schermo");
            reset_clip(back.dc);
            paint_template_dialog(back.dc, client, &dialog, &mut hits);
            if started.elapsed().as_millis() > 50 {
                println!(
                    "lenta {}:{} {:?}",
                    template.module,
                    template.id,
                    started.elapsed()
                );
            }
            let runs = take_painted();
            let overflow = end_overflow();
            end_painted();
            let layout = template_layout(template, client);
            let origin = layout.origin;
            for item in overflow {
                let owner = template
                    .controls
                    .get(item.owner)
                    .map(|c| format!("id {}", c.id))
                    .unwrap_or_else(|| format!("owner {}", item.owner));
                let line = format!(
                    "{}:{} {owner} «{}» → «{}» (spazio {})",
                    template.module, template.id, item.wanted, item.shown, item.room
                );
                // Con il tooltip il testo completo resta a un passaggio di
                // puntatore: l'accorciamento è dichiarato, non un caso muto.
                if item.tipped {
                    continue;
                }
                if item.impossible {
                    stuck.push(line);
                } else {
                    clipped.push(line);
                }
            }
            for run in &runs {
                // Un pixel di antialiasing sul bordo non è testo fuori dal
                // foglio: la tolleranza resta stretta, il resto si vede.
                if run.left < origin.left - 1
                    || run.right > origin.right + 1
                    || run.top < layout.frame_top - 1
                    || run.bottom > origin.bottom + 1
                {
                    outside.push(format!(
                        "{}:{} {} «{}» ({},{})-({},{}) foglio ({},{})-({},{})",
                        template.module,
                        template.id,
                        template
                            .controls
                            .get(run.owner)
                            .map(|c| format!("id {}", c.id))
                            .unwrap_or_else(|| format!("owner {}", run.owner)),
                        run.label,
                        run.left,
                        run.top,
                        run.right,
                        run.bottom,
                        origin.left,
                        layout.frame_top,
                        origin.right,
                        origin.bottom
                    ));
                }
            }
            for (i, a) in runs.iter().enumerate() {
                for b in runs.iter().skip(i + 1) {
                    let left = a.left.max(b.left);
                    let right = a.right.min(b.right);
                    let top = a.top.max(b.top);
                    let bottom = a.bottom.min(b.bottom);
                    // Le righe di un paragrafo distano 11 px e l'inchiostro
                    // è alto 10: 3 px di tolleranza separano l'antialiasing
                    // da un'etichetta davvero sopra un'altra. Lo stesso testo
                    // ripetuto sugli stessi pixel non è una sovrapposizione.
                    let repeat = a.label == b.label && a.left == b.left && a.top == b.top;
                    if right - left > 3 && bottom - top > 3 && !repeat {
                        // Questi template mettono due controlli con le
                        // didascalie gia sovrapposte nella risorsa originale
                        // (stati alternativi e tab affiancate): spostarli e
                        // vietato, quindi si elencano a parte.
                        const SOVRAPPOSTI_DI_ORIGINE: &[(&str, i64)] = &[
                            ("mnyob99", 12050),
                            ("mnyob99", 12364),
                            ("mnyob99", 12366),
                            ("mnyob99", 12454),
                            ("planui", 31012),
                        ];
                        let structural = SOVRAPPOSTI_DI_ORIGINE
                            .iter()
                            .any(|(m, id)| *m == template.module && *id == template.id);
                        let owner = |run: &PaintedText| {
                            template
                                .controls
                                .get(run.owner)
                                .map(|c| format!("id {}", c.id))
                                .unwrap_or_else(|| format!("owner {}", run.owner))
                        };
                        let line = format!(
                            "{}:{} «{}» ({},{}) [{}] × «{}» ({},{}) [{}]",
                            template.module,
                            template.id,
                            a.label,
                            a.left,
                            a.top,
                            owner(a),
                            b.label,
                            b.left,
                            b.top,
                            owner(b)
                        );
                        if structural {
                            stuck.push(line);
                        } else {
                            overlapping.push(line);
                        }
                    }
                }
            }
        }
        unsafe {
            ReleaseDC(0, screen);
        }
        // Casi già presenti nella risorsa originale (geometrie sovrapposte,
        // didascalie più lunghe del loro slot nei painter dedicati). Sono
        // elencati uno per uno in un file versionato: il test fallisce solo
        // se ne compare uno nuovo, non per quelli noti.
        let known_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("dialog_known_issues.txt");
        let all: Vec<&String> = clipped
            .iter()
            .chain(stuck.iter())
            .chain(outside.iter())
            .chain(overlapping.iter())
            .collect();
        if std::env::var("MONEY_DUMP_ISSUES").is_ok() {
            std::fs::write(&known_path, all.iter().map(|l| l.as_str()).collect::<Vec<_>>().join("\n") + "\n")
                .expect("scrivo i casi noti");
            println!("casi noti: {} in {}", all.len(), known_path.display());
            return;
        }
        // L'identità di un caso è `finestra:id`: il testo dopo la «» è la
        // resa accorciata, che varia di un carattere con l'antialiasing della
        // macchina. Confrontarla alla lettera rendeva il test instabile.
        fn chiave(line: &str) -> &str {
            line.split(" «").next().unwrap_or(line)
        }
        let known_text = std::fs::read_to_string(&known_path).unwrap_or_default();
        let known: std::collections::HashSet<&str> = known_text
            .lines()
            .map(|line| line.trim_end())
            .filter(|line| !line.is_empty())
            .map(chiave)
            .collect();
        let unknown: Vec<&&String> = all
            .iter()
            .filter(|line| !known.contains(chiave(line.as_str())))
            .collect();
        let mut report = String::new();
        for (title, list) in [
            ("ACCORCIATI", &clipped),
            ("STRUTTURALI", &stuck),
            ("FUORI DAL FOGLIO", &outside),
            ("SOVRAPPOSTI", &overlapping),
        ] {
            if !list.is_empty() {
                report.push_str(&format!("{title}: {}\n", list.len()));
                for line in list.iter().take(200) {
                    report.push_str(&format!("  {line}\n"));
                }
                if list.len() > 200 {
                    report.push_str("  …\n");
                }
            }
        }
        println!(
            "casi noti gia nella risorsa: {} (elenco in assets/dialog_known_issues.txt)",
            all.len()
        );
        assert!(
            unknown.is_empty(),
            "nuovi casi non leggibili:\n{} \n{report}",
            unknown
                .iter()
                .map(|line| format!("  {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn riepilogo_prestito_valori_allineati_alle_etichette() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        assert!(shell.open_fase1a(12343));
        let dialog = shell.template.as_ref().unwrap();
        let screen = unsafe { GetDC(0) };
        assert!(screen != 0);
        let back = Back::new(screen, (1360, 725)).unwrap();
        begin_painted();
        paint_template_dialog(back.dc, Rect { left: 0, top: 0, right: 1360, bottom: 725 }, dialog, &mut Hits::default());
        let runs = take_painted();
        end_painted();
        drop(back);
        unsafe { ReleaseDC(0, screen); }
        let mut last = None;
        for (label, value) in [(13167, 13190), (13169, 13178), (13171, 13177), (13174, 13191), (13175, 13192)] {
            let a = runs.iter().find(|run| run.owner == dialog.control_index(label).unwrap()).expect("etichetta dipinta");
            let b = runs.iter().find(|run| run.owner == dialog.control_index(value).unwrap()).expect("valore dipinto");
            assert!((a.top - b.top).abs() <= 2, "{label}/{value}: {} vs {}", a.top, b.top);
            if let Some(previous) = last {
                assert!(b.top >= previous, "valori sovrapposti prima di {value}");
            }
            last = Some(b.bottom);
        }
    }

    /// Ogni area cliccabile dipinta, nella forma stabile
    /// `modulo:finestra:tipo:indice=l,t,r,b`. Cambiare colori o font non la
    /// tocca; spostare o ridimensionare un controllo sì.
    fn painted_boxes(hdc: Hdc, template: &'static DialogTemplate) -> Vec<String> {
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        let dialog = TemplateDialog::new(template);
        let mut hits = Hits::default();
        set_owner(usize::MAX);
        begin_painted();
        begin_overflow();
        paint_template_dialog(hdc, client, &dialog, &mut hits);
        end_painted();
        end_overflow();
        let mut boxes = Vec::new();
        for hit in hits.areas() {
            let (kind, slot) = match hit.act {
                Act::TemplateControl(index) => ("controllo", index),
                Act::TemplateButton(index) => ("pulsante", index),
                Act::TemplateListItem(index, row) => ("voce", index * 100 + row),
                _ => continue,
            };
            boxes.push(format!(
                "{}:{}:{kind}:{slot}={},{},{},{}",
                template.module, template.id, hit.left, hit.top, hit.right, hit.bottom
            ));
        }
        boxes
    }

    /// Il campo «+ Altre spese» della 12341 è dipinto come STATIC ma la
    /// procedura lo rende inseribile: il clic sul valore deve arrivare a lui,
    /// non a un'area registrata dopo.
    #[test]
    fn il_campo_altre_spese_prende_il_clic() {
        let screen = unsafe { GetDC(0) };
        let back = Back::new(screen, (1360, 725)).expect("tela fuori schermo");
        let template = dialogs_data::templates()
            .iter()
            .find(|template| template.id == 12341)
            .expect("12341 nel catalogo");
        let dialog = TemplateDialog::new(template);
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        let mut hits = Hits::default();
        set_owner(usize::MAX);
        begin_painted();
        begin_overflow();
        paint_template_dialog(back.dc, client, &dialog, &mut hits);
        end_painted();
        end_overflow();
        drop(back);
        unsafe {
            ReleaseDC(0, screen);
        }
        let index = dialog.control_index(13168).expect("campo delle altre spese");
        let field = hits
            .areas()
            .iter()
            .find(|hit| hit.act == Act::TemplateControl(index))
            .map(|hit| (hit.left, hit.top, hit.right, hit.bottom))
            .expect("area del campo");
        let (cx, cy) = ((field.0 + field.2 - 1) / 2, (field.1 + field.3 - 1) / 2);
        let covering: Vec<String> = hits
            .areas()
            .iter()
            .filter(|hit| cx >= hit.left && cx < hit.right && cy >= hit.top && cy < hit.bottom)
            .map(|hit| {
                format!(
                    "{:?} {}x{}",
                    hit.act,
                    hit.right - hit.left,
                    hit.bottom - hit.top
                )
            })
            .collect();
        assert_eq!(
            hits.at(cx, cy),
            Some(Act::TemplateControl(index)),
            "il clic sul valore finisce su: {covering:?}"
        );
    }

    /// Una combo si apre con l'elenco e la voce scelta in evidenza: il filtro
    /// restringe senza diventare valore, le frecce scorrono, Invio sceglie la
    /// voce evidenziata ed Esc chiude lasciando il valore di prima, senza
    /// testo residuo.
    #[test]
    fn la_combo_filtra_evidenzia_e_annulla() {
        let template = dialogs_data::templates()
            .iter()
            .find(|template| template.id == 12340)
            .expect("12340 nel catalogo");
        let mut dialog = TemplateDialog::new(template);
        let rows = vec![
            ("Alimentazione — SPESA".to_string(), 185),
            ("Alimentazione — Animali".to_string(), 218),
            ("Casa — SPESA".to_string(), 41),
        ];
        dialog.set_combo_rows(13150, &rows, Some(185));
        let index = dialog.control_index(13150).expect("combo");

        // Apertura: elenco aperto e voce gia scelta in evidenza.
        dialog.toggle(index);
        assert_eq!(dialog.combo_open, Some(index));
        assert_eq!(dialog.combo_visible(index).len(), rows.len());
        assert_eq!(dialog.combo_highlight, 0);

        // Le frecce scorrono l'elenco aperto.
        assert!(dialog.combo_key(0x28));
        assert_eq!(dialog.combo_highlight, 1);
        assert!(dialog.combo_key(0x26));
        assert_eq!(dialog.combo_highlight, 0);

        // Il filtro restringe l'elenco e non tocca il valore scelto.
        for ch in "anima".chars() {
            dialog.type_char(ch);
        }
        assert_eq!(dialog.combo_visible(index).len(), 1);
        assert_eq!(dialog.combo_visible(index)[0].1, 218);
        assert_eq!(dialog.combo_selected_id(13150), Some(185));
        assert_eq!(dialog.value_by_id(13150), rows[0].0);

        // Invio sceglie la voce evidenziata: diventa il valore mostrato.
        assert!(dialog.combo_key(0x0D));
        assert_eq!(dialog.combo_open, None);
        assert_eq!(dialog.combo_selected_id(13150), Some(218));
        assert_eq!(dialog.value_by_id(13150), rows[1].0);

        // Filtro senza risultati: Invio non sceglie, Esc non lascia residui.
        dialog.toggle(index);
        for ch in "zzz".chars() {
            dialog.type_char(ch);
        }
        assert!(dialog.combo_visible(index).is_empty());
        assert!(dialog.combo_key(0x0D));
        assert_eq!(dialog.combo_open, Some(index));
        assert!(dialog.combo_key(0x1B));
        assert_eq!(dialog.combo_open, None);
        assert_eq!(dialog.combo_filter, "");
        assert_eq!(dialog.combo_selected_id(13150), Some(218));
        assert_eq!(dialog.value_by_id(13150), rows[1].0);

        // Digitare su una combo chiusa non scrive un valore libero: apre
        // l'elenco e il testo diventa filtro.
        dialog.type_char('c');
        assert_eq!(dialog.combo_open, Some(index));
        assert_eq!(dialog.combo_selected_id(13150), Some(218));
        assert_eq!(dialog.value_by_id(13150), rows[1].0);
    }

    /// Il filtro della combo si corregge come un campo vero: cursore,
    /// Home/Fine, Canc e Backspace agiscono dove sta il cursore, non in coda,
    /// e il valore scelto resta fermo.
    #[test]
    fn il_filtro_della_combo_si_corregge_con_il_cursore() {
        let template = dialogs_data::templates()
            .iter()
            .find(|template| template.id == 12340)
            .expect("12340 nel catalogo");
        let mut dialog = TemplateDialog::new(template);
        let rows = vec![
            ("Casa — SPESA".to_string(), 41),
            ("Casa — Affitto".to_string(), 58),
        ];
        dialog.set_combo_rows(13150, &rows, Some(41));
        let index = dialog.control_index(13150).expect("combo");
        dialog.toggle(index);

        // Il cursore parte dall'inizio di un filtro vuoto e segue la scrittura.
        assert_eq!(dialog.combo_caret, 0);
        for ch in "casa".chars() {
            dialog.type_char(ch);
        }
        assert_eq!(dialog.combo_filter, "casa");
        assert_eq!(dialog.combo_caret, 4);

        // Freccia sinistra muove il cursore, non il fuoco né l'evidenziazione.
        assert!(dialog.caret_move(-2));
        assert_eq!(dialog.combo_caret, 2);
        assert_eq!(dialog.combo_highlight, 0);
        assert_eq!(dialog.focus, Some(index));

        // Inserimento in mezzo, poi Canc e Backspace nella stessa posizione.
        dialog.type_char('X');
        assert_eq!(dialog.combo_filter, "caXsa");
        assert_eq!(dialog.combo_caret, 3);
        assert!(dialog.delete_at_caret());
        assert_eq!(dialog.combo_filter, "caXa");
        assert_eq!(dialog.combo_caret, 3);
        dialog.backspace();
        assert_eq!(dialog.combo_filter, "caa");
        assert_eq!(dialog.combo_caret, 2);

        // Home e Fine portano agli estremi del filtro, non della finestra.
        assert!(dialog.caret_edge(false));
        assert_eq!(dialog.combo_caret, 0);
        dialog.type_char('M');
        assert_eq!(dialog.combo_filter, "Mcaa");
        assert!(dialog.caret_edge(true));
        assert_eq!(dialog.combo_caret, 4);
        dialog.type_char('!');
        assert_eq!(dialog.combo_filter, "Mcaa!");

        // Nessun carattere del filtro arriva al valore: resta la voce scelta.
        assert_eq!(dialog.combo_selected_id(13150), Some(41));
        assert_eq!(dialog.value_by_id(13150), rows[0].0);

        // Esc chiude e riporta la casella al valore scelto, cursore compreso.
        assert!(dialog.combo_key(0x1B));
        assert_eq!(dialog.combo_filter, "");
        assert_eq!(dialog.combo_caret, 0);
        assert_eq!(dialog.value_by_id(13150), rows[0].0);
    }

    /// Le due combo del passo categorie non hanno etichetta accanto nel dump:
    /// il segnaposto dentro la casella dice quale elenco è quale.
    #[test]
    fn le_combo_vuote_dicono_cosa_ci_va_dentro() {
        assert_eq!(combo_hint(12340, 13150, 0, false), "Categoria");
        assert_eq!(combo_hint(12340, 13151, 0, false), "Sottocategoria");
        assert_eq!(combo_hint(12340, 13151, 2, true), "Sottocategoria");
        // Categoria scelta e nessun figlio: avviso in chiaro, non segnaposto.
        assert_eq!(combo_hint(12340, 13151, 0, true), "Nessuna sottocategoria");
        assert_eq!(combo_hint(12341, 13150, 0, false), "");
        assert_eq!(combo_hint(12340, 13168, 0, false), "");
    }

    /// Un campo spento resta al suo posto ma non prende la tastiera: la data
    /// del passo «Programmazione pagamenti» si legge e non si modifica.
    #[test]
    fn il_campo_spento_non_prende_la_tastiera() {
        let template = dialogs_data::templates()
            .iter()
            .find(|template| template.id == 12342)
            .expect("12342 nel catalogo");
        let mut dialog = TemplateDialog::new_wired(template);
        dialog.set_value_by_id(13176, "27/11/2026");
        dialog.disable_by_id(13176);
        let index = dialog.control_index(13176).expect("data");
        assert!(dialog.is_disabled(index));

        // Fuoco forzato e digitazione: il valore non cambia e non c'è cursore
        // da mostrare, perché il campo non è nel giro dei campi modificabili.
        dialog.focus = Some(index);
        assert_eq!(dialog.text_focus(), None);
        dialog.type_char('9');
        assert_eq!(dialog.value_by_id(13176), "27/11/2026");

        // Tab non ci passa sopra.
        dialog.next_focus(true);
        assert_ne!(dialog.focus, Some(index));
    }

    /// Un controllo spento non risponde né alla tastiera né al clic: il clic
    /// lascia com'era lo stato e mette il motivo nel footer.
    #[test]
    fn il_controllo_spento_ignora_il_clic() {
        let template = dialogs_data::templates()
            .iter()
            .find(|template| template.id == 12342)
            .expect("12342 nel catalogo");
        let mut dialog = TemplateDialog::new_wired(template);
        dialog.set_value_by_id(13176, "27/11/2026");
        dialog.disable_by_id(13172);
        dialog.disable_by_id(13176);
        let yes = dialog.control_index(13172).expect("radio Sì");
        assert!(!dialog.checked(yes));
        dialog.toggle(yes);
        assert!(!dialog.checked(yes), "il radio spento non si accende");
        assert!(dialog
            .notice()
            .unwrap_or_default()
            .contains("disponibile"));

        // Un radio già scelto non si spegne cliccandolo di nuovo.
        let no = dialog.control_index(13173).expect("radio No");
        dialog.set_checked_by_id(13173, true);
        dialog.toggle(no);
        assert!(dialog.checked(no), "il radio scelto resta scelto");

        // La data spenta non prende fuoco né scrittura: il valore resta.
        let date = dialog.control_index(13176).expect("data");
        dialog.focus = Some(date);
        dialog.type_char('9');
        assert_eq!(dialog.value_by_id(13176), "27/11/2026");
    }

    /// La casella di spunta si cambia con la barra spaziatrice solo quando ha
    /// il fuoco, e il fuoco ci arriva con il Tab: senza fuoco lo spazio non
    /// tocca niente.
    #[test]
    fn la_casella_di_spunta_si_cambia_solo_col_fuoco() {
        let template = dialogs_data::templates()
            .iter()
            .find(|template| template.id == 12107)
            .expect("12107 nel catalogo");
        let mut dialog = TemplateDialog::new(template);
        let bancario = dialog.control_index(16597).expect("legenda");
        let credito = dialog.control_index(1042).expect("3D");
        let cassa = dialog.control_index(16529).expect("griglia");
        assert!(TemplateDialog::is_check(&dialog.template.controls[bancario]));
        assert!(TemplateDialog::is_check(&dialog.template.controls[credito]));

        // Nessun fuoco: lo spazio non spunta nessuna casella.
        assert!(!dialog.toggle_focused());
        assert!(!dialog.checked(bancario));
        assert!(!dialog.checked(credito));

        // Con il fuoco su Bancario cambia solo Bancario.
        dialog.focus = Some(bancario);
        assert!(dialog.toggle_focused());
        assert!(dialog.checked(bancario));
        assert!(!dialog.checked(credito));
        assert!(!dialog.checked(cassa));

        // Il Tab porta il fuoco a un'altra casella, e lo spazio agisce su quella.
        dialog.next_focus(true);
        let focused = dialog.focus.expect("fuoco dopo il Tab");
        assert!(TemplateDialog::is_check(&dialog.template.controls[focused]));
        assert_ne!(focused, bancario);
        assert!(dialog.toggle_focused());
        assert!(dialog.checked(focused));
        assert!(dialog.checked(bancario), "l'altra casella resta com'era");
    }

    /// Invarianza della struttura: i rettangoli dei controlli dipinti devono
    /// restare quelli misurati prima del restyling. La baseline vive accanto
    /// al catalogo, si rigenera con `MONEY_DUMP_GEOMETRY=1` e si confronta a
    /// ogni giro: un solo pixel di scarto fa fallire il test.
    #[test]
    fn i_rettangoli_dei_controlli_non_si_sono_mossi() {
        let screen = unsafe { GetDC(0) };
        assert!(screen != 0, "serve un DC per dipingere il catalogo");
        let back = Back::new(screen, (1360, 725)).expect("tela fuori schermo");
        let mut boxes = Vec::new();
        for template in dialogs_data::templates() {
            boxes.extend(painted_boxes(back.dc, template));
        }
        drop(back);
        unsafe {
            ReleaseDC(0, screen);
        }

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("dialog_geometry_baseline.txt");
        if std::env::var("MONEY_DUMP_GEOMETRY").is_ok() {
            std::fs::write(&path, boxes.join("\n") + "\n").expect("scrivo la baseline");
            println!("baseline: {} rettangoli in {}", boxes.len(), path.display());
            return;
        }
        let expected = std::fs::read_to_string(&path).unwrap_or_default();
        let expected: Vec<&str> = expected.lines().filter(|line| !line.trim().is_empty()).collect();
        assert!(
            expected.len() == boxes.len(),
            "numero di controlli dipinti diverso dalla baseline: {} righe attese, {} dipinte",
            expected.len(),
            boxes.len()
        );
        let mut differences = Vec::new();
        for (want, got) in expected.iter().zip(boxes.iter()) {
            if want != got {
                differences.push(format!("atteso {want}\n     ora {got}"));
                if differences.len() == 20 {
                    break;
                }
            }
        }
        assert!(
            differences.is_empty(),
            "rettangoli dei controlli cambiati:\n{}",
            differences.join("\n")
        );
    }

    /// Invarianza della finestra principale, con lo stesso criterio dei
    /// dialoghi: ogni area cliccabile dipinta (schede, pulsanti, campi, righe)
    /// più i rettangoli con nome dei pezzi non cliccabili (area del grafico,
    /// assi, barre, intestazioni e righe di tabella). Mese fissato: la
    /// baseline è un contratto, non un'istantanea della data di sistema.
    #[test]
    fn i_controlli_della_finestra_principale_non_si_sono_mossi() {
        let screen = unsafe { GetDC(0) };
        assert!(screen != 0, "serve un DC per dipingere la finestra");
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        let back = Back::new(screen, (client.right, client.bottom)).expect("tela fuori schermo");
        let mut app = crate::ui::app::headless_app();
        // L'archivio di prova finisce ad agosto 2000: il mese fisso tiene
        // ferme le sei colonne del grafico e i loro dati.
        app.month = "2000-01".into();
        let mut shell = Shell::new(app);
        shell.client = client;
        let mut boxes = Vec::new();
        for (page, name) in [
            (Page::Home, "Panoramica"),
            (Page::Accounts, "Conti"),
            (Page::Register, "Registro"),
            (Page::Scheduled, "Pagamenti"),
            (Page::Reports, "Rendiconti"),
        ] {
            shell.switch_to(page);
            shell.hits.clear();
            begin_geometry();
            shell.paint_scene(back.dc, client);
            let geometry = end_geometry();
            for (index, hit) in shell.hits.areas().iter().enumerate() {
                boxes.push(format!(
                    "principale:{name}:controllo:{index}:{}={},{},{},{}",
                    hit.label, hit.left, hit.top, hit.right, hit.bottom
                ));
            }
            for (index, (label, rect)) in geometry.iter().enumerate() {
                boxes.push(format!(
                    "principale:{name}:geo:{index}:{label}={},{},{},{}",
                    rect.left, rect.top, rect.right, rect.bottom
                ));
            }
        }
        drop(back);
        unsafe {
            ReleaseDC(0, screen);
        }

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("main_geometry_baseline.txt");
        if std::env::var("MONEY_DUMP_MAIN_GEOMETRY").is_ok() {
            std::fs::write(&path, boxes.join("\n") + "\n").expect("scrivo la baseline");
            println!(
                "baseline finestra principale: {} rettangoli in {}",
                boxes.len(),
                path.display()
            );
            return;
        }
        let expected = std::fs::read_to_string(&path).unwrap_or_default();
        let expected: Vec<&str> = expected.lines().filter(|line| !line.trim().is_empty()).collect();
        assert!(
            expected.len() == boxes.len(),
            "numero di controlli dipinti diverso dalla baseline: {} righe attese, {} dipinte",
            expected.len(),
            boxes.len()
        );
        let mut differences = Vec::new();
        for (want, got) in expected.iter().zip(boxes.iter()) {
            if want != got {
                differences.push(format!("atteso {want}\n     ora {got}"));
                if differences.len() == 20 {
                    break;
                }
            }
        }
        assert!(
            differences.is_empty(),
            "rettangoli della finestra principale cambiati:\n{}",
            differences.join("\n")
        );
    }
}
