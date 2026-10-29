//! setup — installa, reinstalla e disinstalla Microsoft Money 2000 Rust.
//!
//! Il pacchetto è la cartella che contiene questo eseguibile e il programma:
//!
//!     dist\Setup.exe          questo programma
//!     dist\MSMONEY.EXE        il programma (il guscio nativo)
//!     dist\esempio.mny        archivio di esempio
//!     dist\Moneyfs.chm       guida in linea dell'originale
//!
//! L'installazione, per utente e senza amministratore, è
//! `%LOCALAPPDATA%\Programs\Money2000` con il programma in `System\` e
//! `Disinstalla.exe` nella radice, come l'originale in `C:\Money2000`.
//!
//! Uso:
//!     Setup.exe                    installa e mostra l'esito
//!     Setup.exe --silent           installa senza fermarsi (exit code)
//!     Setup.exe --dir <cartella>   installa in un'altra cartella
//!     Setup.exe --uninstall        disinstalla (registro, menu Start, file)
//!     Setup.exe --uninstall --silent
//!
//! `--silent` accetta anche la forma `/S` come i programmi di installazione
//! dell'epoca. La disinstallazione avviata da `Disinstalla.exe` installato
//! toglie tutto tranne se stessa, poi affida a `cmd` la cancellazione del
//! proprio file: un processo non può cancellare l'eseguibile che sta eseguendo.

#![cfg(windows)]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use microsoft_money_rust::install;

const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MSMONEYV80";
/// Chiave nostra: `HKCU\Software\Microsoft\Money\8.0` è dell'originale
/// installato su questa macchina (impostazioni, MRU, stato finestra) e non va
/// né scritta né cancellata: la replica tiene le sue voci sotto un nome suo.
const APP_KEY: &str = r"Software\Money2000Rust";
const WINDOW_TITLE: &str = "Microsoft Money 2000";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const USAGE: &str = "\
Uso:
  Setup.exe [--silent] [--dir <cartella>]   installa
  Setup.exe --uninstall [--silent]          disinstalla
  Setup.exe --help                          questo testo

Senza --silent l'installazione stampa ogni file scritto e la voce di
registro; con --silent (/S) tace e usa solo il codice di uscita:
0 riuscito, 1 errore, 2 uso scorretto.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Install,
    Uninstall,
    Help,
}

struct Options {
    mode: Mode,
    silent: bool,
    dir: Option<PathBuf>,
    /// La modalità è stata chiesta sulla riga di comando; senza, la decide il
    /// nome del programma (`Disinstalla.exe` disinstalla).
    mode_set: bool,
    /// Aperto con un doppio clic (nessun argomento): solo allora l'esito va
    /// anche in una finestra, perché la console si chiude subito.
    interactive: bool,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Options {
            mode: Mode::Install,
            silent: false,
            dir: None,
            mode_set: false,
            interactive: args.is_empty(),
        };
        let mut index = 0;
        while index < args.len() {
            let arg = &args[index];
            let lower = arg.to_ascii_lowercase();
            match lower.as_str() {
                "/s" | "/silent" | "--silent" | "-silent" | "/quiet" | "--quiet" => {
                    options.silent = true
                }
                "/uninstall" | "--uninstall" | "/remove" | "--remove" => {
                    options.mode = Mode::Uninstall;
                    options.mode_set = true;
                }
                "/?" | "/h" | "/help" | "--help" | "-h" | "-help" => {
                    options.mode = Mode::Help;
                    options.mode_set = true;
                }
                "/dir" | "-dir" | "--dir" => {
                    index += 1;
                    let Some(value) = args.get(index) else {
                        return Err(format!("manca la cartella dopo {arg}"));
                    };
                    options.dir = Some(PathBuf::from(value));
                }
                _ => {
                    if let Some(value) = dir_argument(arg) {
                        if value.is_empty() {
                            return Err(format!("manca la cartella dopo {arg}"));
                        }
                        options.dir = Some(PathBuf::from(value));
                    } else {
                        return Err(format!("argomento non riconosciuto: {arg}"));
                    }
                }
            }
            index += 1;
        }
        Ok(options)
    }
}

