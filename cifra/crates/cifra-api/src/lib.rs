//! Superficie applicativa: DTO stabili, comandi e seed dimostrativo.
//!
//! Regola di ARCHITECTURE §8: **tutta** la logica finanziaria vive nei crate
//! Rust; il front-end riceve solo valori già calcolati e formattati. I tipi qui
//! sotto sono esportati in TypeScript con `tauri-specta` durante i test.

#![forbid(unsafe_code)]

mod seed;
pub use seed::seed_demo;
mod evolution;
pub use evolution::{
    net_worth_evolution, EvolutionMilestone, EvolutionMonth, EvolutionTotals, NetWorthEvolution,
    EVOLUTION_RULE, EVOLUTION_WINDOW_MONTHS,
};
mod mny_import;
pub use mny_import::MnyPreviewDto;
mod rendiconti_import;
pub use rendiconti_import::{RendicontiAccountDto, RendicontiPreviewDto};
pub mod security;
pub use security::SecurityVault;

use chrono::{Datelike, Days, Months, NaiveDate};
use cifra_crypto::{sha256, CryptoError};
use cifra_domain::Period;
use cifra_domain::{
    Account, AccountId, AccountKind, AllocationTarget, Cadence, Category, CategoryId, CategoryKind,
    CategoryRule, CostMethod, EntryStatus, ExposureDimension, FxPoint, IncomeEvent,
    IncomeEventKind, JournalEntry, Loan, Lot, LotDisposal, LotId, LotSplit, LotTransfer, Posting,
    PricePoint, RuleKind, Security, SecurityExposure, SecurityId, SecurityKind,
};
use cifra_engine as engine;
use cifra_import::{BankProfile, ColumnMap, Format};
use cifra_invest::{
    allocation as investment_allocation, allocation_report as invest_allocation, effective_n, hhi,
    real_value, rebalance_report, ter_cost, yield_on_cost,
};
use cifra_invest::{
    annual_tax::{annual_tax_report, ANNUAL_TAX_RULE},
    costs::{costs_report, CostAssumptions},
    realized::{realized_report, REALIZED_RULE},
    tax::bundled_year,
};
use cifra_invest::{
    bonds::{analyze_bond_ladder, BondPosition},
    lots::{dispose, DisposalOutcome, LotPosition},
    portfolio as invest_portfolio, PeriodPerformance, Position,
};
use cifra_market as market;
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_plan::{
    analyze_credits, analyze_mifid, analyze_pension, analyze_properties, analyze_vehicles,
    assess_coherence, mifid_input, profile_label, score_questionnaire, volatility_band,
    MifidAdequacy, MifidInstrument, MifidKnowledge, MifidObjective, MifidProfileInput,
    PropertyHoldingInput, PropertyPortfolioInput, PublicPensionEstimate, QuestionAnswer,
    PROFILE_DISCLAIMER, PROFILE_RULE, QUESTIONNAIRE_VERSION, QUESTIONS,
};
use cifra_report::{Report, Section, Table};
use cifra_store::{InvestorProfileResponse, Store, StoreError};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

fn sankey_dto(sankey: &engine::Sankey) -> SankeyDto {
    SankeyDto {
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

/// Un budget con stato e avanzamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct BudgetRowDto {
    pub category_id: String,
    pub name: String,
    pub budget: MoneyDto,
    pub carry: MoneyDto,
    pub available: MoneyDto,
    pub spent: MoneyDto,
    pub remaining: MoneyDto,
    /// Avanzamento localizzato (es. «96,0%»).
    pub usage: String,
    /// Avanzamento come numero 0..∞ per la riga sottile (dal motore).
    pub usage_ratio: f64,
    /// `within`, `warning` o `over`.
    pub state: String,
    pub state_label: String,
    pub months: u32,
    pub months_label: String,
    pub carry_over: bool,
    pub over: bool,
}

/// Avviso su un budget: superato o vicino al limite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BudgetAlertDto {
    pub category_id: String,
    pub name: String,
    pub state: String,
    pub state_label: String,
    /// Sforamento per «superato», residuo per «vicino al limite».
    pub amount: MoneyDto,
}

/// Un periodo effettivo del confronto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ComparisonPeriodDto {
    pub from: String,
    pub to: String,
    pub label: String,
    pub days: i64,
}

/// Una categoria con le somme dei due periodi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ComparisonRowDto {
    pub key: String,
    pub name: String,
    pub a: MoneyDto,
    pub b: MoneyDto,
    pub delta: MoneyDto,
    /// Differenza rispetto ad A in frazione; assente quando A è zero.
    pub percent: Option<f64>,
    pub percent_text: Option<String>,
    /// `both`, `new` (solo in B) o `gone` (solo in A).
    pub state: String,
    pub state_label: String,
}

/// Confronto fra due periodi sull'intera base movimenti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ComparisonDto {
    pub a: ComparisonPeriodDto,
    pub b: ComparisonPeriodDto,
    pub mode: String,
    pub rows: Vec<ComparisonRowDto>,
    pub total_a: MoneyDto,
    pub total_b: MoneyDto,
    pub delta: MoneyDto,
    pub percent: Option<f64>,
    pub percent_text: Option<String>,
    pub new_count: u32,
    pub gone_count: u32,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ComparisonRequest {
    pub from: String,
    pub to: String,
    /// `previous`, `year` o `custom`.
    pub mode: String,
    /// Solo per `custom`: intervallo di confronto esplicito.
    pub from_b: Option<String>,
    pub to_b: Option<String>,
}

/// Un periodo della tendenza del risparmio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct SavingsPointDto {
    pub from: String,
    pub to: String,
    pub label: String,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub saved: MoneyDto,
    /// Risparmio sulle entrate in frazione; assente senza entrate positive.
    pub rate: Option<f64>,
    pub rate_text: Option<String>,
}

/// Risparmio del periodo, riserva disponibile e tendenza dei periodi precedenti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct SavingsDto {
    pub from: String,
    pub to: String,
    pub label: String,
    pub days: i64,
    /// Periodi della tendenza, riferimento compreso.
    pub months: usize,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub saved: MoneyDto,
    pub rate: Option<f64>,
    pub rate_text: Option<String>,
    /// Liquidità a fine periodo: la riserva disponibile.
    pub reserve: MoneyDto,
    /// Uscite medie per mese di calendario nel periodo scelto.
    pub monthly_expenses: MoneyDto,
    /// Mesi di spesa coperti dalla riserva; assente senza uscite.
    pub emergency_months: Option<f64>,
    pub emergency_text: Option<String>,
    pub trend: Vec<SavingsPointDto>,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SavingsRequest {
    pub from: String,
    pub to: String,
    /// Periodi della tendenza, riferimento compreso (1–24, default 12).
    #[serde(default = "default_savings_months")]
    pub months: usize,
}

fn default_savings_months() -> usize {
    12
}

/// Un mese della previsione di cassa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct CashflowMonthDto {
    /// Primo giorno del mese, ISO.
    pub month: String,
    pub label: String,
    pub inflow: MoneyDto,
    pub outflow: MoneyDto,
    pub net: MoneyDto,
    /// Saldo di liquidità a fine mese.
    pub balance: MoneyDto,
    /// Saldo più basso toccato nel mese.
    pub low: MoneyDto,
    pub critical: bool,
}

/// Scadenza responsabile di un passaggio sotto la soglia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CashflowCauseDto {
    pub name: String,
    pub date: String,
    pub amount: MoneyDto,
}

/// Un mese in cui il saldo attraversa la soglia minima verso il basso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct CashflowCriticalDto {
    pub month: String,
    pub label: String,
    /// Giorno del primo passaggio sotto la soglia, ISO.
    pub date: String,
    pub balance: MoneyDto,
    pub causes: Vec<CashflowCauseDto>,
}

/// Previsione di cassa sui mesi successivi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct CashflowDto {
    pub as_of: String,
    pub from: String,
    pub to: String,
    pub months: u32,
    pub opening: MoneyDto,
    /// Soglia minima; assente senza uscite nel periodo di riferimento.
    pub threshold: Option<MoneyDto>,
    pub months_detail: Vec<CashflowMonthDto>,
    pub closing: MoneyDto,
    pub inflow: MoneyDto,
    pub outflow: MoneyDto,
    pub critical: Vec<CashflowCriticalDto>,
    pub entries: u32,
    /// Dichiarazione esplicita quando la finestra non ha scadenze.
    pub missing: Option<String>,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CashflowRequest {
    pub from: String,
    pub to: String,
    /// Mesi previsti (1–24, default 12).
    #[serde(default = "default_cashflow_months")]
    pub months: u32,
}

fn default_cashflow_months() -> u32 {
    12
}

/// Una voce del calendario di scadenze e ricorrenze.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleEntryDto {
    pub id: String,
    /// Identificativo della voce in archivio (per modifiche e cancellazioni).
    pub item_id: String,
    pub name: String,
    pub date: String,
    pub amount: MoneyDto,
    pub cadence: String,
    pub cadence_label: String,
    pub kind: String,
    pub kind_label: String,
    pub state: String,
    pub state_label: String,
    pub category: Option<String>,
    /// `schedule` per una voce in archivio, `detected` per un abbonamento.
    pub source: String,
}

/// Un mese del calendario, anche quando è vuoto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleMonthDto {
    pub month: String,
    pub label: String,
    pub entries: Vec<ScheduleEntryDto>,
    pub total: MoneyDto,
}

/// Totale per tipo di scadenza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleKindTotalDto {
    pub kind: String,
    pub kind_label: String,
    pub total: MoneyDto,
    pub count: u32,
}

/// Calendario di scadenze e ricorrenze.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleDto {
    /// Data di riferimento degli stati di imminenza.
    pub as_of: String,
    pub from: String,
    pub to: String,
    pub months: u32,
    pub horizon_days: i64,
    pub entries: Vec<ScheduleEntryDto>,
    pub months_detail: Vec<ScheduleMonthDto>,
    pub kind_totals: Vec<ScheduleKindTotalDto>,
    pub total: MoneyDto,
    pub overdue: u32,
    pub due: u32,
    pub future: u32,
    /// Regola con cui il motore assegna il tipo.
    pub kind_rule: String,
    /// Regola con cui il motore rileva gli abbonamenti.
    pub detection_rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleRequest {
    pub from: String,
    pub months: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleSetRequest {
    pub name: String,
    pub amount: MoneyDto,
    pub next_on: String,
    /// `once`, `weekly`, `monthly`, `quarterly` o `yearly`.
    pub cadence: String,
    /// Se assente, il motore usa il primo conto patrimoniale.
    pub account_id: Option<String>,
    pub category_id: Option<String>,
    pub automatic: bool,
    /// Periodo da restituire dopo la modifica.
    pub from: String,
    pub months: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleDeleteRequest {
    pub id: String,
    pub from: String,
    pub months: u32,
}

/// Una scadenza dentro l'orizzonte dell'Agenda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaDueDto {
    pub id: String,
    pub name: String,
    pub date: String,
    pub amount: MoneyDto,
    /// Giorni da `as_of`: negativo se la voce è scaduta.
    pub days: i64,
    pub kind: String,
    pub kind_label: String,
    pub cadence: String,
    pub cadence_label: String,
    pub state: String,
    pub state_label: String,
    pub category: Option<String>,
    pub source: String,
}

/// Conto con movimenti non riconciliati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaAccountDto {
    pub id: String,
    pub name: String,
    pub unreconciled: u32,
    /// Data dell'ultimo movimento non riconciliato.
    pub last: Option<String>,
}

/// Import rimasto in bozza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaImportDto {
    pub id: String,
    pub source: String,
    pub rows: u32,
    pub imported_on: String,
}

/// Prezzo o cambio più vecchio della soglia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaStaleDto {
    pub kind: String,
    pub label: String,
    pub date: String,
    pub days: i64,
}

/// Conteggi dell'Agenda, già fatti dal motore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaCountsDto {
    pub due: u32,
    pub overdue: u32,
    pub due_soon: u32,
    pub due_later: u32,
    pub accounts: u32,
    pub imports: u32,
    pub stale: u32,
}

/// Azioni fiscali: l'Agenda dichiara l'assenza del calendario invece di
/// mostrare una sezione vuota senza spiegazione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaFiscalDto {
    pub available: bool,
    pub note: String,
}

/// L'Agenda del giorno: cosa scade, cosa resta da riconciliare, cosa è in
/// bozza e quali dati sono vecchi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaDto {
    pub as_of: String,
    pub horizon_days: i64,
    pub stale_after_days: i64,
    pub counts: AgendaCountsDto,
    pub due: Vec<AgendaDueDto>,
    pub accounts: Vec<AgendaAccountDto>,
    pub imports: Vec<AgendaImportDto>,
    pub stale: Vec<AgendaStaleDto>,
    pub fiscal: AgendaFiscalDto,
    /// Sezioni senza nulla da fare, dichiarate dal motore.
    pub missing: Vec<String>,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AgendaRequest {
    pub as_of: String,
}

/// Riepilogo dei budget di una finestra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct BudgetDto {
    pub start: String,
    pub end: String,
    pub window: String,
    pub window_label: String,
    pub months: u32,
    pub rows: Vec<BudgetRowDto>,
    pub budget_total: MoneyDto,
    pub carry_total: MoneyDto,
    pub available_total: MoneyDto,
    pub spent_total: MoneyDto,
    pub remaining_total: MoneyDto,
    pub within: u32,
    pub warning: u32,
    pub over: u32,
    pub alerts: Vec<BudgetAlertDto>,
    /// Soglia di attenzione dichiarata dal motore.
    pub warning_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BudgetRequest {
    pub start: String,
    pub end: String,
    /// `monthly` o `annual`.
    pub window: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BudgetSetRequest {
    pub category_id: String,
    pub period_start: String,
    pub months: u32,
    pub amount: MoneyDto,
    pub carry_over: bool,
    /// Periodo della pagina da restituire dopo la modifica.
    pub start: String,
    pub end: String,
    pub window: String,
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

/// Conteggio e totale di un tipo di osservazione.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct InsightKindTotalDto {
    /// `subscription`, `anomaly` o `concentration`.
    pub kind: String,
    pub count: u32,
    pub total: MoneyDto,
}

/// Osservazioni visibili del periodo con conteggi, totali e silenziate.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct InsightsDto {
    pub from: String,
    pub to: String,
    pub label: String,
    pub items: Vec<InsightDto>,
    pub kinds: Vec<InsightKindTotalDto>,
    /// Somma degli importi medi degli abbonamenti: un mese di addebiti.
    pub subscriptions_monthly: MoneyDto,
    pub anomalies_total: MoneyDto,
    pub concentration_total: MoneyDto,
    pub total_amount: MoneyDto,
    pub total: u32,
    pub silenced: Vec<String>,
    /// Dichiarazione esplicita quando non c'è nulla da osservare.
    pub missing: Option<String>,
    pub rule: String,
}

/// Busta (obiettivo di spesa) con stato e versamenti calcolati dal motore.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EnvelopeDto {
    pub id: String,
    pub name: String,
    pub target: MoneyDto,
    pub allocated: MoneyDto,
    pub gap: MoneyDto,
    pub monthly: MoneyDto,
    /// Versamento mensile necessario per arrivare in tempo.
    pub required: MoneyDto,
    /// Importi in testo per il form di modifica, già formattati in Rust.
    pub target_input: String,
    pub allocated_input: String,
    pub monthly_input: String,
    pub target_on: String,
    /// Data in ISO per il campo data del form di modifica.
    pub target_on_input: String,
    pub months_left: i64,
    /// Avanzamento tra 0 e 1, per la barra.
    pub progress: f64,
    pub progress_label: String,
    /// `reached`, `on_track`, `behind` o `overdue`.
    pub status: String,
    pub status_label: String,
}

/// Buste alla data indicata: totali, copertura e regola.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EnvelopesDto {
    pub as_of: String,
    pub items: Vec<EnvelopeDto>,
    pub target_total: MoneyDto,
    pub allocated_total: MoneyDto,
    pub gap_total: MoneyDto,
    pub monthly_total: MoneyDto,
    pub required_total: MoneyDto,
    /// Riservato diviso obiettivo complessivo, tra 0 e 1.
    pub coverage: f64,
    pub coverage_label: String,
    /// Buste in ritardo o scadute.
    pub uncovered: u32,
    pub missing: Option<String>,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct EnvelopesRequest {
    pub as_of: String,
}

/// Creazione o modifica di una busta. Gli importi arrivano in testo e sono
/// analizzati in Rust: l'interfaccia non converte nulla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct EnvelopeSaveRequest {
    /// Identificativo della busta da modificare; assente per una nuova.
    pub id: Option<String>,
    pub name: String,
    pub target: String,
    pub allocated: String,
    pub monthly: String,
    pub target_on: String,
    pub as_of: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct EnvelopeDeleteRequest {
    pub id: String,
    pub as_of: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct InsightsRequest {
    pub from: String,
    pub to: String,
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

/// Chiave `app_meta` del confronto MiFID con i valori dichiarati dalla banca.
/// Vive nell'archivio (non nel webview), così sopravvive alla chiusura dell'app.
const MIFID_BANK_FIGURES_KEY: &str = "mifid.bank_figures";
const MAX_BANK_FIGURE_TEXT: usize = 40;

/// Chiave `app_meta` della configurazione FIRE. Persiste nello stesso archivio
/// cifrato delle altre preferenze, non nel `localStorage` del webview.
const FIRE_CONFIG_KEY: &str = "planning.fire_config";

/// Chiave `app_meta` delle assunzioni immobiliari. I valori degli immobili
/// restano quelli del vault; qui si salvano solo orizzonte, rivalutazione,
/// inflazione e i dati non presenti nelle voci patrimoniali.
const PROPERTY_CONFIG_KEY: &str = "planning.property_config";

/// Chiave `app_meta` della scala obbligazionaria automatica. Contiene solo le
/// scelte dell'utente; spese e patrimonio restano letti dal vault.
const BOND_LADDER_CONFIG_KEY: &str = "planning.bond_ladder_config";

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

/// Un'annotazione del quadro scritta dal motore: titolo breve e testo con le
/// cifre già formattate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct OverviewNoteDto {
    /// `top_expense`, `expense_share`, `net_worth_change`.
    pub kind: String,
    pub title: String,
    pub text: String,
}

/// Andamento del portafoglio nell'anno di calendario del periodo scelto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct OverviewYearDto {
    pub start: String,
    pub end: String,
    pub start_value: MoneyDto,
    pub end_value: MoneyDto,
    pub net_flows: MoneyDto,
    /// Rendimento dell'anno già in percentuale; `None` senza capitale iniziale.
    pub return_rate: Option<String>,
    /// Primo benchmark dell'archivio, se c'è: nome, rendimento e scostamento.
    pub benchmark_name: Option<String>,
    pub benchmark_return: Option<String>,
    pub difference: Option<String>,
    pub note: String,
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
    /// Vero quando il periodo non ha né entrate né uscite.
    pub empty: bool,
    /// Al massimo tre annotazioni automatiche, già scritte.
    pub annotations: Vec<OverviewNoteDto>,
    pub year: OverviewYearDto,
    /// Regola delle annotazioni, scritta nella colonna a margine.
    pub rule: String,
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

/// Selezione di righe del registro di cui il motore calcola la somma.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct LedgerSelectionRequest {
    /// Identificativi dei posting selezionati (una riga = un posting).
    pub posting_ids: Vec<String>,
}

/// Somma di una selezione, già formattata dal motore.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct LedgerSelectionDto {
    /// Righe del periodo effettivamente trovate.
    pub count: usize,
    /// Identificativi richiesti che non appartengono al periodo.
    pub missing: usize,
    /// Un totale per valuta, in ordine di codice: valute diverse non si sommano.
    pub totals: Vec<MoneyDto>,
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

/// Quota di uno strumento in un conto titoli alla data del registro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortfolioLineAccountDto {
    pub id: String,
    pub name: String,
    pub quantity: String,
}

/// Riga del registro del portafoglio: valore, costo, P/L e peso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortfolioLineDto {
    pub security_id: String,
    pub name: String,
    pub kind: String,
    pub kind_label: String,
    pub currency: String,
    pub accounts: Vec<PortfolioLineAccountDto>,
    pub quantity: String,
    pub average_cost: String,
    pub price: String,
    pub cost: MoneyDto,
    pub market_value: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    pub weight: String,
    pub priced: bool,
    pub price_on: Option<String>,
}

/// Scelta offerta da un filtro del registro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortfolioOptionDto {
    pub id: String,
    pub label: String,
}

/// Registro del portafoglio: righe, totali, scelte dei filtri e stati
/// (vuoto, limite) decisi dal motore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortfolioRegisterDto {
    pub as_of: String,
    pub base: String,
    pub lines: Vec<PortfolioLineDto>,
    pub accounts: Vec<PortfolioOptionDto>,
    pub kinds: Vec<PortfolioOptionDto>,
    pub currencies: Vec<PortfolioOptionDto>,
    pub total_value: MoneyDto,
    pub total_cost: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    /// Posizioni che rispettano i filtri, comprese quelle oltre il limite.
    pub matching: u32,
    pub limit: u32,
    pub truncated: bool,
    /// Dichiarazione di registro vuoto, del motore.
    pub empty: Option<String>,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortfolioRegisterRequest {
    pub as_of: String,
    pub account_id: Option<String>,
    pub kind: Option<String>,
    pub currency: Option<String>,
}

/// Anagrafica dello strumento nella scheda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardSecurityDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub kind_label: String,
    pub ticker: Option<String>,
    pub isin: Option<String>,
    pub currency: String,
    pub ter: Option<String>,
}

/// Posizione dello strumento alla data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardPositionDto {
    pub quantity: String,
    pub average_cost: String,
    pub price: String,
    pub price_on: Option<String>,
    pub priced: bool,
    pub cost: MoneyDto,
    pub market_value: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub weight: String,
}

/// Contributi: latente, realizzato per lotto e proventi incassati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardContributionsDto {
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    pub income: MoneyDto,
    pub total: MoneyDto,
}

/// Lotto aperto o chiuso con il suo realizzato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardLotDto {
    pub id: String,
    pub account: String,
    pub acquired_on: String,
    pub quantity_open: String,
    pub quantity_disposed: String,
    pub unit_cost: String,
    pub cost_currency: String,
    pub cost: MoneyDto,
    pub market_value: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    pub status: String,
}

/// Movimento ricostruito dai dati dello strumento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardMovementDto {
    pub on: String,
    pub kind: String,
    pub quantity: Option<String>,
    pub unit_price: Option<String>,
    pub amount: MoneyDto,
    pub memo: String,
}

/// Prezzo datato dello strumento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardPriceDto {
    pub on: String,
    pub value: String,
}

/// Scelta dello strumento nella scheda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardOptionDto {
    pub id: String,
    pub label: String,
}

/// Scheda completa di uno strumento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardDto {
    pub as_of: String,
    pub base: String,
    pub security: SecurityCardSecurityDto,
    pub position: SecurityCardPositionDto,
    pub contributions: SecurityCardContributionsDto,
    pub lots: Vec<SecurityCardLotDto>,
    pub movements: Vec<SecurityCardMovementDto>,
    pub prices: Vec<SecurityCardPriceDto>,
    /// Strumenti selezionabili, in ordine di nome.
    pub securities: Vec<SecurityCardOptionDto>,
    pub rule: String,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityCardRequest {
    pub security_id: String,
    pub as_of: String,
}

/// Una operazione titoli del registro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityOperationRowDto {
    pub id: String,
    pub on: String,
    pub kind: String,
    pub kind_label: String,
    pub security_id: String,
    pub security_name: String,
    pub security_currency: String,
    pub account: String,
    pub quantity: Option<String>,
    pub unit_price: Option<String>,
    pub ratio: Option<String>,
    pub amount: MoneyDto,
    pub fees: Option<MoneyDto>,
    pub memo: String,
    pub entry_id: Option<String>,
}

/// Registro delle operazioni del periodo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityOperationsDto {
    pub from: String,
    pub to: String,
    pub base: String,
    pub rows: Vec<SecurityOperationRowDto>,
    pub kinds: Vec<SecurityCardOptionDto>,
    pub accounts: Vec<SecurityCardOptionDto>,
    pub securities: Vec<SecurityCardOptionDto>,
    pub range: Option<String>,
    pub ranges: Vec<SecurityOperationsRangeDto>,
    pub matching: u32,
    pub limit: u32,
    pub truncated: bool,
    pub purchase_total: MoneyDto,
    pub sale_total: MoneyDto,
    pub income_total: MoneyDto,
    pub fees_total: MoneyDto,
    pub empty: Option<String>,
    pub rule: String,
    pub missing: Vec<String>,
}

/// Un lotto nel registro dei lotti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct LotRowDto {
    pub id: String,
    pub security_id: String,
    pub security_name: String,
    pub account: String,
    pub acquired_on: String,
    pub quantity_open: String,
    pub quantity_disposed: String,
    pub unit_cost: String,
    pub cost_currency: String,
    pub cost: MoneyDto,
    pub market_value: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    pub method: String,
    pub method_label: String,
    pub status: String,
    pub priced: bool,
}

/// Registro dei lotti (INV-3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct LotsRegisterDto {
    pub as_of: String,
    pub base: String,
    pub rows: Vec<LotRowDto>,
    pub accounts: Vec<SecurityCardOptionDto>,
    pub securities: Vec<SecurityCardOptionDto>,
    pub matching: u32,
    pub limit: u32,
    pub truncated: bool,
    pub open_count: u32,
    pub closed_count: u32,
    pub open_cost: MoneyDto,
    pub open_value: MoneyDto,
    pub unrealized_gain: MoneyDto,
    pub realized_gain: MoneyDto,
    pub empty: Option<String>,
    pub rule: String,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PerformanceAttributionDto {
    pub starting_value: MoneyDto,
    pub ending_value: MoneyDto,
    pub net_flows: MoneyDto,
    pub price_effect: MoneyDto,
    pub income: MoneyDto,
    pub fx_effect: MoneyDto,
    pub costs: MoneyDto,
    pub taxes: MoneyDto,
    pub residual: MoneyDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PerformanceBenchmarkDto {
    pub name: String,
    pub benchmark_return: Option<String>,
    pub difference: Option<String>,
    pub partial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PerformanceMonthDto {
    pub start: String,
    pub end: String,
    pub twr: Option<String>,
    pub benchmark_return: Option<String>,
    pub difference: Option<String>,
}

/// Report di performance del periodo (INV-4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PerformanceReportDto {
    pub from: String,
    pub to: String,
    pub base: String,
    pub start_value: MoneyDto,
    pub end_value: MoneyDto,
    pub net_flows: MoneyDto,
    pub income: MoneyDto,
    pub fees: MoneyDto,
    pub twr: Option<String>,
    pub twr_annualized: Option<String>,
    pub mwr: Option<String>,
    pub mwr_period: Option<String>,
    pub net_return: Option<String>,
    pub net_return_period: Option<String>,
    pub inflation: Option<String>,
    pub real_return: Option<String>,
    pub cost_impact: Option<String>,
    pub attribution: PerformanceAttributionDto,
    pub benchmark: Option<PerformanceBenchmarkDto>,
    pub periods: Vec<PerformanceMonthDto>,
    pub rule: String,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PerformanceRequest {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AllocationShareDto {
    pub label: String,
    pub value: MoneyDto,
    /// Frazione del totale, da 0 a 1, come decimale grezzo.
    pub weight: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AllocationDimensionDto {
    pub dimension: String,
    pub label: String,
    /// `diretto` oppure `look-through`.
    pub method: String,
    pub slices: Vec<AllocationShareDto>,
}

/// Allocazione alla data (INV-5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AllocationReportDto {
    pub as_of: String,
    pub base: String,
    pub total_value: MoneyDto,
    pub dimensions: Vec<AllocationDimensionDto>,
    pub concentration: ConcentrationDto,
    pub missing: Vec<String>,
    pub empty: bool,
    pub rule: String,
    pub issuer_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AllocationRequest {
    pub as_of: String,
}

/// INV-10 — Ribilanciamento: una riga per classe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RebalanceLineDto {
    pub label: String,
    pub current: MoneyDto,
    /// Frazione del totale, da 0 a 1, come decimale grezzo.
    pub current_weight: String,
    /// Peso target scelto dall'utente, da 0 a 1, come decimale grezzo.
    pub target_weight: String,
    pub target_now: MoneyDto,
    /// Scostamento in euro: `current − target_now` (positivo = sovrappeso).
    pub drift: MoneyDto,
    /// Scostamento in punti: `current_weight − target_weight`.
    pub drift_points: String,
    /// Scostamento assoluto oltre la soglia di 5 punti percentuali.
    pub flagged: bool,
    /// Quanto destinare del versamento a questa classe.
    pub add: MoneyDto,
    /// Peso dopo il versamento, da 0 a 1, come decimale grezzo.
    pub weight_after: String,
    /// Quanto comprare nel ribilanciamento completo.
    pub buy_full: MoneyDto,
    /// Quanto vendere nel ribilanciamento completo.
    pub sell_full: MoneyDto,
}

/// INV-10 — Peso target salvato per classe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RebalanceTargetDto {
    pub label: String,
    /// Peso da 0 a 1, come decimale grezzo.
    pub weight: String,
}

/// INV-10 — Ribilanciamento: scostamenti, versamento e completo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RebalanceDto {
    pub as_of: String,
    pub base: String,
    pub total_value: MoneyDto,
    pub total_after: MoneyDto,
    pub contribution: MoneyDto,
    pub lines: Vec<RebalanceLineDto>,
    pub targets: Vec<RebalanceTargetDto>,
    pub available_classes: Vec<String>,
    pub empty: bool,
    pub targets_missing: bool,
    pub rule: String,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RebalanceRequest {
    pub as_of: String,
    /// Versamento in euro, vuoto = zero; mai negativo.
    pub contribution: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RebalanceTargetInput {
    pub label: String,
    /// Peso da 0 a 1, come decimale grezzo (`"0,6"`).
    pub weight: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RebalanceTargetsSetRequest {
    pub as_of: String,
    pub contribution: String,
    pub targets: Vec<RebalanceTargetInput>,
}

/// INV-6 — Rischio: misure di mercato, concentrazione, copertura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskRequest {
    pub as_of: String,
}

/// Frazioni grezze (rendimento, volatilità): il client formatta soltanto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskMetricsDto {
    pub window_months: u32,
    pub samples: usize,
    pub mean_month: Option<String>,
    pub annual_mean: Option<String>,
    pub volatility: Option<String>,
    pub sharpe: Option<String>,
    pub max_drawdown: Option<String>,
    pub var95: Option<String>,
    pub cvar95: Option<String>,
    pub worst_month: Option<String>,
    pub worst_quarter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskStressDto {
    pub worst_month_loss: Option<MoneyDto>,
    pub worst_quarter_loss: Option<MoneyDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskPointDto {
    pub start: String,
    pub end: String,
    pub twr: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskConcentrationDto {
    pub dimension: String,
    pub label: String,
    pub top: Vec<AllocationShareDto>,
    pub hhi: String,
    pub effective: String,
    pub warning: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskCoverageDto {
    pub kind: String,
    pub label: String,
    pub need: MoneyDto,
    pub coverage: MoneyDto,
    pub gap: MoneyDto,
    /// `coperto`, `parziale` oppure `scoperto`.
    pub status: String,
    pub active_policies: u32,
    pub premium: MoneyDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct InsurancePolicyDto {
    pub id: String,
    pub kind: String,
    pub kind_label: String,
    pub insurer: String,
    pub capital: MoneyDto,
    pub premium: MoneyDto,
    pub starts_on: String,
    pub expires_on: Option<String>,
    pub active: bool,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RiskDto {
    pub as_of: String,
    pub base: String,
    pub value: MoneyDto,
    pub metrics: RiskMetricsDto,
    pub stress: RiskStressDto,
    pub series: Vec<RiskPointDto>,
    pub concentration: Vec<RiskConcentrationDto>,
    pub coverage: Vec<RiskCoverageDto>,
    pub policies: Vec<InsurancePolicyDto>,
    pub total_premium: MoneyDto,
    pub gaps: u32,
    pub missing: Vec<String>,
    pub empty: bool,
    pub rule: String,
    pub coverage_rule: String,
}

/// Salvataggio di una polizza: importi in testo analizzati dal motore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PolicySaveRequest {
    pub id: Option<String>,
    pub kind: String,
    pub insurer: String,
    pub capital: String,
    pub premium: String,
    pub starts_on: String,
    pub expires_on: Option<String>,
    pub note: String,
    pub as_of: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PolicyDeleteRequest {
    pub id: String,
    pub as_of: String,
}

/// INV-7 — Richiesta costi. Il rendimento lordo è una frazione in testo
/// («0.05» = 5 %): vuoto significa che l'utente non l'ha scelto e la sezione
/// impatto composto resta assente. Il versamento annuo è in testo come gli
/// importi dei form (virgola dei centesimi); vuoto = 0 €.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CostsRequest {
    pub as_of: String,
    pub gross_return: String,
    pub annual_contribution: String,
}

/// Una riga della tavola dei costi: strumento, valore, TER e costo annuo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CostLineDto {
    pub name: String,
    pub value: MoneyDto,
    /// TER grezzo come frazione («0.0020»); assente senza TER.
    pub ter: Option<String>,
    pub annual_cost: Option<MoneyDto>,
    pub covered: bool,
}

/// Impatto composto su un orizzonte: finali lordo e netto, drag e costo
/// semplice cumulato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CompoundImpactDto {
    pub years: u32,
    pub gross_final: MoneyDto,
    pub net_final: MoneyDto,
    pub drag: MoneyDto,
    pub simple_cumulative_cost: MoneyDto,
}

/// INV-7 — Costi: TER, commissioni, bollo e impatto composto. Le frazioni
/// grezze sono stringhe; le percentuali formattate restano al client solo
/// come testo già pronto (`coverage`, `ter_weighted`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CostsDto {
    pub as_of: String,
    pub base: String,
    pub total_value: MoneyDto,
    pub lines: Vec<CostLineDto>,
    /// TER medio ponderato solo sul valore coperto, assente senza TER.
    pub ter_weighted: Option<String>,
    pub ter_annual_cost: MoneyDto,
    /// Quota del portafoglio coperta da un TER, percentuale formattata.
    pub coverage: String,
    pub uncovered_value: MoneyDto,
    pub fees_annual: MoneyDto,
    pub fees_period_start: String,
    pub fees_period_end: String,
    pub fees_operations: u32,
    pub stamp_duty_base: MoneyDto,
    pub stamp_duty: Option<MoneyDto>,
    /// Aliquota del bollo grezza; assente senza regola verificata.
    pub stamp_duty_rate: Option<String>,
    /// `verified`, `unverified` oppure `missing`: stato della regola fiscale.
    pub stamp_duty_status: String,
    pub total_annual_cost: MoneyDto,
    pub total_is_partial: bool,
    /// Costo totale annuo noto / valore, frazione grezza; assente se nullo.
    pub annual_cost_rate: Option<String>,
    pub impact: Vec<CompoundImpactDto>,
    pub impact_absent_reason: Option<String>,
    pub missing: Vec<String>,
    pub empty: Option<String>,
    pub rule: String,
}

/// Costruisce il report di ribilanciamento (INV-10) dal motore.
fn rebalance_dto(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    contribution: Money,
) -> Result<RebalanceDto, ApiError> {
    let report = rebalance_report(store, as_of, base, contribution)?;
    Ok(RebalanceDto {
        as_of: format_date(report.as_of),
        base: report.base.code().to_string(),
        total_value: MoneyDto::from(&report.total_value),
        total_after: MoneyDto::from(&report.total_after),
        contribution: MoneyDto::from(&report.contribution),
        lines: report
            .lines
            .into_iter()
            .map(|line| RebalanceLineDto {
                label: line.label,
                current: MoneyDto::from(&line.current),
                current_weight: line.current_weight.to_string(),
                target_weight: line.target_weight.to_string(),
                target_now: MoneyDto::from(&line.target_now),
                drift: MoneyDto::from(&line.drift),
                drift_points: line.drift_points.to_string(),
                flagged: line.flagged,
                add: MoneyDto::from(&line.add),
                weight_after: line.weight_after.to_string(),
                buy_full: MoneyDto::from(&line.buy_full),
                sell_full: MoneyDto::from(&line.sell_full),
            })
            .collect(),
        targets: report
            .targets
            .into_iter()
            .map(|target| RebalanceTargetDto {
                label: target.label,
                weight: target.weight.to_string(),
            })
            .collect(),
        available_classes: report.available_classes,
        empty: report.empty,
        targets_missing: report.targets_missing,
        rule: report.rule.to_string(),
        missing: report.missing,
    })
}

/// Versamento in euro: testo vuoto = zero; negativo rifiutato. Accetta il
/// formato italiano con punto delle migliaia e virgola dei centesimi.
fn parse_contribution(text: &str, base: Currency) -> Result<Money, ApiError> {
    if text.trim().is_empty() {
        Ok(Money::zero(base))
    } else {
        parse_envelope_money(text, "versamento", base)
    }
}

/// Valida i pesi target: almeno uno, etichette non vuote e uniche, pesi
/// fra 0 (escluso) e 1, somma 1 con tolleranza 0,001 (stessa del motore).
fn parse_rebalance_targets(
    inputs: &[RebalanceTargetInput],
) -> Result<Vec<AllocationTarget>, ApiError> {
    if inputs.is_empty() {
        return Err(ApiError::Invalid("serve almeno un target".into()));
    }
    let mut targets = Vec::with_capacity(inputs.len());
    let mut total = Decimal::ZERO;
    for input in inputs {
        let label = input.label.trim();
        if label.is_empty() {
            return Err(ApiError::Invalid(
                "la classe del target non può essere vuota".into(),
            ));
        }
        if targets
            .iter()
            .any(|target: &AllocationTarget| target.label == label)
        {
            return Err(ApiError::Invalid(format!(
                "target duplicato per la classe: {label}"
            )));
        }
        let weight = parse_decimal_text(&input.weight, "peso target")?;
        if weight <= Decimal::ZERO || weight > Decimal::ONE {
            return Err(ApiError::Invalid(format!(
                "il peso target di {label} deve essere maggiore di 0 e al massimo 1"
            )));
        }
        total += weight;
        targets.push(AllocationTarget::new(label, weight));
    }
    if (total - Decimal::ONE).abs() > Decimal::new(1, 3) {
        return Err(ApiError::Invalid(
            "la somma dei pesi target deve essere 1".into(),
        ));
    }
    Ok(targets)
}

/// Costruisce il report di rischio: mercato e concentrazione dal motore degli
/// investimenti, copertura dai bisogni dell'archivio e dalle polizze.
fn risk_dto(store: &Store, as_of: NaiveDate, base: Currency) -> Result<RiskDto, ApiError> {
    let market = cifra_invest::risk::market_risk(store, as_of, base)?;
    let expenses = engine::expenses_overview(store, as_of, 12, base)?;
    let mut debts = Money::zero(base);
    for loan in store.loans()? {
        let plan =
            cifra_plan::amortize(loan.principal, loan.annual_rate, loan.months, loan.start_on)?;
        let position = cifra_plan::debt_position(&plan, as_of)?;
        if !position.closed {
            debts = debts.checked_add(position.outstanding)?;
        }
    }
    let policies = store.policies()?;
    let coverage =
        cifra_plan::coverage_report(as_of, base, expenses.essential_total, debts, &policies)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
    Ok(RiskDto {
        as_of: format_date(market.as_of),
        base: market.base.code().to_string(),
        value: MoneyDto::from(&market.value),
        metrics: RiskMetricsDto {
            window_months: market.metrics.window_months,
            samples: market.metrics.samples,
            // Frazioni grezze, come i pesi: la formattazione è del client.
            mean_month: market.metrics.mean_month.map(|value| value.to_string()),
            annual_mean: market.metrics.annual_mean.map(|value| value.to_string()),
            volatility: market.metrics.volatility.map(|value| value.to_string()),
            sharpe: market.metrics.sharpe.map(|value| value.to_string()),
            max_drawdown: market.metrics.max_drawdown.map(|value| value.to_string()),
            var95: market.metrics.var95.map(|value| value.to_string()),
            cvar95: market.metrics.cvar95.map(|value| value.to_string()),
            worst_month: market.metrics.worst_month.map(|value| value.to_string()),
            worst_quarter: market.metrics.worst_quarter.map(|value| value.to_string()),
        },
        stress: RiskStressDto {
            worst_month_loss: market.stress.worst_month_loss.as_ref().map(MoneyDto::from),
            worst_quarter_loss: market
                .stress
                .worst_quarter_loss
                .as_ref()
                .map(MoneyDto::from),
        },
        series: market
            .series
            .into_iter()
            .map(|point| RiskPointDto {
                start: format_date(point.start),
                end: format_date(point.end),
                twr: point.twr.to_string(),
            })
            .collect(),
        concentration: market
            .concentration
            .into_iter()
            .map(|dimension| RiskConcentrationDto {
                dimension: dimension.key.into(),
                label: dimension.label.into(),
                top: dimension
                    .top
                    .into_iter()
                    .map(|slice| AllocationShareDto {
                        label: slice.label,
                        value: MoneyDto::from(&slice.value),
                        weight: slice.weight.to_string(),
                    })
                    .collect(),
                hhi: dimension.hhi.to_string(),
                effective: dimension.effective.to_string(),
                warning: dimension.warning,
            })
            .collect(),
        coverage: coverage
            .needs
            .into_iter()
            .map(|need| RiskCoverageDto {
                kind: need.kind.key().into(),
                label: need.kind.label_it().into(),
                need: MoneyDto::from(&need.need),
                coverage: MoneyDto::from(&need.coverage),
                gap: MoneyDto::from(&need.gap),
                status: need.status.into(),
                active_policies: need.active_policies,
                premium: MoneyDto::from(&need.premium),
            })
            .collect(),
        policies: policies
            .iter()
            .map(|policy| InsurancePolicyDto {
                id: policy.id.to_string(),
                kind: policy.kind.key().into(),
                kind_label: policy.kind.label_it().into(),
                insurer: policy.insurer.clone(),
                capital: MoneyDto::from(&policy.capital),
                premium: MoneyDto::from(&policy.premium),
                starts_on: format_date(policy.starts_on),
                expires_on: policy.expires_on.map(format_date),
                active: policy.is_active_on(as_of),
                note: policy.note.clone(),
            })
            .collect(),
        total_premium: MoneyDto::from(&coverage.total_premium),
        gaps: coverage.gaps,
        missing: market.missing,
        empty: market.empty && policies.is_empty(),
        rule: market.rule.to_string(),
        coverage_rule: coverage.rule.to_string(),
    })
}

/// Posizioni del portafoglio alla data come strumenti MiFID: valore, peso e
/// classificazione di rischio dichiarata. Condiviso da `mifid_adequacy` e
/// `profile`: una sola classificazione, due letture.
fn mifid_instruments(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<Vec<MifidInstrument>, ApiError> {
    let summary = invest_portfolio::portfolio(store, as_of, base)?;
    let securities = store.securities()?;
    let by_id = securities
        .iter()
        .map(|security| (security.id, security))
        .collect::<HashMap<_, _>>();
    Ok(summary
        .positions
        .iter()
        .map(|position| {
            let security = by_id.get(&position.security_id).copied();
            let (risk_class, risk_source, unclassified_reason, asset_class) =
                mifid_instrument_risk(security);
            MifidInstrument {
                name: position.name.clone(),
                kind_label: security_kind_label(position.kind).to_string(),
                asset_class,
                market_value: position.market_value,
                weight: position.weight,
                risk_class,
                risk_source,
                unclassified_reason,
            }
        })
        .collect())
}

/// INV-11 — Costruisce il profilo da una richiesta già validata nella
/// versione del questionario: punteggi, livello MiFID, coerenza con
/// volatilità e allocazione effettive. Non salva nulla.
fn profile_dto(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    request: &ProfileRequest,
) -> Result<ProfileDto, ApiError> {
    if request.questionnaire_version != QUESTIONNAIRE_VERSION {
        return Err(ApiError::Invalid(format!(
            "versione del questionario non supportata: {}; usare {}",
            request.questionnaire_version, QUESTIONNAIRE_VERSION
        )));
    }
    let answers: Vec<QuestionAnswer> = request
        .answers
        .iter()
        .map(|answer| QuestionAnswer::new(answer.question_id.clone(), answer.option_index))
        .collect();
    let scores = score_questionnaire(&answers)?;
    let net_worth = parse_money_text(&request.net_worth, "patrimonio netto", base)?;
    let annual_income = parse_money_text(&request.annual_income, "reddito annuo", base)?;
    let annual_expenses = parse_money_text(&request.annual_expenses, "spese annue", base)?;
    let liquidity_reserve =
        parse_money_text(&request.liquidity_reserve, "riserva di liquidità", base)?;
    let input = mifid_input(
        &scores,
        net_worth,
        annual_income,
        annual_expenses,
        liquidity_reserve,
    )?;
    let instruments = mifid_instruments(store, as_of, base)?;
    let report = analyze_mifid(&input, &instruments)?;

    let market = cifra_invest::risk::market_risk(store, as_of, base)?;
    let volatility = market.metrics.volatility;
    let allocation = invest_allocation::allocation_report(store, as_of, base)?;
    let equity_weight = allocation
        .dimensions
        .iter()
        .find(|dimension| dimension.key == "asset_class")
        .and_then(|dimension| {
            dimension
                .slices
                .iter()
                .find(|slice| slice.label == "Azioni")
                .map(|slice| slice.weight)
        });
    let target_equity = report
        .target_allocation
        .iter()
        .find(|row| row.label == "Azioni")
        .map(|row| row.target_weight)
        .unwrap_or(Decimal::ZERO);
    let coherence = assess_coherence(
        report.client_score,
        volatility,
        equity_weight,
        target_equity,
    );

    let mut missing = Vec::new();
    if volatility.is_none() {
        missing.push(
            "Volatilità non calcolabile: meno di 6 mesi di rendimenti nel portafoglio.".to_string(),
        );
    }
    if equity_weight.is_none() {
        missing.push(
            "Peso azionario non calcolabile: nessuna fetta «Azioni» nell'allocazione per classe."
                .to_string(),
        );
    }
    if !report.unclassified_weight.is_zero() {
        missing.push(format!(
            "Il {} del portafoglio non è classificato per il rischio.",
            percent(report.unclassified_weight)
        ));
    }
    if allocation.empty {
        missing.push("Nessuna posizione valorizzata: l'allocazione non è calcolabile.".to_string());
    }
    let (band_low, band_high) = volatility_band(report.client_score);
    let band = match band_high {
        Some(high) => format!("{}–{}", percent_rounded(band_low), percent_rounded(high)),
        None => format!("oltre {}", percent_rounded(band_low)),
    };

    Ok(ProfileDto {
        as_of: format_date(as_of),
        questionnaire_version: QUESTIONNAIRE_VERSION,
        questions: QUESTIONS
            .iter()
            .map(|question| ProfileQuestionDto {
                id: question.id.into(),
                dimension: question.dimension.key().into(),
                dimension_label: question.dimension.label_it().into(),
                text: question.text.into(),
                options: question
                    .options
                    .iter()
                    .map(|option| ProfileQuestionOptionDto {
                        text: option.text.into(),
                        points: option.points,
                    })
                    .collect(),
            })
            .collect(),
        dimensions: [&scores.capacity, &scores.propensity, &scores.knowledge]
            .iter()
            .map(|dimension| ProfileDimensionDto {
                key: dimension.key.into(),
                label: dimension.label.into(),
                points: dimension.points,
                max_points: dimension.max_points,
                score: dimension.score,
            })
            .collect(),
        objective_label: scores.objective.label_it().into(),
        objective_cap: scores.objective_cap,
        knowledge_level: scores.knowledge_level,
        profile_level: report.client_score,
        profile_label: profile_label(report.client_score).into(),
        volatility_band: band.clone(),
        coherence: ProfileCoherenceDto {
            volatility: volatility.map(percent_rounded),
            volatility_band: band,
            volatility_state: coherence.volatility.key().into(),
            volatility_text: coherence.volatility_text,
            equity_weight: equity_weight.map(percent_rounded),
            equity_target: percent_rounded(target_equity),
            equity_drift: coherence.equity_drift.map(percent_rounded),
            allocation_state: coherence.allocation.key().into(),
            outcome: coherence.outcome.key().into(),
            text: coherence.text,
        },
        client_score_raw: format_decimal(report.client_score_raw),
        client_components: report
            .client_components
            .into_iter()
            .map(|component| MifidScoreComponentDto {
                key: component.key,
                label: component.label,
                score: component.score,
                detail: component.detail,
            })
            .collect(),
        target_allocation: report
            .target_allocation
            .into_iter()
            .map(|row| MifidAllocationDto {
                label: row.label,
                current_weight: percent(row.current_weight),
                target_weight: percent(row.target_weight),
                current_value: MoneyDto::from(&row.current_value),
                target_value: MoneyDto::from(&row.target_value),
                drift: percent(row.drift),
            })
            .collect(),
        max_theoretical_loss: report.max_theoretical_loss.as_ref().map(MoneyDto::from),
        max_loss_ratio: report.max_loss_ratio.map(percent),
        loss_capacity: MoneyDto::from(&report.loss_capacity),
        liquidity_months: report
            .liquidity_months
            .map(|months| format!("{months:.1} mesi").replace('.', ",")),
        assumptions: report.assumptions,
        missing,
        rule: PROFILE_RULE.into(),
        disclaimer: PROFILE_DISCLAIMER.into(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualTaxRequest {
    pub as_of: String,
}

/// Fonte e stato della regola fiscale dichiarata in pagina (§3.7, ADR 0006).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct TaxRuleInfoDto {
    pub year: i32,
    /// `verified`, `unverified` oppure `missing`.
    pub status: String,
    pub source: Option<String>,
    pub verified_on: Option<String>,
    pub verified_by: Option<String>,
    pub notes: Option<String>,
    /// Aliquote come decimale grezzo: 0,26 è il 26%.
    pub capital_gains_rate: Option<String>,
    pub stamp_duty_rate: Option<String>,
    pub ivafe_rate: Option<String>,
}

/// FIS-1 — Quadro fiscale dell'anno: basi sempre esposte, imposte solo se
/// la regola è verificata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualTaxDto {
    pub year: i32,
    pub as_of: String,
    pub base: String,
    pub realized_gains: MoneyDto,
    pub realized_losses: MoneyDto,
    pub net_realized: MoneyDto,
    pub income: MoneyDto,
    pub financial_assets: MoneyDto,
    pub foreign_financial_assets: MoneyDto,
    pub capital_gains_tax: Option<MoneyDto>,
    pub stamp_duty: Option<MoneyDto>,
    pub ivafe: Option<MoneyDto>,
    pub total_tax: Option<MoneyDto>,
    pub rule_info: TaxRuleInfoDto,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RealizedRequest {
    pub as_of: String,
}

/// Una riga di scarico: incasso, costo del lotto e risultato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RealizedLineDto {
    pub date: String,
    pub name: String,
    pub quantity: String,
    pub proceeds: MoneyDto,
    pub cost: MoneyDto,
    /// Positivo = plusvalenza, negativo = minusvalenza.
    pub gain: MoneyDto,
}

/// Minusvalenza riportabile con la sua scadenza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CarryLossDto {
    pub year: i32,
    pub amount: MoneyDto,
    pub expiry_year: Option<i32>,
    pub expiring: bool,
}

/// FIS-2 — Plus e minusvalenze: righe dell'anno, latenti e riportabili.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RealizedDto {
    pub year: i32,
    pub as_of: String,
    pub base: String,
    pub realizations: Vec<RealizedLineDto>,
    pub realized_gains: MoneyDto,
    pub realized_losses: MoneyDto,
    pub net_realized: MoneyDto,
    pub latent_gains: MoneyDto,
    pub latent_losses: MoneyDto,
    pub net_latent: MoneyDto,
    pub prior_losses: Vec<CarryLossDto>,
    pub remaining_losses: Vec<CarryLossDto>,
    pub compensable_loss: Option<MoneyDto>,
    pub taxable_gain: Option<MoneyDto>,
    pub tax_debit: Option<MoneyDto>,
    pub tax_credit: Option<MoneyDto>,
    pub carry_years: Option<u32>,
    pub rule_info: TaxRuleInfoDto,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// FIS-3 — richiesta del simulatore «se vendo oggi».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SellSimulatorRequest {
    pub as_of: String,
}

/// Un lotto aperto nella simulazione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SellLineDto {
    pub name: String,
    pub account: String,
    pub acquired_on: String,
    pub quantity: String,
    pub market_value: MoneyDto,
    pub cost: MoneyDto,
    /// Positivo = plusvalenza latente, negativo = minusvalenza latente.
    pub gain: MoneyDto,
    pub priced: bool,
}

/// Simulazione della vendita di tutte le posizioni aperte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SellSimulatorDto {
    pub year: i32,
    pub as_of: String,
    pub base: String,
    pub lines: Vec<SellLineDto>,
    pub lots: usize,
    pub total_value: MoneyDto,
    pub total_cost: MoneyDto,
    pub net_latent: MoneyDto,
    pub latent_gains: MoneyDto,
    pub latent_losses: MoneyDto,
    pub prior_losses: Vec<CarryLossDto>,
    pub compensable_loss: Option<MoneyDto>,
    pub taxable_gain: Option<MoneyDto>,
    pub tax_due: Option<MoneyDto>,
    pub net_after_tax: Option<MoneyDto>,
    pub rate: Option<String>,
    pub rule_info: TaxRuleInfoDto,
    pub rule: String,
    pub empty: bool,
    pub missing: Vec<String>,
}

/// FIS-4 — richiesta del prospetto di supporto alla dichiarazione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DeclarationRequest {
    pub as_of: String,
}

/// Una riga del prospetto: quadro, voce e importo quando esiste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DeclarationRowDto {
    pub quadro: String,
    pub label: String,
    pub amount: Option<MoneyDto>,
    pub note: Option<String>,
}

/// Minusvalenza riportabile con l'anno di scadenza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DeclarationCarryDto {
    pub year: i32,
    pub amount: MoneyDto,
    pub expiry_year: Option<i32>,
}

/// Prospetto dei numeri dell'anno disposti per quadro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DeclarationDto {
    pub year: i32,
    pub as_of: String,
    pub base: String,
    pub rows: Vec<DeclarationRowDto>,
    pub carry: Vec<DeclarationCarryDto>,
    pub rule_info: TaxRuleInfoDto,
    pub rule: String,
    pub empty: bool,
    pub missing: Vec<String>,
}

/// Stato, fonte e aliquote della regola dell'anno.
fn tax_rule_info(year: i32, rules: Option<&cifra_invest::TaxRules>) -> TaxRuleInfoDto {
    match rules {
        Some(rules) => TaxRuleInfoDto {
            year: rules.year,
            status: if rules.is_verified() {
                "verified".into()
            } else {
                "unverified".into()
            },
            source: Some(rules.source.clone()),
            verified_on: rules.verified_on.clone(),
            verified_by: rules.verified_by.clone(),
            notes: rules.notes.clone(),
            capital_gains_rate: Some(rules.capital_gains_rate.to_string()),
            stamp_duty_rate: Some(rules.stamp_duty_rate.to_string()),
            ivafe_rate: Some(rules.ivafe_rate.to_string()),
        },
        None => TaxRuleInfoDto {
            year,
            status: "missing".into(),
            source: None,
            verified_on: None,
            verified_by: None,
            notes: None,
            capital_gains_rate: None,
            stamp_duty_rate: None,
            ivafe_rate: None,
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PassiveIncomeRequest {
    pub as_of: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct LotsRequest {
    pub as_of: String,
    pub status: Option<String>,
    pub account_id: Option<String>,
    pub security_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityOperationsRangeDto {
    pub id: String,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SecurityOperationsRequest {
    pub from: String,
    pub to: String,
    pub kind: Option<String>,
    pub account_id: Option<String>,
    pub security_id: Option<String>,
    /// Periodo ampio scelto in pagina: `year`, `last12`, `previous`.
    pub range: Option<String>,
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
    /// Rendiconto periodico MiFID: rendimento lordo, TWR, MWR e saldo medio.
    pub gross_return: Option<String>,
    pub twr: Option<String>,
    pub twr_annualized: Option<String>,
    pub mwr: Option<String>,
    pub mwr_period: Option<String>,
    /// MWRR lordo annualizzato: rendimento ante costi sulla giacenza media.
    pub mwr_gross: Option<String>,
    /// MWRR lordo del periodo, usato nel dettaglio trimestrale.
    pub mwr_gross_period: Option<String>,
    /// Netto additivo: MWRR lordo − impatto dei costi espliciti.
    pub net_return: Option<String>,
    pub net_return_period: Option<String>,
    pub average_balance: MoneyDto,
    pub inflation: Option<String>,
    pub real_return: Option<String>,
    pub real_return_net: Option<String>,
    pub cost_impact: Option<String>,
}

/// Una riga trimestrale del rendiconto MiFID annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidQuarterDto {
    /// 1 = gennaio–marzo, 4 = ottobre–dicembre.
    pub quarter: u32,
    pub label: String,
    pub performance: PortfolioPeriodDto,
}

/// Richiesta del rendiconto MiFID annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidReportRequest {
    pub year: i32,
}

/// Rendiconto MiFID annuale: periodo, quattro trimestri e rendimento reale
/// lordo. I campi derivano dallo stesso motore del rendiconto periodico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidReportDto {
    pub year: i32,
    pub period: PortfolioPeriodDto,
    pub real_return_gross: Option<String>,
    pub real_return_net: Option<String>,
    pub quarters: Vec<MifidQuarterDto>,
}

/// Riga annuale dello storico MiFID. Non contiene i trimestri: servono molti
/// anni in una sola risposta e il dettaglio resta nel rendiconto annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidYearDto {
    pub year: i32,
    pub period: PortfolioPeriodDto,
    pub real_return_gross: Option<String>,
    pub real_return_net: Option<String>,
}

/// Storico MiFID dal primo movimento dell'archivio all'anno della data scelta.
/// Ogni riga usa lo stesso motore del rendiconto annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidHistoryDto {
    pub first_year: i32,
    pub last_year: i32,
    pub as_of: String,
    pub years: Vec<MifidYearDto>,
}

/// Valori del rendiconto bancario inseriti dall'utente per un singolo anno.
/// Sono stringhe perché restano esattamente come copiate dal PDF, senza
/// conversioni o arrotondamenti nel front-end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidBankYearDto {
    pub year: i32,
    pub gross: String,
    pub net: String,
    pub fees: String,
    pub average: String,
}

/// Confronto MiFID con la banca, per tutti gli anni compilati.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidBankHistoryDto {
    pub years: Vec<MifidBankYearDto>,
}

/// Una posizione inserita nella scala obbligazionaria. I tassi sono espressi
/// in percentuale (3,5 = 3,5 %), non in forma decimale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondPositionInputDto {
    pub name: String,
    pub isin: Option<String>,
    pub nominal: String,
    pub purchase_price_per_100: String,
    pub coupon_rate_percent: String,
    pub frequency: u32,
    pub ytm_percent: String,
    pub maturity: String,
}

/// Richiesta di analisi della scala. `shock_bp` è opzionale (default 100).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderRequest {
    pub settlement: String,
    pub positions: Vec<BondPositionInputDto>,
    pub shock_bp: Option<u32>,
}

/// Riga della scala già calcolata dal motore Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderRowDto {
    pub name: String,
    pub isin: Option<String>,
    pub maturity: String,
    pub nominal: MoneyDto,
    pub book_value: MoneyDto,
    pub market_value: MoneyDto,
    pub clean_market_value: MoneyDto,
    pub accrued_interest: MoneyDto,
    pub market_value_after_shock: MoneyDto,
    pub pnl_vs_book: MoneyDto,
    pub pnl_vs_book_percent: String,
    pub shock_change_percent: String,
    pub macaulay_duration: String,
    pub modified_duration: String,
}

/// Scalino annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderRungDto {
    pub year: i32,
    pub positions: u32,
    pub nominal: MoneyDto,
    pub market_value: MoneyDto,
    pub nominal_share: String,
}

/// Diagnostica strutturale della scala.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderDiagnosticsDto {
    pub rungs: Vec<BondLadderRungDto>,
    pub first_maturity_year: Option<i32>,
    pub last_maturity_year: Option<i32>,
    pub missing_years: Vec<i32>,
    pub crowded_years: Vec<i32>,
    pub largest_rung_share: String,
    pub uniformity: String,
    pub average_spacing_months: Option<String>,
    pub average_rung_nominal: MoneyDto,
    pub matured_positions: u32,
    pub forward_annual_coupon_income: MoneyDto,
    pub warnings: Vec<String>,
}

/// Analisi completa della scala, al lordo delle imposte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderDto {
    pub rows: Vec<BondLadderRowDto>,
    pub nominal_total: MoneyDto,
    pub book_value_total: MoneyDto,
    pub market_value_total: MoneyDto,
    pub monthly_coupon_income: MoneyDto,
    pub forward_annual_coupon_income: MoneyDto,
    pub weighted_duration: String,
    pub weighted_modified_duration: String,
    pub weighted_convexity: String,
    pub dv01: MoneyDto,
    pub diagnostics: BondLadderDiagnosticsDto,
}

/// Parametri di una simulazione Monte Carlo richiesta dalla UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MonteCarloRequest {
    pub initial: String,
    pub monthly_contribution: String,
    pub years: u32,
    pub expected_return_percent: String,
    pub volatility_percent: String,
    pub inflation_percent: String,
    pub target: String,
    pub scenarios: u32,
    pub seed: u64,
}

/// Risultato Monte Carlo già formattato. Le percentuali sono probabilità di
/// successo, non rendimenti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MonteCarloDto {
    pub initial: MoneyDto,
    pub monthly_contribution: MoneyDto,
    pub target: MoneyDto,
    pub years: u32,
    pub expected_return_percent: String,
    pub volatility_percent: String,
    pub inflation_percent: String,
    pub scenarios: u32,
    pub seed: u64,
    pub p10: MoneyDto,
    pub p50: MoneyDto,
    pub p90: MoneyDto,
    pub success_probability: String,
    pub success_rate_standard_error: String,
    pub success_rate_ci95_low: String,
    pub success_rate_ci95_high: String,
    pub disclaimer: String,
}

/// Parametri del simulatore FIRE richiesti dalla UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FireMonteCarloRequest {
    pub current_age: u32,
    pub independence_age: u32,
    pub final_age: u32,
    pub initial: String,
    pub annual_contribution: String,
    pub annual_expenses: String,
    pub pension_monthly: String,
    pub pension_age: u32,
    pub buffer_years: u32,
    pub equity_share_percent: String,
    pub cost_basis_percent: String,
    /// Aliquota sulla plusvalenza realizzata, in percentuale (26 = 26%).
    pub capital_gain_tax_percent: String,
    /// Tassa patrimoniale annua, in percentuale (0,2 = 0,2%).
    pub annual_wealth_tax_percent: String,
    /// Commissione applicata a ogni prelievo, in percentuale (0,2 = 0,2%).
    pub withdrawal_fee_percent: String,
    /// Tassazione della pensione, in percentuale (26 = 26%).
    pub pension_tax_percent: String,
    pub inflation_percent: String,
    /// Rendimento annuo atteso delle azioni (7 = 7%).
    pub expected_equity_return_percent: String,
    /// Volatilità annua delle azioni (15 = 15%).
    pub equity_volatility_percent: String,
    /// Rendimento annuo atteso delle obbligazioni (3 = 3%).
    pub expected_bond_return_percent: String,
    /// Volatilità annua delle obbligazioni (5 = 5%).
    pub bond_volatility_percent: String,
    /// Tasso di prelievo annuo usato per il numero FIRE (4 = 4%).
    pub withdrawal_rate_percent: String,
    pub scenarios: u32,
    /// Zero genera un nuovo seed a ogni esecuzione; un valore positivo rende
    /// il risultato riproducibile.
    pub seed: u64,
}

/// Assunzioni effettivamente usate dal motore, restituite alla UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FireAssumptionsDto {
    pub model: String,
    pub inflation_percent: String,
    pub expected_equity_return_percent: String,
    pub equity_volatility_percent: String,
    pub expected_bond_return_percent: String,
    pub bond_volatility_percent: String,
    pub withdrawal_rate_percent: String,
    pub initial: MoneyDto,
    pub annual_contribution: MoneyDto,
    pub annual_expenses: MoneyDto,
    pub pension_monthly: MoneyDto,
    pub pension_age: u32,
    pub buffer_years: u32,
    pub equity_share_percent: String,
    pub cost_basis_percent: String,
    pub capital_gain_tax_percent: String,
    pub annual_wealth_tax_percent: String,
    pub withdrawal_fee_percent: String,
    pub pension_tax_percent: String,
    pub scenarios: u32,
    pub seed: u64,
}

/// Una composizione della heatmap azioni-obbligazioni.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct FireAllocationCellDto {
    pub equity_percent: u32,
    pub bond_percent: u32,
    pub success_probability: String,
    /// Valore 0..1 usato dalla UI per il colore della heatmap.
    pub success_probability_value: f64,
    pub fire_reached_probability: String,
    pub p50_final: MoneyDto,
    pub p50_at_independence: MoneyDto,
    pub median_years_to_fire: Option<u32>,
}

/// Matrice delle composizioni da 0/100 a 100/0 a passi del 10%.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct FireAllocationHeatmapDto {
    pub step_percent: u32,
    pub scenarios: u32,
    pub seed: u64,
    pub cells: Vec<FireAllocationCellDto>,
}

/// Punto della traiettoria FIRE.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FirePathPointDto {
    pub age: u32,
    pub median: MoneyDto,
    pub p10: MoneyDto,
    pub p90: MoneyDto,
    pub survival: String,
}

/// Esito del simulatore FIRE, già formattato per la UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct FireMonteCarloDto {
    pub current_age: u32,
    pub independence_age: u32,
    pub final_age: u32,
    pub fire_number: MoneyDto,
    pub withdrawal_rate_percent: String,
    pub success_probability: String,
    pub success_rate_ci95_low: String,
    pub success_rate_ci95_high: String,
    pub fire_reached_probability: String,
    pub p10_final_nominal: MoneyDto,
    pub p50_final_nominal: MoneyDto,
    pub p90_final_nominal: MoneyDto,
    pub p10_final: MoneyDto,
    pub p50_final: MoneyDto,
    pub p90_final: MoneyDto,
    pub p10_at_independence_nominal: MoneyDto,
    pub p50_at_independence_nominal: MoneyDto,
    pub p90_at_independence_nominal: MoneyDto,
    pub p10_at_independence: MoneyDto,
    pub p50_at_independence: MoneyDto,
    pub p90_at_independence: MoneyDto,
    pub fire_number_nominal_at_independence: MoneyDto,
    /// Tasso di prelievo implicito: spese annue all'indipendenza / capitale
    /// mediano nominale. `None` se il capitale mediano è zero.
    pub implied_withdrawal_rate_percent: Option<String>,
    pub sustainable_monthly_withdrawal: MoneyDto,
    pub required_capital_at_independence: MoneyDto,
    pub funding_gap: MoneyDto,
    pub median_years_to_fire: Option<u32>,
    pub median_fire_age: Option<u32>,
    pub years_to_independence: u32,
    pub median_depletion_age: Option<u32>,
    pub paths: Vec<FirePathPointDto>,
    pub scenarios: u32,
    pub seed: u64,
    pub heatmap: FireAllocationHeatmapDto,
    pub assumptions: FireAssumptionsDto,
    pub disclaimer: String,
}

/// Proiezione MiFID dell'anno in corso, calcolata alla data richiesta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidLiveDto {
    pub as_of: String,
    pub year: i32,
    pub days_elapsed: i64,
    pub days_in_year: i64,
    pub ytd: PortfolioPeriodDto,
    /// Proiezione lineare del rendimento YTD a fine anno, non una previsione.
    pub projected_gross: Option<String>,
    pub projected_net: Option<String>,
    pub projected_real_net: Option<String>,
    pub completed: bool,
    pub note: String,
}

/// Richiesta di adeguatezza MiFID II. Gli importi sono testi con virgola o
/// punto decimale; le conoscenze e la tolleranza usano scale dichiarate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidAdequacyRequest {
    pub as_of: String,
    pub net_worth: String,
    pub annual_income: String,
    pub annual_expenses: String,
    pub liquidity_reserve: String,
    pub investment_horizon_years: u32,
    /// 1–7.
    pub risk_tolerance: u8,
    pub loss_capacity: String,
    /// `preservation`, `income`, `growth`, `speculation`.
    pub objective: String,
    /// 0–4 per categoria di strumento.
    pub knowledge_equity: u8,
    pub knowledge_bonds: u8,
    pub knowledge_funds: u8,
    pub knowledge_complex: u8,
}

/// Componente del punteggio cliente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidScoreComponentDto {
    pub key: String,
    pub label: String,
    pub score: u8,
    pub detail: String,
}

/// Strumento con la classificazione usata o il motivo dell'assenza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidInstrumentDto {
    pub name: String,
    pub kind_label: String,
    pub asset_class: Option<String>,
    pub market_value: MoneyDto,
    pub weight: String,
    pub risk_class: Option<u8>,
    pub risk_source: Option<String>,
    pub unclassified_reason: Option<String>,
}

/// Riga di allocazione attuale/target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidAllocationDto {
    pub label: String,
    pub current_weight: String,
    pub target_weight: String,
    pub current_value: MoneyDto,
    pub target_value: MoneyDto,
    /// Punti percentuali, positivo = sovrappeso.
    pub drift: String,
}

/// Adeguatezza MiFID II calcolata sui dati reali del portafoglio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MifidAdequacyDto {
    pub as_of: String,
    pub client_score: u8,
    pub client_score_raw: String,
    pub client_category: String,
    pub client_components: Vec<MifidScoreComponentDto>,
    pub portfolio_score: Option<String>,
    pub portfolio_class: Option<u8>,
    pub classified_weight: String,
    pub unclassified_weight: String,
    pub adequacy: String,
    pub adequacy_label: String,
    pub reasons: Vec<String>,
    pub target_allocation: Vec<MifidAllocationDto>,
    pub max_theoretical_loss: Option<MoneyDto>,
    pub max_loss_ratio: Option<String>,
    pub loss_capacity: MoneyDto,
    pub liquidity_months: Option<String>,
    pub instruments: Vec<MifidInstrumentDto>,
    pub assumptions: Vec<String>,
}

/// INV-11 — Una risposta al questionario: id della domanda e indice
/// dell'opzione scelta (0–3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileAnswerDto {
    pub question_id: String,
    pub option_index: u8,
}

/// INV-11 — Richiesta di profilo. Gli importi sono testi con virgola o punto
/// decimale; le risposte sono le 12 del questionario nella versione indicata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileRequest {
    pub as_of: String,
    pub questionnaire_version: u32,
    pub net_worth: String,
    pub annual_income: String,
    pub annual_expenses: String,
    pub liquidity_reserve: String,
    pub answers: Vec<ProfileAnswerDto>,
}

/// INV-11 — Richiesta dello storico: la data serve al promemoria di
/// rivalutazione annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileHistoryRequest {
    pub as_of: String,
}

/// INV-11 — Un'opzione di una domanda del questionario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileQuestionOptionDto {
    pub text: String,
    pub points: u8,
}

/// INV-11 — Una domanda del questionario, con testi dal motore: l'interfaccia
/// rende i passi da qui, senza hard-codare domande né opzioni.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileQuestionDto {
    pub id: String,
    pub dimension: String,
    pub dimension_label: String,
    pub text: String,
    pub options: Vec<ProfileQuestionOptionDto>,
}

/// INV-11 — Punteggio di una dimensione (1–7) con i punti che lo compongono.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileDimensionDto {
    pub key: String,
    pub label: String,
    pub points: u32,
    pub max_points: u32,
    pub score: u8,
}

/// INV-11 — Coerenza fra profilo e portafoglio reale. Descrive, non giudica:
/// nessuno stato è un «adatto/non adatto» e non ci sono indicazioni di
/// acquisto o vendita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileCoherenceDto {
    /// Volatilità annua effettiva, percentuale formattata; assente sotto 6
    /// mesi di rendimenti.
    pub volatility: Option<String>,
    /// Fascia di volatilità compatibile col livello, percentuale formattata.
    pub volatility_band: String,
    /// `in_fascia`, `sopra_fascia`, `sotto_fascia` o `non_calcolabile`.
    pub volatility_state: String,
    pub volatility_text: String,
    /// Peso azionario effettivo (INV-5), percentuale formattata; assente
    /// senza fetta `Azioni`.
    pub equity_weight: Option<String>,
    /// Peso azionario target del livello, percentuale formattata.
    pub equity_target: String,
    /// Scostamento effettivo − target, punti percentuali; assente senza peso.
    pub equity_drift: Option<String>,
    /// `in_linea`, `sopra`, `sotto`, `molto_sopra`, `molto_sotto` o
    /// `non_calcolabile`.
    pub allocation_state: String,
    /// `coerente`, `scostamenti` o `non_verificabile`.
    pub outcome: String,
    pub text: String,
}

/// INV-11 — Profilo investitore: questionario, punteggi per dimensione,
/// livello descrittivo, coerenza con volatilità e allocazione effettive.
/// Non contiene il giudizio di adeguatezza di `MifidAdequacyDto`: il profilo
/// descrive, non consiglia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileDto {
    pub as_of: String,
    pub questionnaire_version: u32,
    pub questions: Vec<ProfileQuestionDto>,
    pub dimensions: Vec<ProfileDimensionDto>,
    pub objective_label: String,
    pub objective_cap: u8,
    pub knowledge_level: u8,
    pub profile_level: u8,
    pub profile_label: String,
    /// Fascia di volatilità compatibile col livello, percentuale formattata.
    pub volatility_band: String,
    pub coherence: ProfileCoherenceDto,
    pub client_score_raw: String,
    pub client_components: Vec<MifidScoreComponentDto>,
    pub target_allocation: Vec<MifidAllocationDto>,
    pub max_theoretical_loss: Option<MoneyDto>,
    pub max_loss_ratio: Option<String>,
    pub loss_capacity: MoneyDto,
    pub liquidity_months: Option<String>,
    pub assumptions: Vec<String>,
    pub missing: Vec<String>,
    pub rule: String,
    pub disclaimer: String,
}

/// INV-11 — Una compilazione salvata: istantanea storica, non ricalcolata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileResponseDto {
    pub id: String,
    pub questionnaire_version: u32,
    pub completed_on: String,
    pub answers: Vec<ProfileAnswerDto>,
    pub profile_level: u8,
    pub profile_label: String,
}

/// INV-11 — Storico delle compilazioni e promemoria di rivalutazione annuale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ProfileHistoryDto {
    pub latest: Option<ProfileResponseDto>,
    pub responses: Vec<ProfileResponseDto>,
    /// Ultima compilazione + 12 mesi; assente senza compilazioni.
    pub next_review_on: Option<String>,
    /// Vero quando `as_of` raggiunge la prossima revisione.
    pub review_due: bool,
}

/// Richiesta di analisi immobiliare. Gli importi sono in euro, i tassi in
/// percentuale (3,5 = 3,5%).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyAnalysisRequest {
    pub label: String,
    pub purchase_price: String,
    pub purchase_date: String,
    pub renovation_cost: String,
    pub current_value: String,
    pub annual_rent: String,
    pub annual_expenses: String,
    pub mortgage_balance: String,
    pub mortgage_rate_percent: String,
    pub holding_years: u32,
    pub projection_years: u32,
    pub revaluation_percent: String,
    pub inflation_percent: String,
}

/// Analisi immobiliare statica e proiettata, al lordo delle imposte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyAnalysisDto {
    pub label: String,
    pub purchase_date: String,
    pub holding_years: u32,
    pub projection_years: u32,
    pub purchase_price: MoneyDto,
    pub renovation_cost: MoneyDto,
    pub total_invested: MoneyDto,
    pub current_value: MoneyDto,
    pub equity: MoneyDto,
    pub mortgage_balance: MoneyDto,
    pub annual_rent: MoneyDto,
    pub annual_expenses: MoneyDto,
    pub net_operating_income: MoneyDto,
    pub gross_yield: String,
    pub net_yield: String,
    pub cap_rate: String,
    pub ltv: String,
    pub cash_on_cash: Option<String>,
    pub value_gain: MoneyDto,
    pub renovation_value_created: MoneyDto,
    pub revaluation_cagr: Option<String>,
    pub total_return: Option<String>,
    pub annualized_return: Option<String>,
    pub real_current_value: MoneyDto,
    pub projected_value: MoneyDto,
    pub projected_annual_rent: MoneyDto,
    pub break_even_years: Option<String>,
    pub warnings: Vec<String>,
}

/// Richiesta dell'analisi patrimoniale immobiliare multi-immobile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyPortfolioRequest {
    pub as_of: String,
    pub net_worth: String,
    pub liquid_assets: String,
    pub projection_years: u32,
    pub annual_revaluation_percent: String,
    pub inflation_percent: String,
    pub properties: Vec<PropertyPortfolioHoldingRequest>,
}

/// Un immobile della richiesta. I campi opzionali vuoti restano assenti: nessun
/// default viene inventato dal motore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyPortfolioHoldingRequest {
    pub label: String,
    pub current_value: String,
    pub purchase_price: String,
    pub purchase_date: String,
    pub annual_rent: String,
    pub annual_expenses: String,
    pub mortgage_balance: String,
    pub construction_year: Option<u32>,
    pub renovation_cost: String,
    pub renovation_uplift_percent: String,
    pub renovation_annual_rent_uplift: String,
    pub value_source: String,
    pub valued_on: String,
    pub mortgage_source: String,
}

/// Scenario di ristrutturazione calcolato per un immobile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyRenovationDto {
    pub cost: Option<MoneyDto>,
    pub expected_uplift: Option<String>,
    pub value_after: Option<MoneyDto>,
    pub value_created: Option<MoneyDto>,
    pub roi: Option<String>,
    pub annual_rent_uplift: Option<MoneyDto>,
    pub payback_years: Option<String>,
    pub reasons: Vec<String>,
}

/// Analisi di un immobile con la provenienza del valore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyPortfolioHoldingDto {
    pub label: String,
    pub value_source: String,
    pub valued_on: String,
    pub mortgage_source: String,
    pub current_value: Option<MoneyDto>,
    pub purchase_price: Option<MoneyDto>,
    pub projected_value: Option<MoneyDto>,
    pub real_projected_value: Option<MoneyDto>,
    pub projected_value_with_renovation: Option<MoneyDto>,
    pub renovation_net_benefit: Option<MoneyDto>,
    pub cumulative_revaluation: String,
    pub equity: Option<MoneyDto>,
    pub projected_equity: Option<MoneyDto>,
    pub mortgage_balance: MoneyDto,
    pub annual_rent: Option<MoneyDto>,
    pub annual_expenses: Option<MoneyDto>,
    pub net_operating_income: Option<MoneyDto>,
    pub gross_yield: Option<String>,
    pub net_yield: Option<String>,
    pub ltv: Option<String>,
    pub value_gain: Option<MoneyDto>,
    pub revaluation_cagr: Option<String>,
    pub share_of_net_worth: Option<String>,
    pub share_of_liquid_assets: Option<String>,
    pub age_years: Option<i32>,
    pub renovation: PropertyRenovationDto,
    pub missing: Vec<String>,
    pub notes: Vec<String>,
}

/// Analisi aggregata del patrimonio immobiliare.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyPortfolioDto {
    pub as_of: String,
    pub projection_years: u32,
    pub annual_revaluation: String,
    pub inflation: String,
    pub property_count: u32,
    pub valued_count: u32,
    pub rent_count: u32,
    pub renovation_count: u32,
    pub properties: Vec<PropertyPortfolioHoldingDto>,
    pub total_current_value: Option<MoneyDto>,
    pub total_projected_value: Option<MoneyDto>,
    pub total_real_projected_value: Option<MoneyDto>,
    pub total_projected_value_with_renovation: Option<MoneyDto>,
    pub total_renovation_net_benefit: Option<MoneyDto>,
    pub total_equity: Option<MoneyDto>,
    pub total_projected_equity: Option<MoneyDto>,
    pub cumulative_revaluation: String,
    pub total_mortgage: MoneyDto,
    pub total_annual_rent: Option<MoneyDto>,
    pub total_annual_expenses: Option<MoneyDto>,
    pub total_noi: Option<MoneyDto>,
    pub total_gross_yield: Option<String>,
    pub total_net_yield: Option<String>,
    pub share_of_net_worth: Option<String>,
    pub share_of_liquid_assets: Option<String>,
    pub total_renovation_cost: Option<MoneyDto>,
    pub total_renovation_value_created: Option<MoneyDto>,
    pub warnings: Vec<String>,
    pub assumptions: Vec<String>,
}

/// Un immobile nella configurazione persistita: solo i campi che non arrivano
/// dalle voci patrimoniali del vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyConfigHoldingDto {
    pub label: String,
    pub purchase_price: String,
    pub purchase_date: String,
    pub annual_rent: String,
    pub annual_expenses: String,
    pub mortgage_balance: String,
    pub construction_year: Option<u32>,
    pub renovation_cost: String,
    pub renovation_uplift_percent: String,
    pub renovation_annual_rent_uplift: String,
}

/// Assunzioni immobiliari salvate nell'archivio, non nel `localStorage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PropertyConfigDto {
    pub projection_years: u32,
    pub annual_revaluation_percent: String,
    pub inflation_percent: String,
    pub properties: Vec<PropertyConfigHoldingDto>,
}

/// Parametri del piano di copertura delle spese con una scala di BTP reali.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderPlanRequest {
    pub settlement: String,
    pub annual_expenses: String,
    pub years: u32,
    pub available_capital: String,
    pub inflation_percent: String,
    /// Quota azionaria desiderata del capitale disponibile (0–100).
    pub equity_share_percent: String,
    /// Consenso esplicito alle richieste verso MEF, Borsa Italiana e Yahoo.
    pub consent: bool,
}

/// Scelte della scala salvate nell'archivio, non nel `localStorage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderConfigDto {
    pub annual_expenses: String,
    pub years: u32,
    pub available_capital: String,
    pub inflation_percent: String,
    pub equity_share_percent: String,
    pub consent: bool,
}

/// Rendimento ETF BTP letto da Yahoo Finance, con provenienza e data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondMarketYieldDto {
    pub symbol: String,
    pub name: String,
    pub yield_percent: String,
    pub price: String,
    pub as_of: String,
    pub anchor_years: u32,
}

/// Chiamata di rete mostrata nella UI: cosa è stato chiamato e cosa ha risposto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondSourceCallDto {
    pub provider: String,
    pub url: String,
    pub outcome: String,
    pub detail: String,
}

/// Scalino annuale con il titolo reale scelto e i flussi calcolati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderPlanRungDto {
    pub year: i32,
    pub age: Option<u32>,
    pub expense: MoneyDto,
    /// Costo effettivo di acquisto oggi (prezzo tel quel × nominale).
    pub present_value: MoneyDto,
    /// Capitale investito nello scalino, al netto di commissioni e tasse.
    pub funded: MoneyDto,
    pub coverage: String,
    pub isin: Option<String>,
    pub kind: String,
    pub coupon: Option<String>,
    pub maturity: Option<String>,
    /// Prezzo secco per 100 di nominale; `None` se nessun titolo.
    pub price: Option<String>,
    pub yield_to_maturity: Option<String>,
    pub quantity: u32,
    /// Duration modificata del singolo scalino, in anni.
    pub modified_duration: Option<String>,
    pub nominal: MoneyDto,
    pub coupon_income: MoneyDto,
    pub maturity_value: MoneyDto,
    pub uncovered: MoneyDto,
    /// Mesi di distanza fra il 1° luglio dell'anno-obiettivo e la scadenza.
    pub maturity_gap_months: i64,
    pub price_on: Option<String>,
    pub price_estimated: bool,
    pub price_source: String,
    /// Rendimento ETF Yahoo usato per l'interesse stimato.
    pub market_yield: Option<String>,
    pub market_yield_symbol: Option<String>,
    /// Interesse semplice stimato dal rendimento Yahoo e dagli anni a scadenza.
    pub expected_interest: MoneyDto,
    pub years_to_maturity: String,
}

/// Piano di copertura con titoli MEF e prezzi Borsa Italiana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BondLadderPlanDto {
    pub settlement: String,
    pub monthly_expenses: MoneyDto,
    pub annual_expenses: MoneyDto,
    pub years: u32,
    pub annual_yield: String,
    pub inflation: String,
    pub available_capital: MoneyDto,
    pub required_capital: MoneyDto,
    pub bond_budget: MoneyDto,
    pub bond_budget_target: MoneyDto,
    pub equity_budget: MoneyDto,
    pub funded_capital: MoneyDto,
    pub coverage: String,
    pub full_coverage: bool,
    pub annual_income_covered: MoneyDto,
    pub covered_expenses: MoneyDto,
    pub uncovered_expenses: MoneyDto,
    pub total_invested: MoneyDto,
    pub total_coupon_income: MoneyDto,
    pub total_maturity_value: MoneyDto,
    pub total_expected_interest: MoneyDto,
    pub total_expenses: MoneyDto,
    pub weighted_yield: String,
    /// Duration modificata media della scala, in anni: criterio Ongaro ~3.
    pub weighted_modified_duration: String,
    /// Quota azionaria effettiva dopo aver finanziato la scala.
    pub equity_share_actual: String,
    pub mef_as_of: String,
    pub market_yield_source: String,
    pub market_yield_as_of: Option<String>,
    pub interest_convention: String,
    pub market_yields: Vec<BondMarketYieldDto>,
    /// Timestamp ISO-8601 del recupero (o del primo recupero in caso di cache).
    pub fetched_at: String,
    /// `live` per una richiesta nuova, `cache` per una risposta riusata.
    pub cache_status: String,
    pub data_source: String,
    pub source_status: String,
    pub fallback_reason: Option<String>,
    pub source_calls: Vec<BondSourceCallDto>,
    pub rungs: Vec<BondLadderPlanRungDto>,
    pub warnings: Vec<String>,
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

/// Import automatico di un indice da Yahoo Finance. Il simbolo è l'unico dato
/// scelto dall'utente: nome e valuta arrivano dalla risposta Yahoo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct BenchmarkYahooRequest {
    pub consent: bool,
    pub symbol: String,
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

/// PAT-2 — Richiesta dell'evoluzione del patrimonio netto.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EvolutionRequest {
    pub as_of: String,
}

/// PAT-2 — Un mese dell'evoluzione, con la scomposizione della variazione.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EvolutionMonthDto {
    /// Mese in forma `2026-10`.
    pub month: String,
    pub label: String,
    pub end: String,
    pub savings: MoneyDto,
    pub market: MoneyDto,
    pub fx: MoneyDto,
    pub revaluations: MoneyDto,
    pub delta_net: MoneyDto,
    /// Differenza fra variazione effettiva e componenti: mai nascosto.
    pub residual: MoneyDto,
    pub net_end: MoneyDto,
    /// Quote di `Δnet`, da 0 a 1 come decimale grezzo; assenti se `Δnet = 0`.
    pub savings_share: Option<String>,
    pub market_share: Option<String>,
    pub fx_share: Option<String>,
    pub revaluations_share: Option<String>,
}

/// PAT-2 — Totali sul periodo: somma delle componenti mensili.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EvolutionTotalsDto {
    pub savings: MoneyDto,
    pub market: MoneyDto,
    pub fx: MoneyDto,
    pub revaluations: MoneyDto,
    pub delta_net: MoneyDto,
    pub residual: MoneyDto,
    pub savings_share: Option<String>,
    pub market_share: Option<String>,
    pub fx_share: Option<String>,
    pub revaluations_share: Option<String>,
}

/// PAT-2 — Primo superamento di una soglia tonda dentro la finestra.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EvolutionMilestoneDto {
    pub threshold: MoneyDto,
    /// Mese del superamento in forma `2026-12`.
    pub month: String,
    pub reached_on: String,
    pub net: MoneyDto,
}

/// PAT-2 — Evoluzione del patrimonio netto: serie mensile scomposta,
/// totali e pietre miliari.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct EvolutionDto {
    pub as_of: String,
    pub base: String,
    pub starting_net: MoneyDto,
    pub ending_net: MoneyDto,
    pub total_change: MoneyDto,
    /// Variazione totale in frazione del netto iniziale; assente se zero.
    pub total_change_percent: Option<String>,
    pub months: Vec<EvolutionMonthDto>,
    pub totals: EvolutionTotalsDto,
    pub milestones: Vec<EvolutionMilestoneDto>,
    pub max_net: MoneyDto,
    pub max_on: String,
    pub window_months: u32,
    pub window_shortened: bool,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// PAT-4 — Richiesta di veicoli e beni durevoli.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct VehiclesRequest {
    pub as_of: String,
}

/// PAT-4 — Un punto registrato della curva di deprezzamento.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct VehicleCurvePointDto {
    pub valued_on: String,
    pub value: MoneyDto,
    /// Variazione rispetto al punto precedente; assente sul primo punto.
    pub change: Option<MoneyDto>,
    /// Giorni dal punto precedente; assente sul primo punto.
    pub days_since_previous: Option<i64>,
}

/// PAT-4 — Un bene durevole con la sua curva di deprezzamento.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DurableGoodDto {
    pub label: String,
    /// `"veicolo"` oppure `"altro"`.
    pub section: String,
    pub purchase_on: String,
    pub purchase_value: MoneyDto,
    pub current_on: String,
    pub current_value: MoneyDto,
    /// I soli punti registrati, in ordine di data.
    pub points: Vec<VehicleCurvePointDto>,
    /// Acquisto − attuale (può essere negativo se il bene si è rivalutato).
    pub depreciation: MoneyDto,
    /// Variazione percentuale del valore, da −1 a 1 come decimale grezzo
    /// (negativa in caso di deprezzamento); assente se l'acquisto è zero.
    pub depreciation_percent: Option<String>,
    /// Giorni fra prima e ultima valutazione.
    pub days: i64,
    /// Anni decimali fra prima e ultima valutazione (`giorni / 365,25`),
    /// come decimale grezzo; assente se prima e ultima coincidono.
    pub years: Option<String>,
    /// Tasso lineare medio descrittivo (€/anno); mai una previsione.
    /// Assente se gli anni sono zero.
    pub average_linear_rate_per_year: Option<MoneyDto>,
    /// Vendita attesa: ultimo valore registrato, non una stima di mercato.
    pub expected_sale: MoneyDto,
    /// Costo di possesso v1: solo deprezzamento.
    pub ownership_cost: MoneyDto,
    /// Vero quando il bene ha una sola valutazione registrata.
    pub single_valuation: bool,
}

/// PAT-4 — Totali di pagina: somma su tutti i beni.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct VehiclesTotalsDto {
    pub purchase: MoneyDto,
    pub current: MoneyDto,
    pub depreciation: MoneyDto,
    /// Variazione percentuale totale del valore, come decimale grezzo;
    /// assente se l'acquisto totale è zero.
    pub depreciation_percent: Option<String>,
}

/// PAT-4 — Veicoli e beni durevoli: curve di deprezzamento per bene,
/// totali, vendita attesa e regola.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct VehiclesDto {
    pub as_of: String,
    pub base: String,
    pub vehicles: Vec<DurableGoodDto>,
    pub other_goods: Vec<DurableGoodDto>,
    pub totals: VehiclesTotalsDto,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// PAT-5 — Richiesta di previdenza e TFR.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PensionRequest {
    pub as_of: String,
}

/// PAT-5 — Un punto registrato della curva di crescita.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PensionCurvePointDto {
    pub valued_on: String,
    pub value: MoneyDto,
    /// Variazione rispetto al punto precedente; assente sul primo punto.
    pub change: Option<MoneyDto>,
    /// Giorni dal punto precedente; assente sul primo punto.
    pub days_since_previous: Option<i64>,
}

/// PAT-5 — Un bene previdenziale (TFR o fondo pensione) con la sua curva di
/// crescita.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct RetirementHoldingDto {
    pub label: String,
    /// `"tfr"` oppure `"fondo_pensione"`.
    pub section: String,
    pub initial_on: String,
    pub initial_value: MoneyDto,
    pub current_on: String,
    pub current_value: MoneyDto,
    /// I soli punti registrati, in ordine di data.
    pub points: Vec<PensionCurvePointDto>,
    /// Attuale − iniziale (positiva se cresce: convenzione opposta a PAT-4).
    pub growth: MoneyDto,
    /// Crescita in frazione del valore iniziale, come decimale grezzo
    /// (positiva se cresce); assente se l'iniziale è zero.
    pub growth_percent: Option<String>,
    /// Giorni fra prima e ultima valutazione.
    pub days: i64,
    /// Anni decimali fra prima e ultima valutazione (`giorni / 365,25`),
    /// come decimale grezzo; assente se prima e ultima coincidono.
    pub years: Option<String>,
    /// Tasso lineare medio descrittivo (€/anno); mai una previsione.
    /// Assente se gli anni sono zero.
    pub average_linear_rate_per_year: Option<MoneyDto>,
    /// Vero quando il bene ha una sola valutazione registrata.
    pub single_valuation: bool,
}

/// PAT-5 — Totali di pagina: somma su tutti i beni di entrambe le sezioni.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PensionTotalsDto {
    pub initial: MoneyDto,
    pub current: MoneyDto,
    pub growth: MoneyDto,
    /// Crescita totale in frazione dell'iniziale totale, come decimale
    /// grezzo; assente se l'iniziale totale è zero.
    pub growth_percent: Option<String>,
}

/// PAT-5 — Stima di pensione pubblica inserita dall'utente (D4): valore
/// letto da `fire_config`, mai calcolato.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PublicPensionEstimateDto {
    /// Importo mensile stimato inserito dall'utente.
    pub monthly: MoneyDto,
    /// Età da cui decorre la stima, inserita dall'utente.
    pub from_age: u32,
    /// Fonte dichiarata della stima.
    pub source: String,
}

/// PAT-5 — Previdenza e TFR: crescita da valutazioni datate, totali,
/// pensione pubblica stimata inserita dall'utente e regola.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PensionDto {
    pub as_of: String,
    pub base: String,
    pub tfr: Vec<RetirementHoldingDto>,
    pub pension_funds: Vec<RetirementHoldingDto>,
    pub totals: PensionTotalsDto,
    /// Stima di pensione pubblica inserita dall'utente; assente se non
    /// inserita.
    pub public_pension: Option<PublicPensionEstimateDto>,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// PAT-8 — Richiesta di crediti e altri beni.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CreditsRequest {
    pub as_of: String,
}

/// PAT-8 — Un punto registrato della curva di variazione del credito.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CreditCurvePointDto {
    pub valued_on: String,
    pub value: MoneyDto,
    /// Variazione rispetto al punto precedente; assente sul primo punto.
    pub change: Option<MoneyDto>,
    /// Giorni dal punto precedente; assente sul primo punto.
    pub days_since_previous: Option<i64>,
}

/// PAT-8 — Un credito con la sua curva di variazione.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CreditDto {
    pub label: String,
    pub initial_on: String,
    pub initial_value: MoneyDto,
    pub current_on: String,
    pub current_value: MoneyDto,
    /// I soli punti registrati, in ordine di data.
    pub points: Vec<CreditCurvePointDto>,
    /// Attuale − iniziale (negativa se il credito si è ridotto, ad esempio
    /// per rimborso).
    pub change: MoneyDto,
    /// Variazione in frazione del valore iniziale, come decimale grezzo
    /// (negativa se il credito si è ridotto); assente se l'iniziale è zero.
    pub change_percent: Option<String>,
    /// Giorni fra prima e ultima valutazione.
    pub days: i64,
    /// Anni decimali fra prima e ultima valutazione (`giorni / 365,25`),
    /// come decimale grezzo; assente se prima e ultima coincidono.
    pub years: Option<String>,
    /// Tasso lineare medio descrittivo (€/anno); mai una previsione.
    /// Assente se gli anni sono zero.
    pub average_linear_rate_per_year: Option<MoneyDto>,
    /// Vero quando il credito ha una sola valutazione registrata.
    pub single_valuation: bool,
}

/// PAT-8 — Totali di pagina: somma su tutti i crediti.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CreditsTotalsDto {
    pub initial: MoneyDto,
    pub current: MoneyDto,
    pub change: MoneyDto,
    /// Variazione totale in frazione dell'iniziale totale, come decimale
    /// grezzo; assente se l'iniziale totale è zero.
    pub change_percent: Option<String>,
}

/// PAT-8 — Crediti e altri beni: variazione dei crediti da valutazioni
/// datate, totali e regola. Le voci `Other` restano in PAT-4 e sono
/// dichiarate in `missing` con il rinvio (E1); nessuna stima di
/// recuperabilità (E3).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CreditsDto {
    pub as_of: String,
    pub base: String,
    pub credits: Vec<CreditDto>,
    pub totals: CreditsTotalsDto,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// PIA-6 — Richiesta del piano di decumulo. Gli importi e le percentuali
/// sono testi (come in `FireMonteCarloRequest`); le percentuali sono in
/// punti ("4" = 4 %). I comparti, la pensione e l'età assenti (`None` o
/// testo vuoto) sono precompilati dall'archivio: liquidità e investimenti
/// dal patrimonio netto, previdenza dai totali di PAT-5, pensione ed età
/// da `fire_config`.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationRequest {
    pub as_of: String,
    pub liquid: Option<String>,
    pub invested: Option<String>,
    pub pension: Option<String>,
    pub annual_expenses: String,
    pub pension_monthly: Option<String>,
    pub pension_start_year: Option<u32>,
    pub net_return_percent: String,
    pub inflation_percent: String,
    pub horizon_years: u32,
    pub guard_high_percent: String,
    pub guard_low_percent: String,
    pub cut_percent: String,
    pub boost_percent: String,
    /// Ordine di prelievo fra i comparti ("liquid", "invested",
    /// "pension"); vuoto = ordine di default.
    pub order: Vec<String>,
    pub annuity_rate_percent: Option<String>,
    pub current_age: Option<u32>,
}

/// PIA-6 — Importi per comparto (liquidità, investimenti, previdenza).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationBucketsDto {
    pub liquid: MoneyDto,
    pub invested: MoneyDto,
    pub pension: MoneyDto,
}

/// PIA-6 — Una riga del piano di decumulo: un anno, con tutti i valori
/// intermedi. Il tasso di prelievo è un decimale grezzo; assente se il
/// capitale di inizio anno è zero.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationYearDto {
    pub year: u32,
    pub age: Option<u32>,
    pub start: MoneyDto,
    pub target_spending: MoneyDto,
    pub withdrawal_rate: Option<String>,
    /// "alto", "basso" o "nessuno".
    pub guardrail: String,
    pub effective_spending: MoneyDto,
    pub pension: MoneyDto,
    pub need: MoneyDto,
    pub total_return: MoneyDto,
    pub withdrawal: MoneyDto,
    pub withdrawal_by_bucket: DecumulationBucketsDto,
    pub end: MoneyDto,
    pub end_by_bucket: DecumulationBucketsDto,
    pub shortfall: MoneyDto,
}

/// PIA-6 — Totali del piano di decumulo.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationTotalsDto {
    pub effective_spending_total: MoneyDto,
    pub pension_total: MoneyDto,
    pub withdrawal_total: MoneyDto,
    pub return_total: MoneyDto,
    pub final_capital: MoneyDto,
    pub average_withdrawal: MoneyDto,
    pub average_effective_spending: MoneyDto,
    pub depletion_year: Option<u32>,
    pub guard_high_years: u32,
    pub guard_low_years: u32,
}

/// PIA-6 — Confronto rendita vs capitale sullo stesso orizzonte.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationAnnuityDto {
    /// Tasso di rendita fornito dall'utente, come decimale grezzo.
    pub rate: String,
    pub annual_annuity: MoneyDto,
    pub average_withdrawal: MoneyDto,
    pub average_effective_spending: MoneyDto,
    pub final_capital: MoneyDto,
    pub years_covered: u32,
}

/// PIA-6 — Parametri effettivamente usati dal motore, restituiti alla UI
/// così che la pagina mostri le ipotesi senza ricalcolarle.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationAssumptionsDto {
    pub liquid: MoneyDto,
    pub invested: MoneyDto,
    pub pension: MoneyDto,
    /// Patrimonio netto alla data scelta.
    pub net_worth: MoneyDto,
    /// Patrimonio netto meno i comparti prelevabili (immobili, veicoli,
    /// crediti, altri beni, meno passività): escluso dal piano in v1.
    pub non_withdrawable: MoneyDto,
    pub annual_expenses: MoneyDto,
    pub pension_monthly: MoneyDto,
    pub pension_start_year: Option<u32>,
    pub net_return_percent: String,
    pub inflation_percent: String,
    pub horizon_years: u32,
    pub guard_high_percent: String,
    pub guard_low_percent: String,
    pub cut_percent: String,
    pub boost_percent: String,
    pub order: Vec<String>,
    pub annuity_rate_percent: Option<String>,
    pub current_age: Option<u32>,
}

/// PIA-6 — Decumulo e pensione: piano di prelievo deterministico anno
/// per anno con soglie di guardia, ordine di prelievo e confronto
/// rendita vs capitale. Etichetta fissa: "Scenario simulato, non
/// previsione" (responsabilità della UI).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DecumulationDto {
    pub as_of: String,
    pub base: String,
    pub years: Vec<DecumulationYearDto>,
    pub totals: DecumulationTotalsDto,
    pub annuity: Option<DecumulationAnnuityDto>,
    pub assumptions: DecumulationAssumptionsDto,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// PIA-7 — Richiesta del simulatore mutui e debiti. Gli importi e le
/// percentuali sono testi (come in `DebtsRequest`); le percentuali sono in
/// punti ("2,4" = 2,4 %). L'importo da estinguere assente o vuoto
/// disattiva gli scenari di estinzione e il confronto «investire»; i TAN
/// assenti disattivano surroga e tasso variabile; il rendimento atteso
/// assente usa il default 4,00 % (stessa convenzione di PIA-6).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MortgageSimulatorRequest {
    pub as_of: String,
    /// Debito scelto: senza id la pagina parte dal primo dell'archivio.
    #[serde(default)]
    pub loan_id: Option<String>,
    /// Importo da estinguere scritto a mano («20.000,00»).
    #[serde(default)]
    pub prepay_amount: Option<String>,
    /// `duration` = durata più corta; `payment` = rata più bassa.
    #[serde(default)]
    pub prepay_mode: Option<String>,
    /// Nuovo TAN di surroga scritto a mano («2,4»), in punti percentuali.
    #[serde(default)]
    pub subrogation_rate_percent: Option<String>,
    /// Nuova durata di surroga in mesi; vuota = stessa durata residua.
    #[serde(default)]
    pub subrogation_months: Option<u32>,
    /// Costi di surroga scritti a mano; vuoti = 0,00 €.
    #[serde(default)]
    pub subrogation_costs: Option<String>,
    /// Nuovo TAN per lo scenario tasso variabile («4,5»), in punti.
    #[serde(default)]
    pub new_rate_percent: Option<String>,
    /// Rendimento netto atteso annuo («4» = 4 %); assente = 4,00 %.
    #[serde(default)]
    pub expected_return_percent: Option<String>,
}

/// PIA-7 — Uno scenario del confronto: rata, mesi, interessi residui,
/// totale ancora da pagare, risparmio rispetto alla base.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MortgageScenarioDto {
    /// "base" | "partial" | "full" | "subrogation" | "rate-reset".
    pub kind: String,
    pub payment: MoneyDto,
    pub months: u32,
    pub interest_remaining: MoneyDto,
    pub total_due: MoneyDto,
    pub saving: MoneyDto,
    pub months_saved: u32,
    pub breakeven_month: Option<u32>,
    pub payment_delta: MoneyDto,
}

/// PIA-7 — Confronto «estinguere vs investire» sull'importo unico.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MortgageInvestDto {
    pub amount: MoneyDto,
    pub future_value: MoneyDto,
    pub gain: MoneyDto,
    pub prepay_saving: MoneyDto,
    /// "investire" | "estinguere" | "pari".
    pub outcome: String,
}

/// PIA-7 — Parametri effettivamente usati dal motore, restituiti alla UI
/// così che la pagina mostri le ipotesi senza ricalcolarle.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MortgageAssumptionsDto {
    pub prepay_amount: MoneyDto,
    /// "duration" | "payment".
    pub prepay_mode: String,
    pub subrogation_rate_percent: Option<String>,
    pub subrogation_months: Option<u32>,
    pub subrogation_costs: MoneyDto,
    pub new_rate_percent: Option<String>,
    pub expected_return_percent: String,
}

/// PIA-7 — Mutui e debiti: simulatore. Confronto deterministico fra
/// scenari sullo stesso debito e sulla stessa data, con piano residuo
/// del debito scelto (riuso della vista di PAT-6). Etichetta fissa:
/// "Scenario simulato, non previsione" (responsabilità della UI).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MortgageSimulatorDto {
    pub as_of: String,
    pub base: String,
    pub loan_id: Option<String>,
    pub loan_name: Option<String>,
    pub scenarios: Vec<MortgageScenarioDto>,
    pub invest: Option<MortgageInvestDto>,
    pub assumptions: MortgageAssumptionsDto,
    pub schedule: Vec<DebtInstallmentDto>,
    pub total_installments: u32,
    pub truncated: bool,
    pub rule: String,
    pub missing: Vec<String>,
    pub empty: bool,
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

/// Richiesta dello stato dei debiti e delle simulazioni sul debito scelto.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtsRequest {
    pub as_of: String,
    /// Debito scelto: senza id la pagina parte dal primo dell'archivio.
    #[serde(default)]
    pub loan_id: Option<String>,
    /// Importo dell'estinzione parziale scritto a mano («12.000,00»).
    #[serde(default)]
    pub early_amount: Option<String>,
    /// `duration` = durata più corta; `payment` = rata più bassa.
    #[serde(default)]
    pub early_mode: Option<String>,
    /// Nuovo TAN annuo scritto a mano («4,5»), in punti percentuali.
    #[serde(default)]
    pub new_rate: Option<String>,
}

/// Rata del piano con lo stato di pagamento alla data.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtInstallmentDto {
    pub index: u32,
    pub due_on: String,
    pub payment: MoneyDto,
    pub interest: MoneyDto,
    pub principal: MoneyDto,
    pub balance: MoneyDto,
    pub paid: bool,
}

/// Un debito alla data scelta.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtDto {
    pub id: String,
    pub name: String,
    pub kind_label: String,
    pub principal: MoneyDto,
    pub rate: String,
    pub months: u32,
    pub payment: MoneyDto,
    pub total_interest: MoneyDto,
    pub paid_installments: u32,
    pub remaining_installments: u32,
    pub outstanding: MoneyDto,
    pub interest_paid: MoneyDto,
    pub interest_remaining: MoneyDto,
    pub next_due: Option<String>,
    pub next_payment: Option<MoneyDto>,
    pub closed: bool,
}

/// Estinzione anticipata parziale sul debito scelto.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtEarlyDto {
    pub mode: String,
    pub residual_before: MoneyDto,
    pub amount: MoneyDto,
    pub new_payment: MoneyDto,
    pub new_months: u32,
    pub payment_delta: MoneyDto,
    pub interest_before: MoneyDto,
    pub interest_after: MoneyDto,
    pub interest_saved: MoneyDto,
}

/// Reset del tasso variabile sul residuo del debito scelto.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtResetDto {
    pub new_rate: String,
    pub old_payment: MoneyDto,
    pub new_payment: MoneyDto,
    pub payment_delta: MoneyDto,
    pub new_months: u32,
    pub interest_before: MoneyDto,
    pub interest_after: MoneyDto,
    pub interest_delta: MoneyDto,
}

/// Dettaglio del debito scelto: piano e simulazioni richieste.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtDetailDto {
    pub loan_id: String,
    pub schedule: Vec<DebtInstallmentDto>,
    pub truncated: bool,
    pub total_installments: u32,
    pub early: Option<DebtEarlyDto>,
    pub reset: Option<DebtResetDto>,
}

/// PAT-6 — Debiti e prestiti.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DebtsDto {
    pub as_of: String,
    pub debts: Vec<DebtDto>,
    pub total_outstanding: MoneyDto,
    pub total_monthly: MoneyDto,
    pub total_interest_remaining: MoneyDto,
    pub open_count: u32,
    pub closed_count: u32,
    pub selected: Option<DebtDetailDto>,
    pub empty: bool,
    pub rule: String,
    pub missing: Vec<String>,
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
    /// Spese degli ultimi dodici mesi, usate come base del simulatore FIRE.
    pub annual_expenses: MoneyDto,
    /// Spesa media mensile degli ultimi dodici mesi.
    pub average_monthly_expenses: MoneyDto,
    /// Risparmio medio mensile degli ultimi dodici mesi.
    pub monthly_savings: MoneyDto,
    pub emergency_months: String,
    pub emergency_target: MoneyDto,
    /// Scenario Monte Carlo precompilato con i dati correnti; la UI può
    /// ricalcolarlo con parametri scelti dall'utente.
    pub monte_carlo: MonteCarloDto,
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

/// Periodo e numero di righe da mettere alla prova delle regole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RuleTestsRequest {
    pub start: String,
    pub end: String,
    pub limit: u32,
}

/// Un movimento reale con l'esito della regola che vince, o nessuna regola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RuleTestRowDto {
    pub entry_id: String,
    pub date: String,
    pub description: String,
    pub amount: MoneyDto,
    /// Categoria gi\u00e0 assegnata alla scrittura nel registro.
    pub category: String,
    pub matched_rule_id: Option<String>,
    pub matched_priority: Option<i32>,
    pub explanation: Option<String>,
    pub suggested_category: Option<String>,
}

/// Quante volte una regola vince sui movimenti del periodo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RuleHitDto {
    pub rule_id: String,
    pub priority: i32,
    pub category_name: String,
    pub explanation: String,
    pub count: u32,
}

/// Esito complessivo del test delle regole sull'archivio reale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RuleTestsDto {
    pub tested: u32,
    pub matched: u32,
    pub unmatched: u32,
    pub rows: Vec<RuleTestRowDto>,
    pub hits: Vec<RuleHitDto>,
}

/// Periodo su cui leggere l'anagrafica dei beneficiari.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PayeesRequest {
    pub start: String,
    pub end: String,
}

/// Un beneficiario con i totali del periodo, già convertiti in valuta base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PayeeRowDto {
    pub id: String,
    pub name: String,
    pub entries: u32,
    /// Uscite del periodo, in positivo: è quanto si è speso.
    pub spent: MoneyDto,
    /// Entrate del periodo, in positivo: è quanto si è incassato.
    pub received: MoneyDto,
    pub last_on: Option<String>,
}

/// Due beneficiari che il motore considera lo stesso nome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PayeeDuplicateDto {
    pub keep_id: String,
    pub keep_name: String,
    pub merge_id: String,
    pub merge_name: String,
    pub reason: String,
    pub entries: u32,
}

/// Anagrafica del periodo più i duplicati che il motore suggerisce di unire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PayeesDto {
    pub rows: Vec<PayeeRowDto>,
    pub duplicates: Vec<PayeeDuplicateDto>,
}

/// Unione di due beneficiari; il periodo serve a restituire i totali aggiornati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PayeeMergeRequest {
    pub keep_id: String,
    pub merge_id: String,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PayeeMergeDto {
    pub moved: u32,
    pub payees: PayeesDto,
}

/// Un tag applicato a una categoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct TagRefDto {
    pub id: String,
    pub name: String,
}

/// Una categoria dell'albero con i conteggi del periodo e i suoi tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoryRowDto {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub kind: String,
    pub kind_label: String,
    pub essential: bool,
    pub entries: u32,
    pub total: MoneyDto,
    pub tags: Vec<TagRefDto>,
}

/// Totale di un tag: somma delle categorie taggate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct TagTotalDto {
    pub id: String,
    pub name: String,
    pub categories: u32,
    pub entries: u32,
    pub total: MoneyDto,
}

/// Suggerimento del motore su categorie e tag (inutilizzati, duplicati).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoryHintDto {
    pub kind: String,
    pub label: String,
}

/// Albero delle categorie, totali per categoria e per tag, suggerimenti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoriesOverviewDto {
    pub rows: Vec<CategoryRowDto>,
    pub tags: Vec<TagTotalDto>,
    pub hints: Vec<CategoryHintDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoriesRequest {
    pub start: String,
    pub end: String,
}

/// Marca una categoria come essenziale o discrezionale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoryEssentialRequest {
    pub category_id: String,
    pub essential: bool,
    pub start: String,
    pub end: String,
}

/// Assegna o toglie un tag a una categoria; il tag si crea per nome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CategoryTagRequest {
    pub category_id: String,
    pub tag_name: String,
    pub assigned: bool,
    pub start: String,
    pub end: String,
}

/// Una categoria di spesa con comportamento e peso nel periodo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ExpenseCategoryDto {
    pub id: String,
    pub name: String,
    pub essential: bool,
    pub fixed: bool,
    pub behavior: String,
    pub behavior_label: String,
    pub total: MoneyDto,
    pub entries: u32,
    pub active_months: u32,
    pub months: u32,
}

/// Un beneficiario di spesa nel periodo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ExpensePayeeDto {
    pub id: String,
    pub name: String,
    pub total: MoneyDto,
    pub entries: u32,
}

/// Uscite del periodo: categorie, essenziali vs discrezionali, fisse vs
/// variabili e beneficiari.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ExpensesDto {
    pub start: String,
    pub end: String,
    pub months: u32,
    pub total: MoneyDto,
    pub essential_total: MoneyDto,
    pub discretionary_total: MoneyDto,
    pub fixed_total: MoneyDto,
    pub variable_total: MoneyDto,
    pub categories: Vec<ExpenseCategoryDto>,
    pub payees: Vec<ExpensePayeeDto>,
    /// Regola esplicita con cui il motore decide «fissa».
    pub fixed_rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ExpensesRequest {
    pub end: String,
    pub months: u32,
}

/// Una fonte di entrata con la sua serie mensile e la ricorrenza letta dal motore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IncomeSourceDto {
    pub id: String,
    pub name: String,
    pub monthly: Vec<MoneyDto>,
    pub total: MoneyDto,
    pub average: MoneyDto,
    pub active_months: u32,
    pub months: u32,
    pub last_on: Option<String>,
    pub recurrence: String,
    pub recurrence_label: String,
}

/// Un mese della serie delle entrate, con l'etichetta pronta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IncomeMonthDto {
    pub month: String,
    pub label: String,
    pub total: MoneyDto,
}

/// Entrate degli ultimi mesi: fonti, serie mensile e stagionalità.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IncomeOverviewDto {
    pub months: Vec<String>,
    pub month_labels: Vec<String>,
    pub months_detail: Vec<IncomeMonthDto>,
    pub sources: Vec<IncomeSourceDto>,
    pub total: MoneyDto,
    pub average: MoneyDto,
    pub best_month: Option<IncomeMonthDto>,
    pub worst_month: Option<IncomeMonthDto>,
    /// Il file non distingue lordo e netto: meglio dirlo che inventarlo.
    pub gross_net_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IncomeOverviewRequest {
    pub end: String,
    pub months: u32,
}

/// Confronto di un nodo del Sankey con il periodo precedente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FlowComparisonDto {
    pub id: String,
    pub label: String,
    pub current: MoneyDto,
    pub previous: MoneyDto,
    pub delta: MoneyDto,
}

/// Sankey del periodo, confronto col precedente e date dei due periodi.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct FlowsDto {
    pub sankey: SankeyDto,
    pub comparison: Vec<FlowComparisonDto>,
    pub previous_start: String,
    pub previous_end: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FlowsRequest {
    pub start: String,
    pub end: String,
}

/// Movimento che compone un nodo del Sankey.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FlowEntryDto {
    pub entry_id: String,
    pub booked_on: String,
    pub description: String,
    pub payee: Option<String>,
    pub account: String,
    pub amount: MoneyDto,
}

/// Dettaglio dei movimenti dietro un nodo del Sankey.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FlowEntriesDto {
    pub node_id: String,
    pub label: String,
    pub total: MoneyDto,
    pub entries: Vec<FlowEntryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FlowEntriesRequest {
    pub start: String,
    pub end: String,
    pub node_id: String,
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
    /// `hit`, `miss`, `refreshed` o `stale` (cache su disco, fuori dal vault).
    pub cache_status: String,
    pub cache_age_seconds: Option<u64>,
    /// Presente se la risposta viene da una cache stale.
    pub warning: Option<String>,
}

/// Richiesta di una serie storica Yahoo Finance. Il simbolo e configurabile;
/// `ttl_seconds` e opzionale (default 900) e non viene salvato nel vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct YahooSeriesRequest {
    pub consent: bool,
    pub symbol: String,
    pub range: String,
    pub interval: String,
    pub ttl_seconds: Option<u32>,
}

/// Una barra gia formattata per la UI (decimali canonici, data ISO).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct YahooBarDto {
    pub date: String,
    pub open: Option<String>,
    pub high: Option<String>,
    pub low: Option<String>,
    pub close: String,
    pub adj_close: Option<String>,
    pub volume: Option<u64>,
}

/// Serie storica pronta per il consumo UI: nessun calcolo nel frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct YahooSeriesDto {
    pub symbol: String,
    pub currency: Option<String>,
    pub interval: String,
    pub source: String,
    pub fetched_at: String,
    pub updated_on: String,
    pub cache_status: String,
    pub cache_age_seconds: Option<u64>,
    pub warning: Option<String>,
    pub count: u32,
    pub first_date: String,
    pub last_date: String,
    pub first_close: String,
    pub last_close: String,
    pub min_close: String,
    pub max_close: String,
    /// Variazione sull'intero periodo, gia in percentuale (`12,3%`).
    pub change_percent: String,
    pub bars: Vec<YahooBarDto>,
}

/// Richiesta di import delle chiusure giornaliere Yahoo per uno strumento.
/// Il simbolo viene dal ticker dello strumento; nessun simbolo viene inventato
/// dal frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct YahooPriceImportRequest {
    pub consent: bool,
    pub security_id: String,
    pub from: String,
    pub to: String,
}

/// Esito dell'import delle quotazioni: il bundle aggiornato e i metadati della
/// risposta Yahoo. `imported` conta le chiusure scritte con fonte
/// `Yahoo Finance`; i prezzi manuali o CSV restano separati e hanno priorità.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct YahooPriceImportDto {
    pub bundle: DemoBundle,
    pub source: String,
    pub symbol: String,
    pub currency: String,
    pub from: String,
    pub to: String,
    pub fetched_at: String,
    pub imported: u32,
    pub cache_status: String,
    pub cache_age_seconds: Option<u64>,
    pub warning: Option<String>,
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
    /// Falso quando l'archivio è in chiaro e si apre senza password.
    pub encrypted: bool,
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
    if !clean.len().is_multiple_of(4) {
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
    /// Cache pubblica di Yahoo, in app-data. Non fa parte del vault e non
    /// contiene dati dell'utente.
    yahoo_cache: Option<market::YahooCacheConfig>,
    /// Cache in memoria della scala: due richieste identiche entro il TTL
    /// ricevono lo stesso piano e lo stesso timestamp, senza nuove richieste
    /// di rete. Non viene scritta nel vault.
    bond_plan_cache: std::sync::Mutex<Option<BondPlanCache>>,
}

#[derive(Clone)]
struct BondPlanCache {
    key: String,
    at: std::time::Instant,
    plan: BondLadderPlanDto,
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
            yahoo_cache: None,
            bond_plan_cache: std::sync::Mutex::new(None),
        }
    }

    /// Attiva la cache su disco. Il chiamante deve passare una cartella in
    /// app-data, mai il percorso del vault.
    pub fn set_yahoo_cache_dir(&mut self, dir: impl AsRef<Path>) {
        self.yahoo_cache = Some(market::YahooCacheConfig::new(dir.as_ref().to_path_buf()));
    }

    pub fn yahoo_cache_dir(&self) -> Option<&Path> {
        self.yahoo_cache.as_ref().map(|cache| cache.dir.as_path())
    }

    pub fn set_yahoo_cache_ttl(&mut self, ttl: std::time::Duration) {
        if let Some(cache) = &mut self.yahoo_cache {
            cache.ttl = ttl;
        }
    }

    fn yahoo_provider(&self, base_url: &str) -> market::YahooSeriesProvider {
        let mut provider = market::YahooSeriesProvider::new().with_base_url(base_url);
        if let Some(cache) = &self.yahoo_cache {
            provider = provider.with_cache(cache.clone());
        }
        provider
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

    /// Apre un archivio in chiaro, senza password.
    pub fn open_plaintext(path: impl AsRef<Path>, base: Currency) -> Result<Self, ApiError> {
        Ok(Self::new(Store::open_plaintext(path)?, base))
    }

    /// Crea un archivio nuovo.
    pub fn create(
        path: impl AsRef<Path>,
        dek: cifra_crypto::SecretKey,
        base: Currency,
    ) -> Result<Self, ApiError> {
        Ok(Self::new(Store::create(path, dek)?, base))
    }

    /// Crea un archivio nuovo senza cifratura.
    pub fn create_plaintext(path: impl AsRef<Path>, base: Currency) -> Result<Self, ApiError> {
        Ok(Self::new(Store::create_plaintext(path)?, base))
    }

    /// Toglie la cifratura dall'archivio corrente e lo riscrive in chiaro.
    pub fn disable_encryption(&mut self) -> Result<(), ApiError> {
        self.store.disable_encryption()?;
        Ok(())
    }

    pub fn is_encrypted(&self) -> bool {
        self.store.is_encrypted()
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
            encrypted: self.store.is_encrypted(),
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
        // Il portafoglio e le valutazioni possono usare una valuta diversa da
        // quella dei conti: se il titolo è in USD, senza il cambio USD→base la
        // valorizzazione fallirebbe anche se non esiste un conto USD.
        for security in self.store.securities()? {
            currencies.insert(security.currency);
        }
        for valuation in self.store.valuations()? {
            currencies.insert(valuation.value.currency());
        }
        currencies.remove(&self.base);
        if currencies.is_empty() {
            return Err(ApiError::Invalid(
                "nessuna coppia da scaricare: aggiungi un conto o uno strumento in valuta estera"
                    .into(),
            ));
        }
        let provider = self.yahoo_provider(base_url);
        let mut points = Vec::new();
        let mut cache_status = "hit";
        let mut cache_age_seconds = None;
        let mut warning = None;
        let mut fetched_at = chrono::Utc::now().to_rfc3339();
        for quote in currencies {
            let symbol = market::yahoo_fx_symbol(self.base, quote);
            let series = provider
                .series_between(&symbol, from, to, "1d")
                .map_err(|error| map_yahoo_error(error, &symbol))?;
            if series.cache_status.as_str() == "stale" {
                cache_status = "stale";
            } else if series.cache_status.as_str() == "miss" && cache_status == "hit" {
                cache_status = "miss";
            } else if series.cache_status.as_str() == "refreshed" && cache_status == "hit" {
                cache_status = "refreshed";
            }
            if cache_age_seconds.is_none() {
                cache_age_seconds = series.cache_age_seconds;
            }
            if warning.is_none() {
                warning = series.warning.clone();
            }
            if points.is_empty() {
                fetched_at = series.fetched_at.clone();
            }
            points.extend(series.bars.into_iter().map(|bar| FxPoint {
                on: bar.on,
                base: self.base,
                quote,
                value: bar.close,
                source: market::YAHOO_SERIES_SOURCE.to_string(),
            }));
        }
        let count = self.store.upsert_fx_many(&points)? as u32;
        self.store.meta_set("last_fx_fetch", &fetched_at)?;
        Ok(FxHistoryResultDto {
            source: market::YAHOO_SERIES_SOURCE.into(),
            from: format_date(from),
            to: format_date(to),
            fetched_at,
            count,
            cache_status: cache_status.into(),
            cache_age_seconds,
            warning,
        })
    }

    /// Serie storica Yahoo per un simbolo configurabile. La cache e locale e
    /// non modifica il vault: l'unica scrittura nel vault avviene per i cambi.
    pub fn yahoo_series(&self, request: &YahooSeriesRequest) -> Result<YahooSeriesDto, ApiError> {
        self.yahoo_series_from(request, market::YAHOO_FX_CHART_URL)
    }

    /// Variante con endpoint esplicito per test offline e fixture.
    pub fn yahoo_series_from(
        &self,
        request: &YahooSeriesRequest,
        base_url: &str,
    ) -> Result<YahooSeriesDto, ApiError> {
        if !request.consent {
            return Err(ApiError::Conflict(
                "consenso di rete assente: nessuna richiesta effettuata".into(),
            ));
        }
        let ttl = request.ttl_seconds.unwrap_or(900);
        if ttl > 86_400 {
            return Err(ApiError::Invalid(
                "il TTL della cache non puo superare 24 ore".into(),
            ));
        }
        let mut provider = self.yahoo_provider(base_url);
        if let Some(cache) = &self.yahoo_cache {
            provider = provider.with_cache(
                cache
                    .clone()
                    .with_ttl(std::time::Duration::from_secs(u64::from(ttl))),
            );
        }
        let series = provider
            .series(&request.symbol, &request.range, &request.interval)
            .map_err(|error| map_yahoo_error(error, request.symbol.trim()))?;
        yahoo_series_dto(series)
    }

    /// Importa le chiusure giornaliere Yahoo per lo strumento indicato.
    ///
    /// Il simbolo è il ticker dello strumento, mai un valore del browser. I
    /// punti vengono salvati con fonte `Yahoo Finance`; un prezzo manuale o
    /// CSV alla stessa data resta separato e continua ad avere priorità nella
    /// valorizzazione. L'intero import è un unico passo annullabile.
    pub fn import_yahoo_prices(
        &mut self,
        request: &YahooPriceImportRequest,
    ) -> Result<YahooPriceImportDto, ApiError> {
        self.import_yahoo_prices_from(request, market::YAHOO_FX_CHART_URL)
    }

    /// Variante con endpoint esplicito per i test offline.
    pub fn import_yahoo_prices_from(
        &mut self,
        request: &YahooPriceImportRequest,
        base_url: &str,
    ) -> Result<YahooPriceImportDto, ApiError> {
        self.snapshot_command(|api| api.import_yahoo_prices_from_inner(request, base_url))
    }

    fn import_yahoo_prices_from_inner(
        &mut self,
        request: &YahooPriceImportRequest,
        base_url: &str,
    ) -> Result<YahooPriceImportDto, ApiError> {
        if !request.consent {
            return Err(ApiError::Conflict(
                "consenso di rete assente: nessuna richiesta effettuata".into(),
            ));
        }
        let security = self.load_security(Some(&request.security_id))?;
        let symbol = security
            .ticker
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                ApiError::Invalid(
                    "ticker Yahoo mancante: lo strumento non ha un simbolo importabile".into(),
                )
            })?
            .to_string();
        let from = parse_date(&request.from)?;
        let to = parse_date(&request.to)?;
        if from > to {
            return Err(ApiError::Invalid(
                "la data iniziale dello storico è successiva a quella finale".into(),
            ));
        }
        let provider = self.yahoo_provider(base_url);
        let series = provider
            .series_between(&symbol, from, to, "1d")
            .map_err(|error| map_yahoo_error(error, &symbol))?;
        if series.bars.is_empty() {
            return Err(ApiError::Invalid(
                "serie Yahoo vuota: nessun prezzo importato".into(),
            ));
        }
        let Some(currency) = series.currency.as_deref() else {
            return Err(ApiError::Invalid(
                "Yahoo non ha dichiarato la valuta: nessun prezzo importato".into(),
            ));
        };
        if !currency.eq_ignore_ascii_case(security.currency.code()) {
            return Err(ApiError::Invalid(format!(
                "valuta Yahoo {currency} diversa da {}",
                security.currency.code()
            )));
        }
        let warning = series.warning.clone();
        let fetched_at = series.fetched_at.clone();
        let imported = series.bars.len() as u32;
        for bar in &series.bars {
            self.store.upsert_price(&PricePoint {
                security_id: security.id,
                on: bar.on,
                value: bar.close,
                currency: security.currency,
                source: market::YAHOO_SERIES_SOURCE.into(),
                fetched_at: Some(fetched_at.clone()),
            })?;
        }
        Ok(YahooPriceImportDto {
            bundle: bundle_for(self, chrono::Utc::now().date_naive())?,
            source: market::YAHOO_SERIES_SOURCE.into(),
            symbol,
            currency: security.currency.code().to_string(),
            from: from.format("%Y-%m-%d").to_string(),
            to: to.format("%Y-%m-%d").to_string(),
            fetched_at,
            imported,
            cache_status: series.cache_status.as_str().into(),
            cache_age_seconds: series.cache_age_seconds,
            warning,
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

    /// Osservazioni del periodo con conteggi, totali e regola, silenziate escluse.
    pub fn insights(&self, request: &InsightsRequest) -> Result<InsightsDto, ApiError> {
        let period = Period::new(parse_date(&request.from)?, parse_date(&request.to)?)?;
        let silenced = self.silenced_insight_ids()?;
        let visible: Vec<engine::Insight> = self
            .insights_with_concentration(period)?
            .into_iter()
            .filter(|insight| !silenced.contains(&insight.id))
            .collect();
        let summary = engine::insights_summary(&visible, self.base)?;
        Ok(InsightsDto {
            from: format_date(period.start),
            to: format_date(period.end),
            label: capitalize(&period.label_it()),
            items: visible.iter().map(insight_dto).collect(),
            kinds: summary
                .kinds
                .iter()
                .map(|row| InsightKindTotalDto {
                    kind: insight_kind_key(row.kind).into(),
                    count: row.count,
                    total: MoneyDto::from(&row.total),
                })
                .collect(),
            subscriptions_monthly: MoneyDto::from(&summary.subscriptions_monthly),
            anomalies_total: MoneyDto::from(&summary.anomalies_total),
            concentration_total: MoneyDto::from(&summary.concentration_total),
            total_amount: MoneyDto::from(&summary.total_amount),
            total: summary.total,
            missing: if summary.total == 0 && silenced.is_empty() {
                Some(
                    "nessuna osservazione sui movimenti del periodo e dei dodici mesi precedenti: servono almeno tre addebiti ricorrenti, una categoria sopra la norma o una posizione sopra la soglia"
                        .into(),
                )
            } else {
                None
            },
            silenced: silenced.iter().cloned().collect(),
            rule: engine::INSIGHTS_RULE.into(),
        })
    }

    /// Buste (obiettivi di spesa) alla data indicata, con versamenti e regola.
    pub fn envelopes(&self, request: &EnvelopesRequest) -> Result<EnvelopesDto, ApiError> {
        envelopes_dto(&self.store, parse_date(&request.as_of)?, self.base)
    }

    /// Crea o modifica una busta e restituisce il rapporto aggiornato.
    pub fn envelope_save(
        &mut self,
        request: &EnvelopeSaveRequest,
    ) -> Result<EnvelopesDto, ApiError> {
        self.snapshot_command(|api| api.envelope_save_inner(request))
    }

    fn envelope_save_inner(
        &mut self,
        request: &EnvelopeSaveRequest,
    ) -> Result<EnvelopesDto, ApiError> {
        let name = request.name.trim();
        if name.is_empty() {
            return Err(ApiError::Invalid("la busta ha bisogno di un nome".into()));
        }
        let target = parse_envelope_money(&request.target, "obiettivo", self.base)?;
        if target.is_zero() {
            return Err(ApiError::Invalid("l'obiettivo deve essere positivo".into()));
        }
        let allocated = parse_envelope_money(&request.allocated, "riservato", self.base)?;
        let monthly = parse_envelope_money(&request.monthly, "versamento mensile", self.base)?;
        let target_on = parse_date(&request.target_on)?;
        let mut goal = match request.id.as_deref() {
            Some(id) => self
                .store
                .goals()?
                .into_iter()
                .find(|goal| goal.id.to_string() == id)
                .ok_or_else(|| ApiError::NotFound("busta".into()))?,
            None => cifra_domain::Goal::new(name, target, target_on),
        };
        goal.name = name.into();
        goal.target = target;
        goal.target_on = target_on;
        goal.allocated = allocated;
        goal.monthly = monthly;
        self.store.upsert_goal(&goal)?;
        envelopes_dto(&self.store, parse_date(&request.as_of)?, self.base)
    }

    /// Rimuove una busta e restituisce il rapporto aggiornato.
    pub fn envelope_delete(
        &mut self,
        request: &EnvelopeDeleteRequest,
    ) -> Result<EnvelopesDto, ApiError> {
        self.snapshot_command(|api| api.envelope_delete_inner(request))
    }

    fn envelope_delete_inner(
        &mut self,
        request: &EnvelopeDeleteRequest,
    ) -> Result<EnvelopesDto, ApiError> {
        self.store.delete_goal(&request.id)?;
        envelopes_dto(&self.store, parse_date(&request.as_of)?, self.base)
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

    /// Confronto fra due periodi per categoria, con differenze e voci nuove o sparite.
    pub fn compare(&self, request: &ComparisonRequest) -> Result<ComparisonDto, ApiError> {
        let period = Period::new(parse_date(&request.from)?, parse_date(&request.to)?)?;
        let mode = match request.mode.trim().to_lowercase().as_str() {
            "previous" => engine::ComparisonMode::Previous,
            "year" => engine::ComparisonMode::Year,
            "custom" => {
                let (Some(from), Some(to)) = (request.from_b.as_deref(), request.to_b.as_deref())
                else {
                    return Err(ApiError::Invalid(
                        "periodo personalizzato senza date di confronto".into(),
                    ));
                };
                engine::ComparisonMode::Custom(Period::new(parse_date(from)?, parse_date(to)?)?)
            }
            other => {
                return Err(ApiError::Invalid(format!(
                    "modalità di confronto non valida: {other}"
                )))
            }
        };
        let report = engine::period_comparison(&self.store, period, mode, self.base)?;
        Ok(comparison_dto(&report, request.mode.trim().to_lowercase()))
    }

    /// Risparmio del periodo, riserva in mesi e tendenza su più periodi.
    pub fn savings(&self, request: &SavingsRequest) -> Result<SavingsDto, ApiError> {
        let period = Period::new(parse_date(&request.from)?, parse_date(&request.to)?)?;
        let report = engine::savings_report(&self.store, period, request.months, self.base)?;
        Ok(savings_dto(&report))
    }

    /// Previsione della liquidità mese per mese dalle scadenze note.
    pub fn cashflow(&self, request: &CashflowRequest) -> Result<CashflowDto, ApiError> {
        let period = Period::new(parse_date(&request.from)?, parse_date(&request.to)?)?;
        let forecast = engine::cashflow_forecast(&self.store, period, request.months, self.base)?;
        Ok(cashflow_dto(&forecast))
    }

    /// Calendario di scadenze e ricorrenze con totali per mese e per tipo.
    pub fn schedule(&self, request: &ScheduleRequest) -> Result<ScheduleDto, ApiError> {
        let from = parse_date(&request.from)?;
        let months = request.months.clamp(1, 24);
        schedule_dto(&self.store, from, months, self.base)
    }

    /// L'Agenda del giorno: scadenze entro trenta giorni, conti con movimenti
    /// non riconciliati, import rimasti in bozza, prezzi e cambi vecchi.
    ///
    /// Ordine, orizzonte, soglia dei dati vecchi e conteggi li decide il
    /// motore (`engine::agenda_report`); l'API legge l'archivio e formatta.
    pub fn agenda(&self, request: &AgendaRequest) -> Result<AgendaDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let schedule = engine::schedule_overview(&self.store, as_of, 2, self.base)?;

        let mut per_account: HashMap<AccountId, (u32, Option<NaiveDate>)> = HashMap::new();
        for detail in self.store.postings_detail(None)? {
            if detail.status == EntryStatus::Reconciled
                || !detail.account_kind.is_balance_sheet()
                || detail.booked_on > as_of
            {
                continue;
            }
            let slot = per_account.entry(detail.account_id).or_insert((0, None));
            slot.0 += 1;
            slot.1 = Some(
                slot.1
                    .map_or(detail.booked_on, |last| last.max(detail.booked_on)),
            );
        }
        let accounts: Vec<engine::AgendaAccount> = self
            .store
            .accounts()?
            .into_iter()
            .filter(|account| account.kind.is_balance_sheet())
            .filter_map(|account| {
                per_account
                    .get(&account.id)
                    .map(|(unreconciled, last)| engine::AgendaAccount {
                        id: account.id.to_string(),
                        name: account.name.clone(),
                        unreconciled: *unreconciled,
                        last: *last,
                    })
            })
            .collect();

        let imports: Vec<engine::AgendaImport> = self
            .import_batches()?
            .into_iter()
            .filter(|batch| batch.status == "draft")
            .map(|batch| engine::AgendaImport {
                id: batch.id,
                source: batch.source_name,
                rows: batch.row_count,
                imported_on: batch.imported_at,
            })
            .collect();

        let mut stale: Vec<engine::AgendaStale> = Vec::new();
        for position in invest_portfolio::portfolio(&self.store, as_of, self.base)?.positions {
            if let Some(on) = position.price_on {
                stale.push(engine::AgendaStale {
                    kind: engine::AgendaStaleKind::Price,
                    label: position.name,
                    on,
                    days: 0,
                });
            }
        }
        let mut seen_pairs = std::collections::HashSet::new();
        for point in self.store.fx_rates(5_000)? {
            if point.quote != self.base {
                continue;
            }
            let pair = (
                point.base.code().to_string(),
                point.quote.code().to_string(),
            );
            if !seen_pairs.insert(pair) {
                continue;
            }
            stale.push(engine::AgendaStale {
                kind: engine::AgendaStaleKind::Fx,
                label: format!("{}/{}", point.base.code(), point.quote.code()),
                on: point.on,
                days: 0,
            });
        }

        let report = engine::agenda_report(&schedule, accounts, imports, stale, as_of);
        let counts = AgendaCountsDto {
            due: report.due.len() as u32,
            overdue: report.overdue,
            due_soon: report.due_soon,
            due_later: report.due_later,
            accounts: report.accounts.len() as u32,
            imports: report.imports.len() as u32,
            stale: report.stale.len() as u32,
        };
        Ok(AgendaDto {
            // La data di riferimento resta ISO: la pagina la rimanda al motore
            // per la stessa agenda, senza riconversioni nel front-end.
            as_of: as_of.format("%Y-%m-%d").to_string(),
            horizon_days: report.horizon_days,
            stale_after_days: report.stale_after_days,
            counts,
            due: report
                .due
                .iter()
                .map(|item| AgendaDueDto {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    date: format_date(item.date),
                    amount: MoneyDto::from(&item.amount),
                    days: item.days,
                    kind: item.kind.key().into(),
                    kind_label: schedule_kind_label(item.kind).into(),
                    cadence: schedule_cadence_label(item.cadence).into(),
                    cadence_label: schedule_cadence_label(item.cadence).into(),
                    state: item.state.key().into(),
                    state_label: schedule_state_label(item.state).into(),
                    category: item.category.clone(),
                    source: item.source.into(),
                })
                .collect(),
            accounts: report
                .accounts
                .iter()
                .map(|account| AgendaAccountDto {
                    id: account.id.clone(),
                    name: account.name.clone(),
                    unreconciled: account.unreconciled,
                    last: account.last.map(format_date),
                })
                .collect(),
            imports: report
                .imports
                .iter()
                .map(|batch| AgendaImportDto {
                    id: batch.id.clone(),
                    source: batch.source.clone(),
                    rows: batch.rows,
                    imported_on: batch.imported_on.clone(),
                })
                .collect(),
            stale: report
                .stale
                .iter()
                .map(|item| AgendaStaleDto {
                    kind: item.kind.key().into(),
                    label: item.label.clone(),
                    date: format_date(item.on),
                    days: item.days,
                })
                .collect(),
            fiscal: AgendaFiscalDto {
                available: false,
                note: report.fiscal,
            },
            missing: report.missing,
            rule: report.rule,
        })
    }

    /// Aggiunge una scadenza e restituisce il calendario aggiornato.
    pub fn schedule_set(&mut self, request: &ScheduleSetRequest) -> Result<ScheduleDto, ApiError> {
        self.snapshot_command(|api| api.schedule_set_inner(request))
    }

    fn schedule_set_inner(
        &mut self,
        request: &ScheduleSetRequest,
    ) -> Result<ScheduleDto, ApiError> {
        let currency = Currency::from_code(&request.amount.currency)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let account_id = match request.account_id.as_deref() {
            Some(id) => uuid::Uuid::parse_str(id)
                .ok()
                .map(cifra_domain::AccountId)
                .ok_or_else(|| ApiError::Invalid("conto non valido".into()))?,
            None => self
                .store
                .accounts()?
                .into_iter()
                .find(|account| account.kind == AccountKind::Asset)
                .map(|account| account.id)
                .ok_or_else(|| ApiError::NotFound("conto".into()))?,
        };
        let cadence = schedule_cadence(&request.cadence)?;
        let category_id = match request.category_id.as_deref() {
            Some(id) => Some(
                uuid::Uuid::parse_str(id)
                    .map(cifra_domain::CategoryId)
                    .map_err(|_| ApiError::Invalid("categoria non valida".into()))?,
            ),
            None => None,
        };
        let mut item = cifra_domain::ScheduledItem::new(
            &request.name,
            Money::from_minor(request.amount.minor, currency),
            parse_date(&request.next_on)?,
            cadence,
            account_id,
        );
        item.category_id = category_id;
        item.automatic = request.automatic;
        self.store.upsert_scheduled(&item)?;
        let from = parse_date(&request.from)?;
        schedule_dto(&self.store, from, request.months.clamp(1, 24), self.base)
    }

    /// Cancella una scadenza e restituisce il calendario aggiornato.
    pub fn schedule_delete(
        &mut self,
        request: &ScheduleDeleteRequest,
    ) -> Result<ScheduleDto, ApiError> {
        self.snapshot_command(|api| api.schedule_delete_inner(request))
    }

    fn schedule_delete_inner(
        &mut self,
        request: &ScheduleDeleteRequest,
    ) -> Result<ScheduleDto, ApiError> {
        self.store
            .delete_scheduled(&request.id)
            .map_err(|error| match error {
                cifra_store::StoreError::MissingEntity(_) => ApiError::NotFound("scadenza".into()),
                other => ApiError::Store(other),
            })?;
        let from = parse_date(&request.from)?;
        schedule_dto(&self.store, from, request.months.clamp(1, 24), self.base)
    }

    /// Riepilogo budget per finestra mensile o annuale: righe, totali,
    /// conteggi, avvisi e stato per ciascun budget.
    pub fn budget(&self, request: &BudgetRequest) -> Result<BudgetDto, ApiError> {
        let period = Period::new(parse_date(&request.start)?, parse_date(&request.end)?)?;
        let window = budget_window(&request.window)?;
        budget_dto(&self.store, period, window, self.base)
    }

    /// Inserisce o aggiorna un budget e restituisce il riepilogo aggiornato.
    pub fn budget_set(&mut self, request: &BudgetSetRequest) -> Result<BudgetDto, ApiError> {
        self.snapshot_command(|api| api.budget_set_inner(request))
    }

    fn budget_set_inner(&mut self, request: &BudgetSetRequest) -> Result<BudgetDto, ApiError> {
        let category = uuid::Uuid::parse_str(&request.category_id)
            .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
        let category_id = cifra_domain::CategoryId(category);
        if self.store.category(category_id)?.is_none() {
            return Err(ApiError::NotFound("categoria".into()));
        }
        let currency = Currency::from_code(&request.amount.currency)
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        let mut budget = cifra_domain::Budget::new(
            category_id,
            parse_date(&request.period_start)?,
            request.months.clamp(1, 12),
            Money::from_minor(request.amount.minor, currency),
        );
        budget.carry_over = request.carry_over;
        self.store.upsert_budget(&budget)?;
        let period = Period::new(parse_date(&request.start)?, parse_date(&request.end)?)?;
        let window = budget_window(&request.window)?;
        budget_dto(&self.store, period, window, self.base)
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
        // Il patrimonio a inizio periodo si misura il giorno prima: lo stesso
        // istante in cui il periodo comincia a contare. Se quella data non ha
        // il cambio necessario la variazione resta fuori dal quadro, invece di
        // far fallire la pagina.
        let net_start = engine::net_worth(
            &self.store,
            period.start.pred_opt().unwrap_or(period.start),
            self.base,
        )
        .ok();
        let annotations = engine::overview_annotations(&statement, net_start.as_ref(), &net_worth)
            .iter()
            .map(overview_note)
            .collect();
        let empty = statement.total_income.is_zero() && statement.total_expenses.is_zero();
        let year = self.overview_year(period)?;

        Ok(OverviewDto {
            period_label: period.label_it(),
            period_start: format_date(period.start),
            period_end: format_date(period.end),
            base: self.base.code().to_string(),
            net_worth: net_worth_dto(&net_worth),
            statement: statement_dto(&statement),
            sankey: sankey_dto(&sankey),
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
            empty,
            annotations,
            year,
            rule: engine::OVERVIEW_RULE.to_string(),
        })
    }

    /// Andamento del portafoglio nell'anno di calendario del periodo scelto.
    ///
    /// Il benchmark è il primo dell'archivio: senza quotazioni per l'anno lo
    /// scostamento resta scoperto e la nota lo dichiara, invece di sparire.
    fn overview_year(&self, period: Period) -> Result<OverviewYearDto, ApiError> {
        let year = Period::year(period.end.year())?;
        let performance = invest_portfolio::period_performance(&self.store, year, self.base)?;
        let benchmarks = self.store.benchmarks()?;
        let mut benchmark_name = None;
        let mut benchmark_return = None;
        let mut difference = None;
        let mut partial = false;
        if let Some(benchmark) = benchmarks.first() {
            match invest_portfolio::benchmark_comparison(&self.store, benchmark.id, year, self.base)
            {
                Ok(comparison) => {
                    benchmark_name = Some(comparison.name);
                    benchmark_return = comparison.benchmark_return.map(percent);
                    difference = comparison.difference.map(percent);
                }
                Err(cifra_invest::portfolio::PortfolioError::BenchmarkMissingPoint(_)) => {
                    benchmark_name = Some(benchmark.name.clone());
                    partial = true;
                }
                Err(error) => return Err(error.into()),
            }
        }
        let note = if benchmark_name.is_none() {
            "rendimento del portafoglio nell'anno di calendario calcolato dal motore sui movimenti e sui prezzi dell'archivio; nessun benchmark in archivio, quindi lo scostamento non è calcolato; nessuna previsione".to_string()
        } else if partial {
            "rendimento del portafoglio nell'anno di calendario calcolato dal motore sui movimenti e sui prezzi dell'archivio; il benchmark non ha quotazioni per tutto l'anno, quindi lo scostamento non è calcolato; nessuna previsione".to_string()
        } else {
            "rendimento del portafoglio nell'anno di calendario calcolato dal motore sui movimenti e sui prezzi dell'archivio; scostamento sul primo benchmark dell'archivio; nessuna previsione".to_string()
        };
        Ok(OverviewYearDto {
            start: format_date(performance.start),
            end: format_date(performance.end),
            start_value: MoneyDto::from(&performance.start_value),
            end_value: MoneyDto::from(&performance.end_value),
            net_flows: MoneyDto::from(&performance.net_flows),
            return_rate: performance.return_rate.map(percent),
            benchmark_name,
            benchmark_return,
            difference,
            note,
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

    /// Somma di una selezione di righe del registro.
    ///
    /// Formula: per ogni posting selezionato, `totale[valuta] += importo`.
    /// I totali restano separati per valuta, perché sommare valute diverse
    /// senza cambio non è un'operazione lecita. L'aritmetica e la formattazione
    /// vivono qui: il front-end mostra i testi che riceve.
    pub fn ledger_selection(
        &self,
        request: &LedgerSelectionRequest,
    ) -> Result<LedgerSelectionDto, ApiError> {
        let mut wanted: HashSet<&str> = HashSet::new();
        for id in &request.posting_ids {
            wanted.insert(id.as_str());
        }
        let mut totals: BTreeMap<String, Money> = BTreeMap::new();
        let mut found: HashSet<String> = HashSet::new();
        for detail in self.store.postings_detail(None)? {
            // Le righe a importo zero non compaiono nel registro: non entrano
            // nella somma nemmeno se qualcuno le chiede.
            if detail.amount.is_zero() {
                continue;
            }
            let posting = detail.posting_id.to_string();
            if !wanted.contains(posting.as_str()) {
                continue;
            }
            let code = detail.amount.currency().code().to_string();
            let running = totals
                .get(&code)
                .cloned()
                .unwrap_or_else(|| Money::zero(detail.amount.currency()));
            totals.insert(code, running.checked_add(detail.amount)?);
            found.insert(posting);
        }
        Ok(LedgerSelectionDto {
            count: found.len(),
            missing: wanted.len().saturating_sub(found.len()),
            totals: totals.values().map(MoneyDto::from).collect(),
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

    /// INV-1 — Registro del portafoglio con i filtri applicati dal motore.
    pub fn portfolio_register(
        &self,
        request: &PortfolioRegisterRequest,
    ) -> Result<PortfolioRegisterDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let account = match request
            .account_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        {
            Some(id) => Some(AccountId(
                uuid::Uuid::parse_str(id)
                    .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
            )),
            None => None,
        };
        let kind = request
            .kind
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(security_kind_from_code)
            .transpose()?;
        let currency = request
            .currency
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|code| {
                Currency::from_code(code).map_err(|error| ApiError::Invalid(error.to_string()))
            })
            .transpose()?;
        let register = cifra_invest::portfolio_register(
            &self.store,
            as_of,
            self.base,
            cifra_invest::PortfolioFilter {
                account,
                kind,
                currency,
            },
        )?;
        Ok(PortfolioRegisterDto {
            as_of: as_of.format("%Y-%m-%d").to_string(),
            base: self.base.code().to_string(),
            lines: register
                .lines
                .into_iter()
                .map(|line| PortfolioLineDto {
                    security_id: line.security_id.0.to_string(),
                    name: line.name,
                    kind: security_kind_code(line.kind).to_string(),
                    kind_label: security_kind_label(line.kind).to_string(),
                    currency: line.currency.code().to_string(),
                    accounts: line
                        .accounts
                        .into_iter()
                        .map(|share| PortfolioLineAccountDto {
                            id: share.id,
                            name: share.name,
                            quantity: share.quantity.to_string(),
                        })
                        .collect(),
                    quantity: line.quantity.to_string(),
                    average_cost: line.average_cost.to_string(),
                    price: line.price.to_string(),
                    cost: MoneyDto::from(line.cost),
                    market_value: MoneyDto::from(line.market_value),
                    unrealized_gain: MoneyDto::from(line.unrealized_gain),
                    realized_gain: MoneyDto::from(line.realized_gain),
                    weight: line.weight.to_string(),
                    priced: line.priced,
                    price_on: line.price_on.map(|on| on.format("%Y-%m-%d").to_string()),
                })
                .collect(),
            accounts: register
                .accounts
                .into_iter()
                .map(|(id, label)| PortfolioOptionDto { id, label })
                .collect(),
            kinds: register
                .kinds
                .into_iter()
                .map(|kind| PortfolioOptionDto {
                    id: security_kind_code(kind).to_string(),
                    label: security_kind_label(kind).to_string(),
                })
                .collect(),
            currencies: register
                .currencies
                .into_iter()
                .map(|currency| PortfolioOptionDto {
                    id: currency.code().to_string(),
                    label: currency.code().to_string(),
                })
                .collect(),
            total_value: MoneyDto::from(register.total_value),
            total_cost: MoneyDto::from(register.total_cost),
            unrealized_gain: MoneyDto::from(register.unrealized_gain),
            realized_gain: MoneyDto::from(register.realized_gain),
            matching: register.matching as u32,
            limit: register.limit as u32,
            truncated: register.truncated,
            empty: register.empty.map(str::to_string),
            rule: cifra_invest::PORTFOLIO_RULE.to_string(),
        })
    }

    /// INV-1a — Scheda di uno strumento: posizione, lotti, contributi,
    /// movimenti, proventi e storico prezzi, tutti dal motore.
    pub fn security_card(
        &self,
        request: &SecurityCardRequest,
    ) -> Result<SecurityCardDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let security_id = SecurityId(
            uuid::Uuid::parse_str(request.security_id.trim())
                .map_err(|_| ApiError::Invalid("strumento non valido".into()))?,
        );
        let card = cifra_invest::security_card(&self.store, as_of, self.base, security_id)?
            .ok_or_else(|| ApiError::Invalid("strumento non trovato".into()))?;
        let mut securities: Vec<SecurityCardOptionDto> = self
            .store
            .securities()?
            .into_iter()
            .map(|security| SecurityCardOptionDto {
                // Il ticker resta nell'anagrafica: nel selettore a margine
                // starebbe troncato.
                label: security.name.clone(),
                id: security.id.0.to_string(),
            })
            .collect();
        securities.sort_by(|a, b| a.label.cmp(&b.label));
        Ok(SecurityCardDto {
            as_of: as_of.format("%Y-%m-%d").to_string(),
            base: self.base.code().to_string(),
            security: SecurityCardSecurityDto {
                id: card.security.id.0.to_string(),
                name: card.security.name,
                kind: security_kind_code(card.security.kind).to_string(),
                kind_label: security_kind_label(card.security.kind).to_string(),
                ticker: card.security.ticker,
                isin: card.security.isin,
                currency: card.security.currency.code().to_string(),
                ter: card.security.ter.map(|ter| ter.to_string()),
            },
            position: SecurityCardPositionDto {
                quantity: card.position.quantity.to_string(),
                average_cost: card.position.average_cost.to_string(),
                price: card.position.price.to_string(),
                price_on: card
                    .position
                    .price_on
                    .map(|on| on.format("%Y-%m-%d").to_string()),
                priced: card.position.priced,
                cost: MoneyDto::from(card.position.cost),
                market_value: MoneyDto::from(card.position.market_value),
                unrealized_gain: MoneyDto::from(card.position.unrealized_gain),
                weight: card.position.weight.to_string(),
            },
            contributions: SecurityCardContributionsDto {
                unrealized_gain: MoneyDto::from(card.contributions.unrealized_gain),
                realized_gain: MoneyDto::from(card.contributions.realized_gain),
                income: MoneyDto::from(card.contributions.income),
                total: MoneyDto::from(card.contributions.total),
            },
            lots: card
                .lots
                .into_iter()
                .map(|lot| SecurityCardLotDto {
                    id: lot.id,
                    account: lot.account,
                    acquired_on: lot.acquired_on.format("%Y-%m-%d").to_string(),
                    quantity_open: lot.quantity_open.to_string(),
                    quantity_disposed: lot.quantity_disposed.to_string(),
                    unit_cost: lot.unit_cost.to_string(),
                    cost_currency: lot.cost_currency.code().to_string(),
                    cost: MoneyDto::from(lot.cost),
                    market_value: MoneyDto::from(lot.market_value),
                    unrealized_gain: MoneyDto::from(lot.unrealized_gain),
                    realized_gain: MoneyDto::from(lot.realized_gain),
                    status: lot.status,
                })
                .collect(),
            movements: card
                .movements
                .into_iter()
                .map(|movement| SecurityCardMovementDto {
                    on: movement.on.format("%Y-%m-%d").to_string(),
                    kind: movement.kind,
                    quantity: movement.quantity.map(|value| value.to_string()),
                    unit_price: movement.unit_price.map(|value| value.to_string()),
                    amount: MoneyDto::from(movement.amount),
                    memo: movement.memo,
                })
                .collect(),
            prices: card
                .prices
                .into_iter()
                .map(|price| SecurityCardPriceDto {
                    on: price.on.format("%Y-%m-%d").to_string(),
                    value: price.value.to_string(),
                })
                .collect(),
            securities,
            rule: card.rule.to_string(),
            missing: card.missing,
        })
    }

    /// INV-2 — Operazioni: acquisti, vendite, proventi, split e trasferimenti
    /// del periodo, con filtri e totali calcolati dal motore.
    pub fn security_operations(
        &self,
        request: &SecurityOperationsRequest,
    ) -> Result<SecurityOperationsDto, ApiError> {
        let mut from = parse_date(&request.from)?;
        let to = parse_date(&request.to)?;
        let ranges = security_operations_ranges(to);
        let range = request
            .range
            .as_deref()
            .map(str::trim)
            .filter(|range| !range.is_empty());
        if let Some(range) = range {
            let chosen = ranges
                .iter()
                .find(|entry| entry.0 == range)
                .ok_or_else(|| ApiError::Invalid("periodo non riconosciuto".into()))?;
            from = chosen.1;
        }
        if to < from {
            return Err(ApiError::Invalid(
                "la fine del periodo precede l'inizio".into(),
            ));
        }
        let account_id = match request.account_id.as_deref() {
            Some(value) if !value.trim().is_empty() => Some(AccountId(
                uuid::Uuid::parse_str(value.trim())
                    .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
            )),
            _ => None,
        };
        let security_id = match request.security_id.as_deref() {
            Some(value) if !value.trim().is_empty() => Some(SecurityId(
                uuid::Uuid::parse_str(value.trim())
                    .map_err(|_| ApiError::Invalid("strumento non valido".into()))?,
            )),
            _ => None,
        };
        let register = cifra_invest::security_operations_register(
            &self.store,
            from,
            to,
            self.base,
            &cifra_invest::SecurityOperationsFilter {
                kind: request
                    .kind
                    .as_deref()
                    .map(str::trim)
                    .filter(|kind| !kind.is_empty())
                    .map(ToString::to_string),
                account_id,
                security_id,
            },
        )?;
        Ok(SecurityOperationsDto {
            from: register.from.format("%Y-%m-%d").to_string(),
            to: register.to.format("%Y-%m-%d").to_string(),
            base: register.base.code().to_string(),
            rows: register
                .rows
                .into_iter()
                .map(|row| SecurityOperationRowDto {
                    kind_label: security_operation_kind_label(&row.kind).to_string(),
                    id: row.id,
                    on: row.on.format("%Y-%m-%d").to_string(),
                    kind: row.kind,
                    security_id: row.security_id.0.to_string(),
                    security_name: row.security_name,
                    security_currency: row.security_currency.code().to_string(),
                    account: row.account,
                    quantity: row.quantity.map(|value| value.to_string()),
                    unit_price: row.unit_price.map(|value| value.to_string()),
                    ratio: row.ratio.map(|value| value.to_string()),
                    amount: MoneyDto::from(row.amount),
                    fees: row.fees.map(MoneyDto::from),
                    memo: row.memo,
                    entry_id: row.entry_id,
                })
                .collect(),
            kinds: register
                .kinds
                .into_iter()
                .map(|option| SecurityCardOptionDto {
                    id: option.id,
                    label: option.label,
                })
                .collect(),
            accounts: register
                .accounts
                .into_iter()
                .map(|option| SecurityCardOptionDto {
                    id: option.id,
                    label: option.label,
                })
                .collect(),
            securities: register
                .securities
                .into_iter()
                .map(|option| SecurityCardOptionDto {
                    id: option.id,
                    label: option.label,
                })
                .collect(),
            range: range.map(ToString::to_string),
            ranges: ranges
                .into_iter()
                .map(|(id, from, to)| SecurityOperationsRangeDto {
                    id: id.to_string(),
                    from: from.format("%Y-%m-%d").to_string(),
                    to: to.format("%Y-%m-%d").to_string(),
                })
                .collect(),
            matching: register.matching as u32,
            limit: register.limit as u32,
            truncated: register.truncated,
            purchase_total: MoneyDto::from(register.purchase_total),
            sale_total: MoneyDto::from(register.sale_total),
            income_total: MoneyDto::from(register.income_total),
            fees_total: MoneyDto::from(register.fees_total),
            empty: register.empty,
            rule: register.rule.to_string(),
            missing: register.missing,
        })
    }

    /// INV-3 — Lotti e costo fiscale: lotti aperti e chiusi con costo,
    /// valore, plus/minus per lotto e metodo registrato sugli scarichi.
    pub fn security_lots(&self, request: &LotsRequest) -> Result<LotsRegisterDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let account_id = match request.account_id.as_deref() {
            Some(value) if !value.trim().is_empty() => Some(AccountId(
                uuid::Uuid::parse_str(value.trim())
                    .map_err(|_| ApiError::Invalid("conto non valido".into()))?,
            )),
            _ => None,
        };
        let security_id = match request.security_id.as_deref() {
            Some(value) if !value.trim().is_empty() => Some(SecurityId(
                uuid::Uuid::parse_str(value.trim())
                    .map_err(|_| ApiError::Invalid("strumento non valido".into()))?,
            )),
            _ => None,
        };
        let status = request
            .status
            .as_deref()
            .map(str::trim)
            .filter(|status| !status.is_empty());
        if let Some(status) = status {
            if status != "open" && status != "closed" {
                return Err(ApiError::Invalid("stato del lotto non riconosciuto".into()));
            }
        }
        let register = cifra_invest::lots_register(
            &self.store,
            as_of,
            self.base,
            &cifra_invest::LotsFilter {
                status: status.map(ToString::to_string),
                account_id,
                security_id,
            },
        )?;
        Ok(LotsRegisterDto {
            as_of: register.as_of.format("%Y-%m-%d").to_string(),
            base: register.base.code().to_string(),
            rows: register
                .rows
                .into_iter()
                .map(|row| LotRowDto {
                    id: row.id,
                    security_id: row.security_id.0.to_string(),
                    security_name: row.security_name,
                    account: row.account,
                    acquired_on: row.acquired_on.format("%Y-%m-%d").to_string(),
                    quantity_open: row.quantity_open.to_string(),
                    quantity_disposed: row.quantity_disposed.to_string(),
                    unit_cost: row.unit_cost.to_string(),
                    cost_currency: row.cost_currency.code().to_string(),
                    cost: MoneyDto::from(row.cost),
                    market_value: MoneyDto::from(row.market_value),
                    unrealized_gain: MoneyDto::from(row.unrealized_gain),
                    realized_gain: MoneyDto::from(row.realized_gain),
                    method: row.method,
                    method_label: row.method_label,
                    status: row.status,
                    priced: row.priced,
                })
                .collect(),
            accounts: register
                .accounts
                .into_iter()
                .map(|option| SecurityCardOptionDto {
                    id: option.id,
                    label: option.label,
                })
                .collect(),
            securities: register
                .securities
                .into_iter()
                .map(|option| SecurityCardOptionDto {
                    id: option.id,
                    label: option.label,
                })
                .collect(),
            matching: register.matching as u32,
            limit: register.limit as u32,
            truncated: register.truncated,
            open_count: register.open_count as u32,
            closed_count: register.closed_count as u32,
            open_cost: MoneyDto::from(register.open_cost),
            open_value: MoneyDto::from(register.open_value),
            unrealized_gain: MoneyDto::from(register.unrealized_gain),
            realized_gain: MoneyDto::from(register.realized_gain),
            empty: register.empty,
            rule: register.rule.to_string(),
            missing: register.missing,
        })
    }

    /// INV-4 — Performance: TWR, XIRR, attribuzione, benchmark e mesi.
    pub fn performance(
        &self,
        request: &PerformanceRequest,
    ) -> Result<PerformanceReportDto, ApiError> {
        let from = parse_date(&request.from)?;
        let to = parse_date(&request.to)?;
        if to < from {
            return Err(ApiError::Invalid(
                "la fine del periodo precede l'inizio".into(),
            ));
        }
        let report = cifra_invest::performance_report(&self.store, from, to, self.base)?;
        let percent = |value: Option<rust_decimal::Decimal>| value.map(|item| item.to_string());
        Ok(PerformanceReportDto {
            from: report.from.format("%Y-%m-%d").to_string(),
            to: report.to.format("%Y-%m-%d").to_string(),
            base: report.base.code().to_string(),
            start_value: MoneyDto::from(report.start_value),
            end_value: MoneyDto::from(report.end_value),
            net_flows: MoneyDto::from(report.net_flows),
            income: MoneyDto::from(report.income),
            fees: MoneyDto::from(report.fees),
            twr: percent(report.twr),
            twr_annualized: percent(report.twr_annualized),
            mwr: percent(report.mwr),
            mwr_period: percent(report.mwr_period),
            net_return: percent(report.net_return),
            net_return_period: percent(report.net_return_period),
            inflation: percent(report.inflation),
            real_return: percent(report.real_return),
            cost_impact: percent(report.cost_impact),
            attribution: PerformanceAttributionDto {
                starting_value: MoneyDto::from(report.attribution.starting_value),
                ending_value: MoneyDto::from(report.attribution.ending_value),
                net_flows: MoneyDto::from(report.attribution.net_flows),
                price_effect: MoneyDto::from(report.attribution.price_effect),
                income: MoneyDto::from(report.attribution.income),
                fx_effect: MoneyDto::from(report.attribution.fx_effect),
                costs: MoneyDto::from(report.attribution.costs),
                taxes: MoneyDto::from(report.attribution.taxes),
                residual: MoneyDto::from(report.attribution.residual),
            },
            benchmark: report.benchmark.map(|benchmark| PerformanceBenchmarkDto {
                name: benchmark.name,
                benchmark_return: percent(benchmark.benchmark_return),
                difference: percent(benchmark.difference),
                partial: benchmark.partial,
            }),
            periods: report
                .periods
                .into_iter()
                .map(|month| PerformanceMonthDto {
                    start: month.start.format("%Y-%m-%d").to_string(),
                    end: month.end.format("%Y-%m-%d").to_string(),
                    twr: percent(month.twr),
                    benchmark_return: percent(month.benchmark_return),
                    difference: percent(month.difference),
                })
                .collect(),
            rule: report.rule.to_string(),
            missing: report.missing,
        })
    }

    /// INV-5 — Allocazione: pesi per classe, area, valuta, settore ed emittente.
    pub fn allocation(&self, request: &AllocationRequest) -> Result<AllocationReportDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let report = invest_allocation(&self.store, as_of, self.base)?;
        Ok(AllocationReportDto {
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            total_value: MoneyDto::from(&report.total_value),
            dimensions: report
                .dimensions
                .into_iter()
                .map(|dimension| AllocationDimensionDto {
                    dimension: dimension.key.into(),
                    label: dimension.label.into(),
                    method: dimension.method.into(),
                    slices: dimension
                        .slices
                        .into_iter()
                        .map(|slice| AllocationShareDto {
                            label: slice.label,
                            value: MoneyDto::from(&slice.value),
                            weight: slice.weight.to_string(),
                        })
                        .collect(),
                })
                .collect(),
            concentration: ConcentrationDto {
                hhi: format_decimal(report.concentration.hhi),
                effective_positions: format_decimal(report.concentration.effective_positions),
                positions: report.concentration.positions,
            },
            missing: report.missing,
            empty: report.empty,
            rule: report.rule.to_string(),
            issuer_note: report.issuer_note.to_string(),
        })
    }

    /// INV-10 — Ribilanciamento: scostamenti per classe, «dove destinare i
    /// prossimi X €» (solo versamenti) e ribilanciamento completo. Solo
    /// calcolo: non esegue nessun versamento e non ordina acquisti o vendite.
    pub fn rebalance(&self, request: &RebalanceRequest) -> Result<RebalanceDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let contribution = parse_contribution(&request.contribution, self.base)?;
        rebalance_dto(&self.store, as_of, self.base, contribution)
    }

    /// INV-10 — Salva i pesi target per classe (sostituzione integrale) e
    /// restituisce il report calcolato. La scrittura passa dalla foto
    /// dell'archivio: in caso di errore lo store torna allo stato precedente.
    pub fn rebalance_targets_set(
        &mut self,
        request: &RebalanceTargetsSetRequest,
    ) -> Result<RebalanceDto, ApiError> {
        self.snapshot_command(|api| api.rebalance_targets_set_inner(request))
    }

    fn rebalance_targets_set_inner(
        &mut self,
        request: &RebalanceTargetsSetRequest,
    ) -> Result<RebalanceDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let contribution = parse_contribution(&request.contribution, self.base)?;
        let targets = parse_rebalance_targets(&request.targets)?;
        self.store.replace_allocation_targets(&targets)?;
        rebalance_dto(&self.store, as_of, self.base, contribution)
    }

    /// INV-6 — Rischio: misure di mercato, concentrazione e copertura dei rischi.
    pub fn risk(&self, request: &RiskRequest) -> Result<RiskDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        risk_dto(&self.store, as_of, self.base)
    }

    /// INV-7 — Costi: TER, commissioni, bollo e impatto composto. Il
    /// rendimento lordo è un'ipotesi dell'utente: vuoto = sezione impatto
    /// assente. Il bollo è calcolato solo con la regola dell'anno verificata
    /// (ADR 0006); senza di essa resta assente e il totale è parziale.
    pub fn costs(&self, request: &CostsRequest) -> Result<CostsDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let gross_return = if request.gross_return.trim().is_empty() {
            None
        } else {
            let value = parse_decimal_text(&request.gross_return, "rendimento lordo")?;
            if value <= Decimal::from(-1) || value > Decimal::from(10) {
                return Err(ApiError::Invalid(
                    "il rendimento lordo deve essere maggiore di -100% e al massimo 1000%".into(),
                ));
            }
            Some(value)
        };
        let annual_contribution = if request.annual_contribution.trim().is_empty() {
            Money::zero(self.base)
        } else {
            parse_money_text(&request.annual_contribution, "versamento annuo", self.base)?
        };
        let rules =
            bundled_year(as_of.year()).map_err(|error| ApiError::Invalid(error.to_string()))?;
        let verified = rules.as_ref().filter(|rules| rules.is_verified());
        let stamp_duty_status = match &rules {
            Some(rules) if rules.is_verified() => "verified",
            Some(_) => "unverified",
            None => "missing",
        };
        let report = costs_report(
            &self.store,
            as_of,
            self.base,
            verified,
            CostAssumptions::new(gross_return, annual_contribution),
        )
        .map_err(costs_error)?;
        Ok(CostsDto {
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            total_value: MoneyDto::from(&report.total_value),
            lines: report
                .lines
                .into_iter()
                .map(|line| CostLineDto {
                    name: line.name,
                    value: MoneyDto::from(&line.value),
                    ter: line.ter.map(|ter| ter.to_string()),
                    annual_cost: line.annual_cost.as_ref().map(MoneyDto::from),
                    covered: line.covered,
                })
                .collect(),
            ter_weighted: report
                .ter_weighted
                .map(|weighted| percent(weighted.round_dp(4))),
            ter_annual_cost: MoneyDto::from(&report.ter_annual_cost),
            coverage: percent(report.coverage.round_dp(4)),
            uncovered_value: MoneyDto::from(&report.uncovered_value),
            fees_annual: MoneyDto::from(&report.fees_annual),
            fees_period_start: format_date(report.fees_period_start),
            fees_period_end: format_date(report.fees_period_end),
            fees_operations: report.fees_operations as u32,
            stamp_duty_base: MoneyDto::from(&report.stamp_duty_base),
            stamp_duty: report.stamp_duty.as_ref().map(MoneyDto::from),
            stamp_duty_rate: report.stamp_duty_rate.map(|rate| rate.to_string()),
            stamp_duty_status: stamp_duty_status.into(),
            total_annual_cost: MoneyDto::from(&report.total_annual_cost),
            total_is_partial: report.total_is_partial,
            annual_cost_rate: report.annual_cost_rate.map(|rate| rate.to_string()),
            impact: report
                .impact
                .into_iter()
                .map(|point| CompoundImpactDto {
                    years: point.years,
                    gross_final: MoneyDto::from(&point.gross_final),
                    net_final: MoneyDto::from(&point.net_final),
                    drag: MoneyDto::from(&point.drag),
                    simple_cumulative_cost: MoneyDto::from(&point.simple_cumulative_cost),
                })
                .collect(),
            impact_absent_reason: report.impact_absent_reason.map(str::to_string),
            missing: report.missing,
            empty: report.empty.map(str::to_string),
            rule: report.rule.to_string(),
        })
    }

    /// Salva una polizza e restituisce il rischio aggiornato.
    pub fn policy_save(&mut self, request: &PolicySaveRequest) -> Result<RiskDto, ApiError> {
        self.snapshot_command(|api| api.policy_save_inner(request))
    }

    fn policy_save_inner(&mut self, request: &PolicySaveRequest) -> Result<RiskDto, ApiError> {
        let kind = cifra_domain::InsuranceKind::from_key(&request.kind)
            .ok_or_else(|| ApiError::Invalid("tipo di polizza non valido".into()))?;
        let insurer = request.insurer.trim();
        if insurer.is_empty() {
            return Err(ApiError::Invalid("manca l'assicuratore".into()));
        }
        let capital = parse_envelope_money(&request.capital, "capitale assicurato", self.base)?;
        if capital.is_zero() {
            return Err(ApiError::Invalid(
                "il capitale assicurato deve essere positivo".into(),
            ));
        }
        let premium = parse_envelope_money(&request.premium, "premio annuo", self.base)?;
        let starts_on = parse_date(&request.starts_on)?;
        let expires_on = optional_date(request.expires_on.as_deref().unwrap_or(""), "scadenza")?;
        if let Some(end) = expires_on {
            if end < starts_on {
                return Err(ApiError::Invalid(
                    "la scadenza non può precedere l'inizio".into(),
                ));
            }
        }
        let as_of = parse_date(&request.as_of)?;
        let existing = match request.id.as_deref() {
            Some(id) => Some(
                self.store
                    .policies()?
                    .into_iter()
                    .find(|policy| policy.id.to_string() == id)
                    .ok_or_else(|| ApiError::NotFound("polizza".into()))?,
            ),
            None => None,
        };
        let policy = cifra_domain::InsurancePolicy {
            id: existing
                .map(|policy| policy.id)
                .unwrap_or_else(uuid::Uuid::now_v7),
            kind,
            insurer: insurer.to_string(),
            capital,
            premium,
            starts_on,
            expires_on,
            note: request.note.trim().to_string(),
        };
        self.store.upsert_policy(&policy)?;
        risk_dto(&self.store, as_of, self.base)
    }

    /// Cancella una polizza e restituisce il rischio aggiornato.
    pub fn policy_delete(&mut self, request: &PolicyDeleteRequest) -> Result<RiskDto, ApiError> {
        self.snapshot_command(|api| api.policy_delete_inner(request))
    }

    fn policy_delete_inner(&mut self, request: &PolicyDeleteRequest) -> Result<RiskDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        self.store.delete_policy(&request.id)?;
        risk_dto(&self.store, as_of, self.base)
    }

    /// FIS-1 — Quadro fiscale dell'anno: basi dichiarate e imposte soltanto se
    /// la regola dell'anno è verificata (ADR 0006).
    pub fn annual_tax(&self, request: &AnnualTaxRequest) -> Result<AnnualTaxDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let rules =
            bundled_year(as_of.year()).map_err(|error| ApiError::Invalid(error.to_string()))?;
        let verified = rules.as_ref().filter(|rules| rules.is_verified());
        let report =
            annual_tax_report(&self.store, as_of, self.base, verified).map_err(tax_error)?;
        let rule_info = match &rules {
            Some(rules) => TaxRuleInfoDto {
                year: rules.year,
                status: if rules.is_verified() {
                    "verified".into()
                } else {
                    "unverified".into()
                },
                source: Some(rules.source.clone()),
                verified_on: rules.verified_on.clone(),
                verified_by: rules.verified_by.clone(),
                notes: rules.notes.clone(),
                capital_gains_rate: Some(rules.capital_gains_rate.to_string()),
                stamp_duty_rate: Some(rules.stamp_duty_rate.to_string()),
                ivafe_rate: Some(rules.ivafe_rate.to_string()),
            },
            None => TaxRuleInfoDto {
                year: as_of.year(),
                status: "missing".into(),
                source: None,
                verified_on: None,
                verified_by: None,
                notes: None,
                capital_gains_rate: None,
                stamp_duty_rate: None,
                ivafe_rate: None,
            },
        };
        let empty = report.financial_assets.is_zero()
            && report.realized_gains.is_zero()
            && report.realized_losses.is_zero()
            && report.income.is_zero();
        Ok(AnnualTaxDto {
            year: report.year,
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            realized_gains: MoneyDto::from(&report.realized_gains),
            realized_losses: MoneyDto::from(&report.realized_losses),
            net_realized: MoneyDto::from(&report.net_realized),
            income: MoneyDto::from(&report.income),
            financial_assets: MoneyDto::from(&report.financial_assets),
            foreign_financial_assets: MoneyDto::from(&report.foreign_financial_assets),
            capital_gains_tax: report.capital_gains_tax.as_ref().map(MoneyDto::from),
            stamp_duty: report.stamp_duty.as_ref().map(MoneyDto::from),
            ivafe: report.ivafe.as_ref().map(MoneyDto::from),
            total_tax: report.total_tax.as_ref().map(MoneyDto::from),
            rule_info,
            rule: ANNUAL_TAX_RULE.to_string(),
            missing: report.missing,
            empty,
        })
    }

    /// FIS-2 — Plus e minusvalenze: righe di scarico, risultato latente e
    /// minusvalenze riportabili con la scadenza. Debito, compensazione e
    /// credito esistono solo con una regola fiscale verificata (ADR 0006).
    pub fn realized(&self, request: &RealizedRequest) -> Result<RealizedDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let rules =
            bundled_year(as_of.year()).map_err(|error| ApiError::Invalid(error.to_string()))?;
        let verified = rules.as_ref().filter(|rules| rules.is_verified());
        let report =
            realized_report(&self.store, as_of, self.base, verified).map_err(realized_error)?;
        let rule_info = match &rules {
            Some(rules) => TaxRuleInfoDto {
                year: rules.year,
                status: if rules.is_verified() {
                    "verified".into()
                } else {
                    "unverified".into()
                },
                source: Some(rules.source.clone()),
                verified_on: rules.verified_on.clone(),
                verified_by: rules.verified_by.clone(),
                notes: rules.notes.clone(),
                capital_gains_rate: Some(rules.capital_gains_rate.to_string()),
                stamp_duty_rate: Some(rules.stamp_duty_rate.to_string()),
                ivafe_rate: Some(rules.ivafe_rate.to_string()),
            },
            None => TaxRuleInfoDto {
                year: as_of.year(),
                status: "missing".into(),
                source: None,
                verified_on: None,
                verified_by: None,
                notes: None,
                capital_gains_rate: None,
                stamp_duty_rate: None,
                ivafe_rate: None,
            },
        };
        let carries = |losses: &[cifra_invest::CarryLoss]| -> Vec<CarryLossDto> {
            losses
                .iter()
                .map(|loss| CarryLossDto {
                    year: loss.year,
                    amount: MoneyDto::from(&loss.amount),
                    expiry_year: loss.expiry_year,
                    expiring: loss.expiring,
                })
                .collect()
        };
        Ok(RealizedDto {
            year: report.year,
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            realizations: report
                .realizations
                .iter()
                .map(|line| RealizedLineDto {
                    date: format_date(line.disposed_on),
                    name: line.name.clone(),
                    quantity: format_decimal(line.quantity),
                    proceeds: MoneyDto::from(&line.proceeds),
                    cost: MoneyDto::from(&line.cost),
                    gain: MoneyDto::from(&line.gain),
                })
                .collect(),
            realized_gains: MoneyDto::from(&report.realized_gains),
            realized_losses: MoneyDto::from(&report.realized_losses),
            net_realized: MoneyDto::from(&report.net_realized),
            latent_gains: MoneyDto::from(&report.latent_gains),
            latent_losses: MoneyDto::from(&report.latent_losses),
            net_latent: MoneyDto::from(&report.net_latent),
            prior_losses: carries(&report.prior_losses),
            remaining_losses: carries(&report.remaining_losses),
            compensable_loss: report.compensable_loss.as_ref().map(MoneyDto::from),
            taxable_gain: report.taxable_gain.as_ref().map(MoneyDto::from),
            tax_debit: report.tax_debit.as_ref().map(MoneyDto::from),
            tax_credit: report.tax_credit.as_ref().map(MoneyDto::from),
            carry_years: report.carry_years,
            rule_info,
            rule: REALIZED_RULE.to_string(),
            missing: report.missing,
            empty: report.empty,
        })
    }

    /// FIS-3 — Simulatore «se vendo oggi»: lotti aperti, imposta stimata e netto.
    pub fn sell_simulator(
        &self,
        request: &SellSimulatorRequest,
    ) -> Result<SellSimulatorDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let rules =
            bundled_year(as_of.year()).map_err(|error| ApiError::Invalid(error.to_string()))?;
        let verified = rules.as_ref().filter(|rules| rules.is_verified());
        let report = cifra_invest::sell_simulator(&self.store, as_of, self.base, verified)
            .map_err(sell_simulator_error)?;
        let prior_losses: Vec<CarryLossDto> = report
            .prior_losses
            .iter()
            .map(|loss| CarryLossDto {
                year: loss.year,
                amount: MoneyDto::from(&loss.amount),
                expiry_year: loss.expiry_year,
                expiring: loss.expiring,
            })
            .collect();
        Ok(SellSimulatorDto {
            year: report.year,
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            lines: report
                .lines
                .iter()
                .map(|line| SellLineDto {
                    name: line.name.clone(),
                    account: line.account.clone(),
                    acquired_on: format_date(line.acquired_on),
                    quantity: format_decimal(line.quantity),
                    market_value: MoneyDto::from(&line.market_value),
                    cost: MoneyDto::from(&line.cost),
                    gain: MoneyDto::from(&line.gain),
                    priced: line.priced,
                })
                .collect(),
            lots: report.lots,
            total_value: MoneyDto::from(&report.total_value),
            total_cost: MoneyDto::from(&report.total_cost),
            net_latent: MoneyDto::from(&report.net_latent),
            latent_gains: MoneyDto::from(&report.latent_gains),
            latent_losses: MoneyDto::from(&report.latent_losses),
            prior_losses,
            compensable_loss: report.compensable_loss.as_ref().map(MoneyDto::from),
            taxable_gain: report.taxable_gain.as_ref().map(MoneyDto::from),
            tax_due: report.tax_due.as_ref().map(MoneyDto::from),
            net_after_tax: report.net_after_tax.as_ref().map(MoneyDto::from),
            rate: report.rate.map(|rate| rate.to_string()),
            rule_info: tax_rule_info(as_of.year(), rules.as_ref()),
            rule: cifra_invest::SELL_SIMULATOR_RULE.to_string(),
            empty: report.lines.is_empty(),
            missing: report.missing,
        })
    }

    /// FIS-4 — Prospetto di supporto alla dichiarazione.
    pub fn declaration(&self, request: &DeclarationRequest) -> Result<DeclarationDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let rules =
            bundled_year(as_of.year()).map_err(|error| ApiError::Invalid(error.to_string()))?;
        let verified = rules.as_ref().filter(|rules| rules.is_verified());
        let report = cifra_invest::declaration_support(&self.store, as_of, self.base, verified)
            .map_err(declaration_error)?;
        // Vuoto quando nessuna riga di quadro porta un importo diverso da zero.
        let empty = report
            .rows
            .iter()
            .filter(|row| row.quadro != "IM")
            .all(|row| row.amount.is_none_or(|amount| amount.minor() == 0));
        Ok(DeclarationDto {
            year: report.year,
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            rows: report
                .rows
                .iter()
                .map(|row| DeclarationRowDto {
                    quadro: row.quadro.to_string(),
                    label: row.label.clone(),
                    amount: row.amount.as_ref().map(MoneyDto::from),
                    note: row.note.clone(),
                })
                .collect(),
            carry: report
                .carry
                .iter()
                .map(|carry| DeclarationCarryDto {
                    year: carry.year,
                    amount: MoneyDto::from(&carry.amount),
                    expiry_year: carry.expiry_year,
                })
                .collect(),
            rule_info: tax_rule_info(as_of.year(), rules.as_ref()),
            rule: cifra_invest::DECLARATION_RULE.to_string(),
            empty,
            missing: report.missing,
        })
    }

    /// PAT-6 — Debiti e prestiti: stato, piano e simulazioni sul debito scelto.
    pub fn debts(&self, request: &DebtsRequest) -> Result<DebtsDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let loans = self.store.loans()?;
        let mut debts = Vec::with_capacity(loans.len());
        let mut total_outstanding = Money::zero(self.base);
        let mut total_monthly = Money::zero(self.base);
        let mut total_interest_remaining = Money::zero(self.base);

        for loan in &loans {
            let plan =
                cifra_plan::amortize(loan.principal, loan.annual_rate, loan.months, loan.start_on)?;
            let position = cifra_plan::debt_position(&plan, as_of)?;
            if !position.closed {
                total_outstanding = total_outstanding.checked_add(position.outstanding)?;
                total_monthly = total_monthly.checked_add(plan.payment)?;
            }
            total_interest_remaining =
                total_interest_remaining.checked_add(position.interest_remaining)?;
            debts.push(DebtDto {
                id: loan.id.to_string(),
                name: loan.name.clone(),
                kind_label: loan.kind.label_it().to_string(),
                principal: MoneyDto::from(&loan.principal),
                rate: percent(loan.annual_rate),
                months: loan.months,
                payment: MoneyDto::from(&plan.payment),
                total_interest: MoneyDto::from(&plan.total_interest),
                paid_installments: position.paid,
                remaining_installments: position.remaining,
                outstanding: MoneyDto::from(&position.outstanding),
                interest_paid: MoneyDto::from(&position.interest_paid),
                interest_remaining: MoneyDto::from(&position.interest_remaining),
                next_due: position.next_due.map(format_date),
                next_payment: position.next_payment.as_ref().map(MoneyDto::from),
                closed: position.closed,
            });
        }

        let open_count = debts.iter().filter(|debt| !debt.closed).count() as u32;
        let closed_count = debts.len() as u32 - open_count;

        let selected_loan = match request.loan_id.as_deref() {
            Some(id) => loans
                .iter()
                .find(|loan| loan.id.to_string() == id)
                .ok_or_else(|| ApiError::NotFound("debito".into()))?,
            None => match loans.first() {
                Some(loan) => loan,
                None => {
                    return Ok(DebtsDto {
                        as_of: format_date(as_of),
                        debts,
                        total_outstanding: MoneyDto::from(&total_outstanding),
                        total_monthly: MoneyDto::from(&total_monthly),
                        total_interest_remaining: MoneyDto::from(&total_interest_remaining),
                        open_count,
                        closed_count,
                        selected: None,
                        empty: true,
                        rule: cifra_plan::DEBTS_RULE.to_string(),
                        // Il vuoto ha un solo messaggio, quello dichiarato dalla pagina.
                        missing: Vec::new(),
                    });
                }
            },
        };

        let plan = cifra_plan::amortize(
            selected_loan.principal,
            selected_loan.annual_rate,
            selected_loan.months,
            selected_loan.start_on,
        )?;
        let position = cifra_plan::debt_position(&plan, as_of)?;
        const SCHEDULE_LIMIT: usize = 480;
        let schedule = plan
            .rows
            .iter()
            .take(SCHEDULE_LIMIT)
            .map(|row| DebtInstallmentDto {
                index: row.index,
                due_on: format_date(row.due_on),
                payment: MoneyDto::from(&row.payment),
                interest: MoneyDto::from(&row.interest),
                principal: MoneyDto::from(&row.principal),
                balance: MoneyDto::from(&row.balance),
                paid: row.due_on <= as_of,
            })
            .collect();

        let early = match request.early_amount.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                let mode = match request.early_mode.as_deref() {
                    Some("payment") => cifra_plan::EarlyRepayment::ReducePayment,
                    _ => cifra_plan::EarlyRepayment::ReduceDuration,
                };
                let amount = parse_envelope_money(
                    text,
                    "importo dell'estinzione anticipata",
                    selected_loan.principal.currency(),
                )?;
                let outcome = cifra_plan::early_repayment_outcome(
                    &plan,
                    position.paid,
                    amount,
                    mode,
                    selected_loan.start_on,
                )?;
                Some(DebtEarlyDto {
                    mode: request
                        .early_mode
                        .clone()
                        .unwrap_or_else(|| "duration".into()),
                    residual_before: MoneyDto::from(&outcome.residual_before),
                    amount: MoneyDto::from(&outcome.amount),
                    new_payment: MoneyDto::from(&outcome.new_payment),
                    new_months: outcome.new_months,
                    payment_delta: MoneyDto::from(&outcome.payment_delta),
                    interest_before: MoneyDto::from(&outcome.interest_before),
                    interest_after: MoneyDto::from(&outcome.interest_after),
                    interest_saved: MoneyDto::from(&outcome.interest_saved),
                })
            }
            _ => None,
        };

        let reset = match request.new_rate.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                let percent_value = parse_decimal_text(text, "nuovo tasso")?;
                if percent_value <= rust_decimal::Decimal::ZERO
                    || percent_value > rust_decimal::Decimal::from(100)
                {
                    return Err(ApiError::Invalid(
                        "il nuovo tasso deve essere tra zero e 100 per cento".into(),
                    ));
                }
                let new_rate = percent_value / rust_decimal::Decimal::from(100);
                let outcome = cifra_plan::rate_reset_outcome(
                    &plan,
                    position.paid,
                    new_rate,
                    selected_loan.start_on,
                )?;
                Some(DebtResetDto {
                    new_rate: percent(new_rate),
                    old_payment: MoneyDto::from(&outcome.old_payment),
                    new_payment: MoneyDto::from(&outcome.new_payment),
                    payment_delta: MoneyDto::from(&outcome.payment_delta),
                    new_months: outcome.new_months,
                    interest_before: MoneyDto::from(&outcome.interest_before),
                    interest_after: MoneyDto::from(&outcome.interest_after),
                    interest_delta: MoneyDto::from(&outcome.interest_delta),
                })
            }
            _ => None,
        };

        Ok(DebtsDto {
            as_of: format_date(as_of),
            debts,
            total_outstanding: MoneyDto::from(&total_outstanding),
            total_monthly: MoneyDto::from(&total_monthly),
            total_interest_remaining: MoneyDto::from(&total_interest_remaining),
            open_count,
            closed_count,
            selected: Some(DebtDetailDto {
                loan_id: selected_loan.id.to_string(),
                truncated: plan.rows.len() > SCHEDULE_LIMIT,
                total_installments: plan.rows.len() as u32,
                schedule,
                early,
                reset,
            }),
            empty: loans.is_empty(),
            rule: cifra_plan::DEBTS_RULE.to_string(),
            missing: vec![
                "Il confronto tra estinguere il debito e investire resta nel simulatore PIA-7.".into(),
                "Le commissioni e le spese di apertura non sono nel piano: il costo mostra solo gli interessi."
                    .into(),
            ],
        })
    }

    /// INV-8 — Reddito: calendario, yield on cost e previsione 12 mesi.
    pub fn investment_income(
        &self,
        request: &PassiveIncomeRequest,
    ) -> Result<PassiveIncomeDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let period = Period::new(
            as_of.checked_sub_months(Months::new(12)).unwrap_or(as_of),
            as_of,
        )?;
        passive_income_dto(self, period)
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
        Ok(portfolio_period_dto(performance))
    }

    /// Rendiconto MiFID annuale con il dettaglio dei quattro trimestri.
    ///
    /// Il rendimento reale lordo usa la stessa inflazione del periodo e la
    /// formula di Fisher del motore; se manca un numero indice il campo resta
    /// `None`, senza interpolazioni.
    pub fn mifid_report(&self, year: i32) -> Result<MifidReportDto, ApiError> {
        if !(1900..=2200).contains(&year) {
            return Err(ApiError::Invalid("anno del rendiconto non valido".into()));
        }
        let period = Period::year(year)?;
        let performance = invest_portfolio::period_performance(&self.store, period, self.base)?;
        let real_return_gross = match (performance.gross_return, performance.inflation) {
            (Some(rate), Some(inflation)) => Some(cifra_invest::real_return(rate, inflation)),
            _ => None,
        };
        let annual = portfolio_period_dto(performance);
        let real_return_net = annual.real_return_net.clone();
        let mut quarters = Vec::with_capacity(4);
        for quarter in 1..=4 {
            let period = Period::quarter(year, quarter)?;
            let performance = invest_portfolio::period_performance(&self.store, period, self.base)?;
            quarters.push(MifidQuarterDto {
                quarter,
                label: format!("Q{quarter} {year}"),
                performance: portfolio_period_dto(performance),
            });
        }
        Ok(MifidReportDto {
            year,
            period: annual,
            real_return_gross: real_return_gross.map(percent),
            real_return_net,
            quarters,
        })
    }

    /// Rendiconto MiFID di tutti gli anni presenti nell'archivio, dal primo
    /// movimento all'anno della data richiesta. È la vista che permette di
    /// confrontare più rendiconti e di controllare la banca anno per anno.
    pub fn mifid_history(&self, as_of: NaiveDate) -> Result<MifidHistoryDto, ApiError> {
        let last_year = as_of.year();
        let first_year = self
            .store
            .first_entry_date()?
            .map(|date| date.year())
            .unwrap_or(last_year)
            .min(last_year);
        let mut years = Vec::with_capacity((last_year - first_year + 1).max(0) as usize);
        for year in (first_year..=last_year).rev() {
            let period = Period::year(year)?;
            let performance = invest_portfolio::period_performance(&self.store, period, self.base)?;
            let real_return_gross = match (performance.gross_return, performance.inflation) {
                (Some(rate), Some(inflation)) => Some(cifra_invest::real_return(rate, inflation)),
                _ => None,
            };
            let annual = portfolio_period_dto(performance);
            years.push(MifidYearDto {
                year,
                real_return_net: annual.real_return_net.clone(),
                real_return_gross: real_return_gross.map(percent),
                period: annual,
            });
        }
        Ok(MifidHistoryDto {
            first_year,
            last_year,
            as_of: format_date(as_of),
            years,
        })
    }

    /// Valori della banca già salvati nell'archivio. Un JSON corrotto non
    /// blocca la vista: si riparte da un confronto vuoto e sovrascrivibile.
    pub fn mifid_bank_history(&self) -> Result<MifidBankHistoryDto, ApiError> {
        let Some(raw) = self.store.meta_get(MIFID_BANK_FIGURES_KEY)? else {
            return Ok(MifidBankHistoryDto::default());
        };
        let mut history: MifidBankHistoryDto = serde_json::from_str(&raw).unwrap_or_default();
        history.years.sort_by_key(|row| std::cmp::Reverse(row.year));
        Ok(history)
    }

    /// Salva i valori del rendiconto bancario in `app_meta`. La validazione
    /// limita anno e lunghezza: il confronto è una nota dell'utente, non un
    /// input che possa alterare i calcoli del motore.
    pub fn set_mifid_bank_history(
        &mut self,
        request: &MifidBankHistoryDto,
    ) -> Result<MifidBankHistoryDto, ApiError> {
        let mut years = BTreeMap::new();
        for row in &request.years {
            if !(1900..=2100).contains(&row.year) {
                return Err(ApiError::Invalid(format!(
                    "anno del confronto MiFID non valido: {}",
                    row.year
                )));
            }
            for (label, value) in [
                ("lordo", &row.gross),
                ("netto", &row.net),
                ("costi", &row.fees),
                ("giacenza", &row.average),
            ] {
                if value.chars().count() > MAX_BANK_FIGURE_TEXT {
                    return Err(ApiError::Invalid(format!(
                        "valore {label} troppo lungo per l'anno {} (massimo {MAX_BANK_FIGURE_TEXT} caratteri)",
                        row.year
                    )));
                }
            }
            years.insert(
                row.year,
                MifidBankYearDto {
                    year: row.year,
                    gross: row.gross.trim().to_string(),
                    net: row.net.trim().to_string(),
                    fees: row.fees.trim().to_string(),
                    average: row.average.trim().to_string(),
                },
            );
        }
        let saved = MifidBankHistoryDto {
            years: years.into_values().rev().collect(),
        };
        let raw = serde_json::to_string(&saved).map_err(|error| {
            ApiError::Invalid(format!("confronto MiFID non serializzabile: {error}"))
        })?;
        self.store.meta_set(MIFID_BANK_FIGURES_KEY, &raw)?;
        Ok(saved)
    }

    /// Configurazione FIRE salvata nell'archivio. Un JSON corrotto o non più
    /// compatibile viene ignorato: la UI riparte dai default del vault.
    pub fn fire_config(&self) -> Result<Option<FireMonteCarloRequest>, ApiError> {
        let Some(raw) = self.store.meta_get(FIRE_CONFIG_KEY)? else {
            return Ok(None);
        };
        Ok(serde_json::from_str(&raw).ok())
    }

    /// Salva la configurazione FIRE nello stesso `app_meta` usato da MiFID.
    /// Non esegue la simulazione: valida solo forma e intervalli, così una
    /// configurazione incompleta non viene persistita come se fosse valida.
    pub fn set_fire_config(
        &mut self,
        request: &FireMonteCarloRequest,
    ) -> Result<FireMonteCarloRequest, ApiError> {
        validate_fire_config(request)?;
        let raw = serde_json::to_string(request).map_err(|error| {
            ApiError::Invalid(format!("configurazione FIRE non serializzabile: {error}"))
        })?;
        self.store.meta_set(FIRE_CONFIG_KEY, &raw)?;
        Ok(request.clone())
    }

    /// Assunzioni immobiliari salvate nell'archivio. Un JSON corrotto viene
    /// ignorato: la UI riparte dai default, senza inventare valori.
    pub fn property_config(&self) -> Result<Option<PropertyConfigDto>, ApiError> {
        let Some(raw) = self.store.meta_get(PROPERTY_CONFIG_KEY)? else {
            return Ok(None);
        };
        Ok(serde_json::from_str(&raw).ok())
    }

    /// Salva orizzonte, rivalutazione, inflazione e i dati immobiliari che non
    /// esistono nelle voci patrimoniali. Valida senza eseguire la proiezione.
    pub fn set_property_config(
        &mut self,
        request: &PropertyConfigDto,
    ) -> Result<PropertyConfigDto, ApiError> {
        validate_property_config(request)?;
        let raw = serde_json::to_string(request).map_err(|error| {
            ApiError::Invalid(format!(
                "configurazione immobiliare non serializzabile: {error}"
            ))
        })?;
        self.store.meta_set(PROPERTY_CONFIG_KEY, &raw)?;
        Ok(request.clone())
    }

    /// Scelte della scala obbligazionaria automatica salvate nell'archivio.
    /// Un JSON corrotto viene ignorato: la UI riparte dai valori del vault.
    pub fn bond_ladder_config(&self) -> Result<Option<BondLadderConfigDto>, ApiError> {
        let Some(raw) = self.store.meta_get(BOND_LADDER_CONFIG_KEY)? else {
            return Ok(None);
        };
        Ok(serde_json::from_str(&raw).ok())
    }

    /// Salva orizzonte, spesa, capitale, inflazione, quota e consenso. Valida
    /// senza contattare la rete: una configurazione incompleta non viene mai
    /// persistita come se fosse una scala valida.
    pub fn set_bond_ladder_config(
        &mut self,
        request: &BondLadderConfigDto,
    ) -> Result<BondLadderConfigDto, ApiError> {
        validate_bond_ladder_config(request)?;
        let raw = serde_json::to_string(request).map_err(|error| {
            ApiError::Invalid(format!(
                "configurazione della scala non serializzabile: {error}"
            ))
        })?;
        self.store.meta_set(BOND_LADDER_CONFIG_KEY, &raw)?;
        Ok(request.clone())
    }

    /// Analisi della scala obbligazionaria inserita dall'utente. Non legge né
    /// modifica l'archivio: è un calcolo puro e può usare parametri ipotetici.
    pub fn bond_ladder(&self, request: &BondLadderRequest) -> Result<BondLadderDto, ApiError> {
        let settlement = parse_date(&request.settlement)?;
        let mut positions = Vec::with_capacity(request.positions.len());
        for input in &request.positions {
            let nominal = parse_decimal_text(&input.nominal, "nominale")?;
            if nominal <= Decimal::ZERO {
                return Err(ApiError::Invalid(
                    "il nominale di ogni titolo deve essere positivo".into(),
                ));
            }
            let purchase = parse_decimal_text(&input.purchase_price_per_100, "prezzo di carico")?;
            if purchase <= Decimal::ZERO {
                return Err(ApiError::Invalid(
                    "il prezzo di carico deve essere positivo".into(),
                ));
            }
            let coupon = parse_decimal_text(&input.coupon_rate_percent, "tasso cedolare")?;
            if coupon < Decimal::ZERO {
                return Err(ApiError::Invalid(
                    "il tasso cedolare non può essere negativo".into(),
                ));
            }
            let ytm = parse_decimal_text(&input.ytm_percent, "rendimento")?;
            if ytm <= Decimal::from(-100) {
                return Err(ApiError::Invalid(
                    "il rendimento deve essere maggiore di -100%".into(),
                ));
            }
            if input.frequency > 12 {
                return Err(ApiError::Invalid(
                    "la frequenza cedolare non può superare 12".into(),
                ));
            }
            positions.push(BondPosition {
                name: input.name.trim().to_string(),
                isin: input
                    .isin
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string),
                nominal,
                purchase_price_per_100: purchase,
                coupon_rate: coupon / Decimal::from(100),
                frequency: input.frequency,
                ytm: ytm / Decimal::from(100),
                maturity: parse_date(&input.maturity)?,
            });
        }
        let analysis = analyze_bond_ladder(
            &positions,
            settlement,
            self.base,
            request.shock_bp.unwrap_or(100),
        )
        .map_err(|error| ApiError::Invalid(error.to_string()))?;
        Ok(BondLadderDto {
            rows: analysis
                .rows
                .iter()
                .map(|row| BondLadderRowDto {
                    name: row.name.clone(),
                    isin: row.isin.clone(),
                    maturity: format_date(row.maturity),
                    nominal: MoneyDto::from(&row.nominal),
                    book_value: MoneyDto::from(&row.book_value),
                    market_value: MoneyDto::from(&row.market_value),
                    clean_market_value: MoneyDto::from(&row.clean_market_value),
                    accrued_interest: MoneyDto::from(&row.accrued_interest),
                    market_value_after_shock: MoneyDto::from(&row.market_value_after_shock),
                    pnl_vs_book: MoneyDto::from(&row.pnl_vs_book),
                    pnl_vs_book_percent: percent(row.pnl_vs_book_percent),
                    shock_change_percent: percent(row.shock_change_percent),
                    macaulay_duration: format_decimal(row.macaulay_duration),
                    modified_duration: format_decimal(row.modified_duration),
                })
                .collect(),
            nominal_total: MoneyDto::from(&analysis.nominal_total),
            book_value_total: MoneyDto::from(&analysis.book_value_total),
            market_value_total: MoneyDto::from(&analysis.market_value_total),
            monthly_coupon_income: MoneyDto::from(&analysis.monthly_coupon_income),
            forward_annual_coupon_income: MoneyDto::from(&analysis.forward_annual_coupon_income),
            weighted_duration: format_decimal(analysis.weighted_duration),
            weighted_modified_duration: format_decimal(analysis.weighted_modified_duration),
            weighted_convexity: format_decimal(analysis.weighted_convexity),
            dv01: MoneyDto::from(&analysis.dv01),
            diagnostics: BondLadderDiagnosticsDto {
                rungs: analysis
                    .diagnostics
                    .rungs
                    .iter()
                    .map(|rung| BondLadderRungDto {
                        year: rung.year,
                        positions: rung.positions,
                        nominal: MoneyDto::from(&rung.nominal),
                        market_value: MoneyDto::from(&rung.market_value),
                        nominal_share: percent(rung.nominal_share),
                    })
                    .collect(),
                first_maturity_year: analysis.diagnostics.first_maturity_year,
                last_maturity_year: analysis.diagnostics.last_maturity_year,
                missing_years: analysis.diagnostics.missing_years.clone(),
                crowded_years: analysis.diagnostics.crowded_years.clone(),
                largest_rung_share: percent(analysis.diagnostics.largest_rung_share),
                uniformity: percent(analysis.diagnostics.uniformity),
                average_spacing_months: analysis
                    .diagnostics
                    .average_spacing_months
                    .map(format_decimal),
                average_rung_nominal: MoneyDto::from(&analysis.diagnostics.average_rung_nominal),
                matured_positions: analysis.diagnostics.matured_positions,
                forward_annual_coupon_income: MoneyDto::from(
                    &analysis.diagnostics.forward_annual_coupon_income,
                ),
                warnings: analysis.diagnostics.warnings.clone(),
            },
        })
    }

    /// Rendiconto MiFID dell'anno in corso, aggiornato alla data richiesta.
    /// La proiezione è lineare: rendimento YTD × giorni dell'anno / giorni
    /// trascorsi. Non è una previsione e non include dati futuri.
    pub fn mifid_live(&self, as_of: NaiveDate) -> Result<MifidLiveDto, ApiError> {
        let start = NaiveDate::from_ymd_opt(as_of.year(), 1, 1)
            .ok_or_else(|| ApiError::Invalid("data non valida".into()))?;
        let next_year = NaiveDate::from_ymd_opt(as_of.year() + 1, 1, 1)
            .ok_or_else(|| ApiError::Invalid("anno non valido".into()))?;
        let days_in_year = next_year.signed_duration_since(start).num_days();
        let days_elapsed = as_of.signed_duration_since(start).num_days() + 1;
        let period = Period::new(start, as_of)?;
        let performance = invest_portfolio::period_performance(&self.store, period, self.base)?;
        let gross = performance.gross_return;
        let net = performance.net_return;
        let real_net = performance.real_return_net;
        let projected = |value: Option<Decimal>| {
            value.map(|rate| {
                percent(rate * Decimal::from(days_in_year) / Decimal::from(days_elapsed.max(1)))
            })
        };
        let completed = as_of >= NaiveDate::from_ymd_opt(as_of.year(), 12, 31).unwrap_or(as_of);
        Ok(MifidLiveDto {
            as_of: format_date(as_of),
            year: as_of.year(),
            days_elapsed,
            days_in_year,
            ytd: portfolio_period_dto(performance),
            projected_gross: projected(gross),
            projected_net: projected(net),
            projected_real_net: projected(real_net),
            completed,
            note: "Proiezione lineare del rendimento YTD: non è una previsione né un consuntivo fiscale."
                .into(),
        })
    }

    /// Adeguatezza MiFID II: profilo cliente, rischio effettivo del portafoglio
    /// reale, esito con ragioni, target e scostamenti. Nessun seed: è un calcolo
    /// deterministico sui dati e sugli input dichiarati.
    pub fn mifid_adequacy(
        &self,
        request: &MifidAdequacyRequest,
    ) -> Result<MifidAdequacyDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let objective = match request.objective.trim().to_lowercase().as_str() {
            "preservation" => MifidObjective::Preservation,
            "income" => MifidObjective::Income,
            "growth" => MifidObjective::Growth,
            "speculation" => MifidObjective::Speculation,
            other => {
                return Err(ApiError::Invalid(format!(
                "obiettivo non valido: {other}; usare preservation, income, growth o speculation"
            )))
            }
        };
        let profile = MifidProfileInput {
            net_worth: Money::from_major(
                parse_decimal_text(&request.net_worth, "patrimonio netto")?,
                self.base,
                RoundingPolicy::HalfEven,
            )?,
            annual_income: Money::from_major(
                parse_decimal_text(&request.annual_income, "reddito annuo")?,
                self.base,
                RoundingPolicy::HalfEven,
            )?,
            annual_expenses: Money::from_major(
                parse_decimal_text(&request.annual_expenses, "spese annue")?,
                self.base,
                RoundingPolicy::HalfEven,
            )?,
            liquidity_reserve: Money::from_major(
                parse_decimal_text(&request.liquidity_reserve, "riserva di liquidità")?,
                self.base,
                RoundingPolicy::HalfEven,
            )?,
            investment_horizon_years: request.investment_horizon_years,
            risk_tolerance: request.risk_tolerance,
            loss_capacity: Money::from_major(
                parse_decimal_text(&request.loss_capacity, "perdita sopportabile")?,
                self.base,
                RoundingPolicy::HalfEven,
            )?,
            objective,
            knowledge: MifidKnowledge {
                equity: request.knowledge_equity,
                bonds: request.knowledge_bonds,
                funds: request.knowledge_funds,
                complex: request.knowledge_complex,
            },
        };

        let instruments = mifid_instruments(&self.store, as_of, self.base)?;
        let report = analyze_mifid(&profile, &instruments)?;
        let adequacy = match report.adequacy {
            MifidAdequacy::Adequate => "adequate",
            MifidAdequacy::AdequateWithWarnings => "adequate_with_warnings",
            MifidAdequacy::NotAdequate => "not_adequate",
        };

        Ok(MifidAdequacyDto {
            as_of: format_date(as_of),
            client_score: report.client_score,
            client_score_raw: format_decimal(report.client_score_raw),
            client_category: report.client_category,
            client_components: report
                .client_components
                .into_iter()
                .map(|component| MifidScoreComponentDto {
                    key: component.key,
                    label: component.label,
                    score: component.score,
                    detail: component.detail,
                })
                .collect(),
            portfolio_score: report.portfolio_score.map(format_decimal),
            portfolio_class: report.portfolio_class,
            classified_weight: percent(report.classified_weight),
            unclassified_weight: percent(report.unclassified_weight),
            adequacy: adequacy.into(),
            adequacy_label: report.adequacy.label_it().into(),
            reasons: report.reasons,
            target_allocation: report
                .target_allocation
                .into_iter()
                .map(|row| MifidAllocationDto {
                    label: row.label,
                    current_weight: percent(row.current_weight),
                    target_weight: percent(row.target_weight),
                    current_value: MoneyDto::from(&row.current_value),
                    target_value: MoneyDto::from(&row.target_value),
                    drift: percent(row.drift),
                })
                .collect(),
            max_theoretical_loss: report.max_theoretical_loss.as_ref().map(MoneyDto::from),
            max_loss_ratio: report.max_loss_ratio.map(percent),
            loss_capacity: MoneyDto::from(&report.loss_capacity),
            liquidity_months: report
                .liquidity_months
                .map(|months| format!("{months:.1} mesi").replace('.', ",")),
            instruments: report
                .instruments
                .into_iter()
                .map(|instrument| MifidInstrumentDto {
                    name: instrument.name,
                    kind_label: instrument.kind_label,
                    asset_class: instrument.asset_class,
                    market_value: MoneyDto::from(&instrument.market_value),
                    weight: percent(instrument.weight),
                    risk_class: instrument.risk_class,
                    risk_source: instrument.risk_source,
                    unclassified_reason: instrument.unclassified_reason,
                })
                .collect(),
            assumptions: report.assumptions,
        })
    }

    /// INV-11 — Profilo investitore: questionario, punteggi per dimensione,
    /// livello descrittivo e coerenza con volatilità e allocazione effettive.
    /// Calcolo senza salvataggio; non espone il giudizio di adeguatezza.
    pub fn profile(&self, request: &ProfileRequest) -> Result<ProfileDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        profile_dto(&self.store, as_of, self.base, request)
    }

    /// INV-11 — Salva le risposte del questionario e restituisce il profilo
    /// calcolato. La scrittura passa dalla foto dell'archivio: in caso di
    /// errore lo store torna allo stato precedente.
    pub fn profile_save(&mut self, request: &ProfileRequest) -> Result<ProfileDto, ApiError> {
        self.snapshot_command(|api| api.profile_save_inner(request))
    }

    fn profile_save_inner(&mut self, request: &ProfileRequest) -> Result<ProfileDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let dto = profile_dto(&self.store, as_of, self.base, request)?;
        let answers = request
            .answers
            .iter()
            .map(|answer| (answer.question_id.clone(), answer.option_index))
            .collect::<std::collections::BTreeMap<_, _>>();
        let response = InvestorProfileResponse::new(
            QUESTIONNAIRE_VERSION,
            as_of,
            answers,
            dto.profile_level,
            dto.profile_label.clone(),
        );
        self.store.insert_profile_response(&response)?;
        Ok(dto)
    }

    /// INV-11 — Storico delle compilazioni e promemoria di rivalutazione
    /// annuale (prossima revisione = ultima compilazione + 12 mesi).
    pub fn profile_history(
        &self,
        request: &ProfileHistoryRequest,
    ) -> Result<ProfileHistoryDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let responses = self.store.profile_responses()?;
        let latest = responses.first();
        let (next_review_on, review_due) = match latest {
            Some(response) => {
                let next = response
                    .completed_on
                    .checked_add_months(Months::new(12))
                    .unwrap_or(response.completed_on);
                (Some(format_date(next)), as_of >= next)
            }
            None => (None, false),
        };
        Ok(ProfileHistoryDto {
            latest: latest.map(|response| ProfileResponseDto {
                id: response.id.to_string(),
                questionnaire_version: response.questionnaire_version,
                completed_on: format_date(response.completed_on),
                answers: response
                    .answers
                    .iter()
                    .map(|(question_id, option_index)| ProfileAnswerDto {
                        question_id: question_id.clone(),
                        option_index: *option_index,
                    })
                    .collect(),
                profile_level: response.profile_level,
                profile_label: response.profile_label.clone(),
            }),
            responses: responses
                .iter()
                .map(|response| ProfileResponseDto {
                    id: response.id.to_string(),
                    questionnaire_version: response.questionnaire_version,
                    completed_on: format_date(response.completed_on),
                    answers: response
                        .answers
                        .iter()
                        .map(|(question_id, option_index)| ProfileAnswerDto {
                            question_id: question_id.clone(),
                            option_index: *option_index,
                        })
                        .collect(),
                    profile_level: response.profile_level,
                    profile_label: response.profile_label.clone(),
                })
                .collect(),
            next_review_on,
            review_due,
        })
    }

    /// Simulatore FIRE parametrico con rendimenti attesi e volatilità scelti
    /// dall'utente, prelievi inflazionati e valori nominali e reali.
    #[allow(clippy::too_many_lines)]
    pub fn fire_monte_carlo(
        &self,
        request: &FireMonteCarloRequest,
    ) -> Result<FireMonteCarloDto, ApiError> {
        if request.current_age >= request.independence_age
            || request.independence_age >= request.final_age
            || request.final_age > 110
        {
            return Err(ApiError::Invalid(
                "età non valide: servono età corrente < indipendenza < finale (max 110)".into(),
            ));
        }
        if !(2..=50_000).contains(&request.scenarios) {
            return Err(ApiError::Invalid(
                "le simulazioni devono essere comprese fra 2 e 50.000".into(),
            ));
        }
        let initial = Money::from_major(
            parse_decimal_text(&request.initial, "capitale iniziale")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        if initial.minor() <= 0 {
            return Err(ApiError::Invalid(
                "il patrimonio iniziale deve essere positivo: l'archivio non contiene un patrimonio investibile".into(),
            ));
        }
        let annual_contribution = Money::from_major(
            parse_decimal_text(&request.annual_contribution, "versamento annuo")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let expenses = Money::from_major(
            parse_decimal_text(&request.annual_expenses, "spese annuali")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let pension = Money::from_major(
            parse_decimal_text(&request.pension_monthly, "pensione mensile")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let equity_share = parse_decimal_text(&request.equity_share_percent, "quota azionaria")?
            / Decimal::from(100);
        let cost_basis = parse_decimal_text(&request.cost_basis_percent, "costo di carico")?
            / Decimal::from(100);
        let tax = parse_decimal_text(&request.capital_gain_tax_percent, "imposta plusvalenze")?
            / Decimal::from(100);
        let annual_wealth_tax =
            parse_decimal_text(&request.annual_wealth_tax_percent, "tassa patrimoniale")?
                / Decimal::from(100);
        let withdrawal_fee =
            parse_decimal_text(&request.withdrawal_fee_percent, "commissione di prelievo")?
                / Decimal::from(100);
        let pension_tax = parse_decimal_text(&request.pension_tax_percent, "tassazione pensione")?
            / Decimal::from(100);
        let inflation =
            parse_decimal_text(&request.inflation_percent, "inflazione")? / Decimal::from(100);
        let expected_equity_return =
            parse_decimal_text(&request.expected_equity_return_percent, "rendimento azioni")?
                / Decimal::from(100);
        let equity_volatility =
            parse_decimal_text(&request.equity_volatility_percent, "volatilità azioni")?
                / Decimal::from(100);
        let expected_bond_return = parse_decimal_text(
            &request.expected_bond_return_percent,
            "rendimento obbligazioni",
        )? / Decimal::from(100);
        let bond_volatility =
            parse_decimal_text(&request.bond_volatility_percent, "volatilità obbligazioni")?
                / Decimal::from(100);
        let withdrawal = parse_decimal_text(&request.withdrawal_rate_percent, "tasso di prelievo")?
            / Decimal::from(100);
        let effective_seed = cifra_plan::resolve_fire_seed(request.seed)?;
        let mut params = cifra_plan::FireMonteCarloParams {
            current_age: request.current_age,
            independence_age: request.independence_age,
            final_age: request.final_age,
            initial_capital: initial,
            annual_contribution,
            annual_expenses: expenses,
            pension_monthly: pension,
            pension_age: request.pension_age.max(request.independence_age),
            buffer_years: f64::from(request.buffer_years),
            equity_share: equity_share.to_f64().unwrap_or(0.0),
            cost_basis_share: cost_basis.to_f64().unwrap_or(1.0),
            capital_gain_tax: tax.to_f64().unwrap_or(0.0),
            annual_wealth_tax: annual_wealth_tax.to_f64().unwrap_or(0.0),
            withdrawal_fee: withdrawal_fee.to_f64().unwrap_or(0.0),
            pension_tax: pension_tax.to_f64().unwrap_or(0.0),
            inflation: inflation.to_f64().unwrap_or(0.0),
            expected_equity_return: expected_equity_return.to_f64().unwrap_or(0.0),
            equity_volatility: equity_volatility.to_f64().unwrap_or(0.0),
            expected_bond_return: expected_bond_return.to_f64().unwrap_or(0.0),
            bond_volatility: bond_volatility.to_f64().unwrap_or(0.0),
            withdrawal_rate: withdrawal.to_f64().unwrap_or(0.0),
            scenarios: request.scenarios,
            seed: effective_seed,
        };
        let result = cifra_plan::monte_carlo_fire(&params)?;
        let mut heatmap_cells = Vec::with_capacity(11);
        for step in 0_u32..=10 {
            params.equity_share = f64::from(step) / 10.0;
            let heat = cifra_plan::monte_carlo_fire(&params)?;
            heatmap_cells.push(FireAllocationCellDto {
                equity_percent: step * 10,
                bond_percent: 100 - step * 10,
                success_probability: percent(
                    Decimal::from_f64_retain(heat.success_probability).unwrap_or_default(),
                ),
                success_probability_value: heat.success_probability,
                fire_reached_probability: percent(
                    Decimal::from_f64_retain(heat.fire_reached_probability).unwrap_or_default(),
                ),
                p50_final: MoneyDto::from(&heat.p50_final),
                p50_at_independence: MoneyDto::from(&heat.p50_at_independence),
                median_years_to_fire: heat.median_years_to_fire,
            });
        }
        let heatmap = FireAllocationHeatmapDto {
            step_percent: 10,
            scenarios: request.scenarios,
            seed: result.seed,
            cells: heatmap_cells,
        };
        let probability = Decimal::from_f64_retain(result.success_probability).unwrap_or_default();
        let assumptions = FireAssumptionsDto {
            model: "Monte Carlo parametrico: rendimenti annuali normali indipendenti per azioni e obbligazioni, con i parametri scelti dall'utente".into(),
            inflation_percent: request.inflation_percent.clone(),
            expected_equity_return_percent: request.expected_equity_return_percent.clone(),
            equity_volatility_percent: request.equity_volatility_percent.clone(),
            expected_bond_return_percent: request.expected_bond_return_percent.clone(),
            bond_volatility_percent: request.bond_volatility_percent.clone(),
            withdrawal_rate_percent: request.withdrawal_rate_percent.clone(),
            initial: MoneyDto::from(&initial),
            annual_contribution: MoneyDto::from(&annual_contribution),
            annual_expenses: MoneyDto::from(&expenses),
            pension_monthly: MoneyDto::from(&pension),
            pension_age: request.pension_age.max(request.independence_age),
            buffer_years: request.buffer_years,
            equity_share_percent: request.equity_share_percent.clone(),
            cost_basis_percent: request.cost_basis_percent.clone(),
            capital_gain_tax_percent: request.capital_gain_tax_percent.clone(),
            annual_wealth_tax_percent: request.annual_wealth_tax_percent.clone(),
            withdrawal_fee_percent: request.withdrawal_fee_percent.clone(),
            pension_tax_percent: request.pension_tax_percent.clone(),
            scenarios: request.scenarios,
            seed: result.seed,
        };
        Ok(FireMonteCarloDto {
            current_age: request.current_age,
            independence_age: request.independence_age,
            final_age: request.final_age,
            fire_number: MoneyDto::from(&result.fire_number),
            withdrawal_rate_percent: percent(withdrawal),
            success_probability: percent(probability),
            success_rate_ci95_low: percent(
                Decimal::from_f64_retain(result.success_rate_ci95_low).unwrap_or_default(),
            ),
            success_rate_ci95_high: percent(
                Decimal::from_f64_retain(result.success_rate_ci95_high).unwrap_or_default(),
            ),
            fire_reached_probability: percent(
                Decimal::from_f64_retain(result.fire_reached_probability).unwrap_or_default(),
            ),
            p10_final_nominal: MoneyDto::from(&result.p10_final_nominal),
            p50_final_nominal: MoneyDto::from(&result.p50_final_nominal),
            p90_final_nominal: MoneyDto::from(&result.p90_final_nominal),
            p10_final: MoneyDto::from(&result.p10_final),
            p50_final: MoneyDto::from(&result.p50_final),
            p90_final: MoneyDto::from(&result.p90_final),
            p10_at_independence_nominal: MoneyDto::from(&result.p10_at_independence_nominal),
            p50_at_independence_nominal: MoneyDto::from(&result.p50_at_independence_nominal),
            p90_at_independence_nominal: MoneyDto::from(&result.p90_at_independence_nominal),
            p10_at_independence: MoneyDto::from(&result.p10_at_independence),
            p50_at_independence: MoneyDto::from(&result.p50_at_independence),
            p90_at_independence: MoneyDto::from(&result.p90_at_independence),
            fire_number_nominal_at_independence: MoneyDto::from(
                &result.fire_number_nominal_at_independence,
            ),
            implied_withdrawal_rate_percent: result.implied_withdrawal_rate.map(|rate| {
                percent(Decimal::from_f64_retain(rate).unwrap_or_default())
            }),
            sustainable_monthly_withdrawal: MoneyDto::from(&result.sustainable_monthly_withdrawal),
            required_capital_at_independence: MoneyDto::from(
                &result.required_capital_at_independence,
            ),
            funding_gap: MoneyDto::from(&result.funding_gap),
            median_years_to_fire: result.median_years_to_fire,
            median_fire_age: result.median_fire_age,
            years_to_independence: result.years_to_independence,
            median_depletion_age: result.median_depletion_age,
            paths: result
                .paths
                .iter()
                .map(|point| FirePathPointDto {
                    age: point.age,
                    median: MoneyDto::from(&point.median),
                    p10: MoneyDto::from(&point.p10),
                    p90: MoneyDto::from(&point.p90),
                    survival: percent(Decimal::from_f64_retain(point.survival).unwrap_or_default()),
                })
                .collect(),
            scenarios: result.scenarios,
            seed: result.seed,
            heatmap,
            assumptions,
            disclaimer: "Simulazione Monte Carlo con assunzioni dichiarate: non è una previsione. \
                         I rendimenti attesi e la volatilità sono ipotesi, non promesse; inflazione, imposte e spese sono ipotesi."
                .into(),
        })
    }

    /// Analisi immobiliare: redditività corrente, rivalutazione e proiezione.
    /// Non legge né scrive valutazioni: è un calcolo what-if sui parametri.
    #[allow(clippy::too_many_lines)]
    pub fn property_analysis(
        &self,
        request: &PropertyAnalysisRequest,
    ) -> Result<PropertyAnalysisDto, ApiError> {
        let purchase_date = parse_date(&request.purchase_date)?;
        let purchase = Money::from_major(
            parse_decimal_text(&request.purchase_price, "prezzo di acquisto")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let renovation = Money::from_major(
            parse_decimal_text(&request.renovation_cost, "ristrutturazione")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let current = Money::from_major(
            parse_decimal_text(&request.current_value, "valore attuale")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let rent = Money::from_major(
            parse_decimal_text(&request.annual_rent, "affitto annuo")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let expenses = Money::from_major(
            parse_decimal_text(&request.annual_expenses, "spese annue")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let mortgage = Money::from_major(
            parse_decimal_text(&request.mortgage_balance, "mutuo residuo")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let mortgage_rate = parse_decimal_text(&request.mortgage_rate_percent, "tasso del mutuo")?
            / Decimal::from(100);
        let revaluation = parse_decimal_text(&request.revaluation_percent, "rivalutazione annua")?
            / Decimal::from(100);
        let inflation = parse_decimal_text(&request.inflation_percent, "inflazione annua")?
            / Decimal::from(100);
        if purchase.is_negative()
            || renovation.is_negative()
            || current.is_negative()
            || rent.is_negative()
            || expenses.is_negative()
            || mortgage.is_negative()
        {
            return Err(ApiError::Invalid(
                "gli importi immobiliari non possono essere negativi".into(),
            ));
        }
        if current.is_zero() {
            return Err(ApiError::Invalid(
                "il valore attuale dell'immobile deve essere positivo".into(),
            ));
        }
        if request.holding_years > 100 || request.projection_years > 100 {
            return Err(ApiError::Invalid(
                "l'orizzonte immobiliare non può superare 100 anni".into(),
            ));
        }
        let total_invested = purchase.checked_add(renovation)?;
        let equity = current
            .checked_sub(mortgage)
            .unwrap_or_else(|_| Money::zero(self.base));
        let noi = rent.checked_sub(expenses)?;
        let interest = Money::from_major(
            mortgage.to_decimal() * mortgage_rate,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let value_gain = current.checked_sub(purchase)?;
        let renovation_value = current.checked_sub(purchase)?.checked_sub(renovation)?;
        let ratio = |numerator: Decimal, denominator: Decimal| -> Option<Decimal> {
            (denominator > Decimal::ZERO).then(|| numerator / denominator)
        };
        let gross_yield = ratio(rent.to_decimal(), current.to_decimal());
        let net_yield = ratio(noi.to_decimal(), current.to_decimal());
        let ltv = ratio(mortgage.to_decimal(), current.to_decimal());
        let cash_on_cash = ratio(
            noi.checked_sub(interest)
                .unwrap_or_else(|_| Money::zero(self.base))
                .to_decimal(),
            equity.to_decimal(),
        );
        let holding = Decimal::from(request.holding_years.max(1));
        let revaluation_cagr = if request.holding_years > 0 && purchase.minor() > 0 {
            let growth = current.to_decimal() / purchase.to_decimal();
            growth
                .to_f64()
                .filter(|value| *value > 0.0)
                .map(|value| value.powf(1.0 / request.holding_years as f64) - 1.0)
                .and_then(Decimal::from_f64_retain)
        } else {
            None
        };
        let cumulative_rent = rent.to_decimal() * holding;
        let cumulative_costs = expenses.to_decimal() * holding + interest.to_decimal() * holding;
        let total_return = if total_invested.minor() > 0 {
            let gain = current.to_decimal() + cumulative_rent
                - cumulative_costs
                - total_invested.to_decimal();
            Some(gain / total_invested.to_decimal())
        } else {
            None
        };
        let annualized_return = total_return.and_then(|value| {
            if value <= Decimal::from(-1) {
                return None;
            }
            let annualized =
                (1.0 + value.to_f64()?).powf(1.0 / request.holding_years.max(1) as f64) - 1.0;
            Decimal::from_f64_retain(annualized)
        });
        let real_current_value = Money::from_major(
            current.to_decimal() / decimal_pow(Decimal::ONE + inflation, request.holding_years),
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let projected_value = Money::from_major(
            current.to_decimal()
                * decimal_pow(Decimal::ONE + revaluation, request.projection_years),
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let projected_annual_rent = Money::from_major(
            rent.to_decimal() * decimal_pow(Decimal::ONE + inflation, request.projection_years),
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let break_even_years =
            (noi.minor() > 0).then(|| total_invested.to_decimal() / noi.to_decimal());
        let mut warnings = Vec::new();
        if purchase.is_zero() {
            warnings.push(
                "Prezzo di acquisto assente: la rivalutazione storica non è calcolata.".into(),
            );
        }
        if rent.is_zero() {
            warnings.push("Affitto annuo assente: i rendimenti da locazione sono zero.".into());
        }
        if noi.is_negative() {
            warnings.push("Le spese superano l'affitto: il reddito operativo è negativo.".into());
        }
        if mortgage.minor() > current.minor() {
            warnings.push(
                "Il mutuo supera il valore dell'immobile: il patrimonio netto è negativo.".into(),
            );
        }
        Ok(PropertyAnalysisDto {
            label: request.label.trim().to_string(),
            purchase_date: format_date(purchase_date),
            holding_years: request.holding_years,
            projection_years: request.projection_years,
            purchase_price: MoneyDto::from(&purchase),
            renovation_cost: MoneyDto::from(&renovation),
            total_invested: MoneyDto::from(&total_invested),
            current_value: MoneyDto::from(&current),
            equity: MoneyDto::from(&equity),
            mortgage_balance: MoneyDto::from(&mortgage),
            annual_rent: MoneyDto::from(&rent),
            annual_expenses: MoneyDto::from(&expenses),
            net_operating_income: MoneyDto::from(&noi),
            gross_yield: gross_yield.map(percent).unwrap_or_else(|| "—".into()),
            net_yield: net_yield.map(percent).unwrap_or_else(|| "—".into()),
            cap_rate: net_yield.map(percent).unwrap_or_else(|| "—".into()),
            ltv: ltv.map(percent).unwrap_or_else(|| "—".into()),
            cash_on_cash: cash_on_cash.map(percent),
            value_gain: MoneyDto::from(&value_gain),
            renovation_value_created: MoneyDto::from(&renovation_value),
            revaluation_cagr: revaluation_cagr.map(percent),
            total_return: total_return.map(percent),
            annualized_return: annualized_return.map(percent),
            real_current_value: MoneyDto::from(&real_current_value),
            projected_value: MoneyDto::from(&projected_value),
            projected_annual_rent: MoneyDto::from(&projected_annual_rent),
            break_even_years: break_even_years.map(format_decimal),
            warnings,
        })
    }

    /// Analisi patrimoniale immobiliare multi-immobile: usa i valori reali del
    /// workspace, lascia esplicitamente non calcolabile ciò che manca e separa
    /// il dato osservato dall'assunzione di proiezione.
    pub fn property_portfolio_analysis(
        &self,
        request: &PropertyPortfolioRequest,
    ) -> Result<PropertyPortfolioDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let net_worth = parse_money_text(&request.net_worth, "patrimonio netto", self.base)?;
        let liquid_assets = parse_money_text(&request.liquid_assets, "liquidità", self.base)?;
        let annual_revaluation =
            parse_decimal_text(&request.annual_revaluation_percent, "rivalutazione annua")?
                / Decimal::from(100);
        let inflation = parse_decimal_text(&request.inflation_percent, "inflazione annua")?
            / Decimal::from(100);
        if annual_revaluation <= Decimal::from(-1) {
            return Err(ApiError::Invalid(
                "la rivalutazione annua deve essere maggiore di -100%".into(),
            ));
        }
        if inflation <= Decimal::from(-1) {
            return Err(ApiError::Invalid(
                "l'inflazione annua deve essere maggiore di -100%".into(),
            ));
        }

        let mut properties = Vec::with_capacity(request.properties.len());
        for property in &request.properties {
            if property.label.trim().is_empty() {
                return Err(ApiError::Invalid("etichetta immobile mancante".into()));
            }
            let purchase_date = optional_date(&property.purchase_date, "data di acquisto")?;
            let construction_year = property
                .construction_year
                .map(|year| {
                    i32::try_from(year)
                        .map_err(|_| ApiError::Invalid("anno di costruzione non valido".into()))
                })
                .transpose()?;
            let renovation_uplift =
                optional_percent(&property.renovation_uplift_percent, "rivalutazione attesa")?;
            properties.push(PropertyHoldingInput {
                label: property.label.trim().to_string(),
                current_value: optional_money(
                    &property.current_value,
                    "valore attuale",
                    self.base,
                )?,
                purchase_price: optional_money(
                    &property.purchase_price,
                    "prezzo di acquisto",
                    self.base,
                )?,
                purchase_date,
                annual_rent: optional_money(&property.annual_rent, "canone annuo", self.base)?,
                annual_expenses: optional_money(
                    &property.annual_expenses,
                    "spese annue",
                    self.base,
                )?,
                mortgage_balance: optional_money(
                    &property.mortgage_balance,
                    "mutuo residuo",
                    self.base,
                )?,
                construction_year,
                renovation_cost: optional_money(
                    &property.renovation_cost,
                    "costo ristrutturazione",
                    self.base,
                )?,
                renovation_uplift,
                renovation_annual_rent_uplift: optional_money(
                    &property.renovation_annual_rent_uplift,
                    "aumento canone annuo",
                    self.base,
                )?,
            });
        }

        let result = analyze_properties(&PropertyPortfolioInput {
            as_of,
            net_worth,
            liquid_assets,
            projection_years: request.projection_years,
            annual_revaluation,
            inflation,
            properties,
        })?;

        let properties = result
            .properties
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let source = &request.properties[index];
                PropertyPortfolioHoldingDto {
                    label: item.label.clone(),
                    value_source: source.value_source.trim().to_string(),
                    valued_on: source.valued_on.trim().to_string(),
                    mortgage_source: source.mortgage_source.trim().to_string(),
                    current_value: optional_money_dto(item.current_value),
                    purchase_price: optional_money_dto(item.purchase_price),
                    projected_value: optional_money_dto(item.projected_value),
                    real_projected_value: optional_money_dto(item.real_projected_value),
                    projected_value_with_renovation: optional_money_dto(
                        item.projected_value_with_renovation,
                    ),
                    renovation_net_benefit: optional_money_dto(item.renovation_net_benefit),
                    cumulative_revaluation: percent(item.cumulative_revaluation),
                    equity: optional_money_dto(item.equity),
                    projected_equity: optional_money_dto(item.projected_equity),
                    mortgage_balance: MoneyDto::from(&item.mortgage_balance),
                    annual_rent: optional_money_dto(item.annual_rent),
                    annual_expenses: optional_money_dto(item.annual_expenses),
                    net_operating_income: optional_money_dto(item.net_operating_income),
                    gross_yield: optional_percent_text(item.gross_yield),
                    net_yield: optional_percent_text(item.net_yield),
                    ltv: optional_percent_text(item.ltv),
                    value_gain: optional_money_dto(item.value_gain),
                    revaluation_cagr: optional_percent_text(item.revaluation_cagr),
                    share_of_net_worth: optional_percent_text(item.share_of_net_worth),
                    share_of_liquid_assets: optional_percent_text(item.share_of_liquid_assets),
                    age_years: item.age_years,
                    renovation: PropertyRenovationDto {
                        cost: optional_money_dto(item.renovation.cost),
                        expected_uplift: optional_percent_text(item.renovation.expected_uplift),
                        value_after: optional_money_dto(item.renovation.value_after),
                        value_created: optional_money_dto(item.renovation.value_created),
                        roi: optional_percent_text(item.renovation.roi),
                        annual_rent_uplift: optional_money_dto(item.renovation.annual_rent_uplift),
                        payback_years: item.renovation.payback_years.map(format_decimal),
                        reasons: item.renovation.reasons.clone(),
                    },
                    missing: item.missing.clone(),
                    notes: item.notes.clone(),
                }
            })
            .collect();

        Ok(PropertyPortfolioDto {
            as_of: format_date(result.as_of),
            projection_years: result.projection_years,
            annual_revaluation: percent(result.annual_revaluation),
            inflation: percent(result.inflation),
            property_count: result.property_count,
            valued_count: result.valued_count,
            rent_count: result.rent_count,
            renovation_count: result.renovation_count,
            properties,
            total_current_value: optional_money_dto(result.total_current_value),
            total_projected_value: optional_money_dto(result.total_projected_value),
            total_real_projected_value: optional_money_dto(result.total_real_projected_value),
            total_projected_value_with_renovation: optional_money_dto(
                result.total_projected_value_with_renovation,
            ),
            total_renovation_net_benefit: optional_money_dto(result.total_renovation_net_benefit),
            total_equity: optional_money_dto(result.total_equity),
            total_projected_equity: optional_money_dto(result.total_projected_equity),
            cumulative_revaluation: percent(result.cumulative_revaluation),
            total_mortgage: MoneyDto::from(&result.total_mortgage),
            total_annual_rent: optional_money_dto(result.total_annual_rent),
            total_annual_expenses: optional_money_dto(result.total_annual_expenses),
            total_noi: optional_money_dto(result.total_noi),
            total_gross_yield: optional_percent_text(result.total_gross_yield),
            total_net_yield: optional_percent_text(result.total_net_yield),
            share_of_net_worth: optional_percent_text(result.share_of_net_worth),
            share_of_liquid_assets: optional_percent_text(result.share_of_liquid_assets),
            total_renovation_cost: optional_money_dto(result.total_renovation_cost),
            total_renovation_value_created: optional_money_dto(
                result.total_renovation_value_created,
            ),
            warnings: result.warnings,
            assumptions: result.assumptions,
        })
    }

    /// Costruisce una scala di BTP reali: metadati dal CSV MEF e prezzi
    /// dall'API JSON di Borsa Italiana. Senza consenso non parte alcuna
    /// richiesta; se Borsa non risponde il prezzo è una stima a 100 marcata,
    /// mentre ISIN, cedola e scadenza restano quelli ufficiali del MEF.
    pub fn bond_ladder_plan(
        &self,
        request: &BondLadderPlanRequest,
    ) -> Result<BondLadderPlanDto, ApiError> {
        if !request.consent {
            return Err(ApiError::Conflict(
                "serve il consenso esplicito per contattare MEF, Yahoo Finance e Borsa Italiana"
                    .into(),
            ));
        }
        let settlement = parse_date(&request.settlement)?;
        let annual = Money::from_major(
            parse_decimal_text(&request.annual_expenses, "spese annuali")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let available = Money::from_major(
            parse_decimal_text(&request.available_capital, "capitale disponibile")?,
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let inflation =
            parse_decimal_text(&request.inflation_percent, "inflazione")? / Decimal::from(100);
        let equity_share = parse_decimal_text(&request.equity_share_percent, "quota azionaria")?
            / Decimal::from(100);
        if request.years == 0 || request.years > 50 {
            return Err(ApiError::Invalid(
                "la copertura deve durare fra 1 e 50 anni".into(),
            ));
        }
        if annual.minor() <= 0 || available.minor() <= 0 {
            return Err(ApiError::Invalid(
                "spese annuali e capitale disponibile devono essere positivi".into(),
            ));
        }
        if inflation <= Decimal::from(-1) {
            return Err(ApiError::Invalid(
                "l'inflazione deve essere maggiore di -100%".into(),
            ));
        }
        if !(Decimal::ZERO..Decimal::ONE).contains(&equity_share) {
            return Err(ApiError::Invalid(
                "la quota azionaria deve essere minore di 100: una parte del capitale deve restare alla scala obbligazionaria".into(),
            ));
        }
        let cache_key = format!(
            "{}|{}|{}|{}|{}|{}",
            request.settlement,
            request.annual_expenses,
            request.years,
            request.available_capital,
            request.inflation_percent,
            request.equity_share_percent
        );
        if let Ok(cache) = self.bond_plan_cache.lock() {
            if let Some(cached) = cache.as_ref() {
                if cached.key == cache_key
                    && cached.at.elapsed() < std::time::Duration::from_secs(300)
                {
                    let mut dto = cached.plan.clone();
                    dto.cache_status = "cache".into();
                    return Ok(dto);
                }
            }
        }
        let params = market::BtpLadderParams {
            settlement,
            annual_expenses: annual.to_decimal(),
            years: request.years,
            available_capital: available.to_decimal(),
            inflation,
            equity_share,
        };
        let plan = market::BtpProvider::new()
            .with_consent(request.consent)
            .plan(&params)
            .map_err(map_btp_error)?;
        let rungs = plan
            .rungs
            .iter()
            .map(|rung| {
                let has_isin = !rung.isin.is_empty();
                Ok(BondLadderPlanRungDto {
                    year: rung.target_year,
                    age: None,
                    expense: money_dto(rung.expense, self.base)?,
                    present_value: money_dto(rung.invested, self.base)?,
                    funded: money_dto(rung.invested, self.base)?,
                    coverage: percent(rung.coverage),
                    isin: has_isin.then(|| rung.isin.clone()),
                    kind: rung.kind.clone(),
                    coupon: has_isin.then(|| percent(rung.coupon_rate)),
                    maturity: has_isin.then(|| format_date(rung.maturity)),
                    price: has_isin.then(|| format_decimal(rung.clean_price)),
                    yield_to_maturity: has_isin.then(|| percent(rung.yield_to_maturity)),
                    quantity: rung.quantity,
                    modified_duration: has_isin.then(|| format_decimal(rung.modified_duration)),
                    nominal: money_dto(rung.nominal, self.base)?,
                    coupon_income: money_dto(rung.coupon_income, self.base)?,
                    maturity_value: money_dto(rung.maturity_value, self.base)?,
                    uncovered: money_dto(rung.uncovered, self.base)?,
                    maturity_gap_months: rung.maturity_gap_months,
                    price_on: has_isin.then(|| format_date(rung.price_on)),
                    price_estimated: rung.price_estimated,
                    price_source: rung.price_source.clone(),
                    market_yield: rung.market_yield.map(percent_precise),
                    market_yield_symbol: rung.market_yield_symbol.clone(),
                    expected_interest: money_dto(rung.expected_interest, self.base)?,
                    years_to_maturity: format_decimal(rung.years_to_maturity),
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
        let source_calls = plan
            .source_calls
            .iter()
            .map(|call| BondSourceCallDto {
                provider: call.provider.clone(),
                url: call.url.clone(),
                outcome: call.outcome.clone(),
                detail: call.detail.clone(),
            })
            .collect();
        let source_status =
            if plan.rungs.iter().any(|rung| rung.price_estimated) || plan.yahoo_yields.is_empty() {
                "partial_estimate"
            } else {
                "live"
            };
        let borsa_prices = plan
            .rungs
            .iter()
            .filter(|rung| rung.price_source.contains("Borsa Italiana"))
            .count();
        let yahoo_yields_missing = plan.yahoo_yields.is_empty();
        let fallback_reason = plan
            .rungs
            .iter()
            .any(|rung| rung.price_estimated)
            .then(|| {
                "Almeno un prezzo Borsa non era disponibile: la riga usa una stima a 100, non un prezzo di mercato."
                    .to_string()
            })
            .or_else(|| {
                yahoo_yields_missing.then(|| {
                    "Yahoo Finance non ha fornito la curva ETF BTP: gli interessi stimati usano l'YTM del titolo MEF/Borsa, non un dato Yahoo. Apri «Chiamate di rete» per il dettaglio."
                        .to_string()
                })
            });
        let monthly = Money::from_major(
            annual.to_decimal() / Decimal::from(12),
            self.base,
            RoundingPolicy::HalfEven,
        )?;
        let fetched_at = chrono::Utc::now().to_rfc3339();
        let market_yields = plan
            .yahoo_yields
            .iter()
            .map(|item| BondMarketYieldDto {
                symbol: item.symbol.clone(),
                name: item.name.clone(),
                yield_percent: percent_precise(item.yield_rate),
                price: format_decimal(item.price),
                as_of: format_date(item.on),
                anchor_years: item.anchor_years,
            })
            .collect::<Vec<_>>();
        let yahoo_symbols = plan
            .yahoo_yields
            .iter()
            .map(|item| item.symbol.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let data_source = if plan.yahoo_yields.is_empty() {
            format!(
                "MEF CSV scadenze {} + Borsa Italiana API JSON (prezzi e YTM); Yahoo Finance non ha fornito la curva ETF BTP",
                plan.mef_as_of
            )
        } else {
            format!(
                "MEF CSV scadenze {} + Yahoo Finance (curva ETF BTP: {}) + Borsa Italiana ({} prezzi)",
                plan.mef_as_of, yahoo_symbols, borsa_prices
            )
        };
        let dto = BondLadderPlanDto {
            settlement: format_date(plan.settlement),
            monthly_expenses: MoneyDto::from(&monthly),
            annual_expenses: MoneyDto::from(&annual),
            years: plan.years,
            annual_yield: percent(plan.weighted_yield),
            inflation: percent(plan.inflation),
            available_capital: MoneyDto::from(&available),
            required_capital: money_dto(plan.required_capital, self.base)?,
            bond_budget: money_dto(plan.bond_budget, self.base)?,
            bond_budget_target: money_dto(plan.bond_budget_target, self.base)?,
            equity_budget: money_dto(plan.equity_budget, self.base)?,
            funded_capital: money_dto(plan.total_invested, self.base)?,
            coverage: percent(plan.coverage),
            full_coverage: plan.full_coverage,
            annual_income_covered: money_dto(plan.covered_expenses, self.base)?,
            covered_expenses: money_dto(plan.covered_expenses, self.base)?,
            uncovered_expenses: money_dto(plan.uncovered_expenses, self.base)?,
            total_invested: money_dto(plan.total_invested, self.base)?,
            total_coupon_income: money_dto(plan.total_coupon_income, self.base)?,
            total_maturity_value: money_dto(plan.total_maturity_value, self.base)?,
            total_expected_interest: money_dto(plan.total_expected_interest, self.base)?,
            total_expenses: money_dto(plan.total_expenses, self.base)?,
            weighted_yield: percent(plan.weighted_yield),
            weighted_modified_duration: format_decimal(plan.weighted_modified_duration),
            equity_share_actual: percent(plan.equity_share_actual),
            mef_as_of: plan.mef_as_of.clone(),
            market_yield_source: plan.market_yield_source.clone(),
            market_yield_as_of: plan.market_yield_as_of.map(format_date),
            interest_convention: plan.interest_convention.clone(),
            market_yields,
            fetched_at: fetched_at.clone(),
            cache_status: "live".into(),
            data_source,
            source_status: source_status.into(),
            fallback_reason,
            source_calls,
            rungs,
            warnings: plan.warnings.clone(),
        };
        // Non cachare un fallback: se Yahoo torna raggiungibile, la stessa
        // richiesta deve poter fare un nuovo tentativo live invece di
        // riproporre per cinque minuti un piano degradato.
        if source_status == "live" {
            if let Ok(mut cache) = self.bond_plan_cache.lock() {
                *cache = Some(BondPlanCache {
                    key: cache_key,
                    at: std::time::Instant::now(),
                    plan: dto.clone(),
                });
            }
        }
        Ok(dto)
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

    /// Importa o aggiorna un indice direttamente dalla serie giornaliera di
    /// Yahoo Finance. Non usa CSV né valori inseriti a mano: nome e valuta
    /// vengono dalla risposta del provider, e il simbolo è validato dal
    /// provider prima della richiesta.
    pub fn import_yahoo_benchmark(
        &mut self,
        request: &BenchmarkYahooRequest,
    ) -> Result<BenchmarkDto, ApiError> {
        self.import_yahoo_benchmark_from(request, market::YAHOO_FX_CHART_URL)
    }

    /// Variante con endpoint esplicito per i test offline.
    pub fn import_yahoo_benchmark_from(
        &mut self,
        request: &BenchmarkYahooRequest,
        base_url: &str,
    ) -> Result<BenchmarkDto, ApiError> {
        if !request.consent {
            return Err(ApiError::Conflict(
                "consenso di rete assente: nessuna richiesta effettuata".into(),
            ));
        }
        let symbol = request.symbol.trim();
        if symbol.is_empty() {
            return Err(ApiError::Invalid("simbolo Yahoo mancante".into()));
        }
        let provider = self.yahoo_provider(base_url);
        // Dieci anni coprono i periodi annuali e i confronti storici senza
        // scaricare l'intera vita dello strumento. Le chiusure giornaliere sono
        // il dato usato dal confronto del portafoglio.
        let series = provider
            .series(symbol, "10y", "1d")
            .map_err(|error| map_yahoo_error(error, symbol))?;
        let Some(currency_code) = series.currency.as_deref() else {
            return Err(ApiError::Invalid(
                "Yahoo non ha dichiarato la valuta: benchmark non importato".into(),
            ));
        };
        let currency = Currency::from_code(currency_code).map_err(|_| {
            ApiError::Invalid(format!(
                "valuta Yahoo non supportata per il benchmark: {currency_code}"
            ))
        })?;
        if series.bars.is_empty() {
            return Err(ApiError::Invalid(
                "serie Yahoo vuota: nessun punto benchmark importato".into(),
            ));
        }
        let name = series.symbol.trim();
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
        let fetched_at = chrono::Utc::now().to_rfc3339();
        let points: Vec<cifra_store::BenchmarkPoint> = series
            .bars
            .iter()
            .map(|bar| cifra_store::BenchmarkPoint {
                on: bar.on,
                value: bar.close,
                source: market::YAHOO_SERIES_SOURCE.into(),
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

    /// PAT-2 — Evoluzione del patrimonio netto: serie mensile scomposta in
    /// risparmio, mercato, cambio e rivalutazioni, con residuo esposto,
    /// totali e pietre miliari. Finestra: ultimi 24 mesi.
    pub fn evolution(&self, request: &EvolutionRequest) -> Result<EvolutionDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let report = evolution::net_worth_evolution(&self.store, as_of, self.base)?;
        let share = |value: Option<Decimal>| value.map(|item| item.to_string());
        Ok(EvolutionDto {
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            starting_net: MoneyDto::from(&report.starting_net),
            ending_net: MoneyDto::from(&report.ending_net),
            total_change: MoneyDto::from(&report.total_change),
            total_change_percent: share(report.total_change_percent),
            months: report
                .months
                .iter()
                .map(|row| EvolutionMonthDto {
                    month: row.month.format("%Y-%m").to_string(),
                    label: month_label(row.end),
                    end: format_date(row.end),
                    savings: MoneyDto::from(&row.savings),
                    market: MoneyDto::from(&row.market),
                    fx: MoneyDto::from(&row.fx),
                    revaluations: MoneyDto::from(&row.revaluations),
                    delta_net: MoneyDto::from(&row.delta_net),
                    residual: MoneyDto::from(&row.residual),
                    net_end: MoneyDto::from(&row.net_end),
                    savings_share: share(row.savings_share),
                    market_share: share(row.market_share),
                    fx_share: share(row.fx_share),
                    revaluations_share: share(row.revaluations_share),
                })
                .collect(),
            totals: EvolutionTotalsDto {
                savings: MoneyDto::from(&report.totals.savings),
                market: MoneyDto::from(&report.totals.market),
                fx: MoneyDto::from(&report.totals.fx),
                revaluations: MoneyDto::from(&report.totals.revaluations),
                delta_net: MoneyDto::from(&report.totals.delta_net),
                residual: MoneyDto::from(&report.totals.residual),
                savings_share: share(report.totals.savings_share),
                market_share: share(report.totals.market_share),
                fx_share: share(report.totals.fx_share),
                revaluations_share: share(report.totals.revaluations_share),
            },
            milestones: report
                .milestones
                .iter()
                .map(|item| EvolutionMilestoneDto {
                    threshold: MoneyDto::from(&item.threshold),
                    month: item.month.format("%Y-%m").to_string(),
                    reached_on: format_date(item.reached_on),
                    net: MoneyDto::from(&item.net),
                })
                .collect(),
            max_net: MoneyDto::from(&report.max_net),
            max_on: format_date(report.max_on),
            window_months: report.window_months,
            window_shortened: report.window_shortened,
            rule: report.rule.to_string(),
            missing: report.missing.clone(),
            empty: report.months.is_empty(),
        })
    }

    /// PAT-4 — Veicoli e beni durevoli: deprezzamento da valutazioni datate
    /// inserite dall'utente, con curva dei soli punti registrati, vendita
    /// attesa (ultimo valore registrato) e costo di possesso v1 (solo
    /// deprezzamento). Nessuna stima di mercato, nessuna proiezione.
    pub fn vehicles(&self, request: &VehiclesRequest) -> Result<VehiclesDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let valuations = self.store.valuations()?;
        let report = analyze_vehicles(&valuations, as_of, self.base)?;
        let decimal = |value: Option<Decimal>| value.map(|item| item.to_string());
        let good_dto = |good: &cifra_plan::DurableGood| DurableGoodDto {
            label: good.label.clone(),
            section: good.section.key().to_string(),
            purchase_on: format_date(good.purchase_on),
            purchase_value: MoneyDto::from(&good.purchase_value),
            current_on: format_date(good.current_on),
            current_value: MoneyDto::from(&good.current_value),
            points: good
                .points
                .iter()
                .map(|point| VehicleCurvePointDto {
                    valued_on: format_date(point.valued_on),
                    value: MoneyDto::from(&point.value),
                    change: point.change.as_ref().map(MoneyDto::from),
                    days_since_previous: point.days_since_previous,
                })
                .collect(),
            depreciation: MoneyDto::from(&good.depreciation),
            depreciation_percent: decimal(good.depreciation_percent),
            days: good.days,
            years: decimal(good.years),
            average_linear_rate_per_year: good
                .average_linear_rate_per_year
                .as_ref()
                .map(MoneyDto::from),
            expected_sale: MoneyDto::from(&good.expected_sale),
            ownership_cost: MoneyDto::from(&good.ownership_cost),
            single_valuation: good.single_valuation,
        };
        Ok(VehiclesDto {
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            vehicles: report.vehicles.iter().map(good_dto).collect(),
            other_goods: report.other_goods.iter().map(good_dto).collect(),
            totals: VehiclesTotalsDto {
                purchase: MoneyDto::from(&report.totals.purchase),
                current: MoneyDto::from(&report.totals.current),
                depreciation: MoneyDto::from(&report.totals.depreciation),
                depreciation_percent: decimal(report.totals.depreciation_percent),
            },
            rule: report.rule.to_string(),
            missing: report.missing.clone(),
            empty: report.empty,
        })
    }

    /// PAT-5 — Previdenza e TFR: crescita da valutazioni datate inserite
    /// dall'utente, con curva dei soli punti registrati e totali di pagina.
    /// La pensione pubblica stimata è letta sola da `fire_config` (D4) e
    /// mai ricalcolata; se assente, nulla o non valorizzata, il motore la
    /// dichiara in `missing` e PAT-5 non la scrive. Nessuna rivalutazione
    /// legale calcolata (D3); versamenti, rendimento e costi del fondo e
    /// contributi pubblici non hanno fonte dati in v1 (D5).
    /// D4: lettura sola da `fire_config` della stima di pensione pubblica
    /// inserita dall'utente; una stima non interpretabile o non positiva
    /// equivale a «non inserita» (il motore lo dichiara in `missing`) e
    /// non fa fallire la lettura della pagina. Usata da `pension` (PAT-5)
    /// e da `decumulation` (PIA-6).
    fn public_pension_from_fire_config(&self) -> Result<Option<PublicPensionEstimate>, ApiError> {
        let Some(config) = self.fire_config()? else {
            return Ok(None);
        };
        let monthly = parse_decimal_text(&config.pension_monthly, "pensione mensile")
            .ok()
            .and_then(|value| Money::from_major(value, self.base, RoundingPolicy::HalfEven).ok());
        Ok(match monthly {
            Some(monthly) if monthly.minor() > 0 => Some(PublicPensionEstimate {
                monthly,
                from_age: config.pension_age,
            }),
            _ => None,
        })
    }

    pub fn pension(&self, request: &PensionRequest) -> Result<PensionDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let valuations = self.store.valuations()?;
        let public_pension = self.public_pension_from_fire_config()?;
        let report = analyze_pension(&valuations, as_of, self.base, public_pension)?;
        let decimal = |value: Option<Decimal>| value.map(|item| item.to_string());
        let holding_dto = |holding: &cifra_plan::RetirementHolding| RetirementHoldingDto {
            label: holding.label.clone(),
            section: holding.section.key().to_string(),
            initial_on: format_date(holding.initial_on),
            initial_value: MoneyDto::from(&holding.initial_value),
            current_on: format_date(holding.current_on),
            current_value: MoneyDto::from(&holding.current_value),
            points: holding
                .points
                .iter()
                .map(|point| PensionCurvePointDto {
                    valued_on: format_date(point.valued_on),
                    value: MoneyDto::from(&point.value),
                    change: point.change.as_ref().map(MoneyDto::from),
                    days_since_previous: point.days_since_previous,
                })
                .collect(),
            growth: MoneyDto::from(&holding.growth),
            growth_percent: decimal(holding.growth_percent),
            days: holding.days,
            years: decimal(holding.years),
            average_linear_rate_per_year: holding
                .average_linear_rate_per_year
                .as_ref()
                .map(MoneyDto::from),
            single_valuation: holding.single_valuation,
        };
        Ok(PensionDto {
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            tfr: report.tfr.iter().map(holding_dto).collect(),
            pension_funds: report.pension_funds.iter().map(holding_dto).collect(),
            totals: PensionTotalsDto {
                initial: MoneyDto::from(&report.totals.initial),
                current: MoneyDto::from(&report.totals.current),
                growth: MoneyDto::from(&report.totals.growth),
                growth_percent: decimal(report.totals.growth_percent),
            },
            public_pension: report.public_pension.as_ref().map(|estimate| {
                PublicPensionEstimateDto {
                    monthly: MoneyDto::from(&estimate.monthly),
                    from_age: estimate.from_age,
                    source: estimate.source().to_string(),
                }
            }),
            rule: report.rule.to_string(),
            missing: report.missing.clone(),
            empty: report.empty,
        })
    }

    /// PAT-8 — Crediti e altri beni: variazione dei crediti da valutazioni
    /// datate inserite dall'utente, con curva dei soli punti registrati e
    /// totali di pagina. Le voci `Other` restano in PAT-4 (E1); nessuna
    /// stima di recuperabilità, nessuna svalutazione calcolata, nessuna
    /// scadenza (E3).
    pub fn credits(&self, request: &CreditsRequest) -> Result<CreditsDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let valuations = self.store.valuations()?;
        let report = analyze_credits(&valuations, as_of, self.base)?;
        let decimal = |value: Option<Decimal>| value.map(|item| item.to_string());
        Ok(CreditsDto {
            as_of: format_date(report.as_of),
            base: report.base.code().to_string(),
            credits: report
                .credits
                .iter()
                .map(|credit| CreditDto {
                    label: credit.label.clone(),
                    initial_on: format_date(credit.initial_on),
                    initial_value: MoneyDto::from(&credit.initial_value),
                    current_on: format_date(credit.current_on),
                    current_value: MoneyDto::from(&credit.current_value),
                    points: credit
                        .points
                        .iter()
                        .map(|point| CreditCurvePointDto {
                            valued_on: format_date(point.valued_on),
                            value: MoneyDto::from(&point.value),
                            change: point.change.as_ref().map(MoneyDto::from),
                            days_since_previous: point.days_since_previous,
                        })
                        .collect(),
                    change: MoneyDto::from(&credit.change),
                    change_percent: decimal(credit.change_percent),
                    days: credit.days,
                    years: decimal(credit.years),
                    average_linear_rate_per_year: credit
                        .average_linear_rate_per_year
                        .as_ref()
                        .map(MoneyDto::from),
                    single_valuation: credit.single_valuation,
                })
                .collect(),
            totals: CreditsTotalsDto {
                initial: MoneyDto::from(&report.totals.initial),
                current: MoneyDto::from(&report.totals.current),
                change: MoneyDto::from(&report.totals.change),
                change_percent: decimal(report.totals.change_percent),
            },
            rule: report.rule.to_string(),
            missing: report.missing.clone(),
            empty: report.empty,
        })
    }

    /// PIA-6 — Decumulo e pensione: piano di prelievo deterministico anno
    /// per anno con soglie di guardia, ordine di prelievo e confronto
    /// rendita vs capitale. I comparti assenti sono precompilati
    /// dall'archivio (E1: liquidità e investimenti dal patrimonio netto,
    /// previdenza dai totali di PAT-5); la pensione assente è letta da
    /// `fire_config` (E3). La differenza fra patrimonio netto e somma dei
    /// comparti è dichiarata in `missing` con l'importo (E1).
    pub fn decumulation(&self, request: &DecumulationRequest) -> Result<DecumulationDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let net_worth = engine::net_worth(&self.store, as_of, self.base)?;
        let valuations = self.store.valuations()?;
        let config = self.fire_config()?;
        let public_pension = self.public_pension_from_fire_config()?;
        let pension_report = analyze_pension(&valuations, as_of, self.base, public_pension)?;
        let optional_money =
            |value: &Option<String>, label: &str| -> Result<Option<Money>, ApiError> {
                match value {
                    Some(text) if !text.trim().is_empty() => {
                        Ok(Some(parse_money_text(text, label, self.base)?))
                    }
                    _ => Ok(None),
                }
            };
        let liquid = optional_money(&request.liquid, "liquidità")?.unwrap_or(net_worth.liquid);
        let invested =
            optional_money(&request.invested, "investimenti")?.unwrap_or(net_worth.invested);
        let pension_bucket = optional_money(&request.pension, "previdenza")?
            .unwrap_or(pension_report.totals.current);
        let compartments_total = liquid.checked_add(invested)?.checked_add(pension_bucket)?;
        let non_withdrawable = net_worth.net.checked_sub(compartments_total)?;
        let annual_expenses = parse_money_text(
            &request.annual_expenses,
            "spesa annua desiderata",
            self.base,
        )?;
        // Pensione: esplicita nella richiesta, altrimenti da `fire_config`
        // (mensile e anno di inizio ricavato dalle età, minimo anno 1).
        let config_pension = config.as_ref().and_then(|config| {
            parse_decimal_text(&config.pension_monthly, "pensione mensile")
                .ok()
                .and_then(|value| {
                    Money::from_major(value, self.base, RoundingPolicy::HalfEven).ok()
                })
                .filter(|monthly| monthly.minor() > 0)
                .map(|monthly| {
                    let start_year = config.pension_age.saturating_sub(config.current_age).max(1);
                    (monthly, start_year)
                })
        });
        let pension_monthly = optional_money(&request.pension_monthly, "pensione mensile")?
            .unwrap_or_else(|| {
                config_pension
                    .as_ref()
                    .map_or(Money::zero(self.base), |(monthly, _)| *monthly)
            });
        let pension_start_year = request
            .pension_start_year
            .or_else(|| config_pension.as_ref().map(|(_, start_year)| *start_year));
        let pension_start_year = if pension_monthly.minor() > 0 {
            pension_start_year
        } else {
            None
        };
        let current_age = request
            .current_age
            .or_else(|| config.as_ref().map(|config| config.current_age));
        let percent = |text: &str, label: &str| -> Result<Decimal, ApiError> {
            Ok(parse_decimal_text(text, label)? / Decimal::from(100))
        };
        let net_return = percent(&request.net_return_percent, "rendimento netto atteso")?;
        let inflation = percent(&request.inflation_percent, "inflazione attesa")?;
        let guard_high = percent(&request.guard_high_percent, "soglia di guardia alta")?;
        let guard_low = percent(&request.guard_low_percent, "soglia di guardia bassa")?;
        let cut = percent(&request.cut_percent, "taglio di spesa")?;
        let boost = percent(&request.boost_percent, "aumento di spesa")?;
        let annuity_rate = match &request.annuity_rate_percent {
            Some(text) if !text.trim().is_empty() => Some(percent(text, "tasso di rendita")?),
            _ => None,
        };
        let order = if request.order.is_empty() {
            [
                cifra_plan::Bucket::Liquid,
                cifra_plan::Bucket::Invested,
                cifra_plan::Bucket::Pension,
            ]
        } else {
            let mut parsed = Vec::with_capacity(3);
            for key in &request.order {
                parsed.push(match key.as_str() {
                    "liquid" => cifra_plan::Bucket::Liquid,
                    "invested" => cifra_plan::Bucket::Invested,
                    "pension" => cifra_plan::Bucket::Pension,
                    _ => {
                        return Err(ApiError::Invalid(format!(
                            "comparto sconosciuto nell'ordine di prelievo: {key}"
                        )));
                    }
                });
            }
            match <[cifra_plan::Bucket; 3]>::try_from(parsed) {
                Ok(order) => order,
                Err(_) => {
                    return Err(ApiError::Invalid(
                        "l'ordine di prelievo deve contenere i tre comparti".into(),
                    ));
                }
            }
        };
        let params = cifra_plan::DecumulationParams {
            buckets: cifra_plan::BucketAmounts {
                liquid,
                invested,
                pension: pension_bucket,
            },
            annual_expenses,
            pension_monthly,
            pension_start_year,
            net_return,
            inflation,
            horizon_years: request.horizon_years,
            guard_high,
            guard_low,
            cut,
            boost,
            order,
            annuity_rate,
            current_age,
            base: self.base,
        };
        let report = cifra_plan::plan_decumulation(&params)?;
        let decimal = |value: Option<Decimal>| value.map(|item| item.to_string());
        let buckets = |amounts: &cifra_plan::BucketAmounts| DecumulationBucketsDto {
            liquid: MoneyDto::from(&amounts.liquid),
            invested: MoneyDto::from(&amounts.invested),
            pension: MoneyDto::from(&amounts.pension),
        };
        let mut missing = report.missing.clone();
        // E1: la parte di patrimonio non prelevabile in v1, con l'importo.
        // Se i comparti indicati superano il patrimonio netto, lo si
        // dichiara invece di mostrare un importo negativo.
        if non_withdrawable.minor() >= 0 {
            missing.push(format!(
                "Di cui non prelevabile in v1: {} (immobili, veicoli, crediti, altri beni, meno passività). Le rate dei debiti non sono sottratte dal piano: inserirle nella spesa annua desiderata.",
                money_text(&non_withdrawable)
            ));
        } else {
            let excess = compartments_total.checked_sub(net_worth.net)?;
            missing.push(format!(
                "I comparti indicati superano il patrimonio netto di {}: verificare gli importi inseriti.",
                money_text(&excess)
            ));
        }
        Ok(DecumulationDto {
            as_of: format_date(as_of),
            base: self.base.code().to_string(),
            years: report
                .years
                .iter()
                .map(|year| DecumulationYearDto {
                    year: year.year,
                    age: year.age,
                    start: MoneyDto::from(&year.start),
                    target_spending: MoneyDto::from(&year.target_spending),
                    withdrawal_rate: decimal(year.withdrawal_rate),
                    guardrail: year.guardrail.key().to_string(),
                    effective_spending: MoneyDto::from(&year.effective_spending),
                    pension: MoneyDto::from(&year.pension),
                    need: MoneyDto::from(&year.need),
                    total_return: MoneyDto::from(&year.total_return),
                    withdrawal: MoneyDto::from(&year.withdrawal),
                    withdrawal_by_bucket: buckets(&year.withdrawal_by_bucket),
                    end: MoneyDto::from(&year.end),
                    end_by_bucket: buckets(&year.end_by_bucket),
                    shortfall: MoneyDto::from(&year.shortfall),
                })
                .collect(),
            totals: DecumulationTotalsDto {
                effective_spending_total: MoneyDto::from(&report.totals.effective_spending_total),
                pension_total: MoneyDto::from(&report.totals.pension_total),
                withdrawal_total: MoneyDto::from(&report.totals.withdrawal_total),
                return_total: MoneyDto::from(&report.totals.return_total),
                final_capital: MoneyDto::from(&report.totals.final_capital),
                average_withdrawal: MoneyDto::from(&report.totals.average_withdrawal),
                average_effective_spending: MoneyDto::from(
                    &report.totals.average_effective_spending,
                ),
                depletion_year: report.totals.depletion_year,
                guard_high_years: report.totals.guard_high_years,
                guard_low_years: report.totals.guard_low_years,
            },
            annuity: report
                .annuity
                .as_ref()
                .map(|annuity| DecumulationAnnuityDto {
                    rate: annuity.rate.to_string(),
                    annual_annuity: MoneyDto::from(&annuity.annual_annuity),
                    average_withdrawal: MoneyDto::from(&annuity.average_withdrawal),
                    average_effective_spending: MoneyDto::from(&annuity.average_effective_spending),
                    final_capital: MoneyDto::from(&annuity.final_capital),
                    years_covered: annuity.years_covered,
                }),
            assumptions: DecumulationAssumptionsDto {
                liquid: MoneyDto::from(&liquid),
                invested: MoneyDto::from(&invested),
                pension: MoneyDto::from(&pension_bucket),
                net_worth: MoneyDto::from(&net_worth.net),
                non_withdrawable: MoneyDto::from(&non_withdrawable),
                annual_expenses: MoneyDto::from(&annual_expenses),
                pension_monthly: MoneyDto::from(&pension_monthly),
                pension_start_year,
                net_return_percent: request.net_return_percent.clone(),
                inflation_percent: request.inflation_percent.clone(),
                horizon_years: request.horizon_years,
                guard_high_percent: request.guard_high_percent.clone(),
                guard_low_percent: request.guard_low_percent.clone(),
                cut_percent: request.cut_percent.clone(),
                boost_percent: request.boost_percent.clone(),
                order: params
                    .order
                    .iter()
                    .map(|bucket| bucket.key().to_string())
                    .collect(),
                annuity_rate_percent: request.annuity_rate_percent.clone(),
                current_age,
            },
            rule: report.rule.to_string(),
            missing,
            empty: report.empty,
        })
    }

    /// PIA-7 — Mutui e debiti: simulatore. Confronta gli scenari sul
    /// debito scelto alla data scelta, con il piano residuo (riuso della
    /// vista di PAT-6). Un solo debito alla volta (E1): gli altri debiti
    /// dell'archivio sono dichiarati in `missing`.
    pub fn mortgage_simulator(
        &self,
        request: &MortgageSimulatorRequest,
    ) -> Result<MortgageSimulatorDto, ApiError> {
        let as_of = parse_date(&request.as_of)?;
        let loans = self.store.loans()?;
        let percent = |text: &str, label: &str| -> Result<Decimal, ApiError> {
            let value = parse_decimal_text(text, label)?;
            if value <= Decimal::ZERO || value > Decimal::from(100) {
                return Err(ApiError::Invalid(format!(
                    "{label} deve essere tra zero e 100 per cento"
                )));
            }
            Ok(value / Decimal::from(100))
        };
        let empty_assumptions = || MortgageAssumptionsDto {
            prepay_amount: MoneyDto::from(&Money::zero(self.base)),
            prepay_mode: "duration".into(),
            subrogation_rate_percent: None,
            subrogation_months: None,
            subrogation_costs: MoneyDto::from(&Money::zero(self.base)),
            new_rate_percent: None,
            expected_return_percent: "4".into(),
        };
        let selected_loan = match request.loan_id.as_deref() {
            Some(id) => loans
                .iter()
                .find(|loan| loan.id.to_string() == id)
                .ok_or_else(|| ApiError::NotFound("debito".into()))?,
            None => match loans.first() {
                Some(loan) => loan,
                None => {
                    return Ok(MortgageSimulatorDto {
                        as_of: format_date(as_of),
                        base: self.base.code().to_string(),
                        loan_id: None,
                        loan_name: None,
                        scenarios: Vec::new(),
                        invest: None,
                        assumptions: empty_assumptions(),
                        schedule: Vec::new(),
                        total_installments: 0,
                        truncated: false,
                        rule: cifra_plan::MORTGAGE_RULE.to_string(),
                        // Il vuoto ha un solo messaggio, quello dichiarato dalla pagina.
                        missing: vec![cifra_plan::MORTGAGE_EMPTY.to_string()],
                        empty: true,
                    });
                }
            },
        };
        let plan = cifra_plan::amortize(
            selected_loan.principal,
            selected_loan.annual_rate,
            selected_loan.months,
            selected_loan.start_on,
        )?;
        let currency = selected_loan.principal.currency();
        let prepay_amount = match request.prepay_amount.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                parse_envelope_money(text, "importo da estinguere", currency)?
            }
            _ => Money::zero(self.base),
        };
        let prepay_mode = match request.prepay_mode.as_deref() {
            Some("payment") => cifra_plan::EarlyRepayment::ReducePayment,
            _ => cifra_plan::EarlyRepayment::ReduceDuration,
        };
        let subrogation_rate = match request.subrogation_rate_percent.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                Some(percent(text, "il nuovo TAN di surroga")?)
            }
            _ => None,
        };
        let subrogation_costs = match request.subrogation_costs.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                parse_envelope_money(text, "costi di surroga", currency)?
            }
            _ => Money::zero(self.base),
        };
        let new_rate = match request.new_rate_percent.as_deref() {
            Some(text) if !text.trim().is_empty() => Some(percent(text, "il nuovo tasso")?),
            _ => None,
        };
        let expected_return = match request.expected_return_percent.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                parse_decimal_text(text, "rendimento netto atteso")? / Decimal::from(100)
            }
            _ => Decimal::from(4) / Decimal::from(100),
        };
        let params = cifra_plan::MortgageCompareParams {
            plan: &plan,
            as_of,
            prepay_amount,
            prepay_mode,
            subrogation_rate,
            subrogation_months: request.subrogation_months,
            subrogation_costs,
            new_rate,
            expected_return,
            base: self.base,
        };
        let comparison = cifra_plan::compare_mortgage(&params)?;
        const SCHEDULE_LIMIT: usize = 480;
        let schedule = plan
            .rows
            .iter()
            .take(SCHEDULE_LIMIT)
            .map(|row| DebtInstallmentDto {
                index: row.index,
                due_on: format_date(row.due_on),
                payment: MoneyDto::from(&row.payment),
                interest: MoneyDto::from(&row.interest),
                principal: MoneyDto::from(&row.principal),
                balance: MoneyDto::from(&row.balance),
                paid: row.due_on <= as_of,
            })
            .collect();
        let kind_key = |kind: cifra_plan::ScenarioKind| match kind {
            cifra_plan::ScenarioKind::Base => "base",
            cifra_plan::ScenarioKind::PartialPrepay => "partial",
            cifra_plan::ScenarioKind::FullPrepay => "full",
            cifra_plan::ScenarioKind::Subrogation => "subrogation",
            cifra_plan::ScenarioKind::RateReset => "rate-reset",
        };
        let mut missing: Vec<String> = Vec::new();
        if comparison.empty {
            missing.push(cifra_plan::MORTGAGE_EMPTY.to_string());
        } else {
            missing.push(cifra_plan::MORTGAGE_NO_TAXES.to_string());
            missing.push(cifra_plan::MORTGAGE_RETURN_ASSUMPTION.to_string());
            missing.push(cifra_plan::MORTGAGE_RATE_DIFF_NOT_INVESTED.to_string());
            if subrogation_rate.is_none() {
                missing.push(cifra_plan::MORTGAGE_NO_SUBROGATION.to_string());
            }
            if new_rate.is_none() {
                missing.push(cifra_plan::MORTGAGE_NO_RESET.to_string());
            }
            if subrogation_rate.is_some() && subrogation_costs.minor() == 0 {
                missing.push(
                    "Costi di surroga non inseriti: il pareggio è calcolato a costi zero."
                        .to_string(),
                );
            }
            let other_loans = loans.len().saturating_sub(1) as u32;
            if other_loans > 0 {
                missing.push(format!(
                    "Altri {other_loans} debiti non confrontati in questa simulazione."
                ));
            }
        }
        Ok(MortgageSimulatorDto {
            as_of: format_date(as_of),
            base: self.base.code().to_string(),
            loan_id: Some(selected_loan.id.to_string()),
            loan_name: Some(selected_loan.name.clone()),
            scenarios: comparison
                .scenarios
                .iter()
                .map(|item| MortgageScenarioDto {
                    kind: kind_key(item.kind).to_string(),
                    payment: MoneyDto::from(&item.payment),
                    months: item.months,
                    interest_remaining: MoneyDto::from(&item.interest_remaining),
                    total_due: MoneyDto::from(&item.total_due),
                    saving: MoneyDto::from(&item.saving),
                    months_saved: item.months_saved,
                    breakeven_month: item.breakeven_month,
                    payment_delta: MoneyDto::from(&item.payment_delta),
                })
                .collect(),
            invest: comparison.invest.as_ref().map(|invest| MortgageInvestDto {
                amount: MoneyDto::from(&invest.amount),
                future_value: MoneyDto::from(&invest.future_value),
                gain: MoneyDto::from(&invest.gain),
                prepay_saving: MoneyDto::from(&invest.prepay_saving),
                outcome: match invest.outcome {
                    cifra_plan::InvestOutcome::Invest => "investire".into(),
                    cifra_plan::InvestOutcome::Repay => "estinguere".into(),
                    cifra_plan::InvestOutcome::Equal => "pari".into(),
                },
            }),
            assumptions: MortgageAssumptionsDto {
                prepay_amount: MoneyDto::from(&prepay_amount),
                prepay_mode: match prepay_mode {
                    cifra_plan::EarlyRepayment::ReducePayment => "payment".into(),
                    cifra_plan::EarlyRepayment::ReduceDuration => "duration".into(),
                },
                subrogation_rate_percent: request.subrogation_rate_percent.clone(),
                subrogation_months: request.subrogation_months,
                subrogation_costs: MoneyDto::from(&subrogation_costs),
                new_rate_percent: request.new_rate_percent.clone(),
                expected_return_percent: request
                    .expected_return_percent
                    .clone()
                    .unwrap_or_else(|| "4".into()),
            },
            schedule,
            total_installments: plan.rows.len() as u32,
            truncated: plan.rows.len() > SCHEDULE_LIMIT,
            rule: cifra_plan::MORTGAGE_RULE.to_string(),
            missing,
            empty: comparison.empty,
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

        let monte_carlo = self.simulate_monte_carlo(
            wealth.net,
            Money::zero(self.base),
            fire_number,
            10,
            Decimal::from(5),
            Decimal::from(15),
            Decimal::from(2),
            1000,
            42,
        )?;

        let monthly_savings = Money::from_minor(
            (statement.total_income.minor() - statement.total_expenses.minor()) / 12,
            self.base,
        );
        let average_monthly_expenses =
            Money::from_minor(statement.total_expenses.minor() / 12, self.base);
        Ok(PlanningDto {
            as_of: format_date(as_of),
            loans,
            goals,
            fire_number: MoneyDto::from(&fire_number),
            fire_progress,
            annual_expenses: MoneyDto::from(&statement.total_expenses),
            average_monthly_expenses: MoneyDto::from(&average_monthly_expenses),
            monthly_savings: MoneyDto::from(&monthly_savings),
            emergency_months: format!("{emergency_months:.1}").replace('.', ","),
            emergency_target: MoneyDto::from(&Money::from_minor(essential_monthly * 6, self.base)),
            monte_carlo,
            disclaimer: "Solo aritmetica sui tuoi dati: nessuna raccomandazione di investimento. \
                         Le stime fiscali sono di supporto e vanno verificate con un commercialista."
                .into(),
        })
    }

    /// Ricalcola lo scenario Monte Carlo con i parametri scelti dalla UI.
    pub fn monte_carlo(&self, request: &MonteCarloRequest) -> Result<MonteCarloDto, ApiError> {
        let initial = parse_decimal_text(&request.initial, "capitale iniziale")?;
        let monthly = parse_decimal_text(&request.monthly_contribution, "versamento mensile")?;
        let target = parse_decimal_text(&request.target, "obiettivo")?;
        if initial < Decimal::ZERO || monthly < Decimal::ZERO || target < Decimal::ZERO {
            return Err(ApiError::Invalid(
                "capitale, versamento e obiettivo non possono essere negativi".into(),
            ));
        }
        let expected = parse_decimal_text(&request.expected_return_percent, "rendimento atteso")?;
        let volatility = parse_decimal_text(&request.volatility_percent, "volatilità")?;
        let inflation = parse_decimal_text(&request.inflation_percent, "inflazione")?;
        if expected <= Decimal::from(-100) || inflation <= Decimal::from(-100) {
            return Err(ApiError::Invalid(
                "rendimento e inflazione devono essere maggiori di -100%".into(),
            ));
        }
        if volatility < Decimal::ZERO {
            return Err(ApiError::Invalid(
                "la volatilità non può essere negativa".into(),
            ));
        }
        self.simulate_monte_carlo(
            Money::from_major(initial, self.base, RoundingPolicy::HalfEven)?,
            Money::from_major(monthly, self.base, RoundingPolicy::HalfEven)?,
            Money::from_major(target, self.base, RoundingPolicy::HalfEven)?,
            request.years,
            expected,
            volatility,
            inflation,
            request.scenarios,
            request.seed,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn simulate_monte_carlo(
        &self,
        initial: Money,
        monthly: Money,
        target: Money,
        years: u32,
        expected_percent: Decimal,
        volatility_percent: Decimal,
        inflation_percent: Decimal,
        scenarios: u32,
        seed: u64,
    ) -> Result<MonteCarloDto, ApiError> {
        if !(1..=100).contains(&years) {
            return Err(ApiError::Invalid(
                "l'orizzonte deve essere compreso fra 1 e 100 anni".into(),
            ));
        }
        if !(1..=50_000).contains(&scenarios) {
            return Err(ApiError::Invalid(
                "le simulazioni devono essere comprese fra 1 e 50.000".into(),
            ));
        }
        if volatility_percent < Decimal::ZERO {
            return Err(ApiError::Invalid(
                "la volatilità non può essere negativa".into(),
            ));
        }
        let result = cifra_plan::monte_carlo(&cifra_plan::MonteCarloParams {
            initial,
            monthly_contribution: monthly,
            years,
            expected_return: expected_percent.to_f64().unwrap_or(0.0) / 100.0,
            volatility: volatility_percent.to_f64().unwrap_or(0.0) / 100.0,
            inflation: inflation_percent.to_f64().unwrap_or(0.0) / 100.0,
            target,
            scenarios,
            seed,
        })?;
        let probability = Decimal::from_f64_retain(result.success_probability).unwrap_or_default();
        let standard_error =
            Decimal::from_f64_retain(result.success_rate_standard_error).unwrap_or_default();
        let ci_low = Decimal::from_f64_retain(result.success_rate_ci95_low).unwrap_or_default();
        let ci_high = Decimal::from_f64_retain(result.success_rate_ci95_high).unwrap_or_default();
        Ok(MonteCarloDto {
            initial: MoneyDto::from(&initial),
            monthly_contribution: MoneyDto::from(&monthly),
            target: MoneyDto::from(&target),
            years,
            expected_return_percent: rate_input(expected_percent),
            volatility_percent: rate_input(volatility_percent),
            inflation_percent: rate_input(inflation_percent),
            scenarios,
            seed,
            p10: MoneyDto::from(&result.p10),
            p50: MoneyDto::from(&result.p50),
            p90: MoneyDto::from(&result.p90),
            success_probability: percent(probability),
            success_rate_standard_error: percent(standard_error),
            success_rate_ci95_low: percent(ci_low),
            success_rate_ci95_high: percent(ci_high),
            disclaimer: "Scenario simulato, non una previsione. I rendimenti sono \
                         ipotesi dichiarate e non includono imposte non verificate."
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

    /// Mette le regole alla prova sui movimenti reali del periodo: quale regola
    /// vince su ciascuno, con che spiegazione, e quante volte. Ordine, esiti e
    /// conteggi vengono dal motore; la UI non riapplica nulla.
    pub fn rule_tests(&self, request: &RuleTestsRequest) -> Result<RuleTestsDto, ApiError> {
        let start = parse_date(&request.start)?;
        let end = parse_date(&request.end)?;
        let period = Period::new(start, end)?;
        let limit = request.limit.clamp(1, 200) as usize;
        let rules = self.store.rules()?;
        let names: HashMap<String, String> = self
            .store
            .categories()?
            .into_iter()
            .map(|category| (category.id.to_string(), category.name))
            .collect();
        let mut hits: HashMap<String, u32> = HashMap::new();
        let mut rows: Vec<(NaiveDate, RuleTestRowDto)> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut tested: u32 = 0;
        let mut matched_count: u32 = 0;
        for detail in self.store.postings_detail(Some(period))? {
            // Un movimento per scrittura: la contropartita economica, che è il
            // lato su cui le regole propongono una categoria.
            if detail.amount.is_zero() || detail.account_kind.is_balance_sheet() {
                continue;
            }
            let entry_id = detail.entry_id.to_string();
            if !seen.insert(entry_id.clone()) {
                continue;
            }
            tested += 1;
            // L'importo si legge con il segno del movimento (uscite negative),
            // come nel registro: è il segno su cui le regole sono scritte.
            let amount = detail.amount.checked_neg()?;
            let matched = self.store.matching_rule(&detail.memo, &amount)?;
            let explanation = matched
                .as_ref()
                .map(|rule| format!("regola: {} «{}»", rule_kind_label(rule.kind), rule.pattern));
            let suggested = matched
                .as_ref()
                .and_then(|rule| names.get(&rule.category_id.to_string()).cloned());
            if let Some(rule) = &matched {
                matched_count += 1;
                *hits.entry(rule.id.to_string()).or_insert(0) += 1;
            }
            rows.push((
                detail.booked_on,
                RuleTestRowDto {
                    entry_id,
                    date: format_date(detail.booked_on),
                    description: detail.memo.clone(),
                    amount: MoneyDto::from(&amount),
                    category: detail.category_name.clone().unwrap_or_else(|| "—".into()),
                    matched_rule_id: matched.as_ref().map(|rule| rule.id.to_string()),
                    matched_priority: matched.as_ref().map(|rule| rule.priority),
                    explanation,
                    suggested_category: suggested,
                },
            ));
        }
        let rows = {
            rows.sort_by_key(|row| std::cmp::Reverse(row.0));
            rows.into_iter().take(limit).map(|(_, row)| row).collect()
        };
        let hits = rules
            .iter()
            .map(|rule| RuleHitDto {
                rule_id: rule.id.to_string(),
                priority: rule.priority,
                category_name: names
                    .get(&rule.category_id.to_string())
                    .cloned()
                    .unwrap_or_else(|| "—".into()),
                explanation: format!("regola: {} «{}»", rule_kind_label(rule.kind), rule.pattern),
                count: hits.get(&rule.id.to_string()).copied().unwrap_or(0),
            })
            .collect();
        Ok(RuleTestsDto {
            tested,
            matched: matched_count,
            unmatched: tested.saturating_sub(matched_count),
            rows,
            hits,
        })
    }

    /// Anagrafica dei beneficiari: movimenti, speso, incassato e ultimo
    /// movimento del periodo, più i duplicati suggeriti dal motore.
    pub fn payees(&self, request: &PayeesRequest) -> Result<PayeesDto, ApiError> {
        let start = parse_date(&request.start)?;
        let end = parse_date(&request.end)?;
        let period = Period::new(start, end)?;
        let base = self.base;
        let mut buckets: HashMap<
            String,
            (
                Money,
                Money,
                std::collections::HashSet<String>,
                Option<NaiveDate>,
            ),
        > = HashMap::new();
        for detail in self.store.postings_detail(Some(period))? {
            let Some(payee_id) = detail.payee_id else {
                continue;
            };
            let is_income = detail.account_kind == AccountKind::Income;
            if !is_income && detail.account_kind != AccountKind::Expense {
                continue;
            }
            if detail.amount.is_zero() {
                continue;
            }
            let converted = engine::to_base(&self.store, detail.amount, base, detail.booked_on)?;
            let (spent, received) = if is_income {
                (Money::zero(base), converted.checked_neg()?)
            } else {
                (converted, Money::zero(base))
            };
            let bucket = buckets.entry(payee_id.to_string()).or_insert_with(|| {
                (
                    Money::zero(base),
                    Money::zero(base),
                    std::collections::HashSet::new(),
                    None,
                )
            });
            bucket.0 = bucket.0.checked_add(spent)?;
            bucket.1 = bucket.1.checked_add(received)?;
            bucket.2.insert(detail.entry_id.to_string());
            bucket.3 = Some(match bucket.3 {
                Some(current) if current > detail.booked_on => current,
                _ => detail.booked_on,
            });
        }
        let mut rows: Vec<PayeeRowDto> = self
            .store
            .payees()?
            .into_iter()
            .map(|(id, name)| {
                let bucket = buckets.remove(&id.to_string());
                PayeeRowDto {
                    id: id.to_string(),
                    name,
                    entries: bucket
                        .as_ref()
                        .map(|value| value.2.len() as u32)
                        .unwrap_or(0),
                    spent: MoneyDto::from(
                        &bucket
                            .as_ref()
                            .map(|value| value.0)
                            .unwrap_or_else(|| Money::zero(base)),
                    ),
                    received: MoneyDto::from(
                        &bucket
                            .as_ref()
                            .map(|value| value.1)
                            .unwrap_or_else(|| Money::zero(base)),
                    ),
                    last_on: bucket.and_then(|value| value.3).map(format_date),
                }
            })
            .collect();
        rows.sort_by(|left, right| {
            right
                .entries
                .cmp(&left.entries)
                .then_with(|| left.name.cmp(&right.name))
        });
        let mut groups: std::collections::BTreeMap<String, Vec<&PayeeRowDto>> =
            std::collections::BTreeMap::new();
        for row in &rows {
            groups.entry(payee_key(&row.name)).or_default().push(row);
        }
        let mut duplicates = Vec::new();
        for (key, group) in groups {
            if key.is_empty() || group.len() < 2 {
                continue;
            }
            let keep = group[0];
            for merge in &group[1..] {
                duplicates.push(PayeeDuplicateDto {
                    keep_id: keep.id.clone(),
                    keep_name: keep.name.clone(),
                    merge_id: merge.id.clone(),
                    merge_name: merge.name.clone(),
                    reason: format!("nome normalizzato uguale: «{key}»"),
                    entries: merge.entries,
                });
            }
        }
        Ok(PayeesDto { rows, duplicates })
    }

    /// Unisce due beneficiari: le scritture passano a quello tenuto e l'altro
    /// viene eliminato. Atomico e registrato nella storia delle modifiche.
    pub fn payee_merge(&mut self, request: &PayeeMergeRequest) -> Result<PayeeMergeDto, ApiError> {
        self.snapshot_command(|api| api.payee_merge_inner(request))
    }

    fn payee_merge_inner(
        &mut self,
        request: &PayeeMergeRequest,
    ) -> Result<PayeeMergeDto, ApiError> {
        let keep = uuid::Uuid::parse_str(&request.keep_id)
            .map_err(|_| ApiError::Invalid("beneficiario non valido".into()))?;
        let merge = uuid::Uuid::parse_str(&request.merge_id)
            .map_err(|_| ApiError::Invalid("beneficiario non valido".into()))?;
        let moved = self
            .store
            .merge_payee(cifra_domain::PayeeId(keep), cifra_domain::PayeeId(merge))
            .map_err(|error| match error {
                cifra_store::StoreError::MissingEntity(_) => {
                    ApiError::NotFound("beneficiario".into())
                }
                cifra_store::StoreError::Conflict(message) => ApiError::Invalid(message),
                other => ApiError::Store(other),
            })?;
        let payees = self.payees(&PayeesRequest {
            start: request.start.clone(),
            end: request.end.clone(),
        })?;
        Ok(PayeeMergeDto {
            moved: moved as u32,
            payees,
        })
    }

    /// Uscite del periodo: categorie, essenziali vs discrezionali, fisse vs
    /// variabili e beneficiari, tutti calcolati dal motore.
    pub fn expenses(&self, request: &ExpensesRequest) -> Result<ExpensesDto, ApiError> {
        let end = parse_date(&request.end)?;
        let months = request.months.clamp(1, 24);
        let overview = engine::expenses_overview(&self.store, end, months, self.base)?;
        let last_month = Period::month(end.year(), end.month())?;
        let start = last_month
            .start
            .checked_sub_months(chrono::Months::new(months - 1))
            .ok_or_else(|| ApiError::Invalid("finestra non valida".into()))?;
        let categories: Vec<ExpenseCategoryDto> = overview
            .categories
            .iter()
            .map(|category| ExpenseCategoryDto {
                id: category.id.clone(),
                name: category.name.clone(),
                essential: category.essential,
                fixed: category.fixed,
                behavior: if category.fixed { "fixed" } else { "variable" }.into(),
                behavior_label: if category.fixed { "fissa" } else { "variabile" }.into(),
                total: MoneyDto::from(&category.total),
                entries: category.entries,
                active_months: category.active_months,
                months: category.months,
            })
            .collect();
        let payees: Vec<ExpensePayeeDto> = overview
            .payees
            .iter()
            .map(|payee| ExpensePayeeDto {
                id: payee
                    .name
                    .as_ref()
                    .map(|name| format!("payee:{name}"))
                    .unwrap_or_else(|| "none".into()),
                name: payee
                    .name
                    .clone()
                    .unwrap_or_else(|| "Senza beneficiario".into()),
                total: MoneyDto::from(&payee.total),
                entries: payee.entries,
            })
            .collect();
        Ok(ExpensesDto {
            start: format_date(start),
            end: format_date(last_month.end),
            months: overview.months,
            total: MoneyDto::from(&overview.total),
            essential_total: MoneyDto::from(&overview.essential_total),
            discretionary_total: MoneyDto::from(&overview.discretionary_total),
            fixed_total: MoneyDto::from(&overview.fixed_total),
            variable_total: MoneyDto::from(&overview.variable_total),
            categories,
            payees,
            fixed_rule: format!(
                "fissa = spende in tutti i {} mesi del periodo",
                overview.months
            ),
        })
    }

    /// Entrate degli ultimi mesi: fonti, serie mensile, media e ricorrenza.
    pub fn income_overview(
        &self,
        request: &IncomeOverviewRequest,
    ) -> Result<IncomeOverviewDto, ApiError> {
        let end = parse_date(&request.end)?;
        let months = request.months.clamp(1, 24);
        let overview = engine::income_overview(&self.store, end, months, self.base)?;
        let month_label = |date: NaiveDate| {
            let period = Period::month(date.year(), date.month());
            period
                .map(|period| period.label_it())
                .unwrap_or_else(|_| format_date(date))
        };
        let month_dto = |month: &engine::IncomeMonth| IncomeMonthDto {
            month: format_date(month.month),
            label: month_label(month.month),
            total: MoneyDto::from(&month.total),
        };
        let sources: Vec<IncomeSourceDto> = overview
            .sources
            .iter()
            .map(|source| {
                let full = source.active_months == months;
                let (recurrence, recurrence_label) = if full {
                    ("recurring", "ricorrente")
                } else if u64::from(source.active_months) * 2 >= u64::from(months) {
                    ("irregular", "irregolare")
                } else {
                    ("occasional", "occasionale")
                };
                IncomeSourceDto {
                    id: source.id.clone(),
                    name: source.name.clone(),
                    monthly: source.monthly.iter().map(MoneyDto::from).collect(),
                    total: MoneyDto::from(&source.total),
                    average: MoneyDto::from(&source.average),
                    active_months: source.active_months,
                    months,
                    last_on: source.last_on.map(format_date),
                    recurrence: recurrence.into(),
                    recurrence_label: recurrence_label.into(),
                }
            })
            .collect();
        let mut months_detail: Vec<IncomeMonthDto> = overview
            .months
            .iter()
            .zip(overview.per_month.iter())
            .map(|(month, total)| IncomeMonthDto {
                month: format_date(*month),
                label: month_label(*month),
                total: MoneyDto::from(total),
            })
            .collect();
        months_detail.reverse();
        Ok(IncomeOverviewDto {
            months: overview
                .months
                .iter()
                .map(|month| format_date(*month))
                .collect(),
            month_labels: overview
                .months
                .iter()
                .map(|month| month_label(*month))
                .collect(),
            months_detail,
            sources,
            total: MoneyDto::from(&overview.total),
            average: MoneyDto::from(&overview.average),
            best_month: overview.best.as_ref().map(month_dto),
            worst_month: overview.worst.as_ref().map(month_dto),
            gross_net_available: false,
        })
    }

    /// Sankey del periodo con il confronto sul periodo precedente di pari
    /// durata. Il grafico e la tabella leggono gli stessi numeri del motore.
    pub fn flows(&self, request: &FlowsRequest) -> Result<FlowsDto, ApiError> {
        let period = Period::new(parse_date(&request.start)?, parse_date(&request.end)?)?;
        let sankey = engine::sankey(&self.store, period, self.base)?;
        let comparison = engine::flow_comparison(&self.store, period, self.base)?;
        let previous = engine::previous_period(period)?;
        Ok(FlowsDto {
            sankey: sankey_dto(&sankey),
            comparison: comparison
                .iter()
                .map(|row| FlowComparisonDto {
                    id: row.id.clone(),
                    label: row.label.clone(),
                    current: MoneyDto::from(&row.current),
                    previous: MoneyDto::from(&row.previous),
                    delta: MoneyDto::from(&row.delta),
                })
                .collect(),
            previous_start: format_date(previous.start),
            previous_end: format_date(previous.end),
        })
    }

    /// Movimenti che compongono un nodo del Sankey: drill-down dal grafico.
    pub fn flow_entries(&self, request: &FlowEntriesRequest) -> Result<FlowEntriesDto, ApiError> {
        let period = Period::new(parse_date(&request.start)?, parse_date(&request.end)?)?;
        let drilldown = engine::flow_entries(&self.store, period, self.base, &request.node_id)?;
        Ok(FlowEntriesDto {
            node_id: drilldown.node_id.clone(),
            label: drilldown.label.clone(),
            total: MoneyDto::from(&drilldown.total),
            entries: drilldown
                .entries
                .iter()
                .map(|entry| FlowEntryDto {
                    entry_id: entry.entry_id.clone(),
                    booked_on: format_date(entry.booked_on),
                    description: entry.description.clone(),
                    payee: entry.payee.clone(),
                    account: entry.account.clone(),
                    amount: MoneyDto::from(&entry.amount),
                })
                .collect(),
        })
    }

    /// Albero delle categorie con movimenti e totale del periodo, i tag
    /// assegnati, i totali per tag e i suggerimenti del motore.
    pub fn categories_overview(
        &self,
        request: &CategoriesRequest,
    ) -> Result<CategoriesOverviewDto, ApiError> {
        let period = Period::new(parse_date(&request.start)?, parse_date(&request.end)?)?;
        let base = self.base;
        let mut buckets: HashMap<String, (Money, std::collections::HashSet<String>)> =
            HashMap::new();
        for detail in self.store.postings_detail(Some(period))? {
            let Some(category_id) = detail.category_id else {
                continue;
            };
            if detail.account_kind != AccountKind::Income
                && detail.account_kind != AccountKind::Expense
            {
                continue;
            }
            if detail.amount.is_zero() {
                continue;
            }
            let converted = engine::to_base(&self.store, detail.amount, base, detail.booked_on)?;
            let signed = converted.checked_neg()?;
            let bucket = buckets
                .entry(category_id.to_string())
                .or_insert_with(|| (Money::zero(base), std::collections::HashSet::new()));
            bucket.0 = bucket.0.checked_add(signed)?;
            bucket.1.insert(detail.entry_id.to_string());
        }
        let tags = self.store.tags()?;
        let tag_names: HashMap<String, String> = tags.iter().cloned().collect();
        let mut by_category: HashMap<String, Vec<TagRefDto>> = HashMap::new();
        for (category_id, tag_id) in self.store.category_tags()? {
            let Some(name) = tag_names.get(&tag_id) else {
                continue;
            };
            by_category.entry(category_id).or_default().push(TagRefDto {
                id: tag_id,
                name: name.clone(),
            });
        }
        let mut rows: Vec<CategoryRowDto> = self
            .store
            .categories()?
            .into_iter()
            .map(|category| {
                let bucket = buckets.get(&category.id.to_string());
                let mut tags = by_category
                    .get(&category.id.to_string())
                    .cloned()
                    .unwrap_or_default();
                tags.sort_by(|left, right| left.name.cmp(&right.name));
                CategoryRowDto {
                    id: category.id.to_string(),
                    parent_id: category.parent_id.map(|parent| parent.to_string()),
                    name: category.name,
                    kind: category_kind_key(category.kind).into(),
                    kind_label: category_kind_label(category.kind).into(),
                    essential: category.essential,
                    entries: bucket.map(|value| value.1.len() as u32).unwrap_or(0),
                    total: MoneyDto::from(
                        &bucket
                            .map(|value| value.0)
                            .unwrap_or_else(|| Money::zero(base)),
                    ),
                    tags,
                }
            })
            .collect();
        rows.sort_by(|left, right| {
            left.kind
                .cmp(&right.kind)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        let tags: Vec<TagTotalDto> = tags
            .into_iter()
            .map(|(id, name)| {
                let owners: Vec<&CategoryRowDto> = rows
                    .iter()
                    .filter(|row| row.tags.iter().any(|tag| tag.id == id))
                    .collect();
                let mut total = Money::zero(base);
                let mut entries = 0u32;
                for row in &owners {
                    total = total.checked_add(Money::from_minor(row.total.minor, base))?;
                    entries += row.entries;
                }
                Ok(TagTotalDto {
                    id,
                    name,
                    categories: owners.len() as u32,
                    entries,
                    total: MoneyDto::from(&total),
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
        let mut hints = Vec::new();
        for row in &rows {
            if row.entries == 0 {
                hints.push(CategoryHintDto {
                    kind: "unused".into(),
                    label: format!(
                        "categoria inutilizzata: «{}» — nessun movimento nel periodo",
                        row.name
                    ),
                });
            }
        }
        let mut groups: std::collections::BTreeMap<String, Vec<&CategoryRowDto>> =
            std::collections::BTreeMap::new();
        for row in &rows {
            groups.entry(payee_key(&row.name)).or_default().push(row);
        }
        for (key, group) in groups {
            if key.is_empty() || group.len() < 2 {
                continue;
            }
            let names: Vec<String> = group.iter().map(|row| format!("«{}»", row.name)).collect();
            hints.push(CategoryHintDto {
                kind: "duplicate".into(),
                label: format!(
                    "nomi normalizzati uguali ({key}): {} — valuta di unirle",
                    names.join(", ")
                ),
            });
        }
        for tag in &tags {
            if tag.categories == 0 {
                hints.push(CategoryHintDto {
                    kind: "tag_unused".into(),
                    label: format!("tag inutilizzato: «{}» — nessuna categoria", tag.name),
                });
            }
        }
        Ok(CategoriesOverviewDto { rows, tags, hints })
    }

    /// Marca una categoria come essenziale o discrezionale. Atomico e
    /// registrato nella storia delle modifiche.
    pub fn category_essential(
        &mut self,
        request: &CategoryEssentialRequest,
    ) -> Result<CategoriesOverviewDto, ApiError> {
        self.snapshot_command(|api| api.category_essential_inner(request))
    }

    fn category_essential_inner(
        &mut self,
        request: &CategoryEssentialRequest,
    ) -> Result<CategoriesOverviewDto, ApiError> {
        let id = uuid::Uuid::parse_str(&request.category_id)
            .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
        self.store
            .set_category_essential(cifra_domain::CategoryId(id), request.essential)
            .map_err(|error| match error {
                cifra_store::StoreError::MissingEntity(_) => ApiError::NotFound("categoria".into()),
                other => ApiError::Store(other),
            })?;
        self.categories_overview(&CategoriesRequest {
            start: request.start.clone(),
            end: request.end.clone(),
        })
    }

    /// Assegna o toglie un tag a una categoria. Il tag si crea per nome, quindi
    /// «deducibile» e «Deducibile» sono lo stesso tag. Atomico e in storia.
    pub fn category_tag(
        &mut self,
        request: &CategoryTagRequest,
    ) -> Result<CategoriesOverviewDto, ApiError> {
        self.snapshot_command(|api| api.category_tag_inner(request))
    }

    fn category_tag_inner(
        &mut self,
        request: &CategoryTagRequest,
    ) -> Result<CategoriesOverviewDto, ApiError> {
        let id = uuid::Uuid::parse_str(&request.category_id)
            .map_err(|_| ApiError::Invalid("categoria non valida".into()))?;
        let category = cifra_domain::CategoryId(id);
        let name = request.tag_name.trim();
        if request.assigned {
            let tag_id = self.store.ensure_tag(name)?;
            self.store
                .assign_tag(category, &tag_id)
                .map_err(|error| match error {
                    cifra_store::StoreError::MissingEntity(_) => {
                        ApiError::NotFound("categoria".into())
                    }
                    other => ApiError::Store(other),
                })?;
        } else {
            let existing = self
                .store
                .tags()?
                .into_iter()
                .find(|(_, tag)| tag.eq_ignore_ascii_case(name))
                .map(|(tag_id, _)| tag_id);
            match existing {
                Some(tag_id) => {
                    self.store.unassign_tag(category, &tag_id)?;
                    // Un tag senza categorie non è un dato, è un residuo:
                    // sparisce insieme all'ultima assegnazione.
                    self.store.delete_tag_if_unused(&tag_id)?;
                }
                None => return Err(ApiError::NotFound("tag".into())),
            }
        }
        self.categories_overview(&CategoriesRequest {
            start: request.start.clone(),
            end: request.end.clone(),
        })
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

/// Classificazione MiFID usata per uno strumento. La fonte è l'anagrafica:
/// `asset_class` se presente, altrimenti il tipo solo quando è sufficiente
/// (azioni, obbligazioni, cripto). Un ETF/fondo senza composizione resta non
/// classificato: non viene inventato un rischio.
fn mifid_instrument_risk(
    security: Option<&Security>,
) -> (Option<u8>, Option<String>, Option<String>, Option<String>) {
    let Some(security) = security else {
        return (
            None,
            None,
            Some("strumento assente dall'anagrafica: rischio non classificato".into()),
            None,
        );
    };
    if let Some(raw) = security
        .asset_class
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let class = raw.to_lowercase();
        let risk = if class.contains("obblig") || class.contains("bond") {
            Some(2)
        } else if class.contains("azion") || class == "equity" {
            Some(5)
        } else if class.contains("liquid") || class.contains("monet") || class == "cash" {
            Some(1)
        } else if class.contains("bilanci") || class == "mixed" {
            Some(3)
        } else if class.contains("immobil") || class.contains("reit") {
            Some(4)
        } else if class.contains("materie") || class.contains("commodit") || class == "gold" {
            Some(6)
        } else if class.contains("cripto") || class.contains("crypto") || class.contains("bitcoin")
        {
            Some(7)
        } else {
            None
        };
        if let Some(risk) = risk {
            return (
                Some(risk),
                Some(format!("asset_class: {raw} (mappatura dichiarata 1–7)")),
                None,
                Some(raw.to_string()),
            );
        }
    }
    // Fallback dichiarato: il nome è anagrafica reale. Si usano solo parole
    // esplicite, mai una stima. "Obbligazionario" contiene "azionario", quindi
    // il controllo sulle obbligazioni viene prima.
    let name = security.name.to_lowercase();
    if name.contains("obbligazion") || name.contains("bond") {
        return (
            Some(2),
            Some(format!(
                "nome anagrafico: {} (parola obbligazionario/bond)",
                security.name
            )),
            None,
            Some("Obbligazioni".into()),
        );
    }
    if name.contains("azionari") || name.contains("equity") {
        return (
            Some(5),
            Some(format!(
                "nome anagrafico: {} (parola azionario/equity)",
                security.name
            )),
            None,
            Some("Azioni".into()),
        );
    }
    if name.contains("monetari") || name.contains("liquidit") {
        return (
            Some(1),
            Some(format!(
                "nome anagrafico: {} (parola monetario/liquidità)",
                security.name
            )),
            None,
            Some("Liquidità".into()),
        );
    }
    match security.kind {
        SecurityKind::Stock => (
            Some(5),
            Some("tipo: Azioni (asset_class assente)".into()),
            None,
            Some("Azioni".into()),
        ),
        SecurityKind::Bond => (
            Some(2),
            Some("tipo: Obbligazioni (asset_class assente)".into()),
            None,
            Some("Obbligazioni".into()),
        ),
        SecurityKind::Crypto => (
            Some(7),
            Some("tipo: Cripto (asset_class assente)".into()),
            None,
            Some("Cripto".into()),
        ),
        SecurityKind::Etf | SecurityKind::Fund => (
            None,
            None,
            Some(format!(
                "{} senza asset_class: composizione non disponibile, rischio non classificato",
                security_kind_label(security.kind)
            )),
            None,
        ),
        SecurityKind::Other => (
            None,
            None,
            Some("asset_class assente o non mappata: rischio non classificato".into()),
            None,
        ),
    }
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

/// Codice stabile della classe, usato dai filtri del registro.
/// Periodi ampi del registro operazioni, calcolati sulla data di riferimento:
/// anno corrente, ultimi dodici mesi e anno precedente.
fn security_operations_ranges(to: NaiveDate) -> Vec<(&'static str, NaiveDate, NaiveDate)> {
    let year_start = NaiveDate::from_ymd_opt(to.year(), 1, 1).unwrap_or(to);
    let previous_start = NaiveDate::from_ymd_opt(to.year() - 1, 1, 1).unwrap_or(to);
    let previous_end = NaiveDate::from_ymd_opt(to.year() - 1, 12, 31).unwrap_or(to);
    let last12 = to
        .checked_sub_months(chrono::Months::new(12))
        .and_then(|date| date.checked_add_days(Days::new(1)))
        .unwrap_or(year_start);
    vec![
        ("year", year_start, to),
        ("last12", last12, to),
        ("previous", previous_start, previous_end),
    ]
}

fn security_operation_kind_label(kind: &str) -> &'static str {
    match kind {
        "buy" => "Acquisto",
        "sell" => "Vendita",
        "dividend" => "Dividendo",
        "coupon" => "Cedola",
        "split" => "Split",
        "transfer" => "Trasferimento",
        _ => "Provento",
    }
}

fn security_kind_code(kind: SecurityKind) -> &'static str {
    match kind {
        SecurityKind::Stock => "stock",
        SecurityKind::Etf => "etf",
        SecurityKind::Bond => "bond",
        SecurityKind::Fund => "fund",
        SecurityKind::Crypto => "crypto",
        SecurityKind::Other => "other",
    }
}

fn security_kind_from_code(code: &str) -> Result<SecurityKind, ApiError> {
    match code {
        "stock" => Ok(SecurityKind::Stock),
        "etf" => Ok(SecurityKind::Etf),
        "bond" => Ok(SecurityKind::Bond),
        "fund" => Ok(SecurityKind::Fund),
        "crypto" => Ok(SecurityKind::Crypto),
        "other" => Ok(SecurityKind::Other),
        _ => Err(ApiError::Invalid(format!("classe sconosciuta: {code}"))),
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

/// Converte gli errori del quadro fiscale nei codici stabili della superficie.
fn tax_error(error: cifra_invest::AnnualTaxError) -> ApiError {
    match error {
        cifra_invest::AnnualTaxError::Store(inner) => ApiError::Store(inner),
        cifra_invest::AnnualTaxError::Money(inner) => ApiError::Money(inner),
        cifra_invest::AnnualTaxError::Portfolio(inner) => ApiError::Invest(inner),
        cifra_invest::AnnualTaxError::Tax(inner) => ApiError::Invalid(inner.to_string()),
    }
}

/// Converte gli errori dei costi nei codici stabili della superficie.
fn costs_error(error: cifra_invest::CostsError) -> ApiError {
    match error {
        cifra_invest::CostsError::Store(inner) => ApiError::Store(inner),
        cifra_invest::CostsError::Money(inner) => ApiError::Money(inner),
        cifra_invest::CostsError::Portfolio(inner) => ApiError::Invest(inner),
        cifra_invest::CostsError::Tax(inner) => ApiError::Invalid(inner.to_string()),
        cifra_invest::CostsError::InvalidPeriod => ApiError::Invalid("periodo non valido".into()),
    }
}

/// Converte gli errori di plus e minusvalenze nei codici stabili della superficie.
fn sell_simulator_error(error: cifra_invest::SellSimulatorError) -> ApiError {
    match error {
        cifra_invest::SellSimulatorError::Store(inner) => ApiError::Store(inner),
        cifra_invest::SellSimulatorError::Money(inner) => ApiError::Money(inner),
        cifra_invest::SellSimulatorError::Portfolio(inner) => ApiError::Invest(inner),
        cifra_invest::SellSimulatorError::Tax(inner) => ApiError::Invalid(inner.to_string()),
        cifra_invest::SellSimulatorError::Realized(inner) => realized_error(inner),
    }
}

/// Converte gli errori del prospetto nei codici stabili della superficie.
fn declaration_error(error: cifra_invest::DeclarationError) -> ApiError {
    match error {
        cifra_invest::DeclarationError::Annual(inner) => tax_error(inner),
        cifra_invest::DeclarationError::Realized(inner) => realized_error(inner),
    }
}

fn realized_error(error: cifra_invest::RealizedError) -> ApiError {
    match error {
        cifra_invest::RealizedError::Store(inner) => ApiError::Store(inner),
        cifra_invest::RealizedError::Money(inner) => ApiError::Money(inner),
        cifra_invest::RealizedError::Portfolio(inner) => ApiError::Invest(inner),
        cifra_invest::RealizedError::Tax(inner) => ApiError::Invalid(inner.to_string()),
    }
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

fn insight_kind_key(kind: engine::InsightKind) -> &'static str {
    match kind {
        engine::InsightKind::Subscription => "subscription",
        engine::InsightKind::Anomaly => "anomaly",
        engine::InsightKind::Concentration => "concentration",
    }
}

fn insight_dto(insight: &engine::Insight) -> InsightDto {
    InsightDto {
        id: insight.id.clone(),
        kind: insight_kind_key(insight.kind).into(),
        title: insight.title.clone(),
        detail: insight.detail.clone(),
        because: insight.because.clone(),
        amount: MoneyDto::from(&insight.amount),
    }
}

/// Testo di un'annotazione del quadro: le cifre sono già formattate qui, così
/// la pagina non fa aritmetica né concatena importi.
fn overview_note(annotation: &engine::OverviewAnnotation) -> OverviewNoteDto {
    match annotation {
        engine::OverviewAnnotation::TopExpense {
            name,
            amount,
            share,
        } => OverviewNoteDto {
            kind: "top_expense".into(),
            title: "Voce più pesante".into(),
            text: format!(
                "{}: {} ({} delle uscite)",
                name,
                money_text(amount),
                percent(*share)
            ),
        },
        engine::OverviewAnnotation::ExpenseShare {
            expenses,
            income,
            share,
        } => OverviewNoteDto {
            kind: "expense_share".into(),
            title: "Uscite sulle entrate".into(),
            text: format!(
                "{} su {} ({} delle entrate)",
                money_text(expenses),
                money_text(income),
                percent(*share)
            ),
        },
        engine::OverviewAnnotation::NetWorthChange { from, to, change } => OverviewNoteDto {
            kind: "net_worth_change".into(),
            title: "Patrimonio netto".into(),
            text: format!(
                "Da {} a {}: {} nel periodo",
                money_text(from),
                money_text(to),
                signed_money_text(change)
            ),
        },
    }
}

fn money_text(money: &Money) -> String {
    MoneyDto::from(money).text
}

fn signed_money_text(money: &Money) -> String {
    let text = money_text(money);
    if money.minor() > 0 {
        format!("+{text}")
    } else {
        text
    }
}

fn envelope_status_key(status: engine::EnvelopeStatus) -> &'static str {
    match status {
        engine::EnvelopeStatus::Reached => "reached",
        engine::EnvelopeStatus::OnTrack => "on_track",
        engine::EnvelopeStatus::Behind => "behind",
        engine::EnvelopeStatus::Overdue => "overdue",
    }
}

fn envelope_status_label(status: engine::EnvelopeStatus) -> &'static str {
    match status {
        engine::EnvelopeStatus::Reached => "Raggiunto",
        engine::EnvelopeStatus::OnTrack => "In linea",
        engine::EnvelopeStatus::Behind => "In ritardo",
        engine::EnvelopeStatus::Overdue => "Scaduta",
    }
}

/// Importo in unità maggiori, senza separatore delle migliaia: «12000,00».
fn envelope_amount_input(money: &Money) -> String {
    format!("{:.2}", money.to_decimal()).replace('.', ",")
}

fn envelope_dto(item: &engine::Envelope) -> EnvelopeDto {
    EnvelopeDto {
        id: item.id.to_string(),
        name: item.name.clone(),
        target: MoneyDto::from(&item.target),
        allocated: MoneyDto::from(&item.allocated),
        gap: MoneyDto::from(&item.gap),
        monthly: MoneyDto::from(&item.monthly),
        required: MoneyDto::from(&item.required),
        target_input: envelope_amount_input(&item.target),
        allocated_input: envelope_amount_input(&item.allocated),
        monthly_input: envelope_amount_input(&item.monthly),
        target_on: format_date(item.target_on),
        target_on_input: item.target_on.format("%Y-%m-%d").to_string(),
        months_left: item.months_left,
        progress: item.progress.to_f64().unwrap_or(0.0),
        progress_label: percent(item.progress),
        status: envelope_status_key(item.status).into(),
        status_label: envelope_status_label(item.status).into(),
    }
}

fn envelopes_dto(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<EnvelopesDto, ApiError> {
    let report = engine::envelopes_report(&store.goals()?, as_of, base)?;
    Ok(EnvelopesDto {
        as_of: format_date(report.as_of),
        items: report.items.iter().map(envelope_dto).collect(),
        target_total: MoneyDto::from(&report.target_total),
        allocated_total: MoneyDto::from(&report.allocated_total),
        gap_total: MoneyDto::from(&report.gap_total),
        monthly_total: MoneyDto::from(&report.monthly_total),
        required_total: MoneyDto::from(&report.required_total),
        coverage: report.coverage.to_f64().unwrap_or(0.0),
        coverage_label: percent(report.coverage),
        uncovered: report.uncovered,
        missing: report.missing.clone(),
        rule: report.rule.into(),
    })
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

/// Chiave di confronto per i nomi dei beneficiari: minuscole, solo lettere e
/// cifre, così «Energia S.p.A.» e «energia spa» sono lo stesso nome.
fn payee_key(name: &str) -> String {
    name.chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn category_kind_key(kind: CategoryKind) -> &'static str {
    match kind {
        CategoryKind::Income => "income",
        CategoryKind::Expense => "expense",
        CategoryKind::Transfer => "transfer",
        CategoryKind::Other => "other",
    }
}

fn category_kind_label(kind: CategoryKind) -> &'static str {
    match kind {
        CategoryKind::Income => "entrata",
        CategoryKind::Expense => "spesa",
        CategoryKind::Transfer => "trasferimento",
        CategoryKind::Other => "altro",
    }
}

fn rule_kind_label(kind: RuleKind) -> &'static str {
    match kind {
        RuleKind::Contains => "contiene",
        RuleKind::StartsWith => "inizia con",
        RuleKind::Exact => "uguale a",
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
        Cadence::Once => "once",
        Cadence::Weekly => "weekly",
        Cadence::Monthly => "monthly",
        Cadence::Quarterly => "quarterly",
        Cadence::Yearly => "yearly",
    }
}

/// Percentuale italiana con un decimale («18,4%»).
fn comparison_period_dto(period: Period) -> ComparisonPeriodDto {
    ComparisonPeriodDto {
        from: period.start.format("%Y-%m-%d").to_string(),
        to: period.end.format("%Y-%m-%d").to_string(),
        label: capitalize(&period.label_it()),
        days: period.days(),
    }
}

fn comparison_percent_text(value: Option<Decimal>) -> Option<String> {
    value.map(|fraction| {
        let text = percent(fraction);
        if fraction > Decimal::ZERO {
            format!("+{text}")
        } else {
            text
        }
    })
}

fn comparison_dto(report: &engine::PeriodComparison, mode: String) -> ComparisonDto {
    ComparisonDto {
        a: comparison_period_dto(report.a),
        b: comparison_period_dto(report.b),
        mode,
        rows: report
            .rows
            .iter()
            .map(|row| ComparisonRowDto {
                key: row
                    .category_id
                    .clone()
                    .unwrap_or_else(|| format!("account:{}", row.name)),
                name: row.name.clone(),
                a: MoneyDto::from(&row.a),
                b: MoneyDto::from(&row.b),
                delta: MoneyDto::from(&row.delta),
                percent: row.percent.map(|value| value.to_f64().unwrap_or_default()),
                percent_text: comparison_percent_text(row.percent),
                state: row.state.key().into(),
                state_label: match row.state {
                    engine::ComparisonState::Both => "in entrambi".into(),
                    engine::ComparisonState::New => "solo nel secondo".into(),
                    engine::ComparisonState::Gone => "solo nel primo".into(),
                },
            })
            .collect(),
        total_a: MoneyDto::from(&report.total_a),
        total_b: MoneyDto::from(&report.total_b),
        delta: MoneyDto::from(&report.delta),
        percent: report.percent.map(|value| value.to_f64().unwrap_or_default()),
        percent_text: comparison_percent_text(report.percent),
        new_count: report.new_count,
        gone_count: report.gone_count,
        rule: "somme dei movimenti economici (entrate e uscite) per categoria in valuta base; differenza = B − A; percentuale rispetto ad A e assente se A è zero; righe ordinate per differenza assoluta".into(),
    }
}

fn savings_dto(report: &engine::SavingsReport) -> SavingsDto {
    SavingsDto {
        from: report.period.start.format("%Y-%m-%d").to_string(),
        to: report.period.end.format("%Y-%m-%d").to_string(),
        label: capitalize(&report.period.label_it()),
        days: report.period.days(),
        months: report.months,
        income: MoneyDto::from(&report.income),
        expenses: MoneyDto::from(&report.expenses),
        saved: MoneyDto::from(&report.saved),
        rate: report.rate.map(|value| value.to_f64().unwrap_or_default()),
        rate_text: comparison_percent_text(report.rate),
        reserve: MoneyDto::from(&report.reserve),
        monthly_expenses: MoneyDto::from(&report.monthly_expenses),
        emergency_months: report
            .emergency_months
            .map(|value| value.to_f64().unwrap_or_default()),
        emergency_text: report
            .emergency_months
            .map(|value| format!("{:.1}", value).replace('.', ",")),
        trend: report
            .trend
            .iter()
            .map(|point| SavingsPointDto {
                from: point.period.start.format("%Y-%m-%d").to_string(),
                to: point.period.end.format("%Y-%m-%d").to_string(),
                label: capitalize(&point.period.label_it()),
                income: MoneyDto::from(&point.income),
                expenses: MoneyDto::from(&point.expenses),
                saved: MoneyDto::from(&point.saved),
                rate: point.rate.map(|value| value.to_f64().unwrap_or_default()),
                rate_text: comparison_percent_text(point.rate),
            })
            .collect(),
        rule: "tasso di risparmio = (entrate − uscite) / entrate, assente quando le entrate non sono positive; fondo di emergenza = liquidità a fine periodo / uscite medie mensili effettive del periodo, assente senza uscite; tendenza = ultimi periodi dello stesso tipo del periodo scelto, dal più vecchio al riferimento".into(),
    }
}

fn cashflow_dto(forecast: &engine::CashflowForecast) -> CashflowDto {
    CashflowDto {
        as_of: forecast.as_of.format("%Y-%m-%d").to_string(),
        from: forecast.from.format("%Y-%m-%d").to_string(),
        to: forecast.to.format("%Y-%m-%d").to_string(),
        months: forecast.months,
        opening: MoneyDto::from(&forecast.opening),
        threshold: forecast.threshold.as_ref().map(MoneyDto::from),
        months_detail: forecast
            .months_detail
            .iter()
            .map(|month| CashflowMonthDto {
                month: month.month.format("%Y-%m-%d").to_string(),
                label: capitalize(
                    &Period::month(month.month.year(), month.month.month())
                        .map(|period| period.label_it())
                        .unwrap_or_default(),
                ),
                inflow: MoneyDto::from(&month.inflow),
                outflow: MoneyDto::from(&month.outflow),
                net: MoneyDto::from(&month.net),
                balance: MoneyDto::from(&month.balance),
                low: MoneyDto::from(&month.low),
                critical: month.critical,
            })
            .collect(),
        closing: MoneyDto::from(&forecast.closing),
        inflow: MoneyDto::from(&forecast.inflow),
        outflow: MoneyDto::from(&forecast.outflow),
        critical: forecast
            .critical
            .iter()
            .map(|crossing| CashflowCriticalDto {
                month: crossing.month.format("%Y-%m-%d").to_string(),
                label: capitalize(
                    &Period::month(crossing.month.year(), crossing.month.month())
                        .map(|period| period.label_it())
                        .unwrap_or_default(),
                ),
                date: crossing.date.format("%Y-%m-%d").to_string(),
                balance: MoneyDto::from(&crossing.balance),
                causes: crossing
                    .causes
                    .iter()
                    .map(|cause| CashflowCauseDto {
                        name: cause.name.clone(),
                        date: cause.date.format("%Y-%m-%d").to_string(),
                        amount: MoneyDto::from(&cause.amount),
                    })
                    .collect(),
            })
            .collect(),
        entries: forecast.entries,
        missing: forecast.missing.map(str::to_string),
        rule: forecast.rule.to_string(),
    }
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn schedule_cadence(text: &str) -> Result<Cadence, ApiError> {
    match text.trim().to_lowercase().as_str() {
        "once" | "una tantum" => Ok(Cadence::Once),
        "weekly" | "settimanale" => Ok(Cadence::Weekly),
        "monthly" | "mensile" => Ok(Cadence::Monthly),
        "quarterly" | "trimestrale" => Ok(Cadence::Quarterly),
        "yearly" | "annuale" => Ok(Cadence::Yearly),
        other => Err(ApiError::Invalid(format!("cadenza non valida: {other}"))),
    }
}

fn schedule_cadence_label(cadence: Cadence) -> &'static str {
    match cadence {
        Cadence::Once => "una tantum",
        Cadence::Weekly => "settimanale",
        Cadence::Monthly => "mensile",
        Cadence::Quarterly => "trimestrale",
        Cadence::Yearly => "annuale",
    }
}

fn schedule_kind_label(kind: engine::ScheduleKind) -> &'static str {
    match kind {
        engine::ScheduleKind::Installment => "rata",
        engine::ScheduleKind::Subscription => "abbonamento",
        engine::ScheduleKind::Tax => "tributo",
        engine::ScheduleKind::Other => "altro",
    }
}

fn schedule_state_label(state: engine::ScheduleState) -> &'static str {
    match state {
        engine::ScheduleState::Overdue => "scaduta",
        engine::ScheduleState::Due => "imminente",
        engine::ScheduleState::Future => "futura",
    }
}

fn schedule_entry_dto(entry: &engine::ScheduleEntry) -> ScheduleEntryDto {
    ScheduleEntryDto {
        id: entry.id.clone(),
        item_id: entry.item_id.clone(),
        name: entry.name.clone(),
        date: entry.date.format("%Y-%m-%d").to_string(),
        amount: MoneyDto::from(&entry.amount),
        cadence: schedule_cadence_label(entry.cadence).into(),
        cadence_label: schedule_cadence_label(entry.cadence).into(),
        kind: entry.kind.key().into(),
        kind_label: schedule_kind_label(entry.kind).into(),
        state: entry.state.key().into(),
        state_label: schedule_state_label(entry.state).into(),
        category: entry.category.clone(),
        source: entry.source.into(),
    }
}

fn schedule_dto(
    store: &cifra_store::Store,
    from: NaiveDate,
    months: u32,
    base: Currency,
) -> Result<ScheduleDto, ApiError> {
    let report = engine::schedule_overview(store, from, months, base)?;
    let month_label = |date: NaiveDate| {
        Period::month(date.year(), date.month())
            .map(|period| period.label_it())
            .unwrap_or_else(|_| format_date(date))
    };
    Ok(ScheduleDto {
        as_of: report.as_of.format("%Y-%m-%d").to_string(),
        from: report.from.format("%Y-%m-%d").to_string(),
        to: report.to.format("%Y-%m-%d").to_string(),
        months: report.months,
        horizon_days: report.horizon_days,
        entries: report.entries.iter().map(schedule_entry_dto).collect(),
        months_detail: report
            .months_detail
            .iter()
            .map(|month| ScheduleMonthDto {
                month: month.month.format("%Y-%m-%d").to_string(),
                label: capitalize(&month_label(month.month)),
                entries: month.entries.iter().map(schedule_entry_dto).collect(),
                total: MoneyDto::from(&month.total),
            })
            .collect(),
        kind_totals: report
            .kind_totals
            .iter()
            .map(|total| ScheduleKindTotalDto {
                kind: total.kind.key().into(),
                kind_label: schedule_kind_label(total.kind).into(),
                total: MoneyDto::from(&total.total),
                count: total.count,
            })
            .collect(),
        total: MoneyDto::from(&report.total),
        overdue: report.overdue,
        due: report.due,
        future: report.future,
        kind_rule: "tributo se il nome o la categoria parla di IMU/F24/tasse o il tag è «tributo»; rata per rata/mutuo/prestito/finanziamento; abbonamento per abbonamento/netflix/spotify/palestra/canone; altrimenti altro".into(),
        detection_rule: "abbonamento rilevato: stessa controparte, importo entro ±5%, almeno 3 movimenti in almeno 3 mesi; prossimo addebito = ultimo + 1 mese".into(),
    })
}

fn budget_window(text: &str) -> Result<engine::BudgetWindow, ApiError> {
    match text.trim().to_lowercase().as_str() {
        "monthly" | "mensile" => Ok(engine::BudgetWindow::Monthly),
        "annual" | "annuale" => Ok(engine::BudgetWindow::Annual),
        other => Err(ApiError::Invalid(format!(
            "finestra del budget non valida: {other}"
        ))),
    }
}

fn budget_state_label(state: engine::BudgetState) -> &'static str {
    match state {
        engine::BudgetState::Within => "dentro il limite",
        engine::BudgetState::Warning => "vicino al limite",
        engine::BudgetState::Over => "superato",
    }
}

fn budget_dto(
    store: &cifra_store::Store,
    period: Period,
    window: engine::BudgetWindow,
    base: Currency,
) -> Result<BudgetDto, ApiError> {
    let report = engine::budget_report(store, period, window, base)?;
    let months_label = if report.months == 1 {
        "mensile"
    } else {
        "annuale"
    };
    let rows: Vec<BudgetRowDto> = report
        .rows
        .iter()
        .map(|entry| BudgetRowDto {
            category_id: entry.line.category_id.to_string(),
            name: entry.line.name.clone(),
            budget: MoneyDto::from(&entry.line.budget),
            carry: MoneyDto::from(&entry.line.carry),
            available: MoneyDto::from(&entry.line.available),
            spent: MoneyDto::from(&entry.line.spent),
            remaining: MoneyDto::from(&entry.line.remaining),
            usage: percent(entry.line.usage),
            usage_ratio: entry.line.usage.to_f64().unwrap_or(0.0),
            state: entry.state.key().into(),
            state_label: budget_state_label(entry.state).into(),
            months: entry.line.months,
            months_label: months_label.into(),
            carry_over: entry.line.carry_over,
            over: entry.line.over,
        })
        .collect();
    Ok(BudgetDto {
        start: format_date(period.start),
        end: format_date(period.end),
        window: match window {
            engine::BudgetWindow::Monthly => "monthly",
            engine::BudgetWindow::Annual => "annual",
        }
        .into(),
        window_label: months_label.into(),
        months: report.months,
        rows,
        budget_total: MoneyDto::from(&report.budget_total),
        carry_total: MoneyDto::from(&report.carry_total),
        available_total: MoneyDto::from(&report.available_total),
        spent_total: MoneyDto::from(&report.spent_total),
        remaining_total: MoneyDto::from(&report.remaining_total),
        within: report.within,
        warning: report.warning,
        over: report.over,
        alerts: report
            .alerts
            .iter()
            .map(|alert| BudgetAlertDto {
                category_id: alert.category_id.to_string(),
                name: alert.name.clone(),
                state: alert.state.key().into(),
                state_label: budget_state_label(alert.state).into(),
                amount: MoneyDto::from(&alert.amount),
            })
            .collect(),
        warning_at: "80%".into(),
    })
}

pub fn percent(value: Decimal) -> String {
    format!("{:.1}", value * Decimal::from(100)).replace('.', ",") + "%"
}

/// Percentuale a 1 decimale con arrotondamento half-away. Serve dove il
/// campo numerico e la frase che lo cita devono coincidere: `percent()`
/// tronca (`rust_decimal` non arrotonda con `{:.1}`), quindi 30,3918 %
/// diventerebbe «30,3 %» mentre il testo del motore dice «30,4 %».
fn percent_rounded(value: Decimal) -> String {
    let rounded = (value * Decimal::from(100))
        .round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    format!("{rounded:.1}").replace('.', ",") + "%"
}

/// Rendimento con tre decimali: serve a ricostruire a mano l'interesse
/// stimato (`nominale × rendimento × anni`) senza perdere i punti base.
fn percent_precise(value: Decimal) -> String {
    format!("{:.3}", value * Decimal::from(100)).replace('.', ",") + "%"
}

fn money_dto(value: Decimal, currency: Currency) -> Result<MoneyDto, ApiError> {
    Ok(MoneyDto::from(&Money::from_major(
        value,
        currency,
        RoundingPolicy::HalfEven,
    )?))
}

fn map_btp_error(error: market::MarketError) -> ApiError {
    match error {
        market::MarketError::ConsentRequired => {
            ApiError::Conflict("serve il consenso per la scala BTP".into())
        }
        market::MarketError::Network(message) => ApiError::Network(message),
        market::MarketError::RateLimited => {
            ApiError::Network("Borsa Italiana ha limitato le richieste".into())
        }
        other => ApiError::Invalid(other.to_string()),
    }
}

fn map_yahoo_error(error: market::MarketError, symbol: &str) -> ApiError {
    match error {
        market::MarketError::Network(message) => ApiError::Network(format!("{symbol}: {message}")),
        market::MarketError::RateLimited => ApiError::Network(format!("{symbol}: {error}")),
        market::MarketError::UnknownSymbol(_) => {
            ApiError::Invalid(format!("simbolo sconosciuto: {symbol}"))
        }
        other => ApiError::Invalid(format!("{symbol}: {other}")),
    }
}

fn portfolio_period_dto(performance: PeriodPerformance) -> PortfolioPeriodDto {
    PortfolioPeriodDto {
        start: format_date(performance.start),
        end: format_date(performance.end),
        start_value: MoneyDto::from(&performance.start_value),
        end_value: MoneyDto::from(&performance.end_value),
        net_flows: MoneyDto::from(&performance.net_flows),
        income: MoneyDto::from(&performance.income),
        fees: MoneyDto::from(&performance.fees),
        realized_gain: MoneyDto::from(&performance.realized_gain),
        return_rate: performance.return_rate.map(percent),
        gross_return: performance.gross_return.map(percent),
        twr: performance.twr.map(percent),
        twr_annualized: performance.twr_annualized.map(percent),
        mwr: performance.mwr.map(percent),
        mwr_period: performance.mwr_period.map(percent),
        mwr_gross: performance.mwr_gross.map(percent),
        mwr_gross_period: performance.mwr_gross_period.map(percent),
        net_return: performance.net_return.map(percent),
        net_return_period: performance.net_return_period.map(percent),
        average_balance: MoneyDto::from(&performance.average_balance),
        inflation: performance.inflation.map(percent),
        real_return: performance.real_return.map(percent),
        real_return_net: performance.real_return_net.map(percent),
        cost_impact: performance.cost_impact.map(percent),
    }
}

fn yahoo_series_dto(series: market::YahooSeriesResult) -> Result<YahooSeriesDto, ApiError> {
    let bars = series
        .bars
        .iter()
        .map(|bar| YahooBarDto {
            date: bar.on.format("%Y-%m-%d").to_string(),
            open: bar.open.map(decimal_text),
            high: bar.high.map(decimal_text),
            low: bar.low.map(decimal_text),
            close: decimal_text(bar.close),
            adj_close: bar.adj_close.map(decimal_text),
            volume: bar.volume,
        })
        .collect::<Vec<_>>();
    let first = series
        .bars
        .first()
        .ok_or_else(|| ApiError::Invalid("serie Yahoo vuota".into()))?;
    let last = series
        .bars
        .last()
        .ok_or_else(|| ApiError::Invalid("serie Yahoo vuota".into()))?;
    let min = series
        .bars
        .iter()
        .map(|bar| bar.close)
        .min()
        .unwrap_or(first.close);
    let max = series
        .bars
        .iter()
        .map(|bar| bar.close)
        .max()
        .unwrap_or(last.close);
    let change = if first.close == Decimal::ZERO {
        Decimal::ZERO
    } else {
        (last.close - first.close) / first.close
    };
    Ok(YahooSeriesDto {
        symbol: series.symbol,
        currency: series.currency,
        interval: series.interval,
        source: market::YAHOO_SERIES_SOURCE.into(),
        updated_on: series
            .fetched_at
            .get(..10)
            .unwrap_or(&series.fetched_at)
            .to_string(),
        fetched_at: series.fetched_at,
        cache_status: series.cache_status.as_str().into(),
        cache_age_seconds: series.cache_age_seconds,
        warning: series.warning,
        count: bars.len() as u32,
        first_date: first.on.format("%Y-%m-%d").to_string(),
        last_date: last.on.format("%Y-%m-%d").to_string(),
        first_close: decimal_text(first.close),
        last_close: decimal_text(last.close),
        min_close: decimal_text(min),
        max_close: decimal_text(max),
        change_percent: percent(change),
        bars,
    })
}

fn decimal_text(value: Decimal) -> String {
    value.normalize().to_string()
}

/// Tasso già in percentuale, per precompilare un campo di input (5,00).
fn rate_input(value: Decimal) -> String {
    value.round_dp(2).normalize().to_string().replace('.', ",")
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

/// Potenza intera con aritmetica decimale (evita `powf` sui tassi).
fn decimal_pow(base: Decimal, exponent: u32) -> Decimal {
    let mut value = Decimal::ONE;
    for _ in 0..exponent {
        value *= base;
    }
    value
}

fn validate_fire_config(request: &FireMonteCarloRequest) -> Result<(), ApiError> {
    if request.current_age >= request.independence_age
        || request.independence_age >= request.final_age
        || request.final_age > 110
    {
        return Err(ApiError::Invalid(
            "età non valide: servono età corrente < indipendenza < finale (max 110)".into(),
        ));
    }
    if !(2..=50_000).contains(&request.scenarios) {
        return Err(ApiError::Invalid(
            "le simulazioni devono essere comprese fra 2 e 50.000".into(),
        ));
    }
    if request.buffer_years > 10 {
        return Err(ApiError::Invalid(
            "il buffer non può superare 10 anni di spesa".into(),
        ));
    }
    for (label, text) in [
        ("capitale iniziale", &request.initial),
        ("versamento annuo", &request.annual_contribution),
        ("spese annuali", &request.annual_expenses),
        ("pensione mensile", &request.pension_monthly),
        ("quota azionaria", &request.equity_share_percent),
        ("costo di carico", &request.cost_basis_percent),
        ("imposta plusvalenze", &request.capital_gain_tax_percent),
        ("tassa patrimoniale", &request.annual_wealth_tax_percent),
        ("commissione di prelievo", &request.withdrawal_fee_percent),
        ("tassazione pensione", &request.pension_tax_percent),
        ("inflazione", &request.inflation_percent),
        ("rendimento azioni", &request.expected_equity_return_percent),
        ("volatilità azioni", &request.equity_volatility_percent),
        (
            "rendimento obbligazioni",
            &request.expected_bond_return_percent,
        ),
        ("volatilità obbligazioni", &request.bond_volatility_percent),
        ("tasso di prelievo", &request.withdrawal_rate_percent),
    ] {
        if text.chars().count() > MAX_BANK_FIGURE_TEXT {
            return Err(ApiError::Invalid(format!(
                "{label} troppo lungo (massimo {MAX_BANK_FIGURE_TEXT} caratteri)"
            )));
        }
        parse_decimal_text(text, label)?;
    }
    let non_negative = [
        ("capitale iniziale", &request.initial),
        ("versamento annuo", &request.annual_contribution),
        ("pensione mensile", &request.pension_monthly),
    ];
    for (label, text) in non_negative {
        if parse_decimal_text(text, label)? < Decimal::ZERO {
            return Err(ApiError::Invalid(format!(
                "{label} non può essere negativo"
            )));
        }
    }
    if parse_decimal_text(&request.annual_expenses, "spese annuali")? <= Decimal::ZERO {
        return Err(ApiError::Invalid(
            "le spese annuali devono essere positive".into(),
        ));
    }
    let percent_in_range = |text: &str, label: &str, low: Decimal, high: Decimal| {
        let value = parse_decimal_text(text, label)?;
        if value < low || value > high {
            return Err(ApiError::Invalid(format!(
                "{label} deve essere compreso fra {low} e {high}"
            )));
        }
        Ok(())
    };
    for (text, label) in [
        (&request.equity_share_percent, "quota azionaria"),
        (&request.cost_basis_percent, "costo di carico"),
        (&request.capital_gain_tax_percent, "imposta plusvalenze"),
        (&request.annual_wealth_tax_percent, "tassa patrimoniale"),
        (&request.withdrawal_fee_percent, "commissione di prelievo"),
        (&request.pension_tax_percent, "tassazione pensione"),
    ] {
        percent_in_range(text, label, Decimal::ZERO, Decimal::from(100))?;
    }
    percent_in_range(
        &request.equity_volatility_percent,
        "volatilità azioni",
        Decimal::ZERO,
        Decimal::from(200),
    )?;
    percent_in_range(
        &request.bond_volatility_percent,
        "volatilità obbligazioni",
        Decimal::ZERO,
        Decimal::from(200),
    )?;
    percent_in_range(
        &request.inflation_percent,
        "inflazione",
        Decimal::from(-99),
        Decimal::from(100),
    )?;
    percent_in_range(
        &request.withdrawal_rate_percent,
        "tasso di prelievo",
        Decimal::from_str("0.0001").unwrap_or(Decimal::ONE),
        Decimal::from(100),
    )?;
    for (text, label) in [
        (&request.expected_equity_return_percent, "rendimento azioni"),
        (
            &request.expected_bond_return_percent,
            "rendimento obbligazioni",
        ),
    ] {
        percent_in_range(text, label, Decimal::from(-99), Decimal::from(100))?;
    }
    Ok(())
}

fn validate_bond_ladder_config(request: &BondLadderConfigDto) -> Result<(), ApiError> {
    if request.years == 0 || request.years > 50 {
        return Err(ApiError::Invalid(
            "l'orizzonte della scala deve essere fra 1 e 50 anni".into(),
        ));
    }
    let annual = parse_decimal_text(&request.annual_expenses, "spese annuali")?;
    if annual <= Decimal::ZERO {
        return Err(ApiError::Invalid(
            "le spese annuali devono essere positive".into(),
        ));
    }
    let available = parse_decimal_text(&request.available_capital, "capitale disponibile")?;
    if available <= Decimal::ZERO {
        return Err(ApiError::Invalid(
            "il capitale disponibile deve essere positivo".into(),
        ));
    }
    let inflation = parse_decimal_text(&request.inflation_percent, "inflazione")?;
    if inflation <= Decimal::from(-100) {
        return Err(ApiError::Invalid(
            "l'inflazione deve essere maggiore di -100%".into(),
        ));
    }
    let equity = parse_decimal_text(&request.equity_share_percent, "quota azionaria")?;
    if !(Decimal::ZERO..Decimal::from(100)).contains(&equity) {
        return Err(ApiError::Invalid(
            "la quota azionaria deve essere minore di 100: una parte del capitale deve restare alla scala obbligazionaria".into(),
        ));
    }
    Ok(())
}

fn validate_property_config(request: &PropertyConfigDto) -> Result<(), ApiError> {
    if request.projection_years > 100 {
        return Err(ApiError::Invalid(
            "l'orizzonte immobiliare non può superare 100 anni".into(),
        ));
    }
    let revaluation =
        parse_decimal_text(&request.annual_revaluation_percent, "rivalutazione annua")?;
    if revaluation <= Decimal::from(-100) || revaluation > Decimal::from(1000) {
        return Err(ApiError::Invalid(
            "la rivalutazione annua deve essere maggiore di -100% e al massimo 1000%".into(),
        ));
    }
    let inflation = parse_decimal_text(&request.inflation_percent, "inflazione annua")?;
    if inflation <= Decimal::from(-100) || inflation > Decimal::from(1000) {
        return Err(ApiError::Invalid(
            "l'inflazione annua deve essere maggiore di -100% e al massimo 1000%".into(),
        ));
    }
    if request.properties.len() > 100 {
        return Err(ApiError::Invalid(
            "non si possono configurare più di 100 immobili".into(),
        ));
    }
    for property in &request.properties {
        if property.label.trim().is_empty() {
            return Err(ApiError::Invalid("etichetta immobile mancante".into()));
        }
        if property.label.chars().count() > 120 {
            return Err(ApiError::Invalid(
                "etichetta immobile troppo lunga (massimo 120 caratteri)".into(),
            ));
        }
        for (label, text) in [
            ("prezzo di acquisto", &property.purchase_price),
            ("canone annuo", &property.annual_rent),
            ("spese annue", &property.annual_expenses),
            ("mutuo residuo", &property.mortgage_balance),
            ("costo ristrutturazione", &property.renovation_cost),
            (
                "aumento canone annuo",
                &property.renovation_annual_rent_uplift,
            ),
        ] {
            if text.chars().count() > MAX_BANK_FIGURE_TEXT {
                return Err(ApiError::Invalid(format!(
                    "{label} troppo lungo (massimo {MAX_BANK_FIGURE_TEXT} caratteri)"
                )));
            }
            if !text.trim().is_empty() && parse_decimal_text(text, label)? < Decimal::ZERO {
                return Err(ApiError::Invalid(format!(
                    "{label} non può essere negativo"
                )));
            }
        }
        optional_date(&property.purchase_date, "data di acquisto")?;
        if let Some(year) = property.construction_year {
            if !(1800..=2100).contains(&year) {
                return Err(ApiError::Invalid(
                    "anno di costruzione fuori intervallo".into(),
                ));
            }
        }
        if property.renovation_uplift_percent.trim().is_empty() {
            continue;
        }
        let uplift =
            parse_decimal_text(&property.renovation_uplift_percent, "rivalutazione attesa")?;
        if uplift <= Decimal::from(-100) || uplift > Decimal::from(1000) {
            return Err(ApiError::Invalid(
                "la rivalutazione attesa deve essere maggiore di -100% e al massimo 1000%".into(),
            ));
        }
    }
    Ok(())
}

fn parse_decimal_text(text: &str, label: &str) -> Result<Decimal, ApiError> {
    let normalized = text.trim().replace(' ', "").replace(',', ".");
    if normalized.is_empty() {
        return Err(ApiError::Invalid(format!("{label} mancante")));
    }
    Decimal::from_str(&normalized)
        .map_err(|_| ApiError::Invalid(format!("{label} non valido: {text}")))
}

fn parse_money_text(text: &str, label: &str, currency: Currency) -> Result<Money, ApiError> {
    let value = parse_decimal_text(text, label)?;
    if value < Decimal::ZERO {
        return Err(ApiError::Invalid(format!(
            "{label} non può essere negativo"
        )));
    }
    Ok(Money::from_major(
        value,
        currency,
        RoundingPolicy::HalfEven,
    )?)
}

/// Importo scritto a mano nel form delle buste: accetta il punto delle
/// migliaia e la virgola dei centesimi («12.000,00»). L'analisi resta in Rust.
fn parse_envelope_money(text: &str, label: &str, currency: Currency) -> Result<Money, ApiError> {
    let trimmed: String = text
        .chars()
        .filter(|value| !value.is_whitespace())
        .collect();
    if trimmed.is_empty() {
        return Err(ApiError::Invalid(format!("{label} mancante")));
    }
    let normalized = if trimmed.contains(',') {
        trimmed.replace('.', "").replace(',', ".")
    } else if trimmed.matches('.').count() > 1 {
        trimmed.replace('.', "")
    } else {
        trimmed
    };
    parse_money_text(&normalized, label, currency)
}

fn optional_money(text: &str, label: &str, currency: Currency) -> Result<Option<Money>, ApiError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    parse_money_text(text, label, currency).map(Some)
}

fn optional_date(text: &str, label: &str) -> Result<Option<NaiveDate>, ApiError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    parse_date(text)
        .map(Some)
        .map_err(|_| ApiError::Invalid(format!("{label} non valida: {text}")))
}

fn optional_percent(text: &str, label: &str) -> Result<Option<Decimal>, ApiError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let value = parse_decimal_text(text, label)? / Decimal::from(100);
    if value <= Decimal::from(-1) {
        return Err(ApiError::Invalid(format!(
            "{label} deve essere maggiore di -100%"
        )));
    }
    Ok(Some(value))
}

fn optional_money_dto(value: Option<Money>) -> Option<MoneyDto> {
    value.map(|value| MoneyDto::from(&value))
}

fn optional_percent_text(value: Option<Decimal>) -> Option<String> {
    value.map(|value| {
        let rounded = (value * Decimal::from(100))
            .round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
        format!("{}%", rounded.to_string().replace('.', ","))
    })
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
    /// Portafoglio valorizzato alla fine del periodo selezionato, non alla
    /// data odierna: è il dato che l'utente confronta con il foglio annuale.
    pub portfolio: PortfolioDto,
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
    let current_month = first_of_month(as_of)?;
    let previous_month = current_month
        .checked_sub_months(Months::new(1))
        .ok_or_else(|| ApiError::Invalid("data".into()))?;
    let two_months_ago = current_month
        .checked_sub_months(Months::new(2))
        .ok_or_else(|| ApiError::Invalid("data".into()))?;
    let trailing_start = current_month
        .checked_sub_months(Months::new(12))
        .ok_or_else(|| ApiError::Invalid("data".into()))?;
    let mut periods = vec![
        (
            Period::month(current_month.year(), current_month.month())?,
            current_month,
        ),
        (
            Period::month(previous_month.year(), previous_month.month())?,
            previous_month,
        ),
        (
            Period::month(two_months_ago.year(), two_months_ago.month())?,
            two_months_ago,
        ),
    ]
    .into_iter()
    .map(|(period, _)| (period, period.label_it()))
    .collect::<Vec<_>>();
    let trailing = Period::new(trailing_start, as_of)?;
    periods.push((trailing, "Ultimi 12 mesi".to_string()));
    // Rendiconti annuali completi: i tre Excel coprono il 2024, il 2025 e il
    // 2026. Il periodo annuale serve a mostrare dodici mesi e i totali annui
    // senza dipendere dalla finestra mobile degli ultimi dodici mesi.
    let first_year = api
        .store()
        .first_entry_date()?
        .map(|date| date.year())
        .unwrap_or(current_month.year());
    for year in (first_year..=current_month.year()).rev() {
        periods.push((Period::year(year)?, format!("Anno {year}")));
    }
    // I movimenti più vecchi dell'ultimo anno restano modificabili: senza
    // questo periodo il Registro mostrerebbe solo i mesi recenti e lo storico
    // importato da Microsoft Money sarebbe invisibile.
    if let Some(first) = api.store().first_entry_date()? {
        if first < trailing_start {
            if let Some(older_end) = trailing_start.pred_opt() {
                let older = Period::new(first, older_end)?;
                periods.push((older, "Storico precedente".to_string()));
            }
        }
    }
    let mut bundles = Vec::new();
    for (period, label) in periods {
        bundles.push(PeriodBundle {
            label,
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
            portfolio: api.portfolio(period.end)?,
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

    /// Server HTTP usa-e-getta per verificare il provider senza rete reale.
    fn serve_json_once(body: String) -> (String, std::thread::JoinHandle<()>) {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).unwrap();
        });
        (format!("http://{address}/chart"), handle)
    }

    #[test]
    fn mifid_report_has_annual_and_quarterly_values_from_the_rust_engine() {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([71_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli MiFID",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("ETF MiFID", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();
        for (on, value) in [
            ((2025, 12, 31), "100"),
            ((2026, 3, 31), "100"),
            ((2026, 6, 30), "110"),
            ((2026, 9, 30), "110"),
            ((2026, 12, 31), "120"),
        ] {
            store
                .upsert_price(&PricePoint {
                    security_id: security.id,
                    on: NaiveDate::from_ymd_opt(on.0, on.1, on.2).unwrap(),
                    value: Decimal::from_str(value).unwrap(),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        let api = Api::new(store, Currency::EUR);
        let report = api.mifid_report(2026).unwrap();
        assert_eq!(report.year, 2026);
        assert_eq!(report.period.start, "01/01/2026");
        assert_eq!(report.period.end, "31/12/2026");
        assert_eq!(report.period.start_value.minor, 100_000);
        assert_eq!(report.period.end_value.minor, 120_000);
        assert_eq!(report.period.net_flows.minor, 0);
        assert_eq!(report.period.fees.minor, 0);
        assert_eq!(report.period.return_rate.as_deref(), Some("20,0%"));
        assert_eq!(report.period.gross_return.as_deref(), Some("20,0%"));
        assert_eq!(report.period.mwr_gross.as_deref(), Some("20,0%"));
        assert_eq!(report.period.net_return.as_deref(), Some("20,0%"));
        assert_eq!(report.period.mwr_gross_period.as_deref(), Some("20,0%"));
        assert_eq!(report.period.net_return_period.as_deref(), Some("20,0%"));
        assert_eq!(report.period.cost_impact.as_deref(), Some("0,0%"));
        assert_eq!(report.quarters.len(), 4);
        assert_eq!(report.quarters[0].label, "Q1 2026");
        assert_eq!(report.quarters[1].performance.end_value.minor, 110_000);
        assert_eq!(
            report.quarters[1].performance.return_rate.as_deref(),
            Some("10,0%")
        );
        assert_eq!(report.quarters[3].performance.end_value.minor, 120_000);
        assert_eq!(
            report.quarters[3].performance.return_rate.as_deref(),
            Some("9,0%")
        );
    }

    #[test]
    fn mifid_history_returns_every_year_from_the_first_entry() {
        let api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        let history = api.mifid_history(as_of).unwrap();
        assert_eq!(history.last_year, 2026);
        assert!(history.first_year <= history.last_year);
        assert_eq!(history.years.first().map(|row| row.year), Some(2026));
        assert!(history
            .years
            .windows(2)
            .all(|pair| pair[0].year > pair[1].year));
        assert_eq!(
            history.years.len(),
            (2026 - history.first_year + 1) as usize
        );
        let current = api.mifid_report(2026).unwrap();
        let from_history = history.years.iter().find(|row| row.year == 2026).unwrap();
        assert_eq!(
            from_history.period.end_value.minor,
            current.period.end_value.minor
        );
        assert_eq!(from_history.period.mwr_gross, current.period.mwr_gross);
    }

    #[test]
    fn mifid_bank_figures_survive_a_store_reload() {
        let mut api = demo_api();
        let saved = api
            .set_mifid_bank_history(&MifidBankHistoryDto {
                years: vec![MifidBankYearDto {
                    year: 2025,
                    gross: "4,21".into(),
                    net: "4,02".into(),
                    fees: "35,45".into(),
                    average: "13.274,82".into(),
                }],
            })
            .unwrap();
        assert_eq!(saved.years[0].net, "4,02");

        let image = api.store.image().unwrap();
        let mut reopened_store =
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([9_u8; 32])).unwrap();
        reopened_store.load_image(&image).unwrap();
        let reopened = Api::new(reopened_store, Currency::EUR);
        let history = reopened.mifid_bank_history().unwrap();
        assert_eq!(history.years.len(), 1);
        assert_eq!(history.years[0].year, 2025);
        assert_eq!(history.years[0].gross, "4,21");
        assert_eq!(history.years[0].average, "13.274,82");
    }

    fn fire_request_for_test() -> FireMonteCarloRequest {
        FireMonteCarloRequest {
            current_age: 40,
            independence_age: 60,
            final_age: 90,
            initial: "300000".into(),
            annual_contribution: "12000".into(),
            annual_expenses: "24000".into(),
            pension_monthly: "1000".into(),
            pension_age: 67,
            buffer_years: 1,
            equity_share_percent: "70".into(),
            cost_basis_percent: "80".into(),
            capital_gain_tax_percent: "26".into(),
            annual_wealth_tax_percent: "0,2".into(),
            withdrawal_fee_percent: "0,2".into(),
            pension_tax_percent: "0".into(),
            inflation_percent: "2".into(),
            expected_equity_return_percent: "7".into(),
            equity_volatility_percent: "15".into(),
            expected_bond_return_percent: "3".into(),
            bond_volatility_percent: "5".into(),
            withdrawal_rate_percent: "4".into(),
            scenarios: 250,
            seed: 7,
        }
    }

    #[test]
    fn fire_config_survives_a_store_reload_and_rejects_invalid_values() {
        let mut api = demo_api();
        let request = fire_request_for_test();
        assert_eq!(api.set_fire_config(&request).unwrap(), request);
        let image = api.store.image().unwrap();
        let mut reopened_store =
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([19_u8; 32])).unwrap();
        reopened_store.load_image(&image).unwrap();
        let reopened = Api::new(reopened_store, Currency::EUR);
        assert_eq!(reopened.fire_config().unwrap(), Some(request.clone()));

        let mut invalid = request;
        invalid.scenarios = 1;
        assert!(api.set_fire_config(&invalid).is_err());
        let mut invalid = fire_request_for_test();
        invalid.equity_volatility_percent = "250".into();
        assert!(api.set_fire_config(&invalid).is_err());
    }

    #[test]
    fn bond_ladder_config_survives_a_store_reload_and_rejects_invalid_values() {
        let mut api = demo_api();
        let request = BondLadderConfigDto {
            annual_expenses: "24500".into(),
            years: 8,
            available_capital: "180000".into(),
            inflation_percent: "2".into(),
            equity_share_percent: "40".into(),
            consent: true,
        };
        assert_eq!(
            api.set_bond_ladder_config(&request).unwrap(),
            request.clone()
        );
        let image = api.store.image().unwrap();
        let mut reopened_store =
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([29_u8; 32])).unwrap();
        reopened_store.load_image(&image).unwrap();
        let reopened = Api::new(reopened_store, Currency::EUR);
        assert_eq!(
            reopened.bond_ladder_config().unwrap(),
            Some(request.clone())
        );

        let mut invalid = request;
        invalid.years = 0;
        assert!(matches!(
            api.set_bond_ladder_config(&invalid),
            Err(ApiError::Invalid(_))
        ));
    }

    fn property_config_for_test() -> PropertyConfigDto {
        PropertyConfigDto {
            projection_years: 20,
            annual_revaluation_percent: "2,5".into(),
            inflation_percent: "2".into(),
            properties: vec![PropertyConfigHoldingDto {
                label: "Casa di proprietà".into(),
                purchase_price: "250000".into(),
                purchase_date: "01/06/2019".into(),
                annual_rent: "".into(),
                annual_expenses: "".into(),
                mortgage_balance: "120000".into(),
                construction_year: Some(1998),
                renovation_cost: "20000".into(),
                renovation_uplift_percent: "8".into(),
                renovation_annual_rent_uplift: "".into(),
            }],
        }
    }

    #[test]
    fn property_config_survives_a_store_reload_and_rejects_invalid_values() {
        let mut api = demo_api();
        let request = property_config_for_test();
        assert_eq!(api.set_property_config(&request).unwrap(), request);
        let image = api.store.image().unwrap();
        let mut reopened_store =
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([23_u8; 32])).unwrap();
        reopened_store.load_image(&image).unwrap();
        let reopened = Api::new(reopened_store, Currency::EUR);
        assert_eq!(reopened.property_config().unwrap(), Some(request.clone()));

        let mut invalid = request;
        invalid.projection_years = 101;
        assert!(api.set_property_config(&invalid).is_err());
        let mut invalid = property_config_for_test();
        invalid.properties[0].mortgage_balance = "-1".into();
        assert!(api.set_property_config(&invalid).is_err());
        let mut invalid = property_config_for_test();
        invalid.properties[0].purchase_date = "31/02/2020".into();
        assert!(api.set_property_config(&invalid).is_err());
    }

    #[test]
    fn mifid_adequacy_uses_the_real_portfolio_and_explains_the_result() {
        let api = demo_api();
        let request = MifidAdequacyRequest {
            as_of: "05/12/2026".into(),
            net_worth: "190861,53".into(),
            annual_income: "28900".into(),
            annual_expenses: "23960,25".into(),
            liquidity_reserve: "24663,16".into(),
            investment_horizon_years: 8,
            risk_tolerance: 4,
            loss_capacity: "19086,15".into(),
            objective: "growth".into(),
            knowledge_equity: 2,
            knowledge_bonds: 2,
            knowledge_funds: 2,
            knowledge_complex: 1,
        };
        let report = api.mifid_adequacy(&request).unwrap();
        assert_eq!(report.client_score, 4);
        assert_eq!(report.client_category, "Bilanciato");
        assert_eq!(report.portfolio_class, Some(4));
        assert_eq!(report.adequacy, "adequate_with_warnings");
        assert_eq!(report.as_of, "05/12/2026");
        assert_eq!(report.instruments.len(), 2);
        assert!(report
            .instruments
            .iter()
            .all(|instrument| instrument.risk_class.is_some()));
        assert_eq!(report.target_allocation.len(), 3);
        assert!(report
            .target_allocation
            .iter()
            .any(|row| row.label == "Azioni" && row.target_weight == "50,0%"));
        assert_eq!(report.max_theoretical_loss.as_ref().unwrap().minor, 806_220);
        assert_eq!(report.loss_capacity.minor, 1_908_615);
        assert!(report
            .reasons
            .iter()
            .any(|reason| reason.contains("Scostamento principale")));
        assert!(report
            .assumptions
            .iter()
            .any(|assumption| assumption.contains("Direttiva 2014/65/UE")));
    }

    /// Richiesta INV-11 con le risposte del golden DOMAIN §21.
    fn profile_request_golden(as_of: &str) -> ProfileRequest {
        ProfileRequest {
            as_of: as_of.into(),
            questionnaire_version: QUESTIONNAIRE_VERSION,
            net_worth: "190861,53".into(),
            annual_income: "32000".into(),
            annual_expenses: "23960,25".into(),
            liquidity_reserve: "40000".into(),
            answers: [3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2]
                .iter()
                .enumerate()
                .map(|(index, option)| ProfileAnswerDto {
                    question_id: format!("q{:02}", index + 1),
                    option_index: *option,
                })
                .collect(),
        }
    }

    #[test]
    fn profile_on_demo_matches_engine_directly() {
        let api = demo_api();
        let request = profile_request_golden("05/12/2026");
        let dto = api.profile(&request).unwrap();

        assert_eq!(dto.as_of, "05/12/2026");
        assert_eq!(dto.questionnaire_version, QUESTIONNAIRE_VERSION);
        assert_eq!(dto.questions.len(), 12);
        assert_eq!(dto.questions[0].id, "q01");
        assert_eq!(dto.questions[0].options.len(), 4);
        assert_eq!(dto.dimensions.len(), 3);
        let capacity = dto
            .dimensions
            .iter()
            .find(|dimension| dimension.key == "capacita")
            .unwrap();
        assert_eq!(
            (capacity.points, capacity.max_points, capacity.score),
            (11, 12, 7)
        );
        let propensity = dto
            .dimensions
            .iter()
            .find(|dimension| dimension.key == "propensione")
            .unwrap();
        assert_eq!(
            (propensity.points, propensity.max_points, propensity.score),
            (8, 12, 5)
        );
        let knowledge = dto
            .dimensions
            .iter()
            .find(|dimension| dimension.key == "conoscenza")
            .unwrap();
        assert_eq!(
            (knowledge.points, knowledge.max_points, knowledge.score),
            (6, 9, 5)
        );
        assert_eq!(dto.objective_label, "Crescita");
        assert_eq!(dto.objective_cap, 6);
        assert_eq!(dto.knowledge_level, 3);
        assert_eq!(dto.profile_level, 5);
        assert_eq!(dto.profile_label, "Bilanciato");
        assert_eq!(dto.volatility_band, "13,0%–17,0%");
        assert_eq!(dto.loss_capacity.minor, 9_543_076);
        assert_eq!(dto.client_score_raw, "6,4");
        assert_eq!(dto.target_allocation.len(), 3);
        assert!(dto
            .target_allocation
            .iter()
            .any(|row| row.label == "Azioni" && row.target_weight == "65,0%"));
        assert!(dto.rule.contains("autovalutazione"));
        assert!(dto.disclaimer.contains("non valutazione di adeguatezza"));

        // Confronto diretto col motore: stessi input, stessi valori.
        let answers: Vec<QuestionAnswer> = request
            .answers
            .iter()
            .map(|answer| QuestionAnswer::new(answer.question_id.clone(), answer.option_index))
            .collect();
        let scores = score_questionnaire(&answers).unwrap();
        assert_eq!(scores.capacity.score, capacity.score);
        assert_eq!(scores.propensity.score, propensity.score);
        assert_eq!(scores.knowledge.score, knowledge.score);
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        let market = cifra_invest::risk::market_risk(api.store(), as_of, Currency::EUR).unwrap();
        assert_eq!(
            dto.coherence.volatility,
            market.metrics.volatility.map(percent_rounded)
        );
        let allocation =
            invest_allocation::allocation_report(api.store(), as_of, Currency::EUR).unwrap();
        let equity = allocation
            .dimensions
            .iter()
            .find(|dimension| dimension.key == "asset_class")
            .and_then(|dimension| {
                dimension
                    .slices
                    .iter()
                    .find(|slice| slice.label == "Azioni")
                    .map(|slice| slice.weight)
            });
        assert_eq!(dto.coherence.equity_weight, equity.map(percent_rounded));

        // Il DTO non contiene il giudizio di adeguatezza.
        let json = serde_json::to_string(&dto).unwrap();
        assert!(!json.contains("adequacy"));
        assert!(!json.contains("not_adequate"));
        assert!(!json.contains("reasons"));
    }

    /// Portafoglio golden DOMAIN §21: un solo ETF azionario con la serie
    /// prezzi del test di `risk.rs` (11 prezzi, 10 rendimenti mensili).
    fn store_golden_profile() -> Store {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([95_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        store.insert_account(&broker).unwrap();
        let mut etf = Security::new("ETF rischio", SecurityKind::Etf, Currency::EUR);
        etf.asset_class = Some("Azioni".into());
        etf.sector = Some("Diversificato".into());
        etf.issuer = Some("Fondo unico".into());
        store.insert_security(&etf).unwrap();
        store
            .insert_lot(&Lot::new(
                etf.id,
                broker.id,
                Decimal::from(100),
                Decimal::from(100),
                Currency::EUR,
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            ))
            .unwrap();
        for (on, value) in [
            (NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(), 100),
            (NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(), 110),
            (NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(), 99),
            (NaiveDate::from_ymd_opt(2026, 4, 30).unwrap(), 105),
            (NaiveDate::from_ymd_opt(2026, 5, 31).unwrap(), 96),
            (NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(), 108),
            (NaiveDate::from_ymd_opt(2026, 7, 31).unwrap(), 112),
            (NaiveDate::from_ymd_opt(2026, 8, 31).unwrap(), 104),
            (NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(), 118),
            (NaiveDate::from_ymd_opt(2026, 10, 31).unwrap(), 121),
            (NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(), 117),
        ] {
            store
                .upsert_price(&PricePoint {
                    security_id: etf.id,
                    on,
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "manuale".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        store
    }

    #[test]
    fn golden_21_profile_coherence_on_fixed_portfolio() {
        let store = store_golden_profile();
        let api = Api::new(store, Currency::EUR);
        let dto = api.profile(&profile_request_golden("30/11/2026")).unwrap();

        assert_eq!(dto.profile_level, 5);
        assert_eq!(dto.profile_label, "Bilanciato");
        assert_eq!(dto.coherence.volatility, Some("30,4%".into()));
        assert_eq!(dto.coherence.volatility_state, "sopra_fascia");
        assert!(dto.coherence.volatility_text.contains("30,4%"));
        assert!(dto.coherence.volatility_text.contains("13,0–17,0%"));
        assert_eq!(dto.coherence.equity_weight, Some("100,0%".into()));
        assert_eq!(dto.coherence.equity_target, "65,0%");
        assert_eq!(dto.coherence.equity_drift, Some("35,0%".into()));
        assert_eq!(dto.coherence.allocation_state, "molto_sopra");
        assert_eq!(dto.coherence.outcome, "scostamenti");
        assert!(dto.missing.is_empty());
    }

    #[test]
    fn profile_without_history_is_not_calculable() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([96_u8; 32])).unwrap();
        let api = Api::new(store, Currency::EUR);
        let dto = api.profile(&profile_request_golden("30/11/2026")).unwrap();
        assert_eq!(dto.profile_level, 5);
        assert_eq!(dto.coherence.volatility, None);
        assert_eq!(dto.coherence.volatility_state, "non_calcolabile");
        assert_eq!(dto.coherence.equity_weight, None);
        assert_eq!(dto.coherence.allocation_state, "non_calcolabile");
        assert_eq!(dto.coherence.outcome, "non_verificabile");
        assert!(dto
            .missing
            .iter()
            .any(|line| line.contains("Volatilità non calcolabile")));
    }

    #[test]
    fn profile_rejects_invalid_answers_and_version() {
        let api = demo_api();
        let mut request = profile_request_golden("05/12/2026");
        request.answers.pop();
        assert!(api.profile(&request).is_err());

        let mut request = profile_request_golden("05/12/2026");
        request.answers[0].question_id = "q99".into();
        assert!(api.profile(&request).is_err());

        let mut request = profile_request_golden("05/12/2026");
        request.answers[0].option_index = 4;
        assert!(api.profile(&request).is_err());

        let mut request = profile_request_golden("05/12/2026");
        request.questionnaire_version = QUESTIONNAIRE_VERSION + 1;
        assert!(api.profile(&request).is_err());
    }

    #[test]
    fn profile_save_and_history_survive_a_store_reload() {
        let mut api = demo_api();
        let request = profile_request_golden("09/12/2026");
        let dto = api.profile_save(&request).unwrap();
        assert_eq!(dto.profile_level, 5);
        assert_eq!(dto.profile_label, "Bilanciato");

        let history = api
            .profile_history(&ProfileHistoryRequest {
                as_of: "09/12/2026".into(),
            })
            .unwrap();
        assert_eq!(history.responses.len(), 1);
        let latest = history.latest.as_ref().unwrap();
        assert_eq!(latest.profile_level, 5);
        assert_eq!(latest.profile_label, "Bilanciato");
        assert_eq!(latest.completed_on, "09/12/2026");
        assert_eq!(latest.answers.len(), 12);
        assert_eq!(history.next_review_on, Some("09/12/2027".into()));
        assert!(!history.review_due);

        let due = api
            .profile_history(&ProfileHistoryRequest {
                as_of: "09/12/2027".into(),
            })
            .unwrap();
        assert!(due.review_due);

        let image = api.store.image().unwrap();
        let mut reopened_store =
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([97_u8; 32])).unwrap();
        reopened_store.load_image(&image).unwrap();
        let reopened = Api::new(reopened_store, Currency::EUR);
        let reloaded = reopened
            .profile_history(&ProfileHistoryRequest {
                as_of: "09/12/2026".into(),
            })
            .unwrap();
        assert_eq!(reloaded.responses.len(), 1);
        assert_eq!(reloaded.latest.as_ref().unwrap().profile_level, 5);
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
    fn envelopes_match_the_engine_and_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("envelopes.vault");
        let key = cifra_crypto::SecretKey::from_bytes([23_u8; 32]);
        let mut store = Store::create(&path, key.clone()).unwrap();
        seed_demo(&mut store).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let request = EnvelopesRequest {
            as_of: "2026-11-30".into(),
        };
        let baseline = api.envelopes(&request).unwrap();
        let engine_report =
            engine::envelopes_report(&api.store.goals().unwrap(), as_of, Currency::EUR).unwrap();
        assert_eq!(baseline.items.len(), engine_report.items.len());
        assert_eq!(
            baseline.target_total.minor,
            engine_report.target_total.minor()
        );
        assert_eq!(
            baseline.required_total.minor,
            engine_report.required_total.minor()
        );
        for expected in &engine_report.items {
            let item = baseline
                .items
                .iter()
                .find(|item| item.id == expected.id.to_string())
                .expect("busta dal motore");
            assert_eq!(item.required.minor, expected.required.minor());
            assert_eq!(item.gap.minor, expected.gap.minor());
            assert_eq!(item.months_left, expected.months_left);
            assert_eq!(item.status, envelope_status_key(expected.status));
        }
        assert_eq!(baseline.rule, engine::ENVELOPES_RULE);

        let saved = api
            .envelope_save(&EnvelopeSaveRequest {
                id: None,
                name: "Barca".into(),
                target: "12.000,00".into(),
                allocated: "2.000,00".into(),
                monthly: "250,00".into(),
                target_on: "2027-11-30".into(),
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(saved.items.len(), baseline.items.len() + 1);
        let barca = saved
            .items
            .iter()
            .find(|item| item.name == "Barca")
            .unwrap();
        assert_eq!(barca.target.minor, 1200000);
        assert_eq!(barca.gap.minor, 1000000);
        assert_eq!(barca.months_left, 12);
        assert_eq!(barca.required.minor, 83334);
        assert_eq!(barca.status, "behind");
        assert_eq!(barca.status_label, "In ritardo");
        let id = barca.id.clone();

        let edited = api
            .envelope_save(&EnvelopeSaveRequest {
                id: Some(id.clone()),
                name: "Barca a vela".into(),
                target: "12.000,00".into(),
                allocated: "4.000,00".into(),
                monthly: "700,00".into(),
                target_on: "2027-11-30".into(),
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(edited.items.len(), baseline.items.len() + 1);
        let barca = edited.items.iter().find(|item| item.id == id).unwrap();
        assert_eq!(barca.name, "Barca a vela");
        assert!(barca.progress > 0.3 && barca.progress < 0.34);

        api.save().unwrap();
        drop(api);
        let mut reopened = Api::new(Store::open(&path, key).unwrap(), Currency::EUR);
        assert!(reopened
            .envelopes(&request)
            .unwrap()
            .items
            .iter()
            .any(|item| item.id == id));

        let deleted = reopened
            .envelope_delete(&EnvelopeDeleteRequest {
                id: id.clone(),
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(deleted.items.len(), baseline.items.len());
        assert_eq!(
            deleted
                .items
                .iter()
                .map(|item| item.id.clone())
                .collect::<Vec<_>>(),
            baseline
                .items
                .iter()
                .map(|item| item.id.clone())
                .collect::<Vec<_>>()
        );
        assert!(!deleted.items.iter().any(|item| item.id == id));
        assert_eq!(deleted.target_total.minor, baseline.target_total.minor);
    }

    #[test]
    fn envelopes_reject_invalid_input() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([31_u8; 32])).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        let base = EnvelopeSaveRequest {
            id: None,
            name: "Auto".into(),
            target: "9.000,00".into(),
            allocated: "0".into(),
            monthly: "100,00".into(),
            target_on: "2027-06-30".into(),
            as_of: "2026-11-30".into(),
        };
        assert!(api
            .envelope_save(&EnvelopeSaveRequest {
                name: "  ".into(),
                ..base.clone()
            })
            .is_err());
        assert!(api
            .envelope_save(&EnvelopeSaveRequest {
                target: "0".into(),
                ..base.clone()
            })
            .is_err());
        assert!(api
            .envelope_save(&EnvelopeSaveRequest {
                target: "-10,00".into(),
                ..base.clone()
            })
            .is_err());
        assert!(api
            .envelope_save(&EnvelopeSaveRequest {
                target_on: "2027-13-01".into(),
                ..base.clone()
            })
            .is_err());
        assert!(api
            .envelope_save(&EnvelopeSaveRequest {
                id: Some("assente".into()),
                ..base.clone()
            })
            .is_err());
        assert!(api
            .envelope_delete(&EnvelopeDeleteRequest {
                id: "assente".into(),
                as_of: "2026-11-30".into(),
            })
            .is_err());
        assert!(api
            .envelopes(&EnvelopesRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap()
            .items
            .is_empty());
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
    fn overview_annotations_and_year_are_written_by_the_engine() {
        let api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let overview = api.overview(period).unwrap();
        assert!(!overview.empty);

        // Prima annotazione: la voce di spesa più pesante, con importo e peso.
        let top = overview
            .statement
            .expenses
            .iter()
            .max_by_key(|row| row.total.minor)
            .unwrap();
        assert_eq!(overview.annotations[0].kind, "top_expense");
        assert!(overview.annotations[0].text.contains(&top.name));
        assert!(overview.annotations[0].text.contains(&top.total.text));
        assert!(overview.annotations[0].text.ends_with("delle uscite)"));

        // Seconda: il peso delle uscite sulle entrate, con entrambi gli importi.
        assert_eq!(overview.annotations[1].kind, "expense_share");
        assert!(overview.annotations[1]
            .text
            .contains(&overview.statement.total_expenses.text));
        assert!(overview.annotations[1]
            .text
            .contains(&overview.statement.total_income.text));
        assert!(overview.annotations[1].text.contains("% delle entrate)"));

        // Terza solo se il patrimonio si è mosso, e col segno quando sale.
        if let Some(note) = overview.annotations.get(2) {
            assert_eq!(note.kind, "net_worth_change");
            assert!(note.text.contains(&overview.net_worth.net.text));
            assert!(note.text.contains("nel periodo"));
        }

        // Anno di calendario: dal primo gennaio al 31 dicembre del periodo.
        assert_eq!(
            overview.year.start,
            format_date(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap())
        );
        assert_eq!(
            overview.year.end,
            format_date(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())
        );
        assert_eq!(overview.year.end_value.currency, "EUR");
        // Il demo non ha benchmark: lo scostamento è dichiarato assente, non zero.
        assert!(overview.year.benchmark_name.is_none());
        assert!(overview.year.benchmark_return.is_none());
        assert!(overview.year.difference.is_none());
        assert!(overview.year.note.contains("nessun benchmark"));

        // Periodo senza movimenti: nessuna annotazione e stato vuoto dichiarato.
        let quiet = api.overview(Period::month(2019, 1).unwrap()).unwrap();
        assert!(quiet.empty);
        assert!(quiet.annotations.is_empty());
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
                    payee: if index.is_multiple_of(2) {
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
    fn advanced_analyses_are_exposed_by_the_rust_api() {
        let api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let planning = api.planning(as_of).unwrap();
        assert!(planning.monte_carlo.success_probability.ends_with('%'));
        assert!(planning.monte_carlo.p10.minor <= planning.monte_carlo.p50.minor);
        assert!(planning.monte_carlo.p50.minor <= planning.monte_carlo.p90.minor);

        let request = MonteCarloRequest {
            initial: "10000".into(),
            monthly_contribution: "100".into(),
            years: 10,
            expected_return_percent: "5".into(),
            volatility_percent: "15".into(),
            inflation_percent: "2".into(),
            target: "50000".into(),
            scenarios: 200,
            seed: 7,
        };
        let first = api.monte_carlo(&request).unwrap();
        let second = api.monte_carlo(&request).unwrap();
        assert_eq!(first.p50, second.p50);
        assert!(first.success_rate_ci95_low.ends_with('%'));
        assert!(first.success_rate_ci95_high.ends_with('%'));

        let ladder = api
            .bond_ladder(&BondLadderRequest {
                settlement: "30/11/2026".into(),
                positions: vec![BondPositionInputDto {
                    name: "BTP test".into(),
                    isin: None,
                    nominal: "10000".into(),
                    purchase_price_per_100: "98,5".into(),
                    coupon_rate_percent: "3".into(),
                    frequency: 2,
                    ytm_percent: "3,2".into(),
                    maturity: "01/03/2028".into(),
                }],
                shock_bp: Some(100),
            })
            .unwrap();
        assert_eq!(ladder.rows.len(), 1);
        assert_eq!(ladder.diagnostics.rungs.len(), 1);
        assert!(ladder.market_value_total.minor > 0);
        assert!(ladder.dv01.minor > 0);
        assert_eq!(ladder.diagnostics.missing_years, Vec::<i32>::new());

        let period = api
            .portfolio_period(Period::month(2026, 11).unwrap())
            .unwrap();
        assert!(period.average_balance.minor > 0);
        assert!(period.twr.is_some(), "TWR richiesto dal rendiconto MiFID");
        assert!(
            period.gross_return.is_some(),
            "rendimento lordo richiesto dal rendiconto MiFID"
        );
        assert!(period.mwr.is_some(), "MWR richiesto dal rendiconto MiFID");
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
        let disposals_before: Decimal =
            api.store().disposals().unwrap().iter().map(|d| d.qty).sum();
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
            disposals_before + Decimal::from(4),
            "la vendita aggiunge quattro quote agli scarichi già presenti"
        );

        // Lo snapshot dell'operazione comprende lotti e scarichi: undo e redo
        // non lasciano una posizione fantasma.
        assert!(api.undo().unwrap());
        assert_eq!(
            quantity(&api, &etf_id, as_of),
            etf_before + Decimal::from(10)
        );
        assert_eq!(
            api.store()
                .disposals()
                .unwrap()
                .iter()
                .map(|d| d.qty)
                .sum::<Decimal>(),
            disposals_before,
            "annullare la vendita riporta gli scarichi a prima"
        );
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
        let after_second_split_date = NaiveDate::from_ymd_opt(2026, 5, 31).unwrap();
        let destination_after_split = api
            .store()
            .lots(Some(security.id))
            .unwrap()
            .into_iter()
            .find(|lot| lot.account_id == destination.id)
            .unwrap();
        assert_eq!(
            destination_after_split.qty_open_at_with_events(
                after_second_split_date,
                &api.store().disposals().unwrap(),
                &api.store().lot_splits().unwrap(),
                &api.store().lot_transfers().unwrap(),
            ),
            Decimal::from(10),
            "lo split successivo divide anche il lotto trasferito"
        );
        assert_eq!(
            destination_after_split
                .unit_cost_at(after_second_split_date, &api.store().lot_splits().unwrap()),
            Decimal::from(25)
        );

        // Una vendita dopo split e trasferimento usa il costo rettificato del
        // lotto di destinazione, non il costo originale del lotto sorgente.
        let sale_after_events = SecurityOperationInput {
            kind: SecurityOperationKind::Sell,
            date: "2026-06-10".into(),
            security_id: Some(security_id.clone()),
            destination_security_id: None,
            account_id: destination_id.clone(),
            cash_account_id: Some(cash_id.clone()),
            destination_account_id: None,
            quantity: Some("4".into()),
            destination_quantity: None,
            unit_price: Some("40".into()),
            fees_minor: Some(0),
            amount_minor: None,
            category_id: Some(expense_id.clone()),
            method: Some("fifo".into()),
            ratio: None,
            memo: "Vendita dopo gli eventi".into(),
        };
        api.execute_security_operation(&sale_after_events).unwrap();
        let after_sale = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 6, 30).unwrap())
            .unwrap();
        assert_eq!(after_sale.realized_gain.minor, 14_000);
        let position = after_sale
            .positions
            .iter()
            .find(|position| position.security_id == security_id)
            .unwrap();
        assert_eq!(
            Decimal::from_str(&position.quantity).unwrap(),
            Decimal::from(20)
        );
        assert_eq!(
            Decimal::from_str(&position.average_cost).unwrap(),
            Decimal::from(25)
        );
    }

    #[test]
    fn period_performance_excludes_swap_from_external_flows() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([14_u8; 32])).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        let source = Security::new("Titolo origine", SecurityKind::Etf, Currency::EUR);
        let target = Security::new("Titolo destinazione", SecurityKind::Etf, Currency::EUR);
        api.store_mut().insert_security(&source).unwrap();
        api.store_mut().insert_security(&target).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli swap",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Cassa swap",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        );
        api.store_mut().insert_account(&broker).unwrap();
        api.store_mut().insert_account(&cash).unwrap();
        let source_id = source.id.to_string();
        let target_id = target.id.to_string();
        let broker_id = broker.id.to_string();
        let cash_id = cash.id.to_string();

        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Buy,
            date: "2025-12-15".into(),
            security_id: Some(source_id.clone()),
            destination_security_id: None,
            account_id: broker_id.clone(),
            cash_account_id: Some(cash_id.clone()),
            destination_account_id: None,
            quantity: Some("10".into()),
            destination_quantity: None,
            unit_price: Some("100".into()),
            fees_minor: Some(0),
            amount_minor: None,
            category_id: None,
            method: Some("fifo".into()),
            ratio: None,
            memo: "Acquisto prima del periodo".into(),
        })
        .unwrap();
        for (security_id, on) in [
            (source.id, "2025-12-31"),
            (source.id, "2026-01-31"),
            (target.id, "2026-01-31"),
        ] {
            api.store_mut()
                .upsert_price(&cifra_domain::PricePoint {
                    security_id,
                    on: NaiveDate::from_str(on).unwrap(),
                    value: Decimal::from(100),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        api.execute_security_operation(&SecurityOperationInput {
            kind: SecurityOperationKind::Swap,
            date: "2026-01-31".into(),
            security_id: Some(source_id),
            destination_security_id: Some(target_id),
            account_id: broker_id,
            cash_account_id: Some(cash_id),
            destination_account_id: None,
            quantity: Some("5".into()),
            destination_quantity: Some("5".into()),
            unit_price: Some("100".into()),
            fees_minor: Some(1_000),
            amount_minor: None,
            category_id: None,
            method: Some("fifo".into()),
            ratio: None,
            memo: "Permuta".into(),
        })
        .unwrap();

        let period = Period::new(
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
        )
        .unwrap();
        let performance =
            cifra_invest::portfolio::period_performance(api.store(), period, Currency::EUR)
                .unwrap();
        assert_eq!(performance.start_value.minor(), 100_000);
        assert_eq!(performance.end_value.minor(), 100_000);
        assert_eq!(
            performance.net_flows.minor(),
            0,
            "la permuta non è un versamento o un prelievo esterno"
        );
        assert_eq!(performance.fees.minor(), 1_000);
        assert_eq!(performance.realized_gain.minor(), 0);
        assert_eq!(
            performance.return_rate.unwrap(),
            Decimal::from_str("-0.01").unwrap(),
            "la commissione della permuta riduce il rendimento"
        );
        let dto = api.portfolio_period(period).unwrap();
        assert_eq!(dto.net_flows.minor, 0);
        assert_eq!(dto.return_rate.as_deref(), Some("-1,0%"));
    }

    #[test]
    fn partial_transfer_allocates_fees_across_multiple_lots_and_rejects_overflow() {
        let mut api = demo_api();
        let security = Security::new("Titolo multi lotto", SecurityKind::Etf, Currency::EUR);
        api.store_mut().insert_security(&security).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli origine",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Cassa multi lotto",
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
        let operation = |api: &mut Api,
                         date: &str,
                         kind: SecurityOperationKind,
                         quantity: Option<&str>,
                         price: Option<&str>,
                         fees: i64| {
            let input = SecurityOperationInput {
                kind,
                date: date.into(),
                security_id: Some(security_id.clone()),
                destination_security_id: None,
                account_id: broker_id.clone(),
                cash_account_id: Some(cash_id.clone()),
                destination_account_id: (kind == SecurityOperationKind::Transfer)
                    .then(|| destination_id.clone()),
                quantity: quantity.map(str::to_string),
                destination_quantity: None,
                unit_price: price.map(str::to_string),
                fees_minor: Some(fees),
                amount_minor: None,
                category_id: Some(expense_id.clone()),
                method: Some("fifo".into()),
                ratio: None,
                memo: format!("operazione {date}"),
            };
            api.execute_security_operation(&input)
        };

        operation(
            &mut api,
            "2026-01-10",
            SecurityOperationKind::Buy,
            Some("10"),
            Some("100"),
            1_000,
        )
        .unwrap();
        operation(
            &mut api,
            "2026-02-10",
            SecurityOperationKind::Buy,
            Some("10"),
            Some("200"),
            500,
        )
        .unwrap();
        operation(
            &mut api,
            "2026-03-10",
            SecurityOperationKind::Transfer,
            Some("15"),
            None,
            0,
        )
        .unwrap();

        let date = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
        let lots = api.store().lots(Some(security.id)).unwrap();
        let destination_lots = lots
            .iter()
            .filter(|lot| lot.account_id == destination.id)
            .collect::<Vec<_>>();
        assert_eq!(destination_lots.len(), 2);
        assert_eq!(destination_lots[0].qty_open, Decimal::from(10));
        assert_eq!(destination_lots[0].fees.minor(), 1_000);
        assert_eq!(destination_lots[1].qty_open, Decimal::from(5));
        assert_eq!(destination_lots[1].fees.minor(), 250);
        let source_quantity: Decimal = lots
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
        assert_eq!(source_quantity, Decimal::from(5));

        let before = api.store().lots(Some(security.id)).unwrap();
        let error = operation(
            &mut api,
            "2026-04-10",
            SecurityOperationKind::Transfer,
            Some("6"),
            None,
            0,
        )
        .unwrap_err();
        assert!(matches!(error, ApiError::Invalid(_)));
        assert_eq!(
            api.store().lots(Some(security.id)).unwrap().len(),
            before.len(),
            "un trasferimento oltre la disponibilità non lascia lotti parziali"
        );

        operation(
            &mut api,
            "2026-04-10",
            SecurityOperationKind::Transfer,
            None,
            None,
            0,
        )
        .unwrap();
        let final_date = NaiveDate::from_ymd_opt(2026, 4, 30).unwrap();
        let source_after: Decimal = api
            .store()
            .lots(Some(security.id))
            .unwrap()
            .iter()
            .filter(|lot| lot.account_id == broker.id)
            .map(|lot| {
                lot.qty_open_at_with_events(
                    final_date,
                    &api.store().disposals().unwrap(),
                    &api.store().lot_splits().unwrap(),
                    &api.store().lot_transfers().unwrap(),
                )
            })
            .sum();
        assert_eq!(
            source_after,
            Decimal::ZERO,
            "il trasferimento senza quantità è totale"
        );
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
        assert_eq!(bundle.periods.len(), 8);
        assert_eq!(bundle.periods[0].label, "novembre 2026");
        assert_eq!(bundle.periods[3].label, "Ultimi 12 mesi");
        assert_eq!(bundle.periods[4].label, "Anno 2026");
        assert_eq!(bundle.periods[5].label, "Anno 2025");
        assert_eq!(bundle.periods[6].label, "Anno 2024");
        assert_eq!(bundle.periods[7].label, "Storico precedente");
        assert!(bundle.periods[0].overview.statement.total_expenses.minor > 0);
        assert!(bundle.periods[0].report.statement.total_expenses.minor > 0);
        assert_eq!(bundle.periods[0].report.comparison.label, "ottobre 2026");
        assert!(json.len() > 10000);
    }

    #[test]
    fn ledger_selection_sums_the_chosen_rows_in_the_engine() {
        let api = demo_api();
        let period = Period::month(2026, 11).unwrap();
        let rows = api.ledger(period, None, 500).unwrap();
        assert!(
            rows.len() >= 3,
            "il periodo dimostrativo deve avere almeno tre movimenti"
        );
        let chosen: Vec<_> = rows.iter().take(3).cloned().collect();
        let posting_ids: Vec<String> = chosen.iter().map(|row| row.posting_id.clone()).collect();

        let empty = api
            .ledger_selection(&LedgerSelectionRequest {
                posting_ids: Vec::new(),
            })
            .unwrap();
        assert_eq!(empty.count, 0);
        assert!(empty.totals.is_empty());

        let selection = api
            .ledger_selection(&LedgerSelectionRequest {
                posting_ids: posting_ids.clone(),
            })
            .unwrap();
        assert_eq!(selection.count, 3);
        assert_eq!(selection.missing, 0);

        let mut expected: BTreeMap<String, i64> = BTreeMap::new();
        for row in &chosen {
            *expected.entry(row.amount.currency.clone()).or_default() += row.amount.minor;
        }
        let actual: BTreeMap<String, i64> = selection
            .totals
            .iter()
            .map(|total| (total.currency.clone(), total.minor))
            .collect();
        assert_eq!(
            actual, expected,
            "la somma del motore segue le righe scelte"
        );

        // Un identificativo che non appartiene al periodo non viene ignorato
        // in silenzio: il chiamante deve poterlo dire all'utente.
        let mut with_ghost = posting_ids;
        with_ghost.push("posting-inesistente".into());
        let ghost = api
            .ledger_selection(&LedgerSelectionRequest {
                posting_ids: with_ghost,
            })
            .unwrap();
        assert_eq!(ghost.count, 3);
        assert_eq!(ghost.missing, 1);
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
    fn comparison_totals_and_rows_are_consistent() {
        let api = demo_api();
        let report = api
            .compare(&ComparisonRequest {
                from: "01/11/2026".into(),
                to: "30/11/2026".into(),
                mode: "previous".into(),
                from_b: None,
                to_b: None,
            })
            .unwrap();
        assert_eq!(report.a.from, "2026-11-01");
        assert_eq!(report.b.to, "2026-10-31");
        assert_eq!(report.a.days, 30);
        assert_eq!(report.b.days, 31);
        assert_eq!(report.b.label, "Ottobre 2026");
        assert_eq!(
            report.rows.iter().map(|row| row.a.minor).sum::<i64>(),
            report.total_a.minor
        );
        assert_eq!(
            report.rows.iter().map(|row| row.b.minor).sum::<i64>(),
            report.total_b.minor
        );
        assert_eq!(
            report.total_b.minor - report.total_a.minor,
            report.delta.minor
        );
        assert_eq!(
            report.new_count + report.gone_count,
            report.rows.iter().filter(|row| row.state != "both").count() as u32
        );
        let widths = report
            .rows
            .iter()
            .map(|row| row.delta.minor.abs())
            .collect::<Vec<_>>();
        assert!(widths.windows(2).all(|pair| pair[0] >= pair[1]));

        let year = api
            .compare(&ComparisonRequest {
                from: "01/01/2026".into(),
                to: "31/12/2026".into(),
                mode: "year".into(),
                from_b: None,
                to_b: None,
            })
            .unwrap();
        assert_eq!(year.b.from, "2025-01-01");
        assert_eq!(year.b.to, "2025-12-31");

        let custom = api.compare(&ComparisonRequest {
            from: "01/11/2026".into(),
            to: "30/11/2026".into(),
            mode: "custom".into(),
            from_b: None,
            to_b: None,
        });
        assert!(
            custom.is_err(),
            "il periodo personalizzato richiede entrambe le date"
        );
    }

    #[test]
    fn savings_rate_reserve_and_trend_are_consistent() {
        let api = demo_api();
        let report = api
            .savings(&SavingsRequest {
                from: "01/11/2026".into(),
                to: "30/11/2026".into(),
                months: 6,
            })
            .unwrap();
        assert_eq!(report.from, "2026-11-01");
        assert_eq!(report.to, "2026-11-30");
        assert_eq!(report.label, "Novembre 2026");
        assert_eq!(report.days, 30);
        assert_eq!(report.months, 6);
        assert_eq!(report.trend.len(), 6);
        assert_eq!(report.trend.last().unwrap().label, "Novembre 2026");
        assert_eq!(report.trend.last().unwrap().from, "2026-11-01");
        assert_eq!(report.trend.first().unwrap().label, "Giugno 2026");
        assert_eq!(
            report.saved.minor,
            report.income.minor - report.expenses.minor
        );
        if report.income.minor > 0 {
            let rate = report.rate.expect("tasso presente con entrate");
            let expected = report.saved.minor as f64 / report.income.minor as f64;
            assert!((rate - expected).abs() < 1e-9);
            assert!(report.rate_text.is_some());
        } else {
            assert_eq!(report.rate, None);
            assert_eq!(report.rate_text, None);
        }
        if report.monthly_expenses.minor > 0 {
            let months = report.emergency_months.expect("mesi con uscite");
            let expected = report.reserve.minor as f64 / report.monthly_expenses.minor as f64;
            assert!((months - expected).abs() < 1e-9);
            assert!(report.emergency_text.is_some());
        } else {
            assert_eq!(report.emergency_months, None);
            assert_eq!(report.emergency_text, None);
        }
        assert!(report.rule.contains("liquidità"));
        // Il demo ha entrate e uscite: anche riserva e media sono reali.
        assert!(report.income.minor > 0);
        assert!(report.expenses.minor > 0);
        assert!(report.reserve.minor > 0);
        assert!(report.monthly_expenses.minor > 0);

        // Un anno intero: la media mensile è il totale diviso dodici.
        let year = api
            .savings(&SavingsRequest {
                from: "01/01/2025".into(),
                to: "31/12/2025".into(),
                months: 3,
            })
            .unwrap();
        assert_eq!(year.label, "2025");
        assert_eq!(year.trend.len(), 3);
        assert_eq!(year.trend[0].label, "2023");
        assert_eq!(year.monthly_expenses.minor, (year.expenses.minor + 6) / 12);
    }

    #[test]
    fn insights_on_an_empty_store_declare_the_absence() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([8_u8; 32])).unwrap();
        let api = Api::new(store, Currency::EUR);
        let report = api
            .insights(&InsightsRequest {
                from: "01/11/2026".into(),
                to: "30/11/2026".into(),
            })
            .unwrap();
        assert_eq!(report.total, 0);
        assert!(report.items.is_empty());
        assert!(report.kinds.is_empty());
        assert!(report.missing.is_some());
        assert!(report.silenced.is_empty());
        assert_eq!(report.total_amount.minor, 0);
        assert_eq!(report.label, "Novembre 2026");
    }

    #[test]
    fn insights_page_counts_kinds_and_respects_silence() {
        let mut api = demo_api();
        let request = InsightsRequest {
            from: "01/11/2026".into(),
            to: "30/11/2026".into(),
        };
        let report = api.insights(&request).unwrap();
        assert_eq!(report.label, "Novembre 2026");
        assert_eq!(report.total as usize, report.items.len());
        assert!(report.total > 0, "il demo ha osservazioni");
        assert!(report.missing.is_none());
        assert!(report.silenced.is_empty());
        let subs: i64 = report
            .items
            .iter()
            .filter(|item| item.kind == "subscription")
            .map(|item| item.amount.minor)
            .sum();
        let subs_row = report
            .kinds
            .iter()
            .find(|row| row.kind == "subscription")
            .expect("abbonamenti nel demo");
        assert_eq!(subs_row.total.minor, subs);
        assert_eq!(report.subscriptions_monthly.minor, subs);
        assert_eq!(
            subs_row.count as usize,
            report
                .items
                .iter()
                .filter(|item| item.kind == "subscription")
                .count()
        );
        assert_eq!(
            report.total_amount.minor,
            report
                .items
                .iter()
                .map(|item| item.amount.minor)
                .sum::<i64>()
        );
        assert!(report.rule.contains("±5 %"));

        let first = report.items[0].id.clone();
        api.set_insight_silenced(&InsightSilenceRequest {
            id: Some(first.clone()),
            silenced: true,
        })
        .unwrap();
        let after = api.insights(&request).unwrap();
        assert!(after.silenced.contains(&first));
        assert_eq!(after.total, report.total - 1);
        assert!(!after.items.iter().any(|item| item.id == first));
        assert!(after.missing.is_none());

        api.set_insight_silenced(&InsightSilenceRequest {
            id: Some(first),
            silenced: false,
        })
        .unwrap();
        let restored = api.insights(&request).unwrap();
        assert_eq!(restored.total, report.total);
        assert_eq!(restored.subscriptions_monthly, report.subscriptions_monthly);
        assert_eq!(restored.total_amount, report.total_amount);
        assert_eq!(
            restored
                .items
                .iter()
                .map(|item| item.id.clone())
                .collect::<Vec<_>>(),
            report
                .items
                .iter()
                .map(|item| item.id.clone())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn cashflow_forecast_matches_balances_and_savings() {
        let api = demo_api();
        let savings = api
            .savings(&SavingsRequest {
                from: "01/11/2026".into(),
                to: "30/11/2026".into(),
                months: 1,
            })
            .unwrap();
        let forecast = api
            .cashflow(&CashflowRequest {
                from: "01/11/2026".into(),
                to: "30/11/2026".into(),
                months: 12,
            })
            .unwrap();
        assert_eq!(forecast.as_of, "2026-11-30");
        assert_eq!(forecast.from, "2026-12-01");
        assert_eq!(forecast.months, 12);
        assert_eq!(forecast.months_detail.len(), 12);
        assert_eq!(forecast.months_detail[0].label, "Dicembre 2026");
        assert_eq!(forecast.months_detail[11].label, "Novembre 2027");
        // Il saldo di partenza è la stessa liquidità che mostra il risparmio.
        assert_eq!(forecast.opening.minor, savings.reserve.minor);
        assert!(forecast
            .threshold
            .as_ref()
            .is_some_and(|money| money.minor > 0));
        assert!(forecast.entries > 0, "il demo ha scadenze future");
        assert_eq!(forecast.missing, None);
        let mut running = forecast.opening.minor;
        for month in &forecast.months_detail {
            assert_eq!(month.inflow.minor - month.outflow.minor, month.net.minor);
            running += month.net.minor;
            assert_eq!(month.balance.minor, running);
            assert!(month.low.minor <= month.balance.minor);
        }
        assert_eq!(forecast.closing.minor, running);
        assert_eq!(
            forecast.inflow.minor - forecast.outflow.minor + forecast.opening.minor,
            forecast.closing.minor
        );
        for crossing in &forecast.critical {
            assert!(forecast
                .months_detail
                .iter()
                .any(|month| month.month == crossing.month && month.critical));
            assert!(!crossing.causes.is_empty(), "un passaggio ha una causa");
        }
        assert!(forecast.rule.contains("soglia minima"));
    }

    #[test]
    fn cashflow_on_an_empty_store_declares_the_absence() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([7_u8; 32])).unwrap();
        let api = Api::new(store, Currency::EUR);
        let forecast = api
            .cashflow(&CashflowRequest {
                from: "01/01/2027".into(),
                to: "31/01/2027".into(),
                months: 12,
            })
            .unwrap();
        assert_eq!(forecast.entries, 0);
        assert!(
            forecast.missing.is_some(),
            "l'assenza di scadenze va dichiarata"
        );
        assert!(forecast.threshold.is_none());
        assert_eq!(forecast.months_detail.len(), 12);
        assert!(forecast
            .months_detail
            .iter()
            .all(|month| month.balance.minor == 0));
        assert_eq!(forecast.opening.minor, 0);
        assert_eq!(forecast.closing.minor, 0);
        assert!(forecast.critical.is_empty());
    }

    #[test]
    fn schedule_calendar_adds_up_and_survives_a_round_trip() {
        let mut api = demo_api();
        let request = ScheduleRequest {
            from: "2026-11-30".into(),
            months: 6,
        };
        let calendar = api.schedule(&request).unwrap();
        assert_eq!(calendar.months, 6);
        assert_eq!(calendar.months_detail.len(), 6);
        assert!(calendar.horizon_days >= 1);
        assert!(
            !calendar.entries.is_empty(),
            "il demo ha affitto e bolletta"
        );
        assert!(calendar.entries.iter().any(|entry| entry.name == "Affitto"));
        assert!(calendar
            .entries
            .iter()
            .any(|entry| entry.name == "Bolletta luce"));
        assert_eq!(
            calendar
                .entries
                .iter()
                .map(|entry| entry.amount.minor)
                .sum::<i64>(),
            calendar.total.minor
        );
        assert_eq!(
            calendar
                .months_detail
                .iter()
                .map(|month| month.total.minor)
                .sum::<i64>(),
            calendar.total.minor
        );
        for month in &calendar.months_detail {
            assert_eq!(
                month
                    .entries
                    .iter()
                    .map(|entry| entry.amount.minor)
                    .sum::<i64>(),
                month.total.minor
            );
        }
        assert_eq!(
            calendar.overdue + calendar.due + calendar.future,
            calendar.entries.len() as u32
        );
        let entry = calendar.entries[0].clone();
        assert_eq!(entry.cadence, entry.cadence_label);

        // Giro di modifica: una scadenza una tantum aggiunta e poi cancellata.
        let added = api
            .schedule_set(&ScheduleSetRequest {
                name: "Prova una tantum".into(),
                amount: MoneyDto::from(&Money::from_minor(-12345, Currency::EUR)),
                next_on: "2026-12-20".into(),
                cadence: "once".into(),
                account_id: None,
                category_id: None,
                automatic: false,
                from: request.from.clone(),
                months: request.months,
            })
            .unwrap();
        let probe = added
            .entries
            .iter()
            .find(|entry| entry.name == "Prova una tantum")
            .expect("la scadenza aggiunta compare nel calendario");
        assert_eq!(probe.cadence, "una tantum");
        assert_eq!(added.total.minor, calendar.total.minor - 12345);
        let restored = api
            .schedule_delete(&ScheduleDeleteRequest {
                id: probe.item_id.clone(),
                from: request.from.clone(),
                months: request.months,
            })
            .unwrap();
        assert_eq!(restored.entries.len(), calendar.entries.len());
        assert_eq!(restored.total.minor, calendar.total.minor);
        assert!(restored
            .entries
            .iter()
            .all(|entry| entry.name != "Prova una tantum"));
    }

    #[test]
    fn budget_rows_and_alerts_come_from_the_engine() {
        let mut api = demo_api();
        let request = BudgetRequest {
            start: "2026-11-01".into(),
            end: "2026-11-30".into(),
            window: "monthly".into(),
        };
        let report = api.budget(&request).unwrap();
        assert_eq!(report.window, "monthly");
        assert_eq!(report.months, 1);
        assert_eq!(report.warning_at, "80%");
        assert_eq!(
            report.rows.len(),
            4,
            "il demo semina quattro budget mensili"
        );
        assert_eq!(
            report.rows.iter().map(|row| row.budget.minor).sum::<i64>(),
            report.budget_total.minor
        );
        assert_eq!(
            report.rows.iter().map(|row| row.spent.minor).sum::<i64>(),
            report.spent_total.minor
        );
        assert_eq!(
            report
                .rows
                .iter()
                .map(|row| row.remaining.minor)
                .sum::<i64>(),
            report.remaining_total.minor
        );
        assert_eq!(report.within + report.warning + report.over, 4);
        assert_eq!(
            report.alerts.len() as u32,
            report.warning + report.over,
            "un avviso per ogni budget oltre soglia o superato"
        );
        for row in &report.rows {
            let expected = if row.over || row.remaining.minor < 0 {
                "over"
            } else if row.usage_ratio >= 0.8 {
                "warning"
            } else {
                "within"
            };
            assert_eq!(
                row.state, expected,
                "lo stato segue sforamento e soglia dell'80%"
            );
            assert_eq!(
                row.state_label,
                match row.state.as_str() {
                    "over" => "superato",
                    "warning" => "vicino al limite",
                    _ => "dentro il limite",
                }
            );
        }
        let annual = api
            .budget(&BudgetRequest {
                start: "2026-01-01".into(),
                end: "2026-12-31".into(),
                window: "annual".into(),
            })
            .unwrap();
        assert_eq!(annual.months, 12);
        assert!(annual.rows.is_empty(), "il demo non ha budget annuali");
        assert_eq!(annual.budget_total.minor, 0);

        // Giro di modifica: il budget più pesante viene cambiato e ripristinato.
        let row = report.rows[0].clone();
        let changed = api
            .budget_set(&BudgetSetRequest {
                category_id: row.category_id.clone(),
                period_start: "2026-11-01".into(),
                months: 1,
                amount: MoneyDto::from(&Money::from_minor(row.budget.minor + 10000, Currency::EUR)),
                carry_over: row.carry_over,
                start: request.start.clone(),
                end: request.end.clone(),
                window: "monthly".into(),
            })
            .unwrap();
        let updated = changed
            .rows
            .iter()
            .find(|candidate| candidate.category_id == row.category_id)
            .unwrap();
        assert_eq!(updated.budget.minor, row.budget.minor + 10000);
        assert_eq!(changed.spent_total.minor, report.spent_total.minor);
        let restored = api
            .budget_set(&BudgetSetRequest {
                category_id: row.category_id.clone(),
                period_start: "2026-11-01".into(),
                months: 1,
                amount: row.budget.clone(),
                carry_over: row.carry_over,
                start: request.start.clone(),
                end: request.end.clone(),
                window: "monthly".into(),
            })
            .unwrap();
        assert_eq!(restored.rows.len(), report.rows.len());
        assert_eq!(restored.budget_total.minor, report.budget_total.minor);
        assert_eq!(restored.remaining_total.minor, report.remaining_total.minor);
    }

    #[test]
    fn expenses_breakdown_adds_up_and_fixed_follows_the_engine_rule() {
        let api = demo_api();
        let request = ExpensesRequest {
            end: "2026-11-30".into(),
            months: 12,
        };
        let expenses = api.expenses(&request).unwrap();
        assert_eq!(expenses.months, 12);
        assert!(expenses.total.minor > 0, "il demo ha spese nel periodo");
        assert!(!expenses.categories.is_empty());
        assert_eq!(
            expenses
                .categories
                .iter()
                .map(|category| category.total.minor)
                .sum::<i64>(),
            expenses.total.minor,
            "le categorie sommate sono il totale"
        );
        assert_eq!(
            expenses.essential_total.minor + expenses.discretionary_total.minor,
            expenses.total.minor
        );
        assert_eq!(
            expenses.fixed_total.minor + expenses.variable_total.minor,
            expenses.total.minor
        );
        assert!(expenses.fixed_total.minor > 0, "il demo ha spese fisse");
        for category in &expenses.categories {
            assert!(category.entries > 0);
            assert!(category.active_months >= 1 && category.active_months <= expenses.months);
            assert_eq!(
                category.fixed,
                category.active_months == expenses.months,
                "fissa = spende in ogni mese"
            );
            assert_eq!(
                category.behavior_label,
                if category.fixed { "fissa" } else { "variabile" }
            );
        }
        let totals: Vec<i64> = expenses
            .categories
            .iter()
            .map(|category| category.total.minor)
            .collect();
        assert!(
            totals.windows(2).all(|pair| pair[0] >= pair[1]),
            "categorie dalla più pesante"
        );
        assert!(!expenses.payees.is_empty());
        let payee_totals: Vec<i64> = expenses
            .payees
            .iter()
            .map(|payee| payee.total.minor)
            .collect();
        assert!(payee_totals.windows(2).all(|pair| pair[0] >= pair[1]));
        assert!(payee_totals.iter().all(|minor| *minor > 0));
    }

    #[test]
    fn income_sources_and_seasonality_are_computed_by_the_engine() {
        let api = demo_api();
        let request = IncomeOverviewRequest {
            end: "2026-11-30".into(),
            months: 12,
        };
        let overview = api.income_overview(&request).unwrap();
        assert_eq!(overview.months.len(), 12);
        assert_eq!(overview.month_labels.len(), 12);
        assert_eq!(overview.months_detail.len(), 12);
        assert!(overview.total.minor > 0);
        assert!(!overview.sources.is_empty());
        assert_eq!(
            overview
                .sources
                .iter()
                .map(|source| source.total.minor)
                .sum::<i64>(),
            overview.total.minor,
            "le fonti sommate sono il totale, senza doppioni"
        );
        let source = &overview.sources[0];
        assert_eq!(source.months, 12);
        assert_eq!(source.monthly.len(), 12);
        assert_eq!(
            source.monthly.iter().map(|value| value.minor).sum::<i64>(),
            source.total.minor
        );
        assert_eq!(source.average.minor, source.total.minor / 12);
        assert!(source.active_months > 0 && source.active_months <= 12);
        assert_eq!(
            source.recurrence_label,
            if source.active_months == 12 {
                "ricorrente"
            } else if u64::from(source.active_months) * 2 >= 12 {
                "irregolare"
            } else {
                "occasionale"
            }
        );
        let best = overview.best_month.as_ref().unwrap();
        let worst = overview.worst_month.as_ref().unwrap();
        assert!(best.total.minor >= worst.total.minor);
        assert_eq!(
            overview
                .months_detail
                .iter()
                .map(|month| month.total.minor)
                .sum::<i64>(),
            overview.total.minor
        );
        assert!(!overview.gross_net_available, "il file non ha lordo/netto");

        // Finestra più corta: la serie si accorcia davvero, non ricalcolata in UI.
        let short = api
            .income_overview(&IncomeOverviewRequest {
                end: "2026-11-30".into(),
                months: 3,
            })
            .unwrap();
        assert_eq!(short.months.len(), 3);
        assert!(short
            .sources
            .iter()
            .all(|source| source.monthly.len() == 3 && source.months == 3));
    }

    #[test]
    fn flows_compare_and_drill_down_match_the_sankey() {
        let api = demo_api();
        let request = FlowsRequest {
            start: "2025-01-01".into(),
            end: "2026-12-31".into(),
        };
        let flows = api.flows(&request).unwrap();
        assert!(!flows.sankey.nodes.is_empty());
        assert!(flows.sankey.total_income.minor > 0);
        assert!(flows.sankey.total_expenses.minor > 0);
        assert_eq!(flows.comparison.len(), flows.sankey.nodes.len());
        for row in &flows.comparison {
            let node = flows
                .sankey
                .nodes
                .iter()
                .find(|node| node.id == row.id)
                .expect("nodo del Sankey");
            assert_eq!(row.current.minor, node.amount.minor);
            assert_eq!(
                row.delta.minor,
                row.current.minor - row.previous.minor,
                "la variazione è calcolata dal motore, non dalla UI"
            );
        }
        let previous_start = parse_date(&flows.previous_start).unwrap();
        let previous_end = parse_date(&flows.previous_end).unwrap();
        assert_eq!(
            previous_end,
            parse_date(&request.start).unwrap() - chrono::Duration::days(1),
            "il periodo precedente finisce il giorno prima"
        );
        assert_eq!(
            (previous_end - previous_start).num_days(),
            (parse_date(&request.end).unwrap() - parse_date(&request.start).unwrap()).num_days(),
            "e dura quanto quello corrente"
        );

        // Drill-down: la somma dei movimenti è il nodo, al centesimo.
        let expense = flows
            .sankey
            .nodes
            .iter()
            .find(|node| node.kind == "category" && node.amount.minor > 0)
            .expect("categoria di spesa");
        let drill = api
            .flow_entries(&FlowEntriesRequest {
                start: request.start.clone(),
                end: request.end.clone(),
                node_id: expense.id.clone(),
            })
            .unwrap();
        assert!(
            !drill.entries.is_empty(),
            "nodo {} senza movimenti (totale {})",
            expense.id,
            expense.amount.minor
        );
        assert_eq!(drill.total.minor, expense.amount.minor);
        let sum: i64 = drill.entries.iter().map(|entry| entry.amount.minor).sum();
        assert_eq!(sum, expense.amount.minor);
        assert!(drill
            .entries
            .iter()
            .all(|entry| entry.amount.minor >= 0 && !entry.description.is_empty()));

        let income = flows
            .sankey
            .nodes
            .iter()
            .find(|node| node.kind == "income_source" && node.amount.minor > 0)
            .expect("fonte di entrata");
        let drill = api
            .flow_entries(&FlowEntriesRequest {
                start: request.start.clone(),
                end: request.end.clone(),
                node_id: income.id.clone(),
            })
            .unwrap();
        assert_eq!(drill.total.minor, income.amount.minor);
        assert_eq!(
            drill
                .entries
                .iter()
                .map(|entry| entry.amount.minor)
                .sum::<i64>(),
            income.amount.minor
        );
        assert!(api
            .flow_entries(&FlowEntriesRequest {
                start: request.start.clone(),
                end: request.end.clone(),
                node_id: "nodo:inesistente".into(),
            })
            .is_err());
    }

    #[test]
    fn categories_tree_tags_and_hints_are_computed_by_the_engine() {
        let mut api = demo_api();
        let request = CategoriesRequest {
            start: "2000-01-01".into(),
            end: "2100-12-31".into(),
        };
        let before = api.categories_overview(&request).unwrap();
        assert!(before.rows.len() >= 5, "il demo porta un albero");
        let casa = before
            .rows
            .iter()
            .find(|row| row.name == "Casa")
            .expect("categoria del demo")
            .clone();
        assert!(casa.entries > 0);
        assert!(
            casa.total.minor < 0,
            "la spesa è negativa nel segno del movimento"
        );
        assert_eq!(casa.kind, "expense");
        assert_eq!(casa.kind_label, "spesa");
        assert!(casa.tags.is_empty());
        assert!(before.tags.is_empty());
        assert!(!before.hints.is_empty(), "il motore elenca le inutilizzate");
        assert!(before.hints.iter().any(|hint| hint.kind == "unused"));

        // Essenziale/discrezionale: si cambia e si rimette com'era.
        let flipped = api
            .category_essential(&CategoryEssentialRequest {
                category_id: casa.id.clone(),
                essential: !casa.essential,
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap();
        let row = flipped.rows.iter().find(|row| row.name == "Casa").unwrap();
        assert_eq!(row.essential, !casa.essential);
        let restored = api
            .category_essential(&CategoryEssentialRequest {
                category_id: casa.id.clone(),
                essential: casa.essential,
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap();
        assert_eq!(
            restored
                .rows
                .iter()
                .find(|row| row.name == "Casa")
                .unwrap()
                .essential,
            casa.essential
        );

        // Tag: si crea per nome (maiuscole indifferenti) e si toglie.
        let tagged = api
            .category_tag(&CategoryTagRequest {
                category_id: casa.id.clone(),
                tag_name: "Deducibile".into(),
                assigned: true,
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap();
        let row = tagged.rows.iter().find(|row| row.name == "Casa").unwrap();
        assert_eq!(row.tags.len(), 1);
        assert_eq!(row.tags[0].name, "Deducibile");
        assert_eq!(row.total.minor, casa.total.minor);
        assert_eq!(tagged.tags.len(), 1);
        assert_eq!(tagged.tags[0].categories, 1);
        assert_eq!(tagged.tags[0].entries, casa.entries);
        assert_eq!(tagged.tags[0].total.minor, casa.total.minor);
        let again = api
            .category_tag(&CategoryTagRequest {
                category_id: casa.id.clone(),
                tag_name: "deducibile".into(),
                assigned: true,
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap();
        assert_eq!(again.tags.len(), 1, "il nome è la chiave del tag");
        let cleared = api
            .category_tag(&CategoryTagRequest {
                category_id: casa.id.clone(),
                tag_name: "deducibile".into(),
                assigned: false,
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap();
        assert!(cleared
            .rows
            .iter()
            .find(|row| row.name == "Casa")
            .unwrap()
            .tags
            .is_empty());
        assert!(
            cleared.tags.is_empty(),
            "un tag senza categorie non resta nell'archivio"
        );
        assert!(cleared.hints.iter().all(|hint| hint.kind != "tag_unused"));

        // Nomi normalizzati uguali: il motore li segnala senza unirli.
        let kind = cifra_domain::CategoryKind::Expense;
        api.store_mut()
            .insert_category(&Category::new(kind, "  casa  "))
            .unwrap();
        let with_duplicate = api.categories_overview(&request).unwrap();
        assert!(with_duplicate
            .hints
            .iter()
            .any(|hint| hint.kind == "duplicate" && hint.label.contains("casa")));
        assert_eq!(with_duplicate.rows.len(), before.rows.len() + 1);
    }

    #[test]
    fn payees_totals_and_merge_are_computed_by_the_engine() {
        let mut api = demo_api();
        let request = PayeesRequest {
            start: "2000-01-01".into(),
            end: "2100-12-31".into(),
        };
        let before = api.payees(&request).unwrap();
        assert!(before.rows.len() >= 5, "il demo porta un'anagrafica");
        let esselunga = before
            .rows
            .iter()
            .find(|row| row.name == "Esselunga")
            .expect("beneficiario del demo");
        assert!(esselunga.entries > 0);
        assert!(
            esselunga.spent.minor > 0,
            "le spese sono un totale positivo"
        );
        assert_eq!(esselunga.received.minor, 0);

        // Un secondo beneficiario con lo stesso nome «sporco»: lo crea il test
        // e ci mette una scrittura reale, come farebbe un import.
        let accounts = api.store().accounts().unwrap();
        let checking = accounts
            .iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap()
            .id;
        let expenses = accounts
            .iter()
            .find(|account| account.name == "Spese")
            .unwrap()
            .id;
        let duplicate = api.store_mut().ensure_payee("Esselunga.").unwrap();
        let mut entry = JournalEntry::transfer(
            NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            expenses,
            checking,
            Money::from_minor(1_234, Currency::EUR),
            "Spesa settimanale".to_string(),
        )
        .unwrap();
        entry.payee_id = Some(duplicate);
        api.store_mut().insert_entry(&entry).unwrap();

        let with_duplicate = api.payees(&request).unwrap();
        assert!(with_duplicate
            .rows
            .iter()
            .any(|row| row.name == "Esselunga."));
        let candidate = with_duplicate
            .duplicates
            .iter()
            .find(|item| item.merge_name == "Esselunga.")
            .expect("il motore suggerisce l'unione");
        assert_eq!(candidate.keep_id, esselunga.id);
        assert_eq!(candidate.reason, "nome normalizzato uguale: «esselunga»");
        assert_eq!(candidate.entries, 1);

        let merged = api
            .payee_merge(&PayeeMergeRequest {
                keep_id: esselunga.id.clone(),
                merge_id: candidate.merge_id.clone(),
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap();
        assert_eq!(merged.moved, 1);
        assert!(merged
            .payees
            .rows
            .iter()
            .all(|row| row.name != "Esselunga."));
        let after = merged
            .payees
            .rows
            .iter()
            .find(|row| row.name == "Esselunga")
            .unwrap();
        assert_eq!(after.entries, esselunga.entries + 1);
        assert_eq!(after.spent.minor, esselunga.spent.minor + 1_234);
        assert!(merged.payees.duplicates.is_empty());

        // Un beneficiario non si unisce a se stesso.
        let error = api
            .payee_merge(&PayeeMergeRequest {
                keep_id: esselunga.id.clone(),
                merge_id: esselunga.id.clone(),
                start: request.start.clone(),
                end: request.end.clone(),
            })
            .unwrap_err();
        assert!(matches!(error, ApiError::Invalid(_)));
    }

    #[test]
    fn rule_tests_explain_the_real_movements_and_follow_priority() {
        let mut api = demo_api();
        let rules = api.rules().unwrap();
        assert!(!rules.is_empty(), "il demo porta regole di esempio");
        let request = RuleTestsRequest {
            start: "2000-01-01".into(),
            end: "2100-12-31".into(),
            limit: 40,
        };
        let tests = api.rule_tests(&request).unwrap();
        assert!(tests.tested > 0, "l'archivio demo ha movimenti reali");
        // Le regole seminate devono vincere su qualche movimento vero, con il
        // segno delle uscite (negative) e non con quello della contropartita.
        assert!(
            tests.matched > 0,
            "almeno una regola spiega un movimento reale"
        );
        assert_eq!(tests.tested, tests.matched + tests.unmatched);
        assert_eq!(
            tests.hits.iter().map(|hit| hit.count).sum::<u32>(),
            tests.matched
        );
        assert_eq!(tests.hits.len(), rules.len());
        assert!(tests.rows.len() as u32 <= request.limit);
        for row in &tests.rows {
            // La spiegazione e la categoria proposta viaggiano insieme.
            assert_eq!(row.explanation.is_some(), row.suggested_category.is_some());
            if row.explanation.is_some() {
                assert!(row.matched_rule_id.is_some());
                assert!(row.matched_priority.is_some());
            }
        }
        // Spegnendo tutte le regole il motore non propone più nulla, ma i
        // movimenti restano tutti in prova.
        for rule in &rules {
            api.save_rule(&RuleInputDto {
                id: Some(rule.id.clone()),
                priority: rule.priority,
                kind: rule.kind.clone(),
                pattern: rule.pattern.clone(),
                category_id: rule.category_id.clone(),
                min_minor: rule.min_minor,
                max_minor: rule.max_minor,
                enabled: false,
            })
            .unwrap();
        }
        let off = api.rule_tests(&request).unwrap();
        assert_eq!(off.tested, tests.tested);
        assert_eq!(off.matched, 0);
        assert!(off.hits.iter().all(|hit| hit.count == 0));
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

    #[test]
    fn yahoo_history_is_cached_and_used_by_portfolio_valuation() {
        let body = r#"{"chart":{"result":[{"timestamp":[1767312000],"indicators":{"quote":[{"close":[1.10]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let mut api = demo_api();
        let usd = Security::new("Titolo USA", SecurityKind::Stock, Currency::USD);
        api.store_mut().insert_security(&usd).unwrap();
        let broker = api
            .store()
            .accounts_of_kind(AccountKind::SecurityHolding)
            .unwrap()[0]
            .id;
        let acquired_on = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        api.store_mut()
            .insert_lot(&Lot::new(
                usd.id,
                broker,
                Decimal::from(10),
                Decimal::from(100),
                Currency::USD,
                acquired_on,
            ))
            .unwrap();
        api.store_mut()
            .upsert_price(&cifra_domain::PricePoint {
                security_id: usd.id,
                on: acquired_on,
                value: Decimal::from(110),
                currency: Currency::USD,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();

        let result = api
            .fetch_yahoo_rates_from(true, "2026-01-01", "2026-01-31", &url)
            .unwrap();
        server.join().unwrap();
        assert_eq!(result.source, "Yahoo Finance");
        assert_eq!(result.count, 1);
        assert!(api
            .currency_state()
            .unwrap()
            .rates
            .iter()
            .any(|rate| rate.source == "Yahoo Finance"
                && rate.base == "EUR"
                && rate.quote == "USD"
                && rate.rate.parse::<Decimal>().unwrap() == Decimal::new(11, 1)));

        let portfolio = api.portfolio(acquired_on).unwrap();
        let position = portfolio
            .positions
            .iter()
            .find(|position| position.name == "Titolo USA")
            .unwrap();
        assert_eq!(position.market_value.currency, "EUR");
        assert_eq!(position.market_value.minor, 100_000);
    }

    #[test]
    fn yahoo_series_returns_cached_bars_without_a_second_network_call() {
        let body = r#"{"chart":{"result":[{"meta":{"currency":"USD","symbol":"SPY"},"timestamp":[1767312000,1767398400],"indicators":{"quote":[{"open":[100.1,101.2],"high":[101,102.5],"low":[99.8,100.9],"close":[100.5,102],"volume":[1000,2000]}],"adjclose":[{"adjclose":[100.4,101.9]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let dir = tempfile::tempdir().unwrap();
        let mut api = demo_api();
        api.set_yahoo_cache_dir(dir.path().join("yahoo-cache"));
        let request = YahooSeriesRequest {
            consent: true,
            symbol: "SPY".into(),
            range: "1mo".into(),
            interval: "1d".into(),
            ttl_seconds: Some(60),
        };
        let first = api.yahoo_series_from(&request, &url).unwrap();
        server.join().unwrap();
        assert_eq!(first.source, "Yahoo Finance");
        assert_eq!(first.count, 2);
        assert_eq!(first.first_date, "2026-01-02");
        assert_eq!(first.last_date, "2026-01-03");
        assert_eq!(first.first_close, "100.5");
        assert_eq!(first.last_close, "102");
        assert_eq!(first.change_percent, "1,4%");
        assert_eq!(first.bars[0].volume, Some(1000));
        assert_eq!(first.bars[0].adj_close.as_deref(), Some("100.4"));
        assert_eq!(first.cache_status, "miss");
        assert!(first.warning.is_none());

        let second = api
            .yahoo_series_from(&request, "http://127.0.0.1:1/chart")
            .unwrap();
        assert_eq!(second.cache_status, "hit");
        // L'età è un tempo reale: tra scrittura e lettura possono passare uno o
        // più secondi sotto carico. Il punto del test è che la seconda richiesta
        // usi la cache (URL irraggiungibile) e restituisca le stesse barre.
        assert!(
            matches!(second.cache_age_seconds, Some(age) if age <= 5),
            "cache_age inatteso: {:?}",
            second.cache_age_seconds
        );
        assert_eq!(first.bars, second.bars);
        assert!(dir
            .path()
            .join("yahoo-cache")
            .read_dir()
            .unwrap()
            .next()
            .is_some());
    }

    #[test]
    fn yahoo_benchmark_is_imported_with_symbol_currency_and_source() {
        let body = r#"{"chart":{"result":[{"meta":{"currency":"USD","symbol":"SPY"},"timestamp":[1767312000,1767398400],"indicators":{"quote":[{"close":[100.5,102]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let mut api = demo_api();
        let imported = api
            .import_yahoo_benchmark_from(
                &BenchmarkYahooRequest {
                    consent: true,
                    symbol: "SPY".into(),
                },
                &url,
            )
            .unwrap();
        server.join().unwrap();

        assert_eq!(imported.name, "SPY");
        assert_eq!(imported.currency, "USD");
        assert_eq!(imported.points, 2);
        assert_eq!(imported.first_date.as_deref(), Some("02/01/2026"));
        assert_eq!(imported.last_date.as_deref(), Some("03/01/2026"));
        let points = api
            .store()
            .benchmark_points(uuid::Uuid::parse_str(&imported.id).unwrap())
            .unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].source, "Yahoo Finance");
        assert_eq!(points[0].value, "100.5".parse::<Decimal>().unwrap());

        let no_consent = api
            .import_yahoo_benchmark_from(
                &BenchmarkYahooRequest {
                    consent: false,
                    symbol: "SPY".into(),
                },
                "http://127.0.0.1:1/chart",
            )
            .unwrap_err();
        assert!(matches!(no_consent, ApiError::Conflict(_)));
    }

    #[test]
    fn yahoo_price_history_is_imported_and_used_without_overwriting_manual_prices() {
        let body = r#"{"chart":{"result":[{"meta":{"currency":"EUR","symbol":"YHOO"},"timestamp":[1767312000,1767398400,1767571200],"indicators":{"quote":[{"close":[110.5,120,130]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let dir = tempfile::tempdir().unwrap();
        let mut api = demo_api();
        api.set_yahoo_cache_dir(dir.path().join("yahoo-cache"));
        let mut security = Security::new("ETF Yahoo", SecurityKind::Etf, Currency::EUR);
        security.ticker = Some("YHOO".into());
        api.store_mut().insert_security(&security).unwrap();
        let broker = api
            .store()
            .accounts_of_kind(AccountKind::SecurityHolding)
            .unwrap()[0]
            .id;
        let first_day = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let third_day = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        api.store_mut()
            .insert_lot(&Lot::new(
                security.id,
                broker,
                Decimal::from(10),
                Decimal::from(100),
                Currency::EUR,
                first_day,
            ))
            .unwrap();
        // Un prezzo manuale alla stessa data deve restare separato e prevalere.
        api.store_mut()
            .upsert_price(&PricePoint {
                security_id: security.id,
                on: third_day,
                value: Decimal::from(999),
                currency: Currency::EUR,
                source: "Manuale".into(),
                fetched_at: None,
            })
            .unwrap();
        let request = YahooPriceImportRequest {
            consent: true,
            security_id: security.id.to_string(),
            from: "2026-01-01".into(),
            to: "2026-01-31".into(),
        };
        let result = api.import_yahoo_prices_from(&request, &url).unwrap();
        server.join().unwrap();
        assert_eq!(result.imported, 3);
        assert_eq!(result.source, "Yahoo Finance");
        assert_eq!(result.symbol, "YHOO");
        assert_eq!(result.currency, "EUR");
        assert_eq!(result.from, "2026-01-01");
        assert_eq!(result.to, "2026-01-31");
        assert_eq!(result.cache_status, "miss");
        assert_eq!(
            api.store()
                .price_at(security.id, NaiveDate::from_ymd_opt(2026, 1, 3).unwrap())
                .unwrap()
                .unwrap()
                .source,
            "Yahoo Finance"
        );
        let portfolio = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 1, 3).unwrap())
            .unwrap();
        let position = portfolio
            .positions
            .iter()
            .find(|position| position.name == "ETF Yahoo")
            .unwrap();
        assert_eq!(position.market_value.currency, "EUR");
        assert_eq!(position.market_value.minor, 120_000);
        let with_manual = api.portfolio(third_day).unwrap();
        let position = with_manual
            .positions
            .iter()
            .find(|position| position.name == "ETF Yahoo")
            .unwrap();
        assert_eq!(position.market_value.minor, 999_000);

        let cached = api
            .import_yahoo_prices_from(&request, "http://127.0.0.1:1/chart")
            .unwrap();
        assert_eq!(cached.cache_status, "hit");
        assert_eq!(cached.imported, 3);
    }

    #[test]
    fn yahoo_price_import_requires_consent_and_a_ticker() {
        let mut api = demo_api();
        let security = Security::new("Senza ticker", SecurityKind::Etf, Currency::EUR);
        api.store_mut().insert_security(&security).unwrap();
        let request = YahooPriceImportRequest {
            consent: false,
            security_id: security.id.to_string(),
            from: "2026-01-01".into(),
            to: "2026-01-31".into(),
        };
        assert!(matches!(
            api.import_yahoo_prices_from(&request, "http://127.0.0.1:1/chart"),
            Err(ApiError::Conflict(_))
        ));
        let request = YahooPriceImportRequest {
            consent: true,
            ..request
        };
        let error = api
            .import_yahoo_prices_from(&request, "http://127.0.0.1:1/chart")
            .unwrap_err();
        assert!(error.to_string().contains("ticker Yahoo mancante"));
    }

    #[test]
    fn yahoo_price_import_rejects_a_currency_mismatch() {
        let body = r#"{"chart":{"result":[{"meta":{"currency":"USD","symbol":"SPY"},"timestamp":[1767312000],"indicators":{"quote":[{"close":[100.5]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let mut api = demo_api();
        let mut security = Security::new("ETF in euro", SecurityKind::Etf, Currency::EUR);
        security.ticker = Some("SPY".into());
        api.store_mut().insert_security(&security).unwrap();
        let request = YahooPriceImportRequest {
            consent: true,
            security_id: security.id.to_string(),
            from: "2026-01-01".into(),
            to: "2026-01-31".into(),
        };
        let error = api.import_yahoo_prices_from(&request, &url).unwrap_err();
        server.join().unwrap();
        assert!(error
            .to_string()
            .contains("valuta Yahoo USD diversa da EUR"));
        assert!(api
            .store()
            .price_at(security.id, NaiveDate::from_ymd_opt(2026, 1, 2).unwrap())
            .unwrap()
            .is_none());
    }

    #[test]
    fn yahoo_price_import_rejects_missing_currency() {
        let body = r#"{"chart":{"result":[{"timestamp":[1767312000],"indicators":{"quote":[{"close":[100.5]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let mut api = demo_api();
        let mut security =
            Security::new("ETF senza valuta Yahoo", SecurityKind::Etf, Currency::EUR);
        security.ticker = Some("NOCUR".into());
        api.store_mut().insert_security(&security).unwrap();
        let request = YahooPriceImportRequest {
            consent: true,
            security_id: security.id.to_string(),
            from: "2026-01-01".into(),
            to: "2026-01-31".into(),
        };
        let error = api.import_yahoo_prices_from(&request, &url).unwrap_err();
        server.join().unwrap();
        assert!(error.to_string().contains("non ha dichiarato la valuta"));
        assert!(api
            .store()
            .price_at(security.id, NaiveDate::from_ymd_opt(2026, 1, 2).unwrap())
            .unwrap()
            .is_none());
    }

    #[test]
    fn yahoo_series_unknown_symbol_is_readable_and_requires_consent() {
        let (url, server) = serve_json_once(
            r#"{"chart":{"result":[],"error":{"code":"Not Found","description":"No data found, symbol may be delisted"}}}"#
                .to_string(),
        );
        let request = YahooSeriesRequest {
            consent: true,
            symbol: "NOPE.NOT.A.SYMBOL".into(),
            range: "1mo".into(),
            interval: "1d".into(),
            ttl_seconds: None,
        };
        let api = demo_api();
        let error = api.yahoo_series_from(&request, &url).unwrap_err();
        server.join().unwrap();
        assert!(error
            .to_string()
            .contains("simbolo sconosciuto: NOPE.NOT.A.SYMBOL"));

        let no_consent = YahooSeriesRequest {
            consent: false,
            ..request
        };
        assert!(api
            .yahoo_series_from(&no_consent, "http://127.0.0.1:1/chart")
            .is_err());
    }

    #[test]
    fn yahoo_malformed_response_does_not_change_cached_rates() {
        let (url, server) = serve_json_once(
            r#"{"chart":{"result":[],"error":{"code":"Bad Request","description":"fixture malformata"}}}"#
                .to_string(),
        );
        let mut api = demo_api();
        let usd_id = api
            .create_account(&NewAccountDto {
                name: "Conto USD".into(),
                kind: "asset".into(),
                currency: "USD".into(),
                opened_on: Some("01/01/2026".into()),
            })
            .unwrap();
        assert!(!usd_id.is_empty());
        let before = api.currency_state().unwrap().rates.len();
        let error = api
            .fetch_yahoo_rates_from(true, "2026-01-01", "2026-01-31", &url)
            .unwrap_err();
        server.join().unwrap();
        assert!(matches!(error, ApiError::Invalid(_)));
        assert_eq!(api.currency_state().unwrap().rates.len(), before);
    }

    #[test]
    fn yahoo_history_also_selects_currencies_from_asset_valuations() {
        let body = r#"{"chart":{"result":[{"timestamp":[1767312000],"indicators":{"quote":[{"close":[1.10]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let mut api = demo_api();
        api.store_mut()
            .insert_valuation(&cifra_domain::AssetValuation::new(
                cifra_domain::ValuationKind::Other,
                "Bene in USD",
                NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(),
                Money::from_minor(100_000, Currency::USD),
            ))
            .unwrap();
        let result = api
            .fetch_yahoo_rates_from(true, "2026-01-01", "2026-01-31", &url)
            .unwrap();
        server.join().unwrap();
        assert_eq!(result.count, 1);
        assert!(api
            .currency_state()
            .unwrap()
            .rates
            .iter()
            .any(|rate| rate.base == "EUR" && rate.quote == "USD"));
    }

    #[test]
    fn yahoo_history_persists_across_vault_reopen() {
        let body = r#"{"chart":{"result":[{"timestamp":[1767312000],"indicators":{"quote":[{"close":[1.10]}]}}],"error":null}}"#;
        let (url, server) = serve_json_once(body.to_string());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cifra.vault");
        let key = cifra_crypto::SecretKey::from_bytes([31_u8; 32]);
        let mut store = Store::create(&path, key.clone()).unwrap();
        seed_demo(&mut store).unwrap();
        let mut api = Api::new(store, Currency::EUR);
        api.create_account(&NewAccountDto {
            name: "Conto USD persistente".into(),
            kind: "asset".into(),
            currency: "USD".into(),
            opened_on: Some("01/01/2026".into()),
        })
        .unwrap();
        api.fetch_yahoo_rates_from(true, "2026-01-01", "2026-01-31", &url)
            .unwrap();
        server.join().unwrap();
        api.save().unwrap();
        drop(api);

        let reopened = Api::open(&path, key, Currency::EUR).unwrap();
        assert!(reopened
            .currency_state()
            .unwrap()
            .rates
            .iter()
            .any(|rate| rate.source == "Yahoo Finance"
                && rate.base == "EUR"
                && rate.quote == "USD"));
    }

    #[test]
    fn fire_monte_carlo_reports_percentiles_and_a_bounded_probability() {
        let (api, _) = property_api();
        let request = fire_request_for_test();
        let result = api.fire_monte_carlo(&request).unwrap();
        assert_eq!(result.paths.len(), 51);
        assert_eq!(result.paths.last().unwrap().age, 90);
        assert!(result.success_probability.ends_with('%'));
        assert_eq!(result.fire_number.minor, 60_000_000);
        assert!(result.p10_final.minor <= result.p50_final.minor);
        assert!(result.p50_final.minor <= result.p90_final.minor);
        assert!(result.p50_final_nominal.minor >= result.p50_final.minor);
        assert!(result.assumptions.model.contains("parametrico"));
        assert_eq!(result.assumptions.expected_equity_return_percent, "7");
        assert_eq!(result.assumptions.equity_volatility_percent, "15");
        assert!(result.implied_withdrawal_rate_percent.is_some());
        assert_eq!(result.seed, 7);
        assert_eq!(result.heatmap.step_percent, 10);
        assert_eq!(result.heatmap.cells.len(), 11);
        assert_eq!(result.heatmap.seed, 7);
        assert_eq!(result.heatmap.cells[0].equity_percent, 0);
        assert_eq!(result.heatmap.cells[0].bond_percent, 100);
        assert_eq!(result.heatmap.cells[10].equity_percent, 100);
        assert_eq!(result.heatmap.cells[10].bond_percent, 0);
        assert_eq!(
            result.heatmap.cells[7].success_probability,
            result.success_probability
        );
        assert!(result
            .heatmap
            .cells
            .iter()
            .all(|cell| (0.0..=1.0).contains(&cell.success_probability_value)));
        assert!(result.disclaimer.contains("non è una previsione"));
    }

    #[test]
    fn mifid_live_uses_the_requested_date_and_projects_linearly() {
        let (api, _) = property_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 6, 30).unwrap();
        let live = api.mifid_live(as_of).unwrap();
        assert_eq!(live.year, 2026);
        assert_eq!(live.as_of, "30/06/2026");
        assert_eq!(live.days_elapsed, 181);
        assert_eq!(live.days_in_year, 365);
        assert!(live.ytd.start.starts_with("01/01/2026"));
        assert!(live.ytd.end.starts_with("30/06/2026"));
        assert!(live.note.contains("non è una previsione"));
    }

    #[test]
    fn property_analysis_separates_yield_from_renovation_and_projection() {
        let (api, _) = property_api();
        let result = api
            .property_analysis(&PropertyAnalysisRequest {
                label: "Immobile di prova".into(),
                purchase_price: "200000".into(),
                purchase_date: "01/01/2015".into(),
                renovation_cost: "30000".into(),
                current_value: "300000".into(),
                annual_rent: "12000".into(),
                annual_expenses: "3000".into(),
                mortgage_balance: "100000".into(),
                mortgage_rate_percent: "3".into(),
                holding_years: 10,
                projection_years: 10,
                revaluation_percent: "2".into(),
                inflation_percent: "2".into(),
            })
            .unwrap();
        assert_eq!(result.net_operating_income.minor, 900_000);
        assert_eq!(result.equity.minor, 20_000_000);
        assert_eq!(result.gross_yield, "4,0%");
        assert_eq!(result.net_yield, "3,0%");
        assert_eq!(result.value_gain.minor, 10_000_000);
        assert_eq!(result.renovation_value_created.minor, 7_000_000);
        assert!(result.real_current_value.minor < result.current_value.minor);
        assert!(result.projected_value.minor > result.current_value.minor);
    }

    fn real_property_request() -> PropertyPortfolioRequest {
        PropertyPortfolioRequest {
            as_of: "05/12/2026".into(),
            net_worth: "190861,53".into(),
            liquid_assets: "24663,16".into(),
            projection_years: 10,
            annual_revaluation_percent: "2".into(),
            inflation_percent: "2".into(),
            properties: vec![PropertyPortfolioHoldingRequest {
                label: "Casa di proprietà".into(),
                current_value: "285000".into(),
                purchase_price: "".into(),
                purchase_date: "".into(),
                annual_rent: "".into(),
                annual_expenses: "".into(),
                mortgage_balance: "166152,24".into(),
                construction_year: None,
                renovation_cost: "".into(),
                renovation_uplift_percent: "".into(),
                renovation_annual_rent_uplift: "".into(),
                value_source: "manuale".into(),
                valued_on: "30/11/2026".into(),
                mortgage_source: "Mutuo casa".into(),
            }],
        }
    }

    #[test]
    fn property_portfolio_uses_real_values_and_declares_missing_metrics() {
        let (api, _) = property_api();
        let result = api
            .property_portfolio_analysis(&real_property_request())
            .unwrap();
        assert_eq!(result.property_count, 1);
        assert_eq!(result.valued_count, 1);
        assert_eq!(
            result.total_current_value.as_ref().unwrap().minor,
            28_500_000
        );
        assert_eq!(result.total_equity.as_ref().unwrap().minor, 11_884_776);
        assert_eq!(result.properties[0].ltv.as_deref(), Some("58,3%"));
        assert_eq!(result.properties[0].net_yield, None);
        assert_eq!(result.properties[0].renovation.payback_years, None);
        assert!(result.properties[0]
            .missing
            .iter()
            .any(|reason| reason.contains("Canone annuo")));
        assert!(result.properties[0]
            .renovation
            .reasons
            .iter()
            .any(|reason| reason.contains("Costo")));
        assert!(result.total_projected_value.as_ref().unwrap().minor > 28_500_000);
        assert!(result
            .share_of_net_worth
            .as_deref()
            .unwrap()
            .starts_with("149,"));
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.contains("senza canone")));
    }

    #[test]
    fn property_portfolio_calculates_rent_and_renovation_with_explicit_inputs() {
        let (api, _) = property_api();
        let mut request = real_property_request();
        let property = &mut request.properties[0];
        property.annual_rent = "12000".into();
        property.annual_expenses = "3000".into();
        property.renovation_cost = "20000".into();
        property.renovation_uplift_percent = "10".into();
        property.renovation_annual_rent_uplift = "2000".into();
        let result = api.property_portfolio_analysis(&request).unwrap();
        assert_eq!(result.rent_count, 1);
        assert_eq!(result.renovation_count, 1);
        assert_eq!(result.total_annual_rent.as_ref().unwrap().minor, 1_200_000);
        assert_eq!(result.total_noi.as_ref().unwrap().minor, 900_000);
        assert_eq!(
            result.properties[0].renovation.payback_years.as_deref(),
            Some("10")
        );
        assert!(result.properties[0]
            .net_yield
            .as_deref()
            .unwrap()
            .starts_with("3,"));
    }

    #[test]
    fn bond_ladder_plan_requires_network_consent() {
        let (api, _) = property_api();
        let error = api
            .bond_ladder_plan(&BondLadderPlanRequest {
                settlement: "05/12/2026".into(),
                annual_expenses: "24000".into(),
                years: 5,
                available_capital: "500000".into(),
                inflation_percent: "2".into(),
                equity_share_percent: "50".into(),
                consent: false,
            })
            .unwrap_err();
        assert!(matches!(error, ApiError::Conflict(_)));
    }

    #[test]
    #[ignore = "rete reale: MEF e Borsa Italiana"]
    fn bond_ladder_plan_live_builds_real_btp_ladder() {
        let api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        let planning = api.planning(as_of).unwrap();
        let wealth = api.wealth(as_of).unwrap();
        let annual =
            format_decimal(Decimal::from(planning.annual_expenses.minor) / Decimal::from(100));
        let capital =
            format_decimal(Decimal::from(wealth.net_worth.net.minor) / Decimal::from(100));
        let result = api
            .bond_ladder_plan(&BondLadderPlanRequest {
                settlement: "05/12/2026".into(),
                annual_expenses: annual,
                years: 10,
                available_capital: capital,
                inflation_percent: "2".into(),
                equity_share_percent: "40".into(),
                consent: true,
            })
            .unwrap();
        println!(
            "MEF {} | investito {} | copertura {} | YTM {} | fonte {} | Yahoo {}",
            result.mef_as_of,
            result.total_invested.text,
            result.coverage,
            result.weighted_yield,
            result.source_status,
            result.market_yield_source
        );
        println!(
            "anno | ISIN | cedola | scadenza | prezzo | YTM | Yahoo | anni | quantità | investito | interessi | cedole | copertura | residuo"
        );
        for rung in &result.rungs {
            println!(
                "{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
                rung.year,
                rung.isin.as_deref().unwrap_or("—"),
                rung.coupon.as_deref().unwrap_or("—"),
                rung.maturity.as_deref().unwrap_or("—"),
                rung.price.as_deref().unwrap_or("—"),
                rung.yield_to_maturity.as_deref().unwrap_or("—"),
                rung.market_yield.as_deref().unwrap_or("—"),
                rung.years_to_maturity,
                rung.quantity,
                rung.present_value.text,
                rung.expected_interest.text,
                rung.coupon_income.text,
                rung.coverage,
                rung.uncovered.text
            );
        }
        for call in &result.source_calls {
            println!(
                "{} | {} | {} | {}",
                call.provider, call.outcome, call.url, call.detail
            );
        }
        assert_eq!(result.rungs.len(), 10);
        assert!(result.rungs.iter().all(|rung| rung
            .isin
            .as_deref()
            .is_some_and(|isin| isin.starts_with("IT"))));
        assert!(result.rungs.iter().all(|rung| rung.price.is_some()));
        assert!(result
            .source_calls
            .iter()
            .any(|call| call.provider == "MEF"));
        assert!(result
            .source_calls
            .iter()
            .any(|call| call.provider == "Borsa Italiana"));
        assert!(!result.market_yields.is_empty());
    }
}

#[cfg(test)]
mod agenda_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([11_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    #[test]
    fn agenda_reads_the_real_schedule_and_declares_what_is_missing() {
        let api = demo_api();
        let agenda = api
            .agenda(&AgendaRequest {
                as_of: "2026-12-03".into(),
            })
            .unwrap();

        assert_eq!(agenda.as_of, "2026-12-03");
        assert_eq!(agenda.horizon_days, engine::AGENDA_HORIZON_DAYS);
        assert_eq!(agenda.stale_after_days, engine::AGENDA_STALE_DAYS);
        assert_eq!(agenda.rule, engine::AGENDA_RULE);

        // Le scadenze sono quelle del calendario del motore dentro l'orizzonte.
        let calendar = api
            .schedule(&ScheduleRequest {
                from: "2026-12-03".into(),
                months: 2,
            })
            .unwrap();
        let expected = calendar
            .entries
            .iter()
            .filter(|entry| entry.date.as_str() <= "2027-01-02")
            .count();
        assert_eq!(agenda.due.len(), expected);
        assert_eq!(agenda.counts.due as usize, expected);
        assert!(agenda
            .due
            .iter()
            .any(|entry| entry.name.contains("Affitto")));

        // L'ordine è per data e poi nome, deciso dal motore: i giorni non
        // tornano mai indietro (le date nel DTO sono già formattate per la UI).
        assert!(agenda
            .due
            .windows(2)
            .all(|pair| pair[0].days <= pair[1].days));
        assert!(agenda.due.first().is_some_and(|entry| entry.days < 0));
        assert!(agenda
            .due
            .iter()
            .all(|entry| entry.amount.text.contains('€')));

        // I conteggi coincidono con le righe mostrate, non con zeri.
        assert_eq!(agenda.counts.accounts as usize, agenda.accounts.len());
        assert_eq!(agenda.counts.imports as usize, agenda.imports.len());
        assert_eq!(agenda.counts.stale as usize, agenda.stale.len());
        assert_eq!(
            agenda.counts.overdue as usize,
            agenda.due.iter().filter(|entry| entry.days < 0).count()
        );
        assert_eq!(
            agenda.counts.due_soon + agenda.counts.due_later + agenda.counts.overdue,
            agenda.counts.due
        );

        // Il calendario fiscale non c'è: l'Agenda lo dichiara.
        assert!(!agenda.fiscal.available);
        assert!(agenda.fiscal.note.contains("M3-11"));
        assert!(agenda.missing.len() <= 4);
    }
}

#[cfg(test)]
mod investment_income_api_tests {
    use super::*;

    /// Il report INV-8 è lo stesso reddito passivo della Panoramica: nessun
    /// secondo calcolo, stessa fonte e stessi dati mancanti.
    #[test]
    fn investment_income_matches_overview_passive() {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([29_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        let api = Api::new(store, Currency::EUR);
        let report = api
            .investment_income(&PassiveIncomeRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        let passive = api
            .overview(Period::month(2026, 11).unwrap())
            .unwrap()
            .passive;

        assert_eq!(report.trailing.minor, passive.trailing.minor);
        assert_eq!(report.forecast_12m.minor, passive.forecast_12m.minor);
        assert_eq!(report.forecast_basis, passive.forecast_basis);
        assert_eq!(report.calendar.len(), passive.calendar.len());
        assert_eq!(report.instruments.len(), passive.instruments.len());
        assert_eq!(report.yield_on_cost, passive.yield_on_cost);
        assert_eq!(report.current_yield, passive.current_yield);
        assert!(report.calendar.iter().any(|item| item.scheduled));
        assert!(report.calendar.iter().any(|item| item.kind == "dividend"));
        assert!(report.calendar.iter().any(|item| item.kind == "coupon"));

        let error = api
            .investment_income(&PassiveIncomeRequest {
                as_of: "non-una-data".into(),
            })
            .unwrap_err();
        assert!(error.to_string().contains("data") || error.to_string().contains("valida"));
    }
}

#[cfg(test)]
mod annual_tax_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([31_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Le regole dell'anno sono seed non verificati: le basi si espongono, le
    /// imposte restano assenti (ADR 0006). Il valore dei prodotti finanziari è
    /// lo stesso del portafoglio alla data.
    #[test]
    fn annual_tax_exposes_bases_and_no_tax_without_verified_rules() {
        let api = demo_api();
        let report = api
            .annual_tax(&AnnualTaxRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        let portfolio = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();

        assert_eq!(report.year, 2026);
        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert_eq!(report.rule, ANNUAL_TAX_RULE);
        assert_eq!(report.rule_info.year, 2026);
        assert_eq!(report.rule_info.status, "unverified");
        assert!(report.rule_info.verified_on.is_none());
        assert!(report
            .rule_info
            .source
            .as_deref()
            .is_some_and(|source| source.contains("seed")));
        assert_eq!(
            report
                .rule_info
                .capital_gains_rate
                .as_deref()
                .map(str::to_string)
                .as_deref(),
            Some("0.26")
        );

        // Imposte assenti: nessun valore plausibile calcolato senza regola.
        assert!(report.capital_gains_tax.is_none());
        assert!(report.stamp_duty.is_none());
        assert!(report.ivafe.is_none());
        assert!(report.total_tax.is_none());

        // L'aritmetica delle basi torna al centesimo, senza errori di scala.
        assert_eq!(
            report.realized_gains.minor - report.realized_losses.minor,
            report.net_realized.minor
        );
        assert_eq!(report.financial_assets.minor, portfolio.total_value.minor);
        assert!(!report.empty);
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("IVIE") && item.contains("IMU")));
        assert!(report.missing.iter().any(|item| item.contains("Ritenute")));
    }

    /// Un anno senza file di regole dichiara `missing` e non calcola nulla.
    #[test]
    fn annual_tax_reports_missing_rules_for_an_unknown_year() {
        let api = demo_api();
        let report = api
            .annual_tax(&AnnualTaxRequest {
                as_of: "2024-12-31".into(),
            })
            .unwrap();

        assert_eq!(report.year, 2024);
        assert_eq!(report.rule_info.status, "missing");
        assert!(report.rule_info.source.is_none());
        assert!(report.total_tax.is_none());
    }

    #[test]
    fn annual_tax_rejects_an_invalid_date() {
        let api = demo_api();
        let error = api
            .annual_tax(&AnnualTaxRequest {
                as_of: "non-una-data".into(),
            })
            .unwrap_err();
        assert_eq!(error.code(), "invalid");
    }
}

#[cfg(test)]
mod costs_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([67_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    fn costs_request(gross_return: &str) -> CostsRequest {
        CostsRequest {
            as_of: "2026-11-30".into(),
            gross_return: gross_return.into(),
            annual_contribution: "0".into(),
        }
    }

    /// Il demo ha un ETF con TER e un'obbligazione senza: il totale TER del
    /// DTO coincide al centesimo con `ter_summary` di `portfolio()` (A3) e
    /// il bollo resta assente perché la regola 2026 è un seed non verificato.
    #[test]
    fn costs_on_demo_matches_portfolio_ter_and_has_no_stamp_duty() {
        let api = demo_api();
        let report = api.costs(&costs_request("0.05")).unwrap();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let portfolio = api.portfolio(as_of).unwrap();

        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert_eq!(report.rule, cifra_invest::costs::COSTS_RULE);
        assert_eq!(report.total_value.minor, portfolio.total_value.minor);
        assert_eq!(
            report.ter_annual_cost.minor,
            portfolio
                .ter_summary
                .annual_cost
                .as_ref()
                .map(|cost| cost.minor)
                .unwrap_or(0)
        );
        assert_eq!(report.coverage, portfolio.ter_summary.coverage);
        assert!(report.ter_weighted.is_some());
        assert!(
            report.uncovered_value.minor > 0,
            "l'obbligazione è scoperta"
        );
        assert!(report.lines.iter().any(|line| !line.covered));
        assert_eq!(report.fees_annual.minor, 0, "il demo non ha movimenti");
        assert_eq!(report.fees_period_start, "01/12/2025");
        assert_eq!(report.fees_period_end, "30/11/2026");

        // Bollo assente: regola non verificata, totale parziale.
        assert!(report.stamp_duty.is_none());
        assert!(report.stamp_duty_rate.is_none());
        assert_eq!(report.stamp_duty_status, "unverified");
        assert!(report.total_is_partial);
        assert_eq!(
            report.total_annual_cost.minor, report.ter_annual_cost.minor,
            "senza bollo né commissioni il totale è il solo TER"
        );
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Bollo non disponibile")));

        // Impatto composto: tre orizzonti, drag = lordo − netto.
        assert_eq!(report.impact.len(), 3);
        assert_eq!(
            report
                .impact
                .iter()
                .map(|point| point.years)
                .collect::<Vec<_>>(),
            vec![10, 20, 30]
        );
        for point in &report.impact {
            assert_eq!(
                point.drag.minor,
                point.gross_final.minor - point.net_final.minor
            );
            assert!(point.net_final.minor < point.gross_final.minor);
            assert_eq!(
                point.simple_cumulative_cost.minor,
                report.total_annual_cost.minor * i64::from(point.years)
            );
        }
        assert!(report.impact_absent_reason.is_none());
        assert!(report.empty.is_none());
    }

    /// Confronto diretto col motore sullo stesso archivio: il DTO è la
    /// stessa risposta del motore, senza ricalcoli in API.
    #[test]
    fn costs_matches_the_engine_directly() {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([68_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        );
        store.insert_account(&broker).unwrap();
        let mut etf = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        etf.ter = Some(Decimal::from_str("0.0020").unwrap());
        store.insert_security(&etf).unwrap();
        store
            .insert_lot(&Lot::new(
                etf.id,
                broker.id,
                Decimal::from(100),
                Decimal::from(100),
                Currency::EUR,
                NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            ))
            .unwrap();
        store
            .upsert_price(&PricePoint {
                security_id: etf.id,
                on: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
                value: Decimal::from(100),
                currency: Currency::EUR,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let engine = cifra_invest::costs::costs_report(
            &store,
            as_of,
            Currency::EUR,
            None,
            cifra_invest::costs::CostAssumptions::new(
                Some(Decimal::from_str("0.05").unwrap()),
                Money::zero(Currency::EUR),
            ),
        )
        .unwrap();
        let api = Api::new(store, Currency::EUR);
        let dto = api.costs(&costs_request("0.05")).unwrap();

        assert_eq!(dto.total_value.minor, engine.total_value.minor());
        assert_eq!(dto.ter_annual_cost.minor, engine.ter_annual_cost.minor());
        assert_eq!(
            dto.total_annual_cost.minor,
            engine.total_annual_cost.minor()
        );
        assert_eq!(dto.impact.len(), engine.impact.len());
        for (point, expected) in dto.impact.iter().zip(engine.impact.iter()) {
            assert_eq!(point.years, expected.years);
            assert_eq!(point.gross_final.minor, expected.gross_final.minor());
            assert_eq!(point.net_final.minor, expected.net_final.minor());
            assert_eq!(point.drag.minor, expected.drag.minor());
        }
    }

    /// Senza rendimento lordo scelto l'impatto è assente ma i costi annui
    /// restano calcolati (A1).
    #[test]
    fn costs_without_gross_return_has_no_impact() {
        let api = demo_api();
        let report = api.costs(&costs_request("")).unwrap();
        assert!(report.impact.is_empty());
        assert_eq!(
            report.impact_absent_reason.as_deref(),
            Some(cifra_invest::costs::COSTS_IMPACT_NO_RETURN)
        );
        assert!(report.total_annual_cost.minor > 0);
    }

    #[test]
    fn costs_rejects_an_invalid_gross_return() {
        let api = demo_api();
        let error = api.costs(&costs_request("non-un-numero")).unwrap_err();
        assert_eq!(error.code(), "invalid");
        let error = api.costs(&costs_request("-1.5")).unwrap_err();
        assert_eq!(error.code(), "invalid");
    }

    #[test]
    fn costs_on_empty_archive_is_empty() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([69_u8; 32])).unwrap();
        let api = Api::new(store, Currency::EUR);
        let report = api.costs(&costs_request("0.05")).unwrap();
        assert_eq!(
            report.empty.as_deref(),
            Some(cifra_invest::costs::COSTS_EMPTY)
        );
        assert_eq!(report.total_value.minor, 0);
        assert!(report.impact.is_empty());
        assert!(report.total_is_partial);
    }
}

#[cfg(test)]
mod realized_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([53_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Le regole dell'anno sono seed non verificati: righe, latenti e basi
    /// restano dichiarati, debito e credito restano assenti (ADR 0006).
    #[test]
    fn realized_exposes_lines_and_no_tax_without_verified_rules() {
        let api = demo_api();
        let report = api
            .realized(&RealizedRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        let annual = api
            .annual_tax(&AnnualTaxRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        let portfolio = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();

        assert_eq!(report.year, 2026);
        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert_eq!(report.rule, REALIZED_RULE);
        assert_eq!(report.rule_info.status, "unverified");
        assert!(report.rule_info.verified_on.is_none());
        assert_eq!(report.rule_info.capital_gains_rate.as_deref(), Some("0.26"));
        assert!(report.carry_years.is_none());

        // Nessun debito e nessun credito senza regola verificata.
        assert!(report.tax_debit.is_none());
        assert!(report.tax_credit.is_none());
        assert!(report.taxable_gain.is_none());
        assert!(report.compensable_loss.is_none());

        // Le basi coincidono con il quadro dell'anno: stesse righe di scarico.
        assert_eq!(report.realized_gains.minor, annual.realized_gains.minor);
        assert_eq!(report.realized_losses.minor, annual.realized_losses.minor);
        assert_eq!(report.net_realized.minor, annual.net_realized.minor);
        assert_eq!(
            report.realized_gains.minor - report.realized_losses.minor,
            report.net_realized.minor
        );
        assert_eq!(
            report.latent_gains.minor - report.latent_losses.minor,
            report.net_latent.minor
        );
        assert_eq!(
            report.latent_gains.minor - report.latent_losses.minor,
            portfolio.unrealized_gain.minor
        );
        assert!(!report.empty);
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("non verificata")));
    }

    /// Ogni riga porta incasso, costo e risultato coerenti al centesimo.
    /// Il seed chiude il lotto «Azione europea» il 01/08/2025: l'anno del
    /// report è quello dello scarico, non quello di oggi.
    #[test]
    fn realized_lines_keep_proceeds_cost_and_gain_consistent() {
        let api = demo_api();
        let report = api
            .realized(&RealizedRequest {
                as_of: "2025-12-31".into(),
            })
            .unwrap();

        assert_eq!(report.year, 2025);
        assert_eq!(report.realizations.len(), 1);
        let line = &report.realizations[0];
        assert_eq!(line.name, "Azione europea");
        assert_eq!(line.date, "01/08/2025");
        assert_eq!(line.quantity, "10");
        assert_eq!(line.proceeds.minor, 60_000);
        assert_eq!(line.cost.minor, 50_000);
        assert_eq!(line.gain.minor, 10_000);
        assert_eq!(line.gain.minor, line.proceeds.minor - line.cost.minor);
        assert_eq!(report.realized_gains.minor, 10_000);
        assert_eq!(report.realized_losses.minor, 0);
        assert_eq!(report.net_realized.minor, 10_000);

        // Il 2026 non ha scarichi: il registro lo dichiara vuoto.
        let later = api
            .realized(&RealizedRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert!(later.realizations.is_empty());
    }

    #[test]
    fn realized_rejects_an_invalid_date() {
        let api = demo_api();
        let error = api
            .realized(&RealizedRequest {
                as_of: "non-una-data".into(),
            })
            .unwrap_err();
        assert_eq!(error.code(), "invalid");
    }
}

#[cfg(test)]
mod allocation_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([27_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// L'allocazione demo espone cinque dimensioni, il look-through su area e
    /// settore, l'emittente dichiarato e pesi frazionari che sommano a uno.
    #[test]
    fn risk_covers_market_concentration_and_coverage() {
        let api = demo_api();
        let report = api
            .risk(&RiskRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();

        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert!(!report.empty);
        assert!(report.rule.contains("TWR"));
        assert!(report.coverage_rule.contains("1.000.000"));
        // Il demo ha prezzi mensili: almeno un mese con rendimento calcolabile.
        assert!(report.metrics.samples > 0);
        assert!(!report.series.is_empty());

        // Concentrazione: le tre dimensioni richieste dalla pagina.
        let mut dims: Vec<&str> = report
            .concentration
            .iter()
            .map(|dimension| dimension.dimension.as_str())
            .collect();
        dims.sort_unstable();
        assert_eq!(dims, vec!["currency", "issuer", "sector"]);
        for dimension in &report.concentration {
            assert!(!dimension.top.is_empty());
            assert!(dimension.top.len() <= 3);
        }

        // Copertura: tre bisogni, senza polizze tutti scoperti.
        assert_eq!(report.coverage.len(), 3);
        assert_eq!(report.gaps, 3);
        assert_eq!(report.coverage[0].kind, "disability");
        assert_eq!(report.coverage[1].kind, "life");
        assert_eq!(report.coverage[2].kind, "liability");
        for need in &report.coverage {
            assert_eq!(need.status, "scoperto");
            assert_eq!(need.gap.minor, need.need.minor);
            assert!(need.need.minor > 0);
        }
        assert!(report.policies.is_empty());
    }

    #[test]
    fn policy_round_trip_updates_coverage_and_returns_to_start() {
        let mut api = demo_api();
        let before = api
            .risk(&RiskRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        let saved = api
            .policy_save(&PolicySaveRequest {
                id: None,
                kind: "life".into(),
                insurer: "Prova Vita".into(),
                capital: "200.000,00".into(),
                premium: "360,00".into(),
                starts_on: "2026-01-01".into(),
                expires_on: None,
                note: "polizza di prova".into(),
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(saved.policies.len(), 1);
        assert!(saved.policies[0].active);
        let life = saved
            .coverage
            .iter()
            .find(|need| need.kind == "life")
            .unwrap();
        assert_eq!(life.coverage.minor, 20_000_000);
        assert_eq!(life.active_policies, 1);
        assert!(saved.gaps < before.gaps);
        assert_eq!(saved.total_premium.minor, 36_000);

        let removed = api
            .policy_delete(&PolicyDeleteRequest {
                id: saved.policies[0].id.clone(),
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert!(removed.policies.is_empty());
        assert_eq!(removed.gaps, before.gaps);
        assert_eq!(removed.total_premium.minor, before.total_premium.minor);
        for (now, then) in removed.coverage.iter().zip(before.coverage.iter()) {
            assert_eq!(now.coverage.minor, then.coverage.minor);
            assert_eq!(now.gap.minor, then.gap.minor);
        }
    }

    #[test]
    fn allocation_covers_dimensions_and_look_through() {
        let api = demo_api();
        let report = api
            .allocation(&AllocationRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();

        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert_eq!(report.total_value.minor, 2_667_600);
        assert_eq!(report.dimensions.len(), 5);
        assert!(!report.empty);
        assert_eq!(report.concentration.positions, 2);
        assert!(report.issuer_note.contains("società di gestione"));
        assert!(report.rule.contains("look-through"));

        let class = report
            .dimensions
            .iter()
            .find(|group| group.dimension == "asset_class")
            .unwrap();
        assert!(class.slices.iter().any(|slice| slice.label == "Azioni"));
        assert!(class
            .slices
            .iter()
            .any(|slice| slice.label == "Obbligazioni"));

        let region = report
            .dimensions
            .iter()
            .find(|group| group.dimension == "region")
            .unwrap();
        assert_eq!(region.method, "look-through");
        assert!(region
            .slices
            .iter()
            .any(|slice| slice.label == "Nord America"));

        let issuer = report
            .dimensions
            .iter()
            .find(|group| group.dimension == "issuer")
            .unwrap();
        assert_eq!(issuer.method, "diretto");
        assert!(issuer
            .slices
            .iter()
            .any(|slice| slice.label == "Repubblica Italiana"));
        assert!(issuer.slices.iter().any(|slice| slice.label == "iShares"));

        for group in &report.dimensions {
            let sum: rust_decimal::Decimal = group
                .slices
                .iter()
                .map(|slice| slice.weight.parse::<rust_decimal::Decimal>().unwrap())
                .sum();
            assert!(
                (sum - rust_decimal::Decimal::ONE).abs() < rust_decimal::Decimal::new(1, 6),
                "i pesi di {} devono sommare a uno: {sum}",
                group.dimension
            );
            assert!(
                group
                    .slices
                    .iter()
                    .all(|slice| slice.weight.parse::<f64>().unwrap() <= 1.000_001),
                "i pesi sono frazioni, non percentuali"
            );
        }
        assert!(report.missing.is_empty());
    }

    /// Archivio vuoto: cinque dimensioni senza quote e la pagina lo dichiara.
    #[test]
    fn allocation_declares_empty_archive() {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([28_u8; 32])).unwrap();
        let api = Api::new(store, Currency::EUR);
        let report = api
            .allocation(&AllocationRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert!(report.empty);
        assert_eq!(report.concentration.positions, 0);
        assert_eq!(report.dimensions.len(), 5);
        assert!(report
            .dimensions
            .iter()
            .all(|group| group.slices.is_empty()));

        let error = api
            .allocation(&AllocationRequest {
                as_of: "non-una-data".into(),
            })
            .unwrap_err();
        assert!(error.to_string().contains("data") || error.to_string().contains("valida"));
    }
}

#[cfg(test)]
mod performance_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([26_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Il report di performance del demo legge i valori del portafoglio,
    /// chiude l'attribuzione a zero e dichiara benchmark e imposte assenti.
    #[test]
    fn performance_reads_values_and_closes_attribution() {
        let api = demo_api();
        let report = api
            .performance(&PerformanceRequest {
                from: "2026-01-01".into(),
                to: "2026-11-30".into(),
            })
            .unwrap();
        let end = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();

        assert_eq!(report.base, "EUR");
        assert_eq!(report.end_value.minor, end.total_value.minor);
        assert_eq!(report.attribution.ending_value.minor, end.total_value.minor);
        assert_eq!(report.attribution.residual.minor, 0);
        assert!(report.twr.is_some());
        assert!(report.rule.contains("effetto cambio"));
        assert!(report.benchmark.is_none());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Nessun indice importato")));
        assert!(report.missing.iter().any(|line| line.contains("Imposte")));
        assert_eq!(report.periods.len(), cifra_invest::PERFORMANCE_PERIODS);
        assert_eq!(
            report.periods.last().unwrap().end,
            "2026-11-30",
            "la tavola finisce alla data del periodo"
        );
        assert!(report.periods.iter().any(|month| month.twr.is_some()));
    }

    /// Periodo invertito rifiutato in pagina, non calcolato.
    #[test]
    fn performance_rejects_reversed_period() {
        let api = demo_api();
        let error = api
            .performance(&PerformanceRequest {
                from: "2026-11-30".into(),
                to: "2026-01-01".into(),
            })
            .unwrap_err();
        assert!(error.to_string().contains("precede"));
    }
}

#[cfg(test)]
mod lots_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([24_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Il registro lotti legge l'archivio demo: tre lotti aperti, uno chiuso
    /// con metodo e realizzato, totali coerenti con le righe.
    #[test]
    fn lots_register_reads_open_and_closed_lots() {
        let api = demo_api();
        let register = api
            .security_lots(&LotsRequest {
                as_of: "2026-11-30".into(),
                status: None,
                account_id: None,
                security_id: None,
            })
            .unwrap();

        assert_eq!(register.as_of, "2026-11-30");
        assert_eq!(register.base, "EUR");
        assert_eq!(register.rows.len(), 4);
        assert_eq!(register.matching as usize, register.rows.len());
        assert_eq!(register.open_count, 3);
        assert_eq!(register.closed_count, 1);
        assert!(!register.truncated);
        assert!(register.empty.is_none());
        assert_eq!(register.open_cost.minor, 2_470_200);
        assert_eq!(register.open_value.minor, 2_667_600);
        assert_eq!(register.unrealized_gain.minor, 197_400);
        assert_eq!(register.realized_gain.minor, 10_000);
        assert!(!register.accounts.is_empty());
        assert_eq!(register.securities.len(), 3);
        assert_eq!(register.rule, cifra_invest::LOTS_RULE);

        let closed = register
            .rows
            .iter()
            .find(|row| row.status == "closed")
            .unwrap();
        assert_eq!(closed.security_name, "Azione europea");
        assert_eq!(closed.realized_gain.minor, 10_000);
        assert_eq!(closed.method, "fifo");
        assert_eq!(closed.method_label, "FIFO");
        assert_eq!(closed.quantity_open, "0");

        let only_closed = api
            .security_lots(&LotsRequest {
                as_of: "2026-11-30".into(),
                status: Some("closed".into()),
                account_id: None,
                security_id: None,
            })
            .unwrap();
        assert_eq!(only_closed.rows.len(), 1);
        assert_eq!(only_closed.open_count, 0);
        assert_eq!(only_closed.closed_count, 1);

        assert!(api
            .security_lots(&LotsRequest {
                as_of: "2026-11-30".into(),
                status: Some("venduto".into()),
                account_id: None,
                security_id: None,
            })
            .is_err());
    }

    /// Un archivio senza lotti dichiara il vuoto; una data non valida è un errore.
    #[test]
    fn lots_register_declares_empty_archive() {
        let api = Api::new(
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([25_u8; 32])).unwrap(),
            Currency::EUR,
        );
        let register = api
            .security_lots(&LotsRequest {
                as_of: "2026-11-30".into(),
                status: None,
                account_id: None,
                security_id: None,
            })
            .unwrap();
        assert!(register.rows.is_empty());
        assert_eq!(
            register.empty.as_deref(),
            Some(cifra_invest::LOTS_EMPTY_ARCHIVE)
        );

        assert!(api
            .security_lots(&LotsRequest {
                as_of: "non-una-data".into(),
                status: None,
                account_id: None,
                security_id: None,
            })
            .is_err());
    }
}

#[cfg(test)]
mod security_operations_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([23_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Il registro operazioni legge acquisti, proventi e scarichi del motore,
    /// con totali coerenti con le righe e filtri applicati dal motore.
    #[test]
    fn operations_read_the_engine_with_totals_and_filters() {
        let api = demo_api();
        let all = api
            .security_operations(&SecurityOperationsRequest {
                from: "2026-01-01".into(),
                to: "2026-11-30".into(),
                kind: None,
                account_id: None,
                security_id: None,
                range: None,
            })
            .unwrap();

        assert_eq!(all.ranges.len(), 3);
        assert_eq!(all.ranges[0].id, "year");
        assert_eq!(all.ranges[0].from, "2026-01-01");
        assert!(all.range.is_none());
        assert_eq!(all.from, "2026-01-01");
        assert_eq!(all.to, "2026-11-30");
        assert_eq!(all.base, "EUR");
        assert_eq!(all.rule, cifra_invest::SECURITY_OPERATIONS_RULE);
        assert_eq!(all.limit, cifra_invest::SECURITY_OPERATIONS_LIMIT as u32);
        assert!(!all.rows.is_empty());
        assert_eq!(all.matching as usize, all.rows.len());
        assert!(!all.truncated);
        assert!(all.empty.is_none());
        assert!(!all.kinds.is_empty());
        assert!(!all.accounts.is_empty());
        assert!(!all.securities.is_empty());
        assert!(all.rows.iter().any(|row| row.kind == "buy"));
        assert!(all.rows.iter().all(|row| !row.kind_label.is_empty()));

        let purchases: i64 = all
            .rows
            .iter()
            .filter(|row| row.kind == "buy")
            .map(|row| row.amount.minor)
            .sum();
        assert_eq!(purchases, all.purchase_total.minor);
        let fees: i64 = all
            .rows
            .iter()
            .filter_map(|row| row.fees.as_ref().map(|fees| fees.minor))
            .sum();
        assert_eq!(fees, all.fees_total.minor);

        let buys = api
            .security_operations(&SecurityOperationsRequest {
                from: "2026-01-01".into(),
                to: "2026-11-30".into(),
                kind: Some("buy".into()),
                account_id: None,
                security_id: None,
                range: None,
            })
            .unwrap();
        assert!(buys.rows.iter().all(|row| row.kind == "buy"));
        assert_eq!(buys.matching as usize, buys.rows.len());
    }

    /// Periodo vuoto dichiarato, fine periodo invertita rifiutata.
    #[test]
    fn operations_declare_empty_period_and_reject_reversed_range() {
        let api = demo_api();
        let empty = api
            .security_operations(&SecurityOperationsRequest {
                from: "1990-01-01".into(),
                to: "1990-01-31".into(),
                kind: None,
                account_id: None,
                security_id: None,
                range: None,
            })
            .unwrap();
        assert!(empty.rows.is_empty());
        assert_eq!(
            empty.empty.as_deref(),
            Some(cifra_invest::SECURITY_OPERATIONS_EMPTY_ARCHIVE)
        );

        let error = api
            .security_operations(&SecurityOperationsRequest {
                from: "2026-11-30".into(),
                to: "2026-01-01".into(),
                kind: None,
                account_id: None,
                security_id: None,
                range: None,
            })
            .unwrap_err();
        assert!(error.to_string().contains("precede"));

        // Un periodo ampio si ancora alla fine del periodo scelto.
        let last12 = api
            .security_operations(&SecurityOperationsRequest {
                from: "2026-11-01".into(),
                to: "2026-11-30".into(),
                kind: None,
                account_id: None,
                security_id: None,
                range: Some("last12".into()),
            })
            .unwrap();
        assert_eq!(last12.range.as_deref(), Some("last12"));
        assert_eq!(last12.from, "2025-12-01");
        assert_eq!(last12.to, "2026-11-30");
        assert!(!last12.rows.is_empty());
        let invalid = api.security_operations(&SecurityOperationsRequest {
            from: "2026-11-01".into(),
            to: "2026-11-30".into(),
            kind: None,
            account_id: None,
            security_id: None,
            range: Some("decade".into()),
        });
        assert!(invalid.is_err());
    }
}

#[cfg(test)]
mod security_card_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([22_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// La scheda legge posizione, lotti, contributi e movimenti dal motore,
    /// riporta il realizzato per lotto e offre gli strumenti selezionabili.
    #[test]
    fn card_reads_a_demo_security_and_lists_the_options() {
        let api = demo_api();
        let portfolio = api
            .portfolio(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
            .unwrap();
        let security = portfolio.positions[0].security_id.clone();
        let card = api
            .security_card(&SecurityCardRequest {
                security_id: security.clone(),
                as_of: "2026-11-30".into(),
            })
            .unwrap();

        assert_eq!(card.as_of, "2026-11-30");
        assert_eq!(card.security.id, security);
        assert_eq!(card.base, "EUR");
        assert_eq!(card.rule, cifra_invest::SECURITY_CARD_RULE);
        assert!(card.rule.contains("per lotto"));
        assert!(!card.lots.is_empty());
        assert!(card.lots.iter().any(|lot| lot.status == "open"));
        assert!(card.position.priced);
        assert!(card.position.market_value.minor > 0);
        let open: Decimal = card
            .lots
            .iter()
            .map(|lot| lot.quantity_open.parse::<Decimal>().unwrap())
            .sum();
        assert_eq!(open, card.position.quantity.parse::<Decimal>().unwrap());
        let total = card.contributions.unrealized_gain.minor
            + card.contributions.realized_gain.minor
            + card.contributions.income.minor;
        assert_eq!(card.contributions.total.minor, total);
        assert!(!card.securities.is_empty());
        assert!(card.securities.iter().any(|option| option.id == security));
        assert!(!card.movements.is_empty());
        assert!(card.movements.iter().any(|row| row.kind == "buy"));
    }

    /// Uno strumento inesistente è un errore dichiarato, non una scheda vuota.
    #[test]
    fn card_rejects_an_unknown_security() {
        let api = demo_api();
        let error = api
            .security_card(&SecurityCardRequest {
                security_id: uuid::Uuid::now_v7().to_string(),
                as_of: "2026-11-30".into(),
            })
            .unwrap_err();
        assert!(error.to_string().contains("non trovato"));
    }
}

#[cfg(test)]
mod portfolio_register_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([21_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Il registro legge il motore, somma le righe al totale e applica i filtri
    /// dichiarando i casi vuoti.
    #[test]
    fn register_reads_the_engine_and_filters_by_account_and_kind() {
        let api = demo_api();
        let all = api
            .portfolio_register(&PortfolioRegisterRequest {
                as_of: "2026-11-30".into(),
                account_id: None,
                kind: None,
                currency: None,
            })
            .unwrap();

        assert_eq!(all.as_of, "2026-11-30");
        assert_eq!(all.base, "EUR");
        assert_eq!(all.rule, cifra_invest::PORTFOLIO_RULE);
        // La regola dichiara che il realizzato del registro è per lotto e che
        // non coincide per definizione con quello dei movimenti.
        assert!(all.rule.contains("per lotto"));
        assert!(all.rule.contains("realizzato dei movimenti"));
        assert_eq!(all.limit, cifra_invest::PORTFOLIO_LIMIT as u32);
        assert!(!all.lines.is_empty());
        assert_eq!(all.matching as usize, all.lines.len());
        assert!(!all.truncated);
        assert!(all.empty.is_none());
        assert!(!all.accounts.is_empty());
        assert!(all.kinds.iter().any(|kind| kind.id == "etf"));

        let value: i64 = all.lines.iter().map(|line| line.market_value.minor).sum();
        let cost: i64 = all.lines.iter().map(|line| line.cost.minor).sum();
        assert_eq!(value, all.total_value.minor);
        assert_eq!(cost, all.total_cost.minor);
        assert_eq!(all.unrealized_gain.minor, value - cost);
        assert!(all.total_value.text.contains('€'));
        assert!(all
            .lines
            .iter()
            .all(|line| !line.kind_label.is_empty() && line.quantity.parse::<f64>().is_ok()));

        // Il filtro per conto restituisce solo le quote di quel conto.
        let account = all.accounts.first().unwrap().id.clone();
        let filtered = api
            .portfolio_register(&PortfolioRegisterRequest {
                as_of: "2026-11-30".into(),
                account_id: Some(account.clone()),
                kind: None,
                currency: None,
            })
            .unwrap();
        assert!(!filtered.lines.is_empty());
        assert!(filtered.total_value.minor <= all.total_value.minor);
        assert!(filtered
            .lines
            .iter()
            .all(|line| line.accounts.iter().all(|share| share.id == account)));
        assert!(filtered.lines.iter().all(|line| line.accounts.len() == 1));

        // Una classe senza posizioni dichiara il filtro vuoto, non righe finte.
        let none = api
            .portfolio_register(&PortfolioRegisterRequest {
                as_of: "2026-11-30".into(),
                account_id: None,
                kind: Some("crypto".into()),
                currency: None,
            })
            .unwrap();
        assert!(none.lines.is_empty());
        assert_eq!(none.matching, 0);
        assert_eq!(
            none.empty.as_deref(),
            Some(cifra_invest::PORTFOLIO_EMPTY_FILTERS)
        );

        assert!(api
            .portfolio_register(&PortfolioRegisterRequest {
                as_of: "2026-11-30".into(),
                account_id: None,
                kind: Some("sconosciuta".into()),
                currency: None,
            })
            .is_err());
    }
}

#[cfg(test)]
mod sell_simulator_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([57_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    /// Le regole dell'anno sono seed non verificati: righe e basi restano
    /// dichiarate, imposta e netto restano assenti (ADR 0006).
    #[test]
    fn sell_simulator_exposes_open_lots_without_verified_rules() {
        let api = demo_api();
        let report = api
            .sell_simulator(&SellSimulatorRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();

        assert_eq!(report.year, 2026);
        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert_eq!(report.rule, cifra_invest::SELL_SIMULATOR_RULE);
        assert_eq!(report.rule_info.status, "unverified");
        assert!(!report.empty);
        assert_eq!(report.lots, report.lines.len());
        assert!(report.tax_due.is_none());
        assert!(report.net_after_tax.is_none());
        assert!(report.rate.is_none());
        assert!(report.prior_losses.is_empty());
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("non verificata")));
    }

    /// Ogni riga è coerente al centesimo e i totali sono la somma delle righe.
    #[test]
    fn sell_simulator_rows_and_totals_stay_consistent() {
        let api = demo_api();
        let report = api
            .sell_simulator(&SellSimulatorRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();

        let mut value = 0_i64;
        let mut cost = 0_i64;
        let mut gains = 0_i64;
        let mut losses = 0_i64;
        for line in &report.lines {
            assert_eq!(line.market_value.minor - line.cost.minor, line.gain.minor);
            value += line.market_value.minor;
            cost += line.cost.minor;
            if line.gain.minor < 0 {
                losses += -line.gain.minor;
            } else {
                gains += line.gain.minor;
            }
            if !line.priced {
                assert_eq!(line.gain.minor, 0);
            }
        }
        assert_eq!(report.total_value.minor, value);
        assert_eq!(report.total_cost.minor, cost);
        assert_eq!(report.latent_gains.minor, gains);
        assert_eq!(report.latent_losses.minor, losses);
        assert_eq!(report.net_latent.minor, gains - losses);
    }

    /// Una data non valida è un errore della richiesta, non un report vuoto.
    #[test]
    fn sell_simulator_rejects_an_invalid_date() {
        let api = demo_api();
        let error = api
            .sell_simulator(&SellSimulatorRequest {
                as_of: "non-una-data".into(),
            })
            .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("data") || text.contains("valida"), "{text}");
    }
}

#[cfg(test)]
mod declaration_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([59_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    fn row<'a>(report: &'a DeclarationDto, label: &str) -> &'a DeclarationRowDto {
        report
            .rows
            .iter()
            .find(|row| row.label == label)
            .unwrap_or_else(|| panic!("riga assente: {label}"))
    }

    /// Senza regola verificata le basi restano e le imposte no (ADR 0006).
    #[test]
    fn declaration_lists_rows_without_verified_rules() {
        let api = demo_api();
        let report = api
            .declaration(&DeclarationRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();

        assert_eq!(report.year, 2026);
        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.rule, cifra_invest::DECLARATION_RULE);
        assert_eq!(report.rule_info.status, "unverified");
        assert_eq!(report.rows.len(), 11);
        assert_eq!(row(&report, "Saldo realizzato").quadro, "RL");
        assert_eq!(
            row(&report, "Prodotti finanziari al 31 dicembre").quadro,
            "RW"
        );
        assert_eq!(row(&report, "Totale imposte stimate").quadro, "IM");
        assert!(row(&report, "Totale imposte stimate").amount.is_none());
        assert!(row(&report, "Imposta di bollo").amount.is_none());
        assert!(row(&report, "IVAFE stimata").amount.is_none());
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("non verificata")));
    }

    /// I totali del prospetto coincidono con i report da cui arrivano.
    #[test]
    fn declaration_totals_match_the_annual_and_realized_reports() {
        let api = demo_api();
        let as_of = "2026-11-30".to_string();
        let declaration = api
            .declaration(&DeclarationRequest {
                as_of: as_of.clone(),
            })
            .unwrap();
        let annual = api
            .annual_tax(&AnnualTaxRequest {
                as_of: as_of.clone(),
            })
            .unwrap();
        let realized = api.realized(&RealizedRequest { as_of }).unwrap();

        assert_eq!(
            row(&declaration, "Plusvalenze realizzate nell'anno")
                .amount
                .as_ref()
                .map(|money| money.minor),
            Some(annual.realized_gains.minor)
        );
        assert_eq!(
            row(&declaration, "Saldo realizzato")
                .amount
                .as_ref()
                .map(|money| money.minor),
            Some(realized.net_realized.minor)
        );
        assert_eq!(
            row(&declaration, "Prodotti finanziari al 31 dicembre")
                .amount
                .as_ref()
                .map(|money| money.minor),
            Some(annual.financial_assets.minor)
        );
    }

    /// Una data non valida è un errore della richiesta, non un prospetto vuoto.
    #[test]
    fn declaration_rejects_an_invalid_date() {
        let api = demo_api();
        let error = api
            .declaration(&DeclarationRequest {
                as_of: "non-una-data".into(),
            })
            .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("data") || text.contains("valida"), "{text}");
    }
}

#[cfg(test)]
mod debts_api_tests {
    use super::*;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([61_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    fn empty_api() -> Api {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([62_u8; 32])).unwrap();
        Api::new(store, Currency::EUR)
    }

    fn request(as_of: &str) -> DebtsRequest {
        DebtsRequest {
            as_of: as_of.into(),
            loan_id: None,
            early_amount: None,
            early_mode: None,
            new_rate: None,
        }
    }

    /// PAT-6: totali e residui sono quelli dei piani del motore.
    #[test]
    fn debts_report_matches_the_engine_plans() {
        let api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let report = api.debts(&request("2026-11-30")).unwrap();
        assert!(!report.empty);
        assert_eq!(report.debts.len(), 1);
        let debt = &report.debts[0];
        let loan = api.store.loans().unwrap()[0].clone();
        let plan =
            cifra_plan::amortize(loan.principal, loan.annual_rate, loan.months, loan.start_on)
                .unwrap();
        let position = cifra_plan::debt_position(&plan, as_of).unwrap();
        assert_eq!(debt.outstanding.minor, position.outstanding.minor());
        assert_eq!(debt.paid_installments, position.paid);
        assert_eq!(debt.remaining_installments, position.remaining);
        assert_eq!(debt.payment.minor, plan.payment.minor());
        assert_eq!(
            debt.interest_paid.minor + debt.interest_remaining.minor,
            plan.total_interest.minor()
        );
        assert_eq!(report.total_outstanding.minor, position.outstanding.minor());
        assert_eq!(report.total_monthly.minor, plan.payment.minor());
        assert_eq!(report.open_count, 1);
        assert_eq!(report.closed_count, 0);
        assert_eq!(report.rule, cifra_plan::DEBTS_RULE);
    }

    /// Il piano del debito scelto è quello del motore, con le rate pagate segnate.
    #[test]
    fn debts_schedule_marks_paid_installments() {
        let api = demo_api();
        let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let report = api.debts(&request("2026-11-30")).unwrap();
        let detail = report.selected.expect("debito scelto");
        let loan = api.store.loans().unwrap()[0].clone();
        let plan =
            cifra_plan::amortize(loan.principal, loan.annual_rate, loan.months, loan.start_on)
                .unwrap();
        assert_eq!(detail.total_installments, plan.months);
        assert!(!detail.truncated);
        assert_eq!(detail.schedule.len(), plan.rows.len());
        for (row, expected) in detail.schedule.iter().zip(plan.rows.iter()) {
            assert_eq!(row.payment.minor, expected.payment.minor());
            assert_eq!(row.paid, expected.due_on <= as_of);
        }
        assert!(detail.schedule.first().unwrap().paid);
        assert!(!detail.schedule.last().unwrap().paid);
        assert!(detail.early.is_none());
        assert!(detail.reset.is_none());
    }

    /// Estinzione parziale e reset del tasso sono calcolati dal motore.
    #[test]
    fn debts_simulations_use_the_engine() {
        let api = demo_api();
        let mut base = request("2026-11-30");
        base.early_amount = Some("10.000,00".into());
        base.early_mode = Some("duration".into());
        let shorter = api.debts(&base).unwrap();
        let detail = shorter.selected.unwrap();
        let early = detail.early.unwrap();
        assert!(early.new_months < shorter.debts[0].remaining_installments);
        assert!(early.interest_saved.minor > 0);
        assert_eq!(early.mode, "duration");

        let mut cheaper = request("2026-11-30");
        cheaper.early_amount = Some("10.000,00".into());
        cheaper.early_mode = Some("payment".into());
        let lower = api.debts(&cheaper).unwrap();
        let early = lower.selected.unwrap().early.unwrap();
        assert!(early.new_payment.minor < lower.debts[0].payment.minor);
        assert_eq!(early.new_months, lower.debts[0].remaining_installments);

        let mut reset = request("2026-11-30");
        reset.new_rate = Some("5".into());
        let higher = api.debts(&reset).unwrap();
        let detail = higher.selected.unwrap();
        let reset = detail.reset.unwrap();
        assert!(reset.new_payment.minor > reset.old_payment.minor);
        assert!(reset.interest_delta.minor > 0);
        assert_eq!(reset.new_rate, "5,0%");
    }

    /// Un archivio senza prestiti dichiara il vuoto, senza righe inventate.
    #[test]
    fn debts_report_is_empty_without_loans() {
        let api = empty_api();
        let report = api.debts(&request("2026-11-30")).unwrap();
        assert!(report.empty);
        assert!(report.debts.is_empty());
        assert!(report.selected.is_none());
        assert_eq!(report.total_outstanding.minor, 0);
        assert_eq!(report.open_count, 0);
        assert!(report.missing.is_empty());
    }

    /// Parametri impossibili sono errori della richiesta, non numeri inventati.
    #[test]
    fn debts_reject_bad_parameters() {
        let api = demo_api();
        let mut wrong_rate = request("2026-11-30");
        wrong_rate.new_rate = Some("0".into());
        assert!(api.debts(&wrong_rate).is_err());

        let mut wrong_amount = request("2026-11-30");
        wrong_amount.early_amount = Some("0,00".into());
        assert!(api.debts(&wrong_amount).is_err());

        let mut unknown = request("2026-11-30");
        unknown.loan_id = Some("00000000-0000-0000-0000-000000000000".into());
        assert!(api.debts(&unknown).is_err());

        let mut bad_date = request("non-una-data");
        bad_date.loan_id = None;
        assert!(api.debts(&bad_date).is_err());
    }
}

#[cfg(test)]
mod rebalance_api_tests {
    use super::*;
    use std::str::FromStr;

    fn demo_api() -> Api {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([27_u8; 32])).unwrap();
        seed_demo(&mut store).unwrap();
        Api::new(store, Currency::EUR)
    }

    fn empty_api() -> Api {
        let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([96_u8; 32])).unwrap();
        Api::new(store, Currency::EUR)
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    /// Archivio con due posizioni: 70.000 € di azioni, 30.000 € di obbligazioni.
    fn store_with_positions() -> Store {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([71_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let mut equity = Security::new("ETF demo", SecurityKind::Etf, Currency::EUR);
        equity.asset_class = Some("Azioni".into());
        let mut bond = Security::new("BTP demo", SecurityKind::Bond, Currency::EUR);
        bond.asset_class = Some("Obbligazioni".into());
        store.insert_security(&equity).unwrap();
        store.insert_security(&bond).unwrap();
        store
            .insert_lot(&Lot::new(
                equity.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(7000),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        store
            .insert_lot(&Lot::new(
                bond.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(3000),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        store
    }

    fn targets_60_40() -> Vec<RebalanceTargetInput> {
        vec![
            RebalanceTargetInput {
                label: "Azioni".into(),
                weight: "0,6".into(),
            },
            RebalanceTargetInput {
                label: "Obbligazioni".into(),
                weight: "0,4".into(),
            },
        ]
    }

    /// Senza target salvati il demo dichiara l'assenza e non inventa pesi.
    #[test]
    fn rebalance_declares_missing_targets_on_demo() {
        let api = demo_api();
        let report = api
            .rebalance(&RebalanceRequest {
                as_of: "2026-11-30".into(),
                contribution: "10.000,00".into(),
            })
            .unwrap();
        assert_eq!(report.as_of, "30/11/2026");
        assert_eq!(report.base, "EUR");
        assert!(report.targets_missing);
        assert!(report.lines.is_empty());
        assert!(report.targets.is_empty());
        assert!(!report.available_classes.is_empty());
        assert!(!report.empty);
        assert!(report.rule.contains("versamento"));
        let allocation = api
            .allocation(&AllocationRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert_eq!(report.total_value.minor, allocation.total_value.minor);
        assert_eq!(report.contribution.minor, 1_000_000);
        assert_eq!(
            report.total_after.minor,
            report.total_value.minor + 1_000_000
        );
    }

    /// Confronto diretto col motore sullo stesso archivio: ogni campo del DTO
    /// coincide col report del motore; i valori sono quelli dei golden 9.1/9.2.
    #[test]
    fn rebalance_matches_engine_on_known_portfolio() {
        let mut store = store_with_positions();
        store
            .replace_allocation_targets(&[
                AllocationTarget::new("Azioni", Decimal::from_str("0.6").unwrap()),
                AllocationTarget::new("Obbligazioni", Decimal::from_str("0.4").unwrap()),
            ])
            .unwrap();
        let expected = rebalance_report(
            &store,
            date(2026, 11, 30),
            Currency::EUR,
            Money::from_minor(1_000_000, Currency::EUR),
        )
        .unwrap();
        let api = Api::new(store, Currency::EUR);
        let report = api
            .rebalance(&RebalanceRequest {
                as_of: "2026-11-30".into(),
                contribution: "10.000,00".into(),
            })
            .unwrap();
        assert_eq!(report.total_value.minor, expected.total_value.minor());
        assert_eq!(report.total_after.minor, expected.total_after.minor());
        assert_eq!(report.lines.len(), expected.lines.len());
        for (dto, engine) in report.lines.iter().zip(expected.lines.iter()) {
            assert_eq!(dto.label, engine.label);
            assert_eq!(dto.current.minor, engine.current.minor());
            assert_eq!(dto.current_weight, engine.current_weight.to_string());
            assert_eq!(dto.target_weight, engine.target_weight.to_string());
            assert_eq!(dto.target_now.minor, engine.target_now.minor());
            assert_eq!(dto.drift.minor, engine.drift.minor());
            assert_eq!(dto.drift_points, engine.drift_points.to_string());
            assert_eq!(dto.flagged, engine.flagged);
            assert_eq!(dto.add.minor, engine.add.minor());
            assert_eq!(dto.weight_after, engine.weight_after.to_string());
            assert_eq!(dto.buy_full.minor, engine.buy_full.minor());
            assert_eq!(dto.sell_full.minor, engine.sell_full.minor());
        }
        let equity = &report.lines[0];
        assert_eq!(equity.drift.minor, 1_000_000);
        assert_eq!(equity.add.minor, 0);
        assert_eq!(equity.sell_full.minor, 1_000_000);
        assert!(equity.flagged);
        let bond = &report.lines[1];
        assert_eq!(bond.drift.minor, -1_000_000);
        assert_eq!(bond.add.minor, 1_000_000);
        assert_eq!(bond.buy_full.minor, 1_000_000);
    }

    /// Salvataggio dei target con giro di ritorno allo stato iniziale.
    #[test]
    fn rebalance_targets_round_trip_returns_to_start() {
        let mut api = demo_api();
        let request = |targets: Vec<RebalanceTargetInput>| RebalanceTargetsSetRequest {
            as_of: "2026-11-30".into(),
            contribution: "10.000,00".into(),
            targets,
        };
        let first = api
            .rebalance_targets_set(&request(targets_60_40()))
            .unwrap();
        assert!(!first.targets_missing);
        assert_eq!(first.targets.len(), 2);
        assert_eq!(first.targets[0].label, "Azioni");
        assert_eq!(first.targets[0].weight, "0.6");
        assert!(!first.lines.is_empty());
        let adds: i64 = first.lines.iter().map(|line| line.add.minor).sum();
        assert_eq!(adds, 1_000_000);
        let buys: i64 = first.lines.iter().map(|line| line.buy_full.minor).sum();
        let sells: i64 = first.lines.iter().map(|line| line.sell_full.minor).sum();
        assert_eq!(buys, sells);

        let changed = api
            .rebalance_targets_set(&request(vec![
                RebalanceTargetInput {
                    label: "Azioni".into(),
                    weight: "0,5".into(),
                },
                RebalanceTargetInput {
                    label: "Obbligazioni".into(),
                    weight: "0,5".into(),
                },
            ]))
            .unwrap();
        assert_ne!(changed.lines, first.lines);

        let restored = api
            .rebalance_targets_set(&request(targets_60_40()))
            .unwrap();
        assert_eq!(restored.lines, first.lines);
        assert_eq!(restored.targets, first.targets);
    }

    /// Pesi non validi, etichette duplicate, versamento negativo e data
    /// non valida sono rifiutati con `invalid`.
    #[test]
    fn rebalance_rejects_bad_targets_and_contribution() {
        let mut api = demo_api();
        let base = RebalanceTargetsSetRequest {
            as_of: "2026-11-30".into(),
            contribution: "10.000,00".into(),
            targets: targets_60_40(),
        };
        let mut bad_sum = base.clone();
        bad_sum.targets[1].weight = "0,3".into();
        assert_eq!(
            api.rebalance_targets_set(&bad_sum).unwrap_err().code(),
            "invalid"
        );
        let mut duplicate = base.clone();
        duplicate.targets[1].label = "Azioni".into();
        assert_eq!(
            api.rebalance_targets_set(&duplicate).unwrap_err().code(),
            "invalid"
        );
        let mut zero_weight = base.clone();
        zero_weight.targets[0].weight = "0".into();
        assert_eq!(
            api.rebalance_targets_set(&zero_weight).unwrap_err().code(),
            "invalid"
        );
        let mut empty_targets = base.clone();
        empty_targets.targets = Vec::new();
        assert_eq!(
            api.rebalance_targets_set(&empty_targets)
                .unwrap_err()
                .code(),
            "invalid"
        );
        let mut negative = base.clone();
        negative.contribution = "-1,00".into();
        assert_eq!(
            api.rebalance_targets_set(&negative).unwrap_err().code(),
            "invalid"
        );
        assert_eq!(
            api.rebalance(&RebalanceRequest {
                as_of: "2026-11-30".into(),
                contribution: "-1,00".into(),
            })
            .unwrap_err()
            .code(),
            "invalid"
        );
        assert_eq!(
            api.rebalance(&RebalanceRequest {
                as_of: "non-una-data".into(),
                contribution: "".into(),
            })
            .unwrap_err()
            .code(),
            "invalid"
        );
        // Dopo i rifiuti lo stato è invariato: ancora nessun target.
        let report = api
            .rebalance(&RebalanceRequest {
                as_of: "2026-11-30".into(),
                contribution: "".into(),
            })
            .unwrap();
        assert!(report.targets_missing);
    }

    /// Archivio vuoto: il report lo dichiara; con versamento e target il
    /// water-filling alloca comunque verso i target.
    #[test]
    fn rebalance_declares_empty_archive() {
        let mut api = Api::new(
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([73_u8; 32])).unwrap(),
            Currency::EUR,
        );
        let report = api
            .rebalance(&RebalanceRequest {
                as_of: "2026-11-30".into(),
                contribution: "".into(),
            })
            .unwrap();
        assert!(report.empty);
        assert!(report.targets_missing);
        assert!(report.lines.is_empty());
        let saved = api
            .rebalance_targets_set(&RebalanceTargetsSetRequest {
                as_of: "2026-11-30".into(),
                contribution: "10.000,00".into(),
                targets: targets_60_40(),
            })
            .unwrap();
        assert!(saved.empty);
        assert!(!saved.targets_missing);
        assert_eq!(saved.lines.len(), 2);
        assert_eq!(saved.lines[0].add.minor, 600_000);
        assert_eq!(saved.lines[1].add.minor, 400_000);
        assert_eq!(saved.lines[0].buy_full.minor, 0);
        assert_eq!(saved.lines[0].sell_full.minor, 0);
    }

    /// PAT-8, E4 — coerenza con PAT-1: il valore attuale dei crediti a
    /// `as_of` coincide con la parte di `other_assets` di PAT-1 relativa
    /// ai `Receivable`. La verifica usa lo store in-memory: un credito con
    /// due valutazioni (golden §3) e un bene `Other` (resta in PAT-4, E1)
    /// con una sola valutazione; `other_assets` è la somma dei due valori
    /// attuali.
    #[test]
    fn credits_current_matches_pat1_other_assets_receivable_part() {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([83_u8; 32])).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        for (label, on, minor) in [
            ("Prestito a Marco", (2025, 1, 1), 500_000),
            ("Prestito a Marco", (2026, 11, 30), 100_000),
            ("Anticipo fornitore", (2025, 3, 1), 200_000),
            ("Anticipo fornitore", (2026, 11, 30), 200_000),
        ] {
            store
                .insert_valuation(&cifra_domain::AssetValuation::new(
                    cifra_domain::ValuationKind::Receivable,
                    label,
                    NaiveDate::from_ymd_opt(on.0, on.1, on.2).unwrap(),
                    Money::from_minor(minor, Currency::EUR),
                ))
                .unwrap();
        }
        store
            .insert_valuation(&cifra_domain::AssetValuation::new(
                cifra_domain::ValuationKind::Other,
                "Orologio",
                NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
                Money::from_minor(800_000, Currency::EUR),
            ))
            .unwrap();
        let api = Api::new(store, Currency::EUR);
        let credits = api
            .credits(&CreditsRequest {
                as_of: "2026-11-30".into(),
            })
            .unwrap();
        assert!(!credits.empty);
        assert_eq!(credits.totals.current.minor, 300_000);
        assert_eq!(credits.totals.initial.minor, 700_000);
        assert_eq!(credits.totals.change.minor, -400_000);
        let wealth = api.wealth(date).unwrap();
        // `other_assets` (PAT-1) = crediti attuali (300.000) + bene Other
        // (800.000); la parte Receivable coincide con il totale PAT-8.
        assert_eq!(wealth.net_worth.other_assets.minor, 1_100_000);
        assert_eq!(
            credits.totals.current.minor,
            wealth.net_worth.other_assets.minor - 800_000
        );
    }

    fn decumulation_request_for_test() -> DecumulationRequest {
        DecumulationRequest {
            as_of: "2026-11-30".into(),
            liquid: Some("30000".into()),
            invested: Some("240000".into()),
            pension: Some("30000".into()),
            annual_expenses: "24000".into(),
            pension_monthly: Some("1500".into()),
            pension_start_year: Some(6),
            net_return_percent: "4".into(),
            inflation_percent: "2".into(),
            horizon_years: 30,
            guard_high_percent: "6".into(),
            guard_low_percent: "3".into(),
            cut_percent: "10".into(),
            boost_percent: "10".into(),
            order: vec!["liquid".into(), "invested".into(), "pension".into()],
            annuity_rate_percent: Some("5".into()),
            current_age: None,
        }
    }

    /// PIA-6 — il golden §3.1 (verificato in Python) passa dall'API con
    /// i comparti espliciti; le ipotesi effettive sono restituite.
    #[test]
    fn decumulation_matches_golden_a_via_api() {
        let api = Api::new(
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([91_u8; 32])).unwrap(),
            Currency::EUR,
        );
        let plan = api.decumulation(&decumulation_request_for_test()).unwrap();
        assert!(!plan.empty);
        assert_eq!(plan.years.len(), 30);
        assert_eq!(plan.years[0].effective_spending.minor, 2_160_000);
        assert_eq!(plan.years[0].end.minor, 29_040_000);
        assert_eq!(plan.years[5].pension.minor, 1_987_345);
        assert_eq!(plan.years[5].need.minor, 397_470);
        assert_eq!(plan.years[29].end.minor, 44_516_388);
        assert_eq!(plan.totals.final_capital.minor, 44_516_388);
        assert_eq!(plan.totals.withdrawal_total.minor, 23_971_779);
        assert_eq!(plan.totals.average_withdrawal.minor, 799_059);
        assert_eq!(plan.totals.depletion_year, None);
        assert_eq!(plan.totals.guard_high_years, 30);
        let annuity = plan.annuity.as_ref().unwrap();
        assert_eq!(annuity.annual_annuity.minor, 1_500_000);
        assert_eq!(annuity.years_covered, 30);
        assert_eq!(plan.assumptions.liquid.minor, 3_000_000);
        assert_eq!(plan.assumptions.invested.minor, 24_000_000);
        assert_eq!(plan.assumptions.pension.minor, 3_000_000);
        assert_eq!(plan.assumptions.net_worth.minor, 0);
        // Archivio vuoto ma comparti espliciti: i comparti superano il
        // patrimonio netto e lo si dichiara.
        assert!(plan
            .missing
            .iter()
            .any(|line| line.contains("superano il patrimonio netto")));
        assert!(plan.rule.contains("soglie di guardia"));
    }

    /// PIA-6, E1 — con i comparti assenti, liquidità e investimenti
    /// vengono dal patrimonio netto e la previdenza dai totali di PAT-5;
    /// la parte non prelevabile è dichiarata con l'importo.
    #[test]
    fn decumulation_defaults_come_from_vault() {
        let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([92_u8; 32])).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        for (kind, label, minor) in [
            (
                cifra_domain::ValuationKind::Property,
                "Casa di proprietà",
                28_500_000,
            ),
            (
                cifra_domain::ValuationKind::Vehicle,
                "Auto familiare",
                1_450_000,
            ),
            (cifra_domain::ValuationKind::Tfr, "TFR maturato", 1_800_000),
        ] {
            store
                .insert_valuation(&cifra_domain::AssetValuation::new(
                    kind,
                    label,
                    date,
                    Money::from_minor(minor, Currency::EUR),
                ))
                .unwrap();
        }
        let api = Api::new(store, Currency::EUR);
        let mut request = decumulation_request_for_test();
        request.liquid = None;
        request.invested = None;
        request.pension = None;
        request.pension_monthly = None;
        request.pension_start_year = None;
        let plan = api.decumulation(&request).unwrap();
        assert_eq!(plan.assumptions.liquid.minor, 0);
        assert_eq!(plan.assumptions.invested.minor, 0);
        // Previdenza: il TFR corrente (PAT-5).
        assert_eq!(plan.assumptions.pension.minor, 1_800_000);
        // Patrimonio netto: Casa + Auto + TFR = 317.500,00 €.
        assert_eq!(plan.assumptions.net_worth.minor, 31_750_000);
        // Non prelevabile: 317.500 − 18.000 = 299.500,00 €.
        assert_eq!(plan.assumptions.non_withdrawable.minor, 29_950_000);
        assert!(plan
            .missing
            .iter()
            .any(|line| line.contains("299.500,00") && line.contains("non prelevabile")));
        // Senza `fire_config` la pensione è assente e lo si dichiara.
        assert!(plan
            .missing
            .iter()
            .any(|line| line.contains("Pensione pubblica stimata non inserita")));
        assert_eq!(plan.totals.pension_total.minor, 0);
    }

    /// Configurazione FIRE di prova (copia di `fire_request_for_test` di
    /// `mod tests`, non visibile da questo modulo): 1.000 €/mese di
    /// pensione da 67 anni, età corrente 40.
    fn fire_config_with_pension() -> FireMonteCarloRequest {
        FireMonteCarloRequest {
            current_age: 40,
            independence_age: 60,
            final_age: 90,
            initial: "300000".into(),
            annual_contribution: "12000".into(),
            annual_expenses: "24000".into(),
            pension_monthly: "1000".into(),
            pension_age: 67,
            buffer_years: 1,
            equity_share_percent: "70".into(),
            cost_basis_percent: "80".into(),
            capital_gain_tax_percent: "26".into(),
            annual_wealth_tax_percent: "0,2".into(),
            withdrawal_fee_percent: "0,2".into(),
            pension_tax_percent: "0".into(),
            inflation_percent: "2".into(),
            expected_equity_return_percent: "7".into(),
            equity_volatility_percent: "15".into(),
            expected_bond_return_percent: "3".into(),
            bond_volatility_percent: "5".into(),
            withdrawal_rate_percent: "4".into(),
            scenarios: 250,
            seed: 7,
        }
    }

    /// PIA-6, E3 — con `fire_config`, pensione mensile e anno di inizio
    /// (età pensione − età corrente) sono precompilati da lì.
    #[test]
    fn decumulation_pension_default_comes_from_fire_config() {
        let mut api = Api::new(
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([93_u8; 32])).unwrap(),
            Currency::EUR,
        );
        api.set_fire_config(&fire_config_with_pension()).unwrap();
        let mut request = decumulation_request_for_test();
        request.pension_monthly = None;
        request.pension_start_year = None;
        let plan = api.decumulation(&request).unwrap();
        // `fire_request_for_test`: 1.000 €/mese, età 67 − 40 = anno 27.
        assert_eq!(plan.assumptions.pension_monthly.minor, 100_000);
        assert_eq!(plan.assumptions.pension_start_year, Some(27));
        assert_eq!(plan.years[25].pension.minor, 0);
        assert!(plan.years[26].pension.minor > 0);
        assert!(plan.totals.pension_total.minor > 0);
    }

    /// PIA-6 — ordine di prelievo non valido: comparto sconosciuto,
    /// comparto ripetuto o elenco incompleto.
    #[test]
    fn decumulation_rejects_invalid_order() {
        let api = Api::new(
            Store::in_memory(cifra_crypto::SecretKey::from_bytes([94_u8; 32])).unwrap(),
            Currency::EUR,
        );
        let mut request = decumulation_request_for_test();
        request.order = vec!["cash".into(), "invested".into(), "pension".into()];
        assert!(api.decumulation(&request).is_err());
        let mut request = decumulation_request_for_test();
        request.order = vec!["liquid".into(), "liquid".into(), "pension".into()];
        assert!(api.decumulation(&request).is_err());
        let mut request = decumulation_request_for_test();
        request.order = vec!["liquid".into(), "invested".into()];
        assert!(api.decumulation(&request).is_err());
    }

    fn mortgage_request_for_test() -> MortgageSimulatorRequest {
        MortgageSimulatorRequest {
            as_of: "2026-11-30".into(),
            loan_id: None,
            prepay_amount: Some("20000".into()),
            prepay_mode: Some("duration".into()),
            subrogation_rate_percent: Some("2,4".into()),
            subrogation_months: Some(216),
            subrogation_costs: Some("1500".into()),
            new_rate_percent: None,
            expected_return_percent: Some("4".into()),
        }
    }

    /// PIA-7 — il golden A §3.1 (verificato in Python) passa dall'API sul
    /// debito del demo; il piano residuo è quello di PAT-6.
    #[test]
    fn mortgage_simulator_matches_golden_a_via_api() {
        let api = demo_api();
        let report = api
            .mortgage_simulator(&mortgage_request_for_test())
            .unwrap();
        assert!(!report.empty);
        assert_eq!(report.loan_name.as_deref(), Some("Mutuo casa"));
        assert_eq!(report.scenarios.len(), 4);
        let by_kind = |kind: &str| {
            report
                .scenarios
                .iter()
                .find(|item| item.kind == kind)
                .unwrap_or_else(|| panic!("scenario {kind} assente"))
        };
        let base = by_kind("base");
        assert_eq!(base.payment.minor, 101_639);
        assert_eq!(base.months, 216);
        assert_eq!(base.interest_remaining.minor, 5_281_723);
        assert_eq!(base.total_due.minor, 21_954_126);
        let partial = by_kind("partial");
        assert_eq!(partial.months, 183);
        assert_eq!(partial.saving.minor, 1_403_432);
        assert_eq!(partial.months_saved, 33);
        let full = by_kind("full");
        assert_eq!(full.saving.minor, 5_281_723);
        assert_eq!(full.months, 0);
        let sub = by_kind("subrogation");
        assert_eq!(sub.payment.minor, 95_132);
        assert_eq!(sub.saving.minor, 1_255_579);
        assert_eq!(sub.breakeven_month, Some(24));
        let invest = report.invest.as_ref().unwrap();
        assert_eq!(invest.future_value.minor, 4_103_950);
        assert_eq!(invest.gain.minor, 2_103_950);
        assert_eq!(invest.outcome, "investire");
        assert_eq!(report.schedule.len(), 240);
        assert_eq!(report.total_installments, 240);
        assert!(!report.truncated);
        assert_eq!(report.schedule[23].balance.minor, 16_672_403);
        assert!(report.schedule[23].paid);
        assert!(!report.schedule[24].paid);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Tasse e penali non calcolate")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("rendimento atteso è un'ipotesi")));
        assert_eq!(report.assumptions.expected_return_percent, "4");
    }

    /// PIA-7 — senza importo da estinguere non ci sono scenari di
    /// estinzione né confronto «investire»; senza TAN non ci sono
    /// surroga né tasso variabile.
    #[test]
    fn mortgage_simulator_without_optional_scenarios() {
        let api = demo_api();
        let mut request = mortgage_request_for_test();
        request.prepay_amount = None;
        request.subrogation_rate_percent = None;
        let report = api.mortgage_simulator(&request).unwrap();
        assert_eq!(report.scenarios.len(), 1);
        assert_eq!(report.scenarios[0].kind, "base");
        assert!(report.invest.is_none());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Surroga non simulata")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Tasso variabile non simulato")));
    }

    /// PIA-7 — archivio vuoto e debito estinto dichiarano il vuoto.
    #[test]
    fn mortgage_simulator_is_empty_without_loans() {
        let api = empty_api();
        let report = api
            .mortgage_simulator(&mortgage_request_for_test())
            .unwrap();
        assert!(report.empty);
        assert!(report.scenarios.is_empty());
        assert!(report.invest.is_none());
        assert!(report.schedule.is_empty());
        assert!(report.loan_id.is_none());

        let api = demo_api();
        let mut request = mortgage_request_for_test();
        request.as_of = "2044-12-01".into();
        let closed = api.mortgage_simulator(&request).unwrap();
        assert!(closed.empty);
        assert!(closed.scenarios.is_empty());
    }

    /// PIA-7 — parametri impossibili sono errori della richiesta.
    #[test]
    fn mortgage_simulator_rejects_bad_parameters() {
        let api = demo_api();
        let mut request = mortgage_request_for_test();
        request.prepay_amount = Some("166724,03".into());
        assert!(api.mortgage_simulator(&request).is_err());
        let mut request = mortgage_request_for_test();
        request.subrogation_rate_percent = Some("0".into());
        assert!(api.mortgage_simulator(&request).is_err());
        let mut request = mortgage_request_for_test();
        request.new_rate_percent = Some("150".into());
        assert!(api.mortgage_simulator(&request).is_err());
        let mut request = mortgage_request_for_test();
        request.subrogation_months = Some(0);
        assert!(api.mortgage_simulator(&request).is_err());
        let mut request = mortgage_request_for_test();
        request.loan_id = Some("debito-inesistente".into());
        assert!(api.mortgage_simulator(&request).is_err());
    }
}
