//! shell_native — il guscio nativo, cioè il programma che si installa come
//! `MSMONEY.EXE`.
//!
//! Uso: shell_native ["titolo"] [larghezza] [altezza] [max]
//! Senza argomenti apre 1360x725 di area cliente — la misura delle catture
//! dell'originale — con il titolo dell'originale. Le catture di confronto
//! passano titolo e misura, così si sovrappongono senza ritagli.
//!
//! `MONEY2000_DB` apre un altro archivio: serve alle prove e alle catture su
//! una copia, così l'archivio di lavoro e i riferimenti non si toccano.

#![cfg(windows)]

use microsoft_money_rust::ui::app::headless_app_at;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let title = args
        .first()
        .cloned()
        .unwrap_or_else(|| "File personale - Microsoft Money".into());
    let width = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(1360);
    let height = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(725);
    let maximize = args.iter().any(|a| a == "max");
    let db = std::env::var_os("MONEY2000_DB")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(microsoft_money_rust::storage::default_db_path);
    let app = headless_app_at(&db);
    if let Err(err) = microsoft_money_rust::ui::shell::run(&title, width, height, maximize, app) {
        eprintln!("finestra non creata: {err}");
        std::process::exit(1);
    }
}
