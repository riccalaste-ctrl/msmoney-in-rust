//! security — il wizard «Nuovo titolo» sui template originali.
//!
//! L'originale non ha un unico modulo: parte da 12130 («Nuovo investimento»),
//! sceglie il tipo, poi compila 12134/12497 per le azioni o 12135 e 12137 per
//! le obbligazioni, fino alla classe di attività 12138. Qui la sequenza è la
//! stessa e i valori arrivano dai controlli veri del template, non da campi
//! inventati. Il salvataggio resta quello dell'archivio SQLite.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// 12130: scelta fra azioni, obbligazioni e gli altri tipi.
    Type,
    /// 12134 / 12497: nome, abbreviazione, paese, esenzione.
    Stock,
    /// 12135: nome, fonetico e paese dell'obbligazione.
    Bond,
    /// 12137: cedola, interesse, maturità, riscatto, esenzione.
    BondDetails,
    /// 12138: classe di attività.
    Class,
}

pub(super) struct SecurityWizard {
    pub step: Step,
    pub name: String,
    pub symbol: String,
    pub country: String,
    pub phonetic: String,
    pub tax_exempt: bool,
    pub valuation: String,
    pub coupon: String,
    pub interest: String,
    pub maturity: String,
    pub call_date: String,
    pub asset_class: String,
}

impl SecurityWizard {
    fn new() -> SecurityWizard {
        SecurityWizard {
            step: Step::Type,
            name: String::new(),
            symbol: String::new(),
            country: String::new(),
            phonetic: String::new(),
            tax_exempt: false,
            valuation: String::new(),
            coupon: String::new(),
            interest: String::new(),
            maturity: String::new(),
            call_date: String::new(),
            asset_class: String::new(),
        }
    }
}

impl Shell {
    /// Apre la procedura dalla voce «Registra attività speciale».
    pub(super) fn start_security_wizard(&mut self) -> bool {
        self.security = Some(SecurityWizard::new());
        self.open_wired_template_id(12130)
    }

    /// Legge un campo del template aperto tramite l'id originale del controllo.
    fn security_value(&self, id: i64) -> String {
        self.template
            .as_ref()
            .map(|dialog| dialog.value_by_id(id))
            .unwrap_or_default()
    }

    fn security_checked(&self, id: i64) -> bool {
        self.template
            .as_ref()
            .map(|dialog| dialog.checked_by_id(id))
            .unwrap_or(false)
    }

    fn security_radio(&self) -> String {
        self.template
            .as_ref()
            .and_then(|dialog| dialog.selected_radio_label())
            .unwrap_or_default()
    }

    /// Avanti/Fine del template. Restituisce true se il disegno va rifatto.
    pub(super) fn security_confirm(&mut self) -> bool {
        // La finestra Informazioni non ha una procedura dietro: il suo OK
        // chiude soltanto, come l'originale.
        if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(12000) {
            self.template = None;
            return true;
        }
        let Some(step) = self.security.as_ref().map(|wizard| wizard.step) else {
            return false;
        };
        match step {
            Step::Type => {
                let choice = self.security_radio().to_lowercase();
                if choice.contains("obbligazionari") {
                    if let Some(wizard) = self.security.as_mut() {
                        wizard.step = Step::Bond;
                    }
                    self.open_wired_template_id(12135);
                } else if choice.contains("azionari") {
                    if let Some(wizard) = self.security.as_mut() {
                        wizard.step = Step::Stock;
                    }
                    self.open_wired_template_id(12134);
                } else {
                    self.status = "Scegliere «Titoli azionari» o «Titoli obbligazionari».".into();
                }
                true
            }
            Step::Stock => {
                let name = self.security_value(17019).trim().to_string();
                let abbreviation = self.security_value(16158).trim().to_uppercase();
                let country = self.security_value(1443).trim().to_string();
                let tax_exempt = self.security_checked(16743);
                if name.is_empty() {
                    self.status = "Il nome del titolo è obbligatorio.".into();
                    return true;
                }
                if let Some(wizard) = self.security.as_mut() {
                    wizard.name = name;
                    wizard.symbol = abbreviation;
                    wizard.country = country;
                    wizard.tax_exempt = tax_exempt;
                }
                self.security_save("Azione", 12134)
            }
            Step::Bond => {
                let name = self.security_value(17019).trim().to_string();
                let phonetic = self.security_value(1030).trim().to_string();
                let country = self.security_value(1443).trim().to_string();
                if name.is_empty() {
                    self.status = "Il nome del titolo è obbligatorio.".into();
                    return true;
                }
                if let Some(wizard) = self.security.as_mut() {
                    wizard.name = name;
                    wizard.phonetic = phonetic;
                    wizard.country = country;
                    wizard.step = Step::BondDetails;
                }
                self.open_wired_template_id(12137);
                true
            }
            Step::BondDetails => {
                let valuation = self.security_value(1504).trim().to_string();
                let coupon = self.security_value(16744).trim().to_string();
                let interest = self.security_value(1448).trim().to_string();
                let maturity = self.security_value(16310).trim().to_string();
                let call_date = self.security_value(1503).trim().to_string();
                let tax_exempt = self.security_checked(16743);
                if let Some(wizard) = self.security.as_mut() {
                    wizard.valuation = valuation;
                    wizard.coupon = coupon;
                    wizard.interest = interest;
                    wizard.maturity = maturity;
                    wizard.call_date = call_date;
                    wizard.tax_exempt = tax_exempt;
                    wizard.step = Step::Class;
                }
                self.open_wired_template_id(12138);
                true
            }
            Step::Class => {
                let asset_class = self.security_value(1527).trim().to_string();
                if let Some(wizard) = self.security.as_mut() {
                    wizard.asset_class = asset_class;
                }
                self.security_save("Obbligazione", 12138)
            }
        }
    }

