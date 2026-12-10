//! Prova sulla storia (PIA-4a): il portafoglio attraverso gli anni veri.
//!
//! Dataset incorporato, nessun download a runtime:
//! - S&P 500 e Treasury 10 anni: `crate::historical` (Damodaran, NYU Stern, 1928-2025);
//! - MSCI World: serie gross total return in USD 1990-2025 qui sotto.
//!
//! Decisioni (E):
//! - E1: ogni serie ha una fonte tracciabile nel repo e dichiarata in pagina.
//! - E2: il dataset è una costante compilata, datata: la pagina dice che è
//!   storia incorporata, non un prezzo live.
//! - E3: nessun numero inventato. Se un anno manca, la serie è più corta e la
//!   pagina lo dice; qui gli anni comuni partono dal 1990.
//! - E4: il portafoglio è dichiarato: quota azionaria sul S&P 500, resto su
//!   Treasury 10 anni, ribilanciato ogni anno, senza costi né imposte.

use crate::historical::{
    FIRE_HISTORICAL_FIRST_YEAR, SP500_ANNUAL_TOTAL_RETURNS, US_TREASURY_10Y_ANNUAL_RETURNS,
};

/// Primo anno comune alle tre serie (MSCI World parte dal 1990).
pub const BACKTEST_FIRST_YEAR: i32 = 1990;
/// Ultimo anno del dataset.
pub const BACKTEST_LAST_YEAR: i32 = 2025;
/// Anni nella finestra scorrevole mostrata a margine.
pub const BACKTEST_WINDOW_YEARS: u32 = 30;

/// Fonte della serie MSCI World.
pub const MSCI_SOURCE: &str =
    "MSCI World, gross total return in USD, 1990-2025: tabella pubblica di Wikipedia «MSCI World» (CC BY-SA 4.0) che cita i factsheet MSCI; verificata sui factsheet gross USD di MSCI (© MSCI, dati proprietari)";
pub const MSCI_SOURCE_URL: &str = "https://en.wikipedia.org/wiki/MSCI_World";
/// Licenza e limiti della serie MSCI.
pub const MSCI_LICENSE: &str =
    "I dati MSCI World sono di proprietà di MSCI Inc.: qui sono riprodotti come storia incorporata a scopo informativo, senza ridistribuzione della serie come servizio. La tabella di Wikipedia è CC BY-SA 4.0.";

/// Regola in chiaro mostrata a margine.
pub const BACKTEST_RULE: &str =
    "La pagina fa scorrere i rendimenti veri dal 1990 al 2025 su un portafoglio dichiarato: la quota azionaria indicata segue l'S&P 500, il resto segue il Treasury a 10 anni, ribilanciato ogni anno, senza costi né imposte. I risultati non sono una previsione: sono ciò che è già successo, nello stesso ordine, con i suoi anni brutti al posto giusto.";

/// MSCI World gross total return annuo in USD, 1990-2025.
pub const MSCI_WORLD_ANNUAL_RETURNS: [f64; 36] = [
    -0.1652, 0.1897, -0.0466, 0.2313, 0.0558, 0.2132, 0.1400, 0.1623, 0.2480, 0.2534, -0.1292,
    -0.1652, -0.1954, 0.3376, 0.1525, 0.1002, 0.2065, 0.0957, -0.4033, 0.3079, 0.1234, -0.0502,
    0.1654, 0.2737, 0.0550, -0.0032, 0.0815, 0.2307, -0.0820, 0.2840, 0.1650, 0.2235, -0.1773,
    0.2442, 0.1919, 0.2160,
];

/// Un anno della prova.
#[derive(Debug, Clone, PartialEq)]
pub struct BacktestYear {
    pub year: i32,
    /// Rendimento del portafoglio dichiarato, in frazione (0,12 = +12%).
    pub portfolio: f64,
    pub sp500: f64,
    pub msci_world: f64,
    /// Valore dell'indice del portafoglio a fine anno (100 al primo anno).
    pub index: f64,
    /// Calo dal massimo precedente, in frazione (negativo o zero).
    pub drawdown: f64,
}

