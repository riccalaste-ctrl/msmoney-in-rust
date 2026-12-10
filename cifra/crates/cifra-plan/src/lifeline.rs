//! Linea della vita (PIA-8): proiezione deterministica anno per anno con
//! eventi pianificati (pensionamento, acquisto casa, nascita figli,
//! eredità, ...), confronto con la baseline senza eventi e vettore degli
//! aggiustamenti annui che alimenta il Monte Carlo FIRE (`fire.rs`, PIA-3)
//! e gli scenari «e se…» (PIA-9).
//!
//! Il motore è **deterministico**: rendimento e inflazione costanti scelti
//! dall'utente, nessuna estrazione casuale, nessun seme. È distinto dal
//! Monte Carlo FIRE, che modella la variabilità dei rendimenti con
//! `ChaCha8`, e dal decumulo (`decumulation.rs`, PIA-6), che preleva da
//! tre comparti con soglie di guardia: qui lo stato è reddito/spesa/
//! capitale, senza soglie. L'ordine delle operazioni è fissato (§2.2 della
//! preparazione, documentato in `DOMAIN.md` §10.4): prima matura il
//! rendimento sul capitale di inizio anno, poi si sommano reddito e spesa
//! dell'anno (con gli eventi ricorrenti rivalutati) e gli eventi di
//! capitale. Il rendimento dell'anno non matura su reddito, spesa ed
//! eventi di capitale dell'anno stesso.
//!
//! Tutti gli importi sono `Money` (unità minori, arrotondamento half-even
//! una sola volta sul risultato, mai sui passaggi intermedi); tassi e
//! percentuali sono `Decimal`, mai `f64` (AGENTS.md §2.5).
//!
//! Decisioni sulle ambiguità E1–E8 (preparazione §7), prese al checkout:
//! - E1 (capitale iniziale di default): il motore vede solo il capitale
//!   iniziale passato come parametro. L'API precompila il patrimonio
//!   netto (`net_worth.net`, come PIA-6 E1 per la parte non prelevabile
//!   dichiarata in `missing`): la linea della vita è una traiettoria del
//!   patrimonio, non un piano di prelievo, quindi parte dal netto e non
//!   dal solo prelevabile; la scelta è documentata qui e nel verbale.
//! - E2 (pensionamento e FIRE): l'evento di pensionamento è un delta di
//!   reddito ricorrente e **non** imposta `independence_age` né
//!   `pension_age`; l'API precompila l'evento da `fire_config` (come
//!   PIA-6 E3), modificabile e cancellabile, senza scrivere in
//!   `fire_config`. Il disallineamento fra anno del pensionamento e
//!   `independence_age` è dichiarato in `missing` dall'API.
//! - E3 (elenco dei tipi di evento): elenco chiuso di 7 tipi (§2.1 della
//!   preparazione) + nota libera; un tipo libero comprometterebbe i
//!   raggruppamenti di PIA-9.
//! - E4 (ricorrenza e importi): importi **annui** in v1 (niente mensili);
//!   ricorrente senza fine = fino a fine orizzonte; una tantum di
//!   capitale in euro nominali, non rivalutata. Importo zero rifiutato.
//!   L'arrotondamento è per singolo evento e non sul totale dei delta.
//!   Un evento di capitale ricorrente (ammesso dal tipo) vale nominale
//!   ogni anno attivo; l'interfaccia propone «una tantum» per il capitale.
//! - E5 (collegamento agli obiettivi): di sola lettura; l'evento non
//!   modifica `goal`. Il versamento mensile necessario e il
//!   disallineamento con `target_on` sono calcolati dall'API, che conosce
//!   gli obiettivi; il motore vede solo gli eventi.
//! - E6 (alimentazione del Monte Carlo): `monte_carlo_fire` riceve il
//!   campo opzionale `yearly_adjustments` (default vuoto: nessuna
//!   regressione sui test esistenti). In accumulo il versamento
//!   dell'anno diventa `versamento + delta reddito − delta spesa +
//!   delta capitale` (dopo il rendimento); in fase FIRE il bisogno
//!   diventa `max(0, spese + delta spesa − pensione − reddito_t)` con
//!   `reddito_t = (versamento + spese) · fattore inflazione + delta
//!   reddito` (il reddito base in FIRE è versamento + spese: ciò che si
//!   risparmia più ciò che si spende). Gli aggiustamenti fuori
//!   orizzonte sono ignorati. La coerenza è verificata dal test
//!   `monte_carlo_con_aggiustamenti_riproduce_il_deterministico` in
//!   `fire.rs`: con volatilità zero e gli aggiustamenti del golden A, il
//!   `p50_final_nominal` coincide col capitale finale deterministico
//!   entro 1,00 € (lo scarto residuo è l'arrotondamento `f64` del Monte
//!   Carlo contro l'half-even al centesimo del deterministico, più la
//!   conversione in centesimi del capitale finale; il confronto usa il
//!   nominale, non il deflazionato: `p50_final` è in euro di oggi e non
//!   è confrontabile col finale nominale del golden A).
//! - E7 (tasse): tasse su eredità, vendite e redditi fuori v1, dichiarate
//!   in `missing` e nella regola, con `TODO(verifica-commercialista)`;
//!   nessuna aliquota usata.
//! - E8 (anno dell'evento): `t` calcolato sull'anno civile
//!   (`anno(starts_on) − anno(as_of)`), giorno e mese ignorati; un evento
//!   nello stesso anno di `as_of` è escluso (`t = 0`, mini-esempio B).

