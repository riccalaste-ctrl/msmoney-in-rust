//! Motore di rendiconti e analisi.
//!
//! Tutto deriva dagli stessi `posting`: se il Sankey e il rendiconto non
//! quadrano al centesimo, è un bug di questo crate. Le funzioni qui non
//! contengono logica fiscale né raccomandazioni: producono numeri verificabili.

#![forbid(unsafe_code)]

use chrono::{Datelike, Months, NaiveDate};
use cifra_domain::{
    AccountKind, Budget, CategoryId, CategoryKind, CustomerId, InvoiceId, InvoiceStatus, Period,
};
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::{OverviewFact, Store, StoreError};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, HashMap, HashSet};
use thiserror::Error;

/// Errori del motore.
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("dominio: {0}")]
    Domain(#[from] cifra_domain::DomainError),
    #[error("importo: {0}")]
    Money(#[from] cifra_money::MoneyError),
    #[error("cambio mancante {0}→{1} al {2}")]
    MissingFx(String, String, NaiveDate),
    #[error("parametro non valido: {0}")]
    Invalid(String),
}

/// Converte un importo nella valuta di riferimento usando il tasso storico.
/// Regola: la conversione è esplicita e l'assenza del tasso è un errore, mai un
/// valore plausibile inventato.
pub fn to_base(
    store: &Store,
    amount: Money,
    base: Currency,
    on: NaiveDate,
) -> Result<Money, EngineError> {
    if amount.currency() == base {
        return Ok(amount);
    }
    if amount.is_zero() {
        return Ok(Money::zero(base));
    }
    let rate = store.fx_at(amount.currency(), base, on)?.ok_or_else(|| {
        EngineError::MissingFx(
            amount.currency().code().to_string(),
            base.code().to_string(),
            on,
        )
    })?;
    Ok(cifra_domain::convert(
        amount,
        rate,
        base,
        RoundingPolicy::HalfEven,
    )?)
}

// ---------------------------------------------------------------------------
// Stato patrimoniale
// ---------------------------------------------------------------------------

/// Patrimonio netto a una data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetWorth {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub liquid: Money,
    pub invested: Money,
    pub other_assets: Money,
    pub assets: Money,
    pub liabilities: Money,
    pub net: Money,
}

/// Valore di mercato delle posizioni: quantità dei lotti × ultimo prezzo noto.
/// Senza prezzo si usa il costo unitario e la UI lo dichiara come tale.
pub fn invested_value(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<Money, EngineError> {
    let mut total = Money::zero(base);
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;
    for lot in store.lots(None)? {
        let quantity = lot.qty_open_at_with_events(as_of, &disposals, &splits, &transfers);
        if quantity <= Decimal::ZERO {
            continue;
        }
        let price = store.price_at(lot.security_id, as_of)?;
        let value = match price {
            Some(point) => {
                let major = quantity * point.value;
                Money::from_major(major, point.currency, RoundingPolicy::HalfEven)?
            }
            None => Money::from_major(
                quantity * lot.unit_cost_at(as_of, &splits),
                lot.cost_currency,
                RoundingPolicy::HalfEven,
            )?,
        };
        let converted = to_base(store, value, base, as_of)?;
        total = total.checked_add(converted)?;
    }
    Ok(total)
}

/// Stato patrimoniale alla data scelta.
pub fn net_worth(store: &Store, as_of: NaiveDate, base: Currency) -> Result<NetWorth, EngineError> {
    let mut liquid = Money::zero(base);
    let mut liabilities = Money::zero(base);
    for row in store.balances(as_of)? {
        let converted = if row.currency == base {
            row.balance
        } else {
            to_base(store, row.balance, base, as_of)?
        };
        match row.kind {
            AccountKind::Asset => liquid = liquid.checked_add(converted)?,
            AccountKind::Liability => liabilities = liabilities.checked_add(converted)?,
            AccountKind::SecurityHolding => {}
            AccountKind::Income | AccountKind::Expense | AccountKind::Equity => {}
        }
    }

    let invested = invested_value(store, as_of, base)?;
    let mut other_assets = Money::zero(base);
    for valuation in store.valuations_at(as_of)? {
        let converted = if valuation.value.currency() == base {
            valuation.value
        } else {
            to_base(store, valuation.value, base, as_of)?
        };
        other_assets = other_assets.checked_add(converted)?;
    }

    // Le passività sono esposte in positivo nella UI; il saldo contabile è negativo.
    let liabilities = if liabilities.is_negative() {
        liabilities.checked_neg()?
    } else {
        liabilities
    };
    let assets = liquid.checked_add(invested)?.checked_add(other_assets)?;
    let net = assets.checked_sub(liabilities)?;

    Ok(NetWorth {
        as_of,
        base,
        liquid,
        invested,
        other_assets,
        assets,
        liabilities,
        net,
    })
}

/// Serie storica del patrimonio netto (fine mese), per la "macchina del tempo".
pub fn net_worth_history(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Vec<(NaiveDate, NetWorth)>, EngineError> {
    let mut points = Vec::new();
    let mut cursor = NaiveDate::from_ymd_opt(period.start.year(), period.start.month(), 1)
        .ok_or_else(|| EngineError::Invalid("data iniziale".into()))?;
    while cursor <= period.end {
        let next = cursor
            .checked_add_months(Months::new(1))
            .ok_or_else(|| EngineError::Invalid("data finale".into()))?;
        let sample = next.pred_opt().unwrap_or(cursor).min(period.end);
        points.push((sample, net_worth(store, sample, base)?));
        cursor = next;
    }
    Ok(points)
}

// ---------------------------------------------------------------------------
// Rendiconti
// ---------------------------------------------------------------------------

/// Totale di una categoria nel periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryTotal {
    pub category_id: Option<CategoryId>,
    pub name: String,
    pub kind: CategoryKind,
    pub total: Money,
    pub essential: bool,
    pub share: Decimal,
}

/// Conto economico del periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeStatement {
    pub period: Period,
    pub base: Currency,
    pub income: Vec<CategoryTotal>,
    pub expenses: Vec<CategoryTotal>,
    pub total_income: Money,
    pub total_expenses: Money,
    pub net: Money,
    pub savings_rate: Decimal,
}

fn facts_are_in_base(facts: &[OverviewFact], base: Currency) -> bool {
    facts.iter().all(|fact| fact.currency == base)
}

