//! fase1a — primo lotto della superficie: Portafoglio + Prestiti.
//!
//! Le 51 firme del lotto 1A.1 non restano nel catalogo con la conferma spenta.
//! Il wizard prestito usa i template originali in sequenza e chiude nel motore
//! di ammortamento già usato dalla pagina Prestiti; le finestre di portafoglio
//! leggono i conti e le posizioni veri e scrivono le impostazioni che la pagina
//! usa per ordinamento, raggruppamento e stampa.
//!
//! La fase 1A non esegue collaudo di comportamento: il gate di questo lotto è
//! il percorso cablato e la compilazione.

use super::*;
use crate::money::parse_amount;

/// Finestre del lotto ancora senza un percorso applicativo prima di questo
/// modulo. Gli id già cablati dalle fasi precedenti restano nei loro handler.
pub(super) const PORTFOLIO_IDS: [i64; 18] = [
    12506, 18430, 18431, 18432, 18433, 18436, 18440, 18441, 24500, 25503, 25607, 25611, 25612,
    25613, 25614, 25617, 25618, 25619,
];

pub(super) const LOAN_IDS: [i64; 28] = [
    12323, 12324, 12325, 12326, 12328, 12329, 12332, 12333, 12334, 12335, 12336, 12337, 12338,
    12340, 12341, 12342, 12343, 12344, 12350, 12352, 12354, 12355, 12356, 12367, 12368, 16170,
    16171, 27000,
];

