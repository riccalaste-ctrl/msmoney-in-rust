//! Registro quotidiano del telefono: conti, categorie, movimenti, budget e
//! riepiloghi.
//!
//! Non esiste un secondo modello dati: si usa il ledger in partita doppia di
//! `cifra-store`, lo stesso del desktop. Il file `.cifra` creato sul telefono
//! si apre sul computer e viceversa.
//!
//! Conti interni (`Spese`, `Entrate`, `Saldo iniziale`) non compaiono
//! nell'interfaccia: servono solo a bilanciare le scritture. Il loro
//! identificativo resta in `app_meta`, quindi non viene mai perso.

use crate::error::MobileError;
use chrono::{Datelike, NaiveDate, Utc};
use cifra_domain::{
    Account, AccountId, AccountKind, Budget, Category, CategoryId, CategoryKind, EntryId,
    JournalEntry, Period,
};
use cifra_money::{Currency, Money};
use cifra_store::{PostingDetail, Store};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

const META_EXPENSE: &str = "mobile.account.expense";
const META_INCOME: &str = "mobile.account.income";
const META_EQUITY: &str = "mobile.account.equity";
const OPENING_MEMO: &str = "Saldo iniziale";

const DEFAULT_EXPENSE_CATEGORIES: [&str; 7] = [
    "Alimentari",
    "Bar e ristoranti",
    "Trasporti",
    "Casa",
    "Salute",
    "Svago",
    "Altro",
];
const DEFAULT_INCOME_CATEGORIES: [&str; 2] = ["Stipendio", "Altre entrate"];

/// Conto con il saldo di oggi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountView {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub balance_minor: i64,
}

/// Categoria con il totale del periodo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryView {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub total_minor: i64,
}

/// Movimento già pronto per la lista.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionView {
    pub id: String,
    pub date: String,
    pub amount_minor: i64,
    pub currency: String,
    pub merchant: Option<String>,
    pub memo: String,
    pub account_id: String,
    pub account_name: String,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    /// `expense`, `income`, `transfer`, `opening`.
    pub kind: String,
    pub transfer_account_id: Option<String>,
    pub transfer_account_name: Option<String>,
}

/// Dati inseriti dall'utente per un movimento.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TransactionInput {
    /// Data `AAAA-MM-GG`.
    pub date: String,
    /// Importo assoluto in centesimi.
    pub amount_minor: i64,
    pub account_id: String,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub merchant: Option<String>,
    #[serde(default)]
    pub memo: Option<String>,
    /// `expense`, `income`, `transfer`, `opening`.
    pub kind: String,
    #[serde(default)]
    pub transfer_account_id: Option<String>,
}

/// Entrate, uscite e totali delle sole categorie di spesa del periodo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryView {
    pub income_minor: i64,
    pub expense_minor: i64,
    pub net_minor: i64,
    pub categories: Vec<CategoryView>,
}

/// Tutto ciò che serve alla schermata del mese, calcolato da una sola lettura
/// del registro. Un solo comando Tauri al posto di cinque.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthView {
    pub transactions: Vec<TransactionView>,
    pub summary: SummaryView,
    pub categories: Vec<CategoryView>,
    pub budgets: Vec<BudgetView>,
}

/// Una colonna del grafico a barre.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendPoint {
    pub month: String,
    pub income_minor: i64,
    pub expense_minor: i64,
}

/// Budget di una categoria con quanto è stato speso.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetView {
    pub category_id: String,
    pub category_name: String,
    pub amount_minor: i64,
    pub spent_minor: i64,
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}

fn eur() -> Currency {
    Currency::EUR
}

fn invalid(message: impl Into<String>) -> MobileError {
    MobileError::InvalidData(message.into())
}

fn parse_date(text: &str) -> Result<NaiveDate, MobileError> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d")
        .map_err(|_| invalid("data non valida: usa AAAA-MM-GG"))
}

fn parse_uuid(text: &str, what: &str) -> Result<Uuid, MobileError> {
    Uuid::parse_str(text.trim()).map_err(|_| invalid(format!("{what} non valido")))
}

fn account_name(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Asset => "asset",
        AccountKind::Liability => "liability",
        AccountKind::Income => "income",
        AccountKind::Expense => "expense",
        AccountKind::Equity => "equity",
        AccountKind::SecurityHolding => "security_holding",
    }
}

fn category_name(kind: CategoryKind) -> &'static str {
    match kind {
        CategoryKind::Income => "income",
        CategoryKind::Expense => "expense",
        CategoryKind::Transfer => "transfer",
        CategoryKind::Other => "other",
    }
}

fn is_ledger_account(kind: AccountKind) -> bool {
    matches!(
        kind,
        AccountKind::Asset | AccountKind::Liability | AccountKind::SecurityHolding
    )
}

