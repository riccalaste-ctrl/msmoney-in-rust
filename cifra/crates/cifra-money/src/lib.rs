//! Denaro esatto per Cifra.
//!
//! Regole (ADR 0003, `docs/DOMAIN.md` §2):
//! - `Money { minor: i64, currency: Currency }`: importi in **unità minori intere**.
//! - Prezzi, quantità e tassi sono `Decimal` e non vivono qui.
//! - Si arrotonda **solo** all'ultimo passaggio, con una [`RoundingPolicy`] esplicita.
//! - Nessun `f32`/`f64` attraversa questo crate.
//!
//! Formattazione: `1.234,56 €` (separatore migliaia `.`, decimale `,`, spazio
//! unificatore prima del simbolo). Parsing tollerante all'input italiano.

#![forbid(unsafe_code)]

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// Errori di `cifra-money`. Ogni variante è un errore dell'utente o un limite
/// aritmetico: mai un panico.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// Codice valuta non ISO 4217 o non supportato.
    #[error("valuta non riconosciuta: {0}")]
    UnknownCurrency(String),
    /// Operazione tra valute diverse senza cambio esplicito.
    #[error("valute diverse: {0} e {1}")]
    CurrencyMismatch(String, String),
    /// Testo non interpretabile come importo.
    #[error("importo non valido: {0}")]
    InvalidAmount(String),
    /// Somma o moltiplicazione fuori dall'intervallo `i64`.
    #[error("overflow aritmetico")]
    Overflow,
    /// Ripartizione con pesi vuoti o tutti nulli.
    #[error("rapporti di ripartizione non validi")]
    InvalidAllocation,
    /// Scala della valuta fuori dall'intervallo ammesso (0..=6).
    #[error("scala non valida per la valuta {0}")]
    InvalidScale(String),
}

/// Valuta ISO 4217 con la sua scala (numero di decimali dell'unità minore).
///
/// La serializzazione è la stringa del codice (`"EUR"`), così i DTO restano
/// leggibili e stabili nei binding TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Currency {
    code: [u8; 3],
    scale: u8,
}

impl Currency {
    const fn new(code: &str, scale: u8) -> Self {
        let b = code.as_bytes();
        Self {
            code: [b[0], b[1], b[2]],
            scale,
        }
    }

    pub const EUR: Self = Self::new("EUR", 2);
    pub const USD: Self = Self::new("USD", 2);
    pub const GBP: Self = Self::new("GBP", 2);
    pub const CHF: Self = Self::new("CHF", 2);
    pub const SEK: Self = Self::new("SEK", 2);
    pub const NOK: Self = Self::new("NOK", 2);
    pub const DKK: Self = Self::new("DKK", 2);
    pub const PLN: Self = Self::new("PLN", 2);
    pub const CZK: Self = Self::new("CZK", 2);
    pub const HUF: Self = Self::new("HUF", 2);
    pub const CAD: Self = Self::new("CAD", 2);
    pub const AUD: Self = Self::new("AUD", 2);
    pub const JPY: Self = Self::new("JPY", 0);
    pub const KRW: Self = Self::new("KRW", 0);
    pub const CNY: Self = Self::new("CNY", 2);
    pub const HKD: Self = Self::new("HKD", 2);
    pub const SGD: Self = Self::new("SGD", 2);
    pub const INR: Self = Self::new("INR", 2);
    pub const BRL: Self = Self::new("BRL", 2);
    pub const MXN: Self = Self::new("MXN", 2);
    pub const ZAR: Self = Self::new("ZAR", 2);
    pub const TRY: Self = Self::new("TRY", 2);
    pub const ILS: Self = Self::new("ILS", 2);
    pub const NZD: Self = Self::new("NZD", 2);

    /// Valute supportate dalla versione 1. Elenco chiuso e testato: aggiungerne
    /// una richiede una riga in `DEPENDENCIES.md` solo se cambia la libreria.
    pub const ALL: [Self; 24] = [
        Self::EUR,
        Self::USD,
        Self::GBP,
        Self::CHF,
        Self::SEK,
        Self::NOK,
        Self::DKK,
        Self::PLN,
        Self::CZK,
        Self::HUF,
        Self::CAD,
        Self::AUD,
        Self::JPY,
        Self::KRW,
        Self::CNY,
        Self::HKD,
        Self::SGD,
        Self::INR,
        Self::BRL,
        Self::MXN,
        Self::ZAR,
        Self::TRY,
        Self::ILS,
        Self::NZD,
    ];

