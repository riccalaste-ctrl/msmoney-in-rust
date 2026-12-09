//! Analisi patrimoniale immobiliare deterministica.
//!
//! Il motore non stima il valore di mercato: usa i valori datati del workspace.
//! Le proiezioni dipendono da un tasso annuo esplicito scelto dall'utente; i
//! rendimenti da locazione sono calcolati solo quando canone e spese esistono.
//! Ogni metrica non determinabile resta `None` con una ragione leggibile.

use chrono::{Datelike, NaiveDate};
use cifra_money::{Money, RoundingPolicy};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::PlanError;

const MAX_YEARS: u32 = 100;

/// Un immobile inserito nell'analisi. Gli importi opzionali assenti non vengono
/// sostituiti da stime: la metrica che li richiede resta non calcolabile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyHoldingInput {
    pub label: String,
    pub current_value: Option<Money>,
    pub purchase_price: Option<Money>,
    pub purchase_date: Option<NaiveDate>,
    pub annual_rent: Option<Money>,
    pub annual_expenses: Option<Money>,
    pub mortgage_balance: Option<Money>,
    pub construction_year: Option<i32>,
    pub renovation_cost: Option<Money>,
    /// Variazione attesa del valore dopo la ristrutturazione, in forma decimale
    /// (`0.10` = +10%).
    pub renovation_uplift: Option<Decimal>,
    pub renovation_annual_rent_uplift: Option<Money>,
}

/// Input del patrimonio immobiliare. `net_worth` e `liquid_assets` sono quelli
/// del workspace e servono solo per le incidenze.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyPortfolioInput {
    pub as_of: NaiveDate,
    pub net_worth: Money,
    pub liquid_assets: Money,
    pub projection_years: u32,
    pub annual_revaluation: Decimal,
    pub inflation: Decimal,
    pub properties: Vec<PropertyHoldingInput>,
}

/// Scenario di ristrutturazione. `reasons` spiega ogni valore assente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenovationResult {
    pub cost: Option<Money>,
    pub expected_uplift: Option<Decimal>,
    pub value_after: Option<Money>,
    pub value_created: Option<Money>,
    pub roi: Option<Decimal>,
    pub annual_rent_uplift: Option<Money>,
    pub payback_years: Option<Decimal>,
    pub reasons: Vec<String>,
}

/// Analisi di un singolo immobile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyHoldingResult {
    pub label: String,
    pub current_value: Option<Money>,
    pub purchase_price: Option<Money>,
    pub projected_value: Option<Money>,
    pub real_projected_value: Option<Money>,
    pub projected_value_with_renovation: Option<Money>,
    pub renovation_net_benefit: Option<Money>,
    pub cumulative_revaluation: Decimal,
    pub equity: Option<Money>,
    pub projected_equity: Option<Money>,
    pub mortgage_balance: Money,
    pub annual_rent: Option<Money>,
    pub annual_expenses: Option<Money>,
    pub net_operating_income: Option<Money>,
    pub gross_yield: Option<Decimal>,
    pub net_yield: Option<Decimal>,
    pub ltv: Option<Decimal>,
    pub value_gain: Option<Money>,
    pub revaluation_cagr: Option<Decimal>,
    pub share_of_net_worth: Option<Decimal>,
    pub share_of_liquid_assets: Option<Decimal>,
    pub age_years: Option<i32>,
    pub renovation: RenovationResult,
    pub missing: Vec<String>,
    pub notes: Vec<String>,
}

