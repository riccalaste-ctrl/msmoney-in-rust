//! storage.rs — persistenza SQLite nativa (nessun Jet, MSISAM, MDAC o ODBC).
//!
//! Il database dell'utente vive in `%LOCALAPPDATA%\Money2000Rust\money.db`
//! (oppure nella cartella indicata da `MONEY2000RUST_HOME`). Al primo avvio
//! viene popolato con i dati reali estratti da `sample.mny` (seed incorporato).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::{Datelike, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};

use crate::engine::loans::AmortRow;
use crate::model::*;
use crate::money::{Money, Price};

/// Impostazione che segna avvenuta la conversione dei prezzi da centesimi a
/// millesimi (vedi `init_schema`).
const PRICES_MILLI_KEY: &str = "prices_milli";

/// Percorso della cartella dati dell'utente: la regola vive in `paths`.
pub fn data_dir() -> PathBuf {
    crate::paths::data_dir()
}

/// Archivio aperto l'ultima volta. Il file vive accanto ai dati e non nel
/// database: serve a riaprire `prova.db` dopo «Nuovo file», senza toccare
/// `money.db` né il percorso forzato da `MONEY2000_DB`.
const CURRENT_DB: &str = "last_archive.txt";

pub fn current_db_path() -> Option<PathBuf> {
    let text = fs::read_to_string(data_dir().join(CURRENT_DB)).ok()?;
    let path = PathBuf::from(text.trim());
    let is_db = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("db"))
        .unwrap_or(false);
    (is_db && path.is_file()).then_some(path)
}

pub fn set_current_db(path: &Path) {
    let _ = fs::write(data_dir().join(CURRENT_DB), path.to_string_lossy().as_bytes());
}

pub fn default_db_path() -> PathBuf {
    current_db_path().unwrap_or_else(|| data_dir().join("money.db"))
}

/// Seed incorporato nell'eseguibile: 11 conti, 106 categorie, 701 operazioni,
/// 62 titoli, 5 posizioni e il budget del file di esempio originale.
pub const SEED_JSON: &str = include_str!("../assets/seed.json");

pub struct Db {
    pub conn: Connection,
    pub path: PathBuf,
}

/// Campo su cui agisce "Trova e sostituisci" (Strumenti).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextTarget {
    Payee,
    Memo,
    Category,
}

impl TextTarget {
    pub fn label(self) -> &'static str {
        match self {
            TextTarget::Payee => "Descrizione / beneficiario",
            TextTarget::Memo => "Memo",
            TextTarget::Category => "Nome della categoria",
        }
    }
}

