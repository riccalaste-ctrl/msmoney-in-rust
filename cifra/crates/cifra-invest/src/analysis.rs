//! Analisi di portafoglio: allocazione, concentrazione, rischio, ribilanciamento
//! e attribuzione della performance (DOMAIN §6–§9).
//!
//! Il ribilanciamento è un **calcolo**: mostra dove destinare i prossimi
//! versamenti, non dice all'utente cosa comprare.

use cifra_money::{Money, MoneyError, RoundingPolicy};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use thiserror::Error;

/// Errori di analisi.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AnalysisError {
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("dati insufficienti")]
    Insufficient,
    #[error("pesi non validi: la somma deve essere 1")]
    InvalidWeights,
}

/// Peso di una classe di attività.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allocation {
    pub label: String,
    pub value: Money,
    pub weight: Decimal,
}

/// Pesi calcolati sui valori correnti.
pub fn allocation(values: &[(String, Money)]) -> Result<Vec<Allocation>, AnalysisError> {
    let total: i64 = values.iter().map(|(_, value)| value.minor()).sum();
    if total <= 0 {
        return Err(AnalysisError::Insufficient);
    }
    let mut out = Vec::with_capacity(values.len());
    for (label, value) in values {
        out.push(Allocation {
            label: label.clone(),
            value: *value,
            weight: Decimal::from(value.minor()) / Decimal::from(total),
        });
    }
    out.sort_by_key(|item| std::cmp::Reverse(item.value.minor()));
    Ok(out)
}

/// Indice di concentrazione HHI = Σ w_i².
pub fn hhi(weights: &[Decimal]) -> Decimal {
    weights.iter().map(|weight| *weight * *weight).sum()
}

/// Numero effettivo di posizioni: 1 / HHI.
pub fn effective_n(weights: &[Decimal]) -> Decimal {
    let index = hhi(weights);
    if index.is_zero() {
        Decimal::ZERO
    } else {
        Decimal::ONE / index
    }
}

/// Max drawdown: minimo di `(V_t − picco_t) / picco_t`.
pub fn max_drawdown(values: &[Decimal]) -> Decimal {
    let mut peak = Decimal::ZERO;
    let mut worst = Decimal::ZERO;
    for value in values {
        if *value > peak {
            peak = *value;
        }
        if peak > Decimal::ZERO {
            let drawdown = (*value - peak) / peak;
            if drawdown < worst {
                worst = drawdown;
            }
        }
    }
    worst
}

/// Volatilità annualizzata: dev. standard dei rendimenti × √(periodi/anno).
/// Nota: `f64` ammesso solo per statistiche, mai per saldi o imposte.
pub fn volatility(returns: &[Decimal], periods_per_year: u32) -> Decimal {
    if returns.len() < 2 {
        return Decimal::ZERO;
    }
    let values: Vec<f64> = returns
        .iter()
        .map(|value| value.to_f64().unwrap_or(0.0))
        .collect();
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / (values.len() - 1) as f64;
    let sigma = variance.sqrt() * f64::from(periods_per_year).sqrt();
    Decimal::from_f64_retain(sigma)
        .unwrap_or(Decimal::ZERO)
        .round_dp(6)
}

/// Sharpe annualizzato: `(rendimento medio − tasso privo di rischio) / volatilità`.
pub fn sharpe(
    mean_return: Decimal,
    risk_free: Decimal,
    volatility: Decimal,
) -> Result<Decimal, AnalysisError> {
    if volatility.is_zero() {
        return Err(AnalysisError::Insufficient);
    }
    Ok((mean_return - risk_free) / volatility)
}

