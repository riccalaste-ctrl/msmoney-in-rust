//! engine/currency.rs — valute, tassi di conversione fissi dell'euro e cambio.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use chrono::NaiveDate;

use crate::arith::{div_round, scale_decimal, Rounding};
use crate::money::Money;

/// Valuta supportata con cambio fisso verso l'euro (valute dell'eurozona) o
/// tasso indicativo modificabile per le altre.
#[derive(Clone, Debug)]
pub struct CurrencyInfo {
    pub code: &'static str,
    pub name: &'static str,
    pub symbol: &'static str,
    /// Unità di valuta per 1 EUR (0 = non eurozona, tasso manuale).
    pub per_eur: f64,
}

pub const CURRENCIES: &[CurrencyInfo] = &[
    CurrencyInfo { code: "EUR", name: "Euro", symbol: "€", per_eur: 1.0 },
    CurrencyInfo { code: "ITL", name: "Lira italiana", symbol: "L.", per_eur: 1936.27 },
    CurrencyInfo { code: "DEM", name: "Marco tedesco", symbol: "DM", per_eur: 1.95583 },
    CurrencyInfo { code: "FRF", name: "Franco francese", symbol: "FF", per_eur: 6.55957 },
    CurrencyInfo { code: "ESP", name: "Peseta spagnola", symbol: "Pta", per_eur: 166.386 },
    CurrencyInfo { code: "NLG", name: "Fiorino olandese", symbol: "ƒ", per_eur: 2.20371 },
    CurrencyInfo { code: "BEF", name: "Franco belga", symbol: "BF", per_eur: 40.3399 },
    CurrencyInfo { code: "ATS", name: "Scellino austriaco", symbol: "S", per_eur: 13.7603 },
    CurrencyInfo { code: "IEP", name: "Sterlina irlandese", symbol: "IR£", per_eur: 0.787564 },
    CurrencyInfo { code: "PTE", name: "Escudo portoghese", symbol: "Esc", per_eur: 200.482 },
    CurrencyInfo { code: "FIM", name: "Marco finlandese", symbol: "mk", per_eur: 5.94573 },
    CurrencyInfo { code: "LUF", name: "Franco lussemburghese", symbol: "LFr", per_eur: 40.3399 },
    CurrencyInfo { code: "GRD", name: "Dracma greca", symbol: "Δρ", per_eur: 340.750 },
    CurrencyInfo { code: "USD", name: "Dollaro statunitense", symbol: "$", per_eur: 0.0 },
    CurrencyInfo { code: "GBP", name: "Sterlina britannica", symbol: "£", per_eur: 0.0 },
    CurrencyInfo { code: "CHF", name: "Franco svizzero", symbol: "CHF", per_eur: 0.0 },
    CurrencyInfo { code: "JPY", name: "Yen giapponese", symbol: "¥", per_eur: 0.0 },
];

/// `inv7:600be24c` — vero per le lettere ASCII. La regola sta qui, non nel
/// codice tradotto: il motore non deve dipendere dai moduli importati.
fn is_alpha(byte: i8) -> bool {
    (byte as u8).is_ascii_alphabetic()
}

/// `inv7:6009877b` — id valido per la tabella delle valute (`0..45`).
fn is_valid_currency_id(id: i32) -> bool {
    (0..0x2d).contains(&id)
}

/// `inv7:600bfb55` — minuscole ASCII in maiuscole, il resto invariato.
fn upper_ascii_str(testo: &str) -> String {
    testo.to_ascii_uppercase()
}

pub fn info(code: &str) -> Option<&'static CurrencyInfo> {
    if code.len() != 3 || !code.bytes().all(|b| is_alpha(b as i8)) {
        return None;
    }
    CURRENCIES.iter().find(|c| c.code == code)
}

pub fn code_at(index: usize) -> &'static str {
    if !is_valid_currency_id(index as i32) {
        return "EUR";
    }
    CURRENCIES.get(index).map(|c| c.code).unwrap_or("EUR")
}

/// Converte un importo tra due valute. `manual_per_eur` è il tasso fornito
/// dall'utente per le valute non euro (unità per 1 EUR).
pub fn convert(amount: Money, from: &str, to: &str, manual_per_eur: f64) -> Money {
    if from == to {
        return amount;
    }
    let from_rate = rate_per_eur(from, manual_per_eur);
    let to_rate = rate_per_eur(to, manual_per_eur);
    convert_with_rates(amount, from_rate, to_rate)
}

/// Converte con i due tassi **già risolti** (unità di valuta per 1 EUR), senza
/// passare per l'euro come importo intermedio.
///
/// È la conversione dei rendiconti: 1.936.270 lire a 1936,27 per euro danno
/// esattamente 1.000,00 €, e il ritorno non perde unità. Una sola divisione
/// intera (half-up) invece di due arrotondamenti in virgola mobile.
pub fn convert_with_rates(amount: Money, from_per_eur: f64, to_per_eur: f64) -> Money {
    if from_per_eur <= 0.0 || to_per_eur <= 0.0 {
        return amount;
    }
    let from = scale_decimal(from_per_eur, 9);
    let to = scale_decimal(to_per_eur, 9);
    if from <= 0 {
        return amount;
    }
    Money(div_round(amount.cents() as i128 * to, from, Rounding::HalfUp) as i64)
}

