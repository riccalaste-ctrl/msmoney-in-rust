//! Server HTTP **solo loopback** per l'anteprima web.
//!
//! La preview non contiene logica finanziaria: chiama lo stesso motore Rust
//! usato da Tauri. L'archivio è un vault di sviluppo in `target/cifra-dev`,
//! con password fissa e dati dimostrativi. Non è un componente distribuibile.

#![forbid(unsafe_code)]

use cifra_api::{
    bundle_for, seed_demo, AmountParseRequest, Api, AutoLockRequest, BackupExportRequest,
    BackupRestoreRequest, BenchmarkComparisonRequest, BenchmarkImportRequest, ConversionInputDto,
    ConversionOutcomeDto, DemoBundle, FxRateInputDto, HistoryActionDto, ImportMappingDto,
    InsightSettingsDto, InsightSilenceRequest, InvoicePayDto, NewAccountDto, NewInvoiceDto,
    NewTransaction, PasswordChangeRequest, PriceImportRequest, PriceInputDto, PrivacyModeRequest,
    ReconciliationRequest, ReconciliationUpdateRequest, RecoveryUnlockRequest, ReportExportRequest,
    RuleInputDto, SavedLedgerFilterInput, SecurityOperationInput, SecurityVault, UpdateTransaction,
    VerifyPasswordRequest,
};
use cifra_crypto::{Argon2Params, Keyring};
use cifra_money::Currency;
use serde::Deserialize;
use serde_json::json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DEV_PASSWORD: &str = "cifra-anteprima-locale";
const MAX_BODY: usize = 24 * 1024 * 1024;

#[derive(Deserialize)]
struct PreviewRequest {
    account_id: String,
    file_name: String,
    content: String,
    mapping: Option<ImportMappingDto>,
}

#[derive(Deserialize)]
struct CommitRequest {
    account_id: String,
    file_name: String,
    content: String,
    mapping: Option<ImportMappingDto>,
    profile_name: Option<String>,
}

#[derive(Deserialize)]
struct UndoBatchRequest {
    batch_id: String,
}

#[derive(Deserialize)]
struct DeleteRuleRequest {
    id: String,
}

#[derive(Deserialize)]
struct DeleteLedgerFilterRequest {
    id: String,
}

#[derive(Deserialize)]
struct DeleteTransactionRequest {
    id: String,
}

#[derive(Deserialize)]
struct BaseCurrencyRequest {
    currency: String,
}

#[derive(Deserialize)]
struct FetchRatesRequest {
    consent: bool,
}

#[derive(Deserialize)]
struct FetchHistoryRequest {
    consent: bool,
    from: String,
    to: String,
}

#[derive(Deserialize)]
struct CurrentPasswordRequest {
    current_password: String,
}

fn dev_password() -> String {
    std::env::var("CIFRA_DEV_PASSWORD").unwrap_or_else(|_| DEV_PASSWORD.to_string())
}

fn current_bundle(api: &Api) -> Result<DemoBundle, cifra_api::ApiError> {
    bundle_for(api, today())
}

/// La preview e2e può fissare il giorno per rendere deterministici i dati
/// derivati dalla data (per esempio i giorni di ritardo delle fatture).
fn today() -> chrono::NaiveDate {
    std::env::var("CIFRA_DEV_TODAY")
        .ok()
        .and_then(|value| chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok())
        .unwrap_or_else(|| chrono::Utc::now().date_naive())
}

fn dev_dir() -> PathBuf {
    std::env::var_os("CIFRA_DEV_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/cifra-dev"))
}

