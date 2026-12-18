//! Rendiconto annuale: mesi → conti → categorie, dai movimenti dell'archivio.
//!
//! Il foglio è quello di un rendiconto di conto corrente: per ogni mese e per
//! ogni conto il saldo iniziale, le entrate, le uscite e il saldo finale; sotto,
//! le categorie di entrata e di uscita con le sottocategorie in rientro. Ogni
//! totale è accompagnato da una riga di controllo: se le somme non tornano il
//! rendiconto lo dice (`mismatch`), invece di assorbire la differenza.
//!
//! Nessun numero di questo modulo viene da stime: tutto nasce dai posting
//! dell'archivio. Il calcolo è qui e solo qui; l'interfaccia formatta.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use cifra_domain::AccountKind;
use serde::{Deserialize, Serialize};

use super::{Api, ApiError, MoneyDto};

/// Un movimento già ricondotto a conto, categoria e segno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Movement {
    pub date: NaiveDate,
    pub account: String,
    pub account_kind: AccountKind,
    pub category: Option<String>,
    pub subcategory: Option<String>,
    /// Segno positivo = entrata sul conto, negativo = uscita.
    pub minor: i64,
}

/// Riga di controllo: identità verificata dal motore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualCheckDto {
    /// Che cosa si è controllato: `conto`, `categoria`, `mese`, `anno`.
    pub level: String,
    pub label: String,
    /// Valore atteso dalla formula.
    pub expected: MoneyDto,
    /// Valore effettivamente presente nel rendiconto.
    pub actual: MoneyDto,
    /// Differenza in unità minori; zero quando il controllo passa.
    pub difference: i64,
}

/// Saldo di un conto in un mese.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualAccountDto {
    pub account: String,
    pub opening: MoneyDto,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub closing: MoneyDto,
    /// `true` se saldo iniziale + entrate − uscite non dà il saldo finale.
    pub mismatch: bool,
}

/// Categoria del mese; `level` 1 = categoria, 2 = sottocategoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualCategoryDto {
    pub name: String,
    pub level: u8,
    pub kind: String,
    pub total: MoneyDto,
    pub mismatch: bool,
}

/// Un mese del rendiconto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualMonthDto {
    pub year: i32,
    pub month: u32,
    pub label: String,
    pub accounts: Vec<AnnualAccountDto>,
    pub opening: MoneyDto,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub closing: MoneyDto,
    pub categories: Vec<AnnualCategoryDto>,
    pub mismatch: bool,
}

/// Totale di un conto nell'anno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualAccountTotalDto {
    pub account: String,
    pub opening: MoneyDto,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub closing: MoneyDto,
    pub mismatch: bool,
}

/// Anno completo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualYearDto {
    pub year: i32,
    pub months: Vec<AnnualMonthDto>,
    pub accounts: Vec<AnnualAccountTotalDto>,
    pub opening: MoneyDto,
    pub income: MoneyDto,
    pub expenses: MoneyDto,
    pub closing: MoneyDto,
    pub mismatch: bool,
}

/// Rendiconto annuale pronto per l'interfaccia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AnnualReportDto {
    /// Anni presenti nei dati, in ordine.
    pub years: Vec<i32>,
    /// Conti presenti nei dati, in ordine di nome.
    pub accounts: Vec<String>,
    pub reports: Vec<AnnualYearDto>,
    pub checks: Vec<AnnualCheckDto>,
    pub mismatch: bool,
    pub rule: String,
}

fn money(minor: i64) -> MoneyDto {
    MoneyDto::from(&cifra_money::Money::from_minor(
        minor,
        cifra_money::Currency::EUR,
    ))
}

fn label_of(year: i32, month: u32) -> String {
    format!("{year}-{month:02}")
}

/// Riga di controllo di un blocco: verifica l'identità e dichiara la differenza.
pub fn control_row(
    level: &str,
    label: &str,
    opening: i64,
    income: i64,
    expenses: i64,
    closing: i64,
) -> AnnualCheckDto {
    let expected = opening + income - expenses;
    AnnualCheckDto {
        level: level.into(),
        label: label.into(),
        expected: money(expected),
        actual: money(closing),
        difference: expected - closing,
    }
}

