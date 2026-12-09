//! Crediti e altri beni (PAT-8): variazione dei crediti da valutazioni
//! datate inserite dall'utente.
//!
//! Il motore non stima né proietta nulla: usa solo i punti registrati
//! (`AssetValuation`) e li unisce senza interpolazione. La variazione è la
//! differenza fra l'ultimo e il primo valore registrato; il rimborso di un
//! credito si vede come riduzione del valore registrato e l'eventuale
//! svalutazione la registra l'utente come nuova valutazione più bassa. Il
//! tasso lineare medio è solo descrittivo.
//!
//! Sede: `cifra-plan`, funzione pura su `&[AssetValuation]`, come
//! `vehicles.rs` (PAT-4) e `pension.rs` (PAT-5). `cifra-plan` non dipende
//! da `cifra-store`: `cifra-api` passa la fetta letta con
//! `Store::valuations()`.
//!
//! Decisioni sulle ambiguità E1–E5 (preparazione §4), prese al checkout:
//! - E1 (perimetro): PAT-8 v1 mostra SOLO i crediti
//!   (`ValuationKind::Receivable`). Le voci `Other` (oro, arte, collezioni,
//!   quote societarie e in generale ogni altro bene con valutazione datata)
//!   restano in PAT-4 («Veicoli e beni durevoli»), che le mostra già:
//!   mostrarle anche in PAT-8 duplicherebbe la stessa riga in due pagine e
//!   gonfierebbe i totali di divisione. Nessuna ragione tecnica al checkout
//!   fa cadere questa scelta: `vehicles.rs` mostra già la sezione `Other`
//!   e il modello dati non distingue le sotto-categorie di `Other`. Il
//!   rinvio è dichiarato in `missing` (sempre, anche ad archivio vuoto).
//!   La distinzione richiederebbe un nuovo campo o nuovi `ValuationKind` +
//!   migrazione: lavoro futuro esplicito, fuori v1.
//! - E2 (identità del credito): raggruppamento per `label` esatta. Due
//!   crediti con lo stesso nome si fondono in un'unica riga: accettato in
//!   v1 perché un ID credito richiederebbe una migrazione schema (fuori
//!   voce); lo si dichiara in `missing` quando c'è almeno un credito
//!   (stesso precedente PAT-4 C2 / PAT-5 D2).
//! - E3 (nessuna stima di recuperabilità): nessuna probabilità di incasso,
//!   nessuna svalutazione prudenziale calcolata, nessuna scadenza attesa:
//!   il modello dati non registra debitore né scadenza. Dichiarato in
//!   `missing` (sempre, anche ad archivio vuoto).
//! - E4 (coerenza con PAT-1): la somma dei crediti a `as_of` coincide con
//!   la parte di `other_assets` di PAT-1 relativa ai `Receivable` (la
//!   verifica incrociata è un test in `cifra-api`, che ha lo store:
//!   `credits_current_plus_other_equals_pat1_other_assets`).
//! - E5 (sede): motore in `cifra-plan`; API `POST /api/wealth/credits`
//!   (nessuna rotta con quel percorso esisteva al checkout); comando Tauri
//!   omonimo; DTO con satelliti; binding specta aggiornati a mano
//!   (rigenerazione su Windows da confermare: il crate Tauri non compila
//!   in questa VM Linux, manca gdk-3.0/GTK).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use cifra_domain::{AssetValuation, ValuationKind};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;

use crate::PlanError;

/// Giorni in un anno decimale (365,25), per il tasso lineare medio descrittivo.
const DAYS_PER_YEAR: Decimal = Decimal::from_parts(36_525, 0, 0, false, 2);

/// Regola della pagina, da mostrare a margine (preparazione §2).
pub const CREDITS_RULE: &str = "Crediti da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di recuperabilità né proiezioni. La variazione è la differenza fra l'ultimo e il primo valore registrato; il rimborso si vede come riduzione del valore registrato. Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli.";

pub const CREDITS_EMPTY: &str = "Nessun credito registrato.";

/// Rinvio E1: le voci `Other` restano in PAT-4 (vedi E1 nel modulo).
pub const CREDITS_OTHER_REDIRECT: &str = "Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli; la distinzione fra queste categorie richiede una classificazione esplicita.";

