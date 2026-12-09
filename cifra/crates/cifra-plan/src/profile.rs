//! INV-11 — Profilo investitore: questionario di autovalutazione in stile
//! MiFID, punteggio per dimensione e coerenza con il portafoglio reale.
//!
//! Il questionario è ispirato alla struttura MiFID II (conoscenza ed
//! esperienza, situazione finanziaria, obiettivi e orizzonte, tolleranza al
//! rischio) ma **non** è una valutazione di adeguatezza/appropriatezza svolta
//! da un intermediario: è un'autovalutazione e va etichettata così. Il
//! punteggio cliente, i tetti e l'allocazione target sono quelli di
//! [`crate::mifid::analyze_mifid`]: questo modulo non li ricalcola, mappa
//! soltanto le risposte verso [`crate::MifidProfileInput`].
//!
//! Riferimenti usati per la struttura (gli stessi di `mifid.rs`):
//! - Direttiva 2014/65/UE, art. 25(2);
//! - Regolamento delegato (UE) 2017/565, artt. 54–55;
//! - ESMA35-43-3172, linee guida sull'adeguatezza (3 ottobre 2023).
//!
//! Le scale 1–7, le fasce di volatilità e le soglie di scostamento sono
//! **assunzioni dichiarate** del motore, non lo SRI del KID né un giudizio
//! della banca. Il motore non usa dati casuali: stesso input, stesso output.

use crate::mifid::{MifidKnowledge, MifidObjective, MifidProfileInput};
use crate::PlanError;
use cifra_money::{Money, RoundingPolicy};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

/// Versione del questionario. Le risposte salvate portano questa versione;
/// una risposta di versione diversa non è ricalcolabile e resta solo nello
/// storico.
pub const QUESTIONNAIRE_VERSION: u32 = 1;

/// Regola dichiarata in pagina.
pub const PROFILE_RULE: &str = "Questionario di autovalutazione in stile MiFID II, versione 1: 12 domande, 4 opzioni ciascuna (0–3 punti). Punteggio per dimensione = 1 + arrotondamento di (6 × punti / massimo), scala 1–7. Il livello del profilo è il minimo fra tolleranza (propensione), capacità finanziaria, orizzonte, obiettivo e conoscenze, calcolato dal motore MiFID esistente. Fasce di volatilità e soglie di scostamento sono assunzioni dichiarate del motore, non lo SRI del KID.";

/// Etichetta fissa: l'analisi descrive, non giudica l'adeguatezza.
pub const PROFILE_DISCLAIMER: &str = "Autovalutazione, non valutazione di adeguatezza o appropriatezza svolta da un intermediario. Il profilo descrive, non consiglia: non contiene indicazioni di acquisto o vendita.";

/// Soglia di scostamento azionario entro la quale l'allocazione è «in linea».
pub fn profile_equity_tolerance() -> Decimal {
    Decimal::new(5, 2)
}
/// Oltre questa soglia lo scostamento azionario è «molto sopra/sotto».
pub fn profile_equity_far() -> Decimal {
    Decimal::new(15, 2)
}

/// Dimensione del questionario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionDimension {
    Capacity,
    Propensity,
    Knowledge,
    Objective,
}

impl QuestionDimension {
    pub fn key(self) -> &'static str {
        match self {
            Self::Capacity => "capacita",
            Self::Propensity => "propensione",
            Self::Knowledge => "conoscenza",
            Self::Objective => "obiettivo",
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Capacity => "Capacità di sostenere perdite",
            Self::Propensity => "Propensione al rischio",
            Self::Knowledge => "Conoscenza ed esperienza",
            Self::Objective => "Obiettivo",
        }
    }
}

/// Un'opzione di risposta: testo e punti (0–3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestionOption {
    pub text: &'static str,
    pub points: u8,
}

/// Una domanda del questionario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    pub id: &'static str,
    pub dimension: QuestionDimension,
    pub text: &'static str,
    pub options: [QuestionOption; 4],
}

const fn opt(text: &'static str, points: u8) -> QuestionOption {
    QuestionOption { text, points }
}

