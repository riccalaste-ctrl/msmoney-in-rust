//! shell_native — il guscio nativo, cioè il programma che si installa come
//! `MSMONEY.EXE`.
//!
//! Uso: shell_native ["titolo"] [larghezza] [altezza] [max]
//! Senza argomenti apre 1360x725 di area cliente — la misura delle catture
//! dell'originale — con il titolo dell'originale. Le catture di confronto
//! passano titolo e misura, così si sovrappongono senza ritagli.
//!
//! Un percorso `.mny`/`.mbf` (o `--open <file>`) apre quell'archivio: viene
//! importato in `<nome>.db` nella cartella dati, come fa Strumenti > Apri
//! .mny, e la finestra parte su quei dati. Il file originale non si tocca.
//!
//! `MONEY2000_DB` apre un altro archivio: serve alle prove e alle catture su
//! una copia, così l'archivio di lavoro e i riferimenti non si toccano.

use std::path::{Path, PathBuf};

use microsoft_money_rust::ui::app::headless_app_at;

pub fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let archive = money_file(&args);
    let rest = rest_args(&args);

    let mut db = std::env::var_os("MONEY2000_DB")
        .map(PathBuf::from)
        .unwrap_or_else(microsoft_money_rust::storage::default_db_path);
    let mut opened_name = None;
    if let Some(source) = &archive {
        match open_archive(source) {
            Ok((path, name)) => {
                db = path;
                opened_name = Some(name);
            }
            Err(err) => {
                error_box(&format!("Impossibile aprire {}.\n\n{err}", source.display()));
                std::process::exit(1);
            }
        }
    }

    let title = rest.first().cloned().unwrap_or_else(|| match &opened_name {
        Some(name) => format!("{name} - Microsoft Money"),
        None => "File personale - Microsoft Money".into(),
    });
    let width = rest.get(1).and_then(|v| v.parse().ok()).unwrap_or(1360);
    let height = rest.get(2).and_then(|v| v.parse().ok()).unwrap_or(725);
    let maximize = rest.iter().any(|a| a == "max");
    let app = headless_app_at(&db);
    // `--audit-clicks` percorre le pagine su un DC in memoria e stampa i
    // controlli che non fanno nulla; non apre finestre e non tocca l'archivio.
    if args.iter().any(|a| a == "--audit-clicks") {
        std::process::exit(microsoft_money_rust::ui::shell::run_audit(app));
    }
    if let Err(err) = microsoft_money_rust::ui::shell::run(&title, width, height, maximize, app) {
        eprintln!("finestra non creata: {err}");
        std::process::exit(1);
    }
}

/// Il file da aprire, se c'è: `--open <file>` oppure il primo argomento con
/// estensione `.mny`/`.mbf`.
fn money_file(args: &[String]) -> Option<PathBuf> {
    let mut index = 0;
    while index < args.len() {
        if args[index].eq_ignore_ascii_case("--open") {
            return args.get(index + 1).map(PathBuf::from);
        }
        if is_money_file(&args[index]) {
            return Some(PathBuf::from(&args[index]));
        }
        index += 1;
    }
    None
}

/// Gli argomenti che restano per titolo e misura, senza il file aperto.
fn rest_args(args: &[String]) -> Vec<String> {
    let mut rest = Vec::new();
    let mut index = 0;
    let mut taken = false;
    while index < args.len() {
        if args[index].eq_ignore_ascii_case("--open") {
            index += 2;
            taken = true;
            continue;
        }
        if !taken && is_money_file(&args[index]) {
            index += 1;
            taken = true;
            continue;
        }
        rest.push(args[index].clone());
        index += 1;
    }
    rest
}

fn is_money_file(arg: &str) -> bool {
    Path::new(arg)
        .extension()
        .map(|ext| ext.eq_ignore_ascii_case("mny") || ext.eq_ignore_ascii_case("mbf"))
        .unwrap_or(false)
}

/// Importa l'archivio in `<nome>.db` (una volta sola) e lo rende corrente.
/// Se esiste già, lo apre: un secondo doppio clic non duplica nulla.
fn open_archive(source: &Path) -> Result<(PathBuf, String), String> {
    if !source.is_file() {
        return Err("Il file non esiste.".to_string());
    }
    let stem: String = source
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
        .collect();
    let stem = stem.trim();
    if stem.is_empty() {
        return Err("Il nome del file non può essere usato come archivio.".to_string());
    }
    let target = microsoft_money_rust::storage::data_dir().join(format!("{stem}.db"));
    if !target.is_file() {
        if microsoft_money_rust::mny::requires_password(source) {
            return Err("L'archivio è protetto da password.\n\n\
                        Apri Microsoft Money e usa Strumenti > Apri .mny per inserire la password."
                .to_string());
        }
        let mut db = microsoft_money_rust::storage::Db::open_blank(&target)
            .map_err(|e| format!("Archivio di destinazione non creato: {e}"))?;
        if let Err(err) = microsoft_money_rust::mny::import_mny(&mut db, source) {
            drop(db);
            let _ = std::fs::remove_file(&target);
            return Err(format!("Importazione non riuscita: {err}"));
        }
    }
    microsoft_money_rust::storage::set_current_db(&target);
    let name = source
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    Ok((target, name))
}

fn error_box(text: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, flags: u32) -> i32;
    }
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let body = wide(text);
    let title = wide("Microsoft Money 2000");
    unsafe {
        MessageBoxW(0, body.as_ptr(), title.as_ptr(), 0x10);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riconosce_gli_archivi_dell_originale() {
        assert!(is_money_file("C:\\documenti\\vecchio.mny"));
        assert!(is_money_file("C:\\documenti\\vecchio.MBF"));
        assert!(!is_money_file("C:\\documenti\\nota.txt"));
        assert!(!is_money_file("MSMONEY.EXE"));
    }

    #[test]
    fn toglie_il_file_dagli_argomenti_della_finestra() {
        let args = vec!["C:\\documenti\\vecchio.mny".to_string(), "Titolo".to_string()];
        assert_eq!(money_file(&args), Some(PathBuf::from("C:\\documenti\\vecchio.mny")));
        assert_eq!(rest_args(&args), vec!["Titolo".to_string()]);

        let args = vec!["--open".to_string(), "C:\\a.mny".to_string(), "max".to_string()];
        assert_eq!(money_file(&args), Some(PathBuf::from("C:\\a.mny")));
        assert_eq!(rest_args(&args), vec!["max".to_string()]);
    }
}
