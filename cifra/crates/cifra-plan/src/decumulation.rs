//! Decumulo e pensione (PIA-6): piano di prelievo deterministico anno per
//! anno, con regole dinamiche (soglie di guardia), ordine di prelievo fra
//! comparti e confronto rendita vs capitale.
//!
//! Il motore è **deterministico**: rendimento e inflazione costanti scelti
//! dall'utente, nessuna estrazione casuale, nessun seme, nessuna
//! distribuzione. È distinto dal Monte Carlo FIRE (`fire.rs`, PIA-3), che
//! modella la variabilità dei rendimenti con `ChaCha8`; qui ogni anno è
//! calcolato una sola volta, con l'ordine fissato delle operazioni:
//! prima matura il rendimento sul capitale di inizio anno, poi si preleva
//! il bisogno (spesa effettiva dopo le soglie di guardia, meno la
//! pensione). La pensione non matura rendimento e il prelievo dell'anno
//! non matura rendimento.
//!
//! Tutti gli importi sono `Money` (unità minori, arrotondamento half-even
//! una sola volta sul risultato, mai sui passaggi intermedi); tassi e
//! percentuali sono `Decimal`, mai `f64` (AGENTS.md §2.5).
//!
//! Decisioni sulle ambiguità E1–E8 (preparazione §4), prese al checkout:
//! - E1 (capitale prelevabile): i comparti sono solo liquidità,
//!   investimenti e previdenza (TFR + fondo pensione). La differenza fra
//!   patrimonio netto e somma dei comparti (immobili, veicoli, crediti,
//!   altri beni, meno passività) è esclusa dal piano e dichiarata in
//!   `missing` dall'API, che conosce il patrimonio netto; il motore vede
//!   solo i comparti. Le rate dei debiti non sono sottratte dal piano:
//!   vanno inserite nella spesa annua desiderata (rinvio a PAT-6).
//! - E2 (ordine dei prelievi): default liquidità → investimenti →
//!   previdenza (la previdenza per ultima, perché TFR e fondo pensione
//!   hanno vincoli di liquidabilità che il motore non modella).
//!   L'utente può riordinare i tre comparti; l'ordine è un parametro.
//! - E3 (pensione pubblica): letta da `fire_config` dall'API, mai
//!   calcolata; se assente o a zero, la pensione è assente e lo si
//!   dichiara in `missing`. L'anno di inizio è un indice 1-based
//!   (1 = primo anno del piano).
//! - E4 (esaurimento): il piano continua fino a fine orizzonte con
//!   capitale zero e scoperto mostrato; l'anno di esaurimento è il primo
//!   anno con capitale finale zero e scoperto positivo. Non si tronca
//!   la tabella: troncarla nasconderebbe lo scoperto.
//! - E5 (soglie di default): 6,00 % alta / 3,00 % bassa, taglio e
//!   aumento 10,00 % sono parametri modificabili, non consigli e non
//!   valori di letteratura; nessuna fonte è citata come raccomandazione.
//! - E6 (rendita): tasso fornito solo dall'utente, nessuna stima di
//!   mercato, nessuna ipotesi di mortalità, nessuna rivalutazione della
//!   rendita; senza tasso la sezione non c'è.
//! - E7 (tasse): tasse sui prelievi e sulla pensione fuori v1,
//!   dichiarate in `missing` e nella regola; la spesa è «netta
//!   desiderata» e il prelievo è lordo di tasse.
//! - E8 (rendimento unico): un solo tasso netto atteso per tutti i
//!   comparti e costante per tutto l'orizzonte; nessuna volatilità,
//!   nessuna sequenza di rendimenti (quella è PIA-3 Monte Carlo).

use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;

use crate::PlanError;

/// Regola della pagina, da mostrare a margine (preparazione §2.5).
pub const DECUMULATION_RULE: &str = "Piano di prelievo deterministico anno per anno, con rendimento e inflazione costanti scelti dall'utente: prima matura il rendimento sul capitale di inizio anno, poi si preleva il bisogno (spesa effettiva dopo le soglie di guardia, meno la pensione). Le soglie di guardia tagliano o aumentano la spesa una sola volta per anno, in base al tasso di prelievo sull'anno. Tasse sui prelievi e sulla pensione non calcolate in questa versione.";

pub const DECUMULATION_EMPTY: &str =
    "Nessun capitale prelevabile: il piano non può coprire alcuna spesa.";

pub const DECUMULATION_NO_PENSION: &str =
    "Pensione pubblica stimata non inserita: inserirla nella simulazione FIRE per vederla qui.";

pub const DECUMULATION_NO_ANNUITY: &str =
    "Confronto con la rendita non disponibile: inserire il tasso di rendita.";

pub const DECUMULATION_NO_TAXES: &str = "Tasse sui prelievi e sulla pensione non calcolate in questa versione: la spesa è netta desiderata e il prelievo è lordo di tasse.";

pub const DECUMULATION_SINGLE_RETURN: &str = "Rendimento netto atteso unico per tutti i comparti e costante per tutto l'orizzonte: nessuna volatilità e nessuna sequenza di rendimenti (quella è la simulazione Monte Carlo).";

/// Comparto prelevabile del piano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bucket {
    Liquid,
    Invested,
    Pension,
}