/// Correlazione di Pearson fra due serie allineate per data.
pub fn correlation(a: &[Decimal], b: &[Decimal]) -> Result<Decimal, AnalysisError> {
    if a.len() != b.len() || a.len() < 2 {
        return Err(AnalysisError::Insufficient);
    }
    let xs: Vec<f64> = a
        .iter()
        .map(|value| value.to_f64().unwrap_or(0.0))
        .collect();
    let ys: Vec<f64> = b
        .iter()
        .map(|value| value.to_f64().unwrap_or(0.0))
        .collect();
    let mean_x = xs.iter().sum::<f64>() / xs.len() as f64;
    let mean_y = ys.iter().sum::<f64>() / ys.len() as f64;
    let mut covariance = 0.0;
    let mut variance_x = 0.0;
    let mut variance_y = 0.0;
    for (x, y) in xs.iter().zip(&ys) {
        covariance += (x - mean_x) * (y - mean_y);
        variance_x += (x - mean_x).powi(2);
        variance_y += (y - mean_y).powi(2);
    }
    if variance_x == 0.0 || variance_y == 0.0 {
        return Err(AnalysisError::Insufficient);
    }
    let value = covariance / (variance_x.sqrt() * variance_y.sqrt());
    Ok(Decimal::from_f64_retain(value)
        .unwrap_or(Decimal::ZERO)
        .round_dp(6))
}

/// Riga di ribilanciamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebalanceLine {
    pub label: String,
    pub current: Money,
    pub target: Money,
    /// Scostamento in valore (positivo = sovrappeso).
    pub drift: Money,
    /// Quanto destinare dei prossimi versamenti a questa classe.
    pub add: Money,
    pub weight_after: Decimal,
}

/// Ribilanciamento **solo con versamenti**: riempimento progressivo dei
/// sottopesi (water-filling), nessuna vendita.
pub fn rebalance(
    current: &[(String, Money)],
    targets: &[Decimal],
    contribution: Money,
) -> Result<Vec<RebalanceLine>, AnalysisError> {
    if current.len() != targets.len() || current.is_empty() {
        return Err(AnalysisError::InvalidWeights);
    }
    let total_weight: Decimal = targets.iter().copied().sum();
    if (total_weight - Decimal::ONE).abs() > Decimal::new(1, 3) {
        return Err(AnalysisError::InvalidWeights);
    }
    let currency = contribution.currency();
    let total_now: i64 = current.iter().map(|(_, value)| value.minor()).sum();
    let total_after = total_now + contribution.minor();

    let mut adds: Vec<i64> = vec![0; current.len()];
    let mut remaining = contribution.minor();
    // Al massimo 32 giri: la convergenza è monotona e il residuo viene assegnato.
    for _ in 0..32 {
        if remaining <= 0 {
            break;
        }
        let target_minor: Vec<i64> = targets
            .iter()
            .map(|weight| {
                (Decimal::from(total_after) * *weight)
                    .round()
                    .to_i64()
                    .unwrap_or(0)
            })
            .collect();
        let deficits: Vec<i64> = target_minor
            .iter()
            .enumerate()
            .map(|(index, target)| (target - current[index].1.minor() - adds[index]).max(0))
            .collect();
        let total_deficit: i64 = deficits.iter().sum();
        if total_deficit <= 0 {
            break;
        }
        let give = remaining.min(total_deficit);
        let weights: Vec<u32> = deficits
            .iter()
            .map(|value| (*value).min(i64::from(u32::MAX)) as u32)
            .collect();
        let parts = Money::from_minor(give, currency).allocate(&weights)?;
        let mut allocated = 0;
        for (index, part) in parts.iter().enumerate() {
            if part.minor() > 0 {
                adds[index] += part.minor();
                allocated += part.minor();
            }
        }
        if allocated == 0 {
            break;
        }
        remaining -= allocated;
    }

    // Residuo di arrotondamento: va alla classe con lo scostamento maggiore.
    if remaining > 0 {
        let target_minor: Vec<i64> = targets
            .iter()
            .map(|weight| {
                (Decimal::from(total_after) * *weight)
                    .round()
                    .to_i64()
                    .unwrap_or(0)
            })
            .collect();
        let mut best: Option<(usize, i64)> = None;
        for (index, target) in target_minor.iter().enumerate() {
            let score = *target - current[index].1.minor() - adds[index];
            if best.is_none_or(|(_, best_score)| score > best_score) {
                best = Some((index, score));
            }
        }
        if let Some((index, _)) = best {
            adds[index] += remaining;
        }
    }

    let mut lines = Vec::with_capacity(current.len());
    for (index, (label, value)) in current.iter().enumerate() {
        let target_minor = (Decimal::from(total_after) * targets[index])
            .round()
            .to_i64()
            .unwrap_or(0);
        let after = value.minor() + adds[index];
        lines.push(RebalanceLine {
            label: label.clone(),
            current: *value,
            target: Money::from_minor(target_minor, currency),
            drift: Money::from_minor(value.minor() - target_minor, currency),
            add: Money::from_minor(adds[index], currency),
            weight_after: if total_after == 0 {
                Decimal::ZERO
            } else {
                Decimal::from(after) / Decimal::from(total_after)
            },
        });
    }
    Ok(lines)
}

