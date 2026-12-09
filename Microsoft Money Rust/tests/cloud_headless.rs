//! Test d'integrazione senza interfaccia grafica.
//!
//! Girano anche su Linux (GitHub Actions): aprono l'archivio certificato
//! `.parity/reference.mny`, lo importano nel database SQLite e confrontano i
//! rendiconti con i totali letti dall'originale in RENDICONTI_ORIGINALE.md.
//! Il secondo test simula un profilo Windows per verificare dove il programma
//! scrive i suoi file, senza leggere le variabili d'ambiente del processo.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use microsoft_money_rust::engine::reports;
use microsoft_money_rust::model::AccountKind;
use microsoft_money_rust::money::Money;
use microsoft_money_rust::{mny, paths, storage::Db};

/// Un database temporaneo che chiude la connessione prima di cancellare il
/// file: su Windows un `.db` aperto non si può rimuovere.
struct TempDb {
    path: PathBuf,
    db: Option<Db>,
}

impl TempDb {
    fn open(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "money_cloud_{}_{}.db",
            name,
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        let db = Db::open(&path).expect("apro il database di prova");
        Self {
            path,
            db: Some(db),
        }
    }

    fn db(&self) -> &Db {
        self.db.as_ref().expect("database aperto")
    }

    fn db_mut(&mut self) -> &mut Db {
        self.db.as_mut().expect("database aperto")
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        self.db = None;
        let _ = fs::remove_file(&self.path);
    }
}

fn archive() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".parity")
        .join("reference.mny")
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("data valida")
}

/// I totali attesi sono quelli che l'originale mostra sulle sue schermate.
/// Se cambiano, il test deve fallire: non sono valori calcolati qui.
#[test]
fn i_rendiconti_dell_archivio_certificato_sono_quelli_dell_originale() {
    let mut store = TempDb::open("rendiconti");
    let report = mny::import_mny(store.db_mut(), archive()).expect("importo l'archivio certificato");

    // Conteggi dell'import: l'archivio certificato non è il file di esempio.
    assert_eq!(report.base_currency, "EUR");
    assert_eq!(report.accounts, 5);
    assert_eq!(report.categories, 108);
    assert_eq!(report.transactions, 1063);
    assert_eq!(report.securities, 59);
    assert_eq!(report.holdings, 2);

    // Conto economico 01/01/2026 – 31/12/2026.
    let income = reports::income_statement(store.db(), date(2026, 1, 1), date(2026, 12, 31))
        .expect("conto economico");
    assert_eq!(income.total_income, Money::from_cents(413_816));
    assert_eq!(income.total_expense, Money::from_cents(389_104));
    assert_eq!(income.net, Money::from_cents(24_712));

    // Patrimonio netto al 31/12/2026: il conto di investimento resta fuori.
    let worth = reports::net_worth_at(store.db(), date(2026, 12, 31)).expect("patrimonio");
    assert_eq!(worth.assets, Money::from_cents(100_130));
    assert_eq!(worth.liabilities, Money::ZERO);
    assert_eq!(worth.net, Money::from_cents(100_130));
    let saldi: HashMap<&str, Money> = worth
        .accounts
        .iter()
        .map(|(name, _, balance)| (name.as_str(), *balance))
        .collect();
    assert_eq!(saldi.get("Fineco Corrente"), Some(&Money::from_cents(64_928)));
    assert_eq!(
        saldi.get("Postepay Evolution"),
        Some(&Money::from_cents(32_894))
    );
    assert_eq!(saldi.get("Revolut Corrente"), Some(&Money::from_cents(2_308)));
    assert_eq!(saldi.get("Registro fatture"), Some(&Money::ZERO));
    assert!(
        !worth
            .accounts
            .iter()
            .any(|(_, kind, _)| *kind == AccountKind::Investment),
        "il conto di investimento non entra nel patrimonio"
    );
    assert_eq!(
        worth
            .by_kind
            .iter()
            .filter(|(kind, _)| *kind == AccountKind::Bank || *kind == AccountKind::Cash)
            .map(|(_, value)| *value)
            .sum::<Money>(),
        Money::from_cents(100_130),
        "Conti bancari e cassa"
    );

    // La seconda data dell'originale prova che il rendiconto è davvero datato.
    let old = reports::net_worth_at(store.db(), date(2024, 12, 31)).expect("patrimonio 2024");
    assert_eq!(old.net, Money::from_cents(46_393));

    // Flusso di cassa: dodici colonne e il totale che coincide con il conto
    // economico. Novembre e dicembre non hanno operazioni.
    let flow = reports::cash_flow(store.db(), date(2026, 1, 1), 12).expect("flusso");
    assert_eq!(flow.len(), 12);
    assert_eq!(flow[0].month, "2026-01");
    assert_eq!(flow[0].inflow, Money::from_cents(14_870));
    assert_eq!(flow[0].outflow, Money::from_cents(12_167));
    assert_eq!(flow[0].net(), Money::from_cents(2_703));
    assert_eq!(flow[5].inflow, Money::from_cents(93_810));
    assert_eq!(flow[5].outflow, Money::from_cents(166_610));
    assert_eq!(flow[10].month, "2026-11");
    assert_eq!(flow[10].net(), Money::ZERO);
    let inflow: Money = flow.iter().map(|month| month.inflow).sum();
    let outflow: Money = flow.iter().map(|month| month.outflow).sum();
    assert_eq!(inflow, income.total_income);
    assert_eq!(outflow, income.total_expense);
    assert_eq!(inflow - outflow, income.net);
}

/// Un profilo Windows simulato: la stessa struttura di `%LOCALAPPDATA%` e
/// `%USERPROFILE%`, senza dipendere dall'ambiente in cui gira il test.
struct FakeEnv(Vec<(&'static str, OsString)>);

impl paths::Env for FakeEnv {
    fn get(&self, key: &str) -> Option<OsString> {
        self.0
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.clone())
    }
}

#[test]
fn i_percorsi_seguono_le_regole_di_windows() {
    let local = r"C:\Users\Riccardo\AppData\Local";
    let env = FakeEnv(vec![
        ("LOCALAPPDATA", OsString::from(local)),
        ("USERPROFILE", OsString::from(r"C:\Users\Riccardo")),
    ]);
    assert_eq!(
        paths::data_dir_from(&env),
        PathBuf::from(local).join("Money2000Rust")
    );
    assert_eq!(
        paths::install_dir_from(&env),
        PathBuf::from(local).join("Programs").join("Money2000")
    );

    // Senza LOCALAPPDATA si usa il profilo; MONEY2000RUST_HOME vince su tutto.
    let env = FakeEnv(vec![("USERPROFILE", OsString::from(r"C:\Users\Riccardo"))]);
    assert_eq!(
        paths::install_dir_from(&env),
        PathBuf::from(r"C:\Users\Riccardo")
            .join("AppData")
            .join("Local")
            .join("Programs")
            .join("Money2000")
    );
    let env = FakeEnv(vec![
        ("LOCALAPPDATA", OsString::from(local)),
        ("MONEY2000RUST_HOME", OsString::from(r"D:\archivi\prova")),
    ]);
    assert_eq!(
        paths::data_dir_from(&env),
        PathBuf::from(r"D:\archivi\prova")
    );
}