    /// Codice ISO a tre lettere.
    pub fn code(&self) -> &str {
        std::str::from_utf8(&self.code).unwrap_or("XXX")
    }

    /// Numero di decimali dell'unità minore (EUR = 2, JPY = 0).
    pub fn scale(&self) -> u8 {
        self.scale
    }

    /// Fattore di conversione unità maggiore → minore (`10^scale`).
    pub fn minor_factor(&self) -> i64 {
        10_i64.pow(u32::from(self.scale))
    }

    /// Simbolo per la UI italiana.
    pub fn symbol(&self) -> &str {
        match self.code() {
            "EUR" => "€",
            "USD" => "$",
            "GBP" => "£",
            "JPY" => "¥",
            "KRW" => "₩",
            "INR" => "₹",
            "BRL" => "R$",
            _ => self.code(),
        }
    }

    /// Costruisce una valuta dal codice, senza distinzione di maiuscole.
    pub fn from_code(code: &str) -> Result<Self, MoneyError> {
        let code = code.trim();
        if code.len() != 3 || !code.is_ascii() {
            return Err(MoneyError::UnknownCurrency(code.to_string()));
        }
        let upper = code.to_ascii_uppercase();
        Self::ALL
            .into_iter()
            .find(|c| c.code() == upper)
            .ok_or_else(|| MoneyError::UnknownCurrency(code.to_string()))
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl Serialize for Currency {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Currency {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        Currency::from_code(&code).map_err(serde::de::Error::custom)
    }
}

/// Politica di arrotondamento. Non esiste un default implicito nel codice di
/// calcolo: chi arrotonda la dichiara (il default del crate è half-even sui totali).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RoundingPolicy {
    /// Metà al pari: 2,5 → 2; 3,5 → 4. Default sui totali.
    #[default]
    HalfEven,
    /// Metà per eccesso: 2,5 → 3.
    HalfUp,
    /// Metà per difetto: 2,5 → 2.
    HalfDown,
    /// Verso zero (troncamento).
    TowardZero,
    /// Lontano da zero.
    AwayFromZero,
    /// Sempre per eccesso.
    Up,
    /// Sempre per difetto.
    Down,
}

impl RoundingPolicy {
    fn strategy(self) -> RoundingStrategy {
        match self {
            Self::HalfEven => RoundingStrategy::MidpointNearestEven,
            Self::HalfUp => RoundingStrategy::MidpointAwayFromZero,
            Self::HalfDown => RoundingStrategy::MidpointTowardZero,
            Self::TowardZero => RoundingStrategy::ToZero,
            Self::AwayFromZero => RoundingStrategy::AwayFromZero,
            Self::Up => RoundingStrategy::ToPositiveInfinity,
            Self::Down => RoundingStrategy::ToNegativeInfinity,
        }
    }
}

/// Importo esatto in unità minori di una valuta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    minor: i64,
    currency: Currency,
}

impl Money {
    /// Importo da unità minori (centesimi per EUR).
    pub const fn from_minor(minor: i64, currency: Currency) -> Self {
        Self { minor, currency }
    }

    /// Zero nella valuta indicata.
    pub const fn zero(currency: Currency) -> Self {
        Self { minor: 0, currency }
    }

    pub const fn minor(&self) -> i64 {
        self.minor
    }

    pub const fn currency(&self) -> Currency {
        self.currency
    }

    pub const fn is_zero(&self) -> bool {
        self.minor == 0
    }

    pub const fn is_negative(&self) -> bool {
        self.minor < 0
    }

    pub const fn is_positive(&self) -> bool {
        self.minor > 0
    }

    /// Importo come `Decimal` in unità maggiori. È l'unico ponte ammesso verso
    /// prezzi e tassi: nessuna operazione finanziaria passa da `f64`.
    pub fn to_decimal(&self) -> Decimal {
        Decimal::from_i128_with_scale(i128::from(self.minor), u32::from(self.currency.scale()))
    }

    /// Costruisce un importo da unità maggiori, arrotondando **una sola volta**
    /// con la politica dichiarata.
    pub fn from_major(
        value: Decimal,
        currency: Currency,
        policy: RoundingPolicy,
    ) -> Result<Self, MoneyError> {
        let minor = round_decimal(value, currency, policy)?;
        Ok(Self { minor, currency })
    }

