//! Scenari «e se…» (PIA-9): confronto deterministico fra il piano
//! (linea della vita con eventi, PIA-8) e lo stesso piano con shock
//! applicati (perdita di reddito, crollo di mercato, inflazione alta,
//! rendimento ridotto, spesa in più, imprevisto una tantum).
//!
//! Il motore è **deterministico** e riusa il ciclo anno per anno della
//! linea della vita (`lifeline::run_years`, con tassi per anno e
//! aggiustamenti extra): prima matura il rendimento sul capitale di
//! inizio anno, poi si sommano reddito e spesa dell'anno (con eventi e
//! shock ricorrenti rivalutati) e gli eventi di capitale. È distinto dal
//! Monte Carlo FIRE (`fire.rs`, PIA-3), che modella la variabilità dei
//! rendimenti: qui gli shock sono scostamenti di livello scelti
//! dall'utente, non estrazioni casuali. Il confronto Monte Carlo
//! «con/senza scenario» riusa `monte_carlo_fire` senza modificarlo, con
//! due corse appaiate sullo stesso seme (§2.5 della preparazione,
//! `DOMAIN.md` §10.5).
//!
//! Tutti gli importi sono `Money` (unità minori, arrotondamento half-even
//! una sola volta sul risultato, mai sui passaggi intermedi); tassi e
//! percentuali sono `Decimal`, mai `f64` (AGENTS.md §2.5).
//!
//! Decisioni sulle ambiguità E1–E8 (preparazione §7), prese al checkout:
//! - E1 (modello a due strati): gli shock di flusso/capitale si compilano
//!   in `YearAdjustment` calcolati **sulla traiettoria del piano** (con
//!   gli scostamenti parametrici già applicati, senza shock); gli
//!   scostamenti parametrici (inflazione, rendimento) sono override dei
//!   parametri del piano, anno per anno. Il ciclo anno per anno è lo
//!   stesso della linea della vita: `lifeline::run_years` è generalizzato
//!   a tassi per anno e aggiustamenti extra, invece di duplicarlo qui.
//! - E2 (crollo): percentuale sul capitale di **inizio anno del piano**
//!   nell'anno del crollo (piano con scostamenti parametrici, senza
//!   shock), applicata dopo il rendimento come evento di capitale; il
//!   recupero è un evento di capitale pari a una percentuale **del
//!   crollo**, non del capitale (golden B: il recupero vale +47.039,50 €
//!   sul finale, di cui 12.668,20 € di rendimento maturato dopo).
//! - E3 (combinazione): additiva e indipendente dall'ordine: ogni shock
//!   è calcolato sul piano, non sugli altri shock. Il prezzo è che
//!   l'interazione fra shock (rendimento perso sul capitale ridotto
//!   dagli altri) non è attribuita a nessuno shock: la decomposizione
//!   la mostra come riga «interazione» (combinato − somma dei singoli).
//! - E4 (euro di oggi o nominali): flussi ricorrenti in euro di oggi
//!   (rivalutati con l'inflazione **di scenario**, come gli eventi
//!   ricorrenti PIA-8 E4), una tantum di capitale nominali, crollo in
//!   percentuale. Un importo mensile va inserito come annuo × 12.
//! - E5 (confronto fra scenari): lo scenario salva solo gli shock; la
//!   base è sempre la linea della vita corrente al momento del
//!   confronto. Due scenari sono confrontabili per costruzione (stessi
//!   assi, stesse date). Il rovescio — il risultato cambia se cambia la
//!   base — è dichiarato a margine dall'API, non nascosto.
//! - E6 (Monte Carlo): riuso senza modifiche a `fire.rs` (due corse
//!   appaiate, stesso seme risolto una sola volta); lo scostamento
//!   parametrico parziale non si applica al Monte Carlo in v1
//!   (dichiarato in `missing`); la volatilità non cambia fra le due
//!   corse; lo scostamento di rendimento si mappa su entrambi i
//!   rendimenti attesi (azioni e obbligazioni). Gli aggiustamenti sono
//!   sempre calcolati rispetto alla baseline **alla stessa inflazione
//!   della corsa** (altrimenti il ponte deterministico/stocastico si
//!   rompe).
//! - E7 (tasse): tasse su eredità, vendite e redditi fuori v1,
//!   dichiarate in `missing` e nella regola, con
//!   `TODO(verifica-commercialista)`; nessuna aliquota usata.
//! - E8 (modelli predefiniti): costanti del motore che compilano il
//!   form (`preset_scenarios`); il salvataggio crea uno scenario
//!   normale e modificabile, nessun flag «di sistema» in tabella.

use cifra_domain::{Scenario, Shock, ShockKind};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::lifeline::{run_years, zero_adjustments, LifeLineParams, LifeLineYear, YearAdjustment};
use crate::{project_lifeline, PlanError};

/// Regola della pagina, da mostrare a margine (preparazione §2.6).
pub const SCENARIO_RULE: &str = "Confronto deterministico anno per anno fra il piano (linea della vita con eventi) e lo scenario (piano + shock): prima matura il rendimento sul capitale di inizio anno, poi si sommano reddito e spesa dell'anno (con gli eventi e gli shock ricorrenti rivalutati) e gli eventi di capitale. Un crollo è una percentuale del capitale di inizio anno del piano nell'anno del crollo; il recupero è una percentuale del crollo, non del capitale. Shock diversi si sommano: ognuno è calcolato sul piano, non sugli altri shock. Il confronto Monte Carlo usa lo stesso seme per le due corse: il delta è fra due simulazioni con gli stessi sorteggi. Tasse su eredità, vendite e redditi non calcolate in questa versione.";

pub const SCENARIO_EMPTY: &str = "Nessuno shock nello scenario: la proiezione è il piano.";

pub const SCENARIO_NO_TAXES: &str =
    "Tasse su eredità, vendite e redditi non calcolate in questa versione.";

pub const SCENARIO_SINGLE_RETURN: &str = "Rendimento netto atteso unico per tutto l'orizzonte, salvo lo scostamento parametrico dello scenario: nessuna volatilità e nessuna sequenza di rendimenti (quella è la simulazione Monte Carlo).";

pub const SCENARIO_NO_MORTGAGE_RATE: &str =
    "Shock sul tasso di un mutuo non modellato in questa versione: per il tasso di un debito usare il simulatore mutui (PIA-7).";