fn month_start(date: NaiveDate, months_back: u32) -> NaiveDate {
    let index = date.year() * 12 + date.month0() as i32 - months_back as i32;
    let year = index.div_euclid(12);
    let month = (index.rem_euclid(12) + 1) as u32;
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(date)
}

fn month_end(start: NaiveDate) -> NaiveDate {
    let next = if start.month() == 12 {
        NaiveDate::from_ymd_opt(start.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(start.year(), start.month() + 1, 1)
    }
    .unwrap_or(start);
    next - chrono::Duration::days(1)
}

fn month_key(start: NaiveDate) -> String {
    format!("{:04}-{:02}", start.year(), start.month())
}

fn parse_month(text: &str) -> Result<NaiveDate, MobileError> {
    let mut parts = text.split('-');
    let year: i32 = parts
        .next()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| invalid("mese non valido"))?;
    let month: u32 = parts
        .next()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| invalid("mese non valido"))?;
    NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(|| invalid("mese non valido"))
}

fn meta_account(store: &Store, key: &str) -> Result<AccountId, MobileError> {
    let text = store
        .meta_get(key)?
        .ok_or_else(|| invalid("conto interno mancante: riapri l'archivio"))?;
    Ok(AccountId::from_uuid(parse_uuid(&text, "conto")?))
}

fn ensure_internal(
    store: &mut Store,
    key: &str,
    name: &str,
    kind: AccountKind,
) -> Result<bool, MobileError> {
    if store.meta_get(key)?.is_some() {
        return Ok(false);
    }
    let account = Account::new(kind, name, eur(), today());
    store.insert_account(&account)?;
    store.meta_set(key, &account.id.to_string())?;
    Ok(true)
}

/// Crea conti e categorie di partenza. Vero se ha scritto qualcosa.
pub fn ensure_defaults(store: &mut Store) -> Result<bool, MobileError> {
    let mut changed = false;

    let mut has_wallet = false;
    for account in store.accounts()? {
        if account.in_overview && matches!(account.kind, AccountKind::Asset | AccountKind::Liability)
        {
            has_wallet = true;
            break;
        }
    }
    if !has_wallet {
        let account = Account::new(AccountKind::Asset, "Contanti", eur(), today());
        store.insert_account(&account)?;
        changed = true;
    }

    let mut existing: Vec<String> = store
        .categories()?
        .into_iter()
        .map(|category| format!("{}|{}", category_name(category.kind), category.name.to_lowercase()))
        .collect();
    for name in DEFAULT_EXPENSE_CATEGORIES {
        let key = format!("expense|{}", name.to_lowercase());
        if !existing.contains(&key) {
            store.insert_category(&Category::new(CategoryKind::Expense, name))?;
            existing.push(key);
            changed = true;
        }
    }
    for name in DEFAULT_INCOME_CATEGORIES {
        let key = format!("income|{}", name.to_lowercase());
        if !existing.contains(&key) {
            store.insert_category(&Category::new(CategoryKind::Income, name))?;
            existing.push(key);
            changed = true;
        }
    }

    changed |= ensure_internal(store, META_EXPENSE, "Spese (interno)", AccountKind::Expense)?;
    changed |= ensure_internal(store, META_INCOME, "Entrate (interno)", AccountKind::Income)?;
    changed |= ensure_internal(store, META_EQUITY, "Saldo iniziale (interno)", AccountKind::Equity)?;

    Ok(changed)
}

/// Conti dell'utente con il saldo di oggi, prima gli asset.
pub fn accounts(store: &Store) -> Result<Vec<AccountView>, MobileError> {
    let mut rows: Vec<AccountView> = store
        .balances(today())?
        .into_iter()
        .filter(|row| is_ledger_account(row.kind))
        .map(|row| AccountView {
            id: row.account_id.to_string(),
            name: row.name,
            kind: account_name(row.kind).to_string(),
            currency: row.balance.currency().code().to_string(),
            balance_minor: row.balance.minor(),
        })
        .collect();
    rows.sort_by(|a, b| {
        let rank = |kind: &str| if kind == "asset" { 0 } else { 1 };
        rank(&a.kind)
            .cmp(&rank(&b.kind))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(rows)
}

pub fn add_account(store: &mut Store, name: &str, opening_minor: i64) -> Result<(), MobileError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("nome del conto mancante"));
    }
    if name.chars().count() > 60 {
        return Err(invalid("nome del conto troppo lungo"));
    }
    let account = Account::new(AccountKind::Asset, name, eur(), today());
    store.insert_account(&account)?;
    if opening_minor != 0 {
        let equity = meta_account(store, META_EQUITY)?;
        let entry = JournalEntry::transfer(
            today(),
            account.id,
            equity,
            Money::from_minor(opening_minor, eur()),
            OPENING_MEMO,
        )
        .map_err(|error| invalid(error.to_string()))?;
        store.insert_entry(&entry)?;
    }
    Ok(())
}

