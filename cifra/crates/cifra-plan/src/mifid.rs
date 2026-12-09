//! Adeguatezza MiFID II: profilo del cliente, rischio del portafoglio reale,
//! allocazione target, scostamenti e perdita teorica di scenario.
//!
//! Riferimenti usati per la struttura dell'analisi:
//! - Direttiva 2014/65/UE, art. 25(2): conoscenze/esperienze, situazione
//!   finanziaria (inclusa la capacità di sopportare perdite) e obiettivi,
//!   inclusa la tolleranza al rischio.
//! - Regolamento delegato (UE) 2017/565, artt. 54–55: informazioni necessarie
//!   e valutazione di adeguatezza.
//! - ESMA35-43-3172, linee guida sull'adeguatezza (3 ottobre 2023).
//!
//! Le scale 1–7 e le soglie sono **assunzioni dichiarate** del motore, non
//! l'SRI del KID né un giudizio della banca. Il motore non usa dati casuali:
//! stesso input, stesso output. Gli strumenti senza una classificazione
//! ricavabile dall'anagrafica restano non classificati e non vengono stimati.

use crate::PlanError;
use cifra_money::Money;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

/// Obiettivo dichiarato dal cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MifidObjective {
    Preservation,
    Income,
    Growth,
    Speculation,
}

impl MifidObjective {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Preservation => "Preservazione",
            Self::Income => "Reddito",
            Self::Growth => "Crescita",
            Self::Speculation => "Speculazione",
        }
    }

    /// Tetto di rischio coerente con l'obiettivo dichiarato.
    fn cap(self) -> u8 {
        match self {
            Self::Preservation => 2,
            Self::Income => 4,
            Self::Growth => 6,
            Self::Speculation => 7,
        }
    }
}

/// Conoscenze/esperienze per categoria di strumento, da 0 (nessuna) a 4
/// (approfondita). La media è usata per limitare il profilo, non per alzarlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MifidKnowledge {
    pub equity: u8,
    pub bonds: u8,
    pub funds: u8,
    pub complex: u8,
}

impl MifidKnowledge {
    fn values(self) -> [u8; 4] {
        [self.equity, self.bonds, self.funds, self.complex]
    }

    fn average(self) -> Decimal {
        let total: u32 = self.values().iter().map(|value| u32::from(*value)).sum();
        Decimal::from(total) / Decimal::from(4)
    }

    fn cap(self) -> u8 {
        let average = self.average();
        if average < Decimal::ONE {
            3
        } else if average < Decimal::from(2) {
            4
        } else if average < Decimal::from(3) {
            5
        } else if average < Decimal::from(4) {
            6
        } else {
            7
        }
    }
}

/// Dati del profilo. Gli importi sono nella valuta base dell'archivio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MifidProfileInput {
    pub net_worth: Money,
    pub annual_income: Money,
    pub annual_expenses: Money,
    pub liquidity_reserve: Money,
    pub investment_horizon_years: u32,
    pub risk_tolerance: u8,
    pub loss_capacity: Money,
    pub objective: MifidObjective,
    pub knowledge: MifidKnowledge,
}

/// Strumento del portafoglio. `risk_class` assente = non classificato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MifidInstrument {
    pub name: String,
    pub kind_label: String,
    pub asset_class: Option<String>,
    pub market_value: Money,
    /// Peso sul valore totale del portafoglio (0,705 = 70,5%).
    pub weight: Decimal,
    pub risk_class: Option<u8>,
    pub risk_source: Option<String>,
    pub unclassified_reason: Option<String>,
}

/// Componente leggibile del punteggio cliente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MifidScoreComponent {
    pub key: String,
    pub label: String,
    pub score: u8,
    pub detail: String,
}

/// Riga dell'allocazione target/attuale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MifidAllocationRow {
    pub label: String,
    pub current_weight: Decimal,
    pub target_weight: Decimal,
    pub current_value: Money,
    pub target_value: Money,
    /// Positivo = sovrappeso rispetto al target.
    pub drift: Decimal,
}

/// Strumento con la classificazione effettivamente usata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MifidInstrumentResult {
    pub name: String,
    pub kind_label: String,
    pub asset_class: Option<String>,
    pub market_value: Money,
    pub weight: Decimal,
    pub risk_class: Option<u8>,
    pub risk_source: Option<String>,
    pub unclassified_reason: Option<String>,
}

