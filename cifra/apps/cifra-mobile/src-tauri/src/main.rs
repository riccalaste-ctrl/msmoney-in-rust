//! Avvio del guscio mobile da riga di comando (prova locale su host).
//! Su Android/iOS l'avvio passa da `cifra_mobile::run()` come libreria.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cifra_mobile::run();
}
