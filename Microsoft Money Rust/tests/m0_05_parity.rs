//! Test differenziale M0-05: `canon/model` (legacy) → `cifra-domain`/`cifra-money`.
//!
//! Il test vive nel crate legacy perché è l'unico punto in cui le due
//! implementazioni possono incontrarsi senza che un crate `cifra-*` dipenda da
//! `legacy/`. Le dipendenze sono di solo sviluppo.
//!
//! La fixture è sintetica e versionata: nessun dato personale, nessun campione
//! `.mny`. L'output viene normalizzato in righe di partita doppia e confrontato
//! esattamente; gli importi passano anche da parsing e formattazione.

use std::collections::BTreeMap;
use std::fs;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use cifra_domain::{
    Account as CifraAccount, AccountId, AccountKind as CifraAccountKind, Category as CifraCategory,
    CategoryId, CategoryKind as CifraCategoryKind, EntryId, EntrySource, EntryStatus, JournalEntry,
    Posting,
};
use cifra_money::{Currency, Money as CifraMoney};
use microsoft_money_rust::model::{
    Account as OldAccount, AccountKind as OldAccountKind, Category as OldCategory,
    CategoryKind as OldCategoryKind, Transaction as OldTransaction,
};
use microsoft_money_rust::money::{format_money, parse_amount};

#[derive(Debug, Deserialize)]
struct Fixture {
    amounts: Vec<String>,
    accounts: Vec<FixtureAccount>,
    categories: Vec<FixtureCategory>,
    transactions: Vec<FixtureTransaction>,
}

#[derive(Debug, Deserialize)]
struct FixtureAccount {
    id: i64,
    name: String,
    kind: String,
    currency: String,
    opening: String,
}

#[derive(Debug, Deserialize)]
struct FixtureCategory {
    id: i64,
    name: String,
    kind: String,
}

#[derive(Debug, Deserialize)]
struct FixtureTransaction {
    id: i64,
    account: i64,
    date: String,
    amount: String,
    payee: String,
    category: Option<i64>,
    transfer_account: Option<i64>,
    memo: String,
}

/// Una riga di scrittura normalizzata: è il linguaggio comune delle due
/// implementazioni. `minor` è sempre in centesimi, `category` è il nome della
/// categoria analitica (assente sulle righe di giro).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Line {
    account: String,
    currency: String,
    minor: i64,
    category: Option<String>,
}

fn normalize_space(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn old_kind(value: &str) -> OldAccountKind {
    match value {
        "bank" => OldAccountKind::Bank,
        "cash" => OldAccountKind::Cash,
        "credit_card" => OldAccountKind::CreditCard,
        "investment" => OldAccountKind::Investment,
        "loan" => OldAccountKind::Loan,
        "asset" => OldAccountKind::Asset,
        other => panic!("tipo conto legacy non previsto: {other}"),
    }
}

fn new_kind(value: &str) -> CifraAccountKind {
    match value {
        "bank" | "cash" | "investment" | "asset" => CifraAccountKind::Asset,
        "credit_card" | "loan" => CifraAccountKind::Liability,
        "income" => CifraAccountKind::Income,
        "expense" => CifraAccountKind::Expense,
        other => panic!("tipo conto Cifra non previsto: {other}"),
    }
}

fn old_category_kind(value: &str) -> OldCategoryKind {
    match value {
        "expense" => OldCategoryKind::Expense,
        "income" => OldCategoryKind::Income,
        "transfer" => OldCategoryKind::Transfer,
        other => panic!("tipo categoria legacy non previsto: {other}"),
    }
}

fn new_category_kind(value: &str) -> CifraCategoryKind {
    match value {
        "expense" => CifraCategoryKind::Expense,
        "income" => CifraCategoryKind::Income,
        "transfer" => CifraCategoryKind::Transfer,
        other => panic!("tipo categoria Cifra non previsto: {other}"),
    }
}

fn load_fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/m0_05_parity.json");
    let text = fs::read_to_string(path).expect("fixture M0-05 leggibile");
    serde_json::from_str(&text).expect("fixture M0-05 valida")
}

