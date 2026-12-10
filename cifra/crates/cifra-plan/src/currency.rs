//! Valute e cambi (IMP-3): posizioni in valuta estera, conversione nella valuta
//! base e effetto cambio distinto dal rendimento dell'attività.
//!
//! Dati incorporati, nessun download a runtime: medie annuali dei tassi di
//! riferimento della BCE pubblicate da Eurostat (dataset `ert_bil_eur_a`),
//! 2000-2025, con fonte, licenza e anno di riferimento dichiarati in pagina.
//!
//! Decisioni (E):
//! - E1: i tassi sono una costante compilata di questo modulo; nessuna rete.
//! - E2: l'anno del tasso è quello della data della pagina, fermato all'ultimo
//!   anno disponibile (2025) e dichiarato.
//! - E3: nessun numero inventato. Una valuta senza tasso non ha un valore in
//!   valuta base: la riga resta e la lacuna è dichiarata.
//! - E4: l'effetto cambio non si somma al rendimento: si scompone.
//!   `(1 + r_base) = (1 + r_valuta) · (1 + r_cambio)`.

/// Primo anno della tabella dei tassi.
pub const RATE_FIRST_YEAR: i32 = 2000;
/// Ultimo anno pubblicato da Eurostat per questa serie.
pub const RATE_LAST_YEAR: i32 = 2025;

/// Fonte dei tassi, per la pagina e per il verbale.
pub const RATE_SOURCE: &str =
    "Tassi di riferimento BCE, medie annuali pubblicate da Eurostat nel dataset «ert_bil_eur_a» (Euro/ECU exchange rates, annual, average), estrazione del 10 dicembre 2026, ultimo aggiornamento Eurostat 8 luglio 2026";
/// Indirizzo della fonte.
pub const RATE_SOURCE_URL: &str =
    "https://ec.europa.eu/eurostat/databrowser/view/ert_bil_eur_a/default/table?lang=en";
/// Licenza e limiti dei tassi.
pub const RATE_LICENSE: &str =
    "© Unione europea / Eurostat: dati riusati con attribuzione (licenza Creative Commons CC BY 4.0). Tassi incorporati nel programma, non un download: nessuna richiesta di rete dalla pagina, dai test o dalla build.";

/// Regola in chiaro mostrata a margine.
pub const CURRENCY_RULE: &str =
    "La pagina converte il portafoglio nella valuta base con le medie annuali dei tassi di riferimento della BCE. L'effetto cambio è ricavato dal rapporto fra il rendimento in valuta e quello in valuta base, non sommato a mano: (1 + r_base) = (1 + r_valuta) · (1 + r_cambio). Per i titoli l'anno di acquisizione è la media ponderata dei lotti aperti. I valori in valuta base sono una stima di cambio, non un prezzo eseguibile.";

/// Quanti anni indietro guarda il confronto a 5 anni.
pub const FX_TREND_YEARS: i32 = 5;

/// Medi annuali: unità di valuta per 1 euro, 2000-2025.
const EUR_USD: [f64; 26] = [
    0.9236, 0.8956, 0.9456, 1.1312, 1.2439, 1.2441, 1.2556, 1.3705, 1.4708, 1.3948, 1.3257, 1.3920,
    1.2848, 1.3281, 1.3285, 1.1095, 1.1069, 1.1297, 1.1810, 1.1195, 1.1422, 1.1827, 1.0530, 1.0813,
    1.0824, 1.1300,
];
const EUR_GBP: [f64; 26] = [
    0.60948, 0.62187, 0.62883, 0.69199, 0.67866, 0.68380, 0.68173, 0.68434, 0.79628, 0.89094,
    0.85784, 0.86788, 0.81087, 0.84926, 0.80612, 0.72584, 0.81948, 0.87667, 0.88471, 0.87777,
    0.88970, 0.85960, 0.85276, 0.86979, 0.84662, 0.85679,
];
const EUR_CHF: [f64; 26] = [
    1.5579, 1.5105, 1.4670, 1.5212, 1.5438, 1.5483, 1.5729, 1.6427, 1.5874, 1.5100, 1.3803, 1.2326,
    1.2053, 1.2311, 1.2146, 1.0679, 1.0902, 1.1117, 1.1550, 1.1124, 1.0705, 1.0811, 1.0047, 0.9718,
    0.9526, 0.9370,
];

/// Valute coperte dalla tabella incorporata, in ordine alfabetico.
pub const RATE_CURRENCIES: [&str; 3] = ["CHF", "GBP", "USD"];

