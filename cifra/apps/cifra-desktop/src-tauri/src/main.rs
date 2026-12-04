//! Guscio desktop: espone l'archivio cifrato all'interfaccia.
//!
//! La password non viene mai salvata: sblocca il portachiavi, deriva la chiave
//! dell'archivio e la tiene solo in memoria per la sessione.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::{NaiveDate, Utc};
use cifra_api::{
    bundle_for, seed_demo, AmountParseRequest, Api, AutoLockRequest, BackupExportDto, BackupExportRequest,
    BackupRestoreDto, BackupRestoreRequest, BenchmarkComparisonDto, BenchmarkComparisonRequest,
    BenchmarkDto, BenchmarkImportRequest, CategoryRuleDto, ConversionInputDto,
    ConversionOutcomeDto, CurrencyStateDto, DemoBundle, ExportFileDto, FxFetchResultDto,
    FxHistoryRequest, FxHistoryResultDto, FxRateInputDto,
    HistoryActionDto, ImportBatchDto, ImportMappingDto, ImportPreviewDto, ImportResultDto,
    ImportUndoResultDto,
    InsightSettingsDto, InsightSilenceRequest, InvoicePayDto, NewAccountDto, NewInvoiceDto,
    NewTransaction,
    PasswordChangeRequest, PrivacyModeRequest, ReconciliationDto, ReconciliationRequest,
    ReconciliationUpdateRequest, RecoveryKeyDto, RecoveryUnlockDto, RecoveryUnlockRequest,
    MoneyDto, PriceImportOutcomeDto, PriceImportRequest, PriceInputDto, RuleInputDto, ReportExportRequest,
    SavedLedgerFilterDto, SavedLedgerFilterInput, SecurityStateDto, SecurityOperationInput,
    SecurityVault, UpdateTransaction,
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
    Ok(base)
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
    if password.len() < 8 {
        return Err("La password deve avere almeno 8 caratteri".into());
    }
    let dir = data_dir()?;
    let keyring_path = dir.join("keys.json");
    let vault_path = dir.join("cifra.vault");
    let params = Argon2Params::default();

    if keyring_path.exists() {
        let text = std::fs::read_to_string(&keyring_path).map_err(|error| error.to_string())?;
        let keyring =
            Keyring::from_json(&text).map_err(|_| "Portachiavi illeggibile".to_string())?;
        let dek = keyring
            .unlock_password(password)
            .map_err(|_| "Password non corretta".to_string())?;
        let api = Api::open(&vault_path, dek, Currency::EUR).map_err(|error| error.to_string())?;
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
        Ok((api, Some(recovery.to_human_string())))
    }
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
    api.parse_amount(&request).map_err(|error| error.to_string())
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
    let api = Api::open(dir.join("cifra.vault"), dek, Currency::EUR)
        .map_err(|error| error.to_string())?;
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
fn security_price(
    input: PriceInputDto,
    session: State<'_, Session>,
) -> Result<DemoBundle, String> {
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
            unlock,
            take_recovery_key,
            import_preview,
            import_commit,
            import_batches,
            import_undo,
            rules,
            rule_save,
            rule_delete,
            amount_parse,
            ledger_filters,
            ledger_filter_save,
            ledger_filter_delete,
            reconciliation,
            reconciliation_status,
            currency_state,
            currency_base,
            fx_rate_save,
            fx_fetch,
            fx_history_fetch,
            account_create,
            insight_silence,
            insight_settings_set,
            invoice_create,
            invoice_pay,
            currency_convert,
            security_state,
            privacy_set,
            auto_lock_set,
            password_change,
            recovery_rotate,
            recovery_unlock,
            lock,
            add_transaction,
            security_operation,
            security_price,
            security_prices_import,
            benchmarks,
            benchmark_import,
            benchmark_compare,
            update_transaction,
            delete_transaction,
            undo,
            redo,
            save,
            backup_export,
            backup_restore,
            export_csv,
            report_export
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
