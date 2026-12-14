//! Snapshot per i widget di sistema.
//!
//! Il widget non apre il vault: legge un file con i soli numeri che gli
//! servono (saldi, valore del portafoglio, pesi, andamento breve). Lo scrive
//! l'app quando i dati cambiano, con scrittura atomica: il widget non vede mai
//! un file a metà.
//!
//! Liquidità: la somma considera **tutti** i conti, anche quelli che l'utente
//! non ha scelto di mostrare. La scelta (al massimo quattro conti) è salvata
//! nei meta dell'archivio, così vale su iOS e Android con lo stesso codice.

use crate::ledger;
use chrono::{NaiveDate, Utc};
use cifra_api::{Api, PortfolioRegisterRequest};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Chiave dei meta che conserva i conti scelti per il widget piccolo.
pub const SELECTION_KEY: &str = "mobile.widget.accounts";
/// Versione dello snapshot: il widget rifiuta una versione che non conosce.
pub const SNAPSHOT_VERSION: u32 = 1;
/// Conti mostrati quando l'utente non ha ancora scelto.
pub const DEFAULT_SELECTED: usize = 3;
/// Massimo numero di conti scelti a mano.
pub const MAX_SELECTED: usize = 4;
/// Punti della serie breve mostrata nel widget grande.
pub const SERIES_POINTS: u32 = 6;

/// Un conto con la sua liquidità.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetAccount {
    pub id: String,
    pub name: String,
    pub balance_minor: i64,
    /// Importo già formattato: il widget nativo non fa conti.
    pub balance_text: String,
}

/// Una posizione con peso, per il widget di composizione.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetHolding {
    pub name: String,
    pub kind: String,
    pub value_minor: i64,
    /// Peso sul totale, decimale grezzo da 0 a 1.
    pub weight: String,
}

/// Un punto della serie breve del portafoglio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetPoint {
    pub date: String,
    pub value_minor: i64,
}

/// Il portafoglio come lo vede un widget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetPortfolio {
    pub value_minor: i64,
    pub value_text: String,
    pub cost_minor: i64,
    pub gain_minor: i64,
    pub gain_text: String,
    /// Variazione sul costo, in percentuale con il segno.
    pub gain_pct: String,
    pub holdings: Vec<WidgetHolding>,
    pub series: Vec<WidgetPoint>,
    pub empty: bool,
}

/// Tutto ciò che serve ai widget, in un solo file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetSnapshot {
    pub version: u32,
    pub generated_at: String,
    pub as_of: String,
    pub currency: String,
    /// Somma di tutti i conti in valuta base.
    pub liquidity_total_minor: i64,
    pub liquidity_total_text: String,
    /// Conti mostrati: gli scelti, oppure i più capienti per default.
    pub accounts: Vec<WidgetAccount>,
    pub selected: Vec<String>,
    pub portfolio: WidgetPortfolio,
}

