//! Entità di investimento, pianificazione e import.
//!
//! Sono strutture dati pure: nessuna query, nessuna regola fiscale hard-coded.
//! Le regole vivono in `rules/IT/AAAA.toml` (ADR 0006).

use crate::{AccountId, CategoryId, EntryId, SecurityId};
use chrono::{Datelike, NaiveDate};
use cifra_money::{Currency, Money};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Classe dello strumento finanziario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityKind {
    Stock,
    Etf,
    Bond,
    Fund,
    Crypto,
    Other,
}

/// Strumento finanziario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Security {
    pub id: SecurityId,
    pub isin: Option<String>,
    pub ticker: Option<String>,
    pub name: String,
    pub kind: SecurityKind,
    pub currency: Currency,
    /// Total expense ratio annuo (es. 0,0020 = 0,20 %).
    pub ter: Option<Decimal>,
    /// Domicilio fiscale (ISO 3166-1 alpha-2), per IVAFE e ritenute.
    pub domicile: Option<String>,
    /// Classe di attività per l'allocazione (es. `Azioni`, `Obbligazioni`).
    pub asset_class: Option<String>,
    /// Area geografica dichiarata, quando lo strumento non ha look-through.
    pub region: Option<String>,
    /// Settore dichiarato, quando lo strumento non ha look-through.
    pub sector: Option<String>,
    /// Emittente dello strumento (fondo o debitore), per la concentrazione.
    pub issuer: Option<String>,
}

impl Security {
    pub fn new(name: impl Into<String>, kind: SecurityKind, currency: Currency) -> Self {
        Self {
            id: SecurityId::new(),
            isin: None,
            ticker: None,
            name: name.into(),
            kind,
            currency,
            ter: None,
            domicile: None,
            asset_class: None,
            region: None,
            sector: None,
            issuer: None,
        }
    }
}

/// Dimensioni della composizione di uno strumento (look-through).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureDimension {
    AssetClass,
    Region,
    Sector,
}

impl ExposureDimension {
    pub fn key(self) -> &'static str {
        match self {
            Self::AssetClass => "asset_class",
            Self::Region => "region",
            Self::Sector => "sector",
        }
    }
}

/// Quota di un fondo in una dimensione (area, settore, classe).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityExposure {
    pub security_id: SecurityId,
    pub dimension: ExposureDimension,
    pub label: String,
    /// Frazione del valore dello strumento, da 0 a 1.
    pub weight: Decimal,
}

/// Tipo di provento registrato nel calendario del reddito passivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncomeEventKind {
    Dividend,
    Coupon,
    Rent,
    Other,
}

/// Provento datato, lordo. La ritenuta e il netto dipendono dalle regole
/// fiscali verificate e non sono calcolati qui (M3-06).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncomeEvent {
    pub id: Uuid,
    /// Assente per affitti e proventi non collegati a uno strumento.
    pub security_id: Option<SecurityId>,
    pub account_id: AccountId,
    /// Scrittura contabile che ha generato il provento, se esiste.
    pub entry_id: Option<EntryId>,
    pub kind: IncomeEventKind,
    pub paid_on: NaiveDate,
    pub gross: Money,
    pub memo: String,
}

/// Metodo di scarico dei lotti. Il metodo "fiscale" è un parametro delle regole
/// per anno, non una preferenza del codice (DOMAIN §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CostMethod {
    #[default]
    Fifo,
    Lifo,
    Average,
    Specific,
}

/// Lotto di acquisto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lot {
    pub id: crate::LotId,
    pub security_id: SecurityId,
    pub account_id: AccountId,
    pub opened_entry_id: Option<EntryId>,
    pub qty_open: Decimal,
    pub unit_cost: Decimal,
    pub cost_currency: Currency,
    pub acquired_on: NaiveDate,
    /// Commissioni pagate all'acquisto, incluse nel costo fiscale.
    pub fees: Money,
}

