//! setup — installa, reinstalla e disinstalla Microsoft Money 2000 Rust.
//!
//! Il pacchetto è la cartella che contiene questo eseguibile e il programma:
//!
//!     dist\Setup.exe          questo programma
//!     dist\MSMONEY.EXE        il programma (il guscio nativo)
//!
//! Nessun archivio di esempio e nessun CHM: chi installa usa i propri archivi.
//! La Guida in linea non è un file del pacchetto: viaggia in coda a
//! `MSMONEY.EXE` e il programma la estrae da solo al primo F1.
//!
//! Le decisioni (argomenti, voci di registro, script, ordine delle operazioni)
//! stanno in `microsoft_money_rust::setup`, dove si provano anche su Linux.
//! Qui resta solo ciò che richiede Windows: `reg.exe`, PowerShell, i
//! collegamenti del menu Start e le finestre di messaggio.


use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use microsoft_money_rust::install;
use microsoft_money_rust::setup::{self, Host, Mode, Options, RegistryEntry};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut options = match Options::parse(&args) {
        Ok(options) => options,
        Err(err) => {
            eprintln!("{err}\n\n{}", setup::USAGE);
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
        options.mode = setup::mode_for_program(name.as_deref());
    }
    // Doppio clic: la finestra di installazione, con Installa, Disinstalla e
    // Annulla. Gli argomenti restano la via silenziosa per script e test.
    if options.interactive {
        hide_console();
        if options.mode == Mode::Uninstall {
            if !confirm_uninstall() {
                return ExitCode::SUCCESS;
            }
            return finish(
                run_uninstall(&options, true),
                &options,
                "Microsoft Money 2000 — disinstallazione",
                Some("Microsoft Money 2000 è stato disinstallato.\n\nL'archivio personale non viene cancellato."),
            );
        }
        return crate::window::install_window(&options);
    }
    match options.mode {
        Mode::Help => {
            println!("{}", setup::USAGE);
            ExitCode::SUCCESS
        }
        Mode::Install => finish(
            run_install(&options),
            &options,
            "Microsoft Money 2000 — installazione",
            None,
        ),
        Mode::Uninstall => finish(
            run_uninstall(&options, false),
            &options,
            "Microsoft Money 2000 — disinstallazione",
            Some("Microsoft Money 2000 è stato disinstallato.\n\nL'archivio personale non viene cancellato."),
        ),
    }
}

/// Un `--dir` relativo finirebbe così nel registro e la disinstallazione
/// partirebbe dalla cartella sbagliata.
fn absolute(path: PathBuf) -> PathBuf {
    std::path::absolute(&path).unwrap_or(path)
}

/// L'esito va anche in una finestra quando il programma è stato aperto con un
/// doppio clic: la console si chiude subito e il messaggio non si leggerebbe.
fn finish(
    result: Result<Vec<String>, String>,
    options: &Options,
    heading: &str,
    success: Option<&str>,
) -> ExitCode {
    match result {
        Ok(lines) => {
            if !options.silent {
                println!("{heading}");
                for line in lines {
                    println!("{line}");
                }
            }
            if let Some(text) = success.filter(|_| options.interactive) {
                message_box(text, 0x40);
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("errore: {err}");
            if options.interactive {
                message_box(&format!("Operazione non riuscita.\n\n{err}"), 0x10);
            }
            ExitCode::from(1)
        }
    }
}

pub(super) fn message_box(text: &str, flags: u32) -> i32 {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, flags: u32) -> i32;
    }
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let body = wide(text);
    let title = wide(setup::WINDOW_TITLE);
    unsafe { MessageBoxW(0, body.as_ptr(), title.as_ptr(), flags) }
}

/// La cartella dell'installazione esistente: registro, poi il percorso
/// predefinito. Serve alla finestra per precompilare il campo.
pub(super) fn installed_here() -> Option<PathBuf> {
    let mut host = WindowsHost;
    if let Some(dir) = host.install_location() {
        if install::is_install_dir(&dir) {
            return Some(dir);
        }
    }
    let default = install::default_install_dir();
    install::is_install_dir(&default).then_some(default)
}

/// Domanda sì/no prima di disinstallare quando il programma è stato aperto
/// con un doppio clic (nessun argomento).
pub(super) fn confirm_uninstall() -> bool {
    const MB_YESNO: u32 = 0x4;
    const MB_ICONQUESTION: u32 = 0x20;
    const IDYES: i32 = 6;
    message_box(
        "Disinstallare Microsoft Money 2000?\n\nL'archivio personale non viene cancellato.",
        MB_YESNO | MB_ICONQUESTION,
    ) == IDYES
}

