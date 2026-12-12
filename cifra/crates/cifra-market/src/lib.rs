//! Dati di mercato e cambi (ADR 0008, ARCHITECTURE §7).
//!
//! **Nessuna rete per default.** Provider disponibili: manuale, import CSV,
//! tassi di riferimento BCE, serie storiche di cambio Yahoo Finance e scala di
//! BTP reali MEF/Borsa Italiana (tutti i provider di rete solo opt-in). Ogni
//! valore porta `source` e `fetched_at`; la UI segnala i dati vecchi. Lo
//! scraping HTML dei dati è vietato: i BTP usano il CSV MEF e l'API JSON
//! Borsa Italiana; della pagina Borsa si legge solo il token anonimo.

#![forbid(unsafe_code)]

pub mod btp;
pub mod history;
pub mod net;

pub use btp::{
    BtpLadderParams, BtpLadderPlan, BtpLadderRung, BtpMarketPrice, BtpMetadata, BtpProvider,
    BtpSourceCall,
};
pub use history::{
    parse_yahoo_chart, YahooBar, YahooCacheConfig, YahooCacheStatus, YahooChart,
    YahooSeriesProvider, YahooSeriesResult, DEFAULT_YAHOO_CACHE_TTL, YAHOO_SERIES_SOURCE,
};

use chrono::{NaiveDate, NaiveTime};
use cifra_domain::{FxPoint, PricePoint, SecurityId};
use cifra_money::Currency;
use quick_xml::events::Event;
use quick_xml::Reader;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::time::Duration;
use thiserror::Error;

/// Errori di mercato.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MarketError {
    #[error("consenso di rete assente: nessuna richiesta effettuata")]
    ConsentRequired,
    #[error("provider non configurabile: {0}")]
    Unsupported(String),
    #[error("dato non valido: {0}")]
    Invalid(String),
    #[error("simbolo sconosciuto: {0}")]
    UnknownSymbol(String),
    #[error("rete non disponibile: {0}")]
    Network(String),
    #[error("Yahoo Finance ha limitato le richieste (HTTP 429): riprova più tardi")]
    RateLimited,
}

impl From<cifra_invest::bonds::BondError> for MarketError {
    fn from(error: cifra_invest::bonds::BondError) -> Self {
        Self::Invalid(error.to_string())
    }
}

/// Feed XML giornaliero ufficiale della BCE. Contiene solo tassi di
/// riferimento, nessun dato dell'utente.
pub const ECB_DAILY_URL: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";

/// Consenso esplicito e visibile all'accesso di rete.
/// L'elenco dei simboli è mostrato **prima** dell'attivazione.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetworkConsent {
    granted: bool,
    authorized_symbols: Vec<String>,
    calls: Vec<RequestRecord>,
}

/// Registro visibile delle chiamate effettuate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestRecord {
    pub on: String,
    pub provider: String,
    pub symbols: Vec<String>,
    pub outcome: String,
}

impl NetworkConsent {
    /// L'utente acconsente esplicitamente, vedendo i simboli richiesti.
    pub fn grant(symbols: Vec<String>) -> Self {
        Self {
            granted: true,
            authorized_symbols: symbols,
            calls: Vec::new(),
        }
    }

    pub fn revoke(&mut self) {
        self.granted = false;
    }

    pub fn is_granted(&self) -> bool {
        self.granted
    }

    pub fn authorized_symbols(&self) -> &[String] {
        &self.authorized_symbols
    }

    pub fn calls(&self) -> &[RequestRecord] {
        &self.calls
    }

    /// Verifica il consenso per un insieme di simboli.
    pub fn allows(&self, symbols: &[String]) -> bool {
        self.granted
            && symbols
                .iter()
                .all(|symbol| self.authorized_symbols.contains(symbol))
    }

    fn record(&mut self, provider: &str, symbols: &[String], outcome: &str) {
        self.calls.push(RequestRecord {
            on: chrono::Utc::now().to_rfc3339(),
            provider: provider.to_string(),
            symbols: symbols.to_vec(),
            outcome: outcome.to_string(),
        });
    }
}

/// Provider di quotazioni.
pub trait QuoteProvider {
    fn name(&self) -> &'static str;

    /// `symbols` sono i ticker richiesti. Un provider offline restituisce i dati
    /// che possiede e ignora il resto.
    fn quotes(
        &self,
        symbols: &[String],
        on: NaiveDate,
    ) -> Result<Vec<(String, Decimal, Currency)>, MarketError>;
}