impl Bucket {
    /// Chiave stabile usata da API e UI per l'ordine dei prelievi.
    pub fn key(self) -> &'static str {
        match self {
            Bucket::Liquid => "liquid",
            Bucket::Invested => "invested",
            Bucket::Pension => "pension",
        }
    }

    /// Etichetta italiana del comparto.
    pub fn label(self) -> &'static str {
        match self {
            Bucket::Liquid => "Liquidità",
            Bucket::Invested => "Investimenti",
            Bucket::Pension => "Previdenza",
        }
    }
}

/// Soglia di guardia scattata nell'anno (una sola valutazione per anno,
/// sulla spesa obiettivo e sul capitale di inizio anno).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guardrail {
    /// Tasso di prelievo sopra la soglia alta: spesa tagliata.
    High,
    /// Tasso di prelievo sotto la soglia bassa: spesa aumentata.
    Low,
    /// Nessuna soglia scattata.
    None,
}

impl Guardrail {
    pub fn key(self) -> &'static str {
        match self {
            Guardrail::High => "alto",
            Guardrail::Low => "basso",
            Guardrail::None => "nessuno",
        }
    }
}

/// Importi per comparto (liquidità, investimenti, previdenza).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BucketAmounts {
    pub liquid: Money,
    pub invested: Money,
    pub pension: Money,
}

impl BucketAmounts {
    fn get(&self, bucket: Bucket) -> Money {
        match bucket {
            Bucket::Liquid => self.liquid,
            Bucket::Invested => self.invested,
            Bucket::Pension => self.pension,
        }
    }

    fn set(&mut self, bucket: Bucket, value: Money) {
        match bucket {
            Bucket::Liquid => self.liquid = value,
            Bucket::Invested => self.invested = value,
            Bucket::Pension => self.pension = value,
        }
    }

    fn total(&self) -> Result<Money, PlanError> {
        Ok(self
            .liquid
            .checked_add(self.invested)?
            .checked_add(self.pension)?)
    }
}

/// Parametri del piano di decumulo. Tutti scelti dall'utente; i default
/// sono precompilati dall'API/UI dal patrimonio netto, dalla spesa annua
/// e da `fire_config`, mai inventati dal motore.
#[derive(Debug, Clone, PartialEq)]
pub struct DecumulationParams {
    /// Comparti iniziali (anno 1, prima del rendimento).
    pub buckets: BucketAmounts,
    /// Spesa annua netta desiderata, anno 1, in euro di oggi.
    pub annual_expenses: Money,
    /// Pensione pubblica mensile in euro di oggi; zero = assente.
    pub pension_monthly: Money,
    /// Anno di inizio della pensione (1 = primo anno del piano); assente
    /// se la pensione non decorre mai entro l'orizzonte.
    pub pension_start_year: Option<u32>,
    /// Rendimento netto atteso annuo, come frazione (0,04 = 4 %).
    pub net_return: Decimal,
    /// Inflazione annua attesa, come frazione (0,02 = 2 %).
    pub inflation: Decimal,
    /// Orizzonte del piano in anni interi (1–100).
    pub horizon_years: u32,
    /// Soglia di guardia alta sul tasso di prelievo (0,06 = 6 %).
    pub guard_high: Decimal,
    /// Soglia di guardia bassa sul tasso di prelievo (0,03 = 3 %).
    pub guard_low: Decimal,
    /// Taglio di spesa quando scatta la soglia alta (0,10 = 10 %).
    pub cut: Decimal,
    /// Aumento di spesa quando scatta la soglia bassa (0,10 = 10 %).
    pub boost: Decimal,
    /// Ordine di prelievo fra i comparti (permutazione dei tre).
    pub order: [Bucket; 3],
    /// Tasso di rendita annuo fornito dall'utente (0,05 = 5 %); assente
    /// se il confronto rendita vs capitale non è richiesto.
    pub annuity_rate: Option<Decimal>,
    /// Età corrente, solo per mostrare l'età di ogni anno del piano.
    pub current_age: Option<u32>,
    pub base: Currency,
}

/// Una riga del piano: un anno, con tutti i valori intermedi.
#[derive(Debug, Clone, PartialEq)]
pub struct DecumulationYear {
    /// Anno del piano (1 = primo anno).
    pub year: u32,
    /// Età nell'anno, se l'età corrente è nota.
    pub age: Option<u32>,
    /// Capitale a inizio anno (somma dei comparti).
    pub start: Money,
    /// Spesa obiettivo nominale dell'anno (`S_0 · (1+i)^(t−1)`).
    pub target_spending: Money,
    /// Tasso di prelievo obiettivo (`S_t / B_t`); assente se il capitale
    /// di inizio anno è zero.
    pub withdrawal_rate: Option<Decimal>,
    /// Soglia di guardia scattata nell'anno.
    pub guardrail: Guardrail,
    /// Spesa effettiva dopo la soglia di guardia.
    pub effective_spending: Money,
    /// Pensione dell'anno (rivalutata con l'inflazione assunta).
    pub pension: Money,
    /// Bisogno di prelievo (`max(0, spesa effettiva − pensione)`).
    pub need: Money,
    /// Rendimento totale maturato nell'anno.
    pub total_return: Money,
    /// Prelievo totale dell'anno.
    pub withdrawal: Money,
    /// Prelievo per comparto.
    pub withdrawal_by_bucket: BucketAmounts,
    /// Capitale a fine anno (somma dei comparti).
    pub end: Money,
    /// Saldi dei comparti a fine anno.
    pub end_by_bucket: BucketAmounts,
    /// Spesa non coperta nell'anno (zero se il capitale basta).
    pub shortfall: Money,
}