/// Le 12 domande del questionario, versione 1, in ordine stabile.
pub const QUESTIONS: &[Question] = &[
    Question {
        id: "q01",
        dimension: QuestionDimension::Capacity,
        text: "Per quanto tempo puoi lasciare investito questo denaro senza averne bisogno?",
        options: [
            opt("Meno di 1 anno", 0),
            opt("1–3 anni", 1),
            opt("3–10 anni", 2),
            opt("Oltre 10 anni", 3),
        ],
    },
    Question {
        id: "q02",
        dimension: QuestionDimension::Capacity,
        text: "Quanti mesi di spese hai in liquidità disponibile?",
        options: [
            opt("Meno di 1 mese", 0),
            opt("1–3 mesi", 1),
            opt("3–6 mesi", 2),
            opt("Oltre 6 mesi", 3),
        ],
    },
    Question {
        id: "q03",
        dimension: QuestionDimension::Capacity,
        text: "Quale perdita sul patrimonio investito potresti sopportare senza cambiare i tuoi piani?",
        options: [
            opt("Nessuna", 0),
            opt("Fino al 10 %", 1),
            opt("Fino al 25 %", 2),
            opt("Oltre il 25 %", 3),
        ],
    },
    Question {
        id: "q04",
        dimension: QuestionDimension::Capacity,
        text: "Quanto è stabile il tuo reddito?",
        options: [
            opt("Instabile o insufficiente", 0),
            opt("Variabile", 1),
            opt("Stabile", 2),
            opt("Stabile, con risparmio regolare", 3),
        ],
    },
    Question {
        id: "q05",
        dimension: QuestionDimension::Propensity,
        text: "Se il tuo portafoglio perdesse il 10 % in un anno, cosa faresti?",
        options: [
            opt("Venderei tutto", 0),
            opt("Venderei in parte", 1),
            opt("Terrei tutto", 2),
            opt("Comprerei ancora", 3),
        ],
    },
    Question {
        id: "q06",
        dimension: QuestionDimension::Propensity,
        text: "E se perdesse il 20 %?",
        options: [
            opt("Venderei tutto", 0),
            opt("Venderei in parte", 1),
            opt("Terrei tutto", 2),
            opt("Comprerei ancora", 3),
        ],
    },
    Question {
        id: "q07",
        dimension: QuestionDimension::Propensity,
        text: "Quale coppia rendimento atteso / oscillazione sceglieresti?",
        options: [
            opt("1 % con oscillazioni minime", 0),
            opt("3 % con oscillazioni moderate", 1),
            opt("5 % con oscillazioni ampie", 2),
            opt("7 % o più, con oscillazioni anche forti", 3),
        ],
    },
    Question {
        id: "q08",
        dimension: QuestionDimension::Propensity,
        text: "In un calo dei mercati in passato, come ti sei comportato?",
        options: [
            opt("Non ho mai investito", 0),
            opt("Ho venduto", 1),
            opt("Ho tenuto", 2),
            opt("Ho comprato", 3),
        ],
    },
    Question {
        id: "q09",
        dimension: QuestionDimension::Knowledge,
        text: "Quali strumenti hai già usato?",
        options: [
            opt("Nessuno", 0),
            opt("Conto deposito o obbligazioni", 1),
            opt("Fondi o ETF", 2),
            opt("Azioni o derivati", 3),
        ],
    },
    Question {
        id: "q10",
        dimension: QuestionDimension::Knowledge,
        text: "Da quanti anni investi?",
        options: [
            opt("Non ho mai investito", 0),
            opt("Meno di 2 anni", 1),
            opt("2–5 anni", 2),
            opt("Oltre 5 anni", 3),
        ],
    },
    Question {
        id: "q11",
        dimension: QuestionDimension::Knowledge,
        text: "Quali nozioni conosci?",
        options: [
            opt("Nessuna", 0),
            opt("Diversificazione", 1),
            opt("Rischio/rendimento e inflazione", 2),
            opt("Duration, volatilità, derivati", 3),
        ],
    },
    Question {
        id: "q12",
        dimension: QuestionDimension::Objective,
        text: "Qual è l'obiettivo principale di questi investimenti?",
        options: [
            opt("Preservazione", 0),
            opt("Reddito", 1),
            opt("Crescita", 2),
            opt("Speculazione", 3),
        ],
    },
];

/// Una risposta: domanda e indice dell'opzione scelta (0–3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionAnswer {
    pub question_id: String,
    pub option_index: u8,
}

impl QuestionAnswer {
    pub fn new(question_id: impl Into<String>, option_index: u8) -> Self {
        Self {
            question_id: question_id.into(),
            option_index,
        }
    }
}

/// Punteggio di una dimensione (1–7) con i punti che lo compongono.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DimensionScore {
    pub key: &'static str,
    pub label: &'static str,
    pub points: u32,
    pub max_points: u32,
    pub score: u8,
}