/// Riga di ribilanciamento completo: quanto comprare o vendere per classe
/// per tornare al target sul totale attuale (DOMAIN §9, golden 9.2).
/// È un calcolo di scostamento, non un ordine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebalanceFullLine {
    pub label: String,
    pub current: Money,
    pub target: Money,
    /// Quanto comprare (zero se la classe è in sovrappeso).
    pub buy: Money,
    /// Quanto vendere (zero se la classe è in sottopeso).
    pub sell: Money,
}

/// Ribilanciamento **completo** sul totale attuale: target arrotondati al
/// centesimo; il residuo di arrotondamento va alla classe col target maggiore,
/// così la somma degli acquisti è uguale alla somma delle vendite.
/// Con totale nullo o negativo restituisce `Insufficient`: non c'è nulla da
/// ribilanciare.
pub fn rebalance_full(
    current: &[(String, Money)],
    targets: &[Decimal],
) -> Result<Vec<RebalanceFullLine>, AnalysisError> {
    if current.len() != targets.len() || current.is_empty() {
        return Err(AnalysisError::InvalidWeights);
    }
    let total_weight: Decimal = targets.iter().copied().sum();
    if (total_weight - Decimal::ONE).abs() > Decimal::new(1, 3) {
        return Err(AnalysisError::InvalidWeights);
    }
    let currency = current[0].1.currency();
    let total_now: i64 = current.iter().map(|(_, value)| value.minor()).sum();
    if total_now <= 0 {
        return Err(AnalysisError::Insufficient);
    }
    let mut target_minor: Vec<i64> = targets
        .iter()
        .map(|weight| {
            (Decimal::from(total_now) * *weight)
                .round()
                .to_i64()
                .unwrap_or(0)
        })
        .collect();
    // Residuo di arrotondamento: alla classe col target maggiore.
    let residual = total_now - target_minor.iter().sum::<i64>();
    if residual != 0 {
        let mut best = 0;
        for (index, target) in target_minor.iter().enumerate() {
            if *target > target_minor[best] {
                best = index;
            }
        }
        target_minor[best] += residual;
    }
    let mut lines = Vec::with_capacity(current.len());
    for (index, (label, value)) in current.iter().enumerate() {
        let target = target_minor[index];
        let difference = target - value.minor();
        lines.push(RebalanceFullLine {
            label: label.clone(),
            current: *value,
            target: Money::from_minor(target, currency),
            buy: Money::from_minor(difference.max(0), currency),
            sell: Money::from_minor((-difference).max(0), currency),
        });
    }
    Ok(lines)
}

/// Attribuzione della performance. Identità obbligatoria (DOMAIN §6):
/// `ΔValore = Versamenti netti + Effetto prezzo + Proventi + Effetto cambio − Costi − Imposte`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribution {
    pub starting_value: Money,
    pub ending_value: Money,
    pub net_contributions: Money,
    pub price_effect: Money,
    pub income: Money,
    pub fx_effect: Money,
    pub costs: Money,
    pub taxes: Money,
}