/// Provider di una serie storica giornaliera di cambi. È distinto da
/// [`QuoteProvider`] perché una serie non è una singola quotazione: il
/// chiamante deve fornire intervallo e coppia, e il provider restituisce tutti
/// i punti disponibili. Le implementazioni di rete richiedono consenso e
/// timeout espliciti; un provider offline può implementare lo stesso trait.
pub trait FxHistoryProvider {
    fn name(&self) -> &'static str;

    fn series(
        &self,
        base: Currency,
        quote: Currency,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<FxPoint>, MarketError>;
}

/// Quotazioni inserite a mano: nessun accesso esterno, sempre disponibili.
#[derive(Debug, Clone, Default)]
pub struct ManualProvider {
    entries: Vec<(String, NaiveDate, Decimal, Currency)>,
}

impl ManualProvider {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        symbol: impl Into<String>,
        on: NaiveDate,
        value: Decimal,
        currency: Currency,
    ) {
        self.entries.push((symbol.into(), on, value, currency));
    }
}

impl QuoteProvider for ManualProvider {
    fn name(&self) -> &'static str {
        "manuale"
    }

    fn quotes(
        &self,
        symbols: &[String],
        on: NaiveDate,
    ) -> Result<Vec<(String, Decimal, Currency)>, MarketError> {
        let mut out = Vec::new();
        for symbol in symbols {
            if let Some((_, _, value, currency)) = self
                .entries
                .iter()
                .filter(|(entry_symbol, date, _, _)| entry_symbol == symbol && *date <= on)
                .max_by_key(|(_, date, _, _)| *date)
            {
                out.push((symbol.clone(), *value, *currency));
            }
        }
        Ok(out)
    }
}

/// Import CSV: `simbolo;data;prezzo;valuta`.
#[derive(Debug, Clone, Default)]
pub struct CsvProvider {
    pub text: String,
    pub source: String,
}

impl QuoteProvider for CsvProvider {
    fn name(&self) -> &'static str {
        "csv"
    }

    fn quotes(
        &self,
        symbols: &[String],
        on: NaiveDate,
    ) -> Result<Vec<(String, Decimal, Currency)>, MarketError> {
        let mut out = Vec::new();
        for line in self.text.lines().skip(1) {
            let cells: Vec<&str> = line.split(';').map(|cell| cell.trim()).collect();
            if cells.len() < 4 {
                continue;
            }
            if !symbols.iter().any(|symbol| symbol == cells[0]) {
                continue;
            }
            let date = NaiveDate::parse_from_str(cells[1], "%Y-%m-%d")
                .map_err(|_| MarketError::Invalid(format!("data «{}»", cells[1])))?;
            if date > on {
                continue;
            }
            let value = Decimal::from_str(&cells[2].replace(',', "."))
                .map_err(|_| MarketError::Invalid(format!("prezzo «{}»", cells[2])))?;
            let currency = Currency::from_code(cells[3])
                .map_err(|_| MarketError::Invalid(format!("valuta «{}»", cells[3])))?;
            out.push((cells[0].to_string(), value, currency));
        }
        Ok(out)
    }
}

/// Limite del testo CSV importato: 32 MiB. Il controllo avviene prima di
/// interpretare le righe, così un file enorme non viene mai diviso in record.
pub const MAX_CSV_BYTES: usize = 32 * 1024 * 1024;
/// Righe massime accettate in un CSV importato.
pub const MAX_CSV_ROWS: usize = 200_000;

fn check_csv_limits(text: &str) -> Result<(), MarketError> {
    if text.len() > MAX_CSV_BYTES {
        return Err(MarketError::Invalid(format!(
            "file troppo grande: {} MiB, il massimo è {} MiB",
            text.len() / (1024 * 1024),
            MAX_CSV_BYTES / (1024 * 1024)
        )));
    }
    Ok(())
}

fn too_many_csv_rows() -> MarketError {
    MarketError::Invalid(format!(
        "file troppo lungo: oltre {MAX_CSV_ROWS} righe"
    ))
}

/// Riga di un CSV prezzi: `simbolo;data;prezzo;valuta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvPrice {
    pub symbol: String,
    pub on: NaiveDate,
    pub value: Decimal,
    pub currency: Currency,
}

