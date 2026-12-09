//! Obbligazioni e scala obbligazionaria (bond ladder).
//!
//! Formule pure, senza banca dati né rete, derivate dal motore Omnia Finance e
//! documentate qui per essere verificabili:
//! - cedole staccate a ritroso dalla scadenza con frequenza dichiarata;
//! - prezzo tel quel = Σ flusso / (1 + ytm/frequenza)^(anni × frequenza);
//! - anni ACT/ACT (giorni effettivi / giorni dell'anno civile);
//! - rateo lineare sul periodo cedolare corrente;
//! - duration di Macaulay, duration modificata, convexity numerica e DV01.
//!
//! Le imposte non sono calcolate: non esiste ancora una regola fiscale
//! verificata (M3-06). La scala è quindi sempre al lordo delle imposte.

use chrono::{Datelike, Months, NaiveDate};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use thiserror::Error;

/// Errore del motore obbligazionario.
#[derive(Debug, Error)]
pub enum BondError {
    #[error("parametro non valido: {0}")]
    Invalid(String),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
}

/// Una posizione della scala. Gli importi sono nella valuta base dell'API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BondPosition {
    pub name: String,
    pub isin: Option<String>,
    /// Nominale posseduto, non il numero di quote.
    pub nominal: Decimal,
    /// Prezzo di carico per 100 di nominale.
    pub purchase_price_per_100: Decimal,
    /// Tasso cedolare annuo decimale (0,035 = 3,5 %).
    pub coupon_rate: Decimal,
    /// Cedole per anno; 0 indica uno zero-coupon.
    pub frequency: u32,
    /// Rendimento effettivo annuo decimale usato per la valutazione.
    pub ytm: Decimal,
    pub maturity: NaiveDate,
}

/// Flusso contrattuale della scala.
#[derive(Debug, Clone, PartialEq)]
pub struct BondCashFlow {
    pub on: NaiveDate,
    pub amount: Decimal,
    #[allow(dead_code)]
    pub years: f64,
}

/// Riga della scala già calcolata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BondLadderRow {
    pub name: String,
    pub isin: Option<String>,
    pub maturity: NaiveDate,
    pub nominal: Money,
    pub book_value: Money,
    pub market_value: Money,
    pub clean_market_value: Money,
    pub accrued_interest: Money,
    pub market_value_after_shock: Money,
    pub pnl_vs_book: Money,
    pub pnl_vs_book_percent: Decimal,
    pub shock_change_percent: Decimal,
    pub macaulay_duration: Decimal,
    pub modified_duration: Decimal,
}

/// Scalino annuale della scala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BondLadderRung {
    pub year: i32,
    pub positions: u32,
    pub nominal: Money,
    pub market_value: Money,
    pub nominal_share: Decimal,
}

/// Diagnostica strutturale: una scala non è solo una lista di titoli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BondLadderDiagnostics {
    pub rungs: Vec<BondLadderRung>,
    pub first_maturity_year: Option<i32>,
    pub last_maturity_year: Option<i32>,
    pub missing_years: Vec<i32>,
    pub crowded_years: Vec<i32>,
    pub largest_rung_share: Decimal,
    pub uniformity: Decimal,
    pub average_spacing_months: Option<Decimal>,
    pub average_rung_nominal: Money,
    pub matured_positions: u32,
    pub forward_annual_coupon_income: Money,
    pub warnings: Vec<String>,
}

/// Risultato completo dell'analisi della scala, al lordo delle imposte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BondLadderAnalysis {
    pub rows: Vec<BondLadderRow>,
    pub nominal_total: Money,
    pub book_value_total: Money,
    pub market_value_total: Money,
    pub monthly_coupon_income: Money,
    pub forward_annual_coupon_income: Money,
    pub weighted_duration: Decimal,
    pub weighted_modified_duration: Decimal,
    pub weighted_convexity: Decimal,
    pub dv01: Money,
    pub diagnostics: BondLadderDiagnostics,
}

fn invalid(message: impl Into<String>) -> BondError {
    BondError::Invalid(message.into())
}

