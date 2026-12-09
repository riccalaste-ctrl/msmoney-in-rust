//! INV-7 — Costi: TER, commissioni, bollo e impatto composto.
//!
//! Il report aggrega i costi annui noti del portafoglio alla data e, quando
//! l'utente sceglie un rendimento lordo ipotetico, proietta il costo composto
//! su 10, 20 e 30 anni. Nessuna stima: gli strumenti senza TER sono esclusi
//! da media e totale e dichiarati, il bollo è calcolato solo con una regola
//! fiscale verificata (ADR 0006) e le commissioni sono quelle registrate
//! negli ultimi 12 mesi che terminano alla data.

use chrono::{Days, Months, NaiveDate};
use cifra_domain::Period;
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::{Store, StoreError};
use rust_decimal::Decimal;
use std::collections::BTreeSet;
use thiserror::Error;

use crate::portfolio::{period_performance, portfolio, to_base, PortfolioError};
use crate::returns::ter_cost;
use crate::tax::{stamp_duty, TaxError, TaxRules};

/// Orizzonti dell'impatto composto (SITEMAP §3.5).
pub const COSTS_HORIZONS: [u32; 3] = [10, 20, 30];

/// Regola dichiarata in pagina.
pub const COSTS_RULE: &str = "Costo TER annuo = valore × TER per gli strumenti con TER; gli strumenti senza TER sono esclusi da media ponderata e totale e dichiarati. Commissioni annue = commissioni registrate negli ultimi 12 mesi che terminano alla data, una sola volta per scrittura. Bollo = valore dei prodotti finanziari × aliquota, solo con regola fiscale verificata (ADR 0006); senza regola il totale è parziale. Impatto composto = capitalizzazione annua con costi a fine anno: il costo annuo riduce il rendimento lordo (g − c). Scenario simulato, non previsione: nessuna inflazione, nessuna imposta sulle plusvalenze, TER costante nel tempo.";

/// Portafoglio vuoto alla data.
pub const COSTS_EMPTY: &str = "Nessuna posizione in portafoglio alla data.";

pub const COSTS_STAMP_DUTY_UNAVAILABLE: &str =
    "Bollo non disponibile: regola fiscale non verificata (ADR 0006).";

pub const COSTS_IMPACT_NO_RETURN: &str =
    "Impatto composto assente: scegli un rendimento lordo ipotetico.";

/// Ipotesi scelte dall'utente per l'impatto composto. Il rendimento lordo è
/// obbligatorio per la sezione: se assente, l'impatto resta vuoto e la
/// pagina dichiara il motivo. Il versamento annuo è 0 € se non indicato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostAssumptions {
    /// Rendimento lordo atteso annuo, frazione (es. 0,05 = 5 %).
    pub gross_return: Option<Decimal>,
    /// Versamento annuo futuro, versato a fine anno.
    pub annual_contribution: Money,
}

impl CostAssumptions {
    pub fn new(gross_return: Option<Decimal>, annual_contribution: Money) -> Self {
        Self {
            gross_return,
            annual_contribution,
        }
    }
}

/// Una riga della tavola dei costi: uno strumento del portafoglio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostLine {
    pub security_id: cifra_domain::SecurityId,
    pub name: String,
    pub value: Money,
    /// TER annuo, frazione; assente quando lo strumento non ha TER.
    pub ter: Option<Decimal>,
    /// Costo TER annuo; assente quando lo strumento non ha TER.
    pub annual_cost: Option<Money>,
    /// Vero quando il TER è noto e la riga entra in media e totale.
    pub covered: bool,
}

/// Impatto composto su un orizzonte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundImpact {
    pub years: u32,
    pub gross_final: Money,
    pub net_final: Money,
    /// Valore finale lordo − valore finale netto.
    pub drag: Money,
    /// Costo annuo × anni: riferimento didattico, non somma dei costi reali.
    pub simple_cumulative_cost: Money,
}