pub fn rename_account(store: &mut Store, id: &str, name: &str) -> Result<(), MobileError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("nome del conto mancante"));
    }
    let id = AccountId::from_uuid(parse_uuid(id, "conto")?);
    let mut account = store
        .account(id)?
        .ok_or_else(|| invalid("conto non trovato"))?;
    if !is_ledger_account(account.kind) {
        return Err(invalid("questo conto non si può rinominare"));
    }
    account.name = name.to_string();
    store.update_account(&account)?;
    Ok(())
}

pub fn delete_account(store: &mut Store, id: &str) -> Result<(), MobileError> {
    let id = AccountId::from_uuid(parse_uuid(id, "conto")?);
    let account = store
        .account(id)?
        .ok_or_else(|| invalid("conto non trovato"))?;
    if !is_ledger_account(account.kind) {
        return Err(invalid("questo conto non si può eliminare"));
    }
    store.delete_account(id)?;
    Ok(())
}

/// Categorie divise per tipo, con il totale del periodo.
pub fn categories(
    store: &Store,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<CategoryView>, MobileError> {
    let period = Period::new(from, to).map_err(|error| invalid(error.to_string()))?;
    let all = store.categories()?;
    let (_, _, expense_by, income_by) = aggregate(&store.postings_detail(Some(period))?);
    Ok(category_views(&all, &expense_by, &income_by))
}

pub fn add_category(store: &mut Store, name: &str, kind: &str) -> Result<(), MobileError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("nome della categoria mancante"));
    }
    if name.chars().count() > 50 {
        return Err(invalid("nome della categoria troppo lungo"));
    }
    let kind = match kind {
        "expense" => CategoryKind::Expense,
        "income" => CategoryKind::Income,
        _ => return Err(invalid("tipo di categoria non valido")),
    };
    let duplicate = store.categories()?.into_iter().any(|category| {
        category.kind == kind && category.name.to_lowercase() == name.to_lowercase()
    });
    if duplicate {
        return Err(invalid("categoria già presente"));
    }
    store.insert_category(&Category::new(kind, name))?;
    Ok(())
}

pub fn delete_category(store: &mut Store, id: &str) -> Result<(), MobileError> {
    let id = CategoryId::from_uuid(parse_uuid(id, "categoria")?);
    store.delete_category(id)?;
    Ok(())
}

fn category_map(store: &Store) -> Result<HashMap<CategoryId, String>, MobileError> {
    Ok(store
        .categories()?
        .into_iter()
        .map(|category| (category.id, category.name))
        .collect())
}

fn account_map(store: &Store) -> Result<HashMap<AccountId, (String, AccountKind)>, MobileError> {
    Ok(store
        .accounts()?
        .into_iter()
        .map(|account| (account.id, (account.name, account.kind)))
        .collect())
}

fn name_of(
    accounts: &HashMap<AccountId, (String, AccountKind)>,
    id: AccountId,
) -> String {
    accounts
        .get(&id)
        .map(|(name, _)| name.clone())
        .unwrap_or_else(|| "Conto eliminato".to_string())
}

/// Somme di entrate e uscite, più i totali per categoria, da una sola lettura.
fn aggregate(
    details: &[PostingDetail],
) -> (
    i64,
    i64,
    HashMap<CategoryId, i64>,
    HashMap<CategoryId, i64>,
) {
    let mut income = 0_i64;
    let mut expense = 0_i64;
    let mut expense_by = HashMap::new();
    let mut income_by = HashMap::new();
    for detail in details {
        let amount = detail.amount.minor();
        match detail.account_kind {
            AccountKind::Expense => {
                expense += amount;
                if let Some(category) = detail.category_id {
                    *expense_by.entry(category).or_insert(0) += amount;
                }
            }
            AccountKind::Income => {
                income += -amount;
                if let Some(category) = detail.category_id {
                    *income_by.entry(category).or_insert(0) += -amount;
                }
            }
            _ => {}
        }
    }
    (income, expense, expense_by, income_by)
}

