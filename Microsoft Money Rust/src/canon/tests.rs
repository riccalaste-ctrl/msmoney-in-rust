//! Test del contratto X: conteggi, quadratura, round-trip, confronto reale e
//! i dodici mutanti del §14. Un mutante che passa è un difetto del confronto.

use super::*;
use crate::storage::Db;
use chrono::NaiveDate;

fn sample() -> Canon {
    from_mny_file("assets/sample.mny").expect("assets/sample.mny")
}

#[test]
fn sample_conta_le_entita_del_nucleo() {
    let c = sample();
    assert_eq!(c.entities.accounts.len(), 11, "conti");
    assert_eq!(c.entities.categories.len(), 106, "categorie");
    assert_eq!(c.entities.transactions.len(), 665, "operazioni");
    assert_eq!(c.entities.securities.len(), 62, "titoli");
    assert_eq!(
        c.entities.securities.iter().filter(|s| s.symbol.is_empty()).count(),
        5,
        "simboli vuoti conservati, senza SEC<id>"
    );
    assert_eq!(c.entities.payees.len(), 9, "beneficiari");
    assert_eq!(c.entities.prices.len(), 5, "quotazioni");
    assert_eq!(c.entities.budgets.len(), 3, "preventivi con categoria");
    assert_eq!(c.entities.scheduled.len(), 18, "serie ricorrenti");
    assert_eq!(c.entities.parties.len(), 2, "clienti fatture");
    assert_eq!(c.entities.invoices.len(), 69, "fatture");
    assert_eq!(c.entities.invoice_lines.len(), 69, "righe fattura");
    assert_eq!(c.entities.invoice_payments.len(), 61, "pagamenti fattura");
    assert_eq!(c.entities.lots.len(), 5, "lotti");
    assert_eq!(c.entities.positions.len(), 14, "giacenze");
    assert_eq!(c.entities.investment_txs.len(), 7, "movimenti di investimento");
    let lot = c
        .entities
        .lots
        .iter()
        .find(|l| l.id.source == Some(1))
        .unwrap();
    assert_eq!(lot.quantity, 2000.0, "quantità del lotto");
    assert_eq!(
        lot.cost.as_ref().and_then(|m| m.x4()),
        Some(240_000_000_000),
        "costo dal movimento di acquisto"
    );
    assert!(lot.fee.is_none(), "nessuna commissione inventata");
    let position = c
        .entities
        .positions
        .iter()
        .find(|p| p.id.source == Some(5))
        .unwrap();
    assert_eq!(position.quantity, 2000.0, "giacenza dal conto");
    assert_eq!(position.account_id.as_ref().and_then(|a| a.source), Some(9));
    let investment = c
        .entities
        .investment_txs
        .iter()
        .find(|t| t.id.source == Some(3))
        .unwrap();
    assert_eq!(
        investment.price.as_ref().and_then(|m| m.x4()),
        Some(0),
        "prezzo sorgente ps del movimento 3, non il prezzo UI ricostruito"
    );
    assert!(investment.fee.is_none(), "htrn non ha commissione");
    assert_eq!(
        c.entities.scheduled_occurrences.len(),
        18,
        "occorrenze collegate alle serie"
    );
    assert!(
        c.entities
            .scheduled_occurrences
            .iter()
            .all(|o| o.series_id.is_some()),
        "nessuna occorrenza senza serie"
    );
    let series_of = |tx: i64| {
        c.entities
            .scheduled_occurrences
            .iter()
            .find(|o| o.id.source == Some(tx))
            .and_then(|o| o.series_id.as_ref())
            .and_then(|s| s.source)
    };
    assert_eq!(series_of(132), Some(6), "collegamento da htrnSrc");
    assert_eq!(
        series_of(618),
        Some(255),
        "gamba di trasferimento legata da grfstem"
    );
    assert_eq!(series_of(1440), Some(1189), "seconda gamba di trasferimento");
    for b in &c.entities.budgets {
        assert_eq!(b.months.len(), 12, "dodici rate per preventivo");
    }
    assert_eq!(
        c.unmapped_rows.len(),
        3,
        "solo i preventivi senza categoria restano fuori"
    );
    assert!(c.entities.splits.is_empty(), "htrn_5 vuota nel campione");
    assert!(!c.raw_tables.is_empty(), "le tabelle non comprese sono trasportate");
}

