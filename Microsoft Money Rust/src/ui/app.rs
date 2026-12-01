//! ui/app.rs — stato applicativo, barra menu, toolbar, navigazione, dispatch.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

use chrono::NaiveDate;
use eframe::egui::{
    self, pos2, Align, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Vec2,
};

use crate::engine::auth;
use crate::engine::auto_budget::{self, Rounding, Scope};
use crate::engine::cheques::{self, ChequeSettings};
use crate::engine::investments;
use crate::engine::invoices as vat;
use crate::engine::loans::{self, LoanMethod, LoanParams};
use crate::engine::portfolio_view::PortfolioView;
use crate::engine::quotes;
use crate::engine::reports::{self, CashFlowMonth, IncomeStatement, NetWorth, NetWorthPoint, TaxSummary};
use crate::pdf::{truncate_to_width, wrap as wrap_text, PdfDoc};
use crate::mny::{self, ImportReport};
use crate::model::*;
use crate::money::{format_money, Money, Price};
use crate::storage::{self, Db};

use super::dialogs::{ConfirmAction, Dialog, LoanFormState, PreviewKind};
use super::session::{
    AdviceSettings, FindReplaceForm, InvoiceSettings, PrintStyle, PrinterSettings, ReportPreset,
};
use super::theme::{self, *};
use super::{views, views_more};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Accounts,
    Register,
    Scheduled,
    Transactions,
    Categories,
    Budget,
    Portfolio,
    Investments,
    Loans,
    Invoices,
    Reports,
    Tools,
    Help,
}

impl Page {
    pub const NAV: [(Page, &'static str, &'static str); 14] = [
        (Page::Home, "", "Panoramica"),
        (Page::Accounts, "", "Elenco dei conti"),
        (Page::Register, "", "Registro dei conti"),
        (Page::Scheduled, "", "Scadenze"),
        (Page::Transactions, "", "Operazioni"),
        (Page::Categories, "", "Categorie"),
        (Page::Budget, "", "Budget"),
        (Page::Portfolio, "", "Portafoglio"),
        (Page::Investments, "", "Investimenti"),
        (Page::Loans, "", "Prestiti"),
        (Page::Invoices, "", "Fatture e IVA"),
        (Page::Reports, "", "Rendiconti"),
        (Page::Tools, "", "Strumenti"),
        (Page::Help, "", "Guida"),
    ];