fn category_views(
    all: &[Category],
    expense: &HashMap<CategoryId, i64>,
    income: &HashMap<CategoryId, i64>,
) -> Vec<CategoryView> {
    let mut rows: Vec<CategoryView> = all
        .iter()
        .filter(|category| matches!(category.kind, CategoryKind::Expense | CategoryKind::Income))
        .map(|category| {
            let totals = if category.kind == CategoryKind::Income {
                income
            } else {
                expense
            };
            CategoryView {
                id: category.id.to_string(),
                name: category.name.clone(),
                kind: category_name(category.kind).to_string(),
                total_minor: totals.get(&category.id).copied().unwrap_or(0),
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        let rank = |kind: &str| if kind == "expense" { 0 } else { 1 };
        rank(&a.kind)
            .cmp(&rank(&b.kind))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    rows
}

fn summary_from(
    names: &HashMap<CategoryId, String>,
    expense_by: &HashMap<CategoryId, i64>,
    income: i64,
    expense: i64,
) -> SummaryView {
    let mut rows: Vec<CategoryView> = expense_by
        .iter()
        .filter(|(_, total)| **total != 0)
        .filter_map(|(id, total)| {
            names.get(id).map(|name| CategoryView {
                id: id.to_string(),
                name: name.clone(),
                kind: "expense".to_string(),
                total_minor: *total,
            })
        })
        .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.total_minor));
    SummaryView {
        income_minor: income,
        expense_minor: expense,
        net_minor: income - expense,
        categories: rows,
    }
}

fn budgets_from(
    store: &Store,
    start: NaiveDate,
    names: &HashMap<CategoryId, String>,
    spent: &HashMap<CategoryId, i64>,
) -> Result<Vec<BudgetView>, MobileError> {
    Ok(store
        .budgets()?
        .into_iter()
        .filter(|budget| budget.period_start == start && budget.amount.minor() > 0)
        .map(|budget| BudgetView {
            category_id: budget.category_id.to_string(),
            category_name: names
                .get(&budget.category_id)
                .cloned()
                .unwrap_or_else(|| "Categoria eliminata".to_string()),
            amount_minor: budget.amount.minor(),
            spent_minor: spent.get(&budget.category_id).copied().unwrap_or(0),
        })
        .collect())
}

fn category_names(store: &Store) -> Result<HashMap<CategoryId, String>, MobileError> {
    Ok(store
        .categories()?
        .into_iter()
        .map(|category| (category.id, category.name))
        .collect())
}

fn matches_search(group: &[&PostingDetail], needle: &str) -> bool {
    group.iter().any(|detail| {
        detail.memo.to_lowercase().contains(needle)
            || detail
                .payee_name
                .as_deref()
                .map(|value| value.to_lowercase().contains(needle))
                .unwrap_or(false)
            || detail
                .category_name
                .as_deref()
                .map(|value| value.to_lowercase().contains(needle))
                .unwrap_or(false)
            || detail.account_name.to_lowercase().contains(needle)
    })
}

/// Trasforma la vista piatta del registro (una riga per posting) in un elenco
/// di movimenti. Una sola query, nessun accesso per riga.
fn rows_from_details(
    details: &[PostingDetail],
    accounts: &HashMap<AccountId, (String, AccountKind)>,
    search: Option<&str>,
    account: Option<AccountId>,
    limit: usize,
) -> Vec<TransactionView> {
    let needle = search
        .map(|text| text.trim().to_lowercase())
        .filter(|text| !text.is_empty());

    let mut order: Vec<EntryId> = Vec::new();
    let mut groups: HashMap<EntryId, Vec<&PostingDetail>> = HashMap::new();
    for detail in details {
        let group = groups.entry(detail.entry_id).or_default();
        if group.is_empty() {
            order.push(detail.entry_id);
        }
        group.push(detail);
    }

    let mut rows = Vec::new();
    for entry_id in order {
        let group = &groups[&entry_id];
        if let Some(filter) = account {
            if !group.iter().any(|detail| detail.account_id == filter) {
                continue;
            }
        }
        if let Some(text) = &needle {
            if !matches_search(group, text) {
                continue;
            }
        }
        let balance: Vec<&PostingDetail> = group
            .iter()
            .copied()
            .filter(|detail| is_ledger_account(detail.account_kind))
            .collect();
        if balance.is_empty() {
            continue;
        }
        let counter: Vec<&PostingDetail> = group
            .iter()
            .copied()
            .filter(|detail| !is_ledger_account(detail.account_kind))
            .collect();
        let has_equity = counter
            .iter()
            .any(|detail| detail.account_kind == AccountKind::Equity);
        let first = group[0];
        let category = group
            .iter()
            .find_map(|detail| detail.category_id.map(|id| (id, detail.category_name.clone())));

        let (kind, amount_minor, account_id, transfer_id, currency) = if has_equity
            || first.memo == OPENING_MEMO
        {
            (
                "opening",
                balance[0].amount.minor(),
                balance[0].account_id,
                None,
                balance[0].amount.currency(),
            )
        } else if balance.len() >= 2 && counter.is_empty() {
            let out = balance
                .iter()
                .find(|detail| detail.amount.minor() < 0)
                .copied();
            let incoming = balance
                .iter()
                .find(|detail| detail.amount.minor() > 0)
                .copied();
            match (out, incoming) {
                (Some(out), Some(incoming)) => (
                    "transfer",
                    out.amount.minor().abs(),
                    out.account_id,
                    Some(incoming.account_id),
                    out.amount.currency(),
                ),
                _ => (
                    "transfer",
                    balance[0].amount.minor(),
                    balance[0].account_id,
                    None,
                    balance[0].amount.currency(),
                ),
            }
        } else {
            let posting = balance
                .iter()
                .find(|detail| detail.amount.minor() != 0)
                .copied()
                .unwrap_or(balance[0]);
            let kind = if posting.amount.minor() < 0 {
                "expense"
            } else {
                "income"
            };
            (
                kind,
                posting.amount.minor(),
                posting.account_id,
                None,
                posting.amount.currency(),
            )
        };

        let (category_id, category_name) = match category {
            Some((id, name)) => (Some(id.to_string()), name),
            None => (None, None),
        };
        rows.push(TransactionView {
            id: entry_id.to_string(),
            date: first.booked_on.format("%Y-%m-%d").to_string(),
            amount_minor,
            currency: currency.code().to_string(),
            merchant: first.payee_name.clone(),
            memo: first.memo.clone(),
            account_id: account_id.to_string(),
            account_name: name_of(accounts, account_id),
            category_id,
            category_name,
            kind: kind.to_string(),
            transfer_account_id: transfer_id.map(|id| id.to_string()),
            transfer_account_name: transfer_id.map(|id| name_of(accounts, id)),
        });
    }

    rows.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
    rows.truncate(limit);
    rows
}

/// Movimenti del periodo, dal più recente. `search` cerca nella descrizione.
pub fn transactions(
    store: &Store,
    from: NaiveDate,
    to: NaiveDate,
    search: Option<&str>,
    account: Option<&str>,
) -> Result<Vec<TransactionView>, MobileError> {
    let period = Period::new(from, to).map_err(|error| invalid(error.to_string()))?;
    let account_id = match account {
        Some(text) if !text.trim().is_empty() => {
            Some(AccountId::from_uuid(parse_uuid(text, "conto")?))
        }
        _ => None,
    };
    let accounts = account_map(store)?;
    let details = store.postings_detail(Some(period))?;
    Ok(rows_from_details(
        &details,
        &accounts,
        search,
        account_id,
        500,
    ))
}

/// Ricerca in tutto l'archivio, non solo nel mese aperto.
pub fn search_transactions(
    store: &Store,
    query: &str,
    account: Option<&str>,
) -> Result<Vec<TransactionView>, MobileError> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }
    let account_id = match account {
        Some(text) if !text.trim().is_empty() => {
            Some(AccountId::from_uuid(parse_uuid(text, "conto")?))
        }
        _ => None,
    };
    let accounts = account_map(store)?;
    let details = store.postings_detail(None)?;
    Ok(rows_from_details(
        &details,
        &accounts,
        Some(query),
        account_id,
        300,
    ))
}

