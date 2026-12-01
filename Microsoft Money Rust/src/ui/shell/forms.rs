//! shell/forms.rs — i moduli del guscio nativo.
//!
//! I dialoghi dell'originale sono finestre `#32770` con campi, caselle
//! combinate e due pulsanti. Qui sono un livello disegnato nella stessa
//! finestra: il testo lo scrive l'utente da tastiera, le scelte si cambiano
//! cliccando (o con le frecce), e alla conferma il modulo scrive davvero
//! nell'archivio SQLite. Nessuna finestra figlia da gestire: una sola
//! procedura di finestra, un solo ridisegno.

use chrono::Datelike;

use super::*;
use crate::engine::auto_budget::{Rounding, Scope};
use crate::engine::{planning, products};
use crate::model::{
    today, CategoryKind, Holding, InvestKind, InvestmentTx, Invoice, InvoiceKind, InvoiceLine,
    Party, Scheduled, Security, SplitLine, Transaction,
};
use crate::money::{parse_amount, parse_decimal, parse_price};
use crate::schedule::Unit;
use crate::storage::TextTarget;
use crate::translated::api;
use crate::ui::session::{AdviceSettings, InvoiceSettings, PrintStyle, PrinterSettings};

/// Tipo di campo: testo libero, importo, data, numero o scelta fra opzioni.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldKind {
    Text,
    Money,
    Date,
    Number,
    Choice,
}

#[derive(Clone)]
pub(super) struct Field {
    pub label: &'static str,
    pub kind: FieldKind,
    pub value: String,
    pub options: Vec<String>,
    pub index: usize,
}

impl Field {
    fn text(label: &'static str, value: impl Into<String>) -> Field {
        Field {
            label,
            kind: FieldKind::Text,
            value: value.into(),
            options: Vec::new(),
            index: 0,
        }
    }

    fn money(label: &'static str, value: Money) -> Field {
        Field {
            label,
            kind: FieldKind::Money,
            value: format!("{:.2}", value.units()).replace('.', ","),
            options: Vec::new(),
            index: 0,
        }
    }

    /// Campo di un prezzo: tre decimali, non due. Passare un prezzo a
    /// `Field::money` lo arrotondava al centesimo già nel modulo (13,878
    /// diventava 13,88 e il salvataggio scriveva 13.880 millesimi).
    fn price(label: &'static str, value: Price) -> Field {
        Field {
            label,
            kind: FieldKind::Money,
            value: price_number(value),
            options: Vec::new(),
            index: 0,
        }
    }

    fn number(label: &'static str, value: impl Into<String>) -> Field {
        Field {
            label,
            kind: FieldKind::Number,
            value: value.into(),
            options: Vec::new(),
            index: 0,
        }
    }

    fn date(label: &'static str, value: NaiveDate) -> Field {
        Field {
            label,
            kind: FieldKind::Date,
            value: date_it(value),
            options: Vec::new(),
            index: 0,
        }
    }

    fn choice(label: &'static str, options: Vec<String>, index: usize) -> Field {
        Field {
            label,
            kind: FieldKind::Choice,
            value: String::new(),
            options,
            index,
        }
    }

