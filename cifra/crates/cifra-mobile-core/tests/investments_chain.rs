//! Catena completa degli investimenti sul telefono, dal registro vuoto ai
//! nove report, più il viaggio dell'archivio su loopback.
//!
//! Il test guida le stesse funzioni che i comandi Tauri chiamano: non c'è una
//! seconda strada. Se un report torna vuoto su un archivio popolato, qui si
//! vede.

use cifra_api::SecurityOperationKind;
use cifra_mobile_core::investments::{self, SecurityOperationInput};
use cifra_mobile_core::{ledger, transfer, MobileVault};
use chrono::NaiveDate;
use std::path::PathBuf;
use tempfile::TempDir;

const PASSWORD: &str = "password-archivio-2026";
const AS_OF: (i32, u32, u32) = (2026, 6, 30);

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn as_of() -> NaiveDate {
    day(AS_OF.0, AS_OF.1, AS_OF.2)
}

fn date_text(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}

/// Crea un archivio nuovo come fa l'app al primo avvio: vault vuoto e conti
/// interni.
fn new_archive(dir: &TempDir, name: &str) -> (PathBuf, PathBuf, MobileVault) {
    let db = dir.path().join(name);
    let keys = dir.path().join(format!("{name}.keys"));
    let (mut vault, _recovery) = MobileVault::create(&db, PASSWORD).unwrap();
    ledger::ensure_defaults(vault.store_mut()).unwrap();
    vault.save().unwrap();
    (db, keys, vault)
}

/// Identificativi utili al test: gli altri restano locali a `seed`.
struct Seeded {
    equity: String,
}

