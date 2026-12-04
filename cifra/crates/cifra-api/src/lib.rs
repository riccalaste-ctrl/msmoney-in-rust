//! Superficie applicativa: DTO stabili, comandi e seed dimostrativo.
//!
//! Regola di ARCHITECTURE §8: **tutta** la logica finanziaria vive nei crate
//! Rust; il front-end riceve solo valori già calcolati e formattati. I tipi qui
//! sotto sono esportati in TypeScript con `tauri-specta` durante i test.

#![forbid(unsafe_code)]

mod seed;
pub use seed::seed_demo;
pub mod security;
pub use security::SecurityVault;

use chrono::{Datelike, Months, NaiveDate};
use cifra_crypto::{sha256, CryptoError};
use cifra_domain::Period;
use cifra_domain::{
    Account, AccountId, AccountKind, Cadence, Category, CategoryId, CategoryKind, CategoryRule,
    CostMethod, EntryStatus, ExposureDimension, FxPoint, IncomeEvent, IncomeEventKind,
    JournalEntry, Loan, Lot, LotDisposal, LotId, LotSplit, LotTransfer, Posting, PricePoint,
    RuleKind, Security, SecurityExposure, SecurityId, SecurityKind,
};
use cifra_engine as engine;
use cifra_import::{BankProfile, ColumnMap, Format};
use cifra_invest::{
    allocation as investment_allocation, effective_n, hhi, real_value, ter_cost, yield_on_cost,
};
use cifra_invest::{
    lots::{dispose, DisposalOutcome, LotPosition},
    portfolio as invest_portfolio, Position,
};
use cifra_market as market;
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_report::{Report, Section, Table};
use cifra_store::{Store, StoreError};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::str::FromStr;
use thiserror::Error;

/// Errori della superficie applicativa.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("dati: {0}")]
    Store(#[from] cifra_store::StoreError),
    #[error("motore: {0}")]
    Engine(#[from] engine::EngineError),
    #[error("dominio: {0}")]
    Domain(#[from] cifra_domain::DomainError),
    #[error("importo: {0}")]
    Money(#[from] cifra_money::MoneyError),
    #[error("investimenti: {0}")]
    Invest(#[from] cifra_invest::portfolio::PortfolioError),
    #[error("pianificazione: {0}")]
    Plan(#[from] cifra_plan::PlanError),
    #[error("report: {0}")]
    Report(#[from] cifra_report::ReportError),
    #[error("import: {0}")]
    Import(#[from] cifra_import::ImportError),
    #[error("crittografia: {0}")]
    Crypto(String),
    #[error("parametro non valido: {0}")]
    Invalid(String),
    #[error("rete non disponibile: {0}")]
    Network(String),
    #[error("elemento non trovato: {0}")]
    NotFound(String),
    #[error("operazione non consentita: {0}")]
    Conflict(String),
    #[error("operazione non annullabile")]
    NothingToUndo,
}

impl ApiError {
    /// Codice stabile per il client: il testo può cambiare, il codice no.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Store(_) => "store",
            Self::Engine(_) => "engine",
            Self::Domain(_) => "domain",
            Self::Money(_) => "money",
            Self::Invest(_) => "invest",
            Self::Plan(_) => "plan",
            Self::Report(_) => "report",
            Self::Import(_) => "import",
            Self::Crypto(_) => "crypto",
            Self::Invalid(_) => "invalid",
            Self::Network(_) => "network",
            Self::NotFound(_) => "not_found",
            Self::Conflict(_) => "conflict",
            Self::NothingToUndo => "nothing_to_undo",
        }
    }
}

#[cfg(test)]
mod error_codes {
    use super::ApiError;

    #[test]
    fn espone_codici_stabili_per_il_client() {
        assert_eq!(ApiError::Invalid("x".into()).code(), "invalid");
        assert_eq!(ApiError::NotFound("x".into()).code(), "not_found");
        assert_eq!(ApiError::Conflict("x".into()).code(), "conflict");
        assert_eq!(ApiError::Network("x".into()).code(), "network");
        assert_eq!(ApiError::NothingToUndo.code(), "nothing_to_undo");
    }
}

/// Importo formattato in italiano, con i minor unit per i calcoli del client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MoneyDto {
    pub minor: i64,
    pub currency: String,
    /// Es. «2.000,00 €»: formattazione fatta in Rust, mai in TypeScript.
    pub text: String,
}

impl MoneyDto {
    pub fn zero(currency: Currency) -> Self {
        Self::from(&Money::zero(currency))
    }
}

impl From<&Money> for MoneyDto {
    fn from(money: &Money) -> Self {
        Self {
            minor: money.minor(),
            currency: money.currency().code().to_string(),
            text: money.format_it(),
        }
    }
}

impl From<Money> for MoneyDto {
    fn from(money: Money) -> Self {
        Self::from(&money)
    }
}

/// Conto con saldo alla data richiesta.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AccountDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub kind_label: String,
    pub balance: MoneyDto,
    pub currency: String,
    pub converted_balance: Option<MoneyDto>,
    pub in_overview: bool,
}

/// Categoria con totale del periodo.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CategoryDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub essential: bool,
    pub total: MoneyDto,
}

/// Nodo del Sankey.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SankeyNodeDto {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub amount: MoneyDto,
}

/// Flusso del Sankey.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SankeyLinkDto {
    pub source: String,
    pub target: String,
    pub amount: MoneyDto,
}

/// Sankey completo.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SankeyDto {
    pub nodes: Vec<SankeyNodeDto>,
    pub links: Vec<SankeyLinkDto>,
    pub total_income: MoneyDto,
    pub total_expenses: MoneyDto,
    pub savings: MoneyDto,
    pub deficit: MoneyDto,
}

/// Conto economico del periodo.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct StatementDto {
    pub income: Vec<CategoryDto>,
    pub expenses: Vec<CategoryDto>,
    pub total_income: MoneyDto,
    pub total_expenses: MoneyDto,
    pub net: MoneyDto,
    /// Risparmio sul reddito in percentuale, es. «18,4%».
    pub savings_rate: String,
}

/// Ripartizione per beneficiario.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ReportPayeeDto {
    /// `None` per i movimenti senza beneficiario.
    pub name: Option<String>,
    pub kind: String,
    pub total: MoneyDto,
    pub share: String,
    pub count: u32,
}

/// Ripartizione per conto patrimoniale.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ReportAccountDto {
    /// `None` per i movimenti senza un conto patrimoniale collegato.
    pub name: Option<String>,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub net: MoneyDto,
    pub count: u32,
}

/// Categoria a confronto col periodo precedente.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ReportCategoryDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub current: MoneyDto,
    pub previous: MoneyDto,
    pub delta: MoneyDto,
    /// `None` quando il periodo precedente è zero.
    pub change: Option<String>,
}

/// Confronto tra il periodo scelto e quello precedente.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ReportComparisonDto {
    pub label: String,
    pub start: String,
    pub end: String,
    pub total_income: MoneyDto,
    pub total_expenses: MoneyDto,
    pub net: MoneyDto,
    pub income_delta: MoneyDto,
    pub expenses_delta: MoneyDto,
    pub net_delta: MoneyDto,
    pub income_change: Option<String>,
    pub expenses_change: Option<String>,
    pub net_change: Option<String>,
    pub categories: Vec<ReportCategoryDto>,
}

/// Rendiconto del periodo: conto economico, beneficiari, conti e confronto.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ReportDto {
    pub period_label: String,
    pub start: String,
    pub end: String,
    pub statement: StatementDto,
    pub payees: Vec<ReportPayeeDto>,
    pub accounts: Vec<ReportAccountDto>,
    pub comparison: ReportComparisonDto,
}

/// Richiesta di export di un report per mese, trimestre o anno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ReportExportRequest {
    /// `2026-11`, `2026-Q4` oppure `2026`.
    pub period: String,
    /// `pdf` oppure `xlsx`.
    pub format: String,
}

/// File esportato, già codificato per il download nel webview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ExportFileDto {
    pub file_name: String,
    pub content_base64: String,
    pub size: u64,
}

fn category_dto(total: &engine::CategoryTotal, kind: &str) -> CategoryDto {
    CategoryDto {
        id: total
            .category_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "senza-categoria".into()),
        name: total.name.clone(),
        kind: kind.into(),
        essential: total.essential,
        total: MoneyDto::from(&total.total),
    }
}

fn statement_dto(statement: &engine::IncomeStatement) -> StatementDto {
    StatementDto {
        income: statement
            .income
            .iter()
            .map(|total| category_dto(total, "income"))
            .collect(),
        expenses: statement
            .expenses
            .iter()
            .map(|total| category_dto(total, "expense"))
            .collect(),
        total_income: MoneyDto::from(&statement.total_income),
        total_expenses: MoneyDto::from(&statement.total_expenses),
        net: MoneyDto::from(&statement.net),
        savings_rate: percent(statement.savings_rate),
    }
}

fn change_percent(delta: i64, previous: i64) -> Option<String> {
    if previous == 0 {
        return None;
    }
    Some(percent(
        Decimal::from(delta) / Decimal::from(previous.abs()),
    ))
}

/// Avanzamento di un budget.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct BudgetLineDto {
    pub category_id: String,
    pub name: String,
    pub budget: MoneyDto,
    /// Riporto dei periodi precedenti, positivo o negativo.
    pub carry: MoneyDto,
    /// Budget più riporto: l'importo realmente disponibile.
    pub available: MoneyDto,
    pub spent: MoneyDto,
    pub remaining: MoneyDto,
    pub usage: String,
    /// 1 = mensile, 12 = annuale.
    pub months: u32,
    pub carry_over: bool,
    pub over: bool,
}

/// Partita di fatturazione gestionale (non fiscale).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InvoiceDto {
    pub id: String,
    pub number: String,
    pub customer: String,
    pub description: String,
    pub issued_on: String,
    pub due_on: String,
    pub amount: MoneyDto,
    pub paid_on: Option<String>,
    /// `open`, `overdue` o `paid`.
    pub status: String,
    pub overdue: bool,
    pub days_overdue: i64,
}

/// Situazione della fatturazione: partite aperte, scadute e incassate.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct BillingDto {
    pub as_of: String,
    pub outstanding: MoneyDto,
    pub overdue: MoneyDto,
    pub paid: MoneyDto,
    pub open_count: u32,
    pub overdue_count: u32,
    pub paid_count: u32,
    pub invoices: Vec<InvoiceDto>,
}

/// Nuova fattura gestionale. Il numero, se vuoto, è progressivo per anno.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct NewInvoiceDto {
    pub customer: String,
    pub number: String,
    pub description: String,
    pub issued_on: String,
    pub due_on: String,
    pub amount_minor: i64,
    pub category_id: String,
}

/// Incasso di una fattura: il denaro entra nel conto indicato.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InvoicePayDto {
    pub id: String,
    pub account_id: String,
    pub date: String,
}

/// Insight locale con motivazione visibile.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InsightDto {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub because: String,
    pub amount: MoneyDto,
}

/// Richiesta di silenziamento: `id` null ripristina tutte le osservazioni.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InsightSilenceRequest {
    pub id: Option<String>,
    pub silenced: bool,
}

/// Soglie scelte dall'utente per gli insight locali.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct InsightSettingsDto {
    /// Peso massimo di una singola posizione prima dell'avviso (1–100).
    pub concentration_percent: u32,
}

/// Chiave `app_meta` delle osservazioni silenziate.
const SILENCED_INSIGHTS_KEY: &str = "insights.silenced";

/// Chiave `app_meta` della soglia di concentrazione scelta dall'utente.
const INSIGHT_CONCENTRATION_KEY: &str = "insights.concentration_percent";
const DEFAULT_CONCENTRATION_PERCENT: u32 = 25;

/// Chiave `app_meta` dei filtri salvati del registro.
const SAVED_LEDGER_FILTERS_KEY: &str = "ledger.saved_filters";
const MAX_SAVED_FILTERS: usize = 50;

/// Scadenza imminente.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct UpcomingDto {
    pub id: String,
    pub name: String,
    pub due_on: String,
    pub amount: MoneyDto,
    pub days: i64,
    pub cadence: String,
}

/// Punto mensile entrate/uscite.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MonthlyFlowDto {
    pub month: String,
    pub label: String,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub net: MoneyDto,
}

/// Patrimonio della data.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct NetWorthDto {
    pub as_of: String,
    pub liquid: MoneyDto,
    pub invested: MoneyDto,
    pub other_assets: MoneyDto,
    pub assets: MoneyDto,
    pub liabilities: MoneyDto,
    pub net: MoneyDto,
}

/// Reddito passivo.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PassiveIncomeDto {
    pub trailing: MoneyDto,
    pub monthly_average: MoneyDto,
    pub forecast_12m: MoneyDto,
    /// `history` se la previsione usa solo i 12 mesi trascorsi; `scheduled` se
    /// esistono proventi futuri inseriti che superano lo storico.
    pub forecast_basis: String,
    /// Rendimento sul costo dell'intero portafoglio, assente senza costo.
    pub yield_on_cost: Option<String>,
    /// Rendimento corrente sul valore di mercato, assente senza valore.
    pub current_yield: Option<String>,
    pub instruments: Vec<InstrumentIncomeDto>,
    pub calendar: Vec<IncomeCalendarItemDto>,
    /// Voci escluse dai totali perché manca il cambio alla data.
    pub missing_fx: Vec<String>,
}

/// Rendimento dei proventi per singolo strumento.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InstrumentIncomeDto {
    pub security_id: String,
    pub name: String,
    pub kind_label: String,
    pub trailing_income: MoneyDto,
    pub cost: MoneyDto,
    pub market_value: MoneyDto,
    /// Assente quando non ci sono proventi o il costo non è positivo.
    pub yield_on_cost: Option<String>,
    /// Assente quando non ci sono proventi o il valore non è positivo.
    pub current_yield: Option<String>,
    pub event_count: u32,
}

/// Voce del calendario dei proventi.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct IncomeCalendarItemDto {
    pub date: String,
    pub label: String,
    pub kind: String,
    pub kind_label: String,
    pub gross: MoneyDto,
    /// Vero per una data successiva alla fine del periodo scelto.
    pub scheduled: bool,
    pub security_id: Option<String>,
}

/// Tutto ciò che serve alla Panoramica, in una sola risposta.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct OverviewDto {
    pub period_label: String,
    pub period_start: String,
    pub period_end: String,
    pub base: String,
    pub net_worth: NetWorthDto,
    pub statement: StatementDto,
    pub sankey: SankeyDto,
    pub budgets: Vec<BudgetLineDto>,
    pub insights: Vec<InsightDto>,
    pub silenced_insights: Vec<String>,
    pub upcoming: Vec<UpcomingDto>,
    pub monthly: Vec<MonthlyFlowDto>,
    pub passive: PassiveIncomeDto,
}

/// Riga del registro.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct LedgerRowDto {
    /// Identità stabile della riga (posting): un trasferimento ha due lati con
    /// lo stesso `id` di scrittura ma posting distinti.
    pub posting_id: String,
    pub id: String,
    pub date: String,
    pub account: String,
    pub category: String,
    pub payee: String,
    pub memo: String,
    pub amount: MoneyDto,
    pub kind: String,
    pub status: String,
    /// Quote della scrittura. Una sola per i movimenti semplici; più di una
    /// quando la riga è stata divisa fra categorie.
    pub splits: Vec<LedgerSplitDto>,
}

/// Quota di una riga del registro, già ricondotta al segno del movimento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct LedgerSplitDto {
    pub category_id: String,
    pub category: String,
    pub amount: MoneyDto,
}

/// Posizione in portafoglio.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PositionDto {
    pub security_id: String,
    pub name: String,
    pub kind: String,
    pub quantity: String,
    pub average_cost: String,
    pub price: String,
    pub market_value: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub weight: String,
    pub priced: bool,
}

/// Portafoglio alla data.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PortfolioDto {
    pub as_of: String,
    pub positions: Vec<PositionDto>,
    /// Anagrafica completa: serve anche a comprare uno strumento che non è
    /// ancora in portafoglio (dopo una vendita totale).
    pub securities: Vec<SecurityDto>,
    pub total_value: MoneyDto,
    pub total_cost: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    pub allocation: Vec<AllocationSliceDto>,
    /// Classi, aree, settori e valute; le quote look-through sono usate solo
    /// quando lo strumento espone una composizione. `allocation` resta la
    /// classe per compatibilità con la Panoramica.
    pub allocation_groups: Vec<AllocationGroupDto>,
    pub concentration: ConcentrationDto,
    pub ter_summary: TerSummaryDto,
    /// Strumenti/dimensioni senza metadati, mostrati dalla UI senza stime.
    pub missing_metadata: Vec<String>,
}

/// Una dimensione dell'allocazione (classe, area, settore, valuta).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AllocationGroupDto {
    /// `asset_class`, `region`, `sector` o `currency`.
    pub dimension: String,
    pub label: String,
    /// `diretto` oppure `look-through`.
    pub method: String,
    pub slices: Vec<AllocationSliceDto>,
}

/// Concentrazione sulle posizioni, non sulle classi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ConcentrationDto {
    /// HHI = Σ w_i², formattato con la virgola italiana.
    pub hhi: String,
    /// 1 / HHI, numero effettivo di posizioni.
    pub effective_positions: String,
    pub positions: u32,
}

/// Costo dei fondi: copertura esplicita, nessuna stima per i titoli senza TER.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct TerSummaryDto {
    /// TER medio ponderato solo sul valore coperto, assente senza TER.
    pub weighted: Option<String>,
    pub annual_cost: Option<MoneyDto>,
    /// Quota del portafoglio per cui esiste un TER.
    pub coverage: String,
}

/// Rendimento del portafoglio in un periodo (Modified Dietz).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortfolioPeriodDto {
    pub start: String,
    pub end: String,
    pub start_value: MoneyDto,
    pub end_value: MoneyDto,
    pub net_flows: MoneyDto,
    pub income: MoneyDto,
    pub fees: MoneyDto,
    pub realized_gain: MoneyDto,
    /// Percentuale già formattata; `None` se il capitale iniziale non è
    /// positivo e la UI mostra "—".
    pub return_rate: Option<String>,
}

/// Indice importato disponibile per il confronto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BenchmarkDto {
    pub id: String,
    pub name: String,
    pub currency: String,
    pub points: u32,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
}

/// CSV benchmark `data;valore`, senza simboli né rete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BenchmarkImportRequest {
    pub name: String,
    pub currency: String,
    pub text: String,
}

/// Periodo e indice scelti per il confronto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BenchmarkComparisonRequest {
    pub benchmark_id: String,
    pub start: String,
    pub end: String,
}

/// Confronto già calcolato dal motore: percentuali formattate, importi in valuta base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BenchmarkComparisonDto {
    pub benchmark_id: String,
    pub name: String,
    pub currency: String,
    pub start: String,
    pub end: String,
    pub portfolio_start_value: MoneyDto,
    pub portfolio_end_value: MoneyDto,
    pub benchmark_start_value: MoneyDto,
    pub benchmark_end_value: MoneyDto,
    pub net_flows: MoneyDto,
    pub portfolio_return: Option<String>,
    pub benchmark_return: Option<String>,
    pub difference: Option<String>,
}

/// Anagrafica essenziale di uno strumento finanziario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityDto {
    pub id: String,
    pub name: String,
    pub ticker: Option<String>,
    pub isin: Option<String>,
    pub kind: String,
    pub kind_label: String,
    pub currency: String,
}

/// Operazione su titoli. Le commissioni sono sempre una spesa separata: nessuna
/// aliquota o imposta viene dedotta dal tipo di operazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SecurityOperationKind {
    Buy,
    Sell,
    /// Permuta: cede una quantità del titolo di partenza e acquista il titolo
    /// di destinazione senza passare dalla liquidità (le commissioni restano
    /// una spesa separata).
    Swap,
    Dividend,
    Coupon,
    Split,
    Fee,
    Transfer,
}

/// Richiesta di acquisto, vendita, permuta, dividendo, cedola, split,
/// commissione o trasferimento. I campi non pertinenti al tipo sono ignorati;
/// quelli necessari vengono validati dal motore. Una permuta usa
/// `destination_security_id` e `destination_quantity`; se
/// `destination_account_id` manca, il titolo acquistato resta nello stesso
/// conto titoli.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SecurityOperationInput {
    pub kind: SecurityOperationKind,
    pub date: String,
    pub security_id: Option<String>,
    /// Strumento acquistato in una permuta.
    #[serde(default)]
    pub destination_security_id: Option<String>,
    /// Conto titoli per acquisto/vendita/permuta/split/trasferimento; per una
    /// commissione è il conto di liquidità da addebitare.
    pub account_id: String,
    pub cash_account_id: Option<String>,
    pub destination_account_id: Option<String>,
    /// Quantità in forma decimale canonica (`10`, `0.5`).
    pub quantity: Option<String>,
    /// Quantità acquistata dello strumento di destinazione in una permuta.
    #[serde(default)]
    pub destination_quantity: Option<String>,
    /// Prezzo unitario in forma decimale canonica.
    pub unit_price: Option<String>,
    pub fees_minor: Option<i64>,
    pub amount_minor: Option<i64>,
    pub category_id: Option<String>,
    /// `fifo`, `lifo` o `average`; assente vale `fifo`.
    pub method: Option<String>,
    /// Rapporto di split, es. `2`, `2:1` o `0.5`.
    pub ratio: Option<String>,
    #[serde(default)]
    pub memo: String,
}

/// Fetta di allocazione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AllocationSliceDto {
    pub label: String,
    pub value: MoneyDto,
    pub weight: String,
}

/// Voce patrimoniale.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AssetDto {
    pub label: String,
    pub kind: String,
    pub kind_label: String,
    pub value: MoneyDto,
    pub valued_on: String,
    pub source: String,
}

/// Punto storico del patrimonio, completo per la macchina del tempo.
///
/// `real_net` è assente quando manca un indice dei prezzi alla data del punto
/// o alla data corrente: il client non deve dedurre valori reali mancanti.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct WealthHistoryPointDto {
    pub date: String,
    pub label: String,
    pub net: MoneyDto,
    pub real_net: Option<MoneyDto>,
    pub liquid: MoneyDto,
    pub invested: MoneyDto,
    pub other_assets: MoneyDto,
    pub assets: MoneyDto,
    pub liabilities: MoneyDto,
    pub asset_items: Vec<AssetDto>,
}

/// Indice dei prezzi usato per i valori reali.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InflationDto {
    pub area: String,
    pub on_date: String,
    pub index: String,
    pub source: String,
}

/// Patrimonio dettagliato.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct WealthDto {
    pub as_of: String,
    pub net_worth: NetWorthDto,
    pub assets: Vec<AssetDto>,
    pub history: Vec<WealthHistoryPointDto>,
    /// Presente solo se esiste un indice alla data corrente.
    pub inflation: Option<InflationDto>,
}

/// Rata del piano di ammortamento.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InstallmentDto {
    pub index: u32,
    pub due_on: String,
    pub payment: MoneyDto,
    pub interest: MoneyDto,
    pub principal: MoneyDto,
    pub balance: MoneyDto,
}

/// Prestito con piano calcolato.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct LoanDto {
    pub id: String,
    pub name: String,
    pub kind_label: String,
    pub principal: MoneyDto,
    pub rate: String,
    pub months: u32,
    pub payment: MoneyDto,
    pub total_interest: MoneyDto,
    pub first_installments: Vec<InstallmentDto>,
    pub remaining_balance: MoneyDto,
    pub paid_installments: u32,
}

/// Obiettivo con avanzamento.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct GoalDto {
    pub id: String,
    pub name: String,
    pub target: MoneyDto,
    pub allocated: MoneyDto,
    pub gap: MoneyDto,
    pub monthly: MoneyDto,
    pub target_on: String,
    pub progress: String,
    pub months_left: i64,
}

/// Pianificazione: prestiti, obiettivi, FIRE, fondo di emergenza.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PlanningDto {
    pub as_of: String,
    pub loans: Vec<LoanDto>,
    pub goals: Vec<GoalDto>,
    pub fire_number: MoneyDto,
    pub fire_progress: String,
    pub emergency_months: String,
    pub emergency_target: MoneyDto,
    /// Testo sempre presente: nessuna raccomandazione, solo aritmetica.
    pub disclaimer: String,
}

/// Analisi: categorie, serie mensile, risparmio.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AnalysisDto {
    pub period_label: String,
    pub top_expenses: Vec<CategoryDto>,
    pub monthly: Vec<MonthlyFlowDto>,
    pub savings_rate: String,
    pub average_monthly_expenses: MoneyDto,
    pub essential_monthly: MoneyDto,
    pub insights: Vec<InsightDto>,
    pub silenced_insights: Vec<String>,
}

/// Stato dell'applicazione.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AppStateDto {
    pub app_name: String,
    pub version: String,
    pub base_currency: String,
    pub accounts: u32,
    pub categories: u32,
    pub entries: u64,
    pub first_entry: Option<String>,
    pub last_entry: Option<String>,
    pub storage: String,
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_depth: u32,
    pub redo_depth: u32,
}

fn qif_default_profile() -> BankProfile {
    BankProfile {
        name: "Profilo QIF".into(),
        delimiter: ';',
        date_format: "%d/%m/%Y".into(),
        decimal_comma: true,
        columns: ColumnMap {
            date: 0,
            amount: Some(1),
            debit: None,
            credit: None,
            description: 2,
            payee: None,
        },
        invert_sign: false,
        skip_rows: 0,
        has_header: false,
    }
}

fn ofx_default_profile() -> BankProfile {
    BankProfile {
        name: "Profilo OFX".into(),
        delimiter: ';',
        date_format: "%Y-%m-%d".into(),
        decimal_comma: false,
        columns: ColumnMap {
            date: 0,
            amount: Some(1),
            debit: None,
            credit: None,
            description: 2,
            payee: None,
        },
        invert_sign: false,
        skip_rows: 0,
        has_header: false,
    }
}

/// Mappatura modificabile di un estratto conto CSV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ImportMappingDto {
    pub format: String,
    pub delimiter: String,
    pub date_format: String,
    pub decimal_comma: bool,
    pub date: usize,
    pub amount: Option<usize>,
    pub debit: Option<usize>,
    pub credit: Option<usize>,
    pub description: usize,
    pub payee: Option<usize>,
    pub invert_sign: bool,
    pub skip_rows: usize,
    pub has_header: bool,
}

impl ImportMappingDto {
    pub fn to_profile(&self) -> Result<BankProfile, ApiError> {
        let mut chars = self.delimiter.chars();
        let delimiter = chars
            .next()
            .filter(|_| chars.next().is_none())
            .ok_or_else(|| {
                ApiError::Invalid("il separatore deve essere un solo carattere".into())
            })?;
        if self.date_format.trim().is_empty() {
            return Err(ApiError::Invalid(
                "il formato della data non può essere vuoto".into(),
            ));
        }
        Ok(BankProfile {
            name: "Profilo mappato".into(),
            delimiter,
            date_format: self.date_format.clone(),
            decimal_comma: self.decimal_comma,
            columns: ColumnMap {
                date: self.date,
                amount: self.amount,
                debit: self.debit,
                credit: self.credit,
                description: self.description,
                payee: self.payee,
            },
            invert_sign: self.invert_sign,
            skip_rows: self.skip_rows,
            has_header: self.has_header,
        })
    }

    fn from_profile(format: Format, profile: &BankProfile) -> Self {
        Self {
            format: format.key().into(),
            delimiter: profile.delimiter.to_string(),
            date_format: profile.date_format.clone(),
            decimal_comma: profile.decimal_comma,
            date: profile.columns.date,
            amount: profile.columns.amount,
            debit: profile.columns.debit,
            credit: profile.columns.credit,
            description: profile.columns.description,
            payee: profile.columns.payee,
            invert_sign: profile.invert_sign,
            skip_rows: profile.skip_rows,
            has_header: profile.has_header,
        }
    }
}

/// Movimento dell'anteprima.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ImportRowDto {
    pub date: String,
    pub description: String,
    pub payee: String,
    pub amount: MoneyDto,
    pub category: String,
    /// Perché la categoria è stata proposta (regola deterministica).
    pub category_reason: Option<String>,
    pub duplicate: bool,
}

/// Riga scartata con il motivo, da mostrare senza ambiguità.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RejectedRowDto {
    pub row: usize,
    pub reason: String,
    pub raw: String,
}

/// Totali del file, calcolati sui movimenti validi (duplicati inclusi).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ImportTotalsDto {
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub balance: MoneyDto,
}

/// Anteprima completa: file letto, mappatura, movimenti e scarti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ImportPreviewDto {
    pub account_id: String,
    pub account_name: String,
    pub file_name: String,
    pub format: String,
    pub format_label: String,
    pub row_count: usize,
    pub column_count: usize,
    pub header: Vec<String>,
    pub sample: Vec<Vec<String>>,
    pub mapping: ImportMappingDto,
    pub saved_profile: Option<String>,
    pub rows: Vec<ImportRowDto>,
    pub rejected: Vec<RejectedRowDto>,
    pub totals: ImportTotalsDto,
    pub duplicate_count: usize,
    pub new_count: usize,
    pub rejected_count: usize,
}

/// Esito della conferma, con lo stato aggiornato dell'archivio.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ImportResultDto {
    pub batch_id: String,
    pub imported: usize,
    pub duplicates: usize,
    pub rejected: usize,
    pub bundle: DemoBundle,
}

/// Batch di import persistente, con lo stato che la UI mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ImportBatchDto {
    pub id: String,
    pub source_name: String,
    pub format: String,
    pub imported_at: String,
    pub row_count: u32,
    pub status: String,
    pub undoable: bool,
}

/// Esito dell'annullamento di un batch, con lo stato aggiornato dell'archivio.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ImportUndoResultDto {
    pub batch_id: String,
    pub removed: usize,
    pub bundle: DemoBundle,
}

/// Regola di categorizzazione, con il nome della categoria già risolto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoryRuleDto {
    pub id: String,
    pub priority: i32,
    pub kind: String,
    pub pattern: String,
    pub category_id: String,
    pub category_name: String,
    pub min_minor: Option<i64>,
    pub max_minor: Option<i64>,
    pub enabled: bool,
}

/// Creazione o modifica di una regola. `id` assente crea, presente aggiorna.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RuleInputDto {
    pub id: Option<String>,
    pub priority: i32,
    pub kind: String,
    pub pattern: String,
    pub category_id: String,
    pub min_minor: Option<i64>,
    pub max_minor: Option<i64>,
    pub enabled: bool,
}

/// Riga del registro in modalità riconciliazione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ReconciliationRowDto {
    pub id: String,
    /// Id della riga di registro (posting), usato dal dettaglio della UI.
    pub posting_id: String,
    pub date: String,
    pub payee: String,
    pub memo: String,
    pub category: String,
    pub amount: MoneyDto,
    pub status: String,
}

/// Stato della riconciliazione di un conto nel periodo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ReconciliationDto {
    pub account_id: String,
    pub account_name: String,
    pub start: String,
    pub end: String,
    pub opening: MoneyDto,
    pub movements: MoneyDto,
    pub book_balance: MoneyDto,
    pub reconciled: MoneyDto,
    pub statement: MoneyDto,
    pub difference: MoneyDto,
    pub rows: Vec<ReconciliationRowDto>,
    pub reconciled_count: usize,
}

/// Richiesta di lettura dello stato di riconciliazione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ReconciliationRequest {
    pub account_id: String,
    pub start: String,
    pub end: String,
    /// Se assente, il confronto parte dal saldo del registro.
    pub statement_minor: Option<i64>,
}

/// Spunta o toglie la spunta a un gruppo di movimenti, in modo atomico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ReconciliationUpdateRequest {
    pub account_id: String,
    pub start: String,
    pub end: String,
    pub statement_minor: Option<i64>,
    pub entry_ids: Vec<String>,
    pub reconciled: bool,
}

/// Tasso di cambio salvato, in forma leggibile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FxRateDto {
    pub date: String,
    pub base: String,
    pub quote: String,
    /// Valore decimale canonico, es. `1.0856`.
    pub rate: String,
    pub source: String,
}

/// Tasso inserito o corretto dalla UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FxRateInputDto {
    pub date: String,
    pub base: String,
    pub quote: String,
    pub rate: String,
}

/// Stato multi-valuta per la schermata Impostazioni.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CurrencyStateDto {
    pub base: String,
    pub currencies: Vec<String>,
    pub rates: Vec<FxRateDto>,
    pub last_fetch: Option<String>,
}

/// Esito di un aggiornamento del feed BCE.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FxFetchResultDto {
    pub source: String,
    pub date: String,
    pub fetched_at: String,
    pub count: u32,
}

/// Richiesta di storico cambi a Yahoo Finance. Il consenso è esplicito e
/// l'intervallo è sempre indicato dall'utente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FxHistoryRequest {
    pub consent: bool,
    pub from: String,
    pub to: String,
}

/// Esito di uno storico cambi: intervallo effettivo e righe salvate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FxHistoryResultDto {
    pub source: String,
    pub from: String,
    pub to: String,
    pub fetched_at: String,
    pub count: u32,
}

/// Prezzo inserito o corretto manualmente per uno strumento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PriceInputDto {
    pub security_id: String,
    pub date: String,
    /// Prezzo per unità, in forma decimale canonica (`93.45`).
    pub value: String,
}

/// CSV prezzi `simbolo;data;prezzo;valuta`, con simbolo = ticker o ISIN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PriceImportRequest {
    pub text: String,
}

/// Esito dell'import: il bundle aggiornato e le righe non applicate.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PriceImportOutcomeDto {
    pub bundle: DemoBundle,
    pub imported: u32,
    pub skipped: u32,
    pub errors: Vec<String>,
}

/// Impostazioni di sicurezza persistite nell'archivio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityStateDto {
    pub auto_lock_minutes: u32,
    pub privacy_mode: bool,
    pub password_min_length: u32,
}

/// Richiesta di export di un backup cifrato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BackupExportRequest {
    pub password: String,
}

/// Backup cifrato pronto per il download o il salvataggio scelto dall'utente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BackupExportDto {
    pub file_name: String,
    pub created_at: String,
    pub content_base64: String,
    pub size: u64,
    pub sha256: String,
}

/// File scelto dall'utente e password del backup da ripristinare.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BackupRestoreRequest {
    pub file_name: String,
    pub content_base64: String,
    pub password: String,
}

/// Esito del ripristino: archivio sostituito e busta ricalcolata dal motore.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct BackupRestoreDto {
    pub bundle: DemoBundle,
    pub size: u64,
    pub sha256: String,
}

/// Cambio password: la password attuale viene verificata contro il portachiavi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PasswordChangeRequest {
    pub current_password: String,
    pub new_password: String,
}

/// Chiave di recupero mostrata una sola volta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RecoveryKeyDto {
    pub recovery_key: String,
}

/// Recupero dell'archivio: la chiave usata viene sostituita da una nuova.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RecoveryUnlockRequest {
    pub recovery_key: String,
    pub new_password: String,
}

/// Esito del recupero desktop: archivio riaperto e nuova chiave da salvare.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct RecoveryUnlockDto {
    pub bundle: DemoBundle,
    pub recovery_key: String,
}

/// Interruttore persistito della Privacy Mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PrivacyModeRequest {
    pub enabled: bool,
}

/// Verifica locale della password (usata dalla preview web per lo sblocco).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct VerifyPasswordRequest {
    pub password: String,
}

/// Intervallo di blocco automatico, in minuti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AutoLockRequest {
    pub minutes: u32,
}

/// Nuovo conto patrimoniale, con la sua valuta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct NewAccountDto {
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub opened_on: Option<String>,
}

/// Conversione tra due conti in valute diverse, tramite conti tecnici.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ConversionInputDto {
    pub date: String,
    pub from_account_id: String,
    pub to_account_id: String,
    pub amount_minor: i64,
    /// Se assente si usa l'ultimo tasso salvato per la coppia.
    pub rate: Option<String>,
}

/// Esito di una conversione, già calcolato dal motore Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ConversionResultDto {
    pub entry_id: String,
    pub date: String,
    pub from_account: String,
    pub to_account: String,
    pub from_amount: MoneyDto,
    pub to_amount: MoneyDto,
    pub rate: String,
}

/// Risultato della conversione più lo stato aggiornato da mostrare subito.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ConversionOutcomeDto {
    pub result: ConversionResultDto,
    pub bundle: DemoBundle,
}

/// Dati interni di un import già validato, non ancora scritto.
struct PreparedImport {
    batch_id: uuid::Uuid,
    profile: BankProfile,
    signature: Option<String>,
    rows: Vec<cifra_domain::ImportRow>,
    preview: ImportPreviewDto,
}

