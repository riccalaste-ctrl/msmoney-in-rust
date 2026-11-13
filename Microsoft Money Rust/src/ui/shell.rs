//! shell.rs — finestra principale nativa, disegnata come l'originale.
//!
//! Didascalia e barra dei menu le disegna Windows: usando una finestra vera con
//! un menu vero, quei pixel coincidono con l'originale per costruzione. Il resto
//! lo dipingeva Money, quindi lo dipingiamo noi.
//!
//! Le misure non sono stime: vengono dalle catture dell'originale in
//! `screenshots/orig/`, lette con `tools/text_rows.py` e `tools/measure_page.py`.
//! Righe del registro 14 px, intestazione 86..102, testo 11 px Tahoma, titolo
//! 20 px Tahoma grassetto a x=158, fascetta del titolo a x>=440 presa dal pixel.
//!
//! Le due illustrazioni (collage della barra laterale e filamenti della fascia)
//! sono pittura, non layout: vengono dai pixel dell'originale. Tutto il testo
//! invece è disegnato da codice, sui dati dell'archivio.
//!
//! La radice tiene lo stato del guscio e la navigazione; il resto è diviso per
//! concern: `win32` (API di Windows), `gdi` (superfici, font, primitive),
//! `paint` (i verbi con cui disegnano le pagine), `style` (colori e disegni),
//! `format` (importi e date),
//! `chrome` (cornice), `pages` (pagine e vocabolario Page/Area), `commands`
//! (da `Act` all'effetto), `window` (finestra e ciclo di messaggi), `close` e
//! `save_prompt` (protezione dell'archivio), `quotes_ui` e le aree grandi.

#![cfg(windows)]
use std::path::PathBuf;

use chrono::{Datelike, NaiveDate};

use crate::engine::loans::{self, AmortRow, LoanParams};
use crate::engine::quotes;
use crate::engine::{planning, products};
use crate::money::{format_money, Money, Price};
use crate::model::{
    Account, AccountKind, Category, CategoryTotal, HoldingView, Invoice, LoanTerms,
    Party, Scheduled, Security, Transaction, TransactionView, TxFilter,
};
use crate::ui::app::MoneyApp;

mod attivita;
mod audit;
mod chrome;
mod close;
mod commands;
mod format;
mod forms;
mod gdi;
mod help_pane;
mod investimenti;
mod pagamenti;
mod pages;
mod paint;
mod quotes_ui;
mod rendiconti;
mod save_prompt;
mod security;
mod template;
mod style;
mod win32;
mod window;

pub use audit::run_audit;
pub use window::run;
use commands::Act;
use forms::{Form, FormKind};
use pages::{Area, Page};
use investimenti::Tab as InvestTab;
use paint::Hits;
// I moduli figli prendono questi tipi con `use super::*`: l'import vive qui
// perché è la radice a esporli, anche se la radice non li nomina.
#[allow(unused_imports)]
use paint::{Canvas, Head, Sidebar, Table};
use format::*;
use gdi::*;
use style::*;
use win32::*;
use paint::{CONTENT_TOP, HEADER_BAND_BOTTOM, SIDEBAR_WIDTH, TOOLBAR_HEIGHT};

/// Altezza di una riga del registro (misurata: separatori ogni 14 px).
const ROW_HEIGHT: i32 = 14;
const REGISTER_TOP: i32 = 103;

/// Il messaggio classico dell'originale quando una voce in linea non esiste
/// più: è la stringa della build del CD, con il nome del servizio al posto
/// di «%s».
const ONLINE_MISSING: &str = "Impossibile trovare i Servizi in linea relativi a %s.";
/// Nome del servizio di quotazioni nella build del CD: è quello che compare
/// nel messaggio classico quando il servizio non risponde.
const QUOTES_SERVICE: &str = "Quotazioni in linea";
/// Impostazione con l'ultimo aggiornamento riuscito (`gg/mm/aaaa hh:mm`).
const QUOTES_UPDATED_KEY: &str = "quotes_updated_at";
/// Orizzonte della previsione del saldo, in giorni.
pub(super) const FORECAST_SETTING: &str = "forecast_days";
pub(super) const FORECAST_VIEW_SETTING: &str = "forecast_view";
/// Chiave della vecchia alternanza completa/compatta: serve a rileggere gli
/// archivi già usati senza perdere la scelta fatta allora.
pub(super) const FORECAST_LEGACY_VIEW_SETTING: &str = "forecast_compact";
pub(super) const FORECAST_HORIZONS: [u32; 4] = [30, 60, 90, 365];
pub(super) const FORECAST_VIEWS: [&str; 3] = ["full", "compact", "minimal"];