use chrono::{Datelike, NaiveDate};
use cifra_domain::{LifeEvent, LifeEventEffect, LifeEventRecurrence};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::PlanError;

/// Regola della pagina, da mostrare a margine (preparazione §2.6).
pub const LIFELINE_RULE: &str = "Proiezione deterministica anno per anno con rendimento e inflazione costanti scelti dall'utente: prima matura il rendimento sul capitale di inizio anno, poi si sommano reddito e spesa dell'anno (con gli eventi ricorrenti rivalutati) e gli eventi di capitale. Un evento ricorrente vale fino a fine orizzonte se non ha una data di fine; un evento una tantum di capitale vale solo nel suo anno ed è in euro nominali. Tasse su eredità, vendite e redditi non calcolate in questa versione.";

pub const LIFELINE_EMPTY: &str = "Nessun evento pianificato: la proiezione è la baseline.";

pub const LIFELINE_NO_TAXES: &str =
    "Tasse su eredità, vendite e redditi non calcolate in questa versione.";

pub const LIFELINE_SINGLE_RETURN: &str = "Rendimento netto atteso unico e costante per tutto l'orizzonte: nessuna volatilità e nessuna sequenza di rendimenti (quella è la simulazione Monte Carlo).";

pub const LIFELINE_NO_PENSION: &str =
    "Pensione pubblica stimata non inserita: inserirla nella simulazione FIRE per vederla qui.";

/// Parametri della proiezione. Tutti scelti dall'utente; i default sono
/// precompilati dall'API dal patrimonio netto e dai flussi degli ultimi
/// 12 mesi, mai inventati dal motore.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeLineParams {
    pub as_of: NaiveDate,
    /// Capitale iniziale (default: patrimonio netto, E1).
    pub initial_capital: Money,
    /// Reddito annuo base, anno 1, in euro di oggi.
    pub base_income: Money,
    /// Spesa annua base, anno 1, in euro di oggi.
    pub base_spending: Money,
    /// Rendimento netto atteso annuo, come frazione (0,04 = 4 %).
    pub net_return: Decimal,
    /// Inflazione annua attesa, come frazione (0,02 = 2 %).
    pub inflation: Decimal,
    /// Orizzonte del piano in anni interi (1–50).
    pub horizon_years: u32,
    /// Eventi pianificati (anche fuori orizzonte: vengono esclusi).
    pub events: Vec<LifeEvent>,
    pub base: Currency,
}

/// Una riga della proiezione: un anno, con tutti i valori intermedi.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeLineYear {
    /// Anno del piano (1 = primo anno).
    pub year: u32,
    /// Anno di calendario dell'anno del piano.
    pub calendar_year: i32,
    /// Capitale a inizio anno.
    pub start: Money,
    /// Reddito dell'anno (base rivalutata + eventi ricorrenti di reddito).
    pub income: Money,
    /// Spesa dell'anno (base rivalutata + eventi ricorrenti di spesa).
    pub spending: Money,
    /// Rendimento maturato nell'anno sul capitale di inizio anno.
    pub total_return: Money,
    /// Eventi di capitale dell'anno (nominali, non rivalutati).
    pub capital_events: Money,
    /// Capitale a fine anno (zero se azzerato).
    pub end: Money,
    /// Spesa non coperta nell'anno (zero se il capitale basta).
    pub shortfall: Money,
    /// Identificativi degli eventi attivi nell'anno (per il marcatore
    /// sulla curva della riga del tempo).
    pub event_ids: Vec<Uuid>,
}

/// Totali della proiezione.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeLineTotals {
    pub income_total: Money,
    pub spending_total: Money,
    pub return_total: Money,
    pub capital_events_total: Money,
    pub shortfall_total: Money,
    pub final_capital: Money,
    /// Capitale finale della baseline (stessi parametri, zero eventi).
    pub baseline_final: Money,
    /// Impatto degli eventi (`finale − baseline`, negativo = riducono).
    pub impact: Money,
    /// Primo anno in cui la traiettoria con eventi scende sotto la
    /// baseline; assente se mai.
    pub first_below_baseline_year: Option<u32>,
    /// Primo anno con capitale finale zero e scoperto positivo; assente
    /// se il capitale non si azzera entro l'orizzonte.
    pub depletion_year: Option<u32>,
}

