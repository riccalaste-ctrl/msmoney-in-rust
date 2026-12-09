//! Mutui e debiti: simulatore (PIA-7, DOMAIN §10.3).
//!
//! Confronto deterministico fra scenari sullo stesso debito e sulla
//! stessa data: non fare nulla, estinguere una parte o tutto il residuo,
//! surrogare con un nuovo tasso e una nuova durata, cambiare il tasso,
//! investire l'importo invece di estinguerlo. Il motore **non ricalcola
//! l'ammortamento**: dispone gli esiti di `amortize`,
//! `plan_with_fixed_payment` e `debt_position` (§10.1, §18), come
//! `debts.rs` (PAT-6) dispone `debt_position`.
//!
//! Tutti gli importi sono `Money` (unità minori, arrotondamento half-even
//! una sola volta sul risultato, mai sui passaggi intermedi); tassi e
//! percentuali sono `Decimal`, mai `f64` (AGENTS.md §2.5). Il confronto
//! «investire» usa un rendimento netto atteso annuo inserito dall'utente
//! (default 4,00 %, stessa convenzione di PIA-6): è un'assunzione, non
//! una stima di mercato, e non si riusa il valore `f64` di FIRE.
//!
//! Decisioni sulle ambiguità E1–E8 (preparazione §4), prese al checkout:
//! - E1 (quale debito): un solo debito alla volta, quello scelto (default
//!   il primo non estinto, come `Api::debts`). Gli altri debiti non
//!   entrano nel confronto e sono dichiarati in `missing` dall'API, che
//!   conosce tutti i prestiti; il motore vede solo il piano scelto.
//! - E2 (costi di surroga): un solo importo unico inserito dall'utente,
//!   senza scomposizione; il motore non calcola nessuna voce di costo
//!   (nessuna regola in `rules/` per la surroga). Default 0,00 €: a
//!   costi zero il pareggio è al mese 1 (con risparmio mensile positivo).
//! - E3 (tasse e penali): fuori v1, dichiarate in `missing` e nella
//!   regola, con `TODO(verifica-commercialista)`; risparmio e guadagno
//!   sono lordi di tasse e penali. Nessuna voce può entrare in v1 senza
//!   una regola versionata in `rules/` con fonte e data.
//! - E4 (tasso variabile futuro): un singolo TAN inserito dall'utente
//!   applicato da subito con `amortize` sul residuo; nessuna previsione
//!   né serie di reset futuri, nessun nome di indici o marchi terzi.
//! - E5 (rendimento atteso): default 4,00 %, modificabile, dichiarato a
//!   margine come ipotesi. In v1 si investe solo l'importo unico `X`;
//!   la differenza di rata risparmiata non viene investita.
//! - E6 (residuo a 0 rate pagate e prestito estinto): il residuo è
//!   ricavato da `debt_position`, che gestisce `paid = 0` (residuo =
//!   capitale intero); `AmortizationPlan::balance_after(0)` restituisce
//!   zero (nessuna riga con `index == 0`) e **non** viene usato per il
//!   residuo — è un reperto documentato qui, non corretto di nascosto.
//!   Il debito estinto (residuo zero) non produce scenari: il confronto
//!   torna `empty = true` e l'API lo dichiara.
//! - E7 (confronto con durate diverse): il confronto principale è sui
//!   **totali** (`totale ancora da pagare` = capitale residuo +
//!   interessi residui + costi dove applicabili), mai sulla sola rata
//!   mensile; gli «anni guadagnati» si dichiarano solo per la durata
//!   più corta. Il risparmio di uno scenario è `totale base − totale
//!   scenario` (negativo = più caro della base).
//! - E8 (archivio vuoto / debito estinto): come PAT-6, stato vuoto con
//!   un solo messaggio se non ci sono debiti; se il debito scelto è
//!   estinto, il confronto è vuoto e l'API lo dichiara invece di una
//!   tabella a zero.

use chrono::{Months, NaiveDate};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;

use crate::{
    amortize, debt_position, plan_with_fixed_payment, AmortizationPlan, DebtPosition,
    EarlyRepayment, PlanError,
};