    /// Testo mostrato nella casella del campo.
    fn shown(&self) -> String {
        match self.kind {
            FieldKind::Choice => self.options.get(self.index).cloned().unwrap_or_default(),
            _ => self.value.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FormKind {
    AccountNew,
    ScheduledNew,
    ScheduledPay,
    TxNew,
    /// Stessa maschera di `TxNew`, ma riscrive l'operazione già scelta.
    TxEdit,
    CategoryNew,
    CategoryEdit,
    BudgetEdit,
    PriceEdit,
    SecurityNew,
    TradeNew,
    /// Posizione titolo (`holdings`): conto, titolo, quote, prezzo e data.
    HoldingEdit,
    LoanTerms,
    /// Rettifica di una riga del piano rate; `target` è il tipo (0/1/2).
    LoanAdjust,
    /// Imposta il rendiconto e ne salva il nome come preset.
    ReportSetup,
    /// Rinomina il titolo del rendiconto corrente.
    ReportRename,
    /// Colonne e raggruppamento della pagina Portafoglio.
    PortfolioView,
    /// Rapportino dell'importazione: dice cosa è entrato nell'archivio.
    ImportReport,
    /// Anteprima di stampa: il foglio a video prima del PDF.
    PrintPreview,
    InvoiceNew,
    PartyNew,
    /// Catalogo prodotti/servizi: `target` è l'id della riga da modificare.
    ProductEdit,
    /// Scelta del conto preferito della schermata principale.
    FavoriteAccount,
    /// Obiettivo finanziario locale.
    FinancialPlan,
    Options,
    Find,
    Reconcile,
    AutoBudget,
    Calculator,
    Split,
    ChequeSetup,
    PrintCheques,
    Printer,
    InvoiceSetup,
    Advice,
    NewFile,
    Password,
    /// Archivio protetto: la finestra d'apertura chiede la password.
    Unlock,
    /// Archivio `.mny` protetto: la password serve all'importazione.
    MnyPassword,
}

impl FormKind {
    /// Tutti i moduli del guscio: la matrice di raggiungibilità e l'audit
    /// partono da questo elenco, non da un conteggio scritto a mano.
    pub(super) const ALL: [FormKind; 39] = [
        FormKind::AccountNew,
        FormKind::ScheduledNew,
        FormKind::ScheduledPay,
        FormKind::TxNew,
        FormKind::TxEdit,
        FormKind::CategoryNew,
        FormKind::CategoryEdit,
        FormKind::BudgetEdit,
        FormKind::PriceEdit,
        FormKind::SecurityNew,
        FormKind::TradeNew,
        FormKind::HoldingEdit,
        FormKind::LoanTerms,
        FormKind::LoanAdjust,
        FormKind::ReportSetup,
        FormKind::ReportRename,
        FormKind::PortfolioView,
        FormKind::ImportReport,
        FormKind::PrintPreview,
        FormKind::InvoiceNew,
        FormKind::PartyNew,
        FormKind::ProductEdit,
        FormKind::FavoriteAccount,
        FormKind::FinancialPlan,
        FormKind::Options,
        FormKind::Find,
        FormKind::Reconcile,
        FormKind::AutoBudget,
        FormKind::Calculator,
        FormKind::Split,
        FormKind::ChequeSetup,
        FormKind::PrintCheques,
        FormKind::Printer,
        FormKind::InvoiceSetup,
        FormKind::Advice,
        FormKind::NewFile,
        FormKind::Password,
        FormKind::Unlock,
        FormKind::MnyPassword,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            FormKind::AccountNew => "Nuovo conto",
            FormKind::ScheduledNew => "Nuova o modifica scadenza",
            FormKind::ScheduledPay => "Registra pagamento",
            FormKind::TxNew => "Nuova operazione",
            FormKind::TxEdit => "Modifica operazione",
            FormKind::CategoryNew => "Nuova categoria",
            FormKind::CategoryEdit => "Modifica categoria",
            FormKind::BudgetEdit => "Modifica budget",
            FormKind::PriceEdit => "Prezzo manuale",
            FormKind::SecurityNew => "Nuovo titolo",
            FormKind::TradeNew => "Acquisto o vendita di titoli",
            FormKind::HoldingEdit => "Posizione titolo",
            FormKind::LoanTerms => "Termini del prestito",
            FormKind::LoanAdjust => "Rettifica del piano",
            FormKind::ReportSetup => "Imposta rendiconto",
            FormKind::ReportRename => "Rinomina rendiconto",
            FormKind::PortfolioView => "Colonne e raggruppamento",
            FormKind::ImportReport => "Rapportino di importazione",
            FormKind::PrintPreview => "Anteprima di stampa",
            FormKind::InvoiceNew => "Nuova fattura",
            FormKind::PartyNew => "Nuovo soggetto",
            FormKind::ProductEdit => "Nuovo o modifica prodotto",
            FormKind::FavoriteAccount => "Scegli conto preferito",
            FormKind::FinancialPlan => "Piano finanziario",
            FormKind::Options => "Opzioni",
            FormKind::Find => "Trova e sostituisci",
            FormKind::Reconcile => "Riconcilia conto",
            FormKind::AutoBudget => "Budget automatico",
            FormKind::Calculator => "Calcolatrice",
            FormKind::Split => "Fraziona operazione",
            FormKind::ChequeSetup => "Imposta assegni",
            FormKind::PrintCheques => "Stampa assegni",
            FormKind::Printer => "Imposta grafici e rendiconti",
            FormKind::InvoiceSetup => "Impostazioni fatturazione",
            FormKind::Advice => "Suggerimenti",
            FormKind::NewFile => "Nuovo file",
            FormKind::Password => "Password",
            FormKind::Unlock => "Sblocca archivio",
            FormKind::MnyPassword => "Password archivio .mny",
        }
    }
}

#[derive(Clone)]
pub(super) struct Form {
    pub kind: FormKind,
    pub title: String,
    pub fields: Vec<Field>,
    pub focus: usize,
    pub error: String,
    pub notice: String,
    /// Righe del foglio nell'anteprima di stampa; vuoto negli altri moduli.
    pub preview: Vec<String>,
    pub target: i64,
    /// Al primo carattere il campo si svuota: cliccando un importo si scrive
    /// il valore nuovo, senza cancellare a mano quello precedente.
    pub replace: bool,
}

/// Data italiana `gg/mm/aaaa` come la scrive l'utente.
fn trim_date_part(part: &str) -> &str {
    part.trim_matches(|c: char| c.is_ascii() && api::is_space(c as i8))
}

fn parse_date_it(text: &str) -> Option<NaiveDate> {
    let mut parts = text.split(['/', '.', '-']);
    let d_text = trim_date_part(parts.next()?);
    let m_text = trim_date_part(parts.next()?);
    let y_text = trim_date_part(parts.next()?);
    // Gli stessi caratteri ammessi dall'originale: cifre, separatori e i
    // controlli di editing che arrivano dalla tastiera.
    if [d_text, m_text, y_text]
        .iter()
        .any(|part| part.bytes().any(|b| !api::is_valid_date_char(b as i8)))
    {
        return None;
    }
    // Le lettere non fanno parte di una data: il controllo usa la stessa
    // classificazione ASCII dell'originale prima del parse numerico.
    if [d_text, m_text, y_text]
        .iter()
        .any(|part| part.bytes().any(|b| !api::is_digit(b as i8)))
    {
        return None;
    }
    let d = d_text.parse::<u32>().ok()?;
    let m = m_text.parse::<u32>().ok()?;
    let y = api::make_four_digit_year(y_text.parse::<i32>().ok()?);
    if !api::valid_date_params(y, m as i32, d as i32) {
        return None;
    }
    NaiveDate::from_ymd_opt(y, m, d)
}

/// Primo e ultimo giorno del mese `YYYY-MM`; se il testo non è un mese,
/// ripiega su oggi senza far fallire il modulo.
fn month_bounds(month: &str) -> (NaiveDate, NaiveDate) {
    let parts: Vec<i32> = month.split('-').filter_map(|v| v.parse().ok()).collect();
    let Some(first) = parts
        .get(0)
        .zip(parts.get(1))
        .and_then(|(y, m)| NaiveDate::from_ymd_opt(*y, *m as u32, 1))
    else {
        let today = today();
        return (today, today);
    };
    let next = if first.month() == 12 {
        NaiveDate::from_ymd_opt(first.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(first.year(), first.month() + 1, 1)
    };
    let last = next.and_then(|date| date.pred_opt()).unwrap_or(first);
    (first, last)
}

fn money_field(field: &Field) -> Result<Money, String> {
    let text = field.value.trim();
    if text.is_empty() {
        return Ok(Money::ZERO);
    }
    parse_amount(text).ok_or_else(|| format!("Valore non valido in «{}».", field.label))
}

fn price_field(field: &Field) -> Result<Price, String> {
    let text = field.value.trim();
    if text.is_empty() {
        return Ok(Price::ZERO);
    }
    parse_price(text).ok_or_else(|| format!("Prezzo non valido in «{}».", field.label))
}

fn number_field(field: &Field) -> Result<f64, String> {
    let text = field.value.trim();
    if text.is_empty() {
        return Ok(0.0);
    }
    parse_decimal(text).ok_or_else(|| format!("Numero non valido in «{}».", field.label))
}

fn date_field(field: &Field) -> Result<NaiveDate, String> {
    parse_date_it(&field.value).ok_or_else(|| format!("Data non valida in «{}».", field.label))
}

impl Form {
    fn value(&self, index: usize) -> String {
        self.fields
            .get(index)
            .map(|f| f.shown())
            .unwrap_or_default()
    }
}

impl Shell {
    /// Apre un modulo nuovo. `target` è l'identificativo del record su cui
    /// lavora (conto, titolo, fattura…); zero quando non serve.
    pub(super) fn open_form(&mut self, kind: FormKind, target: i64) {
        // La data predefinita segue l'orologio della sessione (`MONEY_TODAY`),
        // non quello del sistema: un archivio storico non apre moduli nel 2026.
        let today = crate::model::today();
        let accounts = &self.app.accounts; // Il conto predefinito è quello aperto, se è un conto corrente;
                                           // altrimenti il primo conto corrente dell'archivio.
        let current_account = self
            .account
            .filter(|id| {
                accounts
                    .iter()
                    .any(|a| a.id == *id && a.kind == AccountKind::Bank)
            })
            .or_else(|| {
                accounts
                    .iter()
                    .find(|a| a.kind == AccountKind::Bank)
                    .or_else(|| accounts.first())
                    .map(|a| a.id)
            })
            .unwrap_or(0);
        let account_names: Vec<String> = accounts.iter().map(|a| a.name.clone()).collect();
        let account_index = accounts
            .iter()
            .position(|a| a.id == current_account)
            .unwrap_or(0);
        let invest_accounts: Vec<&Account> = accounts
            .iter()
            .filter(|a| a.kind == AccountKind::Investment)
            .collect();
        let invest_names: Vec<String> = invest_accounts.iter().map(|a| a.name.clone()).collect();
        let invest_index = invest_accounts
            .iter()
            .position(|a| Some(a.id) == self.account)
            .unwrap_or(0);
        let category_names: Vec<String> = std::iter::once("(nessuna)".to_string())
            .chain(self.categories.iter().map(|c| c.name.clone()))
            .collect();
        let security_names: Vec<String> = self
            .securities
            .iter()
            .map(|s| format!("{} — {}", s.symbol, s.name))
            .collect();
        let party_names: Vec<String> = std::iter::once("(nessuno)".to_string())
            .chain(self.parties.iter().map(|p| p.name.clone()))
            .collect();
        let currency = self.app.settings_currency.clone();

        let (title, fields, target_used) = match kind {
            FormKind::AccountNew => (
                "Nuovo conto".to_string(),
                vec![
                    Field::text("Nome del conto:", ""),
                    Field::choice(
                        "Tipo:",
                        vec![
                            "Conto corrente".into(),
                            "Contanti".into(),
                            "Carta di credito".into(),
                            "Investimenti".into(),
                            "Prestito".into(),
                            "Bene immobile".into(),
                            "Registro fatture".into(),
                        ],
                        if target == 3 { 3 } else { 0 },
                    ),
                    Field::money("Saldo iniziale:", Money::ZERO),
                    Field::text("Numero conto:", ""),
                    Field::text("Istituto:", ""),
                    Field::choice(
                        "Valuta:",
                        vec!["Lira italiana (ITL)".into(), "Euro (EUR)".into()],
                        if currency == "EUR" { 1 } else { 0 },
                    ),
                    Field::date("Data di apertura:", today),
                    Field::text("Note:", ""),
                ],
                target,
            ),
            FormKind::ScheduledNew => {
                // Con un `target` il modulo modifica una scadenza esistente:
                // i campi arrivano dalla serie, non dai valori predefiniti.
                let series = self.scheduled.iter().find(|s| s.id == target);
                let account_at = series
                    .and_then(|s| accounts.iter().position(|a| a.id == s.account_id))
                    .unwrap_or(account_index);
                let category_at = series
                    .and_then(|s| {
                        self.categories
                            .iter()
                            .position(|c| Some(c.id) == s.category_id)
                    })
                    .map(|index| index + 1)
                    .unwrap_or(0);
                let recurrence_at = series
                    .map(|s| Unit::from_key(&s.recurrence).index())
                    .unwrap_or(Unit::Monthly.index());
                (
                    if series.is_some() {
                        "Modifica scadenza".to_string()
                    } else {
                        "Nuova scadenza".to_string()
                    },
                    vec![
                        Field::date("Data:", series.map(|s| s.due_date).unwrap_or(today)),
                        Field::text(
                            "Beneficiario:",
                            series.map(|s| s.payee.clone()).unwrap_or_default(),
                        ),
                        Field::money(
                            "Importo:",
                            series.map(|s| s.amount.abs()).unwrap_or(Money::ZERO),
                        ),
                        Field::choice("Conto:", account_names.clone(), account_at),
                        Field::choice("Categoria:", category_names.clone(), category_at),
                        Field::choice(
                            "Ripetizione:",
                            vec![
                                "Una sola volta".into(),
                                "Ogni settimana".into(),
                                "Ogni mese".into(),
                                "Ogni trimestre".into(),
                                "Ogni anno".into(),
                            ],
                            recurrence_at,
                        ),
                        // L'intervallo è parte della serie: mostrarlo evita di
                        // far credere mensile una scadenza che non lo è.
                        Field::number(
                            "Intervallo:",
                            series.map(|s| s.every).unwrap_or(1).to_string(),
                        ),
                        Field::text("Note:", series.map(|s| s.memo.clone()).unwrap_or_default()),
                    ],
                    target,
                )
            }
            FormKind::ScheduledPay => {
                let item = self.scheduled.iter().find(|s| s.id == target).cloned();
                let (payee, amount, due, account, category) = match &item {
                    Some(s) => (
                        s.payee.clone(),
                        s.amount.abs(),
                        s.due_date,
                        accounts
                            .iter()
                            .position(|a| a.id == s.account_id)
                            .unwrap_or(0),
                        self.categories
                            .iter()
                            .position(|c| Some(c.id) == s.category_id)
                            .map(|p| p + 1)
                            .unwrap_or(0),
                    ),
                    None => ("".into(), Money::ZERO, today, account_index, 0),
                };
                (
                    "Registra pagamento".to_string(),
                    vec![
                        Field::date("Data pagamento:", due.max(today)),
                        Field::text("Beneficiario:", payee),
                        Field::money("Importo:", amount),
                        Field::choice("Conto:", account_names.clone(), account),
                        Field::choice("Categoria:", category_names.clone(), category),
                        Field::text("Note:", ""),
                    ],
                    target,
                )
            }
            FormKind::TxNew => (
                "Nuova operazione".to_string(),
                vec![
                    Field::choice(
                        "Tipo:",
                        vec!["Preleva".into(), "Deposito".into(), "Trasferimento".into()],
                        (target as usize).min(2),
                    ),
                    Field::date("Data:", today),
                    Field::money("Importo:", Money::ZERO),
                    Field::text("Numero documento:", ""),
                    Field::text("Beneficiario:", ""),
                    Field::choice("Conto:", account_names.clone(), account_index),
                    Field::choice("Categoria:", category_names.clone(), 0),
                    Field::text("Note:", ""),
                    Field::choice("Conto destinazione:", account_names, 0),
                    Field::money("IVA:", Money::ZERO),
                ],
                target,
            ),
            FormKind::TxEdit => {
                let tx = self.app.db.transaction(target).ok().flatten();
                let income = tx.as_ref().map(|t| t.amount.0 > 0).unwrap_or(false);
                let amount = tx.as_ref().map(|t| t.amount.abs()).unwrap_or(Money::ZERO);
                let date = tx.as_ref().map(|t| t.date).unwrap_or(today);
                let account = tx
                    .as_ref()
                    .and_then(|t| accounts.iter().position(|a| a.id == t.account_id))
                    .unwrap_or(account_index);
                let category = tx
                    .as_ref()
                    .and_then(|t| {
                        self.categories
                            .iter()
                            .position(|c| Some(c.id) == t.category_id)
                    })
                    .map(|index| index + 1)
                    .unwrap_or(0);
                (
                    "Modifica operazione".to_string(),
                    vec![
                        Field::choice(
                            "Tipo:",
                            vec!["Uscita".into(), "Entrata".into()],
                            if income { 1 } else { 0 },
                        ),
                        Field::date("Data:", date),
                        Field::money("Importo:", amount),
                        Field::text(
                            "Numero documento:",
                            tx.as_ref().map(|t| t.number.clone()).unwrap_or_default(),
                        ),
                        Field::text(
                            "Beneficiario:",
                            tx.as_ref().map(|t| t.payee.clone()).unwrap_or_default(),
                        ),
                        Field::choice("Conto:", account_names.clone(), account),
                        Field::choice("Categoria:", category_names.clone(), category),
                        Field::text(
                            "Note:",
                            tx.as_ref().map(|t| t.memo.clone()).unwrap_or_default(),
                        ),
                        Field::money(
                            "IVA:",
                            tx.as_ref()
                                .and_then(|t| t.shown_vat())
                                .unwrap_or(Money::ZERO),
                        ),
                    ],
                    target,
                )
            }
            FormKind::CategoryNew | FormKind::CategoryEdit => {
                let existing = self.categories.iter().find(|c| c.id == target).cloned();
                let (name, kind_index, parent_index, vat_rate) = match &existing {
                    Some(c) => (
                        c.name.clone(),
                        match c.kind {
                            CategoryKind::Expense => 0,
                            CategoryKind::Income => 1,
                            CategoryKind::Transfer => 2,
                        },
                        c.parent_id
                            .and_then(|id| self.categories.iter().position(|x| x.id == id))
                            .map(|p| p + 1)
                            .unwrap_or(0),
                        c.vat_rate,
                    ),
                    None => (String::new(), 0, 0, 0.0),
                };
                (
                    if kind == FormKind::CategoryNew {
                        "Nuova categoria".to_string()
                    } else {
                        "Modifica categoria".to_string()
                    },
                    vec![
                        Field::text("Nome:", name),
                        Field::choice(
                            "Tipo:",
                            vec!["Spesa".into(), "Reddito".into(), "Trasferimento".into()],
                            kind_index,
                        ),
                        Field::choice("Genitore:", category_names.clone(), parent_index),
                        Field::text(
                            "Aliquota IVA %:",
                            if vat_rate > 0.0 {
                                format!("{vat_rate:.2}").replace('.', ",")
                            } else {
                                String::new()
                            },
                        ),
                    ],
                    target,
                )
            }
            FormKind::BudgetEdit => {
                // Senza una riga scelta si parte dalla prima categoria di
                // spesa: il budget riguarda le uscite, non le entrate.
                let index = self
                    .categories
                    .iter()
                    .position(|c| c.id == target)
                    .or_else(|| {
                        self.categories
                            .iter()
                            .position(|c| c.kind == CategoryKind::Expense)
                    })
                    .unwrap_or(0);
                let current = self
                    .categories
                    .get(index)
                    .and_then(|c| self.app.db.budget_amount(c.id, &self.budget_month).ok())
                    .unwrap_or(Money::ZERO);
                let month = self.budget_month.clone();
                (
                    format!("Budget di {}", month_label(&month)),
                    vec![
                        Field::choice(
                            "Categoria:",
                            self.categories.iter().map(|c| c.name.clone()).collect(),
                            index,
                        ),
                        Field::money("Importo pianificato:", current),
                    ],
                    target,
                )
            }
            FormKind::PriceEdit => {
                // Il pulsante dell'intestazione non ha una riga: si parte dal
                // primo titolo del portafoglio.
                let security = self
                    .securities
                    .iter()
                    .find(|s| s.id == target)
                    .or_else(|| self.securities.first())
                    .cloned();
                let target = security.as_ref().map(|s| s.id).unwrap_or(0);
                let (name, price) = match &security {
                    Some(s) => (format!("{} — {}", s.symbol, s.name), s.price),
                    None => ("Titolo".into(), Price::ZERO),
                };
                (
                    format!("Prezzo manuale — {name}"),
                    vec![
                        Field::price("Nuovo prezzo:", price),
                        Field::date("Data quotazione:", today),
                    ],
                    target,
                )
            }
            FormKind::SecurityNew => (
                "Nuovo titolo".to_string(),
                vec![
                    Field::text("Simbolo:", ""),
                    Field::text("Nome:", ""),
                    Field::choice(
                        "Tipo:",
                        vec![
                            "Azione".into(),
                            "Obbligazione".into(),
                            "Fondo comune".into(),
                            "Altro".into(),
                        ],
                        0,
                    ),
                    Field::price("Prezzo:", Price::ZERO),
                ],
                target,
            ),
            FormKind::TradeNew => {
                // Senza conti titoli il primo acquisto ne crea uno: è il
                // procedimento guidato dell'originale, non un vicolo cieco.
                let mut trade_accounts = invest_names.clone();
                trade_accounts.push("Nuovo conto investimenti".to_string());
                let trade_index = if invest_names.is_empty() {
                    0
                } else {
                    invest_index
                };
                (
                    "Acquisto o vendita di titoli".to_string(),
                    vec![
                        Field::choice("Operazione:", vec!["Acquisto".into(), "Vendita".into()], 0),
                        Field::choice("Conto titoli:", trade_accounts, trade_index),
                        Field::choice("Titolo:", security_names.clone(), 0),
                        Field::date("Data:", today),
                        Field::number("Quote:", "1,0000"),
                        Field::price("Prezzo unitario:", Price::ZERO),
                        Field::money("Commissioni:", Money::ZERO),
                        Field::text("Note:", ""),
                        Field::text("Nome nuovo conto:", "Investimenti"),
                    ],
                    target,
                )
            }
            FormKind::HoldingEdit => {
                let record = self
                    .app
                    .db
                    .holdings()
                    .unwrap_or_default()
                    .into_iter()
                    .find(|h| h.id == target);
                let account_index = record
                    .as_ref()
                    .and_then(|h| invest_accounts.iter().position(|a| a.id == h.account_id))
                    .unwrap_or(invest_index);
                let mut account_options = invest_names.clone();
                if account_options.is_empty() {
                    account_options.push("Nuovo conto investimenti".to_string());
                }
                // Una posizione nuova parte da «Nuovo titolo»: il primo titolo
                // dell'elenco sarebbe un indice di borsa e il simbolo digitato
                // finirebbe su quello.
                let mut titles = security_names.clone();
                titles.push("Nuovo titolo".to_string());
                let security_index = record
                    .as_ref()
                    .and_then(|h| self.securities.iter().position(|s| s.id == h.security_id))
                    .unwrap_or(titles.len() - 1);
                let shares = record.as_ref().map(|h| h.shares).unwrap_or(1.0);
                let price = record
                    .as_ref()
                    .map(|h| {
                        if h.shares.abs() > 1e-9 {
                            Price::from_float(h.cost_basis.units() / h.shares)
                        } else {
                            Price::ZERO
                        }
                    })
                    .unwrap_or(Price::ZERO);
                let date = record.as_ref().map(|h| h.date).unwrap_or(today);
                let (symbol, name) = record
                    .as_ref()
                    .and_then(|h| self.securities.iter().find(|s| s.id == h.security_id))
                    .map(|s| (s.symbol.clone(), s.name.clone()))
                    .unwrap_or_default();
                (
                    if record.is_some() {
                        "Modifica posizione".to_string()
                    } else {
                        "Nuova posizione".to_string()
                    },
                    vec![
                        Field::choice("Conto investimenti:", account_options, account_index),
                        Field::choice("Titolo:", titles, security_index),
                        Field::text("Simbolo (solo nuovo titolo):", symbol),
                        Field::text("Nome (solo nuovo titolo):", name),
                        Field::number("Quote:", format!("{shares:.4}").replace('.', ",")),
                        Field::price("Prezzo unitario:", price),
                        Field::date("Data di acquisto:", date),
                        Field::text("Nome nuovo conto:", "Investimenti"),
                    ],
                    target,
                )
            }
            FormKind::LoanAdjust => {
                let kind = target.clamp(0, 2) as usize;
                let labels = ["Nuova rata:", "Nuovi interessi:", "Nuovo saldo residuo:"];
                (
                    format!("Rettifica del piano — {}", Self::loan_adjust_label(kind)),
                    vec![
                        Field::number("Numero rata:", "1"),
                        Field::money(labels[kind], Money::ZERO),
                    ],
                    target.clamp(0, 2),
                )
            }
            FormKind::LoanTerms => {
                // Un prestito esistente va letto dall'archivio per id: lo
                // snapshot `loan_terms` può essere vecchio o assente.
                let loan_accounts: Vec<&Account> = accounts
                    .iter()
                    .filter(|a| a.kind == AccountKind::Loan)
                    .collect();
                let selected_account = if target >= 0 {
                    self.loan_account
                        .filter(|id| loan_accounts.iter().any(|a| a.id == *id))
                } else {
                    None
                };
                let terms = match selected_account {
                    Some(id) => self.app.db.loan_terms(id).ok().flatten().or_else(|| {
                        self.loan_terms
                            .clone()
                            .filter(|terms| terms.account_id == id)
                    }),
                    None => None,
                };
                let principal = terms
                    .as_ref()
                    .map(|t| t.principal)
                    .unwrap_or(Money::from_units(12_000_000));
                let rate = terms.as_ref().map(|t| t.annual_rate).unwrap_or(6.5);
                let months = terms
                    .as_ref()
                    .map(|t| t.months)
                    .unwrap_or_else(|| self.loan_plan.len().max(1) as u32);
                let method = terms
                    .as_ref()
                    .map(|t| t.method.clone())
                    .unwrap_or_else(|| "francese".into());
                let start = terms.as_ref().map(|t| t.start).unwrap_or(today);
                let extra = terms
                    .as_ref()
                    .map(|t| t.extra_payment)
                    .unwrap_or(Money::ZERO);
                let other_expenses = terms
                    .as_ref()
                    .map(|t| t.other_expenses)
                    .unwrap_or(Money::ZERO);
                // Un prestito è un conto: la maschera sceglie quello esistente
                // o ne crea uno nuovo con il nome scritto qui.
                let mut loan_names: Vec<String> =
                    loan_accounts.iter().map(|a| a.name.clone()).collect();
                let new_loan = selected_account.is_none();
                let loan_index = if new_loan {
                    loan_names.len()
                } else {
                    loan_accounts
                        .iter()
                        .position(|a| Some(a.id) == selected_account)
                        .unwrap_or(0)
                };
                loan_names.push("Nuovo prestito".to_string());
                let method_index = loans::LoanMethod::ALL
                    .iter()
                    .position(|m| *m == loans::LoanMethod::parse(&method))
                    .unwrap_or(0);
                (
                    "Termini del prestito".to_string(),
                    vec![
                        Field::money("Capitale:", principal),
                        Field::number("Tasso annuo %:", format!("{rate:.2}").replace('.', ",")),
                        Field::number("Rate (mesi):", months.to_string()),
                        Field::choice(
                            "Metodo:",
                            loans::LoanMethod::ALL
                                .iter()
                                .map(|m| m.label().to_string())
                                .collect(),
                            method_index,
                        ),
                        Field::date("Data inizio:", start),
                        Field::money("Rata extra:", extra),
                        Field::money("Altre spese:", other_expenses),
                        Field::choice("Conto del prestito:", loan_names.clone(), loan_index),
                        Field::text(
                            "Nome nuovo conto:",
                            if new_loan {
                                "Prestito".to_string()
                            } else {
                                String::new()
                            },
                        ),
                    ],
                    target,
                )
            }
            FormKind::InvoiceNew => {
                let product_names: Vec<String> = std::iter::once("(nessuno)".to_string())
                    .chain(
                        self.products
                            .iter()
                            .map(|p| format!("{} — {}", p.name, money(&self.app, p.price))),
                    )
                    .collect();
                (
                    "Nuova fattura".to_string(),
                    vec![
                        Field::text("Numero:", format!("{:04}", self.invoices.len() + 1)),
                        Field::choice(
                            "Tipo:",
                            vec![
                                "Emessa".into(),
                                "Ricevuta".into(),
                                "Nota di credito emessa".into(),
                                "Nota di credito ricevuta".into(),
                            ],
                            0,
                        ),
                        Field::date("Data:", today),
                        Field::date("Scadenza:", today + chrono::Duration::days(30)),
                        Field::choice("Soggetto:", party_names.clone(), 0),
                        Field::choice("Prodotto:", product_names, 0),
                        Field::text("Descrizione:", ""),
                        Field::money("Imponibile:", Money::ZERO),
                        Field::number("IVA %:", "20"),
                        Field::text("Note:", ""),
                    ],
                    target,
                )
            }
            FormKind::FavoriteAccount => {
                let saved = self.app.db.setting("favorite_accounts").unwrap_or_default();
                let mut ids: Vec<i64> = saved
                    .split(',')
                    .filter_map(|value| value.trim().parse::<i64>().ok())
                    .collect();
                if ids.is_empty() {
                    if let Some(id) = self
                        .app
                        .db
                        .setting("favorite_account")
                        .and_then(|value| value.parse::<i64>().ok())
                    {
                        ids.push(id);
                    }
                }
                let mut names = vec!["(nessuno)".to_string()];
                names.extend(account_names.clone());
                let mut fields = Vec::new();
                for slot in 0..3 {
                    let selected = ids
                        .get(slot)
                        .and_then(|id| {
                            self.app
                                .accounts
                                .iter()
                                .position(|account| account.id == *id)
                        })
                        .map(|index| index + 1)
                        .unwrap_or(0);
                    fields.push(Field::choice(
                        match slot {
                            0 => "Conto preferito 1:",
                            1 => "Conto preferito 2:",
                            _ => "Conto preferito 3:",
                        },
                        names.clone(),
                        selected,
                    ));
                }
                ("Scegli conti preferiti".to_string(), fields, target)
            }
            FormKind::ProductEdit => {
                let existing = products::find(&self.products, target);
                (
                    if existing.is_some() {
                        "Modifica prodotto".to_string()
                    } else {
                        "Nuovo prodotto".to_string()
                    },
                    vec![
                        Field::text(
                            "Nome:",
                            existing.map(|p| p.name.clone()).unwrap_or_default(),
                        ),
                        Field::text(
                            "Unità:",
                            existing
                                .map(|p| p.unit.clone())
                                .unwrap_or_else(|| "unità".into()),
                        ),
                        Field::money("Prezzo:", existing.map(|p| p.price).unwrap_or(Money::ZERO)),
                        Field::number(
                            "IVA %:",
                            existing
                                .map(|p| format!("{:.2}", p.vat).replace('.', ","))
                                .unwrap_or_else(|| "22".into()),
                        ),
                    ],
                    target,
                )
            }
            FormKind::FinancialPlan => {
                let existing = planning::find(&self.plans, target);
                let fallback_date = today
                    .checked_add_months(chrono::Months::new(12))
                    .unwrap_or(today);
                (
                    if existing.is_some() {
                        "Modifica piano finanziario".to_string()
                    } else {
                        "Nuovo piano finanziario".to_string()
                    },
                    vec![
                        Field::text(
                            "Nome dell'obiettivo:",
                            existing.map(|p| p.name.clone()).unwrap_or_default(),
                        ),
                        Field::money(
                            "Importo obiettivo:",
                            existing.map(|p| p.target).unwrap_or(Money::ZERO),
                        ),
                        Field::money(
                            "Già risparmiato:",
                            existing.map(|p| p.saved).unwrap_or(Money::ZERO),
                        ),
                        Field::money(
                            "Versamento mensile:",
                            existing.map(|p| p.monthly).unwrap_or(Money::ZERO),
                        ),
                        Field::date(
                            "Data obiettivo:",
                            existing.map(|p| p.target_date).unwrap_or(fallback_date),
                        ),
                    ],
                    target,
                )
            }
            FormKind::PartyNew => (
                "Nuovo soggetto".to_string(),
                vec![
                    Field::text("Nome:", ""),
                    Field::choice("Tipo:", vec!["Cliente".into(), "Fornitore".into()], 0),
                    Field::text("Partita IVA:", ""),
                    Field::text("Indirizzo:", ""),
                    Field::text("Codice fiscale:", ""),
                    Field::text("Email:", ""),
                ],
                target,
            ),
            FormKind::Options => {
                let sections = self
                    .app
                    .db
                    .setting("home_sections")
                    .and_then(|value| value.parse::<u8>().ok())
                    .unwrap_or(0x0F);
                (
                    "Opzioni".to_string(),
                    vec![
                        Field::choice(
                            "Valuta di visualizzazione:",
                            vec!["Lira italiana (ITL)".into(), "Euro (EUR)".into()],
                            if currency == "EUR" { 1 } else { 0 },
                        ),
                        Field::text("Archivio:", archive_display(&self.app.db_path)),
                        Field::choice(
                            "Orizzonte previsione:",
                            FORECAST_HORIZONS
                                .iter()
                                .map(|days| format!("{days} giorni"))
                                .collect(),
                            forecast_days_index(self.forecast_days),
                        ),
                        Field::choice(
                            "Vista previsione:",
                            vec!["Completa".into(), "Compatta".into(), "Minima".into()],
                            self.forecast_view.index(),
                        ),
                        Field::choice(
                            "Panoramica: operazioni",
                            vec!["Sì".into(), "No".into()],
                            if sections & 0x01 != 0 { 0 } else { 1 },
                        ),
                        Field::choice(
                            "Panoramica: centri",
                            vec!["Sì".into(), "No".into()],
                            if sections & 0x02 != 0 { 0 } else { 1 },
                        ),
                        Field::choice(
                            "Panoramica: conti",
                            vec!["Sì".into(), "No".into()],
                            if sections & 0x04 != 0 { 0 } else { 1 },
                        ),
                        Field::choice(
                            "Panoramica: annunci",
                            vec!["Sì".into(), "No".into()],
                            if sections & 0x08 != 0 { 0 } else { 1 },
                        ),
                    ],
                    target,
                )
            }
            FormKind::Find => (
                "Trova e sostituisci".to_string(),
                vec![
                    Field::text("Trova:", ""),
                    Field::text("Sostituisci con:", ""),
                    Field::choice(
                        "Campo:",
                        vec!["Beneficiario".into(), "Note".into(), "Categoria".into()],
                        2,
                    ),
                    Field::choice("Distingui maiuscole:", vec!["No".into(), "Sì".into()], 0),
                    Field::choice("Parola intera:", vec!["No".into(), "Sì".into()], 0),
                ],
                target,
            ),
            FormKind::Reconcile => {
                let account = if target != 0 {
                    target
                } else {
                    self.account.unwrap_or(0)
                };
                let balance = self.app.db.balance(account).unwrap_or(Money::ZERO);
                (
                    "Riconcilia conto".to_string(),
                    vec![
                        Field::date("Data estratto conto:", today),
                        Field::money("Saldo estratto conto:", balance),
                    ],
                    account,
                )
            }
            FormKind::AutoBudget => {
                let (from, to) = month_bounds(&self.budget_month);
                (
                    "Budget automatico".to_string(),
                    vec![
                        Field::date("Dal:", from),
                        Field::date("Al:", to),
                        Field::choice(
                            "Arrotondamento:",
                            Rounding::ALL
                                .iter()
                                .map(|(label, _)| label.to_string())
                                .collect(),
                            0,
                        ),
                        Field::choice(
                            "Categorie:",
                            vec![
                                "Solo categorie senza budget".into(),
                                "Tutte le categorie".into(),
                            ],
                            0,
                        ),
                    ],
                    target,
                )
            }
            FormKind::Split => {
                let view = self.transactions.iter().find(|v| v.tx.id == target);
                let total = view.map(|v| v.tx.amount).unwrap_or(Money::ZERO);
                let existing = view.map(|v| v.splits.clone()).unwrap_or_default();
                let cat_at = |id: Option<i64>| {
                    self.categories
                        .iter()
                        .position(|c| Some(c.id) == id)
                        .map(|index| index + 1)
                        .unwrap_or(0)
                };
                let mut fields = Vec::new();
                for line in 0..4 {
                    let split = existing.get(line);
                    let amount = split.map(|s| s.amount).unwrap_or(if line == 0 {
                        total
                    } else {
                        Money::ZERO
                    });
                    let index = split.map(|s| cat_at(s.category_id)).unwrap_or_else(|| {
                        if line == 0 {
                            cat_at(view.and_then(|v| v.tx.category_id))
                        } else {
                            0
                        }
                    });
                    fields.push(Field::choice(
                        match line {
                            0 => "Categoria 1:",
                            1 => "Categoria 2:",
                            2 => "Categoria 3:",
                            _ => "Categoria 4:",
                        },
                        category_names.clone(),
                        index,
                    ));
                    fields.push(Field::money(
                        match line {
                            0 => "Importo 1:",
                            1 => "Importo 2:",
                            2 => "Importo 3:",
                            _ => "Importo 4:",
                        },
                        amount,
                    ));
                }
                ("Fraziona operazione".to_string(), fields, target)
            }
            FormKind::ChequeSetup => {
                let c = &self.app.cheques;
                (
                    "Imposta assegni".to_string(),
                    vec![
                        Field::text("Banca:", c.bank.clone()),
                        Field::text("Intestatario:", c.holder.clone()),
                        Field::text("Coordinate:", c.account.clone()),
                        Field::number("Primo numero:", c.start_number.to_string()),
                        Field::text("Memo:", c.memo.clone()),
                    ],
                    0,
                )
            }
            FormKind::PrintCheques => (
                "Stampa assegni".to_string(),
                vec![
                    Field::number("Primo numero:", self.app.cheques.start_number.to_string()),
                    Field::number("Quanti assegni:", "1"),
                ],
                0,
            ),
            FormKind::ReportRename => (
                "Rinomina rendiconto".to_string(),
                vec![Field::text(
                    "Nuovo nome del rendiconto:",
                    self.app.report_title.clone(),
                )],
                0,
            ),
            FormKind::ReportSetup => (
                "Imposta rendiconto".to_string(),
                vec![
                    Field::text("Titolo del rendiconto:", self.app.report_title.clone()),
                    Field::choice(
                        "Dettaglio per categoria:",
                        vec!["Sì".into(), "No".into()],
                        if self.app.report_detail { 0 } else { 1 },
                    ),
                    Field::choice(
                        "Percentuali nei grafici:",
                        vec!["Sì".into(), "No".into()],
                        if self.app.report_show_percent { 0 } else { 1 },
                    ),
                    Field::choice(
                        "Confronto con l'anno prima:",
                        vec!["Sì".into(), "No".into()],
                        if self.app.report_compare { 0 } else { 1 },
                    ),
                    Field::text(
                        "Nome per salvare il rendiconto:",
                        self.app.report_preset.clone().unwrap_or_default(),
                    ),
                ],
                0,
            ),
            FormKind::PortfolioView => (
                "Visualizza portafoglio".to_string(),
                vec![
                    Field::choice(
                        "Ordina per:",
                        vec!["Nome".into(), "Valore".into(), "Guadagno".into()],
                        self.app
                            .db
                            .setting("portfolio_sort")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(0)
                            .min(2),
                    ),
                    Field::choice(
                        "Raggruppa per conto:",
                        vec!["Sì".into(), "No".into()],
                        if self
                            .app
                            .db
                            .setting("portfolio_group")
                            .map(|v| v == "0")
                            .unwrap_or(false)
                        {
                            1
                        } else {
                            0
                        },
                    ),
                    Field::choice(
                        "Colonne:",
                        vec!["Tutte".into(), "Sintesi (nome, valuta, valore)".into()],
                        self.app
                            .db
                            .setting("portfolio_columns")
                            .map(|v| if v == "1" { 1 } else { 0 })
                            .unwrap_or(0),
                    ),
                ],
                0,
            ),
            FormKind::Printer => {
                let p = &self.app.printer;
                (
                    "Imposta grafici e rendiconti".to_string(),
                    vec![
                        Field::choice(
                            "Formato:",
                            PrinterSettings::PAPERS
                                .iter()
                                .map(|(n, _, _)| (*n).to_string())
                                .collect(),
                            p.paper.min(PrinterSettings::PAPERS.len() - 1),
                        ),
                        Field::choice(
                            "Orientamento:",
                            vec!["Verticale".into(), "Orizzontale".into()],
                            if p.landscape { 1 } else { 0 },
                        ),
                        Field::number("Margine (pt):", format!("{:.0}", p.margin)),
                        Field::choice(
                            "Invia alla stampante:",
                            vec!["Sì".into(), "No".into()],
                            if p.print_after_save { 0 } else { 1 },
                        ),
                        Field::choice(
                            "Modello:",
                            PrintStyle::ALL
                                .iter()
                                .map(|s| s.label().to_string())
                                .collect(),
                            PrintStyle::ALL
                                .iter()
                                .position(|s| *s == p.style)
                                .unwrap_or(0),
                        ),
                    ],
                    0,
                )
            }
            FormKind::InvoiceSetup => {
                let s = &self.app.invoice_settings;
                let company = if self.company.is_empty() {
                    s.company.clone()
                } else {
                    self.company.clone()
                };
                (
                    "Imposta fattura".to_string(),
                    vec![
                        Field::text("Ragione sociale:", company),
                        Field::text("Indirizzo:", s.address.clone()),
                        Field::text("Partita IVA:", s.vat.clone()),
                        Field::text("Codice fiscale:", s.tax_code.clone()),
                        Field::text("IBAN:", s.iban.clone()),
                        Field::text("Piè di pagina:", s.footer.clone()),
                        Field::number("Giorni di pagamento:", s.terms.to_string()),
                    ],
                    0,
                )
            }
            FormKind::Advice => {
                let a = &self.app.advice;
                let yes_no = vec!["Sì".to_string(), "No".to_string()];
                (
                    "Suggerimenti".to_string(),
                    vec![
                        Field::choice(
                            "Portafoglio:",
                            yes_no.clone(),
                            if a.portfolio { 0 } else { 1 },
                        ),
                        Field::choice(
                            "Schermata principale:",
                            yes_no.clone(),
                            if a.home { 0 } else { 1 },
                        ),
                        Field::choice("Budget:", yes_no, if a.budget { 0 } else { 1 }),
                    ],
                    0,
                )
            }
            FormKind::NewFile => (
                "Nuovo file".to_string(),
                vec![Field::text("Nome del file:", "")],
                0,
            ),
            FormKind::Unlock => ("Cifra".to_string(), vec![Field::text("Password:", "")], 0),
            FormKind::MnyPassword => (
                "Archivio protetto".to_string(),
                vec![Field::text("Password dell'archivio:", "")],
                0,
            ),
            FormKind::Password => {
                let mut fields = Vec::new();
                if self.app.has_password() {
                    fields.push(Field::text("Password attuale:", ""));
                }
                fields.push(Field::text("Nuova password:", ""));
                fields.push(Field::text("Conferma password:", ""));
                ("Password".to_string(), fields, 0)
            }
            FormKind::Calculator => (
                "Calcolatrice".to_string(),
                vec![
                    Field::money("Primo valore:", Money::ZERO),
                    Field::choice(
                        "Operazione:",
                        vec!["+".into(), "−".into(), "×".into(), "÷".into()],
                        0,
                    ),
                    Field::money("Secondo valore:", Money::ZERO),
                ],
                target,
            ),
            FormKind::ImportReport => {
                ("Rapportino di importazione".to_string(), Vec::new(), target)
            }
            FormKind::PrintPreview => (
                if self.page == Page::Register {
                    "Anteprima di stampa — registro".to_string()
                } else {
                    "Anteprima di stampa — rendiconto".to_string()
                },
                Vec::new(),
                target,
            ),
        };

        // L'anteprima e il rapportino sono fogli, non maschere: le righe
        // arrivano dallo stesso testo che finisce nel PDF o nel resoconto.
        if kind == FormKind::PrintPreview {
            self.sheet = self.preview_sheet();
        }
        let preview = if matches!(kind, FormKind::PrintPreview | FormKind::ImportReport) {
            std::mem::take(&mut self.sheet)
        } else {
            Vec::new()
        };

        self.form = Some(Form {
            kind,
            title,
            fields,
            focus: 0,
            error: String::new(),
            notice: String::new(),
            preview,
            target: target_used,
            replace: true,
        });
    }

    pub(super) fn form_active(&self) -> bool {
        self.form.is_some()
    }

    pub(super) fn form_kind(&self) -> Option<FormKind> {
        self.form.as_ref().map(|f| f.kind)
    }

    fn loan_adjust_label(kind: usize) -> &'static str {
        ["Rettifica rata", "Rettifica interessi", "Rettifica saldo"][kind.min(2)]
    }

    /// Testo dell'anteprima: lo stesso rendiconto che finisce nel PDF, riga per
    /// riga. `shortcut: una schermata sola, si pagina quando la stampa avrà
    /// un selettore di foglio.`
    fn preview_sheet(&self) -> Vec<String> {
        let page = if self.page == Page::Register {
            self.app.register_page()
        } else {
            self.app.report_page()
        };
        let mut lines = vec![page.title.clone()];
        if !page.subtitle.is_empty() {
            lines.push(page.subtitle.clone());
        }
        lines.push(String::new());
        for section in &page.sections {
            if !section.heading.is_empty() {
                lines.push(section.heading.clone());
            }
            for row in &section.rows {
                lines.push(row.cells.join("    "));
            }
            if !section.note.is_empty() {
                lines.push(section.note.clone());
            }
            lines.push(String::new());
        }
        if lines.len() > 34 {
            lines.truncate(34);
            lines.push("… il resto è nel documento stampato".to_string());
        }
        lines
    }

    fn close_form(&mut self) {
        self.form = None;
        self.hits.clear();
    }

    /// Tasto premuto mentre un modulo è aperto.
    pub(super) fn form_key(&mut self, code: usize) -> bool {
        let Some(form) = self.form.as_mut() else {
            return false;
        };
        match code {
            0x1B if form.kind != FormKind::Unlock => {
                self.close_form();
                true
            }
            0x1B => true, // l'archivio protetto non si chiude con Esc
            0x0D => {
                self.form_submit();
                true
            }
            0x09 => {
                form.focus = (form.focus + 1) % form.fields.len().max(1);
                form.replace = true;
                true
            }
            0x08 => {
                let focus = form.focus;
                if let Some(field) = form.fields.get_mut(focus) {
                    if field.kind != FieldKind::Choice {
                        field.value.pop();
                    }
                }
                true
            }
            0x26 | 0x28 => {
                let focus = form.focus;
                let delta = if code == 0x26 { -1 } else { 1 };
                if let Some(field) = form.fields.get_mut(focus) {
                    if field.kind == FieldKind::Choice && !field.options.is_empty() {
                        let len = field.options.len() as i32;
                        field.index = ((field.index as i32 + delta).rem_euclid(len)) as usize;
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Carattere digitato nel campo in primo piano.
    pub(super) fn form_char(&mut self, ch: char) -> bool {
        let Some(form) = self.form.as_mut() else {
            return false;
        };
        if ch.is_control() {
            return false;
        }
        let focus = form.focus;
        let replace = std::mem::take(&mut form.replace);
        if let Some(field) = form.fields.get_mut(focus) {
            if replace && field.kind != FieldKind::Choice {
                field.value.clear();
            }
            match field.kind {
                FieldKind::Choice => {
                    if ch == ' ' && !field.options.is_empty() {
                        field.index = (field.index + 1) % field.options.len();
                    }
                }
                FieldKind::Money | FieldKind::Number => {
                    // Solo cifre, separatore decimale e segno meno.
                    if ch.is_ascii_digit() || ch == ',' || ch == '.' || ch == '-' {
                        if field.value.len() < 18 {
                            field.value.push(ch);
                        }
                    }
                }
                FieldKind::Date => {
                    if ch.is_ascii_digit() || ch == '/' {
                        if field.value.len() < 10 {
                            field.value.push(ch);
                        }
                    }
                }
                FieldKind::Text => {
                    if field.value.len() < 70 {
                        field.value.push(ch);
                    }
                }
            }
        }
        form.error.clear();
        true
    }

    /// Esegue l'operazione del modulo. Restituisce `true` se il modulo si
    /// chiude, così la finestra ridisegna la pagina aggiornata.
    pub(super) fn form_submit(&mut self) -> bool {
        // Copia di lavoro: mentre il modulo salva, `self` serve mutabile.
        let Some(form) = self.form.clone() else {
            return false;
        };
        let kind = form.kind;
        let target = form.target;

        // La calcolatrice non chiude il modulo: mostra il risultato.
        if kind == FormKind::Calculator {
            let a = money_field(&form.fields[0]);
            let b = money_field(&form.fields[2]);
            let op = form.fields[1].index;
            let outcome = match (a, b) {
                (Ok(a), Ok(b)) => match op {
                    0 => Ok(a + b),
                    1 => Ok(a - b),
                    2 => Ok(a.mul_f64(b.units())),
                    _ => {
                        if b.is_zero() {
                            Err("Divisione per zero.".to_string())
                        } else {
                            Ok(Money((a.cents() as f64 / b.units() * 100.0).round() as i64))
                        }
                    }
                },
                (Err(e), _) | (_, Err(e)) => Err(e),
            };
            if let Some(form) = self.form.as_mut() {
                match outcome {
                    Ok(value) => {
                        form.notice = format!("Risultato: {}", money(&self.app, value));
                        form.error.clear();
                    }
                    Err(err) => {
                        form.error = err;
                        form.notice.clear();
                    }
                }
            }
            return false;
        }

        let result: Result<String, String> = match kind {
            FormKind::AccountNew => (|| {
                let name = form.value(0).trim().to_string();
                if name.is_empty() {
                    return Err("Il nome del conto è obbligatorio.".into());
                }
                let kind = match form.fields[1].index {
                    1 => AccountKind::Cash,
                    2 => AccountKind::CreditCard,
                    3 => AccountKind::Investment,
                    4 => AccountKind::Loan,
                    5 => AccountKind::Asset,
                    6 => AccountKind::Invoice,
                    _ => AccountKind::Bank,
                };
                let opening = money_field(&form.fields[2])?;
                let mut account = Account::new(name.clone(), kind);
                account.opening_balance = opening;
                account.number = form.value(3).trim().to_string();
                account.institution = form.value(4).trim().to_string();
                account.currency = if form.fields[5].index == 1 {
                    "EUR".to_string()
                } else {
                    "ITL".to_string()
                };
                account.purchased_on = Some(date_field(&form.fields[6])?);
                account.note = form.value(7).trim().to_string();
                self.app
                    .db
                    .save_account(&mut account)
                    .map_err(|e| format!("Conto non salvato: {e}"))?;
                self.app.reload();
                self.account = Some(account.id);
                Ok(format!("Conto «{name}» creato"))
            })(),
            FormKind::ScheduledNew => (|| {
                let date = date_field(&form.fields[0])?;
                let payee = form.value(1).trim().to_string();
                let amount = money_field(&form.fields[2])?;
                if payee.is_empty() {
                    return Err("Indicare il beneficiario della scadenza.".into());
                }
                if amount.is_zero() {
                    return Err("L'importo della scadenza non può essere zero.".into());
                }
                let account = self
                    .app
                    .accounts
                    .get(form.fields[3].index)
                    .map(|a| a.id)
                    .ok_or_else(|| "Scegliere un conto.".to_string())?;
                let category = category_at(&self.categories, form.fields[4].index);
                let unit = Unit::ALL[form.fields[5].index.min(Unit::ALL.len() - 1)];
                let every = if unit == Unit::Once {
                    1
                } else {
                    let text = form.value(6);
                    let text = text.trim();
                    let every: u32 = if text.is_empty() {
                        1
                    } else {
                        text.parse().map_err(|_| {
                            "L'intervallo deve essere un numero di unità.".to_string()
                        })?
                    };
                    if !(1..=99).contains(&every) {
                        return Err("L'intervallo va da 1 a 99 unità.".into());
                    }
                    every
                };

                // Una modifica conserva le proprietà che il modulo non
                // mostra (rata residua, promemoria, frazionamenti); il giorno
                // d'ancoraggio cambia solo se cambia davvero la data.
                let existing = self.scheduled.iter().find(|s| s.id == form.target).cloned();
                let sign = existing
                    .as_ref()
                    .map(|s| if s.amount.0 < 0 { -1 } else { 1 })
                    .unwrap_or(-1);
                let mut item = Scheduled {
                    id: form.target,
                    account_id: account,
                    due_date: date,
                    amount: Money(sign * amount.abs().0),
                    payee,
                    category_id: category,
                    recurrence: unit.key().to_string(),
                    every,
                    anchor_day: existing
                        .as_ref()
                        .filter(|s| s.due_date == date)
                        .map(|s| s.anchor_day)
                        .unwrap_or_else(|| date.day()),
                    remaining: existing.as_ref().and_then(|s| s.remaining),
                    auto: existing.as_ref().map(|s| s.auto).unwrap_or(false),
                    notice: existing.as_ref().map(|s| s.notice).unwrap_or(7),
                    memo: form.value(7).trim().to_string(),
                    splits: existing.map(|s| s.splits).unwrap_or_default(),
                };
                self.app
                    .db
                    .save_scheduled(&mut item)
                    .map_err(|e| format!("Scadenza non salvata: {e}"))?;
                self.scheduled = self.app.db.scheduled().unwrap_or_default();
                if item.id != 0 && form.target != 0 {
                    return Ok(format!("Scadenza aggiornata: {}", date_it(date)));
                }
                Ok(format!("Scadenza salvata: {}", date_it(date)))
            })(),
            FormKind::ScheduledPay => (|| {
                let date = date_field(&form.fields[0])?;
                let payee = form.value(1).trim().to_string();
                let amount = money_field(&form.fields[2])?;
                if amount.is_zero() {
                    return Err("L'importo del pagamento non può essere zero.".into());
                }
                let account = self
                    .app
                    .accounts
                    .get(form.fields[3].index)
                    .map(|a| a.id)
                    .ok_or_else(|| "Scegliere un conto.".to_string())?;
                let category = category_at(&self.categories, form.fields[4].index);
                let memo = form.value(5).trim().to_string();
                let mut tx = Transaction::new(account, date, -amount.abs());
                tx.payee = payee.clone();
                tx.category_id = category;
                tx.memo = memo;
                tx.cleared = false;
                self.app
                    .db
                    .save_transaction(&mut tx)
                    .map_err(|e| format!("Pagamento non registrato: {e}"))?;
                // La scadenza avanza alla rata successiva; se la serie è
                // esaurita viene eliminata, come fa Money dopo l'ultima rata.
                if let Some(item) = self.scheduled.iter().find(|s| s.id == target).cloned() {
                    let mut item = item;
                    if item.advance() {
                        let _ = self.app.db.save_scheduled(&mut item);
                    } else {
                        let _ = self.app.db.delete_scheduled(item.id);
                    }
                }
                self.scheduled = self.app.db.scheduled().unwrap_or_default();
                self.reload();
                Ok(format!(
                    "Pagamento di {} registrato su {}",
                    money(&self.app, amount.abs()),
                    self.app.account_name(account)
                ))
            })(),
            FormKind::TxNew => (|| {
                let kind = form.fields[0].index.min(2);
                let date = date_field(&form.fields[1])?;
                let amount = money_field(&form.fields[2])?;
                if amount.is_zero() {
                    return Err("L'importo dell'operazione non può essere zero.".into());
                }
                let account = self
                    .app
                    .accounts
                    .get(form.fields[5].index)
                    .map(|a| a.id)
                    .ok_or_else(|| "Scegliere un conto.".to_string())?;
                let saved_id = if kind == 2 {
                    let destination = self
                        .app
                        .accounts
                        .get(form.fields[8].index)
                        .map(|a| a.id)
                        .ok_or_else(|| "Scegliere il conto di destinazione.".to_string())?;
                    self.save_transfer(
                        account,
                        destination,
                        date,
                        amount,
                        &form.value(4),
                        &form.value(3),
                        &form.value(7),
                    )?
                } else {
                    let mut tx = Transaction::new(
                        account,
                        date,
                        if kind == 1 {
                            amount.abs()
                        } else {
                            -amount.abs()
                        },
                    );
                    tx.number = form.value(3).trim().to_string();
                    tx.payee = form.value(4).trim().to_string();
                    tx.category_id = category_at(&self.categories, form.fields[6].index);
                    tx.memo = form.value(7).trim().to_string();
                    let rate = tx
                        .category_id
                        .and_then(|id| self.categories.iter().find(|c| c.id == id))
                        .map(|c| c.vat_rate)
                        .unwrap_or(0.0);
                    if rate > 0.0 {
                        let typed = money_field(&form.fields[9]).unwrap_or(Money::ZERO);
                        if typed.is_zero() {
                            tx.recalculate_vat(rate);
                        } else {
                            tx.set_vat_user(typed);
                        }
                    } else {
                        let typed = money_field(&form.fields[9]).unwrap_or(Money::ZERO);
                        if !typed.is_zero() {
                            return Err("La categoria non applica l'IVA.".into());
                        }
                    }
                    self.app
                        .db
                        .save_transaction(&mut tx)
                        .map_err(|e| format!("Operazione non salvata: {e}"))?;
                    tx.id
                };
                if self.page == Page::Register {
                    self.register_selected_id = Some(saved_id);
                    self.load_register();
                }
                self.reload_transactions();
                if self.transactions.iter().any(|row| row.tx.id == saved_id) {
                    self.tx_selected_id = Some(saved_id);
                    self.reload_transactions();
                }
                // L'elenco è in ordine di data: la nuova riga è in fondo.
                self.scroll = (self.max_scroll() / 16) * 16;
                Ok(format!("Operazione salvata: {}", date_it(date)))
            })(),
            FormKind::TxEdit => (|| {
                let income = form.fields[0].index == 1;
                let date = date_field(&form.fields[1])?;
                let amount = money_field(&form.fields[2])?;
                if amount.is_zero() {
                    return Err("L'importo dell'operazione non può essere zero.".into());
                }
                let account = self
                    .app
                    .accounts
                    .get(form.fields[5].index)
                    .map(|a| a.id)
                    .ok_or_else(|| "Scegliere un conto.".to_string())?;
                let mut tx = self
                    .app
                    .db
                    .transaction(form.target)
                    .map_err(|e| format!("Operazione non letta: {e}"))?
                    .ok_or_else(|| "L'operazione non esiste più: riaprire l'elenco.".to_string())?;
                tx.account_id = account;
                tx.date = date;
                tx.amount = if income { amount.abs() } else { -amount.abs() };
                tx.number = form.value(3).trim().to_string();
                tx.payee = form.value(4).trim().to_string();
                tx.category_id = category_at(&self.categories, form.fields[6].index);
                tx.memo = form.value(7).trim().to_string();
                let rate = tx
                    .category_id
                    .and_then(|id| self.categories.iter().find(|c| c.id == id))
                    .map(|c| c.vat_rate)
                    .unwrap_or(0.0);
                let original = tx.shown_vat().unwrap_or(Money::ZERO);
                let manual = tx.vat_user.is_some();
                let typed = money_field(&form.fields[8]).unwrap_or(Money::ZERO);
                if rate > 0.0 && tx.transfer_account_id.is_none() {
                    if !typed.is_zero() && (manual || typed != original) {
                        tx.set_vat_user(typed);
                    } else {
                        tx.recalculate_vat(rate);
                    }
                } else if !typed.is_zero() && typed != original {
                    return Err("La categoria non applica l'IVA.".into());
                } else {
                    tx.vat = None;
                    tx.vat_user = None;
                }
                self.app
                    .db
                    .save_transaction(&mut tx)
                    .map_err(|e| format!("Operazione non salvata: {e}"))?;
                self.app.reload();
                self.reload();
                if self.page == Page::Register {
                    self.load_register();
                }
                Ok(format!("Operazione modificata: {}", date_it(date)))
            })(),
            FormKind::CategoryNew | FormKind::CategoryEdit => (|| {
                let name = form.value(0).trim().to_string();
                if name.is_empty() {
                    return Err("Il nome della categoria è obbligatorio.".into());
                }
                let kind = match form.fields[1].index {
                    1 => CategoryKind::Income,
                    2 => CategoryKind::Transfer,
                    _ => CategoryKind::Expense,
                };
                let parent = category_at(&self.categories, form.fields[2].index);
                let vat_rate = crate::money::parse_decimal(&form.value(3))
                    .unwrap_or(0.0)
                    .max(0.0);
                let existing = self.categories.iter().find(|c| c.id == target).cloned();
                let mut category = match existing {
                    Some(mut c) => {
                        c.name = name;
                        c.kind = kind;
                        c.parent_id = parent;
                        c.vat_rate = vat_rate;
                        c
                    }
                    None => Category {
                        id: 0,
                        name,
                        kind,
                        parent_id: parent,
                        vat_rate,
                    },
                };
                self.app
                    .db
                    .save_category(&mut category)
                    .map_err(|e| format!("Categoria non salvata: {e}"))?;
                self.cat_selected = category.id;
                self.categories = self.app.db.categories().unwrap_or_default();
                self.app.categories = self.categories.clone();
                Ok(format!("Categoria «{}» salvata", category.name))
            })(),
            FormKind::BudgetEdit => (|| {
                let category = self
                    .categories
                    .get(form.fields[0].index)
                    .map(|c| (c.id, c.name.clone()))
                    .ok_or_else(|| "Scegliere una categoria.".to_string())?;
                let amount = money_field(&form.fields[1])?;
                self.app
                    .db
                    .set_budget(category.0, &self.budget_month, amount.abs())
                    .map_err(|e| format!("Budget non salvato: {e}"))?;
                Ok(format!(
                    "Budget di «{}» per {}: {}",
                    category.1,
                    month_label(&self.budget_month),
                    money(&self.app, amount.abs())
                ))
            })(),
            FormKind::PriceEdit => (|| {
                let price = price_field(&form.fields[0])?;
                if price.milli() <= 0 {
                    return Err("Il prezzo deve essere maggiore di zero.".into());
                }
                self.app
                    .db
                    .set_security_price(target, price)
                    .map_err(|e| format!("Prezzo non salvato: {e}"))?;
                self.app.reload();
                self.securities = self.app.securities.clone();
                self.holdings = self.app.holdings.clone();
                Ok(format!(
                    "Prezzo aggiornato: {}",
                    price_text(price, &self.app.settings_currency)
                ))
            })(),
            FormKind::SecurityNew => (|| {
                let symbol = form.value(0).trim().to_uppercase();
                let name = form.value(1).trim().to_string();
                if symbol.is_empty() || name.is_empty() {
                    return Err("Simbolo e nome del titolo sono obbligatori.".into());
                }
                let kind = match form.fields[2].index {
                    1 => "Obbligazione",
                    2 => "Fondo comune",
                    3 => "Altro",
                    _ => "Azione",
                };
                let price = price_field(&form.fields[3])?;
                let mut security = Security {
                    id: 0,
                    symbol: symbol.clone(),
                    name,
                    kind: kind.to_string(),
                    price,
                    prev_close: price,
                    prev_year_close: Price::ZERO,
                };
                self.app
                    .db
                    .save_security(&mut security)
                    .map_err(|e| format!("Titolo non salvato: {e}"))?;
                self.app.reload();
                self.securities = self.app.securities.clone();
                Ok(format!("Titolo {symbol} aggiunto"))
            })(),
            FormKind::TradeNew => (|| {
                let kind = if form.fields[0].index == 1 {
                    InvestKind::Sell
                } else {
                    InvestKind::Buy
                };
                let invest_ids: Vec<i64> = self
                    .app
                    .accounts
                    .iter()
                    .filter(|a| a.kind == AccountKind::Investment)
                    .map(|a| a.id)
                    .collect();
                let account = match invest_ids.get(form.fields[1].index) {
                    Some(id) => *id,
                    None => {
                        let name = form.value(8).trim().to_string();
                        if name.is_empty() {
                            return Err("Il nome del conto titoli è obbligatorio.".into());
                        }
                        let mut account = Account::new(name, AccountKind::Investment);
                        self.app
                            .db
                            .save_account(&mut account)
                            .map_err(|e| format!("Conto titoli non salvato: {e}"))?;
                        account.id
                    }
                };
                let security = self
                    .securities
                    .get(form.fields[2].index)
                    .map(|s| s.id)
                    .ok_or_else(|| "Scegliere un titolo.".to_string())?;
                let date = date_field(&form.fields[3])?;
                let shares = number_field(&form.fields[4])?;
                if shares <= 0.0 {
                    return Err("Le quote devono essere maggiori di zero.".into());
                }
                let price = price_field(&form.fields[5])?;
                let fee = money_field(&form.fields[6])?;
                let mut tx = InvestmentTx::new(account, security, date, kind);
                tx.shares = shares;
                tx.price = price;
                tx.fee = fee;
                tx.amount = Money::ZERO;
                tx.memo = form.value(7).trim().to_string();
                self.app
                    .save_investment(tx)
                    .map_err(|e| format!("Movimento non salvato: {e}"))?;
                self.securities = self.app.securities.clone();
                self.holdings = self.app.holdings.clone();
                Ok(format!("{} registrato: {:.4} quote", kind.label(), shares))
            })(),
            FormKind::HoldingEdit => (|| {
                let invest_ids: Vec<i64> = self
                    .app
                    .accounts
                    .iter()
                    .filter(|a| a.kind == AccountKind::Investment)
                    .map(|a| a.id)
                    .collect();
                let account_id = match invest_ids.get(form.fields[0].index) {
                    Some(id) => *id,
                    None => {
                        let name = form.value(7).trim().to_string();
                        if name.is_empty() {
                            return Err(
                                "Il nome del nuovo conto investimenti è obbligatorio.".into()
                            );
                        }
                        let mut account = Account::new(name, AccountKind::Investment);
                        self.app
                            .db
                            .save_account(&mut account)
                            .map_err(|e| format!("Conto investimenti non salvato: {e}"))?;
                        account.id
                    }
                };
                let shares = number_field(&form.fields[4])?;
                if !shares.is_finite() || shares <= 0.0 {
                    return Err("Le quote devono essere maggiori di zero.".into());
                }
                let price = price_field(&form.fields[5])?;
                if price.milli() < 0 {
                    return Err("Il prezzo non può essere negativo.".into());
                }
                let date = date_field(&form.fields[6])?;
                let security_id = if form.fields[1].index >= self.securities.len() {
                    let symbol = form.value(2).trim().to_uppercase();
                    if symbol.is_empty() {
                        return Err("Scrivere il simbolo del nuovo titolo.".into());
                    }
                    match self
                        .securities
                        .iter()
                        .find(|s| s.symbol.eq_ignore_ascii_case(&symbol))
                    {
                        Some(security) => security.id,
                        None => {
                            let name = form.value(3).trim().to_string();
                            let mut security = Security {
                                id: 0,
                                symbol: symbol.clone(),
                                name: if name.is_empty() { symbol } else { name },
                                kind: "Azione".into(),
                                price,
                                prev_close: price,
                                prev_year_close: Price::ZERO,
                            };
                            self.app
                                .db
                                .save_security(&mut security)
                                .map_err(|e| format!("Titolo non salvato: {e}"))?;
                            security.id
                        }
                    }
                } else {
                    self.securities
                        .get(form.fields[1].index)
                        .map(|s| s.id)
                        .ok_or_else(|| "Scegliere un titolo.".to_string())?
                };
                let mut holding = match target {
                    0 => Holding {
                        id: 0,
                        account_id,
                        security_id,
                        shares: 0.0,
                        cost_basis: Money::ZERO,
                        date,
                    },
                    id => self
                        .app
                        .db
                        .holdings()
                        .map_err(|e| format!("Posizioni non lette: {e}"))?
                        .into_iter()
                        .find(|h| h.id == id)
                        .ok_or_else(|| "Posizione non trovata.".to_string())?,
                };
                if self
                    .app
                    .db
                    .holdings()
                    .map_err(|e| format!("Posizioni non lette: {e}"))?
                    .into_iter()
                    .any(|h| {
                        h.id != holding.id
                            && h.account_id == account_id
                            && h.security_id == security_id
                    })
                {
                    // Non fondere le quote: una nuova posizione sullo stesso
                    // titolo sovrascriverebbe quelle esistenti.
                    return Err(
                        "Esiste già una posizione per questo titolo in questo conto: aprirla dall'elenco."
                            .into(),
                    );
                }
                let pair_changed = target != 0
                    && (holding.account_id != account_id || holding.security_id != security_id);
                let has_movements = self
                    .app
                    .db
                    .investment_transactions(Some(account_id))
                    .unwrap_or_default()
                    .iter()
                    .any(|t| t.security_id == security_id);
                if (holding.id == 0 || pair_changed) && has_movements {
                    return Err(
                        "Questa posizione nasce da operazioni di investimento: si modifica dal registro."
                            .into(),
                    );
                }
                holding.account_id = account_id;
                holding.security_id = security_id;
                holding.shares = shares;
                holding.cost_basis = price.value(shares);
                holding.date = date;
                self.app
                    .db
                    .save_holding(&mut holding)
                    .map_err(|e| format!("Posizione non salvata: {e}"))?;
                self.app.reload();
                self.reload();
                let symbol = self
                    .securities
                    .iter()
                    .find(|s| s.id == security_id)
                    .map(|s| s.symbol.clone())
                    .unwrap_or_default();
                Ok(format!("Posizione {symbol}: {shares:.4} quote"))
            })(),
            FormKind::LoanTerms => (|| {
                let principal = money_field(&form.fields[0])?;
                if principal.cents() <= 0 {
                    return Err("Il capitale deve essere maggiore di zero.".into());
                }
                let rate = number_field(&form.fields[1])?;
                if !(0.0..=100.0).contains(&rate) {
                    return Err("Tasso non valido: usare un valore tra 0 e 100.".into());
                }
                let months = number_field(&form.fields[2])?;
                if months < 1.0 {
                    return Err("Il numero di rate deve essere almeno 1.".into());
                }
                let method = loans::LoanMethod::ALL
                    .get(form.fields[3].index)
                    .copied()
                    .unwrap_or(loans::LoanMethod::French);
                let start = date_field(&form.fields[4])?;
                let extra = money_field(&form.fields[5])?;
                let other_expenses = money_field(&form.fields[6])?;
                if other_expenses.cents() < 0 {
                    return Err("Le altre spese non possono essere negative.".into());
                }
                let loans_existing: Vec<i64> = self
                    .app
                    .accounts
                    .iter()
                    .filter(|a| a.kind == AccountKind::Loan)
                    .map(|a| a.id)
                    .collect();
                let selected = form.fields[7].index;
                // In modifica il conto non si cambia da qui: i campi sono lo
                // snapshot di un solo prestito. Cambiare voce e salvare
                // scriverebbe quei valori su un altro conto.
                if target >= 0 && loans_existing.get(selected).copied() != self.loan_account {
                    return Err(
                        "Per cambiare prestito, riaprire le condizioni dal conto scelto.".into(),
                    );
                }
                let account_id = match loans_existing.get(selected) {
                    Some(id) => *id,
                    None => {
                        let name = form.value(8).trim().to_string();
                        if name.is_empty() {
                            return Err("Il nome del nuovo conto prestito è obbligatorio.".into());
                        }
                        let mut account = Account::new(name.clone(), AccountKind::Loan);
                        self.app
                            .db
                            .save_account(&mut account)
                            .map_err(|e| format!("Conto prestito non salvato: {e}"))?;
                        account.id
                    }
                };
                // Stessa strada dell'app: il motore crea conto, condizioni e piano.
                self.app
                    .setup_loan(
                        account_id,
                        principal,
                        rate,
                        months as u32,
                        method,
                        start,
                        extra,
                        other_expenses,
                    )
                    .map_err(|e| format!("Piano del prestito non salvato: {e}"))?;
                self.loan_account = Some(account_id);
                self.loan_terms = self.app.db.loan_terms(account_id).ok().flatten();
                self.loan_plan = self.app.db.loan_plan(account_id).unwrap_or_default();
                self.reload();
                Ok(format!(
                    "Piano salvato: {} rate, prima rata {}",
                    self.loan_plan.len(),
                    self.loan_plan
                        .first()
                        .map(|r| money(&self.app, r.payment))
                        .unwrap_or_default()
                ))
            })(),
            FormKind::LoanAdjust => (|| {
                let Some(account_id) = self.loan_account else {
                    return Err("Nessun prestito scelto.".into());
                };
                let number = number_field(&form.fields[0])?;
                if number < 1.0 {
                    return Err("Il numero della rata deve essere almeno 1.".into());
                }
                let Some(index) = (number as usize).checked_sub(1) else {
                    return Err("Numero rata non valido.".into());
                };
                if index >= self.loan_plan.len() {
                    return Err(format!(
                        "La rata {} non esiste: il piano ha {} rate.",
                        number,
                        self.loan_plan.len()
                    ));
                }
                let value = money_field(&form.fields[1])?;
                let rate = self
                    .loan_terms
                    .as_ref()
                    .map(|t| t.annual_rate)
                    .unwrap_or(0.0);
                let kind = form.target.clamp(0, 2) as usize;
                match kind {
                    0 => loans::adjust_payment_reflow(&mut self.loan_plan, index, value, rate),
                    1 => loans::adjust_interest(&mut self.loan_plan, index, value),
                    _ => loans::adjust_balance(&mut self.loan_plan, index, value, rate),
                }
                self.app
                    .db
                    .save_loan_plan(account_id, &self.loan_plan)
                    .map_err(|e| format!("Piano non salvato: {e}"))?;
                Ok(format!(
                    "{} applicata alla rata {}.",
                    Self::loan_adjust_label(kind),
                    number
                ))
            })(),
            FormKind::ReportRename => (|| {
                let title = form.value(0).trim().to_string();
                if title.is_empty() {
                    return Err("Il nome del rendiconto è obbligatorio.".into());
                }
                self.app.report_title = title.clone();
                self.app.save_report_settings();
                Ok(format!("Rendiconto rinominato in «{title}»"))
            })(),
            FormKind::ReportSetup => (|| {
                let title = form.value(0).trim().to_string();
                if !title.is_empty() {
                    self.app.report_title = title;
                }
                self.app.report_detail = form.fields[1].index == 0;
                self.app.report_show_percent = form.fields[2].index == 0;
                self.app.report_compare = form.fields[3].index == 0;
                self.app.save_report_settings();
                let name = form.value(4).trim().to_string();
                if !name.is_empty() {
                    self.app
                        .save_report_preset(&name)
                        .map_err(|e| format!("Rendiconto non salvato: {e}"))?;
                    Ok(format!("Rendiconto «{name}» salvato"))
                } else {
                    Ok("Impostazioni del rendiconto salvate".to_string())
                }
            })(),
            FormKind::PortfolioView => (|| {
                let sort = form.fields[0].index.min(2);
                let group = form.fields[1].index == 0;
                self.app
                    .db
                    .set_setting("portfolio_sort", &sort.to_string())
                    .map_err(|e| format!("Scelta non salvata: {e}"))?;
                self.app
                    .db
                    .set_setting("portfolio_group", if group { "1" } else { "0" })
                    .map_err(|e| format!("Scelta non salvata: {e}"))?;
                self.app
                    .db
                    .set_setting(
                        "portfolio_columns",
                        if form.fields[2].index == 1 { "1" } else { "0" },
                    )
                    .map_err(|e| format!("Scelta non salvata: {e}"))?;
                Ok("Visualizzazione del portafoglio aggiornata".to_string())
            })(),
            FormKind::ImportReport => Ok("Rapportino di importazione chiuso.".to_string()),
            FormKind::PrintPreview => (|| {
                let outcome = if self.page == Page::Register {
                    self.app.print_register()
                } else {
                    self.app.print_report()
                };
                let printed = outcome.map_err(|e| format!("Stampa non riuscita: {e}"))?;
                Ok(match printed {
                    Some(true) => "Documento inviato alla stampante.".to_string(),
                    Some(false) => "Documento salvato; stampa non disponibile: nessun programma associato ai PDF.".to_string(),
                    None => "Salvataggio annullato.".to_string(),
                })
            })(),
            FormKind::InvoiceNew => (|| {
                let number = form.value(0).trim().to_string();
                if number.is_empty() {
                    return Err("Il numero della fattura è obbligatorio.".into());
                }
                let kind = *InvoiceKind::ALL
                    .get(form.fields[1].index)
                    .unwrap_or(&InvoiceKind::Sale);
                let date = date_field(&form.fields[2])?;
                let due_date = date_field(&form.fields[3])?;
                if due_date < date {
                    return Err("La scadenza non può precedere la data della fattura.".into());
                }
                let party = self
                    .parties
                    .get(form.fields[4].index.wrapping_sub(1))
                    .map(|p| p.id)
                    .filter(|_| form.fields[4].index > 0);
                // Il prodotto scelto fornisce descrizione, prezzo e IVA; i campi
                // liberi restano per le righe che il catalogo non copre.
                let product = form.fields[5].index.wrapping_sub(1);
                let chosen = if form.fields[5].index > 0 {
                    self.products.get(product).cloned()
                } else {
                    None
                };
                let description = chosen
                    .as_ref()
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| form.value(6).trim().to_string());
                let taxable = chosen
                    .as_ref()
                    .map(|p| p.price)
                    .unwrap_or(money_field(&form.fields[7])?);
                if taxable.cents() <= 0 {
                    return Err("L'imponibile deve essere maggiore di zero.".into());
                }
                let vat = chosen
                    .as_ref()
                    .map(|p| p.vat)
                    .unwrap_or(number_field(&form.fields[8])?);
                let mut invoice = Invoice::new(kind, party, date);
                invoice.number = number;
                invoice.due_date = due_date;
                invoice.notes = form.value(9).trim().to_string();
                invoice.lines.push(InvoiceLine::new(
                    if description.is_empty() {
                        "Prestazione".to_string()
                    } else {
                        description
                    },
                    1.0,
                    taxable,
                    vat,
                ));
                self.app
                    .save_invoice(invoice)
                    .map_err(|e| format!("Fattura non salvata: {e}"))?;
                self.invoices = self.app.db.invoices().unwrap_or_default();
                self.parties = self.app.db.parties().unwrap_or_default();
                // Creata dalla pagina d'ingresso di Fatturazione, la fattura
                // nuova si vede nell'elenco: si apre la pagina delle fatture.
                if self.page == Page::Billing {
                    self.navigate(Page::Invoices);
                }
                Ok(format!("Fattura {} salvata", form.value(0)))
            })(),
            FormKind::FavoriteAccount => (|| {
                let mut chosen = Vec::new();
                for field in &form.fields {
                    let Some(account) = self.app.accounts.get(field.index.wrapping_sub(1)) else {
                        continue;
                    };
                    if field.index == 0 || chosen.contains(&account.id) {
                        continue;
                    }
                    chosen.push(account.id);
                }
                let ids = chosen
                    .iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                self.app
                    .db
                    .set_setting("favorite_accounts", &ids)
                    .map_err(|err| format!("Conti preferiti non salvati: {err}"))?;
                self.app
                    .db
                    .set_setting(
                        "favorite_account",
                        &chosen.first().copied().unwrap_or(0).to_string(),
                    )
                    .map_err(|err| format!("Conto preferito non salvato: {err}"))?;
                Ok(if chosen.is_empty() {
                    "Conti preferiti rimossi".to_string()
                } else {
                    format!("{} conti preferiti salvati", chosen.len())
                })
            })(),
            FormKind::ProductEdit => (|| {
                let name = form.value(0).trim().to_string();
                let unit = form.value(1).trim().to_string();
                let price = money_field(&form.fields[2])?;
                let vat = number_field(&form.fields[3])?;
                let mut product = products::Product::new(name.clone(), unit, price, vat);
                product.id = form.target;
                product.validate()?;
                let id = products::upsert(&mut self.products, product);
                self.app
                    .db
                    .set_setting(products::SETTING_KEY, &products::to_json(&self.products))
                    .map_err(|err| format!("Catalogo non salvato: {err}"))?;
                Ok(format!("Prodotto «{name}» salvato (id {id})"))
            })(),
            FormKind::FinancialPlan => (|| {
                let name = form.value(0).trim().to_string();
                let target_value = money_field(&form.fields[1])?;
                let saved = money_field(&form.fields[2])?;
                let monthly = money_field(&form.fields[3])?;
                let target_date = date_field(&form.fields[4])?;
                let plan = planning::Plan {
                    id: form.target,
                    name: name.clone(),
                    target: target_value,
                    saved,
                    monthly,
                    target_date,
                };
                plan.validate(today())?;
                let id = planning::upsert(&mut self.plans, plan);
                self.app
                    .db
                    .set_setting(planning::SETTING_KEY, &planning::to_json(&self.plans))
                    .map_err(|err| format!("Piano non salvato: {err}"))?;
                Ok(format!("Piano «{name}» salvato (id {id})"))
            })(),
            FormKind::PartyNew => (|| {
                let name = form.value(0).trim().to_string();
                if name.is_empty() {
                    return Err("Il nome del soggetto è obbligatorio.".into());
                }
                let mut party = Party::new(name.clone());
                party.supplier = form.fields[1].index == 1;
                party.vat_number = form.value(2).trim().to_string();
                party.address = form.value(3).trim().to_string();
                party.tax_code = form.value(4).trim().to_string();
                party.email = form.value(5).trim().to_string();
                self.app
                    .db
                    .save_party(&mut party)
                    .map_err(|e| format!("Soggetto non salvato: {e}"))?;
                self.parties = self.app.db.parties().unwrap_or_default();
                Ok(format!("Soggetto «{name}» salvato"))
            })(),
            FormKind::Options => (|| {
                let currency = if form.fields[0].index == 1 {
                    "EUR"
                } else {
                    "ITL"
                };
                self.app.settings_currency = currency.to_string();
                self.app
                    .db
                    .set_setting("currency", currency)
                    .map_err(|e| format!("Valuta non salvata: {e}"))?;
                let forecast_days = forecast_days_at(form.fields[2].index);
                self.forecast_days = forecast_days;
                self.app
                    .db
                    .set_setting(FORECAST_SETTING, &forecast_days.to_string())
                    .map_err(|e| format!("Orizzonte della previsione non salvato: {e}"))?;
                let forecast_view = ForecastView::from_index(form.fields[3].index);
                self.forecast_view = forecast_view;
                self.app
                    .db
                    .set_setting(FORECAST_VIEW_SETTING, forecast_view.key())
                    .map_err(|e| format!("Vista della previsione non salvata: {e}"))?;
                let mut sections = 0u8;
                for (bit, field) in form.fields.iter().skip(4).take(4).enumerate() {
                    if field.index == 0 {
                        sections |= 1 << bit;
                    }
                }
                self.app
                    .db
                    .set_setting("home_sections", &sections.to_string())
                    .map_err(|e| format!("Sezioni della Panoramica non salvate: {e}"))?;
                Ok(format!(
                    "Opzioni salvate: {currency}, previsione a {forecast_days} giorni in vista {}, {} sezioni della Panoramica attive",
                    forecast_view.label(),
                    sections.count_ones()
                ))
            })(),
            FormKind::Find => (|| {
                let find = form.value(0).trim().to_string();
                let replace = form.value(1).trim().to_string();
                if find.is_empty() {
                    return Err("Scrivere il testo da cercare.".into());
                }
                let target = match form.fields[2].index {
                    0 => TextTarget::Payee,
                    1 => TextTarget::Memo,
                    _ => TextTarget::Category,
                };
                let case_sensitive = form.fields[3].index == 1;
                let whole_word = form.fields[4].index == 1;
                let count = self
                    .app
                    .db
                    .replace_text(target, &find, &replace, case_sensitive, whole_word)
                    .map_err(|e| format!("Sostituzione non riuscita: {e}"))?;
                self.app.reload();
                self.reload();
                Ok(format!("{count} sostituzioni eseguite"))
            })(),
            FormKind::Reconcile => (|| {
                let account = target;
                if account == 0 {
                    return Err("Aprire un conto prima di riconciliarlo.".into());
                }
                let date = date_field(&form.fields[0])?;
                let balance = money_field(&form.fields[1])?;
                let ids = crate::engine::reconcile::propose(&self.app.db, account, balance, date);
                let difference = self
                    .app
                    .reconcile(account, date, balance, &ids)
                    .map_err(|e| format!("Riconciliazione non riuscita: {e}"))?;
                self.reload();
                if difference.is_zero() {
                    Ok(format!(
                        "{} operazioni riconciliate; differenza zero.",
                        ids.len()
                    ))
                } else {
                    Ok(format!(
                        "{} operazioni riconciliate; differenza residua: {}.",
                        ids.len(),
                        money(&self.app, difference)
                    ))
                }
            })(),
            FormKind::AutoBudget => (|| {
                let from = date_field(&form.fields[0])?;
                let to = date_field(&form.fields[1])?;
                if to < from {
                    return Err("L'intervallo di date è invertito.".into());
                }
                let rounding = Rounding::ALL
                    .get(form.fields[2].index)
                    .map(|(_, rounding)| *rounding)
                    .unwrap_or(Rounding::None);
                let scope = if form.fields[3].index == 0 {
                    Scope::OnlyWithoutBudget
                } else {
                    Scope::All
                };
                let (count, total) = self
                    .app
                    .apply_auto_budget(from, to, rounding, scope, &self.budget_month)
                    .map_err(|e| format!("Budget automatico non riuscito: {e}"))?;
                self.reload();
                Ok(format!(
                    "{count} categorie pianificate per {}: {} al mese.",
                    month_label(&self.budget_month),
                    money(&self.app, total)
                ))
            })(),
            FormKind::Split => (|| {
                let tx = self
                    .app
                    .db
                    .transaction(target)
                    .map_err(|e| format!("Operazione non letta: {e}"))?
                    .ok_or_else(|| "Operazione non trovata.".to_string())?;
                let mut lines = Vec::new();
                let mut sum = Money::ZERO;
                for line in 0..4 {
                    let amount = money_field(&form.fields[line * 2 + 1])?;
                    if amount.is_zero() {
                        continue;
                    }
                    sum += amount;
                    lines.push(SplitLine::new(
                        category_at(&self.categories, form.fields[line * 2].index),
                        amount,
                    ));
                }
                if lines.is_empty() {
                    return Err("Indicare almeno una quota.".into());
                }
                if sum != tx.amount {
                    return Err(format!(
                        "Le quote sommano {}, ma l'operazione vale {}.",
                        money(&self.app, sum),
                        money(&self.app, tx.amount)
                    ));
                }
                self.app
                    .db
                    .set_splits(tx.id, &lines)
                    .map_err(|e| format!("Frazionamento non salvato: {e}"))?;
                self.app.reload();
                self.reload();
                Ok(format!("{} quote salvate per «{}»", lines.len(), tx.payee))
            })(),
            FormKind::ChequeSetup => (|| {
                let start = form.value(3).trim().parse::<u32>().unwrap_or(0);
                if start == 0 {
                    return Err("Il primo numero dell'assegno deve essere maggiore di zero.".into());
                }
                let settings = crate::engine::cheques::ChequeSettings {
                    bank: form.value(0).trim().to_string(),
                    holder: form.value(1).trim().to_string(),
                    account: form.value(2).trim().to_string(),
                    start_number: start,
                    memo: form.value(4).trim().to_string(),
                };
                for (key, value) in settings.to_pairs() {
                    self.app
                        .db
                        .set_setting(&key, &value)
                        .map_err(|e| format!("Impostazioni non salvate: {e}"))?;
                }
                self.app.cheques = settings;
                Ok(format!("Libretto impostato: si parte dall'assegno {start}"))
            })(),
            FormKind::PrintCheques => (|| {
                let first = form.value(0).trim().parse::<u32>().unwrap_or(0);
                let count = form.value(1).trim().parse::<usize>().unwrap_or(0);
                if count == 0 {
                    return Err("Indicare quanti assegni stampare.".into());
                }
                let account = self.account.ok_or_else(|| {
                    "Aprire il conto su cui sono registrati gli assegni.".to_string()
                })?;
                let rows = self
                    .app
                    .db
                    .transactions(&TxFilter {
                        account_id: Some(account),
                        ..Default::default()
                    })
                    .map_err(|e| format!("Operazioni non lette: {e}"))?;
                let mut cheques: Vec<(u32, i64)> = rows
                    .iter()
                    .filter_map(|v| {
                        if v.tx.amount.cents() >= 0 {
                            return None;
                        }
                        let number: u32 = v.tx.number.trim().parse().ok()?;
                        (number >= first).then_some((number, v.tx.id))
                    })
                    .collect();
                cheques.sort_by_key(|(number, _)| *number);
                cheques.truncate(count);
                if cheques.is_empty() {
                    return Err(
                        "Nessun assegno da stampare: registrare il numero dell'assegno nell'operazione."
                            .into(),
                    );
                }
                let ids: Vec<i64> = cheques.iter().map(|(_, id)| *id).collect();
                let (bytes, printed) = self
                    .app
                    .cheques_document(&ids, first)
                    .map_err(|e| format!("Assegni non preparati: {e}"))?;
                let path = crate::storage::data_dir().join("assegni.pdf");
                std::fs::write(&path, &bytes).map_err(|e| format!("Assegni non salvati: {e}"))?;
                let sent = self.app.printer.send_to_printer(&path);
                Ok(format!(
                    "{printed} assegni salvati in {}{}",
                    path.display(),
                    if sent {
                        ""
                    } else {
                        ". Stampa non disponibile: nessun programma associato ai PDF."
                    }
                ))
            })(),
            FormKind::Printer => (|| {
                let margin = number_field(&form.fields[2])?;
                if margin < 0.0 {
                    return Err("Il margine non può essere negativo.".into());
                }
                let settings = PrinterSettings {
                    paper: form.fields[0].index.min(PrinterSettings::PAPERS.len() - 1),
                    landscape: form.fields[1].index == 1,
                    margin: margin as f32,
                    print_after_save: form.fields[3].index == 0,
                    style: PrintStyle::ALL
                        .get(form.fields[4].index)
                        .copied()
                        .unwrap_or(PrintStyle::Standard),
                };
                settings.save(&self.app.db);
                let summary = settings.summary();
                self.app.printer = settings;
                Ok(format!("Stampa: {summary}"))
            })(),
            FormKind::InvoiceSetup => (|| {
                let terms = form.value(6).trim().parse::<u32>().unwrap_or(30);
                let settings = InvoiceSettings {
                    company: form.value(0).trim().to_string(),
                    address: form.value(1).trim().to_string(),
                    vat: form.value(2).trim().to_string(),
                    tax_code: form.value(3).trim().to_string(),
                    iban: form.value(4).trim().to_string(),
                    footer: form.value(5).trim().to_string(),
                    terms,
                };
                settings.save(&self.app.db);
                let _ = self.app.db.set_setting("societa", &settings.company);
                self.company = settings.company.clone();
                self.app.invoice_settings = settings;
                Ok("Dati del cedente salvati".into())
            })(),
            FormKind::Advice => (|| {
                let settings = AdviceSettings {
                    portfolio: form.fields[0].index == 0,
                    home: form.fields[1].index == 0,
                    budget: form.fields[2].index == 0,
                };
                settings.save(&self.app.db);
                self.app.advice = settings;
                Ok("Suggerimenti aggiornati".into())
            })(),
            FormKind::NewFile => (|| {
                let name = form.value(0).trim().to_string();
                self.app
                    .new_file(&name)
                    .map_err(|e| format!("Nuovo file non creato: {e}"))?;
                // Le istantanee e lo stato del guscio appartenevano all'archivio
                // precedente: il nuovo file parte dalla schermata principale.
                self.session_snapshot = None;
                self.account = self.app.accounts.first().map(|a| a.id);
                self.page = Page::Home;
                self.reports = rendiconti::State::new();
                self.scroll = 0;
                self.reload();
                Ok(format!("Nuovo file creato: {name}.db"))
            })(),
            FormKind::Unlock => (|| {
                if self.app.unlock(form.value(0).trim()) {
                    Ok("Archivio sbloccato".into())
                } else {
                    Err("Password errata. Riprovare.".into())
                }
            })(),
            FormKind::MnyPassword => (|| {
                let password = form.value(0);
                let Some(path) = self.pending_mny.clone() else {
                    return Err("Nessun archivio in attesa della password.".into());
                };
                let message = self.import_mny_archive(&path, Some(&password))?;
                self.pending_mny = None;
                Ok(message)
            })(),
            FormKind::Password => (|| {
                let protected = self.app.has_password();
                let at = if protected { 1 } else { 0 };
                if protected && !self.app.unlock(form.value(0).trim()) {
                    return Err("Password attuale errata.".into());
                }
                let new = form.value(at).trim().to_string();
                let confirm = form.value(at + 1).trim().to_string();
                if new != confirm {
                    return Err("Le due password non coincidono.".into());
                }
                self.app
                    .set_password(if new.is_empty() { None } else { Some(&new) });
                Ok(if new.is_empty() {
                    "Password rimossa".to_string()
                } else {
                    "Password impostata: verrà richiesta al prossimo avvio".to_string()
                })
            })(),
            FormKind::Calculator => Ok(String::new()),
        };

        match result {
            Ok(message) => {
                let reopen_accounts =
                    self.portfolio_accounts_reopen && kind == FormKind::AccountNew;
                self.status = message;
                self.close_form();
                if reopen_accounts {
                    self.portfolio_accounts_reopen = false;
                    self.open_portfolio_accounts();
                }
                true
            }
            Err(error) => {
                if let Some(form) = self.form.as_mut() {
                    form.error = error;
                    // Dopo una password sbagliata il campo si svuota: i punti
                    // nascondono il testo e i caratteri nuovi si accoderebbero
                    // a quello vecchio, rifiutando anche la password giusta.
                    if matches!(
                        form.kind,
                        FormKind::Unlock | FormKind::Password | FormKind::MnyPassword
                    ) {
                        for field in &mut form.fields {
                            if field.kind != FieldKind::Choice {
                                field.value.clear();
                            }
                        }
                        form.focus = 0;
                        form.replace = true;
                    }
                }
                true
            }
        }
    }

    // ------------------------------------------------------------- disegno

    #[allow(dead_code)]
    pub(super) fn paint_form_legacy(&mut self, hdc: Hdc, client: Rect) {
        // Il modulo si estrae dallo stato per disegnarlo senza conflitti di
        // prestito con il registro dei clic; viene rimesso a posto alla fine.
        let Some(form) = self.form.take() else {
            return;
        };
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        // Le password non si leggono a video, come nelle caselle d'epoca.
        let masked = matches!(
            form.kind,
            FormKind::Unlock | FormKind::Password | FormKind::MnyPassword
        );
        let width = 620;
        let row = 28;
        let sheet = !form.preview.is_empty();
        let height = if sheet {
            78 + 16 * form.preview.len() as i32 + 94
        } else {
            78 + row * form.fields.len() as i32 + 94
        };
        let left = ((client.right - width) / 2).max(8);
        let top = ((client.bottom - height) / 2).max(8);
        let right = left + width;
        let bottom = top + height;

        // I moduli sono schede Apple sopra la pagina: superficie bianca,
        // angoli morbidi, ombra appena accennata e nessuna barra di sistema.
        self.soft_card(
            hdc,
            Rect {
                left,
                top,
                right,
                bottom,
            },
        );
        c.text(left + 22, top + 20, &form.title, Style::Heading, INK);
        c.text(
            left + 22,
            top + 44,
            "Compila i campi e conferma.",
            Style::Small,
            MUTED,
        );
        c.hline(left + 22, right - 22, top + 64, BORDER);

        // anteprima: un foglio chiaro dentro la scheda, non una finestra a sé
        if sheet {
            let preview_height = 16 * form.preview.len() as i32 + 12;
            c.round_rect(
                Rect {
                    left: left + 18,
                    top: top + 74,
                    right: right - 18,
                    bottom: top + 74 + preview_height,
                },
                6,
                PAGE_BG,
                BORDER,
            );
            let mut y = top + 82;
            for (index, line) in form.preview.iter().enumerate() {
                let style = if index == 0 { Style::Bold } else { Style::Small };
                let clipped = ellipsis(line, hdc, f, style, width - 62);
                text(hdc, f, left + 30, y, &clipped, style, INK);
                y += 16;
            }
            if !form.error.is_empty() {
                text(
                    hdc,
                    f,
                    left + 22,
                    bottom - 68,
                    &ellipsis(&form.error, hdc, f, Style::Body, width - 44),
                    Style::Body,
                    RED,
                );
            }
            let button_y = bottom - 44;
            let ok_left = right - 236;
            let ok_label = if form.kind == FormKind::ImportReport {
                "Chiudi"
            } else {
                "Stampa"
            };
            self.primary_button(
                hdc,
                Rect {
                    left: ok_left,
                    top: button_y,
                    right: ok_left + 106,
                    bottom: button_y + 28,
                },
                ok_label,
                Act::FormOk,
            );
            self.secondary_button(
                hdc,
                Rect {
                    left: ok_left + 116,
                    top: button_y,
                    right: ok_left + 222,
                    bottom: button_y + 28,
                },
                "Annulla",
                Act::FormCancel,
            );
            self.hits
                .retain(|act| matches!(act, Act::FormOk | Act::FormCancel));
            self.form = Some(form);
            return;
        }

        // campi: etichette discrete e caselle chiare, con il fuoco in accento
        let mut y = top + 78;
        for (index, field) in form.fields.iter().enumerate() {
            let focus = index == form.focus;
            text(hdc, f, left + 22, y + 5, field.label, Style::Small, MUTED);
            let box_left = left + 210;
            let box_right = right - 24;
            let shown = field.shown();
            let shown = if masked {
                "•".repeat(shown.chars().count())
            } else {
                shown
            };
            // La freccia sinistra della scelta occupa una gutter tutta sua:
            // senza questo rientro il valore cominciava sotto il glifo «‹»
            // (per esempio «Corrente Davide» o l'operatore «+»).
            let choice = field.kind == FieldKind::Choice;
            let text_left = box_left + if choice { 24 } else { 10 };
            let read_only = (form.kind == FormKind::Options && index == 1)
                || form.kind == FormKind::ImportReport;
            let edge = if focus { ACCENT } else { BORDER };
            c.round_rect(
                Rect {
                    left: box_left,
                    top: y,
                    right: box_right,
                    bottom: y + 24,
                },
                6,
                if read_only { PAGE_BG } else { 0x00FA_FAFC },
                edge,
            );
            let text_color = if read_only { MUTED } else { INK };
            let clipped = ellipsis(
                &shown,
                hdc,
                f,
                Style::Body,
                box_right - box_left - if choice { 48 } else { 30 },
            );
            text(
                hdc,
                f,
                text_left,
                y + 5,
                &clipped,
                Style::Body,
                text_color,
            );
            if focus && !choice {
                let caret = box_left
                    + 10
                    + measure(hdc, f, Style::Body, &shown).min(box_right - box_left - 34);
                fill(
                    hdc,
                    Rect {
                        left: caret,
                        top: y + 5,
                        right: caret + 1,
                        bottom: y + 18,
                    },
                    INK,
                );
            }

            // Il campo si prende tutta la riga (compreso il margine fra una
            // casella e l'altra): un clic di poco fuori deve funzionare.
            self.hits.add(
                left + 12,
                y - 4,
                box_right,
                y + row - 4,
                Act::FormFocus(index),
            );
            if choice {
                text_right(hdc, f, box_right - 8, y + 5, "⌄", Style::Body, MUTED);
                // freccia sinistra per tornare indietro nella scelta
                text(hdc, f, box_left + 8, y + 5, "‹", Style::Body, MUTED);
                // I due comandi della scelta stanno sopra al campo: l'ordine
                // dei riscontri è invertito nella ricerca, quindi il ciclo
                // della casella vince sul semplice spostamento del cursore.
                self.hits.add(
                    box_left,
                    y,
                    box_left + 18,
                    y + 24,
                    Act::FormCycle(index, -1),
                );
                self.hits.add(
                    box_left + 18,
                    y,
                    box_right,
                    y + 24,
                    Act::FormCycle(index, 1),
                );
            }
            y += row;
        }

        // messaggi: errore in rosso, esito in verde
        if !form.error.is_empty() {
            text(
                hdc,
                f,
                left + 22,
                y + 4,
                &ellipsis(&form.error, hdc, f, Style::Body, width - 44),
                Style::Body,
                RED,
            );
        } else if !form.notice.is_empty() {
            text(hdc, f, left + 22, y + 4, &form.notice, Style::Bold, GREEN);
        } else {
            text(
                hdc,
                f,
                left + 22,
                y + 4,
                "Tab cambia campo · Invio conferma · Esc annulla",
                Style::Small,
                MUTED,
            );
        }

        // pulsanti: uno primario e uno secondario, come nelle pagine
        let button_y = bottom - 44;
        let ok_left = right - 236;
        self.primary_button(
            hdc,
            Rect {
                left: ok_left,
                top: button_y,
                right: ok_left + 106,
                bottom: button_y + 28,
            },
            "OK",
            Act::FormOk,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: ok_left + 116,
                top: button_y,
                right: ok_left + 222,
                bottom: button_y + 28,
            },
            "Annulla",
            Act::FormCancel,
        );

        // Il modulo copre la pagina: da qui in poi valgono solo i suoi comandi.
        self.hits.retain(|act| {
            matches!(
                act,
                Act::FormOk | Act::FormCancel | Act::FormFocus(_) | Act::FormCycle(_, _)
            )
        });
        self.form = Some(form);
    }
}

/// Categoria scelta in un elenco che comincia con «(nessuna)».
/// Ultimi due elementi del percorso dell'archivio. Nel campo largo 386 px
/// un percorso assoluto non entra e verrebbe tagliato con «...»: la cartella
/// e il nome del file bastano a riconoscere l'archivio aperto.
fn archive_display(path: &std::path::Path) -> String {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    match path
        .parent()
        .and_then(|parent| parent.file_name())
        .map(|name| name.to_string_lossy().into_owned())
    {
        Some(folder) => format!("{folder}{}{file}", std::path::MAIN_SEPARATOR),
        None => file,
    }
}

fn category_at(categories: &[crate::model::Category], index: usize) -> Option<i64> {
    if index == 0 {
        None
    } else {
        categories.get(index - 1).map(|c| c.id)
    }
}

/// Sottotitolo breve del modulo: dice a cosa serve la finestra, invece di
/// lasciare un rettangolo bianco con cinque caselle. È testo di prodotto, non
/// una descrizione tecnica del campo.
fn form_subtitle(kind: FormKind) -> &'static str {
    match kind {
        FormKind::AccountNew => "Apri un conto e registra il saldo di partenza.",
        FormKind::ScheduledNew => "Programma un'entrata o un'uscita ricorrente.",
        FormKind::ScheduledPay => "Registra nel conto il movimento di una scadenza.",
        FormKind::TxNew | FormKind::TxEdit => "Entrata, uscita o trasferimento tra conti.",
        FormKind::CategoryNew | FormKind::CategoryEdit => {
            "Organizza le operazioni in categorie leggibili."
        }
        FormKind::BudgetEdit => "Imposta quanto vuoi spendere in questo mese.",
        FormKind::PriceEdit => "Aggiorna il prezzo di un titolo senza aspettare il mercato.",
        FormKind::SecurityNew => "Anagrafica del titolo e prezzo corrente.",
        FormKind::TradeNew => "Acquisto, vendita e quote del conto titoli.",
        FormKind::HoldingEdit => "Quote possedute, costo di carico e data di acquisto.",
        FormKind::LoanTerms => "Capitale, tasso, durata e spese del prestito.",
        FormKind::LoanAdjust => "Correggi una riga del piano senza rifare il prestito.",
        FormKind::ReportSetup => "Scegli intervallo, conti e aspetto del rendiconto.",
        FormKind::ReportRename => "Dai un nome riconoscibile al rendiconto salvato.",
        FormKind::PortfolioView => "Scegli colonne e raggruppamento del portafoglio.",
        FormKind::ImportReport => "Riepilogo di ciò che è entrato nell'archivio.",
        FormKind::PrintPreview => "Controlla il foglio prima di stamparlo o esportarlo.",
        FormKind::InvoiceNew => "Intestatario, imponibile e IVA della fattura.",
        FormKind::PartyNew => "Anagrafica di clienti e fornitori.",
        FormKind::ProductEdit => "Prodotto o servizio usato nelle fatture.",
        FormKind::FavoriteAccount => "Scegli i conti che vuoi vedere nella Panoramica.",
        FormKind::FinancialPlan => "Obiettivo, importo e versamento mensile.",
        FormKind::Options => "Preferenze dell'archivio e della Panoramica.",
        FormKind::Find => "Cerca e sostituisci nelle operazioni dell'archivio.",
        FormKind::Reconcile => "Confronta il saldo del conto con l'estratto conto.",
        FormKind::AutoBudget => "Costruisci il budget dalle spese già registrate.",
        FormKind::Calculator => "Calcoli rapidi senza lasciare l'archivio.",
        FormKind::Split => "Dividi l'operazione su più categorie.",
        FormKind::ChequeSetup => "Formato e numerazione degli assegni.",
        FormKind::PrintCheques => "Scegli gli assegni da stampare.",
        FormKind::Printer => "Grafici, rendiconti e stampante predefinita.",
        FormKind::InvoiceSetup => "Dati della società e aspetto delle fatture.",
        FormKind::Advice => "Suggerimenti calcolati sui tuoi dati.",
        FormKind::NewFile => "Crea un archivio nuovo e separato.",
        FormKind::Password | FormKind::Unlock | FormKind::MnyPassword => {
            "Inserisci la password per continuare."
        }
    }
}

/// Icona del modulo: un foglio per i dati, un lucchetto per le password.
fn form_icon(c: &Canvas, rect: Rect, locked: bool) {
    let center = Point {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
    };
    if locked {
        let body = Rect {
            left: center.x - 10,
            top: center.y - 4,
            right: center.x + 10,
            bottom: center.y + 12,
        };
        c.round_rect(body, 4, ACCENT, ACCENT);
        let shackle = Rect {
            left: center.x - 6,
            top: center.y - 12,
            right: center.x + 6,
            bottom: center.y - 3,
        };
        c.round_rect(shackle, 6, ACCENT_SOFT, ACCENT);
        c.fill(
            Rect {
                left: center.x - 5,
                top: center.y - 8,
                right: center.x + 5,
                bottom: center.y,
            },
            ACCENT_SOFT,
        );
        c.fill(
            Rect {
                left: center.x - 1,
                top: center.y + 1,
                right: center.x + 1,
                bottom: center.y + 7,
            },
            WHITE,
        );
    } else {
        let sheet = Rect {
            left: center.x - 10,
            top: center.y - 13,
            right: center.x + 10,
            bottom: center.y + 13,
        };
        c.round_rect(sheet, 3, SURFACE, ACCENT);
        for (i, width) in [10, 12, 8].into_iter().enumerate() {
            let y = center.y - 5 + i as i32 * 5;
            c.round_rect(
                Rect {
                    left: center.x - 6,
                    top: y,
                    right: center.x - 6 + width,
                    bottom: y + 2,
                },
                1,
                ACCENT_LIGHT,
                ACCENT_LIGHT,
            );
        }
    }
}

impl Shell {
    /// Finestra modale dei moduli: vela sulla pagina, scheda larga, campi su
    /// due colonne quando sono tanti e gerarchia tipografica vera. La tastiera
    /// e i comandi restano quelli del guscio (`FormFocus`, `FormCycle`).
    pub(super) fn paint_form(&mut self, hdc: Hdc, client: Rect) {
        let Some(form) = self.form.take() else {
            return;
        };
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let masked = matches!(
            form.kind,
            FormKind::Unlock | FormKind::Password | FormKind::MnyPassword
        );
        let width = 780.min((client.right - 120).max(560));
        let two_columns = form.fields.len() >= 4;
        let rows = if two_columns {
            (form.fields.len() + 1) / 2
        } else {
            form.fields.len()
        };
        let sheet = !form.preview.is_empty();
        let preview_height = 20 + 17 * form.preview.len() as i32;
        let body_height = if sheet {
            preview_height
        } else {
            rows as i32 * 64
        };
        let height = 96 + body_height + 78;
        let left = ((client.right - width) / 2).max(20);
        let top = ((client.bottom - height) / 2).max(16);
        let right = left + width;
        let bottom = top + height;

        // La pagina sotto resta visibile ma perde fuoco.
        dim(hdc, client, 118);
        c.round_rect(
            Rect {
                left: left + 2,
                top: top + 8,
                right: right + 2,
                bottom: bottom + 10,
            },
            18,
            CARD_SHADOW,
            CARD_SHADOW,
        );
        c.round_rect(
            Rect {
                left,
                top,
                right,
                bottom,
            },
            14,
            SURFACE,
            BORDER,
        );

        // Intestazione: icona, titolo, spiegazione e chiusura.
        let icon = Rect {
            left: left + 24,
            top: top + 20,
            right: left + 68,
            bottom: top + 64,
        };
        c.round_rect(icon, 12, ACCENT_SOFT, ACCENT_SOFT);
        form_icon(&c, icon, masked);
        c.text(left + 82, top + 18, &form.title, Style::Heading, INK);
        c.text(
            left + 82,
            top + 44,
            form_subtitle(form.kind),
            Style::Small,
            MUTED,
        );
        let close = Rect {
            left: right - 48,
            top: top + 16,
            right: right - 18,
            bottom: top + 46,
        };
        if self.hover == Some(Act::FormCancel) {
            c.round_rect(close, 8, SURFACE_MUTED, SURFACE_MUTED);
        }
        for i in 0..11 {
            c.fill(
                Rect {
                    left: close.left + 10 + i,
                    top: close.top + 10 + i,
                    right: close.left + 11 + i,
                    bottom: close.top + 11 + i,
                },
                INK_SOFT,
            );
            c.fill(
                Rect {
                    left: close.right - 11 - i,
                    top: close.top + 10 + i,
                    right: close.right - 10 - i,
                    bottom: close.top + 11 + i,
                },
                INK_SOFT,
            );
        }
        self.hits
            .add(close.left, close.top, close.right, close.bottom, Act::FormCancel);
        c.hline(left + 24, right - 24, top + 80, BORDER);

        if sheet {
            let preview = Rect {
                left: left + 24,
                top: top + 96,
                right: right - 24,
                bottom: top + 96 + preview_height,
            };
            c.round_rect(preview, 10, PAGE_BG, BORDER);
            let mut y = preview.top + 10;
            for (index, line) in form.preview.iter().enumerate() {
                let style = if index == 0 { Style::Bold } else { Style::Small };
                let clipped = ellipsis(line, hdc, f, style, preview.right - preview.left - 24);
                text(hdc, f, preview.left + 12, y, &clipped, style, INK);
                y += 17;
            }
        } else {
            let inner = width - 48;
            let gap = 18;
            let column_width = if two_columns {
                (inner - gap) / 2
            } else {
                inner.min(430)
            };
            let fields_top = top + 98;
            for (index, field) in form.fields.iter().enumerate() {
                let column = if two_columns { index % 2 } else { 0 };
                let row = if two_columns { index / 2 } else { index };
                let field_left = left + 24 + column as i32 * (column_width + gap);
                let field_right = field_left + column_width;
                let field_top = fields_top + row as i32 * 64;
                let focus = index == form.focus;
                let label = field.label.trim_end_matches(':').to_uppercase();
                let label = ellipsis(&label, hdc, f, Style::Label, column_width);
                c.text(field_left, field_top, &label, Style::Label, MUTED);

                let input = Rect {
                    left: field_left,
                    top: field_top + 19,
                    right: field_right,
                    bottom: field_top + 55,
                };
                let choice = field.kind == FieldKind::Choice;
                let read_only = (form.kind == FormKind::Options && index == 1)
                    || form.kind == FormKind::ImportReport;
                if focus {
                    c.round_rect(
                        Rect {
                            left: input.left - 2,
                            top: input.top - 2,
                            right: input.right + 2,
                            bottom: input.bottom + 2,
                        },
                        9,
                        ACCENT_SOFT,
                        ACCENT_SOFT,
                    );
                }
                c.round_rect(
                    input,
                    8,
                    if read_only { PAGE_BG } else { SURFACE },
                    if focus { ACCENT } else { BORDER_STRONG },
                );
                let shown = field.shown();
                let shown = if masked {
                    "•".repeat(shown.chars().count())
                } else {
                    shown
                };
                let text_left = input.left + if choice { 24 } else { 12 };
                let text_y = input.top + 11;
                let clipped = ellipsis(
                    &shown,
                    hdc,
                    f,
                    Style::Body,
                    (input.right - input.left) - if choice { 54 } else { 28 },
                );
                text(
                    hdc,
                    f,
                    text_left,
                    text_y,
                    &clipped,
                    Style::Body,
                    if read_only { MUTED } else { INK },
                );
                if focus && !choice {
                    let caret = text_left
                        + measure(hdc, f, Style::Body, &shown)
                            .min((input.right - input.left) - 32);
                    c.fill(
                        Rect {
                            left: caret,
                            top: input.top + 10,
                            right: caret + 1,
                            bottom: input.bottom - 10,
                        },
                        ACCENT,
                    );
                }
                if choice {
                    c.text(input.left + 9, text_y, "‹", Style::Small, MUTED);
                    c.text_right(input.right - 12, text_y, "⌄", Style::Small, MUTED);
                    self.hits.add(
                        input.left,
                        input.top,
                        input.left + 22,
                        input.bottom,
                        Act::FormCycle(index, -1),
                    );
                    self.hits.add(
                        input.left + 22,
                        input.top,
                        input.right,
                        input.bottom,
                        Act::FormCycle(index, 1),
                    );
                }
                self.hits.add(
                    field_left,
                    field_top - 2,
                    field_right,
                    input.bottom + 4,
                    Act::FormFocus(index),
                );
            }
        }

        // Messaggi e comandi.
        let button_y = bottom - 50;
        let divider_y = button_y - 16;
        c.hline(left + 24, right - 24, divider_y, BORDER);
        if !form.error.is_empty() {
            let message = ellipsis(
                &form.error,
                hdc,
                f,
                Style::Small,
                width - 300,
            );
            c.text(left + 24, divider_y - 20, &message, Style::Small, RED);
        } else if !form.notice.is_empty() {
            let message = ellipsis(
                &form.notice,
                hdc,
                f,
                Style::Small,
                width - 300,
            );
            c.text(left + 24, divider_y - 20, &message, Style::Small, GREEN);
        } else {
            c.text(
                left + 24,
                divider_y - 20,
                "Esc annulla   ·   Invio conferma",
                Style::Small,
                MUTED,
            );
        }
        let ok_right = right - 24;
        let ok_left = ok_right - 112;
        let cancel_right = ok_left - 10;
        let cancel_left = cancel_right - 112;
        let ok_label = if sheet {
            if form.kind == FormKind::ImportReport {
                "Chiudi"
            } else {
                "Stampa"
            }
        } else {
            "OK"
        };
        self.primary_button(
            hdc,
            Rect {
                left: ok_left,
                top: button_y,
                right: ok_right,
                bottom: button_y + 36,
            },
            ok_label,
            Act::FormOk,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: cancel_left,
                top: button_y,
                right: cancel_right,
                bottom: button_y + 36,
            },
            "Annulla",
            Act::FormCancel,
        );

        // Il modulo copre la pagina: restano vivi solo i suoi comandi.
        self.hits.retain(|act| {
            matches!(
                act,
                Act::FormOk | Act::FormCancel | Act::FormFocus(_) | Act::FormCycle(_, _)
            )
        });
        self.form = Some(form);
    }
}
