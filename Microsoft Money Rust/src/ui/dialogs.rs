//! ui/dialogs.rs — finestre modali: operazioni, conti, categorie, posizioni,
//! budget, conferme, informazioni e esito importazione `.mny`.

use eframe::egui::{self, Align, Color32, RichText};
use chrono::{Datelike, NaiveDate};

use crate::engine::auto_budget::{self, Rounding, Scope};
use crate::engine::invoices as vat;
use crate::engine::loans::{self, AmortRow, LoanMethod};
use crate::engine::portfolio_view::{self, Alignment, Grouping, PortfolioView};
use crate::engine::quotes;
use crate::mny::ImportReport;
use crate::model::*;
use crate::money::{parse_amount, parse_decimal, parse_price, Money, Price};
use crate::schedule::{Schedule, Unit};

use super::app::{MoneyApp, Page, ReportTab};
use super::dialogs_catalog::{self, CatalogForm};
use super::template_dialog::{self, TemplateDialogForm};
use super::session::{AdviceSettings, FindReplaceForm, InvoiceSettings, PrintStyle, PrinterSettings};
use super::theme::{self, GREEN, MUTED, NAVY, RED, TEXT};
use crate::engine::cheques::ChequeSettings;

#[derive(Default)]
pub struct LoanFormState {
    pub principal: String,
    pub rate: String,
    pub months: String,
    pub method: usize,
    pub extra: String,
    pub start: String,
    pub schedule: Vec<AmortRow>,
}

impl LoanFormState {
    pub fn new() -> Self {
        LoanFormState {
            principal: "12.000.000".into(),
            rate: "6,5".into(),
            months: "120".into(),
            method: 0,
            extra: "0".into(),
            start: today().format("%d/%m/%Y").to_string(),
            schedule: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TxForm {
    pub id: i64,
    pub account_id: i64,
    pub date: String,
    pub amount: String,
    pub payee: String,
    pub category_id: Option<i64>,
    pub memo: String,
    pub number: String,
    pub cleared: bool,
    pub transfer_account_id: Option<i64>,
}

impl TxForm {
    pub fn new(account_id: i64) -> Self {
        TxForm {
            id: 0,
            account_id,
            date: today().format("%d/%m/%Y").to_string(),
            amount: String::new(),
            payee: String::new(),
            category_id: None,
            memo: String::new(),
            number: String::new(),
            cleared: false,
            transfer_account_id: None,
        }
    }

    pub fn from_tx(t: &Transaction) -> Self {
        TxForm {
            id: t.id,
            account_id: t.account_id,
            date: t.date.format("%d/%m/%Y").to_string(),
            amount: format!("{:.2}", t.amount.units()).replace('.', ","),
            payee: t.payee.clone(),
            category_id: t.category_id,
            memo: t.memo.clone(),
            number: t.number.clone(),
            cleared: t.cleared,
            transfer_account_id: t.transfer_account_id,
        }
    }
}

pub struct AccountForm {
    pub id: i64,
    pub name: String,
    pub kind: usize,
    pub currency: String,
    pub opening: String,
    pub number: String,
    pub institution: String,
}

impl AccountForm {
    pub fn new() -> Self {
        AccountForm {
            id: 0,
            name: String::new(),
            kind: 0,
            currency: "ITL".into(),
            opening: "0".into(),
            number: String::new(),
            institution: String::new(),
        }
    }

    pub fn from_account(a: &Account) -> Self {
        AccountForm {
            id: a.id,
            name: a.name.clone(),
            kind: AccountKind::ALL.iter().position(|k| *k == a.kind).unwrap_or(0),
            currency: a.currency.clone(),
            opening: format!("{:.2}", a.opening_balance.units()).replace('.', ","),
            number: a.number.clone(),
            institution: a.institution.clone(),
        }
    }
}

/// Creazione guidata di un conto, ricostruita dai template originali
/// `mnyob99` 130 (introduzione), 133 (tipo), 134 (nome e valuta),
/// 135 (numero), 136 (saldo iniziale) e 132 (riepilogo).
pub struct AccountWizardForm {
    pub step: usize,
    pub kind: usize,
    pub name: String,
    pub currency: String,
    /// Situazione fiscale del conto (template 134).
    pub taxable: bool,
    /// Data di acquisto del conto (template 134), GG/MM/AAAA.
    pub purchase: String,
    pub institution: String,
    pub number: String,
    pub opening: String,
}

impl Default for AccountWizardForm {
    fn default() -> Self {
        AccountWizardForm {
            step: 0,
            kind: 0,
            name: String::new(),
            currency: "ITL".into(),
            taxable: false,
            purchase: String::new(),
            institution: String::new(),
            number: String::new(),
            opening: "0".into(),
        }
    }
}

impl AccountWizardForm {
    pub fn new() -> Self {
        Self::default()
    }

    pub const STEPS: [&'static str; 6] = [
        "Introduzione",
        "Tipo di conto",
        "Nome e valuta",
        "Istituto e numero",
        "Saldo iniziale",
        "Riepilogo",
    ];

    pub fn kind_value(&self) -> AccountKind {
        AccountKind::ALL[self.kind.min(AccountKind::ALL.len() - 1)]
    }

    /// Conto descritto dalla procedura guidata. I campi fiscali e la data di
    /// acquisto vivono nel modello del conto, non in una nota di testo.
    pub fn account(&self) -> Account {
        let mut account = Account::new(self.name.trim(), self.kind_value());
        account.currency = self.currency.clone();
        account.opening_balance = parse_amount(&self.opening).unwrap_or(Money::ZERO);
        account.number = self.number.trim().to_string();
        account.institution = self.institution.trim().to_string();
        account.taxable = self.taxable;
        account.purchased_on = parse_date(self.purchase.trim());
        account
    }
}

pub struct CategoryForm {
    pub id: i64,
    pub name: String,
    pub kind: usize,
    pub parent_id: Option<i64>,
}

impl CategoryForm {
    pub fn new() -> Self {
        CategoryForm { id: 0, name: String::new(), kind: 0, parent_id: None }
    }
}

pub struct HoldingForm {
    pub id: i64,
    pub account_id: i64,
    pub symbol: String,
    pub name: String,
    pub shares: String,
    pub price: String,
    pub date: String,
}

impl HoldingForm {
    pub fn new() -> Self {
        HoldingForm {
            id: 0,
            account_id: 1,
            symbol: String::new(),
            name: String::new(),
            shares: "1".into(),
            price: "0".into(),
            date: today().format("%d/%m/%Y").to_string(),
        }
    }
}

pub struct BudgetForm {
    pub category_id: Option<i64>,
    pub month: String,
    pub amount: String,
}

impl BudgetForm {
    pub fn new(month: String) -> Self {
        BudgetForm { category_id: None, month, amount: String::new() }
    }
}

pub struct ScheduledForm {
    pub id: i64,
    pub account_id: i64,
    pub date: String,
    pub amount: String,
    pub payee: String,
    pub category_id: Option<i64>,
    pub recurrence: usize,
    pub every: u32,
    /// Giorno d'ancoraggio della serie e data da cui è stato aperto il modulo:
    /// se la data non cambia, l'ancoraggio resta quello della scadenza.
    pub anchor_day: u32,
    pub original_date: Option<NaiveDate>,
    /// Occorrenze residue (stringa vuota = senza fine).
    pub remaining: String,
    pub auto: bool,
    pub notice: u32,
    pub memo: String,
    /// Righe del frazionamento; vuote = categoria unica.
    pub splits: Vec<SplitDraft>,
}

impl ScheduledForm {
    pub const RECURRENCES: [(&'static str, &'static str, &'static str); 5] = [
        ("none", "Una sola volta", ""),
        ("weekly", "Ogni settimana", "settimana/e"),
        ("monthly", "Ogni mese", "mese/i"),
        ("quarterly", "Ogni trimestre", "trimestre/i"),
        ("yearly", "Ogni anno", "anno/i"),
    ];

    pub fn new(account_id: i64) -> Self {
        ScheduledForm {
            id: 0,
            account_id,
            date: today().format("%d/%m/%Y").to_string(),
            amount: String::new(),
            payee: String::new(),
            category_id: None,
            recurrence: 2,
            every: 1,
            anchor_day: 0,
            original_date: None,
            remaining: String::new(),
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        }
    }

    pub fn from_scheduled(s: &Scheduled) -> Self {
        ScheduledForm {
            id: s.id,
            account_id: s.account_id,
            date: s.due_date.format("%d/%m/%Y").to_string(),
            amount: format!("{:.2}", s.amount.units()).replace('.', ","),
            payee: s.payee.clone(),
            category_id: s.category_id,
            recurrence: Self::RECURRENCES
                .iter()
                .position(|(key, _, _)| *key == s.recurrence)
                .unwrap_or(0),
            every: s.every.max(1),
            anchor_day: s.anchor_day.max(1),
            original_date: Some(s.due_date),
            remaining: s.remaining.map(|n| n.to_string()).unwrap_or_default(),
            auto: s.auto,
            notice: s.notice,
            memo: s.memo.clone(),
            splits: s
                .splits
                .iter()
                .map(|line| SplitDraft {
                    category_id: line.category_id,
                    amount: format!("{:.2}", line.amount.units()).replace('.', ","),
                    memo: line.memo.clone(),
                })
                .collect(),
        }
    }

    pub fn kind(&self) -> &'static str {
        Self::RECURRENCES[self.recurrence.min(4)].0
    }

    /// Prossime date della serie, per l'anteprima nel dialogo.
    pub fn preview(&self, count: usize) -> Vec<NaiveDate> {
        let Some(date) = parse_date(&self.date) else {
            return Vec::new();
        };
        let schedule = Schedule::new(
            Unit::from_key(self.kind()),
            self.every,
            match self.original_date {
                Some(old) if old == date => self.anchor_day,
                _ => date.day(),
            },
        );
        let limit = self
            .remaining
            .trim()
            .parse::<u32>()
            .ok()
            .unwrap_or(u32::MAX)
            .max(1) as usize;
        (0..count.min(limit) as u32)
            .map_while(|index| schedule.occurrence(date, index))
            .collect()
    }
}

pub struct LoanSetupForm {
    pub account_id: i64,
    pub principal: String,
    pub rate: String,
    pub months: String,
    pub method: usize,
    pub start: String,
    pub extra: String,
}

impl LoanSetupForm {
    pub fn new(account_id: i64) -> Self {
        LoanSetupForm {
            account_id,
            principal: "12.000.000".into(),
            rate: "6,5".into(),
            months: "120".into(),
            method: 0,
            start: today().format("%d/%m/%Y").to_string(),
            extra: "0".into(),
        }
    }
}

pub struct InvestForm {
    pub kind: usize,
    pub account_id: i64,
    pub security_id: Option<i64>,
    pub date: String,
    pub shares: String,
    pub price: String,
    pub fee: String,
    pub memo: String,
}

impl InvestForm {
    /// `kind` 0 = acquisto/vendita, 1 = frazionamento, 2 = rettifica.
    pub fn new(account_id: Option<i64>, securities: &[Security], kind: usize) -> Self {
        let first = securities.first();
        InvestForm {
            kind: match kind {
                1 => 3,
                2 => 6,
                _ => 0,
            },
            account_id: account_id.unwrap_or(1),
            security_id: first.map(|s| s.id),
            date: today().format("%d/%m/%Y").to_string(),
            shares: match kind {
                1 => "2".into(),
                2 => "0".into(),
                _ => "1".into(),
            },
            price: first
                .map(|s| format!("{:.3}", s.price.units()).replace('.', ","))
                .unwrap_or_else(|| "0".into()),
            fee: "0".into(),
            memo: String::new(),
        }
    }
}

pub struct SecurityForm {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    pub kind: String,
    pub price: String,
}

impl SecurityForm {
    pub fn new() -> Self {
        SecurityForm {
            id: 0,
            symbol: String::new(),
            name: String::new(),
            kind: "azione".into(),
            price: "0".into(),
        }
    }
}

/// Riga della finestra «Aggiorna quotazioni»: un titolo dell'elenco.
pub struct QuoteRow {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    /// Prezzo attualmente memorizzato.
    pub current: Price,
    /// Prezzo digitato a mano o arrivato da Yahoo Finance.
    pub input: String,
    /// Esito dell'ultima richiesta per questa riga.
    pub status: String,
    /// Vero se il prezzo è stato scaricato e non ancora applicato.
    pub downloaded: bool,
    /// Vero se il titolo ha una posizione in portafoglio.
    pub held: bool,
}

/// Stato della finestra «Aggiorna quotazioni» (Strumenti > Aggiorna quotazioni).
pub struct QuotesForm {
    pub rows: Vec<QuoteRow>,
    /// Valuta base dell'archivio, in cui i prezzi vengono memorizzati.
    pub base: String,
    pub message: String,
    /// Vero mentre un lotto di richieste è in corso.
    pub downloading: bool,
    /// Mostra anche i titoli senza posizione (gli indici di esempio).
    pub show_all: bool,
}

impl QuotesForm {
    pub fn new(securities: &[Security], holdings: &[Holding], base: &str) -> Self {
        let rows = securities
            .iter()
            .map(|s| QuoteRow {
                id: s.id,
                symbol: s.symbol.clone(),
                name: s.name.clone(),
                current: s.price,
                // Vuoto: il prezzo memorizzato resta finché non ne arriva uno.
                input: String::new(),
                status: if s.price.is_zero() {
                    "prezzo assente".into()
                } else {
                    String::new()
                },
                downloaded: false,
                held: holdings.iter().any(|h| h.security_id == s.id),
            })
            .collect();
        QuotesForm {
            rows,
            base: base.to_string(),
            message: String::new(),
            downloading: false,
            show_all: false,
        }
    }

    /// Riga visibile: i titoli posseduti e quelli con un prezzo, oppure tutti
    /// se l'utente ha scelto di vedere anche gli indici di esempio.
    fn visible(&self, row: &QuoteRow) -> bool {
        self.show_all || row.held || !row.current.is_zero()
    }
}

/// Stato di «Imposta grafici e rendiconti» (Strumenti > Imposta grafici e rendiconti).
pub struct ReportSetupForm {
    /// 0 conto economico, 1 patrimonio, 2 flusso, 3 fisco.
    pub tab: usize,
    pub interval: usize,
    pub year: String,
    pub detail: bool,
    pub compare: bool,
    pub percent: bool,
    pub graph: bool,
    pub bars: usize,
    pub chart: usize,
    pub title: String,
}

impl ReportSetupForm {
    pub fn new(app: &MoneyApp) -> Self {
        let tab = match app.report_tab {
            ReportTab::Income => 0,
            ReportTab::Worth => 1,
            ReportTab::Flow => 2,
            ReportTab::Tax => 3,
        };
        ReportSetupForm {
            tab,
            interval: app.report_interval.min(2),
            year: app.report_year.to_string(),
            detail: app.report_detail,
            compare: app.report_compare,
            percent: app.report_show_percent,
            graph: app.report_graph,
            bars: app.report_bars,
            chart: app.report_chart.min(2),
            title: app.report_title.clone(),
        }
    }
}

/// Stato di «Rendiconti > Salva rendiconto»: un nome per l'insieme di scelte
/// correnti, da riaprire con un clic dalla pagina Rendiconti.
pub struct ReportPresetForm {
    pub name: String,
}

impl ReportPresetForm {
    pub fn new(name: String) -> Self {
        ReportPresetForm { name }
    }
}

pub struct PartyForm {
    pub id: i64,
    pub name: String,
    pub vat_number: String,
    pub tax_code: String,
    pub address: String,
    pub email: String,
    pub supplier: bool,
}

impl PartyForm {
    pub fn new() -> Self {
        PartyForm {
            id: 0,
            name: String::new(),
            vat_number: String::new(),
            tax_code: String::new(),
            address: String::new(),
            email: String::new(),
            supplier: false,
        }
    }

    pub fn from_party(p: &Party) -> Self {
        PartyForm {
            id: p.id,
            name: p.name.clone(),
            vat_number: p.vat_number.clone(),
            tax_code: p.tax_code.clone(),
            address: p.address.clone(),
            email: p.email.clone(),
            supplier: p.supplier,
        }
    }
}

#[derive(Clone, Debug)]
pub struct InvoiceLineForm {
    pub description: String,
    pub quantity: String,
    pub price: String,
    pub vat: String,
}

impl Default for InvoiceLineForm {
    fn default() -> Self {
        InvoiceLineForm {
            description: String::new(),
            quantity: "1".into(),
            price: "0".into(),
            vat: "22".into(),
        }
    }
}

pub struct InvoiceForm {
    pub id: i64,
    /// 0 = emessa, 1 = ricevuta.
    pub kind: usize,
    pub party_id: Option<i64>,
    pub number: String,
    pub date: String,
    pub due_date: String,
    pub notes: String,
    pub paid: bool,
    pub lines: Vec<InvoiceLineForm>,
}

impl InvoiceForm {
    pub fn new(kind: usize, party_id: Option<i64>, parties: &[Party]) -> Self {
        // Le note di credito seguono il lato della fattura che stornano:
        // una nota emessa va a un cliente, una ricevuta a un fornitore.
        let purchase = !InvoiceKind::from_index(kind).is_sale();
        let party = party_id.or_else(|| {
            parties
                .iter()
                .find(|p| p.supplier == purchase)
                .map(|p| p.id)
        });
        let date = today();
        InvoiceForm {
            id: 0,
            kind,
            party_id: party,
            number: String::new(),
            date: date.format("%d/%m/%Y").to_string(),
            due_date: date
                .checked_add_days(chrono::Days::new(30))
                .unwrap_or(date)
                .format("%d/%m/%Y")
                .to_string(),
            notes: String::new(),
            paid: false,
            lines: vec![InvoiceLineForm::default()],
        }
    }

    pub fn from_invoice(inv: &Invoice) -> Self {
        InvoiceForm {
            id: inv.id,
            kind: inv.kind.index(),
            party_id: inv.party_id,
            number: inv.number.clone(),
            date: inv.date.format("%d/%m/%Y").to_string(),
            due_date: inv.due_date.format("%d/%m/%Y").to_string(),
            notes: inv.notes.clone(),
            paid: inv.paid,
            lines: inv
                .lines
                .iter()
                .map(|l| InvoiceLineForm {
                    description: l.description.clone(),
                    quantity: format!("{:.2}", l.quantity).replace('.', ","),
                    price: format!("{:.2}", l.unit_price.units()).replace('.', ","),
                    vat: format!("{:.1}", l.vat_rate).replace('.', ","),
                })
                .collect(),
        }
    }
}

pub struct NewLoanForm {
    pub name: String,
    pub principal: String,
    pub rate: String,
    pub months: String,
    pub method: usize,
    pub start: String,
    pub extra: String,
}

impl NewLoanForm {
    pub fn new() -> Self {
        NewLoanForm {
            name: "Nuovo prestito".into(),
            principal: "20.000.000".into(),
            rate: "5,5".into(),
            months: "120".into(),
            method: 0,
            start: today().format("%d/%m/%Y").to_string(),
            extra: "0".into(),
        }
    }
}

pub struct LoanAdjustForm {
    /// 0 = quota capitale, 1 = interessi, 2 = saldo residuo.
    pub kind: usize,
    pub number: String,
    pub value: String,
    pub account_id: Option<i64>,
}

impl LoanAdjustForm {
    pub const KINDS: [(&'static str, &'static str); 3] = [
        ("Rettifica importo rata", "Nuova quota capitale della rata"),
        ("Rettifica interessi", "Nuovo importo interessi della rata"),
        ("Rettifica saldo prestito", "Nuovo saldo residuo dopo la rata"),
    ];

    pub fn new(kind: usize, account_id: Option<i64>) -> Self {
        LoanAdjustForm {
            kind,
            number: "1".into(),
            value: String::new(),
            account_id,
        }
    }
}

pub struct ReconcileForm {
    pub account_id: i64,
    pub statement_balance: String,
    pub statement_date: String,
    pub selected: Vec<i64>,
}

impl ReconcileForm {
    pub fn new(account_id: i64) -> Self {
        ReconcileForm {
            account_id,
            statement_balance: String::new(),
            statement_date: today().format("%d/%m/%Y").to_string(),
            selected: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ConfirmAction {
    DeleteTransaction(i64),
    DeleteAccount(i64),
    DeleteCategory(i64),
    DeleteHolding(i64),
    DeleteScheduled(i64),
    RegisterScheduled(i64),
    PayLoanInstallment,
    DeleteInvoice(i64),
    DeleteParty(i64),
    DeleteInvestment(i64),
    ResetSeed,
}

/// Riga in modifica nel dialogo di frazionamento.
pub struct SplitDraft {
    pub category_id: Option<i64>,
    pub amount: String,
    pub memo: String,
}

/// Frazionamento di un'operazione: più categorie per lo stesso movimento.
pub struct SplitForm {
    pub tx_id: i64,
    pub payee: String,
    pub total: Money,
    pub lines: Vec<SplitDraft>,
}

impl SplitForm {
    pub fn from_tx(tx: &Transaction, splits: Vec<SplitLine>) -> Self {
        SplitForm {
            tx_id: tx.id,
            payee: if tx.payee.is_empty() {
                "Operazione".into()
            } else {
                tx.payee.clone()
            },
            total: tx.amount,
            lines: if splits.is_empty() {
                vec![SplitDraft {
                    category_id: tx.category_id,
                    amount: format!("{:.2}", tx.amount.units()).replace('.', ","),
                    memo: String::new(),
                }]
            } else {
                splits
                    .into_iter()
                    .map(|s| SplitDraft {
                        category_id: s.category_id,
                        amount: format!("{:.2}", s.amount.units()).replace('.', ","),
                        memo: s.memo,
                    })
                    .collect()
            },
        }
    }
}

/// Cosa mostra l'anteprima di stampa: le due cose che l'originale stampa
/// direttamente dal menu File.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    Report,
    Register,
}

/// Procedura guidata di acquisto o vendita: tre passi come l'originale
/// (conto e titolo, importi, riepilogo) con Indietro/Avanti/Fine.
pub struct InvestWizardForm {
    pub buy: bool,
    pub account_id: i64,
    pub security_id: Option<i64>,
    pub date: String,
    pub shares: String,
    pub price: String,
    pub fee: String,
    pub memo: String,
    pub step: usize,
}

impl InvestWizardForm {
    pub fn new(account_id: Option<i64>, securities: &[Security]) -> Self {
        let first = securities.first();
        InvestWizardForm {
            buy: true,
            account_id: account_id.unwrap_or(1),
            security_id: first.map(|s| s.id),
            date: today().format("%d/%m/%Y").to_string(),
            shares: "1".into(),
            price: first
                .map(|s| format!("{:.3}", s.price.units()).replace('.', ","))
                .unwrap_or_else(|| "0".into()),
            fee: "0".into(),
            memo: String::new(),
            step: 0,
        }
    }
}

pub enum Dialog {
    Transaction(TxForm),
    Split(SplitForm),
    Account(AccountForm),
    /// File > Nuovo > Conto: procedura guidata a più passi come l'originale.
    AccountWizard(AccountWizardForm),
    Category(CategoryForm),
    Holding(HoldingForm),
    Budget(BudgetForm),
    Scheduled(ScheduledForm),
    Reconcile(ReconcileForm),
    LoanSetup(LoanSetupForm),
    NewLoan(NewLoanForm),
    LoanAdjust(LoanAdjustForm),
    Invest(InvestForm),
    InvestWizard(InvestWizardForm),
    Security(SecurityForm),
    /// Strumenti > Aggiorna quotazioni: download da Yahoo Finance o prezzo a mano.
    Quotes(QuotesForm),
    /// File > Imposta grafici e rendiconti: stampa dei rendiconti.
    ReportPrint(PrinterSettings),
    /// Rendiconti > Personalizza: colonne, intervallo e grafico.
    ReportSetup(ReportSetupForm),
    /// Rendiconti > Salva rendiconto: nome di un rendiconto personalizzato.
    ReportPreset(ReportPresetForm),
    /// Anteprima di stampa del rendiconto o del registro corrente.
    PrintPreview(PreviewKind),
    Party(PartyForm),
    Invoice(InvoiceForm),
    /// Preferiti > Scegli conti preferiti.
    Favorites(Vec<Page>),
    /// File > Nuovo > Nuovo file.
    NewFile(NewFileForm),
    /// File > Password.
    Password(PasswordForm),
    /// File > Imposta stampante.
    Printer(PrinterSettings),
    /// File > Imposta assegni.
    ChequeSetup(ChequeSettings),
    /// File > Imposta fattura: dati del cedente.
    InvoiceSetup(InvoiceSettings),
    /// File > Stampa assegni.
    PrintCheques(PrintChequesForm),
    /// Strumenti > Trova e sostituisci.
    FindReplace(FindReplaceForm),
    /// Strumenti > Personalizza i Consigli di Money.
    Advice(AdviceSettings),
    /// Strumenti > Servizi in linea.
    Online,
    /// Strumenti > Opzioni.
    Options,
    About,
    /// Strumenti > Finestre originali: catalogo 1:1 dei template dei dialoghi.
    TemplateCatalog(CatalogForm),
    /// Portafoglio > Colonne: scelta e ordine delle colonne (`mpport` 25503).
    PortfolioColumns(PortfolioColumnsForm),
    /// Portafoglio > Raggruppamento: intestazioni dei gruppi (`mpport` 25606).
    PortfolioGrouping(PortfolioGroupingForm),
    /// Budget > Budget automatico: quote mensili ricavate dai dati storici
    /// (`mnyob99` 12115).
    AutoBudget(AutoBudgetForm),
    /// Password di un archivio `.mny` protetto da MSISAM.
    MnyPassword(MnyPasswordForm),
    Import(ImportReport),
    Confirm { message: String, action: ConfirmAction },
}

/// Finestra modale con la barra del titolo blu di Windows 98: testo bianco
/// in grassetto a sinistra e pulsante di chiusura a rilievo a destra.
pub(crate) struct ClassicWindow<'a> {
    title: &'a str,
    width: f32,
}

pub(crate) fn window<'a>(title: &'a str, width: f32) -> ClassicWindow<'a> {
    ClassicWindow { title, width }
}

impl ClassicWindow<'_> {
    pub(crate) fn show<R>(
        self,
        ctx: &egui::Context,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Option<R> {
        let mut result = None;
        egui::Window::new(self.title)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .default_width(self.width)
            .frame(
                egui::Frame::NONE
                    .fill(theme::WIN_FACE)
                    .stroke(egui::Stroke::new(1.0_f32, theme::WIN_DARK))
                    .inner_margin(egui::Margin::same(2)),
            )
            .show(ctx, |ui| {
                let width = ui.available_width().max(self.width - 8.0);
                let (bar, _) =
                    ui.allocate_exact_size(egui::vec2(width, 19.0), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(bar, 0, theme::SELECT_NAVY);
                // Il catalogo dei template si disegna anche in un contesto
                // senza il tema installato (test): se la famiglia grassetto non
                // esiste, ripiegare su quella proporzionale invece di panico.
                let bold = egui::FontFamily::Name("bold".into());
                let family = if ctx.fonts(|fonts| fonts.families().contains(&bold)) {
                    bold
                } else {
                    egui::FontFamily::Proportional
                };
                p.text(
                    egui::pos2(bar.left() + 5.0, bar.center().y),
                    egui::Align2::LEFT_CENTER,
                    self.title,
                    egui::FontId::new(11.0, family),
                    Color32::WHITE,
                );
                let close = egui::Rect::from_min_size(
                    egui::pos2(bar.right() - 18.0, bar.top() + 2.5),
                    egui::vec2(15.0, 14.0),
                );
                let close_resp = ui.interact(close, ui.id().with("close"), egui::Sense::click());
                let p = ui.painter();
                p.rect_filled(close, 0, theme::WIN_FACE);
                theme::bevel(p, close, !close_resp.is_pointer_button_down_on());
                let c = close.center();
                let pen = egui::Stroke::new(1.0_f32, theme::TEXT);
                p.line_segment([egui::pos2(c.x - 2.5, c.y - 2.5), egui::pos2(c.x + 2.5, c.y + 2.5)], pen);
                p.line_segment([egui::pos2(c.x + 2.5, c.y - 2.5), egui::pos2(c.x - 2.5, c.y + 2.5)], pen);
                if close_resp.clicked() {
                    ctx.data_mut(|d| {
                        d.insert_temp(egui::Id::new("money_dialog_close"), true)
                    });
                }
                ui.add_space(4.0);
                result = Some(add(ui));
            });
        result
    }
}

fn row_label(ui: &mut egui::Ui, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(RichText::new(text).size(11.0).color(theme::TEXT));
    });
}

impl Dialog {
    /// Mostra la finestra. Restituisce `true` se deve restare aperta.
    pub fn show(&mut self, ctx: &egui::Context, app: &mut MoneyApp) -> bool {
        match self {
            Dialog::Transaction(form) => show_transaction(ctx, app, form),
            Dialog::Split(form) => show_split(ctx, app, form),
            Dialog::Account(form) => show_account(ctx, app, form),
            Dialog::AccountWizard(form) => show_account_wizard(ctx, app, form),
            Dialog::Category(form) => show_category(ctx, app, form),
            Dialog::Holding(form) => show_holding(ctx, app, form),
            Dialog::Budget(form) => show_budget(ctx, app, form),
            Dialog::Scheduled(form) => show_scheduled(ctx, app, form),
            Dialog::Reconcile(form) => show_reconcile(ctx, app, form),
            Dialog::LoanSetup(form) => show_loan_setup(ctx, app, form),
            Dialog::NewLoan(form) => show_new_loan(ctx, app, form),
            Dialog::LoanAdjust(form) => show_loan_adjust(ctx, app, form),
            Dialog::Invest(form) => show_invest(ctx, app, form),
            Dialog::InvestWizard(form) => show_invest_wizard(ctx, app, form),
            Dialog::Security(form) => show_security(ctx, app, form),
            Dialog::Quotes(form) => show_quotes(ctx, app, form),
            Dialog::ReportPrint(settings) => show_report_print(ctx, app, settings),
            Dialog::ReportSetup(form) => show_report_setup(ctx, app, form),
            Dialog::ReportPreset(form) => show_report_preset(ctx, app, form),
            Dialog::PrintPreview(kind) => show_print_preview(ctx, app, *kind),
            Dialog::Party(form) => show_party(ctx, app, form),
            Dialog::Invoice(form) => show_invoice(ctx, app, form),
            Dialog::Favorites(list) => show_favorites(ctx, app, list),
            Dialog::NewFile(form) => show_new_file(ctx, app, form),
            Dialog::MnyPassword(form) => show_mny_password(ctx, app, form),
            Dialog::Password(form) => show_password(ctx, app, form),
            Dialog::Printer(settings) => show_printer(ctx, app, settings),
            Dialog::ChequeSetup(settings) => show_cheque_setup(ctx, app, settings),
            Dialog::InvoiceSetup(settings) => show_invoice_setup(ctx, app, settings),
            Dialog::PrintCheques(form) => show_print_cheques(ctx, app, form),
            Dialog::FindReplace(form) => show_find_replace(ctx, app, form),
            Dialog::Advice(settings) => show_advice(ctx, app, settings),
            Dialog::Online => show_online(ctx),
            Dialog::Options => show_options(ctx, app),
            Dialog::About => show_about(ctx),
            Dialog::TemplateCatalog(form) => dialogs_catalog::show_catalog(ctx, app, form),
            Dialog::PortfolioColumns(form) => show_portfolio_columns(ctx, app, form),
            Dialog::PortfolioGrouping(form) => show_portfolio_grouping(ctx, app, form),
            Dialog::AutoBudget(form) => show_auto_budget(ctx, app, form),
            Dialog::Import(report) => show_import(ctx, app, report),
            Dialog::Confirm { message, action } => show_confirm(ctx, app, message, action),
        }
    }
}

fn show_transaction(ctx: &egui::Context, app: &mut MoneyApp, form: &mut TxForm) -> bool {
    let mut open = true;
    let mut save = false;
    let mut close = false;
    let mut delete = false;
    let mut open_split = false;
    window(if form.id == 0 { "Nuova operazione" } else { "Modifica operazione" }, 500.0)
        .show(ctx, |ui| {
            ui.set_width(480.0);
            egui::Grid::new("tx_grid")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    row_label(ui, "Conto");
                    egui::ComboBox::from_id_salt("tx_account")
                        .selected_text(app.account_name(form.account_id))
                        .width(300.0)
                        .show_ui(ui, |ui| {
                            for a in app.accounts.clone() {
                                ui.selectable_value(&mut form.account_id, a.id, a.name);
                            }
                        });
                    ui.end_row();

                    row_label(ui, "Data");
                    ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
                    ui.end_row();

                    row_label(ui, "Descrizione / beneficiario");
                    ui.add(egui::TextEdit::singleline(&mut form.payee).desired_width(300.0));
                    ui.end_row();

                    row_label(ui, "Importo (negativo = uscita)");
                    ui.add(
                        egui::TextEdit::singleline(&mut form.amount)
                            .desired_width(140.0)
                            .hint_text("es. -45.000"),
                    );
                    ui.end_row();

                    row_label(ui, "Categoria");
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [220.0, 22.0],
                            egui::Label::new(app.category_name(form.category_id)),
                        );
                        ui.menu_button("Scegli...", |ui| {
                            if ui.button("(nessuna)").clicked() {
                                form.category_id = None;
                                ui.close_menu();
                            }
                            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                                for c in &app.categories {
                                    if ui
                                        .selectable_label(
                                            form.category_id == Some(c.id),
                                            format!("{}  ·  {}", c.name, c.kind.label()),
                                        )
                                        .clicked()
                                    {
                                        form.category_id = Some(c.id);
                                        ui.close_menu();
                                    }
                                }
                            });
                        });
                    });
                    ui.end_row();

                    row_label(ui, "Trasferimento verso");
                    egui::ComboBox::from_id_salt("tx_transfer")
                        .selected_text(
                            form
                                .transfer_account_id
                                .map(|id| app.account_name(id))
                                .unwrap_or_else(|| "(nessuno)".into()),
                        )
                        .width(300.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut form.transfer_account_id, None, "(nessuno)");
                            for a in app.accounts.clone() {
                                ui.selectable_value(
                                    &mut form.transfer_account_id,
                                    Some(a.id),
                                    a.name,
                                );
                            }
                        });
                    ui.end_row();

                    row_label(ui, "Numero assegno");
                    ui.add(egui::TextEdit::singleline(&mut form.number).desired_width(110.0));
                    ui.end_row();

                    row_label(ui, "Memo");
                    ui.add(egui::TextEdit::singleline(&mut form.memo).desired_width(300.0));
                    ui.end_row();

                    row_label(ui, "Riconciliata");
                    ui.checkbox(&mut form.cleared, "Operazione riconciliata con l'estratto conto");
                    ui.end_row();
                });

            ui.add_space(8.0);
            if let Some(m) = parse_amount(&form.amount) {
                ui.label(
                    RichText::new(format!("Importo: {}", app.fmt(m)))
                        .size(11.5)
                        .color(theme::MUTED),
                );
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                    save = true;
                }
                if form.id != 0 && theme::bevel_button(ui, "Fraziona...", 100.0).clicked() {
                    open_split = true;
                }
                if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                    close = true;
                }
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if form.id != 0 && theme::bevel_button(ui, "Elimina", 92.0).clicked() {
                        delete = true;
                    }
                });
            });
        });

    if open_split {
        if let Ok(tx) = app.db.transaction(form.id) {
            if let Some(tx) = tx {
                let splits = app.db.splits_for(form.id).unwrap_or_default();
                app.dialog = Some(Dialog::Split(SplitForm::from_tx(&tx, splits)));
            }
        }
        return false;
    }
    if save {
        let date = parse_date(&form.date).unwrap_or_else(today);
        let amount = parse_amount(&form.amount);
        if form.payee.trim().is_empty() && amount.is_none() {
            app.notify("Inserire almeno una descrizione o un importo.");
        } else if let Some(amount) = amount {
            let mut tx = Transaction::new(form.account_id, date, amount);
            tx.id = form.id;
            tx.payee = form.payee.trim().to_string();
            tx.category_id = form.category_id;
            tx.memo = form.memo.clone();
            tx.number = form.number.clone();
            tx.cleared = form.cleared;
            tx.transfer_account_id = form.transfer_account_id;
            match app.db.save_transaction(&mut tx) {
                Ok(_) => {
                    app.selected_account = Some(tx.account_id);
                    app.reload();
                    app.notify("Operazione salvata.");
                    return false;
                }
                Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
            }
        } else {
            app.notify("Importo non valido. Usare ad esempio -45.000 o 1.234,56.");
        }
    }
    if close {
        open = false;
    }
    if delete {
        app.dialog = Some(Dialog::Confirm {
            message: "Eliminare questa operazione?".into(),
            action: ConfirmAction::DeleteTransaction(form.id),
        });
        return false;
    }
    open
}