/// Regola della pagina, da mostrare a margine (preparazione §2.4).
pub const MORTGAGE_RULE: &str = "Confronto deterministico fra scenari sullo stesso debito e sulla stessa data: non fare nulla, estinguere una parte o tutto il residuo, surrogare con un nuovo tasso e una nuova durata, cambiare il tasso, investire l'importo invece di estinguerlo. Ogni scenario ricalcola il piano di ammortamento alla francese con le stesse regole della pagina Debiti e prestiti. I costi di surroga sono quelli inseriti da te: il confronto li sottrae dal risparmio. Il rendimento atteso è un'ipotesi tua, non una previsione di mercato. Tasse e penali non calcolate in questa versione.";

pub const MORTGAGE_EMPTY: &str =
    "Nessun debito da confrontare: il debito scelto è estinto oppure non ci sono debiti in archivio.";

pub const MORTGAGE_NO_SUBROGATION: &str = "Surroga non simulata: inserire il nuovo TAN di surroga.";

pub const MORTGAGE_NO_RESET: &str = "Tasso variabile non simulato: inserire il nuovo TAN.";

pub const MORTGAGE_NO_TAXES: &str = "Tasse e penali non calcolate in questa versione: penale di estinzione, imposta sostitutiva sulla surroga e tassazione del guadagno dell'investimento sono escluse; risparmio e guadagno sono lordi di tasse e penali.";

pub const MORTGAGE_RETURN_ASSUMPTION: &str =
    "Il rendimento atteso è un'ipotesi inserita da te, non una previsione di mercato: nessun rischio e nessuna volatilità sono modellati.";

pub const MORTGAGE_RATE_DIFF_NOT_INVESTED: &str =
    "La differenza di rata risparmiata non viene investita in questa versione: il confronto «investire» riguarda solo l'importo unico da estinguere.";

/// Tipo di scenario del confronto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioKind {
    Base,
    PartialPrepay,
    FullPrepay,
    Subrogation,
    RateReset,
}

/// Uno scenario del confronto: rata, mesi, interessi residui, totale
/// ancora da pagare, risparmio rispetto alla base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MortgageScenario {
    pub kind: ScenarioKind,
    pub payment: Money,
    pub months: u32,
    /// Interessi residui del nuovo piano (zero per l'estinzione totale).
    pub interest_remaining: Money,
    /// Capitale residuo + interessi residui + costi dove applicabili
    /// (per l'estinzione totale: il solo residuo, da versare subito).
    pub total_due: Money,
    /// Totale base − totale scenario (negativo = più caro della base).
    pub saving: Money,
    /// Mesi risparmiati rispetto alla durata residua (solo durata più
    /// corta ed estinzione totale).
    pub months_saved: u32,
    /// Primo mese in cui il risparmio mensile copre i costi (solo
    /// surroga con risparmio mensile positivo; 1 a costi zero).
    pub breakeven_month: Option<u32>,
    /// Rata nuova meno rata della base.
    pub payment_delta: Money,
}

/// Esito aritmetico del confronto «estinguere vs investire».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvestOutcome {
    /// Il guadagno ipotizzato supera il risparmio dell'estinzione.
    Invest,
    /// Il risparmio dell'estinzione supera il guadagno ipotizzato.
    Repay,
    /// Guadagno e risparmio coincidono al centesimo.
    Equal,
}

/// Confronto «estinguere vs investire» sull'importo unico `X`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvestComparison {
    pub amount: Money,
    pub future_value: Money,
    pub gain: Money,
    /// Risparmio dell'estinzione parziale nella modalità scelta.
    pub prepay_saving: Money,
    pub outcome: InvestOutcome,
}

/// Parametri del confronto. Tutti i tassi sono frazioni decimali
/// (0,032 = 3,2 %); l'importo da estinguere zero disattiva gli scenari
/// di estinzione e il confronto «investire».
pub struct MortgageCompareParams<'a> {
    pub plan: &'a AmortizationPlan,
    pub as_of: NaiveDate,
    pub prepay_amount: Money,
    pub prepay_mode: EarlyRepayment,
    pub subrogation_rate: Option<Decimal>,
    pub subrogation_months: Option<u32>,
    pub subrogation_costs: Money,
    pub new_rate: Option<Decimal>,
    pub expected_return: Decimal,
    pub base: Currency,
}

