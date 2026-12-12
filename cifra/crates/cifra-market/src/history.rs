//! Serie storiche Yahoo Finance con cache locale su disco.
//!
//! Il provider è deliberatamente separato dal vault: la cache contiene solo
//! dati pubblici di mercato e vive nella cartella dati dell'app. Il vault
//! cifrato resta l'unica sede dei dati dell'utente.
//!
//! Percorsi espliciti:
//! - cache valida entro il TTL → `hit`, nessuna rete;
//! - cache scaduta → richiesta e `refreshed`;
//! - rete assente/429 con cache → `stale`, con data dell'ultimo aggiornamento;
//! - rete assente/429 senza cache → errore, mai una serie vuota.

use super::{json_decimal, MarketError, YAHOO_FX_CHART_URL};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Fonte scritta in ogni barra e mostrata dalla UI.
pub const YAHOO_SERIES_SOURCE: &str = "Yahoo Finance";

/// TTL predefinito della cache: 15 minuti. Il chiamante può sovrascriverlo.
pub const DEFAULT_YAHOO_CACHE_TTL: Duration = Duration::from_secs(15 * 60);

const RANGES: &[&str] = &[
    "1d", "5d", "1mo", "3mo", "6mo", "1y", "2y", "5y", "10y", "ytd", "max",
];
const INTERVALS: &[&str] = &[
    "1m", "2m", "5m", "15m", "30m", "60m", "90m", "1h", "1d", "5d", "1wk", "1mo", "3mo",
];

/// Una barra giornaliera (o del periodo richiesto) di Yahoo Finance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YahooBar {
    pub on: NaiveDate,
    pub timestamp: i64,
    pub open: Option<Decimal>,
    pub high: Option<Decimal>,
    pub low: Option<Decimal>,
    pub close: Decimal,
    pub adj_close: Option<Decimal>,
    pub volume: Option<u64>,
}

/// Stato della cache restituito al chiamante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YahooCacheStatus {
    Hit,
    Miss,
    Refreshed,
    Stale,
}

impl YahooCacheStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hit => "hit",
            Self::Miss => "miss",
            Self::Refreshed => "refreshed",
            Self::Stale => "stale",
        }
    }
}

/// Metadati e barre restituiti dal provider.
#[derive(Debug, Clone, PartialEq)]
pub struct YahooSeriesResult {
    pub symbol: String,
    pub currency: Option<String>,
    pub interval: String,
    pub bars: Vec<YahooBar>,
    /// Istante dell'ultimo fetch riuscito, anche quando la risposta è in cache.
    pub fetched_at: String,
    pub cache_status: YahooCacheStatus,
    pub cache_age_seconds: Option<u64>,
    /// Presente solo quando si serve una cache stale.
    pub warning: Option<String>,
}

/// Configurazione della cache su disco. La cartella deve stare nei dati
/// dell'app, mai dentro il vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YahooCacheConfig {
    pub dir: PathBuf,
    pub ttl: Duration,
}

impl YahooCacheConfig {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            ttl: DEFAULT_YAHOO_CACHE_TTL,
        }
    }

    pub fn with_ttl(mut self, ttl: Duration) -> Self {
        self.ttl = ttl;
        self
    }
}

/// Provider HTTP della serie `chart` di Yahoo Finance.
#[derive(Debug, Clone)]
pub struct YahooSeriesProvider {
    base_url: String,
    timeout: Duration,
    user_agent: String,
    cache: Option<YahooCacheConfig>,
}

impl Default for YahooSeriesProvider {
    fn default() -> Self {
        Self {
            base_url: YAHOO_FX_CHART_URL.to_string(),
            timeout: Duration::from_secs(30),
            user_agent: "Cifra/0.1".to_string(),
            cache: None,
        }
    }
}

/// Query interna; il tipo è privato per non fissare nella UI i dettagli URL.
#[derive(Debug, Clone)]
struct YahooQuery {
    symbol: String,
    interval: String,
    range: Option<String>,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
}