fn open_api() -> Result<Api, String> {
    let dir = dev_dir();
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let keyring_path = dir.join("keys.json");
    let vault_path = dir.join("cifra.vault");
    if keyring_path.exists() {
        if !vault_path.exists() {
            return Err(format!(
                "trovato keys.json senza cifra.vault in {}",
                dir.display()
            ));
        }
        let keyring = Keyring::from_json(
            &std::fs::read_to_string(&keyring_path).map_err(|error| error.to_string())?,
        )
        .map_err(|_| "portachiavi di sviluppo illeggibile".to_string())?;
        let dek = keyring
            .unlock_password(&dev_password())
            .map_err(|_| "password di sviluppo non valida".to_string())?;
        Api::open(&vault_path, dek, Currency::EUR).map_err(|error| error.to_string())
    } else {
        if vault_path.exists() {
            std::fs::remove_file(&vault_path).map_err(|error| error.to_string())?;
        }
        let (keyring, dek, _) = Keyring::create(
            &dev_password(),
            &chrono::Utc::now().to_rfc3339(),
            Argon2Params::default(),
        )
        .map_err(|error| error.to_string())?;
        let mut api =
            Api::create(&vault_path, dek, Currency::EUR).map_err(|error| error.to_string())?;
        seed_demo(api.store_mut()).map_err(|error| error.to_string())?;
        api.save().map_err(|error| error.to_string())?;
        std::fs::write(
            &keyring_path,
            keyring.to_json().map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        Ok(api)
    }
}

fn main() {
    let api = match open_api() {
        Ok(api) => Arc::new(Mutex::new(api)),
        Err(error) => {
            eprintln!("server di anteprima: {error}");
            std::process::exit(1);
        }
    };
    let listener = match TcpListener::bind("127.0.0.1:8787") {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("server di anteprima: impossibile ascoltare su 127.0.0.1:8787: {error}");
            std::process::exit(1);
        }
    };
    println!(
        "server di anteprima pronto su http://127.0.0.1:8787 (archivio: {})",
        dev_dir().display()
    );
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let api = Arc::clone(&api);
                std::thread::spawn(move || {
                    let _ = handle(stream, api);
                });
            }
            Err(error) => eprintln!("connessione rifiutata: {error}"),
        }
    }
}

