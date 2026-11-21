//! qif.rs — import/export del formato QIF (Quicken Interchange Format).
//!
//! Money 2000 importava ed esportava QIF senza componenti esterni. Questo
//! modulo implementa il formato direttamente in Rust: date italiane
//! (`GG/MM/AAAA`) e internazionali, importi con virgola o punto, categorie,
//! trasferimenti tra conti, assegni e operazioni frazionate (`S`/`$`/`E`).
//!
//! Nessuna dipendenza da Quicken, Jet, MDAC o Internet Explorer.

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::NaiveDate;

use crate::model::{AccountKind, Transaction, TxFilter};
use crate::money::{parse_amount, Money};
use crate::storage::Db;

/// Una riga di dettaglio di un'operazione frazionata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QifSplit {
    pub category: String,
    pub memo: String,
    pub amount: Option<Money>,
}

/// Un record QIF completo (terminato da `^`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QifRecord {
    pub date: Option<NaiveDate>,
    pub amount: Option<Money>,
    pub payee: String,
    pub memo: String,
    pub category: String,
    pub number: String,
    pub cleared: bool,
    pub splits: Vec<QifSplit>,
}

/// Esito dell'importazione, mostrato all'utente.
#[derive(Clone, Debug, Default)]
pub struct QifImportReport {
    pub account: String,
    pub inserted: usize,
    pub skipped: usize,
    pub unknown_categories: usize,
    pub transfers: usize,
}

fn parse_date(raw: &str) -> Option<NaiveDate> {
    let cleaned = raw.trim().replace(['\'', '.', '-'], "/");
    if cleaned.len() >= 10 && cleaned.as_bytes().get(4) == Some(&b'/') {
        if let Ok(d) = NaiveDate::parse_from_str(&cleaned[..10], "%Y/%m/%d") {
            return Some(d);
        }
    }
    let parts: Vec<&str> = cleaned.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() != 3 {
        return None;
    }
    let a: u32 = parts[0].trim().parse().ok()?;
    let b: u32 = parts[1].trim().parse().ok()?;
    let mut year: i32 = parts[2].trim().parse().ok()?;
    if year < 100 {
        year += if year < 70 { 2000 } else { 1900 };
    }
    // Money italiano scrive GG/MM/AAAA; QIF statunitense MM/GG/AAAA.
    // Se il primo campo non può essere un mese, è sicuramente il giorno.
    let (day, month) = if a > 12 && b <= 12 {
        (a, b)
    } else if b > 12 && a <= 12 {
        (b, a)
    } else {
        (a, b)
    };
    NaiveDate::from_ymd_opt(year, month, day)
}

fn parse_money(raw: &str) -> Option<Money> {
    parse_amount(raw)
}

/// Legge un testo QIF e restituisce i record riconosciuti.
pub fn parse(content: &str) -> Vec<QifRecord> {
    let mut records = Vec::new();
    let mut current = QifRecord::default();
    let mut has_data = false;
    let mut last_split: Option<usize> = None;
    // Blocco `!Account`: è un'intestazione, non un'operazione. Contiene le righe
    // `N<nome>` e `T<tipo>` che senza questo stato verrebbero lette come numero
    // d'assegno e importo, producendo una riga fantasma a ogni conto.
    let mut in_account_block = false;

    for raw_line in content.lines() {
        let line = raw_line.trim_end_matches('\r');
        let mut chars = line.chars();
        let Some(code) = chars.next() else { continue };
        let value = chars.as_str().trim().to_string();
        match code {
            '!' => {
                // Intestazione !Type:Bank / !Account / !Option:AutoSwitch
                in_account_block = value.eq_ignore_ascii_case("Account");
                has_data = false;
                current = QifRecord::default();
                last_split = None;
            }
            '^' => {
                if in_account_block {
                    in_account_block = false;
                } else if has_data {
                    records.push(std::mem::take(&mut current));
                } else {
                    current = QifRecord::default();
                }
                has_data = false;
                last_split = None;
            }
            _ if in_account_block => {
                // `N` e `T` dell'intestazione conto: nome e tipo del conto.
            }
            'D' => {
                current.date = parse_date(&value);
                has_data = true;
            }
            'T' | 'U' => {
                current.amount = parse_money(&value);
                has_data = true;
            }
            'P' => {
                current.payee = value;
                has_data = true;
            }
            'M' => {
                current.memo = value;
                has_data = true;
            }
            'L' => {
                current.category = value;
                has_data = true;
            }
            'N' => {
                current.number = value;
                has_data = true;
            }
            'C' => {
                current.cleared = matches!(value.as_str(), "*" | "c" | "C" | "X" | "x");
                has_data = true;
            }
            'S' => {
                current.splits.push(QifSplit {
                    category: value,
                    ..Default::default()
                });
                last_split = Some(current.splits.len() - 1);
                has_data = true;
            }
            '$' => {
                if let Some(i) = last_split {
                    current.splits[i].amount = parse_money(&value);
                }
                has_data = true;
            }
            'E' => {
                if let Some(i) = last_split {
                    current.splits[i].memo = value;
                }
                has_data = true;
            }
            _ => {}
        }
    }
    if has_data {
        records.push(current);
    }
    records
}