pub const SCENARIO_PARTIAL_PARAMETRIC_NOT_IN_MC: &str = "Scostamento parametrico che non copre tutto l'orizzonte: il confronto Monte Carlo usa inflazione e rendimenti base, con i soli aggiustamenti di flusso e di capitale; lo scostamento parziale è applicato solo al deterministico.";

/// Parametri del confronto: il piano (linea della vita) e lo scenario.
#[derive(Debug, Clone, PartialEq)]
pub struct ScenarioParams {
    pub base: LifeLineParams,
    pub scenario: Scenario,
}

/// Una riga del confronto: un anno dello scenario con il capitale fine
/// anno del piano ai parametri base (colonna di confronto) e gli shock
/// attivi nell'anno (marcatori sulla curva).
#[derive(Debug, Clone, PartialEq)]
pub struct ScenarioYear {
    pub year: u32,
    pub calendar_year: i32,
    pub start: Money,
    pub income: Money,
    pub spending: Money,
    pub total_return: Money,
    pub capital_events: Money,
    pub end: Money,
    pub shortfall: Money,
    /// Capitale fine anno del piano (stessi parametri, zero shock).
    pub plan_end: Money,
    /// Identificativi degli shock attivi nell'anno.
    pub active_shocks: Vec<Uuid>,
}

/// Totali del confronto.
#[derive(Debug, Clone, PartialEq)]
pub struct ScenarioTotals {
    pub income_total: Money,
    pub spending_total: Money,
    pub return_total: Money,
    /// Eventi di capitale del piano più shock di capitale.
    pub capital_total: Money,
    pub shortfall_total: Money,
    pub final_capital: Money,
    /// Finale in euro di oggi (deflazionato con l'inflazione di
    /// scenario cumulata): il nominale da solo inganna quando c'è uno
    /// scostamento di inflazione (golden D).
    pub final_real: Money,
    /// Finale del piano ai parametri base (termine di confronto).
    pub plan_final: Money,
    pub plan_final_real: Money,
    /// Impatto (`finale − plan_final`, negativo = lo scenario riduce).
    pub impact: Money,
    /// Finale del piano con gli scostamenti parametrici dello scenario,
    /// senza shock (riferimento della decomposizione).
    pub plan_final_at_scenario_rates: Money,
    /// Impatto rispetto al piano con gli scostamenti parametrici.
    pub impact_at_scenario_rates: Money,
    /// Primo anno in cui lo scenario scende sotto il piano; assente se mai.
    pub first_below_plan_year: Option<u32>,
    /// Primo anno con capitale finale zero e scoperto positivo.
    pub depletion_year: Option<u32>,
}

/// Impatto di un singolo shock, da solo, rispetto al piano con gli
/// scostamenti parametrici (decomposizione, §2.3).
#[derive(Debug, Clone, PartialEq)]
pub struct ShockDecomposition {
    pub shock_id: Uuid,
    pub label: String,
    pub impact: Money,
}

/// Esito del confronto.
#[derive(Debug, Clone, PartialEq)]
pub struct ScenarioReport {
    pub years: Vec<ScenarioYear>,
    pub totals: ScenarioTotals,
    /// Delta dello scenario rispetto alla baseline **alla stessa
    /// inflazione di scenario** (termine «con scenario» del confronto
    /// Monte Carlo).
    pub adjustments: Vec<YearAdjustment>,
    /// Delta dei soli eventi rispetto alla baseline ai parametri base
    /// (termine «senza scenario» del confronto Monte Carlo).
    pub plan_adjustments: Vec<YearAdjustment>,
    /// Impatto di ogni shock da solo (decomposizione, §2.3).
    pub decomposition: Vec<ShockDecomposition>,
    /// Interazione: impatto combinato (rispetto al piano con gli
    /// scostamenti parametrici) meno la somma degli impatti singoli.
    pub interaction: Money,
    /// Shock esclusi perché fuori orizzonte (E8).
    pub excluded: Vec<Shock>,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
    /// Vero quando lo scenario non ha shock.
    pub empty: bool,
}

fn money_from(value: Decimal, base: Currency) -> Result<Money, PlanError> {
    Ok(Money::from_major(value, base, RoundingPolicy::HalfEven)?)
}

/// Tre modelli predefiniti (E8): costanti del motore che compilano il
/// form; il salvataggio crea uno scenario normale e modificabile.
/// «Perdita del lavoro»: −12.000,00 €/anno da t=1 per 3 anni (grandezza
/// da verificare live rispetto al reddito base del demo). «Crollo dei
/// mercati»: −30 % a t=5 con recupero +40 % a t=7 (golden B).
/// «Inflazione alta»: +3 punti percentuali da t=1, tutto l'orizzonte.
pub fn preset_scenarios(base: Currency) -> Vec<Scenario> {
    let mut job_loss = Scenario::new("Perdita del lavoro");
    let mut income_loss = Shock::new(ShockKind::IncomeLoss, 1);
    income_loss.amount = Some(Money::from_minor(1_200_000, base));
    income_loss.duration_years = Some(3);
    job_loss.shocks.push(income_loss);

    let mut market_crash = Scenario::new("Crollo dei mercati");
    let mut crash = Shock::new(ShockKind::MarketCrash, 5);
    crash.pct = Some(Decimal::new(30, 2));
    crash.recovery_pct = Some(Decimal::new(40, 2));
    crash.recovery_year = Some(7);
    market_crash.shocks.push(crash);

    let mut high_inflation = Scenario::new("Inflazione alta");
    let mut inflation = Shock::new(ShockKind::InflationRise, 1);
    inflation.pct = Some(Decimal::new(3, 2));
    high_inflation.shocks.push(inflation);

    vec![job_loss, market_crash, high_inflation]
}

