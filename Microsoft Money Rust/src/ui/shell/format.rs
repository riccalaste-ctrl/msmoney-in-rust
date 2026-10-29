//! format — come il guscio scrive importi, prezzi e date.
//!
//! È l'unico posto che conosce le convenzioni italiane dell'originale: punto
//! per le migliaia, virgola per i decimali, valuta dell'archivio. Le pagine
//! chiamano queste funzioni invece di comporre stringhe per conto loro.

use super::*;

pub(super) fn money(app: &MoneyApp, value: Money) -> String {
    format_money(value, &app.settings_currency)
}

/// Divide un importo formattato in numero e valuta, come li disegna Money
/// nell'elenco dei conti: «-1.146.600.000,00 Lit» diventa numero e «Lit» (e
/// «649,28 €» diventa «649,28» e «€»), così la valuta può andare a capo
/// quando la colonna è stretta.
pub(super) fn split_amount(shown: &str, currency: &str) -> (String, String) {
    match currency {
        "ITL" | "LIT" => match shown.strip_suffix(" Lit") {
            Some(number) => (number.to_string(), "Lit".to_string()),
            None => (shown.to_string(), String::new()),
        },
        "EUR" => match shown.strip_suffix(" €") {
            Some(number) => (number.to_string(), "€".to_string()),
            None => (shown.to_string(), String::new()),
        },
        other => {
            let prefix = format!("{other} ");
            match shown.strip_prefix(&prefix) {
                Some(number) => (number.to_string(), other.to_string()),
                None => (shown.to_string(), String::new()),
            }
        }
    }
}

/// Prezzo di un titolo come lo mostrava Money: tre decimali, punto per le
/// migliaia, virgola per i decimali ("12.000,000").
pub(super) fn price_number(value: Money) -> String {
    let units = value.units();
    let negative = units < 0.0;
    let cents = (units.abs() * 1000.0).round() as i64;
    let whole = cents / 1000;
    let frac = cents % 1000;
    let mut digits = whole.to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let cut = digits.len() - 3;
        grouped.insert_str(0, &format!(".{}", &digits[cut..]));
        digits.truncate(cut);
    }
    grouped.insert_str(0, &digits);
    format!("{}{},{:03}", if negative { "-" } else { "" }, grouped, frac)
}

/// Prezzo con la valuta dell'archivio: «Lit12.000,000» in lire, «€ 12.000,000»
/// in euro. La «Lit» fissa mentiva sugli archivi in euro.
pub(super) fn price_text(value: Money, currency: &str) -> String {
    let number = price_number(value);
    match currency {
        "ITL" | "LIT" => format!("Lit{number}"),
        "EUR" | "€" => format!("€ {number}"),
        other => format!("{other} {number}"),
    }
}

pub(super) fn date_it(d: NaiveDate) -> String {
    format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
}

pub(super) fn month_label(month: &str) -> String {
    const NAMES: [&str; 12] = [
        "Gennaio", "Febbraio", "Marzo", "Aprile", "Maggio", "Giugno", "Luglio", "Agosto",
        "Settembre", "Ottobre", "Novembre", "Dicembre",
    ];
    let mut parts = month.split('-');
    let year = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(2000);
    let m = parts.next().and_then(|v| v.parse::<usize>().ok()).unwrap_or(1);
    format!("{} {}", NAMES[m.saturating_sub(1).min(11)], year)
}

pub(super) fn shift_month(month: &str, delta: i32) -> String {
    let mut parts = month.split('-');
    let year = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(2000);
    let m = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(1);
    let total = year * 12 + (m - 1) + delta;
    format!("{:04}-{:02}", total.div_euclid(12), total.rem_euclid(12) + 1)
}

pub(super) fn days_in_month(month: &str) -> i32 {
    let mut parts = month.split('-');
    let year = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(2000);
    let m = parts.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
    let (ny, nm) = if m == 12 { (year + 1, 1) } else { (year, m + 1) };
    let first = NaiveDate::from_ymd_opt(year, m, 1).unwrap_or_else(|| chrono::Local::now().date_naive());
    let next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap_or(first);
    (next - first).num_days() as i32
}

pub(super) fn month_num(month: &str) -> i32 {
    month
        .split('-')
        .nth(1)
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il prezzo dei titoli ha tre decimali, come nell'originale, ma la
    /// valuta è quella dell'archivio: «Lit» su un file in lire, «€» su uno in
    /// euro. Prima la «Lit» era fissa e su un archivio in euro mentiva.
    #[test]
    fn il_prezzo_mostra_la_valuta_dell_archivio() {
        assert_eq!(price_text(Money::from_cents(74487), "EUR"), "€ 744,870");
        assert_eq!(price_text(Money::from_cents(1_200_000), "ITL"), "Lit12.000,000");
    }

    /// L'elenco conti scrive la valuta dopo il numero («649,28 €»); la
    /// separazione serve al caso in cui l'importo non sta nella colonna e la
    /// valuta va a capo da sola.
    #[test]
    fn l_elenco_conti_separa_la_valuta_che_segue_il_numero() {
        assert_eq!(split_amount("649,28 €", "EUR"), ("649,28".into(), "€".into()));
        assert_eq!(split_amount("-5,00 €", "EUR"), ("-5,00".into(), "€".into()));
        assert_eq!(split_amount("Lit12.000,000", "ITL"), ("Lit12.000,000".into(), "".into()));
        assert_eq!(split_amount("4.500,00 Lit", "ITL"), ("4.500,00".into(), "Lit".into()));
    }
}
