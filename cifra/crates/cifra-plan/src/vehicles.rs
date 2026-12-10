//! Veicoli e beni durevoli (PAT-4): deprezzamento da valutazioni datate
//! inserite dall'utente.
//!
//! Il motore non stima alcun valore di mercato: usa solo i punti registrati
//! (`AssetValuation`) e li unisce senza interpolazione. La vendita attesa è
//! l'ultimo valore registrato, etichettata come tale; il costo di possesso
//! v1 è il solo deprezzamento (i costi di gestione non sono collegabili a un
//! bene e sono esclusi, vedi C5). Nessuna proiezione (C3).
//!
//! Sede: `cifra-plan`, funzione pura su `&[AssetValuation]`. Il calcolo usa
//! solo le valutazioni dello store: `cifra-plan` non dipende da
//! `cifra-store` (come `property.rs`, che riceve input già letti) e
//! `cifra-api` passa la fetta letta con `Store::valuations()`. `cifra-engine`
//! è scartata: ospita lo stato patrimoniale e il conto economico, non
//! l'analisi per bene; `cifra-api` è scartata per lo stesso motivo per cui
//! PAT-2 vi mise la composizione (servivano `engine` + `invest` insieme):
//! qui non serve comporre crate dello stesso livello.
//!
//! Decisioni sulle ambiguità C1–C5 (preparazione §4), prese al checkout:
//! - C1 (perimetro): due sezioni, `Veicoli` (`ValuationKind::Vehicle`) e
//!   `Altri beni durevoli` (`ValuationKind::Other`), con gli stessi calcoli.
//!   `Property`/`Pension`/`Tfr`/`Receivable` restano fuori (hanno le loro
//!   voci: PAT-3, PAT-5, PAT-8). La sezione `Other` include tutte le
//!   valutazioni di tipo `Other`: la pagina non può sapere se una voce
//!   `Other` sia davvero un bene durevole; lo si dichiara in `missing`
//!   quando la sezione non è vuota.
//! - C2 (identità del bene): raggruppamento per `label` esatta (più sezione).
//!   Due beni con lo stesso nome si fondono in un'unica riga: accettato in
//!   v1 perché un ID bene richiederebbe una migrazione schema (fuori voce);
//!   lo si dichiara in `missing` quando c'è almeno un bene.
//! - C3 (proiezione): NESSUNA curva proiettata in v1. Non esiste un valore
//!   residuo né un orizzonte dichiarato dall'utente: serviranno input utente
//!   + migrazione. Sviluppo futuro, non inventato.
//! - C4 (vendita attesa): ultimo valore registrato, con etichetta esplicita
//!   nella regola. Mai un prezzo di mercato da fonti esterne.
//! - C5 (costi di gestione): esclusi in v1 e dichiarati in `missing` quando
//!   c'è almeno un bene. Collegarli richiederebbe un collegamento
//!   spesa→bene che non esiste nel modello dati.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use cifra_domain::{AssetValuation, ValuationKind};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;

use crate::PlanError;

/// Giorni in un anno decimale (365,25), per il tasso lineare medio descrittivo.
const DAYS_PER_YEAR: Decimal = Decimal::from_parts(36_525, 0, 0, false, 2);

/// Regola della pagina, da mostrare a margine (preparazione §2).
pub const VEHICLES_RULE: &str = "Deprezzamento da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di mercato. Il costo di possesso è il solo deprezzamento finora; i costi di gestione non sono collegabili a un bene e non sono inclusi. La vendita attesa è l'ultimo valore registrato, non una stima di mercato.";

pub const VEHICLES_EMPTY: &str = "Nessuna valutazione di veicoli o altri beni durevoli registrata.";

/// Sezione della pagina: veicoli oppure altri beni durevoli (C1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DurableSection {
    Vehicle,
    Other,
}