/// Interpreta un CSV prezzi completo. Le righe vuote sono ignorate; una riga
/// malformata è un errore esplicito e impedisce un import parziale silenzioso.
pub fn parse_price_csv(text: &str) -> Result<Vec<CsvPrice>, MarketError> {
    check_csv_limits(text)?;
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split(';').map(str::trim).collect();
        if index == 0
            && cells.first().is_some_and(|cell| {
                cell.eq_ignore_ascii_case("simbolo") || cell.eq_ignore_ascii_case("symbol")
            })
        {
            continue;
        }
        if cells.len() < 4 {
            return Err(MarketError::Invalid(format!(
                "riga {}: servono simbolo;data;prezzo;valuta",
                index + 1
            )));
        }
        let on = NaiveDate::parse_from_str(cells[1], "%Y-%m-%d")
            .map_err(|_| MarketError::Invalid(format!("data «{}»", cells[1])))?;
        let value = Decimal::from_str(&cells[2].replace(',', "."))
            .map_err(|_| MarketError::Invalid(format!("prezzo «{}»", cells[2])))?;
        if value <= Decimal::ZERO {
            return Err(MarketError::Invalid(format!(
                "prezzo non positivo alla riga {}",
                index + 1
            )));
        }
        let currency = Currency::from_code(cells[3])
            .map_err(|_| MarketError::Invalid(format!("valuta «{}»", cells[3])))?;
        if out.len() >= MAX_CSV_ROWS {
            return Err(too_many_csv_rows());
        }
        out.push(CsvPrice {
            symbol: cells[0].to_string(),
            on,
            value,
            currency,
        });
    }
    Ok(out)
}

/// Riga di un CSV benchmark: `data;valore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkCsvRow {
    pub on: NaiveDate,
    pub value: Decimal,
}

/// Interpreta il CSV di un indice importato. Intestazione `data`/`date`
/// ignorata; le righe malformate sono un errore esplicito.
pub fn parse_benchmark_csv(text: &str) -> Result<Vec<BenchmarkCsvRow>, MarketError> {
    check_csv_limits(text)?;
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split(';').map(str::trim).collect();
        if index == 0
            && cells.first().is_some_and(|cell| {
                cell.eq_ignore_ascii_case("data") || cell.eq_ignore_ascii_case("date")
            })
        {
            continue;
        }
        if cells.len() < 2 {
            return Err(MarketError::Invalid(format!(
                "riga {}: servono data;valore",
                index + 1
            )));
        }
        let on = NaiveDate::parse_from_str(cells[0], "%Y-%m-%d")
            .map_err(|_| MarketError::Invalid(format!("data «{}»", cells[0])))?;
        let value = Decimal::from_str(&cells[1].replace(',', "."))
            .map_err(|_| MarketError::Invalid(format!("valore «{}»", cells[1])))?;
        if value <= Decimal::ZERO {
            return Err(MarketError::Invalid(format!(
                "valore non positivo alla riga {}",
                index + 1
            )));
        }
        if out.len() >= MAX_CSV_ROWS {
            return Err(too_many_csv_rows());
        }
        out.push(BenchmarkCsvRow { on, value });
    }
    Ok(out)
}

/// Tassi di riferimento BCE: un CSV con `Date,USD,JPY,...` (base EUR).
#[derive(Debug, Clone, Default)]
pub struct EcbProvider {
    pub csv: String,
}

impl EcbProvider {
    pub fn new(csv: impl Into<String>) -> Self {
        Self { csv: csv.into() }
    }
}

impl QuoteProvider for EcbProvider {
    fn name(&self) -> &'static str {
        "BCE"
    }

    fn quotes(
        &self,
        symbols: &[String],
        on: NaiveDate,
    ) -> Result<Vec<(String, Decimal, Currency)>, MarketError> {
        let mut lines = self.csv.lines();
        let Some(header) = lines.next() else {
            return Ok(Vec::new());
        };
        let columns: Vec<&str> = header.split(',').map(|cell| cell.trim()).collect();
        let mut out = Vec::new();
        for line in lines {
            let cells: Vec<&str> = line.split(',').map(|cell| cell.trim()).collect();
            if cells.len() != columns.len() {
                continue;
            }
            let Ok(date) = NaiveDate::parse_from_str(cells[0], "%Y-%m-%d") else {
                continue;
            };
            if date > on {
                continue;
            }
            for (index, column) in columns.iter().enumerate().skip(1) {
                if index >= cells.len() || cells[index].is_empty() {
                    continue;
                }
                let symbol = format!("EUR{}", column.to_uppercase());
                if !symbols.iter().any(|item| item == &symbol) {
                    continue;
                }
                let value = Decimal::from_str(cells[index])
                    .map_err(|_| MarketError::Invalid(format!("tasso «{}»", cells[index])))?;
                out.push((symbol, value, Currency::EUR));
            }
        }
        Ok(out)
    }
}

