//! Rete e provider (IMP-4): consenso, simboli che verrebbero richiesti, registro.
//!
//! Il modulo è puro: riceve i simboli che l'archivio renderebbe necessari, i
//! consensi salvati e le righe del registro delle chiamate. Non chiama niente e
//! non decide nulla sulla rete: mette in fila quello che la pagina deve dire.
//!
//! Decisioni:
//! - N1: la rete è spenta per scelta, non per assenza di codice. Ogni scopo ha
//!   un consenso separato e il default è «negato».
//! - N2: l'elenco dei simboli si costruisce dai dati locali (titoli con ticker,
//!   valute estere, indici, ISIN obbligazionari) e dice per ognuno perché
//!   servirebbe e se i dati locali lo coprono già.
//! - N3: le finestre di tempo si contano dall'ultima chiamata registrata, non
//!   da oggi: il registro è vecchio quanto i suoi dati e la pagina non finge.
//! - N4: le chiamate negate contano come tentativi: il registro dice anche
//!   quello che l'app ha rifiutato di fare.

use chrono::{DateTime, Duration, Utc};

/// Regola in chiaro mostrata in pagina.
pub const NETWORK_RULE: &str = "La rete è spenta e resta spenta: nessun test, nessuna build e nessuna pagina fa richieste. Le voci qui sotto sono i consensi per scopo, ognuno separato e spento di default. Senza consenso nessuna richiesta parte, e il tentativo resta nel registro così come sarebbe stato fatto.";

/// Testo della policy, citato in pagina.
pub const NETWORK_POLICY: &str = "I dati arrivano da serie incorporate nel programma (prezzi dimostrativi, tassi Eurostat/BCE) e da quello che inserisci tu. Quando un provider sarà collegato, l'app mostrerà prima provider, simboli e link della richiesta: il consenso vale per scopo, non per sempre.";

/// Scopi della rete, nell'ordine della pagina.
pub const NETWORK_PURPOSES: [(&str, &str); 4] = [
    ("quotes", "Quotazioni"),
    ("fx", "Cambi"),
    ("benchmark", "Indici"),
    ("ladder", "Obbligazioni"),
];

/// Numero massimo di righe di registro mostrate.
pub const NETWORK_PAGE_LIMIT: usize = 200;

/// Finestre di periodo offerte dalla pagina. `0` significa «tutto».
pub const NETWORK_WINDOWS: [u32; 3] = [30, 90, 0];

/// Consenso scelto per uno scopo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentInput {
    pub purpose: String,
    pub allowed: bool,
}

/// Simbolo che una richiesta dovrebbe chiedere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolInput {
    pub symbol: String,
    pub provider: String,
    pub purpose: String,
    pub reason: String,
    /// I dati locali coprono già il simbolo.
    pub covered: bool,
}

/// Una riga del registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallInput {
    /// RFC 3339 in UTC.
    pub at: String,
    pub provider: String,
    pub purpose: String,
    pub symbols: String,
    /// `ok`, `cached`, `denied`, `error`.
    pub outcome: String,
    pub detail: String,
    /// `live` o `demo`.
    pub origin: String,
}

/// Filtri scelti nella pagina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkQuery {
    /// Giorni indietro dall'ultima chiamata; `0` = tutto.
    pub days: u32,
    /// `all` oppure `ok`/`cached`/`denied`/`error`.
    pub outcome: String,
    pub search: String,
}

impl Default for NetworkQuery {
    fn default() -> Self {
        Self {
            days: 30,
            outcome: "all".into(),
            search: String::new(),
        }
    }
}

/// Riga di consenso pronta per la pagina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkConsent {
    pub purpose: String,
    pub label: String,
    pub allowed: bool,
    /// Cosa succederebbe concedendolo.
    pub effect: String,
}

/// Simbolo pronto per la tavola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSymbol {
    pub symbol: String,
    pub provider: String,
    pub purpose: String,
    pub purpose_label: String,
    pub reason: String,
    /// `coperto`, `richiedibile`, `bloccato`.
    pub state: String,
    pub state_label: String,
    pub covered: bool,
    pub blocked: bool,
}

/// Riga di registro pronta per la tavola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkCallRow {
    pub date: String,
    pub time: String,
    pub provider: String,
    pub purpose: String,
    pub purpose_label: String,
    pub symbols: String,
    pub outcome: String,
    pub outcome_label: String,
    pub detail: String,
    pub origin: String,
    pub origin_label: String,
}

/// Totali del periodo scelto.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NetworkTotals {
    pub calls: u32,
    pub ok: u32,
    pub cached: u32,
    pub denied: u32,
    pub errors: u32,
    pub days: u32,
    pub symbols: u32,
    pub available: u32,
    pub blocked: u32,
}