/// Aggiustamento annuo rispetto alla baseline: il contratto fra PIA-8,
/// Monte Carlo FIRE e PIA-9 (§2.4 della preparazione, DOMAIN §10.4).
/// `year` è 1-based (1 = primo anno del piano).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearAdjustment {
    pub year: u32,
    pub income_delta: Money,
    pub spending_delta: Money,
    pub capital_delta: Money,
}

/// Esito della proiezione.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeLineReport {
    pub years: Vec<LifeLineYear>,
    pub totals: LifeLineTotals,
    /// Vettore degli aggiustamenti annui (uno per anno, anche a zero).
    pub adjustments: Vec<YearAdjustment>,
    /// Eventi esclusi perché fuori orizzonte o nel passato (E8).
    pub excluded: Vec<LifeEvent>,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
    /// Vero quando non c'è nessun evento pianificato.
    pub empty: bool,
}

fn money_from(value: Decimal, base: Currency) -> Result<Money, PlanError> {
    Ok(Money::from_major(value, base, RoundingPolicy::HalfEven)?)
}

/// Valida un singolo evento (E4): importo zero rifiutato, `ends_on`
/// solo per i ricorrenti e mai prima di `starts_on`, nome non vuoto.
/// La verifica di `goal_id` (esistenza dell'obiettivo) spetta all'API,
/// che conosce l'archivio.
pub fn validate_life_event(event: &LifeEvent, base: Currency) -> Result<(), PlanError> {
    if event.name.trim().is_empty() {
        return Err(PlanError::Invalid(
            "il nome dell'evento non può essere vuoto".into(),
        ));
    }
    if event.amount.minor() == 0 {
        return Err(PlanError::Invalid(
            "l'importo dell'evento non può essere zero".into(),
        ));
    }
    if event.amount.currency() != base {
        return Err(PlanError::Invalid(
            "la valuta dell'evento deve essere quella di base".into(),
        ));
    }
    if let Some(ends_on) = event.ends_on {
        if event.recurrence != LifeEventRecurrence::Recurring {
            return Err(PlanError::Invalid(
                "la data di fine vale solo per gli eventi ricorrenti".into(),
            ));
        }
        if ends_on < event.starts_on {
            return Err(PlanError::Invalid(
                "la data di fine dell'evento non può precedere la data di inizio".into(),
            ));
        }
    }
    Ok(())
}

fn validate(params: &LifeLineParams) -> Result<(), PlanError> {
    if params.horizon_years == 0 || params.horizon_years > 50 {
        return Err(PlanError::Invalid(
            "l'orizzonte deve essere compreso fra 1 e 50 anni".into(),
        ));
    }
    if params.initial_capital.minor() < 0
        || params.base_income.minor() < 0
        || params.base_spending.minor() < 0
    {
        return Err(PlanError::Invalid(
            "capitale iniziale, reddito e spesa non possono essere negativi".into(),
        ));
    }
    if params.net_return <= Decimal::from(-1) || params.net_return > Decimal::ONE {
        return Err(PlanError::Invalid(
            "il rendimento netto atteso deve essere compreso fra −100 % (escluso) e 100 %".into(),
        ));
    }
    if params.inflation <= Decimal::from(-1) || params.inflation > Decimal::ONE {
        return Err(PlanError::Invalid(
            "l'inflazione attesa deve essere compresa fra −100 % (escluso) e 100 %".into(),
        ));
    }
    for event in &params.events {
        validate_life_event(event, params.base)?;
    }
    Ok(())
}

/// Anno di fine di un evento ricorrente rispetto a `as_of`; assente se
/// senza fine (vale fino a fine orizzonte).
fn event_end_year(event: &LifeEvent, as_of: NaiveDate) -> Option<i64> {
    event
        .ends_on
        .map(|ends_on| i64::from(ends_on.year()) - i64::from(as_of.year()))
}

/// Aggiustamenti annui a zero, uno per anno di orizzonte (nessuno shock).
pub(crate) fn zero_adjustments(params: &LifeLineParams) -> Vec<YearAdjustment> {
    let zero = Money::zero(params.base);
    (1..=params.horizon_years)
        .map(|year| YearAdjustment {
            year,
            income_delta: zero,
            spending_delta: zero,
            capital_delta: zero,
        })
        .collect()
}

