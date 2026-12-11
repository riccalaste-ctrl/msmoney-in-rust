//! Grammatica locale per testo e voce. Regole deterministiche, nessuna rete e
//! nessun modello esterno: "12 euro bar Visa ieri" diventa importo, esercente,
//! conto probabile e data.
//!
//! La stessa grammatica vive nel webview (`src/grammar.ts`) per l'anteprima nel
//! browser. La versione di riferimento è questa: i test stanno qui.

use crate::error::MobileError;
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

/// Risultato dell'interpretazione di una frase. Non è ancora un evento: la UI
/// mostra sempre questi campi prima del salvataggio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedCapture {
    /// Importo in unità minime; negativo per una uscita.
    pub amount_minor: i64,
    pub currency: String,
    pub merchant: Option<String>,
    pub account_hint: Option<String>,
    pub category_hint: Option<String>,
    pub occurred_at: DateTime<Utc>,
    /// Vero se la frase contiene parole da entrata (stipendio, accredito).
    pub income: bool,
    pub raw: String,
}

const INCOME_WORDS: [&str; 6] = [
    "stipendio",
    "accredito",
    "accredit",
    "entrata",
    "rimborso",
    "incasso",
];

const ACCOUNT_WORDS: [(&str, &str); 6] = [
    ("visa", "Carta Visa"),
    ("mastercard", "Carta Mastercard"),
    ("maestro", "Carta Maestro"),
    ("bancomat", "Bancomat"),
    ("paypal", "PayPal"),
    ("contanti", "Contanti"),
];

const CATEGORIES: [(&str, &str); 8] = [
    ("bar", "Bar e caffè"),
    ("caffè", "Bar e caffè"),
    ("caffe", "Bar e caffè"),
    ("supermercato", "Alimentari"),
    ("spesa", "Alimentari"),
    ("benzina", "Trasporti"),
    ("taxi", "Trasporti"),
    ("farmacia", "Salute"),
];

const STOPWORDS: [&str; 32] = [
    "il", "lo", "la", "i", "gli", "le", "un", "uno", "una", "di", "da", "al", "alla", "del",
    "della", "con", "per", "e", "a", "in", "su", "ieri", "oggi", "carta", "totale", "importo",
    "pagato", "speso", "via", "pagamento", "bonifico", "acquisto",
];

fn strip_thousands(text: &str) -> String {
    let mut out = text.to_string();
    if out.contains(',') && out.contains('.') {
        out = out.replace('.', "");
    }
    out.replace(',', ".")
}

fn parse_amount(token: &str) -> Option<f64> {
    let cleaned: String = token
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
        .collect();
    if cleaned.is_empty() || !cleaned.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let normalized = strip_thousands(&cleaned);
    normalized.parse::<f64>().ok()
}

fn currency_of(text: &str, default: &str) -> String {
    let lower = text.to_lowercase();
    if lower.contains('€') || lower.contains("euro") || lower.contains("eur") {
        return "EUR".to_string();
    }
    if lower.contains('$') || lower.contains("dollari") || lower.contains("usd") {
        return "USD".to_string();
    }
    if lower.contains("chf") || lower.contains("franchi") {
        return "CHF".to_string();
    }
    if lower.contains('£') || lower.contains("gbp") || lower.contains("sterline") {
        return "GBP".to_string();
    }
    default.to_string()
}

fn parse_relative_date(text: &str, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let lower = text.to_lowercase();
    if lower.contains("l'altro ieri") || lower.contains("altroieri") {
        return Some(now - Duration::days(2));
    }
    if lower.contains("ieri") {
        return Some(now - Duration::days(1));
    }
    if lower.contains("oggi") {
        return Some(now);
    }
    // "il 12/10" oppure "12-10-2026"
    for token in text.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| !c.is_ascii_digit() && c != '/' && c != '-');
        let parts: Vec<&str> = cleaned.split(['/', '-']).collect();
        if parts.len() == 2 {
            if let (Ok(day), Ok(month)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                if let Some(date) = NaiveDate::from_ymd_opt(now.year(), month, day) {
                    return date.and_hms_opt(12, 0, 0).map(|time| Utc.from_utc_datetime(&time));
                }
            }
        }
        if parts.len() == 3 {
            if let (Ok(day), Ok(month), Ok(year)) = (
                parts[0].parse::<u32>(),
                parts[1].parse::<u32>(),
                parts[2].parse::<i32>(),
            ) {
                if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                    return date.and_hms_opt(12, 0, 0).map(|time| Utc.from_utc_datetime(&time));
                }
            }
        }
    }
    None
}

/// Come [`parse_text`], con `now` uguale all'ora corrente.
pub fn parse_text_now(raw: &str, default_currency: &str) -> Result<ParsedCapture, MobileError> {
    parse_text(raw, Utc::now(), default_currency)
}