fn normalized(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn find_header(header: &[String], names: &[&str]) -> Option<usize> {
    header.iter().position(|cell| {
        let cell = normalized(cell);
        names.iter().any(|name| cell.contains(name))
    })
}

fn guess_delimiter(text: &str) -> char {
    let line = text.lines().next().unwrap_or_default();
    [';', '\t', ',', '|']
        .into_iter()
        .max_by_key(|delimiter| line.matches(*delimiter).count())
        .unwrap_or(';')
}

fn guess_date_format(header: &[String], sample: &[Vec<String>], date_column: usize) -> String {
    let cell = sample
        .iter()
        .find_map(|row| row.get(date_column))
        .map(|value| value.trim())
        .unwrap_or_default();
    if cell.len() >= 10 && cell.as_bytes().get(4) == Some(&b'-') {
        "%Y-%m-%d".into()
    } else if cell.contains('.') {
        "%d.%m.%Y".into()
    } else if cell.contains('-') && cell.len() >= 8 {
        "%d-%m-%Y".into()
    } else {
        let _ = header;
        "%d/%m/%Y".into()
    }
}

fn guess_csv_profile(
    header: &[String],
    sample: &[Vec<String>],
    delimiter: char,
    text: &str,
) -> BankProfile {
    let date = find_header(header, &["data", "date", "giorno", "valuta"]).unwrap_or(0);
    let description =
        find_header(header, &["descri", "causale", "memo", "note", "dettaglio"]).unwrap_or(2);
    let amount = find_header(header, &["importo", "amount", "valore", "totale", "euro"]);
    let debit = find_header(header, &["dare", "debit", "uscit", "addebit"]);
    let credit = find_header(header, &["avere", "credit", "entrat", "accredit"]);
    let payee = find_header(header, &["beneficiar", "payee", "nome", "controparte"]);
    let has_header = !header.is_empty() && !header[0].starts_with("Colonna ");
    let date_format = guess_date_format(header, sample, date);
    BankProfile {
        name: "Profilo rilevato".into(),
        delimiter,
        date_format,
        decimal_comma: true,
        columns: ColumnMap {
            date,
            amount: if amount.is_none() && (debit.is_some() || credit.is_some()) {
                None
            } else {
                Some(amount.unwrap_or(1))
            },
            debit,
            credit,
            description,
            payee,
        },
        invert_sign: false,
        skip_rows: 0,
        has_header: has_header && !text.trim().is_empty(),
    }
}

fn profile_signature(
    format: Format,
    profile: &BankProfile,
    header: &[String],
    width: usize,
) -> String {
    if header.is_empty() || header[0].starts_with("Colonna ") {
        format!("{}:{}:{}", format.key(), profile.delimiter, width)
    } else {
        let header: Vec<String> = header.iter().map(|cell| normalized(cell)).collect();
        format!(
            "{}:{}:{}",
            format.key(),
            profile.delimiter,
            header.join("|")
        )
    }
}

const MAX_BACKUP_BYTES: usize = 16 * 1024 * 1024;

/// Errori del backup tradotti in messaggi azionabili per l'interfaccia.
fn map_backup_error(error: StoreError) -> ApiError {
    match error {
        StoreError::Crypto(error) => match error {
            CryptoError::NotABackup => {
                ApiError::Invalid("il file non è un backup Cifra (.cifrabak)".into())
            }
            CryptoError::UnsupportedVersion(version) => ApiError::Invalid(format!(
                "backup in versione {version} non supportata da questa build"
            )),
            CryptoError::WrongCredentials => {
                ApiError::Conflict("password del backup errata o file danneggiato".into())
            }
            CryptoError::Corrupt => ApiError::Invalid("backup danneggiato o troncato".into()),
            other => ApiError::Crypto(other.to_string()),
        },
        StoreError::InvalidFile(message) => {
            ApiError::Invalid(format!("contenuto del backup non valido: {message}"))
        }
        other => ApiError::Store(other),
    }
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        out.push(BASE64_ALPHABET[(first >> 2) as usize] as char);
        out.push(BASE64_ALPHABET[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(BASE64_ALPHABET[(((second & 0x0f) << 2) | (third >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(BASE64_ALPHABET[(third & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn base64_decode(text: &str) -> Result<Vec<u8>, ApiError> {
    let clean: Vec<u8> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if clean.is_empty() {
        return Err(ApiError::Invalid("file di backup vuoto".into()));
    }
    if clean.len() % 4 != 0 {
        return Err(ApiError::Invalid(
            "file di backup non valido: base64 troncato".into(),
        ));
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for (index, chunk) in clean.chunks(4).enumerate() {
        let last = index + 1 == clean.len() / 4;
        let a = base64_value(chunk[0])
            .ok_or_else(|| ApiError::Invalid("file di backup non valido: base64".into()))?;
        let b = base64_value(chunk[1])
            .ok_or_else(|| ApiError::Invalid("file di backup non valido: base64".into()))?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] == b'=' {
            if !last || chunk[3] != b'=' {
                return Err(ApiError::Invalid(
                    "file di backup non valido: base64".into(),
                ));
            }
            continue;
        }
        let c = base64_value(chunk[2])
            .ok_or_else(|| ApiError::Invalid("file di backup non valido: base64".into()))?;
        out.push((b << 4) | (c >> 2));
        if chunk[3] == b'=' {
            if !last {
                return Err(ApiError::Invalid(
                    "file di backup non valido: base64".into(),
                ));
            }
            continue;
        }
        let d = base64_value(chunk[3])
            .ok_or_else(|| ApiError::Invalid("file di backup non valido: base64".into()))?;
        out.push((c << 6) | d);
    }
    Ok(out)
}

/// Quota di una transazione divisa fra più categorie. Gli importi hanno lo
/// stesso segno del totale e la loro somma deve coincidere con esso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct TransactionSplitInput {
    pub category_id: String,
    pub amount_minor: i64,
}

/// Nuova transazione inserita dalla UI.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct NewTransaction {
    pub date: String,
    pub amount_minor: i64,
    pub account_id: String,
    pub category_id: String,
    pub memo: String,
    pub payee: String,
    /// Vuoto per un movimento semplice; due o più quote per uno split.
    #[serde(default)]
    pub splits: Vec<TransactionSplitInput>,
}

/// Modifica di un movimento già registrato.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct UpdateTransaction {
    pub id: String,
    pub date: String,
    pub amount_minor: i64,
    pub account_id: String,
    pub category_id: String,
    pub memo: String,
    pub payee: String,
    #[serde(default)]
    pub splits: Vec<TransactionSplitInput>,
}

/// Filtro del registro salvato dall'utente. I campi vuoti non filtrano.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SavedLedgerFilterDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub search: String,
    pub account: String,
    pub category: String,
    pub payee: String,
    pub status: String,
    pub from: String,
    pub to: String,
}

/// Creazione o aggiornamento di un filtro. `id` assente crea.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SavedLedgerFilterInput {
    pub id: Option<String>,
    pub name: String,
    pub kind: String,
    pub search: String,
    pub account: String,
    pub category: String,
    pub payee: String,
    pub status: String,
    pub from: String,
    pub to: String,
}

/// Testo dell'importo e valuta con cui interpretarlo (calcolo in linea).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AmountParseRequest {
    pub text: String,
    pub currency: String,
}

/// Modifica dei dati modificabili di un conto. Tipo, valuta e data di apertura
/// restano immutabili dopo la creazione: cambiarli riscriverebbe la storia dei
/// saldi già materializzati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct UpdateAccountDto {
    pub id: String,
    pub name: String,
    pub in_overview: bool,
    pub closed_on: Option<String>,
}

/// Esito di undo/redo: il client riceve sempre il bundle aggiornato e sa se la
/// storia aveva davvero un passo da applicare.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct HistoryActionDto {
    pub applied: bool,
    pub bundle: DemoBundle,
}

/// Profondità massima della storia: la memoria dell'undo è limitata e la
/// sessione non cresce senza controllo.
const MAX_UNDO_DEPTH: usize = 100;

/// Descrizione invertibile di una modifica.
///
/// Le operazioni contabili usano stati completi delle entità (prima/dopo), così
/// l'inverso ripristina anche struttura, categorie, beneficiari e conti tecnici.
/// Le operazioni composite o amministrative (import, fatture, impostazioni)
/// usano un'immagine coerente del database: non esiste un ramo "non supportato"
/// che possa divergere dallo stato reale.
#[derive(Debug)]
enum Change {
    Batch(Vec<Change>),
    AccountInsert(Vec<Account>),
    AccountDelete(Vec<Account>),
    AccountUpdate(Vec<(Account, Account)>),
    EntryInsert(Vec<JournalEntry>),
    EntryDelete(Vec<JournalEntry>),
    EntryUpdate(Vec<(JournalEntry, JournalEntry)>),
    PayeeInsert(Vec<(cifra_domain::PayeeId, String)>),
    Snapshot { before: Vec<u8>, after: Vec<u8> },
}

impl Change {
    fn is_empty(&self) -> bool {
        match self {
            Self::Batch(items) => items.iter().all(Self::is_empty),
            Self::AccountInsert(items) | Self::AccountDelete(items) => items.is_empty(),
            Self::EntryInsert(items) | Self::EntryDelete(items) => items.is_empty(),
            Self::AccountUpdate(items) => items.is_empty(),
            Self::EntryUpdate(items) => items.is_empty(),
            Self::PayeeInsert(items) => items.is_empty(),
            Self::Snapshot { before, after } => before == after,
        }
    }
}

/// Costruisce i posting di un movimento semplice o diviso. Le quote positive
/// vivono sul conto economico con segno opposto; il conto patrimoniale resta
/// l'unica riga mostrata nel registro.
fn transaction_postings(
    entry_id: cifra_domain::EntryId,
    account: AccountId,
    counterpart: AccountId,
    amount: Money,
    splits: &[(CategoryId, Money)],
    ids: &[cifra_domain::PostingId],
) -> Result<Vec<Posting>, ApiError> {
    let mut postings = Vec::with_capacity(splits.len() + 1);
    let mut account_posting = Posting::new(entry_id, account, amount);
    if splits.len() == 1 {
        account_posting.category_id = Some(splits[0].0);
    }
    if let Some(id) = ids.first() {
        account_posting.id = *id;
    }
    postings.push(account_posting);
    for (index, (category, part)) in splits.iter().enumerate() {
        let mut posting =
            Posting::new(entry_id, counterpart, part.checked_neg()?).with_category(*category);
        if let Some(id) = ids.get(index + 1) {
            posting.id = *id;
        }
        postings.push(posting);
    }
    Ok(postings)
}

/// API sincrona usata dai comandi Tauri e dai test.
pub struct Api {
    store: Store,
    base: Currency,
    undo: Vec<Change>,
    redo: Vec<Change>,
}

impl Api {
    pub fn new(store: Store, base: Currency) -> Self {
        let base = store
            .meta_get("base_currency")
            .ok()
            .flatten()
            .and_then(|code| Currency::from_code(&code).ok())
            .unwrap_or(base);
        Self {
            store,
            base,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn store_mut(&mut self) -> &mut Store {
        &mut self.store
    }

    pub fn base(&self) -> Currency {
        self.base
    }

    pub fn save(&mut self) -> Result<(), ApiError> {
        self.store.save()?;
        Ok(())
    }

    /// Registra un passo della storia. Una nuova modifica invalida sempre il
    /// ramo di redo; oltre la profondità massima il passo più vecchio esce.
    fn record_change(&mut self, change: Change) {
        if change.is_empty() {
            return;
        }
        self.undo.push(change);
        if self.undo.len() > MAX_UNDO_DEPTH {
            let excess = self.undo.len() - MAX_UNDO_DEPTH;
            self.undo.drain(0..excess);
        }
        self.redo.clear();
    }

    /// Esegue un comando composito registrando un'immagine coerente prima/dopo.
    /// Se il comando fallisce, l'archivio in memoria torna esattamente a prima:
    /// nessuna modifica parziale resta nella storia o nei saldi.
    fn snapshot_command<T>(
        &mut self,
        apply: impl FnOnce(&mut Self) -> Result<T, ApiError>,
    ) -> Result<T, ApiError> {
        let before = self.store.image()?;
        match apply(self) {
            Ok(value) => {
                let after = self.store.image()?;
                self.record_change(Change::Snapshot { before, after });
                self.sync_base_from_store();
                Ok(value)
            }
            Err(error) => {
                self.store.load_image(&before)?;
                self.sync_base_from_store();
                Err(error)
            }
        }
    }

    fn sync_base_from_store(&mut self) {
        self.base = self
            .store
            .meta_get("base_currency")
            .ok()
            .flatten()
            .and_then(|code| Currency::from_code(&code).ok())
            .unwrap_or(self.base);
    }

    fn apply_change(&mut self, change: &Change, inverse: bool) -> Result<(), ApiError> {
        match change {
            Change::Batch(items) => {
                if inverse {
                    for item in items.iter().rev() {
                        self.apply_change(item, true)?;
                    }
                } else {
                    for item in items {
                        self.apply_change(item, false)?;
                    }
                }
            }
            Change::AccountInsert(accounts) => {
                if inverse {
                    for account in accounts.iter().rev() {
                        self.store.delete_account(account.id)?;
                    }
                } else {
                    for account in accounts {
                        self.store.insert_account(account)?;
                    }
                }
            }
            Change::AccountDelete(accounts) => {
                if inverse {
                    for account in accounts {
                        self.store.insert_account(account)?;
                    }
                } else {
                    for account in accounts.iter().rev() {
                        self.store.delete_account(account.id)?;
                    }
                }
            }
            Change::AccountUpdate(accounts) => {
                let target = if inverse { 0 } else { 1 };
                let sequence: Box<dyn Iterator<Item = &(Account, Account)>> = if inverse {
                    Box::new(accounts.iter().rev())
                } else {
                    Box::new(accounts.iter())
                };
                for pair in sequence {
                    let account = if target == 0 { &pair.0 } else { &pair.1 };
                    self.store.update_account(account)?;
                }
            }
            Change::EntryInsert(entries) => {
                if inverse {
                    for entry in entries.iter().rev() {
                        self.store.delete_entry(entry.id)?;
                    }
                } else {
                    for entry in entries {
                        self.store.insert_entry(entry)?;
                    }
                }
            }
            Change::EntryDelete(entries) => {
                if inverse {
                    for entry in entries {
                        self.store.insert_entry(entry)?;
                    }
                } else {
                    for entry in entries.iter().rev() {
                        self.store.delete_entry(entry.id)?;
                    }
                }
            }
            Change::EntryUpdate(entries) => {
                let target = if inverse { 0 } else { 1 };
                let sequence: Box<dyn Iterator<Item = &(JournalEntry, JournalEntry)>> = if inverse {
                    Box::new(entries.iter().rev())
                } else {
                    Box::new(entries.iter())
                };
                for pair in sequence {
                    let entry = if target == 0 { &pair.0 } else { &pair.1 };
                    self.store.update_entry(entry)?;
                }
            }
            Change::PayeeInsert(payees) => {
                if inverse {
                    for (id, _) in payees.iter().rev() {
                        self.store.delete_payee(*id)?;
                    }
                } else {
                    for (id, name) in payees {
                        self.store.insert_payee(*id, name)?;
                    }
                }
            }
            Change::Snapshot { before, after } => {
                let image = if inverse { before } else { after };
                self.store.load_image(image)?;
                self.sync_base_from_store();
            }
        }
        Ok(())
    }

    /// Esporta l'archivio corrente in un contenitore `.cifrabak` cifrato con
    /// una password dedicata, distinta da quella che apre l'archivio.
    pub fn export_backup(
        &self,
        request: &BackupExportRequest,
    ) -> Result<BackupExportDto, ApiError> {
        if request.password.chars().count() < 8 {
            return Err(ApiError::Invalid(
                "La password del backup deve avere almeno 8 caratteri.".into(),
            ));
        }
        let bytes = self
            .store
            .backup_bytes(&request.password, env!("CARGO_PKG_VERSION"))
            .map_err(map_backup_error)?;
        let created_at = chrono::Utc::now();
        Ok(BackupExportDto {
            file_name: format!(
                "cifra-backup-{}.cifrabak",
                created_at.format("%Y-%m-%d-%H%M%S")
            ),
            created_at: created_at.to_rfc3339(),
            content_base64: base64_encode(&bytes),
            size: bytes.len() as u64,
            sha256: hex_digest(&sha256(&bytes)),
        })
    }

    /// Ripristina un `.cifrabak` sostituendo l'archivio corrente solo dopo che
    /// file, password, schema e dati sono stati validati. In caso di errore
    /// l'archivio in memoria e il file su disco restano invariati.
    pub fn restore_backup(
        &mut self,
        request: &BackupRestoreRequest,
    ) -> Result<BackupRestoreDto, ApiError> {
        if request.file_name.trim().is_empty() {
            return Err(ApiError::Invalid("nome del file di backup mancante".into()));
        }
        if request.password.is_empty() {
            return Err(ApiError::Invalid("password del backup mancante".into()));
        }
        let sealed = base64_decode(&request.content_base64)?;
        if sealed.len() > MAX_BACKUP_BYTES {
            return Err(ApiError::Invalid(format!(
                "backup troppo grande: massimo {} MiB",
                MAX_BACKUP_BYTES / (1024 * 1024)
            )));
        }
        self.store
            .restore_from_bytes(&sealed, &request.password)
            .map_err(map_backup_error)?;
        self.base = self
            .store
            .meta_get("base_currency")
            .ok()
            .flatten()
            .and_then(|code| Currency::from_code(&code).ok())
            .unwrap_or(self.base);
        self.undo.clear();
        self.redo.clear();
        let bundle = bundle_for(self, chrono::Utc::now().date_naive())?;
        Ok(BackupRestoreDto {
            bundle,
            size: sealed.len() as u64,
            sha256: hex_digest(&sha256(&sealed)),
        })
    }

    /// Apre un archivio esistente.
    pub fn open(
        path: impl AsRef<Path>,
        dek: cifra_crypto::SecretKey,
        base: Currency,
    ) -> Result<Self, ApiError> {
        Ok(Self::new(Store::open(path, dek)?, base))
    }

    /// Crea un archivio nuovo.
    pub fn create(
        path: impl AsRef<Path>,
        dek: cifra_crypto::SecretKey,
        base: Currency,
    ) -> Result<Self, ApiError> {
        Ok(Self::new(Store::create(path, dek)?, base))
    }

    pub fn app_state(&self) -> Result<AppStateDto, ApiError> {
        Ok(AppStateDto {
            app_name: "Cifra".into(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            base_currency: self.base.code().to_string(),
            accounts: self.store.accounts()?.len() as u32,
            categories: self.store.categories()?.len() as u32,
            entries: self.store.count_entries(&Default::default())?,
            first_entry: self.store.first_entry_date()?.map(format_date),
            last_entry: self.store.last_entry_date()?.map(format_date),
            storage: self
                .store
                .path()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "in memoria".into()),
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            undo_depth: self.undo.len() as u32,
            redo_depth: self.redo.len() as u32,
        })
    }

    pub fn accounts(&self, as_of: NaiveDate) -> Result<Vec<AccountDto>, ApiError> {
        let balances = self.store.balances(as_of)?;
        balances
            .into_iter()
            .map(|row| {
                let converted_balance = if row.currency == self.base {
                    Some(MoneyDto::from(&row.balance))
                } else {
                    match engine::to_base(&self.store, row.balance, self.base, as_of) {
                        Ok(value) => Some(MoneyDto::from(&value)),
                        Err(engine::EngineError::MissingFx(_, _, _)) => None,
                        Err(error) => return Err(ApiError::from(error)),
                    }
                };
                Ok(AccountDto {
                    id: row.account_id.to_string(),
                    name: row.name,
                    kind: kind_key(row.kind).to_string(),
                    kind_label: kind_label(row.kind).to_string(),
                    balance: MoneyDto::from(&row.balance),
                    currency: row.currency.code().to_string(),
                    converted_balance,
                    in_overview: row.in_overview,
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()
    }

    pub fn currency_state(&self) -> Result<CurrencyStateDto, ApiError> {
        Ok(CurrencyStateDto {
            base: self.base.code().to_string(),
            currencies: Currency::ALL
                .iter()
                .map(|currency| currency.code().to_string())
                .collect(),
            rates: self
                .store
                .fx_rates(100)?
                .into_iter()
                .map(|point| FxRateDto {
                    date: format_date(point.on),
                    base: point.base.code().to_string(),
                    quote: point.quote.code().to_string(),
                    rate: point.value.to_string(),
                    source: point.source,
                })
                .collect(),
            last_fetch: self.store.meta_get("last_fx_fetch")?,
        })
    }

    /// Cambia la valuta di riferimento dei report. I movimenti non vengono
    /// riscritti: cambia solo il tasso implicito con cui vengono presentati.
    pub fn set_base_currency(&mut self, code: &str) -> Result<(), ApiError> {
        self.snapshot_command(|api| api.set_base_currency_inner(code))
    }

    fn set_base_currency_inner(&mut self, code: &str) -> Result<(), ApiError> {
        let currency =
            Currency::from_code(code).map_err(|error| ApiError::Invalid(error.to_string()))?;
        self.base = currency;
        self.store.meta_set("base_currency", currency.code())?;
        Ok(())
    }

    /// Impostazioni di sicurezza salvate in `app_meta`. I valori mancanti
    /// usano default prudenti (5 minuti, privacy spenta).
    pub fn security_state(&self) -> Result<SecurityStateDto, ApiError> {
        let auto_lock_minutes = self
            .store
            .meta_get("auto_lock_minutes")?
            .and_then(|value| value.parse::<u32>().ok())
            .filter(|minutes| (1..=120).contains(minutes))
            .unwrap_or(5);
        let privacy_mode = self
            .store
            .meta_get("privacy_mode")?
            .map(|value| value == "true")
            .unwrap_or(false);
        Ok(SecurityStateDto {
            auto_lock_minutes,
            privacy_mode,
            password_min_length: security::PASSWORD_MIN_LENGTH as u32,
        })
    }

    pub fn set_privacy_mode(&mut self, enabled: bool) -> Result<SecurityStateDto, ApiError> {
        self.snapshot_command(|api| api.set_privacy_mode_inner(enabled))
    }

    fn set_privacy_mode_inner(&mut self, enabled: bool) -> Result<SecurityStateDto, ApiError> {
        self.store
            .meta_set("privacy_mode", if enabled { "true" } else { "false" })?;
        self.security_state()
    }

    pub fn set_auto_lock_minutes(&mut self, minutes: u32) -> Result<SecurityStateDto, ApiError> {
        self.snapshot_command(|api| api.set_auto_lock_minutes_inner(minutes))
    }

    fn set_auto_lock_minutes_inner(&mut self, minutes: u32) -> Result<SecurityStateDto, ApiError> {
        if !(1..=120).contains(&minutes) {
            return Err(ApiError::Invalid(
                "il blocco automatico deve essere tra 1 e 120 minuti".into(),
            ));
        }
        self.store
            .meta_set("auto_lock_minutes", &minutes.to_string())?;
        self.security_state()
    }

    /// Salva un tasso manuale, con data e coppia esplicite.
    pub fn save_fx_rate(&mut self, input: &FxRateInputDto) -> Result<CurrencyStateDto, ApiError> {
        self.snapshot_command(|api| api.save_fx_rate_inner(input))
    }

    fn save_fx_rate_inner(&mut self, input: &FxRateInputDto) -> Result<CurrencyStateDto, ApiError> {
        let on = parse_date(&input.date)?;
        let base = Currency::from_code(&input.base)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let quote = Currency::from_code(&input.quote)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        if base == quote {
            return Err(ApiError::Invalid(
                "la valuta di partenza e quella di arrivo devono essere diverse".into(),
            ));
        }
        let rate = parse_rate(&input.rate)?;
        self.store.upsert_fx(&FxPoint {
            on,
            base,
            quote,
            value: rate,
            source: "Manuale".into(),
        })?;
        self.currency_state()
    }

    /// Scarica il feed BCE solo dopo consenso esplicito. Se la rete fallisce,
    /// i tassi già salvati restano intatti e l'errore risale alla UI.
    pub fn fetch_ecb_rates(&mut self, consent: bool) -> Result<FxFetchResultDto, ApiError> {
        self.fetch_ecb_rates_from(consent, market::ECB_DAILY_URL)
    }

    /// Variante con URL esplicito, usata dai test per simulare la rete assente
    /// senza dipendere dall'ambiente. Il percorso di produzione usa il feed BCE.
    pub fn fetch_ecb_rates_from(
        &mut self,
        consent: bool,
        url: &str,
    ) -> Result<FxFetchResultDto, ApiError> {
        self.snapshot_command(|api| api.fetch_ecb_rates_from_inner(consent, url))
    }

    fn fetch_ecb_rates_from_inner(
        &mut self,
        consent: bool,
        url: &str,
    ) -> Result<FxFetchResultDto, ApiError> {
        if !consent {
            return Err(ApiError::Conflict(
                "consenso di rete assente: nessuna richiesta effettuata".into(),
            ));
        }
        let points = market::fetch_ecb_daily_from(url).map_err(|error| match error {
            market::MarketError::Network(message) => ApiError::Network(message),
            other => ApiError::Invalid(other.to_string()),
        })?;
        let date = points
            .first()
            .map(|point| point.on)
            .ok_or_else(|| ApiError::Invalid("feed BCE vuoto".into()))?;
        let count = self.store.upsert_fx_many(&points)? as u32;
        let fetched_at = chrono::Utc::now().to_rfc3339();
        self.store.meta_set("last_fx_fetch", &fetched_at)?;
        Ok(FxFetchResultDto {
            source: "BCE".into(),
            date: format_date(date),
            fetched_at,
            count,
        })
    }

    /// Scarica lo storico giornaliero delle coppie usate dall'archivio dopo
    /// consenso esplicito. Yahoo Finance non riceve dati personali: vengono
    /// richiesti solo i simboli delle coppie di valute.
    pub fn fetch_yahoo_rates(
        &mut self,
        consent: bool,
        from: &str,
        to: &str,
    ) -> Result<FxHistoryResultDto, ApiError> {
        self.fetch_yahoo_rates_from(consent, from, to, market::YAHOO_FX_CHART_URL)
    }

    /// Variante con endpoint esplicito per i test offline.
    pub fn fetch_yahoo_rates_from(
        &mut self,
        consent: bool,
        from: &str,
        to: &str,
        base_url: &str,
    ) -> Result<FxHistoryResultDto, ApiError> {
        self.snapshot_command(|api| api.fetch_yahoo_rates_from_inner(consent, from, to, base_url))
    }

    fn fetch_yahoo_rates_from_inner(
        &mut self,
        consent: bool,
        from: &str,
        to: &str,
        base_url: &str,
    ) -> Result<FxHistoryResultDto, ApiError> {
        if !consent {
            return Err(ApiError::Conflict(
                "consenso di rete assente: nessuna richiesta effettuata".into(),
            ));
        }
        let from = parse_date(from)?;
        let to = parse_date(to)?;
        if from > to {
            return Err(ApiError::Invalid(
                "la data iniziale dello storico è successiva a quella finale".into(),
            ));
        }
        let mut currencies = std::collections::BTreeSet::new();
        for account in self.store.accounts()? {
            currencies.insert(account.currency);
        }
        currencies.remove(&self.base);
        if currencies.is_empty() {
            return Err(ApiError::Invalid(
                "nessuna coppia da scaricare: aggiungi un conto in valuta estera".into(),
            ));
        }
        let mut points = Vec::new();
        for quote in currencies {
            let url = market::yahoo_fx_url(base_url, self.base, quote, from, to);
            let mut series = market::fetch_yahoo_fx_from(&url, self.base, quote, from, to)
                .map_err(|error| match error {
                    market::MarketError::Network(message) => ApiError::Network(format!(
                        "{}: {message}",
                        market::yahoo_fx_symbol(self.base, quote)
                    )),
                    other => ApiError::Invalid(format!(
                        "{}: {other}",
                        market::yahoo_fx_symbol(self.base, quote)
                    )),
                })?;
            points.append(&mut series);
        }
        let count = self.store.upsert_fx_many(&points)? as u32;
        let fetched_at = chrono::Utc::now().to_rfc3339();
        self.store.meta_set("last_fx_fetch", &fetched_at)?;
        Ok(FxHistoryResultDto {
            source: "Yahoo Finance".into(),
            from: format_date(from),
            to: format_date(to),
            fetched_at,
            count,
        })
    }

    /// Crea un conto patrimoniale in una valuta esplicita.
    pub fn create_account(&mut self, input: &NewAccountDto) -> Result<String, ApiError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(ApiError::Invalid(
                "il nome del conto non può essere vuoto".into(),
            ));
        }
        let kind = match input.kind.as_str() {
            "asset" => AccountKind::Asset,
            "liability" => AccountKind::Liability,
            "security_holding" => AccountKind::SecurityHolding,
            _ => return Err(ApiError::Invalid("tipo di conto non valido".into())),
        };
        let currency = Currency::from_code(&input.currency)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let opened_on = match input.opened_on.as_deref() {
            Some(text) if !text.trim().is_empty() => parse_date(text)?,
            _ => chrono::Utc::now().date_naive(),
        };
        let account = Account::new(kind, name, currency, opened_on);
        self.store.insert_account(&account)?;
        self.record_change(Change::AccountInsert(vec![account.clone()]));
        Ok(account.id.to_string())
    }

    /// Aggiorna i soli campi che non riscrivono la storia contabile.
    pub fn update_account(&mut self, input: &UpdateAccountDto) -> Result<(), ApiError> {
        let id = AccountId(
            uuid::Uuid::parse_str(&input.id)
                .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
        );
        let before = self
            .store
            .account(id)?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        let name = input.name.trim();
        if name.is_empty() {
            return Err(ApiError::Invalid(
                "il nome del conto non può essere vuoto".into(),
            ));
        }
        let closed_on = match input.closed_on.as_deref() {
            Some(text) if !text.trim().is_empty() => Some(parse_date(text)?),
            _ => None,
        };
        let mut after = before.clone();
        after.name = name.to_string();
        after.in_overview = input.in_overview;
        after.closed_on = closed_on;
        after.validate()?;
        self.store.update_account(&after)?;
        self.record_change(Change::AccountUpdate(vec![(before, after)]));
        Ok(())
    }

    /// Elimina un conto senza movimenti. L'undo ricrea lo stesso conto con lo
    /// stesso identificativo; un conto usato resta protetto dal vincolo dello
    /// store, quindi la storia non può diventare incoerente.
    pub fn delete_account(&mut self, id: &str) -> Result<(), ApiError> {
        let id = AccountId(
            uuid::Uuid::parse_str(id).map_err(|_| ApiError::Invalid("conto non valido".into()))?,
        );
        let account = self
            .store
            .account(id)?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        self.store.delete_account(id)?;
        self.record_change(Change::AccountDelete(vec![account]));
        Ok(())
    }

    /// Converte un importo tra due conti usando conti tecnici di conversione.
    /// La scrittura risultante è bilanciata **per ogni valuta**.
    pub fn convert_currency(
        &mut self,
        input: &ConversionInputDto,
    ) -> Result<ConversionResultDto, ApiError> {
        let date = parse_date(&input.date)?;
        let from_id = cifra_domain::AccountId(
            uuid::Uuid::parse_str(&input.from_account_id)
                .map_err(|_| ApiError::Invalid("conto di partenza non valido".into()))?,
        );
        let to_id = cifra_domain::AccountId(
            uuid::Uuid::parse_str(&input.to_account_id)
                .map_err(|_| ApiError::Invalid("conto di arrivo non valido".into()))?,
        );
        let from = self
            .store
            .account(from_id)?
            .ok_or_else(|| ApiError::NotFound("conto di partenza".into()))?;
        let to = self
            .store
            .account(to_id)?
            .ok_or_else(|| ApiError::NotFound("conto di arrivo".into()))?;
        if !from.kind.is_balance_sheet() || !to.kind.is_balance_sheet() {
            return Err(ApiError::Invalid(
                "la conversione richiede due conti patrimoniali".into(),
            ));
        }
        if from.currency == to.currency {
            return Err(ApiError::Invalid(
                "i due conti hanno la stessa valuta: usa un trasferimento".into(),
            ));
        }
        if input.amount_minor <= 0 {
            return Err(ApiError::Invalid(
                "l'importo da convertire deve essere positivo".into(),
            ));
        }
        let rate = match input.rate.as_deref() {
            Some(text) if !text.trim().is_empty() => parse_rate(text)?,
            _ => self
                .store
                .fx_at(from.currency, to.currency, date)?
                .ok_or_else(|| {
                    ApiError::Invalid(format!(
                        "tasso mancante {}→{} al {}",
                        from.currency,
                        to.currency,
                        format_date(date)
                    ))
                })?,
        };
        let from_amount = Money::from_minor(input.amount_minor, from.currency);
        let to_amount = cifra_domain::convert(
            from_amount,
            rate,
            to.currency,
            cifra_money::RoundingPolicy::HalfEven,
        )?;
        if to_amount.is_zero() {
            return Err(ApiError::Invalid(
                "l'importo convertito è nullo: aumenta l'importo".into(),
            ));
        }
        let (from_conversion, from_created) = self.conversion_account(from.currency, date)?;
        let (to_conversion, to_created) = self.conversion_account(to.currency, date)?;
        let entry_id = cifra_domain::EntryId::new();
        let entry = JournalEntry {
            id: entry_id,
            booked_on: date,
            value_on: date,
            payee_id: None,
            memo: format!("Conversione {}→{}", from.currency, to.currency),
            status: EntryStatus::Cleared,
            source: cifra_domain::EntrySource::Manual,
            import_batch_id: None,
            postings: vec![
                Posting::new(entry_id, from.id, from_amount.checked_neg()?),
                Posting::new(entry_id, from_conversion, from_amount),
                Posting::new(entry_id, to.id, to_amount),
                Posting::new(entry_id, to_conversion, to_amount.checked_neg()?),
            ],
        };
        entry.validate()?;
        self.store.insert_entry(&entry)?;
        let mut inserts = Vec::new();
        if let Some(account) = from_created {
            inserts.push(account);
        }
        if let Some(account) = to_created {
            inserts.push(account);
        }
        let mut changes = Vec::new();
        if !inserts.is_empty() {
            changes.push(Change::AccountInsert(inserts));
        }
        changes.push(Change::EntryInsert(vec![entry]));
        self.record_change(Change::Batch(changes));
        Ok(ConversionResultDto {
            entry_id: entry_id.to_string(),
            date: format_date(date),
            from_account: from.name,
            to_account: to.name,
            from_amount: MoneyDto::from(&from_amount),
            to_amount: MoneyDto::from(&to_amount),
            rate: rate.to_string(),
        })
    }

    fn conversion_account(
        &mut self,
        currency: Currency,
        opened_on: NaiveDate,
    ) -> Result<(AccountId, Option<Account>), ApiError> {
        let name = format!("Conversione {}", currency.code());
        if let Some(account) = self
            .store
            .accounts_of_kind(AccountKind::Equity)?
            .into_iter()
            .find(|account| account.name == name && account.currency == currency)
        {
            return Ok((account.id, None));
        }
        let mut account = Account::new(AccountKind::Equity, name, currency, opened_on);
        account.in_overview = false;
        self.store.insert_account(&account)?;
        Ok((account.id, Some(account)))
    }

    fn silenced_insight_ids(&self) -> Result<BTreeSet<String>, ApiError> {
        Ok(self
            .store
            .meta_get(SILENCED_INSIGHTS_KEY)?
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default())
    }

    /// Soglia di concentrazione persistita; un valore corrotto torna al default.
    pub fn insight_settings(&self) -> Result<InsightSettingsDto, ApiError> {
        let percent = self
            .store
            .meta_get(INSIGHT_CONCENTRATION_KEY)?
            .and_then(|raw| raw.parse::<u32>().ok())
            .filter(|value| (1..=100).contains(value))
            .unwrap_or(DEFAULT_CONCENTRATION_PERCENT);
        Ok(InsightSettingsDto {
            concentration_percent: percent,
        })
    }

    /// Salva la soglia scelta dall'utente e restituisce il bundle aggiornato.
    pub fn set_insight_settings(
        &mut self,
        request: &InsightSettingsDto,
    ) -> Result<DemoBundle, ApiError> {
        if !(1..=100).contains(&request.concentration_percent) {
            return Err(ApiError::Invalid(
                "la soglia di concentrazione deve essere tra 1 e 100".into(),
            ));
        }
        self.store.meta_set(
            INSIGHT_CONCENTRATION_KEY,
            &request.concentration_percent.to_string(),
        )?;
        bundle_for(self, chrono::Utc::now().date_naive())
    }

    /// Aggiunge gli avvisi di concentrazione del portafoglio agli insight del
    /// motore. Il peso è quello già calcolato da `cifra-invest`, in valuta base.
    fn concentration_insights(&self, period: Period) -> Result<Vec<engine::Insight>, ApiError> {
        let threshold = Decimal::from(self.insight_settings()?.concentration_percent);
        let summary = invest_portfolio::portfolio(&self.store, period.end, self.base)?;
        let mut out = Vec::new();
        if summary.total_value.minor() <= 0 {
            return Ok(out);
        }
        for position in summary.positions {
            if position.weight * Decimal::from(100) < threshold {
                continue;
            }
            out.push(engine::Insight {
                id: format!("conc:{}", position.security_id),
                kind: engine::InsightKind::Concentration,
                title: format!("Concentrazione: {}", position.name),
                detail: format!("{} del portafoglio", percent(position.weight)),
                because: "peso della posizione sopra la soglia di concentrazione configurata"
                    .into(),
                amount: position.market_value,
            });
        }
        Ok(out)
    }

    fn insights_with_concentration(
        &self,
        period: Period,
    ) -> Result<Vec<engine::Insight>, ApiError> {
        let mut insights = engine::insights(&self.store, period, self.base)?;
        insights.extend(self.concentration_insights(period)?);
        insights.sort_by_key(|item| std::cmp::Reverse(item.amount.minor()));
        Ok(insights)
    }

    /// Silenzia una singola osservazione o, con `id: None`, le ripristina tutte.
    pub fn set_insight_silenced(
        &mut self,
        request: &InsightSilenceRequest,
    ) -> Result<(), ApiError> {
        self.snapshot_command(|api| api.set_insight_silenced_inner(request))
    }

    fn set_insight_silenced_inner(
        &mut self,
        request: &InsightSilenceRequest,
    ) -> Result<(), ApiError> {
        let mut ids = self.silenced_insight_ids()?;
        match (&request.id, request.silenced) {
            (Some(id), true) => {
                let valid = !id.is_empty()
                    && id.len() <= 512
                    && (id.starts_with("sub:")
                        || id.starts_with("anomaly:")
                        || id.starts_with("conc:"));
                if !valid {
                    return Err(ApiError::Invalid("osservazione non valida".into()));
                }
                ids.insert(id.clone());
            }
            (Some(id), false) => {
                ids.remove(id);
            }
            (None, false) => ids.clear(),
            (None, true) => {
                return Err(ApiError::Invalid(
                    "serve l'identificativo dell'osservazione".into(),
                ))
            }
        }
        let encoded = serde_json::to_string(&ids)
            .map_err(|_| ApiError::Invalid("osservazioni silenziate non serializzabili".into()))?;
        self.store.meta_set(SILENCED_INSIGHTS_KEY, &encoded)?;
        Ok(())
    }

    pub fn overview(&self, period: Period) -> Result<OverviewDto, ApiError> {
        let net_worth = engine::net_worth(&self.store, period.end, self.base)?;
        let statement = engine::income_statement(&self.store, period, self.base)?;
        let sankey = engine::sankey(&self.store, period, self.base)?;
        let budgets = engine::budget_progress(&self.store, period, self.base)?;
        let insights = self.insights_with_concentration(period)?;
        let silenced = self.silenced_insight_ids()?;
        let upcoming = engine::upcoming(&self.store, period.end, 30)?;
        let monthly = engine::monthly_flows(&self.store, period.end, 12, self.base)?;
        let passive = passive_income_dto(self, period)?;

        Ok(OverviewDto {
            period_label: period.label_it(),
            period_start: format_date(period.start),
            period_end: format_date(period.end),
            base: self.base.code().to_string(),
            net_worth: net_worth_dto(&net_worth),
            statement: statement_dto(&statement),
            sankey: SankeyDto {
                nodes: sankey
                    .nodes
                    .iter()
                    .map(|node| SankeyNodeDto {
                        id: node.id.clone(),
                        label: node.label.clone(),
                        kind: match node.kind {
                            engine::SankeyKind::IncomeSource => "income_source",
                            engine::SankeyKind::IncomeHub => "income_hub",
                            engine::SankeyKind::Group => "group",
                            engine::SankeyKind::Category => "category",
                            engine::SankeyKind::Deficit => "deficit",
                            engine::SankeyKind::Savings => "savings",
                        }
                        .into(),
                        amount: MoneyDto::from(&node.amount),
                    })
                    .collect(),
                links: sankey
                    .links
                    .iter()
                    .map(|link| SankeyLinkDto {
                        source: link.source.clone(),
                        target: link.target.clone(),
                        amount: MoneyDto::from(&link.amount),
                    })
                    .collect(),
                total_income: MoneyDto::from(&sankey.total_income),
                total_expenses: MoneyDto::from(&sankey.total_expenses),
                savings: MoneyDto::from(&sankey.savings),
                deficit: MoneyDto::from(&sankey.deficit),
            },
            budgets: budgets
                .iter()
                .map(|line| BudgetLineDto {
                    category_id: line.category_id.to_string(),
                    name: line.name.clone(),
                    budget: MoneyDto::from(&line.budget),
                    carry: MoneyDto::from(&line.carry),
                    available: MoneyDto::from(&line.available),
                    spent: MoneyDto::from(&line.spent),
                    remaining: MoneyDto::from(&line.remaining),
                    usage: percent(line.usage),
                    months: line.months,
                    carry_over: line.carry_over,
                    over: line.over,
                })
                .collect(),
            insights: insights
                .iter()
                .filter(|insight| !silenced.contains(&insight.id))
                .map(insight_dto)
                .collect(),
            silenced_insights: silenced.iter().cloned().collect(),
            upcoming: upcoming
                .iter()
                .map(|item| UpcomingDto {
                    id: item.id.to_string(),
                    name: item.name.clone(),
                    due_on: format_date(item.due_on),
                    amount: MoneyDto::from(&item.amount),
                    days: item.days,
                    cadence: cadence_key(item.cadence).into(),
                })
                .collect(),
            monthly: monthly.iter().map(flow_dto).collect(),
            passive,
        })
    }

    /// Rendiconto del periodo con confronto, beneficiari e conti.
    pub fn report(&self, period: Period) -> Result<ReportDto, ApiError> {
        let report = engine::report(&self.store, period, self.base)?;
        let previous = &report.previous_statement;
        let income_delta = report
            .statement
            .total_income
            .checked_sub(previous.total_income)?;
        let expenses_delta = report
            .statement
            .total_expenses
            .checked_sub(previous.total_expenses)?;
        let net_delta = report.statement.net.checked_sub(previous.net)?;
        Ok(ReportDto {
            period_label: period.label_it(),
            start: format_date(period.start),
            end: format_date(period.end),
            statement: statement_dto(&report.statement),
            payees: report
                .payees
                .iter()
                .map(|row| ReportPayeeDto {
                    name: row.name.clone(),
                    kind: if row.is_income { "income" } else { "expense" }.into(),
                    total: MoneyDto::from(&row.total),
                    share: percent(row.share),
                    count: row.count,
                })
                .collect(),
            accounts: report
                .accounts
                .iter()
                .map(|row| ReportAccountDto {
                    name: row.name.clone(),
                    income: MoneyDto::from(&row.income),
                    expenses: MoneyDto::from(&row.expenses),
                    net: MoneyDto::from(&row.net),
                    count: row.count,
                })
                .collect(),
            comparison: ReportComparisonDto {
                label: report.previous.label_it(),
                start: format_date(report.previous.start),
                end: format_date(report.previous.end),
                total_income: MoneyDto::from(&previous.total_income),
                total_expenses: MoneyDto::from(&previous.total_expenses),
                net: MoneyDto::from(&previous.net),
                income_delta: MoneyDto::from(&income_delta),
                expenses_delta: MoneyDto::from(&expenses_delta),
                net_delta: MoneyDto::from(&net_delta),
                income_change: change_percent(income_delta.minor(), previous.total_income.minor()),
                expenses_change: change_percent(
                    expenses_delta.minor(),
                    previous.total_expenses.minor(),
                ),
                net_change: change_percent(net_delta.minor(), previous.net.minor()),
                categories: report
                    .categories
                    .iter()
                    .map(|row| ReportCategoryDto {
                        id: row
                            .category_id
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "senza-categoria".into()),
                        name: row.name.clone(),
                        kind: if row.is_income { "income" } else { "expense" }.into(),
                        current: MoneyDto::from(&row.current),
                        previous: MoneyDto::from(&row.previous),
                        delta: MoneyDto::from(&row.delta),
                        change: row.change.map(percent),
                    })
                    .collect(),
            },
        })
    }

    pub fn ledger(
        &self,
        period: Period,
        search: Option<&str>,
        limit: usize,
    ) -> Result<Vec<LedgerRowDto>, ApiError> {
        let needle = search.map(|text| text.to_lowercase());
        let details = self.store.postings_detail(Some(period))?;
        // Le quote vivono nelle contropartite economiche: una sola query
        // alimenta sia le righe sia il dettaglio dello split, senza N+1 sul
        // registro da 100k righe.
        let mut splits_by_entry: HashMap<String, Vec<LedgerSplitDto>> = HashMap::new();
        for detail in &details {
            if detail.account_kind.is_balance_sheet() || detail.amount.is_zero() {
                continue;
            }
            let Some(category) = detail.category_id else {
                continue;
            };
            let amount = detail.amount.checked_neg()?;
            splits_by_entry
                .entry(detail.entry_id.to_string())
                .or_default()
                .push(LedgerSplitDto {
                    category_id: category.to_string(),
                    category: detail.category_name.clone().unwrap_or_else(|| "—".into()),
                    amount: MoneyDto::from(&amount),
                });
        }
        let mut rows = Vec::new();
        for detail in details {
            // Una riga per movimento: si mostra il lato patrimoniale, non la
            // contropartita economica (che duplicherebbe il registro).
            if detail.amount.is_zero() || !detail.account_kind.is_balance_sheet() {
                continue;
            }
            if let Some(needle) = &needle {
                let haystack = format!(
                    "{} {} {}",
                    detail.memo,
                    detail.category_name.clone().unwrap_or_default(),
                    detail.payee_name.clone().unwrap_or_default()
                )
                .to_lowercase();
                if !haystack.contains(needle) {
                    continue;
                }
            }
            let entry_id = detail.entry_id.to_string();
            let splits = splits_by_entry.get(&entry_id).cloned().unwrap_or_default();
            let category = if splits.len() > 1 {
                splits[0].category.clone()
            } else {
                detail.category_name.unwrap_or_else(|| "—".into())
            };
            rows.push(LedgerRowDto {
                posting_id: detail.posting_id.to_string(),
                // L'ID della riga è quello della scrittura: update/delete
                // lavorano sulla scrittura, non sul posting contabile.
                id: entry_id,
                date: format_date(detail.booked_on),
                account: detail.account_name,
                category,
                payee: detail.payee_name.unwrap_or_default(),
                memo: detail.memo,
                amount: MoneyDto::from(&detail.amount),
                kind: kind_key(detail.account_kind).to_string(),
                status: match detail.status {
                    cifra_domain::EntryStatus::Pending => "pending",
                    cifra_domain::EntryStatus::Cleared => "cleared",
                    cifra_domain::EntryStatus::Reconciled => "reconciled",
                }
                .into(),
                splits,
            });
        }
        rows.sort_by(|a, b| b.date.cmp(&a.date));
        rows.truncate(limit);
        Ok(rows)
    }

    pub fn portfolio(&self, as_of: NaiveDate) -> Result<PortfolioDto, ApiError> {
        let summary = invest_portfolio::portfolio(&self.store, as_of, self.base)?;
        let securities = self.store.securities()?;
        let by_id = securities
            .iter()
            .map(|security| (security.id, security))
            .collect::<HashMap<_, _>>();
        let exposure_rows = self.store.security_exposures()?;
        let mut exposures: HashMap<(SecurityId, ExposureDimension), Vec<&SecurityExposure>> =
            HashMap::new();
        for exposure in &exposure_rows {
            exposures
                .entry((exposure.security_id, exposure.dimension))
                .or_default()
                .push(exposure);
        }
        let dimensions = [
            (
                "asset_class",
                "Per classe",
                Some(ExposureDimension::AssetClass),
            ),
            ("region", "Per area", Some(ExposureDimension::Region)),
            ("sector", "Per settore", Some(ExposureDimension::Sector)),
            ("currency", "Per valuta", None),
        ];
        let mut allocation_groups = Vec::new();
        let mut missing_metadata = BTreeSet::new();
        for (dimension_key, dimension_label, dimension) in dimensions {
            let mut totals: BTreeMap<String, i64> = BTreeMap::new();
            let mut look_through = false;
            for position in &summary.positions {
                let security = by_id.get(&position.security_id);
                let mut remaining = Decimal::ONE;
                if let Some(dimension) = dimension {
                    if let Some(rows) = exposures.get(&(position.security_id, dimension)) {
                        if !rows.is_empty() {
                            look_through = true;
                            for row in rows {
                                if remaining <= Decimal::ZERO {
                                    break;
                                }
                                let weight = row.weight.min(remaining);
                                remaining -= weight;
                                let amount = weighted_money(position.market_value, weight)?;
                                *totals.entry(row.label.clone()).or_default() += amount.minor();
                            }
                        }
                    }
                }
                if remaining <= Decimal::ZERO {
                    continue;
                }
                let direct = match dimension {
                    None => security.map(|security| security.currency.code().to_string()),
                    Some(ExposureDimension::AssetClass) => security
                        .and_then(|security| security.asset_class.clone())
                        .or_else(|| Some(position_kind_label(position))),
                    Some(ExposureDimension::Region) => {
                        security.and_then(|security| security.region.clone())
                    }
                    Some(ExposureDimension::Sector) => {
                        security.and_then(|security| security.sector.clone())
                    }
                };
                let label = match direct {
                    Some(label) => label,
                    None => {
                        missing_metadata.insert(format!(
                            "{} · {}",
                            position.name,
                            match dimension {
                                Some(ExposureDimension::Region) => "area geografica",
                                Some(ExposureDimension::Sector) => "settore",
                                _ => "classe",
                            }
                        ));
                        "Non classificato".into()
                    }
                };
                let amount = weighted_money(position.market_value, remaining)?;
                *totals.entry(label).or_default() += amount.minor();
            }
            let values = totals
                .into_iter()
                .filter(|(_, minor)| *minor > 0)
                .map(|(label, minor)| (label, Money::from_minor(minor, self.base)))
                .collect::<Vec<_>>();
            let slices = allocation_slices(values, summary.total_value)?;
            allocation_groups.push(AllocationGroupDto {
                dimension: dimension_key.into(),
                label: dimension_label.into(),
                method: if look_through {
                    "look-through".into()
                } else {
                    "diretto".into()
                },
                slices,
            });
        }
        let weights = summary
            .positions
            .iter()
            .map(|position| position.weight)
            .collect::<Vec<_>>();
        let concentration = ConcentrationDto {
            hhi: format_decimal(hhi(&weights)),
            effective_positions: format_decimal(effective_n(&weights)),
            positions: summary.positions.len() as u32,
        };
        let mut covered_minor = 0_i64;
        let mut ter_minor = 0_i64;
        for position in &summary.positions {
            let Some(security) = by_id.get(&position.security_id) else {
                continue;
            };
            let Some(ter) = security.ter else {
                continue;
            };
            covered_minor = covered_minor.saturating_add(position.market_value.minor());
            ter_minor = ter_minor.saturating_add(
                ter_cost(position.market_value, ter)
                    .map_err(|error| ApiError::Invalid(format!("TER: {error}")))?
                    .minor(),
            );
        }
        let ter_summary = TerSummaryDto {
            weighted: (covered_minor > 0).then(|| {
                percent((Decimal::from(ter_minor) / Decimal::from(covered_minor)).round_dp(4))
            }),
            annual_cost: (covered_minor > 0)
                .then(|| MoneyDto::from(&Money::from_minor(ter_minor, self.base))),
            coverage: if summary.total_value.is_zero() {
                "0,0%".into()
            } else {
                percent(
                    (Decimal::from(covered_minor) / Decimal::from(summary.total_value.minor()))
                        .round_dp(4),
                )
            },
        };
        let allocation = allocation_groups
            .first()
            .map(|group| group.slices.clone())
            .unwrap_or_default();
        Ok(PortfolioDto {
            as_of: format_date(summary.as_of),
            positions: summary.positions.iter().map(position_dto).collect(),
            securities: self.store.securities()?.iter().map(security_dto).collect(),
            total_value: MoneyDto::from(&summary.total_value),
            total_cost: MoneyDto::from(&summary.total_cost),
            unrealized_gain: MoneyDto::from(&summary.unrealized_gain),
            realized_gain: MoneyDto::from(&summary.realized_gain),
            allocation,
            allocation_groups,
            concentration,
            ter_summary,
            missing_metadata: missing_metadata.into_iter().collect(),
        })
    }

    /// Rendimento del periodo selezionato: Modified Dietz sui valori del solo
    /// portafoglio titoli, con acquisti e vendite come flussi esterni.
    pub fn portfolio_period(&self, period: Period) -> Result<PortfolioPeriodDto, ApiError> {
        let performance = invest_portfolio::period_performance(&self.store, period, self.base)?;
        Ok(PortfolioPeriodDto {
            start: format_date(performance.start),
            end: format_date(performance.end),
            start_value: MoneyDto::from(&performance.start_value),
            end_value: MoneyDto::from(&performance.end_value),
            net_flows: MoneyDto::from(&performance.net_flows),
            income: MoneyDto::from(&performance.income),
            fees: MoneyDto::from(&performance.fees),
            realized_gain: MoneyDto::from(&performance.realized_gain),
            return_rate: performance.return_rate.map(percent),
        })
    }

    /// Elenco degli indici importati, senza dati di mercato remoti.
    pub fn benchmarks(&self) -> Result<Vec<BenchmarkDto>, ApiError> {
        self.store
            .benchmarks()?
            .iter()
            .map(|benchmark| self.benchmark_dto(benchmark))
            .collect()
    }

    fn benchmark_dto(&self, benchmark: &cifra_store::Benchmark) -> Result<BenchmarkDto, ApiError> {
        let points = self.store.benchmark_points(benchmark.id)?;
        Ok(BenchmarkDto {
            id: benchmark.id.to_string(),
            name: benchmark.name.clone(),
            currency: benchmark.currency.code().to_string(),
            points: points.len() as u32,
            first_date: points.first().map(|point| format_date(point.on)),
            last_date: points.last().map(|point| format_date(point.on)),
        })
    }

    /// Importa (o sostituisce) la serie di un indice scelto dall'utente.
    pub fn import_benchmark(
        &mut self,
        request: &BenchmarkImportRequest,
    ) -> Result<BenchmarkDto, ApiError> {
        let name = request.name.trim();
        if name.is_empty() {
            return Err(ApiError::Invalid("nome del benchmark mancante".into()));
        }
        let currency = Currency::from_code(request.currency.trim())
            .map_err(|_| ApiError::Invalid("valuta del benchmark non valida".into()))?;
        let rows = market::parse_benchmark_csv(&request.text)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        if rows.is_empty() {
            return Err(ApiError::Invalid("benchmark senza righe".into()));
        }
        let benchmark = match self.store.benchmark_by_name(name)? {
            Some(existing) => {
                if existing.currency != currency {
                    return Err(ApiError::Invalid(format!(
                        "il benchmark «{}» usa già {}",
                        existing.name,
                        existing.currency.code()
                    )));
                }
                existing
            }
            None => {
                let benchmark = cifra_store::Benchmark {
                    id: uuid::Uuid::now_v7(),
                    name: name.to_string(),
                    currency,
                };
                self.store.insert_benchmark(&benchmark)?;
                benchmark
            }
        };
        // Un CSV può ripetere una data: l'ultima riga vince, come una
        // correzione manuale della serie.
        let mut by_date = std::collections::BTreeMap::new();
        for row in rows {
            by_date.insert(row.on, row.value);
        }
        let fetched_at = chrono::Utc::now().to_rfc3339();
        let points: Vec<cifra_store::BenchmarkPoint> = by_date
            .into_iter()
            .map(|(on, value)| cifra_store::BenchmarkPoint {
                on,
                value,
                source: "CSV".into(),
                fetched_at: Some(fetched_at.clone()),
            })
            .collect();
        self.store.replace_benchmark_points(benchmark.id, &points)?;
        self.benchmark_dto(&benchmark)
    }

    /// Confronto con un benchmark importato, stesso periodo e stessi flussi.
    pub fn compare_benchmark(
        &self,
        request: &BenchmarkComparisonRequest,
    ) -> Result<BenchmarkComparisonDto, ApiError> {
        let benchmark_id = uuid::Uuid::parse_str(request.benchmark_id.trim())
            .map_err(|_| ApiError::Invalid("benchmark non valido".into()))?;
        let period = Period::new(parse_date(&request.start)?, parse_date(&request.end)?)?;
        let comparison =
            invest_portfolio::benchmark_comparison(&self.store, benchmark_id, period, self.base)?;
        Ok(BenchmarkComparisonDto {
            benchmark_id: comparison.benchmark_id.to_string(),
            name: comparison.name,
            currency: comparison.currency.code().to_string(),
            start: format_date(comparison.portfolio.start),
            end: format_date(comparison.portfolio.end),
            portfolio_start_value: MoneyDto::from(&comparison.portfolio.start_value),
            portfolio_end_value: MoneyDto::from(&comparison.portfolio.end_value),
            benchmark_start_value: MoneyDto::from(&comparison.benchmark_start_value),
            benchmark_end_value: MoneyDto::from(&comparison.benchmark_end_value),
            net_flows: MoneyDto::from(&comparison.portfolio.net_flows),
            portfolio_return: comparison.portfolio.return_rate.map(percent),
            benchmark_return: comparison.benchmark_return.map(percent),
            difference: comparison.difference.map(percent),
        })
    }

    /// Salva un prezzo manuale e restituisce il bundle aggiornato.
    pub fn save_security_price(&mut self, input: &PriceInputDto) -> Result<DemoBundle, ApiError> {
        self.snapshot_command(|api| api.save_security_price_inner(input))
    }

    fn save_security_price_inner(&mut self, input: &PriceInputDto) -> Result<DemoBundle, ApiError> {
        let security = self.load_security(Some(input.security_id.as_str()))?;
        let on = parse_date(&input.date)?;
        let value = parse_quantity(Some(&input.value), "prezzo")?;
        self.store.upsert_price(&PricePoint {
            security_id: security.id,
            on,
            value,
            currency: security.currency,
            source: "Manuale".into(),
            fetched_at: None,
        })?;
        bundle_for(self, chrono::Utc::now().date_naive())
    }

    /// Importa un CSV prezzi e restituisce il bundle aggiornato. Le righe
    /// con ticker/ISIN sconosciuto o valuta diversa sono dichiarate in `errors`.
    pub fn import_security_prices(
        &mut self,
        request: &PriceImportRequest,
    ) -> Result<PriceImportOutcomeDto, ApiError> {
        self.snapshot_command(|api| api.import_security_prices_inner(request))
    }

    fn import_security_prices_inner(
        &mut self,
        request: &PriceImportRequest,
    ) -> Result<PriceImportOutcomeDto, ApiError> {
        let rows = market::parse_price_csv(&request.text)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let securities = self.store.securities()?;
        let mut imported = 0_u32;
        let mut skipped = 0_u32;
        let mut errors = Vec::new();
        for row in rows {
            let security = securities.iter().find(|security| {
                security
                    .ticker
                    .as_deref()
                    .is_some_and(|ticker| ticker.eq_ignore_ascii_case(&row.symbol))
                    || security
                        .isin
                        .as_deref()
                        .is_some_and(|isin| isin.eq_ignore_ascii_case(&row.symbol))
            });
            let Some(security) = security else {
                skipped += 1;
                errors.push(format!("simbolo sconosciuto: {}", row.symbol));
                continue;
            };
            if security.currency != row.currency {
                skipped += 1;
                errors.push(format!(
                    "{}: valuta {} diversa da {}",
                    row.symbol,
                    row.currency.code(),
                    security.currency.code()
                ));
                continue;
            }
            self.store.upsert_price(&PricePoint {
                security_id: security.id,
                on: row.on,
                value: row.value,
                currency: row.currency,
                source: "CSV".into(),
                fetched_at: Some(chrono::Utc::now().to_rfc3339()),
            })?;
            imported += 1;
        }
        Ok(PriceImportOutcomeDto {
            bundle: bundle_for(self, chrono::Utc::now().date_naive())?,
            imported,
            skipped,
            errors,
        })
    }

    /// Esegue un'operazione su titoli in modo atomico. Acquisto, vendita,
    /// dividendo, cedola e commissione producono una scrittura bilanciata;
    /// split e trasferimento aggiornano i lotti senza movimentare denaro.
    /// L'undo ripristina l'immagine completa, lotti e scarichi compresi.
    pub fn execute_security_operation(
        &mut self,
        input: &SecurityOperationInput,
    ) -> Result<(), ApiError> {
        self.snapshot_command(|api| api.security_operation_inner(input))
    }

    fn security_operation_inner(&mut self, input: &SecurityOperationInput) -> Result<(), ApiError> {
        let date = parse_date(&input.date)?;
        let account = self.load_account(&input.account_id)?;
        match input.kind {
            SecurityOperationKind::Buy => self.security_buy(input, date, &account),
            SecurityOperationKind::Sell => self.security_sell(input, date, &account),
            SecurityOperationKind::Swap => self.security_swap(input, date, &account),
            SecurityOperationKind::Dividend | SecurityOperationKind::Coupon => {
                self.security_income(input, date, &account)
            }
            SecurityOperationKind::Fee => self.security_fee(input, date, &account),
            SecurityOperationKind::Split => self.security_split(input, date, &account),
            SecurityOperationKind::Transfer => self.security_transfer(input, date, &account),
        }
    }

    fn load_account(&self, id: &str) -> Result<Account, ApiError> {
        let uuid = uuid::Uuid::parse_str(id.trim())
            .map_err(|_| ApiError::Invalid("conto non valido".into()))?;
        self.store
            .account(AccountId(uuid))?
            .ok_or_else(|| ApiError::NotFound("conto".into()))
    }

    fn load_security(&self, id: Option<&str>) -> Result<Security, ApiError> {
        let id = id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| ApiError::Invalid("strumento mancante".into()))?;
        let uuid = uuid::Uuid::parse_str(id)
            .map_err(|_| ApiError::Invalid("strumento non valido".into()))?;
        self.store
            .security(SecurityId(uuid))?
            .ok_or_else(|| ApiError::NotFound("strumento".into()))
    }

    fn cash_account(&self, input: &SecurityOperationInput) -> Result<Account, ApiError> {
        let id = input
            .cash_account_id
            .as_deref()
            .or_else(|| (input.kind == SecurityOperationKind::Fee).then_some(&input.account_id))
            .ok_or_else(|| ApiError::Invalid("conto di liquidità mancante".into()))?;
        let account = self.load_account(id)?;
        if account.kind != AccountKind::Asset {
            return Err(ApiError::Invalid(
                "il conto di liquidità deve essere un conto patrimoniale".into(),
            ));
        }
        Ok(account)
    }

    fn operation_category(
        &self,
        id: Option<&str>,
        kind: CategoryKind,
    ) -> Result<Option<Category>, ApiError> {
        let Some(id) = id.map(str::trim).filter(|value| !value.is_empty()) else {
            return Ok(None);
        };
        let uuid = uuid::Uuid::parse_str(id)
            .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
        let category = self
            .store
            .category(CategoryId(uuid))?
            .ok_or_else(|| ApiError::NotFound("categoria".into()))?;
        if category.kind != kind {
            return Err(ApiError::Invalid(
                "tipo di categoria non adatto all'operazione".into(),
            ));
        }
        Ok(Some(category))
    }

    fn security_entry(
        &self,
        entry_id: cifra_domain::EntryId,
        date: NaiveDate,
        memo: &str,
        postings: Vec<Posting>,
    ) -> Result<JournalEntry, ApiError> {
        let entry = JournalEntry {
            id: entry_id,
            booked_on: date,
            value_on: date,
            payee_id: None,
            memo: memo.to_string(),
            status: EntryStatus::Cleared,
            source: cifra_domain::EntrySource::Manual,
            import_batch_id: None,
            postings,
        };
        entry.validate()?;
        Ok(entry)
    }

    fn security_buy(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        account: &Account,
    ) -> Result<(), ApiError> {
        if account.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid("conto titoli non valido".into()));
        }
        let security = self.load_security(input.security_id.as_deref())?;
        let cash = self.cash_account(input)?;
        if security.currency != account.currency || security.currency != cash.currency {
            return Err(ApiError::Invalid(
                "titolo e conti devono avere la stessa valuta".into(),
            ));
        }
        let quantity = parse_quantity(input.quantity.as_deref(), "quantità")?;
        let price = parse_non_negative(input.unit_price.as_deref(), "prezzo")?;
        let fees = Money::from_minor(parse_fees(input.fees_minor)?, security.currency);
        let cost = Money::from_major(
            quantity * price,
            security.currency,
            cifra_money::RoundingPolicy::HalfEven,
        )?;
        if cost.is_zero() {
            return Err(ApiError::Invalid("controvalore nullo".into()));
        }
        let category =
            self.operation_category(input.category_id.as_deref(), CategoryKind::Expense)?;
        let entry_id = cifra_domain::EntryId::new();
        let lot = Lot {
            id: LotId::new(),
            security_id: security.id,
            account_id: account.id,
            opened_entry_id: Some(entry_id),
            qty_open: quantity,
            unit_cost: price,
            cost_currency: security.currency,
            acquired_on: date,
            fees,
        };
        let mut postings = vec![
            Posting::new(entry_id, account.id, cost).with_security(quantity, price, Some(lot.id)),
            Posting::new(entry_id, cash.id, cost.checked_add(fees)?.checked_neg()?),
        ];
        if !fees.is_zero() {
            let (expense, _) = self.system_account(AccountKind::Expense, security.currency)?;
            let mut posting = Posting::new(entry_id, expense, fees);
            if let Some(category) = &category {
                posting = posting.with_category(category.id);
            }
            postings.push(posting);
        }
        let entry = self.security_entry(
            entry_id,
            date,
            &memo_or(&input.memo, "Acquisto titolo"),
            postings,
        )?;
        self.store.insert_entry(&entry)?;
        self.store.insert_lot(&lot)?;
        Ok(())
    }

    fn security_sell(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        account: &Account,
    ) -> Result<(), ApiError> {
        if account.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid("conto titoli non valido".into()));
        }
        let security = self.load_security(input.security_id.as_deref())?;
        let cash = self.cash_account(input)?;
        if security.currency != account.currency || security.currency != cash.currency {
            return Err(ApiError::Invalid(
                "titolo e conti devono avere la stessa valuta".into(),
            ));
        }
        let quantity = parse_quantity(input.quantity.as_deref(), "quantità")?;
        let price = parse_non_negative(input.unit_price.as_deref(), "prezzo")?;
        let fees = Money::from_minor(parse_fees(input.fees_minor)?, security.currency);
        let method = parse_cost_method(input.method.as_deref())?;
        let disposals = self.store.disposals()?;
        let splits = self.store.lot_splits()?;
        let transfers = self.store.lot_transfers()?;
        let lots = self
            .store
            .lots(Some(security.id))?
            .into_iter()
            .filter(|lot| lot.account_id == account.id)
            .filter_map(|lot| {
                let remaining = lot.qty_open_at_with_events(date, &disposals, &splits, &transfers);
                (remaining > Decimal::ZERO).then(|| {
                    LotPosition::new(
                        lot.id.to_string(),
                        lot.acquired_on,
                        remaining,
                        lot.unit_cost_at(date, &splits),
                    )
                })
            })
            .collect::<Vec<_>>();
        let gross = Money::from_major(
            quantity * price,
            security.currency,
            cifra_money::RoundingPolicy::HalfEven,
        )?;
        let net = gross.checked_sub(fees)?;
        if net.is_negative() {
            return Err(ApiError::Invalid(
                "le commissioni superano il ricavo della vendita".into(),
            ));
        }
        let outcome = dispose(&lots, quantity, gross, method)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let category =
            self.operation_category(input.category_id.as_deref(), CategoryKind::Expense)?;
        let entry_id = cifra_domain::EntryId::new();
        let mut postings = vec![
            Posting::new(entry_id, cash.id, net),
            Posting::new(entry_id, account.id, outcome.cost.checked_neg()?)
                .with_security(quantity, price, None),
        ];
        if !fees.is_zero() {
            let (expense, _) = self.system_account(AccountKind::Expense, security.currency)?;
            let mut posting = Posting::new(entry_id, expense, fees);
            if let Some(category) = &category {
                posting = posting.with_category(category.id);
            }
            postings.push(posting);
        }
        if !outcome.gain.is_zero() {
            let (income, _) = self.system_account(AccountKind::Income, security.currency)?;
            postings.push(Posting::new(entry_id, income, outcome.gain.checked_neg()?));
        }
        let entry = self.security_entry(
            entry_id,
            date,
            &memo_or(&input.memo, "Vendita titolo"),
            postings,
        )?;
        self.store.insert_entry(&entry)?;
        self.record_disposals(&outcome, entry_id, date, gross, method)?;
        Ok(())
    }

    /// Permuta due strumenti senza movimentare liquidità: il controvalore
    /// della cessione diventa il costo del nuovo lotto, le commissioni sono
    /// una spesa e la plusvalenza/minusvalenza resta quella realizzata.
    fn security_swap(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        account: &Account,
    ) -> Result<(), ApiError> {
        if account.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid("conto titoli non valido".into()));
        }
        let security = self.load_security(input.security_id.as_deref())?;
        let destination_security = self.load_security(input.destination_security_id.as_deref())?;
        if destination_security.id == security.id {
            return Err(ApiError::Invalid(
                "i due strumenti della permuta coincidono".into(),
            ));
        }
        if destination_security.currency != security.currency {
            return Err(ApiError::Invalid(
                "i due strumenti della permuta devono avere la stessa valuta".into(),
            ));
        }
        let destination = match input.destination_account_id.as_deref() {
            Some(id) => self.load_account(id)?,
            None => account.clone(),
        };
        if destination.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid(
                "il conto di destinazione deve essere un conto titoli".into(),
            ));
        }
        if destination.currency != security.currency {
            return Err(ApiError::Invalid(
                "titolo e conti devono avere la stessa valuta".into(),
            ));
        }
        let quantity = parse_quantity(input.quantity.as_deref(), "quantità ceduta")?;
        let destination_quantity =
            parse_quantity(input.destination_quantity.as_deref(), "quantità acquistata")?;
        let price = parse_non_negative(input.unit_price.as_deref(), "prezzo")?;
        let fees = Money::from_minor(parse_fees(input.fees_minor)?, security.currency);
        let gross = Money::from_major(
            quantity * price,
            security.currency,
            cifra_money::RoundingPolicy::HalfEven,
        )?;
        if gross.is_zero() {
            return Err(ApiError::Invalid("controvalore nullo".into()));
        }
        let method = parse_cost_method(input.method.as_deref())?;
        let disposals = self.store.disposals()?;
        let splits = self.store.lot_splits()?;
        let transfers = self.store.lot_transfers()?;
        let lots = self
            .store
            .lots(Some(security.id))?
            .into_iter()
            .filter(|lot| lot.account_id == account.id)
            .filter_map(|lot| {
                let remaining = lot.qty_open_at_with_events(date, &disposals, &splits, &transfers);
                (remaining > Decimal::ZERO).then(|| {
                    LotPosition::new(
                        lot.id.to_string(),
                        lot.acquired_on,
                        remaining,
                        lot.unit_cost_at(date, &splits),
                    )
                })
            })
            .collect::<Vec<_>>();
        let outcome = dispose(&lots, quantity, gross, method)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let cash = if fees.is_zero() {
            None
        } else {
            Some(self.cash_account(input)?)
        };
        let category =
            self.operation_category(input.category_id.as_deref(), CategoryKind::Expense)?;
        // Il costo unitario deriva dal controvalore in centesimi: il lotto
        // acquistato vale esattamente quanto la cessione, senza perdite di cent.
        // Le commissioni sono pagate dalla liquidità e restano una spesa.
        let unit_cost = Decimal::from(gross.minor()) / (Decimal::from(100) * destination_quantity);
        let entry_id = cifra_domain::EntryId::new();
        let lot = Lot {
            id: LotId::new(),
            security_id: destination_security.id,
            account_id: destination.id,
            opened_entry_id: Some(entry_id),
            qty_open: destination_quantity,
            unit_cost,
            cost_currency: destination_security.currency,
            acquired_on: date,
            fees: Money::zero(destination_security.currency),
        };
        let mut postings = vec![
            Posting::new(entry_id, destination.id, gross).with_security(
                destination_quantity,
                unit_cost,
                Some(lot.id),
            ),
            Posting::new(entry_id, account.id, outcome.cost.checked_neg()?)
                .with_security(quantity, price, None),
        ];
        if let Some(cash) = cash {
            postings.push(Posting::new(entry_id, cash.id, fees.checked_neg()?));
            let (expense, _) = self.system_account(AccountKind::Expense, security.currency)?;
            let mut posting = Posting::new(entry_id, expense, fees);
            if let Some(category) = &category {
                posting = posting.with_category(category.id);
            }
            postings.push(posting);
        }
        if !outcome.gain.is_zero() {
            let (income, _) = self.system_account(AccountKind::Income, security.currency)?;
            postings.push(Posting::new(entry_id, income, outcome.gain.checked_neg()?));
        }
        let entry = self.security_entry(
            entry_id,
            date,
            &memo_or(&input.memo, "Permuta titoli"),
            postings,
        )?;
        self.store.insert_entry(&entry)?;
        self.store.insert_lot(&lot)?;
        self.record_disposals(&outcome, entry_id, date, gross, method)?;
        Ok(())
    }

    fn record_disposals(
        &mut self,
        outcome: &DisposalOutcome,
        entry_id: cifra_domain::EntryId,
        date: NaiveDate,
        gross: Money,
        method: CostMethod,
    ) -> Result<(), ApiError> {
        let mut allocated_minor = 0_i64;
        let mut cumulative_qty = Decimal::ZERO;
        for (index, slice) in outcome.slices.iter().enumerate() {
            let lot_id = uuid::Uuid::parse_str(&slice.lot_id)
                .map_err(|_| ApiError::Invalid("lotto non valido".into()))?;
            // Il ricavo va ripartito tra gli scarichi in proporzione alla
            // quantità; l'ultimo prende il resto così la somma resta esatta.
            cumulative_qty += slice.qty;
            let proceeds = if index + 1 == outcome.slices.len() {
                Money::from_minor(gross.minor() - allocated_minor, gross.currency())
            } else {
                let exact = Decimal::from(gross.minor()) * cumulative_qty / outcome.qty;
                let rounded = exact.round().to_i64().unwrap_or(0);
                let slice_minor = rounded - allocated_minor;
                allocated_minor += slice_minor;
                Money::from_minor(slice_minor, gross.currency())
            };
            self.store.insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: LotId::from_uuid(lot_id),
                entry_id: Some(entry_id),
                qty: slice.qty,
                proceeds,
                method,
                disposed_on: date,
            })?;
        }
        Ok(())
    }

    fn security_income(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        account: &Account,
    ) -> Result<(), ApiError> {
        if account.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid("conto titoli non valido".into()));
        }
        let security = self.load_security(input.security_id.as_deref())?;
        let cash = self.cash_account(input)?;
        if security.currency != cash.currency {
            return Err(ApiError::Invalid(
                "titolo e conto di liquidità devono avere la stessa valuta".into(),
            ));
        }
        let amount = Money::from_minor(
            parse_positive_amount(input.amount_minor, "importo")?,
            security.currency,
        );
        let category =
            self.operation_category(input.category_id.as_deref(), CategoryKind::Income)?;
        let entry_id = cifra_domain::EntryId::new();
        let (income, _) = self.system_account(AccountKind::Income, security.currency)?;
        let mut credit = Posting::new(entry_id, income, amount.checked_neg()?);
        if let Some(category) = &category {
            credit = credit.with_category(category.id);
        }
        let postings = vec![Posting::new(entry_id, cash.id, amount), credit];
        let label = match input.kind {
            SecurityOperationKind::Dividend => "Dividendo",
            _ => "Cedola",
        };
        let memo = memo_or(&input.memo, label);
        let entry = self.security_entry(entry_id, date, &memo, postings)?;
        self.store.insert_entry(&entry)?;
        self.store.insert_income_event(&IncomeEvent {
            id: uuid::Uuid::now_v7(),
            security_id: Some(security.id),
            account_id: account.id,
            entry_id: Some(entry_id),
            kind: match input.kind {
                SecurityOperationKind::Dividend => IncomeEventKind::Dividend,
                _ => IncomeEventKind::Coupon,
            },
            paid_on: date,
            gross: amount,
            memo,
        })?;
        Ok(())
    }

    fn security_fee(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        account: &Account,
    ) -> Result<(), ApiError> {
        if account.kind != AccountKind::Asset {
            return Err(ApiError::Invalid(
                "la commissione si addebita su un conto di liquidità".into(),
            ));
        }
        let fees = Money::from_minor(
            parse_positive_amount(input.amount_minor, "importo")?,
            account.currency,
        );
        let category =
            self.operation_category(input.category_id.as_deref(), CategoryKind::Expense)?;
        let entry_id = cifra_domain::EntryId::new();
        let (expense, _) = self.system_account(AccountKind::Expense, account.currency)?;
        let mut debit = Posting::new(entry_id, expense, fees);
        if let Some(category) = &category {
            debit = debit.with_category(category.id);
        }
        let postings = vec![
            Posting::new(entry_id, account.id, fees.checked_neg()?),
            debit,
        ];
        let entry = self.security_entry(
            entry_id,
            date,
            &memo_or(&input.memo, "Commissioni titoli"),
            postings,
        )?;
        self.store.insert_entry(&entry)?;
        Ok(())
    }

    fn security_split(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        account: &Account,
    ) -> Result<(), ApiError> {
        if account.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid("conto titoli non valido".into()));
        }
        let security = self.load_security(input.security_id.as_deref())?;
        let ratio = parse_split_ratio(input.ratio.as_deref())?;
        if ratio <= Decimal::ZERO || ratio == Decimal::ONE {
            return Err(ApiError::Invalid(
                "il rapporto di split deve essere positivo e diverso da uno".into(),
            ));
        }
        let disposals = self.store.disposals()?;
        let splits = self.store.lot_splits()?;
        let transfers = self.store.lot_transfers()?;
        let lots = self
            .store
            .lots(Some(security.id))?
            .into_iter()
            .collect::<Vec<_>>();
        let open_lots = lots
            .iter()
            .filter(|lot| {
                lot.qty_open_at_with_events(date, &disposals, &splits, &transfers) > Decimal::ZERO
            })
            .collect::<Vec<_>>();
        if open_lots.is_empty() {
            return Err(ApiError::NotFound("lotti da dividere".into()));
        }
        for lot in open_lots {
            self.store.insert_lot_split(&LotSplit {
                id: uuid::Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                ratio,
                on: date,
            })?;
        }
        Ok(())
    }

    fn security_transfer(
        &mut self,
        input: &SecurityOperationInput,
        date: NaiveDate,
        source: &Account,
    ) -> Result<(), ApiError> {
        if source.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid(
                "conto titoli di partenza non valido".into(),
            ));
        }
        let destination_id = input
            .destination_account_id
            .as_deref()
            .ok_or_else(|| ApiError::Invalid("conto titoli di destinazione mancante".into()))?;
        let destination = self.load_account(destination_id)?;
        if destination.kind != AccountKind::SecurityHolding {
            return Err(ApiError::Invalid(
                "il conto di destinazione deve essere un conto titoli".into(),
            ));
        }
        if destination.id == source.id {
            return Err(ApiError::Invalid(
                "origine e destinazione coincidono".into(),
            ));
        }
        if destination.currency != source.currency {
            return Err(ApiError::Invalid(
                "i due conti titoli devono avere la stessa valuta".into(),
            ));
        }
        let security = self.load_security(input.security_id.as_deref())?;
        let disposals = self.store.disposals()?;
        let splits = self.store.lot_splits()?;
        let transfers = self.store.lot_transfers()?;
        let lots = self
            .store
            .lots(Some(security.id))?
            .into_iter()
            .filter(|lot| lot.account_id == source.id)
            .collect::<Vec<_>>();
        let open_lots = lots
            .iter()
            .filter_map(|lot| {
                let available = lot.qty_open_at_with_events(date, &disposals, &splits, &transfers);
                (available > Decimal::ZERO).then_some((lot.clone(), available))
            })
            .collect::<Vec<_>>();
        if open_lots.is_empty() {
            return Err(ApiError::NotFound("lotti da trasferire".into()));
        }
        let available: Decimal = open_lots.iter().map(|(_, qty)| *qty).sum();
        let requested = match input.quantity.as_deref() {
            Some(text) => parse_quantity(Some(text), "quantità da trasferire")?,
            None => available,
        };
        if requested > available {
            return Err(ApiError::Invalid(format!(
                "quantità da trasferire superiore alla disponibilità ({available})"
            )));
        }
        let mut remaining = requested;
        for (lot, lot_available) in open_lots {
            if remaining.is_zero() {
                break;
            }
            let take = remaining.min(lot_available);
            let fee_share_minor = if lot.fees.minor() > 0 && lot_available > Decimal::ZERO {
                (Decimal::from(lot.fees.minor()) * take / lot_available)
                    .round()
                    .to_i64()
                    .unwrap_or(lot.fees.minor())
            } else {
                0
            };
            let destination_lot = Lot {
                id: LotId::new(),
                security_id: security.id,
                account_id: destination.id,
                opened_entry_id: None,
                qty_open: take,
                unit_cost: lot.unit_cost_at(date, &splits),
                cost_currency: lot.cost_currency,
                acquired_on: lot.acquired_on,
                fees: Money::from_minor(fee_share_minor, lot.cost_currency),
            };
            self.store.insert_lot(&destination_lot)?;
            if fee_share_minor > 0 {
                let mut source_lot = lot.clone();
                source_lot.fees = Money::from_minor(
                    lot.fees.minor().saturating_sub(fee_share_minor),
                    lot.cost_currency,
                );
                self.store.update_lot(&source_lot)?;
            }
            self.store.insert_lot_transfer(&LotTransfer {
                id: uuid::Uuid::now_v7(),
                from_lot_id: lot.id,
                to_lot_id: destination_lot.id,
                qty: take,
                on: date,
            })?;
            remaining -= take;
        }
        Ok(())
    }

    pub fn wealth(&self, as_of: NaiveDate) -> Result<WealthDto, ApiError> {
        let net_worth = engine::net_worth(&self.store, as_of, self.base)?;
        let start = first_of_month(as_of)?
            .checked_sub_months(Months::new(23))
            .unwrap_or(as_of);
        let history_period = Period::new(start, as_of)?;
        let history = engine::net_worth_history(&self.store, history_period, self.base)?;
        let current_inflation = self.store.inflation_at(as_of)?;
        let mut points = Vec::with_capacity(history.len());
        for (date, snapshot) in &history {
            let point_inflation = self.store.inflation_at(*date)?;
            let real_net = match (&current_inflation, point_inflation) {
                (Some(current), Some(point)) => Some(MoneyDto::from(&real_money(
                    snapshot.net,
                    current.index,
                    point.index,
                )?)),
                _ => None,
            };
            points.push(WealthHistoryPointDto {
                date: format_date(*date),
                label: month_label(*date),
                net: MoneyDto::from(&snapshot.net),
                real_net,
                liquid: MoneyDto::from(&snapshot.liquid),
                invested: MoneyDto::from(&snapshot.invested),
                other_assets: MoneyDto::from(&snapshot.other_assets),
                assets: MoneyDto::from(&snapshot.assets),
                liabilities: MoneyDto::from(&snapshot.liabilities),
                asset_items: self
                    .store
                    .valuations_at(*date)?
                    .iter()
                    .map(asset_dto)
                    .collect(),
            });
        }
        let assets = self
            .store
            .valuations_at(as_of)?
            .iter()
            .map(asset_dto)
            .collect();
        Ok(WealthDto {
            as_of: format_date(as_of),
            net_worth: net_worth_dto(&net_worth),
            assets,
            history: points,
            inflation: current_inflation.map(|point| InflationDto {
                area: point.area,
                on_date: format_date(point.on_date),
                index: format_decimal(point.index),
                source: point.source,
            }),
        })
    }

    pub fn analysis(&self, period: Period) -> Result<AnalysisDto, ApiError> {
        let statement = engine::income_statement(&self.store, period, self.base)?;
        let monthly = engine::monthly_flows(&self.store, period.end, 12, self.base)?;
        let insights = self.insights_with_concentration(period)?;
        let silenced = self.silenced_insight_ids()?;
        let mut top: Vec<CategoryDto> = statement
            .expenses
            .iter()
            .map(|total| CategoryDto {
                id: total
                    .category_id
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "senza-categoria".into()),
                name: total.name.clone(),
                kind: "expense".into(),
                essential: total.essential,
                total: MoneyDto::from(&total.total),
            })
            .collect();
        top.truncate(8);
        let essential: i64 = statement
            .expenses
            .iter()
            .filter(|total| total.essential)
            .map(|total| total.total.minor())
            .sum();
        let months = period.days().max(1);
        let average = statement.total_expenses.minor() * 30 / months;
        Ok(AnalysisDto {
            period_label: period.label_it(),
            top_expenses: top,
            monthly: monthly.iter().map(flow_dto).collect(),
            savings_rate: percent(statement.savings_rate),
            average_monthly_expenses: MoneyDto::from(&Money::from_minor(average, self.base)),
            essential_monthly: MoneyDto::from(&Money::from_minor(
                essential * 30 / months.max(1),
                self.base,
            )),
            insights: insights
                .iter()
                .filter(|insight| !silenced.contains(&insight.id))
                .map(insight_dto)
                .collect(),
            silenced_insights: silenced.iter().cloned().collect(),
        })
    }

    pub fn planning(&self, as_of: NaiveDate) -> Result<PlanningDto, ApiError> {
        let wealth = engine::net_worth(&self.store, as_of, self.base)?;
        let period = Period::new(
            first_of_month(as_of)?
                .checked_sub_months(Months::new(11))
                .unwrap_or(as_of),
            as_of,
        )?;
        let statement = engine::income_statement(&self.store, period, self.base)?;
        let essential: i64 = statement
            .expenses
            .iter()
            .filter(|total| total.essential)
            .map(|total| total.total.minor())
            .sum();
        let essential_monthly = essential / 12;
        let fire_number = if statement.total_expenses.minor() > 0 {
            let annual = statement.total_expenses.minor();
            Money::from_minor((annual * 100 / 4).max(0), self.base)
        } else {
            Money::zero(self.base)
        };
        let fire_progress = if fire_number.is_zero() {
            "0,0%".into()
        } else {
            percent(Decimal::from(wealth.net.minor()) / Decimal::from(fire_number.minor()))
        };
        let emergency_months = if essential_monthly > 0 {
            Decimal::from(wealth.liquid.minor()) / Decimal::from(essential_monthly)
        } else {
            Decimal::ZERO
        };

        let mut loans = Vec::new();
        for loan in self.store.loans()? {
            loans.push(loan_dto(&loan, as_of)?);
        }
        let mut goals = Vec::new();
        for goal in self.store.goals()? {
            let gap = goal.gap()?;
            let months_left = (goal.target_on - as_of).num_days() / 30;
            goals.push(GoalDto {
                id: goal.id.to_string(),
                name: goal.name.clone(),
                target: MoneyDto::from(&goal.target),
                allocated: MoneyDto::from(&goal.allocated),
                gap: MoneyDto::from(&gap),
                monthly: MoneyDto::from(&goal.monthly),
                target_on: format_date(goal.target_on),
                progress: if goal.target.is_zero() {
                    "0,0%".into()
                } else {
                    percent(
                        Decimal::from(goal.allocated.minor()) / Decimal::from(goal.target.minor()),
                    )
                },
                months_left: months_left.max(0),
            });
        }

        Ok(PlanningDto {
            as_of: format_date(as_of),
            loans,
            goals,
            fire_number: MoneyDto::from(&fire_number),
            fire_progress,
            emergency_months: format!("{emergency_months:.1}").replace('.', ","),
            emergency_target: MoneyDto::from(&Money::from_minor(essential_monthly * 6, self.base)),
            disclaimer: "Solo aritmetica sui tuoi dati: nessuna raccomandazione di investimento. \
                         Le stime fiscali sono di supporto e vanno verificate con un commercialista."
                .into(),
        })
    }

    fn fallback_category(&mut self, kind: CategoryKind) -> Result<CategoryId, ApiError> {
        let name = if kind == CategoryKind::Income {
            "Altre entrate"
        } else {
            "Altre spese"
        };
        if let Some(category) = self
            .store
            .categories()?
            .into_iter()
            .find(|category| category.name == name && category.kind == kind)
        {
            return Ok(category.id);
        }
        let category = Category::new(kind, name);
        self.store.insert_category(&category)?;
        Ok(category.id)
    }

    /// Legge il file e prepara l'anteprima senza scrivere nulla.
    fn prepare_import(
        &self,
        account_id: &str,
        file_name: &str,
        content: &str,
        mapping: Option<&ImportMappingDto>,
    ) -> Result<PreparedImport, ApiError> {
        if content.trim().is_empty() {
            return Err(ApiError::Invalid("il file è vuoto".into()));
        }
        if content.len() > 20 * 1024 * 1024 {
            return Err(ApiError::Invalid(
                "il file supera il limite di 20 MB".into(),
            ));
        }
        let uuid = uuid::Uuid::parse_str(account_id)
            .map_err(|_| ApiError::Invalid("conto non valido".into()))?;
        let account = self
            .store
            .account(AccountId(uuid))?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        if !account.kind.is_balance_sheet() {
            return Err(ApiError::Invalid(
                "scegli un conto patrimoniale per l'import".into(),
            ));
        }
        let format = mapping
            .and_then(|mapping| Format::from_key(&mapping.format))
            .or_else(|| cifra_import::detect_format(file_name, content))
            .ok_or_else(|| {
                ApiError::Invalid("formato non riconosciuto: usa CSV, OFX, QIF o CAMT.053".into())
            })?;
        let batch_id = uuid::Uuid::now_v7();
        let account_key = account.id.to_string();
        let base = account.currency;

        let mut profile = if format == Format::Qif {
            qif_default_profile()
        } else if format == Format::Ofx {
            ofx_default_profile()
        } else {
            BankProfile::italian_default()
        };
        let mut signature = None;
        let mut saved_profile = None;
        let (transactions, rejected, header, sample, row_count, column_count) = match format {
            Format::Csv => {
                let delimiter = mapping
                    .and_then(|mapping| mapping.delimiter.chars().next())
                    .unwrap_or_else(|| guess_delimiter(content));
                let initial = BankProfile {
                    delimiter,
                    name: "Rilevamento".into(),
                    ..BankProfile::italian_default()
                };
                let probe = cifra_import::read_csv(content, &initial);
                let signature_key = profile_signature(format, &initial, &probe.header, probe.width);
                let stored = self.store.import_profile(&signature_key)?;
                saved_profile = stored.as_ref().map(|(name, _)| name.clone());
                profile = if let Some(mapping) = mapping {
                    mapping.to_profile()?
                } else if let Some((_, json)) = stored.as_ref() {
                    serde_json::from_str(json).map_err(|_| {
                        ApiError::Invalid("il profilo salvato non è leggibile".into())
                    })?
                } else {
                    guess_csv_profile(
                        &probe.header,
                        &probe.rows.iter().take(6).cloned().collect::<Vec<_>>(),
                        delimiter,
                        content,
                    )
                };
                signature = Some(signature_key);
                let document = cifra_import::read_csv(content, &profile);
                let outcome =
                    cifra_import::import_csv_lenient(content, &profile, base, &account_key)?;
                (
                    outcome.transactions,
                    outcome.rejected,
                    document.header.clone(),
                    document.rows.iter().take(6).cloned().collect::<Vec<_>>(),
                    outcome.total_rows,
                    outcome.width,
                )
            }
            Format::Qif => {
                let signature_key = format!("{}:profilo:v1", format.key());
                let stored = self.store.import_profile(&signature_key)?;
                saved_profile = stored.as_ref().map(|(name, _)| name.clone());
                profile = if let Some(mapping) = mapping {
                    mapping.to_profile()?
                } else if let Some((_, json)) = stored.as_ref() {
                    serde_json::from_str(json).map_err(|_| {
                        ApiError::Invalid("il profilo QIF salvato non è leggibile".into())
                    })?
                } else {
                    qif_default_profile()
                };
                if !matches!(profile.date_format.as_str(), "%d/%m/%Y" | "%m/%d/%Y") {
                    return Err(ApiError::Invalid(
                        "ordine data QIF non valido: scegli giorno/mese o mese/giorno".into(),
                    ));
                }
                signature = Some(signature_key);
                let day_first = profile.date_format.starts_with("%d");
                let outcome = cifra_import::import_qif_lenient(
                    content,
                    base,
                    &account_key,
                    day_first,
                    profile.invert_sign,
                )
                .map_err(|error| ApiError::Invalid(format!("QIF non valido: {error}")))?;
                (
                    outcome.transactions,
                    outcome.rejected,
                    vec!["D".into(), "T".into(), "P".into(), "M".into()],
                    Vec::new(),
                    outcome.total_rows,
                    outcome.field_count,
                )
            }
            Format::Ofx => {
                let signature_key = format!("{}:profilo:v1", format.key());
                let stored = self.store.import_profile(&signature_key)?;
                saved_profile = stored.as_ref().map(|(name, _)| name.clone());
                profile = if let Some(mapping) = mapping {
                    mapping.to_profile()?
                } else if let Some((_, json)) = stored.as_ref() {
                    serde_json::from_str(json).map_err(|_| {
                        ApiError::Invalid("il profilo OFX salvato non è leggibile".into())
                    })?
                } else {
                    ofx_default_profile()
                };
                signature = Some(signature_key);
                let outcome = cifra_import::import_ofx_lenient(
                    content,
                    base,
                    &account_key,
                    profile.invert_sign,
                )
                .map_err(|error| ApiError::Invalid(format!("OFX non valido: {error}")))?;
                (
                    outcome.transactions,
                    outcome.rejected,
                    vec![
                        "DTPOSTED".into(),
                        "TRNAMT".into(),
                        "NAME".into(),
                        "MEMO".into(),
                        "FITID".into(),
                    ],
                    Vec::new(),
                    outcome.total_rows,
                    outcome.field_count,
                )
            }
            Format::Camt053 => {
                let transactions = cifra_import::import_camt053(content, base, &account_key)?;
                let count = transactions.len();
                (
                    transactions,
                    Vec::<cifra_import::RejectedLine>::new(),
                    vec!["Data".into(), "Importo".into(), "Descrizione".into()],
                    Vec::new(),
                    count,
                    3,
                )
            }
        };

        if transactions.is_empty() {
            let detail = rejected
                .first()
                .map(|row| format!("riga {}: {}", row.row, row.reason))
                .unwrap_or_else(|| "il file non contiene movimenti leggibili".into());
            let hint = match format {
                Format::Csv => "Controlla la mappatura delle colonne e il separatore.",
                Format::Qif => {
                    "Controlla che ogni record QIF abbia data e importo e sia chiuso con ^."
                }
                Format::Ofx => "Controlla che ogni STMTTRN abbia DTPOSTED e TRNAMT.",
                Format::Camt053 => "Controlla che il file contenga Ntry con Amt e data.",
            };
            return Err(ApiError::Invalid(format!(
                "nessun movimento importabile: {detail}. {hint}"
            )));
        }

        let known = self.store.known_fingerprints()?;
        let (mut rows, duplicate_count) =
            cifra_import::preview(transactions.clone(), &known, batch_id, None);
        let mut category_reasons: HashMap<uuid::Uuid, String> = HashMap::new();
        for row in &mut rows {
            if let Some((category, reason)) =
                self.store.categorise(&row.description, &row.amount)?
            {
                row.candidate_category_id = Some(category);
                category_reasons.insert(row.id, reason);
            }
        }
        let category_names: HashMap<String, String> = self
            .store
            .categories()?
            .into_iter()
            .map(|category| (category.id.to_string(), category.name))
            .collect();
        let rows_dto = rows
            .iter()
            .map(|row| ImportRowDto {
                date: format_date(row.booked_on),
                description: row.description.clone(),
                payee: row.payee.clone(),
                amount: MoneyDto::from(&row.amount),
                category: row
                    .candidate_category_id
                    .and_then(|id| category_names.get(&id.to_string()).cloned())
                    .unwrap_or_else(|| "—".into()),
                category_reason: category_reasons.get(&row.id).cloned(),
                duplicate: row.duplicate,
            })
            .collect::<Vec<_>>();
        let rejected_dto = rejected
            .iter()
            .map(|row| RejectedRowDto {
                row: row.row,
                reason: row.reason.clone(),
                raw: row.raw.clone(),
            })
            .collect::<Vec<_>>();
        let mut income = Money::zero(base);
        let mut expenses = Money::zero(base);
        for transaction in &transactions {
            if transaction.amount.minor() > 0 {
                income = income.checked_add(transaction.amount)?;
            } else {
                expenses = expenses.checked_add(transaction.amount)?;
            }
        }
        let balance = income.checked_add(expenses)?;
        let new_count = rows.iter().filter(|row| !row.duplicate).count();
        let preview = ImportPreviewDto {
            account_id: account.id.to_string(),
            account_name: account.name.clone(),
            file_name: file_name.to_string(),
            format: format.key().into(),
            format_label: format.label_it().into(),
            row_count,
            column_count,
            header,
            sample,
            mapping: ImportMappingDto::from_profile(format, &profile),
            saved_profile,
            rows: rows_dto,
            rejected: rejected_dto,
            totals: ImportTotalsDto {
                income: MoneyDto::from(&income),
                expenses: MoneyDto::from(&expenses),
                balance: MoneyDto::from(&balance),
            },
            duplicate_count,
            new_count,
            rejected_count: rejected.len(),
        };
        Ok(PreparedImport {
            batch_id,
            profile,
            signature,
            rows,
            preview,
        })
    }

    /// Fase 1 e 2: letto il file, restituisce mappatura e anteprima.
    /// Situazione della fatturazione alla data indicata.
    pub fn billing(&self, as_of: NaiveDate) -> Result<BillingDto, ApiError> {
        let summary = engine::billing(&self.store, as_of, self.base)?;
        Ok(BillingDto {
            as_of: format_date(as_of),
            outstanding: MoneyDto::from(&summary.outstanding),
            overdue: MoneyDto::from(&summary.overdue),
            paid: MoneyDto::from(&summary.paid),
            open_count: summary.open_count,
            overdue_count: summary.overdue_count,
            paid_count: summary.paid_count,
            invoices: summary
                .lines
                .iter()
                .map(|line| InvoiceDto {
                    id: line.id.to_string(),
                    number: line.number.clone(),
                    customer: line.customer.clone(),
                    description: line.description.clone(),
                    issued_on: format_date(line.issued_on),
                    due_on: format_date(line.due_on),
                    amount: MoneyDto::from(&line.amount),
                    paid_on: line.paid_on.map(format_date),
                    status: if line.paid_on.is_some() {
                        "paid"
                    } else if line.overdue {
                        "overdue"
                    } else {
                        "open"
                    }
                    .into(),
                    overdue: line.overdue,
                    days_overdue: line.days_overdue,
                })
                .collect(),
        })
    }

    /// Numero progressivo per anno, usato quando l'utente non ne indica uno.
    fn next_invoice_number(&self, issued_on: NaiveDate) -> Result<String, ApiError> {
        let prefix = issued_on.format("%Y").to_string();
        let mut max = 0;
        for invoice in self.store.invoices()? {
            if let Some((year, sequence)) = invoice.number.split_once('-') {
                if year == prefix {
                    if let Ok(value) = sequence.parse::<u32>() {
                        max = max.max(value);
                    }
                }
            }
        }
        Ok(format!("{prefix}-{:04}", max + 1))
    }

    /// Emette una fattura gestionale. Non è un documento fiscale.
    pub fn create_invoice(&mut self, input: &NewInvoiceDto) -> Result<String, ApiError> {
        self.snapshot_command(|api| api.create_invoice_inner(input))
    }

    fn create_invoice_inner(&mut self, input: &NewInvoiceDto) -> Result<String, ApiError> {
        let customer = input.customer.trim();
        if customer.is_empty() {
            return Err(ApiError::Invalid("cliente mancante".into()));
        }
        let description = input.description.trim();
        if description.is_empty() {
            return Err(ApiError::Invalid("descrizione mancante".into()));
        }
        if input.amount_minor <= 0 {
            return Err(ApiError::Invalid("importo non valido".into()));
        }
        let issued_on = parse_date(&input.issued_on)?;
        let due_on = parse_date(&input.due_on)?;
        if due_on < issued_on {
            return Err(ApiError::Invalid(
                "scadenza precedente all'emissione".into(),
            ));
        }
        let category_id = CategoryId(
            uuid::Uuid::parse_str(&input.category_id)
                .map_err(|_| ApiError::Invalid("categoria non valida".into()))?,
        );
        let category = self
            .store
            .category(category_id)?
            .ok_or_else(|| ApiError::NotFound("categoria".into()))?;
        if category.kind != CategoryKind::Income {
            return Err(ApiError::Invalid(
                "la categoria della fattura deve essere un'entrata".into(),
            ));
        }
        let number = if input.number.trim().is_empty() {
            self.next_invoice_number(issued_on)?
        } else {
            input.number.trim().to_string()
        };
        if self
            .store
            .invoices()?
            .iter()
            .any(|invoice| invoice.number.eq_ignore_ascii_case(&number))
        {
            return Err(ApiError::Conflict("numero fattura già usato".into()));
        }
        let customer_id = self.store.ensure_customer(customer)?;
        let invoice = cifra_domain::Invoice::new(
            customer_id,
            number,
            description,
            issued_on,
            due_on,
            Money::from_minor(input.amount_minor, self.base),
            category_id,
        );
        self.store.insert_invoice(&invoice)?;
        Ok(invoice.id.to_string())
    }

    /// Registra l'incasso: crea la scrittura di entrata e chiude la partita.
    /// L'incasso non entra nello stack di undo, come le altre anagrafiche.
    pub fn pay_invoice(&mut self, input: &InvoicePayDto) -> Result<String, ApiError> {
        self.snapshot_command(|api| api.pay_invoice_inner(input))
    }

    fn pay_invoice_inner(&mut self, input: &InvoicePayDto) -> Result<String, ApiError> {
        let id = cifra_domain::InvoiceId(
            uuid::Uuid::parse_str(&input.id)
                .map_err(|_| ApiError::Invalid("fattura non valida".into()))?,
        );
        let invoice = self
            .store
            .invoice(id)?
            .ok_or_else(|| ApiError::NotFound("fattura".into()))?;
        if invoice.is_paid() {
            return Err(ApiError::Conflict("fattura già incassata".into()));
        }
        if invoice.amount.is_zero() {
            return Err(ApiError::Invalid("importo nullo".into()));
        }
        let date = parse_date(&input.date)?;
        let account_id = AccountId(
            uuid::Uuid::parse_str(&input.account_id)
                .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
        );
        let account = self
            .store
            .account(account_id)?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        if !account.kind.is_balance_sheet() {
            return Err(ApiError::Invalid(
                "il conto di incasso deve essere patrimoniale".into(),
            ));
        }
        if account.currency != invoice.amount.currency() {
            return Err(ApiError::Invalid(
                "valuta del conto diversa da quella della fattura".into(),
            ));
        }
        let customer = self
            .store
            .customers()?
            .into_iter()
            .find(|customer| customer.id == invoice.customer_id)
            .map(|customer| customer.name)
            .unwrap_or_default();
        let (income, _) = self.system_account(AccountKind::Income, account.currency)?;
        let mut entry = JournalEntry::transfer(
            date,
            account_id,
            income,
            invoice.amount,
            format!("Incasso fattura {}", invoice.number),
        )?;
        if !customer.is_empty() {
            entry.payee_id = Some(self.store.ensure_payee(&customer)?);
        }
        for posting in &mut entry.postings {
            posting.category_id = Some(invoice.category_id);
        }
        entry.validate()?;
        self.store.insert_entry(&entry)?;
        self.store.mark_invoice_paid(id, date, entry.id)?;
        Ok(id.to_string())
    }

    pub fn preview_import(
        &self,
        account_id: &str,
        file_name: &str,
        content: &str,
        mapping: Option<&ImportMappingDto>,
    ) -> Result<ImportPreviewDto, ApiError> {
        Ok(self
            .prepare_import(account_id, file_name, content, mapping)?
            .preview)
    }

    /// Fase 3: scrive davvero i movimenti in un'unica transazione.
    pub fn commit_import(
        &mut self,
        account_id: &str,
        file_name: &str,
        content: &str,
        mapping: Option<&ImportMappingDto>,
        profile_name: Option<&str>,
    ) -> Result<ImportResultDto, ApiError> {
        self.snapshot_command(|api| {
            api.commit_import_inner(account_id, file_name, content, mapping, profile_name)
        })
    }

    fn commit_import_inner(
        &mut self,
        account_id: &str,
        file_name: &str,
        content: &str,
        mapping: Option<&ImportMappingDto>,
        profile_name: Option<&str>,
    ) -> Result<ImportResultDto, ApiError> {
        let prepared = self.prepare_import(account_id, file_name, content, mapping)?;
        let (bank, _) = {
            let uuid = uuid::Uuid::parse_str(account_id)
                .map_err(|_| ApiError::Invalid("conto non valido".into()))?;
            let account = self
                .store
                .account(AccountId(uuid))?
                .ok_or_else(|| ApiError::NotFound("conto".into()))?;
            (account.id, account.name)
        };
        let mut entries = Vec::new();
        for row in prepared.rows.iter().filter(|row| !row.duplicate) {
            let kind = if row.amount.minor() < 0 {
                CategoryKind::Expense
            } else {
                CategoryKind::Income
            };
            let category = match row.candidate_category_id {
                Some(category) => category,
                None => self.fallback_category(kind)?,
            };
            let payee_id = if row.payee.trim().is_empty() {
                None
            } else {
                Some(self.store.ensure_payee(row.payee.trim())?)
            };
            let (counterpart, _) = self.system_account(
                if kind == CategoryKind::Expense {
                    AccountKind::Expense
                } else {
                    AccountKind::Income
                },
                row.amount.currency(),
            )?;
            let entry_id = cifra_domain::EntryId::new();
            let entry = JournalEntry {
                id: entry_id,
                booked_on: row.booked_on,
                value_on: row.booked_on,
                payee_id,
                memo: row.description.clone(),
                status: cifra_domain::EntryStatus::Cleared,
                source: cifra_domain::EntrySource::Import,
                import_batch_id: Some(prepared.batch_id),
                postings: vec![
                    cifra_domain::Posting::new(entry_id, bank, row.amount).with_category(category),
                    cifra_domain::Posting::new(entry_id, counterpart, row.amount.checked_neg()?)
                        .with_category(category),
                ],
            };
            entry.validate()?;
            entries.push(entry);
        }
        if let Some(signature) = &prepared.signature {
            let name = profile_name
                .filter(|name| !name.trim().is_empty())
                .map(|name| name.trim().to_string())
                .or_else(|| prepared.preview.saved_profile.clone())
                .unwrap_or_else(|| "Profilo estratto conto".into());
            let json = serde_json::to_string(&prepared.profile)
                .map_err(|_| ApiError::Invalid("profilo non serializzabile".into()))?;
            self.store.save_import_profile(
                signature,
                &name,
                &json,
                &chrono::Utc::now().to_rfc3339(),
            )?;
        }
        let batch = cifra_domain::ImportBatch {
            id: prepared.batch_id,
            source_name: file_name.to_string(),
            format: prepared.preview.format.clone(),
            imported_at: chrono::Utc::now().to_rfc3339(),
            row_count: prepared.preview.row_count as u32,
            status: cifra_domain::BatchStatus::Draft,
        };
        self.store
            .commit_import_batch(&batch, &prepared.rows, &entries)?;
        let bundle = bundle_for(self, chrono::Utc::now().date_naive())?;
        Ok(ImportResultDto {
            batch_id: prepared.batch_id.to_string(),
            imported: entries.len(),
            duplicates: prepared.preview.duplicate_count,
            rejected: prepared.preview.rejected_count,
            bundle,
        })
    }

    /// Batch di import persistiti, dal più recente.
    pub fn import_batches(&self) -> Result<Vec<ImportBatchDto>, ApiError> {
        self.store
            .import_batches()?
            .into_iter()
            .map(|batch| {
                let status = match batch.status {
                    cifra_domain::BatchStatus::Draft => "draft",
                    cifra_domain::BatchStatus::Committed => "committed",
                    cifra_domain::BatchStatus::Undone => "undone",
                };
                Ok(ImportBatchDto {
                    id: batch.id.to_string(),
                    source_name: batch.source_name,
                    format: batch.format,
                    imported_at: batch.imported_at,
                    row_count: batch.row_count,
                    status: status.into(),
                    undoable: status == "committed",
                })
            })
            .collect()
    }

    /// Annulla un batch intero. Il registro, i saldi e il change log tornano
    /// allo stato precedente all'import; un secondo tentativo è rifiutato.
    pub fn undo_import(&mut self, batch_id: &str) -> Result<ImportUndoResultDto, ApiError> {
        self.snapshot_command(|api| api.undo_import_inner(batch_id))
    }

    fn undo_import_inner(&mut self, batch_id: &str) -> Result<ImportUndoResultDto, ApiError> {
        let id = uuid::Uuid::parse_str(batch_id)
            .map_err(|_| ApiError::Invalid("batch non valido".into()))?;
        let removed = self
            .store
            .undo_import_batch(id)
            .map_err(|error| match error {
                cifra_store::StoreError::Conflict(message) => ApiError::Conflict(message),
                other => ApiError::Store(other),
            })?;
        let bundle = bundle_for(self, chrono::Utc::now().date_naive())?;
        Ok(ImportUndoResultDto {
            batch_id: id.to_string(),
            removed,
            bundle,
        })
    }

    /// Regole di categorizzazione in ordine di applicazione (priorità, pattern).
    pub fn rules(&self) -> Result<Vec<CategoryRuleDto>, ApiError> {
        let names: HashMap<String, String> = self
            .store
            .categories()?
            .into_iter()
            .map(|category| (category.id.to_string(), category.name))
            .collect();
        Ok(self
            .store
            .rules()?
            .into_iter()
            .map(|rule| CategoryRuleDto {
                id: rule.id.to_string(),
                priority: rule.priority,
                kind: rule_kind_key(rule.kind).into(),
                pattern: rule.pattern.clone(),
                category_id: rule.category_id.to_string(),
                category_name: names
                    .get(&rule.category_id.to_string())
                    .cloned()
                    .unwrap_or_else(|| "—".into()),
                min_minor: rule.min_minor,
                max_minor: rule.max_minor,
                enabled: rule.enabled,
            })
            .collect())
    }

    /// Crea o aggiorna una regola. La logica è deterministica: priorità, poi
    /// tipo e pattern; nessuna euristica nascosta e nessun testo generato.
    pub fn save_rule(&mut self, input: &RuleInputDto) -> Result<Vec<CategoryRuleDto>, ApiError> {
        self.snapshot_command(|api| api.save_rule_inner(input))
    }

    fn save_rule_inner(&mut self, input: &RuleInputDto) -> Result<Vec<CategoryRuleDto>, ApiError> {
        let pattern = input.pattern.trim();
        if pattern.is_empty() {
            return Err(ApiError::Invalid(
                "il pattern della regola non può essere vuoto".into(),
            ));
        }
        if pattern.chars().count() > 120 {
            return Err(ApiError::Invalid(
                "il pattern della regola supera i 120 caratteri".into(),
            ));
        }
        if !(0..=10_000).contains(&input.priority) {
            return Err(ApiError::Invalid(
                "la priorità deve essere compresa tra 0 e 10.000".into(),
            ));
        }
        let kind = parse_rule_kind(&input.kind).ok_or_else(|| {
            ApiError::Invalid("tipo regola non valido: usa contains, starts_with o exact".into())
        })?;
        let category_uuid = uuid::Uuid::parse_str(&input.category_id)
            .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
        let category = self
            .store
            .category(CategoryId(category_uuid))?
            .ok_or_else(|| ApiError::NotFound("categoria".into()))?;
        if !matches!(category.kind, CategoryKind::Expense | CategoryKind::Income) {
            return Err(ApiError::Invalid(
                "scegli una categoria di entrata o di uscita".into(),
            ));
        }
        if let (Some(min), Some(max)) = (input.min_minor, input.max_minor) {
            if min > max {
                return Err(ApiError::Invalid(
                    "l'importo minimo non può superare il massimo".into(),
                ));
            }
        }
        let existing = input
            .id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty());
        let id = match existing {
            Some(text) => {
                let uuid = uuid::Uuid::parse_str(text)
                    .map_err(|_| ApiError::Invalid("regola non valida".into()))?;
                if !self.store.rules()?.iter().any(|rule| rule.id == uuid) {
                    return Err(ApiError::NotFound("regola".into()));
                }
                uuid
            }
            None => uuid::Uuid::now_v7(),
        };
        self.store.save_rule(&CategoryRule {
            id,
            priority: input.priority,
            kind,
            pattern: pattern.to_string(),
            category_id: category.id,
            min_minor: input.min_minor,
            max_minor: input.max_minor,
            enabled: input.enabled,
        })?;
        self.rules()
    }

    pub fn delete_rule(&mut self, id: &str) -> Result<Vec<CategoryRuleDto>, ApiError> {
        self.snapshot_command(|api| api.delete_rule_inner(id))
    }

    fn delete_rule_inner(&mut self, id: &str) -> Result<Vec<CategoryRuleDto>, ApiError> {
        let uuid =
            uuid::Uuid::parse_str(id).map_err(|_| ApiError::Invalid("regola non valida".into()))?;
        self.store.delete_rule(uuid).map_err(|error| match error {
            cifra_store::StoreError::MissingEntity(_) => ApiError::NotFound("regola".into()),
            other => ApiError::Store(other),
        })?;
        self.rules()
    }

    /// Interpreta l'importo scritto nella cella, compreso il calcolo in linea.
    /// Il parser è in `cifra-money`: il front-end non esegue aritmetica.
    pub fn parse_amount(&self, request: &AmountParseRequest) -> Result<MoneyDto, ApiError> {
        let currency = Currency::from_code(&request.currency)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let text = request.text.trim();
        let money = if text.starts_with('=') {
            Money::parse_expression_it(text, currency)?
        } else {
            Money::parse_it(text, currency)?
        };
        Ok(MoneyDto::from(&money))
    }

    /// Filtri salvabili del registro, letti da `app_meta`. Le preferenze non
    /// modificano il ledger e quindi non entrano nella cronologia contabile.
    pub fn saved_ledger_filters(&self) -> Result<Vec<SavedLedgerFilterDto>, ApiError> {
        let Some(raw) = self.store.meta_get(SAVED_LEDGER_FILTERS_KEY)? else {
            return Ok(Vec::new());
        };
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save_ledger_filter(
        &mut self,
        input: &SavedLedgerFilterInput,
    ) -> Result<Vec<SavedLedgerFilterDto>, ApiError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(ApiError::Invalid("il filtro deve avere un nome".into()));
        }
        if name.chars().count() > 80 {
            return Err(ApiError::Invalid(
                "il nome del filtro supera gli 80 caratteri".into(),
            ));
        }
        if !matches!(input.kind.as_str(), "all" | "expense" | "income") {
            return Err(ApiError::Invalid("tipo filtro non valido".into()));
        }
        if !matches!(
            input.status.as_str(),
            "" | "pending" | "cleared" | "reconciled"
        ) {
            return Err(ApiError::Invalid("stato filtro non valido".into()));
        }
        for value in [&input.from, &input.to] {
            if !value.trim().is_empty()
                && NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").is_err()
            {
                return Err(ApiError::Invalid("data filtro non valida".into()));
            }
        }
        if !input.from.trim().is_empty()
            && !input.to.trim().is_empty()
            && input.from.trim() > input.to.trim()
        {
            return Err(ApiError::Invalid(
                "la data iniziale non può superare quella finale".into(),
            ));
        }
        let mut filters = self.saved_ledger_filters()?;
        let id = match input
            .id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        {
            Some(text) => {
                uuid::Uuid::parse_str(text)
                    .map_err(|_| ApiError::Invalid("filtro non valido".into()))?;
                if !filters.iter().any(|filter| filter.id == text) {
                    return Err(ApiError::NotFound("filtro".into()));
                }
                text.to_string()
            }
            None => {
                if filters.len() >= MAX_SAVED_FILTERS {
                    return Err(ApiError::Invalid(format!(
                        "hai raggiunto il limite di {MAX_SAVED_FILTERS} filtri salvati"
                    )));
                }
                uuid::Uuid::now_v7().to_string()
            }
        };
        let next = SavedLedgerFilterDto {
            id: id.clone(),
            name: name.to_string(),
            kind: input.kind.clone(),
            search: input.search.trim().to_string(),
            account: input.account.trim().to_string(),
            category: input.category.trim().to_string(),
            payee: input.payee.trim().to_string(),
            status: input.status.clone(),
            from: input.from.trim().to_string(),
            to: input.to.trim().to_string(),
        };
        if let Some(existing) = filters.iter_mut().find(|filter| filter.id == id) {
            *existing = next;
        } else {
            filters.push(next);
        }
        filters.sort_by_key(|left| left.name.to_lowercase());
        let raw = serde_json::to_string(&filters)
            .map_err(|error| ApiError::Invalid(format!("filtro non serializzabile: {error}")))?;
        self.store.meta_set(SAVED_LEDGER_FILTERS_KEY, &raw)?;
        Ok(filters)
    }

    pub fn delete_ledger_filter(
        &mut self,
        id: &str,
    ) -> Result<Vec<SavedLedgerFilterDto>, ApiError> {
        let mut filters = self.saved_ledger_filters()?;
        let before = filters.len();
        filters.retain(|filter| filter.id != id);
        if filters.len() == before {
            return Err(ApiError::NotFound("filtro".into()));
        }
        let raw = serde_json::to_string(&filters)
            .map_err(|error| ApiError::Invalid(format!("filtro non serializzabile: {error}")))?;
        self.store.meta_set(SAVED_LEDGER_FILTERS_KEY, &raw)?;
        Ok(filters)
    }

    /// Stato di riconciliazione di un conto: saldo iniziale, movimenti del
    /// periodo, spunte e differenza residua rispetto all'estratto conto.
    pub fn reconciliation(
        &self,
        request: &ReconciliationRequest,
    ) -> Result<ReconciliationDto, ApiError> {
        let account_uuid = uuid::Uuid::parse_str(&request.account_id)
            .map_err(|_| ApiError::Invalid("conto non valido".into()))?;
        let account = self
            .store
            .account(AccountId(account_uuid))?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        if !account.kind.is_balance_sheet() {
            return Err(ApiError::Invalid(
                "la riconciliazione si applica a un conto patrimoniale".into(),
            ));
        }
        let start = parse_date(&request.start)?;
        let end = parse_date(&request.end)?;
        let period = Period::new(start, end)?;
        let opening_on = start
            .checked_sub_days(chrono::Days::new(1))
            .unwrap_or(start);
        let opening = self.store.balance(account.id, opening_on)?;
        let book_balance = self.store.balance(account.id, end)?;
        let movements = book_balance.checked_sub(opening)?;
        let details = self.store.postings_detail(Some(period))?;
        let mut rows = Vec::new();
        let mut reconciled = Money::zero(account.currency);
        for detail in details {
            if detail.account_id != account.id || detail.amount.is_zero() {
                continue;
            }
            if detail.status == cifra_domain::EntryStatus::Reconciled {
                reconciled = reconciled.checked_add(detail.amount)?;
            }
            rows.push(ReconciliationRowDto {
                id: detail.entry_id.to_string(),
                posting_id: detail.posting_id.to_string(),
                date: format_date(detail.booked_on),
                payee: detail.payee_name.unwrap_or_default(),
                memo: detail.memo,
                category: detail.category_name.unwrap_or_else(|| "—".into()),
                amount: MoneyDto::from(&detail.amount),
                status: entry_status_key(detail.status).into(),
            });
        }
        let statement = request
            .statement_minor
            .map(|minor| Money::from_minor(minor, account.currency))
            .unwrap_or(book_balance);
        let difference = statement.checked_sub(opening)?.checked_sub(reconciled)?;
        let reconciled_count = rows.iter().filter(|row| row.status == "reconciled").count();
        Ok(ReconciliationDto {
            account_id: account.id.to_string(),
            account_name: account.name.clone(),
            start: format_date(start),
            end: format_date(end),
            opening: MoneyDto::from(&opening),
            movements: MoneyDto::from(&movements),
            book_balance: MoneyDto::from(&book_balance),
            reconciled: MoneyDto::from(&reconciled),
            statement: MoneyDto::from(&statement),
            difference: MoneyDto::from(&difference),
            rows,
            reconciled_count,
        })
    }

    /// Spunta o toglie la spunta a un gruppo di movimenti del conto e periodo.
    /// La verifica dei movimenti avviene prima della transazione: un id di un
    /// altro conto non può essere riconciliato per errore.
    pub fn set_reconciliation(
        &mut self,
        request: &ReconciliationUpdateRequest,
    ) -> Result<ReconciliationDto, ApiError> {
        if request.entry_ids.is_empty() {
            return Err(ApiError::Invalid(
                "seleziona almeno un movimento da riconciliare".into(),
            ));
        }
        let current = self.reconciliation(&ReconciliationRequest {
            account_id: request.account_id.clone(),
            start: request.start.clone(),
            end: request.end.clone(),
            statement_minor: request.statement_minor,
        })?;
        let allowed: std::collections::HashSet<&str> =
            current.rows.iter().map(|row| row.id.as_str()).collect();
        let mut ids = Vec::with_capacity(request.entry_ids.len());
        for text in &request.entry_ids {
            if !allowed.contains(text.as_str()) {
                return Err(ApiError::Invalid(
                    "un movimento selezionato non appartiene a questo conto o periodo".into(),
                ));
            }
            let uuid = uuid::Uuid::parse_str(text)
                .map_err(|_| ApiError::Invalid("movimento non valido".into()))?;
            ids.push(cifra_domain::EntryId(uuid));
        }
        let status = if request.reconciled {
            cifra_domain::EntryStatus::Reconciled
        } else {
            cifra_domain::EntryStatus::Cleared
        };
        let mut unique = Vec::new();
        for id in &ids {
            if !unique.contains(id) {
                unique.push(*id);
            }
        }
        let mut updates = Vec::new();
        for id in &unique {
            if let Some(before) = self.store.entry(*id)? {
                updates.push((before, *id));
            }
        }
        self.store
            .set_entries_status(&ids, status)
            .map_err(|error| match error {
                cifra_store::StoreError::MissingEntity(_) => ApiError::NotFound("movimento".into()),
                other => ApiError::Store(other),
            })?;
        let mut changes = Vec::new();
        for (before, id) in updates {
            if let Some(after) = self.store.entry(id)? {
                if before != after {
                    changes.push((before, after));
                }
            }
        }
        self.record_change(Change::EntryUpdate(changes));
        self.reconciliation(&ReconciliationRequest {
            account_id: request.account_id.clone(),
            start: request.start.clone(),
            end: request.end.clone(),
            statement_minor: request.statement_minor,
        })
    }

    /// Conto tecnico di contropartita («Spese» o «Entrate»), creato al bisogno.
    fn system_account(
        &mut self,
        kind: AccountKind,
        currency: Currency,
    ) -> Result<(AccountId, Option<Account>), ApiError> {
        let base_name = match kind {
            AccountKind::Income => "Entrate",
            _ => "Spese",
        };
        let name = if currency == self.base {
            base_name.to_string()
        } else {
            format!("{base_name} {}", currency.code())
        };
        if let Some(account) = self
            .store
            .accounts_of_kind(kind)?
            .into_iter()
            .find(|account| account.name == name && account.currency == currency)
        {
            return Ok((account.id, None));
        }
        let today = chrono::Utc::now().date_naive();
        let account = Account::new(kind, name, currency, today);
        self.store.insert_account(&account)?;
        Ok((account.id, Some(account)))
    }

    /// Valida le quote di uno split e restituisce la categoria principale con
    /// le coppie categoria/importo. Un movimento semplice produce una sola
    /// quota, così il percorso di scrittura resta unico.
    fn prepare_transaction_splits(
        &self,
        inputs: &[TransactionSplitInput],
        fallback_category: &str,
        amount: Money,
    ) -> Result<(Category, Vec<(CategoryId, Money)>), ApiError> {
        if inputs.is_empty() {
            let uuid = uuid::Uuid::parse_str(fallback_category)
                .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
            let category = self
                .store
                .category(CategoryId(uuid))?
                .ok_or_else(|| ApiError::NotFound("categoria".into()))?;
            return Ok((category.clone(), vec![(category.id, amount)]));
        }
        if inputs.len() < 2 {
            return Err(ApiError::Invalid(
                "uno split richiede almeno due categorie".into(),
            ));
        }
        let mut prepared = Vec::with_capacity(inputs.len());
        let mut total = 0_i64;
        let mut first: Option<Category> = None;
        let mut first_is_income = None;
        for input in inputs {
            let uuid = uuid::Uuid::parse_str(&input.category_id)
                .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
            let category = self
                .store
                .category(CategoryId(uuid))?
                .ok_or_else(|| ApiError::NotFound("categoria".into()))?;
            if input.amount_minor == 0 {
                return Err(ApiError::Invalid(
                    "ogni quota dello split deve avere un importo diverso da zero".into(),
                ));
            }
            if input.amount_minor.signum() != amount.minor().signum() {
                return Err(ApiError::Invalid(
                    "le quote devono avere lo stesso segno del totale".into(),
                ));
            }
            let is_income = category.kind == CategoryKind::Income;
            if amount.is_negative() && is_income {
                return Err(ApiError::Invalid(
                    "un'uscita non può essere divisa su categorie di entrata".into(),
                ));
            }
            if amount.is_positive() && category.kind == CategoryKind::Expense {
                return Err(ApiError::Invalid(
                    "un'entrata non può essere divisa su categorie di uscita".into(),
                ));
            }
            if let Some(expected) = first_is_income {
                if expected != is_income {
                    return Err(ApiError::Invalid(
                        "le quote devono appartenere allo stesso lato del conto economico".into(),
                    ));
                }
            } else {
                first_is_income = Some(is_income);
            }
            total = total
                .checked_add(input.amount_minor)
                .ok_or(MoneyError::Overflow)?;
            if first.is_none() {
                first = Some(category.clone());
            }
            prepared.push((
                category.id,
                Money::from_minor(input.amount_minor, amount.currency()),
            ));
        }
        if total != amount.minor() {
            return Err(ApiError::Invalid(
                "la somma delle quote non coincide con l'importo del movimento".into(),
            ));
        }
        Ok((
            first.ok_or_else(|| ApiError::Invalid("split senza categorie".into()))?,
            prepared,
        ))
    }

    /// Inserisce un movimento: importo negativo = denaro che esce dal conto.
    pub fn add_transaction(&mut self, input: &NewTransaction) -> Result<String, ApiError> {
        let date = parse_date(&input.date)?;
        let account = AccountId(
            uuid::Uuid::parse_str(&input.account_id)
                .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
        );
        let account_row = self
            .store
            .account(account)?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        if !account_row.kind.is_balance_sheet() {
            return Err(ApiError::Invalid(
                "il conto del movimento deve essere patrimoniale".into(),
            ));
        }
        let amount = Money::from_minor(input.amount_minor, account_row.currency);
        if amount.is_zero() {
            return Err(ApiError::Invalid("importo nullo".into()));
        }
        let (_, splits) =
            self.prepare_transaction_splits(&input.splits, &input.category_id, amount)?;
        let category_row = self
            .store
            .category(splits[0].0)?
            .ok_or_else(|| ApiError::NotFound("categoria".into()))?;
        let payee_text = input.payee.trim();
        let payee_before = if payee_text.is_empty() {
            None
        } else {
            self.store.payee_by_name(payee_text)?
        };
        let payee_id = if payee_text.is_empty() {
            None
        } else {
            Some(self.store.ensure_payee(payee_text)?)
        };
        let created_payee = match (payee_before, payee_id) {
            (None, Some(id)) => Some((id, payee_text.to_string())),
            _ => None,
        };
        let counterpart_kind = if category_row.kind == CategoryKind::Income {
            AccountKind::Income
        } else {
            AccountKind::Expense
        };
        let (counterpart, created_account) =
            self.system_account(counterpart_kind, account_row.currency)?;

        let entry_id = cifra_domain::EntryId::new();
        let entry = JournalEntry {
            id: entry_id,
            booked_on: date,
            value_on: date,
            payee_id,
            memo: input.memo.clone(),
            status: cifra_domain::EntryStatus::Cleared,
            source: cifra_domain::EntrySource::Manual,
            import_batch_id: None,
            postings: transaction_postings(entry_id, account, counterpart, amount, &splits, &[])?,
        };
        entry.validate()?;
        self.store.insert_entry(&entry)?;
        let mut changes = Vec::new();
        if let Some(account) = created_account {
            changes.push(Change::AccountInsert(vec![account]));
        }
        if let Some((id, name)) = created_payee {
            changes.push(Change::PayeeInsert(vec![(id, name)]));
        }
        changes.push(Change::EntryInsert(vec![entry]));
        self.record_change(Change::Batch(changes));
        Ok(entry_id.to_string())
    }

    pub fn delete_transaction(&mut self, entry_id: &str) -> Result<(), ApiError> {
        let id = cifra_domain::EntryId(
            uuid::Uuid::parse_str(entry_id)
                .map_err(|_| ApiError::Invalid("scrittura non valida".into()))?,
        );
        let entry = self
            .store
            .entry(id)?
            .ok_or_else(|| ApiError::NotFound("scrittura".into()))?;
        self.store.delete_entry(id)?;
        self.record_change(Change::EntryDelete(vec![entry]));
        Ok(())
    }

    /// Modifica un movimento manuale o diviso. L'entry conserva il proprio
    /// identificativo e quelli dei posting: l'inverso può quindi ricostruire
    /// lo stato senza creare righe fantasma. Le scritture tecniche con più
    /// conti patrimoniali (conversioni) non sono modificabili da qui.
    pub fn update_transaction(&mut self, input: &UpdateTransaction) -> Result<(), ApiError> {
        let id = cifra_domain::EntryId(
            uuid::Uuid::parse_str(&input.id)
                .map_err(|_| ApiError::Invalid("scrittura non valida".into()))?,
        );
        let before = self
            .store
            .entry(id)?
            .ok_or_else(|| ApiError::NotFound("scrittura".into()))?;
        let balance_sheet_postings = before
            .postings
            .iter()
            .filter(|posting| {
                self.store
                    .account(posting.account_id)
                    .ok()
                    .flatten()
                    .is_some_and(|account| account.kind.is_balance_sheet())
            })
            .count();
        if balance_sheet_postings != 1 {
            return Err(ApiError::Invalid(
                "una conversione multi-valuta non si modifica dal registro".into(),
            ));
        }
        let date = parse_date(&input.date)?;
        let account_id = AccountId(
            uuid::Uuid::parse_str(&input.account_id)
                .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
        );
        let account = self
            .store
            .account(account_id)?
            .ok_or_else(|| ApiError::NotFound("conto".into()))?;
        if !account.kind.is_balance_sheet() {
            return Err(ApiError::Invalid(
                "il conto del movimento deve essere patrimoniale".into(),
            ));
        }
        let amount = Money::from_minor(input.amount_minor, account.currency);
        if amount.is_zero() {
            return Err(ApiError::Invalid("importo nullo".into()));
        }
        let (category_row, splits) =
            self.prepare_transaction_splits(&input.splits, &input.category_id, amount)?;
        let payee_text = input.payee.trim();
        let payee_before = if payee_text.is_empty() {
            None
        } else {
            self.store.payee_by_name(payee_text)?
        };
        let payee_id = if payee_text.is_empty() {
            None
        } else {
            Some(self.store.ensure_payee(payee_text)?)
        };
        let created_payee = match (payee_before, payee_id) {
            (None, Some(new_id)) => Some((new_id, payee_text.to_string())),
            _ => None,
        };
        let counterpart_kind = if category_row.kind == CategoryKind::Income {
            AccountKind::Income
        } else {
            AccountKind::Expense
        };
        let (counterpart, created_account) =
            self.system_account(counterpart_kind, account.currency)?;
        let mut after = before.clone();
        after.booked_on = date;
        after.value_on = date;
        after.payee_id = payee_id;
        after.memo = input.memo.clone();
        let posting_ids: Vec<cifra_domain::PostingId> =
            before.postings.iter().map(|posting| posting.id).collect();
        after.postings =
            transaction_postings(id, account_id, counterpart, amount, &splits, &posting_ids)?;
        after.validate()?;
        self.store.update_entry(&after)?;
        let mut changes = Vec::new();
        if let Some(account) = created_account {
            changes.push(Change::AccountInsert(vec![account]));
        }
        if let Some((payee_id, name)) = created_payee {
            changes.push(Change::PayeeInsert(vec![(payee_id, name)]));
        }
        changes.push(Change::EntryUpdate(vec![(before, after)]));
        self.record_change(Change::Batch(changes));
        Ok(())
    }

    /// Annulla l'ultimo passo della storia. Una storia vuota non è un errore:
    /// restituisce `false` senza modificare né l'archivio né il redo.
    pub fn undo(&mut self) -> Result<bool, ApiError> {
        let Some(change) = self.undo.pop() else {
            return Ok(false);
        };
        let guard = self.store.image()?;
        if let Err(error) = self.apply_change(&change, true) {
            self.store.load_image(&guard)?;
            self.sync_base_from_store();
            self.undo.push(change);
            return Err(error);
        }
        self.redo.push(change);
        Ok(true)
    }

    /// Ripete il passo annullato, ricreando le entità con gli stessi ID e gli
    /// stessi riferimenti. Una storia di redo vuota restituisce `false`.
    pub fn redo(&mut self) -> Result<bool, ApiError> {
        let Some(change) = self.redo.pop() else {
            return Ok(false);
        };
        let guard = self.store.image()?;
        if let Err(error) = self.apply_change(&change, false) {
            self.store.load_image(&guard)?;
            self.sync_base_from_store();
            self.redo.push(change);
            return Err(error);
        }
        self.undo.push(change);
        Ok(true)
    }

    pub fn export_ledger_csv(&self, period: Period) -> Result<Vec<u8>, ApiError> {
        let lines = engine::ledger_lines(&self.store, period)?;
        let mut table = Table::new(&[
            "Data",
            "Conto",
            "Categoria",
            "Beneficiario",
            "Nota",
            "Importo",
        ])
        .right(&[5]);
        for line in lines {
            table.push(&[
                &cifra_store::Store::format_date_it(line.date),
                &line.account,
                &line.category,
                &line.payee,
                &line.memo,
                &line.amount.format_it(),
            ]);
        }
        Ok(cifra_report::to_csv(&table)?)
    }

    pub fn export_overview_pdf(&self, period: Period) -> Result<Vec<u8>, ApiError> {
        let overview = self.overview(period)?;
        let mut table = Table::new(&["Categoria", "Totale", "Quota"]).right(&[1, 2]);
        for category in &overview.statement.expenses {
            table.push(&[&category.name, &category.total.text, ""]);
        }
        let report = Report::new("Cifra — Riepilogo del periodo")
            .section(
                Section::new(format!("Panoramica · {}", overview.period_label)).paragraph(format!(
                    "Patrimonio netto: {}. Entrate: {}. Uscite: {}. Risparmio: {} ({}).",
                    overview.net_worth.net.text,
                    overview.statement.total_income.text,
                    overview.statement.total_expenses.text,
                    overview.statement.net.text,
                    overview.statement.savings_rate
                )),
            )
            .section(
                Section::new("Uscite per categoria")
                    .table(table)
                    .note(cifra_report::TAX_DISCLAIMER),
            );
        Ok(cifra_report::render_pdf(&report)?)
    }

    /// Report gestionale in PDF o XLSX per mese, trimestre o anno.
    pub fn export_report(&self, request: &ReportExportRequest) -> Result<ExportFileDto, ApiError> {
        let period = parse_report_period(&request.period)?;
        let report = self.report(period)?;
        let document = report_document(&report);
        let format = request.format.trim().to_ascii_lowercase();
        let bytes = match format.as_str() {
            "pdf" => cifra_report::render_pdf(&document)?,
            "xlsx" => cifra_report::render_xlsx(&document)?,
            other => {
                return Err(ApiError::Invalid(format!(
                    "formato report non supportato: {other}"
                )))
            }
        };
        let file_name = format!(
            "cifra-report-{}-{}.{format}",
            period.start.format("%Y-%m-%d"),
            period.end.format("%Y-%m-%d")
        );
        Ok(ExportFileDto {
            file_name,
            content_base64: base64_encode(&bytes),
            size: bytes.len() as u64,
        })
    }
}

