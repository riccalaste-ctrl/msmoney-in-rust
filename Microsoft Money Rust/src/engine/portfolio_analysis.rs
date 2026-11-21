//! portfolio_analysis — i numeri della pagina «Verifica portafoglio».
//!
//! La pagina dell'originale somma il portafoglio in cinque categorie, lo
//! raggruppa per tipo di titolo e mostra due rendimenti. Qui vivono soltanto i
//! calcoli: la UI passa conti, posizioni, saldi e movimenti, e riceve righe già
//! pronte. Nessuna divisione per zero e nessun rendimento inventato: quando i
//! flussi non bastano il risultato è `None`, che la pagina scrive «n/d».

use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};

use crate::model::{Account, AccountKind, HoldingView, InvestKind, InvestmentTx};
use crate::money::{Cy, Money};

/// Una riga della prima tabella: categoria e valore positivo.
#[derive(Clone, Debug, PartialEq)]
pub struct AllocationRow {
    pub label: &'static str,
    pub value: Money,
    pub percent: f64,
}

/// Una riga della seconda tabella: tipo di titolo e valore.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeRow {
    pub label: String,
    pub value: Money,
    pub percent: f64,
}

/// Tutto ciò che serve alla pagina, calcolato una volta per disegno.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Analysis {
    pub total: Money,
    pub allocation: Vec<AllocationRow>,
    pub types: Vec<TypeRow>,
    /// Rendimento dall'inizio dell'anno, in percentuale.
    pub ytd_return: Option<f64>,
    /// Rendimento degli ultimi dodici mesi, in percentuale.
    pub year_return: Option<f64>,
}

const CATEGORIES: [&str; 5] = [
    "Investimenti",
    "Prestiti",
    "Debiti",
    "Contanti",
    "Altri investimenti",
];

/// Calcola la verifica. `balances` contiene i saldi dei conti (positivi per le
/// attività, negativi per i debiti); i conti investimento con posizioni usano
/// il valore di mercato delle posizioni, non il saldo di cassa.
pub fn analyze(
    accounts: &[Account],
    holdings: &[HoldingView],
    balances: &[(i64, Money)],
    txs: &[InvestmentTx],
    today: NaiveDate,
) -> Analysis {
    let mut values = [Money::ZERO; 5];
    let mut investment_value = Money::ZERO;
    for account in accounts {
        let balance = balances
            .iter()
            .find(|(id, _)| *id == account.id)
            .map(|(_, value)| *value)
            .unwrap_or(Money::ZERO);
        match account.kind {
            AccountKind::Investment => {
                let held: Money = holdings
                    .iter()
                    .filter(|h| h.holding.account_id == account.id)
                    .map(|h| h.market_value)
                    .sum();
                let value = if held.is_zero() { balance } else { held };
                values[0] += value;
                investment_value += value;
            }
            AccountKind::Loan => values[1] += balance.abs(),
            AccountKind::CreditCard => values[2] += balance.abs(),
            AccountKind::Bank | AccountKind::Cash => values[3] += balance,
            AccountKind::Asset | AccountKind::Invoice => values[4] += balance,
        }
    }

    let total = values.iter().copied().sum::<Money>();
    let allocation_percents = rounded_percentages(&values, total);
    let allocation = CATEGORIES
        .iter()
        .zip(values)
        .zip(allocation_percents)
        .map(|((label, value), percent)| AllocationRow {
            label,
            value,
            percent,
        })
        .collect();

    let mut by_kind: BTreeMap<String, Money> = BTreeMap::new();
    for holding in holdings {
        let label = if holding.kind.trim().is_empty() {
            "Non specificato".to_string()
        } else {
            holding.kind.clone()
        };
        *by_kind.entry(label).or_insert(Money::ZERO) += holding.market_value;
    }
    // La tabella «Tipi di titolo» descrive il valore dei titoli, non quello
    // degli eventuali saldi di cassa degli stessi conti investimento: la
    // percentuale si calcola sui tipi presenti, così le righe sommano al 100%
    // e la barra non contraddice il numero scritto accanto.
    let typed_total: Money = by_kind.values().copied().sum();
    let type_values: Vec<Money> = by_kind.values().copied().collect();
    let type_percents = rounded_percentages(&type_values, typed_total);
    let types = by_kind
        .into_iter()
        .zip(type_percents)
        .map(|((label, value), percent)| TypeRow {
            label,
            value,
            percent,
        })
        .collect();

    let ytd_start = NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today);
    let year_start = today - chrono::Duration::days(365);
    Analysis {
        total,
        allocation,
        types,
        ytd_return: period_return(txs, investment_value, ytd_start, today),
        year_return: period_return(txs, investment_value, year_start, today),
    }
}

