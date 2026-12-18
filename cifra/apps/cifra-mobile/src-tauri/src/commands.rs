//! Comandi Tauri. Nessuna logica duplicata: ogni comando chiama
//! `cifra-mobile-core` e restituisce dati pronti per il webview.
//!
//! Il webview non riceve mai chiavi private: solo la chiave pubblica (che non
//! è un segreto), gli eventi decifrati mentre il vault è aperto e i messaggi
//! d'errore.

use chrono::NaiveDate;
use cifra_mobile_core::analytics::{
    self, BondLadderInput, BondLadderResult, FireInput, FireResult, MonteCarloInput,
    MonteCarloResult, MortgageInput, MortgageResult,
};
use cifra_mobile_core::investments::{
    self, AllocationReportDto, AnnualTaxDto, LotsRegisterDto, PerformanceReportDto,
    PortfolioRegisterDto, RealizedDto, RebalanceDto, SecurityOperationInput, SecurityOperationsDto,
    SellSimulatorDto,
};
use cifra_mobile_core::ledger::{
    self, AccountView, BudgetView, CategoryView, MonthView, SummaryView, TransactionInput,
    TransactionView, TrendPoint,
};
use cifra_mobile_core::planning::{
    self, DecumulationInput, DecumulationResult, DisposalInput, DisposalResult, GrowthInput,
    GrowthResult, LifeLineInput, LifeLineResult, PensionInput, PensionResult, ScenarioInput,
    ScenarioResult, TaxInput, TaxResult,
};
use cifra_mobile_core::portfolio::{
    self, BacktestInput, BacktestResult, CoverageInput, CoverageResult, CreditsInput,
    CreditsResult, CurrencyInputDto, CurrencyResult, DebtInputDto, DebtResult, DtiInput, DtiResult,
    MifidInput, MifidResult, PayoffInput, PayoffResultDto, PortfolioInput, PortfolioResult,
    PropertyInput, PropertyResult, RentBuyInput, RentBuyResult, ReturnsInput, ReturnsResult,
    SalaryInput, SalaryResult, VehicleInput, VehicleResult,
};
use cifra_mobile_core::quotes;
use cifra_mobile_core::scriptable::{self, ScriptableServer};
use cifra_mobile_core::transfer::{self, PairingServer};
use cifra_mobile_core::widget;
use cifra_mobile_core::{CaptureEvent, CaptureSource, EventState, MobileVault};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

/// Stato dell'app: percorsi e vault aperto (o `None` se chiuso).
pub struct AppState {
    pub base: PathBuf,
    pub shared: PathBuf,
    /// Condiviso con il server Scriptable, che calcola i numeri a ogni
    /// richiesta dallo stesso archivio aperto (mai da una copia su disco).
    pub vault: Arc<Mutex<Option<MobileVault>>>,
    /// Server di pairing attivo (uno alla volta), chiuso quando cade.
    pub sync: Mutex<Option<PairingServer>>,
    /// Server in sola lettura per Scriptable (iOS), attivo solo con consenso.
    pub scriptable: Mutex<Option<ScriptableServer>>,
    /// Bundle verificato in attesa della conferma esplicita dell'utente.
    /// Resta in memoria e si azzera all'uscita di scope o al blocco.
    pub pending_import: Mutex<Option<transfer::PreparedImport>>,
}

impl AppState {
    pub fn new(base: PathBuf, shared: PathBuf) -> Self {
        Self {
            base,
            shared,
            vault: Arc::new(Mutex::new(None)),
            sync: Mutex::new(None),
            scriptable: Mutex::new(None),
            pending_import: Mutex::new(None),
        }
    }

    pub fn vault_file(&self) -> PathBuf {
        self.base.join("cifra.cifra")
    }

    pub fn keys_file(&self) -> PathBuf {
        let mut name = self.vault_file().into_os_string();
        name.push(".keys");
        PathBuf::from(name)
    }
}

fn with_vault<T>(
    state: &AppState,
    read: impl FnOnce(&MobileVault) -> Result<T, String>,
) -> Result<T, String> {
    let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let vault = slot.as_ref().ok_or("vault chiuso")?;
    read(vault)
}

fn with_vault_mut<T>(
    state: &AppState,
    write: impl FnOnce(&mut MobileVault) -> Result<T, String>,
) -> Result<T, String> {
    let mut slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let vault = slot.as_mut().ok_or("vault chiuso")?;
    let value = write(vault)?;
    vault.save().map_err(|error| error.to_string())?;
    // Ogni scrittura riallinea i widget: la liquidità cambia subito, il
    // portafoglio pure. Se il file non si scrive, la modifica resta valida.
    refresh_widgets(state, vault);
    Ok(value)
}

/// Riscrive lo snapshot dei widget con i dati appena salvati. Non restituisce
/// errori: un widget vecchio non deve far fallire un movimento.
fn refresh_widgets(state: &AppState, vault: &MobileVault) {
    let dir = widget::base_dir(&state.base);
    let today = chrono::Local::now().date_naive();
    let _ = widget::write_in(&dir, vault.api(), today);
}

fn date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d")
        .map_err(|_| "data non valida: usa AAAA-MM-GG".to_string())
}