/// Proiezione di un anno con un insieme di eventi già filtrato (quelli
/// inclusi nell'orizzonte). `yearly_return` e `yearly_inflation` sono i
/// tassi per anno (uno per anno di orizzonte, costanti per la linea della
/// vita, scostati dagli shock parametrici per gli scenari PIA-9);
/// `extra` sono aggiustamenti annui già nominali (shock di flusso e di
/// capitale di PIA-9), sommati a reddito, spesa e capitale dell'anno.
/// Restituisce anni e totali parziali.
pub(crate) fn run_years(
    params: &LifeLineParams,
    included: &[&LifeEvent],
    yearly_return: &[Decimal],
    yearly_inflation: &[Decimal],
    extra: &[YearAdjustment],
) -> Result<(Vec<LifeLineYear>, LifeLineTotals), PlanError> {
    let base = params.base;
    let zero = Money::zero(base);
    // Fattore di inflazione cumulato, aggiornato anno per anno con
    // l'inflazione dell'anno (i Decimal non sono arrotondati: si
    // arrotonda solo l'importo prodotto, half-even al centesimo).
    let mut inflation_factor = Decimal::ONE;
    let mut capital = params.initial_capital;
    let mut years: Vec<LifeLineYear> = Vec::with_capacity(params.horizon_years as usize);
    let mut income_total = zero;
    let mut spending_total = zero;
    let mut return_total = zero;
    let mut capital_events_total = zero;
    let mut shortfall_total = zero;
    let mut depletion_year: Option<u32> = None;

    for year in 1..=params.horizon_years {
        let index = (year - 1) as usize;
        let start = capital;
        let income_base = money_from(params.base_income.to_decimal() * inflation_factor, base)?;
        let spending_base = money_from(params.base_spending.to_decimal() * inflation_factor, base)?;
        let mut income = income_base;
        let mut spending = spending_base;
        let mut capital_events = zero;
        let mut event_ids: Vec<Uuid> = Vec::new();
        for event in included {
            let t0 = event.year_index(params.as_of);
            let active = match event.recurrence {
                LifeEventRecurrence::Once => i64::from(year) == t0,
                LifeEventRecurrence::Recurring => {
                    i64::from(year) >= t0
                        && event_end_year(event, params.as_of)
                            .is_none_or(|end| i64::from(year) <= end)
                }
            };
            if !active {
                continue;
            }
            event_ids.push(event.id);
            match event.effect {
                LifeEventEffect::Income => {
                    // Ogni delta ricorrente è rivalutato e arrotondato
                    // singolarmente (E4); gli una tantum di reddito sono
                    // nominali.
                    let delta = match event.recurrence {
                        LifeEventRecurrence::Recurring => {
                            money_from(event.amount.to_decimal() * inflation_factor, base)?
                        }
                        LifeEventRecurrence::Once => event.amount,
                    };
                    income = income.checked_add(delta)?;
                }
                LifeEventEffect::Spending => {
                    let delta = match event.recurrence {
                        LifeEventRecurrence::Recurring => {
                            money_from(event.amount.to_decimal() * inflation_factor, base)?
                        }
                        LifeEventRecurrence::Once => event.amount,
                    };
                    spending = spending.checked_add(delta)?;
                }
                LifeEventEffect::Capital => {
                    // Gli eventi di capitale sono nominali, non rivalutati.
                    capital_events = capital_events.checked_add(event.amount)?;
                }
            }
        }
        // Aggiustamenti annui già nominali (shock di PIA-9): sommati a
        // reddito, spesa e capitale dell'anno, prima del rendimento (che
        // matura solo sul capitale di inizio anno e non ne dipende).
        let adjustment = &extra[index];
        income = income.checked_add(adjustment.income_delta)?;
        spending = spending.checked_add(adjustment.spending_delta)?;
        capital_events = capital_events.checked_add(adjustment.capital_delta)?;
        let total_return = money_from(start.to_decimal() * yearly_return[index], base)?;
        let mut end = start
            .checked_add(total_return)?
            .checked_add(income)?
            .checked_sub(spending)?
            .checked_add(capital_events)?;
        let mut shortfall = zero;
        if end.minor() < 0 {
            shortfall = end.checked_neg()?;
            end = zero;
        }
        if end.minor() == 0 && shortfall.minor() > 0 && depletion_year.is_none() {
            depletion_year = Some(year);
        }
        income_total = income_total.checked_add(income)?;
        spending_total = spending_total.checked_add(spending)?;
        return_total = return_total.checked_add(total_return)?;
        capital_events_total = capital_events_total.checked_add(capital_events)?;
        shortfall_total = shortfall_total.checked_add(shortfall)?;
        years.push(LifeLineYear {
            year,
            calendar_year: params.as_of.year() + i64::from(year) as i32,
            start,
            income,
            spending,
            total_return,
            capital_events,
            end,
            shortfall,
            event_ids,
        });
        capital = end;
        inflation_factor *= Decimal::ONE + yearly_inflation[index];
    }
    let final_capital = years.last().map_or(zero, |year| year.end);
    Ok((
        years,
        LifeLineTotals {
            income_total,
            spending_total,
            return_total,
            capital_events_total,
            shortfall_total,
            final_capital,
            // Baseline e impatto sono compilati da `project_lifeline`.
            baseline_final: zero,
            impact: zero,
            first_below_baseline_year: None,
            depletion_year,
        },
    ))
}