/// Conto economico costruito sui fatti persistiti. Restituisce `None` se una
/// valuta diversa dalla base richiede il percorso dettagliato con i tassi
/// storici; in quel caso il chiamante usa il registro.
fn income_statement_from_facts(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Option<IncomeStatement>, EngineError> {
    let facts = store.overview_facts(period.start, period.end)?;
    if !facts_are_in_base(&facts, base) {
        return Ok(None);
    }
    type Bucket = (String, CategoryKind, Money, bool);
    let mut buckets: HashMap<(Option<CategoryId>, bool), Bucket> = HashMap::new();
    for fact in facts.iter().filter(|fact| {
        matches!(
            fact.account_kind,
            AccountKind::Income | AccountKind::Expense
        )
    }) {
        let is_income = fact.account_kind == AccountKind::Income;
        let signed = if is_income {
            Money::from_minor(
                fact.sum_minor.checked_neg().ok_or_else(|| {
                    EngineError::Invalid("importo del fatto fuori intervallo".into())
                })?,
                base,
            )
        } else {
            Money::from_minor(fact.sum_minor, base)
        };
        let name = fact
            .category_name
            .clone()
            .unwrap_or_else(|| fact.account_name.clone());
        let kind = fact.category_kind.unwrap_or(if is_income {
            CategoryKind::Income
        } else {
            CategoryKind::Expense
        });
        let entry = buckets
            .entry((fact.category_id, is_income))
            .or_insert_with(|| (name, kind, Money::zero(base), fact.essential));
        entry.2 = entry.2.checked_add(signed)?;
        entry.3 = entry.3 || fact.essential;
    }

    let mut income = Vec::new();
    let mut expenses = Vec::new();
    let mut total_income = Money::zero(base);
    let mut total_expenses = Money::zero(base);
    for ((category_id, is_income), (name, kind, total, essential)) in buckets {
        if total.is_zero() {
            continue;
        }
        let item = CategoryTotal {
            category_id,
            name,
            kind,
            total,
            essential,
            share: Decimal::ZERO,
        };
        if is_income {
            total_income = total_income.checked_add(total)?;
            income.push(item);
        } else {
            total_expenses = total_expenses.checked_add(total)?;
            expenses.push(item);
        }
    }
    income.sort_by_key(|item| std::cmp::Reverse(item.total.minor()));
    expenses.sort_by_key(|item| std::cmp::Reverse(item.total.minor()));
    for item in &mut income {
        item.share = share(item.total, total_income);
    }
    for item in &mut expenses {
        item.share = share(item.total, total_expenses);
    }
    let net = total_income.checked_sub(total_expenses)?;
    let savings_rate = if total_income.is_positive() {
        share(net, total_income)
    } else {
        Decimal::ZERO
    };
    Ok(Some(IncomeStatement {
        period,
        base,
        income,
        expenses,
        total_income,
        total_expenses,
        net,
        savings_rate,
    }))
}

fn share(part: Money, total: Money) -> Decimal {
    if total.is_zero() {
        return Decimal::ZERO;
    }
    Decimal::from(part.minor()) / Decimal::from(total.minor())
}

/// Conto economico: entrate e uscite per categoria, nel periodo.
pub fn income_statement(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<IncomeStatement, EngineError> {
    if let Some(statement) = income_statement_from_facts(store, period, base)? {
        return Ok(statement);
    }
    let details = store.postings_detail(Some(period))?;
    type Bucket = (String, CategoryKind, Money, bool);
    let mut buckets: HashMap<(Option<CategoryId>, bool), Bucket> = HashMap::new();

    for detail in &details {
        let is_income = detail.account_kind == AccountKind::Income;
        let is_expense = detail.account_kind == AccountKind::Expense;
        if !is_income && !is_expense {
            continue;
        }
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let signed = if is_income {
            converted.checked_neg()?
        } else {
            converted
        };
        let name = detail
            .category_name
            .clone()
            .unwrap_or_else(|| detail.account_name.clone());
        let kind = detail.category_kind.unwrap_or(if is_income {
            CategoryKind::Income
        } else {
            CategoryKind::Expense
        });
        let entry = buckets
            .entry((detail.category_id, is_income))
            .or_insert_with(|| (name, kind, Money::zero(base), detail.essential));
        entry.2 = entry.2.checked_add(signed)?;
        entry.3 = entry.3 || detail.essential;
    }

    let mut income = Vec::new();
    let mut expenses = Vec::new();
    let mut total_income = Money::zero(base);
    let mut total_expenses = Money::zero(base);
    for ((category_id, is_income), (name, kind, total, essential)) in buckets {
        if total.is_zero() {
            continue;
        }
        let item = CategoryTotal {
            category_id,
            name,
            kind,
            total,
            essential,
            share: Decimal::ZERO,
        };
        if is_income {
            total_income = total_income.checked_add(total)?;
            income.push(item);
        } else {
            total_expenses = total_expenses.checked_add(total)?;
            expenses.push(item);
        }
    }
    income.sort_by_key(|item| std::cmp::Reverse(item.total.minor()));
    expenses.sort_by_key(|item| std::cmp::Reverse(item.total.minor()));
    for item in &mut income {
        item.share = share(item.total, total_income);
    }
    for item in &mut expenses {
        item.share = share(item.total, total_expenses);
    }

    let net = total_income.checked_sub(total_expenses)?;
    let savings_rate = if total_income.is_positive() {
        share(net, total_income)
    } else {
        Decimal::ZERO
    };

    Ok(IncomeStatement {
        period,
        base,
        income,
        expenses,
        total_income,
        total_expenses,
        net,
        savings_rate,
    })
}

/// Totale di un beneficiario, separato tra entrate e uscite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayeeTotal {
    pub name: Option<String>,
    pub is_income: bool,
    pub total: Money,
    pub share: Decimal,
    pub count: u32,
}

/// Movimento economico attribuito al conto patrimoniale della scrittura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountTotal {
    pub name: Option<String>,
    pub income: Money,
    pub expenses: Money,
    pub net: Money,
    pub count: u32,
}

/// Variazione di una categoria rispetto al periodo precedente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryDelta {
    pub category_id: Option<CategoryId>,
    pub name: String,
    pub is_income: bool,
    pub current: Money,
    pub previous: Money,
    pub delta: Money,
    /// Variazione sul valore assoluto del periodo precedente; `None` se la
    /// base è zero (nessuna divisione per zero, nessuna percentuale inventata).
    pub change: Option<Decimal>,
}

/// Rendiconto del periodo con ripartizioni e confronto col periodo precedente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub period: Period,
    pub previous: Period,
    pub statement: IncomeStatement,
    pub previous_statement: IncomeStatement,
    pub payees: Vec<PayeeTotal>,
    pub accounts: Vec<AccountTotal>,
    pub categories: Vec<CategoryDelta>,
}

fn category_key(is_income: bool, id: Option<CategoryId>, name: &str) -> String {
    let kind = if is_income { "i" } else { "e" };
    match id {
        Some(id) => format!("{kind}:id:{id}"),
        None => format!("{kind}:name:{}", name.to_lowercase()),
    }
}

