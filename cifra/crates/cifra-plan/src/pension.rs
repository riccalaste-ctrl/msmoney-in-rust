//! Previdenza e TFR (PAT-5): crescita da valutazioni datate inserite
//! dall'utente.
//!
//! Il motore non stima né proietta nulla: usa solo i punti registrati
//! (`AssetValuation`) e li unisce senza interpolazione. La crescita è la
//! differenza fra l'ultimo e il primo valore registrato; il tasso lineare
//! medio è solo descrittivo. La rivalutazione legale del TFR (1,5% + 75%
//! dell'inflazione) è una regola fiscale: NON è mai calcolata né hard-coded
//! in v1 (AGENTS.md §2.6, PROMPT MASTER §5). Versamenti, rendimento e costi
//! del fondo pensione e contributi pubblici non hanno alcuna fonte dati in
//! v1 e sono dichiarati in `missing`, non inventati.
//!
//! Sede: `cifra-plan`, funzione pura su `&[AssetValuation]`, come
//! `vehicles.rs` (PAT-4). `cifra-plan` non dipende da `cifra-store`: la
//! stima di pensione pubblica inserita dall'utente arriva già letta da
//! `cifra-api` (lettura sola da `fire_config`, vedi D4) come parametro
//! `Option<PublicPensionEstimate>`; PAT-5 non scrive mai la stima.
//!
//! Decisioni sulle ambiguità D1–D6 (preparazione §4), prese al checkout:
//! - D1 (perimetro): due sezioni, `TFR` (`ValuationKind::Tfr`) e `Fondo
//!   pensione` (`ValuationKind::Pension`), con gli stessi calcoli.
//!   `Property`/`Vehicle`/`Other`/`Receivable` restano fuori (hanno le loro
//!   voci). Una sezione vuota resta una scheda con messaggio di assenza
//!   (`missing`), non una sezione assente: i vettori sono sempre presenti
//!   nel report.
//! - D2 (identità del bene): raggruppamento per `label` esatta (più
//!   sezione). Due TFR omonimi (es. due datori di lavoro con la stessa
//!   etichetta) si fondono in un'unica riga: accettato in v1 perché un ID
//!   bene richiederebbe una migrazione schema (fuori voce); lo si dichiara
//!   in `missing` quando c'è almeno un bene (stesso precedente PAT-4 C2).
//! - D3 (crescita senza formula legale): le variazioni fra punti registrati
//!   sono mostrate così come sono; la rivalutazione TFR non è mai calcolata
//!   né proiettata in v1. Se in futuro servirà, la regola va in `rules/`
//!   versionata con fonte e data di verifica.
//! - D4 (pensione pubblica stimata): lettura sola da `fire_config`
//!   (`pension_monthly`, `pension_age`) se presente, altrimenti in
//!   `missing` («pensione pubblica stimata non inserita»). PAT-5 in v1 NON
//!   scrive la stima: l'inserimento resta nella simulazione FIRE. Una
//!   stima pari a zero o non valorizzata equivale a «non inserita».
//! - D5 (versamenti/rendimento/costi e contributi): esclusi in v1 e
//!   dichiarati in `missing`; lo scorporo versamenti/rendimento richiede
//!   una nuova entità contributi + migrazione, fuori voce.
//! - D6 (sede): motore in `cifra-plan`; API `POST /api/wealth/pension`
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
pub const PENSION_RULE: &str = "Previdenza e TFR da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime né proiezioni. La crescita è la differenza fra l'ultimo e il primo valore registrato. La rivalutazione legale del TFR non è calcolata in questa versione. La pensione pubblica stimata, se presente, è il valore inserito dall'utente nella simulazione FIRE, mai un calcolo.";

pub const PENSION_EMPTY: &str = "Nessuna valutazione di TFR o fondo pensione registrata.";

/// Fonte dichiarata della stima di pensione pubblica (D4): valore inserito
/// dall'utente, mai un calcolo.
pub const PUBLIC_PENSION_SOURCE: &str = "inserita dall'utente nella simulazione FIRE";

/// Sezione della pagina: TFR oppure fondo pensione (D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PensionSection {
    Tfr,
    Pension,
}