/// Una finestra scorrevole.
#[derive(Debug, Clone, PartialEq)]
pub struct BacktestWindow {
    pub start_year: i32,
    pub end_year: i32,
    pub portfolio_cagr: f64,
    pub sp500_cagr: f64,
    pub msci_cagr: f64,
    pub start_of_bad_luck: bool,
}

/// Esito completo.
#[derive(Debug, Clone, PartialEq)]
pub struct BacktestReport {
    pub equity_share_bp: u32,
    pub window_years: u32,
    pub first_year: i32,
    pub last_year: i32,
    pub years: Vec<BacktestYear>,
    pub windows: Vec<BacktestWindow>,
    pub final_index: f64,
    pub portfolio_cagr: f64,
    pub sp500_cagr: f64,
    pub msci_cagr: f64,
    pub best_year: (i32, f64),
    pub worst_year: (i32, f64),
    pub max_drawdown: f64,
    pub max_drawdown_year: i32,
    pub worst_window: BacktestWindow,
    pub best_window: BacktestWindow,
    pub median_window_cagr: f64,
    pub full_drawdown_year: i32,
    pub rule: String,
    pub quote: String,
    pub sources: Vec<String>,
    pub missing: Vec<String>,
}

fn msci_index(year: i32) -> Option<usize> {
    let offset = year - BACKTEST_FIRST_YEAR;
    if offset < 0 || (offset as usize) >= MSCI_WORLD_ANNUAL_RETURNS.len() {
        None
    } else {
        Some(offset as usize)
    }
}

fn sp500_index(year: i32) -> Option<usize> {
    let offset = year - FIRE_HISTORICAL_FIRST_YEAR;
    if offset < 0 || (offset as usize) >= SP500_ANNUAL_TOTAL_RETURNS.len() {
        None
    } else {
        Some(offset as usize)
    }
}

