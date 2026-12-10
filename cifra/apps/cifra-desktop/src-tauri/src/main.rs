//! Guscio desktop: espone l'archivio cifrato all'interfaccia.
//!
//! La password non viene mai salvata: sblocca il portachiavi, deriva la chiave
//! dell'archivio e la tiene solo in memoria per la sessione.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::{NaiveDate, Utc};
use cifra_api::{
    bundle_for, seed_demo, ActivitySummaryDto, ActivitySummaryRequest, AmountParseRequest, Api, AutoLockRequest, BackupExportDto,
    BackupExportRequest, BackupRestoreDto, BackupRestoreRequest, BenchmarkComparisonDto,
    BenchmarkComparisonRequest, BenchmarkDto, BenchmarkImportRequest, BenchmarkYahooRequest,
    BondLadderConfigDto, BondLadderDto, BondLadderPlanDto, BondLadderPlanRequest,
    BondLadderRequest, CashflowDto, CashflowRequest, CategoryRuleDto, ConversionInputDto,
    ConversionOutcomeDto, CounterpartiesOverviewDto, CostsDto, CostsRequest,
    CreateCustomerRequest, CreateCustomerResponse, CreditsDto, CreditsRequest,
    CurrencyStateDto, DebtsDto, DebtsRequest,
    DecumulationDto, DecumulationRequest,
    DemoBundle, DocumentOverviewDto, DocumentsRequest, EnvelopeDeleteRequest, EnvelopeSaveRequest, EnvelopesDto, EnvelopesRequest,
    EvolutionDto, EvolutionRequest, ExportFileDto, FireMonteCarloDto, FireMonteCarloRequest,
    FxFetchResultDto, FxHistoryRequest,
    FxHistoryResultDto, FxRateInputDto, HistoryActionDto, ImportBatchDto, ImportMappingDto,
    ImportPreviewDto, ImportResultDto, ImportUndoResultDto, InsightSettingsDto,
    InsightSilenceRequest, InsightsDto, InsightsRequest, InvoicePayDto, LifeEventDeleteRequest,
    LifeEventSaveRequest, LifeLineDto, LifeLineRequest, MifidAdequacyDto,
    MifidAdequacyRequest, MifidBankHistoryDto, MifidHistoryDto, MifidLiveDto, MifidReportDto,
    MnyPreviewDto, MoneyDto, MonteCarloDto, MonteCarloRequest, MortgageSimulatorDto,
    MortgageSimulatorRequest, NewAccountDto, NewInvoiceDto, OpenItemsOverviewDto,
    NewTransaction,     PasswordChangeRequest, PensionDto, PensionRequest,
    PolicyDeleteRequest, PolicySaveRequest, PriceImportOutcomeDto,
    PriceImportRequest, PriceInputDto, ProfileDto, ProfileHistoryDto, ProfileHistoryRequest,
    ProfileRequest, RiskDto, RiskRequest, PrivacyModeRequest, PropertyAnalysisDto, PropertyAnalysisRequest,
    VaultDeleteRequest, VaultDownloadRequest, VaultDto, VaultFileDto, VaultRequest, VaultSaveRequest,
    ChronologyDayDto, ChronologyDto, ChronologyEntityDto, ChronologyRequest, ChronologyRowDto,
    BacktestDto, BacktestRequest, ClearDeductibleTagRequest, CurrencyDto,
    NetworkConsentRequest, NetworkDto, NetworkRequest,
    DeductibleDto, DeductibleRequest, SearchDto, SearchGroupDto,
    SearchHitDto, SearchRequest, SetDeductibleTagRequest, TaxDeadlinesDto, TaxDeadlinesRequest,
    TaxRulesDto, TaxRulesRequest,
    ChronologyTotalsDto,
    ExportArchiveDto, ExportJobDto, TransferCountDto, TransferDto, TransferExportRequest,
    TransferFileRequest, TransferImportDto, TransferPreviewDto, TransferRequest, TransferSectionDto,
    PropertyConfigDto, PropertyPortfolioDto, PropertyPortfolioRequest, RebalanceDto,
    RebalanceRequest, RebalanceTargetsSetRequest, ReconciliationDto,
    ReconciliationRequest, ReconciliationUpdateRequest, RecoveryKeyDto, RecoveryUnlockDto,
    RecoveryUnlockRequest, RendicontiPreviewDto, ReportExportRequest, RuleInputDto,
    SavedLedgerFilterDto, SavedLedgerFilterInput, SavingsDto, SavingsRequest,
    ScenarioCompareDto, ScenarioCompareRequest, ScenarioDeleteRequest, ScenarioListDto,
    ScenarioSaveRequest, ArchiveReportDto, ArchiveReportRequest,
    SecurityOperationInput, SecurityStateDto, SecurityVault, UpdateTransaction, VehiclesDto,
    VehiclesRequest, YahooPriceImportDto, YahooPriceImportRequest, YahooSeriesDto,
    YahooSeriesRequest,
};
use cifra_crypto::{Argon2Params, Keyring};
use cifra_money::Currency;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;
use tauri_specta::{collect_commands, Builder};

struct Session(Mutex<Option<Api>>);

/// Chiave di recupero generata alla creazione: mostrata una volta sola.
struct PendingRecovery(Mutex<Option<String>>);

fn data_dir() -> Result<PathBuf, String> {
    let base = dirs_data_dir().ok_or_else(|| "cartella dati non disponibile".to_string())?;
    std::fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    // La cartella scelta al primo avvio resta la sede dell'archivio: il
    // puntatore vive accanto ai file di Cifra, non dentro l'archivio.
    if let Ok(text) = std::fs::read_to_string(base.join("config.json")) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(dir) = value.get("data_dir").and_then(|entry| entry.as_str()) {
                let path = PathBuf::from(dir);
                std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
                return Ok(path);
            }
        }
    }
    Ok(base)
}

/// Scrive il puntatore alla cartella dati scelta al primo avvio.
fn remember_data_dir(folder: &std::path::Path) -> Result<(), String> {
    let base = dirs_data_dir().ok_or_else(|| "cartella dati non disponibile".to_string())?;
    std::fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    let config = serde_json::json!({ "data_dir": folder.to_string_lossy() });
    let text = serde_json::to_vec_pretty(&config).map_err(|error| error.to_string())?;
    std::fs::write(base.join("config.json"), text).map_err(|error| error.to_string())
}

fn dirs_data_dir() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))?;
    Some(local.join("Cifra"))
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}

