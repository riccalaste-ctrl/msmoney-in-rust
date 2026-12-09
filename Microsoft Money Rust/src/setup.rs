//! setup.rs — il comportamento del pacchetto, senza toccare Windows.
//!
//! Qui vivono le decisioni dell'installazione: come si leggono gli argomenti,
//! quali voci di registro si scrivono, come si compone lo script PowerShell
//! del collegamento e quello che cancella il disinstallatore dopo l'uscita.
//! Sono funzioni pure: girano e si provano anche su Linux.
//!
//! Le chiamate vere a `reg.exe` e PowerShell stanno in `bin/setup.rs`, dietro
//! [`Host`]; i test usano un [`FakeHost`] che registra cosa sarebbe stato
//! scritto e in che ordine. Così l'ordine «prima i file, poi il registro» e
//! il rifiuto delle cartelle estranee si verificano senza Windows.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::install;

pub const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MSMONEYV80";
/// Chiave nostra: `HKCU\Software\Microsoft\Money\8.0` è dell'originale
/// installato su questa macchina e non va né scritta né cancellata.
pub const APP_KEY: &str = r"Software\Money2000Rust";
pub const WINDOW_TITLE: &str = "Microsoft Money 2000";
/// Associazione dei file dell'originale: doppio clic su un `.mny` apre la
/// replica. La chiave `.mny` è nostra solo se punta al nostro ProgID.
pub const MNY_KEY: &str = r"Software\Classes\.mny";
pub const MBF_KEY: &str = r"Software\Classes\.mbf";
pub const MONEY_PROGID: &str = "Money2000.mny";
pub const PROGID_KEY: &str = r"Software\Classes\Money2000.mny";

pub const USAGE: &str = "\
Uso:
  Setup.exe [--silent] [--dir <cartella>]   installa
  Setup.exe --uninstall [--silent]          disinstalla
  Setup.exe --help                          questo testo

Senza --silent l'installazione stampa ogni file scritto e la voce di
registro; con --silent (/S) tace e usa solo il codice di uscita:
0 riuscito, 1 errore, 2 uso scorretto.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Install,
    Uninstall,
    Help,
}

pub struct Options {
    pub mode: Mode,
    pub silent: bool,
    pub dir: Option<PathBuf>,
    /// La modalità è stata chiesta sulla riga di comando; senza, la decide il
    /// nome del programma (`Disinstalla.exe` disinstalla).
    pub mode_set: bool,
    /// Aperto con un doppio clic (nessun argomento): solo allora l'esito va
    /// anche in una finestra, perché la console si chiude subito.
    pub interactive: bool,
}

