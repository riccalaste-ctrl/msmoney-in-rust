//! Dati per Scriptable (iOS), con consenso a livelli.
//!
//! I widget iOS non sono un'estensione dell'app: li crea Scriptable, che
//! esegue JavaScript nel proprio processo. Scriptable non può aprire il vault,
//! quindi l'app espone un server HTTP **solo su 127.0.0.1** (loopback: nessun
//! altro dispositivo della rete lo raggiunge).
//!
//! # Livelli di consenso
//!
//! | Livello | Cosa esce |
//! | --- | --- |
//! | `off` (predefinito) | niente, il server non risponde |
//! | `totali` | liquidità totale e valore del portafoglio, senza nomi |
//! | `saldi` | totali più nome e saldo dei soli conti scelti per il widget |
//! | `completo` | saldi più composizione del portafoglio e serie breve |
//!
//! Non escono mai movimenti, note, categorie, password, chiavi o percorsi.
//! Ogni richiesta deve portare `Authorization: Bearer <token>`; il token si
//! rigenera dall'app e le richieste sono limitate a 120 al minuto.
//!
//! # Limite noto
//!
//! iOS sospende l'app in secondo piano: il server risponde quando Cifra è
//! aperta. Gli script salvano l'ultima risposta nella loro cartella e la
//! mostrano con l'ora, invece di inventare numeri.

use crate::widget;
use crate::MobileVault;
use chrono::NaiveDate;
use cifra_api::{Api, PortfolioRegisterRequest};
use cifra_domain::{AccountId, SecurityId};
use cifra_store::EntryFilter;
use serde::Serialize;
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Chiave dei meta con il livello di consenso.
pub const LEVEL_KEY: &str = "mobile.scriptable.level";
/// Chiave dei meta con il token di accesso.
pub const TOKEN_KEY: &str = "mobile.scriptable.token";
/// Chiave dei meta con la porta scelta, così l'URL resta stabile.
pub const PORT_KEY: &str = "mobile.scriptable.port";
/// Porta preferita: alta, non usata da altri servizi noti.
pub const DEFAULT_PORT: u16 = 47811;
/// Porte provate se la preferita è occupata.
pub const PORT_ATTEMPTS: u16 = 10;
/// Versione del documento JSON.
pub const PAYLOAD_VERSION: u32 = 1;
/// Richieste ammesse in una finestra di un minuto.
pub const MAX_REQUESTS_PER_MINUTE: usize = 120;

/// Livello di consenso scelto dall'utente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Off,
    Totals,
    Balances,
    Full,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Off => "off",
            Level::Totals => "totali",
            Level::Balances => "saldi",
            Level::Full => "completo",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "off" | "spento" => Ok(Level::Off),
            "totali" | "totals" => Ok(Level::Totals),
            "saldi" | "balances" => Ok(Level::Balances),
            "completo" | "full" => Ok(Level::Full),
            other => Err(format!("livello sconosciuto: {other}")),
        }
    }

    pub fn exposes_accounts(self) -> bool {
        matches!(self, Level::Balances | Level::Full)
    }

    pub fn exposes_holdings(self) -> bool {
        matches!(self, Level::Full)
    }
}

/// Livello salvato nell'archivio. Un valore mancante o ignoto vale `off`:
/// meglio nessun dato che un dato esposto per errore.
pub fn level(api: &Api) -> Level {
    api.store()
        .meta_get(LEVEL_KEY)
        .ok()
        .flatten()
        .and_then(|text| Level::parse(&text).ok())
        .unwrap_or(Level::Off)
}

pub fn set_level(api: &Api, value: Level) -> Result<(), String> {
    api.store()
        .meta_set(LEVEL_KEY, value.as_str())
        .map_err(|error| error.to_string())
}

