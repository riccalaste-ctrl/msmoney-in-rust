//! text_metrics — larghezza del testo in GDI, per scegliere il font giusto.
//!
//! Uso: text_metrics "testo" [altro testo…]
//! Stampa, per ogni altezza da 9 a 24 px, la larghezza in pixel di ogni stringa.

#[cfg(windows)]
#[path = "text_metrics/windows.rs"]
mod windows;

#[cfg(windows)]
fn main() {
    windows::main()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Le misure di testo usano GDI: servono Windows.");
    std::process::exit(1);
}
