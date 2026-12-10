//! Entità e invarianti del dominio Cifra (ADR 0004).
//!
//! Il cuore del sistema è la **partita doppia interna**: ogni operazione è una
//! [`JournalEntry`] bilanciata per valuta. L'interfaccia utente resta un registro
//! semplice ("da/a, importo, categoria"): la complessità contabile non arriva
//! mai all'utente, ma rendiconti, Sankey e patrimonio derivano dagli stessi
//! `posting` e devono quadrare al centesimo.
//!
//! Invariante verificata da [`JournalEntry::validate`] e da proptest:
//! per ogni scrittura e per ogni valuta, `Σ amount_minor == 0`.

#![forbid(unsafe_code)]

pub mod billing;
pub mod finance;
pub mod vault;

pub use billing::*;
pub use finance::*;
pub use vault::*;

use chrono::{Datelike, NaiveDate};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

/// Errori del dominio. Sono violazioni di invarianti, non errori di sistema.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("una scrittura deve avere almeno due righe (ne ha {0})")]
    TooFewPostings(usize),
    #[error("scrittura sbilanciata: Σ = {0} unità minori in {1}")]
    Unbalanced(i64, Currency),
    #[error("intervallo di date non valido: {0} → {1}")]
    InvalidPeriod(NaiveDate, NaiveDate),
    #[error("nome vuoto")]
    EmptyName,
    #[error("data di chiusura precedente all'apertura")]
    InvalidAccountDates,
    #[error("conto {0} referenziato ma inesistente")]
    MissingAccount(Uuid),
    #[error("impostazione del lotto senza quantità o prezzo unitario")]
    IncompleteLotPosting,
    #[error("quantità negativa in un lotto")]
    NegativeQuantity,
    #[error("errore di importo: {0}")]
    Money(#[from] MoneyError),
}

/// Identificativo UUIDv7 (ordinabile per tempo) di un conto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AccountId(pub Uuid);

/// Identificativo di una scrittura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntryId(pub Uuid);

/// Identificativo di una riga di scrittura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PostingId(pub Uuid);

/// Identificativo di un beneficiario/controparte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PayeeId(pub Uuid);

/// Identificativo di una categoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CategoryId(pub Uuid);

/// Identificativo di uno strumento finanziario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SecurityId(pub Uuid);

/// Identificativo di un lotto di acquisto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LotId(pub Uuid);

/// Identificativo di un'anagrafica cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CustomerId(pub Uuid);

/// Identificativo di una fattura gestionale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InvoiceId(pub Uuid);

macro_rules! id_type {
    ($name:ident) => {
        impl $name {
            /// Nuovo identificativo UUIDv7 (monotono, sync-ready).
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            pub fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            pub fn as_uuid(&self) -> &Uuid {
                &self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Ok(Self(Uuid::parse_str(value)?))
            }
        }
    };
}

id_type!(AccountId);
id_type!(EntryId);
id_type!(PostingId);
id_type!(PayeeId);
id_type!(CategoryId);
id_type!(SecurityId);
id_type!(LotId);
id_type!(CustomerId);
id_type!(InvoiceId);

/// Natura di un conto. Determina il segno normale del saldo e la collocazione
/// nei rendiconti (attivo/passivo → stato patrimoniale; entrata/uscita → conto
/// economico).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// Liquidità, investimenti, crediti.
    Asset,
    /// Mutui, prestiti, carte di credito.
    Liability,
    /// Stipendi, dividendi, cedole.
    Income,
    /// Spese.
    Expense,
    /// Patrimonio netto, conti tecnici di arrotondamento.
    Equity,
    /// Conto titoli (le posizioni vivono nei lotti).
    SecurityHolding,
}

impl AccountKind {
    /// I conti di stato patrimoniale compongono il patrimonio netto.
    pub fn is_balance_sheet(self) -> bool {
        matches!(
            self,
            Self::Asset | Self::Liability | Self::Equity | Self::SecurityHolding
        )
    }