/// Limite E3: nessuna stima di recuperabilità in v1.
pub const CREDITS_NO_RECOVERY_ESTIMATE: &str = "Nessuna stima di recuperabilità: nessuna probabilità di incasso, nessuna svalutazione calcolata e nessuna scadenza attesa, perché il modello dati non registra debitore né scadenza.";

/// Un punto registrato della curva del credito: solo valori reali, senza
/// interpolazione inventata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditCurvePoint {
    pub valued_on: NaiveDate,
    pub value: Money,
    /// Variazione rispetto al punto precedente; assente sul primo punto.
    pub change: Option<Money>,
    /// Giorni dal punto precedente; assente sul primo punto.
    pub days_since_previous: Option<i64>,
}

/// Un credito con la sua curva di variazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub label: String,
    /// Prima valutazione registrata.
    pub initial_on: NaiveDate,
    pub initial_value: Money,
    /// Ultima valutazione ≤ `as_of`: valore attuale.
    pub current_on: NaiveDate,
    pub current_value: Money,
    /// I soli punti registrati, in ordine di data.
    pub points: Vec<CreditCurvePoint>,
    /// Attuale − iniziale (negativa se il credito si è ridotto, ad esempio
    /// per rimborso).
    pub change: Money,
    /// Variazione in frazione del valore iniziale, con segno (negativa se
    /// il credito si è ridotto); assente se il valore iniziale è zero.
    pub change_percent: Option<Decimal>,
    /// Giorni fra prima e ultima valutazione.
    pub days: i64,
    /// Anni decimali fra prima e ultima valutazione (`giorni / 365,25`);
    /// assente se prima e ultima valutazione coincidono.
    pub years: Option<Decimal>,
    /// Tasso lineare medio descrittivo (€/anno = variazione / anni
    /// decimali); mai una previsione. Assente se gli anni sono zero.
    pub average_linear_rate_per_year: Option<Money>,
    /// Vero quando il credito ha una sola valutazione registrata: la
    /// variazione è zero e il tasso medio non è calcolabile.
    pub single_valuation: bool,
}

/// Totali di pagina: somma su tutti i crediti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditsTotals {
    pub initial: Money,
    pub current: Money,
    pub change: Money,
    /// Variazione totale in frazione dell'iniziale totale, con segno
    /// (negativa se i crediti si sono ridotti); assente se l'iniziale
    /// totale è zero.
    pub change_percent: Option<Decimal>,
}

/// Analisi dei crediti alla data scelta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditsReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub credits: Vec<Credit>,
    pub totals: CreditsTotals,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
    pub empty: bool,
}

/// Variazione percentuale del valore (negativa se il credito si è ridotto);
/// assente se il valore di riferimento è zero. Entrambi gli argomenti sono
/// in unità maggiori (`Money::to_decimal`).
fn percent(delta: Decimal, whole: Decimal) -> Option<Decimal> {
    if whole.is_zero() {
        None
    } else {
        Some(delta / whole)
    }
}