/// Esito del questionario: punteggi per dimensione e valori derivati che
/// alimentano il motore MiFID esistente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionnaireScores {
    pub capacity: DimensionScore,
    pub propensity: DimensionScore,
    pub knowledge: DimensionScore,
    /// Livello di conoscenza 0–4 (media delle tre domande di conoscenza).
    pub knowledge_level: u8,
    /// Vero quando q09 dichiara l'uso di azioni o derivati: solo allora il
    /// livello di conoscenza vale anche per gli strumenti complessi.
    pub uses_complex: bool,
    /// Tetto di rischio dell'obiettivo dichiarato (2/4/6/7).
    pub objective_cap: u8,
    pub objective: MifidObjective,
    /// Anni rappresentativi dell'orizzonte dichiarato (0/2/5/10).
    pub horizon_years: u32,
    /// Perdita sopportabile dichiarata, frazione del patrimonio netto.
    pub loss_capacity_ratio: Decimal,
    /// Tolleranza al rischio = punteggio di propensione (1–7).
    pub risk_tolerance: u8,
}

fn round_1_to_7(points: u32, max_points: u32) -> u8 {
    let scaled = Decimal::from(6 * points) / Decimal::from(max_points);
    let rounded = scaled
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_u8()
        .unwrap_or(0);
    (1 + rounded).clamp(1, 7)
}

fn dimension(
    key: &'static str,
    label: &'static str,
    points: u32,
    max_points: u32,
) -> DimensionScore {
    DimensionScore {
        key,
        label,
        points,
        max_points,
        score: round_1_to_7(points, max_points),
    }
}

fn horizon_years(option_index: u8) -> u32 {
    // Anni rappresentativi dichiarati: l'opzione aperta («Oltre 10 anni»)
    // vale 20 anni, così tutti i livelli 1–7 restano raggiungibili.
    match option_index {
        0 => 0,
        1 => 2,
        2 => 7,
        _ => 20,
    }
}

fn loss_ratio(option_index: u8) -> Decimal {
    match option_index {
        0 => Decimal::ZERO,
        1 => Decimal::new(10, 2),
        2 => Decimal::new(25, 2),
        _ => Decimal::new(50, 2),
    }
}

fn objective_of(option_index: u8) -> MifidObjective {
    match option_index {
        0 => MifidObjective::Preservation,
        1 => MifidObjective::Income,
        2 => MifidObjective::Growth,
        _ => MifidObjective::Speculation,
    }
}

fn objective_cap(objective: MifidObjective) -> u8 {
    match objective {
        MifidObjective::Preservation => 2,
        MifidObjective::Income => 4,
        MifidObjective::Growth => 6,
        MifidObjective::Speculation => 7,
    }
}

/// Valuta il questionario: tutte le 12 domande, una sola risposta ciascuna,
/// opzioni 0–3. Le risposte arrivano già verificate per la versione dal
/// chiamante (la versione è un dato della richiesta API).
pub fn score_questionnaire(answers: &[QuestionAnswer]) -> Result<QuestionnaireScores, PlanError> {
    if answers.len() != QUESTIONS.len() {
        return Err(PlanError::Invalid(format!(
            "il questionario richiede {} risposte, ricevute {}",
            QUESTIONS.len(),
            answers.len()
        )));
    }
    let mut points: [u32; 12] = [0; 12];
    let mut seen = [false; 12];
    for answer in answers {
        let Some(index) = QUESTIONS
            .iter()
            .position(|item| item.id == answer.question_id)
        else {
            return Err(PlanError::Invalid(format!(
                "domanda sconosciuta: {}",
                answer.question_id
            )));
        };
        if seen[index] {
            return Err(PlanError::Invalid(format!(
                "domanda duplicata: {}",
                answer.question_id
            )));
        }
        seen[index] = true;
        if answer.option_index > 3 {
            return Err(PlanError::Invalid(format!(
                "opzione fuori scala per {}: {} (atteso 0–3)",
                answer.question_id, answer.option_index
            )));
        }
        points[index] = u32::from(QUESTIONS[index].options[answer.option_index as usize].points);
    }
    if seen.iter().any(|value| !value) {
        return Err(PlanError::Invalid(
            "il questionario è incompleto: manca almeno una domanda".into(),
        ));
    }
    let capacity_points: u32 = points[0..4].iter().sum();
    let propensity_points: u32 = points[4..8].iter().sum();
    let knowledge_points: u32 = points[8..11].iter().sum();
    let knowledge_level = (Decimal::from(4 * knowledge_points) / Decimal::from(9))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_u8()
        .unwrap_or(0)
        .min(4);
    let objective = objective_of(answers[11].option_index);
    Ok(QuestionnaireScores {
        capacity: dimension(
            QuestionDimension::Capacity.key(),
            QuestionDimension::Capacity.label_it(),
            capacity_points,
            12,
        ),
        propensity: dimension(
            QuestionDimension::Propensity.key(),
            QuestionDimension::Propensity.label_it(),
            propensity_points,
            12,
        ),
        knowledge: dimension(
            QuestionDimension::Knowledge.key(),
            QuestionDimension::Knowledge.label_it(),
            knowledge_points,
            9,
        ),
        knowledge_level,
        uses_complex: answers[8].option_index == 3,
        objective_cap: objective_cap(objective),
        objective,
        horizon_years: horizon_years(answers[0].option_index),
        loss_capacity_ratio: loss_ratio(answers[2].option_index),
        risk_tolerance: round_1_to_7(propensity_points, 12),
    })
}