pub(super) fn run_install(options: &Options) -> Result<Vec<String>, String> {
    let setup_exe = std::env::current_exe().map_err(|e| format!("percorso di Setup.exe: {e}"))?;
    let package = setup_exe
        .parent()
        .ok_or_else(|| "Setup.exe non ha una cartella".to_string())?
        .to_path_buf();
    // Pacchetto a file singolo: se il programma non è accanto a Setup.exe, i
    // file sono in coda all'eseguibile stesso. Si estraggono in una cartella
    // temporanea e si installa da lì; la cartella si toglie comunque.
    let (package, temporary) = if install::find_package_app(&package).is_some() {
        (package, None)
    } else {
        let files = install::embedded_payload(&setup_exe).ok_or_else(|| {
            format!(
                "pacchetto incompleto: manca {} accanto a Setup.exe e l'eseguibile non ha un payload incorporato",
                install::APP_EXE
            )
        })?;
        let dir = std::env::temp_dir().join(format!("Money2000Setup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        install::unpack_payload(&files, &dir).map_err(|e| e.to_string())?;
        (dir.clone(), Some(dir))
    };
    let target = absolute(
        options
            .dir
            .clone()
            .unwrap_or_else(install::default_install_dir),
    );
    let date = chrono::Local::now().format("%Y%m%d").to_string();
    let mut host = WindowsHost;
    let result = setup::install(&mut host, &package, &setup_exe, &target, &date);
    if let Some(dir) = temporary {
        let _ = fs::remove_dir_all(&dir);
    }
    if result.is_ok() {
        notify_association_changed();
    }
    result
}

pub(super) fn run_uninstall(options: &Options, confirmed: bool) -> Result<Vec<String>, String> {
    let mut host = WindowsHost;
    let target = absolute(
        options
            .dir
            .clone()
            .unwrap_or_else(|| resolve_installed_dir(&mut host)),
    );
    let setup_exe =
        std::env::current_exe().map_err(|e| format!("percorso del disinstallatore: {e}"))?;

    if options.interactive && !confirmed && !confirm_uninstall() {
        return Ok(vec!["disinstallazione annullata".to_string()]);
    }
    let result = setup::uninstall(&mut host, &target, &setup_exe, options.dir.is_some());
    if result.is_ok() {
        notify_association_changed();
    }
    result
}

/// Dove è installata la replica: la cartella del disinstallatore se stiamo
/// girando da lì, altrimenti quella scritta nel registro, altrimenti quella
/// predefinita.
fn resolve_installed_dir(host: &mut impl Host) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if install::is_install_dir(parent) {
                return parent.to_path_buf();
            }
        }
    }
    host.install_location()
        .unwrap_or_else(install::default_install_dir)
}

/// Il sistema vero: `reg.exe`, PowerShell e la cartella del menu Start.
struct WindowsHost;

impl Host for WindowsHost {
    fn registry_exists(&mut self, key: &str) -> bool {
        registry_command(&[OsStr::new("query"), OsStr::new(&format!("HKCU\\{key}"))])
            .map(|out| out.status.success())
            .unwrap_or(false)
    }

    fn registry_value(&mut self, key: &str, name: &str) -> Option<String> {
        let mut args: Vec<OsString> = vec!["query".into(), format!("HKCU\\{key}").into()];
        if name.is_empty() {
            args.push("/ve".into());
        } else {
            args.push("/v".into());
            args.push(name.into());
        }
        let out = registry_command(&args).ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        parse_reg_value(&text)
    }