/// Proiezione deterministica anno per anno con eventi (preparazione §2.2).
///
/// Ordine fissato delle operazioni per ogni anno: rendimento sul capitale
/// di inizio anno, reddito e spesa dell'anno (base rivalutata più eventi
/// ricorrenti rivalutati singolarmente), eventi di capitale nominali,
/// capitale fine anno con pavimento a zero e scoperto mostrato. La
/// baseline è la stessa proiezione con zero eventi.
pub fn project_lifeline(params: &LifeLineParams) -> Result<LifeLineReport, PlanError> {
    validate(params)?;
    let base = params.base;
    let zero = Money::zero(base);
    let mut missing: Vec<String> = Vec::new();
    // E7 ed E8 valgono sempre: la pagina non deve lasciare intendere che
    // tasse o rendimenti differenziati siano qui.
    missing.push(LIFELINE_NO_TAXES.to_string());
    missing.push(LIFELINE_SINGLE_RETURN.to_string());
    let empty = params.events.is_empty();
    if empty {
        missing.push(LIFELINE_EMPTY.to_string());
    }
    // Gli eventi fuori orizzonte o nel passato sono esclusi (E8) e
    // dichiarati, non applicati di nascosto.
    let mut excluded: Vec<LifeEvent> = Vec::new();
    let mut included: Vec<&LifeEvent> = Vec::with_capacity(params.events.len());
    for event in &params.events {
        let index = event.year_index(params.as_of);
        if index < 1 || index > i64::from(params.horizon_years) {
            excluded.push(event.clone());
        } else {
            included.push(event);
        }
    }
    if !excluded.is_empty() {
        missing.push(format!(
            "{} eventi esclusi perché fuori orizzonte o nel passato: la proiezione non li applica.",
            excluded.len()
        ));
    }
    let (years, mut totals) = run_years(
        params,
        &included,
        &vec![params.net_return; params.horizon_years as usize],
        &vec![params.inflation; params.horizon_years as usize],
        &zero_adjustments(params),
    )?;
    let (baseline_years, baseline_totals) = run_years(
        params,
        &[],
        &vec![params.net_return; params.horizon_years as usize],
        &vec![params.inflation; params.horizon_years as usize],
        &zero_adjustments(params),
    )?;
    totals.baseline_final = baseline_totals.final_capital;
    totals.impact = totals
        .final_capital
        .checked_sub(baseline_totals.final_capital)?;
    totals.first_below_baseline_year = years
        .iter()
        .zip(baseline_years.iter())
        .find(|(year, baseline)| year.end.minor() < baseline.end.minor())
        .map(|(year, _)| year.year);
    // Delta rispetto alla baseline, anno per anno (§2.4): il contratto
    // fra PIA-8, Monte Carlo FIRE e PIA-9.
    let adjustments: Vec<YearAdjustment> = years
        .iter()
        .zip(baseline_years.iter())
        .map(|(year, baseline)| YearAdjustment {
            year: year.year,
            income_delta: year.income.checked_sub(baseline.income).unwrap_or(zero),
            spending_delta: year.spending.checked_sub(baseline.spending).unwrap_or(zero),
            capital_delta: year.capital_events,
        })
        .collect();
    Ok(LifeLineReport {
        years,
        totals,
        adjustments,
        excluded,
        rule: LIFELINE_RULE,
        missing,
        empty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_domain::{LifeEventKind, LifeEventRecurrence};
    use cifra_money::Currency;
    use proptest::prelude::*;

    fn eur(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn event(
        name: &str,
        kind: LifeEventKind,
        effect: LifeEventEffect,
        recurrence: LifeEventRecurrence,
        amount_minor: i64,
        starts_on: NaiveDate,
    ) -> LifeEvent {
        LifeEvent::new(name, kind, effect, recurrence, eur(amount_minor), starts_on)
    }

    fn golden_a_params() -> LifeLineParams {
        LifeLineParams {
            as_of: date(2026, 11, 30),
            initial_capital: eur(20_000_000),
            base_income: eur(4_800_000),
            base_spending: eur(3_600_000),
            net_return: Decimal::new(4, 2),
            inflation: Decimal::new(2, 2),
            horizon_years: 15,
            events: vec![
                event(
                    "Pensionamento",
                    LifeEventKind::Retirement,
                    LifeEventEffect::Income,
                    LifeEventRecurrence::Recurring,
                    -3_000_000,
                    date(2037, 1, 1),
                ),
                event(
                    "Acquisto casa",
                    LifeEventKind::HomePurchase,
                    LifeEventEffect::Capital,
                    LifeEventRecurrence::Once,
                    -6_000_000,
                    date(2029, 1, 1),
                ),
                event(
                    "Nascita figlio",
                    LifeEventKind::Child,
                    LifeEventEffect::Spending,
                    LifeEventRecurrence::Recurring,
                    600_000,
                    date(2028, 1, 1),
                ),
                event(
                    "Eredità",
                    LifeEventKind::Inheritance,
                    LifeEventEffect::Capital,
                    LifeEventRecurrence::Once,
                    4_000_000,
                    date(2034, 1, 1),
                ),
            ],
            base: Currency::EUR,
        }
    }

    #[test]
    fn golden_a_anni_e_totali() {
        let report = project_lifeline(&golden_a_params()).unwrap();
        assert!(!report.empty);
        assert!(report.excluded.is_empty());
        let year = |n: usize| &report.years[n - 1];
        assert_eq!(year(1).end.minor(), 22_000_000);
        assert_eq!(year(2).spending.minor(), 4_284_000);
        assert_eq!(year(2).end.minor(), 23_492_000);
        assert_eq!(year(3).end.minor(), 19_055_920);
        assert_eq!(year(8).end.minor(), 30_768_312);
        assert_eq!(year(11).income.minor(), 2_194_190);
        assert_eq!(year(11).end.minor(), 33_190_676);
        assert_eq!(year(15).end.minor(), 25_783_948);
        assert_eq!(report.totals.income_total.minor(), 63_977_314);
        assert_eq!(report.totals.spending_total.minor(), 72_032_352);
        assert_eq!(report.totals.return_total.minor(), 15_838_986);
        assert_eq!(report.totals.capital_events_total.minor(), -2_000_000);
        assert_eq!(report.totals.shortfall_total.minor(), 0);
        assert_eq!(report.totals.baseline_final.minor(), 63_323_379);
        assert_eq!(report.totals.impact.minor(), -37_539_431);
        assert_eq!(report.totals.first_below_baseline_year, Some(2));
        assert_eq!(report.totals.depletion_year, None);
        // Identità di chiusura: finale = iniziale + rendimenti + redditi
        // − spese + capitale da eventi + scoperti. Lo scoperto si SOMMA:
        // è la parte di spesa non coperta dal capitale, cioè quanto il
        // risultato grezzo è sceso sotto zero (`fine = grezzo + scoperto`
        // quando il grezzo è negativo, altrimenti lo scoperto è zero).
        // La preparazione §2.2 scrive l'identità con il segno opposto:
        // è un errore della preparazione, smentito dal mini-esempio D
        // (anno 1: 200.000 + 8.000 + 48.000 − 36.000 − 250.000 = −30.000,
        // fine 0 con scoperto 30.000, non −60.000).
        let closing =
            20_000_000 + report.totals.return_total.minor() + report.totals.income_total.minor()
                - report.totals.spending_total.minor()
                + report.totals.capital_events_total.minor()
                + report.totals.shortfall_total.minor();
        assert_eq!(closing, report.totals.final_capital.minor());
        // Ogni anno: fine = inizio + rendimento + reddito − spesa +
        // capitale + scoperto.
        for row in &report.years {
            assert_eq!(
                row.start.minor() + row.total_return.minor() + row.income.minor()
                    - row.spending.minor()
                    + row.capital_events.minor()
                    + row.shortfall.minor(),
                row.end.minor()
            );
        }
    }

    #[test]
    fn golden_a_aggiustamenti_annui() {
        let report = project_lifeline(&golden_a_params()).unwrap();
        let adj = |n: usize| &report.adjustments[n - 1];
        assert_eq!(report.adjustments.len(), 15);
        assert_eq!(adj(2).spending_delta.minor(), 612_000);
        assert_eq!(adj(3).spending_delta.minor(), 624_240);
        assert_eq!(adj(3).capital_delta.minor(), -6_000_000);
        assert_eq!(adj(8).spending_delta.minor(), 689_211);
        assert_eq!(adj(8).capital_delta.minor(), 4_000_000);
        assert_eq!(adj(11).income_delta.minor(), -3_656_983);
        assert_eq!(adj(11).spending_delta.minor(), 731_397);
        assert_eq!(adj(15).income_delta.minor(), -3_958_436);
        assert_eq!(adj(15).spending_delta.minor(), 791_687);
        assert_eq!(adj(1).income_delta.minor(), 0);
        assert_eq!(adj(1).spending_delta.minor(), 0);
        assert_eq!(adj(1).capital_delta.minor(), 0);
    }

    #[test]
    fn mini_b_eventi_esclusi_non_cambiano_la_proiezione() {
        // La preparazione §3.2 scrive "proiezione identica alla baseline",
        // ma con "stessi parametri del golden A + due eventi in più" la
        // proiezione identica è quella del golden A: gli esclusi non
        // cambiano nulla. Verifico entrambe le letture.
        let mut params = golden_a_params();
        params.events.push(event(
            "Fuori orizzonte",
            LifeEventKind::Other,
            LifeEventEffect::Capital,
            LifeEventRecurrence::Once,
            -1_000_000,
            date(2046, 1, 1),
        ));
        params.events.push(event(
            "Passato",
            LifeEventKind::Other,
            LifeEventEffect::Capital,
            LifeEventRecurrence::Once,
            500_000,
            date(2026, 1, 1),
        ));
        let report = project_lifeline(&params).unwrap();
        assert_eq!(report.excluded.len(), 2);
        assert_eq!(report.totals.final_capital.minor(), 25_783_948);
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("2 eventi esclusi")));

        let mut only_excluded = golden_a_params();
        only_excluded.events = vec![
            event(
                "Fuori orizzonte",
                LifeEventKind::Other,
                LifeEventEffect::Capital,
                LifeEventRecurrence::Once,
                -1_000_000,
                date(2046, 1, 1),
            ),
            event(
                "Passato",
                LifeEventKind::Other,
                LifeEventEffect::Capital,
                LifeEventRecurrence::Once,
                500_000,
                date(2026, 1, 1),
            ),
        ];
        let baseline = project_lifeline(&only_excluded).unwrap();
        assert_eq!(baseline.excluded.len(), 2);
        assert_eq!(baseline.totals.final_capital.minor(), 63_323_379);
        assert_eq!(
            baseline.totals.final_capital,
            baseline.totals.baseline_final
        );
    }

    #[test]
    fn mini_c_una_tantum_contro_ricorrente() {
        let base_params = LifeLineParams {
            as_of: date(2026, 11, 30),
            initial_capital: eur(10_000_000),
            base_income: eur(3_600_000),
            base_spending: eur(3_000_000),
            net_return: Decimal::new(4, 2),
            inflation: Decimal::ZERO,
            horizon_years: 5,
            events: vec![],
            base: Currency::EUR,
        };
        let mut once = base_params.clone();
        once.events.push(event(
            "Spesa una tantum",
            LifeEventKind::OneOffExpense,
            LifeEventEffect::Capital,
            LifeEventRecurrence::Once,
            -1_200_000,
            date(2029, 1, 1),
        ));
        let once = project_lifeline(&once).unwrap();
        assert_eq!(once.years[2].end.minor(), 11_921_600);
        assert_eq!(once.totals.final_capital.minor(), 14_118_403);

        let mut recurring = base_params;
        recurring.events.push(event(
            "Spesa ricorrente",
            LifeEventKind::OneOffExpense,
            LifeEventEffect::Spending,
            LifeEventRecurrence::Recurring,
            1_200_000,
            date(2029, 1, 1),
        ));
        // La ricorrenza finisce a t=5: fine orizzonte.
        recurring.events[0].ends_on = Some(date(2031, 1, 1));
        let recurring = project_lifeline(&recurring).unwrap();
        assert_eq!(recurring.years[2].end.minor(), 11_921_600);
        assert_eq!(recurring.totals.final_capital.minor(), 11_670_403);
        assert_eq!(
            recurring.totals.final_capital.minor() - once.totals.final_capital.minor(),
            -2_448_000
        );
    }

    #[test]
    fn mini_d_evento_che_azzera_il_capitale() {
        let mut params = golden_a_params();
        params.horizon_years = 5;
        params.events = vec![event(
            "Acquisto",
            LifeEventKind::HomePurchase,
            LifeEventEffect::Capital,
            LifeEventRecurrence::Once,
            -25_000_000,
            date(2027, 1, 1),
        )];
        let report = project_lifeline(&params).unwrap();
        assert_eq!(report.years[0].end.minor(), 0);
        assert_eq!(report.years[0].shortfall.minor(), 3_000_000);
        assert_eq!(report.years[1].end.minor(), 1_224_000);
        assert_eq!(report.years[4].end.minor(), 5_350_495);
        assert_eq!(report.totals.depletion_year, Some(1));
        assert_eq!(report.totals.shortfall_total.minor(), 3_000_000);
    }

    #[test]
    fn archivio_vuoto_e_capitale_zero() {
        let mut params = golden_a_params();
        params.events = vec![];
        let report = project_lifeline(&params).unwrap();
        assert!(report.empty);
        assert_eq!(report.totals.final_capital, report.totals.baseline_final);
        assert_eq!(report.totals.impact.minor(), 0);
        assert_eq!(report.totals.first_below_baseline_year, None);

        let mut broke = golden_a_params();
        broke.initial_capital = eur(0);
        broke.base_income = eur(0);
        broke.base_spending = eur(3_600_000);
        broke.events = vec![];
        let broke = project_lifeline(&broke).unwrap();
        assert_eq!(broke.totals.depletion_year, Some(1));
        assert!(broke.totals.shortfall_total.minor() > 0);
    }

    #[test]
    fn eventi_non_validi_sono_rifiutati() {
        let mut params = golden_a_params();
        params.events.push(event(
            "Zero",
            LifeEventKind::Other,
            LifeEventEffect::Capital,
            LifeEventRecurrence::Once,
            0,
            date(2029, 1, 1),
        ));
        assert!(project_lifeline(&params).is_err());

        let mut params = golden_a_params();
        params.events.push(event(
            "Fine prima dell'inizio",
            LifeEventKind::Child,
            LifeEventEffect::Spending,
            LifeEventRecurrence::Recurring,
            600_000,
            date(2029, 1, 1),
        ));
        params.events.last_mut().unwrap().ends_on = Some(date(2028, 1, 1));
        assert!(project_lifeline(&params).is_err());

        let mut params = golden_a_params();
        params.events.push(event(
            "Fine su una tantum",
            LifeEventKind::OneOffExpense,
            LifeEventEffect::Capital,
            LifeEventRecurrence::Once,
            -1_000_000,
            date(2029, 1, 1),
        ));
        params.events.last_mut().unwrap().ends_on = Some(date(2030, 1, 1));
        assert!(project_lifeline(&params).is_err());

        let mut params = golden_a_params();
        params.horizon_years = 0;
        assert!(project_lifeline(&params).is_err());
        let mut params = golden_a_params();
        params.horizon_years = 51;
        assert!(project_lifeline(&params).is_err());
        let mut params = golden_a_params();
        params.net_return = Decimal::new(101, 2);
        assert!(project_lifeline(&params).is_err());
    }

    #[test]
    fn evento_ricorrente_con_fine_si_ferma() {
        let mut params = golden_a_params();
        params.events = vec![event(
            "Spesa per tre anni",
            LifeEventKind::Child,
            LifeEventEffect::Spending,
            LifeEventRecurrence::Recurring,
            600_000,
            date(2028, 1, 1),
        )];
        params.events[0].ends_on = Some(date(2030, 1, 1));
        let report = project_lifeline(&params).unwrap();
        // Anni 2, 3 e 4 hanno il delta di spesa; dall'anno 5 è assente.
        assert_eq!(report.adjustments[1].spending_delta.minor(), 612_000);
        assert_eq!(report.adjustments[2].spending_delta.minor(), 624_240);
        assert_eq!(report.adjustments[3].spending_delta.minor(), 636_725);
        assert_eq!(report.adjustments[4].spending_delta.minor(), 0);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn invarianti_su_parametri_casuali(
            capital in 0_i64..20_000_000,
            income in 0_i64..10_000_000,
            spending in 0_i64..10_000_000,
            horizon in 1_u32..=20,
        ) {
            let params = LifeLineParams {
                as_of: date(2026, 11, 30),
                initial_capital: eur(capital),
                base_income: eur(income),
                base_spending: eur(spending),
                net_return: Decimal::new(4, 2),
                inflation: Decimal::new(2, 2),
                horizon_years: horizon,
                events: vec![],
                base: Currency::EUR,
            };
            let report = project_lifeline(&params).unwrap();
            prop_assert_eq!(report.years.len() as u32, horizon);
            prop_assert_eq!(report.totals.final_capital, report.totals.baseline_final);
            prop_assert_eq!(report.totals.impact.minor(), 0);
            for row in &report.years {
                prop_assert_eq!(
                    row.start.minor()
                        + row.total_return.minor()
                        + row.income.minor()
                        - row.spending.minor()
                        + row.capital_events.minor()
                        + row.shortfall.minor(),
                    row.end.minor()
                );
                prop_assert!(row.end.minor() >= 0);
                prop_assert!(row.shortfall.minor() >= 0);
                if row.end.minor() == 0 {
                    prop_assert!(row.shortfall.minor() >= 0);
                }
            }
            // Senza eventi la proiezione coincide con la baseline.
            let closing = capital
                + report.totals.return_total.minor()
                + report.totals.income_total.minor()
                - report.totals.spending_total.minor()
                + report.totals.capital_events_total.minor()
                + report.totals.shortfall_total.minor();
            prop_assert_eq!(closing, report.totals.final_capital.minor());
        }
    }
}