fn parse_report_period(text: &str) -> Result<Period, ApiError> {
    let value = text.trim();
    let upper = value.to_ascii_uppercase();
    if let Some((year, quarter)) = upper.split_once("-Q") {
        let year = year
            .parse::<i32>()
            .map_err(|_| ApiError::Invalid(format!("anno report non valido: {text}")))?;
        let quarter = quarter
            .parse::<u32>()
            .map_err(|_| ApiError::Invalid(format!("trimestre report non valido: {text}")))?;
        return Period::quarter(year, quarter)
            .map_err(|_| ApiError::Invalid(format!("trimestre report non valido: {text}")));
    }
    if let Some((year, month)) = value.split_once('-') {
        let year = year
            .parse::<i32>()
            .map_err(|_| ApiError::Invalid(format!("anno report non valido: {text}")))?;
        let month = month
            .parse::<u32>()
            .map_err(|_| ApiError::Invalid(format!("mese report non valido: {text}")))?;
        return Period::month(year, month)
            .map_err(|_| ApiError::Invalid(format!("mese report non valido: {text}")));
    }
    let year = value
        .parse::<i32>()
        .map_err(|_| ApiError::Invalid(format!("periodo report non valido: {text}")))?;
    Period::year(year).map_err(|_| ApiError::Invalid(format!("anno report non valido: {text}")))
}

