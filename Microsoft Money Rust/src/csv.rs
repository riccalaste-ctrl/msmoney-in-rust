//! csv.rs — importazione delle operazioni da un foglio di calcolo.
//!
//! Il formato è lo stesso prodotto da `Db::export_csv` (separatore `;`,
//! intestazione italiana, importi con virgola), ma il lettore accetta anche
//! file con separatore virgola, intestazioni inglesi e colonne in ordine
//! diverso. Senza intestazione si assume `Data;Descrizione;Importo;Memo`.

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::NaiveDate;

use crate::model::Transaction;
use crate::money::Money;
use crate::storage::Db;

/// Esito dell'importazione di un foglio di calcolo.
#[derive(Clone, Debug, Default)]
pub struct CsvImportReport {
    pub account: String,
    pub inserted: usize,
    pub skipped: usize,
    pub unknown_categories: usize,
    pub rows: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Column {
    Date,
    Account,
    Description,
    Category,
    Amount,
    Memo,
    Number,
    Cleared,
}

/// Divide una riga rispettando le virgolette doppie.
fn split_row(line: &str, delimiter: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted => {
                if chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            }
            '"' => quoted = true,
            c if c == delimiter && !quoted => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            c => current.push(c),
        }
    }
    fields.push(current.trim().to_string());
    fields
}

/// Sceglie il separatore contando quelli fuori dalle virgolette.
fn detect_delimiter(line: &str) -> char {
    let (mut semi, mut comma, mut tab) = (0usize, 0usize, 0usize);
    let mut quoted = false;
    for ch in line.chars() {
        match ch {
            '"' => quoted = !quoted,
            ';' if !quoted => semi += 1,
            ',' if !quoted => comma += 1,
            '\t' if !quoted => tab += 1,
            _ => {}
        }
    }
    if tab > semi && tab > comma {
        '\t'
    } else if comma > semi {
        ','
    } else {
        ';'
    }
}

fn column_for(name: &str) -> Option<Column> {
    let key = name
        .trim()
        .trim_matches('"')
        .to_lowercase()
        .replace(['à', 'è', 'é', 'ì', 'ò', 'ù'], "a");
    match key.as_str() {
        "data" | "date" | "data operazione" => Some(Column::Date),
        "conto" | "account" | "conto di addebito" => Some(Column::Account),
        "descrizione" | "description" | "beneficiario" | "payee" | "nome" => {
            Some(Column::Description)
        }
        "categoria" | "category" => Some(Column::Category),
        "importo" | "amount" | "valore" => Some(Column::Amount),
        "memo" | "nota" | "note" | "annotazioni" => Some(Column::Memo),
        "numero" | "number" | "assegno" | "check" => Some(Column::Number),
        "riconciliata" | "cleared" | "riconciliato" => Some(Column::Cleared),
        _ => None,
    }
}

/// Mappa delle colonne: per intestazione oppure, senza intestazione, per
/// posizione (`Data;Descrizione;Importo;Memo`).
fn column_map(header: &[String]) -> (HashMap<Column, usize>, bool) {
    let mut map = HashMap::new();
    for (i, name) in header.iter().enumerate() {
        if let Some(col) = column_for(name) {
            map.entry(col).or_insert(i);
        }
    }
    let has_header = map.contains_key(&Column::Date) && map.contains_key(&Column::Amount);
    if !has_header {
        map.clear();
        map.insert(Column::Date, 0);
        map.insert(Column::Description, 1);
        map.insert(Column::Amount, 2);
        map.insert(Column::Memo, 3);
    }
    (map, has_header)
}

/// Interpreta una data nel formato italiano o ISO.
fn parse_date(value: &str) -> Option<NaiveDate> {
    let v = value.trim().trim_matches('"');
    for fmt in ["%d/%m/%Y", "%d-%m-%Y", "%Y-%m-%d", "%d/%m/%y", "%d.%m.%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(v, fmt) {
            return Some(d);
        }
    }
    None
}

/// Interpreta `1.234,56`, `1234,56`, `-123.45`, `(123,45)`.
fn parse_amount(value: &str) -> Option<Money> {
    let raw = value.trim().trim_matches('"').replace(' ', "");
    if raw.is_empty() {
        return None;
    }
    let negative = raw.starts_with('-') || (raw.starts_with('(') && raw.ends_with(')'));
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    let (int_part, frac_part) = if cleaned.contains(',') {
        let mut parts = cleaned.rsplitn(2, ',');
        let frac = parts.next().unwrap_or("").to_string();
        let int = parts.next().unwrap_or("").replace('.', "");
        (int, frac)
    } else if cleaned.matches('.').count() > 1 {
        // Solo separatori delle migliaia: 1.234.567
        (cleaned.replace('.', ""), "0".to_string())
    } else {
        let mut parts = cleaned.rsplitn(2, '.');
        let frac = parts.next().unwrap_or("").to_string();
        let int = parts.next().unwrap_or("").to_string();
        (int, frac)
    };
    let int_value: i64 = if int_part.is_empty() {
        0
    } else {
        int_part.parse().ok()?
    };
    let mut frac = frac_part;
    frac.truncate(2);
    while frac.len() < 2 {
        frac.push('0');
    }
    let cents: i64 = frac.parse().ok()?;
    let total = int_value.checked_mul(100)?.checked_add(cents)?;
    Some(Money::from_cents(if negative { -total } else { total }))
}