/// Le tre forme della previsione: completa (12395), compatta (12417) e
/// minima (12413/12414). Il template aperto dipende da questa scelta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ForecastView {
    Full,
    Compact,
    Minimal,
}

impl ForecastView {
    pub(super) fn index(self) -> usize {
        match self {
            ForecastView::Full => 0,
            ForecastView::Compact => 1,
            ForecastView::Minimal => 2,
        }
    }

    pub(super) fn from_index(index: usize) -> ForecastView {
        match index {
            1 => ForecastView::Compact,
            2 => ForecastView::Minimal,
            _ => ForecastView::Full,
        }
    }

    pub(super) fn key(self) -> &'static str {
        FORECAST_VIEWS[self.index()]
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            ForecastView::Full => "Completa",
            ForecastView::Compact => "Compatta",
            ForecastView::Minimal => "Minima",
        }
    }

    pub(super) fn parse(value: &str) -> Option<ForecastView> {
        FORECAST_VIEWS
            .iter()
            .position(|key| *key == value)
            .map(ForecastView::from_index)
    }

    /// Il template originale che mostra questa forma.
    pub(super) fn template_id(self) -> i64 {
        match self {
            ForecastView::Full => 12395,
            ForecastView::Compact => 12417,
            ForecastView::Minimal => 12413,
        }
    }
}

pub(super) fn forecast_days_index(days: u32) -> usize {
    FORECAST_HORIZONS
        .iter()
        .position(|value| *value == days)
        .unwrap_or(0)
}

pub(super) fn forecast_days_at(index: usize) -> u32 {
    FORECAST_HORIZONS[index.min(FORECAST_HORIZONS.len() - 1)]
}
/// Messaggio con cui il thread del download restituisce il lotto alla finestra.
const WM_QUOTES: u32 = 0x8000 + 1;
/// Messaggio con cui il thread della ricerca titoli restituisce i risultati.
const WM_SECURITY_SEARCH: u32 = 0x8000 + 2;

// ------------------------------------------------------------------ stato

#[derive(Clone)]
struct CatRow {
    id: i64,
    label: String,
    group: Option<u32>,
    depth: usize,
    parent: String,
    /// Totale delle operazioni dell'anno per la categoria (vuoto sui rami).
    amount: String,
    /// Vero quando la riga ha sottocategorie: mostra il segno + / −.
    expandable: bool,
    expanded: bool,
}

/// Stato del pannello d'inserimento del registro. I campi sono stringhe vere,
/// non didascalie: la tastiera le modifica e `entry_save` le scrive
/// nell'archivio. L'IVA è quella della categoria, calcolata o scritta a mano.
#[derive(Clone)]
struct RegisterEntry {
    kind: usize,
    number: String,
    date: String,
    amount: String,
    payee: String,
    category: String,
    memo: String,
    vat: String,
    /// L'IVA nel campo è quella calcolata dal lordo, non scritta a mano.
    vat_auto: bool,
    destination: String,
    focus: Option<usize>,
    replace: bool,
}

impl RegisterEntry {
    fn new() -> Self {
        RegisterEntry {
            kind: 0,
            number: String::new(),
            date: date_it(chrono::Local::now().date_naive()),
            amount: String::new(),
            payee: String::new(),
            category: String::new(),
            memo: String::new(),
            vat: String::new(),
            vat_auto: false,
            destination: String::new(),
            focus: None,
            replace: true,
        }
    }

    fn value(&self, index: usize) -> &str {
        match index {
            0 => &self.number,
            1 => &self.date,
            2 => &self.amount,
            3 => &self.payee,
            4 => &self.category,
            5 => &self.memo,
            6 if self.kind == 2 => &self.destination,
            6 => &self.vat,
            _ => &self.destination,
        }
    }

    fn value_mut(&mut self, index: usize) -> Option<&mut String> {
        match index {
            0 => Some(&mut self.number),
            1 => Some(&mut self.date),
            2 => Some(&mut self.amount),
            3 => Some(&mut self.payee),
            4 => Some(&mut self.category),
            5 => Some(&mut self.memo),
            6 if self.kind == 2 => Some(&mut self.destination),
            6 => Some(&mut self.vat),
            _ => None,
        }
    }
}

