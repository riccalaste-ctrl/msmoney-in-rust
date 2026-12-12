//! Scala di BTP reali costruita da fonti pubbliche.
//!
//! - **MEF**: CSV ufficiale «Scadenze suddivise per anno» con ISIN, tipo,
//!   cedola e scadenza. Il nome del file contiene il mese di aggiornamento;
//!   proviamo gli ultimi quattro mesi, senza leggere la pagina HTML.
//! - **Borsa Italiana**: API JSON del grafico per l'ultimo prezzo di mercato.
//!   Il token anonimo è letto dalla pagina dedicata al grafico; i dati di
//!   mercato arrivano esclusivamente dall'API JSON, non da HTML.
//!
//! Se Borsa non risponde, il titolo resta quello reale del MEF ma prezzo e
//! rendimento sono marcati come stima a 100. Se il MEF non risponde non
//! vengono inventati titoli: la richiesta fallisce con un errore esplicito.

use chrono::{DateTime, Datelike, Months, NaiveDate, Utc};
use cifra_invest::bonds::{
    accrued_interest, bond_cash_flows, modified_duration as bond_modified_duration,
    yield_to_maturity, BondPosition,
};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::time::Duration;

use crate::MarketError;

/// URL della pagina che contiene il token anonimo dell'API grafici.
pub const BORSA_TOKEN_URL: &str =
    "https://grafici.borsaitaliana.it/interactive-chart/{isin}-XMIL?lang=it";
/// API JSON dello storico/prezzo Borsa Italiana.
pub const BORSA_HISTORY_URL: &str =
    "https://grafici.borsaitaliana.it/api/instruments/{isin},XMIL,ISIN/history/period";
/// Base del CSV MEF; il nome file viene composto con il mese di aggiornamento.
pub const MEF_CSV_BASE: &str = "https://www.dt.mef.gov.it/export/sites/sitodt/modules/documenti_it/debito_pubblico/scadenze_titoli_suddivise_per_anno";
/// Ricerca Yahoo per ISIN: serve a capire se Yahoo espone il singolo titolo.
pub const YAHOO_SEARCH_URL: &str = "https://query1.finance.yahoo.com/v1/finance/search";
/// Endpoint `chart` già usato dalle serie storiche, riusato per l'ultimo prezzo.
pub const YAHOO_CHART_URL: &str = "https://query1.finance.yahoo.com/v8/finance/chart";
/// Endpoint JSON dei riepiloghi Yahoo: contiene il rendimento distribuito
/// degli ETF BTP, l'unico dato di rendimento obbligazionario italiano che
/// Yahoo espone pubblicamente senza scraping HTML.
pub const YAHOO_QUOTE_SUMMARY_URL: &str =
    "https://query1.finance.yahoo.com/v10/finance/quoteSummary";
/// Cookie anonimo Yahoo necessario per il crumb dell'endpoint quoteSummary.
pub const YAHOO_COOKIE_URL: &str = "https://fc.yahoo.com";
/// Crumb anonimo Yahoo, ricavato dal cookie di sessione.
pub const YAHOO_CRUMB_URL: &str = "https://query1.finance.yahoo.com/v1/test/getcrumb";

/// ETF BTP quotati su Yahoo usati come curva di rendimento dichiarata.
/// Yahoo non indicizza i singoli BTP del MOT: il titolo e il prezzo restano
/// MEF/Borsa, mentre questi ETF forniscono un rendimento di mercato reale.
const YAHOO_BOND_ETFS: &[(&str, &str, u32)] = &[
    ("BTP13.MI", "Amundi Italy BTP 1-3Y UCITS ETF", 2),
    ("IITB.MI", "iShares Italy Govt Bond UCITS ETF", 7),
];

/// Endpoint sostituibile solo per test locali dichiarati. In produzione le
/// variabili non sono impostate e restano le costanti pubbliche.
fn env_url(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

/// Metodo Ongaro: scala corta di titoli governativi a tasso fisso. Le scadenze
/// devono restare vicine all'anno di spesa, altrimenti la duration sale e la
/// scala perde la sua funzione di liquidità.
const MAX_MATURITY_GAP_MONTHS: i64 = 18;
const ONGARO_DURATION_TARGET: Decimal = Decimal::from_parts(3, 0, 0, false, 0);

/// Un titolo reale presente nel CSV MEF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtpMetadata {
    pub isin: String,
    pub kind: String,
    pub coupon_rate: Decimal,
    pub maturity: NaiveDate,
    pub outstanding: Decimal,
}

/// Prezzo di mercato per 100 di nominale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtpMarketPrice {
    pub clean_price: Decimal,
    pub on: NaiveDate,
    pub estimated: bool,
    pub source: String,
}

/// Rendimento reale di un ETF BTP letto da Yahoo Finance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YahooBondYield {
    pub symbol: String,
    pub name: String,
    /// Rendimento annuo in frazione (0,0253 = 2,53%).
    pub yield_rate: Decimal,
    pub price: Decimal,
    pub on: NaiveDate,
    /// Anni di riferimento usati per interpolare la curva.
    pub anchor_years: u32,
}

/// Parametri della scala, in euro e frazioni decimali.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtpLadderParams {
    pub settlement: NaiveDate,
    pub annual_expenses: Decimal,
    pub years: u32,
    pub available_capital: Decimal,
    pub inflation: Decimal,
    pub equity_share: Decimal,
}

/// Una chiamata di rete, mostrata nella UI e nel rapporto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtpSourceCall {
    pub provider: String,
    pub url: String,
    pub outcome: String,
    pub detail: String,
}

/// Un titolo scelto per uno scalino, con tutti i valori calcolati.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtpLadderRung {
    pub target_year: i32,
    pub expense: Decimal,
    pub isin: String,
    pub kind: String,
    pub coupon_rate: Decimal,
    pub maturity: NaiveDate,
    pub clean_price: Decimal,
    pub accrued_per_100: Decimal,
    pub dirty_price: Decimal,
    pub yield_to_maturity: Decimal,
    pub quantity: u32,
    pub nominal: Decimal,
    pub invested: Decimal,
    pub coupon_income: Decimal,
    pub maturity_value: Decimal,
    pub coverage: Decimal,
    pub uncovered: Decimal,
    pub maturity_gap_months: i64,
    pub modified_duration: Decimal,
    pub price_on: NaiveDate,
    pub price_estimated: bool,
    pub price_source: String,
    /// Rendimento di mercato Yahoo usato per l'interesse stimato.
    pub market_yield: Option<Decimal>,
    pub market_yield_symbol: Option<String>,
    /// Interesse semplice stimato: nominale × rendimento × anni a scadenza.
    pub expected_interest: Decimal,
    pub years_to_maturity: Decimal,
}

/// Piano completo con dati di fonte, fallback e diagnostica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtpLadderPlan {
    pub settlement: NaiveDate,
    pub mef_as_of: String,
    pub annual_expenses: Decimal,
    pub inflation: Decimal,
    pub years: u32,
    pub available_capital: Decimal,
    pub equity_share_requested: Decimal,
    pub bond_budget_target: Decimal,
    pub bond_budget: Decimal,
    pub equity_budget: Decimal,
    pub required_capital: Decimal,
    pub total_expenses: Decimal,
    pub covered_expenses: Decimal,
    pub uncovered_expenses: Decimal,
    pub coverage: Decimal,
    pub total_coupon_income: Decimal,
    pub total_maturity_value: Decimal,
    pub total_invested: Decimal,
    pub weighted_yield: Decimal,
    pub weighted_modified_duration: Decimal,
    pub equity_share_actual: Decimal,
    pub full_coverage: bool,
    pub total_expected_interest: Decimal,
    /// Rendimenti ETF BTP letti da Yahoo, con simbolo e data di mercato.
    pub yahoo_yields: Vec<YahooBondYield>,
    pub market_yield_source: String,
    pub market_yield_as_of: Option<NaiveDate>,
    pub interest_convention: String,
    pub rungs: Vec<BtpLadderRung>,
    pub source_calls: Vec<BtpSourceCall>,
    pub warnings: Vec<String>,
}