/// Servizio di mercato con cache offline e consenso obbligatorio per i provider
/// remoti. In questa fase **non esiste alcun provider di rete implementato**:
/// l'astrazione è pronta, il trasporto è fuori ambito finché non c'è consenso
/// e un ADR dedicato.
#[derive(Debug, Clone, Default)]
pub struct MarketService {
    consent: NetworkConsent,
    manual: ManualProvider,
    csv: Option<CsvProvider>,
    ecb: Option<EcbProvider>,
}

impl MarketService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_consent(mut self, consent: NetworkConsent) -> Self {
        self.consent = consent;
        self
    }

    pub fn consent(&self) -> &NetworkConsent {
        &self.consent
    }

    pub fn manual_mut(&mut self) -> &mut ManualProvider {
        &mut self.manual
    }

    pub fn set_csv(&mut self, provider: CsvProvider) {
        self.csv = Some(provider);
    }

    pub fn set_ecb(&mut self, provider: EcbProvider) {
        self.ecb = Some(provider);
    }

    /// Quotazioni disponibili **offline**: manuale, CSV, BCE.
    pub fn offline_quotes(
        &self,
        symbols: &[String],
        on: NaiveDate,
    ) -> Result<Vec<(String, Decimal, Currency)>, MarketError> {
        let mut out = self.manual.quotes(symbols, on)?;
        if let Some(csv) = &self.csv {
            out.extend(csv.quotes(symbols, on)?);
        }
        if let Some(ecb) = &self.ecb {
            out.extend(ecb.quotes(symbols, on)?);
        }
        Ok(out)
    }

    /// Richiesta a un provider remoto: senza consenso esplicito non parte nulla.
    pub fn remote_request(
        &mut self,
        symbols: &[String],
    ) -> Result<Vec<(String, Decimal, Currency)>, MarketError> {
        if !self.consent.allows(symbols) {
            return Err(MarketError::ConsentRequired);
        }
        self.consent.record(
            "remoto",
            symbols,
            "richiesta bloccata: provider remoto di quotazioni non configurato",
        );
        Err(MarketError::Unsupported(
            "nessun provider remoto di quotazioni configurato: usare manuale o CSV; \
             lo storico cambi usa il provider Yahoo Finance"
                .into(),
        ))
    }

    /// Converte un elenco di quotazioni in punti prezzo pronti per lo store.
    pub fn as_price_points(
        &self,
        security: SecurityId,
        values: &[(String, Decimal, Currency)],
        source: &str,
        on: NaiveDate,
    ) -> Vec<PricePoint> {
        values
            .iter()
            .map(|(_, value, currency)| PricePoint {
                security_id: security,
                on,
                value: *value,
                currency: *currency,
                source: source.to_string(),
                fetched_at: Some(chrono::Utc::now().to_rfc3339()),
            })
            .collect()
    }
}

/// Converte i tassi BCE (`1 EUR = x valuta`) in punti `FxPoint`.
pub fn ecb_fx_points(csv: &str, on: NaiveDate) -> Vec<FxPoint> {
    let mut out = Vec::new();
    let mut lines = csv.lines();
    let Some(header) = lines.next() else {
        return out;
    };
    let columns: Vec<&str> = header.split(',').map(|cell| cell.trim()).collect();
    for line in lines {
        let cells: Vec<&str> = line.split(',').map(|cell| cell.trim()).collect();
        let Ok(date) = NaiveDate::parse_from_str(cells.first().copied().unwrap_or(""), "%Y-%m-%d")
        else {
            continue;
        };
        if date != on {
            continue;
        }
        for (index, column) in columns.iter().enumerate().skip(1) {
            let Some(value) = cells.get(index) else {
                continue;
            };
            if value.is_empty() {
                continue;
            }
            let Ok(rate) = Decimal::from_str(value) else {
                continue;
            };
            if let Ok(currency) = Currency::from_code(column) {
                out.push(FxPoint {
                    on: date,
                    base: Currency::EUR,
                    quote: currency,
                    value: rate,
                    source: "BCE".into(),
                });
            }
        }
    }
    out
}