fn open_or_create(password: &str) -> Result<(Api, Option<String>), String> {
    let dir = data_dir()?;
    let keyring_path = dir.join("keys.json");
    let vault_path = dir.join("cifra.vault");
    let params = Argon2Params::default();

    // Un archivio in chiaro si apre senza password, anche se esiste ancora un
    // portachiavi vecchio: la modalità la decide l'intestazione del vault.
    if vault_path.exists() && cifra_store::Store::is_plaintext(&vault_path) {
        let mut api =
            Api::open_plaintext(&vault_path, Currency::EUR).map_err(|error| error.to_string())?;
        api.set_yahoo_cache_dir(dir.join("yahoo-cache"));
        api.note_unlock().map_err(|error| error.to_string())?;
        return Ok((api, None));
    }

    if password.len() < 8 {
        return Err("La password deve avere almeno 8 caratteri".into());
    }

    if keyring_path.exists() {
        let text = std::fs::read_to_string(&keyring_path).map_err(|error| error.to_string())?;
        let keyring =
            Keyring::from_json(&text).map_err(|_| "Portachiavi illeggibile".to_string())?;
        let dek = keyring
            .unlock_password(password)
            .map_err(|_| "Password non corretta".to_string())?;
        let mut api =
            Api::open(&vault_path, dek, Currency::EUR).map_err(|error| error.to_string())?;
        api.set_yahoo_cache_dir(dir.join("yahoo-cache"));
        api.note_unlock().map_err(|error| error.to_string())?;
        Ok((api, None))
    } else {
        let (keyring, dek, recovery) = Keyring::create(password, &Utc::now().to_rfc3339(), params)
            .map_err(|error| error.to_string())?;
        let mut api =
            Api::create(&vault_path, dek, Currency::EUR).map_err(|error| error.to_string())?;
        std::fs::write(
            &keyring_path,
            keyring.to_json().map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        seed_demo(api.store_mut()).map_err(|error| error.to_string())?;
        api.save().map_err(|error| error.to_string())?;
        api.set_yahoo_cache_dir(dir.join("yahoo-cache"));
        api.note_unlock().map_err(|error| error.to_string())?;
        Ok((api, Some(recovery.to_human_string())))
    }
}

#[derive(serde::Serialize, specta::Type)]
struct VaultStateDto {
    exists: bool,
    encrypted: bool,
}

#[tauri::command]
#[specta::specta]
fn vault_state() -> Result<VaultStateDto, String> {
    let vault_path = data_dir()?.join("cifra.vault");
    let exists = vault_path.exists();
    Ok(VaultStateDto {
        exists,
        encrypted: !exists || !cifra_store::Store::is_plaintext(&vault_path),
    })
}

#[tauri::command]
#[specta::specta]
fn unlock(
    password: String,
    session: State<'_, Session>,
    pending: State<'_, PendingRecovery>,
) -> Result<DemoBundle, String> {
    let (api, recovery) = open_or_create(&password)?;
    let bundle = bundle_for(&api, today()).map_err(|error| error.to_string())?;
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "stato non disponibile".to_string())?;
    *guard = Some(api);
    if let Some(key) = recovery {
        if let Ok(mut pending) = pending.0.lock() {
            *pending = Some(key);
        }
    }
    Ok(bundle)
}

/// Primo avvio, passo 1-2: cartella e password. Crea l'archivio vuoto e
/// restituisce la chiave di recupero, che esiste solo dopo la creazione.
#[derive(serde::Deserialize, specta::Type)]
struct FirstRunStartRequest {
    folder: String,
    password: String,
}

#[derive(serde::Serialize, specta::Type)]
struct FirstRunStartDto {
    data_dir: String,
    recovery_key: String,
}

/// Primo avvio, passi 4-5: valuta di riferimento e primo conto.
#[derive(serde::Deserialize, specta::Type)]
struct FirstRunFinishRequest {
    base_currency: String,
    account_name: Option<String>,
    account_kind: Option<String>,
}

#[tauri::command]
#[specta::specta]
fn default_data_dir() -> Result<String, String> {
    Ok(data_dir()?.to_string_lossy().to_string())
}

/// Crea l'archivio vuoto, il portachiavi e la chiave di recupero. Non tocca la
/// cartella di configurazione: quella la ricorda il comando.
fn start_first_run(folder: &std::path::Path, password: &str) -> Result<(Api, String), String> {
    if folder.as_os_str().is_empty() {
        return Err("Scegli la cartella dei dati".into());
    }
    if password.chars().count() < 8 {
        return Err("La password deve avere almeno 8 caratteri".into());
    }
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("Cartella non utilizzabile: {error}"))?;
    let vault = folder.join("cifra.vault");
    let keys = folder.join("keys.json");
    if vault.exists() || keys.exists() {
        return Err("Nella cartella c'è già un archivio Cifra".into());
    }
    let (keyring, dek, recovery) =
        Keyring::create(password, &Utc::now().to_rfc3339(), Argon2Params::default())
            .map_err(|error| error.to_string())?;
    let mut api = Api::create(&vault, dek, Currency::EUR).map_err(|error| error.to_string())?;
    let text = keyring.to_json().map_err(|error| error.to_string())?;
    std::fs::write(&keys, text).map_err(|error| error.to_string())?;
    api.set_yahoo_cache_dir(folder.join("yahoo-cache"));
    api.save().map_err(|error| error.to_string())?;
    Ok((api, recovery.to_human_string()))
}

#[tauri::command]
#[specta::specta]
fn first_run_start(
    request: FirstRunStartRequest,
    session: State<'_, Session>,
) -> Result<FirstRunStartDto, String> {
    let folder = PathBuf::from(request.folder.trim());
    let (api, recovery_key) = start_first_run(&folder, &request.password)?;
    remember_data_dir(&folder)?;
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "stato non disponibile".to_string())?;
    *guard = Some(api);
    Ok(FirstRunStartDto {
        data_dir: folder.to_string_lossy().to_string(),
        recovery_key,
    })
}

#[tauri::command]
#[specta::specta]
fn first_run_finish(
    request: FirstRunFinishRequest,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "stato non disponibile".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.set_base_currency(&request.base_currency)
        .map_err(|error| error.to_string())?;
    if let Some(name) = request
        .account_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let account = NewAccountDto {
            name: name.to_string(),
            kind: request
                .account_kind
                .clone()
                .unwrap_or_else(|| "asset".to_string()),
            currency: request.base_currency.to_ascii_uppercase(),
            opened_on: None,
        };
        api.create_account(&account)
            .map_err(|error| error.to_string())?;
    }
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn take_recovery_key(pending: State<'_, PendingRecovery>) -> Result<Option<String>, String> {
    let mut guard = pending
        .0
        .lock()
        .map_err(|_| "stato non disponibile".to_string())?;
    Ok(guard.take())
}

