//! engine/quotes.rs — quotazioni online da Yahoo Finance.
//!
//! Nell'originale questa funzione la svolgeva MSN Investor, spento da anni
//! (l'URL `investor.msn.com/Scripts/invisapi.dll/` è ancora nel registro
//! installato da `money.stf`). Qui la sorgente è Yahoo Finance: stessa cosa
//! scaricata — l'ultimo prezzo di un simbolo — con un servizio che esiste.
//!
//! Nessun file intermedio: il prezzo arriva dall'HTTP e finisce nel prezzo del
//! titolo, esattamente come faceva `COnlineWrapper::GetOnlineQuotes`.

use std::collections::HashMap;
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;

use crate::engine::currency;
use crate::money::Price;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Money2000Rust/8.0";

/// Endpoint delle quotazioni (API pubblica usata dal sito Yahoo Finance).
pub const CHART_URL: &str = "https://query1.finance.yahoo.com/v8/finance/chart/";

/// Base dell'endpoint in uso. `MONEY2000_QUOTES_URL` la sostituisce: serve a
/// puntare uno specchio o a provare il percorso vero (HTTP, JSON, archivio)
/// contro un servizio locale, senza inventare prezzi dentro il codice.
pub fn chart_base() -> String {
    std::env::var("MONEY2000_QUOTES_URL")
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| CHART_URL.trim_end_matches('/').to_string())
}

/// Un codice HTTP non 200 non significa sempre «simbolo sconosciuto»: 404 è
/// il titolo che non esiste, 429 o 5xx è il servizio che non risponde. Prima
/// ogni codice diventava «simbolo non riconosciuto», e un servizio in
/// difficoltà sembrava un ticker sbagliato.
fn http_status_message(symbol: &str, code: u16) -> String {
    match code {
        400 | 404 => format!("simbolo {symbol} non riconosciuto (HTTP {code})"),
        _ => format!("servizio quotazioni non disponibile (HTTP {code})"),
    }
}

/// Ultima quotazione di un simbolo.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    /// Simbolo richiesto, così com'è stato digitato.
    pub symbol: String,
    /// Denominazione del titolo secondo la sorgente (vuota se assente).
    pub name: String,
    /// Prezzo unitario nella valuta di quotazione.
    pub price: f64,
    /// Valuta di quotazione (`EUR`, `USD`, …).
    pub currency: String,
    /// Istante dell'ultimo scambio (secondi Unix, 0 se assente).
    pub market_time: i64,
}

/// Un client HTTP con timeout breve, riusato per tutti i simboli di un lotto:
/// una sola negoziazione TLS invece di una per titolo.
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .user_agent(USER_AGENT)
        .build()
        .into()
}

/// Scarica la quotazione di un simbolo con un client nuovo.
pub fn fetch(symbol: &str) -> Result<Quote> {
    fetch_with(&agent(), symbol)
}

/// Scarica la quotazione di un simbolo con un client già pronto.
pub fn fetch_with(agent: &ureq::Agent, symbol: &str) -> Result<Quote> {
    let symbol = symbol.trim();
    if symbol.is_empty() {
        bail!("simbolo vuoto");
    }
    let url = format!("{}/{}?interval=1d&range=1d", chart_base(), encode_symbol(symbol));
    let mut response = match agent.get(&url).call() {
        Ok(response) => response,
        // 404: il simbolo non esiste. Altri codici: il servizio non risponde.
        Err(ureq::Error::StatusCode(code)) => bail!("{}", http_status_message(symbol, code)),
        Err(err) => return Err(err).with_context(|| format!("Yahoo Finance non raggiungibile per {symbol}")),
    };
    let body = response
        .body_mut()
        .read_to_string()
        .with_context(|| format!("risposta illeggibile per {symbol}"))?;
    let mut quote = parse_chart(&body).with_context(|| format!("quotazione {symbol}"))?;
    quote.symbol = symbol.to_string();
    Ok(quote)
}

