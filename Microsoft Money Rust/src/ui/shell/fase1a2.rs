//! fase1a2 — secondo lotto della superficie: Scadenze e budget + Fatturazione.
//!
//! Le 26 firme del lotto 1A.2 non restano nel catalogo con la conferma spenta.
//! Scadenze, budget, fatture e certificati usano i template originali e i
//! motori gia' presenti: `ScheduledNew`, `BudgetEdit`, `AutoBudget`, `TradeNew`,
//! le fatture SQLite e i titoli/condizioni del portafoglio. Il gate della fase
//! 1A e' il percorso cablato e la compilazione; i test headless qui sotto
//! attraversano i percorsi principali con dati veri.

use super::*;
use crate::engine::invoices::signed_totals;

pub(super) const FATTURAZIONE_IDS: [i64; 3] = [12312, 28021, 12152];
pub(super) const SCADENZE_IDS: [i64; 25] = [
    12374, 12127, 29712, 12115, 24013, 24015, 24014, 21501, 27001, 24003, 12148, 24250, 24251,
    24253, 24252, 24254, 24255, 12100, 12133, 12496, 12392, 12393, 12394, 12117, 12157,
];

pub(super) fn handles(id: i64) -> bool {
    FATTURAZIONE_IDS.contains(&id) || SCADENZE_IDS.contains(&id)
}

impl Shell {
    /// Apre una firma del lotto 1A.2. I percorsi che hanno gia' un modulo
    /// nativo (budget automatico, deposito, riscatto CD) passano direttamente
    /// al modulo; gli altri aprono il template originale e lo popolano con i
    /// dati dell'archivio.
    pub(super) fn open_fase1a2(&mut self, id: i64) -> bool {
        match id {
            12115 => {
                self.template = None;
                self.open_form(FormKind::AutoBudget, 0);
                return true;
            }
            27001 => {
                self.template = None;
                self.open_form(FormKind::TxNew, 1);
                return true;
            }
            12157 => {
                self.template = None;
                self.open_form(FormKind::TradeNew, 0);
                return true;
            }
            _ => {}
        }
        if !self.open_wired_template_id(id) {
            return false;
        }
        self.fase1a2_paint(id);
        true
    }