impl YahooQuery {
    fn key(&self) -> String {
        match (&self.range, self.from, self.to) {
            (Some(range), _, _) => format!("range:{}:{}:{}", self.symbol, range, self.interval),
            (None, Some(from), Some(to)) => format!(
                "between:{}:{}:{}:{}",
                self.symbol,
                from.format("%Y-%m-%d"),
                to.format("%Y-%m-%d"),
                self.interval
            ),
            _ => format!("symbol:{}:{}", self.symbol, self.interval),
        }
    }

    fn url(&self, base_url: &str) -> String {
        let base = base_url.trim_end_matches('/');
        let symbol = &self.symbol;
        match (&self.range, self.from, self.to) {
            (Some(range), _, _) => format!(
                "{base}/{symbol}?range={range}&interval={}&includePrePost=false",
                self.interval
            ),
            (None, Some(from), Some(to)) => {
                let period1 = from.and_time(NaiveTime::MIN).and_utc().timestamp();
                let period2 = to
                    .and_time(NaiveTime::from_hms_opt(23, 59, 59).unwrap_or(NaiveTime::MIN))
                    .and_utc()
                    .timestamp();
                format!(
                    "{base}/{symbol}?period1={period1}&period2={period2}&interval={}&includePrePost=false",
                    self.interval
                )
            }
            _ => format!("{base}/{symbol}?interval={}", self.interval),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedSeries {
    query: String,
    symbol: String,
    currency: Option<String>,
    interval: String,
    fetched_at: String,
    saved_at: i64,
    bars: Vec<YahooBar>,
}

impl YahooSeriesProvider {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    pub fn with_cache(mut self, cache: YahooCacheConfig) -> Self {
        self.cache = Some(cache);
        self
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Serie per `range` Yahoo (`1mo`, `1y`, …). Il simbolo è configurabile.
    pub fn series(
        &self,
        symbol: &str,
        range: &str,
        interval: &str,
    ) -> Result<YahooSeriesResult, MarketError> {
        let query = YahooQuery {
            symbol: validate_symbol(symbol)?,
            interval: validate_interval(interval)?,
            range: Some(validate_range(range)?),
            from: None,
            to: None,
        };
        self.load(query)
    }

    /// Serie per intervallo esplicito di date (usata anche dai cambi FX).
    pub fn series_between(
        &self,
        symbol: &str,
        from: NaiveDate,
        to: NaiveDate,
        interval: &str,
    ) -> Result<YahooSeriesResult, MarketError> {
        if from > to {
            return Err(MarketError::Invalid(
                "l'intervallo storico è invertito".into(),
            ));
        }
        let query = YahooQuery {
            symbol: validate_symbol(symbol)?,
            interval: validate_interval(interval)?,
            range: None,
            from: Some(from),
            to: Some(to),
        };
        self.load(query)
    }

    fn load(&self, query: YahooQuery) -> Result<YahooSeriesResult, MarketError> {
        let cache_path = self.cache.as_ref().map(|cache| cache_path(cache, &query));
        let cached = cache_path
            .as_ref()
            .and_then(|path| read_cache(path, &query));
        let now = Utc::now();
        let age = cached
            .as_ref()
            .map(|entry| now.timestamp().saturating_sub(entry.saved_at).max(0) as u64);
        if let (Some(cache), Some(entry), Some(age)) = (&self.cache, &cached, age) {
            if age < cache.ttl.as_secs() {
                return Ok(result_from_cache(entry, YahooCacheStatus::Hit, age, None));
            }
        }

        match self.fetch(&query, now) {
            Ok(mut result) => {
                if let Some(path) = cache_path {
                    write_cache(&path, &query, &result, now.timestamp());
                }
                result.cache_status = if cached.is_some() {
                    YahooCacheStatus::Refreshed
                } else {
                    YahooCacheStatus::Miss
                };
                result.cache_age_seconds = if cached.is_some() { Some(0) } else { None };
                Ok(result)
            }
            Err(error) if is_transient(&error) => {
                if let (Some(entry), Some(age)) = (cached, age) {
                    let reason = if matches!(error, MarketError::RateLimited) {
                        "Yahoo Finance ha limitato le richieste (HTTP 429)".to_string()
                    } else {
                        error.to_string()
                    };
                    let warning = format!(
                        "rete non disponibile ({reason}); uso la cache aggiornata il {}",
                        entry.fetched_at
                    );
                    Ok(result_from_cache(
                        &entry,
                        YahooCacheStatus::Stale,
                        age,
                        Some(warning),
                    ))
                } else {
                    Err(error)
                }
            }
            Err(error) => Err(error),
        }
    }

    fn fetch(
        &self,
        query: &YahooQuery,
        now: DateTime<Utc>,
    ) -> Result<YahooSeriesResult, MarketError> {
        let url = query.url(&self.base_url);
        let request = crate::net::get(&url)?;
        let response = request
            .set("User-Agent", &self.user_agent)
            .timeout(self.timeout)
            .call()
            .map_err(|error| map_http_error(error, &query.symbol))?;
        let body = response
            .into_string()
            .map_err(|error| MarketError::Network(error.to_string()))?;
        let parsed = parse_yahoo_chart(&body, &query.symbol, query.from, query.to)?;
        Ok(YahooSeriesResult {
            symbol: parsed.symbol,
            currency: parsed.currency,
            interval: query.interval.clone(),
            bars: parsed.bars,
            fetched_at: now.to_rfc3339(),
            cache_status: YahooCacheStatus::Miss,
            cache_age_seconds: None,
            warning: None,
        })
    }
}

fn result_from_cache(
    entry: &CachedSeries,
    status: YahooCacheStatus,
    age: u64,
    warning: Option<String>,
) -> YahooSeriesResult {
    YahooSeriesResult {
        symbol: entry.symbol.clone(),
        currency: entry.currency.clone(),
        interval: entry.interval.clone(),
        bars: entry.bars.clone(),
        fetched_at: entry.fetched_at.clone(),
        cache_status: status,
        cache_age_seconds: Some(age),
        warning,
    }
}

fn is_transient(error: &MarketError) -> bool {
    matches!(error, MarketError::Network(_) | MarketError::RateLimited)
}

fn map_http_error(error: ureq::Error, symbol: &str) -> MarketError {
    match error {
        ureq::Error::Status(404, _) => MarketError::UnknownSymbol(symbol.to_string()),
        ureq::Error::Status(429, _) => MarketError::RateLimited,
        ureq::Error::Status(code, _) => MarketError::Network(format!("HTTP {code}")),
        other => MarketError::Network(other.to_string()),
    }
}

fn validate_symbol(symbol: &str) -> Result<String, MarketError> {
    let symbol = symbol.trim();
    if symbol.is_empty() {
        return Err(MarketError::Invalid("simbolo mancante".into()));
    }
    if symbol.len() > 32
        || !symbol
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || ".^=-_".contains(character))
    {
        return Err(MarketError::Invalid(format!(
            "simbolo Yahoo non valido: {symbol}"
        )));
    }
    Ok(symbol.to_string())
}

fn validate_range(range: &str) -> Result<String, MarketError> {
    let range = range.trim().to_ascii_lowercase();
    if RANGES.contains(&range.as_str()) {
        Ok(range)
    } else {
        Err(MarketError::Invalid(format!(
            "intervallo Yahoo non supportato: {range}"
        )))
    }
}

fn validate_interval(interval: &str) -> Result<String, MarketError> {
    let interval = interval.trim().to_ascii_lowercase();
    if INTERVALS.contains(&interval.as_str()) {
        Ok(interval)
    } else {
        Err(MarketError::Invalid(format!(
            "intervallo barre non supportato: {interval}"
        )))
    }
}

fn cache_path(cache: &YahooCacheConfig, query: &YahooQuery) -> PathBuf {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in query.key().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    cache.dir.join(format!("{hash:016x}.json"))
}

fn read_cache(path: &Path, query: &YahooQuery) -> Option<CachedSeries> {
    let bytes = std::fs::read(path).ok()?;
    let entry: CachedSeries = serde_json::from_slice(&bytes).ok()?;
    if entry.query == query.key() && !entry.bars.is_empty() {
        Some(entry)
    } else {
        None
    }
}

fn write_cache(path: &Path, query: &YahooQuery, result: &YahooSeriesResult, saved_at: i64) {
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    let entry = CachedSeries {
        query: query.key(),
        symbol: result.symbol.clone(),
        currency: result.currency.clone(),
        interval: result.interval.clone(),
        fetched_at: result.fetched_at.clone(),
        saved_at,
        bars: result.bars.clone(),
    };
    if let Ok(json) = serde_json::to_vec(&entry) {
        let _ = std::fs::write(path, json);
    }
}

/// Risultato del parser, indipendente dal trasporto HTTP.
#[derive(Debug, Clone, PartialEq)]
pub struct YahooChart {
    pub symbol: String,
    pub currency: Option<String>,
    pub bars: Vec<YahooBar>,
}

/// Interpreta una risposta `chart`. Le chiusure nulle/non positive vengono
/// scartate; le date duplicate vengono deduplicate (vince l'ultima) e le barre
/// sono sempre ordinate per data crescente.
pub fn parse_yahoo_chart(
    json: &str,
    symbol: &str,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
) -> Result<YahooChart, MarketError> {
    let root: serde_json::Value =
        serde_json::from_str(json).map_err(|error| MarketError::Invalid(error.to_string()))?;
    let chart = root
        .get("chart")
        .ok_or_else(|| MarketError::Invalid("risposta Yahoo senza chart".into()))?;
    if let Some(error) = chart.get("error").filter(|error| !error.is_null()) {
        let description = error
            .get("description")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        if description.to_lowercase().contains("no data")
            || description.to_lowercase().contains("not found")
        {
            return Err(MarketError::UnknownSymbol(symbol.to_string()));
        }
        return Err(MarketError::Invalid(format!(
            "Yahoo Finance: {description}"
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
    let quote = result
        .get("indicators")
        .and_then(|indicators| indicators.get("quote"))
        .and_then(serde_json::Value::as_array)
        .and_then(|items| items.first())
        .ok_or_else(|| MarketError::Invalid("Yahoo Finance non ha restituito barre".into()))?;
    let closes = quote
        .get("close")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| MarketError::Invalid("Yahoo Finance non ha restituito chiusure".into()))?;
    let opens = quote.get("open").and_then(serde_json::Value::as_array);
    let highs = quote.get("high").and_then(serde_json::Value::as_array);
    let lows = quote.get("low").and_then(serde_json::Value::as_array);
    let volumes = quote.get("volume").and_then(serde_json::Value::as_array);
    let adj_closes = result
        .get("indicators")
        .and_then(|indicators| indicators.get("adjclose"))
        .and_then(serde_json::Value::as_array)
        .and_then(|items| items.first())
        .and_then(|item| item.get("adjclose"))
        .and_then(serde_json::Value::as_array);

    let mut by_date = BTreeMap::new();
    for (index, timestamp) in timestamps.iter().enumerate() {
        let Some(timestamp) = timestamp.as_i64() else {
            continue;
        };
        let Some(day) = DateTime::from_timestamp(timestamp, 0).map(|instant| instant.date_naive())
        else {
            continue;
        };
        if from.is_some_and(|start| day < start) || to.is_some_and(|end| day > end) {
            continue;
        }
        let Some(close) = closes.get(index).and_then(price_value) else {
            continue;
        };
        let open = opens
            .and_then(|values| values.get(index))
            .and_then(price_value);
        let high = highs
            .and_then(|values| values.get(index))
            .and_then(price_value);
        let low = lows
            .and_then(|values| values.get(index))
            .and_then(price_value);
        let adj_close = adj_closes
            .and_then(|values| values.get(index))
            .and_then(price_value);
        let volume = volumes
            .and_then(|values| values.get(index))
            .and_then(volume_value);
        by_date.insert(
            day,
            YahooBar {
                on: day,
                timestamp,
                open,
                high,
                low,
                close,
                adj_close,
                volume,
            },
        );
    }
    if by_date.is_empty() {
        return Err(MarketError::Invalid(
            "Yahoo Finance non contiene barre utilizzabili nell'intervallo".into(),
        ));
    }
    let currency = result
        .get("meta")
        .and_then(|meta| meta.get("currency"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    Ok(YahooChart {
        symbol: symbol.to_string(),
        currency,
        bars: by_date.into_values().collect(),
    })
}

fn price_value(value: &serde_json::Value) -> Option<Decimal> {
    let parsed = json_decimal(value)?;
    if parsed <= Decimal::ZERO {
        return None;
    }
    Some(parsed)
}

fn volume_value(value: &serde_json::Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|text| text.parse::<u64>().ok()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn body() -> String {
        r#"{
          "chart": {
            "result": [{
              "meta": {"currency": "USD", "symbol": "SPY"},
              "timestamp": [1767398400, 1767312000, 1767398400, 1767484800],
              "indicators": {
                "quote": [{
                  "open": [101, 100, 102, 103],
                  "high": [102, 101, 103, 104],
                  "low": [100, 99, 101, 102],
                  "close": [101.5, 100.5, 102.5, 103],
                  "volume": [1000, 900, 1100, 1200]
                }],
                "adjclose": [{"adjclose": [101, 100, 102, 103]}]
              }
            }],
            "error": null
          }
        }"#
        .to_string()
    }

    fn serve(body: String, count: usize, status: &'static str) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let body_len = body.len();
        let handle = std::thread::spawn(move || {
            for _ in 0..count {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0_u8; 2048];
                let _ = stream.read(&mut request);
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {body_len}\r\nConnection: close\r\n\r\n{body}"
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{address}/chart"), handle)
    }

    #[test]
    fn parser_deduplicates_orders_and_reads_all_bar_fields() {
        let parsed = parse_yahoo_chart(&body(), "SPY", None, None).unwrap();
        assert_eq!(parsed.currency.as_deref(), Some("USD"));
        assert_eq!(parsed.bars.len(), 3);
        assert_eq!(parsed.bars[0].on, date(2026, 1, 2));
        assert_eq!(parsed.bars[0].close, "100.5".parse::<Decimal>().unwrap());
        assert_eq!(parsed.bars[0].open, Some(Decimal::from(100)));
        assert_eq!(parsed.bars[0].adj_close, Some(Decimal::from(100)));
        assert_eq!(parsed.bars[0].volume, Some(900));
        assert_eq!(parsed.bars[1].close, "102.5".parse::<Decimal>().unwrap());
        assert_eq!(parsed.bars[2].close, Decimal::from(103));
    }

    #[test]
    fn cache_hit_avoids_second_network_request() {
        // La rete si apre solo a mano: il test simula l'atto esplicito.
        let _finestra = crate::net::NetworkWindow::open_by_user_action();
        let (url, server) = serve(body(), 1, "200 OK");
        let dir = tempfile::tempdir().unwrap();
        let cache = YahooCacheConfig::new(dir.path()).with_ttl(Duration::from_secs(60));
        let provider = YahooSeriesProvider::new()
            .with_base_url(url)
            .with_cache(cache);
        let first = provider.series("SPY", "1mo", "1d").unwrap();
        let second = provider.series("SPY", "1mo", "1d").unwrap();
        server.join().unwrap();
        assert_eq!(first.cache_status, YahooCacheStatus::Miss);
        assert_eq!(second.cache_status, YahooCacheStatus::Hit);
        assert_eq!(first.bars, second.bars);
        assert!(dir.path().read_dir().unwrap().next().is_some());
    }

    #[test]
    fn expired_cache_refetches_and_marks_refreshed() {
        let _finestra = crate::net::NetworkWindow::open_by_user_action();
        let (url, server) = serve(body(), 2, "200 OK");
        let dir = tempfile::tempdir().unwrap();
        let cache = YahooCacheConfig::new(dir.path()).with_ttl(Duration::ZERO);
        let provider = YahooSeriesProvider::new()
            .with_base_url(url)
            .with_cache(cache)
            .with_timeout(Duration::from_secs(1));
        let first = provider.series("SPY", "1mo", "1d").unwrap();
        assert_eq!(first.cache_status, YahooCacheStatus::Miss);
        let refreshed = provider.series("SPY", "1mo", "1d").unwrap();
        server.join().unwrap();
        assert_eq!(refreshed.cache_status, YahooCacheStatus::Refreshed);
        assert_eq!(first.bars, refreshed.bars);
    }

    #[test]
    fn expired_cache_serves_stale_when_network_fails() {
        let _finestra = crate::net::NetworkWindow::open_by_user_action();
        let (url, server) = serve(body(), 1, "200 OK");
        let dir = tempfile::tempdir().unwrap();
        let cache = YahooCacheConfig::new(dir.path()).with_ttl(Duration::ZERO);
        let provider = YahooSeriesProvider::new()
            .with_base_url(url)
            .with_cache(cache)
            .with_timeout(Duration::from_secs(1));
        let first = provider.series("SPY", "1mo", "1d").unwrap();
        assert_eq!(first.cache_status, YahooCacheStatus::Miss);
        server.join().unwrap();
        let stale = provider.series("SPY", "1mo", "1d").unwrap();
        assert_eq!(stale.cache_status, YahooCacheStatus::Stale);
        assert!(stale.warning.unwrap().contains("rete non disponibile"));
        assert_eq!(stale.bars, first.bars);
    }

    #[test]
    fn missing_cache_and_network_is_an_error_not_an_empty_series() {
        let dir = tempfile::tempdir().unwrap();
        let provider = YahooSeriesProvider::new()
            .with_base_url("http://127.0.0.1:1/chart")
            .with_cache(YahooCacheConfig::new(dir.path()));
        let error = provider.series("SPY", "1mo", "1d").unwrap_err();
        assert!(matches!(error, MarketError::Network(_)), "{error:?}");
    }

    #[test]
    fn http_429_is_reported_and_stale_cache_is_used() {
        let _finestra = crate::net::NetworkWindow::open_by_user_action();
        let (url, server) = serve(body(), 1, "200 OK");
        let dir = tempfile::tempdir().unwrap();
        let cache = YahooCacheConfig::new(dir.path()).with_ttl(Duration::ZERO);
        let provider = YahooSeriesProvider::new()
            .with_base_url(url)
            .with_cache(cache)
            .with_timeout(Duration::from_secs(1));
        provider.series("SPY", "1mo", "1d").unwrap();
        server.join().unwrap();
        let (url, server) = serve("{}".into(), 1, "429 Too Many Requests");
        let provider = provider.with_base_url(url);
        let stale = provider.series("SPY", "1mo", "1d").unwrap();
        server.join().unwrap();
        assert_eq!(stale.cache_status, YahooCacheStatus::Stale);
    }

    #[test]
    fn invalid_symbol_returns_a_readable_error() {
        let (url, server) = serve(
            r#"{"chart":{"result":[],"error":{"code":"Not Found","description":"No data found, symbol may be delisted"}}}"#
                .into(),
            1,
            "200 OK",
        );
        let provider = YahooSeriesProvider::new().with_base_url(url);
        let error = provider
            .series("NOPE.NOT.A.SYMBOL", "1mo", "1d")
            .unwrap_err();
        server.join().unwrap();
        assert!(matches!(error, MarketError::UnknownSymbol(_)), "{error:?}");
    }
}
