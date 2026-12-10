//! Motore di rendiconti e analisi.
//!
//! Tutto deriva dagli stessi `posting`: se il Sankey e il rendiconto non
//! quadrano al centesimo, è un bug di questo crate. Le funzioni qui non
//! contengono logica fiscale né raccomandazioni: producono numeri verificabili.

#![forbid(unsafe_code)]

use chrono::{Datelike, Months, NaiveDate};
use cifra_domain::{
    AccountId, AccountKind, Budget, CategoryId, CategoryKind, CustomerId, Invoice, InvoiceId,
    InvoiceStatus, Period,
};
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::{OverviewFact, Store, StoreError};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::str::FromStr;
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
        // Un lotto non esiste prima della sua data di acquisizione: senza
        // questo filtro un acquisto futuro gonfierebbe il valore passato
        // (stesso filtro di `portfolio()` in cifra-invest). PAT-2: il lotto
        // acquistato a ottobre non conta nel netto al 30/09/2026.
        if lot.acquired_on > as_of {
            continue;
        }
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

/// Stato patrimoniale a una data con confronto alla fine dell'anno precedente (ARC-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetWorthReport {
    pub as_of: NaiveDate,
    pub current: NetWorth,
    pub previous: NetWorth,
    /// Quote delle voci sull'attività corrente, in percentuale (0..100); assenti se l'attività è zero.
    pub liquid_share: Option<Decimal>,
    pub invested_share: Option<Decimal>,
    pub other_share: Option<Decimal>,
    pub net_delta: Money,
    /// Variazione del patrimonio netto in percentuale; assente se il netto precedente è zero.
    pub net_delta_pct: Option<Decimal>,
}

fn net_worth_share(part: Money, total: Money) -> Option<Decimal> {
    if total.is_zero() {
        None
    } else {
        Some(Decimal::from(part.minor()) * Decimal::from(100) / Decimal::from(total.minor()))
    }
}

/// Stato patrimoniale a `as_of` confrontato con la fine dell'anno precedente.
/// La variazione del netto non è mai eguagliata al saldo del periodo:
/// comprende rivalutazioni, apporti e movimenti non economici; il report la
/// mostra e la scompone, non la eguaglia al risparmio.
pub fn net_worth_report(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<NetWorthReport, EngineError> {
    let current = net_worth(store, as_of, base)?;
    let previous_date = NaiveDate::from_ymd_opt(as_of.year() - 1, 12, 31)
        .ok_or_else(|| EngineError::Invalid("fine anno precedente".into()))?;
    let previous = net_worth(store, previous_date, base)?;
    let net_delta = current.net.checked_sub(previous.net)?;
    let net_delta_pct = if previous.net.is_zero() {
        None
    } else {
        Some(
            Decimal::from(net_delta.minor()) * Decimal::from(100)
                / Decimal::from(previous.net.minor()),
        )
    };
    let liquid_share = net_worth_share(current.liquid, current.assets);
    let invested_share = net_worth_share(current.invested, current.assets);
    let other_share = net_worth_share(current.other_assets, current.assets);
    Ok(NetWorthReport {
        as_of,
        current,
        previous,
        liquid_share,
        invested_share,
        other_share,
        net_delta,
        net_delta_pct,
    })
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

/// Annotazione automatica del quadro: una misura del periodo con i dati che
/// servono a scriverla, senza aritmetica nella pagina.
#[derive(Debug, Clone, PartialEq)]
pub enum OverviewAnnotation {
    /// Quanto pesano le uscite sulle entrate del periodo.
    ExpenseShare {
        expenses: Money,
        income: Money,
        share: Decimal,
    },
    /// La voce di spesa più pesante del periodo e il suo peso sulle uscite.
    TopExpense {
        name: String,
        amount: Money,
        share: Decimal,
    },
    /// Variazione del patrimonio netto dall'inizio alla fine del periodo.
    NetWorthChange {
        from: Money,
        to: Money,
        change: Money,
    },
}

/// Regola delle annotazioni, scritta in fondo alla sezione del quadro.
pub const OVERVIEW_RULE: &str = "annotazioni = misure del periodo calcolate dal motore: peso delle uscite sulle entrate, voce di spesa più pesante con il suo peso sulle uscite, variazione del patrimonio netto dall'inizio alla fine del periodo; nessun giudizio e nessuna previsione; le voci senza dati non compaiono";

/// Al massimo tre annotazioni, in ordine di lettura. Si omettono quelle che non
/// hanno dati: senza spese non c'è voce più pesante, senza entrate non c'è peso
/// sulle entrate, con patrimonio invariato non c'è variazione da raccontare.
pub fn overview_annotations(
    statement: &IncomeStatement,
    net_start: Option<&NetWorth>,
    net_now: &NetWorth,
) -> Vec<OverviewAnnotation> {
    let mut notes = Vec::with_capacity(3);

    if statement.total_expenses.is_positive() {
        if let Some(top) = statement
            .expenses
            .iter()
            .filter(|row| row.total.is_positive())
            .max_by_key(|row| row.total.minor())
        {
            notes.push(OverviewAnnotation::TopExpense {
                name: top.name.clone(),
                amount: top.total,
                share: Decimal::from(top.total.minor())
                    / Decimal::from(statement.total_expenses.minor()),
            });
        }
    }

    if statement.total_income.is_positive() && statement.total_expenses.is_positive() {
        notes.push(OverviewAnnotation::ExpenseShare {
            expenses: statement.total_expenses,
            income: statement.total_income,
            share: Decimal::from(statement.total_expenses.minor())
                / Decimal::from(statement.total_income.minor()),
        });
    }

    // Senza il patrimonio a inizio periodo (per esempio un cambio mancante in
    // quella data) la variazione non si racconta: non si inventa uno zero.
    if let Some(net_start) = net_start {
        let change = Money::from_minor(net_now.net.minor() - net_start.net.minor(), net_now.base);
        if !change.is_zero() {
            notes.push(OverviewAnnotation::NetWorthChange {
                from: net_start.net,
                to: net_now.net,
                change,
            });
        }
    }

    notes
}

/// Come scegliere il periodo di confronto rispetto a quello di riferimento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonMode {
    /// Periodo precedente di pari durata.
    Previous,
    /// Stesso intervallo spostato indietro di dodici mesi.
    Year,
    /// Intervallo scelto esplicitamente.
    Custom(Period),
}

/// Stato di una categoria fra i due periodi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonState {
    Both,
    /// Presente solo nel periodo B.
    New,
    /// Presente solo nel periodo A.
    Gone,
}

impl ComparisonState {
    pub fn key(self) -> &'static str {
        match self {
            ComparisonState::Both => "both",
            ComparisonState::New => "new",
            ComparisonState::Gone => "gone",
        }
    }
}

/// Una categoria con le somme dei due periodi e la loro differenza.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparisonRow {
    pub category_id: Option<String>,
    pub name: String,
    pub a: Money,
    pub b: Money,
    pub delta: Money,
    /// Differenza rispetto ad A; assente quando A è zero.
    pub percent: Option<Decimal>,
    pub state: ComparisonState,
}

/// Confronto fra due periodi sull'intera base movimenti, per categoria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodComparison {
    pub a: Period,
    pub b: Period,
    pub base: Currency,
    pub rows: Vec<ComparisonRow>,
    pub total_a: Money,
    pub total_b: Money,
    pub delta: Money,
    pub percent: Option<Decimal>,
    pub new_count: u32,
    pub gone_count: u32,
}

/// Risolve i due periodi effettivi per un confronto.
///
/// `Year` sposta inizio e fine indietro di dodici mesi (il 29 febbraio si
/// aggancia all'ultimo giorno del mese di arrivo). `Custom` richiede che i due
/// intervalli non si sovrappongano: i movimenti sarebbero contati due volte.
pub fn comparison_periods(
    reference: Period,
    mode: ComparisonMode,
) -> Result<(Period, Period), EngineError> {
    let other = match mode {
        ComparisonMode::Previous => previous_year_or_period(reference, false)?,
        ComparisonMode::Year => previous_year_or_period(reference, true)?,
        ComparisonMode::Custom(period) => period,
    };
    if reference.start <= other.end && other.start <= reference.end {
        return Err(EngineError::Invalid("periodi sovrapposti".into()));
    }
    Ok((reference, other))
}

/// Periodo di confronto: mese intero con mese intero, anno con anno,
/// altrimenti intervallo di pari durata immediatamente precedente (o, per
/// l'anno su anno, spostato di dodici mesi).
fn previous_year_or_period(period: Period, year: bool) -> Result<Period, EngineError> {
    if !year && period.start.day() == 1 {
        let first =
            Period::month(period.start.year(), period.start.month()).map_err(EngineError::from)?;
        if first.end == period.end {
            let (year, month) = if period.start.month() == 1 {
                (period.start.year() - 1, 12)
            } else {
                (period.start.year(), period.start.month() - 1)
            };
            return Period::month(year, month).map_err(EngineError::from);
        }
    }
    if year {
        return previous_year(period);
    }
    period.previous().map_err(EngineError::from)
}

/// Periodo corrispondente dell'anno precedente: mese intero con mese intero,
/// anno con anno, altrimenti stesso intervallo spostato di dodici mesi.
fn previous_year(period: Period) -> Result<Period, EngineError> {
    if period.start.day() == 1
        && Period::month(period.start.year(), period.start.month())
            .map(|month| month.end == period.end)
            .unwrap_or(false)
    {
        return Period::month(period.start.year() - 1, period.start.month())
            .map_err(EngineError::from);
    }
    if period.start.month() == 1
        && period.start.day() == 1
        && period.end.month() == 12
        && period.end.day() == 31
        && period.start.year() == period.end.year()
    {
        return Period::year(period.start.year() - 1).map_err(EngineError::from);
    }
    let start = shift_back_year(period.start)?;
    let end = shift_back_year(period.end)?;
    Period::new(start, end).map_err(EngineError::from)
}

fn shift_back_year(date: NaiveDate) -> Result<NaiveDate, EngineError> {
    let year = date.year() - 1;
    let month_end = Period::month(year, date.month())?.end;
    NaiveDate::from_ymd_opt(year, date.month(), date.day().min(month_end.day()))
        .ok_or_else(|| EngineError::Invalid("anno precedente".into()))
}

/// Confronta le somme per categoria di due periodi, sull'intera base movimenti.
///
/// Le differenze sono `B - A`; la percentuale è rapportata al valore assoluto di
/// A ed è assente quando A vale zero. Le righe sono ordinate per impatto
/// (differenza assoluta decrescente) e poi per nome.
pub fn period_comparison(
    store: &Store,
    reference: Period,
    mode: ComparisonMode,
    base: Currency,
) -> Result<PeriodComparison, EngineError> {
    let (a, b) = comparison_periods(reference, mode)?;
    let span = Period::new(a.start.min(b.start), a.end.max(b.end))?;
    let details = store.postings_detail(Some(span))?;

    let mut sums: HashMap<String, (String, i64, i64)> = HashMap::new();
    let mut seen_a: HashSet<String> = HashSet::new();
    let mut seen_b: HashSet<String> = HashSet::new();
    let mut total_a = Money::zero(base);
    let mut total_b = Money::zero(base);
    for detail in &details {
        // Solo i movimenti economici: entrate e uscite, una volta per scrittura.
        if !matches!(
            detail.account_kind,
            AccountKind::Income | AccountKind::Expense
        ) {
            continue;
        }
        let key = detail
            .category_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| format!("account:{}", detail.account_name));
        let bucket = if a.contains(detail.booked_on) {
            seen_a.insert(key.clone());
            &mut total_a
        } else if b.contains(detail.booked_on) {
            seen_b.insert(key.clone());
            &mut total_b
        } else {
            continue;
        };
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        *bucket = bucket.checked_add(converted)?;
        let name = detail
            .category_name
            .clone()
            .unwrap_or_else(|| detail.account_name.clone());
        let row = sums.entry(key.clone()).or_insert_with(|| (name, 0, 0));
        if a.contains(detail.booked_on) {
            row.1 += converted.minor();
        } else {
            row.2 += converted.minor();
        }
    }

    let mut rows: Vec<ComparisonRow> = sums
        .into_iter()
        .map(|(key, (name, value_a, value_b))| {
            let money_a = Money::from_minor(value_a, base);
            let money_b = Money::from_minor(value_b, base);
            let delta = Money::from_minor(value_b - value_a, base);
            let percent = if value_a == 0 {
                None
            } else {
                Some(Decimal::from(value_b - value_a) / Decimal::from(value_a.abs()))
            };
            let state = match (seen_a.contains(&key), seen_b.contains(&key)) {
                (true, true) => ComparisonState::Both,
                (false, true) => ComparisonState::New,
                _ => ComparisonState::Gone,
            };
            ComparisonRow {
                category_id: (!key.starts_with("account:")).then_some(key.clone()),
                name,
                a: money_a,
                b: money_b,
                delta,
                percent,
                state,
            }
        })
        .collect();
    rows.sort_by(|left, right| {
        right
            .delta
            .minor()
            .abs()
            .cmp(&left.delta.minor().abs())
            .then_with(|| left.name.cmp(&right.name))
    });
    let delta = Money::from_minor(total_b.minor() - total_a.minor(), base);
    let percent = if total_a.minor() == 0 {
        None
    } else {
        Some(
            Decimal::from(total_b.minor() - total_a.minor()) / Decimal::from(total_a.minor().abs()),
        )
    };
    Ok(PeriodComparison {
        a,
        b,
        base,
        new_count: rows
            .iter()
            .filter(|row| row.state == ComparisonState::New)
            .count() as u32,
        gone_count: rows
            .iter()
            .filter(|row| row.state == ComparisonState::Gone)
            .count() as u32,
        rows,
        total_a,
        total_b,
        delta,
        percent,
    })
}

/// Periodo immediatamente precedente, di pari durata (giorni inclusi).
/// Un periodo della tendenza del risparmio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingsPoint {
    pub period: Period,
    pub income: Money,
    pub expenses: Money,
    pub saved: Money,
    /// Risparmio sulle entrate; `None` se le entrate non sono positive.
    pub rate: Option<Decimal>,
}

/// Risparmio del periodo, riserva liquida e tendenza dei periodi precedenti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingsReport {
    pub period: Period,
    /// Numero di periodi della tendenza, riferimento compreso.
    pub months: usize,
    pub income: Money,
    pub expenses: Money,
    pub saved: Money,
    pub rate: Option<Decimal>,
    /// Liquidità a fine periodo: la riserva disponibile.
    pub reserve: Money,
    /// Uscite medie per mese di calendario nel periodo scelto.
    pub monthly_expenses: Money,
    /// Mesi di spesa coperti dalla riserva; `None` senza uscite.
    pub emergency_months: Option<Decimal>,
    pub trend: Vec<SavingsPoint>,
}

/// Mesi di calendario toccati dal periodo, almeno uno.
fn period_months(period: Period) -> i64 {
    let start = i64::from(period.start.year()) * 12 + i64::from(period.start.month());
    let end = i64::from(period.end.year()) * 12 + i64::from(period.end.month());
    (end - start + 1).max(1)
}

fn savings_point(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<SavingsPoint, EngineError> {
    let statement = income_statement(store, period, base)?;
    let rate = if statement.total_income.is_positive() {
        Some(share(statement.net, statement.total_income))
    } else {
        None
    };
    Ok(SavingsPoint {
        period,
        income: statement.total_income,
        expenses: statement.total_expenses,
        saved: statement.net,
        rate,
    })
}

/// Periodo precedente dello stesso tipo: mese di calendario, anno di
/// calendario o, per gli intervalli liberi, periodo di pari durata.
fn preceding_savings_period(period: Period) -> Result<Period, EngineError> {
    let whole_month = period.start.day() == 1
        && period.end == Period::month(period.start.year(), period.start.month())?.end;
    if whole_month {
        let (year, month) = if period.start.month() == 1 {
            (period.start.year() - 1, 12)
        } else {
            (period.start.year(), period.start.month() - 1)
        };
        return Period::month(year, month).map_err(EngineError::from);
    }
    let whole_year = period.start.month() == 1
        && period.start.day() == 1
        && period.end.month() == 12
        && period.end.day() == 31;
    if whole_year {
        return Period::year(period.start.year() - 1).map_err(EngineError::from);
    }
    period.previous().map_err(EngineError::from)
}

/// Risparmio del periodo scelto, riserva liquida e tendenza sugli ultimi
/// `months` periodi dello stesso tipo (mese, anno o pari durata).
pub fn savings_report(
    store: &Store,
    reference: Period,
    months: usize,
    base: Currency,
) -> Result<SavingsReport, EngineError> {
    let months = months.clamp(1, 24);
    let mut periods = Vec::with_capacity(months);
    periods.push(reference);
    let mut cursor = reference;
    for _ in 1..months {
        cursor = preceding_savings_period(cursor)?;
        periods.push(cursor);
    }
    periods.reverse();
    let trend = periods
        .into_iter()
        .map(|period| savings_point(store, period, base))
        .collect::<Result<Vec<_>, EngineError>>()?;
    let current = trend
        .last()
        .cloned()
        .ok_or_else(|| EngineError::Invalid("periodo mancante".into()))?;

    let span = period_months(reference);
    let monthly_minor = if current.expenses.minor() >= 0 {
        (current.expenses.minor() + span / 2) / span
    } else {
        (current.expenses.minor() - span / 2) / span
    };
    let monthly_expenses = Money::from_minor(monthly_minor, base);
    let reserve = net_worth(store, reference.end, base)?.liquid;
    let emergency_months = if monthly_expenses.is_positive() {
        Some(Decimal::from(reserve.minor()) / Decimal::from(monthly_expenses.minor()))
    } else {
        None
    };

    Ok(SavingsReport {
        period: reference,
        months,
        income: current.income,
        expenses: current.expenses,
        saved: current.saved,
        rate: current.rate,
        reserve,
        monthly_expenses,
        emergency_months,
        trend,
    })
}

/// Un mese della previsione di cassa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashflowMonth {
    pub month: NaiveDate,
    pub inflow: Money,
    pub outflow: Money,
    pub net: Money,
    /// Saldo di liquidità a fine mese.
    pub balance: Money,
    /// Saldo più basso toccato nel mese.
    pub low: Money,
    /// True quando il saldo scende sotto la soglia dopo esserle stato sopra.
    pub critical: bool,
}

/// Scadenza responsabile di un passaggio sotto la soglia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashflowCause {
    pub name: String,
    pub date: NaiveDate,
    pub amount: Money,
}

/// Un mese in cui il saldo attraversa la soglia minima verso il basso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashflowCritical {
    pub month: NaiveDate,
    /// Giorno del primo passaggio sotto la soglia.
    pub date: NaiveDate,
    /// Saldo subito dopo il passaggio.
    pub balance: Money,
    pub causes: Vec<CashflowCause>,
}

/// Previsione di cassa sui mesi successivi, dalle scadenze già nel dominio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashflowForecast {
    pub as_of: NaiveDate,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub months: u32,
    /// Liquidità al giorno di riferimento: lo stesso saldo delle altre pagine.
    pub opening: Money,
    /// Soglia minima: le uscite medie mensili del periodo scelto.
    pub threshold: Option<Money>,
    pub months_detail: Vec<CashflowMonth>,
    pub closing: Money,
    pub inflow: Money,
    pub outflow: Money,
    pub critical: Vec<CashflowCritical>,
    /// Scadenze e ricorrenze considerate nella finestra.
    pub entries: u32,
    /// Perché la previsione è piatta, quando non ci sono scadenze.
    pub missing: Option<&'static str>,
    pub rule: &'static str,
}

/// Previsione della liquidità mese per mese sull'orizzonte richiesto.
///
/// Il saldo di partenza è la liquidità al giorno di riferimento (fine del
/// periodo scelto); i movimenti sono le scadenze, le ricorrenze e gli
/// abbonamenti rilevati che il calendario del motore conosce. Nessuna stima:
/// se la finestra non ha scadenze il risultato lo dichiara.
pub fn cashflow_forecast(
    store: &Store,
    reference: Period,
    months: u32,
    base: Currency,
) -> Result<CashflowForecast, EngineError> {
    let months = months.clamp(1, 24);
    let as_of = reference.end;
    let from = as_of
        .checked_add_days(chrono::Days::new(1))
        .ok_or_else(|| EngineError::Invalid("giorno successivo".into()))?;
    let calendar = schedule_overview(store, from, months, base)?;
    let opening = net_worth(store, as_of, base)?.liquid;
    // Soglia minima: un mese di uscite medie sugli ultimi dodici mesi, così
    // non sparisce quando il periodo scelto è un mese senza movimenti.
    let history_start = as_of
        .checked_sub_months(Months::new(12))
        .and_then(|day| day.checked_add_days(chrono::Days::new(1)))
        .ok_or_else(|| EngineError::Invalid("inizio storia".into()))?;
    let history = Period::new(history_start, as_of)?;
    let monthly_expenses = savings_report(store, history, 1, base)?.monthly_expenses;
    let threshold = if monthly_expenses.is_positive() {
        Some(monthly_expenses)
    } else {
        None
    };

    let mut balance = opening;
    let mut inflow_total = Money::zero(base);
    let mut outflow_total = Money::zero(base);
    let mut months_detail = Vec::with_capacity(calendar.months_detail.len());
    let mut critical = Vec::new();
    for month in &calendar.months_detail {
        let start_balance = balance;
        let mut inflow = Money::zero(base);
        let mut outflow = Money::zero(base);
        let mut net = Money::zero(base);
        let mut low = balance;
        let mut crossing: Option<(NaiveDate, Money)> = None;
        let mut causes: Vec<CashflowCause> = Vec::new();
        for entry in &month.entries {
            if entry.amount.minor() >= 0 {
                inflow = inflow.checked_add(entry.amount)?;
            } else {
                outflow = outflow.checked_sub(entry.amount)?;
            }
            net = net.checked_add(entry.amount)?;
            balance = balance.checked_add(entry.amount)?;
            if balance.minor() < low.minor() {
                low = balance;
            }
            if let Some(limit) = threshold {
                let crossed = crossing.is_some();
                if !crossed
                    && start_balance.minor() >= limit.minor()
                    && balance.minor() < limit.minor()
                {
                    crossing = Some((entry.date, balance));
                }
                if (crossing.is_some() || crossed)
                    && entry.amount.minor() < 0
                    && crossing.is_some_and(|(date, _)| entry.date <= date)
                {
                    causes.push(CashflowCause {
                        name: entry.name.clone(),
                        date: entry.date,
                        amount: entry.amount,
                    });
                }
            }
        }
        inflow_total = inflow_total.checked_add(inflow)?;
        outflow_total = outflow_total.checked_add(outflow)?;
        months_detail.push(CashflowMonth {
            month: month.month,
            inflow,
            outflow,
            net,
            balance,
            low,
            critical: crossing.is_some(),
        });
        if let Some((date, after)) = crossing {
            causes.truncate(6);
            critical.push(CashflowCritical {
                month: month.month,
                date,
                balance: after,
                causes,
            });
        }
    }

    let entry_count = calendar
        .entries
        .iter()
        .filter(|entry| entry.date >= from)
        .count() as u32;
    let missing = if entry_count == 0 {
        Some("nessuna scadenza né ricorrenza nella finestra: il saldo atteso resta quello attuale")
    } else {
        None
    };

    Ok(CashflowForecast {
        as_of,
        from,
        to: calendar.to,
        months,
        opening,
        threshold,
        months_detail,
        closing: balance,
        inflow: inflow_total,
        outflow: outflow_total,
        critical,
        entries: entry_count,
        missing,
        rule: "saldo atteso = liquidità a fine periodo + incassi e pagamenti di scadenze, ricorrenze e abbonamenti rilevati, mese per mese; soglia minima = un mese di uscite medie degli ultimi dodici mesi, assente senza uscite; un mese è critico quando il saldo scende sotto la soglia dopo esserle stato sopra, e le cause sono le uscite fino a quel giorno; nessuna stima dove il calendario non ha scadenze",
    })
}

pub fn previous_period(period: Period) -> Result<Period, EngineError> {
    let days = (period.end - period.start).num_days() + 1;
    let end = period.start - chrono::Duration::days(1);
    let start = end - chrono::Duration::days(days - 1);
    Period::new(start, end).map_err(EngineError::from)
}

/// Confronto di un nodo fra periodo corrente e precedente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowComparisonRow {
    pub id: String,
    pub label: String,
    pub current: Money,
    pub previous: Money,
    pub delta: Money,
}

/// Confronta i nodi del Sankey corrente con quelli del periodo precedente di
/// pari durata. I nodi sono accoppiati per identificativo; quelli che esistono
/// solo nel periodo precedente compaiono con valore corrente zero.
pub fn flow_comparison(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<Vec<FlowComparisonRow>, EngineError> {
    let current = sankey(store, period, base)?;
    let previous = sankey(store, previous_period(period)?, base)?;
    let before: HashMap<&str, &SankeyNode> = previous
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let mut rows: Vec<FlowComparisonRow> = Vec::new();
    for node in &current.nodes {
        let previous_amount = before
            .get(node.id.as_str())
            .map(|node| node.amount)
            .unwrap_or_else(|| Money::zero(base));
        rows.push(FlowComparisonRow {
            id: node.id.clone(),
            label: node.label.clone(),
            current: node.amount,
            previous: previous_amount,
            delta: node.amount.checked_sub(previous_amount)?,
        });
    }
    for node in &previous.nodes {
        if current.nodes.iter().any(|entry| entry.id == node.id) {
            continue;
        }
        rows.push(FlowComparisonRow {
            id: node.id.clone(),
            label: node.label.clone(),
            current: Money::zero(base),
            previous: node.amount,
            delta: Money::zero(base).checked_sub(node.amount)?,
        });
    }
    Ok(rows)
}

/// Movimento dietro un nodo del Sankey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowEntry {
    pub entry_id: String,
    pub booked_on: NaiveDate,
    pub description: String,
    pub payee: Option<String>,
    pub account: String,
    /// Importo economico nel segno del nodo: sempre positivo, sommabile al totale.
    pub amount: Money,
}

/// Dettaglio di un nodo: i movimenti che lo compongono, nell'ordine del registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowDrilldown {
    pub node_id: String,
    pub label: String,
    pub total: Money,
    pub entries: Vec<FlowEntry>,
}

/// Movimenti che compongono un nodo del Sankey. Il nodo è identificato dallo
/// stesso id del grafico (`src:cat:<uuid>`, `cat:<uuid>`…): nessuna euristica
/// nel front-end e nessun conteggio duplicato.
pub fn flow_entries(
    store: &Store,
    period: Period,
    base: Currency,
    node_id: &str,
) -> Result<FlowDrilldown, EngineError> {
    let graph = sankey(store, period, base)?;
    let node = graph
        .nodes
        .iter()
        .find(|node| node.id == node_id)
        .ok_or_else(|| EngineError::Invalid(format!("nodo del Sankey sconosciuto: {node_id}")))?;
    // Gli id del grafico sono `src:<categoria|account:nome>` per le entrate e
    // `cat:<categoria|name:nome>` per le uscite: chiave unica, niente euristiche.
    let (wants_income, key) = if let Some(key) = node_id.strip_prefix("src:") {
        (true, key)
    } else if let Some(key) = node_id.strip_prefix("cat:") {
        (false, key)
    } else {
        (false, "")
    };
    let matches_key = |detail: &cifra_store::PostingDetail| -> bool {
        if let Some(name) = key.strip_prefix("account:") {
            detail.category_id.is_none() && detail.account_name == name
        } else if let Some(name) = key.strip_prefix("name:") {
            detail.category_id.is_none() && detail.account_name == name
        } else {
            !key.is_empty() && detail.category_id.map(|id| id.to_string()).as_deref() == Some(key)
        }
    };
    let essential = match node_id {
        "gruppo:essenziali" => Some(true),
        "gruppo:variabili" => Some(false),
        _ => None,
    };
    let mut entries = Vec::new();
    let mut total = Money::zero(base);
    for detail in store.postings_detail(Some(period))? {
        let is_income = detail.account_kind == AccountKind::Income;
        let is_expense = detail.account_kind == AccountKind::Expense;
        let matches = if let Some(essential) = essential {
            is_expense && detail.essential == essential
        } else if wants_income {
            is_income && matches_key(&detail)
        } else if node_id.starts_with("cat:") {
            is_expense && matches_key(&detail)
        } else {
            // Nodi di passaggio (`entrate`, gruppi, patrimonio): il dettaglio
            // appartiene ai nodi foglia, non alla somma.
            false
        };
        if !matches || detail.amount.is_zero() {
            continue;
        }
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let amount = if is_income {
            converted.checked_neg()?
        } else {
            converted
        };
        total = total.checked_add(amount)?;
        entries.push(FlowEntry {
            entry_id: detail.entry_id.to_string(),
            booked_on: detail.booked_on,
            description: detail.memo.clone(),
            payee: detail.payee_name.clone(),
            account: detail.account_name.clone(),
            amount,
        });
    }
    entries.sort_by(|left, right| {
        right
            .booked_on
            .cmp(&left.booked_on)
            .then_with(|| left.description.cmp(&right.description))
    });
    Ok(FlowDrilldown {
        node_id: node.id.clone(),
        label: node.label.clone(),
        total,
        entries,
    })
}