fn show_split(ctx: &egui::Context, app: &mut MoneyApp, form: &mut SplitForm) -> bool {
    let mut open = true;
    let mut save = false;
    let mut close = false;
    let mut reset = false;
    window("Fraziona operazione", 387.0).show(ctx, |ui| {
        ui.set_width(620.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&form.payee).size(12.5).strong());
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Importo {}", app.fmt(form.total)))
                        .size(11.5)
                        .color(theme::MUTED),
                );
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (label, width) in [("Categoria", 190.0), ("Importo", 110.0), ("Memo", 180.0)] {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(width, 16.0),
                    egui::Sense::hover(),
                );
                ui.painter().text(
                    egui::pos2(rect.left(), rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::proportional(10.5),
                    theme::TEXT,
                );
            }
        });
        let mut remove = None;
        for (index, line) in form.lines.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(190.0, 22.0),
                    egui::Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.menu_button(app.category_name(line.category_id), |ui| {
                            if ui.button("(nessuna)").clicked() {
                                line.category_id = None;
                                ui.close_menu();
                            }
                            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                                for c in &app.categories {
                                    if ui
                                        .selectable_label(
                                            line.category_id == Some(c.id),
                                            format!("{}  ·  {}", c.name, c.kind.label()),
                                        )
                                        .clicked()
                                    {
                                        line.category_id = Some(c.id);
                                        ui.close_menu();
                                    }
                                }
                            });
                        });
                    },
                );
                ui.add(egui::TextEdit::singleline(&mut line.amount).desired_width(110.0));
                ui.add(egui::TextEdit::singleline(&mut line.memo).desired_width(180.0));
                if ui.small_button("Rimuovi").on_hover_text("Rimuovi riga").clicked() {
                    remove = Some(index);
                }
            });
        }
        if let Some(index) = remove {
            form.lines.remove(index);
        }
        ui.add_space(4.0);
        if theme::bevel_button(ui, "Aggiungi riga", 110.0).clicked() {
            form.lines.push(SplitDraft {
                category_id: None,
                amount: String::new(),
                memo: String::new(),
            });
        }
        ui.add_space(6.0);

        let assigned: Money = form
            .lines
            .iter()
            .filter_map(|l| parse_amount(&l.amount))
            .sum();
        let difference = form.total - assigned;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Assegnato {} di {}",
                    app.fmt(assigned),
                    app.fmt(form.total)
                ))
                .size(11.0)
                .color(theme::MUTED),
            );
            ui.add_space(12.0);
            if difference.is_zero() {
                ui.label(RichText::new("Bilanciato").size(11.0).strong().color(theme::GREEN));
            } else {
                ui.label(
                    RichText::new(format!("Differenza {}", app.fmt(difference)))
                        .size(11.0)
                        .strong()
                        .color(theme::RED),
                );
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                close = true;
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if theme::bevel_button(ui, "Rimuovi frazionamento", 176.0).clicked() {
                    reset = true;
                }
            });
        });
    });

    if reset {
        if let Err(err) = app.db.set_splits(form.tx_id, &[]) {
            app.notify(format!("Rimozione non riuscita: {err}"));
        } else {
            app.reload();
            app.notify("Frazionamento rimosso.");
            return false;
        }
    }
    if save {
        let mut lines = Vec::new();
        let mut invalid = false;
        for line in &form.lines {
            match parse_amount(&line.amount) {
                Some(amount) => lines.push(SplitLine {
                    id: 0,
                    transaction_id: form.tx_id,
                    category_id: line.category_id,
                    amount,
                    memo: line.memo.clone(),
                }),
                None => invalid = true,
            }
        }
        let assigned: Money = lines.iter().map(|l| l.amount).sum();
        if invalid {
            app.notify("Importo non valido in una riga del frazionamento.");
        } else if assigned != form.total {
            app.notify("La somma delle righe deve essere uguale all'importo dell'operazione.");
        } else if let Err(err) = app.db.set_splits(form.tx_id, &lines) {
            app.notify(format!("Salvataggio non riuscito: {err}"));
        } else {
            app.reload();
            app.notify("Frazionamento salvato.");
            return false;
        }
    }
    if close {
        open = false;
    }
    if !open {
        app.dialog = None;
    }
    open
}

fn show_account(ctx: &egui::Context, app: &mut MoneyApp, form: &mut AccountForm) -> bool {
    let mut open = true;
    let mut save = false;
    window(if form.id == 0 { "Nuovo conto" } else { "Modifica conto" }, 470.0).show(ctx, |ui| {
        ui.set_width(450.0);
        egui::Grid::new("acct_grid").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            row_label(ui, "Nome del conto");
            ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(280.0));
            ui.end_row();

            row_label(ui, "Tipo");
            egui::ComboBox::from_id_salt("acct_kind")
                .selected_text(AccountKind::ALL[form.kind.min(6)].label())
                .width(280.0)
                .show_ui(ui, |ui| {
                    for (i, k) in AccountKind::ALL.iter().enumerate() {
                        ui.selectable_value(&mut form.kind, i, k.label());
                    }
                });
            ui.end_row();

            row_label(ui, "Valuta");
            egui::ComboBox::from_id_salt("acct_currency")
                .selected_text(&form.currency)
                .width(120.0)
                .show_ui(ui, |ui| {
                    for c in crate::engine::currency::CURRENCIES {
                        ui.selectable_value(&mut form.currency, c.code.to_string(), format!("{} — {}", c.code, c.name));
                    }
                });
            ui.end_row();

            row_label(ui, "Saldo iniziale");
            ui.add(egui::TextEdit::singleline(&mut form.opening).desired_width(140.0));
            ui.end_row();

            row_label(ui, "Numero conto");
            ui.add(egui::TextEdit::singleline(&mut form.number).desired_width(200.0));
            ui.end_row();

            row_label(ui, "Istituto");
            ui.add(egui::TextEdit::singleline(&mut form.institution).desired_width(280.0));
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        if form.name.trim().is_empty() {
            app.notify("Il nome del conto è obbligatorio.");
        } else {
            let mut account = match app.accounts.iter().find(|a| a.id == form.id) {
                Some(a) => a.clone(),
                None => Account::new("", AccountKind::Bank),
            };
            account.name = form.name.trim().to_string();
            account.kind = AccountKind::ALL[form.kind.min(6)];
            account.currency = form.currency.clone();
            account.opening_balance = parse_amount(&form.opening).unwrap_or(Money::ZERO);
            account.number = form.number.clone();
            account.institution = form.institution.clone();
            match app.db.save_account(&mut account) {
                Ok(id) => {
                    app.selected_account = Some(id);
                    app.reload();
                    app.notify("Conto salvato.");
                    return false;
                }
                Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
            }
        }
    }
    open
}

/// Pannello illustrato a sinistra delle procedure guidate: riproduce la
/// striscia `classbarnpict` dei template originali (ACCTWIZ, XBANK, INVEST).
fn wizard_banner(ui: &mut egui::Ui, kind: AccountKind) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(100.0, 252.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 0, Color32::from_rgb(0x33, 0x66, 0x99));
    p.rect_filled(
        egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 78.0)),
        0,
        Color32::from_rgb(0x18, 0x41, 0x68),
    );
    p.text(
        egui::pos2(rect.center().x, rect.top() + 26.0),
        egui::Align2::CENTER_CENTER,
        "Microsoft",
        egui::FontId::proportional(11.0),
        Color32::from_rgb(0xD8, 0xE2, 0xEE),
    );
    p.text(
        egui::pos2(rect.center().x, rect.top() + 47.0),
        egui::Align2::CENTER_CENTER,
        "Money 2000",
        egui::FontId::new(17.0, egui::FontFamily::Proportional),
        Color32::WHITE,
    );
    p.text(
        egui::pos2(rect.center().x, rect.top() + 114.0),
        egui::Align2::CENTER_CENTER,
        kind.glyph(),
        egui::FontId::proportional(40.0),
        Color32::from_rgb(0xE7, 0xE7, 0xD6),
    );
    p.text(
        egui::pos2(rect.center().x, rect.top() + 158.0),
        egui::Align2::CENTER_CENTER,
        kind.label(),
        egui::FontId::proportional(11.0),
        Color32::WHITE,
    );
}