/// Costruisce il modello legacy esattamente come lo userebbe `canon`: conti,
/// categorie e operazioni con importi in centesimi.
fn build_old(
    fixture: &Fixture,
) -> (
    BTreeMap<i64, OldAccount>,
    BTreeMap<i64, OldCategory>,
    Vec<OldTransaction>,
) {
    let mut accounts = BTreeMap::new();
    for item in &fixture.accounts {
        let mut account = OldAccount::new(&item.name, old_kind(&item.kind));
        account.id = item.id;
        account.currency = item.currency.clone();
        account.opening_balance =
            parse_amount(&item.opening).expect("saldo iniziale legacy leggibile");
        accounts.insert(item.id, account);
    }

    let mut categories = BTreeMap::new();
    for item in &fixture.categories {
        let mut category = OldCategory::new(&item.name, old_category_kind(&item.kind), None);
        category.id = item.id;
        categories.insert(item.id, category);
    }

    let transactions = fixture
        .transactions
        .iter()
        .map(|item| {
            let date = NaiveDate::parse_from_str(&item.date, "%Y-%m-%d")
                .expect("data fixture legacy valida");
            let amount = parse_amount(&item.amount).expect("importo legacy leggibile");
            let mut tx = OldTransaction::new(item.account, date, amount);
            tx.id = item.id;
            tx.payee = item.payee.clone();
            tx.category_id = item.category;
            tx.transfer_account_id = item.transfer_account;
            tx.memo = item.memo.clone();
            tx.cleared = true;
            tx
        })
        .collect();

    (accounts, categories, transactions)
}