pub(super) fn handles(id: i64) -> bool {
    PORTFOLIO_IDS.contains(&id)
        || LOAN_IDS.contains(&id)
        || fase1a2::handles(id)
        || fase1a3::handles(id)
        || fase1a4::handles(id)
        || fase1a5::handles(id)
        || fase1a6::handles(id)
        || fase1a7::handles(id)
        || fase1a8::handles(id)
        || fase1a10::handles(id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LoanStep {
    Intro,
    Type,
    Name,
    Asset,
    AssetYesNo,
    Mortgage,
    Deductible,
    Method,
    Terms,
    Rate,
    Analysis,
    Summary,
    Category,
    Expenses,
    Schedule,
    Final,
    Modify,
    Refinance,
    AccountType,
    AccountKind,
    RegisterPayments,
    AdjustDates,
    DebitCard,
}

pub(super) struct LoanWizard {
    pub step: LoanStep,
    pub name: String,
    pub phonetic: String,
    pub received: bool,
    pub asset: String,
    pub has_asset: bool,
    pub mortgage: bool,
    pub deductible: bool,
    pub method: loans::LoanMethod,
    pub principal: Money,
    pub principal_input: String,
    pub rate: f64,
    pub months: u32,
    pub start: NaiveDate,
    pub expenses: Money,
    pub interest_category: Option<i64>,
    pub interest_subcategory: Option<i64>,
    pub schedule: bool,
    pub account_kind: String,
}

impl LoanWizard {
    fn new() -> LoanWizard {
        LoanWizard {
            step: LoanStep::Intro,
            name: String::new(),
            phonetic: String::new(),
            received: true,
            asset: String::new(),
            has_asset: false,
            mortgage: false,
            deductible: false,
            method: loans::LoanMethod::French,
            principal: Money::from_units(12_000_000),
            principal_input: money_number(Money::from_units(12_000_000)),
            rate: 6.5,
            months: 120,
            start: crate::model::today(),
            expenses: Money::ZERO,
            interest_category: None,
            interest_subcategory: None,
            schedule: false,
            account_kind: "Personale".into(),
        }
    }
}

impl Shell {
    /// Apre una delle finestre del lotto 1A.1. Restituisce `false` solo se il
    /// template non esiste nel catalogo: una firma del lotto non deve cadere
    /// nel generico «conferma spenta».
    pub(super) fn open_fase1a(&mut self, id: i64) -> bool {
        if fase1a10::handles(id) {
            return self.open_fase1a10(id);
        }
        if fase1a2::handles(id) {
            return self.open_fase1a2(id);
        }
        if fase1a4::handles(id) {
            return self.open_fase1a4(id);
        }
        if fase1a5::handles(id) {
            return self.open_fase1a5(id);
        }
        if fase1a3::handles(id) {
            return self.open_fase1a3(id);
        }
        if fase1a6::handles(id) {
            return self.open_fase1a6(id);
        }
        if PORTFOLIO_IDS.contains(&id) {
            return self.open_portfolio_1a1(id);
        }
        if !LOAN_IDS.contains(&id) {
            if fase1a8::handles(id) {
                return self.open_fase1a8(id);
            }
            if fase1a7::handles(id) {
                return self.open_fase1a7(id);
            }
            return false;
        }
        if self.loan_wizard.is_none() {
            self.loan_wizard = Some(LoanWizard::new());
        }
        let step = match id {
            12324 | 12323 => LoanStep::Intro,
            12325 => LoanStep::Type,
            12326 => LoanStep::Name,
            12352 => LoanStep::Asset,
            12354 => LoanStep::AssetYesNo,
            12355 => LoanStep::Mortgage,
            12356 => LoanStep::Deductible,
            12332 => LoanStep::Method,
            12333 | 12336 | 12337 => LoanStep::Terms,
            12335 => LoanStep::Rate,
            12338 => LoanStep::Analysis,
            12334 => LoanStep::Summary,
            12340 => LoanStep::Category,
            12341 => LoanStep::Expenses,
            12342 => LoanStep::Schedule,
            12343 => LoanStep::Final,
            12344 => LoanStep::Modify,
            12350 => LoanStep::AdjustDates,
            12367 => LoanStep::Refinance,
            16170 => LoanStep::AccountType,
            16171 => LoanStep::AccountKind,
            12328 | 12329 => LoanStep::RegisterPayments,
            27000 => LoanStep::DebitCard,
            _ => LoanStep::Intro,
        };
        if let Some(wizard) = self.loan_wizard.as_mut() {
            wizard.step = step;
        }
        if !self.open_wired_template_id(id) {
            return false;
        }
        self.loan_wizard_paint(id);
        true
    }

    /// Dopo la scelta della categoria la seconda combo mostra solo i figli
    /// della categoria scelta, o resta vuota se non ne ha.
    pub(super) fn after_loan_combo_pick(&mut self) {
        let categories = self.app.db.categories().unwrap_or_default();
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        if dialog.template_id() != 12340 {
            return;
        }
        let parent = dialog.combo_selected_id(13150);
        let parent_label = loan_category_value(&categories, parent);
        dialog.set_value_by_id(13150, parent_label.clone());
        let children = loan_subcategories(&categories, parent);
        let keep = dialog
            .combo_selected_id(13151)
            .filter(|id| children.iter().any(|(_, key)| key == id));
        dialog.set_combo_rows(13151, &children, keep);
        if keep.is_none() {
            dialog.set_value_by_id(13151, String::new());
        }
        dialog.set_notice(if children.is_empty() {
            "La categoria scelta non ha sottocategorie: la scelta è completa.".to_string()
        } else {
            format!("Sottocategorie di «{parent_label}»: {}.", children.len())
        });
    }

    /// Mentre si digita «Altre spese» i totali della pagina si aggiornano
    /// subito, senza aspettare di uscire dal passo.
    pub(super) fn refresh_loan_expenses_preview(&mut self) {
        let Some(dialog) = self.template.as_ref() else {
            return;
        };
        if dialog.template_id() != 12341 {
            return;
        }
        let expenses = parse_amount(&dialog.value_by_id(13168)).unwrap_or(Money::ZERO);
        let Some(wizard) = self.loan_wizard.as_ref() else {
            return;
        };
        let plan = loan_preview(
            wizard.principal,
            wizard.rate,
            wizard.months,
            wizard.method,
            wizard.start,
            expenses,
        );
        let first = plan.first().map(|row| row.payment).unwrap_or(Money::ZERO);
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(13166, money_number(first));
            dialog.set_value_by_id(13170, money_number(first + expenses));
        }
    }

    /// Un clic fuori dall'elenco aperto lo chiude senza scegliere.
    pub(super) fn close_template_combo(&mut self) -> bool {
        self.template
            .as_mut()
            .is_some_and(|dialog| dialog.close_combo())
    }

    /// Avviso nella riga della procedura, senza chiudere il passo.
    fn loan_notice(&mut self, message: impl Into<String>) {
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_notice(message);
        }
    }

    fn open_portfolio_1a1(&mut self, id: i64) -> bool {
        if !self.open_wired_template_id(id) {
            return false;
        }
        let accounts = self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Investment)
            .count();
        let positions = self.holdings.len();
        let total = self
            .app
            .snapshot
            .accounts
            .iter()
            .filter(|summary| summary.account.kind == AccountKind::Investment)
            .map(|summary| summary.balance)
            .fold(Money::ZERO, |a, b| a + b);
        let footer = format!(
            "Portafoglio: {accounts} conti, {positions} posizioni, valore {}.",
            money(&self.app, total)
        );
        let paper = crate::ui::session::PrinterSettings::PAPERS
            .get(
                self.app
                    .printer
                    .paper
                    .min(crate::ui::session::PrinterSettings::PAPERS.len() - 1),
            )
            .map(|(name, _, _)| *name)
            .unwrap_or("A4");
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_footer(footer);
            match id {
                12506 => {
                    dialog.set_value_by_id(1136, "Microsoft Print to PDF");
                    dialog.set_value_by_id(1137, paper.to_string());
                    dialog.set_value_by_id(1138, "Vassoio automatico");
                    dialog.set_checked_by_id(1056, !self.app.printer.landscape);
                    dialog.set_checked_by_id(1057, self.app.printer.landscape);
                }
                25612 => {
                    dialog.set_value_by_id(
                        65535,
                        format!(
                            "Verifica del portafoglio: {accounts} conti, {positions} posizioni, valore {}.",
                            money(&self.app, total)
                        ),
                    );
                }
                25617 | 25618 => {
                    dialog.set_value_by_id(
                        2127,
                        format!("Titoli in archivio: {}", self.securities.len()),
                    );
                }
                25503 | 25607 => {
                    let rows: Vec<String> = self
                        .securities
                        .iter()
                        .map(|security| format!("{} — {}", security.symbol, security.name))
                        .collect();
                    dialog.set_list_rows(2103, &rows);
                    dialog.set_list_rows(2115, &rows);
                    dialog.set_list_rows(2097, &rows);
                }
                18440 => {
                    let names: Vec<String> = self
                        .app
                        .accounts
                        .iter()
                        .filter(|account| account.kind == AccountKind::Investment)
                        .map(|account| account.name.clone())
                        .collect();
                    dialog.set_list_rows(2333, &names);
                }
                18441 | 18430 | 18432 | 18433 | 18436 | 25611 | 25613 | 25614 | 25619 => {
                    // Le pagine informative del portafoglio mostrano i dati
                    // reali nel piè di pagina e nella striscia del titolo.
                    dialog
                        .set_value_by_id(2127, format!("{accounts} conti · {positions} posizioni"));
                    dialog.set_value_by_id(5197, format!("Valore {}", money(&self.app, total)));
                }
                _ => {}
            }
        }
        true
    }

    fn loan_wizard_paint(&mut self, id: i64) {
        let Some(wizard) = self.loan_wizard.as_ref() else {
            return;
        };
        let name = if wizard.name.trim().is_empty() {
            "nuovo prestito".to_string()
        } else {
            wizard.name.clone()
        };
        let base_currency = self.app.db.base_currency();
        let categories = if matches!(id, 12340 | 12334 | 12343) {
            self.app.db.categories().unwrap_or_default()
        } else {
            Vec::new()
        };
        let (category_label, subcategory_label) = if matches!(id, 12334 | 12343) {
            loan_category_labels(
                &categories,
                wizard.interest_category,
                wizard.interest_subcategory,
            )
        } else {
            (String::new(), String::new())
        };
        let footer = format!(
            "Prestito: {name} · {} · {}% · {} rate · passo {}.",
            wizard.method.label(),
            rate_number(wizard.rate),
            wizard.months,
            id
        );
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_footer(footer);
            match id {
                12324 => {
                    dialog.set_value_by_id(13117, "1. Informazioni generali");
                    dialog.set_value_by_id(13119, "2. Calcolo prestito");
                    dialog.set_value_by_id(13121, "3. Gestione pagamenti");
                }
                12325 => {
                    dialog.set_notice("Disponibile solo prestito ricevuto.");
                    dialog.set_checked_by_id(13122, wizard.received);
                    dialog.set_checked_by_id(13124, !wizard.received);
                }
                12326 => {
                    // Il campo resta vuoto finché il nome non c'è: scrivere lì
                    // «nuovo prestito» faceva sembrare che il nome fosse già
                    // scelto e chi digitava si ritrovava il testo accodato.
                    dialog.set_value_by_id(13125, wizard.name.clone());
                    // Il campo «Fonetico» ha la sua etichetta nel dump, spenta:
                    // senza, restava una casella senza nome sotto il nome.
                    dialog.show_by_id(13152);
                    dialog.set_value_by_id(13415, wizard.phonetic.clone());
                    dialog.set_value_by_id(13416, base_currency.clone());
                    dialog.set_notice("La valuta è quella dell'archivio.");
                    // La seconda combo del dump è una variante senza etichetta:
                    // accanto a «Valuta» sarebbe una casella orfana.
                    dialog.hide_by_id(13126);
                }
                12352 => {
                    dialog.set_value_by_id(13117, "Il collegamento a un'attività non è disponibile. Scegliere Avanti.");
                    dialog.hide_by_id(1076);
                }
                12354 => {
                    dialog.set_value_by_id(13117, "L'associazione a un'attività non è disponibile. Selezionare No.");
                    dialog.set_checked_by_id(1072, wizard.has_asset || !wizard.asset.trim().is_empty());
                    dialog.set_checked_by_id(1073, !wizard.has_asset && wizard.asset.trim().is_empty());
                }
                12355 => {
                    dialog.set_notice("Mutuo non disponibile: selezionare No.");
                    dialog.set_checked_by_id(1072, wizard.mortgage);
                    dialog.set_checked_by_id(1073, !wizard.mortgage);
                }
                12356 => {
                    dialog.set_notice("Detraibilità non disponibile: selezionare No.");
                    dialog.set_checked_by_id(1072, wizard.deductible);
                    dialog.set_checked_by_id(1073, !wizard.deductible);
                }
                12332 => {
                    dialog.set_value_by_id(13134, "Francese (rata costante)");
                    dialog.set_value_by_id(13135, "Italiano (capitale costante)");
                    dialog.set_value_by_id(13136, "Scalare (interessi sul residuo)");
                    dialog.set_checked_by_id(13134, wizard.method == loans::LoanMethod::French);
                    dialog.set_checked_by_id(13135, wizard.method == loans::LoanMethod::Italian);
                    dialog.set_checked_by_id(13136, wizard.method == loans::LoanMethod::Scalar);
                }
                12333 | 12335 | 12336 | 12337 | 12338 => {
                    // I due campi di 12333 sono varianti sovrapposte: si usa
                    // quello dell'importo, senza spostare i controlli.
                    if id == 12333 {
                        dialog.set_value_by_id(13115, "Riepilogo dei termini del prestito");
                        dialog.set_value_by_id(13117, "Importo prestito:");
                        dialog.set_value_by_id(13137, wizard.principal_input.clone());
                        dialog.set_value_by_id(13119, "Inserire l'importo. Tasso e durata sono predefiniti.");
                        dialog.hide_by_id(13143);
                    } else {
                        dialog.set_value_by_id(13137, money_number(wizard.principal));
                        dialog.set_value_by_id(13143, rate_number(wizard.rate));
                        dialog.set_value_by_id(13144, wizard.months.to_string());
                        dialog.set_value_by_id(13146, wizard.months.to_string());
                    }
                    // Il riquadro «Riepilogo risultati» è la stessa sintesi del
                    // passo finale: importo, tasso, durata e rata calcolata.
                    let plan = loan_preview(
                        wizard.principal,
                        wizard.rate,
                        wizard.months,
                        wizard.method,
                        wizard.start,
                        wizard.expenses,
                    );
                    let first = plan.first().map(|row| row.payment).unwrap_or(Money::ZERO);
                    dialog.set_value_by_id(13138, money_number(wizard.principal));
                    dialog.set_value_by_id(13139, rate_number(wizard.rate));
                    dialog.set_value_by_id(13140, wizard.months.to_string());
                    dialog.set_value_by_id(13141, money_number(first));
                }
                12334 | 12343 => {
                    let plan = loan_preview(
                        wizard.principal,
                        wizard.rate,
                        wizard.months,
                        wizard.method,
                        wizard.start,
                        wizard.expenses,
                    );
                    let first = plan.first().map(|row| row.payment).unwrap_or(Money::ZERO);
                    let last = plan.last().map(|row| row.balance).unwrap_or(Money::ZERO);
                    dialog.set_value_by_id(13138, money_number(wizard.principal));
                    dialog.set_value_by_id(13139, rate_number(wizard.rate));
                    dialog.set_value_by_id(13140, wizard.months.to_string());
                    dialog.set_value_by_id(13141, money_number(first));
                    dialog.set_value_by_id(13142, money_number(last));
                    // La riga finale del riquadro non ha testo nel dump: senza
                    // etichetta il saldo sarebbe un numero orfano.
                    dialog.set_value_by_id(13161, "Saldo finale:");
                    dialog.set_value_by_id(13175, "Saldo finale:");
                    dialog.set_value_by_id(13192, money_number(last));
                    // La riga del saldo è spenta nella risorsa del passo: qui
                    // il piano la calcola, quindi va vista come le altre.
                    dialog.show_by_id(13161);
                    dialog.show_by_id(13142);
                    dialog.show_by_id(13175);
                    dialog.show_by_id(13192);
                    dialog.set_value_by_id(13156, name);
                    dialog.set_value_by_id(13160, date_it(wizard.start));
                    dialog.set_value_by_id(13180, wizard.method.label().to_string());
                    dialog.set_value_by_id(13189, "Mensile".to_string());
                    if id == 12343 {
                        // Variante alternativa della stessa riga: senza nasconderla
                        // la soppressione copre importo ed etichetta veri.
                        dialog.hide_by_id(13118);
                        dialog.hide_by_id(13449);
                        dialog.set_value_by_id(13448, "Ricevuto");
                        dialog.set_value_by_id(13196, subcategory_label.clone());
                    }
                    dialog.set_value_by_id(13190, money_number(wizard.principal));
                    dialog.set_value_by_id(13178, rate_number(wizard.rate));
                    dialog.set_value_by_id(13177, wizard.months.to_string());
                    dialog.set_value_by_id(13191, money_number(first));
                    dialog.set_value_by_id(13195, category_label);
                    dialog.set_value_by_id(13197, money_number(wizard.expenses));
                    dialog.set_value_by_id(13198, money_number(first + wizard.expenses));
                    dialog.set_value_by_id(13199, date_it(wizard.start));
                    dialog.set_value_by_id(13200, "Non impostato".to_string());
                }
                12340 => {
                    dialog.set_combo_rows(13150, &loan_category_rows(&categories), wizard.interest_category);
                    dialog.set_value_by_id(
                        13150,
                        loan_category_value(&categories, wizard.interest_category),
                    );
                    let children = loan_subcategories(&categories, wizard.interest_category);
                    dialog.set_combo_rows(13151, &children, wizard.interest_subcategory);
                    dialog.set_value_by_id(
                        13151,
                        loan_category_value(&categories, wizard.interest_subcategory),
                    );
                    // La sottocategoria è spenta nel dump: qui serve, perché è
                    // la seconda metà della scelta.
                    dialog.show_by_id(13151);
                    dialog.set_value_by_id(13152, "Categoria e sottocategoria per gli interessi:");
                    dialog.set_value_by_id(13115, "Scegliere la categoria dall'elenco (si può digitare per cercarla). Se ha sottocategorie, sceglierne una: non sono caselle di testo libero.");
                    dialog.set_value_by_id(13117, "La categoria viene salvata, ma non è attribuita automaticamente alle rate.");
                    dialog.set_notice("Categoria e sottocategoria si scelgono dagli elenchi.");
                }
                12341 => {
                    dialog.set_value_by_id(13115, "Immettere l'importo delle altre spese mensili (assicurazioni o imposte) nel campo qui sotto, oppure lasciarlo vuoto.");
                    dialog.set_value_by_id(13152, "Il totale della rata comprende le altre spese inserite. Scegliere Avanti per continuare.");
                    let plan = loan_preview(
                        wizard.principal,
                        wizard.rate,
                        wizard.months,
                        wizard.method,
                        wizard.start,
                        wizard.expenses,
                    );
                    let first = plan.first().map(|row| row.payment).unwrap_or(Money::ZERO);
                    dialog.set_value_by_id(13166, money_number(first));
                    // Vuoto vuol dire zero: così si può digitare subito senza
                    // cancellare un «0,00» che sembra già un valore scelto.
                    dialog.set_value_by_id(
                        13168,
                        if wizard.expenses.is_zero() {
                            String::new()
                        } else {
                            money_number(wizard.expenses)
                        },
                    );
                    dialog.set_value_by_id(13170, money_number(first + wizard.expenses));
                }
                12342 => {
                    dialog.set_value_by_id(13115, "Il promemoria automatico non è disponibile in questa procedura. Selezionare No per continuare.");
                    dialog.set_checked_by_id(13172, wizard.schedule);
                    dialog.set_checked_by_id(13173, !wizard.schedule);
                    dialog.set_value_by_id(13176, date_it(wizard.start));
                    // «Sì, utilizza il promemoria» e la sua data restano a
                    // schermo perché la finestra è quella originale, ma la
                    // procedura non li supporta: spenti e fuori dal Tab, così
                    // non sembrano scelte praticabili accanto al testo che
                    // dice di scegliere No.
                    dialog.disable_by_id(13172);
                    dialog.disable_by_id(13176);
                    dialog.set_notice("Data fissata all'avvio della procedura.");
                    // La combo del dump non ha etichetta (il segnaposto 13119 non
                    // è risolto): vuota e senza nome è solo una casella orfana.
                    dialog.hide_by_id(13179);
                }
                16170 => {
                    dialog.set_checked_by_id(13417, wizard.account_kind == "Lavoro");
                    dialog.set_checked_by_id(13416, wizard.account_kind == "Personale");
                }
                16171 => {
                    dialog.set_list_rows(
                        13446,
                        &[
                            "Conto prestito".to_string(),
                            "Conto carta di credito".to_string(),
                        ],
                    );
                }
                12328 => {
                    dialog.set_value_by_id(13130, "Registra tutti i pagamenti");
                    dialog.set_value_by_id(13131, "Registra i pagamenti dell'anno in corso");
                }
                12350 => {
                    dialog.set_value_by_id(13132, date_it(wizard.start));
                    dialog.set_value_by_id(1074, "12".to_string());
                }
                12367 | 12368 => {
                    let names: Vec<String> = self
                        .app
                        .accounts
                        .iter()
                        .filter(|account| account.kind == AccountKind::Loan)
                        .map(|account| account.name.clone())
                        .collect();
                    dialog.set_list_rows(1081, &names);
                }
                _ => {}
            }
        }
    }

    pub(super) fn fase1a_confirm(&mut self) -> bool {
        let id = self.template.as_ref().map(|dialog| dialog.template_id());
        let Some(id) = id else {
            return false;
        };
        if fase1a2::handles(id) {
            return self.fase1a2_confirm();
        }
        if fase1a4::handles(id) {
            return self.fase1a4_confirm();
        }
        if fase1a5::handles(id) {
            return self.fase1a5_confirm();
        }
        if fase1a3::handles(id) {
            return self.fase1a3_confirm();
        }
        if fase1a6::handles(id) {
            return self.fase1a6_confirm();
        }
        if fase1a7::handles(id) {
            return self.fase1a7_confirm();
        }
        if fase1a8::handles(id) {
            return self.fase1a8_confirm();
        }
        if PORTFOLIO_IDS.contains(&id) {
            return self.portfolio_1a1_confirm(id);
        }
        if !LOAN_IDS.contains(&id) {
            return false;
        }
        match id {
            12324 | 12323 => self.open_fase1a(12325),
            12325 => {
                let received = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(13122))
                    .unwrap_or(true);
                if !received {
                    self.loan_notice("Disponibile solo prestito ricevuto.");
                    return true;
                }
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.received = received;
                }
                self.open_fase1a(12326)
            }
            12326 => {
                let name = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.value_by_id(13125).trim().to_string())
                    .unwrap_or_default();
                if name.is_empty() {
                    if let Some(dialog) = self.template.as_mut() {
                        dialog.set_notice("Inserire il nome del prestito per continuare.");
                        if let Some(index) = dialog.control_index(13125) {
                            dialog.focus_control(index);
                        }
                    }
                    return true;
                }
                let phonetic = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.value_by_id(13415).trim().to_string())
                    .unwrap_or_default();
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.name = name;
                    wizard.phonetic = phonetic;
                }
                self.open_fase1a(12352)
            }
            12352 => {
                let asset = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.value_by_id(1076).trim().to_string())
                    .unwrap_or_default();
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.asset = asset;
                }
                self.open_fase1a(12354)
            }
            12354 => {
                let has_asset = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(1072))
                    .unwrap_or(false);
                if has_asset {
                    self.loan_notice("Associazione non disponibile: selezionare No.");
                    return true;
                }
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.has_asset = has_asset;
                    if !has_asset {
                        wizard.asset.clear();
                    }
                }
                self.open_fase1a(if has_asset { 12355 } else { 12332 })
            }
            12355 => {
                let mortgage = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(1072))
                    .unwrap_or(false);
                if mortgage {
                    self.loan_notice("Mutuo non disponibile: selezionare No.");
                    return true;
                }
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.mortgage = mortgage;
                }
                self.open_fase1a(12356)
            }
            12356 => {
                let deductible = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(1072))
                    .unwrap_or(false);
                if deductible {
                    self.loan_notice("Detraibilità non disponibile: selezionare No.");
                    return true;
                }
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.deductible = deductible;
                }
                self.open_fase1a(12332)
            }
            12332 => {
                let method = self
                    .template
                    .as_ref()
                    .map(|dialog| {
                        if dialog.checked_by_id(13135) {
                            loans::LoanMethod::Italian
                        } else if dialog.checked_by_id(13136) {
                            loans::LoanMethod::Scalar
                        } else {
                            loans::LoanMethod::French
                        }
                    })
                    .unwrap_or(loans::LoanMethod::French);
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.method = method;
                }
                self.open_fase1a(12333)
            }
            12333 | 12335 | 12336 | 12337 => {
                if id == 12333 {
                    let input = self.template.as_ref().unwrap().value_by_id(13137);
                    if let Some(wizard) = self.loan_wizard.as_mut() {
                        wizard.principal_input = input.clone();
                    }
                    if parse_amount(&input).is_none_or(|value| value.cents() <= 0) {
                        if let Some(dialog) = self.template.as_mut() {
                            dialog.set_notice("Inserire un importo valido maggiore di zero.");
                            if let Some(index) = dialog.control_index(13137) {
                                dialog.focus_control(index);
                            }
                        }
                        return true;
                    }
                }
                let dialog = self.template.as_ref();
                let principal = dialog
                    .map(|dialog| dialog.value_by_id(13137))
                    .and_then(|value| parse_amount(&value))
                    .filter(|value| value.cents() > 0);
                let rate = dialog
                    .map(|dialog| dialog.value_by_id(13143))
                    .and_then(|value| parse_decimal(&value));
                let months = dialog
                    .map(|dialog| dialog.value_by_id(13144))
                    .and_then(|value| value.trim().parse::<u32>().ok())
                    .filter(|value| *value > 0);
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    if let Some(value) = principal {
                        wizard.principal = value;
                    }
                    if let Some(value) = rate {
                        wizard.rate = value;
                    }
                    if let Some(value) = months {
                        wizard.months = value;
                    }
                }
                // 12333, 12335 e 12338 portano lo stesso riquadro di riepilogo:
                // in sequenza sembrava una pagina ripetuta tre volte. Nel
                // flusso resta la sola pagina «Termini» (12333); il dettaglio
                // del tasso (12335) e l'analisi (12338) si aprono dal catalogo
                // delle finestre originali, già completi dei valori.
                self.open_fase1a(12334)
            }
            12338 => self.open_fase1a(12334),
            12334 => self.open_fase1a(12340),
            12340 => {
                let (category, subcategory) = self
                    .template
                    .as_ref()
                    .map(|dialog| {
                        (
                            dialog.combo_selected_id(13150),
                            dialog.combo_selected_id(13151),
                        )
                    })
                    .unwrap_or_default();
                let categories = match self.app.db.categories() {
                    Ok(categories) => categories,
                    Err(error) => {
                        self.loan_notice(format!("Categorie non leggibili: {error}"));
                        return true;
                    }
                };
                if let Err(message) = check_loan_category(&categories, category, subcategory) {
                    self.loan_notice(message);
                    return true;
                }
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.interest_category = category;
                    wizard.interest_subcategory = subcategory;
                }
                self.open_fase1a(12341)
            }
            12341 => {
                // L'importo si digita nel campo del passo: il motore lo somma
                // già alla rata e lo salva in `other_expenses`.
                let raw = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.value_by_id(13168))
                    .unwrap_or_default();
                let expenses = if raw.trim().is_empty() {
                    Money::ZERO
                } else {
                    match parse_amount(&raw) {
                        Some(value) if value.cents() >= 0 => value,
                        _ => {
                            self.loan_notice("Importo delle altre spese non valido: usare un numero non negativo.");
                            return true;
                        }
                    }
                };
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.expenses = expenses;
                }
                self.open_fase1a(12342)
            }
            12342 => {
                let schedule = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(13172))
                    .unwrap_or(false);
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.schedule = schedule;
                }
                if schedule {
                    if let Some(dialog) = self.template.as_mut() {
                        dialog.set_notice("Promemoria non disponibile: selezionare No.");
                    }
                    return true;
                }
                self.open_fase1a(12343)
            }
            12343 => self.loan_wizard_save(),
            12344 => self.open_loan_modify(),
            12367 => self.open_fase1a(12368),
            12368 => self.open_loan_modify(),
            12350 => {
                let target = if self.loan_account.is_some() { 0 } else { -1 };
                self.template = None;
                self.open_form(FormKind::LoanTerms, target);
                true
            }
            27000 => {
                self.template = None;
                self.open_form(FormKind::TxNew, 0);
                true
            }
            12328 | 12329 => self.open_fase1a(12343),
            16170 => {
                let work = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(13417))
                    .unwrap_or(false);
                if let Some(wizard) = self.loan_wizard.as_mut() {
                    wizard.account_kind = if work { "Lavoro" } else { "Personale" }.into();
                }
                self.open_fase1a(16171)
            }
            16171 => self.open_fase1a(12326),
            _ => false,
        }
    }

    pub(super) fn fase1a_back(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        if fase1a2::handles(id) {
            return self.fase1a2_back(id);
        }
        if fase1a4::handles(id) {
            return self.fase1a4_back();
        }
        if fase1a5::handles(id) {
            return self.fase1a5_back();
        }
        if fase1a3::handles(id) {
            return self.fase1a3_back(id);
        }
        if fase1a6::handles(id) {
            return self.fase1a6_back();
        }
        if fase1a7::handles(id) {
            return self.fase1a7_back();
        }
        if fase1a8::handles(id) {
            return self.fase1a8_back();
        }
        // Conserva anche i dati ancora in modifica quando si torna indietro.
        if let (Some(dialog), Some(wizard)) = (self.template.as_ref(), self.loan_wizard.as_mut()) {
            match id {
                12325 => wizard.received = dialog.checked_by_id(13122),
                12326 => {
                    wizard.name = dialog.value_by_id(13125);
                    wizard.phonetic = dialog.value_by_id(13415);
                }
                12352 => wizard.asset = dialog.value_by_id(1076),
                12355 => wizard.mortgage = dialog.checked_by_id(1072),
                12356 => wizard.deductible = dialog.checked_by_id(1072),
                12332 => {
                    wizard.method = if dialog.checked_by_id(13135) {
                        loans::LoanMethod::Italian
                    } else if dialog.checked_by_id(13136) {
                        loans::LoanMethod::Scalar
                    } else {
                        loans::LoanMethod::French
                    };
                }
                12333 => wizard.principal_input = dialog.value_by_id(13137),
                12340 => {
                    wizard.interest_category = dialog.combo_selected_id(13150);
                    wizard.interest_subcategory = dialog.combo_selected_id(13151);
                }
                12342 => wizard.schedule = dialog.checked_by_id(13172),
                _ => {}
            }
        }
        let previous = match id {
            12325 | 12323 => Some(12324),
            12326 => Some(12325),
            12352 => Some(12326),
            12354 => Some(12352),
            12355 => Some(12354),
            12356 => Some(12355),
            12332 => Some(if self.loan_wizard.as_ref().is_some_and(|wizard| wizard.has_asset) { 12356 } else { 12354 }),
            12333 | 12336 | 12337 => Some(12332),
            12335 => Some(12333),
            12338 => Some(12335),
            12334 => Some(12333),
            12340 => Some(12334),
            12341 => Some(12340),
            12342 => Some(12341),
            12343 => Some(12342),
            12368 => Some(12367),
            16171 => Some(16170),
            _ => None,
        };
        if let Some(previous) = previous {
            self.open_fase1a(previous)
        } else {
            self.template = None;
            self.loan_wizard = None;
            self.status = "Procedura del prestito annullata.".into();
            true
        }
    }

    fn loan_wizard_save(&mut self) -> bool {
        let Some(wizard) = self.loan_wizard.take() else {
            return false;
        };
        let name = if wizard.name.trim().is_empty() {
            "Prestito".to_string()
        } else {
            wizard.name.trim().to_string()
        };
        let account_id = match self.create_loan_from_wizard(&wizard, &name) {
            Ok(id) => id,
            Err(error) => {
                let message = error.to_string();
                self.loan_wizard = Some(wizard);
                self.status = format!("Prestito non salvato: {message}");
                if let Some(dialog) = self.template.as_mut() {
                    dialog.set_notice(message);
                }
                return true;
            }
        };
        self.app.load_loan_account(Some(account_id));
        self.loan_account = Some(account_id);
        self.loan_modify_account = Some(account_id);
        self.loan_terms = self.app.db.loan_terms(account_id).ok().flatten();
        self.loan_plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        self.template = None;
        self.app.reload();
        self.reload();
        self.status = format!(
            "Prestito «{name}» creato: {} rate, prima rata {}.",
            self.loan_plan.len(),
            self.loan_plan
                .first()
                .map(|row| money(&self.app, row.payment))
                .unwrap_or_default()
        );
        true
    }

    /// Scrive conto, fonetico, categoria, condizioni e piano in una sola
    /// transazione: un errore non lascia un prestito a metà.
    fn create_loan_from_wizard(&self, wizard: &LoanWizard, name: &str) -> anyhow::Result<i64> {
        if self.app.db.accounts()?.iter().any(|account| {
            account.kind == AccountKind::Loan && account.name.eq_ignore_ascii_case(name)
        }) {
            anyhow::bail!("Nome già usato: tornare indietro e cambiarlo.");
        }
        let categories = self.app.db.categories()?;
        check_loan_category(
            &categories,
            wizard.interest_category,
            wizard.interest_subcategory,
        )
        .map_err(anyhow::Error::msg)?;
        let category = wizard.interest_subcategory.or(wizard.interest_category);
        let mut account = Account::new(name.to_string(), AccountKind::Loan);
        account.phonetic = wizard.phonetic.clone();
        account.currency = self.app.db.base_currency();
        account.opening_balance = -wizard.principal;
        let terms = LoanTerms {
            account_id: 0,
            principal: wizard.principal,
            annual_rate: wizard.rate,
            months: wizard.months.max(1),
            method: wizard.method.as_str().to_string(),
            start: wizard.start,
            extra_payment: Money::ZERO,
            other_expenses: wizard.expenses,
            paid: 0,
        };
        let plan = loan_preview(
            wizard.principal,
            wizard.rate,
            wizard.months,
            wizard.method,
            wizard.start,
            wizard.expenses,
        );
        self.app.db.create_loan(&mut account, &terms, category, &plan)?;
        Ok(account.id)
    }

    fn portfolio_1a1_confirm(&mut self, id: i64) -> bool {
        match id {
            12506 => {
                let landscape = self
                    .template
                    .as_ref()
                    .map(|dialog| dialog.checked_by_id(1057))
                    .unwrap_or(self.app.printer.landscape);
                self.app.printer.landscape = landscape;
                self.app.printer.save(&self.app.db);
                self.template = None;
                self.status = format!(
                    "Stampa portafoglio: {}.",
                    if landscape {
                        "Orizzontale"
                    } else {
                        "Verticale"
                    }
                );
                true
            }
            25617 | 25618 => {
                self.template = None;
                self.open_form(FormKind::PriceEdit, 0);
                true
            }
            25503 | 25607 => {
                self.template = None;
                self.open_form(FormKind::PortfolioView, 0);
                true
            }
            24500 => {
                self.template = None;
                self.open_form(FormKind::CategoryNew, 0);
                true
            }
            _ => {
                self.template = None;
                self.status = "Finestra del portafoglio chiusa.".into();
                true
            }
        }
    }

    /// Pulsanti non predefiniti dei template 1A.1 (Sì/No, scelte, A/B).
    pub(super) fn fase1a_button(&mut self, index: usize) -> Option<bool> {
        let (id, control) = {
            let dialog = self.template.as_ref()?;
            (dialog.template_id(), dialog.control_id(index)?)
        };
        if !handles(id) {
            return None;
        }
        if fase1a2::handles(id) {
            return self.fase1a2_button(index);
        }
        if fase1a4::handles(id) {
            return self.fase1a4_button(index);
        }
        if fase1a5::handles(id) {
            return self.fase1a5_button(index);
        }
        if fase1a3::handles(id) {
            return self.fase1a3_button(index);
        }
        if fase1a6::handles(id) {
            return self.fase1a6_button(index);
        }
        if fase1a7::handles(id) {
            return self.fase1a7_button(index);
        }
        if fase1a8::handles(id) {
            return self.fase1a8_button(index);
        }
        match (id, control) {
            (12325, 13122) => Some(self.fase1a_choice(12326, |wizard| wizard.received = true)),
            (12325, 13124) => {
                self.loan_notice("Disponibile solo prestito ricevuto.");
                Some(true)
            },
            (12354, 1072) => {
                self.loan_notice("Associazione non disponibile: selezionare No.");
                Some(true)
            },
            (12354, 1073) => Some(self.fase1a_choice(12332, |wizard| { wizard.has_asset = false; wizard.asset.clear(); })),
            (12355, 1072) => {
                self.loan_notice("Mutuo non disponibile: selezionare No.");
                Some(true)
            },
            (12355, 1073) => Some(self.fase1a_choice(12356, |wizard| wizard.mortgage = false)),
            (12356, 1072) => {
                self.loan_notice("Detraibilità non disponibile: selezionare No.");
                Some(true)
            },
            (12356, 1073) => Some(self.fase1a_choice(12332, |wizard| wizard.deductible = false)),
            (12341, 13164) => {
                if let Some(dialog) = self.template.as_mut() {
                    if let Some(index) = dialog.control_index(13168) {
                        dialog.focus_control(index);
                    }
                    dialog.set_notice("Immettere l'importo nel campo «+ Altre spese» e scegliere Avanti.");
                }
                Some(true)
            }
            (12342, 13172) => {
                if let Some(dialog) = self.template.as_mut() {
                    dialog.set_notice("Promemoria non disponibile: selezionare No.");
                }
                Some(true)
            }
            (12342, 13173) => Some(self.fase1a_choice(12343, |wizard| wizard.schedule = false)),
            (12328, 13130) | (12328, 13131) => Some(self.open_fase1a(12343)),
            (12367, 1078) | (12367, 1079) => Some(self.open_fase1a(12368)),
            (16170, 13417) => {
                Some(self.fase1a_choice(16171, |wizard| wizard.account_kind = "Lavoro".into()))
            }
            (16170, 13416) => {
                Some(self.fase1a_choice(16171, |wizard| wizard.account_kind = "Personale".into()))
            }
            (12506, 1025) => {
                self.template = None;
                self.open_report_print_dialog();
                Some(true)
            }
            _ => None,
        }
    }

    fn fase1a_choice(&mut self, next: i64, apply: impl FnOnce(&mut LoanWizard)) -> bool {
        if let Some(wizard) = self.loan_wizard.as_mut() {
            apply(wizard);
        }
        self.open_fase1a(next)
    }
}