fn report_document(report: &ReportDto) -> cifra_report::Report {
    let mut categories =
        cifra_report::Table::new(&["Categoria", "Tipo", "Periodo", "Precedente", "Variazione"])
            .right(&[2, 3, 4]);
    for row in &report.comparison.categories {
        let kind = if row.kind == "income" {
            "Entrate"
        } else {
            "Uscite"
        };
        categories.push(&[
            &row.name,
            kind,
            &row.current.text,
            &row.previous.text,
            &row.delta.text,
        ]);
    }
    let mut payees =
        cifra_report::Table::new(&["Beneficiario", "Tipo", "Importo", "Quota", "Movimenti"])
            .right(&[2, 3, 4]);
    for row in &report.payees {
        let kind = if row.kind == "income" {
            "Entrate"
        } else {
            "Uscite"
        };
        payees.push(&[
            row.name.as_deref().unwrap_or("Senza beneficiario"),
            kind,
            &row.total.text,
            &row.share,
            &row.count.to_string(),
        ]);
    }
    let mut accounts =
        cifra_report::Table::new(&["Conto", "Entrate", "Uscite", "Saldo", "Movimenti"])
            .right(&[1, 2, 3, 4]);
    for row in &report.accounts {
        accounts.push(&[
            row.name.as_deref().unwrap_or("Senza conto"),
            &row.income.text,
            &row.expenses.text,
            &row.net.text,
            &row.count.to_string(),
        ]);
    }
    cifra_report::Report::new(format!("Cifra — Report · {}", report.period_label))
        .section(
            cifra_report::Section::new("Riepilogo")
                .paragraph(format!(
                    "Dal {} al {}. Entrate: {}. Uscite: {}. Saldo: {}. Risparmio: {}.",
                    report.start,
                    report.end,
                    report.statement.total_income.text,
                    report.statement.total_expenses.text,
                    report.statement.net.text,
                    report.statement.savings_rate
                ))
                .paragraph(format!(
                    "Confronto con {}: entrate {}, uscite {}.",
                    report.comparison.label,
                    report.comparison.income_delta.text,
                    report.comparison.expenses_delta.text
                )),
        )
        .section(
            cifra_report::Section::new("Categorie")
                .table(categories)
                .note("Report gestionale: importi al lordo di imposte e commissioni, non è un documento fiscale."),
        )
        .section(cifra_report::Section::new("Beneficiari").table(payees))
        .section(cifra_report::Section::new("Conti").table(accounts))
}