/// Esito sintetico di adeguatezza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MifidAdequacy {
    Adequate,
    AdequateWithWarnings,
    NotAdequate,
}

impl MifidAdequacy {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Adequate => "Adeguato",
            Self::AdequateWithWarnings => "Adeguato con avvertenze",
            Self::NotAdequate => "Non adeguato",
        }
    }
}

/// Risultato completo e deterministico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MifidReport {
    pub client_score: u8,
    pub client_score_raw: Decimal,
    pub client_category: String,
    pub client_components: Vec<MifidScoreComponent>,
    /// Media ponderata delle classi di rischio coperte. Assente senza
    /// strumenti classificati.
    pub portfolio_score: Option<Decimal>,
    pub portfolio_class: Option<u8>,
    pub classified_weight: Decimal,
    pub unclassified_weight: Decimal,
    pub adequacy: MifidAdequacy,
    pub reasons: Vec<String>,
    pub target_allocation: Vec<MifidAllocationRow>,
    pub max_theoretical_loss: Option<Money>,
    pub max_loss_ratio: Option<Decimal>,
    pub loss_capacity: Money,
    pub liquidity_months: Option<Decimal>,
    pub instruments: Vec<MifidInstrumentResult>,
    pub assumptions: Vec<String>,
}

fn score(value: Decimal) -> u8 {
    let rounded = value.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    rounded.to_u8().unwrap_or(1).clamp(1, 7)
}

fn decimal_text(value: Decimal) -> String {
    let rounded = value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    format!("{rounded:.2}").replace('.', ",")
}

fn percent_text(value: Decimal) -> String {
    let points = (value * Decimal::from(100))
        .round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    format!("{points:.1}").replace('.', ",")
}

fn months_text(value: Decimal) -> String {
    let months = value.round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    format!("{months:.1}").replace('.', ",")
}

fn category(score: u8) -> &'static str {
    match score {
        1 => "Prudente",
        2 => "Conservatore",
        3 => "Moderato",
        4 => "Bilanciato",
        5 => "Crescita",
        6 => "Dinamico",
        _ => "Aggressivo",
    }
}

fn horizon_score(years: u32) -> u8 {
    match years {
        0 => 1,
        1..=2 => 2,
        3..=4 => 3,
        5..=7 => 4,
        8..=10 => 5,
        11..=15 => 6,
        _ => 7,
    }
}

fn loss_ability_score(loss_capacity: Money, net_worth: Money) -> u8 {
    if net_worth.minor() <= 0 || loss_capacity.minor() <= 0 {
        return 1;
    }
    let ratio = Decimal::from(loss_capacity.minor()) / Decimal::from(net_worth.minor());
    if ratio >= Decimal::new(50, 2) {
        7
    } else if ratio >= Decimal::new(35, 2) {
        6
    } else if ratio >= Decimal::new(25, 2) {
        5
    } else if ratio >= Decimal::new(15, 2) {
        4
    } else if ratio >= Decimal::new(10, 2) {
        3
    } else if ratio > Decimal::ZERO {
        2
    } else {
        1
    }
}

fn liquidity_score(months: Option<Decimal>) -> u8 {
    let Some(months) = months else {
        return 1;
    };
    if months >= Decimal::from(12) {
        7
    } else if months >= Decimal::from(9) {
        6
    } else if months >= Decimal::from(6) {
        5
    } else if months >= Decimal::from(3) {
        4
    } else if months >= Decimal::ONE {
        3
    } else if months > Decimal::ZERO {
        2
    } else {
        1
    }
}

fn income_score(income: Money, expenses: Money) -> u8 {
    if income.minor() <= 0 {
        return 1;
    }
    let savings = Decimal::from(income.minor() - expenses.minor()) / Decimal::from(income.minor());
    if savings >= Decimal::new(30, 2) {
        7
    } else if savings >= Decimal::new(20, 2) {
        6
    } else if savings >= Decimal::new(10, 2) {
        5
    } else if savings >= Decimal::ZERO {
        4
    } else if savings >= Decimal::new(-10, 2) {
        2
    } else {
        1
    }
}