impl DurableSection {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Vehicle => "Veicolo",
            Self::Other => "Altro bene durevole",
        }
    }

    /// Chiave stabile per il DTO (`"veicolo"` / `"altro"`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Vehicle => "veicolo",
            Self::Other => "altro",
        }
    }
}

/// Un punto registrato della curva di deprezzamento: solo valori reali,
/// senza interpolazione inventata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleCurvePoint {
    pub valued_on: NaiveDate,
    pub value: Money,
    /// Variazione rispetto al punto precedente; assente sul primo punto.
    pub change: Option<Money>,
    /// Giorni dal punto precedente; assente sul primo punto.
    pub days_since_previous: Option<i64>,
}

/// Un bene durevole con la sua curva di deprezzamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableGood {
    pub label: String,
    pub section: DurableSection,
    /// Prima valutazione registrata: valore di acquisto (C2: per `label`).
    pub purchase_on: NaiveDate,
    pub purchase_value: Money,
    /// Ultima valutazione ≤ `as_of`: valore attuale.
    pub current_on: NaiveDate,
    pub current_value: Money,
    /// I soli punti registrati, in ordine di data.
    pub points: Vec<VehicleCurvePoint>,
    /// Acquisto − attuale (può essere negativo se il bene si è rivalutato).
    pub depreciation: Money,
    /// Deprezzamento in frazione dell'acquisto, con segno (negativo in caso
    /// di deprezzamento, positivo in caso di rivalutazione); assente se
    /// l'acquisto è zero.
    pub depreciation_percent: Option<Decimal>,
    /// Giorni fra prima e ultima valutazione.
    pub days: i64,
    /// Anni decimali fra prima e ultima valutazione (`giorni / 365,25`);
    /// assente se prima e ultima valutazione coincidono.
    pub years: Option<Decimal>,
    /// Tasso lineare medio descrittivo (€/anno = deprezzamento / anni
    /// decimali); mai una previsione. Assente se gli anni sono zero.
    pub average_linear_rate_per_year: Option<Money>,
    /// Vendita attesa (C4): ultimo valore registrato, non una stima.
    pub expected_sale: Money,
    /// Costo di possesso v1 (C5): solo deprezzamento.
    pub ownership_cost: Money,
    /// Vero quando il bene ha una sola valutazione registrata: il
    /// deprezzamento è zero e il tasso medio non è calcolabile.
    pub single_valuation: bool,
}

/// Totali di pagina: somma su tutti i beni di entrambe le sezioni.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehiclesTotals {
    pub purchase: Money,
    pub current: Money,
    pub depreciation: Money,
    /// Deprezzamento totale in frazione dell'acquisto totale, con segno
    /// (negativo in caso di deprezzamento); assente se l'acquisto totale è
    /// zero.
    pub depreciation_percent: Option<Decimal>,
}

/// Analisi di veicoli e beni durevoli alla data scelta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehiclesReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub vehicles: Vec<DurableGood>,
    pub other_goods: Vec<DurableGood>,
    pub totals: VehiclesTotals,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
    pub empty: bool,
}

/// Variazione percentuale del valore (negativa in caso di deprezzamento,
/// come in §3: deprezzamento 6.000,00 € con −30,00%); assente se il valore
/// di riferimento è zero. Entrambi gli argomenti sono in unità maggiori
/// (`Money::to_decimal`); l'importo del deprezzamento resta invece positivo
/// (`acquisto − attuale`).
fn percent(delta: Decimal, whole: Decimal) -> Option<Decimal> {
    if whole.is_zero() {
        None
    } else {
        Some(delta / whole)
    }
}