    /// I conti economici compongono il rendiconto.
    pub fn is_income_statement(self) -> bool {
        matches!(self, Self::Income | Self::Expense)
    }

    /// Segno con cui il saldo contribuisce al patrimonio netto.
    pub fn net_worth_sign(self) -> i64 {
        match self {
            Self::Liability => -1,
            Self::Equity => -1,
            _ => 1,
        }
    }
}

/// Conto: contenitore di valore. `parent_id` costruisce l'albero delle categorie
/// e dei gruppi di conti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: AccountId,
    pub parent_id: Option<AccountId>,
    pub kind: AccountKind,
    pub name: String,
    pub currency: Currency,
    pub opened_on: NaiveDate,
    pub closed_on: Option<NaiveDate>,
    /// Se true il conto si mostra in Panoramica e nei totali principali.
    pub in_overview: bool,
}

impl Account {
    pub fn new(
        kind: AccountKind,
        name: impl Into<String>,
        currency: Currency,
        opened_on: NaiveDate,
    ) -> Self {
        Self {
            id: AccountId::new(),
            parent_id: None,
            kind,
            name: name.into(),
            currency,
            opened_on,
            closed_on: None,
            in_overview: true,
        }
    }

    pub fn validate(&self) -> Result<(), DomainError> {
        if self.name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        if let Some(closed) = self.closed_on {
            if closed < self.opened_on {
                return Err(DomainError::InvalidAccountDates);
            }
        }
        Ok(())
    }
}

/// Stato di riconciliazione di una scrittura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EntryStatus {
    #[default]
    Pending,
    Cleared,
    Reconciled,
}

/// Origine della scrittura: serve per l'audit trail ("chi/quando/cosa/da dove").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EntrySource {
    #[default]
    Manual,
    Import,
    Rule,
    System,
}

/// Riga di una scrittura: importo esatto in una valuta, più — solo per i titoli —
/// quantità, prezzo unitario e lotto di riferimento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Posting {
    pub id: PostingId,
    pub entry_id: EntryId,
    pub account_id: AccountId,
    pub amount: Money,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    pub fx_rate: Option<Decimal>,
    pub lot_id: Option<LotId>,
    /// Categoria analitica (facoltativa: le scritture di giro non ne hanno).
    pub category_id: Option<CategoryId>,
}

impl Posting {
    pub fn new(entry_id: EntryId, account_id: AccountId, amount: Money) -> Self {
        Self {
            id: PostingId::new(),
            entry_id,
            account_id,
            amount,
            quantity: None,
            unit_price: None,
            fx_rate: None,
            lot_id: None,
            category_id: None,
        }
    }

    pub fn with_category(mut self, category: CategoryId) -> Self {
        self.category_id = Some(category);
        self
    }

    pub fn with_security(
        mut self,
        quantity: Decimal,
        unit_price: Decimal,
        lot: Option<LotId>,
    ) -> Self {
        self.quantity = Some(quantity);
        self.unit_price = Some(unit_price);
        self.lot_id = lot;
        self
    }

    pub fn validate_security(&self) -> Result<(), DomainError> {
        match (self.quantity, self.unit_price) {
            (Some(qty), Some(_)) => {
                if qty.is_sign_negative() {
                    return Err(DomainError::NegativeQuantity);
                }
                Ok(())
            }
            (None, None) => Ok(()),
            _ => Err(DomainError::IncompleteLotPosting),
        }
    }
}

/// Scrittura contabile bilanciata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: EntryId,
    pub booked_on: NaiveDate,
    pub value_on: NaiveDate,
    pub payee_id: Option<PayeeId>,
    pub memo: String,
    pub status: EntryStatus,
    pub source: EntrySource,
    pub import_batch_id: Option<Uuid>,
    pub postings: Vec<Posting>,
}