/// Report completo dei costi alla data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostsReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub total_value: Money,
    pub lines: Vec<CostLine>,
    /// TER medio ponderato solo sul valore coperto; assente senza TER.
    pub ter_weighted: Option<Decimal>,
    pub ter_annual_cost: Money,
    /// Quota del portafoglio coperta da un TER, frazione in [0, 1].
    pub coverage: Decimal,
    pub uncovered_value: Money,
    pub fees_annual: Money,
    pub fees_period_start: NaiveDate,
    pub fees_period_end: NaiveDate,
    /// Scritture con commissioni nel periodo (una per `entry_id`).
    pub fees_operations: usize,
    /// Base del bollo: valore dei prodotti finanziari alla data.
    pub stamp_duty_base: Money,
    pub stamp_duty: Option<Money>,
    pub stamp_duty_rate: Option<Decimal>,
    pub total_annual_cost: Money,
    /// Vero quando il bollo è assente: il totale copre solo le voci note.
    pub total_is_partial: bool,
    /// Costo totale annuo noto / valore del portafoglio; assente se nullo.
    pub annual_cost_rate: Option<Decimal>,
    pub impact: Vec<CompoundImpact>,
    /// Motivo dell'assenza dell'impatto (rendimento non scelto o vuoto).
    pub impact_absent_reason: Option<&'static str>,
    pub missing: Vec<String>,
    pub empty: Option<&'static str>,
    pub rule: &'static str,
}