/// Totali del piano.
#[derive(Debug, Clone, PartialEq)]
pub struct DecumulationTotals {
    pub effective_spending_total: Money,
    pub pension_total: Money,
    pub withdrawal_total: Money,
    pub return_total: Money,
    pub final_capital: Money,
    /// Prelievo medio annuo (totale / orizzonte).
    pub average_withdrawal: Money,
    /// Spesa effettiva media annua (totale / orizzonte).
    pub average_effective_spending: Money,
    /// Primo anno con capitale finale zero e scoperto positivo; assente
    /// se il capitale non si esaurisce entro l'orizzonte.
    pub depletion_year: Option<u32>,
    /// Anni in cui è scattata la soglia alta.
    pub guard_high_years: u32,
    /// Anni in cui è scattata la soglia bassa.
    pub guard_low_years: u32,
}

/// Confronto rendita vs capitale sullo stesso orizzonte.
#[derive(Debug, Clone, PartialEq)]
pub struct AnnuityComparison {
    /// Tasso di rendita fornito dall'utente.
    pub rate: Decimal,
    /// Rendita annua fissa (capitale iniziale · tasso, non rivalutata).
    pub annual_annuity: Money,
    /// Prelievo medio annuo del piano.
    pub average_withdrawal: Money,
    /// Spesa effettiva media annua del piano.
    pub average_effective_spending: Money,
    /// Capitale residuo a fine orizzonte con il piano (la rendita
    /// converte il capitale: zero per definizione del confronto).
    pub final_capital: Money,
    /// Anni coperti (piano: fino a esaurimento o fine orizzonte;
    /// rendita: tutto l'orizzonte, per definizione del confronto).
    pub years_covered: u32,
}

/// Esito del piano di decumulo.
#[derive(Debug, Clone, PartialEq)]
pub struct DecumulationReport {
    pub years: Vec<DecumulationYear>,
    pub totals: DecumulationTotals,
    /// Presente solo se l'utente ha fornito il tasso di rendita.
    pub annuity: Option<AnnuityComparison>,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
    /// Vero quando il capitale iniziale prelevabile è zero.
    pub empty: bool,
}

fn money_from(value: Decimal, base: Currency) -> Result<Money, PlanError> {
    Ok(Money::from_major(value, base, RoundingPolicy::HalfEven)?)
}

