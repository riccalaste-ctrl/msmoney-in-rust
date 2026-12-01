//! fase1a4 — quarto lotto della superficie: Investimenti.
//!
//! Le 67 firme classificate nell'area Investimenti usano i motori reali gia'
//! presenti: acquisti e vendite (`TradeNew`), posizioni (`HoldingEdit`),
//! titoli (`SecurityNew`), prezzi (`PriceEdit`), operazioni (`TxEdit`),
//! scadenze (`ScheduledNew`/`ScheduledPay`), piani (`FinancialPlan`) e i
//! dialoghi originali per configurazione, selezione e rinomina. Nessun valore
//! viene inventato e nessuna conferma scrive un dato finto.

use super::*;

pub(super) const AGENT_IDS: [i64; 3] = [161, 162, 163];
pub(super) const ACCOUNT_AUTO_IDS: [i64; 1] = [158];
pub(super) const TRADE_IDS: [i64; 1] = [12154];
pub(super) const PENSION_IDS: [i64; 1] = [12359];
pub(super) const DESTINATION_IDS: [i64; 2] = [12075, 12382];
pub(super) const CATEGORY_IDS: [i64; 1] = [12169];
pub(super) const RESET_IDS: [i64; 1] = [22531];
pub(super) const MERGER_IDS: [i64; 6] = [12481, 12482, 12483, 12484, 12485, 12486];
pub(super) const PRINT_IDS: [i64; 1] = [12506];
pub(super) const PAGE_IDS: [i64; 3] = [32691, 12415, 32640];
pub(super) const HOLDING_IDS: [i64; 8] = [29408, 12450, 12501, 12502, 12503, 12504, 12488, 12489];
pub(super) const SECURITY_IDS: [i64; 7] = [12131, 12139, 12494, 12132, 12495, 12497, 12136];
pub(super) const QIF_IDS: [i64; 1] = [9001];
pub(super) const TX_IDS: [i64; 2] = [28005, 12208];
pub(super) const SCHEDULE_IDS: [i64; 3] = [21106, 28001, 28002];
pub(super) const OPTIONS_IDS: [i64; 3] = [12377, 28017, 12492];
pub(super) const PLAN_IDS: [i64; 1] = [12381];
pub(super) const PRICE_IDS: [i64; 1] = [12458];
pub(super) const RENAME_ACCOUNT_IDS: [i64; 2] = [12140, 12141];
pub(super) const RENAME_SECURITY_IDS: [i64; 2] = [2425, 12142];
pub(super) const SELECTOR_IDS: [i64; 7] = [12146, 12074, 12173, 12145, 12174, 12194, 12471];
pub(super) const PROGRESS_IDS: [i64; 2] = [101, 100];

pub(super) fn handles(id: i64) -> bool {
    AGENT_IDS.contains(&id)
        || ACCOUNT_AUTO_IDS.contains(&id)
        || TRADE_IDS.contains(&id)
        || PENSION_IDS.contains(&id)
        || DESTINATION_IDS.contains(&id)
        || CATEGORY_IDS.contains(&id)
        || RESET_IDS.contains(&id)
        || MERGER_IDS.contains(&id)
        || PRINT_IDS.contains(&id)
        || PAGE_IDS.contains(&id)
        || HOLDING_IDS.contains(&id)
        || SECURITY_IDS.contains(&id)
        || QIF_IDS.contains(&id)
        || TX_IDS.contains(&id)
        || SCHEDULE_IDS.contains(&id)
        || OPTIONS_IDS.contains(&id)
        || PLAN_IDS.contains(&id)
        || PRICE_IDS.contains(&id)
        || RENAME_ACCOUNT_IDS.contains(&id)
        || RENAME_SECURITY_IDS.contains(&id)
        || SELECTOR_IDS.contains(&id)
        || PROGRESS_IDS.contains(&id)
}