/// La quadratura è un obbligo del contratto (§13): ogni tabella deve
/// restituire esattamente le righe che il TDEF dichiara.
#[test]
fn ogni_tabella_legge_tutte_le_righe_dichiarate() {
    let mny = crate::mny::MnyDatabase::open("assets/sample.mny").unwrap();
    let mut bad = Vec::new();
    for name in mny.list_tables() {
        let Some(table) = mny.table(&name) else { continue };
        let rows = mny.read_table_exact(&name).unwrap();
        let legacy = mny.read_table(&name).unwrap();
        if rows.len() != legacy.len() {
            bad.push((name.clone(), "esatta vs legacy", rows.len(), legacy.len()));
            continue;
        }
        if rows.len() != table.num_rows {
            bad.push((name, "TDEF", table.num_rows, rows.len()));
        }
    }
    assert!(bad.is_empty(), "quadratura fallita: {bad:?}");
}

fn first_diff(a: &serde_json::Value, b: &serde_json::Value, path: &str) -> Option<String> {
    use serde_json::Value as J;
    match (a, b) {
        (J::Object(x), J::Object(y)) => {
            for (k, v) in x {
                match y.get(k) {
                    Some(w) => {
                        if let Some(p) = first_diff(v, w, &format!("{path}.{k}")) {
                            return Some(p);
                        }
                    }
                    None => return Some(format!("{path}.{k} manca a destra")),
                }
            }
            for k in y.keys() {
                if !x.contains_key(k) {
                    return Some(format!("{path}.{k} in più a destra"));
                }
            }
            None
        }
        (J::Array(x), J::Array(y)) => {
            if x.len() != y.len() {
                return Some(format!("{path} lunghezza {} vs {}", x.len(), y.len()));
            }
            for (i, (v, w)) in x.iter().zip(y.iter()).enumerate() {
                if let Some(p) = first_diff(v, w, &format!("{path}[{i}]")) {
                    return Some(p);
                }
            }
            None
        }
        (x, y) if x == y => None,
        (x, y) => Some(format!("{path}: {x} vs {y}")),
    }
}

#[test]
fn json_round_trip() {
    let c = sample();
    let text = to_json(&c).unwrap();
    let back = from_json(&text).unwrap();
    let a = serde_json::to_value(&c).unwrap();
    let b = serde_json::to_value(&back).unwrap();
    if let Some(path) = first_diff(&a, &b, "$") {
        panic!("round-trip diverso: {path}");
    }
    assert_eq!(c, back);
}

