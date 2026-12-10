//! Monte Carlo FIRE parametrico: accumulo, prelievi, pensione, buffer e imposte.
//!
//! Ogni anno simulato estrae due shock normali indipendenti e applica il
//! rendimento atteso e la volatilità scelti dall'utente alla quota azionaria e
//! a quella obbligazionaria. I rendimenti sono nominali; l'inflazione resta
//! un'assunzione costante dichiarata. Il prelievo avviene durante la fase FIRE
//! e cresce con l'inflazione; la pensione riduce il prelievo.
//!
//! I risultati sono riportati sia in euro nominali sia in euro di oggi
//! (deflazionati). Il rendimento atteso non è una promessa: la volatilità
//! produce una distribuzione di esiti, non un'unica traiettoria.
//! Tassa patrimoniale annua, commissione di prelievo, imposta sulla
//! plusvalenza e tassazione della pensione sono parametri espliciti, così si
//! possono simulare aliquote italiane o di altri paesi. Con `seed = 0` ogni
//! esecuzione genera un nuovo scenario; un seed esplicito rende il risultato
//! riproducibile. I risultati sono simulazioni, non previsioni.
//!
//! Aggiustamenti della linea della vita (PIA-8, `YearAdjustment` in
//! `lifeline.rs`): in accumulo il versamento dell'anno diventa
//! `versamento + delta reddito − delta spesa + delta capitale` (dopo il
//! rendimento); in fase FIRE il bisogno diventa
//! `max(0, spese + delta spesa − pensione − reddito_t)` con
//! `reddito_t = (versamento + spese) · fattore inflazione + delta reddito`
//! (il reddito base in FIRE è versamento + spese: ciò che si risparmia più
//! ciò che si spende). Senza aggiustamenti il comportamento è quello
//! storico: nessun reddito in fase FIRE. Gli aggiustamenti con anno fuori
//! orizzonte sono ignorati. Un versamento netto negativo in accumulo
//! (spesa superiore al reddito) riduce il portafoglio senza tassazione:
//! è un'uscita di cassa, non una vendita.

use crate::{lifeline::YearAdjustment, proportion_confidence_interval_95, PlanError};
use cifra_money::Money;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;

/// Parametri del simulatore FIRE.
#[derive(Debug, Clone, PartialEq)]
pub struct FireMonteCarloParams {
    pub current_age: u32,
    pub independence_age: u32,
    pub final_age: u32,
    pub initial_capital: Money,
    /// Versamento annuo in euro di oggi, durante l'accumulo.
    pub annual_contribution: Money,
    /// Spesa annua in euro di oggi.
    pub annual_expenses: Money,
    /// Pensione mensile in euro di oggi, da `pension_age`.
    pub pension_monthly: Money,
    pub pension_age: u32,
    /// Anni di spesa tenuti liquidi all'inizio della fase FIRE.
    pub buffer_years: f64,
    /// Quota azionaria del portafoglio (0..1).
    pub equity_share: f64,
    /// Quota del valore iniziale che rappresenta costo di carico (0..1).
    pub cost_basis_share: f64,
    /// Aliquota sulla plusvalenza realizzata (0,26 = 26%).
    pub capital_gain_tax: f64,
    /// Tassa patrimoniale annua sul portafoglio (0,002 = 0,2%).
    pub annual_wealth_tax: f64,
    /// Commissione applicata a ogni prelievo (0,002 = 0,2%).
    pub withdrawal_fee: f64,
    /// Tassazione della pensione (0,26 = 26%).
    pub pension_tax: f64,
    /// Inflazione annua attesa (0,02 = 2%).
    pub inflation: f64,
    /// Rendimento annuo atteso delle azioni (0,07 = 7%).
    pub expected_equity_return: f64,
    /// Volatilità annua delle azioni (0,15 = 15%).
    pub equity_volatility: f64,
    /// Rendimento annuo atteso delle obbligazioni (0,03 = 3%).
    pub expected_bond_return: f64,
    /// Volatilità annua delle obbligazioni (0,05 = 5%).
    pub bond_volatility: f64,
    /// Tasso di prelievo annuo usato per il numero FIRE (0,04 = 4%).
    pub withdrawal_rate: f64,
    pub scenarios: u32,
    /// Zero genera un nuovo seed a ogni esecuzione; un valore positivo rende
    /// il risultato riproducibile.
    pub seed: u64,
    /// Aggiustamenti annui della linea della vita (PIA-8), anno 1-based
    /// (1 = primo anno simulato). Vuoto = nessun evento: comportamento
    /// storico, nessuna regressione sui test esistenti.
    pub yearly_adjustments: Vec<YearAdjustment>,
}

/// Punto della traiettoria patrimoniale, in euro di oggi.
#[derive(Debug, Clone, PartialEq)]
pub struct FirePathPoint {
    pub age: u32,
    pub median: Money,
    pub p10: Money,
    pub p90: Money,
    /// Probabilità di essere ancora solventi a questa età.
    pub survival: f64,
}

