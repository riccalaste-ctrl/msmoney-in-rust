//! commands — cosa fanno i comandi del guscio.
//!
//! `Shell::activate` è l'unico punto in cui un `Act` diventa un effetto: le
//! pagine e la finestra dichiarano solo l'intenzione. La tabella degli id di
//! menu vive qui accanto, così un comando nuovo ha un posto ovvio.

use super::*;
use super::quotes_ui::open_external;
use std::path::Path;

/// Id dei comandi del catalogo delle finestre originali. Stanno sopra i
/// comandi storici, così `menu_action` può ricondurli al template giusto.
pub(super) const TEMPLATE_MENU_BASE: usize = 5000;

// ------------------------------------------------------------------ atti
// Ogni intenzione di pagina è un `Act`; `activate` qui sotto è
// l'unico punto che la trasforma in un effetto.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Act {
    Go(Page),
    /// Panoramica: 0 Base, 1 Completa, 2 Personalizzata.
    ViewMode(usize),
    Back,
    Forward,
    Account(i64),
    OpenAccount(i64),
    /// Apre il conto della riga scelta in «Tutte le operazioni»; senza riga
    /// lascia un messaggio invece di aprire un conto inesistente.
    TxOpenAccount,
    /// Chiude o riapre un gruppo dell'elenco conti.
    AccountGroup(usize),
    Scroll(isize),
    Category(i64),
    /// Ordina l'albero delle categorie per nome, totale o raggruppamento.
    CategorySort(usize),
    BudgetMonth(i32),
    /// Ordina la tabella del budget per una delle sue colonne.
    BudgetSort(usize),
    /// Gruppo scelto nella barra laterale dei rendiconti.
    ReportGroup(usize),
    /// Voce scelta nell'elenco del gruppo a video.
    ReportSelect(usize),
    /// Vista del rendiconto: 0 pagina, 1 barre, 2 linee, 3 torta.
    ReportView(usize),
    /// Filtro del rendiconto: tutte, solo spese, solo entrate.
    ReportFilter,
    /// Casella dei conti del gruppo «Investimenti».
    ReportAccount,
    /// Il terzo pulsante dei preferiti.
    ReportDelete,
    /// Apre il rendiconto scelto; `ReportBack` torna al selettore.
    ReportOpen,
    ReportBack,
    /// Passa all'intervallo successivo del rendiconto scelto.
    ReportRange,
    ReportReset,
    InvoiceTab(usize),
    /// Apre la Guida in linea sull'argomento della pagina a video.
    Help,
    /// Chiude il pannello della Guida in linea.
    HelpClose,
    FocusSearch,
    AccountFilter,
    ClearFilters,
    Currency,
    /// Convertitore valute: sceglie il campo, cambia valuta o inverte i lati.
    ConverterFocus(usize),
    ConverterCycle(usize, i32),
    ConverterSwap,
    /// Ordina l'elenco conti per nome, saldo o tipo.
    AccountSort,
    /// Mostra la previsione del saldo a trenta giorni.
    Forecast,
    ExportCsv,
    Backup,
    About,
    // Azioni delle pagine: ogni voce apre un modulo o scrive nell'archivio.
    AccountNew,
    ScheduleNew,
    SchedulePay(usize),
    ScheduleEdit(usize),
    ScheduleSkip(usize),
    ScheduleOk,
    ScheduleSelect(usize),
    ScheduleFilter(i32),
    TxNew,
    /// Linguetta del registro: 0 Preleva, 1 Deposito, 2 Trasferimento.
    RegisterTab(usize),
    /// L'elenco delle operazioni frequenti apre il modulo di prelievo.
    FrequentWithdraw,
    /// Campo del pannello d'inserimento del registro.
    EntryFocus(usize),
    /// Scrive nell'archivio i valori del pannello d'inserimento.
    EntrySave,
    /// Modifica l'operazione scelta nell'elenco.
    TxEdit(usize),
    TxSelect(usize),
    TxDelete(usize),
    TxCopy,
    TxCut,
    TxPaste,
    Undo,
    TxSort(usize),
    CategoryNew,
    CategoryEdit,
    CategoryDelete,
    CategoryGo,
    CategoryToggle(i64),
    BudgetEdit(i64),
    PriceEdit(i64),
    SecurityNew,
    TradeNew,
    /// Apre la posizione titolo scelta (`holdings`); zero per una nuova.
    HoldingEdit(i64),
    /// Imposta termini sul prestito già scelto.
    LoanEdit,
    /// Ricalcola il piano rate dalle condizioni già salvate.
    LoanCalc,
    /// Crea un conto prestito nuovo con il suo piano rate.
    LoanNew,
    /// Rettifica rata (0), interessi (1) o saldo (2) del piano.
    LoanAdjust(usize),
    /// Imposta titolo, righe e percentuali del rendiconto; salva il preset.
    ReportSetup,
    /// Rinomina il titolo del rendiconto corrente.
    ReportRename,
    /// Colonne e raggruppamento della pagina Portafoglio.
    PortfolioView,
    InvoiceNew,
    PartyNew,
    /// Frazionamento dell'operazione scelta nell'elenco.
    Split,
    /// Imposta assegni / Stampa assegni.
    ChequeSetup,
    PrintCheques,
    /// Imposta grafici e rendiconti, e imposta stampante: un solo modulo,
    /// perché le impostazioni sono le stesse (formato, margine, modello).
    PrinterSetup,
    /// Personalizza i Consigli di Money.
    Advice,
    /// File > Nuovo file: archivio vuoto.
    NewFile,
    /// File > Password: imposta, cambia o toglie la protezione dell'archivio.
    Password,
    InvoiceSelect(i64),
    InvoicePay(i64),
    InvoiceDelete(i64),
    /// Riga scelta nel registro.
    RegisterSelect(usize),
    /// Ordina il registro per colonna.
    RegisterSort(usize),
    /// Mostra o nasconde il pannello di inserimento del registro.
    ToggleEntry,
    /// Apre una finestra del catalogo originale.
    TemplateOpen(i64),
    /// Chiude la finestra originale.
    TemplateClose,
    /// Preme un pulsante della finestra originale.
    TemplateButton(usize),
    /// Porta il fuoco o cambia una casella della finestra originale.
    TemplateControl(usize),
    /// Apre o chiude il menu a discesa della linguetta «Altro».
    AltroMenu,
    /// Voce in linea che il servizio non offre più: messaggio classico.
    OnlineMissing(&'static str),
    /// Chiede al servizio di quotazioni i prezzi dei titoli in portafoglio.
    UpdateQuotes,
    /// Apre il modulo di riconciliazione del conto aperto.
    Reconcile,
    /// Apre il modulo del budget automatico sulla pagina Budget.
    AutoBudget,
    /// Dettagli della società (ragione sociale della pagina Fatturazione).
    CompanyDetails,
    /// Sotto-linguetta dell'area Investimenti (0 Portafoglio, 1 Conti, 2 Ricerca).
    InvestTab(usize),
    /// Apre «Verifica portafoglio», la pagina distinta dal Portafoglio.
    PortfolioAnalysis,
    /// Pagina Ricerca titoli: campo, avvio, risultato e ricerca sul Web.
    SecuritySearchFocus,
    SecuritySearch,
    SecurityResult(usize),
    SecuritySearchWeb,
    /// Ripristina un backup, archivia le operazioni o esporta il fiscale.
    RestoreBackup,
    Archive,
    ExportTax,
    /// Sceglie i conti preferiti della schermata principale.
    FavoriteChoose,
    /// Servizio in linea chiuso: spiega perché, invece di un clic muto.
    OnlineService(&'static str),
    /// Argomento locale della Guida (non un URL esterno).
    HelpTopic(&'static str),
    /// Catalogo prodotti e servizi.
    ProductNew,
    ProductEdit(i64),
    ProductDelete(i64),
    /// Piani finanziari della pagina Pianificazione.
    PlanNew,
    PlanEdit(i64),
    PlanDelete(i64),
    /// Apre o chiude un conto nel portafoglio.
    InvestGroup(i64),
    PrintPage,
    ResetSeed,
    OpenArchive,
    ImportQif,
    ExportQif,
    Options,
    Calculator,
    Find,
    Favorites,
    FormFocus(usize),
    FormCycle(usize, i32),
    FormOk,
    FormCancel,
}

/// Cosa fa davvero un `Act` quando viene eseguito. L'audit dei clic usa questa
/// classificazione per distinguere un comando da una riga di stato o da un
/// comando dichiarato spento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Navigate,
    OpenForm,
    Mutate,
    Message,
    /// Il controllo è deliberatamente spento: l'audit lo segnala, perché un
    /// rettangolo cliccabile che non fa nulla è peggio di nessun rettangolo.
    #[allow(dead_code)]
    Disabled,
}

impl Act {
    /// Etichetta leggibile del comando: finisce nel registro dei clic e nel
    /// rapporto dell'audit.
    pub(super) fn label(self) -> &'static str {
        match self {
            Act::Go(page) => {
                if page.title().is_empty() {
                    "Pagina"
                } else {
                    page.title()
                }
            }
            Act::ViewMode(_) => "Vista della Panoramica",
            Act::Back => "Indietro",
            Act::Forward => "Avanti",
            Act::Account(_) => "Conto",
            Act::OpenAccount(_) => "Apri conto",
            Act::TxOpenAccount => "Apri conto dell'operazione",
            Act::AccountGroup(_) => "Gruppo di conti",
            Act::Scroll(_) => "Scorri",
            Act::Category(_) => "Categoria",
            Act::CategorySort(_) => "Ordina categorie",
            Act::BudgetMonth(_) => "Mese del budget",
            Act::BudgetSort(_) => "Ordina budget",
            Act::ReportGroup(_) => "Gruppo di rendiconti",
            Act::ReportSelect(_) => "Voce di rendiconto",
            Act::ReportView(_) => "Vista del rendiconto",
            Act::ReportFilter => "Filtro del rendiconto",
            Act::ReportAccount => "Conto del rendiconto",
            Act::ReportDelete => "Elimina rendiconto preferito",
            Act::ReportOpen => "Apri rendiconto",
            Act::ReportBack => "Torna ai rendiconti",
            Act::ReportRange => "Intervallo del rendiconto",
            Act::ReportReset => "Reimposta rendiconto",
            Act::InvoiceTab(_) => "Scheda fatture",
            Act::Help => "Guida in linea",
            Act::HelpClose => "Chiudi la guida",
            Act::FocusSearch => "Campo di ricerca",
            Act::AccountFilter => "Filtro conto",
            Act::ClearFilters => "Azzera filtri",
            Act::Currency => "Valuta di visualizzazione",
            Act::ConverterFocus(0) => "Importo del convertitore",
            Act::ConverterFocus(1) => "Valuta di partenza",
            Act::ConverterFocus(2) => "Valuta di arrivo",
            Act::ConverterFocus(_) => "Tasso del convertitore",
            Act::ConverterCycle(_, _) => "Valuta del convertitore",
            Act::ConverterSwap => "Inverti le valute",
            Act::AccountSort => "Ordina elenco conti per",
            Act::Forecast => "Prevedi saldo conto",
            Act::ExportCsv => "Esporta CSV",
            Act::Backup => "Backup",
            Act::About => "Informazioni su Money",
            Act::AccountNew => "Nuovo conto",
            Act::ScheduleNew => "Nuova scadenza",
            Act::SchedulePay(_) => "Registra pagamento",
            Act::ScheduleEdit(_) => "Modifica scadenza",
            Act::ScheduleSkip(_) => "Ignora operazione",
            Act::ScheduleOk => "OK scadenze",
            Act::ScheduleSelect(_) => "Scadenza",
            Act::ScheduleFilter(_) => "Filtro scadenze",
            Act::TxNew => "Nuova operazione",
            Act::RegisterTab(0) => "Preleva",
            Act::RegisterTab(1) => "Deposito",
            Act::RegisterTab(_) => "Trasferimento",
            Act::FrequentWithdraw => "Preleva frequenti",
            Act::EntryFocus(_) => "Campo del pannello",
            Act::EntrySave => "Registra operazione",
            Act::TxEdit(_) => "Modifica operazione",
            Act::TxSelect(_) => "Operazione",
            Act::TxDelete(_) => "Elimina operazione",
            Act::TxCopy => "Copia operazione",
            Act::TxCut => "Taglia operazione",
            Act::TxPaste => "Incolla operazione",
            Act::Undo => "Annulla",
            Act::TxSort(_) => "Ordina operazioni",
            Act::CategoryNew => "Nuova categoria",
            Act::CategoryEdit => "Modifica categoria",
            Act::CategoryDelete => "Elimina categoria",
            Act::CategoryGo => "Vai alla categoria",
            Act::CategoryToggle(_) => "Apri o chiudi categoria",
            Act::BudgetEdit(_) => "Modifica budget",
            Act::PriceEdit(_) => "Modifica prezzo",
            Act::SecurityNew => "Nuovo titolo",
            Act::TradeNew => "Nuovo movimento titolo",
            Act::HoldingEdit(_) => "Posizione titolo",
            Act::LoanEdit => "Condizioni del prestito",
            Act::LoanCalc => "Calcola piano",
            Act::LoanNew => "Nuovo prestito",
            Act::LoanAdjust(_) => "Rettifica prestito",
            Act::ReportSetup => "Imposta rendiconto",
            Act::ReportRename => "Rinomina rendiconto",
            Act::PortfolioView => "Colonne e raggruppamento",
            Act::InvoiceNew => "Nuova fattura",
            Act::PartyNew => "Nuovo soggetto",
            Act::Split => "Fraziona operazione",
            Act::ChequeSetup => "Imposta assegni",
            Act::PrintCheques => "Stampa assegni",
            Act::PrinterSetup => "Imposta stampante",
            Act::Advice => "Consigli di Money",
            Act::NewFile => "Nuovo file",
            Act::Password => "Password",
            Act::InvoiceSelect(_) => "Fattura",
            Act::InvoicePay(_) => "Stato fattura",
            Act::InvoiceDelete(_) => "Elimina fattura",
            Act::AltroMenu => "Menu Altro",
            Act::OnlineMissing(_) => "Servizio in linea chiuso",
            Act::UpdateQuotes => "Aggiorna quotazioni",
            Act::Reconcile => "Riconcilia conto",
            Act::AutoBudget => "Budget automatico",
            Act::CompanyDetails => "Dettagli società",
            Act::InvestTab(_) => "Scheda investimenti",
            Act::PortfolioAnalysis => "Verifica portafoglio",
            Act::SecuritySearchFocus => "Campo ricerca titoli",
            Act::SecuritySearch => "Cerca titoli",
            Act::SecurityResult(_) => "Risultato ricerca titoli",
            Act::SecuritySearchWeb => "Cerca sul Web",
            Act::RestoreBackup => "Ripristina backup",
            Act::Archive => "Archivia operazioni",
            Act::ExportTax => "Esporta rendiconto fiscale",
            Act::FavoriteChoose => "Scegli conti preferiti",
            Act::OnlineService(_) => "Servizio in linea",
            Act::HelpTopic(_) => "Argomento della guida",
            Act::ProductNew => "Nuovo prodotto",
            Act::ProductEdit(_) => "Modifica prodotto",
            Act::ProductDelete(_) => "Elimina prodotto",
            Act::PlanNew => "Nuovo piano finanziario",
            Act::PlanEdit(_) => "Modifica piano finanziario",
            Act::PlanDelete(_) => "Elimina piano finanziario",
            Act::InvestGroup(_) => "Gruppo portafoglio",
            Act::PrintPage => "Stampa pagina",
            Act::ResetSeed => "Ripristina dati originali",
            Act::OpenArchive => "Apri archivio",
            Act::ImportQif => "Importa QIF",
            Act::ExportQif => "Esporta QIF",
            Act::Options => "Opzioni",
            Act::Calculator => "Calcolatrice",
            Act::Find => "Trova e sostituisci",
            Act::Favorites => "Preferiti",
            Act::FormFocus(_) => "Campo del modulo",
            Act::FormCycle(_, _) => "Scelta del modulo",
            Act::FormOk => "OK del modulo",
            Act::FormCancel => "Annulla il modulo",
            Act::RegisterSelect(_) => "Riga del registro",
            Act::RegisterSort(_) => "Ordina registro",
            Act::ToggleEntry => "Mostra moduli operazione",
            Act::TemplateOpen(_) => "Apri finestra originale",
            Act::TemplateClose => "Chiudi finestra originale",
            Act::TemplateButton(_) => "Pulsante della finestra originale",
            Act::TemplateControl(_) => "Controllo della finestra originale",
        }
    }

    /// Cosa produce il comando: serve a distinguere un controllo vero da uno
    /// che scrive soltanto un messaggio di stato.
    pub(super) fn outcome(self) -> Outcome {
        match self {
            Act::Go(_)
            | Act::Back
            | Act::Forward
            | Act::OpenAccount(_)
            | Act::ReportGroup(_)
            | Act::ReportSelect(_)
            | Act::ReportView(_)
            | Act::ReportFilter
            | Act::ReportOpen
            | Act::ReportBack
            | Act::ScheduleOk
            | Act::CategoryGo
            | Act::InvoiceTab(_)
            | Act::InvestTab(_)
            | Act::PortfolioAnalysis => Outcome::Navigate,
            Act::AccountNew
            | Act::ScheduleNew
            | Act::SchedulePay(_)
            | Act::ScheduleEdit(_)
            | Act::TxNew
            | Act::RegisterTab(_)
            | Act::FrequentWithdraw
            | Act::TxEdit(_)
            | Act::CategoryNew
            | Act::CategoryEdit
            | Act::BudgetEdit(_)
            | Act::PriceEdit(_)
            | Act::SecurityNew
            | Act::TradeNew
            | Act::HoldingEdit(_)
            | Act::LoanEdit
            | Act::LoanNew
            | Act::LoanAdjust(_)
            | Act::ReportSetup
            | Act::ReportRename
            | Act::PortfolioView
            | Act::InvoiceNew
            | Act::PartyNew
            | Act::Split
            | Act::ChequeSetup
            | Act::PrintCheques
            | Act::PrinterSetup
            | Act::Advice
            | Act::NewFile
            | Act::Password
            | Act::Reconcile
            | Act::AutoBudget
            | Act::CompanyDetails
            | Act::PrintPage
            | Act::FavoriteChoose
            | Act::ProductNew
            | Act::ProductEdit(_)
            | Act::PlanNew
            | Act::PlanEdit(_)
            | Act::Options
            | Act::Calculator
            | Act::Find => Outcome::OpenForm,
            Act::About
            | Act::Forecast
            | Act::OnlineMissing(_)
            | Act::OnlineService(_)
            | Act::HelpTopic(_) => Outcome::Message,
            Act::TemplateOpen(_) => Outcome::OpenForm,
            _ => Outcome::Mutate,
        }
    }

    /// La pagina che il comando deve mostrare. `None` quando il comando non
    /// cambia pagina (modulo, mutazione, messaggio). L'audit usa questa
    /// tabella per verificare la destinazione, non solo l'esistenza del clic.
    pub(super) fn expected_page(self) -> Option<Page> {
        match self {
            Act::Go(page) => Some(page),
            Act::OpenAccount(_) => Some(Page::Register),
            Act::CategoryGo => Some(Page::Transactions),
            Act::ScheduleOk => Some(Page::Home),
            Act::InvoiceTab(_) => Some(Page::Invoices),
            Act::InvestTab(slot) => Some(if slot == 0 {
                Page::Portfolio
            } else {
                Page::Investments
            }),
            Act::PortfolioAnalysis => Some(Page::Portfolio),
            Act::ReportGroup(_)
            | Act::ReportSelect(_)
            | Act::ReportView(_)
            | Act::ReportFilter
            | Act::ReportOpen
            | Act::ReportBack
            | Act::ReportRange
            | Act::ReportReset => Some(Page::Reports),
            _ => None,
        }
    }

    /// Il modulo che il comando deve aprire. `None` per i comandi che non
    /// aprono un modulo: l'audit li classifica con `outcome`.
    pub(super) fn expected_form(self) -> Option<FormKind> {
        use FormKind::*;
        match self {
            Act::AccountNew => Some(AccountNew),
            Act::ScheduleNew | Act::ScheduleEdit(_) => Some(ScheduledNew),
            Act::SchedulePay(_) => Some(ScheduledPay),
            Act::TxNew => Some(TxNew),
            Act::RegisterTab(_) | Act::FrequentWithdraw => Some(TxNew),
            Act::TxEdit(_) => Some(TxEdit),
            Act::CategoryNew => Some(CategoryNew),
            Act::CategoryEdit => Some(CategoryEdit),
            Act::BudgetEdit(_) => Some(BudgetEdit),
            Act::PriceEdit(_) => Some(PriceEdit),
            Act::SecurityNew => Some(SecurityNew),
            Act::TradeNew => Some(TradeNew),
            Act::HoldingEdit(_) => Some(HoldingEdit),
            Act::LoanEdit | Act::LoanNew => Some(LoanTerms),
            Act::LoanAdjust(_) => Some(LoanAdjust),
            Act::ReportSetup => Some(ReportSetup),
            Act::ReportRename => Some(ReportRename),
            Act::PortfolioView => Some(PortfolioView),
            Act::InvoiceNew => Some(InvoiceNew),
            Act::PartyNew => Some(PartyNew),
            Act::Split => Some(Split),
            Act::ChequeSetup => Some(ChequeSetup),
            Act::PrintCheques => Some(PrintCheques),
            Act::PrinterSetup => Some(Printer),
            Act::Advice => Some(Advice),
            Act::NewFile => Some(NewFile),
            Act::Password => Some(Password),
            Act::Reconcile => Some(Reconcile),
            Act::AutoBudget => Some(AutoBudget),
            Act::CompanyDetails => Some(InvoiceSetup),
            Act::FavoriteChoose => Some(FavoriteAccount),
            Act::ProductNew | Act::ProductEdit(_) => Some(ProductEdit),
            Act::PlanNew | Act::PlanEdit(_) => Some(FinancialPlan),
            Act::Options => Some(Options),
            Act::Calculator => Some(Calculator),
            Act::Find => Some(Find),
            Act::PrintPage => Some(PrintPreview),
            _ => None,
        }
    }
}