/// Interpreta il feed XML della BCE (`eurofxref-daily.xml`). Il formato usa
/// attributi con virgolette singole; il parser lavora sull'evento, non su
/// espressioni regolari. Le valute non supportate da Cifra vengono ignorate.
pub fn ecb_fx_points_xml(xml: &str) -> Result<Vec<FxPoint>, MarketError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut current_date: Option<NaiveDate> = None;
    let mut points = Vec::new();
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                if event.name().as_ref() != b"Cube" {
                    continue;
                }
                let mut date = None;
                let mut currency = None;
                let mut rate = None;
                for attribute in event.attributes().flatten() {
                    let value = attribute
                        .unescape_value()
                        .map_err(|error| MarketError::Invalid(error.to_string()))?
                        .into_owned();
                    match attribute.key.as_ref() {
                        b"time" => date = Some(value),
                        b"currency" => currency = Some(value),
                        b"rate" => rate = Some(value),
                        _ => {}
                    }
                }
                if let Some(date) = date {
                    current_date =
                        Some(NaiveDate::parse_from_str(&date, "%Y-%m-%d").map_err(|_| {
                            MarketError::Invalid(format!("data BCE non valida: {date}"))
                        })?);
                }
                let (Some(currency), Some(rate)) = (currency, rate) else {
                    continue;
                };
                let Some(on) = current_date else {
                    continue;
                };
                let Ok(quote) = Currency::from_code(&currency) else {
                    continue;
                };
                let Ok(value) = Decimal::from_str(&rate) else {
                    continue;
                };
                if value <= Decimal::ZERO {
                    continue;
                }
                points.push(FxPoint {
                    on,
                    base: Currency::EUR,
                    quote,
                    value,
                    source: "BCE".into(),
                });
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(MarketError::Invalid(error.to_string())),
        }
        buffer.clear();
    }
    Ok(points)
}

/// Scarica il feed BCE. La funzione fa rete: deve essere chiamata solo dopo un
/// consenso esplicito dell'utente, mai all'avvio o in background.
pub fn fetch_ecb_daily() -> Result<Vec<FxPoint>, MarketError> {
    fetch_ecb_daily_from(ECB_DAILY_URL)
}

/// Variante con URL esplicito, usata anche dai test offline con un server locale.
pub fn fetch_ecb_daily_from(url: &str) -> Result<Vec<FxPoint>, MarketError> {
    let response = net::get(url)?
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(|error| MarketError::Network(error.to_string()))?;
    let xml = response
        .into_string()
        .map_err(|error| MarketError::Network(error.to_string()))?;
    let points = ecb_fx_points_xml(&xml)?;
    if points.is_empty() {
        return Err(MarketError::Invalid(
            "il feed BCE non contiene tassi utilizzabili".into(),
        ));
    }
    Ok(points)
}

/// Endpoint pubblico delle serie giornaliere Yahoo Finance. Non richiede una
/// chiave API; il chiamante deve comunque ottenere il consenso esplicito
/// dell'utente prima di invocare le funzioni `fetch_*`.
pub const YAHOO_FX_CHART_URL: &str = "https://query1.finance.yahoo.com/v8/finance/chart";

/// Provider HTTP della serie giornaliera Yahoo Finance.
///
/// La base URL è iniettabile per i test offline; in produzione resta
/// [`YAHOO_FX_CHART_URL`]. Il timeout è obbligatorio e viene applicato alla
/// richiesta ureq, così un host lento non blocca l'app. Il provider non decide
/// se la rete è consentita: il consenso resta al chiamante/API.
#[derive(Debug, Clone)]
pub struct YahooFxProvider {
    base_url: String,
    timeout: Duration,
    user_agent: String,
}

impl Default for YahooFxProvider {
    fn default() -> Self {
        Self {
            base_url: YAHOO_FX_CHART_URL.to_string(),
            timeout: Duration::from_secs(30),
            user_agent: "Cifra/0.1".to_string(),
        }
    }
}

impl YahooFxProvider {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sostituisce l'endpoint (usato dai test con un server locale).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Timeout complessivo della singola richiesta HTTP.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }
}

