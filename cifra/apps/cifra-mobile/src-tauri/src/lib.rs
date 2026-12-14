//! Libreria dell'app Cifra Mobile.
//!
//! Su Android e iOS Tauri chiama questa `run()`; su desktop la usa il binario.

pub mod commands;

/// Ponte verso WidgetKit: percorso del gruppo condiviso e ricarica delle
/// timeline. Le funzioni C stanno in `WidgetBridge.swift`, compilato nel
/// target dell'app. Il core mobile ha `forbid(unsafe_code)`, quindi il ponte
/// vive qui.
#[cfg(target_os = "ios")]
pub mod ios_widgets {
    use std::ffi::CStr;
    use std::os::raw::c_char;
    use std::path::PathBuf;

    extern "C" {
        fn cifra_widget_group_path() -> *const c_char;
        fn cifra_widgets_reload();
    }

    pub fn group_dir() -> Option<PathBuf> {
        let pointer = unsafe { cifra_widget_group_path() };
        if pointer.is_null() {
            return None;
        }
        let text = unsafe { CStr::from_ptr(pointer) }.to_str().ok()?;
        Some(PathBuf::from(text))
    }

    pub fn reload() {
        unsafe { cifra_widgets_reload() }
    }

    /// Indica al core dove scrivere lo snapshot condiviso.
    pub fn install() {
        if let Some(dir) = group_dir() {
            std::env::set_var("CIFRA_WIDGET_DIR", dir);
        }
    }
}

use commands::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "ios")]
            ios_widgets::install();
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
            commands::transfer_import,
            commands::sync_start,
            commands::sync_status,
            commands::sync_cancel,
            commands::sync_pull,
        ])
        .run(tauri::generate_context!())
        .expect("avvio di Cifra Mobile non riuscito");
}