/// Etichetta di una categoria: quando il nome compare più volte nell'archivio
/// (l'archivio originale ha due «Alimentazione») si aggiunge il genitore, così
/// la riga scelta resta riconoscibile.
fn loan_category_label(categories: &[Category], category: &Category) -> String {
    let duplicate = categories
        .iter()
        .filter(|other| other.name.eq_ignore_ascii_case(&category.name))
        .count()
        > 1;
    if !duplicate {
        return category.name.clone();
    }
    match category
        .parent_id
        .and_then(|id| categories.iter().find(|other| other.id == id))
    {
        Some(parent) => format!("{} — {}", category.name, parent.name),
        None => category.name.clone(),
    }
}

/// Voci della prima combo: tutte le categorie, con la chiave per il salvataggio.
fn loan_category_rows(categories: &[Category]) -> Vec<(String, i64)> {
    categories
        .iter()
        .map(|category| (loan_category_label(categories, category), category.id))
        .collect()
}

/// Testo da mostrare nella combo per la chiave scelta.
fn loan_category_value(categories: &[Category], id: Option<i64>) -> String {
    id.and_then(|id| categories.iter().find(|category| category.id == id))
        .map(|category| loan_category_label(categories, category))
        .unwrap_or_default()
}

/// Sottocategorie della categoria scelta, con la loro chiave.
fn loan_subcategories(categories: &[Category], parent: Option<i64>) -> Vec<(String, i64)> {
    let Some(parent) = parent else {
        return Vec::new();
    };
    categories
        .iter()
        .filter(|category| category.parent_id == Some(parent))
        .map(|category| (category.name.clone(), category.id))
        .collect()
}