impl Options {
    pub fn parse(args: &[String]) -> Result<Self, String> {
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

/// Senza una modalità esplicita decide il nome del programma: `Disinstalla.exe`
/// disinstalla, `Setup.exe` installa.
pub fn mode_for_program(name: Option<&str>) -> Mode {
    match name {
        Some(name) if name.eq_ignore_ascii_case(install::UNINSTALL_EXE) => Mode::Uninstall,
        _ => Mode::Install,
    }
}

/// Una voce da scrivere sotto `HKCU`.
pub struct RegistryEntry {
    pub key: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub value: String,
}

/// Le voci che Windows mostra in Impostazioni > App e i percorsi che
/// l'originale tiene in `HKLM\...\Microsoft\Money\8.0` (qui per utente).
/// `date` è nel formato `AAAAMMGG`, come vuole `InstallDate`.
pub fn registry_entries(target: &Path, bytes: u64, date: &str) -> Vec<RegistryEntry> {
    let exe = install::installed_exe(target);
    let uninstaller = install::installed_uninstaller(target);
    let size_kb = bytes.saturating_add(1023) / 1024;
    let text = |key, name, value: String| RegistryEntry {
        key,
        name,
        kind: "REG_SZ",
        value,
    };
    let dword = |key, name, value: &str| RegistryEntry {
        key,
        name,
        kind: "REG_DWORD",
        value: value.to_string(),
    };
    vec![
        text(UNINSTALL_KEY, "DisplayName", WINDOW_TITLE.to_string()),
        text(UNINSTALL_KEY, "DisplayVersion", "8.0".to_string()),
        text(UNINSTALL_KEY, "Publisher", "Microsoft".to_string()),
        text(
            UNINSTALL_KEY,
            "InstallLocation",
            target.display().to_string(),
        ),
        text(UNINSTALL_KEY, "DisplayIcon", format!("{},0", exe.display())),
        text(
            UNINSTALL_KEY,
            "UninstallString",
            format!("\"{}\"", uninstaller.display()),
        ),
        text(
            UNINSTALL_KEY,
            "QuietUninstallString",
            format!("\"{}\" /S", uninstaller.display()),
        ),
        text(UNINSTALL_KEY, "InstallDate", date.to_string()),
        dword(UNINSTALL_KEY, "EstimatedSize", &size_kb.to_string()),
        dword(UNINSTALL_KEY, "NoModify", "1"),
        dword(UNINSTALL_KEY, "NoRepair", "1"),
        text(APP_KEY, "ExePath", exe.display().to_string()),
        text(
            APP_KEY,
            "MoneySystem",
            install::system_dir(target).display().to_string(),
        ),
        text(APP_KEY, "HtmlCalcs", target.display().to_string()),
        text(APP_KEY, "InstallLocation", target.display().to_string()),
        text(APP_KEY, "Version", "8.0".to_string()),
        // Doppio clic su un archivio dell'originale: apre la replica.
        text(MNY_KEY, "", MONEY_PROGID.to_string()),
        text(MBF_KEY, "", MONEY_PROGID.to_string()),
        text(PROGID_KEY, "", "Archivio di Microsoft Money 2000".to_string()),
        text(
            r"Software\Classes\Money2000.mny\DefaultIcon",
            "",
            format!("{},0", exe.display()),
        ),
        text(
            r"Software\Classes\Money2000.mny\shell\open\command",
            "",
            format!("\"{}\" \"%1\"", exe.display()),
        ),
    ]
}

/// Lo script che crea un collegamento del menu Start.
pub fn shortcut_script(link: &Path, target: &Path, workdir: &Path, description: &str) -> String {
    let quote = |path: &Path| path.display().to_string().replace('\'', "''");
    format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';$s.WorkingDirectory='{}';$s.IconLocation='{},0';\
         $s.Description='{}';$s.Save()",
        quote(link),
        quote(target),
        quote(workdir),
        quote(target),
        description.replace('\'', "''"),
    )
}

/// Cancella il disinstallatore in esecuzione e la sua cartella un istante dopo
/// che il processo è uscito: un processo Windows non può cancellare
/// l'eseguibile che sta eseguendo.
pub fn self_removal_script(pid: u32, exe: &Path, dir: &Path) -> String {
    let quote = |path: &Path| path.display().to_string().replace('\'', "''");
    format!(
        "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
         Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue; \
         Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue",
        quote(exe),
        quote(dir)
    )
}

/// Le operazioni che solo Windows sa fare. L'implementazione vera sta in
/// `bin/setup.rs`; i test usano [`FakeHost`].
pub trait Host {
    fn registry_exists(&mut self, key: &str) -> bool;
    fn registry_value(&mut self, key: &str, name: &str) -> Option<String>;
    fn install_location(&mut self) -> Option<PathBuf>;
    fn write_registry(&mut self, entries: &[RegistryEntry]) -> Result<(), String>;
    fn delete_key(&mut self, key: &str) -> Result<(), String>;
    fn create_shortcuts(&mut self, target: &Path) -> Result<Vec<PathBuf>, String>;
    fn remove_shortcuts(&mut self) -> Result<Vec<PathBuf>, String>;
    fn schedule_removal(&mut self, exe: &Path, dir: &Path) -> Result<(), String>;
}

/// Installa il pacchetto e restituisce le righe da stampare. I file vengono
/// prima del registro: un pacchetto incompleto non lascia voci orfane.
pub fn install(
    host: &mut impl Host,
    package: &Path,
    setup_exe: &Path,
    target: &Path,
    date: &str,
) -> Result<Vec<String>, String> {
    let reinstall = host.registry_exists(UNINSTALL_KEY);
    let installed =
        install::install_into(package, setup_exe, target).map_err(|e| format!("{e:#}"))?;

    let mut lines = vec![format!("cartella: {}", target.display())];
    if reinstall {
        lines.push("nota: c'era già un'installazione, i file sono stati sostituiti".to_string());
    }
    for file in &installed.files {
        lines.push(format!("file scritto: {}", file.display()));
    }

    host.write_registry(&registry_entries(target, installed.bytes, date))?;
    lines.push(format!("registro scritto: HKCU\\{UNINSTALL_KEY}"));
    lines.push(format!("registro scritto: HKCU\\{APP_KEY}"));

    match host.create_shortcuts(target) {
        Ok(links) => {
            for link in &links {
                lines.push(format!("collegamento: {}", link.display()));
            }
        }
        Err(err) => lines.push(format!(
            "avviso: collegamenti nel menu Start non creati: {err}"
        )),
    }

    lines.push(format!("programma: {}", install::installed_exe(target).display()));
    // Il CHM è nel pacchetto solo se c'era già: normalmente la guida viaggia
    // in coda a MSMONEY.EXE e il programma la estrae al primo F1.
    let help = install::system_dir(target).join(install::HELP);
    lines.push(match help.is_file() {
        true => format!("guida in linea: {}", help.display()),
        false => "guida in linea: incorporata nel programma (estratta al primo F1)".to_string(),
    });
    lines.push(format!(
        "archivio personale: {} (creato al primo avvio)",
        crate::storage::default_db_path().display()
    ));
    lines.push(format!(
        "disinstallazione: {}",
        install::installed_uninstaller(target).display()
    ));
    Ok(lines)
}

/// Disinstalla e restituisce le righe da stampare. I file vengono prima del
/// registro: se il programma è aperto la disinstallazione si ferma qui e non
/// lascia un'installazione rotta.
pub fn uninstall(
    host: &mut impl Host,
    target: &Path,
    setup_exe: &Path,
    dir_given: bool,
) -> Result<Vec<String>, String> {
    if dir_given && !install::is_install_dir(target) {
        return Err(format!(
            "{} non contiene un'installazione di Microsoft Money 2000",
            target.display()
        ));
    }
    if !install::is_install_dir(target) && !host.registry_exists(UNINSTALL_KEY) {
        return Err(format!(
            "Microsoft Money 2000 non risulta installato in {}",
            target.display()
        ));
    }

    let mut lines = vec![format!("cartella: {}", target.display())];
    let mut inside = false;
    if install::is_install_dir(target) {
        inside = setup_exe
            .parent()
            .and_then(|parent| std::fs::canonicalize(parent).ok())
            .zip(std::fs::canonicalize(target).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        let keep = if inside { Some(setup_exe) } else { None };
        let removed = install::remove_from(target, keep).map_err(|e| {
            format!("{e:#}\n\nChiudere Microsoft Money 2000 prima di disinstallare.")
        })?;
        for path in &removed {
            lines.push(format!("rimosso: {}", path.display()));
        }
        if !inside {
            lines.push(format!("rimosso: {}", target.display()));
        }
    } else {
        lines.push("nessun file da rimuovere: la cartella non c'è".to_string());
    }

    match host.remove_shortcuts() {
        Ok(links) => {
            for link in &links {
                lines.push(format!("collegamento rimosso: {}", link.display()));
            }
        }
        Err(err) => lines.push(format!(
            "avviso: collegamenti nel menu Start non rimossi: {err}"
        )),
    }

    if host.registry_exists(UNINSTALL_KEY) {
        host.delete_key(UNINSTALL_KEY)?;
        lines.push(format!("registro rimosso: HKCU\\{UNINSTALL_KEY}"));
    }
    if host.registry_exists(APP_KEY) {
        host.delete_key(APP_KEY)?;
        lines.push(format!("registro rimosso: HKCU\\{APP_KEY}"));
    }
    // L'associazione è nostra solo se `.mny` punta al nostro ProgID: non
    // rubiamo l'apertura a un altro programma scelto dall'utente.
    for key in [MNY_KEY, MBF_KEY] {
        if host.registry_value(key, "").as_deref() == Some(MONEY_PROGID) {
            host.delete_key(key)?;
            lines.push(format!("registro rimosso: HKCU\\{key}"));
        }
    }
    if host.registry_exists(PROGID_KEY) {
        host.delete_key(PROGID_KEY)?;
        lines.push(format!("registro rimosso: HKCU\\{PROGID_KEY}"));
    }

    if inside {
        host.schedule_removal(setup_exe, target)?;
    }
    lines.push(format!(
        "archivio personale conservato: {}",
        crate::storage::default_db_path().display()
    ));
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "money_setup_{}_{}",
                name,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("creo la cartella di prova");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn package(root: &Path, with_app: bool) -> PathBuf {
        let package = root.join("pacchetto");
        fs::create_dir_all(&package).expect("pacchetto");
        if with_app {
            fs::write(package.join(install::APP_EXE), b"programma finto").expect("programma");
        }
        fs::write(package.join(install::SAMPLE), b"archivio finto").expect("archivio");
        fs::write(package.join(install::HELP), b"guida finta").expect("guida");
        fs::write(package.join("Setup.exe"), b"installer finto").expect("setup");
        package
    }

    /// Il sistema Windows finto: niente reg.exe, niente PowerShell, solo un
    /// registro in memoria e le chiamate nell'ordine in cui sarebbero partite.
    #[derive(Default)]
    struct FakeHost {
        keys: BTreeSet<String>,
        calls: Vec<String>,
        written: Vec<RegistryEntry>,
        values: BTreeMap<(String, String), String>,
    }

    impl Host for FakeHost {
        fn registry_exists(&mut self, key: &str) -> bool {
            self.keys.contains(key)
        }

        fn registry_value(&mut self, key: &str, name: &str) -> Option<String> {
            self.values.get(&(key.to_string(), name.to_string())).cloned()
        }

        fn install_location(&mut self) -> Option<PathBuf> {
            self.calls.push("install_location".into());
            None
        }

        fn write_registry(&mut self, entries: &[RegistryEntry]) -> Result<(), String> {
            self.calls.push("write_registry".into());
            for entry in entries {
                self.keys.insert(entry.key.to_string());
            }
            self.written
                .extend(entries.iter().map(|entry| RegistryEntry {
                    key: entry.key,
                    name: entry.name,
                    kind: entry.kind,
                    value: entry.value.clone(),
                }));
            for entry in entries {
                self.values.insert(
                    (entry.key.to_string(), entry.name.to_string()),
                    entry.value.clone(),
                );
            }
            Ok(())
        }

        fn delete_key(&mut self, key: &str) -> Result<(), String> {
            self.calls.push(format!("delete_key {key}"));
            // Come `reg delete /f`: via la chiave e tutto il suo sottoalbero.
            let prefix = format!("{key}\\");
            self.keys
                .retain(|existing| existing != key && !existing.starts_with(&prefix));
            self.values
                .retain(|(existing, _), _| existing != key && !existing.starts_with(&prefix));
            Ok(())
        }

        fn create_shortcuts(&mut self, _target: &Path) -> Result<Vec<PathBuf>, String> {
            self.calls.push("create_shortcuts".into());
            Ok(vec![PathBuf::from(r"C:\Start\Microsoft Money 2000.lnk")])
        }

        fn remove_shortcuts(&mut self) -> Result<Vec<PathBuf>, String> {
            self.calls.push("remove_shortcuts".into());
            Ok(Vec::new())
        }

        fn schedule_removal(&mut self, _exe: &Path, _dir: &Path) -> Result<(), String> {
            self.calls.push("schedule_removal".into());
            Ok(())
        }
    }

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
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
    fn il_collegamento_cita_i_percorsi_e_l_apostrofo() {
        let script = shortcut_script(
            Path::new(r"C:\Start\Microsoft Money 2000.lnk"),
            Path::new(r"C:\Users\O'Brien\Programs\Money2000\System\MSMONEY.EXE"),
            Path::new(r"C:\Users\O'Brien\Programs\Money2000"),
            "Microsoft Money 2000",
        );
        assert!(script.starts_with("$s=(New-Object -ComObject WScript.Shell)"));
        assert!(script.contains(r"'C:\Users\O''Brien\Programs\Money2000\System\MSMONEY.EXE'"));
        assert!(script.contains(r"$s.WorkingDirectory='C:\Users\O''Brien\Programs\Money2000'"));
        assert!(script.ends_with("$s.Save()"));
    }

    #[test]
    fn le_voci_di_registro_sono_quelle_che_windows_mostra() {
        let target = Path::new(r"C:\Users\Riccardo\AppData\Local\Programs\Money2000");
        let entries = registry_entries(target, 4096, "20261030");
        assert_eq!(entries.len(), 21);
        let get = |key: &str, name: &str| {
            entries
                .iter()
                .find(|entry| entry.key == key && entry.name == name)
                .map(|entry| (entry.kind, entry.value.as_str()))
                .unwrap_or_else(|| panic!("manca {key}\\{name}"))
        };
        assert_eq!(get(UNINSTALL_KEY, "DisplayName"), ("REG_SZ", "Microsoft Money 2000"));
        assert_eq!(get(UNINSTALL_KEY, "InstallDate"), ("REG_SZ", "20261030"));
        assert_eq!(get(UNINSTALL_KEY, "EstimatedSize"), ("REG_DWORD", "4"));
        assert_eq!(get(UNINSTALL_KEY, "NoModify"), ("REG_DWORD", "1"));
        // Il percorso del programma è in System, il disinstallatore nella radice.
        assert!(get(UNINSTALL_KEY, "InstallLocation").1.ends_with("Money2000"));
        assert_eq!(
            get(APP_KEY, "ExePath").1,
            install::installed_exe(target).display().to_string()
        );
        assert_eq!(get(APP_KEY, "Version"), ("REG_SZ", "8.0"));
        // Doppio clic su un .mny: associazione e comando di apertura.
        assert_eq!(get(MNY_KEY, ""), ("REG_SZ", MONEY_PROGID));
        assert_eq!(get(MBF_KEY, ""), ("REG_SZ", MONEY_PROGID));
        let command = get(r"Software\Classes\Money2000.mny\shell\open\command", "").1;
        assert!(command.contains(install::APP_EXE), "comando: {command}");
        assert!(command.contains("%1"), "comando: {command}");
    }

    #[test]
    fn installa_file_poi_registro_e_collegamenti() {
        let root = TempDir::new("ordine");
        let package = package(root.path(), true);
        let target = root.path().join("installato");
        let mut host = FakeHost::default();

        let lines = install(
            &mut host,
            &package,
            &package.join("Setup.exe"),
            &target,
            "20261030",
        )
        .expect("installa");

        assert_eq!(host.calls, vec!["write_registry", "create_shortcuts"]);
        assert!(host.keys.contains(UNINSTALL_KEY) && host.keys.contains(APP_KEY));
        assert!(lines.iter().any(|line| line.contains("file scritto")));
        assert!(lines.iter().any(|line| line.contains("programma:")));
        assert!(install::is_install_dir(&target));
    }

    #[test]
    fn un_pacchetto_incompleto_non_scrive_il_registro() {
        let root = TempDir::new("orfano");
        let package = package(root.path(), false);
        let target = root.path().join("installato");
        let mut host = FakeHost::default();

        let err = install(
            &mut host,
            &package,
            &package.join("Setup.exe"),
            &target,
            "20261030",
        )
        .err()
        .expect("rifiuta il pacchetto");

        assert!(err.contains(install::APP_EXE), "{err}");
        assert!(host.calls.is_empty(), "chiamate: {:?}", host.calls);
        assert!(host.keys.is_empty());
        assert!(!target.exists());
    }

    #[test]
    fn disinstalla_file_registro_e_collegamenti() {
        let root = TempDir::new("disinstalla");
        let package = package(root.path(), true);
        let target = root.path().join("installato");
        let mut host = FakeHost::default();
        install(
            &mut host,
            &package,
            &package.join("Setup.exe"),
            &target,
            "20261030",
        )
        .expect("installa");
        // Le chiamate dell'installazione non contano: qui interessa l'ordine
        // della disinstallazione.
        host.calls.clear();

        let lines = uninstall(&mut host, &target, &package.join("Setup.exe"), false)
            .expect("disinstalla");

        assert!(!install::is_install_dir(&target));
        assert!(host.keys.is_empty(), "registro rimasto: {:?}", host.keys);
        assert_eq!(
            host.calls,
            vec![
                "remove_shortcuts".to_string(),
                format!("delete_key {UNINSTALL_KEY}"),
                format!("delete_key {APP_KEY}"),
                format!("delete_key {MNY_KEY}"),
                format!("delete_key {MBF_KEY}"),
                format!("delete_key {PROGID_KEY}"),
            ]
        );
        assert!(lines.iter().any(|line| line.contains("registro rimosso")));
    }

    #[test]
    fn la_disinstallazione_non_ruba_l_associazione_di_un_altro_programma() {
        let root = TempDir::new("associazione");
        let package = package(root.path(), true);
        let target = root.path().join("installato");
        let mut host = FakeHost::default();
        install(
            &mut host,
            &package,
            &package.join("Setup.exe"),
            &target,
            "20261030",
        )
        .expect("installa");
        // Un altro programma ha preso `.mny`: la disinstallazione lo lascia.
        host.values.insert(
            (MNY_KEY.to_string(), String::new()),
            "AltroProgramma.mny".to_string(),
        );
        host.calls.clear();

        uninstall(&mut host, &target, &package.join("Setup.exe"), false).expect("disinstalla");

        assert!(host.keys.contains(MNY_KEY), "associazione altrui rimossa");
        assert!(!host.calls.iter().any(|call| call.contains(MNY_KEY)));
        assert!(!host.keys.contains(PROGID_KEY));
        assert!(!host.keys.contains(MBF_KEY));
    }

    #[test]
    fn una_cartella_indicata_a_mano_non_e_un_installazione() {
        let root = TempDir::new("estranea");
        let target = root.path().join("documenti");
        fs::create_dir_all(&target).expect("cartella");
        fs::write(target.join("importante.txt"), b"non toccare").expect("file");
        let mut host = FakeHost::default();
        host.keys.insert(UNINSTALL_KEY.to_string());

        let err = uninstall(&mut host, &target, Path::new(r"C:\Setup.exe"), true)
            .err()
            .expect("rifiuta");
        assert!(err.contains("non contiene un'installazione"), "{err}");
        assert!(host.calls.is_empty(), "chiamate: {:?}", host.calls);
        assert!(host.keys.contains(UNINSTALL_KEY));
        assert!(target.join("importante.txt").is_file());
    }

    #[test]
    fn senza_file_ma_con_il_registro_la_disinstallazione_finisce() {
        let root = TempDir::new("registro_solo");
        let target = root.path().join("mai_installato");
        let mut host = FakeHost::default();
        host.keys.insert(UNINSTALL_KEY.to_string());

        let lines = uninstall(&mut host, &target, Path::new(r"C:\Setup.exe"), false)
            .expect("toglie le voci rimaste");

        assert!(lines.iter().any(|line| line.contains("nessun file")));
        assert!(host.keys.is_empty());
    }
}