fn as_f64(value: Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

fn rounded_money(value: f64, currency: Currency) -> Result<Money, BondError> {
    let decimal = Decimal::from_f64_retain(value)
        .unwrap_or_default()
        .round_dp(2);
    Ok(Money::from_major(
        decimal,
        currency,
        RoundingPolicy::HalfEven,
    )?)
}

fn rounded_rate(value: f64) -> Decimal {
    Decimal::from_f64_retain(value)
        .unwrap_or_default()
        .round_dp(6)
}

fn add_months(date: NaiveDate, months: i32) -> Option<NaiveDate> {
    if months >= 0 {
        date.checked_add_months(Months::new(months.unsigned_abs()))
    } else {
        date.checked_sub_months(Months::new(months.unsigned_abs()))
    }
}

fn days_in_year(year: i32) -> f64 {
    if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
        366.0
    } else {
        365.0
    }
}

/// Frazione d'anno ACT/ACT: somma dei giorni di ogni anno divisi per la durata
/// dell'anno civile. È la convenzione usata dal motore di origine.
fn year_fraction(start: NaiveDate, end: NaiveDate) -> f64 {
    if end <= start {
        return 0.0;
    }
    let mut cursor = start;
    let mut total = 0.0;
    while cursor < end {
        let next_year = NaiveDate::from_ymd_opt(cursor.year() + 1, 1, 1).unwrap_or(end);
        let segment_end = end.min(next_year);
        total += (segment_end - cursor).num_days() as f64 / days_in_year(cursor.year());
        cursor = segment_end;
    }
    total
}

/// Frazione del periodo cedolare corrente già maturata (0..1).
fn accrued_fraction(position: &BondPosition, settlement: NaiveDate) -> f64 {
    if position.coupon_rate <= Decimal::ZERO
        || position.frequency == 0
        || position.maturity <= settlement
    {
        return 0.0;
    }
    let months_step = (12 / position.frequency.max(1)) as i32;
    let mut next = position.maturity;
    for _ in 0..600 {
        let Some(previous) = add_months(next, -months_step.max(1)) else {
            return 0.0;
        };
        if previous <= settlement {
            let period_days = (next - previous).num_days() as f64;
            let elapsed_days = (settlement - previous).num_days() as f64;
            if period_days <= 0.0 {
                return 0.0;
            }
            return (elapsed_days / period_days).clamp(0.0, 1.0);
        }
        next = previous;
    }
    0.0
}

/// Flussi contrattuali dalla data di regolamento alla scadenza.
pub fn bond_cash_flows(
    position: &BondPosition,
    settlement: NaiveDate,
) -> Result<Vec<BondCashFlow>, BondError> {
    if position.nominal <= Decimal::ZERO {
        return Err(invalid("il nominale deve essere positivo"));
    }
    if position.maturity <= settlement {
        return Ok(Vec::new());
    }
    if position.coupon_rate < Decimal::ZERO {
        return Err(invalid("il tasso cedolare non può essere negativo"));
    }
    let mut flows = Vec::new();
    if position.coupon_rate.is_zero() || position.frequency == 0 {
        flows.push(BondCashFlow {
            on: position.maturity,
            amount: position.nominal,
            years: year_fraction(settlement, position.maturity),
        });
        return Ok(flows);
    }

    let frequency = position.frequency.max(1);
    let months_step = (12 / frequency).max(1) as i32;
    let coupon = position.nominal * position.coupon_rate / Decimal::from(frequency);
    let mut current = position.maturity;
    for _ in 0..600 {
        if current <= settlement {
            break;
        }
        let is_maturity = current == position.maturity;
        flows.push(BondCashFlow {
            on: current,
            amount: coupon
                + if is_maturity {
                    position.nominal
                } else {
                    Decimal::ZERO
                },
            years: year_fraction(settlement, current),
        });
        let Some(previous) = add_months(current, -months_step) else {
            break;
        };
        current = previous;
    }
    flows.sort_by_key(|flow| flow.on);
    Ok(flows)
}

/// Interessi maturati sull'intero nominale alla data di regolamento.
pub fn accrued_interest(
    position: &BondPosition,
    settlement: NaiveDate,
) -> Result<Decimal, BondError> {
    if position.coupon_rate <= Decimal::ZERO
        || position.frequency == 0
        || position.maturity <= settlement
    {
        return Ok(Decimal::ZERO);
    }
    let fraction =
        Decimal::from_f64_retain(accrued_fraction(position, settlement)).unwrap_or_default();
    let coupon = position.nominal * position.coupon_rate / Decimal::from(position.frequency);
    Ok(coupon * fraction)
}

