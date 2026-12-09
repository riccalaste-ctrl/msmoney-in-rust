//! Allocazione del portafoglio (INV-5): pesi per classe, area, valuta, settore
//! ed emittente, con look-through dichiarato e concentrazione.
//!
//! I pesi sono calcolati sui valori di mercato delle posizioni alla data; non
//! ci sono stime: dove manca un metadato la voce è «Non classificato» e il
//! dettaglio è elencato nei dati mancanti.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use cifra_domain::{ExposureDimension, Security, SecurityId, SecurityKind};
use cifra_money::{Currency, Money};
use cifra_store::Store;
use rust_decimal::Decimal;

use super::analysis::{effective_n, hhi};
use super::portfolio::{portfolio, PortfolioError};

/// Regola mostrata a margine e in fondo alla pagina.
pub const ALLOCATION_RULE: &str = "Pesi sul valore di mercato delle posizioni alla data. Classe, area e settore usano le quote look-through dichiarate quando ci sono; la parte non coperta è dato diretto e la pagina lo dichiara. La valuta è quella dello strumento. L'emittente è quello dello strumento (fondo o debitore), non le singole partecipazioni dei fondi. HHI = somma dei pesi al quadrato sulle posizioni; numero effettivo = 1/HHI. Nessun valore è calcolato nell'interfaccia.";

/// Nota sull'emittente, mostrata accanto alla dimensione.
pub const ALLOCATION_ISSUER_NOTE: &str =
    "Emittente dello strumento: per un fondo è la società di gestione, non gli emittenti dei titoli in portafoglio.";

/// Archivio senza posizioni: la pagina lo dichiara, non inventa quote.
pub const ALLOCATION_EMPTY: &str =
    "Nessuna posizione valorizzata: l'allocazione non è calcolabile.";

/// Quota di una dimensione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationShare {
    pub label: String,
    pub value: Money,
    /// Frazione del totale, da 0 a 1.
    pub weight: Decimal,
}

/// Una dimensione dell'allocazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationDimension {
    /// `asset_class`, `region`, `currency`, `sector` o `issuer`.
    pub key: &'static str,
    pub label: &'static str,
    /// `diretto` oppure `look-through`.
    pub method: &'static str,
    pub slices: Vec<AllocationShare>,
}

/// Concentrazione sulle posizioni, non sulle classi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationConcentration {
    pub hhi: Decimal,
    pub effective_positions: Decimal,
    pub positions: u32,
}

/// Report completo dell'allocazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationReport {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub total_value: Money,
    pub dimensions: Vec<AllocationDimension>,
    pub concentration: AllocationConcentration,
    pub missing: Vec<String>,
    pub empty: bool,
    pub rule: &'static str,
    pub issuer_note: &'static str,
}

fn kind_label(kind: SecurityKind) -> &'static str {
    match kind {
        SecurityKind::Stock => "Azioni",
        SecurityKind::Etf => "ETF",
        SecurityKind::Bond => "Obbligazioni",
        SecurityKind::Fund => "Fondi",
        SecurityKind::Crypto => "Cripto",
        SecurityKind::Other => "Altro",
    }
}

fn weights(values: &[(String, i64)], total_minor: i64, base: Currency) -> Vec<AllocationShare> {
    let mut rows = values.to_vec();
    rows.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    rows.into_iter()
        .filter(|(_, minor)| *minor != 0)
        .map(|(label, minor)| AllocationShare {
            label,
            value: Money::from_minor(minor, base),
            weight: if total_minor == 0 {
                Decimal::ZERO
            } else {
                Decimal::from(minor) / Decimal::from(total_minor)
            },
        })
        .collect()
}