/// Analisi aggregata del patrimonio immobiliare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyPortfolioResult {
    pub as_of: NaiveDate,
    pub projection_years: u32,
    pub annual_revaluation: Decimal,
    pub inflation: Decimal,
    pub properties: Vec<PropertyHoldingResult>,
    pub property_count: u32,
    pub valued_count: u32,
    pub rent_count: u32,
    pub renovation_count: u32,
    pub total_current_value: Option<Money>,
    pub total_projected_value: Option<Money>,
    pub total_real_projected_value: Option<Money>,
    pub total_projected_value_with_renovation: Option<Money>,
    pub total_renovation_net_benefit: Option<Money>,
    pub total_equity: Option<Money>,
    pub total_projected_equity: Option<Money>,
    pub cumulative_revaluation: Decimal,
    pub total_mortgage: Money,
    pub total_annual_rent: Option<Money>,
    pub total_annual_expenses: Option<Money>,
    pub total_noi: Option<Money>,
    pub total_gross_yield: Option<Decimal>,
    pub total_net_yield: Option<Decimal>,
    pub share_of_net_worth: Option<Decimal>,
    pub share_of_liquid_assets: Option<Decimal>,
    pub total_renovation_cost: Option<Money>,
    pub total_renovation_value_created: Option<Money>,
    pub warnings: Vec<String>,
    pub assumptions: Vec<String>,
}

fn pow_decimal(base: Decimal, exponent: u32) -> Decimal {
    let mut value = Decimal::ONE;
    for _ in 0..exponent {
        value *= base;
    }
    value
}

fn ratio(numerator: Decimal, denominator: Decimal) -> Option<Decimal> {
    (denominator > Decimal::ZERO).then(|| numerator / denominator)
}

fn money(value: Decimal, currency: cifra_money::Currency) -> Result<Money, PlanError> {
    Ok(Money::from_major(
        value,
        currency,
        RoundingPolicy::HalfEven,
    )?)
}

fn add_optional(accumulator: &mut Option<Money>, value: Option<Money>) -> Result<(), PlanError> {
    let Some(value) = value else {
        return Ok(());
    };
    let next = match accumulator.take() {
        Some(current) => current.checked_add(value)?,
        None => value,
    };
    *accumulator = Some(next);
    Ok(())
}

fn property_word(count: u32) -> &'static str {
    if count == 1 {
        "immobile"
    } else {
        "immobili"
    }
}

fn renovation(
    input: &PropertyHoldingInput,
    current: Option<Money>,
    currency: cifra_money::Currency,
) -> Result<RenovationResult, PlanError> {
    let cost = input.renovation_cost.filter(|value| value.minor() > 0);
    let uplift = input.renovation_uplift;
    let value_after = match (current, uplift) {
        (Some(current), Some(uplift)) => Some(money(
            current.to_decimal() * (Decimal::ONE + uplift),
            currency,
        )?),
        _ => None,
    };
    let value_created = match (value_after, current) {
        (Some(after), Some(current)) => Some(after.checked_sub(current)?),
        _ => None,
    };
    let roi = cost.zip(value_created).and_then(|(cost, created)| {
        ratio(created.to_decimal() - cost.to_decimal(), cost.to_decimal())
    });
    let annual_rent_uplift = input
        .renovation_annual_rent_uplift
        .filter(|value| value.minor() > 0);
    let payback_years = cost
        .zip(annual_rent_uplift)
        .and_then(|(cost, uplift)| ratio(cost.to_decimal(), uplift.to_decimal()));

    let mut reasons = Vec::new();
    if current.is_none() {
        reasons.push("Valore attuale assente: scenario non calcolabile.".into());
    }
    if cost.is_none() {
        reasons.push("Costo di ristrutturazione assente o nullo.".into());
    }
    if uplift.is_none() {
        reasons.push("Rivalutazione attesa assente.".into());
    }
    if annual_rent_uplift.is_none() {
        reasons.push("Aumento annuo del canone assente: anni di rientro non calcolabili.".into());
    }
    if roi.is_some_and(|value| value < Decimal::ZERO) {
        reasons.push("La rivalutazione attesa non copre il costo dell'intervento.".into());
    }
    if let (Some(cost), Some(created)) = (cost, value_created) {
        if created.minor() < cost.minor() {
            reasons.push("Il valore creato è inferiore al costo: intervento in perdita.".into());
        }
    }

    Ok(RenovationResult {
        cost,
        expected_uplift: uplift,
        value_after,
        value_created,
        roi,
        annual_rent_uplift,
        payback_years,
        reasons,
    })
}