/// Percentuale con protezione dallo zero: una torta vuota non produce NaN.
fn percent(value: Money, total: Money) -> f64 {
    if total.is_zero() {
        0.0
    } else {
        value.units() / total.units() * 100.0
    }
}

/// Percentuali a un decimale che sommano esattamente a 100,0%: arrotondare
/// ogni riga da sola può produrre 100,1% (o 99,9%) e far sembrare sbagliata la
/// torta. Il resto dell'arrotondamento va alla riga con la frazione più
/// grande, la stessa regola dei totali editoriali.
fn rounded_percentages(values: &[Money], total: Money) -> Vec<f64> {
    if values.is_empty() {
        return Vec::new();
    }
    if total.is_zero() {
        return vec![0.0; values.len()];
    }
    let raw: Vec<f64> = values.iter().map(|value| percent(*value, total)).collect();
    let mut tenths: Vec<i64> = raw.iter().map(|value| (value * 10.0).round() as i64).collect();
    let difference = 1000 - tenths.iter().sum::<i64>();
    if difference != 0 {
        let mut largest = 0;
        let mut fraction = f64::NEG_INFINITY;
        for (index, value) in raw.iter().enumerate() {
            let part = value * 10.0 - (value * 10.0).floor();
            if part > fraction {
                fraction = part;
                largest = index;
            }
        }
        tenths[largest] += difference;
    }
    tenths.iter().map(|tenth| *tenth as f64 / 10.0).collect()
}

/// Rendimento money-weighted dei flussi del periodo, con il valore corrente
/// come incasso finale. Restituisce `None` se non c'è almeno un flusso
/// negativo e uno positivo: senza entrambi non esiste un tasso da calcolare.
fn period_return(
    txs: &[InvestmentTx],
    current_value: Money,
    from: NaiveDate,
    to: NaiveDate,
) -> Option<f64> {
    if current_value.is_zero() {
        return None;
    }
    // I flussi restano esatti a 1/10000: il denaro non viene mai arrotondato
    // ai centesimi prima di essere attualizzato.
    let mut flows: Vec<(NaiveDate, i64)> = txs
        .iter()
        .filter(|tx| tx.date >= from && tx.date <= to)
        .filter_map(|tx| match tx.kind {
            InvestKind::Buy => Some((tx.date, -Cy::from_money(tx.amount.abs()).x4())),
            InvestKind::Sell => Some((tx.date, Cy::from_money(tx.amount.abs()).x4())),
            // Reinvestimenti, frazionamenti e rettifiche non sono flussi
            // esterni: cambiano le quote, non il denaro versato o ritirato.
            _ => None,
        })
        .filter(|(_, flow)| *flow != 0)
        .collect();
    flows.push((to, Cy::from_money(current_value).x4()));
    if !flows.iter().any(|(_, flow)| *flow < 0) || !flows.iter().any(|(_, flow)| *flow > 0) {
        return None;
    }
    xirr(&flows).map(|rate| rate * 100.0)
}