/// Costruisce il report dell'allocazione alla data.
pub fn allocation_report(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<AllocationReport, PortfolioError> {
    let summary = portfolio(store, as_of, base)?;
    let securities = store.securities()?;
    let by_id: BTreeMap<SecurityId, &Security> = securities
        .iter()
        .map(|security| (security.id, security))
        .collect();
    let exposures = store.security_exposures()?;

    let dimensions: [(&'static str, &'static str, Option<ExposureDimension>); 5] = [
        (
            "asset_class",
            "Per classe",
            Some(ExposureDimension::AssetClass),
        ),
        ("region", "Per area", Some(ExposureDimension::Region)),
        ("currency", "Per valuta", None),
        ("sector", "Per settore", Some(ExposureDimension::Sector)),
        ("issuer", "Per emittente", None),
    ];

    let mut missing = Vec::new();
    let mut groups = Vec::new();
    for (key, label, dimension) in dimensions {
        let mut totals: BTreeMap<String, i64> = BTreeMap::new();
        let mut look_through = false;
        for position in &summary.positions {
            let security = by_id.get(&position.security_id).copied();
            let mut remaining = Decimal::ONE;
            if let Some(dimension) = dimension {
                let rows = exposures
                    .iter()
                    .filter(|row| {
                        row.security_id == position.security_id && row.dimension == dimension
                    })
                    .collect::<Vec<_>>();
                if !rows.is_empty() {
                    look_through = true;
                    for row in rows {
                        if remaining <= Decimal::ZERO {
                            break;
                        }
                        let weight = row.weight.min(remaining);
                        remaining -= weight;
                        let amount =
                            (Decimal::from(position.market_value.minor()) * weight).round_dp(0);
                        let minor = amount
                            .to_string()
                            .parse::<i64>()
                            .map_err(|_| PortfolioError::InvalidPeriod)?;
                        *totals.entry(row.label.clone()).or_default() += minor;
                    }
                }
            }
            if remaining <= Decimal::ZERO {
                continue;
            }
            let direct = match key {
                "asset_class" => security.and_then(|item| item.asset_class.clone()),
                "region" => security.and_then(|item| item.region.clone()),
                "sector" => security.and_then(|item| item.sector.clone()),
                "currency" => Some(position.currency.code().to_string()),
                "issuer" => security.and_then(|item| item.issuer.clone()),
                _ => None,
            };
            let label = match direct {
                Some(value) => value,
                None => {
                    if key == "asset_class" {
                        kind_label(position.kind).to_string()
                    } else {
                        let what = match key {
                            "region" => "area geografica",
                            "sector" => "settore",
                            "issuer" => "emittente",
                            _ => "valuta",
                        };
                        missing.push(format!("{} · {what}", position.name));
                        "Non classificato".into()
                    }
                }
            };
            let minor = (Decimal::from(position.market_value.minor()) * remaining)
                .round_dp(0)
                .to_string()
                .parse::<i64>()
                .map_err(|_| PortfolioError::InvalidPeriod)?;
            *totals.entry(label).or_default() += minor;
        }
        let slices = weights(
            &totals.into_iter().collect::<Vec<_>>(),
            summary.total_value.minor(),
            base,
        );
        groups.push(AllocationDimension {
            key,
            label,
            method: if look_through {
                "look-through"
            } else {
                "diretto"
            },
            slices,
        });
    }

    let position_weights = summary
        .positions
        .iter()
        .map(|position| position.weight)
        .collect::<Vec<_>>();
    let hhi_value = hhi(&position_weights);
    Ok(AllocationReport {
        as_of,
        base,
        total_value: summary.total_value,
        dimensions: groups,
        concentration: AllocationConcentration {
            hhi: hhi_value,
            effective_positions: effective_n(&position_weights),
            positions: summary.positions.len() as u32,
        },
        missing,
        empty: summary.total_value.minor() <= 0,
        rule: ALLOCATION_RULE,
        issuer_note: ALLOCATION_ISSUER_NOTE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, Lot, PricePoint};

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// ETF con look-through e obbligazione diretta: i pesi sommano al totale,
    /// l'emittente è quello dello strumento e HHI usa le posizioni.
    #[test]
    fn allocation_uses_look_through_and_issuer() {
        let mut store = Store::in_memory(SecretKey::from_bytes([71_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let mut etf = Security::new("ETF demo", SecurityKind::Etf, Currency::EUR);
        etf.asset_class = Some("Azioni".into());
        etf.sector = Some("Diversificato".into());
        etf.issuer = Some("Fondo demo".into());
        let mut bond = Security::new("BTP demo", SecurityKind::Bond, Currency::EUR);
        bond.asset_class = Some("Obbligazioni".into());
        bond.region = Some("Italia".into());
        bond.sector = Some("Governativo".into());
        bond.issuer = Some("Repubblica Italiana".into());
        store.insert_security(&etf).unwrap();
        store.insert_security(&bond).unwrap();
        store
            .replace_security_exposures(
                etf.id,
                &[
                    cifra_domain::SecurityExposure {
                        security_id: etf.id,
                        dimension: ExposureDimension::Region,
                        label: "Nord America".into(),
                        weight: Decimal::new(6, 1),
                    },
                    cifra_domain::SecurityExposure {
                        security_id: etf.id,
                        dimension: ExposureDimension::Region,
                        label: "Europa".into(),
                        weight: Decimal::new(4, 1),
                    },
                ],
            )
            .unwrap();
        store
            .insert_lot(&Lot::new(
                etf.id,
                broker.id,
                Decimal::from(10),
                Decimal::from(100),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        store
            .insert_lot(&Lot::new(
                bond.id,
                broker.id,
                Decimal::from(5),
                Decimal::from(100),
                Currency::EUR,
                date(2026, 1, 1),
            ))
            .unwrap();
        store
            .upsert_price(&PricePoint {
                security_id: etf.id,
                on: date(2026, 2, 1),
                value: Decimal::from(120),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();
        store
            .upsert_price(&PricePoint {
                security_id: bond.id,
                on: date(2026, 2, 1),
                value: Decimal::from(100),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();

        let report = allocation_report(&store, date(2026, 2, 1), Currency::EUR).unwrap();
        assert_eq!(report.total_value.minor(), 170_000);
        assert_eq!(report.concentration.positions, 2);
        assert!(report.concentration.hhi > Decimal::ZERO);
        for dimension in &report.dimensions {
            if dimension.key == "asset_class" {
                let azioni = dimension
                    .slices
                    .iter()
                    .find(|slice| slice.label == "Azioni")
                    .unwrap();
                assert_eq!(azioni.value.minor(), 120_000);
                assert_eq!(
                    azioni.weight,
                    Decimal::from(120_000) / Decimal::from(170_000)
                );
                assert_eq!(dimension.method, "diretto");
            }
            if dimension.key == "region" {
                assert_eq!(dimension.method, "look-through");
                assert!(dimension
                    .slices
                    .iter()
                    .any(|slice| slice.label == "Nord America"));
            }
            if dimension.key == "issuer" {
                assert!(dimension
                    .slices
                    .iter()
                    .any(|slice| slice.label == "Repubblica Italiana"));
                assert_eq!(dimension.method, "diretto");
            }
        }
        assert!(report.missing.is_empty());
    }

    /// Senza posizioni il report è vuoto e dichiarato; i metadati assenti non
    /// diventano stime.
    #[test]
    fn allocation_declares_empty_and_missing_metadata() {
        let store = Store::in_memory(SecretKey::from_bytes([72_u8; 32])).unwrap();
        let empty = allocation_report(&store, date(2026, 1, 1), Currency::EUR).unwrap();
        assert!(empty.empty);
        assert_eq!(empty.concentration.positions, 0);
        assert!(empty
            .dimensions
            .iter()
            .all(|dimension| dimension.slices.is_empty()));
        assert_eq!(empty.rule, ALLOCATION_RULE);
    }
}