/// Errori del report costi.
#[derive(Debug, Error)]
pub enum CostsError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("portafoglio: {0}")]
    Portfolio(#[from] PortfolioError),
    #[error("regola fiscale: {0}")]
    Tax(#[from] TaxError),
    #[error("periodo non valido")]
    InvalidPeriod,
}

/// `(1 + tasso)^anni` con aritmetica `Decimal` esatta: nessuna potenza in
/// virgola mobile, nessun arrotondamento intermedio.
fn pow_one_plus(rate: Decimal, years: u32) -> Decimal {
    let base = Decimal::ONE + rate;
    let mut factor = Decimal::ONE;
    for _ in 0..years {
        factor *= base;
    }
    factor
}

/// Valore finale con capitalizzazione annua e versamento a fine anno:
/// `V0·(1+r)^n + C·((1+r)^n − 1)/r`, oppure `V0 + C·n` quando `r = 0`.
fn future_value(
    initial: Money,
    rate: Decimal,
    contribution: Money,
    years: u32,
) -> Result<Money, CostsError> {
    let base = initial.currency();
    let factor = pow_one_plus(rate, years);
    let grown = Money::from_major(
        initial.to_decimal() * factor,
        base,
        RoundingPolicy::HalfEven,
    )?;
    if rate.is_zero() {
        let added = contribution.checked_mul_int(i64::from(years))?;
        return Ok(grown.checked_add(added)?);
    }
    let annuity = Money::from_major(
        contribution.to_decimal() * (factor - Decimal::ONE) / rate,
        base,
        RoundingPolicy::HalfEven,
    )?;
    Ok(grown.checked_add(annuity)?)
}

/// Impatto composto su un orizzonte: valore finale lordo (rendimento `g`),
/// netto (rendimento `g − c`, dove `c` è il costo annuo sul valore) e
/// differenza. Con `g − c ≤ 0` non c'è panico: la formula resta definita
/// finché `g − c > −1`; sotto, il valore netto non è calcolabile e il
/// chiamante lo dichiara.
pub fn compound_impact(
    initial_value: Money,
    annual_cost: Money,
    gross_return: Decimal,
    annual_contribution: Money,
    years: u32,
) -> Result<CompoundImpact, CostsError> {
    let cost_rate = if initial_value.is_zero() {
        Decimal::ZERO
    } else {
        Decimal::from(annual_cost.minor()) / Decimal::from(initial_value.minor())
    };
    let net_rate = gross_return - cost_rate;
    let gross_final = future_value(initial_value, gross_return, annual_contribution, years)?;
    // La potenza è una moltiplicazione ripetuta: resta definita anche con
    // rendimento netto negativo, finché `1 + tasso` non è zero al primo
    // fattore; nessun panico per `g − c ≤ 0`.
    let net_final = future_value(initial_value, net_rate, annual_contribution, years)?;
    let drag = gross_final.checked_sub(net_final)?;
    let simple_cumulative_cost = annual_cost.checked_mul_int(i64::from(years))?;
    Ok(CompoundImpact {
        years,
        gross_final,
        net_final,
        drag,
        simple_cumulative_cost,
    })
}

/// Costruisce il report dei costi. `rules` è presente solo se la regola è
/// verificata: il motore ricontrolla `is_verified` e senza verifica il bollo
/// resta `None` (ADR 0006, mai calcolato dal seed).
pub fn costs_report(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    rules: Option<&TaxRules>,
    assumptions: CostAssumptions,
) -> Result<CostsReport, CostsError> {
    let summary = portfolio(store, as_of, base)?;
    let securities = store.securities()?;
    let mut missing = Vec::new();
    let mut lines = Vec::new();
    let mut covered_minor = 0_i64;
    let mut ter_minor = 0_i64;
    let mut uncovered_minor = 0_i64;

    for position in &summary.positions {
        let ter = securities
            .iter()
            .find(|item| item.id == position.security_id)
            .and_then(|security| security.ter);
        match ter {
            Some(ter) => {
                let cost = ter_cost(position.market_value, ter).map_err(|error| match error {
                    crate::returns::ReturnError::Money(inner) => CostsError::Money(inner),
                    _ => CostsError::InvalidPeriod,
                })?;
                covered_minor = covered_minor.saturating_add(position.market_value.minor());
                ter_minor = ter_minor.saturating_add(cost.minor());
                lines.push(CostLine {
                    security_id: position.security_id,
                    name: position.name.clone(),
                    value: position.market_value,
                    ter: Some(ter),
                    annual_cost: Some(cost),
                    covered: true,
                });
            }
            None => {
                uncovered_minor = uncovered_minor.saturating_add(position.market_value.minor());
                missing.push(format!("{} · senza TER.", position.name));
                lines.push(CostLine {
                    security_id: position.security_id,
                    name: position.name.clone(),
                    value: position.market_value,
                    ter: None,
                    annual_cost: None,
                    covered: false,
                });
            }
        }
    }

    let ter_weighted = if covered_minor > 0 {
        Some(Decimal::from(ter_minor) / Decimal::from(covered_minor))
    } else {
        None
    };
    let ter_annual_cost = Money::from_minor(ter_minor, base);
    let uncovered_value = Money::from_minor(uncovered_minor, base);
    let coverage = if summary.total_value.is_zero() {
        Decimal::ZERO
    } else {
        Decimal::from(covered_minor) / Decimal::from(summary.total_value.minor())
    };

    // Commissioni annue: ultimi 12 mesi che terminano alla data. La somma è
    // la stessa di `period_performance.fees` sullo stesso intervallo: una
    // sola volta per `entry_id`, in valuta base alla data del movimento.
    let fees_start = as_of
        .checked_sub_months(Months::new(12))
        .and_then(|date| date.checked_add_days(Days::new(1)))
        .unwrap_or(as_of);
    let fees_period = Period::new(fees_start, as_of).map_err(|_| CostsError::InvalidPeriod)?;
    let performance = period_performance(store, fees_period, base)?;
    let fees_annual = performance.fees;
    let mut fee_entries = BTreeSet::new();
    for movement in store.security_movements(Some(as_of))? {
        if movement.on >= fees_start && movement.fees.minor() != 0 {
            fee_entries.insert(movement.entry_id);
        }
    }
    let fees_operations = fee_entries.len();

    // Bollo: solo con regola verificata. La base è il valore dei prodotti
    // finanziari alla data, come in FIS-1.
    let verified = rules.filter(|rules| rules.is_verified());
    let (stamp_duty_amount, stamp_duty_rate) = match verified {
        Some(rules) => (
            Some(stamp_duty(summary.total_value, rules.stamp_duty_rate)?),
            Some(rules.stamp_duty_rate),
        ),
        None => {
            missing.push(COSTS_STAMP_DUTY_UNAVAILABLE.to_string());
            (None, None)
        }
    };

    let mut total_annual_cost = ter_annual_cost.checked_add(fees_annual)?;
    if let Some(duty) = stamp_duty_amount {
        total_annual_cost = total_annual_cost.checked_add(duty)?;
    }
    let total_is_partial = stamp_duty_amount.is_none();
    let annual_cost_rate = if summary.total_value.is_zero() {
        None
    } else {
        Some(Decimal::from(total_annual_cost.minor()) / Decimal::from(summary.total_value.minor()))
    };

    let empty = if summary.positions.is_empty() {
        Some(COSTS_EMPTY)
    } else {
        None
    };

    // Impatto composto: serve un rendimento lordo scelto e un valore iniziale.
    let contribution = if assumptions.annual_contribution.currency() == base {
        assumptions.annual_contribution
    } else {
        to_base(store, assumptions.annual_contribution, base, as_of)?
    };
    let (impact, impact_absent_reason) = match (assumptions.gross_return, empty) {
        (Some(gross), None) => {
            let mut points = Vec::with_capacity(COSTS_HORIZONS.len());
            for years in COSTS_HORIZONS {
                points.push(compound_impact(
                    summary.total_value,
                    total_annual_cost,
                    gross,
                    contribution,
                    years,
                )?);
            }
            (points, None)
        }
        (None, None) => (Vec::new(), Some(COSTS_IMPACT_NO_RETURN)),
        (_, Some(_)) => (Vec::new(), Some(COSTS_EMPTY)),
    };

    Ok(CostsReport {
        as_of,
        base,
        total_value: summary.total_value,
        lines,
        ter_weighted,
        ter_annual_cost,
        coverage,
        uncovered_value,
        fees_annual,
        fees_period_start: fees_start,
        fees_period_end: as_of,
        fees_operations,
        stamp_duty_base: summary.total_value,
        stamp_duty: stamp_duty_amount,
        stamp_duty_rate,
        total_annual_cost,
        total_is_partial,
        annual_cost_rate,
        impact,
        impact_absent_reason,
        missing,
        empty,
        rule: COSTS_RULE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, EntryId, EntrySource, EntryStatus, JournalEntry, Lot, Posting,
        PricePoint, Security, SecurityKind,
    };
    use std::str::FromStr;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn verified_rules() -> TaxRules {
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

    fn unverified_rules() -> TaxRules {
        let mut rules = verified_rules();
        rules.verified_on = None;
        rules.verified_by = None;
        rules
    }

    /// Portafoglio golden §4: A 60.000 € TER 0,20 %, B 30.000 € TER 0,10 %,
    /// C 10.000 € senza TER; una commissione di 45,00 € a giugno 2026.
    fn store_golden() -> Store {
        let mut store = Store::in_memory(SecretKey::from_bytes([61_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let expenses = Account::new(
            AccountKind::Expense,
            "Commissioni",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        store.insert_account(&expenses).unwrap();

        let mut etf_a = Security::new("ETF azionario", SecurityKind::Etf, Currency::EUR);
        etf_a.ter = Some(Decimal::from_str("0.0020").unwrap());
        let mut etf_b = Security::new("ETF obbligazionario", SecurityKind::Etf, Currency::EUR);
        etf_b.ter = Some(Decimal::from_str("0.0010").unwrap());
        let stock_c = Security::new("Azione singola", SecurityKind::Stock, Currency::EUR);
        store.insert_security(&etf_a).unwrap();
        store.insert_security(&etf_b).unwrap();
        store.insert_security(&stock_c).unwrap();

        for (security, qty) in [(etf_a.id, 600), (etf_b.id, 300), (stock_c.id, 100)] {
            store
                .insert_lot(&Lot::new(
                    security,
                    broker.id,
                    Decimal::from(qty),
                    Decimal::from(100),
                    Currency::EUR,
                    date(2025, 1, 1),
                ))
                .unwrap();
            store
                .upsert_price(&PricePoint {
                    security_id: security,
                    on: date(2026, 12, 31),
                    value: Decimal::from(100),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }

        // Acquisto con commissione 45,00 € nella stessa scrittura: il
        // movimento titoli registra le commissioni una sola volta.
        let entry_id = EntryId::new();
        let buy = JournalEntry {
            id: entry_id,
            booked_on: date(2026, 6, 15),
            value_on: date(2026, 6, 15),
            payee_id: None,
            memo: "Acquisto".into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings: vec![
                Posting::new(entry_id, broker.id, euros(100_000)).with_security(
                    Decimal::from(10),
                    Decimal::from(100),
                    None,
                ),
                Posting::new(entry_id, cash.id, euros(-104_500)),
                Posting::new(entry_id, expenses.id, euros(4_500)),
            ],
        };
        store.insert_entry(&buy).unwrap();
        store
    }

    fn assumptions(gross: &str) -> CostAssumptions {
        CostAssumptions::new(
            Some(Decimal::from_str(gross).unwrap()),
            Money::zero(Currency::EUR),
        )
    }

    #[test]
    fn golden_20_costi_e_impatto_composto() {
        let store = store_golden();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            assumptions("0.05"),
        )
        .unwrap();

        assert_eq!(report.total_value.minor(), 10_000_000);
        assert_eq!(report.lines.len(), 3);
        let line_a = report
            .lines
            .iter()
            .find(|line| line.name == "ETF azionario")
            .unwrap();
        assert_eq!(line_a.annual_cost.unwrap().minor(), 12_000);
        let line_b = report
            .lines
            .iter()
            .find(|line| line.name == "ETF obbligazionario")
            .unwrap();
        assert_eq!(line_b.annual_cost.unwrap().minor(), 3_000);
        let line_c = report
            .lines
            .iter()
            .find(|line| line.name == "Azione singola")
            .unwrap();
        assert!(!line_c.covered);
        assert!(line_c.annual_cost.is_none());
        assert_eq!(report.ter_annual_cost.minor(), 15_000);
        assert_eq!(report.uncovered_value.minor(), 1_000_000);
        // TER medio ponderato sul coperto: 150 / 90.000 = 0,1667 %.
        assert_eq!(
            report.ter_weighted.unwrap().round_dp(6),
            Decimal::from_str("0.001667").unwrap()
        );
        // Copertura: 90.000 / 100.000 = 90 %.
        assert_eq!(report.coverage, Decimal::from_str("0.9").unwrap());
        assert_eq!(report.fees_annual.minor(), 4_500);
        assert_eq!(report.fees_period_start, date(2026, 1, 1));
        assert_eq!(report.fees_period_end, date(2026, 12, 31));
        assert_eq!(report.fees_operations, 1);
        // Bollo assente senza regola verificata: totale parziale.
        assert!(report.stamp_duty.is_none());
        assert!(report.stamp_duty_rate.is_none());
        assert!(report.total_is_partial);
        assert_eq!(report.total_annual_cost.minor(), 19_500);
        assert_eq!(
            report.annual_cost_rate.unwrap(),
            Decimal::from_str("0.00195").unwrap()
        );
        assert!(report.empty.is_none());
        assert!(report.impact_absent_reason.is_none());
        assert_eq!(report.impact.len(), 3);

        let expected = [
            (10, 16_288_946, 15_988_953, 299_993),
            (20, 26_532_977, 25_564_661, 968_316),
            (30, 43_219_424, 40_875_217, 2_344_207),
        ];
        for (years, gross, net, drag) in expected {
            let point = report
                .impact
                .iter()
                .find(|point| point.years == years)
                .unwrap();
            assert_eq!(point.gross_final.minor(), gross, "lordo {years} anni");
            assert_eq!(point.net_final.minor(), net, "netto {years} anni");
            assert_eq!(point.drag.minor(), drag, "drag {years} anni");
            assert_eq!(
                point.simple_cumulative_cost.minor(),
                19_500 * i64::from(years),
                "costo semplice {years} anni"
            );
        }
    }

    #[test]
    fn golden_20_ramo_con_bollo_verificato() {
        let store = store_golden();
        let rules = verified_rules();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            Some(&rules),
            assumptions("0.05"),
        )
        .unwrap();

        assert_eq!(report.stamp_duty.unwrap().minor(), 20_000);
        assert_eq!(
            report.stamp_duty_rate.unwrap(),
            Decimal::from_str("0.0020").unwrap()
        );
        assert!(!report.total_is_partial);
        assert_eq!(report.total_annual_cost.minor(), 39_500);
        let expected_net = [(10, 15_686_442), (20, 24_606_445), (30, 38_598_757)];
        for (years, net) in expected_net {
            let point = report
                .impact
                .iter()
                .find(|point| point.years == years)
                .unwrap();
            assert_eq!(point.net_final.minor(), net, "netto {years} anni");
        }
    }

    #[test]
    fn bollo_mai_dal_seed_non_verificato() {
        let store = store_golden();
        let rules = unverified_rules();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            Some(&rules),
            assumptions("0.05"),
        )
        .unwrap();
        assert!(report.stamp_duty.is_none());
        assert!(report.total_is_partial);
        assert_eq!(report.total_annual_cost.minor(), 19_500);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(COSTS_STAMP_DUTY_UNAVAILABLE)));
    }

    #[test]
    fn rendimento_non_scelto_lascia_l_impatto_assente() {
        let store = store_golden();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            CostAssumptions::new(None, Money::zero(Currency::EUR)),
        )
        .unwrap();
        assert!(report.impact.is_empty());
        assert_eq!(report.impact_absent_reason, Some(COSTS_IMPACT_NO_RETURN));
        // I costi annui restano calcolati anche senza ipotesi di rendimento.
        assert_eq!(report.total_annual_cost.minor(), 19_500);
    }

    #[test]
    fn portafoglio_vuoto_dichiara_costi_non_calcolabili() {
        let store = Store::in_memory(SecretKey::from_bytes([62_u8; 32])).unwrap();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            assumptions("0.05"),
        )
        .unwrap();
        assert_eq!(report.empty, Some(COSTS_EMPTY));
        assert!(report.total_value.is_zero());
        assert!(report.ter_annual_cost.is_zero());
        assert!(report.fees_annual.is_zero());
        assert!(report.ter_weighted.is_none());
        assert_eq!(report.coverage, Decimal::ZERO);
        assert!(report.impact.is_empty());
        assert!(report.total_is_partial);
    }

    #[test]
    fn commissioni_contate_una_sola_volta_per_scrittura() {
        let mut store = store_golden();
        let broker = store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Titoli")
            .unwrap();
        let cash = store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Contanti")
            .unwrap();
        let expenses = store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Commissioni")
            .unwrap();
        // Due gambe titoli nella stessa scrittura, una sola commissione:
        // i movimenti sono due ma la commissione si conta una volta.
        let entry_id = EntryId::new();
        let swap = JournalEntry {
            id: entry_id,
            booked_on: date(2026, 9, 10),
            value_on: date(2026, 9, 10),
            payee_id: None,
            memo: "Permuta".into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings: vec![
                Posting::new(entry_id, broker.id, euros(50_000)).with_security(
                    Decimal::from(5),
                    Decimal::from(100),
                    None,
                ),
                Posting::new(entry_id, broker.id, euros(-50_000)).with_security(
                    Decimal::from(5),
                    Decimal::from(100),
                    None,
                ),
                Posting::new(entry_id, expenses.id, euros(1_000)),
                Posting::new(entry_id, cash.id, euros(-1_000)),
            ],
        };
        // I posting devono riferirsi a titoli diversi per non duplicare la
        // gamba: le due gambe hanno versi opposti nella stessa scrittura.
        store.insert_entry(&swap).unwrap();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            assumptions("0.05"),
        )
        .unwrap();
        // 45,00 € dell'acquisto + 10,00 € della permuta, non il doppio.
        assert_eq!(report.fees_annual.minor(), 5_500);
        assert_eq!(report.fees_operations, 2);
    }

    #[test]
    fn rendimento_minore_del_costo_non_va_in_panico() {
        let store = store_golden();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            assumptions("0.001"),
        )
        .unwrap();
        assert_eq!(report.impact.len(), 3);
        for point in &report.impact {
            // Con rendimento netto negativo il valore netto scende sotto
            // quello iniziale ma resta positivo e sotto il lordo.
            assert!(point.net_final.minor() > 0);
            assert!(point.net_final.minor() < point.gross_final.minor());
            assert!(point.drag.minor() > 0);
        }
    }

    #[test]
    fn impatto_composto_con_versamenti_annui() {
        let store = store_golden();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            CostAssumptions::new(Some(Decimal::from_str("0.05").unwrap()), euros(120_000)),
        )
        .unwrap();
        let point = report
            .impact
            .iter()
            .find(|point| point.years == 10)
            .unwrap();
        // Lordo: 100.000 × 1,05^10 + 1.200 × ((1,05^10 − 1) / 0,05).
        assert_eq!(point.gross_final.minor(), 17_798_293);
        assert!(point.net_final.minor() < point.gross_final.minor());
        assert!(point.net_final.minor() > 17_000_000);
    }

    #[test]
    fn rendimento_zero_usa_la_somma_dei_versamenti() {
        let point = compound_impact(
            euros(10_000_000),
            euros(19_500),
            Decimal::ZERO,
            euros(120_000),
            10,
        )
        .unwrap();
        assert_eq!(point.gross_final.minor(), 11_200_000);
        // Netto: il costo riduce il rendimento a −0,195 % annuo.
        assert!(point.net_final.minor() < point.gross_final.minor());
        assert_eq!(point.simple_cumulative_cost.minor(), 195_000);
    }

    /// Invarianti §2.4 su portafogli generati in modo deterministico (nessuna
    /// dipendenza aggiuntiva: sequenza pseudo-casuale con seme fisso).
    #[test]
    fn invarianti_su_portafogli_generati() {
        let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for case in 0..24 {
            let mut store =
                Store::in_memory(SecretKey::from_bytes([70_u8 + (case as u8 % 8); 32])).unwrap();
            let broker = Account::new(
                AccountKind::SecurityHolding,
                "Titoli",
                Currency::EUR,
                date(2025, 1, 1),
            );
            store.insert_account(&broker).unwrap();
            let mut expected_ter = 0_i64;
            let mut covered = 0_i64;
            let mut total = 0_i64;
            let count = 1 + (next() % 5) as usize;
            for index in 0..count {
                // Valore in centesimi, multiplo di 10.000: con quantità
                // `value_minor / 10.000` e prezzo 100 € il valore di mercato
                // in centesimi è esattamente `value_minor`.
                let value_minor = (1000 + (next() % 9000) as i64) * 10_000;
                let has_ter = next() % 3 != 0;
                let mut security =
                    Security::new(format!("Titolo {index}"), SecurityKind::Etf, Currency::EUR);
                if has_ter {
                    let ter_bps = 5 + (next() % 45) as i64;
                    security.ter = Some(Decimal::from(ter_bps) / Decimal::from(10_000));
                    let cost = (value_minor * ter_bps / 10_000).max(0);
                    expected_ter += cost;
                    covered += value_minor;
                }
                total += value_minor;
                store.insert_security(&security).unwrap();
                let qty = Decimal::from(value_minor / 10_000);
                store
                    .insert_lot(&Lot::new(
                        security.id,
                        broker.id,
                        qty,
                        Decimal::from(100),
                        Currency::EUR,
                        date(2025, 1, 1),
                    ))
                    .unwrap();
                store
                    .upsert_price(&PricePoint {
                        security_id: security.id,
                        on: date(2026, 12, 31),
                        value: Decimal::from(100),
                        currency: Currency::EUR,
                        source: "test".into(),
                        fetched_at: None,
                    })
                    .unwrap();
            }
            let report = costs_report(
                &store,
                date(2026, 12, 31),
                Currency::EUR,
                None,
                assumptions("0.05"),
            )
            .unwrap();
            // Σ righe = totale (tolleranza di un centesimo per riga dovuta
            // all'arrotondamento half-even di ogni `ter_cost`).
            let rows: i64 = report
                .lines
                .iter()
                .filter_map(|line| line.annual_cost.map(|cost| cost.minor()))
                .sum();
            assert_eq!(rows, report.ter_annual_cost.minor());
            assert!(
                (report.ter_annual_cost.minor() - expected_ter).abs() <= count as i64,
                "TER totale atteso {expected_ter}, ottenuto {}",
                report.ter_annual_cost.minor()
            );
            assert_eq!(report.total_value.minor(), total);
            assert_eq!(report.uncovered_value.minor(), total - covered);
            assert!(report.coverage >= Decimal::ZERO && report.coverage <= Decimal::ONE);
            for point in &report.impact {
                assert!(point.net_final.minor() <= point.gross_final.minor());
                assert_eq!(
                    point.simple_cumulative_cost.minor(),
                    report.total_annual_cost.minor() * i64::from(point.years)
                );
            }
        }
    }

    #[test]
    fn copertura_zero_con_nessun_ter() {
        let mut store = Store::in_memory(SecretKey::from_bytes([63_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("Azione", SecurityKind::Stock, Currency::EUR);
        store.insert_security(&security).unwrap();
        store
            .insert_lot(&Lot::new(
                security.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(100),
                Currency::EUR,
                date(2025, 1, 1),
            ))
            .unwrap();
        let report = costs_report(
            &store,
            date(2026, 12, 31),
            Currency::EUR,
            None,
            assumptions("0.05"),
        )
        .unwrap();
        assert!(report.ter_weighted.is_none());
        assert_eq!(report.coverage, Decimal::ZERO);
        assert_eq!(report.ter_annual_cost.minor(), 0);
        assert_eq!(report.uncovered_value.minor(), 100_000);
        assert!(report.missing.iter().any(|line| line.contains("senza TER")));
    }
}
