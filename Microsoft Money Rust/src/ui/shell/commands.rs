//! commands — cosa fanno i comandi del guscio.
//!
//! `Shell::activate` è l'unico punto in cui un `Act` diventa un effetto: le
//! pagine e la finestra dichiarano solo l'intenzione. La tabella degli id di
//! menu vive qui accanto, così un comando nuovo ha un posto ovvio.

use super::quotes_ui::open_external;
use super::*;
use crate::model::{InvestKind, InvestmentTx};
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
    /// Apre o chiude l'elenco degli intervalli del rendiconto scelto.
    ReportRange,
    /// Sceglie una voce dell'elenco degli intervalli.
    ReportRangePick(usize),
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
    /// Apre il sottomenu per ordinare l'elenco conti per nome, saldo o istituto.
    AccountSort,
    /// Applica il criterio scelto nel sottomenu dei conti.
    AccountSortBy(usize),
    /// Apre «Dettagli previsione» sull'orizzonte scelto.
    Forecast,
    /// Passa fra i dettagli completi e la variante compatta della previsione.
    ForecastToggle,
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
    /// Calendario delle scadenze: mese precedente/successivo, oggi, giorno
    /// scelto e azioni sulla serie.
    CalendarMonth(i32),
    CalendarToday,
    CalendarDay(NaiveDate),
    CalendarRegister(i64),
    CalendarEdit(i64),
    /// Beneficiari: filtro, riga scelta, registro filtrato e nuova scadenza.
    BeneficiaryFilter(usize),
    BeneficiarySelect(usize),
    BeneficiaryOpen,
    BeneficiarySchedule,
    /// Piano debito: metodo valanga/neve e apertura del conto scelto.
    DebtStrategy(usize),
    DebtOpen(i64),
    /// Orizzonte degli scenari: 1, 3 o 5 anni.
    ScenarioHorizon(usize),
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
    /// Apre la procedura guidata del nuovo titolo (template 12130).
    SecurityWizard,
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
    /// Modifica il prestito scelto con le finestre originali 12345/12348/12346/16168.
    LoanModify,
    /// Come `LoanModify`, ma dalla variante 16168 del wizard (non 16169).
    LoanWizard,
    /// Imposta titolo, righe e percentuali del rendiconto; salva il preset.
    ReportSetup,
    /// Rinomina il titolo del rendiconto corrente.
    ReportRename,
    /// Colonne e raggruppamento della pagina Portafoglio.
    PortfolioView,
    /// Raggruppamento della pagina Portafoglio (`mpport:25606`).
    PortfolioGrouping,
    /// Cambio del numero di quote di una posizione (`mpport:25615`).
    PortfolioShares,
    /// Scelta e conferma dell'investimento da eliminare (`18437`/`25608`).
    PortfolioDelete,
    /// Conti inclusi, ordine e creazione dal dialogo originale «Conti» (25604).
    PortfolioAccounts,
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
    /// Apre la voce di catalogo all'indice dato: gli id non sono univoci fra
    /// moduli (mnyob99:130 e mnyagent:130), quindi il menu deve conservare
    /// l'indice e non risolvere l'id sul primo template che lo possiede.
    TemplateOpenIndex(usize),
    /// Chiude la finestra originale.
    TemplateClose,
    /// Navigazione della procedura prestito nel footer originale.
    LoanWizardBack,
    LoanWizardNext,
    /// Preme un pulsante della finestra originale.
    TemplateButton(usize),
    /// Porta il fuoco o cambia una casella della finestra originale.
    TemplateControl(usize),
    /// Sceglie una riga dell'elenco di una finestra originale.
    TemplateListItem(usize, usize),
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
    /// Conferma del picker 12072: sceglie il file QIF da importare.
    ImportQifChoose,
    ExportQif,
    Options,
    Calculator,
    Find,
    Favorites,
    FormFocus(usize),
    FormCycle(usize, i32),
    FormOk,
    FormCancel,
    /// Apre la Configurazione guidata dalla pagina Strumenti.
    GuidedSetup,
    SetupNext,
    SetupBack,
    SetupClose,
    SetupFocus(usize),
    SetupScope(usize),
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
            Act::ReportRangePick(_) => "Voce dell'intervallo",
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
            Act::AccountSortBy(_) => "Criterio di ordinamento dei conti",
            Act::Forecast => "Prevedi saldo conto",
            Act::ForecastToggle => "Dettagli previsione compatti",
            Act::ExportCsv => "Esporta CSV",
            Act::Backup => "Backup",
            Act::About => "Informazioni su Cifra",
            Act::AccountNew => "Nuovo conto",
            Act::ScheduleNew => "Nuova scadenza",
            Act::SchedulePay(_) => "Registra pagamento",
            Act::ScheduleEdit(_) => "Modifica scadenza",
            Act::ScheduleSkip(_) => "Ignora operazione",
            Act::ScheduleOk => "OK scadenze",
            Act::ScheduleSelect(_) => "Scadenza",
            Act::ScheduleFilter(_) => "Filtro scadenze",
            Act::CalendarMonth(_) => "Mese del calendario",
            Act::CalendarToday => "Oggi nel calendario",
            Act::CalendarDay(_) => "Giorno del calendario",
            Act::CalendarRegister(_) => "Registra scadenza dal calendario",
            Act::CalendarEdit(_) => "Modifica scadenza dal calendario",
            Act::BeneficiaryFilter(_) => "Filtro beneficiari",
            Act::BeneficiarySelect(_) => "Beneficiario",
            Act::BeneficiaryOpen => "Vedi operazioni del beneficiario",
            Act::BeneficiarySchedule => "Nuova scadenza dal beneficiario",
            Act::DebtStrategy(_) => "Metodo del piano debito",
            Act::DebtOpen(_) => "Apri il debito",
            Act::ScenarioHorizon(_) => "Orizzonte degli scenari",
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
            Act::SecurityWizard => "Nuovo titolo",
            Act::TradeNew => "Nuovo movimento titolo",
            Act::HoldingEdit(_) => "Posizione titolo",
            Act::LoanEdit => "Condizioni del prestito",
            Act::LoanCalc => "Calcola piano",
            Act::LoanNew => "Nuovo prestito",
            Act::LoanWizard => "Modifica prestito (procedura guidata)",
            Act::LoanAdjust(_) => "Rettifica prestito",
            Act::LoanModify => "Modifica prestito",
            Act::ReportSetup => "Imposta rendiconto",
            Act::ReportRename => "Rinomina rendiconto",
            Act::PortfolioView => "Colonne e raggruppamento",
            Act::PortfolioGrouping => "Raggruppa portafoglio",
            Act::PortfolioShares => "Cambia quote",
            Act::PortfolioDelete => "Elimina investimento",
            Act::PortfolioAccounts => "Conti del portafoglio",
            Act::InvoiceNew => "Nuova fattura",
            Act::PartyNew => "Nuovo soggetto",
            Act::Split => "Fraziona operazione",
            Act::ChequeSetup => "Imposta assegni",
            Act::PrintCheques => "Stampa assegni",
            Act::PrinterSetup => "Imposta stampante",
            Act::Advice => "Suggerimenti",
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
            Act::ImportQifChoose => "Scegli file QIF",
            Act::ExportQif => "Esporta QIF",
            Act::Options => "Opzioni",
            Act::Calculator => "Calcolatrice",
            Act::Find => "Trova e sostituisci",
            Act::Favorites => "Preferiti",
            Act::FormFocus(_) => "Campo del modulo",
            Act::FormCycle(_, _) => "Scelta del modulo",
            Act::FormOk => "OK del modulo",
            Act::FormCancel => "Annulla il modulo",
            Act::GuidedSetup => "Configurazione guidata",
            Act::SetupNext => "Avanti della configurazione",
            Act::SetupBack => "Indietro della configurazione",
            Act::SetupClose => "Chiudi la configurazione",
            Act::SetupFocus(_) => "Campo della configurazione",
            Act::SetupScope(_) => "Ambito del budget",
            Act::RegisterSelect(_) => "Riga del registro",
            Act::RegisterSort(_) => "Ordina registro",
            Act::ToggleEntry => "Mostra moduli operazione",
            Act::TemplateOpen(_) | Act::TemplateOpenIndex(_) => "Apri finestra originale",
            Act::TemplateClose => "Chiudi finestra originale",
            Act::LoanWizardBack => "Indietro nella procedura prestito",
            Act::LoanWizardNext => "Avanti nella procedura prestito",
            Act::TemplateButton(_) => "Pulsante della finestra originale",
            Act::TemplateControl(_) => "Controllo della finestra originale",
            Act::TemplateListItem(_, _) => "Voce dell'elenco della finestra originale",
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
            | Act::CalendarDay(_)
            | Act::BeneficiaryOpen
            | Act::DebtOpen(_)
            | Act::InvestTab(_)
            | Act::PortfolioAnalysis => Outcome::Navigate,
            Act::AccountNew
            | Act::ScheduleNew
            | Act::SchedulePay(_)
            | Act::ScheduleEdit(_)
            | Act::CalendarRegister(_)
            | Act::CalendarEdit(_)
            | Act::BeneficiarySchedule
            | Act::TxNew
            | Act::RegisterTab(_)
            | Act::FrequentWithdraw
            | Act::TxEdit(_)
            | Act::CategoryNew
            | Act::CategoryEdit
            | Act::BudgetEdit(_)
            | Act::PriceEdit(_)
            | Act::SecurityNew
            | Act::SecurityWizard
            | Act::TradeNew
            | Act::HoldingEdit(_)
            | Act::LoanEdit
            | Act::LoanNew
            | Act::LoanAdjust(_)
            | Act::LoanModify
            | Act::ReportSetup
            | Act::ReportRename
            | Act::PortfolioView
            | Act::PortfolioGrouping
            | Act::PortfolioShares
            | Act::PortfolioDelete
            | Act::PortfolioAccounts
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
            Act::About | Act::OnlineMissing(_) | Act::OnlineService(_) | Act::HelpTopic(_) => {
                Outcome::Message
            }
            Act::Forecast | Act::ForecastToggle => Outcome::OpenForm,
            Act::TemplateOpen(_) | Act::TemplateOpenIndex(_) => Outcome::OpenForm,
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
            Act::BeneficiaryOpen => Some(Page::Transactions),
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
            | Act::ReportRangePick(_)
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
            Act::CalendarEdit(_) => Some(ScheduledNew),
            Act::SchedulePay(_) => Some(ScheduledPay),
            Act::CalendarRegister(_) => Some(ScheduledPay),
            Act::BeneficiarySchedule => Some(ScheduledNew),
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
            Act::LoanEdit => Some(LoanTerms),
            Act::LoanNew | Act::LoanWizard => None,
            Act::LoanAdjust(2) => None,
            Act::LoanAdjust(_) => Some(LoanAdjust),
            Act::ReportSetup => Some(ReportSetup),
            Act::ReportRename => Some(ReportRename),
            Act::PortfolioView => Some(PortfolioView),
            Act::InvoiceNew => Some(InvoiceNew),
            Act::PartyNew => Some(PartyNew),
            Act::Split => Some(Split),
            Act::ChequeSetup => Some(ChequeSetup),
            Act::PrintCheques => Some(PrintCheques),
            Act::PrinterSetup => None,
            Act::Advice => Some(Advice),
            Act::NewFile => Some(NewFile),
            Act::Password => None,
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

/// Posizione del portafoglio nell'elenco dei dialoghi «Seleziona
/// investimento» (18437) ed «Elimina investimento» (25608).
#[derive(Clone)]
struct PortfolioPosition {
    account_id: i64,
    security_id: i64,
    account_name: String,
    symbol: String,
    name: String,
    shares: f64,
}

/// Valori calcolati della previsione, separati dal disegno: il test può
/// verificare il conto, l'orizzonte e il saldo senza aprire una finestra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ForecastReport {
    pub account_id: i64,
    pub account_name: String,
    pub from: chrono::NaiveDate,
    pub to: chrono::NaiveDate,
    pub days: u32,
    pub opening: Money,
    pub movement: Money,
    pub closing: Money,
    pub count: usize,
}

impl Shell {
    /// Proietta sull'orizzonte scelto le scadenze del solo conto aperto.
    /// L'importo è quello della rata, non quello dell'intera serie; le rate
    /// già scadute non entrano nella previsione.
    pub(super) fn forecast_at(&self, today: chrono::NaiveDate) -> Option<ForecastReport> {
        let account_id = self.account?;
        let account = self.app.accounts.iter().find(|a| a.id == account_id)?;
        let days = self.forecast_days.max(1);
        let to = today + chrono::Duration::days(days as i64);
        let opening = self.app.db.balance(account_id).unwrap_or(Money::ZERO);
        let mut movement = Money::ZERO;
        let mut count = 0usize;
        for item in self
            .scheduled
            .iter()
            .filter(|item| item.account_id == account_id)
        {
            let limit = item.remaining.unwrap_or(512).min(512);
            for index in 0..limit {
                let Some(date) = item.occurrence(index) else {
                    break;
                };
                if date > to {
                    break;
                }
                if date >= today {
                    movement = movement + item.amount;
                    count += 1;
                }
            }
        }
        Some(ForecastReport {
            account_id,
            account_name: account.name.clone(),
            from: today,
            to,
            days,
            opening,
            movement,
            closing: opening + movement,
            count,
        })
    }

    /// Apre la forma scelta della previsione (completa, compatta o minima).
    pub(super) fn open_forecast(&mut self) -> bool {
        self.open_forecast_id(self.forecast_view.template_id())
    }

    /// Apre il dialogo originale indicato con i valori calcolati dal conto
    /// aperto. La forma dipende dal template: il catalogo apre sia 12413 sia
    /// 12414, che sono la stessa previsione minima.
    pub(super) fn open_forecast_id(&mut self, id: i64) -> bool {
        let today = chrono::Local::now().date_naive();
        let Some(report) = self.forecast_at(today) else {
            self.status = "Scegliere un conto per vedere la previsione del saldo.".into();
            return true;
        };
        let view = match id {
            12417 => ForecastView::Compact,
            12413 | 12414 => ForecastView::Minimal,
            _ => ForecastView::Full,
        };
        let lines = self.forecast_lines(&report, view);
        if self.open_data_template_id(id) {
            if let Some(dialog) = self.template.as_mut() {
                match view {
                    ForecastView::Minimal => {
                        dialog.set_value_by_id(
                            1000,
                            format!(
                                "Saldo previsto al {}: {}",
                                date_it(report.to),
                                money(&self.app, report.closing)
                            ),
                        );
                        dialog.set_value_by_id(1001, lines.join("\n"));
                    }
                    ForecastView::Compact => {
                        dialog.set_value_by_id(1004, lines.join("\n"));
                        dialog.set_value_by_id(
                            1008,
                            "Nota: importi nominali; la replica non applica la correzione per l'inflazione.",
                        );
                    }
                    ForecastView::Full => dialog.set_value_by_id(1004, lines.join("\n")),
                }
            }
        } else {
            self.status = lines.join(" · ");
        }
        true
    }

    fn forecast_lines(&self, report: &ForecastReport, view: ForecastView) -> Vec<String> {
        let scadenze = if report.count == 1 {
            "scadenza"
        } else {
            "scadenze"
        };
        match view {
            ForecastView::Minimal => vec![
                format!("Conto: {}", report.account_name),
                format!(
                    "Saldo attuale: {} al {}",
                    money(&self.app, report.opening),
                    date_it(report.from)
                ),
                format!(
                    "Saldo previsto: {} al {}",
                    money(&self.app, report.closing),
                    date_it(report.to)
                ),
                format!(
                    "Movimenti previsti: {} in {} {} ({} giorni)",
                    money(&self.app, report.movement),
                    report.count,
                    scadenze,
                    report.days
                ),
            ],
            ForecastView::Compact => vec![
                format!("Conto: {}", report.account_name),
                format!(
                    "Saldo attuale al {}: {}",
                    date_it(report.from),
                    money(&self.app, report.opening)
                ),
                format!(
                    "Saldo previsto al {}: {}",
                    date_it(report.to),
                    money(&self.app, report.closing)
                ),
                format!(
                    "Movimenti previsti: {} in {} {} ({} giorni)",
                    money(&self.app, report.movement),
                    report.count,
                    scadenze,
                    report.days
                ),
            ],
            ForecastView::Full => vec![
                format!("Conto: {}", report.account_name),
                format!(
                    "Saldo attuale al {}: {}",
                    date_it(report.from),
                    money(&self.app, report.opening)
                ),
                format!(
                    "Movimenti dal {} al {} ({} giorni): {} in {} scadenze",
                    date_it(report.from),
                    date_it(report.to),
                    report.days,
                    money(&self.app, report.movement),
                    report.count
                ),
                format!(
                    "Saldo previsto al {}: {}",
                    date_it(report.to),
                    money(&self.app, report.closing)
                ),
            ],
        }
    }

    /// Apre il dialogo originale 25605 con l'ordinamento reale del portafoglio.
    pub(super) fn open_portfolio_sort(&mut self) -> bool {
        if !self.open_wired_template_id(25605) {
            return false;
        }
        self.refresh_portfolio_sort_dialog();
        true
    }