/// Importo in euro con la virgola e il separatore delle migliaia.
pub(crate) fn money_text(minor: i64) -> String {
    let sign = if minor < 0 { "-" } else { "" };
    let abs = minor.unsigned_abs();
    let units = (abs / 100).to_string();
    let cents = abs % 100;
    let mut grouped = String::new();
    for (index, ch) in units.chars().enumerate() {
        if index > 0 && (units.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("{sign}{grouped},{cents:02} €")
}

/// Variazione in percentuale sul costo.
fn pct_text(gain_minor: i64, cost_minor: i64) -> String {
    if cost_minor <= 0 {
        return "0,0%".to_string();
    }
    let value = rust_decimal::Decimal::from(gain_minor) * rust_decimal::Decimal::from(100)
        / rust_decimal::Decimal::from(cost_minor);
    let mut rounded = value.round_dp(1);
    rounded.rescale(1);
    let text = rounded.to_string().replace('.', ",");
    if rounded > rust_decimal::Decimal::ZERO {
        format!("+{text}%")
    } else {
        format!("{text}%")
    }
}

/// Conti di liquidità con il saldo: servono al selettore del widget.
pub fn accounts(api: &Api) -> Result<Vec<WidgetAccount>, String> {
    liquidity_accounts(api)
}

fn liquidity_accounts(api: &Api) -> Result<Vec<WidgetAccount>, String> {
    Ok(ledger::accounts(api.store())
        .map_err(|error| error.to_string())?
        .into_iter()
        // Il conto titoli non è liquidità: il suo valore sta nel portafoglio.
        .filter(|account| account.kind != "security_holding")
        .map(|account| WidgetAccount {
            balance_text: money_text(account.balance_minor),
            id: account.id,
            name: account.name,
            balance_minor: account.balance_minor,
        })
        .collect())
}

/// Conti scelti dall'utente; vuoto se non ha ancora scelto.
pub fn selection(api: &Api) -> Vec<String> {
    api.store()
        .meta_get(SELECTION_KEY)
        .ok()
        .flatten()
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Conti più capienti: la scelta predefinita quando non c'è una scelta.
pub fn default_selection(api: &Api) -> Result<Vec<String>, String> {
    let mut accounts = liquidity_accounts(api)?;
    accounts.sort_by_key(|account| std::cmp::Reverse(account.balance_minor));
    Ok(accounts
        .into_iter()
        .filter(|account| account.balance_minor > 0)
        .take(DEFAULT_SELECTED)
        .map(|account| account.id)
        .collect())
}

/// Salva la scelta. Identificativi sconosciuti sono un errore, non un silenzio.
pub fn selection_set(api: &Api, ids: &[String]) -> Result<Vec<String>, String> {
    let known = liquidity_accounts(api)?;
    let mut clean: Vec<String> = Vec::new();
    for id in ids {
        let id = id.trim();
        if id.is_empty() || clean.iter().any(|item| item == id) {
            continue;
        }
        if !known.iter().any(|account| account.id == id) {
            return Err(format!("conto sconosciuto: {id}"));
        }
        clean.push(id.to_string());
        if clean.len() == MAX_SELECTED {
            break;
        }
    }
    api.store()
        .meta_set(SELECTION_KEY, &clean.join(","))
        .map_err(|error| error.to_string())?;
    Ok(clean)
}

fn register(api: &Api, as_of: NaiveDate) -> Result<cifra_api::PortfolioRegisterDto, String> {
    let request = PortfolioRegisterRequest {
        as_of: as_of.format("%Y-%m-%d").to_string(),
        account_id: None,
        kind: None,
        currency: None,
    };
    api.portfolio_register(&request)
        .map_err(|error| error.to_string())
}

/// Snapshot completo alla data.
pub fn snapshot(api: &Api, as_of: NaiveDate) -> Result<WidgetSnapshot, String> {
    let accounts = liquidity_accounts(api)?;
    let total: i64 = accounts.iter().map(|account| account.balance_minor).sum();
    let selected = {
        let saved = selection(api);
        if saved.is_empty() {
            default_selection(api)?
        } else {
            saved
        }
    };
    let shown: Vec<WidgetAccount> = selected
        .iter()
        .filter_map(|id| accounts.iter().find(|account| &account.id == id).cloned())
        .collect();

    let report = register(api, as_of)?;
    let holdings = report
        .lines
        .iter()
        .take(6)
        .map(|line| WidgetHolding {
            name: line.name.clone(),
            kind: line.kind_label.clone(),
            value_minor: line.market_value.minor,
            weight: line.weight.clone(),
        })
        .collect();

    let mut series: Vec<WidgetPoint> = Vec::new();
    for step in (0..SERIES_POINTS).rev() {
        let day = as_of - chrono::Duration::days(i64::from(step) * 7);
        let value = register(api, day)?.total_value.minor;
        series.push(WidgetPoint {
            date: day.format("%Y-%m-%d").to_string(),
            value_minor: value,
        });
    }

    let portfolio = WidgetPortfolio {
        value_minor: report.total_value.minor,
        value_text: money_text(report.total_value.minor),
        cost_minor: report.total_cost.minor,
        gain_minor: report.unrealized_gain.minor,
        gain_text: money_text(report.unrealized_gain.minor),
        gain_pct: pct_text(report.unrealized_gain.minor, report.total_cost.minor),
        holdings,
        series,
        empty: report.empty.is_some(),
    };

    Ok(WidgetSnapshot {
        version: SNAPSHOT_VERSION,
        generated_at: Utc::now().to_rfc3339(),
        as_of: as_of.format("%Y-%m-%d").to_string(),
        currency: report.base.clone(),
        liquidity_total_minor: total,
        liquidity_total_text: money_text(total),
        accounts: shown,
        selected,
        portfolio,
    })
}

/// File letto dai widget.
pub fn snapshot_path(dir: &Path) -> std::path::PathBuf {
    dir.join("widget").join("snapshot.json")
}

/// Cartella in cui scrivere lo snapshot.
///
/// Serve ai widget Android, che leggono il file dalla cartella privata
/// dell'app. Su iOS il file non serve: Scriptable legge il server locale di
/// `crate::scriptable` mentre l'archivio è aperto.
pub fn base_dir(app_dir: &Path) -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("CIFRA_WIDGET_DIR") {
        return std::path::PathBuf::from(dir);
    }
    #[cfg(target_os = "ios")]
    if let Some(dir) = ios_bridge::group_dir() {
        return dir;
    }
    app_dir.to_path_buf()
}

/// Ponte verso l'app iOS: percorso del contenitore condiviso e ricarica delle
/// timeline di WidgetKit. Le funzioni sono in `WidgetBridge.swift`, compilato
/// nel target dell'app.
#[cfg(target_os = "ios")]
mod ios_bridge {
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
}

/// Scrittura atomica: file temporaneo e rinomina nello stesso folder.
pub fn write(path: &Path, snapshot: &WidgetSnapshot) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let json = serde_json::to_vec_pretty(snapshot).map_err(|error| error.to_string())?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, &json).map_err(|error| error.to_string())?;
    std::fs::rename(&temp, path).map_err(|error| error.to_string())
}