    fn install_location(&mut self) -> Option<PathBuf> {
        let out = registry_command(&[
            OsStr::new("query"),
            OsStr::new(&format!("HKCU\\{}", setup::UNINSTALL_KEY)),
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

    fn write_registry(&mut self, entries: &[RegistryEntry]) -> Result<(), String> {
        for entry in entries {
            reg_add(entry.key, entry.name, entry.kind, &entry.value)?;
        }
        Ok(())
    }

    fn delete_key(&mut self, key: &str) -> Result<(), String> {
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

    fn create_shortcuts(&mut self, target: &Path) -> Result<Vec<PathBuf>, String> {
        let dir = start_menu_dir();
        fs::create_dir_all(&dir).map_err(|e| format!("creo {}: {e}", dir.display()))?;
        let app = install::installed_exe(target);
        let uninstaller = install::installed_uninstaller(target);

        let mut links = Vec::new();
        let app_link = dir.join(format!("{}.lnk", setup::WINDOW_TITLE));
        make_shortcut(&app_link, &app, target, setup::WINDOW_TITLE)?;
        links.push(app_link);

        let uninstall_link = dir.join(format!("Disinstalla {}.lnk", setup::WINDOW_TITLE));
        make_shortcut(
            &uninstall_link,
            &uninstaller,
            target,
            &format!("Disinstalla {}", setup::WINDOW_TITLE),
        )?;
        links.push(uninstall_link);
        Ok(links)
    }

    fn remove_shortcuts(&mut self) -> Result<Vec<PathBuf>, String> {
        let dir = start_menu_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut removed = Vec::new();
        let entries = fs::read_dir(&dir).map_err(|e| format!("leggo {}: {e}", dir.display()))?;
        for entry in entries {
            let path = entry
                .map_err(|e| format!("leggo {}: {e}", dir.display()))?
                .path();
            removed.push(path);
        }
        fs::remove_dir_all(&dir).map_err(|e| format!("rimuovo {}: {e}", dir.display()))?;
        Ok(removed)
    }

    fn schedule_removal(&mut self, exe: &Path, dir: &Path) -> Result<(), String> {
        let script = setup::self_removal_script(std::process::id(), exe, dir);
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
}

/// Nasconde la console del setup quando è stato aperto con un doppio clic:
/// resta la finestra, che è quella che l'utente deve vedere.
pub(super) fn hide_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleWindow() -> isize;
    }
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
    }
    unsafe {
        let console = GetConsoleWindow();
        if console != 0 {
            ShowWindow(console, 0);
        }
    }
}

/// Explorer tiene in cache le associazioni: dopo averle scritte va avvisato.
fn notify_association_changed() {
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
    const SHCNF_IDLIST: u32 = 0;
    #[link(name = "shell32")]
    extern "system" {
        fn SHChangeNotify(
            event: i32,
            flags: u32,
            item1: *const std::ffi::c_void,
            item2: *const std::ffi::c_void,
        );
    }
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, std::ptr::null(), std::ptr::null());
    }
}

fn registry_command<S: AsRef<OsStr>>(args: &[S]) -> Result<std::process::Output, String> {
    Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("reg.exe: {e}"))
}

fn reg_add(key: &str, name: &str, kind: &str, value: &str) -> Result<(), String> {
    let mut args: Vec<OsString> = vec!["add".into(), format!("HKCU\\{key}").into()];
    // Il valore predefinito di una chiave non ha nome: `reg.exe` vuole `/ve`.
    if name.is_empty() {
        args.push("/ve".into());
    } else {
        args.push("/v".into());
        args.push(name.into());
    }
    args.push("/t".into());
    args.push(kind.into());
    args.push("/d".into());
    args.push(value.into());
    args.push("/f".into());
    let out = registry_command(&args)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "reg add {key}\\{name}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// La riga del valore richiesto è l'unica con `REG_SZ`: l'etichetta del valore
/// predefinito cambia con la lingua di Windows (`(Default)` / `(Predefinito)`),
/// il tipo no. `/ve` o `/v nome` fanno sì che l'output contenga un valore solo.
fn parse_reg_value(text: &str) -> Option<String> {
    let line = text.lines().find(|line| line.contains("REG_SZ"))?;
    line.split_once("REG_SZ")
        .map(|(_, value)| value.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::parse_reg_value;

    #[test]
    fn legge_il_valore_predefinito_in_italiano_e_in_inglese() {
        let italiano = "HKEY_CURRENT_USER\\Software\\Classes\\.mny\r\n    (Predefinito)    REG_SZ    Money2000.mny\r\n\r\n";
        assert_eq!(parse_reg_value(italiano).as_deref(), Some("Money2000.mny"));
        let inglese = "HKEY_CURRENT_USER\\Software\\Classes\\.mny\r\n    (Default)    REG_SZ    Money2000.mny\r\n\r\n";
        assert_eq!(parse_reg_value(inglese).as_deref(), Some("Money2000.mny"));
    }

    #[test]
    fn un_valore_assente_non_diventa_stringa_vuota() {
        assert_eq!(parse_reg_value("HKEY_CURRENT_USER\\Software\\Classi\r\n"), None);
    }
}

fn start_menu_dir() -> PathBuf {
    // `APPDATA` è sempre presente in un profilo Windows; se manca, il menu
    // Start dell'utente non esiste e il chiamante lo tratta come avviso.
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(r"Microsoft\Windows\Start Menu\Programs")
        .join(setup::WINDOW_TITLE)
}

fn make_shortcut(link: &Path, target: &Path, workdir: &Path, description: &str) -> Result<(), String> {
    let script = setup::shortcut_script(link, target, workdir, description);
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