/// Popola l'archivio con due strumenti e cinque operazioni, come farebbe
/// l'utente dalle schermate di inserimento.
fn seed(vault: &mut MobileVault) -> Seeded {
    ledger::add_account(vault.store_mut(), "Conto corrente", 5_000_000).unwrap();
    let cash = vault
        .store()
        .accounts()
        .unwrap()
        .into_iter()
        .find(|account| account.name == "Conto corrente")
        .unwrap()
        .id
        .0
        .to_string();
    let holding = investments::security_account_add(vault.api_mut(), "Conto titoli").unwrap();
    let equity = investments::security_add(
        vault.api_mut(),
        "ETF Azioni Mondo",
        "etf",
        "EUR",
        Some("SWDA"),
        Some("IE00B4L5Y983"),
        Some("Azioni"),
    )
    .unwrap();
    let bond = investments::security_add(
        vault.api_mut(),
        "BTP 2030",
        "bond",
        "EUR",
        Some("BTP30"),
        None,
        Some("Obbligazioni"),
    )
    .unwrap();

    let operation = |kind: SecurityOperationKind,
                     on: NaiveDate,
                     security: &str,
                     quantity: Option<&str>,
                     price: Option<&str>,
                     fees: Option<i64>,
                     amount: Option<i64>,
                     memo: &str| SecurityOperationInput {
        kind,
        date: date_text(on),
        security_id: Some(security.to_string()),
        destination_security_id: None,
        account_id: holding.clone(),
        cash_account_id: Some(cash.clone()),
        destination_account_id: None,
        quantity: quantity.map(str::to_string),
        destination_quantity: None,
        unit_price: price.map(str::to_string),
        fees_minor: fees,
        amount_minor: amount,
        category_id: None,
        method: None,
        ratio: None,
        memo: memo.to_string(),
    };

    investments::operation_add(
        vault.api_mut(),
        &operation(
            SecurityOperationKind::Buy,
            day(2026, 1, 15),
            &equity,
            Some("10"),
            Some("100"),
            Some(500),
            None,
            "Primo acquisto",
        ),
    )
    .unwrap();
    investments::operation_add(
        vault.api_mut(),
        &operation(
            SecurityOperationKind::Buy,
            day(2026, 2, 10),
            &equity,
            Some("5"),
            Some("110"),
            None,
            None,
            "Secondo acquisto",
        ),
    )
    .unwrap();
    investments::operation_add(
        vault.api_mut(),
        &operation(
            SecurityOperationKind::Buy,
            day(2026, 3, 5),
            &bond,
            Some("20"),
            Some("98"),
            Some(200),
            None,
            "Acquisto BTP",
        ),
    )
    .unwrap();
    investments::operation_add(
        vault.api_mut(),
        &operation(
            SecurityOperationKind::Sell,
            day(2026, 5, 20),
            &equity,
            Some("5"),
            Some("130"),
            Some(150),
            None,
            "Vendita parziale",
        ),
    )
    .unwrap();
    // Seconda vendita: chiude esattamente il primo lotto (dieci pezzi), così il
    // registro mostra un lotto chiuso accanto a quelli ancora aperti.
    investments::operation_add(
        vault.api_mut(),
        &operation(
            SecurityOperationKind::Sell,
            day(2026, 5, 21),
            &equity,
            Some("6"),
            Some("130"),
            Some(150),
            None,
            "Chiusura del primo lotto",
        ),
    )
    .unwrap();
    investments::operation_add(
        vault.api_mut(),
        &operation(
            SecurityOperationKind::Dividend,
            day(2026, 4, 2),
            &equity,
            None,
            None,
            None,
            Some(3_200),
            "Dividendo",
        ),
    )
    .unwrap();

    // Commissione di gestione: si addebita sul conto di liquidità.
    investments::operation_add(
        vault.api_mut(),
        &SecurityOperationInput {
            kind: SecurityOperationKind::Fee,
            date: date_text(day(2026, 6, 1)),
            security_id: None,
            destination_security_id: None,
            account_id: cash.clone(),
            cash_account_id: Some(cash.clone()),
            destination_account_id: None,
            quantity: None,
            destination_quantity: None,
            unit_price: None,
            fees_minor: None,
            amount_minor: Some(250),
            category_id: None,
            method: None,
            ratio: None,
            memo: "Commissione annuale".into(),
        },
    )
    .unwrap();

    // Prezzi di mercato: l'ultimo prezzo dà il valore delle posizioni.
    investments::price_add(vault.api_mut(), &equity, day(2026, 6, 26), "135").unwrap();
    investments::price_add(vault.api_mut(), &bond, day(2026, 6, 26), "101").unwrap();
    vault.save().unwrap();

    Seeded { equity }
}

/// Tutti i report che le schermate mostrano, in un colpo solo.
struct Reports {
    positions: String,
    register: String,
    lots: String,
    allocation: String,
    rebalance: String,
    performance: String,
    realized: String,
    tax: String,
    sell: String,
}

fn reports(vault: &MobileVault) -> Reports {
    let api = vault.api();
    let as_of = as_of();
    let positions = investments::overview(api, as_of, None, None).unwrap();
    let register =
        investments::operations(api, day(2026, 1, 1), as_of, None, None).unwrap();
    let lots = investments::lots(api, as_of).unwrap();
    let allocation = investments::allocation(api, as_of).unwrap();
    let rebalance = investments::rebalance(api, as_of, 0).unwrap();
    let performance =
        investments::performance(api, day(2026, 1, 1), as_of).unwrap();
    let realized = investments::realized(api, as_of).unwrap();
    let tax = investments::annual_tax(api, as_of).unwrap();
    let sell = investments::sell_today(api, as_of).unwrap();
    Reports {
        positions: serde_json::to_string(&positions).unwrap(),
        register: serde_json::to_string(&register).unwrap(),
        lots: serde_json::to_string(&lots).unwrap(),
        allocation: serde_json::to_string(&allocation).unwrap(),
        rebalance: serde_json::to_string(&rebalance).unwrap(),
        performance: serde_json::to_string(&performance).unwrap(),
        realized: serde_json::to_string(&realized).unwrap(),
        tax: serde_json::to_string(&tax).unwrap(),
        sell: serde_json::to_string(&sell).unwrap(),
    }
}

