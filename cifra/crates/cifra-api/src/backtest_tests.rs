//! Test di PIA-4a «Prova sulla storia»: dataset incorporato, nessuna rete.

use super::*;

fn api() -> Api {
    let store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([61_u8; 32])).unwrap();
    Api::new(store, Currency::EUR)
}

fn request(share: Option<u32>) -> BacktestRequest {
    BacktestRequest {
        as_of: "2026-12-10".into(),
        equity_share_bp: share,
    }
}

#[test]
fn golden_la_prova_copre_1990_2025_con_tre_serie_e_le_fonti() {
    let report = api().backtest(&request(None)).unwrap();
    assert_eq!(report.as_of, "10/12/2026");
    assert_eq!(report.equity_share_bp, 6_000, "senza quota vale 60/40");
    assert_eq!(report.first_year, 1990);
    assert_eq!(report.last_year, 2025);
    assert_eq!(report.years.len(), 36);
    assert_eq!(report.window_years, 30);

    let first = &report.years[0];
    assert_eq!(first.year, 1990);
    assert!((first.msci_world + 0.1652).abs() < 1e-9);
    assert!(report
        .years
        .iter()
        .any(|year| year.year == 2008 && year.msci_world < -0.40));

    assert_eq!(report.worst_year, 2022);
    assert_eq!(report.max_drawdown_year, 2022);
    assert!(report.max_drawdown < -0.15);
    assert_eq!(report.worst_window.start_year, 1993);
    assert_eq!(report.best_window.start_year, 1991);
    assert!(report.portfolio_cagr > 0.05 && report.portfolio_cagr < 0.15);

    // Le fonti sono due e l'indirizzo della prima è quello di Damodaran.
    assert_eq!(report.sources.len(), 2);
    assert_eq!(report.source_urls.len(), 2);
    assert!(report.source_urls[0].contains("stern.nyu.edu"));
    assert!(report.source_urls[1].contains("wikipedia.org"));
    assert!(report.quote.contains("non un download"));
    assert!(report.rule.contains("non sono una previsione"));
    assert!(report.missing.iter().any(|line| line.contains("MSCI")));
}

#[test]
fn golden_la_quota_azionaria_cambia_rischio_e_rendimento() {
    let api = api();
    let difensivo = api.backtest(&request(Some(2_000))).unwrap();
    let aggressivo = api.backtest(&request(Some(8_000))).unwrap();
    assert!(aggressivo.portfolio_cagr > difensivo.portfolio_cagr);
    assert!(aggressivo.max_drawdown < difensivo.max_drawdown);
    assert_eq!(aggressivo.equity_share_bp, 8_000);

    // Oltre il 100% la quota viene fermata a 100%: niente leva inventata.
    let oltre = api.backtest(&request(Some(15_000))).unwrap();
    assert_eq!(oltre.equity_share_bp, 10_000);

    // La stessa data dà lo stesso risultato: nessuna rete, nessuna cache.
    let again = api.backtest(&request(Some(8_000))).unwrap();
    assert_eq!(again.final_index, aggressivo.final_index);
    assert_eq!(again.years.len(), aggressivo.years.len());
}