impl Lot {
    pub fn new(
        security_id: SecurityId,
        account_id: AccountId,
        qty: Decimal,
        unit_cost: Decimal,
        currency: Currency,
        acquired_on: NaiveDate,
    ) -> Self {
        Self {
            id: crate::LotId::new(),
            security_id,
            account_id,
            opened_entry_id: None,
            qty_open: qty,
            unit_cost,
            cost_currency: currency,
            acquired_on,
            fees: Money::zero(currency),
        }
    }

    /// Costo totale del lotto, commissioni incluse.
    pub fn total_cost(&self) -> Result<Money, cifra_money::MoneyError> {
        let base = Money::from_major(
            self.qty_open * self.unit_cost,
            self.cost_currency,
            cifra_money::RoundingPolicy::HalfEven,
        )?;
        base.checked_add(self.fees)
    }

    /// Quantità ancora aperta alla data: la giacenza iniziale meno gli scarichi
    /// registrati fino a quel giorno. Gli scarichi successivi non contano.
    pub fn qty_open_at(&self, as_of: NaiveDate, disposals: &[LotDisposal]) -> Decimal {
        let disposed: Decimal = disposals
            .iter()
            .filter(|disposal| disposal.lot_id == self.id && disposal.disposed_on <= as_of)
            .map(|disposal| disposal.qty)
            .sum();
        self.qty_open - disposed
    }

    fn split_factor(
        &self,
        from_exclusive: Option<NaiveDate>,
        as_of: NaiveDate,
        splits: &[LotSplit],
    ) -> Decimal {
        splits
            .iter()
            .filter(|split| {
                split.lot_id == self.id
                    && split.on <= as_of
                    && from_exclusive.is_none_or(|from| split.on > from)
            })
            .fold(Decimal::ONE, |factor, split| factor * split.ratio)
    }

    /// Quantità aperta tenendo conto degli split e dei trasferimenti parziali.
    /// Ogni scarico è espresso nelle unità del giorno in cui è avvenuto: gli
    /// split successivi lo riscalano per confrontarlo con `qty_open`.
    pub fn qty_open_at_with_events(
        &self,
        as_of: NaiveDate,
        disposals: &[LotDisposal],
        splits: &[LotSplit],
        transfers: &[LotTransfer],
    ) -> Decimal {
        let factor = self.split_factor(None, as_of, splits);
        let disposed: Decimal = disposals
            .iter()
            .filter(|disposal| disposal.lot_id == self.id && disposal.disposed_on <= as_of)
            .map(|disposal| {
                disposal.qty * self.split_factor(Some(disposal.disposed_on), as_of, splits)
            })
            .sum();
        let transferred: Decimal = transfers
            .iter()
            .filter(|transfer| transfer.from_lot_id == self.id && transfer.on <= as_of)
            .map(|transfer| transfer.qty * self.split_factor(Some(transfer.on), as_of, splits))
            .sum();
        self.qty_open * factor - disposed - transferred
    }

    /// Costo unitario effettivo alla data, rettificato dagli split.
    pub fn unit_cost_at(&self, as_of: NaiveDate, splits: &[LotSplit]) -> Decimal {
        self.unit_cost / self.split_factor(None, as_of, splits)
    }
}

/// Split applicato a un lotto. Il rapporto è moltiplicativo: `2` raddoppia,
/// `0.5` dimezza. Gli scarichi precedenti restano nelle unità del giorno in cui
/// sono avvenuti e vengono riscalati solo per il confronto storico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotSplit {
    pub id: Uuid,
    pub lot_id: crate::LotId,
    pub entry_id: Option<EntryId>,
    pub ratio: Decimal,
    pub on: NaiveDate,
}

/// Trasferimento parziale o totale di un lotto verso un nuovo lotto nello
/// stesso strumento. `to_lot_id` conserva il collegamento per l'audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotTransfer {
    pub id: Uuid,
    pub from_lot_id: crate::LotId,
    pub to_lot_id: crate::LotId,
    pub qty: Decimal,
    pub on: NaiveDate,
}