    /// Nome stabile usato per Preferiti e cronologia salvati nel database.
    pub fn key(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Accounts => "Accounts",
            Page::Register => "Register",
            Page::Scheduled => "Scheduled",
            Page::Transactions => "Transactions",
            Page::Categories => "Categories",
            Page::Budget => "Budget",
            Page::Portfolio => "Portfolio",
            Page::Investments => "Investments",
            Page::Loans => "Loans",
            Page::Invoices => "Invoices",
            Page::Reports => "Reports",
            Page::Tools => "Tools",
            Page::Help => "Help",
        }
    }

    pub fn from_key(key: &str) -> Option<Page> {
        Page::NAV
            .iter()
            .find(|(p, _, _)| format!("{:?}", p).eq_ignore_ascii_case(key))
            .map(|(p, _, _)| *p)
    }

    pub fn area(self) -> theme::Area {
        match self {
            Page::Home => theme::Area::Home,
            Page::Accounts | Page::Register | Page::Transactions | Page::Categories => {
                theme::Area::Conti
            }
            Page::Scheduled => theme::Area::Pagamenti,
            Page::Portfolio | Page::Investments => theme::Area::Investimenti,
            Page::Invoices => theme::Area::Fatturazione,
            Page::Reports | Page::Budget => theme::Area::Rendiconti,
            Page::Loans | Page::Tools | Page::Help => theme::Area::Altro,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "Panoramica",
            Page::Accounts => "Elenco dei conti",
            Page::Register => "Registro dei conti",
            Page::Scheduled => "Scadenze e pagamenti",
            Page::Transactions => "Tutte le operazioni",
            Page::Categories => "Categorie",
            Page::Budget => "Budget",
            Page::Portfolio => "Portafoglio titoli",
            Page::Investments => "Investimenti",
            Page::Loans => "Prestiti e mutui",
            Page::Invoices => "Fatture e IVA",
            Page::Reports => "Rendiconti",
            Page::Tools => "Strumenti",
            Page::Help => "Guida in linea",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    All,
    Year,
    Month,
}

impl Period {
    pub fn label(self) -> &'static str {
        match self {
            Period::All => "Tutto",
            Period::Year => "Anno corrente",
            Period::Month => "Mese corrente",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportTab {
    Income,
    Worth,
    Flow,
    Tax,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    NewTransaction,
    NewAccount,
    NewCategory,
    NewHolding,
    NewInvestment(usize),
    NewSecurity,
    NewInvoice(usize),
    NewParty,
    NewBudget,
    NewScheduled,
    LoanSetup,
    NewLoan,
    AdjustLoan(usize),
    Reconcile,
    ImportMny,
    ImportQif,
    ImportOfx,
    /// File > Importa > Foglio di calcolo CSV.
    ImportCsv,
    ExportQif,
    ExportCsv,
    /// File > Esporta estratto conto OFX: file rileggibile da altri programmi.
    ExportOfx,
    /// Esporta il rendiconto corrente in un foglio di calcolo (SpreadsheetML).
    ExportExcel,
    /// File > Apri: apre un altro archivio senza chiudere l'applicazione.
    OpenArchive,
    /// File > Apri recente: percorso di un archivio usato di recente.
    OpenRecentArchive(PathBuf),
    /// File > Nuovo > Nuovo file: archivio vuoto, senza dati di esempio.
    NewFile,
    /// File > Password: imposta, cambia o toglie la password.
    Password,
    /// File > Imposta stampante.
    PrinterSetup,
    /// File > Imposta grafici e rendiconti (impostazioni di stampa dei rendiconti).
    ReportPageSetup,
    /// File > Anteprima di stampa.
    PrintPreview,
    /// Anteprima e stampa del registro del conto selezionato.
    PrintRegister,
    /// File > Imposta assegni.
    CheckSetup,
    /// File > Stampa assegni.
    PrintChecks,
    /// Modifica > Annulla.
    Undo,
    Cut,
    Copy,
    Paste,
    /// Vai a > Indietro / Avanti.
    Back,
    Forward,
    /// Preferiti > Aggiungi a preferiti / Scegli conti preferiti.
    AddFavorite,
    ChooseFavorites,
    /// Strumenti > Trova e sostituisci.
    FindReplace,
    /// Strumenti > Aggiorna quotazioni (Yahoo Finance o prezzo a mano).
    UpdateQuotes,
    /// Strumenti > Personalizza i Consigli di Money.
    AdviceSettings,
    /// Strumenti > Servizi in linea: stato della modalità offline.
    OnlineServices,
    /// ? > argomento della guida per titolo.
    HelpTopic(&'static str),
    /// File > Imposta fattura: dati del cedente usati nell'intestazione.
    InvoiceSetup,
    /// Pannello laterale > Visualizza: Base, Completa, Personalizzata.
    SetViewMode(usize),
    /// File > Stampa fattura: stampa l'ultima fattura in elenco.
    PrintInvoice,
    /// Strumenti > Opzioni.
    Options,
    /// Strumenti > Finestre originali: catalogo 1:1 dei template dei dialoghi.
    DialogCatalog,
    /// Portafoglio > Colonne: scelta e ordine delle colonne (`mpport` 25503).
    PortfolioColumns,
    /// Portafoglio > Raggruppamento: intestazioni dei gruppi (`mpport` 25606).
    PortfolioGrouping,
    /// Budget > Budget automatico: quote dai dati storici (`mnyob99` 12115).
    AutoBudget,
    /// File > Archivia: istantanea etichettata delle operazioni.
    Archive,
    /// File > Esporta nel Rendiconto fiscale.
    ExportTax,
    PrintReport,
    Backup,
    Restore,
    Reset,
    About,
    Help,
    Goto(Page),
    SelectAccount(i64),
    Close,
}

pub struct MoneyApp {
    pub db: Db,
    pub page: Page,
    pub accounts: Vec<Account>,
    pub categories: Vec<Category>,
    pub snapshot: Snapshot,
    pub selected_account: Option<i64>,
    pub views: Vec<TransactionView>,
    pub search: String,
    pub period: Period,
    pub month: String,
    pub month_income: Money,
    pub month_expense: Money,
    pub month_initialized: bool,
    pub budget_rows: Vec<CategoryTotal>,
    pub holdings: Vec<HoldingView>,
    pub securities: Vec<Security>,
    pub invest_book: investments::InvestBook,
    pub invest_account: Option<i64>,
    pub parties: Vec<Party>,
    pub invoices: Vec<Invoice>,
    pub invoice_tab: usize,
    pub vat_month: String,
    pub net_worth: NetWorth,
    pub income: Option<IncomeStatement>,
    /// Conto economico dello stesso intervallo nell'anno precedente.
    pub income_prev: Option<IncomeStatement>,
    pub cashflow: Vec<CashFlowMonth>,
    pub worth_trend: Vec<NetWorthPoint>,
    pub tax: Option<TaxSummary>,
    pub cat_totals: Vec<CategoryTotal>,
    pub report_year: i32,
    pub year_initialized: bool,
    pub report_tab: ReportTab,
    pub report_interval: usize,
    pub report_detail: bool,
    /// Mostra la colonna di confronto con l'anno precedente nei rendiconti.
    pub report_compare: bool,
    pub report_title: String,
    pub report_rename: bool,
    /// Colonna percentuale sul totale (Imposta grafici e rendiconti).
    pub report_show_percent: bool,
    /// Grafico a barre delle spese per categoria.
    pub report_graph: bool,
    /// Quante barre disegnare: 4, 8 o 12.
    pub report_bars: usize,
    /// Tipo di grafico: 0 barre, 1 torta, 2 linea.
    pub report_chart: usize,
    /// Filtro testuale sulle voci di entrata e spesa: i totali restano completi.
    pub report_filter: String,
    /// Nome del rendiconto salvato attualmente applicato.
    pub report_preset: Option<String>,
    /// Rendiconti personalizzati, riletti da `settings` all'avvio.
    pub report_presets: Vec<ReportPreset>,
    pub scheduled_view: usize,
    pub calendar_month: String,
    pub calendar_day: Option<NaiveDate>,
    pub loan: LoanFormState,
    pub loan_account_id: Option<i64>,
    pub loan_loaded_account: Option<i64>,
    pub loan_prepay: String,
    pub loan_reduce_payment: bool,
    pub converter_amount: String,
    pub converter_from: usize,
    pub converter_to: usize,
    pub converter_rate: String,
    pub dialog: Option<Dialog>,
    /// Download delle quotazioni in corso: il thread consegna qui il lotto.
    pub quotes_rx: Option<std::sync::mpsc::Receiver<quotes::QuoteBatch>>,
    pub selected_tx: Option<i64>,
    pub toast: Option<(String, Instant)>,
    pub status: String,
    pub import_report: Option<ImportReport>,
    pub budget_edits: HashMap<i64, String>,
    pub price_edits: HashMap<i64, String>,
    pub help_topic: usize,
    pub help_search: String,
    /// Pagina mostrata nell'anteprima di stampa (0 = prima).
    pub preview_page: usize,
    /// Argomento della guida aperto come finestra sopra un dialogo (F1).
    pub help_popup: Option<usize>,
    pub confirm_reset: bool,
    pub db_path: PathBuf,
    pub settings_currency: String,
    /// Cronologia di navigazione (Vai a > Indietro/Avanti) e sua posizione.
    pub history: Vec<Page>,
    pub history_pos: usize,
    /// Pagine aggiunte a Preferiti, persistite in `settings`.
    pub favorites: Vec<Page>,
    /// Istantanee per l'Annulla: etichetta e file, dalla più vecchia.
    pub undo_stack: Vec<(String, PathBuf)>,
    /// Cartella delle istantanee di Annulla, fissata alla creazione. Se si
    /// rileggesse `data_dir()` a ogni istantanea, un cambio di
    /// `MONEY2000RUST_HOME` a processo avviato sposterebbe i file di Annulla
    /// altrove; con due istanze nello stesso processo, poi, l'ultima a
    /// scrivere deciderebbe la cartella di tutte.
    pub snapshot_dir: PathBuf,
    undo_seq: u64,
    /// Operazione copiata o tagliata dagli appunti interni.
    pub clip: Option<Transaction>,
    /// Vero quando l'archivio è protetto da password e non è ancora sbloccato.
    pub locked: bool,
    /// Testo digitato nella schermata di sblocco (mai salvato).
    pub unlock_input: String,
    /// Dettaglio delle pagine: 0 Base, 1 Completa, 2 Personalizzata.
    pub view_mode: usize,
    pub find: FindReplaceForm,
    pub printer: PrinterSettings,
    pub cheques: ChequeSettings,
    pub advice: AdviceSettings,
    /// Dati del cedente per le fatture (File > Imposta fattura).
    pub invoice_settings: InvoiceSettings,
    /// Colonne, allineamento e raggruppamento del portafoglio, salvati in
    /// `settings` dalla finestra «Colonne portafoglio».
    pub portfolio_view: PortfolioView,
    /// Archivi aperti di recente (File > Apri recente), dal più recente.
    pub recent_archives: Vec<PathBuf>,
    pub last_reload: Instant,
    pub started: Instant,
    pub auto_close: Option<f32>,
}

/// Posizioni del portafoglio calcolate dal libro FIFO (aperture + movimenti).
/// `holding.id` resta 0 per le posizioni che non hanno una riga in `holdings`:
/// sono quelle nate da un movimento importato e non sono modificabili a mano.
fn book_holding_views(
    book: &investments::InvestBook,
    accounts: &[Account],
    securities: &[Security],
    openings: &[Holding],
) -> Vec<HoldingView> {
    let mut out = Vec::new();
    for p in &book.positions {
        if p.shares.abs() < 1e-9 && p.cost_basis.is_zero() {
            continue;
        }
        let Some(sec) = securities.iter().find(|s| s.id == p.security_id) else {
            continue;
        };
        let (market_value, gain) = p.market(sec.price);
        let gain_pct = if p.cost_basis.is_zero() {
            0.0
        } else {
            gain.units() / p.cost_basis.units() * 100.0
        };
        let date = p
            .lots
            .iter()
            .map(|l| l.date)
            .min()
            .or_else(|| NaiveDate::from_ymd_opt(1999, 1, 1));
        let id = openings
            .iter()
            .find(|h| h.account_id == p.account_id && h.security_id == p.security_id)
            .map(|h| h.id)
            .unwrap_or(0);
        out.push(HoldingView {
            holding: Holding {
                id,
                account_id: p.account_id,
                security_id: p.security_id,
                shares: p.shares,
                cost_basis: p.cost_basis,
                date: date.unwrap_or_else(|| NaiveDate::from_ymd_opt(1999, 1, 1).unwrap()),
            },
            account_name: accounts
                .iter()
                .find(|a| a.id == p.account_id)
                .map(|a| a.name.clone())
                .unwrap_or_default(),
            kind: sec.kind.clone(),
            currency: accounts
                .iter()
                .find(|a| a.id == p.account_id)
                .map(|a| a.currency.clone())
                .unwrap_or_default(),
            symbol: sec.symbol.clone(),
            name: sec.name.clone(),
            price: sec.price,
            market_value,
            gain,
            gain_pct,
        });
    }
    out
}

/// Una riga di rendiconto già formattata: le stesse stringhe vanno su carta,
/// nell'anteprima e nel CSV, così le tre cose non possono divergere.
#[derive(Clone, Debug, Default)]
pub struct ReportRow {
    pub cells: Vec<String>,
    pub strong: bool,
}

/// Blocco del rendiconto (un titolo e le sue righe).
#[derive(Clone, Debug, Default)]
pub struct ReportSection {
    pub heading: String,
    pub rows: Vec<ReportRow>,
    pub note: String,
}

/// Il rendiconto impaginato: titolo, sottotitolo e sezioni.
#[derive(Clone, Debug, Default)]
pub struct ReportPage {
    pub title: String,
    pub subtitle: String,
    pub sections: Vec<ReportSection>,
}

impl ReportPage {
    /// Numero massimo di colonne fra tutte le righe.
    pub fn columns(&self) -> usize {
        self.sections
            .iter()
            .flat_map(|s| s.rows.iter())
            .map(|r| r.cells.len())
            .max()
            .unwrap_or(1)
    }

    /// Larghezze in punti delle colonne sul foglio (contenuto utile 510 pt).
    pub fn widths(&self) -> Vec<f32> {
        let n = self.columns().max(1);
        match n {
            1 => vec![510.0],
            2 => vec![390.0, 120.0],
            3 => vec![270.0, 120.0, 120.0],
            4 => vec![180.0, 110.0, 110.0, 110.0],
            // Registro standard: data, descrizione, categoria, importo, saldo.
            5 => vec![110.0, 170.0, 110.0, 60.0, 60.0],
            // Registro analitico: le stesse colonne più la riconciliazione.
            6 => vec![75.0, 145.0, 85.0, 95.0, 55.0, 55.0],
            _ => {
                let narrow = (510.0 - 300.0) / (n.saturating_sub(2)) as f32;
                let mut w = vec![180.0, 120.0];
                w.extend(std::iter::repeat(narrow).take(n - 2));
                w
            }
        }
    }
}

impl MoneyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let path = storage::default_db_path();
        let db = match Db::open(&path) {
            Ok(db) => db,
            Err(err) => {
                eprintln!("database non apribile ({}), uso memoria: {err}", path.display());
                Db::memory(true).expect("database in memoria")
            }
        };
        let currency = db.base_currency();
        let selected = db.accounts().ok().and_then(|a| a.first().map(|x| x.id));
        let mut app = MoneyApp {
            db,
            page: Page::Home,
            accounts: Vec::new(),
            categories: Vec::new(),
            snapshot: Snapshot::default(),
            selected_account: selected,
            views: Vec::new(),
            search: String::new(),
            period: Period::All,
            month: current_month(),
            month_income: Money::ZERO,
            month_expense: Money::ZERO,
            month_initialized: false,
            budget_rows: Vec::new(),
            holdings: Vec::new(),
            securities: Vec::new(),
            invest_book: investments::InvestBook::default(),
            invest_account: None,
            parties: Vec::new(),
            invoices: Vec::new(),
            invoice_tab: 0,
            vat_month: current_month(),
            net_worth: NetWorth::default(),
            income: None,
            income_prev: None,
            cashflow: Vec::new(),
            worth_trend: Vec::new(),
            tax: None,
            cat_totals: Vec::new(),
            report_year: today().year(),
            year_initialized: false,
            report_tab: ReportTab::Income,
            report_interval: 0,
            report_detail: true,
            report_compare: false,
            report_title: "Rendiconto".into(),
            report_rename: false,
            report_show_percent: false,
            report_graph: true,
            report_bars: 8,
            report_chart: 0,
            report_filter: String::new(),
            report_preset: None,
            report_presets: Vec::new(),
            scheduled_view: 0,
            calendar_month: today().format("%Y-%m").to_string(),
            calendar_day: None,
            loan: LoanFormState::new(),
            loan_account_id: None,
            loan_loaded_account: None,
            loan_prepay: String::new(),
            loan_reduce_payment: true,
            converter_amount: "1.000.000".into(),
            converter_from: 1,
            converter_to: 0,
            converter_rate: "1936,27".into(),
            dialog: None,
            quotes_rx: None,
            selected_tx: None,
            toast: None,
            status: "Pronto".into(),
            import_report: None,
            budget_edits: HashMap::new(),
            price_edits: HashMap::new(),
            help_topic: 0,
            help_search: String::new(),
            preview_page: 0,
            help_popup: None,
            confirm_reset: false,
            db_path: path,
            settings_currency: currency,
            history: vec![Page::Home],
            history_pos: 0,
            favorites: Vec::new(),
            undo_stack: Vec::new(),
            snapshot_dir: storage::data_dir().join("undo"),
            undo_seq: 0,
            clip: None,
            locked: false,
            unlock_input: String::new(),
            view_mode: 1,
            find: FindReplaceForm::default(),
            printer: PrinterSettings::default(),
            cheques: ChequeSettings::default(),
            advice: AdviceSettings::default(),
            invoice_settings: InvoiceSettings::default(),
            portfolio_view: PortfolioView::default(),
            recent_archives: Vec::new(),
            last_reload: Instant::now(),
            started: Instant::now(),
            auto_close: std::env::var("MONEY_AUTOCLOSE")
                .ok()
                .and_then(|v| v.parse::<f32>().ok()),
        };
        app.view_mode = app
            .db
            .setting("view_mode")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(1)
            .min(2);
        app.load_report_settings();
        app.load_report_presets();
        app.portfolio_view = PortfolioView::load(&app.db);
        app.printer = PrinterSettings::load(&app.db);
        app.cheques = load_cheques(&app.db);
        app.advice = AdviceSettings::load(&app.db);
        app.invoice_settings = InvoiceSettings::load(&app.db);
        app.load_recent_archives();
        app.load_favorites();
        app.locked = app.has_password();
        app.reload();
        let posted = app.run_autopay();
        if posted > 0 {
            app.status = format!("{posted} pagamenti automatici registrati all'avvio.");
        }
        // Rate del prestito scadute: stessa logica del pulsante "Registra rata",
        // eseguita all'avvio e idempotente grazie al campo `paid` del piano.
        let installments = loans::post_due_installments(&mut app.db, today());
        if installments > 0 {
            app.reload();
            app.status = format!("{installments} rate del prestito registrate all'avvio.");
        }
        app.loan_account_id = app
            .accounts
            .iter()
            .find(|a| a.kind == AccountKind::Loan)
            .map(|a| a.id);
        if app.loan_account_id.is_some() {
            app.load_loan_account(app.loan_account_id);
        }
        if let Ok(page) = std::env::var("MONEY_START_PAGE") {
            if let Some(p) = Page::from_key(page.trim()) {
                app.page = p;
                app.reload();
            }
        }
        if let Ok(month) = std::env::var("MONEY_START_MONTH") {
            if month.len() == 7 {
                app.month = month;
                app.month_initialized = true;
                app.reload();
            }
        }
        // Apertura diretta di una finestra per le prove automatiche: evita di
        // dover simulare i clic sul menu quando si verifica un singolo dialogo.
        if let Ok(dialog) = std::env::var("MONEY_START_DIALOG") {
            app.dialog = match dialog.trim() {
                "password" => Some(Dialog::Password(Default::default())),
                "catalog" => Some(Dialog::TemplateCatalog(
                    super::dialogs_catalog::CatalogForm::new(),
                )),
                "portfolio-columns" => Some(Dialog::PortfolioColumns(
                    super::dialogs::PortfolioColumnsForm::new(app.portfolio_view.clone()),
                )),
                "portfolio-grouping" => Some(Dialog::PortfolioGrouping(
                    super::dialogs::PortfolioGroupingForm::new(app.portfolio_view.grouping),
                )),
                "auto-budget" => Some(Dialog::AutoBudget(
                    super::dialogs::AutoBudgetForm::new(&app.db),
                )),
                other => other.strip_prefix("mny-password:").map(|path| {
                    Dialog::MnyPassword(super::dialogs::MnyPasswordForm::new(path.into()))
                }),
            };
        }
        app
    }

    pub fn reload(&mut self) {
        self.accounts = self.db.accounts().unwrap_or_default();
        self.categories = self.db.categories().unwrap_or_default();
        self.snapshot = self.db.snapshot().unwrap_or_default();
        if self.selected_account.is_none() {
            self.selected_account = self.accounts.first().map(|a| a.id);
        }
        if !self.month_initialized {
            let current = current_month();
            let has_current = self
                .db
                .month_totals(&current)
                .map(|(i, e)| !i.is_zero() || !e.is_zero())
                .unwrap_or(false);
            if !has_current {
                if let Some(month) = self.db.latest_transaction_month() {
                    self.month = month;
                }
            }
            self.month_initialized = true;
        }
        if let Ok((income, expense)) = self.db.month_totals(&self.month) {
            self.month_income = income;
            self.month_expense = expense;
        }
        if !self.year_initialized {
            let current = today().year();
            let has_current = self
                .db
                .month_totals(&format!("{current}-01"))
                .map(|(i, e)| !i.is_zero() || !e.is_zero())
                .unwrap_or(false)
                || self
                    .db
                    .latest_transaction_year()
                    .map(|y| y == current)
                    .unwrap_or(false);
            if !has_current {
                if let Some(year) = self.db.latest_transaction_year() {
                    self.report_year = year;
                }
            }
            self.year_initialized = true;
        }
        let filter = self.tx_filter();
        self.views = self.db.transactions(&filter).unwrap_or_default();
        self.budget_rows = self.db.budget_view(&self.month).unwrap_or_default();
        self.securities = self.db.securities().unwrap_or_default();
        self.parties = self.db.parties().unwrap_or_default();
        self.invoices = self.db.invoices().unwrap_or_default();
        let openings = self.db.holdings().unwrap_or_default();
        let movements = self.db.investment_transactions(None).unwrap_or_default();
        self.invest_book = investments::book(&openings, &movements);
        // Il portafoglio mostra le posizioni del libro FIFO: cosi gli acquisti
        // importati da `.mny` compaiono anche quando la giacenza `hsoq` e gia
        // spiegata dai movimenti (nessun conteggio doppio).
        self.holdings = book_holding_views(
            &self.invest_book,
            &self.accounts,
            &self.securities,
            &openings,
        );
        if self.invest_account.is_none() {
            self.invest_account = self
                .accounts
                .iter()
                .find(|a| a.kind == AccountKind::Investment)
                .map(|a| a.id);
        }
        self.net_worth = reports::net_worth(&self.db).unwrap_or_default();
        let (year_start, year_end) = if self.report_interval == 2 {
            (
                chrono::NaiveDate::from_ymd_opt(1900, 1, 1).unwrap_or_else(today),
                chrono::NaiveDate::from_ymd_opt(2100, 12, 31).unwrap_or_else(today),
            )
        } else {
            (
                chrono::NaiveDate::from_ymd_opt(self.report_year, 1, 1).unwrap_or_else(today),
                chrono::NaiveDate::from_ymd_opt(self.report_year, 12, 31).unwrap_or_else(today),
            )
        };
        self.income = reports::income_statement(&self.db, year_start, year_end).ok();
        self.income_prev = if self.report_interval == 2 {
            None
        } else {
            let prev = self.report_year - 1;
            reports::income_statement(
                &self.db,
                chrono::NaiveDate::from_ymd_opt(prev, 1, 1).unwrap_or_else(today),
                chrono::NaiveDate::from_ymd_opt(prev, 12, 31).unwrap_or_else(today),
            )
            .ok()
        };
        self.cashflow = reports::cash_flow(&self.db, today(), 12).unwrap_or_default();
        self.worth_trend = reports::net_worth_trend(&self.db, today(), 12).unwrap_or_default();
        self.tax = reports::tax_summary(&self.db, self.report_year).ok();
        self.cat_totals = self.db.category_totals(year_start, year_end).unwrap_or_default();
        self.budget_edits = self
            .budget_rows
            .iter()
            .map(|r| {
                (
                    r.category_id,
                    format!("{:.2}", r.budget.units()).replace('.', ","),
                )
            })
            .collect();
        self.price_edits = self
            .securities
            .iter()
            .map(|s| {
                (
                    s.id,
                    format!("{:.2}", s.price.units()).replace('.', ","),
                )
            })
            .collect();
        self.last_reload = Instant::now();
    }

    pub fn tx_filter(&self) -> TxFilter {
        let mut f = TxFilter {
            text: self.search.clone(),
            ..Default::default()
        };
        if self.page == Page::Register {
            f.account_id = self.selected_account;
        }
        let today = today();
        match self.period {
            Period::All => {}
            Period::Year => {
                f.from = chrono::NaiveDate::from_ymd_opt(today.year(), 1, 1);
                f.to = chrono::NaiveDate::from_ymd_opt(today.year(), 12, 31);
            }
            Period::Month => {
                let m = self.month.clone();
                let (a, b) = month_bounds(&m);
                f.from = Some(a);
                f.to = Some(b);
            }
        }
        f
    }

    pub fn fmt(&self, value: Money) -> String {
        format_money(value, &self.settings_currency)
    }

    pub fn account_name(&self, id: i64) -> String {
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.clone())
            .unwrap_or_default()
    }

    /// Apre la guida sull'argomento della pagina corrente, o su quello del
    /// dialogo aperto (guida contestuale stile F1 del 1999).
    pub fn open_context_help(&mut self) {
        let topic = match &self.dialog {
            Some(dialog) => dialog.help_topic(),
            None => crate::help::topic_for_page(self.page.key()),
        };
        if let Some(index) = crate::help::index_of(topic) {
            self.help_topic = index;
            self.help_search.clear();
        }
        self.help_popup = None;
        self.goto(Page::Help);
    }

    /// Finestra di guida sopra un dialogo: lascia intatti i campi già compilati
    /// e si chiude con la X o con «Chiudi».
    fn help_popup_window(&mut self, ctx: &egui::Context) {
        let Some(index) = self.help_popup else { return };
        let index = index.min(crate::help::TOPICS.len().saturating_sub(1));
        let (title, body) = crate::help::TOPICS[index];
        let mut open = true;
        let mut go_to_help = false;
        let mut close_clicked = false;
        egui::Window::new(format!("Guida — {title}"))
            .collapsible(false)
            .resizable(true)
            .default_width(430.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_max_width(440.0);
                egui::ScrollArea::vertical()
                    .id_salt("help_popup_body")
                    .max_height(320.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for paragraph in body.split("\n\n") {
                            ui.label(RichText::new(paragraph).size(11.5));
                            ui.add_space(6.0);
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if theme::bevel_button(ui, "Apri nella guida", 130.0).clicked() {
                        go_to_help = true;
                    }
                    if theme::bevel_button(ui, "Chiudi", 88.0).clicked() {
                        close_clicked = true;
                    }
                });
            });
        if go_to_help {
            self.help_topic = index;
            self.help_search.clear();
            self.help_popup = None;
            self.goto(Page::Help);
        } else if close_clicked || !open {
            self.help_popup = None;
        }
    }

    pub fn account_currency(&self, id: i64) -> String {
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.currency.clone())
            .unwrap_or_else(|| self.settings_currency.clone())
    }

    pub fn category_name(&self, id: Option<i64>) -> String {
        id.and_then(|id| self.categories.iter().find(|c| c.id == id))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "—".into())
    }

    pub fn party_name(&self, id: Option<i64>) -> String {
        id.and_then(|id| self.parties.iter().find(|p| p.id == id))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "—".into())
    }

    /// Registra un movimento di investimento: aggiorna il libro a lotti e,
    /// per acquisti e vendite, crea l'operazione corrispondente nel registro.
    pub fn save_investment(&mut self, mut tx: InvestmentTx) -> anyhow::Result<i64> {
        let security = self
            .db
            .securities()?
            .into_iter()
            .find(|s| s.id == tx.security_id)
            .ok_or_else(|| anyhow::anyhow!("titolo non trovato"))?;
        if tx.kind.moves_cash() && tx.amount.is_zero() {
            let gross = tx.price.value(tx.shares);
            tx.amount = match tx.kind {
                InvestKind::Sell | InvestKind::RemoveShares => gross - tx.fee.abs(),
                _ => -(gross + tx.fee.abs()),
            };
        }
        if tx.kind.moves_cash() {
            let mut operation = Transaction::new(tx.account_id, tx.date, tx.amount);
            operation.payee = match tx.kind {
                InvestKind::Sell => format!("Vendita {}", security.symbol),
                InvestKind::Reinvest => format!("Reinvestimento {}", security.symbol),
                InvestKind::RemoveShares => format!("Prelievo quote {}", security.symbol),
                InvestKind::AddShares => format!("Aggiunta quote {}", security.symbol),
                InvestKind::Adjust => format!("Rettifica {}", security.symbol),
                _ => format!("Acquisto {}", security.symbol),
            };
            operation.memo = if tx.memo.trim().is_empty() {
                format!("{} · {:.4} quote", tx.kind.label(), tx.shares)
            } else {
                tx.memo.clone()
            };
            operation.security_id = Some(tx.security_id);
            operation.shares = tx.shares;
            self.db.save_transaction(&mut operation)?;
            tx.tx_id = Some(operation.id);
        }
        let id = self.db.save_investment_tx(&mut tx)?;
        self.reload();
        Ok(id)
    }

    /// Elimina un movimento di investimento e l'operazione di registro collegata.
    pub fn delete_investment(&mut self, id: i64) -> anyhow::Result<String> {
        self.push_undo("eliminazione movimento");
        let movements = self.db.investment_transactions(None)?;
        let movement = movements
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| anyhow::anyhow!("movimento non trovato"))?;
        if let Some(tx_id) = movement.tx_id {
            self.db.delete_transaction(tx_id)?;
        }
        self.db.delete_investment_tx(id)?;
        self.reload();
        Ok("Movimento di investimento eliminato.".into())
    }

    /// Vero se l'archivio ha ancora una posizione (apertura o movimento) per
    /// la coppia conto/titolo. Legge il database, non la copia in memoria: la
    /// conferma di una finestra aperta prima di una modifica esterna deve
    /// accorgersi che l'investimento non c'è più.
    pub fn portfolio_position_exists(&self, account_id: i64, security_id: i64) -> bool {
        let opening = self
            .db
            .holdings()
            .map(|rows| {
                rows.iter()
                    .any(|h| h.account_id == account_id && h.security_id == security_id)
            })
            .unwrap_or(false);
        let movement = self
            .db
            .investment_transactions(Some(account_id))
            .map(|rows| {
                rows.iter()
                    .any(|movement| movement.security_id == security_id)
            })
            .unwrap_or(false);
        opening || movement
    }

    /// Elimina un investimento dal portafoglio: aperture, movimenti e le
    /// operazioni di registro collegate, in una sola transazione. Il titolo
    /// resta in anagrafica perché può essere usato da altri conti.
    pub fn delete_portfolio_position(
        &mut self,
        account_id: i64,
        security_id: i64,
    ) -> anyhow::Result<(usize, usize)> {
        if !self.portfolio_position_exists(account_id, security_id) {
            anyhow::bail!("posizione non trovata");
        }
        self.push_undo("eliminazione investimento");
        let counts = self.db.delete_portfolio_position(account_id, security_id)?;
        self.reload();
        Ok(counts)
    }

    pub fn save_invoice(&mut self, mut invoice: Invoice) -> anyhow::Result<i64> {
        let id = self.db.save_invoice(&mut invoice)?;
        self.reload();
        Ok(id)
    }

    /// Salva il PDF e, se richiesto, lo manda alla stampante.
    ///
    /// `None` quando l'utente annulla il salvataggio; altrimenti dice se il
    /// documento è arrivato alla stampante o è rimasto solo su disco.
    fn save_pdf(&mut self, mut doc: PdfDoc, default_name: &str) -> anyhow::Result<Option<bool>> {
        let file = rfd::FileDialog::new()
            .set_title("Salva documento PDF")
            .set_file_name(default_name)
            .add_filter("PDF", &["pdf"])
            .save_file();
        let Some(path) = file else { return Ok(None) };
        doc.save(&path)?;
        let printed = self.printer.send_to_printer(&path);
        self.notify(if printed {
            format!("PDF salvato: {}", path.display())
        } else {
            format!(
                "PDF salvato: {}. Stampa non disponibile: nessun programma associato ai PDF.",
                path.display()
            )
        });
        Ok(Some(printed))
    }

    /// Stampa una fattura in PDF con intestazione, righe e totali IVA.
    pub fn print_invoice(&mut self, id: i64) -> anyhow::Result<()> {
        let (name, bytes) = self.invoice_pdf(id)?;
        let file = rfd::FileDialog::new()
            .set_title("Salva fattura PDF")
            .set_file_name(&name)
            .add_filter("PDF", &["pdf"])
            .save_file();
        let Some(path) = file else { return Ok(()) };
        std::fs::write(&path, bytes)?;
        let _ = self.printer.send_to_printer(&path);
        self.notify(format!("PDF salvato: {}", path.display()));
        Ok(())
    }

    /// Costruisce il PDF della fattura senza aprire finestre di salvataggio.
    pub fn invoice_pdf(&mut self, id: i64) -> anyhow::Result<(String, Vec<u8>)> {
        let invoice = self
            .db
            .invoice(id)?
            .ok_or_else(|| anyhow::anyhow!("fattura non trovata"))?;
        let totals = vat::totals(&invoice.lines);
        let party = self
            .parties
            .iter()
            .find(|p| Some(p.id) == invoice.party_id)
            .cloned();
        let is_sale = invoice.kind.is_sale();
        let credit = invoice.kind.is_credit();
        let doc_title = if credit {
            format!("Nota di credito {}", invoice.number)
        } else {
            format!("Fattura {}", invoice.number)
        };
        let mut doc = PdfDoc::new(&doc_title);

        let left = PdfDoc::MARGIN;
        let right = PdfDoc::WIDTH - PdfDoc::MARGIN;
        let width = right - left;

        // ------------------------------------------------------- intestazione
        // I dati del cedente vengono da File > Imposta fattura.
        let inv = self.invoice_settings.clone();
        doc.at(
            left,
            806.0,
            &truncate_to_width(&inv.company, 8.0, width * 0.55, false),
            true,
            8.0,
        );
        let sub = if inv.address.trim().is_empty() {
            "Cifra · Fatturazione".to_string()
        } else {
            inv.address.lines().next().unwrap_or("").to_string()
        };
        doc.at(left, 794.0, &truncate_to_width(&sub, 7.5, width * 0.55, false), false, 7.5);
        doc.at(
            left,
            762.0,
            if credit {
                if is_sale {
                    "NOTA DI CREDITO"
                } else {
                    "NOTA DI CREDITO DI ACQUISTO"
                }
            } else if is_sale {
                "FATTURA"
            } else {
                "FATTURA DI ACQUISTO"
            },
            true,
            22.0,
        );
        doc.right(
            right,
            806.0,
            &format!("Numero {}", invoice.number),
            true,
            10.5,
        );
        doc.right(
            right,
            792.0,
            &format!("Data {}", invoice.date.format("%d/%m/%Y")),
            false,
            9.0,
        );
        doc.right(
            right,
            779.0,
            &format!("Scadenza {}", invoice.due_date.format("%d/%m/%Y")),
            false,
            9.0,
        );
        doc.right(
            right,
            766.0,
            if invoice.paid {
                "Stato: saldata"
            } else {
                "Stato: aperta"
            },
            false,
            9.0,
        );
        doc.line(left, 752.0, right, 752.0, 0.30, 1.2);

        // --------------------------------------------------- cedente/destinatario
        let seller = Party {
            id: 0,
            name: inv.company.clone(),
            vat_number: inv.vat.clone(),
            tax_code: inv.tax_code.clone(),
            address: inv.address.clone(),
            email: String::new(),
            supplier: false,
        };
        let (cedente, destinatario) = if is_sale {
            (Some(&seller), party.as_ref())
        } else {
            (party.as_ref(), None)
        };
        let draw_party = |doc: &mut PdfDoc, x: f32, label: &str, p: Option<&Party>| {
            doc.at(x, 736.0, label, true, 7.5);
            let mut y = 722.0;
            match p {
                Some(p) => {
                    doc.at(x, y, &p.name, true, 10.0);
                    y -= 12.0;
                    if !p.address.is_empty() {
                        for line in p.address.lines().take(2) {
                            doc.at(x, y, line, false, 8.5);
                            y -= 11.0;
                        }
                    }
                    if !p.vat_number.is_empty() {
                        doc.at(x, y, &format!("P. IVA {}", p.vat_number), false, 8.5);
                        y -= 11.0;
                    }
                    if !p.tax_code.is_empty() {
                        doc.at(x, y, &format!("C.F. {}", p.tax_code), false, 8.5);
                        y -= 11.0;
                    }
                    if !p.email.is_empty() {
                        doc.at(x, y, &p.email, false, 8.5);
                    }
                }
                None => {
                    doc.at(x, y, "File personale", true, 10.0);
                    y -= 12.0;
                    doc.at(x, y, "Contribuente", false, 8.5);
                }
            }
        };
        draw_party(&mut doc, left, "CEDENTE", cedente);
        draw_party(&mut doc, left + width / 2.0 + 18.0, "DESTINATARIO", destinatario);

        // -------------------------------------------------------------- tabella
        let widths = [231.0, 45.0, 85.0, 45.0, 98.0];
        let header_top = 650.0;
        doc.band(left, header_top - 18.0, width, 18.0, 0.90);
        doc.rect(left, header_top - 18.0, width, 18.0, 0.45, 0.7);
        let labels = ["Descrizione", "Qtà", "Prezzo", "IVA", "Importo"];
        let mut x = left + 4.0;
        for (i, label) in labels.iter().enumerate() {
            if i == 0 {
                doc.at(x, header_top - 13.0, label, true, 8.5);
            } else {
                doc.right(
                    x + widths[i] - 8.0,
                    header_top - 13.0,
                    label,
                    true,
                    8.5,
                );
            }
            x += widths[i];
        }

        let mut row_top = header_top - 18.0;
        for line in &invoice.lines {
            if row_top < 150.0 {
                doc.page_break();
                row_top = 780.0;
                doc.band(left, row_top - 18.0, width, 18.0, 0.90);
                doc.rect(left, row_top - 18.0, width, 18.0, 0.45, 0.7);
            }
            let cells = [
                line.description.clone(),
                format!("{:.2}", line.quantity).replace('.', ","),
                self.fmt(line.unit_price),
                format!("{:.0}%", line.vat_rate),
                self.fmt(line.taxable()),
            ];
            let mut x = left + 4.0;
            for (i, cell) in cells.iter().enumerate() {
                let text = truncate_to_width(cell, 9.0, widths[i] - 8.0, i > 0);
                if i == 0 {
                    doc.at(x, row_top - 13.0, &text, false, 9.0);
                } else {
                    doc.right(x + widths[i] - 8.0, row_top - 13.0, &text, false, 9.0);
                }
                x += widths[i];
            }
            row_top -= 17.0;
            doc.line(left, row_top, right, row_top, 0.80, 0.4);
            if row_top < 150.0 {
                doc.page_break();
                row_top = 800.0;
            }
        }
        // Bordi verticali della tabella.
        let mut vx = left;
        for w in widths {
            doc.line(vx, header_top, vx, row_top, 0.75, 0.4);
            vx += w;
        }
        doc.line(vx, header_top, vx, row_top, 0.75, 0.4);

        // --------------------------------------------------------------- totali
        let box_w = 235.0;
        let box_x = right - box_w;
        let mut y = row_top - 26.0;
        doc.at(box_x, y, "Imponibile", false, 9.0);
        doc.right(right - 4.0, y, &self.fmt(totals.taxable), false, 9.0);
        y -= 14.0;
        for (rate, taxable, tax) in vat::vat_breakdown(&invoice.lines) {
            doc.at(
                box_x,
                y,
                &format!("IVA {:.0}% su {}", rate, self.fmt(taxable)),
                false,
                9.0,
            );
            doc.right(right - 4.0, y, &self.fmt(tax), false, 9.0);
            y -= 14.0;
        }
        y -= 4.0;
        doc.band(box_x, y - 4.0, box_w, 20.0, 0.90);
        doc.rect(box_x, y - 4.0, box_w, 20.0, 0.45, 0.7);
        doc.at(
            box_x + 4.0,
            y,
            if credit {
                "TOTALE NOTA DI CREDITO"
            } else {
                "TOTALE FATTURA"
            },
            true,
            10.0,
        );
        doc.right(right - 4.0, y, &self.fmt(totals.total), true, 10.0);

        if !invoice.notes.is_empty() {
            y -= 34.0;
            doc.at(left, y, "Note", true, 8.0);
            let mut ny = y - 12.0;
            for line in wrap_text(&invoice.notes, 9.0, width - 20.0) {
                doc.at(left, ny, &line, false, 8.5);
                ny -= 11.0;
            }
        }

        // --------------------------------------------------------------- footer
        doc.line(left, 90.0, right, 90.0, 0.60, 0.6);
        doc.at(
            left,
            78.0,
            &truncate_to_width(
                if inv.footer.trim().is_empty() {
                    "Documento generato da Cifra."
                } else {
                    &inv.footer
                },
                7.5,
                width * 0.7,
                false,
            ),
            false,
            7.5,
        );
        let iban = if inv.iban.trim().is_empty() {
            "Pagina 1".to_string()
        } else {
            format!("IBAN {} · Pagina 1", inv.iban.trim())
        };
        doc.right(right, 78.0, &iban, false, 7.5);

        let name = format!(
            "{}_{}.pdf",
            if credit { "nota_credito" } else { "fattura" },
            invoice.number.replace('/', "-")
        );
        Ok((name, doc.finish()))
    }

    /// Stampa il registro IVA del mese con la liquidazione.
    pub fn print_vat_register(&mut self, month: &str) -> anyhow::Result<()> {
        let year: i32 = month.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
        let m: u32 = month.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
        let previous = shift_month(month, -1);
        let credit_previous = self
            .db
            .setting(&format!("vat_credit_{previous}"))
            .and_then(|v| v.parse::<i64>().ok())
            .map(Money::from_cents)
            .unwrap_or(Money::ZERO);
        let period = vat::vat_period(&self.invoices, year, m, credit_previous);
        let mut doc = PdfDoc::new("Registro IVA");
        doc.heading(&format!("REGISTRO IVA — {}", month_name(month)));
        doc.space(4.0);
        let widths = [86.0, 72.0, 220.0, 80.0, 80.0, 80.0];
        doc.row(
            &[
                "Data".into(),
                "Numero".into(),
                "Soggetto".into(),
                "Imponibile".into(),
                "IVA".into(),
                "Totale".into(),
            ],
            &widths,
        );
        doc.separator();
        for invoice in self
            .invoices
            .iter()
            .filter(|i| i.date.year() == year && i.date.month() == m)
        {
            let t = vat::signed_totals(invoice);
            doc.row(
                &[
                    invoice.date.format("%d/%m/%Y").to_string(),
                    invoice.number.clone(),
                    format!("{} {}", invoice.kind.short_label(), self.party_name(invoice.party_id)),
                    self.fmt(t.taxable),
                    self.fmt(t.vat),
                    self.fmt(t.total),
                ],
                &widths,
            );
        }
        doc.separator();
        doc.space(10.0);
        for (label, value) in [
            ("Imponibile vendite", period.sales_taxable),
            ("IVA vendite", period.sales_vat),
            ("Imponibile acquisti", period.purchases_taxable),
            ("IVA acquisti", period.purchases_vat),
            ("Credito precedente", period.credit_previous),
            ("IVA da versare", period.payable),
            ("Credito da riportare", period.credit_forward),
        ] {
            doc.row(
                &[label.into(), String::new(), String::new(), String::new(), String::new(), self.fmt(value)],
                &widths,
            );
        }
        let _ = self.save_pdf(doc, &format!("registro_iva_{month}.pdf"))?;
        Ok(())
    }

    /// Stampa il rendiconto attualmente selezionato in PDF.
    /// Rilegge dal database le scelte di «Imposta grafici e rendiconti».
    pub fn load_report_settings(&mut self) {
        self.report_tab = match self.db.setting("report_tab").as_deref() {
            Some("worth") => ReportTab::Worth,
            Some("flow") => ReportTab::Flow,
            Some("tax") => ReportTab::Tax,
            Some("income") => ReportTab::Income,
            _ => self.report_tab,
        };
        self.report_interval = self
            .db
            .setting("report_interval")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(self.report_interval)
            .min(2);
        self.report_detail = self
            .db
            .setting("report_detail")
            .map(|v| v == "1")
            .unwrap_or(self.report_detail);
        self.report_compare = self
            .db
            .setting("report_compare")
            .map(|v| v == "1")
            .unwrap_or(self.report_compare);
        if let Some(title) = self.db.setting("report_title") {
            if !title.trim().is_empty() {
                self.report_title = title;
            }
        }
        self.report_show_percent = self
            .db
            .setting("report_percent")
            .map(|v| v == "1")
            .unwrap_or(false);
        self.report_graph = self
            .db
            .setting("report_graph")
            .map(|v| v == "1")
            .unwrap_or(true);
        self.report_bars = self
            .db
            .setting("report_bars")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(8)
            .clamp(4, 12);
        self.report_chart = self
            .db
            .setting("report_chart")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(1)
            .min(2);
        self.report_filter = self.db.setting("report_filter").unwrap_or_default();
    }

    /// Registra nel database le scelte fatte in «Imposta grafici e rendiconti».
    ///
    /// Vengono salvate tutte le voci del dialogo, non solo il grafico:
    /// rendiconto, intervallo, colonne, nome e confronto riappaiono identici
    /// al riavvio, come nell'originale.
    pub fn save_report_settings(&self) {
        let flag = |b: bool| if b { "1" } else { "0" };
        let tab = match self.report_tab {
            ReportTab::Income => "income",
            ReportTab::Worth => "worth",
            ReportTab::Flow => "flow",
            ReportTab::Tax => "tax",
        };
        let _ = self.db.set_setting("report_tab", tab);
        let _ = self
            .db
            .set_setting("report_interval", &self.report_interval.to_string());
        let _ = self
            .db
            .set_setting("report_detail", flag(self.report_detail));
        let _ = self
            .db
            .set_setting("report_compare", flag(self.report_compare));
        let _ = self.db.set_setting("report_title", &self.report_title);
        let _ = self
            .db
            .set_setting("report_percent", flag(self.report_show_percent));
        let _ = self.db.set_setting("report_graph", flag(self.report_graph));
        let _ = self
            .db
            .set_setting("report_bars", &self.report_bars.to_string());
        let _ = self
            .db
            .set_setting("report_chart", &self.report_chart.to_string());
        let _ = self.db.set_setting("report_filter", &self.report_filter);
    }

    /// Rilegge l'elenco dei rendiconti personalizzati dall'archivio aperto.
    pub fn load_report_presets(&mut self) {
        self.report_presets = ReportPreset::load(&self.db);
        if let Some(name) = &self.report_preset {
            if !self.report_presets.iter().any(|p| &p.name == name) {
                self.report_preset = None;
            }
        }
    }

    /// Fotografia delle scelte correnti, da salvare sotto un nome.
    fn preset_from_state(&self, name: &str) -> ReportPreset {
        ReportPreset {
            name: name.to_string(),
            tab: match self.report_tab {
                ReportTab::Income => "income",
                ReportTab::Worth => "worth",
                ReportTab::Flow => "flow",
                ReportTab::Tax => "tax",
            }
            .to_string(),
            interval: self.report_interval.min(2),
            year: self.report_year,
            detail: self.report_detail,
            compare: self.report_compare,
            percent: self.report_show_percent,
            graph: self.report_graph,
            bars: self.report_bars.clamp(4, 12),
            chart: self.report_chart.min(2),
            title: self.report_title.clone(),
            filter: self.report_filter.clone(),
        }
    }

    /// Salva le scelte correnti sotto `name`; un nome già usato viene
    /// aggiornato invece di comparire due volte nel menu.
    pub fn save_report_preset(&mut self, name: &str) -> anyhow::Result<()> {
        let name = name.trim();
        anyhow::ensure!(!name.is_empty(), "Indicare un nome per il rendiconto");
        let preset = self.preset_from_state(name);
        match self
            .report_presets
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(name))
        {
            Some(existing) => *existing = preset,
            None => self.report_presets.push(preset),
        }
        self.report_presets
            .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        ReportPreset::save_all(&self.db, &self.report_presets)?;
        self.report_preset = Some(name.to_string());
        Ok(())
    }

    /// Applica un rendiconto salvato: tutte le scelte tornano com'erano quando
    /// è stato salvato, compreso il filtro delle voci.
    pub fn apply_report_preset(&mut self, name: &str) -> bool {
        let Some(preset) = self
            .report_presets
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .cloned()
        else {
            return false;
        };
        self.report_tab = match preset.tab.as_str() {
            "worth" => ReportTab::Worth,
            "flow" => ReportTab::Flow,
            "tax" => ReportTab::Tax,
            _ => ReportTab::Income,
        };
        self.report_interval = preset.interval.min(2);
        if (1900..=2100).contains(&preset.year) {
            self.report_year = preset.year;
        }
        self.report_detail = preset.detail;
        self.report_compare = preset.compare && self.report_interval != 2;
        self.report_show_percent = preset.percent;
        self.report_graph = preset.graph;
        self.report_bars = preset.bars.clamp(4, 12);
        self.report_chart = preset.chart.min(2);
        if !preset.title.trim().is_empty() {
            self.report_title = preset.title;
        }
        self.report_filter = preset.filter;
        self.report_preset = Some(preset.name);
        self.save_report_settings();
        self.reload();
        true
    }

    /// Voci di «Imposta rendiconto» e valori di partenza: sono quelle che
    /// «Reimposta» riporta indietro.
    const REPORT_DEFAULTS: [(&'static str, &'static str); 10] = [
        ("report_tab", "income"),
        ("report_interval", "0"),
        ("report_detail", "1"),
        ("report_compare", "0"),
        ("report_title", "Rendiconto"),
        ("report_percent", "0"),
        ("report_graph", "1"),
        ("report_bars", "8"),
        ("report_chart", "0"),
        ("report_filter", ""),
    ];

    /// C'è una personalizzazione da togliere? È la condizione con cui
    /// l'originale accende «Reimposta»: nella cattura del selettore, dove
    /// nulla è stato personalizzato, il pulsante è grigio.
    pub fn report_customized(&self) -> bool {
        Self::REPORT_DEFAULTS
            .iter()
            .any(|(key, default)| self.db.setting(key).as_deref().unwrap_or(default) != *default)
    }

    /// «Reimposta»: rimuove le personalizzazioni e rimette i valori di
    /// partenza. I rendiconti salvati con un nome restano nell'elenco.
    pub fn reset_report_settings(&mut self) {
        self.report_tab = ReportTab::Income;
        self.report_interval = 0;
        self.report_detail = true;
        self.report_compare = false;
        self.report_title = "Rendiconto".into();
        self.report_show_percent = false;
        self.report_graph = true;
        self.report_bars = 8;
        self.report_chart = 0;
        self.report_filter.clear();
        self.report_preset = None;
        self.save_report_settings();
        self.reload();
    }

    /// Elimina un rendiconto salvato. I dati contabili non vengono toccati:
    /// sparisce solo la voce dal menu.
    pub fn delete_report_preset(&mut self, name: &str) -> anyhow::Result<()> {
        self.report_presets
            .retain(|p| !p.name.eq_ignore_ascii_case(name));
        ReportPreset::save_all(&self.db, &self.report_presets)?;
        if self
            .report_preset
            .as_deref()
            .is_some_and(|active| active.eq_ignore_ascii_case(name))
        {
            self.report_preset = None;
        }
        Ok(())
    }

    /// Il filtro del rendiconto cerca nel nome della voce e nel dettaglio,
    /// senza distinzione di maiuscole; vuoto significa tutte le voci.
    pub fn report_row_visible(&self, label: &str, detail: &str) -> bool {
        let needle = self.report_filter.trim().to_lowercase();
        needle.is_empty()
            || label.to_lowercase().contains(&needle)
            || detail.to_lowercase().contains(&needle)
    }

    /// Descrizione dell'intervallo scelto, per intestazione e anteprima.
    pub fn report_period_text(&self) -> String {
        match self.report_interval {
            1 => format!("Anno corrente ({})", self.report_year),
            2 => "Tutte le date".to_string(),
            _ => format!("Anno {}", self.report_year),
        }
    }

    /// Uscite mese per mese dell'anno del rendiconto.
    ///
    /// Il grafico a linee non usa il flusso «ultimi 12 mesi» (che parte da
    /// oggi), ma i dodici mesi dell'anno scelto nel rendiconto: così la linea
    /// mostra dati veri anche su archivi storici.
    pub fn report_monthly_expenses(&self) -> Vec<(String, f64)> {
        let start = NaiveDate::from_ymd_opt(self.report_year, 1, 1).unwrap_or_else(today);
        let mut months: Vec<(String, f64)> = reports::cash_flow(&self.db, start, 12)
            .unwrap_or_default()
            .into_iter()
            .map(|m| (m.month, m.outflow.units().abs()))
            .collect();
        // Senza spese il grafico resta piatto sul bordo: si tagliano i mesi
        // vuoti ai due estremi, lasciando intatti quelli interni.
        while months.first().is_some_and(|(_, v)| *v == 0.0) {
            months.remove(0);
        }
        while months.last().is_some_and(|(_, v)| *v == 0.0) {
            months.pop();
        }
        months
    }

    /// Percentuale di una voce sul totale del suo gruppo.
    fn share(amount: Money, total: Money) -> String {
        if total.is_zero() {
            return String::new();
        }
        let pct = amount.units() / total.units() * 100.0;
        format!("{:.1}%", pct).replace('.', ",")
    }

    /// Impagina il rendiconto corrente: è la sola descrizione dei dati, usata
    /// sia dal PDF sia dall'anteprima. Nessuna icona, nessun colore: righe e
    /// cifre, come il rendiconto stampato dell'originale.
    pub fn report_page(&self) -> ReportPage {
        let mut page = ReportPage {
            title: format!(
                "{} {}",
                self.report_title.to_uppercase(),
                if self.report_interval == 0 {
                    self.report_year.to_string()
                } else {
                    String::new()
                }
            )
            .trim()
            .to_string(),
            subtitle: self.report_period_text(),
            sections: Vec::new(),
        };
        let compare = self.report_compare && self.report_interval != 2;
        match self.report_tab {
            ReportTab::Income => {
                if let Some(inc) = &self.income {
                    let prev = self.income_prev.clone();
                    for (heading, rows, total, prev_total, prev_rows) in [
                        (
                            "ENTRATE",
                            &inc.income,
                            inc.total_income,
                            prev.as_ref().map(|p| p.total_income).unwrap_or_default(),
                            prev.as_ref().map(|p| &p.income),
                        ),
                        (
                            "SPESE",
                            &inc.expenses,
                            inc.total_expense,
                            prev.as_ref().map(|p| p.total_expense).unwrap_or_default(),
                            prev.as_ref().map(|p| &p.expenses),
                        ),
                    ] {
                        let mut section = ReportSection {
                            heading: heading.to_string(),
                            ..Default::default()
                        };
                        let mut header = vec!["Voce".to_string(), String::new(), "Importo".to_string()];
                        if self.report_show_percent {
                            header.push("%".into());
                        }
                        if compare {
                            header.push(format!("Anno {}", self.report_year - 1));
                            header.push("Variazione".into());
                        }
                        section.rows.push(ReportRow { cells: header, strong: true });
                        if self.report_detail {
                            for row in rows {
                                // Il filtro agisce sulle voci, non sui totali:
                                // il rendiconto resta un documento completo
                                // anche quando si guarda una sola categoria.
                                if !self.report_row_visible(&row.label, &row.detail) {
                                    continue;
                                }
                                let before = prev_rows
                                    .and_then(|list| list.iter().find(|p| p.label == row.label))
                                    .map(|p| p.amount)
                                    .unwrap_or_default();
                                let mut cells = vec![
                                    format!("    {}", row.label),
                                    row.detail.clone(),
                                    self.fmt(row.amount),
                                ];
                                if self.report_show_percent {
                                    cells.push(Self::share(row.amount, total));
                                }
                                if compare {
                                    cells.push(self.fmt(before));
                                    cells.push(self.fmt(row.amount - before));
                                }
                                section.rows.push(ReportRow { cells, strong: false });
                            }
                        }
                        let mut cells = vec![
                            format!("Totale {}", heading.to_lowercase()),
                            String::new(),
                            self.fmt(total),
                        ];
                        if self.report_show_percent {
                            cells.push("100,0%".into());
                        }
                        if compare {
                            cells.push(self.fmt(prev_total));
                            cells.push(self.fmt(total - prev_total));
                        }
                        section.rows.push(ReportRow { cells, strong: true });
                        page.sections.push(section);
                    }
                    let prev_net = prev.as_ref().map(|p| p.net).unwrap_or_default();
                    let mut cells = vec![
                        "RISULTATO NETTO".to_string(),
                        String::new(),
                        self.fmt(inc.net),
                    ];
                    if self.report_show_percent {
                        cells.push(Self::share(inc.net, inc.total_income));
                    }
                    if compare {
                        cells.push(self.fmt(prev_net));
                        cells.push(self.fmt(inc.net - prev_net));
                    }
                    page.sections.push(ReportSection {
                        heading: String::new(),
                        rows: vec![ReportRow { cells, strong: true }],
                        note: String::new(),
                    });
                }
            }
            ReportTab::Worth => {
                let mut section = ReportSection {
                    heading: "CONTI".into(),
                    ..Default::default()
                };
                for (name, _, value) in &self.net_worth.accounts {
                    section.rows.push(ReportRow {
                        cells: vec![name.clone(), self.fmt(*value)],
                        strong: false,
                    });
                }
                if !self.net_worth.investments.is_zero() {
                    section.rows.push(ReportRow {
                        cells: vec!["Portafoglio titoli".into(), self.fmt(self.net_worth.investments)],
                        strong: false,
                    });
                }
                page.sections.push(section);
                page.sections.push(ReportSection {
                    heading: "RIEPILOGO".into(),
                    rows: vec![
                        ReportRow {
                            cells: vec!["Attività".into(), self.fmt(self.net_worth.assets)],
                            strong: true,
                        },
                        ReportRow {
                            cells: vec!["Passività".into(), self.fmt(self.net_worth.liabilities)],
                            strong: true,
                        },
                        ReportRow {
                            cells: vec!["Patrimonio netto".into(), self.fmt(self.net_worth.net)],
                            strong: true,
                        },
                    ],
                    note: String::new(),
                });
            }
            ReportTab::Flow => {
                let mut section = ReportSection {
                    heading: "MESI".into(),
                    ..Default::default()
                };
                section.rows.push(ReportRow {
                    cells: vec![
                        "Mese".into(),
                        "Entrate".into(),
                        "Uscite".into(),
                        "Netto".into(),
                    ],
                    strong: true,
                });
                for month in &self.cashflow {
                    section.rows.push(ReportRow {
                        cells: vec![
                            month_name(&month.month),
                            self.fmt(month.inflow),
                            self.fmt(month.outflow),
                            self.fmt(month.net()),
                        ],
                        strong: false,
                    });
                }
                page.sections.push(section);
            }
            ReportTab::Tax => {
                if let Some(tax) = &self.tax {
                    let mut section = ReportSection {
                        heading: "VOCI".into(),
                        ..Default::default()
                    };
                    for row in &tax.rows {
                        section.rows.push(ReportRow {
                            cells: vec![row.label.clone(), self.fmt(row.amount)],
                            strong: false,
                        });
                    }
                    section.note = "Stima indicativa: non sostituisce il calcolo di un professionista."
                        .into();
                    page.sections.push(section);
                }
            }
        }
        page
    }

    /// Documento PDF del rendiconto corrente, senza aprire finestre.
    pub fn report_doc(&self) -> PdfDoc {
        let page = self.report_page();
        let mut doc = PdfDoc::new("Rendiconto");
        self.printer.apply(&mut doc);
        self.write_page(&mut doc, &page);
        doc
    }

    /// Scrive sul PDF una pagina già impaginata: la usano rendiconto e
    /// registro, così intestazione, colonne e piè di pagina non divergono.
    fn write_page(&self, doc: &mut PdfDoc, page: &ReportPage) {
        doc.heading(&page.title);
        if !page.subtitle.is_empty() {
            doc.small(&page.subtitle);
        }
        let widths = page.widths();
        for section in &page.sections {
            doc.space(6.0);
            if !section.heading.is_empty() {
                doc.text(&section.heading);
                doc.separator();
            }
            for row in &section.rows {
                doc.row(&row.cells, &widths);
            }
            if !section.note.is_empty() {
                doc.space(4.0);
                doc.small(&section.note);
            }
        }
        doc.space(14.0);
        doc.small(&format!(
            "Cifra — archivio: {}",
            self.db_path.display()
        ));
    }

    /// Il registro del conto selezionato impaginato come il PDF: intestazione,
    /// una riga per operazione con il saldo progressivo e i totali finali.
    /// L'anteprima a schermo e il documento stampato leggono da qui.
    pub fn register_page(&self) -> ReportPage {
        let account_id = self.selected_account;
        let account = account_id.and_then(|id| self.accounts.iter().find(|a| a.id == id));
        let name = account
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Registro".to_string());
        let kind = account.map(|a| a.kind.label()).unwrap_or("Conto");
        let currency = account
            .map(|a| a.currency.clone())
            .unwrap_or_else(|| self.db.base_currency());
        let balance = account_id
            .and_then(|id| self.db.balance(id).ok())
            .unwrap_or_default();
        // Il registro stampato è sempre quello del conto selezionato, anche se
        // la stampa parte da un'altra pagina: il filtro del conto non dipende
        // dalla pagina corrente come in `tx_filter`.
        let filter = TxFilter {
            account_id,
            ..self.tx_filter()
        };
        let views = self.db.transactions(&filter).unwrap_or_default();
        let mut page = ReportPage {
            title: format!("REGISTRO — {}", name.to_uppercase()),
            subtitle: format!(
                "{kind} · {currency} · saldo {}",
                self.fmt(balance)
            ),
            sections: Vec::new(),
        };

        let section = if self.printer.style == PrintStyle::Summary {
            // Modello «Sintesi per categoria»: niente singole operazioni, solo
            // i totali, come il riepilogo stampato dell'originale.
            let mut totals: Vec<(String, Money)> = Vec::new();
            for view in &views {
                let label = if view.tx.transfer_account_id.is_some() {
                    format!("Trasferimento → {}", view.transfer_name)
                } else if view.category_name.is_empty() {
                    "Senza categoria".to_string()
                } else {
                    view.category_name.clone()
                };
                match totals.iter_mut().find(|(name, _)| *name == label) {
                    Some((_, amount)) => *amount += view.tx.amount,
                    None => totals.push((label, view.tx.amount)),
                }
            }
            totals.sort_by(|a, b| b.1.cents().abs().cmp(&a.1.cents().abs()));
            let mut section = ReportSection {
                heading: "SINTESI PER CATEGORIA".to_string(),
                ..Default::default()
            };
            section.rows.push(ReportRow {
                cells: vec!["Categoria".into(), "Importo".into()],
                strong: true,
            });
            for (name, amount) in &totals {
                section.rows.push(ReportRow {
                    cells: vec![name.clone(), self.fmt(*amount)],
                    strong: false,
                });
            }
            section.note = format!("{} categorie · modello sintetico", totals.len());
            section
        } else {
            let detailed = self.printer.style == PrintStyle::Detailed;
            let mut section = ReportSection {
                heading: "OPERAZIONI".to_string(),
                ..Default::default()
            };
            let mut header = vec![
                "Data".to_string(),
                "Descrizione".to_string(),
                "Categoria".to_string(),
                "Importo".to_string(),
                "Saldo".to_string(),
            ];
            if detailed {
                header.push("R".to_string());
            }
            section.rows.push(ReportRow { cells: header, strong: true });
            for view in &views {
                let description = if view.tx.payee.is_empty() {
                    view.tx.memo.clone()
                } else if view.tx.memo.is_empty() {
                    view.tx.payee.clone()
                } else {
                    format!("{} · {}", view.tx.payee, view.tx.memo)
                };
                let category = if view.tx.transfer_account_id.is_some() {
                    format!("Trasf. → {}", view.transfer_name)
                } else {
                    view.category_name.clone()
                };
                let mut cells = vec![
                    view.tx.date.format("%d/%m/%Y").to_string(),
                    if description.is_empty() { "—".into() } else { description },
                    category,
                    self.fmt(view.tx.amount),
                    self.fmt(view.running_balance),
                ];
                if detailed {
                    cells.push(if view.tx.cleared { "✓".into() } else { String::new() });
                }
                section.rows.push(ReportRow { cells, strong: false });
            }
            section.note = format!(
                "{} operazioni · modello {}",
                views.len(),
                self.printer.style.label().to_lowercase()
            );
            section
        };
        page.sections.push(section);

        let income: Money = views
            .iter()
            .filter(|v| v.tx.amount.cents() > 0)
            .map(|v| v.tx.amount)
            .sum();
        let expense: Money = views
            .iter()
            .filter(|v| v.tx.amount.cents() < 0)
            .map(|v| v.tx.amount)
            .sum();
        let opening = account.map(|a| a.opening_balance).unwrap_or_default();
        page.sections.push(ReportSection {
            heading: "RIEPILOGO".to_string(),
            rows: vec![
                ReportRow {
                    cells: vec!["Saldo iniziale".into(), self.fmt(opening)],
                    strong: false,
                },
                ReportRow {
                    cells: vec!["Entrate".into(), self.fmt(income)],
                    strong: false,
                },
                ReportRow {
                    cells: vec!["Uscite".into(), self.fmt(expense.abs())],
                    strong: false,
                },
                ReportRow {
                    cells: vec!["Saldo del conto".into(), self.fmt(balance)],
                    strong: true,
                },
            ],
            note: "Saldo finale calcolato sulle operazioni del registro.".into(),
        });
        page
    }

    /// PDF del registro: stessa impaginazione dell'anteprima, con numerazione
    /// delle pagine perché un registro lungo ne occupa più d'una.
    pub fn register_doc(&self) -> PdfDoc {
        let page = self.register_page();
        let mut doc = PdfDoc::new("Registro");
        self.printer.apply(&mut doc);
        doc.set_footer("Registro");
        self.write_page(&mut doc, &page);
        doc
    }

    /// Rendiconto in formato SpreadsheetML (`.xls`): è il file che Excel,
    /// LibreOffice e Numbers aprono come foglio di calcolo. Non serve alcuna
    /// libreria esterna e il contenuto resta leggibile a occhio.
    pub fn report_xls(&self) -> String {
        fn esc(text: &str) -> String {
            text.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
        }
        let page = self.report_page();
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <?mso-application progid=\"Excel.Sheet\"?>\n\
             <Workbook xmlns=\"urn:schemas-microsoft-com:office:spreadsheet\"\n\
             xmlns:ss=\"urn:schemas-microsoft-com:office:spreadsheet\">\n\
             <Styles><Style ss:ID=\"head\"><Font ss:Bold=\"1\"/></Style></Styles>\n\
             <Worksheet ss:Name=\"Rendiconto\"><Table>\n",
        );
        let mut row = |cells: &[&str], head: bool| {
            out.push_str("<Row>");
            for cell in cells {
                if head {
                    out.push_str(&format!(
                        "<Cell ss:StyleID=\"head\"><Data ss:Type=\"String\">{}</Data></Cell>",
                        esc(cell)
                    ));
                } else {
                    out.push_str(&format!(
                        "<Cell><Data ss:Type=\"String\">{}</Data></Cell>",
                        esc(cell)
                    ));
                }
            }
            out.push_str("</Row>\n");
        };
        row(&[&page.title], true);
        if !page.subtitle.is_empty() {
            row(&[&page.subtitle], false);
        }
        row(&[""], false);
        for section in &page.sections {
            if !section.heading.is_empty() {
                row(&[&section.heading], true);
            }
            for r in &section.rows {
                let cells: Vec<&str> = r.cells.iter().map(String::as_str).collect();
                row(&cells, r.strong);
            }
            if !section.note.is_empty() {
                row(&[&section.note], false);
            }
            row(&[""], false);
        }
        out.push_str("</Table></Worksheet></Workbook>\n");
        out
    }

    /// Salva il rendiconto corrente come foglio di calcolo.
    pub fn export_report_excel(&mut self) -> anyhow::Result<()> {
        let path = rfd::FileDialog::new()
            .set_title("Esporta il rendiconto in Excel")
            .set_file_name(format!("rendiconto_{}.xls", self.report_year))
            .add_filter("Foglio di calcolo", &["xls"])
            .save_file();
        let Some(path) = path else { return Ok(()) };
        std::fs::write(&path, self.report_xls())?;
        self.notify(format!("Rendiconto esportato: {}", path.display()));
        Ok(())
    }

    /// Byte del PDF del registro, verificabili senza aprire finestre.
    pub fn register_pdf_bytes(&self) -> Vec<u8> {
        let mut doc = self.register_doc();
        doc.finish()
    }

    /// Stampa il registro del conto selezionato (PDF + stampante scelta).
    pub fn print_register(&mut self) -> anyhow::Result<Option<bool>> {
        let doc = self.register_doc();
        let name = self
            .selected_account
            .map(|id| self.account_name(id))
            .unwrap_or_else(|| "registro".into());
        let safe: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        self.save_pdf(doc, &format!("registro_{safe}.pdf"))
    }

    /// Byte del PDF: la stessa cosa che finisce su disco, verificabile nei test.
    pub fn report_pdf_bytes(&self) -> Vec<u8> {
        let mut doc = self.report_doc();
        doc.finish()
    }

    /// PDF del rendiconto per la finestra «Stampa rendiconto»: `from`/`to`
    /// (1-based) limitano le pagine quando si sceglie «Pagine».
    pub fn report_pdf_bytes_pages(&self, from: Option<usize>, to: Option<usize>) -> Vec<u8> {
        let mut doc = self.report_doc();
        if let (Some(from), Some(to)) = (from, to) {
            doc.keep_pages(from, to);
        }
        doc.finish()
    }

    /// Stampa il rendiconto: PDF salvato e inviato alla stampante.
    pub fn print_report(&mut self) -> anyhow::Result<Option<bool>> {
        let doc = self.report_doc();
        self.save_pdf(doc, &format!("rendiconto_{}.pdf", self.report_year))
    }

    /// Costruisce il PDF degli assegni senza aprire finestre: è la parte
    /// verificabile da un test, mentre [`MoneyApp::print_cheques`] aggiunge il
    /// salvataggio su disco.
    pub fn cheques_document(
        &mut self,
        ids: &[i64],
        first_number: u32,
    ) -> anyhow::Result<(Vec<u8>, usize)> {
        anyhow::ensure!(!ids.is_empty(), "Selezionare almeno un assegno");
        let mut number = if first_number == 0 {
            self.cheques.start_number
        } else {
            first_number
        };
        let mut rows = Vec::new();
        for id in ids {
            let Some(tx) = self.db.transaction(*id)? else {
                continue;
            };
            let mut payee = tx.payee.clone();
            if let Some(account) = tx.transfer_account_id {
                if payee.trim().is_empty() {
                    payee = self.account_name(account);
                }
            }
            let memo = if tx.memo.trim().is_empty() {
                self.cheques.memo.clone()
            } else {
                tx.memo.clone()
            };
            rows.push(cheques::ChequeRow {
                number,
                date: tx.date.format("%d/%m/%Y").to_string(),
                payee,
                amount: tx.amount.cents().unsigned_abs() as i64,
                amount_text: cheques::amount_in_words(tx.amount.cents().unsigned_abs() as i64),
                memo,
            });
            number += 1;
        }
        anyhow::ensure!(!rows.is_empty(), "Nessun assegno da stampare");
        let count = rows.len();
        Ok((cheques::cheques_pdf(&self.cheques, &rows), count))
    }

    /// Esporta il riepilogo fiscale in CSV (File > Esporta nel Rendiconto
    /// fiscale). È il formato che l'originale passava al commercialista.
    pub fn export_tax(&mut self) -> anyhow::Result<()> {
        let tax = self
            .tax
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Nessun dato fiscale disponibile"))?;
        let mut out = String::from("Voce;Importo\n");
        for row in &tax.rows {
            out.push_str(&format!(
                "{};{:.2}\n",
                row.label.replace(';', ","),
                row.amount.units()
            ));
        }
        let path = rfd::FileDialog::new()
            .set_title("Esporta il rendiconto fiscale")
            .set_file_name(format!("rendiconto_fiscale_{}.csv", self.report_year))
            .add_filter("CSV", &["csv"])
            .save_file();
        let Some(path) = path else { return Ok(()) };
        std::fs::write(&path, out)?;
        self.notify(format!("Rendiconto fiscale esportato: {}", path.display()));
        Ok(())
    }

    /// Stampa gli assegni selezionati (File > Stampa assegni).
    pub fn print_cheques(&mut self, ids: &[i64], first_number: u32) -> anyhow::Result<usize> {
        let (bytes, count) = self.cheques_document(ids, first_number)?;
        let path = rfd::FileDialog::new()
            .set_title("Salva gli assegni")
            .set_file_name("assegni.pdf")
            .add_filter("PDF", &["pdf"])
            .save_file();
        if let Some(path) = path {
            std::fs::write(&path, &bytes)?;
            self.notify(format!("{count} assegni salvati in {}", path.display()));
        }
        Ok(count)
    }

    /// Importa un estratto conto OFX/QFX, riconciliando le operazioni già presenti.
    fn import_ofx_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Importa estratto conto OFX/QFX")
            .add_filter("Estratto conto OFX/QFX", &["ofx", "qfx"])
            .add_filter("Tutti i file", &["*"])
            .pick_file();
        let Some(path) = file else { return };
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(err) => {
                self.notify(format!("Lettura non riuscita: {err}"));
                return;
            }
        };
        let text = String::from_utf8_lossy(&bytes).to_string();
        self.push_undo("importazione OFX");
        let Some(account_id) = self.selected_account.or_else(|| self.accounts.first().map(|a| a.id)) else {
            self.notify("Creare prima un conto su cui importare l'estratto conto.");
            return;
        };
        match self.import_ofx_text(&text, account_id) {
            Ok((inserted, matched, skipped)) => self.notify(format!(
                "Estratto OFX importato in '{}': {} nuove operazioni, {} riconciliate, {} già presenti.",
                self.account_name(account_id),
                inserted,
                matched,
                skipped
            )),
            Err(err) => self.notify(format!("Importazione OFX non riuscita: {err}")),
        }
    }

    /// Importa un estratto OFX già letto: restituisce (nuove, riconciliate, già presenti).
    pub fn import_ofx_text(
        &mut self,
        text: &str,
        account_id: i64,
    ) -> anyhow::Result<(usize, usize, usize)> {
        let statement = crate::ofx::parse(text)?;
        let mut inserted = 0usize;
        let mut matched = 0usize;
        let mut skipped = 0usize;
        for t in &statement.transactions {
            let fitid = if t.fitid.trim().is_empty() {
                format!("{}|{}|{}", t.date, t.amount.cents(), t.payee)
            } else {
                t.fitid.clone()
            };
            if self.db.ofx_seen(account_id, &fitid)? {
                skipped += 1;
                continue;
            }
            match self
                .db
                .find_matching_transaction(account_id, t.date, t.amount)?
            {
                Some(id) => {
                    self.db.set_cleared(id, true)?;
                    self.db.mark_ofx_import(account_id, &fitid, id)?;
                    matched += 1;
                }
                None => {
                    let mut tx = Transaction::new(account_id, t.date, t.amount);
                    tx.payee = if t.payee.trim().is_empty() { t.memo.clone() } else { t.payee.clone() };
                    tx.memo = t.memo.clone();
                    tx.number = t.check_number.clone();
                    tx.cleared = true;
                    let id = self.db.save_transaction(&mut tx)?;
                    self.db.mark_ofx_import(account_id, &fitid, id)?;
                    inserted += 1;
                }
            }
        }
        self.reload();
        Ok((inserted, matched, skipped))
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        self.status = msg.clone();
        self.toast = Some((msg, Instant::now()));
    }

    // ------------------------------------------------ annulla (istantanee)

    /// Salva un'istantanea coerente del database prima di un'operazione che
    /// distrugge dati. L'Annulla la rimette al posto dell'archivio vivo.
    ///
    /// Si tiene un massimo di dieci istantanee: oltretutto il file è piccolo
    /// (una copia del database di esempio pesa meno di un megabyte).
    pub fn push_undo(&mut self, label: impl Into<String>) {
        let dir = self.snapshot_dir.clone();
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        self.undo_seq += 1;
        // Il nome include il processo e la sequenza: due finestre (o due prove
        // in parallelo) non devono sovrascriversi le istantanee a vicenda.
        static SNAPSHOT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let unique = SNAPSHOT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = dir.join(format!(
            "undo-{}-{unique:06}-{:06}.db",
            std::process::id(),
            self.undo_seq
        ));
        if self.db.backup_to(&path).is_err() {
            return;
        }
        self.undo_stack.push((label.into(), path));
        while self.undo_stack.len() > 10 {
            if let Some((_, old)) = self.undo_stack.first().cloned() {
                let _ = std::fs::remove_file(old);
            }
            self.undo_stack.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn undo_label(&self) -> &str {
        self.undo_stack
            .last()
            .map(|(label, _)| label.as_str())
            .unwrap_or("")
    }

    pub fn undo(&mut self) {
        let Some((label, path)) = self.undo_stack.pop() else {
            self.notify("Nulla da annullare.");
            return;
        };
        match self.db.restore_from_snapshot(&path) {
            Ok(()) => {
                self.selected_tx = None;
                self.reload();
                self.notify(format!("Annullato: {label}"));
            }
            Err(err) => self.notify(format!("Annullamento non riuscito: {err}")),
        }
        let _ = std::fs::remove_file(&path);
    }

    // --------------------------------------------- cronologia e preferiti

    /// Vai a una pagina registrandola nella cronologia, come i pulsanti
    /// Indietro/Avanti dell'originale.
    pub fn goto(&mut self, page: Page) {
        self.page = page;
        if page == Page::Register && self.selected_account.is_none() {
            self.selected_account = self.accounts.first().map(|a| a.id);
        }
        if page == Page::Transactions {
            self.period = Period::All;
        }
        if self.history.get(self.history_pos) != Some(&page) {
            self.history.truncate(self.history_pos + 1);
            self.history.push(page);
            while self.history.len() > 30 {
                self.history.remove(0);
            }
            self.history_pos = self.history.len().saturating_sub(1);
        }
        self.reload();
    }

    pub fn can_back(&self) -> bool {
        self.history_pos > 0
    }

    pub fn can_forward(&self) -> bool {
        self.history_pos + 1 < self.history.len()
    }

    pub fn back(&mut self) {
        if self.can_back() {
            self.history_pos -= 1;
            self.page = self.history[self.history_pos];
            self.reload();
        }
    }

    pub fn forward(&mut self) {
        if self.can_forward() {
            self.history_pos += 1;
            self.page = self.history[self.history_pos];
            self.reload();
        }
    }

    fn save_favorites(&self) {
        let joined: Vec<&str> = self.favorites.iter().map(|p| p.key()).collect();
        let _ = self.db.set_setting("favorites", &joined.join(","));
    }

    pub fn load_favorites(&mut self) {
        let raw = self.db.setting("favorites").unwrap_or_default();
        self.favorites = raw
            .split(',')
            .filter_map(|key| Page::from_key(key.trim()))
            .collect();
    }

    /// Aggiunge o toglie la pagina corrente dai Preferiti.
    pub fn toggle_favorite(&mut self) {
        if let Some(pos) = self.favorites.iter().position(|p| *p == self.page) {
            self.favorites.remove(pos);
            self.save_favorites();
            self.notify(format!("{} rimossa dai Preferiti.", self.page.title()));
        } else {
            self.favorites.push(self.page);
            self.save_favorites();
            self.notify(format!("{} aggiunta ai Preferiti.", self.page.title()));
        }
    }

    pub fn is_favorite(&self, page: Page) -> bool {
        self.favorites.contains(&page)
    }

    /// Sostituisce l'elenco dei Preferiti ("Scegli conti preferiti").
    pub fn set_favorites(&mut self, list: Vec<Page>) {
        self.favorites = list;
        self.save_favorites();
        self.notify(format!("{} preferiti salvati.", self.favorites.len()));
    }

    // ------------------------------------------------------------ appunti

    /// Copia negli appunti interni l'operazione selezionata nel registro.
    pub fn copy_selected(&mut self) -> bool {
        let Some(id) = self.selected_tx else {
            self.notify("Selezionare un'operazione nel registro da copiare.");
            return false;
        };
        match self.db.transaction(id) {
            Ok(Some(tx)) => {
                self.clip = Some(tx);
                self.notify("Operazione copiata negli appunti.");
                true
            }
            _ => {
                self.notify("Operazione non trovata.");
                false
            }
        }
    }

    pub fn cut_selected(&mut self) {
        if self.copy_selected() {
            let id = self.clip.as_ref().map(|t| t.id).unwrap_or(0);
            if id != 0 {
                self.push_undo("Taglia operazione");
                if self.db.delete_transaction(id).is_ok() {
                    self.selected_tx = None;
                    self.reload();
                    self.notify("Operazione tagliata: Incolla la ricrea.");
                }
            }
        }
    }

    /// Ricrea l'operazione negli appunti con la data di oggi, nel conto
    /// selezionato se presente. È il comportamento di Money: copia e incolla
    /// produce una nuova operazione, non un duplicato con lo stesso id.
    pub fn paste_clip(&mut self) {
        let Some(src) = self.clip.clone() else {
            self.notify("Gli appunti sono vuoti.");
            return;
        };
        self.push_undo("Incolla operazione");
        let mut tx = src.clone();
        tx.id = 0;
        tx.date = today();
        tx.cleared = false;
        tx.number.clear();
        if let Some(account) = self.selected_account {
            if self.db.account(account).ok().flatten().is_some() {
                tx.account_id = account;
            }
        }
        match self.db.save_transaction(&mut tx) {
            Ok(_) => {
                self.reload();
                self.notify("Operazione incollata con la data di oggi.");
            }
            Err(err) => self.notify(format!("Incolla non riuscito: {err}")),
        }
    }

    // ------------------------------------------- file, password, quotazioni

    pub fn has_password(&self) -> bool {
        self.db.setting("file_password").is_some()
    }

    /// Imposta o rimuove (`None`) la password. Si salva solo l'impronta.
    pub fn set_password(&mut self, password: Option<&str>) {
        match password {
            Some(pw) if !pw.is_empty() => {
                let hash = auth::hash_password(pw);
                let _ = self.db.set_setting("file_password", &hash);
                self.locked = false;
                self.notify("Password impostata: verrà richiesta al prossimo avvio.");
            }
            _ => {
                let _ = self.db.conn.execute("DELETE FROM settings WHERE key='file_password'", []);
                self.locked = false;
                self.notify("Password rimossa.");
            }
        }
    }

    pub fn unlock(&mut self, password: &str) -> bool {
        let stored = self.db.setting("file_password").unwrap_or_default();
        if auth::verify_password(&stored, password) {
            self.locked = false;
            self.notify("Archivio sbloccato.");
            true
        } else {
            false
        }
    }

    /// Crea un archivio nuovo e vuoto e lo apre al posto di quello corrente.
    pub fn new_file(&mut self, name: &str) -> anyhow::Result<()> {
        let clean: String = name
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
            .collect();
        let clean = clean.trim().to_string();
        anyhow::ensure!(!clean.is_empty(), "Indicare un nome per il file");
        let path = storage::data_dir().join(format!("{clean}.db"));
        anyhow::ensure!(!path.exists(), "Esiste già un file con questo nome");
        self.db = Db::open_blank(&path)?;
        self.db_path = path;
        storage::set_current_db(&self.db_path);
        // Le istantanee appartengono all'archivio precedente: vanno rimosse,
        // altrimenti l'Annulla del nuovo file riporterebbe i dati vecchi. Si
        // tolgono quelle di questa sessione, non tutta la cartella: può
        // contenere le istantanee di un'altra finestra aperta.
        for (_, snapshot) in std::mem::take(&mut self.undo_stack) {
            let _ = std::fs::remove_file(snapshot);
        }
        self.history = vec![Page::Home];
        self.history_pos = 0;
        self.page = Page::Home;
        self.selected_account = None;
        self.selected_tx = None;
        self.locked = false;
        self.printer = PrinterSettings::load(&self.db);
        self.cheques = ChequeSettings::default();
        self.advice = AdviceSettings::load(&self.db);
        self.invoice_settings = InvoiceSettings::load(&self.db);
        self.favorites.clear();
        self.reload();
        self.notify(format!("Nuovo file creato: {clean}.db"));
        Ok(())
    }

    /// Applica i prezzi e i simboli scelti in «Aggiorna quotazioni».
    ///
    /// I prezzi arrivano già convertiti nella valuta base (Yahoo quota in euro
    /// o in dollari). `set_security_price` sposta il prezzo precedente in
    /// `prev_close`, così la variazione giornaliera si ricalcola da sola.
    pub fn apply_quotes(
        &mut self,
        prices: &[(i64, Price)],
        symbols: &[(i64, String)],
    ) -> anyhow::Result<usize> {
        let mut updated = 0usize;
        for (id, price) in prices {
            self.db.set_security_price(*id, *price)?;
            updated += 1;
        }
        if !symbols.is_empty() {
            // Rilettura dopo i prezzi: il salvataggio del titolo riscrive anche
            // il prezzo, e una copia vecchia lo riporterebbe indietro.
            let fresh = self.db.securities()?;
            for (id, symbol) in symbols {
                if let Some(mut sec) = fresh.iter().find(|s| s.id == *id).cloned() {
                    if sec.symbol != *symbol {
                        sec.symbol = symbol.clone();
                        self.db.save_security(&mut sec)?;
                    }
                }
            }
        }
        self.reload();
        if updated == 0 && symbols.is_empty() {
            self.notify("Nessun prezzo modificato.");
        } else {
            self.notify(format!("{updated} quotazioni aggiornate."));
        }
        Ok(updated)
    }

    pub fn open_new_transaction(&mut self) {
        self.dialog = Some(Dialog::Transaction(super::dialogs::TxForm::new(
            self.selected_account.unwrap_or(1),
        )));
    }

    pub fn edit_transaction(&mut self, id: i64) {
        if let Ok(Some(tx)) = self.db.transaction(id) {
            self.dialog = Some(Dialog::Transaction(super::dialogs::TxForm::from_tx(&tx)));
        }
    }

    pub fn select_account(&mut self, id: i64) {
        self.selected_account = Some(id);
        self.page = Page::Register;
        self.period = Period::All;
        self.search.clear();
        self.reload();
    }

    pub fn apply(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewTransaction => self.open_new_transaction(),
            Action::NewAccount => {
                self.dialog = Some(Dialog::AccountWizard(
                    super::dialogs::AccountWizardForm::new(),
                ));
            }
            Action::NewCategory => {
                self.dialog = Some(Dialog::Category(super::dialogs::CategoryForm::new()));
            }
            Action::NewHolding => {
                self.dialog = Some(Dialog::Holding(super::dialogs::HoldingForm::new()));
            }
            Action::NewInvestment(mode) => {
                let account = self
                    .invest_account
                    .or_else(|| {
                        self.accounts
                            .iter()
                            .find(|a| a.kind == AccountKind::Investment)
                            .map(|a| a.id)
                    })
                    .or_else(|| self.selected_account);
                self.dialog = Some(if mode == 0 {
                    Dialog::InvestWizard(super::dialogs::InvestWizardForm::new(
                        account,
                        &self.securities,
                    ))
                } else {
                    Dialog::Invest(super::dialogs::InvestForm::new(
                        account,
                        &self.securities,
                        mode,
                    ))
                });
            }
            Action::NewSecurity => {
                self.dialog = Some(Dialog::Security(super::dialogs::SecurityForm::new()));
            }
            Action::NewInvoice(kind) => {
                self.dialog = Some(Dialog::Invoice(super::dialogs::InvoiceForm::new(
                    kind,
                    None,
                    &self.parties,
                )));
            }
            Action::NewParty => {
                self.dialog = Some(Dialog::Party(super::dialogs::PartyForm::new()));
            }
            Action::NewLoan => {
                self.dialog = Some(Dialog::NewLoan(super::dialogs::NewLoanForm::new()));
            }
            Action::NewBudget => {
                self.dialog = Some(Dialog::Budget(super::dialogs::BudgetForm::new(
                    self.month.clone(),
                )));
            }
            Action::NewScheduled => {
                let account = self
                    .selected_account
                    .or_else(|| self.accounts.first().map(|a| a.id))
                    .unwrap_or(1);
                self.dialog = Some(Dialog::Scheduled(super::dialogs::ScheduledForm::new(
                    account,
                )));
            }
            Action::LoanSetup => {
                let account = self
                    .loan_account_id
                    .or_else(|| self.selected_account)
                    .or_else(|| self.accounts.iter().find(|a| a.kind == AccountKind::Loan).map(|a| a.id));
                if let Some(account) = account {
                    self.dialog = Some(Dialog::LoanSetup(super::dialogs::LoanSetupForm::new(
                        account,
                    )));
                } else {
                    self.notify("Creare prima un conto di tipo Prestito.");
                }
            }
            Action::AdjustLoan(kind) => {
                if self.loan.schedule.is_empty() {
                    self.refresh_loan();
                }
                self.dialog = Some(Dialog::LoanAdjust(super::dialogs::LoanAdjustForm::new(
                    kind,
                    self.loan_account_id,
                )));
            }
            Action::Reconcile => {
                let account = self
                    .selected_account
                    .or_else(|| self.accounts.first().map(|a| a.id));
                if let Some(account) = account {
                    self.dialog = Some(Dialog::Reconcile(super::dialogs::ReconcileForm::new(
                        account,
                    )));
                } else {
                    self.notify("Creare prima un conto da riconciliare.");
                }
            }
            Action::ImportMny => self.import_mny_dialog(),
            Action::ImportQif => self.import_qif_dialog(),
            Action::ImportOfx => self.import_ofx_dialog(),
            Action::ImportCsv => self.import_csv_dialog(),
            Action::ExportQif => self.export_qif_dialog(),
            Action::ExportCsv => self.export_csv_dialog(),
            Action::ExportOfx => self.export_ofx_dialog(),
            Action::ExportExcel => {
                if let Err(err) = self.export_report_excel() {
                    self.notify(format!("Esportazione non riuscita: {err}"));
                }
            }
            Action::PrintReport => {
                if let Err(err) = self.print_report() {
                    self.notify(format!("Stampa non riuscita: {err}"));
                }
            }
            Action::Backup => self.backup_dialog(),
            Action::Restore => self.restore_dialog(),
            Action::Reset => {
                self.dialog = Some(Dialog::Confirm {
                    message: "Ripristinare i dati originali? Tutte le modifiche andranno perse."
                        .into(),
                    action: ConfirmAction::ResetSeed,
                });
            }
            Action::About => self.dialog = Some(Dialog::About),
            Action::DialogCatalog => {
                self.dialog = Some(Dialog::TemplateCatalog(
                    super::dialogs_catalog::CatalogForm::new(),
                ));
            }
            Action::PortfolioColumns => {
                self.dialog = Some(Dialog::PortfolioColumns(
                    super::dialogs::PortfolioColumnsForm::new(self.portfolio_view.clone()),
                ));
            }
            Action::PortfolioGrouping => {
                self.dialog = Some(Dialog::PortfolioGrouping(
                    super::dialogs::PortfolioGroupingForm::new(self.portfolio_view.grouping),
                ));
            }
            Action::AutoBudget => {
                self.dialog =
                    Some(Dialog::AutoBudget(super::dialogs::AutoBudgetForm::new(&self.db)));
            }
            Action::Help => self.open_context_help(),
            Action::HelpTopic(topic) => {
                if let Some(index) = crate::help::TOPICS.iter().position(|(title, _)| *title == topic) {
                    self.help_topic = index;
                    self.help_search.clear();
                }
                self.goto(Page::Help);
            }
            Action::Goto(page) => self.goto(page),
            Action::Back => self.back(),
            Action::Forward => self.forward(),
            Action::Undo => self.undo(),
            Action::Cut => self.cut_selected(),
            Action::Copy => {
                self.copy_selected();
            }
            Action::Paste => self.paste_clip(),
            Action::AddFavorite => self.toggle_favorite(),
            Action::ChooseFavorites => {
                self.dialog = Some(Dialog::Favorites(self.favorites.clone()));
            }
            Action::OpenArchive => self.open_archive_dialog(),
            Action::OpenRecentArchive(path) => {
                if let Err(err) = self.open_archive(&path) {
                    self.notify(format!("Apertura non riuscita: {err}"));
                }
            }
            Action::NewFile => self.dialog = Some(Dialog::NewFile(Default::default())),
            Action::Password => self.dialog = Some(Dialog::Password(Default::default())),
            Action::ReportPageSetup => {
                self.dialog = Some(Dialog::ReportPrint(self.printer.clone()));
            }
            Action::PrintPreview => {
                self.preview_page = 0;
                self.dialog = Some(Dialog::PrintPreview(PreviewKind::Report));
            }
            Action::PrintRegister => {
                self.preview_page = 0;
                self.dialog = Some(Dialog::PrintPreview(PreviewKind::Register));
            }
            Action::PrinterSetup => {
                self.dialog = Some(Dialog::Printer(self.printer.clone()));
            }
            Action::CheckSetup => {
                self.dialog = Some(Dialog::ChequeSetup(self.cheques.clone()));
            }
            Action::PrintChecks => {
                self.dialog = Some(Dialog::PrintCheques(Default::default()));
            }
            Action::InvoiceSetup => {
                self.dialog = Some(Dialog::InvoiceSetup(self.invoice_settings.clone()));
            }
            Action::FindReplace => {
                self.find.result = None;
                self.dialog = Some(Dialog::FindReplace(self.find.clone()));
            }
            Action::AdviceSettings => {
                self.dialog = Some(Dialog::Advice(self.advice.clone()));
            }
            Action::OnlineServices => self.dialog = Some(Dialog::Online),
            Action::Options => self.dialog = Some(Dialog::Options),
            Action::Archive => match self.db.archive(&format!("Archivio {}", today())) {
                Ok(_) => {
                    let count = self.db.archive_count().unwrap_or(0);
                    self.notify(format!("Archivio creato: {count} archivi presenti."));
                }
                Err(err) => self.notify(format!("Archiviazione non riuscita: {err}")),
            },
            Action::ExportTax => {
                if let Err(err) = self.export_tax() {
                    self.notify(format!("Esportazione fiscale non riuscita: {err}"));
                }
            }
            Action::PrintInvoice => {
                if let Some(invoice) = self.invoices.last() {
                    let id = invoice.id;
                    if let Err(err) = self.print_invoice(id) {
                        self.notify(format!("Stampa fattura non riuscita: {err}"));
                    }
                } else {
                    self.goto(Page::Invoices);
                    self.notify("Nessuna fattura: crearne una da Strumenti > Fattura.");
                }
            }
            Action::SetViewMode(mode) => {
                self.view_mode = mode.min(2);
                let _ = self.db.set_setting("view_mode", &self.view_mode.to_string());
                self.notify(format!(
                    "Visualizzazione: {}",
                    ["Base", "Completa", "Personalizzata"][self.view_mode]
                ));
            }
            Action::UpdateQuotes => {
                let openings: Vec<Holding> = self.holdings.iter().map(|h| h.holding.clone()).collect();
                self.dialog = Some(Dialog::Quotes(super::dialogs::QuotesForm::new(
                    &self.securities,
                    &openings,
                    &self.settings_currency,
                )));
            }
            Action::SelectAccount(id) => self.select_account(id),
            Action::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    fn import_mny_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Apri un file di Cifra")
            // Solo i formati che il lettore MSISAM/Jet 4 sa davvero aprire:
            // il file personale `.mny` e i suoi backup `.mbf`.
            .add_filter("File di Cifra (.mny, .mbf)", &["mny", "mbf"])
            .add_filter("Tutti i file", &["*"])
            .pick_file();
        if let Some(path) = file {
            // Gli archivi protetti da password MSISAM vanno aperti chiedendo la
            // password nella finestra originale, non fallendo con un errore.
            if mny::requires_password(&path) {
                self.dialog = Some(super::dialogs::Dialog::MnyPassword(
                    super::dialogs::MnyPasswordForm::new(path),
                ));
                return;
            }
            self.push_undo("importazione .mny");
            match mny::import_mny(&mut self.db, &path) {
                Ok(report) => {
                    self.import_report = Some(report.clone());
                    self.period = Period::All;
                    self.reload();
                    self.dialog = Some(Dialog::Import(report));
                }
                Err(err) => self.notify(format!("Importazione non riuscita: {err}")),
            }
        }
    }

    fn import_qif_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Importa un file QIF")
            .add_filter("QIF (Quicken)", &["qif"])
            .add_filter("Tutti i file", &["*"])
            .pick_file();
        let Some(path) = file else { return };
        let account = self
            .selected_account
            .or_else(|| self.accounts.first().map(|a| a.id));
        let Some(account_id) = account else {
            self.notify("Creare prima un conto per importare il file QIF.");
            return;
        };
        self.push_undo("importazione QIF");
        match crate::qif::import(&mut self.db, &path, account_id) {
            Ok(report) => {
                self.reload();
                self.notify(format!(
                    "QIF importato in '{}': {} operazioni ({} ignorate, {} categorie sconosciute).",
                    report.account, report.inserted, report.skipped, report.unknown_categories
                ));
            }
            Err(err) => self.notify(format!("Importazione QIF non riuscita: {err}")),
        }
    }

    fn import_csv_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Importa operazioni da un foglio di calcolo")
            .add_filter("CSV", &["csv", "txt"])
            .add_filter("Tutti i file", &["*"])
            .pick_file();
        let Some(path) = file else { return };
        let Some(account_id) = self
            .selected_account
            .or_else(|| self.accounts.first().map(|a| a.id))
        else {
            self.notify("Creare prima un conto su cui importare il foglio di calcolo.");
            return;
        };
        self.push_undo("importazione CSV");
        match crate::csv::import(&mut self.db, &path, account_id) {
            Ok(report) => {
                self.reload();
                self.notify(format!(
                    "CSV importato in '{}': {} operazioni ({} righe ignorate, {} categorie sconosciute).",
                    report.account, report.inserted, report.skipped, report.unknown_categories
                ));
            }
            Err(err) => self.notify(format!("Importazione CSV non riuscita: {err}")),
        }
    }

    fn export_ofx_dialog(&mut self) {
        let account = self
            .selected_account
            .or_else(|| self.accounts.first().map(|a| a.id));
        let Some(account_id) = account else {
            self.notify("Creare prima un conto da esportare.");
            return;
        };
        let safe: String = self
            .account_name(account_id)
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        let file = rfd::FileDialog::new()
            .set_title("Esporta estratto conto OFX")
            .set_file_name(format!("estratto_{safe}.ofx"))
            .add_filter("OFX", &["ofx", "qfx"])
            .save_file();
        let Some(path) = file else { return };
        match crate::ofx::export(&self.db, &path, account_id, &self.settings_currency) {
            Ok(n) => self.notify(format!("Esportate {n} operazioni in {}", path.display())),
            Err(err) => self.notify(format!("Esportazione OFX non riuscita: {err}")),
        }
    }

    fn export_qif_dialog(&mut self) {
        let account = if self.page == Page::Register {
            self.selected_account
        } else {
            None
        };
        let file = rfd::FileDialog::new()
            .set_title("Esporta operazioni in QIF")
            .set_file_name("operazioni_money.qif")
            .add_filter("QIF (Quicken)", &["qif"])
            .save_file();
        if let Some(path) = file {
            match crate::qif::export(&self.db, &path, account) {
                Ok(n) => self.notify(format!("Esportate {n} operazioni in {}", path.display())),
                Err(err) => self.notify(format!("Esportazione QIF non riuscita: {err}")),
            }
        }
    }

    fn export_csv_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Esporta operazioni in CSV")
            .set_file_name("operazioni_money.csv")
            .add_filter("CSV", &["csv"])
            .save_file();
        if let Some(path) = file {
            match self.db.export_csv(&path) {
                Ok(n) => self.notify(format!("Esportate {n} operazioni in {}", path.display())),
                Err(err) => self.notify(format!("Esportazione non riuscita: {err}")),
            }
        }
    }

    fn backup_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Backup del file di Money")
            .set_file_name("Money2000_backup.mbf")
            .add_filter("Backup di Money", &["mbf", "db"])
            .save_file();
        if let Some(path) = file {
            match self.db.backup_to(&path) {
                Ok(()) => self.notify(format!("Backup creato: {}", path.display())),
                Err(err) => self.notify(format!("Backup non riuscito: {err}")),
            }
        }
    }

    fn restore_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Ripristina un backup di Money")
            .add_filter("Backup di Money", &["mbf", "db", "sqlite"])
            .pick_file();
        if let Some(src) = file {
            self.push_undo("ripristino backup");
            match self.restore_from(&src) {
                Ok(()) => self.notify(format!("Backup ripristinato da {}", src.display())),
                Err(err) => self.notify(format!("Ripristino non riuscito: {err}")),
            }
        }
    }

    /// Archivi aperti di recente: elenco persistito nelle impostazioni.
    pub fn load_recent_archives(&mut self) {
        self.recent_archives = self
            .db
            .setting("recent_archives")
            .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok())
            .map(|v| v.into_iter().map(PathBuf::from).collect())
            .unwrap_or_default();
        // Un archivio spostato o cancellato non deve restare nel menu.
        self.recent_archives.retain(|p| p.exists());
    }

    fn remember_archive(&mut self, path: &std::path::Path) {
        self.recent_archives.retain(|p| p != path);
        self.recent_archives.insert(0, path.to_path_buf());
        self.recent_archives.truncate(5);
        let list: Vec<String> = self
            .recent_archives
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        let _ = self.db.set_setting(
            "recent_archives",
            &serde_json::to_string(&list).unwrap_or_default(),
        );
    }

    fn open_archive_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title("Apri un archivio di Money")
            .add_filter("Archivio di Money", &["db", "mbf", "sqlite"])
            .add_filter("Tutti i file", &["*"])
            .pick_file();
        if let Some(path) = file {
            if let Err(err) = self.open_archive(&path) {
                self.notify(format!("Apertura non riuscita: {err}"));
            }
        }
    }

    /// Apre un altro archivio lasciando aperta l'applicazione: stesse
    /// impostazioni di interfaccia, dati e motori ricaricati dal file scelto.
    pub fn open_archive(&mut self, path: &std::path::Path) -> anyhow::Result<()> {
        anyhow::ensure!(path.exists(), "il file non esiste");
        self.db = Db::open(path)?;
        self.db_path = path.to_path_buf();
        storage::set_current_db(&self.db_path);
        self.history = vec![Page::Home];
        self.history_pos = 0;
        self.page = Page::Home;
        self.selected_account = None;
        self.selected_tx = None;
        self.locked = false;
        self.printer = PrinterSettings::load(&self.db);
        self.cheques = ChequeSettings::default();
        self.advice = AdviceSettings::load(&self.db);
        self.invoice_settings = InvoiceSettings::load(&self.db);
        self.load_report_settings();
        self.report_preset = None;
        self.load_report_presets();
        self.favorites.clear();
        self.reload();
        self.load_favorites();
        self.remember_archive(path);
        self.notify(format!("Archivio aperto: {}", path.display()));
        Ok(())
    }

    /// Riconcilia le operazioni selezionate e restituisce la differenza
    /// residua rispetto al saldo dell'estratto conto.
    pub fn reconcile(
        &mut self,
        account_id: i64,
        statement_date: chrono::NaiveDate,
        statement_balance: Money,
        ids: &[i64],
    ) -> anyhow::Result<Money> {
        let difference = self.db.reconcile_transactions(
            account_id, statement_date, statement_balance, ids,
        )?;
        self.reload();
        Ok(difference)
    }

    /// Applica le quote del «Budget automatico» al mese indicato.
    ///
    /// Il calcolo sta in `engine::auto_budget`; qui si legge l'archivio e si
    /// scrivono le quote, così la finestra nativa e quella di riferimento
    /// usano lo stesso motore.
    pub fn apply_auto_budget(
        &mut self,
        from: NaiveDate,
        to: NaiveDate,
        rounding: Rounding,
        scope: Scope,
        month: &str,
    ) -> anyhow::Result<(usize, Money)> {
        anyhow::ensure!(to >= from, "l'intervallo di date è invertito");
        let rows = self.db.category_totals(from, to)?;
        let months = auto_budget::months_span(from, to);
        let keep = |id: i64| match scope {
            Scope::OnlyWithoutBudget => self
                .db
                .budget_amount(id, month)
                .map(|amount| amount.is_zero())
                .unwrap_or(true),
            Scope::All | Scope::Selected => true,
        };
        let plan = auto_budget::plan(&rows, months, rounding, keep);
        for (category, amount) in &plan {
            self.db.set_budget(*category, month, *amount)?;
        }
        self.reload();
        Ok((plan.len(), auto_budget::plan_total(&plan)))
    }

    /// Rettifica di riconciliazione: registra la differenza fra estratto conto e
    /// saldo riconciliato come operazione già spuntata alla data dell'estratto.
    ///
    /// È il caso delle commissioni bancarie e degli interessi che l'utente non
    /// ha inserito a mano: senza questa riga la riconciliazione non può mai
    /// chiudersi a zero. L'operazione entra nell'Annulla come le altre.
    pub fn adjust_reconciliation(
        &mut self,
        account_id: i64,
        statement_date: chrono::NaiveDate,
        difference: Money,
    ) -> anyhow::Result<i64> {
        anyhow::ensure!(
            !difference.is_zero(),
            "non c'è differenza da rettificare"
        );
        self.push_undo("rettifica di riconciliazione");
        let mut tx = Transaction::new(account_id, statement_date, difference);
        tx.payee = "Rettifica di riconciliazione".into();
        tx.memo = "Differenza fra estratto conto e saldo riconciliato".into();
        tx.cleared = true;
        let id = self.db.save_transaction(&mut tx)?;
        self.reload();
        Ok(id)
    }

    /// Registra una scadenza nel conto e avanza (o elimina) la ricorrenza.
    pub fn register_scheduled(&mut self, id: i64) -> anyhow::Result<String> {
        let items = self.db.scheduled()?;
        let scheduled = items
            .into_iter()
            .find(|s| s.id == id)
            .ok_or_else(|| anyhow::anyhow!("scadenza non trovata"))?;
        self.post_scheduled(&scheduled)?;
        self.reload();
        Ok(format!(
            "Scadenza '{}' registrata: {}.",
            scheduled.payee,
            self.fmt(scheduled.amount)
        ))
    }

    /// Crea l'operazione della scadenza e passa all'occorrenza successiva.
    fn post_scheduled(&mut self, scheduled: &Scheduled) -> anyhow::Result<()> {
        self.post_one(scheduled)?;
        let mut updated = scheduled.clone();
        if updated.advance() {
            self.db.save_scheduled(&mut updated)?;
        } else {
            self.db.delete_scheduled(updated.id)?;
        }
        Ok(())
    }

    /// Inserisce solo l'operazione della scadenza, senza toccare la serie.
    fn post_one(&mut self, scheduled: &Scheduled) -> anyhow::Result<()> {
        let mut tx = Transaction::new(scheduled.account_id, scheduled.due_date, scheduled.amount);
        tx.payee = scheduled.payee.clone();
        // Con un frazionamento la categoria sta nelle righe, non sul totale.
        tx.category_id = if scheduled.splits.is_empty() {
            scheduled.category_id
        } else {
            None
        };
        tx.memo = scheduled.memo.clone();
        self.db.save_transaction(&mut tx)?;
        if !scheduled.splits.is_empty() {
            let lines: Vec<SplitLine> = scheduled
                .splits
                .iter()
                .map(|s| SplitLine {
                    id: 0,
                    transaction_id: tx.id,
                    category_id: s.category_id,
                    amount: s.amount,
                    memo: s.memo.clone(),
                })
                .collect();
            self.db.set_splits(tx.id, &lines)?;
        }
        Ok(())
    }

    /// Salta l'occorrenza corrente senza registrare nulla (come "Salta" in Money).
    pub fn skip_scheduled(&mut self, id: i64) -> anyhow::Result<String> {
        let items = self.db.scheduled()?;
        let mut s = items
            .into_iter()
            .find(|s| s.id == id)
            .ok_or_else(|| anyhow::anyhow!("scadenza non trovata"))?;
        if s.advance() {
            self.db.save_scheduled(&mut s)?;
        } else {
            self.db.delete_scheduled(s.id)?;
        }
        self.reload();
        Ok(format!("Occorrenza di '{}' saltata.", s.payee))
    }

    /// Pagamenti automatici: registra le scadenze marcate "auto" già arrivate,
    /// anche più occorrenze arretrate, e restituisce quante ne ha registrate.
    pub fn run_autopay(&mut self) -> usize {
        let today = today();
        let items = self.db.scheduled().unwrap_or_default();
        let mut posted = 0usize;
        for s in items.iter().filter(|s| s.auto && s.due_date <= today) {
            let mut current = s.clone();
            // Limite di sicurezza: nessun ciclo infinito su serie senza fine.
            for _ in 0..120 {
                if current.due_date > today {
                    break;
                }
                if self.post_one(&current).is_err() {
                    break;
                }
                posted += 1;
                let more = current.advance();
                if !more {
                    self.db.delete_scheduled(current.id).ok();
                    break;
                }
                if self.db.save_scheduled(&mut current).is_err() {
                    break;
                }
            }
        }
        if posted > 0 {
            self.reload();
        }
        posted
    }

    pub fn restore_from(&mut self, src: &std::path::Path) -> anyhow::Result<()> {
        let backup = self.db_path.with_extension("before_restore.mbf");
        if backup.exists() && std::fs::canonicalize(src)? == std::fs::canonicalize(&backup)? {
            anyhow::bail!("il backup da ripristinare coincide con la copia di sicurezza automatica");
        }
        self.db.backup_to(&backup)?;
        let _ = self.db.conn.execute("PRAGMA wal_checkpoint(TRUNCATE);", []);
        // Le migrazioni devono agire sulla copia, non sul backup scelto.
        static RESTORE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let parent = self.db_path.parent().filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        let staging = loop {
            let id = RESTORE_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = parent.join(format!(".money-restore-{}-{id}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => break path,
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err.into()),
            }
        };
        let result = (|| -> anyhow::Result<()> {
            let copy = staging.join("source.db");
            let original = rusqlite::Connection::open_with_flags(src, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            original.execute("VACUUM INTO ?1", [copy.to_str().ok_or_else(|| anyhow::anyhow!("percorso non valido"))?])?;
            drop(original);
            let source = Db::open(&copy)?;
            let tx = self.db.conn.transaction()?;
            // I trasferimenti possono dipendere da righe copiate più tardi.
            tx.execute_batch("PRAGMA defer_foreign_keys = ON;")?;
            tx.execute_batch(
                "DELETE FROM investment_tx; DELETE FROM invoice_lines; DELETE FROM invoices;
                 DELETE FROM scheduled_splits; DELETE FROM scheduled; DELETE FROM loan_plan; DELETE FROM loan_terms;
                 DELETE FROM tx_split_orphans; DELETE FROM tx_splits; DELETE FROM transactions; DELETE FROM holdings; DELETE FROM budgets;
                 DELETE FROM securities; DELETE FROM categories; DELETE FROM accounts;
                 DELETE FROM parties; DELETE FROM ofx_import;
                 DELETE FROM settings; DELETE FROM archive;",
            )?;
            let tables = [
                "accounts",
                "categories",
                "securities",
                "transactions",
                "tx_splits",
                "tx_split_orphans",
                "holdings",
                "budgets",
                "scheduled",
                "scheduled_splits",
                "loan_terms",
                "loan_plan",
                "investment_tx",
                "parties",
                "invoices",
                "invoice_lines",
                "ofx_import",
                "settings",
                "archive",
            ];
            for table in tables {
                let mut st = source.conn.prepare(&format!("SELECT * FROM {table}"))?;
                let cols: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
                let placeholders = vec!["?"; cols.len()].join(",");
                let sql = format!(
                    "INSERT OR REPLACE INTO {table} ({}) VALUES ({placeholders})",
                    cols.join(",")
                );
                let mut rows = st.query([])?;
                while let Some(row) = rows.next()? {
                    let mut values: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
                    for i in 0..cols.len() {
                        let v = row.get_ref(i)?;
                        values.push(match v {
                            rusqlite::types::ValueRef::Null => Box::new(Option::<i64>::None),
                            rusqlite::types::ValueRef::Integer(i) => Box::new(i),
                            rusqlite::types::ValueRef::Real(f) => Box::new(f),
                            rusqlite::types::ValueRef::Text(t) => {
                                Box::new(String::from_utf8_lossy(t).to_string())
                            }
                            rusqlite::types::ValueRef::Blob(b) => Box::new(b.to_vec()),
                        });
                    }
                    let refs: Vec<&dyn rusqlite::ToSql> = values.iter().map(|b| b.as_ref()).collect();
                    tx.execute(&sql, refs.as_slice())?;
                }
            }
            tx.commit()?;
            Ok(())
        })();
        let cleanup = std::fs::remove_dir_all(&staging);
        result?;
        self.reload();
        cleanup?;
        Ok(())
    }

    pub fn reset_to_seed(&mut self) {
        self.push_undo("ripristino dei dati di esempio");
        match self.db.reset_to_seed() {
            Ok(()) => {
                self.reload();
                self.notify("Dati originali ripristinati.");
            }
            Err(err) => self.notify(format!("Ripristino non riuscito: {err}")),
        }
    }

    pub fn refresh_loan(&mut self) {
        let principal = crate::money::parse_amount(&self.loan.principal).unwrap_or(Money::ZERO);
        let rate = crate::money::parse_decimal(&self.loan.rate).unwrap_or(0.0);
        let months: u32 = self.loan.months.trim().parse().unwrap_or(0);
        let extra = crate::money::parse_amount(&self.loan.extra).unwrap_or(Money::ZERO);
        let start = parse_date(&self.loan.start).unwrap_or_else(today);
        let mut params = LoanParams::new(principal, rate, months.max(1));
        params.method = LoanMethod::ALL[self.loan.method.min(2)];
        params.extra_payment = extra;
        params.start = start;
        self.loan.schedule = loans::schedule(&params);
    }

    /// Carica il prestito collegato a un conto (o il calcolatore libero).
    pub fn load_loan_account(&mut self, id: Option<i64>) {
        self.loan_account_id = id;
        self.loan_loaded_account = id;
        self.loan.schedule.clear();
        let Some(id) = id else {
            self.refresh_loan();
            return;
        };
        let Ok(Some(terms)) = self.db.loan_terms(id) else {
            return;
        };
        self.loan.principal = format!("{:.2}", terms.principal.units()).replace('.', ",");
        self.loan.rate = format!("{:.4}", terms.annual_rate).replace('.', ",");
        self.loan.months = terms.months.to_string();
        self.loan.method = LoanMethod::ALL
            .iter()
            .position(|m| m.as_str() == terms.method)
            .unwrap_or(0);
        self.loan.start = terms.start.format("%d/%m/%Y").to_string();
        self.loan.extra = format!("{:.2}", terms.extra_payment.units()).replace('.', ",");
        let mut plan = self.db.loan_plan(id).unwrap_or_default();
        if plan.is_empty() {
            let mut params = LoanParams::new(terms.principal, terms.annual_rate, terms.months);
            params.method = LoanMethod::parse(&terms.method);
            params.start = terms.start;
            params.extra_payment = terms.extra_payment;
            params.other_expenses = terms.other_expenses;
            plan = loans::schedule(&params);
            let _ = self.db.save_loan_plan(id, &plan);
        }
        self.loan.schedule = plan;
    }

    /// Crea o aggiorna le condizioni del prestito e genera il piano rate.
    pub fn setup_loan(
        &mut self,
        account_id: i64,
        principal: Money,
        annual_rate: f64,
        months: u32,
        method: LoanMethod,
        start: chrono::NaiveDate,
        extra: Money,
        other_expenses: Money,
    ) -> anyhow::Result<()> {
        let mut account = self
            .db
            .account(account_id)?
            .ok_or_else(|| anyhow::anyhow!("conto non trovato"))?;
        account.kind = AccountKind::Loan;
        account.opening_balance = -principal;
        self.db.save_account(&mut account)?;

        let terms = LoanTerms {
            account_id,
            principal,
            annual_rate,
            months: months.max(1),
            method: method.as_str().to_string(),
            start,
            extra_payment: extra,
            other_expenses,
            paid: 0,
        };
        self.db.save_loan_terms(&terms)?;
        let mut params = LoanParams::new(principal, annual_rate, months.max(1));
        params.method = method;
        params.start = start;
        params.extra_payment = extra;
        params.other_expenses = other_expenses;
        let plan = loans::schedule(&params);
        self.db.save_loan_plan(account_id, &plan)?;
        self.load_loan_account(Some(account_id));
        self.reload();
        Ok(())
    }

    /// Registra la prossima rata del prestito nel conto e avanza il contatore.
    pub fn pay_loan_installment(&mut self) -> anyhow::Result<String> {
        let account_id = self
            .loan_account_id
            .ok_or_else(|| anyhow::anyhow!("nessun prestito selezionato"))?;
        let mut terms = self
            .db
            .loan_terms(account_id)?
            .ok_or_else(|| anyhow::anyhow!("condizioni del prestito assenti"))?;
        let plan = self.db.loan_plan(account_id)?;
        let row = plan
            .get(terms.paid as usize)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("il piano rate è già completato"))?;
        let mut tx = Transaction::new(account_id, row.date, row.payment);
        tx.payee = "Rata prestito".into();
        tx.memo = format!("Rata {}/{}", row.number, terms.months);
        self.db.save_transaction(&mut tx)?;
        terms.paid += 1;
        self.db.save_loan_terms(&terms)?;
        self.reload();
        Ok(format!(
            "Rata {}/{} registrata: {} (interessi {}).",
            row.number,
            terms.months,
            self.fmt(row.payment),
            self.fmt(row.interest)
        ))
    }

    // ------------------------------------------------------------- chrome

    /// Barra dei menu ricostruita dalle risorse MENU 1000 di `mnyob99.dll`:
    /// stesse voci, stesso ordine e stesse scorciatoie dell'originale. Le voci
    /// che richiedono servizi Internet o componenti non reimplementati restano
    /// visibili ma disattivate, come nell'originale senza connessione.
    fn menu_bar(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let mut action = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.menu_button("File", |ui| {
                ui.set_min_width(268.0);
                ui.menu_button("Nuovo", |ui| {
                    if ui.button("Nuovo conto...").clicked() {
                        action = Some(Action::NewAccount);
                        ui.close_menu();
                    }
                    if ui.button("Nuovo file...\tCtrl+N").clicked() {
                        action = Some(Action::NewFile);
                        ui.close_menu();
                    }
                });
                if ui.button("Apri...\tCtrl+F12").clicked() {
                    action = Some(Action::OpenArchive);
                    ui.close_menu();
                }
                ui.menu_button("Apri recente", |ui| {
                    if self.recent_archives.is_empty() {
                        ui.add_enabled(false, egui::Button::new("(nessun archivio recente)"));
                    }
                    for path in self.recent_archives.clone() {
                        let label = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.display().to_string());
                        if ui
                            .button(label)
                            .on_hover_text(path.display().to_string())
                            .clicked()
                        {
                            action = Some(Action::OpenRecentArchive(path));
                            ui.close_menu();
                        }
                    }
                });
                if ui.button("Converti file di Quicken...").clicked() {
                    action = Some(Action::ImportQif);
                    ui.close_menu();
                }
                if ui.button("Password...").clicked() {
                    action = Some(Action::Password);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Backup...").clicked() {
                    action = Some(Action::Backup);
                    ui.close_menu();
                }
                if ui.button("Ripristina backup...").clicked() {
                    action = Some(Action::Restore);
                    ui.close_menu();
                }
                if ui.button("Archivia...").clicked() {
                    action = Some(Action::Archive);
                    ui.close_menu();
                }
                ui.menu_button("Importa", |ui| {
                    if ui.button("File di Cifra...").clicked() {
                        action = Some(Action::ImportMny);
                        ui.close_menu();
                    }
                    if ui.button("Estratto conto OFX/QFX...").clicked() {
                        action = Some(Action::ImportOfx);
                        ui.close_menu();
                    }
                    if ui.button("File QIF (Quicken)...").clicked() {
                        action = Some(Action::ImportQif);
                        ui.close_menu();
                    }
                    if ui.button("Foglio di calcolo CSV...").clicked() {
                        action = Some(Action::ImportCsv);
                        ui.close_menu();
                    }
                });
                if ui.button("Esporta estratto conto (OFX)...").clicked() {
                    action = Some(Action::ExportOfx);
                    ui.close_menu();
                }
                if ui.button("Esporta nel Rendiconto fiscale...").clicked() {
                    action = Some(Action::ExportTax);
                    ui.close_menu();
                }
                if ui.button("Esporta...").clicked() {
                    action = Some(Action::ExportCsv);
                    ui.close_menu();
                }
                if ui.button("Esporta in Excel...").clicked() {
                    action = Some(Action::ExportExcel);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Imposta stampante...").clicked() {
                    action = Some(Action::PrinterSetup);
                    ui.close_menu();
                }
                if ui.button("Imposta grafici e rendiconti...").clicked() {
                    action = Some(Action::ReportPageSetup);
                    ui.close_menu();
                }
                if ui.button("Imposta assegni...").clicked() {
                    action = Some(Action::CheckSetup);
                    ui.close_menu();
                }
                if ui.button("Imposta fattura...").clicked() {
                    action = Some(Action::InvoiceSetup);
                    ui.close_menu();
                }
                if ui.button("Anteprima di stampa").clicked() {
                    action = Some(Action::PrintPreview);
                    ui.close_menu();
                }
                if ui.button("Stampa registro...").clicked() {
                    action = Some(Action::PrintRegister);
                    ui.close_menu();
                }
                if ui.button("Stampa assegni...").clicked() {
                    action = Some(Action::PrintChecks);
                    ui.close_menu();
                }
                if ui.button("Stampa fattura...").clicked() {
                    action = Some(Action::PrintInvoice);
                    ui.close_menu();
                }
                if ui.button("Stampa...\tCtrl+Maiusc+F12").clicked() {
                    action = Some(Action::PrintReport);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Esci\tAlt+F4").clicked() {
                    action = Some(Action::Close);
                    ui.close_menu();
                }
            });
            ui.menu_button("Modifica", |ui| {
                ui.set_min_width(210.0);
                let undo_label = if self.can_undo() {
                    format!("Annulla {} \tCtrl+Z", self.undo_label())
                } else {
                    "Annulla\tCtrl+Z".to_string()
                };
                if ui
                    .add_enabled(self.can_undo(), egui::Button::new(undo_label))
                    .clicked()
                {
                    action = Some(Action::Undo);
                    ui.close_menu();
                }
                let has_selection = self.selected_tx.is_some();
                if ui
                    .add_enabled(has_selection, egui::Button::new("Taglia\tCtrl+X"))
                    .clicked()
                {
                    action = Some(Action::Cut);
                    ui.close_menu();
                }
                if ui
                    .add_enabled(has_selection, egui::Button::new("Copia\tCtrl+C"))
                    .clicked()
                {
                    action = Some(Action::Copy);
                    ui.close_menu();
                }
                if ui
                    .add_enabled(self.clip.is_some(), egui::Button::new("Incolla\tCtrl+V"))
                    .clicked()
                {
                    action = Some(Action::Paste);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Nuova operazione...").clicked() {
                    action = Some(Action::NewTransaction);
                    ui.close_menu();
                }
                if ui.button("Nuova categoria...").clicked() {
                    action = Some(Action::NewCategory);
                    ui.close_menu();
                }
            });
            ui.menu_button("Vai a", |ui| {
                ui.set_min_width(250.0);
                if ui
                    .add_enabled(self.can_back(), egui::Button::new("Indietro\tAlt+freccia Sinistra"))
                    .clicked()
                {
                    action = Some(Action::Back);
                    ui.close_menu();
                }
                if ui
                    .add_enabled(self.can_forward(), egui::Button::new("Avanti\tAlt+freccia Destra"))
                    .clicked()
                {
                    action = Some(Action::Forward);
                    ui.close_menu();
                }
                if ui.button("Schermata principale\tAlt+Home").clicked() {
                    action = Some(Action::Goto(Page::Home));
                    ui.close_menu();
                }
                ui.separator();
                for (label, page) in [
                    ("Conti\tCtrl+Maiusc+O", Page::Accounts),
                    ("Pagamenti e depositi\tCtrl+Maiusc+A", Page::Scheduled),
                    ("Fatturazione", Page::Invoices),
                    ("Investimenti\tCtrl+Maiusc+I", Page::Portfolio),
                    ("Pianificazione\tCtrl+Maiusc+P", Page::Budget),
                    ("Imposte\tCtrl+Maiusc+T", Page::Reports),
                    ("Categorie e beneficiari\tCtrl+Maiusc+C", Page::Categories),
                    ("Rendiconti\tCtrl+Maiusc+R", Page::Reports),
                ] {
                    if ui.button(label).clicked() {
                        action = Some(Action::Goto(page));
                        ui.close_menu();
                    }
                }
                ui.separator();
                for label in ["House Center", "Car Center", "MoneyZone"] {
                    if ui.button(label).clicked() {
                        action = Some(Action::Goto(Page::Loans));
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Preferiti", |ui| {
                ui.set_min_width(230.0);
                let label = if self.is_favorite(self.page) {
                    format!("Rimuovi \"{}\" dai preferiti", self.page.title())
                } else {
                    format!("Aggiungi \"{}\" ai preferiti", self.page.title())
                };
                if ui.button(label).clicked() {
                    action = Some(Action::AddFavorite);
                    ui.close_menu();
                }
                if ui.button("Scegli conti preferiti...").clicked() {
                    action = Some(Action::ChooseFavorites);
                    ui.close_menu();
                }
                ui.separator();
                if self.favorites.is_empty() {
                    ui.add_enabled(false, egui::Button::new("(nessun preferito)"));
                }
                for page in self.favorites.clone() {
                    if ui.button(page.title()).clicked() {
                        action = Some(Action::Goto(page));
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Strumenti", |ui| {
                ui.set_min_width(272.0);
                if ui.button("Trova e sostituisci...\tCtrl+Maiusc+T").clicked() {
                    action = Some(Action::FindReplace);
                    ui.close_menu();
                }
                if ui.button("Calcolatrice e convertitore...\tCtrl+K").clicked() {
                    action = Some(Action::Goto(Page::Tools));
                    ui.close_menu();
                }
                ui.menu_button("Fattura", |ui| {
                    if ui.button("Creazione fatture...").clicked() {
                        action = Some(Action::NewInvoice(0));
                        ui.close_menu();
                    }
                    if ui.button("Elenco fatture").clicked() {
                        action = Some(Action::Goto(Page::Invoices));
                        ui.close_menu();
                    }
                });
                ui.menu_button("Gestione contatti", |ui| {
                    if ui.button("Apri contatti...").clicked() {
                        action = Some(Action::Goto(Page::Invoices));
                        ui.close_menu();
                    }
                    if ui.button("Nuovo soggetto...").clicked() {
                        action = Some(Action::NewParty);
                        ui.close_menu();
                    }
                });
                ui.separator();
                if ui.button("Sincronizza tutti i dati...").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Opzioni di sincronizzazione...").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Connetti ai Servizi in linea...").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Disconnetti").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Accedi ai dati sul Web").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Cambia le opzioni di accesso a Internet").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Impostazioni di connessione...").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                if ui.button("Aggiorna quotazioni...").clicked() {
                    action = Some(Action::UpdateQuotes);
                    ui.close_menu();
                }
                if ui.button("Personalizza i Suggerimenti...").clicked() {
                    action = Some(Action::AdviceSettings);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Finestre originali...").clicked() {
                    action = Some(Action::DialogCatalog);
                    ui.close_menu();
                }
                if ui.button("Opzioni...").clicked() {
                    action = Some(Action::Options);
                    ui.close_menu();
                }
            });
            ui.menu_button("?", |ui| {
                ui.set_min_width(250.0);
                if ui.button("Guida in linea di Cifra\tF1").clicked() {
                    action = Some(Action::Help);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Ordina altri assegni...").clicked() {
                    action = Some(Action::CheckSetup);
                    ui.close_menu();
                }
                if ui.button("Informazioni per l'acquisto").clicked() {
                    action = Some(Action::OnlineServices);
                    ui.close_menu();
                }
                ui.menu_button("Microsoft sul Web", |ui| {
                    for label in [
                        "Documentazione di Cifra",
                        "Domande frequenti",
                        "Supporto in linea",
                        "Commenti e suggerimenti",
                        "Il meglio del Web",
                        "Ricerca sul Web",
                        "Esercitazione sul Web",
                        "Home Page Microsoft",
                    ] {
                        if ui.button(label).clicked() {
                            action = Some(Action::OnlineServices);
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button("Video introduttivi", |ui| {
                    for (label, topic) in [
                        ("Presentazione di Cifra", "Come iniziare con Cifra"),
                        ("Le novita' di Cifra", "Trovare una funzione"),
                        ("Filosofia del budget", "Modificare il budget"),
                        (
                            "Introduzione agli strumenti di pianificazione di Money",
                            "Modificare il budget",
                        ),
                        ("Introduzione alla Pianificazione", "Budget e spese effettive"),
                        ("Gestione delle imposte con Money", "Riepilogo fiscale"),
                        (
                            "Gestione degli investimenti con Money",
                            "Il portafoglio titoli",
                        ),
                    ] {
                        if ui.button(label).clicked() {
                            action = Some(Action::HelpTopic(topic));
                            ui.close_menu();
                        }
                    }
                });
                ui.separator();
                if ui.button("Informazioni su Cifra...").clicked() {
                    action = Some(Action::About);
                    ui.close_menu();
                }
            });
        });
        action
    }

    /// Fascia unica toolbar + linguette, come nell'originale: fondo grigio
    /// scuro, pulsanti Indietro/Avanti/Principale a sinistra e aree a destra.
    fn nav_strip(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let mut action = None;
        let rect = ui.max_rect();
        theme::top_nav_background(ui, rect);
        let current_area = self.page.area();
        ui.horizontal_centered(|ui| {
            ui.add_space(4.0);
            if theme::nav_bar_button(ui, "back", "Indietro", self.can_back()).clicked() {
                action = Some(Action::Back);
            }
            if theme::nav_bar_button(ui, "forward", "Avanti", self.can_forward()).clicked() {
                action = Some(Action::Forward);
            }
            if theme::nav_bar_button(ui, "home", "Principale", true)
                .on_hover_text("Schemata principale")
                .clicked()
            {
                action = Some(Action::Goto(Page::Home));
            }
            ui.add_space(8.0);

            let tabs: [(&str, theme::Area, &[(Page, &str)]); 6] = [
                (
                    "Conti",
                    theme::Area::Conti,
                    &[
                        (Page::Home, "Panoramica"),
                        (Page::Accounts, "Elenco dei conti"),
                        (Page::Register, "Registro dei conti"),
                        (Page::Transactions, "Tutte le operazioni"),
                        (Page::Categories, "Categorie"),
                    ],
                ),
                (
                    "Pagamenti",
                    theme::Area::Pagamenti,
                    &[(Page::Scheduled, "Scadenze e pagamenti")],
                ),
                (
                    "Investimenti",
                    theme::Area::Investimenti,
                    &[
                        (Page::Portfolio, "Portafoglio titoli"),
                        (Page::Investments, "Investimenti"),
                    ],
                ),
                (
                    "Fatturazione",
                    theme::Area::Fatturazione,
                    &[(Page::Invoices, "Fatture e IVA")],
                ),
                (
                    "Rendiconti",
                    theme::Area::Rendiconti,
                    &[(Page::Reports, "Rendiconti"), (Page::Budget, "Budget")],
                ),
                (
                    "Altro",
                    theme::Area::Altro,
                    &[
                        (Page::Loans, "Prestiti e mutui"),
                        (Page::Tools, "Strumenti"),
                        (Page::Help, "Guida in linea"),
                    ],
                ),
            ];
            ui.scope(|ui| {
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
                ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(0x6E, 0x6E, 0x6E);
                ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
                ui.visuals_mut().widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
                ui.visuals_mut().widgets.active.weak_bg_fill = Color32::from_rgb(0x77, 0x77, 0x77);
                ui.visuals_mut().widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
                ui.spacing_mut().item_spacing.x = 2.0;
                for (tab, area, items) in tabs {
                    let active = current_area == area
                        || (self.page == Page::Home && area == theme::Area::Conti);
                    let label = if area == theme::Area::Altro {
                        format!("{tab} ▾")
                    } else {
                        tab.to_string()
                    };
                    let text = if active {
                        RichText::new(label)
                            .size(11.0)
                            .family(egui::FontFamily::Name("bold".into()))
                            .color(Color32::WHITE)
                    } else {
                        RichText::new(label).size(11.0).color(Color32::from_rgb(0xE4, 0xE4, 0xE4))
                    };
                    ui.menu_button(text, |ui| {
                        ui.set_min_width(200.0);
                        for (page, label) in items {
                            if ui.button(*label).clicked() {
                                action = Some(Action::Goto(*page));
                                ui.close_menu();
                            }
                        }
                    });
                }
            });

            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(5.0);
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                let p = ui.painter();
                p.circle_filled(rect.center(), 8.5, Color32::from_rgb(0x3A, 0x3A, 0x3A));
                p.circle_stroke(
                    rect.center(),
                    8.5,
                    Stroke::new(1.0_f32, Color32::from_rgb(0xB0, 0xB0, 0xB0)),
                );
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "?",
                    FontId::new(11.0, egui::FontFamily::Name("bold".into())),
                    Color32::WHITE,
                );
                if resp.on_hover_text("Guida in linea (F1)").clicked() {
                    action = Some(Action::Help);
                }
            });
        });
        action
    }

    fn nav_panel(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        if self.page.area() != theme::Area::Home {
            return self.area_nav_panel(ui);
        }
        let mut action = None;
        let bg = ui.max_rect();
        // Sfondo blu notte con lieve sfumatura e trama diagonale.
        let steps = (bg.height().max(1.0)) as usize;
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let color = theme::lerp_color(
                Color32::from_rgb(0x08, 0x08, 0x08),
                Color32::from_rgb(0x33, 0x33, 0x33),
                t,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(bg.left(), bg.top() + i as f32),
                    egui::pos2(bg.right(), bg.top() + i as f32),
                ],
                Stroke::new(1.0_f32, color),
            );
        }
        let art = Stroke::new(1.0_f32, Color32::from_rgba_premultiplied(120, 170, 220, 26));
        for k in 0..10 {
            let x = bg.left() + 20.0 + k as f32 * 22.0;
            ui.painter().line_segment(
                [
                    egui::pos2(x, bg.bottom()),
                    egui::pos2(x + 120.0, bg.bottom() - 260.0),
                ],
                art,
            );
        }

        // Riquadro del logo.
        let (logo_rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 92.0), egui::Sense::hover());
        let p = ui.painter();
        for i in 0..92 {
            let t = i as f32 / 92.0;
            let color = theme::lerp_color(
                Color32::from_rgb(0x08, 0x1C, 0x30),
                Color32::from_rgb(0x16, 0x36, 0x56),
                t,
            );
            p.line_segment(
                [
                    egui::pos2(logo_rect.left(), logo_rect.top() + i as f32),
                    egui::pos2(logo_rect.right(), logo_rect.top() + i as f32),
                ],
                Stroke::new(1.0_f32, color),
            );
        }
        if let Some(handle) = super::icons::texture(ui.ctx(), "logo") {
            let size = 42.0;
            let rect = egui::Rect::from_min_size(
                egui::pos2(logo_rect.left() + 120.0, logo_rect.top() + 8.0),
                egui::vec2(size, size),
            );
            p.image(
                handle.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        p.text(
            egui::pos2(logo_rect.left() + 12.0, logo_rect.top() + 12.0),
            Align2::LEFT_TOP,
            "Microsoft",
            FontId::proportional(8.5),
            Color32::from_rgb(0xD8, 0xE2, 0xEE),
        );
        p.text(
            egui::pos2(logo_rect.left() + 10.0, logo_rect.top() + 22.0),
            Align2::LEFT_TOP,
            "Money",
            FontId::new(31.0, egui::FontFamily::Name("bold".into())),
            Color32::WHITE,
        );
        p.text(
            egui::pos2(logo_rect.left() + 108.0, logo_rect.top() + 52.0),
            Align2::LEFT_TOP,
            "2000",
            FontId::new(13.0, egui::FontFamily::Name("bold".into())),
            Color32::WHITE,
        );
        p.text(
            egui::pos2(logo_rect.left() + 12.0, logo_rect.top() + 70.0),
            Align2::LEFT_TOP,
            "Edizione Italiana",
            FontId::proportional(9.0),
            Color32::from_rgb(0xB8, 0xCC, 0xE0),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("File personale")
                        .size(11.0)
                        .family(egui::FontFamily::Name("bold".into()))
                        .color(Color32::WHITE),
                );
                ui.label(
                    RichText::new("Schemata principale")
                        .size(10.5)
                        .color(Color32::from_rgb(0x9F, 0xBC, 0xD8)),
                );
            });
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(
                RichText::new("Visualizza:")
                    .size(10.0)
                    .color(Color32::from_rgb(0xC8, 0xD8, 0xE8)),
            );
        });
        for (index, label) in ["Base", "Completa", "Personalizzata"].iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(11.0, 11.0), egui::Sense::click());
                let p = ui.painter();
                p.circle_stroke(
                    rect.center(),
                    5.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(0xB8, 0xCC, 0xE0)),
                );
                if index == self.view_mode {
                    p.circle_filled(rect.center(), 2.4, Color32::WHITE);
                }
                let text = ui.add(
                    egui::Label::new(
                        RichText::new(*label)
                            .size(10.5)
                            .color(Color32::from_rgb(0xE4, 0xEE, 0xF8)),
                    )
                    .sense(egui::Sense::click()),
                );
                if response.clicked() || text.clicked() {
                    action = Some(Action::SetViewMode(index));
                }
            });
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            let width = ui.available_width() - 20.0;
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(width.max(10.0), 1.0), egui::Sense::hover());
            ui.painter().line_segment(
                [rect.left_top(), rect.right_top()],
                Stroke::new(1.0_f32, Color32::from_rgb(0x3A, 0x5A, 0x7A)),
            );
        });
        ui.add_space(4.0);

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            let p = ui.painter();
            p.circle_filled(rect.center(), 5.5, Color32::from_rgb(0x4A, 0x86, 0xC8));
            p.circle_stroke(
                rect.center(),
                5.5,
                Stroke::new(1.0_f32, Color32::from_rgb(0xD0, 0xE0, 0xF0)),
            );
            p.line_segment(
                [
                    egui::pos2(rect.left() + 1.5, rect.center().y),
                    egui::pos2(rect.right() - 1.5, rect.center().y),
                ],
                Stroke::new(1.0_f32, Color32::WHITE),
            );
            let clicked = ui
                .vertical(|ui| {
                    let a = ui.add(
                        egui::Label::new(
                            RichText::new("Aggiorna informazioni")
                                .size(9.5)
                                .color(Color32::from_rgb(0xD0, 0xE2, 0xF4)),
                        )
                        .sense(egui::Sense::click()),
                    );
                    let b = ui.add(
                        egui::Label::new(
                            RichText::new("via Internet")
                                .size(9.5)
                                .color(Color32::from_rgb(0xD0, 0xE2, 0xF4)),
                        )
                        .sense(egui::Sense::click()),
                    );
                    a.clicked() || b.clicked()
                })
                .inner;
            if clicked {
                action = Some(Action::OnlineServices);
            }
        });

        // Arte del pannello originale (ritaglio senza testo) incollata in basso:
        // è l'unico modo per avere la stessa texture fotografica del 1999,
        // perché non esiste come bitmap nelle DLL.
        if let Some(handle) = super::icons::texture(ui.ctx(), "nav_art") {
            let art_h = bg.width() * (215.0 / 156.0);
            let top = (bg.bottom() - art_h).max(ui.cursor().top());
            if bg.bottom() - top > 40.0 {
                let rect = Rect::from_min_max(pos2(bg.left(), top), bg.right_bottom());
                ui.painter().image(
                    handle.id(),
                    rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                // Sfumatura in alto: il ritaglio non deve avere un bordo netto.
                let fade = 26.0_f32.min(rect.height());
                for i in 0..26 {
                    let t = i as f32 / 25.0;
                    let alpha = (255.0 * (1.0 - t)) as u8;
                    let y = rect.top() + fade * i as f32 / 26.0;
                    ui.painter().line_segment(
                        [pos2(rect.left(), y), pos2(rect.right(), y)],
                        Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(0x12, 0x12, 0x12, alpha),
                        ),
                    );
                }
            }
        }

        action
    }

    /// Rail chiaro delle aree: intestazione colorata e voci contestuali,
    /// come nelle pagine Conti, Investimenti e Rendiconti dell'originale.
    fn area_nav_panel(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let mut action = None;
        let area = self.page.area();
        ui.painter()
            .rect_filled(ui.max_rect(), 0, Color32::from_rgb(0x37, 0x37, 0x37));
        let label = match area {
            theme::Area::Conti => "Conti",
            theme::Area::Pagamenti => "Pagamenti",
            theme::Area::Investimenti => "Investimenti",
            theme::Area::Fatturazione => "Fatturazione",
            theme::Area::Rendiconti => "Rendiconti",
            theme::Area::Altro => "Altro",
            theme::Area::Home => "",
        };
        ui.add_space(7.0);
        theme::area_rail_header(ui, area, label);
        ui.add_space(4.0);

        let links: &[(&str, Option<Action>, Option<Page>)] = match area {
            theme::Area::Conti => &[
                ("Registrare un'operazione", Some(Action::NewTransaction), None),
                ("Elenco dei conti", None, Some(Page::Accounts)),
                ("Tutte le operazioni", None, Some(Page::Transactions)),
                ("Categorie", None, Some(Page::Categories)),
                ("Riconcilia conto", Some(Action::Reconcile), None),
                ("Importa conti", Some(Action::ImportMny), None),
            ],
            theme::Area::Pagamenti => &[
                ("Scadenze e pagamenti", None, Some(Page::Scheduled)),
                ("Nuova scadenza", Some(Action::NewScheduled), None),
                ("Registra pagamento", Some(Action::NewTransaction), None),
            ],
            theme::Area::Investimenti => &[
                ("Portafoglio titoli", None, Some(Page::Portfolio)),
                ("Investimenti", None, Some(Page::Investments)),
                ("Nuovo titolo", Some(Action::NewSecurity), None),
                ("Nuova posizione", Some(Action::NewHolding), None),
            ],
            theme::Area::Fatturazione => &[
                ("Fatture e IVA", None, Some(Page::Invoices)),
                ("Nuova fattura", Some(Action::NewInvoice(0)), None),
                ("Nuovo soggetto", Some(Action::NewParty), None),
            ],
            theme::Area::Rendiconti => &[
                ("Rendiconti", None, Some(Page::Reports)),
                ("Budget", None, Some(Page::Budget)),
                ("Stampa rendiconto", Some(Action::PrintReport), None),
            ],
            theme::Area::Altro => &[
                ("Prestiti e mutui", None, Some(Page::Loans)),
                ("Strumenti", None, Some(Page::Tools)),
                ("Finestre originali", Some(Action::DialogCatalog), None),
                ("Guida in linea", None, Some(Page::Help)),
            ],
            theme::Area::Home => &[],
        };
        for (text, act, page) in links {
            let selected = page.as_ref().map(|p| *p == self.page).unwrap_or(false);
            if theme::rail_link(ui, text, selected).clicked() {
                action = act.clone().or(page.as_ref().map(|p| Action::Goto(*p)));
            }
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);                ui.label(
                    RichText::new("Visualizza:")
                        .size(9.5)
                        .color(Color32::from_rgb(0xC8, 0xC8, 0xC8)),
                );
        });
        for (index, label) in ["Base", "Completa", "Personalizzata"].iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::click());
                let p = ui.painter();
                p.circle_stroke(
                    rect.center(),
                    4.5,
                    Stroke::new(1.0_f32, Color32::from_rgb(0x70, 0x70, 0x70)),
                );
                if index == self.view_mode {
                    p.circle_filled(rect.center(), 2.0, Color32::from_rgb(0x30, 0x30, 0x30));
                }
                let text = ui.add(
                    egui::Label::new(
                        RichText::new(*label)
                            .size(10.0)
                            .color(Color32::from_rgb(0xE8, 0xE8, 0xE8)),
                    )
                    .sense(egui::Sense::click()),
                );
                if response.clicked() || text.clicked() {
                    action = Some(Action::SetViewMode(index));
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(11.0, 11.0), egui::Sense::hover());
            let p = ui.painter();
            p.circle_filled(rect.center(), 5.0, Color32::from_rgb(0x4A, 0x86, 0xC8));
            p.circle_stroke(
                rect.center(),
                5.0,
                Stroke::new(1.0_f32, Color32::from_rgb(0x30, 0x50, 0x70)),
            );
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Aggiorna informazioni")
                        .size(9.0)
                        .color(Color32::from_rgb(0xD8, 0xD8, 0xD8)),
                );
                ui.label(
                    RichText::new("via Internet")
                        .size(9.0)
                        .color(Color32::from_rgb(0xD8, 0xD8, 0xD8)),
                );
            });
        });

        action
    }

    /// Barra del titolo di Windows 98: gradiente blu, testo bianco in
    /// grassetto, pulsanti riduci/ingrandisci/chiudi a rilievo. Sostituisce la
    /// decorazione del sistema, che su Windows 10/11 non è del 1999.
    fn title_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        // Dopo il primo fotogramma la finestra esiste: da lì Windows gestisce
        // trascinamento, Aero Snap e doppio clic sulla barra disegnata qui.
        // Su Linux la barra la gestisce il window manager egui.
        #[cfg(windows)]
        crate::ui::native::install();
        let rect = ui.max_rect();
        let steps = ((rect.width() / 3.0).ceil() as usize).max(2);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let color = theme::lerp_color(
                Color32::from_rgb(0x00, 0x00, 0x80),
                Color32::from_rgb(0x10, 0x84, 0xD0),
                t,
            );
            let x0 = rect.left() + rect.width() * i as f32 / steps as f32;
            let x1 = rect.left() + rect.width() * (i + 1) as f32 / steps as f32 + 0.5;
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(x0, rect.top()), pos2(x1, rect.bottom())),
                0,
                color,
            );
        }
        ui.painter().text(
            pos2(rect.left() + 5.0, rect.center().y),
            Align2::LEFT_CENTER,
            "File personale - Cifra",
            FontId::new(11.0, egui::FontFamily::Name("bold".into())),
            Color32::WHITE,
        );

        // Area di trascinamento (esclusi i pulsanti a destra).
        let drag_rect = Rect::from_min_max(
            rect.left_top(),
            pos2(rect.right() - 60.0, rect.bottom()),
        );
        let drag = ui.interact(drag_rect, egui::Id::new("title_drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }

        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let mut x = rect.right() - 2.0;
        for (kind, glyph) in [
            ("close", "x"),
            ("max", if maximized { "restore" } else { "max" }),
            ("min", "min"),
        ] {
            let button = Rect::from_min_size(pos2(x - 16.0, rect.top() + 4.0), Vec2::new(16.0, 14.0));
            x -= 18.0;
            let resp = ui.interact(button, egui::Id::new(("title_btn", kind)), Sense::click());
            let p = ui.painter();
            p.rect_filled(button, 0, theme::WIN_FACE);
            theme::bevel(p, button, !resp.is_pointer_button_down_on());
            let c = button.center();
            let pen = Stroke::new(1.0_f32, theme::TEXT);
            match glyph {
                "min" => {
                    p.line_segment([pos2(c.x - 3.0, c.y + 3.0), pos2(c.x + 3.0, c.y + 3.0)], pen);
                }
                "max" => {
                    let r = Rect::from_center_size(c, Vec2::new(8.0, 7.0));
                    p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.5_f32, theme::TEXT));
                    p.rect_stroke(r.translate(Vec2::new(0.0, 0.5)), 0, pen, egui::StrokeKind::Inside);
                }
                "restore" => {
                    let a = Rect::from_center_size(c + Vec2::new(-1.0, -1.0), Vec2::new(7.0, 6.0));
                    let b = Rect::from_center_size(c + Vec2::new(1.5, 1.5), Vec2::new(7.0, 6.0));
                    p.rect_stroke(a, 0, pen, egui::StrokeKind::Inside);
                    p.rect_stroke(b, 0, pen, egui::StrokeKind::Inside);
                }
                _ => {
                    p.line_segment([pos2(c.x - 3.0, c.y - 3.0), pos2(c.x + 3.0, c.y + 3.0)], pen);
                    p.line_segment([pos2(c.x + 3.0, c.y - 3.0), pos2(c.x - 3.0, c.y + 3.0)], pen);
                }
            }
            if resp.clicked() {
                match kind {
                    "close" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    "max" => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized)),
                    _ => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                }
            }
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let total = ui.available_width().max(300.0);
        let summary = format!(
            "Conti {}   Operazioni {}   Categorie {}   Titoli {}   {} {}",
            self.snapshot.accounts.len(),
            self.snapshot.tx_count,
            self.snapshot.category_count,
            self.snapshot.security_count,
            self.fmt(self.net_worth.net),
            self.settings_currency,
        );
        let summary_width = ui
            .painter()
            .layout_no_wrap(summary.clone(), FontId::proportional(10.5), TEXT)
            .size()
            .x
            + 24.0;
        let left_width = (total - summary_width - 6.0).max(120.0);
        ui.horizontal(|ui| {
            theme::status_panel(ui, &self.status, left_width);
            ui.add_space(3.0);
            theme::status_panel(ui, &summary, summary_width);
        });
    }

    fn toast(&self, ctx: &egui::Context) {
        if let Some((msg, at)) = &self.toast {
            if at.elapsed().as_secs_f32() < 4.0 {
                egui::Area::new(egui::Id::new("toast"))
                    .anchor(Align2::RIGHT_TOP, egui::vec2(-18.0, 86.0))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        egui::Frame::NONE
                            .fill(Color32::from_rgba_premultiplied(18, 34, 54, 235))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.label(RichText::new(msg).color(Color32::WHITE).size(12.0));
                            });
                    });
            }
        }
    }
}