/// File > Nuovo > Conto: la sequenza e i testi vengono dai template 130-136
/// di `mnyob99.dll`, non da una finestra unica inventata.
fn show_account_wizard(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    form: &mut AccountWizardForm,
) -> bool {
    let mut open = true;
    let mut save = false;
    let mut step = form.step.min(AccountWizardForm::STEPS.len() - 1);
    let mut error: Option<String> = None;
    window("Nuovo conto", 600.0).show(ctx, |ui| {
        ui.set_width(570.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(AccountWizardForm::STEPS[step])
                    .size(14.0)
                    .strong()
                    .color(NAVY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Passo {} di {}",
                        step + 1,
                        AccountWizardForm::STEPS.len()
                    ))
                    .size(10.5)
                    .color(MUTED),
                );
            });
        });
        ui.separator();
        ui.add_space(6.0);
        ui.horizontal_top(|ui| {
            wizard_banner(ui, form.kind_value());
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(440.0);
                match step {
                    0 => {
                        ui.label(
                            RichText::new("Creazione guidata Nuovo conto")
                                .size(13.0)
                                .strong()
                                .color(NAVY),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(
                                "La procedura guidata consente di specificare i conti da creare e di cui \
                                 si desidera tenere traccia.",
                            )
                            .size(11.0),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "La procedura guidata consente di creare un gruppo iniziale di conti. \
                                 Successivamente sarà possibile creare nuovi conti in qualsiasi momento, \
                                 andando alla pagina Impostare i conti in Money.",
                            )
                            .size(11.0),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("Scegliere Avanti per continuare.")
                                .size(11.0)
                                .color(MUTED),
                        );
                    }
                    1 => {
                        ui.label(
                            RichText::new("Scegliere il tipo di conto da creare")
                                .size(13.0)
                                .strong()
                                .color(NAVY),
                        );
                        ui.add_space(8.0);
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(180.0);
                                for (i, kind) in AccountKind::ALL.iter().enumerate() {
                                    let selected = form.kind == i;
                                    if ui
                                        .selectable_label(selected, kind.label())
                                        .clicked()
                                    {
                                        form.kind = i;
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            let (desc_rect, _) = ui.allocate_exact_size(
                                egui::vec2(235.0, 180.0),
                                egui::Sense::hover(),
                            );
                            let p = ui.painter();
                            p.rect_filled(desc_rect, 0, Color32::WHITE);
                            p.rect_stroke(
                                desc_rect,
                                0,
                                egui::Stroke::new(1.0_f32, theme::WIN_SHADOW),
                                egui::StrokeKind::Inside,
                            );
                            let text = match form.kind_value() {
                                AccountKind::Bank => {
                                    "Conto corrente o di risparmio presso una banca. Registra \
                                     depositi, assegni e bonifici."
                                }
                                AccountKind::Cash => {
                                    "Contanti e portafoglio. Registra le spese quotidiane senza \
                                     un conto bancario."
                                }
                                AccountKind::CreditCard => {
                                    "Carta di credito o linea di credito. Il saldo rappresenta \
                                     l'importo dovuto."
                                }
                                AccountKind::Investment => {
                                    "Titoli, fondi, obbligazioni e altri investimenti. Il \
                                     portafoglio calcola quote, costo e plusvalenze."
                                }
                                AccountKind::Loan => {
                                    "Mutuo o prestito rateale. Il piano di ammortamento segue \
                                     capitale, interessi e rate."
                                }
                                AccountKind::Asset => {
                                    "Casa, auto o altro bene. Tiene il valore del patrimonio \
                                     separato dalla liquidità."
                                }
                                AccountKind::Invoice => {
                                    "Fatture emesse e ricevute, con registro IVA e documenti \
                                     collegati."
                                }
                            };
                            p.text(
                                desc_rect.min + egui::vec2(9.0, 9.0),
                                egui::Align2::LEFT_TOP,
                                text,
                                egui::FontId::proportional(11.0),
                                TEXT,
                            );
                        });
                    }
                    2 => {
                        ui.label(
                            RichText::new("Digitare il nome del conto")
                                .size(13.0)
                                .strong()
                                .color(NAVY),
                        );
                        ui.add_space(8.0);
                        egui::Grid::new("acctwiz_details")
                            .num_columns(2)
                            .spacing([12.0, 9.0])
                            .show(ui, |ui| {
                                row_label(ui, "Nome:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut form.name)
                                        .desired_width(300.0)
                                        .hint_text("es. Conto corrente"),
                                );
                                ui.end_row();
                                row_label(ui, "Valuta:");
                                egui::ComboBox::from_id_salt("acctwiz_currency")
                                    .selected_text(&form.currency)
                                    .width(120.0)
                                    .show_ui(ui, |ui| {
                                        for c in crate::engine::currency::CURRENCIES {
                                            ui.selectable_value(
                                                &mut form.currency,
                                                c.code.to_string(),
                                                format!("{} — {}", c.code, c.name),
                                            );
                                        }
                                    });
                                ui.end_row();
                                row_label(ui, "Situazione fiscale:");
                                ui.vertical(|ui| {
                                    ui.radio_value(
                                        &mut form.taxable,
                                        true,
                                        "Soggetto a tassazione",
                                    );
                                    ui.label(
                                        RichText::new(
                                            "Includi gli interessi o i guadagni nei rendiconti fiscali.",
                                        )
                                        .size(10.0)
                                        .color(MUTED),
                                    );
                                    ui.radio_value(
                                        &mut form.taxable,
                                        false,
                                        "Non soggetto a tassazione",
                                    );
                                    ui.label(
                                        RichText::new(
                                            "Non includere gli interessi o i guadagni nei rendiconti fiscali.",
                                        )
                                        .size(10.0)
                                        .color(MUTED),
                                    );
                                });
                                ui.end_row();
                                row_label(ui, "Data di acquisto dell'attività:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut form.purchase)
                                        .desired_width(110.0)
                                        .hint_text("GG/MM/AAAA"),
                                );
                                ui.end_row();
                            });
                    }
                    3 => {
                        ui.label(
                            RichText::new("Assegnare un istituto finanziario")
                                .size(13.0)
                                .strong()
                                .color(NAVY),
                        );
                        ui.add_space(8.0);
                        egui::Grid::new("acctwiz_institution")
                            .num_columns(2)
                            .spacing([12.0, 9.0])
                            .show(ui, |ui| {
                                row_label(ui, "Conto tenuto presso:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut form.institution)
                                        .desired_width(300.0)
                                        .hint_text("Banca o istituto"),
                                );
                                ui.end_row();
                                row_label(ui, "Numero di conto:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut form.number)
                                        .desired_width(220.0),
                                );
                                ui.end_row();
                            });
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                "Se non si conosce il numero di conto, lasciare vuota la casella. \
                                 Sarà possibile immettere in seguito il numero di conto nella \
                                 finestra Dettagli aggiornamento. Il numero di conto non è \
                                 indispensabile per utilizzare Money, ma è utile riportarlo \
                                 all'interno del file.",
                            )
                            .size(10.5)
                            .color(MUTED),
                        );
                    }
                    4 => {
                        ui.label(
                            RichText::new("Valore iniziale del conto")
                                .size(13.0)
                                .strong()
                                .color(NAVY),
                        );
                        ui.add_space(8.0);
                        egui::Grid::new("acctwiz_opening")
                            .num_columns(2)
                            .spacing([12.0, 9.0])
                            .show(ui, |ui| {
                                row_label(ui, "Saldo iniziale:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut form.opening)
                                        .desired_width(140.0),
                                );
                                ui.end_row();
                                row_label(ui, "Valuta:");
                                ui.label(RichText::new(&form.currency).size(11.0));
                                ui.end_row();
                            });
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                "Il valore iniziale è il saldo del conto alla data di apertura: \
                                 non viene registrata un'operazione nel registro.",
                            )
                            .size(10.5)
                            .color(MUTED),
                        );
                    }
                    _ => {
                        ui.label(
                            RichText::new("Scegliere Fine per creare il conto")
                                .size(13.0)
                                .strong()
                                .color(NAVY),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(
                                "Sono state immesse tutte le informazioni necessarie alla creazione \
                                 del conto. Scegliere Fine per creare il nuovo conto.",
                            )
                            .size(11.0),
                        );
                        ui.add_space(8.0);
                        egui::Grid::new("acctwiz_summary")
                            .num_columns(2)
                            .spacing([18.0, 6.0])
                            .show(ui, |ui| {
                                row_label(ui, "Nome:");
                                ui.label(RichText::new(&form.name).strong().size(11.5));
                                ui.end_row();
                                row_label(ui, "Tipo:");
                                ui.label(form.kind_value().label());
                                ui.end_row();
                                row_label(ui, "Valuta:");
                                ui.label(&form.currency);
                                ui.end_row();
                                row_label(ui, "Istituto:");
                                ui.label(if form.institution.trim().is_empty() {
                                    "—"
                                } else {
                                    form.institution.trim()
                                });
                                ui.end_row();
                                row_label(ui, "Numero:");
                                ui.label(if form.number.trim().is_empty() {
                                    "—"
                                } else {
                                    form.number.trim()
                                });
                                ui.end_row();
                                row_label(ui, "Saldo iniziale:");
                                ui.label(app.fmt(
                                    parse_amount(&form.opening).unwrap_or(Money::ZERO),
                                ));
                                ui.end_row();
                                row_label(ui, "Situazione fiscale:");
                                ui.label(if form.taxable {
                                    "Soggetto a tassazione"
                                } else {
                                    "Non soggetto a tassazione"
                                });
                                ui.end_row();
                                row_label(ui, "Data di acquisto:");
                                ui.label(if form.purchase.trim().is_empty() {
                                    "—"
                                } else {
                                    form.purchase.trim()
                                });
                                ui.end_row();
                            });
                    }
                }
            });
        });
        if let Some(message) = &error {
            ui.add_space(6.0);
            ui.label(RichText::new(message).size(11.0).color(RED));
        }
        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.add_enabled_ui(step > 0, |ui| {
                if theme::bevel_button(ui, "< Indietro", 100.0).clicked() {
                    step -= 1;
                    error = None;
                }
            });
            if step < AccountWizardForm::STEPS.len() - 1 {
                if theme::bevel_button(ui, "Avanti >", 100.0).clicked() {
                    let valid = match step {
                        2 => {
                            if form.name.trim().is_empty() {
                                error = Some("Il nome del conto è obbligatorio.".into());
                                false
                            } else if !form.purchase.trim().is_empty()
                                && parse_date(form.purchase.trim()).is_none()
                            {
                                error = Some("Data di acquisto non valida: usare GG/MM/AAAA.".into());
                                false
                            } else {
                                true
                            }
                        }
                        4 => {
                            if !form.opening.trim().is_empty()
                                && parse_amount(&form.opening).is_none()
                            {
                                error = Some("Saldo iniziale non valido.".into());
                                false
                            } else {
                                true
                            }
                        }
                        _ => true,
                    };
                    if valid {
                        step += 1;
                        error = None;
                    }
                }
            } else if theme::bevel_button(ui, "Fine", 100.0).clicked() {
                if form.name.trim().is_empty() {
                    error = Some("Il nome del conto è obbligatorio.".into());
                } else if !form.purchase.trim().is_empty()
                    && parse_date(form.purchase.trim()).is_none()
                {
                    error = Some("Data di acquisto non valida: usare GG/MM/AAAA.".into());
                } else if !form.opening.trim().is_empty()
                    && parse_amount(&form.opening).is_none()
                {
                    error = Some("Saldo iniziale non valido.".into());
                } else {
                    save = true;
                }
            }
            ui.add_space(8.0);
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    form.step = step;
    if save {
        let mut account = form.account();
        match app.db.save_account(&mut account) {
            Ok(id) => {
                app.selected_account = Some(id);
                app.reload();
                app.notify(format!("Conto '{}' creato.", account.name));
                return false;
            }
            Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
        }
    }
    open
}

fn show_category(ctx: &egui::Context, app: &mut MoneyApp, form: &mut CategoryForm) -> bool {
    let mut open = true;
    let mut save = false;
    window(if form.id == 0 { "Nuova categoria" } else { "Modifica categoria" }, 430.0).show(ctx, |ui| {
        ui.set_width(410.0);
        egui::Grid::new("cat_grid").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            row_label(ui, "Nome");
            ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(260.0));
            ui.end_row();
            row_label(ui, "Tipo");
            egui::ComboBox::from_id_salt("cat_kind")
                .selected_text(CategoryKind::ALL[form.kind.min(2)].label())
                .width(180.0)
                .show_ui(ui, |ui| {
                    for (i, k) in CategoryKind::ALL.iter().enumerate() {
                        ui.selectable_value(&mut form.kind, i, k.label());
                    }
                });
            ui.end_row();
            row_label(ui, "Categoria padre");
            egui::ComboBox::from_id_salt("cat_parent")
                .selected_text(
                    form.parent_id
                        .map(|id| app.category_name(Some(id)))
                        .unwrap_or_else(|| "(nessuna)".into()),
                )
                .width(260.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut form.parent_id, None, "(nessuna)");
                    for c in &app.categories {
                        if c.id != form.id {
                            ui.selectable_value(&mut form.parent_id, Some(c.id), c.name.clone());
                        }
                    }
                });
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        if form.name.trim().is_empty() {
            app.notify("Il nome della categoria è obbligatorio.");
        } else {
            let mut cat = Category::new(
                form.name.trim(),
                CategoryKind::ALL[form.kind.min(2)],
                form.parent_id,
            );
            cat.id = form.id;
            match app.db.save_category(&mut cat) {
                Ok(_) => {
                    app.reload();
                    app.notify("Categoria salvata.");
                    return false;
                }
                Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
            }
        }
    }
    open
}

fn show_holding(ctx: &egui::Context, app: &mut MoneyApp, form: &mut HoldingForm) -> bool {
    let mut open = true;
    let mut save = false;
    window(if form.id == 0 { "Nuova posizione" } else { "Modifica posizione" }, 460.0).show(ctx, |ui| {
        ui.set_width(440.0);
        egui::Grid::new("hold_grid").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            row_label(ui, "Conto investimenti");
            egui::ComboBox::from_id_salt("hold_account")
                .selected_text(app.account_name(form.account_id))
                .width(280.0)
                .show_ui(ui, |ui| {
                    for a in app.accounts.clone() {
                        ui.selectable_value(&mut form.account_id, a.id, a.name);
                    }
                });
            ui.end_row();

            row_label(ui, "Simbolo");
            ui.add(egui::TextEdit::singleline(&mut form.symbol).desired_width(120.0));
            ui.end_row();

            row_label(ui, "Nome del titolo");
            ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(280.0));
            ui.end_row();

            row_label(ui, "Quote");
            ui.add(egui::TextEdit::singleline(&mut form.shares).desired_width(120.0));
            ui.end_row();

            row_label(ui, "Prezzo unitario");
            ui.add(egui::TextEdit::singleline(&mut form.price).desired_width(140.0));
            ui.end_row();

            row_label(ui, "Data di acquisto");
            ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        let shares = parse_decimal(&form.shares).unwrap_or(0.0);
        let price = parse_amount(&form.price).unwrap_or(Money::ZERO);
        if form.symbol.trim().is_empty() || shares <= 0.0 {
            app.notify("Inserire simbolo e quote maggiori di zero.");
        } else {
            let symbol = form.symbol.trim().to_uppercase();
            let sec = app
                .securities
                .iter()
                .find(|s| s.symbol.eq_ignore_ascii_case(&symbol));
            let security_id = match sec {
                Some(s) => s.id,
                None => {
                    let mut s = Security {
                        id: 0,
                        symbol,
                        name: if form.name.trim().is_empty() {
                            "Nuovo titolo".into()
                        } else {
                            form.name.trim().to_string()
                        },
                        kind: "titolo".into(),
                        price: Price::from_money(price),
                        prev_close: Price::ZERO,
                        prev_year_close: Price::ZERO,
                    };
                    app.db.save_security(&mut s).unwrap_or(0)
                }
            };
            let mut holding = Holding {
                id: form.id,
                account_id: form.account_id,
                security_id,
                shares,
                cost_basis: price.mul_f64(shares),
                date: parse_date(&form.date).unwrap_or_else(today),
            };
            match app.db.save_holding(&mut holding) {
                Ok(_) => {
                    app.reload();
                    app.notify("Posizione salvata.");
                    return false;
                }
                Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
            }
        }
    }
    open
}

fn show_budget(ctx: &egui::Context, app: &mut MoneyApp, form: &mut BudgetForm) -> bool {
    let mut open = true;
    let mut save = false;
    window("Imposta budget", 473.0).show(ctx, |ui| {
        ui.set_width(410.0);
        egui::Grid::new("budget_grid").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            row_label(ui, "Categoria");
            egui::ComboBox::from_id_salt("budget_cat")
                .selected_text(app.category_name(form.category_id))
                .width(270.0)
                .show_ui(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                        for c in &app.categories {
                            ui.selectable_value(
                                &mut form.category_id,
                                Some(c.id),
                                format!("{}  ·  {}", c.name, c.kind.label()),
                            );
                        }
                    });
                });
            ui.end_row();
            row_label(ui, "Mese");
            ui.add(egui::TextEdit::singleline(&mut form.month).desired_width(90.0));
            ui.end_row();
            row_label(ui, "Importo mensile");
            ui.add(egui::TextEdit::singleline(&mut form.amount).desired_width(140.0));
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        if let Some(cat) = form.category_id {
            let amount = parse_amount(&form.amount).unwrap_or(Money::ZERO);
            match app.db.set_budget(cat, &form.month, amount) {
                Ok(()) => {
                    app.month = form.month.clone();
                    app.reload();
                    app.notify("Budget aggiornato.");
                    return false;
                }
                Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
            }
        } else {
            app.notify("Scegliere una categoria.");
        }
    }
    open
}

fn show_scheduled(ctx: &egui::Context, app: &mut MoneyApp, form: &mut ScheduledForm) -> bool {
    let mut open = true;
    let mut save = false;
    window(
        if form.id == 0 { "Nuova scadenza" } else { "Modifica scadenza" },
        460.0,
    )
    .show(ctx, |ui| {
        ui.set_width(440.0);
        egui::Grid::new("scheduled_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Conto");
                egui::ComboBox::from_id_salt("sched_account")
                    .selected_text(app.account_name(form.account_id))
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for a in &app.accounts {
                            ui.selectable_value(&mut form.account_id, a.id, &a.name);
                        }
                    });
                ui.end_row();
                row_label(ui, "Data scadenza");
                ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
                ui.end_row();
                row_label(ui, "Descrizione / beneficiario");
                ui.add(egui::TextEdit::singleline(&mut form.payee).desired_width(300.0));
                ui.end_row();
                row_label(ui, "Importo (negativo = uscita)");
                ui.add(egui::TextEdit::singleline(&mut form.amount).desired_width(150.0));
                ui.end_row();
                row_label(ui, "Categoria");
                egui::ComboBox::from_id_salt("sched_cat")
                    .selected_text(app.category_name(form.category_id))
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut form.category_id, None, "—");
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            for c in &app.categories {
                                ui.selectable_value(
                                    &mut form.category_id,
                                    Some(c.id),
                                    format!("{}  ·  {}", c.name, c.kind.label()),
                                );
                            }
                        });
                    });
                ui.end_row();
                row_label(ui, "Ricorrenza");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("sched_rec")
                        .selected_text(ScheduledForm::RECURRENCES[form.recurrence.min(4)].1)
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            for (i, (_, label, _)) in
                                ScheduledForm::RECURRENCES.iter().enumerate()
                            {
                                ui.selectable_value(&mut form.recurrence, i, *label);
                            }
                        });
                    if form.recurrence > 0 {
                        ui.label(RichText::new("ogni").size(11.0).color(MUTED));
                        ui.add(
                            egui::DragValue::new(&mut form.every)
                                .range(1..=60)
                                .speed(0.1),
                        );
                        ui.label(
                            RichText::new(ScheduledForm::RECURRENCES[form.recurrence.min(4)].2)
                                .size(11.0)
                                .color(MUTED),
                        );
                    }
                });
                ui.end_row();
                if form.recurrence > 0 {
                    row_label(ui, "Numero rate");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut form.remaining)
                                .desired_width(80.0)
                                .hint_text("senza fine"),
                        );
                        ui.label(
                            RichText::new("vuoto = serie senza fine")
                                .size(10.5)
                                .color(MUTED),
                        );
                    });
                    ui.end_row();
                }
                row_label(ui, "Avviso");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut form.notice).range(0..=90).speed(0.2));
                    ui.label(RichText::new("giorni prima della scadenza").size(11.0).color(MUTED));
                });
                ui.end_row();
                row_label(ui, "Pagamento automatico");
                ui.checkbox(
                    &mut form.auto,
                    RichText::new("registra da solo alla scadenza").size(11.0),
                );
                ui.end_row();
                row_label(ui, "Memo");
                ui.add(egui::TextEdit::singleline(&mut form.memo).desired_width(300.0));
                ui.end_row();
            });
        ui.add_space(4.0);
        if form.splits.is_empty() {
            if theme::bevel_button(ui, "Fraziona su più categorie...", 200.0).clicked() {
                let total = parse_amount(&form.amount).unwrap_or(Money::ZERO);
                let half = Money::from_cents(total.cents() / 2);
                form.splits.push(SplitDraft {
                    category_id: form.category_id,
                    amount: format!("{:.2}", half.units()).replace('.', ","),
                    memo: String::new(),
                });
                form.splits.push(SplitDraft {
                    category_id: None,
                    amount: format!("{:.2}", (total - half).units()).replace('.', ","),
                    memo: String::new(),
                });
            }
        } else {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Frazionamento")
                        .size(11.5)
                        .strong()
                        .color(NAVY),
                );
                ui.add_space(8.0);
                if theme::bevel_button(ui, "Rimuovi frazionamento", 160.0).clicked() {
                    form.splits.clear();
                }
            });
            ui.add_space(2.0);
            let mut remove = None;
            for (index, line) in form.splits.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(200.0, 22.0),
                        egui::Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.menu_button(app.category_name(line.category_id), |ui| {
                                if ui.button("(nessuna)").clicked() {
                                    line.category_id = None;
                                    ui.close_menu();
                                }
                                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                    for c in &app.categories {
                                        if ui
                                            .selectable_label(
                                                line.category_id == Some(c.id),
                                                format!("{}  ·  {}", c.name, c.kind.label()),
                                            )
                                            .clicked()
                                        {
                                            line.category_id = Some(c.id);
                                            ui.close_menu();
                                        }
                                    }
                                });
                            });
                        },
                    );
                    ui.add(egui::TextEdit::singleline(&mut line.amount).desired_width(110.0));
                    ui.add(egui::TextEdit::singleline(&mut line.memo).desired_width(150.0));
                    if ui.small_button("Rimuovi").clicked() {
                        remove = Some(index);
                    }
                });
            }
            if let Some(index) = remove {
                form.splits.remove(index);
            }
            if theme::bevel_button(ui, "Aggiungi riga", 110.0).clicked() {
                form.splits.push(SplitDraft {
                    category_id: None,
                    amount: String::new(),
                    memo: String::new(),
                });
            }
            let assigned: Money = form
                .splits
                .iter()
                .filter_map(|l| parse_amount(&l.amount))
                .sum();
            let total = parse_amount(&form.amount).unwrap_or(Money::ZERO);
            let difference = total - assigned;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Assegnato {} di {}",
                        app.fmt(assigned),
                        app.fmt(total)
                    ))
                    .size(10.5)
                    .color(MUTED),
                );
                ui.add_space(10.0);
                if difference.is_zero() {
                    ui.label(RichText::new("Bilanciato").size(10.5).strong().color(GREEN));
                } else {
                    ui.label(
                        RichText::new(format!("Differenza {}", app.fmt(difference)))
                            .size(10.5)
                            .strong()
                            .color(RED),
                    );
                }
            });
        }
        ui.add_space(6.0);
        let preview = form.preview(4);
        if preview.len() > 1 {
            ui.label(RichText::new("Prossime scadenze").size(11.0).strong().color(NAVY));
            ui.horizontal_wrapped(|ui| {
                for (i, d) in preview.iter().enumerate() {
                    if i > 0 {
                        ui.label(RichText::new("·").size(11.0).color(MUTED));
                    }
                    ui.label(
                        RichText::new(d.format("%d/%m/%Y").to_string())
                            .size(11.0)
                            .color(TEXT),
                    );
                }
            });
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        let Some(date) = parse_date(&form.date) else {
            app.notify("Data non valida: usare GG/MM/AAAA.");
            return true;
        };
        let Some(amount) = parse_amount(&form.amount) else {
            app.notify("Importo non valido.");
            return true;
        };
        if form.payee.trim().is_empty() {
            app.notify("Inserire una descrizione per la scadenza.");
            return true;
        }
        // Con il frazionamento la categoria sta nelle righe e la somma deve
        // coincidere con l'importo della scadenza, altrimenti il registro
        // conterrebbe un totale diverso dai suoi dettagli.
        let mut splits: Vec<ScheduledSplit> = Vec::new();
        if !form.splits.is_empty() {
            let mut invalid = false;
            for line in &form.splits {
                match parse_amount(&line.amount) {
                    Some(value) => splits.push(ScheduledSplit {
                        id: 0,
                        scheduled_id: form.id,
                        category_id: line.category_id,
                        amount: value,
                        memo: line.memo.clone(),
                    }),
                    None => invalid = true,
                }
            }
            if invalid {
                app.notify("Importo non valido in una riga del frazionamento.");
                return true;
            }
            if splits.len() < 2 {
                app.notify("Un frazionamento richiede almeno due righe.");
                return true;
            }
            let assigned: Money = splits.iter().map(|line| line.amount).sum();
            if assigned != amount {
                app.notify("La somma delle righe deve essere uguale all'importo della scadenza.");
                return true;
            }
        }
        let mut s = Scheduled {
            id: form.id,
            account_id: form.account_id,
            due_date: date,
            amount,
            payee: form.payee.clone(),
            category_id: if splits.is_empty() { form.category_id } else { None },
            recurrence: form.kind().to_string(),
            every: form.every.max(1),
            anchor_day: match form.original_date {
                Some(old) if old == date => form.anchor_day.max(1),
                _ => date.day(),
            },
            remaining: form
                .remaining
                .trim()
                .parse::<u32>()
                .ok()
                .map(|n| n.max(1)),
            auto: form.auto,
            notice: form.notice,
            memo: form.memo.clone(),
            splits,
        };
        match app.db.save_scheduled(&mut s) {
            Ok(_) => {
                app.reload();
                app.notify("Scadenza salvata.");
                return false;
            }
            Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
        }
    }
    open
}

