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

use crate::engine::loans::{self, AmortRow, LoanMethod, LoanParams};
use crate::model::*;
use crate::money::{Money, Price};

/// Impostazione che segna avvenuta la conversione dei prezzi da centesimi a
/// millesimi (vedi `init_schema`).
const PRICES_MILLI_KEY: &str = "prices_milli";
const INVESTMENT_PRICES_MILLI_KEY: &str = "investment_prices_milli";

/// Percorso della cartella dati dell'utente: la regola vive in `paths`.
pub fn data_dir() -> PathBuf {
    // I test unitari che aprono o importano archivi non devono cambiare il
    // `last_archive.txt` dell'utente: senza una HOME esplicita usano una
    // cartella temporanea. La build di produzione non ha questo ramo.
    #[cfg(test)]
    if std::env::var_os("MONEY2000RUST_HOME")
        .filter(|value| !value.is_empty())
        .is_none()
    {
        return std::env::temp_dir().join(format!(
            "Money2000Rust-test-{}",
            std::process::id()
        ));
    }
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
    #[serde(default)]
    vat_rate: f64,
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
    #[serde(default)]
    vat_cents: Option<i64>,
    #[serde(default)]
    vat_user_cents: Option<i64>,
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
                opening_balance_x4 INTEGER,
                number TEXT NOT NULL DEFAULT '',
                institution TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT '',
                closed INTEGER NOT NULL DEFAULT 0,
                taxable INTEGER NOT NULL DEFAULT 0,
                purchased_on TEXT,
                linked_account_id INTEGER,
                retirement INTEGER NOT NULL DEFAULT 0,
                phonetic TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS categories(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'spesa',
                parent_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                vat_rate REAL NOT NULL DEFAULT 0,
                l_type INTEGER,
                hct INTEGER,
                n_level INTEGER,
                f_tax INTEGER NOT NULL DEFAULT 0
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
                shares REAL NOT NULL DEFAULT 0,
                vat INTEGER,
                vat_user INTEGER,
                dt_sent TEXT,
                dt_cleared TEXT,
                dt_post TEXT,
                payee_id INTEGER REFERENCES payees(id) ON DELETE SET NULL,
                amount_x4 INTEGER,
                vat_x4 INTEGER,
                vat_user_x4 INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_tx_account_date ON transactions(account_id, date);
            CREATE TABLE IF NOT EXISTS tx_splits(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                amount INTEGER NOT NULL,
                amount_x4 INTEGER,
                memo TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_tx_splits ON tx_splits(transaction_id);
            -- Frazioni il cui padre originale non è una transazione importabile
            -- (padre sintetico senza conto). Non hanno una FK verso transactions:
            -- il vincolo resta sulle frazioni normali, mentre qui si conserva il
            -- dato senza inventare un conto tecnico.
            CREATE TABLE IF NOT EXISTS tx_split_orphans(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL,
                category_id INTEGER,
                amount INTEGER NOT NULL DEFAULT 0,
                amount_x4 INTEGER,
                memo TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_tx_split_orphans
                ON tx_split_orphans(transaction_id);
            CREATE INDEX IF NOT EXISTS idx_tx_category ON transactions(category_id);
            CREATE TABLE IF NOT EXISTS securities(
                id INTEGER PRIMARY KEY,
                symbol TEXT NOT NULL DEFAULT '',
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
            CREATE TABLE IF NOT EXISTS lots(
                id INTEGER PRIMARY KEY,
                buy_tx INTEGER,
                sell_tx INTEGER,
                quantity REAL NOT NULL DEFAULT 0,
                account_id INTEGER,
                security_id INTEGER,
                buy_date TEXT,
                sell_date TEXT,
                open_tx INTEGER,
                close_tx INTEGER,
                open_date TEXT,
                close_date TEXT,
                lot_type INTEGER NOT NULL DEFAULT 0,
                cost_x4 INTEGER,
                fee_x4 INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_lots_security ON lots(security_id, buy_date);
            CREATE TABLE IF NOT EXISTS positions(
                id INTEGER PRIMARY KEY,
                security_id INTEGER NOT NULL,
                account_id INTEGER,
                quantity REAL NOT NULL DEFAULT 0,
                mco_id INTEGER,
                serial_date TEXT,
                updated INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_positions_security ON positions(security_id, account_id);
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
                amount_x4 INTEGER,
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
            CREATE TABLE IF NOT EXISTS scheduled_occurrences(
                id INTEGER PRIMARY KEY,
                scheduled_id INTEGER REFERENCES scheduled(id) ON DELETE CASCADE,
                account_id INTEGER REFERENCES accounts(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                amount_x4 INTEGER,
                payee TEXT NOT NULL DEFAULT '',
                category_id INTEGER,
                registered INTEGER NOT NULL DEFAULT 0,
                memo TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_scheduled_occurrences
                ON scheduled_occurrences(scheduled_id, date);
            CREATE TABLE IF NOT EXISTS loan_terms(
                account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
                principal INTEGER NOT NULL,
                annual_rate REAL NOT NULL,
                months INTEGER NOT NULL,
                method TEXT NOT NULL,
                start_date TEXT NOT NULL,
                extra_payment INTEGER NOT NULL DEFAULT 0,
                other_expenses INTEGER NOT NULL DEFAULT 0,
                paid INTEGER NOT NULL DEFAULT 0,
                rate_user REAL,
                payment INTEGER,
                balloon INTEGER,
                interest_category INTEGER,
                principal_category INTEGER,
                service_category INTEGER
            );
            CREATE TABLE IF NOT EXISTS loan_plan(
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                date TEXT NOT NULL,
                payment INTEGER NOT NULL,
                expenses INTEGER NOT NULL DEFAULT 0,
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
                price_x4 INTEGER,
                shares_source REAL,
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
                supplier INTEGER NOT NULL DEFAULT 0,
                code TEXT NOT NULL DEFAULT '',
                hidden INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS invoices(
                id INTEGER PRIMARY KEY,
                kind TEXT NOT NULL DEFAULT 'sale',
                party_id INTEGER REFERENCES parties(id) ON DELETE SET NULL,
                number TEXT NOT NULL DEFAULT '',
                date TEXT NOT NULL,
                due_date TEXT NOT NULL,
                paid INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT '',
                hidden INTEGER NOT NULL DEFAULT 0,
                total_x4 INTEGER,
                paid_x4 INTEGER
            );
            CREATE TABLE IF NOT EXISTS invoice_lines(
                id INTEGER PRIMARY KEY,
                invoice_id INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                description TEXT NOT NULL DEFAULT '',
                quantity REAL NOT NULL DEFAULT 1,
                unit_price INTEGER NOT NULL DEFAULT 0,
                vat_rate REAL NOT NULL DEFAULT 22,
                unit_price_x4 INTEGER,
                line_balance_x4 INTEGER,
                item_code TEXT NOT NULL DEFAULT '',
                unit TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS invoice_payments(
                id INTEGER PRIMARY KEY,
                invoice_id INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                amount_x4 INTEGER,
                account TEXT NOT NULL DEFAULT '',
                category TEXT NOT NULL DEFAULT '',
                subcategory TEXT NOT NULL DEFAULT '',
                tx_id INTEGER,
                hidden INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_invoice_payments ON invoice_payments(invoice_id, date);
            CREATE TABLE IF NOT EXISTS ofx_import(
                account_id INTEGER NOT NULL,
                fitid TEXT NOT NULL,
                tx_id INTEGER,
                imported TEXT NOT NULL DEFAULT '',
                PRIMARY KEY(account_id, fitid)
            );
            CREATE TABLE IF NOT EXISTS payees(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                data TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS security_prices(
                id INTEGER PRIMARY KEY,
                security_id INTEGER NOT NULL REFERENCES securities(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                price_x4 INTEGER,
                price_milli INTEGER,
                price_raw REAL
            );
            CREATE INDEX IF NOT EXISTS idx_security_prices ON security_prices(security_id, date);
            CREATE TABLE IF NOT EXISTS budget_years(
                category_id INTEGER NOT NULL,
                year INTEGER NOT NULL,
                monthly_x4 INTEGER,
                occasional_x4 INTEGER,
                PRIMARY KEY(category_id, year)
            );
            CREATE TABLE IF NOT EXISTS budget_months(
                category_id INTEGER NOT NULL,
                year INTEGER NOT NULL,
                month INTEGER NOT NULL,
                amount_x4 INTEGER NOT NULL,
                PRIMARY KEY(category_id, year, month)
            );
            -- Catalogo valute e cambi storici di `hcrnc`/`hcrncFrom`. Il
            -- catalogo non serve solo ai conti: conserva anche le valute che
            -- l'archivio conosce ma che nessun conto usa. I cambi hanno la
            -- data della quotazione, quindi non si può tenerne solo l'ultimo.
            CREATE TABLE IF NOT EXISTS currencies(
                id INTEGER PRIMARY KEY,
                iso_code TEXT NOT NULL DEFAULT '',
                name TEXT NOT NULL DEFAULT '',
                symbol TEXT NOT NULL DEFAULT '',
                lcid INTEGER
            );
            CREATE TABLE IF NOT EXISTS exchange_rates(
                from_currency INTEGER NOT NULL,
                to_currency INTEGER NOT NULL,
                date TEXT NOT NULL,
                rate REAL NOT NULL,
                reversed INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(from_currency, to_currency, date)
            );
            CREATE INDEX IF NOT EXISTS idx_exchange_rates_date
                ON exchange_rates(date);
            CREATE TABLE IF NOT EXISTS unmapped_rows(
                id INTEGER PRIMARY KEY,
                table_name TEXT NOT NULL,
                reason TEXT NOT NULL,
                data TEXT NOT NULL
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
        // Nome fonetico del conto (dialogo 16169) e spese accessorie del
        // prestito (riepilogo 12346): gli archivi già creati non hanno le
        // colonne, che vanno aggiunte senza ricreare le tabelle.
        self.ensure_column("accounts", "phonetic", "TEXT NOT NULL DEFAULT ''")?;
        // IVA per operazione: aliquota della categoria e i due campi
        // dell'originale (`amtVat` calcolato, `amtVATUser` manuale).
        self.ensure_column("categories", "vat_rate", "REAL NOT NULL DEFAULT 0")?;
        self.ensure_column("transactions", "vat", "INTEGER")?;
        self.ensure_column("transactions", "vat_user", "INTEGER")?;
        self.ensure_column(
            "loan_terms",
            "other_expenses",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        self.ensure_column("loan_plan", "expenses", "INTEGER NOT NULL DEFAULT 0")?;
        // I prezzi passano dai centesimi ai millesimi (tre decimali): la
        // conversione si fa una volta sola, altrimenti 744,87 diventerebbe
        // 74,487 a ogni apertura.
        self.ensure_column(
            "securities",
            "prev_year_close",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        // Migrazioni additive del formato X: precisione esatta, date multiple,
        // identità dei beneficiari, serie storiche e preventivo annuale.
        self.ensure_column("accounts", "opening_balance_x4", "INTEGER")?;
        self.ensure_column("categories", "l_type", "INTEGER")?;
        self.ensure_column("categories", "hct", "INTEGER")?;
        self.ensure_column("categories", "n_level", "INTEGER")?;
        self.ensure_column("categories", "f_tax", "INTEGER NOT NULL DEFAULT 0")?;
        self.ensure_column("transactions", "dt_sent", "TEXT")?;
        self.ensure_column("transactions", "dt_cleared", "TEXT")?;
        self.ensure_column("transactions", "dt_post", "TEXT")?;
        self.ensure_column("transactions", "payee_id", "INTEGER")?;
        self.ensure_column("transactions", "amount_x4", "INTEGER")?;
        self.ensure_column("transactions", "vat_x4", "INTEGER")?;
        self.ensure_column("transactions", "vat_user_x4", "INTEGER")?;
        self.ensure_column("tx_splits", "amount_x4", "INTEGER")?;
        self.ensure_column("scheduled", "amount_x4", "INTEGER")?;
        self.ensure_column("investment_tx", "price_x4", "INTEGER")?;
        self.ensure_column("investment_tx", "shares_source", "REAL")?;
        self.ensure_column("loan_terms", "rate_user", "REAL")?;
        self.ensure_column("loan_terms", "payment", "INTEGER")?;
        self.ensure_column("loan_terms", "balloon", "INTEGER")?;
        self.ensure_column("loan_terms", "interest_category", "INTEGER")?;
        self.ensure_column("loan_terms", "principal_category", "INTEGER")?;
        self.ensure_column("loan_terms", "service_category", "INTEGER")?;
        self.ensure_column("parties", "code", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("parties", "hidden", "INTEGER NOT NULL DEFAULT 0")?;
        self.ensure_column("invoices", "hidden", "INTEGER NOT NULL DEFAULT 0")?;
        self.ensure_column("invoices", "total_x4", "INTEGER")?;
        self.ensure_column("invoices", "paid_x4", "INTEGER")?;
        self.ensure_column("invoice_lines", "unit_price_x4", "INTEGER")?;
        self.ensure_column("invoice_lines", "line_balance_x4", "INTEGER")?;
        self.ensure_column("invoice_lines", "item_code", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("invoice_lines", "unit", "TEXT NOT NULL DEFAULT ''")?;
        self.rebuild_securities_symbol()?;
        // Entrambe le migrazioni e i rispettivi marcatori devono essere atomici.
        let tx = self.conn.unchecked_transaction()?;
        let securities_version: Option<String> = tx.query_row(
            "SELECT value FROM settings WHERE key=?1", params![PRICES_MILLI_KEY], |r| r.get(0),
        ).optional()?;
        if securities_version.is_none() {
            let invalid: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM securities WHERE
                 typeof(price) != 'integer' OR typeof(prev_close) != 'integer' OR typeof(prev_year_close) != 'integer'
                 OR price NOT BETWEEN -922337203685477580 AND 922337203685477580
                 OR prev_close NOT BETWEEN -922337203685477580 AND 922337203685477580
                 OR prev_year_close NOT BETWEEN -922337203685477580 AND 922337203685477580)",
                [], |r| r.get(0),
            )?;
            if invalid {
                anyhow::bail!("prezzo titolo non convertibile senza perdita");
            }
            tx.execute(
                "UPDATE securities SET price=price*10, prev_close=prev_close*10,
                 prev_year_close=prev_year_close*10", [],
            )?;
            tx.execute("INSERT INTO settings(key,value) VALUES(?1,'1')", params![PRICES_MILLI_KEY])?;
        }
        let version: Option<String> = tx.query_row(
            "SELECT value FROM settings WHERE key=?1",
            params![INVESTMENT_PRICES_MILLI_KEY],
            |r| r.get(0),
        ).optional()?;
        match version.as_deref() {
            Some("1") => {}
            Some(_) => anyhow::bail!("versione prezzi movimenti di investimento non riconosciuta"),
            None => {
                let invalid: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM investment_tx WHERE typeof(price) != 'integer'
                     OR price > 922337203685477580 OR price < -922337203685477580)",
                    [], |r| r.get(0),
                )?;
                if invalid {
                    anyhow::bail!("prezzo movimento di investimento non convertibile senza perdita");
                }
                tx.execute("UPDATE investment_tx SET price=price*10", [])?;
                tx.execute(
                    "INSERT INTO settings(key,value) VALUES(?1,'1')",
                    params![INVESTMENT_PRICES_MILLI_KEY],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Ricostruisce `securities` se la vecchia definizione imponeva `UNIQUE` sul
    /// simbolo: nel formato X il simbolo può essere vuoto (GAP-007) e più titoli
    /// possono condividerlo. La ricostruzione conserva id e valori.
    fn rebuild_securities_symbol(&self) -> Result<()> {
        let sql: Option<String> = self
            .conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type='table' AND name='securities'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        if !sql.unwrap_or_default().to_uppercase().contains("UNIQUE") {
            return Ok(());
        }
        self.conn.execute_batch(
            "PRAGMA foreign_keys=OFF;
             BEGIN IMMEDIATE;
             CREATE TABLE securities_new(
                 id INTEGER PRIMARY KEY,
                 symbol TEXT NOT NULL DEFAULT '',
                 name TEXT NOT NULL DEFAULT '',
                 kind TEXT NOT NULL DEFAULT 'titolo',
                 price INTEGER NOT NULL DEFAULT 0,
                 prev_close INTEGER NOT NULL DEFAULT 0,
                 prev_year_close INTEGER NOT NULL DEFAULT 0
             );
             INSERT INTO securities_new(id,symbol,name,kind,price,prev_close,prev_year_close)
                 SELECT id,symbol,name,kind,price,prev_close,prev_year_close FROM securities;
             DROP TABLE securities;
             ALTER TABLE securities_new RENAME TO securities;
             COMMIT;
             PRAGMA foreign_keys=ON;",
        )?;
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
                "INSERT OR REPLACE INTO categories(id,name,kind,parent_id,vat_rate) VALUES(?1,?2,?3,?4,?5)",
                params![c.id, c.name, c.kind, c.parent_id, c.vat_rate],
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
                "INSERT OR REPLACE INTO transactions(id,account_id,date,amount,payee,category_id,memo,number,cleared,transfer_account_id,security_id,shares,vat,vat_user)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,0,?12,?13)",
                params![
                    t.id, t.account_id, t.date, t.amount_cents, t.payee, t.category_id,
                    t.memo, t.number, t.cleared as i32, t.transfer_account_id, t.security_id,
                    t.vat_cents, t.vat_user_cents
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
            params!["Cifra — archivio di esempio"],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Svuota i dati utente lasciando schema e impostazioni.
    ///
    /// Serve a chi costruisce un archivio da zero (`--bin dataset`):
    /// `Db::open` applica il seed dimostrativo al primo avvio, quindi senza
    /// questa chiamata i dati nuovi finirebbero mescolati a quelli d'esempio.
    pub fn clear_data(&mut self) -> Result<()> {
        self.conn.execute_batch(
            "DELETE FROM tx_split_orphans; DELETE FROM tx_splits; DELETE FROM transactions;
             DELETE FROM holdings; DELETE FROM budgets;
             DELETE FROM securities; DELETE FROM categories; DELETE FROM accounts;
             DELETE FROM lots; DELETE FROM positions;
             DELETE FROM scheduled_occurrences; DELETE FROM scheduled_splits; DELETE FROM scheduled;
             DELETE FROM loan_plan; DELETE FROM loan_terms;
             DELETE FROM investment_tx; DELETE FROM invoice_lines; DELETE FROM invoices;
             DELETE FROM parties; DELETE FROM ofx_import;",
        )?;
        Ok(())
    }

    /// Svuota i dati utente e ricarica il seed originale.
    pub fn reset_to_seed(&mut self) -> Result<()> {
        self.clear_data()?;
        self.seed_from_json(SEED_JSON)
    }

    // ---------------------------------------------------------------- conti

    pub fn accounts(&self) -> Result<Vec<Account>> {
        let mut st = self.conn.prepare(
            "SELECT id,name,kind,currency,opening_balance,number,institution,note,closed,taxable,
                    purchased_on,linked_account_id,retirement,phonetic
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
                phonetic: r.get(13)?,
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
                "INSERT INTO accounts(name,kind,currency,opening_balance,number,institution,note,closed,taxable,purchased_on,linked_account_id,retirement,phonetic)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![
                    a.name, a.kind.as_str(), a.currency, a.opening_balance.cents(),
                    a.number, a.institution, a.note, a.closed as i32, a.taxable as i32,
                    a.purchased_on.map(|d| d.format("%Y-%m-%d").to_string()),
                    a.linked_account_id, a.retirement as i32, a.phonetic
                ],
            )?;
            a.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE accounts SET name=?1,kind=?2,currency=?3,opening_balance=?4,number=?5,
                 institution=?6,note=?7,closed=?8,taxable=?9,purchased_on=?10,
                 linked_account_id=?11,retirement=?12,phonetic=?13 WHERE id=?14",
                params![
                    a.name, a.kind.as_str(), a.currency, a.opening_balance.cents(),
                    a.number, a.institution, a.note, a.closed as i32, a.taxable as i32,
                    a.purchased_on.map(|d| d.format("%Y-%m-%d").to_string()),
                    a.linked_account_id, a.retirement as i32, a.phonetic, a.id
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
        let mut st = self.conn.prepare(
            "SELECT id,name,kind,parent_id,vat_rate FROM categories ORDER BY name COLLATE NOCASE",
        )?;
        let rows = st.query_map([], |r| {
            Ok(Category {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: CategoryKind::parse(&r.get::<_, String>(2)?),
                parent_id: r.get(3)?,
                vat_rate: r.get(4)?,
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
                "INSERT INTO categories(name,kind,parent_id,vat_rate) VALUES(?1,?2,?3,?4)",
                params![c.name, c.kind.as_str(), c.parent_id, c.vat_rate],
            )?;
            c.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE categories SET name=?1,kind=?2,parent_id=?3,vat_rate=?4 WHERE id=?5",
                params![c.name, c.kind.as_str(), c.parent_id, c.vat_rate, c.id],
            )?;
        }
        Ok(c.id)
    }

    pub fn delete_category(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let referenced: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM loan_terms WHERE interest_category=?1 OR principal_category=?1 OR service_category=?1)",
            params![id], |row| row.get(0),
        )?;
        if referenced { anyhow::bail!("Categoria usata da un prestito: non può essere eliminata."); }
        tx.execute("DELETE FROM categories WHERE id=?1", params![id])?;
        tx.commit()?;
        Ok(())
    }

    // ----------------------------------------------------------- operazioni

    pub fn transaction(&self, id: i64) -> Result<Option<Transaction>> {
        let mut st = self.conn.prepare(
            "SELECT id,account_id,date,amount,payee,category_id,memo,number,cleared,
                    transfer_account_id,security_id,shares,vat,vat_user
             FROM transactions WHERE id=?1",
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
            vat: r.get::<_, Option<i64>>(12)?.map(Money::from_cents),
            vat_user: r.get::<_, Option<i64>>(13)?.map(Money::from_cents),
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
                 cleared,transfer_account_id,security_id,shares,vat,vat_user)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![
                    t.account_id, t.date.to_string(), t.amount.cents(), t.payee, t.category_id,
                    t.memo, t.number, t.cleared as i32, t.transfer_account_id, t.security_id,
                    t.shares, t.vat.map(|v| v.cents()), t.vat_user.map(|v| v.cents())
                ],
            )?;
            t.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE transactions SET account_id=?1,date=?2,amount=?3,payee=?4,category_id=?5,
                 memo=?6,number=?7,cleared=?8,transfer_account_id=?9,security_id=?10,shares=?11,
                 vat=?12,vat_user=?13 WHERE id=?14",
                params![
                    t.account_id, t.date.to_string(), t.amount.cents(), t.payee, t.category_id,
                    t.memo, t.number, t.cleared as i32, t.transfer_account_id, t.security_id,
                    t.shares, t.vat.map(|v| v.cents()), t.vat_user.map(|v| v.cents()), t.id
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

    /// Applica insieme spunte e dati dell'estratto: nessuna modifica parziale.
    pub fn reconcile_transactions(
        &self,
        account_id: i64,
        statement_date: NaiveDate,
        statement_balance: Money,
        ids: &[i64],
    ) -> Result<Money> {
        let tx = self.conn.unchecked_transaction()?;
        let opening: i64 = tx.query_row(
            "SELECT opening_balance FROM accounts WHERE id=?1",
            params![account_id], |row| row.get(0),
        ).optional()?.ok_or_else(|| anyhow::anyhow!("conto {account_id} non trovato"))?;
        for id in ids {
            let (owner, date): (i64, String) = tx.query_row(
                "SELECT account_id, date FROM transactions WHERE id=?1", params![id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            ).optional()?.ok_or_else(|| anyhow::anyhow!("operazione {id} non trovata"))?;
            anyhow::ensure!(owner == account_id, "l'operazione {id} appartiene a un altro conto");
            let date = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                .with_context(|| format!("data non valida per l'operazione {id}"))?;
            anyhow::ensure!(date <= statement_date, "l'operazione {id} è successiva alla data dell'estratto");
            tx.execute("UPDATE transactions SET cleared=1 WHERE id=?1", params![id])?;
        }
        tx.execute(
            "INSERT INTO settings(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![format!("recon_{account_id}"),
                format!("{}|{}", statement_balance.units(), statement_date.format("%d/%m/%Y"))],
        )?;
        let cleared: i64 = tx.query_row(
            "SELECT COALESCE(SUM(amount),0) FROM transactions
             WHERE account_id=?1 AND cleared != 0 AND date <= ?2",
            params![account_id, statement_date.to_string()], |row| row.get(0),
        )?;
        let balance = opening.checked_add(cleared)
            .ok_or_else(|| anyhow::anyhow!("saldo riconciliato fuori intervallo"))?;
        let difference = statement_balance.cents().checked_sub(balance)
            .ok_or_else(|| anyhow::anyhow!("differenza di riconciliazione fuori intervallo"))?;
        tx.commit()?;
        Ok(Money::from_cents(difference))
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
                    t.cleared,t.transfer_account_id,t.security_id,t.shares,t.vat,t.vat_user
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
                " AND (t.payee LIKE ?1 OR t.memo LIKE ?1 OR t.number LIKE ?1 \
                 OR EXISTS(SELECT 1 FROM categories c WHERE c.id=t.category_id AND c.name LIKE ?1))",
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

    /// Elimina una posizione e tutto ciò che la ricrea: le righe di apertura
    /// in `holdings`, i movimenti di investimento del conto/titolo e le
    /// operazioni di registro collegate. Il titolo resta in anagrafica: può
    /// essere usato da altri conti. Restituisce (movimenti, aperture) tolti.
    pub fn delete_portfolio_position(&self, account_id: i64, security_id: i64) -> Result<(usize, usize)> {
        let tx = self.conn.unchecked_transaction()?;
        let linked: Vec<i64> = {
            let mut st = tx.prepare(
                "SELECT tx_id FROM investment_tx WHERE account_id=?1 AND security_id=?2 AND tx_id IS NOT NULL",
            )?;
            let rows = st
                .query_map(params![account_id, security_id], |r| r.get(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        let movements = tx.execute(
            "DELETE FROM investment_tx WHERE account_id=?1 AND security_id=?2",
            params![account_id, security_id],
        )?;
        for id in linked {
            tx.execute("DELETE FROM transactions WHERE id=?1", params![id])?;
        }
        let openings = tx.execute(
            "DELETE FROM holdings WHERE account_id=?1 AND security_id=?2",
            params![account_id, security_id],
        )?;
        tx.commit()?;
        Ok((movements, openings))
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
        let filter = if without_investments {
            "AND a.kind<>'investment'"
        } else {
            ""
        };
        let base = self.base_currency();
        let sql = format!(
            "SELECT category_id, amount, currency FROM (
                 SELECT t.category_id AS category_id, t.amount AS amount, a.currency AS currency
                 FROM transactions t JOIN accounts a ON a.id=t.account_id
                 WHERE t.date>=?1 AND t.date<=?2 AND t.category_id IS NOT NULL
                   AND NOT EXISTS(SELECT 1 FROM tx_splits s WHERE s.transaction_id=t.id) {filter}
                 UNION ALL
                 SELECT s.category_id AS category_id, s.amount AS amount, a.currency AS currency
                 FROM tx_splits s JOIN transactions t ON t.id=s.transaction_id
                 JOIN accounts a ON a.id=t.account_id
                 WHERE t.date>=?1 AND t.date<=?2 AND s.category_id IS NOT NULL {filter}
             )"
        );
        let mut st = self.conn.prepare(&sql)?;
        let rows = st.query_map(params![from.to_string(), to.to_string()], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?))
        })?;
        let mut map: HashMap<i64, (Money, usize)> = HashMap::new();
        for row in rows {
            let (category_id, cents, currency) = row?;
            let amount = Money::from_cents(cents);
            let amount = if currency.is_empty() || currency == base {
                amount
            } else {
                self.convert_currency(amount, &currency, &base, 1.0)?
            };
            let entry = map.entry(category_id).or_insert((Money::ZERO, 0));
            entry.0 += amount;
            entry.1 += 1;
        }
        let mut out = Vec::new();
        for c in cats {
            if let Some((sum, count)) = map.get(&c.id) {
                out.push(CategoryTotal {
                    category_id: c.id,
                    name: c.name,
                    kind: c.kind,
                    budget: Money::ZERO,
                    actual: *sum,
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

    /// Crea conto, condizioni e piano nella stessa transazione.
    pub fn create_loan(
        &self,
        account: &mut Account,
        terms: &LoanTerms,
        interest_category: Option<i64>,
        rows: &[AmortRow],
    ) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        if let Some(id) = interest_category {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM categories WHERE id=?1)",
                params![id], |r| r.get(0),
            )?;
            if !exists { anyhow::bail!("categoria interessi non più presente"); }
        }
        tx.execute(
            "INSERT INTO accounts(name,kind,currency,opening_balance,number,institution,note,closed,taxable,purchased_on,linked_account_id,retirement,phonetic)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![account.name, account.kind.as_str(), account.currency, account.opening_balance.cents(),
                account.number, account.institution, account.note, account.closed as i32, account.taxable as i32,
                account.purchased_on.map(|d| d.to_string()), account.linked_account_id, account.retirement as i32, account.phonetic],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO loan_terms(account_id,principal,annual_rate,months,method,start_date,extra_payment,paid,other_expenses,interest_category)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![id, terms.principal.cents(), terms.annual_rate, terms.months as i64, terms.method,
                terms.start.to_string(), terms.extra_payment.cents(), terms.paid as i64, terms.other_expenses.cents(), interest_category],
        )?;
        Self::insert_plan_rows(&tx, id, rows)?;
        tx.commit()?;
        account.id = id;
        Ok(())
    }

    pub fn loan_interest_category(&self, account_id: i64) -> Result<Option<i64>> {
        Ok(self.conn.query_row("SELECT interest_category FROM loan_terms WHERE account_id=?1", params![account_id], |r| r.get(0)).optional()?.flatten())
    }

    pub fn loan_terms(&self, account_id: i64) -> Result<Option<LoanTerms>> {
        let mut st = self.conn.prepare(
            "SELECT account_id,principal,annual_rate,months,method,start_date,extra_payment,paid,other_expenses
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
                    other_expenses: Money::from_cents(r.get(8)?),
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn save_loan_terms(&self, t: &LoanTerms) -> Result<()> {
        self.conn.execute(
            "INSERT INTO loan_terms(account_id,principal,annual_rate,months,method,start_date,extra_payment,paid,other_expenses)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)
             ON CONFLICT(account_id) DO UPDATE SET principal=?2,annual_rate=?3,months=?4,
             method=?5,start_date=?6,extra_payment=?7,paid=?8,other_expenses=?9",
            params![
                t.account_id, t.principal.cents(), t.annual_rate, t.months as i64, t.method,
                t.start.to_string(), t.extra_payment.cents(), t.paid as i64, t.other_expenses.cents()
            ],
        )?;
        Ok(())
    }

    pub fn loan_plan(&self, account_id: i64) -> Result<Vec<AmortRow>> {
        let mut st = self.conn.prepare(
            "SELECT position,date,payment,expenses,interest,principal,balance FROM loan_plan
             WHERE account_id=?1 ORDER BY position",
        )?;
        let existing = st.query_map(params![account_id], |r| {
            let date: String = r.get(1)?;
            Ok(AmortRow {
                number: r.get::<_, i64>(0)? as u32 + 1,
                date: parse_date(&date).unwrap_or_else(today),
                payment: Money::from_cents(r.get(2)?),
                expenses: Money::from_cents(r.get(3)?),
                interest: Money::from_cents(r.get(4)?),
                principal: Money::from_cents(r.get(5)?),
                balance: Money::from_cents(r.get(6)?),
            })
        })?;
        let rows = existing.collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.is_empty() {
            // Un archivio importato porta le condizioni ma non la tabella del
            // piano: il piano è una derivazione delle condizioni, non un dato
            // che possa mancare. Senza questo, «Modifica prestito» rifiuta di
            // aprire il wizard su un prestito appena importato.
            if let Some(t) = self.loan_terms(account_id)? {
                let params = LoanParams {
                    principal: t.principal,
                    annual_rate: t.annual_rate,
                    months: t.months,
                    method: LoanMethod::parse(&t.method),
                    start: t.start,
                    extra_payment: t.extra_payment,
                    other_expenses: t.other_expenses,
                };
                let generated = loans::schedule(&params);
                self.save_loan_plan(account_id, &generated)?;
                return Ok(generated);
            }
        }
        Ok(rows)
    }

    pub fn save_loan_plan(&self, account_id: i64, rows: &[AmortRow]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM loan_plan WHERE account_id=?1", params![account_id])?;
        Self::insert_plan_rows(&tx, account_id, rows)?;
        tx.commit()?;
        Ok(())
    }

    /// Le rate del piano si scrivono sempre con la stessa INSERT: conto nuovo,
    /// ricalcolo del tasso e modifica delle condizioni passano da qui.
    fn insert_plan_rows(conn: &Connection, account_id: i64, rows: &[AmortRow]) -> Result<()> {
        for (i, row) in rows.iter().enumerate() {
            conn.execute(
                "INSERT INTO loan_plan(account_id,position,date,payment,expenses,interest,principal,balance)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
                params![
                    account_id, i as i64, row.date.to_string(), row.payment.cents(),
                    row.expenses.cents(), row.interest.cents(), row.principal.cents(),
                    row.balance.cents()
                ],
            )?;
        }
        Ok(())
    }

    /// Cambio tasso: condizioni e piano futuro vengono salvati nella stessa
    /// transazione. Se una delle due scritture fallisce non resta un tasso
    /// nuovo accanto al vecchio piano.
    pub fn save_loan_terms_and_plan(&self, t: &LoanTerms, rows: &[AmortRow]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO loan_terms(account_id,principal,annual_rate,months,method,start_date,extra_payment,paid,other_expenses)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)
             ON CONFLICT(account_id) DO UPDATE SET principal=?2,annual_rate=?3,months=?4,
             method=?5,start_date=?6,extra_payment=?7,paid=?8,other_expenses=?9",
            params![
                t.account_id, t.principal.cents(), t.annual_rate, t.months as i64, t.method,
                t.start.to_string(), t.extra_payment.cents(), t.paid as i64, t.other_expenses.cents()
            ],
        )?;
        tx.execute("DELETE FROM loan_plan WHERE account_id=?1", params![t.account_id])?;
        Self::insert_plan_rows(&tx, t.account_id, rows)?;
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
                price: Price::from_milli(r.get(6)?),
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
                    t.price.milli(), t.fee.cents(), t.amount.cents(), t.memo, t.tx_id
                ],
            )?;
            t.id = self.conn.last_insert_rowid();
        } else {
            self.conn.execute(
                "UPDATE investment_tx SET account_id=?1,security_id=?2,date=?3,kind=?4,shares=?5,
                 price=?6,fee=?7,amount=?8,memo=?9,tx_id=?10 WHERE id=?11",
                params![
                    t.account_id, t.security_id, t.date.to_string(), t.kind.as_str(), t.shares,
                    t.price.milli(), t.fee.cents(), t.amount.cents(), t.memo, t.tx_id, t.id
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
        self.conn.execute("DELETE FROM invoice_payments WHERE invoice_id=?1", params![id])?;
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

    /// Cambio storico più recente fra l'euro e `code`, letto da
    /// `exchange_rates` (tabella importata da `hcrncFrom`).
    ///
    /// Restituisce unità di `code` per 1 EUR. Il flag `reversed` indica che la
    /// riga è memorizzata nel verso opposto e va invertita; la ricerca prova
    /// prima EUR → `code` e poi `code` → EUR.
    pub fn historical_rate(&self, code: &str) -> Result<Option<(f64, NaiveDate)>> {
        self.historical_rate_on(code, None)
    }

    /// Cambio storico valido alla data indicata: l'ultima quotazione non
    /// successiva a `date`. Serve ai rendiconti datati, che non devono usare
    /// il cambio di oggi per un saldo del 1999 o del 2024.
    pub fn historical_rate_at(
        &self,
        code: &str,
        date: NaiveDate,
    ) -> Result<Option<(f64, NaiveDate)>> {
        self.historical_rate_on(code, Some(date))
    }

    fn historical_rate_on(
        &self,
        code: &str,
        cutoff: Option<NaiveDate>,
    ) -> Result<Option<(f64, NaiveDate)>> {
        let code = code.trim().to_ascii_uppercase();
        if code.is_empty() || code == "EUR" {
            return Ok(None);
        }
        let cutoff = cutoff.map(|date| date.to_string());
        let direct: Option<(f64, String, i64)> = self
            .conn
            .query_row(
                "SELECT er.rate, er.date, COALESCE(er.reversed,0)
                 FROM exchange_rates er
                 JOIN currencies cf ON cf.id = er.from_currency
                 JOIN currencies ct ON ct.id = er.to_currency
                 WHERE cf.iso_code = 'EUR' AND ct.iso_code = ?1 AND er.rate > 0
                   AND (?2 IS NULL OR er.date <= ?2)
                 ORDER BY er.date DESC LIMIT 1",
                params![code, cutoff],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if let Some((rate, date, reversed)) = direct {
            let per_eur = if reversed != 0 { 1.0 / rate } else { rate };
            if let Ok(date) = NaiveDate::parse_from_str(&date, "%Y-%m-%d") {
                return Ok(Some((per_eur, date)));
            }
        }
        let inverse: Option<(f64, String, i64)> = self
            .conn
            .query_row(
                "SELECT er.rate, er.date, COALESCE(er.reversed,0)
                 FROM exchange_rates er
                 JOIN currencies cf ON cf.id = er.from_currency
                 JOIN currencies ct ON ct.id = er.to_currency
                 WHERE cf.iso_code = ?1 AND ct.iso_code = 'EUR' AND er.rate > 0
                   AND (?2 IS NULL OR er.date <= ?2)
                 ORDER BY er.date DESC LIMIT 1",
                params![code, cutoff],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if let Some((rate, date, reversed)) = inverse {
            let per_eur = if reversed != 0 { rate } else { 1.0 / rate };
            if let Ok(date) = NaiveDate::parse_from_str(&date, "%Y-%m-%d") {
                return Ok(Some((per_eur, date)));
            }
        }
        Ok(None)
    }

    /// Unità di `code` per 1 EUR: tasso irrevocabile, poi cambio storico
    /// dell'archivio, poi ultimo cambio live, infine il valore manuale.
    pub fn rate_per_eur(&self, code: &str, manual: f64) -> Result<f64> {
        self.rate_per_eur_on(code, manual, None)
    }

    /// Come [`Db::rate_per_eur`], ma usa il cambio storico valido a `date`.
    pub fn rate_per_eur_at(
        &self,
        code: &str,
        manual: f64,
        date: NaiveDate,
    ) -> Result<f64> {
        self.rate_per_eur_on(code, manual, Some(date))
    }

    fn rate_per_eur_on(
        &self,
        code: &str,
        manual: f64,
        date: Option<NaiveDate>,
    ) -> Result<f64> {
        let code = code.trim().to_ascii_uppercase();
        if code == "EUR" {
            return Ok(1.0);
        }
        if let Some((rate, _)) = self.historical_rate_on(&code, date)? {
            return Ok(rate);
        }
        if let Some(rate) = crate::engine::currency::fixed_rate(&code) {
            return Ok(rate);
        }
        if let Some(rate) = crate::engine::currency::live_rate(&code) {
            return Ok(rate);
        }
        Ok(manual.max(0.0001))
    }

    /// Converte un importo usando i cambi dell'archivio. È il punto unico
    /// usato da convertitore e rendiconti: i tassi importati non vengono
    /// ricopiati altrove e restano quelli del file aperto.
    pub fn convert_currency(
        &self,
        amount: Money,
        from: &str,
        to: &str,
        manual_per_eur: f64,
    ) -> Result<Money> {
        self.convert_currency_on(amount, from, to, manual_per_eur, None)
    }

    /// Converte un importo con il cambio storico valido alla data indicata.
    pub fn convert_currency_at(
        &self,
        amount: Money,
        from: &str,
        to: &str,
        manual_per_eur: f64,
        date: NaiveDate,
    ) -> Result<Money> {
        self.convert_currency_on(amount, from, to, manual_per_eur, Some(date))
    }

    fn convert_currency_on(
        &self,
        amount: Money,
        from: &str,
        to: &str,
        manual_per_eur: f64,
        date: Option<NaiveDate>,
    ) -> Result<Money> {
        if from.eq_ignore_ascii_case(to) {
            return Ok(amount);
        }
        let from_rate = self.rate_per_eur_on(from, manual_per_eur, date)?;
        let to_rate = self.rate_per_eur_on(to, manual_per_eur, date)?;
        if from_rate <= 0.0 || to_rate <= 0.0 {
            return Ok(amount);
        }
        // Un solo punto di conversione esatto, condiviso con il convertitore:
        // due tassi già risolti e una divisione intera, mai due `f64`.
        Ok(crate::engine::currency::convert_with_rates(amount, from_rate, to_rate))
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

    /// Copia coerente: il backup precedente resta intatto se la creazione fallisce.
    pub fn backup_to(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if self.path.as_os_str() != ":memory:"
            && path.exists()
            && fs::canonicalize(path)? == fs::canonicalize(&self.path)?
        {
            anyhow::bail!("il backup non può sostituire l'archivio aperto");
        }
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        // La cartella riservata con create_dir evita collisioni fra istanze.
        static BACKUP_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let staging = loop {
            let id = BACKUP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let candidate = parent.join(format!(".money-backup-{}-{id}", std::process::id()));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err.into()),
            }
        };
        let copy = staging.join("backup.db");
        let p = copy.to_string_lossy().replace('\'', "''");
        let result = (|| -> Result<()> {
            self.conn.execute_batch(&format!("VACUUM INTO '{}'", p))?;
            fs::rename(&copy, path).with_context(|| {
                format!("impossibile sostituire il backup {}", path.display())
            })?;
            Ok(())
        })();
        if copy.exists() {
            fs::remove_file(&copy).with_context(|| format!("impossibile rimuovere {}", copy.display()))?;
        }
        fs::remove_dir(&staging).with_context(|| format!("impossibile rimuovere {}", staging.display()))?;
        result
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

    #[test]
    fn il_filtro_testuale_cerca_in_tutti_i_campi_con_un_solo_parametro() {
        let db = Db::memory(false).unwrap();
        let mut account = Account::new("Conto", AccountKind::Bank);
        db.save_account(&mut account).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let mut paola = Transaction::new(account.id, date, Money::from_cents(-1000));
        paola.payee = "Paola Frassi".into();
        paola.memo = "affitto".into();
        db.save_transaction(&mut paola).unwrap();
        let mut altro = Transaction::new(account.id, date, Money::from_cents(-500));
        altro.payee = "Fornitore".into();
        altro.memo = "materiale".into();
        db.save_transaction(&mut altro).unwrap();

        let trovati = db
            .transactions(&TxFilter { text: "Paola".into(), ..Default::default() })
            .unwrap();
        assert_eq!(trovati.len(), 1);
        assert_eq!(trovati[0].tx.payee, "Paola Frassi");
        let memo = db
            .transactions(&TxFilter { text: "materiale".into(), ..Default::default() })
            .unwrap();
        assert_eq!(memo.len(), 1);
        assert_eq!(memo[0].tx.payee, "Fornitore");
    }

    #[test]
    fn riconciliazione_atomica_rollback_e_ripetizione() {
        let db = Db::memory(false).unwrap();
        let mut account = Account::new("Conto", AccountKind::Bank);
        account.opening_balance = Money::from_cents(500);
        db.save_account(&mut account).unwrap();
        let mut other = Account::new("Altro", AccountKind::Bank);
        db.save_account(&mut other).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let mut first = Transaction::new(account.id, date, Money::from_cents(100));
        let mut foreign = Transaction::new(other.id, date, Money::from_cents(50));
        let mut future = Transaction::new(account.id, date.succ_opt().unwrap(), Money::from_cents(50));
        for row in [&mut first, &mut foreign, &mut future] { db.save_transaction(row).unwrap(); }
        let key = format!("recon_{}", account.id);
        db.set_setting(&key, "precedente").unwrap();
        for invalid in [foreign.id, future.id, 999999] {
            assert!(db.reconcile_transactions(account.id, date, Money::from_cents(600), &[first.id, invalid]).is_err());
            assert!(!db.transaction(first.id).unwrap().unwrap().cleared);
            assert_eq!(db.setting(&key).as_deref(), Some("precedente"));
        }
        db.conn.execute_batch(
            "CREATE TEMP TRIGGER fail_reconcile BEFORE UPDATE ON settings
             WHEN NEW.key LIKE 'recon_%' BEGIN SELECT RAISE(ABORT,'test'); END;"
        ).unwrap();
        assert!(db.reconcile_transactions(account.id, date, Money::from_cents(600), &[first.id]).is_err());
        assert!(!db.transaction(first.id).unwrap().unwrap().cleared);
        assert_eq!(db.setting(&key).as_deref(), Some("precedente"));
        db.conn.execute_batch("DROP TRIGGER fail_reconcile").unwrap();
        for _ in 0..2 {
            assert_eq!(db.reconcile_transactions(account.id, date, Money::from_cents(600), &[first.id]).unwrap(), Money::ZERO);
            assert!(db.transaction(first.id).unwrap().unwrap().cleared);
        }
        assert!(!db.transaction(future.id).unwrap().unwrap().cleared);
        assert!(db.reconcile_transactions(999999, date, Money::ZERO, &[]).is_err());
    }

    #[test]
    fn prezzi_movimenti_migrazione_e_roundtrip() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("investment-price-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("old.db");
        {
            let db = Db::open_blank(&path).unwrap();
            let mut account = Account::new("Titoli", AccountKind::Investment);
            db.save_account(&mut account).unwrap();
            let mut security = Security {
                id: 0, symbol: "TEST".into(), name: "Test".into(), kind: "fondo".into(),
                price: Price::from_milli(42_123), prev_close: Price::ZERO,
                prev_year_close: Price::ZERO,
            };
            db.save_security(&mut security).unwrap();
            for (price, memo) in [(1388, "acquisto"), (0, "zero"), (-123, "negativo")] {
                db.conn.execute(
                    "INSERT INTO investment_tx(account_id,security_id,date,kind,shares,price,fee,amount,memo)
                     VALUES(?1,?2,'2026-01-02','buy',72,?3,25,99922,?4)",
                    params![account.id, security.id, price, memo],
                ).unwrap();
            }
            db.conn.execute("DELETE FROM settings WHERE key=?1", params![INVESTMENT_PRICES_MILLI_KEY]).unwrap();
        }
        for _ in 0..2 {
            let db = Db::open(&path).unwrap();
            let rows = db.investment_transactions(None).unwrap();
            assert_eq!(rows.iter().map(|r| r.price.milli()).collect::<Vec<_>>(), vec![13_880, 0, -1_230]);
            assert_eq!(rows[0].amount, Money::from_cents(99_922));
            assert_eq!(rows[0].fee, Money::from_cents(25));
            assert_eq!(rows[0].memo, "acquisto");
            assert_eq!(db.securities().unwrap()[0].price, Price::from_milli(42_123));
            assert_eq!(db.setting(INVESTMENT_PRICES_MILLI_KEY).as_deref(), Some("1"));
        }
        {
            let db = Db::open(&path).unwrap();
            let mut row = db.investment_transactions(None).unwrap().remove(0);
            row.price = Price::from_milli(13_878);
            db.save_investment_tx(&mut row).unwrap();
        }
        {
            let db = Db::open(&path).unwrap();
            let row = db.investment_transactions(None).unwrap().remove(0);
            assert_eq!(row.price.milli(), 13_878);
            assert_eq!(row.price.value(row.shares), Money::from_cents(99_922));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn prezzi_movimenti_migrazione_fallita_non_altera_valori() {
        let db = Db::memory(false).unwrap();
        db.conn.execute("INSERT INTO accounts(id,name,kind) VALUES(1,'Test','investment')", []).unwrap();
        db.conn.execute("INSERT INTO securities(id,symbol,name) VALUES(1,'T','Test')", []).unwrap();
        db.conn.execute(
            "INSERT INTO investment_tx(account_id,security_id,date,price) VALUES(1,1,'2026-01-01',1234)", []
        ).unwrap();
        db.conn.execute("DELETE FROM settings WHERE key IN (?1,?2)", params![INVESTMENT_PRICES_MILLI_KEY, PRICES_MILLI_KEY]).unwrap();
        db.conn.execute("UPDATE securities SET price=4321 WHERE id=1", []).unwrap();
        db.conn.execute_batch(
            "CREATE TEMP TRIGGER fail_investment_marker BEFORE INSERT ON settings
             WHEN NEW.key='investment_prices_milli' BEGIN SELECT RAISE(ABORT,'test'); END;"
        ).unwrap();
        assert!(db.init_schema().is_err());
        let price: i64 = db.conn.query_row("SELECT price FROM investment_tx", [], |r| r.get(0)).unwrap();
        assert_eq!(price, 1234);
        let security_price: i64 = db.conn.query_row("SELECT price FROM securities", [], |r| r.get(0)).unwrap();
        assert_eq!(security_price, 4321);
        assert!(db.setting(PRICES_MILLI_KEY).is_none());
        assert!(db.setting(INVESTMENT_PRICES_MILLI_KEY).is_none());
        db.conn.execute_batch("DROP TRIGGER fail_investment_marker").unwrap();
        db.conn.execute("UPDATE investment_tx SET price=?1", params![i64::MAX]).unwrap();
        assert!(db.init_schema().is_err());
        let price: i64 = db.conn.query_row("SELECT price FROM investment_tx", [], |r| r.get(0)).unwrap();
        assert_eq!(price, i64::MAX);
        assert!(db.setting(INVESTMENT_PRICES_MILLI_KEY).is_none());
        db.set_setting(INVESTMENT_PRICES_MILLI_KEY, "future").unwrap();
        assert!(db.init_schema().is_err());
        let price: i64 = db.conn.query_row("SELECT price FROM investment_tx", [], |r| r.get(0)).unwrap();
        assert_eq!(price, i64::MAX);
    }

    #[test]
    fn il_backup_non_sostituisce_il_database_aperto_e_aggiorna_la_copia() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".parity")
            .join(format!("backup-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let live = dir.join("live.db");
        let backup = dir.join("backup.db");
        let db = Db::open_blank(&live).unwrap();
        db.set_setting("prova", "prima").unwrap();
        assert!(db.backup_to(&live).is_err());
        assert_eq!(db.setting("prova").as_deref(), Some("prima"));
        db.backup_to(&backup).unwrap();
        let occupied = dir.join("occupied");
        fs::create_dir(&occupied).unwrap();
        let sentinel = occupied.join("existing.txt");
        fs::write(&sentinel, b"preservare").unwrap();
        assert!(db.backup_to(&occupied).is_err());
        assert_eq!(fs::read(&sentinel).unwrap(), b"preservare");
        db.set_setting("prova", "dopo").unwrap();
        db.backup_to(&backup).unwrap();
        let copy = Connection::open(&backup).unwrap();
        let value: String = copy.query_row(
            "SELECT value FROM settings WHERE key='prova'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(value, "dopo");
        drop(copy);
        drop(db);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn il_reset_rimuove_anche_le_frazioni_orfane() {
        let mut db = Db::memory(true).unwrap();
        db.conn
            .execute(
                "INSERT INTO tx_split_orphans(transaction_id, category_id, amount, memo)
                 VALUES(999999, NULL, 100, 'orfana di prova')",
                [],
            )
            .unwrap();
        db.reset_to_seed().unwrap();
        let count: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM tx_split_orphans", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0, "il reset non deve lasciare frazioni orfane");
    }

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

    #[test]
    fn cambi_storici_alimentano_conversione_e_nota() {
        let db = Db::memory(false).unwrap();
        db.conn
            .execute_batch(
                "INSERT INTO currencies(id,iso_code,name) VALUES
                     (900,'EUR','Euro'), (901,'XTS','Valuta di prova');
                 INSERT INTO exchange_rates(from_currency,to_currency,date,rate,reversed)
                     VALUES (900,901,'2000-01-16',7.5,0);",
            )
            .unwrap();
        let (rate, date) = db.historical_rate("XTS").unwrap().expect("cambio importato");
        assert!((rate - 7.5).abs() < 1e-9);
        assert_eq!(date, NaiveDate::from_ymd_opt(2000, 1, 16).unwrap());
        assert_eq!(
            db.convert_currency(Money::from_units(75), "XTS", "EUR", 1.0)
                .unwrap(),
            Money::from_units(10)
        );
        let nota = crate::engine::currency::rate_note("XTS", Some((rate, date))).unwrap();
        assert!(nota.contains("Cambio storico del 16/01/2000"), "{nota}");
    }

    #[test]
    fn fixture_originale_con_conto_estero_converte_i_rendiconti() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("valuta_estera.mny");
        if !path.is_file() {
            eprintln!(
                "fixture {} assente: test del conto estero saltato",
                path.display()
            );
            return;
        }

        let mut db = Db::memory(false).unwrap();
        let report = crate::mny::import_mny(&mut db, &path).expect("import della fixture");
        assert_eq!(report.accounts, 12, "conti importati");
        assert_eq!(report.exchange_rates, 11, "cambi hcrncFrom");
        assert_eq!(db.base_currency(), "ITL");

        let conto = db
            .accounts()
            .unwrap()
            .into_iter()
            .find(|a| a.name == "Corrente")
            .expect("conto estero della fixture");
        assert_eq!(conto.currency, "EUR");
        assert_eq!(db.balance(conto.id).unwrap(), Money::from_units(-1_000));

        let data = NaiveDate::from_ymd_opt(2026, 11, 12).unwrap();
        let cambio = db
            .historical_rate_at("ITL", data)
            .unwrap()
            .expect("cambio EUR/ITL della fixture");
        assert!((cambio.0 - 1936.27).abs() < 0.001, "cambio inatteso: {}", cambio.0);
        assert_eq!(cambio.1, NaiveDate::from_ymd_opt(2000, 1, 16).unwrap());

        let patrimonio = crate::engine::reports::net_worth_at(&db, data).unwrap();
        let riga = patrimonio
            .accounts
            .iter()
            .find(|(nome, _, _)| nome == "Corrente")
            .expect("conto estero nel patrimonio");
        assert_eq!(riga.2, Money::from_units(-1_936_270));

        let flussi = crate::engine::reports::account_flows(
            &db,
            NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        )
        .unwrap();
        let flusso = flussi
            .iter()
            .find(|f| f.name == "Corrente")
            .expect("conto estero nei flussi");
        assert_eq!(flusso.outflow, Money::from_units(1_936_270));
        assert_eq!(flusso.closing, Money::from_units(-1_936_270));
        println!(
            "fixture estero: conto {} EUR, saldo {:?}, patrimonio {:?}",
            conto.name,
            db.balance(conto.id).unwrap(),
            riga.2
        );
    }

    #[test]
    fn il_rendiconto_usa_il_cambio_valido_alla_sua_data() {
        let db = Db::memory(false).unwrap();
        db.conn
            .execute_batch(
                "INSERT INTO currencies(id,iso_code,name) VALUES
                     (900,'EUR','Euro'), (901,'XTS','Valuta di prova');
                 INSERT INTO exchange_rates(from_currency,to_currency,date,rate,reversed)
                     VALUES (900,901,'2000-01-01',7.5,0),
                            (900,901,'2000-06-01',8.0,0);",
            )
            .unwrap();

        let marzo = NaiveDate::from_ymd_opt(2000, 3, 1).unwrap();
        let luglio = NaiveDate::from_ymd_opt(2000, 7, 1).unwrap();
        assert_eq!(
            db.historical_rate_at("XTS", marzo).unwrap(),
            Some((7.5, NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()))
        );
        assert_eq!(
            db.historical_rate_at("XTS", luglio).unwrap(),
            Some((8.0, NaiveDate::from_ymd_opt(2000, 6, 1).unwrap()))
        );
        assert_eq!(
            db.convert_currency_at(Money::from_units(750), "XTS", "EUR", 1.0, marzo)
                .unwrap(),
            Money::from_units(100)
        );
        assert_eq!(
            db.convert_currency_at(Money::from_units(800), "XTS", "EUR", 1.0, luglio)
                .unwrap(),
            Money::from_units(100)
        );
        // Il convertitore non datato continua a usare l'ultimo cambio.
        assert_eq!(db.historical_rate("XTS").unwrap().unwrap().0, 8.0);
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

    /// Un archivio creato prima del lotto prestiti non ha le tre colonne
    /// nuove: all'apertura vanno aggiunte senza perdere le righe esistenti.
    #[test]
    fn migra_le_colonne_dei_prestiti_su_archivio_esistente() {
        let dir = std::env::temp_dir().join(format!(
            "money_migra_prestiti_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("vecchio.db");
        let _ = std::fs::remove_file(&path);
        {
            let db = Db::open_blank(&path).unwrap();
            db.conn
                .execute_batch(
                    "ALTER TABLE accounts DROP COLUMN phonetic;
                     ALTER TABLE loan_terms DROP COLUMN other_expenses;
                     ALTER TABLE loan_plan DROP COLUMN expenses;
                     ALTER TABLE categories DROP COLUMN vat_rate;
                     ALTER TABLE transactions DROP COLUMN vat;
                     ALTER TABLE transactions DROP COLUMN vat_user;",
                )
                .unwrap();
        }
        let db = Db::open(&path).unwrap();
        let has_column = |table: &str, column: &str| -> bool {
            db.conn
                .prepare(&format!("PRAGMA table_info({table})"))
                .unwrap()
                .query_map([], |r| r.get::<_, String>(1))
                .unwrap()
                .filter_map(Result::ok)
                .any(|name| name == column)
        };
        assert!(has_column("accounts", "phonetic"));
        assert!(has_column("loan_terms", "other_expenses"));
        assert!(has_column("loan_plan", "expenses"));
        assert!(has_column("categories", "vat_rate"));
        assert!(has_column("transactions", "vat"));
        assert!(has_column("transactions", "vat_user"));
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Il seed demo non è un archivio senza IVA: porta l'aliquota della
    /// categoria 153 e i 366 valori IVA del campione (305 a zero, 61 a
    /// 600.000), così la funzione è visibile anche alla prima apertura.
    #[test]
    fn il_seed_demo_porta_l_iva_del_campione() {
        let db = Db::memory(true).unwrap();
        let category = db
            .categories()
            .unwrap()
            .into_iter()
            .find(|c| c.id == 153)
            .expect("categoria 153");
        assert_eq!(category.vat_rate, 20.0);
        let with_vat: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions WHERE vat IS NOT NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(with_vat, 366);
        let full_rate: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions WHERE category_id = 153
                 AND vat = ?1 AND vat_user = ?1",
                params![Money::from_units(600_000).cents()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(full_rate, 61);
    }

    /// L'aliquota della categoria e i due campi IVA dell'operazione
    /// sopravvivono a un salvataggio e rilettura dal database.
    #[test]
    fn l_iva_della_categoria_e_dell_operazione_torna_dal_database() {
        let db = Db::memory(true).unwrap();
        let mut category = Category::new("Fatture IVA", CategoryKind::Income, None);
        category.vat_rate = 20.0;
        db.save_category(&mut category).unwrap();
        let mut tx = Transaction::new(
            1,
            NaiveDate::from_ymd_opt(1995, 1, 2).unwrap(),
            Money::from_units(1_234_567),
        );
        tx.category_id = Some(category.id);
        tx.set_vat_user(Money::from_units(250_000));
        db.save_transaction(&mut tx).unwrap();

        let back = db.transaction(tx.id).unwrap().expect("operazione riletta");
        assert_eq!(back.vat, Some(Money::from_units(250_000)));
        assert_eq!(back.vat_user, Some(Money::from_units(250_000)));
        let categories = db.categories().unwrap();
        let saved = categories.iter().find(|c| c.id == category.id).unwrap();
        assert_eq!(saved.vat_rate, 20.0);
    }
}