/// Sostituisce `find` con `replace` in `text` rispettando maiuscole e confini
/// di parola. Restituisce `None` quando non c'è nulla da sostituire.
///
/// I confini di parola sono valutati sui caratteri alfanumerici (comprese le
/// lettere accentate): in "Affitto" la parola "affitto" è intera, in
/// "Affittuario" no.
pub fn replace_in_text(
    text: &str,
    find: &str,
    replace: &str,
    case_sensitive: bool,
    whole_word: bool,
) -> Option<String> {
    if find.is_empty() {
        return None;
    }
    let hay: Vec<char> = text.chars().collect();
    let needle: Vec<char> = if case_sensitive {
        find.chars().collect()
    } else {
        find.to_lowercase().chars().collect()
    };
    let n = needle.len();
    if n == 0 || hay.len() < n {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    let mut hit = false;
    while i < hay.len() {
        let fits = i + n <= hay.len();
        let mut same = fits;
        if same {
            for k in 0..n {
                let c = if case_sensitive {
                    hay[i + k]
                } else {
                    hay[i + k].to_lowercase().next().unwrap_or(hay[i + k])
                };
                if c != needle[k] {
                    same = false;
                    break;
                }
            }
        }
        if same && whole_word {
            let before = if i == 0 {
                None
            } else {
                Some(hay[i - 1])
            };
            let after = hay.get(i + n).copied();
            same = before.map_or(true, |c| !c.is_alphanumeric())
                && after.map_or(true, |c| !c.is_alphanumeric());
        }
        if same {
            out.push_str(replace);
            i += n;
            hit = true;
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }
    if hit {
        Some(out)
    } else {
        None
    }
}

#[derive(serde::Deserialize)]
struct SeedAccount {
    id: i64,
    name: String,
    kind: String,
    currency: String,
    opening_balance_cents: i64,
}

#[derive(serde::Deserialize)]
struct SeedCategory {
    id: i64,
    name: String,
    kind: String,
    parent_id: Option<i64>,
}

#[derive(serde::Deserialize)]
struct SeedTransaction {
    id: i64,
    account_id: i64,
    date: String,
    amount_cents: i64,
    #[serde(default)]
    payee: String,
    category_id: Option<i64>,
    #[serde(default)]
    memo: String,
    #[serde(default)]
    cleared: bool,
    #[serde(default)]
    number: String,
    transfer_account_id: Option<i64>,
    security_id: Option<i64>,
}

#[derive(serde::Deserialize)]
struct SeedSecurity {
    id: i64,
    symbol: String,
    name: String,
    #[serde(default)]
    kind: String,
}

#[derive(serde::Deserialize)]
struct SeedHolding {
    id: i64,
    account_id: i64,
    security_id: i64,
    shares: f64,
    price_cents: i64,
    date: String,
}

#[derive(serde::Deserialize)]
struct SeedBudget {
    category_id: i64,
    month: String,
    amount_cents: i64,
}

#[derive(serde::Deserialize)]
struct Seed {
    accounts: Vec<SeedAccount>,
    categories: Vec<SeedCategory>,
    transactions: Vec<SeedTransaction>,
    securities: Vec<SeedSecurity>,
    holdings: Vec<SeedHolding>,
    budgets: Vec<SeedBudget>,
}

impl Db {
    /// Apre (o crea) il database dal percorso indicato e applica il seed se vuoto.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).ok();
            }
        }
        // Il seed si applica solo alla prima creazione: un archivio vuoto
        // creato con «Nuovo file» deve restare vuoto anche dopo essere stato
        // chiuso e riaperto.
        let existed = path.exists();
        let conn = Connection::open(&path)
            .with_context(|| format!("impossibile aprire il database {}", path.display()))?;
        let mut db = Db { conn, path };
        db.init_schema()?;
        db.load_saved_fx();
        if !existed && db.count("accounts")? == 0 {
            db.seed_from_json(SEED_JSON)?;
        }
        Ok(db)
    }

    /// Database in memoria usato dai test (seed opzionale).
    pub fn memory(seed: bool) -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let mut db = Db { conn, path: PathBuf::from(":memory:") };
        db.init_schema()?;
        if seed {
            db.seed_from_json(SEED_JSON)?;
        }
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS accounts(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'bank',
                currency TEXT NOT NULL DEFAULT 'ITL',
                opening_balance INTEGER NOT NULL DEFAULT 0,
                number TEXT NOT NULL DEFAULT '',
                institution TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT '',
                closed INTEGER NOT NULL DEFAULT 0,
                taxable INTEGER NOT NULL DEFAULT 0,
                purchased_on TEXT,
                linked_account_id INTEGER,
                retirement INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS categories(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'spesa',
                parent_id INTEGER REFERENCES categories(id) ON DELETE SET NULL
            );
            CREATE TABLE IF NOT EXISTS transactions(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                amount INTEGER NOT NULL,
                payee TEXT NOT NULL DEFAULT '',
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                memo TEXT NOT NULL DEFAULT '',
                number TEXT NOT NULL DEFAULT '',
                cleared INTEGER NOT NULL DEFAULT 0,
                transfer_account_id INTEGER,
                security_id INTEGER,
                shares REAL NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_tx_account_date ON transactions(account_id, date);
            CREATE TABLE IF NOT EXISTS tx_splits(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                amount INTEGER NOT NULL,
                memo TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_tx_splits ON tx_splits(transaction_id);
            CREATE INDEX IF NOT EXISTS idx_tx_category ON transactions(category_id);
            CREATE TABLE IF NOT EXISTS securities(
                id INTEGER PRIMARY KEY,
                symbol TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL DEFAULT '',
                kind TEXT NOT NULL DEFAULT 'titolo',
                price INTEGER NOT NULL DEFAULT 0,
                prev_close INTEGER NOT NULL DEFAULT 0,
                prev_year_close INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS security_details(
                security_id INTEGER PRIMARY KEY REFERENCES securities(id) ON DELETE CASCADE,
                data TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS holdings(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                security_id INTEGER NOT NULL REFERENCES securities(id) ON DELETE CASCADE,
                shares REAL NOT NULL DEFAULT 0,
                cost_basis INTEGER NOT NULL DEFAULT 0,
                date TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS budgets(
                category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
                month TEXT NOT NULL,
                amount INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(category_id, month)
            );
            CREATE TABLE IF NOT EXISTS scheduled(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                due_date TEXT NOT NULL,
                amount INTEGER NOT NULL DEFAULT 0,
                payee TEXT NOT NULL DEFAULT '',
                category_id INTEGER,
                recurrence TEXT NOT NULL DEFAULT '',
                memo TEXT NOT NULL DEFAULT '',
                anchor_day INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS scheduled_splits(
                id INTEGER PRIMARY KEY,
                scheduled_id INTEGER NOT NULL REFERENCES scheduled(id) ON DELETE CASCADE,
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                amount INTEGER NOT NULL DEFAULT 0,
                memo TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_scheduled_splits ON scheduled_splits(scheduled_id);
            CREATE TABLE IF NOT EXISTS loan_terms(
                account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
                principal INTEGER NOT NULL,
                annual_rate REAL NOT NULL,
                months INTEGER NOT NULL,
                method TEXT NOT NULL,
                start_date TEXT NOT NULL,
                extra_payment INTEGER NOT NULL DEFAULT 0,
                paid INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS loan_plan(
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                date TEXT NOT NULL,
                payment INTEGER NOT NULL,
                interest INTEGER NOT NULL,
                principal INTEGER NOT NULL,
                balance INTEGER NOT NULL,
                PRIMARY KEY(account_id, position)
            );
            CREATE TABLE IF NOT EXISTS investment_tx(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                security_id INTEGER NOT NULL REFERENCES securities(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'buy',
                shares REAL NOT NULL DEFAULT 0,
                price INTEGER NOT NULL DEFAULT 0,
                fee INTEGER NOT NULL DEFAULT 0,
                amount INTEGER NOT NULL DEFAULT 0,
                memo TEXT NOT NULL DEFAULT '',
                tx_id INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_invest_account ON investment_tx(account_id, security_id, date);
            CREATE TABLE IF NOT EXISTS parties(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                vat_number TEXT NOT NULL DEFAULT '',
                tax_code TEXT NOT NULL DEFAULT '',
                address TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                supplier INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS invoices(
                id INTEGER PRIMARY KEY,
                kind TEXT NOT NULL DEFAULT 'sale',
                party_id INTEGER REFERENCES parties(id) ON DELETE SET NULL,
                number TEXT NOT NULL DEFAULT '',
                date TEXT NOT NULL,
                due_date TEXT NOT NULL,
                paid INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS invoice_lines(
                id INTEGER PRIMARY KEY,
                invoice_id INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                description TEXT NOT NULL DEFAULT '',
                quantity REAL NOT NULL DEFAULT 1,
                unit_price INTEGER NOT NULL DEFAULT 0,
                vat_rate REAL NOT NULL DEFAULT 22
            );
            CREATE TABLE IF NOT EXISTS ofx_import(
                account_id INTEGER NOT NULL,
                fitid TEXT NOT NULL,
                tx_id INTEGER,
                imported TEXT NOT NULL DEFAULT '',
                PRIMARY KEY(account_id, fitid)
            );
            CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS archive(
                id INTEGER PRIMARY KEY,
                created TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT '',
                payload TEXT NOT NULL
            );
            "#,
        )?;
        // Migrazioni additive: i database già esistenti non hanno le colonne
        // delle scadenze ricorrenti, quindi vanno aggiunte senza ricreare la
        // tabella (che contiene i dati dell'utente).
        self.ensure_column("scheduled", "every", "INTEGER NOT NULL DEFAULT 1")?;
        self.ensure_column("scheduled", "anchor_day", "INTEGER NOT NULL DEFAULT 0")?;
        self.ensure_column("scheduled", "remaining", "INTEGER")?;
        self.ensure_column("scheduled", "auto", "INTEGER NOT NULL DEFAULT 0")?;
        self.ensure_column("scheduled", "notice", "INTEGER NOT NULL DEFAULT 7")?;
        // Gli archivi già scritti non hanno l'ancoraggio: il giorno della rata
        // in scadenza è la migliore approssimazione del giorno d'origine.
        self.conn.execute(
            "UPDATE scheduled SET anchor_day = CAST(substr(due_date, 9, 2) AS INTEGER)
             WHERE anchor_day = 0 AND length(due_date) = 10",
            [],
        )?;
        // Campi della creazione guidata conto: anche i database già creati
        // devono conservare situazione fiscale e data di acquisto.
        self.ensure_column("accounts", "taxable", "INTEGER NOT NULL DEFAULT 0")?;
        self.ensure_column("accounts", "purchased_on", "TEXT")?;
        self.ensure_column("accounts", "linked_account_id", "INTEGER")?;
        self.ensure_column("accounts", "retirement", "INTEGER NOT NULL DEFAULT 0")?;
        // I prezzi passano dai centesimi ai millesimi (tre decimali): la
        // conversione si fa una volta sola, altrimenti 744,87 diventerebbe
        // 74,487 a ogni apertura.
        self.ensure_column(
            "securities",
            "prev_year_close",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        if self.setting(PRICES_MILLI_KEY).is_none() {
            self.conn.execute(
                "UPDATE securities SET price=price*10, prev_close=prev_close*10,
                 prev_year_close=prev_year_close*10",
                [],
            )?;
            self.conn.execute(
                "INSERT OR REPLACE INTO settings(key,value) VALUES(?1,'1')",
                params![PRICES_MILLI_KEY],
            )?;
        }
        Ok(())
    }

    /// Aggiunge una colonna se non esiste già (migrazione idempotente).
    fn ensure_column(&self, table: &str, column: &str, decl: &str) -> Result<()> {
        let mut st = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let names = st
            .query_map([], |r| r.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if !names.iter().any(|n| n.eq_ignore_ascii_case(column)) {
            self.conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {column} {decl}"),
                [],
            )?;
        }
        Ok(())
    }

    fn count(&self, table: &str) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |r| r.get(0))?;
        Ok(n as usize)
    }

    /// Importa un seed JSON nella base vuota.
    pub fn seed_from_json(&mut self, json: &str) -> Result<()> {
        let seed: Seed = serde_json::from_str(json).context("seed JSON non valido")?;
        let tx = self.conn.transaction()?;
        for a in &seed.accounts {
            tx.execute(
                "INSERT OR REPLACE INTO accounts(id,name,kind,currency,opening_balance,number,institution,note,closed)
                 VALUES(?1,?2,?3,?4,?5,'','','',0)",
                params![a.id, a.name, a.kind, a.currency, a.opening_balance_cents],
            )?;
        }
        for c in &seed.categories {
            tx.execute(
                "INSERT OR REPLACE INTO categories(id,name,kind,parent_id) VALUES(?1,?2,?3,?4)",
                params![c.id, c.name, c.kind, c.parent_id],
            )?;
        }
        for s in &seed.securities {
            tx.execute(
                "INSERT OR REPLACE INTO securities(id,symbol,name,kind,price,prev_close) VALUES(?1,?2,?3,?4,0,0)",
                params![s.id, s.symbol, s.name, s.kind],
            )?;
        }
        for t in &seed.transactions {
            tx.execute(
                "INSERT OR REPLACE INTO transactions(id,account_id,date,amount,payee,category_id,memo,number,cleared,transfer_account_id,security_id,shares)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,0)",
                params![
                    t.id, t.account_id, t.date, t.amount_cents, t.payee, t.category_id,
                    t.memo, t.number, t.cleared as i32, t.transfer_account_id, t.security_id
                ],
            )?;
        }
        for h in &seed.holdings {
            tx.execute(
                "INSERT OR REPLACE INTO holdings(id,account_id,security_id,shares,cost_basis,date)
                 VALUES(?1,?2,?3,?4,?5,?6)",
                params![
                    h.id, h.account_id, h.security_id, h.shares,
                    (h.price_cents as f64 * h.shares).round() as i64, h.date
                ],
            )?;
            // Il seed parla in centesimi, la colonna in millesimi.
            tx.execute(
                "UPDATE securities SET price=?1 WHERE id=?2",
                params![h.price_cents * 10, h.security_id],
            )?;
        }
        for b in &seed.budgets {
            tx.execute(
                "INSERT OR REPLACE INTO budgets(category_id,month,amount) VALUES(?1,?2,?3)",
                params![b.category_id, b.month, b.amount_cents],
            )?;
        }
        tx.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('seed_source',?1)",
            params!["Microsoft Money 2000 Professional ITA — sample.mny"],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Svuota i dati utente e ricarica il seed originale.
    pub fn reset_to_seed(&mut self) -> Result<()> {
        self.conn.execute_batch(
            "DELETE FROM transactions; DELETE FROM holdings; DELETE FROM budgets;
             DELETE FROM securities; DELETE FROM categories; DELETE FROM accounts;
             DELETE FROM scheduled_splits; DELETE FROM scheduled; DELETE FROM loan_plan; DELETE FROM loan_terms;
             DELETE FROM investment_tx; DELETE FROM invoice_lines; DELETE FROM invoices;
             DELETE FROM parties; DELETE FROM ofx_import;",
        )?;
        self.seed_from_json(SEED_JSON)
    }

    // ---------------------------------------------------------------- conti

    pub fn accounts(&self) -> Result<Vec<Account>> {
        let mut st = self.conn.prepare(
            "SELECT id,name,kind,currency,opening_balance,number,institution,note,closed,taxable,
                    purchased_on,linked_account_id,retirement
             FROM accounts ORDER BY id",
        )?;
        let rows = st.query_map([], |r| {
            Ok(Account {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: AccountKind::parse(&r.get::<_, String>(2)?),
                currency: r.get(3)?,
                opening_balance: Money::from_cents(r.get(4)?),
                number: r.get(5)?,
                institution: r.get(6)?,
                note: r.get(7)?,
                closed: r.get::<_, i32>(8)? != 0,
                taxable: r.get::<_, i32>(9)? != 0,
                purchased_on: r
                    .get::<_, Option<String>>(10)?
                    .and_then(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok()),
                linked_account_id: r.get(11)?,
                retirement: r.get::<_, i32>(12)? != 0,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn account(&self, id: i64) -> Result<Option<Account>> {
        Ok(self.accounts()?.into_iter().find(|a| a.id == id))
    }

    pub fn save_account(&self, a: &mut Account) -> Result<i64> {
        if a.id == 0 {
            self.conn.execute(
                "INSERT INTO accounts(name,kind,currency,opening_balance,number,institution,note,closed,taxable,purchased_on,linked_account_id,retirement)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    a.name, a.kind.as_str(), a.currency, a.opening_balance.cents(),
                    a.number, a.institution, a.note, a.closed as i32, a.taxable as i32,
                    a.purchased_on.map(|d| d.format("%Y-%m-%d").to_string()),
                    a.linked_account_id, a.retirement as i32
                ],
            )?;
            a.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE accounts SET name=?1,kind=?2,currency=?3,opening_balance=?4,number=?5,
                 institution=?6,note=?7,closed=?8,taxable=?9,purchased_on=?10,
                 linked_account_id=?11,retirement=?12 WHERE id=?13",
                params![
                    a.name, a.kind.as_str(), a.currency, a.opening_balance.cents(),
                    a.number, a.institution, a.note, a.closed as i32, a.taxable as i32,
                    a.purchased_on.map(|d| d.format("%Y-%m-%d").to_string()),
                    a.linked_account_id, a.retirement as i32, a.id
                ],
            )?;
        }
        Ok(a.id)
    }

    /// Elimina un conto e le sue operazioni (il chiamante deve confermare).
    pub fn delete_account(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM accounts WHERE id=?1", params![id])?;
        Ok(())
    }

    /// Saldo conto = saldo iniziale + somma operazioni.
    pub fn balance(&self, account_id: i64) -> Result<Money> {
        let opening: i64 = self
            .conn
            .query_row(
                "SELECT opening_balance FROM accounts WHERE id=?1",
                params![account_id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let sum: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(amount),0) FROM transactions WHERE account_id=?1",
            params![account_id],
            |r| r.get(0),
        )?;
        Ok(Money::from_cents(opening + sum))
    }

    /// I conti come li mostra un elenco: i conti di cassa collegati a un conto
    /// investimenti (`hacctRel`) non sono righe proprie — la loro liquidità è
    /// già dentro il conto che li possiede.
    pub fn listed_accounts(&self) -> Result<Vec<Account>> {
        let accounts = self.accounts()?;
        let folded: Vec<i64> = accounts
            .iter()
            .filter(|a| a.kind == AccountKind::Investment)
            .filter_map(|a| a.linked_account_id)
            .collect();
        Ok(accounts
            .into_iter()
            .filter(|a| !folded.contains(&a.id))
            .collect())
    }

    /// Saldo che un elenco di conti mostra accanto al nome e somma nei suoi
    /// totali: il conto più la sua gamba di cassa collegata (`hacctRel`),
    /// oppure `None` quando il tipo non entra nel patrimonio.
    ///
    /// È l'unico posto dove la regola si applica: elenco dei conti, subtotali
    /// dell'area Investimenti e riepilogo leggono da qui, così due pagine non
    /// possono più mostrare due totali diversi per lo stesso archivio.
    pub fn listed_balance(&self, account: &Account) -> Result<Option<Money>> {
        if !account.kind.enters_net_worth() {
            return Ok(None);
        }
        let mut total = self.balance(account.id)?;
        if let Some(cash) = account.linked_account_id {
            total += self.balance(cash)?;
        }
        Ok(Some(total))
    }

    /// Totale di un elenco, con la stessa regola di `listed_balance`.
    pub fn listed_total(&self, accounts: &[Account]) -> Result<Money> {
        let mut total = Money::ZERO;
        for account in accounts {
            if let Some(value) = self.listed_balance(account)? {
                total += value;
            }
        }
        Ok(total)
    }

    // ------------------------------------------------------------ categorie

    pub fn categories(&self) -> Result<Vec<Category>> {
        let mut st = self
            .conn
            .prepare("SELECT id,name,kind,parent_id FROM categories ORDER BY name COLLATE NOCASE")?;
        let rows = st.query_map([], |r| {
            Ok(Category {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: CategoryKind::parse(&r.get::<_, String>(2)?),
                parent_id: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn category_map(&self) -> Result<HashMap<i64, Category>> {
        Ok(self.categories()?.into_iter().map(|c| (c.id, c)).collect())
    }

    pub fn save_category(&self, c: &mut Category) -> Result<i64> {
        if c.id == 0 {
            self.conn.execute(
                "INSERT INTO categories(name,kind,parent_id) VALUES(?1,?2,?3)",
                params![c.name, c.kind.as_str(), c.parent_id],
            )?;
            c.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE categories SET name=?1,kind=?2,parent_id=?3 WHERE id=?4",
                params![c.name, c.kind.as_str(), c.parent_id, c.id],
            )?;
        }
        Ok(c.id)
    }

    pub fn delete_category(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM categories WHERE id=?1", params![id])?;
        Ok(())
    }

    // ----------------------------------------------------------- operazioni

    pub fn transaction(&self, id: i64) -> Result<Option<Transaction>> {
        let mut st = self.conn.prepare(
            "SELECT id,account_id,date,amount,payee,category_id,memo,number,cleared,
                    transfer_account_id,security_id,shares FROM transactions WHERE id=?1",
        )?;
        let row = st
            .query_row(params![id], Self::row_to_tx)
            .optional()?;
        Ok(row)
    }

    fn row_to_tx(r: &rusqlite::Row<'_>) -> rusqlite::Result<Transaction> {
        let date: String = r.get(2)?;
        let shares: f64 = r.get(11)?;
        Ok(Transaction {
            id: r.get(0)?,
            account_id: r.get(1)?,
            date: parse_date(&date).unwrap_or_else(today),
            amount: Money::from_cents(r.get(3)?),
            payee: r.get(4)?,
            category_id: r.get(5)?,
            memo: r.get(6)?,
            number: r.get(7)?,
            cleared: r.get::<_, i32>(8)? != 0,
            transfer_account_id: r.get(9)?,
            security_id: r.get(10)?,
            shares,
        })
    }

    /// Righe di frazionamento di un'operazione.
    pub fn splits_for(&self, transaction_id: i64) -> Result<Vec<SplitLine>> {
        let mut st = self.conn.prepare(
            "SELECT id,transaction_id,category_id,amount,memo FROM tx_splits
             WHERE transaction_id=?1 ORDER BY id",
        )?;
        let rows = st.query_map(params![transaction_id], |r| {
            Ok(SplitLine {
                id: r.get(0)?,
                transaction_id: r.get(1)?,
                category_id: r.get(2)?,
                amount: Money::from_cents(r.get(3)?),
                memo: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Tutti i frazionamenti, raggruppati per operazione.
    pub fn all_splits(&self) -> Result<HashMap<i64, Vec<SplitLine>>> {
        let mut st = self.conn.prepare(
            "SELECT id,transaction_id,category_id,amount,memo FROM tx_splits ORDER BY id",
        )?;
        let rows = st.query_map([], |r| {
            Ok(SplitLine {
                id: r.get(0)?,
                transaction_id: r.get(1)?,
                category_id: r.get(2)?,
                amount: Money::from_cents(r.get(3)?),
                memo: r.get(4)?,
            })
        })?;
        let mut out: HashMap<i64, Vec<SplitLine>> = HashMap::new();
        for row in rows {
            let line = row?;
            out.entry(line.transaction_id).or_default().push(line);
        }
        Ok(out)
    }

    /// Sostituisce le righe di frazionamento di un'operazione.
    pub fn set_splits(&self, transaction_id: i64, lines: &[SplitLine]) -> Result<()> {
        self.conn.execute(
            "DELETE FROM tx_splits WHERE transaction_id=?1",
            params![transaction_id],
        )?;
        for line in lines {
            self.conn.execute(
                "INSERT INTO tx_splits(transaction_id,category_id,amount,memo)
                 VALUES(?1,?2,?3,?4)",
                params![
                    transaction_id,
                    line.category_id,
                    line.amount.cents(),
                    line.memo
                ],
            )?;
        }
        Ok(())
    }

    pub fn save_transaction(&self, t: &mut Transaction) -> Result<i64> {
        if t.id == 0 {
            self.conn.execute(
                "INSERT INTO transactions(account_id,date,amount,payee,category_id,memo,number,
                 cleared,transfer_account_id,security_id,shares)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                params![
                    t.account_id, t.date.to_string(), t.amount.cents(), t.payee, t.category_id,
                    t.memo, t.number, t.cleared as i32, t.transfer_account_id, t.security_id,
                    t.shares
                ],
            )?;
            t.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE transactions SET account_id=?1,date=?2,amount=?3,payee=?4,category_id=?5,
                 memo=?6,number=?7,cleared=?8,transfer_account_id=?9,security_id=?10,shares=?11
                 WHERE id=?12",
                params![
                    t.account_id, t.date.to_string(), t.amount.cents(), t.payee, t.category_id,
                    t.memo, t.number, t.cleared as i32, t.transfer_account_id, t.security_id,
                    t.shares, t.id
                ],
            )?;
        }
        Ok(t.id)
    }

    pub fn delete_transaction(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM transactions WHERE id=?1", params![id])?;
        Ok(())
    }

    /// Imposta lo stato di riconciliazione di un'operazione.
    pub fn set_cleared(&self, id: i64, cleared: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE transactions SET cleared=?1 WHERE id=?2",
            params![cleared as i32, id],
        )?;
        Ok(())
    }

    /// Operazioni filtrate, ordinate per data decrescente, con saldo progressivo
    /// calcolato per conto (solo quando il filtro è su un singolo conto).
    pub fn transactions(&self, filter: &TxFilter) -> Result<Vec<TransactionView>> {
        let cat = self.category_map()?;
        let accounts = self.accounts()?;
        let account_names: HashMap<i64, String> =
            accounts.iter().map(|a| (a.id, a.name.clone())).collect();

        let mut sql = String::from(
            "SELECT t.id,t.account_id,t.date,t.amount,t.payee,t.category_id,t.memo,t.number,
                    t.cleared,t.transfer_account_id,t.security_id,t.shares
             FROM transactions t WHERE 1=1",
        );
        let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        if let Some(a) = filter.account_id {
            sql.push_str(" AND t.account_id=?");
            args.push(Box::new(a));
        }
        if let Some(c) = filter.category_id {
            sql.push_str(" AND t.category_id=?");
            args.push(Box::new(c));
        }
        if let Some(d) = filter.from {
            sql.push_str(" AND t.date>=?");
            args.push(Box::new(d.to_string()));
        }
        if let Some(d) = filter.to {
            sql.push_str(" AND t.date<=?");
            args.push(Box::new(d.to_string()));
        }
        if !filter.text.trim().is_empty() {
            sql.push_str(
                " AND (t.payee LIKE ?1x OR t.memo LIKE ?1x OR t.number LIKE ?1x \
                 OR EXISTS(SELECT 1 FROM categories c WHERE c.id=t.category_id AND c.name LIKE ?1x))"
                    .replace("?1x", "?")
                    .as_str(),
            );
            args.push(Box::new(format!("%{}%", filter.text.trim())));
        }
        sql.push_str(" ORDER BY t.date ASC, t.id ASC");
        let mut st = self.conn.prepare(&sql)?;
        let refs: Vec<&dyn rusqlite::ToSql> = args.iter().map(|b| b.as_ref()).collect();
        let txs = st
            .query_map(refs.as_slice(), Self::row_to_tx)?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut running: HashMap<i64, Money> = HashMap::new();
        if let Some(aid) = filter.account_id {
            if let Some(acc) = accounts.iter().find(|a| a.id == aid) {
                running.insert(aid, acc.opening_balance);
            }
        }
        let mut views: Vec<TransactionView> = Vec::with_capacity(txs.len());
        let split_map = self.all_splits()?;
        for tx in txs {
            let account_name = account_names.get(&tx.account_id).cloned().unwrap_or_default();
            let splits = split_map.get(&tx.id).cloned().unwrap_or_default();
            let category_name = if splits.is_empty() {
                tx.category_id
                    .and_then(|id| cat.get(&id))
                    .map(|c| c.name.clone())
                    .unwrap_or_default()
            } else if splits.len() == 1 {
                splits[0]
                    .category_id
                    .and_then(|id| cat.get(&id))
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Frazionata".into())
            } else {
                format!("Frazionata ({} voci)", splits.len())
            };
            let transfer_name = tx
                .transfer_account_id
                .and_then(|id| account_names.get(&id))
                .cloned()
                .unwrap_or_default();
            let bal = running.entry(tx.account_id).or_insert(Money::ZERO);
            *bal += tx.amount;
            let running_balance = if filter.account_id.is_some() { *bal } else { Money::ZERO };
            views.push(TransactionView {
                tx,
                account_name,
                category_name,
                transfer_name,
                running_balance,
                splits,
            });
        }
        views.reverse();
        if let Some(limit) = filter.limit {
            views.truncate(limit);
        }
        Ok(views)
    }

    /// Ultimo mese ("AAAA-MM") con almeno un'operazione registrata.
    pub fn latest_transaction_month(&self) -> Option<String> {
        self.conn
            .query_row("SELECT MAX(date) FROM transactions", [], |r| r.get::<_, Option<String>>(0))
            .ok()
            .flatten()
            .and_then(|d| d.get(0..7).map(|s| s.to_string()))
    }

    /// Ultimo anno con operazioni registrate.
    pub fn latest_transaction_year(&self) -> Option<i32> {
        self.latest_transaction_month()
            .and_then(|m| m.get(0..4).and_then(|y| y.parse().ok()))
    }

    /// Ultimo mese con un'operazione categorizzata. I trasferimenti fra conti
    /// non hanno categoria e non entrano in entrate e uscite: un archivio che
    /// finisce con quelli mostrerebbe rendiconti a zero.
    pub fn latest_categorized_month(&self) -> Option<String> {
        self.conn
            .query_row(
                "SELECT MAX(date) FROM transactions WHERE category_id IS NOT NULL",
                [],
                |r| r.get::<_, Option<String>>(0),
            )
            .ok()
            .flatten()
            .and_then(|d| d.get(0..7).map(|s| s.to_string()))
    }

    /// Ultimo anno con un'operazione categorizzata.
    pub fn latest_categorized_year(&self) -> Option<i32> {
        self.latest_categorized_month()
            .and_then(|m| m.get(0..4).and_then(|y| y.parse().ok()))
    }

    /// Entrate e uscite di un mese.
    pub fn month_totals(&self, month: &str) -> Result<(Money, Money)> {
        let (from, to) = month_bounds(month);
        let (income, expense): (i64, i64) = self.conn.query_row(
            "SELECT COALESCE(SUM(CASE WHEN amount>0 THEN amount ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN amount<0 THEN -amount ELSE 0 END),0)
             FROM transactions WHERE date>=?1 AND date<=?2",
            params![from.to_string(), to.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok((Money::from_cents(income), Money::from_cents(expense)))
    }

    pub fn recent_transactions(&self, limit: usize) -> Result<Vec<TransactionView>> {
        self.transactions(&TxFilter { limit: Some(limit), ..Default::default() })
    }

    // ------------------------------------------------------------- titoli

    pub fn securities(&self) -> Result<Vec<Security>> {
        let mut st = self.conn.prepare(
            "SELECT id,symbol,name,kind,price,prev_close,prev_year_close FROM securities
             ORDER BY symbol COLLATE NOCASE",
        )?;
        let rows = st.query_map([], |r| {
            Ok(Security {
                id: r.get(0)?,
                symbol: r.get(1)?,
                name: r.get(2)?,
                kind: r.get(3)?,
                price: Price::from_milli(r.get(4)?),
                prev_close: Price::from_milli(r.get(5)?),
                prev_year_close: Price::from_milli(r.get(6)?),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Dettagli del wizard titoli (paese, cedola, maturità, classe): stanno
    /// separati dalla quotazione, che ha una tabella sua.
    pub fn save_security_details(&self, id: i64, data: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO security_details(security_id,data) VALUES(?1,?2)
             ON CONFLICT(security_id) DO UPDATE SET data=excluded.data",
            params![id, data],
        )?;
        Ok(())
    }

    pub fn security_details(&self, id: i64) -> Result<Option<String>> {
        let mut st = self
            .conn
            .prepare("SELECT data FROM security_details WHERE security_id=?1")?;
        let mut rows = st.query([id])?;
        Ok(rows.next()?.map(|row| row.get(0)).transpose()?)
    }

    pub fn save_security(&self, s: &mut Security) -> Result<i64> {
        if s.id == 0 {
            self.conn.execute(
                "INSERT INTO securities(symbol,name,kind,price,prev_close,prev_year_close)
                 VALUES(?1,?2,?3,?4,?5,?6)",
                params![
                    s.symbol,
                    s.name,
                    s.kind,
                    s.price.milli(),
                    s.prev_close.milli(),
                    s.prev_year_close.milli()
                ],
            )?;
            s.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE securities SET symbol=?1,name=?2,kind=?3,price=?4,prev_close=?5,prev_year_close=?6
                 WHERE id=?7",
                params![
                    s.symbol,
                    s.name,
                    s.kind,
                    s.price.milli(),
                    s.prev_close.milli(),
                    s.prev_year_close.milli(),
                    s.id
                ],
            )?;
        }
        Ok(s.id)
    }

    pub fn set_security_price(&self, id: i64, price: Price) -> Result<()> {
        self.conn.execute(
            "UPDATE securities SET prev_close=price, price=?1 WHERE id=?2",
            params![price.milli(), id],
        )?;
        Ok(())
    }

    /// Scrive un lotto di prezzi in una sola transazione: `prev_close` prende
    /// il prezzo vecchio e `price` quello nuovo, così la variazione giornaliera
    /// si ricalcola da sola. O entrano tutti o nessuno.
    pub fn set_security_prices(&mut self, prices: &[(i64, Price)]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let mut updated = 0usize;
        for (id, price) in prices {
            updated += tx.execute(
                "UPDATE securities SET prev_close=price, price=?1 WHERE id=?2",
                params![price.milli(), id],
            )?;
        }
        tx.commit()?;
        Ok(updated)
    }

    pub fn holdings(&self) -> Result<Vec<Holding>> {
        let mut st = self.conn.prepare(
            "SELECT id,account_id,security_id,shares,cost_basis,date FROM holdings ORDER BY id",
        )?;
        let rows = st.query_map([], |r| {
            let date: String = r.get(5)?;
            Ok(Holding {
                id: r.get(0)?,
                account_id: r.get(1)?,
                security_id: r.get(2)?,
                shares: r.get(3)?,
                cost_basis: Money::from_cents(r.get(4)?),
                date: parse_date(&date).unwrap_or_else(today),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn save_holding(&self, h: &mut Holding) -> Result<i64> {
        if h.id == 0 {
            self.conn.execute(
                "INSERT INTO holdings(account_id,security_id,shares,cost_basis,date) VALUES(?1,?2,?3,?4,?5)",
                params![h.account_id, h.security_id, h.shares, h.cost_basis.cents(), h.date.to_string()],
            )?;
            h.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE holdings SET account_id=?1,security_id=?2,shares=?3,cost_basis=?4,date=?5 WHERE id=?6",
                params![h.account_id, h.security_id, h.shares, h.cost_basis.cents(), h.date.to_string(), h.id],
            )?;
        }
        Ok(h.id)
    }

    pub fn delete_holding(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM holdings WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn holding_views(&self) -> Result<Vec<HoldingView>> {
        let accounts = self.accounts()?;
        let secs: HashMap<i64, Security> = self.securities()?.into_iter().map(|s| (s.id, s)).collect();
        let mut out = Vec::new();
        for h in self.holdings()? {
            let sec = match secs.get(&h.security_id) {
                Some(s) => s,
                None => continue,
            };
            let market_value = sec.price.value(h.shares);
            let gain = market_value - h.cost_basis;
            let gain_pct = if h.cost_basis.is_zero() {
                0.0
            } else {
                gain.units() / h.cost_basis.units() * 100.0
            };
            let account = accounts.iter().find(|a| a.id == h.account_id);
            out.push(HoldingView {
                account_name: account.map(|a| a.name.clone()).unwrap_or_default(),
                kind: sec.kind.clone(),
                currency: account.map(|a| a.currency.clone()).unwrap_or_default(),
                holding: h,
                symbol: sec.symbol.clone(),
                name: sec.name.clone(),
                price: sec.price,
                market_value,
                gain,
                gain_pct,
            });
        }
        Ok(out)
    }

    // -------------------------------------------------------------- budget

    pub fn budget_amount(&self, category_id: i64, month: &str) -> Result<Money> {
        let v: Option<i64> = self
            .conn
            .query_row(
                "SELECT amount FROM budgets WHERE category_id=?1 AND month=?2",
                params![category_id, month],
                |r| r.get(0),
            )
            .optional()?;
        Ok(Money::from_cents(v.unwrap_or(0)))
    }

    pub fn set_budget(&self, category_id: i64, month: &str, amount: Money) -> Result<()> {
        self.conn.execute(
            "INSERT INTO budgets(category_id,month,amount) VALUES(?1,?2,?3)
             ON CONFLICT(category_id,month) DO UPDATE SET amount=excluded.amount",
            params![category_id, month, amount.cents()],
        )?;
        Ok(())
    }

    /// Budget del mese con l'effettivo speso/incassato per categoria.
    pub fn budget_view(&self, month: &str) -> Result<Vec<CategoryTotal>> {
        let (from, to) = month_bounds(month);
        let mut rows = self.category_totals(from, to)?;
        for r in rows.iter_mut() {
            r.budget = self.budget_amount(r.category_id, month)?;
        }
        // `category_totals` parte dai movimenti: una categoria con budget ma
        // senza spese nel mese sparirebbe dalla pagina. Le righe si aggiungono
        // qui, altrimenti il budget impostato non si vede più.
        let known: HashMap<i64, ()> = rows.iter().map(|r| (r.category_id, ())).collect();
        for c in self.categories()? {
            if known.contains_key(&c.id) {
                continue;
            }
            let budget = self.budget_amount(c.id, month)?;
            if !budget.is_zero() {
                rows.push(CategoryTotal {
                    category_id: c.id,
                    name: c.name,
                    kind: c.kind,
                    budget,
                    actual: Money::ZERO,
                    count: 0,
                });
            }
        }
        rows.retain(|r| !r.budget.is_zero() || !r.actual.is_zero());
        rows.sort_by(|a, b| b.actual.abs().cmp(&a.actual.abs()));
        Ok(rows)
    }

    /// Totali per categoria in un intervallo di date.
    pub fn category_totals(&self, from: NaiveDate, to: NaiveDate) -> Result<Vec<CategoryTotal>> {
        self.category_totals_of(from, to, false)
    }

    /// Totali per categoria senza i movimenti dei conti di investimento.
    ///
    /// Il conto economico dell'originale non li conta: una vendita di titoli è
    /// un movimento di capitale, non reddito. La cattura «Incassi e spese»
    /// (01/01/2026–31/12/2026, `RENDICONTI_ORIGINALE.md`) mostra 4.138,16 di
    /// entrate senza la vendita da −937,51 del conto Fineco Investimenti.
    pub fn category_totals_for_income(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<CategoryTotal>> {
        self.category_totals_of(from, to, true)
    }

    fn category_totals_of(
        &self,
        from: NaiveDate,
        to: NaiveDate,
        without_investments: bool,
    ) -> Result<Vec<CategoryTotal>> {
        let cats = self.categories()?;
        let (join, filter) = if without_investments {
            ("JOIN accounts a ON a.id=t.account_id", "AND a.kind<>'investment'")
        } else {
            ("", "")
        };
        let sql = format!(
            "SELECT category_id, COALESCE(SUM(amount),0), COUNT(*) FROM (
                 SELECT t.category_id AS category_id, t.amount AS amount
                 FROM transactions t {join}
                 WHERE t.date>=?1 AND t.date<=?2 AND t.category_id IS NOT NULL
                   AND NOT EXISTS(SELECT 1 FROM tx_splits s WHERE s.transaction_id=t.id) {filter}
                 UNION ALL
                 SELECT s.category_id AS category_id, s.amount AS amount
                 FROM tx_splits s JOIN transactions t ON t.id=s.transaction_id {join}
                 WHERE t.date>=?1 AND t.date<=?2 AND s.category_id IS NOT NULL {filter}
             ) GROUP BY category_id"
        );
        let mut st = self.conn.prepare(&sql)?;
        let map: HashMap<i64, (i64, usize)> = st
            .query_map(params![from.to_string(), to.to_string()], |r| {
                Ok((r.get::<_, i64>(0)?, (r.get::<_, i64>(1)?, r.get::<_, i64>(2)? as usize)))
            })?
            .collect::<rusqlite::Result<HashMap<_, _>>>()?;
        let mut out = Vec::new();
        for c in cats {
            if let Some((sum, count)) = map.get(&c.id) {
                out.push(CategoryTotal {
                    category_id: c.id,
                    name: c.name,
                    kind: c.kind,
                    budget: Money::ZERO,
                    actual: Money::from_cents(*sum),
                    count: *count,
                });
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------ scadenze

    pub fn scheduled(&self) -> Result<Vec<Scheduled>> {
        let mut st = self.conn.prepare(
            "SELECT id,account_id,due_date,amount,payee,category_id,recurrence,memo,
                    every,remaining,auto,notice,anchor_day
             FROM scheduled ORDER BY due_date",
        )?;
        let rows = st.query_map([], |r| {
            let date: String = r.get(2)?;
            Ok(Scheduled {
                id: r.get(0)?,
                account_id: r.get(1)?,
                due_date: parse_date(&date).unwrap_or_else(today),
                amount: Money::from_cents(r.get(3)?),
                payee: r.get(4)?,
                category_id: r.get(5)?,
                recurrence: r.get(6)?,
                memo: r.get(7)?,
                every: r.get::<_, i64>(8).unwrap_or(1).max(1) as u32,
                remaining: r.get::<_, Option<i64>>(9)?.map(|n| n.max(0) as u32),
                auto: r.get::<_, i64>(10).unwrap_or(0) != 0,
                notice: r.get::<_, i64>(11).unwrap_or(7).max(0) as u32,
                anchor_day: r
                    .get::<_, i64>(12)
                    .unwrap_or(0)
                    .clamp(0, 31) as u32,
                splits: Vec::new(),
            })
        })?;
        let mut out = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        // Righe di frazionamento: una sola lettura, poi si attaccano alla
        // scadenza corrispondente. Gli archivi vecchi non hanno la tabella e
        // ricadono su un elenco vuoto senza errore.
        let mut splits: HashMap<i64, Vec<ScheduledSplit>> = HashMap::new();
        if let Ok(mut st) = self.conn.prepare(
            "SELECT id,scheduled_id,category_id,amount,memo FROM scheduled_splits ORDER BY id",
        ) {
            if let Ok(rows) = st.query_map([], |r| {
                Ok(ScheduledSplit {
                    id: r.get(0)?,
                    scheduled_id: r.get(1)?,
                    category_id: r.get(2)?,
                    amount: Money::from_cents(r.get(3)?),
                    memo: r.get(4)?,
                })
            }) {
                for row in rows.flatten() {
                    splits.entry(row.scheduled_id).or_default().push(row);
                }
            }
        }
        for scheduled in &mut out {
            if scheduled.anchor_day == 0 {
                scheduled.anchor_day = scheduled.due_date.day();
            }
            if let Some(lines) = splits.remove(&scheduled.id) {
                scheduled.splits = lines;
            }
        }
        Ok(out)
    }

    pub fn save_scheduled(&self, s: &mut Scheduled) -> Result<i64> {
        // Senza ancoraggio la serie si terrebbe il giorno della rata corrente:
        // si ricava qui, così chi costruisce una scadenza non può dimenticarlo.
        if s.anchor_day == 0 {
            s.anchor_day = s.due_date.day();
        }
        if s.id == 0 {
            self.conn.execute(
                "INSERT INTO scheduled(account_id,due_date,amount,payee,category_id,recurrence,memo,
                  every,remaining,auto,notice,anchor_day)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    s.account_id, s.due_date.to_string(), s.amount.cents(), s.payee,
                    s.category_id, s.recurrence, s.memo, s.every as i64,
                    s.remaining.map(|n| n as i64), s.auto as i64, s.notice as i64,
                    s.anchor_day as i64
                ],
            )?;
            s.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE scheduled SET account_id=?1,due_date=?2,amount=?3,payee=?4,category_id=?5,
                 recurrence=?6,memo=?7,every=?8,remaining=?9,auto=?10,notice=?11,anchor_day=?12
                 WHERE id=?13",
                params![
                    s.account_id, s.due_date.to_string(), s.amount.cents(), s.payee,
                    s.category_id, s.recurrence, s.memo, s.every as i64,
                    s.remaining.map(|n| n as i64), s.auto as i64, s.notice as i64,
                    s.anchor_day as i64, s.id
                ],
            )?;
        }
        self.set_scheduled_splits(s.id, &s.splits)?;
        Ok(s.id)
    }

    /// Sostituisce le righe di frazionamento di una scadenza.
    pub fn set_scheduled_splits(&self, scheduled_id: i64, lines: &[ScheduledSplit]) -> Result<()> {
        self.conn.execute(
            "DELETE FROM scheduled_splits WHERE scheduled_id=?1",
            params![scheduled_id],
        )?;
        for line in lines {
            self.conn.execute(
                "INSERT INTO scheduled_splits(scheduled_id,category_id,amount,memo)
                 VALUES(?1,?2,?3,?4)",
                params![
                    scheduled_id,
                    line.category_id,
                    line.amount.cents(),
                    line.memo
                ],
            )?;
        }
        Ok(())
    }

    pub fn delete_scheduled(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM scheduled_splits WHERE scheduled_id=?1",
            params![id],
        )?;
        self.conn.execute("DELETE FROM scheduled WHERE id=?1", params![id])?;
        Ok(())
    }

    // ------------------------------------------------------------ prestiti

    pub fn loan_terms(&self, account_id: i64) -> Result<Option<LoanTerms>> {
        let mut st = self.conn.prepare(
            "SELECT account_id,principal,annual_rate,months,method,start_date,extra_payment,paid
             FROM loan_terms WHERE account_id=?1",
        )?;
        let row = st
            .query_row(params![account_id], |r| {
                let start: String = r.get(5)?;
                Ok(LoanTerms {
                    account_id: r.get(0)?,
                    principal: Money::from_cents(r.get(1)?),
                    annual_rate: r.get(2)?,
                    months: r.get::<_, i64>(3)? as u32,
                    method: r.get(4)?,
                    start: parse_date(&start).unwrap_or_else(today),
                    extra_payment: Money::from_cents(r.get(6)?),
                    paid: r.get::<_, i64>(7)? as u32,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn save_loan_terms(&self, t: &LoanTerms) -> Result<()> {
        self.conn.execute(
            "INSERT INTO loan_terms(account_id,principal,annual_rate,months,method,start_date,extra_payment,paid)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(account_id) DO UPDATE SET principal=?2,annual_rate=?3,months=?4,
             method=?5,start_date=?6,extra_payment=?7,paid=?8",
            params![
                t.account_id, t.principal.cents(), t.annual_rate, t.months as i64, t.method,
                t.start.to_string(), t.extra_payment.cents(), t.paid as i64
            ],
        )?;
        Ok(())
    }

    pub fn loan_plan(&self, account_id: i64) -> Result<Vec<AmortRow>> {
        let mut st = self.conn.prepare(
            "SELECT position,date,payment,interest,principal,balance FROM loan_plan
             WHERE account_id=?1 ORDER BY position",
        )?;
        let rows = st.query_map(params![account_id], |r| {
            let date: String = r.get(1)?;
            Ok(AmortRow {
                number: r.get::<_, i64>(0)? as u32 + 1,
                date: parse_date(&date).unwrap_or_else(today),
                payment: Money::from_cents(r.get(2)?),
                interest: Money::from_cents(r.get(3)?),
                principal: Money::from_cents(r.get(4)?),
                balance: Money::from_cents(r.get(5)?),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn save_loan_plan(&self, account_id: i64, rows: &[AmortRow]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM loan_plan WHERE account_id=?1", params![account_id])?;
        for (i, row) in rows.iter().enumerate() {
            tx.execute(
                "INSERT INTO loan_plan(account_id,position,date,payment,interest,principal,balance)
                 VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![
                    account_id, i as i64, row.date.to_string(), row.payment.cents(),
                    row.interest.cents(), row.principal.cents(), row.balance.cents()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn delete_loan_data(&self, account_id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM loan_plan WHERE account_id=?1", params![account_id])?;
        self.conn.execute("DELETE FROM loan_terms WHERE account_id=?1", params![account_id])?;
        Ok(())
    }

    // ------------------------------------------------------------ investimenti

    pub fn investment_transactions(&self, account_id: Option<i64>) -> Result<Vec<InvestmentTx>> {
        let sql = "SELECT id,account_id,security_id,date,kind,shares,price,fee,amount,memo,tx_id
                   FROM investment_tx WHERE (?1 IS NULL OR account_id=?1) ORDER BY date, id";
        let mut st = self.conn.prepare(sql)?;
        let rows = st.query_map(params![account_id], |r| {
            let date: String = r.get(3)?;
            Ok(InvestmentTx {
                id: r.get(0)?,
                account_id: r.get(1)?,
                security_id: r.get(2)?,
                date: parse_date(&date).unwrap_or_else(today),
                kind: InvestKind::parse(&r.get::<_, String>(4)?),
                shares: r.get(5)?,
                price: Money::from_cents(r.get(6)?),
                fee: Money::from_cents(r.get(7)?),
                amount: Money::from_cents(r.get(8)?),
                memo: r.get(9)?,
                tx_id: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn save_investment_tx(&self, t: &mut InvestmentTx) -> Result<i64> {
        if t.id == 0 {
            self.conn.execute(
                "INSERT INTO investment_tx(account_id,security_id,date,kind,shares,price,fee,amount,memo,tx_id)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![
                    t.account_id, t.security_id, t.date.to_string(), t.kind.as_str(), t.shares,
                    t.price.cents(), t.fee.cents(), t.amount.cents(), t.memo, t.tx_id
                ],
            )?;
            t.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE investment_tx SET account_id=?1,security_id=?2,date=?3,kind=?4,shares=?5,
                 price=?6,fee=?7,amount=?8,memo=?9,tx_id=?10 WHERE id=?11",
                params![
                    t.account_id, t.security_id, t.date.to_string(), t.kind.as_str(), t.shares,
                    t.price.cents(), t.fee.cents(), t.amount.cents(), t.memo, t.tx_id, t.id
                ],
            )?;
        }
        Ok(t.id)
    }

    pub fn delete_investment_tx(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM investment_tx WHERE id=?1", params![id])?;
        Ok(())
    }

    // ------------------------------------------------------- fatture e IVA

    pub fn parties(&self) -> Result<Vec<Party>> {
        let mut st = self.conn.prepare(
            "SELECT id,name,vat_number,tax_code,address,email,supplier FROM parties ORDER BY name COLLATE NOCASE",
        )?;
        let rows = st.query_map([], |r| {
            Ok(Party {
                id: r.get(0)?,
                name: r.get(1)?,
                vat_number: r.get(2)?,
                tax_code: r.get(3)?,
                address: r.get(4)?,
                email: r.get(5)?,
                supplier: r.get::<_, i32>(6)? != 0,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn save_party(&self, p: &mut Party) -> Result<i64> {
        if p.id == 0 {
            self.conn.execute(
                "INSERT INTO parties(name,vat_number,tax_code,address,email,supplier)
                 VALUES(?1,?2,?3,?4,?5,?6)",
                params![p.name, p.vat_number, p.tax_code, p.address, p.email, p.supplier as i32],
            )?;
            p.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE parties SET name=?1,vat_number=?2,tax_code=?3,address=?4,email=?5,supplier=?6
                 WHERE id=?7",
                params![p.name, p.vat_number, p.tax_code, p.address, p.email, p.supplier as i32, p.id],
            )?;
        }
        Ok(p.id)
    }

    pub fn delete_party(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM parties WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn invoices(&self) -> Result<Vec<Invoice>> {
        let mut st = self.conn.prepare(
            "SELECT id,kind,party_id,number,date,due_date,paid,notes FROM invoices ORDER BY date DESC, id DESC",
        )?;
        let heads = st
            .query_map([], |r| {
                let date: String = r.get(4)?;
                let due: String = r.get(5)?;
                Ok(Invoice {
                    id: r.get(0)?,
                    kind: InvoiceKind::parse(&r.get::<_, String>(1)?),
                    party_id: r.get(2)?,
                    number: r.get(3)?,
                    date: parse_date(&date).unwrap_or_else(today),
                    due_date: parse_date(&due).unwrap_or_else(today),
                    paid: r.get::<_, i32>(6)? != 0,
                    notes: r.get(7)?,
                    lines: Vec::new(),
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut out = Vec::with_capacity(heads.len());
        for mut inv in heads {
            inv.lines = self.invoice_lines(inv.id)?;
            out.push(inv);
        }
        Ok(out)
    }

    pub fn invoice(&self, id: i64) -> Result<Option<Invoice>> {
        Ok(self.invoices()?.into_iter().find(|i| i.id == id))
    }

    pub fn invoice_lines(&self, invoice_id: i64) -> Result<Vec<InvoiceLine>> {
        let mut st = self.conn.prepare(
            "SELECT id,invoice_id,description,quantity,unit_price,vat_rate FROM invoice_lines
             WHERE invoice_id=?1 ORDER BY id",
        )?;
        let rows = st.query_map(params![invoice_id], |r| {
            Ok(InvoiceLine {
                id: r.get(0)?,
                invoice_id: r.get(1)?,
                description: r.get(2)?,
                quantity: r.get(3)?,
                unit_price: Money::from_cents(r.get(4)?),
                vat_rate: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Salva testata e righe di una fattura in un'unica transazione.
    pub fn save_invoice(&mut self, inv: &mut Invoice) -> Result<i64> {
        let tx = self.conn.transaction()?;
        if inv.id == 0 {
            tx.execute(
                "INSERT INTO invoices(kind,party_id,number,date,due_date,paid,notes)
                 VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![
                    inv.kind.as_str(), inv.party_id, inv.number, inv.date.to_string(),
                    inv.due_date.to_string(), inv.paid as i32, inv.notes
                ],
            )?;
            inv.id = tx.last_insert_rowid();
        } else {
            tx.execute(
                "UPDATE invoices SET kind=?1,party_id=?2,number=?3,date=?4,due_date=?5,paid=?6,notes=?7
                 WHERE id=?8",
                params![
                    inv.kind.as_str(), inv.party_id, inv.number, inv.date.to_string(),
                    inv.due_date.to_string(), inv.paid as i32, inv.notes, inv.id
                ],
            )?;
            tx.execute("DELETE FROM invoice_lines WHERE invoice_id=?1", params![inv.id])?;
        }
        for line in inv.lines.iter_mut() {
            tx.execute(
                "INSERT INTO invoice_lines(invoice_id,description,quantity,unit_price,vat_rate)
                 VALUES(?1,?2,?3,?4,?5)",
                params![
                    inv.id, line.description, line.quantity, line.unit_price.cents(), line.vat_rate
                ],
            )?;
            line.id = tx.last_insert_rowid();
            line.invoice_id = inv.id;
        }
        tx.commit()?;
        Ok(inv.id)
    }

    pub fn delete_invoice(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM invoice_lines WHERE invoice_id=?1", params![id])?;
        self.conn.execute("DELETE FROM invoices WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn set_invoice_paid(&self, id: i64, paid: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE invoices SET paid=?1 WHERE id=?2",
            params![paid as i32, id],
        )?;
        Ok(())
    }

    // ------------------------------------------------------- import bancario

    pub fn ofx_seen(&self, account_id: i64, fitid: &str) -> Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM ofx_import WHERE account_id=?1 AND fitid=?2",
            params![account_id, fitid],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    pub fn mark_ofx_import(&self, account_id: i64, fitid: &str, tx_id: i64) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO ofx_import(account_id,fitid,tx_id,imported) VALUES(?1,?2,?3,?4)",
            params![account_id, fitid, tx_id, today().to_string()],
        )?;
        Ok(())
    }

    /// Cerca un'operazione compatibile per data e importo (riconciliazione automatica).
    pub fn find_matching_transaction(
        &self,
        account_id: i64,
        date: NaiveDate,
        amount: Money,
    ) -> Result<Option<i64>> {
        let mut st = self.conn.prepare(
            "SELECT id FROM transactions WHERE account_id=?1 AND amount=?2
             AND date>=?3 AND date<=?4 ORDER BY ABS(julianday(date)-julianday(?5)) LIMIT 1",
        )?;
        let from = date.checked_sub_days(chrono::Days::new(4)).unwrap_or(date);
        let to = date.checked_add_days(chrono::Days::new(4)).unwrap_or(date);
        let id = st
            .query_row(
                params![account_id, amount.cents(), from.to_string(), to.to_string(), date.to_string()],
                |r| r.get::<_, i64>(0),
            )
            .optional()?;
        Ok(id)
    }

    // ------------------------------------------------------- impostazioni

    pub fn setting(&self, key: &str) -> Option<String> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn base_currency(&self) -> String {
        self.setting("base_currency").unwrap_or_else(|| "ITL".into())
    }

    /// Ripristina gli ultimi cambi salvati (`fx_USD`, `fx_GBP`, …).
    ///
    /// Servono a rendiconti e convertitore quando il servizio non risponde:
    /// senza di loro si ricadrebbe sul tasso manuale, cioè su valori diversi
    /// da quelli usati per le quotazioni.
    fn load_saved_fx(&self) {
        for info in crate::engine::currency::CURRENCIES {
            if let Some(value) = self.setting(&format!("fx_{}", info.code)) {
                if let Ok(rate) = value.trim().parse::<f64>() {
                    crate::engine::currency::set_live_rate(info.code, rate);
                }
            }
        }
    }

    // ------------------------------------------------------------ riepilogo

    pub fn snapshot(&self) -> Result<Snapshot> {
        let accounts = self.accounts()?;
        let mut summaries = Vec::new();
        let mut assets = Money::ZERO;
        let mut liabilities = Money::ZERO;
        for a in accounts.iter().filter(|a| !a.closed) {
            let balance = self.balance(a.id)?;
            let (count, last): (i64, Option<String>) = self.conn.query_row(
                "SELECT COUNT(*), MAX(date) FROM transactions WHERE account_id=?1",
                params![a.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            // Il conto investimenti non entra nel patrimonio: l'originale lo
            // esclude dal rendiconto e dall'elenco dei conti (la sua
            // liquidità è la gamba di cassa delle vendite, non un'attività
            // dell'utente). Un solo criterio, lo stesso di
            // `reports::net_worth_at`.
            if a.kind.enters_net_worth() {
                if balance.cents() >= 0 {
                    assets += balance;
                } else {
                    liabilities += balance.abs();
                }
            }
            summaries.push(AccountSummary {
                account: a.clone(),
                balance,
                tx_count: count as usize,
                last_activity: last.as_deref().and_then(parse_date),
            });
        }
        let month = current_month();
        let (from, to) = month_bounds(&month);
        let (income, expense): (i64, i64) = self.conn.query_row(
            "SELECT COALESCE(SUM(CASE WHEN amount>0 THEN amount ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN amount<0 THEN -amount ELSE 0 END),0)
             FROM transactions WHERE date>=?1 AND date<=?2",
            params![from.to_string(), to.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok(Snapshot {
            accounts: summaries,
            net_worth: assets - liabilities,
            assets,
            liabilities,
            tx_count: self.count("transactions")?,
            category_count: self.count("categories")?,
            security_count: self.count("securities")?,
            month_income: Money::from_cents(income),
            month_expense: Money::from_cents(expense),
            base_currency: self.base_currency(),
        })
    }

    // -------------------------------------------------------- backup/export

    /// Copia di sicurezza coerente (SQLite VACUUM INTO).
    pub fn backup_to(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if path.exists() {
            fs::remove_file(path).ok();
        }
        let p = path.to_string_lossy().replace('\'', "''");
        self.conn.execute_batch(&format!("VACUUM INTO '{}'", p))?;
        Ok(())
    }

    /// Copia dell'archivio com'era in questo istante, **byte per byte**.
    ///
    /// Serve alla chiusura: la copia presa all'apertura deve poter tornare al
    /// posto di quella viva e lasciare il file identico a prima, non una
    /// riscrittura equivalente. Per questo prima si forza il checkpoint del
    /// WAL: il solo file principale, con un giornale ancora aperto, non è
    /// l'archivio; dopo `wal_checkpoint(TRUNCATE)` lo è.
    pub fn snapshot_file(&self, path: impl AsRef<Path>) -> Result<()> {
        if self.path.as_os_str() == ":memory:" {
            anyhow::bail!("istantanea non applicabile a un database in memoria");
        }
        let path = path.as_ref();
        self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        if path.exists() {
            fs::remove_file(path).ok();
        }
        fs::copy(&self.path, path).with_context(|| {
            format!(
                "copia di sicurezza non riuscita: {} → {}",
                self.path.display(),
                path.display()
            )
        })?;
        Ok(())
    }

    /// Vero se l'archivio non è più identico, byte per byte, a `snapshot`.
    ///
    /// Come il launcher, che confronta le impronte del file prima e dopo la
    /// sessione: prima si svuota il WAL, così le modifiche sono nel file
    /// principale e il confronto le vede.
    pub fn differs_from_snapshot(&self, snapshot: &Path) -> Result<bool> {
        if self.path.as_os_str() == ":memory:" {
            anyhow::bail!("istantanea non applicabile a un database in memoria");
        }
        self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(fs::read(&self.path)? != fs::read(snapshot)?)
    }

    /// Sostituisce il contenuto del database con un'istantanea presa da
    /// [`Db::backup_to`]. Serve all'Annulla: prima di ogni operazione
    /// distruttiva l'app salva una copia e, se l'utente annulla, la rimette al
    /// posto di quella viva.
    ///
    /// La connessione viene chiusa prima della copia (il database è in WAL:
    /// vanno rimossi anche i file `-wal` e `-shm`, altrimenti SQLite
    /// riapplicherebbe il giornale vecchio sopra l'istantanea).
    pub fn restore_from_snapshot(&mut self, snapshot: &Path) -> Result<()> {
        if self.path.as_os_str() == ":memory:" {
            anyhow::bail!("istantanea non applicabile a un database in memoria");
        }
        if !snapshot.exists() {
            anyhow::bail!("istantanea non trovata: {}", snapshot.display());
        }
        let live = self.path.clone();
        let placeholder = Connection::open_in_memory()?;
        let old = std::mem::replace(&mut self.conn, placeholder);
        drop(old);
        for suffix in ["-wal", "-shm"] {
            let side = PathBuf::from(format!("{}{suffix}", live.display()));
            if side.exists() {
                fs::remove_file(&side).ok();
            }
        }
        if let Err(err) = fs::copy(snapshot, &live) {
            // La copia non è riuscita (file bloccato, disco pieno): la
            // connessione viva è già stata chiusa, quindi si riapre
            // l'archivio com'è invece di lasciare la sessione su un database
            // finto che perderebbe le modifiche alla chiusura.
            self.conn = Connection::open(&live)?;
            return Err(err)
                .with_context(|| format!("impossibile ripristinare {}", live.display()));
        }
        self.conn = Connection::open(&live)?;
        self.conn
            .execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        Ok(())
    }

    /// Apre un archivio nuovo e vuoto, senza i dati di esempio. È il "Nuovo
    /// file" del menu File: stesso schema, nessun conto, nessuna operazione.
    pub fn open_blank(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).ok();
            }
        }
        let conn = Connection::open(&path)?;
        let db = Db { conn, path };
        db.init_schema()?;
        Ok(db)
    }

    /// Sostituisce un testo in tutte le operazioni (o nei nomi delle
    /// categorie). Restituisce quante righe sono cambiate.
    ///
    /// La ricerca è fatta in Rust, non in SQL: `lower()` di SQLite non conosce
    /// le lettere accentate italiane, quindi una ricerca senza distinzione di
    /// maiuscole avrebbe buchi su "città", "perché", "più".
    pub fn replace_text(
        &self,
        target: TextTarget,
        find: &str,
        replace: &str,
        case_sensitive: bool,
        whole_word: bool,
    ) -> Result<usize> {
        if find.is_empty() {
            return Ok(0);
        }
        let mut changed = 0usize;
        match target {
            TextTarget::Payee | TextTarget::Memo => {
                let column = if target == TextTarget::Payee {
                    "payee"
                } else {
                    "memo"
                };
                let rows: Vec<(i64, String)> = {
                    let mut stmt = self
                        .conn
                        .prepare(&format!("SELECT id, {column} FROM transactions"))?;
                    let iter = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
                    iter.collect::<rusqlite::Result<Vec<_>>>()?
                };
                let tx = self.conn.unchecked_transaction()?;
                {
                    let mut update = tx.prepare(&format!(
                        "UPDATE transactions SET {column}=?1 WHERE id=?2"
                    ))?;
                    for (id, text) in &rows {
                        if let Some(new) =
                            replace_in_text(text, find, replace, case_sensitive, whole_word)
                        {
                            if &new != text {
                                update.execute(params![new, id])?;
                                changed += 1;
                            }
                        }
                    }
                }
                tx.commit()?;
            }
            TextTarget::Category => {
                let rows: Vec<(i64, String)> = {
                    let mut stmt = self.conn.prepare("SELECT id, name FROM categories")?;
                    let iter = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
                    iter.collect::<rusqlite::Result<Vec<_>>>()?
                };
                let tx = self.conn.unchecked_transaction()?;
                {
                    let mut update = tx.prepare("UPDATE categories SET name=?1 WHERE id=?2")?;
                    for (id, text) in &rows {
                        if let Some(new) =
                            replace_in_text(text, find, replace, case_sensitive, whole_word)
                        {
                            if &new != text {
                                update.execute(params![new, id])?;
                                changed += 1;
                            }
                        }
                    }
                }
                tx.commit()?;
            }
        }
        Ok(changed)
    }

    /// Esporta tutte le operazioni in CSV (formato italiano, `;`).
    pub fn export_csv(&self, path: impl AsRef<Path>) -> Result<usize> {
        let views = self.transactions(&TxFilter::default())?;
        let mut out = String::from("Data;Conto;Descrizione;Categoria;Importo;Memo;Numero;Riconciliata\n");
        for v in &views {
            let amount = format!("{:.2}", v.tx.amount.units()).replace('.', ",");
            out.push_str(&format!(
                "{};{};{};{};{};{};{};{}\n",
                v.tx.date.format("%d/%m/%Y"),
                csv_escape(&v.account_name),
                csv_escape(&v.tx.payee),
                csv_escape(&v.category_name),
                amount,
                csv_escape(&v.tx.memo),
                csv_escape(&v.tx.number),
                if v.tx.cleared { "Sì" } else { "No" }
            ));
        }
        fs::write(path.as_ref(), out)?;
        Ok(views.len())
    }

    pub fn archive(&self, label: &str) -> Result<i64> {
        let payload = serde_json::to_string(&self.transactions(&TxFilter::default())?.iter().map(|v| v.tx.clone()).collect::<Vec<_>>())?;
        self.conn.execute(
            "INSERT INTO archive(created,label,payload) VALUES(?1,?2,?3)",
            params![today().to_string(), label, payload],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn archive_count(&self) -> Result<usize> {
        self.count("archive")
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(';') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La liquidità delle vendite sul conto investimenti non è patrimonio:
    /// il riepilogo deve escluderla, come il rendiconto Patrimonio.
    #[test]
    fn il_patrimonio_esclude_il_conto_investimenti() {
        let db = Db::memory(false).unwrap();
        let mut banca = Account::new("Banca", AccountKind::Bank);
        banca.opening_balance = Money::from_units(1_000);
        db.save_account(&mut banca).unwrap();
        let mut invest = Account::new("Investimenti", AccountKind::Investment);
        let id = db.save_account(&mut invest).unwrap();
        let mut vendita = Transaction::new(
            id,
            NaiveDate::from_ymd_opt(2026, 6, 4).unwrap(),
            Money::from_units(-500),
        );
        db.save_transaction(&mut vendita).unwrap();

        let snap = db.snapshot().unwrap();
        assert_eq!(snap.assets, Money::from_units(1_000));
        assert_eq!(snap.liabilities, Money::ZERO);
        assert_eq!(snap.net_worth, Money::from_units(1_000));
        // Il conto resta nell'elenco, senza entrare nel totale.
        assert_eq!(snap.accounts.len(), 2);
    }

    /// Le tre superfici che stampano un totale devono leggere lo stesso numero
    /// sull'archivio certificato, non solo su un conto inventato: elenco dei
    /// conti, rendiconto Patrimonio e linguetta «Conti» dell'area Investimenti.
    /// È il contratto eseguibile della regola di `listed_balance`.
    #[test]
    fn le_tre_superfici_leggono_lo_stesso_totale_sull_archivio_certificato() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".parity")
            .join("reference.mny");
        assert!(
            path.is_file(),
            "archivio di riferimento assente: {}",
            path.display()
        );
        let mut db = Db::memory(false).unwrap();
        let report = crate::mny::import_mny(&mut db, &path).expect("importazione dell'archivio");
        assert_eq!(report.transactions, 1_063, "operazioni importate");

        let listed = db.listed_accounts().unwrap();
        // 1. «Saldo conti totale» dell'elenco dei conti.
        let elenco = db.listed_total(&listed).unwrap();
        // 2. «Totale» del rendiconto Patrimonio al 31/12/2026.
        let patrimonio = crate::engine::reports::net_worth_at(
            &db,
            NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        )
        .unwrap()
        .net;
        // 3. «Saldo conti totale» della linguetta Conti dell'area Investimenti.
        let investimenti: Vec<Account> = listed
            .iter()
            .filter(|a| a.kind == AccountKind::Investment)
            .cloned()
            .collect();
        let conti_investimenti = db.listed_total(&investimenti).unwrap();

        assert_eq!(
            elenco,
            Money::from_cents(100_130),
            "l'elenco dei conti deve dire 1.001,30 come la cattura conti.png"
        );
        assert_eq!(elenco, patrimonio, "elenco dei conti e Patrimonio divergono");
        assert_eq!(conti_investimenti, Money::ZERO, "la linguetta Conti non somma il conto investimenti");

        // La cifra che il guscio mostrava al suo posto esiste ancora sul conto
        // (la gamba di cassa delle vendite), ma non è un saldo da esporre.
        let invest = &investimenti[0];
        assert_eq!(db.listed_balance(invest).unwrap(), None);
        assert_eq!(
            db.balance(invest.id).unwrap(),
            Money::from_cents(-1_286_463),
            "-12.864,63 resta la liquidità del conto, fuori dai totali"
        );
    }

    #[test]
    fn seed_completo() {
        let db = Db::memory(true).unwrap();
        let snap = db.snapshot().unwrap();
        assert_eq!(snap.accounts.len(), 11);
        assert_eq!(snap.tx_count, 701);
        assert_eq!(snap.category_count, 106);
        assert_eq!(snap.security_count, 62);
    }

    /// Il legame di cassa e la natura pensionistica devono sopravvivere a un
    /// salvataggio: sono i due campi che il portafoglio usa per la riga di
    /// cassa, e una colonna dimenticata li azzererebbe a ogni modifica.
    #[test]
    fn il_legame_di_cassa_sopravvive_al_salvataggio() {
        let db = Db::memory(false).unwrap();
        let mut acc = Account::new("Società Finanziaria", AccountKind::Investment);
        acc.linked_account_id = Some(10);
        acc.retirement = true;
        acc.purchased_on = Some(NaiveDate::from_ymd_opt(2000, 1, 16).unwrap());
        let id = db.save_account(&mut acc).unwrap();

        let read = db.account(id).unwrap().unwrap();
        assert_eq!(read.linked_account_id, Some(10));
        assert!(read.retirement);
        assert_eq!(read.cash_row_label(), "Versamenti");
    }

    #[test]
    fn crud_conto_e_operazione() {
        let db = Db::memory(false).unwrap();
        let mut acc = Account::new("Test", AccountKind::Bank);
        let id = db.save_account(&mut acc).unwrap();
        assert!(id > 0);

        let mut tx = Transaction::new(id, NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), Money::from_units(-100));
        tx.payee = "Supermercato".into();
        let txid = db.save_transaction(&mut tx).unwrap();
        assert_eq!(db.balance(id).unwrap(), Money::from_units(-100));

        tx.amount = Money::from_units(-50);
        db.save_transaction(&mut tx).unwrap();
        assert_eq!(db.balance(id).unwrap(), Money::from_units(-50));

        let view = db.transactions(&TxFilter { account_id: Some(id), ..Default::default() }).unwrap();
        assert_eq!(view.len(), 1);
        assert_eq!(view[0].running_balance, Money::from_units(-50));

        db.delete_transaction(txid).unwrap();
        assert_eq!(db.balance(id).unwrap(), Money::ZERO);
    }

    #[test]
    fn la_scadenza_conserva_passo_e_ancoraggio() {
        let db = Db::memory(false).unwrap();
        let mut acc = Account::new("Conto", AccountKind::Bank);
        let account_id = db.save_account(&mut acc).unwrap();
        let mut s = Scheduled {
            id: 0,
            account_id,
            due_date: NaiveDate::from_ymd_opt(2000, 2, 29).unwrap(),
            amount: Money::from_units(-100),
            payee: "Affitto".into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 2,
            anchor_day: 31,
            remaining: None,
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        };
        let id = db.save_scheduled(&mut s).unwrap();
        let stored = db.scheduled().unwrap();
        let stored = stored.iter().find(|r| r.id == id).expect("scadenza");
        assert_eq!(stored.every, 2);
        assert_eq!(stored.anchor_day, 31);

        // Senza ancoraggio esplicito la colonna non resta a zero: vale il
        // giorno della rata, così le avanzate successive non ripartono da 0.
        s.id = 0;
        s.anchor_day = 0;
        s.due_date = NaiveDate::from_ymd_opt(2000, 3, 15).unwrap();
        let id = db.save_scheduled(&mut s).unwrap();
        let stored = db.scheduled().unwrap();
        assert_eq!(stored.iter().find(|r| r.id == id).unwrap().anchor_day, 15);
    }

    #[test]
    fn periodo_di_partenza_salta_i_soli_trasferimenti() {
        let db = Db::memory(false).unwrap();
        let mut a = Account::new("Conto", AccountKind::Bank);
        let mut b = Account::new("Risparmio", AccountKind::Bank);
        let a_id = db.save_account(&mut a).unwrap();
        let b_id = db.save_account(&mut b).unwrap();
        let mut cat = Category::new("Spesa di prova", CategoryKind::Expense, None);
        let cat = db.save_category(&mut cat).unwrap();

        let mut spesa = Transaction::new(a_id, NaiveDate::from_ymd_opt(2000, 8, 10).unwrap(), Money::from_units(-100));
        spesa.payee = "Spesa".into();
        spesa.category_id = Some(cat);
        db.save_transaction(&mut spesa).unwrap();

        // Un trasferimento più recente non ha categoria: non deve spostare il
        // mese di partenza dei rendiconti, che resterebbe a zero.
        let mut giro = Transaction::new(a_id, NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), Money::from_units(-360));
        giro.transfer_account_id = Some(b_id);
        db.save_transaction(&mut giro).unwrap();

        assert_eq!(db.latest_transaction_month().as_deref(), Some("2026-11"));
        assert_eq!(db.latest_categorized_month().as_deref(), Some("2000-08"));
        assert_eq!(db.latest_categorized_year(), Some(2000));
    }

    #[test]
    fn conto_conserva_situazione_fiscale_e_data_acquisto() {
        let db = Db::memory(false).unwrap();
        let mut acc = Account::new("Investimenti famiglia", AccountKind::Investment);
        acc.taxable = true;
        acc.purchased_on = NaiveDate::from_ymd_opt(1999, 10, 6);
        let id = db.save_account(&mut acc).unwrap();
        let loaded = db.account(id).unwrap().expect("conto riletto");
        assert!(loaded.taxable);
        assert_eq!(loaded.purchased_on, NaiveDate::from_ymd_opt(1999, 10, 6));
        // La modifica non deve perdere i campi aggiunti dalla procedura guidata.
        let mut loaded = loaded;
        loaded.note = "nota".into();
        db.save_account(&mut loaded).unwrap();
        let again = db.account(id).unwrap().unwrap();
        assert!(again.taxable);
        assert_eq!(again.purchased_on, NaiveDate::from_ymd_opt(1999, 10, 6));
    }

    #[test]
    fn frazionamento_conta_le_categorie() {
        let db = Db::memory(true).unwrap();
        let acc = db.accounts().unwrap().into_iter().next().unwrap();
        let cats = db.categories().unwrap();
        let spesa = cats.iter().find(|c| c.name == "SPESA").unwrap();
        let viaggi = cats.iter().find(|c| c.name == "Viaggi").unwrap();
        let mut tx = Transaction::new(
            acc.id,
            NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(),
            Money::from_units(-300),
        );
        tx.payee = "Vacanza".into();
        let id = db.save_transaction(&mut tx).unwrap();
        db.set_splits(
            id,
            &[
                SplitLine::new(Some(viaggi.id), Money::from_units(-200)),
                SplitLine::new(Some(spesa.id), Money::from_units(-100)),
            ],
        )
        .unwrap();
        let lines = db.splits_for(id).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines.iter().map(|l| l.amount).sum::<Money>(), Money::from_units(-300));

        let from = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let totals = db.category_totals(from, to).unwrap();
        let viaggi_tot = totals.iter().find(|t| t.category_id == viaggi.id).unwrap();
        assert_eq!(viaggi_tot.actual, Money::from_units(-200));
        assert_eq!(viaggi_tot.count, 1);

        let view = db
            .transactions(&TxFilter { account_id: Some(acc.id), ..Default::default() })
            .unwrap();
        let row = view.iter().find(|v| v.tx.id == id).unwrap();
        assert_eq!(row.splits.len(), 2);
        assert!(row.category_name.starts_with("Frazionata"));

        db.delete_transaction(id).unwrap();
        assert!(db.splits_for(id).unwrap().is_empty());
    }

    #[test]
    fn budget_e_totali() {
        let db = Db::memory(true).unwrap();
        let cat = db.categories().unwrap().into_iter().find(|c| c.name == "SPESA").unwrap();
        let month = "2000-01";
        db.set_budget(cat.id, month, Money::from_units(1_000_000)).unwrap();
        assert_eq!(db.budget_amount(cat.id, month).unwrap(), Money::from_units(1_000_000));
        let rows = db.budget_view(month).unwrap();
        assert!(!rows.is_empty());
    }

    /// Un budget impostato su una categoria che nel mese non ha movimenti
    /// deve restare visibile nella pagina: prima spariva alla prima riapertura.
    #[test]
    fn budget_senza_movimenti_resta_nella_vista() {
        let db = Db::memory(true).unwrap();
        let month = "2030-05";
        let cats = db.categories().unwrap();
        let cat = cats.iter().find(|c| c.name == "SPESA").unwrap();
        db.set_budget(cat.id, month, Money::from_units(250_000)).unwrap();
        let rows = db.budget_view(month).unwrap();
        let row = rows
            .iter()
            .find(|r| r.category_id == cat.id)
            .expect("la riga con il budget deve esserci");
        assert_eq!(row.budget, Money::from_units(250_000));
        assert!(row.actual.is_zero());
    }

    #[test]
    fn esporta_csv() {
        let db = Db::memory(true).unwrap();
        let dir = std::env::temp_dir().join("money_rust_test_csv");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("operazioni.csv");
        assert_eq!(db.export_csv(&p).unwrap(), 701);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("Data;Conto;Descrizione"));
        assert!(text.lines().count() > 700);
    }

    #[test]
    fn riconcilia_operazione() {
        let db = Db::memory(false).unwrap();
        let mut acc = Account::new("Banca", AccountKind::Bank);
        let id = db.save_account(&mut acc).unwrap();
        let mut tx = Transaction::new(
            id,
            NaiveDate::from_ymd_opt(2000, 8, 1).unwrap(),
            Money::from_units(-25_000),
        );
        tx.payee = "Bolletta".into();
        let txid = db.save_transaction(&mut tx).unwrap();
        assert!(!db.transaction(txid).unwrap().unwrap().cleared);
        db.set_cleared(txid, true).unwrap();
        assert!(db.transaction(txid).unwrap().unwrap().cleared);
        let views = db
            .transactions(&TxFilter {
                account_id: Some(id),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(views.iter().filter(|v| v.tx.cleared).count(), 1);
    }

    #[test]
    fn sostituzione_rispetta_maiuscole_e_parole() {
        assert_eq!(
            replace_in_text("Affitto di casa", "affitto", "Pigione", false, true).as_deref(),
            Some("Pigione di casa")
        );
        // Senza limite di parola "Affittuario" viene toccato.
        assert_eq!(
            replace_in_text("Affittuario", "affitto", "X", false, true),
            None
        );
        assert_eq!(
            replace_in_text("Affittuario", "affittu", "X", false, false).as_deref(),
            Some("Xario")
        );
        assert_eq!(
            replace_in_text("Affittuario", "affittu", "X", false, true),
            None
        );
        // Maiuscole rispettate quando richiesto.
        assert_eq!(replace_in_text("Affitto", "affitto", "X", true, true), None);
        // Accenti: la ricerca senza maiuscole funziona anche su "città".
        assert_eq!(
            replace_in_text("CITTÀ", "città", "paese", false, true).as_deref(),
            Some("paese")
        );
        assert_eq!(replace_in_text("testo", "", "x", false, false), None);
    }

    #[test]
    fn sostituzione_nel_database() {
        let db = Db::memory(false).unwrap();
        let mut acc = Account::new("Banca", AccountKind::Bank);
        let id = db.save_account(&mut acc).unwrap();
        for (payee, memo) in [("Affitto", "mensile"), ("Affitto", "annuale"), ("Altro", "x")] {
            let mut tx = Transaction::new(
                id,
                NaiveDate::from_ymd_opt(2000, 8, 1).unwrap(),
                Money::from_units(-1000),
            );
            tx.payee = payee.into();
            tx.memo = memo.into();
            db.save_transaction(&mut tx).unwrap();
        }
        assert_eq!(
            db.replace_text(TextTarget::Payee, "affitto", "Pigione", false, true)
                .unwrap(),
            2
        );
        let views = db.transactions(&TxFilter::default()).unwrap();
        assert_eq!(views.iter().filter(|v| v.tx.payee == "Pigione").count(), 2);
        assert_eq!(
            db.replace_text(TextTarget::Memo, "mensile", "ogni mese", false, true)
                .unwrap(),
            1
        );
    }

    /// Un lotto di prezzi sposta il prezzo precedente in `prev_close` e cambia
    /// il valore di mercato e il guadagno della posizione, che è quello che
    /// mostrano Investimenti e Portafoglio. Un id inesistente non è un errore:
    /// conta zero righe.
    #[test]
    fn un_lotto_di_prezzi_cambia_valore_e_guadagno() {
        let mut db = Db::memory(false).unwrap();
        let mut acc = Account::new("Portafoglio", AccountKind::Investment);
        let account_id = db.save_account(&mut acc).unwrap();
        let mut sec = Security {
            id: 0,
            symbol: "SPXS.MI".into(),
            name: "Invesco S&P 500 UCITS ETF Acc".into(),
            kind: "fondo".into(),
            price: Price::from_float(100.0),
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        };
        let security_id = db.save_security(&mut sec).unwrap();
        let mut holding = Holding {
            id: 0,
            account_id,
            security_id,
            shares: 10.0,
            cost_basis: Money::from_units(900),
            date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        };
        db.save_holding(&mut holding).unwrap();

        let before = db.holding_views().unwrap();
        assert_eq!(before[0].market_value, Money::from_units(1000));
        assert_eq!(before[0].gain, Money::from_units(100));

        let updated = db
            .set_security_prices(&[(security_id, Price::from_float(120.0))])
            .unwrap();
        assert_eq!(updated, 1);
        let after = db.holding_views().unwrap();
        assert_eq!(after[0].price, Price::from_float(120.0));
        assert_eq!(after[0].market_value, Money::from_units(1200));
        assert_eq!(after[0].gain, Money::from_units(300));
        let stored = db
            .securities()
            .unwrap()
            .into_iter()
            .find(|s| s.id == security_id)
            .expect("titolo riletto");
        assert_eq!(stored.prev_close, Price::from_float(100.0));

        assert_eq!(
            db.set_security_prices(&[(9999, Price::from_float(1.0))])
                .unwrap(),
            0
        );
    }

    /// I database scritti prima dei millesimi hanno i prezzi in centesimi: la
    /// prima apertura li porta a mille, una volta sola.
    #[test]
    fn i_prezzi_vecchi_passano_ai_millesimi_una_volta_sola() {
        let path = std::env::temp_dir().join(format!(
            "money2000-prezzi-{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let db = Db::open_blank(&path).unwrap();
            let mut sec = Security {
                id: 0,
                symbol: "CSSPX.MI".into(),
                name: "iShares Core S&P 500 UCITS ETF".into(),
                kind: "fondo".into(),
                price: Price::from_float(744.87),
                prev_close: Price::ZERO,
                prev_year_close: Price::ZERO,
            };
            db.save_security(&mut sec).unwrap();
            // Come un archivio vecchio: prezzo in centesimi e nessun segno
            // che la conversione sia già avvenuta.
            db.conn
                .execute("UPDATE securities SET price=74487 WHERE id=?1", params![sec.id])
                .unwrap();
            db.conn
                .execute("DELETE FROM settings WHERE key=?1", params![PRICES_MILLI_KEY])
                .unwrap();
        }
        for _ in 0..2 {
            let db = Db::open(&path).unwrap();
            let stored = db.securities().unwrap();
            assert_eq!(stored.len(), 1, "l'archivio non deve essere ripopolato");
            assert_eq!(
                stored[0].price.milli(),
                744_870,
                "la conversione deve avvenire una volta sola"
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    /// La copia presa all'apertura è l'archivio intero e torna al suo posto
    /// com'era: stessi byte, stesso contenuto. È quello che rende vera la
    /// promessa «Annulla modifiche = torna a com'era prima dell'apertura».
    #[test]
    fn l_istantanea_di_apertura_torna_byte_per_byte() {
        let dir = std::env::temp_dir().join(format!("money_snap_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let live = dir.join("prova.db");
        let snap = dir.join("prova.prima.db");
        for p in [&live, &snap] {
            let _ = std::fs::remove_file(p);
        }
        let mut db = Db::open_blank(&live).unwrap();
        db.set_setting("prova", "prima").unwrap();
        db.snapshot_file(&snap).unwrap();
        let before = std::fs::read(&live).unwrap();
        assert_eq!(std::fs::read(&snap).unwrap(), before, "la copia è l'archivio");

        db.set_setting("prova", "dopo").unwrap();
        assert_eq!(db.setting("prova").as_deref(), Some("dopo"));

        db.restore_from_snapshot(&snap).unwrap();
        assert_eq!(db.setting("prova").as_deref(), Some("prima"));
        assert_eq!(std::fs::read(&live).unwrap(), before, "i byte tornano quelli di prima");
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Senza modifiche l'archivio è identico all'istantanea; dopo una modifica
    /// il confronto lo segnala, anche se la scrittura è ancora nel WAL.
    #[test]
    fn differs_from_snapshot_vede_solo_le_modifiche() {
        let dir = std::env::temp_dir().join(format!("money_diff_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let live = dir.join("diff.db");
        let snap = dir.join("diff.prima.db");
        for p in [&live, &snap] {
            let _ = std::fs::remove_file(p);
        }
        let db = Db::open_blank(&live).unwrap();
        db.set_setting("diff", "prima").unwrap();
        db.snapshot_file(&snap).unwrap();
        assert!(!db.differs_from_snapshot(&snap).unwrap(), "nessuna modifica");

        db.set_setting("diff", "dopo").unwrap();
        assert!(db.differs_from_snapshot(&snap).unwrap(), "modifica rilevata");
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
