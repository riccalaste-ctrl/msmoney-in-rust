//! Fiscalità italiana **come dati** (ADR 0006), mai come logica sparsa.
//!
//! - Le regole vivono in `rules/IT/AAAA.toml`, con fonte, validità e verifica.
//! - Senza regola **verificata**, il motore restituisce "non disponibile": mai un
//!   valore plausibile. La UI etichetta ogni output come stima di supporto.
//! - I valori nei file sono **seed** da validare con il commercialista
//!   (`TODO(verifica-commercialista)`), non verità fiscali.

use cifra_money::{Money, MoneyError, RoundingPolicy};
use rust_decimal::prelude::FromStr;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

/// Errori delle regole fiscali.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TaxError {
    #[error("regola fiscale non disponibile per l'anno {0}")]
    NotAvailable(i32),
    #[error("regola fiscale non verificata per l'anno {0}")]
    NotVerified(i32),
    #[error("file delle regole non valido: {0}")]
    InvalidRules(String),
    #[error("lettura delle regole: {0}")]
    Io(String),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
}

/// Regole fiscali di un anno d'imposta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxRules {
    pub year: i32,
    /// Imposta sostitutiva su redditi diversi/capitale (seed 26 %).
    pub capital_gains_rate: Decimal,
    /// Titoli di Stato italiani e white list (seed 12,5 %).
    pub government_bonds_rate: Decimal,
    /// Cripto-attività (seed 33 % dal 2026).
    pub crypto_rate: Decimal,
    /// Imposta di bollo sui prodotti finanziari (seed 0,20 % annuo).
    pub stamp_duty_rate: Decimal,
    /// IVAFE (seed 0,20 % annuo, proporzionale ai giorni).
    pub ivafe_rate: Decimal,
    /// IVIE (seed 0,76 %).
    pub ivie_rate: Decimal,
    /// Anni di riporto delle minusvalenze (seed: 4).
    pub losses_carry_years: u32,
    /// Fonte normativa citata nel file.
    pub source: String,
    /// Data di verifica (assente = non verificata).
    pub verified_on: Option<String>,
    /// Chi ha verificato (assente = non verificata).
    pub verified_by: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawRules {
    year: i32,
    capital_gains_rate: String,
    government_bonds_rate: String,
    crypto_rate: String,
    stamp_duty_rate: String,
    ivafe_rate: String,
    ivie_rate: String,
    losses_carry_years: u32,
    source: String,
    #[serde(default)]
    verified_on: Option<String>,
    #[serde(default)]
    verified_by: Option<String>,
    #[serde(default)]
    notes: Option<String>,
}

fn decimal(text: &str, field: &str) -> Result<Decimal, TaxError> {
    Decimal::from_str(text)
        .map_err(|_| TaxError::InvalidRules(format!("{field} non decimale: {text}")))
}

impl TaxRules {
    /// Legge un file TOML. I numeri sono stringhe decimali: nessun float.
    pub fn from_toml(text: &str) -> Result<Self, TaxError> {
        let raw: RawRules =
            toml::from_str(text).map_err(|error| TaxError::InvalidRules(error.to_string()))?;
        Ok(Self {
            year: raw.year,
            capital_gains_rate: decimal(&raw.capital_gains_rate, "capital_gains_rate")?,
            government_bonds_rate: decimal(&raw.government_bonds_rate, "government_bonds_rate")?,
            crypto_rate: decimal(&raw.crypto_rate, "crypto_rate")?,
            stamp_duty_rate: decimal(&raw.stamp_duty_rate, "stamp_duty_rate")?,
            ivafe_rate: decimal(&raw.ivafe_rate, "ivafe_rate")?,
            ivie_rate: decimal(&raw.ivie_rate, "ivie_rate")?,
            losses_carry_years: raw.losses_carry_years,
            source: raw.source,
            verified_on: raw.verified_on,
            verified_by: raw.verified_by,
            notes: raw.notes,
        })
    }

    /// Una regola è utilizzabile solo se qualcuno l'ha verificata.
    pub fn is_verified(&self) -> bool {
        self.verified_on.is_some() && self.verified_by.is_some()
    }

    /// Aliquota per la categoria di reddito.
    pub fn rate_for(&self, kind: IncomeKind) -> Decimal {
        match kind {
            IncomeKind::CapitalGains => self.capital_gains_rate,
            IncomeKind::GovernmentBonds => self.government_bonds_rate,
            IncomeKind::Crypto => self.crypto_rate,
        }
    }
}

/// Categoria di reddito soggetta a imposta sostitutiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncomeKind {
    CapitalGains,
    GovernmentBonds,
    Crypto,
}

impl IncomeKind {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::CapitalGains => "Redditi di capitale",
            Self::GovernmentBonds => "Titoli di Stato",
            Self::Crypto => "Cripto-attività",
        }
    }
}

