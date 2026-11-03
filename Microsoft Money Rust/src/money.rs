//! money.rs — tipo monetario esatto (centesimi interi) e formattazione italiana.
//!
//! Tutti i calcoli dell'applicazione usano interi in centesimi: nessun errore di
//! arrotondamento a virgola mobile. La lira italiana viene mostrata senza
//! decimali, l'euro con due decimali, come in Microsoft Money 2000 ITA.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

/// Importo monetario in centesimi (1/100 di unità).
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money(pub i64);

impl Money {
    pub const ZERO: Money = Money(0);

    pub const fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    /// Da unità intere (es. 4.500.000 lire) a centesimi.
    pub const fn from_units(units: i64) -> Self {
        Money(units * 100)
    }

    /// Da unità frazionarie (euro 12,34) arrotondando al centesimo.
    pub fn from_float(units: f64) -> Self {
        Money((units * 100.0).round() as i64)
    }

    pub const fn cents(self) -> i64 {
        self.0
    }

    pub fn units(self) -> f64 {
        self.0 as f64 / 100.0
    }

    pub fn abs(self) -> Self {
        Money(self.0.abs())
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Percentuale (arrotondata al centesimo più vicino).
    pub fn percent(self, pct: f64) -> Self {
        Money(((self.0 as f64) * pct / 100.0).round() as i64)
    }

    /// Moltiplicazione per quantità frazionaria (quote, ore, km).
    pub fn mul_f64(self, qty: f64) -> Self {
        Money(((self.0 as f64) * qty).round() as i64)
    }

    /// Converte in un'altra valuta con tasso espresso come unità per 1 unità base.
    pub fn convert(self, rate: f64) -> Self {
        Money(((self.0 as f64) * rate).round() as i64)
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0 + rhs.0)
    }
}
impl AddAssign for Money {
    fn add_assign(&mut self, rhs: Money) {
        self.0 += rhs.0;
    }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, rhs: Money) -> Money {
        Money(self.0 - rhs.0)
    }
}
impl SubAssign for Money {
    fn sub_assign(&mut self, rhs: Money) {
        self.0 -= rhs.0;
    }
}
impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}
impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, |a, b| a + b)
    }
}
impl fmt::Debug for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Money({})", self.0)
    }
}

/// Prezzo unitario di un titolo in millesimi (1/1000 di unità).
///
/// Le quotazioni hanno tre decimali (13,878) e il centesimo le arrotonderebbe:
/// 72 quote varrebbero 999,36 invece di 999,22. Il tipo tiene il millesimo e
/// `value` è l'unico punto in cui un prezzo diventa denaro, perché è lì che la
/// precisione deve fermarsi ai centesimi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Price(pub i64);

impl Price {
    pub const ZERO: Price = Price(0);

    /// Da millesimi: è la forma che il database conserva.
    pub const fn from_milli(milli: i64) -> Self {
        Price(milli)
    }

    /// Da unità con tre decimali (13,878).
    pub fn from_float(units: f64) -> Self {
        Price((units * 1000.0).round() as i64)
    }

    /// Da un importo in centesimi: un prezzo scritto come denaro resta fedele.
    pub const fn from_money(value: Money) -> Self {
        Price(value.0 * 10)
    }

    pub const fn milli(self) -> i64 {
        self.0
    }