impl MoneyApp {
    /// Schermata di sblocco mostrata quando l'archivio ha una password.
    fn lock_screen(&mut self, ctx: &egui::Context) {
        let mut open = true;
        let mut error = false;
        // Sfondo neutro con la firma del prodotto: senza pannelli l'area
        // cliente resterebbe nera.
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::from_rgb(0x0B, 0x0F, 0x14)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let steps = rect.height().max(1.0) as usize;
                for i in 0..steps {
                    let t = i as f32 / steps as f32;
                    let color = theme::lerp_color(
                        Color32::from_rgb(0x06, 0x06, 0x06),
                        Color32::from_rgb(0x22, 0x2A, 0x33),
                        t,
                    );
                    ui.painter().line_segment(
                        [
                            pos2(rect.left(), rect.top() + i as f32),
                            pos2(rect.right(), rect.top() + i as f32),
                        ],
                        Stroke::new(1.0_f32, color),
                    );
                }
                let p = ui.painter();
                p.text(
                    pos2(rect.left() + 40.0, rect.top() + 44.0),
                    Align2::LEFT_TOP,
                    "Microsoft",
                    FontId::proportional(13.0),
                    Color32::from_rgb(0xD8, 0xE2, 0xEE),
                );
                p.text(
                    pos2(rect.left() + 38.0, rect.top() + 60.0),
                    Align2::LEFT_TOP,
                    "Cifra",
                    FontId::new(40.0, egui::FontFamily::Name("bold".into())),
                    Color32::WHITE,
                );
                p.text(
                    pos2(rect.left() + 42.0, rect.top() + 112.0),
                    Align2::LEFT_TOP,
                    "Edizione Italiana · archivio protetto da password",
                    FontId::proportional(12.0),
                    Color32::from_rgb(0xB8, 0xCC, 0xE0),
                );
            });
        egui::Window::new("Password richiesta")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new("Archivio protetto da password")
                        .size(13.0)
                        .strong()
                        .color(NAVY),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("File: {}", self.db_path.display()))
                        .size(10.5)
                        .color(theme::MUTED),
                );
                ui.add_space(8.0);
                let field = ui.add(
                    egui::TextEdit::singleline(&mut self.unlock_input)
                        .password(true)
                        .desired_width(280.0)
                        .hint_text("Password"),
                );
                if error {
                    ui.label(RichText::new("Password errata.").size(11.0).color(theme::RED));
                }
                ui.add_space(8.0);
                let submit = field.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if submit || theme::bevel_button(ui, "OK", 92.0).clicked() {
                    let pw = self.unlock_input.clone();
                    if self.unlock(&pw) {
                        self.unlock_input.clear();
                        open = false;
                    } else {
                        error = true;
                        self.unlock_input.clear();
                    }
                }
                if theme::bevel_button(ui, "Esci", 92.0).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        // La variabile `open` non guida lo stato: senza password valida la
        // schermata resta finché l'app non viene chiusa.
        let _ = open;
    }

}

