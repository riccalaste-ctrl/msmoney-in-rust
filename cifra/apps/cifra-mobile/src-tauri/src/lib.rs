//! Libreria dell'app Cifra Mobile.
//!
//! Su Android e iOS Tauri chiama questa `run()`; su desktop la usa il binario.

pub mod commands;

use commands::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let base = app
                .path()
                .app_data_dir()
                .map_err(|error| format!("cartella dati non disponibile: {error}"))?;
            let shared = base.join("shared");
            std::fs::create_dir_all(&shared)?;
            app.manage(AppState::new(base, shared));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::vault_exists,
            commands::vault_status,
            commands::create_vault,
            commands::unlock_vault,
            commands::lock_vault,
            commands::capture_public_key,
            commands::enqueue_event,
            commands::pending_events,
            commands::ack_event,
            commands::parse_text,
            commands::vault_path,
        ])
        .run(tauri::generate_context!())
        .expect("avvio di Cifra Mobile non riuscito");
}