    fn fase1a2_paint(&mut self, id: i64) {
        let first_scheduled = self.scheduled.first().cloned();
        let invoice = self.fase1a2_invoice();
        let cash = self
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Cash)
            .cloned();
        let cd = self
            .securities
            .iter()
            .find(|security| security.kind.to_lowercase().contains("certificat"))
            .cloned();
        let account_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .filter(|account| !account.closed)
            .map(|account| account.name.clone())
            .collect();
        let account_default = self
            .app
            .accounts
            .iter()
            .position(|account| account.kind == AccountKind::Bank)
            .unwrap_or(0);
        let invoice_party = invoice
            .as_ref()
            .and_then(|invoice| invoice.party_id)
            .and_then(|party_id| self.parties.iter().find(|party| party.id == party_id))
            .map(|party| party.name.clone())
            .unwrap_or_default();
        let invoice_total = invoice
            .as_ref()
            .map(|invoice| signed_totals(invoice).total)
            .unwrap_or(Money::ZERO);
        let invoice_rows: Vec<String> = self
            .invoices
            .iter()
            .map(|invoice| {
                let party = invoice
                    .party_id
                    .and_then(|id| self.parties.iter().find(|party| party.id == id))
                    .map(|party| party.name.clone())
                    .unwrap_or_default();
                format!(
                    "{} · {} · {} · {}",
                    invoice.number,
                    party,
                    date_it(invoice.date),
                    if invoice.paid {
                        "pagata"
                    } else {
                        "da incassare"
                    }
                )
            })
            .collect();
        let cd_name = cd
            .as_ref()
            .map(|security| security.name.clone())
            .unwrap_or_default();
        let cd_symbol = cd
            .as_ref()
            .map(|security| security.symbol.clone())
            .unwrap_or_default();
        let scheduled_name = first_scheduled
            .as_ref()
            .map(|scheduled| scheduled.payee.clone())
            .unwrap_or_else(|| "nessun pagamento ricorrente".into());
        let scheduled_amount = first_scheduled
            .as_ref()
            .map(|scheduled| amount_text(scheduled.amount.abs()))
            .unwrap_or_default();
        let scheduled_date = first_scheduled
            .as_ref()
            .map(|scheduled| date_it(scheduled.due_date))
            .unwrap_or_default();
        let scheduled_recurrence = first_scheduled
            .as_ref()
            .map(|scheduled| scheduled.recurrence.clone())
            .unwrap_or_default();
        let scheduled_notice = first_scheduled
            .as_ref()
            .map(|scheduled| scheduled.notice.to_string())
            .unwrap_or_else(|| "7".into());
        let scheduled_auto = first_scheduled
            .as_ref()
            .map(|scheduled| scheduled.auto)
            .unwrap_or(false);
        let scheduled_remaining = first_scheduled
            .as_ref()
            .and_then(|scheduled| scheduled.remaining)
            .map(|remaining| remaining.to_string())
            .unwrap_or_default();
        let account_number = first_scheduled
            .as_ref()
            .and_then(|scheduled| {
                self.app
                    .accounts
                    .iter()
                    .find(|account| account.id == scheduled.account_id)
            })
            .map(|account| account.number.clone())
            .unwrap_or_default();
        let cash_count = self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Cash && !account.closed)
            .count();
        let upcoming = self.fase1a2_upcoming();

        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Scadenze: {} serie · fatture: {} · conti cassa aperti: {}. Passo {id}.",
            self.scheduled.len(),
            self.invoices.len(),
            cash_count
        ));
        match id {
            12312 => {
                let mut rows = invoice_rows.clone();
                if rows.is_empty() {
                    rows.push("Nessuna fattura registrata.".into());
                }
                dialog.set_list_rows(1061, &rows);
            }
            28021 => {
                if let Some(invoice) = &invoice {
                    dialog.set_value_by_id(2110, invoice_party.clone());
                    dialog.set_value_by_id(2112, date_it(invoice.date));
                    dialog.set_value_by_id(2120, date_it(invoice.due_date));
                    dialog.set_value_by_id(2111, invoice.number.clone());
                    dialog.set_value_by_id(
                        2113,
                        if invoice.paid {
                            "Pagata"
                        } else {
                            "Da incassare"
                        },
                    );
                    dialog.set_value_by_id(2123, amount_text(signed_totals(invoice).vat));
                    dialog.set_value_by_id(2124, amount_text(invoice_total));
                    dialog.set_value_by_id(
                        2125,
                        if invoice.paid {
                            amount_text(invoice_total)
                        } else {
                            amount_text(Money::ZERO)
                        },
                    );
                    dialog.set_value_by_id(
                        2126,
                        if invoice.paid {
                            amount_text(Money::ZERO)
                        } else {
                            amount_text(invoice_total)
                        },
                    );
                    let lines: Vec<String> = invoice
                        .lines
                        .iter()
                        .map(|line| {
                            format!(
                                "{} · {} · {}%",
                                line.description,
                                amount_text(line.taxable()),
                                line.vat_rate
                            )
                        })
                        .collect();
                    dialog.set_list_rows(2119, &lines);
                }
            }
            12152 => {
                if let Some(cash) = &cash {
                    dialog.set_value_by_id(
                        16795,
                        format!(
                            "Conto cassa: {} — saldo {}.",
                            cash.name,
                            money(
                                &self.app,
                                self.app.db.balance(cash.id).unwrap_or(Money::ZERO)
                            )
                        ),
                    );
                }
            }
            12374 => {
                dialog.set_value_by_id(16619, scheduled_notice);
                dialog.set_value_by_id(
                    65535,
                    format!(
                        "Serie ricorrenti: {}. Avviso su {}.",
                        self.scheduled.len(),
                        scheduled_name
                    ),
                );
            }
            12127 => {
                dialog.set_value_by_id(16716, if let Some(cd) = &cd {
                    format!("Il certificato «{}» ({}) e' in scadenza. Verificare la data di maturita' nel portafoglio.", cd.name, cd.symbol)
                } else {
                    "Nessun certificato di deposito registrato: la scadenza del prodotto non e' presente nell'archivio.".into()
                });
            }
            29712 => {
                dialog.set_value_by_id(
                    1065,
                    format!(
                        "Budget di riferimento: {} · {} categorie.",
                        month_label(&self.budget_month),
                        self.categories.len()
                    ),
                );
                dialog.set_checked_by_id(1066, true);
                dialog.set_checked_by_id(1067, false);
            }
            24013 => {
                dialog.set_value_by_id(
                    65535,
                    format!(
                        "Pagamenti ricorrenti in archivio: {}.",
                        self.scheduled.len()
                    ),
                );
            }
            24014 | 24015 => {
                dialog.set_value_by_id(2505, scheduled_name.clone());
                dialog.set_value_by_id(2506, scheduled_amount.clone());
                dialog.set_value_by_id(2507, scheduled_date.clone());
                dialog.set_value_by_id(2508, scheduled_recurrence.clone());
            }
            21501 => {
                dialog.set_value_by_id(3159, format!("Pagamento elettronico: {}.", scheduled_name));
                dialog.set_value_by_id(3161, scheduled_date.clone());
                dialog.set_value_by_id(
                    3162,
                    if upcoming.is_empty() {
                        "nessuna data"
                    } else {
                        &upcoming
                    },
                );
            }
            24003 => {
                dialog.set_value_by_id(
                    1391,
                    format!(
                        "Eliminare tutte le scadenze di «{}» o solo quella corrente?",
                        scheduled_name
                    ),
                );
            }
            12148 => {
                dialog.set_value_by_id(16643, scheduled_amount);
                dialog.set_value_by_id(16326, scheduled_recurrence);
                dialog.set_value_by_id(16650, scheduled_date.clone());
                dialog.set_value_by_id(16171, upcoming.clone());
                dialog.set_value_by_id(17036, scheduled_remaining);
                dialog.set_value_by_id(16310, upcoming);
                dialog.set_checked_by_id(105, scheduled_auto);
            }
            24250 => {
                dialog.set_value_by_id(1666, format!("Esistono {} pagamenti elettronici non ancora impostati.\n\nLa procedura guidata consente di impostare i pagamenti elettronici in archivio.", self.scheduled.iter().filter(|s| !s.auto).count()));
            }
            24251 | 24252 | 24253 | 24254 | 24255 => {
                dialog.set_value_by_id(1668, scheduled_date);
                dialog.set_value_by_id(1669, scheduled_name);
                dialog.set_value_by_id(1670, scheduled_amount);
                dialog.set_value_by_id(1671, account_number);
                if id == 24254 {
                    dialog
                        .set_value_by_id(1691, account_names.first().cloned().unwrap_or_default());
                }
                if id == 24255 && self.scheduled.is_empty() {
                    dialog.set_value_by_id(
                        1672,
                        "Nessun nuovo pagamento elettronico e' stato impostato.",
                    );
                }
            }
            12100 => {
                let loans: Vec<String> = self
                    .app
                    .accounts
                    .iter()
                    .filter(|account| account.kind == AccountKind::Loan)
                    .map(|account| account.name.clone())
                    .collect();
                dialog.set_value_by_id(
                    16282,
                    if loans.is_empty() {
                        "Nessun prestito rateale in archivio.".into()
                    } else {
                        format!("Prestito: {}.", loans.join(", "))
                    },
                );
            }
            12133 | 12496 => {
                dialog.set_value_by_id(17019, cd_name);
                dialog.set_value_by_id(
                    16310,
                    if cd_symbol.is_empty() {
                        String::new()
                    } else {
                        date_it(crate::model::today())
                    },
                );
                dialog.set_value_by_id(16744, "0,00");
                dialog.set_value_by_id(1443, "Italia");
            }
            12117 => {
                dialog.set_value_by_id(17019, cd_name);
                dialog.set_value_by_id(4040, "0,00");
                dialog.set_value_by_id(4041, date_it(crate::model::today()));
                dialog.set_value_by_id(4042, "0,00");
            }
            12392 => {
                if let Some(invoice) = &invoice {
                    self.invoice_selected = invoice.id;
                    dialog.set_value_by_id(1001, invoice_party);
                    dialog.set_value_by_id(1002, amount_text(invoice_total));
                    dialog.set_value_by_id(1003, date_it(crate::model::today()));
                    dialog
                        .set_value_by_id(1004, account_names.first().cloned().unwrap_or_default());
                    dialog.set_value_by_id(1014, amount_text(invoice_total));
                }
            }
            12393 | 12394 => {
                if let Some(invoice) = &invoice {
                    self.invoice_selected = invoice.id;
                    dialog.set_value_by_id(1002, amount_text(invoice_total));
                    dialog.set_value_by_id(1006, invoice.number.clone());
                    dialog.set_value_by_id(1010, invoice_party);
                    dialog.set_value_by_id(
                        1011,
                        format!(
                            "Pagamento della fattura {} del {}",
                            invoice.number,
                            date_it(invoice.date)
                        ),
                    );
                    dialog.set_value_by_id(1016, amount_text(invoice_total));
                    dialog.set_list_rows(1005, &invoice_rows);
                }
            }
            _ => {}
        }
        let _ = account_default;
    }

    fn fase1a2_invoice(&self) -> Option<Invoice> {
        self.invoices
            .iter()
            .find(|invoice| invoice.id == self.invoice_selected)
            .or_else(|| self.invoices.iter().find(|invoice| !invoice.paid))
            .or_else(|| self.invoices.first())
            .cloned()
    }

    fn fase1a2_upcoming(&self) -> String {
        let today = crate::model::today();
        self.scheduled
            .iter()
            .filter(|scheduled| scheduled.due_date >= today)
            .min_by_key(|scheduled| scheduled.due_date)
            .map(|scheduled| date_it(scheduled.due_date))
            .unwrap_or_default()
    }

    pub(super) fn fase1a2_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        match id {
            12312 | 28021 | 12127 | 21501 | 12374 | 12152 | 24003 | 12148 => {
                if id == 12374 {
                    return self.fase1a2_apply_notice();
                }
                if id == 12148 {
                    return self.fase1a2_apply_auto_payment();
                }
                if id == 12152 {
                    return self.fase1a2_close_cash();
                }
                if id == 24003 {
                    return self.fase1a2_delete_scheduled(true);
                }
                self.fase1a2_close("Finestra chiusa; dati letti dall'archivio.")
            }
            29712 => self.fase1a2_open_budget(),
            24013 => self.open_fase1a2(24014),
            24014 | 24015 => {
                self.template = None;
                self.open_form(FormKind::ScheduledNew, 0);
                true
            }
            24250 => self.open_fase1a2(24251),
            24251 => self.open_fase1a2(24252),
            24252 => self.open_fase1a2(24253),
            24253 => self.open_fase1a2(24254),
            24254 => self.open_fase1a2(24255),
            24255 => {
                self.template = None;
                self.open_form(FormKind::ScheduledNew, 0);
                true
            }
            12100 => {
                let loan = self
                    .app
                    .accounts
                    .iter()
                    .find(|account| account.kind == AccountKind::Loan)
                    .map(|account| account.id);
                self.template = None;
                if let Some(loan) = loan {
                    self.open_form(FormKind::LoanTerms, loan);
                    true
                } else {
                    self.status =
                        "Nessun prestito rateale in archivio: aprire prima un prestito.".into();
                    false
                }
            }
            12133 | 12496 | 12117 => self.fase1a2_save_cd(),
            12392 => self.open_fase1a2(12393),
            12393 => self.open_fase1a2(12394),
            12394 => self.fase1a2_pay_invoice(),
            _ => false,
        }
    }

    pub(super) fn fase1a2_back(&mut self, id: i64) -> bool {
        let previous = match id {
            24014 | 24015 => Some(24013),
            12393 => Some(12392),
            12394 => Some(12393),
            24251 => Some(24250),
            24252 => Some(24251),
            24253 => Some(24252),
            24254 => Some(24253),
            24255 => Some(24254),
            _ => None,
        };
        if let Some(previous) = previous {
            return self.open_fase1a2(previous);
        }
        self.fase1a2_close("Procedura del lotto 1A.2 annullata.")
    }

    pub(super) fn fase1a2_button(&mut self, index: usize) -> Option<bool> {
        let (id, control) = {
            let dialog = self.template.as_ref()?;
            (dialog.template_id(), dialog.control_id(index)?)
        };
        if !handles(id) {
            return None;
        }
        match (id, control) {
            (12152, 1) => Some(self.fase1a2_close_cash()),
            (12152, 2) => Some(self.fase1a2_close("Disattivazione del conto cassa annullata.")),
            (24013, 1385 | 1386) => Some(self.open_fase1a2(24015)),
            (24013, 1387) => Some(self.open_fase1a2(24014)),
            (24003, 1) => Some(self.fase1a2_delete_scheduled(true)),
            (24003, 7) => Some(self.fase1a2_delete_scheduled(false)),
            (29712, 1066) => {
                self.budget_month = self.budget_home_month.clone();
                Some(self.fase1a2_open_budget())
            }
            (29712, 1067) => {
                self.budget_month = shift_month(&self.budget_home_month, -1);
                Some(self.fase1a2_open_budget())
            }
            (12127, 16718) => Some(self.open_fase1a2(12133)),
            (24251, 1661 | 1662 | 1663) => Some(self.open_fase1a2(24252)),
            (24253, 1688 | 1689) => Some(self.open_fase1a2(24254)),
            _ => None,
        }
    }

    fn fase1a2_close(&mut self, message: &str) -> bool {
        self.template = None;
        self.status = message.into();
        true
    }

    fn fase1a2_open_budget(&mut self) -> bool {
        self.template = None;
        let category = self
            .categories
            .iter()
            .find(|category| category.kind == crate::model::CategoryKind::Expense)
            .map(|category| category.id)
            .unwrap_or(0);
        self.open_form(FormKind::BudgetEdit, category);
        true
    }

    fn fase1a2_apply_notice(&mut self) -> bool {
        let notice = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(16619))
            .and_then(|text| text.trim().parse::<u32>().ok());
        let weekdays = self
            .template
            .as_ref()
            .map(|dialog| dialog.checked_by_id(16620))
            .unwrap_or(false);
        let Some(mut scheduled) = self.scheduled.first().cloned() else {
            return self.fase1a2_close("Nessuna scadenza in archivio: impostazione non salvata.");
        };
        if let Some(notice) = notice {
            scheduled.notice = notice.min(365);
        }
        if let Err(error) = self.app.db.save_scheduled(&mut scheduled) {
            self.status = format!("Avviso di scadenza non salvato: {error}");
            return true;
        }
        let _ = self
            .app
            .db
            .set_setting("schedule_notice_workdays", if weekdays { "1" } else { "0" });
        self.scheduled = self.app.db.scheduled().unwrap_or_default();
        self.fase1a2_close(&format!(
            "Avviso di scadenza: {} giorni per «{}». Giorni lavorativi: {}.",
            scheduled.notice,
            scheduled.payee,
            if weekdays { "sì" } else { "no" }
        ))
    }

    fn fase1a2_apply_auto_payment(&mut self) -> bool {
        let remaining = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(17036))
            .and_then(|text| text.trim().parse::<u32>().ok());
        // 105 e' il pulsante «Imposta pagamenti automatici»: la finestra
        // originale non ha una casella da leggere, quindi la conferma attiva
        // il pagamento automatico.
        let auto = true;
        let Some(mut scheduled) = self.scheduled.first().cloned() else {
            return self.fase1a2_close(
                "Nessun pagamento ricorrente in archivio: impostazione non salvata.",
            );
        };
        scheduled.auto = auto;
        if let Some(remaining) = remaining {
            scheduled.remaining = Some(remaining);
        }
        if let Err(error) = self.app.db.save_scheduled(&mut scheduled) {
            self.status = format!("Pagamento automatico non salvato: {error}");
            return true;
        }
        self.scheduled = self.app.db.scheduled().unwrap_or_default();
        self.fase1a2_close(&format!(
            "Pagamento automatico {} per «{}».",
            if auto { "attivo" } else { "disattivato" },
            scheduled.payee
        ))
    }

    fn fase1a2_delete_scheduled(&mut self, all: bool) -> bool {
        let Some(mut scheduled) = self.scheduled.first().cloned() else {
            return self.fase1a2_close("Nessun pagamento ricorrente da eliminare.");
        };
        let name = scheduled.payee.clone();
        let result = if all {
            self.app.db.delete_scheduled(scheduled.id)
        } else if scheduled.advance() {
            self.app.db.save_scheduled(&mut scheduled).map(|_| ())
        } else {
            self.app.db.delete_scheduled(scheduled.id)
        };
        if let Err(error) = result {
            self.status = format!("Pagamento ricorrente non eliminato: {error}");
            return true;
        }
        self.scheduled = self.app.db.scheduled().unwrap_or_default();
        self.fase1a2_close(&format!(
            "Pagamento ricorrente «{}»: {}.",
            name,
            if all {
                "tutte le scadenze eliminate"
            } else {
                "scadenza corrente eliminata"
            }
        ))
    }

    fn fase1a2_close_cash(&mut self) -> bool {
        let Some(mut cash) = self
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Cash && !account.closed)
            .cloned()
        else {
            return self.fase1a2_close("Nessun conto cassa aperto da disattivare.");
        };
        let name = cash.name.clone();
        cash.closed = true;
        if let Err(error) = self.app.db.save_account(&mut cash) {
            self.status = format!("Conto cassa non disattivato: {error}");
            return true;
        }
        self.app.reload();
        self.reload();
        self.fase1a2_close(&format!("Conto cassa «{name}» disattivato."))
    }

    fn fase1a2_save_cd(&mut self) -> bool {
        let dialog = self.template.as_ref();
        let name = dialog
            .map(|dialog| dialog.value_by_id(17019).trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            self.status = "Il nome del certificato di deposito e' obbligatorio.".into();
            return true;
        }
        let maturity = dialog
            .map(|dialog| {
                if dialog.template_id() == 12117 {
                    dialog.value_by_id(4041)
                } else {
                    dialog.value_by_id(16310)
                }
                .trim()
                .to_string()
            })
            .unwrap_or_default();
        let rate = dialog
            .map(|dialog| {
                if dialog.template_id() == 12117 {
                    dialog.value_by_id(4042)
                } else {
                    dialog.value_by_id(16744)
                }
                .trim()
                .to_string()
            })
            .unwrap_or_default();
        let tax_exempt = dialog
            .map(|dialog| dialog.checked_by_id(16743))
            .unwrap_or(false);
        let country = dialog
            .map(|dialog| dialog.value_by_id(1443).trim().to_string())
            .unwrap_or_default();
        let symbol = unique_cd_symbol(&self.securities);
        let mut security = Security {
            id: 0,
            symbol: symbol.clone(),
            name: name.clone(),
            kind: "Certificato di deposito".into(),
            price: Price::ZERO,
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        };
        if let Err(error) = self.app.db.save_security(&mut security) {
            self.status = format!("Certificato non salvato: {error}");
            return true;
        }
        let details = serde_json::json!({
            "certificate_of_deposit": true,
            "maturity": maturity,
            "rate": rate,
            "country": country,
            "tax_exempt": tax_exempt,
        });
        if let Err(error) = self
            .app
            .db
            .save_security_details(security.id, &details.to_string())
        {
            self.status = format!("Dettagli del certificato non salvati: {error}");
            return true;
        }
        self.template = None;
        self.app.reload();
        self.securities = self.app.securities.clone();
        self.holdings = self.app.holdings.clone();
        self.status = format!(
            "Certificato di deposito «{name}» salvato ({symbol}, maturita' {}).",
            if maturity.is_empty() {
                "da definire"
            } else {
                &maturity
            }
        );
        true
    }

    fn fase1a2_pay_invoice(&mut self) -> bool {
        let Some(invoice) = self.fase1a2_invoice() else {
            return self.fase1a2_close("Nessuna fattura da incassare.");
        };
        let total = signed_totals(&invoice).total;
        if invoice.paid {
            return self.fase1a2_close(&format!(
                "La fattura {} risulta gia' pagata.",
                invoice.number
            ));
        }
        let account = self
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Bank && !account.closed)
            .or_else(|| {
                self.app
                    .accounts
                    .iter()
                    .find(|account| !account.closed && account.kind != AccountKind::Invoice)
            })
            .map(|account| account.id);
        if let Some(account) = account {
            let mut tx = Transaction::new(account, crate::model::today(), total);
            tx.payee = invoice
                .party_id
                .and_then(|id| self.parties.iter().find(|party| party.id == id))
                .map(|party| party.name.clone())
                .unwrap_or_else(|| "Cliente".into());
            tx.memo = format!("Pagamento fattura {}", invoice.number);
            if let Err(error) = self.app.db.save_transaction(&mut tx) {
                self.status = format!("Pagamento non registrato: {error}");
                return true;
            }
        }
        if let Err(error) = self.app.db.set_invoice_paid(invoice.id, true) {
            self.status = format!("Fattura non aggiornata: {error}");
            return true;
        }
        self.app.reload();
        self.invoices = self.app.db.invoices().unwrap_or_default();
        self.reload();
        self.fase1a2_close(&format!(
            "Pagamento ricevuto per la fattura {}: {}.",
            invoice.number,
            money(&self.app, total)
        ))
    }
}