fn cagr(start: f64, end: f64, years: u32) -> f64 {
    if start <= 0.0 || years == 0 {
        return 0.0;
    }
    (end / start).powf(1.0 / f64::from(years)) - 1.0
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

/// Costruisce la prova sulla storia per la quota azionaria richiesta.
pub fn backtest_report(equity_share_bp: u32) -> BacktestReport {
    let share = f64::from(equity_share_bp.min(10_000)) / 10_000.0;
    let mut years = Vec::new();
    let mut index_value = 100.0f64;
    let mut peak = 100.0f64;
    let mut max_drawdown = 0.0f64;
    let mut max_drawdown_year = BACKTEST_FIRST_YEAR;

    for year in BACKTEST_FIRST_YEAR..=BACKTEST_LAST_YEAR {
        let Some(msci_at) = msci_index(year) else {
            continue;
        };
        let Some(sp_at) = sp500_index(year) else {
            continue;
        };
        let sp500 = SP500_ANNUAL_TOTAL_RETURNS[sp_at];
        let bond = US_TREASURY_10Y_ANNUAL_RETURNS[sp_at];
        let msci_world = MSCI_WORLD_ANNUAL_RETURNS[msci_at];
        let portfolio = share * sp500 + (1.0 - share) * bond;
        index_value *= 1.0 + portfolio;
        peak = peak.max(index_value);
        let drawdown = index_value / peak - 1.0;
        if drawdown < max_drawdown {
            max_drawdown = drawdown;
            max_drawdown_year = year;
        }
        years.push(BacktestYear {
            year,
            portfolio,
            sp500,
            msci_world,
            index: index_value,
            drawdown,
        });
    }

    let window_years = BACKTEST_WINDOW_YEARS.min(years.len() as u32).max(1);
    let mut windows = Vec::new();
    if years.len() >= window_years as usize {
        for start in 0..=(years.len() - window_years as usize) {
            let slice = &years[start..start + window_years as usize];
            let start_index = if start == 0 {
                100.0
            } else {
                years[start - 1].index
            };
            let end_index = slice[slice.len() - 1].index;
            let sp_end = 100.0 * slice.iter().map(|year| 1.0 + year.sp500).product::<f64>();
            let msci_end = 100.0
                * slice
                    .iter()
                    .map(|year| 1.0 + year.msci_world)
                    .product::<f64>();
            windows.push(BacktestWindow {
                start_year: slice[0].year,
                end_year: slice[slice.len() - 1].year,
                portfolio_cagr: cagr(start_index, end_index, window_years),
                sp500_cagr: cagr(100.0, sp_end, window_years),
                msci_cagr: cagr(100.0, msci_end, window_years),
                start_of_bad_luck: false,
            });
        }
    }

    let worst = windows
        .iter()
        .cloned()
        .fold(None::<BacktestWindow>, |worst, window| match worst {
            Some(current) if current.portfolio_cagr <= window.portfolio_cagr => Some(current),
            _ => Some(window),
        });
    let best = windows
        .iter()
        .cloned()
        .fold(None::<BacktestWindow>, |best, window| match best {
            Some(current) if current.portfolio_cagr >= window.portfolio_cagr => Some(current),
            _ => Some(window),
        });
    let mut window_cagrs: Vec<f64> = windows.iter().map(|window| window.portfolio_cagr).collect();
    let median_window = median(&mut window_cagrs);
    let empty = BacktestWindow {
        start_year: BACKTEST_FIRST_YEAR,
        end_year: BACKTEST_LAST_YEAR,
        portfolio_cagr: 0.0,
        sp500_cagr: 0.0,
        msci_cagr: 0.0,
        start_of_bad_luck: false,
    };

    let (best_year, best_value) = years.iter().map(|year| (year.year, year.portfolio)).fold(
        (BACKTEST_FIRST_YEAR, f64::MIN),
        |best, current| {
            if current.1 > best.1 {
                current
            } else {
                best
            }
        },
    );
    let (worst_year, worst_value) = years.iter().map(|year| (year.year, year.portfolio)).fold(
        (BACKTEST_FIRST_YEAR, f64::MAX),
        |worst, current| {
            if current.1 < worst.1 {
                current
            } else {
                worst
            }
        },
    );

    let first_index = 100.0;
    let final_index = years.last().map_or(first_index, |year| year.index);
    let span = years.len() as u32;

    BacktestReport {
        equity_share_bp: equity_share_bp.min(10_000),
        window_years,
        first_year: years.first().map_or(BACKTEST_FIRST_YEAR, |year| year.year),
        last_year: years.last().map_or(BACKTEST_LAST_YEAR, |year| year.year),
        portfolio_cagr: cagr(first_index, final_index, span),
        sp500_cagr: cagr(
            100.0,
            100.0
                * years
                    .iter()
                    .map(|year| 1.0 + year.sp500)
                    .product::<f64>(),
            span,
        ),
        msci_cagr: cagr(
            100.0,
            100.0
                * years
                    .iter()
                    .map(|year| 1.0 + year.msci_world)
                    .product::<f64>(),
            span,
        ),
        best_year: (best_year, best_value),
        worst_year: (worst_year, worst_value),
        max_drawdown,
        max_drawdown_year,
        worst_window: worst.unwrap_or_else(|| empty.clone()),
        best_window: best.unwrap_or(empty),
        median_window_cagr: median_window,
        full_drawdown_year: max_drawdown_year,
        years,
        windows,
        final_index,
        rule: BACKTEST_RULE.to_string(),
        quote: format!(
            "Serie incorporate nel programma, non un download: S&P 500 e Treasury 10 anni dal {} (Damodaran, NYU Stern), MSCI World dal {}.",
            FIRE_HISTORICAL_FIRST_YEAR, BACKTEST_FIRST_YEAR
        ),
        sources: vec![
            crate::historical::FIRE_HISTORICAL_SOURCE.to_string(),
            MSCI_SOURCE.to_string(),
        ],
        missing: vec![
            "Il portafoglio è dichiarato e semplice: quota azionaria sull'S&P 500, il resto su Treasury a 10 anni, ribilanciato ogni anno, senza costi, imposte e inflazione. Non è il tuo portafoglio reale.".to_string(),
            "Il confronto con S&P 500 e MSCI World usa più anni del portafoglio (le due serie azionarie partono dal 1928 e il Treasury dal 1928, ma il confronto comune è 1990-2025).".to_string(),
            MSCI_LICENSE.to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_msci_ha_36_anni_e_valori_di_controllo() {
        assert_eq!(MSCI_WORLD_ANNUAL_RETURNS.len(), 36);
        assert_eq!(BACKTEST_LAST_YEAR - BACKTEST_FIRST_YEAR + 1, 36);
        // 2008: la peggiore caduta dell'MSCI World nel periodo.
        assert!((MSCI_WORLD_ANNUAL_RETURNS[18] + 0.4033).abs() < 1e-9);
        // 2025: ultimo anno.
        assert!((MSCI_WORLD_ANNUAL_RETURNS[35] - 0.2160).abs() < 1e-9);
        // 1990: primo anno della serie.
        assert!((MSCI_WORLD_ANNUAL_RETURNS[0] + 0.1652).abs() < 1e-9);
    }

    #[test]
    fn golden_portafoglio_60_40_dal_1990_al_2025() {
        let report = backtest_report(6_000);
        assert_eq!(report.years.len(), 36);
        assert_eq!(report.first_year, 1990);
        assert_eq!(report.last_year, 2025);
        assert_eq!(report.window_years, 30);

        // 2008: 60% S&P 500 (-36,55%) + 40% Treasury (+20,10%) = -13,89%.
        let crash = report
            .years
            .iter()
            .find(|year| year.year == 2008)
            .expect("2008");
        assert!((crash.portfolio + 0.1389).abs() < 1e-9);
        assert!((crash.msci_world + 0.4033).abs() < 1e-9);

        // Il peggior anno del portafoglio è il 2022 (-17,96%), peggio del
        // 2008, perché quell'anno caddero anche le obbligazioni.
        assert_eq!(report.worst_year.0, 2022);
        assert!((report.worst_year.1 + 0.17956).abs() < 1e-4);
        assert_eq!(report.best_year.0, 1995);
        assert!((report.best_year.1 - 0.31712).abs() < 1e-4);
        assert_eq!(report.max_drawdown_year, 2022);
        assert!((report.max_drawdown + 0.1796).abs() < 1e-4);

        // 36 anni: 100 diventa 2.112,12, cioè 8,84% all'anno.
        assert!((report.final_index - 2_112.12).abs() < 0.05);
        assert!((report.portfolio_cagr - 0.0884).abs() < 1e-4);
    }

    #[test]
    fn golden_la_peggior_partenza_e_una_finestra_di_30_anni() {
        let report = backtest_report(6_000);
        assert_eq!(report.windows.len(), 7, "1990-1996 come anni di partenza");
        // La peggiore partenza è il 1993: la finestra 1993-2022 finisce con il
        // crollo del 2022 e non gode del rimbalzo 2023-2025.
        assert_eq!(report.worst_window.start_year, 1993);
        assert_eq!(report.worst_window.end_year, 2022);
        assert!((report.worst_window.portfolio_cagr - 0.0807).abs() < 1e-3);
        assert_eq!(report.best_window.start_year, 1991);
        assert!((report.best_window.portfolio_cagr - 0.0934).abs() < 1e-3);
        assert!((report.median_window_cagr - 0.0881).abs() < 1e-3);

        // Più azioni, più rischio: il calo massimo peggiora, il rendimento sale.
        let aggressive = backtest_report(10_000);
        assert!((aggressive.max_drawdown + 0.3743).abs() < 1e-4);
        assert!(aggressive.max_drawdown < report.max_drawdown);
        assert!(aggressive.portfolio_cagr > report.portfolio_cagr);
        // Tutto obbligazioni: rendimento minore, e nel 2022 un calo più profondo
        // del 60/40 (-21,46%): le obbligazioni non sono una rete gratis.
        let defensive = backtest_report(0);
        assert!(defensive.portfolio_cagr < report.portfolio_cagr);
        assert!((defensive.max_drawdown + 0.2146).abs() < 1e-4);
        assert!(defensive.max_drawdown < report.max_drawdown);
        assert!(report.rule.contains("non sono una previsione"));
        assert_eq!(report.sources.len(), 2);
    }
}