/// Le due righe del riepilogo: categoria e sottocategoria. Se la scelta è già
/// una sottocategoria, la prima riga porta il genitore.
fn loan_category_labels(
    categories: &[Category],
    category: Option<i64>,
    subcategory: Option<i64>,
) -> (String, String) {
    let name = |id: Option<i64>| {
        id.and_then(|id| categories.iter().find(|other| other.id == id))
            .map(|other| other.name.clone())
    };
    match (category, subcategory) {
        (Some(parent), Some(child)) => (
            name(Some(parent)).unwrap_or_else(|| "Non impostata".into()),
            name(Some(child)).unwrap_or_else(|| "Non impostata".into()),
        ),
        (Some(child), None) => {
            let child_name = name(Some(child)).unwrap_or_else(|| "Non impostata".into());
            match categories
                .iter()
                .find(|other| other.id == child)
                .and_then(|other| other.parent_id)
                .and_then(|parent| name(Some(parent)))
            {
                Some(parent) => (parent, child_name),
                None => (child_name, "—".into()),
            }
        }
        _ => ("Non impostata".into(), "Non impostata".into()),
    }
}

/// La scelta è valida solo se le chiavi esistono ancora e la sottocategoria
/// appartiene davvero alla categoria scelta.
fn check_loan_category(
    categories: &[Category],
    category: Option<i64>,
    subcategory: Option<i64>,
) -> Result<(), String> {
    let Some(category) = category else {
        return match subcategory {
            Some(_) => Err("Scegliere la categoria interessi dall'elenco.".into()),
            None => Ok(()),
        };
    };
    if !categories.iter().any(|other| other.id == category) {
        return Err("La categoria scelta non è più nell'archivio: riselezionarla.".into());
    }
    let Some(subcategory) = subcategory else {
        return Ok(());
    };
    match categories.iter().find(|other| other.id == subcategory) {
        Some(child) if child.parent_id == Some(category) => Ok(()),
        Some(_) => Err("La sottocategoria non appartiene alla categoria scelta.".into()),
        None => Err("La sottocategoria scelta non è più nell'archivio: riselezionarla.".into()),
    }
}