/// Scarico (vendita o rimborso) di un lotto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotDisposal {
    pub id: Uuid,
    pub lot_id: crate::LotId,
    pub entry_id: Option<EntryId>,
    pub qty: Decimal,
    pub proceeds: Money,
    pub method: CostMethod,
    pub disposed_on: NaiveDate,
}

/// Prezzo puntuale di uno strumento, con fonte e istante di raccolta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PricePoint {
    pub security_id: SecurityId,
    pub on: NaiveDate,
    pub value: Decimal,
    pub currency: Currency,
    pub source: String,
    pub fetched_at: Option<String>,
}

/// Tasso di cambio storico `1 base = value quote`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FxPoint {
    pub on: NaiveDate,
    pub base: Currency,
    pub quote: Currency,
    pub value: Decimal,
    pub source: String,
}

/// Budget per categoria. `months` copre periodi mensili o annuali (12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub id: Uuid,
    pub category_id: CategoryId,
    pub period_start: NaiveDate,
    pub months: u32,
    pub amount: Money,
    pub carry_over: bool,
}

impl Budget {
    pub fn new(
        category_id: CategoryId,
        period_start: NaiveDate,
        months: u32,
        amount: Money,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            category_id,
            period_start,
            months: months.max(1),
            amount,
            carry_over: false,
        }
    }

    pub fn period_end(&self) -> NaiveDate {
        let mut year = self.period_start.year();
        let mut month = self.period_start.month();
        for _ in 1..self.months {
            if month == 12 {
                year += 1;
                month = 1;
            } else {
                month += 1;
            }
        }
        let last_day = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => {
                if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                    29
                } else {
                    28
                }
            }
        };
        NaiveDate::from_ymd_opt(year, month, last_day).unwrap_or(self.period_start)
    }
}

/// Cadenza di una scadenza/ricorrenza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cadence {
    /// Una sola volta, alla data indicata.
    Once,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

impl Cadence {
    /// Numero di occorrenze in un anno (per le previsioni a 12 mesi).
    pub fn per_year(self) -> u32 {
        match self {
            Self::Once => 1,
            Self::Weekly => 52,
            Self::Monthly => 12,
            Self::Quarterly => 4,
            Self::Yearly => 1,
        }
    }

    pub fn months(self) -> u32 {
        match self {
            Self::Once => 0,
            Self::Weekly => 0,
            Self::Monthly => 1,
            Self::Quarterly => 3,
            Self::Yearly => 12,
        }
    }
}

/// Scadenza o ricorrenza (affitto, bolletta, rata, stipendio).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledItem {
    pub id: Uuid,
    pub name: String,
    pub amount: Money,
    pub next_on: NaiveDate,
    pub cadence: Cadence,
    pub account_id: AccountId,
    pub category_id: Option<CategoryId>,
    pub automatic: bool,
    pub active: bool,
}

impl ScheduledItem {
    pub fn new(
        name: impl Into<String>,
        amount: Money,
        next_on: NaiveDate,
        cadence: Cadence,
        account_id: AccountId,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.into(),
            amount,
            next_on,
            cadence,
            account_id,
            category_id: None,
            automatic: false,
            active: true,
        }
    }
}

/// Tipo di prestito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoanKind {
    Mortgage,
    Personal,
    Auto,
}

impl LoanKind {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Mortgage => "Mutuo",
            Self::Personal => "Prestito personale",
            Self::Auto => "Finanziamento auto",
        }
    }
}

/// Prestito con ammortamento alla francese.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loan {
    pub id: Uuid,
    pub name: String,
    pub kind: LoanKind,
    pub principal: Money,
    /// TAN annuo in forma decimale (0,036 = 3,6 %).
    pub annual_rate: Decimal,
    pub months: u32,
    pub start_on: NaiveDate,
    /// Rata d'ingresso/commissioni finanziate.
    pub fees: Money,
}