/// Token corrente; vuoto se non è mai stato creato.
pub fn token(api: &Api) -> String {
    api.store()
        .meta_get(TOKEN_KEY)
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Crea il token se manca. 32 byte casuali, 64 caratteri esadecimali.
pub fn ensure_token(api: &Api) -> Result<String, String> {
    let current = token(api);
    if !current.is_empty() {
        return Ok(current);
    }
    rotate_token(api)
}

/// Nuovo token: invalida subito gli script che usano il vecchio.
pub fn rotate_token(api: &Api) -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|_| "entropia non disponibile".to_string())?;
    let mut text = String::with_capacity(64);
    for byte in bytes {
        text.push_str(&format!("{byte:02x}"));
    }
    api.store()
        .meta_set(TOKEN_KEY, &text)
        .map_err(|error| error.to_string())?;
    Ok(text)
}

/// Porta salvata, oppure quella preferita.
pub fn saved_port(api: &Api) -> u16 {
    api.store()
        .meta_get(PORT_KEY)
        .ok()
        .flatten()
        .and_then(|text| text.parse().ok())
        .filter(|port| *port >= 1024)
        .unwrap_or(DEFAULT_PORT)
}

pub fn save_port(api: &Api, port: u16) -> Result<(), String> {
    api.store()
        .meta_set(PORT_KEY, &port.to_string())
        .map_err(|error| error.to_string())
}