impl PensionSection {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Tfr => "TFR",
            Self::Pension => "Fondo pensione",
        }
    }

    /// Chiave stabile per il DTO (`"tfr"` / `"fondo_pensione"`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Tfr => "tfr",
            Self::Pension => "fondo_pensione",
        }
    }
}

/// Un punto registrato della curva di crescita: solo valori reali, senza
/// interpolazione inventata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PensionCurvePoint {
    pub valued_on: NaiveDate,
    pub value: Money,
    /// Variazione rispetto al punto precedente; assente sul primo punto.
    pub change: Option<Money>,
    /// Giorni dal punto precedente; assente sul primo punto.
    pub days_since_previous: Option<i64>,
}

/// Stima di pensione pubblica inserita dall'utente (D4): lettura sola, mai
/// calcolata da PAT-5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicPensionEstimate {
    /// Importo mensile stimato inserito dall'utente.
    pub monthly: Money,
    /// Età da cui decorre la stima, inserita dall'utente.
    pub from_age: u32,
}

impl PublicPensionEstimate {
    /// Fonte dichiarata della stima (D4).
    pub fn source(&self) -> &'static str {
        PUBLIC_PENSION_SOURCE
    }
}

/// Un bene previdenziale (TFR o fondo pensione) con la sua curva di crescita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetirementHolding {
    pub label: String,
    pub section: PensionSection,
    /// Prima valutazione registrata.
    pub initial_on: NaiveDate,
    pub initial_value: Money,
    /// Ultima valutazione ≤ `as_of`: valore attuale.
    pub current_on: NaiveDate,
    pub current_value: Money,
    /// I soli punti registrati, in ordine di data.
    pub points: Vec<PensionCurvePoint>,
    /// Attuale − iniziale (positiva se cresce: convenzione opposta a PAT-4,
    /// dove il deprezzamento è acquisto − attuale).
    pub growth: Money,
    /// Crescita in frazione del valore iniziale, con segno (positiva se
    /// cresce); assente se il valore iniziale è zero.
    pub growth_percent: Option<Decimal>,
    /// Giorni fra prima e ultima valutazione.
    pub days: i64,
    /// Anni decimali fra prima e ultima valutazione (`giorni / 365,25`);
    /// assente se prima e ultima valutazione coincidono.
    pub years: Option<Decimal>,
    /// Tasso lineare medio descrittivo (€/anno = crescita / anni decimali);
    /// mai una previsione. Assente se gli anni sono zero.
    pub average_linear_rate_per_year: Option<Money>,
    /// Vero quando il bene ha una sola valutazione registrata: la crescita
    /// è zero e il tasso medio non è calcolabile.
    pub single_valuation: bool,
}

/// Totali di pagina: somma su tutti i beni di entrambe le sezioni.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PensionTotals {
    pub initial: Money,
    pub current: Money,
    pub growth: Money,
    /// Crescita totale in frazione del valore iniziale totale, con segno
    /// (positiva se cresce); assente se l'iniziale totale è zero.
    pub growth_percent: Option<Decimal>,
}

/// Analisi di previdenza e TFR alla data scelta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PensionReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub tfr: Vec<RetirementHolding>,
    pub pension_funds: Vec<RetirementHolding>,
    pub totals: PensionTotals,
    /// Stima di pensione pubblica inserita dall'utente (D4); assente se non
    /// inserita.
    pub public_pension: Option<PublicPensionEstimate>,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
    pub empty: bool,
}

/// Variazione percentuale del valore (positiva se cresce); assente se il
/// valore di riferimento è zero. Entrambi gli argomenti sono in unità
/// maggiori (`Money::to_decimal`).
fn percent(delta: Decimal, whole: Decimal) -> Option<Decimal> {
    if whole.is_zero() {
        None
    } else {
        Some(delta / whole)
    }
}