/// Totali per beneficiario: solo postings di entrata o uscita, mai trasferimenti.
pub fn payee_totals(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Vec<PayeeTotal>, EngineError> {
    let details = store.postings_detail(Some(period))?;
    let mut buckets: HashMap<(Option<String>, bool), (Money, HashSet<String>)> = HashMap::new();
    let mut income_total = Money::zero(base);
    let mut expense_total = Money::zero(base);

    for detail in &details {
        let is_income = detail.account_kind == AccountKind::Income;
        let is_expense = detail.account_kind == AccountKind::Expense;
        if !is_income && !is_expense {
            continue;
        }
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let signed = if is_income {
            converted.checked_neg()?
        } else {
            converted
        };
        let name = detail
            .payee_name
            .clone()
            .filter(|name| !name.trim().is_empty());
        let bucket = buckets
            .entry((name, is_income))
            .or_insert_with(|| (Money::zero(base), HashSet::new()));
        bucket.0 = bucket.0.checked_add(signed)?;
        bucket.1.insert(detail.entry_id.to_string());
        if is_income {
            income_total = income_total.checked_add(signed)?;
        } else {
            expense_total = expense_total.checked_add(signed)?;
        }
    }

    let mut out: Vec<PayeeTotal> = buckets
        .into_iter()
        .filter_map(|((name, is_income), (total, entries))| {
            if total.is_zero() {
                return None;
            }
            Some(PayeeTotal {
                name,
                is_income,
                total,
                share: Decimal::ZERO,
                count: entries.len() as u32,
            })
        })
        .collect();
    for row in &mut out {
        row.share = share(
            row.total,
            if row.is_income {
                income_total
            } else {
                expense_total
            },
        );
    }
    out.sort_by(|a, b| {
        b.is_income
            .cmp(&a.is_income)
            .then_with(|| b.total.minor().cmp(&a.total.minor()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

/// Totali per conto patrimoniale che ospita la scrittura economica.
///
/// Un trasferimento tra conti non ha postings di entrata/uscita e quindi non
/// compare. Se una scrittura ha più conti (per esempio rata del mutuo),
/// prevale un conto di attività e, a parità, il lato con importo assoluto
/// maggiore: è il conto da cui/verso cui è avvenuto il movimento di cassa.
pub fn account_totals(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Vec<AccountTotal>, EngineError> {
    let details = store.postings_detail(Some(period))?;
    let mut hosting: HashMap<String, (Option<String>, AccountKind, i64)> = HashMap::new();
    for detail in &details {
        if !detail.account_kind.is_balance_sheet() {
            continue;
        }
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let score = converted.minor().abs();
        let key = detail.entry_id.to_string();
        let is_asset = detail.account_kind == AccountKind::Asset;
        let replace = match hosting.get(&key) {
            None => true,
            Some((_, current_kind, current_score)) => {
                let current_is_asset = *current_kind == AccountKind::Asset;
                (is_asset && !current_is_asset)
                    || (is_asset == current_is_asset && score > *current_score)
            }
        };
        if replace {
            hosting.insert(
                key,
                (
                    Some(detail.account_name.clone()),
                    detail.account_kind,
                    score,
                ),
            );
        }
    }

    let mut buckets: HashMap<Option<String>, (AccountTotal, HashSet<String>)> = HashMap::new();
    for detail in &details {
        let is_income = detail.account_kind == AccountKind::Income;
        let is_expense = detail.account_kind == AccountKind::Expense;
        if !is_income && !is_expense {
            continue;
        }
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let signed = if is_income {
            converted.checked_neg()?
        } else {
            converted
        };
        let name = hosting
            .get(&detail.entry_id.to_string())
            .and_then(|(name, _, _)| name.clone());
        let bucket = buckets.entry(name.clone()).or_insert_with(|| {
            (
                AccountTotal {
                    name,
                    income: Money::zero(base),
                    expenses: Money::zero(base),
                    net: Money::zero(base),
                    count: 0,
                },
                HashSet::new(),
            )
        });
        if is_income {
            bucket.0.income = bucket.0.income.checked_add(signed)?;
        } else {
            bucket.0.expenses = bucket.0.expenses.checked_add(signed)?;
        }
        bucket.1.insert(detail.entry_id.to_string());
    }

    let mut out = Vec::new();
    for (_, (mut row, entries)) in buckets {
        row.net = row.income.checked_sub(row.expenses)?;
        row.count = entries.len() as u32;
        if row.income.is_zero() && row.expenses.is_zero() {
            continue;
        }
        out.push(row);
    }
    out.sort_by(|a, b| {
        b.expenses
            .minor()
            .cmp(&a.expenses.minor())
            .then_with(|| b.income.minor().cmp(&a.income.minor()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

fn compare_categories(
    current: &IncomeStatement,
    previous: &IncomeStatement,
    base: Currency,
) -> Result<Vec<CategoryDelta>, EngineError> {
    let mut entries: HashMap<String, CategoryDelta> = HashMap::new();
    for (items, is_income) in [(&current.income, true), (&current.expenses, false)] {
        for item in items {
            let key = category_key(is_income, item.category_id, &item.name);
            let entry = entries.entry(key).or_insert_with(|| CategoryDelta {
                category_id: item.category_id,
                name: item.name.clone(),
                is_income,
                current: Money::zero(base),
                previous: Money::zero(base),
                delta: Money::zero(base),
                change: None,
            });
            entry.current = item.total;
        }
    }
    for (items, is_income) in [(&previous.income, true), (&previous.expenses, false)] {
        for item in items {
            let key = category_key(is_income, item.category_id, &item.name);
            let entry = entries.entry(key).or_insert_with(|| CategoryDelta {
                category_id: item.category_id,
                name: item.name.clone(),
                is_income,
                current: Money::zero(base),
                previous: Money::zero(base),
                delta: Money::zero(base),
                change: None,
            });
            entry.previous = item.total;
        }
    }

    let mut out: Vec<CategoryDelta> = entries
        .into_values()
        .filter(|row| !row.current.is_zero() || !row.previous.is_zero())
        .collect();
    for row in &mut out {
        row.delta = row.current.checked_sub(row.previous)?;
        row.change = if row.previous.is_zero() {
            None
        } else {
            Some(Decimal::from(row.delta.minor()) / Decimal::from(row.previous.minor().abs()))
        };
    }
    out.sort_by(|a, b| {
        b.is_income
            .cmp(&a.is_income)
            .then_with(|| b.current.minor().cmp(&a.current.minor()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

/// Periodo di confronto: mese, trimestre o anno di calendario precedente; per gli
/// intervalli liberi, la stessa durata immediatamente prima.
fn comparison_period(period: Period) -> Result<Period, EngineError> {
    let is_full_month = period.start.day() == 1
        && period.end.year() == period.start.year()
        && period.end.month() == period.start.month()
        && Period::month(period.start.year(), period.start.month())
            .map(|month| month.end == period.end)
            .unwrap_or(false);
    if is_full_month {
        let (year, month) = if period.start.month() == 1 {
            (period.start.year() - 1, 12)
        } else {
            (period.start.year(), period.start.month() - 1)
        };
        return Ok(Period::month(year, month)?);
    }
    let quarter = (period.start.month() - 1) / 3 + 1;
    let is_full_quarter = period.start.day() == 1
        && Period::quarter(period.start.year(), quarter)
            .map(|value| value.end == period.end)
            .unwrap_or(false);
    if is_full_quarter {
        let (year, quarter) = if quarter == 1 {
            (period.start.year() - 1, 4)
        } else {
            (period.start.year(), quarter - 1)
        };
        return Ok(Period::quarter(year, quarter)?);
    }
    let is_full_year = period.start.month() == 1
        && period.start.day() == 1
        && period.end.month() == 12
        && period.end.day() == 31
        && period.start.year() == period.end.year();
    if is_full_year {
        return Ok(Period::year(period.start.year() - 1)?);
    }
    Ok(period.previous()?)
}

/// Rendiconto completo: conto economico, beneficiari, conti e confronto.
pub fn report(store: &Store, period: Period, base: Currency) -> Result<Report, EngineError> {
    let statement = income_statement(store, period, base)?;
    let previous = comparison_period(period)?;
    let previous_statement = income_statement(store, previous, base)?;
    Ok(Report {
        period,
        previous,
        categories: compare_categories(&statement, &previous_statement, base)?,
        payees: payee_totals(store, period, base)?,
        accounts: account_totals(store, period, base)?,
        statement,
        previous_statement,
    })
}

// ---------------------------------------------------------------------------
// Sankey
// ---------------------------------------------------------------------------

/// Ruolo di un nodo nel Sankey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SankeyKind {
    IncomeSource,
    IncomeHub,
    Group,
    Category,
    /// Sorgente "Dal patrimonio": il disavanzo del periodo.
    Deficit,
    Savings,
}

/// Nodo del Sankey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SankeyNode {
    pub id: String,
    pub label: String,
    pub kind: SankeyKind,
    pub amount: Money,
}

/// Flusso tra due nodi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SankeyLink {
    pub source: String,
    pub target: String,
    pub amount: Money,
}

/// Dati del Sankey: calcolati **solo** qui, mai nel front-end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sankey {
    pub period: Period,
    pub base: Currency,
    pub nodes: Vec<SankeyNode>,
    pub links: Vec<SankeyLink>,
    pub total_income: Money,
    pub total_expenses: Money,
    pub savings: Money,
    pub deficit: Money,
}

impl Sankey {
    /// Invariante di ogni nodo: Σ ingressi = Σ uscite. È il test che deve
    /// restare verde perché il grafico non menta mai.
    pub fn balances(&self) -> bool {
        let mut incoming: HashMap<&str, i64> = HashMap::new();
        let mut outgoing: HashMap<&str, i64> = HashMap::new();
        for link in &self.links {
            *incoming.entry(link.target.as_str()).or_default() += link.amount.minor();
            *outgoing.entry(link.source.as_str()).or_default() += link.amount.minor();
        }
        let total_in: i64 = self.links.iter().map(|link| link.amount.minor()).sum();
        let _ = total_in;
        self.nodes.iter().all(|node| {
            let input = incoming.get(node.id.as_str()).copied().unwrap_or(0);
            let output = outgoing.get(node.id.as_str()).copied().unwrap_or(0);
            match node.kind {
                // Sorgenti: solo uscite.
                SankeyKind::IncomeSource | SankeyKind::Deficit => {
                    input == 0 && output == node.amount.minor()
                }
                // Pozzi: solo ingressi.
                SankeyKind::Category | SankeyKind::Savings => {
                    output == 0 && input == node.amount.minor()
                }
                // Nodi di passaggio: Σin = Σout = importo.
                SankeyKind::IncomeHub | SankeyKind::Group => {
                    input == output && input == node.amount.minor()
                }
            }
        })
    }
}

/// Costruisce il Sankey del periodo.
/// Struttura: fonti → "Entrate" → gruppi → categorie; il risparmio è un gruppo
/// finale, il disavanzo aggiunge la sorgente "Dal patrimonio".
pub fn sankey(store: &Store, period: Period, base: Currency) -> Result<Sankey, EngineError> {
    let statement = income_statement(store, period, base)?;
    let mut nodes = Vec::new();
    let mut links = Vec::new();

    let hub = "entrate".to_string();
    nodes.push(SankeyNode {
        id: hub.clone(),
        label: "Entrate".into(),
        kind: SankeyKind::IncomeHub,
        amount: Money::zero(base),
    });

    for item in &statement.income {
        let id = format!(
            "src:{}",
            item.category_id
                .map(|value| value.to_string())
                .unwrap_or_else(|| format!("account:{}", item.name))
        );
        nodes.push(SankeyNode {
            id: id.clone(),
            label: item.name.clone(),
            kind: SankeyKind::IncomeSource,
            amount: item.total,
        });
        links.push(SankeyLink {
            source: id,
            target: hub.clone(),
            amount: item.total,
        });
    }

    let total_income = statement.total_income;
    let total_expenses = statement.total_expenses;
    let deficit = if total_expenses.minor() > total_income.minor() {
        total_expenses.checked_sub(total_income)?
    } else {
        Money::zero(base)
    };
    let savings = if total_income.minor() > total_expenses.minor() {
        total_income.checked_sub(total_expenses)?
    } else {
        Money::zero(base)
    };

    if deficit.is_positive() {
        let id = "patrimonio".to_string();
        nodes.push(SankeyNode {
            id: id.clone(),
            label: "Dal patrimonio".into(),
            kind: SankeyKind::Deficit,
            amount: deficit,
        });
        links.push(SankeyLink {
            source: id,
            target: hub.clone(),
            amount: deficit,
        });
    }

    let mut essential = Money::zero(base);
    let mut discretionary = Money::zero(base);
    for item in &statement.expenses {
        if item.essential {
            essential = essential.checked_add(item.total)?;
        } else {
            discretionary = discretionary.checked_add(item.total)?;
        }
    }

    let groups = [
        ("gruppo:essenziali", "Spese essenziali", essential, true),
        ("gruppo:variabili", "Spese variabili", discretionary, false),
    ];
    for (id, label, amount, _) in groups {
        if !amount.is_positive() {
            continue;
        }
        nodes.push(SankeyNode {
            id: id.to_string(),
            label: label.into(),
            kind: SankeyKind::Group,
            amount,
        });
        links.push(SankeyLink {
            source: hub.clone(),
            target: id.to_string(),
            amount,
        });
        for item in statement
            .expenses
            .iter()
            .filter(|item| item.essential == (id == "gruppo:essenziali"))
        {
            let category_id = format!(
                "cat:{}",
                item.category_id
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| format!("name:{}", item.name))
            );
            nodes.push(SankeyNode {
                id: category_id.clone(),
                label: item.name.clone(),
                kind: SankeyKind::Category,
                amount: item.total,
            });
            links.push(SankeyLink {
                source: id.to_string(),
                target: category_id,
                amount: item.total,
            });
        }
    }

    if savings.is_positive() {
        let id = "gruppo:risparmio".to_string();
        nodes.push(SankeyNode {
            id: id.clone(),
            label: "Risparmio".into(),
            kind: SankeyKind::Savings,
            amount: savings,
        });
        links.push(SankeyLink {
            source: hub.clone(),
            target: id,
            amount: savings,
        });
    }

    if let Some(node) = nodes.iter_mut().find(|node| node.id == hub) {
        node.amount = total_income.checked_add(deficit)?;
    }

    Ok(Sankey {
        period,
        base,
        nodes,
        links,
        total_income,
        total_expenses,
        savings,
        deficit,
    })
}

// ---------------------------------------------------------------------------
// Fatturazione gestionale
// ---------------------------------------------------------------------------

/// Partita di fatturazione con stato derivato alla data di riferimento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillingLine {
    pub id: InvoiceId,
    pub number: String,
    pub customer: String,
    pub description: String,
    pub issued_on: NaiveDate,
    pub due_on: NaiveDate,
    pub amount: Money,
    pub paid_on: Option<NaiveDate>,
    pub overdue: bool,
    pub days_overdue: i64,
}

/// Situazione della fatturazione: partite aperte, scadute e incassate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillingSummary {
    pub lines: Vec<BillingLine>,
    pub outstanding: Money,
    pub overdue: Money,
    pub paid: Money,
    pub open_count: u32,
    pub overdue_count: u32,
    pub paid_count: u32,
}

/// Fatture con importi nella valuta di riferimento e stato alla data indicata.
/// Una fattura aperta diventa scaduta quando la scadenza è precedente alla data.
pub fn billing(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<BillingSummary, EngineError> {
    let customers: HashMap<CustomerId, String> = store
        .customers()?
        .into_iter()
        .map(|customer| (customer.id, customer.name))
        .collect();
    let mut lines = Vec::new();
    let mut outstanding = Money::zero(base);
    let mut overdue = Money::zero(base);
    let mut paid = Money::zero(base);
    let mut open_count = 0;
    let mut overdue_count = 0;
    let mut paid_count = 0;
    for invoice in store.invoices()? {
        let amount = to_base(store, invoice.amount, base, invoice.issued_on)?;
        let is_overdue = invoice.is_overdue(as_of);
        match invoice.status {
            InvoiceStatus::Paid => {
                paid = paid.checked_add(amount)?;
                paid_count += 1;
            }
            InvoiceStatus::Open => {
                outstanding = outstanding.checked_add(amount)?;
                open_count += 1;
                if is_overdue {
                    overdue = overdue.checked_add(amount)?;
                    overdue_count += 1;
                }
            }
        }
        lines.push(BillingLine {
            id: invoice.id,
            number: invoice.number.clone(),
            customer: customers
                .get(&invoice.customer_id)
                .cloned()
                .unwrap_or_default(),
            description: invoice.description.clone(),
            issued_on: invoice.issued_on,
            due_on: invoice.due_on,
            amount,
            paid_on: invoice.paid_on,
            overdue: is_overdue,
            days_overdue: invoice.days_overdue(as_of),
        });
    }
    lines.sort_by_key(|line| (line.paid_on.is_some(), line.due_on));
    Ok(BillingSummary {
        lines,
        outstanding,
        overdue,
        paid,
        open_count,
        overdue_count,
        paid_count,
    })
}

// ---------------------------------------------------------------------------
// Budget
// ---------------------------------------------------------------------------

/// Avanzamento di un budget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetLine {
    pub category_id: CategoryId,
    pub name: String,
    pub budget: Money,
    /// Riporto dei periodi precedenti, positivo o negativo.
    pub carry: Money,
    /// Budget più riporto: è questo l'importo realmente disponibile.
    pub available: Money,
    pub spent: Money,
    pub remaining: Money,
    pub usage: Decimal,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    /// 1 = mensile, 12 = annuale.
    pub months: u32,
    pub carry_over: bool,
    pub over: bool,
}

/// Avanzamento dei budget che intersecano il periodo indicato.
///
/// La spesa è sempre quella del periodo del budget, non di quello richiesto: un
/// budget annuale mostrato a marzo conta anche i mesi precedenti. Con
/// `carry_over` il residuo dei periodi precedenti (anch'essi con riporto attivo)
/// entra nell'importo disponibile, in positivo o in negativo.
pub fn budget_progress(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Vec<BudgetLine>, EngineError> {
    let categories = store.categories()?;
    let names: HashMap<CategoryId, String> = categories
        .iter()
        .map(|category| (category.id, category.name.clone()))
        .collect();
    let budgets = store.budgets()?;
    if budgets.is_empty() {
        return Ok(Vec::new());
    }

    let span_start = budgets
        .iter()
        .map(|budget| budget.period_start)
        .min()
        .unwrap_or(period.start);
    let span_end = budgets
        .iter()
        .map(Budget::period_end)
        .max()
        .unwrap_or(period.end);
    let facts = store.overview_facts(span_start, span_end)?;
    let facts_cover_base = facts_are_in_base(&facts, base)
        && budgets
            .iter()
            .all(|budget| budget.amount.currency() == base);

    let mut rows: Vec<(Budget, Money, Money)> = Vec::with_capacity(budgets.len());
    for budget in budgets {
        let end = budget.period_end();
        let amount = if budget.amount.currency() == base {
            budget.amount
        } else {
            to_base(store, budget.amount, base, end)?
        };
        rows.push((budget, amount, Money::zero(base)));
    }

    if facts_cover_base {
        for fact in facts
            .iter()
            .filter(|fact| fact.account_kind == AccountKind::Expense)
        {
            let Some(category) = fact.category_id else {
                continue;
            };
            let amount = Money::from_minor(fact.sum_minor, base);
            for (budget, _, spent) in rows.iter_mut() {
                if budget.category_id == category
                    && fact.on_date >= budget.period_start
                    && fact.on_date <= budget.period_end()
                {
                    *spent = spent.checked_add(amount)?;
                }
            }
        }
    } else {
        let details = store.postings_detail(Some(Period::new(span_start, span_end)?))?;
        for detail in &details {
            if detail.account_kind != AccountKind::Expense {
                continue;
            }
            let Some(category) = detail.category_id else {
                continue;
            };
            let converted = to_base(store, detail.amount, base, detail.booked_on)?;
            for (budget, _, spent) in rows.iter_mut() {
                if budget.category_id == category
                    && detail.booked_on >= budget.period_start
                    && detail.booked_on <= budget.period_end()
                {
                    *spent = spent.checked_add(converted)?;
                }
            }
        }
    }

    let mut lines = Vec::new();
    for (budget, amount, spent) in &rows {
        let end = budget.period_end();
        if end < period.start || budget.period_start > period.end {
            continue;
        }
        let carry = if budget.carry_over {
            let mut total = Money::zero(base);
            for (prior, prior_amount, prior_spent) in &rows {
                if prior.category_id == budget.category_id
                    && prior.carry_over
                    && prior.period_end() < budget.period_start
                {
                    total = total.checked_add(prior_amount.checked_sub(*prior_spent)?)?;
                }
            }
            total
        } else {
            Money::zero(base)
        };
        let available = amount.checked_add(carry)?;
        let remaining = available.checked_sub(*spent)?;
        let usage = if available.minor() > 0 {
            Decimal::from(spent.minor()) / Decimal::from(available.minor())
        } else if spent.is_positive() {
            Decimal::ONE
        } else {
            Decimal::ZERO
        };
        lines.push(BudgetLine {
            category_id: budget.category_id,
            name: names
                .get(&budget.category_id)
                .cloned()
                .unwrap_or_else(|| "Categoria".into()),
            budget: *amount,
            carry,
            available,
            spent: *spent,
            remaining,
            usage,
            period_start: budget.period_start,
            period_end: end,
            months: budget.months,
            carry_over: budget.carry_over,
            over: spent.minor() > available.minor(),
        });
    }
    lines.sort_by_key(|item| std::cmp::Reverse(item.usage));
    Ok(lines)
}

// ---------------------------------------------------------------------------
// Insight locali e spiegabili
// ---------------------------------------------------------------------------

/// Tipo di insight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsightKind {
    Subscription,
    Anomaly,
    Concentration,
}

/// Insight generato localmente, sempre con il motivo e i dati a supporto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Insight {
    pub id: String,
    pub kind: InsightKind,
    pub title: String,
    pub detail: String,
    /// Spiegazione mostrata nella UI: nessun testo prescrittivo.
    pub because: String,
    pub amount: Money,
}

/// Insight calcolati sui fatti persistiti. Il percorso è usato solo quando
/// tutte le valute sono quelle di base e nessun beneficiario ha più di un
/// movimento nello stesso giorno: in quel caso i fatti sono equivalenti alle
/// singole occorrenze. Altrimenti si torna al registro dettagliato.
fn insights_from_facts(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Option<Vec<Insight>>, EngineError> {
    let history_start = period
        .end
        .checked_sub_months(Months::new(12))
        .unwrap_or(period.start);
    let history = Period::new(history_start, period.end)?;
    let facts = store.overview_facts(history.start, history.end)?;
    if !facts_are_in_base(&facts, base) {
        return Ok(None);
    }
    let has_named_aggregate = facts.iter().any(|fact| {
        fact.account_kind == AccountKind::Expense
            && fact.count > 1
            && fact
                .payee_name
                .as_deref()
                .is_some_and(|name| !name.trim().is_empty())
    });
    if has_named_aggregate {
        return Ok(None);
    }

    let mut by_payee: HashMap<String, Vec<(NaiveDate, Money)>> = HashMap::new();
    for fact in facts
        .iter()
        .filter(|fact| fact.account_kind == AccountKind::Expense)
    {
        let Some(payee) = fact
            .payee_name
            .clone()
            .filter(|value| !value.trim().is_empty())
        else {
            continue;
        };
        by_payee
            .entry(payee)
            .or_default()
            .push((fact.on_date, Money::from_minor(fact.sum_minor, base)));
    }

    let mut out = Vec::new();
    for (payee, mut occurrences) in by_payee {
        if occurrences.len() < 3 {
            continue;
        }
        occurrences.sort_by_key(|(date, _)| *date);
        let amounts: Vec<i64> = occurrences
            .iter()
            .map(|(_, amount)| amount.minor())
            .collect();
        let min = *amounts.iter().min().unwrap_or(&0);
        let max = *amounts.iter().max().unwrap_or(&0);
        let mean = amounts.iter().sum::<i64>() / amounts.len() as i64;
        if mean == 0 || (max - min) as f64 / (mean.abs() as f64) > 0.05 {
            continue;
        }
        let mut months: Vec<u32> = occurrences.iter().map(|(date, _)| date.month()).collect();
        months.sort_unstable();
        months.dedup();
        if months.len() < 3 {
            continue;
        }
        out.push(Insight {
            id: format!("sub:{payee}"),
            kind: InsightKind::Subscription,
            title: format!("Addebito ricorrente: {payee}"),
            detail: format!(
                "{} addebiti tra {} e {}, importo medio {}",
                occurrences.len(),
                occurrences
                    .first()
                    .map(|(date, _)| date.format("%d/%m/%Y").to_string())
                    .unwrap_or_default(),
                occurrences
                    .last()
                    .map(|(date, _)| date.format("%d/%m/%Y").to_string())
                    .unwrap_or_default(),
                Money::from_minor(mean, base).format_it()
            ),
            because: "stessa controparte, importo entro ±5 %, almeno 3 occorrenze".into(),
            amount: Money::from_minor(mean, base),
        });
    }

    let mut monthly: HashMap<CategoryId, HashMap<u32, i64>> = HashMap::new();
    let mut names: HashMap<CategoryId, String> = HashMap::new();
    for fact in facts
        .iter()
        .filter(|fact| fact.account_kind == AccountKind::Expense)
    {
        let Some(category) = fact.category_id else {
            continue;
        };
        if let Some(name) = &fact.category_name {
            names.insert(category, name.clone());
        }
        let key = fact.on_date.year() * 100 + fact.on_date.month() as i32;
        *monthly
            .entry(category)
            .or_default()
            .entry(key as u32)
            .or_default() += fact.sum_minor;
    }
    let current_key = (period.end.year() * 100 + period.end.month() as i32) as u32;
    for (category, buckets) in monthly {
        let values: Vec<f64> = buckets
            .iter()
            .filter(|(key, _)| **key != current_key)
            .map(|(_, value)| *value as f64)
            .collect();
        if values.len() < 6 {
            continue;
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64;
        let sigma = variance.sqrt();
        let current = *buckets.get(&current_key).unwrap_or(&0) as f64;
        if sigma > 0.0 && current > mean + 2.0 * sigma {
            let name = names
                .get(&category)
                .cloned()
                .unwrap_or_else(|| "Categoria".into());
            out.push(Insight {
                id: format!("anomaly:{category}"),
                kind: InsightKind::Anomaly,
                title: format!("Spesa sopra la norma: {name}"),
                detail: format!(
                    "{} nel periodo contro una media di {}",
                    Money::from_minor(current as i64, base).format_it(),
                    Money::from_minor(mean as i64, base).format_it()
                ),
                because: "valore oltre media + 2 deviazioni standard degli ultimi 12 mesi".into(),
                amount: Money::from_minor(current as i64, base),
            });
        }
    }
    out.sort_by_key(|item| std::cmp::Reverse(item.amount.minor()));
    Ok(Some(out))
}

/// Rileva abbonamenti ricorrenti e anomalie di spesa su 12 mesi.
/// Regole (DOMAIN §14): stessa controparte, importo ±5 %, almeno 3 occorrenze;
/// anomalia = categoria oltre media + 2σ dei 12 mesi precedenti.
pub fn insights(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Vec<Insight>, EngineError> {
    if let Some(insights) = insights_from_facts(store, period, base)? {
        return Ok(insights);
    }
    let history_start = period
        .end
        .checked_sub_months(Months::new(12))
        .unwrap_or(period.start);
    let history = Period::new(history_start, period.end)?;
    let details = store.postings_detail(Some(history))?;

    // Abbonamenti: raggruppa per beneficiario.
    let mut by_payee: HashMap<String, Vec<(NaiveDate, Money)>> = HashMap::new();
    for detail in &details {
        if detail.account_kind != AccountKind::Expense {
            continue;
        }
        let Some(payee) = detail
            .payee_name
            .clone()
            .filter(|value| !value.trim().is_empty())
        else {
            continue;
        };
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        by_payee
            .entry(payee)
            .or_default()
            .push((detail.booked_on, converted));
    }

    let mut out = Vec::new();
    for (payee, occurrences) in by_payee {
        if occurrences.len() < 3 {
            continue;
        }
        let amounts: Vec<i64> = occurrences
            .iter()
            .map(|(_, amount)| amount.minor())
            .collect();
        let min = *amounts.iter().min().unwrap_or(&0);
        let max = *amounts.iter().max().unwrap_or(&0);
        let mean = amounts.iter().sum::<i64>() / amounts.len() as i64;
        if mean == 0 {
            continue;
        }
        let spread = max - min;
        if (spread as f64) / (mean.abs() as f64) > 0.05 {
            continue;
        }
        let mut months: Vec<u32> = occurrences.iter().map(|(date, _)| date.month()).collect();
        months.sort_unstable();
        months.dedup();
        if months.len() < 3 {
            continue;
        }
        out.push(Insight {
            id: format!("sub:{payee}"),
            kind: InsightKind::Subscription,
            title: format!("Addebito ricorrente: {payee}"),
            detail: format!(
                "{} addebiti tra {} e {}, importo medio {}",
                occurrences.len(),
                occurrences
                    .first()
                    .map(|(date, _)| date.format("%d/%m/%Y").to_string())
                    .unwrap_or_default(),
                occurrences
                    .last()
                    .map(|(date, _)| date.format("%d/%m/%Y").to_string())
                    .unwrap_or_default(),
                Money::from_minor(mean, base).format_it()
            ),
            because: "stessa controparte, importo entro ±5 %, almeno 3 occorrenze".into(),
            amount: Money::from_minor(mean, base),
        });
    }

    // Anomalie: spesa della categoria nel periodo vs media mensile storica.
    let mut monthly: HashMap<CategoryId, HashMap<u32, i64>> = HashMap::new();
    for detail in &details {
        if detail.account_kind != AccountKind::Expense {
            continue;
        }
        let Some(category) = detail.category_id else {
            continue;
        };
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let key = detail.booked_on.year() * 100 + detail.booked_on.month() as i32;
        *monthly
            .entry(category)
            .or_default()
            .entry(key as u32)
            .or_default() += converted.minor();
    }

    let names: HashMap<CategoryId, String> = store
        .categories()?
        .into_iter()
        .map(|category| (category.id, category.name))
        .collect();
    let current_key = (period.end.year() * 100 + period.end.month() as i32) as u32;

    for (category, buckets) in monthly {
        let values: Vec<f64> = buckets
            .iter()
            .filter(|(key, _)| **key != current_key)
            .map(|(_, value)| *value as f64)
            .collect();
        if values.len() < 6 {
            continue;
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64;
        let sigma = variance.sqrt();
        let current = *buckets.get(&current_key).unwrap_or(&0) as f64;
        if sigma > 0.0 && current > mean + 2.0 * sigma {
            let name = names
                .get(&category)
                .cloned()
                .unwrap_or_else(|| "Categoria".into());
            out.push(Insight {
                id: format!("anomaly:{category}"),
                kind: InsightKind::Anomaly,
                title: format!("Spesa sopra la norma: {name}"),
                detail: format!(
                    "{} nel periodo contro una media di {}",
                    Money::from_minor(current as i64, base).format_it(),
                    Money::from_minor(mean as i64, base).format_it()
                ),
                because: "valore oltre media + 2 deviazioni standard degli ultimi 12 mesi".into(),
                amount: Money::from_minor(current as i64, base),
            });
        }
    }

    out.sort_by_key(|item| std::cmp::Reverse(item.amount.minor()));
    Ok(out)
}

// ---------------------------------------------------------------------------
// Scadenze e flussi
// ---------------------------------------------------------------------------

/// Scadenza imminente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpcomingItem {
    pub id: uuid::Uuid,
    pub name: String,
    pub due_on: NaiveDate,
    pub amount: Money,
    pub cadence: cifra_domain::Cadence,
    pub days: i64,
}

/// Scadenze entro `days` giorni dalla data indicata.
pub fn upcoming(
    store: &Store,
    from: NaiveDate,
    days: i64,
) -> Result<Vec<UpcomingItem>, EngineError> {
    let limit = from
        .checked_add_days(chrono::Days::new(days.max(0) as u64))
        .unwrap_or(from);
    let mut out = Vec::new();
    for item in store.scheduled_items()? {
        if !item.active || item.next_on < from || item.next_on > limit {
            continue;
        }
        out.push(UpcomingItem {
            id: item.id,
            name: item.name.clone(),
            due_on: item.next_on,
            amount: item.amount,
            cadence: item.cadence,
            days: (item.next_on - from).num_days(),
        });
    }
    out.sort_by_key(|item| item.due_on);
    Ok(out)
}

/// Flusso mensile (entrate, uscite, saldo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlyFlow {
    pub month: NaiveDate,
    pub income: Money,
    pub expenses: Money,
    pub net: Money,
}

/// Serie mensile degli ultimi `months` mesi che terminano nel mese di `until`.
pub fn monthly_flows(
    store: &Store,
    until: NaiveDate,
    months: u32,
    base: Currency,
) -> Result<Vec<MonthlyFlow>, EngineError> {
    let months = months.max(1);
    let first_month = {
        let mut cursor = NaiveDate::from_ymd_opt(until.year(), until.month(), 1)
            .ok_or_else(|| EngineError::Invalid("mese finale".into()))?;
        for _ in 1..months {
            cursor = cursor
                .checked_sub_months(Months::new(1))
                .ok_or_else(|| EngineError::Invalid("mese iniziale".into()))?;
        }
        cursor
    };
    let last_month = Period::month(until.year(), until.month())?;
    let facts = store.overview_facts(first_month, last_month.end)?;
    if facts_are_in_base(&facts, base) {
        let mut buckets: BTreeMap<(i32, u32), (i64, i64)> = BTreeMap::new();
        for fact in &facts {
            if !matches!(
                fact.account_kind,
                AccountKind::Income | AccountKind::Expense
            ) {
                continue;
            }
            let key = (fact.on_date.year(), fact.on_date.month());
            let bucket = buckets.entry(key).or_insert((0, 0));
            if fact.account_kind == AccountKind::Income {
                bucket.0 += fact.sum_minor;
            } else {
                bucket.1 += fact.sum_minor;
            }
        }
        let mut out = Vec::with_capacity(months as usize);
        let mut cursor = first_month;
        for _ in 0..months {
            let (income, expenses) = buckets
                .get(&(cursor.year(), cursor.month()))
                .copied()
                .unwrap_or((0, 0));
            let income = Money::from_minor(
                income.checked_neg().ok_or_else(|| {
                    EngineError::Invalid("entrate del mese fuori intervallo".into())
                })?,
                base,
            );
            let expenses = Money::from_minor(expenses, base);
            out.push(MonthlyFlow {
                month: cursor,
                income,
                expenses,
                net: income.checked_sub(expenses)?,
            });
            cursor = cursor
                .checked_add_months(Months::new(1))
                .ok_or_else(|| EngineError::Invalid("mese successivo".into()))?;
        }
        return Ok(out);
    }
    let mut out = Vec::new();
    let mut cursor = NaiveDate::from_ymd_opt(until.year(), until.month(), 1)
        .ok_or_else(|| EngineError::Invalid("mese finale".into()))?;
    for _ in 0..months {
        let period = Period::month(cursor.year(), cursor.month())?;
        let statement = income_statement(store, period, base)?;
        out.push(MonthlyFlow {
            month: period.start,
            income: statement.total_income,
            expenses: statement.total_expenses,
            net: statement.net,
        });
        cursor = cursor
            .checked_sub_months(Months::new(1))
            .ok_or_else(|| EngineError::Invalid("mese iniziale".into()))?;
    }
    out.reverse();
    Ok(out)
}

/// Reddito passivo: entrate da dividendi, cedole, interessi, affitti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassiveIncome {
    /// Proventi degli ultimi 12 mesi.
    pub trailing: Money,
    /// Media mensile (base per la previsione).
    pub monthly_average: Money,
    /// Previsione a 12 mesi su base storica, dichiarata come tale.
    pub forecast_12m: Money,
}

pub fn passive_income(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<PassiveIncome, EngineError> {
    // Il dato "ultimi 12 mesi" non dipende dal periodo scelto in UI: si ancora
    // alla fine del periodo e parte dall'inizio del mese 11 mesi prima.
    let end = period.end;
    let start = end
        .with_day(1)
        .ok_or_else(|| EngineError::Invalid("data di fine periodo non valida".into()))?
        .checked_sub_months(Months::new(11))
        .unwrap_or(end);
    let trailing_period = Period::new(start, end)?;
    let statement = income_statement(store, trailing_period, base)?;
    let mut trailing = Money::zero(base);
    for item in &statement.income {
        let label = item.name.to_lowercase();
        if is_passive_income_label(&label) {
            trailing = trailing.checked_add(item.total)?;
        }
    }
    let monthly_minor = trailing.minor() / 12;
    let monthly_average = Money::from_minor(monthly_minor, base);
    Ok(PassiveIncome {
        trailing,
        monthly_average,
        forecast_12m: Money::from_minor(monthly_minor * 12, base),
    })
}

/// Riconosce le categorie di provento usate dal motore e dal calendario.
pub fn is_passive_income_label(label: &str) -> bool {
    let label = label.to_lowercase();
    [
        "dividend", "cedol", "interess", "affitt", "rendit", "locazion",
    ]
    .iter()
    .any(|needle| label.contains(needle))
}

/// Riga di esportazione del registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerLine {
    pub date: NaiveDate,
    pub account: String,
    pub category: String,
    pub payee: String,
    pub memo: String,
    pub amount: Money,
}

/// Righe del registro per CSV/PDF.
pub fn ledger_lines(store: &Store, period: Period) -> Result<Vec<LedgerLine>, EngineError> {
    let mut out = Vec::new();
    for detail in store.postings_detail(Some(period))? {
        out.push(LedgerLine {
            date: detail.booked_on,
            account: detail.account_name,
            category: detail.category_name.unwrap_or_default(),
            payee: detail.payee_name.unwrap_or_default(),
            memo: detail.memo,
            amount: detail.amount,
        });
    }
    Ok(out)
}

/// Bilancio di verifica: Σ posting per conto = saldo. Serve al test di coerenza
/// globale tra rendiconti e saldi.
pub fn trial_balance(
    store: &Store,
    as_of: NaiveDate,
) -> Result<BTreeMap<String, Money>, EngineError> {
    let mut out = BTreeMap::new();
    for row in store.balances(as_of)? {
        out.insert(row.name, row.balance);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::EntryStatus;
    use cifra_domain::{Account, Category, CategoryKind, EntrySource, JournalEntry, Posting};
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    struct Fixture {
        store: Store,
        bank: cifra_domain::AccountId,
        salary: cifra_domain::AccountId,
        food: CategoryId,
        rent: CategoryId,
    }

    fn fixture() -> Fixture {
        let mut store = Store::in_memory(SecretKey::from_bytes([1_u8; 32])).unwrap();
        let bank = Account::new(
            AccountKind::Asset,
            "Conto corrente",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let salary = Account::new(
            AccountKind::Income,
            "Stipendio",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let expenses = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&bank).unwrap();
        store.insert_account(&salary).unwrap();
        store.insert_account(&expenses).unwrap();

        let mut food = Category::new(CategoryKind::Expense, "Alimentari");
        food.essential = true;
        let rent = Category::new(CategoryKind::Expense, "Affitto").essential();
        store.insert_category(&food).unwrap();
        store.insert_category(&rent).unwrap();

        let payee = store.ensure_payee("Supermercato").unwrap();
        // Stipendio 3.000 al mese per 12 mesi, spese variabili.
        for month in 1..=12 {
            let entry = JournalEntry::transfer(
                date(2025, month, 27),
                bank.id,
                salary.id,
                Money::from_minor(300000, Currency::EUR),
                "Stipendio",
            )
            .unwrap();
            store.insert_entry(&entry).unwrap();

            let mut rent_entry = JournalEntry::transfer(
                date(2025, month, 1),
                bank.id,
                expenses.id,
                Money::from_minor(-90000, Currency::EUR),
                "Affitto",
            )
            .unwrap();
            rent_entry.postings[1].category_id = Some(rent.id);
            store.insert_entry(&rent_entry).unwrap();

            let mut food_entry = JournalEntry::transfer(
                date(2025, month, 15),
                bank.id,
                expenses.id,
                Money::from_minor(-40000, Currency::EUR),
                "Supermercato",
            )
            .unwrap();
            food_entry.postings[1].category_id = Some(food.id);
            food_entry.payee_id = Some(payee);
            store.insert_entry(&food_entry).unwrap();
        }
        Fixture {
            store,
            bank: bank.id,
            salary: salary.id,
            food: food.id,
            rent: rent.id,
        }
    }

    #[test]
    fn income_statement_matches_ledger() {
        let f = fixture();
        let period = Period::year(2025).unwrap();
        let statement = income_statement(&f.store, period, Currency::EUR).unwrap();
        assert_eq!(statement.total_income.minor(), 3600000);
        assert_eq!(statement.total_expenses.minor(), 1560000);
        assert_eq!(statement.net.minor(), 2040000);
        assert_eq!(statement.expenses.len(), 2);
        assert!(statement.savings_rate > Decimal::from_str("0.5").unwrap());
    }

    #[test]
    fn sankey_balances_and_has_no_deficit_with_surplus() {
        let f = fixture();
        let period = Period::year(2025).unwrap();
        let graph = sankey(&f.store, period, Currency::EUR).unwrap();
        assert!(graph.balances(), "ogni nodo deve avere Σin = Σout");
        assert!(graph.deficit.is_zero());
        assert_eq!(graph.savings.minor(), 2040000);
        assert!(graph
            .nodes
            .iter()
            .any(|node| node.kind == SankeyKind::Savings));
    }

    /// Il totale del Sankey deve coincidere al centesimo col rendiconto.
    fn assert_sankey_matches_statement(store: &Store, period: Period) {
        let statement = income_statement(store, period, Currency::EUR).unwrap();
        let graph = sankey(store, period, Currency::EUR).unwrap();

        let inflow: i64 = graph
            .links
            .iter()
            .filter(|link| link.target == "entrate")
            .map(|link| link.amount.minor())
            .sum();
        let outflow: i64 = graph
            .links
            .iter()
            .filter(|link| link.source == "entrate")
            .map(|link| link.amount.minor())
            .sum();

        assert_eq!(graph.total_income.minor(), statement.total_income.minor());
        assert_eq!(
            graph.total_expenses.minor(),
            statement.total_expenses.minor()
        );
        assert_eq!(
            inflow,
            statement.total_income.minor() + graph.deficit.minor()
        );
        assert_eq!(
            outflow,
            statement.total_expenses.minor() + graph.savings.minor()
        );
        assert_eq!(
            inflow, outflow,
            "il totale del Sankey deve quadrare col rendiconto"
        );
        assert_eq!(
            statement.total_income.minor() - statement.total_expenses.minor(),
            graph.savings.minor() - graph.deficit.minor()
        );
    }

    #[test]
    fn sankey_totals_match_income_statement() {
        let f = fixture();
        assert_sankey_matches_statement(&f.store, Period::year(2025).unwrap());
    }

    #[test]
    fn sankey_totals_match_income_statement_with_deficit() {
        let mut f = fixture();
        let expenses = f.store.accounts_of_kind(AccountKind::Expense).unwrap();
        let entry = JournalEntry::transfer(
            date(2025, 12, 20),
            f.bank,
            expenses[0].id,
            Money::from_minor(-500000, Currency::EUR),
            "Spesa straordinaria",
        )
        .unwrap();
        f.store.insert_entry(&entry).unwrap();
        assert_sankey_matches_statement(&f.store, Period::month(2025, 12).unwrap());
    }

    #[test]
    fn sankey_adds_patrimonio_node_on_deficit() {
        let mut f = fixture();
        let entry = JournalEntry::transfer(
            date(2025, 12, 20),
            f.bank,
            f.store.accounts_of_kind(AccountKind::Expense).unwrap()[0].id,
            Money::from_minor(-500000, Currency::EUR),
            "Spesa straordinaria",
        )
        .unwrap();
        f.store.insert_entry(&entry).unwrap();
        let period = Period::month(2025, 12).unwrap();
        let graph = sankey(&f.store, period, Currency::EUR).unwrap();
        assert!(graph.deficit.is_positive());
        assert!(graph
            .nodes
            .iter()
            .any(|node| node.kind == SankeyKind::Deficit));
        assert!(graph.balances());
    }

    #[test]
    fn net_worth_is_assets_minus_liabilities() {
        let f = fixture();
        let worth = net_worth(&f.store, date(2025, 12, 31), Currency::EUR).unwrap();
        assert_eq!(worth.net.minor(), 2040000);
        assert_eq!(worth.liquid.minor(), 2040000);
    }

    #[test]
    fn billing_separates_open_overdue_and_paid() {
        let mut f = fixture();
        let category = Category::new(CategoryKind::Income, "Fatturato");
        f.store.insert_category(&category).unwrap();
        let customer = f.store.ensure_customer("Rossi Costruzioni").unwrap();
        let open = cifra_domain::Invoice::new(
            customer,
            "1",
            "Consulenza",
            date(2025, 1, 10),
            date(2025, 2, 10),
            Money::from_minor(100000, Currency::EUR),
            category.id,
        );
        let late = cifra_domain::Invoice::new(
            customer,
            "2",
            "Lavori",
            date(2025, 1, 5),
            date(2025, 1, 20),
            Money::from_minor(200000, Currency::EUR),
            category.id,
        );
        let mut paid = cifra_domain::Invoice::new(
            customer,
            "3",
            "Acconto",
            date(2024, 12, 1),
            date(2024, 12, 31),
            Money::from_minor(50000, Currency::EUR),
            category.id,
        );
        paid.status = InvoiceStatus::Paid;
        paid.paid_on = Some(date(2024, 12, 28));
        f.store.insert_invoice(&open).unwrap();
        f.store.insert_invoice(&late).unwrap();
        f.store.insert_invoice(&paid).unwrap();

        let summary = billing(&f.store, date(2025, 2, 1), Currency::EUR).unwrap();
        assert_eq!(summary.open_count, 2);
        assert_eq!(summary.overdue_count, 1);
        assert_eq!(summary.paid_count, 1);
        assert_eq!(summary.outstanding.minor(), 300000);
        assert_eq!(summary.overdue.minor(), 200000);
        assert_eq!(summary.paid.minor(), 50000);
        let line = summary
            .lines
            .iter()
            .find(|line| line.number == "2")
            .expect("fattura scaduta");
        assert!(line.overdue);
        assert_eq!(line.days_overdue, 12);
        assert_eq!(line.customer, "Rossi Costruzioni");
    }

    #[test]
    fn budget_progress_uses_period_expenses() {
        let mut f = fixture();
        let budget = cifra_domain::Budget::new(
            f.food,
            date(2025, 1, 1),
            12,
            Money::from_minor(500000, Currency::EUR),
        );
        f.store.upsert_budget(&budget).unwrap();
        let lines = budget_progress(&f.store, Period::year(2025).unwrap(), Currency::EUR).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].spent.minor(), 480000);
        assert!(!lines[0].over);
        let _ = f.rent;
    }

    #[test]
    fn budget_annual_counts_the_whole_budget_period() {
        let mut f = fixture();
        let budget = cifra_domain::Budget::new(
            f.food,
            date(2025, 1, 1),
            12,
            Money::from_minor(500000, Currency::EUR),
        );
        f.store.upsert_budget(&budget).unwrap();
        // A marzo il budget annuale deve contare anche gennaio e febbraio.
        let lines =
            budget_progress(&f.store, Period::month(2025, 3).unwrap(), Currency::EUR).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].spent.minor(), 480000);
        assert_eq!(lines[0].available.minor(), 500000);
        assert_eq!(lines[0].remaining.minor(), 20000);
        assert_eq!(lines[0].months, 12);
        assert!(!lines[0].over);
    }

    #[test]
    fn budget_carry_over_adds_previous_leftover() {
        let mut f = fixture();
        for month in [1_u32, 2] {
            let mut budget = cifra_domain::Budget::new(
                f.food,
                date(2025, month, 1),
                1,
                Money::from_minor(50000, Currency::EUR),
            );
            budget.carry_over = true;
            f.store.upsert_budget(&budget).unwrap();
        }
        let lines =
            budget_progress(&f.store, Period::month(2025, 2).unwrap(), Currency::EUR).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].carry.minor(), 10000);
        assert_eq!(lines[0].available.minor(), 60000);
        assert_eq!(lines[0].spent.minor(), 40000);
        assert_eq!(lines[0].remaining.minor(), 20000);
        assert!(lines[0].carry_over);
    }

    #[test]
    fn budget_carry_over_ignores_periods_without_the_flag() {
        let mut f = fixture();
        for (month, carry) in [(1_u32, false), (2, true)] {
            let mut budget = cifra_domain::Budget::new(
                f.food,
                date(2025, month, 1),
                1,
                Money::from_minor(50000, Currency::EUR),
            );
            budget.carry_over = carry;
            f.store.upsert_budget(&budget).unwrap();
        }
        let lines =
            budget_progress(&f.store, Period::month(2025, 2).unwrap(), Currency::EUR).unwrap();
        assert_eq!(lines[0].carry.minor(), 0);
        assert_eq!(lines[0].available.minor(), 50000);
    }

    #[test]
    fn budget_carry_over_keeps_a_negative_difference() {
        let mut f = fixture();
        for (month, amount) in [(1_u32, 30000_i64), (2, 45000)] {
            let mut budget = cifra_domain::Budget::new(
                f.food,
                date(2025, month, 1),
                1,
                Money::from_minor(amount, Currency::EUR),
            );
            budget.carry_over = true;
            f.store.upsert_budget(&budget).unwrap();
        }
        // Gennaio: 30.000 di budget, 40.000 spesi → −10.000 di riporto.
        let lines =
            budget_progress(&f.store, Period::month(2025, 2).unwrap(), Currency::EUR).unwrap();
        assert_eq!(lines[0].carry.minor(), -10000);
        assert_eq!(lines[0].available.minor(), 35000);
        assert_eq!(lines[0].spent.minor(), 40000);
        assert_eq!(lines[0].remaining.minor(), -5000);
        assert!(lines[0].over);
    }

    #[test]
    fn subscriptions_are_explained() {
        let mut f = fixture();
        let payee = f.store.ensure_payee("Palestra").unwrap();
        for month in 1..=4 {
            let mut entry = JournalEntry::transfer(
                date(2025, month, 5),
                f.bank,
                f.store.accounts_of_kind(AccountKind::Expense).unwrap()[0].id,
                Money::from_minor(-3000, Currency::EUR),
                "Abbonamento",
            )
            .unwrap();
            entry.payee_id = Some(payee);
            entry.postings[1].category_id = Some(f.food);
            f.store.insert_entry(&entry).unwrap();
        }
        let found = insights(&f.store, Period::month(2025, 12).unwrap(), Currency::EUR).unwrap();
        assert!(found.iter().any(|item| item.title.contains("Palestra")));
        assert!(found.iter().any(|item| !item.because.is_empty()));
    }

    #[test]
    fn monthly_flows_cover_requested_months() {
        let f = fixture();
        let flows = monthly_flows(&f.store, date(2025, 12, 31), 6, Currency::EUR).unwrap();
        assert_eq!(flows.len(), 6);
        assert_eq!(flows.last().unwrap().month, date(2025, 12, 1));
        assert_eq!(flows[0].income.minor(), 300000);
    }

    #[test]
    fn trial_balance_equals_postings() {
        let f = fixture();
        let balance = trial_balance(&f.store, date(2025, 12, 31)).unwrap();
        let _ = f.salary;
        assert_eq!(balance.get("Conto corrente").unwrap().minor(), 2040000);
    }

    #[test]
    fn entry_source_and_status_survive_roundtrip() {
        let mut store = Store::in_memory(SecretKey::from_bytes([2_u8; 32])).unwrap();
        let a = Account::new(AccountKind::Asset, "A", Currency::EUR, date(2025, 1, 1));
        let b = Account::new(AccountKind::Asset, "B", Currency::EUR, date(2025, 1, 1));
        store.insert_account(&a).unwrap();
        store.insert_account(&b).unwrap();
        let mut entry = JournalEntry::transfer(
            date(2025, 2, 2),
            a.id,
            b.id,
            Money::from_minor(1000, Currency::EUR),
            "giro",
        )
        .unwrap();
        entry.status = EntryStatus::Reconciled;
        entry.source = EntrySource::Import;
        store.insert_entry(&entry).unwrap();
        let loaded = store.entry(entry.id).unwrap().unwrap();
        assert_eq!(loaded.status, EntryStatus::Reconciled);
        assert_eq!(loaded.source, EntrySource::Import);
        let _ = Posting::new(entry.id, a.id, Money::zero(Currency::EUR));
    }

    #[test]
    fn report_groups_payees_and_accounts() {
        let f = fixture();
        let result = report(&f.store, Period::year(2025).unwrap(), Currency::EUR).unwrap();
        assert_eq!(result.statement.total_income.minor(), 3600000);
        assert_eq!(result.statement.total_expenses.minor(), 1560000);
        assert_eq!(result.previous, Period::year(2024).unwrap());

        let supermarket = result
            .payees
            .iter()
            .find(|row| row.name.as_deref() == Some("Supermercato"))
            .expect("beneficiario delle spese");
        assert_eq!(supermarket.total.minor(), 480000);
        assert_eq!(supermarket.count, 12);
        assert!(!supermarket.is_income);

        let account = result
            .accounts
            .iter()
            .find(|row| row.name.as_deref() == Some("Conto corrente"))
            .expect("conto di appoggio");
        assert_eq!(account.income.minor(), 3600000);
        assert_eq!(account.expenses.minor(), 1560000);
        assert_eq!(account.net.minor(), 2040000);
        assert_eq!(account.count, 36);
    }

    #[test]
    fn report_excludes_transfers_between_accounts() {
        let mut f = fixture();
        let savings = Account::new(
            AccountKind::Asset,
            "Risparmio",
            Currency::EUR,
            date(2025, 1, 1),
        );
        f.store.insert_account(&savings).unwrap();
        let before = report(&f.store, Period::year(2025).unwrap(), Currency::EUR).unwrap();

        let transfer = JournalEntry::transfer(
            date(2025, 6, 15),
            savings.id,
            f.bank,
            Money::from_minor(500000, Currency::EUR),
            "Giroconto",
        )
        .unwrap();
        f.store.insert_entry(&transfer).unwrap();

        let after = report(&f.store, Period::year(2025).unwrap(), Currency::EUR).unwrap();
        assert_eq!(
            after.statement.total_income.minor(),
            before.statement.total_income.minor()
        );
        assert_eq!(
            after.statement.total_expenses.minor(),
            before.statement.total_expenses.minor()
        );
        assert_eq!(after.accounts.len(), before.accounts.len());
        assert!(after
            .accounts
            .iter()
            .all(|row| row.name.as_deref() != Some("Risparmio")));
    }

    #[test]
    fn report_comparison_uses_the_previous_period() {
        let f = fixture();
        let result = report(&f.store, Period::month(2025, 2).unwrap(), Currency::EUR).unwrap();
        assert_eq!(result.previous, Period::month(2025, 1).unwrap());
        let food = result
            .categories
            .iter()
            .find(|row| row.name == "Alimentari")
            .expect("categoria alimentari");
        assert_eq!(food.current.minor(), 40000);
        assert_eq!(food.previous.minor(), 40000);
        assert_eq!(food.delta.minor(), 0);
        assert_eq!(food.change, Some(Decimal::ZERO));
    }

    #[test]
    fn report_comparison_uses_the_previous_quarter() {
        let f = fixture();
        let result = report(&f.store, Period::quarter(2025, 1).unwrap(), Currency::EUR).unwrap();
        assert_eq!(result.previous, Period::quarter(2024, 4).unwrap());
        assert_eq!(result.previous.start, date(2024, 10, 1));
        assert_eq!(result.previous.end, date(2024, 12, 31));
    }

    #[test]
    fn report_keeps_refunds_negative() {
        let mut f = fixture();
        let expenses = f.store.accounts_of_kind(AccountKind::Expense).unwrap()[0].id;
        let mut refund = JournalEntry::transfer(
            date(2025, 2, 20),
            f.bank,
            expenses,
            Money::from_minor(10000, Currency::EUR),
            "Rimborso spesa",
        )
        .unwrap();
        refund.postings[1].category_id = Some(f.food);
        f.store.insert_entry(&refund).unwrap();

        let result = report(&f.store, Period::month(2025, 2).unwrap(), Currency::EUR).unwrap();
        let food = result
            .categories
            .iter()
            .find(|row| row.name == "Alimentari")
            .expect("categoria alimentari");
        assert_eq!(food.current.minor(), 30000);
        assert_eq!(food.delta.minor(), -10000);
        assert_eq!(food.change, Some(Decimal::new(-25, 2)));
        assert_eq!(result.statement.total_expenses.minor(), 120000);
    }

    #[test]
    fn report_comparison_has_no_percentage_without_a_baseline() {
        let mut store = Store::in_memory(SecretKey::from_bytes([3_u8; 32])).unwrap();
        let bank = Account::new(
            AccountKind::Asset,
            "Conto corrente",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let expense = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&bank).unwrap();
        store.insert_account(&expense).unwrap();
        let category = Category::new(CategoryKind::Expense, "Alimentari");
        store.insert_category(&category).unwrap();
        let mut entry = JournalEntry::transfer(
            date(2025, 2, 10),
            bank.id,
            expense.id,
            Money::from_minor(-10000, Currency::EUR),
            "Spesa",
        )
        .unwrap();
        entry.postings[1].category_id = Some(category.id);
        store.insert_entry(&entry).unwrap();

        let february = report(&store, Period::month(2025, 2).unwrap(), Currency::EUR).unwrap();
        let row = february
            .categories
            .iter()
            .find(|row| row.name == "Alimentari")
            .unwrap();
        assert_eq!(row.current.minor(), 10000);
        assert_eq!(row.previous.minor(), 0);
        assert_eq!(row.change, None);

        let march = report(&store, Period::month(2025, 3).unwrap(), Currency::EUR).unwrap();
        let row = march
            .categories
            .iter()
            .find(|row| row.name == "Alimentari")
            .unwrap();
        assert_eq!(row.current.minor(), 0);
        assert_eq!(row.previous.minor(), 10000);
        assert_eq!(row.change, Some(Decimal::from(-1)));
    }

    #[test]
    fn report_of_an_empty_period_is_zeroed() {
        let f = fixture();
        let result = report(&f.store, Period::month(2024, 1).unwrap(), Currency::EUR).unwrap();
        assert!(result.statement.total_income.is_zero());
        assert!(result.statement.total_expenses.is_zero());
        assert!(result.payees.is_empty());
        assert!(result.accounts.is_empty());
        assert!(result.categories.is_empty());
        assert_eq!(result.previous, Period::month(2023, 12).unwrap());
    }
}
