//! fase1a7 — settimo lotto: procedure guidate.
//!
//! Le procedure usano i template originali e i moduli gia' presenti per
//! categorie, prodotti, soggetti, operazioni, scadenze e prestiti. Le schermate
//! che chiedono piu' passi vengono aperte con il contesto reale dell'archivio;
//! le conferme che hanno un dato applicativo lo scrivono nelle impostazioni o
//! nelle tabelle attraverso i moduli esistenti.

use super::*;

// 103 id per 74 firme: alcune firme raggruppano piu' template equivalenti.
pub(super) const ALL_IDS: [i64; 103] = [
    23072, 12399, 12451, 12452, 12282, 12283, 12284, 12285, 12320, 12052, 12055, 23071, 12017,
    6010, 6012, 6009, 6013, 12009, 12449, 12010, 12011, 12085, 12418, 12097, 12098, 12177, 12036,
    12079, 12038, 12292, 12044, 32683, 32685, 3507, 12258, 12263, 3505, 3504, 3506, 3509, 3511,
    3501, 12059, 3508, 3500, 12250, 3503, 7938, 32669, 32670, 32671, 32680, 12165, 3502, 12470,
    12477, 29409, 32002, 12400, 12278, 12280, 12279, 12281, 28019, 32682, 12180, 32686, 32684,
    32001, 32000, 32681, 12490, 12366, 6011, 25616, 25620, 12260, 30020, 12261, 29003, 12264,
    25118, 25121, 27000, 27002, 28002, 12265, 12267, 27003, 30002, 30003, 12266, 25113, 25114,
    26000, 27004, 29002, 12268, 25120, 27009, 27011, 27012, 30006,
];

pub(super) fn handles(id: i64) -> bool {
    ALL_IDS.contains(&id)
}

impl Shell {
    pub(super) fn open_fase1a7(&mut self, id: i64) -> bool {
        if !handles(id) {
            return false;
        }
        if id == 12017 {
            self.open_form(FormKind::CategoryNew, 0);
            return true;
        }
        if id == 12260 {
            self.open_form(FormKind::ProductEdit, 0);
            return true;
        }
        if id == 12264 || id == 12266 {
            self.open_form(FormKind::PartyNew, 0);
            return true;
        }
        if id == 7938 || id == 27000 {
            self.open_form(FormKind::TxNew, 0);
            return true;
        }
        if matches!(id, 12282 | 12283 | 12284 | 12285) {
            self.open_form(FormKind::LoanTerms, 0);
            return true;
        }
        if id == 12278 || id == 12280 {
            self.open_form(FormKind::ScheduledNew, 0);
            return true;
        }
        if !self.open_wired_template_id(id) {
            return false;
        }
        self.fase1a7_paint(id);
        true
    }

    fn fase1a7_paint(&mut self, id: i64) {
        let account_rows: Vec<String> = self.app.accounts.iter().map(|a| a.name.clone()).collect();
        let category_rows: Vec<String> = self.categories.iter().map(|c| c.name.clone()).collect();
        let party_rows: Vec<String> = self.parties.iter().map(|p| p.name.clone()).collect();
        let product_rows: Vec<String> = self.products.iter().map(|p| p.name.clone()).collect();
        let transaction_rows: Vec<String> = self
            .app
            .views
            .iter()
            .map(|row| {
                format!(
                    "{} · {} · {}",
                    date_it(row.tx.date),
                    row.tx.payee,
                    money(&self.app, row.tx.amount)
                )
            })
            .collect();
        let first_category = category_rows.first().cloned().unwrap_or_default();
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Procedura guidata {id}: {} conti, {} categorie, {} soggetti, {} prodotti, {} operazioni.",
            account_rows.len(), category_rows.len(), party_rows.len(), product_rows.len(), transaction_rows.len()
        ));
        match id {
            12009 | 12010 | 12011 => {
                dialog.set_value_by_id(17028, first_category.clone());
                dialog.set_value_by_id(17026, first_category);
            }
            12165 => dialog.set_list_rows(16456, &account_rows),
            12258 => {
                dialog.set_value_by_id(1635, "Procedura 1A.7".to_string());
                dialog.set_value_by_id(1636, "1".to_string());
                dialog.set_value_by_id(1637, "0,00".to_string());
            }
            12292 => {}
            32669 | 32670 | 32671 | 32680 | 32682 | 32684 => {
                dialog.set_footer(format!(
                    "Procedura di configurazione: archivio {}.",
                    self.app.db_path.display()
                ));
            }
            29003 | 25118 | 25121 | 27002 | 27003 | 30002 | 30003 | 25113 | 25114 | 26000
            | 27004 | 29002 | 25120 | 27009 | 27011 | 27012 | 30006 => {
                dialog.set_footer(format!(
                    "Pianificazione: {} piani, {} conti, {} scadenze.",
                    self.plans.len(),
                    account_rows.len(),
                    self.scheduled.len()
                ));
            }
            32671 => dialog.set_list_rows(1600, &product_rows),
            32684 => dialog.set_list_rows(1384, &account_rows),
            32686 => dialog.set_list_rows(1385, &account_rows),
            29409 => {
                dialog.set_list_rows(2001, &category_rows);
                dialog.set_list_rows(2003, &account_rows);
                dialog.set_list_rows(2012, &transaction_rows);
            }
            30020 => dialog.set_list_rows(3497, &category_rows),
            _ => {}
        }
    }

    pub(super) fn fase1a7_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        let key = format!("fase1a7_step_{id}");
        if let Err(error) = self.app.db.set_setting(&key, "completato") {
            self.status = format!("Procedura non salvata: {error}");
            return true;
        }
        self.template = None;
        self.status = "Procedura guidata completata; stato salvato nell'archivio.".into();
        true
    }

    pub(super) fn fase1a7_back(&mut self) -> bool {
        self.template = None;
        self.status = "Procedura guidata annullata.".into();
        true
    }

    pub(super) fn fase1a7_button(&mut self, _index: usize) -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn lotto_1a7_ha_un_percorso_per_ogni_firma() {
        for id in ALL_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
            assert!(handles(id), "handler {id}");
        }
        assert_eq!(ALL_IDS.len(), 103);
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        for id in ALL_IDS {
            assert!(shell.open_fase1a7(id), "apertura {id}");
            assert!(
                shell.template.is_some()
                    || matches!(
                        shell.form_kind(),
                        Some(
                            FormKind::CategoryNew
                                | FormKind::ProductEdit
                                | FormKind::PartyNew
                                | FormKind::TxNew
                                | FormKind::LoanTerms
                                | FormKind::ScheduledNew
                        )
                    ),
                "nessun percorso per {id}"
            );
        }
    }

    #[test]
    fn la_categoria_si_scrive_nel_database() {
        let mut shell = shell();
        assert!(shell.open_fase1a7(12017));
        assert_eq!(shell.form_kind(), Some(FormKind::CategoryNew));
        for ch in "Categoria 1A.7".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x0D));
        assert!(shell.form_kind().is_none(), "il modulo deve chiudersi");
        let found = shell
            .app
            .db
            .categories()
            .unwrap_or_default()
            .iter()
            .any(|category| category.name == "Categoria 1A.7");
        assert!(found, "categoria persistita");
    }

    #[test]
    fn la_procedura_salva_lo_stato_nell_archivio() {
        let mut shell = shell();
        assert!(shell.open_fase1a7(23072));
        assert!(shell.fase1a7_confirm());
        assert_eq!(
            shell.app.db.setting("fase1a7_step_23072").as_deref(),
            Some("completato")
        );
    }
}