    /// Somma controllata. Valute diverse sono un errore, mai una conversione implicita.
    pub fn checked_add(&self, other: Self) -> Result<Self, MoneyError> {
        self.ensure_same(other)?;
        let minor = self
            .minor
            .checked_add(other.minor)
            .ok_or(MoneyError::Overflow)?;
        Ok(Self {
            minor,
            currency: self.currency,
        })
    }

    /// Differenza controllata.
    pub fn checked_sub(&self, other: Self) -> Result<Self, MoneyError> {
        self.ensure_same(other)?;
        let minor = self
            .minor
            .checked_sub(other.minor)
            .ok_or(MoneyError::Overflow)?;
        Ok(Self {
            minor,
            currency: self.currency,
        })
    }

    /// Negazione controllata (l'unico caso limite è `i64::MIN`).
    pub fn checked_neg(&self) -> Result<Self, MoneyError> {
        let minor = self.minor.checked_neg().ok_or(MoneyError::Overflow)?;
        Ok(Self {
            minor,
            currency: self.currency,
        })
    }

    /// Moltiplicazione per una quantità intera (es. numero di rate).
    pub fn checked_mul_int(&self, factor: i64) -> Result<Self, MoneyError> {
        let minor = self.minor.checked_mul(factor).ok_or(MoneyError::Overflow)?;
        Ok(Self {
            minor,
            currency: self.currency,
        })
    }

    /// Somma di un elenco, con valuta unica.
    pub fn sum<I: IntoIterator<Item = Money>>(
        currency: Currency,
        items: I,
    ) -> Result<Self, MoneyError> {
        let mut acc = Self::zero(currency);
        for item in items {
            acc = acc.checked_add(item)?;
        }
        Ok(acc)
    }

    /// Ripartizione esatta secondo pesi interi positivi (metodo del resto
    /// maggiore, deterministico). L'invariante — verificata con proptest — è:
    /// `Σ parti == totale` e ogni parte differisce dal valore ideale per meno di
    /// un'unità minore. Serve per split di movimenti, riparto spese e budget.
    pub fn allocate(&self, weights: &[u32]) -> Result<Vec<Money>, MoneyError> {
        if weights.is_empty() {
            return Err(MoneyError::InvalidAllocation);
        }
        let total_weight: i128 = weights.iter().map(|w| i128::from(*w)).sum();
        if total_weight == 0 {
            return Err(MoneyError::InvalidAllocation);
        }

        let amount = i128::from(self.minor);
        let sign = if amount < 0 { -1 } else { 1 };
        let absolute = amount.abs();

        let mut parts = Vec::with_capacity(weights.len());
        let mut remainders: Vec<(i128, usize)> = Vec::with_capacity(weights.len());
        for (index, weight) in weights.iter().enumerate() {
            let numerator = absolute * i128::from(*weight);
            parts.push(numerator / total_weight);
            remainders.push((numerator % total_weight, index));
        }

        let assigned: i128 = parts.iter().sum();
        let mut rest = absolute - assigned;
        // Il resto è sempre minore del numero di pesi: nessun ciclo lungo.
        remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut cursor = 0usize;
        while rest > 0 {
            let index = remainders[cursor % remainders.len()].1;
            parts[index] += 1;
            rest -= 1;
            cursor += 1;
        }

        parts
            .into_iter()
            .map(|part| {
                let minor = i64::try_from(part * sign).map_err(|_| MoneyError::Overflow)?;
                Ok(Self {
                    minor,
                    currency: self.currency,
                })
            })
            .collect()
    }

    /// Divide in `parts` quote uguali (resto distribuito dalla prima in poi).
    pub fn split(&self, parts: usize) -> Result<Vec<Money>, MoneyError> {
        if parts == 0 {
            return Err(MoneyError::InvalidAllocation);
        }
        let weights = vec![1_u32; parts];
        self.allocate(&weights)
    }

    fn ensure_same(&self, other: Self) -> Result<(), MoneyError> {
        if self.currency != other.currency {
            // Le stringhe sono `'static` perché il codice valuta vive nel tipo.
            return Err(MoneyError::CurrencyMismatch(
                self.currency.code().to_string(),
                other.currency.code().to_string(),
            ));
        }
        Ok(())
    }