/// `/D=C:\Money2000`, `--dir=...`, `/dir=...` (la forma separata è nel ciclo).
fn dir_argument(arg: &str) -> Option<OsString> {
    for prefix in ["/d=", "/dir=", "--dir=", "-dir="] {
        if arg.len() > prefix.len() && arg[..prefix.len()].eq_ignore_ascii_case(prefix) {
            return Some(OsString::from(&arg[prefix.len()..]));
        }
    }
    None
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut options = match Options::parse(&args) {
        Ok(options) => options,
        Err(err) => {
            eprintln!("{err}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    // Il Disinstalla.exe installato si comporta da disinstallatore anche senza
    // argomenti: è così che lo chiamano Impostazioni > App e il menu Start.
    if !options.mode_set {
        let name = std::env::current_exe()
            .ok()
            .and_then(|path| path.file_name().map(|name| name.to_owned()))
            .map(|name| name.to_string_lossy().into_owned());
        options.mode = mode_for_program(name.as_deref());
    }
    match options.mode {
        Mode::Help => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Mode::Install => finish(run_install(&options), &options),
        Mode::Uninstall => finish(run_uninstall(&options), &options),
    }
}

/// Un `--dir` relativo finirebbe così nel registro e la disinstallazione
/// partirebbe dalla cartella sbagliata.
fn absolute(path: PathBuf) -> PathBuf {
    std::path::absolute(&path).unwrap_or(path)
}

/// Senza una modalità esplicita decide il nome del programma: `Disinstalla.exe`
/// disinstalla, `Setup.exe` installa.
fn mode_for_program(name: Option<&str>) -> Mode {
    match name {
        Some(name) if name.eq_ignore_ascii_case(install::UNINSTALL_EXE) => Mode::Uninstall,
        _ => Mode::Install,
    }
}

/// L'esito va anche in una finestra quando il programma è stato aperto con un
/// doppio clic: la console si chiude subito e il messaggio non si leggerebbe.
fn finish(result: Result<(), String>, options: &Options) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("errore: {err}");
            if options.interactive {
                message_box(&format!("Operazione non riuscita.\n\n{err}"), 0x10);
            }
            ExitCode::from(1)
        }
    }
}

fn message_box(text: &str, flags: u32) -> i32 {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, flags: u32) -> i32;
    }
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let body = wide(text);
    let title = wide(WINDOW_TITLE);
    unsafe { MessageBoxW(0, body.as_ptr(), title.as_ptr(), flags) }
}

/// Domanda sì/no prima di disinstallare quando il programma è stato aperto
/// con un doppio clic (nessun argomento).
fn confirm_uninstall() -> bool {
    const MB_YESNO: u32 = 0x4;
    const MB_ICONQUESTION: u32 = 0x20;
    const IDYES: i32 = 6;
    message_box(
        "Disinstallare Microsoft Money 2000?\n\nL'archivio personale non viene cancellato.",
        MB_YESNO | MB_ICONQUESTION,
    ) == IDYES
}

fn run_install(options: &Options) -> Result<(), String> {
    let setup = std::env::current_exe().map_err(|e| format!("percorso di Setup.exe: {e}"))?;
    let package = setup
        .parent()
        .ok_or_else(|| "Setup.exe non ha una cartella".to_string())?
        .to_path_buf();
    let target = absolute(
        options
            .dir
            .clone()
            .unwrap_or_else(install::default_install_dir),
    );
    let reinstall = registry_exists();

    let installed = install::install_into(&package, &setup, &target)
        .map_err(|e| format!("{e:#}"))?;

    if !options.silent {
        println!("Microsoft Money 2000 — installazione");
        println!("cartella: {}", target.display());
        if reinstall {
            println!("nota: c'era già un'installazione, i file sono stati sostituiti");
        }
        for file in &installed.files {
            println!("file scritto: {}", file.display());
        }
    }

    write_registry(&target, installed.bytes)?;
    if !options.silent {
        println!("registro scritto: HKCU\\{UNINSTALL_KEY}");
        println!("registro scritto: HKCU\\{APP_KEY}");
    }

    match create_shortcuts(&target) {
        Ok(links) => {
            if !options.silent {
                for link in &links {
                    println!("collegamento: {}", link.display());
                }
            }
        }
        Err(err) => eprintln!("avviso: collegamenti nel menu Start non creati: {err}"),
    }

    if !options.silent {
        println!("programma: {}", install::installed_exe(&target).display());
        println!(
            "guida in linea: {}",
            install::system_dir(&target).join(install::HELP).display()
        );
        println!(
            "archivio personale: {} (creato al primo avvio)",
            microsoft_money_rust::storage::default_db_path().display()
        );
        println!("disinstallazione: {}", install::installed_uninstaller(&target).display());
        if options.interactive {
            message_box(
                &format!(
                    "Microsoft Money 2000 è installato in\n{}\n\nIl collegamento è nel menu Start.",
                    target.display()
                ),
                0x40,
            );
        }
    }
    Ok(())
}