/// Costruisce l'input del motore MiFID dai punteggi del questionario e dai
/// fatti finanziari dichiarati. La perdita sopportabile è la percentuale
/// dichiarata (q03) applicata al patrimonio netto, arrotondata half-even.
pub fn mifid_input(
    scores: &QuestionnaireScores,
    net_worth: Money,
    annual_income: Money,
    annual_expenses: Money,
    liquidity_reserve: Money,
) -> Result<MifidProfileInput, PlanError> {
    let currency = net_worth.currency();
    if annual_income.currency() != currency
        || annual_expenses.currency() != currency
        || liquidity_reserve.currency() != currency
    {
        return Err(PlanError::Invalid(
            "i fatti finanziari devono essere nella stessa valuta del patrimonio netto".into(),
        ));
    }
    let loss_capacity = Money::from_major(
        net_worth.to_decimal() * scores.loss_capacity_ratio,
        currency,
        RoundingPolicy::HalfEven,
    )?;
    Ok(MifidProfileInput {
        net_worth,
        annual_income,
        annual_expenses,
        liquidity_reserve,
        investment_horizon_years: scores.horizon_years,
        risk_tolerance: scores.risk_tolerance,
        loss_capacity,
        objective: scores.objective,
        knowledge: MifidKnowledge {
            equity: scores.knowledge_level,
            bonds: scores.knowledge_level,
            funds: scores.knowledge_level,
            // Gli strumenti complessi richiedono l'uso dichiarato in q09:
            // senza, il livello resta 0 e il tetto conoscenze è più basso.
            complex: if scores.uses_complex {
                scores.knowledge_level
            } else {
                0
            },
        },
    })
}

/// Etichetta descrittiva del profilo a 5 livelli (SITEMAP §4).
pub fn profile_label(score: u8) -> &'static str {
    match score {
        1..=2 => "Prudente",
        3 => "Conservatore",
        4..=5 => "Bilanciato",
        6 => "Dinamico",
        _ => "Aggressivo",
    }
}

/// Fascia di volatilità annua compatibile con il livello del profilo:
/// `(minimo incluso, massimo escluso; None = senza tetto)`. Assunzioni
/// dichiarate del motore, non SRI del KID.
pub fn volatility_band(score: u8) -> (Decimal, Option<Decimal>) {
    let (low, high) = match score {
        1 => (0, Some(3)),
        2 => (3, Some(6)),
        3 => (6, Some(9)),
        4 => (9, Some(13)),
        5 => (13, Some(17)),
        6 => (17, Some(22)),
        _ => (22, None),
    };
    (
        Decimal::new(low, 2),
        high.map(|value| Decimal::new(value, 2)),
    )
}

/// Stato della coerenza con la volatilità effettiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolatilityCoherence {
    NotCalculable,
    BelowBand,
    InBand,
    AboveBand,
}

impl VolatilityCoherence {
    pub fn key(self) -> &'static str {
        match self {
            Self::NotCalculable => "non_calcolabile",
            Self::BelowBand => "sotto_fascia",
            Self::InBand => "in_fascia",
            Self::AboveBand => "sopra_fascia",
        }
    }
}

/// Stato della coerenza con l'allocazione effettiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocationCoherence {
    NotCalculable,
    InLine,
    Above,
    Below,
    FarAbove,
    FarBelow,
}

impl AllocationCoherence {
    pub fn key(self) -> &'static str {
        match self {
            Self::NotCalculable => "non_calcolabile",
            Self::InLine => "in_linea",
            Self::Above => "sopra",
            Self::Below => "sotto",
            Self::FarAbove => "molto_sopra",
            Self::FarBelow => "molto_sotto",
        }
    }
}