/// Valida un singolo shock (E2, E4): ogni tipo usa solo i suoi campi,
/// con i suoi vincoli. Il controllo di esistenza nel piano (orizzonte)
/// non è qui: uno shock fuori orizzonte è escluso, non rifiutato.
pub fn validate_shock(shock: &Shock, base: Currency) -> Result<(), PlanError> {
    if shock.start_year < 1 {
        return Err(PlanError::Invalid(
            "l'anno di inizio dello shock deve essere almeno 1".into(),
        ));
    }
    let no_amount = |shock: &Shock| -> Result<(), PlanError> {
        if shock.amount.is_some() {
            return Err(PlanError::Invalid(
                "questo tipo di shock non ha un importo".into(),
            ));
        }
        Ok(())
    };
    let no_recovery = |shock: &Shock| -> Result<(), PlanError> {
        if shock.recovery_pct.is_some() || shock.recovery_year.is_some() {
            return Err(PlanError::Invalid(
                "il recupero vale solo per il crollo di mercato".into(),
            ));
        }
        Ok(())
    };
    let no_duration = |shock: &Shock| -> Result<(), PlanError> {
        if shock.duration_years.is_some() {
            return Err(PlanError::Invalid(
                "questo tipo di shock non ha una durata".into(),
            ));
        }
        Ok(())
    };
    let check_duration = |shock: &Shock| -> Result<(), PlanError> {
        if let Some(duration) = shock.duration_years {
            if duration == 0 {
                return Err(PlanError::Invalid(
                    "la durata dello shock deve essere almeno 1 anno".into(),
                ));
            }
        }
        Ok(())
    };
    match shock.kind {
        ShockKind::IncomeLoss | ShockKind::SpendingRise => {
            let amount = shock
                .amount
                .as_ref()
                .ok_or_else(|| PlanError::Invalid("manca l'importo annuo dello shock".into()))?;
            if amount.currency() != base {
                return Err(PlanError::Invalid(
                    "la valuta dello shock deve essere quella di base".into(),
                ));
            }
            if amount.minor() <= 0 {
                return Err(PlanError::Invalid(
                    "l'importo annuo dello shock deve essere positivo".into(),
                ));
            }
            if shock.pct.is_some() {
                return Err(PlanError::Invalid(
                    "questo tipo di shock non ha una percentuale".into(),
                ));
            }
            no_recovery(shock)?;
            check_duration(shock)?;
        }
        ShockKind::OneOff => {
            let amount = shock
                .amount
                .as_ref()
                .ok_or_else(|| PlanError::Invalid("manca l'importo dello shock".into()))?;
            if amount.currency() != base {
                return Err(PlanError::Invalid(
                    "la valuta dello shock deve essere quella di base".into(),
                ));
            }
            if amount.minor() == 0 {
                return Err(PlanError::Invalid(
                    "l'importo dello shock non può essere zero".into(),
                ));
            }
            if shock.pct.is_some() {
                return Err(PlanError::Invalid(
                    "questo tipo di shock non ha una percentuale".into(),
                ));
            }
            no_recovery(shock)?;
            no_duration(shock)?;
        }
        ShockKind::MarketCrash => {
            let pct = shock
                .pct
                .ok_or_else(|| PlanError::Invalid("manca la percentuale del crollo".into()))?;
            if pct < Decimal::ZERO || pct > Decimal::ONE {
                return Err(PlanError::Invalid(
                    "la percentuale del crollo deve essere fra 0 % e 100 %".into(),
                ));
            }
            no_amount(shock)?;
            no_duration(shock)?;
            match (shock.recovery_pct, shock.recovery_year) {
                (None, None) => {}
                (Some(recovery), Some(year)) => {
                    if pct == Decimal::ZERO {
                        return Err(PlanError::Invalid(
                            "un recupero senza crollo è rifiutato".into(),
                        ));
                    }
                    if recovery <= Decimal::ZERO || recovery > Decimal::ONE {
                        return Err(PlanError::Invalid(
                            "la percentuale del recupero deve essere fra 0 % (escluso) e 100 %"
                                .into(),
                        ));
                    }
                    if year <= shock.start_year {
                        return Err(PlanError::Invalid(
                            "l'anno del recupero deve essere dopo l'anno del crollo".into(),
                        ));
                    }
                }
                _ => {
                    return Err(PlanError::Invalid(
                        "il recupero richiede percentuale e anno insieme".into(),
                    ));
                }
            }
        }
        ShockKind::InflationRise | ShockKind::ReturnDrop => {
            let pct = shock.pct.ok_or_else(|| {
                PlanError::Invalid("manca lo scostamento in punti percentuali".into())
            })?;
            if pct <= Decimal::ZERO || pct > Decimal::ONE {
                return Err(PlanError::Invalid(
                    "lo scostamento deve essere fra 0 % (escluso) e 100 %".into(),
                ));
            }
            no_amount(shock)?;
            no_recovery(shock)?;
            check_duration(shock)?;
        }
    }
    Ok(())
}

pub fn validate_scenario(scenario: &Scenario, base: Currency) -> Result<(), PlanError> {
    if scenario.name.trim().is_empty() {
        return Err(PlanError::Invalid(
            "il nome dello scenario non può essere vuoto".into(),
        ));
    }
    for shock in &scenario.shocks {
        validate_shock(shock, base)?;
    }
    Ok(())
}

/// Etichetta di uno shock nella decomposizione: tipo e anno di inizio.
fn shock_label(shock: &Shock) -> String {
    format!("{} (anno {})", shock.kind.label_it(), shock.start_year)
}

/// Anni di attività di uno shock (1-based, entro l'orizzonte): gli anni
/// in cui produce un effetto. Per il crollo sono solo l'anno del crollo
/// e l'anno del recupero (il capitale è depresso fra i due, ma lo shock
/// non produce delta negli anni intermedi).
fn shock_active_years(shock: &Shock, horizon: u32) -> Vec<u32> {
    let start = shock.start_year;
    if start < 1 || start > horizon {
        return Vec::new();
    }
    match shock.kind {
        ShockKind::OneOff => vec![start],
        ShockKind::MarketCrash => {
            let mut years = vec![start];
            if let Some(recovery_year) = shock.recovery_year {
                if recovery_year > start && recovery_year <= horizon {
                    years.push(recovery_year);
                }
            }
            years
        }
        _ => {
            let end = match shock.duration_years {
                Some(duration) => (start + duration - 1).min(horizon),
                None => horizon,
            };
            (start..=end).collect()
        }
    }
}

/// Shock compilati in aggiustamenti annui sulla traiettoria del piano.
struct CompiledShocks {
    adjustments: Vec<YearAdjustment>,
    /// Per anno: identificativi degli shock attivi.
    active: Vec<Vec<Uuid>>,
    excluded: Vec<Shock>,
}

