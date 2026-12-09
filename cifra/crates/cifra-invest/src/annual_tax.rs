//! FIS-1 — Quadro fiscale dell'anno.
//!
//! Le imposte sono calcolate **solo** con una regola fiscale verificata
//! (`ADR 0006`). Senza regola il report espone le basi dichiarate e lascia
//! ogni imposta a `None`: nessun valore plausibile inventato.

use chrono::{Datelike, NaiveDate};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::StoreError;
use thiserror::Error;

use crate::portfolio::{portfolio, to_base, PortfolioError};
use crate::tax::{capital_gains_tax, ivafe, stamp_duty, TaxError, TaxRules};

/// Regola dichiarata in pagina.
pub const ANNUAL_TAX_RULE: &str = "Basi dell'anno dalle posizioni e dagli scarichi alla data: plusvalenze e minusvalenze realizzate nell'anno, proventi incassati, valore dei prodotti finanziari e quota con domicilio fiscale estero. Le imposte sono calcolate solo con una regola fiscale verificata (ADR 0006): plusvalenze nette positive all'aliquota dei redditi di capitale, bollo sul valore dei prodotti finanziari, IVAFE sulla quota estera. Ritenute su dividendi e cedole, titoli di Stato a aliquota ridotta, IVIE e IMU non sono calcolate: richiedono dati e regole non presenti. Stima di supporto, non una dichiarazione.";

#[derive(Debug, Error)]
pub enum AnnualTaxError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("portafoglio: {0}")]
    Portfolio(#[from] PortfolioError),
    #[error("regola fiscale: {0}")]
    Tax(#[from] TaxError),
}

/// Quadro fiscale di un anno, con le basi sempre esposte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnualTaxReport {
    pub year: i32,
    pub as_of: NaiveDate,
    pub base: Currency,
    pub realized_gains: Money,
    pub realized_losses: Money,
    pub net_realized: Money,
    pub income: Money,
    pub financial_assets: Money,
    pub foreign_financial_assets: Money,
    pub capital_gains_tax: Option<Money>,
    pub stamp_duty: Option<Money>,
    pub ivafe: Option<Money>,
    pub total_tax: Option<Money>,
    pub missing: Vec<String>,
}

fn zero_sum(currency: Currency) -> Money {
    Money::zero(currency)
}

fn add(total: &mut Money, value: Money) -> Result<(), AnnualTaxError> {
    *total = total.checked_add(value)?;
    Ok(())
}