fn target_for(score: u8) -> [(&'static str, Decimal); 3] {
    let (equity, bonds) = match score {
        1 => (10, 85),
        2 => (20, 75),
        3 => (35, 60),
        4 => (50, 45),
        5 => (65, 30),
        6 => (80, 15),
        _ => (95, 0),
    };
    [
        ("Azioni", Decimal::new(equity, 2)),
        ("Obbligazioni", Decimal::new(bonds, 2)),
        ("Altro", Decimal::new(5, 2)),
    ]
}

fn asset_bucket(instrument: &MifidInstrument) -> Option<&'static str> {
    let text = instrument
        .asset_class
        .as_deref()
        .unwrap_or("")
        .to_lowercase();
    // "Obbligazioni" contiene la sottostringa "azioni": il controllo sulle
    // obbligazioni deve venire prima di quello azionario.
    if text.contains("obblig") || text.contains("bond") {
        Some("Obbligazioni")
    } else if text.contains("azion") || text == "equity" {
        Some("Azioni")
    } else if !text.is_empty() {
        Some("Altro")
    } else {
        let kind = instrument.kind_label.to_lowercase();
        // Anche "obbligazioni" contiene "azioni": prima le obbligazioni.
        if kind.contains("obblig") || kind.contains("bond") {
            Some("Obbligazioni")
        } else if kind.contains("azion") || kind.contains("stock") {
            Some("Azioni")
        } else {
            None
        }
    }
}

fn loss_factor(risk_class: u8) -> Decimal {
    match risk_class {
        1 => Decimal::new(1, 2),
        2 => Decimal::new(5, 2),
        3 => Decimal::new(15, 2),
        4 => Decimal::new(30, 2),
        5 => Decimal::new(45, 2),
        6 => Decimal::new(65, 2),
        _ => Decimal::ONE,
    }
}

fn money_weighted(value: Money, weight: Decimal) -> Result<Money, PlanError> {
    Money::from_major(
        value.to_decimal() * weight,
        value.currency(),
        cifra_money::RoundingPolicy::HalfEven,
    )
    .map_err(PlanError::Money)
}