impl FxHistoryProvider for YahooFxProvider {
    fn name(&self) -> &'static str {
        "Yahoo Finance"
    }

    fn series(
        &self,
        base: Currency,
        quote: Currency,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<FxPoint>, MarketError> {
        let url = yahoo_fx_url(&self.base_url, base, quote, from, to);
        fetch_yahoo_fx_with(&url, base, quote, from, to, self.timeout, &self.user_agent)
    }
}

/// Simbolo Yahoo per una coppia di valute, ad esempio `EURUSD=X`.
pub fn yahoo_fx_symbol(base: Currency, quote: Currency) -> String {
    format!("{}{}=X", base.code(), quote.code())
}

fn yahoo_timestamp(date: NaiveDate) -> i64 {
    date.and_time(NaiveTime::MIN).and_utc().timestamp()
}

/// URL della serie giornaliera per una coppia. `to` è incluso per intero.
pub fn yahoo_fx_url(
    base_url: &str,
    base: Currency,
    quote: Currency,
    from: NaiveDate,
    to: NaiveDate,
) -> String {
    let period1 = yahoo_timestamp(from);
    let end_of_day = NaiveTime::from_hms_opt(23, 59, 59).unwrap_or(NaiveTime::MIN);
    let period2 = to.and_time(end_of_day).and_utc().timestamp();
    format!(
        "{}/{symbol}?period1={period1}&period2={period2}&interval=1d",
        base_url.trim_end_matches('/'),
        symbol = yahoo_fx_symbol(base, quote)
    )
}

pub(crate) fn json_decimal(value: &serde_json::Value) -> Option<Decimal> {
    match value {
        serde_json::Value::Number(number) => number
            .as_f64()
            .filter(|value| value.is_finite())
            .and_then(|_| Decimal::from_str(&number.to_string()).ok()),
        serde_json::Value::String(text) => Decimal::from_str(text.trim()).ok(),
        _ => None,
    }
}