/// Mese completo in una sola lettura: movimenti, riepilogo, categorie, budget.
pub fn month_view(
    store: &Store,
    from: NaiveDate,
    to: NaiveDate,
    search: Option<&str>,
    account: Option<&str>,
) -> Result<MonthView, MobileError> {
    let period = Period::new(from, to).map_err(|error| invalid(error.to_string()))?;
    let account_id = match account {
        Some(text) if !text.trim().is_empty() => {
            Some(AccountId::from_uuid(parse_uuid(text, "conto")?))
        }
        _ => None,
    };
    let accounts = account_map(store)?;
    let all_categories = store.categories()?;
    let names: HashMap<CategoryId, String> = all_categories
        .iter()
        .map(|category| (category.id, category.name.clone()))
        .collect();
    let details = store.postings_detail(Some(period))?;
    let (income, expense, expense_by, income_by) = aggregate(&details);
    let start = NaiveDate::from_ymd_opt(from.year(), from.month(), 1).unwrap_or(from);
    Ok(MonthView {
        transactions: rows_from_details(&details, &accounts, search, account_id, 500),
        summary: summary_from(&names, &expense_by, income, expense),
        categories: category_views(&all_categories, &expense_by, &income_by),
        budgets: budgets_from(store, start, &names, &expense_by)?,
    })
}

