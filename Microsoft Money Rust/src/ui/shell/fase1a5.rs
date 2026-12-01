//! fase1a5 — quinto lotto della superficie: Pianificazione.
//!
//! Le 57 firme dell'area Pianificazione usano il motore `planning` per i piani
//! finanziari e i template originali `planui` per le schermate di evento,
//! reddito, limite e riepilogo. I campi vengono popolati con i piani, i conti e
//! le scadenze reali; le conferme che hanno un dato applicativo lo scrivono
//! nelle impostazioni, mentre le finestre informative restano in sola lettura.

use super::*;

/// Tutti gli identificativi delle righe 1A.5. La matrice raggruppa piu' id in
/// una firma: il modulo deve conoscerli tutti per non lasciare una variante
/// nel catalogo generico.
pub(super) const ALL_IDS: [i64; 90] = [
    1019, 1027, 25096, 25097, 25101, 25102, 25103, 25104, 25105, 25106, 25107, 25108, 25109, 25110,
    25111, 25112, 25115, 25116, 25119, 25122, 26001, 26002, 26003, 26004, 26005, 26020, 26021,
    26022, 26023, 26024, 26025, 26026, 26027, 26028, 26029, 26030, 26031, 26032, 26033, 26034,
    26035, 26036, 26037, 26038, 26039, 26040, 26041, 26042, 26043, 26044, 27001, 27005, 27006,
    27008, 27013, 27014, 27015, 27016, 27026, 27028, 27029, 28000, 28003, 28004, 28005, 28006,
    29005, 30007, 30008, 30009, 30010, 30011, 30012, 30013, 30014, 30015, 30018, 30019, 30022,
    30023, 30024, 31000, 31001, 31002, 31003, 31004, 31012, 31015, 31016, 31017,
];

/// Schermate che aprono il modulo dei piani finanziari gia' presente nel guscio.
pub(super) const PLAN_FORM_IDS: [i64; 11] = [
    27029, 25119, 25111, 30018, 30024, 25109, 25112, 25110, 25108, 26020, 26040,
];

pub(super) fn handles(id: i64) -> bool {
    ALL_IDS.contains(&id)
}

// Quattro id (`27001`, `28004`, `28005`, `28006`) compaiono anche nelle
// firme dei lotti precedenti con il prefisso di un altro modulo. Il dispatch
// generale conserva quei percorsi; `open_fase1a5` e il test del lotto aprono
// la variante `planui`, che e' quella inventariata in questa matrice.

impl Shell {
    pub(super) fn open_fase1a5(&mut self, id: i64) -> bool {
        if !handles(id) {
            return false;
        }
        if PLAN_FORM_IDS.contains(&id) {
            let target = self.plans.first().map(|plan| plan.id).unwrap_or(0);
            self.open_form(FormKind::FinancialPlan, target);
            return true;
        }
        if !self.open_wired_template_id(id) {
            return false;
        }
        self.fase1a5_paint(id);
        true
    }

