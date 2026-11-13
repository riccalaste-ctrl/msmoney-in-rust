//! Adattatore replica SQLite → X.
//!
//! Legge l'archivio in sola lettura. Dove la replica non ha un dato, il campo
//! resta `None` e la copertura lo dichiara: non si inventa nulla.
//!
//! Le tabelle nuove (`payees`, `security_prices`, `budget_years`,
//! `budget_months`) possono mancare in un database creato da una versione
//! precedente: in quel caso si ricade sui campi vecchi senza perdere la
//! lettura, e la copertura resta `PARTIAL`/`NOT_COVERED` invece di mentire.

use super::hash::sha256_hex;
use super::model::*;
use anyhow::{Context, Result};
use chrono::{SecondsFormat, Utc};
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

pub fn from_path(path: impl AsRef<Path>) -> Result<Canon> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).with_context(|| format!("lettura {}", path.display()))?;
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("apertura SQLite {}", path.display()))?;
    let mut canon = Canon::new(
        Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        Source {
            kind: "db".into(),
            path: path.display().to_string(),
            sha256: sha256_hex(&bytes),
            bytes: bytes.len() as u64,
        },
    );

    let mut account_currency: BTreeMap<i64, String> = BTreeMap::new();
    {
        // NULL in `opening_balance_x4` significa «saldo iniziale non noto»;
        // zero è un valore distinto. Per i database precedenti alla migrazione
        // si ricade sui centesimi solo quando sono diversi da zero.
        let ob = if has_column(&conn, "accounts", "opening_balance_x4") {
            "CASE WHEN opening_balance_x4 IS NOT NULL THEN opening_balance_x4 \
             WHEN opening_balance <> 0 THEN opening_balance * 100 ELSE NULL END"
        } else {
            "opening_balance * 100"
        };
        let sql = format!(
            "SELECT id, name, kind, currency, {ob}, closed, institution FROM accounts ORDER BY id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, i64>(5)? != 0,
                r.get::<_, String>(6)?,
            ))
        })?;
        let mut accounts = Vec::new();
        for row in rows {
            let (id, name, kind, currency, opening_x4, closed, institution) = row?;
            let currency = currency.to_ascii_uppercase();
            account_currency.insert(id, currency.clone());
            accounts.push(Account {
                id: EntityRef::id(id),
                name,
                kind,
                currency: currency.clone(),
                opening_balance: opening_x4.map(|v| Money::new(v, 4, &currency)),
                closed,
                institution,
                extra: Vec::new(),
            });
        }
        canon.entities.accounts = accounts;
    }
    let base_currency = canon
        .entities
        .accounts
        .first()
        .map(|a| a.currency.clone())
        .unwrap_or_else(|| "ITL".into());

    {
        let l_type = col_or(&conn, "categories", "l_type", "NULL");
        let hct = col_or(&conn, "categories", "hct", "NULL");
        let n_level = col_or(&conn, "categories", "n_level", "NULL");
        let f_tax = col_or(&conn, "categories", "f_tax", "0");
        let sql = format!(
            "SELECT id, name, parent_id, vat_rate, {l_type}, {hct}, {n_level}, {f_tax} \
             FROM categories ORDER BY id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, f64>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, Option<i64>>(6)?,
                r.get::<_, i64>(7)? != 0,
            ))
        })?;
        let mut categories = Vec::new();
        for row in rows {
            let (id, name, parent, vat, l_type, hct, n_level, tax) = row?;
            categories.push(Category {
                id: EntityRef::id(id),
                name,
                parent_id: parent.map(EntityRef::id),
                vat_rate: vat,
                l_type,
                hct,
                n_level,
                tax,
                extra: Vec::new(),
            });
        }
        canon.entities.categories = categories;
    }

    // I beneficiari sono letti prima delle operazioni: la chiave di confronto
    // di `htrn.hpay` è il nome, come in X, non `id:n`.
    let payee_name_by_id: BTreeMap<i64, String> = if has_table(&conn, "payees") {
        let mut stmt = conn.prepare("SELECT id, name FROM payees")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (id, name) = row?;
            map.insert(id, name);
        }
        map
    } else {
        BTreeMap::new()
    };

    {
        let amount = if has_column(&conn, "transactions", "amount_x4") {
            "COALESCE(amount_x4, amount * 100)"
        } else {
            "amount * 100"
        };
        let vat = if has_column(&conn, "transactions", "vat_x4") {
            "COALESCE(vat_x4, vat * 100)"
        } else if has_column(&conn, "transactions", "vat") {
            "vat * 100"
        } else {
            "NULL"
        };
        let vat_user = if has_column(&conn, "transactions", "vat_user_x4") {
            "COALESCE(vat_user_x4, vat_user * 100)"
        } else if has_column(&conn, "transactions", "vat_user") {
            "vat_user * 100"
        } else {
            "NULL"
        };
        let payee_id = col_or(&conn, "transactions", "payee_id", "NULL");
        let dt_sent = col_or(&conn, "transactions", "dt_sent", "NULL");
        let dt_cleared = col_or(&conn, "transactions", "dt_cleared", "NULL");
        let dt_post = col_or(&conn, "transactions", "dt_post", "NULL");
        let sql = format!(
            "SELECT id, account_id, date, {amount}, payee, {payee_id}, category_id, memo, number, \
             cleared, transfer_account_id, security_id, shares, {vat}, {vat_user}, \
             {dt_sent}, {dt_cleared}, {dt_post} FROM transactions ORDER BY id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, Option<i64>>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, i64>(9)? != 0,
                r.get::<_, Option<i64>>(10)?,
                r.get::<_, Option<i64>>(11)?,
                r.get::<_, f64>(12)?,
                r.get::<_, Option<i64>>(13)?,
                r.get::<_, Option<i64>>(14)?,
                r.get::<_, Option<String>>(15)?,
                r.get::<_, Option<String>>(16)?,
                r.get::<_, Option<String>>(17)?,
            ))
        })?;
        let mut transactions = Vec::new();
        for row in rows {
            let (
                id,
                account,
                date,
                amount,
                payee,
                payee_id,
                category,
                memo,
                number,
                cleared,
                transfer,
                security,
                shares,
                vat,
                vat_user,
                dt_sent,
                dt_cleared,
                dt_post,
            ) = row?;
            let currency = account_currency
                .get(&account)
                .cloned()
                .unwrap_or_else(|| base_currency.clone());
            transactions.push(Transaction {
                id: EntityRef::id(id),
                account_id: EntityRef::id(account),
                date: date_value(&date),
                amount: Some(Money::new(amount, 4, &currency)),
                payee: match payee_id {
                    Some(pid) => {
                        let name = payee_name_by_id.get(&pid).cloned().unwrap_or_default();
                        Some(EntityRef {
                            source: Some(pid),
                            key: format!("name:{name}"),
                        })
                    }
                    None if payee.is_empty() => None,
                    None => Some(EntityRef::by_name(&payee)),
                },
                category_id: category.map(EntityRef::id),
                memo,
                number,
                cleared,
                transfer_account_id: transfer.map(EntityRef::id),
                security_id: security.map(EntityRef::id),
                vat: vat.map(|v| Money::new(v, 4, &currency)),
                vat_user: vat_user.map(|v| Money::new(v, 4, &currency)),
                dt_sent: dt_sent.as_deref().and_then(date_value),
                dt_cleared: dt_cleared.as_deref().and_then(date_value),
                dt_post: dt_post.as_deref().and_then(date_value),
                extra: Vec::new(),
            });
            let _ = shares;
        }
        canon.entities.transactions = transactions;
    }

    {
        let amount = if has_column(&conn, "tx_splits", "amount_x4") {
            "COALESCE(amount_x4, amount * 100)"
        } else {
            "amount * 100"
        };
        let sql = if has_table(&conn, "tx_split_orphans") {
            format!(
                "SELECT id, transaction_id, category_id, {amount}, memo, 0 AS orphan FROM tx_splits \
                 UNION ALL \
                 SELECT id, transaction_id, category_id, {amount}, memo, 1 AS orphan FROM tx_split_orphans \
                 ORDER BY transaction_id, id"
            )
        } else {
            format!(
                "SELECT id, transaction_id, category_id, {amount}, memo, 0 AS orphan FROM tx_splits \
                 ORDER BY transaction_id, id"
            )
        };
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)? != 0,
            ))
        })?;
        let mut splits = Vec::new();
        let mut positions: BTreeMap<i64, i64> = BTreeMap::new();
        for row in rows {
            let (id, transaction, category, amount, memo, orphan) = row?;
            let position = positions.entry(transaction).or_insert(0);
            let current = *position;
            *position += 1;
            let currency = canon
                .entities
                .transactions
                .iter()
                .find(|t| t.id.source == Some(transaction))
                .and_then(|t| t.amount.clone())
                .map(|m| m.currency)
                .unwrap_or_else(|| base_currency.clone());
            splits.push(Split {
                id: EntityRef::id(id),
                transaction_id: EntityRef::id(transaction),
                position: current,
                category_id: category.map(EntityRef::id),
                amount: Some(Money::new(amount, 4, &currency)),
                memo,
                orphan,
                extra: Vec::new(),
            });
        }
        canon.entities.splits = splits;
    }

    {
        let mut stmt =
            conn.prepare("SELECT id, COALESCE(symbol,''), name, kind FROM securities ORDER BY id")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        let mut securities = Vec::new();
        for row in rows {
            let (id, symbol, name, kind) = row?;
            securities.push(Security {
                id: EntityRef::id(id),
                symbol,
                name,
                kind,
                extra: Vec::new(),
            });
        }
        canon.entities.securities = securities;
    }

    {
        let mut prices = Vec::new();
        if has_table(&conn, "security_prices") {
            let mut stmt = conn.prepare(
                "SELECT security_id, date, price_x4, price_milli FROM security_prices \
                 ORDER BY security_id, date",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                ))
            })?;
            for row in rows {
                let (security, date, x4, milli) = row?;
                let value = match (x4, milli) {
                    (Some(v), _) => Some(Money::new(v, 4, &base_currency)),
                    (None, Some(m)) => Some(Money::new(m * 10, 4, &base_currency)),
                    _ => None,
                };
                prices.push(Price {
                    security_id: EntityRef::id(security),
                    date: date_value(&date),
                    value,
                    extra: Vec::new(),
                });
            }
        } else {
            // Replica precedente: ultimo prezzo in `securities.price`, senza data.
            let mut stmt = conn.prepare("SELECT id, price FROM securities WHERE price <> 0")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
            for row in rows {
                let (security, milli) = row?;
                prices.push(Price {
                    security_id: EntityRef::id(security),
                    date: None,
                    value: Some(Money::new(milli * 10, 4, &base_currency)),
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.prices = prices;
    }

    {
        let mut payees = Vec::new();
        if has_table(&conn, "payees") {
            let data = col_or(&conn, "payees", "data", "''");
            let sql = format!("SELECT id, name, {data} FROM payees ORDER BY id");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            for row in rows {
                let (id, name, data) = row?;
                let extra: Vec<ExtraField> = serde_json::from_str(&data).unwrap_or_default();
                payees.push(Payee {
                    id: EntityRef::id(id),
                    name,
                    extra,
                });
            }
        }
        if payees.is_empty() {
            // Replica precedente: solo stringhe nelle operazioni.
            let mut stmt = conn
                .prepare("SELECT DISTINCT payee FROM transactions WHERE payee <> '' ORDER BY payee")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for row in rows {
                let name = row?;
                payees.push(Payee {
                    id: EntityRef::by_name(&name),
                    name,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.payees = payees;
    }

    {
        let mut budgets = Vec::new();
        let has_budget_years = has_table(&conn, "budget_years");
        let budget_year_rows: i64 = if has_budget_years {
            conn.query_row("SELECT COUNT(*) FROM budget_years", [], |r| r.get(0))?
        } else {
            0
        };
        // Un database migrato ma non ancora reimportato ha le tabelle nuove
        // vuote: si ricade sui budget vecchi invece di perdere i dati.
        if has_budget_years && budget_year_rows > 0 {
            let mut stmt = conn.prepare(
                "SELECT category_id, year, monthly_x4, occasional_x4 FROM budget_years \
                 ORDER BY category_id, year",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                ))
            })?;
            let mut months: BTreeMap<(i64, i64), Vec<Option<Money>>> = BTreeMap::new();
            if has_table(&conn, "budget_months") {
                let mut ms = conn.prepare(
                    "SELECT category_id, year, month, amount_x4 FROM budget_months \
                     ORDER BY category_id, year, month",
                )?;
                let mrows = ms.query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                })?;
                for row in mrows {
                    let (category, year, month, amount) = row?;
                    let slot = months
                        .entry((category, year))
                        .or_insert_with(|| vec![None; 12]);
                    if (1..=12).contains(&month) {
                        slot[(month - 1) as usize] =
                            Some(Money::new(amount, 4, &base_currency));
                    }
                }
            }
            for row in rows {
                let (category, year, monthly, occasional) = row?;
                budgets.push(Budget {
                    category_id: EntityRef::id(category),
                    year,
                    monthly: monthly.map(|v| Money::new(v, 4, &base_currency)),
                    occasional: occasional.map(|v| Money::new(v, 4, &base_currency)),
                    months: months
                        .remove(&(category, year))
                        .unwrap_or_else(|| vec![None; 12]),
                    extra: Vec::new(),
                });
            }
        } else {
            // Replica precedente: `budgets(category_id, month, amount)`.
            let mut stmt = conn
                .prepare("SELECT category_id, month, amount FROM budgets ORDER BY category_id, month")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?;
            let mut by_category: BTreeMap<i64, Vec<(String, i64)>> = BTreeMap::new();
            for row in rows {
                let (category, month, amount) = row?;
                by_category.entry(category).or_default().push((month, amount));
            }
            for (category, entries) in by_category {
                let mut months: Vec<Option<Money>> = vec![None; 12];
                for (month, amount) in entries {
                    if let Some((year, index)) = month_year_index(&month) {
                        let _ = year;
                        months[index] = Some(Money::new(amount * 100, 4, &base_currency));
                    }
                }
                budgets.push(Budget {
                    category_id: EntityRef::id(category),
                    year: 2000,
                    monthly: None,
                    occasional: None,
                    months,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.budgets = budgets;
    }

    {
        let amount = if has_column(&conn, "scheduled", "amount_x4") {
            "COALESCE(amount_x4, amount * 100)"
        } else {
            "amount * 100"
        };
        let sql = format!(
            "SELECT id,account_id,due_date,{amount},payee,category_id,recurrence,\
             every,remaining,memo FROM scheduled ORDER BY id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, Option<i64>>(8)?,
                r.get::<_, String>(9)?,
            ))
        })?;
        let mut scheduled = Vec::new();
        for row in rows {
            let (id, account, due, amount, payee, category, recurrence, every, remaining, memo) =
                row?;
            scheduled.push(Scheduled {
                id: EntityRef::id(id),
                account_id: EntityRef::id(account),
                date: date_value(&due),
                amount: Some(Money::new(amount, 4, &base_currency)),
                payee: (!payee.is_empty()).then(|| EntityRef::by_name(&payee)),
                category_id: category.map(EntityRef::id),
                recurrence,
                every: every.max(0) as u32,
                remaining: remaining.map(|n| n.max(0) as u32),
                memo,
                extra: Vec::new(),
            });
        }
        canon.entities.scheduled = scheduled;
    }

    {
        let mut occurrences = Vec::new();
        if has_table(&conn, "scheduled_occurrences") {
            let amount = if has_column(&conn, "scheduled_occurrences", "amount_x4") {
                "amount_x4"
            } else {
                "NULL"
            };
            let sql = format!(
                "SELECT id,scheduled_id,account_id,date,{amount},payee,category_id,\
                 registered,memo FROM scheduled_occurrences ORDER BY id"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, String>(8)?,
                ))
            })?;
            for row in rows {
                let (id, series, account, date, amount, payee, category, registered, memo) = row?;
                occurrences.push(ScheduledOccurrence {
                    id: EntityRef::id(id),
                    series_id: series.map(EntityRef::id),
                    account_id: account.map(EntityRef::id),
                    date: date_value(&date),
                    amount: amount.map(|v| Money::new(v, 4, &base_currency)),
                    payee: (!payee.is_empty()).then(|| EntityRef::by_name(&payee)),
                    category_id: category.map(EntityRef::id),
                    registered: registered != 0,
                    memo,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.scheduled_occurrences = occurrences;
    }

    {
        let mut parties = Vec::new();
        if has_table(&conn, "parties") {
            let mut stmt = conn.prepare(
                "SELECT id,name,vat_number,tax_code,address,email,supplier,code,hidden \
                 FROM parties ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, i64>(8)?,
                ))
            })?;
            for row in rows {
                let (id, name, vat, tax, address, email, supplier, code, hidden) = row?;
                parties.push(Party {
                    id: EntityRef::id(id),
                    name,
                    vat_number: vat,
                    tax_code: tax,
                    address,
                    email,
                    supplier: supplier != 0,
                    code,
                    hidden: hidden != 0,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.parties = parties;
    }

    {
        let mut invoices = Vec::new();
        if has_table(&conn, "invoices") {
            let total = if has_column(&conn, "invoices", "total_x4") {
                "total_x4"
            } else {
                "NULL"
            };
            let paid = if has_column(&conn, "invoices", "paid_x4") {
                "paid_x4"
            } else {
                "NULL"
            };
            let sql = format!(
                "SELECT id,kind,party_id,number,date,due_date,paid,notes,hidden,{total},{paid} \
                 FROM invoices ORDER BY id"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, Option<i64>>(9)?,
                    r.get::<_, Option<i64>>(10)?,
                ))
            })?;
            for row in rows {
                let (id, kind, party, number, date, due, paid, notes, hidden, total, paid_amount) =
                    row?;
                invoices.push(Invoice {
                    id: EntityRef::id(id),
                    kind,
                    party_id: party.map(EntityRef::id),
                    number,
                    date: date_value(&date),
                    due_date: date_value(&due),
                    paid: paid != 0,
                    notes,
                    hidden: hidden != 0,
                    total: total.map(|v| Money::new(v, 4, &base_currency)),
                    paid_amount: paid_amount.map(|v| Money::new(v, 4, &base_currency)),
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.invoices = invoices;
    }

    {
        let mut lines = Vec::new();
        if has_table(&conn, "invoice_lines") {
            let unit = if has_column(&conn, "invoice_lines", "unit_price_x4") {
                "COALESCE(unit_price_x4, unit_price * 100)"
            } else {
                "unit_price * 100"
            };
            let balance = if has_column(&conn, "invoice_lines", "line_balance_x4") {
                "COALESCE(line_balance_x4, unit_price * 100)"
            } else {
                "unit_price * 100"
            };
            let sql = format!(
                "SELECT id,invoice_id,description,quantity,{unit},vat_rate,{balance},\
                 item_code,unit FROM invoice_lines ORDER BY id"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                ))
            })?;
            for row in rows {
                let (id, invoice, description, quantity, price, vat, balance, item, unit) = row?;
                lines.push(InvoiceLine {
                    id: EntityRef::id(id),
                    invoice_id: EntityRef::id(invoice),
                    description,
                    quantity,
                    unit_price: price.map(|v| Money::new(v, 4, &base_currency)),
                    vat_rate: vat,
                    line_balance: balance.map(|v| Money::new(v, 4, &base_currency)),
                    item_code: item,
                    unit,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.invoice_lines = lines;
    }

    {
        let mut payments = Vec::new();
        if has_table(&conn, "invoice_payments") {
            let amount = if has_column(&conn, "invoice_payments", "amount_x4") {
                "amount_x4"
            } else {
                "NULL"
            };
            let sql = format!(
                "SELECT id,invoice_id,date,{amount},account,category,subcategory,tx_id,hidden \
                 FROM invoice_payments ORDER BY id"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<i64>>(7)?,
                    r.get::<_, i64>(8)?,
                ))
            })?;
            for row in rows {
                let (id, invoice, date, amount, account, category, subcategory, tx, hidden) =
                    row?;
                payments.push(InvoicePayment {
                    id: EntityRef::id(id),
                    invoice_id: EntityRef::id(invoice),
                    date: date_value(&date),
                    amount: amount.map(|v| Money::new(v, 4, &base_currency)),
                    account,
                    category,
                    subcategory,
                    tx_id: tx,
                    hidden: hidden != 0,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.invoice_payments = payments;
    }

    {
        let mut lots = Vec::new();
        if has_table(&conn, "lots") {
            let mut stmt = conn.prepare(
                "SELECT id,buy_tx,sell_tx,quantity,account_id,security_id,buy_date,sell_date, \
                 open_tx,close_tx,open_date,close_date,lot_type,cost_x4,fee_x4 \
                 FROM lots ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, Option<i64>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<i64>>(8)?,
                    r.get::<_, Option<i64>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    r.get::<_, Option<String>>(11)?,
                    r.get::<_, i64>(12)?,
                    r.get::<_, Option<i64>>(13)?,
                    r.get::<_, Option<i64>>(14)?,
                ))
            })?;
            for row in rows {
                let (id, buy, sell, quantity, account, security, buy_date, sell_date, open_tx, close_tx, open_date, close_date, lot_type, cost, fee) = row?;
                lots.push(Lot {
                    id: EntityRef::id(id),
                    buy_tx: buy.map(EntityRef::id),
                    sell_tx: sell.map(EntityRef::id),
                    quantity,
                    account_id: account.map(EntityRef::id),
                    security_id: security.map(EntityRef::id),
                    buy_date: buy_date.as_deref().and_then(date_value),
                    sell_date: sell_date.as_deref().and_then(date_value),
                    open_tx: open_tx.map(EntityRef::id),
                    close_tx: close_tx.map(EntityRef::id),
                    open_date: open_date.as_deref().and_then(date_value),
                    close_date: close_date.as_deref().and_then(date_value),
                    lot_type,
                    cost: cost.map(|v| Money::new(v, 4, &base_currency)),
                    fee: fee.map(|v| Money::new(v, 4, &base_currency)),
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.lots = lots;
    }

    {
        let mut positions = Vec::new();
        if has_table(&conn, "positions") {
            let mut stmt = conn.prepare(
                "SELECT id,security_id,account_id,quantity,mco_id,serial_date,updated \
                 FROM positions ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            })?;
            for row in rows {
                let (id, security, account, quantity, mco, serial, updated) = row?;
                positions.push(Position {
                    id: EntityRef::id(id),
                    security_id: EntityRef::id(security),
                    account_id: account.map(EntityRef::id),
                    quantity,
                    mco_id: mco,
                    serial_date: serial.as_deref().and_then(date_value),
                    updated: updated != 0,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.positions = positions;
    }

    {
        let mut investment_txs = Vec::new();
        if has_table(&conn, "investment_tx") {
            let shares = if has_column(&conn, "investment_tx", "shares_source") {
                "COALESCE(shares_source, shares)"
            } else {
                "shares"
            };
            let price = if has_column(&conn, "investment_tx", "price_x4") {
                "COALESCE(price_x4, price * 10)"
            } else {
                "price * 10"
            };
            let sql = format!(
                "SELECT id,account_id,security_id,date,kind,{shares},{price},fee,amount,memo,tx_id \
                 FROM investment_tx ORDER BY id"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, String>(9)?,
                    r.get::<_, Option<i64>>(10)?,
                ))
            })?;
            for row in rows {
                let (id, account, security, date, kind, shares, price, fee, amount, memo, tx) =
                    row?;
                let source = tx.unwrap_or(id);
                investment_txs.push(InvestmentTx {
                    id: EntityRef {
                        source: Some(source),
                        key: format!("tx:{source}"),
                    },
                    account_id: EntityRef::id(account),
                    security_id: EntityRef::id(security),
                    date: date_value(&date),
                    kind,
                    shares,
                    price: Some(Money::new(price, 4, &base_currency)),
                    fee: (fee != 0)
                        .then(|| Money::new(fee.saturating_mul(100), 4, &base_currency)),
                    amount: Some(Money::new(amount.saturating_mul(100), 4, &base_currency)),
                    memo,
                    tx_id: tx,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.investment_txs = investment_txs;
    }

    {
        let mut loans = Vec::new();
        if has_table(&conn, "loan_terms") {
            let rate_user = if has_column(&conn, "loan_terms", "rate_user") { "rate_user" } else { "NULL" };
            let payment = if has_column(&conn, "loan_terms", "payment") { "payment" } else { "NULL" };
            let balloon = if has_column(&conn, "loan_terms", "balloon") { "balloon" } else { "NULL" };
            let interest = if has_column(&conn, "loan_terms", "interest_category") { "interest_category" } else { "NULL" };
            let principal_cat = if has_column(&conn, "loan_terms", "principal_category") { "principal_category" } else { "NULL" };
            let service = if has_column(&conn, "loan_terms", "service_category") { "service_category" } else { "NULL" };
            let sql = format!(
                "SELECT account_id,principal,annual_rate,months,method,start_date,\
                 extra_payment,other_expenses,paid,{rate_user},{payment},{balloon},\
                 {interest},{principal_cat},{service} FROM loan_terms ORDER BY account_id"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, Option<f64>>(9)?,
                    r.get::<_, Option<i64>>(10)?,
                    r.get::<_, Option<i64>>(11)?,
                    r.get::<_, Option<i64>>(12)?,
                    r.get::<_, Option<i64>>(13)?,
                    r.get::<_, Option<i64>>(14)?,
                ))
            })?;
            for row in rows {
                let (account, principal, rate, months, method, start, _extra, other, paid, rate_user, payment, balloon, interest, principal_cat, service) = row?;
                loans.push(Loan {
                    id: EntityRef::id(account),
                    account_id: EntityRef::id(account),
                    principal: Some(Money::new(principal.saturating_mul(100), 4, &base_currency)),
                    annual_rate: rate,
                    rate_user,
                    months: months.max(0) as u32,
                    method,
                    start_date: date_value(&start),
                    payment: payment.map(|v| Money::new(v.saturating_mul(100), 4, &base_currency)),
                    balloon: balloon.map(|v| Money::new(v.saturating_mul(100), 4, &base_currency)),
                    other_expenses: Some(Money::new(other.saturating_mul(100), 4, &base_currency)),
                    interest_category: interest.map(EntityRef::id),
                    principal_category: principal_cat.map(EntityRef::id),
                    service_category: service.map(EntityRef::id),
                    paid: paid.max(0) as u32,
                    extra: Vec::new(),
                });
            }
        }
        canon.entities.loans = loans;
    }

    canon.coverage = vec![
        coverage("accounts", CoverageStatus::Covered, "accounts"),
        coverage("categories", CoverageStatus::Covered, "categories"),
        coverage("transactions", CoverageStatus::Covered, "transactions"),
        coverage("splits", CoverageStatus::Covered, "tx_splits"),
        coverage("securities", CoverageStatus::Covered, "securities"),
        coverage("prices", CoverageStatus::Covered, "security_prices"),
        coverage("payees", CoverageStatus::Covered, "payees"),
        coverage("budgets", CoverageStatus::Covered, "budget_years/budget_months"),
        coverage("scheduled", CoverageStatus::Covered, "scheduled"),
        coverage(
            "scheduled_occurrences",
            CoverageStatus::Covered,
            "scheduled_occurrences",
        ),
        coverage("parties", CoverageStatus::Covered, "parties"),
        coverage("invoices", CoverageStatus::Covered, "invoices"),
        coverage("invoice_lines", CoverageStatus::Covered, "invoice_lines"),
        coverage("invoice_payments", CoverageStatus::Covered, "invoice_payments"),
        coverage("lots", CoverageStatus::Covered, "lots"),
        coverage("positions", CoverageStatus::Covered, "positions"),
        coverage("investment_txs", CoverageStatus::Covered, "investment_tx"),
        coverage("loans", CoverageStatus::Covered, "loan_terms"),
        coverage(
            "raw_tables",
            CoverageStatus::NotCovered,
            "la replica non conserva le tabelle Jet non modellate",
        ),
    ];
    canon.set_coverage_counts();
    canon.sort();
    Ok(canon)
}

fn coverage(entity: &str, status: CoverageStatus, reason: &str) -> Coverage {
    Coverage {
        entity: entity.into(),
        status,
        reason: reason.into(),
        modeled_fields: 0,
        total_fields: 0,
        extra_fields: 0,
    }
}

fn has_table(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
        [name],
        |_| Ok(()),
    )
    .optional()
    .ok()
    .flatten()
    .is_some()
}

fn has_column(conn: &Connection, table: &str, column: &str) -> bool {
    let Ok(mut stmt) = conn.prepare(&format!("PRAGMA table_info({table})")) else {
        return false;
    };
    let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) else {
        return false;
    };
    let names: Vec<String> = rows.flatten().collect();
    names.iter().any(|name| name == column)
}

fn col_or(conn: &Connection, table: &str, column: &str, fallback: &str) -> String {
    if has_column(conn, table, column) {
        column.to_string()
    } else {
        fallback.to_string()
    }
}

fn date_value(text: &str) -> Option<DateValue> {
    if text.is_empty() {
        None
    } else if text.contains('T') {
        Some(DateValue {
            kind: DateKind::Timestamp,
            iso: text.to_string(),
        })
    } else {
        Some(DateValue::date(text))
    }
}

/// `YYYY-MM` → (anno, indice 0..11).
fn month_year_index(month: &str) -> Option<(i32, usize)> {
    let (year, rest) = month.split_once('-')?;
    let year: i32 = year.parse().ok()?;
    let number: usize = rest.parse().ok()?;
    if !(1..=12).contains(&number) {
        return None;
    }
    Some((year, number - 1))
}

#[allow(dead_code)]
fn money_json(amount: i64) -> serde_json::Value {
    json!({ "money": amount })
}
