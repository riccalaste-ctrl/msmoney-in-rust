//! INV-6 — Rischio: volatilità, drawdown, VaR/CVaR e concentrazione.
//!
//! I rendimenti sono i TWR mensili del portafoglio calcolati dal motore
//! (`period_performance`), non stime: se un mese non ha valori il campione è
//! assente e la pagina lo dichiara. La concentrazione riusa il report di
//! allocazione (emittente, settore, valuta), così i pesi sono gli stessi della
//! pagina INV-5.

use chrono::{Datelike, Months, NaiveDate};
use cifra_domain::Period;
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::Store;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use super::allocation_report::{allocation_report, AllocationShare};
use super::portfolio::{period_performance, portfolio, PortfolioError};

/// Mesi di storico richiesti per le misure di rischio.
pub const RISK_WINDOW_MONTHS: u32 = 36;
/// Sotto questa soglia le misure sono dichiarate non calcolabili.
pub const RISK_MIN_SAMPLES: usize = 6;
/// Soglia oltre la quale una quota è segnalata come concentrata.
pub const RISK_CONCENTRATION_WARN: f64 = 0.25;
/// Oltre questo rendimento mensile il mese è un artefatto del capitale
/// iniziale (posizione appena aperta): si esclude e si dichiara.
pub const RISK_OUTLIER_MONTH: f64 = 0.5;

pub const RISK_RULE: &str = "Rendimenti mensili del portafoglio dal motore (TWR, al netto dei versamenti); i mesi con rendimento oltre ±50% sono esclusi e dichiarati, perché nascono da un capitale iniziale quasi nullo. Volatilità = deviazione standard dei rendimenti mensili × radice di 12. Rendimento medio annuo = media mensile × 12. Sharpe = rendimento medio annuo diviso volatilità, con tasso privo di rischio posto a zero e dichiarato. Max drawdown = peggior calo della curva composta dei rendimenti. VaR e CVaR al 95% sono il quinto percentile storico e la media dei rendimenti peggiori. Stress = peggior mese e peggior trimestre applicati al valore attuale. Servono almeno 6 mesi con rendimento.";

pub const RISK_EMPTY: &str =
    "Nessuna posizione valorizzata e nessun mese con rendimento: il rischio non è calcolabile.";

pub const RISK_SAMPLES_MISSING: &str =
    "Meno di 6 mesi con rendimento calcolabile: volatilità e VaR non sono mostrati.";

/// Un mese della serie di rischio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskPoint {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub twr: Decimal,
}

/// Misure del rischio di mercato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketMetrics {
    pub window_months: u32,
    pub samples: usize,
    pub mean_month: Option<Decimal>,
    pub annual_mean: Option<Decimal>,
    pub volatility: Option<Decimal>,
    pub sharpe: Option<Decimal>,
    /// Negativo quando c'è un calo; zero senza cali.
    pub max_drawdown: Option<Decimal>,
    pub var95: Option<Decimal>,
    pub cvar95: Option<Decimal>,
    pub worst_month: Option<Decimal>,
    pub worst_quarter: Option<Decimal>,
}

/// Effetto in denaro dei due scenari peggiori.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketStress {
    pub worst_month_loss: Option<Money>,
    pub worst_quarter_loss: Option<Money>,
}

/// Concentrazione su una dimensione già calcolata dall'allocazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskConcentration {
    pub key: &'static str,
    pub label: &'static str,
    pub top: Vec<AllocationShare>,
    pub hhi: Decimal,
    pub effective: Decimal,
    /// Vero quando la prima quota supera la soglia dichiarata.
    pub warning: bool,
}

/// Report completo del rischio di mercato e della concentrazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketRiskReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub value: Money,
    pub metrics: MarketMetrics,
    pub stress: MarketStress,
    pub series: Vec<RiskPoint>,
    pub concentration: Vec<RiskConcentration>,
    pub missing: Vec<String>,
    pub empty: bool,
    pub rule: &'static str,
}

fn dec(value: f64) -> Decimal {
    Decimal::from_f64_retain(value)
        .unwrap_or(Decimal::ZERO)
        .round_dp(6)
}

fn money_from(amount: Decimal, base: Currency) -> Result<Money, PortfolioError> {
    Money::from_major(amount, base, RoundingPolicy::HalfEven)
        .map_err(|_| PortfolioError::InvalidPeriod)
}

/// Primo giorno del mese.
fn month_start(day: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(day.year(), day.month(), 1).unwrap_or(day)
}

/// Ultimo giorno del mese che contiene `start`.
fn month_end(start: NaiveDate) -> NaiveDate {
    start
        .checked_add_months(Months::new(1))
        .and_then(|next| next.pred_opt())
        .unwrap_or(start)
}