impl JournalEntry {
    /// Crea una scrittura già bilanciata a partire da due righe opposte.
    /// È il costruttore usato dalla UI per "da/a, importo, categoria": la
    /// possibilità di scrivere qualcosa di sbilanciato non esiste nell'API.
    pub fn transfer(
        booked_on: NaiveDate,
        from: AccountId,
        to: AccountId,
        amount: Money,
        memo: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let id = EntryId::new();
        let entry = Self {
            id,
            booked_on,
            value_on: booked_on,
            payee_id: None,
            memo: memo.into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings: vec![
                Posting::new(id, from, amount),
                Posting::new(id, to, amount.checked_neg()?),
            ],
        };
        entry.validate()?;
        Ok(entry)
    }

    /// Verifica l'invariante di partita doppia su ogni valuta.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.postings.len() < 2 {
            return Err(DomainError::TooFewPostings(self.postings.len()));
        }
        let mut totals: BTreeMap<Currency, i128> = BTreeMap::new();
        for posting in &self.postings {
            posting.validate_security()?;
            *totals.entry(posting.amount.currency()).or_default() +=
                i128::from(posting.amount.minor());
        }
        for (currency, total) in totals {
            if total != 0 {
                let minor = i64::try_from(total)
                    .map_err(|_| DomainError::Unbalanced(i64::MAX, currency))?;
                return Err(DomainError::Unbalanced(minor, currency));
            }
        }
        Ok(())
    }

    /// Totale dei movimenti su un conto (positivo se il conto è in dare).
    pub fn total_for(&self, account: AccountId) -> Result<Money, DomainError> {
        let currency = self
            .postings
            .first()
            .map(|p| p.amount.currency())
            .unwrap_or(Currency::EUR);
        let mut total = Money::zero(currency);
        for posting in self.postings.iter().filter(|p| p.account_id == account) {
            total = total.checked_add(posting.amount)?;
        }
        Ok(total)
    }

    /// Importo "forte" della scrittura: la somma dei soli movimenti in dare.
    pub fn gross_amount(&self) -> Result<Money, DomainError> {
        let currency = self
            .postings
            .first()
            .map(|p| p.amount.currency())
            .unwrap_or(Currency::EUR);
        let mut total = Money::zero(currency);
        for posting in self.postings.iter().filter(|p| p.amount.is_positive()) {
            total = total.checked_add(posting.amount)?;
        }
        Ok(total)
    }
}