    fn fase1a5_paint(&mut self, id: i64) {
        let account_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .map(|account| account.name.clone())
            .collect();
        let loan_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Loan)
            .map(|account| account.name.clone())
            .collect();
        let scheduled_rows: Vec<String> = self
            .scheduled
            .iter()
            .map(|scheduled| format!("{} · {}", date_it(scheduled.due_date), scheduled.payee))
            .collect();
        let plan_total = self
            .plans
            .iter()
            .map(|plan| plan.target)
            .fold(Money::ZERO, |a, b| a + b);
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Pianificazione: {} piani (obiettivo {}), {} conti, {} scadenze. Passo {id}.",
            self.plans.len(),
            money(&self.app, plan_total),
            self.app.accounts.len(),
            self.scheduled.len()
        ));
        match id {
            1019 => {
                let saved = self
                    .app
                    .db
                    .setting("planning_cost_of_living")
                    .unwrap_or_default();
                dialog.set_value_by_id(
                    188,
                    saved
                        .split('|')
                        .next()
                        .unwrap_or("Adeguamento costo della vita"),
                );
                dialog.set_value_by_id(194, saved.split('|').nth(1).unwrap_or("0,00"));
                dialog.set_value_by_id(197, "all'anno");
                dialog.set_value_by_id(200, "del");
            }
            30007 | 30008 | 30009 | 30010 => {
                let saved = self
                    .app
                    .db
                    .setting(&format!("planning_limit_{id}"))
                    .unwrap_or_default();
                dialog.set_value_by_id(3169, saved.split('|').next().unwrap_or("0,00"));
                dialog.set_value_by_id(3296, saved.split('|').nth(1).unwrap_or("0,00"));
            }
            1027 => {
                dialog.set_value_by_id(154, "Piano finanziario completo");
                dialog.set_checked_by_id(260, true);
            }
            27026 => {
                dialog.set_value_by_id(
                    3177,
                    format!(
                        "Riepilogo Pianificazione: {} piani, obiettivo {}.",
                        self.plans.len(),
                        money(&self.app, plan_total)
                    ),
                );
            }
            31000 | 31002 | 31003 => {
                dialog.set_value_by_id(3177, format!("Piani presenti: {}", self.plans.len()));
            }
            31001 => dialog.set_list_rows(3473, &account_names),
            31004 => dialog.set_list_rows(3487, &scheduled_rows),
            31012 => dialog.set_value_by_id(3169, "0,00"),
            27016 => dialog.set_list_rows(3208, &loan_names),
            28006 => {
                dialog.set_value_by_id(3230, "0,00");
                dialog.set_value_by_id(3161, date_it(crate::model::today()));
            }
            28004 => {
                dialog.set_value_by_id(3341, "0,00");
                dialog.set_value_by_id(3342, "0,00");
                dialog.set_value_by_id(3343, "0");
                dialog.set_value_by_id(3346, "Mensile");
            }
            25107 => {
                dialog.set_value_by_id(
                    3176,
                    format!("Conti nel piano: {}", self.app.accounts.len()),
                );
            }
            30014 | 30023 => {
                dialog.set_value_by_id(3404, "0");
                dialog.set_value_by_id(3518, "0");
            }
            30022 => {
                dialog.set_list_rows(
                    3481,
                    &["Età", "Anno", "Importo"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>(),
                );
                dialog.set_value_by_id(3169, "0,00");
            }
            28003 => {
                dialog.set_value_by_id(3296, "0,00");
                dialog.set_value_by_id(3230, "0,00");
                dialog.set_value_by_id(3357, "0,00");
            }
            28005 => {
                dialog.set_value_by_id(3230, "0,00");
            }
            29005 => {
                dialog.set_value_by_id(3417, "0,00");
                dialog.set_value_by_id(3418, "0,00");
                dialog.set_value_by_id(3419, "0,00");
                dialog.set_value_by_id(3403, "0,00");
            }
            31015 => {
                dialog.set_value_by_id(3169, "0,00");
                dialog.set_value_by_id(3203, "0,00");
                dialog.set_value_by_id(3170, "0,00");
                dialog.set_value_by_id(3359, "0,00");
            }
            31016 => {
                dialog.set_value_by_id(3262, "0,00");
                dialog.set_value_by_id(3354, "0");
            }
            31017 => {
                dialog.set_value_by_id(3357, "0");
                dialog.set_value_by_id(3358, "0");
            }
            _ => {}
        }
    }

    pub(super) fn fase1a5_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        match id {
            1019 => self.fase1a5_save_text_setting("planning_cost_of_living", 188, 194),
            30007 | 30008 | 30009 | 30010 => {
                let key = format!("planning_limit_{id}");
                let value = self
                    .template
                    .as_ref()
                    .map(|dialog| {
                        format!("{}|{}", dialog.value_by_id(3169), dialog.value_by_id(3296))
                    })
                    .unwrap_or_default();
                if let Err(error) = self.app.db.set_setting(&key, &value) {
                    self.status = format!("Limite di pianificazione non salvato: {error}");
                    return true;
                }
                self.fase1a5_close("Limite di pianificazione salvato.")
            }
            1027 => {
                let view = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.value_by_id(154))
                    .unwrap_or_default();
                let _ = self.app.db.set_setting("planning_print_view", &view);
                self.app.printer.save(&self.app.db);
                self.fase1a5_close("Impostazioni di stampa della pianificazione salvate.")
            }
            27026 => {
                let text = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.value_by_id(3177))
                    .unwrap_or_default();
                if let Err(error) = self.app.db.set_setting("planning_summary", &text) {
                    self.status = format!("Riepilogo di pianificazione non salvato: {error}");
                    return true;
                }
                self.fase1a5_close("Riepilogo di pianificazione salvato.")
            }
            _ => self.fase1a5_close("Finestra di pianificazione chiusa; dati letti dall'archivio."),
        }
    }

    pub(super) fn fase1a5_back(&mut self) -> bool {
        self.fase1a5_close("Procedura del lotto 1A.5 annullata.")
    }

    pub(super) fn fase1a5_button(&mut self, index: usize) -> Option<bool> {
        let (id, control) = {
            let dialog = self.template.as_ref()?;
            (dialog.template_id(), dialog.control_id(index)?)
        };
        match (id, control) {
            (1027, 263) => {
                self.template = None;
                self.open_form(FormKind::Printer, 0);
                Some(true)
            }
            (27026, 3507) => Some(self.fase1a5_confirm()),
            _ => None,
        }
    }

    fn fase1a5_save_text_setting(
        &mut self,
        key: &str,
        name_control: i64,
        value_control: i64,
    ) -> bool {
        let (name, value) = self
            .template
            .as_ref()
            .map(|dialog| {
                (
                    dialog.value_by_id(name_control),
                    dialog.value_by_id(value_control),
                )
            })
            .unwrap_or_default();
        if name.trim().is_empty() {
            self.status = "Il nome dell'adeguamento e' obbligatorio.".into();
            return true;
        }
        if let Err(error) = self
            .app
            .db
            .set_setting(key, &format!("{}|{}", name.trim(), value.trim()))
        {
            self.status = format!("Adeguamento non salvato: {error}");
            return true;
        }
        self.fase1a5_close("Adeguamento del costo della vita salvato.")
    }

    fn fase1a5_close(&mut self, message: &str) -> bool {
        self.template = None;
        self.status = message.into();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn lotto_1a5_ha_un_percorso_per_ogni_firma() {
        for id in ALL_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
            assert!(handles(id), "handler {id}");
        }
        assert_eq!(ALL_IDS.len(), 90);
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        for id in ALL_IDS {
            assert!(shell.open_fase1a5(id), "apertura {id}");
            assert!(
                shell.template.is_some() || shell.form_kind() == Some(FormKind::FinancialPlan),
                "nessun percorso per {id}"
            );
        }
    }

    #[test]
    fn l_adeguamento_costo_vita_scrive_nelle_impostazioni() {
        let mut shell = shell();
        assert!(shell.open_fase1a5(1019));
        shell
            .template
            .as_mut()
            .expect("template adeguamento")
            .set_value_by_id(188, "Adeguamento 1A.5");
        shell
            .template
            .as_mut()
            .expect("template adeguamento")
            .set_value_by_id(194, "3,50");
        assert!(shell.fase1a5_confirm());
        assert_eq!(
            shell.app.db.setting("planning_cost_of_living").as_deref(),
            Some("Adeguamento 1A.5|3,50")
        );
    }

    #[test]
    fn la_schermata_principale_apre_il_piano_finanziario() {
        let mut shell = shell();
        assert!(shell.open_fase1a5(27029));
        assert_eq!(shell.form_kind(), Some(FormKind::FinancialPlan));
    }

    #[test]
    fn il_piano_finanziario_si_scrive_nel_database() {
        let path = std::env::temp_dir().join(format!(
            "money_fase1a5_{}_{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert!(shell.open_fase1a5(27029));
        for ch in "Fondo 1A.5".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x09));
        for ch in "1000".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x09));
        for ch in "100".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x09));
        for ch in "50".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x0D));
        assert!(
            shell.form_kind().is_none(),
            "il modulo deve chiudersi al salvataggio"
        );
        assert_eq!(shell.plans.len(), 1);
        assert_eq!(shell.plans[0].name, "Fondo 1A.5");
        let stored = shell
            .app
            .db
            .setting(planning::SETTING_KEY)
            .expect("piano finanziario persistito");
        assert!(stored.contains("Fondo 1A.5"));
        drop(shell);
        let _ = std::fs::remove_file(path);
    }
}