#[test]
fn confronto_reale_campione_contro_replica() {
    let dir = std::env::temp_dir().join(format!("money-canon-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("replica.db");
    let _ = std::fs::remove_file(&db_path);
    {
        let mut db = Db::open_blank(&db_path).unwrap();
        crate::mny::import_mny(&mut db, "assets/sample.mny").unwrap();
    }

    let originale = sample();
    let replica = from_db_file(&db_path).unwrap();
    let report = diff(&originale, &replica);

    let accounts = &report.entities["accounts"];
    assert_eq!((accounts.missing, accounts.extra, accounts.changed), (0, 0, 0), "{accounts:?}");
    assert!(matches!(
        accounts.status,
        Status::Same | Status::Normalized | Status::Partial
    ));

    let categories = &report.entities["categories"];
    assert_eq!(
        (categories.missing, categories.extra, categories.changed),
        (0, 0, 0),
        "{categories:?}"
    );
    assert!(matches!(
        categories.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    assert!(!categories.gaps.contains_key("GAP-013"));

    let transactions = &report.entities["transactions"];
    assert_eq!(
        (transactions.missing, transactions.extra, transactions.changed),
        (0, 0, 0),
        "{transactions:?}"
    );
    assert!(matches!(
        transactions.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    for gap in ["GAP-005", "GAP-006"] {
        assert!(!transactions.gaps.contains_key(gap), "{gap} ancora aperto");
    }

    let securities = &report.entities["securities"];
    assert_eq!(
        (securities.missing, securities.extra, securities.changed),
        (0, 0, 0),
        "{securities:?}"
    );
    assert!(!securities.gaps.contains_key("GAP-007"));

    let prices = &report.entities["prices"];
    assert_eq!(
        (prices.missing, prices.extra, prices.changed),
        (0, 0, 0),
        "{prices:?}"
    );
    assert!(matches!(
        prices.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    assert!(!prices.gaps.contains_key("GAP-002"));

    let payees = &report.entities["payees"];
    assert_eq!(
        (payees.missing, payees.extra, payees.changed),
        (0, 0, 0),
        "{payees:?}"
    );
    assert!(matches!(
        payees.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    assert!(!payees.gaps.contains_key("GAP-003"));

    let budgets = &report.entities["budgets"];
    assert_eq!(
        (budgets.missing, budgets.extra, budgets.changed),
        (0, 0, 0),
        "{budgets:?}"
    );
    // I campi confrontati coincidono; `PARTIAL` resta legittimo perché
    // `hbgtitm` ha colonne trasportate ma non modellate. Non è verde: è ambra.
    assert!(matches!(
        budgets.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    assert!(!budgets.gaps.contains_key("GAP-001"));

    let scheduled = &report.entities["scheduled"];
    assert_eq!(
        (scheduled.missing, scheduled.extra, scheduled.changed),
        (0, 0, 0),
        "{scheduled:?}"
    );
    assert!(matches!(
        scheduled.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    assert!(!scheduled.gaps.contains_key("GAP-008"));

    let occurrences = &report.entities["scheduled_occurrences"];
    assert_eq!(
        (occurrences.missing, occurrences.extra, occurrences.changed),
        (0, 0, 0),
        "{occurrences:?}"
    );
    assert!(matches!(
        occurrences.status,
        Status::Same | Status::Normalized | Status::Partial
    ));
    assert!(!occurrences.gaps.contains_key("GAP-008"));

    // Fuori perimetro restano le strutture non ancora modellate: il blocco
    // resta esplicito e non viene spacciato per verde.
    assert_eq!(report.entities["splits"].status, Status::Blocked);
    assert_eq!(report.entities["raw_tables"].status, Status::NotCovered);
    assert_eq!(report.exit_code(), 2, "bloccato/non coperto non è verde");
}

#[test]
fn fixture_originale_con_frazioni_non_perde_htrn_5() {
    let path = std::path::Path::new(".parity/loan_session3.mny");
    if !path.exists() {
        eprintln!("fixture .parity/loan_session3.mny assente: test non eseguito");
        return;
    }
    let c = from_mny_file(path).expect("fixture frazioni");
    assert_eq!(c.entities.splits.len(), 28, "htrn_5 del fixture");
    assert_eq!(
        c.entities.splits.iter().filter(|s| s.orphan).count(),
        6,
        "frazioni con padre sintetico"
    );
    assert_eq!(
        c.entities.splits.iter().filter(|s| !s.orphan).count(),
        22,
        "frazioni con transazione padre"
    );
    assert!(
        c.entities.splits.iter().all(|s| s.transaction_id.source.is_some()),
        "ogni frazione ha il padre"
    );
    assert!(
        c.entities.splits.iter().filter(|s| s.amount.is_some()).count() >= 28,
        "gli importi delle frazioni vengono dalla riga htrn, non dal padre"
    );

    let dir = std::env::temp_dir().join(format!("money-splits-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("splits.db");
    let _ = std::fs::remove_file(&db_path);
    let mut db = Db::open_blank(&db_path).unwrap();
    crate::mny::import_mny(&mut db, path).expect("import fixture frazioni");
    let normal: i64 = db
        .conn
        .query_row("SELECT COUNT(*) FROM tx_splits", [], |r| r.get(0))
        .unwrap();
    let orphan: i64 = db
        .conn
        .query_row("SELECT COUNT(*) FROM tx_split_orphans", [], |r| r.get(0))
        .unwrap();
    // Le 28 frazioni sono in X e in SQLite: le sei con padre sintetico senza
    // conto finiscono in `tx_split_orphans`, che conserva il dato senza
    // inventare un conto né violare la FK di `tx_splits`.
    assert_eq!(normal, 22, "frazioni normali");
    assert_eq!(orphan, 6, "frazioni orfane");
    assert_eq!(normal + orphan, 28, "frazioni totali");
    assert_eq!(c.entities.accounts.len(), 12, "nessun conto artificiale");
    let fk_errors: i64 = db
        .conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk_errors, 0, "integrità referenziale");
    let duplicate: i64 = db
        .conn
        .query_row(
            "SELECT (SELECT COUNT(*) - COUNT(DISTINCT id) FROM tx_splits) + \
                    (SELECT COUNT(*) - COUNT(DISTINCT id) FROM tx_split_orphans)",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(duplicate, 0, "nessun id duplicato");
    let loan = c
        .entities
        .loans
        .iter()
        .find(|l| l.account_id.source == Some(12))
        .expect("prestito 12");
    assert_eq!(loan.annual_rate, 5.0);
    assert_eq!(loan.months, 60);
    assert_eq!(loan.principal.as_ref().and_then(|m| m.x4()), Some(100_000_000_000));
    let stored_loan: i64 = db
        .conn
        .query_row("SELECT COUNT(*) FROM loan_terms WHERE account_id=12", [], |r| r.get(0))
        .unwrap();
    assert_eq!(stored_loan, 1, "condizioni prestito persistite");
    let db_view = crate::canon::from_db_file(&db_path).unwrap();
    assert_eq!(db_view.entities.splits.len(), 28, "frazioni da from_db");
    assert_eq!(
        db_view.entities.splits.iter().filter(|s| s.orphan).count(),
        6,
        "orfane distinte da from_db"
    );
    assert_eq!(
        db_view.entities.splits.iter().filter(|s| !s.orphan).count(),
        22,
        "normali da from_db"
    );
    let persisted_loan = db_view
        .entities
        .loans
        .iter()
        .find(|l| l.account_id.source == Some(12))
        .expect("prestito 12 in from_db");
    assert_eq!(persisted_loan.annual_rate, 5.0);
    assert_eq!(persisted_loan.months, 60);
    assert_eq!(
        persisted_loan.principal.as_ref().and_then(|m| m.x4()),
        Some(100_000_000_000)
    );
    // La sostituzione dell'archivio non deve accumulare le frazioni vecchie.
    crate::mny::import_mny(&mut db, "assets/sample.mny").expect("sostituzione archivio");
    let replaced: i64 = db
        .conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM tx_splits) + \
                    (SELECT COUNT(*) FROM tx_split_orphans)",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(replaced, 0, "frazioni del file precedente rimosse");
    // Il database di prova contiene dati dell'archivio locale: non lasciarlo
    // nella temp del sistema dopo il test.
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fixture_sostituzione_archivio_ricostruisce_le_frazioni() {
    let path = std::path::Path::new(".parity/loan_session3.mny");
    if !path.exists() {
        eprintln!("fixture .parity/loan_session3.mny assente: test non eseguito");
        return;
    }
    let dir = std::env::temp_dir().join(format!("money-replace-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("replace.db");
    let _ = std::fs::remove_file(&db_path);
    let mut db = Db::open_blank(&db_path).unwrap();
    crate::mny::import_mny(&mut db, path).expect("primo import");
    let first = |db: &Db| -> i64 {
        db.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM tx_splits) + \
                    (SELECT COUNT(*) FROM tx_split_orphans)",
            [],
            |r| r.get(0),
        ).unwrap()
    };
    assert_eq!(first(&db), 28);
    // Il nuovo archivio senza frazioni deve eliminare quelle del precedente.
    crate::mny::import_mny(&mut db, "assets/sample.mny").expect("import senza frazioni");
    assert_eq!(first(&db), 0, "frazioni vecchie non rimosse");
    // Reimportare l'archivio con frazioni deve ricostruirle esattamente.
    crate::mny::import_mny(&mut db, path).expect("reimport");
    let normal: i64 = db.conn.query_row("SELECT COUNT(*) FROM tx_splits", [], |r| r.get(0)).unwrap();
    let orphan: i64 = db.conn.query_row("SELECT COUNT(*) FROM tx_split_orphans", [], |r| r.get(0)).unwrap();
    assert_eq!((normal, orphan), (22, 6), "ricostruzione completa");
    let duplicate: i64 = db.conn.query_row(
        "SELECT (SELECT COUNT(*) - COUNT(DISTINCT id) FROM tx_splits) + \
                (SELECT COUNT(*) - COUNT(DISTINCT id) FROM tx_split_orphans)",
        [],
        |r| r.get(0),
    ).unwrap();
    assert_eq!(duplicate, 0, "nessuna duplicazione dopo la sostituzione");
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn budget_conserva_anni_mesi_nulli_e_zero() {
    let dir = std::env::temp_dir().join(format!("money-budget-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("budget.db");
    let _ = std::fs::remove_file(&db_path);
    {
        let _db = Db::open_blank(&db_path).unwrap();
    }
    {
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "INSERT INTO budget_years(category_id,year,monthly_x4,occasional_x4) VALUES(1,1999,0,NULL);\n             INSERT INTO budget_years(category_id,year,monthly_x4,occasional_x4) VALUES(1,2000,1234,5678);\n             INSERT INTO budget_months(category_id,year,month,amount_x4) VALUES(1,1999,1,0);\n             INSERT INTO budget_months(category_id,year,month,amount_x4) VALUES(1,2000,2,250);\n             INSERT INTO budget_months(category_id,year,month,amount_x4) VALUES(1,2000,3,0);",
        )
        .unwrap();
    }

    let c = from_db_file(&db_path).unwrap();
    assert_eq!(c.entities.budgets.len(), 2, "un preventivo per anno");

    let y1999 = c.entities.budgets.iter().find(|b| b.year == 1999).unwrap();
    assert_eq!(y1999.months.len(), 12);
    assert_eq!(y1999.monthly.as_ref().unwrap().amount, 0, "zero conservato");
    assert!(y1999.occasional.is_none(), "nullo conservato");
    assert_eq!(y1999.months[0].as_ref().unwrap().amount, 0);
    assert!(y1999.months[1].is_none(), "mese non impostato resta nullo");

    let y2000 = c.entities.budgets.iter().find(|b| b.year == 2000).unwrap();
    assert_eq!(y2000.monthly.as_ref().unwrap().amount, 1234);
    assert_eq!(y2000.occasional.as_ref().unwrap().amount, 5678);
    assert!(y2000.months[0].is_none());
    assert_eq!(y2000.months[1].as_ref().unwrap().amount, 250);
    assert_eq!(y2000.months[2].as_ref().unwrap().amount, 0);
    assert!(y2000.months[3..].iter().all(|m| m.is_none()));
}

#[test]
fn confronto_reale_riferimento_contro_replica() {
    let path = std::path::Path::new(".parity/reference.mny");
    assert!(
        path.exists(),
        "archivio di riferimento assente: {}",
        path.display()
    );
    let dir = std::env::temp_dir().join(format!("money-canon-ref-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("reference.db");
    let _ = std::fs::remove_file(&db_path);
    {
        let mut db = Db::open_blank(&db_path).unwrap();
        crate::mny::import_mny(&mut db, path).unwrap();
    }

    let originale = from_mny_file(path).unwrap();
    assert_eq!(originale.entities.transactions.len(), 1063, "operazioni");
    assert_eq!(originale.entities.payees.len(), 242, "beneficiari");
    assert_eq!(originale.entities.prices.len(), 7, "quotazioni");
    assert_eq!(originale.entities.budgets.len(), 2, "preventivi");

    let replica = from_db_file(&db_path).unwrap();
    let report = diff(&originale, &replica);
    for entity in [
        "accounts",
        "categories",
        "transactions",
        "securities",
        "prices",
        "payees",
        "budgets",
        "scheduled",
        "scheduled_occurrences",
        "parties",
        "invoices",
        "invoice_lines",
        "invoice_payments",
        "lots",
        "positions",
        "investment_txs",
    ] {
        let e = &report.entities[entity];
        assert_eq!(
            (e.missing, e.extra, e.changed),
            (0, 0, 0),
            "{entity}: {e:?}"
        );
        for gap in [
            "GAP-001", "GAP-002", "GAP-003", "GAP-005", "GAP-006", "GAP-007",
            "GAP-013",
        ] {
            assert!(!e.gaps.contains_key(gap), "{entity} ancora {gap}");
        }
    }
}

#[test]
fn import_preserva_il_budget_mensile_senza_rate() {
    let dir = std::env::temp_dir().join(format!("money-budget-ui-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("budget-ui.db");
    let _ = std::fs::remove_file(&db_path);
    {
        let mut db = Db::open_blank(&db_path).unwrap();
        crate::mny::import_mny(&mut db, "assets/sample.mny").unwrap();
    }
    let db = Db::open(&db_path).unwrap();
    // La rata esplicita di 154 è assente, ma `amtMonthly` è 3.000.000,00:
    // la UI deve continuare a mostrarla, non perdere il budget.
    assert_eq!(
        db.budget_amount(154, "2000-02").unwrap(),
        crate::money::Money::from_units(3_000_000)
    );
}

#[test]
fn import_fatture_del_campione() {
    let dir = std::env::temp_dir().join(format!("money-invoice-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("invoice.db");
    let _ = std::fs::remove_file(&db_path);
    {
        let mut db = Db::open_blank(&db_path).unwrap();
        let report = crate::mny::import_mny(&mut db, "assets/sample.mny").unwrap();
        assert_eq!((report.invoices, report.invoice_lines, report.invoice_payments), (69, 69, 61));
    }
    let mut db = Db::open(&db_path).unwrap();
    assert_eq!(db.parties().unwrap().len(), 2, "clienti importati");
    let invoices = db.invoices().unwrap();
    assert_eq!(invoices.len(), 69, "fatture importate");
    assert_eq!(invoices.iter().filter(|i| i.paid).count(), 61, "pagate");
    assert_eq!(invoices.iter().filter(|i| !i.paid).count(), 8, "aperte");
    assert!(invoices.iter().all(|i| i.lines.len() == 1), "una riga per fattura");

    let first = invoices.iter().find(|i| i.number == "1").unwrap();
    assert_eq!(first.party_id, Some(1), "cliente CTE");
    assert_eq!(first.date, NaiveDate::from_ymd_opt(1994, 11, 30).unwrap());
    assert_eq!(first.due_date, NaiveDate::from_ymd_opt(1994, 12, 30).unwrap());
    let totals = crate::engine::invoices::totals(&first.lines);
    assert_eq!(totals.taxable, crate::money::Money::from_units(3_000_000));
    assert_eq!(totals.vat, crate::money::Money::from_units(600_000));
    assert_eq!(totals.total, crate::money::Money::from_units(3_600_000));

    let payments: i64 = db
        .conn
        .query_row("SELECT COUNT(*) FROM invoice_payments", [], |r| r.get(0))
        .unwrap();
    assert_eq!(payments, 61, "pagamenti importati");

    // La fattura importata è modificabile con lo stesso percorso della UI.
    let mut edit = first.clone();
    edit.notes = "verificata".into();
    db.save_invoice(&mut edit).unwrap();
    assert_eq!(db.invoice(first.id).unwrap().unwrap().notes, "verificata");
    db.set_invoice_paid(first.id, false).unwrap();
    assert!(!db.invoice(first.id).unwrap().unwrap().paid);
}

// ---------------------------------------------------------------- mutanti

fn fixture() -> Canon {
    let mut c = Canon::new(
        "2026-11-10T00:00:00Z",
        Source {
            kind: "mny".into(),
            path: "fixture".into(),
            sha256: String::new(),
            bytes: 0,
        },
    );
    c.entities.accounts.push(Account {
        id: EntityRef::id(1),
        name: "Conto".into(),
        kind: "bank".into(),
        currency: "EUR".into(),
        opening_balance: Some(Money::new(0, 4, "EUR")),
        closed: false,
        institution: "Banca".into(),
        extra: Vec::new(),
    });
    c.entities.categories.push(Category {
        id: EntityRef::id(10),
        name: "Spesa".into(),
        parent_id: None,
        vat_rate: 22.0,
        l_type: Some(0),
        hct: Some(0),
        n_level: Some(1),
        tax: false,
        extra: Vec::new(),
    });
    c.entities.payees.push(Payee {
        id: EntityRef::by_name("Fornitore"),
        name: "Fornitore".into(),
        extra: Vec::new(),
    });
    c.entities.securities.push(Security {
        id: EntityRef::id(20),
        symbol: "ABC".into(),
        name: "Alfa".into(),
        kind: "titolo".into(),
        extra: Vec::new(),
    });
    c.entities.transactions.push(Transaction {
        id: EntityRef::id(100),
        account_id: EntityRef::id(1),
        date: Some(DateValue::date("2000-01-01")),
        amount: Some(Money::new(123_456, 4, "EUR")),
        payee: Some(EntityRef::by_name("Fornitore")),
        category_id: Some(EntityRef::id(10)),
        memo: "memo".into(),
        number: "1".into(),
        cleared: false,
        transfer_account_id: None,
        security_id: None,
        vat: None,
        vat_user: None,
        dt_sent: None,
        dt_cleared: None,
        dt_post: None,
        extra: Vec::new(),
    });
    c.entities.splits.push(Split {
        id: EntityRef::id(200),
        transaction_id: EntityRef::id(100),
        position: 0,
        category_id: Some(EntityRef::id(10)),
        amount: Some(Money::new(61_728, 4, "EUR")),
        memo: "meta".into(),
        orphan: false,
        extra: Vec::new(),
    });
    c.entities.prices.push(Price {
        security_id: EntityRef::id(20),
        date: Some(DateValue::date("2000-01-31")),
        value: Some(Money::new(13_878, 4, "EUR")),
        extra: Vec::new(),
    });
    c.entities.budgets.push(Budget {
        category_id: EntityRef::id(10),
        year: 2000,
        monthly: Some(Money::new(100_000, 4, "EUR")),
        occasional: None,
        months: vec![None; 12],
        extra: Vec::new(),
    });
    c.raw_tables.push(RawTable {
        name: "htest".into(),
        rows: 1,
        columns: vec![RawColumn {
            name: "id".into(),
            kind: "long".into(),
        }],
        data: vec![vec![serde_json::json!(1)]],
    });
    c.sort();
    c
}

fn status_of(base: &Canon, mutated: &Canon, entity: &str) -> Status {
    diff(base, mutated).entities[entity].status
}

#[test]
fn fixture_identica_e_tutta_verde() {
    let c = fixture();
    let report = diff(&c, &c);
    for (name, entity) in &report.entities {
        assert_eq!(entity.status, Status::Same, "{name}: {entity:?}");
    }
    assert_eq!(report.exit_code(), 0);
}

#[test]
fn m1_un_centesimo() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions[0].amount.as_mut().unwrap().amount += 100;
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m2_una_data() {
    let base = fixture();
    let mut m = base.clone();
    let next = NaiveDate::parse_from_str("2000-01-01", "%Y-%m-%d").unwrap()
        + chrono::Duration::days(1);
    m.entities.transactions[0].date = Some(DateValue::date(next.format("%Y-%m-%d").to_string()));
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m3_campo_obbligatorio_mancante() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions[0].date = None;
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m4_null_diventa_zero() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions[0].vat = Some(Money::new(0, 4, "EUR"));
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m5_identificatore_modificato() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions[0].id = EntityRef::id(101);
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m6_operazione_duplicata() {
    let base = fixture();
    let mut m = base.clone();
    let mut copy = m.entities.transactions[0].clone();
    copy.id = EntityRef::id(102);
    m.entities.transactions.push(copy);
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m7_operazione_mancante() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions.clear();
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m8_categoria_cambiata() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions[0].category_id = Some(EntityRef::id(11));
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m9_riconciliata_invertita() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.transactions[0].cleared = true;
    assert_eq!(status_of(&base, &m, "transactions"), Status::Functional);
}

#[test]
fn m10_frazione_rimossa() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.splits.clear();
    assert_eq!(status_of(&base, &m, "splits"), Status::Functional);
}

#[test]
fn m11_valuta_diversa() {
    let base = fixture();
    let mut m = base.clone();
    m.entities.accounts[0].currency = "USD".into();
    assert_eq!(status_of(&base, &m, "accounts"), Status::Functional);
}

#[test]
fn m12_riga_in_piu_nelle_tabelle_grezze() {
    let base = fixture();
    let mut m = base.clone();
    m.raw_tables[0].rows += 1;
    m.raw_tables[0].data.push(vec![serde_json::json!(2)]);
    assert_eq!(status_of(&base, &m, "raw_tables"), Status::Functional);
}

#[test]
fn scala_diversa_stesso_valore_e_normalizzata() {
    // 12345,60 EUR in due rappresentazioni: 12345600e-4 e 1234560e-2.
    let mut a = fixture();
    a.entities.transactions[0].amount = Some(Money::new(12_345_600, 4, "EUR"));
    let mut b = fixture();
    b.entities.transactions[0].amount = Some(Money::new(123_456, 2, "EUR"));
    let report = diff(&a, &b);
    assert_eq!(report.entities["transactions"].status, Status::Normalized);
    assert_eq!(report.entities["transactions"].changed, 0);
}