impl Shell {
    pub(super) fn activate(&mut self, act: Act) -> bool {
        // Un clic sulla pagina toglie il fuoco al pannello d'inserimento,
        // tranne quando il clic è proprio su uno dei suoi campi.
        if self.page == Page::Register
            && !matches!(act, Act::EntryFocus(_) | Act::EntrySave)
        {
            self.register_entry.focus = None;
        }
        // Qualsiasi comando diverso dalla linguetta chiude il menu a discesa.
        if self.altro_menu && !matches!(act, Act::AltroMenu) {
            self.altro_menu = false;
        }
        match act {
            Act::AltroMenu => {
                self.altro_menu = !self.altro_menu;
                true
            }
            Act::OnlineMissing(service) => {
                // Il testo è quello della build del CD («Impossibile trovare i
                // Servizi in linea relativi a %s»), con il nome del servizio.
                let body = wide(&ONLINE_MISSING.replace("%s", service));
                let caption = wide("Microsoft Money");
                unsafe {
                    MessageBoxW(0, body.as_ptr(), caption.as_ptr(), 0x0000_0030);
                }
                true
            }
            Act::UpdateQuotes => {
                self.start_quote_update();
                true
            }
            Act::Reconcile => {
                // Anche senza un conto aperto si apre la finestra vera: il
                // modulo spiega cosa manca, invece di lasciare il clic muto o
                // di rimandare a una pagina generica.
                self.open_form(FormKind::Reconcile, self.account.unwrap_or(0));
                true
            }
            Act::ConverterFocus(index) => {
                self.converter_focus = Some(index.min(3));
                self.converter_replace = true;
                self.status.clear();
                true
            }
            Act::ConverterCycle(field, delta) => {
                self.converter_cycle(field, delta);
                true
            }
            Act::ConverterSwap => {
                self.converter_swap();
                true
            }
            Act::AccountSort => {
                self.account_sort = (self.account_sort + 1) % 3;
                let _ = self
                    .app
                    .db
                    .set_setting("account_sort", &self.account_sort.to_string());
                self.status = format!(
                    "Conti ordinati per {}.",
                    ["nome", "saldo", "istituto"][self.account_sort]
                );
                true
            }
            Act::Forecast => {
                let today = chrono::Local::now().date_naive();
                let balance = self
                    .account
                    .and_then(|id| self.app.db.balance(id).ok())
                    .unwrap_or(Money::ZERO);
                let horizon = today + chrono::Duration::days(30);
                let mut movement = Money::ZERO;
                for item in self
                    .scheduled
                    .iter()
                    .filter(|s| s.due_date >= today && s.due_date <= horizon)
                {
                    movement = movement + item.amount;
                }
                let body = format!(
                    "Saldo attuale: {}\nPagamenti e depositi nei prossimi 30 giorni: {}\nSaldo previsto al {}: {}",
                    money(&self.app, balance),
                    money(&self.app, movement),
                    date_it(horizon),
                    money(&self.app, balance + movement)
                );
                let body = wide(&body);
                let caption = wide("Prevedi saldo conto");
                unsafe {
                    MessageBoxW(0, body.as_ptr(), caption.as_ptr(), 0x0000_0040);
                }
                true
            }
            Act::AutoBudget => {
                self.open_form(FormKind::AutoBudget, 0);
                true
            }
            Act::CompanyDetails => {
                self.open_form(FormKind::InvoiceSetup, 0);
                true
            }
            Act::Go(page) => {
                // Il comando di area riporta all'ingresso dell'area: su
                // Rendiconti, con un rendiconto aperto, riapre il selettore
                // invece di lasciare la pagina dov'era (clic senza effetto).
                if page == Page::Reports && self.page == Page::Reports {
                    self.reports.open = None;
                    self.scroll = 0;
                } else {
                    self.navigate(page);
                }
                true
            }
            Act::ViewMode(mode) => {
                let mode = mode.min(2);
                if mode != self.app.view_mode {
                    self.app.view_mode = mode;
                    let _ = self
                        .app
                        .db
                        .set_setting("view_mode", &mode.to_string());
                    self.scroll = 0;
                }
                true
            }
            Act::Back => {
                self.back();
                true
            }
            Act::Forward => {
                self.forward();
                true
            }
            Act::Account(id) => {
                self.account = Some(id);
                true
            }
            Act::OpenAccount(id) => {
                self.open_account(id);
                true
            }
            Act::TxOpenAccount => {
                let id = self
                    .tx_selected_id
                    .or_else(|| self.transactions.get(self.tx_selected).map(|row| row.tx.account_id));
                match id {
                    Some(id) => self.open_account(id),
                    None => self.status = "Scegliere un'operazione per aprire il conto.".into(),
                }
                true
            }
            Act::AccountGroup(index) => {
                if let Some(position) = self.collapsed_accounts.iter().position(|v| *v == index) {
                    self.collapsed_accounts.remove(position);
                } else {
                    self.collapsed_accounts.push(index);
                }
                true
            }
            Act::Scroll(delta) => {
                let max = self.max_scroll();
                let next = (self.scroll + delta as i32).clamp(0, max);
                if next != self.scroll {
                    self.scroll = next;
                    true
                } else {
                    false
                }
            }
            Act::Category(id) => {
                self.cat_selected = id;
                true
            }
            Act::CategorySort(column) => {
                let column = column.min(2);
                self.category_sort = if self.category_sort.0 == column {
                    (column, !self.category_sort.1)
                } else {
                    (column, true)
                };
                self.scroll = 0;
                true
            }
            Act::BudgetMonth(delta) => {
                self.budget_month = if delta == 0 {
                    self.app.month.clone()
                } else {
                    shift_month(&self.budget_month, delta)
                };
                true
            }
            Act::BudgetSort(column) => {
                let column = column.min(4);
                self.budget_sort = if self.budget_sort.0 == column {
                    (column, !self.budget_sort.1)
                } else {
                    (column, true)
                };
                self.scroll = 0;
                true
            }
            Act::ReportGroup(index) => {
                // Un gruppo apre il proprio elenco; il rendiconto aperto si
                // chiude, come quando si sceglie un'altra categoria.
                self.reports.gruppo = index;
                self.reports.open = None;
                self.scroll = 0;
                true
            }
            Act::ReportSelect(index) => {
                if index < rendiconti::quante(self.reports.gruppo) {
                    self.reports.scelte[self.reports.gruppo] = index;
                    // Nell'originale la voce si sceglie e si apre con lo
                    // stesso gesto: un clic che lasciava solo la riga
                    // evidenziata sembrava non fare nulla.
                    self.reports.open = Some((self.reports.gruppo, index));
                    self.reports.view = rendiconti::default_view(self.reports.gruppo, index);
                    self.reports.filter = rendiconti::Filter::All;
                    self.scroll = 0;
                }
                true
            }
            Act::ReportOpen => {
                if rendiconti::quante(self.reports.gruppo) == 0 {
                    self.status = "Questo gruppo non ha rendiconti da aprire.".into();
                } else {
                    let voce = self.reports.scelta();
                    self.reports.open = Some((self.reports.gruppo, voce));
                    self.reports.view = rendiconti::default_view(self.reports.gruppo, voce);
                    self.reports.filter = rendiconti::Filter::All;
                }
                self.scroll = 0;
                true
            }
            Act::ReportView(index) => {
                self.reports.view = index.min(3);
                self.scroll = 0;
                true
            }
            Act::ReportFilter => {
                self.reports.filter = self.reports.filter.next();
                self.scroll = 0;
                true
            }
            Act::ReportBack => {
                self.reports.open = None;
                self.scroll = 0;
                true
            }
            Act::ReportAccount => {
                let conti = self
                    .app
                    .accounts
                    .iter()
                    .filter(|a| a.kind == crate::model::AccountKind::Investment)
                    .count();
                self.reports.next_conto(conti);
                true
            }
            Act::ReportDelete => {
                // I preferiti sono vuoti su questo archivio: il pulsante lo
                // dice invece di restare inerte.
                self.status = "Nessun rendiconto preferito da eliminare.".into();
                true
            }
            Act::ReportRange => {
                let (gruppo, voce) = self
                    .reports
                    .open
                    .unwrap_or((self.reports.gruppo, self.reports.scelta()));
                let next = rendiconti::next_range(self, gruppo, voce);
                rendiconti::store_range(self, gruppo, voce, next);
                self.scroll = 0;
                true
            }
            Act::ReportReset => {
                // Il comando toglie le personalizzazioni del rendiconto, non
                // azzera il selettore: il nome è quello del pulsante, il
                // comportamento è quello che la guida dell'originale descrive.
                if self.app.report_customized() {
                    self.app.reset_report_settings();
                    self.status =
                        "Rendiconto reimpostato: impostazioni riportate ai valori di partenza."
                            .into();
                }
                true
            }
            Act::InvoiceTab(index) => {
                // Le voci della barra laterale di Fatturazione aprono la pagina
                // delle fatture sulla scheda scelta; dentro la pagina cambiano
                // soltanto scheda.
                self.invoice_tab = index.min(3);
                if self.page != Page::Invoices {
                    self.navigate(Page::Invoices);
                }
                true
            }
            Act::Help => {
                self.open_help();
                true
            }
            Act::HelpClose => {
                self.close_help();
                true
            }
            Act::AccountNew => {
                self.open_form(FormKind::AccountNew, 0);
                true
            }
            Act::ScheduleNew => {
                self.open_form(FormKind::ScheduledNew, 0);
                true
            }
            Act::SchedulePay(index) => {
                match pagamenti::rows(self).get(index) {
                    Some(row) => self.open_form(FormKind::ScheduledPay, row.series),
                    None => self.status = "Nessuna scadenza da registrare.".into(),
                }
                true
            }
            Act::ScheduleEdit(index) => {
                match pagamenti::rows(self).get(index) {
                    Some(row) => self.open_form(FormKind::ScheduledNew, row.series),
                    None => self.status = "Scegliere una scadenza da modificare.".into(),
                }
                true
            }
            Act::ScheduleSkip(index) => {
                // Ignorare un'operazione vuol dire passare alla rata dopo:
                // la serie avanza, o sparisce quando era l'ultima.
                let row = pagamenti::rows(self).get(index).cloned();
                match row {
                    Some(row) => {
                        let item = self.scheduled.iter().find(|s| s.id == row.series).cloned();
                        if let Some(mut item) = item {
                            let skipped = format!("{} del {}", item.payee, date_it(item.due_date));
                            if item.advance() {
                                let _ = self.app.db.save_scheduled(&mut item);
                            } else {
                                let _ = self.app.db.delete_scheduled(item.id);
                            }
                            self.scheduled = self.app.db.scheduled().unwrap_or_default();
                            self.status = format!("Operazione ignorata: {skipped}");
                        }
                    }
                    None => self.status = "Scegliere un'operazione da ignorare.".into(),
                }
                true
            }
            Act::ScheduleOk => {
                self.navigate(Page::Home);
                true
            }
            Act::ScheduleSelect(index) => {
                self.schedule_selected = index;
                true
            }
            Act::TxSelect(index) => {
                self.tx_selected = index;
                self.tx_selected_id = self.transactions.get(index).map(|row| row.tx.id);
                true
            }
            Act::InvoiceSelect(id) => {
                self.invoice_selected = id;
                true
            }
            Act::ScheduleFilter(delta) => {
                self.schedule_filter = ((self.schedule_filter as i32 + delta).rem_euclid(3)) as usize;
                self.scroll = 0;
                true
            }
            Act::TxNew => {
                self.open_form(FormKind::TxNew, 0);
                true
            }
            Act::RegisterTab(kind) => {
                let kind = kind.min(2);
                self.register_entry.kind = kind;
                self.open_form(FormKind::TxNew, kind as i64);
                true
            }
            Act::FrequentWithdraw => {
                self.register_entry.kind = 0;
                self.open_form(FormKind::TxNew, 0);
                true
            }
            Act::EntryFocus(index) => {
                self.register_entry.focus = Some(index.min(6));
                self.register_entry.replace = true;
                self.status.clear();
                true
            }
            Act::EntrySave => self.entry_save(),
            Act::TxEdit(index) => {
                // Nell'area Conti la pagina può essere aperta senza un conto
                // scelto: la griglia è vuota ma il comando resta dipinto. In
                // quel caso «Modifica» usa la prima operazione dell'elenco
                // generale invece di essere un clic muto.
                let rows = if self.page == Page::Register && !self.register.is_empty() {
                    &self.register
                } else if !self.transactions.is_empty() {
                    &self.transactions
                } else {
                    &self.register
                };
                let wanted = if self.page == Page::Register {
                    self.register_selected_id
                } else {
                    self.tx_selected_id
                };
                let selected = wanted
                    .and_then(|id| rows.iter().find(|row| row.tx.id == id))
                    .or_else(|| rows.get(index.min(rows.len().saturating_sub(1))));
                match selected {
                    Some(view) => {
                        let id = view.tx.id;
                        self.open_form(FormKind::TxEdit, id);
                    }
                    None => self.status = "Scegliere un'operazione da modificare.".into(),
                }
                true
            }
            Act::TxCopy => {
                match self.transactions.get(self.tx_selected) {
                    Some(view) => {
                        self.clip = Some(view.tx.clone());
                        self.status = format!("Operazione copiata: {}", view.tx.payee);
                    }
                    None => self.status = "Nessuna operazione da copiare.".into(),
                }
                true
            }
            Act::TxCut => {
                if let Some(view) = self.transactions.get(self.tx_selected).cloned() {
                    self.clip = Some(view.tx.clone());
                    let _ = self.app.db.delete_transaction(view.tx.id);
                    self.app.reload();
                    self.reload();
                    self.status = "Operazione tagliata: Modifica > Incolla la rimette.".into();
                }
                true
            }
            Act::TxPaste => {
                match self.clip.clone() {
                    Some(mut tx) => {
                        tx.id = 0;
                        tx.date = chrono::Local::now().date_naive();
                        match self.app.db.save_transaction(&mut tx) {
                            Ok(_) => {
                                self.status = format!("Operazione incollata: {}", tx.payee);
                                self.app.reload();
                                self.reload();
                                // Allineato alla riga: un resto di 16 px farebbe
                                // scorrere mezza riga sotto l'intestazione.
                                self.scroll = (self.max_scroll() / 16) * 16;
                            }
                            Err(err) => self.status = format!("Incolla non riuscito: {err}"),
                        }
                    }
                    None => self.status = "Nessuna operazione copiata.".into(),
                }
                true
            }
            Act::Undo => {
                match self.last_deleted.clone() {
                    Some(mut tx) => {
                        tx.id = 0;
                        match self.app.db.save_transaction(&mut tx) {
                            Ok(_) => {
                                self.status = format!("Annullata l'eliminazione di «{}».", tx.payee);
                                self.last_deleted = None;
                                self.app.reload();
                                self.reload();
                            }
                            Err(err) => self.status = format!("Annulla non riuscito: {err}"),
                        }
                    }
                    None => self.status = "Niente da annullare.".into(),
                }
                true
            }
            Act::TxDelete(index) => {
                // Nel registro vale la riga scelta lì; nell'elenco operazioni
                // vale la selezione della griglia. Il menu passa 0 come
                // «nessun indice»: non deve mai cancellare la prima riga per
                // caso.
                let selected = if self.page == Page::Register {
                    self.register_selected_id
                        .and_then(|id| self.register.iter().find(|row| row.tx.id == id).cloned())
                } else {
                    self.tx_selected_id
                        .and_then(|id| self.transactions.iter().find(|row| row.tx.id == id).cloned())
                        .or_else(|| {
                            self.transactions
                                .get(if index == 0 { self.tx_selected } else { index })
                                .cloned()
                        })
                };
                if let Some(view) = selected {
                    self.last_deleted = Some(view.tx.clone());
                    // Un acquisto o una vendita è anche un movimento di
                    // portafoglio: eliminare l'uno senza l'altro lascerebbe le
                    // posizioni contate due volte.
                    let movement = self
                        .app
                        .db
                        .investment_transactions(None)
                        .unwrap_or_default()
                        .into_iter()
                        .find(|m| m.tx_id == Some(view.tx.id));
                    let outcome = match movement {
                        Some(movement) => self.app.delete_investment(movement.id).map(|_| ()),
                        None => self.app.db.delete_transaction(view.tx.id),
                    };
                    match outcome {
                        Ok(()) => self.status = format!("Operazione del {} eliminata", date_it(view.tx.date)),
                        Err(err) => self.status = format!("Operazione non eliminata: {err}"),
                    }
                    self.app.reload();
                    self.reload();
                    if self.page == Page::Register {
                        self.load_register();
                    } else {
                        self.reload_transactions();
                    }
                } else {
                    self.status = "Scegliere un'operazione da eliminare.".into();
                }
                true
            }
            Act::TxSort(column) => {
                self.tx_sort = if self.tx_sort.0 == column {
                    (column, !self.tx_sort.1)
                } else {
                    (column, true)
                };
                self.sort_transactions();
                let visible = ((self.client.bottom - 170).max(16) / 16) as usize;
                let first = self.tx_selected.saturating_sub(visible.saturating_sub(1));
                self.scroll = first as i32 * 16;
                true
            }
            Act::CategoryNew => {
                self.open_form(FormKind::CategoryNew, 0);
                true
            }
            Act::CategoryEdit => {
                self.open_form(FormKind::CategoryEdit, self.cat_selected);
                true
            }
            Act::CategoryDelete => {
                let selected = self
                    .categories
                    .iter()
                    .find(|c| c.id == self.cat_selected)
                    .map(|c| c.name.clone());
                match selected {
                    Some(name) => {
                        let all = self.app.db.transactions(&TxFilter::default()).unwrap_or_default();
                        let in_use = all.iter().any(|v| v.tx.category_id == Some(self.cat_selected))
                            || self.scheduled.iter().any(|s| s.category_id == Some(self.cat_selected));
                        if in_use {
                            self.status = format!(
                                "«{name}» è usata da operazioni o scadenze: non può essere eliminata."
                            );
                        } else {
                            match self.app.db.delete_category(self.cat_selected) {
                                Ok(()) => {
                                    self.status = format!("Categoria «{name}» eliminata");
                                    self.cat_selected = 0;
                                }
                                Err(err) => self.status = format!("Categoria non eliminata: {err}"),
                            }
                        }
                    }
                    None => self.status = "Selezionare una categoria.".into(),
                }
                self.categories = self.app.db.categories().unwrap_or_default();
                self.app.categories = self.categories.clone();
                true
            }
            Act::CategoryGo => {
                let name = self
                    .categories
                    .iter()
                    .find(|c| c.id == self.cat_selected)
                    .map(|c| c.name.clone());
                if let Some(name) = name {
                    self.tx_filter = name.clone();
                    self.tx_account = None;
                    self.reload_transactions();
                    self.status = format!("Operazioni della categoria «{name}»");
                    self.navigate(Page::Transactions);
                }
                true
            }
            Act::CategoryToggle(id) => {
                if let Some(pos) = self.collapsed.iter().position(|c| *c == id) {
                    self.collapsed.remove(pos);
                } else {
                    self.collapsed.push(id);
                }
                true
            }
            Act::BudgetEdit(category) => {
                self.open_form(FormKind::BudgetEdit, category);
                true
            }
            Act::PriceEdit(id) => {
                self.open_form(FormKind::PriceEdit, id);
                true
            }
            Act::SecurityNew => self.start_security_wizard(),
            Act::TradeNew => {
                self.open_form(FormKind::TradeNew, 0);
                true
            }
            Act::HoldingEdit(id) => {
                if id != 0 && !self.holdings.iter().any(|h| h.holding.id == id) {
                    self.status = "Posizione non trovata nell'archivio.".into();
                    return true;
                }
                if !self
                    .app
                    .accounts
                    .iter()
                    .any(|a| a.kind == AccountKind::Investment)
                {
                    self.status = "Creare un conto investimenti prima di registrare una posizione.".into();
                    return true;
                }
                self.open_form(FormKind::HoldingEdit, id);
                true
            }
            Act::LoanEdit => {
                self.open_form(FormKind::LoanTerms, 0);
                true
            }
            Act::LoanCalc => {
                // Senza un prestito scelto si parte dal primo dell'archivio;
                // senza condizioni salvate non c'è niente da ricalcolare e si
                // apre il modulo che le scrive.
                if self.loan_account.is_none() {
                    self.loan_account = self
                        .app
                        .accounts
                        .iter()
                        .find(|a| a.kind == AccountKind::Loan)
                        .map(|a| a.id);
                    self.loan_terms = self
                        .loan_account
                        .and_then(|id| self.app.db.loan_terms(id).ok().flatten());
                    self.loan_plan = self
                        .loan_account
                        .and_then(|id| self.app.db.loan_plan(id).ok())
                        .unwrap_or_default();
                }
                match (self.loan_account, self.loan_terms.clone()) {
                    (Some(account), Some(terms)) => {
                        let mut params = loans::LoanParams::new(
                            terms.principal,
                            terms.annual_rate,
                            terms.months.max(1),
                        );
                        params.method = loans::LoanMethod::parse(&terms.method);
                        params.start = terms.start;
                        params.extra_payment = terms.extra_payment;
                        let plan = loans::schedule(&params);
                        match self.app.db.save_loan_plan(account, &plan) {
                            Ok(()) => {
                                self.status = format!(
                                    "Piano ricalcolato: {} rate, prima rata {}.",
                                    plan.len(),
                                    plan.first()
                                        .map(|r| money(&self.app, r.payment))
                                        .unwrap_or_default()
                                );
                                self.loan_plan = plan;
                            }
                            Err(err) => self.status = format!("Piano non salvato: {err}"),
                        }
                    }
                    _ => self.open_form(FormKind::LoanTerms, -1),
                }
                true
            }
            Act::LoanNew => {
                self.open_form(FormKind::LoanTerms, -1);
                true
            }
            Act::LoanAdjust(kind) => {
                // La pagina Prestiti disegna i comandi anche prima che
                // l'utente scelga una riga: il primo prestito dell'archivio è
                // la scelta naturale, non un clic senza effetto.
                if self.loan_account.is_none() {
                    self.loan_account = self
                        .app
                        .accounts
                        .iter()
                        .find(|a| a.kind == AccountKind::Loan)
                        .map(|a| a.id);
                }
                // Anche senza un prestito selezionato il comando deve aprire
                // la rettifica: il modulo mostra i propri campi e spiega
                // l'errore solo al salvataggio, non finge di essere spento.
                self.open_form(FormKind::LoanAdjust, kind as i64);
                true
            }
            Act::ReportSetup => {
                if self.page != Page::Reports {
                    self.navigate(Page::Reports);
                }
                self.open_form(FormKind::ReportSetup, 0);
                true
            }
            Act::ReportRename => {
                if self.page != Page::Reports {
                    self.navigate(Page::Reports);
                }
                self.open_form(FormKind::ReportRename, 0);
                true
            }
            Act::PortfolioView => {
                self.open_form(FormKind::PortfolioView, 0);
                true
            }
            Act::InvoiceNew => {
                self.open_form(FormKind::InvoiceNew, 0);
                true
            }
            Act::PartyNew => {
                self.open_form(FormKind::PartyNew, 0);
                true
            }
            Act::Split => {
                // Il comando è dipinto nella barra anche quando la selezione
                // non è ancora caduta su una riga: in quel caso usa la prima
                // operazione visibile, invece di lasciare il clic muto.
                let selected = if self.page == Page::Register {
                    self.register_selected_id.or_else(|| self.register.first().map(|view| view.tx.id))
                } else {
                    self.tx_selected_id.or_else(|| self.transactions.first().map(|view| view.tx.id)).or_else(|| {
                        self.app
                            .db
                            .transactions(&TxFilter::default())
                            .ok()
                            .and_then(|rows| rows.first().map(|view| view.tx.id))
                    })
                };
                match selected {
                    Some(tx) => self.open_form(FormKind::Split, tx),
                    None => self.status = "Scegliere un'operazione da frazionare.".into(),
                };
                true
            }
            Act::ChequeSetup => {
                self.open_form(FormKind::ChequeSetup, 0);
                true
            }
            Act::PrintCheques => {
                self.open_form(FormKind::PrintCheques, 0);
                true
            }
            Act::PrinterSetup => {
                self.open_form(FormKind::Printer, 0);
                true
            }
            Act::Advice => {
                self.open_form(FormKind::Advice, 0);
                true
            }
            Act::NewFile => {
                self.open_form(FormKind::NewFile, 0);
                true
            }
            Act::Password => {
                self.open_form(FormKind::Password, 0);
                true
            }
            Act::InvoicePay(id) => {
                if let Some(invoice) = self.invoices.iter().find(|i| i.id == id).cloned() {
                    let paid = !invoice.paid;
                    match self.app.db.set_invoice_paid(invoice.id, paid) {
                        Ok(()) => {
                            self.status = format!(
                                "Fattura {} {}",
                                invoice.number,
                                if paid { "segnata come incassata" } else { "riaperta" }
                            )
                        }
                        Err(err) => self.status = format!("Fattura non aggiornata: {err}"),
                    }
                    self.invoices = self.app.db.invoices().unwrap_or_default();
                }
                true
            }
            Act::InvoiceDelete(id) => {
                if let Some(invoice) = self.invoices.iter().find(|i| i.id == id).cloned() {
                    match self.app.db.delete_invoice(invoice.id) {
                        Ok(()) => self.status = format!("Fattura {} eliminata", invoice.number),
                        Err(err) => self.status = format!("Fattura non eliminata: {err}"),
                    }
                    self.invoices = self.app.db.invoices().unwrap_or_default();
                }
                true
            }
            Act::InvestTab(slot) => {
                let tab = InvestTab::from_slot(slot);
                if slot <= 2 {
                    self.page = if tab == InvestTab::Portfolio {
                        Page::Portfolio
                    } else {
                        Page::Investments
                    };
                    self.invest_tab = tab;
                    self.scroll = 0;
                }
                true
            }
            Act::PortfolioAnalysis => {
                // La linguetta accesa resta «Portafoglio», come nella cattura:
                // la verifica è una vista dell'area, non una quarta scheda.
                self.page = Page::Portfolio;
                self.invest_tab = InvestTab::Analysis;
                self.scroll = 0;
                true
            }
            Act::SecuritySearchFocus => {
                self.security_focus = true;
                true
            }
            Act::SecuritySearch => {
                self.start_security_search();
                true
            }
            Act::SecurityResult(index) => {
                if let Some(hit) = self.security_results.get(index) {
                    open_external(&quotes::quote_url(&hit.symbol));
                    self.status = format!("Aperta la pagina Yahoo Finance di {}.", hit.symbol);
                }
                true
            }
            Act::SecuritySearchWeb => {
                let query = if self.security_query.trim().is_empty() {
                    "Yahoo Finance"
                } else {
                    self.security_query.trim()
                };
                open_external(&quotes::lookup_url(query));
                self.status = "Aperta la ricerca Yahoo Finance nel browser.".into();
                true
            }
            Act::RestoreBackup => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Ripristina un backup dell'archivio")
                    .add_filter("Archivio Money", &["db", "mny", "mbf"])
                    .pick_file()
                {
                    match self.app.restore_from(&path) {
                        Ok(()) => {
                            self.app.reload();
                            self.reload();
                            self.status = format!("Backup ripristinato: {}", path.display());
                        }
                        Err(err) => self.status = format!("Ripristino non riuscito: {err}"),
                    }
                }
                true
            }
            Act::Archive => {
                let label = format!("Archivio {}", date_it(chrono::Local::now().date_naive()));
                match self.app.db.archive(&label) {
                    Ok(id) => self.status = format!("Operazioni archiviate (archivio {id})."),
                    Err(err) => self.status = format!("Archiviazione non riuscita: {err}"),
                }
                true
            }
            Act::ExportTax => {
                match self.app.export_tax() {
                    Ok(()) => self.status = "Rendiconto fiscale esportato in CSV.".into(),
                    Err(err) => self.status = format!("Esportazione fiscale non riuscita: {err}"),
                }
                true
            }
            Act::FavoriteChoose => {
                self.open_form(FormKind::FavoriteAccount, 0);
                true
            }
            Act::OnlineService(service) => {
                let body = wide(&format!(
                    "Il servizio «{service}» non è più disponibile: Microsoft Money 2000 lavora su un archivio locale e non si connette a Internet."
                ));
                unsafe {
                    MessageBoxW(0, body.as_ptr(), wide("Microsoft Money").as_ptr(), 0x0000_0030);
                }
                true
            }
            Act::HelpTopic(topic) => {
                // Se il titolo della Guida è una finestra del catalogo, si apre
                // quella; solo se non esiste si ripiega sul messaggio.
                if self.open_template_title(topic) {
                    return true;
                }
                let body = wide(&format!(
                    "{topic}\n\nLa Guida in linea completa è disponibile con F1 o dal menu ? > Guida in linea di Microsoft Money."
                ));
                unsafe {
                    MessageBoxW(0, body.as_ptr(), wide("Guida di Microsoft Money").as_ptr(), 0x0000_0040);
                }
                true
            }
            Act::ProductNew => {
                self.open_form(FormKind::ProductEdit, 0);
                true
            }
            Act::ProductEdit(id) => {
                self.open_form(FormKind::ProductEdit, id);
                true
            }
            Act::ProductDelete(id) => {
                if products::remove(&mut self.products, id) {
                    match self.app.db.set_setting(products::SETTING_KEY, &products::to_json(&self.products)) {
                        Ok(()) => self.status = "Prodotto eliminato dal catalogo.".into(),
                        Err(err) => self.status = format!("Catalogo non aggiornato: {err}"),
                    }
                }
                true
            }
            Act::PlanNew => {
                self.page = Page::Planning;
                self.open_form(FormKind::FinancialPlan, 0);
                true
            }
            Act::PlanEdit(id) => {
                self.page = Page::Planning;
                self.open_form(FormKind::FinancialPlan, id);
                true
            }
            Act::PlanDelete(id) => {
                if planning::remove(&mut self.plans, id) {
                    match self.app.db.set_setting(planning::SETTING_KEY, &planning::to_json(&self.plans)) {
                        Ok(()) => self.status = "Piano finanziario eliminato.".into(),
                        Err(err) => self.status = format!("Piano non aggiornato: {err}"),
                    }
                }
                true
            }
            Act::InvestGroup(id) => {
                // La casella ⊟ chiude le posizioni del conto; ⊞ le riapre.
                if let Some(index) = self.invest_collapsed.iter().position(|v| *v == id) {
                    self.invest_collapsed.remove(index);
                } else {
                    self.invest_collapsed.push(id);
                }
                self.invest_selected = Some(id);
                true
            }
            Act::PrintPage => {
                match self.page {
                    Page::Register | Page::Reports | Page::Budget => {
                        self.open_form(FormKind::PrintPreview, 0)
                    }
                    _ => {
                        self.status = "La stampa è disponibile per registro, rendiconti e fatture.".into();
                    }
                }
                true
            }

            Act::ResetSeed => {
                match self.app.db.reset_to_seed() {
                    Ok(()) => {
                        self.app.reload();
                        self.reload();
                        self.status = "Dati di esempio ripristinati.".into();
                    }
                    Err(err) => self.status = format!("Ripristino non riuscito: {err}"),
                }
                true
            }
            Act::OpenArchive => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Apri archivio Microsoft Money")
                    .add_filter("File di Microsoft Money", &["mny", "mbf"])
                    .add_filter("Archivio della replica", &["db"])
                    .pick_file()
                {
                    self.open_archive_path(&path);
                }
                true
            }
            Act::ImportQif => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Importa operazioni QIF")
                    .add_filter("QIF", &["qif"])
                    .pick_file()
                {
                    self.import_qif_path(&path);
                }
                true
            }
            Act::ExportQif => {
                let path = crate::storage::data_dir().join("operazioni.qif");
                match crate::qif::export(&self.app.db, &path, None) {
                    Ok(count) => self.status = format!("Esportate {count} operazioni in {}", path.display()),
                    Err(err) => self.status = format!("Esportazione non riuscita: {err}"),
                }
                true
            }
            Act::Options => {
                self.open_form(FormKind::Options, 0);
                true
            }
            Act::Calculator => {
                self.open_form(FormKind::Calculator, 0);
                true
            }
            Act::Find => {
                self.open_form(FormKind::Find, 0);
                true
            }
            Act::Favorites => {
                let key = self.page.title();
                let raw = self.app.db.setting("favorites").unwrap_or_default();
                let mut keys: Vec<String> = raw
                    .split(',')
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string())
                    .collect();
                let key_name = format!("{:?}", self.page);
                if let Some(pos) = keys.iter().position(|k| k == &key_name) {
                    keys.remove(pos);
                    self.status = format!("{key} rimossa dai Preferiti.");
                } else {
                    keys.push(key_name);
                    self.status = format!("{key} aggiunta ai Preferiti.");
                }
                let _ = self.app.db.set_setting("favorites", &keys.join(","));
                true
            }
            Act::TemplateOpen(id) => self.open_template_id(id),
            Act::TemplateClose => {
                self.template = None;
                self.security = None;
                true
            }
            Act::TemplateButton(index) => {
                let press = self.template.as_mut().and_then(|dialog| dialog.press(index));
                match press {
                    Some(template::Press::Close) => {
                        self.template = None;
                        self.security = None;
                        true
                    }
                    Some(template::Press::Back) => self.security_back(),
                    Some(template::Press::Confirm) => self.security_confirm(),
                    Some(template::Press::Message(message)) => {
                        self.status = message;
                        true
                    }
                    None => false,
                }
            }
            Act::TemplateControl(index) => {
                if let Some(dialog) = self.template.as_mut() {
                    dialog.toggle(index);
                    true
                } else {
                    false
                }
            }
            Act::RegisterSelect(index) => {
                self.register_selected = index;
                self.register_selected_id = self.register.get(index).map(|row| row.tx.id);
                true
            }
            Act::RegisterSort(column) => {
                self.register_sort = if self.register_sort.0 == column {
                    (column, !self.register_sort.1)
                } else {
                    (column, true)
                };
                self.sort_register();
                let visible = ((476 - REGISTER_TOP) / ROW_HEIGHT).max(1) as usize;
                let first = self.register_selected.saturating_sub(visible.saturating_sub(1));
                self.scroll = first as i32 * ROW_HEIGHT;
                true
            }
            Act::ToggleEntry => {
                self.show_entry = !self.show_entry;
                true
            }
            Act::FormFocus(index) => {
                if let Some(form) = self.form.as_mut() {
                    form.focus = index;
                    form.replace = true;
                }
                true
            }
            Act::FormCycle(index, delta) => {
                if let Some(form) = self.form.as_mut() {
                    form.focus = index;
                    if let Some(field) = form.fields.get_mut(index) {
                        if !field.options.is_empty() {
                            let len = field.options.len() as i32;
                            field.index = ((field.index as i32 + delta).rem_euclid(len)) as usize;
                        }
                    }
                }
                true
            }
            Act::FormOk => self.form_submit(),
            Act::FormCancel => {
                self.form = None;
                true
            }
            Act::FocusSearch => {
                self.search_focus = true;
                true
            }
            Act::AccountFilter => {
                let mut options: Vec<Option<i64>> =
                    std::iter::once(None).chain(self.app.accounts.iter().map(|a| Some(a.id))).collect();
                let at = options.iter().position(|v| *v == self.tx_account).unwrap_or(0);
                self.tx_account = options[(at + 1) % options.len()];
                options.clear();
                self.scroll = 0;
                self.reload_transactions();
                true
            }
            Act::ClearFilters => {
                self.tx_filter.clear();
                self.tx_account = None;
                self.search_focus = false;
                self.scroll = 0;
                self.reload_transactions();
                true
            }
            Act::Currency => {
                let next = if self.app.settings_currency == "EUR" { "ITL" } else { "EUR" };
                self.app.settings_currency = next.to_string();
                let _ = self.app.db.set_setting("currency", next);
                self.status = format!("Valuta di visualizzazione: {}", next);
                true
            }
            Act::ExportCsv => {
                let path = crate::storage::data_dir().join("operazioni.csv");
                match self.app.db.export_csv(&path) {
                    Ok(count) => self.status = format!("Esportate {count} operazioni in {}", path.display()),
                    Err(err) => self.status = format!("Esportazione non riuscita: {err}"),
                }
                true
            }
            Act::Backup => {
                let name = format!(
                    "backup-{}.db",
                    chrono::Local::now().format("%Y-%m-%d-%H%M%S")
                );
                let path = crate::storage::data_dir().join(name);
                match self.app.db.backup_to(&path) {
                    Ok(()) => self.status = format!("Backup creato: {}", path.display()),
                    Err(err) => self.status = format!("Backup non riuscito: {err}"),
                }
                true
            }
            Act::About => {
                // La finestra «Informazioni su Microsoft Money» è un template
                // vero del catalogo: si apre nel motore nativo.
                if self.open_template_id(12000) {
                    return true;
                }
                let text = format!(
                    "Microsoft Money 2000 — Edizione Italiana (Rust)\nVersione {}\n\nArchivio: {}",
                    crate::VERSION,
                    self.app.db_path.display()
                );
                unsafe {
                    MessageBoxW(
                        0,
                        wide(&text).as_ptr(),
                        wide("Informazioni su Microsoft Money").as_ptr(),
                        0x0000_0040,
                    );
                }
                true
            }
        }
    }
}