/// Interpreta la risposta `chart` di Yahoo Finance. Le date sono quelle UTC
/// del timestamp giornaliero; chiusure nulle, non positive o duplicate vengono
/// scartate, così una risposta parziale non inventa un tasso.
pub fn yahoo_fx_points(
    json: &str,
    base: Currency,
    quote: Currency,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<FxPoint>, MarketError> {
    let root: serde_json::Value =
        serde_json::from_str(json).map_err(|error| MarketError::Invalid(error.to_string()))?;
    let chart = root
        .get("chart")
        .ok_or_else(|| MarketError::Invalid("risposta Yahoo senza chart".into()))?;
    if chart.get("error").is_some_and(|error| !error.is_null()) {
        return Err(MarketError::Invalid(format!(
            "Yahoo Finance: {}",
            chart["error"]
        )));
    }
    let result = chart
        .get("result")
        .and_then(serde_json::Value::as_array)
        .and_then(|items| items.first())
        .ok_or_else(|| MarketError::Invalid("Yahoo Finance non ha restituito serie".into()))?;
    let timestamps = result
        .get("timestamp")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| MarketError::Invalid("Yahoo Finance non ha restituito date".into()))?;
    let closes = result
        .get("indicators")
        .and_then(|indicators| indicators.get("quote"))
        .and_then(serde_json::Value::as_array)
        .and_then(|items| items.first())
        .and_then(|quote| quote.get("close"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| MarketError::Invalid("Yahoo Finance non ha restituito chiusure".into()))?;
    let mut by_date = std::collections::BTreeMap::new();
    for (timestamp, close) in timestamps.iter().zip(closes) {
        let Some(timestamp) = timestamp.as_i64() else {
            continue;
        };
        let Some(day) =
            chrono::DateTime::from_timestamp(timestamp, 0).map(|instant| instant.date_naive())
        else {
            continue;
        };
        if day < from || day > to {
            continue;
        }
        let Some(value) = json_decimal(close) else {
            continue;
        };
        if value <= Decimal::ZERO {
            continue;
        }
        by_date.insert(day, value);
    }
    if by_date.is_empty() {
        return Err(MarketError::Invalid(
            "Yahoo Finance non contiene tassi utilizzabili nell'intervallo".into(),
        ));
    }
    Ok(by_date
        .into_iter()
        .map(|(on, value)| FxPoint {
            on,
            base,
            quote,
            value,
            source: "Yahoo Finance".into(),
        })
        .collect())
}

/// Scarica una serie giornaliera da un URL completo. Va chiamata solo dopo il
/// consenso esplicito e con una coppia di valute diverse.
pub fn fetch_yahoo_fx_from(
    url: &str,
    base: Currency,
    quote: Currency,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<FxPoint>, MarketError> {
    fetch_yahoo_fx_with(
        url,
        base,
        quote,
        from,
        to,
        Duration::from_secs(30),
        "Cifra/0.1",
    )
}

fn fetch_yahoo_fx_with(
    url: &str,
    base: Currency,
    quote: Currency,
    from: NaiveDate,
    to: NaiveDate,
    timeout: Duration,
    user_agent: &str,
) -> Result<Vec<FxPoint>, MarketError> {
    if base == quote {
        return Err(MarketError::Invalid(
            "la coppia della serie deve avere valute diverse".into(),
        ));
    }
    if from > to {
        return Err(MarketError::Invalid(
            "l'intervallo storico è invertito".into(),
        ));
    }
    let response = net::get(url)?
        .set("User-Agent", user_agent)
        .timeout(timeout)
        .call()
        .map_err(|error| MarketError::Network(error.to_string()))?;
    let body = response
        .into_string()
        .map_err(|error| MarketError::Network(error.to_string()))?;
    yahoo_fx_points(&body, base, quote, from, to)
}

/// Scarica lo storico giornaliero di una coppia dall'endpoint Yahoo.
pub fn fetch_yahoo_fx_history(
    base: Currency,
    quote: Currency,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<FxPoint>, MarketError> {
    YahooFxProvider::new().series(base, quote, from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn manual_provider_uses_latest_value_before_date() {
        let mut provider = ManualProvider::new();
        provider.insert("ABC", date(2026, 1, 1), Decimal::from(10), Currency::EUR);
        provider.insert("ABC", date(2026, 2, 1), Decimal::from(11), Currency::EUR);
        let values = provider.quotes(&["ABC".into()], date(2026, 1, 15)).unwrap();
        assert_eq!(values[0].1, Decimal::from(10));
    }

    #[test]
    fn ecb_csv_parses_reference_rates() {
        let csv = "Date,USD,JPY,GBP\n2026-01-02,1.0350,157.20,0.8300\n";
        let points = ecb_fx_points(csv, date(2026, 1, 2));
        assert_eq!(points.len(), 3);
        let usd = points
            .iter()
            .find(|point| point.quote == Currency::USD)
            .unwrap();
        assert_eq!(usd.value, Decimal::from_str("1.0350").unwrap());
        assert_eq!(usd.source, "BCE");
        assert!(ecb_fx_points(csv, date(2026, 1, 3)).is_empty());
    }

    #[test]
    fn ecb_xml_parses_daily_feed_and_skips_unsupported() {
        let xml = r#"<?xml version="1.0"?>
<Envelope><Cube><Cube time='2026-12-02'>
<Cube currency='USD' rate='1.0856'/>
<Cube currency='JPY' rate='175.17'/>
<Cube currency='RON' rate='4.97'/>
<Cube currency='GBP' rate='0'/>
</Cube></Cube></Envelope>"#;
        let points = ecb_fx_points_xml(xml).unwrap();
        assert_eq!(points.len(), 2);
        assert!(points.iter().all(|point| point.on == date(2026, 12, 2)));
        let usd = points
            .iter()
            .find(|point| point.quote == Currency::USD)
            .unwrap();
        assert_eq!(usd.value, Decimal::from_str("1.0856").unwrap());
        assert_eq!(usd.source, "BCE");
    }

    #[test]
    fn network_requires_explicit_consent_and_records_calls() {
        let mut service = MarketService::new();
        let symbols = vec!["ABC".to_string()];
        assert_eq!(
            service.remote_request(&symbols).unwrap_err(),
            MarketError::ConsentRequired
        );
        assert!(service.consent().calls().is_empty());

        let mut service = service.with_consent(NetworkConsent::grant(symbols.clone()));
        assert!(service.remote_request(&symbols).is_err());
        assert_eq!(service.consent().calls().len(), 1);

        let other = vec!["XYZ".to_string()];
        assert_eq!(
            service.remote_request(&other).unwrap_err(),
            MarketError::ConsentRequired
        );
    }

    #[test]
    fn csv_prices_are_filtered_by_date() {
        let provider = CsvProvider {
            text:
                "simbolo;data;prezzo;valuta\nABC;2026-01-01;10,50;EUR\nABC;2026-03-01;12,00;EUR\n"
                    .into(),
            source: "csv".into(),
        };
        let values = provider.quotes(&["ABC".into()], date(2026, 2, 1)).unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].1, Decimal::from_str("10.50").unwrap());
    }

    #[test]
    fn full_price_csv_keeps_dates_and_rejects_invalid_rows() {
        let rows = parse_price_csv(
            "Simbolo;Data;Prezzo;Valuta\nABC;2026-01-01;10,50;EUR\nABC;2026-02-01;11,00;EUR\n",
        )
        .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].on, date(2026, 2, 1));
        assert_eq!(rows[1].value, Decimal::from_str("11.00").unwrap());
        assert!(parse_price_csv("ABC;2026-02-01;0;EUR").is_err());
        assert!(parse_price_csv("ABC;data;10;EUR").is_err());
    }

    #[test]
    fn benchmark_csv_parses_dates_and_values() {
        let rows = parse_benchmark_csv("Data;Valore\n2026-01-01;100,5\n2026-02-01;101\n").unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].on, date(2026, 1, 1));
        assert_eq!(rows[0].value, Decimal::from_str("100.5").unwrap());
        assert!(parse_benchmark_csv("2026-02-01;0").is_err());
        assert!(parse_benchmark_csv("2026-13-01;10").is_err());
    }

    #[test]
    fn network_failure_is_reported_as_network_error() {
        // La rete si apre solo a mano: il test simula l'atto esplicito.
        let _finestra = net::NetworkWindow::open_by_user_action();
        let error = fetch_ecb_daily_from("http://127.0.0.1:1/ecb.xml").unwrap_err();
        assert!(matches!(error, MarketError::Network(_)), "{error:?}");
    }

    #[test]
    fn yahoo_chart_parses_valid_closes_and_filters_range() {
        let json = r#"{
          "chart": {
            "result": [{
              "meta": {"symbol": "EURUSD=X"},
              "timestamp": [1767312000, 1767398400, 1767484800],
              "indicators": {"quote": [{"close": [1.0856, null, 1.0912]}]}
            }],
            "error": null
          }
        }"#;
        let points = yahoo_fx_points(
            json,
            Currency::EUR,
            Currency::USD,
            date(2026, 1, 1),
            date(2026, 1, 31),
        )
        .unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].on, date(2026, 1, 2));
        assert_eq!(points[0].value, Decimal::from_str("1.0856").unwrap());
        assert_eq!(points[1].on, date(2026, 1, 4));
        assert_eq!(points[0].source, "Yahoo Finance");
        assert_eq!(points[0].base, Currency::EUR);
        assert_eq!(points[0].quote, Currency::USD);
        assert!(yahoo_fx_points(
            json,
            Currency::EUR,
            Currency::USD,
            date(2026, 2, 1),
            date(2026, 2, 2)
        )
        .is_err());
    }

    #[test]
    fn yahoo_url_uses_the_direct_pair_and_period_bounds() {
        let url = yahoo_fx_url(
            "https://example.test/chart/",
            Currency::EUR,
            Currency::USD,
            date(2026, 1, 1),
            date(2026, 12, 31),
        );
        assert!(url.contains("EURUSD=X"));
        assert!(url.contains("period1=1767225600"));
        assert!(url.contains("period2=1798761599"));
    }

    #[test]
    fn yahoo_provider_uses_injected_endpoint_and_enforces_timeout() {
        use std::net::TcpListener;

        let _finestra = net::NetworkWindow::open_by_user_action();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            std::thread::sleep(Duration::from_millis(300));
            drop(stream);
        });
        let provider = YahooFxProvider::new()
            .with_base_url(format!("http://{address}/chart"))
            .with_timeout(Duration::from_millis(50));
        assert_eq!(provider.base_url(), format!("http://{address}/chart"));
        assert_eq!(provider.timeout(), Duration::from_millis(50));
        let error = provider
            .series(
                Currency::EUR,
                Currency::USD,
                date(2026, 1, 1),
                date(2026, 1, 31),
            )
            .unwrap_err();
        assert!(matches!(error, MarketError::Network(_)), "{error:?}");
        server.join().unwrap();
    }

    use std::str::FromStr;
}