fn handle(mut stream: TcpStream, api: Arc<Mutex<Api>>) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let (method, path, body) = match read_request(&mut stream) {
        Ok(request) => request,
        Err(error) => return respond(&mut stream, 400, error_body("malformed_request", error)),
    };

    match (method.as_str(), path.as_str()) {
        ("GET", "/api/health") => respond(
            &mut stream,
            200,
            json!({"ok": true, "storage": dev_dir().display().to_string()}),
        ),
        ("GET", "/api/bundle") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match bundle_for(&guard, today()) {
                Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/transactions/add") => {
            let request: NewTransaction = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            if let Err(error) = guard.add_transaction(&request) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/transactions/update") => {
            let request: UpdateTransaction = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            if let Err(error) = guard.update_transaction(&request) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/transactions/delete") => {
            let request: DeleteTransactionRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            if let Err(error) = guard.delete_transaction(&request.id) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/transactions/undo") => {
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let applied = match guard.undo() {
                Ok(applied) => applied,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &HistoryActionDto { applied, bundle }),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/transactions/redo") => {
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let applied = match guard.redo() {
                Ok(applied) => applied,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &HistoryActionDto { applied, bundle }),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/import/preview") => {
            let request: PreviewRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.preview_import(
                &request.account_id,
                &request.file_name,
                &request.content,
                request.mapping.as_ref(),
            ) {
                Ok(preview) => respond_json(&mut stream, 200, &preview),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/import/batches") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.import_batches() {
                Ok(batches) => respond_json(&mut stream, 200, &batches),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/rules") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.rules() {
                Ok(rules) => respond_json(&mut stream, 200, &rules),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/filters") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.saved_ledger_filters() {
                Ok(filters) => respond_json(&mut stream, 200, &filters),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/currency") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.currency_state() {
                Ok(state) => respond_json(&mut stream, 200, &state),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/securities/operation") => {
            let request: SecurityOperationInput = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            if let Err(error) = guard.execute_security_operation(&request) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/securities/price") => {
            let request: PriceInputDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let portfolio = match guard.save_security_price(&request) {
                Ok(portfolio) => portfolio,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &portfolio)
        }
        ("POST", "/api/securities/prices/import") => {
            let request: PriceImportRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let outcome = match guard.import_security_prices(&request) {
                Ok(outcome) => outcome,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &outcome)
        }
        ("GET", "/api/benchmarks") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.benchmarks() {
                Ok(benchmarks) => respond_json(&mut stream, 200, &benchmarks),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/benchmarks/import") => {
            let request: BenchmarkImportRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let benchmark = match guard.import_benchmark(&request) {
                Ok(benchmark) => benchmark,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &benchmark)
        }
        ("POST", "/api/benchmarks/compare") => {
            let request: BenchmarkComparisonRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.compare_benchmark(&request) {
                Ok(comparison) => respond_json(&mut stream, 200, &comparison),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/security") => {
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.security_state() {
                Ok(state) => respond_json(&mut stream, 200, &state),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/privacy") => {
            let request: PrivacyModeRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            if let Err(error) = guard.set_privacy_mode(request.enabled) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match guard.security_state() {
                Ok(state) => respond_json(&mut stream, 200, &state),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/auto-lock") => {
            let request: AutoLockRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            if let Err(error) = guard.set_auto_lock_minutes(request.minutes) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match guard.security_state() {
                Ok(state) => respond_json(&mut stream, 200, &state),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/password") => {
            let request: PasswordChangeRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let vault = SecurityVault::new(dev_dir().join("keys.json"));
            if let Err(error) = vault.change_password(&request) {
                return respond_error(&mut stream, error);
            }
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.security_state() {
                Ok(state) => respond_json(&mut stream, 200, &state),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/recovery/rotate") => {
            let request: CurrentPasswordRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let vault = SecurityVault::new(dev_dir().join("keys.json"));
            match vault.rotate_recovery(&request.current_password) {
                Ok(key) => respond_json(&mut stream, 200, &key),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/recover") => {
            let request: RecoveryUnlockRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let vault = SecurityVault::new(dev_dir().join("keys.json"));
            match vault.recover(&request) {
                Ok(key) => respond_json(&mut stream, 200, &key),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/verify") => {
            let request: VerifyPasswordRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let vault = SecurityVault::new(dev_dir().join("keys.json"));
            match vault.verify_password(&request.password) {
                Ok(true) => respond_json(&mut stream, 200, &json!({"ok": true})),
                Ok(false) => respond_error(
                    &mut stream,
                    cifra_api::ApiError::Conflict("password non corretta".into()),
                ),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/backup/export") => {
            let request: BackupExportRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.export_backup(&request) {
                Ok(backup) => respond_json(&mut stream, 200, &backup),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/backup/restore") => {
            let request: BackupRestoreRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.restore_backup(&request) {
                Ok(restored) => respond_json(&mut stream, 200, &restored),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/report/export") => {
            let request: ReportExportRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.export_report(&request) {
                Ok(file) => respond_json(&mut stream, 200, &file),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/currency/base") => {
            let request: BaseCurrencyRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let previous = match guard.app_state() {
                Ok(state) => state.base_currency,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.set_base_currency(&request.currency) {
                return respond_error(&mut stream, error);
            }
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            match current_bundle(&guard) {
                Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                Err(error) => {
                    let _ = guard.set_base_currency(&previous);
                    let _ = guard.save();
                    respond_error(&mut stream, error)
                }
            }
        }
        ("POST", "/api/currency/rate") => {
            let request: FxRateInputDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.save_fx_rate(&request) {
                Ok(state) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &state)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/currency/fetch") => {
            let request: FetchRatesRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.fetch_ecb_rates(request.consent) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/currency/fetch-yahoo") => {
            let request: FetchHistoryRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.fetch_yahoo_rates(request.consent, &request.from, &request.to) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/account/create") => {
            let request: NewAccountDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.create_account(&request) {
                Ok(_) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    match current_bundle(&guard) {
                        Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                        Err(error) => respond_error(&mut stream, error),
                    }
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/insights/silence") => {
            let request: InsightSilenceRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.set_insight_silenced(&request) {
                Ok(()) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    match current_bundle(&guard) {
                        Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                        Err(error) => respond_error(&mut stream, error),
                    }
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/insights/settings") => {
            let request: InsightSettingsDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let bundle = match guard.set_insight_settings(&request) {
                Ok(bundle) => bundle,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &bundle)
        }
        ("POST", "/api/billing/create") => {
            let request: NewInvoiceDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.create_invoice(&request) {
                Ok(_) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    match current_bundle(&guard) {
                        Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                        Err(error) => respond_error(&mut stream, error),
                    }
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/billing/pay") => {
            let request: InvoicePayDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.pay_invoice(&request) {
                Ok(_) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    match current_bundle(&guard) {
                        Ok(bundle) => respond_json(&mut stream, 200, &bundle),
                        Err(error) => respond_error(&mut stream, error),
                    }
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/currency/convert") => {
            let request: ConversionInputDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.convert_currency(&request) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    match current_bundle(&guard) {
                        Ok(bundle) => {
                            respond_json(&mut stream, 200, &ConversionOutcomeDto { result, bundle })
                        }
                        Err(error) => respond_error(&mut stream, error),
                    }
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/rules/save") => {
            let request: RuleInputDto = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.save_rule(&request) {
                Ok(rules) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &rules)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/rules/delete") => {
            let request: DeleteRuleRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.delete_rule(&request.id) {
                Ok(rules) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &rules)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/filters/save") => {
            let request: SavedLedgerFilterInput = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.save_ledger_filter(&request) {
                Ok(filters) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &filters)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/filters/delete") => {
            let request: DeleteLedgerFilterRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.delete_ledger_filter(&request.id) {
                Ok(filters) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &filters)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/amount/parse") => {
            let request: AmountParseRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.parse_amount(&request) {
                Ok(amount) => respond_json(&mut stream, 200, &amount),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/reconciliation") => {
            let request: ReconciliationRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.reconciliation(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/reconciliation/status") => {
            let request: ReconciliationUpdateRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.set_reconciliation(&request) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/import/undo") => {
            let request: UndoBatchRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            match guard.undo_import(&request.batch_id) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/import/commit") => {
            let request: CommitRequest = match serde_json::from_slice(&body) {
                Ok(request) => request,
                Err(error) => {
                    return respond(
                        &mut stream,
                        400,
                        error_body(
                            "malformed_request",
                            format!("richiesta non valida: {error}"),
                        ),
                    )
                }
            };
            let mut guard = match api.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return respond(
                        &mut stream,
                        500,
                        error_body("state_corrupt", "stato corrotto"),
                    )
                }
            };
            let result = guard.commit_import(
                &request.account_id,
                &request.file_name,
                &request.content,
                request.mapping.as_ref(),
                request.profile_name.as_deref(),
            );
            match result {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        _ => respond(
            &mut stream,
            404,
            error_body("not_found", "rotta non trovata"),
        ),
    }
}

fn read_request(stream: &mut TcpStream) -> Result<(String, String, Vec<u8>), String> {
    let mut data = Vec::new();
    let mut buffer = [0_u8; 8192];
    loop {
        let read = stream
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if read == 0 {
            return Err("richiesta troncata".into());
        }
        data.extend_from_slice(&buffer[..read]);
        if data.len() > MAX_BODY + 64 * 1024 {
            return Err("richiesta troppo grande".into());
        }
        if let Some(end) = data.windows(4).position(|window| window == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&data[..end]).to_string();
            let mut lines = head.lines();
            let request = lines.next().ok_or("riga di richiesta mancante")?;
            let mut parts = request.split_whitespace();
            let method = parts.next().unwrap_or_default().to_string();
            let path = parts.next().unwrap_or_default().to_string();
            let length = lines
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            if length > MAX_BODY {
                return Err("corpo della richiesta troppo grande".into());
            }
            let body_start = end + 4;
            while data.len() < body_start + length {
                let read = stream
                    .read(&mut buffer)
                    .map_err(|error| error.to_string())?;
                if read == 0 {
                    return Err("corpo troncato".into());
                }
                data.extend_from_slice(&buffer[..read]);
                if data.len() > MAX_BODY + 64 * 1024 {
                    return Err("richiesta troppo grande".into());
                }
            }
            return Ok((method, path, data[body_start..body_start + length].to_vec()));
        }
    }
}

fn respond(stream: &mut TcpStream, status: u16, value: serde_json::Value) -> std::io::Result<()> {
    let body = serde_json::to_vec(&value)
        .unwrap_or_else(|_| b"{\"code\":\"server_error\",\"error\":\"json\"}".to_vec());
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        409 => "Conflict",
        502 => "Bad Gateway",
        422 => "Unprocessable Entity",
        _ => "Internal Server Error",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    stream.flush()
}

fn respond_json<T: serde::Serialize>(
    stream: &mut TcpStream,
    status: u16,
    value: &T,
) -> std::io::Result<()> {
    match serde_json::to_value(value) {
        Ok(value) => respond(stream, status, value),
        Err(error) => respond(
            stream,
            500,
            error_body("server_error", format!("serializzazione: {error}")),
        ),
    }
}

/// Corpo d'errore stabile: codice per il client e messaggio tecnico.
fn error_body(code: &str, message: impl Into<String>) -> serde_json::Value {
    json!({"code": code, "error": message.into()})
}

fn respond_error(stream: &mut TcpStream, error: cifra_api::ApiError) -> std::io::Result<()> {
    let status = match &error {
        cifra_api::ApiError::Invalid(_)
        | cifra_api::ApiError::Import(_)
        | cifra_api::ApiError::Domain(_) => 422,
        cifra_api::ApiError::NotFound(_) => 404,
        cifra_api::ApiError::Conflict(_) => 409,
        cifra_api::ApiError::Network(_) => 502,
        _ => 500,
    };
    respond(stream, status, error_body(error.code(), error.to_string()))
}