fn price_f64(position: &BondPosition, settlement: NaiveDate) -> Result<f64, BondError> {
    if position.ytm <= Decimal::from(-1) {
        return Err(invalid("il rendimento deve essere maggiore di -100%"));
    }
    let frequency = position.frequency.max(1) as f64;
    let base = 1.0 + as_f64(position.ytm) / frequency;
    if base <= 0.0 {
        return Err(invalid("rendimento fuori dominio"));
    }
    let mut total = 0.0;
    for flow in bond_cash_flows(position, settlement)? {
        total += as_f64(flow.amount) / base.powf(flow.years * frequency);
    }
    Ok(total)
}

/// Rendimento effettivo a scadenza (YTM) annuo decimale, risolto dal prezzo
/// secco per 100 di nominale. Usa la stessa convenzione ACT/ACT e la stessa
/// frequenza cedolare del resto del motore.
pub fn yield_to_maturity(
    clean_price_per_100: Decimal,
    coupon_rate: Decimal,
    frequency: u32,
    maturity: NaiveDate,
    settlement: NaiveDate,
) -> Result<Decimal, BondError> {
    if clean_price_per_100 <= Decimal::ZERO {
        return Err(invalid("il prezzo deve essere positivo"));
    }
    if maturity <= settlement {
        return Err(invalid("la scadenza deve essere successiva al regolamento"));
    }
    if coupon_rate < Decimal::ZERO {
        return Err(invalid("il tasso cedolare non può essere negativo"));
    }
    let frequency = frequency.max(1);
    let accrued = Decimal::from_f64_retain(accrued_fraction(
        &BondPosition {
            name: "YTM".into(),
            isin: None,
            nominal: Decimal::from(100),
            purchase_price_per_100: clean_price_per_100,
            coupon_rate,
            frequency,
            ytm: Decimal::ZERO,
            maturity,
        },
        settlement,
    ))
    .unwrap_or_default()
        * Decimal::from(100)
        * coupon_rate
        / Decimal::from(frequency);
    let target_dirty = clean_price_per_100 + accrued;

    let mut position = BondPosition {
        name: "YTM".into(),
        isin: None,
        nominal: Decimal::from(100),
        purchase_price_per_100: clean_price_per_100,
        coupon_rate,
        frequency,
        ytm: Decimal::ZERO,
        maturity,
    };
    // Il prezzo tel quel è monotono decrescente nel rendimento: la bisezione
    // converge senza dipendere da una stima iniziale.
    let mut low = -0.99_f64;
    let mut high = 1.0_f64;
    for _ in 0..160 {
        let middle = (low + high) / 2.0;
        position.ytm = Decimal::from_f64_retain(middle).unwrap_or_default();
        let price = price_f64(&position, settlement)?;
        if price > as_f64(target_dirty) {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(Decimal::from_f64_retain((low + high) / 2.0)
        .unwrap_or_default()
        .round_dp(8))
}

/// Prezzo tel quel dell'intero nominale, nella valuta indicata.
pub fn dirty_price(
    position: &BondPosition,
    settlement: NaiveDate,
    currency: Currency,
) -> Result<Money, BondError> {
    rounded_money(price_f64(position, settlement)?, currency)
}

/// Prezzo tel quel meno il rateo: è il corso secco dell'intero nominale.
pub fn clean_price(
    position: &BondPosition,
    settlement: NaiveDate,
    currency: Currency,
) -> Result<Money, BondError> {
    let dirty = price_f64(position, settlement)?;
    let accrued = accrued_interest(position, settlement)?;
    rounded_money(dirty - as_f64(accrued), currency)
}

/// Duration di Macaulay in anni.
pub fn macaulay_duration(
    position: &BondPosition,
    settlement: NaiveDate,
) -> Result<Decimal, BondError> {
    let price = price_f64(position, settlement)?;
    if price <= 0.0 {
        return Ok(Decimal::ZERO);
    }
    let frequency = position.frequency.max(1) as f64;
    let base = 1.0 + as_f64(position.ytm) / frequency;
    let mut weighted = 0.0;
    for flow in bond_cash_flows(position, settlement)? {
        let present = as_f64(flow.amount) / base.powf(flow.years * frequency);
        weighted += flow.years * present;
    }
    Ok(rounded_rate(weighted / price))
}

/// Duration modificata: Macaulay / (1 + ytm/frequenza).
pub fn modified_duration(
    position: &BondPosition,
    settlement: NaiveDate,
) -> Result<Decimal, BondError> {
    let frequency = position.frequency.max(1) as f64;
    let divisor = 1.0 + as_f64(position.ytm) / frequency;
    if divisor <= 0.0 {
        return Ok(Decimal::ZERO);
    }
    Ok(rounded_rate(
        as_f64(macaulay_duration(position, settlement)?) / divisor,
    ))
}

/// Convexity numerica, coerente con il prezzo tel quel.
pub fn convexity(position: &BondPosition, settlement: NaiveDate) -> Result<Decimal, BondError> {
    const BUMP: f64 = 0.0001;
    let base = price_f64(position, settlement)?;
    if base <= 0.0 || as_f64(position.ytm) - BUMP <= -1.0 {
        return Ok(Decimal::ZERO);
    }
    let mut up = position.clone();
    up.ytm += Decimal::from_f64_retain(BUMP).unwrap_or_default();
    let mut down = position.clone();
    down.ytm -= Decimal::from_f64_retain(BUMP).unwrap_or_default();
    let changed = (price_f64(&up, settlement)? - 2.0 * base + price_f64(&down, settlement)?)
        / (base * BUMP * BUMP);
    Ok(rounded_rate(changed))
}

/// Variazione di valore per un movimento di +1 punto base.
pub fn dv01(position: &BondPosition, settlement: NaiveDate) -> Result<Money, BondError> {
    const BUMP: f64 = 0.0001;
    if as_f64(position.ytm) - BUMP <= -1.0 || position.maturity <= settlement {
        return Ok(Money::zero(Currency::EUR));
    }
    let mut up = position.clone();
    up.ytm += Decimal::from_f64_retain(BUMP).unwrap_or_default();
    let mut down = position.clone();
    down.ytm -= Decimal::from_f64_retain(BUMP).unwrap_or_default();
    let value = (price_f64(&down, settlement)? - price_f64(&up, settlement)?) / 2.0;
    rounded_money(value, Currency::EUR)
}

fn book_value(position: &BondPosition) -> f64 {
    as_f64(position.nominal) * as_f64(position.purchase_price_per_100) / 100.0
}

fn annual_coupon(position: &BondPosition) -> f64 {
    as_f64(position.nominal) * as_f64(position.coupon_rate)
}

fn validate(position: &BondPosition) -> Result<(), BondError> {
    if position.name.trim().is_empty() {
        return Err(invalid("ogni titolo deve avere un nome"));
    }
    if position.nominal <= Decimal::ZERO {
        return Err(invalid("il nominale deve essere positivo"));
    }
    if position.purchase_price_per_100 <= Decimal::ZERO {
        return Err(invalid("il prezzo di carico deve essere positivo"));
    }
    if position.coupon_rate < Decimal::ZERO {
        return Err(invalid("il tasso cedolare non può essere negativo"));
    }
    if position.frequency > 12 {
        return Err(invalid("la frequenza cedolare non può superare 12"));
    }
    if position.ytm <= Decimal::from(-1) {
        return Err(invalid("il rendimento deve essere maggiore di -100%"));
    }
    Ok(())
}

/// Analizza la scala a una data di valutazione, con uno shock di tasso in punti base.
pub fn analyze_bond_ladder(
    positions: &[BondPosition],
    settlement: NaiveDate,
    currency: Currency,
    shock_bp: u32,
) -> Result<BondLadderAnalysis, BondError> {
    if shock_bp > 10_000 {
        return Err(invalid("lo shock non può superare 10.000 punti base"));
    }
    for position in positions {
        validate(position)?;
    }
    let shock = Decimal::from(shock_bp) / Decimal::from(10_000);
    let mut ordered = positions.to_vec();
    ordered.sort_by_key(|position| position.maturity);

    let mut rows = Vec::with_capacity(ordered.len());
    for position in &ordered {
        let market = price_f64(position, settlement)?;
        let mut shocked = position.clone();
        shocked.ytm += shock;
        let after_shock = if position.maturity <= settlement {
            market
        } else {
            price_f64(&shocked, settlement)?
        };
        let accrued = as_f64(accrued_interest(position, settlement)?);
        let book = book_value(position);
        let pnl = market - book;
        rows.push(BondLadderRow {
            name: position.name.clone(),
            isin: position.isin.clone(),
            maturity: position.maturity,
            nominal: Money::from_major(position.nominal, currency, RoundingPolicy::HalfEven)?,
            book_value: rounded_money(book, currency)?,
            market_value: rounded_money(market, currency)?,
            clean_market_value: rounded_money(market - accrued, currency)?,
            accrued_interest: rounded_money(accrued, currency)?,
            market_value_after_shock: rounded_money(after_shock, currency)?,
            pnl_vs_book: rounded_money(pnl, currency)?,
            pnl_vs_book_percent: if book > 0.0 {
                rounded_rate(pnl / book)
            } else {
                Decimal::ZERO
            },
            shock_change_percent: if market > 0.0 {
                rounded_rate((after_shock - market) / market)
            } else {
                Decimal::ZERO
            },
            macaulay_duration: macaulay_duration(position, settlement)?,
            modified_duration: modified_duration(position, settlement)?,
        });
    }

    let nominal_total: f64 = ordered
        .iter()
        .map(|position| as_f64(position.nominal))
        .sum();
    let book_total: f64 = ordered.iter().map(book_value).sum();
    let market_total: f64 = rows
        .iter()
        .map(|row| as_f64(row.market_value.to_decimal()))
        .sum();
    let alive: Vec<&BondPosition> = ordered
        .iter()
        .filter(|position| position.maturity > settlement)
        .collect();
    let monthly_coupon: f64 = alive
        .iter()
        .map(|position| annual_coupon(position) / 12.0)
        .sum();
    let forward_coupon: f64 = alive.iter().map(|position| annual_coupon(position)).sum();

    let weighted = |values: Vec<f64>| -> f64 {
        if market_total <= 0.0 {
            return 0.0;
        }
        rows.iter()
            .zip(values)
            .map(|(row, value)| as_f64(row.market_value.to_decimal()) * value)
            .sum::<f64>()
            / market_total
    };
    let weighted_duration = weighted(
        ordered
            .iter()
            .map(|position| as_f64(macaulay_duration(position, settlement).unwrap_or_default()))
            .collect(),
    );
    let weighted_modified = weighted(
        ordered
            .iter()
            .map(|position| as_f64(modified_duration(position, settlement).unwrap_or_default()))
            .collect(),
    );
    let weighted_convexity = weighted(
        ordered
            .iter()
            .map(|position| as_f64(convexity(position, settlement).unwrap_or_default()))
            .collect(),
    );
    let total_dv01 = ordered.iter().try_fold(0.0, |sum, position| {
        Ok::<f64, BondError>(sum + as_f64(dv01(position, settlement)?.to_decimal()))
    })?;

    let diagnostics =
        ladder_diagnostics(&ordered, settlement, currency, market_total, forward_coupon)?;

    Ok(BondLadderAnalysis {
        rows,
        nominal_total: rounded_money(nominal_total, currency)?,
        book_value_total: rounded_money(book_total, currency)?,
        market_value_total: rounded_money(market_total, currency)?,
        monthly_coupon_income: rounded_money(monthly_coupon, currency)?,
        forward_annual_coupon_income: rounded_money(forward_coupon, currency)?,
        weighted_duration: rounded_rate(weighted_duration),
        weighted_modified_duration: rounded_rate(weighted_modified),
        weighted_convexity: rounded_rate(weighted_convexity),
        dv01: rounded_money(total_dv01, currency)?,
        diagnostics,
    })
}

fn ladder_diagnostics(
    positions: &[BondPosition],
    settlement: NaiveDate,
    currency: Currency,
    _market_total: f64,
    forward_coupon: f64,
) -> Result<BondLadderDiagnostics, BondError> {
    let mut warnings = Vec::new();
    if positions.is_empty() {
        return Ok(BondLadderDiagnostics {
            rungs: Vec::new(),
            first_maturity_year: None,
            last_maturity_year: None,
            missing_years: Vec::new(),
            crowded_years: Vec::new(),
            largest_rung_share: Decimal::ZERO,
            uniformity: Decimal::ZERO,
            average_spacing_months: None,
            average_rung_nominal: Money::zero(currency),
            matured_positions: 0,
            forward_annual_coupon_income: Money::zero(currency),
            warnings: vec!["Nessun titolo in scala".into()],
        });
    }

    let matured: Vec<&BondPosition> = positions
        .iter()
        .filter(|position| position.maturity <= settlement)
        .collect();
    let alive: Vec<&BondPosition> = positions
        .iter()
        .filter(|position| position.maturity > settlement)
        .collect();
    if !matured.is_empty() {
        warnings.push(format!(
            "{} titol{} già scadut{} e non genera più flussi",
            matured.len(),
            if matured.len() == 1 { "o è" } else { "i sono" },
            if matured.len() == 1 { "o" } else { "i" }
        ));
    }
    if alive.is_empty() {
        warnings.push("Nessun titolo residuo: la scala è esaurita".into());
    }

    let mut by_year: BTreeMap<i32, Vec<&BondPosition>> = BTreeMap::new();
    for position in &alive {
        by_year
            .entry(position.maturity.year())
            .or_default()
            .push(*position);
    }
    let years: Vec<i32> = by_year.keys().copied().collect();
    let alive_nominal: f64 = alive.iter().map(|position| as_f64(position.nominal)).sum();
    let mut rungs = Vec::new();
    for year in &years {
        let bucket = by_year.get(year).cloned().unwrap_or_default();
        let nominal: f64 = bucket.iter().map(|position| as_f64(position.nominal)).sum();
        let market_value: f64 = bucket
            .iter()
            .map(|position| price_f64(position, settlement).unwrap_or_default())
            .sum();
        rungs.push(BondLadderRung {
            year: *year,
            positions: bucket.len() as u32,
            nominal: rounded_money(nominal, currency)?,
            market_value: rounded_money(market_value, currency)?,
            nominal_share: if alive_nominal > 0.0 {
                rounded_rate(nominal / alive_nominal)
            } else {
                Decimal::ZERO
            },
        });
    }

    let mut missing_years = Vec::new();
    if let (Some(first), Some(last)) = (years.first(), years.last()) {
        for year in *first..=*last {
            if !by_year.contains_key(&year) {
                missing_years.push(year);
            }
        }
        if !missing_years.is_empty() {
            warnings.push(format!(
                "Anni scoperti nella scala: {}",
                missing_years
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let crowded_years: Vec<i32> = years
        .iter()
        .filter(|year| by_year.get(year).map(Vec::len).unwrap_or(0) > 1)
        .copied()
        .collect();
    for year in &crowded_years {
        warnings.push(format!(
            "{} titoli scadono nel {}: concentrazione sullo stesso scalino",
            by_year.get(year).map(Vec::len).unwrap_or(0),
            year
        ));
    }

    let average_rung_nominal = if years.is_empty() {
        0.0
    } else {
        alive_nominal / years.len() as f64
    };
    let largest_rung_share = rungs
        .iter()
        .map(|rung| as_f64(rung.nominal_share))
        .fold(0.0, f64::max);
    if years.len() > 1 && largest_rung_share > 1.0 / 3.0 {
        warnings.push(format!(
            "Uno scalino pesa il {:.1}% del nominale: distribuzione sbilanciata",
            largest_rung_share * 100.0
        ));
    }
    let uniformity = if years.len() > 1 && alive_nominal > 0.0 {
        let deviation: f64 = rungs
            .iter()
            .map(|rung| (as_f64(rung.nominal.to_decimal()) - average_rung_nominal).abs())
            .sum();
        (1.0 - deviation / alive_nominal).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let mut dates: Vec<NaiveDate> = alive.iter().map(|position| position.maturity).collect();
    dates.sort_unstable();
    let average_spacing_months = if dates.len() > 1 {
        let total_months = (dates[dates.len() - 1] - dates[0]).num_days() as f64 / 30.4375;
        let spacing = total_months / (dates.len() - 1) as f64;
        if spacing > 18.0 {
            warnings.push(format!(
                "Spaziatura media fra le scadenze di {spacing:.1} mesi: la scala è rada"
            ));
        }
        Some(rounded_rate(spacing))
    } else {
        None
    };
    if !alive.is_empty() && forward_coupon <= 0.0 {
        warnings.push(
            "Nessun flusso cedolare prospettico: la scala non produce reddito periodico".into(),
        );
    }

    Ok(BondLadderDiagnostics {
        rungs,
        first_maturity_year: years.first().copied(),
        last_maturity_year: years.last().copied(),
        missing_years,
        crowded_years,
        largest_rung_share: rounded_rate(largest_rung_share),
        uniformity: rounded_rate(uniformity),
        average_spacing_months,
        average_rung_nominal: rounded_money(average_rung_nominal, currency)?,
        matured_positions: matured.len() as u32,
        forward_annual_coupon_income: rounded_money(forward_coupon, currency)?,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn position(ytm: &str, coupon: &str, maturity: NaiveDate) -> BondPosition {
        BondPosition {
            name: "BTP test".into(),
            isin: None,
            nominal: Decimal::from(1000),
            purchase_price_per_100: Decimal::from(100),
            coupon_rate: Decimal::from_str(coupon).unwrap(),
            frequency: 1,
            ytm: Decimal::from_str(ytm).unwrap(),
            maturity,
        }
    }

    #[test]
    fn par_bond_prices_at_par() {
        let bond = position("0.05", "0.05", date(2027, 1, 1));
        let price = price_f64(&bond, date(2026, 1, 1)).unwrap();
        assert!((price - 1000.0).abs() < 0.01, "prezzo {price}");
    }

    #[test]
    fn zero_coupon_has_one_flow_and_positive_duration() {
        let bond = BondPosition {
            coupon_rate: Decimal::ZERO,
            ..position("0.04", "0", date(2028, 1, 1))
        };
        let flows = bond_cash_flows(&bond, date(2026, 1, 1)).unwrap();
        assert_eq!(flows.len(), 1);
        assert_eq!(flows[0].amount, Decimal::from(1000));
        assert!(macaulay_duration(&bond, date(2026, 1, 1)).unwrap() > Decimal::ONE);
    }

    #[test]
    fn accrued_interest_is_linear_in_current_period() {
        let bond = position("0.03", "0.04", date(2028, 1, 1));
        let accrued = accrued_interest(&bond, date(2027, 7, 2)).unwrap();
        assert!(accrued > Decimal::ZERO);
        assert!(accrued < Decimal::from(40));
    }

    #[test]
    fn ytm_solves_the_clean_price() {
        let maturity = date(2036, 1, 1);
        let settlement = date(2026, 1, 1);
        let coupon = Decimal::from_str("0.04").unwrap();
        let ytm = Decimal::from_str("0.045").unwrap();
        let bond = BondPosition {
            nominal: Decimal::from(100),
            coupon_rate: coupon,
            frequency: 2,
            ytm,
            maturity,
            ..position("0.04", "0.04", maturity)
        };
        let dirty = price_f64(&bond, settlement).unwrap();
        let accrued = as_f64(accrued_interest(&bond, settlement).unwrap());
        let clean = Decimal::from_f64_retain(dirty - accrued).unwrap();
        let solved = yield_to_maturity(clean, coupon, 2, maturity, settlement).unwrap();
        assert!((solved - ytm).abs() < Decimal::from_str("0.0002").unwrap());
    }

    #[test]
    fn ladder_reports_rungs_and_gaps() {
        let positions = vec![
            position("0.03", "0.03", date(2028, 1, 1)),
            position("0.035", "0.035", date(2030, 1, 1)),
        ];
        let analysis =
            analyze_bond_ladder(&positions, date(2026, 1, 1), Currency::EUR, 100).unwrap();
        assert_eq!(analysis.rows.len(), 2);
        assert_eq!(analysis.diagnostics.rungs.len(), 2);
        assert_eq!(analysis.diagnostics.missing_years, vec![2029]);
        assert!(!analysis.diagnostics.warnings.is_empty());
        assert!(analysis.market_value_total.minor() > 0);
    }

    #[test]
    fn empty_ladder_is_explicit_not_an_error() {
        let analysis = analyze_bond_ladder(&[], date(2026, 1, 1), Currency::EUR, 100).unwrap();
        assert!(analysis.rows.is_empty());
        assert_eq!(
            analysis.diagnostics.warnings,
            vec!["Nessun titolo in scala"]
        );
    }
}