/// Riempie lo store con dati dimostrativi coerenti (usato dal comando `demo`
/// e dal file statico per l'anteprima web).
fn position_kind_label(position: &Position) -> String {
    security_kind_label(position.kind).to_string()
}

fn security_kind_label(kind: SecurityKind) -> &'static str {
    match kind {
        SecurityKind::Stock => "Azioni",
        SecurityKind::Etf => "ETF",
        SecurityKind::Bond => "Obbligazioni",
        SecurityKind::Fund => "Fondi",
        SecurityKind::Crypto => "Cripto",
        SecurityKind::Other => "Altro",
    }
}

fn security_dto(security: &Security) -> SecurityDto {
    SecurityDto {
        id: security.id.to_string(),
        name: security.name.clone(),
        ticker: security.ticker.clone(),
        isin: security.isin.clone(),
        kind: security_kind_label(security.kind).to_lowercase(),
        kind_label: security_kind_label(security.kind).to_string(),
        currency: security.currency.code().to_string(),
    }
}

fn loan_dto(loan: &Loan, as_of: NaiveDate) -> Result<LoanDto, ApiError> {
    let plan = cifra_plan::amortize(loan.principal, loan.annual_rate, loan.months, loan.start_on)?;
    let paid = plan.rows.iter().filter(|row| row.due_on <= as_of).count() as u32;
    // Residuo dopo l'ultima rata già pagata (non quello dell'ultima rata in assoluto).
    let remaining = plan
        .rows
        .iter()
        .rev()
        .find(|row| row.due_on <= as_of)
        .map(|row| row.balance)
        .unwrap_or(loan.principal);
    Ok(LoanDto {
        id: loan.id.to_string(),
        name: loan.name.clone(),
        kind_label: loan.kind.label_it().to_string(),
        principal: MoneyDto::from(&loan.principal),
        rate: percent(loan.annual_rate),
        months: loan.months,
        payment: MoneyDto::from(&plan.payment),
        total_interest: MoneyDto::from(&plan.total_interest),
        first_installments: plan
            .rows
            .iter()
            .take(6)
            .map(|row| InstallmentDto {
                index: row.index,
                due_on: format_date(row.due_on),
                payment: MoneyDto::from(&row.payment),
                interest: MoneyDto::from(&row.interest),
                principal: MoneyDto::from(&row.principal),
                balance: MoneyDto::from(&row.balance),
            })
            .collect(),
        remaining_balance: MoneyDto::from(&remaining),
        paid_installments: paid,
    })
}

fn passive_income_dto(api: &Api, period: Period) -> Result<PassiveIncomeDto, ApiError> {
    let passive = engine::passive_income(&api.store, period, api.base)?;
    let calendar_start = first_of_month(period.end)?
        .checked_sub_months(Months::new(11))
        .unwrap_or(period.end);
    let future_end = period
        .end
        .checked_add_months(Months::new(12))
        .unwrap_or(period.end);
    let events = api.store.income_events(calendar_start, future_end, None)?;
    let securities = api.store.securities()?;
    let security_names = securities
        .iter()
        .map(|security| (security.id, security.name.clone()))
        .collect::<HashMap<_, _>>();
    let categories = api.store.categories()?;
    let category_names = categories
        .iter()
        .map(|category| (category.id, category.name.clone()))
        .collect::<HashMap<_, _>>();
    let linked_entries = events
        .iter()
        .filter_map(|event| event.entry_id)
        .collect::<BTreeSet<_>>();
    let mut missing_fx = BTreeSet::new();
    let mut calendar = Vec::new();
    for event in &events {
        let name = event
            .security_id
            .and_then(|id| security_names.get(&id).cloned())
            .unwrap_or_else(|| {
                if event.memo.trim().is_empty() {
                    "Provento".into()
                } else {
                    event.memo.clone()
                }
            });
        let (kind, kind_label) = match event.kind {
            IncomeEventKind::Dividend => ("dividend", "Dividendo"),
            IncomeEventKind::Coupon => ("coupon", "Cedola"),
            IncomeEventKind::Rent => ("rent", "Affitto"),
            IncomeEventKind::Other => ("other", "Altro provento"),
        };
        calendar.push(IncomeCalendarItemDto {
            date: event.paid_on.to_string(),
            label: name,
            kind: kind.into(),
            kind_label: kind_label.into(),
            gross: MoneyDto::from(&event.gross),
            scheduled: event.paid_on > period.end,
            security_id: event.security_id.map(|id| id.to_string()),
        });
    }
    // Proventi da affitti/interessi registrati nel libro ma non collegati a uno
    // strumento: entrano nel calendario una sola volta, senza duplicare le
    // cedole e i dividendi già salvati come `income_event`.
    let range = Period::new(calendar_start, future_end)?;
    for entry in api.store.entries(&cifra_store::EntryFilter {
        period: Some(range),
        ..Default::default()
    })? {
        if linked_entries.contains(&entry.id) {
            continue;
        }
        for posting in &entry.postings {
            let Some(category_id) = posting.category_id else {
                continue;
            };
            let Some(name) = category_names.get(&category_id) else {
                continue;
            };
            if !engine::is_passive_income_label(name) || posting.amount.minor() >= 0 {
                continue;
            }
            calendar.push(IncomeCalendarItemDto {
                date: entry.booked_on.to_string(),
                label: name.clone(),
                kind: "other".into(),
                kind_label: "Altro provento".into(),
                gross: MoneyDto::from(&posting.amount.checked_neg()?),
                scheduled: entry.booked_on > period.end,
                security_id: None,
            });
        }
    }
    calendar.sort_by(|left, right| {
        left.date
            .cmp(&right.date)
            .then(left.label.cmp(&right.label))
    });

    let portfolio = invest_portfolio::portfolio(&api.store, period.end, api.base)?;
    let mut instruments = Vec::new();
    for position in &portfolio.positions {
        let annual = events
            .iter()
            .filter(|event| event.security_id == Some(position.security_id))
            .filter(|event| event.paid_on >= calendar_start && event.paid_on <= period.end)
            .filter_map(|event| {
                match money_to_base(&api.store, event.gross, api.base, event.paid_on) {
                    Ok(Some(amount)) => Some(Ok(amount)),
                    Ok(None) => {
                        missing_fx.insert(format!(
                            "{} · {}",
                            security_names
                                .get(&position.security_id)
                                .cloned()
                                .unwrap_or_else(|| position.name.clone()),
                            format_date(event.paid_on)
                        ));
                        None
                    }
                    Err(error) => Some(Err(error)),
                }
            })
            .collect::<Result<Vec<_>, ApiError>>()?
            .into_iter()
            .try_fold(Money::zero(api.base), |total, amount| {
                total.checked_add(amount).map_err(ApiError::from)
            })?;
        let event_count = events
            .iter()
            .filter(|event| event.security_id == Some(position.security_id))
            .filter(|event| event.paid_on >= calendar_start && event.paid_on <= period.end)
            .count() as u32;
        let yield_on_cost_value = (annual.is_positive() && position.cost.is_positive())
            .then(|| yield_on_cost(annual, position.cost).ok().map(percent))
            .flatten();
        let current_yield =
            (annual.is_positive() && position.market_value.is_positive()).then(|| {
                percent(
                    Decimal::from(annual.minor()) / Decimal::from(position.market_value.minor()),
                )
            });
        instruments.push(InstrumentIncomeDto {
            security_id: position.security_id.to_string(),
            name: position.name.clone(),
            kind_label: security_kind_label(position.kind).into(),
            trailing_income: MoneyDto::from(&annual),
            cost: MoneyDto::from(&position.cost),
            market_value: MoneyDto::from(&position.market_value),
            yield_on_cost: yield_on_cost_value,
            current_yield,
            event_count,
        });
    }
    let scheduled = events
        .iter()
        .filter(|event| event.paid_on > period.end && event.paid_on <= future_end)
        .filter_map(
            |event| match money_to_base(&api.store, event.gross, api.base, event.paid_on) {
                Ok(Some(amount)) => Some(Ok(amount)),
                Ok(None) => {
                    missing_fx.insert(format!(
                        "{} · {}",
                        security_names
                            .get(
                                &event
                                    .security_id
                                    .unwrap_or_else(|| SecurityId::from_uuid(uuid::Uuid::nil()))
                            )
                            .cloned()
                            .unwrap_or_else(|| "Provento".into()),
                        format_date(event.paid_on)
                    ));
                    None
                }
                Err(error) => Some(Err(error)),
            },
        )
        .collect::<Result<Vec<_>, ApiError>>()?
        .into_iter()
        .try_fold(Money::zero(api.base), |total, amount| {
            total.checked_add(amount).map_err(ApiError::from)
        })?;
    let (forecast, basis) = if scheduled.minor() > passive.trailing.minor() {
        (scheduled, "scheduled".to_string())
    } else {
        (passive.trailing, "history".to_string())
    };
    let portfolio_yield = (passive.trailing.is_positive() && portfolio.total_cost.is_positive())
        .then(|| {
            yield_on_cost(passive.trailing, portfolio.total_cost)
                .ok()
                .map(percent)
        })
        .flatten();
    let portfolio_current = (passive.trailing.is_positive() && portfolio.total_value.is_positive())
        .then(|| {
            percent(
                Decimal::from(passive.trailing.minor())
                    / Decimal::from(portfolio.total_value.minor()),
            )
        });
    Ok(PassiveIncomeDto {
        trailing: MoneyDto::from(&passive.trailing),
        monthly_average: MoneyDto::from(&passive.monthly_average),
        forecast_12m: MoneyDto::from(&forecast),
        forecast_basis: basis,
        yield_on_cost: portfolio_yield,
        current_yield: portfolio_current,
        instruments,
        calendar,
        missing_fx: missing_fx.into_iter().collect(),
    })
}

fn money_to_base(
    store: &Store,
    amount: Money,
    base: Currency,
    on: NaiveDate,
) -> Result<Option<Money>, ApiError> {
    if amount.currency() == base {
        return Ok(Some(amount));
    }
    let Some(rate) = store.fx_at(amount.currency(), base, on)? else {
        return Ok(None);
    };
    Ok(Some(cifra_domain::convert(
        amount,
        rate,
        base,
        RoundingPolicy::HalfEven,
    )?))
}

fn weighted_money(value: Money, weight: Decimal) -> Result<Money, ApiError> {
    let minor = (Decimal::from(value.minor()) * weight)
        .round()
        .to_i64()
        .ok_or_else(|| ApiError::Invalid("quota di allocazione fuori intervallo".into()))?;
    Ok(Money::from_minor(minor, value.currency()))
}

fn allocation_slices(
    values: Vec<(String, Money)>,
    total: Money,
) -> Result<Vec<AllocationSliceDto>, ApiError> {
    if values.is_empty() || total.minor() <= 0 {
        return Ok(Vec::new());
    }
    let rows = investment_allocation(&values)
        .map_err(|error| ApiError::Invalid(format!("allocazione: {error}")))?;
    Ok(rows
        .into_iter()
        .map(|row| AllocationSliceDto {
            label: row.label,
            value: MoneyDto::from(&row.value),
            weight: percent(row.weight),
        })
        .collect())
}

fn position_dto(position: &Position) -> PositionDto {
    PositionDto {
        security_id: position.security_id.to_string(),
        name: position.name.clone(),
        kind: position_kind_label(position).to_lowercase(),
        quantity: format_decimal(position.quantity),
        average_cost: format_decimal(position.average_cost),
        price: format_decimal(position.price),
        market_value: MoneyDto::from(&position.market_value),
        unrealized_gain: MoneyDto::from(&position.unrealized_gain),
        weight: percent(position.weight),
        priced: position.priced,
    }
}

fn insight_dto(insight: &engine::Insight) -> InsightDto {
    InsightDto {
        id: insight.id.clone(),
        kind: match insight.kind {
            engine::InsightKind::Subscription => "subscription",
            engine::InsightKind::Anomaly => "anomaly",
            engine::InsightKind::Concentration => "concentration",
        }
        .into(),
        title: insight.title.clone(),
        detail: insight.detail.clone(),
        because: insight.because.clone(),
        amount: MoneyDto::from(&insight.amount),
    }
}

fn net_worth_dto(net: &engine::NetWorth) -> NetWorthDto {
    NetWorthDto {
        as_of: format_date(net.as_of),
        liquid: MoneyDto::from(&net.liquid),
        invested: MoneyDto::from(&net.invested),
        other_assets: MoneyDto::from(&net.other_assets),
        assets: MoneyDto::from(&net.assets),
        liabilities: MoneyDto::from(&net.liabilities),
        net: MoneyDto::from(&net.net),
    }
}

fn asset_dto(valuation: &cifra_domain::AssetValuation) -> AssetDto {
    AssetDto {
        label: valuation.label.clone(),
        kind: format!("{:?}", valuation.kind).to_lowercase(),
        kind_label: valuation.kind.label_it().to_string(),
        value: MoneyDto::from(&valuation.value),
        valued_on: format_date(valuation.valued_on),
        source: valuation.source.clone(),
    }
}

/// Esprime un importo storico in euro di oggi: `nominale × CPI_oggi / CPI_data`.
fn real_money(nominal: Money, cpi_today: Decimal, cpi_point: Decimal) -> Result<Money, ApiError> {
    let value = real_value(Decimal::from(nominal.minor()), cpi_today, cpi_point);
    let minor = value
        .round()
        .to_i64()
        .ok_or_else(|| ApiError::Invalid("valore reale fuori intervallo".into()))?;
    Ok(Money::from_minor(minor, nominal.currency()))
}

fn flow_dto(flow: &engine::MonthlyFlow) -> MonthlyFlowDto {
    MonthlyFlowDto {
        month: format_date(flow.month),
        label: month_label(flow.month),
        income: MoneyDto::from(&flow.income),
        expenses: MoneyDto::from(&flow.expenses),
        net: MoneyDto::from(&flow.net),
    }
}

fn kind_key(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Asset => "asset",
        AccountKind::Liability => "liability",
        AccountKind::Income => "income",
        AccountKind::Expense => "expense",
        AccountKind::Equity => "equity",
        AccountKind::SecurityHolding => "security",
    }
}

fn entry_status_key(status: EntryStatus) -> &'static str {
    match status {
        EntryStatus::Pending => "pending",
        EntryStatus::Cleared => "cleared",
        EntryStatus::Reconciled => "reconciled",
    }
}

fn rule_kind_key(kind: RuleKind) -> &'static str {
    match kind {
        RuleKind::Contains => "contains",
        RuleKind::StartsWith => "starts_with",
        RuleKind::Exact => "exact",
    }
}

fn parse_rule_kind(text: &str) -> Option<RuleKind> {
    match text.trim().to_lowercase().as_str() {
        "contains" => Some(RuleKind::Contains),
        "starts_with" | "starts-with" => Some(RuleKind::StartsWith),
        "exact" => Some(RuleKind::Exact),
        _ => None,
    }
}

fn kind_label(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Asset => "Attività",
        AccountKind::Liability => "Passività",
        AccountKind::Income => "Entrata",
        AccountKind::Expense => "Uscita",
        AccountKind::Equity => "Patrimonio",
        AccountKind::SecurityHolding => "Titoli",
    }
}