fn loan_preview(
    principal: Money,
    rate: f64,
    months: u32,
    method: loans::LoanMethod,
    start: NaiveDate,
    expenses: Money,
) -> Vec<AmortRow> {
    let mut params = LoanParams::new(principal, rate, months.max(1));
    params.method = method;
    params.start = start;
    params.other_expenses = expenses;
    loans::schedule(&params)
}

/// Importo del wizard con il punto delle migliaia, come le pagine: la stessa
/// funzione di `format.rs`, così ogni passo scrive «12.000.000,00» e non
/// «12000000,00».
fn money_number(value: Money) -> String {
    super::format::money_number(value)
}

/// Tasso con due decimali e lo stesso raggruppamento degli importi: il numero
/// accanto a «Tasso di interesse:» deve leggersi come gli altri valori.
fn rate_number(value: f64) -> String {
    money_number(Money::from_cents((value * 100.0).round() as i64))
}

fn parse_decimal(text: &str) -> Option<f64> {
    let normalized = text.trim().replace('.', "").replace(',', ".");
    normalized.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::shell::audit::save_bmp;
    use crate::ui::shell::template::{paint_template_dialog, TemplateDialog};

    #[test]
    fn lotto_1a1_ha_un_percorso_per_ogni_firma() {
        // 24 firme Portafoglio + 27 Prestiti: le 16 già cablate/verificate
        // restano nei rispettivi handler, le altre hanno un percorso 1A.1.
        for id in PORTFOLIO_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
        }
        for id in LOAN_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
            assert!(handles(id));
        }
        assert_eq!(PORTFOLIO_IDS.len(), 18);
        assert_eq!(LOAN_IDS.len(), 28);
    }

    #[test]
    fn il_wizard_prestito_scrive_un_piano_reale() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        assert!(shell.open_fase1a(12324));
        assert!(shell.fase1a_confirm()); // 12325
        assert!(shell.fase1a_confirm()); // 12326
        shell
            .template
            .as_mut()
            .expect("nome prestito")
            .set_value_by_id(13125, "Prestito 1A.1");
        assert!(shell.fase1a_confirm()); // 12352
        assert!(shell.fase1a_confirm()); // 12354
        assert!(shell.fase1a_confirm()); // 12332
        assert!(shell.fase1a_confirm()); // 12333
        assert!(shell.fase1a_confirm()); // 12334
        assert!(shell.fase1a_confirm()); // 12340
        assert!(shell.fase1a_confirm()); // 12341
        assert!(shell.fase1a_confirm()); // 12342
        assert!(shell.fase1a_confirm()); // 12343
        assert!(shell.fase1a_confirm()); // 12343: salva
        let account = shell.loan_account.expect("conto prestito");
        let terms = shell
            .app
            .db
            .loan_terms(account)
            .unwrap()
            .expect("condizioni");
        assert_eq!(terms.principal, Money::from_units(12_000_000));
        assert_eq!(terms.months, 120);
        assert_eq!(shell.loan_plan.len(), 120);
    }

    #[test]
    fn guidata_navigazione_annullamento_e_salvataggio_su_archivio() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("wizard-test-{}.db", std::process::id()));
        assert!(!path.exists(), "archivio di prova già esistente: {}", path.display());
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        shell.app.db.set_setting("base_currency", "EUR").unwrap();
        let mut category = Category::new("Interessi prova unici", crate::model::CategoryKind::Expense, None);
        let category_id = shell.app.db.save_category(&mut category).unwrap();
        let initial_count = shell.app.db.accounts().unwrap().len();
        assert!(shell.activate(Act::LoanNew));
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12326);
        assert!(shell.template.as_ref().unwrap().notice().unwrap().contains("nome"));
        shell.template.as_mut().unwrap().set_value_by_id(13125, "Prova navigazione");
        shell.template.as_mut().unwrap().set_value_by_id(13415, "Fonetico prova");
        assert!(shell.activate(Act::LoanWizardBack));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13125), "Prova navigazione");
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13415), "Fonetico prova");
        assert!(shell.activate(Act::LoanWizardNext)); // attività
        assert!(shell.activate(Act::LoanWizardNext)); // scelta attività
        assert!(shell.activate(Act::LoanWizardNext)); // metodo
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12332);
        assert!(shell.activate(Act::LoanWizardBack));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12354);
        assert!(shell.activate(Act::LoanWizardNext));
        let index = shell.template.as_ref().unwrap().control_index(13135).unwrap();
        assert!(shell.activate(Act::TemplateControl(index)));
        assert!(shell.activate(Act::LoanWizardNext)); // termini
        shell.template.as_mut().unwrap().set_value_by_id(13137, "0");
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12333);
        assert!(shell.template.as_ref().unwrap().notice().unwrap().contains("importo"));
        shell.template.as_mut().unwrap().set_value_by_id(13137, "12.000.000,00");
        assert!(shell.activate(Act::LoanWizardBack));
        assert!(shell.template.as_ref().unwrap().checked_by_id(13135));
        assert!(shell.activate(Act::TemplateClose));
        assert!(shell.loan_wizard.is_none());
        assert_eq!(shell.app.db.accounts().unwrap().len(), initial_count);
        assert!(shell.activate(Act::LoanNew));
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13125), "");
        shell.template.as_mut().unwrap().set_value_by_id(13125, "Prova salvataggio guidata");
        shell.template.as_mut().unwrap().set_value_by_id(13415, "Fonetico definitivo");
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13416), "EUR");
        let currency = shell.template.as_ref().unwrap().control_index(13416).unwrap();
        shell.template.as_mut().unwrap().focus_control(currency);
        shell.template_char('X');
        shell.template_key(0x08);
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13416), "EUR");
        for _ in 0..3 { assert!(shell.activate(Act::LoanWizardNext)); }
        let italian = shell.template.as_ref().unwrap().control_index(13135).unwrap();
        assert!(shell.activate(Act::TemplateControl(italian)));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12333);
        shell.template.as_mut().unwrap().set_value_by_id(13137, "10.000,00");
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12340);
        shell
            .template
            .as_mut()
            .unwrap()
            .set_combo_selection(13150, Some(category_id));
        assert!(shell.activate(Act::LoanWizardBack));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(
            shell.template.as_ref().unwrap().combo_selected_id(13150),
            Some(category_id)
        );
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12342);
        let date = shell.template.as_ref().unwrap().value_by_id(13176);
        let date_index = shell.template.as_ref().unwrap().control_index(13176).unwrap();
        shell.template.as_mut().unwrap().focus_control(date_index);
        shell.template_char('9');
        shell.template_key(0x08);
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13176), date);
        // Il «Sì» è spento: il clic non lo accende e mette il motivo nel footer.
        let yes = shell.template.as_ref().unwrap().control_index(13172).unwrap();
        assert!(shell.activate(Act::TemplateControl(yes)));
        assert!(!shell.template.as_ref().unwrap().checked_by_id(13172));
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .notice()
            .unwrap()
            .contains("disponibile"));
        // «No» e «Avanti» restano usabili: si arriva al riepilogo.
        let no = shell.template.as_ref().unwrap().control_index(13173).unwrap();
        assert!(shell.activate(Act::TemplateControl(no)));
        assert!(shell.template.as_ref().unwrap().checked_by_id(13173));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12343);
        let wizard = shell.loan_wizard.as_ref().unwrap();
        let expected_plan = loan_preview(wizard.principal, wizard.rate, wizard.months, wizard.method, wizard.start, wizard.expenses);
        shell.app.db.conn.execute_batch("CREATE TRIGGER fail_loan_plan BEFORE INSERT ON loan_plan BEGIN SELECT RAISE(ABORT, 'test rollback'); END;").unwrap();
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.template.is_some());
        assert_eq!(shell.app.db.accounts().unwrap().len(), initial_count);
        shell.app.db.conn.execute_batch("DROP TRIGGER fail_loan_plan;").unwrap();
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.template.is_none());
        let id = shell.loan_account.unwrap();
        let terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        assert_eq!(terms.principal, Money::from_units(10_000));
        assert_eq!(terms.months, 120);
        assert_eq!(terms.method, "italiano");
        assert_eq!(terms.annual_rate, 6.5);
        assert_eq!(shell.app.db.account(id).unwrap().unwrap().phonetic, "Fonetico definitivo");
        assert_eq!(shell.app.db.loan_interest_category(id).unwrap(), Some(category_id));
        assert_eq!(shell.app.db.loan_plan(id).unwrap(), expected_plan);
        shell.app.db.save_loan_terms_and_plan(&terms, &expected_plan).unwrap();
        assert_eq!(shell.app.db.loan_interest_category(id).unwrap(), Some(category_id));
        assert!(shell.app.db.delete_category(category_id).is_err());
        assert!(shell.app.db.categories().unwrap().iter().any(|c| c.id == category_id));
        assert!(shell.activate(Act::LoanNew));
        shell.loan_wizard.as_mut().unwrap().name = "Prova salvataggio guidata".into();
        shell.loan_wizard.as_mut().unwrap().principal = Money::from_units(100);
        assert!(shell.open_fase1a(12343));
        assert!(shell.activate(Act::LoanWizardNext));
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12343);
        assert!(shell.template.as_ref().unwrap().notice().unwrap().contains("Nome già usato"));
        assert_eq!(shell.app.db.loan_terms(id).unwrap().unwrap().principal, Money::from_units(10_000));
        drop(shell);
        let reopened = crate::ui::app::headless_app_at(&path);
        let account = reopened.db.account(id).unwrap().unwrap();
        assert_eq!(account.name, "Prova salvataggio guidata");
        assert_eq!(account.phonetic, "Fonetico definitivo");
        assert_eq!(account.currency, "EUR");
        assert_eq!(account.opening_balance, -Money::from_units(10_000));
        let terms = reopened.db.loan_terms(id).unwrap().unwrap();
        assert_eq!(terms.method, "italiano");
        assert_eq!(terms.principal, Money::from_units(10_000));
        assert_eq!(terms.start, expected_plan[0].date);
        assert_eq!(reopened.db.loan_interest_category(id).unwrap(), Some(category_id));
        assert_eq!(reopened.db.loan_plan(id).unwrap(), expected_plan);
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn il_riepilogo_mostra_la_sottocategoria_scelta() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        let categories = shell.app.db.categories().unwrap();
        let child = categories
            .iter()
            .find(|category| category.parent_id.is_some())
            .expect("una sottocategoria");
        let parent = categories
            .iter()
            .find(|category| Some(category.id) == child.parent_id)
            .expect("la categoria genitore");
        let root = categories
            .iter()
            .find(|category| category.parent_id.is_none())
            .expect("una categoria principale");

        assert!(shell.open_fase1a(12324));
        let wizard = shell.loan_wizard.as_mut().expect("procedura guidata");
        wizard.name = "Prestito con sottocategoria".into();
        wizard.interest_category = Some(child.id);
        assert!(shell.open_fase1a(12343));
        let dialog = shell.template.as_ref().expect("riepilogo 12343");
        assert_eq!(dialog.value_by_id(13195), parent.name);
        assert_eq!(dialog.value_by_id(13196), child.name);
        assert_eq!(dialog.value_by_id(13183), "Categ. interessi:");

        shell.loan_wizard.as_mut().unwrap().interest_category = Some(root.id);
        assert!(shell.open_fase1a(12343));
        let dialog = shell.template.as_ref().expect("riepilogo 12343");
        assert_eq!(dialog.value_by_id(13195), root.name);
        assert_eq!(dialog.value_by_id(13196), "—");

        shell.loan_wizard.as_mut().unwrap().interest_category = Some(child.id);
        assert!(shell.open_fase1a(12343));
        assert!(shell.activate(Act::LoanWizardNext));
        assert!(shell.template.is_none());
        let id = shell.loan_account.expect("conto prestito");
        assert_eq!(shell.app.db.loan_interest_category(id).unwrap(), Some(child.id));
        assert_eq!(shell.app.db.loan_plan(id).unwrap().len(), 120);
    }

    #[test]
    fn categoria_e_sottocategoria_si_scelgono_dagli_elenchi() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        assert!(shell.open_fase1a(12324));
        assert!(shell.open_fase1a(12340));
        let categories = shell.app.db.categories().unwrap();
        // Il filtro cerca per testo: si sceglie una categoria con nome unico,
        // altrimenti l'archivio di prova (che ha due «Alimentazione») rende
        // ambigua la riga evidenziata.
        let parent = categories
            .iter()
            .filter(|category| categories.iter().any(|other| other.parent_id == Some(category.id)))
            .filter(|category| {
                categories
                    .iter()
                    .filter(|other| other.name.eq_ignore_ascii_case(&category.name))
                    .count()
                    == 1
            })
            .min_by_key(|category| category.name.to_lowercase())
            .expect("una categoria con sottocategorie dal nome unico");
        let child = categories
            .iter()
            .filter(|category| category.parent_id == Some(parent.id))
            .min_by_key(|category| category.name.to_lowercase())
            .expect("una sottocategoria");
        assert_eq!(
            shell.template.as_ref().unwrap().combo_len(13150),
            categories.len()
        );
        assert_eq!(shell.template.as_ref().unwrap().combo_len(13151), 0);

        let combo = shell.template.as_ref().unwrap().control_index(13150).unwrap();
        assert!(shell.activate(Act::TemplateControl(combo)));
        for ch in parent.name.chars() {
            assert!(shell.template_char(ch));
        }
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().unwrap().combo_selected_id(13150),
            Some(parent.id)
        );
        assert!(!shell.template.as_ref().unwrap().value_by_id(13150).is_empty());
        assert!(shell.template.as_ref().unwrap().combo_len(13151) >= 1);

        let sub = shell.template.as_ref().unwrap().control_index(13151).unwrap();
        assert!(shell.activate(Act::TemplateControl(sub)));
        for ch in child.name.chars() {
            assert!(shell.template_char(ch));
        }
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().unwrap().combo_selected_id(13151),
            Some(child.id)
        );
        assert!(shell.fase1a_confirm()); // categorie confermate
        let wizard = shell.loan_wizard.as_ref().expect("procedura guidata");
        assert_eq!(wizard.interest_category, Some(parent.id));
        assert_eq!(wizard.interest_subcategory, Some(child.id));
        assert!(shell.fase1a_confirm()); // spese
        assert!(shell.fase1a_confirm()); // promemoria
        assert!(shell.fase1a_confirm()); // riepilogo, salva
        let id = shell.loan_account.expect("conto prestito");
        assert_eq!(shell.app.db.loan_interest_category(id).unwrap(), Some(child.id));
    }

    #[test]
    fn altre_spese_si_digitano_e_finiscono_nel_piano() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        let mut wizard = LoanWizard::new();
        wizard.name = "Prestito con spese".into();
        wizard.principal = Money::from_units(10_000);
        wizard.months = 12;
        shell.loan_wizard = Some(wizard);
        assert!(shell.open_fase1a(12341));
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(13168, "abc");
        assert!(shell.fase1a_confirm());
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12341);
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .notice()
            .unwrap()
            .contains("non valido"));

        shell.template.as_mut().unwrap().set_value_by_id(13168, String::new());
        let field = shell.template.as_ref().unwrap().control_index(13168).unwrap();
        assert!(shell.activate(Act::TemplateControl(field)));
        for ch in "25,00".chars() {
            assert!(shell.template_char(ch));
        }
        assert_eq!(
            shell.template.as_ref().unwrap().value_by_id(13168),
            "25,00"
        );
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12341);
        let dialog = shell.template.as_ref().unwrap();
        assert!(!dialog.value_by_id(13170).is_empty());
        assert_ne!(dialog.value_by_id(13170), dialog.value_by_id(13166));
        assert!(shell.fase1a_confirm());
        assert_eq!(
            shell.loan_wizard.as_ref().unwrap().expenses,
            Money::from_units(25)
        );
        assert!(shell.fase1a_confirm()); // promemoria
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12343);
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .value_by_id(13197)
            .contains("25"));
        assert!(shell.fase1a_confirm()); // salva
        let id = shell.loan_account.expect("conto prestito");
        let terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        assert_eq!(terms.other_expenses, Money::from_units(25));
        assert_eq!(
            shell.app.db.loan_plan(id).unwrap()[0].expenses,
            Money::from_units(25)
        );
    }

    /// Il campo delle altre spese si edita come una casella vera: le frecce
    /// spostano il cursore, Backspace cancella prima di lui, Canc dopo.
    #[test]
    fn il_cursore_del_campo_altre_spese_si_sposta_e_cancella() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        let mut wizard = LoanWizard::new();
        wizard.name = "Prestito cursore".into();
        wizard.principal = Money::from_units(10_000);
        wizard.months = 12;
        shell.loan_wizard = Some(wizard);
        assert!(shell.open_fase1a(12341));
        let field = shell.template.as_ref().unwrap().control_index(13168).unwrap();
        assert!(shell.activate(Act::TemplateControl(field)));
        for ch in "37,50".chars() {
            assert!(shell.template_char(ch));
        }
        // Due frecce a sinistra e una cifra: la cifra entra nel mezzo.
        assert!(shell.template_key(0x25));
        assert!(shell.template_key(0x25));
        assert!(shell.template_char('9'));
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13168), "37,950");
        // Backspace cancella il carattere prima del cursore, non l'ultimo.
        assert!(shell.template_key(0x08));
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13168), "37,50");
        // Home porta all'inizio, Canc toglie il carattere sotto il cursore.
        assert!(shell.template_key(0x24));
        assert!(shell.template_key(0x2E));
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13168), "7,50");
        // Fine riporta in fondo e si continua a scrivere in coda.
        assert!(shell.template_key(0x23));
        assert!(shell.template_char('0'));
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(13168), "7,500");
    }

    #[test]
    fn guidata_blocca_scelte_non_supportate() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        assert!(shell.open_fase1a(12325));
        let concesso = shell.template.as_ref().unwrap().control_index(13124).unwrap();
        assert!(shell.activate(Act::TemplateControl(concesso)));
        assert!(shell.fase1a_confirm());
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12325);
        assert!(shell.template.as_ref().unwrap().notice().unwrap().contains("solo prestito ricevuto"));
        assert!(shell.open_fase1a(12354));
        let yes = shell.template.as_ref().unwrap().control_index(1072).unwrap();
        assert!(shell.activate(Act::TemplateControl(yes)));
        assert!(shell.fase1a_confirm());
        assert_eq!(shell.template.as_ref().unwrap().template_id(), 12354);
        assert!(shell.template.as_ref().unwrap().notice().unwrap().contains("non disponibile"));
        for id in [12355, 12356] {
            assert!(shell.open_fase1a(id));
            let yes = shell.template.as_ref().unwrap().control_index(1072).unwrap();
            assert!(shell.activate(Act::TemplateControl(yes)));
            assert!(shell.fase1a_confirm());
            assert_eq!(shell.template.as_ref().unwrap().template_id(), id);
            assert!(shell.template.as_ref().unwrap().notice().unwrap().contains("non disponibile"));
        }
    }

    #[test]
    fn ogni_finestra_del_lotto_si_apre_sul_template_giusto() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        for id in PORTFOLIO_IDS {
            assert!(shell.open_fase1a(id), "apertura {id}");
            assert_eq!(
                shell.template.as_ref().map(|dialog| dialog.template_id()),
                Some(id)
            );
        }
        for id in LOAN_IDS {
            assert!(shell.open_fase1a(id), "apertura {id}");
            assert_eq!(
                shell.template.as_ref().map(|dialog| dialog.template_id()),
                Some(id)
            );
        }
    }

    /// La sintesi del prestito (12334) deve mostrare solo i dati che il
    /// piano calcola, tutti valorizzati: importo, tasso, durata, rata e
    /// saldo finale. `cargo test --release --lib la_sintesi_mostra -- --nocapture`
    /// stampa i valori, così la verifica è rieseguibile senza il banco.
    #[test]
    fn la_sintesi_mostra_tutti_i_valori_calcolati() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        assert!(shell.open_fase1a(12324));
        {
            let wizard = shell.loan_wizard.as_mut().expect("procedura guidata");
            wizard.name = "Prestito di prova".to_string();
            wizard.principal = Money::from_cents(1_000_000);
            wizard.rate = 5.0;
            wizard.months = 24;
            wizard.start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        }
        assert!(shell.open_fase1a(12334));
        let dialog = shell.template.as_ref().expect("sintesi 12334");
        let mut stampa = Vec::new();
        for (id, nome) in [
            (13138, "importo"),
            (13139, "tasso"),
            (13140, "durata"),
            (13141, "rata"),
            (13142, "saldo finale"),
        ] {
            let valore = dialog.value_by_id(id);
            assert!(!valore.trim().is_empty(), "{nome} vuoto nella sintesi");
            stampa.push(format!("{nome}={valore}"));
        }
        assert_eq!(dialog.value_by_id(13161), "Saldo finale:");
        println!("sintesi 12334: {}", stampa.join(" | "));

        // La stessa finestra dipinta su un DC in memoria, come la vede
        // l'utente: la cattura mostra i numeri nei campi, non solo lo stdout.
        cattura(dialog, "sintesi_12334");

        // Anche il passo finale ha la sua riga «Saldo finale»: va vista
        // valorizzata, non nascosta come nella risorsa.
        assert!(shell.open_fase1a(12343));
        let finale = shell.template.as_ref().expect("riepilogo 12343");
        let mut stampa = Vec::new();
        for (id, nome) in [
            (13190, "importo"),
            (13178, "tasso"),
            (13177, "durata"),
            (13191, "rata"),
            (13192, "saldo finale"),
        ] {
            let valore = finale.value_by_id(id);
            assert!(!valore.trim().is_empty(), "{nome} vuoto nella 12343");
            stampa.push(format!("{nome}={valore}"));
        }
        println!("sintesi 12343: {}", stampa.join(" | "));
        cattura(finale, "sintesi_12343");
    }

    /// Dipinge una finestra su un DC in memoria e la salva come BMP accanto
    /// alle catture del banco. Il PNG si ricava con un convertitore qualsiasi.
    fn cattura(dialog: &TemplateDialog, nome: &str) {
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        unsafe {
            let screen = GetDC(0);
            assert!(screen != 0, "serve un DC per dipingere la finestra");
            if let Some(back) = Back::new(screen, (client.right, client.bottom)) {
                fill(back.dc, client, WHITE);
                paint_template_dialog(back.dc, client, dialog, &mut Hits::default());
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("screenshots")
                    .join("dialoghi")
                    .join(format!("{nome}.bmp"));
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                save_bmp(&back, &path).expect("cattura della finestra");
                println!("cattura {nome}: {}", path.display());
            }
            ReleaseDC(0, screen);
        }
    }
}