impl Loan {
    pub fn new(
        name: impl Into<String>,
        kind: LoanKind,
        principal: Money,
        annual_rate: Decimal,
        months: u32,
        start_on: NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.into(),
            kind,
            principal,
            annual_rate,
            months,
            start_on,
            fees: Money::zero(principal.currency()),
        }
    }
}

/// Natura di una voce patrimoniale non transazionale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValuationKind {
    Property,
    Vehicle,
    Pension,
    Tfr,
    Receivable,
    Other,
}

impl ValuationKind {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Property => "Immobile",
            Self::Vehicle => "Veicolo",
            Self::Pension => "Fondo pensione",
            Self::Tfr => "TFR",
            Self::Receivable => "Credito",
            Self::Other => "Altro",
        }
    }
}

/// Valutazione datata di un'attività non transazionale (stato patrimoniale).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetValuation {
    pub id: Uuid,
    pub kind: ValuationKind,
    pub label: String,
    pub valued_on: NaiveDate,
    pub value: Money,
    pub source: String,
}

impl AssetValuation {
    pub fn new(
        kind: ValuationKind,
        label: impl Into<String>,
        valued_on: NaiveDate,
        value: Money,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            kind,
            label: label.into(),
            valued_on,
            value,
            source: "manuale".to_string(),
        }
    }
}

/// Osservazione dell'indice dei prezzi al consumo (base 100 libera, source
/// esplicita). Il valore reale è calcolato solo se esiste un'osservazione alla
/// data; il dominio non inventa indici mancanti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InflationPoint {
    /// Area statistica, ad esempio `IT` o `EU`. Non è la valuta.
    pub area: String,
    pub on_date: NaiveDate,
    pub index: Decimal,
    pub source: String,
}

impl InflationPoint {
    pub fn new(area: impl Into<String>, on_date: NaiveDate, index: Decimal) -> Self {
        Self {
            area: area.into(),
            on_date,
            index,
            source: "manuale".to_string(),
        }
    }
}

/// Obiettivo di pianificazione (casa, pensione, studi).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub id: Uuid,
    pub name: String,
    pub target: Money,
    pub target_on: NaiveDate,
    /// Risorse già assegnate all'obiettivo.
    pub allocated: Money,
    /// Versamento mensile previsto dall'utente.
    pub monthly: Money,
}

impl Goal {
    pub fn new(name: impl Into<String>, target: Money, target_on: NaiveDate) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.into(),
            target,
            target_on,
            allocated: Money::zero(target.currency()),
            monthly: Money::zero(target.currency()),
        }
    }

    /// Quanto manca al traguardo (mai negativo).
    pub fn gap(&self) -> Result<Money, cifra_money::MoneyError> {
        let missing = self.target.checked_sub(self.allocated)?;
        if missing.is_negative() {
            Ok(Money::zero(self.target.currency()))
        } else {
            Ok(missing)
        }
    }
}

/// Tipo di evento della linea della vita (PIA-8). Elenco chiuso (E3):
/// un tipo libero in testo comprometterebbe i raggruppamenti di PIA-9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeEventKind {
    Retirement,
    JobChange,
    HomePurchase,
    Child,
    OneOffExpense,
    Inheritance,
    Other,
}

impl LifeEventKind {
    /// Chiave stabile usata da archivio, API e interfaccia.
    pub fn key(self) -> &'static str {
        match self {
            Self::Retirement => "retirement",
            Self::JobChange => "job-change",
            Self::HomePurchase => "home-purchase",
            Self::Child => "child",
            Self::OneOffExpense => "one-off-expense",
            Self::Inheritance => "inheritance",
            Self::Other => "other",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "retirement" => Some(Self::Retirement),
            "job-change" => Some(Self::JobChange),
            "home-purchase" => Some(Self::HomePurchase),
            "child" => Some(Self::Child),
            "one-off-expense" => Some(Self::OneOffExpense),
            "inheritance" => Some(Self::Inheritance),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Retirement => "Pensionamento",
            Self::JobChange => "Cambio lavoro/reddito",
            Self::HomePurchase => "Acquisto casa",
            Self::Child => "Nascita figli",
            Self::OneOffExpense => "Spesa una tantum",
            Self::Inheritance => "Eredità",
            Self::Other => "Altro",
        }
    }
}

