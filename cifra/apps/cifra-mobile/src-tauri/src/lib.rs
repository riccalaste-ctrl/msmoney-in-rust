//! Libreria dell'app Cifra Mobile.
//!
//! Su Android e iOS Tauri chiama questa `run()`; su desktop la usa il binario.

pub mod commands;

use commands::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_biometry::init())
        // Il lettore QR usa la fotocamera solo su richiesta esplicita
        // dell'utente (pulsante «Inquadra il QR»): nessun altro permesso.
        .on_permission_request(|_, kind| match kind {
            tauri::webview::PermissionKind::Camera => tauri::webview::PermissionResponse::Allow,
            _ => tauri::webview::PermissionResponse::Default,
        })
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
            commands::verify_vault_password,
            commands::lock_vault,
            commands::capture_public_key,
            commands::enqueue_event,
            commands::pending_events,
            commands::ack_event,
            commands::parse_text,
            commands::vault_path,
            commands::ledger_accounts,
            commands::ledger_account_add,
            commands::ledger_account_rename,
            commands::ledger_account_delete,
            commands::ledger_categories,
            commands::ledger_category_add,
            commands::ledger_category_delete,
            commands::ledger_month,
            commands::ledger_search,
            commands::ledger_transactions,
            commands::ledger_transaction_add,
            commands::ledger_transaction_import,
            commands::ledger_transaction_update,
            commands::ledger_transaction_delete,
            commands::ledger_summary,
            commands::ledger_trend,
            commands::ledger_budgets,
            commands::ledger_budget_set,
            commands::analytics_fire,
            commands::analytics_montecarlo,
            commands::analytics_bond_ladder,
            commands::analytics_mortgage,
            commands::analytics_growth,
            commands::analytics_pension,
            commands::analytics_lifeline,
            commands::analytics_scenario,
            commands::analytics_decumulation,
            commands::analytics_disposal,
            commands::analytics_taxes,
            commands::analytics_property,
            commands::analytics_vehicles,
            commands::analytics_credits,
            commands::analytics_portfolio,
            commands::analytics_returns,
            commands::analytics_salary,
            commands::analytics_rentbuy,
            commands::analytics_dti,
            commands::analytics_payoff,
            commands::analytics_coverage,
            commands::analytics_mifid,
            commands::analytics_backtest,
            commands::analytics_currency,
            commands::analytics_debt,
            commands::investments_accounts,
            commands::investments_overview,
            commands::investments_operations,
            commands::investments_lots,
            commands::investments_allocation,
            commands::investments_rebalance,
            commands::investments_targets_set,
            commands::investments_performance,
            commands::investments_realized,
            commands::investments_annual_tax,
            commands::investments_sell_today,
            commands::investments_security_add,
            commands::investments_price_add,
            commands::investments_operation_add,
            commands::investments_security_account_add,
            commands::widget_snapshot,
            commands::widget_accounts,
            commands::widget_selection,
            commands::widget_selection_set,
            commands::scriptable_status,
            commands::scriptable_set_level,
            commands::scriptable_rotate_token,
            commands::quotes_consent,
            commands::quotes_consent_set,
            commands::quotes_refresh,
            commands::transfer_export,
            commands::transfer_prepare,
            commands::transfer_confirm,
            commands::transfer_cancel,
            commands::sync_start,
            commands::sync_status,
            commands::sync_cancel,
            commands::sync_prepare,
            commands::vault_documents,
            commands::vault_document_download,
        ])
        .run(tauri::generate_context!())
        .expect("avvio di Cifra Mobile non riuscito");
}