/// Confronto fra scenari. `scenarios` è in ordine fisso: base,
/// estinzione parziale, estinzione totale, surroga, tasso variabile
/// (solo gli attivi). «Investire» non è uno scenario di piano (non ha
/// rata né mesi): è un confronto separato in `invest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MortgageComparison {
    pub position: DebtPosition,
    pub scenarios: Vec<MortgageScenario>,
    pub invest: Option<InvestComparison>,
    pub empty: bool,
}

fn money_from(value: Decimal, base: Currency) -> Result<Money, PlanError> {
    Ok(Money::from_major(value, base, RoundingPolicy::HalfEven)?)
}

fn zero(base: Currency) -> Money {
    Money::zero(base)
}

/// Valore futuro con capitalizzazione mensile: `X · (1 + r/12)^mesi`,
/// fattore per moltiplicazioni decimali (stessa tecnica di
/// `payment_for`), arrotondamento half-even solo sul valore finale.
fn future_value(amount: Money, annual_return: Decimal, months: u32) -> Result<Money, PlanError> {
    let monthly = annual_return / Decimal::from(12);
    let mut factor = Decimal::ONE;
    for _ in 0..months {
        factor *= Decimal::ONE + monthly;
    }
    money_from(amount.to_decimal() * factor, amount.currency())
}

/// Primo mese `m` tale che `m · risparmio mensile ≥ costi`; minimo 1.
/// `None` se il risparmio mensile non è positivo.
fn breakeven_month(costs: Money, monthly_saving: Money) -> Option<u32> {
    if monthly_saving.minor() <= 0 {
        return None;
    }
    // Divisione intera con arrotondamento per eccesso (i64: niente
    // `div_ceil`, non stabile sulla toolchain minima).
    let months = (costs.minor() + monthly_saving.minor() - 1) / monthly_saving.minor();
    Some(months.max(1) as u32)
}

/// Bozza di scenario: i campi del confronto tranne il risparmio, che
/// è sempre `totale base − totale scenario` (E7).
struct ScenarioDraft {
    kind: ScenarioKind,
    payment: Money,
    months: u32,
    interest_remaining: Money,
    total_due: Money,
    months_saved: u32,
    breakeven_month: Option<u32>,
    payment_delta: Money,
}

fn scenario(draft: ScenarioDraft, base_total: Money) -> Result<MortgageScenario, PlanError> {
    Ok(MortgageScenario {
        kind: draft.kind,
        payment: draft.payment,
        months: draft.months,
        interest_remaining: draft.interest_remaining,
        total_due: draft.total_due,
        saving: base_total.checked_sub(draft.total_due)?,
        months_saved: draft.months_saved,
        breakeven_month: draft.breakeven_month,
        payment_delta: draft.payment_delta,
    })
}

