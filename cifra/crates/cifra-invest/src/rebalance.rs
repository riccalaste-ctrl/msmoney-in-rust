//! Ribilanciamento per la pagina INV-10 (DOMAIN §9, golden 9.1 e 9.2).
//!
//! Il report riusa `allocation_report` (INV-5) per i valori attuali per classe
//! e `rebalance` / `rebalance_full` (`analysis.rs`) per i calcoli: qui non c'è
//! nessuna logica di allocazione duplicata, solo l'assemblaggio del report.
//!
//! Scostamento (`drift`): `valore attuale − target sul totale attuale`, in
//! euro e in punti percentuali (`peso attuale − peso target`). Una riga è
//! evidenziata (`flagged`) quando lo scostamento assoluto raggiunge la soglia
//! di evidenziazione. I target sono quelli salvati dall'utente in
//! `allocation_target`; le classi senza target hanno peso target zero. Se non
//! c'è nessun target salvato il report lo dichiara (`targets_missing`) e non
//! inventa pesi. Tutto è solo calcolo: mai un ordine di acquisto o vendita.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use cifra_domain::AllocationTarget;
use cifra_money::{Currency, Money};
use cifra_store::Store;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use super::allocation_report::allocation_report;
use super::analysis::{rebalance, rebalance_full};
use super::portfolio::PortfolioError;

/// Regola mostrata a margine e in fondo alla pagina.
pub const REBALANCE_RULE: &str = "Valori attuali per classe dall'allocazione alla data (look-through dove dichiarato). Scostamento = valore attuale − target sul totale attuale, in euro e in punti percentuali. «Dove destinare i prossimi X €» riempie progressivamente i sottopesi con il solo versamento, senza vendere; il ribilanciamento completo mostra quanto comprare o vendere per tornare al target sul totale attuale. Le classi senza target hanno peso target zero; le classi con target ma senza posizioni compaiono con valore zero. Solo calcolo: non è un ordine di acquisto o vendita.";

pub const REBALANCE_EMPTY: &str =
    "Nessuna posizione valorizzata: il ribilanciamento è calcolabile solo con un versamento e i target salvati.";

pub const REBALANCE_TARGETS_MISSING: &str =
    "Nessun target salvato: imposta i pesi target per classe prima di calcolare il ribilanciamento.";

/// Soglia di evidenziazione dello scostamento: 5 punti percentuali
/// (funzione perché `Decimal::new` non è `const`).
pub fn rebalance_flag_threshold_points() -> Decimal {
    Decimal::new(5, 2)
}

/// Riga del report di ribilanciamento per una classe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebalanceRow {
    pub label: String,
    pub current: Money,
    /// Peso attuale sul totale (0 con portafoglio vuoto).
    pub current_weight: Decimal,
    /// Peso target scelto dall'utente (0 se la classe non ha target).
    pub target_weight: Decimal,
    /// Valore target sul totale attuale.
    pub target_now: Money,
    /// Scostamento in euro: `current − target_now` (positivo = sovrappeso).
    pub drift: Money,
    /// Scostamento in punti: `current_weight − target_weight`.
    pub drift_points: Decimal,
    /// Scostamento assoluto oltre la soglia di evidenziazione.
    pub flagged: bool,
    /// Quanto destinare del versamento a questa classe.
    pub add: Money,
    /// Peso dopo il versamento.
    pub weight_after: Decimal,
    /// Quanto comprare nel ribilanciamento completo.
    pub buy_full: Money,
    /// Quanto vendere nel ribilanciamento completo.
    pub sell_full: Money,
}

/// Report completo di ribilanciamento alla data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebalanceReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub total_value: Money,
    pub total_after: Money,
    pub contribution: Money,
    pub lines: Vec<RebalanceRow>,
    pub targets: Vec<AllocationTarget>,
    /// Classi presenti nel portafoglio, in ordine di valore decrescente.
    pub available_classes: Vec<String>,
    pub empty: bool,
    pub targets_missing: bool,
    pub rule: &'static str,
    pub missing: Vec<String>,
}