/// Carica le regole dell'anno, se presenti. Il file può esistere ma non essere
/// verificato: il chiamante deve controllare [`TaxRules::is_verified`].
pub fn load_year(directory: impl AsRef<Path>, year: i32) -> Result<Option<TaxRules>, TaxError> {
    let path = directory.as_ref().join(format!("{year}.toml"));
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(TaxError::Io(error.to_string())),
    };
    Ok(Some(TaxRules::from_toml(&text)?))
}

/// Regole incluse nel binario per l'anno: servono a dichiarare fonte e stato
/// della regola anche quando il chiamante non ha accesso al filesystem.
///
/// L'esito è identico a [`load_year`] applicato a `rules/IT`; il contenuto è
/// copiato a compile time, quindi senza percorsi a runtime.
pub fn bundled_year(year: i32) -> Result<Option<TaxRules>, TaxError> {
    let text = match year {
        2025 => include_str!("../../../rules/IT/2025.toml"),
        2026 => include_str!("../../../rules/IT/2026.toml"),
        _ => return Ok(None),
    };
    Ok(Some(TaxRules::from_toml(text)?))
}

/// Carica le regole **solo se verificate**: è la porta usata dai calcoli.
pub fn load_verified_year(directory: impl AsRef<Path>, year: i32) -> Result<TaxRules, TaxError> {
    match load_year(directory, year)? {
        Some(rules) if rules.is_verified() => Ok(rules),
        Some(_) => Err(TaxError::NotVerified(year)),
        None => Err(TaxError::NotAvailable(year)),
    }
}

