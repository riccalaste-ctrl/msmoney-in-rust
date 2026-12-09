//! FIS-4 — Prospetto di supporto alla dichiarazione.
//!
//! Il prospetto **non calcola nulla di nuovo**: prende le basi del quadro
//! dell'anno (`annual_tax_report`), le righe realizzate e i riporti
//! (`realized_report`) e li dispone per quadro, con la riga che ogni numero
//! occupa. Le imposte restano `None` senza regola verificata (`ADR 0006`).

use chrono::NaiveDate;
use cifra_money::{Currency, Money};
use thiserror::Error;

use crate::annual_tax::{annual_tax_report, AnnualTaxError};
use crate::realized::{realized_report, RealizedError};
use crate::tax::TaxRules;

/// Regola dichiarata in pagina.
pub const DECLARATION_RULE: &str = "Prospetto dei numeri dell'anno disposti per quadro: RL redditi diversi (plusvalenze e minusvalenze realizzate, saldo, minusvalenze pregresse compensate), RM redditi di capitale (proventi incassati), RW attività finanziarie con la quota estera e l'IVAFE, imposte (plusvalenze, bollo, totale). Ogni importo viene dai report del quadro dell'anno e delle plusvalenze realizzate: nessun calcolo nuovo. Le minusvalenze riportabili si elencano con l'anno di scadenza. Senza regola fiscale verificata (ADR 0006) le imposte restano assenti. I quadri sono un orientamento, non un modello: la compilazione spetta al contribuente o al commercialista.";

#[derive(Debug, Error)]
pub enum DeclarationError {
    #[error("quadro dell'anno: {0}")]
    Annual(#[from] AnnualTaxError),
    #[error("plus e minusvalenze: {0}")]
    Realized(#[from] RealizedError),
}

/// Una riga del prospetto: il quadro, la voce e l'importo quando esiste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationRow {
    pub quadro: &'static str,
    pub label: String,
    pub amount: Option<Money>,
    pub note: Option<String>,
}

/// Minusvalenza riportabile con l'anno in cui scade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationCarry {
    pub year: i32,
    pub amount: Money,
    pub expiry_year: Option<i32>,
}

/// Prospetto di supporto alla dichiarazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationReport {
    pub year: i32,
    pub as_of: NaiveDate,
    pub base: Currency,
    pub rows: Vec<DeclarationRow>,
    pub carry: Vec<DeclarationCarry>,
    pub missing: Vec<String>,
}

fn total(losses: &[crate::realized::CarryLoss], currency: Currency) -> Money {
    let minor: i64 = losses.iter().map(|loss| loss.amount.minor()).sum();
    Money::from_minor(minor, currency)
}

