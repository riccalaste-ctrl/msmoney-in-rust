//! install.rs — il pacchetto: cosa si copia, dove, e cosa si toglie.
//!
//! Il riferimento si installa in `C:\Money2000`, con il programma in `System\`
//! e `Disinstalla.exe` nella radice. La replica fa lo stesso, ma per utente e
//! senza amministratore: `%LOCALAPPDATA%\Programs\Money2000`, programma in
//! `System\`, disinstallatore nella radice.
//!
//! Qui c'è solo il file system: si può provare su una cartella temporanea
//! senza toccare registro e menu Start, che stanno in `bin/setup.rs`.
//!
//! ```
//! # use std::path::Path;
//! # use microsoft_money_rust::install;
//! // Il separatore lo mette `join`: il test vale anche su Linux.
//! let root = Path::new("Money2000");
//! assert_eq!(install::installed_exe(root),
//!            root.join("System").join("MSMONEY.EXE"));
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

/// Nome del programma installato, come nell'originale.
pub const APP_EXE: &str = "MSMONEY.EXE";
/// Nome del disinstallatore nella radice, come nell'originale.
pub const UNINSTALL_EXE: &str = "Disinstalla.exe";
/// Archivio di esempio copiato accanto al programma.
pub const SAMPLE: &str = "esempio.mny";
/// La guida in linea dell'originale (`Moneyfs.chm`), in `System\`.
pub const HELP: &str = "Moneyfs.chm";
/// Istruzioni scritte dall'installazione.
pub const README: &str = "leggimi.txt";
/// Prima riga di `leggimi.txt`: è il segno che una cartella è nostra. Il solo
/// nome `Disinstalla.exe` non basta (è un nome comune) e cancellare la cartella
/// sbagliata sarebbe irreparabile.
const README_MARKER: &str = "Microsoft Money 2000 — Edizione Rust";

/// Nomi con cui il pacchetto può contenere il programma: quello ufficiale
/// (`dist\MSMONEY.EXE`) e quello prodotto da Cargo.
const APP_CANDIDATES: &[&str] = &["MSMONEY.EXE", "Money2000Rust.exe", "microsoft-money-rust.exe"];
/// Archivio di esempio dentro il pacchetto: in `dist\` o nella radice del
/// progetto (`assets\sample.mny`), così anche un'installazione da `target\`
/// porta con sé l'archivio.
const SAMPLE_CANDIDATES: &[&str] = &["esempio.mny", "assets/sample.mny"];
/// La guida dentro il pacchetto: in `dist\` o nella radice del progetto
/// (`assets\Moneyfs.chm`), come l'archivio di esempio.
const HELP_CANDIDATES: &[&str] = &["Moneyfs.chm", "assets/Moneyfs.chm"];

/// Cartella di installazione predefinita, per utente: la regola vive in
/// `paths`, così anche la cartella dati e la suite headless usano la stessa.
pub fn default_install_dir() -> PathBuf {
    crate::paths::install_dir()
}

/// `<installazione>\System`, come nell'originale.
pub fn system_dir(dir: &Path) -> PathBuf {
    dir.join("System")
}

/// Il programma installato.
pub fn installed_exe(dir: &Path) -> PathBuf {
    system_dir(dir).join(APP_EXE)
}

/// Il disinstallatore installato.
pub fn installed_uninstaller(dir: &Path) -> PathBuf {
    dir.join(UNINSTALL_EXE)
}

/// Il programma dentro il pacchetto, se c'è.
pub fn find_package_app(package: &Path) -> Option<PathBuf> {
    APP_CANDIDATES
        .iter()
        .map(|name| package.join(name))
        .find(|path| path.is_file())
}

/// L'archivio di esempio dentro il pacchetto, se c'è.
pub fn find_package_sample(package: &Path) -> Option<PathBuf> {
    SAMPLE_CANDIDATES
        .iter()
        .map(|name| package.join(name))
        .find(|path| path.is_file())
}

/// La guida in linea dentro il pacchetto, se c'è.
pub fn find_package_help(package: &Path) -> Option<PathBuf> {
    HELP_CANDIDATES
        .iter()
        .map(|name| package.join(name))
        .find(|path| path.is_file())
}