    /// Formattazione italiana: `1.234,56 €`, negativo con segno meno.
    pub fn format_it(&self) -> String {
        let scale = usize::from(self.currency.scale());
        let absolute = self.minor.unsigned_abs();
        let factor = 10_u64.pow(u32::from(self.currency.scale()));
        let integer = absolute / factor;
        let fraction = absolute % factor;

        let digits = integer.to_string();
        let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
        for (index, ch) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                grouped.push('.');
            }
            grouped.push(ch);
        }

        let mut out = String::new();
        if self.minor < 0 {
            out.push('-');
        }
        out.push_str(&grouped);
        if scale > 0 {
            out.push(',');
            out.push_str(&format!("{:0width$}", fraction, width = scale));
        }
        out.push('\u{a0}');
        out.push_str(self.currency.symbol());
        out
    }

    /// Parsing tollerante dell'input italiano: `1.234,56`, `1234,56 €`,
    /// `-1.234,56`, `(1.234,56)`, `1.234` (migliaia) e `1234.56` (decimale).
    pub fn parse_it(text: &str, currency: Currency) -> Result<Self, MoneyError> {
        let raw = text.trim();
        if raw.is_empty() {
            return Err(MoneyError::InvalidAmount(text.to_string()));
        }

        let mut negative = false;
        let mut body = raw.to_string();
        if body.starts_with('(') && body.ends_with(')') {
            negative = true;
            body = body[1..body.len() - 1].to_string();
        }

        // Rimuove simboli, codici valuta, spazi (incluso NBSP) e separatori di
        // migliaia non ambigui; conserva cifre, segno, punto e virgola.
        let mut cleaned = String::with_capacity(body.len());
        let mut chars = body.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '0'..='9' | ',' | '.' => cleaned.push(ch),
                '-' | '+' => cleaned.push(ch),
                '\u{a0}' | ' ' | '\'' => {}
                '€' | '$' | '£' | '¥' | '₩' | '₹' => {}
                'E' | 'e' => {
                    // Codici ISO (EUR, USD, CHF…): consuma le tre lettere.
                    for _ in 0..2 {
                        if chars.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                            chars.next();
                        }
                    }
                }
                c if c.is_ascii_alphabetic() => {}
                _ => return Err(MoneyError::InvalidAmount(text.to_string())),
            }
        }

        if cleaned.starts_with('-') {
            negative = !negative;
            cleaned.remove(0);
        } else if cleaned.starts_with('+') {
            cleaned.remove(0);
        }

        if cleaned.is_empty() {
            return Err(MoneyError::InvalidAmount(text.to_string()));
        }

        // Sceglie il separatore decimale: l'ultimo tra `,` e `.` se ha 1–2 cifre
        // dopo di sé; altrimenti sono entrambi separatori di migliaia.
        let last_comma = cleaned.rfind(',');
        let last_dot = cleaned.rfind('.');
        let decimal_sep = match (last_comma, last_dot) {
            (Some(comma), Some(dot)) => {
                if comma > dot {
                    Some(',')
                } else {
                    Some('.')
                }
            }
            (Some(_), None) => Some(','),
            (None, Some(dot)) => {
                let decimals = cleaned.len() - dot - 1;
                if decimals <= 2 {
                    Some('.')
                } else {
                    None
                }
            }
            (None, None) => None,
        };

        let mut normalised = String::with_capacity(cleaned.len());
        for (index, ch) in cleaned.char_indices() {
            let is_decimal = decimal_sep
                .is_some_and(|sep| ch == sep && index == cleaned.rfind(sep).unwrap_or(usize::MAX));
            match ch {
                ',' | '.' if !is_decimal => {}
                ',' if is_decimal => normalised.push('.'),
                _ => normalised.push(ch),
            }
        }

        let value = Decimal::from_str(&normalised)
            .map_err(|_| MoneyError::InvalidAmount(text.to_string()))?;
        let value = if negative { -value } else { value };
        Money::from_major(value, currency, RoundingPolicy::HalfEven)
    }

    /// Interpreta un importo scritto come espressione, per il calcolo in linea
    /// del registro: `=120+45,5`, `=(1.000-250)*2`, `=-30/2`.
    ///
    /// Il parser accetta soltanto numeri, `+ - * /`, parentesi e spazi; i
    /// numeri seguono la convenzione italiana (`1.234,56`). Il risultato viene
    /// arrotondato **una sola volta** alla scala della valuta con half-even:
    /// nessun arrotondamento intermedio e nessun `f64`.
    pub fn parse_expression_it(text: &str, currency: Currency) -> Result<Self, MoneyError> {
        let mut parser = ExpressionParser::new(text)?;
        let value = parser.parse()?;
        Money::from_major(value, currency, RoundingPolicy::HalfEven)
    }
}