    /// Indietro del template. Non lascia mai uno stato senza finestra.
    pub(super) fn security_back(&mut self) -> bool {
        let Some(step) = self.security.as_ref().map(|wizard| wizard.step) else {
            return false;
        };
        let next = match step {
            Step::Type => {
                self.security = None;
                self.template = None;
                self.status = "Procedura annullata.".into();
                return true;
            }
            Step::Stock | Step::Bond => Step::Type,
            Step::BondDetails => Step::Bond,
            Step::Class => Step::BondDetails,
        };
        if let Some(wizard) = self.security.as_mut() {
            wizard.step = next;
        }
        let id = match next {
            Step::Type => 12130,
            Step::Bond => 12135,
            Step::BondDetails => 12137,
            Step::Class => 12138,
            Step::Stock => 12134,
        };
        self.open_wired_template_id(id);
        true
    }

    /// Scrive il titolo nell'archivio. Il simbolo è obbligatorio nello schema:
    /// se l'utente non lo scrive, si ricava dal nome e si rende univoco.
    fn security_save(&mut self, kind: &str, template_id: i64) -> bool {
        let Some(wizard) = self.security.take() else {
            return false;
        };
        let symbol = unique_symbol(&self.securities, &wizard.symbol, &wizard.name);
        let details = serde_json::json!({
            "template": template_id,
            "name": wizard.name,
            "symbol": wizard.symbol,
            "country": wizard.country,
            "phonetic": wizard.phonetic,
            "tax_exempt": wizard.tax_exempt,
            "valuation": wizard.valuation,
            "coupon": wizard.coupon,
            "interest": wizard.interest,
            "maturity": wizard.maturity,
            "call_date": wizard.call_date,
            "asset_class": wizard.asset_class,
        });
        let mut security = Security {
            id: 0,
            symbol: symbol.clone(),
            name: if wizard.name.trim().is_empty() {
                symbol.clone()
            } else {
                wizard.name.clone()
            },
            kind: kind.to_string(),
            price: Price::ZERO,
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        };
        if let Err(error) = self.app.db.save_security(&mut security) {
            self.security = Some(wizard);
            self.status = format!("Titolo non salvato: {error}");
            return true;
        }
        let _ = self
            .app
            .db
            .save_security_details(security.id, &details.to_string());
        self.template = None;
        self.app.reload();
        self.securities = self.app.securities.clone();
        self.holdings = self.app.holdings.clone();
        self.status = format!("Titolo {symbol} aggiunto");
        true
    }
}