/// Intervallo `[inizio, fine]` inclusivo con la valuta di riferimento scelta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl Period {
    pub fn new(start: NaiveDate, end: NaiveDate) -> Result<Self, DomainError> {
        if end < start {
            return Err(DomainError::InvalidPeriod(start, end));
        }
        Ok(Self { start, end })
    }

    /// Mese di calendario completo.
    pub fn month(year: i32, month: u32) -> Result<Self, DomainError> {
        let start = NaiveDate::from_ymd_opt(year, month, 1)
            .ok_or(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX))?;
        let next = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)
        }
        .ok_or(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX))?;
        Ok(Self {
            start,
            end: next.pred_opt().unwrap_or(start),
        })
    }

    /// Anno di calendario completo.
    pub fn year(year: i32) -> Result<Self, DomainError> {
        Self::new(
            NaiveDate::from_ymd_opt(year, 1, 1)
                .ok_or(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX))?,
            NaiveDate::from_ymd_opt(year, 12, 31)
                .ok_or(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX))?,
        )
    }

    /// Trimestre di calendario completo (1 = gennaio–marzo).
    pub fn quarter(year: i32, quarter: u32) -> Result<Self, DomainError> {
        if !(1..=4).contains(&quarter) {
            return Err(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX));
        }
        let first = (quarter - 1) * 3 + 1;
        let start = Self::month(year, first)?;
        let end = Self::month(year, first + 2)?.end;
        Self::new(start.start, end)
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        date >= self.start && date <= self.end
    }

    pub fn days(&self) -> i64 {
        (self.end - self.start).num_days() + 1
    }

    /// Periodo precedente di pari durata, immediatamente antecedente.
    pub fn previous(&self) -> Result<Self, DomainError> {
        let days = self.days();
        let end = self
            .start
            .pred_opt()
            .ok_or(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX))?;
        let start = end
            .checked_sub_days(chrono::Days::new((days - 1) as u64))
            .ok_or(DomainError::InvalidPeriod(NaiveDate::MIN, NaiveDate::MAX))?;
        Self::new(start, end)
    }

    /// Etichetta italiana per la UI ("gennaio 2026", "2026", "01/01/2026 – 31/03/2026").
    pub fn label_it(&self) -> String {
        const MONTHS: [&str; 12] = [
            "gennaio",
            "febbraio",
            "marzo",
            "aprile",
            "maggio",
            "giugno",
            "luglio",
            "agosto",
            "settembre",
            "ottobre",
            "novembre",
            "dicembre",
        ];
        if self.start.day() == 1
            && self.end.year() == self.start.year()
            && self.end.month() == self.start.month()
            && self.end
                == Period::month(self.start.year(), self.start.month())
                    .map(|p| p.end)
                    .unwrap_or(self.end)
        {
            return format!(
                "{} {}",
                MONTHS[(self.start.month() - 1) as usize],
                self.start.year()
            );
        }
        if self.start.month() == 1
            && self.start.day() == 1
            && self.end.month() == 12
            && self.end.day() == 31
            && self.start.year() == self.end.year()
        {
            return self.start.year().to_string();
        }
        let quarter = (self.start.month() - 1) / 3 + 1;
        if self.start.day() == 1
            && Period::quarter(self.start.year(), quarter)
                .map(|period| period.end == self.end)
                .unwrap_or(false)
        {
            const NAMES: [&str; 4] = ["primo", "secondo", "terzo", "quarto"];
            return format!(
                "{} trimestre {}",
                NAMES[(quarter - 1) as usize],
                self.start.year()
            );
        }
        format!(
            "{:02}/{:02}/{} – {:02}/{:02}/{}",
            self.start.day(),
            self.start.month(),
            self.start.year(),
            self.end.day(),
            self.end.month(),
            self.end.year()
        )
    }
}

/// Natura di una categoria analitica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CategoryKind {
    Income,
    Expense,
    Transfer,
    Other,
}

/// Categoria analitica (albero a un livello di profondità arbitraria).
/// `essential` alimenta il fondo di emergenza (DOMAIN §10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: CategoryId,
    pub parent_id: Option<CategoryId>,
    pub name: String,
    pub kind: CategoryKind,
    pub essential: bool,
}

impl Category {
    pub fn new(kind: CategoryKind, name: impl Into<String>) -> Self {
        Self {
            id: CategoryId::new(),
            parent_id: None,
            name: name.into(),
            kind,
            essential: false,
        }
    }

    pub fn essential(mut self) -> Self {
        self.essential = true;
        self
    }
}

/// Nomi dei conti tecnici. Le differenze di arrotondamento non finiscono mai in
/// una categoria dell'utente: vanno qui, con una soglia monitorata.
pub mod tech_accounts {
    /// Conto di patrimonio netto per gli arrotondamenti.
    pub const ROUNDING_NAME: &str = "Patrimonio:Arrotondamenti";
    /// Conto di conversione per i cambi multi-valuta (modello a conti).
    pub const FX_NAME: &str = "Patrimonio:Conversione valuta";
}