/// Una categoria di spesa con il suo comportamento nel periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpenseCategory {
    pub id: String,
    pub name: String,
    pub essential: bool,
    pub total: Money,
    pub entries: u32,
    pub active_months: u32,
    pub months: u32,
    /// Fissa quando compare in ogni mese del periodo, altrimenti variabile.
    pub fixed: bool,
}

/// Un beneficiario di spesa nel periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpensePayee {
    /// `None` quando il movimento non ha beneficiario.
    pub name: Option<String>,
    pub total: Money,
    pub entries: u32,
}

/// Uscite del periodo: categorie, essenziali vs discrezionali, fisse vs
/// variabili, beneficiari. Ogni numero nasce qui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpensesOverview {
    pub months: u32,
    pub total: Money,
    pub essential_total: Money,
    pub discretionary_total: Money,
    pub fixed_total: Money,
    pub variable_total: Money,
    pub categories: Vec<ExpenseCategory>,
    pub payees: Vec<ExpensePayee>,
}

/// Uscite degli ultimi `months` mesi che terminano nel mese di `until`, per
/// categoria e beneficiario. Fissa è una categoria che spende in ogni mese
/// della finestra: una regola, non un'impressione.
pub fn expenses_overview(
    store: &Store,
    until: NaiveDate,
    months: u32,
    base: Currency,
) -> Result<ExpensesOverview, EngineError> {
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
    let period = Period::new(first_month, last_month.end)?;
    let index_of = |date: NaiveDate| -> usize {
        (((date.year() as i64 - first_month.year() as i64) * 12 + date.month() as i64
            - first_month.month() as i64)
            .max(0)) as usize
    };
    let essential_by_id: HashMap<CategoryId, bool> = store
        .categories()?
        .into_iter()
        .map(|category| (category.id, category.essential))
        .collect();

    struct Bucket {
        name: String,
        essential: bool,
        per_month: Vec<i64>,
        entries: std::collections::HashSet<String>,
    }
    let mut buckets: BTreeMap<String, Bucket> = BTreeMap::new();
    let mut payees: BTreeMap<Option<String>, (i64, std::collections::HashSet<String>)> =
        BTreeMap::new();
    let mut total = 0i64;
    for detail in store.postings_detail(Some(period))? {
        if detail.account_kind != AccountKind::Expense || detail.amount.is_zero() {
            continue;
        }
        let Some(index) =
            (index_of(detail.booked_on) < months as usize).then(|| index_of(detail.booked_on))
        else {
            continue;
        };
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let value = if converted.minor() < 0 {
            converted.checked_neg()?
        } else {
            converted
        };
        let (id, name, essential) = match detail.category_id {
            Some(category) => (
                format!("cat:{category}"),
                detail
                    .category_name
                    .clone()
                    .unwrap_or_else(|| "Categoria".into()),
                essential_by_id.get(&category).copied().unwrap_or(false),
            ),
            None => (
                "uncategorized".to_string(),
                "Senza categoria".to_string(),
                false,
            ),
        };
        let bucket = buckets.entry(id).or_insert_with(|| Bucket {
            name,
            essential,
            per_month: vec![0; months as usize],
            entries: std::collections::HashSet::new(),
        });
        bucket.per_month[index] += value.minor();
        bucket.entries.insert(detail.entry_id.to_string());
        let payee = detail
            .payee_name
            .clone()
            .filter(|name| !name.trim().is_empty());
        let bucket = payees.entry(payee).or_default();
        bucket.0 += value.minor();
        bucket.1.insert(detail.entry_id.to_string());
        total += value.minor();
    }

    let mut categories: Vec<ExpenseCategory> = buckets
        .into_iter()
        .map(|(id, bucket)| {
            let sum: i64 = bucket.per_month.iter().sum();
            let active_months = bucket.per_month.iter().filter(|minor| **minor > 0).count() as u32;
            ExpenseCategory {
                id,
                name: bucket.name,
                essential: bucket.essential,
                total: Money::from_minor(sum, base),
                entries: bucket.entries.len() as u32,
                active_months,
                months,
                fixed: active_months == months && months > 1,
            }
        })
        .collect();
    categories.sort_by(|left, right| {
        right
            .total
            .minor()
            .cmp(&left.total.minor())
            .then_with(|| left.name.cmp(&right.name))
    });
    let mut essential_total = 0i64;
    let mut fixed_total = 0i64;
    for category in &categories {
        if category.essential {
            essential_total += category.total.minor();
        }
        if category.fixed {
            fixed_total += category.total.minor();
        }
    }
    let mut payees: Vec<ExpensePayee> = payees
        .into_iter()
        .map(|(name, (sum, entries))| ExpensePayee {
            name,
            total: Money::from_minor(sum, base),
            entries: entries.len() as u32,
        })
        .collect();
    payees.sort_by(|left, right| {
        right
            .total
            .minor()
            .cmp(&left.total.minor())
            .then_with(|| left.name.cmp(&right.name))
    });
    Ok(ExpensesOverview {
        months,
        total: Money::from_minor(total, base),
        essential_total: Money::from_minor(essential_total, base),
        discretionary_total: Money::from_minor(total - essential_total, base),
        fixed_total: Money::from_minor(fixed_total, base),
        variable_total: Money::from_minor(total - fixed_total, base),
        categories,
        payees,
    })
}

/// Un mese della serie delle entrate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeMonth {
    pub month: NaiveDate,
    pub total: Money,
}

/// Una fonte di entrata con la sua serie mensile: la stabilità si legge da qui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeSource {
    /// Stessa chiave dei nodi del Sankey (`cat:<uuid>` o `name:<conto>`).
    pub id: String,
    pub name: String,
    /// Dal mese più vecchio al più recente, lunghezza pari a `months`.
    pub monthly: Vec<Money>,
    pub total: Money,
    pub average: Money,
    pub active_months: u32,
    pub last_on: Option<NaiveDate>,
}

/// Fonti di entrata e loro serie mensile: tutto calcolato qui, mai in UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeOverview {
    pub months: Vec<NaiveDate>,
    /// Totale delle entrate per ciascun mese, nello stesso ordine di `months`.
    pub per_month: Vec<Money>,
    pub total: Money,
    pub average: Money,
    pub sources: Vec<IncomeSource>,
    pub best: Option<IncomeMonth>,
    pub worst: Option<IncomeMonth>,
}

/// Entrate degli ultimi `months` mesi che terminano nel mese di `until`, fonte
/// per fonte, con totali, media e mesi attivi. Le fonti sono ordinate per
/// totale decrescente; i mesi dal più vecchio al più recente.
pub fn income_overview(
    store: &Store,
    until: NaiveDate,
    months: u32,
    base: Currency,
) -> Result<IncomeOverview, EngineError> {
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
    let window: Vec<NaiveDate> = (0..months)
        .map(|index| {
            first_month
                .checked_add_months(Months::new(index))
                .ok_or_else(|| EngineError::Invalid("mese della serie".into()))
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let index_of = |date: NaiveDate| -> Option<usize> {
        let diff = (date.year() as i64 - first_month.year() as i64) * 12 + date.month() as i64
            - first_month.month() as i64;
        if diff < 0 || diff >= months as i64 {
            None
        } else {
            Some(diff as usize)
        }
    };

    struct Bucket {
        name: String,
        monthly: Vec<i64>,
        last_on: Option<NaiveDate>,
    }
    let mut buckets: BTreeMap<String, Bucket> = BTreeMap::new();
    let mut per_month = vec![0i64; months as usize];
    for detail in store.postings_detail(Some(Period::new(first_month, last_month.end)?))? {
        if detail.account_kind != AccountKind::Income || detail.amount.is_zero() {
            continue;
        }
        let Some(index) = index_of(detail.booked_on) else {
            continue;
        };
        let converted = to_base(store, detail.amount, base, detail.booked_on)?;
        let amount = converted.checked_neg()?.minor();
        let (id, name) = match detail.category_id {
            Some(category) => (format!("cat:{category}"), detail.category_name.clone()),
            None => (
                format!("name:{}", detail.account_name),
                Some(detail.account_name.clone()),
            ),
        };
        let bucket = buckets.entry(id).or_insert_with(|| Bucket {
            name: name.unwrap_or_else(|| "Entrate".into()),
            monthly: vec![0; months as usize],
            last_on: None,
        });
        bucket.monthly[index] += amount;
        bucket.last_on = Some(match bucket.last_on {
            Some(current) if current > detail.booked_on => current,
            _ => detail.booked_on,
        });
        per_month[index] += amount;
    }

    let divisor = i64::from(months);
    let mut sources: Vec<IncomeSource> = buckets
        .into_iter()
        .map(|(id, bucket)| {
            let total: i64 = bucket.monthly.iter().sum();
            IncomeSource {
                id,
                name: bucket.name,
                monthly: bucket
                    .monthly
                    .iter()
                    .map(|minor| Money::from_minor(*minor, base))
                    .collect(),
                total: Money::from_minor(total, base),
                average: Money::from_minor(total / divisor, base),
                active_months: bucket.monthly.iter().filter(|minor| **minor > 0).count() as u32,
                last_on: bucket.last_on,
            }
        })
        .collect();
    sources.sort_by(|left, right| {
        right
            .total
            .minor()
            .cmp(&left.total.minor())
            .then_with(|| left.name.cmp(&right.name))
    });
    let total_minor: i64 = per_month.iter().sum();
    let best = per_month
        .iter()
        .enumerate()
        .max_by_key(|(_, minor)| **minor)
        .filter(|(_, minor)| **minor > 0)
        .map(|(index, minor)| IncomeMonth {
            month: window[index],
            total: Money::from_minor(*minor, base),
        });
    let worst = per_month
        .iter()
        .enumerate()
        .filter(|(_, minor)| **minor > 0)
        .min_by_key(|(_, minor)| **minor)
        .map(|(index, minor)| IncomeMonth {
            month: window[index],
            total: Money::from_minor(*minor, base),
        });
    Ok(IncomeOverview {
        per_month: per_month
            .iter()
            .map(|minor| Money::from_minor(*minor, base))
            .collect(),
        months: window,
        total: Money::from_minor(total_minor, base),
        average: Money::from_minor(total_minor / divisor, base),
        sources,
        best,
        worst,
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
// Riepilogo dell'attività (ATT-1)
// ---------------------------------------------------------------------------
//
// ATT-1, decisioni E1–E8 (documentate in `DOMAIN.md` §15.1):
// - E1: un movimento è «di attività» se e solo se la sua categoria ha il tag
//   `attività` (riuso di CNT-7, nessuna migrazione, nessuna nuova tabella).
//   Confronto case-insensitive sul nome normalizzato con trim. La categoria
//   decide, non il conto; un movimento senza categoria non è mai di attività.
//   Decisione di checkout (da confermare): tag, non flag dedicato con
//   migrazione v19 — il tag riusa un meccanismo esistente, è reversibile e
//   non tocca uno schema rilasciato; l'alternativa resta registrata nel
//   verbale `docs/audit/att-01-riepilogo.md`.
// - E2: base di cassa. Ricavi/costi = movimenti registrati nel periodo;
//   le fatture emesse non incassate sono solo incassi attesi. L'incassato
//   nel periodo è già compreso nei ricavi quando il pagamento è un movimento
//   di attività: le due cifre non si sommano mai.
// - E3: periodo dal selettore globale; confronto = periodo precedente di
//   pari durata (`previous_period`); trend = 6 mesi di calendario che
//   terminano nel mese di fine periodo.
// - E4: incassi attesi dalle fatture aperte; uscite attese solo dalle voci
//   programmate di attività. Nessun debito verso fornitori in v1 (non
//   esiste anagrafica fornitori né fattura passiva): dichiarato in `missing`.
// - E5: scadenze in arrivo = finestra (as_of, as_of + 30 giorni], con 30 =
//   `AGENDA_HORIZON_DAYS` riusato, non una nuova costante. Le fatture
//   scadute stanno fra gli incassi attesi, mai qui.
// - E6: percentuali in `Decimal` come frazioni, mai arrotondate nei
//   passaggi intermedi (l'arrotondamento half-even a 2 decimali è solo
//   esposizione, in API). `margine%` assente se ricavi = 0; `delta%` assente
//   se il precedente è zero (convenzione FLU-6, denominatore |precedente|);
//   i punti percentuali sono calcolati sulle frazioni non arrotondate.
// - E7: niente fiscale. Niente IVA, niente imponibile, niente aliquote.
// - E8: sola lettura aggregata. Nessun CRUD: fatture, clienti e tag si
//   gestiscono dove già esistono.
// Decisione di checkout aggiuntiva (non nella preparazione): una voce
// programmata contribuisce alle uscite o alle entrate attese secondo il
// segno del suo importo (negativo = uscita, positivo = entrata); la
// preparazione descrive solo uscite perché il seed ha solo importi
// negativi, ma il segno è la direzione dichiarata della voce.

/// Tag che marca le categorie di attività (E1).
pub const ACTIVITY_TAG: &str = "attività";

/// Finestra delle scadenze in arrivo (E5): riuso di `AGENDA_HORIZON_DAYS`.
pub const ACTIVITY_UPCOMING_DAYS: i64 = AGENDA_HORIZON_DAYS;

/// Regola esposta a margine della pagina.
pub const ACTIVITY_RULE: &str = "Ricavi e costi sono i movimenti registrati nel periodo nelle categorie taggate `attività`; le fatture emesse non incassate non sono ricavi: sono incassi attesi. Il margine è ricavi meno costi. Il confronto è col periodo precedente di pari durata; le percentuali di variazione sono sul valore assoluto del periodo precedente e sono assenti quando il precedente è zero. Le scadenze in arrivo coprono 30 giorni dalla data di riferimento; le fatture scadute sono nella sezione Incassi attesi, non qui. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.";

pub const ACTIVITY_EMPTY: &str = "Nessuna attività classificata in questo periodo: assegna il tag `attività` alle categorie dell'attività in Categorie e tag.";
pub const ACTIVITY_NO_TAXES: &str = "Niente IVA e niente imponibile in questa pagina.";
pub const ACTIVITY_NO_SUPPLIER_DEBT: &str =
    "Nessun debito verso fornitori in v1: le uscite attese sono solo le scadenze programmate.";

fn activity_fraction(part: Money, total: Money) -> Decimal {
    if total.is_zero() {
        return Decimal::ZERO;
    }
    Decimal::from(part.minor()) / Decimal::from(total.minor())
}

fn activity_margin_pct(revenue: Money, margin: Money) -> Option<Decimal> {
    if revenue.is_zero() {
        None
    } else {
        Some(activity_fraction(margin, revenue))
    }
}

fn activity_delta_pct(current: Money, previous: Money) -> Option<Decimal> {
    if previous.is_zero() {
        None
    } else {
        let delta = current.checked_sub(previous).ok()?;
        Some(Decimal::from(delta.minor()) / Decimal::from(previous.minor().abs()))
    }
}

/// Totali di una categoria di attività con quota sulla sezione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityCategoryTotal {
    pub category_id: Option<CategoryId>,
    pub name: String,
    pub total: Money,
    pub share: Decimal,
}

/// Totali di un periodo (corrente, precedente o trend).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityPeriodTotals {
    pub revenue: Money,
    pub costs: Money,
    pub margin: Money,
    pub margin_pct: Option<Decimal>,
}

impl ActivityPeriodTotals {
    fn new(revenue: Money, costs: Money) -> Result<Self, EngineError> {
        let margin = revenue.checked_sub(costs)?;
        let margin_pct = activity_margin_pct(revenue, margin);
        Ok(Self {
            revenue,
            costs,
            margin,
            margin_pct,
        })
    }
}

/// Variazione assoluta e percentuale fra due periodi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityDelta {
    pub delta: Money,
    pub delta_pct: Option<Decimal>,
}

fn activity_totals_from_statement(
    statement: &IncomeStatement,
    activity: &HashSet<CategoryId>,
) -> Result<
    (
        ActivityPeriodTotals,
        Vec<ActivityCategoryTotal>,
        Vec<ActivityCategoryTotal>,
    ),
    EngineError,
> {
    let mut revenue = Money::zero(statement.base);
    let mut costs = Money::zero(statement.base);
    let mut revenue_by_category = Vec::new();
    let mut costs_by_category = Vec::new();
    for item in &statement.income {
        let Some(id) = item.category_id else { continue };
        if !activity.contains(&id) {
            continue;
        }
        revenue = revenue.checked_add(item.total)?;
        revenue_by_category.push(ActivityCategoryTotal {
            category_id: item.category_id,
            name: item.name.clone(),
            total: item.total,
            share: Decimal::ZERO,
        });
    }
    for item in &statement.expenses {
        let Some(id) = item.category_id else { continue };
        if !activity.contains(&id) {
            continue;
        }
        costs = costs.checked_add(item.total)?;
        costs_by_category.push(ActivityCategoryTotal {
            category_id: item.category_id,
            name: item.name.clone(),
            total: item.total,
            share: Decimal::ZERO,
        });
    }
    for item in &mut revenue_by_category {
        item.share = activity_fraction(item.total, revenue);
    }
    for item in &mut costs_by_category {
        item.share = activity_fraction(item.total, costs);
    }
    let totals = ActivityPeriodTotals::new(revenue, costs)?;
    Ok((totals, revenue_by_category, costs_by_category))
}

/// Una fattura aperta di attività.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityInvoiceLine {
    pub id: InvoiceId,
    pub number: String,
    pub customer: String,
    pub description: String,
    pub due_on: NaiveDate,
    pub amount: Money,
    pub overdue: bool,
    pub days_overdue: i64,
}

/// Incassi attesi dalle fatture aperte di attività.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityReceivables {
    pub outstanding: Money,
    pub overdue: Money,
    pub paid_in_period: Money,
    pub open_count: u32,
    pub overdue_count: u32,
    pub paid_count: u32,
    pub excluded_count: u32,
    pub lines: Vec<ActivityInvoiceLine>,
}

/// Una voce in arrivo nella finestra di 30 giorni.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityUpcomingEntry {
    pub date: NaiveDate,
    pub name: String,
    pub amount: Money,
    pub source: String,
}

/// Scadenze in arrivo: entrate e uscite attese con saldo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityUpcoming {
    pub expected_in: Money,
    pub expected_out: Money,
    pub balance: Money,
    pub entries: Vec<ActivityUpcomingEntry>,
    pub beyond_count: u32,
}

/// Un mese dell'andamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityMonth {
    pub month: NaiveDate,
    pub revenue: Money,
    pub costs: Money,
    pub margin: Money,
}

/// Riepilogo dell'attività per un periodo (ATT-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivitySummary {
    pub period: Period,
    pub previous_period: Period,
    pub as_of: NaiveDate,
    pub base: Currency,
    pub totals: ActivityPeriodTotals,
    pub previous: ActivityPeriodTotals,
    pub revenue_delta: ActivityDelta,
    pub costs_delta: ActivityDelta,
    pub margin_delta: ActivityDelta,
    pub margin_delta_pp: Option<Decimal>,
    pub revenue_by_category: Vec<ActivityCategoryTotal>,
    pub costs_by_category: Vec<ActivityCategoryTotal>,
    pub receivables: ActivityReceivables,
    pub upcoming: ActivityUpcoming,
    pub trend: Vec<ActivityMonth>,
    pub trend_totals: ActivityPeriodTotals,
    pub average_monthly_margin: Money,
    pub activity_categories: Vec<String>,
    pub rule: &'static str,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// Categorie taggate `attività` (E1): insieme degli id e nomi ordinati.
fn activity_categories(store: &Store) -> Result<(HashSet<CategoryId>, Vec<String>), EngineError> {
    let tag_names: HashMap<String, String> = store.tags()?.into_iter().collect();
    let mut activity_tag_ids: HashSet<String> = HashSet::new();
    for (id, name) in &tag_names {
        if name.trim().eq_ignore_ascii_case(ACTIVITY_TAG) {
            activity_tag_ids.insert(id.clone());
        }
    }
    let mut ids = HashSet::new();
    let mut names: Vec<String> = Vec::new();
    let categories: HashMap<CategoryId, String> = store
        .categories()?
        .into_iter()
        .map(|category| (category.id, category.name))
        .collect();
    for (category_id, tag_id) in store.category_tags()? {
        if !activity_tag_ids.contains(&tag_id) {
            continue;
        }
        let Ok(id) = CategoryId::from_str(&category_id) else {
            continue;
        };
        if ids.insert(id) {
            if let Some(name) = categories.get(&id) {
                names.push(name.clone());
            }
        }
    }
    names.sort();
    Ok((ids, names))
}

/// Occorrenze di una voce programmata nella finestra (as_of, fine].
/// Una tantum una sola volta; le ricorrenze avanzano con la cadenza.
fn activity_occurrences(
    item: &cifra_domain::ScheduledItem,
    as_of: NaiveDate,
    end: NaiveDate,
) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut date = item.next_on;
    loop {
        if date > end {
            break;
        }
        if date > as_of {
            out.push(date);
        }
        match next_occurrence(date, item.cadence) {
            Some(next) => date = next,
            None => break,
        }
    }
    out
}

/// Riepilogo dell'attività: ricavi, costi e margine di cassa del periodo
/// nelle categorie taggate `attività`, incassi attesi dalle fatture aperte,
/// scadenze in arrivo nei 30 giorni e andamento degli ultimi 6 mesi.
pub fn activity_summary(
    store: &Store,
    period: Period,
    as_of: NaiveDate,
    base: Currency,
) -> Result<ActivitySummary, EngineError> {
    let (activity, activity_names) = activity_categories(store)?;
    let statement = income_statement(store, period, base)?;
    let (totals, revenue_by_category, costs_by_category) =
        activity_totals_from_statement(&statement, &activity)?;
    let previous_period = previous_period(period)?;
    let previous_statement = income_statement(store, previous_period, base)?;
    let (previous, _, _) = activity_totals_from_statement(&previous_statement, &activity)?;
    let revenue_delta = ActivityDelta {
        delta: totals.revenue.checked_sub(previous.revenue)?,
        delta_pct: activity_delta_pct(totals.revenue, previous.revenue),
    };
    let costs_delta = ActivityDelta {
        delta: totals.costs.checked_sub(previous.costs)?,
        delta_pct: activity_delta_pct(totals.costs, previous.costs),
    };
    let margin_delta = ActivityDelta {
        delta: totals.margin.checked_sub(previous.margin)?,
        delta_pct: activity_delta_pct(totals.margin, previous.margin),
    };
    let margin_delta_pp = match (totals.margin_pct, previous.margin_pct) {
        (Some(current), Some(prev)) => Some(current - prev),
        _ => None,
    };

    // Incassi attesi: fatture aperte di attività; l'incassato nel periodo è
    // contato separatamente e non si somma mai ai ricavi (E2).
    let customers: HashMap<CustomerId, String> = store
        .customers()?
        .into_iter()
        .map(|customer| (customer.id, customer.name))
        .collect();
    let mut outstanding = Money::zero(base);
    let mut overdue = Money::zero(base);
    let mut paid_in_period = Money::zero(base);
    let mut open_count = 0;
    let mut overdue_count = 0;
    let mut paid_count = 0;
    let mut excluded_count = 0;
    let mut lines = Vec::new();
    for invoice in store.invoices()? {
        if !activity.contains(&invoice.category_id) {
            if invoice.status == InvoiceStatus::Open {
                excluded_count += 1;
            }
            continue;
        }
        let amount = to_base(store, invoice.amount, base, invoice.issued_on)?;
        match invoice.status {
            InvoiceStatus::Paid => {
                paid_count += 1;
                if let Some(paid_on) = invoice.paid_on {
                    if paid_on >= period.start && paid_on <= period.end {
                        paid_in_period = paid_in_period.checked_add(amount)?;
                    }
                }
            }
            InvoiceStatus::Open => {
                outstanding = outstanding.checked_add(amount)?;
                open_count += 1;
                let is_overdue = invoice.is_overdue(as_of);
                if is_overdue {
                    overdue = overdue.checked_add(amount)?;
                    overdue_count += 1;
                }
                lines.push(ActivityInvoiceLine {
                    id: invoice.id,
                    number: invoice.number.clone(),
                    customer: customers
                        .get(&invoice.customer_id)
                        .cloned()
                        .unwrap_or_default(),
                    description: invoice.description.clone(),
                    due_on: invoice.due_on,
                    amount,
                    overdue: is_overdue,
                    days_overdue: invoice.days_overdue(as_of),
                });
            }
        }
    }
    lines.sort_by_key(|line| line.due_on);

    // Scadenze in arrivo: fatture aperte nella finestra + occorrenze delle
    // voci programmate di attività. Gli abbonamenti rilevati dai movimenti
    // non entrano: sono un'osservazione, non una scadenza dichiarata (E5).
    let window_end = as_of
        .checked_add_days(chrono::Days::new(ACTIVITY_UPCOMING_DAYS as u64))
        .unwrap_or(as_of);
    let mut expected_in = Money::zero(base);
    let mut expected_out = Money::zero(base);
    let mut entries: Vec<ActivityUpcomingEntry> = Vec::new();
    let mut beyond_count = 0;
    for line in &lines {
        if line.due_on > as_of && line.due_on <= window_end {
            expected_in = expected_in.checked_add(line.amount)?;
            entries.push(ActivityUpcomingEntry {
                date: line.due_on,
                name: format!("Fattura {}", line.number),
                amount: line.amount,
                source: "invoice".to_string(),
            });
        } else if line.due_on > window_end {
            beyond_count += 1;
        }
    }
    for item in store.scheduled_items()? {
        if !item.active {
            continue;
        }
        let Some(category_id) = item.category_id else {
            continue;
        };
        if !activity.contains(&category_id) {
            continue;
        }
        let occurrences = activity_occurrences(&item, as_of, window_end);
        if occurrences.is_empty() {
            // Prima occorrenza dopo as_of oltre la finestra: una scadenza
            // oltre i 30 giorni, contata ma non elencata.
            let mut date = item.next_on;
            while date <= as_of {
                match next_occurrence(date, item.cadence) {
                    Some(next) => date = next,
                    None => break,
                }
            }
            if date > window_end {
                beyond_count += 1;
            }
            continue;
        }
        for date in occurrences {
            let amount = to_base(store, item.amount, base, date)?;
            if amount.is_negative() {
                expected_out = expected_out.checked_add(amount.checked_neg()?)?;
            } else {
                expected_in = expected_in.checked_add(amount)?;
            }
            entries.push(ActivityUpcomingEntry {
                date,
                name: item.name.clone(),
                amount,
                source: "schedule".to_string(),
            });
        }
    }
    entries.sort_by_key(|entry| (entry.date, entry.name.clone()));
    let balance = expected_in.checked_sub(expected_out)?;

    // Andamento: 6 mesi di calendario che terminano nel mese di fine periodo.
    let mut trend = Vec::with_capacity(6);
    let mut trend_revenue = Money::zero(base);
    let mut trend_costs = Money::zero(base);
    let mut cursor = NaiveDate::from_ymd_opt(period.end.year(), period.end.month(), 1)
        .ok_or_else(|| EngineError::Invalid("mese di fine periodo".to_string()))?;
    for _ in 1..6 {
        cursor = cursor
            .checked_sub_months(Months::new(1))
            .ok_or_else(|| EngineError::Invalid("mese iniziale del trend".to_string()))?;
    }
    for _ in 0..6 {
        let month = Period::month(cursor.year(), cursor.month())?;
        let month_statement = income_statement(store, month, base)?;
        let (month_totals, _, _) = activity_totals_from_statement(&month_statement, &activity)?;
        trend_revenue = trend_revenue.checked_add(month_totals.revenue)?;
        trend_costs = trend_costs.checked_add(month_totals.costs)?;
        trend.push(ActivityMonth {
            month: month.start,
            revenue: month_totals.revenue,
            costs: month_totals.costs,
            margin: month_totals.margin,
        });
        cursor = cursor
            .checked_add_months(Months::new(1))
            .ok_or_else(|| EngineError::Invalid("mese successivo del trend".to_string()))?;
    }
    let trend_totals = ActivityPeriodTotals::new(trend_revenue, trend_costs)?;
    let average_monthly_margin = Money::from_major(
        Decimal::from(trend_totals.margin.minor()) / Decimal::from(6) / Decimal::from(100),
        base,
        RoundingPolicy::HalfEven,
    )?;

    let mut missing: Vec<String> = Vec::new();
    if activity_names.is_empty() {
        missing.push("Nessuna categoria taggata `attività`: il riepilogo è vuoto.".to_string());
    } else {
        missing.push(format!(
            "Categorie taggate `attività`: {}.",
            activity_names.join(", ")
        ));
    }
    if excluded_count > 0 {
        missing.push(format!(
            "Fatture escluse perché in categoria non di attività: {excluded_count}."
        ));
    }
    missing.push(ACTIVITY_NO_SUPPLIER_DEBT.to_string());
    missing.push("Abbonamenti rilevati dai movimenti esclusi dalle uscite attese: sono stime, non scadenze dichiarate.".to_string());
    if beyond_count > 0 {
        missing.push(format!(
            "Altre {beyond_count} scadenze di attività oltre i 30 giorni (solo conteggio)."
        ));
    }
    missing.push(ACTIVITY_NO_TAXES.to_string());

    let empty = activity_names.is_empty()
        || (totals.revenue.is_zero()
            && totals.costs.is_zero()
            && open_count == 0
            && entries.is_empty());
    Ok(ActivitySummary {
        period,
        previous_period,
        as_of,
        base,
        totals,
        previous,
        revenue_delta,
        costs_delta,
        margin_delta,
        margin_delta_pp,
        revenue_by_category,
        costs_by_category,
        receivables: ActivityReceivables {
            outstanding,
            overdue,
            paid_in_period,
            open_count,
            overdue_count,
            paid_count,
            excluded_count,
            lines,
        },
        upcoming: ActivityUpcoming {
            expected_in,
            expected_out,
            balance,
            entries,
            beyond_count,
        },
        trend,
        trend_totals,
        average_monthly_margin,
        activity_categories: activity_names,
        rule: ACTIVITY_RULE,
        missing,
        empty,
    })
}