#[derive(Clone)]
struct InvLine {
    id: i64,
    number: String,
    kind: String,
    date: String,
    party: String,
    taxable: String,
    vat: String,
    total: String,
    state: &'static str,
}

/// Modifica del prestito calcolata ma non ancora scritta: il riepilogo 12346
/// la mostra, Invio la applica e Esc la butta via. `rate` è `None` quando il
/// dialogo 12347 ha calcolato solo l'importo senza cambiare il tasso.
#[derive(Clone, Debug)]
pub(super) struct LoanPending {
    pub rate: Option<f64>,
    pub extra_payment: Money,
    pub plan: Vec<AmortRow>,
}

pub struct Shell {
    app: MoneyApp,
    page: Page,
    account: Option<i64>,
    register: Vec<TransactionView>,
    transactions: Vec<TransactionView>,
    categories: Vec<Category>,
    scheduled: Vec<Scheduled>,
    invoices: Vec<Invoice>,
    parties: Vec<Party>,
    holdings: Vec<HoldingView>,
    securities: Vec<Security>,
    cat_totals: Vec<CategoryTotal>,
    /// Anno su cui la pagina Categorie calcola i totali.
    report_year: i32,
    /// Selettore e rendiconto aperto dell'area Rendiconti.
    reports: rendiconti::State,
    loan_account: Option<i64>,
    loan_terms: Option<LoanTerms>,
    loan_plan: Vec<AmortRow>,
    /// Prestito scelto nella finestra originale di modifica: resta lo stesso
    /// anche se nel frattempo cambia l'ordine degli altri conti.
    loan_modify_account: Option<i64>,
    /// Modifica in attesa di conferma nel riepilogo 12346: tasso nuovo (se
    /// il flusso lo cambia), rata straordinaria e piano futuro calcolato.
    loan_pending: Option<LoanPending>,
    budget_month: String,
    /// Mese su cui si apre la pagina Budget (quello con i dati).
    budget_home_month: String,
    invoice_tab: usize,
    /// Pannello Guida in linea aperto, figlio della finestra principale.
    help: Option<help_pane::Pane>,
    search_focus: bool,
    tx_filter: String,
    tx_account: Option<i64>,
    cat_selected: i64,
    /// Colonna e verso dell'ordinamento della pagina Categorie.
    category_sort: (usize, bool),
    /// Colonna e verso dell'ordinamento della tabella Budget.
    budget_sort: (usize, bool),
    scroll: i32,
    client: Rect,
    hits: Hits,
    fonts: Fonts,
    hover: Option<Act>,
    history: Vec<Page>,
    history_pos: usize,
    status: String,
    /// Modulo aperto sopra la pagina (nil quando si lavora sulla pagina).
    form: Option<Form>,
    /// Righe del foglio da mostrare nel prossimo modulo (anteprima o rapportino).
    sheet: Vec<String>,
    /// Archivio `.mny` protetto in attesa della password d'apertura.
    pending_mny: Option<PathBuf>,
    schedule_filter: usize,
    schedule_selected: usize,
    tx_selected: usize,
    /// Identificativo della riga scelta: resta lo stesso dopo un ordinamento.
    tx_selected_id: Option<i64>,
    tx_sort: (usize, bool),
    invoice_selected: i64,
    /// Riga scelta nel registro.
    register_selected: usize,
    /// Identificativo della riga scelta: resta lo stesso dopo un ordinamento.
    register_selected_id: Option<i64>,
    /// Colonna e verso dell'ordinamento del registro.
    register_sort: (usize, bool),
    /// Pannello d'inserimento del registro: valori e campo attivo.
    register_entry: RegisterEntry,
    /// Pannello di inserimento del registro aperto.
    show_entry: bool,
    /// Gruppi di conti chiusi nella pagina Conti.
    collapsed_accounts: Vec<usize>,
    /// Finestra originale aperta dal catalogo dei template.
    template: Option<template::TemplateDialog>,
    /// Wizard «Nuovo titolo» aperto sui template originali.
    security: Option<security::SecurityWizard>,
    /// Pagina dell'area Investimenti a video.
    invest_tab: InvestTab,
    /// Conti del portafoglio chiusi dall'utente (la casella ⊟ / ⊞).
    invest_collapsed: Vec<i64>,
    /// Conto evidenziato nel portafoglio.
    invest_selected: Option<i64>,
    /// Conto e titolo scelti nel dialogo originale «Cambia quote» (25615).
    portfolio_share_account: Option<i64>,
    portfolio_share_security: Option<i64>,
    /// Conto e titolo scelti nei dialoghi «Seleziona investimento» (18437) e
    /// «Elimina investimento» (25608).
    portfolio_delete_account: Option<i64>,
    portfolio_delete_security: Option<i64>,
    /// Dopo «Nuovo conto...» in Conti del portafoglio, riapre la finestra
    /// 25604 quando il modulo ha salvato il conto investimenti.
    portfolio_accounts_reopen: bool,
    /// Identificativo del conto per ogni riga del dialogo 25604: se il conto
    /// sparisce mentre la finestra è aperta, la riga non colpisce un altro.
    portfolio_accounts_ids: Vec<i64>,
    /// Categorie chiuse dall'utente: le altre mostrano i figli.
    collapsed: Vec<i64>,
    /// Operazione copiata con Modifica > Copia, pronta per Incolla.
    clip: Option<crate::model::Transaction>,
    /// Ultima operazione eliminata: Modifica > Annulla la rimette nell'archivio.
    last_deleted: Option<crate::model::Transaction>,
    /// Tela su cui si disegna la colonna laterale prima di copiarla alla
    /// finestra.
    sidebar_back: Option<Back>,
    /// Tela su cui si disegnano le pagine che l'originale disegnava fuori
    /// schermo (portafoglio e rendiconti aperti), prima di copiarle alla
    /// finestra. Si tiene da un disegno all'altro: rifarla a ogni `WM_PAINT`
    /// vorrebbe dire allocare quattro megabyte per un clic.
    body_back: Option<Back>,
    /// Menu a discesa «Altro» aperto.
    altro_menu: bool,
    /// Ragione sociale dell'archivio (titolo della pagina Fatturazione).
    company: String,
    /// Finestra, per far tornare il download dal thread con `PostMessageW`.
    hwnd: isize,
    /// Un aggiornamento quotazioni è in volo: non se ne avvia un secondo.
    quotes_pending: bool,
    /// Convertitore valute di Strumenti: i campi sono veri, non dipinti.
    converter_amount: String,
    converter_from: usize,
    converter_to: usize,
    converter_rate: String,
    /// Campo del convertitore in primo piano (0 importo, 1 da, 2 a, 3 tasso).
    converter_focus: Option<usize>,
    /// Al primo carattere il campo si svuota, come nei moduli.
    converter_replace: bool,
    /// Ordinamento dell'elenco conti scelto dalla barra laterale.
    account_sort: usize,
    /// Sottomenu «Ordina elenco conti per» aperto.
    account_sort_menu: bool,
    /// Orizzonte scelto per «Prevedi saldo conto».
    forecast_days: u32,
    /// Vista scelta per i dettagli della previsione.
    forecast_view: ForecastView,
    /// Pagina Ricerca titoli: testo, stato e risultati Yahoo.
    security_query: String,
    security_focus: bool,
    security_results: Vec<quotes::SearchHit>,
    security_status: String,
    security_pending: bool,
    /// Catalogo prodotti/servizi e piani finanziari, letti dalle impostazioni.
    products: Vec<products::Product>,
    plans: Vec<planning::Plan>,
    /// Aggiornamento avviato dal timer: niente messaggi se la rete è assente.
    /// Archivio com'era all'apertura (`*.prima.db`): «Annulla modifiche»
    /// alla chiusura lo rimette al posto di quello vivo.
    session_snapshot: Option<PathBuf>,
}