impl eframe::App for MoneyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.locked {
            self.lock_screen(ctx);
            return;
        }

        // Scorciatoie da tastiera. F1 è contestuale: sopra un dialogo apre
        // l'argomento di quella finestra, altrimenti quello della pagina.
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            match &self.dialog {
                Some(dialog) => {
                    self.help_popup = crate::help::index_of(dialog.help_topic());
                }
                None => self.apply(Action::Help, ctx),
            }
        }
        let ctrl = ctx.input(|i| i.modifiers.command);
        let shift = ctx.input(|i| i.modifiers.shift);
        let alt = ctx.input(|i| i.modifiers.alt);
        if ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.apply(Action::NewTransaction, ctx);
        } else if ctrl && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.apply(Action::NewFile, ctx);
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.apply(Action::Backup, ctx);
        }
        // Le scorciatoie di modifica non devono rubare le lettere ai campi di
        // testo: si applicano solo quando non c'è un dialogo aperto.
        if self.dialog.is_none() {
            if ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::T)) {
                self.apply(Action::FindReplace, ctx);
            }
            if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::Z)) {
                self.apply(Action::Undo, ctx);
            }
            if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::X)) {
                self.apply(Action::Cut, ctx);
            }
            if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::C)) {
                self.apply(Action::Copy, ctx);
            }
            if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::V)) {
                self.apply(Action::Paste, ctx);
            }
            if alt && ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                self.apply(Action::Back, ctx);
            }
            if alt && ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                self.apply(Action::Forward, ctx);
            }
            // Scorciatoie di navigazione di MENU 1000 (Vai a).
            if ctrl && shift {
                let goto = if ctx.input(|i| i.key_pressed(egui::Key::O)) {
                    Some(Page::Accounts)
                } else if ctx.input(|i| i.key_pressed(egui::Key::A)) {
                    Some(Page::Scheduled)
                } else if ctx.input(|i| i.key_pressed(egui::Key::I)) {
                    Some(Page::Portfolio)
                } else if ctx.input(|i| i.key_pressed(egui::Key::P)) {
                    Some(Page::Budget)
                } else if ctx.input(|i| i.key_pressed(egui::Key::C)) {
                    Some(Page::Categories)
                } else if ctx.input(|i| i.key_pressed(egui::Key::R)) {
                    Some(Page::Reports)
                } else {
                    None
                };
                if let Some(page) = goto {
                    self.apply(Action::Goto(page), ctx);
                }
            }
            // Ctrl+K: calcolatrice e convertitore.
            if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::K)) {
                self.apply(Action::Goto(Page::Tools), ctx);
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dialog = None;
        }

        if let Some(limit) = self.auto_close {
            if self.started.elapsed().as_secs_f32() > limit {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }

        let mut pending: Option<Action> = None;

        egui::TopBottomPanel::top("titlebar")
            .exact_height(22.0)
            .frame(egui::Frame::NONE.fill(Color32::from_rgb(0x00, 0x00, 0x80)))
            .show(ctx, |ui| {
                self.title_bar(ui, ctx);
            });

        egui::TopBottomPanel::top("menubar")
            .frame(
                egui::Frame::NONE
                    .fill(theme::WIN_FACE)
                    .stroke(Stroke::new(1.0_f32, theme::WIN_SHADOW))
                    .inner_margin(egui::Margin::symmetric(2, 0)),
            )
            .show(ctx, |ui| {
                ui.scope(|ui| {
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                    ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                    if let Some(a) = self.menu_bar(ui) {
                        pending = Some(a);
                    }
                });
            });

        egui::TopBottomPanel::top("navbar")
            .exact_height(44.0)
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                if let Some(a) = self.nav_strip(ui) {
                    pending = Some(a);
                }
            });

        egui::SidePanel::left("navigation")
            .exact_width(172.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(NAVY_DARK))
            .show(ctx, |ui| {
                if let Some(a) = self.nav_panel(ui) {
                    pending = Some(a);
                }
            });

        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(24.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::WIN_FACE)
                    .stroke(Stroke::new(1.0_f32, theme::WIN_SHADOW))
                    .inner_margin(egui::Margin::symmetric(2, 2)),
            )
            .show(ctx, |ui| {
                self.status_bar(ui);
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    // Margine destro più ampio: la barra di scorrimento non deve
                    // coprire gli importi allineati a destra.
                    .inner_margin(egui::Margin {
                        left: 8,
                        right: 22,
                        top: 0,
                        bottom: 0,
                    }),
            )
            .show(ctx, |ui| {
                let action = egui::ScrollArea::vertical()
                    .id_salt("page_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.page {
                    Page::Home => views::home(self, ui),
                    Page::Accounts => views::accounts(self, ui),
                    Page::Register => views::register(self, ui),
                    Page::Scheduled => views_more::scheduled(self, ui),
                    Page::Transactions => views::transactions(self, ui),
                    Page::Categories => views::categories(self, ui),
                    Page::Budget => views_more::budget(self, ui),
                    Page::Portfolio => views_more::portfolio(self, ui),
                    Page::Investments => super::views_finance::investments(self, ui),
                    Page::Loans => views_more::loans(self, ui),
                    Page::Invoices => super::views_finance::invoices(self, ui),
                    Page::Reports => views_more::reports(self, ui),
                    Page::Tools => views_more::tools(self, ui),
                    Page::Help => views_more::help(self, ui),
                    })
                    .inner;
                if let Some(a) = action {
                    pending = Some(a);
                }
            });

        if let Some(mut dialog) = self.dialog.take() {
            let keep = dialog.show(ctx, self);
            // La X della barra del titolo chiede la chiusura tramite un flag
            // condiviso, perché il dialogo non conosce il proprio stato.
            let closed = ctx.data(|d| {
                d.get_temp::<bool>(egui::Id::new("money_dialog_close"))
                    .unwrap_or(false)
            });
            if closed {
                ctx.data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("money_dialog_close"))
                });
            } else if keep {
                self.dialog = Some(dialog);
            }
        }

        self.help_popup_window(ctx);
        self.toast(ctx);

        if let Some(action) = pending {
            self.apply(action, ctx);
        }

        if let Some((_, at)) = &self.toast {
            if at.elapsed().as_secs_f32() < 4.0 {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            } else {
                self.toast = None;
            }
        }
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 716.0])
            .with_min_inner_size([1024.0, 620.0])
            .with_position([24.0, 8.0])
            // La barra del titolo è disegnata da Money stesso (blu Windows 98).
            .with_decorations(false)
            .with_title("File personale - Cifra"),
        ..Default::default()
    };
    eframe::run_native(
        "Cifra",
        options,
        Box::new(|cc| Ok(Box::new(MoneyApp::new(cc)))),
    )
}