fn show_loan_setup(ctx: &egui::Context, app: &mut MoneyApp, form: &mut LoanSetupForm) -> bool {
    let mut open = true;
    let mut save = false;
    window("Condizioni del prestito", 393.0).show(ctx, |ui| {
        ui.set_width(420.0);
        egui::Grid::new("loan_setup_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Conto prestito");
                ui.label(RichText::new(app.account_name(form.account_id)).strong());
                ui.end_row();
                row_label(ui, "Capitale finanziato");
                ui.add(egui::TextEdit::singleline(&mut form.principal).desired_width(150.0));
                ui.end_row();
                row_label(ui, "Tasso annuo %");
                ui.add(egui::TextEdit::singleline(&mut form.rate).desired_width(90.0));
                ui.end_row();
                row_label(ui, "Numero rate (mesi)");
                ui.add(egui::TextEdit::singleline(&mut form.months).desired_width(90.0));
                ui.end_row();
                row_label(ui, "Metodo");
                egui::ComboBox::from_id_salt("loan_setup_method")
                    .selected_text(LoanMethod::ALL[form.method.min(2)].label())
                    .width(250.0)
                    .show_ui(ui, |ui| {
                        for (i, m) in LoanMethod::ALL.iter().enumerate() {
                            ui.selectable_value(&mut form.method, i, m.label());
                        }
                    });
                ui.end_row();
                row_label(ui, "Data prima rata");
                ui.add(egui::TextEdit::singleline(&mut form.start).desired_width(110.0));
                ui.end_row();
                row_label(ui, "Rata extra");
                ui.add(egui::TextEdit::singleline(&mut form.extra).desired_width(120.0));
                ui.end_row();
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Il saldo iniziale del conto diventa pari a -capitale; ogni rata registrata \
                 aumenta il saldo verso zero. La configurazione sostituisce il piano rate.",
            )
            .size(10.0)
            .color(theme::MUTED),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        let Some(principal) = parse_amount(&form.principal) else {
            app.notify("Capitale non valido.");
            return true;
        };
        let Some(rate) = parse_decimal(&form.rate) else {
            app.notify("Tasso non valido.");
            return true;
        };
        let Some(start) = parse_date(&form.start) else {
            app.notify("Data non valida: usare GG/MM/AAAA.");
            return true;
        };
        let months: u32 = form.months.trim().parse().unwrap_or(0);
        if months == 0 || principal.cents() <= 0 {
            app.notify("Capitale e numero rate devono essere maggiori di zero.");
            return true;
        }
        let extra = parse_amount(&form.extra).unwrap_or(Money::ZERO);
        match app.setup_loan(
            form.account_id,
            principal,
            rate,
            months,
            LoanMethod::ALL[form.method.min(2)],
            start,
            extra,
            Money::ZERO,
        ) {
            Ok(()) => {
                app.notify("Prestito configurato e piano rate generato.");
                return false;
            }
            Err(err) => app.notify(format!("Configurazione non riuscita: {err}")),
        }
    }
    open
}

fn show_loan_adjust(ctx: &egui::Context, app: &mut MoneyApp, form: &mut LoanAdjustForm) -> bool {
    let mut open = true;
    let mut apply = false;
    let kind = form.kind.min(2);
    let (title, hint) = LoanAdjustForm::KINDS[kind];
    let number: usize = form.number.trim().parse().unwrap_or(0);
    let row = number
        .checked_sub(1)
        .and_then(|i| app.loan.schedule.get(i))
        .cloned();

    window(title, 430.0).show(ctx, |ui| {
        ui.set_width(410.0);
        if let Some(row) = &row {
            ui.label(
                RichText::new(format!(
                    "Rata {} del {} — rata {}, interessi {}, capitale {}, residuo {}",
                    row.number,
                    row.date.format("%d/%m/%Y"),
                    app.fmt(row.payment),
                    app.fmt(row.interest),
                    app.fmt(row.principal),
                    app.fmt(row.balance)
                ))
                .size(10.5)
                .color(theme::MUTED),
            );
            ui.add_space(6.0);
        }
        egui::Grid::new("loan_adjust_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Numero rata");
                ui.add(egui::TextEdit::singleline(&mut form.number).desired_width(80.0));
                ui.end_row();
                row_label(ui, hint);
                ui.add(egui::TextEdit::singleline(&mut form.value).desired_width(150.0));
                ui.end_row();
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "La rettifica ricalcola le rate successive mantenendo la chiusura a saldo zero. \
                 Il piano modificato è una simulazione e non altera il conto.",
            )
            .size(10.0)
            .color(theme::MUTED),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Applica", 92.0).clicked() {
                apply = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if apply {
        let Some(index) = number.checked_sub(1) else {
            app.notify("Numero rata non valido.");
            return true;
        };
        if index >= app.loan.schedule.len() {
            app.notify(format!(
                "La rata {} non esiste: il piano ha {} rate.",
                number,
                app.loan.schedule.len()
            ));
            return true;
        }
        let Some(value) = parse_amount(&form.value) else {
            app.notify("Importo non valido.");
            return true;
        };
        let rate = parse_decimal(&app.loan.rate).unwrap_or(0.0);
        match kind {
            0 => loans::adjust_payment_reflow(&mut app.loan.schedule, index, value, rate),
            1 => loans::adjust_interest(&mut app.loan.schedule, index, value),
            _ => loans::adjust_balance(&mut app.loan.schedule, index, value, rate),
        }
        if let Some(account_id) = form.account_id {
            if let Err(err) = app.db.save_loan_plan(account_id, &app.loan.schedule) {
                app.notify(format!("Salvataggio del piano non riuscito: {err}"));
                return true;
            }
        }
        app.notify(format!("{} applicata alla rata {}.", title, number));
        return false;
    }
    open
}

fn show_reconcile(ctx: &egui::Context, app: &mut MoneyApp, form: &mut ReconcileForm) -> bool {
    let mut open = true;
    let mut apply = false;
    let mut adjust = false;
    let account = app
        .accounts
        .iter()
        .find(|a| a.id == form.account_id)
        .cloned();
    let views = app
        .db
        .transactions(&TxFilter {
            account_id: Some(form.account_id),
            ..Default::default()
        })
        .unwrap_or_default();
    let cleared_balance: Money = account
        .as_ref()
        .map(|a| a.opening_balance)
        .unwrap_or_default()
        + views
            .iter()
            .filter(|v| v.tx.cleared)
            .map(|v| v.tx.amount)
            .sum::<Money>();
    let account_balance = app.db.balance(form.account_id).unwrap_or_default();
    let statement = parse_amount(&form.statement_balance);
    let difference = statement.map(|s| s - cleared_balance);

    window("Riconcilia conto", 408.0).show(ctx, |ui| {
        ui.set_width(600.0);
        egui::Grid::new("reconcile_head")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Conto");
                egui::ComboBox::from_id_salt("recon_account")
                    .selected_text(
                        account
                            .as_ref()
                            .map(|a| a.name.clone())
                            .unwrap_or_default(),
                    )
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for a in &app.accounts {
                            ui.selectable_value(&mut form.account_id, a.id, &a.name);
                        }
                    });
                ui.end_row();
                row_label(ui, "Saldo estratto conto");
                ui.add(
                    egui::TextEdit::singleline(&mut form.statement_balance)
                        .desired_width(150.0)
                        .hint_text("es. 1.500.000"),
                );
                ui.end_row();
                row_label(ui, "Data estratto conto");
                ui.add(egui::TextEdit::singleline(&mut form.statement_date).desired_width(110.0));
                ui.end_row();
            });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 16.0) / 3.0;
            ui.allocate_ui(egui::vec2(w, 58.0), |ui| {
                theme::stat_card(ui, "Saldo conto", &app.fmt(account_balance), "tutte le operazioni", theme::TEXT);
            });
            ui.allocate_ui(egui::vec2(w, 58.0), |ui| {
                theme::stat_card(ui, "Saldo riconciliato", &app.fmt(cleared_balance), "solo operazioni R", theme::NAVY);
            });
            ui.allocate_ui(egui::vec2(w, 58.0), |ui| {
                let (value, color) = match difference {
                    Some(d) if d.is_zero() => (app.fmt(d), theme::GREEN),
                    Some(d) => (app.fmt(d), theme::RED),
                    None => ("—".into(), theme::MUTED),
                };
                theme::stat_card(ui, "Differenza", &value, "estratto − riconciliato", color);
            });
        });

        if let Some(d) = difference {
            if !d.is_zero() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Se la differenza viene da commissioni o interessi non registrati, \
                         «Rettifica saldo...» la scrive come operazione spuntata alla data \
                         dell'estratto e chiude il conto a zero.",
                    )
                    .size(10.5)
                    .color(theme::MUTED),
                );
            }
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new("Selezionare le operazioni presenti nell'estratto conto.")
                .size(11.5)
                .color(theme::MUTED),
        );
        ui.add_space(4.0);
        egui::Frame::NONE
            .fill(theme::PANEL)
            .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    egui::Grid::new("recon_rows")
                        .num_columns(5)
                        .spacing([8.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for h in ["", "Data", "Descrizione", "Importo", "Stato"] {
                                ui.label(RichText::new(h).size(10.5).strong().color(theme::MUTED));
                            }
                            ui.end_row();
                            let mut visible = 0;
                            for v in &views {
                                if v.tx.cleared {
                                    continue;
                                }
                                visible += 1;
                                let mut checked = form.selected.contains(&v.tx.id);
                                if ui.checkbox(&mut checked, "").changed() {
                                    if checked {
                                        form.selected.push(v.tx.id);
                                    } else {
                                        form.selected.retain(|id| *id != v.tx.id);
                                    }
                                }
                                ui.label(
                                    RichText::new(v.tx.date.format("%d/%m/%Y").to_string())
                                        .size(11.0),
                                );
                                ui.label(RichText::new(&v.tx.payee).size(11.0));
                                right_label_amount(ui, &app.fmt(v.tx.amount), v.tx.amount);
                                ui.label(
                                    RichText::new(if v.tx.cleared { "R" } else { "aperta" })
                                        .size(10.5)
                                        .color(theme::MUTED),
                                );
                                ui.end_row();
                            }
                            if visible == 0 {
                                ui.label("");
                                ui.label(
                                    RichText::new("Tutte le operazioni sono già riconciliate.")
                                        .size(11.0)
                                        .color(theme::MUTED),
                                );
                                ui.label("");
                                ui.label("");
                                ui.label("");
                                ui.end_row();
                            }
                        });
                });
            });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if theme::bevel_button(ui, "Seleziona tutte", 110.0).clicked() {
                form.selected = views
                    .iter()
                    .filter(|v| !v.tx.cleared)
                    .map(|v| v.tx.id)
                    .collect();
            }
            if theme::bevel_button(ui, "Deseleziona", 92.0).clicked() {
                form.selected.clear();
            }
            if theme::bevel_button(ui, "Proposta automatica", 140.0).clicked() {
                match (
                    parse_date(&form.statement_date),
                    parse_amount(&form.statement_balance),
                ) {
                    (Some(date), Some(statement)) => {
                        let ids = crate::engine::reconcile::propose(
                            &app.db,
                            form.account_id,
                            statement,
                            date,
                        );
                        let count = ids.len();
                        form.selected = ids;
                        app.notify(if count == 0 {
                            "Nessuna combinazione esatta trovata: selezionare a mano.".to_string()
                        } else {
                            format!("Proposta automatica: {count} operazioni selezionate.")
                        });
                    }
                    _ => app.notify("Inserire saldo e data dell'estratto conto."),
                }
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if let Some(d) = difference {
                if !d.is_zero()
                    && theme::bevel_button(ui, "Rettifica saldo...", 132.0)
                        .on_hover_text(
                            "Registra la differenza come operazione spuntata alla data \
                             dell'estratto conto (commissioni, interessi).",
                        )
                        .clicked()
                {
                    adjust = true;
                }
            }
            if theme::bevel_button(ui, "Riconcilia", 96.0).clicked() {
                apply = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if apply || adjust {
        let Some(date) = parse_date(&form.statement_date) else {
            app.notify("Data estratto conto non valida: usare GG/MM/AAAA.");
            return true;
        };
        let Some(statement) = parse_amount(&form.statement_balance) else {
            app.notify("Inserire il saldo dell'estratto conto.");
            return true;
        };
        let selected = form.selected.len();
        match app.reconcile(form.account_id, date, statement, &form.selected) {
            Ok(difference) => {
                if adjust && !difference.is_zero() {
                    match app.adjust_reconciliation(form.account_id, date, difference) {
                        Ok(_) => {
                            let adjusted = app.fmt(difference);
                            app.notify(format!(
                                "Riconciliate {selected} operazioni e rettificati {adjusted}: \
                                 il conto ora quadra con l'estratto."
                            ));
                        }
                        Err(err) => app.notify(format!("Rettifica non riuscita: {err}")),
                    }
                } else {
                    app.notify(format!(
                        "Riconciliate {selected} operazioni. Differenza residua: {}.",
                        app.fmt(difference)
                    ));
                }
                return false;
            }
            Err(err) => app.notify(format!("Riconciliazione non riuscita: {err}")),
        }
    }
    open
}

fn right_label_amount(ui: &mut egui::Ui, text: &str, amount: Money) {
    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
        ui.label(
            RichText::new(text)
                .size(11.0)
                .color(if amount.cents() >= 0 { theme::GREEN } else { theme::RED }),
        );
    });
}

fn show_new_loan(ctx: &egui::Context, app: &mut MoneyApp, form: &mut NewLoanForm) -> bool {
    let mut open = true;
    let mut save = false;
    window("Nuovo prestito", 411.0).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.label(
            RichText::new(
                "Il procedimento guidato crea il conto di tipo Prestito, il piano rate e il saldo iniziale.",
            )
            .size(11.0)
            .color(theme::MUTED),
        );
        ui.add_space(6.0);
        egui::Grid::new("new_loan_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Nome del conto");
                ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(280.0));
                ui.end_row();
                row_label(ui, "Capitale finanziato");
                ui.add(egui::TextEdit::singleline(&mut form.principal).desired_width(140.0));
                ui.end_row();
                row_label(ui, "Tasso annuo %");
                ui.add(egui::TextEdit::singleline(&mut form.rate).desired_width(80.0));
                ui.end_row();
                row_label(ui, "Numero rate (mesi)");
                ui.add(egui::TextEdit::singleline(&mut form.months).desired_width(80.0));
                ui.end_row();
                row_label(ui, "Metodo di ammortamento");
                egui::ComboBox::from_id_salt("new_loan_method")
                    .selected_text(LoanMethod::ALL[form.method.min(2)].label())
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        for (i, method) in LoanMethod::ALL.iter().enumerate() {
                            ui.selectable_value(&mut form.method, i, method.label());
                        }
                    });
                ui.end_row();
                row_label(ui, "Data di inizio");
                ui.add(egui::TextEdit::singleline(&mut form.start).desired_width(110.0));
                ui.end_row();
                row_label(ui, "Rata extra (estinzione anticipata)");
                ui.add(egui::TextEdit::singleline(&mut form.extra).desired_width(120.0));
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Crea prestito", 118.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        if form.name.trim().is_empty() {
            app.notify("Inserire un nome per il conto prestito.");
            return true;
        }
        let Some(principal) = parse_amount(&form.principal) else {
            app.notify("Capitale non valido.");
            return true;
        };
        if principal.cents() <= 0 {
            app.notify("Il capitale deve essere maggiore di zero.");
            return true;
        }
        let rate = parse_decimal(&form.rate).unwrap_or(0.0);
        if !(0.0..=100.0).contains(&rate) {
            app.notify("Tasso non valido: usare un valore tra 0 e 100.");
            return true;
        }
        let months: u32 = form.months.trim().parse().unwrap_or(0);
        if months == 0 {
            app.notify("Il numero di rate deve essere maggiore di zero.");
            return true;
        }
        let Some(start) = parse_date(&form.start) else {
            app.notify("Data di inizio non valida.");
            return true;
        };
        let mut account = Account::new(form.name.trim(), AccountKind::Loan);
        let account_id = match app.db.save_account(&mut account) {
            Ok(id) => id,
            Err(err) => {
                app.notify(format!("Creazione del conto non riuscita: {err}"));
                return true;
            }
        };
        let method = LoanMethod::ALL[form.method.min(2)];
        let extra = parse_amount(&form.extra).unwrap_or(Money::ZERO).abs();
        match app.setup_loan(account_id, principal, rate, months, method, start, extra, Money::ZERO) {
            Ok(()) => {
                app.page = super::app::Page::Loans;
                app.notify(format!("Prestito '{}' creato con {months} rate.", form.name.trim()));
                return false;
            }
            Err(err) => app.notify(format!("Creazione del prestito non riuscita: {err}")),
        }
    }
    open
}

fn show_invest(ctx: &egui::Context, app: &mut MoneyApp, form: &mut InvestForm) -> bool {
    let mut open = true;
    let mut save = false;
    let accounts: Vec<Account> = app.accounts.clone();
    let securities: Vec<Security> = app.securities.clone();
    window("Movimento di investimento", 480.0).show(ctx, |ui| {
        ui.set_width(460.0);
        egui::Grid::new("invest_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Tipo di movimento");
                egui::ComboBox::from_id_salt("invest_kind")
                    .selected_text(InvestKind::ALL[form.kind.min(InvestKind::ALL.len() - 1)].label())
                    .width(240.0)
                    .show_ui(ui, |ui| {
                        for (i, kind) in InvestKind::ALL.iter().enumerate() {
                            ui.selectable_value(&mut form.kind, i, kind.label());
                        }
                    });
                ui.end_row();
                row_label(ui, "Conto investimenti");
                egui::ComboBox::from_id_salt("invest_account")
                    .selected_text(app.account_name(form.account_id))
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for a in accounts.iter().filter(|a| a.kind == AccountKind::Investment) {
                            ui.selectable_value(&mut form.account_id, a.id, &a.name);
                        }
                        for a in accounts.iter().filter(|a| a.kind != AccountKind::Investment) {
                            ui.selectable_value(&mut form.account_id, a.id, &a.name);
                        }
                    });
                ui.end_row();
                row_label(ui, "Titolo");
                egui::ComboBox::from_id_salt("invest_security")
                    .selected_text(
                        form.security_id
                            .and_then(|id| securities.iter().find(|s| s.id == id))
                            .map(|s| format!("{}  ·  {}", s.symbol, s.name))
                            .unwrap_or_else(|| "—".into()),
                    )
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        for s in &securities {
                            ui.selectable_value(
                                &mut form.security_id,
                                Some(s.id),
                                format!("{}  ·  {}", s.symbol, s.name),
                            );
                        }
                    });
                ui.end_row();
                row_label(ui, "Data");
                ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
                ui.end_row();
                let split = InvestKind::ALL[form.kind.min(InvestKind::ALL.len() - 1)] == InvestKind::Split;
                let adjust = InvestKind::ALL[form.kind.min(InvestKind::ALL.len() - 1)] == InvestKind::Adjust;
                if split {
                    row_label(ui, "Rapporto (2 = 2:1, 0,5 = 1:2)");
                    ui.add(egui::TextEdit::singleline(&mut form.shares).desired_width(110.0));
                    ui.end_row();
                } else if adjust {
                    row_label(ui, "Variazione quote (+/−)");
                    ui.add(egui::TextEdit::singleline(&mut form.shares).desired_width(110.0));
                    ui.end_row();
                    row_label(ui, "Variazione costo (+/−)");
                    ui.add(egui::TextEdit::singleline(&mut form.price).desired_width(130.0));
                    ui.end_row();
                } else {
                    row_label(ui, "Quote");
                    ui.add(egui::TextEdit::singleline(&mut form.shares).desired_width(130.0));
                    ui.end_row();
                    row_label(ui, "Prezzo unitario");
                    ui.add(egui::TextEdit::singleline(&mut form.price).desired_width(140.0));
                    ui.end_row();
                    row_label(ui, "Commissioni");
                    ui.add(egui::TextEdit::singleline(&mut form.fee).desired_width(120.0));
                    ui.end_row();
                }
                row_label(ui, "Memo");
                ui.add(egui::TextEdit::singleline(&mut form.memo).desired_width(300.0));
                ui.end_row();
            });

        ui.add_space(6.0);
        let kind = InvestKind::ALL[form.kind.min(InvestKind::ALL.len() - 1)];
        if kind == InvestKind::Adjust {
            ui.label(
                RichText::new(
                    "La rettifica corregge quote e costo di carico senza muovere denaro dal conto né generare plusvalenze.",
                )
                .size(11.0)
                .color(theme::MUTED),
            );
        } else if kind != InvestKind::Split {
            let shares = parse_decimal(&form.shares).unwrap_or(0.0);
            let price = parse_price(&form.price).unwrap_or(Price::ZERO);
            let fee = parse_amount(&form.fee).unwrap_or(Money::ZERO);
            let amount = match kind {
                InvestKind::Sell | InvestKind::RemoveShares => price.value(shares) - fee.abs(),
                _ => -(price.value(shares) + fee.abs()),
            };
            ui.label(
                RichText::new(format!(
                    "Importo del movimento: {} (registrato anche nel conto)",
                    app.fmt(amount)
                ))
                .size(11.0)
                .color(theme::MUTED),
            );
        } else {
            ui.label(
                RichText::new(
                    "Il frazionamento moltiplica le quote di tutti i lotti senza cambiare il costo di carico.",
                )
                .size(11.0)
                .color(theme::MUTED),
            );
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Registra", 100.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        let Some(security_id) = form.security_id else {
            app.notify("Selezionare un titolo (o crearne uno nuovo).");
            return true;
        };
        let Some(date) = parse_date(&form.date) else {
            app.notify("Data non valida: usare GG/MM/AAAA.");
            return true;
        };
        let shares = parse_decimal(&form.shares).unwrap_or(0.0);
        let kind = InvestKind::ALL[form.kind.min(InvestKind::ALL.len() - 1)];
        if kind == InvestKind::Adjust {
            let cost = parse_amount(&form.price).unwrap_or(Money::ZERO);
            if shares.abs() < 1e-9 && cost.is_zero() {
                app.notify("Indicare una variazione di quote o di costo.");
                return true;
            }
            let mut tx = InvestmentTx::new(form.account_id, security_id, date, kind);
            tx.shares = shares;
            tx.amount = cost;
            tx.memo = form.memo.clone();
            match app.save_investment(tx) {
                Ok(_) => {
                    app.notify("Rettifica della posizione registrata.");
                    return false;
                }
                Err(err) => app.notify(format!("Rettifica non riuscita: {err}")),
            }
            return open;
        }
        if shares <= 0.0 {
            app.notify("Quote (o rapporto di frazionamento) maggiori di zero.");
            return true;
        }
        let mut tx = InvestmentTx::new(form.account_id, security_id, date, kind);
        tx.shares = shares;
        if kind != InvestKind::Split {
            tx.price = parse_price(&form.price).unwrap_or(Price::ZERO);
            tx.fee = parse_amount(&form.fee).unwrap_or(Money::ZERO);
        }
        tx.memo = form.memo.clone();
        match app.save_investment(tx) {
            Ok(_) => {
                app.notify("Movimento di investimento registrato.");
                return false;
            }
            Err(err) => app.notify(format!("Registrazione non riuscita: {err}")),
        }
    }
    open
}

