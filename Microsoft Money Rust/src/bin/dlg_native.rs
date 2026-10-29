//! dlg_native — apre una finestra del catalogo come dialogo Win32 vero.
//!
//! Il lavoro vero sta in `ui::native_dlg`: qui c'è solo la riga di comando e
//! la stampa della geometria, che serve a misurare la conversione DLU→pixel
//! senza passare dalla GUI.
//!
//! Uso: dlg_native <modulo:id>     es. dlg_native mnyagent:136
//!      dlg_native --list          elenco dei titoli del catalogo

#![cfg(windows)]

use microsoft_money_rust::ui::{dialogs_catalog, native_dlg};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--list" {
        for entry in dialogs_catalog::title_index() {
            println!("{}  ({})", entry.title, entry.templates.len());
        }
        return;
    }

    let key = &args[0];
    let (module, id) = key.split_once(':').unwrap_or(("mnyob99", key.as_str()));
    let id: i64 = id.parse().expect("id numerico: modulo:id");
    let template = dialogs_catalog::templates()
        .iter()
        .find(|t| t.id == id && t.module == module)
        .unwrap_or_else(|| panic!("template {module}:{id} assente"));

    let hwnd = native_dlg::open(template).unwrap_or_else(|err| {
        eprintln!("apertura fallita: {err}");
        std::process::exit(1);
    });
    println!(
        "{module}:{id} \"{}\" — {}x{} DLU, {} controlli, handle {hwnd}",
        template.title,
        template.w,
        template.h,
        template.controls.len()
    );
    for (cid, class, x, y, w, h) in native_dlg::geometry(hwnd, template) {
        println!("  id {cid:<5} {class:<18} x={x:<4} y={y:<4} {w:<4}x{h:<4}");
    }
    native_dlg::pump_until_closed(hwnd);
}