/// Usato dai test headless per verificare lo stato iniziale senza aprire finestre.
pub fn headless_app() -> MoneyApp {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "money_rust_headless_{}_{}.db",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_file(&path);
    headless_app_at(&path)
}

/// Apre l'archivio indicato senza creare finestre (usato da test e CLI).
pub fn headless_app_at(path: &std::path::Path) -> MoneyApp {
    let db = Db::open(path).expect("db");
    // La valuta viene dall'archivio: con «ITL» fisso il guscio disegnava
    // «Lit» anche su un file in euro, cioè su ogni pagina, a ogni importo.
    let currency = db.base_currency();
    let mut app = MoneyApp {
        db,
        page: Page::Home,
        accounts: Vec::new(),
        categories: Vec::new(),
        snapshot: Snapshot::default(),
        selected_account: Some(1),
        views: Vec::new(),
        search: String::new(),
        period: Period::All,
        month: current_month(),
        month_income: Money::ZERO,
        month_expense: Money::ZERO,
        month_initialized: false,
        budget_rows: Vec::new(),
        holdings: Vec::new(),
        securities: Vec::new(),
        invest_book: investments::InvestBook::default(),
        invest_account: None,
        parties: Vec::new(),
        invoices: Vec::new(),
        invoice_tab: 0,
        vat_month: current_month(),
        net_worth: NetWorth::default(),
        income: None,
        income_prev: None,
        cashflow: Vec::new(),
        worth_trend: Vec::new(),
        tax: None,
        cat_totals: Vec::new(),
        report_year: 2000,
        year_initialized: true,
        report_tab: ReportTab::Income,
        report_interval: 0,
        report_detail: true,
        report_compare: false,
        report_title: "Rendiconto".into(),
        report_rename: false,
        report_show_percent: false,
        report_graph: true,
        report_bars: 8,
        report_chart: 0,
        report_filter: String::new(),
        report_preset: None,
        report_presets: Vec::new(),
        scheduled_view: 0,
        calendar_month: "2000-01".into(),
        calendar_day: None,
        loan: LoanFormState::new(),
        loan_account_id: None,
        loan_loaded_account: None,
        loan_prepay: String::new(),
        loan_reduce_payment: true,
        converter_amount: "1.000.000".into(),
        converter_from: 1,
        converter_to: 0,
        converter_rate: "1,08".into(),
        dialog: None,
        quotes_rx: None,
        selected_tx: None,
        toast: None,
        status: "Pronto".into(),
        import_report: None,
        budget_edits: HashMap::new(),
        price_edits: HashMap::new(),
        help_topic: 0,
        help_search: String::new(),
        preview_page: 0,
        help_popup: None,
        confirm_reset: false,
        db_path: path.to_path_buf(),
        settings_currency: currency,
        history: vec![Page::Home],
        history_pos: 0,
        favorites: Vec::new(),
        undo_stack: Vec::new(),
        snapshot_dir: storage::data_dir().join("undo"),
        undo_seq: 0,
        clip: None,
        locked: false,
        unlock_input: String::new(),
        view_mode: 1,
        find: FindReplaceForm::default(),
        printer: PrinterSettings::default(),
        cheques: ChequeSettings::default(),
        advice: AdviceSettings::default(),
        invoice_settings: InvoiceSettings::default(),
        portfolio_view: PortfolioView::default(),
        recent_archives: Vec::new(),
        last_reload: Instant::now(),
        started: Instant::now(),
        auto_close: None,
    };
    app.view_mode = app
        .db
        .setting("view_mode")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
        .min(2);
    app.printer = PrinterSettings::load(&app.db);
    app.cheques = load_cheques(&app.db);
    app.advice = AdviceSettings::load(&app.db);
    app.load_favorites();
    app.load_report_settings();
    app.load_report_presets();
    app.locked = app.has_password();
    app.reload();
    app
}