fn build_good(
    label: &str,
    section: DurableSection,
    valuations: &[&AssetValuation],
    base: Currency,
    missing: &mut Vec<String>,
) -> Result<DurableGood, PlanError> {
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
        points.push(VehicleCurvePoint {
            valued_on: valuation.valued_on,
            value: valuation.value,
            change,
            days_since_previous,
        });
        previous = Some(valuation);
    }
    let first = valuations
        .first()
        .ok_or_else(|| PlanError::Invalid("bene senza valutazioni".into()))?;
    let last = valuations
        .last()
        .ok_or_else(|| PlanError::Invalid("bene senza valutazioni".into()))?;
    let depreciation = first.value.checked_sub(last.value)?;
    let days = (last.valued_on - first.valued_on).num_days();
    let years = if days > 0 {
        Some(Decimal::from(days) / DAYS_PER_YEAR)
    } else {
        None
    };
    // Tasso lineare medio descrittivo: deprezzamento / anni decimali.
    // Arrotondamento half-even una sola volta, sul risultato (mai sui
    // passaggi intermedi: `years` resta un Decimal non arrotondato).
    let average_linear_rate_per_year = match years {
        Some(years) => Some(Money::from_major(
            depreciation.to_decimal() / years,
            base,
            RoundingPolicy::HalfEven,
        )?),
        None => None,
    };
    let single_valuation = points.len() == 1;
    if single_valuation {
        missing.push(format!(
            "«{label}»: una sola valutazione registrata: il deprezzamento è zero e il tasso medio non è calcolabile."
        ));
    }
    Ok(DurableGood {
        label: label.to_string(),
        section,
        purchase_on: first.valued_on,
        purchase_value: first.value,
        current_on: last.valued_on,
        current_value: last.value,
        points,
        depreciation,
        depreciation_percent: percent(
            last.value.to_decimal() - first.value.to_decimal(),
            first.value.to_decimal(),
        ),
        days,
        years,
        average_linear_rate_per_year,
        expected_sale: last.value,
        ownership_cost: depreciation,
        single_valuation,
    })
}

