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
//!
//! Il guscio è Win32: fuori da Windows il binario resta compilabile per la
//! suite, ma non apre nessuna finestra.

#[cfg(windows)]
#[path = "shell_native/windows.rs"]
mod windows;

#[cfg(windows)]
fn main() {
    windows::main()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("MSMONEY.EXE è il guscio Win32 di Microsoft Money 2000.");
    std::process::exit(1);
}
