//! Investimenti sul telefono: registro operazioni, lotti, allocazione,
//! ribilanciamento, performance, plusvalenze realizzate, report fiscale e
//! simulazione «se vendo oggi».
//!
//! Nessun motore nuovo: le funzioni chiamano `cifra-api`, cioè gli stessi
//! motori che il desktop usa da `Store`. Il telefono non ha una seconda copia
//! di fiscalità o di calcolo lotti.

use crate::MobileError;
/// DTO del desktop, senza conversione: i comandi Tauri li serializzano così.
pub use cifra_api::{
    AllocationReportDto, AnnualTaxDto, LotsRegisterDto, PerformanceReportDto, PortfolioRegisterDto,
    RealizedDto, RebalanceDto, SecurityOperationInput, SecurityOperationsDto, SellSimulatorDto,
};
use cifra_api::{
    AllocationRequest, AnnualTaxRequest, Api, LotsRequest, PerformanceRequest,
    PortfolioRegisterRequest, RealizedRequest, RebalanceRequest, RebalanceTargetInput,
    RebalanceTargetsSetRequest, SecurityOperationsRequest, SellSimulatorRequest,
};
use chrono::NaiveDate;
use cifra_domain::{Account, AccountKind, PricePoint, Security, SecurityId, SecurityKind};
use cifra_money::Currency;
use rust_decimal::Decimal;
use uuid::Uuid;

/// Valori pronti per il webview: i DTO del desktop, senza rimappature a mano.
pub use cifra_api::{
    MoneyDto, RebalanceLineDto, RealizedLineDto, SecurityOperationRowDto, SellLineDto,
};

fn quote_id(value: &str) -> Result<SecurityId, String> {
    Uuid::parse_str(value.trim())
        .map(SecurityId)
        .map_err(|_| "strumento non valido".to_string())
}

fn decimal(value: &str) -> Result<Decimal, String> {
    let text = value.trim().replace(',', ".");
    Decimal::from_str_exact(&text).map_err(|_| format!("numero non valido: {value}"))
}

fn amount_text(minor: i64) -> String {
    Decimal::from_i128_with_scale(minor as i128, 2)
        .to_string()
        .replace(',', ".")
}

fn date_text(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}

/// Registro del portafoglio alla data: posizioni, valore, costo, guadagno.
pub fn overview(
    api: &Api,
    as_of: NaiveDate,
    account_id: Option<&str>,
    kind: Option<&str>,
) -> Result<PortfolioRegisterDto, String> {
    let request = PortfolioRegisterRequest {
        as_of: date_text(as_of),
        account_id: account_id.map(str::to_string),
        kind: kind.map(str::to_string),
        currency: None,
    };
    api.portfolio_register(&request)
        .map_err(|error| error.to_string())
}

/// Operazioni su titoli nel periodo (acquisti, vendite, cedole, commissioni).
pub fn operations(
    api: &Api,
    from: NaiveDate,
    to: NaiveDate,
    kind: Option<&str>,
    security_id: Option<&str>,
) -> Result<SecurityOperationsDto, String> {
    let request = SecurityOperationsRequest {
        from: date_text(from),
        to: date_text(to),
        kind: kind.map(str::to_string),
        account_id: None,
        security_id: security_id.map(str::to_string),
        range: None,
    };
    api.security_operations(&request)
        .map_err(|error| error.to_string())
}

/// Lotti aperti e chiusi con costo e valore di mercato.
pub fn lots(api: &Api, as_of: NaiveDate) -> Result<LotsRegisterDto, String> {
    let request = LotsRequest {
        as_of: date_text(as_of),
        status: None,
        account_id: None,
        security_id: None,
    };
    api.security_lots(&request)
        .map_err(|error| error.to_string())
}

/// Composizione per classe, area, settore ed emittente.
pub fn allocation(api: &Api, as_of: NaiveDate) -> Result<AllocationReportDto, String> {
    let request = AllocationRequest {
        as_of: date_text(as_of),
    };
    api.allocation(&request).map_err(|error| error.to_string())
}

/// Ribilanciamento verso i pesi scelti dall'utente, con versamento.
pub fn rebalance(
    api: &Api,
    as_of: NaiveDate,
    contribution_minor: i64,
) -> Result<RebalanceDto, String> {
    let request = RebalanceRequest {
        as_of: date_text(as_of),
        contribution: amount_text(contribution_minor.max(0)),
    };
    api.rebalance(&request).map_err(|error| error.to_string())
}

/// Salva i pesi target e restituisce subito il ribilanciamento.
pub fn targets_set(
    api: &mut Api,
    as_of: NaiveDate,
    contribution_minor: i64,
    targets: Vec<(String, String)>,
) -> Result<RebalanceDto, String> {
    let targets = targets
        .into_iter()
        .map(|(label, weight)| RebalanceTargetInput {
            label,
            weight: weight.replace(',', "."),
        })
        .collect();
    let request = RebalanceTargetsSetRequest {
        as_of: date_text(as_of),
        contribution: amount_text(contribution_minor.max(0)),
        targets,
    };
    api.rebalance_targets_set(&request)
        .map_err(|error| error.to_string())
}