/// Esito completo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkReport {
    pub consents: Vec<NetworkConsent>,
    pub symbols: Vec<NetworkSymbol>,
    pub calls: Vec<NetworkCallRow>,
    pub totals: NetworkTotals,
    /// Nessuna chiamata nel registro.
    pub empty: bool,
    /// Righe presenti ma nessuna corrisponde ai filtri.
    pub filtered_empty: bool,
    /// L'elenco è tagliato al limite della pagina.
    pub truncated: bool,
    pub first_day: Option<String>,
    pub last_day: Option<String>,
    pub missing: Vec<String>,
    pub rule: String,
    pub policy: String,
}

fn purpose_label(purpose: &str) -> String {
    NETWORK_PURPOSES
        .iter()
        .find(|(key, _)| *key == purpose)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| purpose.to_string())
}

fn outcome_label(outcome: &str) -> &'static str {
    match outcome {
        "ok" => "Riuscita",
        "cached" => "Dalla cache",
        "denied" => "Negata",
        "error" => "Errore",
        _ => "Sconosciuta",
    }
}

fn origin_label(origin: &str) -> &'static str {
    match origin {
        "demo" => "Dimostrativa",
        _ => "Reale",
    }
}

fn effect(purpose: &str) -> String {
    match purpose {
        "quotes" => "Scaricherebbe i prezzi di chiusura dei titoli con ticker.".to_string(),
        "fx" => {
            "Scaricherebbe il cambio storico fra euro e le valute estere dell'archivio.".to_string()
        }
        "benchmark" => "Scaricherebbe la serie giornaliera degli indici di confronto.".to_string(),
        "ladder" => {
            "Scaricherebbe prezzi e rendimenti dei BTP da MEF e Borsa Italiana.".to_string()
        }
        other => format!("Scaricherebbe i dati dello scopo «{other}»."),
    }
}