    fn refresh_portfolio_sort_dialog(&mut self) {
        let sort = super::investimenti::portfolio_sort(self);
        let descending = super::investimenti::portfolio_descending(self, sort);
        let label = super::investimenti::PORTFOLIO_SORTS[sort];
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(2086, label);
            dialog.set_checked_by_id(2087, !descending);
            dialog.set_checked_by_id(2088, descending);
            dialog.set_value_by_id(
                3435,
                format!(
                    "Ordinamento corrente: {label} · {}.
Le posizioni sono ordinate per questa colonna.",
                    if descending {
                        "discendente"
                    } else {
                        "ascendente"
                    }
                ),
            );
        }
    }

    fn apply_portfolio_sort(&mut self, sort: usize, descending: bool) -> bool {
        let sort = sort.min(super::investimenti::PORTFOLIO_SORTS.len() - 1);
        let _ = self.app.db.set_setting(
            super::investimenti::PORTFOLIO_SORT_SETTING,
            &sort.to_string(),
        );
        let _ = self.app.db.set_setting(
            super::investimenti::PORTFOLIO_DIRECTION_SETTING,
            if descending { "1" } else { "0" },
        );
        self.refresh_portfolio_sort_dialog();
        self.status = format!(
            "Portafoglio ordinato per {} {}.",
            super::investimenti::PORTFOLIO_SORTS[sort],
            if descending {
                "discendente"
            } else {
                "ascendente"
            }
        );
        true
    }

    fn portfolio_sort_control(&mut self, index: usize) -> bool {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index));
        let sort = super::investimenti::portfolio_sort(self);
        let descending = super::investimenti::portfolio_descending(self, sort);
        match id {
            Some(2086) => self.apply_portfolio_sort(
                (sort + 1) % super::investimenti::PORTFOLIO_SORTS.len(),
                descending,
            ),
            Some(2087) => self.apply_portfolio_sort(sort, false),
            Some(2088) => self.apply_portfolio_sort(sort, true),
            _ => {
                if let Some(dialog) = self.template.as_mut() {
                    dialog.toggle(index);
                    true
                } else {
                    false
                }
            }
        }
    }

    fn portfolio_sort_button(&mut self, index: usize) -> Option<bool> {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index))?;
        if id == 2108 {
            Some(self.apply_portfolio_sort(0, false))
        } else {
            None
        }
    }

    /// Apre la finestra originale 25606 e vi rispecchia il raggruppamento
    /// effettivamente usato dalla pagina Portafoglio.
    pub(super) fn open_portfolio_grouping(&mut self) -> bool {
        if !self.open_wired_template_id(25606) {
            return false;
        }
        self.refresh_portfolio_grouping_dialog();
        true
    }

    fn refresh_portfolio_grouping_dialog(&mut self) {
        let grouping = super::investimenti::portfolio_grouping(self);
        let id = match grouping {
            crate::engine::portfolio_view::Grouping::Account => 2090,
            crate::engine::portfolio_view::Grouping::Kind => 2091,
            crate::engine::portfolio_view::Grouping::Capitalization => 2092,
            crate::engine::portfolio_view::Grouping::Currency => 2093,
            crate::engine::portfolio_view::Grouping::Risk => 2094,
            crate::engine::portfolio_view::Grouping::None => 2095,
        };
        if let Some(dialog) = self.template.as_mut() {
            for radio in 2090..=2095 {
                dialog.set_checked_by_id(radio, radio == id);
            }
        }
    }

    fn apply_portfolio_grouping(
        &mut self,
        grouping: crate::engine::portfolio_view::Grouping,
    ) -> bool {
        if !super::investimenti::set_portfolio_grouping(self, grouping) {
            self.status = "Capitalizzazione e rischio non sono disponibili: mancano i dati nel modello importato.".into();
            return false;
        }
        self.refresh_portfolio_grouping_dialog();
        self.status = format!(
            "Portafoglio raggruppato per {}.",
            super::investimenti::portfolio_grouping_label(grouping)
        );
        true
    }

    fn portfolio_grouping_control(&mut self, index: usize) -> bool {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index));
        let grouping = match id {
            Some(2090) => Some(crate::engine::portfolio_view::Grouping::Account),
            Some(2091) => Some(crate::engine::portfolio_view::Grouping::Kind),
            Some(2092) => Some(crate::engine::portfolio_view::Grouping::Capitalization),
            Some(2093) => Some(crate::engine::portfolio_view::Grouping::Currency),
            Some(2094) => Some(crate::engine::portfolio_view::Grouping::Risk),
            Some(2095) => Some(crate::engine::portfolio_view::Grouping::None),
            _ => None,
        };
        match grouping {
            Some(grouping) => self.apply_portfolio_grouping(grouping),
            None => {
                if let Some(dialog) = self.template.as_mut() {
                    dialog.toggle(index);
                    true
                } else {
                    false
                }
            }
        }
    }

    fn portfolio_grouping_button(&mut self, index: usize) -> Option<bool> {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index))?;
        if id == 2108 {
            Some(self.apply_portfolio_grouping(crate::engine::portfolio_view::Grouping::Account))
        } else {
            None
        }
    }

    /// Apre il dialogo originale 25615 sulle posizioni effettivamente
    /// presenti nell'archivio. La finestra non è un'anteprima: alla conferma
    /// scrive un frazionamento nel libro a lotti e lo rende persistente.
    pub(super) fn open_portfolio_shares(&mut self) -> bool {
        let accounts = self.portfolio_share_accounts();
        let Some(first_account) = accounts.first().copied() else {
            self.status = "Nessuna posizione in portafoglio: non c'è una quota da cambiare.".into();
            return true;
        };
        let account = self
            .portfolio_share_account
            .filter(|id| accounts.contains(id))
            .or_else(|| self.invest_selected.filter(|id| accounts.contains(id)))
            .unwrap_or(first_account);
        let securities = self.portfolio_share_securities(account);
        let Some(first_security) = securities.first().copied() else {
            self.status = "Il conto scelto non ha posizioni da modificare.".into();
            return true;
        };
        let security = self
            .portfolio_share_security
            .filter(|id| securities.contains(id))
            .unwrap_or(first_security);
        self.portfolio_share_account = Some(account);
        self.portfolio_share_security = Some(security);
        if !self.open_wired_template_id(25615) {
            return false;
        }
        self.refresh_portfolio_shares_dialog();
        true
    }

    /// Conti investimento con almeno una posizione positiva, in ordine di
    /// nome. Un conto vuoto non entra nella combo perché non può produrre un
    /// cambio quote valido.
    fn portfolio_share_accounts(&self) -> Vec<i64> {
        let mut accounts: Vec<i64> = self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Investment)
            .filter(|account| {
                self.holdings.iter().any(|holding| {
                    holding.holding.account_id == account.id && holding.holding.shares > 1e-9
                })
            })
            .map(|account| account.id)
            .collect();
        accounts.sort_by_key(|id| {
            self.app
                .accounts
                .iter()
                .find(|account| account.id == *id)
                .map(|account| account.name.clone())
                .unwrap_or_default()
        });
        accounts
    }

    /// Titoli con una posizione positiva nel conto scelto, in ordine di nome.
    fn portfolio_share_securities(&self, account_id: i64) -> Vec<i64> {
        let mut securities: Vec<i64> = self
            .holdings
            .iter()
            .filter(|holding| {
                holding.holding.account_id == account_id && holding.holding.shares > 1e-9
            })
            .map(|holding| holding.holding.security_id)
            .collect();
        securities.sort_by_key(|id| {
            self.holdings
                .iter()
                .find(|holding| holding.holding.security_id == *id)
                .map(|holding| holding.name.clone())
                .unwrap_or_default()
        });
        securities.dedup();
        securities
    }

    fn portfolio_share_pair(&self) -> Option<(i64, i64, f64)> {
        let account_id = self.portfolio_share_account?;
        let security_id = self.portfolio_share_security?;
        self.holdings
            .iter()
            .find(|holding| {
                holding.holding.account_id == account_id
                    && holding.holding.security_id == security_id
            })
            .map(|holding| (account_id, security_id, holding.holding.shares))
    }

    fn refresh_portfolio_shares_dialog(&mut self) {
        let Some((account_id, security_id, shares)) = self.portfolio_share_pair() else {
            return;
        };
        let account_name = self
            .app
            .accounts
            .iter()
            .find(|account| account.id == account_id)
            .map(|account| account.name.clone())
            .unwrap_or_default();
        let security_label = self
            .holdings
            .iter()
            .find(|holding| {
                holding.holding.account_id == account_id
                    && holding.holding.security_id == security_id
            })
            .map(|holding| {
                if holding.symbol.trim().is_empty() {
                    holding.name.clone()
                } else {
                    format!("{} — {}", holding.symbol, holding.name)
                }
            })
            .unwrap_or_default();
        let current = Self::shares_text(shares);
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(1549, account_name);
            dialog.set_value_by_id(1550, security_label);
            dialog.set_value_by_id(2132, current.clone());
            dialog.set_value_by_id(2111, format!("Quote attuali: {current}"));
        }
    }

    fn cycle_portfolio_share_account(&mut self) -> bool {
        let accounts = self.portfolio_share_accounts();
        if accounts.is_empty() {
            return false;
        }
        let position = self
            .portfolio_share_account
            .and_then(|id| accounts.iter().position(|candidate| *candidate == id))
            .unwrap_or(0);
        let account = accounts[(position + 1) % accounts.len()];
        self.portfolio_share_account = Some(account);
        self.portfolio_share_security = self.portfolio_share_securities(account).first().copied();
        self.refresh_portfolio_shares_dialog();
        true
    }

    fn cycle_portfolio_share_security(&mut self) -> bool {
        let Some(account) = self.portfolio_share_account else {
            return false;
        };
        let securities = self.portfolio_share_securities(account);
        if securities.is_empty() {
            return false;
        }
        let position = self
            .portfolio_share_security
            .and_then(|id| securities.iter().position(|candidate| *candidate == id))
            .unwrap_or(0);
        self.portfolio_share_security = Some(securities[(position + 1) % securities.len()]);
        self.refresh_portfolio_shares_dialog();
        true
    }

    fn portfolio_shares_control(&mut self, index: usize) -> bool {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index));
        match id {
            Some(1549) => {
                self.focus_template_control(index);
                self.cycle_portfolio_share_account()
            }
            Some(1550) => {
                self.focus_template_control(index);
                self.cycle_portfolio_share_security()
            }
            Some(2132) => self.focus_template_control(index),
            _ => self.focus_template_control(index),
        }
    }

    fn focus_template_control(&mut self, index: usize) -> bool {
        if let Some(dialog) = self.template.as_mut() {
            dialog.toggle(index);
            true
        } else {
            false
        }
    }

    fn portfolio_shares_button(&mut self, index: usize) -> Option<bool> {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index))?;
        if id == 1 {
            Some(self.portfolio_shares_confirm())
        } else {
            None
        }
    }

    pub(super) fn portfolio_shares_confirm(&mut self) -> bool {
        let Some((account_id, security_id, current)) = self.portfolio_share_pair() else {
            self.status = "Scegliere un conto e un investimento con quote positive.".into();
            return true;
        };
        let raw = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(2132))
            .unwrap_or_default();
        let Some(new_shares) = crate::money::parse_decimal(&raw) else {
            self.status = "Quantità non valida: scrivere un numero di quote.".into();
            return true;
        };
        if !new_shares.is_finite() || new_shares <= 0.0 {
            self.status = "La quantità deve essere un numero maggiore di zero.".into();
            return true;
        }
        if (new_shares - current).abs() < 1e-9 {
            self.status = "Le quote non sono cambiate.".into();
            return true;
        }
        if current <= 1e-9 {
            self.status = "La posizione non ha quote da modificare.".into();
            return true;
        }
        let ratio = new_shares / current;
        let account_name = self
            .app
            .accounts
            .iter()
            .find(|account| account.id == account_id)
            .map(|account| account.name.clone())
            .unwrap_or_default();
        let symbol = self
            .securities
            .iter()
            .find(|security| security.id == security_id)
            .map(|security| security.symbol.clone())
            .unwrap_or_default();
        let old_text = Self::shares_text(current);
        let new_text = Self::shares_text(new_shares);
        let mut tx = InvestmentTx::new(
            account_id,
            security_id,
            chrono::Local::now().date_naive(),
            InvestKind::Split,
        );
        tx.shares = ratio;
        tx.memo = format!("Cambio quote: {old_text} → {new_text}");
        match self.app.save_investment(tx) {
            Ok(_) => {
                self.template = None;
                self.security = None;
                self.reload();
                self.status =
                    format!("Quote cambiate: {old_text} → {new_text} ({symbol}, {account_name}).");
                true
            }
            Err(err) => {
                self.status = format!("Cambio quote non salvato: {err}");
                true
            }
        }
    }

    fn shares_text(value: f64) -> String {
        if !value.is_finite() {
            return "—".into();
        }
        let mut text = format!("{value:.4}");
        while text.contains('.') && text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text.replace('.', ",")
    }

    /// Posizioni del portafoglio nell'ordine mostrato dai due dialoghi
    /// originali: conto, poi titolo. È la stessa lista per la scelta (18437)
    /// e per la conferma (25608), così l'indice selezionato significa la
    /// stessa posizione nelle due finestre.
    fn portfolio_positions(&self) -> Vec<PortfolioPosition> {
        let mut positions: Vec<PortfolioPosition> = self
            .holdings
            .iter()
            .filter(|holding| holding.holding.shares.abs() > 1e-9)
            .map(|holding| PortfolioPosition {
                account_id: holding.holding.account_id,
                security_id: holding.holding.security_id,
                account_name: holding.account_name.clone(),
                symbol: holding.symbol.clone(),
                name: holding.name.clone(),
                shares: holding.holding.shares,
            })
            .collect();
        positions.sort_by(|a, b| {
            a.account_name
                .to_lowercase()
                .cmp(&b.account_name.to_lowercase())
                .then(a.symbol.to_lowercase().cmp(&b.symbol.to_lowercase()))
        });
        positions
    }

    fn portfolio_position_rows(positions: &[PortfolioPosition]) -> Vec<String> {
        positions
            .iter()
            .map(|position| {
                format!(
                    "{} · {} · {} quote",
                    position.account_name,
                    position.symbol,
                    Self::shares_text(position.shares)
                )
            })
            .collect()
    }

    fn portfolio_delete_index(&self, account_id: i64, security_id: i64) -> Option<usize> {
        self.portfolio_positions().iter().position(|position| {
            position.account_id == account_id && position.security_id == security_id
        })
    }

    /// Apre la scelta dell'investimento da eliminare (18437). La lista è
    /// quella vera del portafoglio: conto, titolo e quote del libro a lotti.
    pub(super) fn open_portfolio_delete(&mut self) -> bool {
        let positions = self.portfolio_positions();
        if positions.is_empty() {
            self.status =
                "Nessuna posizione in portafoglio: non c'è un investimento da eliminare.".into();
            return true;
        }
        let selected = self
            .portfolio_delete_account
            .zip(self.portfolio_delete_security)
            .and_then(|(account, security)| self.portfolio_delete_index(account, security))
            .or_else(|| {
                self.invest_selected.and_then(|account| {
                    positions
                        .iter()
                        .position(|position| position.account_id == account)
                })
            })
            .unwrap_or(0);
        if !self.open_wired_template_id(18437) {
            return false;
        }
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_list_rows(2032, &Self::portfolio_position_rows(&positions));
            dialog.select_list_row(2032, selected);
        }
        let position = &positions[selected];
        self.portfolio_delete_account = Some(position.account_id);
        self.portfolio_delete_security = Some(position.security_id);
        self.refresh_portfolio_delete_summary();
        true
    }

    /// Riepilogo della posizione scelta nel riquadro 2111: conto, titolo e
    /// quote lette dal modello, non un testo fisso.
    pub(super) fn refresh_portfolio_delete_summary(&mut self) {
        let Some(row) = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(2032))
        else {
            return;
        };
        let positions = self.portfolio_positions();
        let Some(position) = positions.get(row) else {
            return;
        };
        let summary = format!(
            "{} · {} — {} quote",
            position.account_name,
            position.symbol,
            Self::shares_text(position.shares)
        );
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(2111, summary);
        }
    }

    fn portfolio_delete_control(&mut self, index: usize) -> bool {
        if let Some(dialog) = self.template.as_mut() {
            dialog.focus_control(index);
            true
        } else {
            false
        }
    }

    fn portfolio_delete_pick(&mut self, index: usize, row: usize) -> bool {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index));
        if id != Some(2032) {
            return false;
        }
        let selected = self
            .template
            .as_mut()
            .map(|dialog| dialog.select_list_row(2032, row))
            .unwrap_or(false);
        if !selected {
            return false;
        }
        self.refresh_portfolio_delete_summary();
        true
    }

    /// OK della scelta: passa alla conferma originale 25608 con la stessa
    /// posizione selezionata e il riepilogo letto dal modello.
    pub(super) fn portfolio_delete_select_confirm(&mut self) -> bool {
        let Some(row) = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(2032))
        else {
            self.status = "Scegliere un investimento dall'elenco.".into();
            return true;
        };
        let positions = self.portfolio_positions();
        let Some(position) = positions.get(row).cloned() else {
            self.status =
                "L'investimento scelto non è più nel portafoglio: riaprire la finestra.".into();
            return true;
        };
        self.portfolio_delete_account = Some(position.account_id);
        self.portfolio_delete_security = Some(position.security_id);
        if !self.open_wired_template_id(25608) {
            return false;
        }
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_list_rows(2032, &Self::portfolio_position_rows(&positions));
            dialog.select_list_row(2032, row);
        }
        self.refresh_portfolio_delete_summary();
        true
    }

    /// Conferma dell'eliminazione: rimuove la posizione dal libro (aperture,
    /// movimenti e operazioni di registro collegate) in una sola transazione.
    /// Il titolo resta in anagrafica: può essere usato da altri conti.
    pub(super) fn portfolio_delete_confirm(&mut self) -> bool {
        let Some(row) = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(2032))
        else {
            self.status =
                "Scegliere un investimento dall'elenco: nessuna posizione selezionata.".into();
            return true;
        };
        let positions = self.portfolio_positions();
        let Some(position) = positions.get(row).cloned() else {
            self.status =
                "L'investimento scelto non è più nel portafoglio: nessuna modifica.".into();
            return true;
        };
        if !self
            .app
            .portfolio_position_exists(position.account_id, position.security_id)
        {
            self.status = "L'investimento scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        }
        let label = format!("{} ({})", position.name, position.symbol);
        let account = position.account_name.clone();
        match self
            .app
            .delete_portfolio_position(position.account_id, position.security_id)
        {
            Ok((movements, openings)) => {
                self.template = None;
                self.security = None;
                self.portfolio_delete_account = None;
                self.portfolio_delete_security = None;
                self.reload();
                self.status = format!(
                    "Investimento eliminato: {label} dal conto {account} ({movements} movimenti, {openings} aperture)."
                );
                true
            }
            Err(err) => {
                self.status = format!("Eliminazione non eseguita: {err}");
                true
            }
        }
    }

    /// Apre «Conti» del portafoglio (25604). Non c'è OK/Cancel nel dump:
    /// inclusione e ordine si salvano subito, come le impostazioni originali.
    pub(super) fn open_portfolio_accounts(&mut self) -> bool {
        if !self.open_wired_template_id(25604) {
            return false;
        }
        self.refresh_portfolio_accounts_dialog();
        if super::investimenti::portfolio_accounts_ordered(self).is_empty() {
            self.status = "Nessun conto investimenti: usare Nuovo conto... per crearne uno.".into();
        }
        true
    }

    /// Righe del dialogo: conto vero, casella di inclusione e ordine salvato.
    pub(super) fn refresh_portfolio_accounts_dialog(&mut self) {
        let accounts = super::investimenti::portfolio_accounts_ordered(self);
        self.portfolio_accounts_ids = accounts.iter().map(|account| account.id).collect();
        let excluded = self.portfolio_excluded_accounts();
        let rows: Vec<String> = accounts
            .iter()
            .map(|account| {
                let mark = if excluded.contains(&account.id) {
                    "[ ]"
                } else {
                    "[x]"
                };
                format!("{mark} {}", account.name)
            })
            .collect();
        let selected = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(1005));
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_list_rows(1005, &rows);
            if !rows.is_empty() {
                dialog.select_list_row(1005, selected.unwrap_or(0).min(rows.len() - 1));
            }
        }
    }

    fn portfolio_excluded_accounts(&self) -> Vec<i64> {
        self.app
            .db
            .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
            .unwrap_or_default()
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect()
    }

    /// Include o esclude un conto con una sola scrittura atomica. La riga
    /// viene ricontrollata contro il modello: se è sparita non si scrive.
    fn portfolio_accounts_toggle(&mut self, row: usize) -> bool {
        let Some(id) = self.portfolio_accounts_ids.get(row).copied() else {
            self.status = "Il conto scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        let Some(name) = self
            .app
            .accounts
            .iter()
            .find(|account| account.id == id && account.kind == AccountKind::Investment)
            .map(|account| account.name.clone())
        else {
            self.status = "Il conto scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        let mut excluded = self.portfolio_excluded_accounts();
        let was_included = !excluded.contains(&id);
        if was_included {
            excluded.push(id);
        } else {
            excluded.retain(|candidate| *candidate != id);
        }
        excluded.sort_unstable();
        excluded.dedup();
        let value = excluded
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if let Err(err) = self
            .app
            .db
            .set_setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING, &value)
        {
            self.status = format!("Inclusione non salvata: {err}");
            return true;
        }
        self.refresh_portfolio_accounts_dialog();
        if let Some(dialog) = self.template.as_mut() {
            dialog.select_list_row(1005, row);
        }
        self.status = format!(
            "Conto «{name}» {} dal portafoglio.",
            if was_included { "escluso" } else { "incluso" }
        );
        true
    }

    pub(super) fn portfolio_accounts_toggle_selected(&mut self) -> bool {
        let Some(row) = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(1005))
        else {
            self.status = "Scegliere un conto dall'elenco: nessuna modifica.".into();
            return true;
        };
        self.portfolio_accounts_toggle(row)
    }

    fn portfolio_accounts_move(&mut self, delta: i32) -> bool {
        let Some(row) = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(1005))
        else {
            self.status = "Scegliere un conto dall'elenco: nessuno spostamento.".into();
            return true;
        };
        let Some(id) = self.portfolio_accounts_ids.get(row).copied() else {
            self.status = "Il conto scelto non è più nell'archivio: nessuno spostamento.".into();
            return true;
        };
        let accounts = super::investimenti::portfolio_accounts_ordered(self);
        if accounts.is_empty() {
            self.status = "Nessun conto investimenti da spostare.".into();
            return true;
        }
        let Some(current) = accounts.iter().position(|account| account.id == id) else {
            self.status = "Il conto scelto non è più nell'archivio: nessuno spostamento.".into();
            return true;
        };
        let row = current;
        let target = row as i32 + delta;
        if target < 0 {
            self.status = "Il conto è già il primo dell'elenco.".into();
            return true;
        }
        if target >= accounts.len() as i32 {
            self.status = "Il conto è già l'ultimo dell'elenco.".into();
            return true;
        }
        let mut ids: Vec<i64> = accounts.iter().map(|account| account.id).collect();
        ids.swap(row, target as usize);
        let value = ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if let Err(err) = self
            .app
            .db
            .set_setting(super::investimenti::PORTFOLIO_ORDER_SETTING, &value)
        {
            self.status = format!("Ordine dei conti non salvato: {err}");
            return true;
        }
        self.refresh_portfolio_accounts_dialog();
        if let Some(dialog) = self.template.as_mut() {
            dialog.select_list_row(1005, target as usize);
        }
        self.status = format!(
            "Conto «{}» spostato {}.",
            accounts[row].name,
            if delta < 0 { "su" } else { "giù" }
        );
        true
    }

    fn portfolio_accounts_sort(&mut self) -> bool {
        let selected_id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.selected_list_row(1005))
            .and_then(|row| self.portfolio_accounts_ids.get(row).copied());
        let mut accounts = super::investimenti::portfolio_accounts_ordered(self);
        if accounts.is_empty() {
            self.status = "Nessun conto investimenti da ordinare.".into();
            return true;
        }
        accounts.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.name.cmp(&b.name))
        });
        let ids: Vec<i64> = accounts.iter().map(|account| account.id).collect();
        let value = ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if let Err(err) = self
            .app
            .db
            .set_setting(super::investimenti::PORTFOLIO_ORDER_SETTING, &value)
        {
            self.status = format!("Ordine dei conti non salvato: {err}");
            return true;
        }
        let target = selected_id
            .and_then(|id| accounts.iter().position(|account| account.id == id))
            .unwrap_or(0);
        self.refresh_portfolio_accounts_dialog();
        if let Some(dialog) = self.template.as_mut() {
            dialog.select_list_row(1005, target);
        }
        self.status = "Conti ordinati per nome.".into();
        true
    }

    /// «Nuovo conto...»: chiude il dialogo (il modulo si disegna sotto di
    /// esso) e apre il modulo vero; al salvataggio il dialogo si riapre.
    fn portfolio_accounts_new(&mut self) -> bool {
        self.portfolio_accounts_reopen = true;
        self.template = None;
        self.security = None;
        self.open_form(FormKind::AccountNew, 3);
        self.status =
            "Nuovo conto investimenti: al salvataggio si riapre Conti del portafoglio.".into();
        true
    }

    fn portfolio_accounts_button(&mut self, index: usize) -> Option<bool> {
        let id = {
            let dialog = self.template.as_ref()?;
            if dialog.template_id() != 25604 || !dialog.is_wired() {
                return None;
            }
            dialog.control_id(index)?
        };
        match id {
            1028 => Some(self.portfolio_accounts_new()),
            2109 => Some(self.portfolio_accounts_move(-1)),
            2110 => Some(self.portfolio_accounts_move(1)),
            1027 => Some(self.portfolio_accounts_sort()),
            _ => None,
        }
    }

    fn portfolio_accounts_control(&mut self, index: usize) -> bool {
        if let Some(dialog) = self.template.as_mut() {
            dialog.focus_control(index);
            true
        } else {
            false
        }
    }

    fn portfolio_accounts_pick(&mut self, index: usize, row: usize) -> bool {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index));
        if id != Some(1005) {
            return false;
        }
        self.portfolio_accounts_toggle(row)
    }

    fn portfolio_delete_button(&mut self, index: usize) -> Option<bool> {
        let template_id = self.template.as_ref().map(|dialog| dialog.template_id())?;
        if !self
            .template
            .as_ref()
            .map(|dialog| dialog.is_wired())
            .unwrap_or(false)
        {
            return None;
        }
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index))?;
        if id != 1 {
            return None;
        }
        Some(if template_id == 18437 {
            self.portfolio_delete_select_confirm()
        } else {
            self.portfolio_delete_confirm()
        })
    }

    /// Primo passo originale del wizard investimenti (`mpport:25600`):
    /// sceglie se creare un conto o una posizione. Su un archivio senza conti
    /// titoli è la porta d'ingresso, non un vicolo cieco.
    pub(super) fn open_investment_choice(&mut self) -> bool {
        if !self.open_wired_template_id(25600) {
            return false;
        }
        self.set_investment_choice(true);
        true
    }

    fn set_investment_choice(&mut self, new_account: bool) {
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_checked_by_id(2028, new_account);
            dialog.set_checked_by_id(2029, !new_account);
        }
    }

    fn investment_choice_control(&mut self, index: usize) -> bool {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index));
        match id {
            Some(2028) => {
                self.set_investment_choice(true);
                true
            }
            Some(2029) => {
                self.set_investment_choice(false);
                true
            }
            _ => {
                if let Some(dialog) = self.template.as_mut() {
                    dialog.toggle(index);
                    true
                } else {
                    false
                }
            }
        }
    }

    pub(super) fn investment_choice_advance(&mut self) -> bool {
        let new_account = self
            .template
            .as_ref()
            .map(|dialog| dialog.checked_by_id(2028))
            .unwrap_or(true);
        self.template = None;
        if new_account {
            // Il modulo conto parte già sul tipo «Investimenti».
            self.open_form(FormKind::AccountNew, 3);
        } else {
            // La posizione può creare da sola conto e titolo mancanti.
            self.open_form(FormKind::HoldingEdit, 0);
        }
        true
    }

    fn investment_choice_button(&mut self, index: usize) -> Option<bool> {
        let id = self
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_id(index))?;
        if id == 1 {
            Some(self.investment_choice_advance())
        } else {
            None
        }
    }

    pub(super) fn activate(&mut self, act: Act) -> bool {
        // La guida è modale e si prende tutti i comandi finché è aperta.
        if let Some(done) = self.setup_intercept(act) {
            return done;
        }
        // Un clic sulla pagina toglie il fuoco al pannello d'inserimento,
        // tranne quando il clic è proprio su uno dei suoi campi.
        if self.page == Page::Register && !matches!(act, Act::EntryFocus(_) | Act::EntrySave) {
            self.register_entry.focus = None;
        }
        // Qualsiasi comando diverso dalla linguetta chiude il menu a discesa.
        if self.altro_menu && !matches!(act, Act::AltroMenu) {
            self.altro_menu = false;
        }
        // Il sottomenu dei conti resta aperto solo mentre lo si usa.
        if self.account_sort_menu && !matches!(act, Act::AccountSort | Act::AccountSortBy(_)) {
            self.account_sort_menu = false;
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
                let caption = wide("Cifra");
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
                self.account_sort_menu = !self.account_sort_menu;
                true
            }
            Act::AccountSortBy(index) => {
                self.account_sort = index.min(2);
                let _ = self
                    .app
                    .db
                    .set_setting("account_sort", &self.account_sort.to_string());
                self.account_sort_menu = false;
                self.status = format!(
                    "Conti ordinati per {}.",
                    ["nome", "saldo", "istituto"][self.account_sort]
                );
                true
            }
            Act::Forecast => self.open_forecast(),
            Act::ForecastToggle => {
                self.forecast_view = match self.forecast_view {
                    ForecastView::Compact => ForecastView::Full,
                    _ => ForecastView::Compact,
                };
                let _ = self
                    .app
                    .db
                    .set_setting(FORECAST_VIEW_SETTING, self.forecast_view.key());
                self.open_forecast()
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
                // Rendiconti riapre sempre il selettore, anche quando si
                // arriva da un'altra pagina. Il comando deve restare
                // raggiungibile anche dal dettaglio mensile, che non ha la
                // barra dei comandi del rendiconto.
                if page == Page::Reports {
                    self.reports.open = None;
                    self.scroll = 0;
                    // Si entra dall'area, non da un rendiconto: il selettore
                    // riparte dal primo gruppo, come la cattura. Restando
                    // nell'area, invece, il gruppo aperto non cambia.
                    if self.page != Page::Reports {
                        self.reports.gruppo = 0;
                    }
                }
                if page != self.page {
                    self.navigate(page);
                }
                true
            }
            Act::ViewMode(mode) => {
                let mode = mode.min(2);
                if mode != self.app.view_mode {
                    self.app.view_mode = mode;
                    let _ = self.app.db.set_setting("view_mode", &mode.to_string());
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
                let id = self.tx_selected_id.or_else(|| {
                    self.transactions
                        .get(self.tx_selected)
                        .map(|row| row.tx.account_id)
                });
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
                self.scroll = 0;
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
                if self.reports.gruppo == 6 {
                    // Nel gruppo «Preferiti» la riga scelta non è una voce del
                    // catalogo ma il rendiconto salvato a cui punta.
                    let preferiti = rendiconti::preferiti::lista(self);
                    match preferiti.get(self.reports.scelte[6]) {
                        Some(scelto) => {
                            self.reports.open = Some((scelto.gruppo, scelto.voce));
                            self.reports.view =
                                rendiconti::default_view(scelto.gruppo, scelto.voce);
                            self.reports.filter = rendiconti::Filter::All;
                        }
                        None => {
                            self.status = "Nessun rendiconto preferito da aprire.".into();
                        }
                    }
                } else if rendiconti::quante(self.reports.gruppo) == 0 {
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
                // Il pulsante toglie la voce scelta dal gruppo «Preferiti» e
                // lascia la lista nel database: e` l'unico posto in cui un
                // rendiconto salvato si cancella.
                let indice = self.reports.scelte[6];
                match rendiconti::preferiti::elimina(self, indice) {
                    Some(tolto) => {
                        // Il nome è quello salvato: un mensile non cambia
                        // etichetta perché è passato un mese.
                        let titolo = tolto.titolo.clone();
                        let resta = rendiconti::preferiti::lista(self).len();
                        self.reports.scelte[6] =
                            self.reports.scelte[6].min(resta.saturating_sub(1));
                        self.status =
                            format!("Rendiconto \u{ab}{titolo}\u{bb} tolto dai preferiti.");
                    }
                    None => {
                        self.status = "Nessun rendiconto preferito da eliminare.".into();
                    }
                }
                true
            }
            Act::ReportRange => {
                self.reports.range_menu = !self.reports.range_menu;
                true
            }
            Act::ReportRangePick(index) => {
                rendiconti::pick_range(self, index);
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
                // Ogni scheda riparte dalla prima riga: uno scorrimento fatto
                // su un elenco lungo non deve aprire l'altra scheda a metà.
                self.scroll = 0;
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
                self.schedule_filter =
                    ((self.schedule_filter as i32 + delta).rem_euclid(3)) as usize;
                self.scroll = 0;
                true
            }
            Act::CalendarMonth(delta) => {
                self.shift_calendar_month(delta);
                true
            }
            Act::CalendarToday => {
                let today = crate::model::today();
                self.calendar_month = today.format("%Y-%m").to_string();
                self.calendar_day = Some(today);
                true
            }
            Act::CalendarDay(date) => {
                self.calendar_day = Some(date);
                true
            }
            Act::CalendarRegister(series) => {
                self.open_form(FormKind::ScheduledPay, series);
                true
            }
            Act::CalendarEdit(series) => {
                self.open_form(FormKind::ScheduledNew, series);
                true
            }
            Act::BeneficiaryFilter(index) => {
                self.beneficiary_filter = index.min(2);
                self.beneficiary_selected = self
                    .beneficiaries
                    .iter()
                    .position(|row| match self.beneficiary_filter {
                        1 => !row.spent.is_zero(),
                        2 => !row.received.is_zero(),
                        _ => true,
                    })
                    .unwrap_or(0);
                self.scroll = 0;
                true
            }
            Act::BeneficiarySelect(index) => {
                if index < self.beneficiaries.len() {
                    self.beneficiary_selected = index;
                }
                true
            }
            Act::BeneficiaryOpen => {
                if let Some(row) = self.selected_beneficiary().cloned() {
                    self.tx_filter = row.name;
                    self.tx_account = None;
                    self.reload_transactions();
                    self.navigate(Page::Transactions);
                }
                true
            }
            Act::BeneficiarySchedule => {
                let name = self
                    .selected_beneficiary()
                    .map(|row| row.name.clone())
                    .unwrap_or_default();
                self.open_form(FormKind::ScheduledNew, 0);
                if let Some(form) = self.form.as_mut() {
                    if let Some(field) = form.fields.get_mut(1) {
                        field.value = name;
                    }
                }
                true
            }
            Act::DebtStrategy(index) => {
                self.debt_strategy = index.min(1);
                self.scroll = 0;
                true
            }
            Act::DebtOpen(account_id) => {
                let loan = self
                    .app
                    .accounts
                    .iter()
                    .find(|account| account.id == account_id)
                    .map(|account| account.kind == AccountKind::Loan)
                    .unwrap_or(false);
                if loan {
                    self.loan_account = Some(account_id);
                    self.navigate(Page::Loans);
                } else {
                    self.account = Some(account_id);
                    self.navigate(Page::Register);
                }
                true
            }
            Act::ScenarioHorizon(index) => {
                self.scenario_horizon = index.min(2);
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
                                self.status =
                                    format!("Annullata l'eliminazione di «{}».", tx.payee);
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
                        .and_then(|id| {
                            self.transactions
                                .iter()
                                .find(|row| row.tx.id == id)
                                .cloned()
                        })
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
                        Ok(()) => {
                            self.status =
                                format!("Operazione del {} eliminata", date_it(view.tx.date))
                        }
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
                        let all = self
                            .app
                            .db
                            .transactions(&TxFilter::default())
                            .unwrap_or_default();
                        let in_use = all
                            .iter()
                            .any(|v| v.tx.category_id == Some(self.cat_selected))
                            || self
                                .scheduled
                                .iter()
                                .any(|s| s.category_id == Some(self.cat_selected));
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
            Act::SecurityWizard => self.start_security_wizard(),
            Act::TradeNew => {
                if !self
                    .app
                    .accounts
                    .iter()
                    .any(|account| account.kind == AccountKind::Investment)
                    && self.open_investment_choice()
                {
                    return true;
                }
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
                    self.status =
                        "Creare un conto investimenti prima di registrare una posizione.".into();
                    return true;
                }
                self.open_form(FormKind::HoldingEdit, id);
                true
            }
            Act::LoanEdit => {
                let target = if self.loan_account.is_some() { 0 } else { -1 };
                self.open_form(FormKind::LoanTerms, target);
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
                    _ => {
                        // Il conto esiste ma le condizioni non si leggono: si
                        // apre il modulo su quel conto, non una creazione
                        // anonima che potrebbe scrivere sul prestito sbagliato.
                        let target = if self.loan_account.is_some() { 0 } else { -1 };
                        self.open_form(FormKind::LoanTerms, target)
                    }
                }
                true
            }
            Act::LoanNew => {
                self.loan_modify_full = false;
                // Il primo passo del wizard prestito è il dialogo originale
                // 12324; la sequenza 1A.1 prosegue su 12325 e sui template
                // del calcolo fino alla scrittura del piano.
                self.open_fase1a(12324);
                true
            }
            Act::LoanWizard => {
                let opened = self.open_loan_modify();
                self.loan_modify_full = false;
                opened
            }
            Act::LoanModify => {
                // Anche il comando «Modifica prestito...» è visibile prima
                // che l'utente scelga una riga: senza selezione parte dal
                // primo prestito, come già fa la rettifica dei saldi.
                if self.loan_account.is_none() {
                    self.loan_account = self
                        .app
                        .accounts
                        .iter()
                        .find(|account| account.kind == AccountKind::Loan)
                        .map(|account| account.id);
                }
                self.open_loan_modify()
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
                if kind == 2 {
                    return self.open_loan_balance_dialog();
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
            Act::PortfolioGrouping => self.open_portfolio_grouping(),
            Act::PortfolioShares => self.open_portfolio_shares(),
            Act::PortfolioDelete => self.open_portfolio_delete(),
            Act::PortfolioAccounts => self.open_portfolio_accounts(),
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
                    self.register_selected_id
                        .or_else(|| self.register.first().map(|view| view.tx.id))
                } else {
                    self.tx_selected_id
                        .or_else(|| self.transactions.first().map(|view| view.tx.id))
                        .or_else(|| {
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
                self.open_report_print_dialog();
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
                self.open_password_dialog();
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
                                if paid {
                                    "segnata come incassata"
                                } else {
                                    "riaperta"
                                }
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
                    .add_filter("Archivio Cifra", &["db", "mny", "mbf"])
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
                    "Il servizio «{service}» non è disponibile: Cifra lavora su un archivio locale e non si connette a Internet."
                ));
                unsafe {
                    MessageBoxW(0, body.as_ptr(), wide("Cifra").as_ptr(), 0x0000_0030);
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
                    "{topic}\n\nLa Guida in linea completa è disponibile con F1 o dal menu ? > Guida in linea di Cifra."
                ));
                unsafe {
                    MessageBoxW(
                        0,
                        body.as_ptr(),
                        wide("Guida di Cifra").as_ptr(),
                        0x0000_0040,
                    );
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
                    match self
                        .app
                        .db
                        .set_setting(products::SETTING_KEY, &products::to_json(&self.products))
                    {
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
                    match self
                        .app
                        .db
                        .set_setting(planning::SETTING_KEY, &planning::to_json(&self.plans))
                    {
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
                self.invest_focus = true;
                true
            }
            Act::PrintPage => {
                match self.page {
                    Page::Register | Page::Reports | Page::Budget => {
                        self.open_form(FormKind::PrintPreview, 0)
                    }
                    _ => {
                        self.status =
                            "La stampa è disponibile per registro, rendiconti e fatture.".into();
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
                    .set_title("Apri archivio Cifra")
                    .add_filter("File di Cifra", &["mny", "mbf"])
                    .add_filter("Archivio della replica", &["db"])
                    .pick_file()
                {
                    self.open_archive_path(&path);
                }
                true
            }
            Act::ImportQif => {
                self.open_import_picker();
                true
            }
            Act::ImportQifChoose => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Importa operazioni QIF")
                    .add_filter("QIF", &["qif"])
                    .pick_file()
                {
                    self.template = None;
                    self.import_qif_path(&path);
                }
                true
            }
            Act::ExportQif => {
                let path = crate::storage::data_dir().join("operazioni.qif");
                match crate::qif::export(&self.app.db, &path, None) {
                    Ok(count) => {
                        self.status = format!("Esportate {count} operazioni in {}", path.display())
                    }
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
                // Con un rendiconto aperto il comando «Aggiungi a preferiti»
                // salva il rendiconto nel gruppo «Preferiti», che è dove
                // l'originale lo ritrova; senza rendiconto aperto resta il
                // preferito di pagina.
                if let Some((gruppo, voce)) = self.reports.open {
                    let titolo = rendiconti::preferiti::titolo(gruppo, voce);
                    match rendiconti::preferiti::posizione(self, gruppo, voce) {
                        Some(indice) => {
                            rendiconti::preferiti::elimina(self, indice);
                            self.status = format!("Rendiconto «{titolo}» tolto dai Preferiti.");
                        }
                        None => {
                            rendiconti::preferiti::aggiungi(self, gruppo, voce);
                            self.status = format!("Rendiconto «{titolo}» aggiunto ai Preferiti.");
                        }
                    }
                    return true;
                }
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
            Act::TemplateOpen(id) if matches!(id, 12413 | 12414) => self.open_forecast_id(id),
            Act::TemplateOpen(25600) => self.open_investment_choice(),
            Act::TemplateOpen(25605) => self.open_portfolio_sort(),
            Act::TemplateOpen(25606) => self.open_portfolio_grouping(),
            Act::TemplateOpen(25615) => self.open_portfolio_shares(),
            Act::TemplateOpen(id) if fase1a::handles(id) => self.open_fase1a(id),
            Act::TemplateOpen(id) => self.open_template_id(id),
            Act::TemplateOpenIndex(index) => self.open_template_index(index),
            Act::TemplateClose => {
                self.template = None;
                self.security = None;
                self.loan_pending = None;
                self.loan_wizard = None;
                true
            }
            Act::LoanWizardBack => self.fase1a_back(),
            Act::LoanWizardNext => self.fase1a_confirm(),
            Act::TemplateButton(index) => {
                // Fine del riepilogo prestito: il pulsante del footer non è un
                // controllo del template, quindi arriva qui con un indice
                // convenzionale e deve applicare il piano in attesa.
                if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(12346) {
                    return self.loan_rate_apply();
                }
                if let Some(done) = self.fase1a_button(index) {
                    return done;
                }
                // «Avanti >» della 12345: apre il passo scelto con il radio,
                // come il pulsante del footer originale.
                let mut loan_next = None;
                if let Some(dialog) = self.template.as_ref() {
                    if dialog.template_id() == 12345 && dialog.is_wired() && index == 1 {
                        loan_next = [1063, 1064, 1065]
                            .into_iter()
                            .find(|id| dialog.checked_by_id(*id));
                    }
                }
                if let Some(choice) = loan_next {
                    return match choice {
                        1063 => self.open_loan_payment_dialog(),
                        1064 => self.open_loan_rate_dialog(),
                        _ => self.open_loan_rename_dialog(),
                    };
                }
                if matches!(
                    self.template.as_ref().map(|dialog| dialog.template_id()),
                    Some(12345) | Some(16168) | Some(16169)
                ) {
                    if let Some(done) = self.loan_modify_button(index) {
                        return done;
                    }
                }
                if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25600) {
                    if let Some(done) = self.investment_choice_button(index) {
                        return done;
                    }
                }
                if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25605) {
                    if let Some(done) = self.portfolio_sort_button(index) {
                        return done;
                    }
                }
                if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25606) {
                    if let Some(done) = self.portfolio_grouping_button(index) {
                        return done;
                    }
                }
                if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25615) {
                    if let Some(done) = self.portfolio_shares_button(index) {
                        return done;
                    }
                }
                if matches!(
                    self.template.as_ref().map(|dialog| dialog.template_id()),
                    Some(18437) | Some(25608)
                ) {
                    if let Some(done) = self.portfolio_delete_button(index) {
                        return done;
                    }
                }
                if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25604) {
                    if let Some(done) = self.portfolio_accounts_button(index) {
                        return done;
                    }
                }
                let press = self
                    .template
                    .as_mut()
                    .and_then(|dialog| dialog.press(index));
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
                if matches!(
                    self.template.as_ref().map(|dialog| dialog.template_id()),
                    Some(12345) | Some(12348) | Some(16168)
                ) {
                    self.loan_modify_control(index)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25600) {
                    self.investment_choice_control(index)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25605) {
                    self.portfolio_sort_control(index)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25606) {
                    self.portfolio_grouping_control(index)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25615) {
                    self.portfolio_shares_control(index)
                } else if matches!(
                    self.template.as_ref().map(|dialog| dialog.template_id()),
                    Some(18437) | Some(25608)
                ) {
                    self.portfolio_delete_control(index)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25604) {
                    self.portfolio_accounts_control(index)
                } else if let Some(dialog) = self.template.as_mut() {
                    dialog.toggle(index);
                    true
                } else {
                    false
                }
            }
            Act::TemplateListItem(index, row) => {
                if matches!(
                    self.template.as_ref().map(|dialog| dialog.template_id()),
                    Some(18437) | Some(25608)
                ) {
                    self.portfolio_delete_pick(index, row)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(25604) {
                    self.portfolio_accounts_pick(index, row)
                } else if self.template.as_ref().map(|dialog| dialog.template_id()) == Some(12340) {
                    let picked = self
                        .template
                        .as_mut()
                        .is_some_and(|dialog| dialog.pick_combo_list_item(index, row));
                    if picked {
                        self.after_loan_combo_pick();
                    }
                    picked
                } else {
                    false
                }
            }
            Act::RegisterSelect(index) => {
                self.register_focus = true;
                self.register_selected = index;
                self.register_selected_id = self.register.get(index).map(|row| row.tx.id);
                true
            }
            Act::RegisterSort(column) => {
                // Il primo clic su una colonna ordina in modo crescente; dal
                // secondo in poi si inverte, come nell'originale.
                self.register_sort = if !self.register_sort_clicked {
                    self.register_sort_clicked = true;
                    (column, true)
                } else if self.register_sort.0 == column {
                    (column, !self.register_sort.1)
                } else {
                    (column, true)
                };
                self.sort_register();
                let visible = ((522 - REGISTER_TOP) / ROW_HEIGHT).max(1) as usize;
                let first = self
                    .register_selected
                    .saturating_sub(visible.saturating_sub(1));
                self.scroll = first as i32 * ROW_HEIGHT;
                true
            }
            Act::ToggleEntry => {
                // La voce «Mostra moduli operazione» apre e chiude il pannello
                // di inserimento del registro.
                self.show_entry = !self.show_entry;
                self.show_checks = self.show_entry;
                self.show_modules = self.show_entry;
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
                self.portfolio_accounts_reopen = false;
                self.form = None;
                true
            }
            Act::FocusSearch => {
                self.search_focus = true;
                true
            }
            Act::AccountFilter => {
                let mut options: Vec<Option<i64>> = std::iter::once(None)
                    .chain(self.app.accounts.iter().map(|a| Some(a.id)))
                    .collect();
                let at = options
                    .iter()
                    .position(|v| *v == self.tx_account)
                    .unwrap_or(0);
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
                let next = if self.app.settings_currency == "EUR" {
                    "ITL"
                } else {
                    "EUR"
                };
                self.app.settings_currency = next.to_string();
                let _ = self.app.db.set_setting("currency", next);
                self.status = format!("Valuta di visualizzazione: {}", next);
                true
            }
            Act::ExportCsv => {
                let path = crate::storage::data_dir().join("operazioni.csv");
                match self.app.db.export_csv(&path) {
                    Ok(count) => {
                        self.status = format!("Esportate {count} operazioni in {}", path.display())
                    }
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
                // La finestra ha un vero OK: si apre cablata, così Invio e il
                // pulsante chiudono il dialogo invece di mostrare l'avviso
                // della conferma spenta.
                if self.open_wired_template_id(12000) {
                    // I due STATIC con `%1` della finestra originale: senza i
                    // valori il dialogo mostra il segnaposto. Sono dati della
                    // build, non del campo modificabile.
                    if let Some(dialog) = self.template.as_mut() {
                        // L'originale non mostra la riga «Versione di debug»
                        // (il valore %1 è vuoto) e nasconde la registrazione
                        // in linea perché il prodotto è già registrato.
                        dialog.set_hidden_by_id(16152, true);
                        dialog.set_hidden_by_id(1003, true);
                        dialog.set_value_by_id(16500, "Numero di serie: 00-105-0300-00000000");
                    }
                    return true;
                }
                let text = format!(
                    "Cifra — Archivio personale\nVersione {}\n\nProdotto indipendente, ispirato ai classici gestionali finanziari desktop.\n\nArchivio: {}",
                    crate::VERSION,
                    self.app.db_path.display()
                );
                unsafe {
                    MessageBoxW(
                        0,
                        wide(&text).as_ptr(),
                        wide("Informazioni su Cifra").as_ptr(),
                        0x0000_0040,
                    );
                }
                true
            }
            // La guida è modale: i suoi comandi arrivano qui solo se il
            // intercetto iniziale non li ha già gestiti.
            _ => false,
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
        crate::ui::dialogs_data::templates().get(index)?;
        return Some(MenuAction::Act(Act::TemplateOpenIndex(index)));
    }
    let action = match id {
        100 => MenuAction::Exit,
        101 => MenuAction::Act(Act::Back),
        102 => MenuAction::Act(Act::Forward),
        103 => MenuAction::Act(Act::ExportCsv),
        104 => MenuAction::Act(Act::Backup),
        // La finestra «Informazioni su Microsoft Money» passa dal comando di
        // prodotto: apre il template con versione e numero di serie, non il
        // guscio vuoto del catalogo.
        105 | 127 => MenuAction::Act(Act::About),
        // Comandi con lo stesso id dell'originale, usati dai flussi di
        // cattura e dai menu storici.
        89 => MenuAction::Act(Act::Advice),
        // Comando di cattura: apre la modifica del prestito scelto con il
        // percorso di prodotto (stessi valori del pulsante della pagina
        // Prestiti), senza dipendere dalla posizione del clic.
        4999 => MenuAction::Act(Act::LoanModify),
        4996 => MenuAction::Act(Act::LoanWizard),
        4998 => MenuAction::Act(Act::LoanNew),
        4997 => MenuAction::Act(Act::LoanAdjust(2)),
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
                "Rubrica contatti",
                "Sincronizzazione dei dati",
                "Opzioni di sincronizzazione",
            ];
            let index = (id - 3034).min(SERVICES.len() - 1);
            MenuAction::Act(Act::OnlineService(SERVICES[index]))
        }
        3042 => MenuAction::Act(Act::About),
        3043..=3049 => {
            const WEB: [&str; 7] = [
                "Guida di Cifra",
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
        3050 => MenuAction::Act(Act::OnlineService("Servizi in linea")),
        3051..=3057 => {
            const VIDEOS: [&str; 7] = [
                "Presentazione di Cifra",
                "Le novità di Cifra",
                "Filosofia del budget",
                "Introduzione agli strumenti di pianificazione",
                "Introduzione alla Pianificazione",
                "Gestione delle imposte",
                "Gestione degli investimenti",
            ];
            let index = (id - 3051).min(VIDEOS.len() - 1);
            MenuAction::Act(Act::HelpTopic(VIDEOS[index]))
        }
        _ => return None,
    };
    Some(action)
}

impl Shell {
    // ------------------------------------------------------ modifica prestito

    /// Il prestito scelto dalla pagina o dalla finestra precedente. Se il
    /// conto è sparito non si ripiega su un altro prestito: una modifica non
    /// deve mai finire sull'archivio sbagliato.
    fn loan_modify_target(&self) -> Option<i64> {
        self.loan_modify_account
            .filter(|id| {
                self.app
                    .accounts
                    .iter()
                    .any(|account| account.id == *id && account.kind == AccountKind::Loan)
            })
            .or_else(|| {
                self.loan_account.filter(|id| {
                    self.app
                        .accounts
                        .iter()
                        .any(|account| account.id == *id && account.kind == AccountKind::Loan)
                })
            })
    }

    fn loan_rate_text(rate: f64) -> String {
        format!("{rate:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .replace('.', ",")
    }

    /// Apre la scelta originale 12345. Il testo della finestra porta il nome
    /// e il tasso del prestito vero, non un esempio del dump.
    pub(super) fn open_loan_modify(&mut self) -> bool {
        self.loan_modify_full = true;
        let Some(account_id) = self.loan_modify_target() else {
            self.status = "Nessun prestito registrato: non c'è un prestito da modificare.".into();
            return true;
        };
        let Some(account) = self
            .app
            .accounts
            .iter()
            .find(|account| account.id == account_id)
            .cloned()
        else {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        let Ok(Some(terms)) = self.app.db.loan_terms(account_id) else {
            self.status =
                "Il prestito non ha condizioni salvate: aprire prima le condizioni.".into();
            return true;
        };
        let plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        if plan.is_empty() {
            self.status = "Il prestito non ha un piano rate salvato: nessuna modifica.".into();
            return true;
        }
        self.loan_modify_account = Some(account_id);
        self.loan_pending = None;
        self.loan_account = Some(account_id);
        self.loan_terms = Some(terms.clone());
        self.loan_plan = plan;
        if !self.open_wired_template_id(12345) {
            return false;
        }
        if let Some(dialog) = self.template.as_mut() {
            // Il testo è quello della risorsa 12345: la cattura originale
            // mostra «Indicare quale parte…», non una frase riscritta.
            dialog.set_value_by_id(
                13115,
                "Indicare quale parte del prestito rateale si desidera modificare".to_string(),
            );
            // La voce preselezionata dall'originale è «Altre informazioni».
            dialog.set_checked_by_id(1065, true);
            dialog.set_footer(format!(
                "Prestito: {} · tasso attuale {}% · scegliere una voce.",
                account.name,
                Self::loan_rate_text(terms.annual_rate)
            ));
        }
        self.status = format!(
            "Modifica del prestito «{}»: scegliere altre spese, tasso o altre informazioni.",
            account.name
        );
        true
    }

    fn open_loan_rate_dialog(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_target() else {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        let Ok(Some(terms)) = self.app.db.loan_terms(account_id) else {
            self.status = "Il prestito non ha condizioni salvate: nessuna modifica.".into();
            return true;
        };
        let plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        if terms.paid as usize >= plan.len() {
            self.status = "Il prestito non ha rate future da ricalcolare.".into();
            return true;
        }
        self.loan_modify_account = Some(account_id);
        self.loan_pending = None;
        self.loan_terms = Some(terms.clone());
        self.loan_plan = plan;
        if !self.open_wired_template_id(12348) {
            return false;
        }
        if let Some(dialog) = self.template.as_mut() {
            let previous = format!("{}%", Self::loan_rate_text(terms.annual_rate));
            dialog.set_value_by_id(13139, previous);
            // La casella del nuovo tasso è vuota nell'originale: il tasso
            // corrente è la didascalia «Importo precedente».
            dialog.set_value_by_id(1069, String::new());
            let account_name = self
                .app
                .accounts
                .iter()
                .find(|account| account.id == account_id)
                .map(|account| account.name.clone())
                .unwrap_or_default();
            dialog.set_footer(format!(
                "Prestito: {account_name} · nuovo tasso; Invio mostra il riepilogo."
            ));
            if let Some(index) = dialog.control_index(1069) {
                dialog.focus_control(index);
            }
        }
        self.status = "Nuovo tasso: premere Invio per vedere il riepilogo delle rate.".into();
        true
    }

    /// Apre il dialogo originale 12347, raggiunto da «Altre spese»: parte
    /// dall'importo di capitale più interessi della prossima rata e consente
    /// anche la rata straordinaria aggiuntiva. Il campo vuoto non è un errore:
    /// è l'originale «calcolare l'importo» dal tasso corrente.
    fn open_loan_payment_dialog(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_target() else {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        let Ok(Some(terms)) = self.app.db.loan_terms(account_id) else {
            self.status = "Il prestito non ha condizioni salvate: nessuna modifica.".into();
            return true;
        };
        let plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        if terms.paid as usize >= plan.len() {
            self.status = "Il prestito non ha rate future da ricalcolare.".into();
            return true;
        }
        self.loan_modify_account = Some(account_id);
        self.loan_pending = None;
        self.loan_terms = Some(terms.clone());
        self.loan_plan = plan.clone();
        if !self.open_wired_template_id(12347) {
            return false;
        }
        let row = plan.get(terms.paid as usize);
        let payment = row.map(|row| row.payment).unwrap_or(Money::ZERO);
        if let Some(dialog) = self.template.as_mut() {
            // L'originale apre la casella vuota: il valore precedente è una
            // didascalia, non il contenuto da modificare. La rata
            // straordinaria non è un secondo campo dello stesso passo.
            dialog.set_value_by_id(13146, String::new());
            dialog.set_value_by_id(1067, money_number(payment));
            for id in [13436, 13437, 13149, 13450] {
                dialog.set_hidden_by_id(id, true);
                dialog.set_value_by_id(id, String::new());
            }
            let account_name = self
                .app
                .accounts
                .iter()
                .find(|account| account.id == account_id)
                .map(|account| account.name.clone())
                .unwrap_or_default();
            dialog.set_footer(format!("Prestito: {account_name} · Invio: riepilogo."));
            if let Some(index) = dialog.control_index(13146) {
                dialog.focus_control(index);
            }
        }
        self.status = "Nuovo importo di capitale più interessi: Invio calcola il riepilogo.".into();
        true
    }

    fn loan_input_money(value: Money) -> String {
        format!("{:.2}", value.units()).replace('.', ",")
    }

    /// Rettifica saldo (12289): il saldo mostrato è quello del conto prestito
    /// nell'archivio, non un segnaposto; la data è quella della modifica.
    fn open_loan_balance_dialog(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_target() else {
            self.status = "Nessun prestito registrato: non c'è un saldo da rettificare.".into();
            return true;
        };
        let Some(summary) = self
            .app
            .snapshot
            .accounts
            .iter()
            .find(|summary| summary.account.id == account_id)
        else {
            self.status = "Il prestito scelto non è più nell'archivio.".into();
            return true;
        };
        let balance = summary.balance.abs();
        let account_name = summary.account.name.clone();
        if !self.open_wired_template_id(12289) {
            return false;
        }
        self.loan_modify_account = Some(account_id);
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(16328, money_number(balance));
            dialog.set_value_by_id(16331, date_it(crate::model::today()));
            // Le categorie del movimento di rettifica non sono preselezionate
            // nell'originale: i due COMBOBOX si popolano dal piano dei conti.
            let categories: Vec<String> = self
                .app
                .categories
                .iter()
                .map(|category| category.name.clone())
                .collect();
            dialog.set_list_rows(16339, &categories);
            dialog.set_list_rows(16340, &categories);
            // Nessuna categoria è preselezionata nell'originale.
            dialog.set_value_by_id(16339, String::new());
            dialog.set_value_by_id(16340, String::new());
            dialog.set_footer(format!(
                "Rettifica saldo del prestito: {} · OK registra la rettifica.",
                account_name
            ));
        }
        true
    }

    /// Imposta grafici e rendiconti (12233): stampante, orientamento e foglio
    /// vengono dalle impostazioni reali, non dal testo del template.
    pub(super) fn open_report_print_dialog(&mut self) {
        if !self.open_wired_template_id(12233) {
            return;
        }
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
            dialog.set_value_by_id(1136, "Microsoft Print to PDF");
            dialog.set_value_by_id(1137, paper.to_string());
            // La stampante di sistema non espone un vassoio: l'originale
            // mostra il campo spento e vuoto, non un valore inventato.
            dialog.set_value_by_id(1138, "");
            dialog.set_value_by_id(1038, "Rete...");
            dialog.set_checked_by_id(1056, !self.app.printer.landscape);
            dialog.set_checked_by_id(1057, self.app.printer.landscape);
            dialog.set_footer(format!(
                "Stampa grafico/rendiconto · {} · {}.",
                if self.app.printer.landscape {
                    "Orizzontale"
                } else {
                    "Verticale"
                },
                paper
            ));
        }
    }

    /// Nuova password (12042): il campo è vuoto e il testo è quello della
    /// risorsa; la password non viene mai mostrata né scritta in chiaro.
    fn open_password_dialog(&mut self) {
        if !self.open_wired_template_id(12042) {
            return;
        }
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(16422, "Nuova password:");
            dialog.set_value_by_id(16423, String::new());
            dialog.set_footer("Nuova password dell'archivio · massimo 14 caratteri.".to_string());
        }
        self.status = "Nuova password: massimo 14 caratteri.".into();
    }

    /// Importa QIF: il comando apre il picker originale 12072 e popola
    /// l'elenco con i file QIF della cartella corrente.
    fn open_import_picker(&mut self) {
        if !self.open_wired_template_id(12072) {
            return;
        }
        let mut folder = std::env::current_dir().unwrap_or_default();
        let mut files = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&folder) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("qif"))
                    .unwrap_or(false)
                {
                    files.push(
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    );
                }
            }
        }
        files.sort();
        let name = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| folder.display().to_string());
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(1088, name);
            dialog.set_list_rows(1120, &files);
            dialog.set_footer("Importa operazioni QIF · scegliere un file e Importa.".to_string());
        }
        self.status = "Importa operazioni QIF: scegliere un file.".into();
    }

    fn open_loan_rename_dialog(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_target() else {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        let Some(account) = self
            .app
            .accounts
            .iter()
            .find(|account| account.id == account_id)
            .cloned()
        else {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        self.loan_modify_account = Some(account_id);
        self.loan_pending = None;
        // Il percorso del wizard 12345 usa la variante ridotta 16168, quella
        // certificata: nome precedente e nuovo nome, senza il campo fonetico
        // della variante completa 16169, che resta il comando Modifica.
        let rename_id = if self.loan_modify_full { 16169 } else { 16168 };
        if !self.open_wired_template_id(rename_id) {
            return false;
        }
        if let Some(dialog) = self.template.as_mut() {
            let phonetic = if account.phonetic.trim().is_empty() {
                account.name.clone()
            } else {
                account.phonetic.clone()
            };
            dialog.set_value_by_id(16170, account.name.clone());
            dialog.set_value_by_id(16171, account.name.clone());
            dialog.set_value_by_id(16172, phonetic);
            dialog.set_footer(format!(
                "Prestito: {} · OK salva nome e fonetico.",
                account.name
            ));
            if let Some(index) = dialog.control_index(16171) {
                dialog.focus_control(index);
            }
        }
        self.status = format!(
            "Rinomina del prestito «{}»: nome e trascrizione fonetica.",
            account.name
        );
        true
    }

    pub(super) fn loan_modify_button(&mut self, index: usize) -> Option<bool> {
        let (template_id, control_id) = {
            let dialog = self.template.as_ref()?;
            if !dialog.is_wired() {
                return None;
            }
            (dialog.template_id(), dialog.control_id(index)?)
        };
        if template_id == 12345 {
            match control_id {
                1063 => Some(self.open_loan_payment_dialog()),
                1064 => Some(self.open_loan_rate_dialog()),
                1065 => Some(self.open_loan_rename_dialog()),
                _ => None,
            }
        } else if matches!(template_id, 16168 | 16169) && control_id == 1 {
            Some(self.loan_rename_confirm())
        } else {
            None
        }
    }

    fn loan_modify_control(&mut self, index: usize) -> bool {
        if let Some(dialog) = self.template.as_mut() {
            dialog.focus_control(index);
            true
        } else {
            false
        }
    }

    /// Riepilogo 12346 comune ai due ingressi (tasso 12348, importo 12347):
    /// mostra i valori calcolati e non scrive nulla finché non arriva Invio.
    fn loan_summary(
        &mut self,
        changed_rate: Option<f64>,
        effective_rate: f64,
        extra_payment: Money,
        new_plan: Vec<AmortRow>,
    ) -> bool {
        let Some(account_id) = self.loan_modify_account else {
            self.status = "Nessun prestito scelto: nessuna modifica.".into();
            return true;
        };
        let Ok(Some(terms)) = self.app.db.loan_terms(account_id) else {
            self.status = "Il prestito non ha condizioni salvate: nessuna modifica.".into();
            return true;
        };
        let paid = terms.paid as usize;
        if new_plan.len() <= paid {
            self.status = "Il nuovo piano non ha rate future: nessuna modifica.".into();
            return true;
        }
        self.loan_pending = Some(LoanPending {
            rate: changed_rate,
            extra_payment,
            plan: new_plan.clone(),
        });
        if !self.open_wired_template_id(12346) {
            self.loan_pending = None;
            return false;
        }
        let first = new_plan.get(paid);
        let payment = first.map(|row| row.payment).unwrap_or(Money::ZERO);
        let expenses = first.map(|row| row.expenses).unwrap_or(Money::ZERO);
        let total = payment + expenses;
        // L'originale mostra la data in cui la modifica diventa efficace, non
        // la scadenza della prima rata; i pagamenti ancora da aggiornare sono
        // quelli già saldati, non le rate future.
        let date = crate::model::today();
        if let Some(dialog) = self.template.as_mut() {
            dialog.set_value_by_id(13141, money_number(payment));
            dialog.set_value_by_id(1066, money_number(expenses));
            dialog.set_value_by_id(1067, money_number(total));
            dialog.set_value_by_id(13139, format!("{}%", Self::loan_rate_text(effective_rate)));
            dialog.set_value_by_id(1068, date_it(date));
            dialog.set_value_by_id(13143, paid.to_string());
            // Il riepilogo certificato ha una sola colonna: le intestazioni e
            // i campi della colonna straordinaria sono risorse del template,
            // ma l'originale non li mostra quando non c'è una rata extra.
            for id in [13436, 13437, 13142, 1069, 13144] {
                dialog.set_hidden_by_id(id, true);
                dialog.set_value_by_id(id, String::new());
            }
            let account_name = self
                .app
                .accounts
                .iter()
                .find(|account| account.id == account_id)
                .map(|account| account.name.clone())
                .unwrap_or_default();
            dialog.set_footer(format!(
                "Prestito: {account_name} · Invio applica, Esc annulla."
            ));
        }
        self.status = match changed_rate {
            Some(rate) => format!(
                "Riepilogo del nuovo tasso {}%: premere Invio per applicare, Esc per annullare.",
                Self::loan_rate_text(rate)
            ),
            None => format!(
                "Riepilogo del nuovo importo {}: premere Invio per applicare, Esc per annullare.",
                money(&self.app, total)
            ),
        };
        true
    }

    /// Primo passo della conferma dal tasso 12348: calcola il piano futuro ma
    /// non scrive. Il riepilogo 12346 è l'ultima occasione per annullare.
    pub(super) fn loan_rate_preview(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_account else {
            self.status = "Nessun prestito scelto: nessuna modifica.".into();
            return true;
        };
        if !self
            .app
            .accounts
            .iter()
            .any(|account| account.id == account_id && account.kind == AccountKind::Loan)
        {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        }
        let Ok(Some(terms)) = self.app.db.loan_terms(account_id) else {
            self.status = "Il prestito non ha condizioni salvate: nessuna modifica.".into();
            return true;
        };
        let plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        if terms.paid as usize >= plan.len() {
            self.status = "Il prestito non ha rate future da ricalcolare.".into();
            return true;
        }
        let raw = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(1069))
            .unwrap_or_default();
        let Some(new_rate) = crate::money::parse_decimal(&raw) else {
            self.status = "Tasso non valido: scrivere un numero, per esempio 6,50.".into();
            return true;
        };
        if !new_rate.is_finite() || !(0.0..=100.0).contains(&new_rate) {
            self.status = "Tasso fuori intervallo: usare un valore tra 0 e 100.".into();
            return true;
        }
        if (new_rate - terms.annual_rate).abs() < 1e-9 {
            self.status = "Il tasso non è cambiato: nessuna scrittura.".into();
            return true;
        }
        let new_plan = loans::reprice_plan(&plan, &terms, new_rate);
        if new_plan.len() <= terms.paid as usize {
            self.status = "Il nuovo piano non ha rate future: nessuna modifica.".into();
            return true;
        }
        self.loan_summary(Some(new_rate), new_rate, terms.extra_payment, new_plan)
    }

    /// Primo passo della conferma dal pagamento 12347: l'importo regolare
    /// diventa il nuovo tasso (a durata e residuo invariati), la rata
    /// straordinaria diventa `extra_payment`. Con la casella regolare vuota
    /// l'originale calcola soltanto l'importo, senza cambiare il tasso.
    pub(super) fn loan_payment_preview(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_account else {
            self.status = "Nessun prestito scelto: nessuna modifica.".into();
            return true;
        };
        if !self
            .app
            .accounts
            .iter()
            .any(|account| account.id == account_id && account.kind == AccountKind::Loan)
        {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        }
        let Ok(Some(terms)) = self.app.db.loan_terms(account_id) else {
            self.status = "Il prestito non ha condizioni salvate: nessuna modifica.".into();
            return true;
        };
        let plan = self.app.db.loan_plan(account_id).unwrap_or_default();
        if terms.paid as usize >= plan.len() {
            self.status = "Il prestito non ha rate future da ricalcolare.".into();
            return true;
        }
        let (raw_regular, raw_extra) = self
            .template
            .as_ref()
            .map(|dialog| (dialog.value_by_id(13146), dialog.value_by_id(13149)))
            .unwrap_or_default();
        let extra_payment = if raw_extra.trim().is_empty() {
            Money::ZERO
        } else {
            let Some(value) = crate::money::parse_amount(&raw_extra) else {
                self.status =
                    "Rata straordinaria non valida: scrivere un importo, per esempio 50,00.".into();
                return true;
            };
            value
        };
        if extra_payment.cents() < 0 {
            self.status = "La rata straordinaria non può essere negativa.".into();
            return true;
        }
        let paid = terms.paid as usize;
        let future_months = (plan.len() - paid) as u32;
        let principal = if paid == 0 {
            terms.principal
        } else {
            plan[paid - 1].balance
        };
        let (new_rate, rate_changed) = if raw_regular.trim().is_empty() {
            (terms.annual_rate, false)
        } else {
            let Some(total_payment) = crate::money::parse_amount(&raw_regular) else {
                self.status = "Importo non valido: scrivere un importo, per esempio 869,88.".into();
                return true;
            };
            if total_payment.cents() <= 0 {
                self.status =
                    "L'importo di capitale più interessi deve essere maggiore di zero.".into();
                return true;
            }
            let base_payment = total_payment - extra_payment;
            if base_payment.cents() <= 0 {
                self.status =
                    "La rata straordinaria assorbe l'importo: aumentare l'importo regolare.".into();
                return true;
            }
            let Some(rate) = loans::rate_for_payment(principal, base_payment, future_months) else {
                self.status = format!(
                    "Importo troppo basso per il residuo {} in {} rate: nessun tasso valido.",
                    money(&self.app, principal),
                    future_months
                );
                return true;
            };
            (rate, (rate - terms.annual_rate).abs() >= 1e-9)
        };
        let extra_changed = extra_payment != terms.extra_payment;
        let new_plan = if rate_changed || extra_changed {
            loans::reprice_plan_with(&plan, &terms, new_rate, extra_payment)
        } else {
            plan.clone()
        };
        if new_plan.len() <= paid {
            self.status = "Il nuovo piano non ha rate future: nessuna modifica.".into();
            return true;
        }
        self.loan_summary(
            if rate_changed { Some(new_rate) } else { None },
            new_rate,
            extra_payment,
            new_plan,
        )
    }

    /// Secondo passo: scrive condizioni e piano nella stessa transazione.
    pub(super) fn loan_rate_apply(&mut self) -> bool {
        let Some(pending) = self.loan_pending.clone() else {
            self.status = "Nessuna modifica in attesa di conferma.".into();
            return true;
        };
        let Some(account_id) = self.loan_modify_account else {
            self.status = "Nessun prestito scelto: nessuna modifica.".into();
            return true;
        };
        if !self
            .app
            .accounts
            .iter()
            .any(|account| account.id == account_id && account.kind == AccountKind::Loan)
        {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        }
        let Ok(Some(mut terms)) = self.app.db.loan_terms(account_id) else {
            self.status = "Il prestito non ha condizioni salvate: nessuna modifica.".into();
            return true;
        };
        let rate_changed = pending
            .rate
            .map(|rate| (rate - terms.annual_rate).abs() >= 1e-9)
            .unwrap_or(false);
        let extra_changed = pending.extra_payment != terms.extra_payment;
        if !rate_changed && !extra_changed {
            self.template = None;
            self.loan_pending = None;
            self.status = "Nessuna modifica al prestito: non viene scritto nulla.".into();
            return true;
        }
        if let Some(rate) = pending.rate {
            terms.annual_rate = rate;
        }
        terms.extra_payment = pending.extra_payment;
        let new_plan = pending.plan;
        match self.app.db.save_loan_terms_and_plan(&terms, &new_plan) {
            Ok(()) => {
                self.template = None;
                self.loan_pending = None;
                self.loan_terms = Some(terms.clone());
                self.loan_plan = new_plan;
                self.reload();
                self.status = match (rate_changed, extra_changed) {
                    (true, true) => format!(
                        "Tasso aggiornato a {}% e rata straordinaria a {}: rate future ricalcolate.",
                        Self::loan_rate_text(terms.annual_rate),
                        money(&self.app, terms.extra_payment)
                    ),
                    (true, false) => format!(
                        "Tasso del prestito aggiornato a {}%: rate future ricalcolate, rate pagate intatte.",
                        Self::loan_rate_text(terms.annual_rate)
                    ),
                    (false, true) => format!(
                        "Rata straordinaria aggiornata a {}: rate future ricalcolate, rate pagate intatte.",
                        money(&self.app, terms.extra_payment)
                    ),
                    (false, false) => String::new(),
                };
                true
            }
            Err(err) => {
                self.status = format!("Modifica del prestito non salvata: {err}");
                true
            }
        }
    }

    /// Rinomina il conto prestito. L'id non cambia, quindi le operazioni e il
    /// piano collegati restano gli stessi; una sola UPDATE è atomica.
    pub(super) fn loan_rename_confirm(&mut self) -> bool {
        let Some(account_id) = self.loan_modify_account else {
            self.status = "Nessun prestito scelto: nessuna modifica.".into();
            return true;
        };
        let Some((name, phonetic)) = self.template.as_ref().map(|dialog| {
            (
                dialog.value_by_id(16171).trim().to_string(),
                dialog.value_by_id(16172).trim().to_string(),
            )
        }) else {
            self.status = "Finestra di rinomina non più aperta: nessuna modifica.".into();
            return true;
        };
        if name.is_empty() {
            self.status = "Il nuovo nome del prestito è obbligatorio: nessuna modifica.".into();
            return true;
        }
        // La variante ridotta 16168 non ha il campo fonetico: in quel caso il
        // nome resta la trascrizione naturale e non si inventa altro testo.
        let phonetic = if phonetic.is_empty() {
            name.clone()
        } else {
            phonetic
        };
        let Ok(Some(mut account)) = self.app.db.account(account_id) else {
            self.status = "Il prestito scelto non è più nell'archivio: nessuna modifica.".into();
            return true;
        };
        if account.name == name && account.phonetic == phonetic {
            self.status =
                "Nome e fonetico del prestito non sono cambiati: nessuna scrittura.".into();
            return true;
        }
        let old_name = account.name.clone();
        account.name = name.clone();
        account.phonetic = phonetic.clone();
        match self.app.db.save_account(&mut account) {
            Ok(_) => {
                self.template = None;
                self.loan_pending = None;
                self.reload();
                self.status =
                    format!("Prestito rinominato: «{old_name}» → «{name}», fonetico «{phonetic}».");
                true
            }
            Err(err) => {
                self.status = format!("Nome del prestito non salvato: {err}");
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CategoryKind;
    use crate::ui::app::{headless_app, headless_app_at};

    fn scheduled(account_id: i64, due_date: NaiveDate, cents: i64) -> Scheduled {
        Scheduled {
            id: 0,
            account_id,
            due_date,
            amount: Money::from_cents(cents),
            payee: "Prova previsione".into(),
            category_id: None,
            recurrence: "none".into(),
            every: 1,
            anchor_day: due_date.day(),
            remaining: None,
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        }
    }

    /// L'OK della finestra Informazioni è un pulsante vero: apre il template
    /// cablato e chiude, invece di mostrare l'avviso della conferma spenta.
    #[test]
    fn le_informazioni_si_chiudono_con_ok() {
        let mut shell = Shell::new(headless_app());
        assert!(shell.activate(Act::About));
        let dialog = shell.template.as_ref().expect("finestra Informazioni");
        assert_eq!(dialog.template_id(), 12000);
        assert!(dialog.is_wired());
        assert!(shell.security_confirm());
        assert!(shell.template.is_none());
    }

    fn names(accounts: Vec<Account>) -> Vec<String> {
        accounts.into_iter().map(|account| account.name).collect()
    }

    fn temp_db(label: &str) -> std::path::PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "money_shell_{label}_{}_{}.db",
            std::process::id(),
            unique
        ))
    }

    #[test]
    fn il_modulo_nuova_operazione_calcola_l_iva_dal_lordo() {
        let mut shell = Shell::new(headless_app());
        let mut category = Category::new("Fatture IVA", CategoryKind::Income, None);
        category.vat_rate = 20.0;
        shell.app.db.save_category(&mut category).unwrap();
        shell.categories = shell.app.db.categories().unwrap();
        shell.app.categories = shell.categories.clone();
        let category_index = shell
            .categories
            .iter()
            .position(|c| c.id == category.id)
            .unwrap()
            + 1;

        assert!(shell.activate(Act::TxNew));
        let form = shell.form.as_mut().expect("modulo nuova operazione");
        form.fields[1].value = "01/01/2026".into();
        form.fields[2].value = "1.234.567,00".into();
        form.fields[4].value = "Prova IVA modulo".into();
        form.fields[6].index = category_index;
        assert!(shell.activate(Act::FormOk));

        let tx = shell
            .app
            .db
            .transactions(&TxFilter::default())
            .unwrap()
            .into_iter()
            .find(|view| view.tx.payee == "Prova IVA modulo")
            .expect("operazione salvata dal modulo")
            .tx;
        assert_eq!(tx.amount, -Money::from_units(1_234_567));
        assert_eq!(tx.vat, Some(Money::from_cents(20_576_117)));
        assert_eq!(tx.vat_user, None);
    }

    #[test]
    fn il_modulo_modifica_salva_l_override_manuale_in_entrambi_i_campi() {
        let mut shell = Shell::new(headless_app());
        let mut category = Category::new("Fatture IVA", CategoryKind::Income, None);
        category.vat_rate = 20.0;
        shell.app.db.save_category(&mut category).unwrap();
        shell.categories = shell.app.db.categories().unwrap();
        shell.app.categories = shell.categories.clone();
        let account = shell.app.accounts.first().expect("conto").id;
        let mut tx = Transaction::new(
            account,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            Money::from_units(1_234_567),
        );
        tx.payee = "Override modulo".into();
        tx.category_id = Some(category.id);
        tx.recalculate_vat(20.0);
        shell.app.db.save_transaction(&mut tx).unwrap();

        shell.open_form(FormKind::TxEdit, tx.id);
        let form = shell.form.as_mut().expect("modulo modifica operazione");
        assert_eq!(
            form.fields[8].value, "205761,17",
            "il modulo parte dall'IVA calcolata"
        );
        form.fields[8].value = "250.000,00".into();
        assert!(shell.activate(Act::FormOk));

        let saved = shell
            .app
            .db
            .transaction(tx.id)
            .unwrap()
            .expect("operazione");
        assert_eq!(saved.amount, Money::from_units(1_234_567));
        assert_eq!(saved.vat, Some(Money::from_units(250_000)));
        assert_eq!(saved.vat_user, Some(Money::from_units(250_000)));
    }

    #[test]
    fn il_sottomenu_ordina_i_conti_e_persiste_la_scelta() {
        let mut shell = Shell::new(headless_app());
        let accounts: Vec<Account> = shell
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
            .take(2)
            .cloned()
            .collect();
        assert_eq!(
            accounts.len(),
            2,
            "servono due conti correnti nella fixture"
        );
        let mut zeta = accounts[0].clone();
        zeta.name = "Zeta".into();
        zeta.institution = "Banca B".into();
        let mut alfa = accounts[1].clone();
        alfa.name = "Alfa".into();
        alfa.institution = "Banca A".into();
        let due = vec![zeta, alfa];

        shell.account_sort = 0;
        assert_eq!(
            names(shell.sorted_accounts(due.clone())),
            vec!["Alfa".to_string(), "Zeta".to_string()]
        );
        shell.account_sort = 2;
        assert_eq!(
            names(shell.sorted_accounts(due)),
            vec!["Alfa".to_string(), "Zeta".to_string()]
        );

        assert!(shell.activate(Act::AccountSort));
        assert!(shell.account_sort_menu);
        assert!(shell.activate(Act::AccountSortBy(2)));
        assert!(!shell.account_sort_menu);
        assert_eq!(shell.account_sort, 2);
        assert_eq!(shell.app.db.setting("account_sort").as_deref(), Some("2"));
    }

    #[test]
    fn la_previsione_somma_solo_il_conto_e_l_orizzonte_scelti() {
        let app = headless_app();
        let bank_ids: Vec<i64> = app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
            .take(2)
            .map(|account| account.id)
            .collect();
        assert_eq!(
            bank_ids.len(),
            2,
            "servono due conti correnti nella fixture"
        );
        let today = chrono::Local::now().date_naive();
        let mut first = scheduled(bank_ids[0], today + chrono::Duration::days(5), -12_500);
        let mut second = scheduled(bank_ids[0], today + chrono::Duration::days(10), 30_000);
        let mut other = scheduled(bank_ids[1], today + chrono::Duration::days(5), -99_900);
        let mut outside = scheduled(bank_ids[0], today + chrono::Duration::days(40), 77_700);
        app.db.save_scheduled(&mut first).unwrap();
        app.db.save_scheduled(&mut second).unwrap();
        app.db.save_scheduled(&mut other).unwrap();
        app.db.save_scheduled(&mut outside).unwrap();

        let mut shell = Shell::new(app);
        shell.account = Some(bank_ids[0]);
        shell.forecast_days = 30;
        let opening = shell.app.db.balance(bank_ids[0]).unwrap();
        let report = shell
            .forecast_at(today)
            .expect("previsione del conto aperto");
        assert_eq!(report.account_id, bank_ids[0]);
        assert_eq!(report.days, 30);
        assert_eq!(report.from, today);
        assert_eq!(report.to, today + chrono::Duration::days(30));
        assert_eq!(report.opening, opening);
        assert_eq!(report.movement, Money::from_cents(17_500));
        assert_eq!(report.closing, opening + Money::from_cents(17_500));
        assert_eq!(report.count, 2);

        assert!(shell.activate(Act::Forecast));
        let dialog = shell.template.as_ref().expect("Dettagli previsione");
        assert_eq!(dialog.template_id(), 12395);
        let text = dialog.value_by_id(1004);
        assert!(text.contains("Saldo previsto"), "{text}");
        assert!(text.contains("2 scadenze"), "{text}");
    }

    #[test]
    fn la_vista_compatta_della_previsione_si_apre_e_si_rilegga() {
        let path = temp_db("previsione-compatta");
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let bank = shell
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Bank)
            .map(|account| account.id)
            .expect("un conto corrente nella fixture");
        shell.account = Some(bank);
        shell.forecast_days = 30;

        assert!(shell.activate(Act::Forecast));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12395)
        );
        let dialog = shell.template.as_ref().unwrap();
        assert!(dialog.value_by_id(1004).contains("Movimenti dal"));
        let title = dialog.control_index(2311).expect("titolo Visualizza");
        assert_eq!(dialog.control_action(title), Act::ForecastToggle);

        assert!(shell.activate(Act::ForecastToggle));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12417)
        );
        let compact = shell.template.as_ref().unwrap().value_by_id(1004);
        assert!(compact.contains("Saldo previsto"), "{compact}");
        assert!(compact.contains("Movimenti previsti"), "{compact}");
        let note = shell.template.as_ref().unwrap().value_by_id(1008);
        assert!(note.contains("nominali"), "{note}");
        assert_eq!(
            shell.app.db.setting(FORECAST_VIEW_SETTING).as_deref(),
            Some("compact")
        );
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        assert_eq!(reopened.forecast_view, ForecastView::Compact);
        reopened.account = Some(bank);
        assert!(reopened.activate(Act::Forecast));
        assert_eq!(
            reopened
                .template
                .as_ref()
                .map(|dialog| dialog.template_id()),
            Some(12417)
        );
        assert!(reopened.activate(Act::ForecastToggle));
        assert_eq!(
            reopened
                .template
                .as_ref()
                .map(|dialog| dialog.template_id()),
            Some(12395)
        );
        assert_eq!(
            reopened.app.db.setting(FORECAST_VIEW_SETTING).as_deref(),
            Some("full")
        );
        drop(reopened);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn ordinamento_e_orizzonte_si_rileggono_dall_archivio() {
        let path = temp_db("persistenza");
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::AccountSortBy(2)));
        assert!(shell.activate(Act::Options));
        assert_eq!(
            shell.form.as_ref().map(|form| form.fields.len()),
            Some(8),
            "Opzioni deve avere orizzonte e vista della previsione"
        );
        shell.form.as_mut().unwrap().fields[2].index = 3;
        shell.form.as_mut().unwrap().fields[3].index = 2;
        assert!(shell.form_submit());
        assert_eq!(shell.forecast_days, 365);
        assert_eq!(shell.forecast_view, ForecastView::Minimal);
        assert_eq!(
            shell.app.db.setting(FORECAST_SETTING).as_deref(),
            Some("365")
        );
        assert_eq!(
            shell.app.db.setting(FORECAST_VIEW_SETTING).as_deref(),
            Some("minimal")
        );
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        assert_eq!(reopened.account_sort, 2);
        assert_eq!(reopened.forecast_days, 365);
        assert_eq!(reopened.forecast_view, ForecastView::Minimal);
        assert!(reopened.activate(Act::Options));
        reopened.form.as_mut().unwrap().fields[3].index = 0;
        assert!(reopened.form_submit());
        assert_eq!(reopened.forecast_view, ForecastView::Full);
        assert_eq!(
            reopened.app.db.setting(FORECAST_VIEW_SETTING).as_deref(),
            Some("full")
        );
        drop(reopened);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn la_previsione_minima_calcola_i_valori_e_si_riapre() {
        let path = temp_db("previsione-minima");
        let _ = std::fs::remove_file(&path);
        let app = headless_app_at(&path);
        let bank = app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Bank)
            .map(|account| account.id)
            .expect("un conto corrente nella fixture");
        let today = chrono::Local::now().date_naive();
        let mut first = scheduled(bank, today + chrono::Duration::days(5), -12_500);
        let mut second = scheduled(bank, today + chrono::Duration::days(10), 30_000);
        app.db.save_scheduled(&mut first).unwrap();
        app.db.save_scheduled(&mut second).unwrap();

        let mut shell = Shell::new(app);
        shell.account = Some(bank);
        shell.forecast_days = 30;
        // La scelta passa dal modulo Opzioni, non da un campo assegnato a mano.
        assert!(shell.activate(Act::Options));
        shell.form.as_mut().unwrap().fields[3].index = 2;
        assert!(shell.form_submit());
        assert_eq!(shell.forecast_view, ForecastView::Minimal);
        assert_eq!(
            shell.app.db.setting(FORECAST_VIEW_SETTING).as_deref(),
            Some("minimal")
        );

        assert!(shell.activate(Act::Forecast));
        let opening = shell.app.db.balance(bank).unwrap();
        let closing = opening + Money::from_cents(17_500);
        let date = date_it(today + chrono::Duration::days(30));
        let name = shell
            .app
            .accounts
            .iter()
            .find(|account| account.id == bank)
            .map(|account| account.name.clone())
            .unwrap();
        let dialog = shell.template.as_ref().expect("Previsione minima");
        assert_eq!(dialog.template_id(), 12413);
        assert_eq!(
            dialog.value_by_id(1000),
            format!("Saldo previsto al {date}: {}", money(&shell.app, closing))
        );
        assert_eq!(
            dialog.value_by_id(1001),
            vec![
                format!("Conto: {name}"),
                format!(
                    "Saldo attuale: {} al {}",
                    money(&shell.app, opening),
                    date_it(today)
                ),
                format!("Saldo previsto: {} al {date}", money(&shell.app, closing)),
                format!(
                    "Movimenti previsti: {} in 2 scadenze (30 giorni)",
                    money(&shell.app, Money::from_cents(17_500))
                ),
            ]
            .join("\n")
        );
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        assert_eq!(reopened.forecast_view, ForecastView::Minimal);
        reopened.account = Some(bank);
        assert!(reopened.activate(Act::Forecast));
        assert_eq!(
            reopened
                .template
                .as_ref()
                .map(|dialog| dialog.template_id()),
            Some(12413)
        );
        assert!(reopened
            .template
            .as_ref()
            .unwrap()
            .value_by_id(1000)
            .contains(&date));

        // Tornando alla vista completa si riapre il dialogo 12395.
        assert!(reopened.activate(Act::Options));
        reopened.form.as_mut().unwrap().fields[3].index = 0;
        assert!(reopened.form_submit());
        assert_eq!(reopened.forecast_view, ForecastView::Full);
        assert_eq!(
            reopened.app.db.setting(FORECAST_VIEW_SETTING).as_deref(),
            Some("full")
        );
        assert!(reopened.activate(Act::Forecast));
        assert_eq!(
            reopened
                .template
                .as_ref()
                .map(|dialog| dialog.template_id()),
            Some(12395)
        );
        drop(reopened);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn il_catalogo_apre_la_previsione_minima_in_entrambe_le_varianti() {
        let mut shell = Shell::new(headless_app());
        let bank = shell
            .app
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Bank)
            .map(|account| account.id)
            .expect("un conto corrente nella fixture");
        shell.account = Some(bank);
        shell.forecast_days = 30;
        let today = chrono::Local::now().date_naive();
        let report = shell
            .forecast_at(today)
            .expect("previsione del conto aperto");

        for id in [12413, 12414] {
            assert!(shell.activate(Act::TemplateOpen(id)));
            let dialog = shell.template.as_ref().expect("Previsione minima");
            assert_eq!(dialog.template_id(), id);
            assert_eq!(
                dialog.value_by_id(1000),
                format!(
                    "Saldo previsto al {}: {}",
                    date_it(report.to),
                    money(&shell.app, report.closing)
                )
            );
            assert!(dialog.value_by_id(1001).contains("Saldo previsto:"), "{id}");
        }
    }

    #[test]
    fn il_dialogo_ordinamento_del_portafoglio_persiste_la_scelta() {
        let path = temp_db("ordinamento-portafoglio");
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::TemplateOpen(25605)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25605)
        );
        let dialog = shell.template.as_ref().unwrap();
        assert_eq!(dialog.value_by_id(2086), "Nome");
        assert!(dialog.checked_by_id(2087));
        assert!(!dialog.checked_by_id(2088));
        assert!(dialog.value_by_id(3435).contains("Nome · ascendente"));
        let combo = dialog.control_index(2086).unwrap();
        let descending = dialog.control_index(2088).unwrap();
        let defaults = dialog.control_index(2108).unwrap();

        assert!(shell.activate(Act::TemplateControl(combo)));
        assert_eq!(shell.app.db.setting("portfolio_sort").as_deref(), Some("1"));
        assert_eq!(
            shell.app.db.setting("portfolio_sort_desc").as_deref(),
            Some("0")
        );
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(2086), "Valore");

        assert!(shell.activate(Act::TemplateControl(descending)));
        assert_eq!(
            shell.app.db.setting("portfolio_sort_desc").as_deref(),
            Some("1")
        );
        assert!(shell.template.as_ref().unwrap().checked_by_id(2088));

        assert!(shell.activate(Act::TemplateControl(combo)));
        assert_eq!(shell.app.db.setting("portfolio_sort").as_deref(), Some("2"));
        assert_eq!(
            shell.template.as_ref().unwrap().value_by_id(2086),
            "Guadagno"
        );

        // Il ciclo della combo torna alla prima colonna senza perdere il verso.
        assert!(shell.activate(Act::TemplateControl(combo)));
        assert_eq!(shell.app.db.setting("portfolio_sort").as_deref(), Some("0"));
        assert_eq!(
            shell.app.db.setting("portfolio_sort_desc").as_deref(),
            Some("1")
        );
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(2086), "Nome");

        assert!(shell.activate(Act::TemplateButton(defaults)));
        assert_eq!(shell.app.db.setting("portfolio_sort").as_deref(), Some("0"));
        assert_eq!(
            shell.app.db.setting("portfolio_sort_desc").as_deref(),
            Some("0")
        );
        assert_eq!(shell.template.as_ref().unwrap().value_by_id(2086), "Nome");
        assert!(shell.template.as_ref().unwrap().checked_by_id(2087));
        assert!(!shell.template.as_ref().unwrap().checked_by_id(2088));

        assert!(shell.activate(Act::TemplateControl(descending)));
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        assert_eq!(
            reopened.app.db.setting("portfolio_sort").as_deref(),
            Some("0")
        );
        assert_eq!(
            reopened.app.db.setting("portfolio_sort_desc").as_deref(),
            Some("1")
        );
        assert!(reopened.activate(Act::TemplateOpen(25605)));
        let dialog = reopened.template.as_ref().unwrap();
        assert_eq!(dialog.value_by_id(2086), "Nome");
        assert!(!dialog.checked_by_id(2087));
        assert!(dialog.checked_by_id(2088));
        assert!(dialog.value_by_id(3435).contains("Nome · discendente"));
        drop(reopened);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn il_raggruppamento_del_portafoglio_persiste_la_scelta() {
        let path = temp_db("raggruppamento-portafoglio");
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(
            !shell.holdings.is_empty(),
            "la fixture deve avere posizioni"
        );
        assert!(shell.activate(Act::Go(Page::Portfolio)));
        let kind = shell.holdings[0].kind.clone();

        assert!(shell.activate(Act::PortfolioGrouping));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25606)
        );
        let radio = shell
            .template
            .as_ref()
            .and_then(|dialog| dialog.control_index(2091))
            .expect("radio Tipo di investimento");
        assert!(shell.activate(Act::TemplateControl(radio)));
        assert_eq!(
            shell.app.db.setting("portfolio_group").as_deref(),
            Some("kind")
        );
        let titles = super::investimenti::portfolio_group_titles(&shell);
        assert!(
            titles.iter().any(|title| title == &kind),
            "gruppi visibili: {titles:?}, atteso {kind}"
        );

        drop(shell);
        let mut reopened = Shell::new(headless_app_at(&path));
        assert!(reopened.activate(Act::Go(Page::Portfolio)));
        assert_eq!(
            reopened.app.db.setting("portfolio_group").as_deref(),
            Some("kind")
        );
        let titles = super::investimenti::portfolio_group_titles(&reopened);
        assert!(
            titles.iter().any(|title| title == &kind),
            "gruppi dopo riapertura: {titles:?}, atteso {kind}"
        );
        assert!(reopened.activate(Act::PortfolioGrouping));
        assert!(
            reopened
                .template
                .as_ref()
                .map(|dialog| dialog.checked_by_id(2091))
                .unwrap_or(false),
            "il radio Tipo di investimento deve restare selezionato"
        );
        drop(reopened);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    fn empty_investment_shell(label: &str) -> (std::path::PathBuf, Shell) {
        let path = temp_db(label);
        let _ = std::fs::remove_file(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let ids: Vec<i64> = shell
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Investment)
            .map(|account| account.id)
            .collect();
        for id in ids {
            shell
                .app
                .db
                .delete_account(id)
                .expect("conto investimenti eliminato");
        }
        shell.app.reload();
        shell.reload();
        assert!(!shell
            .app
            .accounts
            .iter()
            .any(|account| account.kind == AccountKind::Investment));
        (path, shell)
    }

    fn remove_db(path: &std::path::Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn prezzi_movimenti_modulo_nativo_conserva_i_millesimi() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".parity")
            .join(format!("investment-shell-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("shell.db");
        let mut shell = Shell::new(headless_app_at(&path));
        shell.open_form(FormKind::TradeNew, 0);
        let form = shell.form.as_mut().unwrap();
        form.fields[4].value = "72".into();
        form.fields[5].value = "13,878".into();
        form.fields[6].value = "0,10".into();
        assert!(shell.form_submit());
        let rows = shell.app.db.investment_transactions(None).unwrap();
        let movement = rows.iter().find(|row| row.price.milli() == 13_878).unwrap();
        assert_eq!(movement.amount, Money::from_cents(-99_932));
        drop(shell);
        let app = headless_app_at(&path);
        assert!(app
            .db
            .investment_transactions(None)
            .unwrap()
            .iter()
            .any(|row| row.price.milli() == 13_878));
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn il_wizard_investimenti_crea_conto_e_posizione_senza_conti_titoli() {
        let (path, mut shell) = empty_investment_shell("wizard-posizione");
        assert!(shell.activate(Act::TradeNew));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25600)
        );
        let dialog = shell.template.as_ref().unwrap();
        assert!(dialog.checked_by_id(2028));
        let choose_investment = dialog.control_index(2029).unwrap();
        let advance = dialog.control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateControl(choose_investment)));
        assert!(shell.template.as_ref().unwrap().checked_by_id(2029));
        assert!(!shell.template.as_ref().unwrap().checked_by_id(2028));
        assert!(shell.activate(Act::TemplateButton(advance)));
        assert_eq!(shell.form_kind(), Some(FormKind::HoldingEdit));

        let form = shell.form.as_mut().unwrap();
        assert_eq!(form.fields[0].options, vec!["Nuovo conto investimenti"]);
        let new_title = form.fields[1].options.len() - 1;
        form.fields[1].index = new_title;
        form.fields[2].value = "TST".into();
        form.fields[3].value = "Titolo test".into();
        form.fields[4].value = "10".into();
        form.fields[5].value = "1000,00".into();
        form.fields[6].value = "01/01/2026".into();
        form.fields[7].value = "Investimenti test".into();
        assert!(shell.form_submit());
        assert!(shell
            .app
            .accounts
            .iter()
            .any(|account| account.name == "Investimenti test"
                && account.kind == AccountKind::Investment));
        assert!(shell
            .securities
            .iter()
            .any(|security| security.symbol == "TST"));
        assert!(shell
            .holdings
            .iter()
            .any(|holding| holding.name == "Titolo test"));
        drop(shell);

        let app = headless_app_at(&path);
        assert!(app
            .accounts
            .iter()
            .any(|account| account.name == "Investimenti test"
                && account.kind == AccountKind::Investment));
        assert!(app
            .holdings
            .iter()
            .any(|holding| holding.name == "Titolo test"));
        remove_db(&path);
    }

    #[test]
    fn il_wizard_investimenti_apre_il_nuovo_conto_e_invio_avanza() {
        let (path, mut shell) = empty_investment_shell("wizard-conto");
        assert!(shell.activate(Act::TradeNew));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25600)
        );
        assert!(shell.template_key(0x0D));
        assert_eq!(shell.form_kind(), Some(FormKind::AccountNew));
        let form = shell.form.as_mut().unwrap();
        assert_eq!(form.fields[1].index, 3, "tipo investimenti preselezionato");
        form.fields[0].value = "Conto wizard".into();
        assert!(shell.form_submit());
        assert!(shell.app.accounts.iter().any(
            |account| account.name == "Conto wizard" && account.kind == AccountKind::Investment
        ));
        drop(shell);

        let app = headless_app_at(&path);
        assert!(app.accounts.iter().any(
            |account| account.name == "Conto wizard" && account.kind == AccountKind::Investment
        ));
        remove_db(&path);
    }

    #[test]
    fn il_cambio_quote_salva_il_frazionamento_e_si_riapre() {
        let path = temp_db("cambio-quote");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::Go(Page::Portfolio)));
        let before = shell
            .holdings
            .iter()
            .find(|holding| holding.holding.shares > 1e-9)
            .cloned()
            .expect("una posizione nella fixture");
        let account_id = before.holding.account_id;
        let security_id = before.holding.security_id;
        let old_shares = before.holding.shares;
        let new_shares = old_shares + 7.5;
        let new_text = format!("{new_shares:.4}").replace('.', ",");

        assert!(shell.activate(Act::PortfolioShares));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25615)
        );
        assert_eq!(
            shell
                .template
                .as_ref()
                .map(|dialog| dialog.value_by_id(1549)),
            Some(before.account_name.clone())
        );
        let edit = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(2132)
            .unwrap();
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateControl(edit)));
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(2132, &new_text);
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert!(shell.template.is_none());

        let after = shell
            .holdings
            .iter()
            .find(|holding| {
                holding.holding.account_id == account_id
                    && holding.holding.security_id == security_id
            })
            .expect("posizione dopo il cambio quote");
        assert!((after.holding.shares - new_shares).abs() < 1e-9);
        let movements = shell
            .app
            .db
            .investment_transactions(Some(account_id))
            .expect("movimenti del conto");
        let split = movements
            .iter()
            .find(|movement| {
                movement.kind == InvestKind::Split && movement.security_id == security_id
            })
            .expect("frazionamento persistito");
        assert!((split.shares - new_shares / old_shares).abs() < 1e-9);
        assert!(split.memo.contains("Cambio quote"));
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        reopened.invest_selected = Some(account_id);
        reopened.portfolio_share_security = Some(security_id);
        assert!(reopened.activate(Act::Go(Page::Portfolio)));
        assert!(reopened.activate(Act::PortfolioShares));
        let shown = reopened
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(2132))
            .expect("dialogo riaperto");
        let shown_shares = crate::money::parse_decimal(&shown).expect("quote rilette");
        assert!((shown_shares - new_shares).abs() < 1e-9);
        remove_db(&path);
    }

    #[test]
    fn il_cambio_quote_rifiuta_una_quantita_non_valida_senza_chiudere() {
        let path = temp_db("cambio-quote-errore");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let before = shell
            .app
            .db
            .investment_transactions(None)
            .expect("movimenti della fixture")
            .len();
        assert!(shell.activate(Act::PortfolioShares));
        shell.template.as_mut().unwrap().set_value_by_id(2132, "0");
        assert!(shell.template_key(0x0D));
        assert!(shell.template.is_some(), "la finestra deve restare aperta");
        assert!(
            shell.status.contains("maggiore di zero"),
            "{}",
            shell.status
        );
        assert_eq!(
            shell
                .app
                .db
                .investment_transactions(None)
                .expect("movimenti dopo l'errore")
                .len(),
            before
        );
        remove_db(&path);
    }

    #[test]
    fn l_elimina_investimento_toglie_la_posizione_e_si_riapre() {
        let path = temp_db("elimina-investimento");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::Go(Page::Portfolio)));
        let before = shell
            .holdings
            .iter()
            .find(|holding| holding.holding.shares > 1e-9)
            .cloned()
            .expect("una posizione nella fixture");
        let account_id = before.holding.account_id;
        let security_id = before.holding.security_id;
        let symbol = before.symbol.clone();
        let account_name = before.account_name.clone();

        // Un movimento vero crea l'operazione di registro collegata che
        // l'eliminazione deve portare via con la posizione.
        let mut buy = InvestmentTx::new(
            account_id,
            security_id,
            chrono::Local::now().date_naive(),
            InvestKind::Buy,
        );
        buy.shares = 2.0;
        buy.price = crate::money::Price::from_money(Money::from_cents(1000));
        buy.memo = "Acquisto da eliminare".into();
        let movement_id = shell.app.save_investment(buy).expect("acquisto");
        shell.reload();
        let linked = shell
            .app
            .db
            .investment_transactions(Some(account_id))
            .expect("movimenti")
            .into_iter()
            .find(|movement| movement.id == movement_id)
            .and_then(|movement| movement.tx_id)
            .expect("operazione di registro collegata");
        assert!(shell.app.db.transaction(linked).expect("lettura").is_some());

        assert!(shell.activate(Act::PortfolioDelete));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(18437)
        );
        assert!(
            shell.template.as_ref().unwrap().list_len(2032) >= 1,
            "elenco popolato dal portafoglio"
        );
        let row = shell
            .portfolio_delete_index(account_id, security_id)
            .expect("posizione nell'elenco");
        assert!(shell.template.as_mut().unwrap().select_list_row(2032, row));
        shell.refresh_portfolio_delete_summary();
        // La scelta 18437 non ha il riquadro 2111: la riga vera sta nell'elenco.
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .value_by_id(2032)
            .contains(&account_name));
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25608)
        );
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .value_by_id(2111)
            .contains(&symbol));
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert!(shell.template.is_none(), "la conferma chiude la finestra");
        assert!(!shell.holdings.iter().any(|holding| {
            holding.holding.account_id == account_id && holding.holding.security_id == security_id
        }));
        drop(shell);

        let reopened = headless_app_at(&path);
        assert!(!reopened.holdings.iter().any(|holding| {
            holding.holding.account_id == account_id && holding.holding.security_id == security_id
        }));
        assert!(!reopened
            .db
            .holdings()
            .expect("aperture")
            .iter()
            .any(|holding| {
                holding.account_id == account_id && holding.security_id == security_id
            }));
        assert!(!reopened
            .db
            .investment_transactions(Some(account_id))
            .expect("movimenti")
            .iter()
            .any(|movement| movement.security_id == security_id));
        assert!(
            !reopened.db.holdings().expect("aperture").is_empty(),
            "le altre posizioni restano"
        );
        assert!(reopened.db.transaction(linked).expect("lettura").is_none());
        remove_db(&path);
    }

    #[test]
    fn l_elimina_investimento_senza_posizioni_non_apre_la_finestra() {
        let path = temp_db("elimina-investimento-vuoto");
        remove_db(&path);
        let mut app = headless_app_at(&path);
        for holding in app.db.holdings().expect("aperture") {
            app.db.delete_holding(holding.id).expect("apertura rimossa");
        }
        for movement in app.db.investment_transactions(None).expect("movimenti") {
            app.db
                .delete_investment_tx(movement.id)
                .expect("movimento rimosso");
        }
        app.reload();
        let mut shell = Shell::new(app);
        assert!(shell.holdings.is_empty(), "archivio senza posizioni");
        assert!(shell.activate(Act::PortfolioDelete));
        assert!(shell.template.is_none());
        assert!(
            shell.status.contains("Nessuna posizione"),
            "{}",
            shell.status
        );
        remove_db(&path);
    }

    #[test]
    fn l_elimina_investimento_rifiuta_la_conferma_senza_selezione() {
        let path = temp_db("elimina-investimento-senza-scelta");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::PortfolioDelete));
        shell.template.as_mut().unwrap().set_list_rows(2032, &[]);
        let before = shell.app.db.holdings().expect("aperture").len();
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(18437)
        );
        assert!(shell.status.contains("Scegliere"), "{}", shell.status);
        assert_eq!(shell.app.db.holdings().expect("aperture").len(), before);
        remove_db(&path);
    }

    #[test]
    fn l_elimina_investimento_rifiuta_una_posizione_sparita_senza_scrivere() {
        let path = temp_db("elimina-investimento-sparito");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::Go(Page::Portfolio)));
        let position = shell
            .portfolio_positions()
            .first()
            .cloned()
            .expect("posizione");
        assert!(shell.activate(Act::PortfolioDelete));
        let row = shell
            .portfolio_delete_index(position.account_id, position.security_id)
            .expect("posizione nell'elenco");
        shell.template.as_mut().unwrap().select_list_row(2032, row);
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25608)
        );

        // La posizione sparisce dall'archivio mentre la conferma è aperta.
        shell
            .app
            .db
            .delete_portfolio_position(position.account_id, position.security_id)
            .expect("rimozione esterna");
        let movements = shell
            .app
            .db
            .investment_transactions(None)
            .expect("movimenti")
            .len();
        let openings = shell.app.db.holdings().expect("aperture").len();
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25608)
        );
        assert!(shell.status.contains("non è più"), "{}", shell.status);
        assert_eq!(
            shell
                .app
                .db
                .investment_transactions(None)
                .expect("movimenti")
                .len(),
            movements
        );
        assert_eq!(shell.app.db.holdings().expect("aperture").len(), openings);
        remove_db(&path);
    }

    #[test]
    fn l_annulla_dell_elimina_investimento_non_scrive() {
        let path = temp_db("elimina-investimento-annulla");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::PortfolioDelete));
        let cancel = shell.template.as_ref().unwrap().control_index(2).unwrap();
        let openings = shell.app.db.holdings().expect("aperture").len();
        assert!(shell.activate(Act::TemplateButton(cancel)));
        assert!(shell.template.is_none());
        assert_eq!(shell.app.db.holdings().expect("aperture").len(), openings);
        remove_db(&path);
    }

    #[test]
    fn il_catalogo_apre_l_elimina_investimento_in_sola_lettura() {
        let mut shell = Shell::new(headless_app());
        assert!(shell.activate(Act::TemplateOpen(25608)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25608)
        );
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert!(
            shell.template.is_some(),
            "la finestra del catalogo resta aperta"
        );
        assert!(shell.status.contains("disattivata"), "{}", shell.status);
    }

    #[test]
    fn i_conti_del_portafoglio_escludono_un_conto_e_si_riaprono() {
        let path = temp_db("conti-portafoglio-inclusione");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let accounts = super::investimenti::portfolio_accounts_ordered(&shell);
        assert!(
            accounts.len() >= 2,
            "la fixture deve avere almeno due conti investimenti, ne ha {}",
            accounts.len()
        );
        let chosen = accounts
            .iter()
            .find(|account| {
                shell.holdings.iter().any(|holding| {
                    holding.holding.account_id == account.id && !holding.market_value.is_zero()
                })
            })
            .cloned()
            .expect("un conto investimenti con posizioni valorizzate");
        let row = accounts
            .iter()
            .position(|account| account.id == chosen.id)
            .unwrap();
        let before_total = super::investimenti::portfolio_total(&shell);
        assert!(super::investimenti::portfolio_has_account_line(
            &shell, chosen.id
        ));

        assert!(shell.activate(Act::PortfolioAccounts));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25604)
        );
        let dialog = shell.template.as_ref().unwrap();
        assert!(dialog.is_wired(), "25604 è la procedura applicativa");
        assert_eq!(dialog.list_len(1005), accounts.len());
        assert!(dialog
            .value_by_id(1005)
            .lines()
            .any(|line| line == format!("[x] {}", chosen.name)));
        let list = dialog.control_index(1005).unwrap();

        assert!(shell.activate(Act::TemplateListItem(list, row)));
        let excluded = chosen.id.to_string();
        assert_eq!(
            shell
                .app
                .db
                .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
                .as_deref(),
            Some(excluded.as_str())
        );
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .value_by_id(1005)
            .lines()
            .any(|line| line == format!("[ ] {}", chosen.name)));
        assert!(
            super::investimenti::portfolio_total(&shell) < before_total,
            "il totale del portafoglio deve scendere escludendo un conto valorizzato"
        );
        assert!(!super::investimenti::portfolio_has_account_line(
            &shell, chosen.id
        ));

        drop(shell);
        let mut reopened = Shell::new(headless_app_at(&path));
        assert!(reopened.activate(Act::PortfolioAccounts));
        assert!(reopened
            .template
            .as_ref()
            .unwrap()
            .value_by_id(1005)
            .lines()
            .any(|line| line == format!("[ ] {}", chosen.name)));
        assert_eq!(
            reopened
                .app
                .db
                .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
                .as_deref(),
            Some(excluded.as_str())
        );
        let list = reopened
            .template
            .as_ref()
            .unwrap()
            .control_index(1005)
            .unwrap();
        assert!(reopened.activate(Act::TemplateListItem(list, row)));
        assert_eq!(
            reopened
                .app
                .db
                .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
                .as_deref(),
            Some("")
        );
        assert_eq!(
            super::investimenti::portfolio_total(&reopened),
            before_total
        );
        remove_db(&path);
    }

    #[test]
    fn i_conti_del_portafoglio_spostano_e_ordinano_per_nome() {
        let path = temp_db("conti-portafoglio-ordine");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let accounts = super::investimenti::portfolio_accounts_ordered(&shell);
        assert!(accounts.len() >= 2);
        let first = accounts[0].id;
        let second = accounts[1].id;
        assert!(shell.activate(Act::PortfolioAccounts));
        let list = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1005)
            .unwrap();
        assert!(shell.template.as_mut().unwrap().select_list_row(1005, 0));
        let up = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(2109)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(up)));
        assert!(shell.status.contains("primo"), "{}", shell.status);
        assert!(shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_ORDER_SETTING)
            .is_none());

        let down = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(2110)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(down)));
        let order = shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_ORDER_SETTING)
            .expect("ordine salvato");
        assert_eq!(order.split(',').next(), Some(second.to_string().as_str()));
        let ordered = super::investimenti::portfolio_accounts_ordered(&shell);
        assert_eq!(ordered[0].id, second);
        assert_eq!(ordered[1].id, first);

        let sort = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1027)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(sort)));
        let ordered = super::investimenti::portfolio_accounts_ordered(&shell);
        let mut expected = ordered
            .iter()
            .map(|account| account.name.to_lowercase())
            .collect::<Vec<_>>();
        expected.sort();
        let shown = ordered
            .iter()
            .map(|account| account.name.to_lowercase())
            .collect::<Vec<_>>();
        assert_eq!(shown, expected);
        let sorted_order = shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_ORDER_SETTING)
            .expect("ordine per nome salvato");
        drop(shell);
        let reopened = Shell::new(headless_app_at(&path));
        assert_eq!(
            reopened
                .app
                .db
                .setting(super::investimenti::PORTFOLIO_ORDER_SETTING),
            Some(sorted_order)
        );
        assert_eq!(
            super::investimenti::portfolio_accounts_ordered(&reopened)
                .iter()
                .map(|account| account.id)
                .collect::<Vec<_>>(),
            ordered.iter().map(|account| account.id).collect::<Vec<_>>()
        );
        let _ = list;
        remove_db(&path);
    }

    #[test]
    fn il_nuovo_conto_dai_conti_apre_il_modulo_e_riapre_il_dialogo() {
        let path = temp_db("conti-portafoglio-nuovo");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let before = super::investimenti::portfolio_accounts_ordered(&shell).len();
        assert!(shell.activate(Act::PortfolioAccounts));
        let new = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1028)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(new)));
        assert!(shell.template.is_none());
        let form = shell.form.as_ref().expect("modulo Nuovo conto");
        assert_eq!(form.kind, FormKind::AccountNew);
        assert_eq!(form.fields[1].index, 3, "tipo Investimenti preselezionato");
        assert!(shell.portfolio_accounts_reopen);
        shell.form.as_mut().unwrap().fields[0].value = "Fondo di prova".into();
        assert!(shell.activate(Act::FormOk));
        assert!(shell.form.is_none());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25604),
            "al salvataggio si riapre Conti del portafoglio"
        );
        let accounts = super::investimenti::portfolio_accounts_ordered(&shell);
        assert_eq!(accounts.len(), before + 1);
        let created = accounts
            .iter()
            .find(|account| account.name == "Fondo di prova")
            .expect("conto creato nel modello");
        assert!(shell
            .template
            .as_ref()
            .unwrap()
            .value_by_id(1005)
            .lines()
            .any(|line| line == format!("[x] {}", created.name)));
        assert!(shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
            .is_none());
        drop(shell);
        let reopened = headless_app_at(&path);
        assert!(reopened
            .accounts
            .iter()
            .any(|account| account.name == "Fondo di prova"
                && account.kind == AccountKind::Investment));
        remove_db(&path);
    }

    #[test]
    fn i_conti_senza_conti_non_scrivono() {
        let (path, mut shell) = empty_investment_shell("conti-portafoglio-vuoto");
        assert!(shell.activate(Act::PortfolioAccounts));
        assert_eq!(shell.template.as_ref().unwrap().list_len(1005), 0);
        assert!(shell.status.contains("Nessun conto"), "{}", shell.status);
        let up = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(2109)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(up)));
        assert!(shell.status.contains("Scegliere"), "{}", shell.status);
        let sort = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1027)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(sort)));
        assert!(shell.status.contains("Nessun conto"), "{}", shell.status);
        assert!(shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
            .is_none());
        assert!(shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_ORDER_SETTING)
            .is_none());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25604),
            "gli errori lasciano aperta la finestra"
        );
        remove_db(&path);
    }

    #[test]
    fn i_conti_rifiutano_un_conto_sparito_senza_scrivere() {
        let path = temp_db("conti-portafoglio-sparito");
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        assert!(shell.activate(Act::PortfolioAccounts));
        let missing = shell.portfolio_accounts_ids[0];
        shell.app.db.delete_account(missing).expect("conto rimosso");
        shell.app.reload();
        assert!(!shell
            .app
            .accounts
            .iter()
            .any(|account| account.id == missing));
        let list = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1005)
            .unwrap();
        assert!(shell.activate(Act::TemplateListItem(list, 0)));
        assert!(shell.status.contains("non è più"), "{}", shell.status);
        assert!(shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_EXCLUDED_SETTING)
            .is_none());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(25604)
        );
        remove_db(&path);
    }

    #[test]
    fn il_catalogo_apre_i_conti_del_portafoglio_in_sola_lettura() {
        let mut shell = Shell::new(headless_app());
        assert!(shell.activate(Act::TemplateOpen(25604)));
        let new = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1028)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(new)));
        assert!(
            shell.template.is_some(),
            "la finestra del catalogo resta aperta"
        );
        assert!(shell.form.is_none(), "il catalogo non apre moduli");
        assert!(
            shell.status.contains("non è ancora cablata"),
            "{}",
            shell.status
        );
        assert!(shell
            .app
            .db
            .setting(super::investimenti::PORTFOLIO_ORDER_SETTING)
            .is_none());
    }
}