fn amount_text(value: Money) -> String {
    format!("{:.2}", value.units()).replace('.', ",")
}

fn unique_cd_symbol(securities: &[Security]) -> String {
    for index in 1.. {
        let symbol = format!("CD{index}");
        if securities.iter().all(|security| security.symbol != symbol) {
            return symbol;
        }
    }
    "CD".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn lotto_1a2_ha_un_percorso_per_ogni_firma() {
        for id in FATTURAZIONE_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
            assert!(handles(id));
        }
        for id in SCADENZE_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
            assert!(handles(id));
        }
        assert_eq!(FATTURAZIONE_IDS.len() + SCADENZE_IDS.len(), 28);
    }

    #[test]
    fn il_certificato_di_deposito_finisce_nell_archivio() {
        let mut shell = shell();
        assert!(shell.open_fase1a2(12133));
        shell
            .template
            .as_mut()
            .expect("template CD")
            .set_value_by_id(17019, "CD 1A.2");
        shell
            .template
            .as_mut()
            .expect("template CD")
            .set_value_by_id(16310, "31/12/2027");
        shell
            .template
            .as_mut()
            .expect("template CD")
            .set_value_by_id(16744, "3,50");
        assert!(shell.fase1a2_confirm());
        let saved = shell
            .securities
            .iter()
            .find(|security| security.name == "CD 1A.2")
            .expect("certificato salvato");
        assert_eq!(saved.kind, "Certificato di deposito");
        assert!(shell.template.is_none());
    }

    #[test]
    fn il_pagamento_ricevuto_chiude_la_fattura_e_registra_l_incasso() {
        let mut shell = shell();
        let account = shell
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Bank)
            .expect("conto banca")
            .id;
        let before = shell.app.db.balance(account).unwrap_or(Money::ZERO);
        let mut invoice =
            Invoice::new(crate::model::InvoiceKind::Sale, None, crate::model::today());
        invoice.number = "1A.2/001".into();
        invoice.lines.push(crate::model::InvoiceLine::new(
            "Consulenza 1A.2",
            1.0,
            Money::from_units(1_000),
            22.0,
        ));
        shell.app.save_invoice(invoice).expect("fattura");
        shell.invoices = shell.app.db.invoices().unwrap_or_default();
        assert!(shell.open_fase1a2(12392));
        assert!(shell.fase1a2_confirm());
        assert!(shell.fase1a2_confirm());
        assert!(shell.fase1a2_confirm());
        let invoice = shell
            .invoices
            .iter()
            .find(|invoice| invoice.number == "1A.2/001")
            .expect("fattura letta");
        assert!(invoice.paid);
        let after = shell.app.db.balance(account).unwrap_or(Money::ZERO);
        assert_eq!(after, before + signed_totals(invoice).total);
    }

    #[test]
    fn il_pagamento_automatico_scrive_la_scadenza_vera() {
        let mut shell = shell();
        let account = shell
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Bank)
            .expect("conto banca")
            .id;
        let mut scheduled = Scheduled {
            id: 0,
            account_id: account,
            due_date: crate::model::today(),
            amount: -Money::from_units(250),
            payee: "Affitto 1A.2".into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 1,
            anchor_day: 1,
            remaining: Some(12),
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        };
        shell
            .app
            .db
            .save_scheduled(&mut scheduled)
            .expect("scadenza");
        shell.scheduled = shell.app.db.scheduled().unwrap_or_default();
        assert!(shell.open_fase1a2(12148));
        shell
            .template
            .as_mut()
            .expect("template pagamenti")
            .set_value_by_id(17036, "10");
        assert!(shell.fase1a2_confirm());
        let saved = shell
            .scheduled
            .iter()
            .find(|item| item.payee == "Affitto 1A.2")
            .expect("scadenza salvata");
        assert!(saved.auto);
        assert_eq!(saved.remaining, Some(10));
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        for id in FATTURAZIONE_IDS.into_iter().chain(SCADENZE_IDS) {
            assert!(shell.open_fase1a2(id), "apertura {id}");
            let open = shell
                .template
                .as_ref()
                .map(|dialog| dialog.template_id() == id)
                .unwrap_or(false)
                || shell.form_kind().is_some();
            assert!(open, "nessun percorso per {id}");
        }
    }
}