impl Shell {
    fn new(app: MoneyApp) -> Self {
        let account = app.accounts.first().map(|a| a.id);
        // Il guscio si apre sul periodo in cui l'archivio ha davvero numeri:
        // un archivio che finisce nel 2000 mostrerebbe solo zeri nel mese e
        // nell'anno correnti.
        let data_month = app
            .db
            .latest_categorized_month()
            .or_else(|| app.db.latest_transaction_month())
            .unwrap_or_else(|| app.month.clone());
        let budget_home_month = data_month.clone();
        let budget_month = data_month;
        let report_year = app
            .db
            .latest_categorized_year()
            .or_else(|| app.db.latest_transaction_year())
            .unwrap_or_else(|| chrono::Datelike::year(&chrono::Local::now()));
        let cat_selected = app
            .categories
            .iter()
            .find(|c| c.parent_id.is_some())
            .map(|c| c.id)
            .unwrap_or(0);
        // Il portafoglio evidenzia il primo conto investimenti finché non se
        // ne sceglie un altro, come fa l'originale all'apertura.
        let invest_selected = app
            .accounts
            .iter()
            .find(|a| a.kind == AccountKind::Investment)
            .map(|a| a.id);
        let account_sort = app
            .db
            .setting("account_sort")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(2);
        let forecast_days = app
            .db
            .setting(FORECAST_SETTING)
            .and_then(|v| v.parse::<u32>().ok())
            .map(|days| FORECAST_HORIZONS[forecast_days_index(days)])
            .unwrap_or(FORECAST_HORIZONS[0]);
        let forecast_view = app
            .db
            .setting(FORECAST_VIEW_SETTING)
            .and_then(|value| ForecastView::parse(&value))
            .or_else(|| {
                app.db
                    .setting(FORECAST_LEGACY_VIEW_SETTING)
                    .map(|value| {
                        if value == "1" {
                            ForecastView::Compact
                        } else {
                            ForecastView::Full
                        }
                    })
            })
            .unwrap_or(ForecastView::Full);
        let mut shell = Shell {
            app,
            page: Page::Home,
            account,
            register: Vec::new(),
            transactions: Vec::new(),
            categories: Vec::new(),
            scheduled: Vec::new(),
            invoices: Vec::new(),
            parties: Vec::new(),
            holdings: Vec::new(),
            securities: Vec::new(),
            cat_totals: Vec::new(),
            report_year,
            reports: rendiconti::State::new(),
            loan_account: None,
            loan_terms: None,
            loan_plan: Vec::new(),
            loan_modify_account: None,
            loan_pending: None,
            budget_month,
            budget_home_month,
            budget_sort: (0, true),
            invoice_tab: 0,
            help: None,
            search_focus: false,
            tx_filter: String::new(),
            tx_account: None,
            cat_selected,
            category_sort: (0, true),
            scroll: 0,
            client: Rect { left: 0, top: 0, right: 1360, bottom: 725 },
            hits: Hits::default(),
            fonts: Fonts::new(),
            hover: None,
            history: vec![Page::Home],
            history_pos: 0,
            status: String::new(),
            form: None,
            security: None,
            sheet: Vec::new(),
            pending_mny: None,
            schedule_filter: 0,
            schedule_selected: 0,
            tx_selected: 0,
            tx_selected_id: None,
            tx_sort: (0, true),
            invoice_selected: 0,
            register_selected: 0,
            register_selected_id: None,
            register_sort: (1, false),
            register_entry: RegisterEntry::new(),
            show_entry: true,
            collapsed_accounts: Vec::new(),
            template: None,
            invest_tab: InvestTab::Area,
            invest_collapsed: Vec::new(),
            invest_selected,
            portfolio_share_account: None,
            portfolio_share_security: None,
            portfolio_delete_account: None,
            portfolio_delete_security: None,
            portfolio_accounts_reopen: false,
            portfolio_accounts_ids: Vec::new(),
            collapsed: Vec::new(),
            clip: None,
            last_deleted: None,
            sidebar_back: None,
            body_back: None,
            altro_menu: false,
            company: String::new(),
            hwnd: 0,
            quotes_pending: false,
            converter_amount: "1.000.000".into(),
            converter_from: 1, // ITL
            converter_to: 0,   // EUR
            converter_rate: "1,08".into(),
            converter_focus: None,
            converter_replace: true,
            account_sort,
            account_sort_menu: false,
            forecast_days,
            forecast_view,
            security_query: String::new(),
            security_focus: false,
            security_results: Vec::new(),
            security_status: String::new(),
            security_pending: false,
            products: Vec::new(),
            plans: Vec::new(),
            session_snapshot: None,
        };
        shell.reload();
        // Archivio protetto: prima di mostrare i dati si chiede la password,
        // come la finestra d'apertura dell'originale.
        if shell.app.locked {
            shell.open_form(FormKind::Unlock, 0);
        }
        shell
    }