/// Analizza veicoli e beni durevoli dalle valutazioni datate.
///
/// Raggruppa per (`section`, `label` esatta) le valutazioni `Vehicle` e
/// `Other` con data ≤ `as_of` e valuta nella valuta base; le altre
/// (`Property`, `Pension`, `Tfr`, `Receivable`) sono escluse perché hanno le
/// loro voci. Valutazioni future rispetto ad `as_of` e valutazioni in valuta
/// diversa dalla base sono escluse e dichiarate in `missing`.
pub fn analyze_vehicles(
    valuations: &[AssetValuation],
    as_of: NaiveDate,
    base: Currency,
) -> Result<VehiclesReport, PlanError> {
    let mut missing: Vec<String> = Vec::new();
    let mut groups: BTreeMap<(DurableSection, String), Vec<&AssetValuation>> = BTreeMap::new();
    let mut future_count = 0_usize;
    for valuation in valuations {
        let section = match valuation.kind {
            ValuationKind::Vehicle => DurableSection::Vehicle,
            ValuationKind::Other => DurableSection::Other,
            // C1: immobili, pensione, TFR e crediti hanno le loro voci.
            ValuationKind::Property
            | ValuationKind::Pension
            | ValuationKind::Tfr
            | ValuationKind::Receivable => continue,
        };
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
            .entry((section, valuation.label.clone()))
            .or_default()
            .push(valuation);
    }
    if future_count > 0 {
        missing.push(format!(
            "{future_count} valutazioni con data successiva a quella scelta ignorate."
        ));
    }

    let mut vehicles = Vec::new();
    let mut other_goods = Vec::new();
    for ((section, label), mut group) in groups {
        // `valuations()` è già ordinata per data, ma l'ordine qui non è un
        // contratto dello store: si riordina per data in modo stabile.
        group.sort_by_key(|valuation| valuation.valued_on);
        let good = build_good(&label, section, &group, base, &mut missing)?;
        match section {
            DurableSection::Vehicle => vehicles.push(good),
            DurableSection::Other => other_goods.push(good),
        }
    }

    let zero = Money::zero(base);
    let mut totals = VehiclesTotals {
        purchase: zero,
        current: zero,
        depreciation: zero,
        depreciation_percent: None,
    };
    for good in vehicles.iter().chain(other_goods.iter()) {
        totals.purchase = totals.purchase.checked_add(good.purchase_value)?;
        totals.current = totals.current.checked_add(good.current_value)?;
        totals.depreciation = totals.depreciation.checked_add(good.depreciation)?;
    }
    totals.depreciation_percent = percent(
        totals.current.to_decimal() - totals.purchase.to_decimal(),
        totals.purchase.to_decimal(),
    );

    let empty = vehicles.is_empty() && other_goods.is_empty();
    if empty {
        missing.push(VEHICLES_EMPTY.to_string());
    } else {
        // C2: il raggruppamento per nome esatto fonde omonimi.
        missing.push(
            "I beni sono raggruppati per nome esatto: due beni con lo stesso nome si fondono in un'unica riga."
                .to_string(),
        );
        // C5: i costi di gestione non sono collegabili a un bene.
        missing.push(
            "Costi di gestione (carburante, assicurazione, manutenzione, bollo) non collegabili a un bene: il costo di possesso è il solo deprezzamento."
                .to_string(),
        );
        // C1: la sezione Other non distingue i beni durevoli da altre voci.
        if !other_goods.is_empty() {
            missing.push(
                "«Altri beni durevoli» include tutte le valutazioni di tipo Altro: la pagina non può distinguere un bene durevole da altre voci."
                    .to_string(),
            );
        }
    }
    Ok(VehiclesReport {
        as_of,
        base,
        vehicles,
        other_goods,
        totals,
        rule: VEHICLES_RULE,
        missing,
        empty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Days;
    use proptest::prelude::*;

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
    /// «Auto»: acquisto 20.000,00 € al 01/01/2024, poi 18.000,00 € al
    /// 31/12/2024, 15.500,00 € al 31/12/2025, 14.000,00 € al 30/11/2026.
    /// «Moto»: acquisto 5.000,00 € al 01/01/2024, attuale 3.800,00 € al
    /// 30/11/2026 (le date della Moto non sono in §3: si usano le stesse
    /// dell'Auto, i totali non ne dipendono).
    fn golden_valuations() -> Vec<AssetValuation> {
        vec![
            valuation(ValuationKind::Vehicle, "Auto", date(2024, 1, 1), 2_000_000),
            valuation(
                ValuationKind::Vehicle,
                "Auto",
                date(2024, 12, 31),
                1_800_000,
            ),
            valuation(
                ValuationKind::Vehicle,
                "Auto",
                date(2025, 12, 31),
                1_550_000,
            ),
            valuation(
                ValuationKind::Vehicle,
                "Auto",
                date(2026, 11, 30),
                1_400_000,
            ),
            valuation(ValuationKind::Vehicle, "Moto", date(2024, 1, 1), 500_000),
            valuation(ValuationKind::Vehicle, "Moto", date(2026, 11, 30), 380_000),
        ]
    }

    #[test]
    fn vehicles_matches_golden_example_section_3() {
        let report =
            analyze_vehicles(&golden_valuations(), date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!report.empty);
        assert_eq!(report.vehicles.len(), 2);
        assert!(report.other_goods.is_empty());
        let auto = &report.vehicles[0];
        assert_eq!(auto.label, "Auto");
        assert_eq!(auto.purchase_on, date(2024, 1, 1));
        assert_eq!(auto.purchase_value.minor(), 2_000_000);
        assert_eq!(auto.current_on, date(2026, 11, 30));
        assert_eq!(auto.current_value.minor(), 1_400_000);
        assert_eq!(auto.depreciation.minor(), 600_000);
        assert_eq!(auto.depreciation_percent, Some(Decimal::new(-30, 2)));
        assert_eq!(auto.days, 1064);
        // 1.064 giorni / 365,25 = 2,9130732375… anni; tasso medio
        // 6.000,00 / 2,9130732375… = 2.059,68 €/anno (verificato in Python).
        assert_eq!(
            auto.average_linear_rate_per_year.as_ref().map(Money::minor),
            Some(205_968)
        );
        assert_eq!(auto.expected_sale.minor(), 1_400_000);
        assert_eq!(auto.ownership_cost.minor(), 600_000);
        assert!(!auto.single_valuation);
        // Curva: i soli punti registrati, con variazioni e giorni.
        assert_eq!(auto.points.len(), 4);
        let expected_points = [
            (date(2024, 1, 1), 2_000_000, None, None),
            (date(2024, 12, 31), 1_800_000, Some(-200_000), Some(365)),
            (date(2025, 12, 31), 1_550_000, Some(-250_000), Some(365)),
            (date(2026, 11, 30), 1_400_000, Some(-150_000), Some(334)),
        ];
        for (point, (on, value, change, days)) in auto.points.iter().zip(expected_points) {
            assert_eq!(point.valued_on, on);
            assert_eq!(point.value.minor(), value);
            assert_eq!(point.change.map(|money| money.minor()), change);
            assert_eq!(point.days_since_previous, days);
        }
        let moto = &report.vehicles[1];
        assert_eq!(moto.purchase_value.minor(), 500_000);
        assert_eq!(moto.current_value.minor(), 380_000);
        assert_eq!(moto.depreciation.minor(), 120_000);
        assert_eq!(moto.depreciation_percent, Some(Decimal::new(-24, 2)));
        let totals = &report.totals;
        assert_eq!(totals.purchase.minor(), 2_500_000);
        assert_eq!(totals.current.minor(), 1_780_000);
        assert_eq!(totals.depreciation.minor(), 720_000);
        assert_eq!(totals.depreciation_percent, Some(Decimal::new(-2_880, 4)));
        assert!(report.rule.contains("senza stime di mercato"));
        assert!(report.rule.contains("ultimo valore registrato"));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Costi di gestione")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("stesso nome")));
    }

    #[test]
    fn empty_archive_has_empty_vehicles_report() {
        let report = analyze_vehicles(&[], date(2026, 12, 31), Currency::EUR).unwrap();
        assert!(report.empty);
        assert!(report.vehicles.is_empty());
        assert!(report.other_goods.is_empty());
        assert_eq!(report.totals.purchase.minor(), 0);
        assert_eq!(report.totals.current.minor(), 0);
        assert_eq!(report.totals.depreciation.minor(), 0);
        assert_eq!(report.totals.depreciation_percent, None);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(VEHICLES_EMPTY)));
    }

    #[test]
    fn single_valuation_has_zero_depreciation_and_no_rate() {
        let valuations = vec![valuation(
            ValuationKind::Vehicle,
            "Auto",
            date(2026, 6, 15),
            1_200_000,
        )];
        let report = analyze_vehicles(&valuations, date(2026, 12, 31), Currency::EUR).unwrap();
        assert!(!report.empty);
        assert_eq!(report.vehicles.len(), 1);
        let auto = &report.vehicles[0];
        assert!(auto.single_valuation);
        assert_eq!(auto.purchase_value.minor(), 1_200_000);
        assert_eq!(auto.current_value.minor(), 1_200_000);
        assert_eq!(auto.depreciation.minor(), 0);
        assert_eq!(auto.depreciation_percent, Some(Decimal::ZERO));
        assert_eq!(auto.days, 0);
        assert_eq!(auto.years, None);
        assert_eq!(auto.average_linear_rate_per_year, None);
        assert_eq!(auto.expected_sale.minor(), 1_200_000);
        assert_eq!(auto.ownership_cost.minor(), 0);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("una sola valutazione registrata")));
    }

    #[test]
    fn other_section_and_excluded_kinds() {
        let valuations = vec![
            valuation(ValuationKind::Other, "Orologio", date(2025, 1, 1), 800_000),
            valuation(ValuationKind::Other, "Orologio", date(2026, 1, 1), 750_000),
            valuation(
                ValuationKind::Property,
                "Casa",
                date(2025, 1, 1),
                25_000_000,
            ),
            valuation(ValuationKind::Tfr, "TFR", date(2025, 1, 1), 1_200_000),
            // Valutazione futura e in valuta diversa: escluse e dichiarate.
            valuation(
                ValuationKind::Vehicle,
                "Auto futura",
                date(2027, 1, 1),
                1_000_000,
            ),
            AssetValuation::new(
                ValuationKind::Vehicle,
                "Auto in dollari",
                date(2025, 1, 1),
                Money::from_minor(1_000_000, Currency::USD),
            ),
        ];
        let report = analyze_vehicles(&valuations, date(2026, 12, 31), Currency::EUR).unwrap();
        assert!(report.vehicles.is_empty());
        assert_eq!(report.other_goods.len(), 1);
        assert_eq!(report.other_goods[0].label, "Orologio");
        assert_eq!(report.other_goods[0].depreciation.minor(), 50_000);
        assert_eq!(report.totals.purchase.minor(), 800_000);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("tipo Altro")));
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
        /// Invarianti per qualunque serie di valutazioni di uno stesso bene:
        /// deprezzamento = acquisto − attuale; somma delle variazioni tra
        /// punti consecutivi = attuale − acquisto; vendita attesa e costo di
        /// possesso coincidono con attuale e deprezzamento; tasso × anni
        /// ricostruisce il deprezzamento entro un centesimo (arrotondamento
        /// half-even sul tasso).
        #[test]
        fn vehicle_invariants_hold_for_any_valuations(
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
                        ValuationKind::Vehicle,
                        "Bene",
                        base_date + Days::new(u64::from(*offset)),
                        *value,
                    )
                })
                .collect();
            let report =
                analyze_vehicles(&valuations, date(2030, 1, 1), Currency::EUR).unwrap();
            prop_assert_eq!(report.vehicles.len(), 1);
            let good = &report.vehicles[0];
            prop_assert_eq!(
                good.depreciation.minor(),
                good.purchase_value.minor() - good.current_value.minor()
            );
            prop_assert_eq!(good.expected_sale, good.current_value);
            prop_assert_eq!(good.ownership_cost, good.depreciation);
            let changes: i64 = good
                .points
                .iter()
                .filter_map(|point| point.change.map(|money| money.minor()))
                .sum();
            prop_assert_eq!(
                changes,
                good.current_value.minor() - good.purchase_value.minor()
            );
            if let (Some(years), Some(rate)) =
                (good.years, good.average_linear_rate_per_year)
            {
                let rebuilt = rate.to_decimal() * years;
                let diff = (rebuilt - good.depreciation.to_decimal()).abs();
                // Il tasso è arrotondato al centesimo: l'errore su
                // tasso × anni è al massimo 0,005 € per anno. A un
                // pareggio esatto di mezzo centesimo (tasso esatto
                // 8632,075 €/anno, 705 giorni: il quoziente Decimal a
                // 28 cifre è 8632,07499… → 8632,07) la differenza è
                // uguale al limite in aritmetica esatta: Decimal può
                // spostare l'ultima cifra e far fallire il confronto,
                // quindi si aggiunge 1e-8 €, un milionesimo di
                // centesimo, solo per il rumore di rappresentazione.
                // Stesso limite già corretto in credits.rs (PAT-8).
                let bound = years * Decimal::new(5, 3) + Decimal::new(1, 8);
                prop_assert!(diff <= bound, "tasso × anni = {rebuilt}");
            }
            prop_assert_eq!(
                report.totals.depreciation.minor(),
                good.depreciation.minor()
            );
        }
    }
}