/// Su cosa incide l'evento: reddito annuo, spesa annua o capitale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeEventEffect {
    Income,
    Spending,
    Capital,
}

impl LifeEventEffect {
    pub fn key(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Spending => "spending",
            Self::Capital => "capital",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "income" => Some(Self::Income),
            "spending" => Some(Self::Spending),
            "capital" => Some(Self::Capital),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Income => "Reddito",
            Self::Spending => "Spesa",
            Self::Capital => "Capitale",
        }
    }
}

/// Ricorrenza dell'evento: una sola volta nell'anno di inizio, oppure
/// ogni anno da `starts_on` fino a `ends_on` (o fine orizzonte).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeEventRecurrence {
    Once,
    Recurring,
}

impl LifeEventRecurrence {
    pub fn key(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Recurring => "recurring",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "once" => Some(Self::Once),
            "recurring" => Some(Self::Recurring),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Once => "Una tantum",
            Self::Recurring => "Ricorrente",
        }
    }
}

/// Evento pianificato della linea della vita (PIA-8). L'importo è
/// firmato nel verso dell'effetto: negativo = riduzione di reddito,
/// uscita di capitale, aumento di spesa secondo l'effetto (per la
/// spesa il segno è quello dell'aumento: +6.000 €/anno di spesa in
/// più; per il reddito il segno è quello della variazione: −30.000
/// €/anno di reddito in meno). Gli importi ricorrenti sono annui in
/// euro di oggi e vengono rivalutati; gli una tantum di capitale sono
/// nominali, non rivalutati (E4). Il collegamento a un obiettivo è di
/// sola lettura: l'evento non modifica `goal` (E5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifeEvent {
    pub id: Uuid,
    pub name: String,
    pub kind: LifeEventKind,
    pub effect: LifeEventEffect,
    pub recurrence: LifeEventRecurrence,
    pub amount: Money,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub goal_id: Option<Uuid>,
    pub note: String,
}

impl LifeEvent {
    pub fn new(
        name: impl Into<String>,
        kind: LifeEventKind,
        effect: LifeEventEffect,
        recurrence: LifeEventRecurrence,
        amount: Money,
        starts_on: NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.into(),
            kind,
            effect,
            recurrence,
            amount,
            starts_on,
            ends_on: None,
            goal_id: None,
            note: String::new(),
        }
    }

    /// Anno dell'evento rispetto a `as_of` (1 = primo anno del piano);
    /// 0 o negativo = anno corrente o passato (evento escluso, E8).
    pub fn year_index(&self, as_of: NaiveDate) -> i64 {
        i64::from(self.starts_on.year()) - i64::from(as_of.year())
    }
}

/// Tipo di shock di uno scenario «e se…» (PIA-9). Elenco chiuso (E3):
/// un tipo libero in testo comprometterebbe i raggruppamenti e la
/// decomposizione per shock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShockKind {
    IncomeLoss,
    SpendingRise,
    OneOff,
    MarketCrash,
    InflationRise,
    ReturnDrop,
}

