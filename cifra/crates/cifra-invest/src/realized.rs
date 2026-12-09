//! FIS-2 — Plus e minusvalenze.
//!
//! Il report elenca le plusvalenze e le minusvalenze realizzate nell'anno,
//! il risultato latente delle posizioni aperte e le minusvalenze riportabili
//! con la loro scadenza. Il debito d'imposta nasce dalla compensazione con le
//! regole di `tax.rs` (più vecchia prima) e **solo** con una regola fiscale
//! verificata (ADR 0006): senza regola le basi restano dichiarate e imposte,
//! scadenze e credito restano `None`.

use chrono::{Datelike, NaiveDate};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::StoreError;
use rust_decimal::Decimal;
use thiserror::Error;

use crate::portfolio::{portfolio, to_base, PortfolioError};
use crate::tax::{capital_gains_tax, compensate, CapitalLoss, TaxError, TaxRules};

/// Regola dichiarata in pagina.
pub const REALIZED_RULE: &str = "Righe di scarico dai lotti dell'archivio: incasso meno costo del lotto scaricato alla data, convertito nella valuta base. Il risultato dell'anno è la somma algebrica delle righe; le minusvalenze degli anni precedenti si compensano dalla più vecchia e scadono con gli anni di riporto della regola fiscale. Il credito d'imposta è il risparmio potenziale sulle minusvalenze residue, non un rimborso. Senza regola fiscale verificata (ADR 0006) restano le basi, senza imposta, scadenze o credito. Stima di supporto, non una dichiarazione.";

#[derive(Debug, Error)]
pub enum RealizedError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("portafoglio: {0}")]
    Portfolio(#[from] PortfolioError),
    #[error("regola fiscale: {0}")]
    Tax(#[from] TaxError),
}

/// Una plusvalenza o minusvalenza realizzata: una riga di scarico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RealizedLine {
    pub disposed_on: NaiveDate,
    pub name: String,
    pub quantity: Decimal,
    pub proceeds: Money,
    pub cost: Money,
    /// Positivo = plusvalenza, negativo = minusvalenza.
    pub gain: Money,
}

/// Minusvalenza riportabile con la sua scadenza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarryLoss {
    pub year: i32,
    pub amount: Money,
    /// Ultimo anno compensabile: `None` se la regola fiscale non è disponibile.
    pub expiry_year: Option<i32>,
    /// Scade entro l'anno successivo a quello d'imposta.
    pub expiring: bool,
}

/// Plus e minusvalenze dell'anno, latenti e riportabili.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RealizedReport {
    pub year: i32,
    pub as_of: NaiveDate,
    pub base: Currency,
    pub realizations: Vec<RealizedLine>,
    pub realized_gains: Money,
    pub realized_losses: Money,
    pub net_realized: Money,
    pub latent_gains: Money,
    pub latent_losses: Money,
    pub net_latent: Money,
    /// Minusvalenze degli anni precedenti ancora compensabili a inizio anno.
    pub prior_losses: Vec<CarryLoss>,
    /// Minusvalenze residue dopo la compensazione dell'anno.
    pub remaining_losses: Vec<CarryLoss>,
    pub compensable_loss: Option<Money>,
    pub taxable_gain: Option<Money>,
    pub tax_debit: Option<Money>,
    /// Risparmio potenziale sulle minusvalenze residue all'aliquota della regola.
    pub tax_credit: Option<Money>,
    pub carry_years: Option<u32>,
    pub missing: Vec<String>,
    pub empty: bool,
}

fn year_bounds(year: i32) -> (NaiveDate, NaiveDate) {
    (
        NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or_default(),
        NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or_default(),
    )
}