/// Esito complessivo descrittivo della coerenza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoherenceOutcome {
    Coherent,
    Divergent,
    NotVerifiable,
}

impl CoherenceOutcome {
    pub fn key(self) -> &'static str {
        match self {
            Self::Coherent => "coerente",
            Self::Divergent => "scostamenti",
            Self::NotVerifiable => "non_verificabile",
        }
    }
}

/// Coerenza fra profilo e portafoglio reale. Descrive, non giudica: non
/// contiene «adatto/non adatto» né indicazioni di acquisto o vendita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileCoherence {
    pub volatility: VolatilityCoherence,
    pub volatility_text: String,
    pub allocation: AllocationCoherence,
    /// Scostamento azionario (effettivo − target), frazione; assente senza
    /// peso effettivo.
    pub equity_drift: Option<Decimal>,
    pub outcome: CoherenceOutcome,
    pub text: String,
}

fn percent_text(value: Decimal) -> String {
    let points = (value * Decimal::from(100))
        .round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    format!("{points:.1}").replace('.', ",")
}

fn band_text(low: Decimal, high: Option<Decimal>) -> String {
    match high {
        Some(high) => format!("{}–{}", percent_text(low), percent_text(high)),
        None => format!("oltre {}", percent_text(low)),
    }
}

/// Confronta il profilo con la volatilità effettiva e con il peso azionario
/// effettivo. `volatility` è `None` sotto 6 mesi di rendimenti (INV-6);
/// `equity_weight` è `None` senza posizioni o senza fetta `Azioni` in INV-5.
pub fn assess_coherence(
    profile_level: u8,
    volatility: Option<Decimal>,
    equity_weight: Option<Decimal>,
    target_equity: Decimal,
) -> ProfileCoherence {
    let (low, high) = volatility_band(profile_level);
    let (volatility_state, volatility_text) = match volatility {
        None => (
            VolatilityCoherence::NotCalculable,
            "Volatilità non calcolabile: meno di 6 mesi di rendimenti.".to_string(),
        ),
        Some(value) => {
            let state = if value < low {
                VolatilityCoherence::BelowBand
            } else if high.is_some_and(|top| value >= top) {
                VolatilityCoherence::AboveBand
            } else {
                VolatilityCoherence::InBand
            };
            let where_text = match state {
                VolatilityCoherence::BelowBand => "sotto",
                VolatilityCoherence::AboveBand => "sopra",
                _ => "nella",
            };
            (
                state,
                format!(
                    "La volatilità storica del portafoglio è {}%; il profilo indica {}%. Valore {} la fascia.",
                    percent_text(value),
                    band_text(low, high),
                    where_text
                ),
            )
        }
    };

    let (allocation_state, equity_drift) = match equity_weight {
        None => (AllocationCoherence::NotCalculable, None),
        Some(weight) => {
            let drift = weight - target_equity;
            let state = if drift.abs() <= profile_equity_tolerance() {
                AllocationCoherence::InLine
            } else if drift > Decimal::ZERO {
                if drift > profile_equity_far() {
                    AllocationCoherence::FarAbove
                } else {
                    AllocationCoherence::Above
                }
            } else if drift.abs() > profile_equity_far() {
                AllocationCoherence::FarBelow
            } else {
                AllocationCoherence::Below
            };
            (state, Some(drift))
        }
    };

    let verifiable = volatility.is_some() || equity_weight.is_some();
    let divergent = matches!(
        volatility_state,
        VolatilityCoherence::BelowBand | VolatilityCoherence::AboveBand
    ) || !matches!(
        allocation_state,
        AllocationCoherence::InLine | AllocationCoherence::NotCalculable
    );
    let outcome = if !verifiable {
        CoherenceOutcome::NotVerifiable
    } else if divergent {
        CoherenceOutcome::Divergent
    } else {
        CoherenceOutcome::Coherent
    };
    let text = match outcome {
        CoherenceOutcome::Coherent => {
            "Portafoglio coerente con il profilo dichiarato, sulle misure calcolabili.".into()
        }
        CoherenceOutcome::Divergent => {
            "Il portafoglio si discosta dal profilo dichiarato sulle misure calcolabili: vedi i confronti sopra.".into()
        }
        CoherenceOutcome::NotVerifiable => {
            "Coerenza non verificabile: portafoglio vuoto o misure non calcolabili.".into()
        }
    };
    ProfileCoherence {
        volatility: volatility_state,
        volatility_text,
        allocation: allocation_state,
        equity_drift,
        outcome,
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    /// Risposte del golden DOMAIN §21: q01–q12 = [3,3,3,2,2,2,2,2,2,2,2,2].
    fn golden_answers() -> Vec<QuestionAnswer> {
        [3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2]
            .iter()
            .enumerate()
            .map(|(index, option)| QuestionAnswer::new(format!("q{:02}", index + 1), *option))
            .collect()
    }

    #[test]
    fn golden_21_punteggi_e_mappatura() {
        let scores = score_questionnaire(&golden_answers()).unwrap();
        assert_eq!(scores.capacity.points, 11);
        assert_eq!(scores.capacity.max_points, 12);
        assert_eq!(scores.capacity.score, 7);
        assert_eq!(scores.propensity.points, 8);
        assert_eq!(scores.propensity.score, 5);
        assert_eq!(scores.knowledge.points, 6);
        assert_eq!(scores.knowledge.score, 5);
        assert_eq!(scores.knowledge_level, 3);
        assert_eq!(scores.objective, MifidObjective::Growth);
        assert_eq!(scores.objective_cap, 6);
        assert_eq!(scores.horizon_years, 20);
        assert_eq!(scores.loss_capacity_ratio, Decimal::new(50, 2));
        assert_eq!(scores.risk_tolerance, 5);

        let input = mifid_input(
            &scores,
            euros(19_086_153),
            euros(3_200_000),
            euros(2_396_025),
            euros(4_000_000),
        )
        .unwrap();
        assert_eq!(input.investment_horizon_years, 20);
        assert_eq!(input.risk_tolerance, 5);
        // 50 % di 190.861,53 € = 95.430,765 € → half-even 95.430,76 €:
        // il rapporto (0,49999997…) resta appena sotto 0,50, quindi il
        // punteggio di perdita è 6 e non 7 (bordo dichiarato).
        assert_eq!(input.loss_capacity.minor(), 9_543_076);
        assert_eq!(input.objective, MifidObjective::Growth);
        assert_eq!(input.knowledge.equity, 3);
        assert_eq!(input.knowledge.bonds, 3);
        assert_eq!(input.knowledge.funds, 3);
        // q09 = 2 («Fondi o ETF»): niente strumenti complessi dichiarati.
        assert_eq!(input.knowledge.complex, 0);

        // Il livello del profilo è il minimo del motore MiFID: con questi
        // input ability 6 (ability_raw 6,40: perdita 6, liquidità 7, reddito
        // 6, orizzonte 7), tetto conoscenze 5, orizzonte 7, tolleranza 5.
        let report = crate::analyze_mifid(&input, &[]).unwrap();
        assert_eq!(report.client_score_raw, Decimal::new(640, 2));
        assert_eq!(report.client_score, 5);
        assert_eq!(profile_label(report.client_score), "Bilanciato");
        let (low, high) = volatility_band(report.client_score);
        assert_eq!(low, Decimal::new(13, 2));
        assert_eq!(high, Some(Decimal::new(17, 2)));
    }

    #[test]
    fn questionario_tutto_a_zero_e_livello_minimo() {
        let answers: Vec<QuestionAnswer> = (1..=12)
            .map(|index| QuestionAnswer::new(format!("q{index:02}"), 0))
            .collect();
        let scores = score_questionnaire(&answers).unwrap();
        assert_eq!(scores.capacity.score, 1);
        assert_eq!(scores.propensity.score, 1);
        assert_eq!(scores.knowledge.score, 1);
        assert_eq!(scores.knowledge_level, 0);
        assert_eq!(scores.objective, MifidObjective::Preservation);
        assert_eq!(scores.objective_cap, 2);
        assert_eq!(scores.horizon_years, 0);
        assert_eq!(scores.loss_capacity_ratio, Decimal::ZERO);
        assert_eq!(profile_label(1), "Prudente");
        assert_eq!(profile_label(2), "Prudente");
        assert_eq!(profile_label(3), "Conservatore");
        assert_eq!(profile_label(4), "Bilanciato");
        assert_eq!(profile_label(5), "Bilanciato");
        assert_eq!(profile_label(6), "Dinamico");
        assert_eq!(profile_label(7), "Aggressivo");
    }

    #[test]
    fn questionario_tutto_al_massimo() {
        let answers: Vec<QuestionAnswer> = (1..=12)
            .map(|index| QuestionAnswer::new(format!("q{index:02}"), 3))
            .collect();
        let scores = score_questionnaire(&answers).unwrap();
        assert_eq!(scores.capacity.score, 7);
        assert_eq!(scores.propensity.score, 7);
        assert_eq!(scores.knowledge.score, 7);
        assert_eq!(scores.knowledge_level, 4);
        assert_eq!(scores.objective, MifidObjective::Speculation);
        assert_eq!(scores.objective_cap, 7);
        assert_eq!(scores.horizon_years, 20);
        assert_eq!(scores.loss_capacity_ratio, Decimal::new(50, 2));
        // Con patrimonio tondo la perdita del 50 % è esatta (rapporto 0,50):
        // ability 7 e livello 7 raggiungibile.
        let input = mifid_input(
            &scores,
            euros(20_000_000),
            euros(3_200_000),
            euros(2_396_025),
            euros(4_000_000),
        )
        .unwrap();
        // q09 = 3: strumenti complessi dichiarati, livello 4 ovunque.
        assert_eq!(input.knowledge.complex, 4);
        assert_eq!(input.loss_capacity.minor(), 10_000_000);
        let report = crate::analyze_mifid(&input, &[]).unwrap();
        assert_eq!(report.client_score_raw, Decimal::new(685, 2));
        assert_eq!(report.client_score, 7);
    }

    #[test]
    fn validazione_rifiuta_risposte_incomplete_e_non_valide() {
        let mut answers = golden_answers();
        answers.pop();
        assert!(score_questionnaire(&answers).is_err());

        let mut answers = golden_answers();
        answers[0] = QuestionAnswer::new("q99", 2);
        assert!(score_questionnaire(&answers).is_err());

        let mut answers = golden_answers();
        answers[0] = QuestionAnswer::new("q01", 4);
        assert!(score_questionnaire(&answers).is_err());

        let mut answers = golden_answers();
        answers.push(QuestionAnswer::new("q01", 2));
        assert!(score_questionnaire(&answers).is_err());
    }

    #[test]
    fn valute_diverse_sono_rifiutate_nella_mappatura() {
        let scores = score_questionnaire(&golden_answers()).unwrap();
        let dollars = Money::from_minor(100_000, Currency::USD);
        assert!(mifid_input(
            &scores,
            euros(19_086_153),
            dollars,
            euros(2_396_025),
            euros(4_000_000),
        )
        .is_err());
    }

    #[test]
    fn fasce_di_volatilita_sono_contigue_e_montone() {
        let mut previous_high: Option<Decimal> = None;
        for level in 1..=7_u8 {
            let (low, high) = volatility_band(level);
            if let Some(previous) = previous_high {
                assert_eq!(
                    previous, low,
                    "la fascia {level} deve partire dove finisce la precedente"
                );
            }
            assert!(high.is_none_or(|top| top > low));
            previous_high = high;
        }
        assert!(previous_high.is_none());
    }

    #[test]
    fn golden_21_coerenza_sopra_fascia_e_molto_sopra() {
        // Volatilità 30,39 % della serie prezzi di risk.rs; livello 5.
        let coherence = assess_coherence(
            5,
            Some(Decimal::new(303_918, 6)),
            Some(Decimal::ONE),
            Decimal::new(65, 2),
        );
        assert_eq!(coherence.volatility, VolatilityCoherence::AboveBand);
        assert!(coherence.volatility_text.contains("30,4%"));
        assert!(coherence.volatility_text.contains("13,0–17,0%"));
        assert_eq!(coherence.allocation, AllocationCoherence::FarAbove);
        assert_eq!(coherence.equity_drift, Some(Decimal::new(35, 2)));
        assert_eq!(coherence.outcome, CoherenceOutcome::Divergent);
        assert!(coherence.text.contains("discosta"));
    }

    #[test]
    fn coerenza_copre_tutti_gli_stati() {
        let in_band = assess_coherence(
            5,
            Some(Decimal::new(15, 2)),
            Some(Decimal::new(65, 2)),
            Decimal::new(65, 2),
        );
        assert_eq!(in_band.volatility, VolatilityCoherence::InBand);
        assert_eq!(in_band.allocation, AllocationCoherence::InLine);
        assert_eq!(in_band.equity_drift, Some(Decimal::ZERO));
        assert_eq!(in_band.outcome, CoherenceOutcome::Coherent);

        let below = assess_coherence(
            5,
            Some(Decimal::new(5, 2)),
            Some(Decimal::new(50, 2)),
            Decimal::new(65, 2),
        );
        assert_eq!(below.volatility, VolatilityCoherence::BelowBand);
        assert_eq!(below.allocation, AllocationCoherence::Below);
        assert_eq!(below.equity_drift, Some(Decimal::new(-15, 2)));
        assert_eq!(below.outcome, CoherenceOutcome::Divergent);

        let far_below = assess_coherence(
            5,
            Some(Decimal::new(15, 2)),
            Some(Decimal::new(40, 2)),
            Decimal::new(65, 2),
        );
        assert_eq!(far_below.allocation, AllocationCoherence::FarBelow);

        let unknown = assess_coherence(5, None, None, Decimal::new(65, 2));
        assert_eq!(unknown.volatility, VolatilityCoherence::NotCalculable);
        assert_eq!(unknown.allocation, AllocationCoherence::NotCalculable);
        assert_eq!(unknown.equity_drift, None);
        assert_eq!(unknown.outcome, CoherenceOutcome::NotVerifiable);

        // Una sola misura calcolabile basta a verificare la coerenza.
        let half = assess_coherence(5, None, Some(Decimal::new(65, 2)), Decimal::new(65, 2));
        assert_eq!(half.outcome, CoherenceOutcome::Coherent);
    }

    #[test]
    fn bordi_di_fascia_e_di_scostamento() {
        // 13 % è dentro la fascia del livello 5 [13 %, 17 %); 17 % è fuori.
        let low_edge = assess_coherence(
            5,
            Some(Decimal::new(13, 2)),
            Some(Decimal::new(65, 2)),
            Decimal::new(65, 2),
        );
        assert_eq!(low_edge.volatility, VolatilityCoherence::InBand);
        let high_edge = assess_coherence(
            5,
            Some(Decimal::new(17, 2)),
            Some(Decimal::new(65, 2)),
            Decimal::new(65, 2),
        );
        assert_eq!(high_edge.volatility, VolatilityCoherence::AboveBand);
        // Scostamento esattamente 5 pp è in linea; 5,01 pp è sopra.
        let tolerance = assess_coherence(
            5,
            Some(Decimal::new(15, 2)),
            Some(Decimal::new(70, 2)),
            Decimal::new(65, 2),
        );
        assert_eq!(tolerance.allocation, AllocationCoherence::InLine);
        let over = assess_coherence(
            5,
            Some(Decimal::new(15, 2)),
            Some(Decimal::new(7_001, 4)),
            Decimal::new(65, 2),
        );
        assert_eq!(over.allocation, AllocationCoherence::Above);
    }

    /// Invarianti §2.4 su questionari generati in modo deterministico (nessuna
    /// dipendenza aggiuntiva: sequenza pseudo-casuale con seme fisso).
    #[test]
    fn invarianti_su_questionari_generati() {
        let mut seed: u64 = 0x51ab_3c2d_9e77_11f0;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..64 {
            let answers: Vec<QuestionAnswer> = (1..=12)
                .map(|index| QuestionAnswer::new(format!("q{index:02}"), (next() % 4) as u8))
                .collect();
            let scores = score_questionnaire(&answers).unwrap();
            for dimension in [&scores.capacity, &scores.propensity, &scores.knowledge] {
                assert!((1..=7).contains(&dimension.score));
                assert!(dimension.points <= dimension.max_points);
            }
            assert!((1..=7).contains(&scores.risk_tolerance));
            assert!(scores.knowledge_level <= 4);
            let input = mifid_input(
                &scores,
                euros(19_086_153),
                euros(3_200_000),
                euros(2_396_025),
                euros(4_000_000),
            )
            .unwrap();
            let report = crate::analyze_mifid(&input, &[]).unwrap();
            assert!((1..=7).contains(&report.client_score));
            // Il livello non supera mai la tolleranza né il tetto obiettivo:
            // sono due dei termini del minimo del motore MiFID.
            assert!(report.client_score <= scores.risk_tolerance);
            assert!(report.client_score <= scores.objective_cap);
            // Stesso input, stesso output.
            let again = score_questionnaire(&answers).unwrap();
            assert_eq!(scores, again);
            let coherence = assess_coherence(
                report.client_score,
                Some(Decimal::new(15, 2)),
                Some(Decimal::new(65, 2)),
                Decimal::new(65, 2),
            );
            let coherence_again = assess_coherence(
                report.client_score,
                Some(Decimal::new(15, 2)),
                Some(Decimal::new(65, 2)),
                Decimal::new(65, 2),
            );
            assert_eq!(coherence, coherence_again);
        }
    }
}
