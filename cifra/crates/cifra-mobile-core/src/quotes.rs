//! Prezzi da Yahoo Finance sul telefono, solo con consenso esplicito.
//!
//! ADR 0008: nessuna richiesta di rete senza un atto dell'utente. Qui il
//! consenso è una chiave nei meta dell'archivio (`network_consent_quotes`),
//! spenta di default; l'interruttore dell'app la cambia e arma la rete per la
//! sessione. Un errore di rete non tocca i prezzi già salvati: il widget e il
//! portafoglio continuano con l'ultimo prezzo noto.

use chrono::{NaiveDate, Utc};
use cifra_api::{Api, NetworkConsentRequest};
use cifra_domain::PricePoint;
use cifra_market::YahooSeriesProvider;
use serde::{Deserialize, Serialize};

/// Chiave del consenso per i prezzi di mercato.
pub const CONSENT_KEY: &str = "network_consent_quotes";
/// Scopo dichiarato in `cifra_plan::NETWORK_PURPOSES`.
pub const PURPOSE: &str = "quotes";
/// Sorgente scritta insieme al prezzo.
pub const SOURCE: &str = "yahoo";

/// Esito di un aggiornamento: il widget mostra questi numeri, non li ricalcola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteRefresh {
    /// Vero solo se il consenso era acceso quando è partita la richiesta.
    pub allowed: bool,
    pub updated: u32,
    pub failed: u32,
    /// Strumenti senza ticker: non c'è niente da chiedere a Yahoo.
    pub skipped: u32,
    /// Una riga per strumento, leggibile nella schermata.
    pub messages: Vec<String>,
    pub fetched_at: String,
}

/// Consenso salvato (spento di default).
pub fn consent(api: &Api) -> bool {
    api.store()
        .meta_get(CONSENT_KEY)
        .ok()
        .flatten()
        .map(|value| value == "true")
        .unwrap_or(false)
}

/// Accende o spegne il consenso e la rete per la sessione.
pub fn set_consent(api: &Api, allowed: bool, as_of: NaiveDate) -> Result<bool, String> {
    api.set_network_consent(&NetworkConsentRequest {
        as_of: as_of.format("%Y-%m-%d").to_string(),
        purpose: PURPOSE.to_string(),
        allowed,
    })
    .map_err(|error| error.to_string())?;
    Ok(allowed)
}

/// Aggiorna i prezzi usando la cache su disco dell'app.
pub fn refresh_with_cache(
    api: &mut Api,
    as_of: NaiveDate,
    cache_dir: &std::path::Path,
) -> Result<QuoteRefresh, String> {
    let provider = YahooSeriesProvider::new()
        .with_cache(cifra_market::YahooCacheConfig::new(cache_dir));
    refresh(api, as_of, &provider)
}