/// Calcola profilo, rischio del portafoglio e adeguatezza. Funzione pura.
pub fn analyze_mifid(
    profile: &MifidProfileInput,
    instruments: &[MifidInstrument],
) -> Result<MifidReport, PlanError> {
    if !(1..=7).contains(&profile.risk_tolerance) {
        return Err(PlanError::Invalid(
            "la tolleranza al rischio deve essere fra 1 e 7".into(),
        ));
    }
    if profile.knowledge.values().iter().any(|value| *value > 4) {
        return Err(PlanError::Invalid(
            "conoscenze/esperienze fuori scala: usare 0–4".into(),
        ));
    }
    if profile.net_worth.minor() < 0
        || profile.annual_income.minor() < 0
        || profile.annual_expenses.minor() < 0
        || profile.liquidity_reserve.minor() < 0
        || profile.loss_capacity.minor() < 0
    {
        return Err(PlanError::Invalid(
            "gli importi del profilo non possono essere negativi".into(),
        ));
    }

    let currency = profile.net_worth.currency();
    let monthly_expenses = profile.annual_expenses.to_decimal() / Decimal::from(12);
    let liquidity_months = if monthly_expenses > Decimal::ZERO {
        Some(profile.liquidity_reserve.to_decimal() / monthly_expenses)
    } else {
        None
    };
    let loss_ability = loss_ability_score(profile.loss_capacity, profile.net_worth);
    let liquidity = liquidity_score(liquidity_months);
    let income = income_score(profile.annual_income, profile.annual_expenses);
    let horizon = horizon_score(profile.investment_horizon_years);
    let ability_raw = Decimal::from(loss_ability) * Decimal::new(45, 2)
        + Decimal::from(liquidity) * Decimal::new(20, 2)
        + Decimal::from(income) * Decimal::new(15, 2)
        + Decimal::from(horizon) * Decimal::new(20, 2);
    let ability = score(ability_raw);

    let client_score = profile
        .risk_tolerance
        .min(ability)
        .min(profile.objective.cap())
        .min(profile.knowledge.cap())
        .min(horizon)
        .clamp(1, 7);

    let mut client_components = vec![
        MifidScoreComponent {
            key: "tolleranza".into(),
            label: "Tolleranza al rischio dichiarata".into(),
            score: profile.risk_tolerance,
            detail: format!("{}/7, usata come tetto di volontà.", profile.risk_tolerance),
        },
        MifidScoreComponent {
            key: "capacita_perdita".into(),
            label: "Capacità di sopportare perdite".into(),
            score: loss_ability,
            detail: format!(
                "{} su patrimonio netto {}.",
                profile.loss_capacity, profile.net_worth
            ),
        },
        MifidScoreComponent {
            key: "liquidita".into(),
            label: "Riserva di liquidità".into(),
            score: liquidity,
            detail: match liquidity_months {
                Some(months) => format!("{} mesi di spese correnti.", months_text(months)),
                None => "spese annue nulle: mesi non calcolabili.".into(),
            },
        },
        MifidScoreComponent {
            key: "reddito".into(),
            label: "Reddito e risparmio".into(),
            score: income,
            detail: format!(
                "reddito {} e spese {}: tasso di risparmio {}.",
                profile.annual_income,
                profile.annual_expenses,
                if profile.annual_income.minor() > 0 {
                    format!(
                        "{:.1}%",
                        Decimal::from(
                            profile.annual_income.minor() - profile.annual_expenses.minor()
                        ) * Decimal::from(100)
                            / Decimal::from(profile.annual_income.minor())
                    )
                    .replace('.', ",")
                } else {
                    "non calcolabile".into()
                }
            ),
        },
        MifidScoreComponent {
            key: "orizzonte".into(),
            label: "Orizzonte temporale".into(),
            score: horizon,
            detail: format!("{} anni dichiarati.", profile.investment_horizon_years),
        },
        MifidScoreComponent {
            key: "conoscenze".into(),
            label: "Conoscenze/esperienze".into(),
            score: profile.knowledge.cap(),
            detail: format!(
                "media {}/4; tetto al profilo {}/7.",
                decimal_text(profile.knowledge.average()),
                profile.knowledge.cap()
            ),
        },
        MifidScoreComponent {
            key: "obiettivo".into(),
            label: "Obiettivo dichiarato".into(),
            score: profile.objective.cap(),
            detail: format!(
                "{}; tetto {}/7.",
                profile.objective.label_it(),
                profile.objective.cap()
            ),
        },
    ];
    client_components.sort_by_key(|component| component.key.clone());

    let total_value = instruments
        .iter()
        .fold(Money::zero(currency), |total, instrument| {
            total.checked_add(instrument.market_value).unwrap_or(total)
        });
    let classified_value = instruments
        .iter()
        .filter(|instrument| instrument.risk_class.is_some())
        .fold(Money::zero(currency), |total, instrument| {
            total.checked_add(instrument.market_value).unwrap_or(total)
        });
    let classified_weight = if total_value.minor() > 0 {
        Decimal::from(classified_value.minor()) / Decimal::from(total_value.minor())
    } else {
        Decimal::ZERO
    };

    let weighted_risk: Decimal = instruments
        .iter()
        .filter_map(|instrument| {
            instrument.risk_class.map(|risk| {
                risk.to_string().parse::<Decimal>().unwrap_or_default() * instrument.weight
            })
        })
        .sum();
    let portfolio_score = if classified_weight > Decimal::ZERO {
        Some(weighted_risk / classified_weight)
    } else {
        None
    };
    let portfolio_class = portfolio_score.map(score);
    let unclassified_weight = (Decimal::ONE - classified_weight).max(Decimal::ZERO);

    let mut rows = Vec::new();
    for (label, target_weight) in target_for(client_score) {
        let class_weight: Decimal = instruments
            .iter()
            .filter(|instrument| asset_bucket(instrument) == Some(label))
            .map(|instrument| instrument.weight)
            .sum();
        let current_value = money_weighted(total_value, class_weight)?;
        let target_value = money_weighted(total_value, target_weight)?;
        rows.push(MifidAllocationRow {
            label: label.into(),
            current_weight: class_weight,
            target_weight,
            current_value,
            target_value,
            drift: class_weight - target_weight,
        });
    }
    if unclassified_weight > Decimal::ZERO {
        rows.push(MifidAllocationRow {
            label: "Non classificato".into(),
            current_weight: unclassified_weight,
            target_weight: Decimal::ZERO,
            current_value: money_weighted(total_value, unclassified_weight)?,
            target_value: Money::zero(currency),
            drift: unclassified_weight,
        });
    }

    let max_loss = if profile.investment_horizon_years == 0 || total_value.minor() <= 0 {
        None
    } else {
        let mut amount = Money::zero(currency);
        for instrument in instruments {
            if let Some(risk) = instrument.risk_class {
                amount = amount
                    .checked_add(money_weighted(instrument.market_value, loss_factor(risk))?)?;
            }
        }
        Some(amount)
    };
    let max_loss_ratio = max_loss.map(|loss| {
        if total_value.minor() > 0 {
            Decimal::from(loss.minor()) / Decimal::from(total_value.minor())
        } else {
            Decimal::ZERO
        }
    });

    let mut reasons = Vec::new();
    let mut not_adequate = false;
    let mut warnings = false;

    if instruments.is_empty() {
        not_adequate = true;
        reasons
            .push("Portafoglio vuoto: non c'è alcun rischio da confrontare con il profilo.".into());
    } else if classified_weight.is_zero() {
        not_adequate = true;
        reasons.push(
            "Nessuno strumento è classificato: il rischio del portafoglio non è calcolabile."
                .into(),
        );
    } else {
        let portfolio_class_value = portfolio_class.unwrap_or(1);
        if portfolio_class_value > client_score + 1 {
            not_adequate = true;
            reasons.push(format!(
                "Rischio di portafoglio {portfolio_class_value}/7 molto sopra il profilo {client_score}/7 (scarto oltre una classe)."
            ));
        } else if portfolio_class_value > client_score {
            warnings = true;
            reasons.push(format!(
                "Rischio di portafoglio {portfolio_class_value}/7 sopra il profilo {client_score}/7 di una classe."
            ));
        } else {
            reasons.push(format!(
                "Rischio di portafoglio {portfolio_class_value}/7 compatibile con il profilo {client_score}/7."
            ));
        }
    }

    if unclassified_weight > Decimal::ZERO {
        warnings = true;
        reasons.push(format!(
            "Il {} del portafoglio non è classificato: l'analisi è parziale e lo strumento è elencato senza stima.",
            percent_text(unclassified_weight)
        ));
    }

    match max_loss {
        Some(loss) if loss.minor() > profile.loss_capacity.minor() => {
            not_adequate = true;
            reasons.push(format!(
                "Perdita teorica di scenario {} oltre la capacità dichiarata {}.",
                loss, profile.loss_capacity
            ));
        }
        Some(loss) => reasons.push(format!(
            "Perdita teorica di scenario {} entro la capacità dichiarata {}.",
            loss, profile.loss_capacity
        )),
        None if profile.investment_horizon_years == 0 => {
            warnings = true;
            reasons.push("Orizzonte zero: la perdita massima è 0 per definizione e il profilo è limitato a 1/7.".into());
        }
        None => {
            warnings = true;
            reasons.push("Perdita massima non calcolabile: nessun valore classificato.".into());
        }
    }

    if let Some(months) = liquidity_months {
        if months < Decimal::from(3) {
            warnings = true;
            reasons.push(format!(
                "Riserva di liquidità {} mesi: sotto la soglia dichiarata di 3 mesi.",
                months_text(months)
            ));
        }
    }

    let worst_drift = rows
        .iter()
        .filter(|row| row.label != "Non classificato")
        .max_by_key(|row| row.drift.abs().round_dp(4))
        .map(|row| (row.label.clone(), row.drift));
    if let Some((label, drift)) = &worst_drift {
        if drift.abs() > Decimal::new(5, 2) {
            warnings = true;
            reasons.push(format!(
                "Scostamento principale: {label} {}{} punti percentuali dal target.",
                if *drift > Decimal::ZERO { "+" } else { "" },
                percent_text(drift.abs())
            ));
        }
    }

    let adequacy = if not_adequate {
        MifidAdequacy::NotAdequate
    } else if warnings {
        MifidAdequacy::AdequateWithWarnings
    } else {
        MifidAdequacy::Adequate
    };

    let instruments = instruments
        .iter()
        .map(|instrument| MifidInstrumentResult {
            name: instrument.name.clone(),
            kind_label: instrument.kind_label.clone(),
            asset_class: instrument.asset_class.clone(),
            market_value: instrument.market_value,
            weight: instrument.weight,
            risk_class: instrument.risk_class,
            risk_source: instrument.risk_source.clone(),
            unclassified_reason: instrument.unclassified_reason.clone(),
        })
        .collect::<Vec<_>>();

    let assumptions = vec![
        "Punteggio cliente = minimo fra tolleranza dichiarata, capacità finanziaria, orizzonte, obiettivo e conoscenze. Scala 1–7: assunzione del motore, non SRI del KID.".into(),
        "Capacità finanziaria = 45% perdita sopportabile/patrimonio, 20% mesi di liquidità, 15% tasso di risparmio, 20% orizzonte. Soglie: 5/10/15/25/35/50%, 1/3/6/9/12 mesi e tasso di risparmio 0/10/20/30%.".into(),
        "Allocazione target per classe: 1) 10/85/5, 2) 20/75/5, 3) 35/60/5, 4) 50/45/5, 5) 65/30/5, 6) 80/15/5, 7) 95/0/5 (Azioni/Obbligazioni/Altro). Assunzione dichiarata.".into(),
        "Perdita teorica = perdita di scenario per classe di rischio (1%–100%) applicata ai valori reali; a orizzonte 0 è 0. Non è una perdita massima legale né una previsione.".into(),
        "Le classi di rischio degli strumenti derivano dall'anagrafica: asset_class, poi nome anagrafico solo per parole esplicite (azionario/obbligazionario/monetario), poi il tipo se sufficiente. Una classe non riconosciuta resta non classificata.".into(),
        "Riferimenti: Direttiva 2014/65/UE art. 25(2); Reg. delegato (UE) 2017/565 artt. 54–55; ESMA35-43-3172.".into(),
    ];

    Ok(MifidReport {
        client_score,
        client_score_raw: ability_raw.round_dp(2),
        client_category: category(client_score).into(),
        client_components,
        portfolio_score: portfolio_score.map(|value| value.round_dp(2)),
        portfolio_class,
        classified_weight,
        unclassified_weight,
        adequacy,
        reasons,
        target_allocation: rows,
        max_theoretical_loss: max_loss,
        max_loss_ratio: max_loss_ratio.map(|value| value.round_dp(4)),
        loss_capacity: profile.loss_capacity,
        liquidity_months: liquidity_months.map(|value| value.round_dp(1)),
        instruments,
        assumptions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;

    fn euros(value: i64) -> Money {
        Money::from_minor(value, Currency::EUR)
    }

    fn profile() -> MifidProfileInput {
        MifidProfileInput {
            net_worth: euros(19_086_153),
            annual_income: euros(3_200_000),
            annual_expenses: euros(2_396_025),
            liquidity_reserve: euros(4_000_000),
            investment_horizon_years: 8,
            risk_tolerance: 4,
            loss_capacity: euros(1_908_615),
            objective: MifidObjective::Growth,
            knowledge: MifidKnowledge {
                equity: 2,
                bonds: 2,
                funds: 2,
                complex: 1,
            },
        }
    }

    fn instrument(
        name: &str,
        asset_class: &str,
        risk: Option<u8>,
        weight_bp: i64,
    ) -> MifidInstrument {
        MifidInstrument {
            name: name.into(),
            kind_label: "ETF".into(),
            asset_class: Some(asset_class.into()),
            market_value: euros(10_000_000 * weight_bp / 10_000),
            weight: Decimal::new(weight_bp, 4),
            risk_class: risk,
            risk_source: risk.map(|_| "asset_class".into()),
            unclassified_reason: risk.is_none().then(|| "asset_class assente".into()),
        }
    }

    fn balanced_portfolio() -> Vec<MifidInstrument> {
        vec![
            instrument("ETF azionario", "Azioni", Some(5), 7_050),
            instrument("BTP", "Obbligazioni", Some(2), 2_950),
        ]
    }

    #[test]
    fn analysis_is_deterministic() {
        let first = analyze_mifid(&profile(), &balanced_portfolio()).unwrap();
        let second = analyze_mifid(&profile(), &balanced_portfolio()).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.client_score, 4);
        assert_eq!(first.client_category, "Bilanciato");
        assert_eq!(first.portfolio_class, Some(4));
        assert_eq!(first.instruments.len(), 2);
    }

    #[test]
    fn conservative_and_aggressive_profiles_are_supported() {
        let mut one = profile();
        one.risk_tolerance = 1;
        one.loss_capacity = Money::zero(Currency::EUR);
        one.investment_horizon_years = 0;
        one.objective = MifidObjective::Preservation;
        one.knowledge = MifidKnowledge {
            equity: 0,
            bonds: 0,
            funds: 0,
            complex: 0,
        };
        let result = analyze_mifid(&one, &[]).unwrap();
        assert_eq!(result.client_score, 1);
        assert_eq!(result.client_category, "Prudente");
        assert_eq!(result.adequacy, MifidAdequacy::NotAdequate);
        assert_eq!(result.max_theoretical_loss, None);

        let mut seven = profile();
        seven.risk_tolerance = 7;
        seven.loss_capacity = euros(12_000_000);
        seven.investment_horizon_years = 20;
        seven.objective = MifidObjective::Speculation;
        seven.knowledge = MifidKnowledge {
            equity: 4,
            bonds: 4,
            funds: 4,
            complex: 4,
        };
        let result = analyze_mifid(&seven, &balanced_portfolio()).unwrap();
        assert_eq!(result.client_score, 7);
        assert_eq!(result.client_category, "Aggressivo");
    }

    #[test]
    fn empty_and_unclassified_portfolios_are_not_adequate() {
        let empty = analyze_mifid(&profile(), &[]).unwrap();
        assert_eq!(empty.adequacy, MifidAdequacy::NotAdequate);
        assert!(empty.reasons.iter().any(|reason| reason.contains("vuoto")));

        let unknown = vec![instrument("Fondo opaco", "", None, 10_000)];
        let result = analyze_mifid(&profile(), &unknown).unwrap();
        assert_eq!(result.adequacy, MifidAdequacy::NotAdequate);
        assert_eq!(result.portfolio_class, None);
        assert_eq!(result.unclassified_weight, Decimal::ONE);
        assert_eq!(
            result.instruments[0].unclassified_reason.as_deref(),
            Some("asset_class assente")
        );
    }

    #[test]
    fn portfolio_above_and_below_the_profile_is_flagged() {
        let too_risky = vec![instrument("Cripto", "Cripto", Some(7), 10_000)];
        let high = analyze_mifid(&profile(), &too_risky).unwrap();
        assert_eq!(high.adequacy, MifidAdequacy::NotAdequate);

        let too_safe = vec![instrument("Monetario", "Liquidità", Some(1), 10_000)];
        let low = analyze_mifid(&profile(), &too_safe).unwrap();
        assert_eq!(low.adequacy, MifidAdequacy::AdequateWithWarnings);
        assert_eq!(low.portfolio_class, Some(1));
    }

    #[test]
    fn zero_horizon_has_zero_max_loss() {
        let mut zero = profile();
        zero.investment_horizon_years = 0;
        let result = analyze_mifid(&zero, &balanced_portfolio()).unwrap();
        assert_eq!(result.max_theoretical_loss, None);
        assert_eq!(result.max_loss_ratio, None);
        assert_eq!(result.client_score, 1);
    }

    #[test]
    fn target_weights_sum_to_one_and_drift_is_reported() {
        let result = analyze_mifid(&profile(), &balanced_portfolio()).unwrap();
        let total: Decimal = result
            .target_allocation
            .iter()
            .map(|row| row.target_weight)
            .sum();
        assert_eq!(total, Decimal::ONE);
        let equity = result
            .target_allocation
            .iter()
            .find(|row| row.label == "Azioni")
            .unwrap();
        assert_eq!(equity.current_weight, Decimal::new(7_050, 4));
        assert_eq!(equity.target_weight, Decimal::new(50, 2));
        assert_eq!(equity.drift, Decimal::new(2_050, 4));
        assert!(result
            .reasons
            .iter()
            .any(|reason| reason.contains("Scostamento principale")));
    }
}