/// Esito della simulazione FIRE.
#[derive(Debug, Clone, PartialEq)]
pub struct FireMonteCarloResult {
    pub success_probability: f64,
    pub success_rate_standard_error: f64,
    pub success_rate_ci95_low: f64,
    pub success_rate_ci95_high: f64,
    /// Capitale necessario oggi: spese annue / tasso di prelievo.
    pub fire_number: Money,
    /// Quota di scenari che raggiungono il numero FIRE entro l'età finale.
    pub fire_reached_probability: f64,
    /// Capitale finale nominale: potere d'acquisto futuro, non di oggi.
    pub p10_final_nominal: Money,
    pub p50_final_nominal: Money,
    pub p90_final_nominal: Money,
    pub p10_final: Money,
    pub p50_final: Money,
    pub p90_final: Money,
    /// Patrimonio all'indipendenza in euro nominali.
    pub p10_at_independence_nominal: Money,
    pub p50_at_independence_nominal: Money,
    pub p90_at_independence_nominal: Money,
    pub p10_at_independence: Money,
    pub p50_at_independence: Money,
    pub p90_at_independence: Money,
    /// Numero FIRE portato all'età di indipendenza con l'inflazione assunta.
    pub fire_number_nominal_at_independence: Money,
    /// Spese annue all'indipendenza diviso il capitale mediano nominale.
    pub implied_withdrawal_rate: Option<f64>,
    /// Prelievo mensile sostenibile al tasso scelto sul capitale mediano.
    pub sustainable_monthly_withdrawal: Money,
    /// Capitale necessario all'indipendenza per la spesa annua di allora.
    pub required_capital_at_independence: Money,
    /// Positivo se manca capitale, negativo se ne avanza.
    pub funding_gap: Money,
    /// Mediana degli anni necessari a raggiungere il numero FIRE, fra gli
    /// scenari che lo raggiungono.
    pub median_years_to_fire: Option<u32>,
    /// Età mediana di raggiungimento del numero FIRE.
    pub median_fire_age: Option<u32>,
    pub years_to_independence: u32,
    /// Età mediana di esaurimento fra le simulazioni fallite.
    pub median_depletion_age: Option<u32>,
    pub paths: Vec<FirePathPoint>,
    pub scenarios: u32,
    pub seed: u64,
}

fn random_seed() -> Result<u64, PlanError> {
    // 32 bit: il seed resta un intero esatto anche in JavaScript, così la UI
    // può mostrarlo e rimandarlo all'API per ripetere la stessa simulazione.
    let mut bytes = [0_u8; 4];
    getrandom::getrandom(&mut bytes)
        .map_err(|error| PlanError::Invalid(format!("seed casuale non disponibile: {error}")))?;
    let seed = u64::from(u32::from_le_bytes(bytes));
    Ok(if seed == 0 { 1 } else { seed })
}

/// Risolve il seed una sola volta: zero diventa un seed casuale a 32 bit,
/// un valore positivo resta invariato. Serve anche all'API per usare lo
/// stesso seed in tutte le composizioni della heatmap.
pub fn resolve_fire_seed(seed: u64) -> Result<u64, PlanError> {
    if seed == 0 {
        random_seed()
    } else {
        Ok(seed)
    }
}

fn portfolio_return(equity_share: f64, stock: f64, bond: f64) -> f64 {
    equity_share * stock + (1.0 - equity_share) * bond
}