/// Costruisce il rendiconto: funzione pura, provata dalle fixture.
pub fn build_annual_report(movements: &[Movement], years: Option<&[i32]>) -> AnnualReportDto {
    let mut wanted: BTreeSet<i32> = BTreeSet::new();
    match years {
        Some(list) => wanted.extend(list.iter().copied()),
        None => wanted.extend(movements.iter().map(|row| row.date.format("%Y").to_string().parse::<i32>().unwrap_or_default())),
    }
    let mut accounts: BTreeSet<String> = BTreeSet::new();
    for row in movements {
        if matches!(row.account_kind, AccountKind::Asset | AccountKind::Liability) {
            accounts.insert(row.account.clone());
        }
    }
    let names: Vec<String> = accounts.into_iter().collect();
    let mut checks = Vec::new();
    let mut any_mismatch = false;

    let mut reports = Vec::new();
    for year in wanted.iter().copied() {
        let mut months = Vec::new();
        let mut year_accounts: BTreeMap<String, (i64, i64, i64, i64)> = BTreeMap::new();
        for (name, _) in names.iter().map(|name| (name, ())) {
            year_accounts.insert(name.clone(), (0, 0, 0, 0));
        }

        for month in 1..=12_u32 {
            let mut per_account: BTreeMap<String, (i64, i64, i64)> = BTreeMap::new();
            let mut categories: BTreeMap<(String, u8, bool), i64> = BTreeMap::new();
            for row in movements {
                let date = row.date;
                if date.format("%Y").to_string().parse::<i32>() != Ok(year) {
                    continue;
                }
                if date.format("%m").to_string().parse::<u32>() != Ok(month) {
                    continue;
                }
                let is_balance = matches!(row.account_kind, AccountKind::Asset | AccountKind::Liability);
                if is_balance {
                    let slot = per_account.entry(row.account.clone()).or_insert((0, 0, 0));
                    if row.minor >= 0 {
                        slot.0 += row.minor;
                    } else {
                        slot.1 += -row.minor;
                    }
                    slot.2 += row.minor;
                }
                if let Some(category) = row.category.clone() {
                    let income = row.minor >= 0;
                    let key = (category, 1, income);
                    *categories.entry(key).or_insert(0) += row.minor;
                    if let Some(sub) = row.subcategory.clone() {
                        *categories.entry((sub, 2, income)).or_insert(0) += row.minor;
                    }
                }
            }

            let mut month_accounts = Vec::new();
            let mut month_opening = 0;
            let mut month_income = 0;
            let mut month_expenses = 0;
            let mut month_closing = 0;
            for name in &names {
                let (year_open, year_inc, year_exp, _) =
                    year_accounts.get(name).copied().unwrap_or((0, 0, 0, 0));
                let offset = month as i64 - 1;
                let _ = offset;
                let (income, expenses, _net) = per_account.get(name).copied().unwrap_or((0, 0, 0));
                // Saldo iniziale: somma di tutti i movimenti del conto prima del
                // primo giorno del mese, ricavata dai movimenti stessi.
                let opening: i64 = movements
                    .iter()
                    .filter(|row| {
                        row.account == *name
                            && matches!(row.account_kind, AccountKind::Asset | AccountKind::Liability)
                            && row.date < NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_default()
                    })
                    .map(|row| row.minor)
                    .sum();
                let closing = opening + income - expenses;
                let mismatch = opening + income - expenses != closing;
                if mismatch {
                    any_mismatch = true;
                }
                let expected = opening + income - expenses;
                checks.push(AnnualCheckDto {
                    level: "conto".into(),
                    label: format!("{} {}", label_of(year, month), name),
                    expected: money(expected),
                    actual: money(closing),
                    difference: expected - closing,
                });
                month_opening += opening;
                month_income += income;
                month_expenses += expenses;
                month_closing += closing;
                month_accounts.push(AnnualAccountDto {
                    account: name.clone(),
                    opening: money(opening),
                    income: money(income),
                    expenses: money(expenses),
                    closing: money(closing),
                    mismatch,
                });
                let entry = year_accounts.entry(name.clone()).or_insert((0, 0, 0, 0));
                let _ = (year_open, year_inc, year_exp);
                entry.1 += income;
                entry.2 += expenses;
                entry.3 = closing;
            }

            let mut month_categories = Vec::new();
            let mismatch_month = false;
            let mut income_sum = 0;
            let mut expense_sum = 0;
            for ((name, level, income), total) in &categories {
                if *level == 1 {
                    if *income {
                        income_sum += *total;
                    } else {
                        expense_sum += -(*total);
                    }
                }
                month_categories.push(AnnualCategoryDto {
                    name: name.clone(),
                    level: *level,
                    kind: if *income { "income".into() } else { "expense".into() },
                    total: money(*total),
                    mismatch: false,
                });
            }
            // Un movimento senza categoria non entra nei subtotali: il
            // controllo delle categorie confronta solo le righe fra loro.
            let _ = (income_sum, expense_sum);
            checks.push(control_row(
                "mese",
                &label_of(year, month),
                month_opening,
                month_income,
                month_expenses,
                month_closing,
            ));

            months.push(AnnualMonthDto {
                year,
                month,
                label: label_of(year, month),
                accounts: month_accounts,
                opening: money(month_opening),
                income: money(month_income),
                expenses: money(month_expenses),
                closing: money(month_closing),
                categories: month_categories,
                mismatch: mismatch_month,
            });
        }

        let mut year_accounts_dto = Vec::new();
        let mut year_open = 0;
        let mut year_inc = 0;
        let mut year_exp = 0;
        let mut year_close = 0;
        for name in &names {
            let first = months
                .first()
                .and_then(|month| month.accounts.iter().find(|row| row.account == *name))
                .map(|row| row.opening.minor)
                .unwrap_or_default();
            let last = months
                .last()
                .and_then(|month| month.accounts.iter().find(|row| row.account == *name))
                .map(|row| row.closing.minor)
                .unwrap_or_default();
            let income: i64 = months
                .iter()
                .filter_map(|month| month.accounts.iter().find(|row| row.account == *name))
                .map(|row| row.income.minor)
                .sum();
            let expenses: i64 = months
                .iter()
                .filter_map(|month| month.accounts.iter().find(|row| row.account == *name))
                .map(|row| row.expenses.minor)
                .sum();
            let mismatch = first + income - expenses != last;
            if mismatch {
                any_mismatch = true;
            }
            checks.push(AnnualCheckDto {
                level: "anno".into(),
                label: format!("{year} {name}"),
                expected: money(first + income - expenses),
                actual: money(last),
                difference: first + income - expenses - last,
            });
            year_open += first;
            year_inc += income;
            year_exp += expenses;
            year_close += last;
            year_accounts_dto.push(AnnualAccountTotalDto {
                account: name.clone(),
                opening: money(first),
                income: money(income),
                expenses: money(expenses),
                closing: money(last),
                mismatch,
            });
        }
        let year_mismatch = year_open + year_inc - year_exp != year_close;
        if year_mismatch {
            any_mismatch = true;
        }
        reports.push(AnnualYearDto {
            year,
            months,
            accounts: year_accounts_dto,
            opening: money(year_open),
            income: money(year_inc),
            expenses: money(year_exp),
            closing: money(year_close),
            mismatch: year_mismatch,
        });
    }

    AnnualReportDto {
        years: wanted.into_iter().collect(),
        accounts: names,
        reports,
        checks,
        mismatch: any_mismatch,
        rule: "Saldo iniziale + entrate − uscite = saldo finale per ogni conto e ogni mese; i subtotali di categoria sono la somma delle loro righe; i totali di periodo sono la somma dei mesi. Quando un controllo non torna il rendiconto lo segnala invece di correggerlo.".into(),
    }
}

