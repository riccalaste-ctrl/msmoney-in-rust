//! Test di IMP-4 «Rete e provider»: consensi, simboli, registro.

use super::*;

fn date(day: u32, month: u32, year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("data")
}

fn demo_api() -> Api {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([71_u8; 32])).unwrap();
    crate::seed::seed_demo(&mut store).unwrap();
    Api::new(store, Currency::EUR)
}

fn empty_api() -> Api {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([72_u8; 32])).unwrap();
    Api::new(store, Currency::EUR)
}

fn report(api: &Api, days: u32) -> NetworkDto {
    api.network(&NetworkRequest {
        as_of: "30/11/2026".into(),
        days,
        outcome: "all".into(),
        search: String::new(),
    })
    .unwrap()
}

/// Golden 1: l'archivio dimostrativo ha una posizione in dollari e un registro;
/// tutti i consensi restano spenti.
#[test]
fn golden_consensi_spenti_simboli_e_registro() {
    let api = demo_api();
    let report = report(&api, 0);
    assert_eq!(report.base, "EUR");
    assert_eq!(report.consents.len(), 4);
    assert!(report.consents.iter().all(|consent| !consent.allowed));
    assert_eq!(report.consents[0].purpose, "quotes");
    assert!(report.consents[1].effect.contains("cambio"));

    // Simboli: il titolo in dollari, la coppia EUR/USD e l'obbligazione.
    let tickers: Vec<&str> = report
        .symbols
        .iter()
        .map(|symbol| symbol.symbol.as_str())
        .collect();
    assert!(tickers.contains(&"USDEMO"), "{tickers:?}");
    assert!(tickers.contains(&"EURUSD=X"), "{tickers:?}");
    assert!(tickers.contains(&"WORLD"), "{tickers:?}");
    let usd = report
        .symbols
        .iter()
        .find(|symbol| symbol.symbol == "USDEMO")
        .expect("USDEMO");
    // Il prezzo dimostrativo è mensile: a fine novembre è vecchio di più di
    // una settimana, quindi la pagina dice che servirebbe una richiesta.
    assert!(!usd.covered);
    assert_eq!(usd.state, "bloccato");
    assert_eq!(usd.state_label, "Bloccato dal consenso");
    assert!(report.totals.blocked > 0);

    // Registro: quattro righe dimostrative, che la pagina marca come tali.
    assert_eq!(report.totals.calls, 4);
    assert_eq!(report.totals.denied, 1);
    assert_eq!(report.totals.ok, 1);
    assert_eq!(report.totals.errors, 1);
    assert_eq!(report.totals.cached, 1);
    assert!(report
        .calls
        .iter()
        .all(|call| call.origin == "demo" && call.origin_label == "Dimostrativa"));
    assert_eq!(report.last_day.as_deref(), Some("28/11/2026"));
    assert!(report.policy.contains("consenso vale per scopo"));
    assert!(report.rule.contains("La rete è spenta"));
}

/// Golden 2: il consenso si dà per scopo e sblocca solo quello.
#[test]
fn golden_consenso_per_scopo_sblocca_solo_quello() {
    let api = demo_api();
    let before = report(&api, 0);
    assert_eq!(before.totals.available, 0);

    let quotes = api
        .set_network_consent(&NetworkConsentRequest {
            as_of: "30/11/2026".into(),
            purpose: "quotes".into(),
            allowed: true,
        })
        .unwrap();
    assert!(quotes.consents[0].allowed);
    assert!(!quotes.consents[1].allowed);
    // Il cambio resta spento anche se le quotazioni sono concesse.
    assert!(quotes
        .symbols
        .iter()
        .filter(|symbol| symbol.purpose == "fx")
        .all(|symbol| !symbol.blocked || symbol.covered));

    let after = api
        .set_network_consent(&NetworkConsentRequest {
            as_of: "30/11/2026".into(),
            purpose: "quotes".into(),
            allowed: false,
        })
        .unwrap();
    assert!(after.consents.iter().all(|consent| !consent.allowed));
    assert_eq!(after.totals.available, 0);
}

/// Golden 3: un tentativo negato resta nel registro, con la ragione.
#[test]
fn golden_un_tentativo_negato_finisce_nel_registro() {
    let mut api = empty_api();
    let error = api
        .fetch_yahoo_rates(false, "01/01/2026", "31/01/2026")
        .unwrap_err();
    assert!(matches!(error, ApiError::Conflict(_)));
    assert_eq!(api.store.network_call_count().unwrap(), 1);

    let report = report(&api, 0);
    assert_eq!(report.totals.calls, 1);
    assert_eq!(report.totals.denied, 1);
    assert_eq!(report.calls[0].purpose_label, "Cambi");
    assert_eq!(report.calls[0].outcome_label, "Negata");
    assert_eq!(report.calls[0].origin_label, "Reale");
    assert!(report.calls[0].detail.contains("nessuna richiesta"));

    // Lo scopo sconosciuto non si salva.
    let error = api
        .set_network_consent(&NetworkConsentRequest {
            as_of: "30/11/2026".into(),
            purpose: "cloud".into(),
            allowed: true,
        })
        .unwrap_err();
    assert!(matches!(error, ApiError::Invalid(_)));
    assert_eq!(date(30, 11, 2026), date(30, 11, 2026));
}

/// Golden 4: filtro per esito e finestra di tempo dall'ultima chiamata.
#[test]
fn golden_filtri_del_registro() {
    let api = demo_api();
    let negate = api
        .network(&NetworkRequest {
            as_of: "30/11/2026".into(),
            days: 0,
            outcome: "denied".into(),
            search: String::new(),
        })
        .unwrap();
    assert_eq!(negate.totals.calls, 1);
    assert_eq!(negate.calls[0].symbols, "EURUSD=X");

    let cerca = api
        .network(&NetworkRequest {
            as_of: "30/11/2026".into(),
            days: 0,
            outcome: "all".into(),
            search: "borsa".into(),
        })
        .unwrap();
    assert_eq!(cerca.totals.calls, 1);
    assert_eq!(cerca.calls[0].outcome, "error");

    // Ultimi 7 giorni dal 28/11/2026: restano due righe.
    let recente = report(&api, 7);
    assert_eq!(recente.totals.calls, 2);
}