/// Firma in coda al programma: `[guida][offset u64][lunghezza u64][16 byte]`.
/// La scrive `tools/embed_help.py`, la legge `embedded_help`.
const HELP_MAGIC: &[u8; 16] = b"MSMONEYHELPv1\0\0\0";
const HELP_FOOTER: usize = 32;

/// La guida in linea incorporata in coda a `MSMONEY.EXE`, se c'è.
///
/// Da quando il CHM viaggia dentro il programma, un solo eseguibile basta:
/// niente `Moneyfs.chm` accanto e niente file ausiliario da distribuire. Al
/// primo F1 il guscio scrive questi byte nella cartella dati e apre il file.
pub fn embedded_help(exe: &Path) -> Option<Vec<u8>> {
    let bytes = fs::read(exe).ok()?;
    if bytes.len() < HELP_FOOTER {
        return None;
    }
    let footer = &bytes[bytes.len() - HELP_FOOTER..];
    if footer.get(16..)? != &HELP_MAGIC[..] {
        return None;
    }
    let offset = le_u64(footer, 0)? as usize;
    let length = le_u64(footer, 8)? as usize;
    let end = offset.checked_add(length)?;
    if end != bytes.len() - HELP_FOOTER {
        return None;
    }
    bytes.get(offset..end).map(|data| data.to_vec())
}

/// Firma in coda all'eseguibile: `[offset u64][lunghezza u64][16 byte]`.
const PAYLOAD_MAGIC: &[u8; 16] = b"MSMONEYSETUPv1\0\0";
const PAYLOAD_FOOTER: usize = 32;

/// Un file dentro il pacchetto incorporato.
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddedFile {
    pub name: String,
    pub data: Vec<u8>,
}

fn le_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn le_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

/// I file che `tools/make_installer.py` aggiunge in coda a Setup.exe, se ci
/// sono. La coda è l'unica cosa che distingue il pacchetto a file singolo da
/// un Setup.exe nudo: il formato è verificato prima di leggere qualunque dato.
pub fn embedded_payload(exe: &Path) -> Option<Vec<EmbeddedFile>> {
    let bytes = fs::read(exe).ok()?;
    if bytes.len() < PAYLOAD_FOOTER {
        return None;
    }
    let footer = &bytes[bytes.len() - PAYLOAD_FOOTER..];
    if footer.get(16..)? != &PAYLOAD_MAGIC[..] {
        return None;
    }
    let offset = le_u64(footer, 0)? as usize;
    let length = le_u64(footer, 8)? as usize;
    let end = offset.checked_add(length)?;
    if end != bytes.len() - PAYLOAD_FOOTER {
        return None;
    }
    let payload = bytes.get(offset..end)?;
    let mut files = Vec::new();
    let mut at = 0;
    while at < payload.len() {
        let name_len = le_u32(payload, at)? as usize;
        at += 4;
        let name_end = at.checked_add(name_len)?;
        let name = std::str::from_utf8(payload.get(at..name_end)?).ok()?.to_string();
        at = name_end;
        let data_len = le_u64(payload, at)? as usize;
        at += 8;
        let data_end = at.checked_add(data_len)?;
        let data = payload.get(at..data_end)?.to_vec();
        at = data_end;
        files.push(EmbeddedFile { name, data });
    }
    (!files.is_empty()).then_some(files)
}

/// Scrive i file incorporati in `dir`, tenendo solo il nome: un payload non
/// può far scrivere fuori dalla cartella temporanea del setup.
pub fn unpack_payload(files: &[EmbeddedFile], dir: &Path) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(dir).with_context(|| format!("creo la cartella {}", dir.display()))?;
    let mut paths = Vec::new();
    for file in files {
        let name = Path::new(&file.name)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| anyhow::anyhow!("nome non valido nel pacchetto: {}", file.name))?;
        let path = dir.join(name);
        fs::write(&path, &file.data)
            .with_context(|| format!("scrivo {}", path.display()))?;
        paths.push(path);
    }
    Ok(paths)
}