impl Attribution {
    /// Somma dei componenti (con i segni dell'identità).
    pub fn explained_change(&self) -> Result<Money, MoneyError> {
        let mut total = self.net_contributions;
        for component in [self.price_effect, self.income, self.fx_effect] {
            total = total.checked_add(component)?;
        }
        for component in [self.costs, self.taxes] {
            total = total.checked_sub(component)?;
        }
        Ok(total)
    }

    /// Scostamento residuo rispetto alla variazione effettiva.
    pub fn residual(&self) -> Result<Money, MoneyError> {
        let actual = self.ending_value.checked_sub(self.starting_value)?;
        actual.checked_sub(self.explained_change()?)
    }

    /// L'identità vale al centesimo.
    pub fn identity_holds(&self) -> bool {
        self.residual()
            .map(|value| value.is_zero())
            .unwrap_or(false)
    }
}

/// Costo annuo complessivo di un portafoglio: Σ valore × TER.
pub fn portfolio_ter(positions: &[(Money, Option<Decimal>)]) -> Result<Money, AnalysisError> {
    let currency = positions
        .first()
        .map(|(value, _)| value.currency())
        .unwrap_or(cifra_money::Currency::EUR);
    let mut total = Money::zero(currency);
    for (value, ter) in positions {
        if let Some(ter) = ter {
            let cost = Money::from_major(
                value.to_decimal() * *ter,
                currency,
                RoundingPolicy::HalfEven,
            )?;
            total = total.checked_add(cost)?;
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;
    use std::str::FromStr;

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    #[test]
    fn golden_7_hhi_and_effective_n() {
        let weights = [
            Decimal::from_str("0.5").unwrap(),
            Decimal::from_str("0.3").unwrap(),
            Decimal::from_str("0.2").unwrap(),
        ];
        assert_eq!(hhi(&weights), Decimal::from_str("0.38").unwrap());
        assert_eq!(
            effective_n(&weights).round_dp(2),
            Decimal::from_str("2.63").unwrap()
        );
    }

    #[test]
    fn golden_8_max_drawdown() {
        let series: Vec<Decimal> = [100, 120, 90, 110]
            .iter()
            .map(|v| Decimal::from(*v))
            .collect();
        assert_eq!(max_drawdown(&series), Decimal::from_str("-0.25").unwrap());
    }

    #[test]
    fn golden_91_rebalancing_with_contributions_only() {
        let current = vec![
            ("Azioni".to_string(), euros(7000000)),
            ("Obbligazioni".to_string(), euros(3000000)),
        ];
        let targets = [
            Decimal::from_str("0.6").unwrap(),
            Decimal::from_str("0.4").unwrap(),
        ];
        let lines = rebalance(&current, &targets, euros(1000000)).unwrap();
        assert_eq!(lines[0].add.minor(), 0, "azioni già in sovrappeso");
        assert_eq!(lines[1].add.minor(), 1000000);
        assert_eq!(
            lines[0].weight_after.round_dp(4),
            Decimal::from_str("0.6364").unwrap()
        );
        assert_eq!(
            lines[1].weight_after.round_dp(4),
            Decimal::from_str("0.3636").unwrap()
        );
    }

    #[test]
    fn golden_92_full_rebalancing() {
        let current = vec![
            ("Azioni".to_string(), euros(7000000)),
            ("Obbligazioni".to_string(), euros(3000000)),
        ];
        let targets = [
            Decimal::from_str("0.6").unwrap(),
            Decimal::from_str("0.4").unwrap(),
        ];
        let lines = rebalance_full(&current, &targets).unwrap();
        assert_eq!(lines[0].target.minor(), 6000000);
        assert_eq!(lines[0].buy.minor(), 0);
        assert_eq!(lines[0].sell.minor(), 1000000);
        assert_eq!(lines[1].target.minor(), 4000000);
        assert_eq!(lines[1].buy.minor(), 1000000);
        assert_eq!(lines[1].sell.minor(), 0);
        let buys: i64 = lines.iter().map(|line| line.buy.minor()).sum();
        let sells: i64 = lines.iter().map(|line| line.sell.minor()).sum();
        assert_eq!(buys, sells);
    }

    #[test]
    fn full_rebalancing_is_exact_to_the_cent() {
        // Pesi con terzi: i target arrotondati sommano al totale al centesimo.
        let current = vec![
            ("A".to_string(), euros(10001)),
            ("B".to_string(), euros(10001)),
            ("C".to_string(), euros(9998)),
        ];
        let targets = [
            Decimal::from_str("0.3333").unwrap(),
            Decimal::from_str("0.3333").unwrap(),
            Decimal::from_str("0.3334").unwrap(),
        ];
        let lines = rebalance_full(&current, &targets).unwrap();
        let target_sum: i64 = lines.iter().map(|line| line.target.minor()).sum();
        assert_eq!(target_sum, 30000);
        let buys: i64 = lines.iter().map(|line| line.buy.minor()).sum();
        let sells: i64 = lines.iter().map(|line| line.sell.minor()).sum();
        assert_eq!(buys, sells);
    }

    #[test]
    fn full_rebalancing_rejects_empty_and_bad_weights() {
        let current = vec![("A".to_string(), euros(0))];
        let targets = [Decimal::ONE];
        assert_eq!(
            rebalance_full(&current, &targets).unwrap_err(),
            AnalysisError::Insufficient
        );
        let current = vec![("A".to_string(), euros(10000))];
        let bad = [Decimal::from_str("0.5").unwrap()];
        assert_eq!(
            rebalance_full(&current, &bad).unwrap_err(),
            AnalysisError::InvalidWeights
        );
    }

    #[test]
    fn rebalancing_splits_between_two_underweights() {
        let current = vec![
            ("A".to_string(), euros(50000)),
            ("B".to_string(), euros(25000)),
            ("C".to_string(), euros(25000)),
        ];
        let targets = [
            Decimal::from_str("0.5").unwrap(),
            Decimal::from_str("0.25").unwrap(),
            Decimal::from_str("0.25").unwrap(),
        ];
        let lines = rebalance(&current, &targets, euros(10000)).unwrap();
        let total_add: i64 = lines.iter().map(|line| line.add.minor()).sum();
        assert_eq!(total_add, 10000);
        // Sottopesi 5.000 / 2.500 / 2.500: riempimento proporzionale.
        assert_eq!(lines[0].add.minor(), 5000);
        assert_eq!(lines[1].add.minor(), 2500);
        assert_eq!(lines[2].add.minor(), 2500);
    }

    #[test]
    fn attribution_identity_is_exact() {
        let attribution = Attribution {
            starting_value: euros(1000000),
            ending_value: euros(1205000),
            net_contributions: euros(100000),
            price_effect: euros(90000),
            income: euros(20000),
            fx_effect: euros(0),
            costs: euros(4000),
            taxes: euros(1000),
        };
        assert!(attribution.identity_holds());
        assert_eq!(attribution.residual().unwrap().minor(), 0);
    }

    #[test]
    fn volatility_and_correlation_are_stable() {
        let returns = [
            Decimal::from_str("0.01").unwrap(),
            Decimal::from_str("-0.02").unwrap(),
            Decimal::from_str("0.03").unwrap(),
            Decimal::from_str("0.00").unwrap(),
        ];
        let vol = volatility(&returns, 12);
        assert!(vol > Decimal::ZERO);
        let correlation_self = correlation(&returns, &returns).unwrap();
        assert_eq!(correlation_self.round_dp(4), Decimal::ONE);
    }
}