fn build_entry(
    store: &mut Store,
    input: &TransactionInput,
) -> Result<JournalEntry, MobileError> {
    if input.amount_minor <= 0 {
        return Err(invalid("importo non valido: deve essere maggiore di zero"));
    }
    if input.amount_minor > 10_000_000_000 {
        return Err(invalid("importo troppo grande"));
    }
    let date = parse_date(&input.date)?;
    let account = AccountId::from_uuid(parse_uuid(&input.account_id, "conto")?);
    let account_row = store
        .account(account)?
        .ok_or_else(|| invalid("conto non trovato"))?;
    if !is_ledger_account(account_row.kind) {
        return Err(invalid("scegli un conto tuo"));
    }
    let money = Money::from_minor(input.amount_minor, eur());
    let memo = input
        .memo
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .or_else(|| {
            input
                .merchant
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "Movimento".to_string());

    let (mut entry, category_slot) = match input.kind.as_str() {
        "expense" => {
            let counter = meta_account(store, META_EXPENSE)?;
            (
                JournalEntry::transfer(date, counter, account, money, memo)
                    .map_err(|error| invalid(error.to_string()))?,
                0_usize,
            )
        }
        "income" => {
            let counter = meta_account(store, META_INCOME)?;
            (
                JournalEntry::transfer(date, account, counter, money, memo)
                    .map_err(|error| invalid(error.to_string()))?,
                1_usize,
            )
        }
        "opening" => {
            let counter = meta_account(store, META_EQUITY)?;
            (
                JournalEntry::transfer(date, account, counter, money, OPENING_MEMO)
                    .map_err(|error| invalid(error.to_string()))?,
                0_usize,
            )
        }
        "transfer" => {
            let target_text = input
                .transfer_account_id
                .as_deref()
                .ok_or_else(|| invalid("scegli il conto di destinazione"))?;
            let target = AccountId::from_uuid(parse_uuid(target_text, "conto")?);
            let target_row = store
                .account(target)?
                .ok_or_else(|| invalid("conto di destinazione non trovato"))?;
            if !is_ledger_account(target_row.kind) {
                return Err(invalid("il conto di destinazione non è valido"));
            }
            if target == account {
                return Err(invalid("i due conti devono essere diversi"));
            }
            (
                JournalEntry::transfer(
                    date,
                    account,
                    target,
                    Money::from_minor(-input.amount_minor, eur()),
                    memo,
                )
                    .map_err(|error| invalid(error.to_string()))?,
                0_usize,
            )
        }
        _ => return Err(invalid("tipo di movimento non valido")),
    };

    if input.kind != "transfer" && input.kind != "opening" {
        if let Some(category_id) = input
            .category_id
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            let raw = parse_uuid(category_id, "categoria")?;
            let exists = store
                .categories()?
                .into_iter()
                .any(|category| category.id.0 == raw);
            if !exists {
                return Err(invalid("categoria non trovata"));
            }
            entry.postings[category_slot].category_id =
                Some(CategoryId::from_uuid(raw));
        }
    }

    if let Some(merchant) = input
        .merchant
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        if merchant.chars().count() > 120 {
            return Err(invalid("nome esercente troppo lungo"));
        }
        entry.payee_id = Some(store.ensure_payee(merchant)?);
    }
    Ok(entry)
}

pub fn add_transaction(store: &mut Store, input: &TransactionInput) -> Result<(), MobileError> {
    let entry = build_entry(store, input)?;
    store.insert_entry(&entry)?;
    Ok(())
}

/// Importa più movimenti con un solo salvataggio su disco.
pub fn import_transactions(
    store: &mut Store,
    rows: &[TransactionInput],
) -> Result<usize, MobileError> {
    if rows.is_empty() {
        return Ok(0);
    }
    if rows.len() > 500 {
        return Err(invalid("troppe righe: massimo 500 per importazione"));
    }
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        entries.push(build_entry(store, row)?);
    }
    store.insert_entries(&entries)?;
    Ok(entries.len())
}

pub fn update_transaction(
    store: &mut Store,
    id: &str,
    input: &TransactionInput,
) -> Result<(), MobileError> {
    let id = EntryId::from_uuid(parse_uuid(id, "movimento")?);
    if store.entry(id)?.is_none() {
        return Err(invalid("movimento non trovato"));
    }
    // La scrittura nuova è già costruita e valida: solo allora si rimuove la
    // vecchia, così un errore non lascia il registro senza il movimento.
    let entry = build_entry(store, input)?;
    store.delete_entry(id)?;
    store.insert_entry(&entry)?;
    Ok(())
}

pub fn delete_transaction(store: &mut Store, id: &str) -> Result<(), MobileError> {
    let id = EntryId::from_uuid(parse_uuid(id, "movimento")?);
    store.delete_entry(id)?;
    Ok(())
}

/// Entrate, uscite e totali per categoria del periodo.
pub fn summary(store: &Store, from: NaiveDate, to: NaiveDate) -> Result<SummaryView, MobileError> {
    let period = Period::new(from, to).map_err(|error| invalid(error.to_string()))?;
    let names = category_map(store)?;
    let (income, expense, expense_by, _) = aggregate(&store.postings_detail(Some(period))?);
    Ok(summary_from(&names, &expense_by, income, expense))
}

/// Entrate e uscite degli ultimi mesi, dal più vecchio al più recente.
/// Una sola query per tutti i mesi.
pub fn trend(store: &Store, months: u32) -> Result<Vec<TrendPoint>, MobileError> {
    let months = months.clamp(1, 12);
    let first = month_start(today(), months - 1);
    let last = month_end(today());
    let period = Period::new(first, last).map_err(|error| invalid(error.to_string()))?;
    let mut points: Vec<TrendPoint> = (0..months)
        .rev()
        .map(|back| {
            let start = month_start(today(), back);
            TrendPoint {
                month: month_key(start),
                income_minor: 0,
                expense_minor: 0,
            }
        })
        .collect();
    let index: HashMap<String, usize> = points
        .iter()
        .enumerate()
        .map(|(position, point)| (point.month.clone(), position))
        .collect();
    for detail in store.postings_detail(Some(period))? {
        let key = month_key(detail.booked_on);
        let Some(position) = index.get(&key) else {
            continue;
        };
        match detail.account_kind {
            AccountKind::Expense => points[*position].expense_minor += detail.amount.minor(),
            AccountKind::Income => points[*position].income_minor += -detail.amount.minor(),
            _ => {}
        }
    }
    Ok(points)
}

