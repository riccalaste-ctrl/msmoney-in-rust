//! Copertura dei rischi (INV-6): bisogni calcolati dai dati dell'archivio e
//! capitali delle polizze registrate.
//!
//! Il motore non inventa coperture: se una polizza non è in archivio il rischio
//! resta scoperto. Le formule e le costanti sono dichiarate in `COVERAGE_RULE`
//! e in `DOMAIN.md` §19.

use chrono::NaiveDate;
use cifra_domain::{InsuranceKind, InsurancePolicy};
use cifra_money::{Currency, Money};
use thiserror::Error;

/// Anni di spese essenziali che l'invalidità dovrebbe coprire.
pub const DISABILITY_YEARS: u32 = 5;
/// Anni di spese essenziali che la copertura vita dovrebbe aggiungere ai debiti.
pub const LIFE_EXPENSE_YEARS: u32 = 1;
/// Massimale di riferimento per la responsabilità civile, in euro.
pub const LIABILITY_REFERENCE_MINOR: i64 = 100_000_000;

pub const COVERAGE_RULE: &str = "Bisogni calcolati dall'archivio: invalidità = 5 anni di spese essenziali degli ultimi 12 mesi; vita = debiti residui più 1 anno di spese essenziali; responsabilità civile = massimale di riferimento 1.000.000 €. La copertura è la somma dei capitali delle polizze attive alla data, per tipo. La lacuna è il bisogno meno la copertura, mai negativa. Nessun valore stimato: senza una polizza in archivio il rischio resta scoperto.";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoverageError {
    #[error("importo non calcolabile")]
    Amount,
}

/// Un bisogno di protezione con la sua copertura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskNeed {
    pub kind: InsuranceKind,
    /// Bisogno calcolato dai dati.
    pub need: Money,
    /// Capitali delle polizze attive di questo tipo.
    pub coverage: Money,
    /// `need − coverage`, mai negativa.
    pub gap: Money,
    /// `coperto`, `parziale` oppure `scoperto`.
    pub status: &'static str,
    pub active_policies: u32,
    /// Premio annuo delle polizze attive di questo tipo.
    pub premium: Money,
}

/// Esito completo della copertura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub needs: Vec<RiskNeed>,
    pub total_premium: Money,
    pub gaps: u32,
    pub rule: &'static str,
}

fn status_for(coverage: &Money, need: &Money) -> &'static str {
    if coverage.minor() <= 0 {
        "scoperto"
    } else if coverage.minor() >= need.minor() {
        "coperto"
    } else {
        "parziale"
    }
}