/// Parser ricorsivo di espressioni aritmetiche decimali. Non è un valutatore
/// generico: l'alfabeto è chiuso e ogni token sconosciuto è un errore.
struct ExpressionParser<'a> {
    chars: Vec<char>,
    position: usize,
    currency: &'a str,
}

impl<'a> ExpressionParser<'a> {
    fn new(text: &'a str) -> Result<Self, MoneyError> {
        let trimmed = text.trim();
        if trimmed.chars().count() > 200 {
            return Err(MoneyError::InvalidAmount(text.to_string()));
        }
        let body = trimmed.strip_prefix('=').unwrap_or(trimmed).trim();
        if body.is_empty() {
            return Err(MoneyError::InvalidAmount(text.to_string()));
        }
        Ok(Self {
            chars: body.chars().collect(),
            position: 0,
            currency: text,
        })
    }

    fn error(&self) -> MoneyError {
        MoneyError::InvalidAmount(self.currency.to_string())
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.position += 1;
        }
    }

    fn parse(&mut self) -> Result<Decimal, MoneyError> {
        let value = self.expression()?;
        self.skip_spaces();
        if self.position != self.chars.len() {
            return Err(self.error());
        }
        Ok(value)
    }

    fn expression(&mut self) -> Result<Decimal, MoneyError> {
        let mut value = self.term()?;
        loop {
            self.skip_spaces();
            match self.peek() {
                Some('+') => {
                    self.position += 1;
                    value = value
                        .checked_add(self.term()?)
                        .ok_or(MoneyError::Overflow)?;
                }
                Some('-') => {
                    self.position += 1;
                    value = value
                        .checked_sub(self.term()?)
                        .ok_or(MoneyError::Overflow)?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn term(&mut self) -> Result<Decimal, MoneyError> {
        let mut value = self.factor()?;
        loop {
            self.skip_spaces();
            match self.peek() {
                Some('*') => {
                    self.position += 1;
                    value = value
                        .checked_mul(self.factor()?)
                        .ok_or(MoneyError::Overflow)?;
                }
                Some('/') => {
                    self.position += 1;
                    let divisor = self.factor()?;
                    if divisor.is_zero() {
                        return Err(self.error());
                    }
                    value = value.checked_div(divisor).ok_or(MoneyError::Overflow)?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn factor(&mut self) -> Result<Decimal, MoneyError> {
        self.skip_spaces();
        match self.peek() {
            Some('+') => {
                self.position += 1;
                self.factor()
            }
            Some('-') => {
                self.position += 1;
                Ok(-self.factor()?)
            }
            Some('(') => {
                self.position += 1;
                let value = self.expression()?;
                self.skip_spaces();
                if self.peek() != Some(')') {
                    return Err(self.error());
                }
                self.position += 1;
                Ok(value)
            }
            _ => self.number(),
        }
    }

    fn number(&mut self) -> Result<Decimal, MoneyError> {
        self.skip_spaces();
        let start = self.position;
        while self
            .peek()
            .is_some_and(|ch| ch.is_ascii_digit() || ch == '.' || ch == ',')
        {
            self.position += 1;
        }
        if start == self.position {
            return Err(self.error());
        }
        let token: String = self.chars[start..self.position].iter().collect();
        if !token.chars().any(|ch| ch.is_ascii_digit()) {
            return Err(self.error());
        }
        let normalised = normalise_expression_number(&token).ok_or_else(|| self.error())?;
        Decimal::from_str(&normalised).map_err(|_| self.error())
    }
}

/// Converte un numero italiano in forma decimale canonica senza perdere cifre.
fn normalise_expression_number(token: &str) -> Option<String> {
    let last_comma = token.rfind(',');
    let last_dot = token.rfind('.');
    let decimal_sep = match (last_comma, last_dot) {
        (Some(comma), Some(dot)) => Some(if comma > dot { ',' } else { '.' }),
        (Some(_), None) => Some(','),
        (None, Some(dot)) => {
            let decimals = token.len() - dot - 1;
            if decimals <= 2 {
                Some('.')
            } else {
                None
            }
        }
        (None, None) => None,
    };
    let separator_index = decimal_sep.and_then(|sep| token.rfind(sep));
    let mut output = String::with_capacity(token.len());
    for (index, ch) in token.char_indices() {
        match ch {
            ',' | '.' if Some(index) == separator_index => output.push('.'),
            ',' | '.' => {}
            ch if ch.is_ascii_digit() => output.push(ch),
            _ => return None,
        }
    }
    Some(output)
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_it())
    }
}

/// Arrotonda un decimale alla scala della valuta e restituisce le unità minori.
/// Formula: `minor = round(value × 10^scale)` con la politica indicata.
pub fn round_decimal(
    value: Decimal,
    currency: Currency,
    policy: RoundingPolicy,
) -> Result<i64, MoneyError> {
    if currency.scale() > 6 {
        return Err(MoneyError::InvalidScale(currency.code().to_string()));
    }
    let rounded = value.round_dp_with_strategy(u32::from(currency.scale()), policy.strategy());
    let scaled = rounded * Decimal::from(currency.minor_factor());
    scaled.to_i64().ok_or(MoneyError::Overflow)
}

/// Totali per valuta: un conto può avere saldi in più valute senza conversioni
/// implicite. Usato da rendiconti e patrimonio.
pub fn totals_by_currency<'a, I>(items: I) -> BTreeMap<Currency, Money>
where
    I: IntoIterator<Item = &'a Money>,
{
    let mut totals: BTreeMap<Currency, Money> = BTreeMap::new();
    for item in items {
        let entry = totals
            .entry(item.currency())
            .or_insert_with(|| Money::zero(item.currency()));
        if let Ok(sum) = entry.checked_add(*item) {
            *entry = sum;
        }
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn golden_domain_2_salary_posting_pair_sums_to_zero() {
        // DOMAIN §3: stipendio 2.000,00 € → +200.000 / −200.000 centesimi.
        let dare = Money::from_minor(200000, Currency::EUR);
        let avere = Money::from_minor(-200000, Currency::EUR);
        assert_eq!(dare.checked_add(avere).unwrap().minor(), 0);
        assert_eq!(dare.to_string(), "2.000,00\u{a0}€");
    }

    #[test]
    fn parses_italian_amounts() {
        let eur = Currency::EUR;
        assert_eq!(Money::parse_it("1.234,56", eur).unwrap().minor(), 123456);
        assert_eq!(Money::parse_it("1.234,56 €", eur).unwrap().minor(), 123456);
        assert_eq!(Money::parse_it("-1.234,56", eur).unwrap().minor(), -123456);
        assert_eq!(Money::parse_it("(1.234,56)", eur).unwrap().minor(), -123456);
        assert_eq!(Money::parse_it("1234.56", eur).unwrap().minor(), 123456);
        assert_eq!(Money::parse_it("1.234", eur).unwrap().minor(), 123400);
        assert_eq!(Money::parse_it("12", eur).unwrap().minor(), 1200);
        assert_eq!(Money::parse_it("0,5", eur).unwrap().minor(), 50);
        assert!(Money::parse_it("", eur).is_err());
        assert!(Money::parse_it("abc", eur).is_err());
    }

    #[test]
    fn parses_inline_expressions_with_italian_numbers() {
        let eur = Currency::EUR;
        assert_eq!(
            Money::parse_expression_it("=120+45,5", eur)
                .unwrap()
                .minor(),
            16550
        );
        assert_eq!(
            Money::parse_expression_it(" = (1.000 + 234,56) * 2 ", eur)
                .unwrap()
                .minor(),
            246912
        );
        assert_eq!(
            Money::parse_expression_it("=-30/2", eur).unwrap().minor(),
            -1500
        );
        assert_eq!(
            Money::parse_expression_it("=10/4", eur).unwrap().minor(),
            250
        );
        assert_eq!(
            Money::parse_expression_it("=2,345", eur).unwrap().minor(),
            234
        );
        assert!(Money::parse_expression_it("=1/0", eur).is_err());
        assert!(Money::parse_expression_it("=1+", eur).is_err());
        assert!(Money::parse_expression_it("=(1+2", eur).is_err());
        assert!(Money::parse_expression_it("=abc", eur).is_err());
        assert!(Money::parse_expression_it("=2**3", eur).is_err());
    }

    #[test]
    fn formats_with_thousands_and_symbol() {
        assert_eq!(
            Money::from_minor(123456, Currency::EUR).format_it(),
            "1.234,56\u{a0}€"
        );
        assert_eq!(
            Money::from_minor(-5, Currency::EUR).format_it(),
            "-0,05\u{a0}€"
        );
        assert_eq!(
            Money::from_minor(100000, Currency::JPY).format_it(),
            "100.000\u{a0}¥"
        );
    }

    #[test]
    fn rejects_cross_currency_sums() {
        let eur = Money::from_minor(100, Currency::EUR);
        let usd = Money::from_minor(100, Currency::USD);
        assert!(matches!(
            eur.checked_add(usd),
            Err(MoneyError::CurrencyMismatch(_, _))
        ));
    }

    #[test]
    fn allocation_has_no_lost_cent() {
        // 100,00 € in tre parti: 33,34 / 33,33 / 33,33.
        let total = Money::from_minor(10000, Currency::EUR);
        let parts = total.allocate(&[1, 1, 1]).unwrap();
        assert_eq!(parts.iter().map(Money::minor).sum::<i64>(), 10000);
        assert_eq!(parts[0].minor(), 3334);
        assert_eq!(parts[1].minor(), 3333);
        // Importo negativo: il segno si conserva su tutte le parti.
        let negative = Money::from_minor(-1000, Currency::EUR);
        let parts = negative.allocate(&[2, 1]).unwrap();
        assert_eq!(parts.iter().map(Money::minor).sum::<i64>(), -1000);
        assert!(parts.iter().all(Money::is_negative));
    }

    #[test]
    fn rounding_policies_are_explicit() {
        let value = Decimal::from_str("2.345").unwrap();
        assert_eq!(
            round_decimal(value, Currency::EUR, RoundingPolicy::HalfEven).unwrap(),
            234
        );
        assert_eq!(
            round_decimal(value, Currency::EUR, RoundingPolicy::HalfUp).unwrap(),
            235
        );
        let value = Decimal::from_str("2.355").unwrap();
        assert_eq!(
            round_decimal(value, Currency::EUR, RoundingPolicy::HalfEven).unwrap(),
            236
        );
        let value = Decimal::from_str("-2.344").unwrap();
        assert_eq!(
            round_decimal(value, Currency::EUR, RoundingPolicy::TowardZero).unwrap(),
            -234
        );
    }

    #[test]
    fn currency_serde_is_iso_code() {
        let json = serde_json::to_string(&Currency::EUR).unwrap();
        assert_eq!(json, "\"EUR\"");
        let back: Currency = serde_json::from_str("\"eur\"").unwrap();
        assert_eq!(back, Currency::EUR);
    }

    proptest! {
        #[test]
        fn allocation_preserves_total_and_spread(
            minor in -1000000_i64..1000000,
            weights in proptest::collection::vec(1_u32..1000, 1..12),
        ) {
            let total = Money::from_minor(minor, Currency::EUR);
            let parts = total.allocate(&weights).unwrap();
            prop_assert_eq!(parts.iter().map(Money::minor).sum::<i64>(), minor);
            let weight_sum: i128 = weights.iter().map(|w| i128::from(*w)).sum();
            for (part, weight) in parts.iter().zip(&weights) {
                // |parte × Σpesi − totale × peso| < Σpesi  ⇔  scarto < 1 unità minore.
                let scaled = i128::from(part.minor()) * weight_sum
                    - i128::from(minor) * i128::from(*weight);
                prop_assert!(scaled.abs() < weight_sum);
            }
        }

        #[test]
        fn add_sub_roundtrip(a in -100000000_i64..100000000, b in -100000000_i64..100000000) {
            let x = Money::from_minor(a, Currency::EUR);
            let y = Money::from_minor(b, Currency::EUR);
            prop_assert_eq!(x.checked_add(y).unwrap().checked_sub(y).unwrap(), x);
        }

        #[test]
        fn format_parse_roundtrip(minor in -9999999999_i64..9999999999) {
            let money = Money::from_minor(minor, Currency::EUR);
            let parsed = Money::parse_it(&money.format_it(), Currency::EUR).unwrap();
            prop_assert_eq!(parsed, money);
        }
    }
}
