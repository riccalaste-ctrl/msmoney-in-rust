//! FIS-3 — Simulatore «se vendo oggi».
//!
//! Se vendessi oggi le posizioni aperte, quanto resterebbe dopo l'imposta
//! stimata? Le righe sono i lotti aperti alla data con valore di mercato,
//! costo residuo e risultato latente (dal registro dei lotti, nessun calcolo
//! duplicato). L'imposta nasce dalla compensazione con le minusvalenze
//! riportabili di `tax.rs` e **solo** con una regola fiscale verificata
//! (ADR 0006): senza regola restano righe, totali e basi, imposta e netto
//! restano `None`.

use chrono::{Datelike, NaiveDate};
use cifra_money::{Currency, Money, MoneyError};
use cifra_store::StoreError;
use rust_decimal::Decimal;
use thiserror::Error;

use crate::lot_register::{lots_register, LotRow, LotsFilter, LotsRegister};
use crate::portfolio::PortfolioError;
use crate::realized::{prior_capital_losses, RealizedError};
use crate::tax::{compensate, TaxError, TaxRules};

/// Regola dichiarata in pagina.
pub const SELL_SIMULATOR_RULE: &str = "Lotti aperti alla data, con valore di mercato, costo residuo e risultato latente dal registro dei lotti (senza prezzo il lotto vale al costo). La base imponibile è la somma delle sole plusvalenze latenti: una minusvalenza non realizzata non compensa. La compensazione usa le minusvalenze riportabili degli anni precedenti ancora valide, dalla più vecchia. Imposta stimata = aliquota della regola dell'anno per la base imponibile dopo la compensazione; netto = valore di mercato meno l'imposta. Senza regola fiscale verificata (ADR 0006) restano basi e totali, senza compensazione, imposta o netto. Scenario simulato, non previsione: stima di supporto, non una dichiarazione.";

/// Nessun lotto aperto: la simulazione non ha righe.
pub const SELL_SIMULATOR_EMPTY: &str = "Nessun lotto aperto alla data: non c'è nulla da vendere.";

#[derive(Debug, Error)]
pub enum SellSimulatorError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("portafoglio: {0}")]
    Portfolio(#[from] PortfolioError),
    #[error("regola fiscale: {0}")]
    Tax(#[from] TaxError),
    #[error("plus e minusvalenze: {0}")]
    Realized(#[from] RealizedError),
}

/// Un lotto aperto nella simulazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellLine {
    pub name: String,
    pub account: String,
    pub acquired_on: NaiveDate,
    pub quantity: Decimal,
    pub market_value: Money,
    pub cost: Money,
    /// Positivo = plusvalenza latente, negativo = minusvalenza latente.
    pub gain: Money,
    /// Falso quando il lotto non ha un prezzo e vale al costo.
    pub priced: bool,
}

/// Simulazione della vendita di tutte le posizioni aperte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellSimulatorReport {
    pub year: i32,
    pub as_of: NaiveDate,
    pub base: Currency,
    pub lines: Vec<SellLine>,
    pub lots: usize,
    pub total_value: Money,
    pub total_cost: Money,
    /// Somma algebrica dei risultati latenti delle righe.
    pub net_latent: Money,
    /// Solo i risultati positivi.
    pub latent_gains: Money,
    /// Solo i risultati negativi, in positivo.
    pub latent_losses: Money,
    pub prior_losses: Vec<crate::realized::CarryLoss>,
    pub compensable_loss: Option<Money>,
    pub taxable_gain: Option<Money>,
    pub tax_due: Option<Money>,
    pub net_after_tax: Option<Money>,
    pub rate: Option<Decimal>,
    pub empty: bool,
    pub missing: Vec<String>,
}

fn line(row: &LotRow) -> SellLine {
    SellLine {
        name: row.security_name.clone(),
        account: row.account.clone(),
        acquired_on: row.acquired_on,
        quantity: row.quantity_open,
        market_value: row.market_value,
        cost: row.cost,
        gain: row.unrealized_gain,
        priced: row.priced,
    }
}