/// Traduce un id di menu nell'`Act` corrispondente. È l'unico punto in cui
/// gli id di Windows diventano comandi del guscio.
impl Shell {
    /// Apre il file scelto nell'archivio o, per un `.mny` protetto, apre il
    /// modulo della password. È il tratto successivo alla scelta del file,
    /// condiviso dalla finestra e dai test headless.
    pub(super) fn open_archive_path(&mut self, path: &Path) {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        // Un .mny si legge, non si modifica: l'importazione crea un archivio
        // della replica accanto ai dati, lasciando intatto il file originale.
        if ext == "mny" || ext == "mbf" {
            if crate::mny::requires_password(path) {
                self.pending_mny = Some(path.to_path_buf());
                self.open_form(FormKind::MnyPassword, 0);
                return;
            }
            match self.import_mny_archive(path, None) {
                Ok(message) => self.status = message,
                Err(err) => self.status = format!("Importazione non riuscita: {err}"),
            }
            return;
        }
        match crate::storage::Db::open(path) {
            Ok(db) => {
                // L'archivio che si lascia è stato scritto: la sua istantanea
                // diventa la copia di sicurezza, come se si fosse scelto
                // «Salva». Il nuovo archivio riceve la propria istantanea.
                if let Some(old) = self.session_snapshot.take() {
                    let _ = self.keep_safety_copy(&old);
                }
                self.app.db = db;
                self.app.db_path = path.to_path_buf();
                crate::storage::set_current_db(path);
                self.app.reload();
                self.reload();
                self.session_snapshot = close::prepare_session_snapshot(&self.app);
                self.status = format!("Archivio aperto: {}", path.display());
            }
            Err(err) => self.status = format!("Archivio non aperto: {err}"),
        }
    }