/// Traduce la stessa fixture nel modello Cifra, con una scrittura in partita
/// doppia per ogni operazione. Il conto di contropartita segue la categoria
/// (spesa → conto spese, reddito → conto redditi), come nella migrazione.
fn build_new(
    fixture: &Fixture,
) -> (
    BTreeMap<i64, CifraAccount>,
    BTreeMap<i64, CifraCategory>,
    Vec<JournalEntry>,
) {
    let opened_on = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
    let mut accounts = BTreeMap::new();
    let mut account_ids = BTreeMap::new();
    for item in &fixture.accounts {
        let id = AccountId::new();
        let mut account =
            CifraAccount::new(new_kind(&item.kind), &item.name, Currency::EUR, opened_on);
        account.id = id;
        accounts.insert(item.id, account);
        account_ids.insert(item.id, id);
    }

    let mut categories = BTreeMap::new();
    let mut category_ids = BTreeMap::new();
    for item in &fixture.categories {
        let id = CategoryId::new();
        let mut category = CifraCategory::new(new_category_kind(&item.kind), &item.name);
        category.id = id;
        categories.insert(item.id, category);
        category_ids.insert(item.id, id);
    }

    // Nel modello legacy redditi e spese sono categorie, non conti: Cifra ha
    // bisogno dei conti economici corrispondenti, creati qui con lo stesso
    // nome della categoria per rendere il confronto leggibile.
    let income_category = fixture
        .categories
        .iter()
        .find(|c| c.kind == "income")
        .expect("categoria reddito nella fixture");
    let expense_category = fixture
        .categories
        .iter()
        .find(|c| c.kind == "expense")
        .expect("categoria spese nella fixture");
    let mut income_account = CifraAccount::new(
        CifraAccountKind::Income,
        &income_category.name,
        Currency::EUR,
        opened_on,
    );
    let mut expense_account = CifraAccount::new(
        CifraAccountKind::Expense,
        &expense_category.name,
        Currency::EUR,
        opened_on,
    );
    income_account.id = AccountId::new();
    expense_account.id = AccountId::new();
    accounts.insert(-1, income_account.clone());
    accounts.insert(-2, expense_account.clone());

    let mut entries = Vec::new();
    for item in &fixture.transactions {
        let date =
            NaiveDate::parse_from_str(&item.date, "%Y-%m-%d").expect("data fixture Cifra valida");
        let amount =
            CifraMoney::parse_it(&item.amount, Currency::EUR).expect("importo Cifra leggibile");
        let account_id = account_ids[&item.account];
        let entry_id = EntryId::new();

        let debit = Posting::new(entry_id, account_id, amount);

        let mut credit = if let Some(other) = item.transfer_account {
            if amount.minor() == 0 {
                panic!("giro a importo zero: la fixture non deve contenerlo");
            }
            Posting::new(entry_id, account_ids[&other], amount.checked_neg().unwrap())
        } else {
            let category = item
                .category
                .map(|id| &categories[&id])
                .expect("categoria presente sulle operazioni non di giro");
            let counter = match category.kind {
                CifraCategoryKind::Income => income_account.id,
                CifraCategoryKind::Expense => expense_account.id,
                _ => panic!("categoria di giro senza transfer_account"),
            };
            Posting::new(entry_id, counter, amount.checked_neg().unwrap())
        };
        credit.category_id = item.category.map(|id| category_ids[&id]);

        let entry = JournalEntry {
            id: entry_id,
            booked_on: date,
            value_on: date,
            payee_id: None,
            memo: item.memo.clone(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings: vec![debit, credit],
        };
        entry.validate().expect("scrittura Cifra bilanciata");
        entries.push(entry);
    }

    (accounts, categories, entries)
}

fn old_lines(
    accounts: &BTreeMap<i64, OldAccount>,
    categories: &BTreeMap<i64, OldCategory>,
    transactions: &[OldTransaction],
) -> Vec<Line> {
    let mut lines = Vec::new();
    for tx in transactions {
        let currency = accounts[&tx.account_id].currency.clone();
        lines.push(Line {
            account: accounts[&tx.account_id].name.clone(),
            currency: currency.clone(),
            minor: tx.amount.cents(),
            category: None,
        });

        let counter_name = match (tx.transfer_account_id, tx.category_id) {
            (Some(other), _) => accounts[&other].name.clone(),
            (None, Some(category)) => categories[&category].name.clone(),
            (None, None) => panic!("operazione legacy senza contropartita"),
        };
        let category_name = tx.category_id.map(|id| categories[&id].name.clone());
        lines.push(Line {
            account: counter_name,
            currency,
            minor: -tx.amount.cents(),
            category: category_name,
        });
    }
    lines.sort();
    lines
}

fn new_lines(
    accounts: &BTreeMap<i64, CifraAccount>,
    categories: &BTreeMap<i64, CifraCategory>,
    entries: &[JournalEntry],
) -> Vec<Line> {
    let account_names: BTreeMap<AccountId, &str> = accounts
        .values()
        .map(|account| (account.id, account.name.as_str()))
        .collect();
    let category_names: BTreeMap<CategoryId, &str> = categories
        .values()
        .map(|category| (category.id, category.name.as_str()))
        .collect();

    let mut lines = Vec::new();
    for entry in entries {
        for posting in &entry.postings {
            lines.push(Line {
                account: account_names[&posting.account_id].to_string(),
                currency: posting.amount.currency().code().to_string(),
                minor: posting.amount.minor(),
                category: posting
                    .category_id
                    .map(|id| category_names[&id].to_string()),
            });
        }
    }
    lines.sort();
    lines
}

#[test]
fn m0_05_importi_parse_e_formato_coincidono() {
    let fixture = load_fixture();
    for raw in &fixture.amounts {
        let old = parse_amount(raw).unwrap_or_else(|| panic!("legacy non legge {raw:?}"));
        let new = CifraMoney::parse_it(raw, Currency::EUR)
            .unwrap_or_else(|e| panic!("Cifra non legge {raw:?}: {e}"));
        assert_eq!(old.cents(), new.minor(), "importo diverso per {raw:?}");
        assert_eq!(
            normalize_space(&format_money(old, "EUR")),
            normalize_space(&new.format_it()),
            "formato diverso per {raw:?}"
        );
    }
}

#[test]
fn m0_05_scritture_e_saldi_coincidono() {
    let fixture = load_fixture();
    let (old_accounts, old_categories, old_transactions) = build_old(&fixture);
    let (new_accounts, new_categories, new_entries) = build_new(&fixture);

    let old = old_lines(&old_accounts, &old_categories, &old_transactions);
    let new = new_lines(&new_accounts, &new_categories, &new_entries);
    assert_eq!(old, new, "le due implementazioni divergono");

    // I saldi iniziali sono lette dalle stesse stringhe e devono coincidere.
    for item in &fixture.accounts {
        let old = old_accounts[&item.id].opening_balance.cents();
        let new = CifraMoney::parse_it(&item.opening, Currency::EUR)
            .expect("saldo Cifra")
            .minor();
        assert_eq!(old, new, "saldo iniziale diverso per {}", item.name);
    }

    // Ogni scrittura Cifra è bilanciata e il totale legacy per conto coincide
    // con la somma delle righe Cifra dello stesso conto.
    let mut old_totals: BTreeMap<&str, i64> = BTreeMap::new();
    for line in &old {
        *old_totals.entry(line.account.as_str()).or_default() += line.minor;
    }
    let mut new_totals: BTreeMap<&str, i64> = BTreeMap::new();
    for line in &new {
        *new_totals.entry(line.account.as_str()).or_default() += line.minor;
    }
    assert_eq!(old_totals, new_totals);
}