fn statistics(
    returns: &[f64],
    value: Money,
) -> Result<(MarketMetrics, MarketStress), PortfolioError> {
    let base = value.currency();
    let n = returns.len();
    if n == 0 {
        return Ok((
            MarketMetrics {
                window_months: RISK_WINDOW_MONTHS,
                samples: 0,
                mean_month: None,
                annual_mean: None,
                volatility: None,
                sharpe: None,
                max_drawdown: None,
                var95: None,
                cvar95: None,
                worst_month: None,
                worst_quarter: None,
            },
            MarketStress {
                worst_month_loss: None,
                worst_quarter_loss: None,
            },
        ));
    }
    let mean = returns.iter().sum::<f64>() / n as f64;
    let variance = if n > 1 {
        returns
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / (n as f64 - 1.0)
    } else {
        0.0
    };
    let volatility = variance.sqrt() * 12f64.sqrt();
    let annual_mean = mean * 12.0;
    let sharpe = if volatility > 0.0 {
        Some(annual_mean / volatility)
    } else {
        None
    };

    // Curva composta e massimo calo dal picco.
    let mut cum = 1.0f64;
    let mut peak = 1.0f64;
    let mut drawdown = 0.0f64;
    for point in returns {
        cum *= 1.0 + point;
        peak = peak.max(cum);
        if peak > 0.0 {
            drawdown = drawdown.min(cum / peak - 1.0);
        }
    }

    let mut sorted = returns.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let index = (((n - 1) as f64) * 0.05).floor() as usize;
    let var95 = sorted[index];
    let tail: Vec<f64> = sorted
        .iter()
        .copied()
        .filter(|item| *item <= var95)
        .collect();
    let cvar95 = tail.iter().sum::<f64>() / tail.len().max(1) as f64;
    let worst_month = sorted.first().copied().unwrap_or(0.0);

    let mut worst_quarter = 0.0f64;
    for start in 0..n.saturating_sub(2) {
        let compounded =
            (1.0 + returns[start]) * (1.0 + returns[start + 1]) * (1.0 + returns[start + 2]) - 1.0;
        worst_quarter = worst_quarter.min(compounded);
    }

    let loss = |fraction: f64| -> Result<Option<Money>, PortfolioError> {
        if fraction >= 0.0 {
            return Ok(None);
        }
        let amount = value.to_decimal() * dec(fraction.abs());
        money_from(amount, base).map(Some)
    };

    let metrics = MarketMetrics {
        window_months: RISK_WINDOW_MONTHS,
        samples: n,
        mean_month: Some(dec(mean)),
        annual_mean: Some(dec(annual_mean)),
        volatility: Some(dec(volatility)),
        sharpe: sharpe.map(dec),
        max_drawdown: Some(dec(drawdown)),
        var95: Some(dec(var95)),
        cvar95: Some(dec(cvar95)),
        worst_month: Some(dec(worst_month)),
        worst_quarter: Some(dec(worst_quarter)),
    };
    let stress = MarketStress {
        worst_month_loss: loss(worst_month)?,
        worst_quarter_loss: loss(worst_quarter)?,
    };
    Ok((metrics, stress))
}