/// Costruisce il quadro. `rules` è presente solo se la regola è verificata.
pub fn annual_tax_report(
    store: &cifra_store::Store,
    as_of: NaiveDate,
    base: Currency,
    rules: Option<&TaxRules>,
) -> Result<AnnualTaxReport, AnnualTaxError> {
    let year = as_of.year();
    let start = NaiveDate::from_ymd_opt(year, 1, 1)
        .ok_or_else(|| AnnualTaxError::Tax(TaxError::InvalidRules("anno non valido".into())))?;
    let mut missing = Vec::new();

    let lots = store.lots(None)?;
    let splits = store.lot_splits()?;
    let mut realized_gains = zero_sum(base);
    let mut realized_losses = zero_sum(base);
    for disposal in store.disposals()? {
        if disposal.disposed_on < start || disposal.disposed_on > as_of {
            continue;
        }
        let Some(lot) = lots.iter().find(|lot| lot.id == disposal.lot_id) else {
            missing.push(format!(
                "Scarico del {} senza lotto: plusvalenza esclusa.",
                disposal.disposed_on
            ));
            continue;
        };
        let cost = Money::from_major(
            disposal.qty * lot.unit_cost_at(disposal.disposed_on, &splits),
            disposal.proceeds.currency(),
            RoundingPolicy::HalfEven,
        )?;
        let gain = to_base(
            store,
            disposal.proceeds.checked_sub(cost)?,
            base,
            disposal.disposed_on,
        )?;
        if gain.is_negative() {
            add(&mut realized_losses, gain.checked_neg()?)?;
        } else {
            add(&mut realized_gains, gain)?;
        }
    }
    let net_realized = realized_gains.checked_sub(realized_losses)?;

    let mut income = zero_sum(base);
    for event in store.income_events(start, as_of, None)? {
        if event.kind == cifra_domain::IncomeEventKind::Rent {
            continue;
        }
        let Some(amount) = store
            .fx_at(event.gross.currency(), base, event.paid_on)?
            .map(|rate| cifra_domain::convert(event.gross, rate, base, RoundingPolicy::HalfEven))
            .transpose()?
        else {
            missing.push(format!(
                "Provento del {} escluso: cambio assente.",
                event.paid_on
            ));
            continue;
        };
        add(&mut income, amount)?;
    }

    let summary = portfolio(store, as_of, base)?;
    let securities = store.securities()?;
    let mut foreign_financial_assets = zero_sum(base);
    for position in &summary.positions {
        let Some(security) = securities
            .iter()
            .find(|item| item.id == position.security_id)
        else {
            continue;
        };
        match security.domicile.as_deref() {
            Some("IT") => {}
            Some(_) => add(&mut foreign_financial_assets, position.market_value)?,
            None => missing.push(format!(
                "{} senza domicilio fiscale: IVAFE non calcolata.",
                position.name
            )),
        }
    }

    missing.push(
        "Titoli di Stato e cripto-attività non separati: la plusvalenza usa l'aliquota unica."
            .into(),
    );
    missing.push("Ritenute su dividendi e cedole non calcolate.".into());
    missing.push(
        "IVIE e IMU non calcolate: manca il valore catastale degli immobili e la regola dedicata."
            .into(),
    );

    let (capital_tax, duty, foreign_tax, total_tax) = match rules {
        None => (None, None, None, None),
        Some(rules) => {
            let taxable = if net_realized.is_positive() {
                net_realized
            } else {
                zero_sum(base)
            };
            let capital = capital_gains_tax(taxable, rules.capital_gains_rate)?;
            let duty = stamp_duty(summary.total_value, rules.stamp_duty_rate)?;
            let foreign = ivafe(foreign_financial_assets, 365, rules.ivafe_rate)?;
            let total = capital.checked_add(duty)?.checked_add(foreign)?;
            (Some(capital), Some(duty), Some(foreign), Some(total))
        }
    };

    Ok(AnnualTaxReport {
        year,
        as_of,
        base,
        realized_gains,
        realized_losses,
        net_realized,
        income,
        financial_assets: summary.total_value,
        foreign_financial_assets,
        capital_gains_tax: capital_tax,
        stamp_duty: duty,
        ivafe: foreign_tax,
        total_tax,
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
    use rust_decimal::Decimal;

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

    fn store_with_trade() -> Store {
        let mut store = Store::in_memory(SecretKey::from_bytes([51_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let mut security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        security.domicile = Some("IT".into());
        store.insert_security(&security).unwrap();
        let lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_lot(&lot).unwrap();
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                qty: Decimal::from(4),
                proceeds: Money::from_minor(48_000, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 3, 1),
            })
            .unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 3, 10),
                value: Decimal::from(130),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();
        store
    }

    #[test]
    fn verified_rules_produce_the_declared_estimates() {
        let report = annual_tax_report(
            &store_with_trade(),
            date(2026, 12, 31),
            Currency::EUR,
            Some(&rules()),
        )
        .unwrap();
        assert_eq!(report.year, 2026);
        assert_eq!(report.realized_gains.minor(), 8_000);
        assert_eq!(report.realized_losses.minor(), 0);
        assert_eq!(report.net_realized.minor(), 8_000);
        assert_eq!(report.financial_assets.minor(), 78_000);
        assert_eq!(report.foreign_financial_assets.minor(), 0);
        assert_eq!(report.capital_gains_tax.unwrap().minor(), 2_080);
        assert_eq!(report.stamp_duty.unwrap().minor(), 156);
        assert_eq!(report.ivafe.unwrap().minor(), 0);
        assert_eq!(report.total_tax.unwrap().minor(), 2_236);
    }

    #[test]
    fn without_verified_rules_only_bases_are_exposed() {
        let report =
            annual_tax_report(&store_with_trade(), date(2026, 12, 31), Currency::EUR, None)
                .unwrap();
        assert_eq!(report.net_realized.minor(), 8_000);
        assert_eq!(report.capital_gains_tax, None);
        assert_eq!(report.stamp_duty, None);
        assert_eq!(report.total_tax, None);
        assert!(report.missing.iter().any(|line| line.contains("IVIE")));
    }

    #[test]
    fn losses_do_not_become_a_negative_tax() {
        let mut store = store_with_trade();
        let lot = store.lots(None).unwrap().remove(0);
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                qty: Decimal::from(1),
                proceeds: Money::from_minor(1_000, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 4, 1),
            })
            .unwrap();
        let report =
            annual_tax_report(&store, date(2026, 12, 31), Currency::EUR, Some(&rules())).unwrap();
        assert!(report.net_realized.is_negative());
        assert_eq!(report.capital_gains_tax.unwrap().minor(), 0);
    }
}
