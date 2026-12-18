//! Server HTTP **solo loopback** per l'anteprima web.
//!
//! La preview non contiene logica finanziaria: chiama lo stesso motore Rust
//! usato da Tauri. L'archivio è un vault di sviluppo in `target/cifra-dev`,
//! con password fissa e dati dimostrativi. Non è un componente distribuibile.

#![forbid(unsafe_code)]

use cifra_api::{
    bundle_for, seed_demo, ActivitySummaryRequest, AgendaRequest, AllocationRequest,
    AmountParseRequest, AnnualTaxRequest, Api, ArchiveReportRequest, AutoLockRequest,
    BacktestRequest, BackupExportRequest, BackupRestoreRequest, BenchmarkComparisonRequest,
    BenchmarkImportRequest, BenchmarkYahooRequest, BondLadderConfigDto, BondLadderPlanRequest,
    BondLadderRequest, BudgetRequest, BudgetSetRequest, CashflowRequest, CategoriesRequest,
    CategoryEssentialRequest, CategoryTagRequest, ChronologyRequest, ClearDeductibleTagRequest,
    ComparisonRequest, ConversionInputDto, ConversionOutcomeDto, CostsRequest,
    CreateCustomerRequest, CreditsRequest, CurrencyReportRequest, DebtsRequest, DeclarationRequest,
    DecumulationRequest, DeductibleRequest, DemoBundle, DocumentsRequest, EnvelopeDeleteRequest,
    EnvelopeSaveRequest, EnvelopesRequest, EvolutionRequest, ExpensesRequest,
    FireMonteCarloRequest, FlowEntriesRequest, FlowsRequest, DtiRequest, FxRateInputDto, GrowthRequest, PayoffRequest, RentBuyRequest, SalaryRequest,
    HistoryActionDto, ImportMappingDto, IncomeOverviewRequest, InsightSettingsDto,
    InsightSilenceRequest, InsightsRequest, InvoicePayDto, LedgerSelectionRequest,
    LifeEventDeleteRequest, LifeEventSaveRequest, LifeLineRequest, LotsRequest,
    MifidAdequacyRequest, MifidBankHistoryDto, MifidReportRequest, MonteCarloRequest,
    MortgageSimulatorRequest, NetworkConsentRequest, NetworkRequest, NewAccountDto, NewInvoiceDto,
    NewTransaction, PassiveIncomeRequest, PassphraseRequest, PasswordChangeRequest,
    PasswordStrengthRequest, PayeeMergeRequest, PayeesRequest, PensionRequest, PerformanceRequest,
    PolicyDeleteRequest, PolicySaveRequest, PortfolioRegisterRequest, PriceImportRequest,
    PriceInputDto, PrivacyModeRequest, ProfileHistoryRequest, ProfileRequest,
    PropertyAnalysisRequest, PropertyConfigDto, PropertyPortfolioRequest, RealizedRequest,
    RebalanceRequest, RebalanceTargetsSetRequest, ReconciliationRequest,
    ReconciliationUpdateRequest, RecoveryUnlockRequest, ReportExportRequest, RiskRequest,
    RuleInputDto, RuleTestsRequest, SavedLedgerFilterInput, SavingsRequest, ScenarioCompareRequest,
    ScenarioDeleteRequest, ScenarioSaveRequest, ScheduleDeleteRequest, ScheduleRequest,
    ScheduleSetRequest, SearchRequest, SecurityCardRequest, SecurityOperationInput,
    SecurityOperationsRequest, SecurityVault, SellSimulatorRequest, SetDeductibleTagRequest,
    TaxDeadlinesRequest, TaxRulesRequest, TransferExportRequest, TransferFileRequest,
    TransferRequest, UpdateTransaction, VaultDeleteRequest, VaultDownloadRequest, VaultRequest,
    VaultSaveRequest, VehiclesRequest, VerifyPasswordRequest, YahooPriceImportRequest,
    YahooSeriesRequest,
};
use cifra_crypto::{wipe_string, Argon2Params, Keyring};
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
struct MnyImportRequest {
    file_name: String,
    content_base64: String,
}