fn parse_cleared(value: &str) -> bool {
    matches!(
        value.trim().to_lowercase().as_str(),
        "s" | "si" | "sì" | "yes" | "y" | "1" | "true" | "riconciliata" | "riconciliato"
    )
}

/// Importa un file CSV nel conto indicato (o nel conto della colonna «Conto»).
pub fn import(db: &mut Db, path: &Path, account_id: i64) -> Result<CsvImportReport> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("lettura CSV non riuscita: {}", path.display()))?;
    let mut lines = content.lines().filter(|l| !l.trim().is_empty());
    let Some(first) = lines.next() else {
        return Ok(CsvImportReport::default());
    };
    let delimiter = detect_delimiter(first);
    let header = split_row(first, delimiter);
    let (map, has_header) = column_map(&header);
    let all_rows: Vec<&str> = if has_header {
        lines.collect()
    } else {
        std::iter::once(first).chain(lines).collect()
    };

    let accounts = db.accounts()?;
    let account = accounts
        .iter()
        .find(|a| a.id == account_id)
        .or_else(|| accounts.first())
        .context("nessun conto disponibile per l'importazione")?
        .clone();
    let by_name: HashMap<String, i64> = accounts
        .iter()
        .map(|a| (a.name.trim().to_lowercase(), a.id))
        .collect();
    let categories = db.categories()?;
    let mut cat_cache: HashMap<String, Option<i64>> = HashMap::new();
    let mut report = CsvImportReport {
        account: account.name.clone(),
        ..Default::default()
    };

    for line in all_rows {
        let fields = split_row(line, delimiter);
        let get = |col: Column| -> &str {
            map.get(&col)
                .and_then(|i| fields.get(*i))
                .map(|s| s.as_str())
                .unwrap_or("")
        };
        let Some(date) = parse_date(get(Column::Date)) else {
            report.skipped += 1;
            continue;
        };
        let Some(amount) = parse_amount(get(Column::Amount)) else {
            report.skipped += 1;
            continue;
        };
        if amount.is_zero() {
            report.skipped += 1;
            continue;
        }
        report.rows += 1;

        let target = {
            let name = get(Column::Account).trim().to_lowercase();
            if name.is_empty() {
                account.id
            } else {
                *by_name.get(&name).unwrap_or(&account.id)
            }
        };
        let mut tx = Transaction::new(target, date, amount);
        tx.payee = get(Column::Description).trim().to_string();
        tx.memo = get(Column::Memo).trim().to_string();
        tx.number = get(Column::Number).trim().to_string();
        tx.cleared = parse_cleared(get(Column::Cleared));

        let category = get(Column::Category).trim();
        if !category.is_empty() {
            let key = category.to_lowercase();
            let id = *cat_cache.entry(key.clone()).or_insert_with(|| {
                categories
                    .iter()
                    .find(|c| c.name.trim().to_lowercase() == key)
                    .map(|c| c.id)
            });
            match id {
                Some(id) => tx.category_id = Some(id),
                None => {
                    // Una categoria sconosciuta non deve fermare l'importazione:
                    // la categoria si può assegnare dopo dal registro.
                    report.unknown_categories += 1;
                }
            }
        }
        db.save_transaction(&mut tx)?;
        report.inserted += 1;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_csv(name: &str, content: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(name);
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        path
    }

    #[test]
    fn importa_il_formato_esportato() {
        let mut db = Db::memory(true).unwrap();
        let before = db.snapshot().unwrap().tx_count;
        let path = temp_csv(
            "money_csv_export.csv",
            "Data;Conto;Descrizione;Categoria;Importo;Memo;Numero;Riconciliata\n\
             01/02/2026;Fondo cassa;Pane;Alimentari;-12,50;spesa;42;Sì\n\
             02/02/2026;Fondo cassa;Stipendio;Stipendi;2.000,00;;;No\n",
        );
        let report = import(&mut db, &path, 1).unwrap();
        assert_eq!(report.inserted, 2);
        assert_eq!(report.skipped, 0);
        let after = db.snapshot().unwrap().tx_count;
        assert_eq!(after, before + 2);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn separatore_virgola_e_virgolette() {
        let mut db = Db::memory(true).unwrap();
        let path = temp_csv(
            "money_csv_comma.csv",
            "Date,Description,Amount,Memo\n\
             2026-03-04,\"Acquisto, negozio\",-45.90,prova\n",
        );
        let report = import(&mut db, &path, 1).unwrap();
        assert_eq!(report.inserted, 1);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn righe_non_valide_ignorate() {
        let mut db = Db::memory(true).unwrap();
        let path = temp_csv(
            "money_csv_bad.csv",
            "Data;Descrizione;Importo;Memo\n\
             non-una-data;X;10,00;;\n\
             05/05/2026;Zero;0,00;;\n\
             05/05/2026;Valida;-7,25;;\n",
        );
        let report = import(&mut db, &path, 1).unwrap();
        assert_eq!(report.inserted, 1);
        assert_eq!(report.skipped, 2);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn importi_italiani_e_parentesi() {
        assert_eq!(parse_amount("1.234,56"), Some(Money::from_cents(123456)));
        assert_eq!(parse_amount("-12,5"), Some(Money::from_cents(-1250)));
        assert_eq!(parse_amount("(99,99)"), Some(Money::from_cents(-9999)));
        assert_eq!(parse_amount("45.90"), Some(Money::from_cents(4590)));
    }
}
