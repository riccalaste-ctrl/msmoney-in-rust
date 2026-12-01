#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use microsoft_money_rust::ui;

fn pcode_address(value: &str) -> Option<u32> {
    let text = value.trim().trim_start_matches("0x");
    u32::from_str_radix(text, 16)
        .ok()
        .or_else(|| value.trim().parse::<u32>().ok())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Un panic in modalità finestra non ha una console: lascia una traccia
    // leggibile accanto ai dati, così un errore dell'interfaccia non sparisce.
    std::panic::set_hook(Box::new(|info| {
        let path = std::env::temp_dir().join("money_rust_panic.log");
        let text = format!(
            "{}\n{:?}\n",
            info,
            std::backtrace::Backtrace::force_capture()
        );
        let _ = std::fs::write(path, text);
    }));
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--canon") {
        // Formato canonico X: originale `.mny` → JSON.
        let (Some(src), Some(out)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Uso: Money2000Rust --canon <file.mny> <x.json>");
            std::process::exit(2);
        };
        let canon = microsoft_money_rust::canon::from_mny_file(src)?;
        std::fs::write(out, microsoft_money_rust::canon::to_json(&canon)?)?;
        let e = &canon.entities;
        println!(
            "X in {out}: {} conti, {} categorie, {} operazioni, {} frazioni, {} titoli, {} quotazioni, {} beneficiari, {} preventivi, {} tabelle grezze",
            e.accounts.len(),
            e.categories.len(),
            e.transactions.len(),
            e.splits.len(),
            e.securities.len(),
            e.prices.len(),
            e.payees.len(),
            e.budgets.len(),
            canon.raw_tables.len()
        );
        return Ok(());
    }

    if let Some(pos) = args.iter().position(|a| a == "--canon-db") {
        // Formato canonico X: replica SQLite → JSON.
        let (Some(src), Some(out)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Uso: Money2000Rust --canon-db <money.db> <x.json>");
            std::process::exit(2);
        };
        let canon = microsoft_money_rust::canon::from_db_file(src)?;
        std::fs::write(out, microsoft_money_rust::canon::to_json(&canon)?)?;
        let e = &canon.entities;
        println!(
            "X in {out}: {} conti, {} categorie, {} operazioni, {} frazioni, {} titoli, {} quotazioni, {} beneficiari, {} preventivi",
            e.accounts.len(),
            e.categories.len(),
            e.transactions.len(),
            e.splits.len(),
            e.securities.len(),
            e.prices.len(),
            e.payees.len(),
            e.budgets.len()
        );
        return Ok(());
    }

    if let Some(pos) = args.iter().position(|a| a == "--canon-diff") {
        // Confronto semantico: 0 verde, 1 differenza funzionale, 2 bloccato.
        let (Some(left), Some(right)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Uso: Money2000Rust --canon-diff <a.json> <b.json>");
            std::process::exit(2);
        };
        let a = microsoft_money_rust::canon::from_json(&std::fs::read_to_string(left)?)?;
        let b = microsoft_money_rust::canon::from_json(&std::fs::read_to_string(right)?)?;
        let report = microsoft_money_rust::canon::diff(&a, &b);
        println!("{}", serde_json::to_string_pretty(&report)?);
        std::process::exit(report.exit_code());
    }

    if args.iter().any(|a| a == "--self-check") {
        // Diagnostica senza finestra: verifica dati, motori e archivio locale.
        let app = ui::app::headless_app();
        let ok = app.accounts.len() == 11
            && app.snapshot.tx_count == 701
            && app.categories.len() == 106
            && app.securities.len() == 62;
        println!(
            "{{\"ok\":{},\"accounts\":{},\"transactions\":{},\"categories\":{},\"securities\":{},\"holdings\":{},\"db\":\"{}\"}}",
            ok,
            app.accounts.len(),
            app.snapshot.tx_count,
            app.categories.len(),
            app.securities.len(),
            app.holdings.len(),
            app.db_path.display()
        );
        std::process::exit(if ok { 0 } else { 2 });
    }
    if let Some(pos) = args.iter().position(|a| a == "--pcode-smoke") {
        // Verifica dal binario prodotto che il registry dinamico risolva
        // l'indirizzo. Un errore P-Code e' un esito tipizzato, non un abort.
        let address = args.get(pos + 1).and_then(|value| pcode_address(value)).unwrap_or(0x27119b26);
        match microsoft_money_rust::translated::api::pcode_run_typed(address, 1 << 20) {
            Ok(()) => println!(
                "{{\"pcode\":\"ok\",\"address\":\"{:08x}\",\"exit\":0}}",
                address
            ),
            Err(error) => println!(
                "{{\"pcode\":\"typed_error\",\"address\":\"{:08x}\",\"dettaglio\":\"{}\",\"exit\":0}}",
                address, error
            ),
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--pcode-coverage") {
        let catalog = args
            .get(pos + 1)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("audit/translation/PCODE_CATALOG.json"));
        match microsoft_money_rust::translated::api::pcode_coverage(&catalog) {
            Ok((expected, served, missing)) => {
                println!(
                    "{{\"pcode\":\"coverage\",\"expected\":{},\"served\":{},\"missing\":{},\"complete\":{}}}",
                    expected,
                    served,
                    missing.len(),
                    expected == served && missing.is_empty()
                );
                if expected != served || !missing.is_empty() {
                    std::process::exit(1);
                }
            }
            Err(error) => {
                eprintln!("{{\"pcode\":\"loader_error\",\"dettaglio\":\"{}\"}}", error);
                std::process::exit(2);
            }
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--pcode-smoke-many") {
        let Some(path) = args.get(pos + 1) else {
            eprintln!("Uso: Money2000Rust --pcode-smoke-many <indirizzi.json>");
            std::process::exit(2);
        };
        let text = std::fs::read_to_string(path)?;
        let value: serde_json::Value = serde_json::from_str(&text)?;
        let Some(items) = value.get("addresses").and_then(|value| value.as_array()) else {
            eprintln!("JSON senza array `addresses`");
            std::process::exit(2);
        };
        let mut failures = 0usize;
        for item in items {
            let batch = item.get("batch").and_then(|value| value.as_str()).unwrap_or("?");
            let Some(address) = item.get("address").and_then(|value| value.as_str()).and_then(pcode_address) else {
                println!("{{\"batch\":\"{}\",\"address\":\"?\",\"status\":\"bad_address\",\"exit\":2}}", batch);
                failures += 1;
                continue;
            };
            match microsoft_money_rust::translated::api::pcode_run_typed(address, 1 << 20) {
                Ok(()) => println!(
                    "{{\"batch\":\"{}\",\"address\":\"{:08x}\",\"status\":\"ok\",\"exit\":0}}",
                    batch, address
                ),
                Err(error) => {
                    let missing = matches!(
                        error,
                        microsoft_money_rust::translated::pcode_dynamic::PcodeRunError::AddressNotFound(_)
                            | microsoft_money_rust::translated::pcode_dynamic::PcodeRunError::Loader(_)
                    );
                    if missing {
                        failures += 1;
                    }
                    println!(
                        "{{\"batch\":\"{}\",\"address\":\"{:08x}\",\"status\":\"typed_error\",\"dettaglio\":\"{}\",\"exit\":0}}",
                        batch, address, error
                    );
                }
            }
        }
        if failures > 0 {
            std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--reset-seed") {
        // Rigenera un archivio dimostrativo dal seed incorporato, senza aprire
        // finestre. Il percorso è esplicito per non toccare per errore un
        // archivio personale; senza percorso usa quello aperto per ultimo.
        let path = args
            .get(pos + 1)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(microsoft_money_rust::storage::default_db_path);
        let mut db = microsoft_money_rust::storage::Db::open(&path)?;
        db.reset_to_seed()?;
        let accounts = db.accounts()?.len();
        let categories = db.categories()?.len();
        let transactions = db
            .transactions(&microsoft_money_rust::model::TxFilter::default())?
            .len();
        let vat: i64 = db.conn.query_row(
            "SELECT COUNT(*) FROM transactions WHERE vat IS NOT NULL",
            [],
            |r| r.get(0),
        )?;
        println!("Archivio demo rigenerato: {}", path.display());
        println!(
            "conti={accounts} categorie={categories} operazioni={transactions} iva={vat}"
        );
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--quote") {
        // Stesso percorso della finestra «Aggiorna quotazioni»: scarica il
        // simbolo da Yahoo Finance e lo converte nella valuta dell'archivio.
        let Some(symbol) = args.get(pos + 1) else {
            eprintln!("Uso: Money2000Rust --quote <simbolo>");
            std::process::exit(2);
        };
        // La valuta base è quella dell'archivio aperto, non quella del seed
        // temporaneo: su un file in euro la quotazione non va convertita in lire.
        let app = ui::app::headless_app_at(&microsoft_money_rust::storage::default_db_path());
        let base = app.settings_currency.clone();
        match microsoft_money_rust::engine::quotes::fetch_resolved(
            &microsoft_money_rust::engine::quotes::agent(),
            symbol,
        ) {
            Ok(quote) => {
                let from = if quote.currency.is_empty() {
                    base.clone()
                } else {
                    quote.currency.clone()
                };
                let mut fx = microsoft_money_rust::engine::quotes::Fx::new();
                match fx.to_base(quote.price, &from, &base) {
                    Ok(price) => println!(
                        "{{\"ok\":true,\"symbol\":\"{}\",\"name\":\"{}\",\"currency\":\"{}\",\"quote\":{},\"base\":\"{}\",\"price_milli\":{}}}",
                        quote.symbol,
                        quote.name.replace('"', "'"),
                        from,
                        quote.price,
                        base,
                        price.milli()
                    ),
                    Err(err) => {
                        eprintln!("{{\"ok\":false,\"error\":\"{}\"}}", err);
                        std::process::exit(3);
                    }
                }
            }
            Err(err) => {
                eprintln!("{{\"ok\":false,\"error\":\"{}\"}}", err);
                std::process::exit(3);
            }
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--export-invoices") {
        // Esporta tutte le fatture in PDF in una cartella, senza interfaccia.
        let dir = args.get(pos + 1).cloned().unwrap_or_else(|| ".".into());
        std::fs::create_dir_all(&dir)?;
        let mut app = ui::app::headless_app_at(&microsoft_money_rust::storage::default_db_path());
        let ids: Vec<i64> = app.invoices.iter().map(|i| i.id).collect();
        for id in &ids {
            let (name, bytes) = app.invoice_pdf(*id)?;
            std::fs::write(std::path::Path::new(&dir).join(&name), bytes)?;
            println!("{}", name);
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--print-register") {
        // Anteprima/stampa del registro senza aprire finestre: serve ai test
        // automatici e a chi vuole il PDF da riga di comando.
        let out = args
            .get(pos + 1)
            .cloned()
            .unwrap_or_else(|| "registro.pdf".into());
        let mut app = ui::app::headless_app();
        if let Some(name) = args.get(pos + 2) {
            // Secondo argomento facoltativo: parte del nome del conto.
            if let Some(account) = app
                .accounts
                .iter()
                .find(|a| a.name.to_lowercase().contains(&name.to_lowercase()))
            {
                app.selected_account = Some(account.id);
            }
        }
        app.page = ui::app::Page::Register;
        app.reload();
        let bytes = app.register_pdf_bytes();
        std::fs::write(&out, &bytes)?;
        println!("{out} — {} byte", bytes.len());
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--mny-crypt") {
        // Cifra, decifra o cambia la password di una COPIA del file: il file
        // originale non viene mai riscritto. Modalità: set | clear | change.
        let mode = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("");
        let Some(source) = args.get(pos + 2) else {
            eprintln!("Uso: Money2000Rust --mny-crypt <set|clear|change> <origine> <destinazione> <password> [nuova]");
            std::process::exit(2);
        };
        let Some(target) = args.get(pos + 3) else {
            eprintln!("Uso: Money2000Rust --mny-crypt <set|clear|change> <origine> <destinazione> <password> [nuova]");
            std::process::exit(2);
        };
        let password = args.get(pos + 4).cloned().unwrap_or_default();
        let data = std::fs::read(source)?;
        let crypt_err = |e: microsoft_money_rust::mny_crypt::CryptError| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
        };
        let result = match mode {
            "set" => {
                if microsoft_money_rust::mny_crypt::needs_password(&data) {
                    eprintln!("il file è già protetto: usare 'change'");
                    std::process::exit(2);
                }
                // Sale nuovo, non quello del file: la cifratura deve essere
                // indipendente dall'archivio di partenza.
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(0) ^ ((std::process::id() as u64) << 32);
                microsoft_money_rust::mny_crypt::protect(&data, &password, nanos.to_le_bytes())
            }
            "clear" => microsoft_money_rust::mny_crypt::change_password(&data, &password, "")
                .map_err(crypt_err)?,
            "change" => microsoft_money_rust::mny_crypt::change_password(
                &data,
                &password,
                args.get(pos + 5).map(|s| s.as_str()).unwrap_or(""),
            )
            .map_err(crypt_err)?,
            other => {
                eprintln!("modalità '{other}' non riconosciuta: set, clear o change");
                std::process::exit(2);
            }
        };
        std::fs::write(target, result)?;
        println!("{target} scritto");
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--mny-tables") {
        // Elenco delle tabelle del file `.mny` con righe e colonne: serve a
        // misurare che cosa il lettore vede davvero prima di importarlo.
        let Some(path) = args.get(pos + 1) else {
            eprintln!("Uso: Money2000Rust --mny-tables <file.mny>");
            std::process::exit(2);
        };
        let mny = microsoft_money_rust::mny::MnyDatabase::open_with_password(
            path,
            args.get(pos + 2).map(|s| s.as_str()),
        )?;
        let mut tables = mny.list_tables();
        tables.sort();
        for name in tables {
            if let Some(t) = mny.table(&name) {
                println!(
                    "{} righe={} colonne={} pagina={}",
                    t.name,
                    t.num_rows,
                    t.cols.len(),
                    t.tdef_page
                );
            }
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--mny-dump") {
        // Righe grezze di una tabella `.mny`: colonne, tipo Jet e valore.
        // Serve a capire da quale campo arriva un dato prima di mapparlo.
        let (Some(path), Some(table)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Uso: Money2000Rust --mny-dump <file.mny> <tabella> [righe]");
            std::process::exit(2);
        };
        let limit = args.get(pos + 3).and_then(|v| v.parse::<usize>().ok()).unwrap_or(3);
        let mny = microsoft_money_rust::mny::MnyDatabase::open_with_password(
            path,
            args.get(pos + 4).map(|s| s.as_str()),
        )?;
        let rows = mny.read_table(table)?;
        if let Some(t) = mny.table(table) {
            let cols: Vec<String> = t
                .cols
                .iter()
                .map(|c| format!("{}(t{})", c.name, c.col_type))
                .collect();
            println!("{}", cols.join(" | "));
        }
        for (index, row) in rows.iter().take(limit).enumerate() {
            println!("--- riga {} ---", index);
            let mut keys: Vec<&String> = row.keys().collect();
            keys.sort();
            for key in keys {
                println!("  {} = {:?}", key, row[key]);
            }
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--import-mny") {
        // Importazione da riga di comando (utile per file multipli e test).
        let Some(path) = args.get(pos + 1) else {
            eprintln!("Uso: Money2000Rust --import-mny <file.mny>");
            std::process::exit(2);
        };
        let mut db = microsoft_money_rust::storage::Db::open(&microsoft_money_rust::storage::default_db_path())?;
        let report = microsoft_money_rust::mny::import_mny_with_password(
            &mut db,
            path,
            args.get(pos + 2).map(|s| s.as_str()),
        )?;
        println!(
            "valuta={} conti={} categorie={} operazioni={} titoli={} posizioni={} movimenti_investimento={} budget={} scadenze={}",
            report.base_currency,
            report.accounts,
            report.categories,
            report.transactions,
            report.securities,
            report.holdings,
            report.investments,
            report.budgets,
            report.scheduled
        );
        println!("file={}", report.source);
        return Ok(());
    }
    if args.iter().any(|a| a == "--shell") {
        // Guscio nativo: la finestra disegnata come l'originale, pagina per
        // pagina. Con --windowed resta una finestra normale invece che
        // ingrandita, utile per il confronto al pixel.
        #[cfg(windows)]
        {
            let app = ui::app::headless_app_at(&microsoft_money_rust::storage::default_db_path());
            let maximize = !args.iter().any(|a| a == "--windowed");
            // 1360x725 è l'area cliente delle catture dell'originale.
            ui::shell::run("Cifra — Archivio personale", 1360, 725, maximize, app)?;
            return Ok(());
        }
        #[cfg(not(windows))]
        {
            eprintln!("il guscio nativo esiste solo su Windows");
            std::process::exit(2);
        }
    }
    Ok(ui::run()?)
}