    /// Ricarica i dati che le pagine mostrano. Una sola lettura per pagina,
    /// così il disegno non interroga il database per ogni riga.
    fn reload(&mut self) {
        self.company = self.app.db.setting("societa").unwrap_or_default();
        self.categories = self.app.categories.clone();
        self.holdings = self.app.holdings.clone();
        self.securities = self.app.securities.clone();
        self.invoices = self.app.invoices.clone();
        self.parties = self.app.parties.clone();
        self.products = products::parse(&self.app.db.setting(products::SETTING_KEY).unwrap_or_default());
        self.plans = planning::parse(&self.app.db.setting(planning::SETTING_KEY).unwrap_or_default());
        self.scheduled = self.app.db.scheduled().unwrap_or_default();
        let filter = TxFilter { text: self.tx_filter.clone(), account_id: self.tx_account, ..Default::default() };
        self.transactions = self.app.db.transactions(&filter).unwrap_or_default();
        self.sort_transactions();
        // L'anno dei totali della pagina Categorie: quello degli ultimi dati,
        // non necessariamente l'anno di calendario.
        let from = NaiveDate::from_ymd_opt(self.report_year, 1, 1)
            .unwrap_or_else(|| chrono::Local::now().date_naive());
        let to = NaiveDate::from_ymd_opt(self.report_year, 12, 31)
            .unwrap_or_else(|| chrono::Local::now().date_naive());
        self.cat_totals = self.app.db.category_totals(from, to).unwrap_or_default();
        self.load_loan();
    }

