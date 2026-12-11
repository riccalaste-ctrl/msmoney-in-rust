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
    JournalEntry, PayeeId, Period, Posting,
};
use cifra_money::{Currency, Money};
use cifra_store::{EntryFilter, Store};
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
    let mut totals: HashMap<CategoryId, i64> = HashMap::new();
    for detail in store.postings_detail(Some(period))? {
        let Some(category) = detail.category_id else {
            continue;
        };
        let amount = match detail.account_kind {
            AccountKind::Expense => detail.amount.minor(),
            AccountKind::Income => -detail.amount.minor(),
            _ => 0,
        };
        if amount != 0 {
            *totals.entry(category).or_insert(0) += amount;
        }
    }
    let mut rows: Vec<CategoryView> = store
        .categories()?
        .into_iter()
        .filter(|category| {
            matches!(category.kind, CategoryKind::Expense | CategoryKind::Income)
        })
        .map(|category| CategoryView {
            total_minor: totals.get(&category.id).copied().unwrap_or(0),
            id: category.id.to_string(),
            name: category.name,
            kind: category_name(category.kind).to_string(),
        })
        .collect();
    rows.sort_by(|a, b| {
        let rank = |kind: &str| if kind == "expense" { 0 } else { 1 };
        rank(&a.kind)
            .cmp(&rank(&b.kind))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(rows)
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

fn payee_map(store: &Store) -> Result<HashMap<PayeeId, String>, MobileError> {
    Ok(store.payees()?.into_iter().collect())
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
        Some(text) if !text.trim().is_empty() => Some(AccountId::from_uuid(parse_uuid(
            text, "conto",
        )?)),
        _ => None,
    };
    let filter = EntryFilter {
        period: Some(period),
        account_id,
        search: search
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string),
        limit: Some(500),
        ..EntryFilter::default()
    };
    let accounts = account_map(store)?;
    let categories = category_map(store)?;
    let payees = payee_map(store)?;

    let mut rows = Vec::new();
    for entry in store.entries(&filter)? {
        let balance: Vec<&Posting> = entry
            .postings
            .iter()
            .filter(|posting| {
                accounts
                    .get(&posting.account_id)
                    .map(|(_, kind)| is_ledger_account(*kind))
                    .unwrap_or(false)
            })
            .collect();
        if balance.is_empty() {
            continue;
        }
        let counter: Vec<&Posting> = entry
            .postings
            .iter()
            .filter(|posting| {
                accounts
                    .get(&posting.account_id)
                    .map(|(_, kind)| !is_ledger_account(*kind))
                    .unwrap_or(false)
            })
            .collect();
        let category_id = entry.postings.iter().find_map(|posting| posting.category_id);
        let has_equity = counter.iter().any(|posting| {
            accounts
                .get(&posting.account_id)
                .map(|(_, kind)| *kind == AccountKind::Equity)
                .unwrap_or(false)
        });

        let (kind, amount_minor, account_id, transfer_id) = if has_equity
            || entry.memo == OPENING_MEMO
        {
            ("opening", balance[0].amount.minor(), balance[0].account_id, None)
        } else if balance.len() >= 2 && counter.is_empty() {
            let out = balance
                .iter()
                .find(|posting| posting.amount.minor() < 0)
                .copied();
            let incoming = balance
                .iter()
                .find(|posting| posting.amount.minor() > 0)
                .copied();
            match (out, incoming) {
                (Some(out), Some(incoming)) => (
                    "transfer",
                    out.amount.minor().abs(),
                    out.account_id,
                    Some(incoming.account_id),
                ),
                _ => ("transfer", balance[0].amount.minor(), balance[0].account_id, None),
            }
        } else {
            let posting = balance
                .iter()
                .find(|posting| posting.amount.minor() != 0)
                .copied()
                .unwrap_or(balance[0]);
            let kind = if posting.amount.minor() < 0 {
                "expense"
            } else {
                "income"
            };
            (kind, posting.amount.minor(), posting.account_id, None)
        };

        rows.push(TransactionView {
            id: entry.id.to_string(),
            date: entry.booked_on.format("%Y-%m-%d").to_string(),
            amount_minor,
            currency: eur().code().to_string(),
            merchant: entry.payee_id.and_then(|id| payees.get(&id).cloned()),
            memo: entry.memo,
            account_id: account_id.to_string(),
            account_name: name_of(&accounts, account_id),
            category_id: category_id.map(|id| id.to_string()),
            category_name: category_id.and_then(|id| categories.get(&id).cloned()),
            kind: kind.to_string(),
            transfer_account_id: transfer_id.map(|id| id.to_string()),
            transfer_account_name: transfer_id.map(|id| name_of(&accounts, id)),
        });
    }
    Ok(rows)
}