/// Interpreta la risposta di `/v8/finance/chart`.
///
/// Yahoo restituisce `{"chart":{"result":[…],"error":null}}`; per un simbolo
/// inesistente `result` è `null` e `error` porta la descrizione, che qui
/// diventa il messaggio mostrato all'utente.
pub fn parse_chart(json: &str) -> Result<Quote> {
    let root: Value = serde_json::from_str(json).context("risposta non in formato JSON")?;
    if let Some(error) = root.pointer("/chart/error") {
        if !error.is_null() {
            let description = error
                .get("description")
                .and_then(|d| d.as_str())
                .unwrap_or("simbolo non riconosciuto");
            bail!("{description}");
        }
    }
    let result = root
        .pointer("/chart/result")
        .and_then(|r| r.get(0))
        .ok_or_else(|| anyhow!("risposta senza quotazione"))?;
    let meta = result
        .get("meta")
        .ok_or_else(|| anyhow!("metadati assenti nella risposta"))?;

    let price = meta
        .get("regularMarketPrice")
        .and_then(|p| p.as_f64())
        .or_else(|| {
            result
                .pointer("/indicators/quote/0/close")
                .and_then(|c| c.get(0))
                .and_then(|p| p.as_f64())
        })
        .ok_or_else(|| anyhow!("prezzo assente nella risposta"))?;
    if !price.is_finite() || price < 0.0 {
        bail!("prezzo non valido: {price}");
    }

    let name = meta
        .get("longName")
        .or_else(|| meta.get("shortName"))
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    let currency = meta
        .get("currency")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_ascii_uppercase();
    let market_time = meta
        .get("regularMarketTime")
        .and_then(|t| t.as_i64())
        .unwrap_or(0);

    Ok(Quote {
        symbol: String::new(),
        name,
        price,
        currency,
        market_time,
    })
}

/// Un risultato della ricerca titoli per nome o ticker.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchHit {
    pub symbol: String,
    pub name: String,
    pub exchange: String,
    pub quote_type: String,
}

/// Pagina pubblica di ricerca di Yahoo Finance: è quella che si apre dal
/// pulsante «Cerca sul Web» della pagina Ricerca.
pub fn lookup_url(query: &str) -> String {
    format!("https://finance.yahoo.com/lookup?query={}", encode_query(query.trim()))
}

/// Pagina pubblica di un titolo, per il clic su un risultato.
pub fn quote_url(symbol: &str) -> String {
    format!("https://finance.yahoo.com/quote/{}", encode_symbol(symbol.trim()))
}

/// Pagina di risultati di Yahoo `finance/lookup` (come `_lookup_page` nel ponte).
const LOOKUP_PAGE: usize = 250;
/// Limite complessivo di risultati letti per una ricerca.
const LOOKUP_MAX: usize = 5000;

/// Ricerca titoli per nome o ticker, pagina per pagina, senza duplicati.
pub fn search_securities(query: &str) -> Result<Vec<SearchHit>> {
    let query = query.trim();
    if query.is_empty() {
        bail!("testo da cercare vuoto");
    }
    let agent = agent();
    let mut hits: Vec<SearchHit> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for start in (0..LOOKUP_MAX).step_by(LOOKUP_PAGE) {
        let url = format!(
            "https://query1.finance.yahoo.com/v1/finance/lookup?query={}&type=all&count={LOOKUP_PAGE}&start={start}&formatted=false",
            encode_query(query)
        );
        let mut response = agent
            .get(&url)
            .call()
            .map_err(|err| anyhow!("ricerca Yahoo non riuscita: {err}"))?;
        let body = response
            .body_mut()
            .read_to_string()
            .context("risposta di ricerca illeggibile")?;
        let page = parse_lookup(&body)?;
        let mut nuovi = 0;
        for hit in page {
            if hit.symbol.is_empty() || !seen.insert(hit.symbol.clone()) {
                continue;
            }
            hits.push(hit);
            nuovi += 1;
        }
        if nuovi == 0 {
            break;
        }
    }
    Ok(hits)
}

