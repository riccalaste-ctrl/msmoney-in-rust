//! paths.rs — dove il programma scrive i suoi file.
//!
//! Un solo proprietario delle regole di `%LOCALAPPDATA%` e `%USERPROFILE%`:
//! `storage` e `install` le chiedono qui invece di riscriverle. L'ambiente è
//! un parametro e non `std::env`, così lo stesso codice si prova su Linux
//! simulando un profilo Windows, senza toccare le variabili del processo.

use std::ffi::OsString;
use std::path::PathBuf;

/// Sorgente delle variabili d'ambiente: quella vera in produzione, una mappa
/// nei test.
pub trait Env {
    fn get(&self, key: &str) -> Option<OsString>;
}

/// L'ambiente del processo in esecuzione.
pub struct ProcessEnv;

impl Env for ProcessEnv {
    fn get(&self, key: &str) -> Option<OsString> {
        std::env::var_os(key)
    }
}

/// Nome della cartella dati e della cartella d'installazione.
const DATA_NAME: &str = "Cifra";
const LEGACY_DATA_NAME: &str = "Money2000Rust";

/// Cartella dati: `MONEY2000RUST_HOME` vince su tutto (serve alle prove e a
/// più archivi), poi `%LOCALAPPDATA%\Cifra`, altrimenti la cartella
/// temporanea.
pub fn data_dir_from(env: &dyn Env) -> PathBuf {
    if let Some(home) = env.get("MONEY2000RUST_HOME") {
        if !home.to_string_lossy().trim().is_empty() {
            return PathBuf::from(home);
        }
    }
    let base = env
        .get("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join(DATA_NAME)
}

/// Cartella dati dell'utente.
pub fn data_dir() -> PathBuf {
    let current = data_dir_from(&ProcessEnv);
    if std::env::var_os("MONEY2000RUST_HOME").is_some() {
        return current;
    }
    // Migrazione una tantum: la cartella del vecchio nome viene rinominata
    // solo quando la nuova non esiste ancora.
    if !current.exists() {
        if let Some(base) = current.parent() {
            let legacy = base.join(LEGACY_DATA_NAME);
            if legacy.exists() {
                if std::fs::rename(&legacy, &current).is_err() {
                    return legacy;
                }
            }
        }
    }
    current
}

/// Installazione per utente: `%LOCALAPPDATA%\Programs\Cifra`, con ripiego
/// su `%USERPROFILE%\AppData\Local` quando `LOCALAPPDATA` non c'è.
pub fn install_dir_from(env: &dyn Env) -> PathBuf {
    let base = env
        .get("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            env.get("USERPROFILE")
                .map(|profile| PathBuf::from(profile).join("AppData").join("Local"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("Programs").join(DATA_NAME)
}

/// Cartella di installazione predefinita, per utente.
pub fn install_dir() -> PathBuf {
    install_dir_from(&ProcessEnv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Un profilo Windows finto: le stesse variabili che leggerebbe Windows.
    fn env(pairs: &[(&str, &str)]) -> HashMap<String, OsString> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), OsString::from(value)))
            .collect()
    }

    impl Env for HashMap<String, OsString> {
        fn get(&self, key: &str) -> Option<OsString> {
            self.get(key).cloned()
        }
    }

    const LOCAL: &str = r"C:\Users\Riccardo\AppData\Local";

    #[test]
    fn la_cartella_dati_segue_localappdata() {
        let vars = env(&[("LOCALAPPDATA", LOCAL)]);
        assert_eq!(
            data_dir_from(&vars),
            PathBuf::from(LOCAL).join("Cifra")
        );
    }

    #[test]
    fn money2000rust_home_vince_su_localappdata() {
        let vars = env(&[
            ("LOCALAPPDATA", LOCAL),
            ("MONEY2000RUST_HOME", r"D:\archivi\prova"),
        ]);
        assert_eq!(data_dir_from(&vars), PathBuf::from(r"D:\archivi\prova"));
        // Una variabile vuota non deve rubare la cartella: è come non averla.
        let vars = env(&[("LOCALAPPDATA", LOCAL), ("MONEY2000RUST_HOME", "  ")]);
        assert_eq!(
            data_dir_from(&vars),
            PathBuf::from(LOCAL).join("Cifra")
        );
    }

    #[test]
    fn l_installazione_sta_sotto_programs() {
        let vars = env(&[("LOCALAPPDATA", LOCAL)]);
        assert_eq!(
            install_dir_from(&vars),
            PathBuf::from(LOCAL).join("Programs").join("Cifra")
        );
    }

    #[test]
    fn senza_localappdata_si_usa_il_profilo() {
        let vars = env(&[("USERPROFILE", r"C:\Users\Riccardo")]);
        assert_eq!(
            install_dir_from(&vars),
            PathBuf::from(r"C:\Users\Riccardo")
                .join("AppData")
                .join("Local")
                .join("Programs")
                .join("Cifra")
        );
    }

    #[test]
    fn senza_niente_si_ripiega_sulla_cartella_temporanea() {
        let vars = env(&[]);
        assert_eq!(
            data_dir_from(&vars),
            std::env::temp_dir().join("Cifra")
        );
        assert_eq!(
            install_dir_from(&vars),
            std::env::temp_dir().join("Programs").join("Cifra")
        );
    }
}