/// Provider opt-in: senza consenso non effettua alcuna richiesta.
#[derive(Debug, Clone)]
pub struct BtpProvider {
    consent: bool,
    timeout: Duration,
    user_agent: String,
    mef_base: String,
    token_url: String,
    history_url: String,
    yahoo_search_url: String,
    yahoo_chart_url: String,
    yahoo_quote_summary_url: String,
    yahoo_cookie_url: String,
    yahoo_crumb_url: String,
    /// True quando gli endpoint sono stati sostituiti da fixture locali.
    test_override: bool,
}

impl Default for BtpProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl BtpProvider {
    pub fn new() -> Self {
        let timeout = std::env::var("CIFRA_BTP_TIMEOUT_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .map(Duration::from_millis)
            .unwrap_or(Duration::from_secs(20));
        let test_override = [
            "CIFRA_BTP_MEF_BASE",
            "CIFRA_BTP_BORSA_TOKEN_URL",
            "CIFRA_BTP_BORSA_HISTORY_URL",
            "CIFRA_BTP_YAHOO_SEARCH_URL",
            "CIFRA_BTP_YAHOO_CHART_URL",
            "CIFRA_BTP_YAHOO_SUMMARY_URL",
            "CIFRA_BTP_YAHOO_COOKIE_URL",
            "CIFRA_BTP_YAHOO_CRUMB_URL",
        ]
        .iter()
        .any(|key| std::env::var_os(key).is_some());
        Self {
            consent: false,
            timeout,
            // Yahoo rifiuta gli user agent non browser con HTTP 429; il CSV
            // MEF e Borsa accettano lo stesso identificativo. Non vengono
            // inviati cookie dell'utente: solo un cookie anonimo Yahoo.
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36".into(),
            mef_base: env_url("CIFRA_BTP_MEF_BASE", MEF_CSV_BASE),
            token_url: env_url("CIFRA_BTP_BORSA_TOKEN_URL", BORSA_TOKEN_URL),
            history_url: env_url("CIFRA_BTP_BORSA_HISTORY_URL", BORSA_HISTORY_URL),
            yahoo_search_url: env_url("CIFRA_BTP_YAHOO_SEARCH_URL", YAHOO_SEARCH_URL),
            yahoo_chart_url: env_url("CIFRA_BTP_YAHOO_CHART_URL", YAHOO_CHART_URL),
            yahoo_quote_summary_url: env_url(
                "CIFRA_BTP_YAHOO_SUMMARY_URL",
                YAHOO_QUOTE_SUMMARY_URL,
            ),
            yahoo_cookie_url: env_url("CIFRA_BTP_YAHOO_COOKIE_URL", YAHOO_COOKIE_URL),
            yahoo_crumb_url: env_url("CIFRA_BTP_YAHOO_CRUMB_URL", YAHOO_CRUMB_URL),
            test_override,
        }
    }

    pub fn with_consent(mut self, consent: bool) -> Self {
        self.consent = consent;
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Costruisce la scala con dati live. Le chiamate andate a buon fine e
    /// quelle fallite restano nel risultato.
    pub fn plan(&self, params: &BtpLadderParams) -> Result<BtpLadderPlan, MarketError> {
        if !self.consent {
            return Err(MarketError::ConsentRequired);
        }
        if params.years == 0 || params.years > 50 {
            return Err(MarketError::Invalid(
                "la scala deve durare fra 1 e 50 anni".into(),
            ));
        }
        if params.annual_expenses <= Decimal::ZERO || params.available_capital <= Decimal::ZERO {
            return Err(MarketError::Invalid(
                "spese e capitale disponibile devono essere positivi".into(),
            ));
        }
        if !(Decimal::ZERO..=Decimal::ONE).contains(&params.equity_share) {
            return Err(MarketError::Invalid(
                "la quota azionaria deve essere compresa fra 0 e 100".into(),
            ));
        }
        if params.inflation <= Decimal::from(-1) {
            return Err(MarketError::Invalid(
                "l'inflazione deve essere maggiore di -100%".into(),
            ));
        }

        let mut calls = Vec::new();
        let (metadata, mef_as_of) = self.fetch_mef(params.settlement, &mut calls)?;
        let mut borsa = BorsaSession::new(self);
        let mut yahoo = YahooSession::new(self);
        let mut warnings = Vec::new();
        if self.test_override {
            warnings.push(
                "Questa esecuzione usa endpoint di rete sostituiti da una fixture locale dichiarata (CIFRA_BTP_*): i valori non sono quotazioni di produzione."
                    .into(),
            );
        }
        let yahoo_yields = yahoo.market_yields(&mut calls);
        let mut market_yield_source = if yahoo_yields.is_empty() {
            "YTM dei titoli MEF/Borsa (Yahoo Finance non ha fornito la curva ETF BTP)".to_string()
        } else {
            format!(
                "Yahoo Finance: {}",
                yahoo_yields
                    .iter()
                    .map(|item| format!("{} {}", item.symbol, item.name))
                    .collect::<Vec<_>>()
                    .join(" + ")
            )
        };
        if self.test_override {
            market_yield_source
                .push_str(" · endpoint di test locale dichiarato, non dati di produzione");
        }
        let market_yield_as_of = yahoo_yields.iter().map(|item| item.on).max();
        let mut prices: BTreeMap<String, BtpMarketPrice> = BTreeMap::new();
        let mut selected: Vec<Option<(BtpMetadata, BtpMarketPrice)>> =
            Vec::with_capacity(params.years as usize);
        let mut used = BTreeSet::new();

        for offset in 0..params.years {
            let target_year = params.settlement.year() + offset as i32 + 1;
            let candidates = candidates_for(&metadata, params.settlement, target_year, &used);
            let mut chosen = None;
            for candidate in &candidates {
                let price = if let Some(price) = prices.get(&candidate.isin) {
                    Some(price.clone())
                } else {
                    let fetched = yahoo
                        .price(&candidate.isin, &mut calls)
                        .or_else(|| borsa.price(&candidate.isin, &mut calls));
                    if let Some(price) = &fetched {
                        prices.insert(candidate.isin.clone(), price.clone());
                    }
                    fetched
                };
                if let Some(price) = price {
                    used.insert(candidate.isin.clone());
                    chosen = Some((candidate.clone(), price));
                    break;
                }
            }
            if chosen.is_none() {
                // Se Borsa non risponde per nessun candidato, il titolo MEF
                // resta reale: prezzo 100 e YTM cedolare sono una stima
                // dichiarata, mai un ISIN inventato.
                if let Some(candidate) = candidates.first() {
                    used.insert(candidate.isin.clone());
                    warnings.push(format!(
                        "Borsa Italiana non ha restituito il prezzo per {}: usata la stima a 100, marcata in tabella.",
                        candidate.isin
                    ));
                    chosen = Some((
                        candidate.clone(),
                        BtpMarketPrice {
                            clean_price: Decimal::from(100),
                            on: params.settlement,
                            estimated: true,
                            source: "Stima a 100 (prezzo Borsa non disponibile)".into(),
                        },
                    ));
                } else {
                    warnings.push(format!(
                        "Nessun BTP MEF con scadenza compatibile per il {target_year}."
                    ));
                }
            }
            selected.push(chosen);
        }

        if selected.iter().all(Option::is_none) {
            return Err(MarketError::Invalid(
                "il CSV MEF non contiene BTP utilizzabili per gli anni richiesti".into(),
            ));
        }

        if let Some(reason) = yahoo.disabled_reason.clone() {
            warnings.push(format!(
                "Yahoo Finance non ha fornito i prezzi ({reason}): la scala usa la fonte già integrata, Borsa Italiana. L'esito è visibile nelle chiamate di rete."
            ));
        }

        let mut rungs = Vec::with_capacity(selected.len());
        for (offset, choice) in selected.into_iter().enumerate() {
            let target_year = params.settlement.year() + offset as i32 + 1;
            let expense = params.annual_expenses
                * decimal_pow(Decimal::ONE + params.inflation, offset as u32);
            if let Some((metadata, price)) = choice {
                rungs.push(make_rung(
                    &metadata,
                    &price,
                    target_year,
                    expense,
                    params.settlement,
                )?);
            } else {
                rungs.push(BtpLadderRung {
                    target_year,
                    expense,
                    isin: String::new(),
                    kind: "nessun titolo".into(),
                    coupon_rate: Decimal::ZERO,
                    maturity: params.settlement,
                    clean_price: Decimal::ZERO,
                    accrued_per_100: Decimal::ZERO,
                    dirty_price: Decimal::ZERO,
                    yield_to_maturity: Decimal::ZERO,
                    quantity: 0,
                    nominal: Decimal::ZERO,
                    invested: Decimal::ZERO,
                    coupon_income: Decimal::ZERO,
                    maturity_value: Decimal::ZERO,
                    coverage: Decimal::ZERO,
                    uncovered: expense,
                    maturity_gap_months: 0,
                    modified_duration: Decimal::ZERO,
                    price_on: params.settlement,
                    price_estimated: true,
                    price_source: "Nessun titolo".into(),
                    market_yield: None,
                    market_yield_symbol: None,
                    expected_interest: Decimal::ZERO,
                    years_to_maturity: Decimal::ZERO,
                });
            }
        }

        // Il rendimento ETF Yahoo è la curva di mercato dichiarata. Se Yahoo
        // non risponde si usa l'YTM effettivo del titolo, marcato nel DTO.
        for rung in &mut rungs {
            if rung.isin.is_empty() {
                continue;
            }
            let quote = yahoo_yield_for(rung.years_to_maturity, &yahoo_yields);
            if let Some((yield_rate, symbol)) = quote {
                rung.market_yield = Some(yield_rate);
                rung.market_yield_symbol = Some(symbol);
            } else {
                rung.market_yield = Some(rung.yield_to_maturity);
                rung.market_yield_symbol = Some("YTM Borsa (fallback)".into());
            }
        }

        let mut plan = scale_plan(params, mef_as_of, rungs, calls, warnings)?;
        if yahoo_yields.is_empty() {
            plan.warnings.push(
                "Yahoo Finance non ha fornito la curva ETF BTP: gli interessi stimati usano l'YTM effettivo del titolo MEF/Borsa, non un dato Yahoo. La provenienza è indicata in tabella.".into(),
            );
        }
        if plan.rungs.iter().any(|rung| {
            rung.market_yield
                .is_some_and(|yield_rate| yield_rate <= Decimal::ZERO)
        }) {
            plan.warnings.push(
                "Almeno uno scalino ha rendimento zero o negativo: gli interessi stimati non sono positivi e la copertura dipende solo dal rimborso del nominale. Non viene sostituito con un valore finto.".into(),
            );
        }
        plan.yahoo_yields = yahoo_yields;
        plan.market_yield_source = market_yield_source;
        plan.market_yield_as_of = market_yield_as_of;
        plan.interest_convention = "Interessi stimati = nominale × rendimento Yahoo × anni alla scadenza (ACT/365). Le cedole effettive sono mostrate a parte.".into();
        Ok(plan)
    }

    fn fetch_mef(
        &self,
        settlement: NaiveDate,
        calls: &mut Vec<BtpSourceCall>,
    ) -> Result<(Vec<BtpMetadata>, String), MarketError> {
        for (url, as_of) in mef_candidates(settlement, &self.mef_base) {
            match self.get(&url) {
                Ok(body) => {
                    let metadata = parse_mef_csv(&body);
                    calls.push(BtpSourceCall {
                        provider: "MEF".into(),
                        url: url.clone(),
                        outcome: "200 OK".into(),
                        detail: format!("{} BTP a tasso fisso", metadata.len()),
                    });
                    if metadata.is_empty() {
                        continue;
                    }
                    return Ok((metadata, as_of));
                }
                Err(error) => {
                    calls.push(BtpSourceCall {
                        provider: "MEF".into(),
                        url: url.clone(),
                        outcome: "errore".into(),
                        detail: error.clone(),
                    });
                }
            }
        }
        // Il ponte desktop mostra solo frasi del catalogo: questa frase resta
        // esplicita sulla causa senza esporre URL o testo tecnico non tradotto.
        // Il dettaglio dei singoli tentativi resta in `calls`.
        Err(MarketError::Network(
            "Rete non disponibile: il CSV MEF non è raggiungibile. La scala non viene costruita con dati inventati; controlla la connessione e riprova"
                .into(),
        ))
    }

    fn get(&self, url: &str) -> Result<String, String> {
        let response = crate::net::get(url)
            .map_err(|error| error.to_string())?
            .set("User-Agent", &self.user_agent)
            .timeout(self.timeout)
            .call()
            .map_err(|error| error.to_string())?;
        if response.status() != 200 {
            return Err(format!("HTTP {}", response.status()));
        }
        let mut bytes = Vec::new();
        response
            .into_reader()
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        // Il CSV MEF è in Windows-1252, ma i campi usati sono ASCII.
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn get_with_cookie(&self, url: &str, cookie: &str) -> Result<String, String> {
        let response = crate::net::get(url)
            .map_err(|error| error.to_string())?
            .set("User-Agent", &self.user_agent)
            .set("Cookie", cookie)
            .timeout(self.timeout)
            .call()
            .map_err(|error| error.to_string())?;
        if response.status() != 200 {
            return Err(format!("HTTP {}", response.status()));
        }
        let mut bytes = Vec::new();
        response
            .into_reader()
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Yahoo restituisce 404 su `fc.yahoo.com` ma imposta comunque il cookie
    /// anonimo. Accettiamo quel caso controllando la risposta anche in errore.
    fn get_cookie(&self, url: &str) -> Result<String, String> {
        let response = match crate::net::get(url).map_err(|error| error.to_string())?
            .set("User-Agent", &self.user_agent)
            .timeout(self.timeout)
            .call()
        {
            Ok(response) => response,
            Err(ureq::Error::Status(_, response)) => response,
            Err(error) => return Err(error.to_string()),
        };
        let cookie = response
            .all("set-cookie")
            .into_iter()
            .filter_map(|header| header.split(';').next())
            .filter(|pair| pair.starts_with("A1=") || pair.starts_with("A3="))
            .collect::<Vec<_>>()
            .join("; ");
        if cookie.is_empty() {
            return Err(format!("HTTP {} senza cookie A3", response.status()));
        }
        Ok(cookie)
    }
}

struct BorsaSession<'a> {
    provider: &'a BtpProvider,
    token: Option<String>,
    token_attempted: bool,
}

impl<'a> BorsaSession<'a> {
    fn new(provider: &'a BtpProvider) -> Self {
        Self {
            provider,
            token: None,
            token_attempted: false,
        }
    }

    fn token(&mut self, calls: &mut Vec<BtpSourceCall>) -> Option<String> {
        if self.token_attempted {
            return self.token.clone();
        }
        self.token_attempted = true;
        let url = self.provider.token_url.replace("{isin}", "IT0001174611");
        match self.provider.get(&url) {
            Ok(body) => {
                if let Some(token) = extract_token(&body) {
                    calls.push(BtpSourceCall {
                        provider: "Borsa Italiana".into(),
                        url,
                        outcome: "200 OK".into(),
                        detail: "token anonimo API grafici".into(),
                    });
                    self.token = Some(token);
                } else {
                    let error = "token assente nella pagina del grafico".to_string();
                    calls.push(BtpSourceCall {
                        provider: "Borsa Italiana".into(),
                        url,
                        outcome: "errore".into(),
                        detail: error.clone(),
                    });
                }
            }
            Err(error) => {
                calls.push(BtpSourceCall {
                    provider: "Borsa Italiana".into(),
                    url,
                    outcome: "errore".into(),
                    detail: error,
                });
            }
        }
        self.token.clone()
    }

    fn price(&mut self, isin: &str, calls: &mut Vec<BtpSourceCall>) -> Option<BtpMarketPrice> {
        let token = self.token(calls)?;
        let url = self
            .provider
            .history_url
            .replace("{isin}", isin)
            .to_string()
            + "?period=1M&add-last-price=true";
        match self.provider.get_with_token(&url, &token) {
            Ok(body) => match parse_borsa_history(&body) {
                Some((clean_price, on)) => {
                    calls.push(BtpSourceCall {
                        provider: "Borsa Italiana".into(),
                        url,
                        outcome: "200 OK".into(),
                        detail: format!("prezzo {clean_price} del {on}"),
                    });
                    Some(BtpMarketPrice {
                        clean_price,
                        on,
                        estimated: false,
                        source: "Borsa Italiana (MOT), API grafici".into(),
                    })
                }
                None => {
                    calls.push(BtpSourceCall {
                        provider: "Borsa Italiana".into(),
                        url,
                        outcome: "dato assente".into(),
                        detail: "risposta JSON senza ultimo prezzo".into(),
                    });
                    None
                }
            },
            Err(error) => {
                calls.push(BtpSourceCall {
                    provider: "Borsa Italiana".into(),
                    url,
                    outcome: "errore".into(),
                    detail: error,
                });
                None
            }
        }
    }
}

impl BtpProvider {
    fn get_with_token(&self, url: &str, token: &str) -> Result<String, String> {
        let response = crate::net::get(url)
            .map_err(|error| error.to_string())?
            .set("User-Agent", &self.user_agent)
            .set("Authorization", &format!("Bearer {token}"))
            .timeout(self.timeout)
            .call()
            .map_err(|error| error.to_string())?;
        if response.status() != 200 {
            return Err(format!("HTTP {}", response.status()));
        }
        let mut bytes = Vec::new();
        response
            .into_reader()
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// Yahoo Finance non pubblica i singoli BTP con l'ISIN nel simbolo. La
/// ricerca viene comunque tentata: se Yahoo espone il titolo usiamo il suo
/// ultimo prezzo, altrimenti il chiamante passa a Borsa Italiana. Il risultato
/// resta nei `BtpSourceCall`, quindi la UI può dire esattamente cosa è successo.
struct YahooSession<'a> {
    provider: &'a BtpProvider,
    disabled_reason: Option<String>,
    cookie: Option<String>,
    crumb: Option<String>,
}

impl<'a> YahooSession<'a> {
    fn new(provider: &'a BtpProvider) -> Self {
        Self {
            provider,
            disabled_reason: None,
            cookie: None,
            crumb: None,
        }
    }

    /// Legge la curva di rendimento dagli ETF BTP esposti da Yahoo. Non è un
    /// singolo BTP: Yahoo non indicizza il MOT, quindi il dato è dichiarato
    /// come curva di riferimento e non come YTM del titolo scelto.
    fn market_yields(&mut self, calls: &mut Vec<BtpSourceCall>) -> Vec<YahooBondYield> {
        let Some((cookie, crumb)) = self.credentials(calls) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (symbol, name, anchor_years) in YAHOO_BOND_ETFS {
            let encoded = crumb
                .replace('+', "%2B")
                .replace('/', "%2F")
                .replace('=', "%3D");
            let summary_url = format!(
                "{}/{}?modules=summaryDetail&crumb={}",
                self.provider.yahoo_quote_summary_url, symbol, encoded
            );
            let yield_rate = match self.provider.get_with_cookie(&summary_url, &cookie) {
                Ok(body) => match parse_yahoo_summary_yield(&body) {
                    Some(value) => {
                        calls.push(BtpSourceCall {
                            provider: "Yahoo Finance".into(),
                            url: summary_url,
                            outcome: "200 OK".into(),
                            detail: format!("rendimento ETF {}", percent_plain(value)),
                        });
                        value
                    }
                    _ => {
                        calls.push(BtpSourceCall {
                            provider: "Yahoo Finance".into(),
                            url: summary_url,
                            outcome: "dato assente".into(),
                            detail: format!("Yahoo non espone un rendimento valido per {symbol}"),
                        });
                        continue;
                    }
                },
                Err(error) => {
                    calls.push(BtpSourceCall {
                        provider: "Yahoo Finance".into(),
                        url: summary_url,
                        outcome: "errore".into(),
                        detail: error,
                    });
                    continue;
                }
            };
            let chart_url = format!(
                "{}/{}?range=5d&interval=1d&includePrePost=false",
                self.provider.yahoo_chart_url, symbol
            );
            let (price, on) = match self.provider.get_with_cookie(&chart_url, &cookie) {
                Ok(body) => match parse_yahoo_last_price(&body) {
                    Some(price) => {
                        calls.push(BtpSourceCall {
                            provider: "Yahoo Finance".into(),
                            url: chart_url,
                            outcome: "200 OK".into(),
                            detail: format!("ultimo prezzo ETF {}", price.0),
                        });
                        price
                    }
                    None => {
                        calls.push(BtpSourceCall {
                            provider: "Yahoo Finance".into(),
                            url: chart_url,
                            outcome: "dato assente".into(),
                            detail: format!("Yahoo non ha restituito il prezzo di {symbol}"),
                        });
                        continue;
                    }
                },
                Err(error) => {
                    calls.push(BtpSourceCall {
                        provider: "Yahoo Finance".into(),
                        url: chart_url,
                        outcome: "errore".into(),
                        detail: error,
                    });
                    continue;
                }
            };
            out.push(YahooBondYield {
                symbol: (*symbol).to_string(),
                name: (*name).to_string(),
                yield_rate,
                price,
                on,
                anchor_years: *anchor_years,
            });
        }
        out
    }

    fn credentials(&mut self, calls: &mut Vec<BtpSourceCall>) -> Option<(String, String)> {
        if let (Some(cookie), Some(crumb)) = (&self.cookie, &self.crumb) {
            return Some((cookie.clone(), crumb.clone()));
        }
        let cookie = match self.provider.get_cookie(&self.provider.yahoo_cookie_url) {
            Ok(cookie) => {
                calls.push(BtpSourceCall {
                    provider: "Yahoo Finance".into(),
                    url: self.provider.yahoo_cookie_url.clone(),
                    outcome: "200 OK".into(),
                    detail: "cookie anonimo per il crumb".into(),
                });
                cookie
            }
            Err(error) => {
                calls.push(BtpSourceCall {
                    provider: "Yahoo Finance".into(),
                    url: self.provider.yahoo_cookie_url.clone(),
                    outcome: "errore".into(),
                    detail: error,
                });
                return None;
            }
        };
        let crumb = match self
            .provider
            .get_with_cookie(&self.provider.yahoo_crumb_url.clone(), &cookie)
        {
            Ok(crumb) => crumb.trim().to_string(),
            Err(error) => {
                calls.push(BtpSourceCall {
                    provider: "Yahoo Finance".into(),
                    url: self.provider.yahoo_crumb_url.clone(),
                    outcome: "errore".into(),
                    detail: error,
                });
                return None;
            }
        };
        if crumb.is_empty() || crumb.len() > 80 {
            calls.push(BtpSourceCall {
                provider: "Yahoo Finance".into(),
                url: self.provider.yahoo_crumb_url.clone(),
                outcome: "dato assente".into(),
                detail: "crumb vuoto o non valido".into(),
            });
            return None;
        }
        self.cookie = Some(cookie.clone());
        self.crumb = Some(crumb.clone());
        Some((cookie, crumb))
    }

    fn price(&mut self, isin: &str, calls: &mut Vec<BtpSourceCall>) -> Option<BtpMarketPrice> {
        if self.disabled_reason.is_some() {
            return None;
        }
        let search_url = format!(
            "{}?q={}&quotesCount=5&newsCount=0",
            self.provider.yahoo_search_url, isin
        );
        let body = match self.provider.get(&search_url) {
            Ok(body) => body,
            Err(error) => {
                calls.push(BtpSourceCall {
                    provider: "Yahoo Finance".into(),
                    url: search_url,
                    outcome: "errore".into(),
                    detail: error.clone(),
                });
                self.disabled_reason = Some(format!("ricerca non disponibile ({error})"));
                return None;
            }
        };
        let Some(symbol) = parse_yahoo_symbol(&body) else {
            calls.push(BtpSourceCall {
                provider: "Yahoo Finance".into(),
                url: search_url,
                outcome: "dato assente".into(),
                detail: format!("Yahoo non espone un simbolo per l'ISIN {isin}"),
            });
            self.disabled_reason = Some(format!("Yahoo non espone i BTP (ISIN {isin})"));
            return None;
        };
        let chart_url = format!(
            "{}/{}?range=5d&interval=1d&includePrePost=false",
            self.provider.yahoo_chart_url, symbol
        );
        match self.provider.get(&chart_url) {
            Ok(body) => match parse_yahoo_last_price(&body) {
                Some((clean_price, on)) => {
                    calls.push(BtpSourceCall {
                        provider: "Yahoo Finance".into(),
                        url: chart_url,
                        outcome: "200 OK".into(),
                        detail: format!("simbolo {symbol}, prezzo {clean_price} del {on}"),
                    });
                    Some(BtpMarketPrice {
                        clean_price,
                        on,
                        estimated: false,
                        source: format!("Yahoo Finance ({symbol})"),
                    })
                }
                None => {
                    calls.push(BtpSourceCall {
                        provider: "Yahoo Finance".into(),
                        url: chart_url,
                        outcome: "dato assente".into(),
                        detail: "risposta chart senza regularMarketPrice".into(),
                    });
                    None
                }
            },
            Err(error) => {
                calls.push(BtpSourceCall {
                    provider: "Yahoo Finance".into(),
                    url: chart_url,
                    outcome: "errore".into(),
                    detail: error,
                });
                None
            }
        }
    }
}

fn parse_yahoo_symbol(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    let symbol = value.pointer("/quotes/0/symbol")?.as_str()?.trim();
    (!symbol.is_empty()).then(|| symbol.to_string())
}

fn percent_plain(value: Decimal) -> String {
    format!(
        "{:.2}%",
        (value * Decimal::from(100)).to_f64().unwrap_or_default()
    )
}

/// Legge `summaryDetail.yield.raw` dall'endpoint quoteSummary Yahoo.
fn parse_yahoo_summary_yield(body: &str) -> Option<Decimal> {
    let value: Value = serde_json::from_str(body).ok()?;
    let raw = value.pointer("/quoteSummary/result/0/summaryDetail/yield/raw")?;
    let yield_rate = raw
        .as_f64()
        .and_then(Decimal::from_f64_retain)
        .or_else(|| {
            raw.as_str()
                .and_then(|text| text.trim_end_matches('%').parse::<f64>().ok())
                .and_then(Decimal::from_f64_retain)
        })?;
    // Yahoo esprime i rendimenti in frazione (0,0253 = 2,53%).
    (yield_rate > Decimal::from(-1)).then_some(yield_rate)
}

/// Interpola la curva ETF BTP Yahoo per gli anni a scadenza del titolo.
/// Fuori dagli estremi usa l'ancora più vicina: nessun valore viene estrapolato
/// oltre i dati realmente letti.
fn yahoo_yield_for(
    years_to_maturity: Decimal,
    yields: &[YahooBondYield],
) -> Option<(Decimal, String)> {
    let mut points: Vec<_> = yields
        .iter()
        .map(|item| {
            (
                Decimal::from(item.anchor_years),
                item.yield_rate,
                item.symbol.clone(),
            )
        })
        .collect();
    points.sort_by_key(|left| left.0);
    if points.is_empty() {
        return None;
    }
    if years_to_maturity <= points[0].0 {
        return Some((points[0].1, points[0].2.clone()));
    }
    let last = points.last()?;
    if years_to_maturity >= last.0 {
        return Some((last.1, last.2.clone()));
    }
    for pair in points.windows(2) {
        let (from_years, from_yield, from_symbol) = &pair[0];
        let (to_years, to_yield, _) = &pair[1];
        if years_to_maturity >= *from_years && years_to_maturity <= *to_years {
            let span = *to_years - *from_years;
            let weight = if span > Decimal::ZERO {
                (years_to_maturity - *from_years) / span
            } else {
                Decimal::ZERO
            };
            // La UI dichiara la curva, non un singolo titolo interpolato come
            // se fosse quotato da Yahoo.
            let label = if weight == Decimal::ZERO {
                from_symbol.clone()
            } else if weight == Decimal::ONE {
                pair[1].2.clone()
            } else {
                format!("Curva Yahoo {}–{}", from_symbol, pair[1].2)
            };
            return Some((*from_yield + (*to_yield - *from_yield) * weight, label));
        }
    }
    None
}

fn parse_yahoo_last_price(body: &str) -> Option<(Decimal, NaiveDate)> {
    let value: Value = serde_json::from_str(body).ok()?;
    let price = value
        .pointer("/chart/result/0/meta/regularMarketPrice")
        .and_then(crate::json_decimal)?;
    if price <= Decimal::ZERO {
        return None;
    }
    let timestamp = value
        .pointer("/chart/result/0/meta/regularMarketTime")
        .and_then(Value::as_i64)
        .and_then(|seconds| DateTime::<Utc>::from_timestamp(seconds, 0))
        .map(|date| date.date_naive());
    Some((price, timestamp.unwrap_or_else(|| Utc::now().date_naive())))
}

fn make_rung(
    metadata: &BtpMetadata,
    price: &BtpMarketPrice,
    target_year: i32,
    expense: Decimal,
    settlement: NaiveDate,
) -> Result<BtpLadderRung, MarketError> {
    let position = BondPosition {
        name: format!("{} {}", metadata.kind, metadata.isin),
        isin: Some(metadata.isin.clone()),
        nominal: Decimal::from(100),
        purchase_price_per_100: price.clean_price,
        coupon_rate: metadata.coupon_rate,
        frequency: 2,
        ytm: metadata.coupon_rate,
        maturity: metadata.maturity,
    };
    let accrued_per_100 = accrued_interest(&position, settlement)?;
    let dirty_price = price.clean_price + accrued_per_100;
    let ytm = yield_to_maturity(
        price.clean_price,
        metadata.coupon_rate,
        2,
        metadata.maturity,
        settlement,
    )?;
    let mut priced = position.clone();
    priced.ytm = ytm;
    let coupon_income_per_100 = coupon_income(&priced, settlement)?;
    let modified = bond_modified_duration(&priced, settlement)?;
    let total_per_100 = Decimal::from(100) + coupon_income_per_100;
    if total_per_100 <= Decimal::ZERO {
        return Err(MarketError::Invalid(format!(
            "flussi non positivi per {}",
            metadata.isin
        )));
    }
    let desired_nominal = round_up_lot(expense / total_per_100 * Decimal::from(100));
    let gap = months_between(
        NaiveDate::from_ymd_opt(target_year, 7, 1).unwrap_or(metadata.maturity),
        metadata.maturity,
    );
    let years_to_maturity =
        Decimal::from((metadata.maturity - settlement).num_days()) / Decimal::from(365);
    Ok(BtpLadderRung {
        target_year,
        expense,
        isin: metadata.isin.clone(),
        kind: metadata.kind.clone(),
        coupon_rate: metadata.coupon_rate,
        maturity: metadata.maturity,
        clean_price: price.clean_price,
        accrued_per_100,
        dirty_price,
        yield_to_maturity: ytm,
        quantity: to_u32(desired_nominal / Decimal::from(1000)),
        nominal: desired_nominal,
        invested: desired_nominal * dirty_price / Decimal::from(100),
        coupon_income: coupon_income(&with_nominal(&priced, desired_nominal), settlement)?,
        maturity_value: desired_nominal,
        coverage: Decimal::ZERO,
        uncovered: Decimal::ZERO,
        maturity_gap_months: gap,
        modified_duration: modified,
        price_on: price.on,
        price_estimated: price.estimated,
        price_source: price.source.clone(),
        market_yield: None,
        market_yield_symbol: None,
        expected_interest: Decimal::ZERO,
        years_to_maturity: years_to_maturity.max(Decimal::ZERO),
    })
}

fn scale_plan(
    params: &BtpLadderParams,
    mef_as_of: String,
    mut rungs: Vec<BtpLadderRung>,
    source_calls: Vec<BtpSourceCall>,
    mut warnings: Vec<String>,
) -> Result<BtpLadderPlan, MarketError> {
    let desired_total: Decimal = rungs.iter().map(|rung| rung.invested).sum();
    let bond_budget_target = params.available_capital * (Decimal::ONE - params.equity_share);
    let scale = if desired_total > Decimal::ZERO {
        (bond_budget_target / desired_total).min(Decimal::ONE)
    } else {
        Decimal::ZERO
    };
    let desired_nominals: Vec<Decimal> = rungs.iter().map(|rung| rung.nominal).collect();
    for rung in &mut rungs {
        let nominal = if rung.nominal > Decimal::ZERO {
            if scale >= Decimal::ONE {
                rung.nominal
            } else {
                floor_lot(rung.nominal * scale)
            }
        } else {
            Decimal::ZERO
        };
        apply_nominal(rung, nominal, params.settlement)?;
    }

    // Il floor a lotti interi può azzerare tutti gli scalini quando il budget
    // è piccolo rispetto all'orizzonte. In quel caso compriamo almeno un lotto
    // per gli anni più vicini, finché il budget lo consente: meglio una scala
    // corta e vera che una tabella di zeri.
    let mut allocated: Decimal = rungs.iter().map(|rung| rung.invested).sum();
    if allocated < bond_budget_target {
        for (rung, desired) in rungs.iter_mut().zip(desired_nominals) {
            if rung.nominal > Decimal::ZERO || desired <= Decimal::ZERO {
                continue;
            }
            let lot = Decimal::from(1000).min(desired);
            let cost = lot * rung.dirty_price / Decimal::from(100);
            if cost > Decimal::ZERO && cost <= bond_budget_target - allocated {
                apply_nominal(rung, lot, params.settlement)?;
                allocated += cost;
            }
        }
    }
    if allocated <= Decimal::ZERO {
        return Err(MarketError::Invalid(
            "il budget obbligazionario non basta per acquistare almeno un lotto da 1.000 €: aumenta il capitale, riduci la quota azionaria o accorcia l'orizzonte".into(),
        ));
    }

    let total_expenses: Decimal = rungs.iter().map(|rung| rung.expense).sum();
    let covered_expenses: Decimal = rungs
        .iter()
        .map(|rung| (rung.expense - rung.uncovered).max(Decimal::ZERO))
        .sum();
    let uncovered_expenses = (total_expenses - covered_expenses).max(Decimal::ZERO);
    let total_invested: Decimal = rungs.iter().map(|rung| rung.invested).sum();
    let total_coupon_income: Decimal = rungs.iter().map(|rung| rung.coupon_income).sum();
    let total_maturity_value: Decimal = rungs.iter().map(|rung| rung.maturity_value).sum();
    let total_expected_interest: Decimal = rungs.iter().map(|rung| rung.expected_interest).sum();
    let equity_budget = (params.available_capital - total_invested).max(Decimal::ZERO);
    let coverage = if total_expenses > Decimal::ZERO {
        covered_expenses / total_expenses
    } else {
        Decimal::ZERO
    };
    let weighted_yield = if total_invested > Decimal::ZERO {
        rungs
            .iter()
            .map(|rung| rung.yield_to_maturity * rung.invested)
            .sum::<Decimal>()
            / total_invested
    } else {
        Decimal::ZERO
    };
    // Duration media di portafoglio: è il criterio di Ongaro, non la duration
    // di un singolo titolo né la scadenza più lunga.
    let weighted_modified_duration = if total_invested > Decimal::ZERO {
        rungs
            .iter()
            .map(|rung| rung.modified_duration * rung.invested)
            .sum::<Decimal>()
            / total_invested
    } else {
        Decimal::ZERO
    };
    let equity_share_actual = if params.available_capital > Decimal::ZERO {
        equity_budget / params.available_capital
    } else {
        Decimal::ZERO
    };

    if scale < Decimal::ONE {
        warnings.push(format!(
            "Il budget obbligazionario copre {:.1}% del costo della scala: gli scalini sono ridotti proporzionalmente e il residuo non coperto è mostrato anno per anno.",
            (scale * Decimal::from(100)).to_f64().unwrap_or_default()
        ));
    } else {
        warnings.push(
            "La scala costa meno del budget obbligazionario scelto: la differenza resta in azioni o liquidità."
                .into(),
        );
    }
    if rungs.iter().any(|rung| rung.price_estimated) {
        warnings.push(
            "Alcuni prezzi non sono arrivati da Borsa Italiana: sono stime a 100, marcate come tali; ISIN, cedola e scadenza restano quelli del MEF."
                .into(),
        );
    }
    warnings.push(
        "Rendimenti calcolati dal prezzo di mercato con cedole semestrali e ACT/ACT; non sono raccomandazioni e non includono tasse, commissioni o rateo di acquisto oltre a quello mostrato."
            .into(),
    );
    if rungs.iter().any(|rung| rung.maturity_gap_months.abs() > 6) {
        warnings.push(
            "Per alcuni anni non esisteva un BTP con scadenza entro sei mesi dalla metà dell'anno: la colonna «distanza» mostra lo scostamento."
                .into(),
        );
    }
    warnings.push(format!(
        "Metodo Ongaro: scala corta di obbligazioni governative a tasso fisso portate a scadenza, duration media {:.2} anni (riferimento ~3). Nessun ETF obbligazionario: ogni scalino ha una data certa di rimborso.",
        weighted_modified_duration.to_f64().unwrap_or_default()
    ));
    warnings.push(
        "Diversificazione emittente: questa scala usa solo BTP italiani. Ongaro suggerisce più emittenti governativi euro (Italia, Francia, Germania, Spagna): il rischio di credito resta concentrato sull'Italia finché non vengono aggiunti titoli esteri."
            .into(),
    );
    if weighted_modified_duration > ONGARO_DURATION_TARGET + Decimal::from(1) {
        warnings.push(format!(
            "Duration media {:.2} anni, sopra il riferimento di ~3 anni: accorcia l'orizzonte o scegli scadenze più vicine per ridurre la sensibilità ai tassi.",
            weighted_modified_duration.to_f64().unwrap_or_default()
        ));
    }

    Ok(BtpLadderPlan {
        settlement: params.settlement,
        mef_as_of,
        annual_expenses: params.annual_expenses,
        inflation: params.inflation,
        years: params.years,
        available_capital: params.available_capital,
        equity_share_requested: params.equity_share,
        bond_budget_target,
        bond_budget: total_invested,
        equity_budget,
        required_capital: desired_total,
        total_expenses,
        covered_expenses,
        uncovered_expenses,
        coverage,
        total_coupon_income,
        total_maturity_value,
        total_invested,
        weighted_yield,
        weighted_modified_duration,
        equity_share_actual,
        full_coverage: coverage >= Decimal::ONE,
        total_expected_interest,
        yahoo_yields: Vec::new(),
        market_yield_source: "YTM dei titoli MEF/Borsa".into(),
        market_yield_as_of: None,
        interest_convention:
            "Interessi effettivi dalle cedole e dal rimborso del titolo (ACT/ACT).".into(),
        rungs,
        source_calls,
        warnings,
    })
}

fn apply_nominal(
    rung: &mut BtpLadderRung,
    nominal: Decimal,
    settlement: NaiveDate,
) -> Result<(), MarketError> {
    let position = BondPosition {
        name: format!("{} {}", rung.kind, rung.isin),
        isin: Some(rung.isin.clone()),
        nominal,
        purchase_price_per_100: rung.clean_price,
        coupon_rate: rung.coupon_rate,
        frequency: 2,
        ytm: rung.yield_to_maturity,
        maturity: rung.maturity,
    };
    let coupons = if nominal > Decimal::ZERO {
        coupon_income(&position, settlement)?
    } else {
        Decimal::ZERO
    };
    rung.quantity = to_u32(nominal / Decimal::from(1000));
    rung.nominal = nominal;
    rung.invested = if nominal > Decimal::ZERO {
        nominal * rung.dirty_price / Decimal::from(100)
    } else {
        Decimal::ZERO
    };
    rung.coupon_income = coupons;
    rung.maturity_value = nominal;
    rung.expected_interest = if let Some(market_yield) = rung.market_yield {
        nominal * market_yield * rung.years_to_maturity
    } else {
        coupons
    };
    let cash = nominal + rung.expected_interest;
    rung.coverage = if rung.expense > Decimal::ZERO {
        (cash / rung.expense).max(Decimal::ZERO)
    } else {
        Decimal::ZERO
    };
    rung.uncovered = (rung.expense - cash).max(Decimal::ZERO);
    Ok(())
}

fn with_nominal(position: &BondPosition, nominal: Decimal) -> BondPosition {
    BondPosition {
        nominal,
        ..position.clone()
    }
}

fn coupon_income(position: &BondPosition, settlement: NaiveDate) -> Result<Decimal, MarketError> {
    let flows = bond_cash_flows(position, settlement)?;
    Ok(flows.iter().map(|flow| flow.amount).sum::<Decimal>() - position.nominal)
}

fn round_up_lot(value: Decimal) -> Decimal {
    let lot = Decimal::from(1000);
    (value / lot).ceil() * lot
}

fn floor_lot(value: Decimal) -> Decimal {
    let lot = Decimal::from(1000);
    (value / lot).floor() * lot
}

fn to_u32(value: Decimal) -> u32 {
    value.to_u32().unwrap_or(0)
}

fn candidates_for(
    metadata: &[BtpMetadata],
    settlement: NaiveDate,
    target_year: i32,
    used: &BTreeSet<String>,
) -> Vec<BtpMetadata> {
    let target = NaiveDate::from_ymd_opt(target_year, 7, 1).unwrap_or(settlement);
    let mut candidates: Vec<_> = metadata
        .iter()
        .filter(|bond| bond.maturity > settlement && !used.contains(&bond.isin))
        .cloned()
        .collect();
    candidates
        .retain(|bond| months_between(target, bond.maturity).abs() <= MAX_MATURITY_GAP_MONTHS);
    candidates.sort_by_key(|bond| {
        (
            (bond.maturity - target).num_days().abs(),
            -(bond.outstanding.to_i64().unwrap_or(0)),
        )
    });
    candidates
}

fn months_between(from: NaiveDate, to: NaiveDate) -> i64 {
    let months = (to.year() - from.year()) as i64 * 12 + (to.month() as i64 - from.month() as i64);
    if to.day() < from.day() {
        months - 1
    } else {
        months
    }
}

fn decimal_pow(base: Decimal, exponent: u32) -> Decimal {
    let mut result = Decimal::ONE;
    for _ in 0..exponent {
        result *= base;
    }
    result
}

fn extract_token(html: &str) -> Option<String> {
    let start = html.find("token=\"")? + "token=\"".len();
    let rest = &html[start..];
    let end = rest.find('"')?;
    let token = &rest[..end];
    (token.len() > 40).then(|| token.to_string())
}

/// Estrae l'ultimo prezzo dall'API JSON Borsa Italiana.
pub fn parse_borsa_history(body: &str) -> Option<(Decimal, NaiveDate)> {
    let value: Value = serde_json::from_str(body).ok()?;
    let points = value.get("history")?.get("historyDt")?.as_array()?;
    let last = points.last()?;
    let price = last
        .get("lastPx")
        .and_then(Value::as_f64)
        .or_else(|| last.get("closePx").and_then(Value::as_f64))
        .or_else(|| last.get("setPx").and_then(Value::as_f64))?;
    if !price.is_finite() || price <= 0.0 {
        return None;
    }
    let date = last
        .get("dt")
        .and_then(Value::as_str)
        .and_then(|text| NaiveDate::parse_from_str(text, "%Y%m%d").ok())?;
    Decimal::from_f64_retain(price).map(|price| (price.round_dp(6), date))
}

/// Legge solo i BTP a tasso fisso: esclude BTP Italia, BTP€i, Valore,
/// Futura, Green e titoli indicizzati.
pub fn parse_mef_csv(body: &str) -> Vec<BtpMetadata> {
    let mut bonds = Vec::new();
    for line in body.lines() {
        let fields: Vec<&str> = line.split(';').collect();
        if fields.len() < 8 {
            continue;
        }
        let isin = fields[0].trim();
        if isin.len() != 12 || !isin.starts_with("IT") {
            continue;
        }
        let kind = fields[1].trim();
        if !plain_fixed_btp(kind) {
            continue;
        }
        let Some(maturity) = parse_date_dmy(fields[3].trim()) else {
            continue;
        };
        let Some(coupon_percent) = parse_decimal_it(fields[4].trim()) else {
            continue;
        };
        let coupon_rate = coupon_percent / Decimal::from(100);
        if coupon_rate <= Decimal::ZERO {
            continue;
        }
        let outstanding = parse_decimal_it(fields[6].trim()).unwrap_or_default();
        bonds.push(BtpMetadata {
            isin: isin.to_string(),
            kind: kind.to_string(),
            coupon_rate,
            maturity,
            outstanding,
        });
    }
    bonds
}

fn plain_fixed_btp(kind: &str) -> bool {
    let upper = kind.to_ascii_uppercase();
    (upper == "BTP" || upper.starts_with("BTP "))
        && !upper.contains("ITALIA")
        && !upper.contains("VALORE")
        && !upper.contains("FUTURA")
        && !upper.contains("GREEN")
        && !upper.contains("CCT")
}

fn parse_date_dmy(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text, "%d/%m/%Y").ok()
}

fn parse_decimal_it(text: &str) -> Option<Decimal> {
    let cleaned = text
        .trim()
        .trim_matches('"')
        .replace('.', "")
        .replace(',', ".");
    Decimal::from_str_exact(&cleaned).ok()
}

fn month_name_it(month: u32) -> &'static str {
    match month {
        1 => "gennaio",
        2 => "febbraio",
        3 => "marzo",
        4 => "aprile",
        5 => "maggio",
        6 => "giugno",
        7 => "luglio",
        8 => "agosto",
        9 => "settembre",
        10 => "ottobre",
        11 => "novembre",
        12 => "dicembre",
        _ => "",
    }
}

fn mef_candidates(settlement: NaiveDate, base: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for back in 1..=4 {
        let month = settlement
            .checked_sub_months(Months::new(back))
            .unwrap_or(settlement);
        let last = NaiveDate::from_ymd_opt(month.year(), month.month(), 1)
            .and_then(|first| first.checked_add_months(Months::new(1)))
            .and_then(|next| next.pred_opt())
            .unwrap_or(month);
        let label = format!("{:02}/{:02}/{}", last.day(), last.month(), last.year());
        let url = format!(
            "{}/Scadenze-suddivise-per-anno-aggiornamento-al-{:02}-{}-{}.csv",
            base.trim_end_matches('/'),
            last.day(),
            month_name_it(last.month()),
            last.year()
        );
        out.push((url, label));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn metadata() -> Vec<BtpMetadata> {
        vec![
            BtpMetadata {
                isin: "IT0001174611".into(),
                kind: "BTP 10".into(),
                coupon_rate: Decimal::from_str("0.065").unwrap(),
                maturity: date(2027, 11, 1),
                outstanding: Decimal::from(1_000_000),
            },
            BtpMetadata {
                isin: "IT0001278511".into(),
                kind: "BTP 10".into(),
                coupon_rate: Decimal::from_str("0.0525").unwrap(),
                maturity: date(2029, 11, 1),
                outstanding: Decimal::from(1_000_000),
            },
        ]
    }

    #[test]
    fn parses_mef_csv_and_excludes_indexed_products() {
        let body = "Codice ISIN;Tipo titolo;Emissione;Scadenza;Cedola/Spread;Valuta;Circolante Euro (rivalutato);Circolante Euro (nominale)\nIT0001174611;BTP 10;01/11/1997;01/11/2027;6,50;EUR;1.000,00;1.000,00\nIT0005497000;BTP Italia;28/06/2022;28/06/2030;0,80;EUR;1.000,00;1.000,00\nIT0005494239;BTP 10;01/12/2022;01/12/2032;1,25;EUR;1.000,00;1.000,00";
        let bonds = parse_mef_csv(body);
        assert_eq!(bonds.len(), 2);
        assert_eq!(bonds[0].isin, "IT0001174611");
        assert_eq!(bonds[0].coupon_rate, Decimal::from_str("0.065").unwrap());
    }

    #[test]
    fn parses_borsa_last_price_and_date() {
        let body = r#"{"transco":{"code":"IT0001174611"},"history":{"historyDt":[{"dt":"20261203","closePx":102.9},{"dt":"20261204","lastPx":102.947}]}}"#;
        let (price, on) = parse_borsa_history(body).unwrap();
        assert_eq!(price, Decimal::from_str("102.947").unwrap());
        assert_eq!(on, date(2026, 12, 4));
    }

    #[test]
    fn estimated_prices_are_visible_and_do_not_hide_the_bond() {
        let params = BtpLadderParams {
            settlement: date(2026, 12, 5),
            annual_expenses: Decimal::from(24_000),
            years: 1,
            available_capital: Decimal::from(500_000),
            inflation: Decimal::from_str("0.02").unwrap(),
            equity_share: Decimal::from_str("0.50").unwrap(),
        };
        let bond = metadata().remove(0);
        let price = BtpMarketPrice {
            clean_price: Decimal::from(100),
            on: date(2026, 12, 5),
            estimated: true,
            source: "Stima a 100".into(),
        };
        let rung = make_rung(
            &bond,
            &price,
            2027,
            Decimal::from(24_000),
            params.settlement,
        )
        .unwrap();
        let plan = scale_plan(
            &params,
            "31/10/2026".into(),
            vec![rung],
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        assert!(plan.rungs[0].price_estimated);
        assert!(plan
            .warnings
            .iter()
            .any(|warning| warning.contains("stime a 100")));
        assert_eq!(plan.rungs[0].isin, "IT0001174611");
    }

    #[test]
    fn mef_candidates_use_previous_month_last_day() {
        let candidates = mef_candidates(date(2026, 12, 5), MEF_CSV_BASE);
        assert!(candidates[0].0.contains("30-novembre-2026"));
        assert!(candidates[1].0.contains("31-ottobre-2026"));
    }

    #[test]
    fn ladder_uses_real_isin_and_computes_coverage() {
        let params = BtpLadderParams {
            settlement: date(2026, 12, 5),
            annual_expenses: Decimal::from(24_000),
            years: 2,
            available_capital: Decimal::from(500_000),
            inflation: Decimal::from_str("0.02").unwrap(),
            equity_share: Decimal::from_str("0.50").unwrap(),
        };
        let prices: BTreeMap<String, BtpMarketPrice> = metadata()
            .into_iter()
            .map(|bond| {
                (
                    bond.isin,
                    BtpMarketPrice {
                        clean_price: Decimal::from(100),
                        on: date(2026, 12, 4),
                        estimated: false,
                        source: "Borsa Italiana".into(),
                    },
                )
            })
            .collect();
        let mut rungs = Vec::new();
        for (offset, bond) in metadata().into_iter().enumerate() {
            let price = prices.get(&bond.isin).unwrap();
            rungs.push(
                make_rung(
                    &bond,
                    price,
                    2027 + offset as i32,
                    params.annual_expenses,
                    params.settlement,
                )
                .unwrap(),
            );
        }
        let plan = scale_plan(&params, "31/10/2026".into(), rungs, Vec::new(), Vec::new()).unwrap();
        assert_eq!(plan.rungs.len(), 2);
        assert_eq!(plan.rungs[0].isin, "IT0001174611");
        assert!(plan.rungs[0].quantity > 0);
        assert!(plan.total_coupon_income > Decimal::ZERO);
        assert!(plan.coverage > Decimal::ZERO);
        assert!(plan.weighted_modified_duration > Decimal::ZERO);
        assert!(plan.equity_share_actual > Decimal::ZERO);
        assert!(plan
            .warnings
            .iter()
            .any(|warning| warning.contains("Metodo Ongaro")));
    }

    #[test]
    fn candidates_reject_maturities_too_far_from_the_spending_year() {
        let mut far = metadata();
        far[0].maturity = date(2032, 11, 1);
        let candidates = candidates_for(&far, date(2026, 12, 5), 2027, &BTreeSet::new());
        assert!(candidates.is_empty());
    }

    #[test]
    fn yahoo_search_and_chart_are_parsed_without_floats() {
        let search = r#"{"quotes":[{"symbol":"BTP.MI","shortname":"BTP"}]}"#;
        assert_eq!(parse_yahoo_symbol(search).as_deref(), Some("BTP.MI"));
        assert!(parse_yahoo_symbol(r#"{"quotes":[]}"#).is_none());

        let chart = r#"{"chart":{"result":[{"meta":{"regularMarketPrice":98.47,"regularMarketTime":1796428800}}]}}"#;
        let (price, on) = parse_yahoo_last_price(chart).unwrap();
        assert_eq!(price, Decimal::from_str("98.47").unwrap());
        assert_eq!(on, date(2026, 12, 5));
        assert!(parse_yahoo_last_price(r#"{"chart":{"result":[]}}"#).is_none());
    }

    #[test]
    fn reads_yahoo_etf_yield_and_uses_it_for_expected_interest() {
        let summary = r#"{"quoteSummary":{"result":[{"summaryDetail":{"yield":{"raw":0.0253}}}]}}"#;
        assert_eq!(
            parse_yahoo_summary_yield(summary).map(|yield_rate| yield_rate.round_dp(4)),
            Some(Decimal::from_str("0.0253").unwrap())
        );
        let params = BtpLadderParams {
            settlement: date(2026, 12, 5),
            annual_expenses: Decimal::from(24_000),
            years: 1,
            available_capital: Decimal::from(500_000),
            inflation: Decimal::ZERO,
            equity_share: Decimal::from_str("0.50").unwrap(),
        };
        let bond = metadata().remove(0);
        let price = BtpMarketPrice {
            clean_price: Decimal::from(100),
            on: date(2026, 12, 4),
            estimated: false,
            source: "Borsa Italiana".into(),
        };
        let mut rung = make_rung(
            &bond,
            &price,
            2027,
            params.annual_expenses,
            params.settlement,
        )
        .unwrap();
        rung.market_yield = Some(Decimal::from_str("0.03").unwrap());
        rung.market_yield_symbol = Some("Yahoo test".into());
        let plan = scale_plan(
            &params,
            "31/10/2026".into(),
            vec![rung],
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        let expected = plan.rungs[0].nominal
            * Decimal::from_str("0.03").unwrap()
            * plan.rungs[0].years_to_maturity;
        assert_eq!(plan.rungs[0].expected_interest, expected);
        assert_eq!(plan.total_expected_interest, expected);
        assert_eq!(plan.total_expenses, params.annual_expenses);
        assert_eq!(
            plan.total_expenses,
            plan.rungs.iter().map(|rung| rung.expense).sum()
        );
    }

    #[test]
    fn zero_and_negative_yahoo_yields_are_not_filtered_out_silently() {
        let zero = YahooBondYield {
            symbol: "TEST0.MI".into(),
            name: "Zero".into(),
            yield_rate: Decimal::ZERO,
            price: Decimal::from(100),
            on: date(2026, 12, 4),
            anchor_years: 2,
        };
        let negative = YahooBondYield {
            yield_rate: Decimal::from_str("-0.01").unwrap(),
            symbol: "TESTN.MI".into(),
            ..zero.clone()
        };
        assert_eq!(
            yahoo_yield_for(Decimal::from(2), &[zero]),
            Some((Decimal::ZERO, "TEST0.MI".into()))
        );
        assert_eq!(
            yahoo_yield_for(Decimal::from(2), &[negative]),
            Some((Decimal::from_str("-0.01").unwrap(), "TESTN.MI".into()))
        );
    }

    #[test]
    fn a_small_budget_buys_at_least_one_lot_instead_of_zero_rows() {
        let params = BtpLadderParams {
            settlement: date(2026, 12, 5),
            annual_expenses: Decimal::from(4_826),
            years: 10,
            available_capital: Decimal::from(17_503),
            inflation: Decimal::ZERO,
            equity_share: Decimal::from_str("0.60").unwrap(),
        };
        let bond = metadata().remove(0);
        let price = BtpMarketPrice {
            clean_price: Decimal::from(100),
            on: date(2026, 12, 4),
            estimated: false,
            source: "Borsa Italiana".into(),
        };
        let rungs = (0..10)
            .map(|offset| {
                make_rung(
                    &bond,
                    &price,
                    2027 + offset,
                    params.annual_expenses,
                    params.settlement,
                )
                .unwrap()
            })
            .collect();
        let plan = scale_plan(&params, "31/10/2026".into(), rungs, Vec::new(), Vec::new()).unwrap();
        assert!(plan.total_invested > Decimal::ZERO);
        assert!(plan.rungs.iter().any(|rung| rung.quantity > 0));
        assert!(plan.total_invested <= Decimal::from(17_503) * Decimal::from_str("0.40").unwrap());
        assert_eq!(
            plan.total_expenses,
            params.annual_expenses * Decimal::from(10)
        );
    }
}
