//! Rendimenti annuali storici usati dal bootstrap FIRE.
//!
//! Fonte: Aswath Damodaran, "Historical Returns on Stocks, Bonds and Bills:
//! 1928-2025", Stern School of Business, New York University.
//! <https://pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/histretSP.html>
//!
//! Valori nominali in dollari USA, espressi come frazione (0,4381 = 43,81%):
//! - S&P 500: total return, dividendi reinvestiti;
//! - US T. Bond 10 anni: rendimento totale, cedole e variazione di prezzo.
//!
//! Le due serie sono affiancate per anno, così una singola estrazione conserva
//! la correlazione storica fra azioni e obbligazioni dello stesso anno.

/// Primo anno disponibile nel dataset.
pub const FIRE_HISTORICAL_FIRST_YEAR: i32 = 1928;
/// Ultimo anno disponibile nel dataset.
pub const FIRE_HISTORICAL_LAST_YEAR: i32 = 2025;
/// Numero di anni nel dataset.
pub const FIRE_HISTORICAL_YEARS: usize = 98;
/// Citazione della fonte mostrata nelle assunzioni.
pub const FIRE_HISTORICAL_SOURCE: &str =
    "Damodaran, Historical Returns on Stocks, Bonds and Bills: 1928-2025 (NYU Stern)";
/// URL della fonte.
pub const FIRE_HISTORICAL_SOURCE_URL: &str =
    "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/histretSP.html";

/// S&P 500 total return annuo, 1928-2025.
pub(crate) const SP500_ANNUAL_TOTAL_RETURNS: [f64; FIRE_HISTORICAL_YEARS] = [
    0.438100, -0.083000, -0.251200, -0.438400, -0.086400, 0.499800, -0.011900, 0.467400, 0.319400,
    -0.353400, 0.292800, -0.011000, -0.106700, -0.127700, 0.191700, 0.250600, 0.190300, 0.358200,
    -0.084300, 0.052000, 0.057000, 0.183000, 0.308100, 0.236800, 0.181500, -0.012100, 0.525600,
    0.326000, 0.074400, -0.104600, 0.437200, 0.120600, 0.003400, 0.266400, -0.088100, 0.226100,
    0.164200, 0.124000, -0.099700, 0.238000, 0.108100, -0.082400, 0.035600, 0.142200, 0.187600,
    -0.143100, -0.259000, 0.370000, 0.238300, -0.069800, 0.065100, 0.185200, 0.317400, -0.047000,
    0.204200, 0.223400, 0.061500, 0.312400, 0.184900, 0.058100, 0.165400, 0.314800, -0.030600,
    0.302300, 0.074900, 0.099700, 0.013300, 0.372000, 0.226800, 0.331000, 0.283400, 0.208900,
    -0.090300, -0.118500, -0.219700, 0.283600, 0.107400, 0.048300, 0.156100, 0.054800, -0.365500,
    0.259400, 0.148200, 0.021000, 0.158900, 0.321500, 0.135200, 0.013800, 0.117700, 0.216100,
    -0.042300, 0.312100, 0.180200, 0.284700, -0.180400, 0.260600, 0.248800, 0.177800,
];

/// US Treasury a 10 anni, rendimento totale annuo, 1928-2025.
pub(crate) const US_TREASURY_10Y_ANNUAL_RETURNS: [f64; FIRE_HISTORICAL_YEARS] = [
    0.008400, 0.042000, 0.045400, -0.025600, 0.087900, 0.018600, 0.079600, 0.044700, 0.050200,
    0.013800, 0.042100, 0.044100, 0.054000, -0.020200, 0.022900, 0.024900, 0.025800, 0.038000,
    0.031300, 0.009200, 0.019500, 0.046600, 0.004300, -0.003000, 0.022700, 0.041400, 0.032900,
    -0.013400, -0.022600, 0.068000, -0.021000, -0.026500, 0.116400, 0.020600, 0.056900, 0.016800,
    0.037300, 0.007200, 0.029100, -0.015800, 0.032700, -0.050100, 0.167500, 0.097900, 0.028200,
    0.036600, 0.019900, 0.036100, 0.159800, 0.012900, -0.007800, 0.006700, -0.029900, 0.082000,
    0.328100, 0.032000, 0.137300, 0.257100, 0.242800, -0.049600, 0.082200, 0.176900, 0.062400,
    0.150000, 0.093600, 0.142100, -0.080400, 0.234800, 0.014300, 0.099400, 0.149200, -0.082500,
    0.166600, 0.055700, 0.151200, 0.003800, 0.044900, 0.028700, 0.019600, 0.102100, 0.201000,
    -0.111200, 0.084600, 0.160400, 0.029700, -0.091000, 0.107500, 0.012800, 0.006900, 0.028000,
    -0.000200, 0.096400, 0.113300, -0.044200, -0.178300, 0.038800, -0.016400, 0.078000,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_covers_every_year_once() {
        assert_eq!(FIRE_HISTORICAL_YEARS, 98);
        assert_eq!(
            FIRE_HISTORICAL_LAST_YEAR - FIRE_HISTORICAL_FIRST_YEAR + 1,
            FIRE_HISTORICAL_YEARS as i32
        );
        assert_eq!(SP500_ANNUAL_TOTAL_RETURNS.len(), FIRE_HISTORICAL_YEARS);
        assert_eq!(US_TREASURY_10Y_ANNUAL_RETURNS.len(), FIRE_HISTORICAL_YEARS);
    }

    #[test]
    fn known_years_match_the_source() {
        // 1931: il quarto anno del dataset, la peggiore caduta dell'S&P 500.
        assert!((SP500_ANNUAL_TOTAL_RETURNS[3] + 0.4384).abs() < 1e-9);
        // 2025: ultimo anno del dataset.
        assert!((SP500_ANNUAL_TOTAL_RETURNS[97] - 0.1778).abs() < 1e-9);
        assert!((US_TREASURY_10Y_ANNUAL_RETURNS[97] - 0.0780).abs() < 1e-9);
    }
}