fn run_uninstall(options: &Options) -> Result<(), String> {
    let target = absolute(
        options
            .dir
            .clone()
            .unwrap_or_else(resolve_installed_dir),
    );
    let setup = std::env::current_exe().map_err(|e| format!("percorso del disinstallatore: {e}"))?;

    // Una cartella indicata a mano ma senza i file del programma non deve
    // portare alla cancellazione di registro e collegamenti: sarebbe una
    // disinstallazione a metà su un percorso sbagliato.
    if options.dir.is_some() && !install::is_install_dir(&target) {
        return Err(format!(
            "{} non contiene un'installazione di Microsoft Money 2000",
            target.display()
        ));
    }

    if !install::is_install_dir(&target) && !registry_exists() {
        return Err(format!(
            "Microsoft Money 2000 non risulta installato in {}",
            target.display()
        ));
    }

    if options.interactive && !confirm_uninstall() {
        println!("disinstallazione annullata");
        return Ok(());
    }

    if !options.silent {
        println!("Microsoft Money 2000 — disinstallazione");
        println!("cartella: {}", target.display());
    }

    // Prima i file: se il programma è aperto è qui che si scopre, e la
    // disinstallazione si ferma lasciando registro e collegamenti al loro
    // posto (invece di toglierli e lasciare un'installazione rotta).
    let mut inside = false;
    if install::is_install_dir(&target) {
        inside = setup
            .parent()
            .and_then(|parent| fs::canonicalize(parent).ok())
            .zip(fs::canonicalize(&target).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        let keep = if inside { Some(setup.as_path()) } else { None };
        let removed = install::remove_from(&target, keep).map_err(|e| {
            format!("{e:#}\n\nChiudere Microsoft Money 2000 prima di disinstallare.")
        })?;
        if !options.silent {
            for path in &removed {
                println!("rimosso: {}", path.display());
            }
        }
        if !inside && !options.silent {
            println!("rimosso: {}", target.display());
        }
    } else if !options.silent {
        // Il registro c'era ma i file no: niente da cancellare, non è un errore.
        println!("nessun file da rimuovere: la cartella non c'è");
    }

    match remove_shortcuts() {
        Ok(links) => {
            if !options.silent {
                for link in &links {
                    println!("collegamento rimosso: {}", link.display());
                }
            }
        }
        Err(err) => eprintln!("avviso: collegamenti nel menu Start non rimossi: {err}"),
    }

    if registry_exists() {
        delete_key(UNINSTALL_KEY)?;
        if !options.silent {
            println!("registro rimosso: HKCU\\{UNINSTALL_KEY}");
        }
    }
    if app_key_exists() {
        delete_key(APP_KEY)?;
        if !options.silent {
            println!("registro rimosso: HKCU\\{APP_KEY}");
        }
    }

    if inside {
        schedule_self_removal(&setup, &target)?;
    }
    if !options.silent {
        println!(
            "archivio personale conservato: {}",
            microsoft_money_rust::storage::default_db_path().display()
        );
    }
    Ok(())
}

/// Dove è installata la replica: la cartella del disinstallatore se stiamo
/// girando da lì, altrimenti quella scritta nel registro, altrimenti quella
/// predefinita.
fn resolve_installed_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if install::is_install_dir(parent) {
                return parent.to_path_buf();
            }
        }
    }
    registry_install_location().unwrap_or_else(install::default_install_dir)
}

fn registry_command(args: &[&OsStr]) -> Result<std::process::Output, String> {
    Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("reg.exe: {e}"))
}