/// Conversione esplicita: `importo_base = importo × tasso(data)`, arrotondata
/// una sola volta con la politica indicata (DOMAIN §2).
pub fn convert(
    amount: Money,
    rate: Decimal,
    target: Currency,
    policy: RoundingPolicy,
) -> Result<Money, MoneyError> {
    let major = amount.to_decimal() * rate;
    Money::from_major(major, target, policy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data di test valida")
    }

    #[test]
    fn transfer_is_balanced() {
        let entry = JournalEntry::transfer(
            date(2026, 1, 15),
            AccountId::new(),
            AccountId::new(),
            Money::from_minor(200000, Currency::EUR),
            "Stipendio gennaio",
        )
        .expect("scrittura valida");
        assert_eq!(entry.postings.len(), 2);
        assert!(entry.validate().is_ok());
        assert_eq!(entry.gross_amount().unwrap().minor(), 200000);
    }

    #[test]
    fn unbalanced_entry_is_rejected() {
        let entry = JournalEntry::transfer(
            date(2026, 1, 15),
            AccountId::new(),
            AccountId::new(),
            Money::from_minor(100, Currency::EUR),
            "x",
        )
        .unwrap();
        let mut broken = entry.clone();
        broken.postings.pop();
        assert!(matches!(
            broken.validate(),
            Err(DomainError::TooFewPostings(1))
        ));
        let mut broken = entry;
        broken.postings[1].amount = Money::from_minor(-99, Currency::EUR);
        assert!(matches!(
            broken.validate(),
            Err(DomainError::Unbalanced(1, _))
        ));
    }

    #[test]
    fn period_labels_and_navigation() {
        let march = Period::month(2026, 3).unwrap();
        assert_eq!(march.start, date(2026, 3, 1));
        assert_eq!(march.end, date(2026, 3, 31));
        assert_eq!(march.label_it(), "marzo 2026");
        assert_eq!(march.days(), 31);
        let previous = march.previous().unwrap();
        assert_eq!(previous.end, date(2026, 2, 28));
        assert!(Period::year(2026).unwrap().label_it() == "2026");
        let fourth = Period::quarter(2026, 4).unwrap();
        assert_eq!(fourth.start, date(2026, 10, 1));
        assert_eq!(fourth.end, date(2026, 12, 31));
        assert_eq!(fourth.label_it(), "quarto trimestre 2026");
        assert!(Period::quarter(2026, 5).is_err());
        assert!(Period::new(date(2026, 2, 1), date(2026, 1, 1)).is_err());
    }

    #[test]
    fn conversion_is_single_rounded() {
        let eur = Money::from_minor(10000, Currency::EUR);
        let usd = convert(
            eur,
            Decimal::from_str("1.0842").unwrap(),
            Currency::USD,
            RoundingPolicy::HalfEven,
        )
        .unwrap();
        assert_eq!(usd.minor(), 10842);
    }

    proptest! {
        #[test]
        fn any_balanced_entry_validates(amounts in proptest::collection::vec(-50000_i64..50000, 2..8)) {
            let id = EntryId::new();
            let postings: Vec<Posting> = amounts
                .iter()
                .map(|minor| Posting::new(id, AccountId::new(), Money::from_minor(*minor, Currency::EUR)))
                .collect();
            let mut entry = JournalEntry {
                id,
                booked_on: date(2026, 1, 1),
                value_on: date(2026, 1, 1),
                payee_id: None,
                memo: String::new(),
                status: EntryStatus::Cleared,
                source: EntrySource::Manual,
                import_batch_id: None,
                postings,
            };
            // Bilancio artificialmente l'ultima riga e verifico che passi.
            let total: i64 = entry.postings.iter().map(|p| p.amount.minor()).sum();
            let last = entry.postings.len() - 1;
            entry.postings[last].amount =
                Money::from_minor(entry.postings[last].amount.minor() - total, Currency::EUR);
            prop_assert!(entry.validate().is_ok());
        }

        #[test]
        fn shifting_one_posting_always_breaks_balance(delta in 1_i64..10000) {
            let entry = JournalEntry::transfer(
                date(2026, 1, 1),
                AccountId::new(),
                AccountId::new(),
                Money::from_minor(5000, Currency::EUR),
                "prova",
            ).unwrap();
            let mut broken = entry;
            broken.postings[0].amount =
                Money::from_minor(broken.postings[0].amount.minor() + delta, Currency::EUR);
            prop_assert!(broken.validate().is_err());
        }
    }
}