fn cadence_key(cadence: Cadence) -> &'static str {
    match cadence {
        Cadence::Weekly => "weekly",
        Cadence::Monthly => "monthly",
        Cadence::Quarterly => "quarterly",
        Cadence::Yearly => "yearly",
    }
}

/// Percentuale italiana con un decimale («18,4%»).
pub fn percent(value: Decimal) -> String {
    format!("{:.1}", value * Decimal::from(100)).replace('.', ",") + "%"
}

/// Decimali senza zeri superflui, virgola italiana.
fn format_decimal(value: Decimal) -> String {
    let rounded = value.round_dp(4).normalize();
    rounded.to_string().replace('.', ",")
}

/// Data italiana `gg/mm/aaaa`.
pub fn format_date(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

fn parse_date(text: &str) -> Result<NaiveDate, ApiError> {
    NaiveDate::parse_from_str(text.trim(), "%d/%m/%Y")
        .or_else(|_| NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d"))
        .map_err(|_| ApiError::Invalid(format!("data non valida: {text}")))
}

fn parse_decimal_text(text: &str, label: &str) -> Result<Decimal, ApiError> {
    let normalized = text.trim().replace(' ', "").replace(',', ".");
    if normalized.is_empty() {
        return Err(ApiError::Invalid(format!("{label} mancante")));
    }
    Decimal::from_str(&normalized)
        .map_err(|_| ApiError::Invalid(format!("{label} non valido: {text}")))
}

fn parse_quantity(text: Option<&str>, label: &str) -> Result<Decimal, ApiError> {
    let value = parse_decimal_text(text.unwrap_or_default(), label)?;
    if value <= Decimal::ZERO {
        return Err(ApiError::Invalid(format!("{label} deve essere positiva")));
    }
    Ok(value)
}

fn parse_non_negative(text: Option<&str>, label: &str) -> Result<Decimal, ApiError> {
    let value = parse_decimal_text(text.unwrap_or_default(), label)?;
    if value < Decimal::ZERO {
        return Err(ApiError::Invalid(format!(
            "{label} non può essere negativo"
        )));
    }
    Ok(value)
}

fn parse_fees(minor: Option<i64>) -> Result<i64, ApiError> {
    let fees = minor.unwrap_or(0);
    if fees < 0 {
        return Err(ApiError::Invalid(
            "le commissioni non possono essere negative".into(),
        ));
    }
    Ok(fees)
}

fn parse_positive_amount(minor: Option<i64>, label: &str) -> Result<i64, ApiError> {
    let amount = minor.unwrap_or(0);
    if amount <= 0 {
        return Err(ApiError::Invalid(format!("{label} deve essere positivo")));
    }
    Ok(amount)
}

fn parse_cost_method(text: Option<&str>) -> Result<CostMethod, ApiError> {
    match text.unwrap_or("fifo").trim().to_lowercase().as_str() {
        "" | "fifo" => Ok(CostMethod::Fifo),
        "lifo" => Ok(CostMethod::Lifo),
        "average" | "media" => Ok(CostMethod::Average),
        "specific" | "specifico" => Err(ApiError::Invalid(
            "il lotto specifico richiede la scelta esplicita del lotto".into(),
        )),
        other => Err(ApiError::Invalid(format!(
            "metodo di scarico sconosciuto: {other}"
        ))),
    }
}

fn parse_split_ratio(text: Option<&str>) -> Result<Decimal, ApiError> {
    let text = text.unwrap_or_default().trim();
    if text.is_empty() {
        return Err(ApiError::Invalid("rapporto di split mancante".into()));
    }
    let (numerator, denominator) = match text.split_once(':') {
        Some((left, right)) => (left, right),
        None => (text, "1"),
    };
    let numerator = parse_decimal_text(numerator, "numeratore split")?;
    let denominator = parse_decimal_text(denominator, "denominatore split")?;
    if numerator <= Decimal::ZERO || denominator <= Decimal::ZERO {
        return Err(ApiError::Invalid(
            "il rapporto di split deve essere positivo".into(),
        ));
    }
    Ok(numerator / denominator)
}

fn memo_or(memo: &str, fallback: &str) -> String {
    let memo = memo.trim();
    if memo.is_empty() {
        fallback.to_string()
    } else {
        memo.to_string()
    }
}

fn parse_rate(text: &str) -> Result<Decimal, ApiError> {
    let normalized = text.trim().replace(' ', "").replace(',', ".");
    if normalized.is_empty() {
        return Err(ApiError::Invalid("tasso mancante".into()));
    }
    let rate = Decimal::from_str(&normalized)
        .map_err(|_| ApiError::Invalid(format!("tasso non valido: {text}")))?;
    if rate <= Decimal::ZERO {
        return Err(ApiError::Invalid(
            "il tasso deve essere maggiore di zero".into(),
        ));
    }
    if rate.scale() > 12 {
        return Err(ApiError::Invalid(
            "il tasso ha troppi decimali: massimo 12".into(),
        ));
    }
    Ok(rate)
}

fn first_of_month(date: NaiveDate) -> Result<NaiveDate, ApiError> {
    NaiveDate::from_ymd_opt(date.year(), date.month(), 1)
        .ok_or_else(|| ApiError::Invalid("data".into()))
}

fn month_label(date: NaiveDate) -> String {
    const MONTHS: [&str; 12] = [
        "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
    ];
    format!("{} {}", MONTHS[(date.month() - 1) as usize], date.year())
}

/// Periodo già calcolato per l'anteprima.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PeriodBundle {
    pub label: String,
    pub start: String,
    pub end: String,
    pub overview: OverviewDto,
    pub ledger: Vec<LedgerRowDto>,
    pub analysis: AnalysisDto,
    pub report: ReportDto,
    pub performance: PortfolioPeriodDto,
}

/// Busta completa per l'anteprima statica (nessun calcolo in TypeScript).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DemoBundle {
    pub state: AppStateDto,
    pub insight_settings: InsightSettingsDto,
    pub periods: Vec<PeriodBundle>,
    pub portfolio: PortfolioDto,
    pub wealth: WealthDto,
    pub planning: PlanningDto,
    pub billing: BillingDto,
    pub accounts: Vec<AccountDto>,
    pub categories: Vec<CategoryDto>,
    pub generated_on: String,
}

/// Costruisce la busta demo: unica fonte di verità per l'anteprima web.
pub fn demo_bundle(as_of: NaiveDate) -> Result<DemoBundle, ApiError> {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([7_u8; 32]))?;
    seed_demo(&mut store)?;
    bundle_for(&Api::new(store, Currency::EUR), as_of)
}