impl ShockKind {
    /// Chiave stabile usata da archivio, API e interfaccia.
    pub fn key(self) -> &'static str {
        match self {
            Self::IncomeLoss => "income-loss",
            Self::SpendingRise => "spending-rise",
            Self::OneOff => "one-off",
            Self::MarketCrash => "market-crash",
            Self::InflationRise => "inflation-rise",
            Self::ReturnDrop => "return-drop",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "income-loss" => Some(Self::IncomeLoss),
            "spending-rise" => Some(Self::SpendingRise),
            "one-off" => Some(Self::OneOff),
            "market-crash" => Some(Self::MarketCrash),
            "inflation-rise" => Some(Self::InflationRise),
            "return-drop" => Some(Self::ReturnDrop),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::IncomeLoss => "Perdita di reddito",
            Self::SpendingRise => "Spesa in più",
            Self::OneOff => "Imprevisto una tantum",
            Self::MarketCrash => "Crollo dei mercati",
            Self::InflationRise => "Inflazione alta",
            Self::ReturnDrop => "Rendimento ridotto",
        }
    }
}

/// Uno shock di uno scenario «e se…» (PIA-9). I campi sono tutti
/// facoltativi tranne tipo e anno di inizio perché ogni tipo ne usa un
/// sottoinsieme: `amount` è la grandezza annua in euro di oggi (positiva)
/// per `IncomeLoss`/`SpendingRise` e l'importo firmato una tantum per
/// `OneOff`; `pct` è la frazione (0..1) per `MarketCrash` e lo scostamento
/// in punti percentuali (frazione) per `InflationRise`/`ReturnDrop`;
/// `duration_years` assente = fino a fine orizzonte (solo ricorrenti e
/// scostamenti parametrici); `recovery_pct`/`recovery_year` solo per
/// `MarketCrash`. La validazione dei sottoinsiemi spetta al motore
/// (`cifra-plan/src/scenario.rs`, E1–E4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shock {
    pub id: Uuid,
    pub kind: ShockKind,
    pub amount: Option<Money>,
    pub pct: Option<Decimal>,
    /// Anno del piano in cui lo shock inizia (1 = primo anno).
    pub start_year: u32,
    pub duration_years: Option<u32>,
    pub recovery_pct: Option<Decimal>,
    pub recovery_year: Option<u32>,
}

impl Shock {
    pub fn new(kind: ShockKind, start_year: u32) -> Self {
        Self {
            id: Uuid::now_v7(),
            kind,
            amount: None,
            pct: None,
            start_year,
            duration_years: None,
            recovery_pct: None,
            recovery_year: None,
        }
    }
}

/// Uno scenario «e se…» (PIA-9): un insieme nominato e salvato di shock
/// applicati al piano (linea della vita corrente). Lo scenario salva
/// solo gli shock: la base è sempre la linea della vita corrente al
/// momento del confronto (E5), così due scenari salvati sono sempre
/// confrontabili (stessi assi, stesse date) per costruzione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub id: Uuid,
    pub name: String,
    pub note: String,
    pub shocks: Vec<Shock>,
}

impl Scenario {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.into(),
            note: String::new(),
            shocks: Vec::new(),
        }
    }
}

/// Peso target per il ribilanciamento (calcolo, non raccomandazione).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllocationTarget {
    pub id: Uuid,
    pub label: String,
    /// Peso in forma decimale (0,60 = 60 %).
    pub weight: Decimal,
}

impl AllocationTarget {
    pub fn new(label: impl Into<String>, weight: Decimal) -> Self {
        Self {
            id: Uuid::now_v7(),
            label: label.into(),
            weight,
        }
    }
}

/// Stato di un batch di import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchStatus {
    Draft,
    Committed,
    Undone,
}

/// Batch di import: annullabile come blocco (ARCHITECTURE §11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportBatch {
    pub id: Uuid,
    pub source_name: String,
    pub format: String,
    pub imported_at: String,
    pub row_count: u32,
    pub status: BatchStatus,
}

/// Riga di anteprima di un import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRow {
    pub id: Uuid,
    pub batch_id: Uuid,
    pub booked_on: NaiveDate,
    pub amount: Money,
    pub description: String,
    pub payee: String,
    pub candidate_category_id: Option<CategoryId>,
    /// Impronta di deduplica (data + importo + descrizione normalizzata + conto).
    pub fingerprint: String,
    pub duplicate: bool,
}