fn show_invest_wizard(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    form: &mut InvestWizardForm,
) -> bool {
    let mut open = true;
    let mut save = false;
    let mut step = form.step.min(2);
    let accounts: Vec<Account> = app.accounts.clone();
    let securities: Vec<Security> = app.securities.clone();
    window("Acquisto o vendita guidata", 500.0).show(ctx, |ui| {
        ui.set_width(470.0);
        // Barra dei passi: il passo corrente è in grassetto e blu.
        ui.horizontal(|ui| {
            for (i, label) in ["1. Conto e titolo", "2. Importi", "3. Riepilogo"]
                .iter()
                .enumerate()
            {
                let active = i == step;
                let done = i < step;
                ui.label(
                    RichText::new(*label)
                        .size(11.0)
                        .strong()
                        .color(if active {
                            theme::NAVY
                        } else if done {
                            theme::GREEN
                        } else {
                            theme::MUTED
                        }),
                );
                if i < 2 {
                    ui.label(RichText::new("›").size(11.0).color(theme::MUTED));
                }
            }
        });
        ui.separator();
        ui.add_space(6.0);

        match step {
            0 => {
                egui::Grid::new("wizard_step1")
                    .num_columns(2)
                    .spacing([14.0, 8.0])
                    .show(ui, |ui| {
                        row_label(ui, "Operazione");
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut form.buy, true, "Acquisto");
                            ui.radio_value(&mut form.buy, false, "Vendita");
                        });
                        ui.end_row();
                        row_label(ui, "Conto investimenti");
                        egui::ComboBox::from_id_salt("wizard_account")
                            .selected_text(app.account_name(form.account_id))
                            .width(280.0)
                            .show_ui(ui, |ui| {
                                for a in accounts.iter().filter(|a| a.kind == AccountKind::Investment) {
                                    ui.selectable_value(&mut form.account_id, a.id, &a.name);
                                }
                                for a in accounts.iter().filter(|a| a.kind != AccountKind::Investment) {
                                    ui.selectable_value(&mut form.account_id, a.id, &a.name);
                                }
                            });
                        ui.end_row();
                        row_label(ui, "Titolo");
                        egui::ComboBox::from_id_salt("wizard_security")
                            .selected_text(
                                form.security_id
                                    .and_then(|id| securities.iter().find(|s| s.id == id))
                                    .map(|s| format!("{}  ·  {}", s.symbol, s.name))
                                    .unwrap_or_else(|| "—".into()),
                            )
                            .width(320.0)
                            .show_ui(ui, |ui| {
                                for s in &securities {
                                    ui.selectable_value(
                                        &mut form.security_id,
                                        Some(s.id),
                                        format!("{}  ·  {}", s.symbol, s.name),
                                    );
                                }
                            });
                        ui.end_row();
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Scegliere il conto titoli e il titolo; al passo successivo si inseriscono quote e prezzo.",
                    )
                    .size(10.5)
                    .color(theme::MUTED),
                );
            }
            1 => {
                egui::Grid::new("wizard_step2")
                    .num_columns(2)
                    .spacing([14.0, 8.0])
                    .show(ui, |ui| {
                        row_label(ui, "Data");
                        ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
                        ui.end_row();
                        row_label(ui, "Quote");
                        ui.add(egui::TextEdit::singleline(&mut form.shares).desired_width(130.0));
                        ui.end_row();
                        row_label(ui, "Prezzo unitario");
                        ui.add(egui::TextEdit::singleline(&mut form.price).desired_width(140.0));
                        ui.end_row();
                        row_label(ui, "Commissioni");
                        ui.add(egui::TextEdit::singleline(&mut form.fee).desired_width(120.0));
                        ui.end_row();
                        row_label(ui, "Memo");
                        ui.add(egui::TextEdit::singleline(&mut form.memo).desired_width(300.0));
                        ui.end_row();
                    });
                let (amount, _) = wizard_amount(form);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{} di {} (registrato anche nel registro del conto)",
                        if form.buy { "Esborso" } else { "Incasso" },
                        app.fmt(amount.abs())
                    ))
                    .size(11.0)
                    .color(theme::MUTED),
                );
            }
            _ => {
                let security = form
                    .security_id
                    .and_then(|id| securities.iter().find(|s| s.id == id));
                let (amount, date) = wizard_amount(form);
                egui::Grid::new("wizard_summary")
                    .num_columns(2)
                    .spacing([18.0, 7.0])
                    .show(ui, |ui| {
                        row_label(ui, "Operazione");
                        ui.label(
                            RichText::new(if form.buy { "Acquisto" } else { "Vendita" })
                                .size(11.5)
                                .strong(),
                        );
                        ui.end_row();
                        row_label(ui, "Conto");
                        ui.label(RichText::new(app.account_name(form.account_id)).size(11.5));
                        ui.end_row();
                        row_label(ui, "Titolo");
                        ui.label(
                            RichText::new(match security {
                                Some(s) => format!("{} · {}", s.symbol, s.name),
                                None => "—".into(),
                            })
                            .size(11.5),
                        );
                        ui.end_row();
                        row_label(ui, "Data");
                        ui.label(
                            RichText::new(
                                date.map(|d| d.format("%d/%m/%Y").to_string())
                                    .unwrap_or_else(|| "data non valida".into()),
                            )
                            .size(11.5),
                        );
                        ui.end_row();
                        row_label(ui, "Quote");
                        ui.label(RichText::new(&form.shares).size(11.5));
                        ui.end_row();
                        row_label(ui, "Prezzo");
                        ui.label(RichText::new(&form.price).size(11.5));
                        ui.end_row();
                        row_label(ui, "Commissioni");
                        ui.label(RichText::new(&form.fee).size(11.5));
                        ui.end_row();
                        row_label(ui, "Importo");
                        ui.label(
                            RichText::new(app.fmt(amount))
                                .size(12.0)
                                .strong()
                                .color(if amount.cents() >= 0 {
                                    theme::GREEN
                                } else {
                                    theme::TEXT
                                }),
                        );
                        ui.end_row();
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Premere Fine per registrare il movimento e l'operazione di registro.")
                        .size(10.5)
                        .color(theme::MUTED),
                );
            }
        }

        ui.add_space(12.0);
        ui.separator();
        ui.horizontal(|ui| {
            if step > 0 && theme::bevel_button(ui, "< Indietro", 100.0).clicked() {
                step -= 1;
            }
            if step < 2 {
                if theme::bevel_button(ui, "Avanti >", 100.0).clicked() {
                    match step {
                        0 => {
                            if form.security_id.is_none() {
                                app.notify("Selezionare un titolo (o crearne uno nuovo).");
                            } else {
                                step += 1;
                            }
                        }
                        _ => {
                            let valid_date = parse_date(&form.date).is_some();
                            let shares = parse_decimal(&form.shares).unwrap_or(0.0);
                            if !valid_date {
                                app.notify("Data non valida: usare GG/MM/AAAA.");
                            } else if shares <= 0.0 {
                                app.notify("Le quote devono essere maggiori di zero.");
                            } else {
                                step += 1;
                            }
                        }
                    }
                }
            } else if theme::bevel_button(ui, "Fine", 100.0).clicked() {
                save = true;
            }
            ui.add_space(8.0);
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    form.step = step;

    if save {
        let Some(security_id) = form.security_id else {
            app.notify("Selezionare un titolo (o crearne uno nuovo).");
            return true;
        };
        let Some(date) = parse_date(&form.date) else {
            app.notify("Data non valida: usare GG/MM/AAAA.");
            return true;
        };
        let shares = parse_decimal(&form.shares).unwrap_or(0.0);
        if shares <= 0.0 {
            app.notify("Le quote devono essere maggiori di zero.");
            return true;
        }
        let mut tx = InvestmentTx::new(
            form.account_id,
            security_id,
            date,
            if form.buy {
                InvestKind::Buy
            } else {
                InvestKind::Sell
            },
        );
        tx.shares = shares;
        tx.price = parse_price(&form.price).unwrap_or(Price::ZERO);
        tx.fee = parse_amount(&form.fee).unwrap_or(Money::ZERO);
        tx.memo = form.memo.clone();
        match app.save_investment(tx) {
            Ok(_) => {
                app.notify(if form.buy {
                    "Acquisto registrato."
                } else {
                    "Vendita registrata."
                });
                return false;
            }
            Err(err) => app.notify(format!("Registrazione non riuscita: {err}")),
        }
    }
    open
}

/// Importo firmato e data della procedura guidata: un solo punto di verità
/// per il riepilogo e per la registrazione.
fn wizard_amount(form: &InvestWizardForm) -> (Money, Option<chrono::NaiveDate>) {
    let shares = parse_decimal(&form.shares).unwrap_or(0.0);
    let price = parse_price(&form.price).unwrap_or(Price::ZERO);
    let fee = parse_amount(&form.fee).unwrap_or(Money::ZERO);
    let gross = price.value(shares);
    let amount = if form.buy {
        -(gross + fee.abs())
    } else {
        gross - fee.abs()
    };
    (amount, parse_date(&form.date))
}

fn show_security(ctx: &egui::Context, app: &mut MoneyApp, form: &mut SecurityForm) -> bool {
    let mut open = true;
    let mut save = false;
    window("Titolo", 435.0).show(ctx, |ui| {
        ui.set_width(400.0);
        egui::Grid::new("security_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Simbolo");
                ui.add(egui::TextEdit::singleline(&mut form.symbol).desired_width(120.0));
                ui.end_row();
                row_label(ui, "Nome");
                ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(260.0));
                ui.end_row();
                row_label(ui, "Tipo");
                ui.add(egui::TextEdit::singleline(&mut form.kind).desired_width(140.0));
                ui.end_row();
                row_label(ui, "Prezzo corrente");
                ui.add(egui::TextEdit::singleline(&mut form.price).desired_width(120.0));
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if save {
        if form.symbol.trim().is_empty() {
            app.notify("Inserire il simbolo del titolo.");
            return true;
        }
        let mut sec = Security {
            id: form.id,
            symbol: form.symbol.trim().to_uppercase(),
            name: form.name.trim().to_string(),
            kind: if form.kind.trim().is_empty() { "titolo".into() } else { form.kind.clone() },
            price: Price::from_money(parse_amount(&form.price).unwrap_or(Money::ZERO)),
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        };
        match app.db.save_security(&mut sec) {
            Ok(_) => {
                app.reload();
                app.notify("Titolo salvato.");
                return false;
            }
            Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
        }
    }
    open
}

/// Intero con il punto delle migliaia italiano: `600000000` → `600.000.000`.
fn grouped_int(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Testo di un prezzo unitario nella valuta base, con i tre decimali della
/// quotazione: la lira non ne ha.
fn price_text(value: Price, base: &str) -> String {
    if base == "ITL" || base == "LIT" {
        grouped_int(value.milli() / 1000)
    } else {
        let milli = value.milli().abs();
        format!("{},{:03}", grouped_int(milli / 1000), milli % 1000)
    }
}

/// Strumenti > Aggiorna quotazioni.
///
/// L'originale apriva `CDlgQuotesCall` e chiedeva i prezzi a MSN Investor. Qui
/// la finestra elenca i titoli, li scarica da Yahoo Finance e accetta anche un
/// prezzo digitato a mano: nessun file intermedio da preparare.
fn show_quotes(ctx: &egui::Context, app: &mut MoneyApp, form: &mut QuotesForm) -> bool {
    // Esito del lotto scaricato in un thread separato: la finestra resta viva.
    let mut received = None;
    if let Some(rx) = app.quotes_rx.as_ref() {
        match rx.try_recv() {
            Ok(batch) => {
                received = Some(batch);
                app.quotes_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                app.quotes_rx = None;
                form.downloading = false;
                form.message = "Download interrotto.".into();
            }
        }
    }
    if let Some(batch) = received {
        form.downloading = false;
        let mut good = 0usize;
        let mut bad = 0usize;
        for (id, result) in batch {
            let Some(row) = form.rows.iter_mut().find(|r| r.id == id) else {
                continue;
            };
            match result {
                Ok(price) => {
                    row.input = price_text(price, &form.base);
                    row.status = "da Yahoo Finance".into();
                    row.downloaded = true;
                    good += 1;
                }
                Err(err) => {
                    row.status = err;
                    bad += 1;
                }
            }
        }
        form.message = if bad == 0 {
            format!("{good} quotazioni scaricate: controlla i prezzi e premi Aggiorna.")
        } else {
            format!("{good} quotazioni scaricate, {bad} non disponibili.")
        };
    }
    if form.downloading {
        // Il thread non può ridisegnare da solo: si tiene il polling vivo.
        ctx.request_repaint_after(std::time::Duration::from_millis(150));
    }

    let mut open = true;
    let mut download = false;
    let mut apply = false;
    let base = form.base.clone();

    window("Aggiorna quotazioni", 700.0).show(ctx, |ui| {
        ui.set_width(660.0);
        ui.label(
            RichText::new(
                "Scarica i prezzi da Yahoo Finance oppure digita il prezzo accanto al titolo. \
                 Un campo vuoto o invariato non tocca il prezzo memorizzato.",
            )
            .size(11.0)
            .color(TEXT),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                "Simboli come sul sito Yahoo: ENI.MI, AAPL, ^GSPC, EURUSD=X. \
                 Un ticker senza mercato (ENI) viene cercato prima su Yahoo e poi \
                 sulla Borsa di Milano.",
            )
            .size(10.0)
            .color(MUTED),
        );
        ui.add_space(4.0);
        let total = form.rows.len();
        let shown = form.rows.iter().filter(|r| form.visible(r)).count();
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut form.show_all,
                RichText::new(format!("Mostra tutti i {total} titoli dell'archivio"))
                    .size(10.5)
                    .color(TEXT),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("{shown} in elenco"))
                    .size(10.0)
                    .color(MUTED),
            );
        });
        ui.add_space(4.0);

        // Altezza allocata esplicitamente: uno ScrollArea che si estende fino
        // al fondo della finestra intercetterebbe i clic dei pulsanti sotto.
        ui.allocate_ui_with_layout(
            egui::vec2(660.0, 300.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                if shown == 0 {
                    ui.label(
                        RichText::new(
                            "Nessun titolo con una posizione o con un prezzo. \
                             Aggiungi i titoli in Portafoglio > Nuovo titolo, oppure spunta \
                             «Mostra tutti».",
                        )
                        .size(11.0)
                        .color(MUTED),
                    );
                } else {
                    egui::Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(egui::Stroke::new(1.0_f32, theme::WIN_SHADOW))
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("quotes_scroll")
                                .max_height(330.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    egui::Grid::new("quotes_grid")
                                        .num_columns(5)
                                        .spacing([10.0, 4.0])
                                        .striped(true)
                                        .show(ui, |ui| {
                                            for h in ["Simbolo", "Titolo", "Ultimo prezzo", "Nuovo prezzo", "Esito"] {
                                                ui.label(
                                                    RichText::new(h)
                                                        .size(10.5)
                                                        .strong()
                                                        .color(TEXT),
                                                );
                                            }
                                            ui.end_row();

                                            let show_all = form.show_all;
                                            for row in form.rows.iter_mut() {
                                                if !(show_all || row.held || !row.current.is_zero()) {
                                                    continue;
                                                }
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut row.symbol)
                                                        .desired_width(96.0)
                                                        .font(egui::TextStyle::Small),
                                                );
                                                ui.add_sized(
                                                    [230.0, 18.0],
                                                    egui::Label::new(
                                                        RichText::new(&row.name).size(10.5).color(TEXT),
                                                    )
                                                    .truncate(),
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(if row.current.is_zero() {
                                                                "—".to_string()
                                                            } else {
                                                                price_text(row.current, &base)
                                                            })
                                                            .size(10.5)
                                                            .color(TEXT),
                                                        );
                                                    },
                                                );
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut row.input)
                                                        .desired_width(110.0)
                                                        .hint_text("—"),
                                                );
                                                let color = if row.status.contains("Yahoo") {
                                                    GREEN
                                                } else if row.status.is_empty() {
                                                    MUTED
                                                } else {
                                                    RED
                                                };
                                                ui.label(RichText::new(&row.status).size(10.0).color(color));
                                                ui.end_row();
                                            }
                                        });
                                });
                        });
                }
            },
        );

        // Altezza fissa: un messaggio che compare non deve spostare i pulsanti
        // sotto il puntatore.
        ui.add_space(6.0);
        ui.allocate_ui_with_layout(
            egui::vec2(660.0, 16.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(RichText::new(&form.message).size(10.5).color(TEXT));
            },
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Scarica da Yahoo Finance", 168.0).clicked() {
                download = true;
            }
            ui.add_space(8.0);
            if theme::bevel_button(ui, "Aggiorna", 92.0).clicked() {
                apply = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
            if form.downloading {
                ui.add_space(10.0);
                ui.label(RichText::new("Connessione in corso…").size(10.5).color(NAVY));
            }
        });
    });

    if download && !form.downloading {
        let jobs: Vec<(i64, String)> = form
            .rows
            .iter()
            .filter(|r| form.visible(r) && !r.symbol.trim().is_empty())
            .map(|r| (r.id, r.symbol.trim().to_ascii_uppercase()))
            .collect();
        if jobs.is_empty() {
            form.message =
                "Nessun simbolo da cercare: scrivi il ticker accanto al titolo.".into();
        } else {
            form.downloading = true;
            form.message = format!("Download di {} quotazioni da Yahoo Finance…", jobs.len());
            let base = form.base.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            app.quotes_rx = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(quotes::download_batch(&jobs, &base));
            });
        }
    }

    if apply {
        let mut prices: Vec<(i64, Price)> = Vec::new();
        let mut symbols: Vec<(i64, String)> = Vec::new();
        for row in &form.rows {
            let typed = row.symbol.trim().to_uppercase();
            if !typed.is_empty() && typed != row.symbol.trim() {
                symbols.push((row.id, typed));
            }
            if row.input.trim().is_empty() {
                continue;
            }
            // Un prezzo si scrive con tre decimali (13,878), quindi si legge
            // come numero decimale e non come importo.
            let Some(price) = parse_decimal(&row.input).map(Price::from_float) else {
                form.message = format!("Prezzo non valido per {}.", row.symbol);
                return true;
            };
            if price != row.current {
                prices.push((row.id, price));
            }
        }
        if let Err(err) = app.apply_quotes(&prices, &symbols) {
            form.message = format!("Aggiornamento non riuscito: {err}");
            return true;
        }
        return false;
    }

    open
}

/// Rendiconti > Salva rendiconto: dà un nome alle scelte correnti.
fn show_report_preset(ctx: &egui::Context, app: &mut MoneyApp, form: &mut ReportPresetForm) -> bool {
    let mut open = true;
    let mut save = false;
    window("Salva rendiconto", 380.0).show(ctx, |ui| {
        ui.set_width(350.0);
        ui.label(
            RichText::new(
                "Le scelte attuali (rendiconto, intervallo, colonne, grafico e filtro \
                 delle voci) vengono salvate con questo nome e riaperte dalla pagina \
                 Rendiconti.",
            )
            .size(10.5)
            .color(theme::MUTED),
        );
        ui.add_space(8.0);
        egui::Grid::new("report_preset_grid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Nome");
                ui.add(
                    egui::TextEdit::singleline(&mut form.name)
                        .desired_width(230.0)
                        .hint_text("es. Spese di casa"),
                );
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 82.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 88.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        let name = form.name.trim().to_string();
        match app.save_report_preset(&name) {
            Ok(()) => {
                app.notify(format!("Rendiconto '{name}' salvato."));
                return false;
            }
            Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
        }
    }

    open
}

/// Strumenti > Imposta grafici e rendiconti.
///
/// L'originale raccoglieva qui colonne, intervallo e grafici del rendiconto.
/// Le scelte valgono per la pagina, per l'anteprima, per il PDF e per il CSV:
/// una sola configurazione, quattro uscite coerenti.
fn show_report_setup(ctx: &egui::Context, app: &mut MoneyApp, form: &mut ReportSetupForm) -> bool {
    const TABS: [&str; 4] = ["Conto economico", "Patrimonio", "Flusso di cassa", "Fisco"];
    const INTERVALS: [&str; 3] = ["Anno selezionato", "Anno corrente", "Tutte le date"];
    const CHART_TYPES: [&str; 3] = ["Barre", "Torta", "Linea"];

    let mut open = true;
    let mut save = false;
    let mut reset = false;
    window("Personalizza rendiconto", 470.0).show(ctx, |ui| {
        ui.set_width(440.0);
        egui::Grid::new("report_setup_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Rendiconto");
                egui::ComboBox::from_id_salt("rs_tab")
                    .selected_text(TABS[form.tab.min(3)])
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for (i, label) in TABS.iter().enumerate() {
                            ui.selectable_value(&mut form.tab, i, *label);
                        }
                    });
                ui.end_row();

                row_label(ui, "Intervallo");
                egui::ComboBox::from_id_salt("rs_interval")
                    .selected_text(INTERVALS[form.interval.min(2)])
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for (i, label) in INTERVALS.iter().enumerate() {
                            ui.selectable_value(&mut form.interval, i, *label);
                        }
                    });
                ui.end_row();

                row_label(ui, "Anno");
                ui.add(egui::TextEdit::singleline(&mut form.year).desired_width(70.0));
                ui.end_row();

                row_label(ui, "Nome del rendiconto");
                ui.add(egui::TextEdit::singleline(&mut form.title).desired_width(220.0));
                ui.end_row();
            });

        ui.add_space(10.0);
        ui.label(RichText::new("Righe e colonne").size(11.0).strong().color(TEXT));
        ui.checkbox(
            &mut form.detail,
            RichText::new("Dettaglio analitico delle categorie").size(11.0),
        );
        ui.checkbox(
            &mut form.compare,
            RichText::new("Confronta con l'anno precedente").size(11.0),
        );
        ui.checkbox(
            &mut form.percent,
            RichText::new("Colonna percentuale sul totale").size(11.0),
        );

        ui.add_space(8.0);
        ui.label(RichText::new("Grafico").size(11.0).strong().color(TEXT));
        ui.checkbox(
            &mut form.graph,
            RichText::new("Grafico delle spese").size(11.0),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new("Barre:").size(11.0).color(MUTED));
            for n in [4usize, 8, 12] {
                ui.selectable_value(&mut form.bars, n, n.to_string());
            }
            ui.label(RichText::new("categorie più alte").size(10.0).color(MUTED));
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tipo di grafico:").size(11.0).color(MUTED));
            for (i, label) in CHART_TYPES.iter().enumerate() {
                ui.selectable_value(&mut form.chart, i, *label);
            }
        });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 84.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 88.0).clicked() {
                open = false;
            }
            ui.add_space(8.0);
            if theme::bevel_button(ui, "Reimposta", 96.0).clicked() {
                reset = true;
            }
        });
    });

    if reset {
        form.tab = 0;
        form.interval = 0;
        form.detail = true;
        form.compare = false;
        form.percent = false;
        form.graph = true;
        form.bars = 8;
        form.chart = 0;
        form.title = "Rendiconto".into();
    }

    if save {
        app.report_tab = match form.tab {
            1 => ReportTab::Worth,
            2 => ReportTab::Flow,
            3 => ReportTab::Tax,
            _ => ReportTab::Income,
        };
        app.report_interval = form.interval.min(2);
        if let Ok(year) = form.year.trim().parse::<i32>() {
            if (1900..=2100).contains(&year) {
                app.report_year = year;
            }
        }
        app.report_detail = form.detail;
        app.report_compare = form.compare && form.interval != 2;
        app.report_show_percent = form.percent;
        app.report_graph = form.graph;
        app.report_bars = form.bars.clamp(4, 12);
        app.report_chart = form.chart.min(2);
        if !form.title.trim().is_empty() {
            app.report_title = form.title.trim().to_string();
        }
        app.save_report_settings();
        app.reload();
        app.notify("Impostazioni del rendiconto salvate.");
        return false;
    }

    open
}

