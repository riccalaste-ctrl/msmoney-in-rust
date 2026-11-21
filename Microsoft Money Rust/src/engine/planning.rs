//! planning — obiettivi finanziari locali.
//!
//! Un piano è un obiettivo con una data: quanto serve mettere da parte ogni
//! mese per arrivarci e quando ci si arriva al ritmo scelto. I piani stanno
//! nella chiave `financial_plans` delle impostazioni, accanto al catalogo
//! prodotti: nessuna tabella nuova, nessuna migrazione.

use chrono::{Datelike, Months, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::arith::{div_round, Rounding};
use crate::money::Money;

pub const SETTING_KEY: &str = "financial_plans";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub id: i64,
    pub name: String,
    pub target: Money,
    pub saved: Money,
    pub monthly: Money,
    pub target_date: NaiveDate,
}

impl Plan {
    pub fn new(name: impl Into<String>, target: Money, target_date: NaiveDate) -> Self {
        Plan {
            id: 0,
            name: name.into(),
            target,
            saved: Money::ZERO,
            monthly: Money::ZERO,
            target_date,
        }
    }

    pub fn validate(&self, today: NaiveDate) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Il nome del piano è obbligatorio.".into());
        }
        if self.target.cents() <= 0 {
            return Err("L'importo dell'obiettivo deve essere maggiore di zero.".into());
        }
        if self.saved.cents() < 0 {
            return Err("Il risparmio attuale non può essere negativo.".into());
        }
        if self.monthly.cents() < 0 {
            return Err("Il versamento mensile non può essere negativo.".into());
        }
        if self.target_date <= today {
            return Err("La data dell'obiettivo deve essere successiva a oggi.".into());
        }
        if self.saved >= self.target {
            return Err("L'obiettivo è già raggiunto: non serve un piano.".into());
        }
        Ok(())
    }

    pub fn remaining(&self) -> Money {
        (self.target - self.saved).abs()
    }

    pub fn progress_pct(&self) -> f64 {
        if self.target.is_zero() {
            0.0
        } else {
            (self.saved.units() / self.target.units() * 100.0).clamp(0.0, 100.0)
        }
    }

    /// Data prevista al ritmo del versamento mensile. `None` quando non si
    /// versa nulla: senza denaro nuovo la data non esiste.
    pub fn projected_date(&self, today: NaiveDate) -> Option<NaiveDate> {
        if self.monthly.cents() <= 0 {
            return None;
        }
        // Mesi interi necessari: si sale sempre (un mese iniziato è un mese
        // da versare), in aritmetica intera.
        let months = div_round(
            self.remaining().cents() as i128,
            self.monthly.cents() as i128,
            Rounding::Up,
        ) as u32;
        today.checked_add_months(Months::new(months.max(1)))
    }

    /// Quanto versare ogni mese per centrare la data scelta. `None` se la data
    /// non è futura.
    pub fn required_monthly(&self, today: NaiveDate) -> Option<Money> {
        let months = months_between(today, self.target_date)?;
        if months == 0 {
            return None;
        }
        Some(Money::from_cents(div_round(
            self.remaining().cents() as i128,
            months as i128,
            Rounding::Up,
        ) as i64))
    }

    /// Mesi interi (arrotondati per eccesso) fra due date.
    pub fn months_left(&self, today: NaiveDate) -> Option<u32> {
        months_between(today, self.target_date)
    }
}

fn months_between(from: NaiveDate, to: NaiveDate) -> Option<u32> {
    if to <= from {
        return None;
    }
    let mut months = (to.year() - from.year()) as i32 * 12 + to.month() as i32 - from.month() as i32;
    if to.day() > from.day() {
        months += 1;
    }
    Some(months.max(1) as u32)
}

pub fn parse(json: &str) -> Vec<Plan> {
    serde_json::from_str(json).unwrap_or_default()
}

pub fn to_json(plans: &[Plan]) -> String {
    serde_json::to_string(plans).unwrap_or_else(|_| "[]".into())
}

pub fn upsert(plans: &mut Vec<Plan>, mut plan: Plan) -> i64 {
    if plan.id == 0 {
        plan.id = plans.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let id = plan.id;
        plans.push(plan);
        id
    } else {
        let id = plan.id;
        if let Some(existing) = plans.iter_mut().find(|p| p.id == id) {
            *existing = plan;
        } else {
            plans.push(plan);
        }
        id
    }
}

pub fn remove(plans: &mut Vec<Plan>, id: i64) -> bool {
    let before = plans.len();
    plans.retain(|p| p.id != id);
    plans.len() != before
}

pub fn find<'a>(plans: &'a [Plan], id: i64) -> Option<&'a Plan> {
    plans.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn piano() -> Plan {
        Plan {
            id: 0,
            name: "Casa".into(),
            target: Money::from_units(12_000),
            saved: Money::from_units(2_000),
            monthly: Money::from_units(500),
            target_date: day(2027, 11, 4),
        }
    }

    #[test]
    fn il_piano_si_salva_e_si_rilegge() {
        let mut plans = Vec::new();
        let id = upsert(&mut plans, piano());
        assert_eq!(id, 1);
        assert_eq!(parse(&to_json(&plans)), plans);
    }

    #[test]
    fn il_versamento_necessario_rispetta_la_data() {
        let p = piano();
        // 12 mesi (novembre 2026 → novembre 2027): 10.000 / 12 = 833,34.
        assert_eq!(p.months_left(day(2026, 11, 4)), Some(12));
        let required = p.required_monthly(day(2026, 11, 4)).unwrap();
        assert_eq!(required, Money::from_cents(83_334));
        assert_eq!(p.required_monthly(day(2027, 11, 4)), None);
    }

    #[test]
    fn senza_versamento_non_si_inventa_una_data() {
        let mut p = piano();
        p.monthly = Money::ZERO;
        assert_eq!(p.projected_date(day(2026, 11, 4)), None);
    }

    #[test]
    fn la_data_prevista_avanza_di_un_mese_per_rata() {
        let mut p = piano();
        p.saved = Money::from_units(11_500);
        p.monthly = Money::from_units(500);
        assert_eq!(p.projected_date(day(2026, 11, 4)), Some(day(2026, 12, 4)));
    }

    #[test]
    fn i_dati_invalidi_non_si_salvano() {
        let today = day(2026, 11, 4);
        let mut p = piano();
        p.name.clear();
        assert!(p.validate(today).is_err());
        let mut p = piano();
        p.target = Money::ZERO;
        assert!(p.validate(today).is_err());
        let mut p = piano();
        p.target_date = today;
        assert!(p.validate(today).is_err());
        let mut p = piano();
        p.saved = p.target;
        assert!(p.validate(today).is_err());
        assert!(piano().validate(today).is_ok());
    }

    #[test]
    fn eliminazione_per_id() {
        let mut plans = vec![piano()];
        plans[0].id = 3;
        assert!(remove(&mut plans, 3));
        assert!(!remove(&mut plans, 3));
    }
}