/// Il testo di `leggimi.txt`: percorso reale dell'installazione e dell'archivio.
pub fn readme_text(dir: &Path) -> String {
    let installed_help = system_dir(dir).join(HELP);
    let help = if installed_help.is_file() {
        installed_help.display().to_string()
    } else {
        format!("incorporata in {APP_EXE} (estratta al primo F1)")
    };
    // L'esempio non fa parte del pacchetto: la riga compare solo se il file
    // c'è davvero (installazione da una cartella che lo conteneva).
    let sample_path = dir.join(SAMPLE);
    let sample = if sample_path.is_file() {
        format!("Archivio di esempio: {}\n", sample_path.display())
    } else {
        String::new()
    };
    format!(
        "{README_MARKER}\n\
         \n\
         Installazione: {dir}\n\
         Programma:     {exe}\n\
         {sample}\
         Archivio personale:  {db} (creato al primo avvio)\n\
         Guida in linea:      {help}\n\
         \n\
         Avvio: collegamento «Microsoft Money 2000» nel menu Start, oppure\n\
         il programma qui sopra. L'archivio personale si apre all'avvio.\n\
         \n\
         Disinstallazione: Impostazioni > App > Microsoft Money 2000, oppure\n\
         {uninst}\n\
         L'archivio personale non viene cancellato dalla disinstallazione.\n",
        dir = dir.display(),
        exe = installed_exe(dir).display(),
        sample = sample,
        help = help,
        db = crate::storage::default_db_path().display(),
        uninst = installed_uninstaller(dir).display(),
    )
}

/// Un'installazione riuscita: cosa è stato scritto e quanto occupa.
pub struct Installed {
    pub files: Vec<PathBuf>,
    pub bytes: u64,
}