impl Reports {
    fn all(&self) -> [(&'static str, &String); 9] {
        [
            ("posizioni", &self.positions),
            ("registro", &self.register),
            ("lotti", &self.lots),
            ("allocazione", &self.allocation),
            ("ribilanciamento", &self.rebalance),
            ("performance", &self.performance),
            ("plusvalenze", &self.realized),
            ("report fiscale", &self.tax),
            ("se vendo oggi", &self.sell),
        ]
    }
}

#[test]
fn archivio_nuovo_popola_i_nove_report() {
    let dir = TempDir::new().unwrap();
    let (_db, _keys, mut vault) = new_archive(&dir, "catena.cifra");
    let seeded = seed(&mut vault);

    // Registro del portafoglio: due posizioni reali, non un archivio vuoto.
    let positions = investments::overview(vault.api(), as_of(), None, None).unwrap();
    assert_eq!(positions.lines.len(), 2, "attese due posizioni");
    assert!(positions.empty.is_none(), "il motore dichiara registro vuoto");
    assert!(positions.total_value.minor > 0, "valore di mercato assente");
    assert!(positions.total_cost.minor > 0, "costo fiscale assente");
    assert!(
        positions.lines.iter().any(|line| line.security_id == seeded.equity),
        "manca lo strumento azionario"
    );

    // Registro operazioni: acquisti, vendite, proventi, commissioni.
    let register =
        investments::operations(vault.api(), day(2026, 1, 1), as_of(), None, None).unwrap();
    // Il registro nasce da lotti, scarichi e proventi: la commissione
    // autonoma non è un'operazione su titolo e vive nei movimenti.
    assert!(register.rows.len() >= 5, "operazioni mancanti: {}", register.rows.len());
    for kind in ["buy", "sell", "dividend"] {
        assert!(
            register.rows.iter().any(|row| row.kind == kind),
            "manca la riga {kind} nel registro"
        );
    }
    assert!(register.empty.is_none());
    assert!(register.purchase_total.minor > 0, "acquisti a zero");
    assert!(register.sale_total.minor > 0, "vendite a zero");
    assert!(register.income_total.minor > 0, "proventi a zero");
    assert!(register.fees_total.minor > 0, "commissioni a zero");

    // La commissione autonoma resta nei movimenti del conto di liquidità.
    let fee_movements =
        ledger::transactions(vault.store(), day(2026, 1, 1), as_of(), Some("Commissione"), None)
            .unwrap();
    assert!(!fee_movements.is_empty(), "la commissione è sparita dai movimenti");

    // Lotti: aperti e chiusi, con costo.
    let lots = investments::lots(vault.api(), as_of()).unwrap();
    assert!(lots.open_count >= 2, "lotti aperti: {}", lots.open_count);
    assert!(lots.closed_count >= 1, "nessun lotto chiuso");
    assert!(lots.open_cost.minor > 0, "costo dei lotti a zero");
    assert!(!lots.rows.is_empty(), "righe dei lotti vuote");

    // Allocazione: dimensioni con pesi.
    let allocation = investments::allocation(vault.api(), as_of()).unwrap();
    assert!(!allocation.empty, "allocazione vuota");
    assert!(allocation.total_value.minor > 0);
    assert!(
        allocation.dimensions.iter().any(|dimension| !dimension.slices.is_empty()),
        "nessuna dimensione popolata"
    );

    // Ribilanciamento: prima senza target, poi con i pesi scelti.
    let before = investments::rebalance(vault.api(), as_of(), 0).unwrap();
    assert!(before.targets_missing, "i target risultano già presenti");
    let after = investments::targets_set(
        vault.api_mut(),
        as_of(),
        100_000,
        vec![
            ("Azioni".to_string(), "0.7".to_string()),
            ("Obbligazioni".to_string(), "0.3".to_string()),
        ],
    )
    .unwrap();
    assert!(!after.targets_missing, "i target non sono stati salvati");
    assert_eq!(after.targets.len(), 2);
    assert_eq!(after.lines.len(), 2);
    assert!(after.lines.iter().all(|line| !line.target_weight.is_empty()));
    assert!(after.total_after.minor > after.total_value.minor);
    vault.save().unwrap();

    // Performance: valori e rendimento del periodo.
    let performance =
        investments::performance(vault.api(), day(2026, 1, 1), as_of()).unwrap();
    assert!(performance.end_value.minor > 0, "valore finale a zero");
    assert!(
        performance.twr.is_some() || performance.net_return.is_some(),
        "nessun rendimento calcolato"
    );
    assert!(!performance.periods.is_empty(), "nessun periodo mensile");

    // Plusvalenze realizzate: la vendita di maggio deve comparire.
    let realized = investments::realized(vault.api(), as_of()).unwrap();
    assert!(!realized.realizations.is_empty(), "nessuna plusvalenza realizzata");
    assert!(realized.realized_gains.minor > 0, "plusvalenze a zero");

    // Report fiscale annuale: patrimonio finanziario e imposte.
    let tax = investments::annual_tax(vault.api(), as_of()).unwrap();
    assert!(!tax.empty, "report fiscale vuoto");
    assert!(tax.financial_assets.minor > 0, "attività finanziarie a zero");
    assert!(tax.income.minor > 0, "redditi da capitale a zero");

    // «Se vendo oggi»: una riga per posizione e netto dopo le tasse.
    let sell = investments::sell_today(vault.api(), as_of()).unwrap();
    assert!(!sell.empty, "simulazione vuota");
    assert_eq!(sell.lines.len(), 2, "righe della simulazione: {}", sell.lines.len());
    assert!(sell.total_value.minor > 0);
    // Il netto dopo le tasse esiste solo con un file fiscale verificato: senza,
    // il motore deve dichiarare il motivo invece di tacere (ADR 0006).
    assert!(
        sell.net_after_tax.is_some() || !sell.missing.is_empty(),
        "netto dopo le tasse assente e nessun motivo dichiarato: {:?}",
        sell.missing
    );
    assert!(sell.lots >= 2);

    // Tutti i report hanno contenuto: nessun JSON con liste vuote.
    let reports = reports(&vault);
    for (name, json) in reports.all() {
        assert!(json.len() > 200, "report {name} troppo povero: {json}");
    }
}

/// Stampa in chiaro ciò che le schermate mostrano, così i numeri dei motori
/// si leggono senza fidarsi degli assert:
/// `cargo test -p cifra-mobile-core --test investments_chain -- --nocapture`.
#[test]
fn stampa_i_numeri_veri_dei_report() {
    let dir = TempDir::new().unwrap();
    let (_db, _keys, mut vault) = new_archive(&dir, "prova.cifra");
    let seeded = seed(&mut vault);
    // Serie di prezzi mensili: il TWR ha bisogno di valori in più date, non di
    // un solo prezzo finale. L'ultimo prezzo resta quello di giugno.
    for (month, equity, bond) in [
        (1_u32, "96", "99"),
        (2, "104", "100"),
        (3, "112", "98.5"),
        (4, "121", "100.5"),
        (5, "128", "99.5"),
    ] {
        investments::price_add(
            vault.api_mut(),
            &seeded.equity,
            day(2026, month, 28),
            equity,
        )
        .unwrap();
        let bond_id = vault
            .api()
            .store()
            .securities()
            .unwrap()
            .into_iter()
            .find(|security| security.name == "BTP 2030")
            .unwrap()
            .id
            .0
            .to_string();
        investments::price_add(vault.api_mut(), &bond_id, day(2026, month, 28), bond).unwrap();
    }
    investments::targets_set(
        vault.api_mut(),
        as_of(),
        100_000,
        vec![
            ("Azioni".to_string(), "0.7".to_string()),
            ("Obbligazioni".to_string(), "0.3".to_string()),
        ],
    )
    .unwrap();
    vault.save().unwrap();

    let euro = |minor: i64| format!("EUR {:.2}", minor as f64 / 100.0);
    let as_of = as_of();
    let api = vault.api();

    let positions = investments::overview(api, as_of, None, None).unwrap();
    println!(
        "POSIZIONI: {} strumenti, valore {}, costo {}, guadagno latente {}",
        positions.lines.len(),
        euro(positions.total_value.minor),
        euro(positions.total_cost.minor),
        euro(positions.unrealized_gain.minor)
    );
    for line in &positions.lines {
        println!(
            "  - {} ({}) quantità {} valore {} prezzo {}",
            line.name, line.kind, line.quantity, euro(line.market_value.minor), line.price
        );
    }

    let register = investments::operations(api, day(2026, 1, 1), as_of, None, None).unwrap();
    println!(
        "REGISTRO: {} righe, acquisti {}, vendite {}, proventi {}, commissioni {}",
        register.rows.len(),
        euro(register.purchase_total.minor),
        euro(register.sale_total.minor),
        euro(register.income_total.minor),
        euro(register.fees_total.minor)
    );

    let lots = investments::lots(api, as_of).unwrap();
    println!(
        "LOTTI: {} aperti, {} chiusi, costo aperto {}, valore aperto {}",
        lots.open_count, lots.closed_count, euro(lots.open_cost.minor), euro(lots.open_value.minor)
    );

    let allocation = investments::allocation(api, as_of).unwrap();
    println!(
        "ALLOCAZIONE: totale {}, {} dimensioni, {} posizioni effettive",
        euro(allocation.total_value.minor),
        allocation.dimensions.len(),
        allocation.concentration.effective_positions
    );
    for dimension in allocation.dimensions.iter().filter(|dim| !dim.slices.is_empty()) {
        let slices: Vec<String> = dimension
            .slices
            .iter()
            .map(|slice| format!("{} {} ({})", slice.label, euro(slice.value.minor), slice.weight))
            .collect();
        println!("  - {}: {}", dimension.label, slices.join(", "));
    }

    let rebalance = investments::rebalance(api, as_of, 0).unwrap();
    println!(
        "RIBILANCIAMENTO: valore {} verso {}, target salvati {}",
        euro(rebalance.total_value.minor),
        euro(rebalance.total_after.minor),
        rebalance.targets.len()
    );
    for line in &rebalance.lines {
        println!(
            "  - {} attuale {} target {} scostamento {}",
            line.label, line.current_weight, line.target_weight, line.drift.minor
        );
    }

    // Periodo che parte dal primo acquisto: prima il capitale è zero e TWR non
    // esiste, come dichiara il motore.
    let performance = investments::performance(api, day(2026, 1, 15), as_of).unwrap();
    println!(
        "PERFORMANCE: {} periodi, TWR {}, MWR {}, valore finale {}",
        performance.periods.len(),
        performance.twr.clone().unwrap_or_else(|| "—".into()),
        performance.mwr.clone().unwrap_or_else(|| "—".into()),
        euro(performance.end_value.minor)
    );

    let realized = investments::realized(api, as_of).unwrap();
    println!(
        "PLUSVALENZE: {} vendite, plus {}, minus {}, netto {}, imposta {}",
        realized.realizations.len(),
        euro(realized.realized_gains.minor),
        euro(realized.realized_losses.minor),
        euro(realized.net_realized.minor),
        realized
            .tax_debit
            .as_ref()
            .map(|money| euro(money.minor))
            .unwrap_or_else(|| "—".into())
    );

    let tax = investments::annual_tax(api, as_of).unwrap();
    println!(
        "REPORT FISCALE {}: attività finanziarie {}, proventi {}, totale imposte {}",
        tax.year,
        euro(tax.financial_assets.minor),
        euro(tax.income.minor),
        tax.total_tax
            .as_ref()
            .map(|money| euro(money.minor))
            .unwrap_or_else(|| "—".into())
    );

    let sell = investments::sell_today(api, as_of).unwrap();
    println!(
        "SE VENDO OGGI: {} posizioni, valore {}, costo {}, guadagno netto {}",
        sell.lines.len(),
        euro(sell.total_value.minor),
        euro(sell.total_cost.minor),
        euro(sell.net_latent.minor)
    );
}

#[test]
fn esportazione_e_importazione_conservano_i_numeri() {
    let dir = TempDir::new().unwrap();
    let (db, keys, mut vault) = new_archive(&dir, "sorgente.cifra");
    seed(&mut vault);
    investments::targets_set(
        vault.api_mut(),
        as_of(),
        50_000,
        vec![
            ("Azioni".to_string(), "0.6".to_string()),
            ("Obbligazioni".to_string(), "0.4".to_string()),
        ],
    )
    .unwrap();
    vault.save().unwrap();
    let before = reports(&vault);
    drop(vault);

    let bundle = transfer::export_bundle(&db, &keys, PASSWORD).unwrap();
    assert_eq!(transfer::inspect_bundle(&bundle).unwrap().size_bytes, bundle.len());

    let target_dir = TempDir::new().unwrap();
    let target_db = target_dir.path().join("copia.cifra");
    let target_keys = target_dir.path().join("copia.cifra.keys");
    transfer::import_bundle(&target_db, &target_keys, &bundle, PASSWORD).unwrap();

    let copy = MobileVault::open(&target_db, PASSWORD).unwrap();
    compare(&before, &copy);
}

#[test]
fn pairing_su_loopback_trasferisce_lo_stesso_archivio() {
    let dir = TempDir::new().unwrap();
    let (db, keys, mut vault) = new_archive(&dir, "mittente.cifra");
    seed(&mut vault);
    investments::targets_set(
        vault.api_mut(),
        as_of(),
        50_000,
        vec![
            ("Azioni".to_string(), "0.6".to_string()),
            ("Obbligazioni".to_string(), "0.4".to_string()),
        ],
    )
    .unwrap();
    vault.save().unwrap();
    let before = reports(&vault);
    drop(vault);

    let mut server =
        transfer::PairingServer::start(&db, &keys, PASSWORD, Some("127.0.0.1:0")).unwrap();
    let offer = server.offer().clone();
    assert_eq!(offer.code.len(), 6);
    assert_eq!(offer.host, "127.0.0.1");

    let target_dir = TempDir::new().unwrap();
    let target_db = target_dir.path().join("ricevuto.cifra");
    let target_keys = target_dir.path().join("ricevuto.cifra.keys");
    let bundle = transfer::download_bundle(&offer.host, offer.port, &offer.code).unwrap();
    transfer::import_bundle(&target_db, &target_keys, &bundle, PASSWORD).unwrap();

    let copy = MobileVault::open(&target_db, PASSWORD).unwrap();
    compare(&before, &copy);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !server.status().delivered && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(server.status().delivered, "il mittente non ha registrato la consegna");
    server.shutdown();
}

fn compare(before: &Reports, copy: &MobileVault) {
    let after = reports(copy);
    for ((name, expected), (_, actual)) in before.all().into_iter().zip(after.all()) {
        assert_eq!(expected, actual, "report {name} diverso dopo il viaggio");
    }
    // Le stesse cifre chiave, lette in chiaro per un messaggio d'errore utile.
    let original_positions = serde_json::from_str::<serde_json::Value>(&before.positions).unwrap();
    let copied_positions = serde_json::from_str::<serde_json::Value>(&after.positions).unwrap();
    assert_eq!(
        original_positions["total_value"], copied_positions["total_value"],
        "valore del portafoglio diverso"
    );
}
