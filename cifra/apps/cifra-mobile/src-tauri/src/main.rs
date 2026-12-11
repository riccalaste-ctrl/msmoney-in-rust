//! Binario dell'app Cifra Mobile (desktop di verifica e mobile).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cifra_mobile_lib::run();
}