fn build_entry(
    store: &mut Store,
    input: &TransactionInput,
) -> Result<JournalEntry, MobileError> {
    if input.amount_minor <= 0 {
        return Err(invalid("importo non valido: deve essere maggiore di zero"));
    }
    if input.amount_minor > 100_000_000_00 {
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
    let categories = category_map(store)?;
    let mut income = 0_i64;
    let mut expense = 0_i64;
    let mut by_category: HashMap<CategoryId, i64> = HashMap::new();
    for detail in store.postings_detail(Some(period))? {
        match detail.account_kind {
            AccountKind::Expense => {
                expense += detail.amount.minor();
                if let Some(category) = detail.category_id {
                    *by_category.entry(category).or_insert(0) += detail.amount.minor();
                }
            }
            AccountKind::Income => {
                income += -detail.amount.minor();
            }
            _ => {}
        }
    }
    let mut rows: Vec<CategoryView> = by_category
        .into_iter()
        .filter(|(_, total)| *total != 0)
        .filter_map(|(id, total)| {
            categories.get(&id).map(|name| CategoryView {
                id: id.to_string(),
                name: name.clone(),
                kind: "expense".to_string(),
                total_minor: total,
            })
        })
        .collect();
    rows.sort_by(|a, b| b.total_minor.cmp(&a.total_minor));
    Ok(SummaryView {
        income_minor: income,
        expense_minor: expense,
        net_minor: income - expense,
        categories: rows,
    })
}

/// Entrate e uscite degli ultimi mesi, dal più vecchio al più recente.
pub fn trend(store: &Store, months: u32) -> Result<Vec<TrendPoint>, MobileError> {
    let months = months.clamp(1, 12);
    let mut points = Vec::new();
    for back in (0..months).rev() {
        let start = month_start(today(), back);
        let end = month_end(start);
        let period = Period::new(start, end).map_err(|error| invalid(error.to_string()))?;
        let mut income = 0_i64;
        let mut expense = 0_i64;
        for detail in store.postings_detail(Some(period))? {
            match detail.account_kind {
                AccountKind::Expense => expense += detail.amount.minor(),
                AccountKind::Income => income += -detail.amount.minor(),
                _ => {}
            }
        }
        points.push(TrendPoint {
            month: month_key(start),
            income_minor: income,
            expense_minor: expense,
        });
    }
    Ok(points)
}

/// Budget del mese con quanto è stato speso.
pub fn budgets_for_month(store: &Store, month: &str) -> Result<Vec<BudgetView>, MobileError> {
    let start = parse_month(month)?;
    let end = month_end(start);
    let period = Period::new(start, end).map_err(|error| invalid(error.to_string()))?;
    let categories = category_map(store)?;
    let mut spent: HashMap<CategoryId, i64> = HashMap::new();
    for detail in store.postings_detail(Some(period))? {
        if detail.account_kind == AccountKind::Expense {
            if let Some(category) = detail.category_id {
                *spent.entry(category).or_insert(0) += detail.amount.minor();
            }
        }
    }
    Ok(store
        .budgets()?
        .into_iter()
        .filter(|budget| budget.period_start == start && budget.amount.minor() > 0)
        .map(|budget| BudgetView {
            category_id: budget.category_id.to_string(),
            category_name: categories
                .get(&budget.category_id)
                .cloned()
                .unwrap_or_else(|| "Categoria eliminata".to_string()),
            amount_minor: budget.amount.minor(),
            spent_minor: spent.get(&budget.category_id).copied().unwrap_or(0),
        })
        .collect())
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
}