/// Scrive lo snapshot nella cartella dell'app (o del gruppo condiviso iOS).
pub fn write_in(dir: &Path, api: &Api, as_of: NaiveDate) -> Result<WidgetSnapshot, String> {
    let snapshot = snapshot(api, as_of)?;
    write(&snapshot_path(dir), &snapshot)?;
    // iOS: ogni scrittura riallinea subito le timeline dei widget.
    #[cfg(target_os = "ios")]
    ios_bridge::reload();
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MobileVault;
    use tempfile::tempdir;

    fn new_vault() -> (tempfile::TempDir, MobileVault) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("cifra.cifra");
        let (mut vault, _recovery) = MobileVault::create(&path, "password123").unwrap();
        ledger::ensure_defaults(vault.store_mut()).unwrap();
        (dir, vault)
    }

    fn accounts(vault: &mut MobileVault) {
        ledger::add_account(vault.store_mut(), "Conto piccolo", 50_000).unwrap();
        ledger::add_account(vault.store_mut(), "Conto grande", 900_000).unwrap();
        ledger::add_account(vault.store_mut(), "Conto medio", 300_000).unwrap();
        ledger::add_account(vault.store_mut(), "Conto quarto", 10_000).unwrap();
    }

    #[test]
    fn la_liquidita_somma_tutti_i_conti_e_mostra_i_tre_piu_capienti() {
        let (_dir, mut vault) = new_vault();
        accounts(&mut vault);
        let as_of = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let snapshot = snapshot(vault.api(), as_of).unwrap();

        assert_eq!(snapshot.version, SNAPSHOT_VERSION);
        // Tutti i conti, anche quello che il widget non mostra.
        assert_eq!(snapshot.liquidity_total_minor, 1_260_000);
        assert_eq!(snapshot.liquidity_total_text, "12.600,00 €");
        assert_eq!(snapshot.accounts.len(), DEFAULT_SELECTED);
        assert_eq!(snapshot.accounts[0].name, "Conto grande");
        assert_eq!(snapshot.accounts[1].name, "Conto medio");
        assert_eq!(snapshot.accounts[2].name, "Conto piccolo");
        assert!(snapshot.portfolio.empty);
    }

    #[test]
    fn una_spesa_cambia_subito_la_liquidita_dello_snapshot() {
        let (_dir, mut vault) = new_vault();
        accounts(&mut vault);
        let as_of = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let before = snapshot(vault.api(), as_of).unwrap();
        let category = vault.store().categories().unwrap()[0].id.to_string();
        let input = crate::ledger::TransactionInput {
            date: as_of.to_string(),
            amount_minor: 12_500,
            account_id: before.accounts[0].id.clone(),
            category_id: Some(category),
            merchant: Some("Test".to_string()),
            memo: None,
            kind: "expense".to_string(),
            transfer_account_id: None,
        };
        ledger::add_transaction(vault.store_mut(), &input).unwrap();
        let after = snapshot(vault.api(), as_of).unwrap();
        assert_eq!(
            after.liquidity_total_minor,
            before.liquidity_total_minor - 12_500
        );
    }

    #[test]
    fn la_scelta_resta_salvata_e_rifiuta_un_conto_sconosciuto() {
        let (_dir, mut vault) = new_vault();
        accounts(&mut vault);
        let ids: Vec<String> = ledger::accounts(vault.api().store())
            .unwrap()
            .into_iter()
            .filter(|account| account.name == "Conto quarto")
            .map(|account| account.id)
            .collect();
        assert_eq!(selection_set(vault.api(), &ids).unwrap(), ids);

        let as_of = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let snapshot = snapshot(vault.api(), as_of).unwrap();
        assert_eq!(snapshot.accounts.len(), 1);
        assert_eq!(snapshot.accounts[0].name, "Conto quarto");
        // Il totale non cambia: il widget somma sempre tutto.
        assert_eq!(snapshot.liquidity_total_minor, 1_260_000);

        let wrong = selection_set(vault.api(), &["non-un-uuid".to_string()]);
        assert!(wrong.is_err());
    }

    #[test]
    fn lo_snapshot_si_scrive_con_rinomina_e_contiene_i_pesi() {
        let (dir, mut vault) = new_vault();
        accounts(&mut vault);
        let as_of = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let written = write_in(dir.path(), vault.api(), as_of).unwrap();
        let path = snapshot_path(dir.path());
        assert!(path.exists());
        let raw = std::fs::read_to_string(&path).unwrap();
        let read: WidgetSnapshot = serde_json::from_str(&raw).unwrap();
        assert_eq!(read, written);
        assert_eq!(read.as_of, "2026-03-01");
        assert!(read.portfolio.series.len() as u32 == SERIES_POINTS);
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn gli_importi_hanno_virgola_punto_e_segno() {
        assert_eq!(money_text(0), "0,00 €");
        assert_eq!(money_text(123_456), "1.234,56 €");
        assert_eq!(money_text(-2_000_000), "-20.000,00 €");
        assert_eq!(pct_text(20_000, 100_000), "+20,0%");
        assert_eq!(pct_text(-5_000, 100_000), "-5,0%");
        assert_eq!(pct_text(1_000, 0), "0,0%");
    }
}