// ---------------------------------------------------------------------------
// Documenti (ATT-2)
// ---------------------------------------------------------------------------
//
// ATT-2, decisioni E1–E8 (documentate in `DOMAIN.md` §15.2):
// - E1: il registro mostra tutti i documenti emessi fino ad `as_of`;
//   personali e di attività. Il tag `attività` (riuso CNT-7, nessuna
//   migrazione) annota ogni riga e i totali sono dati in doppia lettura
//   (complessivi e di attività), non filtra il registro.
// - E2: stati persistiti `Open`/`Paid` (dominio attuale); derivati `Overdue`
//   (aperta e `due_on < as_of`). `Annullata` e `Parzialmente pagata` NON sono
//   in v1: richiedono la migrazione v19 (tabella `invoice_payment`, stato
//   `cancelled` con ricreazione della tabella `invoice`) e l'OK scritto di
//   Riccardo. I golden C/D della preparazione restano documentazione del
//   modello proposto, non test del motore.
// - E3: preventivi fuori v1 (nuovo tipo `Quote`, tabella `quote`, v19):
//   serve l'OK scritto di Riccardo. La scheda Preventivi resta vuota con
//   `missing` dichiarato.
// - E4: pagamenti parziali fuori v1 (stessa decisione di E2).
// - E5: fatture ricevute/passive fuori v1 (blocco nominato): non esiste
//   anagrafica fornitori né fattura passiva; la scheda Ricevuti resta vuota
//   con `missing` dichiarato. Decisione di perimetro solo di Riccardo (ATT-3).
// - E6: decisione di checkout (da confermare): la pagina Billing esistente
//   si sposta in Attività come leaf `documents` (opzione A della
//   preparazione: un solo registro, nessun duplicato).
// - E7: niente fiscale. Niente IVA, niente imponibile, niente dati SdI.
// - E8: documenti, non controparti né saldi (ATT-3/ATT-4).
//
// Correzione al checkout della preparazione §2.2 punto 4 e §3.5 E2: la
// finestra «in scadenza 30 giorni» è CHIUSA alla data di riferimento,
// `due_on ∈ [as_of, as_of + 30 giorni]`. La preparazione la definiva aperta
// (`(as_of, as_of + 30]`), ma così una fattura con scadenza esattamente ad
// `as_of` non sarebbe né scaduta né in scadenza né oltre, e l'identità
// `residuo = scaduto + in_scadenza_30 + oltre_30` (punto 7) fallirebbe. Una
// fattura che scade oggi scade entro i prossimi 30 giorni: la partizione
// copre tutto il residuo. ATT-1 usa invece la finestra aperta per le
// scadenze in arrivo (lì non c'è identità di copertura).

/// Finestra «in scadenza»: 30 giorni, riuso di `ACTIVITY_UPCOMING_DAYS`
/// (`AGENDA_HORIZON_DAYS`), non una nuova costante con lo stesso valore.
pub const DOCUMENTS_DUE_DAYS: i64 = ACTIVITY_UPCOMING_DAYS;

/// Regola della pagina, esposta in chiaro nell'interfaccia.
pub const DOCUMENTS_RULE: &str = "Il registro mostra tutti i documenti emessi fino alla data di riferimento, personali e di attività: il tag `attività` li distingue ma non li nasconde. Il residuo di una fattura è l'importo meno i versamenti registrati; una fattura è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questo registro. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.";
/// Riga di `missing`: nessuna fattura ricevuta in v1 (E5).
pub const DOCUMENTS_NO_RECEIVED: &str =
    "Nessuna fattura ricevuta registrata: in questa versione il prodotto registra solo documenti emessi.";
/// Riga di `missing`: nessun preventivo in v1 (E3).
pub const DOCUMENTS_NO_QUOTES: &str = "Nessun preventivo registrato in questa versione.";
/// Riga di `missing`: niente fiscale (E7).
pub const DOCUMENTS_NO_TAXES: &str = "Niente IVA e niente imponibile in questa pagina.";

/// Regola della pagina Clienti e fornitori, esposta in chiaro nell'interfaccia.
pub const COUNTERPARTIES_RULE: &str = "Il registro mostra tutte le controparti registrate, con e senza documenti, alla data di riferimento: una controparte senza documenti ha tutti i totali a zero. Il residuo di una controparte è la somma dei residui delle sue fatture aperte; una fattura è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questo registro. Da incassare (clienti) e da pagare (fornitori) sono due totali separati e non si compensano. Lo storico di una controparte elenca i suoi documenti e i pagamenti collegati, non i movimenti generici. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.";
/// Riga di `missing`: nessun fornitore in v1 (E2).
pub const COUNTERPARTIES_NO_SUPPLIERS: &str =
    "Nessun fornitore registrato: in questa versione il prodotto registra solo clienti.";
/// Riga di `missing`: niente campi fiscali o di contatto in v1 (E7).
pub const COUNTERPARTIES_NO_CONTACTS: &str =
    "Anagrafica nome-solo in questa versione: niente partita IVA né contatti.";

/// Lato del registro: in v1 esistono solo clienti (`Supplier` è il lato
/// futuro di E2/E3, qui solo come tipo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterpartyKind {
    Customer,
    Supplier,
}

/// Una riga del registro controparti: totali della controparte e storico dei
/// suoi documenti. Importi in valuta base; `share_outstanding` è la quota
/// del residuo totale del lato, half-even a 2 decimali, assente se il totale
/// è zero (mai 0 % fittizio).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterpartyRow {
    pub id: CustomerId,
    pub kind: CounterpartyKind,
    pub name: String,
    pub count: u32,
    pub count_paid: u32,
    pub count_open: u32,
    pub count_overdue: u32,
    pub issued: Money,
    pub paid: Money,
    pub outstanding: Money,
    pub overdue: Money,
    pub due_30: Money,
    pub beyond_30: Money,
    pub share_outstanding: Option<Decimal>,
    pub last_issued: Option<NaiveDate>,
    pub max_days_overdue: i64,
    pub activity: bool,
    /// Storico: i documenti della controparte, stessi valori di
    /// `DocumentLine` (incluso `entry_id` del pagamento quando esiste).
    pub history: Vec<DocumentLine>,
}

/// Riepilogo clienti e fornitori: i totali del lato clienti riusano
/// `DocumentTotals` (stesse partizioni di ATT-2), così i raccordi con
/// `documents_overview` sono identità fra tipi identici.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterpartiesOverview {
    pub as_of: NaiveDate,
    pub base: Currency,
    /// Totali del lato clienti (tutti i clienti, personali e di attività).
    pub totals: DocumentTotals,
    /// Subtotali di attività del lato clienti.
    pub activity_totals: DocumentTotals,
    /// Totali del lato fornitori: tutti zero in v1 (nessun fornitore).
    pub suppliers: DocumentTotals,
    /// Una riga per cliente in anagrafica, ordinate per nome.
    pub rows: Vec<CounterpartyRow>,
    /// Flussi del mese di calendario di `as_of` (lato clienti).
    pub month: DocumentMonthTotals,
    pub rule: &'static str,
    pub missing: Vec<String>,
    /// `true` solo se l'anagrafica è vuota (nessun cliente).
    pub empty: bool,
    pub count_customers: u32,
    pub count_with_documents: u32,
    pub count_with_open: u32,
    pub count_overdue: u32,
}

/// Stato di un documento alla data di riferimento (`Overdue` è derivato,
/// non persistito: una fattura pagata non è mai scaduta).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentStatus {
    Open,
    Overdue,
    Paid,
}

/// Una riga del registro: importi in valuta base, residuo già calcolato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLine {
    pub id: InvoiceId,
    pub number: String,
    pub customer: String,
    pub description: String,
    pub issued_on: NaiveDate,
    pub due_on: NaiveDate,
    pub amount: Money,
    pub paid_on: Option<NaiveDate>,
    pub status: DocumentStatus,
    pub overdue: bool,
    pub days_overdue: i64,
    /// Incassato (v1: intero importo se pagata, altrimenti 0).
    pub paid_amount: Money,
    /// Residuo = importo − incassato (mai negativo in v1).
    pub residual: Money,
    pub category_id: CategoryId,
    pub activity: bool,
    pub entry_id: Option<cifra_domain::EntryId>,
}

/// Totali dello snapshot; le tre partizioni del residuo sono disgiunte e
/// coprono tutto il residuo: `outstanding = overdue + due_30 + beyond_30`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentTotals {
    /// Emesso lordo; in v1 coincide col netto (nessuna annullata).
    pub issued: Money,
    pub paid: Money,
    pub outstanding: Money,
    pub overdue: Money,
    pub due_30: Money,
    pub beyond_30: Money,
    pub count_total: u32,
    pub count_open: u32,
    pub count_overdue: u32,
    pub count_paid: u32,
    pub count_due_30: u32,
    pub count_beyond_30: u32,
}

impl DocumentTotals {
    fn zero(base: Currency) -> Self {
        Self {
            issued: Money::zero(base),
            paid: Money::zero(base),
            outstanding: Money::zero(base),
            overdue: Money::zero(base),
            due_30: Money::zero(base),
            beyond_30: Money::zero(base),
            count_total: 0,
            count_open: 0,
            count_overdue: 0,
            count_paid: 0,
            count_due_30: 0,
            count_beyond_30: 0,
        }
    }
}

/// Flussi del mese di calendario di `as_of`: emesse nel mese e incassate
/// nel mese (somma sui pagamenti, non sulle fatture pagate nel mese).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentMonthTotals {
    pub month: NaiveDate,
    pub issued: Money,
    pub issued_count: u32,
    pub collected: Money,
    pub collected_count: u32,
}

/// Registro dei documenti emessi allo snapshot, con subtotali di attività.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentOverview {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub totals: DocumentTotals,
    pub activity_totals: DocumentTotals,
    pub lines: Vec<DocumentLine>,
    pub month: DocumentMonthTotals,
    pub rule: &'static str,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// Registro dei documenti: totali dello snapshot, righe con stato derivato
/// e flussi del mese di calendario di `as_of`.
///
/// Una fattura emessa dopo `as_of` non esiste allo snapshot. Nel dominio
/// attuale l'incassato è l'intero importo se `status = Paid`, altrimenti 0
/// (`pay_invoice` chiude solo per intero); il residuo è `importo − incassato`.
pub fn documents_overview(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<DocumentOverview, EngineError> {
    let (activity, activity_names) = activity_categories(store)?;
    let customers: HashMap<CustomerId, String> = store
        .customers()?
        .into_iter()
        .map(|customer| (customer.id, customer.name))
        .collect();
    let window_end = as_of
        .checked_add_days(chrono::Days::new(DOCUMENTS_DUE_DAYS as u64))
        .unwrap_or(as_of);
    let month_start = NaiveDate::from_ymd_opt(as_of.year(), as_of.month(), 1)
        .ok_or_else(|| EngineError::Invalid("primo giorno del mese di riferimento".to_string()))?;
    let month = Period::month(as_of.year(), as_of.month())?;

    let mut totals = DocumentTotals::zero(base);
    let mut activity_totals = DocumentTotals::zero(base);
    let mut lines = Vec::new();
    let mut month_issued = Money::zero(base);
    let mut month_issued_count = 0;
    let mut month_collected = Money::zero(base);
    let mut month_collected_count = 0;
    for invoice in store.invoices()? {
        if invoice.issued_on > as_of {
            continue;
        }
        let amount = to_base(store, invoice.amount, base, invoice.issued_on)?;
        let is_activity = activity.contains(&invoice.category_id);
        let (_, is_overdue) = derive_document_status(&invoice, as_of);
        let add = |totals: &mut DocumentTotals| -> Result<(), EngineError> {
            totals.issued = totals.issued.checked_add(amount)?;
            totals.count_total += 1;
            match invoice.status {
                InvoiceStatus::Paid => {
                    totals.paid = totals.paid.checked_add(amount)?;
                    totals.count_paid += 1;
                }
                InvoiceStatus::Open => {
                    totals.outstanding = totals.outstanding.checked_add(amount)?;
                    totals.count_open += 1;
                    if is_overdue {
                        totals.overdue = totals.overdue.checked_add(amount)?;
                        totals.count_overdue += 1;
                    } else if invoice.due_on <= window_end {
                        totals.due_30 = totals.due_30.checked_add(amount)?;
                        totals.count_due_30 += 1;
                    } else {
                        totals.beyond_30 = totals.beyond_30.checked_add(amount)?;
                        totals.count_beyond_30 += 1;
                    }
                }
            }
            Ok(())
        };
        add(&mut totals)?;
        if is_activity {
            add(&mut activity_totals)?;
        }
        if invoice.issued_on >= month.start && invoice.issued_on <= month.end {
            month_issued = month_issued.checked_add(amount)?;
            month_issued_count += 1;
        }
        if let (InvoiceStatus::Paid, Some(paid_on)) = (invoice.status, invoice.paid_on) {
            if paid_on >= month.start && paid_on <= month.end {
                month_collected = month_collected.checked_add(amount)?;
                month_collected_count += 1;
            }
        }
        lines.push(document_line(
            &invoice,
            customers
                .get(&invoice.customer_id)
                .cloned()
                .unwrap_or_default(),
            amount,
            is_activity,
            as_of,
        ));
    }
    // Aperte per scadenza, poi pagate per data di pagamento (stesso ordine
    // di `store.invoices()` + `billing()`).
    lines.sort_by_key(|line| (line.paid_on.is_some(), line.due_on));

    let mut missing: Vec<String> = Vec::new();
    if activity_names.is_empty() {
        missing.push(
            "Nessuna categoria taggata `attività`: i subtotali di attività sono vuoti.".to_string(),
        );
    } else {
        missing.push(format!(
            "Categorie taggate `attività`: {}.",
            activity_names.join(", ")
        ));
    }
    missing.push(DOCUMENTS_NO_RECEIVED.to_string());
    missing.push(DOCUMENTS_NO_QUOTES.to_string());
    missing.push(DOCUMENTS_NO_TAXES.to_string());
    if lines.is_empty() {
        missing.push(format!(
            "Nessun documento emesso fino al {}.",
            as_of.format("%d/%m/%Y")
        ));
    }

    let empty = lines.is_empty();
    Ok(DocumentOverview {
        as_of,
        base,
        totals,
        activity_totals,
        lines,
        month: DocumentMonthTotals {
            month: month_start,
            issued: month_issued,
            issued_count: month_issued_count,
            collected: month_collected,
            collected_count: month_collected_count,
        },
        rule: DOCUMENTS_RULE,
        missing,
        empty,
    })
}

/// Stato derivato e flag di scadenza di una fattura a una data: una fattura
/// pagata non è mai scaduta; una fattura aperta è scaduta se `due_on < as_of`
/// (stessa regola di `Invoice::is_overdue`, con `due_on = as_of` non scaduta).
fn derive_document_status(invoice: &Invoice, as_of: NaiveDate) -> (DocumentStatus, bool) {
    let overdue = invoice.is_overdue(as_of);
    let status = match invoice.status {
        InvoiceStatus::Paid => DocumentStatus::Paid,
        InvoiceStatus::Open if overdue => DocumentStatus::Overdue,
        InvoiceStatus::Open => DocumentStatus::Open,
    };
    (status, overdue)
}

/// Una riga del registro documenti da una fattura già convertita in valuta
/// base. Nel dominio attuale l'incassato è l'intero importo se pagata,
/// altrimenti 0 (`pay_invoice` chiude solo per intero); il residuo è
/// `importo − incassato` (mai negativo in v1).
fn document_line(
    invoice: &Invoice,
    customer: String,
    amount: Money,
    activity: bool,
    as_of: NaiveDate,
) -> DocumentLine {
    let (status, overdue) = derive_document_status(invoice, as_of);
    let base = amount.currency();
    DocumentLine {
        id: invoice.id,
        number: invoice.number.clone(),
        customer,
        description: invoice.description.clone(),
        issued_on: invoice.issued_on,
        due_on: invoice.due_on,
        amount,
        paid_on: invoice.paid_on,
        status,
        overdue,
        days_overdue: invoice.days_overdue(as_of),
        paid_amount: if invoice.status == InvoiceStatus::Paid {
            amount
        } else {
            Money::zero(base)
        },
        residual: if invoice.status == InvoiceStatus::Paid {
            Money::zero(base)
        } else {
            amount
        },
        category_id: invoice.category_id,
        activity,
        entry_id: invoice.entry_id,
    }
}

// ---------------------------------------------------------------------------
// Clienti e fornitori (ATT-3)
// ---------------------------------------------------------------------------

/// Registro delle controparti allo snapshot, con subtotali di attività.
///
/// Una riga per cliente in anagrafica (ordinati per nome, come
/// `store.customers()`), con e senza documenti: una controparte senza
/// documenti ha tutti i totali a zero e non cambia nessun totale. I totali
/// del lato clienti sono gli stessi di `documents_overview` allo stesso
/// `as_of` (stesse partizioni, stesse regole): la somma delle righe è il
/// totale, e il residuo totale è l'outstanding di ATT-2. In v1 esistono solo
/// clienti: il lato fornitori è tutto zero e dichiarato in `missing` (E2/E3).
pub fn counterparties_overview(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<CounterpartiesOverview, EngineError> {
    let (activity, activity_names) = activity_categories(store)?;
    let customers = store.customers()?;
    let window_end = as_of
        .checked_add_days(chrono::Days::new(DOCUMENTS_DUE_DAYS as u64))
        .unwrap_or(as_of);
    let month_start = NaiveDate::from_ymd_opt(as_of.year(), as_of.month(), 1)
        .ok_or_else(|| EngineError::Invalid("primo giorno del mese di riferimento".to_string()))?;
    let month = Period::month(as_of.year(), as_of.month())?;

    let mut totals = DocumentTotals::zero(base);
    let mut activity_totals = DocumentTotals::zero(base);
    let mut month_issued = Money::zero(base);
    let mut month_issued_count = 0;
    let mut month_collected = Money::zero(base);
    let mut month_collected_count = 0;
    // Accumulo per cliente, nell'ordine dell'anagrafica (per nome).
    let mut rows: Vec<CounterpartyRow> = customers
        .iter()
        .map(|customer| CounterpartyRow {
            id: customer.id,
            kind: CounterpartyKind::Customer,
            name: customer.name.clone(),
            count: 0,
            count_paid: 0,
            count_open: 0,
            count_overdue: 0,
            issued: Money::zero(base),
            paid: Money::zero(base),
            outstanding: Money::zero(base),
            overdue: Money::zero(base),
            due_30: Money::zero(base),
            beyond_30: Money::zero(base),
            share_outstanding: None,
            last_issued: None,
            max_days_overdue: 0,
            activity: false,
            history: Vec::new(),
        })
        .collect();
    let mut by_id: HashMap<CustomerId, usize> = HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        by_id.insert(row.id, index);
    }
    for invoice in store.invoices()? {
        if invoice.issued_on > as_of {
            continue;
        }
        let amount = to_base(store, invoice.amount, base, invoice.issued_on)?;
        let is_activity = activity.contains(&invoice.category_id);
        let (_, is_overdue) = derive_document_status(&invoice, as_of);
        let add = |totals: &mut DocumentTotals| -> Result<(), EngineError> {
            totals.issued = totals.issued.checked_add(amount)?;
            totals.count_total += 1;
            match invoice.status {
                InvoiceStatus::Paid => {
                    totals.paid = totals.paid.checked_add(amount)?;
                    totals.count_paid += 1;
                }
                InvoiceStatus::Open => {
                    totals.outstanding = totals.outstanding.checked_add(amount)?;
                    totals.count_open += 1;
                    if is_overdue {
                        totals.overdue = totals.overdue.checked_add(amount)?;
                        totals.count_overdue += 1;
                    } else if invoice.due_on <= window_end {
                        totals.due_30 = totals.due_30.checked_add(amount)?;
                        totals.count_due_30 += 1;
                    } else {
                        totals.beyond_30 = totals.beyond_30.checked_add(amount)?;
                        totals.count_beyond_30 += 1;
                    }
                }
            }
            Ok(())
        };
        add(&mut totals)?;
        if is_activity {
            add(&mut activity_totals)?;
        }
        if invoice.issued_on >= month.start && invoice.issued_on <= month.end {
            month_issued = month_issued.checked_add(amount)?;
            month_issued_count += 1;
        }
        if let (InvoiceStatus::Paid, Some(paid_on)) = (invoice.status, invoice.paid_on) {
            if paid_on >= month.start && paid_on <= month.end {
                month_collected = month_collected.checked_add(amount)?;
                month_collected_count += 1;
            }
        }
        let Some(&index) = by_id.get(&invoice.customer_id) else {
            // Anagrafica e fatture non possono disallinearsi (`customer_id`
            // è chiave esterna): se succede, il registro lo segnala invece
            // di perdere un documento.
            return Err(EngineError::Invalid(format!(
                "fattura {} senza cliente in anagrafica",
                invoice.number
            )));
        };
        let row = &mut rows[index];
        let customer_name = row.name.clone();
        let line = document_line(&invoice, customer_name, amount, is_activity, as_of);
        row.count += 1;
        row.issued = row.issued.checked_add(amount)?;
        if is_activity {
            row.activity = true;
        }
        match invoice.status {
            InvoiceStatus::Paid => {
                row.paid = row.paid.checked_add(amount)?;
                row.count_paid += 1;
            }
            InvoiceStatus::Open => {
                row.outstanding = row.outstanding.checked_add(amount)?;
                row.count_open += 1;
                if is_overdue {
                    row.overdue = row.overdue.checked_add(amount)?;
                    row.count_overdue += 1;
                    row.max_days_overdue = row.max_days_overdue.max(line.days_overdue);
                } else if invoice.due_on <= window_end {
                    row.due_30 = row.due_30.checked_add(amount)?;
                } else {
                    row.beyond_30 = row.beyond_30.checked_add(amount)?;
                }
            }
        }
        row.last_issued = Some(match row.last_issued {
            Some(previous) => previous.max(invoice.issued_on),
            None => invoice.issued_on,
        });
        row.history.push(line);
    }
    // Stesso ordine dello storico di `documents_overview`: aperte per
    // scadenza, poi pagate per data di pagamento.
    for row in rows.iter_mut() {
        row.history
            .sort_by_key(|line| (line.paid_on.is_some(), line.due_on));
    }
    // Quote del residuo, half-even a 2 decimali, solo sul valore esposto;
    // assenti se il residuo totale è zero (mai 0 % fittizio).
    if totals.outstanding.minor() != 0 {
        let denominator = Decimal::from(totals.outstanding.minor());
        for row in rows.iter_mut() {
            let share = Decimal::from(row.outstanding.minor()) * Decimal::from(100) / denominator;
            row.share_outstanding = Some(
                share
                    .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointNearestEven),
            );
        }
    }
    let count_customers = u32::try_from(rows.len()).unwrap_or(u32::MAX);
    let count_with_documents = rows.iter().filter(|row| row.count > 0).count();
    let count_with_open = rows.iter().filter(|row| row.count_open > 0).count();
    let count_overdue = rows.iter().filter(|row| row.count_overdue > 0).count();

    let mut missing: Vec<String> = Vec::new();
    if activity_names.is_empty() {
        missing.push(
            "Nessuna categoria taggata `attività`: i subtotali di attività sono vuoti.".to_string(),
        );
    } else {
        missing.push(format!(
            "Categorie taggate `attività`: {}.",
            activity_names.join(", ")
        ));
    }
    missing.push(COUNTERPARTIES_NO_SUPPLIERS.to_string());
    missing.push(DOCUMENTS_NO_RECEIVED.to_string());
    missing.push(DOCUMENTS_NO_TAXES.to_string());
    missing.push(COUNTERPARTIES_NO_CONTACTS.to_string());
    if rows.is_empty() {
        missing.push(format!(
            "Nessuna controparte in anagrafica fino al {}.",
            as_of.format("%d/%m/%Y")
        ));
    }

    let empty = rows.is_empty();
    Ok(CounterpartiesOverview {
        as_of,
        base,
        totals,
        activity_totals,
        suppliers: DocumentTotals::zero(base),
        rows,
        month: DocumentMonthTotals {
            month: month_start,
            issued: month_issued,
            issued_count: month_issued_count,
            collected: month_collected,
            collected_count: month_collected_count,
        },
        rule: COUNTERPARTIES_RULE,
        missing,
        empty,
        count_customers,
        count_with_documents: u32::try_from(count_with_documents).unwrap_or(u32::MAX),
        count_with_open: u32::try_from(count_with_open).unwrap_or(u32::MAX),
        count_overdue: u32::try_from(count_overdue).unwrap_or(u32::MAX),
    })
}

// ---------------------------------------------------------------------------
// Incassi e pagamenti (ATT-4)
// ---------------------------------------------------------------------------

/// Regola della pagina, esposta in chiaro nell'interfaccia.
pub const OPEN_ITEMS_RULE: &str = "La graduatoria elenca le partite aperte alla data di riferimento, dalla più grande alla più piccola: una partita è aperta finché non è incassata o pagata per intero; il residuo è l'importo meno i versamenti registrati. Una partita è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questa pagina. Lo scadenzario raggruppa le stesse partite per data di scadenza: la sua somma è il residuo del lato. Da incassare e da pagare sono due totali separati e non si compensano. Una partita chiusa mostra il movimento che l'ha chiusa; una partita aperta non ha ancora movimenti collegati. Le voci programmate non sono partite aperte: sono in Attività e in Agenda. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.";
/// Riga di `missing`: nessuna partita aperta non documentale in v1 (E3).
pub const OPEN_ITEMS_NO_NON_DOCUMENTARY: &str =
    "Nessuna partita aperta non documentale in questa versione: solo le fatture emesse sono partite aperte.";
/// Riga di `missing`: pagamenti parziali e annullate fuori v1 (E4 di ATT-2).
pub const OPEN_ITEMS_NO_PARTIAL: &str =
    "I pagamenti parziali e le fatture annullate non sono registrati in questa versione: i residui sono interi o zero.";
/// Riga di `missing`: voci programmate escluse dallo scadenzario (E5).
pub const OPEN_ITEMS_NO_SCHEDULED: &str =
    "Le voci programmate non sono partite aperte: sono in Attività e in Agenda.";
/// Riga di `missing`: collegamento controparte↔beneficiario per nome (E7).
pub const OPEN_ITEMS_PAYEE_BY_NAME: &str =
    "Il beneficiario della scrittura di incasso è creato dal nome del cliente: due omonimi condividono lo stesso beneficiario nei movimenti.";