fn build_credit(
    label: &str,
    valuations: &[&AssetValuation],
    base: Currency,
    missing: &mut Vec<String>,
) -> Result<Credit, PlanError> {
    let mut points = Vec::with_capacity(valuations.len());
    let mut previous: Option<&AssetValuation> = None;
    for valuation in valuations {
        let (change, days_since_previous) = match previous {
            Some(prev) => (
                Some(valuation.value.checked_sub(prev.value)?),
                Some((valuation.valued_on - prev.valued_on).num_days()),
            ),
            None => (None, None),
        };
        points.push(CreditCurvePoint {
            valued_on: valuation.valued_on,
            value: valuation.value,
            change,
            days_since_previous,
        });
        previous = Some(valuation);
    }
    let first = valuations
        .first()
        .ok_or_else(|| PlanError::Invalid("credito senza valutazioni".into()))?;
    let last = valuations
        .last()
        .ok_or_else(|| PlanError::Invalid("credito senza valutazioni".into()))?;
    // E3: variazione = attuale − iniziale, così come registrata; nessuna
    // svalutazione calcolata, nessuna stima di recuperabilità.
    let change = last.value.checked_sub(first.value)?;
    let days = (last.valued_on - first.valued_on).num_days();
    let years = if days > 0 {
        Some(Decimal::from(days) / DAYS_PER_YEAR)
    } else {
        None
    };
    // Tasso lineare medio descrittivo: variazione / anni decimali.
    // Arrotondamento half-even una sola volta, sul risultato (mai sui
    // passaggi intermedi: `years` resta un Decimal non arrotondato).
    let average_linear_rate_per_year = match years {
        Some(years) => Some(Money::from_major(
            change.to_decimal() / years,
            base,
            RoundingPolicy::HalfEven,
        )?),
        None => None,
    };
    let single_valuation = points.len() == 1;
    if single_valuation {
        missing.push(format!(
            "«{label}»: una sola valutazione registrata: la variazione è zero e il tasso medio non è calcolabile."
        ));
    }
    Ok(Credit {
        label: label.to_string(),
        initial_on: first.valued_on,
        initial_value: first.value,
        current_on: last.valued_on,
        current_value: last.value,
        points,
        change,
        change_percent: percent(
            last.value.to_decimal() - first.value.to_decimal(),
            first.value.to_decimal(),
        ),
        days,
        years,
        average_linear_rate_per_year,
        single_valuation,
    })
}

