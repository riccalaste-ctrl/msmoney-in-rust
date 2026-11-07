//! setup — installa, reinstalla e disinstalla Microsoft Money 2000 Rust.
//!
//! L'installazione è un fatto di Windows: `reg.exe`, PowerShell, il menu Start.
//! Su Linux non c'è nulla da installare, ma il binario deve restare
//! compilabile perché la suite costruisce tutti i target su entrambi i sistemi.

#[cfg(windows)]
#[path = "setup/windows.rs"]
mod windows;

#[cfg(windows)]
#[path = "setup/window.rs"]
mod window;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    windows::main()
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("Setup.exe è il programma di installazione di Windows.");
    std::process::ExitCode::FAILURE
}