fn registry_exists() -> bool {
    registry_command(&[OsStr::new("query"), OsStr::new(&format!("HKCU\\{UNINSTALL_KEY}"))])
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn app_key_exists() -> bool {
    registry_command(&[OsStr::new("query"), OsStr::new(&format!("HKCU\\{APP_KEY}"))])
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn registry_install_location() -> Option<PathBuf> {
    let out = registry_command(&[
        OsStr::new("query"),
        OsStr::new(&format!("HKCU\\{UNINSTALL_KEY}")),
        OsStr::new("/v"),
        OsStr::new("InstallLocation"),
    ])
    .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find(|line| line.contains("InstallLocation"))?;
    let (_, value) = line.split_once("REG_SZ")?;
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(PathBuf::from(value))
    }
}

fn reg_add(key: &str, name: &str, kind: &str, value: &str) -> Result<(), String> {
    let out = registry_command(&[
        OsStr::new("add"),
        OsStr::new(&format!("HKCU\\{key}")),
        OsStr::new("/v"),
        OsStr::new(name),
        OsStr::new("/t"),
        OsStr::new(kind),
        OsStr::new("/d"),
        OsStr::new(value),
        OsStr::new("/f"),
    ])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "reg add {key}\\{name}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Le voci che Windows mostra in Impostazioni > App, più il percorso che
/// l'originale tiene in `HKLM\...\Microsoft\Money\8.0` (qui per utente).
fn write_registry(target: &Path, bytes: u64) -> Result<(), String> {
    let exe = install::installed_exe(target);
    let uninstaller = install::installed_uninstaller(target);
    let size_kb = bytes.saturating_add(1023) / 1024;
    let date = chrono::Local::now().format("%Y%m%d").to_string();

    let entries: [(&str, String); 11] = [
        ("DisplayName", "Microsoft Money 2000".to_string()),
        ("DisplayVersion", "8.0".to_string()),
        ("Publisher", "Microsoft".to_string()),
        ("InstallLocation", target.display().to_string()),
        ("DisplayIcon", format!("{},0", exe.display())),
        ("UninstallString", format!("\"{}\"", uninstaller.display())),
        (
            "QuietUninstallString",
            format!("\"{}\" /S", uninstaller.display()),
        ),
        ("InstallDate", date),
        ("EstimatedSize", size_kb.to_string()),
        ("NoModify", "1".to_string()),
        ("NoRepair", "1".to_string()),
    ];
    for (name, value) in &entries {
        let kind = if matches!(*name, "EstimatedSize" | "NoModify" | "NoRepair") {
            "REG_DWORD"
        } else {
            "REG_SZ"
        };
        reg_add(UNINSTALL_KEY, name, kind, value)?;
    }

    reg_add(
        APP_KEY,
        "ExePath",
        "REG_SZ",
        &exe.display().to_string(),
    )?;
    reg_add(
        APP_KEY,
        "MoneySystem",
        "REG_SZ",
        &install::system_dir(target).display().to_string(),
    )?;
    reg_add(APP_KEY, "HtmlCalcs", "REG_SZ", &target.display().to_string())?;
    reg_add(APP_KEY, "InstallLocation", "REG_SZ", &target.display().to_string())?;
    reg_add(APP_KEY, "Version", "REG_SZ", "8.0")?;
    Ok(())
}

fn delete_key(key: &str) -> Result<(), String> {
    let out = registry_command(&[
        OsStr::new("delete"),
        OsStr::new(&format!("HKCU\\{key}")),
        OsStr::new("/f"),
    ])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "reg delete {key}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn start_menu_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|base| {
        PathBuf::from(base)
            .join(r"Microsoft\Windows\Start Menu\Programs")
            .join(WINDOW_TITLE)
    })
}

fn create_shortcuts(target: &Path) -> Result<Vec<PathBuf>, String> {
    let Some(dir) = start_menu_dir() else {
        return Err("APPDATA non impostata".to_string());
    };
    fs::create_dir_all(&dir).map_err(|e| format!("creo {}: {e}", dir.display()))?;
    let app = install::installed_exe(target);
    let uninstaller = install::installed_uninstaller(target);

    let mut links = Vec::new();
    let app_link = dir.join(format!("{WINDOW_TITLE}.lnk"));
    make_shortcut(&app_link, &app, target, WINDOW_TITLE)?;
    links.push(app_link);

    let uninstall_link = dir.join("Disinstalla Microsoft Money 2000.lnk");
    make_shortcut(
        &uninstall_link,
        &uninstaller,
        target,
        "Disinstalla Microsoft Money 2000",
    )?;
    links.push(uninstall_link);
    Ok(links)
}

fn make_shortcut(link: &Path, target: &Path, workdir: &Path, description: &str) -> Result<(), String> {
    let quote = |path: &Path| path.display().to_string().replace('\'', "''");
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';$s.WorkingDirectory='{}';$s.IconLocation='{},0';\
         $s.Description='{}';$s.Save()",
        quote(link),
        quote(target),
        quote(workdir),
        quote(target),
        description.replace('\'', "''"),
    );
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("powershell: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn remove_shortcuts() -> Result<Vec<PathBuf>, String> {
    let Some(dir) = start_menu_dir() else {
        return Ok(Vec::new());
    };
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut removed = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|e| format!("leggo {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| format!("leggo {}: {e}", dir.display()))?.path();
        removed.push(path);
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("rimuovo {}: {e}", dir.display()))?;
    Ok(removed)
}