/// Compila gli shock in aggiustamenti annui sulla traiettoria del piano
/// (con gli scostamenti parametrici già applicati, senza shock): per
/// questo la combinazione è additiva e indipendente dall'ordine (E3).
/// `yearly_inflation` è l'inflazione per anno (di scenario); i fattori
/// cumulati sono calcolati qui (`f_1 = 1`, `f_{t+1} = f_t · (1 + i_t)`).
/// Gli shock fuori orizzonte sono esclusi, non applicati.
fn compile_shocks(
    shocks: &[Shock],
    plan_rate_years: &[LifeLineYear],
    yearly_inflation: &[Decimal],
    base: Currency,
) -> Result<CompiledShocks, PlanError> {
    let horizon = yearly_inflation.len() as u32;
    let zero = Money::zero(base);
    let mut adjustments: Vec<YearAdjustment> = (1..=horizon)
        .map(|year| YearAdjustment {
            year,
            income_delta: zero,
            spending_delta: zero,
            capital_delta: zero,
        })
        .collect();
    let mut active: Vec<Vec<Uuid>> = vec![Vec::new(); horizon as usize];
    let mut excluded: Vec<Shock> = Vec::new();
    // Fattori di inflazione cumulati con l'inflazione di scenario.
    let mut factors: Vec<Decimal> = Vec::with_capacity(horizon as usize);
    let mut factor = Decimal::ONE;
    for inflation in yearly_inflation {
        factors.push(factor);
        factor *= Decimal::ONE + *inflation;
    }
    for shock in shocks {
        if shock.start_year < 1 || shock.start_year > horizon {
            excluded.push(shock.clone());
            continue;
        }
        if shock.kind == ShockKind::MarketCrash {
            if let Some(recovery_year) = shock.recovery_year {
                if recovery_year > horizon {
                    excluded.push(shock.clone());
                    continue;
                }
            }
        }
        let index = |year: u32| (year - 1) as usize;
        match shock.kind {
            ShockKind::IncomeLoss | ShockKind::SpendingRise => {
                let amount = shock.amount.as_ref().ok_or_else(|| {
                    PlanError::Invalid("manca l'importo annuo dello shock".into())
                })?;
                for year in shock_active_years(shock, horizon) {
                    let delta = money_from(amount.to_decimal() * factors[index(year)], base)?;
                    let row = &mut adjustments[index(year)];
                    if shock.kind == ShockKind::IncomeLoss {
                        row.income_delta = row.income_delta.checked_sub(delta)?;
                    } else {
                        row.spending_delta = row.spending_delta.checked_add(delta)?;
                    }
                    active[index(year)].push(shock.id);
                }
            }
            ShockKind::OneOff => {
                let amount = shock
                    .amount
                    .as_ref()
                    .ok_or_else(|| PlanError::Invalid("manca l'importo dello shock".into()))?;
                let row = &mut adjustments[index(shock.start_year)];
                row.capital_delta = row.capital_delta.checked_add(*amount)?;
                active[index(shock.start_year)].push(shock.id);
            }
            ShockKind::MarketCrash => {
                let pct = shock
                    .pct
                    .ok_or_else(|| PlanError::Invalid("manca la percentuale del crollo".into()))?;
                let plan_start = plan_rate_years[index(shock.start_year)].start;
                let crash = money_from(pct * plan_start.to_decimal(), base)?.checked_neg()?;
                let row = &mut adjustments[index(shock.start_year)];
                row.capital_delta = row.capital_delta.checked_add(crash)?;
                active[index(shock.start_year)].push(shock.id);
                if let (Some(recovery_pct), Some(recovery_year)) =
                    (shock.recovery_pct, shock.recovery_year)
                {
                    let recovery =
                        money_from(recovery_pct * crash.checked_neg()?.to_decimal(), base)?;
                    let row = &mut adjustments[index(recovery_year)];
                    row.capital_delta = row.capital_delta.checked_add(recovery)?;
                    active[index(recovery_year)].push(shock.id);
                }
            }
            ShockKind::InflationRise | ShockKind::ReturnDrop => {
                // Scostamento parametrico: nessun aggiustamento, solo
                // l'override dei parametri (l'anno resta attivo).
                for year in shock_active_years(shock, horizon) {
                    active[index(year)].push(shock.id);
                }
            }
        }
    }
    Ok(CompiledShocks {
        adjustments,
        active,
        excluded,
    })
}

/// Finale in euro di oggi: deflazionato con l'inflazione cumulata
/// (`Π (1 + i_t)` sugli anni; per il piano, `(1 + i)^N`).
fn deflate(final_capital: Money, yearly_inflation: &[Decimal]) -> Result<Money, PlanError> {
    let base = final_capital.currency();
    let mut factor = Decimal::ONE;
    for inflation in yearly_inflation {
        factor *= Decimal::ONE + *inflation;
    }
    money_from(final_capital.to_decimal() / factor, base)
}