/// Tipo di regola di categorizzazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    Contains,
    StartsWith,
    Exact,
}

/// Regola deterministica e spiegabile: nessuna euristica nascosta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryRule {
    pub id: Uuid,
    pub priority: i32,
    pub kind: RuleKind,
    pub pattern: String,
    pub category_id: CategoryId,
    pub min_minor: Option<i64>,
    pub max_minor: Option<i64>,
    pub enabled: bool,
}

impl CategoryRule {
    /// Verifica la regola; il motivo del match è restituito per la UI
    /// ("spiegabile": l'utente vede perché è stata proposta la categoria).
    pub fn matches(&self, description: &str, amount: &Money) -> bool {
        if !self.enabled {
            return false;
        }
        if let Some(min) = self.min_minor {
            if amount.minor() < min {
                return false;
            }
        }
        if let Some(max) = self.max_minor {
            if amount.minor() > max {
                return false;
            }
        }
        let haystack = description.to_lowercase();
        let needle = self.pattern.to_lowercase();
        match self.kind {
            RuleKind::Contains => haystack.contains(&needle),
            RuleKind::StartsWith => haystack.starts_with(&needle),
            RuleKind::Exact => haystack == needle,
        }
    }
}

/// Tipo di protezione registrata in archivio (INV-6, PAT-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InsuranceKind {
    Life,
    Disability,
    Liability,
    Home,
    Other,
}

impl InsuranceKind {
    /// Codice stabile usato da archivio, API e interfaccia.
    pub fn key(self) -> &'static str {
        match self {
            Self::Life => "life",
            Self::Disability => "disability",
            Self::Liability => "liability",
            Self::Home => "home",
            Self::Other => "other",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "life" => Some(Self::Life),
            "disability" => Some(Self::Disability),
            "liability" => Some(Self::Liability),
            "home" => Some(Self::Home),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Life => "Vita",
            Self::Disability => "Invalidità",
            Self::Liability => "Responsabilità civile",
            Self::Home => "Casa",
            Self::Other => "Altro",
        }
    }
}

/// Polizza registrata dall'utente. Il capitale è il massimale o la somma
/// assicurata; il premio è quello annuo. Una polizza senza `expires_on` resta
/// attiva finché la si cancella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsurancePolicy {
    pub id: Uuid,
    pub kind: InsuranceKind,
    pub insurer: String,
    pub capital: Money,
    pub premium: Money,
    pub starts_on: NaiveDate,
    pub expires_on: Option<NaiveDate>,
    pub note: String,
}

impl InsurancePolicy {
    /// Attiva alla data indicata: già iniziata e non ancora scaduta.
    pub fn is_active_on(&self, on: NaiveDate) -> bool {
        self.starts_on <= on && self.expires_on.is_none_or(|end| end >= on)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn budget_period_end_covers_months() {
        let budget = Budget::new(
            CategoryId::new(),
            NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
            3,
            Money::from_minor(50000, Currency::EUR),
        );
        assert_eq!(
            budget.period_end(),
            NaiveDate::from_ymd_opt(2027, 1, 31).unwrap()
        );
    }

    #[test]
    fn goal_gap_never_negative() {
        let mut goal = Goal::new(
            "Casa",
            Money::from_minor(30000000, Currency::EUR),
            NaiveDate::from_ymd_opt(2030, 1, 1).unwrap(),
        );
        goal.allocated = Money::from_minor(5000000, Currency::EUR);
        assert_eq!(goal.gap().unwrap().minor(), 25000000);
        goal.allocated = Money::from_minor(40000000, Currency::EUR);
        assert_eq!(goal.gap().unwrap().minor(), 0);
    }

    #[test]
    fn rules_are_deterministic_and_explainable() {
        let rule = CategoryRule {
            id: Uuid::now_v7(),
            priority: 10,
            kind: RuleKind::Contains,
            pattern: "supermercato".into(),
            category_id: CategoryId::new(),
            min_minor: None,
            max_minor: Some(0),
            enabled: true,
        };
        assert!(rule.matches(
            "SUPERMERCATO Esselunga",
            &Money::from_minor(-4500, Currency::EUR)
        ));
        assert!(!rule.matches("Supermercato", &Money::from_minor(4500, Currency::EUR)));
        assert!(!rule.matches("Farmacia", &Money::from_minor(-4500, Currency::EUR)));
    }

    #[test]
    fn lot_total_cost_includes_fees() {
        let mut lot = Lot::new(
            SecurityId::new(),
            AccountId::new(),
            Decimal::from_str("10").unwrap(),
            Decimal::from_str("100").unwrap(),
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 10).unwrap(),
        );
        lot.fees = Money::from_minor(500, Currency::EUR);
        assert_eq!(lot.total_cost().unwrap().minor(), 100500);
    }