/// Budget del mese con quanto è stato speso.
pub fn budgets_for_month(store: &Store, month: &str) -> Result<Vec<BudgetView>, MobileError> {
    let start = parse_month(month)?;
    let end = month_end(start);
    let period = Period::new(start, end).map_err(|error| invalid(error.to_string()))?;
    let (_, _, expense_by, _) = aggregate(&store.postings_detail(Some(period))?);
    budgets_from(store, start, &category_names(store)?, &expense_by)
}

/// Imposta il budget mensile di una categoria. Zero toglie il budget.
pub fn set_budget(
    store: &mut Store,
    category_id: &str,
    month: &str,
    amount_minor: i64,
) -> Result<(), MobileError> {
    if amount_minor < 0 {
        return Err(invalid("il budget non può essere negativo"));
    }
    let raw = parse_uuid(category_id, "categoria")?;
    let category = store
        .categories()?
        .into_iter()
        .find(|category| category.id.0 == raw)
        .ok_or_else(|| invalid("categoria non trovata"))?;
    if category.kind != CategoryKind::Expense {
        return Err(invalid("il budget vale solo per le spese"));
    }
    let start = parse_month(month)?;
    let budget = Budget {
        id: Uuid::now_v7(),
        category_id: CategoryId::from_uuid(raw),
        period_start: start,
        months: 1,
        amount: Money::from_minor(amount_minor, eur()),
        carry_over: false,
    };
    store.upsert_budget(&budget)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;

    fn store() -> Store {
        let mut store = Store::in_memory(SecretKey::from_bytes([9_u8; 32])).unwrap();
        ensure_defaults(&mut store).unwrap();
        store
    }

    fn account_id(store: &Store, name: &str) -> String {
        store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == name)
            .unwrap()
            .id
            .to_string()
    }

    fn category_id(store: &Store, name: &str) -> String {
        store
            .categories()
            .unwrap()
            .into_iter()
            .find(|category| category.name == name)
            .unwrap()
            .id
            .to_string()
    }

    fn tx(store: &Store, kind: &str, amount: i64, merchant: &str) -> TransactionInput {
        TransactionInput {
            date: today().format("%Y-%m-%d").to_string(),
            amount_minor: amount,
            account_id: account_id(store, "Contanti"),
            category_id: if kind == "expense" {
                Some(category_id(store, "Alimentari"))
            } else {
                Some(category_id(store, "Stipendio"))
            },
            merchant: Some(merchant.to_string()),
            memo: None,
            kind: kind.to_string(),
            transfer_account_id: None,
        }
    }

    #[test]
    fn le_spese_e_le_entrate_cambiano_saldo_e_riepilogo() {
        let mut store = store();
        let expense = tx(&store, "expense", 1234, "Mercato");
        add_transaction(&mut store, &expense).unwrap();
        let income = tx(&store, "income", 200000, "Stipendio");
        add_transaction(&mut store, &income).unwrap();

        let cash = accounts(&store)
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Contanti")
            .unwrap();
        assert_eq!(cash.balance_minor, 200000 - 1234);

        let summary = summary(&store, month_start(today(), 0), month_end(month_start(today(), 0)))
            .unwrap();
        assert_eq!(summary.income_minor, 200000);
        assert_eq!(summary.expense_minor, 1234);
        assert_eq!(summary.net_minor, 200000 - 1234);
        // Il riepilogo per categoria contiene solo le spese.
        assert_eq!(summary.categories.len(), 1);
        assert_eq!(summary.categories[0].name, "Alimentari");
        assert_eq!(summary.categories[0].total_minor, 1234);
    }

    #[test]
    fn il_trasferimento_sposta_soldi_senza_toccare_entrate_e_uscite() {
        let mut store = store();
        add_account(&mut store, "Banca", 0).unwrap();
        let income = tx(&store, "income", 50000, "Stipendio");
        add_transaction(&mut store, &income).unwrap();
        let mut input = tx(&store, "transfer", 20000, "");
        input.transfer_account_id = Some(account_id(&store, "Banca"));
        add_transaction(&mut store, &input).unwrap();

        let rows = accounts(&store).unwrap();
        let cash = rows.iter().find(|row| row.name == "Contanti").unwrap();
        let bank = rows.iter().find(|row| row.name == "Banca").unwrap();
        assert_eq!(cash.balance_minor, 30000);
        assert_eq!(bank.balance_minor, 20000);
        let summary = summary(&store, month_start(today(), 0), month_end(month_start(today(), 0)))
            .unwrap();
        assert_eq!(summary.expense_minor, 0);
        assert_eq!(summary.income_minor, 50000);
    }

    #[test]
    fn il_saldo_iniziale_non_e_un_reddito() {
        let mut store = store();
        add_account(&mut store, "Banca", 100000).unwrap();
        let summary = summary(&store, month_start(today(), 0), month_end(month_start(today(), 0)))
            .unwrap();
        assert_eq!(summary.income_minor, 0);
        let rows = transactions(
            &store,
            month_start(today(), 0),
            month_end(month_start(today(), 0)),
            None,
            None,
        )
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].kind, "opening");
        assert_eq!(rows[0].amount_minor, 100000);
    }

    #[test]
    fn modifica_ed_elimina_un_movimento() {
        let mut store = store();
        let first = tx(&store, "expense", 1000, "Bar");
        add_transaction(&mut store, &first).unwrap();
        let id = transactions(
            &store,
            month_start(today(), 0),
            month_end(month_start(today(), 0)),
            None,
            None,
        )
        .unwrap()[0]
            .id
            .clone();

        let mut changed = tx(&store, "expense", 2500, "Bar");
        changed.category_id = Some(category_id(&store, "Bar e ristoranti"));
        update_transaction(&mut store, &id, &changed).unwrap();
        let cash = accounts(&store)
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Contanti")
            .unwrap();
        assert_eq!(cash.balance_minor, -2500);

        let id = transactions(
            &store,
            month_start(today(), 0),
            month_end(month_start(today(), 0)),
            None,
            None,
        )
        .unwrap()[0]
            .id
            .clone();
        delete_transaction(&mut store, &id).unwrap();
        let cash = accounts(&store)
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Contanti")
            .unwrap();
        assert_eq!(cash.balance_minor, 0);
    }

    #[test]
    fn il_budget_somma_le_spese_della_categoria() {
        let mut store = store();
        let food = category_id(&store, "Alimentari");
        set_budget(&mut store, &food, &month_key(today()), 30000).unwrap();
        let market = tx(&store, "expense", 1234, "Mercato");
        add_transaction(&mut store, &market).unwrap();
        let bakery = tx(&store, "expense", 500, "Forno");
        add_transaction(&mut store, &bakery).unwrap();
        let budgets = budgets_for_month(&store, &month_key(today())).unwrap();
        assert_eq!(budgets.len(), 1);
        assert_eq!(budgets[0].amount_minor, 30000);
        assert_eq!(budgets[0].spent_minor, 1734);
    }

    #[test]
    fn le_categorie_doppie_non_entrano() {
        let mut store = store();
        add_category(&mut store, "Palestra", "expense").unwrap();
        assert!(add_category(&mut store, "palestra", "expense").is_err());
    }

    #[test]
    fn il_mese_in_una_lettura_coincide_con_i_comandi_singoli() {
        let mut store = store();
        let market = tx(&store, "expense", 1234, "Mercato");
        add_transaction(&mut store, &market).unwrap();
        let salary = tx(&store, "income", 50000, "Stipendio");
        add_transaction(&mut store, &salary).unwrap();
        let from = month_start(today(), 0);
        let to = month_end(from);
        let view = month_view(&store, from, to, None, None).unwrap();
        assert_eq!(view.transactions.len(), 2);
        assert_eq!(view.summary.expense_minor, 1234);
        assert_eq!(view.summary.income_minor, 50000);
        let food = view
            .categories
            .iter()
            .find(|category| category.name == "Alimentari")
            .unwrap();
        assert_eq!(food.total_minor, 1234);
        assert_eq!(view.budgets.len(), 0);
    }

    #[test]
    fn la_ricerca_trova_anche_i_mesi_vecchi() {
        let mut store = store();
        let mut old = tx(&store, "expense", 700, "Ferramenta");
        old.date = month_start(today(), 1).format("%Y-%m-%d").to_string();
        add_transaction(&mut store, &old).unwrap();
        let bar = tx(&store, "expense", 400, "Bar");
        add_transaction(&mut store, &bar).unwrap();
        let found = search_transactions(&store, "ferramenta", None).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].merchant.as_deref(), Some("Ferramenta"));
        assert!(search_transactions(&store, "", None).unwrap().is_empty());
    }

    #[test]
    fn l_importazione_inserisce_tutte_le_righe() {
        let mut store = store();
        let rows = vec![
            tx(&store, "expense", 1200, "Bar"),
            tx(&store, "income", 30000, "Rimborso"),
            tx(&store, "expense", 900, "Pane"),
        ];
        let count = import_transactions(&mut store, &rows).unwrap();
        assert_eq!(count, 3);
        let from = month_start(today(), 0);
        let listed = transactions(&store, from, month_end(from), None, None).unwrap();
        assert_eq!(listed.len(), 3);
    }
}