/// Costruisce il rapporto. `calls` è già ordinato dal più recente.
pub fn network_report(
    symbols: &[SymbolInput],
    consents: &[ConsentInput],
    calls: &[CallInput],
    query: &NetworkQuery,
) -> NetworkReport {
    let allowed = |purpose: &str| -> bool {
        consents
            .iter()
            .find(|consent| consent.purpose == purpose)
            .map(|consent| consent.allowed)
            .unwrap_or(false)
    };

    // N1 + N2: i consensi nell'ordine della costante, anche quelli non salvati.
    let consent_rows: Vec<NetworkConsent> = NETWORK_PURPOSES
        .iter()
        .map(|(key, label)| NetworkConsent {
            purpose: (*key).to_string(),
            label: (*label).to_string(),
            allowed: allowed(key),
            effect: effect(key),
        })
        .collect();

    let mut symbol_rows: Vec<NetworkSymbol> = symbols
        .iter()
        .map(|symbol| {
            let blocked = !symbol.covered && !allowed(&symbol.purpose);
            let state = if symbol.covered {
                "coperto"
            } else if blocked {
                "bloccato"
            } else {
                "richiedibile"
            };
            let state_label = match state {
                "coperto" => "Già nei dati locali",
                "bloccato" => "Bloccato dal consenso",
                _ => "Richiedibile",
            };
            NetworkSymbol {
                symbol: symbol.symbol.clone(),
                provider: symbol.provider.clone(),
                purpose: symbol.purpose.clone(),
                purpose_label: purpose_label(&symbol.purpose),
                reason: symbol.reason.clone(),
                state: state.to_string(),
                state_label: state_label.to_string(),
                covered: symbol.covered,
                blocked,
            }
        })
        .collect();
    symbol_rows.sort_by(|left, right| {
        left.purpose
            .cmp(&right.purpose)
            .then_with(|| left.symbol.cmp(&right.symbol))
    });

    let mut parsed: Vec<(DateTime<Utc>, &CallInput)> = Vec::with_capacity(calls.len());
    let mut unreadable = 0_u32;
    for call in calls {
        match DateTime::parse_from_rfc3339(&call.at) {
            Ok(at) => parsed.push((at.with_timezone(&Utc), call)),
            Err(_) => unreadable += 1,
        }
    }

    let empty = parsed.is_empty();
    let latest = parsed.iter().map(|(at, _)| *at).max();
    let earliest = parsed.iter().map(|(at, _)| *at).min();
    // N3: la finestra parte dall'ultima chiamata registrata.
    let threshold = match (query.days, latest) {
        (0, _) | (_, None) => None,
        (days, Some(latest)) => Some(latest - Duration::days(i64::from(days))),
    };
    let needle = query.search.trim().to_lowercase();

    let filtered: Vec<&(DateTime<Utc>, &CallInput)> = parsed
        .iter()
        .filter(|(at, call)| {
            if let Some(threshold) = threshold {
                if *at < threshold {
                    return false;
                }
            }
            if query.outcome != "all" && call.outcome != query.outcome {
                return false;
            }
            if !needle.is_empty() {
                let haystack = format!(
                    "{} {} {} {} {}",
                    call.provider, call.purpose, call.symbols, call.detail, call.outcome
                )
                .to_lowercase();
                if !haystack.contains(&needle) {
                    return false;
                }
            }
            true
        })
        .collect();

    let mut totals = NetworkTotals {
        calls: filtered.len() as u32,
        symbols: symbol_rows.len() as u32,
        available: symbol_rows
            .iter()
            .filter(|symbol| symbol.state == "richiedibile")
            .count() as u32,
        blocked: symbol_rows.iter().filter(|symbol| symbol.blocked).count() as u32,
        ..NetworkTotals::default()
    };
    let mut days: Vec<String> = Vec::new();
    for (at, call) in &filtered {
        match call.outcome.as_str() {
            "ok" => totals.ok += 1,
            "cached" => totals.cached += 1,
            "denied" => totals.denied += 1,
            "error" => totals.errors += 1,
            _ => {}
        }
        let day = at.format("%d/%m/%Y").to_string();
        if !days.contains(&day) {
            days.push(day);
        }
    }
    totals.days = days.len() as u32;

    let truncated = filtered.len() > NETWORK_PAGE_LIMIT;
    let rows: Vec<NetworkCallRow> = filtered
        .iter()
        .take(NETWORK_PAGE_LIMIT)
        .map(|(at, call)| NetworkCallRow {
            date: at.format("%d/%m/%Y").to_string(),
            time: at.format("%H:%M").to_string(),
            provider: call.provider.clone(),
            purpose: call.purpose.clone(),
            purpose_label: purpose_label(&call.purpose),
            symbols: call.symbols.clone(),
            outcome: call.outcome.clone(),
            outcome_label: outcome_label(&call.outcome).to_string(),
            detail: call.detail.clone(),
            origin: call.origin.clone(),
            origin_label: origin_label(&call.origin).to_string(),
        })
        .collect();

    let mut missing = Vec::new();
    if unreadable > 0 {
        missing.push(format!(
            "{unreadable} righe con data illeggibile restano fuori dal registro."
        ));
    }
    if symbol_rows.is_empty() {
        missing.push(
            "Nessun simbolo da richiedere: l'archivio non ha titoli con ticker, indici di confronto né valute estere."
                .to_string(),
        );
    }
    if empty {
        missing.push(
            "Il registro è vuoto: nessuna chiamata è stata tentata, né concessa né negata."
                .to_string(),
        );
    } else if filtered.is_empty() {
        missing.push("Nessuna chiamata corrisponde ai filtri scelti.".to_string());
    }
    if totals.blocked > 0 {
        missing.push(format!(
            "{} simboli restano bloccati: il consenso dello scopo è spento.",
            totals.blocked
        ));
    }
    if !symbol_rows.is_empty() {
        missing.push(
            "L'elenco dice cosa servirebbe, non cosa è stato chiesto: nessuna richiesta parte da questa pagina."
                .to_string(),
        );
    }

    NetworkReport {
        consents: consent_rows,
        symbols: symbol_rows,
        calls: rows,
        totals,
        empty,
        filtered_empty: filtered.is_empty(),
        truncated,
        first_day: earliest.map(|at| at.format("%d/%m/%Y").to_string()),
        last_day: latest.map(|at| at.format("%d/%m/%Y").to_string()),
        missing,
        rule: NETWORK_RULE.to_string(),
        policy: NETWORK_POLICY.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symbol(symbol: &str, purpose: &str, covered: bool) -> SymbolInput {
        SymbolInput {
            symbol: symbol.into(),
            provider: "Yahoo Finance".into(),
            purpose: purpose.into(),
            reason: "Titolo in portafoglio.".into(),
            covered,
        }
    }

    fn call(at: &str, purpose: &str, outcome: &str) -> CallInput {
        CallInput {
            at: at.into(),
            provider: "Yahoo Finance".into(),
            purpose: purpose.into(),
            symbols: "WORLD".into(),
            outcome: outcome.into(),
            detail: "prova".into(),
            origin: "live".into(),
        }
    }

    /// Golden A: consensi spenti, simboli coperti e bloccati.
    #[test]
    fn golden_a_consensi_spenti_bloccano_i_simboli() {
        let report = network_report(
            &[
                symbol("WORLD", "quotes", true),
                symbol("USDEMO", "quotes", false),
                symbol("EURUSD=X", "fx", false),
            ],
            &[],
            &[],
            &NetworkQuery::default(),
        );
        assert_eq!(report.consents.len(), NETWORK_PURPOSES.len());
        assert!(!report.consents[0].allowed);
        assert_eq!(report.consents[1].label, "Cambi");
        assert_eq!(report.totals.symbols, 3);
        assert_eq!(report.totals.available, 0);
        assert_eq!(report.totals.blocked, 2);
        let world = report
            .symbols
            .iter()
            .find(|row| row.symbol == "WORLD")
            .expect("WORLD");
        assert_eq!(world.state, "coperto");
        assert_eq!(world.state_label, "Già nei dati locali");
        let usd = report
            .symbols
            .iter()
            .find(|row| row.symbol == "USDEMO")
            .expect("USDEMO");
        assert_eq!(usd.state, "bloccato");
        // Ordinati per scopo, poi simbolo: EURUSD=X (fx) prima di quotazioni.
        assert_eq!(report.symbols[0].symbol, "EURUSD=X");
        assert!(report.missing.iter().any(|line| line.contains("bloccati")));
    }

    /// Golden B: consenso concesso su uno scopo solo, simbolo richiedibile.
    #[test]
    fn golden_b_consenso_per_scopo() {
        let report = network_report(
            &[
                symbol("USDEMO", "quotes", false),
                symbol("EURUSD=X", "fx", false),
            ],
            &[
                ConsentInput {
                    purpose: "quotes".into(),
                    allowed: true,
                },
                ConsentInput {
                    purpose: "fx".into(),
                    allowed: false,
                },
            ],
            &[],
            &NetworkQuery::default(),
        );
        assert_eq!(report.totals.available, 1);
        assert_eq!(report.totals.blocked, 1);
        let usd = report
            .symbols
            .iter()
            .find(|row| row.symbol == "USDEMO")
            .expect("USDEMO");
        assert_eq!(usd.state, "richiedibile");
        assert_eq!(usd.state_label, "Richiedibile");
        assert!(!usd.blocked);
        assert!(report.consents[0].allowed);
        assert!(report.consents[0].effect.contains("prezzi di chiusura"));
    }

    /// Golden C: registro con una chiamata negata e una riuscita, filtro per esito.
    #[test]
    fn golden_c_registro_e_filtri() {
        let calls = vec![
            call("2026-12-10T09:00:00+00:00", "quotes", "ok"),
            call("2026-12-09T18:00:00+00:00", "fx", "denied"),
            call("2026-10-01T08:00:00+00:00", "benchmark", "cached"),
        ];
        let tutto = network_report(
            &[],
            &[],
            &calls,
            &NetworkQuery {
                days: 0,
                ..NetworkQuery::default()
            },
        );
        assert_eq!(tutto.totals.calls, 3);
        assert_eq!(tutto.totals.ok, 1);
        assert_eq!(tutto.totals.denied, 1);
        assert_eq!(tutto.totals.cached, 1);
        assert_eq!(tutto.totals.days, 3);
        assert_eq!(tutto.calls[0].date, "10/12/2026");
        assert_eq!(tutto.calls[0].time, "09:00");
        assert_eq!(tutto.calls[1].outcome_label, "Negata");
        assert_eq!(tutto.calls[1].origin_label, "Reale");
        assert_eq!(tutto.first_day.as_deref(), Some("01/10/2026"));
        assert_eq!(tutto.last_day.as_deref(), Some("10/12/2026"));

        // N3: la finestra di 30 giorni parte dal 10/12/2026: resta fuori solo
        // la chiamata del 1° ottobre.
        let recente = network_report(&[], &[], &calls, &NetworkQuery::default());
        assert_eq!(recente.totals.calls, 2);

        let negate = network_report(
            &[],
            &[],
            &calls,
            &NetworkQuery {
                days: 0,
                outcome: "denied".into(),
                ..NetworkQuery::default()
            },
        );
        assert_eq!(negate.totals.calls, 1);
        assert_eq!(negate.calls[0].purpose_label, "Cambi");
    }

    /// Golden D: registro vuoto e filtro senza risultati.
    #[test]
    fn golden_d_vuoto_e_senza_risultati() {
        let vuoto = network_report(&[], &[], &[], &NetworkQuery::default());
        assert!(vuoto.empty);
        assert!(vuoto.filtered_empty);
        assert_eq!(vuoto.totals.calls, 0);
        assert_eq!(vuoto.consents.len(), 4);
        assert!(vuoto.first_day.is_none());
        assert!(vuoto
            .missing
            .iter()
            .any(|line| line.contains("registro è vuoto")));
        assert!(vuoto
            .missing
            .iter()
            .any(|line| line.contains("Nessun simbolo")));

        let nessuno = network_report(
            &[],
            &[],
            &[call("2026-12-10T09:00:00+00:00", "quotes", "ok")],
            &NetworkQuery {
                days: 0,
                search: "inesistente".into(),
                ..NetworkQuery::default()
            },
        );
        assert!(!nessuno.empty);
        assert!(nessuno.filtered_empty);
        assert!(nessuno
            .missing
            .iter()
            .any(|line| line == "Nessuna chiamata corrisponde ai filtri scelti."));
    }
}