    fn load_loan(&mut self) {
        // Il prestito scelto resta lo stesso finché esiste; solo all'ingresso,
        // o se è sparito, si ripiega sul primo conto prestito. Un piano
        // mancante non significa che il prestito non esista: le condizioni
        // restano la fonte per calcolare il piano da mostrare.
        let selected = self
            .loan_account
            .filter(|id| {
                self.app
                    .accounts
                    .iter()
                    .any(|a| a.id == *id && a.kind == AccountKind::Loan)
            })
            .or_else(|| {
                self.app
                    .accounts
                    .iter()
                    .find(|a| a.kind == AccountKind::Loan)
                    .map(|a| a.id)
            });
        self.loan_account = selected;

        let Some(account_id) = selected else {
            // Nessun conto prestito: l'esempio serve solo alla pagina vuota.
            self.loan_terms = None;
            let params = LoanParams::new(Money::from_units(12_000_000), 6.5, 120);
            self.loan_plan = loans::schedule(&params);
            return;
        };

        self.loan_terms = self.app.db.loan_terms(account_id).ok().flatten();
        self.loan_plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        if self.loan_plan.is_empty() {
            if let Some(terms) = self.loan_terms.clone() {
                let mut params = LoanParams::new(terms.principal, terms.annual_rate, terms.months.max(1));
                params.method = loans::LoanMethod::parse(&terms.method);
                params.start = terms.start;
                params.extra_payment = terms.extra_payment;
                params.other_expenses = terms.other_expenses;
                self.loan_plan = loans::schedule(&params);
            }
        }
    }

    fn load_register(&mut self) {
        let Some(id) = self.account else {
            self.register.clear();
            self.register_selected_id = None;
            return;
        };
        let wanted = self.register_selected_id;
        let filter = TxFilter { account_id: Some(id), ..Default::default() };
        // L'archivio restituisce le operazioni dalla più recente: il registro
        // le mostra in ordine di data crescente, con l'ultima in fondo.
        self.register = self.app.db.transactions(&filter).unwrap_or_default();
        self.register.reverse();
        self.sort_register();
        if wanted.is_none() || self.register_selected_id != wanted {
            if !self.register.is_empty() {
                self.register_selected = self.register.len() - 1;
                self.register_selected_id = self.register.last().map(|row| row.tx.id);
            } else {
                self.register_selected = 0;
                self.register_selected_id = None;
            }
        }
        // Money apre il registro sull'ultima pagina, con le operazioni più
        // recenti in basso: stessa posizione, non l'inizio del 1999.
        self.scroll = self.max_scroll();
    }