/// Una partita aperta (in v1 solo fatture emesse) o chiusa nel mese.
/// Una riga per partita, non per controparte: uno stesso cliente con due
/// fatture aperte compare due volte (ATT-3 raggruppa per controparte, qui no).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenItemRow {
    pub id: InvoiceId,
    pub number: String,
    pub counterparty: String,
    pub counterparty_id: CustomerId,
    pub description: String,
    pub issued_on: NaiveDate,
    pub due_on: NaiveDate,
    pub amount: Money,
    /// Incassato (v1: intero importo se pagata, altrimenti 0).
    pub paid_amount: Money,
    /// Residuo = importo − incassato (mai negativo in v1).
    pub residual: Money,
    pub status: DocumentStatus,
    /// Vero se la partita è scaduta (aperta e `due_on < as_of`).
    pub overdue: bool,
    pub days_overdue: i64,
    /// Giorni alla scadenza (`due_on − as_of`): negativo se scaduta, 0 se
    /// scade oggi.
    pub days_to_due: i64,
    /// Quota del residuo totale del lato, half-even a 2 decimali; assente
    /// se il residuo totale è zero (mai 0 % fittizio) e per le chiuse
    /// (residuo zero).
    pub share_outstanding: Option<Decimal>,
    pub category_id: CategoryId,
    pub activity: bool,
    /// Scrittura che ha chiuso la partita (`None` per le aperte).
    pub entry_id: Option<cifra_domain::EntryId>,
    pub paid_on: Option<NaiveDate>,
    /// Conto di incasso/pagamento: prima riga della scrittura collegata
    /// (il conto patrimoniale del transfer di `pay_invoice_inner`);
    /// `None` per le aperte e se la scrittura non esiste più.
    pub account_id: Option<AccountId>,
}

/// Un giorno dello scadenzario: le partite aperte che scadono quel giorno.
/// Incassi attesi e pagamenti attesi restano due colonne separate: nessun
/// saldo netto per data (E10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleDay {
    pub date: NaiveDate,
    pub receivable: Money,
    pub payable: Money,
    pub count_receivable: u32,
    pub count_payable: u32,
    /// Vero se la data è precedente ad `as_of` (scadute).
    pub overdue: bool,
    /// Le partite di quel giorno, per residuo decrescente.
    pub items: Vec<OpenItemRow>,
}

/// Registro delle partite aperte: graduatoria globale, scadenzario e
/// partite chiuse nel mese. I totali del lato «da incassare» riusano
/// `DocumentTotals` (stesse partizioni di ATT-2/ATT-3): i raccordi con
/// `documents_overview` e `counterparties_overview` sono identità fra tipi
/// identici.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenItemsOverview {
    pub as_of: NaiveDate,
    pub base: Currency,
    /// Totali del lato «da incassare».
    pub receivable: DocumentTotals,
    /// Subtotali di attività del lato «da incassare».
    pub activity_receivable: DocumentTotals,
    /// Totali del lato «da pagare»: tutti zero in v1 (nessun fornitore, E2).
    pub payable: DocumentTotals,
    /// Graduatoria debitori: una riga per partita aperta, per residuo
    /// decrescente (a pari residuo: scadenza più vicina, poi numero).
    pub ranking: Vec<OpenItemRow>,
    /// Graduatoria creditori: vuota in v1 (E2).
    pub payable_ranking: Vec<OpenItemRow>,
    /// Scadenzario: una riga per data di scadenza delle partite aperte.
    pub schedule: Vec<ScheduleDay>,
    /// Partite chiuse con `paid_on` nel mese di calendario di `as_of`.
    pub closed_month: Vec<OpenItemRow>,
    /// Flussi del mese di calendario di `as_of` (lato clienti).
    pub month: DocumentMonthTotals,
    /// Controparti distinte con partite aperte.
    pub count_debtors: u32,
    /// Residuo medio per partita aperta (residuo / partite aperte,
    /// arrotondato half-even al centesimo); assente senza partite aperte.
    pub average_outstanding: Option<Money>,
    pub rule: &'static str,
    pub missing: Vec<String>,
    /// `true` solo se non c'è nessuna partita aperta né alcuna chiusa nel mese.
    pub empty: bool,
}

/// Media in centesimi interi, arrotondata half-even (i totali sono >= 0):
/// `5 / 2 = 2` (2,5 → 2, pari), `7 / 2 = 4` (3,5 → 4, pari).
fn average_minor(total_minor: i64, count: u32) -> i64 {
    let count = i64::from(count);
    let (quotient, remainder) = (total_minor / count, total_minor % count);
    let twice = remainder * 2;
    if twice > count || (twice == count && quotient % 2 != 0) {
        quotient + 1
    } else {
        quotient
    }
}

/// Registro delle partite aperte allo snapshot, con graduatoria globale e
/// scadenzario.
///
/// Una fattura emessa dopo `as_of` non esiste allo snapshot. Nel dominio
/// attuale l'incassato è l'intero importo se `status = Paid`, altrimenti 0
/// (`pay_invoice` chiude solo per intero); il residuo è `importo − incassato`.
/// In v1 esistono solo partite documentali emesse: il lato «da pagare» è
/// tutto zero e dichiarato in `missing` (E2), le partite non documentali
/// non esistono (E3). Da incassare e da pagare non si compensano mai (E10).
pub fn open_items_overview(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<OpenItemsOverview, EngineError> {
    let (activity, activity_names) = activity_categories(store)?;
    let customers: HashMap<CustomerId, String> = store
        .customers()?
        .into_iter()
        .map(|customer| (customer.id, customer.name))
        .collect();
    let window_end = as_of
        .checked_add_days(chrono::Days::new(DOCUMENTS_DUE_DAYS as u64))
        .unwrap_or(as_of);
    let month_start = NaiveDate::from_ymd_opt(as_of.year(), as_of.month(), 1)
        .ok_or_else(|| EngineError::Invalid("primo giorno del mese di riferimento".to_string()))?;
    let month = Period::month(as_of.year(), as_of.month())?;

    let mut receivable = DocumentTotals::zero(base);
    let mut activity_receivable = DocumentTotals::zero(base);
    let mut month_issued = Money::zero(base);
    let mut month_issued_count = 0;
    let mut month_collected = Money::zero(base);
    let mut month_collected_count = 0;
    let mut ranking: Vec<OpenItemRow> = Vec::new();
    let mut closed_month: Vec<OpenItemRow> = Vec::new();
    for invoice in store.invoices()? {
        if invoice.issued_on > as_of {
            continue;
        }
        let amount = to_base(store, invoice.amount, base, invoice.issued_on)?;
        let is_activity = activity.contains(&invoice.category_id);
        let (_, is_overdue) = derive_document_status(&invoice, as_of);
        let add = |totals: &mut DocumentTotals| -> Result<(), EngineError> {
            totals.issued = totals.issued.checked_add(amount)?;
            totals.count_total += 1;
            match invoice.status {
                InvoiceStatus::Paid => {
                    totals.paid = totals.paid.checked_add(amount)?;
                    totals.count_paid += 1;
                }
                InvoiceStatus::Open => {
                    totals.outstanding = totals.outstanding.checked_add(amount)?;
                    totals.count_open += 1;
                    if is_overdue {
                        totals.overdue = totals.overdue.checked_add(amount)?;
                        totals.count_overdue += 1;
                    } else if invoice.due_on <= window_end {
                        totals.due_30 = totals.due_30.checked_add(amount)?;
                        totals.count_due_30 += 1;
                    } else {
                        totals.beyond_30 = totals.beyond_30.checked_add(amount)?;
                        totals.count_beyond_30 += 1;
                    }
                }
            }
            Ok(())
        };
        add(&mut receivable)?;
        if is_activity {
            add(&mut activity_receivable)?;
        }
        if invoice.issued_on >= month.start && invoice.issued_on <= month.end {
            month_issued = month_issued.checked_add(amount)?;
            month_issued_count += 1;
        }
        if let (InvoiceStatus::Paid, Some(paid_on)) = (invoice.status, invoice.paid_on) {
            if paid_on >= month.start && paid_on <= month.end {
                month_collected = month_collected.checked_add(amount)?;
                month_collected_count += 1;
            }
        }
        // Conto di incasso: prima riga della scrittura collegata (il conto
        // patrimoniale del transfer di `pay_invoice_inner`); assente per le
        // aperte e se la scrittura è stata cancellata.
        let account_id = match invoice.entry_id {
            Some(entry_id) => match store.entry(entry_id)? {
                Some(entry) => entry.postings.first().map(|posting| posting.account_id),
                None => None,
            },
            None => None,
        };
        let row = open_item_row(
            &invoice,
            customers
                .get(&invoice.customer_id)
                .cloned()
                .unwrap_or_default(),
            amount,
            is_activity,
            account_id,
            as_of,
        );
        match invoice.status {
            InvoiceStatus::Open => ranking.push(row),
            InvoiceStatus::Paid => {
                if let Some(paid_on) = invoice.paid_on {
                    if paid_on >= month.start && paid_on <= month.end {
                        closed_month.push(row);
                    }
                }
            }
        }
    }
    // Graduatoria: residuo decrescente; a pari residuo la scadenza più
    // vicina, poi il numero di documento (ordine totale, deterministico).
    ranking.sort_by(|a, b| {
        b.residual
            .minor()
            .cmp(&a.residual.minor())
            .then(a.due_on.cmp(&b.due_on))
            .then(a.number.cmp(&b.number))
    });
    // Quote del residuo, half-even a 2 decimali, solo sul valore esposto;
    // assenti se il residuo totale è zero (mai 0 % fittizio).
    if receivable.outstanding.minor() != 0 {
        let denominator = Decimal::from(receivable.outstanding.minor());
        for row in ranking.iter_mut() {
            let share = Decimal::from(row.residual.minor()) * Decimal::from(100) / denominator;
            row.share_outstanding = Some(
                share
                    .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointNearestEven),
            );
        }
    }
    // Partite chiuse nel mese: pagamento più recente prima, poi numero.
    closed_month.sort_by(|a, b| b.paid_on.cmp(&a.paid_on).then(a.number.cmp(&b.number)));
    // Scadenzario: le partite aperte raggruppate per data di scadenza, in
    // ordine di data; in ogni giorno l'ordine della graduatoria (residuo
    // decrescente) è conservato.
    let mut by_date: BTreeMap<NaiveDate, Vec<OpenItemRow>> = BTreeMap::new();
    for row in &ranking {
        by_date.entry(row.due_on).or_default().push(row.clone());
    }
    let mut schedule: Vec<ScheduleDay> = Vec::new();
    for (date, items) in by_date {
        let mut day_receivable = Money::zero(base);
        for item in &items {
            day_receivable = day_receivable.checked_add(item.residual)?;
        }
        schedule.push(ScheduleDay {
            overdue: date < as_of,
            receivable: day_receivable,
            payable: Money::zero(base),
            count_receivable: u32::try_from(items.len()).unwrap_or(u32::MAX),
            count_payable: 0,
            date,
            items,
        });
    }
    let count_debtors = {
        let mut debtors: HashSet<CustomerId> = HashSet::new();
        for row in &ranking {
            debtors.insert(row.counterparty_id);
        }
        u32::try_from(debtors.len()).unwrap_or(u32::MAX)
    };
    let average_outstanding = if receivable.count_open > 0 {
        Some(Money::from_minor(
            average_minor(receivable.outstanding.minor(), receivable.count_open),
            base,
        ))
    } else {
        None
    };

    let mut missing: Vec<String> = Vec::new();
    if activity_names.is_empty() {
        missing.push(
            "Nessuna categoria taggata `attività`: i subtotali di attività sono vuoti.".to_string(),
        );
    } else {
        missing.push(format!(
            "Categorie taggate `attività`: {}.",
            activity_names.join(", ")
        ));
    }
    missing.push(COUNTERPARTIES_NO_SUPPLIERS.to_string());
    missing.push(DOCUMENTS_NO_RECEIVED.to_string());
    missing.push(OPEN_ITEMS_NO_NON_DOCUMENTARY.to_string());
    missing.push(OPEN_ITEMS_NO_PARTIAL.to_string());
    missing.push(OPEN_ITEMS_NO_SCHEDULED.to_string());
    missing.push(DOCUMENTS_NO_TAXES.to_string());
    missing.push(OPEN_ITEMS_PAYEE_BY_NAME.to_string());
    if ranking.is_empty() && closed_month.is_empty() {
        missing.push(format!(
            "Nessuna partita aperta fino al {}.",
            as_of.format("%d/%m/%Y")
        ));
    }

    let empty = ranking.is_empty() && closed_month.is_empty();
    Ok(OpenItemsOverview {
        as_of,
        base,
        receivable,
        activity_receivable,
        payable: DocumentTotals::zero(base),
        ranking,
        payable_ranking: Vec::new(),
        schedule,
        closed_month,
        month: DocumentMonthTotals {
            month: month_start,
            issued: month_issued,
            issued_count: month_issued_count,
            collected: month_collected,
            collected_count: month_collected_count,
        },
        count_debtors,
        average_outstanding,
        rule: OPEN_ITEMS_RULE,
        missing,
        empty,
    })
}

/// Una riga del registro partite da una fattura già convertita in valuta
/// base. Nel dominio attuale l'incassato è l'intero importo se pagata,
/// altrimenti 0 (`pay_invoice` chiude solo per intero); il residuo è
/// `importo − incassato` (mai negativo in v1).
fn open_item_row(
    invoice: &Invoice,
    counterparty: String,
    amount: Money,
    activity: bool,
    account_id: Option<AccountId>,
    as_of: NaiveDate,
) -> OpenItemRow {
    let (status, overdue) = derive_document_status(invoice, as_of);
    let base = amount.currency();
    OpenItemRow {
        id: invoice.id,
        number: invoice.number.clone(),
        counterparty,
        counterparty_id: invoice.customer_id,
        description: invoice.description.clone(),
        issued_on: invoice.issued_on,
        due_on: invoice.due_on,
        amount,
        paid_on: invoice.paid_on,
        status,
        overdue,
        days_overdue: invoice.days_overdue(as_of),
        days_to_due: (invoice.due_on - as_of).num_days(),
        paid_amount: if invoice.status == InvoiceStatus::Paid {
            amount
        } else {
            Money::zero(base)
        },
        residual: if invoice.status == InvoiceStatus::Paid {
            Money::zero(base)
        } else {
            amount
        },
        share_outstanding: None,
        category_id: invoice.category_id,
        activity,
        entry_id: invoice.entry_id,
        account_id,
    }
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

/// Finestra di un budget: mensile o annuale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetWindow {
    Monthly,
    Annual,
}

impl BudgetWindow {
    pub fn months(self) -> u32 {
        match self {
            BudgetWindow::Monthly => 1,
            BudgetWindow::Annual => 12,
        }
    }
}

/// Stato di un budget: dentro, vicino al limite (dall'80%) o superato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetState {
    Within,
    Warning,
    Over,
}

impl BudgetState {
    pub fn key(self) -> &'static str {
        match self {
            BudgetState::Within => "within",
            BudgetState::Warning => "warning",
            BudgetState::Over => "over",
        }
    }
}

/// Un budget con il suo stato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetEntry {
    pub line: BudgetLine,
    pub state: BudgetState,
}

/// Avviso del motore su un budget: superato o vicino al limite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetAlert {
    pub category_id: CategoryId,
    pub name: String,
    pub state: BudgetState,
    /// Per «superato» è lo sforamento; per «vicino al limite» il residuo.
    pub amount: Money,
}

/// Riepilogo dei budget della finestra: righe con stato, totali, conteggi e
/// avvisi. La soglia di attenzione è l'80% del disponibile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetReport {
    pub window: BudgetWindow,
    pub months: u32,
    pub rows: Vec<BudgetEntry>,
    pub budget_total: Money,
    pub carry_total: Money,
    pub available_total: Money,
    pub spent_total: Money,
    pub remaining_total: Money,
    pub within: u32,
    pub warning: u32,
    pub over: u32,
    pub alerts: Vec<BudgetAlert>,
}

/// Riepilogo dei budget che intersecano `period`, filtrati per finestra.
pub fn budget_report(
    store: &Store,
    period: Period,
    window: BudgetWindow,
    base: Currency,
) -> Result<BudgetReport, EngineError> {
    let lines = budget_progress(store, period, base)?;
    let warning_threshold = Decimal::new(8, 1);
    let mut rows = Vec::new();
    let mut alerts = Vec::new();
    let mut budget_total = Money::zero(base);
    let mut carry_total = Money::zero(base);
    let mut available_total = Money::zero(base);
    let mut spent_total = Money::zero(base);
    let mut remaining_total = Money::zero(base);
    let mut within = 0;
    let mut warning = 0;
    let mut over = 0;
    for line in lines {
        if line.months != window.months() {
            continue;
        }
        let state = if line.remaining.is_negative() {
            BudgetState::Over
        } else if line.usage >= warning_threshold {
            BudgetState::Warning
        } else {
            BudgetState::Within
        };
        budget_total = budget_total.checked_add(line.budget)?;
        carry_total = carry_total.checked_add(line.carry)?;
        available_total = available_total.checked_add(line.available)?;
        spent_total = spent_total.checked_add(line.spent)?;
        remaining_total = remaining_total.checked_add(line.remaining)?;
        match state {
            BudgetState::Within => within += 1,
            BudgetState::Warning => warning += 1,
            BudgetState::Over => over += 1,
        }
        if state != BudgetState::Within {
            let amount = if state == BudgetState::Over {
                line.remaining.checked_neg()?
            } else {
                line.remaining
            };
            alerts.push(BudgetAlert {
                category_id: line.category_id,
                name: line.name.clone(),
                state,
                amount,
            });
        }
        rows.push(BudgetEntry { line, state });
    }
    Ok(BudgetReport {
        window,
        months: window.months(),
        rows,
        budget_total,
        carry_total,
        available_total,
        spent_total,
        remaining_total,
        within,
        warning,
        over,
        alerts,
    })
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

/// Conteggio e totale di un tipo di osservazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsightKindTotal {
    pub kind: InsightKind,
    pub count: u32,
    pub total: Money,
}

/// Riepilogo delle osservazioni visibili, calcolato dai loro importi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsightsSummary {
    pub total: u32,
    pub kinds: Vec<InsightKindTotal>,
    /// Somma degli importi medi degli abbonamenti riconosciuti: un mese.
    pub subscriptions_monthly: Money,
    pub anomalies_total: Money,
    pub concentration_total: Money,
    pub total_amount: Money,
}

/// Regola delle osservazioni, mostrata a piè di pagina.
pub const INSIGHTS_RULE: &str = "osservazioni calcolate dal motore sui movimenti dei dodici mesi fino alla fine del periodo: abbonamento = stessa controparte, importo entro ±5 % e almeno tre occorrenze in tre mesi; anomalia = categoria sopra la media dei mesi precedenti più due deviazioni standard; concentrazione = posizione sopra la soglia scelta nelle impostazioni; ogni osservazione cita i dati che la sostiene e le silenziate restano fuori dal conteggio finché non le ripristini";

/// Conteggi e totali per tipo sulle osservazioni già calcolate dal motore.
pub fn insights_summary(
    insights: &[Insight],
    base: Currency,
) -> Result<InsightsSummary, EngineError> {
    let mut kinds = Vec::new();
    for kind in [
        InsightKind::Subscription,
        InsightKind::Anomaly,
        InsightKind::Concentration,
    ] {
        let matching: Vec<&Insight> = insights.iter().filter(|item| item.kind == kind).collect();
        if matching.is_empty() {
            continue;
        }
        let mut total = Money::zero(base);
        for item in &matching {
            total = total.checked_add(item.amount)?;
        }
        kinds.push(InsightKindTotal {
            kind,
            count: matching.len() as u32,
            total,
        });
    }
    let total_for = |kind: InsightKind| {
        kinds
            .iter()
            .find(|row| row.kind == kind)
            .map(|row| row.total)
            .unwrap_or(Money::zero(base))
    };
    let mut total_amount = Money::zero(base);
    for item in insights {
        total_amount = total_amount.checked_add(item.amount)?;
    }
    Ok(InsightsSummary {
        total: insights.len() as u32,
        subscriptions_monthly: total_for(InsightKind::Subscription),
        anomalies_total: total_for(InsightKind::Anomaly),
        concentration_total: total_for(InsightKind::Concentration),
        total_amount,
        kinds,
    })
}

// ---------------------------------------------------------------------------
// Salvadanai
// ---------------------------------------------------------------------------

/// Stato di una busta rispetto al suo obiettivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeStatus {
    /// Obiettivo raggiunto: non manca nulla.
    Reached,
    /// Il versamento previsto basta ad arrivare in tempo.
    OnTrack,
    /// Il versamento previsto è sotto quello necessario.
    Behind,
    /// Data passata con importo ancora mancante.
    Overdue,
}

/// Una busta (obiettivo di spesa) con i numeri che la riguardano.
#[derive(Debug, Clone, PartialEq)]
pub struct Envelope {
    pub id: uuid::Uuid,
    pub name: String,
    pub target: Money,
    pub allocated: Money,
    pub gap: Money,
    /// Versamento mensile previsto dall'utente.
    pub monthly: Money,
    /// Versamento mensile necessario per arrivare in tempo.
    pub required: Money,
    pub target_on: NaiveDate,
    /// Mesi interi che restano alla scadenza (mai negativi).
    pub months_left: i64,
    /// Riservato diviso obiettivo, tra 0 e 1.
    pub progress: Decimal,
    pub status: EnvelopeStatus,
}

/// Riepilogo delle buste: totali, copertura e quante sono scoperte.
#[derive(Debug, Clone, PartialEq)]
pub struct EnvelopesReport {
    pub as_of: NaiveDate,
    pub items: Vec<Envelope>,
    pub target_total: Money,
    pub allocated_total: Money,
    pub gap_total: Money,
    /// Somma dei versamenti previsti.
    pub monthly_total: Money,
    /// Somma dei versamenti necessari per arrivare in tempo.
    pub required_total: Money,
    /// Riservato diviso obiettivo complessivo, tra 0 e 1.
    pub coverage: Decimal,
    /// Buste in ritardo o scadute.
    pub uncovered: u32,
    pub missing: Option<String>,
    pub rule: &'static str,
}

/// Regola delle buste, mostrata a piè di pagina.
pub const ENVELOPES_RULE: &str = "mancante = obiettivo − riservato, mai negativo; mesi che restano = giorni alla data diviso trenta; versamento necessario = mancante diviso i mesi, arrotondato per eccesso al centesimo, con l'intero mancante a data passata o con meno di un mese; in ritardo sotto il versamento necessario, scaduta a data passata con importi mancanti; nessuna resa finanziaria ipotizzata";

/// Rapporto tra due importi in unità minori, limitato tra 0 e 1.
fn clamp_ratio(part: i64, whole: i64) -> Decimal {
    if whole <= 0 {
        return Decimal::ZERO;
    }
    let ratio = Decimal::from(part) / Decimal::from(whole);
    if ratio < Decimal::ZERO {
        Decimal::ZERO
    } else if ratio > Decimal::ONE {
        Decimal::ONE
    } else {
        ratio
    }
}

/// Stato e numeri di ogni busta alla data indicata, con totali complessivi.
pub fn envelopes_report(
    goals: &[cifra_domain::Goal],
    as_of: NaiveDate,
    base: Currency,
) -> Result<EnvelopesReport, EngineError> {
    let mut items = Vec::with_capacity(goals.len());
    for goal in goals {
        let gap = goal.gap()?;
        let days = (goal.target_on - as_of).num_days();
        let months_left = if days <= 0 { 0 } else { days / 30 };
        let required = if gap.is_zero() {
            Money::zero(gap.currency())
        } else if months_left > 0 {
            let months = months_left;
            Money::from_minor((gap.minor() + months - 1) / months, gap.currency())
        } else {
            gap
        };
        let status = if gap.is_zero() {
            EnvelopeStatus::Reached
        } else if goal.target_on < as_of {
            EnvelopeStatus::Overdue
        } else if goal.monthly.minor() < required.minor() {
            EnvelopeStatus::Behind
        } else {
            EnvelopeStatus::OnTrack
        };
        items.push(Envelope {
            id: goal.id,
            name: goal.name.clone(),
            target: goal.target,
            allocated: goal.allocated,
            gap,
            monthly: goal.monthly,
            required,
            target_on: goal.target_on,
            months_left,
            progress: clamp_ratio(goal.allocated.minor(), goal.target.minor()),
            status,
        });
    }
    items.sort_by(|a, b| {
        a.target_on
            .cmp(&b.target_on)
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut target_total = Money::zero(base);
    let mut allocated_total = Money::zero(base);
    let mut gap_total = Money::zero(base);
    let mut monthly_total = Money::zero(base);
    let mut required_total = Money::zero(base);
    let mut uncovered = 0u32;
    for item in &items {
        target_total = target_total.checked_add(item.target)?;
        allocated_total = allocated_total.checked_add(item.allocated)?;
        gap_total = gap_total.checked_add(item.gap)?;
        monthly_total = monthly_total.checked_add(item.monthly)?;
        required_total = required_total.checked_add(item.required)?;
        if matches!(
            item.status,
            EnvelopeStatus::Behind | EnvelopeStatus::Overdue
        ) {
            uncovered += 1;
        }
    }
    let coverage = clamp_ratio(allocated_total.minor(), target_total.minor());
    let missing = if items.is_empty() {
        Some(
            "nessuna busta: un obiettivo di spesa si apre con nome, importo, data e versamento mensile"
                .into(),
        )
    } else {
        None
    };
    Ok(EnvelopesReport {
        as_of,
        items,
        target_total,
        allocated_total,
        gap_total,
        monthly_total,
        required_total,
        coverage,
        uncovered,
        missing,
        rule: ENVELOPES_RULE,
    })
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

// ---------------------------------------------------------------------------
// Calendario di scadenze e ricorrenze
// ---------------------------------------------------------------------------

/// Tipo di scadenza: rata, abbonamento, tributo o altro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleKind {
    Installment,
    Subscription,
    Tax,
    Other,
}

impl ScheduleKind {
    pub fn key(self) -> &'static str {
        match self {
            ScheduleKind::Installment => "installment",
            ScheduleKind::Subscription => "subscription",
            ScheduleKind::Tax => "tax",
            ScheduleKind::Other => "other",
        }
    }
}

/// Imminenza di una scadenza rispetto alla data di partenza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleState {
    /// Data già passata rispetto alla partenza.
    Overdue,
    /// Entro la soglia di giorni.
    Due,
    /// Oltre la soglia.
    Future,
}

impl ScheduleState {
    pub fn key(self) -> &'static str {
        match self {
            ScheduleState::Overdue => "overdue",
            ScheduleState::Due => "due",
            ScheduleState::Future => "future",
        }
    }
}

/// Una scadenza o ricorrenza dentro la finestra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleEntry {
    /// Identificativo dell'occorrenza (voce + data).
    pub id: String,
    /// Identificativo della voce in archivio (o della controparte rilevata).
    pub item_id: String,
    pub name: String,
    pub date: NaiveDate,
    /// Importo come registrato: negativo se è un'uscita.
    pub amount: Money,
    pub cadence: cifra_domain::Cadence,
    pub kind: ScheduleKind,
    pub state: ScheduleState,
    pub category: Option<String>,
    /// `schedule` per una voce in archivio, `detected` per un abbonamento
    /// ricavato dai movimenti.
    pub source: &'static str,
}

/// Un mese della finestra, anche quando è vuoto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleMonth {
    pub month: NaiveDate,
    pub entries: Vec<ScheduleEntry>,
    pub total: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleKindTotal {
    pub kind: ScheduleKind,
    pub total: Money,
    pub count: u32,
}

/// Calendario delle scadenze: voci, mesi con totali, totali per tipo e
/// conteggi per stato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleOverview {
    /// Data a cui si riferiscono gli stati di imminenza.
    pub as_of: NaiveDate,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub months: u32,
    pub horizon_days: i64,
    pub entries: Vec<ScheduleEntry>,
    pub months_detail: Vec<ScheduleMonth>,
    pub kind_totals: Vec<ScheduleKindTotal>,
    pub total: Money,
    pub overdue: u32,
    pub due: u32,
    pub future: u32,
}

/// Giorni entro cui una scadenza è «imminente».
pub const SCHEDULE_HORIZON_DAYS: i64 = 7;

fn next_occurrence(date: NaiveDate, cadence: cifra_domain::Cadence) -> Option<NaiveDate> {
    match cadence {
        cifra_domain::Cadence::Once => None,
        cifra_domain::Cadence::Weekly => date.checked_add_days(chrono::Days::new(7)),
        cifra_domain::Cadence::Monthly => date.checked_add_months(Months::new(1)),
        cifra_domain::Cadence::Quarterly => date.checked_add_months(Months::new(3)),
        cifra_domain::Cadence::Yearly => date.checked_add_months(Months::new(12)),
    }
}