/// Copia il pacchetto nell'installazione. `setup_exe` è il programma in
/// esecuzione, che diventa `Disinstalla.exe` (come nell'originale).
///
/// Se la cartella esiste già i file vengono sostituiti: è la reinstallazione.
/// Un pacchetto incompleto viene rifiutato **prima** di scrivere qualsiasi cosa.
pub fn install_into(package: &Path, setup_exe: &Path, target: &Path) -> Result<Installed> {
    let app = find_package_app(package).ok_or_else(|| {
        anyhow::anyhow!(
            "pacchetto incompleto: manca {} accanto a Setup.exe (cartella {})",
            APP_EXE,
            package.display()
        )
    })?;
    // La guida è facoltativa: da quando `MSMONEY.EXE` la porta in coda, il
    // programma la estrae da solo e il pacchetto non ha più bisogno del CHM.
    let help = find_package_help(package);
    let sys = system_dir(target);
    fs::create_dir_all(&sys)
        .with_context(|| format!("creo la cartella {}", sys.display()))?;

    let mut files = Vec::new();

    let dest_app = sys.join(APP_EXE);
    fs::copy(&app, &dest_app)
        .with_context(|| format!("copio {} in {}", app.display(), dest_app.display()))?;
    files.push(dest_app);

    if let Some(help) = help {
        let dest_help = sys.join(HELP);
        fs::copy(&help, &dest_help)
            .with_context(|| format!("copio {} in {}", help.display(), dest_help.display()))?;
        files.push(dest_help);
    }

    if let Some(sample) = find_package_sample(package) {
        let dest = target.join(SAMPLE);
        fs::copy(&sample, &dest)
            .with_context(|| format!("copio {} in {}", sample.display(), dest.display()))?;
        files.push(dest);
    }

    let readme = target.join(README);
    fs::write(&readme, readme_text(target))
        .with_context(|| format!("scrivo {}", readme.display()))?;
    files.push(readme);

    let uninstaller = installed_uninstaller(target);
    let same_file = setup_exe
        .file_name()
        .zip(uninstaller.file_name())
        .map(|(a, b)| a.eq_ignore_ascii_case(b))
        .unwrap_or(false)
        && setup_exe
            .parent()
            .and_then(|p| fs::canonicalize(p).ok())
            .zip(fs::canonicalize(target).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
    if !same_file {
        fs::copy(setup_exe, &uninstaller).with_context(|| {
            format!(
                "copio {} in {}",
                setup_exe.display(),
                uninstaller.display()
            )
        })?;
        files.push(uninstaller);
    }

    let bytes = size_of(target);
    Ok(Installed { files, bytes })
}

/// La cartella contiene un'installazione della replica? Serve a non cancellare
/// per sbaglio una cartella qualunque quando si disinstalla: vale il programma
/// in `System\` oppure il nostro `leggimi.txt`, non il nome del disinstallatore.
pub fn is_install_dir(dir: &Path) -> bool {
    if installed_exe(dir).is_file() {
        return true;
    }
    fs::read_to_string(dir.join(README))
        .map(|text| text.starts_with(README_MARKER))
        .unwrap_or(false)
}

/// Toglie tutto il contenuto dell'installazione e, se `keep` è `None`, anche la
/// cartella. `keep` è il programma in esecuzione quando a disinstallare è il
/// `Disinstalla.exe` installato: quel file resta finché il processo è vivo.
///
/// Restituisce i percorsi rimossi, nell'ordine in cui sono stati tolti.
pub fn remove_from(target: &Path, keep: Option<&Path>) -> Result<Vec<PathBuf>> {
    if !is_install_dir(target) {
        bail!(
            "{} non è un'installazione di Microsoft Money 2000",
            target.display()
        );
    }
    let keep = keep.and_then(|path| fs::canonicalize(path).ok());
    let entries = fs::read_dir(target)
        .with_context(|| format!("leggo la cartella {}", target.display()))?;
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry?.path());
    }
    paths.sort();

    let mut removed = Vec::new();
    for path in paths {
        if let Some(keep) = &keep {
            if fs::canonicalize(&path).map(|p| p == *keep).unwrap_or(false) {
                continue;
            }
        }
        if path.is_dir() {
            fs::remove_dir_all(&path)
                .with_context(|| format!("rimuovo la cartella {}", path.display()))?;
        } else {
            fs::remove_file(&path).with_context(|| format!("rimuovo {}", path.display()))?;
        }
        removed.push(path);
    }
    if keep.is_none() {
        fs::remove_dir(target)
            .with_context(|| format!("rimuovo la cartella {}", target.display()))?;
    }
    Ok(removed)
}

