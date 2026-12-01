//! fase1a3 — terzo lotto della superficie: Conti e registro.
//!
//! Le 68 firme del lotto 1A.3 usano i motori gia' presenti: i moduli
//! `AccountNew`, `CategoryNew`, `PartyNew`, `Reconcile`, `HoldingEdit`, le
//! tabelle SQLite di conti/categorie/beneficiari/operazioni e i dialoghi
//! originali per modifica, selezione e riconciliazione. Nessun valore viene
//! inventato: i campi vengono riempiti dall'archivio e le conferme scrivono
//! con gli stessi repository usati dalle pagine del guscio.

use super::*;

pub(super) const ACCOUNT_WIZARD_IDS: [i64; 18] = [
    131, 134, 135, 136, 137, 139, 141, 142, 143, 146, 147, 148, 149, 150, 156, 159, 160, 162,
];
pub(super) const CATEGORY_NEW_IDS: [i64; 16] = [
    12373, 12385, 24510, 24530, 24540, 24550, 24560, 24565, 24570, 12252, 12253, 12254, 12255,
    12447, 12448, 25520,
];
pub(super) const CATEGORY_VIEW_IDS: [i64; 4] = [12307, 12478, 21502, 21503];
pub(super) const CATEGORY_EDIT_IDS: [i64; 4] = [2423, 12001, 2426, 12090];
pub(super) const CATEGORY_DELETE_IDS: [i64; 2] = [12184, 12020];
pub(super) const CATEGORY_CHANGE_IDS: [i64; 1] = [12226];
pub(super) const PARTY_VIEW_IDS: [i64; 3] = [12480, 12306, 12022];
pub(super) const PARTY_EDIT_IDS: [i64; 2] = [2422, 12003];
pub(super) const PARTY_NEW_IDS: [i64; 1] = [28004];
pub(super) const RECONCILE_IDS: [i64; 8] = [12033, 12034, 12035, 12073, 12218, 12219, 12093, 12094];
pub(super) const STATEMENT_IDS: [i64; 3] = [32667, 32668, 32672];
pub(super) const SELECTOR_IDS: [i64; 6] = [12313, 12319, 12479, 28006, 12080, 12175];
pub(super) const PENSION_IDS: [i64; 8] = [12357, 12358, 12360, 12361, 12362, 12363, 12364, 12365];
pub(super) const ACCOUNT_EDIT_IDS: [i64; 4] = [12002, 12256, 12147, 12507];
pub(super) const OTHER_IDS: [i64; 1] = [12505];

pub(super) fn handles(id: i64) -> bool {
    ACCOUNT_WIZARD_IDS.contains(&id)
        || CATEGORY_NEW_IDS.contains(&id)
        || CATEGORY_VIEW_IDS.contains(&id)
        || CATEGORY_EDIT_IDS.contains(&id)
        || CATEGORY_DELETE_IDS.contains(&id)
        || CATEGORY_CHANGE_IDS.contains(&id)
        || PARTY_VIEW_IDS.contains(&id)
        || PARTY_EDIT_IDS.contains(&id)
        || PARTY_NEW_IDS.contains(&id)
        || RECONCILE_IDS.contains(&id)
        || STATEMENT_IDS.contains(&id)
        || SELECTOR_IDS.contains(&id)
        || PENSION_IDS.contains(&id)
        || ACCOUNT_EDIT_IDS.contains(&id)
        || OTHER_IDS.contains(&id)
}