/// File > Imposta grafici e rendiconti.
///
/// È il `DIALOG 12233` dell'originale (322×117 DLU): impostazione di stampa
/// dedicata ai rendiconti — stampante, orientamento, foglio, alimentazione —
/// separata da quella di assegni e fatture.
fn show_report_print(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    settings: &mut PrinterSettings,
) -> bool {
    let mut open = true;
    let mut apply = false;
    window("Imposta grafici e rendiconti", 470.0).show(ctx, |ui| {
        ui.set_width(440.0);
        egui::Grid::new("report_print_grid")
            .num_columns(2)
            .spacing([14.0, 10.0])
            .show(ui, |ui| {
                row_label(ui, "Impostazione:");
                ui.label(
                    RichText::new("stampa grafico/rendiconto")
                        .size(11.0)
                        .color(TEXT),
                );
                ui.end_row();

                row_label(ui, "Stampante");
                ui.label(
                    RichText::new("Stampante predefinita di Windows")
                        .size(11.0)
                        .color(MUTED),
                );
                ui.end_row();

                row_label(ui, "Orientamento");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut settings.landscape, false, "Verticale");
                    ui.radio_value(&mut settings.landscape, true, "Orizzontale");
                });
                ui.end_row();

                row_label(ui, "Foglio");
                egui::ComboBox::from_id_salt("report_paper")
                    .selected_text(PrinterSettings::PAPERS[settings.paper].0)
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for (i, (name, _, _)) in PrinterSettings::PAPERS.iter().enumerate() {
                            ui.selectable_value(&mut settings.paper, i, *name);
                        }
                    });
                ui.end_row();

                row_label(ui, "Alimentazione:");
                egui::ComboBox::from_id_salt("report_feed")
                    .selected_text("Vassoio automatico")
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut 0, 0, "Vassoio automatico");
                        ui.selectable_value(&mut 0, 0, "Vassoio 1");
                        ui.selectable_value(&mut 0, 0, "Vassoio manuale");
                    });
                ui.end_row();

                row_label(ui, "Modello");
                egui::ComboBox::from_id_salt("report_style")
                    .selected_text(settings.style.label())
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for style in PrintStyle::ALL {
                            ui.selectable_value(&mut settings.style, style, style.label());
                        }
                    });
                ui.end_row();

                row_label(ui, "Margine");
                ui.add(
                    egui::DragValue::new(&mut settings.margin)
                        .range(12.0..=110.0)
                        .speed(1.0)
                        .suffix(" pt"),
                );
                ui.end_row();
            });

        ui.add_space(8.0);
        let (w, h, m) = settings.geometry();
        ui.label(
            RichText::new(format!(
                "Foglio {w:.0} × {h:.0} pt, area utile {:.0} × {:.0} pt",
                w - m * 2.0,
                h - m * 2.0
            ))
            .size(10.5)
            .color(MUTED),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 88.0).clicked() {
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 88.0).clicked() {
                open = false;
            }
            ui.add_space(8.0);
            if theme::bevel_button(ui, "Opzioni...", 96.0).clicked() {
                apply = true;
                open = false;
                app.dialog = Some(Dialog::Printer(settings.clone()));
            }
        });
    });
    if apply {
        app.printer = settings.clone();
        app.printer.save(&app.db);
        app.notify("Impostazioni di stampa dei rendiconti salvate.");
    }
    open
}

/// Divide una pagina impaginata in fogli da stampa. Le intestazioni di
/// sezione occupano una riga come le righe di tabella, così una pagina lunga
/// si spezza senza perdere i titoli.
fn preview_breaks(
    page: &super::app::ReportPage,
    per_page: usize,
) -> Vec<Vec<(usize, Option<usize>)>> {
    let mut items: Vec<(usize, Option<usize>)> = Vec::new();
    for (si, section) in page.sections.iter().enumerate() {
        if !section.heading.is_empty() {
            items.push((si, None));
        }
        for ri in 0..section.rows.len() {
            items.push((si, Some(ri)));
        }
    }
    if items.is_empty() {
        return vec![Vec::new()];
    }
    items.chunks(per_page.max(1)).map(|c| c.to_vec()).collect()
}

/// Anteprima di stampa: la stessa impaginazione del PDF, disegnata a schermo
/// foglio per foglio. `kind` sceglie fra rendiconto corrente e registro del
/// conto selezionato, le due cose che l'originale stampa dal menu File.
fn show_print_preview(ctx: &egui::Context, app: &mut MoneyApp, kind: PreviewKind) -> bool {
    let mut open = true;
    let mut print = false;
    let page = match kind {
        PreviewKind::Report => app.report_page(),
        PreviewKind::Register => app.register_page(),
    };
    let widths = page.widths();
    let per_page = 26;
    let chunks = preview_breaks(&page, per_page);
    let total = chunks.len();
    let current = app.preview_page.min(total.saturating_sub(1));
    let title = match kind {
        PreviewKind::Report => "Anteprima di stampa — rendiconto",
        PreviewKind::Register => "Anteprima di stampa — registro",
    };
    // Come nell'anteprima originale: frecce e PagSu/PagGiù cambiano foglio.
    let step = ctx.input(|i| {
        if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown) {
            1i32
        } else if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
            -1i32
        } else {
            0i32
        }
    });
    if step != 0 {
        let next = (current as i32 + step).clamp(0, total.saturating_sub(1) as i32);
        app.preview_page = next as usize;
    }
    window(title, 700.0).show(ctx, |ui| {
        ui.set_width(670.0);
        egui::Frame::NONE
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0_f32, theme::WIN_SHADOW))
            .inner_margin(egui::Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.set_width(634.0);
                ui.label(RichText::new(&page.title).size(13.0).strong().color(TEXT));
                if !page.subtitle.is_empty() {
                    ui.label(RichText::new(&page.subtitle).size(9.5).color(MUTED));
                }
                let scale = 634.0 / 510.0;
                for (si, ri) in &chunks[current] {
                    let section = &page.sections[*si];
                    match ri {
                        None => {
                            ui.add_space(7.0);
                            ui.label(
                                RichText::new(&section.heading)
                                    .size(10.5)
                                    .strong()
                                    .color(TEXT),
                            );
                            ui.separator();
                        }
                        Some(ri) => {
                            let row = &section.rows[*ri];
                            ui.horizontal(|ui| {
                                for (i, cell) in row.cells.iter().enumerate() {
                                    let w = widths.get(i).copied().unwrap_or(60.0) * scale;
                                    let text = RichText::new(cell)
                                        .size(if row.strong { 10.0 } else { 9.5 })
                                        .color(if row.strong { TEXT } else { MUTED });
                                    if i == 0 {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(w, 14.0),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.add(egui::Label::new(text).truncate());
                                            },
                                        );
                                    } else {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(w, 14.0),
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(text);
                                            },
                                        );
                                    }
                                }
                            });
                        }
                    }
                }
                if !page.sections.is_empty() && current + 1 == total {
                    let last = page.sections.last().unwrap();
                    if !last.note.is_empty() {
                        ui.add_space(5.0);
                        ui.label(RichText::new(&last.note).size(9.0).color(MUTED));
                    }
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Microsoft Money 2000 Rust Edition")
                        .size(8.5)
                        .color(MUTED),
                );
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "◀ Precedente", 104.0).clicked() && current > 0 {
                app.preview_page = current - 1;
            }
            if theme::bevel_button(ui, "Successiva ▶", 104.0).clicked() && current + 1 < total {
                app.preview_page = current + 1;
            }
            ui.label(
                RichText::new(format!("Pagina {} di {total}", current + 1))
                    .size(11.0)
                    .color(MUTED),
            );
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Stampa...", 96.0).clicked() {
                print = true;
            }
            if theme::bevel_button(ui, "Chiudi", 88.0).clicked() {
                open = false;
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new("Salva il PDF e lo invia alla stampante scelta.  Frecce ← → per cambiare pagina.")
                    .size(10.0)
                    .color(MUTED),
            );
        });
    });
    if print {
        let result = match kind {
            PreviewKind::Report => app.print_report(),
            PreviewKind::Register => app.print_register(),
        };
        match result {
            Ok(_) => open = false,
            Err(err) => app.notify(format!("Stampa non riuscita: {err}")),
        }
    }
    open
}

fn show_party(ctx: &egui::Context, app: &mut MoneyApp, form: &mut PartyForm) -> bool {
    let mut open = true;
    let mut save = false;
    window("Soggetto della rubrica", 440.0).show(ctx, |ui| {
        ui.set_width(420.0);
        egui::Grid::new("party_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Ragione sociale");
                ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(280.0));
                ui.end_row();
                row_label(ui, "Partita IVA");
                ui.add(egui::TextEdit::singleline(&mut form.vat_number).desired_width(160.0));
                ui.end_row();
                row_label(ui, "Codice fiscale");
                ui.add(egui::TextEdit::singleline(&mut form.tax_code).desired_width(160.0));
                ui.end_row();
                row_label(ui, "Indirizzo");
                ui.add(egui::TextEdit::singleline(&mut form.address).desired_width(300.0));
                ui.end_row();
                row_label(ui, "Email");
                ui.add(egui::TextEdit::singleline(&mut form.email).desired_width(260.0));
                ui.end_row();
                row_label(ui, "Tipo");
                ui.checkbox(&mut form.supplier, "Fornitore (altrimenti cliente)");
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Salva", 92.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if save {
        if form.name.trim().is_empty() {
            app.notify("Inserire la ragione sociale.");
            return true;
        }
        let mut party = Party {
            id: form.id,
            name: form.name.trim().to_string(),
            vat_number: form.vat_number.trim().to_string(),
            tax_code: form.tax_code.trim().to_string(),
            address: form.address.trim().to_string(),
            email: form.email.trim().to_string(),
            supplier: form.supplier,
        };
        match app.db.save_party(&mut party) {
            Ok(_) => {
                app.reload();
                app.notify("Rubrica aggiornata.");
                return false;
            }
            Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
        }
    }
    open
}

fn lines_totals(form: &InvoiceForm) -> InvoiceTotals {
    let lines: Vec<InvoiceLine> = form
        .lines
        .iter()
        .map(|l| {
            InvoiceLine::new(
                l.description.clone(),
                parse_decimal(&l.quantity).unwrap_or(0.0),
                parse_amount(&l.price).unwrap_or(Money::ZERO),
                parse_decimal(&l.vat).unwrap_or(0.0),
            )
        })
        .collect();
    vat::totals(&lines)
}

fn show_invoice(ctx: &egui::Context, app: &mut MoneyApp, form: &mut InvoiceForm) -> bool {
    let mut open = true;
    let mut save = false;
    let parties: Vec<Party> = app.parties.clone();
    let credit = InvoiceKind::from_index(form.kind).is_credit();
    let title = if form.id == 0 {
        if credit { "Nuova nota di credito" } else { "Nuova fattura" }
    } else if credit {
        "Modifica nota di credito"
    } else {
        "Modifica fattura"
    };
    window(title, 700.0)
    .show(ctx, |ui| {
        ui.set_width(680.0);
        egui::Grid::new("invoice_head")
            .num_columns(4)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Tipo");
                egui::ComboBox::from_id_salt("inv_kind")
                    .selected_text(InvoiceKind::from_index(form.kind).label())
                    .width(210.0)
                    .show_ui(ui, |ui| {
                        for (i, kind) in InvoiceKind::ALL.iter().enumerate() {
                            ui.selectable_value(&mut form.kind, i, kind.label());
                        }
                    });
                row_label(ui, "Numero");
                ui.add(egui::TextEdit::singleline(&mut form.number).desired_width(120.0));
                ui.end_row();
                row_label(ui, "Soggetto");
                egui::ComboBox::from_id_salt("inv_party")
                    .selected_text(app.party_name(form.party_id))
                    .width(260.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut form.party_id, None, "—");
                        for p in &parties {
                            ui.selectable_value(
                                &mut form.party_id,
                                Some(p.id),
                                format!("{}  ·  {}", p.name, if p.supplier { "fornitore" } else { "cliente" }),
                            );
                        }
                    });
                row_label(ui, "Saldata");
                ui.checkbox(&mut form.paid, "pagata");
                ui.end_row();
                row_label(ui, "Data");
                ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
                row_label(ui, "Scadenza");
                ui.add(egui::TextEdit::singleline(&mut form.due_date).desired_width(110.0));
                ui.end_row();
                row_label(ui, "Note");
                ui.add(egui::TextEdit::singleline(&mut form.notes).desired_width(400.0));
                ui.end_row();
            });

        ui.add_space(8.0);
        ui.label(RichText::new("Righe").size(12.5).strong().color(theme::NAVY));
        ui.horizontal(|ui| {
            ui.add_sized(
                [330.0, 18.0],
                egui::Label::new(RichText::new("Descrizione").size(10.0).strong().color(theme::MUTED)),
            );
            ui.add_sized(
                [70.0, 18.0],
                egui::Label::new(RichText::new("Quantità").size(10.0).strong().color(theme::MUTED)),
            );
            ui.add_sized(
                [100.0, 18.0],
                egui::Label::new(RichText::new("Prezzo").size(10.0).strong().color(theme::MUTED)),
            );
            ui.add_sized(
                [54.0, 18.0],
                egui::Label::new(RichText::new("IVA %").size(10.0).strong().color(theme::MUTED)),
            );
        });
        let mut remove = None;
        for (i, line) in form.lines.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [330.0, 20.0],
                    egui::TextEdit::singleline(&mut line.description)
                        .hint_text("descrizione della prestazione o del bene"),
                );
                ui.add_sized([70.0, 20.0], egui::TextEdit::singleline(&mut line.quantity));
                ui.add_sized([100.0, 20.0], egui::TextEdit::singleline(&mut line.price));
                ui.add_sized([54.0, 20.0], egui::TextEdit::singleline(&mut line.vat));
                if ui.small_button("✕").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            if form.lines.len() > 1 {
                form.lines.remove(i);
            }
        }
        if ui.small_button("+ Aggiungi riga").clicked() {
            form.lines.push(InvoiceLineForm::default());
        }

        let t = lines_totals(form);
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "Imponibile {}   ·   IVA {}   ·   Totale {}",
                app.fmt(t.taxable),
                app.fmt(t.vat),
                app.fmt(t.total)
            ))
            .size(12.0)
            .strong()
            .color(theme::NAVY),
        );

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let save_label = if credit {
                "Salva nota di credito"
            } else {
                "Salva fattura"
            };
            if theme::bevel_button(ui, save_label, 150.0).clicked() {
                save = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });

    if save {
        let Some(date) = parse_date(&form.date) else {
            app.notify("Data fattura non valida.");
            return true;
        };
        let due = parse_date(&form.due_date).unwrap_or(date);
        let mut invoice = Invoice {
            id: form.id,
            kind: InvoiceKind::from_index(form.kind),
            party_id: form.party_id,
            number: form.number.trim().to_string(),
            date,
            due_date: due,
            paid: form.paid,
            notes: form.notes.clone(),
            lines: form
                .lines
                .iter()
                .filter(|l| !l.description.trim().is_empty())
                .map(|l| {
                    InvoiceLine::new(
                        l.description.trim(),
                        parse_decimal(&l.quantity).unwrap_or(0.0),
                        parse_amount(&l.price).unwrap_or(Money::ZERO),
                        parse_decimal(&l.vat).unwrap_or(0.0),
                    )
                })
                .collect(),
        };
        if invoice.lines.is_empty() {
            app.notify("Aggiungere almeno una riga con descrizione.");
            return true;
        }
        if invoice.lines.iter().any(|l| !(0.0..=100.0).contains(&l.vat_rate)) {
            app.notify("Aliquota IVA non valida: usare un valore tra 0 e 100.");
            return true;
        }
        if invoice.lines.iter().any(|l| l.quantity <= 0.0) {
            app.notify("La quantità delle righe deve essere maggiore di zero.");
            return true;
        }
        if invoice.number.is_empty() {
            invoice.number = vat::next_number(&app.invoices, invoice.kind, date.year());
        }
        let credit = invoice.kind.is_credit();
        match app.save_invoice(invoice) {
            Ok(_) => {
                app.notify(if credit {
                    "Nota di credito salvata."
                } else {
                    "Fattura salvata."
                });
                return false;
            }
            Err(err) => app.notify(format!("Salvataggio non riuscito: {err}")),
        }
    }
    open
}

fn show_about(ctx: &egui::Context) -> bool {
    let mut open = true;
    window("Informazioni su Microsoft Money 2000", 563.0).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
            theme::app_icon(ui, rect.center(), 30.0);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Microsoft Money 2000")
                        .size(20.0)
                        .strong()
                        .color(theme::NAVY),
                );
                ui.label(
                    RichText::new("Edizione Italiana  ·  Reimplementazione Rust")
                        .size(12.0)
                        .color(theme::MUTED),
                );
                ui.label(RichText::new(format!("Versione {}", crate::VERSION)).size(11.5));
            });
        });
        ui.add_space(10.0);
        theme::separator(ui);
        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "Applicazione desktop indipendente, riscritta interamente in Rust. \
                 Non utilizza Jet, MSISAM, MDAC/DAO, MFC, ActiveX, Internet Explorer né \
                 altre librerie Microsoft originali: legge direttamente i file .mny e \
                 salva i dati in un database SQLite locale.",
            )
            .size(12.0),
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Uso privato. Dati e codice sorgente restano sul computer dell'utente. \
                 Interfaccia, struttura dei menu e terminologia riprendono il prodotto \
                 originale per continuità d'uso.",
            )
            .size(11.0)
            .color(theme::MUTED),
        );
        ui.add_space(10.0);
        egui::Grid::new("about_grid").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
            row_label(ui, "Motore database");
            ui.label("SQLite incorporato (Rust)");
            ui.end_row();
            row_label(ui, "Interfaccia");
            ui.label("egui / eframe — rendering nativo Windows 10/11");
            ui.end_row();
            row_label(ui, "Lettura .mny");
            ui.label("Parser MSISAM/Jet 4 originale in Rust");
            ui.end_row();
            row_label(ui, "Fuso orario");
            ui.label("Locale");
            ui.end_row();
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                open = false;
            }
        });
    });
    open
}

fn show_import(ctx: &egui::Context, app: &mut MoneyApp, report: &ImportReport) -> bool {
    let mut open = true;
    window("Importazione completata", 460.0).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.label(
            RichText::new("File di Microsoft Money letto correttamente.")
                .size(13.0)
                .strong(),
        );
        ui.label(RichText::new(&report.source).size(10.5).color(theme::MUTED));
        ui.add_space(8.0);
        egui::Grid::new("import_grid").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
            for (label, value) in [
                ("Conti", report.accounts),
                ("Categorie", report.categories),
                ("Operazioni", report.transactions),
                ("Titoli", report.securities),
                ("Posizioni", report.holdings),
                ("Movimenti investimento", report.investments),
                ("Budget", report.budgets),
            ] {
                row_label(ui, label);
                ui.label(RichText::new(value.to_string()).strong());
                ui.end_row();
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                open = false;
            }
        });
    });
    let _ = app;
    open
}

fn show_confirm(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    message: &str,
    action: &ConfirmAction,
) -> bool {
    let mut open = true;
    let mut yes = false;
    window("Conferma", 400.0).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("?")
                    .size(28.0)
                    .strong()
                    .color(Color32::from_rgb(0x1F, 0x5F, 0x9E)),
            );
            ui.label(RichText::new(message).size(12.5));
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Sì", 88.0).clicked() {
                yes = true;
            }
            if theme::bevel_button(ui, "No", 88.0).clicked() {
                open = false;
            }
        });
    });
    if yes {
        // Prima di ogni cancellazione si salva un'istantanea: Modifica >
        // Annulla la rimette al posto dell'archivio vivo.
        let undoable = !matches!(
            action,
            ConfirmAction::RegisterScheduled(_)
                | ConfirmAction::PayLoanInstallment
                | ConfirmAction::ResetSeed
        );
        if undoable {
            app.push_undo("eliminazione");
        }
        let result: anyhow::Result<String> = match action {
            ConfirmAction::DeleteTransaction(id) => app
                .db
                .delete_transaction(*id)
                .map(|_| "Operazione eliminata.".to_string()),
            ConfirmAction::DeleteAccount(id) => app
                .db
                .delete_account(*id)
                .map(|_| "Conto eliminato.".to_string()),
            ConfirmAction::DeleteCategory(id) => app
                .db
                .delete_category(*id)
                .map(|_| "Categoria eliminata.".to_string()),
            ConfirmAction::DeleteHolding(id) => app
                .db
                .delete_holding(*id)
                .map(|_| "Posizione eliminata.".to_string()),
            ConfirmAction::DeleteScheduled(id) => app
                .db
                .delete_scheduled(*id)
                .map(|_| "Scadenza eliminata.".to_string()),
            ConfirmAction::RegisterScheduled(id) => app.register_scheduled(*id),
            ConfirmAction::PayLoanInstallment => app.pay_loan_installment(),
            ConfirmAction::DeleteInvoice(id) => app
                .db
                .delete_invoice(*id)
                .map(|_| "Fattura eliminata.".to_string()),
            ConfirmAction::DeleteParty(id) => app
                .db
                .delete_party(*id)
                .map(|_| "Soggetto eliminato dalla rubrica.".to_string()),
            ConfirmAction::DeleteInvestment(id) => app.delete_investment(*id),
            ConfirmAction::ResetSeed => {
                app.reset_to_seed();
                return false;
            }
        };
        match result {
            Ok(msg) => {
                app.reload();
                app.notify(msg);
            }
            Err(err) => app.notify(format!("Operazione non riuscita: {err}")),
        }
        return false;
    }
    open
}

#[allow(dead_code)]
fn _unused(_: NaiveDate) {}

// ---------------------------------------------------------------------------
// Finestre del menu File e Strumenti: nuovo file, password, stampante,
// assegni, preferiti, trova e sostituisci, consigli, servizi in linea.
// ---------------------------------------------------------------------------

/// Form della finestra "Nuovo file".
#[derive(Default)]
pub struct NewFileForm {
    pub name: String,
}

/// Form della finestra "Password", guidata dai template originali 12041
/// (password corrente) e 12042 (nuova password).
#[derive(Default)]
pub struct PasswordForm {
    pub current: String,
    pub new: String,
    pub confirm: String,
    stage: u8,
    template: Option<TemplateDialogForm>,
}

/// Stato della finestra "Stampa assegni".
pub struct PrintChequesForm {
    pub selected: Vec<i64>,
    pub first_number: u32,
    initialized: bool,
}

impl Default for PrintChequesForm {
    fn default() -> Self {
        PrintChequesForm {
            selected: Vec::new(),
            first_number: 0,
            initialized: false,
        }
    }
}