/// Imposta sostitutiva su una plusvalenza.
pub fn capital_gains_tax(gain: Money, rate: Decimal) -> Result<Money, TaxError> {
    if gain.is_negative() {
        return Ok(Money::zero(gain.currency()));
    }
    Ok(Money::from_major(
        gain.to_decimal() * rate,
        gain.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Imposta di bollo annua su prodotti finanziari: `valore × aliquota`.
pub fn stamp_duty(value: Money, rate: Decimal) -> Result<Money, TaxError> {
    Ok(Money::from_major(
        value.to_decimal() * rate,
        value.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// IVAFE proporzionale ai giorni di detenzione: `valore × aliquota × giorni/365`.
pub fn ivafe(value: Money, days_held: u32, rate: Decimal) -> Result<Money, TaxError> {
    let days = Decimal::from(days_held.min(365));
    Ok(Money::from_major(
        value.to_decimal() * rate * days / Decimal::from(365),
        value.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// IVIE su immobili esteri: `valore × aliquota`.
pub fn ivie(value: Money, rate: Decimal) -> Result<Money, TaxError> {
    Ok(Money::from_major(
        value.to_decimal() * rate,
        value.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Minusvalenza riportabile, con anno di scadenza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapitalLoss {
    pub year: i32,
    pub amount: Money,
}

impl CapitalLoss {
    /// Ultimo anno in cui la minusvalenza è compensabile (seed: 4 anni dopo).
    pub fn expiry_year(&self, carry_years: u32) -> i32 {
        self.year + carry_years as i32
    }

    pub fn is_available(&self, tax_year: i32, carry_years: u32) -> bool {
        tax_year >= self.year && tax_year <= self.expiry_year(carry_years)
    }
}

/// Esito della compensazione di una plusvalenza con le minusvalenze disponibili.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompensationResult {
    pub gross_gain: Money,
    pub compensable_loss: Money,
    pub taxable_gain: Money,
    pub tax: Money,
    /// Minusvalenze residue dopo la compensazione (anno → importo).
    pub remaining_losses: Vec<CapitalLoss>,
    /// Scadenze imminenti da mostrare all'utente.
    pub expiring: Vec<CapitalLoss>,
}

/// Compensa una plusvalenza con le minusvalenze dell'anno e degli anni
/// precedenti ancora valide, partendo dalla più vecchia (in scadenza).
pub fn compensate(
    gross_gain: Money,
    losses: &[CapitalLoss],
    tax_year: i32,
    carry_years: u32,
    rate: Decimal,
) -> Result<CompensationResult, TaxError> {
    let mut available: Vec<CapitalLoss> = losses
        .iter()
        .copied()
        .filter(|loss| loss.is_available(tax_year, carry_years) && loss.amount.is_positive())
        .collect();
    available.sort_by_key(|loss| loss.expiry_year(carry_years));

    let mut taxable = gross_gain.minor().max(0);
    let mut used = 0_i64;
    let mut remaining = Vec::new();
    for loss in available {
        if taxable == 0 {
            remaining.push(loss);
            continue;
        }
        let usable = loss.amount.minor().min(taxable);
        taxable -= usable;
        used += usable;
        let left = loss.amount.minor() - usable;
        if left > 0 {
            remaining.push(CapitalLoss {
                year: loss.year,
                amount: Money::from_minor(left, loss.amount.currency()),
            });
        }
    }

    let expiring: Vec<CapitalLoss> = remaining
        .iter()
        .copied()
        .filter(|loss| loss.expiry_year(carry_years) <= tax_year + 1)
        .collect();

    let taxable_gain = Money::from_minor(taxable, gross_gain.currency());
    Ok(CompensationResult {
        gross_gain,
        compensable_loss: Money::from_minor(used, gross_gain.currency()),
        taxable_gain,
        tax: capital_gains_tax(taxable_gain, rate)?,
        remaining_losses: remaining,
        expiring,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;

    const VERIFIED: &str = r#"
year = 2026
capital_gains_rate = "0.26"
government_bonds_rate = "0.125"
crypto_rate = "0.33"
stamp_duty_rate = "0.0020"
ivafe_rate = "0.0020"
ivie_rate = "0.0076"
losses_carry_years = 4
source = "seed di esempio (da verificare)"
verified_on = "2026-01-15"
verified_by = "commercialista di prova"
notes = "fixture di test, non regola reale"
"#;

    fn euros(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    #[test]
    fn rules_parse_and_require_verification() {
        let rules = TaxRules::from_toml(VERIFIED).unwrap();
        assert!(rules.is_verified());
        assert_eq!(rules.capital_gains_rate, Decimal::from_str("0.26").unwrap());

        let unverified =
            TaxRules::from_toml(&VERIFIED.replace("verified_by = \"commercialista di prova\"", ""))
                .unwrap();
        assert!(!unverified.is_verified());
    }

    #[test]
    fn golden_51_tax_on_gain() {
        let rules = TaxRules::from_toml(VERIFIED).unwrap();
        let tax = capital_gains_tax(euros(35000), rules.capital_gains_rate).unwrap();
        assert_eq!(tax.minor(), 9100);
    }

    #[test]
    fn golden_12_ivafe() {
        let rules = TaxRules::from_toml(VERIFIED).unwrap();
        let tax = ivafe(euros(5000000), 365, rules.ivafe_rate).unwrap();
        assert_eq!(tax.minor(), 10000);
        let half = ivafe(euros(5000000), 182, rules.ivafe_rate).unwrap();
        assert!(half.minor() < tax.minor());
    }

    #[test]
    fn stamp_duty_is_proportional() {
        let rules = TaxRules::from_toml(VERIFIED).unwrap();
        let duty = stamp_duty(euros(10000000), rules.stamp_duty_rate).unwrap();
        assert_eq!(duty.minor(), 20000);
    }

    #[test]
    fn losses_offset_gains_oldest_first_and_expire() {
        let rules = TaxRules::from_toml(VERIFIED).unwrap();
        let losses = vec![
            CapitalLoss {
                year: 2023,
                amount: euros(50000),
            },
            CapitalLoss {
                year: 2026,
                amount: euros(30000),
            },
            CapitalLoss {
                year: 2019,
                amount: euros(99999),
            },
        ];
        let result = compensate(
            euros(100000),
            &losses,
            2026,
            rules.losses_carry_years,
            rules.capital_gains_rate,
        )
        .unwrap();
        // 2023 scade nel 2027: usata (50.000), poi 2026 (30.000) → imponibile 20.000.
        assert_eq!(result.compensable_loss.minor(), 80000);
        assert_eq!(result.taxable_gain.minor(), 20000);
        assert_eq!(result.tax.minor(), 5200);
        // La minusvalenza 2019 è scaduta e non compare fra le residue.
        assert!(result.remaining_losses.iter().all(|loss| loss.year >= 2023));
        assert!(
            result.expiring.is_empty(),
            "tutte le minusvalenze sono state usate"
        );
    }

    #[test]
    fn taxes_never_go_negative() {
        let rules = TaxRules::from_toml(VERIFIED).unwrap();
        assert_eq!(
            capital_gains_tax(euros(-35000), rules.capital_gains_rate)
                .unwrap()
                .minor(),
            0
        );
    }

    #[test]
    fn missing_or_unverified_rule_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            load_verified_year(dir.path(), 2026),
            Err(TaxError::NotAvailable(2026))
        ));
        std::fs::write(
            dir.path().join("2026.toml"),
            VERIFIED.replace("verified_on = \"2026-01-15\"", ""),
        )
        .unwrap();
        assert!(matches!(
            load_verified_year(dir.path(), 2026),
            Err(TaxError::NotVerified(2026))
        ));
        std::fs::write(dir.path().join("2026.toml"), VERIFIED).unwrap();
        assert!(load_verified_year(dir.path(), 2026).is_ok());
    }
}