/// Legge le impostazioni del libretto d'assegni dalla tabella `settings`.
fn load_cheques(db: &Db) -> ChequeSettings {
    let keys = [
        "cheque_bank",
        "cheque_holder",
        "cheque_account",
        "cheque_start",
        "cheque_memo",
    ];
    let pairs: Vec<(String, String)> = keys
        .iter()
        .map(|key| ((*key).to_string(), db.setting(key).unwrap_or_default()))
        .collect();
    ChequeSettings::from_pairs(&pairs)
}

use chrono::Datelike;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prezzi_movimenti_ripristino_backup_precedente() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("investment-restore-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let live = dir.join("live.db");
        let backup = dir.join("old.db");
        {
            let db = Db::open_blank(&backup).unwrap();
            db.conn.execute("INSERT INTO accounts(id,name,kind) VALUES(1,'Titoli','investment')", []).unwrap();
            db.conn.execute("INSERT INTO securities(id,symbol,name) VALUES(1,'T','Test')", []).unwrap();
            db.conn.execute(
                "INSERT INTO investment_tx(account_id,security_id,date,price,shares,amount)
                 VALUES(1,1,'2026-01-01',1388,72,99922)", []
            ).unwrap();
            db.conn.execute("DELETE FROM settings WHERE key='investment_prices_milli'", []).unwrap();
        }
        let before = std::fs::read(&backup).unwrap();
        let mut app = headless_app_at(&live);
        app.restore_from(&backup).unwrap();
        assert_eq!(std::fs::read(&backup).unwrap(), before, "il backup scelto non deve essere modificato");
        assert_eq!(app.db.investment_transactions(None).unwrap()[0].price.milli(), 13_880);
        let safety_copy = live.with_extension("before_restore.mbf");
        let saved = std::fs::read(&safety_copy).unwrap();
        assert!(app.restore_from(&safety_copy).is_err());
        assert_eq!(std::fs::read(&safety_copy).unwrap(), saved);
        assert_eq!(app.db.investment_transactions(None).unwrap()[0].price.milli(), 13_880);
        drop(app);
        let db = Db::open(&live).unwrap();
        assert_eq!(db.investment_transactions(None).unwrap()[0].price.milli(), 13_880);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn prezzi_movimenti_salvati_generano_importi_a_precisione_completa() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("investment-app-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("app.db");
        let mut app = headless_app_at(&path);
        let mut account = Account::new("Investimenti test", AccountKind::Investment);
        app.db.save_account(&mut account).unwrap();
        let mut security = Security {
            id: 0, symbol: "TEST-PRECISIONE".into(), name: "Test".into(), kind: "fondo".into(),
            price: Price::ZERO, prev_close: Price::ZERO, prev_year_close: Price::ZERO,
        };
        app.db.save_security(&mut security).unwrap();
        let mut tx = InvestmentTx::new(account.id, security.id, today(), InvestKind::Buy);
        tx.shares = 72.0;
        tx.price = Price::from_milli(13_878);
        tx.fee = Money::from_cents(10);
        let id = app.save_investment(tx).unwrap();
        let row = app.db.investment_transactions(Some(account.id)).unwrap()
            .into_iter().find(|tx| tx.id == id).unwrap();
        assert_eq!(row.price.milli(), 13_878);
        assert_eq!(row.amount, Money::from_cents(-99_932));
        let transactions = app.db.transactions(&TxFilter::default()).unwrap();
        let linked = transactions.iter().find(|t| Some(t.tx.id) == row.tx_id).unwrap();
        assert_eq!(linked.tx.amount, row.amount);
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn fattura_pdf_impaginata() {
        let path = std::env::temp_dir().join(format!(
            "money_rust_invoice_{}_{}.db",
            std::process::id(),
            1
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut db = Db::open(&path).expect("db");
            let mut party = Party::new("Rossi Costruzioni S.r.l.");
            party.vat_number = "01234567890".into();
            party.address = "Via Roma 12
20100 Milano".into();
            party.tax_code = "RSSMRC60A01F205X".into();
            party.email = "amministrazione@rossicostruzioni.it".into();
            let pid = db.save_party(&mut party).expect("party");
            let mut inv = Invoice::new(
                InvoiceKind::Sale,
                Some(pid),
                NaiveDate::from_ymd_opt(2000, 3, 15).unwrap(),
            );
            inv.number = "12/2000".into();
            inv.notes = "Pagamento a 30 giorni fine mese.".into();
            inv.lines = vec![
                InvoiceLine::new(
                    "Fornitura materiali edili",
                    3.0,
                    Money::from_units(250_000),
                    20.0,
                ),
                InvoiceLine::new(
                    "Manodopera specializzata",
                    12.5,
                    Money::from_units(45_000),
                    20.0,
                ),
            ];
            db.save_invoice(&mut inv).expect("invoice");
        }
        let mut app = headless_app_at(&path);
        assert_eq!(app.invoices.len(), 1);
        let id = app.invoices[0].id;
        let (name, bytes) = app.invoice_pdf(id).expect("pdf");
        assert_eq!(name, "fattura_12-2000.pdf");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("FATTURA"));
        assert!(text.contains("TOTALE FATTURA"));
        assert!(text.contains("Rossi Costruzioni"));
        std::fs::create_dir_all("target").ok();
        std::fs::write("target/verifica_fattura.pdf", &bytes).expect("scrivi pdf");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn stato_headless_completo() {
        let app = headless_app();
        assert_eq!(app.accounts.len(), 11);
        assert_eq!(app.views.len(), 701);
        assert_eq!(app.categories.len(), 106);
        assert_eq!(app.holdings.len(), 5);
        assert!(app.net_worth.assets.cents() > 0);
    }

    #[test]
    fn importazione_mny_popola_portafoglio_e_conti_investimento() {
        let path = std::env::temp_dir().join(format!(
            "money_rust_import_{}_{}.db",
            std::process::id(),
            7
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut db = Db::open(&path).expect("db");
            let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.mny");
            mny::import_mny(&mut db, &sample).expect("import");
        }
        let app = headless_app_at(&path);
        assert_eq!(
            app.accounts.iter().find(|a| a.id == 1).unwrap().kind,
            AccountKind::Investment
        );
        assert_eq!(app.holdings.len(), 5);
        assert_eq!(app.db.investment_transactions(None).unwrap().len(), 7);
        let position = app.invest_book.position(9, 58).expect("posizione BISSO");
        assert!((position.shares - 2000.0).abs() < 1e-9);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn registra_scadenza_avanza_la_data() {
        let mut app = headless_app();
        let mut s = Scheduled {
            id: 0,
            account_id: 1,
            due_date: chrono::NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            amount: Money::from_units(-50_000),
            payee: "Test ricorrenza".into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 1,
            anchor_day: 20,
            remaining: None,
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        };
        let id = app.db.save_scheduled(&mut s).unwrap();
        let before = app.db.transactions(&TxFilter::default()).unwrap().len();
        app.register_scheduled(id).unwrap();
        let after = app.db.transactions(&TxFilter::default()).unwrap().len();
        assert_eq!(after, before + 1);
        let items = app.db.scheduled().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].due_date,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 20).unwrap()
        );
    }

    #[test]
    fn pagare_e_ignorare_conservano_il_giorno_d_ancoraggio() {
        let mut app = headless_app();
        let due = |app: &MoneyApp, id: i64| {
            app.db
                .scheduled()
                .unwrap()
                .into_iter()
                .find(|s| s.id == id)
                .expect("serie")
                .due_date
        };

        // Affitto del 31: pagato gennaio, febbraio si accorcia ma marzo torna
        // al 31 invece di restare sul 29.
        let mut rent = Scheduled {
            id: 0,
            account_id: 1,
            due_date: chrono::NaiveDate::from_ymd_opt(2000, 1, 31).unwrap(),
            amount: Money::from_units(-100),
            payee: "Affitto".into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 1,
            anchor_day: 31,
            remaining: None,
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        };
        let rent_id = app.db.save_scheduled(&mut rent).unwrap();
        app.register_scheduled(rent_id).unwrap();
        assert_eq!(due(&app, rent_id).to_string(), "2000-02-29");
        app.skip_scheduled(rent_id).unwrap();
        assert_eq!(due(&app, rent_id).to_string(), "2000-03-31");

        // Trasferimento bimestrale del 1: saltarlo porta al 1° maggio, non al
        // 1° aprile.
        let mut transfer = rent.clone();
        transfer.id = 0;
        transfer.payee = "Trasferimento".into();
        transfer.amount = Money::from_units(-1000);
        transfer.due_date = chrono::NaiveDate::from_ymd_opt(2000, 3, 1).unwrap();
        transfer.every = 2;
        transfer.anchor_day = 1;
        let transfer_id = app.db.save_scheduled(&mut transfer).unwrap();
        app.skip_scheduled(transfer_id).unwrap();
        assert_eq!(due(&app, transfer_id).to_string(), "2000-05-01");
        app.skip_scheduled(transfer_id).unwrap();
        assert_eq!(due(&app, transfer_id).to_string(), "2000-07-01");
    }

    #[test]
    fn scadenza_a_numero_di_rate_si_chiude_dopo_l_ultima() {
        let mut app = headless_app();
        let mut s = Scheduled {
            id: 0,
            account_id: 1,
            due_date: chrono::NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            amount: Money::from_units(-50_000),
            payee: "Rata condominio".into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 1,
            anchor_day: 20,
            remaining: Some(2),
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        };
        let id = app.db.save_scheduled(&mut s).unwrap();
        app.register_scheduled(id).unwrap();
        let items = app.db.scheduled().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].remaining, Some(1));
        app.register_scheduled(id).unwrap();
        assert!(app.db.scheduled().unwrap().is_empty());
    }

    #[test]
    fn salta_occorrenza_non_crea_operazioni() {
        let mut app = headless_app();
        let mut s = Scheduled {
            id: 0,
            account_id: 1,
            due_date: chrono::NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            amount: Money::from_units(-50_000),
            payee: "Palestra".into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 2,
            anchor_day: 20,
            remaining: None,
            auto: false,
            notice: 3,
            memo: String::new(),
            splits: Vec::new(),
        };
        let id = app.db.save_scheduled(&mut s).unwrap();
        let before = app.db.transactions(&TxFilter::default()).unwrap().len();
        app.skip_scheduled(id).unwrap();
        assert_eq!(
            app.db.transactions(&TxFilter::default()).unwrap().len(),
            before
        );
        let items = app.db.scheduled().unwrap();
        assert_eq!(
            items[0].due_date,
            chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
        );
    }

    #[test]
    fn pagamento_automatico_registra_le_scadenze_arrivate() {
        let mut app = headless_app();
        let mut s = Scheduled {
            id: 0,
            account_id: 1,
            due_date: today() - chrono::Duration::days(1),
            amount: Money::from_units(-12_000),
            payee: "Abbonamento automatico".into(),
            category_id: None,
            recurrence: "none".into(),
            every: 1,
            anchor_day: 0,
            remaining: None,
            auto: true,
            notice: 5,
            memo: String::new(),
            splits: Vec::new(),
        };
        app.db.save_scheduled(&mut s).unwrap();
        // Una scadenza non automatica non deve essere toccata.
        let mut manual = s.clone();
        manual.id = 0;
        manual.auto = false;
        manual.payee = "Manuale".into();
        app.db.save_scheduled(&mut manual).unwrap();
        let before = app.db.transactions(&TxFilter::default()).unwrap().len();
        assert_eq!(app.run_autopay(), 1);
        assert_eq!(
            app.db.transactions(&TxFilter::default()).unwrap().len(),
            before + 1
        );
        let items = app.db.scheduled().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].payee, "Manuale");
    }

    #[test]
    fn riconciliazione_azzera_la_differenza() {
        let mut app = headless_app();
        let account = app.accounts.first().unwrap().id;
        let views = app
            .db
            .transactions(&TxFilter {
                account_id: Some(account),
                ..Default::default()
            })
            .unwrap();
        let ids: Vec<i64> = views
            .iter()
            .filter(|v| !v.tx.cleared)
            .map(|v| v.tx.id)
            .collect();
        assert!(!ids.is_empty());
        let balance = app.db.balance(account).unwrap();
        let difference = app
            .reconcile(
                account,
                chrono::NaiveDate::from_ymd_opt(2000, 8, 31).unwrap(),
                balance,
                &ids,
            )
            .unwrap();
        assert_eq!(difference, Money::ZERO);
        let cleared = app
            .db
            .transactions(&TxFilter {
                account_id: Some(account),
                ..Default::default()
            })
            .unwrap()
            .iter()
            .filter(|v| v.tx.cleared)
            .count();
        assert_eq!(cleared, ids.len());
        assert!(app.db.setting(&format!("recon_{account}")).is_some());
    }

    #[test]
    fn budget_automatico_scrive_le_quote_del_mese() {
        let mut app = headless_app();
        let month = app.db.latest_transaction_month().expect("mese con dati");
        let parts: Vec<i32> = month.split('-').filter_map(|v| v.parse().ok()).collect();
        let from = NaiveDate::from_ymd_opt(parts[0], parts[1] as u32, 1).unwrap();
        let to = from + chrono::Duration::days(27);
        let (count, total) = app
            .apply_auto_budget(from, to, Rounding::None, Scope::All, &month)
            .unwrap();
        assert!(count > 0, "il mese di prova deve avere categorie di spesa");
        assert!(total.cents() > 0);
        let rows = app.db.budget_view(&month).unwrap();
        assert!(rows.iter().any(|r| !r.budget.is_zero()));
    }

    #[test]
    fn rettifica_di_riconciliazione_chiude_la_differenza_bancaria() {
        let mut app = headless_app();
        let mut account = Account::new("Conto rettifica", AccountKind::Bank);
        let account = app.db.save_account(&mut account).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        // Una sola operazione registrata: la banca ha addebitato 200 di
        // commissioni che l'utente non ha inserito.
        let mut tx = Transaction::new(
            account,
            NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(),
            Money::from_units(-1_000),
        );
        tx.payee = "Assegno".into();
        let id = app.db.save_transaction(&mut tx).unwrap();
        let statement = Money::from_units(-1_200);

        let difference = app.reconcile(account, date, statement, &[id]).unwrap();
        assert_eq!(difference, Money::from_units(-200));
        let current = crate::engine::reconcile::cleared_balance(&app.db, account, date);
        assert_eq!(current, Money::from_units(-1_000));

        let adjustment = app
            .adjust_reconciliation(account, date, difference)
            .unwrap();
        let saved = app.db.transaction(adjustment).unwrap().unwrap();
        assert_eq!(saved.payee, "Rettifica di riconciliazione");
        assert_eq!(saved.date, date);
        assert!(saved.cleared, "la rettifica deve entrare nel saldo riconciliato");
        assert_eq!(
            crate::engine::reconcile::cleared_balance(&app.db, account, date),
            statement
        );

        // Una seconda rettifica a zero è un errore, non una riga inutile.
        assert!(app
            .adjust_reconciliation(account, date, Money::ZERO)
            .is_err());
    }

    #[test]
    fn prestito_persistente_e_rate() {
        let mut app = headless_app();
        let mut account = Account::new("Mutuo test", AccountKind::Loan);
        let id = app.db.save_account(&mut account).unwrap();
        app.setup_loan(
            id,
            Money::from_units(12_000_000),
            6.5,
            120,
            LoanMethod::French,
            chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            Money::ZERO,
            Money::ZERO,
        )
        .unwrap();
        let terms = app.db.loan_terms(id).unwrap().unwrap();
        assert_eq!(terms.paid, 0);
        assert_eq!(terms.months, 120);
        assert_eq!(app.db.loan_plan(id).unwrap().len(), 120);
        assert_eq!(app.db.balance(id).unwrap(), Money::from_units(-12_000_000));

        let before = app.db.transactions(&TxFilter::default()).unwrap().len();
        let msg = app.pay_loan_installment().unwrap();
        assert!(msg.contains("Rata 1/120"));
        assert_eq!(app.db.transactions(&TxFilter::default()).unwrap().len(), before + 1);
        assert_eq!(app.db.loan_terms(id).unwrap().unwrap().paid, 1);
        assert!(app.db.balance(id).unwrap().cents() > -1_200_000_000);
        assert_eq!(app.db.loan_plan(id).unwrap().len(), 120);
    }

    #[test]
    fn documento_assegni_con_importo_in_lettere() {
        let mut app = headless_app();
        let account = app.accounts[0].id;
        let mut tx = Transaction::new(
            account,
            NaiveDate::from_ymd_opt(2000, 5, 12).unwrap(),
            Money::from_units(-1_500),
        );
        tx.payee = "Idraulico Bianchi".into();
        tx.number = "101".into();
        let id = app.db.save_transaction(&mut tx).unwrap();
        app.cheques.start_number = 101;
        let (bytes, count) = app.cheques_document(&[id], 0).unwrap();
        assert_eq!(count, 1);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("Idraulico Bianchi"));
        assert!(text.contains("millecinquecento/00"));
        assert!(text.contains("101"));
    }

    #[test]
    fn ripristino_conserva_le_suddivisioni_delle_operazioni() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("restore-splits-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let live = dir.join("live.db");
        let backup = dir.join("backup.db");
        let mut app = headless_app_at(&live);
        app.db.conn.execute(
            "INSERT INTO tx_splits(transaction_id, category_id, amount, memo)
             SELECT id, NULL, 100, 'quota di prova' FROM transactions LIMIT 1", []
        ).unwrap();
        app.db.conn.execute(
            "INSERT INTO tx_split_orphans(transaction_id, category_id, amount, memo)
             VALUES(999999, NULL, 200, 'orfana di prova')", []
        ).unwrap();
        app.db.backup_to(&backup).unwrap();
        app.db.conn.execute("DELETE FROM tx_splits", []).unwrap();
        app.db.conn.execute("DELETE FROM tx_split_orphans", []).unwrap();
        app.restore_from(&backup).unwrap();
        let count: i64 = app.db.conn.query_row(
            "SELECT count(*) FROM tx_splits WHERE memo='quota di prova'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(count, 1);
        let orphan: i64 = app.db.conn.query_row(
            "SELECT count(*) FROM tx_split_orphans WHERE memo='orfana di prova'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(orphan, 1, "il backup conserva anche le orfane");
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ripristino_copia_tx_split_orphans_senza_perdite_ne_duplicazioni() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("restore-orphans-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let live = dir.join("live.db");
        let backup = dir.join("backup.db");
        let mut app = headless_app_at(&live);
        for (id, memo) in [(900_001, "orfana uno"), (900_002, "orfana due")] {
            app.db.conn.execute(
                "INSERT INTO tx_split_orphans(id, transaction_id, category_id, amount, memo)
                 VALUES(?1, 999999, NULL, 100, ?2)",
                rusqlite::params![id, memo],
            ).unwrap();
        }
        app.db.backup_to(&backup).unwrap();
        app.db.conn.execute("DELETE FROM tx_split_orphans", []).unwrap();
        app.restore_from(&backup).unwrap();
        let count: i64 = app.db.conn.query_row(
            "SELECT COUNT(*) FROM tx_split_orphans WHERE id IN (900001,900002)", [], |row| row.get(0)
        ).unwrap();
        let distinct: i64 = app.db.conn.query_row(
            "SELECT COUNT(DISTINCT id) FROM tx_split_orphans WHERE id IN (900001,900002)", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(count, 2, "entrambe le orfane devono tornare");
        assert_eq!(distinct, 2, "nessuna duplicazione nel ripristino");
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ripristino_fallito_non_cancella_i_dati_correnti() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("restore-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let live = dir.join("live.db");
        let bad = dir.join("bad.db");
        let bad_db = Db::open_blank(&bad).unwrap();
        bad_db.conn.execute(
            "INSERT INTO transactions(id, account_id, date, amount) VALUES(1, 999, '2026-01-01', 100)", []
        ).unwrap_err();
        bad_db.conn.execute_batch("PRAGMA foreign_keys=OFF;").unwrap();
        bad_db.conn.execute(
            "INSERT INTO transactions(id, account_id, date, amount) VALUES(1, 999, '2026-01-01', 100)", []
        ).unwrap();
        drop(bad_db);
        let mut app = headless_app_at(&live);
        app.db.set_setting("restore_test", "conservato").unwrap();
        assert!(app.restore_from(&bad).is_err());
        assert_eq!(app.db.setting("restore_test").as_deref(), Some("conservato"));
        assert!(app.db.accounts().unwrap().len() > 0);
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn annulla_ripristina_larchivio() {
        let mut app = headless_app();
        // Cartella propria: la prova non deve dipendere da dove punta
        // `data_dir()` in questo istante (un'altra prova cambia
        // `MONEY2000RUST_HOME` a processo avviato e poi cancella la cartella).
        let dir = std::env::temp_dir().join(format!("money_undo_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        app.snapshot_dir = dir.clone();
        let before = app.db.transactions(&TxFilter::default()).unwrap().len();
        let id = app.db.transactions(&TxFilter::default()).unwrap()[0].tx.id;
        app.push_undo("eliminazione di prova");
        app.db.delete_transaction(id).unwrap();
        assert_eq!(
            app.db.transactions(&TxFilter::default()).unwrap().len(),
            before - 1
        );
        app.undo();
        assert_eq!(
            app.db.transactions(&TxFilter::default()).unwrap().len(),
            before,
            "l'Annulla deve rimettere l'operazione eliminata"
        );
        assert!(app.undo_stack.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preferiti_persistiti() {
        let path = std::env::temp_dir().join(format!(
            "money_rust_fav_{}_{}.db",
            std::process::id(),
            7
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut app = headless_app_at(&path);
            app.page = Page::Budget;
            app.toggle_favorite();
            app.page = Page::Reports;
            app.toggle_favorite();
            assert_eq!(app.favorites.len(), 2);
        }
        let app = headless_app_at(&path);
        assert!(app.is_favorite(Page::Budget));
        assert!(app.is_favorite(Page::Reports));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn password_blocca_e_sblocca() {
        let mut app = headless_app();
        app.set_password(Some("segreta"));
        assert!(app.has_password());
        app.locked = true;
        assert!(!app.unlock("sbagliata"));
        assert!(app.locked, "una password errata non deve sbloccare");
        assert!(app.unlock("segreta"));
        assert!(!app.locked);
        app.set_password(None);
        assert!(!app.has_password());
    }

    #[test]
    fn quotazioni_manuali_e_simboli() {
        let mut app = headless_app();
        let id = app.securities[0].id;
        let before = app.securities[0].price;
        // Prezzo digitato a mano: niente file, niente CSV.
        let n = app
            .apply_quotes(&[(id, Price::from_float(1234.5))], &[(id, "ENI.MI".into())])
            .unwrap();
        assert_eq!(n, 1);
        let updated = app.securities.iter().find(|s| s.id == id).unwrap();
        assert_eq!(updated.price, Price::from_float(1234.5));
        assert_eq!(updated.prev_close, before);
        assert_eq!(updated.symbol, "ENI.MI");
    }

    #[test]
    fn rendiconto_colonne_configurabili() {
        let mut app = headless_app();
        app.report_tab = ReportTab::Income;
        app.report_detail = true;
        app.report_compare = true;
        app.report_show_percent = true;
        let page = app.report_page();
        let header = &page.sections[0].rows[0].cells;
        assert!(header.contains(&"%".to_string()), "manca la colonna percentuale: {header:?}");
        assert!(
            header.iter().any(|c| c.starts_with("Anno ")),
            "manca il confronto con l'anno precedente: {header:?}"
        );
        // Voce, dettaglio, importo, %, anno precedente, variazione.
        assert_eq!(page.columns(), 6);
        // La percentuale di una voce di entrata sta fra 0 e 100.
        let row = page.sections[0]
            .rows
            .iter()
            .find(|r| !r.strong && r.cells.len() == 6)
            .expect("nessuna voce di dettaglio");
        let pct: f64 = row.cells[3]
            .trim_end_matches('%')
            .replace(',', ".")
            .parse()
            .expect("percentuale non numerica");
        assert!((0.0..=100.0).contains(&pct), "percentuale fuori scala: {pct}");
    }

    #[test]
    fn rendiconto_senza_dettaglio_resta_sui_totali() {
        let mut app = headless_app();
        app.report_tab = ReportTab::Income;
        app.report_detail = false;
        app.report_compare = false;
        app.report_show_percent = false;
        let page = app.report_page();
        // Intestazione + totale per le entrate, altrettanto per le spese.
        assert_eq!(page.sections[0].rows.len(), 2);
        assert_eq!(page.sections[1].rows.len(), 2);
        assert_eq!(page.columns(), 3);
    }

    #[test]
    fn impostazioni_rendiconto_persistite() {
        let path = std::env::temp_dir().join(format!(
            "money_rust_report_cfg_{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut app = headless_app_at(&path);
            app.report_show_percent = true;
            app.report_graph = false;
            app.report_bars = 4;
            app.report_chart = 2;
            app.report_compare = true;
            app.report_interval = 1;
            app.report_tab = ReportTab::Flow;
            app.report_title = "Rendiconto di prova".into();
            app.save_report_settings();
        }
        let app = headless_app_at(&path);
        assert!(app.report_show_percent, "la colonna percentuale non è stata salvata");
        assert!(!app.report_graph, "l'interruttore del grafico non è stato salvato");
        assert_eq!(app.report_bars, 4);
        assert_eq!(app.report_chart, 2, "il tipo di grafico non è stato salvato");
        assert!(app.report_compare, "il confronto con l'anno precedente non è stato salvato");
        assert_eq!(app.report_interval, 1, "l'intervallo non è stato salvato");
        assert_eq!(app.report_tab, ReportTab::Flow, "la scheda non è stata salvata");
        assert_eq!(app.report_title, "Rendiconto di prova");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn reimposta_toglie_le_personalizzazioni_del_rendiconto() {
        let path = std::env::temp_dir().join(format!(
            "money_rust_report_reset_{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut app = headless_app_at(&path);
            assert!(
                !app.report_customized(),
                "un archivio appena aperto non ha personalizzazioni"
            );
            app.report_show_percent = true;
            app.report_graph = false;
            app.report_bars = 4;
            app.report_chart = 2;
            app.report_detail = false;
            app.report_title = "Rendiconto di prova".into();
            app.save_report_preset("Mio rendiconto").expect("rendiconto salvato");
            app.save_report_settings();
            assert!(app.report_customized(), "il pulsante resta grigio su un rendiconto personalizzato");

            app.reset_report_settings();
            assert!(!app.report_customized());
            assert!(!app.report_show_percent);
            assert!(app.report_graph);
            assert_eq!(app.report_bars, 8);
            assert_eq!(app.report_chart, 0);
            assert!(app.report_detail);
            assert_eq!(app.report_title, "Rendiconto");
            assert!(app.report_preset.is_none());
            assert_eq!(
                app.report_presets.len(),
                1,
                "reimpostare non deve cancellare il rendiconto salvato"
            );
        }
        let reloaded = headless_app_at(&path);
        assert!(!reloaded.report_customized(), "le personalizzazioni sono rimaste su disco");
        assert!(reloaded.report_graph);
        assert_eq!(reloaded.report_bars, 8);
        assert_eq!(reloaded.report_title, "Rendiconto");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rendiconto_salvato_si_riapre_e_si_elimina() {
        let path = std::env::temp_dir().join(format!(
            "money_rust_report_preset_{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut app = headless_app_at(&path);
            app.report_tab = ReportTab::Worth;
            app.report_interval = 1;
            app.report_year = 1999;
            app.report_detail = false;
            app.report_show_percent = true;
            app.report_graph = false;
            app.report_bars = 12;
            app.report_chart = 2;
            app.report_title = "Patrimonio famiglia".into();
            app.report_filter = "casa".into();
            app.save_report_preset("Patrimonio").unwrap();
            assert_eq!(app.report_presets.len(), 1);
            assert_eq!(app.report_preset.as_deref(), Some("Patrimonio"));
            // Lo stesso nome aggiorna la voce invece di duplicarla.
            app.report_bars = 4;
            app.save_report_preset("patrimonio").unwrap();
            assert_eq!(app.report_presets.len(), 1, "rendiconto duplicato");
            assert_eq!(app.report_presets[0].bars, 4);
            assert!(app.save_report_preset("   ").is_err());
        }

        let mut app = headless_app_at(&path);
        assert_eq!(app.report_presets.len(), 1, "elenco non riaperto");
        assert!(app.report_preset.is_none(), "nessun rendiconto dovrebbe essere attivo");
        assert!(app.apply_report_preset("Patrimonio"));
        assert_eq!(app.report_tab, ReportTab::Worth);
        assert_eq!(app.report_interval, 1);
        assert_eq!(app.report_year, 1999);
        assert!(!app.report_detail);
        assert!(app.report_show_percent);
        assert!(!app.report_graph);
        assert_eq!(app.report_bars, 4);
        assert_eq!(app.report_chart, 2);
        assert_eq!(app.report_filter, "casa", "il filtro non è stato riapplicato");
        assert!(!app.apply_report_preset("Inesistente"));

        app.delete_report_preset("Patrimonio").unwrap();
        let reloaded = headless_app_at(&path);
        assert!(reloaded.report_presets.is_empty(), "il rendiconto eliminato è riapparso");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn filtro_delle_voci_agisce_su_pagina_ed_excel() {
        let mut app = headless_app();
        app.report_tab = ReportTab::Income;
        app.report_detail = true;
        let inc = app.income.clone().expect("conto economico");
        let target = inc
            .expenses
            .iter()
            .max_by_key(|r| r.amount.cents().abs())
            .map(|r| r.label.clone())
            .expect("nessuna spesa nel seed");
        let other = inc
            .expenses
            .iter()
            .find(|r| r.label != target)
            .map(|r| r.label.clone())
            .expect("serve almeno un'altra voce");
        app.report_filter = target.to_lowercase();
        assert!(app.report_row_visible(&target, ""), "la voce scelta non passa il filtro");
        assert!(!app.report_row_visible(&other, ""), "voce fuori filtro visibile");

        let page = app.report_page();
        let detail: Vec<String> = page
            .sections
            .iter()
            .flat_map(|s| s.rows.iter())
            .filter(|r| !r.strong && r.cells.first().is_some_and(|c| c.starts_with("    ")))
            .map(|r| r.cells[0].trim().to_string())
            .collect();
        assert_eq!(detail, vec![target.clone()], "il filtro non ha lasciato una sola voce");
        // I totali del rendiconto restano quelli completi.
        assert!(
            page.sections
                .iter()
                .any(|s| s.rows.iter().any(|r| r.strong && r.cells[0].starts_with("Totale"))),
            "mancano i totali completi"
        );

        // L'Excel nasce dalla stessa pagina filtrata: una riga per la voce
        // scelta, nessuna per quella esclusa.
        let xls = app.report_xls();
        assert_eq!(xls.matches(&format!(">    {target}<")).count(), 1);
        assert_eq!(xls.matches(&format!(">    {other}<")).count(), 0);

        // PDF e anteprima leggono la stessa pagina.
        let pdf = app.report_pdf_bytes();
        assert!(pdf.starts_with(b"%PDF"));
    }

    #[test]
    fn pdf_del_rendiconto_viene_generato() {
        let mut app = headless_app();
        app.report_show_percent = true;
        let bytes = app.report_pdf_bytes();
        assert!(bytes.starts_with(b"%PDF"), "non è un PDF");
        assert!(bytes.windows(6).any(|w| w == b"/Type "), "manca la pagina PDF");
        assert!(bytes.len() > 1000, "PDF troppo piccolo: {} byte", bytes.len());
    }

    #[test]
    fn registro_impaginato_con_saldo_e_pagine() {
        let mut app = headless_app();
        let bank = app
            .accounts
            .iter()
            .find(|a| a.kind == AccountKind::Bank)
            .map(|a| a.id);
        app.selected_account = bank;
        app.reload();
        assert!(!app.views.is_empty(), "il conto di prova non ha operazioni");
        let page = app.register_page();
        assert!(page.title.starts_with("REGISTRO — "), "titolo inatteso: {}", page.title);
        assert_eq!(
            page.sections[0].rows[0].cells,
            vec!["Data", "Descrizione", "Categoria", "Importo", "Saldo"]
        );
        // Una riga per operazione, con il saldo progressivo nell'ultima colonna:
        // è ciò che distingue il registro dal rendiconto. Il registro stampa
        // solo le operazioni del conto scelto, non tutto l'archivio.
        let expected = app
            .db
            .transactions(&TxFilter {
                account_id: bank,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(page.sections[0].rows.len(), expected.len() + 1);
        assert!(
            page.sections[0].rows.len() < app.snapshot.tx_count as usize,
            "il registro ha preso le operazioni di tutti i conti"
        );
        let last = page.sections[0].rows.last().unwrap();
        assert_eq!(
            last.cells[4],
            app.fmt(expected.last().unwrap().running_balance)
        );
        assert!(page.sections[1].rows.iter().any(|r| r.cells[0] == "Saldo del conto"));

        let bytes = app.register_pdf_bytes();
        let text = String::from_utf8_lossy(&bytes).to_string();
        assert!(bytes.starts_with(b"%PDF"), "non è un PDF");
        assert!(text.contains("REGISTRO"), "manca il titolo nel PDF");
        assert!(text.contains("Pagina 1 di "), "manca la numerazione delle pagine");
        let pages: usize = text
            .split("/Count ")
            .nth(1)
            .and_then(|s| s.split_whitespace().next())
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        assert!(pages > 1, "un registro lungo deve occupare più fogli");
        assert!(
            text.contains(&format!("Pagina {pages} di {pages}")),
            "l'ultima pagina non dichiara il totale {pages}"
        );
    }

    #[test]
    fn modelli_di_stampa_del_registro() {
        let mut app = headless_app();
        app.selected_account = app
            .accounts
            .iter()
            .find(|a| a.kind == AccountKind::Bank)
            .map(|a| a.id);
        app.reload();
        app.printer.style = PrintStyle::Standard;
        assert_eq!(app.register_page().sections[0].rows[0].cells.len(), 5);
        app.printer.style = PrintStyle::Detailed;
        let detailed = app.register_page();
        assert_eq!(detailed.sections[0].rows[0].cells.len(), 6);
        assert_eq!(detailed.sections[0].rows[0].cells[5], "R");
        app.printer.style = PrintStyle::Summary;
        let summary = app.register_page();
        assert_eq!(summary.sections[0].heading, "SINTESI PER CATEGORIA");
        assert_eq!(summary.sections[0].rows[0].cells.len(), 2);
        assert!(summary.sections[0].rows.len() > 2, "la sintesi è vuota");
    }

    #[test]
    fn rendiconto_esportato_in_excel() {
        let mut app = headless_app();
        let xml = app.report_xls();
        assert!(xml.starts_with("<?xml"), "non è XML");
        assert!(xml.contains("urn:schemas-microsoft-com:office:spreadsheet"));
        assert!(xml.contains("<Worksheet"), "manca il foglio");
        assert!(xml.ends_with("</Workbook>\n"));
        app.report_title = "A & B <test>".into();
        let xml = app.report_xls();
        assert!(xml.contains("A &amp; B &lt;TEST&gt;"), "XML non escapato");
    }

    #[test]
    fn nota_di_credito_storna_e_si_stampa() {
        let mut app = headless_app();
        let mut inv = Invoice::new(
            InvoiceKind::SaleCredit,
            None,
            NaiveDate::from_ymd_opt(2026, 3, 20).unwrap(),
        );
        inv.number = "2026/001".into();
        inv.lines = vec![InvoiceLine::new(
            "Reso merce",
            1.0,
            Money::from_cents(100_000),
            22.0,
        )];
        let id = app.save_invoice(inv).unwrap();
        let saved = app.db.invoice(id).unwrap().unwrap();
        assert_eq!(saved.kind, InvoiceKind::SaleCredit);
        let signed = vat::signed_totals(&saved);
        assert_eq!(signed.taxable, Money::from_cents(-100_000));
        assert_eq!(signed.vat, Money::from_cents(-22_000));
        assert_eq!(signed.total, Money::from_cents(-122_000));

        let (name, bytes) = app.invoice_pdf(id).unwrap();
        assert!(name.starts_with("nota_credito_"), "nome inatteso: {name}");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("NOTA DI CREDITO"), "titolo assente nel PDF");
        assert!(text.contains("TOTALE NOTA DI CREDITO"));
    }

    #[test]
    fn intestazione_fattura_dal_cedente() {
        let mut app = headless_app();
        app.invoice_settings.company = "Studio Rossi".into();
        app.invoice_settings.address = "Via Roma 1\n20100 Milano".into();
        app.invoice_settings.vat = "01234567890".into();
        app.invoice_settings.iban = "IT60X0542811101000000123456".into();
        app.invoice_settings.footer = "Pagamento a 30 giorni".into();
        app.invoice_settings.save(&app.db);
        assert_eq!(
            InvoiceSettings::load(&app.db).company,
            "Studio Rossi",
            "i dati del cedente non sono persistenti"
        );

        let mut inv = Invoice::new(
            InvoiceKind::Sale,
            None,
            NaiveDate::from_ymd_opt(2026, 4, 10).unwrap(),
        );
        inv.number = "2026/002".into();
        inv.lines = vec![InvoiceLine::new(
            "Consulenza",
            1.0,
            Money::from_cents(50_000),
            22.0,
        )];
        let id = app.save_invoice(inv).unwrap();
        let (_, bytes) = app.invoice_pdf(id).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("Studio Rossi"), "cedente assente dal PDF");
        assert!(text.contains("01234567890"), "P. IVA assente dal PDF");
        assert!(text.contains("IT60X0542811101000000123456"));
        assert!(text.contains("Pagamento a 30 giorni"));
    }

    #[test]
    fn apre_un_altro_archivio_e_lo_ricorda() {
        // `open_archive` ricorda l'ultimo archivio nella cartella dati: la
        // prova deve usare una cartella sua, altrimenti all'avvio il prodotto
        // riaprirebbe il database temporaneo del test.
        let home = std::env::temp_dir().join(format!("money_open_home_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&home);
        std::env::set_var("MONEY2000RUST_HOME", &home);
        let mut app = headless_app();
        let path = std::env::temp_dir().join(format!(
            "money_open_{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        Db::open_blank(&path).unwrap();
        app.open_archive(&path).unwrap();
        assert_eq!(app.db_path, path);
        assert_eq!(app.accounts.len(), 0, "l'archivio nuovo deve essere vuoto");
        assert!(
            app.recent_archives.iter().any(|p| p == &path),
            "il percorso non è finito tra i recenti"
        );
        let stored: Vec<String> = serde_json::from_str(
            &app.db.setting("recent_archives").unwrap_or_default(),
        )
        .unwrap_or_default();
        assert!(
            stored.contains(&path.display().to_string()),
            "i recenti non sono persistiti: {stored:?}"
        );
        // Su Windows un file ancora aperto non si cancella: la connessione
        // va chiusa prima, altrimenti ogni esecuzione lascia un .db in TEMP.
        drop(app);
        let _ = std::fs::remove_file(&path);
        std::env::remove_var("MONEY2000RUST_HOME");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn filtro_periodo() {
        let mut app = headless_app();
        app.page = Page::Transactions;
        app.period = Period::All;
        assert_eq!(app.tx_filter().from, None);
        app.period = Period::Year;
        assert!(app.tx_filter().from.is_some());
    }
}