#[derive(Debug, Serialize)]
pub struct VaultStatus {
    pub exists: bool,
    pub unlocked: bool,
    pub path: String,
    pub capture_public: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct QueueView {
    pub events: Vec<EventView>,
    pub issues: Vec<IssueView>,
}

#[derive(Debug, Serialize)]
pub struct EventView {
    pub id: String,
    pub amount_minor: i64,
    pub currency: String,
    pub merchant: Option<String>,
    pub source: String,
    pub state: String,
    pub occurred_at: String,
}

#[derive(Debug, Serialize)]
pub struct IssueView {
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct CaptureInput {
    /// Importo in unità minime; negativo per una uscita.
    pub amount_minor: i64,
    pub currency: String,
    pub merchant: Option<String>,
    /// `widget_quick`, `widget_favorite`, `text`, `voice`, `receipt`, `share`,
    /// `import`, `watch`.
    pub source: String,
    /// Vero se l'utente ha già confermato la schermata di cattura.
    pub final_now: bool,
}

fn parse_source(text: &str) -> Result<CaptureSource, String> {
    let value = serde_json::Value::String(text.to_string());
    serde_json::from_value(value).map_err(|_| format!("sorgente sconosciuta: {text}"))
}

fn source_name(source: CaptureSource) -> &'static str {
    match source {
        CaptureSource::WidgetQuick => "widget_quick",
        CaptureSource::WidgetFavorite => "widget_favorite",
        CaptureSource::Text => "text",
        CaptureSource::Voice => "voice",
        CaptureSource::Receipt => "receipt",
        CaptureSource::Share => "share",
        CaptureSource::Import => "import",
        CaptureSource::Watch => "watch",
    }
}

fn state_name(state: EventState) -> &'static str {
    match state {
        EventState::Provisional => "provisional",
        EventState::Final => "final",
    }
}

#[tauri::command]
pub fn vault_exists(state: State<'_, AppState>) -> bool {
    state.vault_file().exists()
}

#[tauri::command]
pub fn vault_path(state: State<'_, AppState>) -> String {
    state.vault_file().display().to_string()
}

/// Crea il vault e restituisce la chiave di recupero da mostrare all'utente.
#[tauri::command]
pub fn create_vault(state: State<'_, AppState>, password: String) -> Result<String, String> {
    let path = state.vault_file();
    let (mut vault, recovery) =
        MobileVault::create(&path, &password).map_err(|error| error.to_string())?;
    vault
        .write_capture_public(&state.shared)
        .map_err(|error| error.to_string())?;
    if ledger::ensure_defaults(vault.store_mut()).map_err(|error| error.to_string())? {
        vault.save().map_err(|error| error.to_string())?;
    }
    *state.vault.lock().map_err(|_| "stato bloccato")? = Some(vault);
    *state.pending_import.lock().map_err(|_| "stato bloccato")? = None;
    ensure_scriptable(&state)?;
    {
        let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        if let Some(vault) = slot.as_ref() {
            refresh_widgets(&state, vault);
        }
    }
    Ok(recovery)
}

#[tauri::command]
pub fn unlock_vault(state: State<'_, AppState>, password: String) -> Result<(), String> {
    let path = state.vault_file();
    let mut vault = MobileVault::open(&path, &password).map_err(|error| error.to_string())?;
    vault
        .write_capture_public(&state.shared)
        .map_err(|error| error.to_string())?;
    if ledger::ensure_defaults(vault.store_mut()).map_err(|error| error.to_string())? {
        vault.save().map_err(|error| error.to_string())?;
    }
    *state.vault.lock().map_err(|_| "stato bloccato")? = Some(vault);
    *state.pending_import.lock().map_err(|_| "stato bloccato")? = None;
    ensure_scriptable(&state)?;
    {
        let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        if let Some(vault) = slot.as_ref() {
            refresh_widgets(&state, vault);
        }
    }
    Ok(())
}

/// Verifica la password dell'archivio aperto senza cambiare lo stato.
/// Serve ad attivare lo sblocco rapido solo con la password giusta.
#[tauri::command]
pub fn verify_vault_password(
    state: State<'_, AppState>,
    password: String,
) -> Result<bool, String> {
    let path = state.vault_file();
    Ok(MobileVault::open(&path, password.as_str()).is_ok())
}

#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        *slot = None;
    }
    // Il server Scriptable si ferma con l'archivio: nessun dato in memoria
    // dietro un archivio chiuso. Anche il bundle in attesa di conferma si
    // azzera.
    *state.scriptable.lock().map_err(|_| "stato bloccato")? = None;
    *state.pending_import.lock().map_err(|_| "stato bloccato")? = None;
    Ok(())
}

