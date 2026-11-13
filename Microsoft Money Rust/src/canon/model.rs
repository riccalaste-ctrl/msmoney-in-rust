//! Tipi del formato canonico X (`money-archive/v0`).
//!
//! Il contratto è in `CONTRATTO_X.md`: qui c'è solo la sua forma. Le entità
//! sono un oggetto estensibile: una chiave futura viene conservata e ignorata
//! dal confronto, mai scartata.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

fn is_false(value: &bool) -> bool {
    !*value
}
use std::collections::BTreeMap;

pub const SCHEMA: &str = "money-archive/v0";
pub const GENERATOR_NAME: &str = "money-canon";
pub const GENERATOR_VERSION: &str = "0.1.0";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Canon {
    pub meta: Meta,
    pub entities: Entities,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raw_tables: Vec<RawTable>,
    /// Righe di tabelle modellate che non producono un'entità: trasporto, non
    /// verifica (contratto §8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmapped_rows: Vec<UnmappedRow>,
    #[serde(default)]
    pub coverage: Vec<Coverage>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Meta {
    pub schema: String,
    pub created_at: String,
    pub source: Source,
    pub generator: Generator,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Source {
    /// `mny` (originale) o `db` (replica).
    pub kind: String,
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Generator {
    pub name: String,
    pub version: String,
}

/// Entità del formato. Le chiavi non previste restano in `other` (round-trip).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Entities {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub transactions: Vec<Transaction>,
    #[serde(default)]
    pub splits: Vec<Split>,
    #[serde(default)]
    pub securities: Vec<Security>,
    #[serde(default)]
    pub prices: Vec<Price>,
    #[serde(default)]
    pub payees: Vec<Payee>,
    #[serde(default)]
    pub budgets: Vec<Budget>,
    #[serde(default)]
    pub scheduled: Vec<Scheduled>,
    #[serde(default)]
    pub scheduled_occurrences: Vec<ScheduledOccurrence>,
    #[serde(default)]
    pub parties: Vec<Party>,
    #[serde(default)]
    pub invoices: Vec<Invoice>,
    #[serde(default)]
    pub invoice_lines: Vec<InvoiceLine>,
    #[serde(default)]
    pub invoice_payments: Vec<InvoicePayment>,
    #[serde(default)]
    pub lots: Vec<Lot>,
    #[serde(default)]
    pub positions: Vec<Position>,
    #[serde(default)]
    pub investment_txs: Vec<InvestmentTx>,
    #[serde(default)]
    pub loans: Vec<Loan>,
    #[serde(flatten)]
    pub other: BTreeMap<String, Json>,
}

/// Denaro esatto: intero nella scala dichiarata, mai `f64`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Money {
    pub amount: i64,
    pub scale: u32,
    pub currency: String,
}

impl Money {
    pub fn new(amount: i64, scale: u32, currency: &str) -> Self {
        Self {
            amount,
            scale,
            currency: currency.to_ascii_uppercase(),
        }
    }

    /// Valore nella scala 1/10000 usata dallo storage X. `None` se la scala
    /// non è rappresentabile senza perdita.
    pub fn x4(&self) -> Option<i64> {
        if self.scale > 4 {
            return None;
        }
        self.amount.checked_mul(10i64.checked_pow(4 - self.scale)?)
    }

    /// Centesimi per la UI, arrotondati al centesimo più vicino. La precisione
    /// originale resta in `x4`: questa conversione serve solo alla visualizzazione.
    pub fn cents(&self) -> i64 {
        if self.scale <= 2 {
            return self.amount.saturating_mul(10i64.pow(2 - self.scale));
        }
        let factor = 10i64.pow(self.scale - 2);
        let whole = self.amount / factor;
        let rest = self.amount % factor;
        if rest.abs() * 2 >= factor {
            whole + self.amount.signum()
        } else {
            whole
        }
    }

    /// Confronto esatto con scale diverse: interi, nessun arrotondamento.
    /// `None` se la valuta non coincide.
    pub fn same_value(&self, other: &Money) -> Option<bool> {
        if self.currency != other.currency {
            return None;
        }
        let scale = self.scale.max(other.scale);
        let left = self.amount as i128 * 10i128.pow(scale - self.scale);
        let right = other.amount as i128 * 10i128.pow(scale - other.scale);
        Some(left == right)
    }

    pub fn text(&self) -> String {
        format!("{}e-{} {}", self.amount, self.scale, self.currency)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DateKind {
    Date,
    Timestamp,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DateValue {
    pub kind: DateKind,
    pub iso: String,
}

impl DateValue {
    pub fn date(iso: impl Into<String>) -> Self {
        Self {
            kind: DateKind::Date,
            iso: iso.into(),
        }
    }
}

/// Riferimento a un'entità: `source` è l'id della sorgente, `key` la chiave di
/// confronto (contratto §6).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct EntityRef {
    pub source: Option<i64>,
    pub key: String,
}

impl EntityRef {
    pub fn id(source: i64) -> Self {
        Self {
            source: Some(source),
            key: format!("id:{source}"),
        }
    }

    pub fn by_name(name: &str) -> Self {
        Self {
            source: None,
            key: format!("name:{name}"),
        }
    }
}

/// Colonna di una tabella modellata che X non modella: trasporto, non verifica.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ExtraField {
    pub column: String,
    pub kind: String,
    pub value: Json,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Account {
    pub id: EntityRef,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub opening_balance: Option<Money>,
    pub closed: bool,
    pub institution: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Category {
    pub id: EntityRef,
    pub name: String,
    pub parent_id: Option<EntityRef>,
    pub vat_rate: f64,
    /// `hcat.lType`: tipo reale della categoria (0/1 spesa, 2/3 reddito sugli
    /// archivi misurati). Non è un'euristica: viene dalla sorgente.
    #[serde(default)]
    pub l_type: Option<i64>,
    #[serde(default)]
    pub hct: Option<i64>,
    #[serde(default)]
    pub n_level: Option<i64>,
    #[serde(default)]
    pub tax: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Transaction {
    pub id: EntityRef,
    pub account_id: EntityRef,
    pub date: Option<DateValue>,
    pub amount: Option<Money>,
    pub payee: Option<EntityRef>,
    pub category_id: Option<EntityRef>,
    pub memo: String,
    pub number: String,
    pub cleared: bool,
    pub transfer_account_id: Option<EntityRef>,
    pub security_id: Option<EntityRef>,
    pub vat: Option<Money>,
    pub vat_user: Option<Money>,
    /// Le date dell'originale che la replica non aveva (`htrn.dtSent`,
    /// `dtCleared`, `dtPost`). `date` resta la data di registrazione (`dt`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_sent: Option<DateValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_cleared: Option<DateValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_post: Option<DateValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Split {
    pub id: EntityRef,
    pub transaction_id: EntityRef,
    pub position: i64,
    pub category_id: Option<EntityRef>,
    pub amount: Option<Money>,
    pub memo: String,
    /// Il padre non è una transazione importabile: la frazione è conservata
    /// in `tx_split_orphans` e non deve essere confusa con una frazione
    /// normale. Il valore è derivato, non un dato inventato.
    #[serde(default, skip_serializing_if = "is_false")]
    pub orphan: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Security {
    pub id: EntityRef,
    pub symbol: String,
    pub name: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Price {
    pub security_id: EntityRef,
    pub date: Option<DateValue>,
    pub value: Option<Money>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Payee {
    pub id: EntityRef,
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Serie ricorrente di `htrn` (`frq`): modello di scadenza, non operazione.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Scheduled {
    pub id: EntityRef,
    pub account_id: EntityRef,
    pub date: Option<DateValue>,
    pub amount: Option<Money>,
    pub payee: Option<EntityRef>,
    pub category_id: Option<EntityRef>,
    pub recurrence: String,
    pub every: u32,
    pub remaining: Option<u32>,
    pub memo: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Occorrenza di una serie (`htrn` con `grftt & 0x1000`): non è nel saldo,
/// ma è un fatto della serie e va conservata con il suo collegamento.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct ScheduledOccurrence {
    pub id: EntityRef,
    pub series_id: Option<EntityRef>,
    pub account_id: Option<EntityRef>,
    pub date: Option<DateValue>,
    pub amount: Option<Money>,
    pub payee: Option<EntityRef>,
    pub category_id: Option<EntityRef>,
    pub registered: bool,
    pub memo: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Cliente o fornitore delle fatture (`hUKInvCustomer`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Party {
    pub id: EntityRef,
    pub name: String,
    pub vat_number: String,
    pub tax_code: String,
    pub address: String,
    pub email: String,
    pub supplier: bool,
    pub code: String,
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Testata fattura (`hUKInvForm`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Invoice {
    pub id: EntityRef,
    pub kind: String,
    pub party_id: Option<EntityRef>,
    pub number: String,
    pub date: Option<DateValue>,
    pub due_date: Option<DateValue>,
    pub paid: bool,
    pub notes: String,
    pub hidden: bool,
    pub total: Option<Money>,
    pub paid_amount: Option<Money>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Riga fattura (`hUKInvOrderLine`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct InvoiceLine {
    pub id: EntityRef,
    pub invoice_id: EntityRef,
    pub description: String,
    pub quantity: f64,
    pub unit_price: Option<Money>,
    pub vat_rate: f64,
    pub line_balance: Option<Money>,
    pub item_code: String,
    pub unit: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Pagamento fattura (`hUKInvPayments`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct InvoicePayment {
    pub id: EntityRef,
    pub invoice_id: EntityRef,
    pub date: Option<DateValue>,
    pub amount: Option<Money>,
    pub account: String,
    pub category: String,
    pub subcategory: String,
    pub tx_id: Option<i64>,
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Lotto di titoli (`hlot`): il costo e la commissione vengono dall'operazione
/// di acquisto collegata, non da una stima.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Lot {
    pub id: EntityRef,
    pub buy_tx: Option<EntityRef>,
    pub sell_tx: Option<EntityRef>,
    pub quantity: f64,
    pub account_id: Option<EntityRef>,
    pub security_id: Option<EntityRef>,
    pub buy_date: Option<DateValue>,
    pub sell_date: Option<DateValue>,
    pub open_tx: Option<EntityRef>,
    pub close_tx: Option<EntityRef>,
    pub open_date: Option<DateValue>,
    pub close_date: Option<DateValue>,
    pub lot_type: i64,
    pub cost: Option<Money>,
    pub fee: Option<Money>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Giacenza per conto/titolo (`hsoq`); `account_id` nullo è il totale del
/// monitoraggio, una riga che l'originale conserva e che non va confusa con
/// una posizione di conto.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Position {
    pub id: EntityRef,
    pub security_id: EntityRef,
    pub account_id: Option<EntityRef>,
    pub quantity: f64,
    pub mco_id: Option<i64>,
    pub serial_date: Option<DateValue>,
    pub updated: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Movimento di investimento (`htrn` con `hsec`). `id` usa la chiave
/// `tx:<htrn>`, così la replica può allinearlo a `investment_tx.tx_id`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct InvestmentTx {
    pub id: EntityRef,
    pub account_id: EntityRef,
    pub security_id: EntityRef,
    pub date: Option<DateValue>,
    pub kind: String,
    pub shares: f64,
    pub price: Option<Money>,
    pub fee: Option<Money>,
    pub amount: Option<Money>,
    pub memo: String,
    pub tx_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

/// Condizioni di un conto prestito (`hacct` con piano debito).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Loan {
    pub id: EntityRef,
    pub account_id: EntityRef,
    pub principal: Option<Money>,
    pub annual_rate: f64,
    pub rate_user: Option<f64>,
    pub months: u32,
    pub method: String,
    pub start_date: Option<DateValue>,
    pub payment: Option<Money>,
    pub balloon: Option<Money>,
    pub other_expenses: Option<Money>,
    pub interest_category: Option<EntityRef>,
    pub principal_category: Option<EntityRef>,
    pub service_category: Option<EntityRef>,
    pub paid: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Budget {
    pub category_id: EntityRef,
    /// Anno del bilancio (`hbgt.dtStart` nell'originale, `budget_years` nella
    /// replica). Il preventivo di Money è annuale, non mensile.
    #[serde(default = "default_year")]
    pub year: i64,
    pub monthly: Option<Money>,
    pub occasional: Option<Money>,
    /// Dodici rate annuali (`amt1…amt12`), nell'ordine di calendario.
    #[serde(default)]
    pub months: Vec<Option<Money>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct UnmappedRow {
    pub table: String,
    pub reason: String,
    pub data: BTreeMap<String, Json>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RawTable {
    pub name: String,
    pub rows: usize,
    pub columns: Vec<RawColumn>,
    pub data: Vec<Vec<Json>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RawColumn {
    pub name: String,
    pub kind: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoverageStatus {
    Covered,
    /// Entità prodotta e confrontata nei campi modellati, ma la sorgente ha
    /// colonne che X non confronta (vivono in `extra`). Non è verde piena.
    Partial,
    NotCovered,
    Blocked,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Coverage {
    pub entity: String,
    pub status: CoverageStatus,
    pub reason: String,
    /// Campi modellati e totale dei campi della sorgente (per la copertura
    /// per campo). Zero quando la sorgente non li dichiara.
    #[serde(default)]
    pub modeled_fields: usize,
    #[serde(default)]
    pub total_fields: usize,
    /// Campi trasportati in `extra` che il confronto non guarda.
    #[serde(default)]
    pub extra_fields: usize,
}

fn default_year() -> i64 {
    2000
}

fn max_extra(iter: impl Iterator<Item = usize>) -> usize {
    iter.max().unwrap_or(0)
}

impl Canon {
    /// Copertura per campo: un'entità con colonne trasportate in `extra` non è
    /// verde piena, è `PARTIAL`. I conteggi vengono dalla sorgente, non da una
    /// stima: `modeled` sono i campi che X confronta, `extra` quelli trasportati.
    pub fn set_coverage_counts(&mut self) {
        let counts: BTreeMap<&str, (usize, usize)> = BTreeMap::from([
            ("accounts", (12, max_extra(self.entities.accounts.iter().map(|a| a.extra.len())))),
            ("categories", (8, max_extra(self.entities.categories.iter().map(|c| c.extra.len())))),
            ("transactions", (19, max_extra(self.entities.transactions.iter().map(|t| t.extra.len())))),
            ("splits", (5, max_extra(self.entities.splits.iter().map(|s| s.extra.len())))),
            ("securities", (4, max_extra(self.entities.securities.iter().map(|s| s.extra.len())))),
            ("prices", (3, max_extra(self.entities.prices.iter().map(|p| p.extra.len())))),
            ("payees", (2, max_extra(self.entities.payees.iter().map(|p| p.extra.len())))),
            ("budgets", (16, max_extra(self.entities.budgets.iter().map(|b| b.extra.len())))),
            ("scheduled", (9, max_extra(self.entities.scheduled.iter().map(|s| s.extra.len())))),
            (
                "scheduled_occurrences",
                (9, max_extra(self.entities.scheduled_occurrences.iter().map(|s| s.extra.len()))),
            ),
            ("parties", (9, max_extra(self.entities.parties.iter().map(|p| p.extra.len())))),
            ("invoices", (11, max_extra(self.entities.invoices.iter().map(|i| i.extra.len())))),
            (
                "invoice_lines",
                (9, max_extra(self.entities.invoice_lines.iter().map(|l| l.extra.len()))),
            ),
            (
                "invoice_payments",
                (9, max_extra(self.entities.invoice_payments.iter().map(|p| p.extra.len()))),
            ),
            ("lots", (13, max_extra(self.entities.lots.iter().map(|l| l.extra.len())))),
            (
                "positions",
                (6, max_extra(self.entities.positions.iter().map(|p| p.extra.len()))),
            ),
            (
                "investment_txs",
                (11, max_extra(self.entities.investment_txs.iter().map(|t| t.extra.len()))),
            ),
            ("loans", (16, max_extra(self.entities.loans.iter().map(|l| l.extra.len())))),
        ]);
        for c in &mut self.coverage {
            if let Some((modeled, extra)) = counts.get(c.entity.as_str()) {
                c.modeled_fields = *modeled;
                c.extra_fields = *extra;
                c.total_fields = modeled + extra;
                if c.status == CoverageStatus::Covered && *extra > 0 {
                    c.status = CoverageStatus::Partial;
                }
            }
        }
    }

    pub fn new(created_at: impl Into<String>, source: Source) -> Self {
        Self {
            meta: Meta {
                schema: SCHEMA.into(),
                created_at: created_at.into(),
                source,
                generator: Generator {
                    name: GENERATOR_NAME.into(),
                    version: GENERATOR_VERSION.into(),
                },
            },
            entities: Entities::default(),
            raw_tables: Vec::new(),
            unmapped_rows: Vec::new(),
            coverage: Vec::new(),
        }
    }

    /// Ordine deterministico (regola N5): entità per chiave, tabelle per nome.
    pub fn sort(&mut self) {
        let e = &mut self.entities;
        e.accounts.sort_by(|a, b| a.id.cmp(&b.id));
        e.categories.sort_by(|a, b| a.id.cmp(&b.id));
        e.transactions.sort_by(|a, b| a.id.cmp(&b.id));
        e.splits.sort_by(|a, b| a.id.cmp(&b.id));
        e.securities.sort_by(|a, b| a.id.cmp(&b.id));
        e.prices.sort_by(|a, b| {
            (a.security_id.clone(), a.date.as_ref().map(|d| d.iso.clone()))
                .cmp(&(b.security_id.clone(), b.date.as_ref().map(|d| d.iso.clone())))
        });
        e.payees.sort_by(|a, b| a.id.cmp(&b.id));
        e.budgets.sort_by(|a, b| a.category_id.cmp(&b.category_id));
        e.scheduled.sort_by(|a, b| a.id.cmp(&b.id));
        e.scheduled_occurrences.sort_by(|a, b| a.id.cmp(&b.id));
        e.parties.sort_by(|a, b| a.id.cmp(&b.id));
        e.invoices.sort_by(|a, b| a.id.cmp(&b.id));
        e.invoice_lines.sort_by(|a, b| a.id.cmp(&b.id));
        e.invoice_payments.sort_by(|a, b| a.id.cmp(&b.id));
        e.lots.sort_by(|a, b| a.id.cmp(&b.id));
        e.positions.sort_by(|a, b| a.id.cmp(&b.id));
        e.investment_txs.sort_by(|a, b| a.id.cmp(&b.id));
        e.loans.sort_by(|a, b| a.id.cmp(&b.id));
        self.raw_tables.sort_by(|a, b| a.name.cmp(&b.name));
        self.unmapped_rows
            .sort_by(|a, b| (&a.table, &a.reason).cmp(&(&b.table, &b.reason)));
        self.coverage.sort_by(|a, b| a.entity.cmp(&b.entity));
    }

    pub fn coverage_of(&self, entity: &str) -> Option<&Coverage> {
        self.coverage.iter().find(|c| c.entity == entity)
    }
}