/// Dimensione in byte di un albero di file (per `EstimatedSize`).
pub fn size_of(dir: &Path) -> u64 {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return 0,
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        total += match entry.metadata() {
            Ok(meta) if meta.is_dir() => size_of(&path),
            Ok(meta) => meta.len(),
            Err(_) => 0,
        };
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "money_install_{}_{}",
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
            fs::write(package.join(APP_EXE), b"programma finto").expect("programma");
        }
        fs::write(package.join(SAMPLE), b"archivio finto").expect("archivio");
        fs::write(package.join(HELP), b"guida finta").expect("guida");
        fs::write(package.join("Setup.exe"), b"installer finto").expect("setup");
        package
    }

    #[test]
    fn nomi_come_nell_originale() {
        let dir = Path::new(r"C:\Money2000");
        assert_eq!(installed_exe(dir), dir.join("System").join("MSMONEY.EXE"));
        assert_eq!(installed_uninstaller(dir), dir.join("Disinstalla.exe"));
    }

    #[test]
    fn installa_programma_archivio_legimi_e_disinstallatore() {
        let root = TempDir::new("completa");
        let package = package(root.path(), true);
        let target = root.path().join("installato");

        let installed = install_into(&package, &package.join("Setup.exe"), &target).expect("installo");

        assert_eq!(installed.files.len(), 5);
        assert!(installed.bytes > 0);
        assert_eq!(
            fs::read(installed_exe(&target)).expect("programma"),
            b"programma finto"
        );
        assert_eq!(
            fs::read(target.join(SAMPLE)).expect("archivio"),
            b"archivio finto"
        );
        assert_eq!(
            fs::read(system_dir(&target).join(HELP)).expect("guida"),
            b"guida finta"
        );
        assert_eq!(
            fs::read(installed_uninstaller(&target)).expect("disinstallatore"),
            b"installer finto"
        );
        let readme = fs::read_to_string(target.join(README)).expect("leggimi");
        assert!(readme.contains(&target.display().to_string()));
        assert!(readme.contains("non viene cancellato"));
        assert!(is_install_dir(&target));
    }

    #[test]
    fn pacchetto_senza_programma_non_scrive_niente() {
        let root = TempDir::new("incompleto");
        let package = package(root.path(), false);
        let target = root.path().join("installato");

        let err = install_into(&package, &package.join("Setup.exe"), &target)
            .err()
            .expect("deve fallire");
        assert!(err.to_string().contains("MSMONEY.EXE"), "errore: {err}");
        assert!(!target.exists(), "non deve restare una cartella a metà");
    }

    #[test]
    fn reinstallazione_sostituisce_i_file() {
        let root = TempDir::new("reinstalla");
        let package = package(root.path(), true);
        let target = root.path().join("installato");
        install_into(&package, &package.join("Setup.exe"), &target).expect("prima");
        fs::write(package.join(APP_EXE), b"programma nuovo").expect("nuovo programma");

        install_into(&package, &package.join("Setup.exe"), &target).expect("seconda");
        assert_eq!(
            fs::read(installed_exe(&target)).expect("programma"),
            b"programma nuovo"
        );
    }

    #[test]
    fn disinstalla_toglie_tutto_e_la_cartella() {
        let root = TempDir::new("rimozione");
        let package = package(root.path(), true);
        let target = root.path().join("installato");
        install_into(&package, &package.join("Setup.exe"), &target).expect("installo");

        let removed = remove_from(&target, None).expect("disinstallo");
        // Le voci sono quelle della radice: `System` è una sola, anche se
        // dentro ha programma e guida.
        assert_eq!(removed.len(), 4, "voci rimosse: {removed:?}");
        assert!(!target.exists());
    }

    #[test]
    fn disinstalla_conserva_il_programma_in_esecuzione() {
        let root = TempDir::new("conserva");
        let package = package(root.path(), true);
        let target = root.path().join("installato");
        install_into(&package, &package.join("Setup.exe"), &target).expect("installo");
        let running = installed_uninstaller(&target);

        let removed = remove_from(&target, Some(&running)).expect("disinstallo");
        assert!(target.is_dir());
        assert!(running.is_file());
        assert!(!target.join("System").exists());
        assert!(!target.join(SAMPLE).exists());
        assert!(removed.iter().any(|p| p.ends_with("System")));
    }

    #[test]
    fn rifiuta_una_cartella_che_non_e_un_installazione() {
        let root = TempDir::new("estranea");
        let target = root.path().join("documenti");
        fs::create_dir_all(&target).expect("cartella");
        fs::write(target.join("importante.txt"), b"non toccare").expect("file");
        // `Disinstalla.exe` è un nome comune: da solo non fa di una cartella
        // un'installazione della replica.
        fs::write(target.join(UNINSTALL_EXE), b"altro programma").expect("disinstallatore altrui");

        assert!(!is_install_dir(&target));
        let err = remove_from(&target, None).err().expect("deve rifiutare");
        assert!(err.to_string().contains("non è un'installazione"));
        assert!(target.join("importante.txt").is_file());
        assert!(target.join(UNINSTALL_EXE).is_file());
    }

    /// Un Setup.exe con la coda che scrive `tools/make_installer.py`.
    fn embedded_exe(root: &Path, files: &[(&str, &[u8])]) -> PathBuf {
        let mut payload = Vec::new();
        for (name, data) in files {
            payload.extend_from_slice(&(name.len() as u32).to_le_bytes());
            payload.extend_from_slice(name.as_bytes());
            payload.extend_from_slice(&(data.len() as u64).to_le_bytes());
            payload.extend_from_slice(data);
        }
        let mut exe = b"setup finto".to_vec();
        let offset = exe.len();
        exe.extend_from_slice(&payload);
        exe.extend_from_slice(&(offset as u64).to_le_bytes());
        exe.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        exe.extend_from_slice(PAYLOAD_MAGIC);
        let path = root.join("Setup-unico.exe");
        fs::write(&path, exe).expect("scrivo l'eseguibile");
        path
    }

    /// Un `MSMONEY.EXE` con la guida in coda, come la scrive
    /// `tools/embed_help.py`.
    fn embedded_help_exe(root: &Path, chm: &[u8]) -> PathBuf {
        let mut exe = b"programma finto".to_vec();
        let offset = exe.len();
        exe.extend_from_slice(chm);
        exe.extend_from_slice(&(offset as u64).to_le_bytes());
        exe.extend_from_slice(&(chm.len() as u64).to_le_bytes());
        exe.extend_from_slice(HELP_MAGIC);
        let path = root.join("MSMONEY-incorporato.exe");
        fs::write(&path, exe).expect("scrivo l'eseguibile");
        path
    }

    #[test]
    fn legge_la_guida_incorporata_in_coda() {
        let root = TempDir::new("guida_incorporata");
        let exe = embedded_help_exe(root.path(), b"chm vero");

        assert_eq!(embedded_help(&exe), Some(b"chm vero".to_vec()));
        // La coda della guida non è un pacchetto di installazione.
        assert!(embedded_payload(&exe).is_none());
    }

    #[test]
    fn senza_firma_non_c_e_la_guida() {
        let root = TempDir::new("guida_assente");
        let exe = root.path().join("MSMONEY.EXE");
        fs::write(&exe, b"programma senza guida").expect("scrivo");

        assert!(embedded_help(&exe).is_none());
    }

    #[test]
    fn la_guida_non_serve_nel_pacchetto() {
        let root = TempDir::new("senza_chm");
        let package = package(root.path(), true);
        fs::remove_file(package.join(HELP)).expect("tolgo la guida");
        let target = root.path().join("installato");

        let installed = install_into(&package, &package.join("Setup.exe"), &target)
            .expect("installo senza CHM");
        assert_eq!(installed.files.len(), 4, "file: {:?}", installed.files);
        assert!(!system_dir(&target).join(HELP).exists());
        let readme = fs::read_to_string(target.join(README)).expect("leggimi");
        assert!(readme.contains("incorporata"));
    }

    #[test]
    fn legge_i_file_incorporati_in_coda() {
        let root = TempDir::new("incorporato");
        let exe = embedded_exe(
            root.path(),
            &[(APP_EXE, b"programma"), (SAMPLE, b"archivio")],
        );

        let files = embedded_payload(&exe).expect("payload");
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].name, APP_EXE);
        assert_eq!(files[0].data, b"programma");
        assert_eq!(files[1].name, SAMPLE);
        assert_eq!(files[1].data, b"archivio");
    }

    #[test]
    fn senza_firma_in_coda_non_c_e_un_pacchetto() {
        let root = TempDir::new("senza_coda");
        let exe = root.path().join("Setup.exe");
        fs::write(&exe, b"setup senza payload").expect("scrivo");

        assert!(embedded_payload(&exe).is_none());
    }

    #[test]
    fn scrive_i_file_incorporati_nella_cartella_temporanea() {
        let root = TempDir::new("estrai");
        let files = vec![EmbeddedFile {
            name: APP_EXE.into(),
            data: b"programma".to_vec(),
        }];
        let dir = root.path().join("estratto");

        let paths = unpack_payload(&files, &dir).expect("estraggo");
        assert_eq!(paths, vec![dir.join(APP_EXE)]);
        assert_eq!(fs::read(&paths[0]).expect("programma"), b"programma");
    }

    #[test]
    fn un_nome_con_percorso_resta_nella_cartella() {
        let root = TempDir::new("traversale");
        let files = vec![EmbeddedFile {
            name: "../fuori.exe".into(),
            data: b"x".to_vec(),
        }];
        let dir = root.path().join("estratto");

        let paths = unpack_payload(&files, &dir).expect("estraggo");
        assert_eq!(paths, vec![dir.join("fuori.exe")]);
        assert!(!root.path().join("fuori.exe").exists());
    }
}