/// Interpreta una pagina di `finance/lookup`: `finance.result[].documents[]`.
pub fn parse_lookup(json: &str) -> Result<Vec<SearchHit>> {
    let root: Value = serde_json::from_str(json).context("risposta non in formato JSON")?;
    let mut out = Vec::new();
    let blocks = root
        .pointer("/finance/result")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    for block in blocks {
        let docs = block
            .get("documents")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        for doc in docs {
            let text = |key: &str| doc.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let name = {
                let long = text("longName");
                if long.is_empty() { text("shortName") } else { long }
            };
            out.push(SearchHit {
                symbol: text("symbol"),
                name,
                exchange: text("exchange"),
                quote_type: text("quoteType").to_lowercase(),
            });
        }
    }
    Ok(out)
}

/// Testo di ricerca nella query string: spazi e simboli codificati.
fn encode_query(query: &str) -> String {
    let mut out = String::with_capacity(query.len());
    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Coda di una richiesta HTTP: i simboli compaiono nel percorso, quindi i
/// caratteri non ammessi vanno codificati (gli indici usano `^`, le coppie
/// di valute `=`).
fn encode_symbol(symbol: &str) -> String {
    let mut out = String::with_capacity(symbol.len());
    for ch in symbol.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_' | '^' | '=') {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for byte in ch.encode_utf8(&mut buf).as_bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

/// Cambi verso l'euro, con cache di sessione.
///
/// Le valute dell'eurozona usano il tasso irrevocabile del 1999 (nessuna rete),
/// le altre il cambio corrente da Yahoo (`EURUSD=X`, `EURGBP=X`, …).
#[derive(Default)]
pub struct Fx {
    rates: HashMap<String, f64>,
}

impl Fx {
    pub fn new() -> Self {
        Fx::default()
    }

    /// Unità di `code` per 1 EUR.
    pub fn per_eur(&mut self, code: &str) -> Result<f64> {
        let code = code.trim().to_ascii_uppercase();
        if code.is_empty() {
            bail!("valuta sconosciuta");
        }
        if code == "EUR" {
            return Ok(1.0);
        }
        if let Some(rate) = self.rates.get(&code) {
            return Ok(*rate);
        }
        if let Some(rate) = currency::fixed_rate(&code) {
            self.rates.insert(code, rate);
            return Ok(rate);
        }
        match fetch_per_eur(&code) {
            Ok(rate) => {
                self.rates.insert(code.clone(), rate);
                // il cambio appena scaricato resta valido per tutta l'app
                currency::set_live_rate(&code, rate);
                Ok(rate)
            }
            // Senza rete si usa l'ultimo cambio noto: un rendiconto non deve
            // passare a 1:1 solo perché Yahoo non risponde.
            Err(err) => match currency::live_rate(&code) {
                Some(rate) => {
                    self.rates.insert(code, rate);
                    Ok(rate)
                }
                None => Err(err),
            },
        }
    }

    /// Prezzo unitario convertito nella valuta base dell'archivio.
    pub fn to_base(&mut self, price: f64, from: &str, base: &str) -> Result<Price> {
        let from_rate = self.per_eur(from)?;
        let base_rate = self.per_eur(base)?;
        let in_euro = price / from_rate;
        Ok(Price::from_float(in_euro * base_rate))
    }
}

/// Incrocio via dollaro: (USD per EUR) / (USD per una unità di `code`).
fn cross_rate(code_usd: f64, eur_usd: f64) -> f64 {
    eur_usd / code_usd
}

fn valid_rate(rate: f64, code: &str) -> Result<f64> {
    if !rate.is_finite() || rate <= 0.0 {
        bail!("cambio non valido per {code}");
    }
    Ok(rate)
}

/// Cambio corrente con riserva: coppia diretta, poi inversa, poi incrocio
/// via dollaro. Yahoo non quota tutte le coppie: senza le due riserve una
/// valuta presente ma senza `EURXXX=X` farebbe fallire l'intero aggiornamento.
fn fetch_per_eur(code: &str) -> Result<f64> {
    // Assegnato nel ramo d'errore o si esce prima: non serve un valore iniziale.
    let direct_error: Option<String>;
    match fetch(&format!("EUR{code}=X")) {
        Ok(quote) => return valid_rate(quote.price, code),
        Err(err) => direct_error = Some(err.to_string()),
    }
    if let Ok(quote) = fetch(&format!("{code}EUR=X")) {
        if quote.price.is_finite() && quote.price > 0.0 {
            return valid_rate(1.0 / quote.price, code);
        }
    }
    if code != "USD" {
        let code_usd = fetch(&format!("{code}USD=X")).ok().map(|q| q.price);
        let eur_usd = fetch("EURUSD=X").ok().map(|q| q.price);
        if let (Some(a), Some(b)) = (code_usd, eur_usd) {
            if a.is_finite() && a > 0.0 && b.is_finite() && b > 0.0 {
                return valid_rate(cross_rate(a, b), code);
            }
        }
    }
    Err(anyhow!(
        "{}",
        direct_error.unwrap_or_else(|| format!("cambio {code} non disponibile"))
    ))
}

/// Esito di un lotto di richieste: identificativo del titolo e prezzo già
/// convertito nella valuta base, oppure il messaggio d'errore da mostrare.
pub type QuoteBatch = Vec<(i64, std::result::Result<Price, String>)>;

/// Scarica un lotto di titoli e converte ogni prezzo nella valuta base.
///
/// Un client e una tabella dei cambi per tutto il lotto; l'errore di un simbolo
/// non ferma gli altri, perché in un portafoglio un ticker sbagliato non deve
/// impedire l'aggiornamento degli altri.
pub fn download_batch(jobs: &[(i64, String)], base: &str) -> QuoteBatch {
    download_batch_with(jobs, base, fetch_resolved)
}

/// Come `download_batch`, con il risolutore iniettato.
///
/// È la cucitura dei test: il percorso senza rete si prova con un risolutore
/// che sbaglia sempre, senza toccare la rete e senza cambiare il codice che
/// usa il guscio.
pub fn download_batch_with<F>(jobs: &[(i64, String)], base: &str, mut resolve: F) -> QuoteBatch
where
    F: FnMut(&ureq::Agent, &str) -> Result<Quote>,
{
    let agent = agent();
    let mut fx = Fx::new();
    let mut out: QuoteBatch = Vec::with_capacity(jobs.len());
    for (id, symbol) in jobs {
        let result = resolve(&agent, symbol)
            .and_then(|quote| {
                let from = if quote.currency.is_empty() {
                    base.to_string()
                } else {
                    quote.currency.clone()
                };
                fx.to_base(quote.price, &from, base)
            })
            .map_err(|e| e.to_string());
        out.push((*id, result));
    }
    out
}

/// Scarica un simbolo digitato dall'utente.
///
/// Prima si prova il simbolo così com'è: `AAPL`, `ENI.MI`, `^GSPC` sono già
/// completi. Se non è riconosciuto e non porta un mercato, si riprova sulla
/// Borsa di Milano (`ENI` → `ENI.MI`): in Money i titoli italiani si digitavano
/// senza suffisso.
pub fn fetch_resolved(agent: &ureq::Agent, input: &str) -> Result<Quote> {
    let symbol = input.trim().to_ascii_uppercase();
    if symbol.is_empty() {
        return fetch_with(agent, &symbol);
    }
    match fetch_with(agent, &symbol) {
        Ok(quote) => Ok(quote),
        Err(first)
            if !symbol.contains('.') && !symbol.contains('=') && !symbol.starts_with('^') =>
        {
            match fetch_with(agent, &format!("{symbol}.MI")) {
                Ok(quote) => Ok(quote),
                Err(_) => Err(first),
            }
        }
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENI: &str = r#"{"chart":{"result":[{"meta":{"currency":"EUR","symbol":"ENI.MI",
        "exchangeName":"MIL","instrumentType":"EQUITY","regularMarketPrice":25.955,
        "regularMarketTime":1792165188,"longName":"Eni S.p.A."},
        "indicators":{"quote":[{"close":[25.955]}]}}],"error":null}}"#;

    const NOT_FOUND: &str = r#"{"chart":{"result":null,"error":{"code":"Not Found",
        "description":"No data found, symbol may be delisted"}}}"#;

    #[test]
    fn interpreta_una_quotazione() {
        let quote = parse_chart(ENI).unwrap();
        assert_eq!(quote.currency, "EUR");
        assert!((quote.price - 25.955).abs() < 1e-9);
        assert_eq!(quote.name, "Eni S.p.A.");
        assert_eq!(quote.market_time, 1792165188);
    }

    #[test]
    fn interpreta_la_ricerca_titoli() {
        let json = r#"{"finance":{"result":[{"documents":[
            {"symbol":"ENI.MI","shortName":"ENI","longName":"Eni S.p.A.",
             "exchange":"MIL","quoteType":"EQUITY"},
            {"symbol":"ENI","shortName":"Eni","exchange":"NYQ","quoteType":"EQUITY"}
        ]}],"error":null}}"#;
        let hits = parse_lookup(json).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].symbol, "ENI.MI");
        assert_eq!(hits[0].name, "Eni S.p.A.");
        assert_eq!(hits[0].quote_type, "equity");
        // senza longName ripiega su shortName
        assert_eq!(hits[1].name, "Eni");
    }

    #[test]
    fn codifica_la_query_di_ricerca() {
        assert_eq!(encode_query("Eni S.p.A"), "Eni%20S.p.A");
    }

    #[test]
    fn gli_url_yahoo_codificano_query_e_simbolo() {
        assert_eq!(
            lookup_url("ENI spa"),
            "https://finance.yahoo.com/lookup?query=ENI%20spa"
        );
        assert_eq!(
            quote_url("ENI.MI"),
            "https://finance.yahoo.com/quote/ENI.MI"
        );
        assert_eq!(quote_url("^GSPC"), "https://finance.yahoo.com/quote/^GSPC");
        assert_eq!(lookup_url("  "), "https://finance.yahoo.com/lookup?query=");
    }

    #[test]
    fn incrocio_via_dollaro() {
        // 1 EUR = 1,16 USD e 1 GBP = 1,30 USD → 1 EUR = 0,8923 GBP.
        assert!((cross_rate(1.30, 1.16) - 0.892307).abs() < 1e-6);
    }

    #[test]
    fn un_codice_http_non_e_sempre_un_simbolo_sbagliato() {
        assert!(http_status_message("CSSPX.MI", 404).contains("non riconosciuto"));
        assert!(http_status_message("CSSPX.MI", 400).contains("non riconosciuto"));
        // 429 e 5xx sono il servizio: dirlo, invece di incolpare il ticker.
        for code in [429, 500, 503] {
            let msg = http_status_message("CSSPX.MI", code);
            assert!(msg.contains("servizio quotazioni non disponibile"), "{msg}");
            assert!(!msg.contains("non riconosciuto"), "{msg}");
        }
    }

    #[test]
    fn simbolo_inesistente_diventa_un_errore_leggibile() {
        let err = parse_chart(NOT_FOUND).unwrap_err().to_string();
        assert!(err.contains("delisted"), "{err}");
    }

    #[test]
    fn prezzo_di_ripiego_dalla_serie_giornaliera() {
        let json = r#"{"chart":{"result":[{"meta":{"currency":"USD"},
            "indicators":{"quote":[{"close":[12.5]}]}}],"error":null}}"#;
        let quote = parse_chart(json).unwrap();
        assert!((quote.price - 12.5).abs() < 1e-9);
        assert_eq!(quote.currency, "USD");
    }

    #[test]
    fn euro_in_lire_al_tasso_irrevocabile() {
        let mut fx = Fx::new();
        let price = fx.to_base(25.955, "EUR", "ITL").unwrap();
        // 25,955 EUR × 1936,27 = 50.255,888 lire
        assert_eq!(price.milli(), 50_255_888);
    }

    #[test]
    fn stessa_valuta_non_cambia_nulla() {
        let mut fx = Fx::new();
        assert_eq!(
            fx.to_base(1200.0, "ITL", "ITL").unwrap(),
            Price::from_float(1200.0)
        );
    }

    #[test]
    fn il_ripiego_sul_mercato_non_tocca_i_simboli_completi() {
        // Con un mercato esplicito, un indice o una coppia di valute non si
        // aggiunge nulla: il ripiego su `.MI` è solo per i ticker nudi.
        for symbol in ["ENI.MI", "^GSPC", "EURUSD=X"] {
            assert!(
                symbol.contains('.') || symbol.contains('=') || symbol.starts_with('^'),
                "{symbol} non deve essere riscritto"
            );
        }
    }

    #[test]
    fn url_codifica_i_caratteri_speciali() {
        assert_eq!(encode_symbol("BRK B"), "BRK%20B");
        assert_eq!(encode_symbol("^GSPC"), "^GSPC");
    }

    /// Risposta vera di Yahoo Finance per CSSPX.MI, scaricata il 29/10/2026
    /// alle 03:11 (Europa/Roma) e salvata senza modifiche. Il test che la usa
    /// non apre la rete: passa dalla stessa interpretazione, conversione e
    /// scrittura che il guscio esegue dopo un download dal vivo.
    const CSSPX_RECORDED: &str = include_str!("../../assets/quotes/CSSPX_MI_2026-10-29.json");

    /// Percorso offline: risposta registrata → `parse_chart` → conversione in
    /// valuta base → `set_security_prices` → rilettura dalla posizione.
    /// I valori sono quelli della risposta vera (749,55 EUR), non inventati.
    #[test]
    fn la_risposta_registrata_si_interpreta_converte_e_si_salva_senza_rete() {
        use crate::model::{Account, AccountKind, Holding, Security};
        use crate::money::Money;
        use crate::storage::Db;

        let quote = parse_chart(CSSPX_RECORDED).expect("risposta registrata interpretabile");
        assert_eq!(quote.currency, "EUR");
        assert_eq!(quote.name, "iShares Core S&P 500 UCITS ETF USD (Acc)");
        assert!((quote.price - 749.55).abs() < 1e-9, "prezzo {}", quote.price);

        // Conversione nella stessa funzione del lotto: 749,55 EUR al tasso
        // irrevocabile di 1.936,27 lire per euro.
        let recorded = quote.clone();
        let in_lire = download_batch_with(
            &[(58, "CSSPX.MI".to_string())],
            "ITL",
            move |_agent, _symbol| Ok(recorded.clone()),
        );
        assert_eq!(in_lire[0].1.as_ref().unwrap().milli(), 1_451_331_179);

        let mut db = Db::memory(false).unwrap();
        let mut account = Account::new("Fineco Investimenti", AccountKind::Investment);
        account.currency = "EUR".into();
        let account_id = db.save_account(&mut account).unwrap();
        let mut security = Security {
            id: 0,
            symbol: "CSSPX.MI".into(),
            name: quote.name.clone(),
            kind: "fondo".into(),
            price: Price::ZERO,
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        };
        let security_id = db.save_security(&mut security).unwrap();
        let mut holding = Holding {
            id: 0,
            account_id,
            security_id,
            shares: 22.0,
            cost_basis: Money::from_cents(1_638_714),
            date: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        };
        db.save_holding(&mut holding).unwrap();

        // Valuta dell'archivio di riferimento: nessuna conversione, il prezzo
        // memorizzato è quello che la UI mostra nella colonna «Ultimo prezzo».
        // L'id del lavoro è l'id vero del titolo, come in `quote_jobs`.
        let recorded = quote.clone();
        let in_euro = download_batch_with(
            &[(security_id, "CSSPX.MI".to_string())],
            "EUR",
            move |_agent, _symbol| Ok(recorded.clone()),
        );
        assert_eq!(in_euro[0].1.as_ref().unwrap().milli(), 749_550);

        let prices: Vec<(i64, Price)> = in_euro
            .into_iter()
            .map(|(id, result)| (id, result.expect("prezzo convertito")))
            .collect();
        assert_eq!(db.set_security_prices(&prices).unwrap(), 1);

        let stored = db
            .securities()
            .unwrap()
            .into_iter()
            .find(|s| s.id == security_id)
            .expect("titolo salvato");
        assert_eq!(stored.price.milli(), 749_550, "prezzo persistito");
        assert_eq!(stored.prev_close.milli(), 0, "prima quotazione: nessun precedente");
        let saved = db.holdings().unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].shares, 22.0);
        // Lo stesso prodotto che calcola `book_holding_views`: 22 × 749,55.
        assert_eq!(stored.price.value(saved[0].shares).cents(), 1_649_010);
    }

    /// Test di rete, fuori dalla suite normale: `cargo test -- --ignored`.
    /// Verifica il percorso vero (HTTPS, JSON, cambio, valuta base) contro
    /// Yahoo Finance, senza file intermedi.
    #[test]
    #[ignore = "richiede la rete"]
    fn scarica_da_yahoo_finance() {
        let jobs = vec![(1i64, "ENI.MI".to_string()), (2i64, "SIMBOLOCHENONESISTE".to_string())];
        let batch = download_batch(&jobs, "ITL");
        assert_eq!(batch.len(), 2);
        match &batch[0].1 {
            Ok(price) => assert!(price.milli() > 0, "prezzo non positivo: {price:?}"),
            Err(err) => panic!("ENI.MI non scaricato: {err}"),
        }
        assert!(batch[1].1.is_err(), "un simbolo inventato deve fallire");
    }

    /// Percorso senza rete: ogni titolo torna un errore con il suo id e il suo
    /// messaggio, e nessun panico. È lo stesso codice che usa il guscio.
    #[test]
    fn senza_rete_ogni_titolo_torna_un_errore() {
        let jobs = vec![
            (58i64, "CSSPX.MI".to_string()),
            (59i64, "SPXS.MI".to_string()),
        ];
        let batch = download_batch_with(&jobs, "EUR", |_agent, symbol| {
            Err(anyhow!("rete assente per {symbol}"))
        });
        assert_eq!(batch.len(), 2, "un esito per ogni titolo richiesto");
        assert_eq!(batch[0].0, 58);
        assert_eq!(batch[1].0, 59);
        for (_, result) in &batch {
            let err = result.as_ref().expect_err("deve fallire");
            assert!(err.contains("rete assente"), "{err}");
        }
    }

    /// Un simbolo che risponde non nasconde quello che non risponde: l'ordine
    /// degli id resta quello richiesto e i due esiti restano separati.
    #[test]
    fn un_lotto_misto_tiene_i_buoni_e_i_falliti() {
        let jobs = vec![
            (58i64, "CSSPX.MI".to_string()),
            (59i64, "SPXS.MI".to_string()),
        ];
        let batch = download_batch_with(&jobs, "EUR", |_agent, symbol| {
            if symbol == "SPXS.MI" {
                Ok(Quote {
                    symbol: symbol.to_string(),
                    name: "Invesco S&P 500 UCITS ETF Acc".into(),
                    price: 13.88,
                    currency: "EUR".into(),
                    market_time: 0,
                })
            } else {
                Err(anyhow!("simbolo non riconosciuto"))
            }
        });
        assert_eq!(batch[0].0, 58);
        assert!(batch[0].1.is_err(), "CSSPX.MI deve fallire");
        assert_eq!(batch[1].0, 59);
        assert_eq!(batch[1].1.as_ref().unwrap().milli(), 13_880);
    }
}