    pub fn units(self) -> f64 {
        self.0 as f64 / 1000.0
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Valore in denaro di `shares` quote a questo prezzo. È l'unica
    /// moltiplicazione prezzo × quote dell'applicazione.
    pub fn value(self, shares: f64) -> Money {
        Money((self.0 as f64 * shares / 10.0).round() as i64)
    }

    /// Lo stesso prezzo come importo, per i punti che parlano solo di soldi.
    pub fn money(self) -> Money {
        Money((self.0 as f64 / 10.0).round() as i64)
    }
}

impl Sub for Price {
    type Output = Price;
    fn sub(self, rhs: Price) -> Price {
        Price(self.0 - rhs.0)
    }
}

impl Neg for Price {
    type Output = Price;
    fn neg(self) -> Price {
        Price(-self.0)
    }
}

/// Formatta un importo secondo la valuta, con separatori italiani.
///
/// - `ITL`/`LIT`: `4.500.000,00 Lit` (come Microsoft Money 2000 italiano)
/// - `EUR`: `1.234,56 €` (Money italiano scrive la valuta dopo il numero)
/// - altre: `USD 1.234,56` (codice ISO)
pub fn format_money(value: Money, currency: &str) -> String {
    let no_decimals = matches!(currency, "JPY");
    let negative = value.0 < 0;
    let cents = value.0.abs();
    let units = cents / 100;
    let frac = cents % 100;
    let mut int_part = units.to_string();
    // separatore delle migliaia italiano: punto ogni tre cifre
    let mut grouped = String::new();
    while int_part.len() > 3 {
        let split = int_part.len() - 3;
        grouped.insert_str(0, &format!(".{}", &int_part[split..]));
        int_part.truncate(split);
    }
    grouped.insert_str(0, &int_part);
    let number = if no_decimals {
        grouped
    } else {
        format!("{},{}", grouped, format!("{:02}", frac))
    };
    let sign = if negative { "-" } else { "" };
    match currency {
        "ITL" | "LIT" => format!("{}{} Lit", sign, number),
        "EUR" => format!("{}{} €", sign, number),
        other => format!("{}{} {}", sign, other, number),
    }
}

/// Formattazione compatta per grafici e riepiloghi (`1,2 Mln`, `350 mila`).
pub fn format_compact(value: Money, currency: &str) -> String {
    let units = value.units();
    let abs = units.abs();
    if abs >= 1_000_000_000.0 {
        format!("{:.1} Mld {}", units / 1_000_000_000.0, currency)
    } else if abs >= 1_000_000.0 {
        format!("{:.1} Mln {}", units / 1_000_000.0, currency)
    } else if abs >= 1_000.0 {
        format!("{:.0} mila {}", units / 1_000.0, currency)
    } else {
        format_money(value, currency)
    }
}

/// Interpreta un importo digitato in formato italiano o internazionale.
///
/// Accetta `1.234.567`, `1.234,56`, `1234.56`, `-12,5`, `L. 4.500.000`, `€ 1.234,56`.
pub fn parse_amount(input: &str) -> Option<Money> {
    let cleaned = input
        .trim()
        .replace("L.", "")
        .replace('€', "")
        .replace('$', "")
        .replace(' ', "")
        .replace('\u{a0}', "");
    if cleaned.is_empty() {
        return None;
    }
    let negative = cleaned.starts_with('-') || (cleaned.starts_with('(') && cleaned.ends_with(')'));
    let body = cleaned.trim_start_matches('-').trim_matches(|c| c == '(' || c == ')');
    let normalized = if body.contains(',') {
        body.replace('.', "").replace(',', ".")
    } else if body.matches('.').count() > 1 {
        body.replace('.', "")
    } else if let Some(pos) = body.find('.') {
        let decimals = body.len() - pos - 1;
        if decimals == 3 && pos > 0 {
            body.replace('.', "")
        } else {
            body.to_string()
        }
    } else {
        body.to_string()
    };
    normalized.parse::<f64>().ok().map(|v| Money::from_float(if negative { -v } else { v }))
}

/// Interpreta un prezzo con tre decimali (`13,878`, `745,990`, `€ 13,878`).
///
/// Un prezzo non è denaro: passarlo da `parse_amount` lo arrotonderebbe al
/// centesimo e 13,878 diventerebbe 13,88. Il millesimo è la precisione che
/// quotazioni e archivio usano, quindi il prezzo si legge qui.
pub fn parse_price(input: &str) -> Option<Price> {
    let cleaned = input
        .trim()
        .replace("L.", "")
        .replace('€', "")
        .replace('$', "")
        .replace(' ', "")
        .replace('\u{a0}', "");
    if cleaned.is_empty() {
        return None;
    }
    let negative = cleaned.starts_with('-');
    let body = cleaned.trim_start_matches('-');
    // Con la virgola i punti sono migliaia (`1.234,567`); senza, il punto è
    // il separatore decimale (`13.878`).
    let normalized = if body.contains(',') {
        body.replace('.', "").replace(',', ".")
    } else {
        body.to_string()
    };
    normalized
        .parse::<f64>()
        .ok()
        .map(|v| Price::from_float(if negative { -v } else { v }))
}

/// Interpreta un numero decimale (tassi, quote) in formato italiano.
pub fn parse_decimal(input: &str) -> Option<f64> {
    let cleaned = input.trim().replace(' ', "").replace('%', "");
    if cleaned.contains(',') {
        cleaned.replace('.', "").replace(',', ".").parse().ok()
    } else {
        cleaned.parse().ok()
    }
}

/// Simbolo breve di una valuta.
pub fn currency_symbol(currency: &str) -> &'static str {
    match currency {
        "ITL" | "LIT" => "L.",
        "EUR" => "€",
        "USD" => "$",
        "GBP" => "£",
        "CHF" => "CHF",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formattazione_lira_senza_decimali() {
        assert_eq!(
            format_money(Money::from_units(4_500_000), "ITL"),
            "4.500.000,00 Lit"
        );
        assert_eq!(format_money(Money::from_cents(-123_456), "ITL"), "-1.234,56 Lit");
        assert_eq!(format_money(Money::ZERO, "ITL"), "0,00 Lit");
    }

    #[test]
    fn il_prezzo_conserva_il_millesimo() {
        assert_eq!(parse_price("13,878"), Some(Price::from_milli(13_878)));
        assert_eq!(parse_price("745,990"), Some(Price::from_milli(745_990)));
        assert_eq!(parse_price("13.878"), Some(Price::from_milli(13_878)));
        assert_eq!(parse_price("€ 1.234,567"), Some(Price::from_milli(1_234_567)));
        assert_eq!(parse_price("-2,5"), Some(Price::from_milli(-2_500)));
        // Un prezzo in centesimi resta un prezzo, non un importo arrotondato.
        assert_eq!(parse_price("13,88").map(Price::milli), Some(13_880));
        assert_eq!(parse_price("  "), None);
    }

    #[test]
    fn formattazione_euro_con_decimali() {
        assert_eq!(format_money(Money::from_cents(123_456), "EUR"), "1.234,56 €");
        assert_eq!(format_money(Money::from_cents(5), "EUR"), "0,05 €");
        assert_eq!(format_money(Money::from_cents(-5), "EUR"), "-0,05 €");
    }

    #[test]
    fn parsing_importi_italiani() {
        assert_eq!(parse_amount("1.234,56"), Some(Money::from_cents(123456)));
        assert_eq!(parse_amount("L. 4.500.000"), Some(Money::from_units(4_500_000)));
        assert_eq!(parse_amount("-12,5"), Some(Money::from_cents(-1250)));
        assert_eq!(parse_amount("1234.56"), Some(Money::from_cents(123456)));
        assert_eq!(parse_amount("1.234"), Some(Money::from_units(1234)));
        assert_eq!(parse_decimal("6,5"), Some(6.5));
    }

    /// Un prezzo tiene il millesimo: 72 quote a 13,878 valgono 999,22 e non
    /// 999,36, che è quello che darebbe l'arrotondamento al centesimo.
    #[test]
    fn il_prezzo_conserva_il_millesimo_fino_al_centesimo_del_valore() {
        let price = Price::from_float(13.878);
        assert_eq!(price.milli(), 13_878);
        assert_eq!(price.value(72.0), Money::from_cents(99_922));
        assert_eq!(Price::from_float(744.870).value(22.0), Money::from_cents(1_638_714));
        assert_eq!(Price::from_float(13.878).money(), Money::from_cents(1_388));
        assert_eq!(Price::from_money(Money::from_cents(1_388)), Price::from_float(13.88));
    }

    #[test]
    fn aritmetica_intera() {
        let mut total = Money::ZERO;
        for _ in 0..3 {
            total += Money::from_cents(3333);
        }
        assert_eq!(total, Money::from_cents(9999));
        assert_eq!(total.percent(10.0), Money::from_cents(1000));
        assert_eq!(Money::from_float(12.345), Money::from_cents(1235));
    }
}