fn schedule_kind(
    name: &str,
    category: Option<&str>,
    tags: &[String],
    detected: bool,
) -> ScheduleKind {
    if detected {
        return ScheduleKind::Subscription;
    }
    let haystack = format!(
        "{} {}",
        name.to_lowercase(),
        category.unwrap_or_default().to_lowercase()
    );
    let has = |needle: &str| haystack.contains(needle);
    if tags.iter().any(|tag| tag.eq_ignore_ascii_case("tributo"))
        || ["imu", "tribut", "f24", "tassa", "tasse", "bollo"]
            .iter()
            .any(|needle| has(needle))
    {
        return ScheduleKind::Tax;
    }
    if ["rata", "mutuo", "prestito", "finanziamento"]
        .iter()
        .any(|needle| has(needle))
    {
        return ScheduleKind::Installment;
    }
    if ["abbonament", "netflix", "spotify", "palestra", "canone"]
        .iter()
        .any(|needle| has(needle))
    {
        return ScheduleKind::Subscription;
    }
    ScheduleKind::Other
}

/// Scadenze e ricorrenze degli `months` mesi che iniziano nel mese di `from`.
///
/// Voci in archivio espanse secondo la cadenza (una tantum una sola volta),
/// più gli abbonamenti rilevati dai movimenti degli ultimi 12 mesi con la
/// stessa regola degli insight (stessa controparte, importo entro ±5%, almeno
/// tre occorrenze in almeno tre mesi).
pub fn schedule_overview(
    store: &Store,
    from: NaiveDate,
    months: u32,
    base: Currency,
) -> Result<ScheduleOverview, EngineError> {
    let months = months.max(1);
    let first_month = NaiveDate::from_ymd_opt(from.year(), from.month(), 1)
        .ok_or_else(|| EngineError::Invalid("mese iniziale".into()))?;
    let last_month_start = first_month
        .checked_add_months(Months::new(months))
        .and_then(|date| date.checked_sub_months(Months::new(1)))
        .ok_or_else(|| EngineError::Invalid("fine finestra".into()))?;
    let to = Period::month(last_month_start.year(), last_month_start.month())?.end;
    let horizon_end = from
        .checked_add_days(chrono::Days::new(SCHEDULE_HORIZON_DAYS as u64))
        .unwrap_or(from.max(to));
    let state_of = |date: NaiveDate| -> ScheduleState {
        if date < from {
            ScheduleState::Overdue
        } else if date <= horizon_end {
            ScheduleState::Due
        } else {
            ScheduleState::Future
        }
    };

    let categories = store.categories()?;
    let category_names: HashMap<CategoryId, String> = categories
        .iter()
        .map(|category| (category.id, category.name.clone()))
        .collect();
    let mut tags_by_category: HashMap<String, Vec<String>> = HashMap::new();
    let tag_names: HashMap<String, String> = store.tags()?.into_iter().collect();
    for (category_id, tag_id) in store.category_tags()? {
        if let Some(name) = tag_names.get(&tag_id) {
            tags_by_category
                .entry(category_id)
                .or_default()
                .push(name.clone());
        }
    }

    let mut entries: Vec<ScheduleEntry> = Vec::new();
    let mut scheduled_names: Vec<String> = Vec::new();
    for item in store.scheduled_items()? {
        if !item.active {
            continue;
        }
        scheduled_names.push(item.name.trim().to_lowercase());
        let category = item
            .category_id
            .and_then(|id| category_names.get(&id).cloned());
        let tags = item
            .category_id
            .and_then(|id| tags_by_category.get(&id.to_string()).cloned())
            .unwrap_or_default();
        let kind = schedule_kind(&item.name, category.as_deref(), &tags, false);
        let amount = if item.amount.currency() == base {
            item.amount
        } else {
            to_base(store, item.amount, base, item.next_on)?
        };
        let mut date = item.next_on;
        if date < from {
            entries.push(ScheduleEntry {
                id: format!("{}:{}", item.id, date),
                item_id: item.id.to_string(),
                name: item.name.clone(),
                date,
                amount,
                cadence: item.cadence,
                kind,
                state: ScheduleState::Overdue,
                category: category.clone(),
                source: "schedule",
            });
            while date < from {
                match next_occurrence(date, item.cadence) {
                    Some(next) => date = next,
                    None => break,
                }
            }
        }
        if date >= from {
            loop {
                if date > to {
                    break;
                }
                entries.push(ScheduleEntry {
                    id: format!("{}:{}", item.id, date),
                    item_id: item.id.to_string(),
                    name: item.name.clone(),
                    date,
                    amount,
                    cadence: item.cadence,
                    kind,
                    state: state_of(date),
                    category: category.clone(),
                    source: "schedule",
                });
                match next_occurrence(date, item.cadence) {
                    Some(next) => date = next,
                    None => break,
                }
            }
        }
    }

    // Abbonamenti rilevati dai movimenti: stessa regola degli insight.
    let history_start = from.checked_sub_months(Months::new(12)).unwrap_or(from);
    let history = Period::new(history_start, from)?;
    let details = store.postings_detail(Some(history))?;
    let mut by_payee: HashMap<String, Vec<(NaiveDate, i64, Option<String>)>> = HashMap::new();
    for detail in &details {
        // Solo uscite: uno storno positivo non è un addebito ricorrente.
        if detail.account_kind != AccountKind::Expense || detail.amount.minor() >= 0 {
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
        by_payee.entry(payee).or_default().push((
            detail.booked_on,
            converted.minor(),
            detail.category_name.clone(),
        ));
    }
    for (payee, mut occurrences) in by_payee {
        if scheduled_names.contains(&payee.trim().to_lowercase()) {
            continue;
        }
        if occurrences.len() < 3 {
            continue;
        }
        let amounts: Vec<i64> = occurrences.iter().map(|(_, minor, _)| *minor).collect();
        let min = *amounts.iter().min().unwrap_or(&0);
        let max = *amounts.iter().max().unwrap_or(&0);
        let mean = amounts.iter().sum::<i64>() / amounts.len() as i64;
        if mean == 0 {
            continue;
        }
        if ((max - min) as f64) / (mean.abs() as f64) > 0.05 {
            continue;
        }
        let mut months_seen: Vec<u32> = occurrences
            .iter()
            .map(|(date, _, _)| date.month())
            .collect();
        months_seen.sort_unstable();
        months_seen.dedup();
        if months_seen.len() < 3 {
            continue;
        }
        occurrences.sort_by_key(|(date, _, _)| *date);
        let Some((last_on, _, _)) = occurrences.last() else {
            continue;
        };
        let Some(next) = last_on.checked_add_months(Months::new(1)) else {
            continue;
        };
        if next < from || next > to {
            continue;
        }
        let category = occurrences
            .iter()
            .rev()
            .find_map(|(_, _, name)| name.clone());
        entries.push(ScheduleEntry {
            id: format!("sub:{}:{}", payee, next),
            item_id: format!("sub:{payee}"),
            name: payee.clone(),
            date: next,
            amount: Money::from_minor(mean, base),
            cadence: cifra_domain::Cadence::Monthly,
            kind: ScheduleKind::Subscription,
            state: state_of(next),
            category,
            source: "detected",
        });
    }

    entries.sort_by(|left, right| {
        left.date
            .cmp(&right.date)
            .then_with(|| left.name.cmp(&right.name))
    });

    let mut months_detail: Vec<ScheduleMonth> = Vec::with_capacity(months as usize);
    let mut cursor = first_month;
    for _ in 0..months {
        let month_end = Period::month(cursor.year(), cursor.month())?.end;
        let in_month: Vec<ScheduleEntry> = entries
            .iter()
            .filter(|entry| entry.date >= cursor && entry.date <= month_end)
            .cloned()
            .collect();
        let mut total = Money::zero(base);
        for entry in &in_month {
            total = total.checked_add(entry.amount)?;
        }
        months_detail.push(ScheduleMonth {
            month: cursor,
            entries: in_month,
            total,
        });
        cursor = cursor
            .checked_add_months(Months::new(1))
            .ok_or_else(|| EngineError::Invalid("mese successivo".into()))?;
    }

    let mut kind_totals: Vec<ScheduleKindTotal> = Vec::new();
    for kind in [
        ScheduleKind::Installment,
        ScheduleKind::Subscription,
        ScheduleKind::Tax,
        ScheduleKind::Other,
    ] {
        let matching: Vec<&ScheduleEntry> =
            entries.iter().filter(|entry| entry.kind == kind).collect();
        if matching.is_empty() {
            continue;
        }
        let mut total = Money::zero(base);
        for entry in &matching {
            total = total.checked_add(entry.amount)?;
        }
        kind_totals.push(ScheduleKindTotal {
            kind,
            total,
            count: matching.len() as u32,
        });
    }
    let mut total = Money::zero(base);
    for entry in &entries {
        total = total.checked_add(entry.amount)?;
    }
    let count = |state: ScheduleState| -> u32 {
        entries.iter().filter(|entry| entry.state == state).count() as u32
    };
    Ok(ScheduleOverview {
        as_of: from,
        from: first_month,
        to,
        months,
        horizon_days: SCHEDULE_HORIZON_DAYS,
        overdue: count(ScheduleState::Overdue),
        due: count(ScheduleState::Due),
        future: count(ScheduleState::Future),
        entries,
        months_detail,
        kind_totals,
        total,
    })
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

// ---------------------------------------------------------------------------
// Agenda
// ---------------------------------------------------------------------------

/// Orizzonte dell'Agenda: le scadenze dei prossimi trenta giorni. Le voci già
/// scadute restano in cima anche se la data è più vecchia.
pub const AGENDA_HORIZON_DAYS: i64 = 30;

/// Oltre questi giorni un prezzo o un cambio è «vecchio» per l'Agenda: il
/// numero è dichiarato nella risposta, non deciso dall'interfaccia.
pub const AGENDA_STALE_DAYS: i64 = 30;

/// Il calendario fiscale non è ancora nel motore (M3-11): l'Agenda lo dice
/// invece di lasciare la sezione senza spiegazione.
pub const AGENDA_FISCAL_NOTE: &str =
    "Il calendario fiscale non è ancora nel motore (M3-11): nessuna azione fiscale da mostrare.";

pub const AGENDA_RULE: &str = "agenda = scadenze e ricorrenze entro trenta giorni (le scadute restano in cima), conti con movimenti non riconciliati, import in bozza, posizioni e cambi più vecchi di trenta giorni; le sezioni senza nulla da fare e il calendario fiscale assente sono dichiarati; nessun valore è calcolato nell'interfaccia";

/// Una scadenza o ricorrenza dentro l'orizzonte dell'Agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaDue {
    pub id: String,
    pub name: String,
    pub date: NaiveDate,
    /// Importo come registrato: negativo se è un'uscita.
    pub amount: Money,
    /// Giorni da `as_of`: negativo se la voce è scaduta.
    pub days: i64,
    pub kind: ScheduleKind,
    pub cadence: cifra_domain::Cadence,
    pub state: ScheduleState,
    pub category: Option<String>,
    pub source: &'static str,
}

/// Conto con movimenti non riconciliati.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaAccount {
    pub id: String,
    pub name: String,
    pub unreconciled: u32,
    pub last: Option<NaiveDate>,
}

/// Import rimasto in bozza: non è ancora entrato nel registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaImport {
    pub id: String,
    pub source: String,
    pub rows: u32,
    /// Data e ora ISO-8601 come registrata dal motore.
    pub imported_on: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgendaStaleKind {
    Price,
    Fx,
}

impl AgendaStaleKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Price => "price",
            Self::Fx => "fx",
        }
    }
}

/// Prezzo o cambio più vecchio della soglia dichiarata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaStale {
    pub kind: AgendaStaleKind,
    pub label: String,
    pub on: NaiveDate,
    pub days: i64,
}

/// Tutto ciò che l'Agenda mostra, con i conteggi già fatti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaReport {
    pub as_of: NaiveDate,
    pub horizon_days: i64,
    pub stale_after_days: i64,
    pub due: Vec<AgendaDue>,
    pub overdue: u32,
    /// Entro la soglia di imminenza delle scadenze (sette giorni).
    pub due_soon: u32,
    /// Dentro i trenta giorni ma oltre la soglia di imminenza.
    pub due_later: u32,
    pub accounts: Vec<AgendaAccount>,
    pub imports: Vec<AgendaImport>,
    pub stale: Vec<AgendaStale>,
    /// Dichiarazione dell'assenza del calendario fiscale.
    pub fiscal: String,
    /// Sezioni senza nulla da fare, dichiarate una per una.
    pub missing: Vec<String>,
    pub rule: String,
}

/// Costruisce l'Agenda da fatti già letti dall'archivio: il motore decide
/// ordine, orizzonte, soglia dei dati vecchi e conteggi; l'API formatta soltanto.
#[allow(clippy::too_many_arguments)]
pub fn agenda_report(
    schedule: &ScheduleOverview,
    mut accounts: Vec<AgendaAccount>,
    mut imports: Vec<AgendaImport>,
    stale: Vec<AgendaStale>,
    as_of: NaiveDate,
) -> AgendaReport {
    let limit = as_of
        .checked_add_days(chrono::Days::new(AGENDA_HORIZON_DAYS as u64))
        .unwrap_or(as_of);
    let mut due: Vec<AgendaDue> = schedule
        .entries
        .iter()
        .filter(|entry| entry.date <= limit)
        .map(|entry| AgendaDue {
            id: entry.id.clone(),
            name: entry.name.clone(),
            date: entry.date,
            amount: entry.amount,
            days: (entry.date - as_of).num_days(),
            kind: entry.kind,
            cadence: entry.cadence,
            state: entry.state,
            category: entry.category.clone(),
            source: entry.source,
        })
        .collect();
    due.sort_by(|left, right| {
        left.date
            .cmp(&right.date)
            .then_with(|| left.name.cmp(&right.name))
    });
    let overdue = due.iter().filter(|item| item.days < 0).count() as u32;
    let due_soon = due
        .iter()
        .filter(|item| (0..=SCHEDULE_HORIZON_DAYS).contains(&item.days))
        .count() as u32;
    let due_later = due
        .iter()
        .filter(|item| item.days > SCHEDULE_HORIZON_DAYS)
        .count() as u32;

    accounts.retain(|account| account.unreconciled > 0);
    accounts.sort_by(|left, right| {
        right
            .unreconciled
            .cmp(&left.unreconciled)
            .then_with(|| left.name.cmp(&right.name))
    });

    imports.sort_by(|left, right| right.imported_on.cmp(&left.imported_on));

    let mut stale: Vec<AgendaStale> = stale
        .into_iter()
        .map(|item| AgendaStale {
            days: (as_of - item.on).num_days(),
            ..item
        })
        .filter(|item| item.days > AGENDA_STALE_DAYS)
        .collect();
    stale.sort_by(|left, right| {
        right
            .days
            .cmp(&left.days)
            .then_with(|| left.label.cmp(&right.label))
    });

    let mut missing = Vec::new();
    if due.is_empty() {
        missing.push("Nessuna scadenza o ricorrenza nei prossimi trenta giorni.".to_string());
    }
    if accounts.is_empty() {
        missing.push("Nessun conto con movimenti da riconciliare.".to_string());
    }
    if imports.is_empty() {
        missing.push("Nessun import in sospeso.".to_string());
    }
    if stale.is_empty() {
        missing.push(format!(
            "Nessun prezzo o cambio più vecchio di {AGENDA_STALE_DAYS} giorni."
        ));
    }

    AgendaReport {
        as_of,
        horizon_days: AGENDA_HORIZON_DAYS,
        stale_after_days: AGENDA_STALE_DAYS,
        due,
        overdue,
        due_soon,
        due_later,
        accounts,
        imports,
        stale,
        fiscal: AGENDA_FISCAL_NOTE.to_string(),
        missing,
        rule: AGENDA_RULE.to_string(),
    }
}