impl Shell {
    pub(super) fn open_fase1a3(&mut self, id: i64) -> bool {
        if ACCOUNT_WIZARD_IDS.contains(&id) {
            self.template = None;
            self.open_form(FormKind::AccountNew, 0);
            return true;
        }
        if CATEGORY_NEW_IDS.contains(&id) {
            self.template = None;
            self.open_form(FormKind::CategoryNew, 0);
            return true;
        }
        if PARTY_NEW_IDS.contains(&id) {
            self.template = None;
            self.open_form(FormKind::PartyNew, 0);
            return true;
        }
        if RECONCILE_IDS.contains(&id) {
            self.template = None;
            let target = self
                .account
                .or_else(|| self.app.accounts.first().map(|account| account.id))
                .unwrap_or(0);
            self.open_form(FormKind::Reconcile, target);
            return true;
        }
        if PENSION_IDS.contains(&id) {
            self.template = None;
            self.open_form(FormKind::HoldingEdit, 0);
            return true;
        }
        if OTHER_IDS.contains(&id) {
            self.template = None;
            self.open_form(FormKind::TxNew, 2);
            return true;
        }
        if !self.open_wired_template_id(id) {
            return false;
        }
        self.fase1a3_paint(id);
        true
    }

    fn fase1a3_paint(&mut self, id: i64) {
        let account = self
            .account
            .or_else(|| self.app.accounts.first().map(|account| account.id))
            .and_then(|account_id| {
                self.app
                    .accounts
                    .iter()
                    .find(|account| account.id == account_id)
            })
            .cloned();
        let category = self
            .categories
            .iter()
            .find(|category| category.id == self.cat_selected)
            .or_else(|| self.categories.first())
            .cloned();
        let party = self.parties.first().cloned();
        let account_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .filter(|account| !account.closed)
            .map(|account| account.name.clone())
            .collect();
        let category_names: Vec<String> = self
            .categories
            .iter()
            .map(|category| category.name.clone())
            .collect();
        let party_names: Vec<String> = self
            .parties
            .iter()
            .map(|party| party.name.clone())
            .collect();
        let mut transactions: Vec<String> = self
            .transactions
            .iter()
            .take(40)
            .map(|row| {
                format!(
                    "{} · {} · {}",
                    date_it(row.tx.date),
                    row.tx.payee,
                    money(&self.app, row.tx.amount)
                )
            })
            .collect();
        if transactions.is_empty() {
            transactions = self
                .app
                .db
                .transactions(&crate::model::TxFilter::default())
                .unwrap_or_default()
                .into_iter()
                .take(40)
                .map(|row| {
                    format!(
                        "{} · {} · {}",
                        date_it(row.tx.date),
                        row.tx.payee,
                        money(&self.app, row.tx.amount)
                    )
                })
                .collect();
        }
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Conti: {} · categorie: {} · beneficiari: {} · operazioni: {}. Passo {id}.",
            self.app.accounts.len(),
            self.categories.len(),
            self.parties.len(),
            self.transactions.len()
        ));
        match id {
            12002 | 12256 => {
                if let Some(account) = &account {
                    dialog.set_value_by_id(16651, account.name.clone());
                    dialog.set_value_by_id(17022, account.name.clone());
                    dialog.set_value_by_id(17023, account.phonetic.clone());
                    dialog.set_checked_by_id(16184, account.kind == AccountKind::Bank);
                    dialog.set_checked_by_id(16185, account.kind == AccountKind::CreditCard);
                    dialog.set_checked_by_id(
                        16186,
                        matches!(account.kind, AccountKind::Cash | AccountKind::Asset),
                    );
                    dialog.set_checked_by_id(16187, account.kind == AccountKind::Asset);
                    dialog.set_checked_by_id(16188, account.kind == AccountKind::Loan);
                }
            }
            12147 => {
                if let Some(account) = self
                    .app
                    .accounts
                    .iter()
                    .find(|account| account.kind == AccountKind::Cash)
                {
                    dialog.set_value_by_id(16190, amount_text(account.opening_balance));
                    dialog.set_value_by_id(16752, account.name.clone());
                }
            }
            12507 => {
                if let Some(account) = &account {
                    dialog.set_value_by_id(
                        1345,
                        format!(
                            "Conto «{}» — valuta attuale {}.",
                            account.name, account.currency
                        ),
                    );
                }
            }
            2423 | 12001 | 2426 | 12090 => {
                if let Some(category) = &category {
                    dialog.set_value_by_id(16647, category.name.clone());
                    if matches!(id, 2423 | 12001) {
                        dialog.set_value_by_id(17025, category.name.clone());
                        dialog.set_value_by_id(17026, String::new());
                        dialog.set_checked_by_id(
                            16167,
                            category.kind == crate::model::CategoryKind::Expense,
                        );
                        dialog.set_checked_by_id(
                            16168,
                            category.kind == crate::model::CategoryKind::Income,
                        );
                    } else {
                        dialog.set_value_by_id(17026, category.name.clone());
                        dialog.set_value_by_id(17027, String::new());
                    }
                }
            }
            12184 | 12020 => {
                if let Some(category) = &category {
                    dialog.set_value_by_id(16343, format!("Categoria: {}", category.name));
                    dialog.set_value_by_id(16166, category.name.clone());
                }
            }
            12226 => {
                dialog.set_list_rows(2803, &category_names);
            }
            12307 | 12478 => {
                dialog.set_list_rows(1007, &category_names);
            }
            21502 | 21503 => {
                dialog.set_value_by_id(
                    3167,
                    format!(
                        "Categorie in archivio: {}. Assegnare una categoria all'operazione?",
                        category_names.len()
                    ),
                );
            }
            12480 | 12306 => {
                dialog.set_list_rows(1003, &party_names);
                dialog.set_value_by_id(
                    16174,
                    party
                        .as_ref()
                        .map(|party| party.name.clone())
                        .unwrap_or_default(),
                );
            }
            12022 => {
                dialog.set_list_rows(16173, &party_names);
                if let Some(party) = &party {
                    dialog.set_value_by_id(16174, party.name.clone());
                    dialog.set_value_by_id(16212, party.tax_code.clone());
                    dialog.set_value_by_id(16213, party.email.clone());
                }
            }
            2422 | 12003 => {
                if let Some(party) = &party {
                    dialog.set_value_by_id(16174, party.name.clone());
                    dialog.set_value_by_id(17027, party.name.clone());
                    dialog.set_value_by_id(17028, String::new());
                }
            }
            12313 | 12319 | 12479 => {
                dialog.set_list_rows(1003, &account_names);
            }
            28006 => {
                dialog.set_list_rows(3202, &account_names);
            }
            12080 => {
                dialog.set_list_rows(16182, &account_names);
            }
            12175 => {
                let investment_names: Vec<String> = self
                    .app
                    .accounts
                    .iter()
                    .filter(|account| account.kind == AccountKind::Investment)
                    .map(|account| account.name.clone())
                    .collect();
                dialog.set_list_rows(16751, &investment_names);
            }
            32667 | 32672 => {
                dialog.set_list_rows(1385, &transactions);
            }
            32668 => {
                dialog.set_value_by_id(
                    16282,
                    format!(
                        "Registro conti allineato: {} operazioni lette dall'archivio.",
                        transactions.len()
                    ),
                );
            }
            _ => {}
        }
    }

    pub(super) fn fase1a3_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        match id {
            12002 | 12256 => self.fase1a3_save_account(),
            12147 => self.fase1a3_save_cash_opening(),
            12507 => self.fase1a3_convert_account(),
            2423 | 12001 | 2426 | 12090 => self.fase1a3_save_category(),
            12184 | 12020 => self.fase1a3_delete_category(),
            12226 => self.fase1a3_change_category(),
            2422 | 12003 => self.fase1a3_save_party(),
            12307 | 12478 | 21502 | 21503 | 12480 | 12306 | 12022 | 12313 | 12319 | 12479
            | 28006 | 12080 | 12175 | 32667 | 32668 | 32672 => {
                self.fase1a3_close("Finestra chiusa; elenco letto dall'archivio.")
            }
            _ => false,
        }
    }

    pub(super) fn fase1a3_back(&mut self, _id: i64) -> bool {
        self.fase1a3_close("Procedura del lotto 1A.3 annullata.")
    }

    pub(super) fn fase1a3_button(&mut self, index: usize) -> Option<bool> {
        let (id, control) = {
            let dialog = self.template.as_ref()?;
            (dialog.template_id(), dialog.control_id(index)?)
        };
        if !handles(id) {
            return None;
        }
        match (id, control) {
            (12002 | 12256, 16184 | 16185 | 16186 | 16187 | 16188) => {
                if let Some(dialog) = self.template.as_mut() {
                    for button in [16184, 16185, 16186, 16187, 16188] {
                        dialog.set_checked_by_id(button, button == control);
                    }
                }
                Some(true)
            }
            (2423 | 12001, 16167 | 16168) => {
                if let Some(dialog) = self.template.as_mut() {
                    dialog.set_checked_by_id(16167, control == 16167);
                    dialog.set_checked_by_id(16168, control == 16168);
                }
                Some(true)
            }
            (12507, 1346 | 1347) => Some(true),
            (21502 | 21503, 1 | 2) => Some(self.fase1a3_close("Richiesta categoria chiusa.")),
            _ => None,
        }
    }

    fn fase1a3_close(&mut self, message: &str) -> bool {
        self.template = None;
        self.status = message.into();
        true
    }

    fn fase1a3_save_account(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        let Some(mut account) = self
            .account
            .or_else(|| self.app.accounts.first().map(|account| account.id))
            .and_then(|account_id| self.app.db.account(account_id).ok().flatten())
        else {
            return self.fase1a3_close("Nessun conto in archivio da modificare.");
        };
        let dialog = self.template.as_ref().expect("template conto");
        let name = dialog.value_by_id(17022).trim().to_string();
        if name.is_empty() {
            self.status = "Il nome del conto e' obbligatorio.".into();
            return true;
        }
        account.name = name;
        account.phonetic = dialog.value_by_id(17023).trim().to_string();
        account.kind = if dialog.checked_by_id(16184) {
            AccountKind::Bank
        } else if dialog.checked_by_id(16185) {
            AccountKind::CreditCard
        } else if dialog.checked_by_id(16188) {
            AccountKind::Loan
        } else if dialog.checked_by_id(16187) {
            AccountKind::Asset
        } else {
            AccountKind::Cash
        };
        if let Err(error) = self.app.db.save_account(&mut account) {
            self.status = format!("Conto non salvato: {error}");
            return true;
        }
        self.app.reload();
        self.reload();
        self.fase1a3_close(&format!(
            "Conto «{}» aggiornato ({}).",
            account.name,
            if id == 12256 {
                "modifica completa"
            } else {
                "modifica"
            }
        ))
    }

    fn fase1a3_save_cash_opening(&mut self) -> bool {
        let Some(text) = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(16190))
        else {
            return false;
        };
        let Some(amount) = crate::money::parse_amount(&text) else {
            self.status = "Saldo iniziale del conto cassa non valido.".into();
            return true;
        };
        let Some(mut account) = self
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Cash)
            .cloned()
        else {
            return self.fase1a3_close("Nessun conto cassa in archivio.");
        };
        account.opening_balance = amount;
        if let Err(error) = self.app.db.save_account(&mut account) {
            self.status = format!("Saldo iniziale non salvato: {error}");
            return true;
        }
        self.app.reload();
        self.reload();
        self.fase1a3_close(&format!(
            "Saldo iniziale del conto cassa: {}.",
            money(&self.app, amount)
        ))
    }

    fn fase1a3_convert_account(&mut self) -> bool {
        let Some(mut account) = self
            .account
            .or_else(|| self.app.accounts.first().map(|account| account.id))
            .and_then(|account_id| self.app.db.account(account_id).ok().flatten())
        else {
            return self.fase1a3_close("Nessun conto da convertire.");
        };
        account.currency = "EUR".into();
        if let Err(error) = self.app.db.save_account(&mut account) {
            self.status = format!("Conversione non salvata: {error}");
            return true;
        }
        self.app.reload();
        self.reload();
        self.fase1a3_close(&format!("Conto «{}» convertito in EUR.", account.name))
    }

    fn fase1a3_save_category(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        let Some(mut category) = self
            .categories
            .iter()
            .find(|category| category.id == self.cat_selected)
            .or_else(|| self.categories.first())
            .cloned()
        else {
            return self.fase1a3_close("Nessuna categoria in archivio da modificare.");
        };
        let dialog = self.template.as_ref().expect("template categoria");
        let name = if matches!(id, 2423 | 12001) {
            dialog.value_by_id(17025)
        } else {
            dialog.value_by_id(17026)
        }
        .trim()
        .to_string();
        if name.is_empty() {
            self.status = "Il nome della categoria e' obbligatorio.".into();
            return true;
        }
        category.name = name;
        if matches!(id, 2423 | 12001) {
            if dialog.checked_by_id(16168) {
                category.kind = crate::model::CategoryKind::Income;
            } else if dialog.checked_by_id(16167) {
                category.kind = crate::model::CategoryKind::Expense;
            }
        }
        if let Err(error) = self.app.db.save_category(&mut category) {
            self.status = format!("Categoria non salvata: {error}");
            return true;
        }
        self.cat_selected = category.id;
        self.categories = self.app.db.categories().unwrap_or_default();
        self.app.categories = self.categories.clone();
        self.fase1a3_close(&format!("Categoria «{}» aggiornata.", category.name))
    }

    fn fase1a3_delete_category(&mut self) -> bool {
        let Some(category) = self
            .categories
            .iter()
            .find(|category| category.id == self.cat_selected)
            .or_else(|| self.categories.first())
            .cloned()
        else {
            return self.fase1a3_close("Nessuna categoria da eliminare.");
        };
        if let Err(error) = self.app.db.delete_category(category.id) {
            self.status = format!("Categoria non eliminata: {error}");
            return true;
        }
        self.categories = self.app.db.categories().unwrap_or_default();
        self.app.categories = self.categories.clone();
        self.fase1a3_close(&format!("Categoria «{}» eliminata.", category.name))
    }

    fn fase1a3_change_category(&mut self) -> bool {
        let category = self
            .categories
            .iter()
            .find(|category| category.id == self.cat_selected)
            .or_else(|| self.categories.first())
            .cloned();
        let Some(category) = category else {
            return self.fase1a3_close("Nessuna categoria scelta.");
        };
        let transaction_id = self
            .tx_selected_id
            .or_else(|| self.transactions.first().map(|row| row.tx.id))
            .or_else(|| {
                self.app
                    .db
                    .transactions(&crate::model::TxFilter::default())
                    .ok()
                    .and_then(|rows| rows.first().map(|row| row.tx.id))
            });
        let Some(transaction_id) = transaction_id else {
            return self.fase1a3_close("Nessuna operazione da ricategorizzare.");
        };
        let Some(mut transaction) = self.app.db.transaction(transaction_id).ok().flatten() else {
            return self.fase1a3_close("Operazione non trovata.");
        };
        transaction.category_id = Some(category.id);
        if let Err(error) = self.app.db.save_transaction(&mut transaction) {
            self.status = format!("Categoria dell'operazione non salvata: {error}");
            return true;
        }
        self.reload();
        self.fase1a3_close(&format!(
            "Operazione ricategorizzata come «{}».",
            category.name
        ))
    }

    fn fase1a3_save_party(&mut self) -> bool {
        let Some(mut party) = self.parties.first().cloned() else {
            return self.fase1a3_close("Nessun beneficiario in archivio da rinominare.");
        };
        let name = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(17027).trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            self.status = "Il nuovo nome del beneficiario e' obbligatorio.".into();
            return true;
        }
        party.name = name;
        if let Err(error) = self.app.db.save_party(&mut party) {
            self.status = format!("Beneficiario non salvato: {error}");
            return true;
        }
        self.parties = self.app.db.parties().unwrap_or_default();
        self.fase1a3_close(&format!("Beneficiario rinominato: «{}».", party.name))
    }
}