impl Shell {
    pub(super) fn open_fase1a4(&mut self, id: i64) -> bool {
        if AGENT_IDS.contains(&id) {
            if !self.open_wired_agent_template(id) {
                return false;
            }
            self.fase1a4_paint(id);
            return true;
        }
        if PRINT_IDS.contains(&id) {
            if !self.open_wired_template_id(id) {
                return false;
            }
            self.fase1a4_paint(id);
            return true;
        }
        if PAGE_IDS.contains(&id) {
            self.navigate(if id == 12415 {
                Page::Home
            } else {
                Page::Investments
            });
            return true;
        }
        if id == 9001 {
            if !self.open_wired_template_id(id) {
                return false;
            }
            self.fase1a4_paint(id);
            return true;
        }
        if SCHEDULE_IDS.contains(&id) {
            if id == 21106 {
                let target = self.scheduled.first().map(|s| s.id).unwrap_or(0);
                self.open_form(FormKind::ScheduledNew, target);
                return true;
            }
            if let Some(scheduled) = self.scheduled.first().cloned() {
                self.open_form(FormKind::ScheduledPay, scheduled.id);
                return true;
            }
            if !self.open_wired_template_id(id) {
                return false;
            }
            self.fase1a4_paint(id);
            return true;
        }
        if RENAME_ACCOUNT_IDS.contains(&id)
            || RENAME_SECURITY_IDS.contains(&id)
            || id == 12382
            || SELECTOR_IDS.contains(&id)
            || PROGRESS_IDS.contains(&id)
        {
            if !self.open_wired_template_id(id) {
                return false;
            }
            self.fase1a4_paint(id);
            return true;
        }
        if TRADE_IDS.contains(&id) {
            self.open_form(FormKind::TradeNew, 0);
            return true;
        }
        if ACCOUNT_AUTO_IDS.contains(&id) {
            self.open_form(FormKind::AccountNew, 0);
            return true;
        }
        if PENSION_IDS.contains(&id) || DESTINATION_IDS.contains(&id) {
            self.open_first_holding();
            return true;
        }
        if CATEGORY_IDS.contains(&id) {
            self.open_form(FormKind::CategoryNew, 0);
            return true;
        }
        if RESET_IDS.contains(&id) {
            self.open_form(FormKind::Options, 0);
            return true;
        }
        if MERGER_IDS.contains(&id) || HOLDING_IDS.contains(&id) {
            self.open_first_holding();
            return true;
        }
        if SECURITY_IDS.contains(&id) {
            self.open_form(FormKind::SecurityNew, 0);
            return true;
        }
        if QIF_IDS.contains(&id) {
            return false;
        }
        if TX_IDS.contains(&id) {
            let target = self
                .tx_selected_id
                .or_else(|| self.transactions.first().map(|row| row.tx.id))
                .unwrap_or(0);
            self.open_form(FormKind::TxEdit, target);
            return true;
        }
        if OPTIONS_IDS.contains(&id) {
            if id == 12492 {
                self.open_form(FormKind::PortfolioView, 0);
            } else {
                self.open_form(FormKind::Options, 0);
            }
            return true;
        }
        if PLAN_IDS.contains(&id) {
            let target = self.plans.first().map(|plan| plan.id).unwrap_or(0);
            self.open_form(FormKind::FinancialPlan, target);
            return true;
        }
        if PRICE_IDS.contains(&id) {
            let target = self
                .securities
                .first()
                .map(|security| security.id)
                .unwrap_or(0);
            self.open_form(FormKind::PriceEdit, target);
            return true;
        }
        false
    }

    fn open_wired_agent_template(&mut self, id: i64) -> bool {
        let index = crate::ui::dialogs_data::templates()
            .iter()
            .position(|template| template.module == "mnyagent" && template.id == id);
        match index {
            Some(index) => self.open_wired_template_at(index),
            None => false,
        }
    }

    fn open_first_holding(&mut self) {
        let target = self
            .holdings
            .first()
            .map(|holding| holding.holding.id)
            .unwrap_or(0);
        self.open_form(FormKind::HoldingEdit, target);
    }