/// Preferiti > Scegli conti preferiti.
fn show_favorites(ctx: &egui::Context, app: &mut MoneyApp, list: &mut Vec<Page>) -> bool {
    let mut open = true;
    let mut apply = false;
    window("Scegli conti preferiti", 430.0).show(ctx, |ui| {
        ui.set_width(400.0);
        ui.label(
            RichText::new("Le pagine selezionate compaiono nel menu Preferiti e nella barra laterale.")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
            for (page, _, label) in Page::NAV {
                let mut on = list.contains(&page);
                if ui.checkbox(&mut on, label).changed() {
                    if on {
                        if !list.contains(&page) {
                            list.push(page);
                        }
                    } else {
                        list.retain(|p| *p != page);
                    }
                }
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if apply {
        app.set_favorites(list.clone());
    }
    open
}

/// File > Nuovo > Nuovo file.
/// Password di un `.mny` protetto: usa il template originale `mnyagent` 136
/// («Per continuare, digitare la password di Money.»), non una finestra
/// inventata.
pub struct MnyPasswordForm {
    pub path: std::path::PathBuf,
    template: Option<TemplateDialogForm>,
}

impl MnyPasswordForm {
    pub fn new(path: std::path::PathBuf) -> Self {
        MnyPasswordForm {
            template: template_dialog::find("mnyagent", 136).map(TemplateDialogForm::new),
            path,
        }
    }
}

/// Chiede la password di un archivio `.mny` e, se è corretta, importa.
fn show_mny_password(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    form: &mut MnyPasswordForm,
) -> bool {
    let Some(template) = template_dialog::find("mnyagent", 136) else {
        return false;
    };
    let Some(active) = form.template.as_mut() else {
        return false;
    };
    let mut close = false;
    if !active.show(ctx, template, dialogs_catalog::DEFAULT_SCALE) {
        return false;
    }
    if let Some((button, _)) = active.take_button() {
        match button {
            2 => close = true,
            1 => {
                let password = active.text(1005);
                // Prima si verifica la password: un tentativo errato non deve
                // lasciare un'istantanea di Annulla né toccare l'archivio.
                match crate::mny::MnyDatabase::open_with_password(&form.path, Some(&password)) {
                    Ok(_) => {
                        app.push_undo("importazione .mny");
                        match crate::mny::import_mny_with_password(
                            &mut app.db,
                            &form.path,
                            Some(password.as_str()),
                        ) {
                            Ok(report) => {
                                app.import_report = Some(report.clone());
                                app.period = super::app::Period::All;
                                app.reload();
                                app.dialog = Some(Dialog::Import(report));
                                return false;
                            }
                            Err(err) => active.status = err.to_string(),
                        }
                    }
                    Err(err) => active.status = err.to_string(),
                }
            }
            _ => {}
        }
    }
    !close
}

fn show_new_file(ctx: &egui::Context, app: &mut MoneyApp, form: &mut NewFileForm) -> bool {
    let mut open = true;
    let mut error: Option<String> = None;
    window("Nuovo file", 420.0).show(ctx, |ui| {
        ui.set_width(392.0);
        ui.label(
            RichText::new(
                "Crea un archivio vuoto: nessun conto, nessuna operazione, nessun dato di esempio. \
                 Il file viene salvato nella cartella dati dell'applicazione.",
            )
            .size(11.0)
            .color(MUTED),
        );
        ui.add_space(8.0);
        egui::Grid::new("newfile_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Nome del file");
                ui.add(
                    egui::TextEdit::singleline(&mut form.name)
                        .desired_width(240.0)
                        .hint_text("es. Bilancio 2027"),
                );
                ui.end_row();
            });
        if let Some(msg) = &error {
            ui.add_space(4.0);
            ui.label(RichText::new(msg).size(11.0).color(theme::RED));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Crea", 92.0).clicked() {
                match app.new_file(&form.name) {
                    Ok(()) => open = false,
                    Err(err) => error = Some(err.to_string()),
                }
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    open
}

/// File > Password.
fn show_password(ctx: &egui::Context, app: &mut MoneyApp, form: &mut PasswordForm) -> bool {
    // Il flusso originale è in due finestre: prima la password corrente
    // (12041), poi la nuova (12042). Se l'archivio non è protetto si parte
    // direttamente dalla nuova; una casella vuota rimuove la protezione.
    if form.template.is_none() {
        form.stage = if app.has_password() { 0 } else { 1 };
        let id = if form.stage == 0 { 12041 } else { 12042 };
        form.template = template_dialog::find("mnyob99", id).map(TemplateDialogForm::new);
        if form.template.is_none() {
            return false;
        }
    }
    let mut close = false;
    let mut next: Option<TemplateDialogForm> = None;
    let mut error: Option<String> = None;
    if let Some(active) = form.template.as_mut() {
        let id = if form.stage == 0 { 12041 } else { 12042 };
        let Some(template) = template_dialog::find("mnyob99", id) else {
            return false;
        };
        if !active.show(ctx, template, dialogs_catalog::DEFAULT_SCALE) {
            close = true;
        }
        if let Some((button, _)) = active.take_button() {
            match button {
                2 => close = true,
                1 => {
                    let text = active.text(16423);
                    if form.stage == 0 {
                        if app.unlock(&text) {
                            form.stage = 1;
                            next = template_dialog::find("mnyob99", 12042)
                                .map(TemplateDialogForm::new);
                        } else {
                            error = Some("Password attuale errata.".into());
                        }
                    } else {
                        if text.is_empty() {
                            app.set_password(None);
                        } else {
                            app.set_password(Some(&text));
                        }
                        close = true;
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(next) = next {
        form.template = Some(next);
    }
    if let Some(message) = error {
        if let Some(active) = form.template.as_mut() {
            active.status = message;
        }
    }
    !close
}

/// File > Imposta stampante.
fn show_printer(ctx: &egui::Context, app: &mut MoneyApp, settings: &mut PrinterSettings) -> bool {
    let mut open = true;
    let mut apply = false;
    window("Imposta stampante", 460.0).show(ctx, |ui| {
        ui.set_width(430.0);
        ui.label(
            RichText::new(
                "Le stampe dell'applicazione sono PDF: formato, orientamento e margine \
                 si applicano a rendiconti, fatture e assegni.",
            )
            .size(11.0)
            .color(MUTED),
        );
        ui.add_space(8.0);
        egui::Grid::new("printer_grid")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                row_label(ui, "Formato carta");
                egui::ComboBox::from_id_salt("printer_paper")
                    .selected_text(PrinterSettings::PAPERS[settings.paper].0)
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for (i, (name, _, _)) in PrinterSettings::PAPERS.iter().enumerate() {
                            ui.selectable_value(&mut settings.paper, i, *name);
                        }
                    });
                ui.end_row();
                row_label(ui, "Orientamento");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut settings.landscape, false, "Verticale");
                    ui.radio_value(&mut settings.landscape, true, "Orizzontale");
                });
                ui.end_row();
                row_label(ui, "Margine");
                ui.add(
                    egui::DragValue::new(&mut settings.margin)
                        .range(12.0..=110.0)
                        .speed(1.0)
                        .suffix(" pt"),
                );
                ui.end_row();
                row_label(ui, "Dopo il salvataggio");
                ui.checkbox(
                    &mut settings.print_after_save,
                    "Invia il PDF alla stampante predefinita",
                );
                ui.end_row();
            });
        ui.add_space(8.0);
        let (w, h, m) = settings.geometry();
        ui.label(
            RichText::new(format!(
                "Foglio {w:.0} × {h:.0} pt, area utile {:.0} × {:.0} pt",
                w - m * 2.0,
                h - m * 2.0
            ))
            .size(11.0)
            .color(MUTED),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if apply {
        app.printer = settings.clone();
        app.printer.save(&app.db);
        app.notify(format!("Stampante: {}", app.printer.summary()));
    }
    open
}

/// File > Imposta assegni.
fn show_cheque_setup(ctx: &egui::Context, app: &mut MoneyApp, settings: &mut ChequeSettings) -> bool {
    let mut open = true;
    let mut apply = false;
    let mut start = settings.start_number.to_string();
    window("Imposta assegni", 430.0).show(ctx, |ui| {
        ui.set_width(400.0);
        ui.label(
            RichText::new(
                "Intestazione stampata sui moduli e numero del primo assegno del libretto.",
            )
            .size(11.0)
            .color(MUTED),
        );
        ui.add_space(8.0);
        egui::Grid::new("cheque_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Banca");
                ui.add(
                    egui::TextEdit::singleline(&mut settings.bank).desired_width(240.0),
                );
                ui.end_row();
                row_label(ui, "Intestatario");
                ui.add(
                    egui::TextEdit::singleline(&mut settings.holder).desired_width(240.0),
                );
                ui.end_row();
                row_label(ui, "Conto / IBAN");
                ui.add(
                    egui::TextEdit::singleline(&mut settings.account).desired_width(240.0),
                );
                ui.end_row();
                row_label(ui, "Primo numero");
                ui.add(egui::TextEdit::singleline(&mut start).desired_width(90.0));
                ui.end_row();
                row_label(ui, "Memo predefinito");
                ui.add(egui::TextEdit::singleline(&mut settings.memo).desired_width(240.0));
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                if let Ok(n) = start.trim().parse::<u32>() {
                    settings.start_number = n.max(1);
                }
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if apply {
        for (key, value) in settings.to_pairs() {
            let _ = app.db.set_setting(&key, &value);
        }
        app.cheques = settings.clone();
        app.notify("Impostazioni degli assegni salvate.");
    }
    open
}

/// File > Stampa assegni.
fn show_print_cheques(ctx: &egui::Context, app: &mut MoneyApp, form: &mut PrintChequesForm) -> bool {
    let mut open = true;
    let account = app.selected_account;
    let candidates: Vec<TransactionView> = app
        .db
        .transactions(&TxFilter {
            account_id: account,
            ..Default::default()
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|v| !v.tx.number.trim().is_empty() && v.tx.amount.cents() < 0)
        .collect();
    if !form.initialized {
        form.initialized = true;
        form.first_number = app.cheques.start_number;
        form.selected = candidates.iter().map(|v| v.tx.id).collect();
    }
    let mut first = form.first_number.to_string();
    let mut print = false;
    window("Stampa assegni", 520.0).show(ctx, |ui| {
        ui.set_width(490.0);
        ui.label(
            RichText::new(
                "Operazioni con un numero d'assegno nel registro del conto selezionato.",
            )
            .size(11.0)
            .color(MUTED),
        );
        ui.add_space(6.0);
        egui::Frame::NONE
            .fill(theme::PANEL)
            .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    egui::Grid::new("cheque_rows")
                        .num_columns(4)
                        .spacing([10.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for h in ["", "N.", "Data", "Importo"] {
                                ui.label(RichText::new(h).size(10.5).strong().color(MUTED));
                            }
                            ui.end_row();
                            for v in &candidates {
                                let mut checked = form.selected.contains(&v.tx.id);
                                if ui.checkbox(&mut checked, "").changed() {
                                    if checked {
                                        form.selected.push(v.tx.id);
                                    } else {
                                        form.selected.retain(|id| *id != v.tx.id);
                                    }
                                }
                                ui.label(RichText::new(&v.tx.number).size(11.0));
                                ui.label(
                                    RichText::new(v.tx.date.format("%d/%m/%Y").to_string())
                                        .size(11.0),
                                );
                                ui.label(RichText::new(app.fmt(v.tx.amount)).size(11.0));
                                ui.end_row();
                            }
                            if candidates.is_empty() {
                                ui.label("");
                                ui.label(
                                    RichText::new(
                                        "Nessuna operazione con numero d'assegno: aggiungerlo nella \
                                         finestra dell'operazione (campo Numero).",
                                    )
                                    .size(11.0)
                                    .color(MUTED),
                                );
                                ui.label("");
                                ui.label("");
                                ui.end_row();
                            }
                        });
                });
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Primo numero").size(11.0));
            ui.add(egui::TextEdit::singleline(&mut first).desired_width(80.0));
            ui.label(
                RichText::new(format!("{} selezionati", form.selected.len()))
                    .size(11.0)
                    .color(MUTED),
            );
        });
        if !candidates.is_empty() {
            ui.label(
                RichText::new("Numerazione progressiva: al primo assegno viene assegnato il numero indicato.")
                    .size(10.5)
                    .color(MUTED),
            );
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can_print = !form.selected.is_empty();
            if ui.add_enabled(can_print, egui::Button::new("Stampa")).clicked() {
                print = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if print {
        if let Ok(n) = first.trim().parse::<u32>() {
            form.first_number = n.max(1);
        }
        let ids = form.selected.clone();
        match app.print_cheques(&ids, form.first_number) {
            Ok(_) => open = false,
            Err(err) => app.notify(format!("Stampa assegni non riuscita: {err}")),
        }
    }
    open
}

/// File > Imposta fattura: dati del cedente usati nell'intestazione del PDF.
fn show_invoice_setup(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    settings: &mut InvoiceSettings,
) -> bool {
    let mut open = true;
    let mut apply = false;
    window("Imposta fattura", 520.0).show(ctx, |ui| {
        ui.set_width(492.0);
        ui.label(
            RichText::new("Intestazione usata in tutte le fatture e note di credito emesse.")
                .size(10.5)
                .color(MUTED),
        );
        ui.add_space(6.0);
        egui::Grid::new("invoice_setup_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Ragione sociale");
                ui.add(egui::TextEdit::singleline(&mut settings.company).desired_width(310.0));
                ui.end_row();
                row_label(ui, "Indirizzo");
                ui.add(
                    egui::TextEdit::multiline(&mut settings.address)
                        .desired_width(310.0)
                        .desired_rows(3),
                );
                ui.end_row();
                row_label(ui, "Partita IVA");
                ui.add(egui::TextEdit::singleline(&mut settings.vat).desired_width(180.0));
                ui.end_row();
                row_label(ui, "Codice fiscale");
                ui.add(egui::TextEdit::singleline(&mut settings.tax_code).desired_width(180.0));
                ui.end_row();
                row_label(ui, "IBAN");
                ui.add(egui::TextEdit::singleline(&mut settings.iban).desired_width(260.0));
                ui.end_row();
                row_label(ui, "Piè di pagina");
                ui.add(egui::TextEdit::singleline(&mut settings.footer).desired_width(360.0));
                ui.end_row();
                row_label(ui, "Pagamento a giorni");
                ui.add(
                    egui::DragValue::new(&mut settings.terms)
                        .range(0..=180)
                        .speed(1.0)
                        .suffix(" gg"),
                );
                ui.end_row();
            });
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "I giorni di pagamento sono proposti come scadenza quando si crea una nuova fattura.",
            )
            .size(10.0)
            .color(MUTED),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 88.0).clicked() {
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 88.0).clicked() {
                open = false;
            }
        });
    });
    if apply {
        app.invoice_settings = settings.clone();
        app.invoice_settings.save(&app.db);
        app.notify("Dati della fattura salvati.");
    }
    open
}

/// Strumenti > Trova e sostituisci.
fn show_find_replace(ctx: &egui::Context, app: &mut MoneyApp, form: &mut FindReplaceForm) -> bool {
    let mut open = true;
    window("Trova e sostituisci", 470.0).show(ctx, |ui| {
        ui.set_width(442.0);
        egui::Grid::new("find_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                row_label(ui, "Cerca");
                ui.add(egui::TextEdit::singleline(&mut form.find).desired_width(280.0));
                ui.end_row();
                row_label(ui, "Sostituisci con");
                ui.add(egui::TextEdit::singleline(&mut form.replace).desired_width(280.0));
                ui.end_row();
                row_label(ui, "Campo");
                egui::ComboBox::from_id_salt("find_target")
                    .selected_text(form.target().label())
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for (i, target) in FindReplaceForm::TARGETS.iter().enumerate() {
                            ui.selectable_value(&mut form.target, i, target.label());
                        }
                    });
                ui.end_row();
                row_label(ui, "Opzioni");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut form.case_sensitive, "Distingui maiuscole");
                    ui.checkbox(&mut form.whole_word, "Parola intera");
                });
                ui.end_row();
            });
        if let Some(n) = form.result {
            ui.add_space(6.0);
            ui.label(
                RichText::new(if n == 0 {
                    "Nessuna occorrenza trovata.".to_string()
                } else {
                    format!("{n} righe modificate.")
                })
                .size(11.0)
                .color(MUTED),
            );
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let ready = !form.find.is_empty();
            if ui.add_enabled(ready, egui::Button::new("Sostituisci tutto")).clicked() {
                app.push_undo("Trova e sostituisci");
                match app.db.replace_text(
                    form.target(),
                    &form.find,
                    &form.replace,
                    form.case_sensitive,
                    form.whole_word,
                ) {
                    Ok(n) => {
                        form.result = Some(n);
                        app.reload();
                        app.notify(format!("{n} righe modificate in {}", form.target().label()));
                    }
                    Err(err) => app.notify(format!("Sostituzione non riuscita: {err}")),
                }
            }
            if theme::bevel_button(ui, "Chiudi", 92.0).clicked() {
                open = false;
            }
        });
    });
    open
}

/// Stato del dialogo «Colonne portafoglio» (`mpport` 25503).
///
/// La configurazione si modifica su una copia: «Annulla» lascia intatta la
/// vista, «OK» la salva nelle impostazioni.
pub struct PortfolioColumnsForm {
    pub view: PortfolioView,
    pub available_sel: Option<String>,
    pub shown_sel: Option<String>,
    /// «Posizioni decimali:» (controllo 2113): testo, convertito in numero
    /// solo confermando.
    pub decimals: String,
    pub status: String,
}

impl PortfolioColumnsForm {
    pub fn new(view: PortfolioView) -> Self {
        let available_sel = view.available().first().map(|c| c.key.to_string());
        let shown_sel = view.columns.first().cloned();
        let decimals = view.decimals.to_string();
        PortfolioColumnsForm { view, available_sel, shown_sel, decimals, status: String::new() }
    }

    /// Decimali digitati, con ripiego su quelli correnti se il campo non è un
    /// numero utilizzabile (0-6, come il controllo originale).
    pub fn parsed_decimals(&self) -> usize {
        self.decimals
            .trim()
            .parse::<usize>()
            .map(|d| d.min(6))
            .unwrap_or(self.view.decimals)
    }
}

/// Stato del dialogo «Raggruppamento» (`mpport` 25606).
pub struct PortfolioGroupingForm {
    pub grouping: Grouping,
}

impl PortfolioGroupingForm {
    pub fn new(grouping: Grouping) -> Self {
        PortfolioGroupingForm { grouping }
    }
}

/// Stato del dialogo «Budget automatico» (`mnyob99` 12115): intervallo di
/// date, arrotondamento e categorie da rifornire.
///
/// L'anteprima si calcola all'apertura e a ogni modifica dei campi, ma non
/// scrive nulla: solo «Nuovo» tocca l'archivio.
pub struct AutoBudgetForm {
    pub from: String,
    pub to: String,
    pub preset: usize,
    pub rounding: Rounding,
    pub scope: Scope,
    pub selected: std::collections::BTreeSet<i64>,
    /// Ultimo giorno con dati (o oggi, se l'archivio è più recente): è il
    /// punto di arrivo dei periodi precompilati.
    pub reference: NaiveDate,
    pub status: String,
}

impl AutoBudgetForm {
    /// Voci del controllo «Intervallo di date:» (id 16455).
    pub const PRESETS: [(&'static str, i32); 5] = [
        ("Ultimi 3 mesi", 3),
        ("Ultimi 6 mesi", 6),
        ("Ultimi 12 mesi", 12),
        ("Anno corrente", 0),
        ("Anno precedente", -1),
    ];

    /// Il periodo si misura sui dati dell'archivio, non sull'orologio: un
    /// archivio del 2000 non ha spese negli ultimi sei mesi di oggi, e un
    /// intervallo vuoto darebbe un budget di zero lire senza spiegazione.
    pub fn new(db: &crate::storage::Db) -> Self {
        let today = today();
        let reference = db
            .latest_transaction_month()
            .map(|month| month_bounds(&month).1)
            .map(|end| end.min(today))
            .unwrap_or(today);
        let mut form = AutoBudgetForm {
            from: String::new(),
            to: String::new(),
            preset: 1,
            rounding: Rounding::Thousand,
            scope: Scope::OnlyWithoutBudget,
            selected: std::collections::BTreeSet::new(),
            reference,
            status: String::new(),
        };
        form.apply_preset();
        form
    }

    /// Etichetta del periodo scelto, per il campo combinato.
    pub fn preset_label(index: usize) -> &'static str {
        Self::PRESETS
            .get(index)
            .map(|(label, _)| *label)
            .unwrap_or("Intervallo")
    }

    /// Ricava le due date dal periodo scelto, come faceva il pulsante
    /// «Utilizza dati disponibili da» dell'originale.
    pub fn apply_preset(&mut self) {
        let to = self.reference;
        let (from, to) = match self.preset {
            3 => (NaiveDate::from_ymd_opt(to.year(), 1, 1).unwrap_or(to), to),
            4 => {
                let year = to.year() - 1;
                (
                    NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(to),
                    NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(to),
                )
            }
            _ => {
                let months = [3, 6, 12][self.preset.min(2)] as i32;
                (months_before(to, months - 1), to)
            }
        };
        self.from = from.format("%d/%m/%Y").to_string();
        self.to = to.format("%d/%m/%Y").to_string();
    }

    /// Intervallo digitato, se le due date esistono e sono in ordine.
    pub fn range(&self) -> Option<(NaiveDate, NaiveDate)> {
        let from = parse_date(self.from.trim())?;
        let to = parse_date(self.to.trim())?;
        if from > to {
            return None;
        }
        Some((from, to))
    }
}

/// Primo giorno del mese che dista `months` mesi indietro da `date`.
fn months_before(date: NaiveDate, months: i32) -> NaiveDate {
    let index = date.year() * 12 + date.month() as i32 - 1 - months;
    NaiveDate::from_ymd_opt(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1)
        .unwrap_or(date)
}