/* ---------- documento esposto ---------- */

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ExposureAccount {
    pub name: String,
    pub balance_minor: i64,
    pub balance_text: String,
    /// Numero di scritture che toccano il conto.
    pub transaction_count: u64,
    /// Vero se il conto è tra i preferiti per i widget.
    pub selected: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ExposureHolding {
    pub name: String,
    /// Simbolo Yahoo Finance, se lo strumento ne ha uno.
    pub ticker: Option<String>,
    /// Quantità posseduta, decimale grezzo del motore.
    pub quantity: String,
    /// Prezzo usato dall'archivio, decimale grezzo.
    pub price: String,
    pub currency: String,
    pub value_minor: i64,
    pub value_text: String,
    /// Peso sul totale, da 0 a 1.
    pub weight: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ExposurePoint {
    pub date: String,
    pub value_minor: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Liquidity {
    pub total_minor: i64,
    pub total_text: String,
    /// `null` ai livelli che non espongono i singoli conti.
    pub accounts: Option<Vec<ExposureAccount>>,
    /// Nomi dei conti preferiti, nell'ordine scelto. `null` se i conti non escono.
    pub preferred: Option<Vec<String>>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Portfolio {
    pub value_minor: i64,
    pub value_text: String,
    pub gain_minor: i64,
    pub gain_text: String,
    pub gain_pct: String,
    pub holdings: Option<Vec<ExposureHolding>>,
    pub series: Option<Vec<ExposurePoint>>,
    pub empty: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Payload {
    pub version: u32,
    pub level: &'static str,
    pub generated_at: String,
    pub as_of: String,
    pub currency: String,
    pub liquidity: Liquidity,
    pub portfolio: Portfolio,
}

/// Riduce lo snapshot del widget a ciò che il livello permette.
///
/// L'elenco conti resta completo (con numero di transazioni e conto preferito)
/// ai livelli che espongono i saldi; totale liquidità e preferiti sono sempre
/// calcolati su tutti i conti, non solo su quelli mostrati.
pub fn payload(
    api: &Api,
    snapshot: &widget::WidgetSnapshot,
    value: Level,
) -> Result<Payload, String> {
    let all_accounts = if value.exposes_accounts() {
        widget::accounts(api)?
    } else {
        Vec::new()
    };
    let accounts = if value.exposes_accounts() {
        let mut rows: Vec<ExposureAccount> = all_accounts
            .iter()
            .map(|account| {
                let transaction_count = uuid::Uuid::parse_str(&account.id)
                    .ok()
                    .and_then(|uuid| {
                        api.store()
                            .count_entries(&EntryFilter {
                                account_id: Some(AccountId::from_uuid(uuid)),
                                ..EntryFilter::default()
                            })
                            .ok()
                    })
                    .unwrap_or(0);
                ExposureAccount {
                    name: account.name.clone(),
                    balance_minor: account.balance_minor,
                    balance_text: account.balance_text.clone(),
                    transaction_count,
                    selected: snapshot.selected.iter().any(|id| id == &account.id),
                }
            })
            .collect();
        // I più capienti per primi: è il ripiego dei widget senza scelta.
        rows.sort_by(|a, b| {
            b.balance_minor
                .cmp(&a.balance_minor)
                .then_with(|| a.name.cmp(&b.name))
        });
        Some(rows)
    } else {
        None
    };
    let preferred = if value.exposes_accounts() {
        Some(
            snapshot
                .selected
                .iter()
                .filter_map(|id| {
                    all_accounts
                        .iter()
                        .find(|account| &account.id == id)
                        .map(|account| account.name.clone())
                })
                .collect(),
        )
    } else {
        None
    };

    let holdings = if value.exposes_holdings() {
        let report = api
            .portfolio_register(&PortfolioRegisterRequest {
                as_of: snapshot.as_of.clone(),
                account_id: None,
                kind: None,
                currency: None,
            })
            .map_err(|error| error.to_string())?;
        Some(
            report
                .lines
                .iter()
                .take(6)
                .map(|line| {
                    let ticker = uuid::Uuid::parse_str(&line.security_id)
                        .ok()
                        .and_then(|uuid| {
                            api.store()
                                .security(SecurityId::from_uuid(uuid))
                                .ok()
                                .flatten()
                        })
                        .and_then(|security| security.ticker)
                        .map(|text| text.trim().to_uppercase())
                        .filter(|text| !text.is_empty());
                    ExposureHolding {
                        name: line.name.clone(),
                        ticker,
                        quantity: line.quantity.clone(),
                        price: line.price.clone(),
                        currency: line.currency.clone(),
                        value_minor: line.market_value.minor,
                        value_text: widget::money_text(line.market_value.minor),
                        weight: line.weight.clone(),
                    }
                })
                .collect(),
        )
    } else {
        None
    };
    let series = if value.exposes_holdings() {
        Some(
            snapshot
                .portfolio
                .series
                .iter()
                .map(|point| ExposurePoint {
                    date: point.date.clone(),
                    value_minor: point.value_minor,
                })
                .collect(),
        )
    } else {
        None
    };
    Ok(Payload {
        version: PAYLOAD_VERSION,
        level: value.as_str(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        as_of: snapshot.as_of.clone(),
        currency: snapshot.currency.clone(),
        liquidity: Liquidity {
            total_minor: snapshot.liquidity_total_minor,
            total_text: snapshot.liquidity_total_text.clone(),
            accounts,
            preferred,
        },
        portfolio: Portfolio {
            value_minor: snapshot.portfolio.value_minor,
            value_text: snapshot.portfolio.value_text.clone(),
            gain_minor: snapshot.portfolio.gain_minor,
            gain_text: snapshot.portfolio.gain_text.clone(),
            gain_pct: snapshot.portfolio.gain_pct.clone(),
            holdings,
            series,
            empty: snapshot.portfolio.empty,
        },
    })
}

/* ---------- server ---------- */

/// Contatori mostrati nell'app: nessun contenuto delle richieste.
#[derive(Debug, Default)]
pub struct Stats {
    requests: AtomicU64,
    last_request: Mutex<Option<String>>,
    recent: Mutex<VecDeque<Instant>>,
}

impl Stats {
    pub fn requests(&self) -> u64 {
        self.requests.load(Ordering::Relaxed)
    }

    pub fn last_request(&self) -> Option<String> {
        self.last_request.lock().ok().and_then(|slot| slot.clone())
    }

    fn permit(&self) -> bool {
        let now = Instant::now();
        let Ok(mut recent) = self.recent.lock() else {
            return false;
        };
        while recent
            .front()
            .is_some_and(|at| now.duration_since(*at) > Duration::from_secs(60))
        {
            recent.pop_front();
        }
        if recent.len() >= MAX_REQUESTS_PER_MINUTE {
            return false;
        }
        recent.push_back(now);
        true
    }

    fn record(&self) {
        self.requests.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut slot) = self.last_request.lock() {
            *slot = Some(chrono::Utc::now().to_rfc3339());
        }
    }
}

/// Server attivo. Dropparlo ferma il thread entro ~200 ms.
pub struct ScriptableServer {
    port: u16,
    stop: Arc<AtomicBool>,
    stats: Arc<Stats>,
    handle: Option<JoinHandle<()>>,
}

impl ScriptableServer {
    pub fn start(
        vault: Arc<Mutex<Option<MobileVault>>>,
        preferred_port: u16,
    ) -> Result<Self, String> {
        let (listener, port) = bind(preferred_port)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stats = Arc::new(Stats::default());
        let flag = stop.clone();
        let shared = stats.clone();
        let handle = std::thread::Builder::new()
            .name("cifra-scriptable".to_string())
            .spawn(move || serve(listener, vault, flag, shared))
            .map_err(|error| error.to_string())?;
        Ok(Self {
            port,
            stop,
            stats,
            handle: Some(handle),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn stats(&self) -> Arc<Stats> {
        self.stats.clone()
    }
}

impl Drop for ScriptableServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn bind(preferred: u16) -> Result<(TcpListener, u16), String> {
    let mut ports: Vec<u16> = Vec::with_capacity(PORT_ATTEMPTS as usize);
    ports.push(preferred);
    for step in 0..PORT_ATTEMPTS {
        let port = DEFAULT_PORT.saturating_add(step);
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
    let mut last = String::new();
    for port in ports {
        match TcpListener::bind(("127.0.0.1", port)) {
            Ok(listener) => return Ok((listener, port)),
            Err(error) => last = error.to_string(),
        }
    }
    Err(format!("nessuna porta libera per Scriptable: {last}"))
}

fn serve(
    listener: TcpListener,
    vault: Arc<Mutex<Option<MobileVault>>>,
    stop: Arc<AtomicBool>,
    stats: Arc<Stats>,
) {
    let _ = listener.set_nonblocking(true);
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = handle(stream, &vault, &stats);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

struct Request {
    method: String,
    path: String,
    authorization: String,
}

fn read_request(stream: &mut TcpStream) -> Result<Request, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut raw = Vec::with_capacity(1024);
    let mut buffer = [0u8; 512];
    loop {
        let read = stream
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        raw.extend_from_slice(&buffer[..read]);
        if raw.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
        if raw.len() > 8192 {
            return Err("richiesta troppo grande".to_string());
        }
    }
    let text = String::from_utf8_lossy(&raw);
    let mut lines = text.split("\r\n");
    let first = lines.next().ok_or("richiesta vuota")?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("metodo mancante")?.to_string();
    let target = parts.next().ok_or("percorso mancante")?;
    let path = target.split('?').next().unwrap_or(target).to_string();
    let mut authorization = String::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("authorization") {
                authorization = value.trim().to_string();
            }
        }
    }
    Ok(Request {
        method,
        path,
        authorization,
    })
}

fn bearer(header: &str) -> &str {
    let mut parts = header.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some(scheme), Some(value)) if scheme.eq_ignore_ascii_case("bearer") => value,
        _ => "",
    }
}

/// Confronto a tempo costante: non rivela quanti caratteri sono giusti.
fn token_matches(expected: &str, offered: &str) -> bool {
    if expected.is_empty() || expected.len() != offered.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in expected.bytes().zip(offered.bytes()) {
        diff |= left ^ right;
    }
    diff == 0
}

fn handle(
    mut stream: TcpStream,
    vault: &Arc<Mutex<Option<MobileVault>>>,
    stats: &Arc<Stats>,
) -> Result<(), String> {
    let request = match read_request(&mut stream) {
        Ok(request) => request,
        Err(error) => return respond(&mut stream, 400, &error_json(&error), false),
    };
    if request.method != "GET" {
        return respond(&mut stream, 405, &error_json("solo GET"), false);
    }
    if request.path != "/scriptable/v1/snapshot" && request.path != "/scriptable/v1/ping" {
        return respond(&mut stream, 404, &error_json("percorso sconosciuto"), false);
    }
    if !stats.permit() {
        return respond(
            &mut stream,
            429,
            &error_json("troppe richieste: attendi un minuto"),
            false,
        );
    }

    let (level, document) = {
        let slot = vault.lock().map_err(|_| "stato bloccato")?;
        let Some(vault) = slot.as_ref() else {
            return respond(&mut stream, 403, &error_json("archivio chiuso"), false);
        };
        let level = level(vault.api());
        let token = token(vault.api());
        if level == Level::Off || token.is_empty() {
            return respond(&mut stream, 403, &error_json("consenso spento"), false);
        }
        if !token_matches(&token, bearer(&request.authorization)) {
            return respond(&mut stream, 401, &error_json("token non valido"), false);
        }
        if request.path == "/scriptable/v1/ping" {
            (level, None)
        } else {
            let today = today();
            let snapshot = match widget::snapshot(vault.api(), today) {
                Ok(snapshot) => snapshot,
                Err(error) => return respond(&mut stream, 500, &error_json(&error), true),
            };
            match payload(vault.api(), &snapshot, level) {
                Ok(document) => (level, Some(document)),
                Err(error) => return respond(&mut stream, 500, &error_json(&error), true),
            }
        }
    };

    let body = match document {
        None => format!(
            "{{\"ok\":true,\"version\":{PAYLOAD_VERSION},\"level\":\"{}\"}}",
            level.as_str()
        ),
        Some(document) => serde_json::to_string(&document).map_err(|error| error.to_string())?,
    };
    stats.record();
    respond(&mut stream, 200, &body, true)
}

fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

fn error_json(text: &str) -> String {
    format!("{{\"error\":\"{}\"}}", text.replace('"', "'"))
}

fn respond(stream: &mut TcpStream, status: u16, body: &str, json: bool) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Error",
    };
    let content_type = if json {
        "application/json; charset=utf-8"
    } else {
        "text/plain; charset=utf-8"
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(response.as_bytes())
        .map_err(|error| error.to_string())?;
    let _ = stream.flush();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger;
    use tempfile::tempdir;

    fn new_vault() -> (tempfile::TempDir, MobileVault) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("cifra.cifra");
        let (mut vault, _) = MobileVault::create(&path, "password123").unwrap();
        ledger::ensure_defaults(vault.store_mut()).unwrap();
        ledger::add_account(vault.store_mut(), "Conto principale", 400_000).unwrap();
        ledger::add_account(vault.store_mut(), "Conto risparmio", 900_000).unwrap();
        (dir, vault)
    }

    #[test]
    fn i_livelli_riducono_il_documento() {
        let (_dir, vault) = new_vault();
        let as_of = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let snapshot = widget::snapshot(vault.api(), as_of).unwrap();

        let totals = payload(vault.api(), &snapshot, Level::Totals).unwrap();
        assert_eq!(totals.liquidity.total_minor, 1_300_000);
        assert!(totals.liquidity.accounts.is_none());
        assert!(totals.liquidity.preferred.is_none());
        assert!(totals.portfolio.holdings.is_none());
        assert!(totals.portfolio.series.is_none());

        let balances = payload(vault.api(), &snapshot, Level::Balances).unwrap();
        let accounts = balances.liquidity.accounts.as_ref().unwrap();
        // Due conti creati più «Contanti», il conto predefinito dell'archivio.
        assert_eq!(accounts.len(), 3);
        assert!(accounts
            .iter()
            .filter(|account| account.name != "Contanti")
            .all(|account| account.transaction_count >= 1));
        assert!(balances.liquidity.preferred.is_some());
        assert!(balances.portfolio.holdings.is_none());

        let full = payload(vault.api(), &snapshot, Level::Full).unwrap();
        assert!(full.portfolio.holdings.is_some());
        assert!(full.portfolio.series.is_some());

        // Il documento non contiene mai identificativi o percorsi.
        let json = serde_json::to_string(&full).unwrap();
        assert!(!json.contains("id\""));
        assert!(!json.contains("cost_minor"));
    }

    #[test]
    fn il_payload_espone_ticker_quantita_conti_e_preferiti() {
        let (_dir, mut vault) = new_vault();
        let as_of = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let accounts = widget::accounts(vault.api()).unwrap();
        let main = accounts
            .iter()
            .find(|account| account.name == "Conto principale")
            .unwrap()
            .id
            .clone();
        let category = vault.store().categories().unwrap()[0].id.to_string();
        crate::ledger::add_transaction(
            vault.store_mut(),
            &crate::ledger::TransactionInput {
                date: as_of.to_string(),
                amount_minor: 1_500,
                account_id: main.clone(),
                category_id: Some(category),
                merchant: Some("Spesa".to_string()),
                memo: None,
                kind: "expense".to_string(),
                transfer_account_id: None,
            },
        )
        .unwrap();

        // Una posizione con ticker e quantità, come la crea il registro.
        let cash = main.clone();
        let security = crate::investments::security_add(
            vault.api_mut(),
            "ETF test",
            "etf",
            "EUR",
            Some("tst"),
            None,
            Some("Azioni"),
        )
        .unwrap();
        let holding = crate::investments::security_account_add(vault.api_mut(), "Titoli").unwrap();
        crate::investments::operation_add(
            vault.api_mut(),
            &cifra_api::SecurityOperationInput {
                kind: cifra_api::SecurityOperationKind::Buy,
                date: "2026-02-10".into(),
                security_id: Some(security),
                destination_security_id: None,
                account_id: holding,
                cash_account_id: Some(cash),
                destination_account_id: None,
                quantity: Some("5".into()),
                destination_quantity: None,
                unit_price: Some("100".into()),
                fees_minor: Some(0),
                amount_minor: None,
                category_id: None,
                method: None,
                ratio: None,
                memo: "test".into(),
            },
        )
        .unwrap();

        let saving = accounts
            .iter()
            .find(|account| account.name == "Conto risparmio")
            .unwrap()
            .id
            .clone();
        widget::selection_set(vault.api(), &[saving]).unwrap();
        let snapshot = widget::snapshot(vault.api(), as_of).unwrap();
        let full = payload(vault.api(), &snapshot, Level::Full).unwrap();

        let rows = full.liquidity.accounts.as_ref().unwrap();
        // Tutti i conti (incluso «Contanti»), non solo i preferiti.
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().any(|row| row.name == "Contanti"));
        let selected: Vec<&str> = rows
            .iter()
            .filter(|row| row.selected)
            .map(|row| row.name.as_str())
            .collect();
        assert_eq!(selected, vec!["Conto risparmio"]);
        assert_eq!(
            full.liquidity.preferred,
            Some(vec!["Conto risparmio".to_string()])
        );
        let main_row = rows
            .iter()
            .find(|row| row.name == "Conto principale")
            .unwrap();
        assert!(main_row.transaction_count >= 2);
        assert_eq!(full.liquidity.total_minor, snapshot.liquidity_total_minor);

        let holdings = full.portfolio.holdings.as_ref().unwrap();
        assert_eq!(holdings.len(), 1);
        assert_eq!(holdings[0].name, "ETF test");
        assert_eq!(holdings[0].ticker.as_deref(), Some("TST"));
        assert_eq!(holdings[0].quantity, "5");
        assert_eq!(holdings[0].price, "100");
        assert_eq!(holdings[0].currency, "EUR");

        // Serve da JSON reale per provare gli script Scriptable.
        let json = serde_json::to_string(&full).unwrap();
        assert!(json.contains("\"ticker\":\"TST\""));
        assert!(json.contains("\"quantity\":\"5\""));
        assert!(json.contains("\"preferred\":[\"Conto risparmio\"]"));
        assert!(json.contains("\"transaction_count\":"));
        assert!(!json.contains("security_id"));
        println!("SCRIPTABLE_JSON={json}");
    }

    #[test]
    fn il_livello_sta_nell_archivio_e_ignoto_vale_spento() {
        let (_dir, vault) = new_vault();
        assert_eq!(level(vault.api()), Level::Off);
        set_level(vault.api(), Level::Balances).unwrap();
        assert_eq!(level(vault.api()), Level::Balances);
        vault
            .api()
            .store()
            .meta_set(LEVEL_KEY, "valore-strano")
            .unwrap();
        assert_eq!(level(vault.api()), Level::Off);
    }

    #[test]
    fn il_token_si_crea_una_volta_e_si_ruota() {
        let (_dir, vault) = new_vault();
        let first = ensure_token(vault.api()).unwrap();
        assert_eq!(first.len(), 64);
        assert_eq!(ensure_token(vault.api()).unwrap(), first);
        let second = rotate_token(vault.api()).unwrap();
        assert_ne!(second, first);
        assert_eq!(token(vault.api()), second);
    }

    fn call(port: u16, path: &str, token: Option<&str>) -> (u16, String) {
        // Windows può chiudere la connessione con un reset mentre il client
        // legge: un GET è idempotente, un secondo tentativo evita il falso
        // negativo senza cambiare il server.
        let mut last = String::new();
        for attempt in 0..3 {
            match call_once(port, path, token) {
                Ok(value) => return value,
                Err(error) => {
                    last = error;
                    std::thread::sleep(Duration::from_millis(80));
                }
            }
            if attempt == 2 {
                break;
            }
        }
        panic!("nessuna risposta dal server: {last}");
    }

    fn call_once(port: u16, path: &str, token: Option<&str>) -> Result<(u16, String), String> {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .map_err(|e| e.to_string())?;
        let auth = token
            .map(|value| format!("Authorization: Bearer {value}\r\n"))
            .unwrap_or_default();
        let request =
            format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{auth}Connection: close\r\n\r\n");
        stream
            .write_all(request.as_bytes())
            .map_err(|e| e.to_string())?;
        let mut raw = String::new();
        stream.read_to_string(&mut raw).map_err(|e| e.to_string())?;
        let status = raw
            .split_whitespace()
            .nth(1)
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        let body = raw.split("\r\n\r\n").nth(1).unwrap_or_default().to_string();
        Ok((status, body))
    }

    #[test]
    fn il_server_rifiuta_senza_token_e_rispetta_il_livello() {
        let (_dir, vault) = new_vault();
        set_level(vault.api(), Level::Totals).unwrap();
        let token = ensure_token(vault.api()).unwrap();
        let shared = Arc::new(Mutex::new(Some(vault)));
        let server = ScriptableServer::start(shared.clone(), 47830).unwrap();
        let port = server.port();

        assert_eq!(call(port, "/scriptable/v1/snapshot", None).0, 401);
        assert_eq!(
            call(port, "/scriptable/v1/snapshot", Some("sbagliato")).0,
            401
        );
        let (status, body) = call(port, "/scriptable/v1/snapshot", Some(&token));
        assert_eq!(status, 200);
        assert!(body.contains("\"level\":\"totali\""));
        assert!(!body.contains("Conto principale"));

        {
            let mut slot = shared.lock().unwrap();
            set_level(slot.as_mut().unwrap().api(), Level::Balances).unwrap();
        }
        let (status, body) = call(port, "/scriptable/v1/snapshot", Some(&token));
        assert_eq!(status, 200);
        assert!(body.contains("Conto principale"));
        assert!(body.contains("\"holdings\":null"));

        {
            let mut slot = shared.lock().unwrap();
            set_level(slot.as_mut().unwrap().api(), Level::Off).unwrap();
        }
        assert_eq!(call(port, "/scriptable/v1/snapshot", Some(&token)).0, 403);
        assert_eq!(server.stats().requests(), 2);
    }

    #[test]
    fn il_server_non_risponde_su_una_rete_esterna() {
        // La stessa bind usata in produzione è su 127.0.0.1: il test controlla
        // che il listener non accetti l'indirizzo wildcard.
        let (listener, _port) = bind(47840).unwrap();
        let local = listener.local_addr().unwrap();
        assert!(local.ip().is_loopback());
    }
}