/// Rischio di mercato e concentrazione alla data indicata.
pub fn market_risk(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<MarketRiskReport, PortfolioError> {
    let summary = portfolio(store, as_of, base)?;
    let current = month_start(as_of);
    let mut months: Vec<NaiveDate> = Vec::with_capacity(RISK_WINDOW_MONTHS as usize);
    let mut cursor = current;
    for step in 0..RISK_WINDOW_MONTHS {
        if step > 0 {
            cursor = match cursor.checked_sub_months(Months::new(1)) {
                Some(previous) => previous,
                None => break,
            };
        }
        months.push(cursor);
    }
    months.reverse();

    let mut series = Vec::new();
    let mut returns = Vec::new();
    let mut missing = Vec::new();
    let mut without_twr = 0_usize;
    for start in months {
        let end = month_end(start).min(as_of);
        if end < start {
            continue;
        }
        let performance = period_performance(store, Period { start, end }, base)?;
        match performance.twr {
            Some(twr) => {
                returns.push(twr.to_f64().unwrap_or(0.0));
                series.push(RiskPoint { start, end, twr });
            }
            None => without_twr += 1,
        }
    }
    let mut outliers = 0_usize;
    returns.retain(|value| {
        if value.abs() > RISK_OUTLIER_MONTH {
            outliers += 1;
            false
        } else {
            true
        }
    });
    series.retain(|point| {
        point
            .twr
            .to_f64()
            .map(|value| value.abs() <= RISK_OUTLIER_MONTH)
            .unwrap_or(false)
    });
    if without_twr > 0 {
        missing.push(format!(
            "{without_twr} mesi senza rendimento calcolabile (capitale iniziale nullo o nessun valore): esclusi dai campioni."
        ));
    }
    if outliers > 0 {
        missing.push(format!(
            "{outliers} mesi con rendimento oltre ±50% (capitale iniziale quasi nullo): esclusi dai campioni."
        ));
    }
    if returns.len() < RISK_MIN_SAMPLES {
        missing.push(RISK_SAMPLES_MISSING.to_string());
    }

    let (metrics, stress) = statistics(&returns, summary.total_value)?;

    let allocation = allocation_report(store, as_of, base)?;
    let mut concentration = Vec::new();
    for dimension in &allocation.dimensions {
        if !matches!(dimension.key, "issuer" | "sector" | "currency") {
            continue;
        }
        let hhi = dimension.slices.iter().fold(Decimal::ZERO, |sum, slice| {
            sum + slice.weight * slice.weight
        });
        let effective = if hhi.is_zero() {
            Decimal::ZERO
        } else {
            (Decimal::ONE / hhi).round_dp(2)
        };
        let top: Vec<AllocationShare> = dimension.slices.iter().take(3).cloned().collect();
        let warning = dimension
            .slices
            .first()
            .map(|slice| slice.weight.to_f64().unwrap_or(0.0) > RISK_CONCENTRATION_WARN)
            .unwrap_or(false);
        concentration.push(RiskConcentration {
            key: dimension.key,
            label: dimension.label,
            top,
            hhi,
            effective,
            warning,
        });
    }
    if allocation.empty {
        missing.push(
            "Nessuna posizione valorizzata: la concentrazione per emittente, settore e valuta non è calcolata."
                .to_string(),
        );
    }

    let empty = summary.total_value.is_zero() && series.is_empty();
    Ok(MarketRiskReport {
        as_of,
        base,
        value: summary.total_value,
        metrics,
        stress,
        series,
        concentration,
        missing,
        empty,
        rule: RISK_RULE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, Lot, PricePoint, Security, SecurityKind};

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn store_with_history() -> Store {
        let mut store = Store::in_memory(SecretKey::from_bytes([83_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let mut etf = Security::new("ETF rischio", SecurityKind::Etf, Currency::EUR);
        etf.asset_class = Some("Azioni".into());
        etf.sector = Some("Diversificato".into());
        etf.issuer = Some("Fondo unico".into());
        store.insert_security(&etf).unwrap();
        store
            .insert_lot(&Lot::new(
                etf.id,
                broker.id,
                Decimal::from(100),
                Decimal::from(100),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        // Prezzi di fine mese: rialzo, storno e ripresa, tutti valori reali.
        let prices = [
            (date(2026, 1, 31), 100),
            (date(2026, 2, 28), 110),
            (date(2026, 3, 31), 99),
            (date(2026, 4, 30), 105),
            (date(2026, 5, 31), 96),
            (date(2026, 6, 30), 108),
            (date(2026, 7, 31), 112),
            (date(2026, 8, 31), 104),
            (date(2026, 9, 30), 118),
            (date(2026, 10, 31), 121),
            (date(2026, 11, 30), 117),
        ];
        for (on, value) in prices {
            store
                .upsert_price(&PricePoint {
                    security_id: etf.id,
                    on,
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "manuale".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        store
    }

    #[test]
    fn il_rischio_usa_i_rendimenti_mensili_del_motore() {
        let store = store_with_history();
        let report = market_risk(&store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!report.empty);
        assert_eq!(report.value.minor(), 1_170_000);
        // Gennaio non ha un valore precedente da confrontare: i campioni partono
        // da febbraio.
        assert_eq!(report.metrics.samples, 10);
        let volatility = report.metrics.volatility.expect("volatilità");
        assert!(volatility > Decimal::ZERO);
        let drawdown = report.metrics.max_drawdown.expect("drawdown");
        assert!(drawdown < Decimal::ZERO, "drawdown atteso negativo");
        let var95 = report.metrics.var95.expect("var");
        assert!(var95 < Decimal::ZERO, "il VaR è un rendimento negativo");
        let cvar = report.metrics.cvar95.expect("cvar");
        assert!(cvar <= var95, "il CVaR sta nella coda peggiore");
        assert!(report.metrics.sharpe.is_some());
        let stress = report.stress.worst_month_loss.expect("perdita mese");
        assert!(stress.minor() > 0, "la perdita è un importo positivo");
        // Il mese peggiore è marzo (110 → 99): circa −10%, come frazione.
        let worst = report.metrics.worst_month.expect("peggior mese");
        assert!(worst < Decimal::new(-9, 2) && worst > Decimal::new(-11, 2));
        // La perdita in euro è la frazione applicata al valore: 117.000 × 10%.
        let stress_month = report.stress.worst_month_loss.expect("perdita mese");
        assert_eq!(stress_month.minor(), 1_170_000 / 10);
        // Concentrazione: un solo emittente porta il 100% della quota.
        let issuer = report
            .concentration
            .iter()
            .find(|dimension| dimension.key == "issuer")
            .expect("emittente");
        assert!(issuer.warning);
        assert_eq!(issuer.top.len(), 1);
        assert_eq!(issuer.effective, Decimal::ONE);
    }

    #[test]
    fn archivio_vuoto_dichiara_il_rischio_non_calcolabile() {
        let store = Store::in_memory(SecretKey::from_bytes([84_u8; 32])).unwrap();
        let report = market_risk(&store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(report.empty);
        assert_eq!(report.metrics.samples, 0);
        assert!(report.metrics.volatility.is_none());
        assert!(report.series.is_empty());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Meno di 6 mesi")));
    }
}