/// Performance del periodo: TWR, MWR, costi, attribuzione.
pub fn performance(
    api: &Api,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<PerformanceReportDto, String> {
    let request = PerformanceRequest {
        from: date_text(from),
        to: date_text(to),
    };
    api.performance(&request).map_err(|error| error.to_string())
}

/// Plusvalenze e minusvalenze realizzate nell'anno, con le perdite pregresse.
pub fn realized(api: &Api, as_of: NaiveDate) -> Result<RealizedDto, String> {
    let request = RealizedRequest {
        as_of: date_text(as_of),
    };
    api.realized(&request).map_err(|error| error.to_string())
}

/// Report fiscale annuale: redditi, plusvalenze, imposte e bolli.
pub fn annual_tax(api: &Api, as_of: NaiveDate) -> Result<AnnualTaxDto, String> {
    let request = AnnualTaxRequest {
        as_of: date_text(as_of),
    };
    api.annual_tax(&request).map_err(|error| error.to_string())
}

/// «Se vendo oggi»: valori di mercato, imposta e netto dopo le tasse.
pub fn sell_today(api: &Api, as_of: NaiveDate) -> Result<SellSimulatorDto, String> {
    let request = SellSimulatorRequest {
        as_of: date_text(as_of),
    };
    api.sell_simulator(&request)
        .map_err(|error| error.to_string())
}

/// Anagrafica di un nuovo strumento. Restituisce l'identificativo.
pub fn security_add(
    api: &mut Api,
    name: &str,
    kind: &str,
    currency: &str,
    ticker: Option<&str>,
    isin: Option<&str>,
    asset_class: Option<&str>,
) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("nome dello strumento mancante".into());
    }
    let kind = match kind.trim() {
        "stock" => SecurityKind::Stock,
        "etf" => SecurityKind::Etf,
        "bond" => SecurityKind::Bond,
        "fund" => SecurityKind::Fund,
        "crypto" => SecurityKind::Crypto,
        "other" | "" => SecurityKind::Other,
        other => return Err(format!("classe sconosciuta: {other}")),
    };
    let currency = Currency::from_code(currency.trim()).map_err(|error| error.to_string())?;
    let mut security = Security::new(name, kind, currency);
    security.ticker = ticker
        .map(|value| value.trim().to_uppercase())
        .filter(|value| !value.is_empty());
    security.isin = isin
        .map(|value| value.trim().to_uppercase())
        .filter(|value| !value.is_empty());
    security.asset_class = asset_class
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    api.store_mut()
        .insert_security(&security)
        .map_err(|error| error.to_string())?;
    Ok(security.id.0.to_string())
}

/// Prezzo di mercato di uno strumento a una data. Sovrascrive lo stesso giorno.
pub fn price_add(
    api: &mut Api,
    security_id: &str,
    on: NaiveDate,
    value: &str,
) -> Result<(), String> {
    let security_id = quote_id(security_id)?;
    let value = decimal(value)?;
    if value <= Decimal::ZERO {
        return Err("il prezzo deve essere maggiore di zero".into());
    }
    let security = api
        .store()
        .security(security_id)
        .map_err(|error| error.to_string())?
        .ok_or("strumento non trovato")?;
    api.store_mut()
        .upsert_price(&PricePoint {
            security_id,
            on,
            value,
            currency: security.currency,
            source: "manuale".into(),
            fetched_at: Some(chrono::Utc::now().to_rfc3339()),
        })
        .map_err(|error| error.to_string())
}

/// Esegue un'operazione su titoli con la stessa logica del desktop: scrittura
/// bilanciata, lotti e scarichi aggiornati insieme.
pub fn operation_add(api: &mut Api, input: &SecurityOperationInput) -> Result<(), String> {
    api.execute_security_operation(input)
        .map_err(|error| error.to_string())
}

/// Conto titoli necessario alle operazioni. Restituisce l'identificativo.
pub fn security_account_add(api: &mut Api, name: &str) -> Result<String, String> {
    let name = name.trim();
    let name = if name.is_empty() { "Titoli" } else { name };
    let existing = api
        .store()
        .accounts()
        .map_err(|error| error.to_string())?
        .into_iter()
        .find(|account| account.kind == AccountKind::SecurityHolding && account.name == name);
    if let Some(account) = existing {
        return Ok(account.id.0.to_string());
    }
    let account = Account::new(
        AccountKind::SecurityHolding,
        name,
        Currency::EUR,
        chrono::Utc::now().date_naive(),
    );
    api.store_mut()
        .insert_account(&account)
        .map_err(|error| error.to_string())?;
    Ok(account.id.0.to_string())
}

/// Conti selezionabili nel registro operazioni: liquidità e conti titoli.
pub fn accounts(api: &Api) -> Result<Vec<(String, String, String)>, MobileError> {
    Ok(api
        .store()
        .accounts()?
        .into_iter()
        .filter(|account| {
            matches!(
                account.kind,
                AccountKind::Asset | AccountKind::SecurityHolding
            )
        })
        .map(|account| {
            let kind = match account.kind {
                AccountKind::SecurityHolding => "security_holding",
                _ => "asset",
            };
            (account.id.0.to_string(), account.name, kind.to_string())
        })
        .collect())
}