/// Confronto deterministico fra scenari sullo stesso debito.
pub fn compare_mortgage(params: &MortgageCompareParams) -> Result<MortgageComparison, PlanError> {
    let base = params.base;
    let plan = params.plan;
    if params.prepay_amount.minor() < 0 {
        return Err(PlanError::Invalid(
            "l'importo da estinguere non può essere negativo".into(),
        ));
    }
    if params.subrogation_costs.minor() < 0 {
        return Err(PlanError::Invalid(
            "i costi di surroga non possono essere negativi".into(),
        ));
    }
    if let Some(months) = params.subrogation_months {
        if months == 0 || months > 1200 {
            return Err(PlanError::Invalid(
                "la nuova durata di surroga deve essere fra 1 e 1200 mesi".into(),
            ));
        }
    }
    for rate in params.subrogation_rate.into_iter().chain(params.new_rate) {
        if rate <= Decimal::ZERO || rate > Decimal::ONE {
            return Err(PlanError::Invalid(
                "il nuovo tasso deve essere tra zero e 100 per cento".into(),
            ));
        }
    }
    if params.expected_return <= Decimal::from(-1) || params.expected_return > Decimal::ONE {
        return Err(PlanError::Invalid(
            "il rendimento atteso deve essere maggiore di -100% e al massimo 100%".into(),
        ));
    }

    let position = debt_position(plan, params.as_of)?;
    if position.closed {
        return Ok(MortgageComparison {
            position,
            scenarios: Vec::new(),
            invest: None,
            empty: true,
        });
    }
    let paid = position.paid;
    let remaining = position.remaining;
    let outstanding = position.outstanding;
    let interest_remaining = position.interest_remaining;
    if params.prepay_amount.minor() >= outstanding.minor() && params.prepay_amount.minor() > 0 {
        return Err(PlanError::Invalid(
            "l'estinzione parziale deve essere minore del residuo".into(),
        ));
    }

    // Prima rata del piano: la data di ripartenza è prima rata + rate pagate.
    let start = plan
        .rows
        .first()
        .map(|row| row.due_on)
        .unwrap_or(params.as_of);
    let restart = start.checked_add_months(Months::new(paid)).unwrap_or(start);

    let base_total = outstanding.checked_add(interest_remaining)?;
    let mut scenarios = Vec::new();
    scenarios.push(scenario(
        ScenarioDraft {
            kind: ScenarioKind::Base,
            payment: plan.payment,
            months: remaining,
            interest_remaining,
            total_due: base_total,
            months_saved: 0,
            breakeven_month: None,
            payment_delta: zero(base),
        },
        base_total,
    )?);

    // Estinzione parziale (stesso residuo di `debt_position`, mai
    // `balance_after(0)`: vedere E6).
    let mut partial_saving: Option<Money> = None;
    if params.prepay_amount.minor() > 0 {
        let reduced = outstanding.checked_sub(params.prepay_amount)?;
        let (payment, months, interest_after) = match params.prepay_mode {
            EarlyRepayment::ReduceDuration => {
                let next =
                    plan_with_fixed_payment(reduced, plan.annual_rate, plan.payment, restart)?;
                (plan.payment, next.months, next.total_interest)
            }
            EarlyRepayment::ReducePayment => {
                let next = amortize(reduced, plan.annual_rate, remaining, restart)?;
                (next.payment, remaining, next.total_interest)
            }
        };
        let months_saved = remaining.saturating_sub(months);
        let total_due = outstanding.checked_add(interest_after)?;
        let payment_delta = payment.checked_sub(plan.payment)?;
        let made = scenario(
            ScenarioDraft {
                kind: ScenarioKind::PartialPrepay,
                payment,
                months,
                interest_remaining: interest_after,
                total_due,
                months_saved,
                breakeven_month: None,
                payment_delta,
            },
            base_total,
        )?;
        partial_saving = Some(made.saving);
        scenarios.push(made);

        // Estinzione totale: si versa il residuo, interessi dopo zero.
        scenarios.push(scenario(
            ScenarioDraft {
                kind: ScenarioKind::FullPrepay,
                payment: zero(base),
                months: 0,
                interest_remaining: zero(base),
                total_due: outstanding,
                months_saved: remaining,
                breakeven_month: None,
                payment_delta: zero(base).checked_sub(plan.payment)?,
            },
            base_total,
        )?);
    }

    // Surroga: nuovo piano sul residuo, nuova durata (default: residua).
    if let Some(rate) = params.subrogation_rate {
        let months_s = params.subrogation_months.unwrap_or(remaining);
        let next = amortize(outstanding, rate, months_s, restart)?;
        let total_due = outstanding
            .checked_add(next.total_interest)?
            .checked_add(params.subrogation_costs)?;
        let monthly_saving = plan.payment.checked_sub(next.payment)?;
        scenarios.push(scenario(
            ScenarioDraft {
                kind: ScenarioKind::Subrogation,
                payment: next.payment,
                months: months_s,
                interest_remaining: next.total_interest,
                total_due,
                months_saved: 0,
                breakeven_month: breakeven_month(params.subrogation_costs, monthly_saving),
                payment_delta: next.payment.checked_sub(plan.payment)?,
            },
            base_total,
        )?);
    }

    // Tasso variabile: singolo TAN da subito, stessa durata residua.
    if let Some(rate) = params.new_rate {
        let next = amortize(outstanding, rate, remaining, restart)?;
        let total_due = outstanding.checked_add(next.total_interest)?;
        scenarios.push(scenario(
            ScenarioDraft {
                kind: ScenarioKind::RateReset,
                payment: next.payment,
                months: remaining,
                interest_remaining: next.total_interest,
                total_due,
                months_saved: 0,
                breakeven_month: None,
                payment_delta: next.payment.checked_sub(plan.payment)?,
            },
            base_total,
        )?);
    }

    // Investire: solo sull'importo unico X, per i mesi residui.
    let invest = match (params.prepay_amount.minor() > 0, partial_saving) {
        (true, Some(saving)) => {
            let future = future_value(params.prepay_amount, params.expected_return, remaining)?;
            let gain = future.checked_sub(params.prepay_amount)?;
            let outcome = if gain.minor() > saving.minor() {
                InvestOutcome::Invest
            } else if gain.minor() < saving.minor() {
                InvestOutcome::Repay
            } else {
                InvestOutcome::Equal
            };
            Some(InvestComparison {
                amount: params.prepay_amount,
                future_value: future,
                gain,
                prepay_saving: saving,
                outcome,
            })
        }
        _ => None,
    };

    Ok(MortgageComparison {
        position,
        scenarios,
        invest,
        empty: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amortize;
    use cifra_money::Currency;
    use proptest::prelude::*;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn dec(text: &str) -> Decimal {
        Decimal::from_str(text).unwrap()
    }

    /// Mutuo casa del demo: 180.000 €, TAN 3,2 %, 240 mesi, prima rata 2024-12-01.
    fn golden_plan() -> AmortizationPlan {
        amortize(euros(18_000_000), dec("0.032"), 240, date(2024, 12, 1)).unwrap()
    }

    fn params<'a>(
        plan: &'a AmortizationPlan,
        as_of: NaiveDate,
        prepay: i64,
        mode: EarlyRepayment,
    ) -> MortgageCompareParams<'a> {
        MortgageCompareParams {
            plan,
            as_of,
            prepay_amount: euros(prepay),
            prepay_mode: mode,
            subrogation_rate: None,
            subrogation_months: None,
            subrogation_costs: euros(0),
            new_rate: None,
            expected_return: dec("0.04"),
            base: Currency::EUR,
        }
    }

    fn by_kind(cmp: &MortgageComparison, kind: ScenarioKind) -> &MortgageScenario {
        cmp.scenarios
            .iter()
            .find(|s| s.kind == kind)
            .unwrap_or_else(|| panic!("scenario {kind:?} assente"))
    }

    #[test]
    fn golden_a_base_e_parziale_durata_piu_corta() {
        let plan = golden_plan();
        let mut p = params(
            &plan,
            date(2026, 11, 30),
            2_000_000,
            EarlyRepayment::ReduceDuration,
        );
        p.subrogation_rate = Some(dec("0.024"));
        p.subrogation_months = Some(216);
        p.subrogation_costs = euros(150_000);
        let cmp = compare_mortgage(&p).unwrap();
        assert!(!cmp.empty);
        assert_eq!(cmp.position.paid, 24);
        assert_eq!(cmp.position.remaining, 216);
        assert_eq!(cmp.position.outstanding, euros(16_672_403));
        assert_eq!(cmp.position.interest_paid, euros(1_111_739));
        assert_eq!(cmp.position.interest_remaining, euros(5_281_723));

        let base = by_kind(&cmp, ScenarioKind::Base);
        assert_eq!(base.payment, euros(101_639));
        assert_eq!(base.months, 216);
        assert_eq!(base.interest_remaining, euros(5_281_723));
        assert_eq!(base.total_due, euros(21_954_126));
        assert_eq!(base.saving, euros(0));

        let partial = by_kind(&cmp, ScenarioKind::PartialPrepay);
        assert_eq!(partial.payment, euros(101_639));
        assert_eq!(partial.months, 183);
        assert_eq!(partial.interest_remaining, euros(3_878_291));
        assert_eq!(partial.saving, euros(1_403_432));
        assert_eq!(partial.months_saved, 33);
        assert_eq!(partial.total_due, euros(20_550_694));

        let full = by_kind(&cmp, ScenarioKind::FullPrepay);
        assert_eq!(full.payment, euros(0));
        assert_eq!(full.months, 0);
        assert_eq!(full.interest_remaining, euros(0));
        assert_eq!(full.total_due, euros(16_672_403));
        assert_eq!(full.saving, euros(5_281_723));
        assert_eq!(full.months_saved, 216);

        let sub = by_kind(&cmp, ScenarioKind::Subrogation);
        assert_eq!(sub.payment, euros(95_132));
        assert_eq!(sub.months, 216);
        assert_eq!(sub.interest_remaining, euros(3_876_144));
        assert_eq!(sub.saving, euros(1_255_579));
        assert_eq!(sub.payment_delta, euros(-6_507));
        assert_eq!(sub.breakeven_month, Some(24));
        assert_eq!(sub.total_due, euros(20_698_547));

        let invest = cmp.invest.as_ref().unwrap();
        assert_eq!(invest.amount, euros(2_000_000));
        assert_eq!(invest.future_value, euros(4_103_950));
        assert_eq!(invest.gain, euros(2_103_950));
        assert_eq!(invest.prepay_saving, euros(1_403_432));
        assert_eq!(invest.outcome, InvestOutcome::Invest);
    }

    #[test]
    fn golden_a_parziale_rata_piu_bassa() {
        let plan = golden_plan();
        let p = params(
            &plan,
            date(2026, 11, 30),
            2_000_000,
            EarlyRepayment::ReducePayment,
        );
        let cmp = compare_mortgage(&p).unwrap();
        let partial = by_kind(&cmp, ScenarioKind::PartialPrepay);
        assert_eq!(partial.payment, euros(89_447));
        assert_eq!(partial.months, 216);
        assert_eq!(partial.interest_remaining, euros(4_648_102));
        assert_eq!(partial.saving, euros(633_621));
        assert_eq!(partial.payment_delta, euros(-12_192));
        assert_eq!(partial.months_saved, 0);
        let invest = cmp.invest.as_ref().unwrap();
        assert_eq!(invest.outcome, InvestOutcome::Invest);
    }

    #[test]
    fn golden_c_reset_tasso() {
        let plan = golden_plan();
        let mut p = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p.new_rate = Some(dec("0.045"));
        let cmp = compare_mortgage(&p).unwrap();
        let reset = by_kind(&cmp, ScenarioKind::RateReset);
        assert_eq!(reset.payment, euros(112_760));
        assert_eq!(reset.interest_remaining, euros(7_683_614));
        assert_eq!(reset.saving, euros(-2_401_891));
        assert_eq!(reset.payment_delta, euros(11_121));
        assert!(cmp.invest.is_none());

        let mut p2 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p2.new_rate = Some(dec("0.02"));
        let cmp2 = compare_mortgage(&p2).unwrap();
        let reset2 = by_kind(&cmp2, ScenarioKind::RateReset);
        assert_eq!(reset2.payment, euros(91_976));
        assert_eq!(reset2.interest_remaining, euros(3_194_450));
        assert_eq!(reset2.saving, euros(2_087_273));
        assert_eq!(reset2.payment_delta, euros(-9_663));
    }

    #[test]
    fn golden_d_surroga_durata_lunga_e_costi_alti() {
        let plan = golden_plan();
        let mut p = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p.subrogation_rate = Some(dec("0.024"));
        p.subrogation_months = Some(240);
        p.subrogation_costs = euros(150_000);
        let cmp = compare_mortgage(&p).unwrap();
        let sub = by_kind(&cmp, ScenarioKind::Subrogation);
        assert_eq!(sub.payment, euros(87_538));
        assert_eq!(sub.interest_remaining, euros(4_336_585));
        assert_eq!(sub.saving, euros(795_138));
        assert_eq!(sub.total_due, euros(21_158_988));

        let mut p2 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p2.subrogation_rate = Some(dec("0.024"));
        p2.subrogation_months = Some(216);
        p2.subrogation_costs = euros(3_000_000);
        let cmp2 = compare_mortgage(&p2).unwrap();
        let sub2 = by_kind(&cmp2, ScenarioKind::Subrogation);
        assert_eq!(sub2.saving, euros(-1_594_421));
        assert_eq!(sub2.breakeven_month, Some(462));
    }

    #[test]
    fn paid_zero_residuo_e_capitale_intero() {
        // E6: a 0 rate pagate il residuo è il capitale intero e
        // l'estinzione parziale funziona (il vecchio percorso via
        // `balance_after(0)` rifiuterebbe qualunque importo).
        let plan = golden_plan();
        let p = params(
            &plan,
            date(2024, 11, 30),
            2_000_000,
            EarlyRepayment::ReduceDuration,
        );
        let cmp = compare_mortgage(&p).unwrap();
        assert_eq!(cmp.position.paid, 0);
        assert_eq!(cmp.position.remaining, 240);
        assert_eq!(cmp.position.outstanding, euros(18_000_000));
        assert_eq!(cmp.position.interest_remaining, plan.total_interest);
        let partial = by_kind(&cmp, ScenarioKind::PartialPrepay);
        assert!(partial.saving.minor() > 0);
        assert!(partial.months < 240);
    }

    #[test]
    fn debito_estinto_e_confronto_vuoto() {
        let plan = golden_plan();
        let p = params(&plan, date(2044, 12, 1), 0, EarlyRepayment::ReduceDuration);
        let cmp = compare_mortgage(&p).unwrap();
        assert!(cmp.empty);
        assert!(cmp.position.closed);
        assert!(cmp.scenarios.is_empty());
        assert!(cmp.invest.is_none());
    }

    #[test]
    fn parametri_non_validi() {
        let plan = golden_plan();
        let mut p = params(
            &plan,
            date(2026, 11, 30),
            16_672_403,
            EarlyRepayment::ReduceDuration,
        );
        assert!(compare_mortgage(&p).is_err());
        p.prepay_amount = euros(-1);
        assert!(compare_mortgage(&p).is_err());
        let mut p2 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p2.subrogation_rate = Some(dec("0.024"));
        p2.subrogation_months = Some(0);
        assert!(compare_mortgage(&p2).is_err());
        let mut p3 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p3.new_rate = Some(dec("0"));
        assert!(compare_mortgage(&p3).is_err());
        let mut p4 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p4.new_rate = Some(dec("1.5"));
        assert!(compare_mortgage(&p4).is_err());
        let mut p5 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p5.expected_return = dec("-1");
        assert!(compare_mortgage(&p5).is_err());
    }

    #[test]
    fn surroga_senza_costi_pareggio_mese_1_e_senza_pareggio_se_rata_sale() {
        let plan = golden_plan();
        let mut p = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p.subrogation_rate = Some(dec("0.024"));
        p.subrogation_months = Some(216);
        let cmp = compare_mortgage(&p).unwrap();
        let sub = by_kind(&cmp, ScenarioKind::Subrogation);
        assert_eq!(sub.breakeven_month, Some(1));
        assert_eq!(sub.saving, euros(1_405_579));

        let mut p2 = params(&plan, date(2026, 11, 30), 0, EarlyRepayment::ReduceDuration);
        p2.subrogation_rate = Some(dec("0.05"));
        p2.subrogation_months = Some(216);
        p2.subrogation_costs = euros(150_000);
        let cmp2 = compare_mortgage(&p2).unwrap();
        let sub2 = by_kind(&cmp2, ScenarioKind::Subrogation);
        assert!(sub2.payment.minor() > plan.payment.minor());
        assert_eq!(sub2.breakeven_month, None);
        assert!(sub2.saving.minor() < 0);
    }

    #[test]
    fn rendimento_zero_conviene_estinguere() {
        let plan = golden_plan();
        let mut p = params(
            &plan,
            date(2026, 11, 30),
            2_000_000,
            EarlyRepayment::ReduceDuration,
        );
        p.expected_return = dec("0");
        let cmp = compare_mortgage(&p).unwrap();
        let invest = cmp.invest.as_ref().unwrap();
        assert_eq!(invest.future_value, euros(2_000_000));
        assert_eq!(invest.gain, euros(0));
        assert_eq!(invest.outcome, InvestOutcome::Repay);
    }

    proptest! {
        /// Invarianti per qualunque piano valido: interessi pagati +
        /// interessi che restano = totale piano; risparmio estinzione ≥ 0;
        /// valore futuro ≥ X per rendimento ≥ 0; pareggio · risparmio
        /// mensile ≥ costi > (pareggio − 1) · risparmio mensile quando il
        /// pareggio esiste; esito «investire» coerente col confronto.
        #[test]
        fn mortgage_invariants_hold_for_any_plan(
            principal in 1_000_000i64..50_000_000,
            rate in prop::sample::select(vec![
                dec("0.01"), dec("0.02"), dec("0.032"), dec("0.05"),
            ]),
            months in 12u32..=360,
            paid in 0u32..=120,
            prepay_fraction in 1u32..=4,
        ) {
            let plan = amortize(euros(principal), rate, months, date(2024, 1, 1)).unwrap();
            let paid = paid.min(months - 1);
            // Giorno prima della rata successiva: le rate pagate sono
            // esattamente `paid` (la rata con scadenza = as_of conta).
            let as_of = date(2024, 1, 1)
                .checked_add_months(Months::new(paid))
                .and_then(|d| d.checked_sub_days(chrono::Days::new(1)))
                .unwrap();
            let position = debt_position(&plan, as_of).unwrap();
            prop_assert_eq!(
                position.interest_paid.minor() + position.interest_remaining.minor(),
                plan.total_interest.minor()
            );
            let amount = euros(position.outstanding.minor() / (prepay_fraction as i64 + 1));
            let mut p = MortgageCompareParams {
                plan: &plan,
                as_of,
                prepay_amount: amount,
                prepay_mode: EarlyRepayment::ReduceDuration,
                subrogation_rate: Some(dec("0.024")),
                subrogation_months: None,
                subrogation_costs: euros(150_000),
                new_rate: Some(dec("0.045")),
                expected_return: dec("0.04"),
                base: Currency::EUR,
            };
            let cmp = compare_mortgage(&p).unwrap();
            prop_assert!(!cmp.empty);
            let base = by_kind(&cmp, ScenarioKind::Base);
            prop_assert_eq!(
                base.total_due.minor(),
                position.outstanding.minor() + position.interest_remaining.minor()
            );
            let partial = by_kind(&cmp, ScenarioKind::PartialPrepay);
            prop_assert!(partial.saving.minor() >= 0);
            prop_assert_eq!(
                partial.total_due.minor(),
                position.outstanding.minor() + partial.interest_remaining.minor()
            );
            let full = by_kind(&cmp, ScenarioKind::FullPrepay);
            prop_assert_eq!(full.saving, position.interest_remaining);
            let sub = by_kind(&cmp, ScenarioKind::Subrogation);
            let monthly_saving = plan.payment.minor() - sub.payment.minor();
            match sub.breakeven_month {
                Some(m) => {
                    prop_assert!(monthly_saving > 0);
                    prop_assert!((m as i64) * monthly_saving >= 150_000);
                    prop_assert!(((m as i64) - 1) * monthly_saving < 150_000);
                }
                None => prop_assert!(monthly_saving <= 0),
            }
            let invest = cmp.invest.as_ref().unwrap();
            prop_assert!(invest.future_value.minor() >= amount.minor());
            prop_assert_eq!(invest.gain.minor(), invest.future_value.minor() - amount.minor());
            prop_assert_eq!(
                invest.outcome == InvestOutcome::Invest,
                invest.gain.minor() > partial.saving.minor()
            );
            prop_assert_eq!(
                invest.outcome == InvestOutcome::Repay,
                invest.gain.minor() < partial.saving.minor()
            );
            // Modalità rata più bassa: stessi invarianti, mesi invariati.
            p.prepay_mode = EarlyRepayment::ReducePayment;
            let cmp2 = compare_mortgage(&p).unwrap();
            let partial2 = by_kind(&cmp2, ScenarioKind::PartialPrepay);
            prop_assert!(partial2.saving.minor() >= 0);
            prop_assert_eq!(partial2.months, position.remaining);
            prop_assert!(partial2.payment.minor() < plan.payment.minor());
        }
    }
}