/// Analizza i crediti dalle valutazioni datate.
///
/// Raggruppa per `label` esatta le valutazioni `Receivable` con data ≤
/// `as_of` e valuta nella valuta base; le altre (`Property`, `Vehicle`,
/// `Pension`, `Tfr`, `Other`) sono escluse perché hanno le loro voci (E1:
/// `Other` resta in PAT-4). Valutazioni future rispetto ad `as_of` e
/// valutazioni in valuta diversa dalla base sono escluse e dichiarate in
/// `missing`.
pub fn analyze_credits(
    valuations: &[AssetValuation],
    as_of: NaiveDate,
    base: Currency,
) -> Result<CreditsReport, PlanError> {
    let mut missing: Vec<String> = Vec::new();
    // E1 ed E3 valgono sempre, anche ad archivio vuoto: la pagina non deve
    // lasciare intendere che oro/arte/collezioni/quote o una stima di
    // recuperabilità siano qui.
    missing.push(CREDITS_OTHER_REDIRECT.to_string());
    missing.push(CREDITS_NO_RECOVERY_ESTIMATE.to_string());
    let mut groups: BTreeMap<String, Vec<&AssetValuation>> = BTreeMap::new();
    let mut future_count = 0_usize;
    for valuation in valuations {
        match valuation.kind {
            ValuationKind::Receivable => {}
            // E1: immobili, veicoli, previdenza, TFR e altri beni hanno le
            // loro voci; `Other` in particolare resta in PAT-4.
            ValuationKind::Property
            | ValuationKind::Vehicle
            | ValuationKind::Pension
            | ValuationKind::Tfr
            | ValuationKind::Other => continue,
        }
        if valuation.valued_on > as_of {
            future_count += 1;
            continue;
        }
        if valuation.value.currency() != base {
            missing.push(format!(
                "Valutazione «{}» del {} in {}: valuta diversa dalla base ({}), esclusa.",
                valuation.label,
                valuation.valued_on,
                valuation.value.currency().code(),
                base.code()
            ));
            continue;
        }
        groups
            .entry(valuation.label.clone())
            .or_default()
            .push(valuation);
    }
    if future_count > 0 {
        missing.push(format!(
            "{future_count} valutazioni con data successiva a quella scelta ignorate."
        ));
    }

    let mut credits = Vec::new();
    for (label, mut group) in groups {
        // `valuations()` è già ordinata per data, ma l'ordine qui non è un
        // contratto dello store: si riordina per data in modo stabile.
        group.sort_by_key(|valuation| valuation.valued_on);
        credits.push(build_credit(&label, &group, base, &mut missing)?);
    }

    let zero = Money::zero(base);
    let mut totals = CreditsTotals {
        initial: zero,
        current: zero,
        change: zero,
        change_percent: None,
    };
    for credit in &credits {
        totals.initial = totals.initial.checked_add(credit.initial_value)?;
        totals.current = totals.current.checked_add(credit.current_value)?;
        totals.change = totals.change.checked_add(credit.change)?;
    }
    totals.change_percent = percent(
        totals.current.to_decimal() - totals.initial.to_decimal(),
        totals.initial.to_decimal(),
    );

    let empty = credits.is_empty();
    if empty {
        missing.push(CREDITS_EMPTY.to_string());
    } else {
        // E2: il raggruppamento per nome esatto fonde omonimi.
        missing.push(
            "I crediti sono raggruppati per nome esatto: due crediti con lo stesso nome si fondono in un'unica riga."
                .to_string(),
        );
    }
    Ok(CreditsReport {
        as_of,
        base,
        credits,
        totals,
        rule: CREDITS_RULE,
        missing,
        empty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Days;
    use proptest::prelude::*;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn money(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn valuation(kind: ValuationKind, label: &str, on: NaiveDate, minor: i64) -> AssetValuation {
        AssetValuation::new(kind, label, on, money(minor))
    }

    /// Fixture golden §3 della preparazione: archivio sintetico tutto in EUR.
    /// «Prestito a Marco»: 5.000,00 € al 01/01/2025, 4.000,00 € al
    /// 30/06/2025, 2.500,00 € al 31/12/2025, 1.000,00 € al 30/11/2026.
    /// «Anticipo fornitore»: 2.000,00 € al 01/03/2025, invariato al
    /// 30/11/2026.
    fn golden_valuations() -> Vec<AssetValuation> {
        vec![
            valuation(
                ValuationKind::Receivable,
                "Prestito a Marco",
                date(2025, 1, 1),
                500_000,
            ),
            valuation(
                ValuationKind::Receivable,
                "Prestito a Marco",
                date(2025, 6, 30),
                400_000,
            ),
            valuation(
                ValuationKind::Receivable,
                "Prestito a Marco",
                date(2025, 12, 31),
                250_000,
            ),
            valuation(
                ValuationKind::Receivable,
                "Prestito a Marco",
                date(2026, 11, 30),
                100_000,
            ),
            valuation(
                ValuationKind::Receivable,
                "Anticipo fornitore",
                date(2025, 3, 1),
                200_000,
            ),
            valuation(
                ValuationKind::Receivable,
                "Anticipo fornitore",
                date(2026, 11, 30),
                200_000,
            ),
        ]
    }

    #[test]
    fn credits_matches_golden_example_section_3() {
        let report =
            analyze_credits(&golden_valuations(), date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!report.empty);
        assert_eq!(report.credits.len(), 2);
        // `BTreeMap` ordina per etichetta: «Anticipo fornitore» precede
        // «Prestito a Marco».
        let marco = report
            .credits
            .iter()
            .find(|credit| credit.label == "Prestito a Marco")
            .unwrap();
        assert_eq!(marco.label, "Prestito a Marco");
        assert_eq!(marco.initial_on, date(2025, 1, 1));
        assert_eq!(marco.initial_value.minor(), 500_000);
        assert_eq!(marco.current_on, date(2026, 11, 30));
        assert_eq!(marco.current_value.minor(), 100_000);
        assert_eq!(marco.change.minor(), -400_000);
        assert_eq!(marco.change_percent, Some(Decimal::new(-80, 2)));
        assert_eq!(marco.days, 698);
        // 698 giorni / 365,25 = 1,9110198494… anni; tasso medio
        // −4.000,00 / 1,9110198494… = −2.093,12 €/anno (verificato in Python).
        assert_eq!(
            marco
                .average_linear_rate_per_year
                .as_ref()
                .map(Money::minor),
            Some(-209_312)
        );
        assert!(!marco.single_valuation);
        // Curva: i soli punti registrati, con variazioni e giorni.
        assert_eq!(marco.points.len(), 4);
        let expected_points = [
            (date(2025, 1, 1), 500_000, None, None),
            (date(2025, 6, 30), 400_000, Some(-100_000), Some(180)),
            (date(2025, 12, 31), 250_000, Some(-150_000), Some(184)),
            (date(2026, 11, 30), 100_000, Some(-150_000), Some(334)),
        ];
        for (point, (on, value, change, days)) in marco.points.iter().zip(expected_points) {
            assert_eq!(point.valued_on, on);
            assert_eq!(point.value.minor(), value);
            assert_eq!(point.change.map(|money| money.minor()), change);
            assert_eq!(point.days_since_previous, days);
        }
        let anticipo = report
            .credits
            .iter()
            .find(|credit| credit.label == "Anticipo fornitore")
            .unwrap();
        assert_eq!(anticipo.label, "Anticipo fornitore");
        assert_eq!(anticipo.initial_on, date(2025, 3, 1));
        assert_eq!(anticipo.initial_value.minor(), 200_000);
        assert_eq!(anticipo.current_value.minor(), 200_000);
        assert_eq!(anticipo.change.minor(), 0);
        assert_eq!(anticipo.change_percent, Some(Decimal::ZERO));
        assert_eq!(anticipo.days, 639);
        assert_eq!(
            anticipo
                .average_linear_rate_per_year
                .as_ref()
                .map(Money::minor),
            Some(0)
        );
        assert!(!anticipo.single_valuation);
        let totals = &report.totals;
        assert_eq!(totals.initial.minor(), 700_000);
        assert_eq!(totals.current.minor(), 300_000);
        assert_eq!(totals.change.minor(), -400_000);
        // −4.000 / 7.000 = −0,5714285714285714285714285714 (28 cifre,
        // verificato in Python con Decimal a 28 cifre).
        assert_eq!(
            totals.change_percent,
            Some(Decimal::from_str("-0.5714285714285714285714285714").unwrap())
        );
        assert!(report.rule.contains("senza stime di recuperabilità"));
        assert!(report.rule.contains("Veicoli e beni durevoli"));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("stesso nome")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Veicoli e beni durevoli")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("recuperabilità")));
    }

    #[test]
    fn empty_archive_has_empty_credits_report() {
        let report = analyze_credits(&[], date(2026, 12, 31), Currency::EUR).unwrap();
        assert!(report.empty);
        assert!(report.credits.is_empty());
        assert_eq!(report.totals.initial.minor(), 0);
        assert_eq!(report.totals.current.minor(), 0);
        assert_eq!(report.totals.change.minor(), 0);
        assert_eq!(report.totals.change_percent, None);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(CREDITS_EMPTY)));
        // E1 ed E3 sono dichiarati anche ad archivio vuoto.
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Veicoli e beni durevoli")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("recuperabilità")));
    }

    #[test]
    fn single_valuation_has_zero_change_and_no_rate() {
        let valuations = vec![valuation(
            ValuationKind::Receivable,
            "Prestito a Marco",
            date(2026, 6, 15),
            1_200_000,
        )];
        let report = analyze_credits(&valuations, date(2026, 12, 31), Currency::EUR).unwrap();
        assert!(!report.empty);
        assert_eq!(report.credits.len(), 1);
        let credit = &report.credits[0];
        assert!(credit.single_valuation);
        assert_eq!(credit.initial_value.minor(), 1_200_000);
        assert_eq!(credit.current_value.minor(), 1_200_000);
        assert_eq!(credit.change.minor(), 0);
        assert_eq!(credit.change_percent, Some(Decimal::ZERO));
        assert_eq!(credit.days, 0);
        assert_eq!(credit.years, None);
        assert_eq!(credit.average_linear_rate_per_year, None);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("una sola valutazione registrata")));
    }

    #[test]
    fn excluded_kinds_foreign_currency_and_future_valuations() {
        let valuations = vec![
            valuation(
                ValuationKind::Receivable,
                "Prestito a Marco",
                date(2025, 1, 1),
                500_000,
            ),
            valuation(
                ValuationKind::Receivable,
                "Prestito a Marco",
                date(2026, 1, 1),
                400_000,
            ),
            valuation(ValuationKind::Other, "Orologio", date(2025, 1, 1), 800_000),
            valuation(
                ValuationKind::Property,
                "Casa",
                date(2025, 1, 1),
                25_000_000,
            ),
            valuation(ValuationKind::Vehicle, "Auto", date(2025, 1, 1), 1_500_000),
            valuation(
                ValuationKind::Pension,
                "Fondo pensione",
                date(2025, 1, 1),
                900_000,
            ),
            valuation(ValuationKind::Tfr, "TFR", date(2025, 1, 1), 1_200_000),
            // Valutazione futura e in valuta diversa: escluse e dichiarate.
            valuation(
                ValuationKind::Receivable,
                "Credito futuro",
                date(2027, 1, 1),
                1_000_000,
            ),
            AssetValuation::new(
                ValuationKind::Receivable,
                "Credito in dollari",
                date(2025, 1, 1),
                Money::from_minor(1_000_000, Currency::USD),
            ),
        ];
        let report = analyze_credits(&valuations, date(2026, 12, 31), Currency::EUR).unwrap();
        assert_eq!(report.credits.len(), 1);
        assert_eq!(report.credits[0].label, "Prestito a Marco");
        assert_eq!(report.credits[0].change.minor(), -100_000);
        assert_eq!(report.totals.initial.minor(), 500_000);
        assert_eq!(report.totals.current.minor(), 400_000);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("data successiva")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("valuta diversa")));
    }

    proptest! {
        /// Invarianti per qualunque serie di valutazioni di uno stesso
        /// credito: variazione = attuale − iniziale; somma delle variazioni
        /// tra punti consecutivi = attuale − iniziale; tasso × anni
        /// ricostruisce la variazione entro un centesimo (arrotondamento
        /// half-even sul tasso).
        #[test]
        fn credit_invariants_hold_for_any_valuations(
            offsets in prop::collection::vec(0u16..1500, 1..=6),
            values in prop::collection::vec(0i64..2_000_000, 1..=6),
        ) {
            let mut offsets = offsets;
            offsets.sort_unstable();
            offsets.dedup();
            let mut values = values;
            values.truncate(offsets.len());
            while values.len() < offsets.len() {
                values.push(0);
            }
            let base_date = date(2024, 1, 1);
            let valuations: Vec<AssetValuation> = offsets
                .iter()
                .zip(values.iter())
                .map(|(offset, value)| {
                    valuation(
                        ValuationKind::Receivable,
                        "Credito",
                        base_date + Days::new(u64::from(*offset)),
                        *value,
                    )
                })
                .collect();
            let report =
                analyze_credits(&valuations, date(2030, 1, 1), Currency::EUR).unwrap();
            prop_assert_eq!(report.credits.len(), 1);
            let credit = &report.credits[0];
            prop_assert_eq!(
                credit.change.minor(),
                credit.current_value.minor() - credit.initial_value.minor()
            );
            let changes: i64 = credit
                .points
                .iter()
                .filter_map(|point| point.change.map(|money| money.minor()))
                .sum();
            prop_assert_eq!(
                changes,
                credit.current_value.minor() - credit.initial_value.minor()
            );
            if let (Some(years), Some(rate)) =
                (credit.years, credit.average_linear_rate_per_year)
            {
                let rebuilt = rate.to_decimal() * years;
                let diff = (rebuilt - credit.change.to_decimal()).abs();
                // Il tasso è arrotondato al centesimo: l'errore su
                // tasso × anni è al massimo 0,005 € per anno. A un
                // pareggio esatto di mezzo centesimo (es. tasso esatto
                // 1132,275 €/anno → 1132,28 half-even, 390 giorni) la
                // differenza è uguale al limite in aritmetica esatta:
                // Decimal a 28 cifre può spostare l'ultima cifra e far
                // fallire il confronto, quindi si aggiunge 1e-8 €,
                // un milionesimo di centesimo, solo per il rumore di
                // rappresentazione.
                let bound = years * Decimal::new(5, 3) + Decimal::new(1, 8);
                prop_assert!(diff <= bound, "tasso × anni = {rebuilt}");
            }
            prop_assert_eq!(
                report.totals.change.minor(),
                credit.change.minor()
            );
        }
    }
}