fn validate(params: &DecumulationParams) -> Result<(), PlanError> {
    if params.horizon_years == 0 || params.horizon_years > 100 {
        return Err(PlanError::Invalid(
            "l'orizzonte deve essere compreso fra 1 e 100 anni".into(),
        ));
    }
    if params.buckets.liquid.minor() < 0
        || params.buckets.invested.minor() < 0
        || params.buckets.pension.minor() < 0
    {
        return Err(PlanError::Invalid(
            "i comparti non possono essere negativi".into(),
        ));
    }
    if params.annual_expenses.minor() <= 0 {
        return Err(PlanError::Invalid(
            "la spesa annua desiderata deve essere positiva".into(),
        ));
    }
    if params.pension_monthly.minor() < 0 {
        return Err(PlanError::Invalid(
            "la pensione mensile non può essere negativa".into(),
        ));
    }
    if params.pension_monthly.minor() > 0 && params.pension_start_year.is_none() {
        return Err(PlanError::Invalid(
            "la pensione mensile è indicata ma manca l'anno di inizio".into(),
        ));
    }
    if let Some(start) = params.pension_start_year {
        if start == 0 {
            return Err(PlanError::Invalid(
                "l'anno di inizio della pensione deve essere almeno 1".into(),
            ));
        }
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
    if params.guard_low < Decimal::ZERO
        || params.guard_high > Decimal::ONE
        || params.guard_low >= params.guard_high
    {
        return Err(PlanError::Invalid(
            "le soglie di guardia devono essere comprese fra 0 % e 100 %, con la soglia bassa sotto la soglia alta".into(),
        ));
    }
    if params.cut < Decimal::ZERO
        || params.cut > Decimal::ONE
        || params.boost < Decimal::ZERO
        || params.boost > Decimal::ONE
    {
        return Err(PlanError::Invalid(
            "taglio e aumento di spesa devono essere compresi fra 0 % e 100 %".into(),
        ));
    }
    let mut seen = [false; 3];
    for bucket in params.order {
        let index = match bucket {
            Bucket::Liquid => 0,
            Bucket::Invested => 1,
            Bucket::Pension => 2,
        };
        if seen[index] {
            return Err(PlanError::Invalid(
                "l'ordine di prelievo deve contenere ogni comparto una sola volta".into(),
            ));
        }
        seen[index] = true;
    }
    if let Some(rate) = params.annuity_rate {
        if rate <= Decimal::ZERO || rate > Decimal::ONE {
            return Err(PlanError::Invalid(
                "il tasso di rendita deve essere compreso fra 0 % (escluso) e 100 %".into(),
            ));
        }
    }
    Ok(())
}

/// Piano di prelievo deterministico anno per anno (preparazione §2.2).
///
/// Ordine fissato delle operazioni per ogni anno: spesa obiettivo
/// (`S_0 · (1+i)^(t−1)`), soglia di guardia una sola volta per anno sul
/// tasso di prelievo, pensione rivalutata, bisogno, rendimento sui
/// comparti di inizio anno, prelievo nell'ordine scelto, capitale di
/// fine anno. Ogni importo prodotto è arrotondato half-even al centesimo
/// una sola volta; i Decimal intermedi non sono arrotondati.
pub fn plan_decumulation(params: &DecumulationParams) -> Result<DecumulationReport, PlanError> {
    validate(params)?;
    let base = params.base;
    let zero = Money::zero(base);
    let mut missing: Vec<String> = Vec::new();
    // E7 ed E8 valgono sempre: la pagina non deve lasciare intendere che
    // tasse o rendimenti differenziati siano qui.
    missing.push(DECUMULATION_NO_TAXES.to_string());
    missing.push(DECUMULATION_SINGLE_RETURN.to_string());
    if params.pension_monthly.minor() == 0 {
        missing.push(DECUMULATION_NO_PENSION.to_string());
    }
    if params.annuity_rate.is_none() {
        missing.push(DECUMULATION_NO_ANNUITY.to_string());
    }
    let initial_total = params.buckets.total()?;
    let empty = initial_total.minor() == 0;
    if empty {
        missing.push(DECUMULATION_EMPTY.to_string());
    }

    let mut balances = params.buckets.clone();
    // Fattore di inflazione cumulato `(1+i)^(t−1)`, aggiornato anno per
    // anno senza arrotondamenti intermedi (i Decimal non sono arrotondati:
    // si arrotonda solo l'importo prodotto, half-even al centesimo).
    let mut inflation_factor = Decimal::ONE;
    let one_plus_inflation = Decimal::ONE + params.inflation;
    let mut years: Vec<DecumulationYear> = Vec::with_capacity(params.horizon_years as usize);
    let mut totals_effective = zero;
    let mut totals_pension = zero;
    let mut totals_withdrawal = zero;
    let mut totals_return = zero;
    let mut depletion_year: Option<u32> = None;
    let mut guard_high_years = 0_u32;
    let mut guard_low_years = 0_u32;

    for year in 1..=params.horizon_years {
        let start = balances.total()?;
        let target_spending =
            money_from(params.annual_expenses.to_decimal() * inflation_factor, base)?;
        let withdrawal_rate = if start.minor() == 0 {
            None
        } else {
            Some(target_spending.to_decimal() / start.to_decimal())
        };
        let (guardrail, effective_spending) = match withdrawal_rate {
            Some(rate) if rate > params.guard_high => {
                guard_high_years += 1;
                (
                    Guardrail::High,
                    money_from(
                        target_spending.to_decimal() * (Decimal::ONE - params.cut),
                        base,
                    )?,
                )
            }
            Some(rate) if rate < params.guard_low => {
                guard_low_years += 1;
                (
                    Guardrail::Low,
                    money_from(
                        target_spending.to_decimal() * (Decimal::ONE + params.boost),
                        base,
                    )?,
                )
            }
            _ => (Guardrail::None, target_spending),
        };
        let pension = match params.pension_start_year {
            Some(start_year) if year >= start_year => money_from(
                params.pension_monthly.to_decimal() * Decimal::from(12) * inflation_factor,
                base,
            )?,
            _ => zero,
        };
        let need = if effective_spending.minor() > pension.minor() {
            effective_spending.checked_sub(pension)?
        } else {
            zero
        };
        // Rendimento per comparto sul saldo di inizio anno, poi prelievo.
        let mut grown = BucketAmounts {
            liquid: zero,
            invested: zero,
            pension: zero,
        };
        let mut total_return = zero;
        for bucket in [Bucket::Liquid, Bucket::Invested, Bucket::Pension] {
            let balance = balances.get(bucket);
            let gain = money_from(balance.to_decimal() * params.net_return, base)?;
            total_return = total_return.checked_add(gain)?;
            grown.set(bucket, balance.checked_add(gain)?);
        }
        let grown_total = grown.total()?;
        let withdrawal = if need.minor() < grown_total.minor() {
            need
        } else {
            grown_total
        };
        let mut remaining = withdrawal;
        let mut withdrawal_by_bucket = BucketAmounts {
            liquid: zero,
            invested: zero,
            pension: zero,
        };
        for bucket in params.order {
            let available = grown.get(bucket);
            let take = if remaining.minor() < available.minor() {
                remaining
            } else {
                available
            };
            withdrawal_by_bucket.set(bucket, take);
            grown.set(bucket, available.checked_sub(take)?);
            remaining = remaining.checked_sub(take)?;
        }
        let shortfall = need.checked_sub(withdrawal)?;
        let end = grown.total()?;
        if end.minor() == 0 && shortfall.minor() > 0 && depletion_year.is_none() {
            depletion_year = Some(year);
        }
        totals_effective = totals_effective.checked_add(effective_spending)?;
        totals_pension = totals_pension.checked_add(pension)?;
        totals_withdrawal = totals_withdrawal.checked_add(withdrawal)?;
        totals_return = totals_return.checked_add(total_return)?;
        balances = grown.clone();
        years.push(DecumulationYear {
            year,
            age: params.current_age.map(|age| age + year - 1),
            start,
            target_spending,
            withdrawal_rate,
            guardrail,
            effective_spending,
            pension,
            need,
            total_return,
            withdrawal,
            withdrawal_by_bucket,
            end,
            end_by_bucket: grown,
            shortfall,
        });
        inflation_factor *= one_plus_inflation;
    }

    let horizon = Decimal::from(params.horizon_years);
    let average_withdrawal = money_from(totals_withdrawal.to_decimal() / horizon, base)?;
    let average_effective_spending = money_from(totals_effective.to_decimal() / horizon, base)?;
    let final_capital = years.last().map(|year| year.end).unwrap_or(zero);
    let annuity = match params.annuity_rate {
        // L'annuità è calcolata dal capitale iniziale: se il capitale è
        // zero l'importo è zero e il confronto resta aritmeticamente valido.
        Some(rate) => Some(AnnuityComparison {
            rate,
            annual_annuity: money_from(initial_total.to_decimal() * rate, base)?,
            average_withdrawal,
            average_effective_spending,
            final_capital,
            years_covered: params.horizon_years,
        }),
        None => None,
    };
    Ok(DecumulationReport {
        years,
        totals: DecumulationTotals {
            effective_spending_total: totals_effective,
            pension_total: totals_pension,
            withdrawal_total: totals_withdrawal,
            return_total: totals_return,
            final_capital,
            average_withdrawal,
            average_effective_spending,
            depletion_year,
            guard_high_years,
            guard_low_years,
        },
        annuity,
        rule: DECUMULATION_RULE,
        missing,
        empty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::str::FromStr;

    fn money(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn buckets(liquid: i64, invested: i64, pension: i64) -> BucketAmounts {
        BucketAmounts {
            liquid: money(liquid),
            invested: money(invested),
            pension: money(pension),
        }
    }

    fn params_a() -> DecumulationParams {
        DecumulationParams {
            buckets: buckets(3_000_000, 24_000_000, 3_000_000),
            annual_expenses: money(2_400_000),
            pension_monthly: money(150_000),
            pension_start_year: Some(6),
            net_return: Decimal::from_str("0.04").unwrap(),
            inflation: Decimal::from_str("0.02").unwrap(),
            horizon_years: 30,
            guard_high: Decimal::from_str("0.06").unwrap(),
            guard_low: Decimal::from_str("0.03").unwrap(),
            cut: Decimal::from_str("0.10").unwrap(),
            boost: Decimal::from_str("0.10").unwrap(),
            order: [Bucket::Liquid, Bucket::Invested, Bucket::Pension],
            annuity_rate: Some(Decimal::from_str("0.05").unwrap()),
            current_age: None,
            base: Currency::EUR,
        }
    }

    fn rate4(year: &DecumulationYear) -> Option<Decimal> {
        year.withdrawal_rate.map(|rate| rate.round_dp(4))
    }

    #[test]
    fn decumulation_matches_golden_a() {
        let report = plan_decumulation(&params_a()).unwrap();
        assert!(!report.empty);
        assert_eq!(report.years.len(), 30);
        assert_eq!(report.totals.depletion_year, None);
        assert_eq!(report.totals.guard_high_years, 30);
        assert_eq!(report.totals.guard_low_years, 0);
        // Anni 1–6 e 30 del golden §3.1 (verificati in Python, Decimal).
        let expected = [
            // anno, inizio, obiettivo, tasso(4 dec), guardrail, effettiva,
            // pensione, bisogno, rendimento, prelievo, fine, scoperto
            (
                1,
                30_000_000,
                2_400_000,
                Decimal::new(8, 2),
                Guardrail::High,
                2_160_000,
                0,
                2_160_000,
                1_200_000,
                2_160_000,
                29_040_000,
                0,
            ),
            (
                2,
                29_040_000,
                2_448_000,
                Decimal::new(843, 4),
                Guardrail::High,
                2_203_200,
                0,
                2_203_200,
                1_161_600,
                2_203_200,
                27_998_400,
                0,
            ),
            (
                3,
                27_998_400,
                2_496_960,
                Decimal::new(892, 4),
                Guardrail::High,
                2_247_264,
                0,
                2_247_264,
                1_119_936,
                2_247_264,
                26_871_072,
                0,
            ),
            (
                4,
                26_871_072,
                2_546_899,
                Decimal::new(948, 4),
                Guardrail::High,
                2_292_209,
                0,
                2_292_209,
                1_074_843,
                2_292_209,
                25_653_706,
                0,
            ),
            (
                5,
                25_653_706,
                2_597_837,
                Decimal::new(1013, 4),
                Guardrail::High,
                2_338_053,
                0,
                2_338_053,
                1_026_148,
                2_338_053,
                24_341_801,
                0,
            ),
            (
                6,
                24_341_801,
                2_649_794,
                Decimal::new(1089, 4),
                Guardrail::High,
                2_384_815,
                1_987_345,
                397_470,
                973_672,
                397_470,
                24_918_003,
                0,
            ),
            (
                30,
                43_418_935,
                4_262_027,
                Decimal::new(982, 4),
                Guardrail::High,
                3_835_824,
                3_196_520,
                639_304,
                1_736_757,
                639_304,
                44_516_388,
                0,
            ),
        ];
        for (year, start, target, rate, guard, eff, pen, need, ret, wd, end, short) in expected {
            let row = &report.years[(year - 1) as usize];
            assert_eq!(row.year, year);
            assert_eq!(row.start.minor(), start, "anno {year}: inizio");
            assert_eq!(
                row.target_spending.minor(),
                target,
                "anno {year}: obiettivo"
            );
            assert_eq!(rate4(row), Some(rate), "anno {year}: tasso");
            assert_eq!(row.guardrail, guard, "anno {year}: guardrail");
            assert_eq!(
                row.effective_spending.minor(),
                eff,
                "anno {year}: effettiva"
            );
            assert_eq!(row.pension.minor(), pen, "anno {year}: pensione");
            assert_eq!(row.need.minor(), need, "anno {year}: bisogno");
            assert_eq!(row.total_return.minor(), ret, "anno {year}: rendimento");
            assert_eq!(row.withdrawal.minor(), wd, "anno {year}: prelievo");
            assert_eq!(row.end.minor(), end, "anno {year}: fine");
            assert_eq!(row.shortfall.minor(), short, "anno {year}: scoperto");
        }
        // Prelievi per comparto: anno 1 tutto dalla liquidità, anno 2
        // liquidità esaurita poi investimenti, anno 30 solo investimenti.
        let first = &report.years[0];
        assert_eq!(first.withdrawal_by_bucket.liquid.minor(), 2_160_000);
        assert_eq!(first.withdrawal_by_bucket.invested.minor(), 0);
        assert_eq!(first.withdrawal_by_bucket.pension.minor(), 0);
        assert_eq!(first.end_by_bucket.liquid.minor(), 960_000);
        assert_eq!(first.end_by_bucket.invested.minor(), 24_960_000);
        assert_eq!(first.end_by_bucket.pension.minor(), 3_120_000);
        let second = &report.years[1];
        assert_eq!(second.withdrawal_by_bucket.liquid.minor(), 998_400);
        assert_eq!(second.withdrawal_by_bucket.invested.minor(), 1_204_800);
        let last = &report.years[29];
        assert_eq!(last.withdrawal_by_bucket.invested.minor(), 639_304);
        assert_eq!(last.end_by_bucket.liquid.minor(), 0);
        assert_eq!(last.end_by_bucket.invested.minor(), 34_786_199);
        assert_eq!(last.end_by_bucket.pension.minor(), 9_730_189);
        // Totali del golden §3.1.
        let totals = &report.totals;
        assert_eq!(totals.effective_spending_total.minor(), 87_627_049);
        assert_eq!(totals.pension_total.minor(), 63_655_270);
        assert_eq!(totals.withdrawal_total.minor(), 23_971_779);
        assert_eq!(totals.return_total.minor(), 38_488_167);
        assert_eq!(totals.final_capital.minor(), 44_516_388);
        assert_eq!(totals.average_withdrawal.minor(), 799_059);
        assert_eq!(totals.average_effective_spending.minor(), 2_920_902);
        // Rendita vs capitale (tasso utente 5 %): rendita fissa 15.000 €.
        let annuity = report.annuity.as_ref().unwrap();
        assert_eq!(annuity.rate, Decimal::from_str("0.05").unwrap());
        assert_eq!(annuity.annual_annuity.minor(), 1_500_000);
        assert_eq!(annuity.average_withdrawal.minor(), 799_059);
        assert_eq!(annuity.final_capital.minor(), 44_516_388);
        assert_eq!(annuity.years_covered, 30);
        assert!(report.rule.contains("soglie di guardia"));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Tasse sui prelievi")));
    }

    #[test]
    fn decumulation_matches_golden_b_low_guardrail() {
        let mut params = params_a();
        params.buckets = buckets(20_000_000, 30_000_000, 10_000_000);
        params.annual_expenses = money(1_200_000);
        params.pension_monthly = money(0);
        params.pension_start_year = None;
        params.horizon_years = 3;
        params.annuity_rate = None;
        let report = plan_decumulation(&params).unwrap();
        assert_eq!(report.years.len(), 3);
        assert!(report.annuity.is_none());
        let expected = [
            (
                1,
                60_000_000,
                1_200_000,
                Decimal::new(2, 2),
                1_320_000,
                61_080_000,
            ),
            (
                2,
                61_080_000,
                1_224_000,
                Decimal::new(200, 4),
                1_346_400,
                62_176_800,
            ),
            (
                3,
                62_176_800,
                1_248_480,
                Decimal::new(201, 4),
                1_373_328,
                63_290_544,
            ),
        ];
        for (year, start, target, rate, eff, end) in expected {
            let row = &report.years[(year - 1) as usize];
            assert_eq!(row.guardrail, Guardrail::Low, "anno {year}");
            assert_eq!(row.start.minor(), start, "anno {year}");
            assert_eq!(row.target_spending.minor(), target, "anno {year}");
            assert_eq!(rate4(row), Some(rate), "anno {year}");
            assert_eq!(row.effective_spending.minor(), eff, "anno {year}");
            assert_eq!(row.end.minor(), end, "anno {year}");
        }
        assert_eq!(report.totals.guard_low_years, 3);
        assert_eq!(report.totals.guard_high_years, 0);
        assert_eq!(report.totals.depletion_year, None);
    }

    #[test]
    fn decumulation_matches_golden_c_depletion_year_10() {
        let mut params = params_a();
        params.buckets = buckets(2_000_000, 16_000_000, 2_000_000);
        params.annual_expenses = money(2_400_000);
        params.pension_monthly = money(0);
        params.pension_start_year = None;
        params.net_return = Decimal::from_str("0.02").unwrap();
        params.horizon_years = 30;
        params.annuity_rate = None;
        let report = plan_decumulation(&params).unwrap();
        assert_eq!(report.totals.depletion_year, Some(10));
        let ninth = &report.years[8];
        assert_eq!(ninth.end.minor(), 1_124_791);
        assert_eq!(ninth.withdrawal_by_bucket.invested.minor(), 1_265_393);
        assert_eq!(ninth.withdrawal_by_bucket.pension.minor(), 1_265_392);
        let tenth = &report.years[9];
        assert_eq!(tenth.start.minor(), 1_124_791);
        assert_eq!(tenth.effective_spending.minor(), 2_581_400);
        assert_eq!(tenth.total_return.minor(), 22_496);
        assert_eq!(tenth.withdrawal.minor(), 1_147_287);
        assert_eq!(tenth.end.minor(), 0);
        assert_eq!(tenth.shortfall.minor(), 1_434_113);
        let eleventh = &report.years[10];
        assert_eq!(eleventh.start.minor(), 0);
        assert_eq!(eleventh.withdrawal_rate, None);
        assert_eq!(eleventh.guardrail, Guardrail::None);
        assert_eq!(eleventh.effective_spending.minor(), 2_925_587);
        assert_eq!(eleventh.withdrawal.minor(), 0);
        assert_eq!(eleventh.shortfall.minor(), 2_925_587);
        // Dopo l'esaurimento il piano continua fino a fine orizzonte.
        assert_eq!(report.years.len(), 30);
        assert_eq!(report.years[29].end.minor(), 0);
    }

    #[test]
    fn empty_capital_has_no_withdrawal_and_full_shortfall() {
        let mut params = params_a();
        params.buckets = buckets(0, 0, 0);
        params.pension_monthly = money(0);
        params.pension_start_year = None;
        params.horizon_years = 5;
        let report = plan_decumulation(&params).unwrap();
        assert!(report.empty);
        assert_eq!(report.totals.depletion_year, Some(1));
        assert_eq!(report.totals.final_capital.minor(), 0);
        assert_eq!(report.totals.withdrawal_total.minor(), 0);
        let first = &report.years[0];
        assert_eq!(first.withdrawal_rate, None);
        assert_eq!(first.shortfall.minor(), first.need.minor());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(DECUMULATION_EMPTY)));
    }

    #[test]
    fn pension_covering_all_spending_has_no_withdrawal() {
        let mut params = params_a();
        params.pension_monthly = money(5_000_000);
        params.pension_start_year = Some(1);
        params.horizon_years = 3;
        let report = plan_decumulation(&params).unwrap();
        assert_eq!(report.totals.withdrawal_total.minor(), 0);
        // Pensione 50.000 €/mese: anno 1 600.000,00 €, anno 2 612.000,00 €,
        // anno 3 624.240,00 € (rivalutazione 2 %): totale 1.836.240,00 €.
        assert_eq!(report.totals.pension_total.minor(), 183_624_000);
        for year in &report.years {
            assert_eq!(year.need.minor(), 0);
            assert_eq!(year.withdrawal.minor(), 0);
        }
        assert_eq!(report.totals.depletion_year, None);
    }

    #[test]
    fn pension_starting_after_horizon_is_never_applied() {
        let mut params = params_a();
        params.pension_start_year = Some(31);
        params.horizon_years = 30;
        let report = plan_decumulation(&params).unwrap();
        assert_eq!(report.totals.pension_total.minor(), 0);
        for year in &report.years {
            assert_eq!(year.pension.minor(), 0);
        }
    }

    #[test]
    fn withdrawal_order_changes_buckets_not_total() {
        let mut params = params_a();
        params.horizon_years = 5;
        let base = plan_decumulation(&params).unwrap();
        for order in [
            [Bucket::Pension, Bucket::Invested, Bucket::Liquid],
            [Bucket::Invested, Bucket::Pension, Bucket::Liquid],
        ] {
            let mut other = params.clone();
            other.order = order;
            let report = plan_decumulation(&other).unwrap();
            // Il rendimento è arrotondato half-even per comparto: ordini
            // diversi cambiano i saldi dei comparti e il totale può
            // differire al massimo di un centesimo per anno di piano.
            for (a, b) in base.years.iter().zip(report.years.iter()) {
                assert!(
                    (a.withdrawal.minor() - b.withdrawal.minor()).abs() <= 5,
                    "prelievo anno {}: {} contro {}",
                    a.year,
                    a.withdrawal.minor(),
                    b.withdrawal.minor()
                );
                assert!(
                    (a.end.minor() - b.end.minor()).abs() <= 5,
                    "fine anno {}: {} contro {}",
                    a.year,
                    a.end.minor(),
                    b.end.minor()
                );
            }
            assert!(
                (base.totals.withdrawal_total.minor() - report.totals.withdrawal_total.minor())
                    .abs()
                    <= 5
            );
            // Nell'anno 1 l'intero prelievo viene dal primo comparto
            // dell'ordine (il bisogno è minore del suo saldo cresciuto).
            let first_bucket = order[0];
            let first_take = report.years[0].withdrawal_by_bucket.get(first_bucket);
            assert_eq!(first_take.minor(), 2_160_000);
            for other_bucket in [Bucket::Liquid, Bucket::Invested, Bucket::Pension] {
                if other_bucket != first_bucket {
                    assert_eq!(
                        report.years[0]
                            .withdrawal_by_bucket
                            .get(other_bucket)
                            .minor(),
                        0
                    );
                }
            }
        }
    }

    #[test]
    fn invalid_params_are_rejected() {
        let mut params = params_a();
        params.horizon_years = 0;
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.horizon_years = 101;
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.guard_low = Decimal::from_str("0.06").unwrap();
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.cut = Decimal::from_str("1.01").unwrap();
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.buckets = buckets(-1, 0, 0);
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.annual_expenses = money(0);
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.pension_start_year = None;
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.pension_start_year = Some(0);
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.annuity_rate = Some(Decimal::ZERO);
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.order = [Bucket::Liquid, Bucket::Liquid, Bucket::Pension];
        assert!(plan_decumulation(&params).is_err());
        let mut params = params_a();
        params.net_return = Decimal::from_str("-1.00").unwrap();
        assert!(plan_decumulation(&params).is_err());
    }

    proptest! {
        /// Invarianti per qualunque piano valido: fine anno = inizio +
        /// rendimento − prelievo; somma dei comparti = capitale; prelievo
        /// ≤ bisogno; scoperto = bisogno − prelievo; se il capitale finale
        /// è positivo lo scoperto è zero; i totali sono la somma degli anni.
        #[test]
        fn decumulation_invariants_hold_for_any_params(
            liquid in 0i64..2_000_000,
            invested in 0i64..2_000_000,
            pension in 0i64..2_000_000,
            expenses in 100_000i64..5_000_000,
            net_return in prop::sample::select(vec![
                Decimal::from_str("0").unwrap(),
                Decimal::from_str("0.02").unwrap(),
                Decimal::from_str("0.04").unwrap(),
                Decimal::from_str("-0.01").unwrap(),
            ]),
            inflation in prop::sample::select(vec![
                Decimal::from_str("0").unwrap(),
                Decimal::from_str("0.02").unwrap(),
            ]),
            horizon in 1u32..=10,
        ) {
            let params = DecumulationParams {
                buckets: buckets(liquid, invested, pension),
                annual_expenses: money(expenses),
                pension_monthly: money(0),
                pension_start_year: None,
                net_return,
                inflation,
                horizon_years: horizon,
                guard_high: Decimal::from_str("0.06").unwrap(),
                guard_low: Decimal::from_str("0.03").unwrap(),
                cut: Decimal::from_str("0.10").unwrap(),
                boost: Decimal::from_str("0.10").unwrap(),
                order: [Bucket::Liquid, Bucket::Invested, Bucket::Pension],
                annuity_rate: None,
                current_age: None,
                base: Currency::EUR,
            };
            let report = plan_decumulation(&params).unwrap();
            prop_assert_eq!(report.years.len() as u32, horizon);
            let mut sum_eff = 0i64;
            let mut sum_wd = 0i64;
            let mut sum_ret = 0i64;
            for year in &report.years {
                prop_assert_eq!(
                    year.end.minor(),
                    year.start.minor() + year.total_return.minor() - year.withdrawal.minor()
                );
                prop_assert_eq!(
                    year.end_by_bucket.liquid.minor()
                        + year.end_by_bucket.invested.minor()
                        + year.end_by_bucket.pension.minor(),
                    year.end.minor()
                );
                prop_assert_eq!(
                    year.withdrawal_by_bucket.liquid.minor()
                        + year.withdrawal_by_bucket.invested.minor()
                        + year.withdrawal_by_bucket.pension.minor(),
                    year.withdrawal.minor()
                );
                prop_assert!(year.withdrawal.minor() <= year.need.minor());
                prop_assert_eq!(
                    year.shortfall.minor(),
                    year.need.minor() - year.withdrawal.minor()
                );
                if year.end.minor() > 0 {
                    prop_assert_eq!(year.shortfall.minor(), 0);
                }
                sum_eff += year.effective_spending.minor();
                sum_wd += year.withdrawal.minor();
                sum_ret += year.total_return.minor();
            }
            prop_assert_eq!(report.totals.effective_spending_total.minor(), sum_eff);
            prop_assert_eq!(report.totals.withdrawal_total.minor(), sum_wd);
            prop_assert_eq!(report.totals.return_total.minor(), sum_ret);
            prop_assert_eq!(
                report.totals.final_capital.minor(),
                report.years.last().unwrap().end.minor()
            );
        }
    }
}