/// Serializza lo stato dell'archivio aperto per l'interfaccia desktop.
pub fn bundle_for(api: &Api, as_of: NaiveDate) -> Result<DemoBundle, ApiError> {
    let mut categories = Vec::new();
    for category in api.store.categories()? {
        categories.push(CategoryDto {
            id: category.id.to_string(),
            name: category.name.clone(),
            kind: match category.kind {
                CategoryKind::Income => "income",
                CategoryKind::Expense => "expense",
                CategoryKind::Transfer => "transfer",
                CategoryKind::Other => "other",
            }
            .into(),
            essential: category.essential,
            total: MoneyDto::zero(api.base),
        });
    }
    let periods = [
        Period::month(2026, 11)?,
        Period::month(2026, 10)?,
        Period::month(2026, 9)?,
        Period::new(
            NaiveDate::from_ymd_opt(2025, 12, 1).ok_or_else(|| ApiError::Invalid("data".into()))?,
            as_of,
        )?,
    ];
    let mut bundles = Vec::new();
    for period in periods {
        bundles.push(PeriodBundle {
            label: if period.days() > 31 {
                "Ultimi 12 mesi".to_string()
            } else {
                period.label_it()
            },
            start: format_date(period.start),
            end: format_date(period.end),
            overview: api.overview(period)?,
            // Il Registro virtualizzato deve ricevere tutte le righe: il limite
            // a 200 era un residuo della prima shell e rendeva impossibile il
            // requisito M1-06 (100.000 righe).
            ledger: api.ledger(period, None, usize::MAX)?,
            analysis: api.analysis(period)?,
            report: api.report(period)?,
            performance: api.portfolio_period(period)?,
        });
    }
    Ok(DemoBundle {
        state: api.app_state()?,
        insight_settings: api.insight_settings()?,
        periods: bundles,
        portfolio: api.portfolio(as_of)?,
        wealth: api.wealth(as_of)?,
        planning: api.planning(as_of)?,
        billing: api.billing(as_of)?,
        accounts: api.accounts(as_of)?,
        categories,
        generated_on: format_date(as_of),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([9_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    #[test]
    fn billing_invoice_creation_and_payment_are_end_to_end() {
        let mut api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let before = api.billing(as_of).unwrap();
        assert_eq!(before.open_count, 3);
        assert_eq!(before.overdue_count, 1);

        let income_category = api
            .store()
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.kind == CategoryKind::Income)
            .unwrap();
        let input = NewInvoiceDto {
            customer: "Nuovo Cliente".into(),
            number: String::new(),
            description: "Consulenza".into(),
            issued_on: "2026-11-30".into(),
            due_on: "2026-12-30".into(),
            amount_minor: 90000,
            category_id: income_category.id.to_string(),
        };
        let created = api.create_invoice(&input).unwrap();
        let after_create = api.billing(as_of).unwrap();
        assert_eq!(after_create.open_count, 4);
        assert_eq!(
            before.outstanding.minor + 90000,
            after_create.outstanding.minor
        );
        let number = after_create
            .invoices
            .iter()
            .find(|invoice| invoice.id == created)
            .unwrap()
            .number
            .clone();
        assert_eq!(number, "2026-0017");
        let duplicate = api.create_invoice(&NewInvoiceDto {
            number: number.clone(),
            ..input.clone()
        });
        assert!(matches!(duplicate, Err(ApiError::Conflict(_))));

        let account = api
            .store()
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.kind == AccountKind::Asset)
            .unwrap();
        api.pay_invoice(&InvoicePayDto {
            id: created.clone(),
            account_id: account.id.to_string(),
            date: "2026-11-30".into(),
        })
        .unwrap();
        let after_pay = api.billing(as_of).unwrap();
        let paid = after_pay
            .invoices
            .iter()
            .find(|invoice| invoice.id == created)
            .unwrap();
        assert_eq!(paid.status, "paid");
        assert_eq!(after_pay.open_count, 3);
        assert_eq!(after_pay.paid_count, 1);
        let stored = api
            .store()
            .invoice(cifra_domain::InvoiceId(
                uuid::Uuid::parse_str(&created).unwrap(),
            ))
            .unwrap()
            .unwrap();
        assert!(stored.entry_id.is_some());
    }

    #[test]
    fn backup_export_restore_is_end_to_end_and_failure_safe() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cifra.vault");
        let key = cifra_crypto::SecretKey::from_bytes([21_u8; 32]);
        let mut store = Store::create(&path, key.clone()).unwrap();
        seed_demo(&mut store).unwrap();
        store.save().unwrap();
        let mut api = Api::new(store, Currency::EUR);
        let initial = api.app_state().unwrap();
        let initial_hash = api.store().image_hash().unwrap();
        let password = "password-backup-di-prova";

        let export = api
            .export_backup(&BackupExportRequest {
                password: password.into(),
            })
            .unwrap();
        assert!(export.file_name.ends_with(".cifrabak"));
        assert_eq!(export.sha256.len(), 64);
        let sealed = base64_decode(&export.content_base64).unwrap();
        assert_eq!(sealed.len() as u64, export.size);
        assert_eq!(&sealed[..8], b"CIFRABAK");

        api.set_privacy_mode(true).unwrap();
        api.create_account(&NewAccountDto {
            name: "Conto temporaneo".into(),
            kind: "asset".into(),
            currency: "EUR".into(),
            opened_on: Some("2026-11-30".into()),
        })
        .unwrap();
        api.save().unwrap();
        assert_eq!(
            api.app_state().unwrap().accounts,
            initial.accounts + 1,
            "mutazione prima del round-trip"
        );
        let before_failure_hash = api.store().image_hash().unwrap();
        let before_failure_file = std::fs::read(&path).unwrap();

        let wrong_password = api
            .restore_backup(&BackupRestoreRequest {
                file_name: "backup.cifrabak".into(),
                content_base64: export.content_base64.clone(),
                password: "password-sbagliata".into(),
            })
            .unwrap_err();
        assert!(
            matches!(wrong_password, ApiError::Conflict(ref message) if message.contains("password")),
            "{wrong_password}"
        );

        let mut corrupt = sealed.clone();
        let last = corrupt.len() - 1;
        corrupt[last] ^= 0x01;
        let corrupt_error = api
            .restore_backup(&BackupRestoreRequest {
                file_name: "corrotto.cifrabak".into(),
                content_base64: base64_encode(&corrupt),
                password: password.into(),
            })
            .unwrap_err();
        assert!(
            matches!(corrupt_error, ApiError::Conflict(ref message) if message.contains("danneggiato")),
            "{corrupt_error}"
        );

        for (file_name, bytes, expected) in [
            ("troncato.cifrabak", sealed[..20].to_vec(), "troncato"),
            (
                "formato.txt",
                b"non e un backup".to_vec(),
                "non è un backup",
            ),
            (
                "versione.cifrabak",
                {
                    let mut unsupported = sealed.clone();
                    unsupported[8] = 2;
                    unsupported
                },
                "versione 2",
            ),
        ] {
            let error = api
                .restore_backup(&BackupRestoreRequest {
                    file_name: file_name.into(),
                    content_base64: base64_encode(&bytes),
                    password: password.into(),
                })
                .unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
            assert_eq!(
                api.store().image_hash().unwrap(),
                before_failure_hash,
                "un restore fallito non deve cambiare l'archivio in memoria"
            );
            assert_eq!(
                std::fs::read(&path).unwrap(),
                before_failure_file,
                "un restore fallito non deve riscrivere il vault"
            );
        }

        let restored = api
            .restore_backup(&BackupRestoreRequest {
                file_name: export.file_name.clone(),
                content_base64: export.content_base64.clone(),
                password: password.into(),
            })
            .unwrap();
        assert_eq!(restored.bundle.state.accounts, initial.accounts);
        assert_eq!(restored.bundle.state.entries, initial.entries);
        assert_eq!(restored.size, export.size);
        assert_eq!(restored.sha256, export.sha256);
        assert!(!api.security_state().unwrap().privacy_mode);
        assert_eq!(api.store().image_hash().unwrap(), initial_hash);

        let again = api
            .restore_backup(&BackupRestoreRequest {
                file_name: export.file_name,
                content_base64: export.content_base64,
                password: password.into(),
            })
            .unwrap();
        assert_eq!(again.bundle.state.entries, initial.entries);
        assert_eq!(api.store().image_hash().unwrap(), initial_hash);
        drop(api);

        let reopened = Api::open(&path, key, Currency::EUR).unwrap();
        assert_eq!(reopened.app_state().unwrap().entries, initial.entries);
    }

    #[test]
    fn backup_restores_into_a_different_empty_archive() {
        let source_path = tempfile::tempdir().unwrap();
        let source_key = cifra_crypto::SecretKey::from_bytes([31_u8; 32]);
        let mut source = Api::create(
            source_path.path().join("source.vault"),
            source_key,
            Currency::EUR,
        )
        .unwrap();
        seed_demo(source.store_mut()).unwrap();
        source.save().unwrap();
        let source_state = source.app_state().unwrap();
        let export = source
            .export_backup(&BackupExportRequest {
                password: "password-backup-di-prova".into(),
            })
            .unwrap();

        let target_dir = tempfile::tempdir().unwrap();
        let target_path = target_dir.path().join("target.vault");
        let target_key = cifra_crypto::SecretKey::from_bytes([41_u8; 32]);
        let mut target = Api::create(&target_path, target_key.clone(), Currency::EUR).unwrap();
        let empty_accounts = target.app_state().unwrap().accounts;
        assert!(empty_accounts < source_state.accounts);
        let restored = target
            .restore_backup(&BackupRestoreRequest {
                file_name: export.file_name,
                content_base64: export.content_base64,
                password: "password-backup-di-prova".into(),
            })
            .unwrap();
        assert_eq!(restored.bundle.state.accounts, source_state.accounts);
        assert_eq!(restored.bundle.state.entries, source_state.entries);
        drop(target);

        let reopened = Api::open(&target_path, target_key, Currency::EUR).unwrap();
        assert_eq!(reopened.app_state().unwrap().entries, source_state.entries);
        assert!(
            Store::open(
                &target_path,
                cifra_crypto::SecretKey::from_bytes([99_u8; 32])
            )
            .is_err(),
            "il ripristino non deve cambiare la chiave dell'archivio di destinazione"
        );
    }

    #[test]
    fn base64_helper_round_trips_binary_data() {
        for bytes in [
            b"a".as_slice(),
            b"ab".as_slice(),
            b"abc".as_slice(),
            &[0_u8, 255, 0, 128, 64][..],
        ] {
            let encoded = base64_encode(bytes);
            assert_eq!(base64_decode(&encoded).unwrap(), bytes);
        }
        assert!(base64_decode("").is_err());
        assert!(base64_decode("!!!!").is_err());
        assert!(base64_decode("abc").is_err());
    }

    #[test]
    fn insight_silencing_persists_and_filters_both_views() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("insights.vault");
        let key = cifra_crypto::SecretKey::from_bytes([17_u8; 32]);
        let mut store = Store::create(&path, key.clone()).unwrap();
        seed_demo(&mut store).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        let period = Period::month(2026, 11).unwrap();
        let id = api
            .overview(period)
            .unwrap()
            .insights
            .into_iter()
            .next()
            .expect("il demo ha almeno un'osservazione")
            .id;

        assert!(api
            .set_insight_silenced(&InsightSilenceRequest {
                id: Some("non-valido".into()),
                silenced: true,
            })
            .is_err());
        assert!(api
            .set_insight_silenced(&InsightSilenceRequest {
                id: None,
                silenced: true,
            })
            .is_err());

        api.set_insight_silenced(&InsightSilenceRequest {
            id: Some(id.clone()),
            silenced: true,
        })
        .unwrap();
        let overview = api.overview(period).unwrap();
        assert!(!overview.insights.iter().any(|item| item.id == id));
        assert_eq!(overview.silenced_insights, vec![id.clone()]);
        assert!(!api
            .analysis(period)
            .unwrap()
            .insights
            .iter()
            .any(|item| item.id == id));

        api.save().unwrap();
        drop(api);
        let mut reopened = Api::new(Store::open(&path, key).unwrap(), Currency::EUR);
        assert!(reopened
            .overview(period)
            .unwrap()
            .silenced_insights
            .contains(&id));

        reopened
            .set_insight_silenced(&InsightSilenceRequest {
                id: None,
                silenced: false,
            })
            .unwrap();
        let restored = reopened.overview(period).unwrap();
        assert!(restored.insights.iter().any(|item| item.id == id));
        assert!(restored.silenced_insights.is_empty());
    }

    #[test]
    fn overview_is_coherent_and_sankey_balances() {
        let api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let overview = api.overview(period).unwrap();
        assert_eq!(overview.base, "EUR");
        assert!(overview.statement.total_income.minor > 0);
        assert!(overview.statement.total_expenses.minor > 0);
        assert!(overview.net_worth.net.minor > 0);
        assert!(!overview.monthly.is_empty());
        assert!(!overview.sankey.nodes.is_empty());
        let sum_in: i64 = overview
            .sankey
            .links
            .iter()
            .filter(|link| link.target == "hub")
            .map(|link| link.amount.minor)
            .sum();
        let sum_out: i64 = overview
            .sankey
            .links
            .iter()
            .filter(|link| link.source == "hub")
            .map(|link| link.amount.minor)
            .sum();
        assert_eq!(sum_in, sum_out, "il Sankey non mente mai");
    }

    #[test]
    fn concentration_insight_uses_the_user_threshold_and_can_be_silenced() {
        let mut api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let overview = api.overview(period).unwrap();
        let concentration = overview
            .insights
            .iter()
            .find(|insight| insight.kind == "concentration")
            .expect("ETF oltre la soglia predefinita")
            .clone();
        assert!(concentration.detail.ends_with("del portafoglio"));
        assert_eq!(
            api.insight_settings().unwrap().concentration_percent,
            DEFAULT_CONCENTRATION_PERCENT
        );

        let raised = api
            .set_insight_settings(&InsightSettingsDto {
                concentration_percent: 70,
            })
            .unwrap();
        assert!(!raised.periods[0]
            .overview
            .insights
            .iter()
            .any(|insight| insight.kind == "concentration"));

        assert!(api
            .set_insight_settings(&InsightSettingsDto {
                concentration_percent: 0,
            })
            .is_err());
        assert!(api
            .set_insight_settings(&InsightSettingsDto {
                concentration_percent: 101,
            })
            .is_err());

        let lowered = api
            .set_insight_settings(&InsightSettingsDto {
                concentration_percent: 25,
            })
            .unwrap();
        assert_eq!(lowered.insight_settings.concentration_percent, 25);
        assert!(lowered.periods[0]
            .overview
            .insights
            .iter()
            .any(|insight| insight.id == concentration.id));

        api.set_insight_silenced(&InsightSilenceRequest {
            id: Some(concentration.id.clone()),
            silenced: true,
        })
        .unwrap();
        let silenced = api.overview(period).unwrap();
        assert!(!silenced
            .insights
            .iter()
            .any(|insight| insight.id == concentration.id));
        assert!(silenced.silenced_insights.contains(&concentration.id));
    }

    #[test]
    fn report_has_payee_and_account_breakdowns() {
        let api = demo_api();
        let report = api.report(Period::month(2026, 11).unwrap()).unwrap();
        assert!(report.statement.total_income.minor > 0);
        assert!(report.statement.total_expenses.minor > 0);
        assert_eq!(report.start, "01/11/2026");
        assert_eq!(report.comparison.start, "01/10/2026");
        assert_eq!(report.comparison.end, "31/10/2026");

        let expense_payees: i64 = report
            .payees
            .iter()
            .filter(|row| row.kind == "expense")
            .map(|row| row.total.minor)
            .sum();
        let income_payees: i64 = report
            .payees
            .iter()
            .filter(|row| row.kind == "income")
            .map(|row| row.total.minor)
            .sum();
        assert_eq!(expense_payees, report.statement.total_expenses.minor);
        assert_eq!(income_payees, report.statement.total_income.minor);
        assert!(report
            .payees
            .iter()
            .any(|row| row.name.as_deref() == Some("Immobiliare Verdi")));
        assert!(report
            .accounts
            .iter()
            .any(|row| row.name.as_deref() == Some("Conto corrente")));
        assert!(!report.comparison.categories.is_empty());
    }

    #[test]
    fn security_settings_are_validated_and_persisted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("security.cifra");
        let key = cifra_crypto::SecretKey::from_bytes([9_u8; 32]);
        let mut store = Store::create(&path, key.clone()).unwrap();
        seed_demo(&mut store).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        let initial = api.security_state().unwrap();
        assert_eq!(initial.auto_lock_minutes, 5);
        assert!(!initial.privacy_mode);
        assert_eq!(initial.password_min_length, 8);

        assert!(api.set_auto_lock_minutes(0).is_err());
        assert!(api.set_auto_lock_minutes(121).is_err());
        assert_eq!(api.set_auto_lock_minutes(1).unwrap().auto_lock_minutes, 1);
        assert_eq!(
            api.set_auto_lock_minutes(120).unwrap().auto_lock_minutes,
            120
        );
        assert_eq!(api.set_auto_lock_minutes(1).unwrap().auto_lock_minutes, 1);
        assert!(api.set_privacy_mode(true).unwrap().privacy_mode);
        api.save().unwrap();
        drop(api);

        let reopened = Api::new(Store::open(&path, key.clone()).unwrap(), Currency::EUR);
        let state = reopened.security_state().unwrap();
        assert_eq!(state.auto_lock_minutes, 1);
        assert!(state.privacy_mode);

        let mut reopened = reopened;
        assert!(!reopened.set_privacy_mode(false).unwrap().privacy_mode);
        reopened.save().unwrap();
        drop(reopened);
        let reopened = Api::new(Store::open(&path, key).unwrap(), Currency::EUR);
        assert!(!reopened.security_state().unwrap().privacy_mode);
    }

    #[test]
    fn adding_a_transaction_updates_the_ledger_and_can_be_undone() {
        let mut api = demo_api();
        let checking = api
            .store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap();
        let groceries = api
            .store
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.name == "Spesa alimentare")
            .unwrap();
        let period = Period::month(2026, 11).unwrap();
        let before = api.ledger(period, None, 500).unwrap().len();
        let input = NewTransaction {
            date: "20/11/2026".into(),
            amount_minor: -2500,
            account_id: checking.id.to_string(),
            category_id: groceries.id.to_string(),
            memo: "Pane e latte".into(),
            payee: "Forno".into(),
            splits: Vec::new(),
        };
        api.add_transaction(&input).unwrap();
        assert_eq!(api.ledger(period, None, 500).unwrap().len(), before + 1);
        assert!(api.undo().unwrap());
        assert_eq!(api.ledger(period, None, 500).unwrap().len(), before);
        assert!(!api.undo().unwrap());
    }

    fn property_api() -> (Api, Vec<Category>) {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([77_u8; 32])).unwrap();
        let expense = Category::new(CategoryKind::Expense, "Spese di prova");
        let income = Category::new(CategoryKind::Income, "Entrate di prova");
        store.insert_category(&expense).unwrap();
        store.insert_category(&income).unwrap();
        (Api::new(store, Currency::EUR), vec![expense, income])
    }

    fn all_entries(api: &Api) -> Vec<JournalEntry> {
        api.store()
            .entries(&cifra_store::EntryFilter {
                limit: Some(10_000),
                ..Default::default()
            })
            .unwrap()
    }

    /// Impronta dello stato contabile (non del change log): conti, scritture,
    /// categorie, beneficiari e saldi materializzati. Due impronte uguali
    /// significano che l'undo ha riportato davvero il modello a prima.
    fn domain_fingerprint(api: &Api) -> String {
        let as_of = NaiveDate::from_ymd_opt(2035, 12, 31).unwrap();
        let mut accounts = api.store().accounts().unwrap();
        accounts.sort_by_key(|account| account.id.to_string());
        let mut entries = all_entries(api);
        entries.sort_by_key(|entry| entry.id.to_string());
        let mut payees = api.store().payees().unwrap();
        payees.sort_by_key(|(id, _)| id.to_string());
        let mut categories = api.store().categories().unwrap();
        categories.sort_by_key(|category| category.id.to_string());
        let balances: Vec<(String, String, i64)> = accounts
            .iter()
            .map(|account| {
                (
                    account.id.to_string(),
                    account.currency.code().to_string(),
                    api.store().balance(account.id, as_of).unwrap().minor(),
                )
            })
            .collect();
        serde_json::to_string(&serde_json::json!({
            "accounts": accounts,
            "entries": entries,
            "payees": payees,
            "categories": categories,
            "balances": balances,
        }))
        .unwrap()
    }

    fn assert_domain_invariants(api: &Api) {
        let as_of = NaiveDate::from_ymd_opt(2035, 12, 31).unwrap();
        let accounts = api.store().accounts().unwrap();
        let entries = all_entries(api);
        for entry in &entries {
            entry.validate().unwrap();
        }
        for account in accounts {
            let expected: i64 = entries
                .iter()
                .flat_map(|entry| entry.postings.iter())
                .filter(|posting| posting.account_id == account.id)
                .map(|posting| posting.amount.minor())
                .sum();
            assert_eq!(
                api.store().balance(account.id, as_of).unwrap().minor(),
                expected,
                "saldo materializzato diverso dai posting del conto {}",
                account.name
            );
        }
    }

    fn used_accounts(api: &Api) -> std::collections::HashSet<AccountId> {
        all_entries(api)
            .into_iter()
            .flat_map(|entry| entry.postings.into_iter())
            .map(|posting| posting.account_id)
            .collect()
    }

    struct TestRng(u64);

    impl TestRng {
        fn new(seed: u64) -> Self {
            Self(seed | 1)
        }

        fn next(&mut self) -> u64 {
            let mut value = self.0;
            value ^= value << 13;
            value ^= value >> 7;
            value ^= value << 17;
            self.0 = value;
            value
        }

        fn below(&mut self, limit: usize) -> usize {
            (self.next() % limit as u64) as usize
        }
    }

    fn create_random_account(api: &mut Api, rng: &mut TestRng, label: &str) -> String {
        let kind = if rng.below(2) == 0 {
            "asset"
        } else {
            "liability"
        };
        api.create_account(&NewAccountDto {
            name: format!("Conto {label}"),
            kind: kind.into(),
            currency: "EUR".into(),
            opened_on: Some("01/01/2026".into()),
        })
        .unwrap()
    }

    fn random_transaction(
        account_id: String,
        category_id: String,
        rng: &mut TestRng,
        label: &str,
    ) -> NewTransaction {
        let amount = if rng.below(2) == 0 {
            -((rng.below(50_000) as i64) + 1)
        } else {
            (rng.below(50_000) as i64) + 1
        };
        let day = (rng.below(28) as u32) + 1;
        let payee = match rng.below(3) {
            0 => String::new(),
            1 => "Forno Uno".into(),
            _ => "Forno Due".into(),
        };
        NewTransaction {
            date: format!("{day:02}/01/2026"),
            amount_minor: amount,
            account_id,
            category_id,
            memo: format!("Movimento {label}"),
            payee,
            splits: Vec::new(),
        }
    }

    #[test]
    fn random_sequences_undo_and_redo_exactly() {
        const CASES: u64 = 64;
        for case in 0..CASES {
            let mut rng =
                TestRng::new(0x9e37_79b9_7f4a_7c15 ^ (case + 1).wrapping_mul(0x1000_0001b3));
            let (mut api, categories) = property_api();
            let mut fingerprints = vec![domain_fingerprint(&api)];
            let mut accounts: Vec<String> = Vec::new();
            let mut entries: Vec<String> = Vec::new();
            let steps = 1 + rng.below(30);

            for step in 0..steps {
                let choice = rng.below(100);
                if accounts.is_empty() || choice < 32 {
                    let id = create_random_account(&mut api, &mut rng, &format!("{case}-{step}"));
                    accounts.push(id);
                } else if choice < 68 {
                    let account = accounts[rng.below(accounts.len())].clone();
                    let category = categories[rng.below(categories.len())].id.to_string();
                    let input =
                        random_transaction(account, category, &mut rng, &format!("{case}-{step}"));
                    entries.push(api.add_transaction(&input).unwrap());
                } else if choice < 82 && !entries.is_empty() {
                    let index = rng.below(entries.len());
                    let account = accounts[rng.below(accounts.len())].clone();
                    let category = categories[rng.below(categories.len())].id.to_string();
                    let input =
                        random_transaction(account, category, &mut rng, &format!("{case}-{step}"));
                    api.update_transaction(&UpdateTransaction {
                        id: entries[index].clone(),
                        date: input.date,
                        amount_minor: input.amount_minor,
                        account_id: input.account_id,
                        category_id: input.category_id,
                        memo: input.memo,
                        payee: input.payee,
                        splits: input.splits,
                    })
                    .unwrap();
                } else if choice < 90 && !entries.is_empty() {
                    let index = rng.below(entries.len());
                    let id = entries.remove(index);
                    api.delete_transaction(&id).unwrap();
                } else if choice < 96 {
                    let index = rng.below(accounts.len());
                    api.update_account(&UpdateAccountDto {
                        id: accounts[index].clone(),
                        name: format!("Conto aggiornato {case}-{step}"),
                        in_overview: rng.below(2) == 0,
                        closed_on: if rng.below(2) == 0 {
                            Some("31/12/2030".into())
                        } else {
                            None
                        },
                    })
                    .unwrap();
                } else {
                    let used = used_accounts(&api);
                    let candidates: Vec<String> = accounts
                        .iter()
                        .filter(|id| {
                            let uuid = uuid::Uuid::parse_str(id).unwrap();
                            !used.contains(&AccountId(uuid))
                        })
                        .cloned()
                        .collect();
                    if let Some(id) = candidates.first() {
                        api.delete_account(id).unwrap();
                        accounts.retain(|account| account != id);
                    } else {
                        let id = create_random_account(
                            &mut api,
                            &mut rng,
                            &format!("extra-{case}-{step}"),
                        );
                        accounts.push(id);
                    }
                }
                assert_domain_invariants(&api);
                fingerprints.push(domain_fingerprint(&api));
            }

            for expected in fingerprints.iter().rev().skip(1) {
                assert!(api.undo().unwrap(), "undo mancante nel caso {case}");
                assert_eq!(
                    &domain_fingerprint(&api),
                    expected,
                    "undo divergente nel caso {case}"
                );
                assert_domain_invariants(&api);
            }
            assert!(!api.undo().unwrap());

            for expected in fingerprints.iter().skip(1) {
                assert!(api.redo().unwrap(), "redo mancante nel caso {case}");
                assert_eq!(
                    &domain_fingerprint(&api),
                    expected,
                    "redo divergente nel caso {case}"
                );
                assert_domain_invariants(&api);
            }
            assert!(!api.redo().unwrap());
        }
    }

    #[test]
    fn redo_is_cleared_by_a_new_change_and_history_depth_is_bounded() {
        let (mut api, _) = property_api();
        assert!(!api.undo().unwrap());
        assert!(!api.redo().unwrap());
        let first = create_random_account(&mut api, &mut TestRng::new(1), "limite");
        assert!(api.undo().unwrap());
        assert!(api.app_state().unwrap().can_redo);
        let _second = create_random_account(&mut api, &mut TestRng::new(2), "nuovo");
        assert!(!api.app_state().unwrap().can_redo);
        assert!(!api.redo().unwrap());
        assert!(api
            .store()
            .account(AccountId(uuid::Uuid::parse_str(&first).unwrap()))
            .unwrap()
            .is_none());

        let (mut bounded, _) = property_api();
        for index in 0..MAX_UNDO_DEPTH + 5 {
            create_random_account(
                &mut bounded,
                &mut TestRng::new(index as u64 + 3),
                &format!("storia-{index}"),
            );
        }
        assert_eq!(
            bounded.app_state().unwrap().undo_depth as usize,
            MAX_UNDO_DEPTH
        );
        for _ in 0..MAX_UNDO_DEPTH {
            assert!(bounded.undo().unwrap());
        }
        assert!(!bounded.undo().unwrap());
        assert_eq!(
            bounded.app_state().unwrap().redo_depth as usize,
            MAX_UNDO_DEPTH
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Una sequenza arbitraria di movimenti deve tornare allo stato
        /// iniziale con undo e ricreare ogni stato intermedio con redo.
        #[test]
        fn proptest_transactions_undo_and_redo_exactly(
            transactions in prop::collection::vec((-50_000i64..50_000, 1u32..29), 1..12),
        ) {
            let (mut api, categories) = property_api();
            let category = categories[0].id.to_string();
            let initial = domain_fingerprint(&api);
            let mut expected = vec![initial.clone()];
            let account = create_random_account(&mut api, &mut TestRng::new(11), "proptest");
            expected.push(domain_fingerprint(&api));

            for (index, (amount, day)) in transactions.into_iter().enumerate() {
                let amount = if amount == 0 { 1 } else { amount };
                api.add_transaction(&NewTransaction {
                    date: format!("{day:02}/01/2026"),
                    amount_minor: amount,
                    account_id: account.clone(),
                    category_id: category.clone(),
                    memo: format!("Movimento proptest {index}"),
                    payee: if index % 2 == 0 {
                        "Forno Proptest".into()
                    } else {
                        String::new()
                    },
                    splits: Vec::new(),
                })
                .unwrap();
                expected.push(domain_fingerprint(&api));
            }

            for fingerprint in expected.iter().rev().skip(1) {
                prop_assert!(api.undo().unwrap());
                prop_assert_eq!(domain_fingerprint(&api), fingerprint.clone());
            }
            prop_assert_eq!(domain_fingerprint(&api), initial);
            prop_assert!(!api.undo().unwrap());

            for fingerprint in expected.iter().skip(1) {
                prop_assert!(api.redo().unwrap());
                prop_assert_eq!(domain_fingerprint(&api), fingerprint.clone());
            }
            prop_assert!(!api.redo().unwrap());
        }
    }

    #[test]
    fn undo_and_redo_survive_a_save_and_reopen_without_divergence() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("undo.vault");
        let key = cifra_crypto::SecretKey::from_bytes([51_u8; 32]);
        let mut api = Api::create(&path, key.clone(), Currency::EUR).unwrap();
        let category = Category::new(CategoryKind::Expense, "Spesa persistente");
        api.store_mut().insert_category(&category).unwrap();
        let account = api
            .create_account(&NewAccountDto {
                name: "Conto persistente".into(),
                kind: "asset".into(),
                currency: "EUR".into(),
                opened_on: Some("01/01/2026".into()),
            })
            .unwrap();
        let before = domain_fingerprint(&api);
        api.add_transaction(&NewTransaction {
            date: "02/01/2026".into(),
            amount_minor: -1200,
            account_id: account,
            category_id: category.id.to_string(),
            memo: "Da annullare".into(),
            payee: "Negozio persistente".into(),
            splits: Vec::new(),
        })
        .unwrap();
        api.save().unwrap();

        assert!(api.undo().unwrap());
        api.save().unwrap();
        assert_eq!(domain_fingerprint(&api), before);
        drop(api);
        let reopened = Api::open(&path, key.clone(), Currency::EUR).unwrap();
        assert_eq!(domain_fingerprint(&reopened), before);
        assert!(!reopened.app_state().unwrap().can_undo);

        // Una nuova sessione riparte senza storia, ma il redo della sessione
        // originale deve ricreare esattamente lo stato salvato prima del reload.
        let _ = reopened;
        let api = Api::open(&path, key, Currency::EUR).unwrap();
        let restored = api
            .store()
            .entries(&cifra_store::EntryFilter {
                limit: Some(10),
                ..Default::default()
            })
            .unwrap();
        assert!(restored.is_empty());
        drop(api);

        let mut api = Api::create(
            dir.path().join("redo.vault"),
            cifra_crypto::SecretKey::from_bytes([52_u8; 32]),
            Currency::EUR,
        )
        .unwrap();
        let category = Category::new(CategoryKind::Expense, "Spesa redo");
        api.store_mut().insert_category(&category).unwrap();
        let account = api
            .create_account(&NewAccountDto {
                name: "Conto redo".into(),
                kind: "asset".into(),
                currency: "EUR".into(),
                opened_on: Some("01/01/2026".into()),
            })
            .unwrap();
        api.add_transaction(&NewTransaction {
            date: "03/01/2026".into(),
            amount_minor: -900,
            account_id: account,
            category_id: category.id.to_string(),
            memo: "Redo".into(),
            payee: "Negozio redo".into(),
            splits: Vec::new(),
        })
        .unwrap();
        let after_add = domain_fingerprint(&api);
        api.add_transaction(&NewTransaction {
            date: "04/01/2026".into(),
            amount_minor: -700,
            account_id: api
                .store()
                .accounts()
                .unwrap()
                .into_iter()
                .find(|a| a.name == "Conto redo")
                .unwrap()
                .id
                .to_string(),
            category_id: category.id.to_string(),
            memo: "Da rifare".into(),
            payee: "Negozio redo".into(),
            splits: Vec::new(),
        })
        .unwrap();
        assert!(api.undo().unwrap());
        assert_eq!(domain_fingerprint(&api), after_add);
        assert!(api.redo().unwrap());
        let after_redo = domain_fingerprint(&api);
        api.save().unwrap();
        drop(api);
        let reopened = Api::open(
            dir.path().join("redo.vault"),
            cifra_crypto::SecretKey::from_bytes([52_u8; 32]),
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(domain_fingerprint(&reopened), after_redo);
    }

    #[test]
    fn portfolio_and_planning_have_consistent_totals() {
        let api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let portfolio = api.portfolio(as_of).unwrap();
        assert_eq!(portfolio.positions.len(), 2);
        let sum: i64 = portfolio
            .positions
            .iter()
            .map(|p| p.market_value.minor)
            .sum();
        assert_eq!(sum, portfolio.total_value.minor);

        let planning = api.planning(as_of).unwrap();
        assert_eq!(planning.loans.len(), 1);
        assert!(!planning.loans[0].first_installments.is_empty());
        assert!(planning.loans[0].payment.minor > 0);
        assert!(!planning.goals.is_empty());
        assert!(planning.fire_number.minor > 0);
    }

    #[test]
    fn security_operations_are_balanced_and_keep_lots_coherent() {
        fn quantity(api: &Api, security_id: &str, as_of: NaiveDate) -> Decimal {
            api.portfolio(as_of)
                .unwrap()
                .positions
                .iter()
                .find(|position| position.security_id == security_id)
                .map(|position| Decimal::from_str(&position.quantity.replace(',', ".")).unwrap())
                .unwrap_or(Decimal::ZERO)
        }
        fn entry(api: &Api, memo: &str) -> JournalEntry {
            let entries = api
                .store()
                .entries(&cifra_store::EntryFilter {
                    search: Some(memo.into()),
                    ..Default::default()
                })
                .unwrap();
            assert_eq!(entries.len(), 1, "una sola scrittura per {memo}");
            entries[0].clone()
        }
        fn balanced(entry: &JournalEntry) {
            let total: i64 = entry
                .postings
                .iter()
                .map(|posting| posting.amount.minor())
                .sum();
            assert_eq!(total, 0, "partita doppia sbilanciata: {}", entry.memo);
            entry.validate().unwrap();
        }

        let mut api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let securities = api.store().securities().unwrap();
        let etf = securities
            .iter()
            .find(|security| security.kind == SecurityKind::Etf)
            .unwrap();
        let bond = securities
            .iter()
            .find(|security| security.kind == SecurityKind::Bond)
            .unwrap();
        let broker = api
            .store()
            .accounts_of_kind(AccountKind::SecurityHolding)
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        let checking = api
            .store()
            .accounts_of_kind(AccountKind::Asset)
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap();
        let expense = api
            .store()
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.kind == CategoryKind::Expense)
            .unwrap();
        let income = api
            .store()
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.kind == CategoryKind::Income)
            .unwrap();
        let etf_id = etf.id.to_string();
        let bond_id = bond.id.to_string();
        let broker_id = broker.id.to_string();
        let checking_id = checking.id.to_string();
        let etf_before = quantity(&api, &etf_id, as_of);
        let bond_before = quantity(&api, &bond_id, as_of);
        let cash_before = api.store().balance(checking.id, as_of).unwrap().minor();

        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Buy,
            date: "2026-11-20".into(),
            security_id: Some(etf_id.clone()),
            destination_security_id: None,
            destination_quantity: None,
            account_id: broker_id.clone(),
            cash_account_id: Some(checking_id.clone()),
            destination_account_id: None,
            quantity: Some("10".into()),
            unit_price: Some("80".into()),
            fees_minor: Some(500),
            amount_minor: None,
            category_id: Some(expense.id.to_string()),
            method: None,
            ratio: None,
            memo: "E2E acquisto".into(),
        })
        .unwrap();
        assert_eq!(
            quantity(&api, &etf_id, as_of),
            etf_before + Decimal::from(10)
        );
        assert_eq!(
            api.store().balance(checking.id, as_of).unwrap().minor(),
            cash_before - 80_500
        );
        balanced(&entry(&api, "E2E acquisto"));

        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Sell,
            date: "2026-11-21".into(),
            security_id: Some(etf_id.clone()),
            destination_security_id: None,
            destination_quantity: None,
            account_id: broker_id.clone(),
            cash_account_id: Some(checking_id.clone()),
            destination_account_id: None,
            quantity: Some("4".into()),
            unit_price: Some("90".into()),
            fees_minor: Some(200),
            amount_minor: None,
            category_id: Some(expense.id.to_string()),
            method: Some("fifo".into()),
            ratio: None,
            memo: "E2E vendita".into(),
        })
        .unwrap();
        assert_eq!(
            quantity(&api, &etf_id, as_of),
            etf_before + Decimal::from(6)
        );
        balanced(&entry(&api, "E2E vendita"));
        let sale = entry(&api, "E2E vendita");
        let sale_cost = sale
            .postings
            .iter()
            .find(|posting| posting.account_id == broker.id)
            .unwrap()
            .amount
            .minor();
        assert_eq!(
            api.portfolio(as_of).unwrap().realized_gain.minor,
            36_000 + sale_cost,
            "P/L realizzato = ricavo lordo − costo"
        );
        assert_eq!(
            api.store()
                .disposals()
                .unwrap()
                .iter()
                .map(|d| d.qty)
                .sum::<Decimal>(),
            Decimal::from(4)
        );

        // Lo snapshot dell'operazione comprende lotti e scarichi: undo e redo
        // non lasciano una posizione fantasma.
        assert!(api.undo().unwrap());
        assert_eq!(
            quantity(&api, &etf_id, as_of),
            etf_before + Decimal::from(10)
        );
        assert!(api.store().disposals().unwrap().is_empty());
        assert!(api.redo().unwrap());
        assert_eq!(
            quantity(&api, &etf_id, as_of),
            etf_before + Decimal::from(6)
        );

        for (kind, amount, memo) in [
            (SecurityOperationKind::Dividend, 1_250, "E2E dividendo"),
            (SecurityOperationKind::Coupon, 725, "E2E cedola"),
        ] {
            api.execute_security_operation(&SecurityOperationInput {
                kind,
                date: "2026-11-22".into(),
                security_id: Some(etf_id.clone()),
                destination_security_id: None,
                destination_quantity: None,
                account_id: broker_id.clone(),
                cash_account_id: Some(checking_id.clone()),
                destination_account_id: None,
                quantity: None,
                unit_price: None,
                fees_minor: None,
                amount_minor: Some(amount),
                category_id: Some(income.id.to_string()),
                method: None,
                ratio: None,
                memo: memo.into(),
            })
            .unwrap();
            balanced(&entry(&api, memo));
        }

        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Fee,
            date: "2026-11-23".into(),
            security_id: None,
            destination_security_id: None,
            destination_quantity: None,
            account_id: checking_id.clone(),
            cash_account_id: None,
            destination_account_id: None,
            quantity: None,
            unit_price: None,
            fees_minor: None,
            amount_minor: Some(310),
            category_id: Some(expense.id.to_string()),
            method: None,
            ratio: None,
            memo: "E2E commissione".into(),
        })
        .unwrap();
        balanced(&entry(&api, "E2E commissione"));

        let bond_cost_before: Decimal = api
            .store()
            .lots(Some(bond.id))
            .unwrap()
            .iter()
            .map(|lot| lot.qty_open * lot.unit_cost)
            .sum();
        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Split,
            date: "2026-11-24".into(),
            security_id: Some(bond_id.clone()),
            destination_security_id: None,
            destination_quantity: None,
            account_id: broker_id.clone(),
            cash_account_id: None,
            destination_account_id: None,
            quantity: None,
            unit_price: None,
            fees_minor: None,
            amount_minor: None,
            category_id: None,
            method: None,
            ratio: Some("2:1".into()),
            memo: "E2E split".into(),
        })
        .unwrap();
        assert_eq!(
            quantity(&api, &bond_id, as_of),
            bond_before * Decimal::from(2)
        );
        let bond_cost_after: Decimal = api
            .store()
            .lots(Some(bond.id))
            .unwrap()
            .iter()
            .map(|lot| lot.qty_open * lot.unit_cost)
            .sum();
        assert_eq!(
            bond_cost_after, bond_cost_before,
            "lo split conserva il costo"
        );

        let second = api
            .create_account(&NewAccountDto {
                name: "Conto titoli trasferimento".into(),
                kind: "security_holding".into(),
                currency: "EUR".into(),
                opened_on: Some("2026-01-01".into()),
            })
            .unwrap();
        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Transfer,
            date: "2026-11-25".into(),
            security_id: Some(bond_id.clone()),
            destination_security_id: None,
            destination_quantity: None,
            account_id: broker_id.clone(),
            cash_account_id: None,
            destination_account_id: Some(second.clone()),
            quantity: None,
            unit_price: None,
            fees_minor: None,
            amount_minor: None,
            category_id: None,
            method: None,
            ratio: None,
            memo: "E2E trasferimento".into(),
        })
        .unwrap();
        assert_eq!(
            quantity(&api, &bond_id, as_of),
            bond_before * Decimal::from(2)
        );
        assert_eq!(
            api.store()
                .lots(Some(bond.id))
                .unwrap()
                .iter()
                .filter(|lot| lot.account_id.to_string() == second)
                .count(),
            1
        );
        let source_lots = api.store().lots(Some(bond.id)).unwrap();
        let disposals = api.store().disposals().unwrap();
        let splits = api.store().lot_splits().unwrap();
        let transfers = api.store().lot_transfers().unwrap();
        assert!(
            source_lots
                .iter()
                .filter(|lot| lot.account_id.to_string() == broker_id)
                .all(|lot| lot
                    .qty_open_at_with_events(as_of, &disposals, &splits, &transfers)
                    .is_zero()),
            "il conto di partenza non conserva quantità dopo il trasferimento"
        );
        let changes = api.store().recent_changes(50).unwrap();
        assert!(changes.iter().any(|change| change.entity == "lot_split"));
        assert!(changes.iter().any(|change| change.entity == "lot_transfer"));
        assert!(changes.iter().any(|change| change.entity == "lot_disposal"));

        let before_failure = quantity(&api, &etf_id, as_of);
        assert!(api
            .execute_security_operation(&SecurityOperationInput {
                kind: SecurityOperationKind::Sell,
                date: "2026-11-26".into(),
                security_id: Some(etf_id.clone()),
                destination_security_id: None,
                destination_quantity: None,
                account_id: broker_id,
                cash_account_id: Some(checking_id),
                destination_account_id: None,
                quantity: Some("999".into()),
                unit_price: Some("90".into()),
                fees_minor: None,
                amount_minor: None,
                category_id: None,
                method: None,
                ratio: None,
                memo: "E2E oversell".into(),
            })
            .is_err());
        assert_eq!(quantity(&api, &etf_id, as_of), before_failure);
        let period = api
            .portfolio_period(Period::month(2026, 11).unwrap())
            .unwrap();
        assert!(
            period.income.minor > 0,
            "dividendi e cedole entrano nel periodo"
        );
        assert!(period.fees.minor > 0, "le commissioni entrano nel periodo");
    }

    #[test]
    fn partial_split_and_transfer_keep_lot_history_after_a_sale() {
        let mut api = demo_api();
        let security = Security::new("Titolo eventi", SecurityKind::Etf, Currency::EUR);
        api.store_mut().insert_security(&security).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli eventi",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Cassa eventi",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        let destination = Account::new(
            AccountKind::SecurityHolding,
            "Titoli destinazione",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        api.store_mut().insert_account(&broker).unwrap();
        api.store_mut().insert_account(&cash).unwrap();
        api.store_mut().insert_account(&destination).unwrap();
        let expense = api
            .store()
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.kind == CategoryKind::Expense)
            .unwrap();
        let security_id = security.id.to_string();
        let broker_id = broker.id.to_string();
        let cash_id = cash.id.to_string();
        let destination_id = destination.id.to_string();
        let expense_id = expense.id.to_string();

        let operation = |kind, date: &str, quantity: Option<&str>, ratio: Option<&str>| {
            SecurityOperationInput {
                kind,
                date: date.into(),
                security_id: Some(security_id.clone()),
                destination_security_id: None,
                destination_quantity: None,
                account_id: broker_id.clone(),
                cash_account_id: Some(cash_id.clone()),
                destination_account_id: (kind == SecurityOperationKind::Transfer)
                    .then(|| destination_id.clone()),
                quantity: quantity.map(str::to_string),
                unit_price: match kind {
                    SecurityOperationKind::Buy => Some("100".into()),
                    SecurityOperationKind::Sell => Some("120".into()),
                    _ => None,
                },
                fees_minor: (kind == SecurityOperationKind::Buy).then_some(1_000),
                amount_minor: None,
                category_id: Some(expense_id.clone()),
                method: Some("fifo".into()),
                ratio: ratio.map(str::to_string),
                memo: format!("evento {date}"),
            }
        };

        api.execute_security_operation(&operation(
            SecurityOperationKind::Buy,
            "2026-01-10",
            Some("10"),
            None,
        ))
        .unwrap();
        api.execute_security_operation(&operation(
            SecurityOperationKind::Sell,
            "2026-02-10",
            Some("4"),
            None,
        ))
        .unwrap();
        api.execute_security_operation(&operation(
            SecurityOperationKind::Split,
            "2026-03-10",
            None,
            Some("2:1"),
        ))
        .unwrap();
        let after_split = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 3, 31).unwrap())
            .unwrap();
        let position = after_split
            .positions
            .iter()
            .find(|position| position.security_id == security_id)
            .unwrap();
        assert_eq!(
            Decimal::from_str(&position.quantity).unwrap(),
            Decimal::from(12)
        );
        assert_eq!(
            Decimal::from_str(&position.average_cost).unwrap(),
            Decimal::from(50)
        );

        api.execute_security_operation(&operation(
            SecurityOperationKind::Transfer,
            "2026-04-10",
            Some("5"),
            None,
        ))
        .unwrap();
        let after_transfer = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 4, 30).unwrap())
            .unwrap();
        let position = after_transfer
            .positions
            .iter()
            .find(|position| position.security_id == security_id)
            .unwrap();
        assert_eq!(
            Decimal::from_str(&position.quantity).unwrap(),
            Decimal::from(12)
        );
        let date = NaiveDate::from_ymd_opt(2026, 4, 30).unwrap();
        let source_quantity: Decimal = api
            .store()
            .lots(Some(security.id))
            .unwrap()
            .iter()
            .filter(|lot| lot.account_id == broker.id)
            .map(|lot| {
                lot.qty_open_at_with_events(
                    date,
                    &api.store().disposals().unwrap(),
                    &api.store().lot_splits().unwrap(),
                    &api.store().lot_transfers().unwrap(),
                )
            })
            .sum();
        assert_eq!(source_quantity, Decimal::from(7));
        let destination_lot = api
            .store()
            .lots(Some(security.id))
            .unwrap()
            .into_iter()
            .find(|lot| lot.account_id == destination.id)
            .unwrap();
        assert_eq!(destination_lot.qty_open, Decimal::from(5));
        assert_eq!(destination_lot.unit_cost, Decimal::from(50));
        assert_eq!(destination_lot.fees.minor(), 417);
        let source_lot = api
            .store()
            .lots(Some(security.id))
            .unwrap()
            .into_iter()
            .find(|lot| lot.account_id == broker.id)
            .unwrap();
        assert_eq!(source_lot.fees.minor(), 583);
        assert_eq!(
            destination_lot.fees.minor() + source_lot.fees.minor(),
            1_000
        );
        assert_eq!(api.store().lot_splits().unwrap().len(), 1);
        assert_eq!(api.store().lot_transfers().unwrap().len(), 1);

        api.execute_security_operation(&operation(
            SecurityOperationKind::Split,
            "2026-05-10",
            None,
            Some("2:1"),
        ))
        .unwrap();
        let after_second_split = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 5, 31).unwrap())
            .unwrap();
        let position = after_second_split
            .positions
            .iter()
            .find(|position| position.security_id == security_id)
            .unwrap();
        assert_eq!(
            Decimal::from_str(&position.quantity).unwrap(),
            Decimal::from(24)
        );
        assert_eq!(
            Decimal::from_str(&position.average_cost).unwrap(),
            Decimal::from(25)
        );
        assert_eq!(api.store().lot_splits().unwrap().len(), 3);
    }

    #[test]
    fn security_prices_are_saved_manually_and_imported_from_csv() {
        let mut api = demo_api();
        let etf = api
            .store()
            .securities()
            .unwrap()
            .into_iter()
            .find(|security| security.ticker.as_deref() == Some("WORLD"))
            .unwrap();
        let etf_id = etf.id.to_string();

        let manual = api
            .save_security_price(&PriceInputDto {
                security_id: etf_id.clone(),
                date: "2026-12-01".into(),
                value: "100".into(),
            })
            .unwrap();
        let position = manual
            .portfolio
            .positions
            .iter()
            .find(|position| position.security_id == etf_id)
            .unwrap();
        assert_eq!(position.price, "100");
        assert!(position.priced);

        let same_day = api
            .import_security_prices(&PriceImportRequest {
                text: "WORLD;2026-12-01;130;EUR\n".into(),
            })
            .unwrap();
        let position = same_day
            .bundle
            .portfolio
            .positions
            .iter()
            .find(|position| position.security_id == etf_id)
            .unwrap();
        assert_eq!(position.price, "100");

        let imported = api
            .import_security_prices(&PriceImportRequest {
                text: "simbolo;data;prezzo;valuta\nWORLD;2026-12-02;120;EUR\nSCONOSCIUTO;2026-12-02;1;EUR\n".into(),
            })
            .unwrap();
        assert_eq!(imported.imported, 1);
        assert_eq!(imported.skipped, 1);
        assert_eq!(imported.errors.len(), 1);
        let position = imported
            .bundle
            .portfolio
            .positions
            .iter()
            .find(|position| position.security_id == etf_id)
            .unwrap();
        assert_eq!(position.price, "120");
    }

    #[test]
    fn crypto_swap_moves_fractional_lots_and_realizes_gain() {
        let mut api = demo_api();
        let broker = api
            .store
            .accounts_of_kind(AccountKind::SecurityHolding)
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        let checking = api
            .store
            .accounts_of_kind(AccountKind::Asset)
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap();
        let expense = api
            .store
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.kind == CategoryKind::Expense)
            .unwrap();
        let btc = Security::new("Bitcoin", SecurityKind::Crypto, Currency::EUR);
        let eth = Security::new("Ether", SecurityKind::Crypto, Currency::EUR);
        api.store.insert_security(&btc).unwrap();
        api.store.insert_security(&eth).unwrap();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let realized_before = api.portfolio(as_of).unwrap().realized_gain.minor;
        let cash_before = api.store.balance(checking.id, as_of).unwrap().minor();

        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Buy,
            date: "2026-11-20".into(),
            security_id: Some(btc.id.to_string()),
            destination_security_id: None,
            destination_quantity: None,
            account_id: broker.id.to_string(),
            cash_account_id: Some(checking.id.to_string()),
            destination_account_id: None,
            quantity: Some("0.5".into()),
            unit_price: Some("20000".into()),
            fees_minor: Some(100),
            amount_minor: None,
            category_id: Some(expense.id.to_string()),
            method: None,
            ratio: None,
            memo: "Acquisto BTC".into(),
        })
        .unwrap();
        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Swap,
            date: "2026-11-21".into(),
            security_id: Some(btc.id.to_string()),
            destination_security_id: Some(eth.id.to_string()),
            destination_quantity: Some("0.1".into()),
            account_id: broker.id.to_string(),
            cash_account_id: Some(checking.id.to_string()),
            destination_account_id: None,
            quantity: Some("0.25".into()),
            unit_price: Some("30000".into()),
            fees_minor: Some(500),
            amount_minor: None,
            category_id: Some(expense.id.to_string()),
            method: Some("fifo".into()),
            ratio: None,
            memo: "Permuta BTC-ETH".into(),
        })
        .unwrap();

        let portfolio = api.portfolio(as_of).unwrap();
        let btc_position = portfolio
            .positions
            .iter()
            .find(|position| position.security_id == btc.id.to_string())
            .unwrap();
        let eth_position = portfolio
            .positions
            .iter()
            .find(|position| position.security_id == eth.id.to_string())
            .unwrap();
        assert_eq!(btc_position.quantity, "0,25");
        assert_eq!(eth_position.quantity, "0,1");
        let eth_lot = api.store.lots(Some(eth.id)).unwrap().remove(0);
        assert_eq!(eth_lot.qty_open, Decimal::new(1, 1));
        assert_eq!(eth_lot.unit_cost, Decimal::from(75_000));
        assert_eq!(
            portfolio.realized_gain.minor - realized_before,
            250_000,
            "plusvalenza = 7.500 − 5.000"
        );
        assert_eq!(
            api.store.balance(checking.id, as_of).unwrap().minor(),
            cash_before - 1_000_100 - 500,
            "la permuta non movimenta liquidità oltre le commissioni"
        );
        let swap_entry = api
            .store
            .entries(&cifra_store::EntryFilter {
                search: Some("Permuta BTC-ETH".into()),
                ..Default::default()
            })
            .unwrap()
            .remove(0);
        let total: i64 = swap_entry
            .postings
            .iter()
            .map(|posting| posting.amount.minor())
            .sum();
        assert_eq!(total, 0, "partita doppia sbilanciata");
        swap_entry.validate().unwrap();
        assert!(
            swap_entry
                .postings
                .iter()
                .all(|posting| posting.amount.minor() != -745_000),
            "il controvalore non passa da un conto di liquidità"
        );

        assert!(api.undo().unwrap());
        let restored = api.portfolio(as_of).unwrap();
        assert!(restored
            .positions
            .iter()
            .any(
                |position| position.security_id == btc.id.to_string() && position.quantity == "0,5"
            ));
        assert!(!restored
            .positions
            .iter()
            .any(|position| position.security_id == eth.id.to_string()));
        assert!(api.redo().unwrap());
        let redone = api.portfolio(as_of).unwrap();
        assert!(redone.positions.iter().any(
            |position| position.security_id == eth.id.to_string() && position.quantity == "0,1"
        ));
    }

    #[test]
    fn passive_income_calendar_and_yields_are_explicit() {
        let api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let passive = api.overview(period).unwrap().passive;
        assert_eq!(passive.trailing.minor, 320_000);
        assert_eq!(passive.forecast_12m.minor, 320_000);
        assert_eq!(passive.forecast_basis, "history");
        assert_eq!(passive.yield_on_cost.as_deref(), Some("12,9%"));
        assert_eq!(passive.current_yield.as_deref(), Some("11,9%"));
        assert!(passive.missing_fx.is_empty());

        let etf = passive
            .instruments
            .iter()
            .find(|item| item.name == "ETF globale azionario")
            .unwrap();
        assert_eq!(etf.trailing_income.minor, 182_000);
        assert_eq!(etf.yield_on_cost.as_deref(), Some("12,2%"));
        assert_eq!(etf.event_count, 4);
        let bond = passive
            .instruments
            .iter()
            .find(|item| item.name == "Obbligazione governativa")
            .unwrap();
        assert_eq!(bond.trailing_income.minor, 120_000);
        assert_eq!(bond.yield_on_cost.as_deref(), Some("12,2%"));
        assert_eq!(bond.event_count, 2);

        assert_eq!(passive.calendar.len(), 15);
        assert_eq!(
            passive
                .calendar
                .iter()
                .filter(|item| item.scheduled)
                .count(),
            5
        );
        assert!(passive
            .calendar
            .iter()
            .any(|item| item.label == "Affitto garage"
                && item.kind == "rent"
                && item.gross.minor == 35_000));
        assert_eq!(passive.calendar.first().unwrap().date, "2025-12-15");
        assert_eq!(passive.calendar.last().unwrap().date, "2027-11-15");
    }

    #[test]
    fn passive_income_is_empty_without_history_and_without_income() {
        let mut api = demo_api();
        let quiet = Security::new("Fondo senza proventi", SecurityKind::Fund, Currency::EUR);
        api.store.insert_security(&quiet).unwrap();
        api.store
            .insert_lot(&Lot::new(
                quiet.id,
                api.store
                    .accounts_of_kind(AccountKind::SecurityHolding)
                    .unwrap()[0]
                    .id,
                Decimal::from(10),
                Decimal::from(100),
                Currency::EUR,
                NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
            ))
            .unwrap();

        let empty = api
            .overview(Period::month(2020, 1).unwrap())
            .unwrap()
            .passive;
        assert_eq!(empty.trailing.minor, 0);
        assert_eq!(empty.forecast_12m.minor, 0);
        assert!(empty.yield_on_cost.is_none());
        assert!(empty.calendar.is_empty());
        assert!(empty
            .instruments
            .iter()
            .all(|item| item.event_count == 0 && item.yield_on_cost.is_none()));

        let current = api
            .overview(Period::month(2026, 11).unwrap())
            .unwrap()
            .passive;
        let quiet = current
            .instruments
            .iter()
            .find(|item| item.name == "Fondo senza proventi")
            .unwrap();
        assert_eq!(quiet.trailing_income.minor, 0);
        assert!(quiet.yield_on_cost.is_none());
        assert!(quiet.current_yield.is_none());
        assert_eq!(quiet.event_count, 0);
    }

    #[test]
    fn passive_income_forecast_uses_entered_future_events_when_higher() {
        let mut api = demo_api();
        let etf = api
            .store
            .securities()
            .unwrap()
            .into_iter()
            .find(|security| security.name == "ETF globale azionario")
            .unwrap();
        let broker = api
            .store
            .accounts_of_kind(AccountKind::SecurityHolding)
            .unwrap()[0]
            .id;
        api.store
            .insert_income_event(&IncomeEvent {
                id: uuid::Uuid::now_v7(),
                security_id: Some(etf.id),
                account_id: broker,
                entry_id: None,
                kind: IncomeEventKind::Dividend,
                paid_on: NaiveDate::from_ymd_opt(2027, 6, 15).unwrap(),
                gross: Money::from_minor(500_000, Currency::EUR),
                memo: "Provento futuro straordinario".into(),
            })
            .unwrap();
        let passive = api
            .overview(Period::month(2026, 11).unwrap())
            .unwrap()
            .passive;
        assert_eq!(passive.forecast_12m.minor, 715_000, "2.150 + 5.000");
        assert_eq!(passive.forecast_basis, "scheduled");
        assert_eq!(passive.trailing.minor, 320_000, "lo storico non cambia");
    }

    #[test]
    fn wealth_time_machine_exposes_real_values_and_dated_valuations() {
        let api = demo_api();
        let wealth = api
            .wealth(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();
        assert_eq!(wealth.history.len(), 24);
        assert_eq!(wealth.as_of, "30/11/2026");
        let inflation = wealth.inflation.as_ref().expect("indice demo presente");
        assert_eq!(inflation.index, "104,6");
        assert_eq!(inflation.source, "demo");

        let first = wealth.history.first().unwrap();
        let last = wealth.history.last().unwrap();
        assert_eq!(last.date, "30/11/2026");
        assert_eq!(last.net.minor, wealth.net_worth.net.minor);
        assert_eq!(last.assets.minor, wealth.net_worth.assets.minor);
        assert_eq!(last.real_net.as_ref().unwrap().minor, last.net.minor);
        assert!(
            first.real_net.as_ref().unwrap().minor > first.net.minor,
            "gli euro del 2024 valgono più di quelli del 2026"
        );
        assert!(first.liquid.minor > 0);
        assert!(first.other_assets.minor > 0);

        let property = |point: &WealthHistoryPointDto| {
            point
                .asset_items
                .iter()
                .find(|asset| asset.label == "Casa di proprietà")
                .unwrap()
                .value
                .minor
        };
        assert!(property(last) > property(first));
        assert!(last
            .asset_items
            .iter()
            .any(|asset| asset.kind_label == "TFR" && asset.value.minor == 1_800_000));
        assert_eq!(
            last.asset_items.len(),
            wealth.assets.len(),
            "la voce selezionata ha le stesse valutazioni correnti"
        );
    }

    #[test]
    fn wealth_without_inflation_never_invents_real_values() {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([5_u8; 32])).unwrap();
        let opening = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        store
            .insert_account(&Account::new(
                AccountKind::Asset,
                "Conto",
                Currency::EUR,
                opening,
            ))
            .unwrap();
        let api = Api::new(store, Currency::EUR);
        let wealth = api
            .wealth(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();
        assert!(wealth.inflation.is_none());
        assert_eq!(wealth.history.len(), 24);
        assert!(
            wealth.history.iter().all(|point| point.real_net.is_none()),
            "senza CPI nessun valore reale viene dedotto"
        );
    }

    #[test]
    fn portfolio_allocation_uses_look_through_and_declares_ter_coverage() {
        let api = demo_api();
        let portfolio = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();
        assert_eq!(portfolio.allocation_groups.len(), 4);
        assert_eq!(portfolio.allocation, portfolio.allocation_groups[0].slices);
        let class = portfolio
            .allocation_groups
            .iter()
            .find(|group| group.dimension == "asset_class")
            .unwrap();
        assert_eq!(class.method, "diretto");
        assert!(class.slices.iter().any(|slice| slice.label == "Azioni"));
        assert!(class
            .slices
            .iter()
            .any(|slice| slice.label == "Obbligazioni"));

        let region = portfolio
            .allocation_groups
            .iter()
            .find(|group| group.dimension == "region")
            .unwrap();
        assert_eq!(region.method, "look-through");
        for label in ["Nord America", "Europa", "Asia", "Italia"] {
            assert!(
                region.slices.iter().any(|slice| slice.label == label),
                "manca {label} nell'area"
            );
        }
        let sector = portfolio
            .allocation_groups
            .iter()
            .find(|group| group.dimension == "sector")
            .unwrap();
        assert_eq!(sector.method, "look-through");
        assert!(sector
            .slices
            .iter()
            .any(|slice| slice.label == "Tecnologia"));
        assert!(sector
            .slices
            .iter()
            .any(|slice| slice.label == "Governativo"));

        assert_eq!(portfolio.concentration.positions, 2);
        let hhi = portfolio
            .concentration
            .hhi
            .replace(',', ".")
            .parse::<f64>()
            .unwrap();
        assert!(hhi > 0.0 && hhi < 1.0);
        assert!(
            portfolio
                .concentration
                .effective_positions
                .replace(',', ".")
                .parse::<f64>()
                .unwrap()
                > 1.0
        );
        let ter = portfolio
            .ter_summary
            .weighted
            .as_deref()
            .expect("TER demo presente")
            .trim_end_matches('%')
            .replace(',', ".")
            .parse::<f64>()
            .unwrap();
        assert!(
            ter > 0.0 && ter < 1.0,
            "TER ponderato in percentuale: {ter}"
        );
        assert!(portfolio.ter_summary.annual_cost.as_ref().unwrap().minor > 0);
        assert_ne!(portfolio.ter_summary.coverage, "100,0%");
        assert!(portfolio.missing_metadata.is_empty());
    }

    #[test]
    fn portfolio_allocation_marks_missing_region_and_sector_without_guessing() {
        let mut api = demo_api();
        let etf = api
            .store()
            .securities()
            .unwrap()
            .into_iter()
            .find(|security| security.name == "ETF globale azionario")
            .unwrap();
        let mut stripped = etf.clone();
        stripped.asset_class = None;
        stripped.region = None;
        stripped.sector = None;
        api.store_mut().update_security(&stripped).unwrap();
        api.store_mut()
            .replace_security_exposures(etf.id, &[])
            .unwrap();

        let portfolio = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();
        let class = portfolio
            .allocation_groups
            .iter()
            .find(|group| group.dimension == "asset_class")
            .unwrap();
        assert!(class.slices.iter().any(|slice| slice.label == "ETF"));
        let region = portfolio
            .allocation_groups
            .iter()
            .find(|group| group.dimension == "region")
            .unwrap();
        assert_eq!(region.method, "diretto");
        assert!(region
            .slices
            .iter()
            .any(|slice| slice.label == "Non classificato"));
        assert!(
            portfolio
                .missing_metadata
                .iter()
                .any(|item| item.contains("area geografica")),
            "la UI deve poter dire cosa manca"
        );
        assert!(portfolio
            .missing_metadata
            .iter()
            .any(|item| item.contains("settore")));
    }

    #[test]
    fn passive_income_converts_foreign_events_and_reports_missing_fx() {
        let mut api = demo_api();
        let usd = Security::new("Titolo USA", SecurityKind::Stock, Currency::USD);
        api.store.insert_security(&usd).unwrap();
        let broker = api
            .store
            .accounts_of_kind(AccountKind::SecurityHolding)
            .unwrap()[0]
            .id;
        api.store
            .insert_lot(&Lot::new(
                usd.id,
                broker,
                Decimal::from(10),
                Decimal::from(100),
                Currency::USD,
                NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
            ))
            .unwrap();
        api.store
            .upsert_fx(&cifra_domain::FxPoint {
                on: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
                base: Currency::USD,
                quote: Currency::EUR,
                value: Decimal::new(9, 1),
                source: "test".into(),
            })
            .unwrap();
        api.store
            .upsert_fx(&cifra_domain::FxPoint {
                on: NaiveDate::from_ymd_opt(2026, 6, 14).unwrap(),
                base: Currency::USD,
                quote: Currency::EUR,
                value: Decimal::new(9, 1),
                source: "test".into(),
            })
            .unwrap();
        api.store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: usd.id,
                on: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
                value: Decimal::from(110),
                currency: Currency::USD,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();
        api.store
            .insert_income_event(&IncomeEvent {
                id: uuid::Uuid::now_v7(),
                security_id: Some(usd.id),
                account_id: broker,
                entry_id: None,
                kind: IncomeEventKind::Dividend,
                paid_on: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
                gross: Money::from_minor(10_000, Currency::USD),
                memo: "Dividendo USA".into(),
            })
            .unwrap();

        let passive = api
            .overview(Period::month(2026, 11).unwrap())
            .unwrap()
            .passive;
        let position = passive
            .instruments
            .iter()
            .find(|item| item.name == "Titolo USA")
            .unwrap();
        assert_eq!(position.trailing_income.minor, 9_000, "100 USD × 0,9");
        assert_eq!(position.yield_on_cost.as_deref(), Some("10,0%"));
        assert_eq!(position.current_yield.as_deref(), Some("9,0%"));

        let missing = money_to_base(
            &api.store,
            Money::from_minor(1_000, Currency::GBP),
            Currency::EUR,
            NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        )
        .unwrap();
        assert!(missing.is_none());
    }

    #[test]
    fn benchmark_import_and_comparison_are_reproducible() {
        let mut api = demo_api();
        let imported = api
            .import_benchmark(&BenchmarkImportRequest {
                name: "Indice di prova".into(),
                currency: "EUR".into(),
                text: "Data;Valore\n2026-10-31;100\n2026-11-30;110\n".into(),
            })
            .unwrap();
        assert_eq!(imported.points, 2);
        assert_eq!(imported.first_date.as_deref(), Some("31/10/2026"));
        let comparison = api
            .compare_benchmark(&BenchmarkComparisonRequest {
                benchmark_id: imported.id.clone(),
                start: "2026-11-01".into(),
                end: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(comparison.name, "Indice di prova");
        assert_eq!(comparison.benchmark_return.as_deref(), Some("10,0%"));
        assert!(comparison.difference.is_some());
        assert_eq!(comparison.portfolio_start_value.currency, "EUR");

        // Reimportare lo stesso nome sostituisce la serie, senza duplicare
        // l'anagrafica del benchmark.
        let replaced = api
            .import_benchmark(&BenchmarkImportRequest {
                name: "indice di prova".into(),
                currency: "EUR".into(),
                text: "2026-10-31;100\n2026-11-30;105\n".into(),
            })
            .unwrap();
        assert_eq!(replaced.id, imported.id);
        assert_eq!(replaced.points, 2);
        assert_eq!(api.benchmarks().unwrap().len(), 1);
    }

    #[test]
    fn benchmark_comparison_reports_short_history_and_missing_fx() {
        let mut api = demo_api();
        let short = api
            .import_benchmark(&BenchmarkImportRequest {
                name: "Solo fine periodo".into(),
                currency: "EUR".into(),
                text: "2026-11-30;100\n".into(),
            })
            .unwrap();
        let error = api
            .compare_benchmark(&BenchmarkComparisonRequest {
                benchmark_id: short.id,
                start: "2026-11-01".into(),
                end: "2026-11-30".into(),
            })
            .unwrap_err();
        assert!(error.to_string().contains("benchmark senza una quotazione"));

        let usd = api
            .import_benchmark(&BenchmarkImportRequest {
                name: "Indice in dollari".into(),
                currency: "USD".into(),
                text: "2026-10-31;100\n2026-11-30;110\n".into(),
            })
            .unwrap();
        let converted = api
            .compare_benchmark(&BenchmarkComparisonRequest {
                benchmark_id: usd.id,
                start: "2026-11-01".into(),
                end: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(converted.currency, "USD");
        assert!(converted.benchmark_return.is_some());

        let gbp = api
            .import_benchmark(&BenchmarkImportRequest {
                name: "Indice senza cambio".into(),
                currency: "GBP".into(),
                text: "2026-10-31;100\n2026-11-30;110\n".into(),
            })
            .unwrap();
        let error = api
            .compare_benchmark(&BenchmarkComparisonRequest {
                benchmark_id: gbp.id,
                start: "2026-11-01".into(),
                end: "2026-11-30".into(),
            })
            .unwrap_err();
        assert!(error.to_string().contains("cambio mancante"));
    }

    #[test]
    fn exports_are_valid_files() {
        let api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let csv = api.export_ledger_csv(period).unwrap();
        assert!(csv.starts_with(&[0xEF, 0xBB, 0xBF]));
        assert!(String::from_utf8_lossy(&csv).contains("Data;Conto;Categoria"));
        let pdf = api.export_overview_pdf(period).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
    }

    #[test]
    fn report_exports_cover_month_quarter_and_year_in_pdf_and_xlsx() {
        let api = demo_api();
        for (period, label) in [
            ("2026-11", "novembre 2026"),
            ("2026-Q4", "quarto trimestre 2026"),
            ("2026", "2026"),
        ] {
            let pdf = api
                .export_report(&ReportExportRequest {
                    period: period.into(),
                    format: "pdf".into(),
                })
                .unwrap();
            let pdf_bytes = base64_decode(&pdf.content_base64).unwrap();
            assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
            assert!(pdf_bytes.ends_with(b"%%EOF\n"));
            assert_eq!(pdf.size, pdf_bytes.len() as u64);
            assert!(pdf.file_name.ends_with(".pdf"));
            assert!(String::from_utf8_lossy(&pdf_bytes).contains(label));

            let xlsx = api
                .export_report(&ReportExportRequest {
                    period: period.into(),
                    format: "xlsx".into(),
                })
                .unwrap();
            let xlsx_bytes = base64_decode(&xlsx.content_base64).unwrap();
            assert!(xlsx_bytes.starts_with(b"PK\x03\x04"));
            assert_eq!(xlsx.size, xlsx_bytes.len() as u64);
            assert!(xlsx.file_name.ends_with(".xlsx"));
            let workbook = String::from_utf8_lossy(&xlsx_bytes);
            assert!(workbook.contains("xl/worksheets/sheet1.xml"));
            assert!(workbook.contains(label));
        }
        assert!(api
            .export_report(&ReportExportRequest {
                period: "2026-Q5".into(),
                format: "pdf".into(),
            })
            .is_err());
        assert!(api
            .export_report(&ReportExportRequest {
                period: "2026-11".into(),
                format: "csv".into(),
            })
            .is_err());
    }

    #[test]
    fn demo_bundle_serialises_for_the_web_preview() {
        let bundle = demo_bundle(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()).unwrap();
        let json = serde_json::to_string(&bundle).unwrap();
        assert!(json.contains("\"overview\""));
        assert_eq!(bundle.periods.len(), 4);
        assert!(bundle.periods[0].overview.statement.total_expenses.minor > 0);
        assert!(bundle.periods[0].report.statement.total_expenses.minor > 0);
        assert_eq!(bundle.periods[0].report.comparison.label, "ottobre 2026");
        assert!(json.len() > 10000);
    }

    #[test]
    fn ledger_row_id_can_be_used_for_update_transaction() {
        let mut api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let row = api
            .ledger(period, None, usize::MAX)
            .unwrap()
            .into_iter()
            .find(|row| row.category == "Stipendio")
            .unwrap();
        let category = api
            .store()
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.name == "Stipendio")
            .unwrap()
            .id
            .to_string();
        api.update_transaction(&UpdateTransaction {
            id: row.id.clone(),
            date: "2026-11-27".into(),
            amount_minor: row.amount.minor,
            account_id: checking_account(&api),
            category_id: category,
            memo: row.memo.clone(),
            payee: "Prova ID scrittura".into(),
            splits: Vec::new(),
        })
        .unwrap();
        let updated = api
            .ledger(period, None, usize::MAX)
            .unwrap()
            .into_iter()
            .find(|entry| entry.id == row.id)
            .expect("la riga modificata resta nel registro");
        assert_eq!(updated.payee, "Prova ID scrittura");
    }

    fn checking_account(api: &Api) -> String {
        api.store()
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap()
            .id
            .to_string()
    }

    const CSV_IMPORT: &str = "Data;Importo;Descrizione;Beneficiario\n\
02/11/2026;-12,34;Bar Centrale;Caffè\n\
05/11/2026;2000,00;Stipendio novembre;ACME SpA\n\
12/11/2026;-55,50;Bolletta luce;Energia\n\
15/11/2026;non-un-importo;Riga rotta;Nessuno\n";

    #[test]
    fn import_preview_commit_and_second_pass_is_deduplicated() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let before = api.app_state().unwrap().entries;
        let preview = api
            .preview_import(&account, "estratto.csv", CSV_IMPORT, None)
            .unwrap();
        assert_eq!(preview.row_count, 4);
        assert_eq!(preview.rejected.len(), 1);
        assert_eq!(preview.new_count, 3);
        assert_eq!(preview.duplicate_count, 0);
        assert_eq!(preview.totals.income.minor, 200000);
        assert_eq!(preview.totals.expenses.minor, -6784);
        assert_eq!(preview.totals.balance.minor, 193216);

        let result = api
            .commit_import(&account, "estratto.csv", CSV_IMPORT, None, None)
            .unwrap();
        assert_eq!(result.imported, 3);
        assert_eq!(api.app_state().unwrap().entries, before + 3);
        let ledger = api
            .ledger(Period::month(2026, 11).unwrap(), None, 500)
            .unwrap();
        assert!(ledger.iter().any(|row| row.memo == "Bar Centrale"));
        assert!(ledger.iter().any(|row| row.memo == "Stipendio novembre"));

        let second = api
            .preview_import(&account, "estratto.csv", CSV_IMPORT, None)
            .unwrap();
        assert_eq!(second.new_count, 0);
        assert_eq!(second.duplicate_count, 3);
        let again = api
            .commit_import(&account, "estratto.csv", CSV_IMPORT, None, None)
            .unwrap();
        assert_eq!(again.imported, 0);
        assert_eq!(again.duplicates, 3);
        assert_eq!(api.app_state().unwrap().entries, before + 3);
    }

    #[test]
    fn import_profile_is_reused_from_a_non_standard_header() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let text = "Giorno;Causale;Valore\n\
02/11/2026;Pranzo di lavoro;-18,00\n\
03/11/2026;Rimborso;-5,00\n";
        let mapping = ImportMappingDto {
            format: "csv".into(),
            delimiter: ";".into(),
            date_format: "%d/%m/%Y".into(),
            decimal_comma: true,
            date: 0,
            amount: Some(2),
            debit: None,
            credit: None,
            description: 1,
            payee: None,
            invert_sign: false,
            skip_rows: 0,
            has_header: true,
        };
        api.commit_import(
            &account,
            "banca.csv",
            text,
            Some(&mapping),
            Some("Banca prova"),
        )
        .unwrap();
        let preview = api
            .preview_import(&account, "banca.csv", text, None)
            .unwrap();
        assert_eq!(preview.saved_profile.as_deref(), Some("Banca prova"));
        assert_eq!(preview.duplicate_count, 2);
        assert_eq!(preview.new_count, 0);
    }

    #[test]
    fn malformed_or_missing_columns_do_not_write_anything() {
        let api = demo_api();
        let account = checking_account(&api);
        let before = api.app_state().unwrap().entries;
        let broken = "Data;Importo\n02/11/2026;-10,00\n";
        let mapping = ImportMappingDto {
            format: "csv".into(),
            delimiter: ";".into(),
            date_format: "%d/%m/%Y".into(),
            decimal_comma: true,
            date: 0,
            amount: Some(1),
            debit: None,
            credit: None,
            description: 4,
            payee: None,
            invert_sign: false,
            skip_rows: 0,
            has_header: true,
        };
        let error = api
            .preview_import(&account, "rotto.csv", broken, Some(&mapping))
            .unwrap_err();
        assert!(error.to_string().contains("non esiste"));
        assert_eq!(api.app_state().unwrap().entries, before);

        let garbage = "questo non è un estratto conto\nsenza colonne";
        let error = api
            .preview_import(&account, "rotto.csv", garbage, None)
            .unwrap_err();
        assert!(
            error.to_string().contains("non esiste")
                || error.to_string().contains("formato non riconosciuto")
                || error.to_string().contains("nessun movimento")
        );
        assert_eq!(api.app_state().unwrap().entries, before);
    }

    const QIF_IMPORT: &str = "!Type:Bank\n\
D03/11/2026\n\
T-18,50\n\
PPanificio\n\
MPane e focaccia\n\
^\n\
D04/11/2026\n\
T1.250,00\n\
PBonifico cliente\n\
MFattura 42\n\
^\n\
D05/11/2026\n\
T\n\
PRiga senza importo\n\
^\n\
D06/11/2026\n\
T-7,20\n\
PEdicola\n\
MGiornale\n\
^\n";

    const OFX_IMPORT: &str = "OFXHEADER:100\nDATA:OFXSGML\nVERSION:102\n\n<OFX><BANKMSGSRSV1><STMTTRNRS><STMTRS><CURDEF>EUR<BANKTRANLIST>\n\
<STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261103<TRNAMT>-23.00<FITID>20261103001<NAME>Ristorante Da Nino</NAME><MEMO>Cena</MEMO></STMTTRN>\n\
<STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261105<FITID>20261105001<NAME>Riga senza importo</NAME><MEMO>Record incompleto</MEMO></STMTTRN>\n\
<STMTTRN><TRNTYPE>CREDIT<DTPOSTED>20261112<TRNAMT>350.00<FITID>20261112001<NAME>Rimborso assicurazione</NAME><MEMO>Pratica 77</MEMO></STMTTRN>\n\
</BANKTRANLIST></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>\n";

    fn balance_of(api: &Api, account_name: &str) -> i64 {
        bundle_for(api, NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap()
            .accounts
            .into_iter()
            .find(|account| account.name == account_name)
            .unwrap()
            .balance
            .minor
    }

    #[test]
    fn qif_and_ofx_preview_commit_and_reuse_profiles() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let before = api.app_state().unwrap().entries;

        let qif = api
            .preview_import(&account, "estratto.qif", QIF_IMPORT, None)
            .unwrap();
        assert_eq!(qif.format, "qif");
        assert_eq!(qif.row_count, 4);
        assert_eq!(qif.column_count, 4);
        assert_eq!(qif.new_count, 3);
        assert_eq!(qif.duplicate_count, 0);
        assert_eq!(qif.rejected_count, 1);
        assert!(qif.rejected[0].reason.contains("importo"));
        assert_eq!(qif.totals.income.minor, 125000);
        assert_eq!(qif.totals.expenses.minor, -2570);
        assert_eq!(qif.totals.balance.minor, 122430);

        let first = api
            .commit_import(
                &account,
                "estratto.qif",
                QIF_IMPORT,
                None,
                Some("QIF prova"),
            )
            .unwrap();
        assert_eq!(first.imported, 3);
        assert_eq!(api.app_state().unwrap().entries, before + 3);
        let qif_batch = api
            .import_batches()
            .unwrap()
            .into_iter()
            .find(|batch| batch.id == first.batch_id)
            .unwrap();
        assert_eq!(qif_batch.row_count, 4);

        let second = api
            .preview_import(&account, "estratto.qif", QIF_IMPORT, None)
            .unwrap();
        assert_eq!(second.saved_profile.as_deref(), Some("QIF prova"));
        assert_eq!(second.new_count, 0);
        assert_eq!(second.duplicate_count, 3);

        let ofx = api
            .preview_import(&account, "estratto.ofx", OFX_IMPORT, None)
            .unwrap();
        assert_eq!(ofx.format, "ofx");
        assert_eq!(ofx.row_count, 3);
        assert_eq!(ofx.column_count, 5);
        assert_eq!(ofx.new_count, 2);
        assert_eq!(ofx.rejected_count, 1);
        assert!(ofx.rejected[0].reason.contains("TRNAMT"));
        assert_eq!(ofx.totals.income.minor, 35000);
        assert_eq!(ofx.totals.expenses.minor, -2300);
        assert_eq!(ofx.totals.balance.minor, 32700);

        let ofx_result = api
            .commit_import(
                &account,
                "estratto.ofx",
                OFX_IMPORT,
                None,
                Some("OFX prova"),
            )
            .unwrap();
        assert_eq!(ofx_result.imported, 2);
        assert_eq!(api.app_state().unwrap().entries, before + 5);
        let ofx_batch = api
            .import_batches()
            .unwrap()
            .into_iter()
            .find(|batch| batch.id == ofx_result.batch_id)
            .unwrap();
        assert_eq!(ofx_batch.row_count, 3);

        let ofx_again = api
            .preview_import(&account, "estratto.ofx", OFX_IMPORT, None)
            .unwrap();
        assert_eq!(ofx_again.saved_profile.as_deref(), Some("OFX prova"));
        assert_eq!(ofx_again.new_count, 0);
        assert_eq!(ofx_again.duplicate_count, 2);
    }

    #[test]
    fn undo_import_batch_restores_ledger_balances_and_change_log() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let before_entries = api.app_state().unwrap().entries;
        let before_balance = balance_of(&api, "Conto corrente");
        let before_log = api.store().change_log_len().unwrap();

        let result = api
            .commit_import(
                &account,
                "estratto.qif",
                QIF_IMPORT,
                None,
                Some("QIF prova"),
            )
            .unwrap();
        assert_eq!(result.imported, 3);
        assert_ne!(balance_of(&api, "Conto corrente"), before_balance);
        assert!(api.store().change_log_len().unwrap() > before_log);
        let batches = api.import_batches().unwrap();
        let batch = batches
            .iter()
            .find(|batch| batch.id == result.batch_id)
            .unwrap();
        assert!(batch.undoable);
        assert_eq!(batch.status, "committed");

        let undone = api.undo_import(&result.batch_id).unwrap();
        assert_eq!(undone.removed, 3);
        assert_eq!(api.app_state().unwrap().entries, before_entries);
        assert_eq!(balance_of(&api, "Conto corrente"), before_balance);
        assert_eq!(api.store().change_log_len().unwrap(), before_log);
        let batches = api.import_batches().unwrap();
        let batch = batches
            .iter()
            .find(|batch| batch.id == result.batch_id)
            .unwrap();
        assert!(!batch.undoable);
        assert_eq!(batch.status, "undone");

        let second = api.undo_import(&result.batch_id).unwrap_err();
        assert!(matches!(second, ApiError::Conflict(_)));
        assert_eq!(api.app_state().unwrap().entries, before_entries);
        assert_eq!(balance_of(&api, "Conto corrente"), before_balance);
        assert_eq!(api.store().change_log_len().unwrap(), before_log);

        // L'impronta del batch annullato non deve bloccare una reimportazione.
        let preview = api
            .preview_import(&account, "estratto.qif", QIF_IMPORT, None)
            .unwrap();
        assert_eq!(preview.new_count, 3);
        assert_eq!(preview.duplicate_count, 0);
    }

    #[test]
    fn malformed_qif_and_ofx_write_nothing() {
        let api = demo_api();
        let account = checking_account(&api);
        let before_entries = api.app_state().unwrap().entries;
        let before_log = api.store().change_log_len().unwrap();
        let before_batches = api.import_batches().unwrap().len();

        let qif = "!Type:Bank\nD\nT\nPRiga senza data né importo\n^\n";
        let error = api
            .preview_import(&account, "rotto.qif", qif, None)
            .unwrap_err();
        assert!(error.to_string().contains("nessun movimento"));
        assert!(error.to_string().contains("senza data"));
        assert_eq!(api.app_state().unwrap().entries, before_entries);

        let ofx = "OFXHEADER:100\n<OFX><BANKMSGSRSV1></BANKMSGSRSV1></OFX>\n";
        let error = api
            .preview_import(&account, "rotto.ofx", ofx, None)
            .unwrap_err();
        assert!(error.to_string().contains("OFX"));
        assert_eq!(api.app_state().unwrap().entries, before_entries);
        assert_eq!(api.store().change_log_len().unwrap(), before_log);
        assert_eq!(api.import_batches().unwrap().len(), before_batches);
    }

    #[test]
    fn rules_are_validated_explained_and_editable() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let categories = api.store().categories().unwrap();
        let transport = categories
            .iter()
            .find(|category| category.name == "Trasporti")
            .unwrap();
        assert!(api.rules().unwrap().len() >= 5);

        let input = RuleInputDto {
            id: None,
            priority: 5,
            kind: "contains".into(),
            pattern: "benzina".into(),
            category_id: transport.id.to_string(),
            min_minor: None,
            max_minor: Some(0),
            enabled: true,
        };
        let rules = api.save_rule(&input).unwrap();
        let saved = rules.iter().find(|rule| rule.pattern == "benzina").unwrap();
        assert_eq!(saved.category_name, "Trasporti");

        let preview = api
            .preview_import(
                &account,
                "carburante.csv",
                "Data;Importo;Descrizione\n10/11/2026;-40,00;Benzina\n",
                None,
            )
            .unwrap();
        assert_eq!(preview.rows[0].category, "Trasporti");
        assert!(preview.rows[0]
            .category_reason
            .as_deref()
            .unwrap_or_default()
            .contains("benzina"));

        let leisure = categories
            .iter()
            .find(|category| category.name == "Svago")
            .unwrap();
        let mut higher_priority = input.clone();
        higher_priority.priority = 1;
        higher_priority.category_id = leisure.id.to_string();
        let priority_rules = api.save_rule(&higher_priority).unwrap();
        let priority_saved = priority_rules
            .iter()
            .find(|rule| rule.pattern == "benzina" && rule.priority == 1)
            .unwrap();
        let preview = api
            .preview_import(
                &account,
                "carburante.csv",
                "Data;Importo;Descrizione\n10/11/2026;-40,00;Benzina\n",
                None,
            )
            .unwrap();
        assert_eq!(preview.rows[0].category, "Svago");

        let mut disabled = higher_priority.clone();
        disabled.id = Some(priority_saved.id.clone());
        disabled.enabled = false;
        api.save_rule(&disabled).unwrap();
        let preview = api
            .preview_import(
                &account,
                "carburante.csv",
                "Data;Importo;Descrizione\n10/11/2026;-40,00;Benzina\n",
                None,
            )
            .unwrap();
        assert_eq!(preview.rows[0].category, "Trasporti");

        let mut edit = input.clone();
        edit.id = Some(saved.id.clone());
        edit.pattern = "carburante".into();
        let edited = api.save_rule(&edit).unwrap();
        assert!(edited.iter().any(|rule| rule.pattern == "carburante"));
        let preview = api
            .preview_import(
                &account,
                "carburante.csv",
                "Data;Importo;Descrizione\n10/11/2026;-40,00;Benzina\n",
                None,
            )
            .unwrap();
        assert_eq!(preview.rows[0].category, "—");
        assert!(preview.rows[0].category_reason.is_none());

        let mut invalid = input.clone();
        invalid.pattern = "   ".into();
        assert!(matches!(
            api.save_rule(&invalid).unwrap_err(),
            ApiError::Invalid(_)
        ));
        let mut invalid = input.clone();
        invalid.kind = "fuzzy".into();
        assert!(matches!(
            api.save_rule(&invalid).unwrap_err(),
            ApiError::Invalid(_)
        ));
        let mut invalid = input.clone();
        invalid.min_minor = Some(10);
        invalid.max_minor = Some(-10);
        assert!(matches!(
            api.save_rule(&invalid).unwrap_err(),
            ApiError::Invalid(_)
        ));
        let mut invalid = input.clone();
        invalid.category_id = uuid::Uuid::nil().to_string();
        assert!(matches!(
            api.save_rule(&invalid).unwrap_err(),
            ApiError::NotFound(_)
        ));
        let mut invalid = input.clone();
        invalid.id = Some(uuid::Uuid::nil().to_string());
        assert!(matches!(
            api.save_rule(&invalid).unwrap_err(),
            ApiError::NotFound(_)
        ));

        let remaining = api.delete_rule(&saved.id).unwrap();
        assert!(!remaining.iter().any(|rule| rule.id == saved.id));
        let remaining = api.delete_rule(&priority_saved.id).unwrap();
        assert!(!remaining.iter().any(|rule| rule.id == priority_saved.id));
        assert!(matches!(
            api.delete_rule(&saved.id).unwrap_err(),
            ApiError::NotFound(_)
        ));
    }

    #[test]
    fn reconciliation_tracks_checked_entries_atomically() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let request = ReconciliationRequest {
            account_id: account.clone(),
            start: "01/11/2026".into(),
            end: "30/11/2026".into(),
            statement_minor: None,
        };
        let first = api.reconciliation(&request).unwrap();
        assert!(!first.rows.is_empty());
        assert_eq!(
            first.book_balance.minor,
            first.opening.minor + first.movements.minor
        );
        assert_eq!(first.statement.minor, first.book_balance.minor);
        assert_eq!(first.difference.minor, first.movements.minor);
        assert_eq!(first.reconciled_count, 0);

        let row = first.rows[0].clone();
        let update = ReconciliationUpdateRequest {
            account_id: account.clone(),
            start: request.start.clone(),
            end: request.end.clone(),
            statement_minor: None,
            entry_ids: vec![row.id.clone()],
            reconciled: true,
        };
        let marked = api.set_reconciliation(&update).unwrap();
        assert_eq!(marked.reconciled_count, 1);
        assert_eq!(marked.reconciled.minor, row.amount.minor);
        assert_eq!(
            marked.difference.minor,
            marked.statement.minor - marked.opening.minor - row.amount.minor
        );
        let entry_id = cifra_domain::EntryId(uuid::Uuid::parse_str(&row.id).unwrap());
        assert_eq!(
            api.store().entry(entry_id).unwrap().unwrap().status,
            cifra_domain::EntryStatus::Reconciled
        );

        let all_ids: Vec<String> = first.rows.iter().map(|row| row.id.clone()).collect();
        let all = api
            .set_reconciliation(&ReconciliationUpdateRequest {
                entry_ids: all_ids.clone(),
                reconciled: true,
                ..update.clone()
            })
            .unwrap();
        assert_eq!(all.reconciled_count, all.rows.len());
        assert_eq!(all.difference.minor, 0);

        let cleared = api
            .set_reconciliation(&ReconciliationUpdateRequest {
                entry_ids: all_ids,
                reconciled: false,
                ..update.clone()
            })
            .unwrap();
        assert_eq!(cleared.reconciled_count, 0);
        assert_eq!(cleared.difference.minor, cleared.movements.minor);

        let foreign = ReconciliationUpdateRequest {
            entry_ids: vec![row.id.clone(), uuid::Uuid::nil().to_string()],
            reconciled: true,
            ..update.clone()
        };
        assert!(matches!(
            api.set_reconciliation(&foreign).unwrap_err(),
            ApiError::Invalid(_)
        ));
        assert_eq!(
            api.store().entry(entry_id).unwrap().unwrap().status,
            cifra_domain::EntryStatus::Cleared
        );

        let bad_account = ReconciliationRequest {
            account_id: uuid::Uuid::nil().to_string(),
            ..request.clone()
        };
        assert!(matches!(
            api.reconciliation(&bad_account).unwrap_err(),
            ApiError::NotFound(_)
        ));
        let bad_date = ReconciliationRequest {
            start: "31/02/2026".into(),
            ..request.clone()
        };
        assert!(matches!(
            api.reconciliation(&bad_date).unwrap_err(),
            ApiError::Invalid(_)
        ));
    }

    #[test]
    fn multi_currency_rates_conversions_and_base_currency_are_consistent() {
        let mut api = demo_api();
        let checking = checking_account(&api);
        let usd_id = api
            .create_account(&NewAccountDto {
                name: "Conto in dollari".into(),
                kind: "asset".into(),
                currency: "USD".into(),
                opened_on: Some("01/01/2026".into()),
            })
            .unwrap();
        let chf_id = api
            .create_account(&NewAccountDto {
                name: "Conto in franchi".into(),
                kind: "asset".into(),
                currency: "CHF".into(),
                opened_on: Some("01/01/2026".into()),
            })
            .unwrap();

        let state = api
            .save_fx_rate(&FxRateInputDto {
                date: "02/11/2026".into(),
                base: "EUR".into(),
                quote: "USD".into(),
                rate: "1,10".into(),
            })
            .unwrap();
        assert!(state
            .rates
            .iter()
            .any(|rate| rate.base == "EUR" && rate.quote == "USD" && rate.rate == "1.10"));

        let before = api
            .overview(Period::month(2026, 11).unwrap())
            .unwrap()
            .net_worth
            .net
            .minor;
        let source_before = api
            .store()
            .balance(
                AccountId(uuid::Uuid::parse_str(&checking).unwrap()),
                NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            )
            .unwrap();
        let conversion = api
            .convert_currency(&ConversionInputDto {
                date: "30/11/2026".into(),
                from_account_id: checking.clone(),
                to_account_id: usd_id.clone(),
                amount_minor: 10_000,
                rate: Some("1,0850".into()),
            })
            .unwrap();
        assert_eq!(conversion.from_amount.minor, 10_000);
        assert_eq!(conversion.to_amount.minor, 10_850);
        assert_eq!(conversion.rate, "1.0850");
        assert_eq!(
            api.store()
                .balance(
                    AccountId(uuid::Uuid::parse_str(&usd_id).unwrap()),
                    NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
                )
                .unwrap()
                .minor(),
            10_850
        );
        let source_after = api
            .store()
            .balance(
                AccountId(uuid::Uuid::parse_str(&checking).unwrap()),
                NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            )
            .unwrap();
        assert_eq!(source_after.minor(), source_before.minor() - 10_000);
        let after = api
            .overview(Period::month(2026, 11).unwrap())
            .unwrap()
            .net_worth
            .net
            .minor;
        assert_eq!(after, before, "la conversione non crea ricchezza");
        assert_eq!(
            api.store()
                .accounts_of_kind(AccountKind::Equity)
                .unwrap()
                .iter()
                .filter(|account| account.name.starts_with("Conversione"))
                .count(),
            2
        );

        api.set_base_currency("USD").unwrap();
        assert_eq!(api.app_state().unwrap().base_currency, "USD");
        let usd_bundle = bundle_for(&api, NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()).unwrap();
        assert_eq!(usd_bundle.state.base_currency, "USD");
        assert_eq!(usd_bundle.periods[0].overview.net_worth.net.currency, "USD");
        let usd = api
            .accounts(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap()
            .into_iter()
            .find(|account| account.id == usd_id)
            .unwrap();
        assert_eq!(usd.currency, "USD");
        assert_eq!(usd.converted_balance.unwrap().minor, 10_850);

        let missing = api
            .convert_currency(&ConversionInputDto {
                date: "02/11/2026".into(),
                from_account_id: checking.clone(),
                to_account_id: chf_id.clone(),
                amount_minor: 1_000,
                rate: None,
            })
            .unwrap_err();
        assert!(
            matches!(missing, ApiError::Invalid(message) if message.contains("tasso mancante"))
        );
        let zero = api
            .save_fx_rate(&FxRateInputDto {
                date: "02/11/2026".into(),
                base: "EUR".into(),
                quote: "CHF".into(),
                rate: "0".into(),
            })
            .unwrap_err();
        assert!(matches!(zero, ApiError::Invalid(_)));
        let negative = api
            .save_fx_rate(&FxRateInputDto {
                date: "02/11/2026".into(),
                base: "EUR".into(),
                quote: "CHF".into(),
                rate: "-1".into(),
            })
            .unwrap_err();
        assert!(matches!(negative, ApiError::Invalid(_)));
        let same = api
            .save_fx_rate(&FxRateInputDto {
                date: "02/11/2026".into(),
                base: "EUR".into(),
                quote: "EUR".into(),
                rate: "1".into(),
            })
            .unwrap_err();
        assert!(matches!(same, ApiError::Invalid(_)));
        let unknown = api
            .create_account(&NewAccountDto {
                name: "Conto ignoto".into(),
                kind: "asset".into(),
                currency: "XXX".into(),
                opened_on: None,
            })
            .unwrap_err();
        assert!(matches!(unknown, ApiError::Invalid(_)));
        let unknown_rate = api
            .save_fx_rate(&FxRateInputDto {
                date: "02/11/2026".into(),
                base: "EUR".into(),
                quote: "ZZZ".into(),
                rate: "1".into(),
            })
            .unwrap_err();
        assert!(matches!(unknown_rate, ApiError::Invalid(_)));
        let unknown_base = api.set_base_currency("ZZZ").unwrap_err();
        assert!(matches!(unknown_base, ApiError::Invalid(_)));
        let same_currency = api
            .convert_currency(&ConversionInputDto {
                date: "30/11/2026".into(),
                from_account_id: checking.clone(),
                to_account_id: checking.clone(),
                amount_minor: 100,
                rate: None,
            })
            .unwrap_err();
        assert!(
            matches!(same_currency, ApiError::Invalid(message) if message.contains("stessa valuta"))
        );
        let unknown_account = api
            .convert_currency(&ConversionInputDto {
                date: "30/11/2026".into(),
                from_account_id: checking.clone(),
                to_account_id: uuid::Uuid::nil().to_string(),
                amount_minor: 100,
                rate: Some("1,1".into()),
            })
            .unwrap_err();
        assert!(matches!(unknown_account, ApiError::NotFound(_)));
        let rounded = api
            .convert_currency(&ConversionInputDto {
                date: "30/11/2026".into(),
                from_account_id: checking.clone(),
                to_account_id: usd_id.clone(),
                amount_minor: 12_345,
                rate: Some("1,00555".into()),
            })
            .unwrap();
        assert_eq!(
            rounded.to_amount.minor, 12_414,
            "arrotondamento half-even al centesimo"
        );
        let null_conversion = api
            .convert_currency(&ConversionInputDto {
                date: "30/11/2026".into(),
                from_account_id: checking.clone(),
                to_account_id: usd_id,
                amount_minor: 1,
                rate: Some("0,001".into()),
            })
            .unwrap_err();
        assert!(matches!(null_conversion, ApiError::Invalid(message) if message.contains("nullo")));
        let rates_before = api.currency_state().unwrap().rates.len();
        let offline = api
            .fetch_ecb_rates_from(true, "http://127.0.0.1:1/ecb.xml")
            .unwrap_err();
        assert!(matches!(offline, ApiError::Network(_)));
        assert_eq!(
            api.currency_state().unwrap().rates.len(),
            rates_before,
            "un errore di rete non altera i tassi salvati"
        );
        let no_consent = api.fetch_ecb_rates(false).unwrap_err();
        assert!(matches!(no_consent, ApiError::Conflict(_)));
        let history_no_consent = api
            .fetch_yahoo_rates(false, "2026-01-01", "2026-12-31")
            .unwrap_err();
        assert!(matches!(history_no_consent, ApiError::Conflict(_)));
        let history_offline = api
            .fetch_yahoo_rates_from(true, "2026-01-01", "2026-12-31", "http://127.0.0.1:1/chart")
            .unwrap_err();
        assert!(matches!(history_offline, ApiError::Network(_)));
        assert_eq!(
            api.currency_state().unwrap().rates.len(),
            rates_before,
            "un errore Yahoo non altera i tassi salvati"
        );
    }

    #[test]
    fn split_transaction_balances_and_exposes_quotes_in_the_ledger() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let categories = api.store().categories().unwrap();
        let food = categories
            .iter()
            .find(|category| category.name == "Spesa alimentare")
            .unwrap();
        let transport = categories
            .iter()
            .find(|category| category.name == "Trasporti")
            .unwrap();
        let period = Period::month(2026, 11).unwrap();
        let transport_before = api
            .report(period)
            .unwrap()
            .statement
            .expenses
            .into_iter()
            .find(|category| category.name == "Trasporti")
            .map(|category| category.total.minor)
            .unwrap_or(0);
        let id = api
            .add_transaction(&NewTransaction {
                date: "20/11/2026".into(),
                amount_minor: -10_000,
                account_id: account.clone(),
                category_id: food.id.to_string(),
                memo: "Spesa divisa".into(),
                payee: "Supermercato".into(),
                splits: vec![
                    TransactionSplitInput {
                        category_id: food.id.to_string(),
                        amount_minor: -3_000,
                    },
                    TransactionSplitInput {
                        category_id: transport.id.to_string(),
                        amount_minor: -7_000,
                    },
                ],
            })
            .unwrap();
        let entry = api
            .store()
            .entry(cifra_domain::EntryId(uuid::Uuid::parse_str(&id).unwrap()))
            .unwrap()
            .unwrap();
        assert_eq!(entry.postings.len(), 3);
        assert_eq!(
            entry
                .postings
                .iter()
                .map(|posting| posting.amount.minor())
                .sum::<i64>(),
            0
        );
        let row = api
            .ledger(period, None, usize::MAX)
            .unwrap()
            .into_iter()
            .find(|row| row.id == id)
            .expect("la riga divisa resta nel registro");
        assert_eq!(row.splits.len(), 2);
        assert_eq!(
            row.splits
                .iter()
                .map(|split| split.amount.minor)
                .sum::<i64>(),
            -10_000
        );
        assert!(row
            .splits
            .iter()
            .any(|split| split.category == "Spesa alimentare"));
        assert!(row.splits.iter().any(|split| split.category == "Trasporti"));
        let report = api.report(period).unwrap();
        assert_eq!(
            report
                .statement
                .expenses
                .iter()
                .find(|category| category.name == "Trasporti")
                .map(|category| category.total.minor),
            Some(transport_before + 7_000)
        );
        assert!(api.undo().unwrap());
        assert!(api
            .store()
            .entry(cifra_domain::EntryId(uuid::Uuid::parse_str(&id).unwrap()))
            .unwrap()
            .is_none());
    }

    #[test]
    fn split_transaction_rejects_a_mismatched_total_without_writing() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let categories = api.store().categories().unwrap();
        let food = categories
            .iter()
            .find(|category| category.name == "Spesa alimentare")
            .unwrap();
        let transport = categories
            .iter()
            .find(|category| category.name == "Trasporti")
            .unwrap();
        let before = api
            .store()
            .entries(&cifra_store::EntryFilter {
                limit: Some(10_000),
                ..Default::default()
            })
            .unwrap()
            .len();
        let error = api
            .add_transaction(&NewTransaction {
                date: "20/11/2026".into(),
                amount_minor: -10_000,
                account_id: account,
                category_id: food.id.to_string(),
                memo: "Split errato".into(),
                payee: String::new(),
                splits: vec![
                    TransactionSplitInput {
                        category_id: food.id.to_string(),
                        amount_minor: -3_000,
                    },
                    TransactionSplitInput {
                        category_id: transport.id.to_string(),
                        amount_minor: -6_000,
                    },
                ],
            })
            .unwrap_err();
        assert!(matches!(error, ApiError::Invalid(message) if message.contains("somma")));
        assert_eq!(
            api.store()
                .entries(&cifra_store::EntryFilter {
                    limit: Some(10_000),
                    ..Default::default()
                })
                .unwrap()
                .len(),
            before
        );
    }

    #[test]
    fn update_transaction_can_turn_a_simple_entry_into_a_split_and_undo_it() {
        let mut api = demo_api();
        let account = checking_account(&api);
        let categories = api.store().categories().unwrap();
        let food = categories
            .iter()
            .find(|category| category.name == "Spesa alimentare")
            .unwrap();
        let transport = categories
            .iter()
            .find(|category| category.name == "Trasporti")
            .unwrap();
        let id = api
            .add_transaction(&NewTransaction {
                date: "20/11/2026".into(),
                amount_minor: -10_000,
                account_id: account.clone(),
                category_id: food.id.to_string(),
                memo: "Da dividere".into(),
                payee: "Negozio".into(),
                splits: Vec::new(),
            })
            .unwrap();
        api.update_transaction(&UpdateTransaction {
            id: id.clone(),
            date: "20/11/2026".into(),
            amount_minor: -10_000,
            account_id: account,
            category_id: food.id.to_string(),
            memo: "Diviso dopo".into(),
            payee: "Negozio".into(),
            splits: vec![
                TransactionSplitInput {
                    category_id: food.id.to_string(),
                    amount_minor: -4_000,
                },
                TransactionSplitInput {
                    category_id: transport.id.to_string(),
                    amount_minor: -6_000,
                },
            ],
        })
        .unwrap();
        let entry_id = cifra_domain::EntryId(uuid::Uuid::parse_str(&id).unwrap());
        assert_eq!(
            api.store().entry(entry_id).unwrap().unwrap().postings.len(),
            3
        );
        assert!(api.undo().unwrap());
        let restored = api.store().entry(entry_id).unwrap().unwrap();
        assert_eq!(restored.postings.len(), 2);
        assert_eq!(restored.postings[0].category_id, Some(food.id));
    }

    #[test]
    fn saved_filters_round_trip_and_validate_their_fields() {
        let mut api = demo_api();
        assert!(api.saved_ledger_filters().unwrap().is_empty());
        let saved = api
            .save_ledger_filter(&SavedLedgerFilterInput {
                id: None,
                name: "Spese alimentari".into(),
                kind: "expense".into(),
                search: "supermercato".into(),
                account: "Conto corrente".into(),
                category: "Spesa alimentare".into(),
                payee: String::new(),
                status: "cleared".into(),
                from: "2026-11-01".into(),
                to: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "Spese alimentari");
        let id = saved[0].id.clone();
        let updated = api
            .save_ledger_filter(&SavedLedgerFilterInput {
                id: Some(id.clone()),
                name: "Spese alimentari".into(),
                kind: "all".into(),
                search: String::new(),
                account: String::new(),
                category: String::new(),
                payee: String::new(),
                status: String::new(),
                from: String::new(),
                to: String::new(),
            })
            .unwrap();
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].kind, "all");
        assert!(api.delete_ledger_filter(&id).unwrap().is_empty());
        assert!(matches!(
            api.delete_ledger_filter(&id).unwrap_err(),
            ApiError::NotFound(_)
        ));
        let invalid = api
            .save_ledger_filter(&SavedLedgerFilterInput {
                id: None,
                name: String::new(),
                kind: "expense".into(),
                search: String::new(),
                account: String::new(),
                category: String::new(),
                payee: String::new(),
                status: String::new(),
                from: String::new(),
                to: String::new(),
            })
            .unwrap_err();
        assert!(matches!(invalid, ApiError::Invalid(_)));
    }

    #[test]
    fn saved_filters_survive_a_vault_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("filters.vault");
        let key = cifra_crypto::SecretKey::from_bytes([33_u8; 32]);
        let mut store = Store::create(&path, key.clone()).unwrap();
        seed_demo(&mut store).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        api.save_ledger_filter(&SavedLedgerFilterInput {
            id: None,
            name: "Da riaprire".into(),
            kind: "income".into(),
            search: "stipendio".into(),
            account: "Conto corrente".into(),
            category: String::new(),
            payee: String::new(),
            status: String::new(),
            from: String::new(),
            to: String::new(),
        })
        .unwrap();
        api.save().unwrap();
        drop(api);
        let reopened = Api::open(&path, key, Currency::EUR).unwrap();
        let filters = reopened.saved_ledger_filters().unwrap();
        assert_eq!(filters.len(), 1);
        assert_eq!(filters[0].name, "Da riaprire");
        assert_eq!(filters[0].kind, "income");
    }

    #[test]
    fn amount_input_uses_the_rust_expression_parser() {
        let api = demo_api();
        let parsed = api
            .parse_amount(&AmountParseRequest {
                text: "=120+45,5".into(),
                currency: "EUR".into(),
            })
            .unwrap();
        assert_eq!(parsed.minor, 16_550);
        let plain = api
            .parse_amount(&AmountParseRequest {
                text: "1.234,56".into(),
                currency: "EUR".into(),
            })
            .unwrap();
        assert_eq!(plain.minor, 123_456);
        assert!(api
            .parse_amount(&AmountParseRequest {
                text: "=1/0".into(),
                currency: "EUR".into(),
            })
            .is_err());
    }
}