/// Costruisce il prospetto dai due report già esistenti.
pub fn declaration_support(
    store: &cifra_store::Store,
    as_of: NaiveDate,
    base: Currency,
    rules: Option<&TaxRules>,
) -> Result<DeclarationReport, DeclarationError> {
    let annual = annual_tax_report(store, as_of, base, rules)?;
    let realized = realized_report(store, as_of, base, rules)?;

    // Minusvalenze pregresse consumate nell'anno: differenza fra quelle
    // disponibili a inizio anno e quelle ancora residue dopo la compensazione.
    let prior = total(&realized.prior_losses, base);
    let rest = total(&realized.remaining_losses, base);
    let compensated = Money::from_minor(prior.minor() - rest.minor(), base);

    let row = |quadro: &'static str, label: &str, amount: Option<Money>, note: Option<String>| {
        DeclarationRow {
            quadro,
            label: label.to_string(),
            amount,
            note,
        }
    };

    let rows = vec![
        row(
            "RL",
            "Plusvalenze realizzate nell'anno",
            Some(annual.realized_gains),
            None,
        ),
        row(
            "RL",
            "Minusvalenze realizzate nell'anno",
            Some(annual.realized_losses),
            None,
        ),
        row("RL", "Saldo realizzato", Some(annual.net_realized), None),
        row(
            "RL",
            "Minusvalenze degli anni precedenti compensate",
            if rules.is_some() {
                Some(compensated)
            } else {
                None
            },
            if rules.is_some() {
                None
            } else {
                Some("Serve una regola fiscale verificata.".into())
            },
        ),
        row(
            "RM",
            "Proventi da capitale incassati",
            Some(annual.income),
            None,
        ),
        row(
            "RW",
            "Prodotti finanziari al 31 dicembre",
            Some(annual.financial_assets),
            None,
        ),
        row(
            "RW",
            "di cui con domicilio fiscale estero",
            Some(annual.foreign_financial_assets),
            None,
        ),
        row("RW", "IVAFE stimata", annual.ivafe, None),
        row(
            "IM",
            "Imposta sulle plusvalenze",
            annual.capital_gains_tax,
            None,
        ),
        row("IM", "Imposta di bollo", annual.stamp_duty, None),
        row("IM", "Totale imposte stimate", annual.total_tax, None),
    ];

    let carry = realized
        .remaining_losses
        .iter()
        .map(|loss| DeclarationCarry {
            year: loss.year,
            amount: loss.amount,
            expiry_year: loss.expiry_year,
        })
        .collect();

    let mut missing = annual.missing;
    missing.extend(realized.missing);
    if rules.is_none() {
        missing.push(
            "Regola fiscale dell'anno non verificata: imposte e compensazioni non stimate.".into(),
        );
    }

    Ok(DeclarationReport {
        year: annual.year,
        as_of: annual.as_of,
        base,
        rows,
        carry,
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
    use cifra_money::Money as Amount;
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

    fn store() -> (Store, Account, Security) {
        let mut store = Store::in_memory(SecretKey::from_bytes([83_u8; 32])).unwrap();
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
                proceeds: Amount::from_minor(proceeds_minor, Currency::EUR),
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

    fn amount(report: &DeclarationReport, label: &str) -> Option<i64> {
        report
            .rows
            .iter()
            .find(|row| row.label == label)
            .and_then(|row| row.amount)
            .map(|money| money.minor())
    }

    #[test]
    fn golden_17_1_prospect_rows() {
        let (mut store, broker, security) = store();
        // Lotto di 20 quote a 50,00 €; ne vendo 10 a 60,00 € (incasso 600,00 €).
        let lot = buy(
            &mut store,
            &broker,
            &security,
            date(2025, 3, 10),
            20,
            Decimal::from(50),
        );
        sell(&mut store, &lot, date(2026, 5, 4), 10, 60_000);
        price(&mut store, &security, date(2026, 11, 30), Decimal::from(60));

        let report =
            declaration_support(&store, date(2026, 11, 30), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.year, 2026);
        assert_eq!(
            amount(&report, "Plusvalenze realizzate nell'anno"),
            Some(10_000)
        );
        assert_eq!(
            amount(&report, "Minusvalenze realizzate nell'anno"),
            Some(0)
        );
        assert_eq!(amount(&report, "Saldo realizzato"), Some(10_000));
        assert_eq!(
            amount(&report, "Minusvalenze degli anni precedenti compensate"),
            Some(0)
        );
        assert_eq!(amount(&report, "Proventi da capitale incassati"), Some(0));
        // Restano 10 quote a 60,00 €: 600,00 € di prodotti finanziari.
        assert_eq!(
            amount(&report, "Prodotti finanziari al 31 dicembre"),
            Some(60_000)
        );
        assert_eq!(amount(&report, "IVAFE stimata"), Some(0));
        // 26 % di 100,00 € e 0,20 % di 600,00 €.
        assert_eq!(amount(&report, "Imposta sulle plusvalenze"), Some(2_600));
        assert_eq!(amount(&report, "Imposta di bollo"), Some(120));
        assert_eq!(amount(&report, "Totale imposte stimate"), Some(2_720));
        // I dati mancanti sono quelli dichiarati dal quadro dell'anno: nessuno
        // scarico escluso, quattro lacune elencate.
        assert!(!report
            .missing
            .iter()
            .any(|note| note.contains("senza lotto")));
        assert_eq!(report.missing.len(), 4);
    }

    #[test]
    fn without_verified_rules_taxes_and_compensation_absent() {
        let (mut store, broker, security) = store();
        let lot = buy(
            &mut store,
            &broker,
            &security,
            date(2025, 3, 10),
            20,
            Decimal::from(50),
        );
        sell(&mut store, &lot, date(2026, 5, 4), 10, 60_000);
        price(&mut store, &security, date(2026, 11, 30), Decimal::from(60));

        let report = declaration_support(&store, date(2026, 11, 30), Currency::EUR, None).unwrap();
        assert_eq!(amount(&report, "Saldo realizzato"), Some(10_000));
        assert_eq!(
            amount(&report, "Prodotti finanziari al 31 dicembre"),
            Some(60_000)
        );
        assert_eq!(amount(&report, "Imposta sulle plusvalenze"), None);
        assert_eq!(amount(&report, "Totale imposte stimate"), None);
        assert_eq!(
            amount(&report, "Minusvalenze degli anni precedenti compensate"),
            None
        );
        assert!(report
            .missing
            .iter()
            .any(|note| note.contains("non verificata")));
    }

    #[test]
    fn remaining_losses_listed_with_expiry() {
        let (mut store, broker, security) = store();
        // Minusvalenza del 2025: 3 quote a 50,00 € vendute a 40,00 €.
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
            declaration_support(&store, date(2026, 11, 30), Currency::EUR, Some(&rules())).unwrap();
        assert_eq!(report.carry.len(), 1);
        assert_eq!(report.carry[0].year, 2025);
        assert_eq!(report.carry[0].amount.minor(), 3_000);
        assert_eq!(report.carry[0].expiry_year, Some(2029));
    }
}