/// Calcola i tre bisogni principali e le lacune residue alla data.
pub fn coverage_report(
    as_of: NaiveDate,
    base: Currency,
    essential_annual: Money,
    debts_outstanding: Money,
    policies: &[InsurancePolicy],
) -> Result<CoverageReport, CoverageError> {
    let disability_need = essential_annual
        .checked_mul_int(i64::from(DISABILITY_YEARS))
        .map_err(|_| CoverageError::Amount)?;
    let life_need = debts_outstanding
        .checked_add(
            essential_annual
                .checked_mul_int(i64::from(LIFE_EXPENSE_YEARS))
                .map_err(|_| CoverageError::Amount)?,
        )
        .map_err(|_| CoverageError::Amount)?;
    let liability_need = Money::from_minor(LIABILITY_REFERENCE_MINOR, base);

    let kinds = [
        (InsuranceKind::Disability, disability_need),
        (InsuranceKind::Life, life_need),
        (InsuranceKind::Liability, liability_need),
    ];

    let mut needs = Vec::with_capacity(kinds.len());
    let mut total_premium = Money::zero(base);
    let mut gaps = 0;
    for (kind, need) in kinds {
        let mut coverage = Money::zero(base);
        let mut premium = Money::zero(base);
        let mut active = 0;
        for policy in policies.iter().filter(|entry| entry.kind == kind) {
            if !policy.is_active_on(as_of) {
                continue;
            }
            active += 1;
            coverage = coverage
                .checked_add(policy.capital)
                .map_err(|_| CoverageError::Amount)?;
            premium = premium
                .checked_add(policy.premium)
                .map_err(|_| CoverageError::Amount)?;
        }
        total_premium = total_premium
            .checked_add(premium)
            .map_err(|_| CoverageError::Amount)?;
        let gap = if coverage.minor() >= need.minor() {
            Money::zero(base)
        } else {
            need.checked_sub(coverage)
                .map_err(|_| CoverageError::Amount)?
        };
        let status = status_for(&coverage, &need);
        if status != "coperto" {
            gaps += 1;
        }
        needs.push(RiskNeed {
            kind,
            need,
            coverage,
            gap,
            status,
            active_policies: active,
            premium,
        });
    }

    // Le polizze casa e «altro» non hanno un bisogno dichiarato ma il loro
    // premio entra nel totale annuo.
    for policy in policies.iter().filter(|entry| {
        matches!(entry.kind, InsuranceKind::Home | InsuranceKind::Other)
            && entry.is_active_on(as_of)
    }) {
        total_premium = total_premium
            .checked_add(policy.premium)
            .map_err(|_| CoverageError::Amount)?;
    }

    Ok(CoverageReport {
        as_of,
        base,
        needs,
        total_premium,
        gaps,
        rule: COVERAGE_RULE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn money(units: i64) -> Money {
        Money::from_minor(units * 100, Currency::EUR)
    }

    fn policy(
        kind: InsuranceKind,
        capital: i64,
        premium: i64,
        start: (i32, u32, u32),
    ) -> InsurancePolicy {
        InsurancePolicy {
            id: Uuid::now_v7(),
            kind,
            insurer: "Prova".into(),
            capital: money(capital),
            premium: money(premium),
            starts_on: NaiveDate::from_ymd_opt(start.0, start.1, start.2).expect("data"),
            expires_on: None,
            note: String::new(),
        }
    }

    fn at() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 30).expect("data")
    }

    #[test]
    fn senza_polizze_tutti_i_bisogni_restano_scoperti() {
        let report = coverage_report(at(), Currency::EUR, money(24_000), money(150_000), &[])
            .expect("report");
        assert_eq!(report.gaps, 3);
        assert_eq!(report.needs[0].kind, InsuranceKind::Disability);
        assert_eq!(report.needs[0].need.minor(), 12_000_000);
        assert_eq!(report.needs[1].kind, InsuranceKind::Life);
        assert_eq!(report.needs[1].need.minor(), 17_400_000);
        assert_eq!(report.needs[2].kind, InsuranceKind::Liability);
        assert_eq!(report.needs[2].need.minor(), 100_000_000);
        for need in &report.needs {
            assert_eq!(need.status, "scoperto");
            assert_eq!(need.gap, need.need);
        }
        assert_eq!(report.total_premium.minor(), 0);
    }

    #[test]
    fn una_polizza_parziale_lascia_la_lacuna_e_una_piena_la_chiude() {
        let policies = vec![
            policy(InsuranceKind::Life, 100_000, 400, (2025, 1, 1)),
            policy(InsuranceKind::Disability, 200_000, 300, (2025, 1, 1)),
        ];
        let report = coverage_report(
            at(),
            Currency::EUR,
            money(24_000),
            money(150_000),
            &policies,
        )
        .expect("report");
        let disability = &report.needs[0];
        assert_eq!(disability.coverage.minor(), 20_000_000);
        assert_eq!(disability.status, "coperto");
        assert_eq!(disability.gap.minor(), 0);
        let life = &report.needs[1];
        assert_eq!(life.coverage.minor(), 10_000_000);
        assert_eq!(life.status, "parziale");
        assert_eq!(life.gap.minor(), 7_400_000);
        assert_eq!(report.needs[2].status, "scoperto");
        assert_eq!(report.gaps, 2);
        assert_eq!(report.total_premium.minor(), 70_000);
    }

    #[test]
    fn le_polizze_non_attive_non_coprono_e_il_premio_casa_entra_nel_totale() {
        let mut expired = policy(InsuranceKind::Liability, 1_000_000, 250, (2020, 1, 1));
        expired.expires_on = NaiveDate::from_ymd_opt(2024, 12, 31);
        let mut future = policy(InsuranceKind::Life, 500_000, 700, (2027, 1, 1));
        future.note = "parte nel 2027".into();
        let home = policy(InsuranceKind::Home, 200_000, 180, (2024, 1, 1));
        let report = coverage_report(
            at(),
            Currency::EUR,
            money(12_000),
            money(0),
            &[expired, future, home],
        )
        .expect("report");
        assert_eq!(report.needs[2].coverage.minor(), 0);
        assert_eq!(report.needs[2].status, "scoperto");
        assert_eq!(report.needs[1].coverage.minor(), 0);
        assert_eq!(report.total_premium.minor(), 18_000);
        assert_eq!(report.needs[0].active_policies, 0);
    }
}