fn resolve_category(
    db: &Db,
    cache: &mut HashMap<String, Option<i64>>,
    name: &str,
) -> Option<i64> {
    let key = name.trim().to_lowercase();
    if let Some(found) = cache.get(&key) {
        return *found;
    }
    let id = db
        .categories()
        .ok()
        .and_then(|cats| {
            cats.into_iter()
                .find(|c| c.name.trim().to_lowercase() == key)
                .map(|c| c.id)
        });
    cache.insert(key, id);
    id
}

/// Importa un file QIF nel conto indicato.
pub fn import(db: &mut Db, path: &Path, account_id: i64) -> Result<QifImportReport> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("lettura QIF non riuscita: {}", path.display()))?;
    let records = parse(&content);
    let accounts = db.accounts()?;
    let account = accounts
        .iter()
        .find(|a| a.id == account_id)
        .or_else(|| accounts.first())
        .context("nessun conto disponibile per l'importazione")?
        .clone();
    let account_names: HashMap<String, i64> = accounts
        .iter()
        .map(|a| (a.name.trim().to_lowercase(), a.id))
        .collect();
    let mut cache: HashMap<String, Option<i64>> = HashMap::new();
    let mut report = QifImportReport {
        account: account.name.clone(),
        ..Default::default()
    };

    for record in records {
        let Some(date) = record.date else {
            report.skipped += 1;
            continue;
        };
        let mut rows: Vec<(String, String, Money)> = Vec::new();
        if record.splits.is_empty() {
            if let Some(amount) = record.amount {
                rows.push((
                    record.category.clone(),
                    record.memo.clone(),
                    amount,
                ));
            }
        } else {
            for split in &record.splits {
                let amount = split.amount.or(record.amount);
                if let Some(amount) = amount {
                    rows.push((split.category.clone(), split.memo.clone(), amount));
                }
            }
        }
        if rows.is_empty() {
            report.skipped += 1;
            continue;
        }

        for (category, memo, amount) in rows {
            let mut tx = Transaction::new(account.id, date, amount);
            tx.payee = record.payee.clone();
            tx.memo = if memo.is_empty() { record.memo.clone() } else { memo };
            tx.number = record.number.clone();
            tx.cleared = record.cleared;

            let cat = category.trim();
            if let Some(name) = cat.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                if let Some(id) = account_names.get(&name.trim().to_lowercase()) {
                    tx.transfer_account_id = Some(*id);
                    report.transfers += 1;
                }
            } else if !cat.is_empty() && cat != "--Split--" {
                match resolve_category(db, &mut cache, cat) {
                    Some(id) => tx.category_id = Some(id),
                    None => report.unknown_categories += 1,
                }
            }
            db.save_transaction(&mut tx)?;
            report.inserted += 1;
        }
    }
    Ok(report)
}

/// Il tipo di conto nel dialetto QIF: è quello che Money scrive nell'`!Account`
/// e nella sezione `!Type`. Se non corrisponde, l'importatore scarta il file o
/// crea un conto del tipo sbagliato.
fn tipo_qif(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Bank => "Bank",
        AccountKind::Cash => "Cash",
        AccountKind::CreditCard => "CCard",
        AccountKind::Loan => "Oth L",
        AccountKind::Investment => "Invst",
        AccountKind::Asset => "Oth A",
        AccountKind::Invoice => "Oth A",
    }
}