    /// Ordina il registro per la colonna scelta, come le intestazioni
    /// cliccabili dell'originale.
    fn sort_register(&mut self) {
        let selected = self.register_selected_id;
        let (column, ascending) = self.register_sort;
        self.register.sort_by(|a, b| {
            let order = match column {
                0 => a.tx.number.cmp(&b.tx.number).then(a.tx.id.cmp(&b.tx.id)),
                2 => a.tx.payee.cmp(&b.tx.payee),
                3 => a.tx.cleared.cmp(&b.tx.cleared),
                4 => a.tx.amount.0.cmp(&b.tx.amount.0),
                5 => a.tx.amount.0.max(0).cmp(&b.tx.amount.0.max(0)),
                6 => a.running_balance.0.cmp(&b.running_balance.0),
                _ => a.tx.date.cmp(&b.tx.date).then(a.tx.id.cmp(&b.tx.id)),
            };
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
        if let Some(id) = selected {
            if let Some(position) = self.register.iter().position(|row| row.tx.id == id) {
                self.register_selected = position;
                self.register_selected_id = Some(id);
                return;
            }
        }
        if self.register_selected >= self.register.len() {
            self.register_selected = self.register.len().saturating_sub(1);
        }
        self.register_selected_id = self.register.get(self.register_selected).map(|row| row.tx.id);
    }

    fn navigate(&mut self, page: Page) {
        if self.page == page {
            return;
        }
        self.history.truncate(self.history_pos + 1);
        self.history.push(page);
        self.history_pos = self.history.len() - 1;
        self.switch_to(page);
    }

    fn switch_to(&mut self, page: Page) {
        self.page = page;
        self.scroll = 0;
        self.hits.clear();
        // Entrare nell'area Investimenti riapre la pagina d'ingresso; il
        // portafoglio ha la sua sotto-linguetta già scelta.
        match page {
            Page::Investments => self.invest_tab = InvestTab::Area,
            Page::Portfolio => self.invest_tab = InvestTab::Portfolio,
            _ => {}
        }
        if page == Page::Register {
            self.load_register();
        }
        if page == Page::Accounts || page == Page::Home {
            self.app.reload();
            self.categories = self.app.categories.clone();
            self.holdings = self.app.holdings.clone();
        }
        if page == Page::Categories {
            self.categories = self.app.categories.clone();
        }
        if page == Page::Budget {
            self.budget_month = self.budget_home_month.clone();
        }
        if page == Page::Scheduled {
            self.scheduled = self.app.db.scheduled().unwrap_or_default();
        }
        if page == Page::Transactions {
            self.reload_transactions();
        }
        if page == Page::Invoices {
            self.invoices = self.app.db.invoices().unwrap_or_default();
            self.parties = self.app.db.parties().unwrap_or_default();
        }
        if page != Page::Investments && page != Page::Portfolio {
            self.security_focus = false;
            self.search_focus = false;
        }
        if page == Page::Reports {
            self.reports.open = None;
        }
        if page == Page::Loans {
            self.load_loan();
        }
        self.follow_help();
    }

    fn reload_transactions(&mut self) {
        let filter = TxFilter {
            text: self.tx_filter.clone(),
            account_id: self.tx_account,
            ..Default::default()
        };
        self.transactions = self.app.db.transactions(&filter).unwrap_or_default();
        self.sort_transactions();
        if self.tx_selected >= self.transactions.len() {
            self.tx_selected = 0;
        }
        self.tx_selected_id = self.transactions.get(self.tx_selected).map(|row| row.tx.id);
    }

    /// Ordina l'elenco per la colonna scelta, come le intestazioni cliccabili
    /// dell'originale. Il registro resta invece in ordine di data crescente.
    fn sort_transactions(&mut self) {
        let selected = self.tx_selected_id;
        let (column, ascending) = self.tx_sort;
        self.transactions.sort_by(|a, b| {
            let order = match column {
                1 => a.account_name.cmp(&b.account_name),
                2 => a.tx.payee.cmp(&b.tx.payee),
                3 => a.category_name.cmp(&b.category_name),
                4 => a.tx.amount.0.cmp(&b.tx.amount.0),
                _ => a.tx.date.cmp(&b.tx.date).then(a.tx.id.cmp(&b.tx.id)),
            };
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
        if let Some(id) = selected {
            if let Some(position) = self.transactions.iter().position(|row| row.tx.id == id) {
                self.tx_selected = position;
                self.tx_selected_id = Some(id);
                return;
            }
        }
        if self.tx_selected >= self.transactions.len() {
            self.tx_selected = 0;
        }
        self.tx_selected_id = self.transactions.get(self.tx_selected).map(|row| row.tx.id);
    }

    /// Scadenze in ordine di data: indice delle righe e delle azioni.
    fn schedule_list(&self) -> Vec<Scheduled> {
        let mut items = self.scheduled.clone();
        items.sort_by(|a, b| a.due_date.cmp(&b.due_date).then(a.id.cmp(&b.id)));
        items
    }

    fn back(&mut self) {
        if self.history_pos > 0 {
            self.history_pos -= 1;
            let page = self.history[self.history_pos];
            self.switch_to(page);
        }
    }

    fn forward(&mut self) {
        if self.history_pos + 1 < self.history.len() {
            self.history_pos += 1;
            let page = self.history[self.history_pos];
            self.switch_to(page);
        }
    }

    fn open_account(&mut self, id: i64) {
        self.account = Some(id);
        self.navigate(Page::Register);
    }

    /// Registra un trasferimento come coppia di operazioni collegate: il
    /// movimento in uscita dal conto di partenza e quello in entrata sul conto
    /// di destinazione. Il saldo dei due conti resta così coerente anche dopo
    /// un riavvio, senza correzioni a video.
    pub(super) fn save_transfer(
        &mut self,
        source: i64,
        destination: i64,
        date: NaiveDate,
        amount: Money,
        payee: &str,
        number: &str,
        memo: &str,
    ) -> Result<i64, String> {
        if source == destination {
            return Err("Il conto di destinazione deve essere diverso da quello di partenza.".into());
        }
        let amount = amount.abs();
        if amount.is_zero() {
            return Err("L'importo del trasferimento non può essere zero.".into());
        }
        let source_name = self.app.account_name(source);
        let destination_name = self.app.account_name(destination);
        let mut incoming = Transaction::new(destination, date, amount);
        incoming.payee = if payee.trim().is_empty() {
            source_name.clone()
        } else {
            payee.trim().to_string()
        };
        incoming.number = number.trim().to_string();
        incoming.memo = memo.trim().to_string();
        incoming.transfer_account_id = Some(source);
        self.app
            .db
            .save_transaction(&mut incoming)
            .map_err(|e| format!("Trasferimento non salvato: {e}"))?;

        let mut outgoing = Transaction::new(source, date, -amount);
        outgoing.payee = if payee.trim().is_empty() {
            destination_name
        } else {
            payee.trim().to_string()
        };
        outgoing.number = number.trim().to_string();
        outgoing.memo = memo.trim().to_string();
        outgoing.transfer_account_id = Some(incoming.id);
        self.app
            .db
            .save_transaction(&mut outgoing)
            .map_err(|e| format!("Trasferimento non salvato: {e}"))?;
        incoming.transfer_account_id = Some(outgoing.id);
        let _ = self.app.db.save_transaction(&mut incoming);
        Ok(outgoing.id)
    }

    fn max_scroll(&self) -> i32 {
        let visible = (self.client.bottom - CONTENT_TOP - 30).max(0);
        let total = match self.page {
            Page::Register => ((self.register.len() as i32) * ROW_HEIGHT - (476 - REGISTER_TOP)).max(0),
            Page::Transactions => self.transactions.len() as i32 * 16 - visible,
            Page::Categories => self.category_rows().len() as i32 * 16 - visible,
            Page::Portfolio => {
                self.holdings.len() as i32 * 18 + self.securities.len() as i32 * 16 + 110 - visible
            }
            Page::Investments => {
                self.holdings.len() as i32 * 18
                    + self.app.invest_book.gains.len() as i32 * 18
                    + self.app.db.investment_transactions(None).map(|v| v.len()).unwrap_or(0) as i32 * 18
                    + 260
                    - visible
            }
            Page::Loans => self.loan_plan.len() as i32 * 16 + 300 - visible,
            Page::Reports => rendiconti::max_scroll(self),
            Page::Scheduled => pagamenti::max_scroll(self),
            Page::Invoices => {
                let rows = match self.invoice_tab {
                    0 => self.invoices.len(),
                    1 => self.parties.len(),
                    3 => self.products.len(),
                    _ => 12,
                };
                rows as i32 * 18 + 160 - visible
            }
            _ => 0,
        };
        total.max(0)
    }

    fn hit(&self, x: i32, y: i32) -> Option<Act> {
        self.hits.at(x, y)
    }
}