/// Confronto deterministico fra piano e scenario (preparazione §2.2).
///
/// Ordine fissato delle operazioni per ogni anno: rendimento sul capitale
/// di inizio anno (con il rendimento di scenario, se scostato), reddito
/// e spesa dell'anno (base rivalutata con l'inflazione di scenario più
/// eventi ricorrenti e shock ricorrenti rivalutati singolarmente),
/// eventi e shock di capitale nominali, capitale fine anno con pavimento
/// a zero e scoperto mostrato. Il piano di confronto è la linea della
/// vita ai parametri base; il piano con gli scostamenti parametrici è
/// solo il riferimento per il crollo e per la decomposizione.
pub fn project_scenario(params: &ScenarioParams) -> Result<ScenarioReport, PlanError> {
    validate_scenario(&params.scenario, params.base.base)?;
    // Il piano ai parametri base: valida i parametri e gli eventi e dà
    // il termine di confronto (finale, anni, aggiustamenti per il Monte
    // Carlo «senza scenario»).
    let plan = project_lifeline(&params.base)?;
    let base = params.base.base;
    let zero = Money::zero(base);
    let horizon = params.base.horizon_years as usize;
    let mut missing: Vec<String> = Vec::new();
    missing.push(SCENARIO_NO_TAXES.to_string());
    missing.push(SCENARIO_SINGLE_RETURN.to_string());
    missing.push(SCENARIO_NO_MORTGAGE_RATE.to_string());
    let empty = params.scenario.shocks.is_empty();
    if empty {
        missing.push(SCENARIO_EMPTY.to_string());
    }
    // 1. Scostamenti parametrici, anno per anno (E1): `i_t` e `r_t`
    // partono dai parametri base; ogni shock attivo in `t` li scosta.
    let mut yearly_inflation = vec![params.base.inflation; horizon];
    let mut yearly_return = vec![params.base.net_return; horizon];
    let mut partial_parametric = false;
    for shock in &params.scenario.shocks {
        let (is_inflation, pct) = match shock.kind {
            ShockKind::InflationRise => (true, shock.pct),
            ShockKind::ReturnDrop => (false, shock.pct),
            _ => continue,
        };
        let Some(pct) = pct else { continue };
        let start = shock.start_year as usize;
        let end = match shock.duration_years {
            Some(duration) => (start + duration as usize - 1).min(horizon),
            None => horizon,
        };
        if start != 1 || end < horizon {
            partial_parametric = true;
        }
        for year in start..=end {
            if is_inflation {
                yearly_inflation[year - 1] += pct;
            } else {
                yearly_return[year - 1] -= pct;
            }
        }
    }
    for year in 0..horizon {
        if yearly_inflation[year] <= Decimal::from(-1) || yearly_inflation[year] > Decimal::ONE {
            return Err(PlanError::Invalid(
                "l'inflazione di scenario deve restare fra −100 % (escluso) e 100 %".into(),
            ));
        }
        if yearly_return[year] <= Decimal::from(-1) || yearly_return[year] > Decimal::ONE {
            return Err(PlanError::Invalid(
                "il rendimento di scenario deve restare fra −100 % (escluso) e 100 %".into(),
            ));
        }
    }
    if partial_parametric {
        missing.push(SCENARIO_PARTIAL_PARAMETRIC_NOT_IN_MC.to_string());
    }
    // Eventi inclusi (stesso filtro di `project_lifeline`, E8).
    let included: Vec<&cifra_domain::LifeEvent> = params
        .base
        .events
        .iter()
        .filter(|event| {
            let index = event.year_index(params.base.as_of);
            index >= 1 && index <= i64::from(params.base.horizon_years)
        })
        .collect();
    let zero_extra = zero_adjustments(&params.base);
    // 2. Piano con gli scostamenti parametrici (riferimento del crollo)
    // e baseline alla stessa inflazione (riferimento degli aggiustamenti
    // per il Monte Carlo, §2.5).
    let (plan_rate_years, plan_rate_totals) = run_years(
        &params.base,
        &included,
        &yearly_return,
        &yearly_inflation,
        &zero_extra,
    )?;
    let (baseline_rate_years, _) = run_years(
        &params.base,
        &[],
        &yearly_return,
        &yearly_inflation,
        &zero_extra,
    )?;
    // 3. Compilazione degli shock sulla traiettoria del piano.
    let compiled = compile_shocks(
        &params.scenario.shocks,
        &plan_rate_years,
        &yearly_inflation,
        base,
    )?;
    if !compiled.excluded.is_empty() {
        missing.push(format!(
            "{} shock esclusi perché fuori orizzonte: la proiezione non li applica.",
            compiled.excluded.len()
        ));
    }
    // 4. Proiezione dello scenario (stesso ciclo, §2.2 punto 3).
    let (years, totals) = run_years(
        &params.base,
        &included,
        &yearly_return,
        &yearly_inflation,
        &compiled.adjustments,
    )?;
    let scenario_years: Vec<ScenarioYear> = years
        .iter()
        .enumerate()
        .map(|(index, row)| ScenarioYear {
            year: row.year,
            calendar_year: row.calendar_year,
            start: row.start,
            income: row.income,
            spending: row.spending,
            total_return: row.total_return,
            capital_events: row.capital_events,
            end: row.end,
            shortfall: row.shortfall,
            plan_end: plan.years[index].end,
            active_shocks: compiled.active[index].clone(),
        })
        .collect();
    // 5. Aggiustamenti per il Monte Carlo (§2.5): delta rispetto alla
    // baseline alla stessa inflazione della corsa.
    let adjustments: Vec<YearAdjustment> = years
        .iter()
        .zip(baseline_rate_years.iter())
        .map(|(row, baseline)| YearAdjustment {
            year: row.year,
            income_delta: row.income.checked_sub(baseline.income).unwrap_or(zero),
            spending_delta: row.spending.checked_sub(baseline.spending).unwrap_or(zero),
            capital_delta: row
                .capital_events
                .checked_sub(baseline.capital_events)
                .unwrap_or(zero),
        })
        .collect();
    // 6. Decomposizione (§2.3): ogni shock da solo contro il piano con
    // gli scostamenti parametrici; l'interazione è il residuo.
    let mut decomposition: Vec<ShockDecomposition> = Vec::new();
    let mut singles_sum = zero;
    for shock in &params.scenario.shocks {
        if compiled.excluded.iter().any(|item| item.id == shock.id) {
            continue;
        }
        let single = compile_shocks(
            std::slice::from_ref(shock),
            &plan_rate_years,
            &yearly_inflation,
            base,
        )?;
        let (_, single_totals) = run_years(
            &params.base,
            &included,
            &yearly_return,
            &yearly_inflation,
            &single.adjustments,
        )?;
        let impact = single_totals
            .final_capital
            .checked_sub(plan_rate_totals.final_capital)?;
        singles_sum = singles_sum.checked_add(impact)?;
        decomposition.push(ShockDecomposition {
            shock_id: shock.id,
            label: shock_label(shock),
            impact,
        });
    }
    let impact_at_scenario_rates = totals
        .final_capital
        .checked_sub(plan_rate_totals.final_capital)?;
    let interaction = impact_at_scenario_rates.checked_sub(singles_sum)?;
    let first_below_plan_year = scenario_years
        .iter()
        .find(|row| row.end.minor() < row.plan_end.minor())
        .map(|row| row.year);
    let final_real = deflate(totals.final_capital, &yearly_inflation)?;
    let plan_final_real = deflate(
        plan.totals.final_capital,
        &vec![params.base.inflation; horizon],
    )?;
    Ok(ScenarioReport {
        years: scenario_years,
        totals: ScenarioTotals {
            income_total: totals.income_total,
            spending_total: totals.spending_total,
            return_total: totals.return_total,
            capital_total: totals.capital_events_total,
            shortfall_total: totals.shortfall_total,
            final_capital: totals.final_capital,
            final_real,
            plan_final: plan.totals.final_capital,
            plan_final_real,
            impact: totals
                .final_capital
                .checked_sub(plan.totals.final_capital)?,
            plan_final_at_scenario_rates: plan_rate_totals.final_capital,
            impact_at_scenario_rates,
            first_below_plan_year,
            depletion_year: totals.depletion_year,
        },
        adjustments,
        plan_adjustments: plan.adjustments.clone(),
        decomposition,
        interaction,
        excluded: compiled.excluded,
        rule: SCENARIO_RULE,
        missing,
        empty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use cifra_domain::{LifeEvent, LifeEventEffect, LifeEventKind, LifeEventRecurrence};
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

    /// Base del golden A PIA-8 (stessi parametri ed eventi).
    fn golden_a_base() -> LifeLineParams {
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

    fn base_senza_eventi() -> LifeLineParams {
        let mut base = golden_a_base();
        base.events = vec![];
        base
    }

    fn income_loss(amount_minor: i64, start_year: u32, duration: Option<u32>) -> Shock {
        let mut shock = Shock::new(ShockKind::IncomeLoss, start_year);
        shock.amount = Some(eur(amount_minor));
        shock.duration_years = duration;
        shock
    }

    fn market_crash(pct: Decimal, start_year: u32, recovery: Option<(Decimal, u32)>) -> Shock {
        let mut shock = Shock::new(ShockKind::MarketCrash, start_year);
        shock.pct = Some(pct);
        if let Some((pct, year)) = recovery {
            shock.recovery_pct = Some(pct);
            shock.recovery_year = Some(year);
        }
        shock
    }

    fn parametric(kind: ShockKind, pct: Decimal, start_year: u32, duration: Option<u32>) -> Shock {
        let mut shock = Shock::new(kind, start_year);
        shock.pct = Some(pct);
        shock.duration_years = duration;
        shock
    }

    fn golden_a_scenario() -> Scenario {
        let mut scenario = Scenario::new("Crisi combinata");
        scenario.shocks.push(income_loss(1_200_000, 5, Some(3)));
        scenario.shocks.push(market_crash(
            Decimal::new(20, 2),
            6,
            Some((Decimal::new(50, 2), 8)),
        ));
        scenario.shocks.push(parametric(
            ShockKind::InflationRise,
            Decimal::new(2, 2),
            1,
            None,
        ));
        scenario
    }

    #[test]
    fn golden_a_anni_e_totali() {
        let report = project_scenario(&ScenarioParams {
            base: golden_a_base(),
            scenario: golden_a_scenario(),
        })
        .unwrap();
        assert!(!report.empty);
        assert!(report.excluded.is_empty());
        let year = |n: usize| &report.years[n - 1];
        assert_eq!(year(1).end.minor(), 22_000_000);
        assert_eq!(year(2).end.minor(), 23_504_000);
        assert_eq!(year(3).end.minor(), 19_093_120);
        assert_eq!(year(4).end.minor(), 20_531_764);
        assert_eq!(year(5).end.minor(), 20_651_120);
        assert_eq!(year(5).income.minor(), 4_211_491);
        assert_eq!(year(6).end.minor(), 16_336_184);
        assert_eq!(year(7).end.minor(), 16_230_440);
        assert_eq!(year(8).end.minor(), 23_874_713);
        assert_eq!(year(8).capital_events.minor(), 6_205_495);
        assert_eq!(year(9).end.minor(), 25_650_843);
        assert_eq!(year(10).end.minor(), 27_530_864);
        assert_eq!(year(11).end.minor(), 25_079_513);
        assert_eq!(year(11).income.minor(), 2_664_440);
        assert_eq!(year(12).end.minor(), 22_388_004);
        assert_eq!(year(13).end.minor(), 19_441_047);
        assert_eq!(year(14).end.minor(), 16_222_512);
        assert_eq!(year(15).end.minor(), 12_715_389);
        assert_eq!(report.totals.income_total.minor(), 67_678_583);
        assert_eq!(report.totals.spending_total.minor(), 83_499_066);
        assert_eq!(report.totals.return_total.minor(), 12_741_367);
        assert_eq!(report.totals.capital_total.minor(), -4_205_495);
        assert_eq!(report.totals.shortfall_total.minor(), 0);
        assert_eq!(report.totals.plan_final.minor(), 25_783_948);
        assert_eq!(report.totals.impact.minor(), -13_068_559);
        assert_eq!(
            report.totals.plan_final_at_scenario_rates.minor(),
            22_325_356
        );
        assert_eq!(report.totals.impact_at_scenario_rates.minor(), -9_609_967);
        assert_eq!(report.totals.first_below_plan_year, Some(5));
        assert_eq!(report.totals.depletion_year, None);
        // Identità di chiusura (lo scoperto si somma, come in PIA-8).
        let closing =
            20_000_000 + report.totals.return_total.minor() + report.totals.income_total.minor()
                - report.totals.spending_total.minor()
                + report.totals.capital_total.minor()
                + report.totals.shortfall_total.minor();
        assert_eq!(closing, report.totals.final_capital.minor());
        for row in &report.years {
            assert_eq!(
                row.start.minor() + row.total_return.minor() + row.income.minor()
                    - row.spending.minor()
                    + row.capital_events.minor()
                    + row.shortfall.minor(),
                row.end.minor()
            );
        }
        // Ogni anno lo scenario è sotto o sopra il piano; l'anno 5 è il
        // primo sotto il piano a inflazione 4 % (206.511,20 contro
        // 220.549,50 di fine anno 5 del piano a inflazione 4 %). Il
        // piano ai parametri base finisce l'anno 5 a 219.225,35 €
        // (verifica indipendente in Python: 204.548,81 + 8.181,95 +
        // 51.956,74 − 45.462,15).
        assert_eq!(report.years[4].plan_end.minor(), 21_922_535);
    }

    #[test]
    fn golden_a_aggiustamenti_per_il_monte_carlo() {
        let report = project_scenario(&ScenarioParams {
            base: golden_a_base(),
            scenario: golden_a_scenario(),
        })
        .unwrap();
        let adj = |n: usize| &report.adjustments[n - 1];
        assert_eq!(report.adjustments.len(), 15);
        assert_eq!(adj(5).income_delta.minor(), -1_403_830);
        assert_eq!(adj(6).income_delta.minor(), -1_459_983);
        assert_eq!(adj(6).capital_delta.minor(), -4_410_990);
        assert_eq!(adj(7).income_delta.minor(), -1_518_383);
        assert_eq!(adj(8).capital_delta.minor(), 6_205_495);
        assert_eq!(adj(11).income_delta.minor(), -4_440_733);
        assert_eq!(adj(11).spending_delta.minor(), 888_147);
        assert_eq!(adj(15).income_delta.minor(), -5_195_029);
        assert_eq!(adj(15).spending_delta.minor(), 1_039_006);
        // Aggiustamenti del piano (soli eventi, ai parametri base): gli
        // stessi della linea della vita (golden A PIA-8).
        let plan_adj = |n: usize| &report.plan_adjustments[n - 1];
        assert_eq!(plan_adj(11).income_delta.minor(), -3_656_983);
        assert_eq!(plan_adj(11).spending_delta.minor(), 731_397);
        assert_eq!(plan_adj(15).income_delta.minor(), -3_958_436);
        assert_eq!(plan_adj(15).spending_delta.minor(), 791_687);
    }

    #[test]
    fn golden_a_decomposizione_e_interazione() {
        let report = project_scenario(&ScenarioParams {
            base: golden_a_base(),
            scenario: golden_a_scenario(),
        })
        .unwrap();
        assert_eq!(report.decomposition.len(), 3);
        // Impatti singoli rispetto al piano a inflazione 4 %: la somma
        // dei singoli (−96.099,69 €) differisce dal combinato
        // (−96.099,67 €) di 2 centesimi di interazione.
        assert_eq!(report.decomposition[0].impact.minor(), -6_234_035);
        assert_eq!(report.decomposition[1].impact.minor(), -3_375_934);
        assert_eq!(report.decomposition[2].impact.minor(), 0);
        assert_eq!(report.interaction.minor(), 2);
    }

    #[test]
    fn golden_b_crollo_con_recupero() {
        // NOTA: la preparazione §3.2 scrive per il piano «Capitale fine»
        // anno 5 = 299.102,24 € e anno 7 = 335.413,24 €, ma quei due valori
        // sono sbagliati: con il modello §10.4 il piano a t=5 finisce a
        // 310.873,83 € e a t=7 a 363.534,01 € (verifica indipendente in
        // Python, `pia09_golden_verifica_mia.py`). La colonna scenario
        // della preparazione è coerente solo con i valori corretti
        // (224.945,57 = 310.873,83 − 85.928,26), quindi qui si asseriscono
        // i valori corretti.
        let mut scenario = Scenario::new("Crollo");
        scenario.shocks.push(market_crash(
            Decimal::new(30, 2),
            5,
            Some((Decimal::new(40, 2), 7)),
        ));
        let report = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario,
        })
        .unwrap();
        assert_eq!(report.years[4].plan_end.minor(), 31_087_383);
        assert_eq!(report.years[6].plan_end.minor(), 36_353_401);
        assert_eq!(report.years[4].end.minor(), 22_494_557);
        assert_eq!(report.years[6].end.minor(), 30_496_530);
        assert_eq!(report.totals.final_capital.minor(), 55_307_847);
        assert_eq!(report.totals.plan_final.minor(), 63_323_379);
        assert_eq!(report.totals.impact.minor(), -8_015_532);
        // Senza recupero il finale è 506.038,97 €: il recupero vale
        // +47.039,50 €, di cui 12.668,20 € di rendimento maturato dopo.
        let mut no_recovery = Scenario::new("Crollo senza recupero");
        no_recovery
            .shocks
            .push(market_crash(Decimal::new(30, 2), 5, None));
        let bare = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario: no_recovery,
        })
        .unwrap();
        assert_eq!(bare.totals.final_capital.minor(), 50_603_897);
        assert_eq!(
            report.totals.final_capital.minor() - bare.totals.final_capital.minor(),
            4_703_950
        );
    }

    #[test]
    fn golden_c_perdita_temporanea_contro_permanente() {
        let mut temporary = Scenario::new("Perdita temporanea");
        temporary.shocks.push(income_loss(1_800_000, 4, Some(3)));
        let temp = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario: temporary,
        })
        .unwrap();
        assert_eq!(temp.totals.final_capital.minor(), 54_670_065);
        let mut permanent = Scenario::new("Perdita permanente");
        permanent.shocks.push(income_loss(1_800_000, 4, None));
        let perm = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario: permanent,
        })
        .unwrap();
        assert_eq!(perm.totals.final_capital.minor(), 31_538_994);
        assert_eq!(
            perm.totals.final_capital.minor() - temp.totals.final_capital.minor(),
            -23_131_071
        );
    }

    #[test]
    fn golden_d_inflazione_alta_valore_reale() {
        // NOTA: la preparazione §3.4 scrive per la colonna a inflazione
        // 2 % reddito anno 15 = 64.090,00 € e spesa anno 15 = 48.067,50 €,
        // ma i valori corretti sono 63.334,98 € (48.000 · 1,02^14) e
        // 47.501,24 € (36.000 · 1,02^14): la colonna a inflazione 5 % e i
        // finali (nominali e reali) sono invece corretti e qui asseriti.
        let mut scenario = Scenario::new("Inflazione alta");
        scenario.shocks.push(parametric(
            ShockKind::InflationRise,
            Decimal::new(3, 2),
            1,
            None,
        ));
        let report = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario,
        })
        .unwrap();
        assert_eq!(report.totals.final_capital.minor(), 69_377_029);
        assert_eq!(report.totals.plan_final.minor(), 63_323_379);
        assert_eq!(report.totals.final_real.minor(), 33_371_537);
        assert_eq!(report.totals.plan_final_real.minor(), 47_050_203);
        assert_eq!(
            report.totals.final_real.minor() - report.totals.plan_final_real.minor(),
            -13_678_666
        );
        assert_eq!(report.years[14].income.minor(), 9_503_672);
        assert_eq!(report.years[14].spending.minor(), 7_127_754);
    }

    #[test]
    fn mini_f_rendimento_ridotto() {
        let mut scenario = Scenario::new("Rendimento ridotto");
        scenario.shocks.push(parametric(
            ShockKind::ReturnDrop,
            Decimal::new(2, 2),
            1,
            None,
        ));
        let report = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario,
        })
        .unwrap();
        assert_eq!(report.totals.final_capital.minor(), 50_667_982);
        assert_eq!(report.totals.impact.minor(), -12_655_397);
    }

    #[test]
    fn scenario_vuoto_uguale_al_piano() {
        let report = project_scenario(&ScenarioParams {
            base: golden_a_base(),
            scenario: Scenario::new("Vuoto"),
        })
        .unwrap();
        assert!(report.empty);
        assert_eq!(report.totals.final_capital.minor(), 25_783_948);
        assert_eq!(report.totals.impact.minor(), 0);
        assert_eq!(report.totals.first_below_plan_year, None);
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("Nessuno shock")));
    }

    #[test]
    fn shock_escluso_fuori_orizzonte_non_cambia_nulla() {
        let mut scenario = Scenario::new("Fuori orizzonte");
        scenario.shocks.push(income_loss(1_800_000, 20, Some(3)));
        scenario.shocks.push(market_crash(
            Decimal::new(30, 2),
            5,
            Some((Decimal::new(40, 2), 20)),
        ));
        let report = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario,
        })
        .unwrap();
        // Entrambi gli shock sono esclusi: la proiezione è il piano e il
        // recupero oltre l'orizzonte esclude l'intero crollo (§2.2.3).
        assert_eq!(report.excluded.len(), 2);
        assert_eq!(report.totals.final_capital.minor(), 63_323_379);
        assert!(report
            .missing
            .iter()
            .any(|item| item.contains("2 shock esclusi")));
    }

    #[test]
    fn crollo_a_zero_non_cambia_nulla() {
        let mut scenario = Scenario::new("Crollo zero");
        scenario.shocks.push(market_crash(Decimal::ZERO, 5, None));
        let report = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario,
        })
        .unwrap();
        assert_eq!(report.totals.final_capital.minor(), 63_323_379);
        assert_eq!(report.totals.impact.minor(), 0);
    }

    #[test]
    fn shock_non_validi_sono_rifiutati() {
        let base = base_senza_eventi();
        // Recupero senza crollo (percentuale di crollo assente).
        let mut scenario = Scenario::new("Recupero senza crollo");
        let mut crash = Shock::new(ShockKind::MarketCrash, 5);
        crash.recovery_pct = Some(Decimal::new(40, 2));
        crash.recovery_year = Some(7);
        scenario.shocks.push(crash);
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Anno del recupero non dopo l'anno del crollo.
        let mut scenario = Scenario::new("Recupero prima");
        scenario.shocks.push(market_crash(
            Decimal::new(30, 2),
            5,
            Some((Decimal::new(40, 2), 5)),
        ));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Durata zero.
        let mut scenario = Scenario::new("Durata zero");
        scenario.shocks.push(income_loss(1_200_000, 5, Some(0)));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Percentuale fuori 0..1.
        let mut scenario = Scenario::new("Percentuale fuori");
        scenario
            .shocks
            .push(market_crash(Decimal::new(150, 2), 5, None));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Importo zero per la perdita di reddito.
        let mut scenario = Scenario::new("Importo zero");
        scenario.shocks.push(income_loss(0, 5, Some(3)));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Nome vuoto.
        let mut scenario = Scenario::new("   ");
        scenario.shocks.push(income_loss(1_200_000, 5, Some(3)));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Scostamento parametrico nullo.
        let mut scenario = Scenario::new("Scostamento nullo");
        scenario
            .shocks
            .push(parametric(ShockKind::InflationRise, Decimal::ZERO, 1, None));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Anno di inizio zero.
        let mut scenario = Scenario::new("Anno zero");
        scenario.shocks.push(income_loss(1_200_000, 0, Some(3)));
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario
        })
        .is_err());
        // Scostamento che porta il rendimento sotto −100 %.
        let mut scenario = Scenario::new("Rendimento impossibile");
        scenario
            .shocks
            .push(parametric(ShockKind::ReturnDrop, Decimal::ONE, 1, None));
        // Rendimento base 4 % − 100 % = −96 %: ancora valido; con due
        // shock uguali scende sotto −100 % e va rifiutato.
        assert!(project_scenario(&ScenarioParams {
            base: base.clone(),
            scenario: scenario.clone(),
        })
        .is_ok());
        scenario.shocks.push(parametric(
            ShockKind::ReturnDrop,
            Decimal::new(10, 2),
            1,
            None,
        ));
        assert!(project_scenario(&ScenarioParams { base, scenario }).is_err());
    }

    #[test]
    fn modelli_predefiniti_sono_validi() {
        for scenario in preset_scenarios(Currency::EUR) {
            let report = project_scenario(&ScenarioParams {
                base: base_senza_eventi(),
                scenario,
            })
            .unwrap();
            assert!(!report.empty);
        }
        // «Crollo dei mercati» è il golden B.
        let presets = preset_scenarios(Currency::EUR);
        let crash = project_scenario(&ScenarioParams {
            base: base_senza_eventi(),
            scenario: presets[1].clone(),
        })
        .unwrap();
        assert_eq!(crash.totals.final_capital.minor(), 55_307_847);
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
            let base = LifeLineParams {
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
            let mut scenario = Scenario::new("Casuale");
            scenario.shocks.push(income_loss(1_200_000, 2, Some(3)));
            scenario.shocks.push(market_crash(
                Decimal::new(20, 2),
                3,
                Some((Decimal::new(50, 2), 5)),
            ));
            let report = project_scenario(&ScenarioParams {
                base: base.clone(),
                scenario: scenario.clone(),
            })
            .unwrap();
            prop_assert_eq!(report.years.len() as u32, horizon);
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
            }
            let closing = capital
                + report.totals.return_total.minor()
                + report.totals.income_total.minor()
                - report.totals.spending_total.minor()
                + report.totals.capital_total.minor()
                + report.totals.shortfall_total.minor();
            prop_assert_eq!(closing, report.totals.final_capital.minor());
            // L'ordine degli shock non cambia il risultato (E3).
            let mut shuffled = scenario.clone();
            shuffled.shocks.reverse();
            let other = project_scenario(&ScenarioParams {
                base,
                scenario: shuffled,
            })
            .unwrap();
            prop_assert_eq!(
                other.totals.final_capital.minor(),
                report.totals.final_capital.minor()
            );
        }
    }
}