    fn fase1a4_paint(&mut self, id: i64) {
        let account = self
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Investment)
            .cloned();
        let security = self.securities.first().cloned();
        let account_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Investment)
            .map(|account| account.name.clone())
            .collect();
        let all_account_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .map(|account| account.name.clone())
            .collect();
        let security_names: Vec<String> = self
            .securities
            .iter()
            .map(|security| format!("{} — {}", security.symbol, security.name))
            .collect();
        let paper = crate::ui::session::PrinterSettings::PAPERS
            .get(
                self.app
                    .printer
                    .paper
                    .min(crate::ui::session::PrinterSettings::PAPERS.len() - 1),
            )
            .map(|(name, _, _)| *name)
            .unwrap_or("A4");
        let recovery = self
            .app
            .db
            .setting("investment_restore_destination")
            .unwrap_or_default();
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Investimenti: {} conti, {} titoli, {} posizioni. Passo {id}.",
            self.app
                .accounts
                .iter()
                .filter(|account| account.kind == AccountKind::Investment)
                .count(),
            self.securities.len(),
            self.holdings.len()
        ));
        match id {
            161 | 162 => {}
            163 => {
                dialog.set_value_by_id(
                    1027,
                    self.app
                        .db
                        .setting("money_express_refresh_minutes")
                        .unwrap_or_else(|| "24".into()),
                );
                dialog.set_value_by_id(
                    1028,
                    self.app
                        .db
                        .setting("money_express_refresh_remainder")
                        .unwrap_or_else(|| "0".into()),
                );
                dialog.set_checked_by_id(1023, true);
                dialog.set_checked_by_id(1024, false);
            }
            12506 => {
                dialog.set_value_by_id(1136, "Microsoft Print to PDF");
                dialog.set_value_by_id(1137, paper.to_string());
                dialog.set_value_by_id(1138, "Vassoio automatico");
                dialog.set_checked_by_id(1056, !self.app.printer.landscape);
                dialog.set_checked_by_id(1057, self.app.printer.landscape);
            }
            12140 | 12141 => {
                if let Some(account) = &account {
                    dialog.set_value_by_id(16752, account.name.clone());
                    dialog.set_value_by_id(17021, account.name.clone());
                    if id == 12141 {
                        dialog.set_value_by_id(1030, account.phonetic.clone());
                    }
                }
            }
            2425 | 12142 => {
                if let Some(security) = &security {
                    dialog.set_value_by_id(16754, security.name.clone());
                    dialog.set_value_by_id(17019, security.name.clone());
                }
            }
            12382 => {
                dialog.set_value_by_id(1005, recovery);
            }
            9001 => {
                dialog.set_checked_by_id(1695, true);
                dialog.set_checked_by_id(1696, false);
            }
            28001 | 28002 => {
                if let Some(scheduled) = self.scheduled.first() {
                    dialog.set_value_by_id(1486, date_it(scheduled.due_date));
                    dialog
                        .set_value_by_id(1485, format!("Scadenza #{} non trasmessa", scheduled.id));
                } else {
                    dialog.set_value_by_id(1485, "Nessuna scadenza in archivio".to_string());
                }
            }
            12146 => dialog.set_list_rows(16773, &security_names),
            12074 => dialog.set_list_rows(16182, &all_account_names),
            12173 => dialog.set_list_rows(16751, &account_names),
            12145 | 12174 => dialog.set_list_rows(16753, &security_names),
            12194 => dialog.set_list_rows(16984, &security_names),
            12471 => {
                let names: Vec<String> = self
                    .categories
                    .iter()
                    .map(|category| category.name.clone())
                    .collect();
                dialog.set_list_rows(1133, &names);
            }
            100 | 101 => {
                dialog.set_value_by_id(
                    1002,
                    format!(
                        "Operazione in corso: {} titoli, {} posizioni.",
                        self.securities.len(),
                        self.holdings.len()
                    ),
                );
            }
            _ => {}
        }
    }

    pub(super) fn fase1a4_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        match id {
            161 | 162 | 163 => self.fase1a4_save_agent(),
            12506 => self.fase1a4_save_printer(),
            12140 | 12141 => self.fase1a4_rename_account(),
            2425 | 12142 => self.fase1a4_rename_security(),
            12382 => self.fase1a4_save_destination(),
            9001 => self.fase1a4_save_qif_method(),
            28001 | 28002 | 12146 | 12074 | 12173 | 12145 | 12174 | 12194 | 12471 | 100 | 101 => {
                self.fase1a4_close("Finestra degli investimenti chiusa; dati letti dall'archivio.")
            }
            _ => false,
        }
    }

    pub(super) fn fase1a4_back(&mut self) -> bool {
        self.fase1a4_close("Procedura del lotto 1A.4 annullata.")
    }

    pub(super) fn fase1a4_button(&mut self, index: usize) -> Option<bool> {
        let (id, control) = {
            let dialog = self.template.as_ref()?;
            (dialog.template_id(), dialog.control_id(index)?)
        };
        match (id, control) {
            (12506, 1025) => {
                self.template = None;
                self.open_form(FormKind::Printer, 0);
                Some(true)
            }
            (28001 | 28002, 2) => Some(self.fase1a4_close("Situazione pagamento chiusa.")),
            _ => None,
        }
    }

    fn fase1a4_close(&mut self, message: &str) -> bool {
        self.template = None;
        self.status = message.into();
        true
    }

    fn fase1a4_save_agent(&mut self) -> bool {
        let id = self
            .template
            .as_ref()
            .map(|dialog| dialog.template_id())
            .unwrap_or(0);
        let (minutes, remainder) = self
            .template
            .as_ref()
            .map(|dialog| (dialog.value_by_id(1027), dialog.value_by_id(1028)))
            .unwrap_or_default();
        let mut error = None;
        if id == 163 {
            if let Err(e) = self
                .app
                .db
                .set_setting("money_express_refresh_minutes", minutes.trim())
            {
                error = Some(e.to_string());
            }
            if error.is_none() {
                if let Err(e) = self
                    .app
                    .db
                    .set_setting("money_express_refresh_remainder", remainder.trim())
                {
                    error = Some(e.to_string());
                }
            }
        }
        if error.is_none() {
            if let Err(e) = self.app.db.set_setting("money_express_configured", "1") {
                error = Some(e.to_string());
            }
        }
        if let Some(error) = error {
            self.status = format!("Configurazione Cifra Express non salvata: {error}");
            return true;
        }
        self.fase1a4_close(if id == 162 {
            "Configurazione Cifra Express aggiornata (password non memorizzata in chiaro)."
        } else {
            "Configurazione Cifra Express aggiornata."
        })
    }

    fn fase1a4_save_printer(&mut self) -> bool {
        let landscape = self
            .template
            .as_ref()
            .map(|dialog| dialog.checked_by_id(1057))
            .unwrap_or(self.app.printer.landscape);
        self.app.printer.landscape = landscape;
        self.app.printer.save(&self.app.db);
        self.fase1a4_close(if landscape {
            "Stampa portafoglio impostata: orizzontale."
        } else {
            "Stampa portafoglio impostata: verticale."
        })
    }

    fn fase1a4_rename_account(&mut self) -> bool {
        let name = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(17021).trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            self.status = "Il nuovo nome del conto investimenti e' obbligatorio.".into();
            return true;
        }
        let phonetic = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(1030).trim().to_string())
            .unwrap_or_default();
        let Some(mut account) = self
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Investment)
            .cloned()
        else {
            return self.fase1a4_close("Nessun conto investimenti da rinominare.");
        };
        account.name = name;
        if !phonetic.is_empty() {
            account.phonetic = phonetic;
        }
        if let Err(error) = self.app.db.save_account(&mut account) {
            self.status = format!("Conto investimenti non salvato: {error}");
            return true;
        }
        self.app.reload();
        self.reload();
        self.fase1a4_close(&format!(
            "Conto investimenti rinominato: «{}».",
            account.name
        ))
    }

    fn fase1a4_rename_security(&mut self) -> bool {
        let name = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(17019).trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            self.status = "Il nuovo nome dell'investimento e' obbligatorio.".into();
            return true;
        }
        let Some(mut security) = self.securities.first().cloned() else {
            return self.fase1a4_close("Nessun investimento da rinominare.");
        };
        security.name = name;
        if let Err(error) = self.app.db.save_security(&mut security) {
            self.status = format!("Investimento non salvato: {error}");
            return true;
        }
        self.app.reload();
        self.securities = self.app.securities.clone();
        self.holdings = self.app.holdings.clone();
        self.fase1a4_close(&format!("Investimento rinominato: «{}».", security.name))
    }

    fn fase1a4_save_destination(&mut self) -> bool {
        let value = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(1005).trim().to_string())
            .unwrap_or_default();
        if let Err(error) = self
            .app
            .db
            .set_setting("investment_restore_destination", &value)
        {
            self.status = format!("Destinazione non salvata: {error}");
            return true;
        }
        self.fase1a4_close(if value.is_empty() {
            "Destinazione investimenti ripristinata."
        } else {
            "Destinazione investimenti salvata."
        })
    }

    fn fase1a4_save_qif_method(&mut self) -> bool {
        let as_statement = self
            .template
            .as_ref()
            .map(|dialog| dialog.checked_by_id(1695))
            .unwrap_or(true);
        let method = if as_statement {
            "estratto_conto"
        } else {
            "conto_nuovo"
        };
        if let Err(error) = self.app.db.set_setting("qif_import_method", method) {
            self.status = format!("Metodo QIF non salvato: {error}");
            return true;
        }
        self.fase1a4_close("Metodo di importazione QIF salvato.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    fn ids() -> Vec<i64> {
        AGENT_IDS
            .into_iter()
            .chain(ACCOUNT_AUTO_IDS)
            .chain(TRADE_IDS)
            .chain(PENSION_IDS)
            .chain(DESTINATION_IDS)
            .chain(CATEGORY_IDS)
            .chain(RESET_IDS)
            .chain(MERGER_IDS)
            .chain(PRINT_IDS)
            .chain(PAGE_IDS)
            .chain(HOLDING_IDS)
            .chain(SECURITY_IDS)
            .chain(QIF_IDS)
            .chain(TX_IDS)
            .chain(SCHEDULE_IDS)
            .chain(OPTIONS_IDS)
            .chain(PLAN_IDS)
            .chain(PRICE_IDS)
            .chain(RENAME_ACCOUNT_IDS)
            .chain(RENAME_SECURITY_IDS)
            .chain(SELECTOR_IDS)
            .chain(PROGRESS_IDS)
            .collect()
    }

    #[test]
    fn lotto_1a4_ha_un_percorso_per_ogni_firma() {
        let ids = ids();
        for id in &ids {
            assert!(
                crate::ui::dialogs_data::template(*id).is_some(),
                "template {id}"
            );
            assert!(handles(*id), "handler {id}");
        }
        assert_eq!(ids.len(), 59);
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        for id in ids() {
            assert!(shell.open_fase1a4(id), "apertura {id}");
            let opened = shell.template.is_some()
                || shell.form_kind().is_some()
                || shell.page == Page::Investments
                || shell.page == Page::Home;
            assert!(opened, "nessun percorso per {id}");
        }
    }

    #[test]
    fn la_rinomina_investimento_scrive_nel_database() {
        let mut shell = shell();
        let old = shell.securities.first().cloned().expect("titolo");
        assert!(shell.open_fase1a4(2425));
        shell
            .template
            .as_mut()
            .expect("template rinomina")
            .set_value_by_id(17019, "Titolo 1A.4");
        assert!(shell.fase1a4_confirm());
        let saved = shell
            .app
            .securities
            .iter()
            .find(|security| security.id == old.id)
            .expect("titolo salvato");
        assert_eq!(saved.name, "Titolo 1A.4");
    }

    #[test]
    fn la_rinomina_conto_investimenti_scrive_nel_database() {
        let mut shell = shell();
        let old = shell
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Investment)
            .cloned()
            .expect("conto investimenti");
        assert!(shell.open_fase1a4(12141));
        shell
            .template
            .as_mut()
            .expect("template rinomina")
            .set_value_by_id(17021, "Conto investimenti 1A.4");
        assert!(shell.fase1a4_confirm());
        let saved = shell
            .app
            .accounts
            .iter()
            .find(|account| account.id == old.id)
            .expect("conto salvato");
        assert_eq!(saved.name, "Conto investimenti 1A.4");
    }
}