pub(super) fn handle_menu(hwnd: Hwnd, shell: &mut Shell, command: usize) {
    // Finché l'archivio è bloccato nessun comando dei menu può leggere o
    // scrivere i dati: l'unica via è la password nella finestra d'apertura.
    if shell.app.locked && command != CMD_BASE + 100 {
        return;
    }
    match menu_action(command) {
        // «Esci» passa dalla stessa domanda della X.
        Some(MenuAction::Exit) => unsafe {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        },
        Some(MenuAction::Act(act)) => {
            shell.activate(act);
        }
        None => {}
    }
    unsafe { InvalidateRect(hwnd, std::ptr::null(), 0) };
}

#[cfg(test)]
mod loan_modify_tests {
    use super::*;
    use crate::ui::app::headless_app_at;
    use std::path::{Path, PathBuf};

    fn temp_db(label: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "money_loan_modify_{label}_{}_{}.db",
            std::process::id(),
            unique
        ))
    }

    fn remove_db(path: &Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    fn tx_count(shell: &Shell, account_id: i64) -> i64 {
        shell
            .app
            .db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions WHERE account_id=?1",
                [account_id],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn shell_with_loan(label: &str) -> (PathBuf, Shell, i64) {
        let path = temp_db(label);
        remove_db(&path);
        let mut shell = Shell::new(headless_app_at(&path));
        let mut account = Account::new("Mutuo di prova", AccountKind::Loan);
        let id = shell
            .app
            .db
            .save_account(&mut account)
            .expect("conto prestito");
        let start = chrono::Local::now().date_naive() + chrono::Duration::days(30);
        shell
            .app
            .setup_loan(
                id,
                Money::from_units(10_000),
                5.0,
                12,
                loans::LoanMethod::French,
                start,
                Money::ZERO,
                Money::ZERO,
            )
            .expect("piano del prestito");
        shell.reload();
        shell.loan_account = Some(id);
        shell.loan_modify_account = Some(id);
        (path, shell, id)
    }

    fn open_payment(shell: &mut Shell) -> usize {
        assert!(shell.activate(Act::Go(Page::Loans)));
        assert!(shell.activate(Act::LoanModify));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12345)
        );
        let payment = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1063)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(payment)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12347)
        );
        payment
    }

    fn open_rate(shell: &mut Shell) -> usize {
        assert!(shell.activate(Act::Go(Page::Loans)));
        assert!(shell.activate(Act::LoanModify));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12345)
        );
        let rate = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1064)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(rate)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12348)
        );
        rate
    }

    #[test]
    fn il_tasso_si_ricalcola_nel_riepilogo_e_si_riapre() {
        let (path, mut shell, id) = shell_with_loan("tasso");
        let before_tx = tx_count(&shell, id);
        open_rate(&mut shell);
        let dialog = shell.template.as_ref().unwrap();
        assert_eq!(dialog.value_by_id(13139), "5%");
        assert!(
            dialog.value_by_id(1069).is_empty(),
            "colonna straordinaria nascosta"
        );
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(1069, "7,25");
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12346),
            "il riepilogo originale deve precedere la scrittura"
        );
        let summary = shell.template.as_ref().unwrap();
        assert_eq!(summary.value_by_id(1068), date_it(crate::model::today()));
        assert_eq!(summary.value_by_id(13143), "0");
        assert!(summary.value_by_id(13141).contains("866"));
        assert!(
            summary.value_by_id(13142).is_empty(),
            "senza rata straordinaria la colonna resta vuota"
        );
        assert_eq!(
            shell.app.db.loan_terms(id).unwrap().unwrap().annual_rate,
            5.0,
            "il riepilogo non deve ancora scrivere"
        );
        assert!(shell.template_key(0x0D));
        assert!(shell.template.is_none(), "la conferma chiude il riepilogo");

        let terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        assert!((terms.annual_rate - 7.25).abs() < 1e-9);
        let plan = shell.app.db.loan_plan(id).unwrap();
        assert_eq!(plan.len(), 12);
        assert_eq!(plan.last().unwrap().balance, Money::ZERO);
        assert_eq!(
            plan.iter().map(|row| row.principal).sum::<Money>(),
            terms.principal
        );
        assert_eq!(tx_count(&shell, id), before_tx, "nessun movimento nuovo");
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        reopened.loan_account = Some(id);
        reopened.loan_modify_account = Some(id);
        assert!(reopened.activate(Act::LoanModify));
        let rate = reopened
            .template
            .as_ref()
            .unwrap()
            .control_index(1064)
            .unwrap();
        assert!(reopened.activate(Act::TemplateButton(rate)));
        assert!(
            reopened
                .template
                .as_ref()
                .unwrap()
                .value_by_id(1069)
                .is_empty(),
            "il nuovo tasso si digita, non si precompila"
        );
        drop(reopened);
        remove_db(&path);
    }

    #[test]
    fn il_prestito_si_rinomina_e_le_operazioni_restano() {
        let (path, mut shell, id) = shell_with_loan("rinomina");
        let before_tx = tx_count(&shell, id);
        assert!(shell.activate(Act::Go(Page::Loans)));
        assert!(shell.activate(Act::LoanModify));
        let rename = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1065)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(rename)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(16169)
        );
        assert_eq!(
            shell.template.as_ref().unwrap().value_by_id(16170),
            "Mutuo di prova"
        );
        assert_eq!(
            shell.template.as_ref().unwrap().value_by_id(16171),
            "Mutuo di prova",
            "il nuovo nome parte dal nome corrente, non da un campo vuoto"
        );
        assert_eq!(
            shell.template.as_ref().unwrap().value_by_id(16172),
            "Mutuo di prova"
        );
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(16171, "Mutuo rinominato");
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(16172, "Mutuoh rinominatoh");
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert!(shell.template.is_none());
        let account = shell.app.db.account(id).unwrap().unwrap();
        assert_eq!(account.name, "Mutuo rinominato");
        assert_eq!(account.phonetic, "Mutuoh rinominatoh");
        assert_eq!(tx_count(&shell, id), before_tx);
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        reopened.loan_account = Some(id);
        reopened.loan_modify_account = Some(id);
        assert!(reopened.activate(Act::LoanModify));
        let rename = reopened
            .template
            .as_ref()
            .unwrap()
            .control_index(1065)
            .unwrap();
        assert!(reopened.activate(Act::TemplateButton(rename)));
        assert_eq!(
            reopened.template.as_ref().unwrap().value_by_id(16170),
            "Mutuo rinominato"
        );
        assert_eq!(
            reopened.template.as_ref().unwrap().value_by_id(16172),
            "Mutuoh rinominatoh",
            "il fonetico si rilegge dall'archivio"
        );
        drop(reopened);
        remove_db(&path);
    }

    #[test]
    fn il_tasso_rifiuta_valori_non_validi_senza_scrivere() {
        let (path, mut shell, id) = shell_with_loan("tasso-errore");
        open_rate(&mut shell);
        let before_rate = shell.app.db.loan_terms(id).unwrap().unwrap().annual_rate;
        let before_plan = shell.app.db.loan_plan(id).unwrap();
        for raw in ["", "abc", "-1", "101"] {
            shell.template.as_mut().unwrap().set_value_by_id(1069, raw);
            assert!(shell.template_key(0x0D));
            assert_eq!(
                shell.template.as_ref().map(|dialog| dialog.template_id()),
                Some(12348),
                "la finestra resta aperta per {raw:?}"
            );
            assert!(!shell.status.is_empty(), "messaggio per {raw:?}");
            assert_eq!(
                shell.app.db.loan_terms(id).unwrap().unwrap().annual_rate,
                before_rate,
                "nessuna scrittura per {raw:?}"
            );
            assert_eq!(
                shell.app.db.loan_plan(id).unwrap(),
                before_plan,
                "piano intatto per {raw:?}"
            );
        }
        remove_db(&path);
    }

    #[test]
    fn senza_prestito_o_senza_condizioni_non_apre_la_modifica() {
        let path = temp_db("senza-prestito");
        remove_db(&path);
        let mut app = headless_app_at(&path);
        for account in app.accounts.clone() {
            if account.kind == AccountKind::Loan {
                app.db.delete_account(account.id).expect("conto rimosso");
            }
        }
        app.reload();
        let mut shell = Shell::new(app);
        assert!(shell.activate(Act::LoanModify));
        assert!(shell.template.is_none());
        assert!(shell.status.contains("Nessun prestito"), "{}", shell.status);
        drop(shell);

        let mut app = headless_app_at(&path);
        for account in app.accounts.clone() {
            if account.kind == AccountKind::Loan {
                app.db.delete_account(account.id).expect("conto rimosso");
            }
        }
        let mut account = Account::new("Solo condizioni mancanti", AccountKind::Loan);
        let id = app.db.save_account(&mut account).expect("conto");
        app.reload();
        let mut shell = Shell::new(app);
        shell.loan_account = Some(id);
        shell.loan_modify_account = Some(id);
        assert!(shell.activate(Act::LoanModify));
        assert!(shell.template.is_none());
        assert!(shell.status.contains("condizioni"), "{}", shell.status);
        remove_db(&path);
    }

    #[test]
    fn la_conferma_rifiuta_un_prestito_sparito_senza_scrivere() {
        let (path, mut shell, id) = shell_with_loan("sparito");
        open_rate(&mut shell);
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(1069, "7,25");
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12346)
        );
        shell.app.db.delete_account(id).expect("conto rimosso");
        shell.app.reload();
        assert!(shell.template_key(0x0D));
        assert!(shell.status.contains("non è più"), "{}", shell.status);
        // La cancellazione del conto porta via per cascata anche condizioni e
        // piano: l'assenza di entrambi prova che la conferma non ha ricreato
        // dati per un conto che non esiste più.
        assert!(shell.app.db.loan_terms(id).unwrap().is_none());
        assert!(shell.app.db.loan_plan(id).unwrap().is_empty());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12346)
        );
        remove_db(&path);
    }

    #[test]
    fn senza_rate_future_e_rinomina_vuota_non_scrivono() {
        let (path, mut shell, id) = shell_with_loan("limiti");
        let mut terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        terms.paid = 12;
        shell.app.db.save_loan_terms(&terms).unwrap();
        assert!(shell.activate(Act::Go(Page::Loans)));
        assert!(shell.activate(Act::LoanModify));
        let rate = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1064)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(rate)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12345),
            "senza rate future non si apre il cambio tasso"
        );
        assert!(shell.status.contains("rate future"), "{}", shell.status);
        let rename = shell
            .template
            .as_ref()
            .unwrap()
            .control_index(1065)
            .unwrap();
        assert!(shell.activate(Act::TemplateButton(rename)));
        shell.template.as_mut().unwrap().set_value_by_id(16171, "");
        let ok = shell.template.as_ref().unwrap().control_index(1).unwrap();
        assert!(shell.activate(Act::TemplateButton(ok)));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(16169)
        );
        assert_eq!(
            shell.app.db.account(id).unwrap().unwrap().name,
            "Mutuo di prova"
        );
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(16171, "Da annullare");
        let cancel = shell.template.as_ref().unwrap().control_index(2).unwrap();
        assert!(shell.activate(Act::TemplateButton(cancel)));
        assert!(shell.template.is_none());
        assert_eq!(
            shell.app.db.account(id).unwrap().unwrap().name,
            "Mutuo di prova"
        );
        remove_db(&path);
    }

    #[test]
    fn il_pagamento_ricalcola_il_tasso_e_il_riepilogo_mostra_le_spese() {
        let (path, mut shell, id) = shell_with_loan("pagamento");
        let before_tx = tx_count(&shell, id);
        let before_plan = shell.app.db.loan_plan(id).unwrap();
        open_payment(&mut shell);
        let dialog = shell.template.as_ref().unwrap();
        assert_eq!(
            dialog.value_by_id(13146),
            "",
            "l'originale apre la casella vuota"
        );
        assert!(dialog.value_by_id(13149).is_empty());
        assert_eq!(
            dialog.value_by_id(1067),
            format_money_number(before_plan[0].payment)
        );
        assert!(dialog.value_by_id(13450).is_empty());
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(13146, "900,00");
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12346),
            "il riepilogo originale deve precedere la scrittura"
        );
        let summary = shell.template.as_ref().unwrap();
        assert_eq!(summary.value_by_id(13143), "0");
        assert_eq!(summary.value_by_id(1066), "0,00");
        assert!(
            !summary.value_by_id(1067).is_empty(),
            "totale rata mai vuoto"
        );
        assert_ne!(summary.value_by_id(13139), "5,00%");
        assert!(
            !summary.value_by_id(13141).is_empty(),
            "colonna normale mai vuota"
        );
        assert!(
            summary.value_by_id(13142).is_empty(),
            "senza rata straordinaria la colonna straordinaria resta vuota"
        );
        assert!(
            !summary.value_by_id(1067).is_empty(),
            "totale normale mai vuoto"
        );
        assert!(
            summary.value_by_id(1069).is_empty(),
            "totale straordinario vuoto senza rata extra"
        );
        assert_eq!(
            shell.app.db.loan_terms(id).unwrap().unwrap().annual_rate,
            5.0,
            "il riepilogo non deve ancora scrivere"
        );
        assert!(shell.template_key(0x0D));
        assert!(shell.template.is_none(), "la conferma chiude il riepilogo");

        let terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        assert!((terms.annual_rate - 5.0).abs() > 0.1, "tasso ricalcolato");
        let plan = shell.app.db.loan_plan(id).unwrap();
        assert_eq!(plan.len(), before_plan.len());
        assert_eq!(
            plan.iter().map(|row| row.date).collect::<Vec<_>>(),
            before_plan.iter().map(|row| row.date).collect::<Vec<_>>(),
            "date e durata restano quelle"
        );
        assert_eq!(plan.last().unwrap().balance, Money::ZERO);
        assert_eq!(
            plan.iter().map(|row| row.principal).sum::<Money>(),
            terms.principal
        );
        assert!(
            (plan[0].payment.units() - 900.0).abs() <= 1.0,
            "rata {}",
            plan[0].payment.units()
        );
        assert_eq!(tx_count(&shell, id), before_tx, "nessun movimento nuovo");
        drop(shell);

        let mut reopened = Shell::new(headless_app_at(&path));
        reopened.loan_account = Some(id);
        reopened.loan_modify_account = Some(id);
        assert!(reopened.activate(Act::LoanModify));
        let payment = reopened
            .template
            .as_ref()
            .unwrap()
            .control_index(1063)
            .unwrap();
        assert!(reopened.activate(Act::TemplateButton(payment)));
        assert_eq!(
            reopened
                .template
                .as_ref()
                .map(|dialog| dialog.template_id()),
            Some(12347)
        );
        assert!(
            reopened
                .template
                .as_ref()
                .unwrap()
                .value_by_id(13146)
                .is_empty(),
            "la casella del nuovo importo è vuota nell'originale"
        );
        drop(reopened);
        remove_db(&path);
    }

    #[test]
    fn la_rata_straordinaria_si_salva_e_ricalcola_solo_il_futuro() {
        let (path, mut shell, id) = shell_with_loan("straordinaria");
        let before_plan = shell.app.db.loan_plan(id).unwrap();
        open_payment(&mut shell);
        shell.template.as_mut().unwrap().set_value_by_id(13146, "");
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(13149, "50,00");
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12346)
        );
        assert_eq!(
            shell.template.as_ref().unwrap().value_by_id(13139),
            "5%",
            "la casella vuota calcola l'importo senza cambiare il tasso"
        );
        assert!(shell.template_key(0x0D));
        assert!(shell.template.is_none());

        let terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        assert_eq!(terms.extra_payment, Money::from_units(50));
        assert!((terms.annual_rate - 5.0).abs() < 1e-9);
        let plan = shell.app.db.loan_plan(id).unwrap();
        assert_eq!(
            plan[0].payment,
            before_plan[0].payment + Money::from_units(50),
            "la rata straordinaria entra nel pagamento"
        );
        assert_eq!(plan.last().unwrap().balance, Money::ZERO);
        assert_eq!(
            plan.iter().map(|row| row.principal).sum::<Money>(),
            terms.principal
        );
        remove_db(&path);
    }

    #[test]
    fn il_pagamento_vuoto_calcola_l_importo_senza_scrivere() {
        let (path, mut shell, id) = shell_with_loan("pagamento-vuoto");
        let before_terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        let before_plan = shell.app.db.loan_plan(id).unwrap();
        open_payment(&mut shell);
        shell.template.as_mut().unwrap().set_value_by_id(13146, "");
        shell
            .template
            .as_mut()
            .unwrap()
            .set_value_by_id(13149, "0,00");
        assert!(shell.template_key(0x0D));
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12346)
        );
        assert!(shell.template_key(0x0D));
        assert!(shell.template.is_none());
        assert!(
            shell.status.contains("Nessuna modifica"),
            "{}",
            shell.status
        );
        let terms = shell.app.db.loan_terms(id).unwrap().unwrap();
        assert_eq!(terms.annual_rate, before_terms.annual_rate);
        assert_eq!(terms.extra_payment, before_terms.extra_payment);
        assert_eq!(shell.app.db.loan_plan(id).unwrap(), before_plan);
        remove_db(&path);
    }

    #[test]
    fn il_pagamento_rifiuta_importi_non_validi_senza_scrivere() {
        let (path, mut shell, id) = shell_with_loan("pagamento-errore");
        open_payment(&mut shell);
        let before_rate = shell.app.db.loan_terms(id).unwrap().unwrap().annual_rate;
        let before_plan = shell.app.db.loan_plan(id).unwrap();
        for (regular, extra) in [
            ("abc", "0,00"),
            ("0,00", "0,00"),
            ("-10,00", "0,00"),
            ("900,00", "-5,00"),
            ("10,00", "0,00"),
        ] {
            shell
                .template
                .as_mut()
                .unwrap()
                .set_value_by_id(13146, regular);
            shell
                .template
                .as_mut()
                .unwrap()
                .set_value_by_id(13149, extra);
            assert!(shell.template_key(0x0D), "{regular}/{extra}");
            assert_eq!(
                shell.template.as_ref().map(|dialog| dialog.template_id()),
                Some(12347),
                "la finestra resta aperta per {regular}/{extra}"
            );
            assert!(!shell.status.is_empty(), "messaggio per {regular}/{extra}");
            assert_eq!(
                shell.app.db.loan_terms(id).unwrap().unwrap().annual_rate,
                before_rate,
                "nessuna scrittura per {regular}/{extra}"
            );
            assert_eq!(
                shell.app.db.loan_plan(id).unwrap(),
                before_plan,
                "piano intatto per {regular}/{extra}"
            );
        }
        remove_db(&path);
    }
}