fn amount_text(value: Money) -> String {
    format!("{:.2}", value.units()).replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn lotto_1a3_ha_un_percorso_per_ogni_firma() {
        let ids: Vec<i64> = ACCOUNT_WIZARD_IDS
            .into_iter()
            .chain(CATEGORY_NEW_IDS)
            .chain(CATEGORY_VIEW_IDS)
            .chain(CATEGORY_EDIT_IDS)
            .chain(CATEGORY_DELETE_IDS)
            .chain(CATEGORY_CHANGE_IDS)
            .chain(PARTY_VIEW_IDS)
            .chain(PARTY_EDIT_IDS)
            .chain(PARTY_NEW_IDS)
            .chain(RECONCILE_IDS)
            .chain(STATEMENT_IDS)
            .chain(SELECTOR_IDS)
            .chain(PENSION_IDS)
            .chain(ACCOUNT_EDIT_IDS)
            .chain(OTHER_IDS)
            .collect();
        for id in &ids {
            assert!(
                crate::ui::dialogs_data::template(*id).is_some(),
                "template {id}"
            );
            assert!(handles(*id));
        }
        assert_eq!(ids.len(), 81);
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        let ids: Vec<i64> = ACCOUNT_WIZARD_IDS
            .into_iter()
            .chain(CATEGORY_NEW_IDS)
            .chain(CATEGORY_VIEW_IDS)
            .chain(CATEGORY_EDIT_IDS)
            .chain(CATEGORY_DELETE_IDS)
            .chain(CATEGORY_CHANGE_IDS)
            .chain(PARTY_VIEW_IDS)
            .chain(PARTY_EDIT_IDS)
            .chain(PARTY_NEW_IDS)
            .chain(RECONCILE_IDS)
            .chain(STATEMENT_IDS)
            .chain(SELECTOR_IDS)
            .chain(PENSION_IDS)
            .chain(ACCOUNT_EDIT_IDS)
            .chain(OTHER_IDS)
            .collect();
        for id in ids {
            assert!(shell.open_fase1a3(id), "apertura {id}");
            let open = shell
                .template
                .as_ref()
                .map(|dialog| dialog.template_id() == id)
                .unwrap_or(false)
                || shell.form_kind().is_some();
            assert!(open, "nessun percorso per {id}");
        }
    }

    #[test]
    fn la_modifica_conto_scrive_nome_e_fonetico() {
        let mut shell = shell();
        shell.account = shell.app.accounts.first().map(|account| account.id);
        assert!(shell.open_fase1a3(12256));
        shell
            .template
            .as_mut()
            .expect("template conto")
            .set_value_by_id(17022, "Conto 1A.3");
        shell
            .template
            .as_mut()
            .expect("template conto")
            .set_value_by_id(17023, "conto uno a tre");
        assert!(shell.fase1a3_confirm());
        let selected = shell.account.expect("conto scelto");
        let saved = shell
            .app
            .accounts
            .iter()
            .find(|account| account.id == selected)
            .expect("conto");
        assert_eq!(saved.name, "Conto 1A.3");
        assert_eq!(saved.phonetic, "conto uno a tre");
    }

    #[test]
    fn la_rinomina_beneficiario_scrive_nel_database() {
        let mut shell = shell();
        let mut party = Party::new("Cliente originale 1A.3");
        shell.app.db.save_party(&mut party).expect("beneficiario");
        shell.parties = shell.app.db.parties().unwrap_or_default();
        let old = shell.parties.first().cloned().expect("beneficiario");
        assert!(shell.open_fase1a3(2422));
        shell
            .template
            .as_mut()
            .expect("template beneficiario")
            .set_value_by_id(17027, "Cliente 1A.3");
        assert!(shell.fase1a3_confirm());
        let saved = shell.app.db.parties().unwrap_or_default();
        assert!(saved
            .iter()
            .any(|party| party.id == old.id && party.name == "Cliente 1A.3"));
    }
}
