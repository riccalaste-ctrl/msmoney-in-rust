//! setup.rs — la Configurazione guidata di Cifra.
//!
//! Ricalca le pagine della guida originale (benvenuto, riepilogo delle sezioni,
//! domanda sul budget, chiusura) con il linguaggio visivo del guscio: scheda
//! bianca, accento verde, campi con filo interno, pulsanti arrotondati.
//! I dati inseriti restano nell'archivio locale: nome, cognome e ambito del
//! budget finiscono nelle impostazioni, non vengono inviati da nessuna parte.

use super::*;

/// I passi del wizard. Il riepilogo viene prima delle domande, come nella
/// guida originale.
const PASSI: usize = 4;

#[derive(Clone, Default)]
pub(super) struct GuidedSetup {
    pub(super) step: usize,
    pub(super) name: String,
    pub(super) surname: String,
    pub(super) partner_name: String,
    pub(super) partner_surname: String,
    /// 0 = solo il mio budget, 1 = anche quello del partner.
    pub(super) scope: usize,
    /// 0 nome, 1 cognome, 2 nome partner, 3 cognome partner.
    pub(super) focus: Option<usize>,
    pub(super) message: String,
}

impl GuidedSetup {
    pub(super) fn load(app: &MoneyApp) -> GuidedSetup {
        GuidedSetup {
            step: 0,
            name: app.db.setting("setup_name").unwrap_or_default(),
            surname: app.db.setting("setup_surname").unwrap_or_default(),
            partner_name: app.db.setting("setup_partner_name").unwrap_or_default(),
            partner_surname: app
                .db
                .setting("setup_partner_surname")
                .unwrap_or_default(),
            scope: if app.db.setting("setup_scope").as_deref() == Some("partner") {
                1
            } else {
                0
            },
            focus: None,
            message: String::new(),
        }
    }

    fn value_mut(&mut self, field: usize) -> Option<&mut String> {
        match field {
            0 => Some(&mut self.name),
            1 => Some(&mut self.surname),
            2 if self.scope == 1 => Some(&mut self.partner_name),
            3 if self.scope == 1 => Some(&mut self.partner_surname),
            _ => None,
        }
    }

    fn value(&self, field: usize) -> &str {
        match field {
            0 => &self.name,
            1 => &self.surname,
            2 => &self.partner_name,
            _ => &self.partner_surname,
        }
    }

    fn fields(&self) -> usize {
        if self.scope == 1 {
            4
        } else {
            2
        }
    }
}

impl Shell {
    pub(super) fn setup_active(&self) -> bool {
        self.setup.is_some()
    }

    pub(super) fn open_setup(&mut self) {
        self.setup = Some(GuidedSetup::load(&self.app));
        self.status.clear();
    }

    /// Intercetta i comandi quando la guida è aperta (è modale) e apre la
    /// guida dal comando della pagina Strumenti.
    pub(super) fn setup_intercept(&mut self, act: Act) -> Option<bool> {
        if self.setup.is_some() {
            let done = self.setup_activate(act);
            return Some(done);
        }
        if matches!(act, Act::GuidedSetup) {
            self.open_setup();
            return Some(true);
        }
        None
    }

    fn setup_activate(&mut self, act: Act) -> bool {
        let Some(mut setup) = self.setup.clone() else {
            return false;
        };
        let keep = match act {
            Act::SetupClose => {
                self.setup = None;
                return true;
            }
            Act::SetupBack => {
                if setup.step > 0 {
                    setup.step -= 1;
                    setup.message.clear();
                }
                true
            }
            Act::SetupScope(scope) => {
                setup.scope = scope.min(1);
                if setup.scope == 0 {
                    setup.focus = setup.focus.filter(|f| *f < 2);
                }
                true
            }
            Act::SetupFocus(field) => {
                if field < setup.fields() {
                    setup.focus = Some(field);
                }
                true
            }
            Act::SetupNext => match setup.step {
                3 => {
                    // Sull'ultimo passo Invio fa quello che promette «Fine».
                    self.setup = None;
                    return true;
                }
                2 => {
                    if setup.name.trim().is_empty() {
                        setup.message = "Indicare il nome dell'utente.".into();
                        setup.focus = Some(0);
                        true
                    } else if setup.scope == 1 && setup.partner_name.trim().is_empty() {
                        setup.message = "Indicare il nome del partner.".into();
                        setup.focus = Some(2);
                        true
                    } else {
                        self.save_setup(&setup);
                        setup.message.clear();
                        setup.step = 3;
                        true
                    }
                }
                _ => {
                    if setup.step + 1 < PASSI {
                        setup.step += 1;
                        setup.message.clear();
                    }
                    true
                }
            },
            _ => false,
        };
        if keep {
            self.setup = Some(setup);
        }
        keep
    }