    #[test]
    fn lot_quantity_at_date_subtracts_only_prior_disposals() {
        let lot = Lot::new(
            SecurityId::new(),
            AccountId::new(),
            Decimal::from_str("10").unwrap(),
            Decimal::from_str("100").unwrap(),
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 10).unwrap(),
        );
        let disposal = |day, qty| LotDisposal {
            id: Uuid::now_v7(),
            lot_id: lot.id,
            entry_id: None,
            qty: Decimal::from_str(qty).unwrap(),
            proceeds: Money::from_minor(0, Currency::EUR),
            method: CostMethod::Fifo,
            disposed_on: NaiveDate::from_ymd_opt(2025, 2, day).unwrap(),
        };
        let disposals = vec![disposal(10, "3"), disposal(20, "2")];
        assert_eq!(
            lot.qty_open_at(NaiveDate::from_ymd_opt(2025, 2, 15).unwrap(), &disposals),
            Decimal::from(7)
        );
        assert_eq!(
            lot.qty_open_at(NaiveDate::from_ymd_opt(2025, 2, 25).unwrap(), &disposals),
            Decimal::from(5)
        );
    }

    #[test]
    fn lot_events_restate_splits_and_partial_transfers_at_the_right_date() {
        let lot = Lot::new(
            SecurityId::new(),
            AccountId::new(),
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        );
        let disposal = LotDisposal {
            id: Uuid::now_v7(),
            lot_id: lot.id,
            entry_id: None,
            qty: Decimal::from(4),
            proceeds: Money::from_minor(0, Currency::EUR),
            method: CostMethod::Fifo,
            disposed_on: NaiveDate::from_ymd_opt(2025, 2, 1).unwrap(),
        };
        let split = LotSplit {
            id: Uuid::now_v7(),
            lot_id: lot.id,
            entry_id: None,
            ratio: Decimal::from(2),
            on: NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(),
        };
        let transfer = LotTransfer {
            id: Uuid::now_v7(),
            from_lot_id: lot.id,
            to_lot_id: crate::LotId::new(),
            qty: Decimal::from(2),
            on: NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(),
        };
        let disposals = [disposal];
        let splits = [split];
        let transfers = [transfer];
        let at = |day| NaiveDate::from_ymd_opt(2025, day, 15).unwrap();
        assert_eq!(
            lot.qty_open_at_with_events(at(1), &disposals, &splits, &transfers),
            Decimal::from(10)
        );
        assert_eq!(
            lot.qty_open_at_with_events(at(2), &disposals, &splits, &transfers),
            Decimal::from(6)
        );
        assert_eq!(
            lot.qty_open_at_with_events(at(3), &disposals, &splits, &transfers),
            Decimal::from(12)
        );
        assert_eq!(
            lot.qty_open_at_with_events(at(4), &disposals, &splits, &transfers),
            Decimal::from(10)
        );
        assert_eq!(lot.unit_cost_at(at(2), &splits), Decimal::from(100));
        assert_eq!(lot.unit_cost_at(at(3), &splits), Decimal::from(50));
    }
}