/// Data `AAAA-MM-GG` con messaggio comprensibile.
pub fn parse_date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d")
        .map_err(|_| "data non valida: usa AAAA-MM-GG".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ledger, MobileVault};
    use cifra_api::SecurityOperationKind;
    use tempfile::tempdir;

    fn new_vault() -> (tempfile::TempDir, MobileVault) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("cifra.cifra");
        let (mut vault, _recovery) = MobileVault::create(&path, "password123").unwrap();
        // Come all'apertura dell'app: senza i conti interni il registro rifiuta.
        ledger::ensure_defaults(vault.store_mut()).unwrap();
        (dir, vault)
    }

    /// Prova il motivo per cui il fixture inizializza i conti interni: senza di
    /// loro il primo saldo iniziale non trova la contropartita e il registro si
    /// ferma con «conto interno mancante». Se la guardia sparisce, questo test
    /// e quelli che usano `new_vault` falliscono.
    #[test]
    fn senza_conti_interni_il_saldo_iniziale_e_rifiutato() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("senza-conti-interni.cifra");
        let (mut vault, _recovery) = MobileVault::create(&path, "password123").unwrap();
        let error = ledger::add_account(vault.store_mut(), "Conto corrente", 10_000).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(
            text.contains("conto interno mancante"),
            "atteso l'errore dei conti interni, ottenuto: {text}"
        );
    }

    fn buy(api: &mut Api) -> String {
        ledger::add_account(api.store_mut(), "Conto corrente", 1_000_000).unwrap();
        let cash = api
            .store()
            .accounts()
            .unwrap()
            .into_iter()
            .find(|account| account.name == "Conto corrente")
            .unwrap()
            .id
            .0
            .to_string();
        let security = security_add(
            api,
            "ETF test",
            "etf",
            "EUR",
            Some("TST"),
            None,
            Some("Azioni"),
        )
        .unwrap();
        let holding = security_account_add(api, "Titoli").unwrap();
        operation_add(
            api,
            &SecurityOperationInput {
                kind: SecurityOperationKind::Buy,
                date: "2026-01-15".into(),
                security_id: Some(security.clone()),
                destination_security_id: None,
                account_id: holding,
                cash_account_id: Some(cash),
                destination_account_id: None,
                quantity: Some("10".into()),
                destination_quantity: None,
                unit_price: Some("100".into()),
                fees_minor: Some(500),
                amount_minor: None,
                category_id: None,
                method: None,
                ratio: None,
                memo: "test".into(),
            },
        )
        .unwrap();
        security
    }

    #[test]
    fn un_acquisto_entra_nel_registro_con_lotto_e_costo() {
        let (_dir, mut vault) = new_vault();
        let security = buy(vault.api_mut());
        let as_of = NaiveDate::from_ymd_opt(2026, 1, 20).unwrap();

        let report = overview(vault.api(), as_of, None, None).unwrap();
        assert_eq!(report.lines.len(), 1);
        assert_eq!(report.lines[0].security_id, security);
        assert_eq!(report.lines[0].quantity, "10");
        // 10 × 100: le commissioni sono una spesa separata, non costo fiscale.
        assert_eq!(report.total_cost.minor, 100_000);
        assert!(report.empty.is_none());

        let register = operations(
            vault.api(),
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            as_of,
            None,
            None,
        )
        .unwrap();
        assert_eq!(register.rows.len(), 1);
        assert_eq!(register.rows[0].kind, "buy");

        let register_lots = super::lots(vault.api(), as_of).unwrap();
        assert_eq!(register_lots.open_count, 1);
    }

    #[test]
    fn senza_strumenti_il_registro_e_vuoto_ma_non_sbaglia() {
        let (_dir, vault) = new_vault();
        let as_of = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        let report = overview(vault.api(), as_of, None, None).unwrap();
        assert!(report.lines.is_empty());
        assert!(report.empty.is_some());
        assert_eq!(report.total_value.minor, 0);

        let sell = sell_today(vault.api(), as_of).unwrap();
        assert!(sell.empty);
        assert_eq!(sell.total_value.minor, 0);
    }

    #[test]
    fn prezzo_manuale_cambia_il_valore_di_mercato() {
        let (_dir, mut vault) = new_vault();
        let security = buy(vault.api_mut());
        price_add(
            vault.api_mut(),
            &security,
            NaiveDate::from_ymd_opt(2026, 1, 20).unwrap(),
            "120",
        )
        .unwrap();
        let report = overview(
            vault.api(),
            NaiveDate::from_ymd_opt(2026, 1, 21).unwrap(),
            None,
            None,
        )
        .unwrap();
        assert_eq!(report.total_value.minor, 120_000);
        assert_eq!(report.lines[0].unrealized_gain.minor, 20_000);
    }
}