/// Calcola l'analisi di tutti gli immobili e i totali aggregati.
pub fn analyze_properties(
    input: &PropertyPortfolioInput,
) -> Result<PropertyPortfolioResult, PlanError> {
    if input.projection_years > MAX_YEARS {
        return Err(PlanError::Invalid(
            "l'orizzonte immobiliare non può superare 100 anni".into(),
        ));
    }
    if input.annual_revaluation <= Decimal::from(-1) {
        return Err(PlanError::Invalid(
            "la rivalutazione annua deve essere maggiore di -100%".into(),
        ));
    }
    if input.inflation <= Decimal::from(-1) {
        return Err(PlanError::Invalid(
            "l'inflazione annua deve essere maggiore di -100%".into(),
        ));
    }
    if input.net_worth.is_negative() || input.liquid_assets.is_negative() {
        return Err(PlanError::Invalid(
            "patrimonio e liquidità non possono essere negativi".into(),
        ));
    }

    let currency = input.net_worth.currency();
    let revaluation_factor = pow_decimal(
        Decimal::ONE + input.annual_revaluation,
        input.projection_years,
    );
    let inflation_factor = pow_decimal(Decimal::ONE + input.inflation, input.projection_years);

    let mut properties = Vec::with_capacity(input.properties.len());
    let mut total_current = None;
    let mut total_projected = None;
    let mut total_real_projected = None;
    let mut total_projected_renovation_uplift = None;
    let mut total_renovation_net_benefit = None;
    let mut total_equity = None;
    let mut total_projected_equity = None;
    let mut total_mortgage = Money::zero(currency);
    let mut total_rent = None;
    let mut total_expenses = None;
    let mut total_noi = None;
    let mut total_renovation_cost = None;
    let mut total_renovation_created = None;
    let mut valued_count = 0_u32;
    let mut rent_count = 0_u32;
    let mut renovation_count = 0_u32;
    let mut all_valued_have_rent = true;
    let mut all_valued_have_noi = true;

    for holding in &input.properties {
        let current = holding.current_value.filter(|value| value.minor() > 0);
        let mortgage = holding.mortgage_balance.unwrap_or(Money::zero(currency));
        if mortgage.is_negative() {
            return Err(PlanError::Invalid(
                "il mutuo residuo non può essere negativo".into(),
            ));
        }
        let equity = current
            .map(|value| value.checked_sub(mortgage))
            .transpose()?;
        let projected = current
            .map(|value| money(value.to_decimal() * revaluation_factor, currency))
            .transpose()?;
        let real_projected = projected
            .map(|value| money(value.to_decimal() / inflation_factor, currency))
            .transpose()?;
        let rent = holding.annual_rent;
        let expenses = holding.annual_expenses;
        let noi = match (rent, expenses) {
            (Some(rent), Some(expenses)) => Some(rent.checked_sub(expenses)?),
            _ => None,
        };
        let gross_yield = current
            .zip(rent)
            .and_then(|(value, rent)| ratio(rent.to_decimal(), value.to_decimal()));
        let net_yield = current
            .zip(noi)
            .and_then(|(value, noi)| ratio(noi.to_decimal(), value.to_decimal()));
        let ltv = current.and_then(|value| ratio(mortgage.to_decimal(), value.to_decimal()));
        let value_gain = current
            .zip(holding.purchase_price)
            .map(|(value, purchase)| value.checked_sub(purchase))
            .transpose()?;
        let purchase_years = holding
            .purchase_date
            .map(|date| input.as_of.year() - date.year())
            .filter(|years| *years > 0);
        let revaluation_cagr = current
            .zip(holding.purchase_price.filter(|price| price.minor() > 0))
            .zip(purchase_years)
            .and_then(|((value, purchase), years)| {
                let growth = value.to_decimal() / purchase.to_decimal();
                growth
                    .to_f64()
                    .filter(|growth| *growth > 0.0)
                    .map(|growth| growth.powf(1.0 / f64::from(years)) - 1.0)
                    .and_then(Decimal::from_f64_retain)
            });
        let share_of_net_worth =
            current.and_then(|value| ratio(value.to_decimal(), input.net_worth.to_decimal()));
        let share_of_liquid_assets =
            current.and_then(|value| ratio(value.to_decimal(), input.liquid_assets.to_decimal()));
        let age_years = holding.construction_year.and_then(|year| {
            (year >= 1800 && year <= input.as_of.year()).then(|| input.as_of.year() - year)
        });

        let mut missing = Vec::new();
        let mut notes = Vec::new();
        if current.is_none() {
            missing.push(
                "Valore attuale assente o non positivo: proiezione, equity, incidenza e rendimenti non calcolabili."
                    .into(),
            );
        }
        if holding.purchase_price.is_none() {
            missing.push(
                "Prezzo di acquisto assente: plusvalenza e rivalutazione storica non calcolabili."
                    .into(),
            );
        }
        if holding.purchase_date.is_none() {
            missing.push("Data di acquisto assente: rivalutazione storica non calcolabile.".into());
        }
        if rent.is_none() {
            missing.push("Canone annuo assente: rendimento da locazione non calcolabile.".into());
        }
        if rent.is_some() && expenses.is_none() {
            missing.push("Spese annue assenti: rendimento netto non calcolabile.".into());
        }
        if holding.construction_year.is_none() {
            missing.push("Anno di costruzione assente: età dell'immobile non calcolabile.".into());
        } else if age_years.is_none() {
            missing
                .push("Anno di costruzione non valido: età dell'immobile non calcolabile.".into());
        }
        if holding.mortgage_balance.is_none() {
            notes.push(
                "Mutuo non presente nei dati: debito considerato 0 (assunzione dichiarata).".into(),
            );
        }
        if equity.is_some_and(|value| value.is_negative()) {
            notes.push("Il mutuo supera il valore: equity negativa.".into());
        }

        let renovation = renovation(holding, current, currency)?;
        if renovation.payback_years.is_some() {
            renovation_count += 1;
        }
        let projected_value_with_renovation = renovation
            .value_after
            .map(|value| money(value.to_decimal() * revaluation_factor, currency))
            .transpose()?;
        let renovation_net_benefit =
            match (projected_value_with_renovation, projected, renovation.cost) {
                (Some(with_renovation), Some(without), Some(cost)) => {
                    Some(with_renovation.checked_sub(without)?.checked_sub(cost)?)
                }
                _ => None,
            };
        let projected_equity = projected
            .map(|value| value.checked_sub(mortgage))
            .transpose()?;
        let cumulative_revaluation = revaluation_factor - Decimal::ONE;

        if current.is_some() {
            valued_count += 1;
            add_optional(&mut total_current, current)?;
            add_optional(&mut total_projected, projected)?;
            add_optional(&mut total_real_projected, real_projected)?;
            if let (Some(with_renovation), Some(without)) =
                (projected_value_with_renovation, projected)
            {
                add_optional(
                    &mut total_projected_renovation_uplift,
                    Some(with_renovation.checked_sub(without)?),
                )?;
            }
            add_optional(&mut total_renovation_net_benefit, renovation_net_benefit)?;
            add_optional(&mut total_equity, equity)?;
            add_optional(&mut total_projected_equity, projected_equity)?;
            if rent.is_none() {
                all_valued_have_rent = false;
            }
            if noi.is_none() {
                all_valued_have_noi = false;
            }
        }
        if rent.is_some() {
            rent_count += 1;
            add_optional(&mut total_rent, rent)?;
        }
        add_optional(&mut total_expenses, expenses)?;
        add_optional(&mut total_noi, noi)?;
        total_mortgage = total_mortgage.checked_add(mortgage)?;
        add_optional(&mut total_renovation_cost, renovation.cost)?;
        add_optional(&mut total_renovation_created, renovation.value_created)?;

        properties.push(PropertyHoldingResult {
            label: holding.label.clone(),
            current_value: current,
            purchase_price: holding.purchase_price,
            projected_value: projected,
            real_projected_value: real_projected,
            projected_value_with_renovation,
            renovation_net_benefit,
            cumulative_revaluation,
            equity,
            projected_equity,
            mortgage_balance: mortgage,
            annual_rent: rent,
            annual_expenses: expenses,
            net_operating_income: noi,
            gross_yield,
            net_yield,
            ltv,
            value_gain,
            revaluation_cagr,
            share_of_net_worth,
            share_of_liquid_assets,
            age_years,
            renovation,
            missing,
            notes,
        });
    }

    let total_gross_yield = if valued_count > 0 && all_valued_have_rent {
        total_current
            .zip(total_rent)
            .and_then(|(value, rent)| ratio(rent.to_decimal(), value.to_decimal()))
    } else {
        None
    };
    let total_net_yield = if valued_count > 0 && all_valued_have_noi {
        total_current
            .zip(total_noi)
            .and_then(|(value, noi)| ratio(noi.to_decimal(), value.to_decimal()))
    } else {
        None
    };
    let share_of_net_worth =
        total_current.and_then(|value| ratio(value.to_decimal(), input.net_worth.to_decimal()));
    let share_of_liquid_assets =
        total_current.and_then(|value| ratio(value.to_decimal(), input.liquid_assets.to_decimal()));
    let total_projected_value_with_renovation =
        match (total_projected, total_projected_renovation_uplift) {
            (Some(total), Some(uplift)) => Some(total.checked_add(uplift)?),
            (Some(total), None) => Some(total),
            _ => None,
        };

    let mut warnings = Vec::new();
    if input.properties.is_empty() {
        warnings.push("Nessun immobile presente nei dati: analisi vuota.".into());
    } else {
        if valued_count < input.properties.len() as u32 {
            let missing = input.properties.len() as u32 - valued_count;
            warnings.push(format!(
                "{missing} {} su {} senza un valore positivo: esclusi dai totali.",
                property_word(missing),
                input.properties.len()
            ));
        }
        if rent_count < valued_count {
            let missing = valued_count - rent_count;
            warnings.push(format!(
                "{missing} {} su {} senza canone: rendimento da locazione non calcolabile.",
                property_word(missing),
                valued_count
            ));
        }
        if renovation_count < valued_count {
            let missing = valued_count - renovation_count;
            warnings.push(format!(
                "{missing} {} su {} senza uno scenario di ristrutturazione completo.",
                property_word(missing),
                valued_count
            ));
        }
        if total_equity.is_some_and(|value| value.is_negative()) {
            warnings.push("Il debito immobiliare supera il valore degli immobili.".into());
        }
        if let Some(total) = total_current {
            if total.minor() > input.net_worth.minor() {
                warnings.push(
                    "Il valore degli immobili supera il patrimonio netto: incidenza oltre il 100%."
                        .into(),
                );
            }
        }
    }

    Ok(PropertyPortfolioResult {
        as_of: input.as_of,
        projection_years: input.projection_years,
        annual_revaluation: input.annual_revaluation,
        inflation: input.inflation,
        property_count: input.properties.len() as u32,
        valued_count,
        rent_count,
        renovation_count,
        properties,
        total_current_value: total_current,
        total_projected_value: total_projected,
        total_real_projected_value: total_real_projected,
        total_projected_value_with_renovation,
        total_renovation_net_benefit,
        total_equity,
        total_projected_equity,
        cumulative_revaluation: revaluation_factor - Decimal::ONE,
        total_mortgage,
        total_annual_rent: total_rent,
        total_annual_expenses: total_expenses,
        total_noi,
        total_gross_yield,
        total_net_yield,
        share_of_net_worth,
        share_of_liquid_assets,
        total_renovation_cost,
        total_renovation_value_created: total_renovation_created,
        warnings,
        assumptions: vec![
            "I valori correnti sono le valutazioni datate del workspace: nessuna stima di mercato viene inventata.".into(),
            "Proiezione = valore attuale × (1 + tasso annuo)^anni. Il tasso è scelto dall'utente, non è una previsione.".into(),
            "Equity = valore attuale − mutuo residuo. Un mutuo non registrato è considerato 0, assunzione dichiarata.".into(),
            "Incidenza = valore immobiliare / patrimonio netto e valore immobiliare / liquidità del workspace. Oltre il 100% indica immobili superiori alla base indicata.".into(),
            "Rendimento lordo = canone / valore; rendimento netto = (canone − spese) / valore. Senza canone o spese la metrica non è calcolata.".into(),
            "Ristrutturazione: valore dopo = valore × (1 + rivalutazione attesa); ROI = (valore creato − costo) / costo; rientro = costo / aumento annuo del canone.".into(),
            "Calcolo al lordo di imposte e costi di transazione; non è una perizia e non produce raccomandazioni.".into(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn property() -> PropertyHoldingInput {
        PropertyHoldingInput {
            label: "Casa di proprietà".into(),
            current_value: Some(euros(28_500_000)),
            purchase_price: Some(euros(25_000_000)),
            purchase_date: Some(date(2019, 6, 1)),
            annual_rent: None,
            annual_expenses: None,
            mortgage_balance: Some(euros(16_615_224)),
            construction_year: None,
            renovation_cost: None,
            renovation_uplift: None,
            renovation_annual_rent_uplift: None,
        }
    }

    fn input(
        projection_years: u32,
        properties: Vec<PropertyHoldingInput>,
    ) -> PropertyPortfolioInput {
        PropertyPortfolioInput {
            as_of: date(2026, 12, 5),
            net_worth: euros(19_086_153),
            liquid_assets: euros(2_466_316),
            projection_years,
            annual_revaluation: Decimal::new(2, 2),
            inflation: Decimal::new(2, 2),
            properties,
        }
    }

    #[test]
    fn analysis_is_deterministic() {
        let first = analyze_properties(&input(10, vec![property()])).unwrap();
        let second = analyze_properties(&input(10, vec![property()])).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.property_count, 1);
        assert_eq!(first.valued_count, 1);
        assert_eq!(first.properties[0].label, "Casa di proprietà");
    }

    #[test]
    fn missing_value_rent_and_renovation_are_explicit() {
        let missing = PropertyHoldingInput {
            current_value: None,
            annual_rent: None,
            renovation_cost: None,
            ..property()
        };
        let result = analyze_properties(&input(10, vec![missing])).unwrap();
        let item = &result.properties[0];
        assert_eq!(item.current_value, None);
        assert_eq!(item.projected_value, None);
        assert_eq!(item.equity, None);
        assert!(item
            .missing
            .iter()
            .any(|reason| reason.contains("Valore attuale")));
        assert!(item
            .missing
            .iter()
            .any(|reason| reason.contains("Canone annuo")));
        assert!(item
            .renovation
            .reasons
            .iter()
            .any(|reason| reason.contains("Costo")));
        assert_eq!(result.total_current_value, None);
        assert_eq!(result.total_net_yield, None);
    }

    #[test]
    fn zero_horizon_keeps_current_value() {
        let result = analyze_properties(&input(0, vec![property()])).unwrap();
        assert_eq!(
            result.properties[0].projected_value,
            Some(euros(28_500_000))
        );
        assert_eq!(
            result.properties[0].real_projected_value,
            Some(euros(28_500_000))
        );
        assert_eq!(result.total_projected_value, Some(euros(28_500_000)));
        assert_eq!(result.total_real_projected_value, Some(euros(28_500_000)));
        assert_eq!(result.cumulative_revaluation, Decimal::ZERO);
        assert_eq!(result.properties[0].cumulative_revaluation, Decimal::ZERO);
    }

    #[test]
    fn renovation_changes_projected_value_and_net_benefit() {
        let mut renovated = property();
        renovated.renovation_cost = Some(euros(2_000_000));
        renovated.renovation_uplift = Some(Decimal::new(10, 2));
        let mut plain = property();
        plain.label = "Box Auto".into();
        plain.current_value = Some(euros(2_500_000));
        plain.mortgage_balance = None;
        let result = analyze_properties(&input(10, vec![renovated, plain])).unwrap();
        let item = &result.properties[0];
        let other = &result.properties[1];
        let without = item.projected_value.unwrap().minor();
        let with = item.projected_value_with_renovation.unwrap().minor();
        assert!(with > without);
        assert_eq!(
            item.renovation_net_benefit.unwrap().minor(),
            with - without - 2_000_000
        );
        assert_eq!(
            result
                .total_projected_value_with_renovation
                .unwrap()
                .minor(),
            with + other.projected_value.unwrap().minor()
        );
        assert_eq!(
            result.total_renovation_net_benefit.unwrap().minor(),
            with - without - 2_000_000
        );
    }

    #[test]
    fn projected_equity_follows_projection_and_mortgage() {
        let result = analyze_properties(&input(10, vec![property()])).unwrap();
        let item = &result.properties[0];
        assert_eq!(
            item.projected_equity.unwrap().minor(),
            item.projected_value.unwrap().minor() - item.mortgage_balance.minor()
        );
        assert_eq!(
            result.total_projected_equity.unwrap().minor(),
            result.total_projected_value.unwrap().minor() - result.total_mortgage.minor()
        );
    }

    #[test]
    fn mortgage_above_value_produces_negative_equity() {
        let mut high_debt = property();
        high_debt.current_value = Some(euros(10_000_000));
        high_debt.mortgage_balance = Some(euros(15_000_000));
        let result = analyze_properties(&input(10, vec![high_debt])).unwrap();
        let item = &result.properties[0];
        assert_eq!(item.equity, Some(euros(-5_000_000)));
        assert_eq!(item.ltv, Some(Decimal::new(15, 1)));
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.contains("debito")));
    }

    #[test]
    fn renovation_without_rent_uplift_has_roi_but_no_payback() {
        let mut renovated = property();
        renovated.renovation_cost = Some(euros(2_000_000));
        renovated.renovation_uplift = Some(Decimal::new(10, 2));
        let result = analyze_properties(&input(10, vec![renovated])).unwrap();
        let renovation = &result.properties[0].renovation;
        assert_eq!(renovation.cost, Some(euros(2_000_000)));
        assert_eq!(renovation.value_after, Some(euros(31_350_000)));
        assert_eq!(renovation.value_created, Some(euros(2_850_000)));
        assert_eq!(renovation.roi, Some(Decimal::new(425, 3)));
        assert_eq!(renovation.payback_years, None);
        assert!(renovation
            .reasons
            .iter()
            .any(|reason| reason.contains("anni di rientro")));
    }

    #[test]
    fn renovation_with_rent_uplift_has_payback() {
        let mut renovated = property();
        renovated.renovation_cost = Some(euros(2_000_000));
        renovated.renovation_uplift = Some(Decimal::new(10, 2));
        renovated.renovation_annual_rent_uplift = Some(euros(200_000));
        let result = analyze_properties(&input(10, vec![renovated])).unwrap();
        let renovation = &result.properties[0].renovation;
        assert_eq!(renovation.payback_years, Some(Decimal::from(10)));
        assert_eq!(result.renovation_count, 1);
    }

    #[test]
    fn negative_revaluation_reduces_projection_and_shares() {
        let mut falling = input(10, vec![property()]);
        falling.annual_revaluation = Decimal::new(-3, 2);
        let result = analyze_properties(&falling).unwrap();
        assert!(result.properties[0].projected_value.unwrap().minor() < 28_500_000);
        assert!(result.share_of_net_worth.unwrap() > Decimal::ONE);
        assert!(result.share_of_liquid_assets.unwrap() > Decimal::ONE);
        assert!(result.cumulative_revaluation < Decimal::ZERO);
        assert!(result.properties[0].projected_equity.unwrap().minor() < 28_500_000);
    }

    #[test]
    fn empty_portfolio_is_explicit() {
        let result = analyze_properties(&input(10, vec![])).unwrap();
        assert_eq!(result.property_count, 0);
        assert_eq!(result.total_current_value, None);
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.contains("Nessun immobile")));
    }
}