/// Simbolo univoco: abbreviazione originale, altrimenti iniziali del nome.
fn unique_symbol(securities: &[Security], abbreviation: &str, name: &str) -> String {
    let mut base: String = abbreviation
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    if base.is_empty() {
        base = name
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric())
            .take(10)
            .collect::<String>()
            .to_uppercase();
    }
    if base.is_empty() {
        base = "TITOLO".into();
    }
    base.truncate(12);
    if !securities
        .iter()
        .any(|security| security.symbol.eq_ignore_ascii_case(&base))
    {
        return base;
    }
    for suffix in 2..1000 {
        let candidate = format!("{base}{suffix}");
        if !securities
            .iter()
            .any(|security| security.symbol.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    fn security(symbol: &str) -> Security {
        Security {
            id: 0,
            symbol: symbol.into(),
            name: symbol.into(),
            kind: "Azione".into(),
            price: Price::ZERO,
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        }
    }

    /// Percorso completo: 12130 → 12134 → salvataggio. Non usa la tastiera,
    /// ma legge e scrive gli stessi controlli che il wizard usa a video.
    #[test]
    fn il_wizard_azione_salva_titolo_e_dettagli() {
        let path = temp_db("wizard-azione");
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert!(shell.start_security_wizard());
        let radio = shell
            .template
            .as_ref()
            .and_then(|dialog| dialog.radio_index("azionari"))
            .expect("radio Titoli azionari");
        shell.template.as_mut().unwrap().toggle(radio);
        assert!(shell.security_confirm());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12134)
        );
        let dialog = shell.template.as_mut().unwrap();
        dialog.set_value_by_id(17019, "Titolo di prova 2000");
        dialog.set_value_by_id(16158, "AUDIT2000");
        dialog.set_value_by_id(1443, "Italia");
        dialog.set_checked_by_id(16743, true);
        assert!(shell.security_confirm());
        assert!(shell.template.is_none());
        let security = shell
            .securities
            .iter()
            .find(|security| security.symbol == "AUDIT2000")
            .expect("titolo salvato");
        assert_eq!(security.name, "Titolo di prova 2000");
        assert_eq!(security.kind, "Azione");
        let details = shell
            .app
            .db
            .security_details(security.id)
            .unwrap()
            .expect("dettagli del wizard");
        assert!(details.contains("Italia"), "dettagli: {details}");
        assert!(
            details.contains("\"tax_exempt\":true"),
            "dettagli: {details}"
        );
        drop(shell);

        let app = crate::ui::app::headless_app_at(&path);
        let reopened = app
            .securities
            .iter()
            .find(|security| security.symbol == "AUDIT2000")
            .expect("titolo riletto dopo la riapertura");
        assert_eq!(reopened.kind, "Azione");
        let details = app
            .db
            .security_details(reopened.id)
            .unwrap()
            .expect("dettagli riletti");
        assert!(details.contains("Italia"), "dettagli riletti: {details}");
        remove_db(&path);
    }

    #[test]
    fn il_simbolo_vuoto_si_ricava_dal_nome_e_resta_univoco() {
        let list = vec![security("ENI")];
        assert_eq!(unique_symbol(&list, "", "Eni"), "ENI2");
        assert_eq!(unique_symbol(&list, "eni", "Eni"), "ENI2");
        assert_eq!(unique_symbol(&list, "abc 123", "Alpha"), "ABC123");
    }

    fn temp_db(label: &str) -> std::path::PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "money_security_{label}_{}_{}.db",
            std::process::id(),
            unique
        ))
    }

    fn remove_db(path: &std::path::Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn il_wizard_obbligazione_completa_tutti_i_passi_e_si_riapre() {
        let path = temp_db("wizard-obbligazione");
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert!(shell.start_security_wizard());
        let radio = shell
            .template
            .as_ref()
            .and_then(|dialog| dialog.radio_index("obbligazionari"))
            .expect("radio Titoli obbligazionari");
        shell.template.as_mut().unwrap().toggle(radio);
        assert!(shell.security_confirm());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12135)
        );
        let dialog = shell.template.as_mut().unwrap();
        dialog.set_value_by_id(17019, "Obbligazione test 2000");
        dialog.set_value_by_id(1030, "Obbligazione test");
        dialog.set_value_by_id(1443, "Italia");
        assert!(shell.security_confirm());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12137)
        );
        let dialog = shell.template.as_mut().unwrap();
        dialog.set_value_by_id(1504, "100");
        dialog.set_value_by_id(16744, "5");
        dialog.set_value_by_id(1448, "3");
        dialog.set_value_by_id(16310, "31/12/2030");
        dialog.set_value_by_id(1503, "31/12/2029");
        dialog.set_checked_by_id(16743, true);
        assert!(shell.security_confirm());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12138)
        );
        let dialog = shell.template.as_mut().unwrap();
        dialog.set_value_by_id(1527, "Obbligazioni");
        assert!(shell.security_confirm());
        assert!(shell.template.is_none());
        let security = shell
            .securities
            .iter()
            .find(|security| security.name == "Obbligazione test 2000")
            .expect("obbligazione salvata");
        assert_eq!(security.kind, "Obbligazione");
        let details = shell
            .app
            .db
            .security_details(security.id)
            .unwrap()
            .expect("dettagli dell'obbligazione");
        assert!(details.contains("12138"), "dettagli: {details}");
        assert!(details.contains("Obbligazioni"), "dettagli: {details}");
        drop(shell);

        let app = crate::ui::app::headless_app_at(&path);
        assert!(app
            .securities
            .iter()
            .any(|security| security.name == "Obbligazione test 2000"
                && security.kind == "Obbligazione"));
        remove_db(&path);
    }
}