fn build_holding(
    label: &str,
    section: PensionSection,
    valuations: &[&AssetValuation],
    base: Currency,
    missing: &mut Vec<String>,
) -> Result<RetirementHolding, PlanError> {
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
        points.push(PensionCurvePoint {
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
    // D3: crescita = attuale − iniziale, così come registrata; nessuna
    // rivalutazione legale calcolata.
    let growth = last.value.checked_sub(first.value)?;
    let days = (last.valued_on - first.valued_on).num_days();
    let years = if days > 0 {
        Some(Decimal::from(days) / DAYS_PER_YEAR)
    } else {
        None
    };
    // Tasso lineare medio descrittivo: crescita / anni decimali.
    // Arrotondamento half-even una sola volta, sul risultato (mai sui
    // passaggi intermedi: `years` resta un Decimal non arrotondato).
    let average_linear_rate_per_year = match years {
        Some(years) => Some(Money::from_major(
            growth.to_decimal() / years,
            base,
            RoundingPolicy::HalfEven,
        )?),
        None => None,
    };
    let single_valuation = points.len() == 1;
    if single_valuation {
        missing.push(format!(
            "«{label}»: una sola valutazione registrata: la crescita è zero e il tasso medio non è calcolabile."
        ));
    }
    Ok(RetirementHolding {
        label: label.to_string(),
        section,
        initial_on: first.valued_on,
        initial_value: first.value,
        current_on: last.valued_on,
        current_value: last.value,
        points,
        growth,
        growth_percent: percent(
            last.value.to_decimal() - first.value.to_decimal(),
            first.value.to_decimal(),
        ),
        days,
        years,
        average_linear_rate_per_year,
        single_valuation,
    })
}

/// Analizza TFR e fondo pensione dalle valutazioni datate.
///
/// Raggruppa per (`section`, `label` esatta) le valutazioni `Tfr` e
/// `Pension` con data ≤ `as_of` e valuta nella valuta base; le altre
/// (`Property`, `Vehicle`, `Other`, `Receivable`) sono escluse perché hanno
/// le loro voci. Valutazioni future rispetto ad `as_of` e valutazioni in
/// valuta diversa dalla base sono escluse e dichiarate in `missing`.
/// La stima di pensione pubblica (`public_pension`) arriva già letta da
/// `cifra-api` (D4) e viene solo riportata, mai ricalcolata.
pub fn analyze_pension(
    valuations: &[AssetValuation],
    as_of: NaiveDate,
    base: Currency,
    public_pension: Option<PublicPensionEstimate>,
) -> Result<PensionReport, PlanError> {
    let mut missing: Vec<String> = Vec::new();
    let mut groups: BTreeMap<(PensionSection, String), Vec<&AssetValuation>> = BTreeMap::new();
    let mut future_count = 0_usize;
    for valuation in valuations {
        let section = match valuation.kind {
            ValuationKind::Tfr => PensionSection::Tfr,
            ValuationKind::Pension => PensionSection::Pension,
            // D1: immobili, veicoli, altri beni e crediti hanno le loro voci.
            ValuationKind::Property
            | ValuationKind::Vehicle
            | ValuationKind::Other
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

    let mut tfr = Vec::new();
    let mut pension_funds = Vec::new();
    for ((section, label), mut group) in groups {
        // `valuations()` è già ordinata per data, ma l'ordine qui non è un
        // contratto dello store: si riordina per data in modo stabile.
        group.sort_by_key(|valuation| valuation.valued_on);
        let holding = build_holding(&label, section, &group, base, &mut missing)?;
        match section {
            PensionSection::Tfr => tfr.push(holding),
            PensionSection::Pension => pension_funds.push(holding),
        }
    }

    let zero = Money::zero(base);
    let mut totals = PensionTotals {
        initial: zero,
        current: zero,
        growth: zero,
        growth_percent: None,
    };
    for holding in tfr.iter().chain(pension_funds.iter()) {
        totals.initial = totals.initial.checked_add(holding.initial_value)?;
        totals.current = totals.current.checked_add(holding.current_value)?;
        totals.growth = totals.growth.checked_add(holding.growth)?;
    }
    totals.growth_percent = percent(
        totals.current.to_decimal() - totals.initial.to_decimal(),
        totals.initial.to_decimal(),
    );

    let empty = tfr.is_empty() && pension_funds.is_empty();
    if empty {
        missing.push(PENSION_EMPTY.to_string());
    } else {
        // D2: il raggruppamento per nome esatto fonde omonimi.
        missing.push(
            "I beni sono raggruppati per nome esatto: due beni con lo stesso nome si fondono in un'unica riga."
                .to_string(),
        );
        // D5: versamenti, rendimento e costi del fondo non sono calcolabili
        // in v1: non esiste alcuna fonte dati.
        missing.push(
            "Versamenti, rendimento e costi del fondo pensione non calcolabili in questa versione: non esiste alcuna fonte dati che li colleghi al fondo."
                .to_string(),
        );
        // D5: contributi pubblici senza fonte dati in v1.
        missing.push(
            "Contributi pubblici non disponibili in questa versione: nessuna fonte dati."
                .to_string(),
        );
        // D3: la rivalutazione legale del TFR non è calcolata.
        missing.push(
            "Rivalutazione legale del TFR non calcolata in questa versione: si mostrano solo i valori registrati e le variazioni fra punti."
                .to_string(),
        );
    }
    // D4: pensione pubblica stimata assente se non inserita dall'utente.
    if public_pension.is_none() {
        missing.push(
            "Pensione pubblica stimata non inserita: inserirla nella simulazione FIRE per vederla qui."
                .to_string(),
        );
    }
    Ok(PensionReport {
        as_of,
        base,
        tfr,
        pension_funds,
        totals,
        public_pension,
        rule: PENSION_RULE,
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
    /// TFR «TFR maturato»: 10.000,00 € al 01/01/2024, 12.400,00 € al
    /// 31/12/2024, 15.100,00 € al 31/12/2025, 17.300,00 € al 30/11/2026.
    /// Fondo «Fondo pensione»: 8.000,00 € al 01/01/2024, 9.600,00 € al
    /// 31/12/2025, 10.400,00 € al 30/11/2026.
    /// Pensione pubblica stimata (input utente, non calcolata): 1.800,00
    /// €/mese da 67 anni.
    fn golden_valuations() -> Vec<AssetValuation> {
        vec![
            valuation(
                ValuationKind::Tfr,
                "TFR maturato",
                date(2024, 1, 1),
                1_000_000,
            ),
            valuation(
                ValuationKind::Tfr,
                "TFR maturato",
                date(2024, 12, 31),
                1_240_000,
            ),
            valuation(
                ValuationKind::Tfr,
                "TFR maturato",
                date(2025, 12, 31),
                1_510_000,
            ),
            valuation(
                ValuationKind::Tfr,
                "TFR maturato",
                date(2026, 11, 30),
                1_730_000,
            ),
            valuation(
                ValuationKind::Pension,
                "Fondo pensione",
                date(2024, 1, 1),
                800_000,
            ),
            valuation(
                ValuationKind::Pension,
                "Fondo pensione",
                date(2025, 12, 31),
                960_000,
            ),
            valuation(
                ValuationKind::Pension,
                "Fondo pensione",
                date(2026, 11, 30),
                1_040_000,
            ),
        ]
    }

    fn golden_public_pension() -> PublicPensionEstimate {
        PublicPensionEstimate {
            monthly: money(180_000),
            from_age: 67,
        }
    }

    #[test]
    fn pension_matches_golden_example_section_3() {
        let report = analyze_pension(
            &golden_valuations(),
            date(2026, 11, 30),
            Currency::EUR,
            Some(golden_public_pension()),
        )
        .unwrap();
        assert!(!report.empty);
        assert_eq!(report.tfr.len(), 1);
        assert_eq!(report.pension_funds.len(), 1);
        let tfr = &report.tfr[0];
        assert_eq!(tfr.label, "TFR maturato");
        assert_eq!(tfr.section, PensionSection::Tfr);
        assert_eq!(tfr.initial_on, date(2024, 1, 1));
        assert_eq!(tfr.initial_value.minor(), 1_000_000);
        assert_eq!(tfr.current_on, date(2026, 11, 30));
        assert_eq!(tfr.current_value.minor(), 1_730_000);
        assert_eq!(tfr.growth.minor(), 730_000);
        assert_eq!(tfr.growth_percent, Some(Decimal::new(73, 2)));
        assert_eq!(tfr.days, 1064);
        // 1.064 giorni / 365,25 = 2,9130732375… anni; tasso medio
        // 7.300,00 / 2,9130732375… = 2.505,94 €/anno (verificato in Python).
        assert_eq!(
            tfr.average_linear_rate_per_year.as_ref().map(Money::minor),
            Some(250_594)
        );
        assert!(!tfr.single_valuation);
        // Curva: i soli punti registrati, con variazioni e giorni.
        assert_eq!(tfr.points.len(), 4);
        let expected_points = [
            (date(2024, 1, 1), 1_000_000, None, None),
            (date(2024, 12, 31), 1_240_000, Some(240_000), Some(365)),
            (date(2025, 12, 31), 1_510_000, Some(270_000), Some(365)),
            (date(2026, 11, 30), 1_730_000, Some(220_000), Some(334)),
        ];
        for (point, (on, value, change, days)) in tfr.points.iter().zip(expected_points) {
            assert_eq!(point.valued_on, on);
            assert_eq!(point.value.minor(), value);
            assert_eq!(point.change.map(|money| money.minor()), change);
            assert_eq!(point.days_since_previous, days);
        }
        let fund = &report.pension_funds[0];
        assert_eq!(fund.label, "Fondo pensione");
        assert_eq!(fund.section, PensionSection::Pension);
        assert_eq!(fund.initial_value.minor(), 800_000);
        assert_eq!(fund.current_value.minor(), 1_040_000);
        assert_eq!(fund.growth.minor(), 240_000);
        assert_eq!(fund.growth_percent, Some(Decimal::new(30, 2)));
        assert_eq!(fund.days, 1064);
        // 2.400,00 / 2,9130732375… = 823,87 €/anno (verificato in Python).
        assert_eq!(
            fund.average_linear_rate_per_year.as_ref().map(Money::minor),
            Some(82_387)
        );
        assert_eq!(fund.points.len(), 3);
        let expected_fund_points = [
            (date(2024, 1, 1), 800_000, None, None),
            (date(2025, 12, 31), 960_000, Some(160_000), Some(730)),
            (date(2026, 11, 30), 1_040_000, Some(80_000), Some(334)),
        ];
        for (point, (on, value, change, days)) in fund.points.iter().zip(expected_fund_points) {
            assert_eq!(point.valued_on, on);
            assert_eq!(point.value.minor(), value);
            assert_eq!(point.change.map(|money| money.minor()), change);
            assert_eq!(point.days_since_previous, days);
        }
        let totals = &report.totals;
        assert_eq!(totals.initial.minor(), 1_800_000);
        assert_eq!(totals.current.minor(), 2_770_000);
        assert_eq!(totals.growth.minor(), 970_000);
        // 9.700 / 18.000 = 0,538888…: si confronta arrotondato a 4 decimali.
        assert_eq!(
            totals.growth_percent.map(|value| value.round_dp(4)),
            Some(Decimal::new(5_389, 4))
        );
        // Pensione pubblica stimata: riportata così come inserita, mai
        // ricalcolata (D4).
        let public = report.public_pension.as_ref().unwrap();
        assert_eq!(public.monthly.minor(), 180_000);
        assert_eq!(public.from_age, 67);
        assert_eq!(public.source(), PUBLIC_PENSION_SOURCE);
        assert!(report.rule.contains("senza stime né proiezioni"));
        assert!(report.rule.contains("rivalutazione legale"));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("stesso nome")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Versamenti, rendimento e costi")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Contributi pubblici")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Rivalutazione legale")));
    }

    #[test]
    fn empty_archive_has_empty_pension_report() {
        let report = analyze_pension(&[], date(2026, 12, 31), Currency::EUR, None).unwrap();
        assert!(report.empty);
        assert!(report.tfr.is_empty());
        assert!(report.pension_funds.is_empty());
        assert_eq!(report.totals.initial.minor(), 0);
        assert_eq!(report.totals.current.minor(), 0);
        assert_eq!(report.totals.growth.minor(), 0);
        assert_eq!(report.totals.growth_percent, None);
        assert!(report.public_pension.is_none());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(PENSION_EMPTY)));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Pensione pubblica stimata non inserita")));
    }

    #[test]
    fn single_valuation_has_zero_growth_and_no_rate() {
        let valuations = vec![valuation(
            ValuationKind::Tfr,
            "TFR maturato",
            date(2026, 6, 15),
            1_200_000,
        )];
        let report = analyze_pension(&valuations, date(2026, 12, 31), Currency::EUR, None).unwrap();
        assert!(!report.empty);
        assert_eq!(report.tfr.len(), 1);
        let tfr = &report.tfr[0];
        assert!(tfr.single_valuation);
        assert_eq!(tfr.initial_value.minor(), 1_200_000);
        assert_eq!(tfr.current_value.minor(), 1_200_000);
        assert_eq!(tfr.growth.minor(), 0);
        assert_eq!(tfr.growth_percent, Some(Decimal::ZERO));
        assert_eq!(tfr.days, 0);
        assert_eq!(tfr.years, None);
        assert_eq!(tfr.average_linear_rate_per_year, None);
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("una sola valutazione registrata")));
    }

    #[test]
    fn other_kinds_and_exclusions() {
        let valuations = vec![
            valuation(
                ValuationKind::Pension,
                "Fondo pensione",
                date(2025, 1, 1),
                800_000,
            ),
            valuation(
                ValuationKind::Pension,
                "Fondo pensione",
                date(2026, 1, 1),
                900_000,
            ),
            valuation(
                ValuationKind::Property,
                "Casa",
                date(2025, 1, 1),
                25_000_000,
            ),
            valuation(ValuationKind::Vehicle, "Auto", date(2025, 1, 1), 2_000_000),
            valuation(
                ValuationKind::Tfr,
                "TFR futuro",
                date(2027, 1, 1),
                1_000_000,
            ),
            AssetValuation::new(
                ValuationKind::Tfr,
                "TFR in dollari",
                date(2025, 1, 1),
                Money::from_minor(1_000_000, Currency::USD),
            ),
        ];
        let report = analyze_pension(&valuations, date(2026, 12, 31), Currency::EUR, None).unwrap();
        assert!(report.tfr.is_empty());
        assert_eq!(report.pension_funds.len(), 1);
        assert_eq!(report.pension_funds[0].label, "Fondo pensione");
        assert_eq!(report.pension_funds[0].growth.minor(), 100_000);
        assert_eq!(report.totals.initial.minor(), 800_000);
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
        /// crescita = attuale − iniziale; somma delle variazioni tra punti
        /// consecutivi = attuale − iniziale; tasso × anni ricostruisce la
        /// crescita entro un centesimo (arrotondamento half-even sul tasso).
        #[test]
        fn pension_invariants_hold_for_any_valuations(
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
                        ValuationKind::Tfr,
                        "Bene",
                        base_date + Days::new(u64::from(*offset)),
                        *value,
                    )
                })
                .collect();
            let report = analyze_pension(
                &valuations,
                date(2030, 1, 1),
                Currency::EUR,
                None,
            )
            .unwrap();
            prop_assert_eq!(report.tfr.len(), 1);
            let holding = &report.tfr[0];
            prop_assert_eq!(
                holding.growth.minor(),
                holding.current_value.minor() - holding.initial_value.minor()
            );
            let changes: i64 = holding
                .points
                .iter()
                .filter_map(|point| point.change.map(|money| money.minor()))
                .sum();
            prop_assert_eq!(
                changes,
                holding.current_value.minor() - holding.initial_value.minor()
            );
            if let (Some(years), Some(rate)) =
                (holding.years, holding.average_linear_rate_per_year)
            {
                let rebuilt = rate.to_decimal() * years;
                let diff = (rebuilt - holding.growth.to_decimal()).abs();
                // Il tasso è arrotondato al centesimo: l'errore su
                // tasso × anni è al massimo 0,005 € per anno. Il margine di
                // 1e-18 copre il caso di pareggio esatto (…)5, dove la
                // divisione a 28 cifre cade appena sopra la metà e half-even
                // arrotonda per eccesso: senza margine il confronto falliva
                // per 1e-25, non per un errore del motore.
                let bound = years * Decimal::new(5, 3) + Decimal::new(1, 18);
                prop_assert!(diff <= bound, "tasso × anni = {rebuilt}");
            }
            prop_assert_eq!(report.totals.growth.minor(), holding.growth.minor());
        }
    }
}