/// Portafoglio > Colonne: elenco delle colonne disponibili e di quelle
/// visualizzate, con Aggiungi/Rimuovi, Sposta su/giù e Predefinite.
fn show_portfolio_columns(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    form: &mut PortfolioColumnsForm,
) -> bool {
    let mut open = true;
    let mut apply = false;
    window("Colonne portafoglio", 566.0).show(ctx, |ui| {
        ui.set_width(538.0);
        ui.label(
            RichText::new(
                "Nell'elenco a destra sono riportati i nomi delle colonne visualizzate nel \
                 Portafoglio. Aggiungere, rimuovere o spostare le colonne per cambiare \
                 l'aspetto dell'elenco.",
            )
            .size(10.5)
            .color(theme::TEXT),
        );
        // Due righe di testo introduttivo: senza questo margine l'elenco
        // «Colonne disponibili» si appoggia alla seconda riga.
        ui.add_space(12.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(170.0, 196.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.label(RichText::new("Colonne disponibili:").size(10.5).color(theme::TEXT));
                    egui::Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(egui::Margin::same(2))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("pv_available")
                                .auto_shrink([false, false])
                                .max_height(168.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(160.0);
                                    for column in form.view.available() {
                                        let selected = form.available_sel.as_deref()
                                            == Some(column.key);
                                        let response = ui
                                            .selectable_label(selected, column.label)
                                            .on_hover_text("Doppio clic per aggiungerla");
                                        if response.clicked() {
                                            form.available_sel = Some(column.key.to_string());
                                            form.shown_sel = None;
                                        }
                                        if response.double_clicked() && form.view.add(column.key) {
                                            form.available_sel = None;
                                        }
                                    }
                                });
                        });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(150.0, 196.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.add_space(20.0);
                    if theme::bevel_button(ui, "Aggiungi >>", 96.0).clicked() {
                        if let Some(key) = form.available_sel.clone() {
                            if form.view.add(&key) {
                                form.available_sel = None;
                                form.shown_sel = Some(key);
                            }
                        }
                    }
                    ui.add_space(4.0);
                    if theme::bevel_button(ui, "<< Rimuovi", 96.0).clicked() {
                        if let Some(key) = form.shown_sel.clone() {
                            if form.view.remove(&key) {
                                form.shown_sel = None;
                                form.available_sel = Some(key);
                            } else {
                                form.status =
                                    "L'ultima colonna non si può togliere: l'elenco resterebbe \
                                     vuoto."
                                        .into();
                            }
                        }
                    }
                    ui.add_space(4.0);
                    if theme::bevel_button(ui, "Sposta su", 96.0).clicked() {
                        if let Some(key) = form.shown_sel.clone() {
                            form.view.move_up(&key);
                        }
                    }
                    ui.add_space(4.0);
                    if theme::bevel_button(ui, "Sposta giù", 96.0).clicked() {
                        if let Some(key) = form.shown_sel.clone() {
                            form.view.move_down(&key);
                        }
                    }
                    ui.add_space(4.0);
                    if theme::bevel_button(ui, "Predefinite", 96.0).clicked() {
                        form.view.columns = portfolio_view::default_columns();
                        form.shown_sel = form.view.columns.first().cloned();
                        form.available_sel = form.view.available().first().map(|c| c.key.to_string());
                        form.status = "Colonne predefinite ripristinate.".into();
                    }
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(178.0, 196.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.label(
                        RichText::new("Colonne visualizzate:")
                            .size(10.5)
                            .color(theme::TEXT),
                    );
                    egui::Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(egui::Margin::same(2))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("pv_shown")
                                .auto_shrink([false, false])
                                .max_height(168.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(168.0);
                                    for column in form.view.shown() {
                                        let selected =
                                            form.shown_sel.as_deref() == Some(column.key);
                                        let response = ui
                                            .selectable_label(selected, column.label)
                                            .on_hover_text("Doppio clic per toglierla");
                                        if response.clicked() {
                                            form.shown_sel = Some(column.key.to_string());
                                            form.available_sel = None;
                                        }
                                        if response.double_clicked() && form.view.remove(column.key)
                                        {
                                            form.shown_sel = None;
                                        }
                                    }
                                });
                        });
                },
            );
        });

        ui.add_space(6.0);
        egui::Grid::new("pv_format")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                row_label(ui, "Allineamento:");
                egui::ComboBox::from_id_salt("pv_alignment")
                    .selected_text(form.view.alignment.label())
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for (label, mode) in Alignment::ALL {
                            ui.selectable_value(&mut form.view.alignment, mode, label);
                        }
                    });
                ui.end_row();
                row_label(ui, "Posizioni decimali:");
                ui.add(egui::TextEdit::singleline(&mut form.decimals).desired_width(60.0));
                ui.end_row();
            });
        if !form.status.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(&form.status).size(10.5).color(theme::MUTED));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
        // Invio sul pulsante predefinito ed Esc su Annulla, come ogni
        // finestra Windows: senza mouse la finestra resta usabile.
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            apply = true;
            open = false;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            open = false;
        }
    });
    if apply {
        form.view.decimals = form.parsed_decimals();
        app.portfolio_view = form.view.clone();
        app.portfolio_view.save(&app.db);
        app.notify(format!(
            "Colonne del portafoglio: {}",
            form.view
                .shown()
                .iter()
                .map(|c| c.label)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    open
}

/// Portafoglio > Raggruppamento: intestazioni per conto, tipo, valuta,
/// capitalizzazione, rischio o nessuna, come il template originale.
fn show_portfolio_grouping(
    ctx: &egui::Context,
    app: &mut MoneyApp,
    form: &mut PortfolioGroupingForm,
) -> bool {
    let mut open = true;
    let mut apply = false;
    window("Raggruppamento", 528.0).show(ctx, |ui| {
        ui.set_width(500.0);
        ui.label(
            RichText::new(
                "Verranno utilizzate le intestazioni selezionate. Selezionando una voce, le \
                 posizioni del portafoglio vengono divise in gruppi con il totale di ciascuno.",
            )
            .size(10.5)
            .color(theme::TEXT),
        );
        ui.add_space(6.0);
        ui.label(RichText::new("Tipi intestazione").size(10.5).strong());
        ui.add_space(2.0);
        for (label, description, mode, supported) in Grouping::ALL {
            let text = dialogs_catalog::strip_accel(label);
            let response = ui.add_enabled(
                supported,
                egui::RadioButton::new(form.grouping == mode, text),
            );
            if response.clicked() {
                form.grouping = mode;
            }
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                let colour = if supported { theme::MUTED } else { theme::BORDER };
                let note = if supported {
                    description.to_string()
                } else {
                    format!("{description} Dato non presente nell'archivio: voce disattivata.")
                };
                ui.label(RichText::new(note).size(10.0).color(colour));
            });
            ui.add_space(2.0);
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Predefinite", 100.0).clicked() {
                form.grouping = Grouping::None;
            }
            ui.add_space(12.0);
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                apply = true;
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            apply = true;
            open = false;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            open = false;
        }
    });
    if apply {
        app.portfolio_view.grouping = form.grouping;
        app.portfolio_view.save(&app.db);
        app.notify(format!(
            "Raggruppamento del portafoglio: {}.",
            form.grouping.label()
        ));
    }
    open
}

/// Quote mensili proposte per la configurazione corrente. Sta fuori dalla
/// finestra perché serve due volte: per l'anteprima e per la scrittura.
fn auto_budget_plan(
    db: &crate::storage::Db,
    form: &AutoBudgetForm,
    existing: &std::collections::HashSet<i64>,
) -> Vec<(i64, Money)> {
    let Some((from, to)) = form.range() else {
        return Vec::new();
    };
    let months = auto_budget::months_span(from, to);
    let rows = db.category_totals(from, to).unwrap_or_default();
    auto_budget::plan(&rows, months, form.rounding, |id| match form.scope {
        Scope::All => true,
        Scope::OnlyWithoutBudget => !existing.contains(&id),
        Scope::Selected => form.selected.contains(&id),
    })
}

/// Budget > Budget automatico (`mnyob99` 12115): le stesse quattro scelte
/// dell'originale — intervallo, arrotondamento, quali categorie — più
/// l'anteprima di quello che verrà scritto.
fn show_auto_budget(ctx: &egui::Context, app: &mut MoneyApp, form: &mut AutoBudgetForm) -> bool {
    let mut open = true;
    let mut apply = false;

    let categories: Vec<(i64, String)> = app
        .categories
        .iter()
        .filter(|c| c.kind == CategoryKind::Expense)
        .map(|c| (c.id, c.name.clone()))
        .collect();
    // Categorie che hanno già un budget nel mese visualizzato: è il criterio
    // della voce «Solo categorie senza budget».
    let existing: std::collections::HashSet<i64> = categories
        .iter()
        .filter(|(id, _)| {
            !app
                .db
                .budget_amount(*id, &app.month)
                .unwrap_or(Money::ZERO)
                .is_zero()
        })
        .map(|(id, _)| *id)
        .collect();

    let plan = auto_budget_plan(&app.db, form, &existing);
    let total = auto_budget::plan_total(&plan);

    window("Budget automatico", 500.0).show(ctx, |ui| {
        ui.set_width(472.0);
        ui.label(
            RichText::new(
                "La funzione Budget automatico utilizza i dati inseriti per determinare \
                 i budget delle categorie di spesa. Il budget viene scritto per il mese \
                 visualizzato e per gli undici successivi.",
            )
            .size(10.5)
            .color(TEXT),
        );
        ui.add_space(6.0);

        egui::Frame::NONE
            .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.label(RichText::new("Utilizza dati disponibili da").size(10.5).strong());
                ui.add_space(2.0);
                egui::Grid::new("ab_range")
                    .num_columns(4)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        row_label(ui, "Intervallo di date:");
                        let mut preset = form.preset;
                        egui::ComboBox::from_id_salt("ab_preset")
                            .selected_text(AutoBudgetForm::preset_label(form.preset))
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for (index, (label, _)) in AutoBudgetForm::PRESETS.iter().enumerate() {
                                    ui.selectable_value(&mut preset, index, *label);
                                }
                            });
                        if preset != form.preset {
                            form.preset = preset;
                            form.apply_preset();
                        }
                        ui.end_row();

                        row_label(ui, "Da:");
                        ui.add(egui::TextEdit::singleline(&mut form.from).desired_width(78.0));
                        row_label(ui, "A:");
                        ui.add(egui::TextEdit::singleline(&mut form.to).desired_width(78.0));
                        ui.end_row();
                    });
            });
        ui.add_space(6.0);

        // Due riquadri affiancati come nel template. Ognuno ha un layout
        // verticale proprio: dentro un `horizontal_top` i radio finirebbero
        // tutti sulla stessa riga, sovrapposti.
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(214.0, 140.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
            egui::Frame::NONE
                .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(196.0);
                    ui.label(RichText::new("Arrotondamento").size(10.5).strong());
                    ui.add_space(2.0);
                    for (label, mode) in Rounding::ALL {
                        if ui.radio(form.rounding == mode, label).clicked() {
                            form.rounding = mode;
                        }
                    }
                });
                },
            );
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(
                egui::vec2(250.0, 140.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
            egui::Frame::NONE
                .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(232.0);
                    ui.label(RichText::new("Nuovo budget per").size(10.5).strong());
                    ui.add_space(2.0);
                    for (label, mode) in Scope::ALL {
                        if ui.radio(form.scope == mode, label).clicked() {
                            form.scope = mode;
                        }
                    }
                    if form.scope == Scope::Selected {
                        egui::Frame::NONE
                            .fill(Color32::WHITE)
                            .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                            .inner_margin(egui::Margin::same(2))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("ab_categories")
                                    .max_height(120.0)
                                    .show(ui, |ui| {
                                        for (id, name) in &categories {
                                            let mut on = form.selected.contains(id);
                                            if ui.checkbox(&mut on, name).changed() {
                                                if on {
                                                    form.selected.insert(*id);
                                                } else {
                                                    form.selected.remove(id);
                                                }
                                            }
                                        }
                                    });
                            });
                    }
                });
                },
            );
        });

        ui.add_space(6.0);
        if form.range().is_none() {
            ui.label(
                RichText::new(
                    "Date non valide: usare il formato gg/mm/aaaa e un intervallo in ordine.",
                )
                .size(10.5)
                .color(RED),
            );
        } else {
            let months = form.range().map(|(f, t)| auto_budget::months_span(f, t)).unwrap_or(0);
            ui.label(
                RichText::new(format!(
                    "Anteprima: {} categorie · {} al mese · media su {} mesi.",
                    plan.len(),
                    app.fmt(total),
                    months
                ))
                .size(10.5)
                .color(NAVY),
            );
            if !plan.is_empty() {
                egui::ScrollArea::vertical()
                    .id_salt("ab_preview")
                    .max_height(110.0)
                    .show(ui, |ui| {
                        ui.set_max_width(452.0);
                        for (id, amount) in &plan {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.category_name(Some(*id)))
                                        .size(10.5)
                                        .color(TEXT),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(app.fmt(*amount)).size(10.5).strong(),
                                        );
                                    },
                                );
                            });
                        }
                    });
            }
        }
        if !form.status.is_empty() {
            ui.label(RichText::new(&form.status).size(10.5).color(MUTED));
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Nuovo", 92.0).clicked() {
                apply = true;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            apply = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            open = false;
        }
    });

    if apply {
        if form.range().is_none() {
            form.status = "Controllare le date: intervallo non valido.".into();
            return true;
        }
        if form.scope == Scope::Selected && form.selected.is_empty() {
            form.status = "Scegliere almeno una categoria da pianificare.".into();
            return true;
        }
        let plan = auto_budget_plan(&app.db, form, &existing);
        if plan.is_empty() {
            form.status = "Nessuna spesa nel periodo scelto: il budget è rimasto com'era."
                .into();
            return true;
        }
        let total = auto_budget::plan_total(&plan);
        app.push_undo("budget automatico");
        let mut written = 0usize;
        let mut failure = None;
        'outer: for (category_id, amount) in &plan {
            for step in 0..12 {
                let month = crate::model::shift_month(&app.month, step);
                if let Err(err) = app.db.set_budget(*category_id, &month, *amount) {
                    failure = Some(err);
                    break 'outer;
                }
            }
            written += 1;
        }
        app.reload();
        match failure {
            Some(err) => app.notify(format!("Scrittura del budget non riuscita: {err}")),
            None => app.notify(format!(
                "Budget automatico: {} categorie, {} al mese per 12 mesi da {}.",
                written,
                app.fmt(total),
                crate::model::month_name(&app.month)
            )),
        }
        open = false;
    }
    open
}

/// Strumenti > Personalizza i Consigli di Money.
fn show_advice(ctx: &egui::Context, app: &mut MoneyApp, settings: &mut AdviceSettings) -> bool {
    let mut open = true;
    window("Personalizza i Consigli di Money", 440.0).show(ctx, |ui| {
        ui.set_width(410.0);
        ui.label(
            RichText::new("Scegliere in quali pagine mostrare i suggerimenti automatici.")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(8.0);
        ui.checkbox(&mut settings.portfolio, "Portafoglio: concentrazione e costi");
        ui.checkbox(&mut settings.home, "Panoramica: promemoria e scadenze");
        ui.checkbox(&mut settings.budget, "Budget: scostamenti dal preventivo");
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                app.advice = settings.clone();
                app.advice.save(&app.db);
                app.notify("Consigli aggiornati.");
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    open
}

/// Strumenti > Opzioni: valuta, dettaglio delle pagine, stampa e archivio.
fn show_options(ctx: &egui::Context, app: &mut MoneyApp) -> bool {
    let mut open = true;
    let mut go_printer = false;
    let mut currency = app.settings_currency.clone();
    let db_path = app.db_path.display().to_string();
    let has_password = app.has_password();
    let printer = app.printer.summary();
    window("Opzioni", 520.0).show(ctx, |ui| {
        ui.set_width(492.0);
        egui::Grid::new("options_grid")
            .num_columns(2)
            .spacing([14.0, 10.0])
            .show(ui, |ui| {
                row_label(ui, "Valuta di visualizzazione");
                egui::ComboBox::from_id_salt("opt_currency")
                    .selected_text(currency.clone())
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for c in ["ITL", "EUR", "USD"] {
                            ui.selectable_value(&mut currency, c.to_string(), c);
                        }
                    });
                ui.end_row();

                row_label(ui, "Dettaglio delle pagine");
                ui.horizontal(|ui| {
                    for (i, label) in ["Base", "Completa", "Personalizzata"].iter().enumerate() {
                        if ui.radio(app.view_mode == i, *label).clicked() {
                            app.view_mode = i;
                            let _ = app.db.set_setting("view_mode", &i.to_string());
                        }
                    }
                });
                ui.end_row();

                row_label(ui, "Stampa");
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&printer).size(11.0).color(MUTED));
                    if ui.button("Imposta...").clicked() {
                        go_printer = true;
                    }
                });
                ui.end_row();

                row_label(ui, "Password");
                ui.label(
                    RichText::new(if has_password {
                        "Impostata"
                    } else {
                        "Nessuna"
                    })
                    .size(11.0)
                    .color(MUTED),
                );
                ui.end_row();

                row_label(ui, "Archivio");
                ui.add(egui::Label::new(RichText::new(&db_path).size(10.5).color(MUTED)).wrap());
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "Tutte le impostazioni sono salvate nell'archivio e vengono ripristinate al \
                 prossimo avvio. Nessuna connessione a Internet è richiesta né effettuata.",
            )
            .size(10.5)
            .color(MUTED),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "OK", 92.0).clicked() {
                if currency != app.settings_currency {
                    app.settings_currency = currency.clone();
                    let _ = app.db.set_setting("base_currency", &currency);
                    app.reload();
                }
                open = false;
            }
            if theme::bevel_button(ui, "Annulla", 92.0).clicked() {
                open = false;
            }
        });
    });
    if go_printer {
        app.dialog = Some(Dialog::Printer(app.printer.clone()));
        return false;
    }
    open
}

/// Strumenti > Servizi in linea.
fn show_online(ctx: &egui::Context) -> bool {
    let mut open = true;
    window("Servizi in linea", 470.0).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.label(
            RichText::new("Money funziona interamente offline")
                .size(13.0)
                .strong(),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "I servizi originali (MSN Investor, sincronizzazione bancaria, contenuti \
                 via Internet) non esistono più: i server Microsoft sono stati chiusi.\n\n\
                 Al loro posto, con la stessa funzione di prima: le quotazioni arrivano da \
                 Yahoo Finance (Strumenti > Aggiorna quotazioni), oppure si digitano a mano \
                 nella stessa finestra; gli estratti conto si importano in OFX/QFX dalla voce \
                 File > Importa. L'applicazione non invia dati: scarica soltanto il prezzo \
                 del simbolo richiesto.",
            )
            .size(11.5),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::bevel_button(ui, "Chiudi", 92.0).clicked() {
                open = false;
            }
        });
    });
    open
}

impl Dialog {
    /// Chiave stabile dell'argomento di guida pertinente alla finestra.
    /// F1 apre direttamente questa pagina, come la guida contestuale del 1999.
    pub fn help_topic(&self) -> &'static str {
        let key = match self {
            Dialog::Transaction(_) => "transaction",
            Dialog::Split(_) => "split",
            Dialog::Account(_) => "account",
            Dialog::AccountWizard(_) => "account",
            Dialog::Category(_) => "category",
            Dialog::Holding(_) => "holding",
            Dialog::Budget(_) => "budget",
            Dialog::Scheduled(_) => "scheduled",
            Dialog::Reconcile(_) => "reconcile",
            Dialog::LoanSetup(_) => "loan_setup",
            Dialog::NewLoan(_) => "new_loan",
            Dialog::LoanAdjust(_) => "loan_adjust",
            Dialog::Invest(_) => "invest",
            Dialog::InvestWizard(_) => "invest",
            Dialog::Security(_) => "security",
            Dialog::Quotes(_) => "quotes",
            Dialog::ReportPrint(_) => "report_print",
            Dialog::ReportSetup(_) => "report_setup",
            Dialog::ReportPreset(_) => "report_setup",
            Dialog::PrintPreview(_) => "print_preview",
            Dialog::Party(_) => "party",
            Dialog::Invoice(_) => "invoice",
            Dialog::Favorites(_) => "favorites",
            Dialog::NewFile(_) => "new_file",
            Dialog::Password(_) => "password",
            Dialog::Printer(_) => "printer",
            Dialog::ChequeSetup(_) => "cheque_setup",
            Dialog::InvoiceSetup(_) => "invoice",
            Dialog::PrintCheques(_) => "print_cheques",
            Dialog::FindReplace(_) => "find_replace",
            Dialog::Advice(_) => "advice",
            Dialog::Online => "online",
            Dialog::Options => "options",
            Dialog::About => "about",
            Dialog::TemplateCatalog(_) => "overview",
            Dialog::PortfolioColumns(_) => "portfolio_columns",
            Dialog::PortfolioGrouping(_) => "portfolio_grouping",
            Dialog::AutoBudget(_) => "budget",
            Dialog::MnyPassword(_) => "import",
            Dialog::Import(_) => "import",
            Dialog::Confirm { .. } => "confirm",
        };
        crate::help::topic_for_dialog(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Db;
    use crate::ui::app::{ReportRow, ReportSection};

    #[test]
    fn prezzi_movimenti_guidati_mantengono_i_millesimi() {
        let security = Security {
            id: 1, symbol: "T".into(), name: "Test".into(), kind: "fondo".into(),
            price: Price::from_milli(13_878), prev_close: Price::ZERO, prev_year_close: Price::ZERO,
        };
        let direct = InvestForm::new(Some(1), &[security.clone()], 0);
        let mut wizard = InvestWizardForm::new(Some(1), &[security]);
        assert_eq!(direct.price, "13,878");
        assert_eq!(wizard.price, "13,878");
        wizard.shares = "72".into();
        assert_eq!(wizard_amount(&wizard).0, Money::from_cents(-99_922));
        wizard.buy = false;
        assert_eq!(wizard_amount(&wizard).0, Money::from_cents(99_922));
    }

    /// La procedura guidata traduce i campi dei template 134/136 in un
    /// conto completo, compresi situazione fiscale e data di acquisto.
    #[test]
    fn procedura_guidata_conto_conserva_i_campi_originali() {
        let mut form = AccountWizardForm::new();
        form.name = "  Conto famiglia  ".into();
        form.kind = 2;
        form.currency = "EUR".into();
        form.taxable = true;
        form.purchase = "15/03/2020".into();
        form.institution = " Banca Nazionale ".into();
        form.number = " 12345 ".into();
        form.opening = "1.234,56".into();
        let account = form.account();
        assert_eq!(account.name, "Conto famiglia");
        assert_eq!(account.kind, AccountKind::CreditCard);
        assert_eq!(account.currency, "EUR");
        assert!(account.taxable);
        assert_eq!(
            account.purchased_on,
            NaiveDate::from_ymd_opt(2020, 3, 15)
        );
        assert_eq!(account.institution, "Banca Nazionale");
        assert_eq!(account.number, "12345");
        assert_eq!(account.opening_balance, Money::from_cents(123_456));
    }

    /// L'anteprima spezza il registro su più fogli e ripete il titolo di
    /// sezione: le righe non si perdono e il conteggio dei fogli è esatto.
    #[test]
    fn anteprima_spezza_le_pagine() {
        let mut page = super::super::app::ReportPage {
            title: "REGISTRO".into(),
            subtitle: String::new(),
            sections: Vec::new(),
        };
        let mut section = ReportSection {
            heading: "OPERAZIONI".into(),
            ..Default::default()
        };
        for i in 0..60 {
            section.rows.push(ReportRow {
                cells: vec![format!("Riga {i}")],
                strong: false,
            });
        }
        page.sections.push(section);
        let chunks = preview_breaks(&page, 26);
        assert_eq!(chunks.len(), 3, "60 righe + intestazione = 3 fogli");
        assert_eq!(chunks[0][0], (0, None), "il primo foglio deve avere il titolo");
        assert_eq!(
            chunks.iter().map(|c| c.len()).sum::<usize>(),
            61,
            "nessuna riga deve sparire nella divisione"
        );
    }

    /// «Colonne portafoglio»: la selezione di partenza è la prima voce dei due
    /// elenchi e il campo dei decimali accetta solo 0-6.
    #[test]
    fn dialogo_colonne_parte_dai_valori_della_vista() {
        let mut view = PortfolioView::default();
        view.add("kind");
        let mut form = PortfolioColumnsForm::new(view.clone());
        assert_eq!(form.available_sel.as_deref(), form.view.available().first().map(|c| c.key));
        assert_eq!(form.shown_sel.as_deref(), Some("account"));
        assert!(form.view.has("kind"));

        form.decimals = "3".into();
        assert_eq!(form.parsed_decimals(), 3);
        form.decimals = "9".into();
        assert_eq!(form.parsed_decimals(), 6, "massimo sei decimali");
        form.decimals = "due".into();
        assert_eq!(form.parsed_decimals(), view.decimals, "testo non numerico");
    }

    /// «Raggruppamento»: le sei voci del template, due disattivate ma visibili.
    #[test]
    fn dialogo_raggruppamento_elenca_le_sei_voci_originali() {
        let form = PortfolioGroupingForm::new(Grouping::Account);
        assert_eq!(form.grouping, Grouping::Account);
        assert_eq!(Grouping::ALL.len(), 6);
        assert_eq!(Grouping::Account.label(), "Nome conto");
        assert!(Grouping::None.description().contains("senza intestazione"));
        assert!(Grouping::ALL.iter().any(|(_, _, mode, ok)| *mode == Grouping::Risk && !ok));
    }

    /// «Budget automatico»: i periodi precompilati danno un intervallo in
    /// ordine e le date scritte a mano vengono lette come gg/mm/aaaa.
    #[test]
    fn dialogo_budget_automatico_precompila_i_periodi() {
        let db = Db::memory(false).unwrap();
        let mut form = AutoBudgetForm::new(&db);
        assert_eq!(form.preset, 1, "sei mesi come periodo predefinito");
        let (from, to) = form.range().expect("intervallo valido");
        assert!(from <= to);
        // Il periodo finisce con i dati, non con l'orologio: l'archivio di
        // esempio è del 2000.
        assert_eq!(to, form.reference);
        assert!(to <= today());

        form.preset = 3;
        form.apply_preset();
        let (from, to) = form.range().expect("anno corrente");
        assert_eq!(from, NaiveDate::from_ymd_opt(to.year(), 1, 1).unwrap());

        form.from = "31/02/2026".into();
        assert!(form.range().is_none(), "data inesistente");
        form.from = "01/03/2026".into();
        form.to = "28/02/2026".into();
        assert!(form.range().is_none(), "intervallo rovesciato");
        form.to = "31/03/2026".into();
        assert!(form.range().is_some());
    }
}