/// Normale standard con Box-Muller, costruita sui bit di `ChaCha8`.
fn standard_normal(rng: &mut ChaCha8Rng) -> f64 {
    let u1 = (rng.next_u64() as f64 + 1.0) / (u64::MAX as f64 + 1.0);
    let u2 = (rng.next_u64() as f64 + 1.0) / (u64::MAX as f64 + 1.0);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn money_from_units(value: f64, currency: cifra_money::Currency) -> Result<Money, PlanError> {
    if !value.is_finite() {
        return Err(PlanError::Invalid("valore simulato non finito".into()));
    }
    let minor = (value * 100.0).round();
    if minor < i64::MIN as f64 || minor > i64::MAX as f64 {
        return Err(PlanError::Invalid(
            "valore simulato fuori intervallo".into(),
        ));
    }
    Ok(Money::from_minor(minor as i64, currency))
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

/// Simula il percorso FIRE con rendimenti parametrici e prelievi inflazionati.
#[allow(clippy::too_many_lines)]
pub fn monte_carlo_fire(params: &FireMonteCarloParams) -> Result<FireMonteCarloResult, PlanError> {
    if params.current_age >= params.final_age {
        return Err(PlanError::Invalid(
            "l'età finale deve superare quella corrente".into(),
        ));
    }
    if params.independence_age < params.current_age || params.independence_age >= params.final_age {
        return Err(PlanError::Invalid(
            "l'età di indipendenza deve essere compresa fra età corrente e finale".into(),
        ));
    }
    if params.scenarios < 2 {
        return Err(PlanError::EmptySimulation);
    }
    if !(0.0..=1.0).contains(&params.equity_share)
        || !(0.0..=1.0).contains(&params.cost_basis_share)
        || !(0.0..=1.0).contains(&params.capital_gain_tax)
        || !(0.0..=1.0).contains(&params.annual_wealth_tax)
        || !(0.0..=1.0).contains(&params.withdrawal_fee)
        || !(0.0..=1.0).contains(&params.pension_tax)
        || params.buffer_years < 0.0
        || params.buffer_years > 10.0
    {
        return Err(PlanError::Invalid(
            "quote, aliquote, commissione o buffer fuori intervallo".into(),
        ));
    }
    if !params.inflation.is_finite()
        || !params.withdrawal_rate.is_finite()
        || params.inflation <= -1.0
        || params.withdrawal_rate <= 0.0
        || params.withdrawal_rate > 1.0
    {
        return Err(PlanError::Invalid("inflazione o SWR non validi".into()));
    }
    if [
        params.expected_equity_return,
        params.equity_volatility,
        params.expected_bond_return,
        params.bond_volatility,
    ]
    .iter()
    .any(|value| !value.is_finite())
        || params.expected_equity_return <= -1.0
        || params.expected_bond_return <= -1.0
        || params.expected_equity_return > 1.0
        || params.expected_bond_return > 1.0
        || params.equity_volatility < 0.0
        || params.bond_volatility < 0.0
        || params.equity_volatility > 2.0
        || params.bond_volatility > 2.0
    {
        return Err(PlanError::Invalid(
            "rendimento atteso o volatilità fuori intervallo".into(),
        ));
    }
    if params.annual_expenses.minor() <= 0
        || params.initial_capital.minor() < 0
        || params.annual_contribution.minor() < 0
        || params.pension_monthly.minor() < 0
    {
        return Err(PlanError::Invalid(
            "capitale, spese, versamenti o pensione non validi".into(),
        ));
    }
    let years = (params.final_age - params.current_age) as usize;
    if years == 0 || years > 100 {
        return Err(PlanError::Invalid(
            "orizzonte FIRE non compreso fra 1 e 100 anni".into(),
        ));
    }

    let currency = params.initial_capital.currency();
    let independence_year = (params.independence_age - params.current_age) as usize;
    let fire_number_units = params.annual_expenses.minor() as f64 / 100.0 / params.withdrawal_rate;
    let fire_number = money_from_units(fire_number_units, currency)?;
    let effective_seed = resolve_fire_seed(params.seed)?;
    let mut rng = ChaCha8Rng::seed_from_u64(effective_seed);
    let mut finals = Vec::with_capacity(params.scenarios as usize);
    let mut finals_nominal = Vec::with_capacity(params.scenarios as usize);
    let mut at_independence = Vec::with_capacity(params.scenarios as usize);
    let mut at_independence_nominal = Vec::with_capacity(params.scenarios as usize);
    let mut reached_years = Vec::new();
    let mut depletion_ages = Vec::new();
    let mut paths = vec![Vec::with_capacity(params.scenarios as usize); years + 1];
    let mut alive_by_year = vec![0_u32; years + 1];

    for _ in 0..params.scenarios {
        let mut portfolio = params.initial_capital.minor() as f64 / 100.0;
        let mut basis = portfolio * params.cost_basis_share;
        let mut cash = 0.0_f64;
        let mut cash_basis = 0.0_f64;
        let mut inflation_cum = 1.0_f64;
        let mut depleted_at: Option<usize> = None;
        let mut current_at_independence = 0.0_f64;
        let mut current_at_independence_nominal = 0.0_f64;
        let mut reached_at = if portfolio >= fire_number_units {
            Some(0_usize)
        } else {
            None
        };

        alive_by_year[0] += 1;
        paths[0].push(portfolio.max(0.0));

        for year in 0..years {
            let age = params.current_age + year as u32;
            let stock = params.expected_equity_return
                + params.equity_volatility * standard_normal(&mut rng);
            let bond =
                params.expected_bond_return + params.bond_volatility * standard_normal(&mut rng);
            let nominal_return = portfolio_return(params.equity_share, stock, bond);
            portfolio *= (1.0 + nominal_return).max(0.0);
            let stamp = portfolio * params.annual_wealth_tax;
            portfolio = (portfolio - stamp).max(0.0);

            inflation_cum *= 1.0 + params.inflation;
            // Aggiustamento della linea della vita per l'anno simulato
            // (anno 1-based: l'anno 0 del ciclo è il primo anno del piano).
            let adjustment = params
                .yearly_adjustments
                .iter()
                .find(|item| item.year == year as u32 + 1);
            let delta = |value: Money| value.minor() as f64 / 100.0;
            if age < params.independence_age {
                let mut contribution =
                    params.annual_contribution.minor() as f64 / 100.0 * inflation_cum;
                if let Some(item) = adjustment {
                    contribution += delta(item.income_delta) - delta(item.spending_delta)
                        + delta(item.capital_delta);
                }
                portfolio += contribution;
                basis += contribution;
            } else {
                let expenses = params.annual_expenses.minor() as f64 / 100.0 * inflation_cum;
                let pension = if age >= params.pension_age {
                    params.pension_monthly.minor() as f64 / 100.0
                        * 12.0
                        * inflation_cum
                        * (1.0 - params.pension_tax)
                } else {
                    0.0
                };
                // Evento di capitale dell'anno: dopo il rendimento, prima
                // del prelievo (stesso ordine del deterministico, §2.2).
                if let Some(item) = adjustment {
                    let capital = delta(item.capital_delta);
                    portfolio = (portfolio + capital).max(0.0);
                    basis = (basis + capital).max(0.0);
                }
                let need = match adjustment {
                    Some(item) => {
                        // Reddito base in fase FIRE: versamento + spese
                        // (ciò che si risparmia più ciò che si spende),
                        // rivalutato, più il delta di reddito dell'anno.
                        let income = (params.annual_contribution.minor() as f64 / 100.0
                            + params.annual_expenses.minor() as f64 / 100.0)
                            * inflation_cum
                            + delta(item.income_delta);
                        let gross = expenses + delta(item.spending_delta) - pension - income;
                        if gross <= 0.0 {
                            // Il reddito supera la spesa: il surplus si
                            // accumula nel portafoglio, come nel
                            // deterministico (la pensione in eccedenza
                            // resta invece non accreditata, come nello
                            // storico del Monte Carlo).
                            let surplus = income - (expenses + delta(item.spending_delta));
                            if surplus > 0.0 {
                                portfolio += surplus;
                                basis += surplus;
                            }
                            0.0
                        } else {
                            gross
                        }
                    }
                    None => (expenses - pension).max(0.0),
                };
                if need > 0.0 && (portfolio > 0.0 || cash > 0.0) {
                    let basis_share = if portfolio > 0.0 {
                        (basis / portfolio).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let from_cash = need.min(cash);
                    if cash > 0.0 {
                        cash_basis = (cash_basis - from_cash * (cash_basis / cash)).max(0.0);
                    }
                    cash -= from_cash;
                    let remaining = need - from_cash;
                    if remaining > 0.0 {
                        let withdrawal = remaining.min(portfolio);
                        let gain = withdrawal * (1.0 - basis_share);
                        let tax = gain * params.capital_gain_tax;
                        let commission = withdrawal * params.withdrawal_fee;
                        let cost = withdrawal + tax + commission;
                        portfolio -= cost;
                        if portfolio < 0.0 {
                            portfolio = 0.0;
                        }
                        basis = (basis - withdrawal * basis_share).max(0.0);
                    }
                }
                // Buffer di liquidità: riservato all'inizio della fase FIRE e
                // ricostituito dopo il prelievo. Il trasferimento non genera
                // plusvalenza finché non viene venduto per spenderlo.
                let buffer_target = params.buffer_years * params.annual_expenses.minor() as f64
                    / 100.0
                    * inflation_cum;
                if cash < buffer_target && portfolio > 0.0 {
                    let move_to_cash = (buffer_target - cash).min(portfolio);
                    let moved_basis = if portfolio > 0.0 {
                        move_to_cash * (basis / portfolio).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    portfolio -= move_to_cash;
                    basis = (basis - moved_basis).max(0.0);
                    cash += move_to_cash;
                    cash_basis += moved_basis;
                }
            }
            let real = ((portfolio + cash) / inflation_cum).max(0.0);
            if reached_at.is_none() && real >= fire_number_units {
                reached_at = Some(year + 1);
            }
            if year + 1 == independence_year {
                current_at_independence = real;
                current_at_independence_nominal = portfolio + cash;
            }
            if portfolio + cash <= 0.0 && depleted_at.is_none() {
                depleted_at = Some(year + 1);
            }
            if depleted_at.is_none() {
                alive_by_year[year + 1] += 1;
            }
            paths[year + 1].push(real);
        }
        if let Some(year) = depleted_at {
            depletion_ages.push(params.current_age + year as u32);
        }
        if let Some(year) = reached_at {
            reached_years.push(year as u32);
        }
        finals.push((portfolio + cash) / inflation_cum);
        finals_nominal.push(portfolio + cash);
        if independence_year == 0 {
            current_at_independence = params.initial_capital.minor() as f64 / 100.0;
            current_at_independence_nominal = current_at_independence;
        }
        at_independence.push(current_at_independence);
        at_independence_nominal.push(current_at_independence_nominal);
    }

    finals.sort_by(f64::total_cmp);
    finals_nominal.sort_by(f64::total_cmp);
    at_independence.sort_by(f64::total_cmp);
    at_independence_nominal.sort_by(f64::total_cmp);
    let successful = finals.iter().filter(|value| **value > 0.0).count();
    let probability = successful as f64 / finals.len() as f64;
    let (standard_error, low, high) =
        proportion_confidence_interval_95(probability, params.scenarios);
    let median_at_independence = percentile(&at_independence, 0.50);
    let median_at_independence_nominal = percentile(&at_independence_nominal, 0.50);
    let required = fire_number;
    let median_money = money_from_units(median_at_independence, currency)?;
    let gap = required
        .checked_sub(median_money)
        .unwrap_or_else(|_| Money::zero(currency));
    let sustainable = money_from_units(
        median_at_independence * params.withdrawal_rate / 12.0,
        currency,
    )?;
    let inflation_at_independence = (1.0 + params.inflation).powi(independence_year as i32);
    let fire_number_nominal_at_independence =
        money_from_units(fire_number_units * inflation_at_independence, currency)?;
    let implied_withdrawal_rate = if median_at_independence_nominal > 0.0 {
        Some(
            params.annual_expenses.minor() as f64 / 100.0 * inflation_at_independence
                / median_at_independence_nominal,
        )
    } else {
        None
    };

    reached_years.sort_unstable();
    let fire_reached_probability = reached_years.len() as f64 / f64::from(params.scenarios);
    let median_years_to_fire = if reached_years.is_empty() {
        None
    } else {
        Some(reached_years[reached_years.len() / 2])
    };
    let median_fire_age = median_years_to_fire.map(|years| params.current_age + years);

    let mut points = Vec::with_capacity(years + 1);
    for (year, values) in paths.iter_mut().enumerate() {
        values.sort_by(f64::total_cmp);
        points.push(FirePathPoint {
            age: params.current_age + year as u32,
            median: money_from_units(percentile(values, 0.50), currency)?,
            p10: money_from_units(percentile(values, 0.10), currency)?,
            p90: money_from_units(percentile(values, 0.90), currency)?,
            survival: f64::from(alive_by_year[year]) / f64::from(params.scenarios),
        });
    }
    depletion_ages.sort_unstable();
    let median_depletion_age = if depletion_ages.is_empty() {
        None
    } else {
        Some(depletion_ages[depletion_ages.len() / 2])
    };

    Ok(FireMonteCarloResult {
        success_probability: probability,
        success_rate_standard_error: standard_error,
        success_rate_ci95_low: low,
        success_rate_ci95_high: high,
        fire_number,
        fire_reached_probability,
        p10_final_nominal: money_from_units(percentile(&finals_nominal, 0.10), currency)?,
        p50_final_nominal: money_from_units(percentile(&finals_nominal, 0.50), currency)?,
        p90_final_nominal: money_from_units(percentile(&finals_nominal, 0.90), currency)?,
        p10_final: money_from_units(percentile(&finals, 0.10), currency)?,
        p50_final: money_from_units(percentile(&finals, 0.50), currency)?,
        p90_final: money_from_units(percentile(&finals, 0.90), currency)?,
        p10_at_independence_nominal: money_from_units(
            percentile(&at_independence_nominal, 0.10),
            currency,
        )?,
        p50_at_independence_nominal: money_from_units(median_at_independence_nominal, currency)?,
        p90_at_independence_nominal: money_from_units(
            percentile(&at_independence_nominal, 0.90),
            currency,
        )?,
        p10_at_independence: money_from_units(percentile(&at_independence, 0.10), currency)?,
        p50_at_independence: median_money,
        p90_at_independence: money_from_units(percentile(&at_independence, 0.90), currency)?,
        fire_number_nominal_at_independence,
        implied_withdrawal_rate,
        sustainable_monthly_withdrawal: sustainable,
        required_capital_at_independence: required,
        funding_gap: gap,
        median_years_to_fire,
        median_fire_age,
        years_to_independence: independence_year as u32,
        median_depletion_age,
        paths: points,
        scenarios: params.scenarios,
        seed: effective_seed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;

    fn params() -> FireMonteCarloParams {
        FireMonteCarloParams {
            current_age: 40,
            independence_age: 60,
            final_age: 90,
            initial_capital: Money::from_minor(30_000_000, Currency::EUR),
            annual_contribution: Money::from_minor(1_200_000, Currency::EUR),
            annual_expenses: Money::from_minor(2_400_000, Currency::EUR),
            pension_monthly: Money::from_minor(120_000, Currency::EUR),
            pension_age: 67,
            buffer_years: 1.0,
            equity_share: 0.7,
            cost_basis_share: 0.8,
            capital_gain_tax: 0.26,
            annual_wealth_tax: 0.002,
            withdrawal_fee: 0.002,
            pension_tax: 0.0,
            inflation: 0.02,
            expected_equity_return: 0.07,
            equity_volatility: 0.15,
            expected_bond_return: 0.03,
            bond_volatility: 0.05,
            withdrawal_rate: 0.04,
            scenarios: 500,
            seed: 7,
            yearly_adjustments: Vec::new(),
        }
    }

    #[test]
    fn fire_simulation_is_reproducible() {
        let first = monte_carlo_fire(&params()).unwrap();
        let second = monte_carlo_fire(&params()).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.paths.len(), 51);
        assert!(first.success_probability >= 0.0 && first.success_probability <= 1.0);
        assert!(first.p10_final.minor() <= first.p50_final.minor());
        assert!(first.p50_final.minor() <= first.p90_final.minor());
        assert!(first.p50_final_nominal.minor() >= first.p50_final.minor());
        assert_eq!(first.paths.len(), 51);
        assert_eq!(first.paths.last().unwrap().age, 90);
        assert_eq!(first.fire_number.minor(), 60_000_000);
        assert!(first.implied_withdrawal_rate.is_some());
    }

    #[test]
    fn seed_zero_generates_a_fresh_scenario_each_time() {
        let mut random = params();
        random.seed = 0;
        let first = monte_carlo_fire(&random).unwrap();
        let second = monte_carlo_fire(&random).unwrap();
        assert_ne!(first.seed, 0);
        assert_ne!(second.seed, 0);
        assert!(first.seed <= u64::from(u32::MAX));
        assert!(second.seed <= u64::from(u32::MAX));
        assert_ne!(first.seed, second.seed);
        assert_ne!(first.p50_final, second.p50_final);
    }

    #[test]
    fn different_seeds_generate_different_scenarios() {
        let first = monte_carlo_fire(&params()).unwrap();
        let mut other = params();
        other.seed = 8;
        let second = monte_carlo_fire(&other).unwrap();
        assert_ne!(first.seed, second.seed);
        assert_ne!(first.p50_final, second.p50_final);
    }

    #[test]
    fn higher_taxes_cannot_increase_success() {
        let low = monte_carlo_fire(&params()).unwrap();
        let mut taxed = params();
        taxed.capital_gain_tax = 0.40;
        taxed.annual_wealth_tax = 0.01;
        taxed.withdrawal_fee = 0.01;
        let high = monte_carlo_fire(&taxed).unwrap();
        assert!(low.success_probability >= high.success_probability);
    }

    #[test]
    fn zero_taxes_leave_a_gross_scenario() {
        let taxed = monte_carlo_fire(&params()).unwrap();
        let mut gross = params();
        gross.capital_gain_tax = 0.0;
        gross.annual_wealth_tax = 0.0;
        gross.withdrawal_fee = 0.0;
        gross.pension_tax = 0.0;
        let result = monte_carlo_fire(&gross).unwrap();
        assert!(result.p50_final.minor() >= taxed.p50_final.minor());
        assert!(result.success_probability >= taxed.success_probability);
    }

    #[test]
    fn invalid_tax_rates_are_rejected() {
        let mut invalid = params();
        invalid.capital_gain_tax = 1.2;
        assert!(monte_carlo_fire(&invalid).is_err());
        let mut invalid = params();
        invalid.annual_wealth_tax = -0.1;
        assert!(monte_carlo_fire(&invalid).is_err());
        let mut invalid = params();
        invalid.withdrawal_fee = 1.1;
        assert!(monte_carlo_fire(&invalid).is_err());
        let mut invalid = params();
        invalid.pension_tax = 2.0;
        assert!(monte_carlo_fire(&invalid).is_err());
    }

    #[test]
    fn portfolio_return_blends_stocks_and_bonds_in_the_same_year() {
        assert!((portfolio_return(1.0, 0.10, 0.03) - 0.10).abs() < 1e-12);
        assert!((portfolio_return(0.0, 0.10, 0.03) - 0.03).abs() < 1e-12);
        assert!((portfolio_return(0.7, 0.10, 0.03) - 0.079).abs() < 1e-12);
    }

    #[test]
    fn more_capital_cannot_reduce_success() {
        let mut poor = params();
        poor.initial_capital = Money::from_minor(5_000_000, Currency::EUR);
        let mut rich = params();
        rich.initial_capital = Money::from_minor(90_000_000, Currency::EUR);
        let poor = monte_carlo_fire(&poor).unwrap();
        let rich = monte_carlo_fire(&rich).unwrap();
        assert!(rich.success_probability >= poor.success_probability);
        assert!(rich.p50_at_independence.minor() >= poor.p50_at_independence.minor());
    }

    #[test]
    fn spending_more_reduces_success() {
        let low = monte_carlo_fire(&params()).unwrap();
        let mut high_params = params();
        high_params.annual_expenses = Money::from_minor(8_000_000, Currency::EUR);
        let high = monte_carlo_fire(&high_params).unwrap();
        assert!(low.success_probability >= high.success_probability);
    }

    #[test]
    fn all_equity_portfolio_is_supported() {
        let mut all_equity = params();
        all_equity.equity_share = 1.0;
        let result = monte_carlo_fire(&all_equity).unwrap();
        assert!(result.success_probability >= 0.0);
        assert_eq!(result.paths.len(), 51);
    }

    #[test]
    fn zero_horizon_is_rejected() {
        let mut zero = params();
        zero.final_age = zero.current_age;
        assert!(monte_carlo_fire(&zero).is_err());
    }

    #[test]
    fn zero_success_without_capital_or_contributions() {
        let mut no_capital = params();
        no_capital.initial_capital = Money::zero(Currency::EUR);
        no_capital.annual_contribution = Money::zero(Currency::EUR);
        let result = monte_carlo_fire(&no_capital).unwrap();
        assert_eq!(result.success_probability, 0.0);
    }

    #[test]
    fn hundred_percent_success_with_abundant_capital() {
        let mut abundant = params();
        abundant.initial_capital = Money::from_minor(500_000_000, Currency::EUR);
        let result = monte_carlo_fire(&abundant).unwrap();
        assert_eq!(result.success_probability, 1.0);
        assert_eq!(result.median_years_to_fire, Some(0));
    }

    #[test]
    fn expenses_above_capital_have_low_success() {
        let mut stressed = params();
        stressed.initial_capital = Money::from_minor(10_000_000, Currency::EUR);
        stressed.annual_expenses = Money::from_minor(100_000_000, Currency::EUR);
        let result = monte_carlo_fire(&stressed).unwrap();
        assert!(result.success_probability < 0.5);
    }

    #[test]
    fn monte_carlo_con_aggiustamenti_riproduce_il_deterministico() {
        // Ponte fra deterministico (PIA-8, DOMAIN §10.4) e stocastico
        // (PIA-3): con volatilità zero e gli aggiustamenti del golden A, il
        // Monte Carlo deve riprodurre la proiezione deterministica.
        // Convenzioni allineate così:
        // - il primo anno del Monte Carlo è già rivalutato di un anno
        //   (`inflation_cum` si moltiplica prima dell'uso), mentre l'anno 1
        //   della linea della vita è in euro di oggi: versamento e spese
        //   base sono pre-deflazionati di un anno (12.000/1,02 =
        //   11.764,71 €; 36.000/1,02 = 35.294,12 €);
        // - il confronto usa `p50_final_nominal`, non `p50_final`: il
        //   secondo è in euro di oggi (deflazionato) e non è confrontabile
        //   col finale nominale del golden A (la preparazione §2.4 scrive
        //   `p50_final`: è un errore della preparazione, corretto qui);
        // - lo scarto residuo è l'arrotondamento `f64` del Monte Carlo
        //   contro l'half-even al centesimo del deterministico, più la
        //   conversione in centesimi del capitale finale.
        use crate::lifeline::{project_lifeline, LifeLineParams};
        use chrono::NaiveDate;
        use cifra_domain::{LifeEvent, LifeEventEffect, LifeEventKind, LifeEventRecurrence};

        let date = |year: i32| NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let lifeline = project_lifeline(&LifeLineParams {
            as_of: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            initial_capital: Money::from_minor(20_000_000, Currency::EUR),
            base_income: Money::from_minor(4_800_000, Currency::EUR),
            base_spending: Money::from_minor(3_600_000, Currency::EUR),
            net_return: rust_decimal::Decimal::new(4, 2),
            inflation: rust_decimal::Decimal::new(2, 2),
            horizon_years: 15,
            events: vec![
                LifeEvent::new(
                    "Pensionamento",
                    LifeEventKind::Retirement,
                    LifeEventEffect::Income,
                    LifeEventRecurrence::Recurring,
                    Money::from_minor(-3_000_000, Currency::EUR),
                    date(2037),
                ),
                LifeEvent::new(
                    "Acquisto casa",
                    LifeEventKind::HomePurchase,
                    LifeEventEffect::Capital,
                    LifeEventRecurrence::Once,
                    Money::from_minor(-6_000_000, Currency::EUR),
                    date(2029),
                ),
                LifeEvent::new(
                    "Nascita figlio",
                    LifeEventKind::Child,
                    LifeEventEffect::Spending,
                    LifeEventRecurrence::Recurring,
                    Money::from_minor(600_000, Currency::EUR),
                    date(2028),
                ),
                LifeEvent::new(
                    "Eredità",
                    LifeEventKind::Inheritance,
                    LifeEventEffect::Capital,
                    LifeEventRecurrence::Once,
                    Money::from_minor(4_000_000, Currency::EUR),
                    date(2034),
                ),
            ],
            base: Currency::EUR,
        })
        .unwrap();
        assert_eq!(lifeline.totals.final_capital.minor(), 25_783_948);
        let mut mc = params();
        mc.current_age = 40;
        mc.independence_age = 54;
        mc.final_age = 55;
        mc.initial_capital = Money::from_minor(20_000_000, Currency::EUR);
        mc.annual_contribution = Money::from_minor(1_176_471, Currency::EUR);
        mc.annual_expenses = Money::from_minor(3_529_412, Currency::EUR);
        mc.pension_monthly = Money::zero(Currency::EUR);
        mc.pension_age = 67;
        mc.buffer_years = 0.0;
        mc.equity_share = 1.0;
        mc.cost_basis_share = 1.0;
        mc.capital_gain_tax = 0.0;
        mc.annual_wealth_tax = 0.0;
        mc.withdrawal_fee = 0.0;
        mc.pension_tax = 0.0;
        mc.inflation = 0.02;
        mc.expected_equity_return = 0.04;
        mc.equity_volatility = 0.0;
        mc.expected_bond_return = 0.04;
        mc.bond_volatility = 0.0;
        mc.withdrawal_rate = 0.04;
        mc.scenarios = 50;
        mc.seed = 7;
        mc.yearly_adjustments = lifeline.adjustments.clone();
        let result = monte_carlo_fire(&mc).unwrap();
        let gap = (result.p50_final_nominal.minor() - lifeline.totals.final_capital.minor()).abs();
        assert!(
            gap <= 100,
            "scarto Monte Carlo/deterministico: {gap} centesimi (atteso al massimo 100)"
        );
        assert_eq!(result.success_probability, 1.0);
    }

    #[test]
    fn monte_carlo_con_scenario_riproduce_il_deterministico() {
        // Ponte PIA-9 (golden E, preparazione §3.5): con volatilità zero,
        // MC-A (soli eventi, inflazione base 2 %) riproduce il finale del
        // piano e MC-B (eventi + shock del golden A, inflazione 4 %)
        // quello dello scenario, entro 1,00 €. Il confronto è appaiato
        // sullo stesso seme (7): il delta fra le due corse è ben definito
        // e riproducibile, non rumore di campionamento. Versamento e spese
        // base sono pre-deflazionati di un anno con l'inflazione della
        // corsa (12.000/1,02 = 11.764,71 €; 12.000/1,04 = 11.538,46 €),
        // come nel ponte PIA-8.
        use crate::lifeline::LifeLineParams;
        use crate::scenario::{project_scenario, ScenarioParams};
        use chrono::NaiveDate;
        use cifra_domain::{LifeEvent, LifeEventEffect, LifeEventKind, LifeEventRecurrence};
        use cifra_domain::{Scenario, Shock, ShockKind};
        use rust_decimal::Decimal;

        let date = |year: i32| NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let base = LifeLineParams {
            as_of: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            initial_capital: Money::from_minor(20_000_000, Currency::EUR),
            base_income: Money::from_minor(4_800_000, Currency::EUR),
            base_spending: Money::from_minor(3_600_000, Currency::EUR),
            net_return: Decimal::new(4, 2),
            inflation: Decimal::new(2, 2),
            horizon_years: 15,
            events: vec![
                LifeEvent::new(
                    "Pensionamento",
                    LifeEventKind::Retirement,
                    LifeEventEffect::Income,
                    LifeEventRecurrence::Recurring,
                    Money::from_minor(-3_000_000, Currency::EUR),
                    date(2037),
                ),
                LifeEvent::new(
                    "Acquisto casa",
                    LifeEventKind::HomePurchase,
                    LifeEventEffect::Capital,
                    LifeEventRecurrence::Once,
                    Money::from_minor(-6_000_000, Currency::EUR),
                    date(2029),
                ),
                LifeEvent::new(
                    "Nascita figlio",
                    LifeEventKind::Child,
                    LifeEventEffect::Spending,
                    LifeEventRecurrence::Recurring,
                    Money::from_minor(600_000, Currency::EUR),
                    date(2028),
                ),
                LifeEvent::new(
                    "Eredità",
                    LifeEventKind::Inheritance,
                    LifeEventEffect::Capital,
                    LifeEventRecurrence::Once,
                    Money::from_minor(4_000_000, Currency::EUR),
                    date(2034),
                ),
            ],
            base: Currency::EUR,
        };
        let mut scenario = Scenario::new("Crisi combinata");
        let mut loss = Shock::new(ShockKind::IncomeLoss, 5);
        loss.amount = Some(Money::from_minor(1_200_000, Currency::EUR));
        loss.duration_years = Some(3);
        scenario.shocks.push(loss);
        let mut crash = Shock::new(ShockKind::MarketCrash, 6);
        crash.pct = Some(Decimal::new(20, 2));
        crash.recovery_pct = Some(Decimal::new(50, 2));
        crash.recovery_year = Some(8);
        scenario.shocks.push(crash);
        let mut inflation = Shock::new(ShockKind::InflationRise, 1);
        inflation.pct = Some(Decimal::new(2, 2));
        scenario.shocks.push(inflation);
        let report = project_scenario(&ScenarioParams { base, scenario }).unwrap();
        assert_eq!(report.totals.final_capital.minor(), 12_715_389);
        assert_eq!(report.totals.plan_final.minor(), 25_783_948);

        let mut mc_a = params();
        mc_a.current_age = 40;
        mc_a.independence_age = 54;
        mc_a.final_age = 55;
        mc_a.initial_capital = Money::from_minor(20_000_000, Currency::EUR);
        mc_a.annual_contribution = Money::from_minor(1_176_471, Currency::EUR);
        mc_a.annual_expenses = Money::from_minor(3_529_412, Currency::EUR);
        mc_a.pension_monthly = Money::zero(Currency::EUR);
        mc_a.pension_age = 67;
        mc_a.buffer_years = 0.0;
        mc_a.equity_share = 1.0;
        mc_a.cost_basis_share = 1.0;
        mc_a.capital_gain_tax = 0.0;
        mc_a.annual_wealth_tax = 0.0;
        mc_a.withdrawal_fee = 0.0;
        mc_a.pension_tax = 0.0;
        mc_a.inflation = 0.02;
        mc_a.expected_equity_return = 0.04;
        mc_a.equity_volatility = 0.0;
        mc_a.expected_bond_return = 0.04;
        mc_a.bond_volatility = 0.0;
        mc_a.withdrawal_rate = 0.04;
        mc_a.scenarios = 50;
        mc_a.seed = 7;
        mc_a.yearly_adjustments = report.plan_adjustments.clone();
        let result_a = monte_carlo_fire(&mc_a).unwrap();
        let gap_a = (result_a.p50_final_nominal.minor() - report.totals.plan_final.minor()).abs();
        assert!(
            gap_a <= 100,
            "scarto MC-A/piano: {gap_a} centesimi (atteso al massimo 100)"
        );
        assert_eq!(result_a.success_probability, 1.0);

        let mut mc_b = mc_a.clone();
        mc_b.inflation = 0.04;
        mc_b.annual_contribution = Money::from_minor(1_153_846, Currency::EUR);
        mc_b.annual_expenses = Money::from_minor(3_461_538, Currency::EUR);
        mc_b.yearly_adjustments = report.adjustments.clone();
        let result_b = monte_carlo_fire(&mc_b).unwrap();
        let gap_b =
            (result_b.p50_final_nominal.minor() - report.totals.final_capital.minor()).abs();
        assert!(
            gap_b <= 100,
            "scarto MC-B/scenario: {gap_b} centesimi (atteso al massimo 100)"
        );
        assert_eq!(result_b.success_probability, 1.0);
        // Il delta appaiato è entro pochi euro dal deterministico
        // (−130.685,59 €; lo scarto residuo è l'arrotondamento `f64`).
        let delta = result_b.p50_final_nominal.minor() - result_a.p50_final_nominal.minor();
        assert!(
            (delta - (-13_068_559)).abs() <= 500,
            "delta p50 appaiato: {delta} centesimi (atteso circa −13.068.559)"
        );
    }

    #[test]
    fn aggiustamenti_fuori_orizzonte_sono_ignorati() {
        let base = monte_carlo_fire(&params()).unwrap();
        let mut out = params();
        out.yearly_adjustments = vec![YearAdjustment {
            year: 999,
            income_delta: Money::from_minor(10_000_000, Currency::EUR),
            spending_delta: Money::from_minor(10_000_000, Currency::EUR),
            capital_delta: Money::from_minor(10_000_000, Currency::EUR),
        }];
        let result = monte_carlo_fire(&out).unwrap();
        assert_eq!(result, base);
    }

    #[test]
    fn aggiustamenti_in_fase_fire_modellano_il_reddito() {
        // Con aggiustamenti, in fase FIRE il reddito base (versamento +
        // spese) riduce il bisogno e il surplus si accumula: il portafoglio
        // finale cresce rispetto alla simulazione senza eventi. È la
        // conseguenza dichiarata della regola E6, non una regressione.
        let base = monte_carlo_fire(&params()).unwrap();
        let mut with_events = params();
        // Aggiustamenti a zero su tutti gli anni: i delta sono nulli, ma
        // la presenza dell'aggiustamento attiva la regola E6 in fase FIRE
        // (reddito base = versamento + spese).
        with_events.yearly_adjustments = (1..=50)
            .map(|year| YearAdjustment {
                year,
                income_delta: Money::zero(Currency::EUR),
                spending_delta: Money::zero(Currency::EUR),
                capital_delta: Money::zero(Currency::EUR),
            })
            .collect();
        let adjusted = monte_carlo_fire(&with_events).unwrap();
        assert!(adjusted.p50_final.minor() > base.p50_final.minor());
    }
}