/// Unità di `currency` per 1 euro nell'anno indicato.
pub fn eur_rate(currency: &str, year: i32) -> Option<f64> {
    if currency.eq_ignore_ascii_case("EUR") {
        return Some(1.0);
    }
    if !(RATE_FIRST_YEAR..=RATE_LAST_YEAR).contains(&year) {
        return None;
    }
    let index = (year - RATE_FIRST_YEAR) as usize;
    match currency.to_ascii_uppercase().as_str() {
        "USD" => Some(EUR_USD[index]),
        "GBP" => Some(EUR_GBP[index]),
        "CHF" => Some(EUR_CHF[index]),
        _ => None,
    }
}

/// Unità di valuta base per 1 unità di `currency`.
pub fn unit_rate(base: &str, currency: &str, year: i32) -> Option<f64> {
    let from = eur_rate(currency, year)?;
    let to = eur_rate(base, year)?;
    Some(to / from)
}

/// Una posizione in ingresso: titolo o liquidità.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyPositionInput {
    pub name: String,
    /// `titolo` o `liquidità`.
    pub kind: String,
    pub currency: String,
    /// Valore nella valuta della posizione, in centesimi.
    pub native_value_minor: i64,
    /// Costo nella valuta della posizione; `None` per la liquidità.
    pub native_cost_minor: Option<i64>,
    /// Anno medio di acquisizione dei lotti aperti; `None` se sconosciuto.
    pub acquired_year: Option<i32>,
    /// False quando il valore è il costo perché manca un prezzo.
    pub priced: bool,
}

/// Il portafoglio da convertire.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyInput {
    pub base: String,
    /// Anno della data della pagina.
    pub as_of_year: i32,
    pub positions: Vec<CurrencyPositionInput>,
}

/// Una riga della tavola.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyRow {
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub foreign: bool,
    pub native_value_minor: i64,
    /// `None` quando manca il tasso: nessun valore inventato.
    pub base_value_minor: Option<i64>,
    /// Quota del valore totale del portafoglio.
    pub weight: f64,
    pub acquired_year: Option<i32>,
    pub priced: bool,
    pub rate: Option<f64>,
    /// Rendimento in valuta della posizione (valore / costo).
    pub local_return: Option<f64>,
    /// Rendimento in valuta base, con il cambio di acquisizione.
    pub base_return: Option<f64>,
    /// Effetto cambio scomposto: `(1 + r_base) / (1 + r_valuta) - 1`.
    pub fx_effect: Option<f64>,
    /// Variazione del cambio a un anno (base per 1 unità).
    pub fx_1y: Option<f64>,
}

/// Esposizione per valuta.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyExposure {
    pub code: String,
    pub value_minor: i64,
    pub share: f64,
    pub rate: Option<f64>,
    pub fx_1y: Option<f64>,
    pub fx_5y: Option<f64>,
}

/// Un punto dell'andamento del cambio.
#[derive(Debug, Clone, PartialEq)]
pub struct RatePoint {
    pub year: i32,
    /// Valuta base per 1 unità della valuta estera.
    pub rate: f64,
}

/// Andamento del cambio di una valuta.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencySeries {
    pub code: String,
    pub points: Vec<RatePoint>,
}

/// Esito completo.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyReport {
    pub base: String,
    pub as_of_year: i32,
    /// Anno del tasso effettivamente usato (fermo all'ultimo disponibile).
    pub rate_year: i32,
    pub rows: Vec<CurrencyRow>,
    pub exposures: Vec<CurrencyExposure>,
    pub series: Vec<CurrencySeries>,
    pub total_value_minor: i64,
    pub foreign_value_minor: i64,
    pub foreign_share: f64,
    /// Quota del valore estero per cui esiste un tasso dell'anno.
    pub covered_share: f64,
    /// Effetto cambio medio pesato sul valore dei titoli esteri.
    pub weighted_fx_effect: Option<f64>,
    pub rule: String,
    pub quote: String,
    pub source: String,
    pub source_url: String,
    pub license: String,
    pub missing: Vec<String>,
}

fn pct_change(from: f64, to: f64) -> Option<f64> {
    if from <= 0.0 || to <= 0.0 {
        return None;
    }
    Some(to / from - 1.0)
}

fn rounded(money: f64) -> i64 {
    money.round() as i64
}