    fn save_setup(&self, setup: &GuidedSetup) {
        let db = &self.app.db;
        let _ = db.set_setting("setup_name", setup.name.trim());
        let _ = db.set_setting("setup_surname", setup.surname.trim());
        let _ = db.set_setting(
            "setup_scope",
            if setup.scope == 1 { "partner" } else { "solo" },
        );
        let _ = db.set_setting("setup_partner_name", setup.partner_name.trim());
        let _ = db.set_setting("setup_partner_surname", setup.partner_surname.trim());
        let _ = db.set_setting("setup_done", "1");
    }

    /// Testo digitato nel campo in fuoco.
    pub(super) fn setup_char(&mut self, ch: char) -> bool {
        let Some(mut setup) = self.setup.clone() else {
            return false;
        };
        // Solo la pagina del budget ha campi: sulle altre il testo digitato
        // non deve finire in un campo nascosto.
        if setup.step != 2 {
            return true;
        }
        let Some(field) = setup.focus else {
            return false;
        };
        if field >= setup.fields() {
            return true;
        }
        if ch.is_control() {
            return false;
        }
        if let Some(value) = setup.value_mut(field) {
            if value.chars().count() < 40 {
                value.push(ch);
            }
        }
        self.setup = Some(setup);
        true
    }

    /// Tastiera: Tab cambia campo, Invio avanza, Esc chiude.
    pub(super) fn setup_key(&mut self, key: usize) -> bool {
        const VK_TAB: usize = 0x09;
        const VK_RETURN: usize = 0x0D;
        const VK_ESCAPE: usize = 0x1B;
        const VK_BACK: usize = 0x08;
        let Some(mut setup) = self.setup.clone() else {
            return false;
        };
        match key {
            VK_ESCAPE => {
                self.setup = None;
                true
            }
            VK_TAB if setup.step != 2 => true,
            VK_BACK if setup.step != 2 => true,
            VK_TAB => {
                let count = setup.fields() as isize;
                let next = match setup.focus {
                    Some(current) => (current as isize + 1).rem_euclid(count),
                    None => 0,
                };
                setup.focus = Some(next as usize);
                self.setup = Some(setup);
                true
            }
            VK_RETURN => self.setup_activate(Act::SetupNext),
            VK_BACK => {
                if let Some(field) = setup.focus {
                    if let Some(value) = setup.value_mut(field) {
                        value.pop();
                    }
                }
                self.setup = Some(setup);
                true
            }
            _ => false,
        }
    }