#[cfg(test)]
mod agenda_tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn entry(id: &str, name: &str, on: NaiveDate, days: i64) -> ScheduleEntry {
        ScheduleEntry {
            id: id.into(),
            item_id: id.into(),
            name: name.into(),
            date: on,
            amount: Money::from_minor(-1250, Currency::EUR),
            cadence: cifra_domain::Cadence::Monthly,
            kind: ScheduleKind::Other,
            state: if days < 0 {
                ScheduleState::Overdue
            } else if days <= SCHEDULE_HORIZON_DAYS {
                ScheduleState::Due
            } else {
                ScheduleState::Future
            },
            category: None,
            source: "schedule",
        }
    }

    fn overview(entries: Vec<ScheduleEntry>, as_of: NaiveDate) -> ScheduleOverview {
        ScheduleOverview {
            as_of,
            from: as_of,
            to: as_of,
            months: 2,
            horizon_days: SCHEDULE_HORIZON_DAYS,
            entries,
            months_detail: Vec::new(),
            kind_totals: Vec::new(),
            total: Money::from_minor(0, Currency::EUR),
            overdue: 0,
            due: 0,
            future: 0,
        }
    }

    #[test]
    fn agenda_puts_overdue_first_and_counts_the_horizon() {
        let as_of = date(2026, 12, 3);
        let schedule = overview(
            vec![
                entry("a", "Affitto", date(2026, 12, 8), 5),
                entry("b", "Bolletta", date(2026, 11, 30), -3),
                entry("c", "Assicurazione", date(2026, 12, 15), 12),
                entry("d", "Bollo", date(2026, 12, 3), 0),
                entry("e", "Fuori orizzonte", date(2027, 1, 20), 48),
            ],
            as_of,
        );
        let report = agenda_report(
            &schedule,
            vec![
                AgendaAccount {
                    id: "1".into(),
                    name: "Conto corrente".into(),
                    unreconciled: 3,
                    last: Some(date(2026, 12, 2)),
                },
                AgendaAccount {
                    id: "2".into(),
                    name: "Conto chiuso".into(),
                    unreconciled: 0,
                    last: None,
                },
            ],
            vec![AgendaImport {
                id: "batch".into(),
                source: "estratto.csv".into(),
                rows: 42,
                imported_on: "2026-12-02T09:00:00Z".into(),
            }],
            vec![
                AgendaStale {
                    kind: AgendaStaleKind::Price,
                    label: "ETF World".into(),
                    on: date(2026, 10, 1),
                    days: 0,
                },
                AgendaStale {
                    kind: AgendaStaleKind::Fx,
                    label: "EUR/USD".into(),
                    on: date(2026, 12, 1),
                    days: 0,
                },
            ],
            as_of,
        );

        assert_eq!(report.due.len(), 4);
        assert_eq!(report.due[0].name, "Bolletta");
        assert_eq!(report.due[0].days, -3);
        assert_eq!(report.due[1].name, "Bollo");
        assert_eq!(report.overdue, 1);
        assert_eq!(report.due_soon, 2);
        assert_eq!(report.due_later, 1);
        assert_eq!(report.accounts.len(), 1);
        assert_eq!(report.accounts[0].name, "Conto corrente");
        assert_eq!(report.imports.len(), 1);
        assert_eq!(report.stale.len(), 1);
        assert_eq!(report.stale[0].kind, AgendaStaleKind::Price);
        assert_eq!(report.stale[0].days, 63);
        assert!(report.missing.is_empty());
        assert_eq!(report.fiscal, AGENDA_FISCAL_NOTE);
    }

    #[test]
    fn agenda_declares_every_empty_section_instead_of_showing_zeros() {
        let as_of = date(2026, 12, 3);
        let report = agenda_report(
            &overview(Vec::new(), as_of),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            as_of,
        );

        assert!(report.due.is_empty());
        assert_eq!(report.overdue, 0);
        assert_eq!(report.due_soon, 0);
        assert_eq!(report.due_later, 0);
        assert_eq!(report.missing.len(), 4);
        assert!(report.missing.iter().any(|line| line.contains("scadenza")));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("riconciliare")));
        assert!(report.missing.iter().any(|line| line.contains("import")));
        assert!(report.missing.iter().any(|line| line.contains("prezzo")));
        assert!(report.fiscal.contains("M3-11"));
    }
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
    fn savings_rate_uses_engine_income_and_expenses() {
        let f = fixture();
        let march = Period::month(2025, 3).unwrap();
        let report = savings_report(&f.store, march, 6, Currency::EUR).unwrap();
        assert_eq!(report.income.minor(), 300000);
        assert_eq!(report.expenses.minor(), 130000);
        assert_eq!(report.saved.minor(), 170000);
        assert_eq!(
            report.rate,
            Some(Decimal::from(170000) / Decimal::from(300000))
        );
        assert_eq!(report.months, 6);
        assert_eq!(report.trend.len(), 6);
        // La tendenza procede per mesi di calendario, dal più vecchio al riferimento.
        assert_eq!(
            report.trend.first().unwrap().period,
            Period::month(2024, 10).unwrap()
        );
        assert_eq!(report.trend.last().unwrap().period, march);
        assert_eq!(report.trend.last().unwrap().income.minor(), 300000);
        assert_eq!(report.trend.last().unwrap().expenses.minor(), 130000);
        // I mesi senza movimenti restano nella serie con zero, non spariscono.
        assert_eq!(report.trend[0].income.minor(), 0);
        assert_eq!(report.trend[0].rate, None);
    }

    #[test]
    fn savings_report_reserve_covers_actual_monthly_expenses() {
        let f = fixture();
        let december = Period::month(2025, 12).unwrap();
        let report = savings_report(&f.store, december, 3, Currency::EUR).unwrap();
        // Il conto corrente ha incassato 170.000 al mese per dodici mesi.
        assert_eq!(report.reserve.minor(), 2040000);
        assert_eq!(report.monthly_expenses.minor(), 130000);
        assert_eq!(
            report.emergency_months,
            Some(Decimal::from(2040000) / Decimal::from(130000))
        );

        // Anno intero: la media mensile è il totale diviso dodici.
        let year = savings_report(&f.store, Period::year(2025).unwrap(), 2, Currency::EUR).unwrap();
        assert_eq!(year.income.minor(), 3600000);
        assert_eq!(year.expenses.minor(), 1560000);
        assert_eq!(year.saved.minor(), 2040000);
        assert_eq!(year.monthly_expenses.minor(), 130000);
        assert_eq!(year.trend.len(), 2);
        assert_eq!(year.trend[0].period, Period::year(2024).unwrap());
    }

    #[test]
    fn savings_rate_is_absent_without_income() {
        let mut f = fixture();
        let expenses = f
            .store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Spese")
            .unwrap()
            .id;
        entry_with_category(
            &mut f.store,
            f.bank,
            expenses,
            f.food,
            date(2026, 2, 3),
            -10000,
            "Solo uscita",
        );
        let report =
            savings_report(&f.store, Period::month(2026, 2).unwrap(), 1, Currency::EUR).unwrap();
        assert_eq!(report.income.minor(), 0);
        assert_eq!(report.expenses.minor(), 10000);
        assert_eq!(report.saved.minor(), -10000);
        assert_eq!(report.rate, None, "senza entrate non c'è tasso");
        assert_eq!(report.monthly_expenses.minor(), 10000);
        assert_eq!(report.months, 1);
        assert_eq!(report.trend.len(), 1);
    }

    #[test]
    fn savings_of_an_empty_archive_has_no_rate_and_no_months() {
        let store = Store::in_memory(SecretKey::from_bytes([9_u8; 32])).unwrap();
        let report =
            savings_report(&store, Period::month(2026, 5).unwrap(), 4, Currency::EUR).unwrap();
        assert_eq!(report.income.minor(), 0);
        assert_eq!(report.expenses.minor(), 0);
        assert_eq!(report.saved.minor(), 0);
        assert_eq!(report.rate, None);
        assert_eq!(report.reserve.minor(), 0);
        assert_eq!(report.monthly_expenses.minor(), 0);
        assert_eq!(report.emergency_months, None);
        assert_eq!(report.trend.len(), 4);
        assert!(report.trend.iter().all(|point| point.rate.is_none()));
    }

    #[test]
    fn savings_trend_of_a_partial_period_follows_the_period_length() {
        let f = fixture();
        let partial = Period::new(date(2025, 1, 10), date(2025, 2, 10)).unwrap();
        let report = savings_report(&f.store, partial, 2, Currency::EUR).unwrap();
        assert_eq!(report.months, 2);
        assert_eq!(report.trend[1].period, partial);
        // Il periodo precedente ha la stessa durata e termina il giorno prima.
        assert_eq!(report.trend[0].period.end, date(2025, 1, 9));
        assert_eq!(report.trend[0].period.days(), partial.days());
        // Due mesi di calendario: la media mensile è la metà delle uscite.
        let expenses = report.trend[1].expenses.minor();
        assert!(expenses > 0);
        assert_eq!(report.monthly_expenses.minor(), (expenses + 1) / 2);
    }

    #[test]
    fn cashflow_forecast_is_flat_without_scheduled_items() {
        let f = fixture();
        let december = Period::month(2025, 12).unwrap();
        let forecast = cashflow_forecast(&f.store, december, 12, Currency::EUR).unwrap();
        assert_eq!(forecast.as_of, date(2025, 12, 31));
        assert_eq!(forecast.from, date(2026, 1, 1));
        assert_eq!(forecast.months, 12);
        assert_eq!(forecast.opening.minor(), 2040000);
        assert_eq!(
            forecast.threshold,
            Some(Money::from_minor(130000, Currency::EUR))
        );
        assert_eq!(forecast.entries, 0);
        assert!(forecast.missing.is_some());
        assert!(forecast.critical.is_empty());
        assert_eq!(forecast.months_detail.len(), 12);
        assert!(forecast
            .months_detail
            .iter()
            .all(|month| month.balance.minor() == 2040000));
        assert_eq!(forecast.closing.minor(), 2040000);
    }

    #[test]
    fn cashflow_flags_crossings_with_the_entries_that_cause_them() {
        let mut f = fixture();
        let mut rent = cifra_domain::ScheduledItem::new(
            "Rata mutuo",
            Money::from_minor(-2000000, Currency::EUR),
            date(2026, 1, 5),
            cifra_domain::Cadence::Monthly,
            f.bank,
        );
        rent.automatic = true;
        f.store.upsert_scheduled(&rent).unwrap();
        let forecast = cashflow_forecast(
            &f.store,
            Period::month(2025, 12).unwrap(),
            12,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(forecast.entries, 12);
        assert!(forecast.missing.is_none());
        assert_eq!(
            forecast.critical.len(),
            1,
            "il passaggio si segnala una volta"
        );
        let first = &forecast.critical[0];
        assert_eq!(first.month, date(2026, 1, 1));
        assert_eq!(first.date, date(2026, 1, 5));
        assert_eq!(first.balance.minor(), 40000);
        assert_eq!(first.causes.len(), 1);
        assert_eq!(first.causes[0].name, "Rata mutuo");
        assert_eq!(first.causes[0].amount.minor(), -2000000);
        assert!(forecast.months_detail[0].critical);
        assert_eq!(forecast.months_detail[0].low.minor(), 40000);
        assert_eq!(forecast.closing.minor(), 2040000 - 12 * 2000000);
        assert_eq!(
            forecast.closing.minor(),
            forecast.opening.minor() + forecast.inflow.minor() - forecast.outflow.minor()
        );
    }

    #[test]
    fn cashflow_without_expenses_has_no_threshold() {
        let store = Store::in_memory(SecretKey::from_bytes([5_u8; 32])).unwrap();
        let forecast =
            cashflow_forecast(&store, Period::month(2026, 5).unwrap(), 3, Currency::EUR).unwrap();
        assert_eq!(forecast.opening.minor(), 0);
        assert_eq!(forecast.threshold, None);
        assert_eq!(forecast.entries, 0);
        assert!(forecast.critical.is_empty());
        assert_eq!(forecast.months_detail.len(), 3);
        assert!(forecast.missing.is_some());
    }

    #[test]
    fn cashflow_threshold_averages_the_year_of_history() {
        let f = fixture();
        let year = Period::year(2025).unwrap();
        let forecast = cashflow_forecast(&f.store, year, 6, Currency::EUR).unwrap();
        // Gennaio–dicembre 2025: un anno intero di uscite, 130.000 al mese.
        assert_eq!(forecast.threshold.unwrap().minor(), 130000);
        assert_eq!(forecast.from, date(2026, 1, 1));
        assert_eq!(forecast.months_detail.len(), 6);
        // Un mese senza movimenti mantiene la soglia della storia recente.
        let january =
            cashflow_forecast(&f.store, Period::month(2026, 1).unwrap(), 3, Currency::EUR).unwrap();
        assert!(january.threshold.is_some_and(|money| money.is_positive()));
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
    fn net_worth_report_compares_with_previous_year_end() {
        // Fixture: +1.700,00 € al mese per 12 mesi nel 2025, nessun
        // movimento nel 2026: a metà 2026 il netto è lo stesso di fine 2025.
        let f = fixture();
        let report = net_worth_report(&f.store, date(2026, 6, 30), Currency::EUR).unwrap();
        assert_eq!(report.previous.as_of, date(2025, 12, 31));
        assert_eq!(report.current.liquid.minor(), 2040000);
        assert_eq!(report.previous.liquid.minor(), 2040000);
        assert_eq!(report.current.net.minor(), 2040000);
        assert_eq!(report.net_delta.minor(), 0);
        assert_eq!(report.net_delta_pct, Some(Decimal::ZERO));
        assert_eq!(report.liquid_share, Some(Decimal::from(100)));
        assert_eq!(report.invested_share, Some(Decimal::ZERO));
        assert_eq!(report.other_share, Some(Decimal::ZERO));
    }

    #[test]
    fn net_worth_report_delta_follows_new_movements() {
        let mut f = fixture();
        // Apporto di 5.000,00 € nel marzo 2026: cambia solo la data corrente.
        let entry = JournalEntry::transfer(
            date(2026, 3, 1),
            f.bank,
            f.salary,
            Money::from_minor(500000, Currency::EUR),
            "Apporto",
        )
        .unwrap();
        f.store.insert_entry(&entry).unwrap();
        let report = net_worth_report(&f.store, date(2026, 6, 30), Currency::EUR).unwrap();
        assert_eq!(report.current.liquid.minor(), 2540000);
        assert_eq!(report.previous.liquid.minor(), 2040000);
        assert_eq!(report.net_delta.minor(), 500000);
        assert_eq!(report.liquid_share, Some(Decimal::from(100)));
    }

    #[test]
    fn net_worth_report_is_empty_without_accounts() {
        let store = Store::in_memory(SecretKey::from_bytes([1_u8; 32])).unwrap();
        let report = net_worth_report(&store, date(2026, 12, 31), Currency::EUR).unwrap();
        assert_eq!(report.current.net.minor(), 0);
        assert_eq!(report.previous.net.minor(), 0);
        assert_eq!(report.liquid_share, None);
        assert_eq!(report.invested_share, None);
        assert_eq!(report.other_share, None);
        assert_eq!(report.net_delta.minor(), 0);
        assert_eq!(report.net_delta_pct, None);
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

    /// Formatta una frazione come percentuale a 2 decimali, half-even:
    /// la stessa esposizione che l'API usa per i DTO (ATT-1).
    fn pct_str(value: Option<Decimal>) -> Option<String> {
        value.map(|fraction| {
            (fraction * Decimal::from(100))
                .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointNearestEven)
                .to_string()
        })
    }

    struct ActivityFixture {
        store: Store,
        bank: cifra_domain::AccountId,
        income_account: cifra_domain::AccountId,
        expense_account: cifra_domain::AccountId,
        fatturato: CategoryId,
        materiali: CategoryId,
        servizi: CategoryId,
        utenze: CategoryId,
        casa: CategoryId,
        alimentari: CategoryId,
        tag_id: String,
    }

    fn activity_fixture() -> ActivityFixture {
        let mut store = Store::in_memory(SecretKey::from_bytes([1_u8; 32])).unwrap();
        let bank = Account::new(
            AccountKind::Asset,
            "Conto corrente",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let income_account = Account::new(
            AccountKind::Income,
            "Ricavi",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let expense_account = Account::new(
            AccountKind::Expense,
            "Costi",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&bank).unwrap();
        store.insert_account(&income_account).unwrap();
        store.insert_account(&expense_account).unwrap();

        let fatturato = Category::new(CategoryKind::Income, "Fatturato");
        let materiali = Category::new(CategoryKind::Expense, "Materiali");
        let servizi = Category::new(CategoryKind::Expense, "Servizi professionali");
        let utenze = Category::new(CategoryKind::Expense, "Utenze studio");
        let casa = Category::new(CategoryKind::Expense, "Casa");
        let alimentari = Category::new(CategoryKind::Expense, "Spesa alimentare");
        for category in [
            &fatturato,
            &materiali,
            &servizi,
            &utenze,
            &casa,
            &alimentari,
        ] {
            store.insert_category(category).unwrap();
        }
        let tag_id = store.ensure_tag("attività").unwrap();
        for category in [&fatturato, &materiali, &servizi, &utenze] {
            store.assign_tag(category.id, &tag_id).unwrap();
        }
        ActivityFixture {
            store,
            bank: bank.id,
            income_account: income_account.id,
            expense_account: expense_account.id,
            fatturato: fatturato.id,
            materiali: materiali.id,
            servizi: servizi.id,
            utenze: utenze.id,
            casa: casa.id,
            alimentari: alimentari.id,
            tag_id,
        }
    }

    fn activity_move(
        f: &mut ActivityFixture,
        day: NaiveDate,
        minor: i64,
        category: Option<CategoryId>,
    ) {
        let other = if minor >= 0 {
            f.income_account
        } else {
            f.expense_account
        };
        let mut entry = JournalEntry::transfer(
            day,
            f.bank,
            other,
            Money::from_minor(minor, Currency::EUR),
            "",
        )
        .unwrap();
        entry.postings[1].category_id = category;
        f.store.insert_entry(&entry).unwrap();
    }

    /// Golden A §3.1: novembre 2026 + precedente + trend + fatture + scadenze.
    fn golden_a_fixture() -> ActivityFixture {
        let mut f = activity_fixture();
        let fatturato = f.fatturato;
        let materiali = f.materiali;
        let servizi = f.servizi;
        let casa = f.casa;
        let alimentari = f.alimentari;
        // Trend giugno–settembre 2026 (il golden C li riusa).
        for (month, revenue, costs) in [
            (6, 520000, 190000),
            (7, 560000, 210000),
            (8, 490000, 175000),
            (9, 610000, 240000),
        ] {
            activity_move(&mut f, date(2026, month, 10), revenue, Some(fatturato));
            activity_move(&mut f, date(2026, month, 12), -costs, Some(materiali));
        }
        // Precedente (2–31 ottobre): 2.900 + 2.900 ricavi, 1.100 + 950 costi.
        activity_move(&mut f, date(2026, 10, 5), 290000, Some(fatturato));
        activity_move(&mut f, date(2026, 10, 14), 290000, Some(fatturato));
        activity_move(&mut f, date(2026, 10, 8), -110000, Some(materiali));
        activity_move(&mut f, date(2026, 10, 19), -95000, Some(servizi));
        // Corrente (novembre): ricavi 6.400, costi 2.300.
        activity_move(&mut f, date(2026, 11, 3), 240000, Some(fatturato));
        activity_move(&mut f, date(2026, 11, 12), 185000, Some(fatturato));
        activity_move(&mut f, date(2026, 11, 20), 95000, Some(fatturato));
        activity_move(&mut f, date(2026, 11, 28), 120000, Some(fatturato));
        activity_move(&mut f, date(2026, 11, 2), -78000, Some(materiali));
        activity_move(&mut f, date(2026, 11, 9), -45000, Some(servizi));
        activity_move(&mut f, date(2026, 11, 15), -32000, Some(materiali));
        activity_move(&mut f, date(2026, 11, 22), -60000, Some(servizi));
        activity_move(&mut f, date(2026, 11, 25), -15000, Some(materiali));
        // Esclusi: personale, fuori periodo, senza categoria.
        activity_move(&mut f, date(2026, 11, 1), 320000, Some(casa));
        activity_move(&mut f, date(2026, 11, 1), -95000, Some(casa));
        activity_move(&mut f, date(2026, 11, 18), -42000, Some(alimentari));
        activity_move(&mut f, date(2026, 12, 1), 99900, Some(fatturato));
        activity_move(&mut f, date(2026, 11, 10), 99900, None);
        // Fatture della fixture A.
        let customer = f.store.ensure_customer("Rossi Costruzioni").unwrap();
        let customer_b = f.store.ensure_customer("Studio Bianchi").unwrap();
        let customer_c = f.store.ensure_customer("Verdi Impianti").unwrap();
        let mut paid = cifra_domain::Invoice::new(
            customer,
            "2026-0009",
            "Consulenza",
            date(2026, 10, 1),
            date(2026, 10, 31),
            Money::from_minor(240000, Currency::EUR),
            f.fatturato,
        );
        paid.status = InvoiceStatus::Paid;
        paid.paid_on = Some(date(2026, 11, 3));
        f.store.insert_invoice(&paid).unwrap();
        for (customer_id, number, issued, due, amount) in [
            (
                customer,
                "2026-0011",
                date(2026, 10, 20),
                date(2026, 11, 25),
                185000,
            ),
            (
                customer_b,
                "2026-0012",
                date(2026, 11, 10),
                date(2026, 12, 6),
                72000,
            ),
            (
                customer_c,
                "2026-0013",
                date(2026, 11, 18),
                date(2026, 12, 20),
                124000,
            ),
        ] {
            let invoice = cifra_domain::Invoice::new(
                customer_id,
                number,
                "Lavori",
                issued,
                due,
                Money::from_minor(amount, Currency::EUR),
                f.fatturato,
            );
            f.store.insert_invoice(&invoice).unwrap();
        }
        // Scadenze programmate di attività nella finestra.
        let mut canone = cifra_domain::ScheduledItem::new(
            "Canone studio",
            Money::from_minor(-65000, Currency::EUR),
            date(2026, 12, 1),
            cifra_domain::Cadence::Once,
            f.bank,
        );
        canone.category_id = Some(f.servizi);
        f.store.insert_scheduled(&canone).unwrap();
        let mut bolletta = cifra_domain::ScheduledItem::new(
            "Bolletta studio",
            Money::from_minor(-12000, Currency::EUR),
            date(2026, 12, 9),
            cifra_domain::Cadence::Once,
            f.bank,
        );
        bolletta.category_id = Some(f.utenze);
        f.store.insert_scheduled(&bolletta).unwrap();
        let mut affitto = cifra_domain::ScheduledItem::new(
            "Affitto casa",
            Money::from_minor(-95000, Currency::EUR),
            date(2026, 12, 1),
            cifra_domain::Cadence::Once,
            f.bank,
        );
        affitto.category_id = Some(f.casa);
        f.store.insert_scheduled(&affitto).unwrap();
        f
    }

    #[test]
    fn activity_summary_matches_golden_a() {
        let f = golden_a_fixture();
        let period = Period::month(2026, 11).unwrap();
        let summary =
            activity_summary(&f.store, period, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!summary.empty);
        assert_eq!(summary.totals.revenue.minor(), 640000);
        assert_eq!(summary.totals.costs.minor(), 230000);
        assert_eq!(summary.totals.margin.minor(), 410000);
        assert_eq!(pct_str(summary.totals.margin_pct).as_deref(), Some("64.06"));
        assert_eq!(summary.previous.revenue.minor(), 580000);
        assert_eq!(summary.previous.costs.minor(), 205000);
        assert_eq!(summary.previous.margin.minor(), 375000);
        assert_eq!(
            pct_str(summary.previous.margin_pct).as_deref(),
            Some("64.66")
        );
        assert_eq!(summary.revenue_delta.delta.minor(), 60000);
        assert_eq!(
            pct_str(summary.revenue_delta.delta_pct).as_deref(),
            Some("10.34")
        );
        assert_eq!(summary.costs_delta.delta.minor(), 25000);
        assert_eq!(
            pct_str(summary.costs_delta.delta_pct).as_deref(),
            Some("12.20")
        );
        assert_eq!(summary.margin_delta.delta.minor(), 35000);
        assert_eq!(
            pct_str(summary.margin_delta.delta_pct).as_deref(),
            Some("9.33")
        );
        assert_eq!(pct_str(summary.margin_delta_pp).as_deref(), Some("-0.59"));
        assert_eq!(summary.revenue_by_category.len(), 1);
        assert_eq!(summary.revenue_by_category[0].name, "Fatturato");
        assert_eq!(summary.revenue_by_category[0].total.minor(), 640000);
        assert_eq!(summary.costs_by_category.len(), 2);
        assert_eq!(summary.costs_by_category[0].name, "Materiali");
        assert_eq!(summary.costs_by_category[0].total.minor(), 125000);
        assert_eq!(
            pct_str(Some(summary.costs_by_category[0].share)).as_deref(),
            Some("54.35")
        );
        assert_eq!(summary.costs_by_category[1].name, "Servizi professionali");
        assert_eq!(summary.costs_by_category[1].total.minor(), 105000);
        assert_eq!(
            pct_str(Some(summary.costs_by_category[1].share)).as_deref(),
            Some("45.65")
        );
        assert_eq!(summary.receivables.outstanding.minor(), 381000);
        assert_eq!(summary.receivables.overdue.minor(), 185000);
        assert_eq!(summary.receivables.paid_in_period.minor(), 240000);
        assert_eq!(summary.receivables.open_count, 3);
        assert_eq!(summary.receivables.overdue_count, 1);
        assert_eq!(summary.receivables.paid_count, 1);
        assert_eq!(summary.receivables.excluded_count, 0);
        assert_eq!(summary.receivables.lines.len(), 3);
        let overdue = summary
            .receivables
            .lines
            .iter()
            .find(|line| line.number == "2026-0011")
            .expect("fattura scaduta");
        assert!(overdue.overdue);
        assert_eq!(overdue.days_overdue, 5);
        assert_eq!(summary.upcoming.expected_in.minor(), 196000);
        assert_eq!(summary.upcoming.expected_out.minor(), 77000);
        assert_eq!(summary.upcoming.balance.minor(), 119000);
        assert_eq!(summary.upcoming.entries.len(), 4);
        assert_eq!(summary.upcoming.beyond_count, 0);
        assert_eq!(summary.trend.len(), 6);
        assert_eq!(summary.trend[0].revenue.minor(), 520000);
        assert_eq!(summary.trend[0].costs.minor(), 190000);
        assert_eq!(summary.trend[4].revenue.minor(), 580000);
        assert_eq!(summary.trend[4].costs.minor(), 205000);
        assert_eq!(summary.trend[5].revenue.minor(), 640000);
        assert_eq!(summary.trend[5].margin.minor(), 410000);
        assert_eq!(summary.trend_totals.revenue.minor(), 3400000);
        assert_eq!(summary.trend_totals.costs.minor(), 1250000);
        assert_eq!(summary.trend_totals.margin.minor(), 2150000);
        assert_eq!(summary.average_monthly_margin.minor(), 358333);
        assert_eq!(
            summary.activity_categories,
            vec![
                "Fatturato".to_string(),
                "Materiali".to_string(),
                "Servizi professionali".to_string(),
                "Utenze studio".to_string()
            ]
        );
        assert_eq!(summary.rule, ACTIVITY_RULE);
        assert!(summary
            .missing
            .iter()
            .any(|line| line.contains("Nessun debito verso fornitori")));
        assert!(summary
            .missing
            .iter()
            .any(|line| line.contains("Niente IVA")));
    }

    #[test]
    fn activity_summary_empty_when_nothing_tagged() {
        let f = fixture();
        let period = Period::month(2025, 11).unwrap();
        let summary =
            activity_summary(&f.store, period, date(2025, 11, 30), Currency::EUR).unwrap();
        assert!(summary.empty);
        assert_eq!(summary.totals.revenue.minor(), 0);
        assert_eq!(summary.totals.costs.minor(), 0);
        assert_eq!(summary.totals.margin.minor(), 0);
        assert_eq!(summary.totals.margin_pct, None);
        assert_eq!(summary.receivables.open_count, 0);
        assert_eq!(summary.receivables.outstanding.minor(), 0);
        assert!(summary
            .missing
            .iter()
            .any(|line| line.contains("Nessuna categoria taggata")));
    }

    #[test]
    fn activity_summary_loss_month() {
        let mut f = activity_fixture();
        let fatturato = f.fatturato;
        let materiali = f.materiali;
        let servizi = f.servizi;
        activity_move(&mut f, date(2026, 12, 10), 200000, Some(fatturato));
        activity_move(&mut f, date(2026, 12, 12), -150000, Some(materiali));
        activity_move(&mut f, date(2027, 1, 10), 120000, Some(fatturato));
        activity_move(&mut f, date(2027, 1, 12), -100000, Some(materiali));
        activity_move(&mut f, date(2027, 1, 20), -85000, Some(servizi));
        let period = Period::month(2027, 1).unwrap();
        let summary = activity_summary(&f.store, period, date(2027, 1, 31), Currency::EUR).unwrap();
        assert_eq!(summary.totals.revenue.minor(), 120000);
        assert_eq!(summary.totals.costs.minor(), 185000);
        assert_eq!(summary.totals.margin.minor(), -65000);
        assert_eq!(
            pct_str(summary.totals.margin_pct).as_deref(),
            Some("-54.17")
        );
        assert_eq!(summary.margin_delta.delta.minor(), -115000);
        assert_eq!(
            pct_str(summary.margin_delta.delta_pct).as_deref(),
            Some("-230.00")
        );
        assert_eq!(pct_str(summary.margin_delta_pp).as_deref(), Some("-79.17"));
    }

    #[test]
    fn activity_summary_zero_base_has_no_percentages() {
        let mut f = activity_fixture();
        let materiali = f.materiali;
        activity_move(&mut f, date(2027, 1, 10), -40000, Some(materiali));
        activity_move(&mut f, date(2027, 2, 10), -50000, Some(materiali));
        let period = Period::month(2027, 2).unwrap();
        let summary = activity_summary(&f.store, period, date(2027, 2, 28), Currency::EUR).unwrap();
        assert_eq!(summary.totals.revenue.minor(), 0);
        assert_eq!(summary.totals.margin.minor(), -50000);
        assert_eq!(summary.totals.margin_pct, None);
        assert_eq!(summary.revenue_delta.delta_pct, None);
        assert_eq!(summary.margin_delta_pp, None);
        assert_eq!(summary.costs_delta.delta.minor(), 10000);
        assert_eq!(
            pct_str(summary.costs_delta.delta_pct).as_deref(),
            Some("25.00")
        );
        assert_eq!(
            pct_str(summary.margin_delta.delta_pct).as_deref(),
            Some("-25.00")
        );
    }

    #[test]
    fn activity_summary_untagging_zeroes_the_contribution() {
        let mut f = golden_a_fixture();
        f.store.unassign_tag(f.fatturato, &f.tag_id).unwrap();
        let period = Period::month(2026, 11).unwrap();
        let summary =
            activity_summary(&f.store, period, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(summary.totals.revenue.minor(), 0);
        assert_eq!(summary.totals.costs.minor(), 230000);
        assert_eq!(summary.receivables.open_count, 0);
        assert_eq!(summary.receivables.excluded_count, 3);
    }

    #[test]
    fn activity_summary_excludes_invoice_in_personal_category() {
        let mut f = golden_a_fixture();
        let customer = f.store.ensure_customer("Idraulico Rossi").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2026-0099",
            "Riparazione",
            date(2026, 11, 5),
            date(2026, 12, 10),
            Money::from_minor(99900, Currency::EUR),
            f.casa,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let period = Period::month(2026, 11).unwrap();
        let summary =
            activity_summary(&f.store, period, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(summary.receivables.outstanding.minor(), 381000);
        assert_eq!(summary.receivables.excluded_count, 1);
        assert_eq!(summary.upcoming.expected_in.minor(), 196000);
        assert!(!summary
            .upcoming
            .entries
            .iter()
            .any(|entry| entry.amount.minor() == 99900));
    }

    #[test]
    fn activity_summary_expands_recurring_schedule() {
        let mut f = activity_fixture();
        let servizi = f.servizi;
        let bank = f.bank;
        let mut weekly = cifra_domain::ScheduledItem::new(
            "Pulizie studio",
            Money::from_minor(-10000, Currency::EUR),
            date(2026, 12, 2),
            cifra_domain::Cadence::Weekly,
            bank,
        );
        weekly.category_id = Some(servizi);
        f.store.insert_scheduled(&weekly).unwrap();
        let period = Period::month(2026, 11).unwrap();
        let summary =
            activity_summary(&f.store, period, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(summary.upcoming.expected_out.minor(), 50000);
        assert_eq!(summary.upcoming.entries.len(), 5);
        assert_eq!(summary.upcoming.beyond_count, 0);
    }

    #[test]
    fn activity_summary_counts_beyond_window() {
        let mut f = golden_a_fixture();
        let fatturato = f.fatturato;
        let servizi = f.servizi;
        let bank = f.bank;
        let customer = f.store.ensure_customer("Cliente Lontano").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2027-0001",
            "Lavori futuri",
            date(2026, 11, 20),
            date(2027, 2, 1),
            Money::from_minor(500000, Currency::EUR),
            fatturato,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let mut yearly = cifra_domain::ScheduledItem::new(
            "Assicurazione studio",
            Money::from_minor(-30000, Currency::EUR),
            date(2027, 1, 15),
            cifra_domain::Cadence::Once,
            bank,
        );
        yearly.category_id = Some(servizi);
        f.store.insert_scheduled(&yearly).unwrap();
        let period = Period::month(2026, 11).unwrap();
        let summary =
            activity_summary(&f.store, period, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(summary.upcoming.beyond_count, 2);
        assert_eq!(summary.upcoming.expected_in.minor(), 196000);
    }

    /// Golden A §15.2: 7 documenti, `as_of` 2026-11-30.
    fn documents_golden_a_fixture() -> ActivityFixture {
        let mut f = activity_fixture();
        let fatturato = f.fatturato;
        let casa = f.casa;
        let customer = f.store.ensure_customer("Rossi Costruzioni").unwrap();
        let customer_b = f.store.ensure_customer("Studio Bianchi").unwrap();
        let customer_c = f.store.ensure_customer("Verdi Impianti").unwrap();
        let customer_d = f.store.ensure_customer("Ditta Azzurra").unwrap();
        let customer_e = f.store.ensure_customer("Vendita usato").unwrap();
        for (customer_id, number, issued, due, amount, paid_on, category) in [
            (
                customer,
                "2026-0008",
                date(2026, 9, 20),
                date(2026, 10, 10),
                150000,
                Some(date(2026, 10, 15)),
                fatturato,
            ),
            (
                customer,
                "2026-0009",
                date(2026, 10, 1),
                date(2026, 10, 31),
                240000,
                Some(date(2026, 11, 3)),
                fatturato,
            ),
            (
                customer,
                "2026-0011",
                date(2026, 10, 20),
                date(2026, 11, 25),
                185000,
                None,
                fatturato,
            ),
            (
                customer_b,
                "2026-0012",
                date(2026, 11, 10),
                date(2026, 12, 6),
                72000,
                None,
                fatturato,
            ),
            (
                customer_c,
                "2026-0013",
                date(2026, 11, 18),
                date(2026, 12, 20),
                124000,
                None,
                fatturato,
            ),
            (
                customer_d,
                "2026-0014",
                date(2026, 11, 20),
                date(2027, 1, 15),
                98000,
                None,
                fatturato,
            ),
            (
                customer_e,
                "2026-0015",
                date(2026, 11, 5),
                date(2026, 12, 10),
                50000,
                None,
                casa,
            ),
        ] {
            let mut invoice = cifra_domain::Invoice::new(
                customer_id,
                number,
                "Lavori",
                issued,
                due,
                Money::from_minor(amount, Currency::EUR),
                category,
            );
            if let Some(paid_on) = paid_on {
                invoice.status = InvoiceStatus::Paid;
                invoice.paid_on = Some(paid_on);
            }
            f.store.insert_invoice(&invoice).unwrap();
        }
        f
    }

    #[test]
    fn documents_overview_matches_golden_a() {
        let f = documents_golden_a_fixture();
        let overview = documents_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!overview.empty);
        assert_eq!(overview.totals.issued.minor(), 919000);
        assert_eq!(overview.totals.paid.minor(), 390000);
        assert_eq!(overview.totals.outstanding.minor(), 529000);
        assert_eq!(overview.totals.overdue.minor(), 185000);
        assert_eq!(overview.totals.due_30.minor(), 246000);
        assert_eq!(overview.totals.beyond_30.minor(), 98000);
        assert_eq!(overview.totals.count_total, 7);
        assert_eq!(overview.totals.count_open, 5);
        assert_eq!(overview.totals.count_overdue, 1);
        assert_eq!(overview.totals.count_paid, 2);
        assert_eq!(overview.totals.count_due_30, 3);
        assert_eq!(overview.totals.count_beyond_30, 1);
        // Identità: emesso = incassato + aperto; aperto = scaduto + in30 + oltre.
        assert_eq!(
            overview.totals.issued.minor(),
            overview.totals.paid.minor() + overview.totals.outstanding.minor()
        );
        assert_eq!(
            overview.totals.outstanding.minor(),
            overview.totals.overdue.minor()
                + overview.totals.due_30.minor()
                + overview.totals.beyond_30.minor()
        );
        // Subtotali di attività (E1): il documento personale è nel registro
        // ma fuori dai subtotali.
        assert_eq!(overview.activity_totals.issued.minor(), 869000);
        assert_eq!(overview.activity_totals.paid.minor(), 390000);
        assert_eq!(overview.activity_totals.outstanding.minor(), 479000);
        assert_eq!(overview.activity_totals.overdue.minor(), 185000);
        assert_eq!(overview.activity_totals.due_30.minor(), 196000);
        assert_eq!(overview.activity_totals.beyond_30.minor(), 98000);
        assert_eq!(
            overview.activity_totals.issued.minor(),
            overview.activity_totals.paid.minor() + overview.activity_totals.outstanding.minor()
        );
        // Mese di novembre: 4 emesse, 1 incassata (lo stesso denaro dei
        // ricavi di ATT-1, non si somma).
        assert_eq!(overview.month.issued.minor(), 344000);
        assert_eq!(overview.month.issued_count, 4);
        assert_eq!(overview.month.collected.minor(), 240000);
        assert_eq!(overview.month.collected_count, 1);
        // Righe: stato derivato e giorni di ritardo.
        assert_eq!(overview.lines.len(), 7);
        let line = |number: &str| {
            overview
                .lines
                .iter()
                .find(|line| line.number == number)
                .unwrap()
        };
        assert_eq!(line("2026-0011").status, DocumentStatus::Overdue);
        assert_eq!(line("2026-0011").days_overdue, 5);
        assert!(line("2026-0011").overdue);
        assert_eq!(line("2026-0011").paid_amount.minor(), 0);
        assert_eq!(line("2026-0011").residual.minor(), 185000);
        assert_eq!(line("2026-0009").status, DocumentStatus::Paid);
        assert_eq!(line("2026-0009").days_overdue, 0);
        assert_eq!(line("2026-0009").paid_amount.minor(), 240000);
        assert_eq!(line("2026-0009").residual.minor(), 0);
        assert_eq!(line("2026-0012").status, DocumentStatus::Open);
        assert_eq!(overview.rule, DOCUMENTS_RULE);
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessuna fattura ricevuta")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessun preventivo")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Niente IVA")));
    }

    #[test]
    fn documents_overview_personal_document_is_listed_but_not_in_activity_subtotals() {
        let f = documents_golden_a_fixture();
        let overview = documents_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        let personal = overview
            .lines
            .iter()
            .find(|line| line.number == "2026-0015")
            .unwrap();
        assert!(!personal.activity);
        assert_eq!(personal.amount.minor(), 50000);
        assert_eq!(
            overview.totals.issued.minor() - overview.activity_totals.issued.minor(),
            50000
        );
    }

    #[test]
    fn documents_overview_excludes_invoice_issued_after_as_of() {
        let mut f = documents_golden_a_fixture();
        let customer = f.store.ensure_customer("Cliente Futuro").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2026-0016",
            "Lavori futuri",
            date(2026, 12, 5),
            date(2026, 12, 20),
            Money::from_minor(99900, Currency::EUR),
            f.fatturato,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let overview = documents_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.totals.issued.minor(), 919000);
        assert_eq!(overview.totals.outstanding.minor(), 529000);
        assert_eq!(overview.totals.due_30.minor(), 246000);
        assert_eq!(overview.month.issued.minor(), 344000);
        assert!(!overview.lines.iter().any(|line| line.number == "2026-0016"));
    }

    #[test]
    fn documents_overview_boundary_due_on_as_of_is_due_within_30_days() {
        // Correzione al checkout della preparazione §2.2 punto 4 e §3.5 E2:
        // la finestra è chiusa ad `as_of`, altrimenti una fattura con
        // scadenza esattamente ad `as_of` non starebbe in nessuna partizione
        // e l'identità di copertura fallirebbe.
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Cliente").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2026-0030",
            "Lavori",
            date(2026, 11, 10),
            date(2026, 11, 30),
            Money::from_minor(100000, Currency::EUR),
            f.fatturato,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let overview = documents_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.totals.overdue.minor(), 0);
        assert_eq!(overview.totals.due_30.minor(), 100000);
        assert_eq!(overview.totals.count_due_30, 1);
        assert_eq!(overview.totals.beyond_30.minor(), 0);
        assert_eq!(
            overview.totals.outstanding.minor(),
            overview.totals.overdue.minor()
                + overview.totals.due_30.minor()
                + overview.totals.beyond_30.minor()
        );
        let line = &overview.lines[0];
        assert_eq!(line.status, DocumentStatus::Open);
        assert!(!line.overdue);
        assert_eq!(line.days_overdue, 0);
    }

    #[test]
    fn documents_overview_boundaries_cover_the_whole_residual() {
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Cliente").unwrap();
        for (number, due, amount) in [
            ("2026-0031", date(2026, 11, 29), 10000),
            ("2026-0032", date(2026, 12, 30), 20000),
            ("2026-0033", date(2026, 12, 31), 30000),
        ] {
            let invoice = cifra_domain::Invoice::new(
                customer,
                number,
                "Lavori",
                date(2026, 11, 10),
                due,
                Money::from_minor(amount, Currency::EUR),
                f.fatturato,
            );
            f.store.insert_invoice(&invoice).unwrap();
        }
        let overview = documents_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.totals.overdue.minor(), 10000);
        assert_eq!(overview.totals.due_30.minor(), 20000);
        assert_eq!(overview.totals.beyond_30.minor(), 30000);
        assert_eq!(overview.totals.outstanding.minor(), 60000);
    }

    #[test]
    fn documents_overview_empty_when_no_documents() {
        let f = activity_fixture();
        let overview = documents_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(overview.empty);
        assert_eq!(overview.totals.issued.minor(), 0);
        assert_eq!(overview.totals.outstanding.minor(), 0);
        assert_eq!(overview.lines.len(), 0);
        assert_eq!(overview.month.issued.minor(), 0);
        assert_eq!(overview.month.collected.minor(), 0);
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessun documento emesso")));
    }

    #[test]
    fn counterparties_overview_matches_golden_a() {
        let mut f = documents_golden_a_fixture();
        // Cliente in anagrafica senza documenti (E1): è in griglia ma non
        // cambia nessun totale.
        f.store.ensure_customer("Studio Neri").unwrap();
        let overview =
            counterparties_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!overview.empty);
        assert_eq!(overview.count_customers, 6);
        assert_eq!(overview.count_with_documents, 5);
        assert_eq!(overview.count_with_open, 5);
        assert_eq!(overview.count_overdue, 1);
        // Totali del lato clienti: stessi valori di ATT-2 (raccordo E5).
        assert_eq!(overview.totals.issued.minor(), 919000);
        assert_eq!(overview.totals.paid.minor(), 390000);
        assert_eq!(overview.totals.outstanding.minor(), 529000);
        assert_eq!(overview.totals.overdue.minor(), 185000);
        assert_eq!(overview.totals.due_30.minor(), 246000);
        assert_eq!(overview.totals.beyond_30.minor(), 98000);
        assert_eq!(overview.totals.count_total, 7);
        assert_eq!(overview.totals.count_open, 5);
        assert_eq!(overview.totals.count_overdue, 1);
        assert_eq!(overview.totals.count_paid, 2);
        assert_eq!(overview.totals.count_due_30, 3);
        assert_eq!(overview.totals.count_beyond_30, 1);
        assert_eq!(overview.activity_totals.issued.minor(), 869000);
        assert_eq!(overview.activity_totals.outstanding.minor(), 479000);
        assert_eq!(overview.activity_totals.due_30.minor(), 196000);
        assert_eq!(overview.month.issued.minor(), 344000);
        assert_eq!(overview.month.issued_count, 4);
        assert_eq!(overview.month.collected.minor(), 240000);
        assert_eq!(overview.month.collected_count, 1);
        // Lato fornitori: tutto zero in v1, dichiarato in `missing`.
        assert_eq!(overview.suppliers.issued.minor(), 0);
        assert_eq!(overview.suppliers.outstanding.minor(), 0);
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessun fornitore registrato")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessuna fattura ricevuta registrata")));
        // Righe ordinate per nome (ordine di `store.customers()`).
        let names: Vec<&str> = overview.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Ditta Azzurra",
                "Rossi Costruzioni",
                "Studio Bianchi",
                "Studio Neri",
                "Vendita usato",
                "Verdi Impianti",
            ]
        );
        // Raccordo E5: la somma delle righe è il totale del lato.
        assert_eq!(
            overview
                .rows
                .iter()
                .map(|row| row.issued.minor())
                .sum::<i64>(),
            overview.totals.issued.minor()
        );
        assert_eq!(
            overview
                .rows
                .iter()
                .map(|row| row.outstanding.minor())
                .sum::<i64>(),
            overview.totals.outstanding.minor()
        );
        assert_eq!(
            overview
                .rows
                .iter()
                .map(|row| row.overdue.minor())
                .sum::<i64>(),
            overview.totals.overdue.minor()
        );
        let rossi = overview
            .rows
            .iter()
            .find(|row| row.name == "Rossi Costruzioni")
            .unwrap();
        assert_eq!(rossi.count, 3);
        assert_eq!(rossi.count_paid, 2);
        assert_eq!(rossi.count_open, 1);
        assert_eq!(rossi.count_overdue, 1);
        assert_eq!(rossi.issued.minor(), 575000);
        assert_eq!(rossi.paid.minor(), 390000);
        assert_eq!(rossi.outstanding.minor(), 185000);
        assert_eq!(rossi.overdue.minor(), 185000);
        assert_eq!(rossi.due_30.minor(), 0);
        assert_eq!(rossi.beyond_30.minor(), 0);
        assert_eq!(rossi.share_outstanding, Some(Decimal::new(3497, 2)));
        assert_eq!(rossi.last_issued, Some(date(2026, 10, 20)));
        assert_eq!(rossi.max_days_overdue, 5);
        assert!(rossi.activity);
        assert_eq!(rossi.history.len(), 3);
        // Lo storico è lo stesso di `DocumentLine`: la pagata 2026-0009 ha
        // `entry_id` assente in fixture (nessuna scrittura collegata), la
        // scaduta 2026-0011 è aperta con residuo intero.
        let scaduta = rossi
            .history
            .iter()
            .find(|line| line.number == "2026-0011")
            .unwrap();
        assert_eq!(scaduta.status, DocumentStatus::Overdue);
        assert_eq!(scaduta.residual.minor(), 185000);
        let bianchi = overview
            .rows
            .iter()
            .find(|row| row.name == "Studio Bianchi")
            .unwrap();
        assert_eq!(bianchi.outstanding.minor(), 72000);
        assert_eq!(bianchi.due_30.minor(), 72000);
        assert_eq!(bianchi.share_outstanding, Some(Decimal::new(1361, 2)));
        assert_eq!(bianchi.last_issued, Some(date(2026, 11, 10)));
        assert_eq!(bianchi.max_days_overdue, 0);
        let verdi = overview
            .rows
            .iter()
            .find(|row| row.name == "Verdi Impianti")
            .unwrap();
        assert_eq!(verdi.outstanding.minor(), 124000);
        assert_eq!(verdi.share_outstanding, Some(Decimal::new(2344, 2)));
        let azzurra = overview
            .rows
            .iter()
            .find(|row| row.name == "Ditta Azzurra")
            .unwrap();
        assert_eq!(azzurra.beyond_30.minor(), 98000);
        assert_eq!(azzurra.share_outstanding, Some(Decimal::new(1853, 2)));
        let privato = overview
            .rows
            .iter()
            .find(|row| row.name == "Vendita usato")
            .unwrap();
        assert_eq!(privato.outstanding.minor(), 50000);
        assert!(!privato.activity);
        assert_eq!(privato.share_outstanding, Some(Decimal::new(945, 2)));
        let neri = overview
            .rows
            .iter()
            .find(|row| row.name == "Studio Neri")
            .unwrap();
        assert_eq!(neri.count, 0);
        assert_eq!(neri.issued.minor(), 0);
        assert_eq!(neri.outstanding.minor(), 0);
        // Riga a zero con totale > 0: quota 0,00 %, non assente.
        assert_eq!(neri.share_outstanding, Some(Decimal::new(0, 2)));
        assert_eq!(neri.last_issued, None);
        assert!(neri.history.is_empty());
        // Le quote sommano al 100,00 %.
        let shares: Decimal = overview
            .rows
            .iter()
            .filter_map(|row| row.share_outstanding)
            .sum();
        assert_eq!(shares, Decimal::new(10000, 2));
    }

    #[test]
    fn counterparties_overview_empty_when_no_customers() {
        let f = activity_fixture();
        let overview =
            counterparties_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(overview.empty);
        assert_eq!(overview.rows.len(), 0);
        assert_eq!(overview.count_customers, 0);
        assert_eq!(overview.totals.issued.minor(), 0);
        assert_eq!(overview.totals.outstanding.minor(), 0);
        assert_eq!(overview.month.issued.minor(), 0);
        assert_eq!(overview.month.collected.minor(), 0);
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessuna controparte in anagrafica")));
    }

    #[test]
    fn counterparties_overview_zero_document_customer_does_not_change_totals() {
        let mut f = activity_fixture();
        f.store.ensure_customer("Studio Neri").unwrap();
        let overview =
            counterparties_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        // Anagrafica non vuota, ma nessun documento: `empty = false`.
        assert!(!overview.empty);
        assert_eq!(overview.rows.len(), 1);
        assert_eq!(overview.totals.issued.minor(), 0);
        assert_eq!(overview.totals.outstanding.minor(), 0);
        // Residuo totale zero: quota assente, non 0 %.
        assert_eq!(overview.rows[0].share_outstanding, None);
    }

    #[test]
    fn counterparties_overview_excludes_invoice_issued_after_as_of() {
        let mut f = documents_golden_a_fixture();
        let rossi = f.store.ensure_customer("Rossi Costruzioni").unwrap();
        f.store
            .insert_invoice(&cifra_domain::Invoice::new(
                rossi,
                "2026-0016",
                "Lavori",
                date(2026, 12, 5),
                date(2027, 1, 4),
                Money::from_minor(99900, Currency::EUR),
                f.fatturato,
            ))
            .unwrap();
        let overview =
            counterparties_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.totals.issued.minor(), 919000);
        assert_eq!(overview.totals.outstanding.minor(), 529000);
        assert_eq!(overview.totals.due_30.minor(), 246000);
        let rossi = overview
            .rows
            .iter()
            .find(|row| row.name == "Rossi Costruzioni")
            .unwrap();
        assert_eq!(rossi.issued.minor(), 575000);
        assert_eq!(rossi.count, 3);
    }

    #[test]
    fn counterparties_overview_boundary_due_on_as_of_is_due_within_30_days() {
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Rossi Costruzioni").unwrap();
        // Scadenza ad `as_of`: non scaduta, in finestra chiusa.
        // Scadenza ad `as_of + 30`: in finestra. `as_of + 31`: oltre.
        for (number, due, amount) in [
            ("2026-0100", date(2026, 11, 30), 10000),
            ("2026-0101", date(2026, 12, 30), 20000),
            ("2026-0102", date(2026, 12, 31), 30000),
        ] {
            f.store
                .insert_invoice(&cifra_domain::Invoice::new(
                    customer,
                    number,
                    "Lavori",
                    date(2026, 11, 1),
                    due,
                    Money::from_minor(amount, Currency::EUR),
                    f.fatturato,
                ))
                .unwrap();
        }
        let overview =
            counterparties_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.totals.overdue.minor(), 0);
        assert_eq!(overview.totals.due_30.minor(), 30000);
        assert_eq!(overview.totals.beyond_30.minor(), 30000);
        assert_eq!(overview.totals.outstanding.minor(), 60000);
        let row = &overview.rows[0];
        assert_eq!(row.overdue.minor(), 0);
        assert_eq!(row.due_30.minor(), 30000);
        assert_eq!(row.beyond_30.minor(), 30000);
        assert_eq!(row.max_days_overdue, 0);
    }

    #[test]
    fn counterparties_overview_multicurrency_converts_at_issue_date() {
        // Golden D1 (modello proposto, qui verificato sul dominio attuale):
        // 1.000,00 USD a tasso fisso di fixture 0,92 = 920,00 €.
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Global Parts LLC").unwrap();
        f.store
            .upsert_fx(&cifra_domain::FxPoint {
                on: date(2026, 11, 12),
                base: Currency::USD,
                quote: Currency::EUR,
                value: Decimal::new(92, 2),
                source: "fixture".into(),
            })
            .unwrap();
        f.store
            .insert_invoice(&cifra_domain::Invoice::new(
                customer,
                "2026-0200",
                "Componenti",
                date(2026, 11, 12),
                date(2026, 12, 10),
                Money::from_minor(100000, Currency::USD),
                f.fatturato,
            ))
            .unwrap();
        f.store
            .insert_invoice(&cifra_domain::Invoice::new(
                customer,
                "2026-0201",
                "Componenti",
                date(2026, 11, 15),
                date(2027, 1, 20),
                Money::from_minor(50000, Currency::EUR),
                f.fatturato,
            ))
            .unwrap();
        let overview =
            counterparties_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.totals.issued.minor(), 142000);
        assert_eq!(overview.totals.outstanding.minor(), 142000);
        assert_eq!(overview.totals.due_30.minor(), 92000);
        assert_eq!(overview.totals.beyond_30.minor(), 50000);
        let row = &overview.rows[0];
        assert_eq!(row.issued.minor(), 142000);
        assert_eq!(row.due_30.minor(), 92000);
        assert_eq!(row.beyond_30.minor(), 50000);
        assert_eq!(row.share_outstanding, Some(Decimal::new(10000, 2)));
    }

    #[test]
    fn open_items_overview_matches_golden_a() {
        let f = documents_golden_a_fixture();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(!overview.empty);
        assert_eq!(overview.receivable.issued.minor(), 919000);
        assert_eq!(overview.receivable.paid.minor(), 390000);
        assert_eq!(overview.receivable.outstanding.minor(), 529000);
        assert_eq!(overview.receivable.overdue.minor(), 185000);
        assert_eq!(overview.receivable.due_30.minor(), 246000);
        assert_eq!(overview.receivable.beyond_30.minor(), 98000);
        assert_eq!(overview.receivable.count_total, 7);
        assert_eq!(overview.receivable.count_open, 5);
        assert_eq!(overview.receivable.count_overdue, 1);
        assert_eq!(overview.receivable.count_paid, 2);
        assert_eq!(overview.receivable.count_due_30, 3);
        assert_eq!(overview.receivable.count_beyond_30, 1);
        // Identità: emesso = incassato + aperto; aperto = scaduto + in30 + oltre.
        assert_eq!(
            overview.receivable.issued.minor(),
            overview.receivable.paid.minor() + overview.receivable.outstanding.minor()
        );
        assert_eq!(
            overview.receivable.outstanding.minor(),
            overview.receivable.overdue.minor()
                + overview.receivable.due_30.minor()
                + overview.receivable.beyond_30.minor()
        );
        // Subtotali di attività (E1): il documento personale è nel registro
        // ma fuori dai subtotali.
        assert_eq!(overview.activity_receivable.issued.minor(), 869000);
        assert_eq!(overview.activity_receivable.paid.minor(), 390000);
        assert_eq!(overview.activity_receivable.outstanding.minor(), 479000);
        assert_eq!(overview.activity_receivable.overdue.minor(), 185000);
        assert_eq!(overview.activity_receivable.due_30.minor(), 196000);
        assert_eq!(overview.activity_receivable.beyond_30.minor(), 98000);
        // Lato «da pagare»: tutto zero in v1 (E2).
        assert_eq!(overview.payable.issued.minor(), 0);
        assert_eq!(overview.payable.outstanding.minor(), 0);
        assert!(overview.payable_ranking.is_empty());
        // Mese di novembre: 4 emesse, 1 incassata.
        assert_eq!(overview.month.issued.minor(), 344000);
        assert_eq!(overview.month.issued_count, 4);
        assert_eq!(overview.month.collected.minor(), 240000);
        assert_eq!(overview.month.collected_count, 1);
        // Graduatoria: residuo decrescente, una riga per partita.
        assert_eq!(overview.ranking.len(), 5);
        let numbers: Vec<&str> = overview
            .ranking
            .iter()
            .map(|row| row.number.as_str())
            .collect();
        assert_eq!(
            numbers,
            [
                "2026-0011",
                "2026-0013",
                "2026-0014",
                "2026-0012",
                "2026-0015"
            ]
        );
        let shares: Vec<Option<Decimal>> = overview
            .ranking
            .iter()
            .map(|row| row.share_outstanding)
            .collect();
        assert_eq!(
            shares,
            [
                Some(Decimal::new(3497, 2)),
                Some(Decimal::new(2344, 2)),
                Some(Decimal::new(1853, 2)),
                Some(Decimal::new(1361, 2)),
                Some(Decimal::new(945, 2)),
            ]
        );
        let first = &overview.ranking[0];
        assert_eq!(first.counterparty, "Rossi Costruzioni");
        assert_eq!(first.status, DocumentStatus::Overdue);
        assert!(first.overdue);
        assert_eq!(first.days_overdue, 5);
        assert_eq!(first.days_to_due, -5);
        assert_eq!(first.residual.minor(), 185000);
        assert_eq!(first.paid_amount.minor(), 0);
        assert_eq!(first.entry_id, None);
        assert_eq!(first.account_id, None);
        assert!(first.activity);
        let second = &overview.ranking[1];
        assert_eq!(second.status, DocumentStatus::Open);
        assert_eq!(second.days_to_due, 20);
        assert!(!second.overdue);
        let last = &overview.ranking[4];
        assert!(!last.activity);
        assert_eq!(last.days_to_due, 10);
        // Scadenzario: una riga per data, somma = residuo del lato.
        assert_eq!(overview.schedule.len(), 5);
        let dates: Vec<NaiveDate> = overview.schedule.iter().map(|day| day.date).collect();
        assert_eq!(
            dates,
            [
                date(2026, 11, 25),
                date(2026, 12, 6),
                date(2026, 12, 10),
                date(2026, 12, 20),
                date(2027, 1, 15),
            ]
        );
        assert!(overview.schedule[0].overdue);
        assert!(!overview.schedule[1].overdue);
        let schedule_sum: i64 = overview
            .schedule
            .iter()
            .map(|day| day.receivable.minor())
            .sum();
        assert_eq!(schedule_sum, 529000);
        for day in &overview.schedule {
            assert_eq!(day.payable.minor(), 0);
            assert_eq!(day.count_payable, 0);
            assert_eq!(day.count_receivable, 1);
        }
        assert_eq!(overview.schedule[0].receivable.minor(), 185000);
        assert_eq!(overview.schedule[4].receivable.minor(), 98000);
        // Partite chiuse nel mese: solo la 2026-0009 (pagata il 03/11; la
        // 2026-0008 è stata pagata in ottobre).
        assert_eq!(overview.closed_month.len(), 1);
        let closed = &overview.closed_month[0];
        assert_eq!(closed.number, "2026-0009");
        assert_eq!(closed.status, DocumentStatus::Paid);
        assert_eq!(closed.paid_on, Some(date(2026, 11, 3)));
        assert_eq!(closed.amount.minor(), 240000);
        assert_eq!(closed.residual.minor(), 0);
        assert_eq!(closed.share_outstanding, None);
        assert_eq!(closed.entry_id, None);
        assert_eq!(closed.account_id, None);
        // Debitori e residuo medio per partita aperta.
        assert_eq!(overview.count_debtors, 5);
        assert_eq!(
            overview.average_outstanding.map(|money| money.minor()),
            Some(105800)
        );
        assert_eq!(overview.rule, OPEN_ITEMS_RULE);
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessun fornitore")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessuna fattura ricevuta")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("non documentale")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("pagamenti parziali")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("voci programmate")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Niente IVA")));
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("beneficiario")));
    }

    #[test]
    fn open_items_overview_empty_on_store_without_invoices() {
        let f = activity_fixture();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert!(overview.empty);
        assert_eq!(overview.receivable.issued.minor(), 0);
        assert_eq!(overview.receivable.outstanding.minor(), 0);
        assert_eq!(overview.payable.outstanding.minor(), 0);
        assert!(overview.ranking.is_empty());
        assert!(overview.schedule.is_empty());
        assert!(overview.closed_month.is_empty());
        assert_eq!(overview.count_debtors, 0);
        assert_eq!(overview.average_outstanding, None);
        assert!(overview
            .missing
            .iter()
            .any(|line| line.contains("Nessuna partita aperta")));
    }

    #[test]
    fn open_items_overview_excludes_invoice_issued_after_as_of() {
        let mut f = documents_golden_a_fixture();
        let customer = f.store.ensure_customer("Cliente Futuro").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2026-0016",
            "Lavori futuri",
            date(2026, 12, 5),
            date(2026, 12, 20),
            Money::from_minor(99900, Currency::EUR),
            f.fatturato,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.receivable.issued.minor(), 919000);
        assert_eq!(overview.receivable.outstanding.minor(), 529000);
        assert_eq!(overview.receivable.due_30.minor(), 246000);
        assert_eq!(overview.month.issued.minor(), 344000);
        assert_eq!(overview.ranking.len(), 5);
        assert_eq!(overview.schedule.len(), 5);
        assert!(!overview.ranking.iter().any(|row| row.number == "2026-0016"));
    }

    #[test]
    fn open_items_overview_boundary_due_on_as_of_is_due_within_30_days() {
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Cliente").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2026-0030",
            "Lavori",
            date(2026, 11, 10),
            date(2026, 11, 30),
            Money::from_minor(100000, Currency::EUR),
            f.fatturato,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.receivable.overdue.minor(), 0);
        assert_eq!(overview.receivable.due_30.minor(), 100000);
        assert_eq!(overview.receivable.beyond_30.minor(), 0);
        assert_eq!(overview.ranking.len(), 1);
        assert_eq!(overview.ranking[0].status, DocumentStatus::Open);
        assert!(!overview.ranking[0].overdue);
        assert_eq!(overview.ranking[0].days_to_due, 0);
        assert_eq!(overview.schedule.len(), 1);
        assert!(!overview.schedule[0].overdue);
    }

    #[test]
    fn open_items_overview_boundary_due_on_as_of_plus_31_is_beyond() {
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Cliente").unwrap();
        let invoice = cifra_domain::Invoice::new(
            customer,
            "2026-0031",
            "Lavori",
            date(2026, 11, 10),
            date(2026, 12, 31),
            Money::from_minor(100000, Currency::EUR),
            f.fatturato,
        );
        f.store.insert_invoice(&invoice).unwrap();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.receivable.overdue.minor(), 0);
        assert_eq!(overview.receivable.due_30.minor(), 0);
        assert_eq!(overview.receivable.beyond_30.minor(), 100000);
        assert_eq!(overview.ranking[0].days_to_due, 31);
    }

    #[test]
    fn open_items_overview_ranking_tie_breaks_by_due_date_then_number() {
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Cliente").unwrap();
        for (number, due) in [
            ("2026-0002", date(2026, 12, 10)),
            ("2026-0001", date(2026, 12, 6)),
            ("2026-0003", date(2026, 12, 6)),
        ] {
            f.store
                .insert_invoice(&cifra_domain::Invoice::new(
                    customer,
                    number,
                    "Lavori",
                    date(2026, 11, 1),
                    due,
                    Money::from_minor(100000, Currency::EUR),
                    f.fatturato,
                ))
                .unwrap();
        }
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        let numbers: Vec<&str> = overview
            .ranking
            .iter()
            .map(|row| row.number.as_str())
            .collect();
        // Stesso residuo: prima la scadenza più vicina, poi il numero.
        assert_eq!(numbers, ["2026-0001", "2026-0003", "2026-0002"]);
        assert_eq!(overview.receivable.outstanding.minor(), 300000);
        // L'ordinamento non cambia i totali.
        assert_eq!(
            overview
                .schedule
                .iter()
                .map(|day| day.receivable.minor())
                .sum::<i64>(),
            300000
        );
    }

    #[test]
    fn open_items_overview_counterparty_without_documents_is_absent() {
        let mut f = documents_golden_a_fixture();
        f.store.ensure_customer("Studio Neri").unwrap();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.ranking.len(), 5);
        assert_eq!(overview.count_debtors, 5);
        assert!(!overview
            .ranking
            .iter()
            .any(|row| row.counterparty == "Studio Neri"));
        assert_eq!(overview.receivable.outstanding.minor(), 529000);
    }

    #[test]
    fn open_items_overview_closed_month_links_entry_and_account() {
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Rossi Costruzioni").unwrap();
        let entry = JournalEntry::transfer(
            date(2026, 11, 3),
            f.bank,
            f.income_account,
            Money::from_minor(240000, Currency::EUR),
            "Incasso fattura 2026-0009",
        )
        .unwrap();
        f.store.insert_entry(&entry).unwrap();
        let mut paid = cifra_domain::Invoice::new(
            customer,
            "2026-0009",
            "Consulenza",
            date(2026, 10, 1),
            date(2026, 10, 31),
            Money::from_minor(240000, Currency::EUR),
            f.fatturato,
        );
        paid.status = InvoiceStatus::Paid;
        paid.paid_on = Some(date(2026, 11, 3));
        paid.entry_id = Some(entry.id);
        f.store.insert_invoice(&paid).unwrap();
        let open = cifra_domain::Invoice::new(
            customer,
            "2026-0011",
            "Lavori",
            date(2026, 10, 20),
            date(2026, 11, 25),
            Money::from_minor(185000, Currency::EUR),
            f.fatturato,
        );
        f.store.insert_invoice(&open).unwrap();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.closed_month.len(), 1);
        assert_eq!(overview.closed_month[0].entry_id, Some(entry.id));
        assert_eq!(overview.closed_month[0].account_id, Some(f.bank));
        assert_eq!(overview.ranking.len(), 1);
        assert_eq!(overview.ranking[0].entry_id, None);
        assert_eq!(overview.ranking[0].account_id, None);
    }

    #[test]
    fn open_items_overview_average_outstanding_rounds_half_even() {
        // 7 centesimi su 2 partite: 3,5 → 4 (pari).
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Cliente").unwrap();
        for (number, amount) in [("2026-0001", 3), ("2026-0002", 4)] {
            f.store
                .insert_invoice(&cifra_domain::Invoice::new(
                    customer,
                    number,
                    "Lavori",
                    date(2026, 11, 1),
                    date(2026, 12, 10),
                    Money::from_minor(amount, Currency::EUR),
                    f.fatturato,
                ))
                .unwrap();
        }
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(
            overview.average_outstanding.map(|money| money.minor()),
            Some(4)
        );
        // 5 centesimi su 2 partite: 2,5 → 2 (pari).
        let mut g = activity_fixture();
        let customer = g.store.ensure_customer("Cliente").unwrap();
        for (number, amount) in [("2026-0001", 2), ("2026-0002", 3)] {
            g.store
                .insert_invoice(&cifra_domain::Invoice::new(
                    customer,
                    number,
                    "Lavori",
                    date(2026, 11, 1),
                    date(2026, 12, 10),
                    Money::from_minor(amount, Currency::EUR),
                    g.fatturato,
                ))
                .unwrap();
        }
        let overview = open_items_overview(&g.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(
            overview.average_outstanding.map(|money| money.minor()),
            Some(2)
        );
    }

    #[test]
    fn open_items_overview_matches_documents_and_counterparties_totals() {
        // Raccordo E12: gli stessi totali di ATT-2 e di ATT-3, una sola fonte.
        let f = documents_golden_a_fixture();
        let as_of = date(2026, 11, 30);
        let open = open_items_overview(&f.store, as_of, Currency::EUR).unwrap();
        let docs = documents_overview(&f.store, as_of, Currency::EUR).unwrap();
        let parties = counterparties_overview(&f.store, as_of, Currency::EUR).unwrap();
        assert_eq!(open.receivable, docs.totals);
        assert_eq!(open.receivable, parties.totals);
        assert_eq!(open.activity_receivable, docs.activity_totals);
        assert_eq!(open.month, docs.month);
        assert_eq!(open.month, parties.month);
        let ranking_sum: i64 = open.ranking.iter().map(|row| row.residual.minor()).sum();
        assert_eq!(ranking_sum, open.receivable.outstanding.minor());
        let schedule_sum: i64 = open.schedule.iter().map(|day| day.receivable.minor()).sum();
        assert_eq!(schedule_sum, open.receivable.outstanding.minor());
        let parties_sum: i64 = parties.rows.iter().map(|row| row.outstanding.minor()).sum();
        assert_eq!(parties_sum, open.receivable.outstanding.minor());
    }

    #[test]
    fn open_items_overview_multicurrency_converts_at_issue_date() {
        // Golden D, parte multivaluta (verificabile sul dominio attuale):
        // 1.000,00 USD a tasso fisso di fixture 0,92 = 920,00 €.
        let mut f = activity_fixture();
        let customer = f.store.ensure_customer("Global Parts LLC").unwrap();
        f.store
            .upsert_fx(&cifra_domain::FxPoint {
                on: date(2026, 11, 12),
                base: Currency::USD,
                quote: Currency::EUR,
                value: Decimal::new(92, 2),
                source: "fixture".into(),
            })
            .unwrap();
        f.store
            .insert_invoice(&cifra_domain::Invoice::new(
                customer,
                "2026-0200",
                "Componenti",
                date(2026, 11, 12),
                date(2026, 12, 10),
                Money::from_minor(100000, Currency::USD),
                f.fatturato,
            ))
            .unwrap();
        f.store
            .insert_invoice(&cifra_domain::Invoice::new(
                customer,
                "2026-0201",
                "Componenti",
                date(2026, 11, 15),
                date(2027, 1, 20),
                Money::from_minor(50000, Currency::EUR),
                f.fatturato,
            ))
            .unwrap();
        let overview = open_items_overview(&f.store, date(2026, 11, 30), Currency::EUR).unwrap();
        assert_eq!(overview.receivable.issued.minor(), 142000);
        assert_eq!(overview.receivable.outstanding.minor(), 142000);
        assert_eq!(overview.receivable.due_30.minor(), 92000);
        assert_eq!(overview.receivable.beyond_30.minor(), 50000);
        assert_eq!(overview.ranking.len(), 2);
        assert_eq!(overview.ranking[0].number, "2026-0200");
        assert_eq!(overview.ranking[0].residual.minor(), 92000);
        assert_eq!(
            overview.ranking[0].share_outstanding,
            Some(Decimal::new(6479, 2))
        );
        assert_eq!(
            overview.ranking[1].share_outstanding,
            Some(Decimal::new(3521, 2))
        );
        assert_eq!(overview.schedule.len(), 2);
        assert_eq!(overview.schedule[0].receivable.minor(), 92000);
        assert_eq!(overview.schedule[1].receivable.minor(), 50000);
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

    fn entry_with_category(
        store: &mut Store,
        bank: cifra_domain::AccountId,
        expenses: cifra_domain::AccountId,
        category: cifra_domain::CategoryId,
        on: NaiveDate,
        minor: i64,
        memo: &str,
    ) {
        let mut entry = JournalEntry::transfer(
            on,
            bank,
            expenses,
            Money::from_minor(minor, Currency::EUR),
            memo,
        )
        .unwrap();
        entry.postings[1].category_id = Some(category);
        store.insert_entry(&entry).unwrap();
    }

    #[test]
    fn comparison_lists_categories_only_in_a_period_as_gone() {
        let f = fixture();
        let report = period_comparison(
            &f.store,
            Period::month(2025, 1).unwrap(),
            ComparisonMode::Previous,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(report.b.end, date(2024, 12, 31));
        assert_eq!(report.total_a.minor(), -170000);
        assert_eq!(report.total_b.minor(), 0);
        assert_eq!(report.delta.minor(), 170000);
        assert_eq!(report.percent, Some(Decimal::from(1)));
        assert_eq!(report.gone_count, 3);
        assert_eq!(report.new_count, 0);
        assert!(report
            .rows
            .iter()
            .all(|row| row.state == ComparisonState::Gone));
        assert!(report
            .rows
            .iter()
            .any(|row| row.name == "Alimentari" && row.a.minor() == 40000));
        assert!(report.rows.iter().any(|row| row.name == "Stipendio"));
    }

    #[test]
    fn comparison_of_two_empty_periods_has_no_rows() {
        let store = Store::in_memory(SecretKey::from_bytes([9_u8; 32])).unwrap();
        let report = period_comparison(
            &store,
            Period::month(2025, 3).unwrap(),
            ComparisonMode::Year,
            Currency::EUR,
        )
        .unwrap();
        assert!(report.rows.is_empty());
        assert_eq!(report.total_a.minor(), 0);
        assert_eq!(report.total_b.minor(), 0);
        assert_eq!(report.percent, None);
        assert_eq!(report.new_count + report.gone_count, 0);
    }

    #[test]
    fn comparison_marks_new_categories_and_orders_by_impact() {
        let mut f = fixture();
        let expenses = f
            .store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Spese")
            .unwrap()
            .id;
        // Febbraio 2026: nuova spesa alimentare, gennaio 2026 vuoto.
        entry_with_category(
            &mut f.store,
            f.bank,
            expenses,
            f.food,
            date(2026, 2, 20),
            -5000,
            "Spesa nuova",
        );
        let report = period_comparison(
            &f.store,
            Period::month(2026, 1).unwrap(),
            ComparisonMode::Custom(Period::month(2026, 2).unwrap()),
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(report.rows.len(), 1);
        assert_eq!(report.rows[0].state, ComparisonState::New);
        assert_eq!(report.rows[0].a.minor(), 0);
        assert_eq!(report.rows[0].b.minor(), 5000);
        assert_eq!(report.rows[0].delta.minor(), 5000);
        assert_eq!(report.rows[0].percent, None);
        assert_eq!(report.new_count, 1);
        assert_eq!(report.total_b.minor(), 5000);
        assert_eq!(report.percent, None);

        // Giro inverso: la stessa categoria risulta sparita.
        let reverse = period_comparison(
            &f.store,
            Period::month(2026, 2).unwrap(),
            ComparisonMode::Custom(Period::month(2026, 1).unwrap()),
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(reverse.rows[0].state, ComparisonState::Gone);
        assert_eq!(reverse.rows[0].percent, Some(Decimal::from(-1)));
        assert_eq!(reverse.gone_count, 1);
    }

    #[test]
    fn comparison_percent_handles_zero_and_sign() {
        let mut f = fixture();
        let expenses = f
            .store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Spese")
            .unwrap()
            .id;
        entry_with_category(
            &mut f.store,
            f.bank,
            expenses,
            f.food,
            date(2025, 2, 20),
            -10000,
            "Spesa extra",
        );
        let report = period_comparison(
            &f.store,
            Period::month(2025, 2).unwrap(),
            ComparisonMode::Previous,
            Currency::EUR,
        )
        .unwrap();
        let food = report
            .rows
            .iter()
            .find(|row| row.name == "Alimentari")
            .expect("la categoria alimentari è nei due periodi");
        assert_eq!(food.a.minor(), 50000);
        assert_eq!(food.b.minor(), 40000);
        assert_eq!(food.delta.minor(), -10000);
        assert_eq!(food.percent, Some(Decimal::new(-20, 2)));
        assert_eq!(food.state, ComparisonState::Both);
        assert_eq!(report.rows[0].name, "Alimentari", "ordine per impatto");
        assert_eq!(report.total_b.minor(), report.total_a.minor() - 10000);
    }

    #[test]
    fn comparison_uses_exact_partial_periods_and_leap_days() {
        let mut f = fixture();
        let expenses = f
            .store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Spese")
            .unwrap()
            .id;
        for (on, minor) in [
            (date(2024, 2, 15), -7000),
            (date(2024, 2, 29), -1000),
            (date(2025, 2, 28), -1000),
        ] {
            entry_with_category(&mut f.store, f.bank, expenses, f.food, on, minor, "Confine");
        }
        let report = period_comparison(
            &f.store,
            Period::new(date(2024, 2, 28), date(2024, 2, 29)).unwrap(),
            ComparisonMode::Custom(Period::new(date(2025, 2, 28), date(2025, 2, 28)).unwrap()),
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(
            report.total_a.minor(),
            1000,
            "15 e 28 febbraio 2024 esclusi"
        );
        assert_eq!(report.total_b.minor(), 1000, "28 febbraio 2025 incluso");
        assert_eq!(report.delta.minor(), 0);
        assert_eq!(report.percent, Some(Decimal::ZERO));
        assert_eq!(report.rows.len(), 1);
        assert_eq!(report.rows[0].state, ComparisonState::Both);
    }

    #[test]
    fn comparison_year_shifts_back_and_rejects_overlap() {
        let f = fixture();
        let (a, b) =
            comparison_periods(Period::month(2025, 2).unwrap(), ComparisonMode::Year).unwrap();
        assert_eq!(a.start, date(2025, 2, 1));
        assert_eq!(b.start, date(2024, 2, 1));
        assert_eq!(b.end, date(2024, 2, 29));
        let overlapping = comparison_periods(
            Period::month(2025, 2).unwrap(),
            ComparisonMode::Custom(Period::new(date(2025, 2, 10), date(2025, 2, 20)).unwrap()),
        );
        assert!(overlapping.is_err());
        let report = period_comparison(
            &f.store,
            Period::month(2025, 1).unwrap(),
            ComparisonMode::Year,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(report.b.start.year(), 2024);
        assert_eq!(report.rows.len(), 3, "gennaio 2024 non ha movimenti");
        assert_eq!(report.gone_count, 3);
    }

    #[test]
    fn schedule_expands_cadences_and_marks_imminence() {
        let mut f = fixture();
        f.store
            .insert_scheduled(&cifra_domain::ScheduledItem::new(
                "Palestra",
                Money::from_minor(-4000, Currency::EUR),
                date(2025, 1, 5),
                cifra_domain::Cadence::Monthly,
                f.bank,
            ))
            .unwrap();
        let report = schedule_overview(&f.store, date(2025, 1, 1), 3, Currency::EUR).unwrap();
        assert_eq!(report.months, 3);
        assert_eq!(report.entries.len(), 3);
        assert_eq!(report.entries[0].date, date(2025, 1, 5));
        assert_eq!(report.entries[0].state, ScheduleState::Due);
        assert_eq!(report.entries[1].date, date(2025, 2, 5));
        assert_eq!(report.entries[1].state, ScheduleState::Future);
        assert_eq!(report.entries[0].kind, ScheduleKind::Subscription);
        assert_eq!(report.due, 1);
        assert_eq!(report.future, 2);
        assert_eq!(report.overdue, 0);
        assert_eq!(report.months_detail.len(), 3);
        assert_eq!(report.months_detail[0].entries.len(), 1);
        assert_eq!(report.months_detail[0].total.minor(), -4000);
        assert_eq!(report.months_detail[2].total.minor(), -4000);
        assert_eq!(report.kind_totals.len(), 1);
        assert_eq!(report.kind_totals[0].count, 3);
        assert_eq!(report.total.minor(), -12000);
        assert_eq!(report.horizon_days, SCHEDULE_HORIZON_DAYS);
    }

    #[test]
    fn schedule_keeps_overdue_once_and_zero_amounts() {
        let mut f = fixture();
        f.store
            .insert_scheduled(&cifra_domain::ScheduledItem::new(
                "Rata mutuo",
                Money::from_minor(-50000, Currency::EUR),
                date(2024, 11, 15),
                cifra_domain::Cadence::Monthly,
                f.bank,
            ))
            .unwrap();
        f.store
            .insert_scheduled(&cifra_domain::ScheduledItem::new(
                "IMU 2025",
                Money::from_minor(0, Currency::EUR),
                date(2025, 2, 10),
                cifra_domain::Cadence::Once,
                f.bank,
            ))
            .unwrap();
        let report = schedule_overview(&f.store, date(2025, 1, 1), 3, Currency::EUR).unwrap();
        let overdue = report
            .entries
            .iter()
            .filter(|entry| entry.state == ScheduleState::Overdue)
            .collect::<Vec<_>>();
        assert_eq!(overdue.len(), 1, "una sola voce scaduta, quella arretrata");
        assert_eq!(overdue[0].date, date(2024, 11, 15));
        assert_eq!(report.overdue, 1);
        assert!(report
            .entries
            .iter()
            .any(|entry| entry.date == date(2025, 2, 10)));
        let once: Vec<_> = report
            .entries
            .iter()
            .filter(|entry| entry.cadence == cifra_domain::Cadence::Once)
            .collect();
        assert_eq!(once.len(), 1, "una tantum compare una volta sola");
        assert_eq!(once[0].amount.minor(), 0, "importo zero conservato");
        assert_eq!(once[0].kind, ScheduleKind::Tax);
        let installment = report
            .kind_totals
            .iter()
            .find(|total| total.kind == ScheduleKind::Installment)
            .unwrap();
        assert!(installment.count >= 3);
        assert_eq!(
            report
                .entries
                .iter()
                .map(|entry| entry.amount.minor())
                .sum::<i64>(),
            report.total.minor()
        );
    }

    #[test]
    fn schedule_yearly_outside_window_and_empty_months() {
        let mut f = fixture();
        f.store
            .insert_scheduled(&cifra_domain::ScheduledItem::new(
                "Bollo auto",
                Money::from_minor(-23000, Currency::EUR),
                date(2024, 6, 1),
                cifra_domain::Cadence::Yearly,
                f.bank,
            ))
            .unwrap();
        let report = schedule_overview(&f.store, date(2025, 1, 1), 12, Currency::EUR).unwrap();
        let yearly: Vec<_> = report
            .entries
            .iter()
            .filter(|entry| {
                entry.cadence == cifra_domain::Cadence::Yearly
                    && entry.state != ScheduleState::Overdue
            })
            .collect();
        assert_eq!(yearly.len(), 1, "l'annuale cade una volta nella finestra");
        assert_eq!(yearly[0].date, date(2025, 6, 1));
        assert_eq!(yearly[0].kind, ScheduleKind::Tax);
        assert_eq!(
            report
                .entries
                .iter()
                .filter(|entry| entry.state == ScheduleState::Overdue)
                .count(),
            1,
            "la scadenza arretrata resta visibile una volta"
        );
        assert!(report.months_detail[1].entries.is_empty());
        assert_eq!(report.months_detail[1].total.minor(), 0);

        // Annuale che cade oltre la finestra: nessuna occorrenza, nessun arretrato.
        let mut later = fixture();
        later
            .store
            .insert_scheduled(&cifra_domain::ScheduledItem::new(
                "Bollo auto",
                Money::from_minor(-23000, Currency::EUR),
                date(2025, 6, 1),
                cifra_domain::Cadence::Yearly,
                later.bank,
            ))
            .unwrap();
        let outside = schedule_overview(&later.store, date(2025, 1, 1), 2, Currency::EUR).unwrap();
        assert!(outside.entries.is_empty(), "l'annuale resta fuori finestra");

        let empty =
            schedule_overview(&fixture().store, date(2025, 1, 1), 3, Currency::EUR).unwrap();
        assert!(empty.entries.is_empty());
        assert_eq!(empty.total.minor(), 0);
        assert_eq!(empty.due + empty.future + empty.overdue, 0);
        assert_eq!(empty.months_detail.len(), 3);
    }

    #[test]
    fn budget_report_filters_by_window_and_marks_states() {
        let mut f = fixture();
        f.store
            .upsert_budget(&cifra_domain::Budget::new(
                f.food,
                date(2025, 1, 1),
                1,
                Money::from_minor(100000, Currency::EUR),
            ))
            .unwrap();
        let monthly = budget_report(
            &f.store,
            Period::month(2025, 1).unwrap(),
            BudgetWindow::Monthly,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(monthly.months, 1);
        assert_eq!(
            monthly.rows.len(),
            1,
            "la finestra mensile esclude l'annuale"
        );
        assert_eq!(monthly.rows[0].state, BudgetState::Within);
        assert_eq!(monthly.rows[0].line.spent.minor(), 40000);
        assert_eq!(monthly.rows[0].line.remaining.minor(), 60000);
        assert_eq!(monthly.within, 1);
        assert_eq!(monthly.over, 0);
        assert!(monthly.alerts.is_empty());
        assert_eq!(monthly.spent_total.minor(), 40000);
        assert_eq!(monthly.available_total.minor(), 100000);

        // Un secondo archivio: la chiave del budget è (categoria, inizio),
        // quindi mensile e annuale della stessa categoria non convivono.
        let mut f = fixture();
        f.store
            .upsert_budget(&cifra_domain::Budget::new(
                f.food,
                date(2025, 1, 1),
                12,
                Money::from_minor(500000, Currency::EUR),
            ))
            .unwrap();
        let annual = budget_report(
            &f.store,
            Period::year(2025).unwrap(),
            BudgetWindow::Annual,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(annual.months, 12);
        assert_eq!(
            annual.rows.len(),
            1,
            "la finestra annuale esclude il mensile"
        );
        assert_eq!(
            annual.rows[0].state,
            BudgetState::Warning,
            "96% è oltre soglia"
        );
        assert_eq!(annual.warning, 1);
        assert_eq!(annual.alerts.len(), 1);
        assert_eq!(annual.alerts[0].state, BudgetState::Warning);
        assert_eq!(annual.alerts[0].amount.minor(), 20000);
    }

    #[test]
    fn budget_report_handles_zero_limit_over_and_zero_spend() {
        let mut f = fixture();
        f.store
            .upsert_budget(&cifra_domain::Budget::new(
                f.food,
                date(2025, 1, 1),
                1,
                Money::from_minor(0, Currency::EUR),
            ))
            .unwrap();
        let zero_limit = budget_report(
            &f.store,
            Period::month(2025, 1).unwrap(),
            BudgetWindow::Monthly,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(zero_limit.rows.len(), 1);
        assert_eq!(zero_limit.rows[0].line.available.minor(), 0);
        assert_eq!(zero_limit.rows[0].line.spent.minor(), 40000);
        assert_eq!(zero_limit.rows[0].line.remaining.minor(), -40000);
        assert_eq!(zero_limit.rows[0].state, BudgetState::Over);
        assert_eq!(zero_limit.over, 1);
        assert_eq!(zero_limit.alerts[0].amount.minor(), 40000);
        assert_eq!(zero_limit.remaining_total.minor(), -40000);

        let mut f = fixture();
        let category = Category::new(CategoryKind::Expense, "Nessuna spesa");
        f.store.insert_category(&category).unwrap();
        f.store
            .upsert_budget(&cifra_domain::Budget::new(
                category.id,
                date(2025, 2, 1),
                1,
                Money::from_minor(0, Currency::EUR),
            ))
            .unwrap();
        let zero_spend = budget_report(
            &f.store,
            Period::month(2025, 2).unwrap(),
            BudgetWindow::Monthly,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(zero_spend.rows[0].line.spent.minor(), 0);
        assert_eq!(zero_spend.rows[0].line.remaining.minor(), 0);
        assert_eq!(
            zero_spend.rows[0].state,
            BudgetState::Within,
            "senza spesa non si è oltre il limite"
        );
        assert!(zero_spend.alerts.is_empty());
    }

    #[test]
    fn budget_report_carries_positive_and_negative_residuals() {
        let mut f = fixture();
        for (month, amount) in [(1_u32, 50000_i64), (2, 50000)] {
            let mut budget = cifra_domain::Budget::new(
                f.food,
                date(2025, month, 1),
                1,
                Money::from_minor(amount, Currency::EUR),
            );
            budget.carry_over = true;
            f.store.upsert_budget(&budget).unwrap();
        }
        let positive = budget_report(
            &f.store,
            Period::month(2025, 2).unwrap(),
            BudgetWindow::Monthly,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(positive.rows[0].line.carry.minor(), 10000);
        assert_eq!(positive.rows[0].line.available.minor(), 60000);
        assert_eq!(positive.carry_total.minor(), 10000);
        assert_eq!(positive.rows[0].state, BudgetState::Within);

        let mut f = fixture();
        for (month, amount) in [(1_u32, 30000_i64), (2, 30000)] {
            let mut budget = cifra_domain::Budget::new(
                f.food,
                date(2025, month, 1),
                1,
                Money::from_minor(amount, Currency::EUR),
            );
            budget.carry_over = true;
            f.store.upsert_budget(&budget).unwrap();
        }
        let negative = budget_report(
            &f.store,
            Period::month(2025, 2).unwrap(),
            BudgetWindow::Monthly,
            Currency::EUR,
        )
        .unwrap();
        assert_eq!(negative.rows[0].line.carry.minor(), -10000);
        assert_eq!(negative.rows[0].line.available.minor(), 20000);
        assert_eq!(negative.rows[0].state, BudgetState::Over);
        assert_eq!(negative.alerts[0].amount.minor(), 20000);
        assert_eq!(negative.carry_total.minor(), -10000);

        let empty = budget_report(
            &fixture().store,
            Period::month(2025, 2).unwrap(),
            BudgetWindow::Monthly,
            Currency::EUR,
        )
        .unwrap();
        assert!(empty.rows.is_empty());
        assert!(empty.alerts.is_empty());
        assert_eq!(empty.budget_total.minor(), 0);
        assert_eq!(empty.spent_total.minor(), 0);
    }

    #[test]
    fn insights_summary_counts_kinds_and_totals() {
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
        let summary = insights_summary(&found, Currency::EUR).unwrap();
        assert_eq!(summary.total, found.len() as u32);
        let subs = summary
            .kinds
            .iter()
            .find(|row| row.kind == InsightKind::Subscription)
            .expect("abbonamenti");
        assert_eq!(
            subs.count as usize,
            found
                .iter()
                .filter(|item| item.kind == InsightKind::Subscription)
                .count()
        );
        let subs_sum: i64 = found
            .iter()
            .filter(|item| item.kind == InsightKind::Subscription)
            .map(|item| item.amount.minor())
            .sum();
        assert_eq!(subs.total.minor(), subs_sum);
        assert!(subs.count >= 1);
        assert!(found.iter().any(|item| item.title.contains("Palestra")));
        assert_eq!(summary.subscriptions_monthly, subs.total);
        assert_eq!(
            summary.total_amount.minor(),
            found.iter().map(|item| item.amount.minor()).sum::<i64>()
        );
        let empty = insights_summary(&[], Currency::EUR).unwrap();
        assert_eq!(empty.total, 0);
        assert!(empty.kinds.is_empty());
        assert_eq!(empty.total_amount.minor(), 0);
        assert!(INSIGHTS_RULE.contains("±5 %"));
    }

    #[test]
    fn overview_annotations_measure_the_period_without_judgement() {
        let period = Period::month(2026, 11).unwrap();
        let expense = |name: &str, minor: i64| CategoryTotal {
            category_id: None,
            name: name.to_string(),
            kind: CategoryKind::Expense,
            total: Money::from_minor(minor, Currency::EUR),
            essential: false,
            share: Decimal::from(minor) / Decimal::from(200_000),
        };
        let statement = IncomeStatement {
            period,
            base: Currency::EUR,
            income: Vec::new(),
            expenses: vec![expense("Casa", 120_000), expense("Spesa", 80_000)],
            total_income: Money::from_minor(400_000, Currency::EUR),
            total_expenses: Money::from_minor(200_000, Currency::EUR),
            net: Money::from_minor(200_000, Currency::EUR),
            savings_rate: Decimal::from(1) / Decimal::from(2),
        };
        let net = |minor: i64| NetWorth {
            as_of: period.end,
            base: Currency::EUR,
            liquid: Money::zero(Currency::EUR),
            invested: Money::zero(Currency::EUR),
            other_assets: Money::zero(Currency::EUR),
            assets: Money::from_minor(minor, Currency::EUR),
            liabilities: Money::zero(Currency::EUR),
            net: Money::from_minor(minor, Currency::EUR),
        };

        let notes = overview_annotations(&statement, Some(&net(4_800_000)), &net(4_950_000));
        assert_eq!(notes.len(), 3);
        match &notes[0] {
            OverviewAnnotation::TopExpense {
                name,
                amount,
                share,
            } => {
                assert_eq!(name, "Casa");
                assert_eq!(amount.minor(), 120_000);
                assert_eq!(*share, Decimal::from(3) / Decimal::from(5));
            }
            other => panic!("prima annotazione inattesa: {other:?}"),
        }
        match &notes[1] {
            OverviewAnnotation::ExpenseShare { share, .. } => {
                assert_eq!(*share, Decimal::from(1) / Decimal::from(2));
            }
            other => panic!("seconda annotazione inattesa: {other:?}"),
        }
        match &notes[2] {
            OverviewAnnotation::NetWorthChange { change, .. } => {
                assert_eq!(change.minor(), 150_000);
            }
            other => panic!("terza annotazione inattesa: {other:?}"),
        }

        // Senza entrate e con patrimonio invariato restano solo le spese.
        let mut quiet = statement.clone();
        quiet.income.clear();
        quiet.total_income = Money::zero(Currency::EUR);
        let notes = overview_annotations(&quiet, Some(&net(4_800_000)), &net(4_800_000));
        assert_eq!(notes.len(), 1);
        assert!(matches!(notes[0], OverviewAnnotation::TopExpense { .. }));

        // Periodo senza movimenti: nessuna annotazione da scrivere.
        let zero = IncomeStatement {
            income: Vec::new(),
            expenses: Vec::new(),
            total_income: Money::zero(Currency::EUR),
            total_expenses: Money::zero(Currency::EUR),
            net: Money::zero(Currency::EUR),
            savings_rate: Decimal::from(0),
            ..quiet
        };
        assert!(overview_annotations(&zero, Some(&net(4_800_000)), &net(4_800_000)).is_empty());
        // Patrimonio iniziale non disponibile: la sola variazione sparisce.
        assert_eq!(
            overview_annotations(&statement, None, &net(4_800_000)).len(),
            2
        );
    }

    #[test]
    fn envelopes_report_covers_every_state_and_total() {
        let as_of = date(2026, 1, 1);
        let goal = |name: &str, target: i64, allocated: i64, monthly: i64, target_on| {
            let mut goal =
                cifra_domain::Goal::new(name, Money::from_minor(target, Currency::EUR), target_on);
            goal.allocated = Money::from_minor(allocated, Currency::EUR);
            goal.monthly = Money::from_minor(monthly, Currency::EUR);
            goal
        };
        let goals = vec![
            // Raggiunto: non manca nulla, nessun versamento necessario.
            goal("Raggiunto", 100000, 120000, 0, date(2026, 4, 1)),
            // In linea: 120.000 in 3 mesi = 40.000 al mese.
            goal("In linea", 120000, 0, 40000, date(2026, 4, 1)),
            // In ritardo: 50.000 in 2 mesi = 25.000, ne versa 10.000.
            goal("In ritardo", 60000, 10000, 10000, date(2026, 3, 2)),
            // Scaduta: data passata con importo ancora mancante.
            goal("Scaduta", 50000, 0, 5000, date(2025, 12, 1)),
            // Arrotondamento per eccesso: 30.001 / 3 = 10.000,33 → 10.001.
            goal("Arrotondata", 30001, 0, 0, date(2026, 4, 1)),
            // Meno di un mese: il mancante si versa tutto subito.
            goal("Prossima", 20000, 0, 0, date(2026, 1, 21)),
        ];
        let report = envelopes_report(&goals, as_of, Currency::EUR).unwrap();
        assert_eq!(report.as_of, as_of);
        assert_eq!(report.items.len(), 6);
        // Ordine per data della busta, poi nome.
        assert_eq!(report.items[0].name, "Scaduta");
        assert_eq!(report.items[1].name, "Prossima");
        let by_name = |name: &str| report.items.iter().find(|item| item.name == name).unwrap();

        let reached = by_name("Raggiunto");
        assert_eq!(reached.status, EnvelopeStatus::Reached);
        assert_eq!(reached.gap.minor(), 0);
        assert_eq!(reached.required.minor(), 0);
        assert_eq!(reached.progress, Decimal::ONE);

        let on_track = by_name("In linea");
        assert_eq!(on_track.months_left, 3);
        assert_eq!(on_track.required.minor(), 40000);
        assert_eq!(on_track.status, EnvelopeStatus::OnTrack);

        let behind = by_name("In ritardo");
        assert_eq!(behind.months_left, 2);
        assert_eq!(behind.required.minor(), 25000);
        assert_eq!(behind.status, EnvelopeStatus::Behind);

        let overdue = by_name("Scaduta");
        assert_eq!(overdue.months_left, 0);
        assert_eq!(overdue.required.minor(), 50000);
        assert_eq!(overdue.status, EnvelopeStatus::Overdue);

        let rounded = by_name("Arrotondata");
        assert_eq!(rounded.required.minor(), 10001);

        let soon = by_name("Prossima");
        assert_eq!(soon.months_left, 0);
        assert_eq!(soon.required.minor(), 20000);
        assert_eq!(soon.status, EnvelopeStatus::Behind);

        // Totali dai singoli articoli, copertura limitata e buste scoperte.
        assert_eq!(
            report.target_total.minor(),
            report
                .items
                .iter()
                .map(|item| item.target.minor())
                .sum::<i64>()
        );
        assert_eq!(
            report.gap_total.minor(),
            report
                .items
                .iter()
                .map(|item| item.gap.minor())
                .sum::<i64>()
        );
        assert_eq!(
            report.required_total.minor(),
            report
                .items
                .iter()
                .map(|item| item.required.minor())
                .sum::<i64>()
        );
        assert_eq!(report.monthly_total.minor(), 55000);
        assert_eq!(report.uncovered, 4);
        assert!(report.coverage > Decimal::ZERO && report.coverage <= Decimal::ONE);
        assert!(report.missing.is_none());
        assert!(report.rule.contains("arrotondato per eccesso"));

        let empty = envelopes_report(&[], as_of, Currency::EUR).unwrap();
        assert!(empty.items.is_empty());
        assert_eq!(empty.coverage, Decimal::ZERO);
        assert_eq!(empty.uncovered, 0);
        assert!(empty.missing.is_some());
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