/// Scarica l'ultimo prezzo di chiusura per ogni strumento con ticker.
///
/// Con il consenso spento non parte nessuna richiesta e non si tocca niente:
/// i prezzi salvati restano quelli manuali o dell'ultimo aggiornamento.
pub fn refresh(
    api: &mut Api,
    as_of: NaiveDate,
    provider: &YahooSeriesProvider,
) -> Result<QuoteRefresh, String> {
    let allowed = consent(api);
    let mut report = QuoteRefresh {
        allowed,
        updated: 0,
        failed: 0,
        skipped: 0,
        messages: Vec::new(),
        fetched_at: Utc::now().to_rfc3339(),
    };
    if !allowed {
        report
            .messages
            .push("rete spenta: prezzi salvati invariati".to_string());
        return Ok(report);
    }

    // Finestra di rete aperta solo per questa azione dell'utente (ADR 0016):
    // il crate di mercato rifiuta ogni richiesta fuori da una finestra.
    let _window = cifra_market::net::NetworkWindow::open_by_user_action();
    let securities = api
        .store()
        .securities()
        .map_err(|error| error.to_string())?;
    let mut points: Vec<(cifra_domain::SecurityId, PricePoint)> = Vec::new();
    for security in securities {
        let Some(ticker) = security
            .ticker
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            report.skipped += 1;
            continue;
        };
        match provider.series(ticker, "5d", "1d") {
            Ok(series) => match series.bars.last() {
                Some(bar) if bar.close > rust_decimal::Decimal::ZERO => {
                    points.push((
                        security.id,
                        PricePoint {
                            security_id: security.id,
                            on: bar.on.min(as_of),
                            // Yahoo manda molti decimali: quattro bastano al centesimo.
                            value: bar.close.round_dp(4),
                            currency: security.currency,
                            source: SOURCE.to_string(),
                            fetched_at: Some(series.fetched_at.clone()),
                        },
                    ));
                    report.updated += 1;
                    report.messages.push(format!(
                        "{}: {} del {}",
                        ticker,
                        bar.close,
                        bar.on.format("%Y-%m-%d")
                    ));
                }
                _ => {
                    report.failed += 1;
                    report
                        .messages
                        .push(format!("{ticker}: nessun prezzo nella risposta"));
                }
            },
            Err(error) => {
                report.failed += 1;
                report.messages.push(format!("{ticker}: {error}"));
            }
        }
    }

    for (_, point) in points {
        api.store_mut()
            .upsert_price(&point)
            .map_err(|error| error.to_string())?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::investments::{operation_add, security_account_add, security_add};
    use crate::{ledger, MobileVault};
    use cifra_api::SecurityOperationInput;
    use cifra_api::SecurityOperationKind;
    use tempfile::tempdir;

    fn new_vault() -> (tempfile::TempDir, MobileVault) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("cifra.cifra");
        let (mut vault, _recovery) = MobileVault::create(&path, "password123").unwrap();
        ledger::ensure_defaults(vault.store_mut()).unwrap();
        (dir, vault)
    }

    fn buy(api: &mut Api, ticker: Option<&str>) -> String {
        ledger::add_account(api.store_mut(), "Conto corrente", 1_000_000).unwrap();
        let cash = api
            .store()
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap()
            .id
            .0
            .to_string();
        let security = security_add(api, "ETF test", "etf", "EUR", ticker, None, None).unwrap();
        let holding = security_account_add(api, "Titoli").unwrap();
        operation_add(
            api,
            &SecurityOperationInput {
                kind: SecurityOperationKind::Buy,
                date: "2026-01-15".into(),
                security_id: Some(security.clone()),
                destination_security_id: None,
                account_id: holding,
                cash_account_id: Some(cash),
                destination_account_id: None,
                quantity: Some("10".into()),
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
        security
    }

    #[test]
    fn senza_consenso_non_parte_nessuna_richiesta() {
        let (_dir, mut vault) = new_vault();
        buy(vault.api_mut(), Some("TST"));
        // URL che fallirebbe se venisse toccato: con il consenso spento non
        // deve partire nessuna richiesta.
        let provider = YahooSeriesProvider::new().with_base_url("http://127.0.0.1:9");
        let as_of = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        let report = refresh(vault.api_mut(), as_of, &provider).unwrap();
        assert!(!report.allowed);
        assert_eq!(report.updated, 0);
        assert_eq!(report.messages.len(), 1);
    }

    #[test]
    fn con_il_consenso_acceso_la_rete_parte() {
        let (_dir, mut vault) = new_vault();
        buy(vault.api_mut(), Some("TST"));
        let as_of = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        assert!(set_consent(vault.api(), true, as_of).unwrap());
        assert!(consent(vault.api()));
        // Provider irraggiungibile: la richiesta parte, l'errore resta locale.
        let provider = YahooSeriesProvider::new().with_base_url("http://127.0.0.1:9");
        let report = refresh(vault.api_mut(), as_of, &provider).unwrap();
        assert!(report.allowed);
        assert_eq!(report.updated, 0);
        assert_eq!(report.failed, 1);
        assert_eq!(report.messages.len(), 1);
    }

    /// Prova reale contro Yahoo: `cargo test -p cifra-mobile-core yahoo_reale -- --ignored`.
    /// Non gira nella suite normale: richiede la rete e un simbolo vero.
    #[test]
    #[ignore]
    fn yahoo_reale_scrive_il_prezzo_dello_strumento() {
        let (_dir, mut vault) = new_vault();
        let security = buy(vault.api_mut(), Some("AAPL"));
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        set_consent(vault.api(), true, as_of).unwrap();
        let provider = YahooSeriesProvider::new();
        let report = refresh(vault.api_mut(), as_of, &provider).unwrap();
        println!("esito: {report:?}");
        assert_eq!(report.failed, 0, "{:?}", report.messages);
        assert_eq!(report.updated, 1);
        let id = cifra_domain::SecurityId(uuid::Uuid::parse_str(&security).unwrap());
        let prices = vault.api().store().prices_for(id).unwrap();
        let price = prices.last().expect("prezzo salvato");
        assert!(price.value > rust_decimal::Decimal::ZERO);
        assert_eq!(price.source, SOURCE);
    }

    #[test]
    fn un_errore_di_rete_lascia_i_prezzi_salvati() {
        let (_dir, mut vault) = new_vault();
        let securities = buy(vault.api_mut(), Some("TST"));
        let as_of = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        set_consent(vault.api(), true, as_of).unwrap();
        let provider = YahooSeriesProvider::new().with_base_url("http://127.0.0.1:9");
        let report = refresh(vault.api_mut(), as_of, &provider).unwrap();
        assert_eq!(report.updated, 0);
        assert_eq!(report.failed, 1);
        let id = cifra_domain::SecurityId(uuid::Uuid::parse_str(&securities).unwrap());
        assert!(vault
            .api()
            .store()
            .latest_price(id)
            .unwrap()
            .is_none());
    }

    #[test]
    fn uno_strumento_senza_ticker_viene_saltato() {
        let (_dir, mut vault) = new_vault();
        buy(vault.api_mut(), None);
        let as_of = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        set_consent(vault.api(), true, as_of).unwrap();
        let provider = YahooSeriesProvider::new().with_base_url("http://127.0.0.1:9");
        let report = refresh(vault.api_mut(), as_of, &provider).unwrap();
        assert_eq!(report.skipped, 1);
        assert_eq!(report.failed, 0);
    }
}