#[derive(serde::Deserialize, specta::Type)]
struct ImportPreviewRequest {
    account_id: String,
    file_name: String,
    content: String,
    mapping: Option<ImportMappingDto>,
}

#[derive(serde::Deserialize, specta::Type)]
struct ImportCommitRequest {
    account_id: String,
    file_name: String,
    content: String,
    mapping: Option<ImportMappingDto>,
    profile_name: Option<String>,
}

#[derive(serde::Deserialize, specta::Type)]
struct ImportUndoRequest {
    batch_id: String,
}

#[derive(serde::Deserialize, specta::Type)]
struct MnyImportRequest {
    file_name: String,
    content_base64: String,
}

#[derive(serde::Deserialize, specta::Type)]
struct RendicontiImportRequest {
    file_name: String,
    content_base64: String,
}

#[derive(serde::Deserialize, specta::Type)]
struct DeleteRuleRequest {
    id: String,
}

#[derive(serde::Deserialize, specta::Type)]
struct CurrencyRequest {
    currency: String,
}

#[derive(serde::Deserialize, specta::Type)]
struct FetchRatesRequest {
    consent: bool,
}

#[derive(serde::Deserialize, specta::Type)]
struct CurrentPasswordRequest {
    current_password: String,
}

fn security_vault() -> Result<SecurityVault, String> {
    Ok(SecurityVault::new(data_dir()?.join("keys.json")))
}