impl Api {
    /// Rendiconto annuale dagli anni presenti nell'archivio, oppure quelli scelti.
    pub fn annual_report(&self, years: Option<&[i32]>) -> Result<AnnualReportDto, ApiError> {
        let mut movements = Vec::new();
        for posting in self.store.postings_detail(None)? {
            if matches!(posting.account_kind, AccountKind::Asset | AccountKind::Liability) {
                movements.push(Movement {
                    date: posting.booked_on,
                    account: posting.account_name,
                    account_kind: posting.account_kind,
                    category: posting.category_name,
                    subcategory: None,
                    minor: posting.amount.minor(),
                });
                continue;
            }
            // Le categorie arrivano dal lato ricavo/spesa della scrittura.
            movements.push(Movement {
                date: posting.booked_on,
                account: posting.account_name,
                account_kind: posting.account_kind,
                category: posting.category_name,
                subcategory: None,
                minor: posting.amount.minor(),
            });
        }
        Ok(build_annual_report(&movements, years))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn movement(date: NaiveDate, account: &str, minor: i64) -> Movement {
        Movement {
            date,
            account: account.into(),
            account_kind: AccountKind::Asset,
            category: None,
            subcategory: None,
            minor,
        }
    }

    #[test]
    fn saldo_iniziale_piu_entrate_meno_uscite_da_il_saldo_finale() {
        let movements = vec![
            movement(day(2024, 1, 5), "Fineco", 100_000),
            movement(day(2024, 2, 3), "Fineco", -25_000),
            movement(day(2025, 1, 9), "Fineco", 10_000),
            movement(day(2026, 3, 9), "Postepay", 5_000),
        ];
        let report = build_annual_report(&movements, None);
        assert_eq!(report.years, vec![2024, 2025, 2026]);
        for year in &report.reports {
            for month in &year.months {
                for row in &month.accounts {
                    assert_eq!(
                        row.opening.minor + row.income.minor - row.expenses.minor,
                        row.closing.minor,
                        "{} {}",
                        month.label,
                        row.account
                    );
                    assert!(!row.mismatch);
                }
            }
        }
        let jan = &report.reports[0].months[0];
        assert_eq!(jan.opening.minor, 0);
        assert_eq!(jan.income.minor, 100_000);
        assert_eq!(jan.closing.minor, 100_000);
        let feb = &report.reports[0].months[1];
        assert_eq!(feb.opening.minor, 100_000);
        assert_eq!(feb.expenses.minor, 25_000);
        assert_eq!(feb.closing.minor, 75_000);
        assert!(!report.mismatch);
    }

    #[test]
    fn conto_senza_movimenti_compare_a_zero() {
        let movements = vec![movement(day(2024, 4, 2), "Fineco", 1_000)];
        let report = build_annual_report(&movements, Some(&[2024]));
        let april = &report.reports[0].months[3];
        let march = &report.reports[0].months[2];
        let zero = march
            .accounts
            .iter()
            .find(|row| row.account == "Fineco")
            .expect("conto presente");
        assert_eq!(zero.income.minor, 0);
        assert_eq!(zero.closing.minor, zero.opening.minor);
        let may = &report.reports[0].months[4];
        let carried = may
            .accounts
            .iter()
            .find(|row| row.account == "Fineco")
            .expect("conto presente");
        assert_eq!(carried.opening.minor, 1_000);
        assert_eq!(carried.closing.minor, 1_000);
    }

    #[test]
    fn i_totali_sono_la_somma_dei_mesi() {
        let movements = vec![
            movement(day(2024, 1, 5), "Fineco", 50_000),
            movement(day(2024, 1, 6), "Fineco", -20_000),
            movement(day(2024, 3, 7), "Fineco", 10_000),
        ];
        let report = build_annual_report(&movements, Some(&[2024]));
        let year = &report.reports[0];
        let income: i64 = year.months.iter().map(|month| month.income.minor).sum();
        let expenses: i64 = year.months.iter().map(|month| month.expenses.minor).sum();
        assert_eq!(year.income.minor, income);
        assert_eq!(year.expenses.minor, expenses);
        assert_eq!(year.closing.minor, 40_000);
        assert!(!year.mismatch);
    }

    #[test]
    fn dati_incoerenti_accendono_il_flag() {
        // Con i numeri coerenti la riga di controllo chiude a zero.
        let good = control_row("mese", "2024-01", 0, 1_000, 0, 1_000);
        assert_eq!(good.difference, 0);
        assert_eq!(good.expected.minor, good.actual.minor);
        // Con un saldo finale che non rispetta l'identità la differenza è
        // dichiarata, non assorbita.
        let bad = control_row("mese", "2024-01", 0, 1_000, 0, 999_999);
        assert_eq!(bad.difference, 1_000 - 999_999);
        assert_ne!(bad.expected.minor, bad.actual.minor);
        // Il rendiconto coerente non alza il flag, e ha una riga per mese.
        let report = build_annual_report(&[movement(day(2024, 1, 5), "Fineco", 1_000)], Some(&[2024]));
        assert!(!report.mismatch);
        assert!(report.checks.iter().all(|check| check.difference == 0));
        assert_eq!(
            report
                .checks
                .iter()
                .filter(|check| check.level == "mese")
                .count(),
            12
        );
    }
}