/// Interpreta una frase. Errore solo se non c'è nessun importo.
pub fn parse_text(
    raw: &str,
    now: DateTime<Utc>,
    default_currency: &str,
) -> Result<ParsedCapture, MobileError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(MobileError::InvalidEvent("testo vuoto"));
    }

    // Sceglie il numero più probabile: vicino a "totale" o alla valuta, con i
    // decimali, e in caso di parità l'ultimo. Così uno scontrino non usa il
    // numero civico come importo.
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut best: Option<(usize, f64, i32)> = None;
    for (index, token) in tokens.iter().enumerate() {
        // Evita di leggere "12/10" come importo.
        if token.contains('/') || token.contains('-') {
            continue;
        }
        let Some(value) = parse_amount(token) else { continue };
        let mut score = 1;
        if token.contains(',') || token.contains('.') {
            score += 1;
        }
        let previous = tokens
            .get(index.wrapping_sub(1))
            .filter(|_| index > 0)
            .map(|word| word.to_lowercase())
            .unwrap_or_default();
        let next = tokens
            .get(index + 1)
            .map(|word| word.to_lowercase())
            .unwrap_or_default();
        if ["totale", "importo", "speso", "pagato"].contains(&previous.as_str())
            || ["€", "euro", "eur", "usd", "chf", "gbp"]
                .iter()
                .any(|word| next.contains(word))
        {
            score += 2;
        }
        if best.is_none_or(|(_, _, current)| score >= current) {
            best = Some((index, value, score));
        }
    }

    let (amount_index, value) = best
        .map(|(index, value, _)| (index, value))
        .ok_or(MobileError::InvalidEvent("importo non riconosciuto"))?;
    let amount_index = Some(amount_index);
    let lower = text.to_lowercase();
    let income = INCOME_WORDS.iter().any(|word| lower.contains(word));

    let mut merchant_words: Vec<String> = Vec::new();
    for (index, token) in text.split_whitespace().enumerate() {
        if Some(index) == amount_index {
            continue;
        }
        let clean = token
            .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != 'è');
        if clean.is_empty() {
            continue;
        }
        let word = clean.to_lowercase();
        if STOPWORDS.contains(&word.as_str()) {
            continue;
        }
        if ACCOUNT_WORDS.iter().any(|(key, _)| word.contains(key)) {
            continue;
        }
        if ["euro", "eur", "usd", "chf", "gbp", "dollari", "sterline", "franchi"]
            .contains(&word.as_str())
        {
            continue;
        }
        if parse_amount(clean).is_some() {
            continue;
        }
        merchant_words.push(clean.to_string());
    }

    let merchant = if merchant_words.is_empty() {
        None
    } else {
        let joined = merchant_words.join(" ");
        let mut chars = joined.chars();
        let capitalized = match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => joined,
        };
        Some(capitalized.chars().take(120).collect())
    };

    let account_hint = ACCOUNT_WORDS
        .iter()
        .find(|(key, _)| lower.contains(key))
        .map(|(_, label)| label.to_string());

    let category_hint = CATEGORIES
        .iter()
        .find(|(key, _)| lower.contains(key))
        .map(|(_, label)| label.to_string());

    let minor = (value * 100.0).round() as i64;
    let signed = if income { minor.abs() } else { -minor.abs() };

    Ok(ParsedCapture {
        amount_minor: signed,
        currency: currency_of(text, default_currency),
        merchant,
        account_hint,
        category_hint,
        occurred_at: parse_relative_date(text, now).unwrap_or(now),
        income,
        raw: text.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, 18, 0, 0).unwrap()
    }

    #[test]
    fn legge_importo_esercente_conto_e_data() {
        let parsed = parse_text("12 euro bar Visa ieri", now(), "EUR").unwrap();
        assert_eq!(parsed.amount_minor, -1200);
        assert_eq!(parsed.currency, "EUR");
        assert_eq!(parsed.merchant.as_deref(), Some("Bar"));
        assert_eq!(parsed.account_hint.as_deref(), Some("Carta Visa"));
        assert_eq!(parsed.occurred_at, now() - Duration::days(1));
        assert!(!parsed.income);
    }

    #[test]
    fn capisce_la_virgola_e_i_contanti() {
        let parsed = parse_text("caffè 1,20 contanti", now(), "EUR").unwrap();
        assert_eq!(parsed.amount_minor, -120);
        assert_eq!(parsed.merchant.as_deref(), Some("Caffè"));
        assert_eq!(parsed.account_hint.as_deref(), Some("Contanti"));
        assert_eq!(parsed.category_hint.as_deref(), Some("Bar e caffè"));
    }

    #[test]
    fn riconosce_una_entrata() {
        let parsed = parse_text("stipendio 1.450,00 euro", now(), "EUR").unwrap();
        assert_eq!(parsed.amount_minor, 145_000);
        assert!(parsed.income);
        assert_eq!(parsed.merchant.as_deref(), Some("Stipendio"));
    }

    #[test]
    fn usa_il_cambio_quando_manca_la_valuta() {
        let parsed = parse_text("benzina 50", now(), "CHF").unwrap();
        assert_eq!(parsed.amount_minor, -5000);
        assert_eq!(parsed.currency, "CHF");
        assert_eq!(parsed.category_hint.as_deref(), Some("Trasporti"));
    }

    #[test]
    fn legge_una_data_esplicita() {
        let parsed = parse_text("pizzeria 22,50 il 12/10", now(), "EUR").unwrap();
        assert_eq!(parsed.amount_minor, -2250);
        assert_eq!(parsed.occurred_at.format("%d/%m/%Y").to_string(), "12/10/2026");
    }

    #[test]
    fn su_uno_scontrino_usa_il_totale_non_il_civico() {
        let parsed = parse_text(
            "BAR ROMA Via Nazionale 4 10/12/2026 Totale 12,40 EUR",
            now(),
            "EUR",
        )
        .unwrap();
        assert_eq!(parsed.amount_minor, -1240);
        assert!(!parsed.merchant.as_deref().unwrap_or("").contains("Totale"));
    }

    #[test]
    fn non_usa_carta_come_esercente() {
        let parsed = parse_text("supermercato 47,90 carta visa oggi", now(), "EUR").unwrap();
        assert_eq!(parsed.merchant.as_deref(), Some("Supermercato"));
        assert_eq!(parsed.account_hint.as_deref(), Some("Carta Visa"));
    }

    #[test]
    fn rifiuta_un_testo_senza_importo() {
        assert!(parse_text("bar roma", now(), "EUR").is_err());
    }
}