#[derive(Deserialize)]
struct MifidLiveRequest {
    as_of: Option<String>,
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
struct YahooSeriesHttpRequest {
    consent: bool,
    symbol: String,
    range: String,
    interval: String,
    ttl_seconds: Option<u32>,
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

/// La preview e2e fissa anche l'ora dell'ultimo sblocco: senza, ogni avvio del
/// server cambiava la riga "Ultimo sblocco" e gli scatti visivi non tornavano.
fn unlock_stamp() -> String {
    format!("{}T09:41:00Z", today())
}

/// La matrice visiva e2e usa un secondo server con archivio proprio, così le
/// schermate non vedono le scritture del resto della suite.
fn dev_port() -> u16 {
    std::env::var("CIFRA_DEV_PORT")
        .ok()
        .and_then(|value| value.trim().parse::<u16>().ok())
        .unwrap_or(8787)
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
        let mut api =
            Api::open(&vault_path, dek, Currency::EUR).map_err(|error| error.to_string())?;
        api.set_yahoo_cache_dir(dir.join("yahoo-cache"));
        // Come il guscio: aprire l'archivio registra l'ora dell'ultimo sblocco.
        api.note_unlock_at(&unlock_stamp())
            .map_err(|error| error.to_string())?;
        Ok(api)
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
        // `CIFRA_DEV_EMPTY=1` crea l'archivio senza dati demo: serve al giro
        // esporta → reimporta, che parte da un archivio pulito (ARC-3).
        if std::env::var("CIFRA_DEV_EMPTY").is_err() {
            seed_demo(api.store_mut()).map_err(|error| error.to_string())?;
        }
        api.save().map_err(|error| error.to_string())?;
        std::fs::write(
            &keyring_path,
            keyring.to_json().map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        api.set_yahoo_cache_dir(dir.join("yahoo-cache"));
        api.note_unlock_at(&unlock_stamp())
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
    let address = format!("127.0.0.1:{}", dev_port());
    let listener = match TcpListener::bind(&address) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("server di anteprima: impossibile ascoltare su {address}: {error}");
            std::process::exit(1);
        }
    };
    println!(
        "server di anteprima pronto su http://{address} (archivio: {})",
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
        ("POST", "/api/import/mny/preview") => {
            let request: MnyImportRequest = match serde_json::from_slice(&body) {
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
            match guard.preview_mny_import(&request.file_name, &request.content_base64) {
                Ok(preview) => respond_json(&mut stream, 200, &preview),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/import/mny/commit") => {
            let request: MnyImportRequest = match serde_json::from_slice(&body) {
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
            match guard.commit_mny_import(&request.file_name, &request.content_base64) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/import/rendiconti/preview") => {
            let request: MnyImportRequest = match serde_json::from_slice(&body) {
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
            match guard.preview_rendiconti_import(&request.file_name, &request.content_base64) {
                Ok(preview) => respond_json(&mut stream, 200, &preview),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/import/rendiconti/commit") => {
            let request: MnyImportRequest = match serde_json::from_slice(&body) {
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
            match guard.commit_rendiconti_import(&request.file_name, &request.content_base64) {
                Ok(result) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &result)
                }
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
        ("POST", "/api/benchmarks/yahoo") => {
            let request: BenchmarkYahooRequest = match serde_json::from_slice(&body) {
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
            let benchmark = match guard.import_yahoo_benchmark(&request) {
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
        ("POST", "/api/bonds/ladder") => {
            let request: BondLadderRequest = match serde_json::from_slice(&body) {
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
            match guard.bond_ladder(&request) {
                Ok(analysis) => respond_json(&mut stream, 200, &analysis),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/monte-carlo") => {
            let request: MonteCarloRequest = match serde_json::from_slice(&body) {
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
            match guard.monte_carlo(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/ledger/selection") => {
            let request: LedgerSelectionRequest = match serde_json::from_slice(&body) {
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
            match guard.ledger_selection(&request) {
                Ok(selection) => respond_json(&mut stream, 200, &selection),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/reports/mifid") => {
            let request: MifidReportRequest = match serde_json::from_slice(&body) {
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
            match guard.mifid_report(request.year) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/reports/mifid-history") => {
            let request: MifidLiveRequest =
                serde_json::from_slice(&body).unwrap_or(MifidLiveRequest { as_of: None });
            let date = request
                .as_of
                .as_deref()
                .and_then(|value| {
                    chrono::NaiveDate::parse_from_str(value.trim(), "%d/%m/%Y")
                        .or_else(|_| chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d"))
                        .ok()
                })
                .unwrap_or_else(today);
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
            match guard.mifid_history(date) {
                Ok(history) => respond_json(&mut stream, 200, &history),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/reports/mifid-bank") => {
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
            match guard.mifid_bank_history() {
                Ok(history) => respond_json(&mut stream, 200, &history),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/reports/mifid-bank") => {
            let request: MifidBankHistoryDto = match serde_json::from_slice(&body) {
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
            let saved = match guard.set_mifid_bank_history(&request) {
                Ok(saved) => saved,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &saved)
        }
        ("POST", "/api/reports/mifid-live") => {
            let request: MifidLiveRequest =
                serde_json::from_slice(&body).unwrap_or(MifidLiveRequest { as_of: None });
            let date = request
                .as_of
                .as_deref()
                .and_then(|value| {
                    chrono::NaiveDate::parse_from_str(value.trim(), "%d/%m/%Y")
                        .or_else(|_| chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d"))
                        .ok()
                })
                .unwrap_or_else(today);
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
            match guard.mifid_live(date) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/mifid-adequacy") => {
            let request: MifidAdequacyRequest = match serde_json::from_slice(&body) {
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
            match guard.mifid_adequacy(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/profile") => {
            let request: ProfileRequest = match serde_json::from_slice(&body) {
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
            match guard.profile(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/profile/save") => {
            let request: ProfileRequest = match serde_json::from_slice(&body) {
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
            match guard.profile_save(&request) {
                Ok(report) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &report)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/profile/history") => {
            let request: ProfileHistoryRequest = match serde_json::from_slice(&body) {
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
            match guard.profile_history(&request) {
                Ok(history) => respond_json(&mut stream, 200, &history),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/fire") => {
            let request: FireMonteCarloRequest = match serde_json::from_slice(&body) {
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
            match guard.fire_monte_carlo(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/planning/fire-config") => {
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
            match guard.fire_config() {
                Ok(config) => respond_json(&mut stream, 200, &config),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/fire-config") => {
            let request: FireMonteCarloRequest = match serde_json::from_slice(&body) {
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
            let saved = match guard.set_fire_config(&request) {
                Ok(saved) => saved,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &saved)
        }
        ("GET", "/api/property/config") => {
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
            match guard.property_config() {
                Ok(config) => respond_json(&mut stream, 200, &config),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/property/config") => {
            let request: PropertyConfigDto = match serde_json::from_slice(&body) {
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
            let saved = match guard.set_property_config(&request) {
                Ok(saved) => saved,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &saved)
        }
        ("POST", "/api/property/analysis") => {
            let request: PropertyAnalysisRequest = match serde_json::from_slice(&body) {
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
            match guard.property_analysis(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/property/portfolio-analysis") => {
            let request: PropertyPortfolioRequest = match serde_json::from_slice(&body) {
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
            match guard.property_portfolio_analysis(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/bonds/plan") => {
            let request: BondLadderPlanRequest = match serde_json::from_slice(&body) {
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
            match guard.bond_ladder_plan(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("GET", "/api/bonds/plan-config") => {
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
            match guard.bond_ladder_config() {
                Ok(config) => respond_json(&mut stream, 200, &config),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/bonds/plan-config") => {
            let request: BondLadderConfigDto = match serde_json::from_slice(&body) {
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
            let saved = match guard.set_bond_ladder_config(&request) {
                Ok(saved) => saved,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &saved)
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
        ("GET", "/api/data/state") => {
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
            match guard.data_state() {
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
            let mut request: PasswordChangeRequest = match serde_json::from_slice(&body) {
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
            let outcome = vault.change_password(&request);
            wipe_string(&mut request.current_password);
            wipe_string(&mut request.new_password);
            if let Err(error) = outcome {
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
            let mut request: CurrentPasswordRequest = match serde_json::from_slice(&body) {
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
            let outcome = vault.rotate_recovery(&request.current_password);
            wipe_string(&mut request.current_password);
            match outcome {
                Ok(key) => respond_json(&mut stream, 200, &key),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/recover") => {
            let mut request: RecoveryUnlockRequest = match serde_json::from_slice(&body) {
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
            let outcome = vault.recover(&request);
            wipe_string(&mut request.recovery_key);
            wipe_string(&mut request.new_password);
            match outcome {
                Ok(key) => respond_json(&mut stream, 200, &key),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/strength") => {
            let request: PasswordStrengthRequest = match serde_json::from_slice(&body) {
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
            respond_json(&mut stream, 200, &cifra_api::password_strength(&request))
        }
        ("POST", "/api/security/passphrase") => {
            let request: PassphraseRequest = match serde_json::from_slice(&body) {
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
            match cifra_api::passphrase_generate(&request) {
                Ok(phrase) => respond_json(&mut stream, 200, &phrase),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/security/verify") => {
            let mut request: VerifyPasswordRequest = match serde_json::from_slice(&body) {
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
            let outcome = vault.verify_password(&request.password);
            wipe_string(&mut request.password);
            match outcome {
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
        ("POST", "/api/market/yahoo-series") => {
            let request: YahooSeriesHttpRequest = match serde_json::from_slice(&body) {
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
            let request = YahooSeriesRequest {
                consent: request.consent,
                symbol: request.symbol,
                range: request.range,
                interval: request.interval,
                ttl_seconds: request.ttl_seconds,
            };
            match guard.yahoo_series(&request) {
                Ok(result) => respond_json(&mut stream, 200, &result),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/market/yahoo-prices") => {
            let request: YahooPriceImportRequest = match serde_json::from_slice(&body) {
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
            match guard.import_yahoo_prices(&request) {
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
        ("POST", "/api/insights") => {
            let request: InsightsRequest = match serde_json::from_slice(&body) {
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
            match guard.insights(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/envelopes") => {
            let request: EnvelopesRequest = match serde_json::from_slice(&body) {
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
            match guard.envelopes(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/envelopes/save") => {
            let request: EnvelopeSaveRequest = match serde_json::from_slice(&body) {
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
            let report = match guard.envelope_save(&request) {
                Ok(report) => report,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &report)
        }
        ("POST", "/api/envelopes/delete") => {
            let request: EnvelopeDeleteRequest = match serde_json::from_slice(&body) {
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
            let report = match guard.envelope_delete(&request) {
                Ok(report) => report,
                Err(error) => return respond_error(&mut stream, error),
            };
            if let Err(error) = guard.save() {
                return respond_error(&mut stream, error);
            }
            respond_json(&mut stream, 200, &report)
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
        ("POST", "/api/payees") => {
            let request: PayeesRequest = match serde_json::from_slice(&body) {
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
            match guard.payees(&request) {
                Ok(payees) => respond_json(&mut stream, 200, &payees),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/compare") => {
            let request: ComparisonRequest = match serde_json::from_slice(&body) {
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
            match guard.compare(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/cashflow") => {
            let request: CashflowRequest = match serde_json::from_slice(&body) {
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
            match guard.cashflow(&request) {
                Ok(forecast) => respond_json(&mut stream, 200, &forecast),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/savings") => {
            let request: SavingsRequest = match serde_json::from_slice(&body) {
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
            match guard.savings(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/schedule/delete") => {
            let request: ScheduleDeleteRequest = match serde_json::from_slice(&body) {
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
            match guard.schedule_delete(&request) {
                Ok(calendar) => respond_json(&mut stream, 200, &calendar),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/schedule/set") => {
            let request: ScheduleSetRequest = match serde_json::from_slice(&body) {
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
            match guard.schedule_set(&request) {
                Ok(calendar) => respond_json(&mut stream, 200, &calendar),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/schedule") => {
            let request: ScheduleRequest = match serde_json::from_slice(&body) {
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
            match guard.schedule(&request) {
                Ok(calendar) => respond_json(&mut stream, 200, &calendar),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/agenda") => {
            let request: AgendaRequest = match serde_json::from_slice(&body) {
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
            match guard.agenda(&request) {
                Ok(agenda) => respond_json(&mut stream, 200, &agenda),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/annual") => {
            let request: AnnualTaxRequest = match serde_json::from_slice(&body) {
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
            match guard.annual_tax(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/realized") => {
            let request: RealizedRequest = match serde_json::from_slice(&body) {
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
            match guard.realized(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/declaration") => {
            let request: DeclarationRequest = match serde_json::from_slice(&body) {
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
            match guard.declaration(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/debts") => {
            let request: DebtsRequest = match serde_json::from_slice(&body) {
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
            match guard.debts(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/sell-simulator") => {
            let request: SellSimulatorRequest = match serde_json::from_slice(&body) {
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
            match guard.sell_simulator(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/portfolio/income") => {
            let request: PassiveIncomeRequest = match serde_json::from_slice(&body) {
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
            match guard.investment_income(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/portfolio/allocation") => {
            let request: AllocationRequest = match serde_json::from_slice(&body) {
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
            match guard.allocation(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/portfolio/rebalance") => {
            let request: RebalanceRequest = match serde_json::from_slice(&body) {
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
            match guard.rebalance(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/portfolio/rebalance/targets") => {
            let request: RebalanceTargetsSetRequest = match serde_json::from_slice(&body) {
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
            match guard.rebalance_targets_set(&request) {
                Ok(report) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &report)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/settings/network") => {
            let request: NetworkRequest = match serde_json::from_slice(&body) {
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
            match guard.network(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/settings/network/consent") => {
            let request: NetworkConsentRequest = match serde_json::from_slice(&body) {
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
            match guard.set_network_consent(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/settings/currency") => {
            let request: CurrencyReportRequest = match serde_json::from_slice(&body) {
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
            let as_of = match cifra_api::parse_date(&request.as_of) {
                Ok(as_of) => as_of,
                Err(error) => return respond_error(&mut stream, error),
            };
            match guard.currency(as_of) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/plan/backtest") => {
            let request: BacktestRequest = match serde_json::from_slice(&body) {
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
            match guard.backtest(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/deductible") => {
            let request: DeductibleRequest = match serde_json::from_slice(&body) {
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
            match guard.deductible(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/deductible/set") => {
            let request: SetDeductibleTagRequest = match serde_json::from_slice(&body) {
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
            match guard.deductible_set(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/deductible/clear") => {
            let request: ClearDeductibleTagRequest = match serde_json::from_slice(&body) {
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
            match guard.deductible_clear(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/plan/growth") => {
            let request: GrowthRequest = match serde_json::from_slice(&body) {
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
            match guard.growth(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/plan/salary") => {
            let request: SalaryRequest = match serde_json::from_slice(&body) {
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
            match guard.salary(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/plan/dti") => {
            let request: DtiRequest = match serde_json::from_slice(&body) {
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
            match guard.dti(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/plan/rentbuy") => {
            let request: RentBuyRequest = match serde_json::from_slice(&body) {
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
            match guard.rentbuy(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/plan/payoff") => {
            let request: PayoffRequest = match serde_json::from_slice(&body) {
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
            match guard.payoff(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/deadlines") => {
            let request: TaxDeadlinesRequest = match serde_json::from_slice(&body) {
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
            match guard.tax_deadlines(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/tax/rules") => {
            let request: TaxRulesRequest = match serde_json::from_slice(&body) {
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
            match guard.tax_rules(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/search") => {
            let request: SearchRequest = match serde_json::from_slice(&body) {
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
            match guard.search(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/chronology") => {
            let request: ChronologyRequest = match serde_json::from_slice(&body) {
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
            match guard.chronology(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/transfer") => {
            let request: TransferRequest = match serde_json::from_slice(&body) {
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
            match guard.transfer(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/transfer/export") => {
            let request: TransferExportRequest = match serde_json::from_slice(&body) {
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
            match guard.transfer_export(&request) {
                Ok(report) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &report)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/transfer/preview") => {
            let request: TransferFileRequest = match serde_json::from_slice(&body) {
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
            match guard.transfer_preview(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/transfer/import") => {
            let request: TransferFileRequest = match serde_json::from_slice(&body) {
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
            match guard.transfer_import(&request) {
                Ok(report) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &report)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/vault") => {
            let request: VaultRequest = match serde_json::from_slice(&body) {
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
            match guard.vault(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/vault/save") => {
            let request: VaultSaveRequest = match serde_json::from_slice(&body) {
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
            match guard.vault_save(&request) {
                Ok(report) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &report)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/vault/delete") => {
            let request: VaultDeleteRequest = match serde_json::from_slice(&body) {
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
            match guard.vault_delete(&request) {
                Ok(report) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &report)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/vault/download") => {
            let request: VaultDownloadRequest = match serde_json::from_slice(&body) {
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
            match guard.vault_download(&request) {
                Ok(file) => respond_json(&mut stream, 200, &file),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/risk") => {
            let request: RiskRequest = match serde_json::from_slice(&body) {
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
            match guard.risk(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/costs") => {
            let request: CostsRequest = match serde_json::from_slice(&body) {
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
            match guard.costs(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/risk/policy/save") => {
            let request: PolicySaveRequest = match serde_json::from_slice(&body) {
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
            match guard.policy_save(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/risk/policy/delete") => {
            let request: PolicyDeleteRequest = match serde_json::from_slice(&body) {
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
            match guard.policy_delete(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/portfolio/performance") => {
            let request: PerformanceRequest = match serde_json::from_slice(&body) {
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
            match guard.performance(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/wealth/evolution") => {
            let request: EvolutionRequest = match serde_json::from_slice(&body) {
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
            match guard.evolution(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/wealth/vehicles") => {
            let request: VehiclesRequest = match serde_json::from_slice(&body) {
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
            match guard.vehicles(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/wealth/pension") => {
            let request: PensionRequest = match serde_json::from_slice(&body) {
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
            match guard.pension(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/wealth/credits") => {
            let request: CreditsRequest = match serde_json::from_slice(&body) {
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
            match guard.credits(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/decumulation") => {
            let request: DecumulationRequest = match serde_json::from_slice(&body) {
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
            match guard.decumulation(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/mortgage-simulator") => {
            let request: MortgageSimulatorRequest = match serde_json::from_slice(&body) {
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
            match guard.mortgage_simulator(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/lifeline") => {
            let request: LifeLineRequest = match serde_json::from_slice(&body) {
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
            match guard.lifeline(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/life-events") => {
            let request: LifeEventSaveRequest = match serde_json::from_slice(&body) {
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
            match guard.life_event_save(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/life-events/delete") => {
            let request: LifeEventDeleteRequest = match serde_json::from_slice(&body) {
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
            match guard.life_event_delete(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/activity/summary") => {
            let request: ActivitySummaryRequest = match serde_json::from_slice(&body) {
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
            match guard.activity_summary(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/activity/documents") => {
            let request: DocumentsRequest = match serde_json::from_slice(&body) {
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
            match guard.activity_documents(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/activity/counterparties") => {
            let request: DocumentsRequest = match serde_json::from_slice(&body) {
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
            match guard.activity_counterparties(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/activity/customers/create") => {
            let request: CreateCustomerRequest = match serde_json::from_slice(&body) {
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
            match guard.create_customer(&request) {
                Ok(created) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &created)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/activity/open-items") => {
            let request: DocumentsRequest = match serde_json::from_slice(&body) {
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
            match guard.activity_open_items(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/archive/report") => {
            let request: ArchiveReportRequest = match serde_json::from_slice(&body) {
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
            match guard.archive_report(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/scenarios/compare") => {
            let request: ScenarioCompareRequest = match serde_json::from_slice(&body) {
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
            match guard.scenario_compare(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/scenarios") => {
            let request: ScenarioSaveRequest = match serde_json::from_slice(&body) {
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
            match guard.scenario_save(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/planning/scenarios/delete") => {
            let request: ScenarioDeleteRequest = match serde_json::from_slice(&body) {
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
            match guard.scenario_delete(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/portfolio/register") => {
            let request: PortfolioRegisterRequest = match serde_json::from_slice(&body) {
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
            match guard.portfolio_register(&request) {
                Ok(register) => respond_json(&mut stream, 200, &register),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/securities/card") => {
            let request: SecurityCardRequest = match serde_json::from_slice(&body) {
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
            match guard.security_card(&request) {
                Ok(card) => respond_json(&mut stream, 200, &card),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/securities/operations") => {
            let request: SecurityOperationsRequest = match serde_json::from_slice(&body) {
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
            match guard.security_operations(&request) {
                Ok(operations) => respond_json(&mut stream, 200, &operations),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/securities/lots") => {
            let request: LotsRequest = match serde_json::from_slice(&body) {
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
            match guard.security_lots(&request) {
                Ok(lots) => respond_json(&mut stream, 200, &lots),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/budget/set") => {
            let request: BudgetSetRequest = match serde_json::from_slice(&body) {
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
            match guard.budget_set(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/budget") => {
            let request: BudgetRequest = match serde_json::from_slice(&body) {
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
            match guard.budget(&request) {
                Ok(report) => respond_json(&mut stream, 200, &report),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/expenses/overview") => {
            let request: ExpensesRequest = match serde_json::from_slice(&body) {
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
            match guard.expenses(&request) {
                Ok(expenses) => respond_json(&mut stream, 200, &expenses),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/income/overview") => {
            let request: IncomeOverviewRequest = match serde_json::from_slice(&body) {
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
            match guard.income_overview(&request) {
                Ok(overview) => respond_json(&mut stream, 200, &overview),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/flows") => {
            let request: FlowsRequest = match serde_json::from_slice(&body) {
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
            match guard.flows(&request) {
                Ok(flows) => respond_json(&mut stream, 200, &flows),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/flows/entries") => {
            let request: FlowEntriesRequest = match serde_json::from_slice(&body) {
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
            match guard.flow_entries(&request) {
                Ok(entries) => respond_json(&mut stream, 200, &entries),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/categories/overview") => {
            let request: CategoriesRequest = match serde_json::from_slice(&body) {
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
            match guard.categories_overview(&request) {
                Ok(overview) => respond_json(&mut stream, 200, &overview),
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/categories/essential") => {
            let request: CategoryEssentialRequest = match serde_json::from_slice(&body) {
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
            match guard.category_essential(&request) {
                Ok(overview) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &overview)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/categories/tag") => {
            let request: CategoryTagRequest = match serde_json::from_slice(&body) {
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
            match guard.category_tag(&request) {
                Ok(overview) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &overview)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/payees/merge") => {
            let request: PayeeMergeRequest = match serde_json::from_slice(&body) {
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
            match guard.payee_merge(&request) {
                Ok(merged) => {
                    if let Err(error) = guard.save() {
                        return respond_error(&mut stream, error);
                    }
                    respond_json(&mut stream, 200, &merged)
                }
                Err(error) => respond_error(&mut stream, error),
            }
        }
        ("POST", "/api/rules/tests") => {
            let request: RuleTestsRequest = match serde_json::from_slice(&body) {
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
            match guard.rule_tests(&request) {
                Ok(tests) => respond_json(&mut stream, 200, &tests),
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