fn format_date(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

fn clean(value: &str) -> String {
    value.replace(['\r', '\n'], " ")
}

/// Esporta le operazioni in QIF. Con `account_id` esporta solo quel conto.
pub fn export(db: &Db, path: &Path, account_id: Option<i64>) -> Result<usize> {
    let filter = TxFilter {
        account_id,
        ..Default::default()
    };
    let mut views = db.transactions(&filter)?;
    views.sort_by_key(|v| (v.tx.date, v.tx.id));

    // L'intestazione `!Account` è obbligatoria perché Money sappia dove mettere
    // i movimenti: senza, l'importatore non riconosce il file e non importa
    // nulla. Il tipo (`T`) e la sezione (`!Type`) devono essere coerenti col
    // conto, altrimenti Money classifica il conto come investimento di
    // monitoraggio e scarta le operazioni.
    let conto = match account_id {
        Some(id) => db.account(id).ok().flatten(),
        None => None,
    };
    let (tipo_qif, nome_conto) = match &conto {
        Some(conto) => (tipo_qif(conto.kind), conto.name.clone()),
        None => ("Bank", String::new()),
    };
    let mut out = String::new();
    if !nome_conto.is_empty() {
        out.push_str("!Account\n");
        out.push_str(&format!("N{}\n", clean(&nome_conto)));
        out.push_str(&format!("T{tipo_qif}\n"));
        out.push_str("^\n");
    }
    out.push_str(&format!("!Type:{tipo_qif}\n"));
    let mut count = 0usize;
    for view in views {
        let tx = view.tx;
        out.push_str(&format!("D{}\n", format_date(tx.date)));
        out.push_str(&format!("T{:.2}\n", tx.amount.units()));
        if !tx.payee.is_empty() {
            out.push_str(&format!("P{}\n", clean(&tx.payee)));
        }
        if !tx.memo.is_empty() {
            out.push_str(&format!("M{}\n", clean(&tx.memo)));
        }
        if !tx.number.is_empty() {
            out.push_str(&format!("N{}\n", clean(&tx.number)));
        }
        if let Some(account) = tx.transfer_account_id.and_then(|id| db.account(id).ok().flatten()) {
            out.push_str(&format!("L[{}]\n", clean(&account.name)));
        } else if let Some(category) = tx
            .category_id
            .and_then(|id| db.categories().ok().and_then(|c| c.into_iter().find(|c| c.id == id)))
        {
            out.push_str(&format!("L{}\n", clean(&category.name)));
        }
        if tx.cleared {
            out.push_str("C*\n");
        }
        out.push_str("^\n");
        count += 1;
    }
    std::fs::write(path, out)
        .with_context(|| format!("scrittura QIF non riuscita: {}", path.display()))?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_italiane_e_americane() {
        assert_eq!(
            parse_date("15/08/2000"),
            NaiveDate::from_ymd_opt(2000, 8, 15)
        );
        assert_eq!(
            parse_date("8/15/2000"),
            NaiveDate::from_ymd_opt(2000, 8, 15)
        );
        assert_eq!(
            parse_date("2000-08-15"),
            NaiveDate::from_ymd_opt(2000, 8, 15)
        );
    }

    #[test]
    fn importi_con_virgola_e_punto() {
        assert_eq!(parse_money("-1.234,56").unwrap().units(), -1234.56);
        assert_eq!(parse_money("1234.56").unwrap().units(), 1234.56);
        assert_eq!(parse_money("4.500.000").unwrap().units(), 4_500_000.0);
    }

    #[test]
    fn legge_record_e_frazioni() {
        let qif = "!Type:Bank\nD15/08/2000\nT-120,00\nPSupermercato\nMSpesa settimanale\nC*\n^\n\
                   !Type:Bank\nD16/08/2000\nT-100,00\nPAffitto\nL--Split--\nS Casa\n$ -70,00\n\
                   E Affitto\nS Bolletta\n$ -30,00\n^\n";
        let records = parse(qif);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].payee, "Supermercato");
        assert!(records[0].cleared);
        assert_eq!(records[0].amount.unwrap().units(), -120.0);
        assert_eq!(records[1].splits.len(), 2);
        assert_eq!(records[1].splits[0].category, "Casa");
        assert_eq!(records[1].splits[1].amount.unwrap().units(), -30.0);
    }

    #[test]
    fn importa_esporta_roundtrip() {
        let mut db = Db::memory(false).expect("db");
        let mut acc = crate::model::Account::new("Conto QIF", crate::model::AccountKind::Bank);
        db.save_account(&mut acc).expect("conto");
        let dir = std::env::temp_dir().join("money_qif_test");
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("in.qif");
        std::fs::write(
            &input,
            "!Type:Bank\nD15/08/2000\nT-120,00\nPSupermercato\nLAlimentari\n^\n\
             D16/08/2000\nT1000,00\nPStipendio\nLReddito\n^\n",
        )
        .unwrap();
        let report = import(&mut db, &input, acc.id).expect("import");
        assert_eq!(report.inserted, 2);
        assert_eq!(db.transactions(&TxFilter::default()).unwrap().len(), 2);

        let output = dir.join("out.qif");
        let n = export(&db, &output, Some(acc.id)).expect("export");
        assert_eq!(n, 2);
        let text = std::fs::read_to_string(&output).unwrap();
        assert!(text.contains("PSupermercato"));
        assert!(text.contains("D15/08/2000"));
        assert_eq!(parse(&text).len(), 2);
    }
}