/// Tasso interno di rendimento con capitalizzazione annuale. La ricerca è una
/// bisezione su un intervallo che esclude -100%: stabile anche su archivi
/// piccoli, senza dipendenze numeriche.
///
/// Gli importi arrivano a 1/10000: l'unico passaggio in virgola mobile è il
/// fattore di attualizzazione `(1+tasso)^anni`, che nessun intero rappresenta.
fn xirr(flows: &[(NaiveDate, i64)]) -> Option<f64> {
    if flows.len() < 2 {
        return None;
    }
    let start = flows.iter().map(|(date, _)| *date).min()?;
    let npv = |rate: f64| -> f64 {
        flows
            .iter()
            .map(|(date, flow)| {
                let years = (*date - start).num_days() as f64 / 365.0;
                (*flow as f64 / Cy::SCALE as f64) / (1.0 + rate).powf(years)
            })
            .sum()
    };
    let mut low = -0.9999_f64;
    let mut high = 10.0_f64;
    let mut low_value = npv(low);
    let high_value = npv(high);
    if !low_value.is_finite() || !high_value.is_finite() || low_value * high_value > 0.0 {
        return None;
    }
    for _ in 0..200 {
        let mid = (low + high) / 2.0;
        let value = npv(mid);
        if !value.is_finite() {
            return None;
        }
        if value.abs() < 0.000_000_1 {
            return Some(mid);
        }
        if low_value * value <= 0.0 {
            high = mid;
        } else {
            low = mid;
            low_value = value;
        }
    }
    Some((low + high) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Holding, Security};
    use crate::money::Price;

    fn account(id: i64, kind: AccountKind) -> Account {
        let mut account = Account::new(format!("conto {id}"), kind);
        account.id = id;
        account
    }

    fn holding(account_id: i64, value: i64, kind: &str) -> HoldingView {
        let security = Security {
            id: 1,
            symbol: "TEST".into(),
            name: "Test".into(),
            kind: kind.into(),
            price: Price::from_float(1.0),
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        };
        HoldingView {
            holding: Holding {
                id: 1,
                account_id,
                security_id: 1,
                shares: 1.0,
                cost_basis: Money::ZERO,
                date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            },
            account_name: "Investimenti".into(),
            symbol: security.symbol.clone(),
            name: security.name.clone(),
            kind: security.kind.clone(),
            currency: "EUR".into(),
            price: security.price,
            market_value: Money::from_units(value),
            gain: Money::ZERO,
            gain_pct: 0.0,
        }
    }

    #[test]
    fn le_cinque_categorie_sommano_al_totale() {
        let accounts = [
            account(1, AccountKind::Investment),
            account(2, AccountKind::Bank),
            account(3, AccountKind::Loan),
            account(4, AccountKind::CreditCard),
            account(5, AccountKind::Asset),
        ];
        let holdings = [holding(1, 1_000, "Fondo comune")];
        let balances = [
            (1, Money::from_units(1_000)),
            (2, Money::from_units(500)),
            (3, Money::from_units(-200)),
            (4, Money::from_units(-50)),
            (5, Money::from_units(250)),
        ];
        let analysis = analyze(
            &accounts,
            &holdings,
            &balances,
            &[],
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap(),
        );
        assert_eq!(analysis.total, Money::from_units(2_000));
        assert_eq!(analysis.allocation.len(), 5);
        assert_eq!(analysis.allocation[0].value, Money::from_units(1_000));
        assert_eq!(analysis.allocation[1].value, Money::from_units(200));
        assert_eq!(analysis.allocation[2].value, Money::from_units(50));
        assert_eq!(analysis.allocation[3].value, Money::from_units(500));
        assert_eq!(analysis.allocation[4].value, Money::from_units(250));
        let sum: f64 = analysis.allocation.iter().map(|r| r.percent).sum();
        assert!((sum - 100.0).abs() < 1e-9, "{sum}");
    }

    #[test]
    fn senza_posizioni_il_valore_investimenti_e_il_saldo_del_conto() {
        let accounts = [account(1, AccountKind::Investment)];
        let analysis = analyze(
            &accounts,
            &[],
            &[(1, Money::from_units(700))],
            &[],
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap(),
        );
        assert_eq!(analysis.allocation[0].value, Money::from_units(700));
        assert_eq!(analysis.total, Money::from_units(700));
        assert!(analysis.types.is_empty());
    }

    #[test]
    fn archivio_vuoto_non_divide_per_zero() {
        let analysis = analyze(
            &[],
            &[],
            &[],
            &[],
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap(),
        );
        assert_eq!(analysis.total, Money::ZERO);
        assert!(analysis.allocation.iter().all(|r| r.percent == 0.0));
        assert!(analysis.types.is_empty());
        assert_eq!(analysis.ytd_return, None);
        assert_eq!(analysis.year_return, None);
    }

    #[test]
    fn i_tipi_sono_raggruppati_per_tipo_di_titolo() {
        let accounts = [account(1, AccountKind::Investment)];
        let holdings = [
            holding(1, 300, "Fondo comune"),
            holding(1, 200, "Fondo comune"),
            holding(1, 500, "Azione"),
        ];
        let analysis = analyze(
            &accounts,
            &holdings,
            &[],
            &[],
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap(),
        );
        assert_eq!(analysis.types.len(), 2);
        assert_eq!(analysis.types[0].label, "Azione");
        assert_eq!(analysis.types[0].value, Money::from_units(500));
        assert_eq!(analysis.types[1].label, "Fondo comune");
        assert_eq!(analysis.types[1].value, Money::from_units(500));
        assert!((analysis.types.iter().map(|t| t.percent).sum::<f64>() - 100.0).abs() < 1e-9);
    }

    #[test]
    fn xirr_di_un_acquisto_e_del_valore_finale() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let tx = InvestmentTx {
            id: 1,
            account_id: 1,
            security_id: 1,
            date: start,
            kind: InvestKind::Buy,
            shares: 1.0,
            price: Price::from_money(Money::from_units(100)),
            fee: Money::ZERO,
            amount: Money::from_units(100),
            memo: String::new(),
            tx_id: None,
        };
        let rate = period_return(&[tx], Money::from_units(110), start, end).unwrap();
        assert!((rate - 10.0).abs() < 0.001, "{rate}");
    }

    #[test]
    fn senza_flussi_il_rendimento_e_n_d() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 4).unwrap();
        assert_eq!(period_return(&[], Money::from_units(100), day, day), None);
    }
}