    /// Importa il QIF scelto e apre il rapportino con i conteggi reali.
    pub(super) fn import_qif_path(&mut self, path: &Path) {
        let account = self.app.accounts.first().map(|a| a.id).unwrap_or(0);
        match crate::qif::import(&mut self.app.db, path, account) {
            Ok(report) => {
                self.status = format!(
                    "Importate {} operazioni da {}",
                    report.inserted,
                    path.file_name().unwrap_or_default().to_string_lossy()
                );
                self.app.reload();
                self.reload();
                self.sheet = vec![
                    format!(
                        "File: {}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ),
                    format!("Conto: {}", report.account),
                    format!("Operazioni importate: {}", report.inserted),
                    format!("Operazioni saltate: {}", report.skipped),
                    format!("Categorie sconosciute: {}", report.unknown_categories),
                    format!("Giroconti accoppiati: {}", report.transfers),
                ];
                self.open_form(FormKind::ImportReport, 0);
            }
            Err(err) => self.status = format!("Importazione non riuscita: {err}"),
        }
    }

    /// Importa un `.mny`/`.mbf` in un archivio nuovo della replica. Il file
    /// d'origine non viene mai riscritto.
    pub(super) fn import_mny_archive(
        &mut self,
        path: &std::path::Path,
        password: Option<&str>,
    ) -> Result<String, String> {
        if password.is_none() && crate::mny::requires_password(path) {
            return Err("l'archivio è protetto da password: serve la password d'apertura".into());
        }
        let stem: String = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
            .collect();
        let stem = stem.trim();
        if stem.is_empty() {
            return Err("il nome del file non può essere usato come archivio".into());
        }
        let target = crate::storage::data_dir().join(format!("{stem}.db"));
        if target.exists() {
            return Err(format!(
                "esiste già l'archivio {}: rinominarlo o rimuoverlo prima di importare",
                target.display()
            ));
        }
        let mut db = crate::storage::Db::open_blank(&target)
            .map_err(|e| format!("archivio di destinazione non creato: {e}"))?;
        let report = match crate::mny::import_mny_with_password(&mut db, path, password) {
            Ok(report) => report,
            Err(err) => {
                drop(db);
                let _ = std::fs::remove_file(&target);
                return Err(err.to_string());
            }
        };
        if let Some(old) = self.session_snapshot.take() {
            let _ = self.keep_safety_copy(&old);
        }
        self.app.db = db;
        self.app.db_path = target.clone();
        crate::storage::set_current_db(&target);
        self.app.reload();
        self.reload();
        self.account = self.app.accounts.first().map(|a| a.id);
        self.session_snapshot = close::prepare_session_snapshot(&self.app);
        self.sheet = vec![
            format!(
                "File: {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            ),
            format!("Archivio: {}", target.display()),
            format!("Conti: {}", report.accounts),
            format!("Categorie: {}", report.categories),
            format!("Operazioni: {}", report.transactions),
            format!("Scadenze: {}", report.scheduled),
            format!("Titoli: {}", report.securities),
            format!("Posizioni: {}", report.holdings),
            format!("Movimenti titoli: {}", report.investments),
            format!("Budget: {}", report.budgets),
        ];
        self.open_form(FormKind::ImportReport, 0);
        Ok(format!(
            "Importate {} operazioni, {} conti, {} titoli da {} in {}",
            report.transactions,
            report.accounts,
            report.securities,
            path.file_name().unwrap_or_default().to_string_lossy(),
            target.display()
        ))
    }
}

/// Azione di una voce di menu. L'uscita è l'unico comando che non passa da
/// `Act`: chiude la finestra, non una pagina.
#[derive(Clone, Copy, Debug)]
pub(super) enum MenuAction {
    Exit,
    Act(Act),
}

/// Traduce un id di menu nell'azione corrispondente. È l'unico punto in cui
/// gli id di Windows diventano comandi del guscio; il test dei menu confronta
/// questa tabella con l'albero vero creato da `build_menu`.
pub(super) fn menu_action(command: usize) -> Option<MenuAction> {
    let id = command.checked_sub(CMD_BASE)?;
    // Catalogo delle finestre originali: ogni voce è un template del dump,
    // aperto dal motore nativo con i controlli veri e la conferma spenta.
    if let Some(index) = id.checked_sub(TEMPLATE_MENU_BASE) {
        let template = crate::ui::dialogs_data::templates().get(index)?;
        return Some(MenuAction::Act(Act::TemplateOpen(template.id)));
    }
    let action = match id {
        100 => MenuAction::Exit,
        101 => MenuAction::Act(Act::Back),
        102 => MenuAction::Act(Act::Forward),
        103 => MenuAction::Act(Act::ExportCsv),
        104 => MenuAction::Act(Act::Backup),
        // La finestra «Informazioni su Microsoft Money» è un template vero:
        // si apre nel motore nativo, non in un MessageBox.
        105 => MenuAction::Act(Act::TemplateOpen(12000)),
        106 => MenuAction::Act(Act::Currency),
        80 => MenuAction::Act(Act::UpdateQuotes),
        213 => MenuAction::Act(Act::Help),
        214 => MenuAction::Act(Act::AccountNew),
        200..=212 => {
            const PAGES: [Page; 13] = [
                Page::Home,
                Page::Accounts,
                Page::Register,
                Page::Scheduled,
                Page::Transactions,
                Page::Categories,
                Page::Planning,
                Page::Portfolio,
                Page::Investments,
                Page::Loans,
                Page::Billing,
                Page::Reports,
                Page::Tools,
            ];
            MenuAction::Act(Act::Go(PAGES[(id - 200) as usize]))
        }
        3001 => MenuAction::Act(Act::Find),
        3002 => MenuAction::Act(Act::TxDelete(0)),
        3003 => MenuAction::Act(Act::TxNew),
        3004 => MenuAction::Act(Act::Favorites),
        3005 => MenuAction::Act(Act::Go(Page::Tools)),
        3006 => MenuAction::Act(Act::Calculator),
        3007 => MenuAction::Act(Act::Options),
        3008 => MenuAction::Act(Act::Go(Page::Invoices)),
        3009 => MenuAction::Act(Act::OpenArchive),
        3010 => MenuAction::Act(Act::ImportQif),
        3011 => MenuAction::Act(Act::ExportQif),
        3012 => MenuAction::Act(Act::ResetSeed),
        3014 => MenuAction::Act(Act::Undo),
        3015 => MenuAction::Act(Act::TxCut),
        3016 => MenuAction::Act(Act::TxCopy),
        3017 => MenuAction::Act(Act::TxPaste),
        3018 => MenuAction::Act(Act::PrintPage),
        3019 => MenuAction::Act(Act::NewFile),
        3020 => MenuAction::Act(Act::Password),
        3024 => MenuAction::Act(Act::PrinterSetup),
        3025 => MenuAction::Act(Act::Advice),
        3030 => MenuAction::Act(Act::RestoreBackup),
        3031 => MenuAction::Act(Act::Archive),
        3032 => MenuAction::Act(Act::ExportTax),
        3033 => MenuAction::Act(Act::FavoriteChoose),
        3034..=3041 => {
            const SERVICES: [&str; 8] = [
                "Connessione ai Servizi in linea",
                "Disconnessione dai Servizi in linea",
                "Accesso ai dati sul Web",
                "Opzioni di accesso a Internet",
                "Impostazioni di connessione",
                "Gestione contatti di Money",
                "Sincronizzazione dei dati",
                "Opzioni di sincronizzazione",
            ];
            let index = (id - 3034).min(SERVICES.len() - 1);
            MenuAction::Act(Act::OnlineService(SERVICES[index]))
        }
        3042 => MenuAction::Act(Act::HelpTopic(
            "Informazioni per l'acquisto di Microsoft Money 2000",
        )),
        3043..=3049 => {
            const WEB: [&str; 7] = [
                "Home Page Microsoft Money",
                "Domande frequenti",
                "Supporto in linea",
                "Commenti e suggerimenti",
                "Il meglio del Web",
                "Ricerca sul Web",
                "Esercitazione sul Web",
            ];
            let index = (id - 3043).min(WEB.len() - 1);
            MenuAction::Act(Act::OnlineService(WEB[index]))
        }
        3050 => MenuAction::Act(Act::OnlineService("Home Page Microsoft")),
        3051..=3057 => {
            const VIDEOS: [&str; 7] = [
                "Presentazione di Money 2000",
                "Le novità di Money 2000",
                "Filosofia del budget",
                "Introduzione agli strumenti di pianificazione di Money",
                "Introduzione alla Pianificazione",
                "Gestione delle imposte con Money",
                "Gestione degli investimenti con Money",
            ];
            let index = (id - 3051).min(VIDEOS.len() - 1);
            MenuAction::Act(Act::HelpTopic(VIDEOS[index]))
        }
        _ => return None,
    };
    Some(action)
}

pub(super) fn handle_menu(hwnd: Hwnd, shell: &mut Shell, command: usize) {
    // Finché l'archivio è bloccato nessun comando dei menu può leggere o
    // scrivere i dati: l'unica via è la password nella finestra d'apertura.
    if shell.app.locked && command != CMD_BASE + 100 {
        return;
    }
    match menu_action(command) {
        // «Esci» passa dalla stessa domanda della X.
        Some(MenuAction::Exit) => unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0); },
        Some(MenuAction::Act(act)) => {
            shell.activate(act);
        }
        None => {}
    }
    unsafe { InvalidateRect(hwnd, std::ptr::null(), 0) };
}
