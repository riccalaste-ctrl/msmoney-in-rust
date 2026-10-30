//! dlg_native — apre una finestra del catalogo come dialogo Win32 vero.
//!
//! Il lavoro vero sta in `ui::native_dlg`: qui c'è solo la riga di comando e
//! la stampa della geometria, che serve a misurare la conversione DLU→pixel
//! senza passare dalla GUI.
//!
//! Uso: dlg_native <modulo:id>     es. dlg_native mnyagent:136
//!      dlg_native --list          elenco dei titoli del catalogo

#[cfg(windows)]
#[path = "dlg_native/windows.rs"]
mod windows;

#[cfg(windows)]
fn main() {
    windows::main()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Le finestre del catalogo sono Win32: servono Windows.");
    std::process::exit(1);
}