/// Netto realizzato dell'anno `year` su tutti gli scarichi fino a fine anno.
fn year_net(
    store: &cifra_store::Store,
    year: i32,
    base: Currency,
    missing: &mut Vec<String>,
) -> Result<Money, RealizedError> {
    let (start, end) = year_bounds(year);
    let lots = store.lots(None)?;
    let splits = store.lot_splits()?;
    let mut net = Money::zero(base);
    for disposal in store.disposals()? {
        if disposal.disposed_on < start || disposal.disposed_on > end {
            continue;
        }
        let Some(lot) = lots.iter().find(|lot| lot.id == disposal.lot_id) else {
            missing.push(format!(
                "Scarico del {} senza lotto: escluso dal calcolo.",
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
        net = net.checked_add(gain)?;
    }
    Ok(net)
}

fn carry(amount: Money, year: i32, carry_years: Option<u32>, tax_year: i32) -> CarryLoss {
    let expiry_year = carry_years.map(|years| year + years as i32);
    CarryLoss {
        year,
        amount,
        expiry_year,
        expiring: expiry_year.is_some_and(|expiry| expiry <= tax_year + 1),
    }
}

/// Minusvalenze degli anni precedenti ancora compensabili all'anno di `as_of`,
/// dalla più vecchia. Condivisa con il simulatore «se vendo oggi» (FIS-3).
pub(crate) fn prior_capital_losses(
    store: &cifra_store::Store,
    as_of: NaiveDate,
    base: Currency,
    rules: &TaxRules,
    missing: &mut Vec<String>,
) -> Result<Vec<CapitalLoss>, RealizedError> {
    let year = as_of.year();
    let years = rules.losses_carry_years;
    let mut prior: Vec<CapitalLoss> = Vec::new();
    for past in (year - years as i32)..year {
        let net = year_net(store, past, base, missing)?;
        if net.is_negative() {
            prior.push(CapitalLoss {
                year: past,
                amount: net.checked_neg()?,
            });
        }
    }
    prior.retain(|loss| loss.is_available(year, years));
    prior.sort_by_key(|loss| loss.expiry_year(years));
    Ok(prior)
}

/// Costruisce il report. `rules` è presente solo se la regola è verificata.
pub fn realized_report(
    store: &cifra_store::Store,
    as_of: NaiveDate,
    base: Currency,
    rules: Option<&TaxRules>,
) -> Result<RealizedReport, RealizedError> {
    let year = as_of.year();
    let (start, _) = year_bounds(year);
    let mut missing = Vec::new();

    // Righe dell'anno: una per scarico, con costo del lotto scaricato.
    let lots = store.lots(None)?;
    let splits = store.lot_splits()?;
    let securities = store.securities()?;
    let mut realizations = Vec::new();
    let mut realized_gains = Money::zero(base);
    let mut realized_losses = Money::zero(base);
    for disposal in store.disposals()? {
        if disposal.disposed_on < start || disposal.disposed_on > as_of {
            continue;
        }
        let Some(lot) = lots.iter().find(|lot| lot.id == disposal.lot_id) else {
            missing.push(format!(
                "Scarico del {} senza lotto: riga esclusa.",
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
        let cost_base = to_base(store, cost, base, disposal.disposed_on)?;
        if gain.is_negative() {
            realized_losses = realized_losses.checked_add(gain.checked_neg()?)?;
        } else {
            realized_gains = realized_gains.checked_add(gain)?;
        }
        let name = securities
            .iter()
            .find(|security| security.id == lot.security_id)
            .map(|security| security.name.clone())
            .unwrap_or_else(|| lot.security_id.to_string());
        realizations.push(RealizedLine {
            disposed_on: disposal.disposed_on,
            name,
            quantity: disposal.qty,
            proceeds: to_base(store, disposal.proceeds, base, disposal.disposed_on)?,
            cost: cost_base,
            gain,
        });
    }
    realizations.sort_by_key(|line| line.disposed_on);
    let net_realized = realized_gains.checked_sub(realized_losses)?;

    let summary = portfolio(store, as_of, base)?;
    let mut latent_gains = Money::zero(base);
    let mut latent_losses = Money::zero(base);
    for position in &summary.positions {
        if position.unrealized_gain.is_negative() {
            latent_losses = latent_losses.checked_add(position.unrealized_gain.checked_neg()?)?;
        } else {
            latent_gains = latent_gains.checked_add(position.unrealized_gain)?;
        }
    }
    let net_latent = latent_gains.checked_sub(latent_losses)?;

    let carry_years = rules.map(|rules| rules.losses_carry_years);

    // Minusvalenze degli anni precedenti, dalla più vecchia.
    let mut prior: Vec<CapitalLoss> = Vec::new();
    if let Some(years) = carry_years {
        for past in (start.year() - years as i32)..year {
            let net = year_net(store, past, base, &mut missing)?;
            if net.is_negative() {
                prior.push(CapitalLoss {
                    year: past,
                    amount: net.checked_neg()?,
                });
            }
        }
        prior.retain(|loss| loss.is_available(year, years));
        prior.sort_by_key(|loss| loss.expiry_year(years));
    } else {
        missing.push(
            "Anni di riporto non disponibili: scadenze e credito restano vuoti senza regola fiscale."
                .into(),
        );
    }
    let prior_losses: Vec<CarryLoss> = prior
        .iter()
        .map(|loss| carry(loss.amount, loss.year, carry_years, year))
        .collect();

    let (compensable_loss, taxable_gain, tax_debit, tax_credit, remaining) = match rules {
        None => {
            missing.push(
                "Regola fiscale non verificata: debito, compensazione e credito non calcolati."
                    .into(),
            );
            (None, None, None, None, Vec::new())
        }
        Some(rules) => {
            let gross = if net_realized.is_positive() {
                net_realized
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
            let mut remaining: Vec<CapitalLoss> = result.remaining_losses.clone();
            if net_realized.is_negative() {
                remaining.push(CapitalLoss {
                    year,
                    amount: net_realized.checked_neg()?,
                });
            }
            remaining.sort_by_key(|loss| loss.expiry_year(rules.losses_carry_years));
            let remaining_total = remaining
                .iter()
                .try_fold(Money::zero(base), |total, loss| {
                    total.checked_add(loss.amount)
                })?;
            let credit = capital_gains_tax(remaining_total, rules.capital_gains_rate)?;
            let rows: Vec<CarryLoss> = remaining
                .iter()
                .map(|loss| carry(loss.amount, loss.year, carry_years, year))
                .collect();
            (
                Some(result.compensable_loss),
                Some(result.taxable_gain),
                Some(result.tax),
                Some(credit),
                rows,
            )
        }
    };

    Ok(RealizedReport {
        year,
        as_of,
        base,
        empty: realizations.is_empty() && summary.positions.is_empty(),
        realizations,
        realized_gains,
        realized_losses,
        net_realized,
        latent_gains,
        latent_losses,
        net_latent,
        prior_losses,
        remaining_losses: remaining,
        compensable_loss,
        taxable_gain,
        tax_debit,
        tax_credit,
        carry_years,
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
        let mut store = Store::in_memory(SecretKey::from_bytes([51_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2022, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let mut security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        security.domicile = Some("IT".into());
        store.insert_security(&security).unwrap();
        (store, broker, security)
    }

    fn buy(
        store: &mut Store,
        broker: &Account,
        security: &Security,
        on: NaiveDate,
        qty: i64,
    ) -> Lot {
        let lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(qty),
            Decimal::from(100),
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

    #[test]
    fn verified_rule_gives_tax_debit_and_latent_split() {
        let (mut store, broker, security) = store();
        let lot = buy(&mut store, &broker, &security, date(2026, 1, 1), 10);
        sell(&mut store, &lot, date(2026, 3, 1), 4, 48_000);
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

        let report =
            realized_report(&store, date(2026, 12, 31), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.year, 2026);
        assert_eq!(report.realizations.len(), 1);
        assert_eq!(report.realizations[0].quantity, Decimal::from(4));
        assert_eq!(report.realizations[0].proceeds.minor(), 48_000);
        assert_eq!(report.realizations[0].cost.minor(), 40_000);
        assert_eq!(report.realized_gains.minor(), 8_000);
        assert_eq!(report.realized_losses.minor(), 0);
        assert_eq!(report.net_realized.minor(), 8_000);
        // Sei quote restano aperte a 130: costo 600, valore 780.
        assert_eq!(report.latent_gains.minor(), 18_000);
        assert_eq!(report.latent_losses.minor(), 0);
        assert_eq!(report.net_latent.minor(), 18_000);
        assert_eq!(report.compensable_loss.unwrap().minor(), 0);
        assert_eq!(report.taxable_gain.unwrap().minor(), 8_000);
        assert_eq!(report.tax_debit.unwrap().minor(), 2_080);
        assert_eq!(report.tax_credit.unwrap().minor(), 0);
        assert_eq!(report.carry_years, Some(4));
        assert!(report.remaining_losses.is_empty());
        assert!(!report.empty);
    }

    #[test]
    fn without_verified_rule_only_bases_are_exposed() {
        let (mut store, broker, security) = store();
        let lot = buy(&mut store, &broker, &security, date(2026, 1, 1), 10);
        sell(&mut store, &lot, date(2026, 3, 1), 4, 48_000);

        let report = realized_report(&store, date(2026, 12, 31), Currency::EUR, None).unwrap();
        assert_eq!(report.net_realized.minor(), 8_000);
        assert_eq!(report.taxable_gain, None);
        assert_eq!(report.tax_debit, None);
        assert_eq!(report.tax_credit, None);
        assert_eq!(report.carry_years, None);
        assert!(report.remaining_losses.is_empty());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("non verificata")));
    }

    #[test]
    fn prior_losses_offset_gains_oldest_first_and_leave_credit() {
        let (mut store, broker, security) = store();
        // 2023: perdita di 800 (10 quote a costo 100 vendute per 200).
        let lost = buy(&mut store, &broker, &security, date(2022, 6, 1), 10);
        sell(&mut store, &lost, date(2023, 2, 1), 10, 20_000);
        // 2026: guadagno di 500 (10 quote a costo 100 vendute per 1.500).
        let gained = buy(&mut store, &broker, &security, date(2024, 1, 2), 10);
        sell(&mut store, &gained, date(2026, 2, 10), 10, 150_000);

        let report =
            realized_report(&store, date(2026, 12, 31), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.net_realized.minor(), 50_000);
        assert_eq!(report.prior_losses.len(), 1);
        assert_eq!(report.prior_losses[0].year, 2023);
        assert_eq!(report.prior_losses[0].amount.minor(), 80_000);
        // 2023 + 4 anni: ultimo anno compensabile 2027, in scadenza.
        assert_eq!(report.prior_losses[0].expiry_year, Some(2027));
        assert!(report.prior_losses[0].expiring);
        assert_eq!(report.compensable_loss.unwrap().minor(), 50_000);
        assert_eq!(report.taxable_gain.unwrap().minor(), 0);
        assert_eq!(report.tax_debit.unwrap().minor(), 0);
        // Restano 300 di minusvalenza: risparmio potenziale 26 % = 78.
        assert_eq!(report.remaining_losses.len(), 1);
        assert_eq!(report.remaining_losses[0].amount.minor(), 30_000);
        assert_eq!(report.tax_credit.unwrap().minor(), 7_800);
        assert!(!report.empty);
    }

    #[test]
    fn current_year_loss_becomes_a_credit() {
        let (mut store, broker, security) = store();
        let lot = buy(&mut store, &broker, &security, date(2026, 1, 2), 10);
        sell(&mut store, &lot, date(2026, 5, 5), 10, 90_000);

        let report =
            realized_report(&store, date(2026, 12, 31), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.realized_gains.minor(), 0);
        assert_eq!(report.realized_losses.minor(), 10_000);
        assert_eq!(report.net_realized.minor(), -10_000);
        assert_eq!(report.taxable_gain.unwrap().minor(), 0);
        assert_eq!(report.tax_debit.unwrap().minor(), 0);
        assert_eq!(report.remaining_losses.len(), 1);
        assert_eq!(report.remaining_losses[0].year, 2026);
        assert_eq!(report.remaining_losses[0].expiry_year, Some(2030));
        assert!(!report.remaining_losses[0].expiring);
        assert_eq!(report.tax_credit.unwrap().minor(), 2_600);
    }

    #[test]
    fn empty_archive_declares_the_empty_state() {
        let (store, _, _) = store();
        let report =
            realized_report(&store, date(2026, 12, 31), Currency::EUR, Some(&rules())).unwrap();
        assert!(report.empty);
        assert!(report.realizations.is_empty());
        assert_eq!(report.net_realized.minor(), 0);
        assert_eq!(report.net_latent.minor(), 0);
    }
}