/// Costruisce la simulazione. `rules` è presente solo se la regola è verificata.
pub fn sell_simulator(
    store: &cifra_store::Store,
    as_of: NaiveDate,
    base: Currency,
    rules: Option<&TaxRules>,
) -> Result<SellSimulatorReport, SellSimulatorError> {
    let year = as_of.year();
    let mut missing = Vec::new();
    let filter = LotsFilter {
        status: Some("open".into()),
        account_id: None,
        security_id: None,
    };
    let register: LotsRegister = lots_register(store, as_of, base, &filter)?;

    let mut lines: Vec<SellLine> = register
        .rows
        .iter()
        .filter(|row| row.quantity_open > Decimal::ZERO)
        .map(line)
        .collect();
    lines.sort_by(|left, right| left.name.cmp(&right.name));

    let mut total_value = Money::zero(base);
    let mut total_cost = Money::zero(base);
    let mut latent_gains = Money::zero(base);
    let mut latent_losses = Money::zero(base);
    for row in &lines {
        total_value = total_value.checked_add(row.market_value)?;
        total_cost = total_cost.checked_add(row.cost)?;
        if row.gain.is_negative() {
            latent_losses = latent_losses.checked_add(row.gain.checked_neg()?)?;
        } else {
            latent_gains = latent_gains.checked_add(row.gain)?;
        }
    }
    let net_latent = latent_gains.checked_sub(latent_losses)?;
    if lines.iter().any(|row| !row.priced) {
        missing.push("Un lotto senza prezzo è valutato al costo: il latente è nullo.".into());
    }
    if latent_losses.is_positive() {
        missing.push(
            "Le minusvalenze latenti non compensano le plusvalenze: contano solo quelle realizzate."
                .into(),
        );
    }

    let (prior_losses, carry) = match rules {
        None => {
            missing.push(
                "Regola fiscale non verificata: compensazione, imposta e netto non calcolati."
                    .into(),
            );
            (Vec::new(), None)
        }
        Some(rules) => {
            let mut notes = Vec::new();
            let prior = prior_capital_losses(store, as_of, base, rules, &mut notes)?;
            missing.extend(notes);
            let mut carry: Vec<crate::realized::CarryLoss> = prior
                .iter()
                .map(|loss| crate::realized::CarryLoss {
                    year: loss.year,
                    amount: loss.amount,
                    expiry_year: Some(loss.expiry_year(rules.losses_carry_years)),
                    expiring: loss.expiry_year(rules.losses_carry_years) <= year + 1,
                })
                .collect();
            carry.sort_by_key(|loss| loss.year);
            (carry.clone(), Some((prior, rules)))
        }
    };

    let (compensable_loss, taxable_gain, tax_due, net_after_tax, rate) = match carry {
        None => (None, None, None, None, None),
        Some((prior, rules)) => {
            let gross = if latent_gains.is_positive() {
                latent_gains
            } else {
                Money::zero(base)
            };
            let result = compensate(
                gross,
                &prior,
                year,
                rules.losses_carry_years,
                rules.capital_gains_rate,
            )?;
            let tax = result.tax;
            let net = total_value.checked_sub(tax)?;
            (
                Some(result.compensable_loss),
                Some(result.taxable_gain),
                Some(tax),
                Some(net),
                Some(rules.capital_gains_rate),
            )
        }
    };

    Ok(SellSimulatorReport {
        year,
        as_of,
        base,
        lots: lines.len(),
        lines,
        total_value,
        total_cost,
        net_latent,
        latent_gains,
        latent_losses,
        prior_losses,
        compensable_loss,
        taxable_gain,
        tax_due,
        net_after_tax,
        rate,
        empty: false,
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, CostMethod, Lot, LotDisposal, Security, SecurityKind,
    };
    use cifra_store::Store;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn rules() -> TaxRules {
        TaxRules {
            year: 2026,
            capital_gains_rate: Decimal::new(26, 2),
            government_bonds_rate: Decimal::new(125, 3),
            crypto_rate: Decimal::new(33, 2),
            stamp_duty_rate: Decimal::new(20, 4),
            ivafe_rate: Decimal::new(20, 4),
            ivie_rate: Decimal::new(76, 4),
            losses_carry_years: 4,
            source: "fixture".into(),
            verified_on: Some("2026-01-15".into()),
            verified_by: Some("test".into()),
            notes: None,
        }
    }

    fn store() -> (Store, Account, Security) {
        let mut store = Store::in_memory(SecretKey::from_bytes([71_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2022, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("ETF globale", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        (store, broker, security)
    }

    fn buy(
        store: &mut Store,
        broker: &Account,
        security: &Security,
        on: NaiveDate,
        qty: i64,
        unit_cost: Decimal,
    ) -> Lot {
        let lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(qty),
            unit_cost,
            Currency::EUR,
            on,
        );
        store.insert_lot(&lot).unwrap();
        lot
    }

    fn sell(store: &mut Store, lot: &Lot, on: NaiveDate, qty: i64, proceeds_minor: i64) {
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                qty: Decimal::from(qty),
                proceeds: Money::from_minor(proceeds_minor, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: on,
            })
            .unwrap();
    }

    fn price(store: &mut Store, security: &Security, on: NaiveDate, value: Decimal) {
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on,
                value,
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();
    }

    #[test]
    fn golden_16_1_tax_and_net_with_carry_loss() {
        let (mut store, broker, security) = store();
        // Lotto aperto: 10 quote a 50,00 € (costo 500,00 €).
        buy(
            &mut store,
            &broker,
            &security,
            date(2025, 3, 10),
            10,
            Decimal::from(50),
        );
        price(&mut store, &security, date(2026, 7, 1), Decimal::from(60));
        // Minusvalenza dell'anno precedente: 3 quote a 50,00 € vendute a 40,00 €.
        let loss = buy(
            &mut store,
            &broker,
            &security,
            date(2025, 1, 10),
            3,
            Decimal::from(50),
        );
        sell(&mut store, &loss, date(2025, 9, 1), 3, 12_000);

        let report =
            sell_simulator(&store, date(2026, 11, 30), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.lines.len(), 1);
        assert_eq!(report.total_value.minor(), 60_000);
        assert_eq!(report.total_cost.minor(), 50_000);
        assert_eq!(report.latent_gains.minor(), 10_000);
        assert_eq!(report.latent_losses.minor(), 0);
        // Compensazione 30,00 € dall'anno precedente.
        assert_eq!(report.compensable_loss.unwrap().minor(), 3_000);
        assert_eq!(report.taxable_gain.unwrap().minor(), 7_000);
        assert_eq!(report.tax_due.unwrap().minor(), 1_820);
        assert_eq!(report.net_after_tax.unwrap().minor(), 58_180);
        assert_eq!(report.rate, Some(Decimal::new(26, 2)));
    }

    #[test]
    fn without_verified_rules_bases_only() {
        let (mut store, broker, security) = store();
        buy(
            &mut store,
            &broker,
            &security,
            date(2025, 3, 10),
            10,
            Decimal::from(50),
        );
        price(&mut store, &security, date(2026, 7, 1), Decimal::from(60));
        let report = sell_simulator(&store, date(2026, 11, 30), Currency::EUR, None).unwrap();
        assert_eq!(report.total_value.minor(), 60_000);
        assert_eq!(report.latent_gains.minor(), 10_000);
        assert!(report.tax_due.is_none());
        assert!(report.net_after_tax.is_none());
        assert!(report.rate.is_none());
        assert!(report.prior_losses.is_empty());
        assert!(report
            .missing
            .iter()
            .any(|note| note.contains("non verificata")));
    }

    #[test]
    fn closed_lots_stay_out() {
        let (mut store, broker, security) = store();
        let lot = buy(
            &mut store,
            &broker,
            &security,
            date(2025, 3, 10),
            10,
            Decimal::from(50),
        );
        sell(&mut store, &lot, date(2026, 2, 1), 10, 60_000);
        let report = sell_simulator(&store, date(2026, 11, 30), Currency::EUR, None).unwrap();
        assert!(report.lines.is_empty());
        assert_eq!(report.lots, 0);
        assert_eq!(report.total_value.minor(), 0);
        assert_eq!(report.latent_gains.minor(), 0);
    }

    #[test]
    fn latent_losses_do_not_reduce_the_taxable_base() {
        let (mut store, broker, security) = store();
        // Lotto in guadagno e lotto in perdita.
        buy(
            &mut store,
            &broker,
            &security,
            date(2025, 3, 10),
            10,
            Decimal::from(50),
        );
        let other = Security::new("ETF emergente", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&other).unwrap();
        buy(
            &mut store,
            &broker,
            &other,
            date(2025, 4, 1),
            5,
            Decimal::from(120),
        );
        price(&mut store, &security, date(2026, 7, 1), Decimal::from(60));
        price(&mut store, &other, date(2026, 7, 1), Decimal::from(100));

        let report =
            sell_simulator(&store, date(2026, 11, 30), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.latent_gains.minor(), 10_000);
        assert_eq!(report.latent_losses.minor(), 10_000);
        assert_eq!(report.net_latent.minor(), 0);
        // Imponibile = sole plusvalenze latenti, senza compensazione: 100,00 €.
        assert_eq!(report.taxable_gain.unwrap().minor(), 10_000);
        assert_eq!(report.tax_due.unwrap().minor(), 2_600);
    }
}