    pub(super) fn paint_setup(&mut self, hdc: Hdc, client: Rect) {
        let Some(setup) = self.setup.clone() else {
            return;
        };
        let step = setup.step;
        let title = match step {
            0 => "Configurazione guidata di Cifra",
            1 => "Impostazione della propria situazione finanziaria",
            2 => "Quale budget desidera tenere sotto controllo?",
            _ => "Configurazione completata",
        };
        // La guida è modale: la pagina sotto non resta cliccabile.
        self.hits.clear();
        let f = self.fonts;
        fill(hdc, client, CREAM);
        let sheet = Rect {
            left: 156,
            top: 76,
            right: client.right - 20,
            bottom: client.bottom - 14,
        };
        self.soft_card(hdc, sheet);
        // Fascia del titolo: angoli alti arrotondati come la scheda.
        let band = Rect {
            left: sheet.left + 1,
            top: sheet.top + 1,
            right: sheet.right - 1,
            bottom: sheet.top + 62,
        };
        let c = Canvas::new(hdc, f);
        c.round_rect(band, 11, ACCENT_SOFT, ACCENT_SOFT);
        fill(
            hdc,
            Rect {
                top: band.top + 14,
                ..band
            },
            ACCENT_SOFT,
        );
        hline(hdc, band.left, band.right, band.bottom, ACCENT_LIGHT);
        text(hdc, f, sheet.left + 26, sheet.top + 18, title, Style::Title, ACCENT_DARK);
        let counter = if step < 3 {
            format!("PASSAGGIO {} DI 3", step + 1)
        } else {
            "COMPLETATO".to_string()
        };
        text_right(
            hdc,
            f,
            sheet.right - 26,
            sheet.top + 24,
            &counter,
            Style::Label,
            MUTED,
        );
        let x = sheet.left + 26;
        let width = sheet.right - x - 26;
        let mut y = sheet.top + 84;

        match step {
            0 => {
                text(
                    hdc,
                    f,
                    x,
                    y,
                    "L'ultima volta che si è utilizzato Cifra non è stato indicato di voler finire di",
                    Style::Body,
                    INK,
                );
                text(
                    hdc,
                    f,
                    x,
                    y + 16,
                    "impostare le finanze. La configurazione guidata raccoglie i dati essenziali in",
                    Style::Body,
                    INK,
                );
                text(
                    hdc,
                    f,
                    x,
                    y + 32,
                    "pochi passi; per iniziare, fare clic su Inizio.",
                    Style::Body,
                    INK,
                );
                y += 74;
                let cards = [
                    ("Dati personali", "Nome e cognome, per intestare i rendiconti.", "1 minuto"),
                    ("Budget", "Solo il proprio o anche quello del partner.", "1 minuto"),
                    ("Prime operazioni", "I conti e i pagamenti più frequenti.", "1 minuto"),
                ];
                for (index, (name, detail, minutes)) in cards.iter().enumerate() {
                    let rect = Rect {
                        left: x,
                        top: y + index as i32 * 62,
                        right: x + width.min(560),
                        bottom: y + index as i32 * 62 + 50,
                    };
                    c.round_rect(rect, 9, SURFACE, BORDER);
                    text(hdc, f, rect.left + 16, rect.top + 10, name, Style::Section, INK);
                    text(hdc, f, rect.left + 16, rect.top + 30, detail, Style::Small, MUTED);
                    text_right(hdc, f, rect.right - 16, rect.top + 30, minutes, Style::Small, ACCENT_DARK);
                }
            }
            1 => {
                text(
                    hdc,
                    f,
                    x,
                    y,
                    "Completare le sezioni seguenti per preparare l'utilizzo di Cifra e i conti e i",
                    Style::Body,
                    INK,
                );
                text(
                    hdc,
                    f,
                    x,
                    y + 16,
                    "pagamenti più frequenti.",
                    Style::Body,
                    INK,
                );
                y += 46;
                let sections = [
                    ("Immettere le informazioni finanziarie essenziali", "Immettere i dati sulla propria situazione finanziaria per ottenere informazioni personalizzate.", "2 minuti", true),
                    ("Impostare buste paga e pagamenti", "Nelle pagine successive immettere le informazioni essenziali sulle buste paga e i pagamenti.", "13 minuti", false),
                    ("Le novità di Cifra", "Una breve guida fornisce le informazioni per iniziare a utilizzare Cifra da soli.", "3 minuti", false),
                    ("Iniziare a utilizzare Cifra", "Dopo aver completato tutte le sezioni, sarà possibile utilizzare Cifra.", "", false),
                ];
                for (index, (name, detail, minutes, current)) in sections.iter().enumerate() {
                    let rect = Rect {
                        left: x,
                        top: y + index as i32 * 62,
                        right: x + width.min(760),
                        bottom: y + index as i32 * 62 + 54,
                    };
                    if *current {
                        c.round_rect(rect, 9, ACCENT_SOFT, ACCENT_SOFT);
                    }
                    text(
                        hdc,
                        f,
                        rect.left + 16,
                        rect.top + 8,
                        name,
                        Style::Bold,
                        if *current { ACCENT_DARK } else { INK },
                    );
                    let shown = ellipsis(detail, hdc, f, Style::Small, rect.right - rect.left - 120);
                    text(hdc, f, rect.left + 16, rect.top + 27, &shown, Style::Small, MUTED);
                    if !minutes.is_empty() {
                        text_right(hdc, f, rect.right - 16, rect.top + 27, minutes, Style::Small, INK);
                    }
                }
            }
            2 => {
                let intro = "Rispondendo alle domande formulate in questa e nelle pagine successive si otterranno informazioni adeguate ai propri interessi e alla propria situazione economica. Le informazioni personali immesse in queste pagine restano nell'archivio locale e non vengono inviate a nessuno.";
                let lines = wrap_lines(hdc, f, intro, width.min(640), 4);
                for (index, line) in lines.iter().enumerate() {
                    text(hdc, f, x, y + index as i32 * 15, line, Style::Small, MUTED);
                }
                y += lines.len() as i32 * 15 + 22;
                text(hdc, f, x, y, "Digitare il nome dell'utente.", Style::Bold, ACCENT_DARK);
                y += 20;
                let labels = [("Nome:", 0usize), ("Cognome:", 1usize)];
                for (label, field) in labels {
                    let fx = x + field as i32 * 232;
                    text(hdc, f, fx, y, label, Style::Small, INK_SOFT);
                    let rect = Rect {
                        left: fx,
                        top: y + 15,
                        right: fx + 216,
                        bottom: y + 43,
                    };
                    self.setup_field(hdc, rect, setup.value(field), setup.focus == Some(field), true);
                    self.hits.add(
                        rect.left,
                        rect.top,
                        rect.right,
                        rect.bottom,
                        Act::SetupFocus(field),
                    );
                }
                y += 62;
                text(
                    hdc,
                    f,
                    x,
                    y,
                    "Desidera tenere sotto controllo il budget del suo partner?",
                    Style::Bold,
                    ACCENT_DARK,
                );
                y += 20;
                for (index, label) in [
                    "Controlla solo il mio budget",
                    "Controlla il mio budget e quello del mio partner",
                ]
                .iter()
                .enumerate()
                {
                    let cy = y + index as i32 * 24;
                    self.setup_radio(hdc, x, cy, label, setup.scope == index, index);
                    y += 0;
                }
                y += 54;
                let enabled = setup.scope == 1;
                text(
                    hdc,
                    f,
                    x,
                    y,
                    "Digitare il nome del partner.",
                    Style::Bold,
                    if enabled { ACCENT_DARK } else { MUTED },
                );
                y += 20;
                for (label, field) in [("Nome:", 2usize), ("Cognome:", 3usize)] {
                    let fx = x + (field as i32 - 2) * 232;
                    text(
                        hdc,
                        f,
                        fx,
                        y,
                        label,
                        Style::Small,
                        if enabled { INK_SOFT } else { MUTED },
                    );
                    let rect = Rect {
                        left: fx,
                        top: y + 15,
                        right: fx + 216,
                        bottom: y + 43,
                    };
                    self.setup_field(
                        hdc,
                        rect,
                        setup.value(field),
                        enabled && setup.focus == Some(field),
                        enabled,
                    );
                    if enabled {
                        self.hits.add(
                            rect.left,
                            rect.top,
                            rect.right,
                            rect.bottom,
                            Act::SetupFocus(field),
                        );
                    }
                }
                if !setup.message.is_empty() {
                    text(hdc, f, x, y + 56, &setup.message, Style::Small, NEGATIVE);
                }
            }
            _ => {
                text(
                    hdc,
                    f,
                    x,
                    y,
                    "La configurazione è salvata nell'archivio locale. Cifra è pronta.",
                    Style::Body,
                    INK,
                );
                y += 34;
                let rows = [
                    ("Utente", format!("{} {}", setup.name.trim(), setup.surname.trim())),
                    (
                        "Budget",
                        if setup.scope == 1 {
                            "Il mio budget e quello del mio partner".to_string()
                        } else {
                            "Solo il mio budget".to_string()
                        },
                    ),
                    ("Archivio", "I dati non lasciano questo computer.".to_string()),
                ];
                for (index, (label, value)) in rows.iter().enumerate() {
                    let rect = Rect {
                        left: x,
                        top: y + index as i32 * 46,
                        right: x + width.min(560),
                        bottom: y + index as i32 * 46 + 38,
                    };
                    c.round_rect(rect, 8, SURFACE_MUTED, BORDER);
                    text(hdc, f, rect.left + 14, rect.top + 11, label, Style::Label, MUTED);
                    text(hdc, f, rect.left + 120, rect.top + 11, value, Style::Body, INK);
                }
            }
        }

        // Piè di pagina: filetto e pulsanti a destra.
        let footer = sheet.bottom - 58;
        hline(hdc, sheet.left + 26, sheet.right - 26, footer, BORDER);
        let button_y = footer + 16;
        let next_label = match step {
            0 => "Inizio",
            3 => "Fine",
            _ => "Avanti",
        };
        let next_act = if step == 3 { Act::SetupClose } else { Act::SetupNext };
        let next = Rect {
            left: sheet.right - 26 - 110,
            top: button_y,
            right: sheet.right - 26,
            bottom: button_y + 30,
        };
        self.primary_button(hdc, next, next_label, next_act);
        // I pulsanti si incolonnano da destra senza sovrapporsi: prima
        // Indietro (dove la guida lo prevede), poi Chiudi.
        let mut cursor = next.left - 10;
        if step > 0 && step < 3 {
            let back = Rect {
                left: cursor - 100,
                top: button_y,
                right: cursor,
                bottom: button_y + 30,
            };
            self.secondary_button(hdc, back, "Indietro", Act::SetupBack);
            cursor = back.left - 10;
        }
        if step < 3 {
            let close = Rect {
                left: cursor - 100,
                top: button_y,
                right: cursor,
                bottom: button_y + 30,
            };
            self.secondary_button(hdc, close, "Chiudi", Act::SetupClose);
        }
    }