/// Costruisce il report di ribilanciamento alla data.
///
/// Il versamento deve essere non negativo e nella valuta base; un versamento
/// negativo è rifiutato. Con portafoglio vuoto il ribilanciamento completo è
/// tutto zero; con versamento positivo il water-filling alloca comunque verso
/// i target.
pub fn rebalance_report(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    contribution: Money,
) -> Result<RebalanceReport, PortfolioError> {
    if contribution.minor() < 0 {
        return Err(PortfolioError::InvalidPeriod);
    }
    let allocation = allocation_report(store, as_of, base)?;
    let targets = store.allocation_targets()?;
    let targets_missing = targets.is_empty();
    let classes: Vec<(String, Money)> = allocation
        .dimensions
        .iter()
        .find(|dimension| dimension.key == "asset_class")
        .map(|dimension| {
            dimension
                .slices
                .iter()
                .map(|slice| (slice.label.clone(), slice.value))
                .collect()
        })
        .unwrap_or_default();
    let available_classes: Vec<String> = classes.iter().map(|(label, _)| label.clone()).collect();
    let total_now = allocation.total_value.minor();
    let total_after = total_now + contribution.minor();

    let mut rows = Vec::new();
    if !targets_missing {
        let target_by_label: BTreeMap<&str, Decimal> = targets
            .iter()
            .map(|target| (target.label.as_str(), target.weight))
            .collect();
        // Unione: prima le classi del portafoglio, poi i target senza posizioni.
        let mut labels: Vec<String> = available_classes.clone();
        for target in &targets {
            if !labels.contains(&target.label) {
                labels.push(target.label.clone());
            }
        }
        let current_by_label: BTreeMap<&str, i64> = classes
            .iter()
            .map(|(label, value)| (label.as_str(), value.minor()))
            .collect();
        let current: Vec<(String, Money)> = labels
            .iter()
            .map(|label| {
                (
                    label.clone(),
                    Money::from_minor(
                        current_by_label.get(label.as_str()).copied().unwrap_or(0),
                        base,
                    ),
                )
            })
            .collect();
        let weights: Vec<Decimal> = labels
            .iter()
            .map(|label| {
                target_by_label
                    .get(label.as_str())
                    .copied()
                    .unwrap_or(Decimal::ZERO)
            })
            .collect();
        let adds = rebalance(&current, &weights, contribution)?;
        let full = if total_now > 0 {
            rebalance_full(&current, &weights)?
        } else {
            Vec::new()
        };
        for (index, (label, value)) in current.iter().enumerate() {
            let target_weight = weights[index];
            let target_now_minor = (Decimal::from(total_now) * target_weight)
                .round()
                .to_i64()
                .unwrap_or(0);
            let current_weight = if total_now == 0 {
                Decimal::ZERO
            } else {
                Decimal::from(value.minor()) / Decimal::from(total_now)
            };
            let drift_points = current_weight - target_weight;
            rows.push(RebalanceRow {
                label: label.clone(),
                current: *value,
                current_weight,
                target_weight,
                target_now: Money::from_minor(target_now_minor, base),
                drift: Money::from_minor(value.minor() - target_now_minor, base),
                drift_points,
                flagged: drift_points.abs() >= rebalance_flag_threshold_points(),
                add: adds[index].add,
                weight_after: adds[index].weight_after,
                buy_full: full
                    .get(index)
                    .map(|line| line.buy)
                    .unwrap_or_else(|| Money::zero(base)),
                sell_full: full
                    .get(index)
                    .map(|line| line.sell)
                    .unwrap_or_else(|| Money::zero(base)),
            });
        }
    }

    Ok(RebalanceReport {
        as_of,
        base,
        total_value: allocation.total_value,
        total_after: Money::from_minor(total_after, base),
        contribution,
        lines: rows,
        targets,
        available_classes,
        empty: allocation.empty,
        targets_missing,
        rule: REBALANCE_RULE,
        missing: allocation.missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, Lot, Security, SecurityKind};
    use std::str::FromStr;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    /// Archivio con due posizioni: 70.000 € di azioni, 30.000 € di obbligazioni.
    fn store_with_positions() -> Store {
        let mut store = Store::in_memory(SecretKey::from_bytes([71_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let mut equity = Security::new("ETF demo", SecurityKind::Etf, Currency::EUR);
        equity.asset_class = Some("Azioni".into());
        let mut bond = Security::new("BTP demo", SecurityKind::Bond, Currency::EUR);
        bond.asset_class = Some("Obbligazioni".into());
        store.insert_security(&equity).unwrap();
        store.insert_security(&bond).unwrap();
        store
            .insert_lot(&Lot::new(
                equity.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(7000),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        store
            .insert_lot(&Lot::new(
                bond.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(3000),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        store
    }

    fn targets_60_40() -> Vec<AllocationTarget> {
        vec![
            AllocationTarget::new("Azioni", Decimal::from_str("0.6").unwrap()),
            AllocationTarget::new("Obbligazioni", Decimal::from_str("0.4").unwrap()),
        ]
    }

    /// Golden 9.1 e 9.2 sullo stesso esempio: scostamenti, versamento e
    /// ribilanciamento completo coincidono con DOMAIN.md §9.
    #[test]
    fn golden_91_and_92_from_the_report() {
        let mut store = store_with_positions();
        store.replace_allocation_targets(&targets_60_40()).unwrap();
        let report =
            rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(1000000)).unwrap();
        assert!(!report.empty);
        assert!(!report.targets_missing);
        assert_eq!(report.total_value.minor(), 10000000);
        assert_eq!(report.total_after.minor(), 11000000);
        assert_eq!(report.lines.len(), 2);
        let equity = &report.lines[0];
        assert_eq!(equity.label, "Azioni");
        assert_eq!(equity.current_weight, Decimal::from_str("0.7").unwrap());
        assert_eq!(equity.target_weight, Decimal::from_str("0.6").unwrap());
        assert_eq!(equity.target_now.minor(), 6000000);
        assert_eq!(equity.drift.minor(), 1000000);
        assert_eq!(equity.drift_points, Decimal::from_str("0.1").unwrap());
        assert!(equity.flagged);
        assert_eq!(equity.add.minor(), 0);
        assert_eq!(
            equity.weight_after.round_dp(4),
            Decimal::from_str("0.6364").unwrap()
        );
        assert_eq!(equity.buy_full.minor(), 0);
        assert_eq!(equity.sell_full.minor(), 1000000);
        let bond = &report.lines[1];
        assert_eq!(bond.drift.minor(), -1000000);
        assert_eq!(bond.drift_points, Decimal::from_str("-0.1").unwrap());
        assert!(bond.flagged);
        assert_eq!(bond.add.minor(), 1000000);
        assert_eq!(
            bond.weight_after.round_dp(4),
            Decimal::from_str("0.3636").unwrap()
        );
        assert_eq!(bond.buy_full.minor(), 1000000);
        assert_eq!(bond.sell_full.minor(), 0);
    }

    /// Versamento zero: nessun `add`, pesi dopo uguali ai pesi attuali.
    #[test]
    fn zero_contribution_keeps_weights() {
        let mut store = store_with_positions();
        store.replace_allocation_targets(&targets_60_40()).unwrap();
        let report = rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(0)).unwrap();
        let adds: i64 = report.lines.iter().map(|line| line.add.minor()).sum();
        assert_eq!(adds, 0);
        assert_eq!(report.total_after.minor(), report.total_value.minor());
        assert_eq!(
            report.lines[0].weight_after,
            Decimal::from_str("0.7").unwrap()
        );
        assert_eq!(
            report.lines[1].weight_after,
            Decimal::from_str("0.3").unwrap()
        );
    }

    /// Soglia: scostamento di 4 punti non evidenziato, di 5 punti sì.
    #[test]
    fn flag_threshold_is_five_points() {
        let mut store = store_with_positions();
        store
            .replace_allocation_targets(&[
                AllocationTarget::new("Azioni", Decimal::from_str("0.66").unwrap()),
                AllocationTarget::new("Obbligazioni", Decimal::from_str("0.34").unwrap()),
            ])
            .unwrap();
        let report = rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(0)).unwrap();
        assert!(!report.lines[0].flagged);
        assert!(!report.lines[1].flagged);
        store
            .replace_allocation_targets(&[
                AllocationTarget::new("Azioni", Decimal::from_str("0.65").unwrap()),
                AllocationTarget::new("Obbligazioni", Decimal::from_str("0.35").unwrap()),
            ])
            .unwrap();
        let report = rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(0)).unwrap();
        assert!(report.lines[0].flagged);
        assert!(report.lines[1].flagged);
    }

    /// Target assente: niente righe inventate, classi disponibili dichiarate.
    #[test]
    fn missing_targets_are_declared() {
        let store = store_with_positions();
        let report =
            rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(1000000)).unwrap();
        assert!(report.targets_missing);
        assert!(report.lines.is_empty());
        assert!(report.targets.is_empty());
        assert_eq!(
            report.available_classes,
            vec!["Azioni".to_string(), "Obbligazioni".to_string()]
        );
        assert_eq!(report.total_value.minor(), 10000000);
    }

    /// Portafoglio vuoto con versamento: l'acqua va tutta verso i target,
    /// il ribilanciamento completo resta zero.
    #[test]
    fn empty_portfolio_allocates_only_the_contribution() {
        let mut store = Store::in_memory(SecretKey::from_bytes([72_u8; 32])).unwrap();
        store.replace_allocation_targets(&targets_60_40()).unwrap();
        let report =
            rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(1000000)).unwrap();
        assert!(report.empty);
        assert!(!report.targets_missing);
        assert_eq!(report.lines.len(), 2);
        // Sottopeso 6.000 / 4.000 sul totale dopo (10.000): ripartizione 60/40.
        assert_eq!(report.lines[0].add.minor(), 600000);
        assert_eq!(report.lines[1].add.minor(), 400000);
        assert_eq!(report.lines[0].buy_full.minor(), 0);
        assert_eq!(report.lines[0].sell_full.minor(), 0);
        assert_eq!(
            report.lines[0].weight_after,
            Decimal::from_str("0.6").unwrap()
        );
        assert_eq!(
            report.lines[1].weight_after,
            Decimal::from_str("0.4").unwrap()
        );
    }

    /// Classe senza target (target zero) e classe con target ma senza posizioni.
    #[test]
    fn untargeted_class_and_target_without_position() {
        let mut store = store_with_positions();
        store
            .replace_allocation_targets(&[
                AllocationTarget::new("Azioni", Decimal::from_str("0.5").unwrap()),
                AllocationTarget::new("Obbligazioni", Decimal::from_str("0.3").unwrap()),
                AllocationTarget::new("Liquidità", Decimal::from_str("0.2").unwrap()),
            ])
            .unwrap();
        let report = rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(0)).unwrap();
        assert_eq!(report.lines.len(), 3);
        let cash = report
            .lines
            .iter()
            .find(|line| line.label == "Liquidità")
            .unwrap();
        assert_eq!(cash.current.minor(), 0);
        assert_eq!(cash.target_now.minor(), 2000000);
        assert_eq!(cash.drift.minor(), -2000000);
        // Invarianti: somma degli add = versamento; acquisti = vendite.
        let adds: i64 = report.lines.iter().map(|line| line.add.minor()).sum();
        assert_eq!(adds, 0);
        let buys: i64 = report.lines.iter().map(|line| line.buy_full.minor()).sum();
        let sells: i64 = report.lines.iter().map(|line| line.sell_full.minor()).sum();
        assert_eq!(buys, sells);
        let weights: Decimal = report.lines.iter().map(|line| line.weight_after).sum();
        assert!((weights - Decimal::ONE).abs() <= Decimal::new(1, 4));
    }

    /// Somma pesi diversa da uno: il motore rifiuta, il report propaga.
    #[test]
    fn invalid_target_sum_is_rejected() {
        let mut store = store_with_positions();
        store
            .replace_allocation_targets(&[
                AllocationTarget::new("Azioni", Decimal::from_str("0.5").unwrap()),
                AllocationTarget::new("Obbligazioni", Decimal::from_str("0.4").unwrap()),
            ])
            .unwrap();
        let error =
            rebalance_report(&store, date(2026, 11, 30), Currency::EUR, euros(0)).unwrap_err();
        assert!(matches!(error, PortfolioError::Analysis(_)));
    }
}