/// Cancella il disinstallatore in esecuzione e la sua cartella un istante dopo
/// che questo processo è uscito: un processo Windows non può cancellare
/// l'eseguibile che sta eseguendo. PowerShell, non `cmd`: gli apici doppi
/// annidati in una riga di `cmd /C` non sopravvivono al passaggio degli
/// argomenti e `del` riceve un percorso rotto.
fn self_removal_script(pid: u32, exe: &Path, dir: &Path) -> String {
    let quote = |path: &Path| path.display().to_string().replace('\'', "''");
    // Aspetta l'uscita di questo stesso processo invece di un ritardo fisso:
    // con due secondi fissi il file poteva ancora essere in uso e restare.
    format!(
        "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
         Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue; \
         Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue",
        quote(exe),
        quote(dir)
    )
}

fn schedule_self_removal(exe: &Path, dir: &Path) -> Result<(), String> {
    let script = self_removal_script(std::process::id(), exe, dir);
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("rimozione finale: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn la_rimozione_finale_aspetta_il_processo_e_cita_i_percorsi() {
        let script = self_removal_script(
            4242,
            Path::new(r"C:\Users\O'Brien\Programs\Money2000\Disinstalla.exe"),
            Path::new(r"C:\Users\O'Brien\Programs\Money2000"),
        );
        assert!(script.starts_with("Wait-Process -Id 4242"), "{script}");
        assert!(!script.contains("Start-Sleep"), "{script}");
        assert!(
            script.contains(r"'C:\Users\O''Brien\Programs\Money2000\Disinstalla.exe'"),
            "{script}"
        );
        assert!(script.contains(r"'C:\Users\O''Brien\Programs\Money2000'"), "{script}");
    }

    #[test]
    fn senza_argomenti_installa() {
        let options = Options::parse(&[]).expect("valide");
        assert_eq!(options.mode, Mode::Install);
        assert!(!options.silent);
        assert!(!options.mode_set);
        assert!(options.dir.is_none());
        assert!(options.interactive);
    }

    #[test]
    fn il_nome_del_programma_sceglie_la_modalita() {
        assert_eq!(mode_for_program(Some("Disinstalla.exe")), Mode::Uninstall);
        assert_eq!(mode_for_program(Some("DISINSTALLA.EXE")), Mode::Uninstall);
        assert_eq!(mode_for_program(Some("Setup.exe")), Mode::Install);
        assert_eq!(mode_for_program(None), Mode::Install);
    }

    #[test]
    fn silent_in_tutte_le_forme_dell_epoca() {
        for flag in ["--silent", "/S", "/silent", "/quiet"] {
            let options = Options::parse(&strings(&[flag])).expect("valide");
            assert!(options.silent, "flag {flag}");
            assert_eq!(options.mode, Mode::Install);
            assert!(!options.interactive, "con argomenti non è un doppio clic");
        }
    }

    #[test]
    fn disinstalla_con_slash_o_trattini() {
        for flag in ["--uninstall", "/uninstall", "/remove"] {
            let options = Options::parse(&strings(&[flag])).expect("valide");
            assert_eq!(options.mode, Mode::Uninstall, "flag {flag}");
        }
    }

    #[test]
    fn cartella_nelle_tre_forme() {
        for args in [
            strings(&["/D=C:\\Money2000"]),
            strings(&["--dir=C:\\Money2000"]),
            strings(&["--dir", "C:\\Money2000"]),
        ] {
            let options = Options::parse(&args).expect("valide");
            assert_eq!(options.dir, Some(PathBuf::from(r"C:\Money2000")), "args {args:?}");
        }
    }

    #[test]
    fn argomento_sconosciuto_e_uso_scorretto() {
        let err = Options::parse(&strings(&["--forza"])).err().expect("rifiuta");
        assert!(err.contains("--forza"));
        let err = Options::parse(&strings(&["--dir"])).err().expect("rifiuta");
        assert!(err.contains("manca la cartella"));
    }

    #[test]
    fn aiuto_non_tocca_il_disco() {
        let options = Options::parse(&strings(&["--help"])).expect("valide");
        assert_eq!(options.mode, Mode::Help);
    }
}