/// Ultimi cambi correnti (unità di valuta per 1 EUR) scaricati da Yahoo.
///
/// Restano in memoria per la sessione e vengono salvati nell'archivio: così
/// rendiconti e convertitore usano lo stesso cambio anche senza rete, invece
/// di ricadere su un valore manuale o su 1:1.
static LIVE_RATES: OnceLock<Mutex<HashMap<String, f64>>> = OnceLock::new();

fn live() -> &'static Mutex<HashMap<String, f64>> {
    LIVE_RATES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn set_live_rate(code: &str, per_eur: f64) {
    let code = upper_ascii_str(code.trim());
    if code.is_empty() || !per_eur.is_finite() || per_eur <= 0.0 {
        return;
    }
    if let Ok(mut map) = live().lock() {
        map.insert(code, per_eur);
    }
}

pub fn live_rate(code: &str) -> Option<f64> {
    let code = upper_ascii_str(code.trim());
    live().lock().ok().and_then(|map| map.get(&code).copied())
}

pub fn live_rates() -> Vec<(String, f64)> {
    live()
        .lock()
        .map(|map| map.iter().map(|(k, v)| (k.clone(), *v)).collect())
        .unwrap_or_default()
}

pub fn clear_live_rates() {
    if let Ok(mut map) = live().lock() {
        map.clear();
    }
}

fn rate_per_eur(code: &str, manual: f64) -> f64 {
    if let Some(c) = info(code) {
        if c.per_eur > 0.0 {
            return c.per_eur;
        }
    }
    if let Some(rate) = live_rate(code) {
        return rate;
    }
    manual.max(0.0001)
}

/// Tassi storici di fissazione irrevocabile (1 gennaio 1999 / 2001 per la Grecia).
pub fn fixed_rate(code: &str) -> Option<f64> {
    info(code).and_then(|c| (c.per_eur > 0.0).then_some(c.per_eur))
}

/// Nota mostrata sotto il convertitore: il tasso irrevocabile e, quando
/// l'archivio lo contiene, il cambio storico con la sua data.
///
/// Il tasso storico arriva da `exchange_rates` tramite il database; questa
/// funzione resta pura per poter essere usata sia dalla UI egui sia dal guscio.
pub fn rate_note(code: &str, historical: Option<(f64, NaiveDate)>) -> Option<String> {
    let fixed = fixed_rate(code);
    let historical_text = historical.map(|(rate, date)| {
        format!(
            "storico del {}: 1 EUR = {} {}",
            date.format("%d/%m/%Y"),
            format_rate(rate),
            code
        )
    });
    match (fixed, historical_text) {
        (Some(rate), Some(storico)) => Some(format!(
            "Cambio irrevocabile: 1 EUR = {} {} · {}",
            format_rate(rate),
            code,
            storico
        )),
        (Some(rate), None) => Some(format!(
            "Cambio irrevocabile: 1 EUR = {} {}",
            format_rate(rate),
            code
        )),
        (None, Some(storico)) => Some(format!("Cambio {storico}")),
        (None, None) => None,
    }
}

/// Tasso con al massimo sei decimali, senza zeri finali e con la virgola
/// italiana: 1936,27 e 0,787564 restano leggibili come nel resto dell'app.
fn format_rate(rate: f64) -> String {
    let mut text = format!("{rate:.6}");
    while text.ends_with('0') && text.contains('.') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text.replace('.', ",")
}

/// Formattazione con simbolo della valuta.
pub fn format(amount: Money, code: &str) -> String {
    crate::money::format_money(amount, code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversione_lira_euro() {
        let eur = convert(Money::from_units(1_936_270), "ITL", "EUR", 1.0);
        assert_eq!(eur, Money::from_units(1000));
        let back = convert(eur, "EUR", "ITL", 1.0);
        assert!((back.units() - 1_936_270.0).abs() < 2.0);
    }

    #[test]
    fn tassi_fissi_presenti() {
        assert_eq!(fixed_rate("ITL"), Some(1936.27));
        assert_eq!(fixed_rate("USD"), None);
        assert_eq!(CURRENCIES.len(), 17);
    }

    #[test]
    fn il_cambio_corrente_vince_sul_tasso_manuale() {
        clear_live_rates();
        // 1 EUR = 11 corone svedesi: 110 SEK = 10 EUR.
        set_live_rate("SEK", 11.0);
        let eur = convert(Money::from_units(1100), "SEK", "EUR", 2.0);
        assert_eq!(eur, Money::from_units(100));
        clear_live_rates();
    }

    #[test]
    fn senza_cambio_corrente_resta_il_tasso_manuale() {
        // Valuta diversa da quella usata nell'altro test: i test girano in
        // parallelo e il registro dei cambi è condiviso.
        let eur = convert(Money::from_units(1000), "NZD", "EUR", 10.0);
        assert_eq!(eur, Money::from_units(100));
    }

    #[test]
    fn la_nota_unisce_tasso_irrevocabile_e_cambio_storico() {
        let data = NaiveDate::from_ymd_opt(2000, 1, 16).unwrap();
        let nota = rate_note("ITL", Some((1936.27, data))).unwrap();
        assert!(nota.contains("Cambio irrevocabile: 1 EUR = 1936,27 ITL"), "{nota}");
        assert!(nota.contains("storico del 16/01/2000"), "{nota}");
        assert_eq!(rate_note("ITL", None).as_deref(), Some("Cambio irrevocabile: 1 EUR = 1936,27 ITL"));
    }
}