/// Prova delle valute: conversione, effetto cambio, andamento e copertura.
pub fn currency_report(input: &CurrencyInput) -> CurrencyReport {
    let base = input.base.to_ascii_uppercase();
    let rate_year = input.as_of_year.min(RATE_LAST_YEAR);
    let mut missing = Vec::new();
    if input.as_of_year > RATE_LAST_YEAR {
        missing.push(format!(
            "I tassi incorporati finiscono al {RATE_LAST_YEAR}: l'anno richiesto è {}. La pagina usa l'ultimo tasso disponibile e lo dichiara.",
            input.as_of_year
        ));
    }
    if eur_rate(&base, rate_year).is_none() {
        missing.push(format!(
            "La valuta base {base} non è fra quelle coperte dalla tabella incorporata: nessuna conversione è possibile."
        ));
    }

    let mut base_values: Vec<Option<i64>> = Vec::new();
    for position in &input.positions {
        let rate = unit_rate(&base, &position.currency, rate_year);
        if rate.is_none() {
            let line = format!(
                "{} ({}): tasso {} assente nella tabella, valore in valuta base non calcolato",
                position.name, position.currency, rate_year
            );
            if !missing.contains(&line) {
                missing.push(line);
            }
        }
        base_values.push(rate.map(|rate| rounded(position.native_value_minor as f64 * rate)));
    }

    let total_value_minor: i64 = base_values.iter().flatten().sum();
    let foreign_value_minor: i64 = input
        .positions
        .iter()
        .zip(&base_values)
        .filter(|(position, _)| !position.currency.eq_ignore_ascii_case(&base))
        .map(|(_, value)| value.unwrap_or(0))
        .sum();
    // La copertura si conta sulle posizioni estere, non sui valori: sommare
    // valori in valute diverse senza cambio darebbe un numero inventato.
    let foreign_rows = input
        .positions
        .iter()
        .filter(|position| !position.currency.eq_ignore_ascii_case(&base))
        .count();
    let covered_foreign_rows = input
        .positions
        .iter()
        .filter(|position| {
            !position.currency.eq_ignore_ascii_case(&base)
                && unit_rate(&base, &position.currency, rate_year).is_some()
        })
        .count();

    let mut rows = Vec::new();
    for (index, position) in input.positions.iter().enumerate() {
        let rate = unit_rate(&base, &position.currency, rate_year);
        let base_value_minor = base_values[index];
        let foreign = !position.currency.eq_ignore_ascii_case(&base);
        let local_return = position
            .native_cost_minor
            .filter(|cost| *cost > 0)
            .map(|cost| position.native_value_minor as f64 / cost as f64 - 1.0);
        let base_return = position
            .native_cost_minor
            .filter(|cost| *cost > 0)
            .and_then(|cost| {
                let acquired = position.acquired_year?;
                let rate_then = unit_rate(&base, &position.currency, acquired)?;
                let rate_now = rate?;
                let value = position.native_value_minor as f64 * rate_now;
                let cost_base = cost as f64 * rate_then;
                Some(value / cost_base - 1.0)
            });
        let fx_effect = match (base_return, local_return) {
            (Some(base_return), Some(local_return)) if 1.0 + local_return > 0.0 => {
                Some((1.0 + base_return) / (1.0 + local_return) - 1.0)
            }
            _ => None,
        };
        let fx_1y = match (rate, unit_rate(&base, &position.currency, rate_year - 1)) {
            (Some(now), Some(before)) => pct_change(before, now),
            _ => None,
        };
        let weight = if total_value_minor > 0 {
            base_value_minor.unwrap_or(0) as f64 / total_value_minor as f64
        } else {
            0.0
        };
        rows.push(CurrencyRow {
            name: position.name.clone(),
            kind: position.kind.clone(),
            currency: position.currency.to_ascii_uppercase(),
            foreign,
            native_value_minor: position.native_value_minor,
            base_value_minor,
            weight,
            acquired_year: position.acquired_year,
            priced: position.priced,
            rate,
            local_return,
            base_return,
            fx_effect,
            fx_1y,
        });
    }

    let mut codes: Vec<String> = input
        .positions
        .iter()
        .map(|position| position.currency.to_ascii_uppercase())
        .collect();
    codes.sort();
    codes.dedup();
    let mut exposures = Vec::new();
    for code in codes {
        let value_minor: i64 = rows
            .iter()
            .filter(|row| row.currency == code)
            .map(|row| row.base_value_minor.unwrap_or(0))
            .sum();
        let rate = unit_rate(&base, &code, rate_year);
        let fx_1y = match (rate, unit_rate(&base, &code, rate_year - 1)) {
            (Some(now), Some(before)) => pct_change(before, now),
            _ => None,
        };
        let fx_5y = match (rate, unit_rate(&base, &code, rate_year - FX_TREND_YEARS)) {
            (Some(now), Some(before)) => pct_change(before, now),
            _ => None,
        };
        exposures.push(CurrencyExposure {
            share: if total_value_minor > 0 {
                value_minor as f64 / total_value_minor as f64
            } else {
                0.0
            },
            code,
            value_minor,
            rate,
            fx_1y,
            fx_5y,
        });
    }
    exposures.sort_by_key(|exposure| std::cmp::Reverse(exposure.value_minor));

    let mut series = Vec::new();
    for code in RATE_CURRENCIES {
        if !input
            .positions
            .iter()
            .any(|position| position.currency.eq_ignore_ascii_case(code))
        {
            continue;
        }
        let points = (RATE_FIRST_YEAR..=rate_year)
            .filter_map(|year| unit_rate(&base, code, year).map(|rate| RatePoint { year, rate }))
            .collect();
        series.push(CurrencySeries {
            code: code.to_string(),
            points,
        });
    }

    let weighted_fx_effect = {
        let mut weighted = 0.0;
        let mut weight = 0.0;
        for row in &rows {
            if !row.foreign {
                continue;
            }
            if let (Some(effect), Some(value)) = (row.fx_effect, row.base_value_minor) {
                weighted += effect * value as f64;
                weight += value as f64;
            }
        }
        (weight > 0.0).then(|| weighted / weight)
    };

    let covered_share = if foreign_rows > 0 {
        covered_foreign_rows as f64 / foreign_rows as f64
    } else {
        0.0
    };

    CurrencyReport {
        base,
        as_of_year: input.as_of_year,
        rate_year,
        rows,
        exposures,
        series,
        total_value_minor,
        foreign_value_minor,
        foreign_share: if total_value_minor > 0 {
            foreign_value_minor as f64 / total_value_minor as f64
        } else {
            0.0
        },
        covered_share,
        weighted_fx_effect,
        rule: CURRENCY_RULE.into(),
        quote: format!(
            "Tassi di riferimento BCE, medie annuali {}-{} incorporate nel programma: non un download live. Anno usato: {}.",
            RATE_FIRST_YEAR, RATE_LAST_YEAR, rate_year
        ),
        source: RATE_SOURCE.into(),
        source_url: RATE_SOURCE_URL.into(),
        license: RATE_LICENSE.into(),
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn portfolio() -> CurrencyInput {
        CurrencyInput {
            base: "EUR".into(),
            as_of_year: 2026,
            positions: vec![
                CurrencyPositionInput {
                    name: "ETF Mondo".into(),
                    kind: "titolo".into(),
                    currency: "USD".into(),
                    native_value_minor: 110_000,
                    native_cost_minor: Some(100_000),
                    acquired_year: Some(2015),
                    priced: true,
                },
                CurrencyPositionInput {
                    name: "Conto in dollari".into(),
                    kind: "liquidità".into(),
                    currency: "USD".into(),
                    native_value_minor: 50_000,
                    native_cost_minor: None,
                    acquired_year: None,
                    priced: true,
                },
                CurrencyPositionInput {
                    name: "ETF Svizzera".into(),
                    kind: "titolo".into(),
                    currency: "CHF".into(),
                    native_value_minor: 200_000,
                    native_cost_minor: Some(180_000),
                    acquired_year: Some(2018),
                    priced: true,
                },
                CurrencyPositionInput {
                    name: "Conto in euro".into(),
                    kind: "liquidità".into(),
                    currency: "EUR".into(),
                    native_value_minor: 100_000,
                    native_cost_minor: None,
                    acquired_year: None,
                    priced: true,
                },
            ],
        }
    }

    #[test]
    fn golden_effetto_cambio_scomposto_dal_rendimento() {
        let report = currency_report(&portfolio());
        assert_eq!(report.base, "EUR");
        assert_eq!(report.rate_year, 2025, "il 2026 non c'è: uso il 2025");
        let usa = report
            .rows
            .iter()
            .find(|row| row.name == "ETF Mondo")
            .expect("ETF Mondo");
        // 1.100 USD su un costo di 1.000 USD: +10% in dollari.
        assert!((usa.local_return.unwrap() - 0.10).abs() < 1e-9);
        // Cambio 2015 (1,1095 USD per euro) → 2025 (1,13): l'euro si indebolisce.
        assert!((usa.base_return.unwrap() - 0.080044).abs() < 1e-5);
        assert!((usa.fx_effect.unwrap() + 0.018142).abs() < 1e-5);
        assert_eq!(usa.base_value_minor, Some(97_345));
        // La scomposizione torna: (1 + locale) · (1 + cambio) = 1 + base.
        let composed = (1.0 + usa.local_return.unwrap()) * (1.0 + usa.fx_effect.unwrap());
        assert!((composed - (1.0 + usa.base_return.unwrap())).abs() < 1e-9);

        let svizzera = report
            .rows
            .iter()
            .find(|row| row.name == "ETF Svizzera")
            .expect("ETF Svizzera");
        // Il franco si è rafforzato: il rendimento in euro (36,96%) è molto
        // sopra quello in franchi (11,11%), e la differenza è il cambio.
        assert!((svizzera.local_return.unwrap() - 0.111111).abs() < 1e-5);
        assert!((svizzera.base_return.unwrap() - 0.369619).abs() < 1e-5);
        assert!((svizzera.fx_effect.unwrap() - 0.232657).abs() < 1e-5);
        assert_eq!(svizzera.base_value_minor, Some(213_447));
    }

    #[test]
    fn golden_copertura_esposizione_e_andamento() {
        let report = currency_report(&portfolio());
        // 97.345 + 44.248 + 213.447 + 100.000 = 455.040 centesimi.
        assert_eq!(report.total_value_minor, 455_040);
        assert_eq!(report.foreign_value_minor, 355_040);
        assert!((report.foreign_share - 0.780248).abs() < 1e-5);
        assert!((report.covered_share - 1.0).abs() < 1e-9);

        let usd = report
            .exposures
            .iter()
            .find(|exposure| exposure.code == "USD")
            .expect("USD");
        assert_eq!(usd.value_minor, 141_593);
        assert!((usd.fx_1y.unwrap() + 0.042124).abs() < 1e-5);
        assert!((usd.fx_5y.unwrap() - 0.010796).abs() < 1e-5);

        let chf = report
            .exposures
            .iter()
            .find(|exposure| exposure.code == "CHF")
            .expect("CHF");
        assert!((chf.fx_1y.unwrap() - 0.016649).abs() < 1e-5);
        assert!((chf.fx_5y.unwrap() - 0.142476).abs() < 1e-5);

        // L'andamento parte dal 2000 e arriva all'anno del tasso.
        assert_eq!(report.series.len(), 2, "USD e CHF presenti");
        let usd_series = report
            .series
            .iter()
            .find(|series| series.code == "USD")
            .expect("serie USD");
        assert_eq!(usd_series.points.first().unwrap().year, 2000);
        assert_eq!(usd_series.points.last().unwrap().year, 2025);
        assert_eq!(usd_series.points.len(), 26);
        assert!((usd_series.points.last().unwrap().rate - 0.884956).abs() < 1e-5);

        // Effetto cambio medio pesato sul valore estero.
        assert!(report.weighted_fx_effect.unwrap() > 0.10);
        assert!(report.quote.contains("non un download live"));
        assert!(report.rule.contains("non sommato a mano"));
    }

    #[test]
    fn golden_una_valuta_senza_tasso_non_inventa_un_valore() {
        let mut input = portfolio();
        input.positions.push(CurrencyPositionInput {
            name: "Obbligazione in yen".into(),
            kind: "titolo".into(),
            currency: "JPY".into(),
            native_value_minor: 500_000,
            native_cost_minor: Some(480_000),
            acquired_year: Some(2020),
            priced: true,
        });
        let report = currency_report(&input);
        let yen = report
            .rows
            .iter()
            .find(|row| row.name == "Obbligazione in yen")
            .expect("yen");
        assert_eq!(yen.base_value_minor, None);
        assert_eq!(yen.rate, None);
        assert_eq!(yen.fx_effect, None);
        // 4 posizioni estere, 3 con un tasso: la copertura è 3/4.
        assert!((report.covered_share - 0.75).abs() < 1e-9);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Obbligazione in yen") && line.contains("assente")));
        assert!(report.missing.iter().any(|line| line.contains("2026")));

        // Una base fuori tabella non converte niente e lo dice.
        let other = currency_report(&CurrencyInput {
            base: "JPY".into(),
            as_of_year: 2025,
            positions: vec![CurrencyPositionInput {
                name: "Conto in euro".into(),
                kind: "liquidità".into(),
                currency: "EUR".into(),
                native_value_minor: 100_000,
                native_cost_minor: None,
                acquired_year: None,
                priced: true,
            }],
        });
        assert_eq!(other.total_value_minor, 0);
        assert_eq!(other.rows[0].base_value_minor, None);
        assert!(other.missing.iter().any(|line| line.contains("JPY")));
    }
}