fn loaded_bundle(api: &Api) -> Result<DemoBundle, String> {
    bundle_for(api, today()).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn import_preview(
    request: ImportPreviewRequest,
    session: State<'_, Session>,
) -> Result<ImportPreviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.preview_import(
        &request.account_id,
        &request.file_name,
        &request.content,
        request.mapping.as_ref(),
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn import_commit(
    request: ImportCommitRequest,
    session: State<'_, Session>,
) -> Result<ImportResultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .commit_import(
            &request.account_id,
            &request.file_name,
            &request.content,
            request.mapping.as_ref(),
            request.profile_name.as_deref(),
        )
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn mny_import_preview(
    request: MnyImportRequest,
    session: State<'_, Session>,
) -> Result<MnyPreviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.preview_mny_import(&request.file_name, &request.content_base64)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn mny_import_commit(
    request: MnyImportRequest,
    session: State<'_, Session>,
) -> Result<ImportResultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .commit_mny_import(&request.file_name, &request.content_base64)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn rendiconti_import_preview(
    request: RendicontiImportRequest,
    session: State<'_, Session>,
) -> Result<RendicontiPreviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.preview_rendiconti_import(&request.file_name, &request.content_base64)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn rendiconti_import_commit(
    request: RendicontiImportRequest,
    session: State<'_, Session>,
) -> Result<ImportResultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .commit_rendiconti_import(&request.file_name, &request.content_base64)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn import_batches(session: State<'_, Session>) -> Result<Vec<ImportBatchDto>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.import_batches().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn import_undo(
    request: ImportUndoRequest,
    session: State<'_, Session>,
) -> Result<ImportUndoResultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .undo_import(&request.batch_id)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn rules(session: State<'_, Session>) -> Result<Vec<CategoryRuleDto>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.rules().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn payees(request: PayeesRequest, session: State<'_, Session>) -> Result<PayeesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.payees(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn payee_merge(
    request: PayeeMergeRequest,
    session: State<'_, Session>,
) -> Result<PayeeMergeDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let merged = api
        .payee_merge(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(merged)
}

#[tauri::command]
#[specta::specta]
fn compare(
    request: ComparisonRequest,
    session: State<'_, Session>,
) -> Result<ComparisonDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.compare(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn savings(request: SavingsRequest, session: State<'_, Session>) -> Result<SavingsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.savings(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn cashflow(request: CashflowRequest, session: State<'_, Session>) -> Result<CashflowDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.cashflow(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn schedule(request: ScheduleRequest, session: State<'_, Session>) -> Result<ScheduleDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.schedule(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn agenda(request: AgendaRequest, session: State<'_, Session>) -> Result<AgendaDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.agenda(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn portfolio_register(
    request: PortfolioRegisterRequest,
    session: State<'_, Session>,
) -> Result<PortfolioRegisterDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.portfolio_register(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn security_card(
    request: SecurityCardRequest,
    session: State<'_, Session>,
) -> Result<SecurityCardDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.security_card(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn security_operations(
    request: SecurityOperationsRequest,
    session: State<'_, Session>,
) -> Result<SecurityOperationsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.security_operations(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn security_lots(
    request: LotsRequest,
    session: State<'_, Session>,
) -> Result<LotsRegisterDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.security_lots(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn investment_income(
    request: PassiveIncomeRequest,
    session: State<'_, Session>,
) -> Result<PassiveIncomeDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.investment_income(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn annual_tax(
    request: AnnualTaxRequest,
    session: State<'_, Session>,
) -> Result<AnnualTaxDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.annual_tax(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn sell_simulator(
    request: SellSimulatorRequest,
    session: State<'_, Session>,
) -> Result<SellSimulatorDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.sell_simulator(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn declaration(
    request: DeclarationRequest,
    session: State<'_, Session>,
) -> Result<DeclarationDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.declaration(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn debts(request: DebtsRequest, session: State<'_, Session>) -> Result<DebtsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.debts(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn risk(request: RiskRequest, session: State<'_, Session>) -> Result<RiskDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.risk(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn costs(request: CostsRequest, session: State<'_, Session>) -> Result<CostsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.costs(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn risk_policy_save(
    request: PolicySaveRequest,
    session: State<'_, Session>,
) -> Result<RiskDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .policy_save(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn risk_policy_delete(
    request: PolicyDeleteRequest,
    session: State<'_, Session>,
) -> Result<RiskDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .policy_delete(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn network(request: NetworkRequest, session: State<'_, Session>) -> Result<NetworkDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.network(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn network_consent(
    request: NetworkConsentRequest,
    session: State<'_, Session>,
) -> Result<NetworkDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.set_network_consent(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn currency(
    request: cifra_api::CurrencyReportRequest,
    session: State<'_, Session>,
) -> Result<CurrencyDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    let as_of = cifra_api::parse_date(&request.as_of).map_err(|error| error.to_string())?;
    api.currency(as_of).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn backtest(request: BacktestRequest, session: State<'_, Session>) -> Result<BacktestDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.backtest(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn deductible(request: DeductibleRequest, session: State<'_, Session>) -> Result<DeductibleDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.deductible(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn deductible_set(
    request: SetDeductibleTagRequest,
    session: State<'_, Session>,
) -> Result<DeductibleDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.deductible_set(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn deductible_clear(
    request: ClearDeductibleTagRequest,
    session: State<'_, Session>,
) -> Result<DeductibleDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.deductible_clear(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn tax_deadlines(
    request: TaxDeadlinesRequest,
    session: State<'_, Session>,
) -> Result<TaxDeadlinesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.tax_deadlines(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn tax_rules(request: TaxRulesRequest, session: State<'_, Session>) -> Result<TaxRulesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.tax_rules(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn archive_search(
    request: SearchRequest,
    session: State<'_, Session>,
) -> Result<SearchDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.search(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn chronology(
    request: ChronologyRequest,
    session: State<'_, Session>,
) -> Result<ChronologyDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.chronology(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn transfer(request: TransferRequest, session: State<'_, Session>) -> Result<TransferDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.transfer(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn transfer_export(
    request: TransferExportRequest,
    session: State<'_, Session>,
) -> Result<ExportArchiveDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .transfer_export(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn transfer_preview(
    request: TransferFileRequest,
    session: State<'_, Session>,
) -> Result<TransferPreviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.transfer_preview(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn transfer_import(
    request: TransferFileRequest,
    session: State<'_, Session>,
) -> Result<TransferImportDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .transfer_import(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn vault(request: VaultRequest, session: State<'_, Session>) -> Result<VaultDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.vault(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn vault_save(
    request: VaultSaveRequest,
    session: State<'_, Session>,
) -> Result<VaultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .vault_save(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn vault_delete(
    request: VaultDeleteRequest,
    session: State<'_, Session>,
) -> Result<VaultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .vault_delete(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn vault_download(
    request: VaultDownloadRequest,
    session: State<'_, Session>,
) -> Result<VaultFileDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.vault_download(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn realized(request: RealizedRequest, session: State<'_, Session>) -> Result<RealizedDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.realized(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn allocation(
    request: AllocationRequest,
    session: State<'_, Session>,
) -> Result<AllocationReportDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.allocation(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn rebalance(
    request: RebalanceRequest,
    session: State<'_, Session>,
) -> Result<RebalanceDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.rebalance(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn rebalance_targets_set(
    request: RebalanceTargetsSetRequest,
    session: State<'_, Session>,
) -> Result<RebalanceDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .rebalance_targets_set(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

/// PAT-2 — Evoluzione del patrimonio netto (serie mensile scomposta).
#[tauri::command]
#[specta::specta]
fn evolution(
    request: EvolutionRequest,
    session: State<'_, Session>,
) -> Result<EvolutionDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.evolution(&request).map_err(|error| error.to_string())
}

/// PAT-4 — Veicoli e beni durevoli (deprezzamento da valutazioni datate).
#[tauri::command]
#[specta::specta]
fn vehicles(
    request: VehiclesRequest,
    session: State<'_, Session>,
) -> Result<VehiclesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.vehicles(&request).map_err(|error| error.to_string())
}

/// PAT-5 — Previdenza e TFR (crescita da valutazioni datate inserite
/// dall'utente; pensione pubblica stimata solo in lettura da `fire_config`).
#[tauri::command]
#[specta::specta]
fn pension(
    request: PensionRequest,
    session: State<'_, Session>,
) -> Result<PensionDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.pension(&request).map_err(|error| error.to_string())
}

/// PAT-8 — Crediti e altri beni (variazione dei crediti da valutazioni
/// datate; voci `Other` in PAT-4, nessuna stima di recuperabilità).
#[tauri::command]
#[specta::specta]
fn credits(
    request: CreditsRequest,
    session: State<'_, Session>,
) -> Result<CreditsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.credits(&request).map_err(|error| error.to_string())
}

/// PIA-6 — Decumulo e pensione (piano di prelievo deterministico anno
/// per anno con soglie di guardia, ordine di prelievo e confronto
/// rendita vs capitale).
#[tauri::command]
#[specta::specta]
fn decumulation(
    request: DecumulationRequest,
    session: State<'_, Session>,
) -> Result<DecumulationDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.decumulation(&request).map_err(|error| error.to_string())
}

/// PIA-7 — Mutui e debiti: simulatore (confronto fra scenari sullo
/// stesso debito e sulla stessa data).
#[tauri::command]
#[specta::specta]
fn mortgage_simulator(
    request: MortgageSimulatorRequest,
    session: State<'_, Session>,
) -> Result<MortgageSimulatorDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.mortgage_simulator(&request)
        .map_err(|error| error.to_string())
}

/// PIA-8 — Linea della vita: proiezione deterministica anno per anno con
/// gli eventi salvati e gli aggiustamenti per gli altri piani.
#[tauri::command]
#[specta::specta]
fn lifeline(
    request: LifeLineRequest,
    session: State<'_, Session>,
) -> Result<LifeLineDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.lifeline(&request).map_err(|error| error.to_string())
}

/// PIA-8 — Salva un evento della linea della vita (inserimento o modifica).
#[tauri::command]
#[specta::specta]
fn life_event_save(
    request: LifeEventSaveRequest,
    session: State<'_, Session>,
) -> Result<LifeLineDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .life_event_save(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

/// PIA-8 — Cancella un evento della linea della vita.
#[tauri::command]
#[specta::specta]
fn life_event_delete(
    request: LifeEventDeleteRequest,
    session: State<'_, Session>,
) -> Result<LifeLineDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .life_event_delete(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

/// PIA-9 — Scenari «e se…»: confronto fra due corse (piano o scenario)
/// sulla stessa base, con Monte Carlo appaiato facoltativo.
#[tauri::command]
#[specta::specta]
fn scenario_compare(
    request: ScenarioCompareRequest,
    session: State<'_, Session>,
) -> Result<ScenarioCompareDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.scenario_compare(&request)
        .map_err(|error| error.to_string())
}

/// ATT-1 — Riepilogo dell'attività (sola lettura aggregata).
#[tauri::command]
#[specta::specta]
fn activity_summary(
    request: ActivitySummaryRequest,
    session: State<'_, Session>,
) -> Result<ActivitySummaryDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.activity_summary(&request)
        .map_err(|error| error.to_string())
}

/// ATT-2 — Registro dei documenti emessi (sola lettura aggregata).
#[tauri::command]
#[specta::specta]
fn activity_documents(
    request: DocumentsRequest,
    session: State<'_, Session>,
) -> Result<DocumentOverviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.activity_documents(&request)
        .map_err(|error| error.to_string())
}

/// ATT-3 — Registro delle controparti (sola lettura aggregata).
#[tauri::command]
#[specta::specta]
fn activity_counterparties(
    request: DocumentsRequest,
    session: State<'_, Session>,
) -> Result<CounterpartiesOverviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.activity_counterparties(&request)
        .map_err(|error| error.to_string())
}

/// ATT-4 — Registro delle partite aperte (sola lettura aggregata).
#[tauri::command]
#[specta::specta]
fn activity_open_items(
    request: DocumentsRequest,
    session: State<'_, Session>,
) -> Result<OpenItemsOverviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.activity_open_items(&request)
        .map_err(|error| error.to_string())
}

/// ATT-3 — Creazione di un cliente (nome-solo, v1).
#[tauri::command]
#[specta::specta]
fn activity_customer_create(
    request: CreateCustomerRequest,
    session: State<'_, Session>,
) -> Result<CreateCustomerResponse, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let created = api
        .create_customer(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(created)
}

/// PIA-9 — Salva uno scenario «e se…» (inserimento o modifica).
#[tauri::command]
#[specta::specta]
fn scenario_save(
    request: ScenarioSaveRequest,
    session: State<'_, Session>,
) -> Result<ScenarioListDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .scenario_save(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

/// PIA-9 — Cancella uno scenario «e se…».
#[tauri::command]
#[specta::specta]
fn scenario_delete(
    request: ScenarioDeleteRequest,
    session: State<'_, Session>,
) -> Result<ScenarioListDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .scenario_delete(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn performance(
    request: PerformanceRequest,
    session: State<'_, Session>,
) -> Result<PerformanceReportDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.performance(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn schedule_set(
    request: ScheduleSetRequest,
    session: State<'_, Session>,
) -> Result<ScheduleDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.schedule_set(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn schedule_delete(
    request: ScheduleDeleteRequest,
    session: State<'_, Session>,
) -> Result<ScheduleDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.schedule_delete(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn budget(request: BudgetRequest, session: State<'_, Session>) -> Result<BudgetDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.budget(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn budget_set(request: BudgetSetRequest, session: State<'_, Session>) -> Result<BudgetDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.budget_set(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn expenses(request: ExpensesRequest, session: State<'_, Session>) -> Result<ExpensesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.expenses(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn income_overview(
    request: IncomeOverviewRequest,
    session: State<'_, Session>,
) -> Result<IncomeOverviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.income_overview(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn flows(request: FlowsRequest, session: State<'_, Session>) -> Result<FlowsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.flows(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn flow_entries(
    request: FlowEntriesRequest,
    session: State<'_, Session>,
) -> Result<FlowEntriesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.flow_entries(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn categories_overview(
    request: CategoriesRequest,
    session: State<'_, Session>,
) -> Result<CategoriesOverviewDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.categories_overview(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn category_essential(
    request: CategoryEssentialRequest,
    session: State<'_, Session>,
) -> Result<CategoriesOverviewDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let overview = api
        .category_essential(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(overview)
}

#[tauri::command]
#[specta::specta]
fn category_tag(
    request: CategoryTagRequest,
    session: State<'_, Session>,
) -> Result<CategoriesOverviewDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let overview = api
        .category_tag(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(overview)
}

#[tauri::command]
#[specta::specta]
fn rule_tests(
    request: RuleTestsRequest,
    session: State<'_, Session>,
) -> Result<RuleTestsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.rule_tests(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn rule_save(
    request: RuleInputDto,
    session: State<'_, Session>,
) -> Result<Vec<CategoryRuleDto>, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let rules = api.save_rule(&request).map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(rules)
}

#[tauri::command]
#[specta::specta]
fn rule_delete(
    request: DeleteRuleRequest,
    session: State<'_, Session>,
) -> Result<Vec<CategoryRuleDto>, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let rules = api
        .delete_rule(&request.id)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(rules)
}

#[tauri::command]
#[specta::specta]
fn amount_parse(
    request: AmountParseRequest,
    session: State<'_, Session>,
) -> Result<MoneyDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.parse_amount(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn ledger_filters(session: State<'_, Session>) -> Result<Vec<SavedLedgerFilterDto>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.saved_ledger_filters()
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn ledger_filter_save(
    request: SavedLedgerFilterInput,
    session: State<'_, Session>,
) -> Result<Vec<SavedLedgerFilterDto>, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let filters = api
        .save_ledger_filter(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(filters)
}

#[tauri::command]
#[specta::specta]
fn ledger_filter_delete(
    id: String,
    session: State<'_, Session>,
) -> Result<Vec<SavedLedgerFilterDto>, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let filters = api
        .delete_ledger_filter(&id)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(filters)
}

#[tauri::command]
#[specta::specta]
fn reconciliation(
    request: ReconciliationRequest,
    session: State<'_, Session>,
) -> Result<ReconciliationDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.reconciliation(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn reconciliation_status(
    request: ReconciliationUpdateRequest,
    session: State<'_, Session>,
) -> Result<ReconciliationDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .set_reconciliation(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn currency_state(session: State<'_, Session>) -> Result<CurrencyStateDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.currency_state().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn currency_base(
    request: CurrencyRequest,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let previous = api
        .app_state()
        .map_err(|error| error.to_string())?
        .base_currency;
    api.set_base_currency(&request.currency)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    match loaded_bundle(api) {
        Ok(bundle) => Ok(bundle),
        Err(error) => {
            let _ = api.set_base_currency(&previous);
            let _ = api.save();
            Err(error)
        }
    }
}

#[tauri::command]
#[specta::specta]
fn fx_rate_save(
    request: FxRateInputDto,
    session: State<'_, Session>,
) -> Result<CurrencyStateDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let state = api
        .save_fx_rate(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(state)
}

#[tauri::command]
#[specta::specta]
fn fx_fetch(
    request: FetchRatesRequest,
    session: State<'_, Session>,
) -> Result<FxFetchResultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .fetch_ecb_rates(request.consent)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn fx_history_fetch(
    request: FxHistoryRequest,
    session: State<'_, Session>,
) -> Result<FxHistoryResultDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .fetch_yahoo_rates(request.consent, &request.from, &request.to)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn yahoo_series(
    request: YahooSeriesRequest,
    session: State<'_, Session>,
) -> Result<YahooSeriesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.yahoo_series(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn import_yahoo_prices(
    request: YahooPriceImportRequest,
    session: State<'_, Session>,
) -> Result<YahooPriceImportDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .import_yahoo_prices(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(result)
}

#[tauri::command]
#[specta::specta]
fn account_create(
    request: NewAccountDto,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.create_account(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn insights(request: InsightsRequest, session: State<'_, Session>) -> Result<InsightsDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.insights(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn insight_silence(
    request: InsightSilenceRequest,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.set_insight_silenced(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn envelopes(
    request: EnvelopesRequest,
    session: State<'_, Session>,
) -> Result<EnvelopesDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.envelopes(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn envelope_save(
    request: EnvelopeSaveRequest,
    session: State<'_, Session>,
) -> Result<EnvelopesDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .envelope_save(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn envelope_delete(
    request: EnvelopeDeleteRequest,
    session: State<'_, Session>,
) -> Result<EnvelopesDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .envelope_delete(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn insight_settings_set(
    request: InsightSettingsDto,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let bundle = api
        .set_insight_settings(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(bundle)
}

#[tauri::command]
#[specta::specta]
fn invoice_create(
    request: NewInvoiceDto,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.create_invoice(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn invoice_pay(request: InvoicePayDto, session: State<'_, Session>) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.pay_invoice(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn currency_convert(
    request: ConversionInputDto,
    session: State<'_, Session>,
) -> Result<ConversionOutcomeDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let result = api
        .convert_currency(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    let bundle = loaded_bundle(api)?;
    Ok(ConversionOutcomeDto { result, bundle })
}

#[tauri::command]
#[specta::specta]
fn security_state(session: State<'_, Session>) -> Result<SecurityStateDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.security_state().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn privacy_set(
    request: PrivacyModeRequest,
    session: State<'_, Session>,
) -> Result<SecurityStateDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let state = api
        .set_privacy_mode(request.enabled)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(state)
}

#[tauri::command]
#[specta::specta]
fn auto_lock_set(
    request: AutoLockRequest,
    session: State<'_, Session>,
) -> Result<SecurityStateDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let state = api
        .set_auto_lock_minutes(request.minutes)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(state)
}

#[tauri::command]
#[specta::specta]
fn disable_encryption(session: State<'_, Session>) -> Result<SecurityStateDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.disable_encryption()
        .map_err(|error| error.to_string())?;
    // Il vault è già stato riscritto in chiaro: il portachiavi non serve più.
    // Se la rinomina fallisce l'apertura resta corretta perché vince il magic
    // del vault, ma conserviamo comunque il file per un ripristino manuale.
    if let Ok(dir) = data_dir() {
        let keys = dir.join("keys.json");
        if keys.exists() {
            let _ = std::fs::rename(&keys, dir.join("keys.json.disabled"));
        }
    }
    api.security_state().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn password_change(
    request: PasswordChangeRequest,
    session: State<'_, Session>,
) -> Result<SecurityStateDto, String> {
    let vault = security_vault()?;
    vault
        .change_password(&request)
        .map_err(|error| error.to_string())?;
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.security_state().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn recovery_rotate(
    request: CurrentPasswordRequest,
    _session: State<'_, Session>,
) -> Result<RecoveryKeyDto, String> {
    security_vault()?
        .rotate_recovery(&request.current_password)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn recovery_unlock(
    request: RecoveryUnlockRequest,
    session: State<'_, Session>,
) -> Result<RecoveryUnlockDto, String> {
    let dir = data_dir()?;
    let keyring_path = dir.join("keys.json");
    let vault = SecurityVault::new(&keyring_path);
    let next = vault.recover(&request).map_err(|error| error.to_string())?;
    let keyring = Keyring::from_json(
        &std::fs::read_to_string(&keyring_path).map_err(|error| error.to_string())?,
    )
    .map_err(|_| "Portachiavi illeggibile".to_string())?;
    let dek = keyring
        .unlock_password(&request.new_password)
        .map_err(|_| "Nuova password non valida".to_string())?;
    let mut api = Api::open(dir.join("cifra.vault"), dek, Currency::EUR)
        .map_err(|error| error.to_string())?;
    api.set_yahoo_cache_dir(dir.join("yahoo-cache"));
    let bundle = bundle_for(&api, today()).map_err(|error| error.to_string())?;
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "stato non disponibile".to_string())?;
    *guard = Some(api);
    Ok(RecoveryUnlockDto {
        bundle,
        recovery_key: next.recovery_key,
    })
}

#[tauri::command]
#[specta::specta]
fn lock(session: State<'_, Session>, pending: State<'_, PendingRecovery>) -> Result<(), String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "stato non disponibile".to_string())?;
    if let Some(api) = guard.as_mut() {
        let _ = api.save();
    }
    *guard = None;
    if let Ok(mut pending) = pending.0.lock() {
        *pending = None;
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
fn add_transaction(
    input: NewTransaction,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.add_transaction(&input)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn security_operation(
    input: SecurityOperationInput,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.execute_security_operation(&input)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn security_price(input: PriceInputDto, session: State<'_, Session>) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.save_security_price(&input)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn security_prices_import(
    request: PriceImportRequest,
    session: State<'_, Session>,
) -> Result<PriceImportOutcomeDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let outcome = api
        .import_security_prices(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(outcome)
}

#[tauri::command]
#[specta::specta]
fn benchmarks(session: State<'_, Session>) -> Result<Vec<BenchmarkDto>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.benchmarks().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn benchmark_import(
    request: BenchmarkImportRequest,
    session: State<'_, Session>,
) -> Result<BenchmarkDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let benchmark = api
        .import_benchmark(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(benchmark)
}

#[tauri::command]
#[specta::specta]
fn benchmark_import_yahoo(
    request: BenchmarkYahooRequest,
    session: State<'_, Session>,
) -> Result<BenchmarkDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let benchmark = api
        .import_yahoo_benchmark(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(benchmark)
}

#[tauri::command]
#[specta::specta]
fn benchmark_compare(
    request: BenchmarkComparisonRequest,
    session: State<'_, Session>,
) -> Result<BenchmarkComparisonDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.compare_benchmark(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn bond_ladder(
    request: BondLadderRequest,
    session: State<'_, Session>,
) -> Result<BondLadderDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.bond_ladder(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn monte_carlo(
    request: MonteCarloRequest,
    session: State<'_, Session>,
) -> Result<MonteCarloDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.monte_carlo(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn mifid_report(year: i32, session: State<'_, Session>) -> Result<MifidReportDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.mifid_report(year).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn mifid_history(as_of: String, session: State<'_, Session>) -> Result<MifidHistoryDto, String> {
    let date = NaiveDate::parse_from_str(as_of.trim(), "%d/%m/%Y")
        .or_else(|_| NaiveDate::parse_from_str(as_of.trim(), "%Y-%m-%d"))
        .map_err(|_| "data non valida".to_string())?;
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.mifid_history(date).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn mifid_bank_history(session: State<'_, Session>) -> Result<MifidBankHistoryDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.mifid_bank_history().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn set_mifid_bank_history(
    request: MifidBankHistoryDto,
    session: State<'_, Session>,
) -> Result<MifidBankHistoryDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let saved = api
        .set_mifid_bank_history(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(saved)
}

#[tauri::command]
#[specta::specta]
fn mifid_live(as_of: String, session: State<'_, Session>) -> Result<MifidLiveDto, String> {
    let date = NaiveDate::parse_from_str(as_of.trim(), "%d/%m/%Y")
        .or_else(|_| NaiveDate::parse_from_str(as_of.trim(), "%Y-%m-%d"))
        .map_err(|_| "data non valida".to_string())?;
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.mifid_live(date).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn mifid_adequacy(
    request: MifidAdequacyRequest,
    session: State<'_, Session>,
) -> Result<MifidAdequacyDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.mifid_adequacy(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn profile(
    request: ProfileRequest,
    session: State<'_, Session>,
) -> Result<ProfileDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.profile(&request).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn profile_save(
    request: ProfileRequest,
    session: State<'_, Session>,
) -> Result<ProfileDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let report = api
        .profile_save(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(report)
}

#[tauri::command]
#[specta::specta]
fn profile_history(
    request: ProfileHistoryRequest,
    session: State<'_, Session>,
) -> Result<ProfileHistoryDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.profile_history(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
async fn fire_monte_carlo(
    request: FireMonteCarloRequest,
    session: State<'_, Session>,
) -> Result<FireMonteCarloDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.fire_monte_carlo(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn fire_config(session: State<'_, Session>) -> Result<Option<FireMonteCarloRequest>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.fire_config().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn set_fire_config(
    request: FireMonteCarloRequest,
    session: State<'_, Session>,
) -> Result<FireMonteCarloRequest, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let saved = api
        .set_fire_config(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(saved)
}

#[tauri::command]
#[specta::specta]
fn property_analysis(
    request: PropertyAnalysisRequest,
    session: State<'_, Session>,
) -> Result<PropertyAnalysisDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.property_analysis(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn property_portfolio_analysis(
    request: PropertyPortfolioRequest,
    session: State<'_, Session>,
) -> Result<PropertyPortfolioDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.property_portfolio_analysis(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn property_config(session: State<'_, Session>) -> Result<Option<PropertyConfigDto>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.property_config().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn set_property_config(
    request: PropertyConfigDto,
    session: State<'_, Session>,
) -> Result<PropertyConfigDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let saved = api
        .set_property_config(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(saved)
}

#[tauri::command]
#[specta::specta]
async fn bond_ladder_plan(
    request: BondLadderPlanRequest,
    session: State<'_, Session>,
) -> Result<BondLadderPlanDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.bond_ladder_plan(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn bond_ladder_config(session: State<'_, Session>) -> Result<Option<BondLadderConfigDto>, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.bond_ladder_config().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn set_bond_ladder_config(
    request: BondLadderConfigDto,
    session: State<'_, Session>,
) -> Result<BondLadderConfigDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let saved = api
        .set_bond_ladder_config(&request)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(saved)
}

#[tauri::command]
#[specta::specta]
fn update_transaction(
    input: UpdateTransaction,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.update_transaction(&input)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn delete_transaction(id: String, session: State<'_, Session>) -> Result<DemoBundle, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.delete_transaction(&id)
        .map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    loaded_bundle(api)
}

#[tauri::command]
#[specta::specta]
fn undo(session: State<'_, Session>) -> Result<HistoryActionDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let applied = api.undo().map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(HistoryActionDto {
        applied,
        bundle: loaded_bundle(api)?,
    })
}

#[tauri::command]
#[specta::specta]
fn redo(session: State<'_, Session>) -> Result<HistoryActionDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    let applied = api.redo().map_err(|error| error.to_string())?;
    api.save().map_err(|error| error.to_string())?;
    Ok(HistoryActionDto {
        applied,
        bundle: loaded_bundle(api)?,
    })
}

#[tauri::command]
#[specta::specta]
fn save(session: State<'_, Session>) -> Result<(), String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.save().map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn backup_export(
    request: BackupExportRequest,
    session: State<'_, Session>,
) -> Result<BackupExportDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.export_backup(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn backup_restore(
    request: BackupRestoreRequest,
    session: State<'_, Session>,
) -> Result<BackupRestoreDto, String> {
    let mut guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_mut().ok_or("sessione non sbloccata")?;
    api.restore_backup(&request)
        .map_err(|error| error.to_string())
}

use cifra_api::{
    AgendaDto, AgendaRequest, AllocationReportDto, AllocationRequest, AnnualTaxDto,
    AnnualTaxRequest, BudgetDto, BudgetRequest, BudgetSetRequest, CategoriesOverviewDto,
    CategoriesRequest, CategoryEssentialRequest, CategoryTagRequest, ComparisonDto,
    ComparisonRequest, DeclarationCarryDto, DeclarationDto, DeclarationRequest, DeclarationRowDto,
    ExpensesDto, ExpensesRequest, FlowEntriesDto, FlowEntriesRequest, FlowsDto, FlowsRequest,
    IncomeOverviewDto, IncomeOverviewRequest, LedgerSelectionDto, LedgerSelectionRequest,
    LotsRegisterDto, LotsRequest, PassiveIncomeDto, PassiveIncomeRequest, PayeeMergeDto,
    PayeeMergeRequest, PayeesDto, PayeesRequest, PerformanceReportDto, PerformanceRequest,
    PortfolioRegisterDto, PortfolioRegisterRequest, RealizedDto, RealizedRequest, RuleTestsDto,
    RuleTestsRequest, ScheduleDeleteRequest, ScheduleDto, ScheduleRequest, ScheduleSetRequest,
    SecurityCardDto, SecurityCardRequest, SecurityOperationsDto, SecurityOperationsRequest,
    SellLineDto, SellSimulatorDto, SellSimulatorRequest,
};

#[tauri::command]
#[specta::specta]
fn ledger_selection(
    request: LedgerSelectionRequest,
    session: State<'_, Session>,
) -> Result<LedgerSelectionDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.ledger_selection(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn export_csv(label: String, session: State<'_, Session>) -> Result<String, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    let (year, month, day) = parse_month_label(&label).ok_or("periodo non valido")?;
    let period = cifra_domain::Period::month(year, month).map_err(|error| error.to_string())?;
    let _ = day;
    let bytes = api
        .export_ledger_csv(period)
        .map_err(|error| error.to_string())?;
    String::from_utf8(bytes).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn report_export(
    request: ReportExportRequest,
    session: State<'_, Session>,
) -> Result<ExportFileDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.export_report(&request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
fn archive_report(
    request: ArchiveReportRequest,
    session: State<'_, Session>,
) -> Result<ArchiveReportDto, String> {
    let guard = session
        .0
        .lock()
        .map_err(|_| "sessione non sbloccata".to_string())?;
    let api = guard.as_ref().ok_or("sessione non sbloccata")?;
    api.archive_report(&request)
        .map_err(|error| error.to_string())
}

fn parse_month_label(label: &str) -> Option<(i32, u32, u32)> {
    const MONTHS: [&str; 12] = [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ];
    let lower = label.to_lowercase();
    let mut parts = lower.split_whitespace();
    let month_name = parts.next()?;
    let year: i32 = parts.next()?.parse().ok()?;
    let month = MONTHS
        .iter()
        .position(|name| name.starts_with(&month_name[..month_name.len().min(3)]))?
        as u32
        + 1;
    Some((year, month, 1))
}

/// Unica lista dei comandi esposti: la usano sia Tauri sia l'export dei
/// binding, quindi non possono divergere.
fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        // Il confine Tauri è JSON: i DTO usano già `number` per gli interi e
        // gli importi restano sotto 2^53. Non introduciamo `bigint` nel client
        // senza una migrazione esplicita del protocollo.
        .dangerously_cast_bigints_to_number()
        // I DTO usano già i nomi serde di default; la modalità unificata
        // evita i doppioni `_Serialize`/`_Deserialize` nel file.
        .disable_serde_phases()
        .commands(collect_commands![
            vault_state,
            unlock,
            default_data_dir,
            first_run_start,
            first_run_finish,
            take_recovery_key,
            import_preview,
            import_commit,
            mny_import_preview,
            mny_import_commit,
            rendiconti_import_preview,
            rendiconti_import_commit,
            import_batches,
            import_undo,
            payees,
            payee_merge,
            compare,
            savings,
            cashflow,
            insights,
            agenda,
            portfolio_register,
            security_card,
            security_operations,
            security_lots,
            performance,
            allocation,
            rebalance,
            rebalance_targets_set,
            evolution,
            vehicles,
            pension,
            credits,
            decumulation,
            mortgage_simulator,
            lifeline,
            life_event_save,
            life_event_delete,
            scenario_compare,
            scenario_save,
            scenario_delete,
            activity_summary,
            activity_documents,
            activity_counterparties,
            activity_open_items,
            activity_customer_create,
            annual_tax,
            realized,
            sell_simulator,
            declaration,
            debts,
            risk,
            risk_policy_save,
            risk_policy_delete,
            vault,
            chronology,
            archive_search,
            backtest,
            currency,
            network,
            network_consent,
            deductible,
            deductible_set,
            deductible_clear,
            tax_deadlines,
            tax_rules,
            transfer,
            transfer_export,
            transfer_preview,
            transfer_import,
            vault_save,
            vault_delete,
            vault_download,
            costs,
            investment_income,
            schedule,
            schedule_set,
            schedule_delete,
            budget,
            budget_set,
            expenses,
            income_overview,
            flows,
            flow_entries,
            categories_overview,
            category_essential,
            category_tag,
            rules,
            rule_tests,
            rule_save,
            rule_delete,
            amount_parse,
            ledger_filters,
            ledger_filter_save,
            ledger_filter_delete,
            ledger_selection,
            reconciliation,
            reconciliation_status,
            currency_state,
            currency_base,
            fx_rate_save,
            fx_fetch,
            fx_history_fetch,
            yahoo_series,
            import_yahoo_prices,
            account_create,
            insight_silence,
            insight_settings_set,
            envelopes,
            envelope_save,
            envelope_delete,
            invoice_create,
            invoice_pay,
            currency_convert,
            security_state,
            privacy_set,
            auto_lock_set,
            password_change,
            disable_encryption,
            recovery_rotate,
            recovery_unlock,
            lock,
            add_transaction,
            security_operation,
            security_price,
            security_prices_import,
            benchmarks,
            benchmark_import,
            benchmark_import_yahoo,
            benchmark_compare,
            bond_ladder,
            monte_carlo,
            mifid_report,
            mifid_history,
            mifid_bank_history,
            set_mifid_bank_history,
            mifid_live,
            mifid_adequacy,
            profile,
            profile_save,
            profile_history,
            fire_monte_carlo,
            fire_config,
            set_fire_config,
            property_analysis,
            property_portfolio_analysis,
            property_config,
            set_property_config,
            bond_ladder_plan,
            bond_ladder_config,
            set_bond_ladder_config,
            update_transaction,
            delete_transaction,
            undo,
            redo,
            save,
            backup_export,
            backup_restore,
            export_csv,
            report_export,
            archive_report
        ])
}

fn main() {
    let bindings = specta_builder();
    tauri::Builder::default()
        .manage(Session(Mutex::new(None)))
        .manage(PendingRecovery(Mutex::new(None)))
        .invoke_handler(bindings.invoke_handler())
        .run(tauri::generate_context!())
        .expect("avvio dell'applicazione");
}

#[cfg(test)]
mod binding_tests {
    use super::*;
    use specta_typescript::Typescript;

    /// GLO-7: l'archivio del primo avvio nasce cifrato, riapre con la stessa
    /// password e rifiuta una cartella già usata.
    #[test]
    fn first_run_creates_an_encrypted_archive_that_reopens() {
        let stamp = Utc::now().timestamp_nanos_opt().unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("cifra-first-run-{stamp}"));
        let (mut api, recovery) = start_first_run(&dir, "password-lunga").expect("creazione");
        assert!(recovery.chars().count() >= 8, "chiave di recupero vuota");

        api.create_account(&NewAccountDto {
            name: "Conto principale".into(),
            kind: "asset".into(),
            currency: "EUR".into(),
            opened_on: None,
        })
        .expect("primo conto");
        api.set_base_currency("USD").expect("valuta base");
        api.save().expect("salvataggio");

        let vault = dir.join("cifra.vault");
        assert!(vault.exists(), "vault assente");
        assert!(dir.join("keys.json").exists(), "portachiavi assente");

        // La stessa cartella non si sovrascrive e la password corta è rifiutata.
        assert!(start_first_run(&dir, "password-lunga").is_err());
        assert!(start_first_run(&dir.join("nuova"), "corta").is_err());

        // Riapertura con la stessa password: la valuta base resta quella scelta.
        let text = std::fs::read_to_string(dir.join("keys.json")).expect("chiavi");
        let keyring = Keyring::from_json(&text).expect("portachiavi");
        let dek = keyring.unlock_password("password-lunga").expect("sblocco");
        let reopened = Api::open(&vault, dek, Currency::EUR).expect("riapertura");
        assert_eq!(reopened.currency_state().expect("stato valute").base, "USD");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn export_bindings() {
        specta_builder()
            .export(
                Typescript::default(),
                concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.specta.ts"),
            )
            .expect("export dei binding TypeScript");
    }
}