#[tauri::command]
pub fn capture_public_key(state: State<'_, AppState>) -> Result<String, String> {
    let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let vault = slot.as_ref().ok_or("vault chiuso")?;
    let bytes = vault.capture_public().encode();
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Mette in coda un evento cifrato con la chiave pubblica del vault aperto.
#[tauri::command]
pub fn enqueue_event(state: State<'_, AppState>, input: CaptureInput) -> Result<(), String> {
    let source = parse_source(&input.source)?;
    let mut event = CaptureEvent::new(input.amount_minor, input.currency, source)
        .map_err(|error| error.to_string())?;
    if let Some(merchant) = input.merchant {
        event = event.with_merchant(merchant);
    }
    if input.final_now {
        event.state = EventState::Final;
    }
    let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let vault = slot.as_ref().ok_or("vault chiuso")?;
    cifra_mobile_core::queue::enqueue(&state.shared, &vault.capture_public(), &event)
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// Eventi in coda, con i file che non si riescono a leggere (manomessi).
#[tauri::command]
pub fn pending_events(state: State<'_, AppState>) -> Result<QueueView, String> {
    let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let vault = slot.as_ref().ok_or("vault chiuso")?;
    let (events, issues) = vault
        .pending(&state.shared)
        .map_err(|error| error.to_string())?;
    Ok(QueueView {
        events: events
            .into_iter()
            .map(|queued| EventView {
                id: queued.id,
                amount_minor: queued.event.amount_minor,
                currency: queued.event.currency,
                merchant: queued.event.merchant,
                source: source_name(queued.event.source).to_string(),
                state: state_name(queued.event.state).to_string(),
                occurred_at: queued.event.occurred_at.to_rfc3339(),
            })
            .collect(),
        issues: issues
            .into_iter()
            .map(|issue| IssueView {
                file: issue
                    .path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                reason: issue.reason,
            })
            .collect(),
    })
}

/// Conferma un evento: va chiamato **dopo** che l'evento è stato applicato
/// all'archivio. Il file sparisce solo ora.
#[tauri::command]
pub fn ack_event(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let vault = slot.as_ref().ok_or("vault chiuso")?;
    vault
        .ack_id(&state.shared, &id)
        .map_err(|error| error.to_string())
}

/// Interpreta una frase con la grammatica locale del core (nessuna rete).
#[tauri::command]
pub fn parse_text(text: String) -> Result<cifra_mobile_core::ParsedCapture, String> {
    cifra_mobile_core::grammar::parse_text_now(&text, "EUR").map_err(|error| error.to_string())
}

/// Stato del vault per la schermata iniziale.
#[tauri::command]
pub fn vault_status(state: State<'_, AppState>) -> Result<VaultStatus, String> {
    let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
    let public = slot
        .as_ref()
        .map(|vault| hex(&vault.capture_public().encode()));
    Ok(VaultStatus {
        exists: state.vault_file().exists(),
        unlocked: slot.is_some(),
        path: state.vault_file().display().to_string(),
        capture_public: public,
    })
}

/* ---------- registro (conti, movimenti, categorie, budget) ---------- */

#[tauri::command]
pub fn ledger_accounts(state: State<'_, AppState>) -> Result<Vec<AccountView>, String> {
    with_vault(&state, |vault| {
        ledger::accounts(vault.store()).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_account_add(
    state: State<'_, AppState>,
    name: String,
    opening_minor: i64,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::add_account(vault.store_mut(), &name, opening_minor)
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_account_rename(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::rename_account(vault.store_mut(), &id, &name).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_account_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::delete_account(vault.store_mut(), &id).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_categories(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Vec<CategoryView>, String> {
    let from = date(&from)?;
    let to = date(&to)?;
    with_vault(&state, |vault| {
        ledger::categories(vault.store(), from, to).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_category_add(
    state: State<'_, AppState>,
    name: String,
    kind: String,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::add_category(vault.store_mut(), &name, &kind).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_category_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::delete_category(vault.store_mut(), &id).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_month(
    state: State<'_, AppState>,
    from: String,
    to: String,
    search: Option<String>,
    account_id: Option<String>,
) -> Result<MonthView, String> {
    let from = date(&from)?;
    let to = date(&to)?;
    with_vault(&state, |vault| {
        ledger::month_view(
            vault.store(),
            from,
            to,
            search.as_deref(),
            account_id.as_deref(),
        )
        .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_search(
    state: State<'_, AppState>,
    query: String,
    account_id: Option<String>,
) -> Result<Vec<TransactionView>, String> {
    with_vault(&state, |vault| {
        ledger::search_transactions(vault.store(), &query, account_id.as_deref())
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_transactions(
    state: State<'_, AppState>,
    from: String,
    to: String,
    search: Option<String>,
    account_id: Option<String>,
) -> Result<Vec<TransactionView>, String> {
    let from = date(&from)?;
    let to = date(&to)?;
    with_vault(&state, |vault| {
        ledger::transactions(
            vault.store(),
            from,
            to,
            search.as_deref(),
            account_id.as_deref(),
        )
        .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_transaction_add(
    state: State<'_, AppState>,
    input: TransactionInput,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::add_transaction(vault.store_mut(), &input).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_transaction_import(
    state: State<'_, AppState>,
    inputs: Vec<TransactionInput>,
) -> Result<usize, String> {
    with_vault_mut(&state, |vault| {
        ledger::import_transactions(vault.store_mut(), &inputs).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_transaction_update(
    state: State<'_, AppState>,
    id: String,
    input: TransactionInput,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::update_transaction(vault.store_mut(), &id, &input)
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_transaction_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::delete_transaction(vault.store_mut(), &id).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_summary(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<SummaryView, String> {
    let from = date(&from)?;
    let to = date(&to)?;
    with_vault(&state, |vault| {
        ledger::summary(vault.store(), from, to).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_trend(state: State<'_, AppState>, months: u32) -> Result<Vec<TrendPoint>, String> {
    with_vault(&state, |vault| {
        ledger::trend(vault.store(), months).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_budgets(
    state: State<'_, AppState>,
    month: String,
) -> Result<Vec<BudgetView>, String> {
    with_vault(&state, |vault| {
        ledger::budgets_for_month(vault.store(), &month).map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn ledger_budget_set(
    state: State<'_, AppState>,
    category_id: String,
    month: String,
    amount_minor: i64,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        ledger::set_budget(vault.store_mut(), &category_id, &month, amount_minor)
            .map_err(|error| error.to_string())
    })
}

/* ---------- analisi e pianificazione (stessi motori del desktop) ---------- */

#[tauri::command]
pub fn analytics_fire(input: FireInput) -> Result<FireResult, String> {
    analytics::fire(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_montecarlo(input: MonteCarloInput) -> Result<MonteCarloResult, String> {
    analytics::montecarlo(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_bond_ladder(input: BondLadderInput) -> Result<BondLadderResult, String> {
    analytics::bond_ladder(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_mortgage(input: MortgageInput) -> Result<MortgageResult, String> {
    analytics::mortgage(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_growth(input: GrowthInput) -> Result<GrowthResult, String> {
    planning::growth(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_pension(input: PensionInput) -> Result<PensionResult, String> {
    planning::pension(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_lifeline(input: LifeLineInput) -> Result<LifeLineResult, String> {
    planning::lifeline(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_scenario(input: ScenarioInput) -> Result<ScenarioResult, String> {
    planning::scenario(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_decumulation(input: DecumulationInput) -> Result<DecumulationResult, String> {
    planning::decumulation(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_disposal(input: DisposalInput) -> Result<DisposalResult, String> {
    planning::disposal(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_taxes(input: TaxInput) -> Result<TaxResult, String> {
    planning::taxes(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_property(input: PropertyInput) -> Result<PropertyResult, String> {
    portfolio::property(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_vehicles(input: VehicleInput) -> Result<VehicleResult, String> {
    portfolio::vehicles(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_credits(input: CreditsInput) -> Result<CreditsResult, String> {
    portfolio::credits(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_portfolio(input: PortfolioInput) -> Result<PortfolioResult, String> {
    portfolio::portfolio(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_returns(input: ReturnsInput) -> Result<ReturnsResult, String> {
    portfolio::returns(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_salary(input: SalaryInput) -> Result<SalaryResult, String> {
    portfolio::salary(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_rentbuy(input: RentBuyInput) -> Result<RentBuyResult, String> {
    portfolio::rentbuy(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_dti(input: DtiInput) -> Result<DtiResult, String> {
    portfolio::dti(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_payoff(input: PayoffInput) -> Result<PayoffResultDto, String> {
    portfolio::payoff(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_coverage(input: CoverageInput) -> Result<CoverageResult, String> {
    portfolio::coverage(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_mifid(input: MifidInput) -> Result<MifidResult, String> {
    portfolio::mifid(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_backtest(input: BacktestInput) -> Result<BacktestResult, String> {
    portfolio::backtest(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_currency(input: CurrencyInputDto) -> Result<CurrencyResult, String> {
    portfolio::currency(&input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn analytics_debt(input: DebtInputDto) -> Result<DebtResult, String> {
    portfolio::debt(&input).map_err(|error| error.to_string())
}

/* ---------- investimenti (stessi motori del desktop) ---------- */

#[derive(Debug, Serialize)]
pub struct InvestAccountView {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct TargetInput {
    pub label: String,
    pub weight: String,
}

#[tauri::command]
pub fn investments_accounts(state: State<'_, AppState>) -> Result<Vec<InvestAccountView>, String> {
    with_vault(&state, |vault| {
        investments::accounts(vault.api())
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, kind)| InvestAccountView { id, name, kind })
                    .collect()
            })
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn investments_overview(
    state: State<'_, AppState>,
    as_of: String,
    account_id: Option<String>,
    kind: Option<String>,
) -> Result<PortfolioRegisterDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| {
        investments::overview(vault.api(), as_of, account_id.as_deref(), kind.as_deref())
    })
}

#[tauri::command]
pub fn investments_operations(
    state: State<'_, AppState>,
    from: String,
    to: String,
    kind: Option<String>,
    security_id: Option<String>,
) -> Result<SecurityOperationsDto, String> {
    let from = investments::parse_date(&from)?;
    let to = investments::parse_date(&to)?;
    with_vault(&state, |vault| {
        investments::operations(
            vault.api(),
            from,
            to,
            kind.as_deref(),
            security_id.as_deref(),
        )
    })
}

#[tauri::command]
pub fn investments_lots(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<LotsRegisterDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| investments::lots(vault.api(), as_of))
}

#[tauri::command]
pub fn investments_allocation(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<AllocationReportDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| investments::allocation(vault.api(), as_of))
}

#[tauri::command]
pub fn investments_rebalance(
    state: State<'_, AppState>,
    as_of: String,
    contribution_minor: i64,
) -> Result<RebalanceDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| {
        investments::rebalance(vault.api(), as_of, contribution_minor)
    })
}

#[tauri::command]
pub fn investments_targets_set(
    state: State<'_, AppState>,
    as_of: String,
    contribution_minor: i64,
    targets: Vec<TargetInput>,
) -> Result<RebalanceDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    let targets = targets
        .into_iter()
        .map(|target| (target.label, target.weight))
        .collect();
    with_vault_mut(&state, |vault| {
        investments::targets_set(vault.api_mut(), as_of, contribution_minor, targets)
    })
}

#[tauri::command]
pub fn investments_performance(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<PerformanceReportDto, String> {
    let from = investments::parse_date(&from)?;
    let to = investments::parse_date(&to)?;
    with_vault(&state, |vault| {
        investments::performance(vault.api(), from, to)
    })
}

#[tauri::command]
pub fn investments_realized(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<RealizedDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| investments::realized(vault.api(), as_of))
}

#[tauri::command]
pub fn investments_annual_tax(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<AnnualTaxDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| investments::annual_tax(vault.api(), as_of))
}

#[tauri::command]
pub fn investments_sell_today(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<SellSimulatorDto, String> {
    let as_of = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| investments::sell_today(vault.api(), as_of))
}

#[tauri::command]
pub fn investments_security_add(
    state: State<'_, AppState>,
    name: String,
    kind: String,
    currency: String,
    ticker: Option<String>,
    isin: Option<String>,
    asset_class: Option<String>,
) -> Result<String, String> {
    with_vault_mut(&state, |vault| {
        investments::security_add(
            vault.api_mut(),
            &name,
            &kind,
            &currency,
            ticker.as_deref(),
            isin.as_deref(),
            asset_class.as_deref(),
        )
    })
}

#[tauri::command]
pub fn investments_price_add(
    state: State<'_, AppState>,
    security_id: String,
    on: String,
    value: String,
) -> Result<(), String> {
    let on = investments::parse_date(&on)?;
    with_vault_mut(&state, |vault| {
        investments::price_add(vault.api_mut(), &security_id, on, &value)
    })
}

#[tauri::command]
pub fn investments_operation_add(
    state: State<'_, AppState>,
    input: SecurityOperationInput,
) -> Result<(), String> {
    with_vault_mut(&state, |vault| {
        investments::operation_add(vault.api_mut(), &input)
    })
}

#[tauri::command]
pub fn investments_security_account_add(
    state: State<'_, AppState>,
    name: String,
) -> Result<String, String> {
    with_vault_mut(&state, |vault| {
        investments::security_account_add(vault.api_mut(), &name)
    })
}

/* ---------- widget di sistema e prezzi di mercato ---------- */

/// Scrive lo snapshot dei widget e restituisce gli stessi numeri alla UI.
#[tauri::command]
pub fn widget_snapshot(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<widget::WidgetSnapshot, String> {
    let date = investments::parse_date(&as_of)?;
    let dir = widget::base_dir(&state.base);
    with_vault(&state, |vault| widget::write_in(&dir, vault.api(), date))
}

/// Conti di liquidità con il saldo: selettore del widget piccolo.
#[tauri::command]
pub fn widget_accounts(state: State<'_, AppState>) -> Result<Vec<widget::WidgetAccount>, String> {
    with_vault(&state, |vault| widget::accounts(vault.api()))
}

#[tauri::command]
pub fn widget_selection(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    with_vault(&state, |vault| Ok(widget::selection(vault.api())))
}

#[tauri::command]
pub fn widget_selection_set(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<Vec<String>, String> {
    with_vault(&state, |vault| widget::selection_set(vault.api(), &ids))
}

/* ---------- dati per Scriptable (iOS) ---------- */

#[derive(Debug, Serialize)]
pub struct ScriptableView {
    pub enabled: bool,
    pub running: bool,
    pub level: String,
    pub port: u16,
    pub url: String,
    pub token: String,
    pub requests: u64,
    pub last_request: Option<String>,
}

/// Avvia, ferma o lascia com'è il server Scriptable secondo il consenso
/// salvato. Il server ascolta solo su 127.0.0.1: resta sul telefono.
fn ensure_scriptable(state: &AppState) -> Result<(), String> {
    let (level, preferred) = {
        let mut slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        match slot.as_mut() {
            None => (scriptable::Level::Off, scriptable::DEFAULT_PORT),
            Some(vault) => {
                let level = scriptable::level(vault.api());
                if level != scriptable::Level::Off && scriptable::token(vault.api()).is_empty() {
                    // Archivio vecchio o primo avvio: il token nasce qui.
                    scriptable::ensure_token(vault.api())?;
                    vault.save().map_err(|error| error.to_string())?;
                }
                (level, scriptable::saved_port(vault.api()))
            }
        }
    };

    let mut slot = state.scriptable.lock().map_err(|_| "stato bloccato")?;
    if level == scriptable::Level::Off {
        *slot = None;
        return Ok(());
    }
    if slot.is_some() {
        return Ok(());
    }
    let server = ScriptableServer::start(state.vault.clone(), preferred)?;
    let port = server.port();
    if port != preferred {
        // La porta preferita era occupata: salvo quella vera, così l'URL nel
        // copione resta valido anche al prossimo avvio.
        let mut vault = state.vault.lock().map_err(|_| "stato bloccato")?;
        if let Some(vault) = vault.as_mut() {
            scriptable::save_port(vault.api(), port)?;
            vault.save().map_err(|error| error.to_string())?;
        }
    }
    *slot = Some(server);
    Ok(())
}

fn scriptable_view(state: &AppState) -> Result<ScriptableView, String> {
    let (level, token) = with_vault(state, |vault| {
        Ok((
            scriptable::level(vault.api()),
            scriptable::token(vault.api()),
        ))
    })?;
    let slot = state.scriptable.lock().map_err(|_| "stato bloccato")?;
    let (running, port, requests, last_request) = match slot.as_ref() {
        Some(server) => (
            true,
            server.port(),
            server.stats().requests(),
            server.stats().last_request(),
        ),
        None => (false, 0, 0, None),
    };
    drop(slot);
    Ok(ScriptableView {
        enabled: level != scriptable::Level::Off,
        running,
        level: level.as_str().to_string(),
        port,
        url: if running {
            format!("http://127.0.0.1:{port}/scriptable/v1/snapshot")
        } else {
            String::new()
        },
        token,
        requests,
        last_request,
    })
}

/// Consenso corrente e collegamento da copiare negli script.
#[tauri::command]
pub fn scriptable_status(state: State<'_, AppState>) -> Result<ScriptableView, String> {
    ensure_scriptable(&state)?;
    scriptable_view(&state)
}

/// Cambia il livello: `off`, `totali`, `saldi`, `completo`.
#[tauri::command]
pub fn scriptable_set_level(
    state: State<'_, AppState>,
    level: String,
) -> Result<ScriptableView, String> {
    let parsed = scriptable::Level::parse(&level)?;
    with_vault_mut(&state, |vault| {
        scriptable::set_level(vault.api(), parsed)?;
        if parsed != scriptable::Level::Off {
            scriptable::ensure_token(vault.api())?;
        }
        Ok(())
    })?;
    ensure_scriptable(&state)?;
    scriptable_view(&state)
}

/// Nuovo token: chi ha il vecchio smette di leggere.
#[tauri::command]
pub fn scriptable_rotate_token(state: State<'_, AppState>) -> Result<ScriptableView, String> {
    with_vault_mut(&state, |vault| {
        scriptable::rotate_token(vault.api())?;
        Ok(())
    })?;
    ensure_scriptable(&state)?;
    scriptable_view(&state)
}

/// Consenso di rete per i prezzi: spento di default.
#[tauri::command]
pub fn quotes_consent(state: State<'_, AppState>) -> Result<bool, String> {
    with_vault(&state, |vault| Ok(quotes::consent(vault.api())))
}

#[tauri::command]
pub fn quotes_consent_set(
    state: State<'_, AppState>,
    allowed: bool,
    as_of: String,
) -> Result<bool, String> {
    let date = investments::parse_date(&as_of)?;
    with_vault(&state, |vault| {
        quotes::set_consent(vault.api(), allowed, date)
    })
}

/// Scarica i prezzi (solo con consenso) e riscrive lo snapshot dei widget.
#[tauri::command]
pub fn quotes_refresh(
    state: State<'_, AppState>,
    as_of: String,
) -> Result<quotes::QuoteRefresh, String> {
    let date = investments::parse_date(&as_of)?;
    let report = with_vault_mut(&state, |vault| {
        let cache = state.base.join("yahoo");
        let report = quotes::refresh_with_cache(vault.api_mut(), date, &cache)?;
        vault.save().map_err(|error| error.to_string())?;
        Ok(report)
    })?;
    Ok(report)
}

/* ---------- trasferimento cifrato dell'archivio ---------- */

#[derive(Debug, Serialize)]
pub struct TransferExportView {
    pub file_name: String,
    pub sha256: String,
    pub size_bytes: usize,
    pub data_base64: String,
}

#[derive(Debug, Serialize)]
pub struct TransferImportView {
    pub sha256: String,
    pub size_bytes: usize,
    pub accounts: usize,
    pub documents: usize,
    pub restored: bool,
}

#[derive(Clone, Serialize)]
struct SyncProgress {
    percent: u8,
    label: String,
}

fn emit_sync_progress(app: &AppHandle, percent: u8, label: &str) {
    let _ = app.emit(
        "sync-progress",
        SyncProgress {
            percent,
            label: label.to_string(),
        },
    );
}

#[derive(Debug, Serialize)]
pub struct SyncOfferView {
    pub code: String,
    pub key: String,
    pub host: String,
    pub port: u16,
    pub ttl_seconds: u64,
}

#[derive(Debug, Serialize)]
pub struct TransferPreparedView {
    pub token: String,
    pub sha256: String,
    pub size_bytes: usize,
    pub db_bytes: usize,
    pub keys_bytes: usize,
    pub replaces_existing: bool,
}

#[derive(Debug, Serialize)]
pub struct SyncStatusView {
    pub delivered: bool,
    pub closed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VaultDocumentView {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub kind_label: String,
    pub note: String,
    pub file_name: String,
    pub mime: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct VaultDocumentDownloadView {
    pub id: String,
    pub file_name: String,
    pub mime: String,
    pub size_bytes: usize,
    pub sha256: String,
    pub data_base64: String,
}

const MAX_DOCUMENT_BYTES: u64 = 64 * 1024 * 1024;

impl AppState {
    /// Scarica e verifica il bundle dal pairing, tenendolo in memoria fino
    /// alla conferma esplicita. Non scrive nulla se password o pacchetto non
    /// sono validi.
    pub fn prepare_sync_download(
        &self,
        host: &str,
        port: u16,
        code: Option<&str>,
        key: Option<&str>,
        password: &str,
    ) -> Result<TransferPreparedView, String> {
        let prepared = transfer::prepare_download(host, port, code, key, password)
            .map_err(|error| error.to_string())?;
        stage_import(self, prepared)
    }

    /// Conferma l'importazione in attesa e sostituisce l'archivio locale.
    pub fn confirm_pending_import(&self, token: &str) -> Result<TransferImportView, String> {
        let pending = {
            let mut slot = self
                .pending_import
                .lock()
                .map_err(|_| "stato bloccato")?;
            let Some(pending) = slot.take() else {
                return Err("nessun file in attesa di conferma".into());
            };
            if pending.token() != token {
                *slot = Some(pending);
                return Err("conferma non valida: ricomincia l'importazione".into());
            }
            pending
        };
        install_prepared(self, pending)
    }

    /// Documenti della cassaforte, leggibili solo con l'archivio aperto.
    pub fn documents(&self) -> Result<Vec<VaultDocumentView>, String> {
        with_vault(self, |vault| {
            let rows = vault
                .store()
                .vault_documents()
                .map_err(|error| error.to_string())?;
            Ok(rows
                .into_iter()
                .map(|doc| VaultDocumentView {
                    id: doc.id.to_string(),
                    title: doc.title,
                    kind: doc.kind.key().to_string(),
                    kind_label: doc.kind.label_it().to_string(),
                    note: doc.note,
                    file_name: doc.file_name,
                    mime: doc.mime,
                    size_bytes: doc.size_bytes,
                    sha256: doc.sha256,
                    created_at: doc.created_at.to_string(),
                })
                .collect())
        })
    }

    /// Contenuto in chiaro di un documento, con controllo di dimensione e
    /// impronta rispetto ai metadati della cassaforte.
    pub fn document_download(&self, id: &str) -> Result<VaultDocumentDownloadView, String> {
        with_vault(self, |vault| {
            let doc = vault
                .store()
                .vault_documents()
                .map_err(|error| error.to_string())?
                .into_iter()
                .find(|doc| doc.id.to_string() == id)
                .ok_or_else(|| "documento non trovato".to_string())?;
            if doc.size_bytes > MAX_DOCUMENT_BYTES {
                return Err("documento troppo grande per il download sul telefono".into());
            }
            let content = vault
                .store()
                .vault_content(id)
                .map_err(|error| error.to_string())?
                .ok_or_else(|| "contenuto del documento assente".to_string())?;
            if content.len() as u64 != doc.size_bytes
                || hex(&cifra_crypto::sha256(&content)) != doc.sha256
            {
                return Err("allegato non integro: impronta o dimensione diversa".into());
            }
            Ok(VaultDocumentDownloadView {
                id: doc.id.to_string(),
                file_name: doc.file_name,
                mime: doc.mime,
                size_bytes: content.len(),
                sha256: doc.sha256,
                data_base64: transfer::to_base64(&content),
            })
        })
    }
}

/// Esporta l'archivio intero in un bundle cifrato con la password dello
/// stesso archivio. Il webview riceve il file in base64 e un'impronta.
#[tauri::command]
pub fn transfer_export(
    state: State<'_, AppState>,
    password: String,
) -> Result<TransferExportView, String> {
    {
        let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        slot.as_ref().ok_or("vault chiuso")?;
    }
    let bundle = transfer::export_bundle(state.vault_file(), state.keys_file(), &password)
        .map_err(|error| error.to_string())?;
    let info = transfer::inspect_bundle(&bundle).map_err(|error| error.to_string())?;
    Ok(TransferExportView {
        file_name: transfer::EXPORT_FILE_NAME.to_string(),
        sha256: info.sha256,
        size_bytes: info.size_bytes,
        data_base64: transfer::to_base64(&bundle),
    })
}

fn stage_import(
    state: &AppState,
    prepared: transfer::PreparedImport,
) -> Result<TransferPreparedView, String> {
    let preview = prepared.preview();
    let view = TransferPreparedView {
        token: prepared.token().to_string(),
        sha256: preview.sha256,
        size_bytes: preview.size_bytes,
        db_bytes: preview.db_bytes,
        keys_bytes: preview.keys_bytes,
        replaces_existing: state.vault_file().exists(),
    };
    *state.pending_import.lock().map_err(|_| "stato bloccato")? = Some(prepared);
    Ok(view)
}

/// Verifica un bundle dal webview, lo decifra in memoria e lo tiene in attesa
/// della conferma esplicita. Non scrive nulla sul disco.
#[tauri::command]
pub fn transfer_prepare(
    state: State<'_, AppState>,
    data_base64: String,
    password: String,
) -> Result<TransferPreparedView, String> {
    let bytes = transfer::from_base64(&data_base64).map_err(|error| error.to_string())?;
    let prepared =
        transfer::prepare_import(&bytes, &password).map_err(|error| error.to_string())?;
    stage_import(&state, prepared)
}

/// Scarica dal pairing in rete locale, verifica integrità e cifratura e tiene
/// il bundle in attesa di conferma. Se la rete o il codice non vanno, non
/// modifica né l'archivio né i file. Gira fuori dal thread dell'interfaccia e
/// manda aggiornamenti di avanzamento al webview.
#[tauri::command]
pub async fn sync_prepare(
    app: AppHandle,
    host: String,
    port: u16,
    code: Option<String>,
    key: Option<String>,
    password: String,
) -> Result<TransferPreparedView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_sync_progress(&app, 10, "Connessione al PC…");
        let bundle = transfer::download_bundle_with_key(
            &host,
            port,
            code.as_deref(),
            key.as_deref(),
        )
        .map_err(|error| error.to_string())?;
        emit_sync_progress(&app, 55, "Backup scaricato: verifico impronta e password dell'archivio…");
        let prepared =
            transfer::prepare_import(&bundle, &password).map_err(|error| error.to_string())?;
        emit_sync_progress(&app, 85, "Bundle verificato e decifrato: pronto per la conferma.");
        let state = app.state::<AppState>();
        stage_import(&state, prepared)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Annulla un'importazione in attesa: nessun file viene toccato.
#[tauri::command]
pub fn transfer_cancel(state: State<'_, AppState>, token: String) -> Result<(), String> {
    let mut slot = state.pending_import.lock().map_err(|_| "stato bloccato")?;
    if let Some(pending) = slot.as_ref() {
        if pending.token() == token {
            *slot = None;
            return Ok(());
        }
        return Err("conferma non valida: ricomincia l'importazione".into());
    }
    Ok(())
}

/// Sostituisce l'archivio solo dopo la conferma esplicita dell'utente.
#[tauri::command]
pub async fn transfer_confirm(
    app: AppHandle,
    token: String,
) -> Result<TransferImportView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_sync_progress(&app, 88, "Sostituisco l'archivio sul telefono…");
        let state = app.state::<AppState>();
        let result = state.confirm_pending_import(&token)?;
        emit_sync_progress(&app, 100, "Archivio ripristinato.");
        Ok(result)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn install_prepared(
    state: &AppState,
    prepared: transfer::PreparedImport,
) -> Result<TransferImportView, String> {
    let db = state.vault_file();
    let keys = state.keys_file();
    let password = prepared.password().to_string();
    let preview = prepared.preview();
    // Su Windows non si può sostituire un file aperto: il vault si chiude
    // solo dopo che il bundle è stato verificato.
    {
        let mut slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        *slot = None;
    }
    if let Err(error) = prepared.commit(&db, &keys) {
        // I file vecchi sono intatti: si prova a riaprirli se la password
        // fornita è quella dell'archivio.
        if let Ok(vault) = MobileVault::open(&db, &password) {
            let _ = vault.write_capture_public(&state.shared);
            *state.vault.lock().map_err(|_| "stato bloccato")? = Some(vault);
        }
        return Err(error.to_string());
    }
    // Il bundle decifrato in memoria si azzera subito dopo la scrittura.
    drop(prepared);
    let mut vault = MobileVault::open(&db, &password).map_err(|error| error.to_string())?;
    vault
        .write_capture_public(&state.shared)
        .map_err(|error| error.to_string())?;
    if ledger::ensure_defaults(vault.store_mut()).map_err(|error| error.to_string())? {
        vault.save().map_err(|error| error.to_string())?;
    }
    let accounts = ledger::accounts(vault.store())
        .map_err(|error| error.to_string())?
        .len();
    let documents = vault
        .store()
        .vault_documents()
        .map_err(|error| error.to_string())?
        .len();
    *state.vault.lock().map_err(|_| "stato bloccato")? = Some(vault);
    ensure_scriptable(state)?;
    {
        let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        if let Some(vault) = slot.as_ref() {
            refresh_widgets(state, vault);
        }
    }
    Ok(TransferImportView {
        sha256: preview.sha256,
        size_bytes: preview.size_bytes,
        accounts,
        documents,
        restored: true,
    })
}

/// Prepara il bundle e apre il pairing in rete locale per 3 minuti.
#[tauri::command]
pub fn sync_start(state: State<'_, AppState>, password: String) -> Result<SyncOfferView, String> {
    {
        let slot = state.vault.lock().map_err(|_| "stato bloccato")?;
        slot.as_ref().ok_or("vault chiuso")?;
    }
    let server = PairingServer::start(state.vault_file(), state.keys_file(), &password, None)
        .map_err(|error| error.to_string())?;
    let offer = server.offer().clone();
    *state.sync.lock().map_err(|_| "stato bloccato")? = Some(server);
    Ok(SyncOfferView {
        code: offer.code,
        key: offer.key,
        host: offer.host,
        port: offer.port,
        ttl_seconds: offer.ttl_seconds,
    })
}

#[tauri::command]
pub fn sync_status(state: State<'_, AppState>) -> Result<SyncStatusView, String> {
    let slot = state.sync.lock().map_err(|_| "stato bloccato")?;
    let server = slot.as_ref().ok_or("nessun pairing attivo")?;
    let status = server.status();
    Ok(SyncStatusView {
        delivered: status.delivered,
        closed: status.closed,
        error: status.error,
    })
}

#[tauri::command]
pub fn sync_cancel(state: State<'_, AppState>) -> Result<(), String> {
    *state.sync.lock().map_err(|_| "stato bloccato")? = None;
    Ok(())
}

/// Documenti nella cassaforte dell'archivio aperto.
#[tauri::command]
pub fn vault_documents(state: State<'_, AppState>) -> Result<Vec<VaultDocumentView>, String> {
    state.documents()
}

/// Scarica un documento della cassaforte: il webview non vede mai la DEK.
#[tauri::command]
pub fn vault_document_download(
    state: State<'_, AppState>,
    id: String,
) -> Result<VaultDocumentDownloadView, String> {
    state.document_download(&id)
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