    fn setup_field(&self, hdc: Hdc, rect: Rect, value: &str, focus: bool, enabled: bool) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        c.round_rect(
            rect,
            6,
            if enabled { SURFACE } else { SURFACE_MUTED },
            if focus {
                ACCENT
            } else if enabled {
                BORDER_STRONG
            } else {
                BORDER
            },
        );
        if focus && enabled {
            hline(hdc, rect.left + 1, rect.right - 1, rect.top + 1, ACCENT_SOFT);
        }
        let ink = if enabled { INK } else { MUTED };
        let shown = ellipsis(value, hdc, f, Style::Body, rect.right - rect.left - 18);
        text(hdc, f, rect.left + 9, rect.top + 7, &shown, Style::Body, ink);
        if focus && enabled {
            let caret = rect.left + 9 + measure(hdc, f, Style::Body, &shown).min(rect.right - rect.left - 18);
            fill(
                hdc,
                Rect {
                    left: caret,
                    top: rect.top + 7,
                    right: caret + 1,
                    bottom: rect.top + 21,
                },
                ACCENT,
            );
        }
    }

    fn setup_radio(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, selected: bool, index: usize) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let ring = Rect {
            left: x,
            top: y + 1,
            right: x + 14,
            bottom: y + 15,
        };
        c.round_rect(ring, 7, SURFACE, if selected { ACCENT } else { BORDER_STRONG });
        if selected {
            c.round_rect(
                Rect {
                    left: ring.left + 4,
                    top: ring.top + 4,
                    right: ring.right - 4,
                    bottom: ring.bottom - 4,
                },
                4,
                ACCENT,
                ACCENT,
            );
        }
        text(hdc, f, x + 22, y + 1, label, Style::Body, INK);
        self.hits
            .add(x, y - 3, x + 22 + measure(hdc, f, Style::Body, label), y + 19, Act::SetupScope(index));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_guida_salva_nome_e_ambito_del_budget() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.activate(Act::GuidedSetup);
        assert!(shell.setup_active(), "la guida deve aprirsi");
        shell.activate(Act::SetupNext); // benvenuto -> riepilogo
        shell.activate(Act::SetupNext); // riepilogo -> budget
        shell.activate(Act::SetupFocus(0));
        for ch in "Rick".chars() {
            assert!(shell.setup_char(ch));
        }
        shell.activate(Act::SetupFocus(1));
        for ch in "Stella".chars() {
            assert!(shell.setup_char(ch));
        }
        shell.activate(Act::SetupNext);
        let setup = shell.setup.as_ref().expect("guida aperta");
        assert_eq!(setup.step, 3, "l'ultimo passo e' la chiusura");
        assert_eq!(shell.app.db.setting("setup_name").as_deref(), Some("Rick"));
        assert_eq!(shell.app.db.setting("setup_surname").as_deref(), Some("Stella"));
        assert_eq!(shell.app.db.setting("setup_scope").as_deref(), Some("solo"));
        shell.activate(Act::SetupClose);
        assert!(!shell.setup_active());
    }
}
